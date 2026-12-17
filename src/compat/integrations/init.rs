//! `init` — the pinned noninteractive skills-only integration flow
//! (I5-INIT-01..22, I17 global scope).
//!
//! Project scope installs into `.agents/skills`; global scope installs the
//! machine-wide skill set in `~/.agents/skills` and each supported tool's global
//! directory. `--tools none` still creates the structure and config.

use std::{
    fs,
    path::{Path, PathBuf},
};

use super::{
    HostEnv, IntegrationError, OPENSPEC_DIR_NAME, assets,
    catalog::{self, Tool},
    detect, global_skills, legacy,
    plan::{Ops, RealOps},
    scope_config,
    skills::{self, Profile},
};
use saphyr::{LoadableYamlNode, ScalarOwned, YamlOwned};

const MAX_CONTEXT_SIZE: usize = 50 * 1024;

/// `init` command-line options after the facade's flag parsing.
#[derive(Debug, Clone, Default)]
pub struct InitOptions {
    pub path: Option<PathBuf>,
    pub tools: Option<String>,
    pub language: Option<String>,
    pub force: bool,
    pub profile: Option<String>,
    pub no_animation: bool,
    pub copilot_cloud: Option<bool>,
    pub scope: Option<String>,
}

/// The rendered result the command layer prints.
#[derive(Debug, Clone, Default)]
pub struct InitOutcome {
    pub lines: Vec<String>,
    /// Warnings/banners the command layer prints on stderr.
    pub stderr_lines: Vec<String>,
    pub created: usize,
    pub refreshed: usize,
    pub failed: usize,
    pub skills: usize,
    pub removed_commands: usize,
    pub config_created: bool,
    pub extend_mode: bool,
}

pub fn run(env: &HostEnv, options: &InitOptions) -> Result<InitOutcome, IntegrationError> {
    let target = options.path.clone().unwrap_or_else(cwd);
    let mut lines = Vec::new();

    // Fast validation before any mutation (I5-INIT-01/10/14). An explicit
    // `--tools` list is validated here too, before a missing target is created.
    let language = validate_language(options.language.as_deref())?;
    let profile = parse_profile(options.profile.as_deref())?;
    if let Some(scope) = options.scope.as_deref()
        && !matches!(scope, "global" | "project")
    {
        return Err(IntegrationError::new(
            "invalid_scope",
            format!("Invalid --scope \"{scope}\". Use global or project."),
        ));
    }
    let explicit_tools = match options.tools.as_deref() {
        Some(raw) => Some(resolve_selected_tools(Some(raw), &[])?),
        None => None,
    };

    // Path preflight: a missing directory is announced/created; a file fails.
    if !target.exists() {
        lines.push(format!("Creating directory {}", target.display()));
        fs::create_dir_all(&target)
            .map_err(|error| IntegrationError::io("path_create_failed", &target, &error))?;
    }
    if !target.is_dir() {
        return Err(IntegrationError::new(
            "path_is_file",
            format!("Target path is not a directory: {}", target.display()),
        ));
    }
    let project = fs::canonicalize(&target).unwrap_or(target.clone());

    let openspec = project.join(OPENSPEC_DIR_NAME);
    for path in [
        openspec.clone(),
        openspec.join("specs"),
        openspec.join("changes"),
        openspec.join("changes").join("archive"),
    ] {
        guard_managed(&project, &path)?;
    }
    for path in [openspec.join("config.yaml"), openspec.join("config.yml")] {
        guard_managed_file(&project, &path)?;
    }
    guard_managed(&project, &project.join(".agents"))?;
    let extend_mode = openspec.is_dir();

    // INIT-03 pointer guard: a config-only `store:` repo installs integrations
    // only; a subdirectory of a pointer repo refuses; a malformed pointer
    // refuses before any write.
    let mut integrations_only = false;
    if let Some(root) = super::pointer::find_repo_planning_root(&project) {
        let classification = super::pointer::classify(&root);
        if !classification.has_planning_shape {
            match classification.pointer {
                super::pointer::Pointer::Malformed(reason) => {
                    return Err(IntegrationError::new(
                        "store_pointer_invalid",
                        format!(
                            "The store declaration in {} is invalid ({}). Fix or remove the store: line before running openspec init.",
                            classification
                                .config_path
                                .as_deref()
                                .unwrap_or(Path::new("openspec/config.yaml"))
                                .display(),
                            super::pointer::store_pointer_problem(reason)
                        ),
                    ));
                }
                super::pointer::Pointer::Value(store) => {
                    if super::pointer::normalize_path(&root)
                        != super::pointer::normalize_path(&project)
                    {
                        return Err(IntegrationError::new(
                            "store_pointer_subdirectory",
                            format!(
                                "This repo's planning is externalized to store '{}' ({}). Run openspec init from the pointer repo root to install integrations.",
                                store,
                                classification
                                    .config_path
                                    .as_deref()
                                    .unwrap_or(Path::new("openspec/config.yaml"))
                                    .display()
                            ),
                        ));
                    }
                    integrations_only = true;
                }
                super::pointer::Pointer::Missing => {}
            }
        }
    }
    if integrations_only {
        if language.is_some() {
            return Err(IntegrationError::new(
                "store_pointer_language",
                "--language cannot update an external store through a pointer repo. Run init in the store root, or edit the store config directly.",
            ));
        }
        super::remember_project(env, &project);
    } else if let Some(language) = &language {
        // Pinned `assertLanguageCanBeApplied`: validate before scope resolution,
        // global setup and legacy cleanup mutate anything.
        assert_language_can_be_applied(&project, &openspec, language)?;
    }

    // Tool detection is project-local only.
    let mut ops = RealOps::at(project.clone());
    let detected = detect::available_tools(&project, &ops);
    let configured_before: Vec<String> = detect::configured_tool_ids(&project, &ops);
    let was_configured = |tool: &str| configured_before.iter().any(|id| id == tool);

    let has_project_skills = global_skills::project_has_own_skills(env, &project, &ops);
    let resolution = resolve_skill_scope(
        env,
        options,
        &project,
        &detected,
        has_project_skills,
        explicit_tools.as_deref(),
    )?;
    let mut picked_tools: Option<Vec<String>> = None;
    if resolution.scope == "global" {
        let mut pending_lines: Vec<String> = Vec::new();
        let outcome = set_up_with_global_skills(
            env,
            &project,
            &openspec,
            options,
            language.as_deref(),
            &profile,
            extend_mode,
            integrations_only,
            &detected,
            &configured_before,
            has_project_skills,
            resolution.scope_is_default,
            explicit_tools.as_deref(),
            &mut pending_lines,
        );
        match outcome {
            Ok(GlobalSetupFlow::Done(mut global_outcome)) => {
                let mut lines = pending_lines;
                lines.append(&mut global_outcome.lines);
                global_outcome.lines = lines;
                super::remember_project(env, &project);
                return Ok(global_outcome);
            }
            Ok(GlobalSetupFlow::FallbackToProject(ids)) => {
                picked_tools = Some(ids);
            }
            Err(error) => {
                for line in pending_lines {
                    println!("{line}");
                }
                return Err(error);
            }
        }
    }

    let mut legacy_report = legacy::LegacyReport::default();
    let mut deferred_global_prompts: Vec<legacy::GlobalPromptMatch> = Vec::new();
    if !integrations_only {
        let detection = legacy::detect_legacy_with_global(&project, env, &ops);
        if detection.has_artifacts() {
            let immediate = legacy::omit_global_prompts(&detection);
            let immediate_summary = legacy::format_detection_summary(&immediate);
            if !immediate_summary.is_empty() {
                println!();
                println!("{immediate_summary}");
                println!();
            }
            let deferred_summary =
                legacy::format_deferred_global_prompt_summary(&detection.global_prompts);
            if !deferred_summary.is_empty() {
                println!("{deferred_summary}");
                println!();
            }
            let can_prompt = options.tools.is_none() && env.interactive();
            let proceed = if options.force || !can_prompt {
                true
            } else {
                super::prompt::confirm("Upgrade and clean up legacy files? [Y/n] ", true)
            };
            if !proceed {
                return Ok(InitOutcome {
                    lines: vec![
                        "Initialization cancelled.".to_owned(),
                        "Run with --force to skip this prompt, or manually remove legacy files."
                            .to_owned(),
                    ],
                    ..InitOutcome::default()
                });
            }
            legacy_report = legacy::cleanup_detected(&project, &immediate, &mut ops)?;
            deferred_global_prompts = detection.global_prompts.clone();
        }
    }

    let selected_ids = match picked_tools {
        Some(ids) => ids,
        None => match explicit_tools {
            Some(ids) => ids,
            None if env.interactive() => super::prompt::pick_tools(
                &project,
                &detected,
                &configured_before,
                env,
                extend_mode,
            )?,
            None => resolve_selected_tools(None, &detected)?,
        },
    };
    let selected: Vec<&'static Tool> = selected_ids
        .iter()
        .filter_map(|id| catalog::tool(id))
        .collect();

    if extend_mode {
        // Record before later setup steps so an interrupted/failed run still
        // notes the project (INIT-19).
        super::remember_project(env, &project);
    }

    // Before-generation former-root migrations (kimi/devin). After-generation
    // roots (codex/antigravity) run once replacement skills exist below.
    let mut migration_lines: Vec<String> = Vec::new();
    let before_migrations = legacy::migrate_legacy_roots_timed(
        &project,
        &mut ops,
        legacy::MigrationTiming::BeforeGeneration,
        None,
        true,
        false,
    )?;
    for migration in &before_migrations {
        if let Some(line) = legacy::migration_moved_line(migration) {
            migration_lines.push(line);
        }
        if let Some(line) = legacy::kept_in_place_notice(migration) {
            migration_lines.push(line);
        }
    }

    // One-time profile migration (global config only, extend mode) runs before
    // workflow resolution and generation so the saved profile drives both.
    let migration_line = if extend_mode {
        migrate_profile_if_needed(env, &project, &ops)?
    } else {
        None
    };

    // Structure + anchors (never for a pointer repo).
    if !integrations_only {
        create_structure(&project, &openspec)?;
        if !extend_mode {
            super::remember_project(env, &project);
        }
    }

    // Shared skills, links and `.openspec-target`.
    let workflows = resolve_workflows(&profile, env)?;
    let setup_ids: Vec<String> = if selected.is_empty() {
        Vec::new()
    } else {
        let mut ids: Vec<String> = selected.iter().map(|tool| tool.value.clone()).collect();
        for id in &configured_before {
            if !ids.contains(id) {
                ids.push(id.clone());
            }
        }
        ids
    };
    let setup_tools: Vec<&'static Tool> = setup_ids
        .iter()
        .filter_map(|id| catalog::tool(id))
        .collect();
    let install = skills::install_shared_skills(&project, &setup_tools, &workflows, &mut ops)?;
    let _ = install.kept;

    // Delete generated 1.x command files for every selected/adapter-backed tool.
    let mut removed_commands = 0usize;
    let mut kept_commands: Vec<String> = Vec::new();
    for tool in &setup_tools {
        if !super::adapters::is_adapter_backed(&tool.value) {
            continue;
        }
        let reconciled = super::adapters::reconcile_command_files(&project, &tool.value, &mut ops)?;
        removed_commands += reconciled.removed.len();
        kept_commands.extend(reconciled.kept);
        kept_commands.extend(reconciled.unchecked);
        super::adapters::prune_empty_parents(&project, &reconciled.removed);
    }

    // After-generation former-root migrations run for successfully generated
    // tools now that their replacement skills exist (codex/antigravity).
    let failed_tool_ids: Vec<String> = install
        .failures
        .iter()
        .map(|failure| failure.tool.clone())
        .collect();
    let migrated_tools: Vec<String> = selected_ids
        .iter()
        .filter(|id| !failed_tool_ids.iter().any(|failed| failed == *id))
        .cloned()
        .collect();
    let after_migrations = legacy::migrate_legacy_roots_timed(
        &project,
        &mut ops,
        legacy::MigrationTiming::AfterGeneration,
        Some(&migrated_tools),
        true,
        false,
    )?;
    for migration in &after_migrations {
        if let Some(line) = legacy::migration_moved_line(migration) {
            migration_lines.push(line);
        }
        if let Some(line) = legacy::kept_in_place_notice(migration) {
            migration_lines.push(line);
        }
    }

    let mut finalize_lines: Vec<String> = Vec::new();
    if !deferred_global_prompts.is_empty() {
        let available = legacy::scan_installed_workflows_for_codex(&project, &ops);
        let removable: Vec<legacy::GlobalPromptMatch> = deferred_global_prompts
            .iter()
            .filter(|prompt| {
                prompt
                    .workflow_ids
                    .iter()
                    .all(|workflow| available.iter().any(|item| item == workflow))
            })
            .cloned()
            .collect();
        let blocked: Vec<legacy::GlobalPromptMatch> = deferred_global_prompts
            .iter()
            .filter(|prompt| !removable.iter().any(|match_| match_.path == prompt.path))
            .cloned()
            .collect();
        if !removable.is_empty() {
            let selected_detection = legacy::LegacyDetection {
                global_prompts: removable,
                ..legacy::LegacyDetection::default()
            };
            let report = legacy::cleanup_detected(&project, &selected_detection, &mut ops)?;
            let summary = legacy::format_cleanup_summary(&report);
            if !summary.is_empty() {
                finalize_lines.extend(summary.lines().map(str::to_owned));
                finalize_lines.push(String::new());
            }
        }
        if !blocked.is_empty() {
            finalize_lines
                .push("Preserved deferred global prompts without replacement skills:".to_owned());
            for prompt in blocked {
                finalize_lines.push(format!("  - {}: {}", prompt.tool_id, prompt.path));
            }
            finalize_lines.push(String::new());
        }
    }

    // Retired tools.
    let retired = legacy::cleanup_retired(&project, &mut ops)?;

    // GitHub Copilot cloud files (opt-in with pinned precedence).
    let copilot = resolve_copilot_decision(env, &project, &selected, options.copilot_cloud)?;
    let mut copilot_removed = 0usize;
    if copilot.write {
        write_copilot_files(&project, &mut ops)?;
    } else if copilot.opted_out {
        copilot_removed = remove_copilot_files(&project, &mut ops)?;
    }

    // Config: only when neither YAML config exists; preserve existing bytes.
    // A pointer repo already has the config that declares its store.
    let scope_explicit = options.scope.as_deref() == Some("project");
    let tool_setup_failed = !install.failures.is_empty();
    let save_scope = scope_explicit && !selected.is_empty() && !tool_setup_failed;
    let config_status = if integrations_only {
        existing_config_status(&openspec)
    } else {
        create_config(
            &project,
            &openspec,
            language.as_deref(),
            save_scope && !integrations_only,
        )?
    };
    if !integrations_only {
        if let Some(persist) = copilot.persist {
            // Best-effort, as the pinned init does.
            let _ = persist_copilot_opt_in(&project, persist);
        }
    }

    let mut scope_messages: Vec<String> = Vec::new();
    if save_scope {
        if integrations_only {
            scope_messages.push(scope_config::SKIPPED_POINTER_SCOPE_MESSAGE.to_owned());
        } else {
            match &config_status {
                ConfigStatus::Created => {
                    scope_messages
                        .push(scope_config::message_for_saved_path("openspec/config.yaml"));
                }
                ConfigStatus::Exists(_) | ConfigStatus::Skipped => {
                    match scope_config::remember_project_skills(&project) {
                        Ok(Some(relative)) => {
                            scope_messages.push(scope_config::message_for_saved_path(&relative));
                        }
                        Ok(None) => {}
                        Err(failure) => scope_messages.extend(failure.guidance_lines()),
                    }
                }
            }
        }
    }

    // Output.
    let mut failed_ids: Vec<&str> = install
        .failures
        .iter()
        .map(|failure| failure.tool.as_str())
        .collect();
    failed_ids.sort_unstable();
    failed_ids.dedup();
    let created: Vec<&Tool> = selected
        .iter()
        .copied()
        .filter(|tool| !was_configured(&tool.value))
        .filter(|tool| !failed_ids.contains(&tool.value.as_str()))
        .collect();
    let refreshed: Vec<&Tool> = selected
        .iter()
        .copied()
        .filter(|tool| was_configured(&tool.value))
        .filter(|tool| !failed_ids.contains(&tool.value.as_str()))
        .collect();
    let failed = &failed_ids;

    if !extend_mode {
        lines.push("- Creating OpenSpec structure...".to_owned());
        lines.push("▌ OpenSpec structure created".to_owned());
    }
    lines.push(String::new());
    lines.push(if failed.is_empty() {
        "OpenSpec Setup Complete".to_owned()
    } else {
        "OpenSpec Setup Incomplete".to_owned()
    });
    lines.push(String::new());
    if !created.is_empty() {
        lines.push(format!(
            "Created: {}",
            created
                .iter()
                .map(|tool| tool.name.as_str())
                .collect::<Vec<_>>()
                .join(", ")
        ));
    }
    if !refreshed.is_empty() {
        lines.push(format!(
            "Refreshed: {}",
            refreshed
                .iter()
                .map(|tool| tool.name.as_str())
                .collect::<Vec<_>>()
                .join(", ")
        ));
    }
    if !selected.is_empty() {
        let mut folders: Vec<String> = Vec::new();
        for tool in &selected {
            if !tool.linked || failed_ids.contains(&tool.value.as_str()) {
                continue;
            }
            let folder = format!("{}/", tool.project_skills_dir);
            if !folders.contains(&folder) {
                folders.push(folder);
            }
        }
        let locations = if folders.is_empty() {
            String::new()
        } else {
            format!(" (also in {})", folders.join(", "))
        };
        lines.push(format!(
            "{} skills in .agents/skills/{locations}",
            skills::project_skill_dirs(&workflows).len()
        ));
    }
    if !failed.is_empty() {
        let details = failed
            .iter()
            .map(|id| {
                let name = catalog::tool(id)
                    .map(|tool| tool.name.clone())
                    .unwrap_or_else(|| (*id).to_owned());
                let reason = install
                    .failures
                    .iter()
                    .find(|failure| failure.tool == *id)
                    .map(|failure| failure.error.clone())
                    .unwrap_or_else(|| "setup failed".to_owned());
                format!("{name} ({reason})")
            })
            .collect::<Vec<_>>()
            .join(", ");
        lines.push(format!("Failed: {details}"));
    }
    if removed_commands > 0 {
        lines.push(format!(
            "Removed: {removed_commands} command file{} (OpenSpec 2.0 installs skills only)",
            if removed_commands == 1 { "" } else { "s" }
        ));
    }
    for line in format_kept_commands(&kept_commands) {
        lines.push(line);
    }
    for report in &retired {
        let successor_set_up = setup_ids.iter().any(|id| id == &report.tool.successor);
        lines.extend(legacy::format_retired(report, successor_set_up));
    }
    if copilot.ignored_flag {
        lines.push("--copilot-cloud/--no-copilot-cloud was ignored because the github-copilot tool was not selected.".to_owned());
    }
    if copilot.write {
        let managed = managed_copilot_files(&project, &ops);
        if !managed.is_empty() {
            lines.push(format!(
                "GitHub Copilot cloud files: {}",
                managed.join(", ")
            ));
        }
        let collisions = unmanaged_copilot_files(&project, &ops);
        if !collisions.is_empty() {
            lines.push(format!(
                "Left your existing {} untouched — add the OpenSpec install step by hand so the Copilot cloud agent can run openspec.",
                collisions.join(" and ")
            ));
        }
    } else if copilot.opted_out && copilot_removed > 0 {
        lines.push(format!(
            "Removed: {copilot_removed} Copilot cloud agent file(s) (opted out of cloud files)"
        ));
    } else if copilot.skipped_undecided {
        lines.push("Skipped GitHub Copilot cloud files (opt-in). Enable with 'openspec init --copilot-cloud'.".to_owned());
    }
    for tool in &selected {
        if let Some(note) = &tool.setup_note {
            lines.push(format!("Setup required for {}: {note}", tool.name));
        }
    }
    match &config_status {
        ConfigStatus::Created => {
            lines.push("Config: openspec/config.yaml (schema: spec-driven)".to_owned());
        }
        ConfigStatus::Exists(name) => {
            lines.push(format!("Config: openspec/{name} (exists)"));
        }
        ConfigStatus::Skipped => {
            lines.push("Config: skipped (non-interactive mode)".to_owned());
        }
    }
    append_getting_started(
        &mut lines,
        &workflows,
        !created.is_empty() || !refreshed.is_empty(),
    );
    lines.push(String::new());
    lines.push("Learn more: https://github.com/Fission-AI/OpenSpec".to_owned());
    lines.push("Feedback:   https://github.com/Fission-AI/OpenSpec/issues".to_owned());
    if created
        .iter()
        .chain(refreshed.iter())
        .any(|tool| tool.requires_ide_restart)
    {
        lines.push(String::new());
        lines.push("Restart your IDE to refresh skills.".to_owned());
    }
    lines.push(String::new());

    for line in finalize_lines.iter().rev() {
        lines.insert(0, line.clone());
    }
    if let Some(line) = migration_line {
        lines.insert(0, line);
    }
    for line in &legacy_report.modified {
        lines.insert(0, format!("Cleaned legacy markers from {line}"));
    }
    for line in &legacy_report.deleted {
        lines.insert(0, format!("Removed {line}"));
    }
    for line in migration_lines.iter().rev() {
        lines.insert(0, line.clone());
    }
    for line in &legacy_report.preserved {
        lines.insert(
            0,
            format!("Preserved {line} (migrate its content manually)"),
        );
    }
    lines.extend(scope_messages);

    let failure_count = failed_ids.len();
    let stderr_lines = setup_tools
        .iter()
        .flat_map(|tool| {
            if failed_ids.contains(&tool.value.as_str()) {
                [
                    format!("- Setting up {}...", tool.name),
                    format!("✘ Setup failed for {}", tool.name),
                ]
            } else {
                [
                    format!("- Setting up {}...", tool.name),
                    format!("✔ Setup complete for {}", tool.name),
                ]
            }
        })
        .collect();
    let outcome = InitOutcome {
        lines,
        created: created.len(),
        refreshed: refreshed.len(),
        failed: failure_count,
        skills: if selected.is_empty() {
            0
        } else {
            skills::project_skill_dirs(&workflows).len()
        },
        removed_commands,
        config_created: matches!(&config_status, ConfigStatus::Created),
        extend_mode,
        stderr_lines,
    };
    Ok(outcome)
}

fn cwd() -> PathBuf {
    std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."))
}

#[derive(Debug, Clone)]
struct ScopeResolution {
    scope: &'static str,
    scope_is_default: bool,
}

fn uses_shared_skills(tool: &Tool) -> bool {
    tool.skills_dir.is_some() && tool.global_skills_dir.is_none()
}

fn resolve_skill_scope(
    env: &HostEnv,
    options: &InitOptions,
    project: &Path,
    detected: &[&Tool],
    has_project_skills: bool,
    explicit_tools: Option<&[String]>,
) -> Result<ScopeResolution, IntegrationError> {
    let tools_arg = options.tools.as_deref();
    if tools_arg.map(|raw| raw.trim().to_lowercase()).as_deref() == Some("none") {
        return Ok(ScopeResolution {
            scope: "project",
            scope_is_default: false,
        });
    }
    if let Some(scope) = options.scope.as_deref() {
        return Ok(ScopeResolution {
            scope: if scope == "global" {
                "global"
            } else {
                "project"
            },
            scope_is_default: false,
        });
    }
    if has_project_skills || scope_config::saved_project_scope(project) {
        return Ok(ScopeResolution {
            scope: "project",
            scope_is_default: false,
        });
    }
    if let Some(scope) = env
        .skills_scope
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    {
        return match scope {
            "project" => Ok(ScopeResolution {
                scope: "project",
                scope_is_default: false,
            }),
            "global" => Ok(ScopeResolution {
                scope: "global",
                scope_is_default: false,
            }),
            other => Err(IntegrationError::new(
                "invalid_scope",
                format!("Invalid OPENSPEC_SKILLS_SCOPE \"{other}\". Use global or project."),
            )),
        };
    }
    if let Some(saved) = global_skills::read_saved_global_skills_scope(env) {
        return Ok(ScopeResolution {
            scope: match saved {
                global_skills::SavedGlobalSkillsScope::Global => "global",
                global_skills::SavedGlobalSkillsScope::Project => "project",
            },
            scope_is_default: false,
        });
    }
    let tool_values: Vec<String> = if let Some(ids) = explicit_tools {
        ids.to_vec()
    } else {
        detected.iter().map(|tool| tool.value.clone()).collect()
    };
    if options.copilot_cloud == Some(true)
        || (tools_arg.map(|raw| raw.trim().to_lowercase()).as_deref() != Some("all")
            && tool_values
                .iter()
                .any(|id| !global_skills::supports_global_skills(id)))
    {
        return Ok(ScopeResolution {
            scope: "project",
            scope_is_default: false,
        });
    }
    Ok(ScopeResolution {
        scope: "global",
        scope_is_default: true,
    })
}

enum GlobalSetupFlow {
    Done(InitOutcome),
    FallbackToProject(Vec<String>),
}

#[allow(clippy::too_many_arguments)]
fn set_up_with_global_skills(
    env: &HostEnv,
    project: &Path,
    openspec: &Path,
    options: &InitOptions,
    language: Option<&str>,
    profile_override: &Option<Profile>,
    extend_mode: bool,
    integrations_only: bool,
    detected: &[&Tool],
    configured_before: &[String],
    has_project_skills: bool,
    scope_is_default: bool,
    explicit_tools: Option<&[String]>,
    pending_lines: &mut Vec<String>,
) -> Result<GlobalSetupFlow, IntegrationError> {
    if options.copilot_cloud == Some(true) {
        return Err(IntegrationError::new(
            "global_scope_copilot_cloud",
            "--copilot-cloud sets up the GitHub-hosted agent, which only sees skills kept in the project. Add --scope project.",
        ));
    }
    if global_skills::is_home_folder(env, project) {
        return Err(IntegrationError::new(
            "global_scope_home",
            "This is your home folder, where the global skills live. Run openspec init inside a project.",
        ));
    }
    let mut ops = RealOps::at(project.to_path_buf());
    let installed = global_skills::read_global_skills(env);
    let move_configured = configured_for_move(project, &ops);
    let has_project_skills = has_project_skills || !move_configured.is_empty();
    let moves_project =
        has_project_skills || (!integrations_only && scope_config::saved_project_scope(project));
    let configured: Vec<String> = if has_project_skills {
        move_configured.clone()
    } else {
        Vec::new()
    };
    let can_prompt = options.tools.is_none() && env.interactive();
    let selected_ids: Vec<String> = if options.tools.is_some()
        || (installed.skills.is_empty() && !has_project_skills)
    {
        match options.tools.as_deref() {
            Some(_) => explicit_tools.unwrap_or(&[]).to_vec(),
            None if env.interactive() => {
                super::prompt::pick_tools(project, detected, configured_before, env, extend_mode)?
            }
            None => resolve_selected_tools(None, detected)?,
        }
    } else {
        configured.clone()
    };
    let tools: Vec<&'static Tool> = selected_ids
        .iter()
        .map(|id| {
            catalog::tool(id).ok_or_else(|| {
                IntegrationError::new("invalid_tools", format!("Unknown tool '{id}'."))
            })
        })
        .collect::<Result<_, _>>()?;
    let supported: Vec<&'static Tool> = tools
        .iter()
        .copied()
        .filter(|tool| global_skills::supports_global_skills(&tool.value))
        .collect();
    let unsupported: Vec<&'static Tool> = tools
        .iter()
        .copied()
        .filter(|tool| !global_skills::supports_global_skills(&tool.value))
        .collect();
    if scope_is_default && options.tools.is_none() && !moves_project && !unsupported.is_empty() {
        return Ok(GlobalSetupFlow::FallbackToProject(selected_ids));
    }
    if !unsupported.is_empty()
        && options
            .tools
            .as_deref()
            .map(|raw| raw.trim().to_lowercase())
            .as_deref()
            != Some("all")
    {
        let names = unsupported
            .iter()
            .map(|tool| tool.name.as_str())
            .collect::<Vec<_>>()
            .join(", ");
        let one = unsupported.len() == 1;
        pending_lines.push(format!(
            "{names} {} covered by the global skills. Where you use {}, run: openspec init --scope project --tools {}",
            if one { "isn't" } else { "aren't" },
            if one { "it" } else { "them" },
            unsupported
                .iter()
                .map(|tool| tool.value.as_str())
                .collect::<Vec<_>>()
                .join(",")
        ));
    }
    if !tools.is_empty()
        && supported.is_empty()
        && (installed.skills.is_empty() || options.tools.is_some())
    {
        return Err(IntegrationError::new(
            "global_skills_no_supported_tools",
            format!(
                "None of the selected tools are covered by the global skills, so nothing was set up. Run: openspec init --scope project --tools {}",
                tools
                    .iter()
                    .map(|tool| tool.value.as_str())
                    .collect::<Vec<_>>()
                    .join(",")
            ),
        ));
    }
    if moves_project {
        let uncovered: Vec<&Tool> = catalog::tools()
            .iter()
            .filter(|tool| {
                configured.iter().any(|id| id == &tool.value)
                    && uses_shared_skills(tool)
                    && !global_skills::supports_global_skills(&tool.value)
            })
            .collect();
        if !uncovered.is_empty() {
            return Err(IntegrationError::new(
                "global_scope_uncovered_project_tools",
                format!(
                    "This project is set up for {}, which the global skills don't cover, so it keeps its own skills. Nothing was changed.",
                    uncovered
                        .iter()
                        .map(|tool| tool.name.as_str())
                        .collect::<Vec<_>>()
                        .join(", ")
                ),
            ));
        }
        let cloud_on = options.copilot_cloud != Some(false)
            && match read_copilot_cloud_opt_in(project) {
                Some(value) => value,
                None => has_existing_managed_cloud_files(project, &ops),
            };
        if cloud_on {
            return Err(IntegrationError::new(
                "global_scope_copilot_cloud_enabled",
                "This project has the GitHub Copilot cloud files set up, and that agent only sees skills kept in the project, so it keeps its own skills. Nothing was changed. To move it anyway and turn the cloud files off, add --no-copilot-cloud.",
            ));
        }
        if has_project_skills {
            remove_project_skills(project, &mut ops, true)?;
        }
    }
    let moved_tools: Vec<String> = if moves_project {
        move_configured
            .iter()
            .filter(|id| global_skills::supports_global_skills(id))
            .cloned()
            .collect()
    } else {
        Vec::new()
    };
    let migration = if moves_project && profile_override.is_none() {
        compute_profile_migration_value(env, project, detected, &ops)
    } else {
        None
    };
    let active_workflows = resolve_workflows(profile_override, env)?;
    let mut global_count: Option<usize> = None;
    let mut removed_guidance: Option<String> = None;
    if !installed.skills.is_empty() || !supported.is_empty() || !moved_tools.is_empty() {
        let mut tool_ids: Vec<String> = supported.iter().map(|tool| tool.value.clone()).collect();
        for id in &moved_tools {
            if !tool_ids.iter().any(|existing| existing == id) {
                tool_ids.push(id.clone());
            }
        }
        let workflows = migration
            .as_ref()
            .map(|(_, workflows)| workflows.clone())
            .unwrap_or_else(|| active_workflows.clone());
        let result = global_skills::install_global_skills(
            env,
            &global_skills::GlobalInstallInput {
                tool_ids: Some(tool_ids),
                workflows,
                version: super::OPENSPEC_TARGET_VERSION.to_owned(),
                dry_run: false,
                overwrite_edits: options.force,
                rewrite_current: false,
                interactive: can_prompt,
                moves_project,
            },
        )
        .map_err(|error| IntegrationError::new(error.code, error.message))?;
        global_count = Some(result.skills.len());
        removed_guidance = global_skills::describe_removed_skills(&result.removed_skills, true);
    }
    let mut pre_lines: Vec<String> = Vec::new();
    if let Some(guidance) = removed_guidance {
        pre_lines.push(guidance);
    }
    let mut migration_line: Option<String> = None;
    if moves_project {
        if global_count.unwrap_or(0) == 0 {
            return Err(IntegrationError::new(
                "project_keeps_skills",
                "This project kept its skills. Choose a workflow with \"openspec config profile\" before switching to global skills.",
            ));
        }
        if let Some((migration_profile, workflows)) = &migration {
            let path = env
                .global_config_path()
                .ok_or_else(|| IntegrationError::new("config_path", "No global config path"))?;
            let existing = super::read_regular_text(&path);
            let profile_name = if *migration_profile == Profile::Core {
                "core"
            } else {
                "custom"
            };
            let content = super::profile_config::migrate_global_config(
                existing.as_deref(),
                profile_name,
                workflows,
            )
            .ok_or_else(|| {
                IntegrationError::new(
                    "config_write_failed",
                    "The global config could not be parsed; leaving it unchanged.",
                )
            })?;
            atomic_write_0600(&path, &content)?;
            if *migration_profile == Profile::Custom {
                migration_line = Some(format!(
                    "Migrated: custom profile with {} workflows",
                    workflows.len()
                ));
            }
        }
        if let Some(line) = migration_line {
            pre_lines.push(line);
        }
        if options.copilot_cloud == Some(false) {
            remove_copilot_cloud_files_rollback(project, &mut ops, || {
                persist_copilot_cloud_opt_in(project, false, true)
            })?;
        }
        if has_project_skills {
            remove_project_skills(project, &mut ops, false)?;
            pre_lines.push("Removed this project's own OpenSpec skills".to_owned());
        } else {
            scope_config::forget_project_skills(project).map_err(|failure| {
                IntegrationError::new("scope_clear_failed", failure.guidance_lines().join("\n"))
            })?;
        }
        let commit_prefix = if has_project_skills {
            "Commit the removed files and any config changes. "
        } else {
            "Commit the updated OpenSpec config. "
        };
        pre_lines.push(format!(
            "{commit_prefix}After pulling that commit, each teammate runs openspec update in a terminal and answers Yes to set up their tools, or runs openspec init --tools <ids> in a script."
        ));
    }
    // Read the effective profile after any migration was persisted so output
    // matches pinned `getActiveWorkflows` reading the saved global config.
    let active_workflows = resolve_workflows(profile_override, env)?;
    let config_status = if integrations_only {
        existing_config_status(openspec)
    } else {
        create_structure(project, openspec)?;
        create_config(project, openspec, language, false)?
    };
    let mut lines = pre_lines;
    if !extend_mode && !integrations_only {
        // The progress lines sit after the early move output and before the
        // success block, mirroring Project init.
        let position = lines.len();
        lines.insert(position, "- Creating OpenSpec structure...".to_owned());
        lines.insert(position + 1, "▌ OpenSpec structure created".to_owned());
    }
    lines.push(String::new());
    lines.push("OpenSpec Setup Complete".to_owned());
    lines.push(String::new());
    if !supported.is_empty() {
        lines.push(format!(
            "Created: {}",
            supported
                .iter()
                .map(|tool| tool.name.as_str())
                .collect::<Vec<_>>()
                .join(", ")
        ));
    }
    if let Some(count) = global_count {
        lines.push(format!(
            "{count} skills in ~/.agents/skills/ for every project on this machine"
        ));
    }
    for tool in &supported {
        if global_skills::installer_agent_id_for_public(&tool.value) != "universal" {
            continue;
        }
        if let Some(note) = &tool.setup_note {
            lines.push(format!("Setup required for {}: {note}", tool.name));
        }
    }
    match &config_status {
        ConfigStatus::Created => {
            lines.push("Config: openspec/config.yaml (schema: spec-driven)".to_owned());
        }
        ConfigStatus::Exists(name) => {
            lines.push(format!("Config: openspec/{name} (exists)"));
        }
        ConfigStatus::Skipped => {
            lines.push("Config: skipped (non-interactive mode)".to_owned());
        }
    }
    append_getting_started(&mut lines, &active_workflows, !supported.is_empty());
    lines.push(String::new());
    lines.push("Learn more: https://github.com/Fission-AI/OpenSpec".to_owned());
    lines.push("Feedback:   https://github.com/Fission-AI/OpenSpec/issues".to_owned());
    if supported.iter().any(|tool| tool.requires_ide_restart) {
        lines.push(String::new());
        lines.push("Restart your IDE to refresh skills.".to_owned());
    }
    lines.push(String::new());
    Ok(GlobalSetupFlow::Done(InitOutcome {
        lines,
        stderr_lines: Vec::new(),
        created: supported.len(),
        refreshed: 0,
        failed: 0,
        skills: global_count.unwrap_or(0),
        removed_commands: 0,
        config_created: matches!(&config_status, ConfigStatus::Created),
        extend_mode,
    }))
}

fn compute_profile_migration_value(
    env: &HostEnv,
    project: &Path,
    tools: &[&Tool],
    ops: &dyn Ops,
) -> Option<(Profile, Vec<String>)> {
    if super::global_config_is_unreadable(env) {
        return None;
    }
    let path = env.global_config_path()?;
    let value = if path.exists() {
        match super::read_regular_text(&path)
            .and_then(|text| serde_json::from_str::<serde_json::Value>(&text).ok())
        {
            Some(value) if value.is_object() => value,
            _ => return None,
        }
    } else {
        serde_json::json!({})
    };
    if value.get("profile").is_some() {
        return None;
    }
    let installed = skills::scan_installed_workflows_for_migration(project, tools, ops);
    if installed.is_empty() {
        return None;
    }
    let is_core = installed.len() == skills::CORE_WORKFLOWS.len()
        && skills::CORE_WORKFLOWS
            .iter()
            .all(|core| installed.iter().any(|workflow| workflow == core));
    Some((
        if is_core {
            Profile::Core
        } else {
            Profile::Custom
        },
        installed,
    ))
}

fn configured_for_move(project: &Path, ops: &dyn Ops) -> Vec<String> {
    let detected = detect::configured_tool_ids(project, ops);
    let mut configured = Vec::new();
    for tool in catalog::tools() {
        let mut present = detected.iter().any(|id| id == &tool.value);
        if !present
            && let Some(skills_dir) = tool.skills_dir.as_deref()
            && skills_dir != ".agents"
        {
            present |= detect::has_open_spec_skill(&project.join(skills_dir).join("skills"), ops);
        }
        if !present {
            for root in &tool.legacy_skills_dirs {
                present |= detect::has_open_spec_skill(&project.join(root).join("skills"), ops);
            }
        }
        if !present && super::adapters::is_adapter_backed(&tool.value) {
            present = super::adapters::command_paths_including_former_roots(&tool.value)
                .into_iter()
                .any(|(_workflow, relative)| {
                    ops.exists(&project.join(relative.replace('/', std::path::MAIN_SEPARATOR_STR)))
                });
        }
        if present {
            configured.push(tool.value.clone());
        }
    }
    configured
}

fn remove_project_skills(
    project: &Path,
    ops: &mut RealOps,
    check_only: bool,
) -> Result<(), IntegrationError> {
    let configured = configured_for_move(project, ops);
    let command_tools: Vec<String> = configured
        .iter()
        .filter(|id| super::adapters::is_adapter_backed(id))
        .cloned()
        .collect();
    // Dry shared-skill pass: tool failures only; edited skill folders are not
    // refused here (the package replaces folders whole).
    let configured_tools: Vec<&'static Tool> = configured
        .iter()
        .filter_map(|id| catalog::tool(id))
        .collect();
    let mut recorder = super::plan::Recorder::new(project.to_path_buf(), None);
    let plan = skills::install_shared_skills(project, &configured_tools, &[], &mut recorder)?;
    if !plan.failures.is_empty() {
        let message = plan
            .failures
            .iter()
            .map(|failure| failure.error.clone())
            .collect::<Vec<_>>()
            .join("\n");
        return Err(IntegrationError::new("skill_install_failed", message));
    }
    let mut kept: Vec<String> = Vec::new();
    for tool in &command_tools {
        let classified =
            super::adapters::classify_command_files_with_former_roots(project, tool, ops, true);
        kept.extend(classified.kept);
        kept.extend(classified.unchecked);
    }
    if !kept.is_empty() {
        return Err(IntegrationError::new(
            "project_command_edits",
            format!(
                "These files have your own changes, so the project keeps its copy: {}. Nothing was removed. Delete them, or move your changes to a skill under another name, then run this again.",
                kept.join(", ")
            ),
        ));
    }
    if check_only {
        return Ok(());
    }
    scope_config::forget_project_skills(project).map_err(|failure| {
        IntegrationError::new("scope_clear_failed", failure.guidance_lines().join("\n"))
    })?;
    let mut removed_commands: Vec<String> = Vec::new();
    for tool in &command_tools {
        let classified =
            super::adapters::classify_command_files_with_former_roots(project, tool, ops, true);
        for relative in &classified.removed {
            let path = project.join(relative);
            ops.remove_file(&path, tool)
                .map_err(|error| IntegrationError::io("command_remove_failed", &path, &error))?;
            removed_commands.push(relative.clone());
        }
    }
    super::adapters::prune_empty_parents(project, &removed_commands);
    let cleanup = skills::install_shared_skills(project, &configured_tools, &[], ops)?;
    if !cleanup.failures.is_empty() {
        let message = cleanup
            .failures
            .iter()
            .map(|failure| failure.error.clone())
            .collect::<Vec<_>>()
            .join("\n");
        return Err(IntegrationError::new("skill_install_failed", message));
    }
    let mut candidates: Vec<PathBuf> = Vec::new();
    skills::add_cleanup_root(
        project,
        project.join(".agents").join("skills"),
        &mut candidates,
    );
    for tool in &configured_tools {
        if tool.linked {
            skills::add_cleanup_root(
                project,
                project.join(&tool.project_skills_dir),
                &mut candidates,
            );
        }
        if let Some(skills_dir) = tool.skills_dir.as_deref()
            && skills_dir != ".agents"
        {
            skills::add_cleanup_root(
                project,
                project.join(skills_dir).join("skills"),
                &mut candidates,
            );
        }
        for legacy in &tool.legacy_skills_dirs {
            skills::add_cleanup_root(
                project,
                project.join(legacy).join("skills"),
                &mut candidates,
            );
        }
    }
    for candidate in candidates {
        ops.prune_empty_dir(&candidate);
    }
    Ok(())
}

fn parse_profile(profile: Option<&str>) -> Result<Option<Profile>, IntegrationError> {
    match profile {
        None => Ok(None),
        Some("core") => Ok(Some(Profile::Core)),
        Some("custom") => Ok(Some(Profile::Custom)),
        Some(other) => Err(IntegrationError::new(
            "invalid_profile",
            format!("Invalid profile \"{other}\". Available profiles: core, custom"),
        )),
    }
}

fn resolve_workflows(
    profile_override: &Option<Profile>,
    env: &HostEnv,
) -> Result<Vec<String>, IntegrationError> {
    let path = env.global_config_path();
    let raw = path
        .as_deref()
        .and_then(super::read_regular_text)
        .and_then(|text| serde_json::from_str::<serde_json::Value>(&text).ok());
    let (saved_profile, saved_workflows) = match raw {
        Some(value) if value.is_object() => {
            let profile = match value.get("profile").and_then(serde_json::Value::as_str) {
                Some("custom") => Profile::Custom,
                _ => Profile::Core,
            };
            let workflows = value
                .get("workflows")
                .and_then(serde_json::Value::as_array)
                .map(|items| {
                    items
                        .iter()
                        .filter_map(serde_json::Value::as_str)
                        .map(str::to_owned)
                        .collect::<Vec<_>>()
                });
            (profile, workflows)
        }
        _ => (Profile::Core, None),
    };
    let profile = profile_override.unwrap_or(saved_profile);
    Ok(skills::profile_workflows(
        profile,
        saved_workflows.as_deref(),
    ))
}

fn validate_language(language: Option<&str>) -> Result<Option<String>, IntegrationError> {
    let Some(language) = language else {
        return Ok(None);
    };
    let normalized = language.trim();
    if normalized.is_empty() {
        return Err(IntegrationError::new(
            "invalid_language",
            "The --language option requires a non-empty value.",
        ));
    }
    if normalized.chars().any(|ch| {
        ch.is_control()
            || matches!(ch, '\u{200b}' | '\u{2028}' | '\u{2029}' | '\u{feff}')
            || is_bidi_control(ch)
    }) {
        return Err(IntegrationError::new(
            "invalid_language",
            "The --language option must be a single line without control or invisible formatting characters.",
        ));
    }
    let context = format_language_context(normalized);
    if context.len() + 1 > MAX_CONTEXT_SIZE {
        return Err(IntegrationError::new(
            "invalid_language",
            format!(
                "The --language option is too long for OpenSpec's {}KB project context limit.",
                MAX_CONTEXT_SIZE / 1024
            ),
        ));
    }
    Ok(Some(normalized.to_owned()))
}

fn is_bidi_control(ch: char) -> bool {
    matches!(
        ch,
        '\u{061c}' | '\u{200e}' | '\u{200f}' | '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}'
    )
}

fn format_language_context(language: &str) -> String {
    [
        format!("Language: {language}"),
        format!("All artifacts must be written in {language}."),
        "Keep OpenSpec structural headings and SHALL/MUST keywords in English.".to_owned(),
    ]
    .join("\n")
}

fn assert_language_can_be_applied(
    project: &Path,
    openspec: &Path,
    language: &str,
) -> Result<(), IntegrationError> {
    let config_yaml = openspec.join("config.yaml");
    let config_yml = openspec.join("config.yml");
    if !config_yaml.exists() && !config_yml.exists() {
        if let Some(parent) = config_yaml.parent() {
            if !parent.exists() {
                return Ok(());
            }
        }
        return Ok(());
    }
    let config = if config_yaml.exists() {
        config_yaml
    } else {
        config_yml
    };
    let content = super::read_regular_text(&config).unwrap_or_default();
    let context = format_language_context(language);
    if content
        .lines()
        .map(str::trim)
        .collect::<Vec<_>>()
        .windows(3)
        .any(|window| {
            let expected: Vec<&str> = context.lines().collect();
            window == expected.as_slice()
        })
    {
        return Ok(());
    }
    let _ = project;
    Err(IntegrationError::new(
        "language_config_conflict",
        "--language does not overwrite an existing OpenSpec config. Add the language instruction to its context field instead.",
    ))
}

fn resolve_selected_tools(
    tools_arg: Option<&str>,
    detected: &[&Tool],
) -> Result<Vec<String>, IntegrationError> {
    let Some(raw) = tools_arg else {
        if detected.is_empty() {
            let mut valid: Vec<&str> = catalog::tools()
                .iter()
                .map(|tool| tool.value.as_str())
                .collect();
            valid.sort();
            let hint = catalog::universal_fallback_hint(
                &valid.iter().map(|id| (*id).to_owned()).collect::<Vec<_>>(),
            );
            return Err(IntegrationError::new(
                "no_tools",
                format!(
                    "No tools detected and no --tools flag provided. Valid tools:\n  {}\n\nUse --tools all, --tools none, or --tools claude,cursor,...{}",
                    valid.join("\n  "),
                    hint.map(|hint| format!("\n{hint}")).unwrap_or_default()
                ),
            ));
        }
        return Ok(detected.iter().map(|tool| tool.value.clone()).collect());
    };

    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err(IntegrationError::new(
            "invalid_tools",
            "The --tools option requires a value. Use \"all\", \"none\", or a comma-separated list of tool IDs.",
        ));
    }
    let lower = trimmed.to_lowercase();
    if lower == "all" {
        return Ok(catalog::skill_capable_ids()
            .into_iter()
            .map(str::to_owned)
            .collect());
    }
    if lower == "none" {
        return Ok(Vec::new());
    }
    let tokens: Vec<String> = raw
        .split(',')
        .map(|token| token.trim().to_lowercase())
        .filter(|token| !token.is_empty())
        .collect();
    if tokens.is_empty() {
        return Err(IntegrationError::new(
            "invalid_tools",
            "The --tools option requires at least one tool ID when not using \"all\" or \"none\".",
        ));
    }
    let normalized: Vec<String> = tokens
        .iter()
        .map(|token| catalog::resolve_alias(token))
        .collect();
    if normalized
        .iter()
        .any(|token| token == "all" || token == "none")
    {
        return Err(IntegrationError::new(
            "invalid_tools",
            "Cannot combine reserved values \"all\" or \"none\" with specific tool IDs.",
        ));
    }
    if let Some(retired) = normalized.iter().find_map(|token| catalog::retired(token)) {
        return Err(IntegrationError::new(
            "invalid_tools",
            catalog::retired_error(retired),
        ));
    }
    let valid: Vec<&str> = catalog::tools()
        .iter()
        .map(|tool| tool.value.as_str())
        .collect();
    let invalid: Vec<&str> = tokens
        .iter()
        .zip(normalized.iter())
        .filter(|(_token, normalized)| !valid.contains(&normalized.as_str()))
        .map(|(token, _)| token.as_str())
        .collect();
    if !invalid.is_empty() {
        let available = valid.clone();
        let hint = catalog::universal_fallback_hint(
            &valid.iter().map(|id| (*id).to_owned()).collect::<Vec<_>>(),
        );
        return Err(IntegrationError::new(
            "invalid_tools",
            format!(
                "Invalid tool(s): {}. Available values: {}{}",
                invalid.join(", "),
                std::iter::once("all".to_owned())
                    .chain(std::iter::once("none".to_owned()))
                    .chain(available.iter().map(|id| (*id).to_owned()))
                    .collect::<Vec<_>>()
                    .join(", "),
                hint.map(|hint| format!("\n{hint}")).unwrap_or_default()
            ),
        ));
    }
    let mut deduped = Vec::new();
    for token in normalized {
        if !deduped.contains(&token) {
            deduped.push(token);
        }
    }
    Ok(deduped)
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum ConfigStatus {
    Created,
    Exists(String),
    Skipped,
}

fn guard_managed(project: &Path, path: &Path) -> Result<(), IntegrationError> {
    guard_managed_with_leaf(project, path, false)
}

fn guard_managed_file(project: &Path, path: &Path) -> Result<(), IntegrationError> {
    guard_managed_with_leaf(project, path, true)
}

fn guard_managed_with_leaf(
    project: &Path,
    path: &Path,
    file_leaf: bool,
) -> Result<(), IntegrationError> {
    let relative = path.strip_prefix(project).map_err(|_| {
        IntegrationError::new(
            "unsafe_path",
            format!("Path is outside the allowed directory: {}", path.display()),
        )
    })?;
    let mut current = project.to_path_buf();
    for component in relative.components() {
        current.push(component.as_os_str());
        if let Ok(metadata) = fs::symlink_metadata(&current) {
            if metadata.file_type().is_symlink() {
                return Err(IntegrationError::new(
                    "unsafe_path",
                    format!(
                        "Path is outside the allowed directory: {} (symlinked managed path)",
                        current.display()
                    ),
                ));
            }
            let is_file = metadata.file_type().is_file();
            let is_dir = metadata.file_type().is_dir();
            if !(is_file || is_dir) || (file_leaf && current == path && !is_file) {
                return Err(IntegrationError::new(
                    "unsafe_path",
                    format!(
                        "Path is outside the allowed directory: {} (non-regular managed path)",
                        current.display()
                    ),
                ));
            }
        }
        if current == path {
            break;
        }
    }
    Ok(())
}

fn create_structure(project: &Path, openspec: &Path) -> Result<(), IntegrationError> {
    for dir in [
        openspec.to_path_buf(),
        openspec.join("specs"),
        openspec.join("changes"),
        openspec.join("changes").join("archive"),
    ] {
        guard_managed(project, &dir)?;
        fs::create_dir_all(&dir)
            .map_err(|error| IntegrationError::io("structure_create_failed", &dir, &error))?;
    }
    for relative in ["specs", "changes/archive"] {
        let dir = openspec.join(relative);
        let anchor = dir.join(".gitkeep");
        if !anchor.exists() && is_empty_dir(&dir) {
            guard_managed(project, &anchor)?;
            fs::write(&anchor, "")
                .map_err(|error| IntegrationError::io("anchor_write_failed", &anchor, &error))?;
        }
    }
    Ok(())
}

fn is_empty_dir(dir: &Path) -> bool {
    fs::read_dir(dir)
        .map(|mut entries| entries.next().is_none())
        .unwrap_or(false)
}

fn serialize_config(context: Option<&str>) -> String {
    serialize_config_with_scope(context, false)
}

fn serialize_config_with_scope(context: Option<&str>, include_scope: bool) -> String {
    let mut lines: Vec<String> = vec!["schema: spec-driven".to_owned()];
    if let Some(context) = context {
        lines.push(String::new());
        lines.push("context: |".to_owned());
        for line in context.split('\n') {
            lines.push(format!("  {line}"));
        }
        if include_scope {
            lines.push("skillsScope: project".to_owned());
        }
        lines.push(String::new());
    } else {
        if include_scope {
            lines.push("skillsScope: project".to_owned());
        }
        lines.push(String::new());
        lines.extend(
            [
                "# Project context (optional)",
                "# Add only constraints that should guide OpenSpec artifacts and workflows.",
                "# Include constraints an agent cannot infer by reading the code.",
                "# Keep general project documentation and discoverable codebase facts out.",
                "# Example:",
                "#   context: |",
                "#     Designs and tasks must cover Windows, macOS, and Linux",
                "#     Write all artifacts in Spanish",
                "",
            ]
            .map(str::to_owned),
        );
    }
    lines.extend(
        [
            "# Per-artifact rules (optional)",
            "# Add custom rules for specific artifacts.",
            "# Example:",
            "#   rules:",
            "#     proposal:",
            "#       - Keep proposals under 500 words",
            "#       - Always state what is out of scope",
            "#     tasks:",
            "#       - Break tasks into chunks of max 2 hours",
            "",
            "# Per-operation guidance (optional)",
            "# Add advisory guidance for how apply and archive work should be conducted.",
            "# This is separate from artifact rules above.",
            "# Example:",
            "#   operations:",
            "#     apply:",
            "#       guidance:",
            "#         - Keep test summaries concise",
            "#     archive:",
            "#       guidance:",
            "#         - Summarize the archive outcome before finishing",
        ]
        .map(str::to_owned),
    );
    lines.join("\n") + "\n"
}

fn existing_config_status(openspec: &Path) -> ConfigStatus {
    let name = if openspec.join("config.yaml").exists() {
        "config.yaml"
    } else if openspec.join("config.yml").exists() {
        "config.yml"
    } else {
        "config.yaml"
    };
    ConfigStatus::Exists(name.to_owned())
}

fn create_config(
    project: &Path,
    openspec: &Path,
    language: Option<&str>,
    include_scope: bool,
) -> Result<ConfigStatus, IntegrationError> {
    let config_yaml = openspec.join("config.yaml");
    let config_yml = openspec.join("config.yml");
    guard_managed_file(project, &config_yaml)?;
    guard_managed_file(project, &config_yml)?;
    if config_yaml.exists() {
        return Ok(ConfigStatus::Exists("config.yaml".to_owned()));
    }
    if config_yml.exists() {
        return Ok(ConfigStatus::Exists("config.yml".to_owned()));
    }
    if !openspec.exists() {
        return Ok(ConfigStatus::Skipped);
    }
    let context = language.map(format_language_context);
    let content = serialize_config_with_scope(context.as_deref(), include_scope);
    match fs::write(&config_yaml, content) {
        Ok(()) => Ok(ConfigStatus::Created),
        Err(error) if language.is_some() => Err(IntegrationError::io(
            "config_write_failed",
            &config_yaml,
            &error,
        )),
        Err(_) => Ok(ConfigStatus::Skipped),
    }
}

fn format_kept_commands(kept: &[String]) -> Vec<String> {
    if kept.is_empty() {
        return Vec::new();
    }
    let mut lines = vec![format!(
        "Kept {} command file{} that do{} not match what OpenSpec generated (likely edited):",
        kept.len(),
        if kept.len() == 1 { "" } else { "s" },
        if kept.len() == 1 { "es" } else { "" }
    )];
    for path in kept {
        lines.push(format!("  {path}"));
    }
    lines.push("Move anything worth keeping into the skill, then delete by hand.".to_owned());
    lines
}

fn skill_reference(command: &str) -> String {
    let skill = catalog::skill_dir_for_workflow(command).unwrap_or(command);
    format!("/{skill}")
}

fn append_getting_started(
    lines: &mut Vec<String>,
    workflows: &[String],
    has_successful_tools: bool,
) {
    lines.push(String::new());
    let advertised = if workflows.iter().any(|workflow| workflow == "propose") {
        lines.push("Getting started:".to_owned());
        lines.push(format!(
            "  Start your first change: {} \"your idea\"",
            skill_reference("propose")
        ));
        true
    } else if workflows.iter().any(|workflow| workflow == "new") {
        lines.push("Getting started:".to_owned());
        lines.push(format!(
            "  Start your first change: {} \"your idea\"",
            skill_reference("new")
        ));
        true
    } else {
        lines.push("Done. Run 'openspec config profile' to configure your workflows.".to_owned());
        false
    };
    if advertised && has_successful_tools {
        let missing: Vec<&str> = skills::ALL_WORKFLOWS
            .iter()
            .copied()
            .filter(|workflow| !workflows.iter().any(|current| current == workflow))
            .collect();
        if !missing.is_empty() {
            lines.push(String::new());
            let label = if missing.len() == 1 {
                "workflow is"
            } else {
                "workflows are"
            };
            let pronoun = if missing.len() == 1 { "it" } else { "them" };
            lines.push(format!(
                "Note: {} more {label} available ({}).",
                missing.len(),
                missing.join(", ")
            ));
            lines.push(format!("Add {pronoun} with `openspec config profile`."));
        }
    }
}

#[derive(Debug, Clone)]
struct CopilotDecision {
    write: bool,
    persist: Option<bool>,
    opted_out: bool,
    skipped_undecided: bool,
    ignored_flag: bool,
}

fn resolve_copilot_decision(
    _env: &HostEnv,
    project: &Path,
    selected: &[&Tool],
    flag: Option<bool>,
) -> Result<CopilotDecision, IntegrationError> {
    let selected_copilot = selected.iter().any(|tool| tool.value == "github-copilot");
    if !selected_copilot {
        return Ok(CopilotDecision {
            write: false,
            persist: None,
            opted_out: false,
            skipped_undecided: false,
            ignored_flag: flag.is_some(),
        });
    }
    if let Some(value) = flag {
        return Ok(CopilotDecision {
            write: value,
            persist: Some(value),
            opted_out: !value,
            skipped_undecided: false,
            ignored_flag: false,
        });
    }
    if let Some(persisted) = read_copilot_opt_in(project) {
        return Ok(CopilotDecision {
            write: persisted,
            persist: None,
            opted_out: !persisted,
            skipped_undecided: false,
            ignored_flag: false,
        });
    }
    if has_managed_copilot_files(project) {
        return Ok(CopilotDecision {
            write: true,
            persist: None,
            opted_out: false,
            skipped_undecided: false,
            ignored_flag: false,
        });
    }
    // Noninteractive with no signal: skip and leave the decision unpersisted.
    Ok(CopilotDecision {
        write: false,
        persist: None,
        opted_out: false,
        skipped_undecided: true,
        ignored_flag: false,
    })
}

pub(crate) fn project_config_path(project: &Path) -> Option<PathBuf> {
    for name in ["config.yaml", "config.yml"] {
        let path = project.join(OPENSPEC_DIR_NAME).join(name);
        if fs::symlink_metadata(&path).is_ok() {
            return Some(path);
        }
    }
    None
}

fn yaml_scalar_bool(node: &YamlOwned) -> Option<bool> {
    match node {
        YamlOwned::Tagged(_, inner) => yaml_scalar_bool(inner),
        YamlOwned::Value(ScalarOwned::Boolean(value)) => Some(*value),
        YamlOwned::Representation(text, _, _) => match text.trim() {
            "true" => Some(true),
            "false" => Some(false),
            _ => None,
        },
        _ => None,
    }
}

fn yaml_mapping(node: &YamlOwned) -> Option<&saphyr::MappingOwned> {
    match node {
        YamlOwned::Tagged(_, inner) => yaml_mapping(inner),
        _ => node.as_mapping(),
    }
}

fn yaml_get<'a>(mapping: &'a saphyr::MappingOwned, key: &str) -> Option<&'a YamlOwned> {
    mapping
        .iter()
        .find(|(key_node, _)| key_node.as_str() == Some(key))
        .map(|(_, value)| value)
}

pub(crate) fn read_copilot_cloud_opt_in(project: &Path) -> Option<bool> {
    let path = project_config_path(project)?;
    let source = super::read_regular_text(&path)?;
    let text = source.strip_prefix('\u{feff}').unwrap_or(&source);
    let mut docs = YamlOwned::load_from_str(text).ok()?;
    if docs.len() != 1 {
        return None;
    }
    let document = docs.remove(0);
    let mapping = yaml_mapping(&document)?;
    let section = yaml_get(mapping, "githubCopilot")?;
    let section = yaml_mapping(section)?;
    yaml_scalar_bool(yaml_get(section, "cloudAgent")?)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum CopilotRootKind {
    EmptyOrComment,
    Mapping,
    NonMap,
    Invalid,
}

fn significant_yaml_without_comments(source: &str) -> String {
    let mut out = String::new();
    for line in source.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        out.push_str(trimmed);
        out.push('\n');
    }
    out
}

fn copilot_root_kind(source: &str) -> CopilotRootKind {
    let text = source.strip_prefix('\u{feff}').unwrap_or(source);
    let docs = match YamlOwned::load_from_str(text) {
        Ok(docs) => docs,
        Err(_) => return CopilotRootKind::Invalid,
    };
    if docs.is_empty() {
        return CopilotRootKind::EmptyOrComment;
    }
    if docs.len() != 1 {
        return CopilotRootKind::Invalid;
    }
    let document = docs.into_iter().next().unwrap();
    match &document {
        YamlOwned::Mapping(_) => CopilotRootKind::Mapping,
        YamlOwned::Tagged(_, inner) if inner.as_mapping().is_some() => CopilotRootKind::Mapping,
        YamlOwned::Value(ScalarOwned::Null) => {
            let significant = significant_yaml_without_comments(source);
            let stripped: String = significant
                .lines()
                .filter(|line| *line != "---" && *line != "...")
                .collect::<Vec<_>>()
                .join("\n");
            if stripped.trim().is_empty() {
                CopilotRootKind::EmptyOrComment
            } else {
                CopilotRootKind::NonMap
            }
        }
        _ => CopilotRootKind::NonMap,
    }
}

pub(crate) fn is_managed_copilot(path: &str, content: &str) -> bool {
    let normalized = content.replace("\r\n", "\n");
    if path.contains("workflows") || path == "setup" {
        if normalized == assets::COPILOT_SETUP_STEPS.replace("\r\n", "\n") {
            return true;
        }
        let body = assets::COPILOT_SETUP_STEPS.replace("\r\n", "\n");
        if let Some((_, after_marker)) = body.split_once('\n') {
            let legacy = after_marker.trim_start_matches('\n');
            if normalized == legacy {
                return true;
            }
        }
        return normalized
            .contains("Generated by OpenSpec for GitHub Copilot coding agent support.");
    }
    normalized == assets::COPILOT_AGENT.replace("\r\n", "\n")
        || normalized.contains("Generated by OpenSpec for GitHub Copilot coding agent support.")
        || (normalized.contains("# OpenSpec Agent") && normalized.contains("name: OpenSpec"))
}

pub(crate) fn has_existing_managed_cloud_files(project: &Path, ops: &dyn Ops) -> bool {
    for (relative, kind) in [
        (".github/workflows/copilot-setup-steps.yml", "workflows"),
        (".github/agents/openspec.agent.md", "agents"),
    ] {
        if let Ok(content) = ops.read(&project.join(relative))
            && is_managed_copilot(kind, &content)
        {
            return true;
        }
    }
    false
}

fn newline_for(source: &str) -> &'static str {
    if source.contains("\r\n") {
        "\r\n"
    } else {
        "\n"
    }
}

fn line_end(text: &str, start: usize) -> usize {
    match text[start..].find('\n') {
        Some(index) => start + index + 1,
        None => text.len(),
    }
}

fn leading_whitespace(line: &str) -> &str {
    &line[..line.len() - line.trim_start_matches([' ', '\t']).len()]
}

fn split_lines_with_offsets(source: &str) -> Vec<(usize, usize, &str)> {
    let mut lines = Vec::new();
    let mut start = 0;
    while start < source.len() {
        let end = line_end(source, start);
        lines.push((start, end, &source[start..end]));
        start = end;
    }
    lines
}

fn top_level_key_name(line: &str) -> Option<&str> {
    let trimmed_line = line.trim_end_matches(['\r', '\n']);
    if let Some(rest) = trimmed_line.strip_prefix("#") {
        let _ = rest;
        return None;
    }
    if !leading_whitespace(trimmed_line).is_empty() {
        return None;
    }
    let colon = trimmed_line.find(':')?;
    let key = trimmed_line[..colon].trim();
    Some(key.trim_matches('"').trim_matches('\''))
}

fn persist_copilot_bytes(source: &str, value: bool, required: bool) -> Result<Option<String>, ()> {
    let kind = copilot_root_kind(source);
    match kind {
        CopilotRootKind::Invalid => {
            if required {
                Err(())
            } else {
                Ok(None)
            }
        }
        CopilotRootKind::EmptyOrComment => {
            let newline = newline_for(source);
            if source.is_empty() {
                return Ok(Some(format!(
                    "githubCopilot:{newline}  cloudAgent: {value}{newline}"
                )));
            }
            let mut edited = source.to_owned();
            if !edited.ends_with('\n') {
                edited.push_str(newline);
            }
            edited.push_str(&format!(
                "githubCopilot:{newline}  cloudAgent: {value}{newline}"
            ));
            Ok(Some(edited))
        }
        CopilotRootKind::NonMap => {
            if required {
                Err(())
            } else {
                let newline = newline_for(source);
                Ok(Some(format!(
                    "githubCopilot:{newline}  cloudAgent: {value}{newline}"
                )))
            }
        }
        CopilotRootKind::Mapping => {
            let lines = split_lines_with_offsets(source);
            let newline = newline_for(source);
            let mut section_line_index = None;
            for (index, (_start, _end, line)) in lines.iter().enumerate() {
                if top_level_key_name(line) == Some("githubCopilot") {
                    section_line_index = Some(index);
                    break;
                }
            }
            let rendered_key = format!("githubCopilot:{newline}  cloudAgent: {value}{newline}");
            if let Some(index) = section_line_index {
                let (start, key_end, key_line) = lines[index];
                let key_text = key_line.trim_end_matches(['\r', '\n']);
                let after_colon = key_text
                    .split_once(':')
                    .map(|(_, rest)| rest.trim())
                    .unwrap_or("");
                let inline_value = after_colon
                    .split(" #")
                    .next()
                    .unwrap_or(after_colon)
                    .split('\t')
                    .next()
                    .unwrap_or("")
                    .trim();
                let is_block_map = inline_value.is_empty();
                if !is_block_map {
                    let mut section_end = line_end(source, start);
                    // Replace any indented block lines that belong to a flow/scalar
                    // section, leaving following top-level comments intact.
                    for (_line_start, line_end_at, line) in lines.iter().skip(index + 1) {
                        let trimmed = line.trim_end_matches(['\r', '\n']);
                        if trimmed.trim().is_empty() {
                            continue;
                        }
                        if leading_whitespace(trimmed).is_empty() {
                            break;
                        }
                        section_end = *line_end_at;
                    }
                    let mut result = String::new();
                    result.push_str(&source[..start]);
                    result.push_str(&rendered_key);
                    result.push_str(&source[section_end..]);
                    return Ok(Some(result));
                }
                // Find this top-level mapping's block extent: through the last
                // indented non-blank line, not consuming following comments.
                let mut section_end = key_end;
                let mut last_indented_end = key_end;
                for (line_start, line_end_at, line) in lines.iter().skip(index + 1) {
                    let trimmed = line.trim_end_matches(['\r', '\n']);
                    if trimmed.trim().is_empty() {
                        continue;
                    }
                    if leading_whitespace(trimmed).is_empty() {
                        break;
                    }
                    let _ = line_start;
                    last_indented_end = *line_end_at;
                }
                section_end = last_indented_end.max(section_end);
                // Replace a nested cloudAgent line or insert one at the end of
                // the section block, preserving unrelated bytes/comments.
                let mut new_block = String::new();
                let mut cursor = start;
                let mut replaced = false;
                let mut nested_indent: Option<String> = None;
                for (line_start, line_end_at, line) in lines.iter().skip(index + 1) {
                    if *line_start >= section_end {
                        break;
                    }
                    let trimmed = line.trim_end_matches(['\r', '\n']);
                    let indent = leading_whitespace(trimmed);
                    if !indent.is_empty() && nested_indent.is_none() && !trimmed.trim().is_empty() {
                        nested_indent = Some(indent.to_owned());
                    }
                    if !replaced
                        && !indent.is_empty()
                        && trimmed.trim_start().starts_with("cloudAgent:")
                    {
                        new_block.push_str(&source[cursor..*line_start]);
                        new_block.push_str(indent);
                        new_block.push_str(&format!("cloudAgent: {value}{newline}"));
                        cursor = *line_end_at;
                        replaced = true;
                    }
                }
                new_block.push_str(&source[cursor..section_end]);
                if !replaced {
                    if !new_block.ends_with('\n') {
                        new_block.push_str(newline);
                    }
                    let indent = nested_indent.unwrap_or_else(|| "  ".to_owned());
                    new_block.push_str(&format!("{indent}cloudAgent: {value}{newline}"));
                }
                let mut result = String::new();
                result.push_str(&source[..start]);
                result.push_str(&new_block);
                result.push_str(&source[section_end..]);
                return Ok(Some(result));
            }
            let mut result = source.to_owned();
            if !result.ends_with('\n') {
                result.push_str(newline);
            }
            result.push_str(&rendered_key);
            Ok(Some(result))
        }
    }
}

pub(crate) fn persist_copilot_cloud_opt_in(
    project: &Path,
    value: bool,
    required: bool,
) -> Result<(), IntegrationError> {
    let config_path = project_config_path(project)
        .unwrap_or_else(|| project.join(OPENSPEC_DIR_NAME).join("config.yaml"));
    if fs::symlink_metadata(&config_path).is_err() {
        if !required {
            return Ok(());
        }
        if let Some(parent) = config_path.parent() {
            fs::create_dir_all(parent)
                .map_err(|error| IntegrationError::io("config_write_failed", parent, &error))?;
        }
        let content = format!("schema: spec-driven\ngithubCopilot:\n  cloudAgent: {value}\n");
        return fs::write(&config_path, content)
            .map_err(|error| IntegrationError::io("config_write_failed", &config_path, &error));
    }
    let source = fs::read_to_string(&config_path)
        .map_err(|error| IntegrationError::io("config_write_failed", &config_path, &error))?;
    match persist_copilot_bytes(&source, value, required) {
        Err(()) => Err(IntegrationError::new(
            "copilot_config_invalid",
            format!(
                "Cannot save the hosted Copilot setting in {}. Fix the YAML and run update again.",
                config_path.display()
            ),
        )),
        Ok(None) => Ok(()),
        Ok(Some(edited)) => fs::write(&config_path, edited)
            .map_err(|error| IntegrationError::io("config_write_failed", &config_path, &error)),
    }
}

/// Remove managed Copilot cloud files with pinned snapshot/restore semantics.
pub(crate) fn remove_copilot_cloud_files_rollback(
    project: &Path,
    ops: &mut dyn Ops,
    mut after_remove: impl FnMut() -> Result<(), IntegrationError>,
) -> Result<usize, IntegrationError> {
    let files = [
        (".github/workflows/copilot-setup-steps.yml", "workflows"),
        (".github/agents/openspec.agent.md", "agents"),
    ];
    let mut managed: Vec<(PathBuf, String)> = Vec::new();
    for (relative, kind) in files {
        let path = project.join(relative);
        if let Ok(content) = ops.read(&path)
            && is_managed_copilot(kind, &content)
        {
            managed.push((path, content));
        }
    }
    let mut removed: Vec<(PathBuf, String)> = Vec::new();
    let rollback = |removed: &[(PathBuf, String)], ops: &mut dyn Ops| {
        for (path, content) in removed {
            let _ = ops.write_file(path, content, "github-copilot");
        }
    };
    for (path, content) in managed {
        if let Err(error) = ops.remove_file(&path, "github-copilot") {
            rollback(&removed, ops);
            return Err(IntegrationError::io("copilot_remove_failed", &path, &error));
        }
        removed.push((path, content));
    }
    if let Err(error) = after_remove() {
        rollback(&removed, ops);
        return Err(error);
    }
    Ok(removed.len())
}

fn read_copilot_opt_in(project: &Path) -> Option<bool> {
    read_copilot_cloud_opt_in(project)
}

fn config_text(project: &Path) -> Option<String> {
    for name in ["config.yaml", "config.yml"] {
        let path = project.join(OPENSPEC_DIR_NAME).join(name);
        if let Ok(content) = fs::read_to_string(path) {
            return Some(content);
        }
    }
    None
}

fn persist_copilot_opt_in(project: &Path, value: bool) -> std::io::Result<()> {
    persist_copilot_cloud_opt_in(project, value, false)
        .map_err(|error| std::io::Error::other(error.message))
}

fn has_managed_copilot_files(project: &Path) -> bool {
    managed_copilot_files(project, &RealOps::at(project.to_path_buf()))
        .into_iter()
        .next()
        .is_some()
}

fn managed_copilot_files(project: &Path, ops: &dyn Ops) -> Vec<String> {
    let mut present = Vec::new();
    for (relative, kind) in [
        (".github/workflows/copilot-setup-steps.yml", "setup"),
        (".github/agents/openspec.agent.md", "agent"),
    ] {
        let path = project.join(relative);
        if let Ok(content) = ops.read(&path) {
            if is_managed_copilot(relative_kind(kind), &content) {
                present.push(relative.to_owned());
            }
        }
    }
    present
}

fn relative_kind(kind: &str) -> &str {
    kind
}

fn unmanaged_copilot_files(project: &Path, ops: &dyn Ops) -> Vec<String> {
    let mut collisions = Vec::new();
    for (relative, kind) in [
        (".github/workflows/copilot-setup-steps.yml", "setup"),
        (".github/agents/openspec.agent.md", "agent"),
    ] {
        let path = project.join(relative);
        if let Ok(content) = ops.read(&path) {
            if !is_managed_copilot(relative_kind(kind), &content) {
                collisions.push(relative.to_owned());
            }
        }
    }
    collisions
}

fn write_copilot_files(project: &Path, ops: &mut dyn Ops) -> Result<(), IntegrationError> {
    let files = [
        (
            ".github/workflows/copilot-setup-steps.yml",
            assets::COPILOT_SETUP_STEPS,
        ),
        (".github/agents/openspec.agent.md", assets::COPILOT_AGENT),
    ];
    for (relative, content) in files {
        let path = project.join(relative);
        let existing = ops.read(&path).ok();
        let kind = if relative.contains("workflows") {
            "setup"
        } else {
            "agent"
        };
        if let Some(existing) = existing {
            if is_managed_copilot(kind, &existing) {
                if existing != content {
                    ops.write_file(&path, content, "github-copilot")
                        .map_err(|error| {
                            IntegrationError::io("copilot_write_failed", &path, &error)
                        })?;
                }
            }
        } else {
            ops.write_file(&path, content, "github-copilot")
                .map_err(|error| IntegrationError::io("copilot_write_failed", &path, &error))?;
        }
    }
    Ok(())
}

fn remove_copilot_files(project: &Path, ops: &mut dyn Ops) -> Result<usize, IntegrationError> {
    let mut removed = 0;
    for (relative, kind) in [
        (".github/workflows/copilot-setup-steps.yml", "setup"),
        (".github/agents/openspec.agent.md", "agent"),
    ] {
        let path = project.join(relative);
        if let Ok(content) = ops.read(&path) {
            if is_managed_copilot(relative_kind(kind), &content) {
                ops.remove_file(&path, "github-copilot").map_err(|error| {
                    IntegrationError::io("copilot_remove_failed", &path, &error)
                })?;
                removed += 1;
            }
        }
    }
    Ok(removed)
}

fn migrate_profile_if_needed(
    env: &HostEnv,
    project: &Path,
    ops: &dyn Ops,
) -> Result<Option<String>, IntegrationError> {
    if super::global_config_is_unreadable(env) {
        return Ok(None);
    }
    let Some(path) = env.global_config_path() else {
        return Ok(None);
    };
    if path.exists() {
        let value = super::read_regular_text(&path)
            .and_then(|text| serde_json::from_str::<serde_json::Value>(&text).ok());
        let Some(value) = value.filter(serde_json::Value::is_object) else {
            return Ok(None);
        };
        if value.get("profile").is_some() {
            return Ok(None);
        }
    }
    let tools: Vec<&Tool> = detect::available_tools(project, ops);
    let installed = skills::scan_installed_workflows_for_migration(project, &tools, ops);
    if installed.is_empty() {
        return Ok(None);
    }
    let is_core = installed.len() == skills::CORE_WORKFLOWS.len()
        && skills::CORE_WORKFLOWS
            .iter()
            .all(|core| installed.iter().any(|workflow| workflow == core));
    let profile = if is_core { "core" } else { "custom" };
    let mut extra = String::new();
    if profile == "custom" {
        extra = format!(
            "Migrated: custom profile with {} workflows",
            installed.len()
        );
    }
    write_global_config_migration(env, &path, profile, &installed)?;
    Ok(if extra.is_empty() { None } else { Some(extra) })
}

fn write_global_config_migration(
    env: &HostEnv,
    path: &Path,
    profile: &str,
    workflows: &[String],
) -> Result<(), IntegrationError> {
    let existing = super::read_regular_text(path);
    let content =
        super::profile_config::migrate_global_config(existing.as_deref(), profile, workflows)
            .ok_or_else(|| {
                IntegrationError::new(
                    "config_write_failed",
                    "The global config could not be parsed; leaving it unchanged.",
                )
            })?;
    atomic_write_0600(path, &content)?;
    let _ = env;
    Ok(())
}

pub fn atomic_write_0600(path: &Path, content: &str) -> Result<(), IntegrationError> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)
            .map_err(|error| IntegrationError::io("config_write_failed", parent, &error))?;
    }
    let temporary = path.with_extension(format!("tmp.{}", std::process::id()));
    fs::write(&temporary, content)
        .map_err(|error| IntegrationError::io("config_write_failed", &temporary, &error))?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = fs::set_permissions(&temporary, fs::Permissions::from_mode(0o600));
    }
    fs::rename(&temporary, path)
        .map_err(|error| IntegrationError::io("config_write_failed", path, &error))?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn language_validation_rejects_control_characters() {
        assert!(validate_language(Some("Spanish")).unwrap().is_some());
        assert!(validate_language(Some("")).is_err());
        assert!(validate_language(Some("a\u{0}b")).is_err());
        assert!(validate_language(Some("a\u{202e}b")).is_err());
    }

    #[test]
    fn config_template_matches_captured_asset() {
        assert_eq!(serialize_config(None), assets::CONFIG_TEMPLATE);
    }

    #[test]
    fn profile_validation() {
        assert!(parse_profile(Some("core")).unwrap().is_some());
        assert!(parse_profile(Some("custom")).unwrap().is_some());
        assert!(parse_profile(Some("other")).is_err());
    }
}
