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
    detect, global_skills, init as init_flow, legacy,
    plan::{
        self, GlobalSkillsPlan, GlobalWrite, Ops, Plan, PlanFailure, PlanNote, RealOps, Recorder,
    },
    prompt, scope_config,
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
    let global_snapshot = global_skills::read_global_skills(env);
    let has_global = !global_snapshot.skills.is_empty();
    if !has_global {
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
    }
    let project = if target.exists() {
        fs::canonicalize(&target).unwrap_or_else(|_| global_skills::normalize_components(&target))
    } else {
        global_skills::normalize_components(&target)
    };
    if !options.dry_run {
        super::remember_project(env, &project);
    }
    let is_home = global_skills::is_home_folder(env, &project);
    let has_project = project.join(OPENSPEC_DIR_NAME).is_dir() && !(has_global && is_home);
    let detection_ops = RealOps::at(project.clone());
    let project_has_own_skills =
        has_project && global_skills::project_has_own_skills(env, &project, &detection_ops);
    let saved_project_scope = has_project && scope_config::saved_project_scope(&project);
    let keeps_own_skills = has_project
        && (project_has_own_skills
            || saved_project_scope
            || legacy::has_legacy_renamed_roots(&project, &detection_ops));
    let offers_switch = project_has_own_skills && !saved_project_scope;
    let offers_setup = has_project
        && !keeps_own_skills
        && !has_global
        && env.skills_scope.as_deref() != Some("project");
    let mut preface_lines: Vec<String> = Vec::new();

    if !options.force && !options.dry_run && env.interactive() {
        if offers_switch {
            match prompt::select_scope()? {
                prompt::ScopeChoice::Project => {
                    match scope_config::remember_project_skills(&project) {
                        Ok(Some(relative)) => {
                            preface_lines.push(scope_config::message_for_saved_path(&relative));
                        }
                        Ok(None) => {}
                        Err(failure) => preface_lines.extend(failure.guidance_lines()),
                    }
                }
                prompt::ScopeChoice::Global => {
                    let cloud =
                        init_flow::read_copilot_cloud_opt_in(&project).unwrap_or_else(|| {
                            init_flow::has_existing_managed_cloud_files(&project, &detection_ops)
                        });
                    let proceed = if !cloud {
                        true
                    } else {
                        prompt::confirm(
                            "Turn off hosted Copilot for this repo to switch to global skills? [y/N] ",
                            false,
                        )
                    };
                    if proceed {
                        let init_options = init_flow::InitOptions {
                            path: Some(project.clone()),
                            scope: Some("global".to_owned()),
                            copilot_cloud: if cloud { Some(false) } else { None },
                            ..init_flow::InitOptions::default()
                        };
                        let outcome = init_flow::run(env, &init_options)?;
                        let mut lines = preface_lines;
                        lines.extend(outcome.lines);
                        return Ok(UpdateOutcome {
                            lines,
                            plan: None,
                            exit_code: if outcome.failed > 0 { 1 } else { 0 },
                        });
                    }
                }
            }
        } else if offers_setup {
            if prompt::confirm(
                "Set up OpenSpec skills for your coding tools on this machine? [y/N] ",
                false,
            ) {
                let init_options = init_flow::InitOptions {
                    path: Some(project.clone()),
                    scope: Some("global".to_owned()),
                    ..init_flow::InitOptions::default()
                };
                let outcome = init_flow::run(env, &init_options)?;
                let mut lines = preface_lines;
                lines.extend(outcome.lines);
                return Ok(UpdateOutcome {
                    lines,
                    plan: None,
                    exit_code: if outcome.failed > 0 { 1 } else { 0 },
                });
            }
        }
    }

    if keeps_own_skills || !has_global {
        if !has_project {
            return Err(IntegrationError::new(
                "no_project",
                "No OpenSpec directory found. Run 'openspec init' first.".to_owned(),
            ));
        }
        if options.dry_run {
            let mut recorder =
                Recorder::new(project.clone(), env.home_dir().map(Path::to_path_buf));
            let mut data = run_with(env, &project, options, &mut recorder, has_global)?;
            if !options.force && (offers_switch || offers_setup) {
                let preview = if offers_setup { "setup" } else { "switch" };
                add_global_preview(env, &project, &mut data, preview, options.force)?;
            }
            let plan = finish_dry_run_plan(&recorder, data, options, offers_switch || offers_setup);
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
        let mut data = run_with(env, &project, options, &mut ops, has_global)?;
        if !preface_lines.is_empty() {
            let mut lines = preface_lines;
            lines.append(&mut data.lines);
            data.lines = lines;
        }
        if keeps_own_skills
            && has_global
            && global_snapshot
                .agents
                .iter()
                .any(|agent| agent == "universal")
        {
            let workflows = global_workflows_for(env, &data);
            let input = global_skills::GlobalInstallInput {
                tool_ids: None,
                workflows,
                version: super::OPENSPEC_TARGET_VERSION.to_owned(),
                dry_run: true,
                overwrite_edits: false,
                rewrite_current: false,
                interactive: false,
                moves_project: false,
            };
            if let Ok(result) = global_skills::install_global_skills(env, &input)
                && !result.unchanged
            {
                data.lines.push(
                    "Global skills are out of date. Run openspec update outside this project to update them."
                        .to_owned(),
                );
            }
        }
        let exit_code = if data.failures.is_empty() { 0 } else { 1 };
        return Ok(UpdateOutcome {
            lines: data.lines,
            plan: None,
            exit_code,
        });
    }

    // Global mode: project state is optional.
    if options.dry_run {
        let mut recorder = Recorder::new(project.clone(), env.home_dir().map(Path::to_path_buf));
        let mut data = if has_project {
            run_with(env, &project, options, &mut recorder, true)?
        } else {
            RunData::default()
        };
        let workflows = global_workflows_for(env, &data);
        add_global_direct_dry(env, &project, &mut data, workflows, options.force);
        let plan = finish_dry_run_plan(&recorder, data, options, false);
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
    let project_result = if has_project {
        run_with(env, &project, options, &mut ops, true)
    } else {
        Ok(RunData::default())
    };
    match project_result {
        Ok(mut data) => {
            if !preface_lines.is_empty() {
                let mut lines = preface_lines;
                lines.append(&mut data.lines);
                data.lines = lines;
            }
            let project_failed = !data.failures.is_empty();
            let workflows = global_workflows_for(env, &data);
            let refresh = refresh_global_real(env, &project, &mut data, workflows, options);
            match refresh {
                Ok(()) => {
                    let exit_code = if data.failures.is_empty() { 0 } else { 1 };
                    Ok(UpdateOutcome {
                        lines: data.lines,
                        plan: None,
                        exit_code,
                    })
                }
                Err(global_error) => {
                    if project_failed {
                        let names = failed_project_tool_names(&data);
                        return Err(IntegrationError::new(
                            "update_failed",
                            format!(
                                "OpenSpec update failed for: {}\n{}",
                                names.join(", "),
                                global_error.message
                            ),
                        ));
                    }
                    Err(global_error)
                }
            }
        }
        Err(project_error) => {
            let mut data = RunData::default();
            if !preface_lines.is_empty() {
                data.lines = preface_lines;
            }
            let workflows = global_workflows_for(env, &data);
            match refresh_global_real(env, &project, &mut data, workflows, options) {
                Ok(()) => Err(project_error),
                Err(global_error) => Err(IntegrationError::new(
                    "update_failed",
                    format!("{}\n{}", project_error.message, global_error.message),
                )),
            }
        }
    }
}

fn dedupe_notes(notes: Vec<PlanNote>) -> Vec<PlanNote> {
    let mut seen = std::collections::BTreeSet::new();
    notes
        .into_iter()
        .filter(|note| seen.insert(note.code.clone()))
        .collect()
}

fn finish_dry_run_plan(
    recorder: &Recorder,
    data: RunData,
    options: &UpdateOptions,
    offers_prompt: bool,
) -> Plan {
    let mut plan = recorder.get_plan();
    plan.notes = dedupe_notes(data.notes);
    plan.failures = data.failures;
    plan.asks = !options.force
        && (offers_prompt
            || data.devin_prompt_due
            || data.legacy_consent_due
            || data.global_approval_due);
    plan.global_skills = data.global_plan;
    plan
}

fn saved_global_workflows(env: &HostEnv) -> Vec<String> {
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
    global_skills::skill_workflows(&skills::profile_workflows(profile, custom.as_deref()))
}

fn global_workflows_for(env: &HostEnv, data: &RunData) -> Vec<String> {
    if let Some(workflows) = &data.settled_workflows {
        return workflows.clone();
    }
    saved_global_workflows(env)
}

fn add_global_preview(
    env: &HostEnv,
    plan_root: &Path,
    data: &mut RunData,
    preview: &str,
    force: bool,
) -> Result<(), IntegrationError> {
    let switch_tools = if preview == "switch" {
        let ops = RealOps::at(plan_root.to_path_buf());
        Some(detect::configured_tool_ids(plan_root, &ops))
    } else {
        None
    };
    if let Some(ids) = &switch_tools
        && ids
            .iter()
            .any(|id| !global_skills::supports_global_skills(id))
    {
        return Ok(());
    }
    let migration_workflows = if switch_tools.as_ref().is_some_and(|ids| !ids.is_empty()) {
        let ops = RealOps::at(plan_root.to_path_buf());
        compute_profile_migration(env, plan_root, &ops)?.map(|(_, workflows)| workflows)
    } else {
        None
    };
    let workflows = migration_workflows.unwrap_or_else(|| global_workflows_for(env, data));
    let input = global_skills::GlobalInstallInput {
        tool_ids: switch_tools,
        workflows,
        version: super::OPENSPEC_TARGET_VERSION.to_owned(),
        dry_run: true,
        overwrite_edits: force,
        rewrite_current: force,
        interactive: false,
        moves_project: preview == "switch",
    };
    match global_skills::install_global_skills(env, &input) {
        Ok(result) => {
            if result.unchanged {
                return Ok(());
            }
            data.global_plan = Some(GlobalSkillsPlan {
                write: GlobalWrite::Possible,
                changes: result.changes,
                tool_selection_pending: (preview == "setup").then_some(true),
            });
            Ok(())
        }
        Err(error) => {
            data.failures.push(PlanFailure {
                tool: "global-skills".to_owned(),
                error: format!(
                    "Could not update the skills for this machine: {}",
                    error.message
                ),
            });
            Ok(())
        }
    }
}

fn add_global_direct_dry(
    env: &HostEnv,
    plan_root: &Path,
    data: &mut RunData,
    workflows: Vec<String>,
    force: bool,
) {
    let input = global_skills::GlobalInstallInput {
        tool_ids: None,
        workflows,
        version: super::OPENSPEC_TARGET_VERSION.to_owned(),
        dry_run: true,
        overwrite_edits: force,
        rewrite_current: force,
        interactive: false,
        moves_project: false,
    };
    let _ = plan_root;
    match global_skills::install_global_skills(env, &input) {
        Ok(result) => {
            if result.unchanged {
                return;
            }
            let needs_approval = !force
                && result
                    .changes
                    .iter()
                    .any(|change| change.edit != global_skills::GlobalEdit::Clean);
            data.global_plan = Some(GlobalSkillsPlan {
                write: if needs_approval {
                    GlobalWrite::Possible
                } else {
                    GlobalWrite::Definite
                },
                changes: result.changes,
                tool_selection_pending: None,
            });
            if needs_approval {
                data.global_approval_due = true;
            }
            data.notes.push(PlanNote {
                code: "global-skills".to_owned(),
                message: if needs_approval {
                    "These global changes need your approval in a terminal:".to_owned()
                } else {
                    "Update will refresh these global skills:".to_owned()
                },
            });
            if !needs_approval
                && let Some(removed) =
                    global_skills::describe_removed_skills(&result.removed_skills, false)
            {
                data.notes.push(PlanNote {
                    code: "removed-skills".to_owned(),
                    message: removed,
                });
            }
        }
        Err(error) => {
            data.failures.push(PlanFailure {
                tool: "global-skills".to_owned(),
                error: format!(
                    "Could not update the skills for this machine: {}",
                    error.message
                ),
            });
        }
    }
}

fn refresh_global_real(
    env: &HostEnv,
    plan_root: &Path,
    data: &mut RunData,
    workflows: Vec<String>,
    options: &UpdateOptions,
) -> Result<(), IntegrationError> {
    let input = global_skills::GlobalInstallInput {
        tool_ids: None,
        workflows,
        version: super::OPENSPEC_TARGET_VERSION.to_owned(),
        dry_run: false,
        overwrite_edits: options.force,
        rewrite_current: options.force,
        interactive: env.interactive(),
        moves_project: false,
    };
    let _ = plan_root;
    let result = global_skills::install_global_skills(env, &input).map_err(|error| {
        IntegrationError::new(
            error.code,
            format!(
                "Could not update the skills for this machine: {}",
                error.message
            ),
        )
    })?;
    let version = super::OPENSPEC_TARGET_VERSION;
    if result.unchanged {
        data.lines.push(format!(
            "✓ The {} skills for this machine are up to date (v{version})",
            result.skills.len()
        ));
    } else if !result.skills.is_empty() {
        data.lines.push(format!(
            "✓ Updated the {} skills for this machine in ~/.agents/skills (v{version})",
            result.skills.len()
        ));
    } else {
        data.lines
            .push("Removed the skills for this machine: your profile has no workflows.".to_owned());
    }
    if !result.skills.is_empty()
        && let Some(removed) = global_skills::describe_removed_skills(&result.removed_skills, true)
    {
        data.lines.push(removed);
    }
    Ok(())
}

fn failed_project_tool_names(data: &RunData) -> Vec<String> {
    let mut names: Vec<String> = data
        .failed_tools
        .iter()
        .map(|id| {
            catalog::tool(id)
                .map(|tool| tool.name.clone())
                .unwrap_or_else(|| id.clone())
        })
        .collect();
    if names.is_empty() {
        for failure in &data.failures {
            if failure.tool != "openspec" && failure.tool != "global-skills" {
                let name = catalog::tool(&failure.tool)
                    .map(|tool| tool.name.clone())
                    .unwrap_or_else(|| failure.tool.clone());
                if !names.contains(&name) {
                    names.push(name);
                }
            }
        }
    }
    names
}

/// Display `name (error)` entries for failures in an Engine Ok outcome.
fn failed_tool_entries(data: &RunData) -> Vec<String> {
    let mut entries: Vec<String> = Vec::new();
    for failure in &data.failures {
        let name = catalog::tool(&failure.tool)
            .map(|tool| tool.name.clone())
            .unwrap_or_else(|| failure.tool.clone());
        let entry = format!("{name} ({})", failure.error);
        if !entries.iter().any(|existing| existing == &entry) {
            entries.push(entry);
        }
    }
    for id in &data.failed_tools {
        if data.failures.iter().any(|failure| failure.tool == *id) {
            continue;
        }
        let name = catalog::tool(id)
            .map(|tool| tool.name.clone())
            .unwrap_or_else(|| id.clone());
        if !entries.iter().any(|existing| existing == &name) {
            entries.push(name);
        }
    }
    entries
}

#[derive(Default)]
struct LegacyUpgradeOutcome {
    newly_configured: Vec<String>,
    workflow_overrides: Vec<(String, Vec<String>)>,
    failed_tools: Vec<String>,
}

fn after_generation_tool_ids(updated_ids: &[String]) -> Vec<String> {
    catalog::tools()
        .iter()
        .filter(|tool| !updated_ids.iter().any(|id| id == &tool.value))
        .filter(|tool| {
            legacy::legacy_roots_for_tool(&tool.value)
                .iter()
                .any(|root| root.timing == legacy::MigrationTiming::AfterGeneration)
        })
        .map(|tool| tool.value.clone())
        .collect()
}

fn run_after_generation_migrations(
    project: &Path,
    tool_ids: &[String],
    ops: &mut dyn Ops,
    data: &mut RunData,
    options: &UpdateOptions,
    removed_old: bool,
    report_kept: bool,
) {
    if tool_ids.is_empty() {
        return;
    }
    // Dry runs plan the same moves/deletions through the recorder's view;
    // real runs perform them now that replacement skills exist.
    match legacy::migrate_legacy_roots_timed(
        project,
        ops,
        legacy::MigrationTiming::AfterGeneration,
        Some(tool_ids),
        true,
        options.dry_run,
    ) {
        Ok(migrations) => {
            if !options.dry_run {
                for migration in &migrations {
                    let line = if removed_old {
                        legacy::migration_removed_old_line(migration)
                    } else {
                        legacy::migration_moved_line(migration)
                    };
                    if let Some(line) = line {
                        data.lines.push(line);
                    }
                    if report_kept && let Some(line) = legacy::kept_in_place_notice(migration) {
                        data.lines.push(line);
                    }
                }
            }
        }
        Err(error) => data.failures.push(PlanFailure {
            tool: "openspec".to_owned(),
            error: error.message,
        }),
    }
}

fn report_edited_global_prompts(env: &HostEnv, data: &mut RunData) {
    if data.edited_global_prompts_reported {
        return;
    }
    data.edited_global_prompts_reported = true;
    let edited = legacy::find_edited_global_prompts(env);
    if edited.is_empty() {
        return;
    }
    data.lines
        .extend(legacy::format_edited_global_prompts(&edited));
}

fn union_workflows_for_tools(
    tools: &[String],
    desired: &[String],
    overrides: &[(String, Vec<String>)],
) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for tool in tools {
        let effective = overrides
            .iter()
            .find(|(id, _)| id == tool)
            .map(|(_, workflows)| workflows.as_slice())
            .unwrap_or(desired);
        for workflow in effective {
            if !out.iter().any(|existing| existing == workflow) {
                out.push(workflow.clone());
            }
        }
    }
    if out.is_empty() {
        out = desired.to_vec();
    }
    out
}

fn effective_workflows_for_tool(
    tool_id: &str,
    desired: &[String],
    overrides: &[(String, Vec<String>)],
) -> Vec<String> {
    overrides
        .iter()
        .find(|(id, _)| id == tool_id)
        .map(|(_, workflows)| workflows.clone())
        .unwrap_or_else(|| desired.to_vec())
}

fn upgrade_legacy_tools(
    project: &Path,
    options: &UpdateOptions,
    ops: &mut dyn Ops,
    data: &mut RunData,
    detection: &legacy::LegacyDetection,
    can_prompt: bool,
    desired_workflows: &[String],
) -> Result<LegacyUpgradeOutcome, IntegrationError> {
    let legacy_tools = legacy::get_tools_from_legacy(detection);
    if legacy_tools.is_empty() {
        return Ok(LegacyUpgradeOutcome::default());
    }
    let configured_tools = detect::configured_tool_ids(project, ops);
    let unconfigured: Vec<String> = legacy_tools
        .iter()
        .filter(|tool| {
            !configured_tools
                .iter()
                .any(|configured| configured == *tool)
        })
        .filter(|tool| catalog::tool(tool).is_some())
        .cloned()
        .collect();
    if unconfigured.is_empty() {
        return Ok(LegacyUpgradeOutcome::default());
    }
    if !options.dry_run {
        data.lines
            .push("Tools detected from legacy artifacts:".to_owned());
        for tool_id in &unconfigured {
            let name = catalog::tool(tool_id)
                .map(|tool| tool.name.clone())
                .unwrap_or_else(|| tool_id.clone());
            data.lines.push(format!("  • {name}"));
        }
        data.lines.push(String::new());
    }
    let selected: Vec<String> = if options.force || !can_prompt {
        if !options.dry_run {
            data.lines.push(format!(
                "Setting up skills for: {}",
                unconfigured.join(", ")
            ));
        }
        unconfigured.clone()
    } else {
        let candidates: Vec<&'static Tool> = unconfigured
            .iter()
            .filter_map(|id| catalog::tool(id))
            .collect();
        let selected = super::prompt::select_legacy_tools(&candidates)?;
        if selected.is_empty() {
            if !options.dry_run {
                data.lines.push("Skipping tool setup.".to_owned());
                data.lines.push(String::new());
            }
            return Ok(LegacyUpgradeOutcome::default());
        }
        selected
    };
    let codex_prompt_workflows = legacy::get_legacy_workflow_ids_for_tool(detection, "codex");
    let inferred_codex: Vec<String> = if codex_prompt_workflows.is_empty() {
        Vec::new()
    } else {
        let base = skills::profile_workflows(Profile::Custom, Some(&codex_prompt_workflows));
        global_skills::skill_workflows(&base)
    };
    // The shared install gives Codex its inferred workflows when it is part
    // of the upgraded set, but the override is recorded only when Codex was
    // actually selected (pinned `upgradeLegacyTools`).
    let mut install_overrides: Vec<(String, Vec<String>)> = Vec::new();
    if !inferred_codex.is_empty() {
        install_overrides.push(("codex".to_owned(), inferred_codex.clone()));
    }
    let mut all_tools = configured_tools.clone();
    for id in &selected {
        if !all_tools.iter().any(|existing| existing == id) {
            all_tools.push(id.clone());
        }
    }
    let union_workflows =
        union_workflows_for_tools(&all_tools, desired_workflows, &install_overrides);
    let tool_refs: Vec<&'static Tool> = all_tools
        .iter()
        .filter_map(|id| catalog::tool(id))
        .collect();
    let mut outcome = LegacyUpgradeOutcome::default();
    match skills::install_shared_skills(project, &tool_refs, &union_workflows, ops) {
        Ok(install) => {
            for tool_id in &selected {
                let failure = install
                    .failures
                    .iter()
                    .find(|failure| failure.tool == *tool_id);
                if let Some(failure) = failure {
                    data.failures.push(PlanFailure {
                        tool: tool_id.clone(),
                        error: failure.error.clone(),
                    });
                    data.failed_tools.insert(tool_id.clone());
                    outcome.failed_tools.push(tool_id.clone());
                } else {
                    // Pinned `upgradeLegacyTools` records every successfully set
                    // up legacy tool, whether or not this run could prompt.
                    outcome.newly_configured.push(tool_id.clone());
                    if tool_id == "codex" && !inferred_codex.is_empty() {
                        outcome
                            .workflow_overrides
                            .push(("codex".to_owned(), inferred_codex.clone()));
                    }
                }
            }
        }
        Err(error) => {
            let message = format!(
                "the shared skills in .agents/skills could not be written: {}",
                error.message
            );
            for tool_id in &selected {
                data.failures.push(PlanFailure {
                    tool: tool_id.clone(),
                    error: message.clone(),
                });
                data.failed_tools.insert(tool_id.clone());
                outcome.failed_tools.push(tool_id.clone());
            }
        }
    }
    let successful: Vec<String> = selected
        .iter()
        .filter(|tool_id| !outcome.failed_tools.iter().any(|failed| failed == *tool_id))
        .cloned()
        .collect();
    for tool_id in successful {
        run_after_generation_migrations(project, &[tool_id], ops, data, options, false, true);
    }
    Ok(outcome)
}

fn perform_immediate_legacy_cleanup(
    project: &Path,
    detection: &legacy::LegacyDetection,
    failed_tools: &[String],
    ops: &mut dyn Ops,
    data: &mut RunData,
    options: &UpdateOptions,
) -> Result<(), IntegrationError> {
    let immediate =
        legacy::omit_tool_legacy_artifacts(&legacy::omit_global_prompts(detection), failed_tools);
    if !immediate.has_artifacts() {
        return Ok(());
    }
    match legacy::cleanup_detected(project, &immediate, ops) {
        Ok(report) => {
            let summary = legacy::format_cleanup_summary(&report);
            if !summary.is_empty() && !options.dry_run {
                data.lines.push(String::new());
                data.lines.extend(summary.lines().map(str::to_owned));
                data.lines.push(String::new());
            }
        }
        Err(error) => data.failures.push(PlanFailure {
            tool: "openspec".to_owned(),
            error: error.message,
        }),
    }
    Ok(())
}

fn perform_deferred_global_prompt_cleanup(
    env: &HostEnv,
    project: &Path,
    prompts: &[legacy::GlobalPromptMatch],
    ops: &mut dyn Ops,
    data: &mut RunData,
    options: &UpdateOptions,
) -> Result<(), IntegrationError> {
    if prompts.is_empty() {
        return Ok(());
    }
    let available = legacy::scan_installed_workflows_for_codex(project, ops);
    let removable: Vec<legacy::GlobalPromptMatch> = prompts
        .iter()
        .filter(|prompt| {
            prompt
                .workflow_ids
                .iter()
                .all(|workflow| available.iter().any(|item| item == workflow))
        })
        .cloned()
        .collect();
    let blocked: Vec<legacy::GlobalPromptMatch> = prompts
        .iter()
        .filter(|prompt| !removable.iter().any(|item| item.path == prompt.path))
        .cloned()
        .collect();
    if !removable.is_empty() {
        let detection = legacy::LegacyDetection {
            global_prompts: removable,
            ..legacy::LegacyDetection::default()
        };
        match legacy::cleanup_detected(project, &detection, ops) {
            Ok(report) => {
                let summary = legacy::format_cleanup_summary(&report);
                if !summary.is_empty() && !options.dry_run {
                    data.lines.push(String::new());
                    data.lines.extend(summary.lines().map(str::to_owned));
                    data.lines.push(String::new());
                }
            }
            Err(error) => data.failures.push(PlanFailure {
                tool: "openspec".to_owned(),
                error: error.message,
            }),
        }
        if !options.dry_run {
            report_edited_global_prompts(env, data);
        }
    }
    if !blocked.is_empty() && !options.dry_run {
        data.lines
            .push("Preserved deferred global prompts without replacement skills:".to_owned());
        for prompt in blocked {
            data.lines
                .push(format!("  - {}: {}", prompt.tool_id, prompt.path));
        }
        data.lines.push(String::new());
    }
    Ok(())
}

fn onboarding_lines(
    newly_configured: &[String],
    desired_workflows: &[String],
    overrides: &[(String, Vec<String>)],
) -> Vec<String> {
    if newly_configured.is_empty() {
        return Vec::new();
    }
    let mut installed: Vec<String> = Vec::new();
    for tool in newly_configured {
        for workflow in effective_workflows_for_tool(tool, desired_workflows, overrides) {
            if !installed.iter().any(|item| item == &workflow) {
                installed.push(workflow);
            }
        }
    }
    let entries: [(&str, &str, &str); 4] = [
        ("propose", "openspec-propose", "Start a change"),
        ("new", "openspec-new-change", "Scaffold a change"),
        ("continue", "openspec-continue-change", "Next artifact"),
        ("apply", "openspec-apply-change", "Implement tasks"),
    ];
    let mut rendered: Vec<(String, String)> = Vec::new();
    for (workflow, skill_name, description) in entries {
        if !installed.iter().any(|item| item == workflow) {
            continue;
        }
        let mut forms: Vec<String> = Vec::new();
        for tool_id in newly_configured {
            let base = catalog::tool(tool_id)
                .map(|tool| tool.value.as_str())
                .unwrap_or(tool_id.as_str());
            let form = if base == "codex" {
                format!("${skill_name}")
            } else if base == "kimi" {
                format!("/skill:{skill_name}")
            } else if matches!(base, "gsd" | "rovodev" | "codeassistant") {
                format!("the {skill_name} skill")
            } else if matches!(base, "kimi-code") {
                format!("/skill:{skill_name}")
            } else {
                format!("/{skill_name}")
            };
            if !forms.iter().any(|existing| existing == &form) {
                forms.push(form);
            }
        }
        let reference = if forms.len() == 1 {
            forms.remove(0)
        } else {
            format!("the {skill_name} skill")
        };
        rendered.push((reference, description.to_owned()));
    }
    let mut lines = Vec::new();
    lines.push(String::new());
    if !rendered.is_empty() {
        let width = rendered
            .iter()
            .map(|(reference, _)| reference.len())
            .max()
            .unwrap_or(0);
        lines.push("Getting started:".to_owned());
        for (reference, description) in rendered {
            lines.push(format!("  {reference:<width$}  {description}"));
        }
        lines.push(String::new());
    }
    lines.push("Learn more: https://github.com/Fission-AI/OpenSpec".to_owned());
    lines
}

#[derive(Default)]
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
    settled_workflows: Option<Vec<String>>,
    global_plan: Option<GlobalSkillsPlan>,
    global_approval_due: bool,
    newly_configured_tools: Vec<String>,
    workflow_overrides: Vec<(String, Vec<String>)>,
    edited_global_prompts_reported: bool,
}

fn run_with(
    env: &HostEnv,
    project: &Path,
    options: &UpdateOptions,
    ops: &mut dyn Ops,
    has_global_skills: bool,
) -> Result<RunData, IntegrationError> {
    let mut data = RunData::default();
    let _ = has_global_skills;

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
    let migrated = match legacy::migrate_legacy_roots_timed(
        project,
        ops,
        legacy::MigrationTiming::BeforeGeneration,
        None,
        devin_allowed,
        options.dry_run,
    ) {
        Ok(migrations) => migrations,
        Err(error) => {
            data.failures.push(PlanFailure {
                tool: "openspec".to_owned(),
                error: error.message,
            });
            Vec::new()
        }
    };
    if !options.dry_run {
        for migration in &migrated {
            if let Some(line) = legacy::migration_moved_line(migration) {
                data.lines.push(line);
            }
            if let Some(line) = legacy::kept_in_place_notice(migration) {
                data.lines.push(line);
            }
        }
    } else if migrated.iter().any(|migration| migration.needs_consent) {
        data.notes.push(PlanNote {
            code: "legacy-tool-directories".to_owned(),
            message: "Moves out of a renamed tool directory are listed as a non-interactive update makes them. At a terminal, update asks first, and declining leaves those files where they are.".to_owned(),
        });
    }

    // One-time profile migration (global config only, extend-mode update).
    let migration = compute_profile_migration(env, project, ops)?;
    let workflows = resolve_workflows(env, project, migration.as_ref())?;
    data.settled_workflows = Some(global_skills::skill_workflows(&workflows));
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

    // Legacy artifacts + global Codex prompts gate (all-or-nothing consent).
    let legacy_detection = legacy::detect_legacy_with_global(project, env, ops);
    let has_global_prompts = legacy_detection.has_global_prompts();
    let has_project_removals = legacy_detection.has_removals();
    let project_files_unedited = legacy_detection.project_files_unedited(options.force);
    data.legacy_consent_due = !options.force
        && legacy_detection.has_artifacts()
        && (has_global_prompts || !project_files_unedited);
    let mut deferred_global_prompts: Vec<legacy::GlobalPromptMatch> = Vec::new();
    let mut skip_legacy_sweep = false;
    if options.force && !options.dry_run {
        report_edited_global_prompts(env, &mut data);
    }
    if legacy_detection.has_artifacts() && !options.dry_run {
        let immediate_summary =
            legacy::format_detection_summary(&legacy::omit_global_prompts(&legacy_detection));
        let deferred_summary =
            legacy::format_deferred_global_prompt_summary(&legacy_detection.global_prompts);
        if !immediate_summary.is_empty() || !deferred_summary.is_empty() {
            data.lines.push(String::new());
            if !immediate_summary.is_empty() {
                data.lines
                    .extend(immediate_summary.lines().map(str::to_owned));
                data.lines.push(String::new());
            }
            if !deferred_summary.is_empty() {
                data.lines
                    .extend(deferred_summary.lines().map(str::to_owned));
                data.lines.push(String::new());
            }
        }
    }
    let should_prompt_now = !options.force && !options.dry_run && env.interactive();
    let prompt_condition = has_global_prompts || !project_files_unedited;
    let prompt_for_cleanup = prompt_condition && should_prompt_now;
    let remove_without_prompt = project_files_unedited && !prompt_for_cleanup;
    let desired_skill_workflows = data
        .settled_workflows
        .clone()
        .unwrap_or_else(|| global_skills::skill_workflows(&workflows));
    let mut legacy_upgrade = LegacyUpgradeOutcome::default();
    if legacy_detection.has_artifacts() {
        if options.force || remove_without_prompt {
            let upgrade_detection = if remove_without_prompt && !options.force {
                legacy::omit_global_prompts(&legacy_detection)
            } else {
                legacy_detection.clone()
            };
            legacy_upgrade = upgrade_legacy_tools(
                project,
                options,
                ops,
                &mut data,
                &upgrade_detection,
                false,
                &desired_skill_workflows,
            )?;
            if remove_without_prompt && !legacy_upgrade.failed_tools.is_empty() {
                skip_legacy_sweep = has_project_removals;
                if !options.dry_run {
                    data.lines.push("⚠ Kept the earlier release files because a tool failed to set up. Fix it and run update again.".to_owned());
                }
            } else {
                if remove_without_prompt && !options.dry_run {
                    data.lines.push("These are unchanged files from an earlier OpenSpec release, so update removes them.".to_owned());
                    data.lines.push(String::new());
                }
                perform_immediate_legacy_cleanup(
                    project,
                    &legacy_detection,
                    &legacy_upgrade.failed_tools,
                    ops,
                    &mut data,
                    options,
                )?;
                if remove_without_prompt && has_global_prompts {
                    if !options.dry_run {
                        data.lines.push(format!(
                        "Left {} OpenSpec prompt file(s) in your home folder: other projects may still use them. Run \"openspec update --force\" to remove them.",
                        legacy_detection.global_prompts.len()
                    ));
                    }
                } else {
                    deferred_global_prompts = legacy_detection.global_prompts.clone();
                }
            }
        } else if !prompt_for_cleanup {
            skip_legacy_sweep = has_project_removals;
            if !options.dry_run {
                data.lines.push(LEGACY_CONSENT_WARNING.to_owned());
                data.lines.push(String::new());
            }
            data.notes.push(PlanNote {
                code: "legacy-artifacts".to_owned(),
                message: LEGACY_CONSENT_NOTE.to_owned(),
            });
        } else {
            if super::prompt::confirm(LEGACY_PROMPT, true) {
                legacy_upgrade = upgrade_legacy_tools(
                    project,
                    options,
                    ops,
                    &mut data,
                    &legacy_detection,
                    true,
                    &desired_skill_workflows,
                )?;
                perform_immediate_legacy_cleanup(
                    project,
                    &legacy_detection,
                    &legacy_upgrade.failed_tools,
                    ops,
                    &mut data,
                    options,
                )?;
                deferred_global_prompts = legacy_detection.global_prompts.clone();
            } else {
                skip_legacy_sweep = has_project_removals;
                if !options.dry_run {
                    data.lines.push(LEGACY_DECLINE.to_owned());
                    data.lines.push(String::new());
                }
            }
        }
    }
    data.newly_configured_tools = legacy_upgrade.newly_configured.clone();
    data.workflow_overrides = legacy_upgrade.workflow_overrides.clone();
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
        if !data.failures.is_empty() || !data.failed_tools.is_empty() {
            if !options.dry_run {
                let entries = failed_tool_entries(&data);
                data.lines.push(format!("✗ Failed: {}", entries.join(", ")));
            }
            return Ok(data);
        }
        if !deferred_global_prompts.is_empty() {
            perform_deferred_global_prompt_cleanup(
                env,
                project,
                &deferred_global_prompts,
                ops,
                &mut data,
                options,
            )?;
        }
        if !options.dry_run && !has_global_skills {
            data.lines.push("No configured tools found.".to_owned());
            data.lines
                .push("Run \"openspec init\" to set up tools.".to_owned());
        }
        return Ok(data);
    }

    let target_list = skills::format_target_list(&configured);
    let target_stale =
        ops.read(&detect::target_list_path(project)).ok() != Some(target_list.clone());

    let workflow_overrides = data.workflow_overrides.clone();
    let mut tools_to_update: Vec<String> = if options.force {
        configured.iter().map(|tool| tool.value.clone()).collect()
    } else {
        configured
            .iter()
            .filter(|tool| {
                let effective = effective_workflows_for_tool(
                    &tool.value,
                    &desired_skill_workflows,
                    &workflow_overrides,
                );
                target_stale
                    || skills::skill_files_drift(project, tool, &effective, ops)
                    || missing_link(project, tool, &effective, ops)
                    || extra_skills(project, tool, &effective, ops)
                    || !adapters::classify_command_files(project, &tool.value, ops)
                        .removed
                        .is_empty()
            })
            .map(|tool| tool.value.clone())
            .collect()
    };
    tools_to_update.sort();
    tools_to_update.dedup();

    if !options.force && tools_to_update.is_empty() && data.newly_configured_tools.is_empty() {
        if !data.failures.is_empty() || !data.failed_tools.is_empty() {
            // A failed legacy upgrade must not look like an up-to-date run:
            // report the failed tool/error and leave stale cleanup/sweep alone.
            if !options.dry_run {
                let entries = failed_tool_entries(&data);
                data.lines.push(format!("✗ Failed: {}", entries.join(", ")));
            }
            return Ok(data);
        }
        if !deferred_global_prompts.is_empty() {
            perform_deferred_global_prompt_cleanup(
                env,
                project,
                &deferred_global_prompts,
                ops,
                &mut data,
                options,
            )?;
        }
        let stragglers = after_generation_tool_ids(&[]);
        run_after_generation_migrations(project, &stragglers, ops, &mut data, options, true, false);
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

    if !options.force
        && tools_to_update.is_empty()
        && !data.newly_configured_tools.is_empty()
        && !options.dry_run
    {
        data.lines
            .push("No additional refresh needed after legacy migration.".to_owned());
    }

    // Drift reasons for the per-tool plan line (I5-UPD-09/DRIFT-01).
    data.drifted_tools = tools_to_update
        .iter()
        .filter(|tool_id| {
            let effective = effective_workflows_for_tool(
                tool_id,
                &desired_skill_workflows,
                &workflow_overrides,
            );
            catalog::tool(tool_id)
                .map(|tool| skills::skill_files_drift(project, tool, &effective, ops))
                .unwrap_or(false)
        })
        .cloned()
        .collect();

    // Refresh the shared copy, links and `.openspec-target` for every set-up
    // tool, then reconcile generated command files for the tools being updated.
    let configured_ids: Vec<String> = configured.iter().map(|tool| tool.value.clone()).collect();
    let shared_workflows = union_workflows_for_tools(
        &configured_ids,
        &desired_skill_workflows,
        &workflow_overrides,
    );
    let install = match skills::install_shared_skills(project, &configured, &shared_workflows, ops)
    {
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

    let updated_successfully: Vec<String> = tools_to_update
        .iter()
        .filter(|tool_id| {
            !data.failed_tools.contains(*tool_id)
                && !data
                    .failures
                    .iter()
                    .any(|failure| failure.tool == **tool_id)
        })
        .cloned()
        .collect();
    for tool_id in &updated_successfully {
        run_after_generation_migrations(
            project,
            std::slice::from_ref(tool_id),
            ops,
            &mut data,
            options,
            false,
            true,
        );
    }
    if data.failed_tools.is_empty() && data.failures.is_empty() {
        let stragglers = after_generation_tool_ids(&updated_successfully);
        run_after_generation_migrations(project, &stragglers, ops, &mut data, options, true, true);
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

    if !deferred_global_prompts.is_empty() {
        perform_deferred_global_prompt_cleanup(
            env,
            project,
            &deferred_global_prompts,
            ops,
            &mut data,
            options,
        )?;
    }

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
        if !data.newly_configured_tools.is_empty() {
            let onboarding = onboarding_lines(
                &data.newly_configured_tools,
                &desired_skill_workflows,
                &data.workflow_overrides,
            );
            data.lines.extend(onboarding);
        }
        push_profile_notes(&mut data, project, &configured, &workflows, env)?;
        let affected_ids: Vec<&str> = data
            .newly_configured_tools
            .iter()
            .map(String::as_str)
            .chain(updated_successfully.iter().map(String::as_str))
            .collect();
        if affected_ids
            .iter()
            .filter_map(|id| catalog::tool(id))
            .any(|tool| tool.requires_ide_restart)
        {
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
    if super::global_config_is_unreadable(env) {
        return Ok(None);
    }
    let Some(path) = env.global_config_path() else {
        return Ok(None);
    };
    let value = if path.exists() {
        match super::read_regular_text(&path)
            .and_then(|text| serde_json::from_str::<serde_json::Value>(&text).ok())
        {
            Some(value) if value.is_object() => value,
            _ => return Ok(None),
        }
    } else {
        serde_json::json!({})
    };
    if value.get("profile").is_some() {
        return Ok(None);
    }
    let tools = detect::available_tools(project, ops);
    let installed = skills::scan_installed_workflows_for_migration(project, &tools, ops);
    if installed.is_empty() {
        return Ok(None);
    }
    let is_core = installed.len() == skills::CORE_WORKFLOWS.len()
        && skills::CORE_WORKFLOWS
            .iter()
            .all(|core| installed.iter().any(|workflow| workflow == core));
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
    let mut roots: Vec<String> = legacy::legacy_roots_for_tool(&tool.value)
        .into_iter()
        .map(|root| root.from.to_owned())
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
    let Some(target) = legacy::legacy_roots_for_tool(&tool.value)
        .into_iter()
        .find(|legacy| legacy.from == root)
        .map(|legacy| legacy.to.to_owned())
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

    #[test]
    fn failed_project_tool_names_maps_display_names() {
        let mut data = RunData::default();
        data.failed_tools.insert("claude".to_owned());
        data.failed_tools.insert("codex".to_owned());
        assert_eq!(
            failed_project_tool_names(&data),
            vec!["Claude Code".to_owned(), "Codex".to_owned()]
        );
        data.failed_tools.clear();
        data.failures.push(PlanFailure {
            tool: "claude".to_owned(),
            error: "boom".to_owned(),
        });
        assert_eq!(
            failed_project_tool_names(&data),
            vec!["Claude Code".to_owned()]
        );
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
