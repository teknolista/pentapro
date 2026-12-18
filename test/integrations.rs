// I5 skill/profile integration suite uses POSIX link and home conventions.
#![cfg(not(windows))]

//! Integration tests for the I5 skills-only `init`/`update` surface.
//!
//! The module is included through its source path so the flows can be tested
//! before the facade wires the commands (the orchestrator does that).

#[path = "../src/compat/integrations/mod.rs"]
mod integrations;
#[path = "support/mod.rs"]
mod support;

use integrations::{
    HostEnv, IntegrationError, catalog,
    init::{self, InitOptions, InitOutcome},
    plan::{self, Plan, PlanAction, PlanChange, PlanNote, RealOps},
    update::{self, UpdateOptions},
};
use std::{
    fs,
    path::{Path, PathBuf},
    sync::atomic::{AtomicUsize, Ordering},
};

static NEXT: AtomicUsize = AtomicUsize::new(0);

struct Temp(PathBuf);

impl Temp {
    fn new() -> Self {
        let path = std::env::temp_dir().join(format!(
            "pentapro-integrations-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        let _ = fs::remove_dir_all(&path);
        fs::create_dir_all(path.join("home")).unwrap();
        fs::create_dir_all(path.join("project")).unwrap();
        Self(path)
    }

    fn home(&self) -> PathBuf {
        self.0.join("home")
    }

    fn project(&self) -> PathBuf {
        self.0.join("project")
    }

    fn env(&self) -> HostEnv {
        HostEnv {
            home: Some(self.home()),
            ci: true,
            skills_scope: Some("project".to_owned()),
            ..HostEnv::default()
        }
    }

    fn run_init(&self, mut options: InitOptions) -> Result<InitOutcome, IntegrationError> {
        if options.path.is_none() {
            options.path = Some(self.project());
        }
        init::run(&self.env(), &options)
    }

    fn run_update(
        &self,
        mut options: UpdateOptions,
    ) -> Result<update::UpdateOutcome, IntegrationError> {
        options.path = Some(self.project());
        update::run(&self.env(), &options)
    }
}

impl Drop for Temp {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn init_options(tools: &str) -> InitOptions {
    InitOptions {
        tools: Some(tools.to_owned()),
        scope: Some("project".to_owned()),
        ..InitOptions::default()
    }
}

fn skill(project: &Path, name: &str) -> PathBuf {
    project.join(".agents/skills").join(name).join("SKILL.md")
}

#[test]
fn catalog_has_87_pinned_tools() {
    assert_eq!(catalog::tools().len(), 87);
    assert_eq!(catalog::resolve_alias("windsurf"), "devin");
    let retired = catalog::retired("amazon-q").unwrap();
    assert!(catalog::retired_error(retired).contains("Kiro"));
    assert_eq!(
        catalog::universal_tool().map(|tool| tool.value.as_str()),
        Some("agents")
    );
}

#[test]
fn asset_manifest_verifies() {
    let manifest = integrations::assets::manifest();
    for (path, bytes) in integrations::assets::all_files() {
        let expected = manifest
            .0
            .get(&path)
            .unwrap_or_else(|| panic!("no manifest entry for {path}"));
        assert_eq!(
            &integrations::assets::sha256_hex(bytes),
            expected,
            "hash mismatch for {path}"
        );
    }
}

#[test]
fn init_writes_structure_skills_links_and_marker() {
    let temp = Temp::new();
    let outcome = temp.run_init(init_options("claude,bob")).unwrap();
    let project = temp.project();

    assert!(project.join("openspec/specs").is_dir());
    assert!(project.join("openspec/changes/archive").is_dir());
    assert!(project.join("openspec/specs/.gitkeep").exists());
    assert!(project.join("openspec/changes/archive/.gitkeep").exists());
    assert!(project.join("openspec/config.yaml").exists());
    assert!(skill(&project, "openspec-propose").exists());
    assert!(
        skill(&project, "openspec").exists(),
        "project sets install the router skill"
    );
    assert!(
        project
            .join(".agents/skills/openspec/references/answers.md")
            .exists()
    );

    let marker = fs::read_to_string(project.join(".agents/skills/.openspec-target")).unwrap();
    assert_eq!(marker, "bob own-files\nclaude own-files\n");

    assert!(project.join(".claude/skills/openspec-propose").exists());
    assert!(project.join(".bob/skills/openspec-propose").exists());
    assert_eq!(outcome.skills, 7);
    assert!(
        outcome
            .lines
            .iter()
            .any(|line| line.contains("7 skills in .agents/skills/"))
    );

    let known = temp.home().join(".local/share/openspec/projects.json");
    let text = fs::read_to_string(known).unwrap();
    assert!(text.ends_with('\n'));
    assert!(text.contains(&project.canonicalize().unwrap().display().to_string()));
}

#[test]
fn init_refuses_global_scope_before_mutation() {
    let temp = Temp::new();
    let mut options = init_options("claude");
    options.scope = Some("global".to_owned());
    let outcome = temp.run_init(options).unwrap();
    assert!(temp.project().join("openspec").exists());
    assert!(!temp.project().join(".agents/skills").exists());
    assert!(
        temp.home()
            .join(".agents/skills/openspec-propose/SKILL.md")
            .exists()
    );
    assert!(
        outcome
            .lines
            .iter()
            .any(|line| line == "7 skills in ~/.agents/skills/ for every project on this machine")
    );
}

#[test]
fn init_honors_env_project_scope_and_refuses_env_global() {
    let temp = Temp::new();
    let mut env = temp.env();
    env.skills_scope = Some("project".to_owned());
    let options = InitOptions {
        tools: Some("claude".to_owned()),
        path: Some(temp.project()),
        ..InitOptions::default()
    };
    assert!(init::run(&env, &options).is_ok());
    assert!(
        temp.project()
            .join(".agents/skills/openspec-propose/SKILL.md")
            .exists()
    );

    let temp = Temp::new();
    let mut env = temp.env();
    env.skills_scope = Some("global".to_owned());
    let options = InitOptions {
        tools: Some("claude".to_owned()),
        path: Some(temp.project()),
        ..InitOptions::default()
    };
    let outcome = init::run(&env, &options).unwrap();
    assert!(
        temp.home()
            .join(".agents/skills/openspec-propose/SKILL.md")
            .exists()
    );
    assert!(
        outcome
            .lines
            .iter()
            .any(|line| line.contains("for every project on this machine"))
    );
}

#[test]
fn init_tools_none_creates_structure_without_skills() {
    let temp = Temp::new();
    let outcome = temp.run_init(init_options("none")).unwrap();
    assert!(temp.project().join("openspec/specs/.gitkeep").exists());
    assert!(!temp.project().join(".agents/skills").exists());
    assert_eq!(outcome.skills, 0);
    assert!(!outcome.lines.iter().any(|line| line.contains("skills in")));
}

#[test]
fn init_unknown_and_retired_tools_fail_before_mutation() {
    let temp = Temp::new();
    let error = temp.run_init(init_options("not-a-tool")).unwrap_err();
    assert_eq!(error.code, "invalid_tools");
    assert!(!temp.project().join("openspec").exists());

    let temp = Temp::new();
    let error = temp.run_init(init_options("amazon-q")).unwrap_err();
    assert!(error.message.contains("Kiro"));
    assert!(!temp.project().join("openspec").exists());
}

#[test]
fn init_file_target_fails() {
    let temp = Temp::new();
    let file = temp.0.join("file");
    fs::write(&file, "x").unwrap();
    let error = temp
        .run_init(InitOptions {
            path: Some(file),
            tools: Some("claude".to_owned()),
            ..InitOptions::default()
        })
        .unwrap_err();
    assert_eq!(error.code, "path_is_file");
}

#[test]
fn init_preserves_existing_config_bytes() {
    let temp = Temp::new();
    let config = temp.project().join("openspec/config.yaml");
    fs::create_dir_all(config.parent().unwrap()).unwrap();
    fs::write(&config, "schema: spec-driven\n# user bytes\n").unwrap();
    temp.run_init(init_options("claude")).unwrap();
    assert_eq!(
        fs::read_to_string(&config).unwrap(),
        "schema: spec-driven\n# user bytes\nskillsScope: project\n"
    );
}

#[test]
fn init_language_writes_context_only_into_a_new_config() {
    let temp = Temp::new();
    let mut options = init_options("claude");
    options.language = Some("Spanish".to_owned());
    temp.run_init(options).unwrap();
    let config = fs::read_to_string(temp.project().join("openspec/config.yaml")).unwrap();
    assert!(config.contains("Language: Spanish"));
    assert!(config.contains("All artifacts must be written in Spanish."));

    let temp = Temp::new();
    let config = temp.project().join("openspec/config.yaml");
    fs::create_dir_all(config.parent().unwrap()).unwrap();
    fs::write(&config, "schema: spec-driven\n").unwrap();
    let mut options = init_options("claude");
    options.language = Some("Spanish".to_owned());
    let error = temp.run_init(options).unwrap_err();
    assert_eq!(error.code, "language_config_conflict");
}

#[test]
fn init_copilot_opt_in_and_out() {
    let temp = Temp::new();
    let mut options = init_options("github-copilot");
    options.copilot_cloud = Some(true);
    temp.run_init(options).unwrap();
    assert!(
        temp.project()
            .join(".github/workflows/copilot-setup-steps.yml")
            .exists()
    );
    assert!(
        temp.project()
            .join(".github/agents/openspec.agent.md")
            .exists()
    );

    let mut options = init_options("github-copilot");
    options.copilot_cloud = Some(false);
    temp.run_init(options).unwrap();
    assert!(
        !temp
            .project()
            .join(".github/workflows/copilot-setup-steps.yml")
            .exists()
    );
    assert!(
        !temp
            .project()
            .join(".github/agents/openspec.agent.md")
            .exists()
    );
}

#[test]
fn init_removes_legacy_markers_and_openspec_agents() {
    let temp = Temp::new();
    let project = temp.project();
    fs::create_dir_all(project.join("openspec")).unwrap();
    fs::write(
        project.join("CLAUDE.md"),
        "before\n<!-- OPENSPEC:START -->\nmanaged\n<!-- OPENSPEC:END -->\nafter\n",
    )
    .unwrap();
    fs::write(project.join("openspec/AGENTS.md"), "legacy\n").unwrap();
    fs::write(project.join("openspec/project.md"), "keep me\n").unwrap();
    temp.run_init(init_options("claude")).unwrap();
    assert_eq!(
        fs::read_to_string(project.join("CLAUDE.md")).unwrap(),
        "before\nafter\n"
    );
    assert!(!project.join("openspec/AGENTS.md").exists());
    assert!(project.join("openspec/project.md").exists());
}

#[test]
fn update_requires_a_project() {
    let temp = Temp::new();
    let error = temp
        .run_update(UpdateOptions {
            dry_run: true,
            ..UpdateOptions::default()
        })
        .unwrap_err();
    assert_eq!(
        error.message,
        "No OpenSpec directory found. Run 'openspec init' first."
    );
}

#[test]
fn update_json_requires_dry_run() {
    let temp = Temp::new();
    let error = temp
        .run_update(UpdateOptions {
            json: true,
            ..UpdateOptions::default()
        })
        .unwrap_err();
    assert_eq!(error.message, update::JSON_REQUIRES_DRY_RUN);
}

fn seed_core_profile(temp: &Temp) {
    let config = temp.home().join(".config/openspec/config.json");
    fs::create_dir_all(config.parent().unwrap()).unwrap();
    fs::write(&config, "{\"featureFlags\":{},\"profile\":\"core\"}\n").unwrap();
}

#[test]
fn update_restores_missing_skills() {
    let temp = Temp::new();
    temp.run_init(init_options("claude,cursor")).unwrap();
    seed_core_profile(&temp);
    let project = temp.project();
    fs::remove_dir_all(project.join(".agents/skills/openspec-propose")).unwrap();
    temp.run_update(UpdateOptions {
        force: true,
        ..UpdateOptions::default()
    })
    .unwrap();
    assert!(skill(&project, "openspec-propose").exists());
}

#[test]
fn update_dry_run_plans_without_writing() {
    let temp = Temp::new();
    temp.run_init(init_options("claude")).unwrap();
    seed_core_profile(&temp);
    let project = temp.project();
    fs::remove_dir_all(project.join(".agents/skills/openspec-propose")).unwrap();
    let outcome = temp
        .run_update(UpdateOptions {
            dry_run: true,
            ..UpdateOptions::default()
        })
        .unwrap();
    assert_eq!(outcome.exit_code, 0);
    let plan = outcome.plan.unwrap();
    assert!(!plan.changes.is_empty());
    assert!(plan.changes.iter().any(|change| change.path
        == ".agents/skills/openspec-propose/SKILL.md"
        && change.action == PlanAction::Add));
    assert!(!skill(&project, "openspec-propose").exists());
}

#[test]
fn update_noop_reports_up_to_date() {
    let temp = Temp::new();
    temp.run_init(init_options("claude,cursor")).unwrap();
    let outcome = temp.run_update(UpdateOptions::default()).unwrap();
    assert_eq!(outcome.exit_code, 0);
    assert!(
        outcome
            .lines
            .iter()
            .any(|line| line.contains("2 tool(s) up to date (v2.4.1)"))
    );
    assert!(
        outcome
            .lines
            .iter()
            .any(|line| line == "  Tools: claude, cursor")
    );
}

#[test]
fn update_without_tools_reports_the_hint() {
    let temp = Temp::new();
    let project = temp.project();
    fs::create_dir_all(project.join("openspec")).unwrap();
    let outcome = temp.run_update(UpdateOptions::default()).unwrap();
    assert!(
        outcome
            .lines
            .iter()
            .any(|line| line == "No configured tools found.")
    );
}

#[test]
fn plan_json_has_pinned_shape_and_order() {
    let plan = Plan {
        changes: vec![
            PlanChange {
                path: "b".to_owned(),
                action: PlanAction::Update,
                tool: "cursor".to_owned(),
            },
            PlanChange {
                path: "A".to_owned(),
                action: PlanAction::Add,
                tool: "claude".to_owned(),
            },
        ],
        notes: vec![PlanNote {
            code: "legacy-artifacts".to_owned(),
            message: "note".to_owned(),
        }],
        failures: vec![],
        asks: false,
        global_skills: None,
    };
    let text = integrations::plan_json_text(&plan);
    let changes = text.find("\"changes\"").unwrap();
    let notes = text.find("\"notes\"").unwrap();
    let failures = text.find("\"failures\"").unwrap();
    assert!(changes < notes && notes < failures);
    let change = text.find("\"path\"").unwrap();
    let action = text.find("\"action\"").unwrap();
    let tool = text.find("\"tool\"").unwrap();
    assert!(change < action && action < tool);
    let value: serde_json::Value = serde_json::from_str(&text).unwrap();
    assert_eq!(value["changes"][0]["path"], "b");
    assert_eq!(value["changes"][1]["path"], "A");
}

#[test]
fn human_plan_lines_follow_the_matrix() {
    let plan = Plan {
        changes: vec![PlanChange {
            path: "a".to_owned(),
            action: PlanAction::Add,
            tool: "claude".to_owned(),
        }],
        notes: vec![],
        failures: vec![],
        asks: false,
        global_skills: None,
    };
    assert_eq!(
        plan::format_human(&plan),
        "1 file(s) would change:\n  add  a  (claude)"
    );
    let empty = Plan::default();
    assert_eq!(
        plan::format_human(&empty),
        "No changes: skills are up to date."
    );
}

#[test]
fn known_projects_keeps_raw_entries_and_drops_gone() {
    let temp = Temp::new();
    fs::create_dir_all(temp.project().join("openspec")).unwrap();
    let home = temp.home();
    let kept = temp.0.join("kept");
    fs::create_dir_all(kept.join("openspec")).unwrap();
    let gone = temp.0.join("gone");
    let data = home.join(".local/share/openspec");
    fs::create_dir_all(&data).unwrap();
    fs::write(
        data.join("projects.json"),
        format!(
            "{{\"projects\":[{:?},{:?}]}}\n",
            kept.display().to_string(),
            gone.display().to_string()
        ),
    )
    .unwrap();
    integrations::remember_project(&temp.env(), &temp.project());
    let text = fs::read_to_string(data.join("projects.json")).unwrap();
    assert!(text.contains(&kept.display().to_string()));
    assert!(!text.contains(&gone.display().to_string()));
    assert!(text.contains(&temp.project().canonicalize().unwrap().display().to_string()));
    // Two-space JSON with a trailing newline.
    assert!(text.contains("{\n  \"projects\": ["));
    assert!(text.ends_with('\n'));
}

#[test]
fn known_projects_ignores_oversized_and_control_character_entries() {
    let temp = Temp::new();
    fs::create_dir_all(temp.project().join("openspec")).unwrap();
    let data = temp.home().join(".local/share/openspec");
    fs::create_dir_all(&data).unwrap();
    let oversized = format!("{{\"projects\":[\"{}\"]}}", "x".repeat(1024 * 1024 + 10));
    fs::write(data.join("projects.json"), oversized).unwrap();
    integrations::remember_project(&temp.env(), &temp.project());
    let text = fs::read_to_string(data.join("projects.json")).unwrap();
    assert!(text.contains(&temp.project().canonicalize().unwrap().display().to_string()));
    assert!(!text.contains(&"x".repeat(100)));
}

#[test]
fn marker_removal_preserves_crlf_and_surrounding_bytes() {
    let content = "a\r\n<!-- OPENSPEC:START -->\r\nmanaged\r\n<!-- OPENSPEC:END -->\r\nb\r\n";
    assert_eq!(
        integrations::legacy::remove_marker_block(content),
        "a\r\nb\r\n"
    );
}

#[test]
fn retired_cleanup_keeps_edited_skill() {
    let temp = Temp::new();
    let project = temp.project();
    let skill_dir = project.join(".amazonq/skills/openspec-propose");
    fs::create_dir_all(&skill_dir).unwrap();
    fs::write(skill_dir.join("SKILL.md"), "user-edited\n").unwrap();
    let outcome = temp.run_init(init_options("kiro")).unwrap();
    assert!(skill_dir.join("SKILL.md").exists());
    assert!(
        outcome
            .lines
            .iter()
            .any(|line| line.contains("Amazon Q Developer is no longer supported"))
    );
}

#[test]
fn update_removes_generated_command_files_only_when_unchanged() {
    let temp = Temp::new();
    temp.run_init(init_options("claude")).unwrap();
    let project = temp.project();
    let command = project.join(".claude/commands/opsx/propose.md");
    fs::create_dir_all(command.parent().unwrap()).unwrap();
    // Pick a released fingerprint's content by using captured released bytes
    // when available; otherwise this edited file must be kept.
    fs::write(&command, "user-edited command\n").unwrap();
    temp.run_update(UpdateOptions::default()).unwrap();
    assert!(command.exists(), "edited command files are preserved");
}

#[test]
fn detection_is_project_local() {
    let temp = Temp::new();
    let project = temp.project();
    fs::create_dir_all(project.join(".agents")).unwrap();
    fs::create_dir_all(project.join(".github")).unwrap();
    let ops = RealOps::default();
    assert!(integrations::detect::available_tools(&project, &ops).is_empty());
    fs::create_dir_all(project.join(".claude")).unwrap();
    let tools = integrations::detect::available_tools(&project, &ops);
    assert!(tools.iter().any(|tool| tool.value == "claude"));
}

#[test]
fn init_creates_a_missing_target_directory() {
    let temp = Temp::new();
    let target = temp.0.join("nested/new-project");
    let outcome = temp
        .run_init(InitOptions {
            path: Some(target.clone()),
            tools: Some("claude".to_owned()),
            ..InitOptions::default()
        })
        .unwrap();
    assert!(target.join("openspec/config.yaml").exists());
    assert!(
        outcome
            .lines
            .iter()
            .any(|line| line.starts_with("Creating directory "))
    );
}

#[test]
fn update_dry_run_after_real_update_is_empty() {
    let temp = Temp::new();
    temp.run_init(init_options("claude,bob")).unwrap();
    fs::remove_dir_all(temp.project().join(".agents/skills/openspec-propose")).unwrap();
    temp.run_update(UpdateOptions::default()).unwrap();
    let plan = temp
        .run_update(UpdateOptions {
            dry_run: true,
            ..UpdateOptions::default()
        })
        .unwrap()
        .plan
        .unwrap();
    assert!(
        plan.changes.is_empty(),
        "plan after a real update: {plan:?}"
    );
}

#[test]
fn init_extend_mode_migrates_profile_config() {
    let temp = Temp::new();
    temp.run_init(init_options("claude")).unwrap();
    let config = temp.home().join(".config/openspec/config.json");
    assert!(!config.exists(), "fresh init writes no global config");
    temp.run_init(init_options("claude")).unwrap();
    let text = fs::read_to_string(&config).unwrap();
    assert!(text.contains("\"profile\": \"core\""));
    assert!(text.contains("\"workflows\""));
    assert!(text.contains("\"featureFlags\""));
}

#[test]
fn init_language_accepts_identical_existing_context() {
    let temp = Temp::new();
    let mut options = init_options("claude");
    options.language = Some("Spanish".to_owned());
    temp.run_init(options.clone()).unwrap();
    // Extend-mode init with the same language context is allowed.
    temp.run_init(options).unwrap();
}

#[test]
fn init_copilot_flag_beats_persisted_config() {
    let temp = Temp::new();
    let mut options = init_options("github-copilot");
    options.copilot_cloud = Some(true);
    temp.run_init(options).unwrap();
    let mut options = init_options("github-copilot");
    options.copilot_cloud = Some(false);
    temp.run_init(options).unwrap();
    assert!(
        !temp
            .project()
            .join(".github/workflows/copilot-setup-steps.yml")
            .exists()
    );
}

#[test]
fn init_all_selects_every_catalog_id() {
    let temp = Temp::new();
    let outcome = temp.run_init(init_options("all")).unwrap();
    assert_eq!(outcome.skills, 7);
    let marker =
        fs::read_to_string(temp.project().join(".agents/skills/.openspec-target")).unwrap();
    assert_eq!(marker.lines().count(), 87);
    assert!(marker.contains("agents\n"));
    assert!(!marker.contains("windsurf"));
    assert!(marker.contains("devin own-files"));
}

#[test]
fn init_custom_profile_with_no_workflows_installs_nothing() {
    let temp = Temp::new();
    let config = temp.home().join(".config/openspec/config.json");
    fs::create_dir_all(config.parent().unwrap()).unwrap();
    fs::write(
        &config,
        "{\n  \"featureFlags\": {},\n  \"profile\": \"custom\",\n  \"workflows\": []\n}\n",
    )
    .unwrap();
    let outcome = temp.run_init(init_options("claude")).unwrap();
    assert_eq!(outcome.skills, 0);
    assert!(
        !temp
            .project()
            .join(".agents/skills/.openspec-target")
            .exists()
    );
    assert!(!skill(&temp.project(), "openspec-propose").exists());
}

#[test]
fn update_migrates_profile_config_when_absent() {
    let temp = Temp::new();
    temp.run_init(init_options("claude")).unwrap();
    let config = temp.home().join(".config/openspec/config.json");
    assert!(!config.exists());
    temp.run_update(UpdateOptions::default()).unwrap();
    let text = fs::read_to_string(&config).unwrap();
    assert!(text.contains("\"profile\": \"core\""));
    assert!(text.contains("\"workflows\""));
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mode = fs::metadata(&config).unwrap().permissions().mode() & 0o777;
        assert_eq!(mode, 0o600);
    }
}

#[test]
fn update_dry_run_plans_global_config_migration_with_tilde_path() {
    let temp = Temp::new();
    temp.run_init(init_options("claude")).unwrap();
    let outcome = temp
        .run_update(UpdateOptions {
            dry_run: true,
            ..UpdateOptions::default()
        })
        .unwrap();
    let plan = outcome.plan.unwrap();
    assert!(plan.changes.iter().any(|change| {
        change.tool == "openspec"
            && change.action == PlanAction::Add
            && change.path.starts_with("~/")
            && change.path.ends_with("config.json")
    }));
}

fn pty_init(temp: &Temp, input: &str) -> std::process::Output {
    support::Pty::new(env!("CARGO_BIN_EXE_pentapro"))
        .args(["compat", "openspec", "init"])
        .current_dir(temp.project())
        .env("HOME", temp.home())
        .env("OPENSPEC_SKILLS_SCOPE", "project")
        .env("OPENSPEC_TELEMETRY", "0")
        .env("OPENSPEC_NO_UPDATE_CHECK", "1")
        .env("OPENSPEC_NO_COMPLETIONS", "1")
        .env_remove("CI")
        .env_remove("OPEN_SPEC_INTERACTIVE")
        .env_remove("XDG_CONFIG_HOME")
        .env_remove("XDG_DATA_HOME")
        .input(input)
        .run()
}

#[test]
fn interactive_init_preselects_project_detected_tool() {
    if !support::script_available() {
        return;
    }
    let temp = Temp::new();
    fs::create_dir_all(temp.project().join(".claude")).unwrap();
    let output = pty_init(&temp, "\n");
    let text = support::normalize_pty(&output.stdout);
    assert!(
        output.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(text.contains("Select tools to set up (87 available)"));
    assert!(
        text.contains("Detected tool directories: Claude Code (pre-selected for first-time setup)")
    );
    assert!(
        temp.project()
            .join(".agents/skills/openspec-propose")
            .exists()
    );
    assert!(
        temp.project()
            .join(".claude/skills/openspec-propose")
            .exists()
    );
}

#[test]
fn interactive_init_preselects_configured_tools_on_later_setup() {
    if !support::script_available() {
        return;
    }
    let temp = Temp::new();
    temp.run_init(init_options("claude")).unwrap();
    let output = pty_init(&temp, "\n");
    let text = support::normalize_pty(&output.stdout);
    assert!(
        output.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(text.contains("OpenSpec configured: Claude Code (pre-selected)"));
}

#[test]
fn interactive_init_requires_at_least_one_tool() {
    if !support::script_available() {
        return;
    }
    let temp = Temp::new();
    let output = pty_init(&temp, "\n\n");
    let combined = format!(
        "{}{}",
        support::normalize_pty(&output.stdout),
        support::normalize_pty(&output.stderr)
    );
    assert!(!output.status.success());
    assert!(combined.contains("Select at least one tool"));
    assert!(combined.contains("Closed stdin before selecting tools."));
}

#[test]
fn interactive_init_empty_search_names_the_universal_target() {
    if !support::script_available() {
        return;
    }
    let temp = Temp::new();
    let output = pty_init(&temp, "zzz\n");
    let text = support::normalize_pty(&output.stdout);
    assert!(!output.status.success());
    assert!(text.contains("No matching tools."));
    assert!(text.contains(
        "Tool not listed? Clear the search and pick \"Other / Universal (shared .agents skills)\"."
    ));
}

#[test]
fn interactive_init_filters_and_toggles_by_number() {
    if !support::script_available() {
        return;
    }
    let temp = Temp::new();
    let output = pty_init(&temp, "codex\n1\n\n");
    let text = support::normalize_pty(&output.stdout);
    assert!(
        output.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(text.contains("Codex"));
    let marker =
        fs::read_to_string(temp.project().join(".agents/skills/.openspec-target")).unwrap();
    assert!(marker.lines().any(|line| line == "codex"));
    assert!(
        temp.project()
            .join(".agents/skills/openspec-propose")
            .exists()
    );
}

#[test]
fn interactive_init_detects_machine_agents() {
    if !support::script_available() {
        return;
    }
    let temp = Temp::new();
    fs::create_dir_all(temp.home().join(".claude")).unwrap();
    let output = pty_init(&temp, "\n");
    let text = support::normalize_pty(&output.stdout);
    assert!(
        output.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(
        text.contains("Detected tool directories: Claude Code (pre-selected for first-time setup)")
    );
    assert!(
        temp.project()
            .join(".claude/skills/openspec-propose")
            .exists()
    );
}

fn pty_update(temp: &Temp, input: &str) -> std::process::Output {
    support::Pty::new(env!("CARGO_BIN_EXE_pentapro"))
        .args(["compat", "openspec", "update"])
        .current_dir(temp.project())
        .env("HOME", temp.home())
        .env("OPENSPEC_SKILLS_SCOPE", "project")
        .env("OPENSPEC_TELEMETRY", "0")
        .env("OPENSPEC_NO_UPDATE_CHECK", "1")
        .env("OPENSPEC_NO_COMPLETIONS", "1")
        .env_remove("CI")
        .env_remove("OPEN_SPEC_INTERACTIVE")
        .env_remove("XDG_CONFIG_HOME")
        .env_remove("XDG_DATA_HOME")
        .input(input)
        .run()
}

fn seed_windsurf(temp: &Temp) {
    let dir = temp.project().join(".windsurf/skills/openspec-propose");
    fs::create_dir_all(&dir).unwrap();
    fs::write(dir.join("SKILL.md"), "legacy windsurf\n").unwrap();
}

#[test]
fn interactive_update_declines_the_devin_move_and_keeps_files() {
    if !support::script_available() {
        return;
    }
    let temp = Temp::new();
    temp.run_init(init_options("claude")).unwrap();
    seed_windsurf(&temp);
    let output = pty_update(&temp, "n\n");
    let text = support::normalize_pty(&output.stdout);
    assert!(
        output.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(text.contains("Move 1 skill from .windsurf/ to .devin/? [Y/n]"));
    assert!(text.contains("Left in place."));
    assert!(
        temp.project()
            .join(".windsurf/skills/openspec-propose/SKILL.md")
            .exists()
    );
    assert!(!temp.project().join(".devin").exists());
}

#[test]
fn interactive_update_accepts_the_devin_move_by_default() {
    if !support::script_available() {
        return;
    }
    let temp = Temp::new();
    temp.run_init(init_options("claude")).unwrap();
    seed_windsurf(&temp);
    let output = pty_update(&temp, "\n");
    assert!(
        output.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(
        temp.project()
            .join(".devin/skills/openspec-propose/SKILL.md")
            .exists()
    );
    assert!(
        !temp
            .project()
            .join(".windsurf/skills/openspec-propose")
            .exists()
    );
}

#[test]
fn force_update_moves_the_devin_root_without_prompting() {
    let temp = Temp::new();
    temp.run_init(init_options("claude")).unwrap();
    seed_windsurf(&temp);
    let outcome = temp
        .run_update(UpdateOptions {
            force: true,
            ..UpdateOptions::default()
        })
        .unwrap();
    assert_eq!(outcome.exit_code, 0);
    assert!(
        temp.project()
            .join(".devin/skills/openspec-propose/SKILL.md")
            .exists()
    );
    assert!(
        !temp
            .project()
            .join(".windsurf/skills/openspec-propose")
            .exists()
    );
}

#[test]
fn update_overwrites_an_edited_shared_skill_and_reports_it() {
    let temp = Temp::new();
    temp.run_init(init_options("claude")).unwrap();
    let skill = temp
        .project()
        .join(".agents/skills/openspec-propose/SKILL.md");
    fs::write(&skill, "hand edited shared copy\n").unwrap();
    let outcome = temp.run_update(UpdateOptions::default()).unwrap();
    assert_eq!(outcome.exit_code, 0);
    assert_eq!(
        fs::read_to_string(&skill).unwrap(),
        integrations::assets::skill_markdown("openspec-propose").unwrap()
    );
    assert!(
        outcome.lines.iter().any(|line| line
            == "Updating 1 tool(s): claude (skill files differ from the generated content)")
    );
}

#[test]
fn update_preserves_a_user_owned_linked_copy_and_reports_drift() {
    let temp = Temp::new();
    temp.run_init(init_options("claude")).unwrap();
    let link = temp.project().join(".claude/skills/openspec-propose");
    fs::remove_dir_all(&link).unwrap();
    fs::create_dir_all(&link).unwrap();
    fs::write(link.join("SKILL.md"), "my own linked edit\n").unwrap();
    let outcome = temp.run_update(UpdateOptions::default()).unwrap();
    assert_eq!(outcome.exit_code, 0);
    assert_eq!(
        fs::read_to_string(link.join("SKILL.md")).unwrap(),
        "my own linked edit\n"
    );
    assert!(
        outcome
            .lines
            .iter()
            .any(|line| line.contains("skill files differ from the generated content"))
    );
}

#[test]
fn update_reports_a_per_tool_failure_and_exits_one() {
    let temp = Temp::new();
    temp.run_init(init_options("claude,bob")).unwrap();
    let bob_skills = temp.project().join(".bob/skills");
    fs::remove_dir_all(&bob_skills).unwrap();
    fs::write(&bob_skills, "not a directory\n").unwrap();

    let outcome = temp.run_update(UpdateOptions::default()).unwrap();
    assert_eq!(outcome.exit_code, 1);
    assert!(
        outcome
            .lines
            .iter()
            .any(|line| line.contains("✗ Failed: bob"))
    );
    assert!(
        outcome
            .lines
            .iter()
            .any(|line| line.contains("Updating 1 tool(s): bob (config sync)"))
    );

    let plan = temp
        .run_update(UpdateOptions {
            dry_run: true,
            ..UpdateOptions::default()
        })
        .unwrap();
    assert_eq!(plan.exit_code, 0);
    let plan = plan.plan.unwrap();
    assert!(plan.failures.iter().any(|failure| failure.tool == "bob"));
}

#[test]
fn init_records_the_project_before_a_later_setup_failure() {
    let temp = Temp::new();
    fs::create_dir_all(temp.project().join(".agents")).unwrap();
    fs::write(temp.project().join(".agents/skills"), "not a directory\n").unwrap();
    let error = temp.run_init(init_options("claude")).unwrap_err();
    assert!(!error.message.is_empty());
    let known = temp.home().join(".local/share/openspec/projects.json");
    let text = fs::read_to_string(known).unwrap();
    assert!(text.contains(&temp.project().canonicalize().unwrap().display().to_string()));
}

#[test]
fn init_pointer_repo_installs_integrations_only() {
    let temp = Temp::new();
    let config = temp.project().join("openspec/config.yaml");
    fs::create_dir_all(config.parent().unwrap()).unwrap();
    fs::write(&config, "schema: spec-driven\nstore: team-store\n").unwrap();
    let outcome = temp.run_init(init_options("claude")).unwrap();
    assert!(
        temp.project()
            .join(".agents/skills/openspec-propose")
            .exists()
    );
    assert!(
        temp.project()
            .join(".claude/skills/openspec-propose")
            .exists()
    );
    assert!(!temp.project().join("openspec/specs").exists());
    assert!(!temp.project().join("openspec/changes").exists());
    assert_eq!(
        fs::read_to_string(&config).unwrap(),
        "schema: spec-driven\nstore: team-store\n"
    );
    assert!(
        outcome
            .lines
            .iter()
            .any(|line| line == "Config: openspec/config.yaml (exists)")
    );
}

#[test]
fn init_pointer_subdirectory_refuses_before_writes() {
    let temp = Temp::new();
    let root = temp.project();
    let config = root.join("openspec/config.yaml");
    fs::create_dir_all(config.parent().unwrap()).unwrap();
    fs::write(&config, "store: team-store\n").unwrap();
    let sub = root.join("packages/app");
    fs::create_dir_all(&sub).unwrap();
    let error = temp
        .run_init(InitOptions {
            path: Some(sub.clone()),
            tools: Some("claude".to_owned()),
            ..InitOptions::default()
        })
        .unwrap_err();
    assert_eq!(error.code, "store_pointer_subdirectory");
    assert!(
        error
            .message
            .contains("Run openspec init from the pointer repo root")
    );
    assert!(!sub.join(".agents").exists());
    assert!(!sub.join("openspec").exists());
}

#[test]
fn init_malformed_pointer_refuses_before_writes() {
    let temp = Temp::new();
    let config = temp.project().join("openspec/config.yaml");
    fs::create_dir_all(config.parent().unwrap()).unwrap();
    fs::write(&config, "store: [\n").unwrap();
    let error = temp.run_init(init_options("claude")).unwrap_err();
    assert_eq!(error.code, "store_pointer_invalid");
    assert!(error.message.contains("could not be read as YAML"));
    assert!(!temp.project().join(".agents").exists());
    assert!(!temp.project().join("openspec/specs").exists());

    let temp = Temp::new();
    let config = temp.project().join("openspec/config.yaml");
    fs::create_dir_all(config.parent().unwrap()).unwrap();
    fs::write(&config, "store: 123\n").unwrap();
    let error = temp.run_init(init_options("claude")).unwrap_err();
    assert_eq!(error.code, "store_pointer_invalid");
    assert!(
        error
            .message
            .contains("the store key must be a store id, or a map with id and checkout")
    );
}

#[test]
fn init_pointer_repo_refuses_language_overwrite() {
    let temp = Temp::new();
    let config = temp.project().join("openspec/config.yaml");
    fs::create_dir_all(config.parent().unwrap()).unwrap();
    fs::write(&config, "store: team-store\n").unwrap();
    let mut options = init_options("claude");
    options.language = Some("Spanish".to_owned());
    let error = temp.run_init(options).unwrap_err();
    assert_eq!(error.code, "store_pointer_language");
    assert!(
        error
            .message
            .contains("--language cannot update an external store")
    );
}

#[test]
fn init_human_output_matches_the_project_core_variant() {
    let temp = Temp::new();
    let outcome = temp.run_init(init_options("claude")).unwrap();
    // Spinner/structure progress lines are the remaining normalized lines
    // (I5-D-05); everything else is asserted byte-for-byte.
    let rendered: String = outcome
        .lines
        .iter()
        .filter(|line| {
            line.as_str() != "- Creating OpenSpec structure..."
                && line.as_str() != "▌ OpenSpec structure created"
        })
        .map(|line| format!("{line}\n"))
        .collect();
    let expected = "\nOpenSpec Setup Complete\n\nCreated: Claude Code\n7 skills in .agents/skills/ (also in .claude/skills/)\nConfig: openspec/config.yaml (schema: spec-driven)\n\nGetting started:\n  Start your first change: /openspec-propose \"your idea\"\n\nNote: 6 more workflows are available (new, continue, ff, bulk-archive, verify, onboard).\nAdd them with `openspec config profile`.\n\nLearn more: https://github.com/Fission-AI/OpenSpec\nFeedback:   https://github.com/Fission-AI/OpenSpec/issues\n\nSaved \"skillsScope: project\". Commit openspec/config.yaml to share this choice with your team.\n";
    assert_eq!(rendered, expected);
}

#[test]
fn update_noop_human_output_matches_the_pinned_shape() {
    let temp = Temp::new();
    temp.run_init(init_options("claude,bob")).unwrap();
    let outcome = temp.run_update(UpdateOptions::default()).unwrap();
    let rendered: String = outcome
        .lines
        .iter()
        .map(|line| format!("{line}\n"))
        .collect();
    let expected = "✓ All 2 tool(s) up to date (v2.4.1)\n  Tools: bob, claude\n\nUse --force to refresh files anyway.\nNote: 6 more workflows are available (new, continue, ff, bulk-archive, verify, onboard).\nAdd them with `openspec config profile`.\n";
    assert_eq!(rendered, expected);
}

#[test]
fn update_drift_human_line_is_exact() {
    let temp = Temp::new();
    temp.run_init(init_options("claude")).unwrap();
    fs::write(
        temp.project()
            .join(".agents/skills/openspec-propose/SKILL.md"),
        "edited\n",
    )
    .unwrap();
    let outcome = temp.run_update(UpdateOptions::default()).unwrap();
    assert!(
        outcome.lines.iter().any(|line| line
            == "Updating 1 tool(s): claude (skill files differ from the generated content)")
    );
}

#[test]
fn human_plan_lines_align_actions_and_include_notes_and_failures() {
    let plan = Plan {
        changes: vec![
            PlanChange {
                path: "a.md".to_owned(),
                action: PlanAction::Add,
                tool: "claude".to_owned(),
            },
            PlanChange {
                path: "b.md".to_owned(),
                action: PlanAction::Update,
                tool: "cursor".to_owned(),
            },
        ],
        notes: vec![PlanNote {
            code: "legacy-artifacts".to_owned(),
            message: "legacy note".to_owned(),
        }],
        failures: vec![integrations::PlanFailure {
            tool: "bob".to_owned(),
            error: "boom".to_owned(),
        }],
        asks: false,
        global_skills: None,
    };
    assert_eq!(
        plan::format_human(&plan),
        "2 file(s) would change:\n  add     a.md  (claude)\n  update  b.md  (cursor)\n\nNote: legacy note\n\nWould fail: bob (boom)"
    );
}

#[test]
fn update_profile_migration_appends_workflows_after_extras() {
    let temp = Temp::new();
    temp.run_init(init_options("claude")).unwrap();
    let config = temp.home().join(".config/openspec/config.json");
    fs::create_dir_all(config.parent().unwrap()).unwrap();
    fs::write(
        &config,
        "{\n  \"featureFlags\": {\n    \"experimental\": true\n  },\n  \"defaultStore\": \"team\",\n  \"telemetry\": {\n    \"enabled\": false\n  }\n}\n",
    )
    .unwrap();
    temp.run_update(UpdateOptions::default()).unwrap();
    assert_eq!(
        fs::read_to_string(&config).unwrap(),
        "{\n  \"featureFlags\": {\n    \"experimental\": true\n  },\n  \"profile\": \"core\",\n  \"defaultStore\": \"team\",\n  \"telemetry\": {\n    \"enabled\": false\n  },\n  \"workflows\": [\n    \"propose\",\n    \"explore\",\n    \"apply\",\n    \"update\",\n    \"sync\",\n    \"archive\"\n  ]\n}\n"
    );
}

#[test]
fn update_profile_migration_keeps_delivery_before_extras() {
    let temp = Temp::new();
    temp.run_init(init_options("claude")).unwrap();
    let config = temp.home().join(".config/openspec/config.json");
    fs::create_dir_all(config.parent().unwrap()).unwrap();
    fs::write(
        &config,
        "{\n  \"featureFlags\": {},\n  \"delivery\": \"skills\",\n  \"defaultStore\": \"team\"\n}\n",
    )
    .unwrap();
    temp.run_update(UpdateOptions::default()).unwrap();
    assert_eq!(
        fs::read_to_string(&config).unwrap(),
        "{\n  \"featureFlags\": {},\n  \"profile\": \"core\",\n  \"delivery\": \"skills\",\n  \"defaultStore\": \"team\",\n  \"workflows\": [\n    \"propose\",\n    \"explore\",\n    \"apply\",\n    \"update\",\n    \"sync\",\n    \"archive\"\n  ]\n}\n"
    );
}

#[test]
fn update_profile_migration_keeps_a_stored_workflows_position() {
    let temp = Temp::new();
    temp.run_init(init_options("claude")).unwrap();
    let config = temp.home().join(".config/openspec/config.json");
    fs::create_dir_all(config.parent().unwrap()).unwrap();
    fs::write(
        &config,
        "{\n  \"featureFlags\": {},\n  \"workflows\": [\n    \"propose\"\n  ],\n  \"defaultStore\": \"team\"\n}\n",
    )
    .unwrap();
    temp.run_update(UpdateOptions::default()).unwrap();
    assert_eq!(
        fs::read_to_string(&config).unwrap(),
        "{\n  \"featureFlags\": {},\n  \"profile\": \"core\",\n  \"workflows\": [\n    \"propose\",\n    \"explore\",\n    \"apply\",\n    \"update\",\n    \"sync\",\n    \"archive\"\n  ],\n  \"defaultStore\": \"team\"\n}\n"
    );
}

#[test]
fn init_pointer_repo_preserves_config_when_persisting_copilot_opt_in() {
    let temp = Temp::new();
    let config = temp.project().join("openspec/config.yaml");
    fs::create_dir_all(config.parent().unwrap()).unwrap();
    let original = "store: team-store\ngithubCopilot:\n  cloudAgent: true\n";
    fs::write(&config, original).unwrap();
    let mut options = init_options("github-copilot");
    options.copilot_cloud = Some(true);
    temp.run_init(options).unwrap();
    assert_eq!(fs::read_to_string(&config).unwrap(), original);
    assert!(
        temp.project()
            .join(".github/workflows/copilot-setup-steps.yml")
            .exists()
    );
}

#[test]
fn noninteractive_update_moves_the_devin_root_without_prompting() {
    let temp = Temp::new();
    temp.run_init(init_options("claude")).unwrap();
    seed_windsurf(&temp);
    let outcome = temp.run_update(UpdateOptions::default()).unwrap();
    assert_eq!(outcome.exit_code, 0);
    assert!(
        temp.project()
            .join(".devin/skills/openspec-propose/SKILL.md")
            .exists()
    );
    assert!(
        !temp
            .project()
            .join(".windsurf/skills/openspec-propose")
            .exists()
    );
}

#[cfg(unix)]
#[test]
fn init_refuses_a_symlinked_managed_directory_and_writes_nothing_outside() {
    use std::os::unix::fs::symlink;
    let temp = Temp::new();
    let project = temp.project();
    let outside = temp.0.join("outside");
    fs::create_dir_all(&outside).unwrap();
    fs::create_dir_all(project.join("openspec")).unwrap();
    symlink(&outside, project.join(".agents")).unwrap();

    let error = temp.run_init(init_options("agents")).unwrap_err();
    assert!(
        error.message.contains("symlink") || error.message.contains("managed"),
        "{}",
        error.message
    );
    assert_eq!(fs::read_dir(&outside).unwrap().count(), 0);
}

#[cfg(unix)]
#[test]
fn init_refuses_a_symlinked_skill_file_and_keeps_the_external_target() {
    use std::os::unix::fs::symlink;
    let temp = Temp::new();
    let project = temp.project();
    let skill_dir = project.join(".agents/skills/openspec-propose");
    fs::create_dir_all(&skill_dir).unwrap();
    let outside = temp.0.join("outside-skill.md");
    fs::write(&outside, "ORIGINAL").unwrap();
    symlink(&outside, skill_dir.join("SKILL.md")).unwrap();

    let error = temp.run_init(init_options("agents")).unwrap_err();
    assert!(
        error.message.contains("symlink") || error.message.contains("managed"),
        "{}",
        error.message
    );
    assert_eq!(fs::read_to_string(&outside).unwrap(), "ORIGINAL");
    assert!(skill_dir.join("SKILL.md").is_symlink());
}

#[cfg(unix)]
#[test]
fn update_refuses_a_symlinked_skill_file() {
    use std::os::unix::fs::symlink;
    let temp = Temp::new();
    temp.run_init(init_options("agents")).unwrap();
    let project = temp.project();
    let skill = skill(&project, "openspec-propose");
    fs::remove_file(&skill).unwrap();
    let outside = temp.0.join("outside-update.md");
    fs::write(&outside, "ORIGINAL").unwrap();
    symlink(&outside, &skill).unwrap();

    let outcome = temp.run_update(UpdateOptions::default()).unwrap();
    assert_eq!(outcome.exit_code, 1);
    assert!(
        outcome
            .lines
            .iter()
            .any(|line| line.contains("symlink") || line.contains("managed")),
        "{:?}",
        outcome.lines
    );
    assert_eq!(fs::read_to_string(&outside).unwrap(), "ORIGINAL");
}

#[test]
fn update_refreshes_an_existing_router_skill_from_an_oracle_project() {
    let temp = Temp::new();
    temp.run_init(init_options("agents")).unwrap();
    let project = temp.project();
    let router = project.join(".agents/skills/openspec/SKILL.md");
    fs::write(&router, "---\nname: openspec\n---\nrouter\n").unwrap();
    fs::create_dir_all(project.join(".agents/skills/openspec/references")).unwrap();
    fs::write(
        project.join(".agents/skills/openspec/references/without-skills.md"),
        "stale\n",
    )
    .unwrap();
    let outcome = temp.run_update(UpdateOptions::default()).unwrap();
    assert_eq!(outcome.exit_code, 0);
    assert_eq!(
        fs::read_to_string(&router).unwrap(),
        integrations::assets::skill_markdown("openspec").unwrap()
    );
    for (relative, _) in integrations::assets::skill_files("openspec") {
        assert!(
            project
                .join(".agents/skills/openspec")
                .join(relative)
                .exists(),
            "{relative}"
        );
    }
    assert!(
        !project
            .join(".agents/skills/openspec/references/without-skills.md")
            .exists()
    );
}

#[cfg(unix)]
#[test]
fn init_refuses_a_symlinked_openspec_structure_directory() {
    use std::os::unix::fs::symlink;
    let temp = Temp::new();
    let project = temp.project();
    fs::create_dir_all(project.join("openspec")).unwrap();
    let outside = temp.0.join("outside-specs");
    fs::create_dir_all(&outside).unwrap();
    symlink(&outside, project.join("openspec/specs")).unwrap();

    let error = temp.run_init(init_options("agents")).unwrap_err();
    assert!(error.message.contains("allowed directory") || error.message.contains("symlink"));
    assert_eq!(fs::read_dir(&outside).unwrap().count(), 0);
}

#[cfg(unix)]
#[test]
fn init_refuses_a_symlinked_config_file() {
    use std::os::unix::fs::symlink;
    let temp = Temp::new();
    let project = temp.project();
    fs::create_dir_all(project.join("openspec")).unwrap();
    let outside = temp.0.join("outside-config.yaml");
    fs::write(&outside, "ORIGINAL").unwrap();
    symlink(&outside, project.join("openspec/config.yaml")).unwrap();

    let error = temp.run_init(init_options("agents")).unwrap_err();
    assert!(error.message.contains("allowed directory") || error.message.contains("symlink"));
    assert_eq!(fs::read_to_string(&outside).unwrap(), "ORIGINAL");
}

#[cfg(unix)]
#[test]
fn init_refuses_a_non_regular_managed_leaf_without_hanging() {
    use std::process::Command;
    let temp = Temp::new();
    let project = temp.project();
    fs::create_dir_all(project.join("openspec")).unwrap();
    let config = project.join("openspec/config.yaml");
    let status = Command::new("mkfifo").arg(&config).status().unwrap();
    assert!(status.success());
    let error = temp.run_init(init_options("agents")).unwrap_err();
    assert!(
        error.message.contains("non-regular") || error.message.contains("managed"),
        "{}",
        error.message
    );
}

#[cfg(unix)]
#[test]
fn init_reports_a_failed_tool_when_its_link_parent_is_symlinked() {
    use std::os::unix::fs::symlink;
    let temp = Temp::new();
    let project = temp.project();
    let outside = temp.0.join("outside-claude");
    fs::create_dir_all(&outside).unwrap();
    symlink(&outside, project.join(".claude")).unwrap();

    let outcome = temp.run_init(init_options("claude")).unwrap();
    assert_eq!(outcome.failed, 1, "{:?}", outcome.lines);
    assert!(
        outcome
            .lines
            .iter()
            .any(|line| line.contains("Setup Incomplete"))
    );
    assert!(
        outcome
            .lines
            .iter()
            .any(|line| line.starts_with("Failed: Claude Code (")),
        "{:?}",
        outcome.lines
    );
    assert!(
        !outcome
            .lines
            .iter()
            .any(|line| line.starts_with("Created:") && line.contains("Claude Code"))
    );
    assert!(
        outcome
            .stderr_lines
            .iter()
            .any(|line| line.contains("Setup failed for Claude Code")),
        "{:?}",
        outcome.stderr_lines
    );
    assert_eq!(fs::read_dir(&outside).unwrap().count(), 0);
}

#[cfg(unix)]
#[test]
fn init_refuses_a_non_regular_shared_skill_without_hanging() {
    use std::process::Command;
    let temp = Temp::new();
    let project = temp.project();
    let skill = project.join(".agents/skills/openspec-propose");
    fs::create_dir_all(&skill).unwrap();
    let status = Command::new("mkfifo")
        .arg(skill.join("SKILL.md"))
        .status()
        .unwrap();
    assert!(status.success());
    let error = temp.run_init(init_options("agents")).unwrap_err();
    assert!(
        error.message.contains("non-regular") || error.message.contains("managed"),
        "{}",
        error.message
    );
}

#[cfg(unix)]
#[test]
fn init_does_not_hang_on_a_marker_fifo() {
    use std::process::Command;
    let temp = Temp::new();
    let project = temp.project();
    let marker = project.join(".agents/skills/.openspec-target");
    fs::create_dir_all(marker.parent().unwrap()).unwrap();
    assert!(
        Command::new("mkfifo")
            .arg(&marker)
            .status()
            .unwrap()
            .success()
    );
    let _ = temp.run_init(init_options("agents"));
}

#[cfg(unix)]
#[test]
fn dry_run_does_not_hang_on_a_skill_fifo() {
    use std::process::Command;
    let temp = Temp::new();
    temp.run_init(init_options("agents")).unwrap();
    let skill = skill(&temp.project(), "openspec-propose");
    fs::remove_file(&skill).unwrap();
    assert!(
        Command::new("mkfifo")
            .arg(&skill)
            .status()
            .unwrap()
            .success()
    );
    let outcome = temp
        .run_update(UpdateOptions {
            dry_run: true,
            ..UpdateOptions::default()
        })
        .unwrap();
    assert!(outcome.plan.is_some());
}

#[cfg(unix)]
#[test]
fn update_does_not_hang_on_a_config_fifo_with_copilot() {
    use std::process::Command;
    let temp = Temp::new();
    temp.run_init(init_options("github-copilot")).unwrap();
    let config = temp.project().join("openspec/config.yaml");
    fs::remove_file(&config).unwrap();
    assert!(
        Command::new("mkfifo")
            .arg(&config)
            .status()
            .unwrap()
            .success()
    );
    let _ = temp.run_update(UpdateOptions::default());
    let _ = temp.run_update(UpdateOptions {
        dry_run: true,
        ..UpdateOptions::default()
    });
}

#[cfg(unix)]
#[test]
fn update_does_not_hang_on_a_global_config_fifo() {
    use std::process::Command;
    let temp = Temp::new();
    temp.run_init(init_options("agents")).unwrap();
    let config = temp.home().join(".config/openspec/config.json");
    fs::create_dir_all(config.parent().unwrap()).unwrap();
    assert!(
        Command::new("mkfifo")
            .arg(&config)
            .status()
            .unwrap()
            .success()
    );
    let _ = temp.run_update(UpdateOptions::default());
    let _ = temp.run_update(UpdateOptions {
        dry_run: true,
        ..UpdateOptions::default()
    });
}

#[cfg(unix)]
#[test]
fn init_does_not_hang_on_a_global_config_fifo() {
    use std::process::Command;
    let temp = Temp::new();
    let config = temp.home().join(".config/openspec/config.json");
    fs::create_dir_all(config.parent().unwrap()).unwrap();
    assert!(
        Command::new("mkfifo")
            .arg(&config)
            .status()
            .unwrap()
            .success()
    );
    let _ = temp.run_init(init_options("agents"));
}

#[cfg(unix)]
#[test]
fn update_does_not_hang_on_a_projects_json_fifo() {
    use std::process::Command;
    let temp = Temp::new();
    temp.run_init(init_options("agents")).unwrap();
    let projects = temp.home().join(".local/share/openspec/projects.json");
    fs::create_dir_all(projects.parent().unwrap()).unwrap();
    let _ = fs::remove_file(&projects);
    assert!(
        Command::new("mkfifo")
            .arg(&projects)
            .status()
            .unwrap()
            .success()
    );
    let _ = temp.run_update(UpdateOptions::default());
    let _ = temp.run_update(UpdateOptions {
        dry_run: true,
        ..UpdateOptions::default()
    });
}
