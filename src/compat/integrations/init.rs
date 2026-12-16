//! `init` — the pinned noninteractive skills-only integration flow
//! (I5-INIT-01..22).
//!
//! Project scope only: any resolved global skill scope is refused before
//! mutation (I5-D-03). `--tools none` still creates the structure and config.

use std::{
    fs,
    path::{Path, PathBuf},
};

use super::{
    HostEnv, IntegrationError, OPENSPEC_DIR_NAME, assets,
    catalog::{self, Tool},
    detect, legacy,
    plan::{Ops, RealOps},
    scope_config,
    skills::{self, Profile},
};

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
    let scope = resolve_scope(env, options.scope.as_deref())?;
    if scope != "project" {
        return Err(unsupported_global_scope());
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
    }

    // Tool detection is project-local only.
    let ops = RealOps::at(project.clone());
    let detected = detect::available_tools(&project, &ops);
    let configured_before: Vec<String> = detect::configured_tool_ids(&project, &ops);
    let was_configured = |tool: &str| configured_before.iter().any(|id| id == tool);

    let selected_ids = match explicit_tools {
        Some(ids) => ids,
        None if env.interactive() => {
            super::prompt::pick_tools(&project, &detected, &configured_before, env, extend_mode)?
        }
        None => resolve_selected_tools(None, &detected)?,
    };
    let selected: Vec<&'static Tool> = selected_ids
        .iter()
        .filter_map(|id| catalog::tool(id))
        .collect();

    // --language cannot differ from an existing config's context.
    if let Some(language) = &language {
        assert_language_can_be_applied(&project, &openspec, language)?;
    }

    if extend_mode {
        // Record before later setup steps so an interrupted/failed run still
        // notes the project (INIT-19).
        super::remember_project(env, &project);
    }

    // Legacy cleanup and former-root migration before generation (init).
    let mut ops = RealOps::at(project.clone());
    // Noninteractive: the pinned init auto-cleans. A pointer repo installs
    // integrations only, so it skips the repo-local legacy cleanup.
    let legacy_report = if integrations_only {
        legacy::LegacyReport::default()
    } else {
        legacy::cleanup_legacy(&project, &mut ops)?
    };
    let migrated = legacy::migrate_legacy_roots(&project, &mut ops)?;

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

    // Profile migration only on extend-mode init (never fresh init).
    let migration_line = if extend_mode {
        migrate_profile_if_needed(env, &project, &ops).unwrap_or(None)
    } else {
        None
    };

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
    lines.push(String::new());
    lines.push("Getting started:".to_owned());
    lines.push(format!(
        "  Start your first change: {} \"your idea\"",
        skill_reference("propose")
    ));
    let missing: Vec<&str> = skills::ALL_WORKFLOWS
        .iter()
        .copied()
        .filter(|workflow| !workflows.iter().any(|current| current == workflow))
        .collect();
    if !selected.is_empty() && !missing.is_empty() {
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
    lines.push(String::new());
    lines.push("Learn more: https://github.com/Fission-AI/OpenSpec".to_owned());
    lines.push("Feedback:   https://github.com/Fission-AI/OpenSpec/issues".to_owned());
    if selected.iter().any(|tool| tool.requires_ide_restart) {
        lines.push(String::new());
        lines.push("Restart your IDE to refresh skills.".to_owned());
    }
    lines.push(String::new());

    if let Some(line) = migration_line {
        lines.insert(0, line);
    }
    for line in &legacy_report.modified {
        lines.insert(0, format!("Cleaned legacy markers from {line}"));
    }
    for line in &legacy_report.deleted {
        lines.insert(0, format!("Removed {line}"));
    }
    for line in &migrated {
        lines.insert(0, format!("Migrated {line}"));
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

fn unsupported_global_scope() -> IntegrationError {
    IntegrationError::new(
        "unsupported_global_scope",
        "Global skill scope is not supported by this engine. Skills are installed in the project (.agents/skills).",
    )
    .with_fix("Run with --scope project (the default).")
}

fn resolve_scope(env: &HostEnv, explicit: Option<&str>) -> Result<String, IntegrationError> {
    if let Some(scope) = explicit {
        return match scope {
            "project" => Ok("project".to_owned()),
            "global" => Err(unsupported_global_scope()),
            other => Err(IntegrationError::new(
                "invalid_scope",
                format!("Invalid --scope \"{other}\". Use global or project."),
            )),
        };
    }
    if let Some(scope) = env
        .skills_scope
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        return match scope {
            "project" => Ok("project".to_owned()),
            "global" => Err(unsupported_global_scope()),
            other => Err(IntegrationError::new(
                "invalid_scope",
                format!("Invalid OPENSPEC_SKILLS_SCOPE \"{other}\". Use global or project."),
            )),
        };
    }
    if saved_skills_scope(env).as_deref() == Some("global") {
        return Err(unsupported_global_scope());
    }
    // I5-D-03: the pinned default was global; the engine default is project.
    Ok("project".to_owned())
}

fn saved_skills_scope(env: &HostEnv) -> Option<String> {
    let path = env.global_config_path()?;
    let text = super::read_regular_text(&path)?;
    let value: serde_json::Value = serde_json::from_str(&text).ok()?;
    value
        .get("skillsScope")
        .and_then(serde_json::Value::as_str)
        .map(str::to_owned)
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
    profile: &Option<Profile>,
    env: &HostEnv,
) -> Result<Vec<String>, IntegrationError> {
    let (profile, custom) = match profile {
        Some(profile) => (*profile, None),
        None => {
            let path = env.global_config_path();
            let raw = path
                .as_deref()
                .and_then(super::read_regular_text)
                .and_then(|text| serde_json::from_str::<serde_json::Value>(&text).ok());
            match raw {
                Some(value) => {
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
                None => (Profile::Core, None),
            }
        }
    };
    Ok(skills::profile_workflows(profile, custom.as_deref()))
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
        .filter(|token| !valid.contains(&token.as_str()))
        .map(|token| token.as_str())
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

fn read_copilot_opt_in(project: &Path) -> Option<bool> {
    let content = config_text(project)?;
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
    let Some(path) = ["config.yaml", "config.yml"]
        .iter()
        .map(|name| project.join(OPENSPEC_DIR_NAME).join(name))
        .find(|path| path.exists())
    else {
        return Ok(());
    };
    let content = super::read_regular_text(&path)
        .ok_or_else(|| std::io::Error::new(std::io::ErrorKind::NotFound, "not a regular file"))?;
    if content
        .lines()
        .any(|line| line.trim_start().starts_with("githubCopilot:"))
    {
        return Ok(());
    }
    let mut updated = content;
    if !updated.ends_with('\n') {
        updated.push('\n');
    }
    updated.push_str(&format!("githubCopilot:\n  cloudAgent: {value}\n"));
    guard_managed_file(project, &path).map_err(|error| {
        std::io::Error::new(std::io::ErrorKind::PermissionDenied, error.message)
    })?;
    fs::write(path, updated)
}

fn is_managed_copilot(path: &str, content: &str) -> bool {
    let normalized = content.replace("\r\n", "\n");
    match path {
        "setup" => normalized == assets::COPILOT_SETUP_STEPS.replace("\r\n", "\n"),
        _ => {
            normalized == assets::COPILOT_AGENT.replace("\r\n", "\n")
                || normalized
                    .contains("Generated by OpenSpec for GitHub Copilot coding agent support.")
                || (normalized.contains("# OpenSpec Agent")
                    && normalized.contains("name: OpenSpec"))
        }
    }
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
    let Some(path) = env.global_config_path() else {
        return Ok(None);
    };
    let raw = super::read_regular_text(&path);
    if let Some(text) = &raw {
        if let Ok(value) = serde_json::from_str::<serde_json::Value>(text) {
            if value.get("profile").is_some() {
                return Ok(None);
            }
        }
    }
    let tools: Vec<&Tool> = detect::configured_tools(project, ops);
    let installed = skills::scan_installed_workflows(project, &tools, ops);
    if installed.is_empty() {
        return Ok(None);
    }
    let is_core = !installed.is_empty()
        && installed
            .iter()
            .all(|workflow| skills::CORE_WORKFLOWS.iter().any(|core| core == workflow));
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
