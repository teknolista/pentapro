//! `update` — reconcile the shared skill set, links, `.openspec-target`,
//! legacy command files, released output, Copilot files and profile config
//! (I5-UPD-01..17, I5-PLAN-*).
//!
//! `--dry-run` uses the same write seam as a real run through [`plan::Recorder`]
//! and writes, prompts and checks no registry.

use std::{
    fs,
    path::{Path, PathBuf},
};

use serde::Serialize;

use super::{
    HostEnv, IntegrationError, OPENSPEC_DIR_NAME, adapters, assets,
    catalog::{self, Tool},
    detect, legacy,
    plan::{self, Ops, Plan, PlanFailure, PlanNote, RealOps, Recorder},
    scope_config,
    skills::{self, Profile},
};

const LEGACY_CONSENT_NOTE: &str = "Legacy OpenSpec artifacts were found. Update cleans them up only with --force or when you confirm at a terminal, so this plan leaves them alone; --dry-run --force lists that cleanup.";
const LEGACY_CONSENT_WARNING: &str =
    "⚠ Run with --force to auto-cleanup legacy files, or run interactively.";
const LEGACY_PROMPT: &str = "Upgrade and clean up legacy files? [Y/n] ";
const LEGACY_DECLINE: &str = "Skipping legacy cleanup. Continuing with skill update...";

/// The validated `--json`/`--dry-run` pairing error (I5-PLAN-08).
pub const JSON_REQUIRES_DRY_RUN: &str = "--json is only available with --dry-run.";

/// `update` command-line options after the facade's flag parsing.
#[derive(Debug, Clone, Default)]
pub struct UpdateOptions {
    pub path: Option<PathBuf>,
    pub force: bool,
    pub dry_run: bool,
    pub json: bool,
}

/// The rendered result the command layer prints.
#[derive(Debug, Clone, Default)]
pub struct UpdateOutcome {
    pub lines: Vec<String>,
    pub plan: Option<Plan>,
    pub exit_code: i32,
}

#[derive(Serialize)]
struct UpdateErrorStatus<'a> {
    severity: &'a str,
    code: &'a str,
    message: &'a str,
}

#[derive(Serialize)]
struct UpdateErrorDocument<'a> {
    changes: [(); 0],
    notes: [(); 0],
    failures: [(); 0],
    asks: bool,
    status: [UpdateErrorStatus<'a>; 1],
}

/// The one-document `--dry-run --json` failure payload (I5-PLAN-08).
pub fn json_error_payload(error: &IntegrationError) -> String {
    let document = UpdateErrorDocument {
        changes: [],
        notes: [],
        failures: [],
        asks: false,
        status: [UpdateErrorStatus {
            severity: "error",
            code: "update_error",
            message: &error.message,
        }],
    };
    super::to_pretty_json(&document)
}

pub fn run(env: &HostEnv, options: &UpdateOptions) -> Result<UpdateOutcome, IntegrationError> {
    if options.json && !options.dry_run {
        return Err(IntegrationError::new(
            "update_error",
            JSON_REQUIRES_DRY_RUN.to_owned(),
        ));
    }
    let target = options.path.clone().unwrap_or_else(cwd);
    if !target.exists() {
        return Err(IntegrationError::new(
            "no_project",
            "No OpenSpec directory found. Run 'openspec init' first.".to_owned(),
        ));
    }
    if !target.is_dir() {
        return Err(IntegrationError::new(
            "path_is_file",
            format!("Target path is not a directory: {}", target.display()),
        ));
    }
    let project = fs::canonicalize(&target).unwrap_or(target);
    let openspec = project.join(OPENSPEC_DIR_NAME);

    // `rememberProject` runs before the project check, but a dry run performs
    // no global write and does not remember the project.
    if !options.dry_run {
        super::remember_project(env, &project);
    }

    if !openspec.is_dir() {
        return Err(IntegrationError::new(
            "no_project",
            "No OpenSpec directory found. Run 'openspec init' first.".to_owned(),
        ));
    }

    if options.dry_run {
        let mut recorder = Recorder::new(project.clone(), env.home_dir().map(Path::to_path_buf));
        let data = run_with(env, &project, options, &mut recorder)?;
        let mut plan = recorder.get_plan();
        plan.notes = dedupe_notes(data.notes);
        plan.failures = data.failures;
        let scope_due = data.scope_prompt_due;
        let devin_due = data.devin_prompt_due;
        let legacy_due = data.legacy_consent_due;
        plan.asks = !options.force && (scope_due || devin_due || legacy_due);
        return Ok(UpdateOutcome {
            lines: plan::format_human(&plan)
                .lines()
                .map(str::to_owned)
                .collect(),
            plan: Some(plan),
            exit_code: 0,
        });
    }

    let mut ops = RealOps::at(project.clone());
    let data = run_with(env, &project, options, &mut ops)?;
    let exit_code = if data.failures.is_empty() { 0 } else { 1 };
    Ok(UpdateOutcome {
        lines: data.lines,
        plan: None,
        exit_code,
    })
}

fn dedupe_notes(notes: Vec<PlanNote>) -> Vec<PlanNote> {
    let mut seen = std::collections::BTreeSet::new();
    notes
        .into_iter()
        .filter(|note| seen.insert(note.code.clone()))
        .collect()
}

struct RunData {
    lines: Vec<String>,
    notes: Vec<PlanNote>,
    failures: Vec<PlanFailure>,
    updated: Vec<String>,
    tools: Vec<String>,
    removed_commands: usize,
    kept_commands: Vec<String>,
    removed_skills: usize,
    removed_deselected: usize,
    migration_line: Option<String>,
    failed_tools: std::collections::BTreeSet<String>,
    drifted_tools: Vec<String>,
    edited_shared: Vec<String>,
    scope_prompt_due: bool,
    devin_prompt_due: bool,
    legacy_consent_due: bool,
}

fn run_with(
    env: &HostEnv,
    project: &Path,
    options: &UpdateOptions,
    ops: &mut dyn Ops,
) -> Result<RunData, IntegrationError> {
    let mut data = RunData {
        lines: Vec::new(),
        notes: Vec::new(),
        failures: Vec::new(),
        updated: Vec::new(),
        tools: Vec::new(),
        removed_commands: 0,
        kept_commands: Vec::new(),
        removed_skills: 0,
        removed_deselected: 0,
        migration_line: None,
        failed_tools: std::collections::BTreeSet::new(),
        drifted_tools: Vec::new(),
        edited_shared: Vec::new(),
        scope_prompt_due: false,
        devin_prompt_due: false,
        legacy_consent_due: false,
    };

    let has_project = project.join(OPENSPEC_DIR_NAME).is_dir();
    let configured_for_scope = detect::configured_tools(project, ops);
    let project_has_own_skills = configured_for_scope
        .iter()
        .any(|tool| tool.global_skills_dir.is_none());
    let saved_project_scope = scope_config::saved_project_scope(project);
    data.scope_prompt_due = has_project && project_has_own_skills && !saved_project_scope;
    data.devin_prompt_due = catalog::skill_names()
        .iter()
        .any(|skill| ops.is_dir(&project.join(".windsurf/skills").join(skill)));

    // A dry run records prompts in asks and carries on; real interactive runs
    // ask the project-only keep confirmation first, before other prompts.
    if !options.force && !options.dry_run && data.scope_prompt_due && env.interactive() {
        let answer = prompt_line("Keep OpenSpec skills in this project? [Y/n] ");
        if confirm_default_yes(answer.as_deref()) {
            match scope_config::remember_project_skills(project) {
                Ok(Some(relative)) => {
                    data.lines
                        .push(scope_config::message_for_saved_path(&relative));
                }
                Ok(None) => {}
                Err(failure) => data.lines.extend(failure.guidance_lines()),
            }
        }
    }

    // Former-root migration before generation. The `.windsurf → .devin` move
    // asks at a terminal; declining leaves the files and reports no migration
    // (I5-UPD-12). Noninteractive and --force keep the pinned auto-move.
    let mut devin_allowed = true;
    if !options.force && !options.dry_run && env.interactive() {
        let count = legacy::movable_skill_count(project, ops, ".windsurf");
        if count > 0 {
            println!("{}", legacy::DEVIN_NOTICE);
            let answer = prompt_line(&legacy::devin_consent_prompt(count));
            let declined = answer
                .as_deref()
                .map(|line| {
                    let line = line.trim();
                    line.starts_with('n') || line.starts_with('N')
                })
                .unwrap_or(true);
            if declined {
                devin_allowed = false;
                println!("{}", legacy::DEVIN_DECLINE);
            }
        }
    }
    let migrated = match legacy::migrate_legacy_roots_allowed(project, ops, devin_allowed) {
        Ok(migrated) => migrated,
        Err(error) => {
            data.failures.push(PlanFailure {
                tool: "openspec".to_owned(),
                error: error.message,
            });
            Vec::new()
        }
    };
    if !migrated.is_empty() {
        data.notes.push(PlanNote {
            code: "legacy-tool-directories".to_owned(),
            message: "Moves out of a renamed tool directory are listed as a non-interactive update makes them. At a terminal, update asks first, and declining leaves those files where they are.".to_owned(),
        });
    }

    // One-time profile migration (global config only, extend-mode update).
    let migration = compute_profile_migration(env, project, ops)?;
    let workflows = resolve_workflows(env, project, migration.as_ref())?;
    if let Some((profile, installed)) = &migration {
        let path = env
            .global_config_path()
            .ok_or_else(|| IntegrationError::new("config_path", "No global config path"))?;
        let content = serialize_profile_config(env, profile, installed);
        if options.dry_run {
            ops.write_file(&path, &content, "openspec")
                .map_err(|error| IntegrationError::io("config_write_failed", &path, &error))?;
        } else {
            super::init::atomic_write_0600(&path, &content)?;
        }
        if *profile == Profile::Custom {
            data.migration_line = Some(format!(
                "Migrated: custom profile with {} workflows",
                installed.len()
            ));
        }
    }

    // Legacy artifacts gate (all-or-nothing consent on update).
    let legacy_detection = legacy::detect_legacy(project, ops);
    data.legacy_consent_due = legacy_detection.consent_due(options.force);
    let mut skip_legacy_sweep = false;
    if data.legacy_consent_due {
        if options.dry_run {
            data.notes.push(PlanNote {
                code: "legacy-artifacts".to_owned(),
                message: LEGACY_CONSENT_NOTE.to_owned(),
            });
            skip_legacy_sweep = legacy_detection.has_removals();
        } else if env.interactive() {
            let answer = prompt_line(LEGACY_PROMPT);
            if confirm_default_yes(answer.as_deref()) {
                match legacy::cleanup_detected(project, &legacy_detection, ops) {
                    Ok(report) => {
                        if !report.modified.is_empty() || !report.deleted.is_empty() {
                            data.notes.push(PlanNote {
                                code: "legacy-artifacts".to_owned(),
                                message: "Legacy OpenSpec command files and marker blocks are removed; edited files are kept.".to_owned(),
                            });
                        }
                    }
                    Err(error) => data.failures.push(PlanFailure {
                        tool: "openspec".to_owned(),
                        error: error.message,
                    }),
                }
            } else {
                println!("{LEGACY_DECLINE}");
                skip_legacy_sweep = legacy_detection.has_removals();
            }
        } else {
            data.lines.push(LEGACY_CONSENT_WARNING.to_owned());
            skip_legacy_sweep = legacy_detection.has_removals();
        }
    } else if legacy_detection.auto_clean_due()
        || (options.force && legacy_detection.has_removals())
    {
        match legacy::cleanup_detected(project, &legacy_detection, ops) {
            Ok(report) => {
                if !report.modified.is_empty() || !report.deleted.is_empty() {
                    data.notes.push(PlanNote {
                        code: "legacy-artifacts".to_owned(),
                        message: "Legacy OpenSpec command files and marker blocks are removed; edited files are kept.".to_owned(),
                    });
                }
            }
            Err(error) => data.failures.push(PlanFailure {
                tool: "openspec".to_owned(),
                error: error.message,
            }),
        }
    }
    if !options.dry_run && legacy_detection.project_md {
        data.lines.extend(legacy::project_md_hint());
    }

    // Retired tools.
    let retired = match legacy::cleanup_retired(project, ops) {
        Ok(retired) => retired,
        Err(error) => {
            data.failures.push(PlanFailure {
                tool: "openspec".to_owned(),
                error: error.message,
            });
            Vec::new()
        }
    };
    for report in &retired {
        let successor_set_up = detect::configured_tool_ids(project, ops)
            .iter()
            .any(|id| id == &report.tool.successor);
        data.lines
            .extend(legacy::format_retired(report, successor_set_up));
    }

    let configured: Vec<&'static Tool> = detect::configured_tools(project, ops);
    data.tools = configured.iter().map(|tool| tool.value.clone()).collect();

    if configured.is_empty() {
        if !options.dry_run {
            data.lines.push("No configured tools found.".to_owned());
            data.lines
                .push("Run \"openspec init\" to set up tools.".to_owned());
        }
        return Ok(data);
    }

    let target_list = skills::format_target_list(&configured);
    let target_stale =
        ops.read(&detect::target_list_path(project)).ok() != Some(target_list.clone());

    let mut tools_to_update: Vec<String> = if options.force {
        configured.iter().map(|tool| tool.value.clone()).collect()
    } else {
        configured
            .iter()
            .filter(|tool| {
                target_stale
                    || skills::skill_files_drift(project, tool, &workflows, ops)
                    || missing_link(project, tool, &workflows, ops)
                    || extra_skills(project, tool, &workflows, ops)
                    || !adapters::classify_command_files(project, &tool.value, ops)
                        .removed
                        .is_empty()
            })
            .map(|tool| tool.value.clone())
            .collect()
    };
    tools_to_update.sort();
    tools_to_update.dedup();

    if !options.force && tools_to_update.is_empty() {
        let leftovers = if skip_legacy_sweep {
            Vec::new()
        } else {
            match sweep_released(project, ops, options.dry_run) {
                Ok(leftovers) => leftovers,
                Err(error) => {
                    data.failures.push(PlanFailure {
                        tool: "openspec".to_owned(),
                        error: error.message,
                    });
                    Vec::new()
                }
            }
        };
        if !leftovers.is_empty() {
            data.notes.push(PlanNote {
                code: "legacy-artifacts".to_owned(),
                message: "Unchanged files earlier releases left where no tool reads them now are removed.".to_owned(),
            });
        }
        data.lines.push(format!(
            "✓ All {} tool(s) up to date (v{})",
            configured.len(),
            super::OPENSPEC_TARGET_VERSION
        ));
        data.lines
            .push(format!("  Tools: {}", data.tools.join(", ")));
        data.lines.push(String::new());
        data.lines
            .push("Use --force to refresh files anyway.".to_owned());
        push_profile_notes(&mut data, project, &configured, &workflows, env)?;
        sync_copilot(env, project, &configured, ops)?;
        return Ok(data);
    }

    // Drift reasons for the per-tool plan line (I5-UPD-09/DRIFT-01).
    data.drifted_tools = tools_to_update
        .iter()
        .filter(|tool_id| {
            catalog::tool(tool_id)
                .map(|tool| skills::skill_files_drift(project, tool, &workflows, ops))
                .unwrap_or(false)
        })
        .cloned()
        .collect();

    // Refresh the shared copy, links and `.openspec-target` for every set-up
    // tool, then reconcile generated command files for the tools being updated.
    let install = match skills::install_shared_skills(project, &configured, &workflows, ops) {
        Ok(install) => install,
        Err(error) => {
            data.failures.push(PlanFailure {
                tool: "openspec".to_owned(),
                error: error.message,
            });
            skills::InstallResult::default()
        }
    };
    for failure in &install.failures {
        data.failures.push(PlanFailure {
            tool: failure.tool.clone(),
            error: failure.error.clone(),
        });
        data.failed_tools.insert(failure.tool.clone());
    }
    data.edited_shared = install.edited_shared.clone();
    if install.written == 0 {
        data.removed_skills += install.removed;
    } else {
        data.removed_deselected += install.removed;
    }
    if install.removed > 0 {
        data.notes.push(PlanNote {
            code: "removed-skills".to_owned(),
            message: format!(
                "Removed {} skill {} no longer selected by the profile.",
                install.removed,
                if install.removed == 1 {
                    "directory"
                } else {
                    "directories"
                }
            ),
        });
    }
    if !install.kept.is_empty() {
        data.notes.push(PlanNote {
            code: "legacy-artifacts".to_owned(),
            message: format!(
                "Kept {} file(s) in a tool folder that differ from the generated skills.",
                install.kept.len()
            ),
        });
    }

    for tool_id in &tools_to_update {
        if catalog::tool(tool_id).is_none() || data.failed_tools.contains(tool_id) {
            continue;
        }
        if !adapters::is_adapter_backed(tool_id) {
            continue;
        }
        match adapters::reconcile_command_files(project, tool_id, ops) {
            Ok(reconciled) => {
                data.removed_commands += reconciled.removed.len();
                data.kept_commands.extend(reconciled.kept);
                data.kept_commands.extend(reconciled.unchecked);
                adapters::prune_empty_parents(project, &reconciled.removed);
            }
            Err(error) => data.failures.push(PlanFailure {
                tool: tool_id.clone(),
                error: error.message,
            }),
        }
    }

    let leftovers = if skip_legacy_sweep {
        Vec::new()
    } else {
        match sweep_released(project, ops, options.dry_run) {
            Ok(leftovers) => leftovers,
            Err(error) => {
                data.failures.push(PlanFailure {
                    tool: "openspec".to_owned(),
                    error: error.message,
                });
                Vec::new()
            }
        }
    };
    if !leftovers.is_empty() && options.dry_run {
        data.notes.push(PlanNote {
            code: "legacy-artifacts".to_owned(),
            message:
                "Unchanged files earlier releases left where no tool reads them now are removed."
                    .to_owned(),
        });
    }

    // Copilot cloud files.
    sync_copilot(env, project, &configured, ops)?;

    data.updated = tools_to_update
        .iter()
        .filter(|id| !data.failed_tools.contains(*id))
        .filter_map(|id| catalog::tool(id).map(|tool| tool.name.clone()))
        .collect();

    if !options.dry_run {
        data.lines.push(String::new());
        if !tools_to_update.is_empty() {
            let details: Vec<String> = tools_to_update
                .iter()
                .map(|tool_id| {
                    if data.drifted_tools.iter().any(|id| id == tool_id) {
                        format!("{tool_id} (skill files differ from the generated content)")
                    } else {
                        format!("{tool_id} (config sync)")
                    }
                })
                .collect();
            data.lines.push(format!(
                "Updating {} tool(s): {}",
                tools_to_update.len(),
                details.join(", ")
            ));
        }
        if !data.updated.is_empty() {
            data.lines.push(format!(
                "✓ Updated: {} (v{})",
                data.updated.join(", "),
                super::OPENSPEC_TARGET_VERSION
            ));
        }
        if !data.failures.is_empty() {
            data.lines.push(format!(
                "✗ Failed: {}",
                data.failures
                    .iter()
                    .map(|failure| format!("{} ({})", failure.tool, failure.error))
                    .collect::<Vec<_>>()
                    .join(", ")
            ));
        }
        if data.removed_commands > 0 {
            data.lines.push(format!(
                "Removed: {} command file{} (OpenSpec 2.0 installs skills only)",
                data.removed_commands,
                if data.removed_commands == 1 { "" } else { "s" }
            ));
        }
        data.lines.extend(format_kept_commands(&data.kept_commands));
        if data.removed_skills > 0 {
            data.lines.push(format!(
                "Removed: {} skill {}",
                data.removed_skills,
                if data.removed_skills == 1 {
                    "directory"
                } else {
                    "directories"
                }
            ));
        }
        if data.removed_deselected > 0 {
            data.lines.push(format!(
                "Removed: {} skill {}(deselected workflows)",
                data.removed_deselected,
                if data.removed_deselected == 1 {
                    "directory "
                } else {
                    "directories "
                }
            ));
        }
        if !data.updated.is_empty() {
            data.lines.push(format!("Tools: {}", data.tools.join(", ")));
        }
        push_profile_notes(&mut data, project, &configured, &workflows, env)?;
        if configured.iter().any(|tool| tool.requires_ide_restart) {
            data.lines.push(String::new());
            data.lines
                .push("Restart your IDE to refresh skills.".to_owned());
        }
        data.lines.push(String::new());
    } else {
        // The plan's notes carry the cleanup story; no human lines are printed.
    }

    if let Some(line) = data.migration_line.take() {
        data.lines.insert(0, line);
    }
    Ok(data)
}

fn cwd() -> PathBuf {
    std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."))
}

fn prompt_line(prompt: &str) -> Option<String> {
    use std::io::Write;
    print!("{prompt}");
    let _ = std::io::stdout().flush();
    let mut line = String::new();
    let read = std::io::stdin().read_line(&mut line).ok()?;
    (read > 0).then_some(line)
}

fn confirm_default_yes(answer: Option<&str>) -> bool {
    match answer {
        None => false,
        Some(line) => {
            let trimmed = line.trim();
            !(trimmed.starts_with('n') || trimmed.starts_with('N'))
        }
    }
}

fn missing_link(project: &Path, tool: &Tool, workflows: &[String], ops: &dyn Ops) -> bool {
    if !tool.linked {
        return false;
    }
    for skill in skills::project_skill_dirs(workflows) {
        let link = project.join(&tool.project_skills_dir).join(&skill);
        if !ops.exists(&link) && ops.link_target(&link).is_none() {
            return true;
        }
    }
    false
}

fn extra_skills(project: &Path, tool: &Tool, workflows: &[String], ops: &dyn Ops) -> bool {
    let desired = skills::project_skill_dirs(workflows);
    let mut roots = vec![project.join(".agents").join("skills")];
    if tool.linked {
        roots.push(project.join(&tool.project_skills_dir));
    }
    for root in roots {
        for name in catalog::skill_names() {
            if desired.iter().any(|skill| skill == name) {
                continue;
            }
            if ops.exists(&root.join(name).join("SKILL.md")) {
                return true;
            }
        }
    }
    false
}

fn compute_profile_migration(
    env: &HostEnv,
    project: &Path,
    ops: &dyn Ops,
) -> Result<Option<(Profile, Vec<String>)>, IntegrationError> {
    let Some(path) = env.global_config_path() else {
        return Ok(None);
    };
    let text = super::read_regular_text(&path).unwrap_or_else(|| "{}".to_owned());
    let Ok(value) = serde_json::from_str::<serde_json::Value>(&text) else {
        return Ok(None);
    };
    if value.get("profile").is_some() {
        return Ok(None);
    }
    let tools = detect::configured_tools(project, ops);
    let installed = skills::scan_installed_workflows(project, &tools, ops);
    if installed.is_empty() {
        return Ok(None);
    }
    let is_core = !installed.is_empty()
        && installed
            .iter()
            .all(|workflow| skills::CORE_WORKFLOWS.iter().any(|core| core == workflow));
    Ok(Some((
        if is_core {
            Profile::Core
        } else {
            Profile::Custom
        },
        installed,
    )))
}

fn serialize_profile_config(env: &HostEnv, profile: &Profile, workflows: &[String]) -> String {
    let path = env.global_config_path();
    let existing = path.as_deref().and_then(super::read_regular_text);
    let profile = if *profile == Profile::Core {
        "core"
    } else {
        "custom"
    };
    super::profile_config::migrate_global_config(existing.as_deref(), profile, workflows)
        .unwrap_or_else(|| "{\n  \"featureFlags\": {},\n  \"profile\": \"core\"\n}\n".to_owned())
}

fn resolve_workflows(
    env: &HostEnv,
    _project: &Path,
    migration: Option<&(Profile, Vec<String>)>,
) -> Result<Vec<String>, IntegrationError> {
    if let Some((profile, workflows)) = migration {
        return Ok(skills::profile_workflows(*profile, Some(workflows)));
    }
    let value = env
        .global_config_path()
        .and_then(|path| super::read_regular_text(&path))
        .and_then(|text| serde_json::from_str::<serde_json::Value>(&text).ok());
    let (profile, custom) = match &value {
        Some(value) => {
            let profile = match value.get("profile").and_then(serde_json::Value::as_str) {
                Some("custom") => Profile::Custom,
                _ => Profile::Core,
            };
            let custom = value
                .get("workflows")
                .and_then(serde_json::Value::as_array)
                .map(|items| {
                    items
                        .iter()
                        .filter_map(serde_json::Value::as_str)
                        .map(str::to_owned)
                        .collect::<Vec<_>>()
                });
            (profile, custom)
        }
        None => (Profile::Core, None),
    };
    Ok(skills::profile_workflows(profile, custom.as_deref()))
}

fn push_profile_notes(
    data: &mut RunData,
    project: &Path,
    configured: &[&Tool],
    workflows: &[String],
    env: &HostEnv,
) -> Result<(), IntegrationError> {
    let installed =
        skills::scan_installed_workflows(project, configured, &RealOps::at(project.to_path_buf()));
    let extra: Vec<String> = installed
        .iter()
        .filter(|workflow| !workflows.iter().any(|desired| desired == *workflow))
        .cloned()
        .collect();
    if !extra.is_empty() {
        data.lines.push(format!(
            "Note: {} extra {} not in profile (use `openspec config profile` to manage)",
            extra.len(),
            if extra.len() == 1 {
                "workflow"
            } else {
                "workflows"
            }
        ));
    }
    let missing: Vec<&str> = skills::ALL_WORKFLOWS
        .iter()
        .copied()
        .filter(|workflow| !workflows.iter().any(|desired| desired == workflow))
        .collect();
    if !missing.is_empty() {
        let label = if missing.len() == 1 {
            "workflow is"
        } else {
            "workflows are"
        };
        let pronoun = if missing.len() == 1 { "it" } else { "them" };
        data.lines.push(format!(
            "Note: {} more {label} available ({}).",
            missing.len(),
            missing.join(", ")
        ));
        data.lines
            .push(format!("Add {pronoun} with `openspec config profile`."));
    }
    let _ = env;
    Ok(())
}

fn sync_copilot(
    env: &HostEnv,
    project: &Path,
    configured: &[&Tool],
    ops: &mut dyn Ops,
) -> Result<(), IntegrationError> {
    let selected = configured.iter().any(|tool| tool.value == "github-copilot");
    if !selected {
        remove_managed_copilot(project, ops)?;
        return Ok(());
    }
    let opt_in = read_copilot_opt_in(project, ops);
    if opt_in == Some(false) {
        remove_managed_copilot(project, ops)?;
        return Ok(());
    }
    let enabled = opt_in == Some(true) || has_managed_copilot(project, ops);
    if enabled {
        for (relative, content) in [
            (
                ".github/workflows/copilot-setup-steps.yml",
                assets::COPILOT_SETUP_STEPS,
            ),
            (".github/agents/openspec.agent.md", assets::COPILOT_AGENT),
        ] {
            let path = project.join(relative);
            let existing = ops.read(&path).ok();
            let managed = existing
                .as_deref()
                .map(|content| is_managed_copilot(relative, content))
                .unwrap_or(true);
            if managed && existing.as_deref() != Some(content) {
                ops.write_file(&path, content, "github-copilot")
                    .map_err(|error| IntegrationError::io("copilot_write_failed", &path, &error))?;
            }
        }
    }
    let _ = env;
    Ok(())
}

fn is_managed_copilot(relative: &str, content: &str) -> bool {
    let normalized = content.replace("\r\n", "\n");
    if relative.contains("workflows") {
        normalized == assets::COPILOT_SETUP_STEPS.replace("\r\n", "\n")
    } else {
        normalized == assets::COPILOT_AGENT.replace("\r\n", "\n")
            || normalized.contains("Generated by OpenSpec for GitHub Copilot coding agent support.")
            || (normalized.contains("# OpenSpec Agent") && normalized.contains("name: OpenSpec"))
    }
}

fn has_managed_copilot(project: &Path, ops: &dyn Ops) -> bool {
    for relative in [
        ".github/workflows/copilot-setup-steps.yml",
        ".github/agents/openspec.agent.md",
    ] {
        if let Ok(content) = ops.read(&project.join(relative)) {
            if is_managed_copilot(relative, &content) {
                return true;
            }
        }
    }
    false
}

fn remove_managed_copilot(project: &Path, ops: &mut dyn Ops) -> Result<usize, IntegrationError> {
    let mut removed = 0;
    for relative in [
        ".github/workflows/copilot-setup-steps.yml",
        ".github/agents/openspec.agent.md",
    ] {
        let path = project.join(relative);
        if let Ok(content) = ops.read(&path) {
            if is_managed_copilot(relative, &content) {
                ops.remove_file(&path, "github-copilot").map_err(|error| {
                    IntegrationError::io("copilot_remove_failed", &path, &error)
                })?;
                removed += 1;
            }
        }
    }
    Ok(removed)
}

fn read_copilot_opt_in(project: &Path, ops: &dyn Ops) -> Option<bool> {
    let content = ["config.yaml", "config.yml"]
        .iter()
        .map(|name| project.join(OPENSPEC_DIR_NAME).join(name))
        .find(|path| ops.exists(path))
        .and_then(|path| ops.read(&path).ok())?;
    let mut in_section = false;
    for line in content.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with("githubCopilot:") {
            in_section = true;
            continue;
        }
        if in_section {
            if trimmed.starts_with("cloudAgent:") {
                return match trimmed.trim_start_matches("cloudAgent:").trim() {
                    "true" => Some(true),
                    "false" => Some(false),
                    _ => None,
                };
            }
            if !line.starts_with([' ', '\t']) && !trimmed.is_empty() {
                break;
            }
        }
    }
    None
}

fn format_kept_commands(kept: &[String]) -> Vec<String> {
    if kept.is_empty() {
        return Vec::new();
    }
    let mut lines = vec![format!(
        "Kept {} command file{} that do not match what OpenSpec generated (likely edited):",
        kept.len(),
        if kept.len() == 1 { "" } else { "s" }
    )];
    for path in kept {
        lines.push(format!("  {path}"));
    }
    lines.push("Move anything worth keeping into the skill, then delete by hand.".to_owned());
    lines
}

fn tool_specific_paths(tool: &Tool) -> Vec<String> {
    let mut paths = Vec::new();
    if tool.linked {
        for skill in catalog::skill_names() {
            let dir = format!("{}/{skill}", tool.project_skills_dir);
            paths.push(dir.clone());
            for (file, _) in assets::skill_files(skill) {
                paths.push(format!("{dir}/{file}"));
            }
        }
    }
    for (_workflow, path) in adapters::command_paths(&tool.value) {
        paths.push(path);
    }
    paths
}

fn shared_skill_paths() -> Vec<String> {
    let mut paths = vec![".agents/skills/.openspec-target".to_owned()];
    for skill in catalog::skill_names() {
        paths.push(format!(".agents/skills/{skill}"));
        for (file, _) in assets::skill_files(skill) {
            paths.push(format!(".agents/skills/{skill}/{file}"));
        }
    }
    paths
}

/// Every project-relative path the current release can generate.
fn current_generatable_paths() -> std::collections::BTreeSet<String> {
    let mut paths: std::collections::BTreeSet<String> = shared_skill_paths().into_iter().collect();
    for tool in catalog::tools() {
        paths.extend(tool_specific_paths(tool));
    }
    paths
}

fn former_roots(tool: &Tool) -> Vec<String> {
    let mut roots: Vec<String> = legacy::LEGACY_ROOTS
        .iter()
        .filter(|(tool_id, _, _)| tool_id == &tool.value)
        .map(|(_, from, _)| (*from).to_owned())
        .collect();
    roots.extend(tool.legacy_skills_dirs.iter().cloned());
    roots.sort();
    roots.dedup();
    roots
}

/// Which tools own a top-level folder, now or formerly.
fn folder_owners() -> std::collections::BTreeMap<String, std::collections::BTreeSet<String>> {
    let mut owners: std::collections::BTreeMap<String, std::collections::BTreeSet<String>> =
        std::collections::BTreeMap::new();
    let mut add = |folder: Option<&str>, tool: &str| {
        if let Some(folder) = folder {
            owners
                .entry(folder.to_owned())
                .or_default()
                .insert(tool.to_owned());
        }
    };
    for tool in catalog::tools() {
        add(tool.skills_dir.as_deref(), &tool.value);
        for root in former_roots(tool) {
            add(Some(root.as_str()), &tool.value);
        }
        for path in tool_specific_paths(tool) {
            add(path.split('/').next(), &tool.value);
        }
    }
    owners
}

fn migration_managed_paths(tool: &Tool, root: &str) -> Vec<(String, String)> {
    let Some(target) = legacy::LEGACY_ROOTS
        .iter()
        .find(|(tool_id, from, _)| tool_id == &tool.value && from == &root)
        .map(|(_, _, to)| (*to).to_owned())
    else {
        return Vec::new();
    };
    let mut paths = Vec::new();
    for skill in catalog::skill_names() {
        paths.push((
            format!("{root}/skills/{skill}/SKILL.md"),
            format!("{target}/skills/{skill}/SKILL.md"),
        ));
    }
    if let Some(skills_dir) = &tool.skills_dir {
        for (_workflow, current) in adapters::command_paths(&tool.value) {
            if let Some(rest) = current.strip_prefix(&format!("{skills_dir}/")) {
                paths.push((format!("{root}/{rest}"), current));
            }
        }
    }
    paths
}

fn replaced_before_cleanup(tool_id: &str, root: &str) -> bool {
    matches!(
        (tool_id, root),
        ("codex", ".codex") | ("antigravity", ".agent")
    )
}

fn tool_replaced(
    project: &Path,
    tool: &Tool,
    ops: &dyn Ops,
    cache: &mut std::collections::BTreeMap<String, bool>,
) -> bool {
    if let Some(value) = cache.get(&tool.value) {
        return *value;
    }
    let replaced = detect::is_tool_listed(project, &tool.value, ops)
        || tool_specific_paths(tool)
            .iter()
            .any(|path| ops.exists(&project.join(path)));
    cache.insert(tool.value.clone(), replaced);
    replaced
}

fn migration_pending(project: &Path, folder: &str, ops: &dyn Ops) -> bool {
    catalog::tools().iter().any(|tool| {
        if !former_roots(tool).iter().any(|root| root == folder) {
            return false;
        }
        let needs_replacement = replaced_before_cleanup(&tool.value, folder);
        migration_managed_paths(tool, folder)
            .iter()
            .any(|(former, current)| {
                ops.exists(&project.join(former))
                    && (!needs_replacement || ops.exists(&project.join(current)))
            })
    })
}

/// The pinned released-output sweep: unchanged files an earlier release wrote
/// at paths no current tool reads, when every owning tool already has its
/// replacement and no former-root migration is still pending.
fn find_stale_released_files(project: &Path, ops: &dyn Ops) -> Vec<String> {
    find_stale_released_files_with(project, ops, &skills::is_released_generated)
}

fn find_stale_released_files_with(
    project: &Path,
    ops: &dyn Ops,
    is_released: &dyn Fn(&str) -> bool,
) -> Vec<String> {
    let current = current_generatable_paths();
    let owners = folder_owners();
    let mut replaced_cache = std::collections::BTreeMap::new();
    let mut stale = Vec::new();
    for relative in assets::RELEASED_PATHS
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
    {
        if current.contains(relative) {
            continue;
        }
        let Some(folder) = relative.split('/').next() else {
            continue;
        };
        let Some(folder_owners) = owners.get(folder) else {
            continue;
        };
        if !folder_owners.iter().all(|tool_id| {
            catalog::tool(tool_id)
                .map(|tool| tool_replaced(project, tool, ops, &mut replaced_cache))
                .unwrap_or(false)
        }) {
            continue;
        }
        if migration_pending(project, folder, ops) {
            continue;
        }
        let full = project.join(relative.replace('/', std::path::MAIN_SEPARATOR_STR));
        if !ops.exists(&full) || ops.link_target(&full).is_some() {
            continue;
        }
        if !legacy::reachable_without_link(project, relative) {
            continue;
        }
        let Ok(content) = ops.read(&full) else {
            continue;
        };
        if is_released(&content) {
            stale.push(relative.to_owned());
        }
    }
    stale
}

fn sweep_released(
    project: &Path,
    ops: &mut dyn Ops,
    dry_run: bool,
) -> Result<Vec<String>, IntegrationError> {
    let stale = find_stale_released_files(project, ops);
    let mut removed = Vec::new();
    for relative in stale {
        let full = project.join(relative.replace('/', std::path::MAIN_SEPARATOR_STR));
        ops.remove_file(&full, "earlier-release")
            .map_err(|error| IntegrationError::io("sweep_remove_failed", &full, &error))?;
        removed.push(relative);
    }
    if !dry_run {
        adapters::prune_empty_parents(project, &removed);
    }
    Ok(removed)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn released_sweep_uses_current_paths_ownership_and_migration_model() {
        let root = std::env::temp_dir().join(format!("i5-sweep-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(root.join(".agents/skills/openspec-propose")).unwrap();
        std::fs::write(
            root.join(".agents/skills/.openspec-target"),
            "claude own-files\n",
        )
        .unwrap();
        std::fs::write(
            root.join(".agents/skills/openspec-propose/SKILL.md"),
            assets::skill_markdown("openspec-propose").unwrap(),
        )
        .unwrap();
        std::fs::create_dir_all(root.join(".claude/commands/openspec")).unwrap();
        let old = root.join(".claude/commands/openspec/proposal.md");
        std::fs::write(&old, assets::skill_markdown("openspec-propose").unwrap()).unwrap();
        let stale = find_stale_released_files_with(&root, &RealOps::at(root.clone()), &|_| true);
        assert!(
            stale
                .iter()
                .any(|path| path == ".claude/commands/openspec/proposal.md")
        );
        // Current paths are never stale.
        assert!(!stale.iter().any(|path| path.contains(".claude/skills/")));
        // A pending former-root migration keeps the whole root alone.
        std::fs::create_dir_all(root.join(".codex/skills/openspec-propose")).unwrap();
        std::fs::write(
            root.join(".codex/skills/openspec-propose/SKILL.md"),
            assets::skill_markdown("openspec-propose").unwrap(),
        )
        .unwrap();
        std::fs::write(
            root.join(".agents/skills/.openspec-target"),
            "claude own-files\ncodex own-files\n",
        )
        .unwrap();
        std::fs::create_dir_all(root.join(".codex/prompts")).unwrap();
        std::fs::write(
            root.join(".codex/prompts/opsx-apply.md"),
            assets::skill_markdown("openspec-propose").unwrap(),
        )
        .unwrap();
        let stale = find_stale_released_files_with(&root, &RealOps::at(root.clone()), &|_| true);
        assert!(!stale.iter().any(|path| path.starts_with(".codex/")));
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn legacy_confirm_default_yes_accepts_enter_and_declines_n_and_eof() {
        assert!(!confirm_default_yes(None));
        assert!(!confirm_default_yes(Some("n\n")));
        assert!(!confirm_default_yes(Some("No\n")));
        assert!(confirm_default_yes(Some("\n")));
        assert!(confirm_default_yes(Some("y\n")));
    }

    #[test]
    fn json_requires_dry_run() {
        let env = HostEnv::default();
        let options = UpdateOptions {
            json: true,
            dry_run: false,
            ..UpdateOptions::default()
        };
        let error = run(&env, &options).unwrap_err();
        assert_eq!(error.message, JSON_REQUIRES_DRY_RUN);
    }
}

#[cfg(test)]
mod json_error_tests {
    use super::*;

    #[test]
    fn error_document_has_pinned_shape() {
        let error = IntegrationError::new("update_error", "boom");
        let text = json_error_payload(&error);
        assert!(text.starts_with(
            "{\n  \"changes\": [],\n  \"notes\": [],\n  \"failures\": [],\n  \"asks\": false,\n  \"status\": ["
        ));
        assert!(text.contains("\"severity\": \"error\""));
        assert!(text.contains("\"code\": \"update_error\""));
        assert!(text.contains("\"message\": \"boom\""));
        assert!(text.ends_with("}\n"));
    }
}
