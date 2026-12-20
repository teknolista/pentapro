//! I17 OpenSpec 2.4.1 global skill scope integration and unit tests.
#![cfg(not(windows))]
#![allow(clippy::too_many_arguments)]

#[path = "../src/compat/integrations/mod.rs"]
mod integrations;
#[path = "support/mod.rs"]
mod support;

use integrations::{HostEnv, Platform, global_skills, init, scope_config};
use std::{
    fs,
    os::unix::fs::{MetadataExt, PermissionsExt, symlink},
    path::{Path, PathBuf},
    process::{Command, Output, Stdio},
    sync::atomic::{AtomicUsize, Ordering},
    time::{Duration, SystemTime},
};

static NEXT: AtomicUsize = AtomicUsize::new(0);

fn fixture(relative: &str) -> String {
    fs::read_to_string(
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("test/fixtures")
            .join(relative),
    )
    .unwrap_or_else(|error| panic!("fixture {relative}: {error}"))
}

fn released_prompt(name: &str) -> String {
    fixture(&format!("i17/codex-prompts/{name}"))
}

struct Temp {
    root: PathBuf,
    home: PathBuf,
    project: PathBuf,
}

impl Temp {
    fn new() -> Self {
        let root = std::env::temp_dir().join(format!(
            "pentapro-i17-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(root.join("home")).unwrap();
        fs::create_dir_all(root.join("project")).unwrap();
        let root = fs::canonicalize(&root).unwrap();
        let home = root.join("home");
        let project = root.join("project");
        Self {
            root,
            home,
            project,
        }
    }

    fn home(&self) -> &Path {
        &self.home
    }
    fn project(&self) -> &Path {
        &self.project
    }
    fn config_home(&self) -> PathBuf {
        self.home.join("config")
    }
    fn config_path(&self) -> PathBuf {
        self.config_home().join("openspec/config.json")
    }
    fn global_config(&self, body: &str) {
        let path = self.config_path();
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, body).unwrap();
    }
    fn lock_path(&self) -> PathBuf {
        self.home.join("state/skills/.skill-lock.json")
    }
    fn canonical(&self) -> PathBuf {
        self.home.join(".agents/skills")
    }
    fn canonical_skill(&self, name: &str) -> PathBuf {
        self.canonical().join(name).join("SKILL.md")
    }

    fn project_dir(&self, name: &str) -> PathBuf {
        let dir = self.root.join(name);
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn base_env(&self, interactive: bool) -> Vec<(String, String)> {
        let mut env = vec![
            ("HOME".to_owned(), self.home.to_string_lossy().into_owned()),
            (
                "USERPROFILE".to_owned(),
                self.home.to_string_lossy().into_owned(),
            ),
            (
                "XDG_CONFIG_HOME".to_owned(),
                self.config_home().to_string_lossy().into_owned(),
            ),
            (
                "XDG_DATA_HOME".to_owned(),
                self.home.join("data").to_string_lossy().into_owned(),
            ),
            (
                "XDG_CACHE_HOME".to_owned(),
                self.home.join("cache").to_string_lossy().into_owned(),
            ),
            (
                "XDG_STATE_HOME".to_owned(),
                self.home.join("state").to_string_lossy().into_owned(),
            ),
            (
                "CODEX_HOME".to_owned(),
                self.home.join(".codex").to_string_lossy().into_owned(),
            ),
            (
                "CLAUDE_CONFIG_DIR".to_owned(),
                self.home.join(".claude").to_string_lossy().into_owned(),
            ),
            (
                "AUTOHAND_HOME".to_owned(),
                self.home.join(".autohand").to_string_lossy().into_owned(),
            ),
            (
                "GROK_HOME".to_owned(),
                self.home.join(".grok").to_string_lossy().into_owned(),
            ),
            (
                "HERMES_HOME".to_owned(),
                self.home.join(".hermes").to_string_lossy().into_owned(),
            ),
            (
                "VIBE_HOME".to_owned(),
                self.home.join(".vibe").to_string_lossy().into_owned(),
            ),
            (
                "REASONIX_HOME".to_owned(),
                self.home.join(".reasonix").to_string_lossy().into_owned(),
            ),
            (
                "APPDATA".to_owned(),
                self.home
                    .join("AppData/Roaming")
                    .to_string_lossy()
                    .into_owned(),
            ),
            (
                "LOCALAPPDATA".to_owned(),
                self.home
                    .join("AppData/Local")
                    .to_string_lossy()
                    .into_owned(),
            ),
            ("NO_COLOR".to_owned(), "1".to_owned()),
            ("TERM".to_owned(), "dumb".to_owned()),
            ("OPENSPEC_TELEMETRY".to_owned(), "0".to_owned()),
            ("OPENSPEC_NO_UPDATE_CHECK".to_owned(), "1".to_owned()),
            ("OPENSPEC_NO_COMPLETIONS".to_owned(), "1".to_owned()),
        ];
        if !interactive {
            env.push(("CI".to_owned(), "1".to_owned()));
        }
        env
    }

    fn run_env(
        &self,
        cwd: &Path,
        args: &[&str],
        extra: &[(&str, &str)],
        remove: &[&str],
    ) -> Output {
        let mut command = Command::new(env!("CARGO_BIN_EXE_pro5"));
        command
            .current_dir(cwd)
            .stdin(Stdio::null())
            .args(args)
            .env_remove("OPENSPEC_SKILLS_SCOPE")
            .env_remove("OPEN_SPEC_INTERACTIVE")
            .env_remove("SARVAM_HOME")
            .env_remove("FLATPAK_XDG_CONFIG_HOME");
        for (key, value) in self.base_env(false) {
            command.env(key, value);
        }
        for key in remove {
            command.env_remove(key);
        }
        for (key, value) in extra {
            command.env(key, value);
        }
        command.output().unwrap()
    }

    fn run(&self, args: &[&str]) -> Output {
        self.run_env(&self.project, args, &[], &[])
    }

    fn run_in(&self, cwd: &Path, args: &[&str]) -> Output {
        self.run_env(cwd, args, &[], &[])
    }

    fn pty_builder(&self, cwd: &Path, args: &[&str]) -> support::Pty {
        let mut builder = support::Pty::new(env!("CARGO_BIN_EXE_pro5"))
            .args(args)
            .current_dir(cwd)
            .env_remove("CI")
            .env_remove("OPEN_SPEC_INTERACTIVE")
            .env_remove("OPENSPEC_SKILLS_SCOPE")
            .env_remove("SARVAM_HOME")
            .env_remove("FLATPAK_XDG_CONFIG_HOME");
        for (key, value) in self.base_env(true) {
            builder = builder.env(key, value);
        }
        builder
    }

    fn pty(&self, cwd: &Path, args: &[&str], input: &str) -> Output {
        self.pty_builder(cwd, args).input(input).run()
    }

    fn init_project(&self, dir: &Path, args: &[&str]) -> Output {
        let mut all = vec!["compat", "openspec", "init"];
        if !args.contains(&"--scope") {
            all.extend_from_slice(&["--scope", "project"]);
        }
        all.extend_from_slice(args);
        self.run_env(dir, &all, &[("OPENSPEC_SKILLS_SCOPE", "project")], &[])
    }
}

impl Drop for Temp {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.root);
    }
}

fn text(out: &Output) -> String {
    String::from_utf8_lossy(&out.stdout).into_owned()
}

fn stderr(out: &Output) -> String {
    String::from_utf8_lossy(&out.stderr).into_owned()
}

fn json(out: &Output) -> serde_json::Value {
    serde_json::from_slice(&out.stdout).unwrap_or_else(|error| {
        panic!(
            "invalid JSON ({error}); stdout={:?} stderr={:?}",
            text(out),
            stderr(out)
        )
    })
}

fn combined_pty(out: &Output) -> String {
    format!(
        "{}{}",
        support::normalize_pty(&out.stdout),
        support::normalize_pty(&out.stderr)
    )
}

fn file_snapshot(root: &Path) -> Vec<(String, Vec<u8>)> {
    fn walk(base: &Path, current: &Path, out: &mut Vec<(String, Vec<u8>)>) {
        let Ok(entries) = fs::read_dir(current) else {
            return;
        };
        let mut paths: Vec<_> = entries.flatten().collect();
        paths.sort_by_key(|entry| entry.file_name());
        for entry in paths {
            let path = entry.path();
            let relative = path
                .strip_prefix(base)
                .unwrap()
                .to_string_lossy()
                .replace('\\', "/");
            let Ok(meta) = fs::symlink_metadata(&path) else {
                continue;
            };
            if meta.file_type().is_symlink() {
                out.push((
                    relative,
                    format!("link:{}", fs::read_link(&path).unwrap().display()).into_bytes(),
                ));
            } else if meta.is_dir() {
                out.push((format!("{relative}/"), Vec::new()));
                walk(base, &path, out);
            } else {
                out.push((relative, fs::read(&path).unwrap()));
            }
        }
    }
    let mut out = Vec::new();
    walk(root, root, &mut out);
    out
}

#[test]
fn agent_table_dirs_env_support_and_scan_are_pinned() {
    assert_eq!(global_skills::installer_agents().len(), 79);
    assert_eq!(global_skills::installer_agents()[0].id, "aider-desk");
    assert_eq!(global_skills::installer_agents()[78].id, "universal");
    assert!(!global_skills::supports_global_skills("eve"));
    assert!(!global_skills::supports_global_skills("promptscript"));
    assert!(global_skills::supports_global_skills("windsurf"));
    assert_eq!(
        global_skills::installer_agent_id_for_public("windsurf"),
        "devin"
    );
    assert_eq!(
        global_skills::installer_agent_id_for_public("agents"),
        "universal"
    );
    assert_eq!(
        global_skills::installer_agent_id_for_public("unknown-tool"),
        "universal"
    );

    let temp = Temp::new();
    let env = HostEnv {
        home: Some(temp.home().to_path_buf()),
        userprofile: None,
        xdg_config_home: Some(temp.root.join("custom-config")),
        xdg_data_home: None,
        xdg_state_home: Some(temp.root.join("custom-state")),
        app_data: Some(temp.root.join("AppData/Roaming")),
        local_app_data: None,
        codex_home: Some(PathBuf::from("  relative-codex  ")),
        claude_config_dir: Some(PathBuf::from(format!(
            "  {}/claude-custom  ",
            temp.root.display()
        ))),
        autohand_home: None,
        grok_home: None,
        hermes_home: None,
        vibe_home: None,
        reasonix_home: None,
        platform: Platform::Linux,
        ci: true,
        interactive: None,
        skills_scope: None,
    };
    let agent = |id: &str| global_skills::installer_agent(id).unwrap();
    assert_eq!(
        global_skills::raw_global_skills_dir(&env, agent("amp")).unwrap(),
        temp.root.join("custom-config/agents/skills")
    );
    assert_eq!(
        global_skills::raw_global_skills_dir(&env, agent("replit")).unwrap(),
        temp.root.join("custom-config/agents/skills")
    );
    assert_eq!(
        global_skills::raw_global_skills_dir(&env, agent("opencode")).unwrap(),
        temp.root.join("custom-config/opencode/skills")
    );
    assert_eq!(
        global_skills::raw_global_skills_dir(&env, agent("devin")).unwrap(),
        temp.root.join("custom-config/devin/skills")
    );
    assert_eq!(
        global_skills::raw_global_skills_dir(&env, agent("goose")).unwrap(),
        temp.root.join("custom-config/goose/skills")
    );
    // crush/kimchi ignore XDG_CONFIG_HOME.
    assert_eq!(
        global_skills::raw_global_skills_dir(&env, agent("crush")).unwrap(),
        temp.home().join(".config/crush/skills")
    );
    assert_eq!(
        global_skills::raw_global_skills_dir(&env, agent("kimchi")).unwrap(),
        temp.home().join(".config/kimchi/harness/skills")
    );
    assert_eq!(
        global_skills::raw_global_skills_dir(&env, agent("antigravity")).unwrap(),
        temp.home().join(".gemini/config/skills")
    );
    assert_eq!(
        global_skills::raw_global_skills_dir(&env, agent("windsurf")).unwrap(),
        temp.home().join(".codeium/windsurf/skills")
    );
    assert_eq!(
        global_skills::raw_global_skills_dir(&env, agent("claude-code")).unwrap(),
        temp.root.join("claude-custom/skills")
    );
    assert_eq!(
        global_skills::raw_global_skills_dir(&env, agent("autohand-code")).unwrap(),
        temp.home().join(".autohand/skills")
    );
    assert_eq!(
        global_skills::raw_global_skills_dir(&env, agent("grok")).unwrap(),
        temp.home().join(".grok/skills")
    );
    assert_eq!(
        global_skills::raw_global_skills_dir(&env, agent("hermes-agent")).unwrap(),
        temp.home().join(".hermes/skills")
    );
    assert_eq!(
        global_skills::raw_global_skills_dir(&env, agent("mistral-vibe")).unwrap(),
        temp.home().join(".vibe/skills")
    );
    assert_eq!(
        global_skills::raw_global_skills_dir(&env, agent("reasonix")).unwrap(),
        temp.home().join(".reasonix/skills")
    );
    assert_eq!(
        global_skills::raw_global_skills_dir(&env, agent("universal")).unwrap(),
        temp.root.join("custom-config/agents/skills")
    );
    // openclaw first-existing order.
    fs::create_dir_all(temp.home().join(".moltbot")).unwrap();
    fs::create_dir_all(temp.home().join(".clawdbot")).unwrap();
    assert_eq!(
        global_skills::raw_global_skills_dir(&env, agent("openclaw")).unwrap(),
        temp.home().join(".clawdbot/skills")
    );
    // Windows reasonix rule uses APPDATA trimmed.
    let windows_env = HostEnv {
        platform: Platform::Windows,
        reasonix_home: None,
        app_data: Some(PathBuf::from("  ")),
        ..env.clone()
    };
    assert_eq!(
        global_skills::raw_global_skills_dir(&windows_env, agent("reasonix")).unwrap(),
        temp.home().join("AppData/Roaming/reasonix/skills")
    );

    // globalDirectories ordering: universal shared first, then table order.
    let dirs = global_skills::global_directories(&env);
    assert_eq!(
        dirs[0],
        ("universal".to_owned(), temp.home().join(".agents/skills"))
    );
    let ids: Vec<&str> = dirs.iter().map(|(id, _)| id.as_str()).collect();
    let antigravity = ids.iter().position(|id| *id == "antigravity").unwrap();
    let antigravity_cli = ids.iter().position(|id| *id == "antigravity-cli").unwrap();
    let claude = ids.iter().position(|id| *id == "claude-code").unwrap();
    assert!(antigravity < antigravity_cli && antigravity_cli < claude);
    let mut unique_ids = std::collections::BTreeSet::new();
    for id in &ids {
        assert!(
            unique_ids.insert(*id),
            "duplicate globalDirectories id {id}: {ids:?}"
        );
    }
    assert_eq!(ids.iter().filter(|id| **id == "universal").count(), 1);
    assert!(ids.contains(&"windsurf"));
    assert!(
        !ids.contains(&"cursor"),
        "universal agents other than the shared entry stay out of globalDirectories: {ids:?}"
    );
    assert_eq!(dirs.iter().filter(|(id, _)| id == "antigravity").count(), 1);

    // readGlobalSkills union + agent order; both antigravity ids report one dir.
    fs::create_dir_all(temp.canonical().join("openspec-propose")).unwrap();
    fs::write(temp.canonical_skill("openspec-propose"), "x").unwrap();
    let antigravity_dir = temp.home().join(".gemini/config/skills");
    fs::create_dir_all(antigravity_dir.join("openspec-explore")).unwrap();
    fs::write(antigravity_dir.join("openspec-explore/SKILL.md"), "x").unwrap();
    // A link counts for existsSync; only universal shared plus the antigravity
    // rows appear in globalDirectories (other universal agents like cursor do not).
    let linked_skill = antigravity_dir.join("openspec-onboard/SKILL.md");
    fs::create_dir_all(linked_skill.parent().unwrap()).unwrap();
    let target = temp.root.join("linked-skill.md");
    fs::write(&target, "linked").unwrap();
    fs::remove_file(&linked_skill).ok();
    symlink(&target, &linked_skill).unwrap();
    let snapshot = global_skills::read_global_skills(&env);
    assert_eq!(
        snapshot.agents,
        vec![
            "universal".to_owned(),
            "antigravity".to_owned(),
            "antigravity-cli".to_owned()
        ]
    );
    assert_eq!(
        snapshot.skills,
        vec![
            "openspec-propose".to_owned(),
            "openspec-explore".to_owned(),
            "openspec-onboard".to_owned()
        ]
    );
}

#[test]
fn lock_readers_match_fresh_vs_strict_semantics() {
    let temp = Temp::new();
    let env = HostEnv {
        home: Some(temp.home().to_path_buf()),
        xdg_state_home: Some(temp.home().join("state")),
        ..HostEnv::default()
    };
    // ENOENT: both fresh.
    let (_, lock) = global_skills::read_global_skill_lock(&env).unwrap();
    assert_eq!(lock["version"], 3);
    assert_eq!(lock["skills"], serde_json::json!({}));
    const FRESH: &str = "{\"dismissed\":{},\"skills\":{},\"version\":3}";
    assert_eq!(serde_json::to_string(&lock).unwrap(), FRESH);
    let (_, strict) = global_skills::read_skill_lock_strict(&env).unwrap();
    assert_eq!(strict["version"], 3);

    // Valid lock preserving unrelated fields.
    let path = temp.lock_path();
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    let valid = "{\"version\":3,\"skills\":{\"team\":{\"source\":\"x\"}},\"dismissed\":{\"a\":true},\"lastSelectedAgents\":[\"codex\"]}";
    fs::write(&path, valid).unwrap();
    assert_eq!(
        serde_json::to_string(&global_skills::read_global_skill_lock(&env).unwrap().1).unwrap(),
        serde_json::to_string(&serde_json::from_str::<serde_json::Value>(valid).unwrap()).unwrap()
    );
    let (_, strict) = global_skills::read_skill_lock_strict(&env).unwrap();
    assert_eq!(strict["dismissed"]["a"], true);
    assert_eq!(strict["lastSelectedAgents"][0], "codex");

    // Old version: fresh.
    fs::write(&path, "{\"version\":2,\"skills\":{\"x\":{}}}").unwrap();
    assert_eq!(
        global_skills::read_global_skill_lock(&env).unwrap().1["skills"],
        serde_json::json!({})
    );
    assert_eq!(
        global_skills::read_skill_lock_strict(&env).unwrap().1["version"],
        3
    );

    // Invalid JSON: install reader restarts fresh; strict surfaces diagnostic.
    fs::write(&path, "not json").unwrap();
    assert_eq!(
        global_skills::read_global_skill_lock(&env).unwrap().1["version"],
        3
    );
    let error = global_skills::read_skill_lock_strict(&env).unwrap_err();
    assert!(
        error.starts_with(&format!("Invalid {}: ", path.display())),
        "{error}"
    );
    assert!(
        error.ends_with(". Fix or delete the file, then retry."),
        "{error}"
    );

    // Shape errors (array skills passes JS typeof object; invalid shape fails).
    fs::write(&path, "{\"version\":3,\"skills\":null}").unwrap();
    let error = global_skills::read_skill_lock_strict(&env).unwrap_err();
    assert_eq!(
        error,
        format!(
            "Invalid {}: expected an object with \"version\" and \"skills\". Fix or delete the file, then retry.",
            path.display()
        )
    );
    fs::write(&path, "{\"version\":\"3\",\"skills\":{}}").unwrap();
    assert!(global_skills::read_skill_lock_strict(&env).is_err());
    fs::write(&path, "[]").unwrap();
    assert!(global_skills::read_skill_lock_strict(&env).is_err());
    fs::write(&path, "{\"version\":3,\"skills\":[]}").unwrap();
    assert!(global_skills::read_skill_lock_strict(&env).is_ok());
    // Missing skills: install reader fresh, strict shape error.
    fs::write(&path, "{\"version\":3}").unwrap();
    assert_eq!(
        global_skills::read_global_skill_lock(&env).unwrap().1["skills"],
        serde_json::json!({})
    );
    assert!(global_skills::read_skill_lock_strict(&env).is_err());

    // displayPath home collapse and slash normalization.
    assert_eq!(
        global_skills::display_global_path(
            Some(temp.home()),
            &temp.home().join(".agents/skills/x/SKILL.md")
        ),
        "~/.agents/skills/x/SKILL.md"
    );
    assert_eq!(
        global_skills::display_global_path(Some(temp.home()), &temp.root.join("outside/x")),
        temp.root
            .join("outside/x")
            .to_string_lossy()
            .replace('\\', "/")
    );
}

#[test]
fn init_global_installs_canonical_links_and_lock() {
    let temp = Temp::new();
    let out = temp.run(&["compat", "openspec", "init", "--tools", "claude,codex"]);
    assert!(out.status.success(), "{}{}", text(&out), stderr(&out));
    assert_eq!(
        fs::read_dir(temp.project()).unwrap().count(),
        1,
        "project contains only openspec/"
    );
    assert!(temp.project().join("openspec/config.yaml").is_file());
    let core = [
        "openspec",
        "openspec-propose",
        "openspec-explore",
        "openspec-apply-change",
        "openspec-update-change",
        "openspec-sync-specs",
        "openspec-archive-change",
    ];
    for name in core {
        assert!(temp.canonical_skill(name).is_file(), "{name}");
    }
    let claude_link = temp.home().join(".claude/skills/openspec-propose");
    let meta = fs::symlink_metadata(&claude_link).unwrap();
    assert!(meta.file_type().is_symlink(), "claude gets a link");
    let target = fs::read_link(&claude_link).unwrap();
    assert!(!target.is_absolute(), "POSIX links are relative");
    assert!(claude_link.join("SKILL.md").is_file());
    let lock_text = fs::read_to_string(temp.lock_path()).unwrap();
    assert!(
        !lock_text.ends_with('\n'),
        "lock write has no trailing newline"
    );
    let lock: serde_json::Value = serde_json::from_str(&lock_text).unwrap();
    assert_eq!(lock["version"], 3);
    let hashes = [
        ("openspec", "e26caba2ff68d750aba21dfdc33076518d51255d"),
        (
            "openspec-propose",
            "fb31ea4a9f7696cf9bb74d029e8249fabb8a9424",
        ),
        (
            "openspec-explore",
            "a122e25677ac7acd31ea5c973d5c9b5f96db6c36",
        ),
        (
            "openspec-apply-change",
            "a6d101c33afebfe583f2382acb0d992676e0c7f7",
        ),
        (
            "openspec-update-change",
            "97f98e4e90bcdb707a73e265531bb141a8bdd726",
        ),
        (
            "openspec-sync-specs",
            "a1fee0ebcb41b64780fd7279eb71ae935bba8d12",
        ),
        (
            "openspec-archive-change",
            "9c820e6e8301620560e480b69289b20a9c94f93d",
        ),
    ];
    for (name, hash) in hashes {
        let entry = &lock["skills"][name];
        assert_eq!(entry["source"], "Fission-AI/OpenSpec");
        assert_eq!(entry["sourceType"], "github");
        assert_eq!(
            entry["sourceUrl"],
            "https://github.com/Fission-AI/OpenSpec.git"
        );
        assert_eq!(entry["ref"], "v2.4.1");
        assert_eq!(entry["skillPath"], format!("skills/{name}/SKILL.md"));
        assert_eq!(entry["skillFolderHash"], hash);
        let stamp = entry["updatedAt"].as_str().unwrap();
        assert_eq!(stamp.len(), 24, "{stamp}");
        assert!(stamp.ends_with('Z'));
        assert_eq!(entry["installedAt"], stamp);
    }
    let output = text(&out);
    assert!(output.contains("Created: Claude Code, Codex"), "{output}");
    assert!(output.contains("7 skills in ~/.agents/skills/ for every project on this machine"));
    // Second project uses the same machine install and only gets openspec/.
    let second = temp.project_dir("second");
    let out = temp.run_in(
        &second,
        &["compat", "openspec", "init", "--tools", "claude"],
    );
    assert!(out.status.success(), "{}{}", text(&out), stderr(&out));
    assert_eq!(fs::read_dir(&second).unwrap().count(), 1);
    assert!(second.join("openspec/config.yaml").is_file());
}

#[test]
fn copy_mode_for_universal_and_antigravity_targets() {
    let temp = Temp::new();
    let out = temp.run(&[
        "compat",
        "openspec",
        "init",
        "--scope",
        "global",
        "--tools",
        "antigravity",
    ]);
    assert!(out.status.success(), "{}{}", text(&out), stderr(&out));
    assert!(temp.canonical_skill("openspec-propose").is_file());
    let antigravity = temp
        .home()
        .join(".gemini/config/skills/openspec-propose/SKILL.md");
    assert!(antigravity.is_file());
    let folder = antigravity.parent().unwrap();
    assert!(
        !fs::symlink_metadata(folder)
            .unwrap()
            .file_type()
            .is_symlink()
    );
    assert_eq!(
        fs::read(folder.join("SKILL.md")).unwrap(),
        fs::read(temp.canonical_skill("openspec-propose")).unwrap()
    );
}

#[test]
fn noop_refresh_stale_release_and_lock_preservation() {
    let temp = Temp::new();
    let out = temp.run(&["compat", "openspec", "init", "--tools", "claude"]);
    assert!(out.status.success(), "{}{}", text(&out), stderr(&out));
    let before = file_snapshot(&temp.home().join(".agents/skills"));
    let lock_before = fs::read_to_string(temp.lock_path()).unwrap();
    let out = temp.run(&["compat", "openspec", "update"]);
    assert!(out.status.success(), "{}{}", text(&out), stderr(&out));
    assert!(text(&out).contains("✓ The 7 skills for this machine are up to date (v2.4.1)"));
    assert_eq!(file_snapshot(&temp.home().join(".agents/skills")), before);
    assert_eq!(fs::read_to_string(temp.lock_path()).unwrap(), lock_before);

    // A stale release matching the lock hash updates clean.
    let proposal = temp.canonical_skill("openspec-propose");
    let old = "---\nname: openspec-propose\n---\nold release\n";
    fs::write(&proposal, old).unwrap();
    let old_hash = global_skills::skill_folder_hash(&[("SKILL.md".to_owned(), old.to_owned())]);
    let mut lock: serde_json::Value =
        serde_json::from_str(&fs::read_to_string(temp.lock_path()).unwrap()).unwrap();
    lock["skills"]["openspec-propose"]["skillFolderHash"] = serde_json::Value::String(old_hash);
    // Extra unrelated fields survive a refresh.
    lock["unrelated"] = serde_json::json!({"keep": true});
    lock["skills"]["other"] = serde_json::json!({"source":"team"});
    fs::write(
        temp.lock_path(),
        serde_json::to_string_pretty(&lock).unwrap(),
    )
    .unwrap();
    let plan = temp.run(&["compat", "openspec", "update", "--dry-run", "--json"]);
    let value = json(&plan);
    let changes = value["globalSkills"]["changes"].as_array().unwrap();
    assert!(
        changes.iter().any(|change| {
            change["path"] == "~/.agents/skills/openspec-propose/SKILL.md"
                && change["action"] == "update"
                && change["edit"] == "clean"
        }),
        "{value}"
    );
    assert_eq!(value["globalSkills"]["write"], "definite");
    let raw = text(&plan);
    let order = [
        "\"changes\"",
        "\"notes\"",
        "\"failures\"",
        "\"asks\"",
        "\"globalSkills\"",
    ]
    .map(|key| raw.find(key).unwrap());
    assert!(order.windows(2).all(|pair| pair[0] < pair[1]), "{raw}");
    let nested = raw.find("\"globalSkills\"").unwrap();
    let tail = &raw[nested..];
    let write_at = tail.find("\"write\"").unwrap();
    let changes_at = tail.find("\"changes\"").unwrap();
    assert!(write_at < changes_at, "{raw}");
    let out = temp.run(&["compat", "openspec", "update"]);
    assert!(out.status.success(), "{}{}", text(&out), stderr(&out));
    assert_ne!(fs::read_to_string(&proposal).unwrap(), old);
    let lock: serde_json::Value =
        serde_json::from_str(&fs::read_to_string(temp.lock_path()).unwrap()).unwrap();
    assert_eq!(lock["unrelated"]["keep"], true);
    assert_eq!(lock["skills"]["other"]["source"], "team");
}

#[test]
fn edited_global_files_require_approval_and_force_rules() {
    let temp = Temp::new();
    assert!(
        temp.run(&["compat", "openspec", "init", "--tools", "claude"])
            .status
            .success()
    );
    let proposal = temp.canonical_skill("openspec-propose");
    let original = fs::read_to_string(&proposal).unwrap();
    fs::write(&proposal, format!("{original}\nmy note\n")).unwrap();
    let edited = fs::read_to_string(&proposal).unwrap();
    let before_tree = file_snapshot(temp.home());
    let plan = temp.run(&["compat", "openspec", "update", "--dry-run", "--json"]);
    assert!(plan.status.success(), "{}{}", text(&plan), stderr(&plan));
    let value = json(&plan);
    assert_eq!(value["asks"], true);
    assert_eq!(value["globalSkills"]["write"], "possible");
    assert_eq!(
        value["globalSkills"]["changes"][0],
        serde_json::json!({
            "path": "~/.agents/skills/openspec-propose/SKILL.md",
            "action": "update",
            "edit": "edited"
        })
    );
    assert_eq!(value["notes"][0]["code"], "global-skills");
    assert_eq!(
        value["notes"][0]["message"],
        "These global changes need your approval in a terminal:"
    );
    let human = temp.run(&["compat", "openspec", "update", "--dry-run"]);
    let human_text = text(&human);
    assert!(human_text.contains("These global changes need your approval in a terminal:"));
    assert!(human_text.contains("  update  ~/.agents/skills/openspec-propose/SKILL.md (edited)"));
    assert!(!human_text.contains("No changes: skills are up to date."));

    let refused = temp.run(&["compat", "openspec", "update"]);
    assert_eq!(refused.status.code(), Some(1));
    let stderr_text = stderr(&refused);
    assert!(
        stderr_text.contains(
            "These files are shared across projects. They contain edits or could not be verified:"
        ),
        "{stderr_text}"
    );
    assert!(
        stderr_text.contains("Global skills were left unchanged."),
        "{stderr_text}"
    );
    assert!(
        stderr_text.contains("Save your edits outside the listed skill folders before retrying."),
        "{stderr_text}"
    );
    assert!(stderr_text.contains("To review the changes, run again in a terminal without --tools. Use --force to discard them."), "{stderr_text}");
    assert_eq!(fs::read_to_string(&proposal).unwrap(), edited);
    assert_eq!(file_snapshot(temp.home()), before_tree);

    let force_plan = temp.run(&[
        "compat",
        "openspec",
        "update",
        "--force",
        "--dry-run",
        "--json",
    ]);
    let value = json(&force_plan);
    assert_eq!(value["asks"], false);
    assert_eq!(value["globalSkills"]["write"], "definite");
    assert!(
        value["globalSkills"]["changes"]
            .as_array()
            .unwrap()
            .iter()
            .any(
                |change| change["path"] == "~/.agents/skills/openspec-propose/SKILL.md"
                    && change["edit"] == "edited"
            )
    );
    let forced = temp.run(&["compat", "openspec", "update", "--force"]);
    assert!(
        forced.status.success(),
        "{}{}",
        text(&forced),
        stderr(&forced)
    );
    assert_eq!(fs::read_to_string(&proposal).unwrap(), original);

    // Lone personal extra file: init --force is a no-op; update --force rewrites.
    let extra = temp.canonical().join("openspec-propose/notes.md");
    fs::write(&extra, "mine").unwrap();
    let snapshot = file_snapshot(&temp.home().join(".agents/skills"));
    let init_force = temp.run(&[
        "compat", "openspec", "init", "--scope", "global", "--tools", "claude", "--force",
    ]);
    assert!(
        init_force.status.success(),
        "{}{}",
        text(&init_force),
        stderr(&init_force)
    );
    assert!(
        extra.exists(),
        "init --force does not refresh a current skill"
    );
    assert_eq!(file_snapshot(&temp.home().join(".agents/skills")), snapshot);
    let update_force_plan = temp.run(&[
        "compat",
        "openspec",
        "update",
        "--force",
        "--dry-run",
        "--json",
    ]);
    let value = json(&update_force_plan);
    assert!(
        value["globalSkills"]["changes"]
            .as_array()
            .unwrap()
            .iter()
            .any(
                |change| change["path"] == "~/.agents/skills/openspec-propose/notes.md"
                    && change["action"] == "delete"
            ),
        "{value}"
    );
    let update_force = temp.run(&["compat", "openspec", "update", "--force"]);
    assert!(update_force.status.success());
    assert!(!extra.exists());

    // Without a usable lock, edited/unknown classifications need approval.
    fs::remove_file(temp.lock_path()).unwrap();
    fs::write(&proposal, "modified").unwrap();
    let unknown_plan = temp.run(&["compat", "openspec", "update", "--dry-run", "--json"]);
    let value = json(&unknown_plan);
    assert_eq!(value["asks"], true);
    let changes = value["globalSkills"]["changes"].as_array().unwrap();
    assert!(
        changes.iter().any(|change| change["edit"] == "unknown"),
        "{value}"
    );
}

#[test]
fn excluded_skills_remove_from_all_targets_and_lock_with_messages() {
    let temp = Temp::new();
    temp.global_config(
        "{\"featureFlags\":{},\"profile\":\"custom\",\"workflows\":[\"propose\",\"explore\",\"apply\",\"update\",\"sync\",\"archive\",\"onboard\"]}",
    );
    let out = temp.run(&["compat", "openspec", "init", "--tools", "claude"]);
    assert!(out.status.success(), "{}{}", text(&out), stderr(&out));
    assert!(temp.canonical_skill("openspec-onboard").is_file());
    assert!(
        temp.home()
            .join(".claude/skills/openspec-onboard/SKILL.md")
            .is_file()
    );
    let lock: serde_json::Value =
        serde_json::from_str(&fs::read_to_string(temp.lock_path()).unwrap()).unwrap();
    assert!(lock["skills"]["openspec-onboard"].is_object());

    // Back to core removes only onboard (profile workflows without onboard).
    temp.global_config("{\"featureFlags\":{},\"profile\":\"core\"}");
    let out = temp.run(&["compat", "openspec", "update"]);
    assert!(out.status.success(), "{}{}", text(&out), stderr(&out));
    assert!(!temp.canonical().join("openspec-onboard").exists());
    assert!(!temp.home().join(".claude/skills/openspec-onboard").exists());
    let lock: serde_json::Value =
        serde_json::from_str(&fs::read_to_string(temp.lock_path()).unwrap()).unwrap();
    assert!(lock["skills"].get("openspec-onboard").is_none());
    let output = text(&out);
    assert!(output.contains("Removed 1 skill your workflow profile doesn't include: openspec-onboard. To keep it, add its workflow with: openspec config profile"), "{output}");
    assert!(
        output.contains("✓ Updated the 7 skills for this machine in ~/.agents/skills (v2.4.1)"),
        "{output}"
    );

    // Zero workflows removes every managed skill and prints the profile line.
    temp.global_config("{\"featureFlags\":{},\"profile\":\"custom\",\"workflows\":[]}");
    let out = temp.run(&["compat", "openspec", "update"]);
    assert!(out.status.success(), "{}{}", text(&out), stderr(&out));
    let output = text(&out);
    assert!(
        output.contains("Removed the skills for this machine: your profile has no workflows."),
        "{output}"
    );
    for name in [
        "openspec",
        "openspec-propose",
        "openspec-explore",
        "openspec-apply-change",
        "openspec-update-change",
        "openspec-sync-specs",
        "openspec-archive-change",
    ] {
        assert!(!temp.canonical().join(name).exists(), "{name}");
    }
    let lock: serde_json::Value =
        serde_json::from_str(&fs::read_to_string(temp.lock_path()).unwrap()).unwrap();
    assert_eq!(lock["skills"], serde_json::json!({}));
}

#[test]
fn category_directory_conflict_matches_pinned_diagnostic() {
    let temp = Temp::new();
    assert!(
        temp.run(&["compat", "openspec", "init", "--tools", "claude"])
            .status
            .success()
    );
    let target = temp.home().join(".claude/skills/openspec-propose");
    let _ = fs::remove_file(&target);
    fs::create_dir_all(target.join("nested")).unwrap();
    fs::write(target.join("nested/SKILL.md"), "nested").unwrap();
    let out = temp.run(&["compat", "openspec", "update", "--force"]);
    assert_eq!(out.status.code(), Some(1));
    let error = format!("{}{}", stderr(&out), text(&out));
    assert!(
        error.contains(&format!(
            "Failed to install openspec-propose for claude-code: Refusing to replace {}: it is a category directory with nested skills (nested). Installing would delete them.",
            target.display()
        )),
        "{error}"
    );
    assert!(
        !error.contains("Move or rename the category directory"),
        "{error}"
    );
}

#[test]
fn scope_resolution_precedence_and_errors() {
    // Invalid explicit flag fails before any write.
    let temp = Temp::new();
    let out = temp.run(&[
        "compat",
        "openspec",
        "init",
        "--scope",
        "everywhere",
        "--tools",
        "claude",
    ]);
    assert_eq!(out.status.code(), Some(1));
    assert!(stderr(&out).contains("Invalid --scope \"everywhere\". Use global or project."));
    assert!(!temp.project().join("openspec").exists());

    // Invalid env fails after project/saved checks but before mutation.
    let temp = Temp::new();
    let out = temp.run_env(
        temp.project(),
        &["compat", "openspec", "init", "--tools", "claude"],
        &[("OPENSPEC_SKILLS_SCOPE", "everywhere")],
        &[],
    );
    assert_eq!(out.status.code(), Some(1));
    assert!(
        stderr(&out)
            .contains("Invalid OPENSPEC_SKILLS_SCOPE \"everywhere\". Use global or project.")
    );
    assert!(!temp.project().join("openspec").exists());

    // --tools none beats valid --scope global.
    let temp = Temp::new();
    let out = temp.run(&[
        "compat", "openspec", "init", "--tools", "none", "--scope", "global",
    ]);
    assert!(out.status.success(), "{}{}", text(&out), stderr(&out));
    assert!(temp.project().join("openspec/config.yaml").is_file());
    assert!(!temp.project().join(".agents/skills").exists());
    assert!(!temp.canonical().exists());

    // Saved global project scope and project config scope choose project.
    let temp = Temp::new();
    temp.global_config("{\"featureFlags\":{},\"profile\":\"core\",\"skillsScope\":\"project\"}");
    let out = temp.run(&["compat", "openspec", "init", "--tools", "claude"]);
    assert!(out.status.success(), "{}{}", text(&out), stderr(&out));
    assert!(
        temp.project()
            .join(".agents/skills/openspec-propose/SKILL.md")
            .is_file()
    );
    assert!(!temp.canonical().exists());

    let temp = Temp::new();
    let config = temp.project().join("openspec/config.yaml");
    fs::create_dir_all(config.parent().unwrap()).unwrap();
    let original = "schema: spec-driven\nskillsScope: project # team\n";
    fs::write(&config, original).unwrap();
    let out = temp.run_env(
        temp.project(),
        &["compat", "openspec", "init", "--tools", "claude"],
        &[("OPENSPEC_SKILLS_SCOPE", "global")],
        &[],
    );
    assert!(out.status.success(), "{}{}", text(&out), stderr(&out));
    assert!(
        temp.project()
            .join(".agents/skills/openspec-propose/SKILL.md")
            .is_file()
    );
    assert!(!temp.canonical().exists());
    assert_eq!(fs::read_to_string(&config).unwrap(), original);

    // Existing project skills choose project.
    let temp = Temp::new();
    fs::create_dir_all(temp.project().join(".claude/skills/openspec-propose")).unwrap();
    fs::write(
        temp.project()
            .join(".claude/skills/openspec-propose/SKILL.md"),
        "configured",
    )
    .unwrap();
    let out = temp.run_env(
        temp.project(),
        &["compat", "openspec", "init", "--tools", "claude"],
        &[("OPENSPEC_SKILLS_SCOPE", "global")],
        &[],
    );
    assert!(out.status.success(), "{}{}", text(&out), stderr(&out));
    assert!(!temp.canonical().exists());

    // --tools all defaults global, exempt from unsupported warning/failure.
    let temp = Temp::new();
    let out = temp.run(&["compat", "openspec", "init", "--tools", "all"]);
    assert!(out.status.success(), "{}{}", text(&out), stderr(&out));
    let output = text(&out);
    assert!(
        !output.contains("covered by the global skills."),
        "{output}"
    );
    assert!(temp.canonical_skill("openspec-propose").is_file());
    assert_eq!(fs::read_dir(temp.project()).unwrap().count(), 1);

    // Explicit global unsupported-only tool: warning + exact error, no global files.
    let temp = Temp::new();
    let out = temp.run(&[
        "compat", "openspec", "init", "--scope", "global", "--tools", "eve",
    ]);
    assert_eq!(out.status.code(), Some(1));
    assert!(stderr(&out).contains("None of the selected tools are covered by the global skills, so nothing was set up. Run: openspec init --scope project --tools eve"));
    assert!(text(&out).contains("Eve isn't covered by the global skills. Where you use it, run: openspec init --scope project --tools eve"));
    assert!(!temp.canonical().exists());
    assert!(!temp.project().join("openspec").exists());

    // Mixed explicit global: warning + supported subset.
    let temp = Temp::new();
    let out = temp.run(&[
        "compat",
        "openspec",
        "init",
        "--scope",
        "global",
        "--tools",
        "claude,eve",
    ]);
    assert!(out.status.success(), "{}{}", text(&out), stderr(&out));
    assert!(text(&out).contains("Eve isn't covered by the global skills."));
    assert!(temp.canonical_skill("openspec-propose").is_file());
    assert_eq!(fs::read_dir(temp.project()).unwrap().count(), 1);
}

#[test]
fn home_copilot_and_picker_fallback_rules() {
    let temp = Temp::new();
    let out = temp.run_in(
        temp.home(),
        &[
            "compat", "openspec", "init", "--scope", "global", "--tools", "claude",
        ],
    );
    assert_eq!(out.status.code(), Some(1));
    assert!(stderr(&out).contains("This is your home folder, where the global skills live. Run openspec init inside a project."));
    assert!(!temp.project().join("openspec").exists());

    let temp = Temp::new();
    let out = temp.run(&[
        "compat",
        "openspec",
        "init",
        "--scope",
        "global",
        "--tools",
        "github-copilot",
        "--copilot-cloud",
    ]);
    assert_eq!(out.status.code(), Some(1));
    assert!(stderr(&out).contains("--copilot-cloud sets up the GitHub-hosted agent, which only sees skills kept in the project. Add --scope project."));
    assert!(!temp.canonical().exists());

    // Default picker choosing unchanged: with project-detected supported tools
    // the default scope is global.
    if support::script_available() {
        let temp = Temp::new();
        fs::create_dir_all(temp.project().join(".claude")).unwrap();
        let out = temp.pty(temp.project(), &["compat", "openspec", "init"], "\n");
        let output = combined_pty(&out);
        assert!(out.status.success(), "{output}");
        assert!(temp.project().join("openspec").is_dir());
        assert!(temp.canonical_skill("openspec-propose").is_file());
        assert!(!temp.project().join(".claude/skills").exists());

        // Picker choosing Eve falls back to project setup with the same pick.
        let temp = Temp::new();
        let out = temp.pty(
            temp.project(),
            &["compat", "openspec", "init"],
            "eve\n1\n\n",
        );
        let output = combined_pty(&out);
        assert!(out.status.success(), "{output}");
        assert!(temp.project().join("openspec").is_dir());
        assert!(
            !temp.canonical().exists(),
            "default fallback leaves global empty"
        );
        assert!(
            temp.project()
                .join(".agents/skills/openspec-propose/SKILL.md")
                .is_file(),
            "{output}"
        );
    } else {
        eprintln!("SKIP home_copilot_and_picker_fallback_rules PTY cases: script unavailable");
    }
}

#[test]
fn global_scope_moves_project_and_removes_everything_else() {
    let temp = Temp::new();
    let init = temp.init_project(temp.project(), &["--tools", "claude"]);
    assert!(init.status.success(), "{}{}", text(&init), stderr(&init));
    assert!(
        temp.project()
            .join(".agents/skills/openspec-propose/SKILL.md")
            .is_file()
    );
    // A generated command file gets removed too.
    let generated = integrations::adapters::current_commands()
        .get("claude")
        .and_then(|paths| paths.get(".claude/commands/opsx/propose.md"))
        .expect("current claude command")
        .clone();
    let command = temp.project().join(".claude/commands/opsx/propose.md");
    fs::create_dir_all(command.parent().unwrap()).unwrap();
    fs::write(&command, generated).unwrap();
    let out = temp.run(&["compat", "openspec", "init", "--scope", "global"]);
    assert!(out.status.success(), "{}{}", text(&out), stderr(&out));
    assert_eq!(
        fs::read_dir(temp.project())
            .unwrap()
            .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
            .collect::<Vec<_>>(),
        vec!["openspec".to_owned()]
    );
    assert!(temp.canonical_skill("openspec-propose").is_file());
    let config = fs::read_to_string(temp.project().join("openspec/config.yaml")).unwrap();
    assert!(!config.contains("skillsScope"), "{config}");
    let output = text(&out);
    assert!(output.contains("Commit the removed files and any config changes. After pulling that commit, each teammate runs openspec update in a terminal and answers Yes to set up their tools, or runs openspec init --tools <ids> in a script."), "{output}");
    // Subsequent update treats it as a project using global skills.
    let out = temp.run(&["compat", "openspec", "update"]);
    assert!(out.status.success(), "{}{}", text(&out), stderr(&out));
    assert!(!text(&out).contains("No configured tools found"));
    assert_eq!(fs::read_dir(temp.project()).unwrap().count(), 1);
}

#[test]
fn move_prechecks_and_retry_leave_project_intact() {
    // Uncovered configured tool refuses before mutation.
    let temp = Temp::new();
    let init = temp.init_project(temp.project(), &["--tools", "eve"]);
    assert!(init.status.success(), "{}{}", text(&init), stderr(&init));
    let out = temp.run(&[
        "compat", "openspec", "init", "--scope", "global", "--tools", "claude",
    ]);
    assert_eq!(out.status.code(), Some(1));
    assert!(stderr(&out).contains("This project is set up for Eve, which the global skills don't cover, so it keeps its own skills. Nothing was changed."));
    assert!(
        temp.project()
            .join(".agents/skills/openspec-propose/SKILL.md")
            .is_file()
    );
    assert!(!temp.canonical().exists());

    // Edited command file stops switch before any global install.
    let temp = Temp::new();
    assert!(
        temp.init_project(temp.project(), &["--tools", "claude"])
            .status
            .success()
    );
    let command = temp.project().join(".claude/commands/opsx/propose.md");
    fs::create_dir_all(command.parent().unwrap()).unwrap();
    fs::write(&command, "my own step").unwrap();
    let out = temp.run(&["compat", "openspec", "init", "--scope", "global"]);
    assert_eq!(out.status.code(), Some(1));
    assert!(stderr(&out).contains("These files have your own changes, so the project keeps its copy: .claude/commands/opsx/propose.md. Nothing was removed. Delete them, or move your changes to a skill under another name, then run this again."));
    assert!(
        temp.project()
            .join(".agents/skills/openspec-propose/SKILL.md")
            .is_file()
    );
    assert!(!temp.canonical().exists());

    // Hosted Copilot enabled refuses unless --no-copilot-cloud.
    let temp = Temp::new();
    let init = temp.init_project(
        temp.project(),
        &["--tools", "github-copilot", "--copilot-cloud"],
    );
    assert!(init.status.success(), "{}{}", text(&init), stderr(&init));
    assert!(
        temp.project()
            .join(".github/workflows/copilot-setup-steps.yml")
            .is_file()
    );
    let refused = temp.run(&[
        "compat", "openspec", "init", "--scope", "global", "--tools", "claude",
    ]);
    assert_eq!(refused.status.code(), Some(1));
    assert!(stderr(&refused).contains("This project has the GitHub Copilot cloud files set up, and that agent only sees skills kept in the project, so it keeps its own skills. Nothing was changed. To move it anyway and turn the cloud files off, add --no-copilot-cloud."));
    assert!(
        temp.project()
            .join(".agents/skills/openspec-propose/SKILL.md")
            .is_file()
    );
    assert!(!temp.canonical().exists());

    let moved = temp.run(&[
        "compat",
        "openspec",
        "init",
        "--scope",
        "global",
        "--tools",
        "claude",
        "--no-copilot-cloud",
    ]);
    assert!(moved.status.success(), "{}{}", text(&moved), stderr(&moved));
    assert!(temp.canonical_skill("openspec-propose").is_file());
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
    assert!(!temp.project().join(".agents").exists());
    let config = fs::read_to_string(temp.project().join("openspec/config.yaml")).unwrap();
    assert!(config.contains("cloudAgent: false"), "{config}");
}

#[test]
fn move_cloud_rollback_and_required_persistence_rules() {
    // Parse error / scalar root / sequence root restore removed cloud files and
    // keep config + project copies; retry succeeds after fixing config.
    for bad in ["schema: [broken\n", "just a scalar\n", "- one\n- two\n"] {
        let temp = Temp::new();
        let init = temp.init_project(
            temp.project(),
            &["--tools", "github-copilot", "--copilot-cloud"],
        );
        assert!(init.status.success());
        let config = temp.project().join("openspec/config.yaml");
        fs::write(&config, bad).unwrap();
        let out = temp.run(&[
            "compat",
            "openspec",
            "init",
            "--scope",
            "global",
            "--tools",
            "github-copilot",
            "--no-copilot-cloud",
        ]);
        assert_eq!(out.status.code(), Some(1), "{bad}");
        let error = stderr(&out);
        assert!(
            error.contains(&format!(
                "Cannot save the hosted Copilot setting in {}. Fix the YAML and run update again.",
                config.display()
            )),
            "{bad}: {error}"
        );
        assert_eq!(fs::read_to_string(&config).unwrap(), bad);
        assert!(
            temp.project()
                .join(".github/workflows/copilot-setup-steps.yml")
                .is_file()
        );
        assert!(
            temp.project()
                .join(".github/agents/openspec.agent.md")
                .is_file()
        );
        assert!(
            temp.project()
                .join(".agents/skills/openspec-propose/SKILL.md")
                .is_file()
        );
        assert!(
            temp.canonical_skill("openspec-propose").is_file(),
            "global install stays"
        );
        // Fix config and retry completes the move.
        fs::write(&config, "schema: spec-driven\n").unwrap();
        let retry = temp.run(&[
            "compat",
            "openspec",
            "init",
            "--scope",
            "global",
            "--tools",
            "github-copilot",
            "--no-copilot-cloud",
        ]);
        assert!(retry.status.success(), "{}{}", text(&retry), stderr(&retry));
        assert!(
            !temp
                .project()
                .join(".github/workflows/copilot-setup-steps.yml")
                .exists()
        );
        let saved = fs::read_to_string(&config).unwrap();
        assert!(saved.contains("githubCopilot:"), "{saved}");
        assert!(saved.contains("cloudAgent: false"), "{saved}");
    }
}

#[test]
fn required_and_non_required_copilot_persistence_are_preserved() {
    // Non-required absent config does nothing.
    let temp = Temp::new();
    let dir = temp.project_dir("nonreq-empty");
    fs::create_dir_all(dir.join("openspec")).unwrap();
    init::persist_copilot_cloud_opt_in(&dir, true, false).unwrap();
    assert!(!dir.join("openspec/config.yaml").exists());
    // Required absent config creates the exact document.
    init::persist_copilot_cloud_opt_in(&dir, false, true).unwrap();
    assert_eq!(
        fs::read_to_string(dir.join("openspec/config.yaml")).unwrap(),
        "schema: spec-driven\ngithubCopilot:\n  cloudAgent: false\n"
    );

    // Comment-only root preserves comments.
    let comment_dir = temp.project_dir("comment");
    fs::create_dir_all(comment_dir.join("openspec")).unwrap();
    fs::write(comment_dir.join("openspec/config.yaml"), "# keep me\n").unwrap();
    init::persist_copilot_cloud_opt_in(&comment_dir, true, false).unwrap();
    let content = fs::read_to_string(comment_dir.join("openspec/config.yaml")).unwrap();
    assert!(content.starts_with("# keep me\n"), "{content}");
    assert!(
        content.contains("githubCopilot:\n  cloudAgent: true\n"),
        "{content}"
    );

    // Map root updates nested key preserving unrelated comments.
    let map_dir = temp.project_dir("map");
    fs::create_dir_all(map_dir.join("openspec")).unwrap();
    let map_config = map_dir.join("openspec/config.yaml");
    fs::write(
        &map_config,
        "# head\nschema: spec-driven\n# mid\ngithubCopilot:\n  cloudAgent: true\n# tail\n",
    )
    .unwrap();
    init::persist_copilot_cloud_opt_in(&map_dir, false, true).unwrap();
    let content = fs::read_to_string(&map_config).unwrap();
    assert!(
        content.contains("# head\nschema: spec-driven\n# mid\n"),
        "{content}"
    );
    assert!(
        content.contains("githubCopilot:\n  cloudAgent: false\n"),
        "{content}"
    );
    assert!(content.contains("# tail\n"), "{content}");

    // Non-map githubCopilot section replaced with a map.
    let section_dir = temp.project_dir("section");
    fs::create_dir_all(section_dir.join("openspec")).unwrap();
    let section_config = section_dir.join("openspec/config.yaml");
    fs::write(
        &section_config,
        "schema: spec-driven\ngithubCopilot: false\n# tail\n",
    )
    .unwrap();
    init::persist_copilot_cloud_opt_in(&section_dir, true, false).unwrap();
    let content = fs::read_to_string(&section_config).unwrap();
    assert!(
        content.contains("githubCopilot:\n  cloudAgent: true\n"),
        "{content}"
    );
    assert!(content.contains("# tail\n"), "{content}");
    assert_eq!(init::read_copilot_cloud_opt_in(&section_dir), Some(true));

    // Parse error non-required leaves bytes untouched; scalar root replaced fresh.
    let bad_dir = temp.project_dir("bad");
    fs::create_dir_all(bad_dir.join("openspec")).unwrap();
    let bad_config = bad_dir.join("openspec/config.yaml");
    fs::write(&bad_config, "schema: [broken\n").unwrap();
    init::persist_copilot_cloud_opt_in(&bad_dir, true, false).unwrap();
    assert_eq!(
        fs::read_to_string(&bad_config).unwrap(),
        "schema: [broken\n"
    );
    let err = init::persist_copilot_cloud_opt_in(&bad_dir, true, true).unwrap_err();
    assert!(err.message.contains(&format!(
        "Cannot save the hosted Copilot setting in {}. Fix the YAML and run update again.",
        bad_config.display()
    )));
    assert_eq!(
        fs::read_to_string(&bad_config).unwrap(),
        "schema: [broken\n"
    );

    let scalar_dir = temp.project_dir("scalar");
    fs::create_dir_all(scalar_dir.join("openspec")).unwrap();
    let scalar_config = scalar_dir.join("openspec/config.yaml");
    fs::write(&scalar_config, "scalar root\n").unwrap();
    init::persist_copilot_cloud_opt_in(&scalar_dir, true, false).unwrap();
    let content = fs::read_to_string(&scalar_config).unwrap();
    assert!(
        content.contains("githubCopilot:\n  cloudAgent: true\n"),
        "{content}"
    );
    // Required scalar root errors unchanged.
    fs::write(&scalar_config, "scalar root\n").unwrap();
    assert!(init::persist_copilot_cloud_opt_in(&scalar_dir, false, true).is_err());
    assert_eq!(fs::read_to_string(&scalar_config).unwrap(), "scalar root\n");
}

#[test]
fn forget_project_skills_is_byte_preserving_and_fail_closed() {
    let temp = Temp::new();
    let dir = temp.project_dir("forget");
    fs::create_dir_all(dir.join("openspec")).unwrap();
    let config = dir.join("openspec/config.yaml");
    let original = "\u{feff}# top\r\nschema: spec-driven\r\ncontext: |\r\n  hello\r\nskillsScope: project # keep note\r\ntail: yes\r\n";
    fs::write(&config, original).unwrap();
    fs::set_permissions(&config, fs::Permissions::from_mode(0o640)).unwrap();
    assert!(scope_config::forget_project_skills(&dir).unwrap());
    let edited = fs::read(&config).unwrap();
    let expected =
        "\u{feff}# top\r\nschema: spec-driven\r\ncontext: |\r\n  hello\r\ntail: yes\r\n".as_bytes();
    assert_eq!(edited, expected);
    let mode = fs::metadata(&config).unwrap().mode() & 0o777;
    assert_eq!(mode, 0o640);
    // Removing again is a no-op.
    assert!(!scope_config::forget_project_skills(&dir).unwrap());

    // Valid mapping without key is a no-op.
    fs::write(&config, "schema: spec-driven\n").unwrap();
    assert!(!scope_config::forget_project_skills(&dir).unwrap());
    // Absent config is a no-op.
    fs::remove_file(&config).unwrap();
    assert!(!scope_config::forget_project_skills(&dir).unwrap());

    // Invalid YAML/root non-map fail closed unchanged.
    for (body, reason) in [
        (
            "schema: [broken\n",
            "The config must be a valid YAML mapping.",
        ),
        ("scalar\n", "The config must be a valid YAML mapping."),
        ("- item\n", "The config must be a valid YAML mapping."),
        (
            "{schema: spec-driven, skillsScope: project}\n",
            "The config uses YAML flow mapping syntax; rewrite it as a block mapping first.",
        ),
        (
            "base: &scope project\nskillsScope: *scope\nschema: spec-driven\n",
            "The skillsScope setting uses a YAML anchor or alias. Separate it from any linked settings first.",
        ),
    ] {
        fs::write(&config, body).unwrap();
        let error = scope_config::forget_project_skills(&dir).unwrap_err();
        assert_eq!(error.reason, reason, "{body}");
        let guidance = error.guidance_lines();
        assert_eq!(
            guidance[0],
            format!("Could not clear skillsScope in openspec/config.yaml. {reason}")
        );
        assert_eq!(
            guidance[1],
            "Project skills were kept. Check file permissions and locks, then retry the switch."
        );
        assert_eq!(fs::read_to_string(&config).unwrap(), body);
    }

    // Read-only fails closed.
    fs::write(&config, "schema: spec-driven\nskillsScope: project\n").unwrap();
    fs::set_permissions(&config, fs::Permissions::from_mode(0o444)).unwrap();
    let error = scope_config::forget_project_skills(&dir).unwrap_err();
    assert_eq!(error.reason, "The config is not writable.");
    fs::set_permissions(&config, fs::Permissions::from_mode(0o644)).unwrap();

    // Symlink and non-regular config fail closed.
    let link_dir = temp.project_dir("forget-link");
    fs::create_dir_all(link_dir.join("openspec")).unwrap();
    let target = temp.root.join("outside-config.yaml");
    fs::write(&target, "schema: spec-driven\nskillsScope: project\n").unwrap();
    symlink(&target, link_dir.join("openspec/config.yaml")).unwrap();
    let error = scope_config::forget_project_skills(&link_dir).unwrap_err();
    assert_eq!(error.reason, "The config path is not a safe regular file.");
    assert_eq!(
        fs::read_to_string(&target).unwrap(),
        "schema: spec-driven\nskillsScope: project\n"
    );

    let fifo_dir = temp.project_dir("forget-fifo");
    fs::create_dir_all(fifo_dir.join("openspec")).unwrap();
    let fifo = fifo_dir.join("openspec/config.yaml");
    let status = Command::new("mkfifo").arg(&fifo).status().expect("mkfifo");
    if status.success() {
        let error = scope_config::forget_project_skills(&fifo_dir).unwrap_err();
        assert_eq!(error.reason, "The config path is not a safe regular file.");
        let _ = fs::remove_file(&fifo);
    }
}

#[test]
fn forget_scope_failure_during_move_keeps_project_and_retry_succeeds() {
    for (body, reason) in [
        (
            "{schema: spec-driven, skillsScope: project}\n",
            "The config uses YAML flow mapping syntax; rewrite it as a block mapping first.",
        ),
        (
            "base: &scope project\nskillsScope: *scope\nschema: spec-driven\n",
            "The skillsScope setting uses a YAML anchor or alias. Separate it from any linked settings first.",
        ),
    ] {
        let temp = Temp::new();
        let init = temp.init_project(temp.project(), &["--tools", "claude"]);
        assert!(init.status.success());
        let config = temp.project().join("openspec/config.yaml");
        fs::write(&config, body).unwrap();
        let out = temp.run(&["compat", "openspec", "init", "--scope", "global"]);
        assert_eq!(out.status.code(), Some(1), "{body}");
        assert!(stderr(&out).contains(&format!(
            "Could not clear skillsScope in openspec/config.yaml. {reason}\nProject skills were kept. Check file permissions and locks, then retry the switch."
        )), "{}", stderr(&out));
        assert_eq!(fs::read_to_string(&config).unwrap(), body);
        assert!(
            temp.project()
                .join(".agents/skills/openspec-propose/SKILL.md")
                .is_file()
        );
        assert!(temp.canonical_skill("openspec-propose").is_file());
        // Fix and retry.
        fs::write(&config, "schema: spec-driven\nskillsScope: project\n").unwrap();
        let retry = temp.run(&["compat", "openspec", "init", "--scope", "global"]);
        assert!(retry.status.success(), "{}{}", text(&retry), stderr(&retry));
        assert!(!temp.project().join(".agents/skills").exists());
    }
}

#[test]
fn zero_workflow_move_fails_without_clearing_either_side() {
    let temp = Temp::new();
    assert!(
        temp.init_project(temp.project(), &["--tools", "claude"])
            .status
            .success()
    );
    temp.global_config("{\"featureFlags\":{},\"profile\":\"custom\",\"workflows\":[]}");
    let out = temp.run(&["compat", "openspec", "init", "--scope", "global"]);
    assert_eq!(out.status.code(), Some(1));
    assert!(stderr(&out).contains("This project kept its skills. Choose a workflow with \"openspec config profile\" before switching to global skills."));
    assert!(
        temp.project()
            .join(".agents/skills/openspec-propose/SKILL.md")
            .is_file()
    );
    assert!(!temp.canonical().exists());
}

#[test]
fn update_outside_home_missing_and_file_targets_refresh_global() {
    let temp = Temp::new();
    let first = temp.project_dir("first");
    assert!(
        temp.run_in(&first, &["compat", "openspec", "init", "--tools", "claude"])
            .status
            .success()
    );
    let missing = temp.root.join("does-not-exist");
    let out = temp.run_in(
        &temp.root,
        &["compat", "openspec", "update", missing.to_str().unwrap()],
    );
    assert!(out.status.success(), "{}{}", text(&out), stderr(&out));
    assert!(text(&out).contains("for this machine"));
    let file = temp.root.join("a-file");
    fs::write(&file, "x").unwrap();
    let out = temp.run_in(
        &temp.root,
        &["compat", "openspec", "update", file.to_str().unwrap()],
    );
    assert!(out.status.success(), "{}{}", text(&out), stderr(&out));
    // Home with an openspec directory never treats home as a project.
    fs::create_dir_all(temp.home().join("openspec")).unwrap();
    let out = temp.run_in(temp.home(), &["compat", "openspec", "update"]);
    assert!(out.status.success(), "{}{}", text(&out), stderr(&out));
    assert!(!temp.home().join(".agents/skills/.openspec-target").exists());
    assert!(!temp.home().join("openspec/config.yaml").exists());

    // Without global skills, missing/non-dir targets keep their errors.
    let empty = Temp::new();
    let missing = empty.root.join("missing");
    let out = empty.run_in(
        &empty.root,
        &["compat", "openspec", "update", missing.to_str().unwrap()],
    );
    assert_eq!(out.status.code(), Some(1));
    assert!(stderr(&out).contains("No OpenSpec directory found. Run 'openspec init' first."));
    let out = empty.run_in(&empty.root, &["compat", "openspec", "update", "--json"]);
    let _ = out;
}

#[test]
fn update_dry_run_global_preview_shapes_and_human_plan() {
    // Setup preview: no global install, project openspec only.
    let temp = Temp::new();
    fs::create_dir_all(temp.project().join("openspec")).unwrap();
    fs::write(
        temp.project().join("openspec/config.yaml"),
        "schema: spec-driven\n",
    )
    .unwrap();
    let out = temp.run(&["compat", "openspec", "update", "--dry-run", "--json"]);
    assert!(out.status.success(), "{}{}", text(&out), stderr(&out));
    let raw = text(&out);
    let value: serde_json::Value = serde_json::from_str(&raw).unwrap();
    assert_eq!(value["asks"], true);
    assert_eq!(value["globalSkills"]["write"], "possible");
    assert!(value["globalSkills"]["changes"].is_array());
    let nested = raw.find("\"globalSkills\"").unwrap();
    let tail = &raw[nested..];
    let write_at = tail.find("\"write\"").unwrap();
    let changes_at = tail.find("\"changes\"").unwrap();
    let pending_at = tail.find("\"toolSelectionPending\"").unwrap();
    assert!(write_at < changes_at && changes_at < pending_at, "{raw}");
    let human = temp.run(&["compat", "openspec", "update", "--dry-run"]);
    let human_text = text(&human);
    assert!(
        human_text.contains("If you set up global skills:"),
        "{human_text}"
    );
    assert!(human_text.contains("Only shared files are shown. Setup checks tool folders for edits after you choose your tools."));
    assert!(!human_text.contains("No changes: skills are up to date."));

    // Pinned project env suppresses setup offer and asks.
    let out = temp.run_env(
        temp.project(),
        &["compat", "openspec", "update", "--dry-run", "--json"],
        &[("OPENSPEC_SKILLS_SCOPE", "project")],
        &[],
    );
    let value = json(&out);
    assert_eq!(value["asks"], false);
    assert!(value.get("globalSkills").is_none(), "{value}");
    let human = temp.run_env(
        temp.project(),
        &["compat", "openspec", "update", "--dry-run"],
        &[("OPENSPEC_SKILLS_SCOPE", "project")],
        &[],
    );
    assert!(text(&human).contains("No changes: skills are up to date."));
}

#[test]
fn update_switch_preview_save_prompt_and_force_omission() {
    // Global install + project with own skills unbounded: switch preview.
    let temp = Temp::new();
    let uses_global = temp.project_dir("uses-global");
    assert!(
        temp.run_in(
            &uses_global,
            &["compat", "openspec", "init", "--tools", "claude"]
        )
        .status
        .success()
    );
    let team = temp.project_dir("team");
    let init = temp.init_project(&team, &["--tools", "claude"]);
    assert!(init.status.success(), "{}{}", text(&init), stderr(&init));
    // Remove saved scope so the switch prompt is offered, and edit a global
    // skill so the preview has work to show.
    fs::write(team.join("openspec/config.yaml"), "schema: spec-driven\n").unwrap();
    fs::write(
        temp.canonical_skill("openspec-propose"),
        "edited global skill\n",
    )
    .unwrap();
    // A switch preview is possible because the global edited files need approval
    // only after switching; it still reports changes.
    let plan = temp.run_in(
        &team,
        &["compat", "openspec", "update", "--dry-run", "--json"],
    );
    assert!(plan.status.success(), "{}{}", text(&plan), stderr(&plan));
    let value = json(&plan);
    assert_eq!(value["asks"], true);
    assert_eq!(value["globalSkills"]["write"], "possible");
    assert!(value["globalSkills"].get("toolSelectionPending").is_none());
    assert!(
        value["notes"]
            .as_array()
            .unwrap()
            .iter()
            .all(|note| note["code"] != "global-skills")
    );
    let human = temp.run_in(&team, &["compat", "openspec", "update", "--dry-run"]);
    assert!(text(&human).contains("If you switch to global skills:"));
    let force_plan = temp.run_in(
        &team,
        &[
            "compat",
            "openspec",
            "update",
            "--force",
            "--dry-run",
            "--json",
        ],
    );
    let value = json(&force_plan);
    assert_eq!(value["asks"], false);
    assert!(value.get("globalSkills").is_none(), "{value}");

    if support::script_available() {
        // Select keep (Enter) saves scope and continues.
        let keep = Temp::new();
        let uses = keep.project_dir("uses");
        assert!(
            keep.run_in(&uses, &["compat", "openspec", "init", "--tools", "claude"])
                .status
                .success()
        );
        let team = keep.project_dir("team");
        assert!(
            keep.init_project(&team, &["--tools", "claude"])
                .status
                .success()
        );
        let config = team.join("openspec/config.yaml");
        fs::write(&config, "schema: spec-driven\n").unwrap();
        let out = keep.pty(&team, &["compat", "openspec", "update"], "\n");
        let output = combined_pty(&out);
        assert!(out.status.success(), "{output}");
        assert!(
            output.contains("Where should OpenSpec keep this project\u{2019}s skills?"),
            "{output}"
        );
        assert!(
            output.contains("1. Keep in this project   Keep the skills in this repo."),
            "{output}"
        );
        assert!(output.contains("2. Switch to global       Install the skills globally, for every project on this machine."), "{output}");
        assert!(
            output.contains("Saved \"skillsScope: project\"."),
            "{output}"
        );
        assert!(
            fs::read_to_string(&config)
                .unwrap()
                .contains("skillsScope: project")
        );

        // EOF aborts before writes with nonzero status.
        let eof = Temp::new();
        let team = eof.project_dir("team");
        assert!(
            eof.init_project(&team, &["--tools", "claude"])
                .status
                .success()
        );
        let config = team.join("openspec/config.yaml");
        fs::write(&config, "schema: spec-driven\n").unwrap();
        let before = fs::read_to_string(&config).unwrap();
        let out = eof.pty(&team, &["compat", "openspec", "update"], "");
        let output = combined_pty(&out);
        assert!(!out.status.success(), "{output}");
        assert!(output.contains("Closed stdin"), "{output}");
        assert_eq!(fs::read_to_string(&config).unwrap(), before);

        // Switch (2) moves the project to global and returns.
        let switch = Temp::new();
        let team = switch.project_dir("team");
        assert!(
            switch
                .init_project(&team, &["--tools", "claude"])
                .status
                .success()
        );
        let config = team.join("openspec/config.yaml");
        fs::write(&config, "schema: spec-driven\n").unwrap();
        let out = switch.pty(&team, &["compat", "openspec", "update"], "2\n");
        let output = combined_pty(&out);
        assert!(out.status.success(), "{output}");
        assert!(
            switch.canonical_skill("openspec-propose").is_file(),
            "{output}"
        );
        assert!(!team.join(".agents/skills").exists());
        assert!(fs::read_dir(&team).unwrap().count() == 1);
    } else {
        eprintln!(
            "SKIP update_switch_preview_save_prompt_and_force_omission PTY cases: script unavailable"
        );
    }
}

#[test]
fn update_global_project_branch_and_stale_hint() {
    let temp = Temp::new();
    let uses_global = temp.project_dir("global");
    assert!(
        temp.run_in(
            &uses_global,
            &["compat", "openspec", "init", "--tools", "claude"]
        )
        .status
        .success()
    );
    // Project keeps its own skills; stale global prints hint only in real runs.
    let team = temp.project_dir("team");
    let init = temp.init_project(&team, &["--tools", "claude"]);
    assert!(init.status.success());
    let global_proposal = temp.canonical_skill("openspec-propose");
    let original = fs::read_to_string(&global_proposal).unwrap();
    let stale_text = format!("{original}\nstale\n");
    fs::write(&global_proposal, &stale_text).unwrap();
    let stale_hash =
        global_skills::skill_folder_hash(&[("SKILL.md".to_owned(), stale_text.clone())]);
    let mut lock: serde_json::Value =
        serde_json::from_str(&fs::read_to_string(temp.lock_path()).unwrap()).unwrap();
    lock["skills"]["openspec-propose"]["skillFolderHash"] = serde_json::Value::String(stale_hash);
    fs::write(temp.lock_path(), serde_json::to_string(&lock).unwrap()).unwrap();
    let lock_before = fs::read_to_string(temp.lock_path()).unwrap();
    let plan = temp.run_in(
        &team,
        &["compat", "openspec", "update", "--dry-run", "--json"],
    );
    assert!(plan.status.success(), "{}{}", text(&plan), stderr(&plan));
    let value = json(&plan);
    assert!(value.get("globalSkills").is_none());
    assert!(value["notes"].as_array().unwrap().is_empty());
    let real = temp.run_in(&team, &["compat", "openspec", "update"]);
    assert!(real.status.success(), "{}{}", text(&real), stderr(&real));
    assert!(text(&real).contains(
        "Global skills are out of date. Run openspec update outside this project to update them."
    ));
    assert_eq!(fs::read_to_string(&global_proposal).unwrap(), stale_text);
    assert_eq!(fs::read_to_string(temp.lock_path()).unwrap(), lock_before);
    assert!(!text(&real).contains("skills for this machine in ~/.agents/skills"));
    // Refresh global where it is used clears the hint.
    assert!(
        temp.run_in(&uses_global, &["compat", "openspec", "update"])
            .status
            .success()
    );
    let again = temp.run_in(&team, &["compat", "openspec", "update"]);
    assert!(!text(&again).contains("Global skills are out of date."));
}

#[test]
fn update_combined_failure_model_and_channels() {
    // Project success + global refresh error -> stderr IntegrationError wrapped.
    let temp = Temp::new();
    assert!(
        temp.run(&["compat", "openspec", "init", "--tools", "claude"])
            .status
            .success()
    );
    let lock = temp.lock_path();
    fs::remove_file(&lock).unwrap();
    fs::create_dir_all(&lock).unwrap();
    let out = temp.run(&["compat", "openspec", "update", "--force"]);
    assert_eq!(out.status.code(), Some(1));
    assert!(
        stderr(&out).contains("Could not update the skills for this machine: "),
        "{}",
        stderr(&out)
    );
    assert!(stderr(&out).contains(&lock.display().to_string()));
    fs::remove_dir_all(&lock).unwrap();

    // Project failure + global success keeps the project failure as an Ok
    // outcome line with exit 1 and still refreshes the machine skills.
    let temp = Temp::new();
    assert!(
        temp.run(&["compat", "openspec", "init", "--tools", "claude"])
            .status
            .success()
    );
    let legacy = temp.project().join("openspec/AGENTS.md");
    fs::write(&legacy, "edited agents\n").unwrap();
    let openspec_dir = temp.project().join("openspec");
    fs::set_permissions(&openspec_dir, fs::Permissions::from_mode(0o500)).unwrap();
    let out = temp.run(&["compat", "openspec", "update", "--force"]);
    fs::set_permissions(&openspec_dir, fs::Permissions::from_mode(0o755)).unwrap();
    assert!(legacy.exists());
    assert_eq!(out.status.code(), Some(1), "{}{}", text(&out), stderr(&out));
    let stdout = text(&out);
    assert!(stdout.contains("✗ Failed: openspec ("), "{stdout}");
    assert!(
        stdout.contains("✓ Updated the 7 skills for this machine in ~/.agents/skills (v2.4.1)"),
        "{stdout}"
    );
    // Cleanup succeeds after permissions are restored.
    let fixed = temp.run(&["compat", "openspec", "update", "--force"]);
    assert!(fixed.status.success(), "{}{}", text(&fixed), stderr(&fixed));
    assert!(!legacy.exists());

    // Both fail using a real failed tool display name: the joined message
    // lands on stderr with exit 1.
    let temp = Temp::new();
    assert!(
        temp.run(&["compat", "openspec", "init", "--tools", "claude"])
            .status
            .success()
    );
    let outside = temp.root.join("outside-agents");
    fs::create_dir_all(&outside).unwrap();
    symlink(&outside, temp.project().join(".agents")).unwrap();
    let legacy = temp.project().join(".codex/prompts/openspec-proposal.md");
    fs::create_dir_all(legacy.parent().unwrap()).unwrap();
    fs::write(&legacy, fixture("i15-released-command.md")).unwrap();
    let lock = temp.lock_path();
    fs::remove_file(&lock).unwrap();
    fs::create_dir_all(&lock).unwrap();
    let out = temp.run(&["compat", "openspec", "update", "--force"]);
    assert_eq!(out.status.code(), Some(1), "{}{}", text(&out), stderr(&out));
    let error = stderr(&out);
    assert_eq!(text(&out), "", "{}{}", text(&out), error);
    assert_eq!(
        error,
        format!(
            "✖ Error: OpenSpec update failed for: Codex\nCould not update the skills for this machine: {}: Is a directory (os error 21)\n",
            lock.display()
        )
    );
    fs::remove_dir_all(&lock).unwrap();
}

#[test]
fn dry_run_global_failure_records_failure_and_exits_zero() {
    // An unreadable existing skill folder makes change scanning fail only in dry runs.
    if unsafe { libc_geteuid() } == 0 {
        return;
    }
    let temp = Temp::new();
    assert!(
        temp.run(&["compat", "openspec", "init", "--tools", "claude"])
            .status
            .success()
    );
    let folder = temp.canonical().join("openspec-propose");
    fs::set_permissions(&folder, fs::Permissions::from_mode(0o000)).unwrap();
    let out = temp.run(&["compat", "openspec", "update", "--dry-run", "--json"]);
    fs::set_permissions(&folder, fs::Permissions::from_mode(0o755)).unwrap();
    assert!(out.status.success(), "{}{}", text(&out), stderr(&out));
    let value = json(&out);
    assert!(
        value["failures"].as_array().unwrap().iter().any(|failure| {
            failure["tool"] == "global-skills"
                && failure["error"]
                    .as_str()
                    .unwrap()
                    .starts_with("Could not update the skills for this machine:")
        }),
        "{value}"
    );
}

#[test]
fn move_removes_former_root_commands_and_skill_folders() {
    let temp = Temp::new();
    assert!(
        temp.init_project(
            temp.project(),
            &["--tools", "devin,antigravity,cursor,codex"]
        )
        .status
        .success()
    );
    let current = integrations::adapters::current_commands();
    let devin_generated = current
        .get("devin")
        .and_then(|paths| paths.get(".devin/workflows/opsx-propose.md"))
        .expect("devin generated command")
        .clone();
    let antigravity_generated = current
        .get("antigravity")
        .and_then(|paths| paths.get(".agents/workflows/opsx-propose.md"))
        .expect("antigravity generated command")
        .clone();
    let devin_former = temp.project().join(".windsurf/workflows/opsx-propose.md");
    let antigravity_former = temp.project().join(".agent/workflows/opsx-propose.md");
    for (path, content) in [
        (&devin_former, devin_generated.as_str()),
        (&antigravity_former, antigravity_generated.as_str()),
    ] {
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, content).unwrap();
    }
    let former_skill_files = [
        temp.project()
            .join(".agent/skills/openspec-propose/SKILL.md"),
        temp.project()
            .join(".cursor/skills/openspec-propose/SKILL.md"),
        temp.project()
            .join(".codex/skills/openspec-propose/SKILL.md"),
    ];
    for path in &former_skill_files {
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, "legacy skill copy\n").unwrap();
    }
    let out = temp.run(&["compat", "openspec", "init", "--scope", "global"]);
    assert!(out.status.success(), "{}{}", text(&out), stderr(&out));
    assert!(temp.canonical_skill("openspec-propose").is_file());
    for path in [
        &devin_former,
        &antigravity_former,
        &former_skill_files[0],
        &former_skill_files[1],
        &former_skill_files[2],
    ] {
        assert!(!path.exists(), "former file left: {}", path.display());
    }
    for dir in [
        ".windsurf/workflows",
        ".windsurf",
        ".agent/workflows",
        ".agent/skills",
        ".agent",
        ".cursor/skills",
        ".cursor",
        ".codex/skills",
        ".codex",
    ] {
        assert!(
            !temp.project().join(dir).exists(),
            "former directory left: {dir}"
        );
    }
    let mut entries: Vec<String> = fs::read_dir(temp.project())
        .unwrap()
        .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    entries.sort();
    assert_eq!(entries, vec!["openspec".to_owned()]);
}

#[test]
fn move_refuses_edited_former_root_command_before_mutation() {
    let temp = Temp::new();
    assert!(
        temp.init_project(temp.project(), &["--tools", "devin,antigravity"])
            .status
            .success()
    );
    let devin_former = temp.project().join(".windsurf/workflows/opsx-propose.md");
    let antigravity_former = temp.project().join(".agent/workflows/opsx-propose.md");
    for (path, content) in [
        (&devin_former, "hand-edited devin\n"),
        (&antigravity_former, "hand-edited antigravity\n"),
    ] {
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, content).unwrap();
    }
    let snapshot = file_snapshot(temp.project());
    let out = temp.run(&["compat", "openspec", "init", "--scope", "global"]);
    assert_eq!(out.status.code(), Some(1), "{}{}", text(&out), stderr(&out));
    let error = stderr(&out);
    assert!(
        error.contains("These files have your own changes, so the project keeps its copy: .windsurf/workflows/opsx-propose.md, .agent/workflows/opsx-propose.md. Nothing was removed. Delete them, or move your changes to a skill under another name, then run this again.")
            || error.contains("These files have your own changes, so the project keeps its copy: .agent/workflows/opsx-propose.md, .windsurf/workflows/opsx-propose.md. Nothing was removed. Delete them, or move your changes to a skill under another name, then run this again."),
        "{error}"
    );
    assert!(devin_former.is_file());
    assert!(antigravity_former.is_file());
    assert!(!temp.canonical().exists());
    assert_eq!(file_snapshot(temp.project()), snapshot);
}

#[test]
fn move_profile_migration_scans_former_skill_folders_and_keeps_core_default() {
    // Former-own cursor skill alone migrates a custom profile and installs
    // propose + router globally instead of the default core set.
    let temp = Temp::new();
    let cursor_skill = temp
        .project()
        .join(".cursor/skills/openspec-propose/SKILL.md");
    fs::create_dir_all(cursor_skill.parent().unwrap()).unwrap();
    fs::write(&cursor_skill, "legacy cursor skill\n").unwrap();
    let out = temp.run(&["compat", "openspec", "init", "--scope", "global"]);
    assert!(out.status.success(), "{}{}", text(&out), stderr(&out));
    let global_config: serde_json::Value =
        serde_json::from_str(&fs::read_to_string(temp.config_path()).unwrap()).unwrap();
    assert_eq!(global_config["profile"], "custom");
    assert_eq!(global_config["workflows"], serde_json::json!(["propose"]));
    assert!(temp.canonical_skill("openspec-propose").is_file());
    assert!(temp.canonical_skill("openspec").is_file());
    assert!(!temp.canonical().join("openspec-explore").exists());
    let output = text(&out);
    assert!(
        output.contains("Migrated: custom profile with 1 workflows"),
        "{output}"
    );
    assert!(
        output.contains("2 skills in ~/.agents/skills/ for every project on this machine"),
        "{output}"
    );
    assert!(!cursor_skill.exists());
    assert!(!temp.project().join(".cursor").exists());
    assert_eq!(
        fs::read_dir(temp.project())
            .unwrap()
            .map(|entry| entry.unwrap().file_name())
            .collect::<Vec<_>>(),
        vec![std::ffi::OsString::from("openspec")]
    );

    // A normal core project move keeps the core/default behavior unchanged.
    let temp = Temp::new();
    assert!(
        temp.init_project(temp.project(), &["--tools", "claude"])
            .status
            .success()
    );
    let out = temp.run(&["compat", "openspec", "init", "--scope", "global"]);
    assert!(out.status.success(), "{}{}", text(&out), stderr(&out));
    let global_config: serde_json::Value =
        serde_json::from_str(&fs::read_to_string(temp.config_path()).unwrap()).unwrap();
    assert_eq!(global_config["profile"], "core");
    assert_eq!(
        global_config["workflows"],
        serde_json::json!(["propose", "explore", "apply", "update", "sync", "archive"])
    );
    assert_eq!(fs::read_dir(temp.canonical()).unwrap().count(), 7);
    assert!(temp.canonical_skill("openspec-propose").is_file());
    assert!(temp.canonical_skill("openspec-explore").is_file());
    assert!(!temp.project().join(".agents").exists());
    assert!(!temp.project().join(".claude").exists());
}

#[test]
fn update_legacy_upgrade_failure_surfaces_instead_of_up_to_date() {
    let seed_failure = |temp: &Temp| {
        assert!(
            temp.init_project(temp.project(), &["--tools", "claude"])
                .status
                .success()
        );
        let shared = temp.project().join(".agents/skills/openspec-propose");
        let backup = temp.project().join(".backup/openspec-propose");
        fs::create_dir_all(backup.parent().unwrap()).unwrap();
        fs::rename(&shared, &backup).unwrap();
        symlink(&backup, &shared).unwrap();
        let legacy = temp.project().join(".cursor/commands/openspec-proposal.md");
        fs::create_dir_all(legacy.parent().unwrap()).unwrap();
        fs::write(&legacy, fixture("i15-released-command.md")).unwrap();
        legacy
    };

    // Noninteractive released-only auto-clean failure.
    let temp = Temp::new();
    let legacy = seed_failure(&temp);
    let out = temp.run(&["compat", "openspec", "update"]);
    assert_eq!(out.status.code(), Some(1), "{}{}", text(&out), stderr(&out));
    let output = text(&out);
    assert!(output.contains("✗ Failed: Cursor ("), "{output}");
    assert!(
        output.contains("Refusing to refresh a symlinked managed skill folder"),
        "{output}"
    );
    assert!(!output.contains("up to date"), "{output}");
    assert!(legacy.is_file(), "failed auto-clean must keep legacy files");
    assert!(!output.contains("unchanged file"), "{output}");

    // Interactive approved cleanup failure.
    if support::script_available() {
        let temp = Temp::new();
        let legacy = seed_failure(&temp);
        let out = temp.pty(temp.project(), &["compat", "openspec", "update"], "y\n\n");
        let output = combined_pty(&out);
        assert!(!out.status.success(), "{output}");
        assert!(output.contains("✗ Failed: Cursor ("), "{output}");
        assert!(
            output.contains("Refusing to refresh a symlinked managed skill folder"),
            "{output}"
        );
        assert!(!output.contains("up to date"), "{output}");
        assert!(
            legacy.is_file(),
            "failed approved cleanup keeps legacy files"
        );
    } else {
        eprintln!("SKIP update_legacy_upgrade_failure_surfaces_instead_of_up_to_date PTY case");
    }
}

#[test]
fn project_cleanup_summary_formats_removed_directory_and_omits_files() {
    let temp = Temp::new();
    fs::create_dir_all(temp.project().join("openspec")).unwrap();
    fs::write(
        temp.project().join("openspec/config.yaml"),
        "schema: spec-driven\n",
    )
    .unwrap();
    let dir = temp.project().join(".claude/commands/openspec");
    fs::create_dir_all(&dir).unwrap();
    fs::write(
        dir.join("proposal.md"),
        "<!-- OPENSPEC:START -->\nold\n<!-- OPENSPEC:END -->\n",
    )
    .unwrap();
    fs::write(
        temp.project().join("CLAUDE.md"),
        fixture("i15-released-claude-block.md"),
    )
    .unwrap();
    let out = temp.run(&["compat", "openspec", "update", "--force"]);
    assert!(out.status.success(), "{}{}", text(&out), stderr(&out));
    let output = text(&out);
    assert!(output.contains("Cleaned up legacy files:"), "{output}");
    assert!(
        output.contains("  ✓ Removed .claude/commands/openspec/ (replaced by OpenSpec skills)"),
        "{output}"
    );
    assert!(
        !output.contains("✓ Removed .claude/commands/openspec/proposal.md"),
        "{output}"
    );
    assert!(
        output.contains("  ✓ Removed OpenSpec markers from CLAUDE.md"),
        "{output}"
    );
    assert!(!dir.exists());
}

#[test]
fn configured_codex_inferred_override_requires_codex_selection() {
    let temp = Temp::new();
    assert!(
        temp.init_project(temp.project(), &["--tools", "codex"])
            .status
            .success()
    );
    let legacy = temp.project().join(".cursor/commands/openspec-proposal.md");
    fs::create_dir_all(legacy.parent().unwrap()).unwrap();
    fs::write(&legacy, fixture("i15-released-command.md")).unwrap();
    let prompts = temp.home().join(".codex/prompts");
    fs::create_dir_all(&prompts).unwrap();
    let prompt = prompts.join("opsx-propose.md");
    fs::write(&prompt, released_prompt("opsx-propose.md")).unwrap();
    let out = temp.run(&["compat", "openspec", "update"]);
    assert!(out.status.success(), "{}{}", text(&out), stderr(&out));
    let output = text(&out);
    assert!(!output.contains("Updating 1 tool(s): codex"), "{output}");
    assert!(!output.contains("✓ Updated: Codex"), "{output}");
    assert!(
        output.contains("No additional refresh needed after legacy migration."),
        "{output}"
    );
    assert!(
        temp.project()
            .join(".agents/skills/openspec-explore/SKILL.md")
            .is_file()
    );
    assert!(!legacy.exists(), "released cursor legacy file auto-cleaned");
    assert!(prompt.is_file(), "home prompt preserved noninteractively");
}

#[test]
fn tools_alias_windsurf_resolves_to_devin() {
    let temp = Temp::new();
    let out = temp.run(&[
        "compat", "openspec", "init", "--scope", "project", "--tools", "windsurf",
    ]);
    assert!(out.status.success(), "{}{}", text(&out), stderr(&out));
    assert!(
        temp.project()
            .join(".devin/skills/openspec-propose/SKILL.md")
            .is_file()
    );
    let marker =
        fs::read_to_string(temp.project().join(".agents/skills/.openspec-target")).unwrap();
    assert!(marker.contains("devin own-files"), "{marker}");
    assert!(!marker.contains("windsurf"), "{marker}");
}

unsafe fn libc_geteuid() -> u32 {
    unsafe extern "C" {
        fn geteuid() -> u32;
    }
    unsafe { geteuid() }
}

#[test]
fn global_codex_prompts_init_deferred_cleanup_and_global_skip() {
    let temp = Temp::new();
    let prompts = temp.home().join(".codex/prompts");
    fs::create_dir_all(&prompts).unwrap();
    let apply = prompts.join("opsx-apply.md");
    let onboard = prompts.join("opsx-onboard.md");
    fs::write(&apply, released_prompt("opsx-apply.md")).unwrap();
    fs::write(&onboard, released_prompt("opsx-onboard.md")).unwrap();
    let out = temp.init_project(temp.project(), &["--tools", "codex"]);
    assert!(out.status.success(), "{}{}", text(&out), stderr(&out));
    assert!(!apply.exists(), "core codex install replaces apply prompt");
    assert!(
        onboard.exists(),
        "onboard workflow not installed is preserved"
    );
    let output = text(&out);
    assert!(
        output.contains(&format!(
            "  ✓ Removed {} (replaced by Codex skills)",
            apply.display()
        )),
        "{output}"
    );
    assert!(
        output.contains("Preserved deferred global prompts without replacement skills:"),
        "{output}"
    );
    assert!(
        output.contains(&format!("  - codex: {}", onboard.display())),
        "{output}"
    );

    // Generic agents target does not count as codex: prompt preserved.
    let temp = Temp::new();
    let prompts = temp.home().join(".codex/prompts");
    fs::create_dir_all(&prompts).unwrap();
    let apply = prompts.join("opsx-apply.md");
    fs::write(&apply, released_prompt("opsx-apply.md")).unwrap();
    let out = temp.init_project(temp.project(), &["--tools", "agents"]);
    assert!(out.status.success(), "{}{}", text(&out), stderr(&out));
    assert!(apply.exists());
    assert_eq!(
        fs::read_to_string(temp.project().join(".agents/skills/.openspec-target")).unwrap(),
        "agents\n"
    );

    // .codex/skills alone is not a replacement without codex listed.
    let temp = Temp::new();
    let prompts = temp.home().join(".codex/prompts");
    fs::create_dir_all(&prompts).unwrap();
    let apply = prompts.join("opsx-apply.md");
    fs::write(&apply, released_prompt("opsx-apply.md")).unwrap();
    fs::create_dir_all(temp.project().join(".codex/skills/openspec-apply-change")).unwrap();
    fs::write(
        temp.project()
            .join(".codex/skills/openspec-apply-change/SKILL.md"),
        "legacy",
    )
    .unwrap();
    let out = temp.init_project(temp.project(), &["--tools", "claude"]);
    assert!(out.status.success(), "{}{}", text(&out), stderr(&out));
    assert!(apply.exists());

    // Global scope init leaves released/edited home prompts untouched.
    let temp = Temp::new();
    let prompts = temp.home().join(".codex/prompts");
    fs::create_dir_all(&prompts).unwrap();
    let apply = prompts.join("opsx-apply.md");
    let edited = prompts.join("opsx-explore.md");
    fs::write(&apply, released_prompt("opsx-apply.md")).unwrap();
    fs::write(&edited, "edited").unwrap();
    let out = temp.run(&[
        "compat", "openspec", "init", "--scope", "global", "--tools", "claude",
    ]);
    assert!(out.status.success(), "{}{}", text(&out), stderr(&out));
    assert!(apply.exists());
    assert!(edited.exists());
    assert!(!text(&out).contains("Deferred global prompts cleanup"));
}

#[test]
fn init_deferred_summary_precedes_interactive_picker() {
    if !support::script_available() {
        eprintln!("SKIP init_deferred_summary_precedes_interactive_picker: script unavailable");
        return;
    }
    let temp = Temp::new();
    let prompts = temp.home().join(".codex/prompts");
    fs::create_dir_all(&prompts).unwrap();
    let apply = prompts.join("opsx-apply.md");
    fs::write(&apply, released_prompt("opsx-apply.md")).unwrap();
    fs::create_dir_all(temp.project().join(".claude")).unwrap();
    let mut builder = support::Pty::new(env!("CARGO_BIN_EXE_pro5"))
        .args(["compat", "openspec", "init"])
        .current_dir(temp.project())
        .input("\n\n")
        .env("OPENSPEC_SKILLS_SCOPE", "project")
        .env_remove("CI")
        .env_remove("OPEN_SPEC_INTERACTIVE");
    for (key, value) in temp.base_env(true) {
        builder = builder.env(key, value);
    }
    let out = builder.run();
    let output = combined_pty(&out);
    assert!(out.status.success(), "{output}");
    let deferred_at = output
        .find("Deferred global prompts cleanup")
        .unwrap_or_else(|| panic!("{output}"));
    let picker_at = output
        .find("Select tools to set up")
        .unwrap_or_else(|| panic!("{output}"));
    assert!(deferred_at < picker_at, "{output}");
    assert!(output.contains(
        "These global prompts will only be removed after matching replacement skills are installed."
    ));
    assert!(output.contains(&format!("codex: {}", apply.display())));
}

#[test]
fn update_global_prompt_cleanup_force_inferred_blocked_and_edited() {
    // Force update with a released global prompt and no configured tools
    // infers codex workflows, installs shared skills, removes the prompt.
    let temp = Temp::new();
    fs::create_dir_all(temp.project().join("openspec")).unwrap();
    fs::write(
        temp.project().join("openspec/config.yaml"),
        "schema: spec-driven\n",
    )
    .unwrap();
    let prompts = temp.home().join(".codex/prompts");
    fs::create_dir_all(&prompts).unwrap();
    let new_prompt = prompts.join("opsx-new.md");
    fs::write(&new_prompt, released_prompt("opsx-new.md")).unwrap();
    let out = temp.run(&["compat", "openspec", "update", "--force"]);
    assert!(out.status.success(), "{}{}", text(&out), stderr(&out));
    assert!(!new_prompt.exists());
    let shared = temp.project().join(".agents/skills");
    assert!(shared.join("openspec-new-change/SKILL.md").is_file());
    assert!(shared.join("openspec/SKILL.md").is_file());
    assert!(!shared.join("openspec-propose/SKILL.md").exists());
    let output = text(&out);
    assert!(
        output.contains("Tools detected from legacy artifacts:"),
        "{output}"
    );
    assert!(output.contains("Setting up skills for: codex"), "{output}");
    assert!(output.contains("Getting started:"), "{output}");
    assert!(output.contains("$openspec-new-change"), "{output}");
    assert!(
        output.contains("Learn more: https://github.com/Fission-AI/OpenSpec"),
        "{output}"
    );

    // Configured codex lacking the workflow preserves the prompt as blocked.
    let temp = Temp::new();
    let init = temp.init_project(temp.project(), &["--tools", "codex"]);
    assert!(init.status.success());
    temp.global_config("{\"featureFlags\":{},\"profile\":\"custom\",\"workflows\":[\"propose\"]}");
    fs::write(
        temp.project().join("openspec/config.yaml"),
        "schema: spec-driven\nskillsScope: project\n",
    )
    .unwrap();
    let prompts = temp.home().join(".codex/prompts");
    fs::create_dir_all(&prompts).unwrap();
    let apply = prompts.join("opsx-apply.md");
    fs::write(&apply, released_prompt("opsx-apply.md")).unwrap();
    let out = temp.run(&["compat", "openspec", "update", "--force"]);
    assert!(out.status.success(), "{}{}", text(&out), stderr(&out));
    assert!(apply.exists());
    assert!(text(&out).contains("Preserved deferred global prompts without replacement skills:"));
    assert!(text(&out).contains(&format!("  - codex: {}", apply.display())));

    // Edited prompt is reported once per run under --force even with no released prompt.
    let temp = Temp::new();
    let init = temp.init_project(temp.project(), &["--tools", "claude"]);
    assert!(init.status.success());
    let prompts = temp.home().join(".codex/prompts");
    fs::create_dir_all(&prompts).unwrap();
    let edited = prompts.join("opsx-apply.md");
    fs::write(
        &edited,
        format!("{}\nmy edit\n", released_prompt("opsx-apply.md")),
    )
    .unwrap();
    let out = temp.run(&["compat", "openspec", "update", "--force"]);
    assert!(out.status.success(), "{}{}", text(&out), stderr(&out));
    let output = text(&out);
    assert!(output.contains("Kept 1 prompt file in your home folder that differs from what OpenSpec generated (likely edited):"), "{output}");
    assert!(
        output.contains(&format!("  {}", edited.display())),
        "{output}"
    );
    assert!(
        output.contains("Move anything worth keeping into the skill, then delete by hand."),
        "{output}"
    );
    assert_eq!(
        output
            .matches("Kept 1 prompt file in your home folder")
            .count(),
        1,
        "{output}"
    );
    assert!(edited.exists());
    let plain = temp.run(&["compat", "openspec", "update"]);
    assert!(plain.status.success());
    assert!(!text(&plain).contains("prompt file in your home folder"));

    // Two edited prompts use plural wording.
    let plural = prompts.join("opsx-explore.md");
    fs::write(&plural, "edited explore").unwrap();
    let out = temp.run(&["compat", "openspec", "update", "--force"]);
    assert!(text(&out).contains("Kept 2 prompt files in your home folder that differ from what OpenSpec generated (likely edited):"));
}

#[test]
fn update_noninteractive_preserves_home_prompts_and_auto_cleans_released_project() {
    let temp = Temp::new();
    let init = temp.init_project(temp.project(), &["--tools", "claude"]);
    assert!(init.status.success());
    // Released project legacy file and a released home prompt.
    let project_file = temp.project().join(".cursor/commands/openspec-proposal.md");
    fs::create_dir_all(project_file.parent().unwrap()).unwrap();
    fs::write(&project_file, fixture("i15-released-command.md")).unwrap();
    let prompts = temp.home().join(".codex/prompts");
    fs::create_dir_all(&prompts).unwrap();
    let apply = prompts.join("opsx-apply.md");
    fs::write(&apply, released_prompt("opsx-apply.md")).unwrap();
    let plan = temp.run(&["compat", "openspec", "update", "--dry-run", "--json"]);
    let value = json(&plan);
    assert_eq!(value["asks"], true, "{value}");
    assert!(
        value["changes"]
            .as_array()
            .unwrap()
            .iter()
            .any(|change| change["path"] == ".cursor/commands/openspec-proposal.md"),
        "{value}"
    );
    let out = temp.run(&["compat", "openspec", "update"]);
    assert!(out.status.success(), "{}{}", text(&out), stderr(&out));
    assert!(
        !project_file.exists(),
        "released project removal auto-cleans"
    );
    assert!(apply.exists(), "home prompt preserved noninteractively");
    assert!(text(&out).contains(
        "Left 1 OpenSpec prompt file(s) in your home folder: other projects may still use them. Run \"openspec update --force\" to remove them."
    ));

    // Home prompt alone noninteractive: warning + no cleanup.
    let temp = Temp::new();
    assert!(
        temp.init_project(temp.project(), &["--tools", "claude"])
            .status
            .success()
    );
    let prompts = temp.home().join(".codex/prompts");
    fs::create_dir_all(&prompts).unwrap();
    let apply = prompts.join("opsx-apply.md");
    fs::write(&apply, released_prompt("opsx-apply.md")).unwrap();
    let out = temp.run(&["compat", "openspec", "update"]);
    assert!(out.status.success());
    assert!(apply.exists());
    assert!(
        text(&out)
            .contains("⚠ Run with --force to auto-cleanup legacy files, or run interactively.")
    );
}

#[test]
fn update_root_marker_config_and_agents_presence_ask_predicates() {
    // Released CLAUDE.md marker block auto-cleans with asks false.
    let temp = Temp::new();
    assert!(
        temp.init_project(temp.project(), &["--tools", "claude"])
            .status
            .success()
    );
    fs::write(
        temp.project().join("CLAUDE.md"),
        fixture("i15-released-claude-block.md"),
    )
    .unwrap();
    let plan = temp.run(&["compat", "openspec", "update", "--dry-run", "--json"]);
    let value = json(&plan);
    assert_eq!(value["asks"], false, "{value}");
    let out = temp.run(&["compat", "openspec", "update"]);
    assert!(out.status.success(), "{}{}", text(&out), stderr(&out));
    let content = fs::read_to_string(temp.project().join("CLAUDE.md")).unwrap();
    assert!(!content.contains("<!-- OPENSPEC:START -->"), "{content}");

    // Edited root marker block requires consent; force strips markers.
    let temp = Temp::new();
    assert!(
        temp.init_project(temp.project(), &["--tools", "claude"])
            .status
            .success()
    );
    let file = temp.project().join("CLAUDE.md");
    let body = "user\n<!-- OPENSPEC:START -->\nmanaged\n<!-- OPENSPEC:END -->\n";
    fs::write(&file, body).unwrap();
    let plan = temp.run(&["compat", "openspec", "update", "--dry-run", "--json"]);
    assert_eq!(json(&plan)["asks"], true);
    let out = temp.run(&["compat", "openspec", "update"]);
    assert!(out.status.success());
    assert_eq!(fs::read_to_string(&file).unwrap(), body);
    assert!(
        text(&out)
            .contains("⚠ Run with --force to auto-cleanup legacy files, or run interactively.")
    );
    let out = temp.run(&["compat", "openspec", "update", "--force"]);
    assert!(out.status.success());
    assert_eq!(fs::read_to_string(&file).unwrap(), "user\n");

    // openspec/AGENTS.md presence needs consent; force deletes it.
    let temp = Temp::new();
    assert!(
        temp.init_project(temp.project(), &["--tools", "claude"])
            .status
            .success()
    );
    let agents = temp.project().join("openspec/AGENTS.md");
    fs::write(&agents, "edited agents\n").unwrap();
    let plan = temp.run(&["compat", "openspec", "update", "--dry-run", "--json"]);
    assert_eq!(json(&plan)["asks"], true);
    let out = temp.run(&["compat", "openspec", "update"]);
    assert!(out.status.success());
    assert!(agents.exists());
    let out = temp.run(&["compat", "openspec", "update", "--force"]);
    assert!(out.status.success());
    assert!(!agents.exists());
}

#[test]
fn strict_removal_lock_failures_and_stuck_removal_message() {
    // Removal-only refresh with a corrupt lock surfaces the strict diagnostic.
    let temp = Temp::new();
    assert!(
        temp.run(&["compat", "openspec", "init", "--tools", "claude"])
            .status
            .success()
    );
    temp.global_config("{\"featureFlags\":{},\"profile\":\"custom\",\"workflows\":[]}");
    fs::write(temp.lock_path(), "not json").unwrap();
    let out = temp.run(&["compat", "openspec", "update"]);
    assert_eq!(out.status.code(), Some(1));
    let error = stderr(&out);
    assert!(
        error.starts_with("✖ Error: Could not update the skills for this machine: Invalid "),
        "{error}"
    );
    assert!(
        error.contains(&temp.lock_path().display().to_string()),
        "{error}"
    );

    // Install+remove with a corrupt lock: recordGlobalSkills starts fresh first.
    let temp = Temp::new();
    temp.global_config(
        "{\"featureFlags\":{},\"profile\":\"custom\",\"workflows\":[\"propose\",\"explore\",\"apply\",\"update\",\"sync\",\"archive\",\"onboard\"]}",
    );
    assert!(
        temp.run(&["compat", "openspec", "init", "--tools", "claude"])
            .status
            .success()
    );
    fs::write(temp.lock_path(), "not json").unwrap();
    // Change workflows to an overlapping set that needs at least one skill added.
    temp.global_config(
        "{\"featureFlags\":{},\"profile\":\"custom\",\"workflows\":[\"propose\",\"explore\",\"apply\",\"update\",\"sync\",\"archive\",\"verify\"]}",
    );
    let out = temp.run(&["compat", "openspec", "update", "--force"]);
    assert!(out.status.success(), "{}{}", text(&out), stderr(&out));
    let lock: serde_json::Value =
        serde_json::from_str(&fs::read_to_string(temp.lock_path()).unwrap()).unwrap();
    assert!(lock["skills"]["openspec-verify-change"].is_object());
    assert!(lock["skills"].get("openspec-onboard").is_none());

    // Per-skill lock write failure wraps Failed to remove <name>.
    let temp = Temp::new();
    temp.global_config(
        "{\"featureFlags\":{},\"profile\":\"custom\",\"workflows\":[\"propose\",\"explore\",\"apply\",\"update\",\"sync\",\"archive\",\"onboard\"]}",
    );
    assert!(
        temp.run(&["compat", "openspec", "init", "--tools", "claude"])
            .status
            .success()
    );
    temp.global_config("{\"featureFlags\":{},\"profile\":\"core\"}");
    fs::set_permissions(temp.lock_path(), fs::Permissions::from_mode(0o444)).unwrap();
    let out = temp.run(&["compat", "openspec", "update"]);
    fs::set_permissions(temp.lock_path(), fs::Permissions::from_mode(0o644)).unwrap();
    if unsafe { libc_geteuid() } != 0 {
        assert_eq!(out.status.code(), Some(1), "{}{}", text(&out), stderr(&out));
        assert!(
            stderr(&out).contains("Failed to remove openspec-onboard"),
            "{}",
            stderr(&out)
        );
    }
}

#[test]
fn stuck_tool_copy_reports_hand_removal_paths() {
    if unsafe { libc_geteuid() } == 0 {
        return;
    }
    let temp = Temp::new();
    temp.global_config(
        "{\"featureFlags\":{},\"profile\":\"custom\",\"workflows\":[\"propose\",\"explore\",\"apply\",\"update\",\"sync\",\"archive\",\"onboard\"]}",
    );
    assert!(
        temp.run(&["compat", "openspec", "init", "--tools", "claude"])
            .status
            .success()
    );
    temp.global_config("{\"featureFlags\":{},\"profile\":\"core\"}");
    let stuck = temp.home().join(".claude/skills/openspec-onboard");
    let skill_text = fs::read(temp.canonical_skill("openspec-onboard")).unwrap();
    let _ = fs::remove_file(&stuck);
    fs::create_dir_all(&stuck).unwrap();
    fs::write(stuck.join("SKILL.md"), skill_text).unwrap();
    fs::set_permissions(&stuck, fs::Permissions::from_mode(0o500)).unwrap();
    let out = temp.run(&["compat", "openspec", "update"]);
    fs::set_permissions(&stuck, fs::Permissions::from_mode(0o755)).unwrap();
    assert_eq!(out.status.code(), Some(1), "{}{}", text(&out), stderr(&out));
    let error = format!("{}{}", text(&out), stderr(&out));
    assert!(
        error.contains(&format!("Could not remove {}", stuck.display())),
        "{error}"
    );
    assert!(
        error.contains("Remove it by hand, then run openspec update again."),
        "{error}"
    );
}

#[test]
fn machine_lock_stale_recovery_and_timeout_literal() {
    let temp = Temp::new();
    let lock = temp.home().join("data/openspec/global-skills.lock");
    fs::create_dir_all(&lock).unwrap();
    fs::write(lock.join("pid"), "429496").unwrap();
    let out = temp.run(&["compat", "openspec", "init", "--tools", "claude"]);
    assert!(out.status.success(), "{}{}", text(&out), stderr(&out));
    assert!(!lock.exists(), "held lock always removed");
    assert!(temp.canonical_skill("openspec-propose").is_file());

    // Stale empty-owner lock older than 10 minutes is removed immediately.
    let old_lock = temp.home().join("data/openspec/global-skills.lock");
    fs::create_dir_all(&old_lock).unwrap();
    let pid = old_lock.join("pid");
    fs::write(&pid, "").unwrap();
    let old = SystemTime::now() - Duration::from_secs(11 * 60);
    fs::File::open(&old_lock)
        .expect("open lock dir")
        .set_times(fs::FileTimes::new().set_modified(old))
        .expect("set lock mtime");
    let second = temp.project_dir("second");
    let out = temp.run_in(&second, &["compat", "openspec", "init", "--tools", "codex"]);
    assert!(out.status.success(), "{}{}", text(&out), stderr(&out));
    assert!(!old_lock.exists());
    assert!(
        global_skills::GLOBAL_LOCK_TIMEOUT_PREFIX
            .starts_with("Another openspec run is still changing the skills for this machine.")
    );
    assert!(text(&out).contains("for every project on this machine"));
}

#[test]
fn lock_write_failure_raw_error_keeps_installed_files() {
    if unsafe { libc_geteuid() } == 0 {
        return;
    }
    let temp = Temp::new();
    let lock = temp.lock_path();
    fs::create_dir_all(lock.parent().unwrap()).unwrap();
    fs::write(&lock, "{\"version\":3,\"skills\":{},\"dismissed\":{}}").unwrap();
    fs::set_permissions(&lock, fs::Permissions::from_mode(0o444)).unwrap();
    let out = temp.run(&["compat", "openspec", "init", "--tools", "claude"]);
    fs::set_permissions(&lock, fs::Permissions::from_mode(0o644)).unwrap();
    assert_eq!(out.status.code(), Some(1), "{}{}", text(&out), stderr(&out));
    let error = stderr(&out);
    assert!(error.contains(&lock.display().to_string()), "{error}");
    assert!(
        !error.contains("Skills were installed but the lock file could not be updated"),
        "{error}"
    );
    // Files were installed before the lock failure.
    assert!(temp.canonical_skill("openspec-propose").is_file());
    assert_eq!(
        fs::read_to_string(&lock).unwrap(),
        "{\"version\":3,\"skills\":{},\"dismissed\":{}}"
    );
}

#[test]
fn removal_while_another_agent_still_uses_skill_keeps_canonical_and_lock() {
    let temp = Temp::new();
    temp.global_config(
        "{\"featureFlags\":{},\"profile\":\"custom\",\"workflows\":[\"propose\",\"explore\",\"apply\",\"update\",\"sync\",\"archive\",\"onboard\"]}",
    );
    let out = temp.run(&["compat", "openspec", "init", "--tools", "claude"]);
    assert!(out.status.success(), "{}{}", text(&out), stderr(&out));
    let claude_onboard = temp.home().join(".claude/skills/openspec-onboard");
    assert!(claude_onboard.exists());
    let canonical = temp.canonical().join("openspec-onboard");
    assert!(canonical.is_dir());
    let lock: serde_json::Value =
        serde_json::from_str(&fs::read_to_string(temp.lock_path()).unwrap()).unwrap();
    assert!(lock["skills"]["openspec-onboard"].is_object());

    // A detected agent outside the removal target still uses the skill.
    let other = temp.home().join(".astrbot/data/skills/openspec-onboard");
    fs::create_dir_all(&other).unwrap();
    fs::write(other.join("SKILL.md"), "still used").unwrap();
    let env = HostEnv {
        home: Some(temp.home().to_path_buf()),
        xdg_config_home: Some(temp.config_home()),
        xdg_state_home: Some(temp.home().join("state")),
        ..HostEnv::default()
    };
    global_skills::remove_managed_skills(
        &env,
        &["claude-code".to_owned()],
        &["openspec-onboard".to_owned()],
    )
    .expect("remove target copy");
    assert!(!claude_onboard.exists(), "target link removed");
    assert!(
        canonical.is_dir(),
        "canonical kept while another agent uses it"
    );
    let lock: serde_json::Value =
        serde_json::from_str(&fs::read_to_string(temp.lock_path()).unwrap()).unwrap();
    assert!(
        lock["skills"]["openspec-onboard"].is_object(),
        "lock entry kept while another agent uses it"
    );

    // Once that remaining agent is included in the removal targets, canonical
    // and lock entry are removed too.
    global_skills::remove_managed_skills(
        &env,
        &["claude-code".to_owned(), "astrbot".to_owned()],
        &["openspec-onboard".to_owned()],
    )
    .expect("remove remaining copy");
    assert!(!other.exists(), "target remaining copy removed");
    assert!(!canonical.exists(), "canonical removed once unused");
    let lock: serde_json::Value =
        serde_json::from_str(&fs::read_to_string(temp.lock_path()).unwrap()).unwrap();
    assert!(lock["skills"].get("openspec-onboard").is_none());
}

#[test]
fn describe_removed_skills_singular_plural_and_forms() {
    assert_eq!(global_skills::describe_removed_skills(&[], true), None);
    assert_eq!(
        global_skills::describe_removed_skills(&["openspec-onboard".to_owned()], true).unwrap(),
        "Removed 1 skill your workflow profile doesn't include: openspec-onboard. To keep it, add its workflow with: openspec config profile"
    );
    assert_eq!(
        global_skills::describe_removed_skills(
            &[
                "openspec-onboard".to_owned(),
                "openspec-verify-change".to_owned()
            ],
            false
        )
        .unwrap(),
        "Update will remove 2 skills your workflow profile doesn't include: openspec-onboard, openspec-verify-change. To keep them, add their workflows with: openspec config profile"
    );
}

#[test]
fn global_prompt_allowlist_home_override_and_edited_detection_unit() {
    let temp = Temp::new();
    let prompts = temp.home().join("custom-codex/prompts");
    fs::create_dir_all(&prompts).unwrap();
    fs::write(
        prompts.join("opsx-apply.md"),
        released_prompt("opsx-apply.md"),
    )
    .unwrap();
    fs::write(prompts.join("opsx-explore.md"), "edited").unwrap();
    fs::write(prompts.join("personal.md"), "user").unwrap();
    let outside = temp.root.join("outside-prompt.md");
    fs::write(&outside, released_prompt("opsx-apply.md")).unwrap();
    symlink(&outside, prompts.join("opsx-new.md")).unwrap();
    let env = HostEnv {
        home: Some(temp.home().to_path_buf()),
        codex_home: Some(PathBuf::from("  ")),
        ..HostEnv::default()
    };
    // Blank CODEX_HOME falls back to home/.codex for prompt dir and detection.
    let fallback_dir = integrations::legacy::codex_prompt_dir(&env).unwrap();
    assert_eq!(fallback_dir, temp.home().join(".codex/prompts"));
    fs::create_dir_all(&fallback_dir).unwrap();
    fs::write(
        fallback_dir.join("opsx-apply.md"),
        released_prompt("opsx-apply.md"),
    )
    .unwrap();
    let blank_detected = integrations::legacy::detect_global_prompts(&env);
    assert_eq!(blank_detected.len(), 1);
    assert_eq!(blank_detected[0].managed_file_name, "opsx-apply.md");
    let missing_etc = temp.root.join("missing-etc-codex");
    assert!(global_skills::codex_installed(&env, &missing_etc));
    let blank_agents =
        global_skills::detect_installed_agents_with_codex_etc(&env, temp.project(), &missing_etc);
    assert!(blank_agents.iter().any(|id| id == "codex"));
    fs::remove_file(fallback_dir.join("opsx-apply.md")).unwrap();

    let custom_env = HostEnv {
        home: Some(temp.home().to_path_buf()),
        codex_home: Some(temp.home().join("custom-codex")),
        ..HostEnv::default()
    };
    let prompt_dir = integrations::legacy::codex_prompt_dir(&custom_env).unwrap();
    assert_eq!(prompt_dir, prompts);
    // Relative CODEX_HOME resolves against cwd.
    let relative_env = HostEnv {
        home: Some(temp.home().to_path_buf()),
        codex_home: Some(PathBuf::from("custom-codex")),
        ..HostEnv::default()
    };
    let resolved = integrations::legacy::codex_prompt_dir(&relative_env).unwrap();
    assert_eq!(
        resolved,
        std::env::current_dir()
            .unwrap()
            .join("custom-codex/prompts")
    );
    let detected = integrations::legacy::detect_global_prompts(&HostEnv {
        home: Some(temp.home().to_path_buf()),
        codex_home: Some(temp.home().join("custom-codex")),
        ..HostEnv::default()
    });
    assert_eq!(detected.len(), 1);
    assert_eq!(detected[0].managed_file_name, "opsx-apply.md");
    assert_eq!(detected[0].workflow_ids, vec!["apply".to_owned()]);
    assert_eq!(
        detected[0].replacement_label.as_deref(),
        Some("Codex skills")
    );
    let edited = integrations::legacy::find_edited_global_prompts(&HostEnv {
        home: Some(temp.home().to_path_buf()),
        codex_home: Some(temp.home().join("custom-codex")),
        ..HostEnv::default()
    });
    // Symlink is neither managed nor edited; only the edited regular file reports.
    assert_eq!(
        edited,
        vec![
            prompts
                .join("opsx-explore.md")
                .to_string_lossy()
                .into_owned()
        ]
    );
    assert_eq!(
        integrations::legacy::format_deferred_global_prompt_summary(&detected),
        format!(
            "Deferred global prompts cleanup\nThese global prompts will only be removed after matching replacement skills are installed.\n  • codex: {}",
            prompts.join("opsx-apply.md").display()
        )
    );
}

#[test]
fn symlink_restore_and_user_symlink_replacement_no_follow() {
    let temp = Temp::new();
    assert!(
        temp.run(&["compat", "openspec", "init", "--tools", "claude"])
            .status
            .success()
    );
    let link = temp.home().join(".claude/skills/openspec-propose");
    assert!(
        fs::symlink_metadata(&link)
            .unwrap()
            .file_type()
            .is_symlink()
    );
    fs::remove_file(&link).unwrap();

    let plan = temp.run(&["compat", "openspec", "update", "--dry-run", "--json"]);
    let value = json(&plan);
    assert!(
        value["globalSkills"]["changes"]
            .as_array()
            .unwrap()
            .iter()
            .any(
                |change| change["path"] == "~/.claude/skills/openspec-propose"
                    && change["action"] == "add"
                    && change["edit"] == "clean"
            ),
        "{value}"
    );
    let out = temp.run(&["compat", "openspec", "update"]);
    assert!(out.status.success(), "{}{}", text(&out), stderr(&out));
    let restored = fs::symlink_metadata(&link).unwrap();
    assert!(restored.file_type().is_symlink());
    let target = fs::read_link(&link).unwrap();
    assert!(!target.is_absolute());
    assert!(link.join("SKILL.md").is_file());

    // A user symlink at a tool target is replaced without following it.
    let external = temp.project_dir("external-skill");
    fs::write(external.join("SKILL.md"), "external user data").unwrap();
    fs::remove_file(&link).unwrap();
    symlink(&external, &link).unwrap();
    let out = temp.run(&["compat", "openspec", "update", "--force"]);
    assert!(out.status.success(), "{}{}", text(&out), stderr(&out));
    let rel = fs::symlink_metadata(&link).unwrap();
    assert!(rel.file_type().is_symlink());
    assert_ne!(fs::read_link(&link).unwrap(), external);
    assert_eq!(
        fs::read_to_string(external.join("SKILL.md")).unwrap(),
        "external user data"
    );
    assert!(link.join("SKILL.md").is_file());
}

#[test]
fn interactive_global_edit_confirm_approve_decline_and_eof() {
    if !support::script_available() {
        eprintln!(
            "SKIP interactive_global_edit_confirm_approve_decline_and_eof: script unavailable"
        );
        return;
    }
    let temp = Temp::new();
    assert!(
        temp.run(&["compat", "openspec", "init", "--tools", "claude"])
            .status
            .success()
    );
    let proposal = temp.canonical_skill("openspec-propose");
    let original = fs::read_to_string(&proposal).unwrap();
    let edited = format!("{original}\nmy note\n");
    fs::write(&proposal, &edited).unwrap();

    for input in ["n\n", ""] {
        let out = temp.pty(temp.project(), &["compat", "openspec", "update"], input);
        let output = combined_pty(&out);
        assert!(!out.status.success(), "{output}");
        assert!(
            output.contains("These files are shared across projects. They contain edits or could not be verified:"),
            "{output}"
        );
        assert!(
            output.contains("  update  ~/.agents/skills/openspec-propose/SKILL.md (edited)"),
            "{output}"
        );
        assert!(
            output.contains("Discard these changes and update the global skills?"),
            "{output}"
        );
        assert!(
            output.contains("Global skills were left unchanged."),
            "{output}"
        );
        assert_eq!(fs::read_to_string(&proposal).unwrap(), edited);
    }

    let approved = temp.pty(temp.project(), &["compat", "openspec", "update"], "y\n");
    let output = combined_pty(&approved);
    assert!(approved.status.success(), "{output}");
    assert_eq!(fs::read_to_string(&proposal).unwrap(), original);
}

#[test]
fn global_setup_notes_only_for_universal_installer_agents() {
    let temp = Temp::new();
    let out = temp.run(&["compat", "openspec", "init", "--tools", "atomcode,hermes"]);
    assert!(out.status.success(), "{}{}", text(&out), stderr(&out));
    let stdout = text(&out);
    assert!(stdout.contains("Setup required for AtomCode:"), "{stdout}");
    assert!(
        !stdout.contains("Setup required for Hermes Agent:"),
        "{stdout}"
    );
    assert!(temp.canonical_skill("openspec-propose").is_file());
}

#[test]
fn machine_lock_timeout_literal_matches_pinned_sentence() {
    let temp = Temp::new();
    let lock = temp.home().join("data/openspec/global-skills.lock");
    assert_eq!(
        format!(
            "{}{}",
            global_skills::GLOBAL_LOCK_TIMEOUT_PREFIX,
            lock.display()
        ),
        format!(
            "Another openspec run is still changing the skills for this machine. Run this again when it has finished. If no other run is going, delete {}",
            lock.display()
        )
    );
}

#[test]
fn migrated_tool_roots_follow_before_and_after_generation_timing() {
    // Before-generation .kimi move is planned in dry-run and executed before
    // tool detection/refresh.
    let temp = Temp::new();
    fs::create_dir_all(temp.project().join("openspec")).unwrap();
    fs::write(
        temp.project().join("openspec/config.yaml"),
        "schema: spec-driven\n",
    )
    .unwrap();
    let legacy = temp
        .project()
        .join(".kimi/skills/openspec-propose/SKILL.md");
    fs::create_dir_all(legacy.parent().unwrap()).unwrap();
    fs::write(&legacy, "legacy kimi skill\n").unwrap();
    let plan = temp.run(&["compat", "openspec", "update", "--dry-run", "--json"]);
    assert!(plan.status.success(), "{}{}", text(&plan), stderr(&plan));
    let value = json(&plan);
    let changes = value["changes"].as_array().unwrap();
    assert!(
        changes.iter().any(
            |change| change["path"] == ".kimi/skills/openspec-propose/SKILL.md"
                && change["action"] == "delete"
        ),
        "{value}"
    );
    assert!(
        changes.iter().any(|change| change["path"]
            == ".kimi-code/skills/openspec-propose/SKILL.md"
            && change["action"] == "add"),
        "{value}"
    );
    assert!(legacy.is_file(), "dry run must not move legacy files");

    // After-generation .agent move runs only once the replacement skill exists
    // (antigravity configured), is planned in dry-run, and stays untouched on disk.
    let temp = Temp::new();
    assert!(
        temp.init_project(temp.project(), &["--tools", "antigravity"])
            .status
            .success()
    );
    let destination = temp
        .project()
        .join(".agents/skills/openspec-propose/SKILL.md");
    let source = temp
        .project()
        .join(".agent/skills/openspec-propose/SKILL.md");
    fs::create_dir_all(source.parent().unwrap()).unwrap();
    fs::copy(&destination, &source).unwrap();
    let plan = temp.run(&["compat", "openspec", "update", "--dry-run", "--json"]);
    assert!(plan.status.success(), "{}{}", text(&plan), stderr(&plan));
    let value = json(&plan);
    let changes = value["changes"].as_array().unwrap();
    assert!(
        changes.iter().any(
            |change| change["path"] == ".agent/skills/openspec-propose/SKILL.md"
                && change["action"] == "delete"
        ),
        "{value}"
    );
    assert!(source.is_file(), "dry run must not move legacy files");
}

#[test]
fn after_generation_migration_preserves_custom_and_plans_deletion() {
    // Reproduced data-loss regression: a custom .codex skill must survive
    // update --force and be reported as kept in place.
    let temp = Temp::new();
    assert!(
        temp.init_project(temp.project(), &["--tools", "claude"])
            .status
            .success()
    );
    let custom = temp
        .project()
        .join(".codex/skills/openspec-propose/SKILL.md");
    fs::create_dir_all(custom.parent().unwrap()).unwrap();
    fs::write(&custom, "CUSTOM USER CONTENT precious legacy\n").unwrap();
    let out = temp.run(&["compat", "openspec", "update", "--force"]);
    assert!(out.status.success(), "{}{}", text(&out), stderr(&out));
    assert_eq!(
        fs::read_to_string(&custom).unwrap(),
        "CUSTOM USER CONTENT precious legacy\n"
    );
    let output = text(&out);
    assert!(
        output.contains(
            "Left 1 file in .codex/ that differs from the copy in .agents/. Nothing was overwritten — compare the two and delete the .codex/ copy once you have kept anything you customized."
        ),
        "{output}"
    );
    assert!(
        temp.project()
            .join(".agents/skills/openspec-propose/SKILL.md")
            .is_file()
    );
    // A second ordinary update does not repeat the kept notice.
    let second = temp.run(&["compat", "openspec", "update"]);
    assert!(
        second.status.success(),
        "{}{}",
        text(&second),
        stderr(&second)
    );
    assert!(!text(&second).contains("Left 1 file in .codex/"));
    assert!(custom.is_file());

    // An identical legacy copy is planned for deletion in dry-run and only
    // removed in a real run; a divergent copy stays out of the plan and disk.
    let temp = Temp::new();
    assert!(
        temp.init_project(temp.project(), &["--tools", "codex"])
            .status
            .success()
    );
    let canonical = temp
        .project()
        .join(".agents/skills/openspec-propose/SKILL.md");
    let identical = temp
        .project()
        .join(".codex/skills/openspec-propose/SKILL.md");
    fs::create_dir_all(identical.parent().unwrap()).unwrap();
    fs::copy(&canonical, &identical).unwrap();
    let divergent = temp
        .project()
        .join(".codex/skills/openspec-explore/SKILL.md");
    fs::create_dir_all(divergent.parent().unwrap()).unwrap();
    fs::write(&divergent, "customized\n").unwrap();
    let plan = temp.run(&[
        "compat",
        "openspec",
        "update",
        "--force",
        "--dry-run",
        "--json",
    ]);
    assert!(plan.status.success(), "{}{}", text(&plan), stderr(&plan));
    let value = json(&plan);
    let changes = value["changes"].as_array().unwrap();
    assert!(
        changes.iter().any(
            |change| change["path"] == ".codex/skills/openspec-propose/SKILL.md"
                && change["action"] == "delete"
                && change["tool"] == "codex"
        ),
        "{value}"
    );
    assert!(
        !changes
            .iter()
            .any(|change| change["path"] == ".codex/skills/openspec-explore/SKILL.md"),
        "{value}"
    );
    assert!(identical.is_file() && divergent.is_file());
    let out = temp.run(&["compat", "openspec", "update", "--force"]);
    assert!(out.status.success(), "{}{}", text(&out), stderr(&out));
    assert!(!identical.exists(), "redundant legacy copy dropped");
    assert_eq!(fs::read_to_string(&divergent).unwrap(), "customized\n");
    assert!(text(&out).contains("Left 1 file in .codex/"));
}

#[test]
fn init_project_generation_runs_after_generation_migrations() {
    // Codex custom legacy skill survives project init generation.
    let temp = Temp::new();
    let custom = temp
        .project()
        .join(".codex/skills/openspec-propose/SKILL.md");
    fs::create_dir_all(custom.parent().unwrap()).unwrap();
    fs::write(&custom, "CUSTOM init content\n").unwrap();
    let out = temp.init_project(temp.project(), &["--tools", "codex"]);
    assert!(out.status.success(), "{}{}", text(&out), stderr(&out));
    assert_eq!(
        fs::read_to_string(&custom).unwrap(),
        "CUSTOM init content\n"
    );
    let output = text(&out);
    assert!(output.contains("Left 1 file in .codex/"), "{output}");
    assert!(
        temp.project()
            .join(".agents/skills/openspec-propose/SKILL.md")
            .is_file()
    );

    // Antigravity: an identical legacy copy is dropped, a divergent copy kept.
    let temp = Temp::new();
    let identical = temp
        .project()
        .join(".agent/skills/openspec-explore/SKILL.md");
    fs::create_dir_all(identical.parent().unwrap()).unwrap();
    fs::write(
        &identical,
        integrations::assets::skill_markdown("openspec-explore").unwrap_or_default(),
    )
    .unwrap();
    let custom = temp
        .project()
        .join(".agent/skills/openspec-propose/SKILL.md");
    fs::create_dir_all(custom.parent().unwrap()).unwrap();
    fs::write(&custom, "CUSTOM antigravity\n").unwrap();
    let out = temp.init_project(temp.project(), &["--tools", "antigravity"]);
    assert!(out.status.success(), "{}{}", text(&out), stderr(&out));
    assert!(!identical.exists());
    assert_eq!(fs::read_to_string(&custom).unwrap(), "CUSTOM antigravity\n");
    let output = text(&out);
    assert!(
        output.contains("Migrated 1 skill: .agent → .agents"),
        "{output}"
    );
    assert!(output.contains("Left 1 file in .agent/"), "{output}");
}

#[test]
fn upgrade_legacy_tools_applies_after_generation_migrations() {
    let temp = Temp::new();
    fs::create_dir_all(temp.project().join("openspec")).unwrap();
    fs::write(
        temp.project().join("openspec/config.yaml"),
        "schema: spec-driven\n",
    )
    .unwrap();
    let prompts = temp.home().join(".codex/prompts");
    fs::create_dir_all(&prompts).unwrap();
    let prompt = prompts.join("opsx-propose.md");
    fs::write(&prompt, released_prompt("opsx-propose.md")).unwrap();
    let custom = temp
        .project()
        .join(".codex/skills/openspec-propose/SKILL.md");
    fs::create_dir_all(custom.parent().unwrap()).unwrap();
    fs::write(&custom, "CUSTOM upgrade content\n").unwrap();
    let out = temp.run(&["compat", "openspec", "update", "--force"]);
    assert!(out.status.success(), "{}{}", text(&out), stderr(&out));
    assert!(!prompt.exists());
    assert_eq!(
        fs::read_to_string(&custom).unwrap(),
        "CUSTOM upgrade content\n"
    );
    let output = text(&out);
    assert!(output.contains("Setting up skills for: codex"), "{output}");
    assert!(output.contains("Left 1 file in .codex/"), "{output}");
    assert!(
        temp.project()
            .join(".agents/skills/openspec-propose/SKILL.md")
            .is_file()
    );
}

#[test]
fn move_precheck_rejects_escaping_tool_skill_dir_before_mutation() {
    let temp = Temp::new();
    assert!(
        temp.init_project(temp.project(), &["--tools", "claude"])
            .status
            .success()
    );
    let claude_dir = temp.project().join(".claude");
    let outside = temp.root.join("outside-claude-escape");
    fs::rename(&claude_dir, &outside).unwrap();
    fs::write(outside.join("keep.txt"), "outside\n").unwrap();
    symlink(&outside, &claude_dir).unwrap();
    let config = temp.project().join("openspec/config.yaml");
    let config_before = fs::read_to_string(&config).unwrap();
    let out = temp.run(&[
        "compat", "openspec", "init", "--scope", "global", "--tools", "claude",
    ]);
    assert_eq!(out.status.code(), Some(1), "{}{}", text(&out), stderr(&out));
    assert!(
        stderr(&out).contains("Path is outside the allowed directory: "),
        "{}",
        stderr(&out)
    );
    assert!(!temp.canonical().exists(), "no global skills installed");
    assert_eq!(fs::read_to_string(&config).unwrap(), config_before);
    assert!(
        temp.project()
            .join(".agents/skills/openspec-propose/SKILL.md")
            .is_file(),
        "project skills untouched"
    );
    assert_eq!(
        fs::read_to_string(outside.join("keep.txt")).unwrap(),
        "outside\n"
    );
}

#[test]
fn language_validation_precedes_global_setup_and_project_legacy_cleanup() {
    // Global mismatch fails before global setup/mutation.
    let temp = Temp::new();
    let config = temp.project().join("openspec/config.yaml");
    fs::create_dir_all(config.parent().unwrap()).unwrap();
    fs::write(&config, "schema: spec-driven\n").unwrap();
    let out = temp.run(&[
        "compat",
        "openspec",
        "init",
        "--scope",
        "global",
        "--tools",
        "claude",
        "--language",
        "Spanish",
    ]);
    assert_eq!(out.status.code(), Some(1));
    assert!(stderr(&out).contains(
        "--language does not overwrite an existing OpenSpec config. Add the language instruction to its context field instead."
    ));
    assert!(!temp.canonical().exists());
    assert_eq!(
        fs::read_to_string(&config).unwrap(),
        "schema: spec-driven\n"
    );
    assert_eq!(fs::read_dir(temp.project()).unwrap().count(), 1);

    // Project mismatch fails before legacy cleanup removes released files.
    let temp = Temp::new();
    let config = temp.project().join("openspec/config.yaml");
    fs::create_dir_all(config.parent().unwrap()).unwrap();
    fs::write(&config, "schema: spec-driven\n").unwrap();
    let legacy = temp.project().join(".cursor/commands/openspec-proposal.md");
    fs::create_dir_all(legacy.parent().unwrap()).unwrap();
    let released = fixture("i15-released-command.md");
    fs::write(&legacy, &released).unwrap();
    let out = temp.run(&[
        "compat",
        "openspec",
        "init",
        "--scope",
        "project",
        "--tools",
        "claude",
        "--language",
        "Spanish",
    ]);
    assert_eq!(out.status.code(), Some(1));
    assert!(stderr(&out).contains("--language does not overwrite an existing OpenSpec config."));
    assert_eq!(fs::read_to_string(&legacy).unwrap(), released);
    assert!(!temp.project().join(".agents/skills").exists());

    // Matching language context succeeds in project and global scope.
    let matched = "schema: spec-driven\ncontext: |\n  Language: Spanish\n  All artifacts must be written in Spanish.\n  Keep OpenSpec structural headings and SHALL/MUST keywords in English.\n";
    for (args, global) in [
        (
            vec![
                "compat",
                "openspec",
                "init",
                "--scope",
                "project",
                "--tools",
                "claude",
                "--language",
                "Spanish",
            ],
            false,
        ),
        (
            vec![
                "compat",
                "openspec",
                "init",
                "--scope",
                "global",
                "--tools",
                "claude",
                "--language",
                "Spanish",
            ],
            true,
        ),
    ] {
        let temp = Temp::new();
        let config = temp.project().join("openspec/config.yaml");
        fs::create_dir_all(config.parent().unwrap()).unwrap();
        fs::write(&config, matched).unwrap();
        let out = temp.run(&args);
        assert!(out.status.success(), "{}{}", text(&out), stderr(&out));
        let saved = fs::read_to_string(&config).unwrap();
        if global {
            assert_eq!(saved, matched);
            assert!(temp.canonical_skill("openspec-propose").is_file());
        } else {
            assert!(saved.starts_with(matched), "{saved}");
            assert!(
                saved.contains("skillsScope: project"),
                "explicit project scope saves skillsScope: {saved}"
            );
            assert!(
                temp.project()
                    .join(".agents/skills/openspec-propose/SKILL.md")
                    .is_file()
            );
        }
    }

    // No existing config: --language creates config with the context.
    let temp = Temp::new();
    let out = temp.run(&[
        "compat",
        "openspec",
        "init",
        "--scope",
        "global",
        "--tools",
        "claude",
        "--language",
        "Spanish",
    ]);
    assert!(out.status.success(), "{}{}", text(&out), stderr(&out));
    assert!(temp.canonical_skill("openspec-propose").is_file());
    let content = fs::read_to_string(temp.project().join("openspec/config.yaml")).unwrap();
    assert!(content.contains("Language: Spanish"), "{content}");
}

#[test]
fn unreadable_global_config_skips_migration_without_rewriting() {
    for body in ["not json", "[]", "\"scalar\"", "null", "42"] {
        // Update profile migration skips and preserves bytes.
        let temp = Temp::new();
        assert!(
            temp.init_project(temp.project(), &["--tools", "claude"])
                .status
                .success()
        );
        temp.global_config(body);
        let before = fs::read(temp.config_path()).unwrap();
        let out = temp.run(&["compat", "openspec", "update"]);
        assert!(
            out.status.success(),
            "{body}: {}{}",
            text(&out),
            stderr(&out)
        );
        assert_eq!(fs::read(temp.config_path()).unwrap(), before, "{body}");
        let dry = temp.run(&["compat", "openspec", "update", "--dry-run", "--json"]);
        assert!(
            dry.status.success(),
            "{body}: {}{}",
            text(&dry),
            stderr(&dry)
        );
        let plan = json(&dry);
        assert!(
            !plan["changes"]
                .as_array()
                .unwrap()
                .iter()
                .any(|change| change["path"]
                    .as_str()
                    .is_some_and(|path| path.ends_with("config/openspec/config.json"))),
            "{body}: {plan}"
        );
        assert_eq!(fs::read(temp.config_path()).unwrap(), before, "{body}");

        // Init move migration skips and preserves bytes.
        let temp = Temp::new();
        assert!(
            temp.init_project(temp.project(), &["--tools", "claude"])
                .status
                .success()
        );
        temp.global_config(body);
        let before = fs::read(temp.config_path()).unwrap();
        let out = temp.run(&["compat", "openspec", "init", "--scope", "global"]);
        assert!(
            out.status.success(),
            "{body}: {}{}",
            text(&out),
            stderr(&out)
        );
        assert_eq!(fs::read(temp.config_path()).unwrap(), before, "{body}");
        assert!(temp.canonical_skill("openspec-propose").is_file());
        assert!(!text(&out).contains("Migrated:"), "{body}: {}", text(&out));

        // Extend-mode project init profile migration skips and preserves bytes.
        let temp = Temp::new();
        assert!(
            temp.init_project(temp.project(), &["--tools", "claude"])
                .status
                .success()
        );
        temp.global_config(body);
        let before = fs::read(temp.config_path()).unwrap();
        let out = temp.run(&[
            "compat", "openspec", "init", "--scope", "project", "--tools", "claude",
        ]);
        assert!(
            out.status.success(),
            "{body}: {}{}",
            text(&out),
            stderr(&out)
        );
        assert_eq!(fs::read(temp.config_path()).unwrap(), before, "{body}");
        assert!(!text(&out).contains("Migrated:"), "{body}: {}", text(&out));
    }

    if unsafe { libc_geteuid() } != 0 {
        // Permission-unreadable config is also left untouched by both paths.
        let temp = Temp::new();
        assert!(
            temp.init_project(temp.project(), &["--tools", "claude"])
                .status
                .success()
        );
        temp.global_config("{\"featureFlags\":{}}");
        let path = temp.config_path();
        fs::set_permissions(&path, fs::Permissions::from_mode(0o000)).unwrap();
        let out = temp.run(&["compat", "openspec", "update"]);
        assert!(out.status.success(), "{}{}", text(&out), stderr(&out));
        fs::set_permissions(&path, fs::Permissions::from_mode(0o600)).unwrap();
        assert_eq!(fs::read_to_string(&path).unwrap(), "{\"featureFlags\":{}}");

        let temp = Temp::new();
        assert!(
            temp.init_project(temp.project(), &["--tools", "claude"])
                .status
                .success()
        );
        temp.global_config("{\"featureFlags\":{}}");
        let path = temp.config_path();
        fs::set_permissions(&path, fs::Permissions::from_mode(0o000)).unwrap();
        let out = temp.run(&["compat", "openspec", "init", "--scope", "global"]);
        assert!(out.status.success(), "{}{}", text(&out), stderr(&out));
        fs::set_permissions(&path, fs::Permissions::from_mode(0o600)).unwrap();
        assert_eq!(fs::read_to_string(&path).unwrap(), "{\"featureFlags\":{}}");

        let temp = Temp::new();
        assert!(
            temp.init_project(temp.project(), &["--tools", "claude"])
                .status
                .success()
        );
        temp.global_config("{\"featureFlags\":{}}");
        let path = temp.config_path();
        fs::set_permissions(&path, fs::Permissions::from_mode(0o000)).unwrap();
        let out = temp.run(&[
            "compat", "openspec", "init", "--scope", "project", "--tools", "claude",
        ]);
        assert!(out.status.success(), "{}{}", text(&out), stderr(&out));
        fs::set_permissions(&path, fs::Permissions::from_mode(0o600)).unwrap();
        assert_eq!(fs::read_to_string(&path).unwrap(), "{\"featureFlags\":{}}");
    }

    // A valid map still migrates and preserves its existing fields.
    let temp = Temp::new();
    assert!(
        temp.init_project(temp.project(), &["--tools", "claude"])
            .status
            .success()
    );
    temp.global_config(
        "{\n  \"featureFlags\": {\"experimental\": true},\n  \"defaultStore\": \"team\"\n}\n",
    );
    let out = temp.run(&["compat", "openspec", "update"]);
    assert!(out.status.success(), "{}{}", text(&out), stderr(&out));
    let saved = fs::read_to_string(temp.config_path()).unwrap();
    let value: serde_json::Value = serde_json::from_str(&saved).unwrap();
    assert_eq!(value["profile"], "core");
    assert_eq!(value["featureFlags"]["experimental"], true);
    assert_eq!(value["defaultStore"], "team");
}

#[test]
fn codex_detection_matches_pinned_ternary_and_etc_path() {
    let temp = Temp::new();
    let missing_etc = temp.root.join("missing-etc-codex");
    let home_codex = temp.home().join(".codex");
    fs::create_dir_all(&home_codex).unwrap();
    let blank = HostEnv {
        home: Some(temp.home().to_path_buf()),
        codex_home: Some(PathBuf::from("  ")),
        ..HostEnv::default()
    };
    assert!(global_skills::codex_installed(&blank, &missing_etc));
    assert!(
        global_skills::detect_installed_agents_with_codex_etc(&blank, temp.project(), &missing_etc)
            .iter()
            .any(|id| id == "codex")
    );

    // Custom CODEX_HOME suppresses the home/.codex fallback.
    let custom_missing = temp.root.join("custom-codex-missing");
    let custom_missing_env = HostEnv {
        home: Some(temp.home().to_path_buf()),
        codex_home: Some(custom_missing.clone()),
        ..HostEnv::default()
    };
    assert!(!global_skills::codex_installed(
        &custom_missing_env,
        &missing_etc
    ));
    assert!(
        !global_skills::detect_installed_agents_with_codex_etc(
            &custom_missing_env,
            temp.project(),
            &missing_etc
        )
        .iter()
        .any(|id| id == "codex")
    );
    fs::create_dir_all(&custom_missing).unwrap();
    assert!(global_skills::codex_installed(
        &custom_missing_env,
        &missing_etc
    ));
    assert!(
        global_skills::detect_installed_agents_with_codex_etc(
            &custom_missing_env,
            temp.project(),
            &missing_etc
        )
        .iter()
        .any(|id| id == "codex")
    );

    // /etc/codex is an independent detection root.
    let fake_etc = temp.root.join("fake-etc-codex");
    fs::create_dir_all(&fake_etc).unwrap();
    let no_codex_env = HostEnv {
        home: Some(temp.home().to_path_buf()),
        codex_home: Some(temp.root.join("absent-codex")),
        ..HostEnv::default()
    };
    assert!(global_skills::codex_installed(&no_codex_env, &fake_etc));
    assert!(
        global_skills::detect_installed_agents_with_codex_etc(
            &no_codex_env,
            temp.project(),
            &fake_etc
        )
        .iter()
        .any(|id| id == "codex")
    );
    assert!(!global_skills::codex_installed(&no_codex_env, &missing_etc));
}

#[test]
fn detect_installed_agents_uses_cwd_for_relative_predicates() {
    let temp = Temp::new();
    let missing_etc = temp.root.join("missing-etc-codex");
    let env = HostEnv {
        home: Some(temp.home().to_path_buf()),
        userprofile: None,
        xdg_config_home: Some(temp.config_home()),
        ..HostEnv::default()
    };
    let empty_cwd = temp.project_dir("empty-cwd");
    let populated = temp.project_dir("populated-cwd");
    for relative in [
        "data/skills",
        ".codebuddy",
        ".continue",
        ".jazz",
        ".replit",
        ".promptscript",
        "agent",
    ] {
        fs::create_dir_all(populated.join(relative)).unwrap();
    }
    fs::write(
        populated.join("package.json"),
        "{\"dependencies\":{\"eve\":\"1.0.0\"}}",
    )
    .unwrap();
    let before =
        global_skills::detect_installed_agents_with_codex_etc(&env, &empty_cwd, &missing_etc);
    for id in [
        "astrbot",
        "codebuddy",
        "continue",
        "jazz",
        "replit",
        "promptscript",
        "eve",
    ] {
        assert!(!before.iter().any(|found| found == id), "{id}: {before:?}");
    }
    // All directory-only markers under the populated cwd are detected.
    let after =
        global_skills::detect_installed_agents_with_codex_etc(&env, &populated, &missing_etc);
    for id in [
        "astrbot",
        "codebuddy",
        "continue",
        "jazz",
        "replit",
        "promptscript",
        "eve",
    ] {
        assert!(after.iter().any(|found| found == id), "{id}: {after:?}");
    }
}

#[test]
fn invalid_utf8_global_prompt_is_reported_edited_and_preserved() {
    let temp = Temp::new();
    assert!(
        temp.init_project(temp.project(), &["--tools", "claude"])
            .status
            .success()
    );
    let prompts = temp.home().join(".codex/prompts");
    fs::create_dir_all(&prompts).unwrap();
    let apply = prompts.join("opsx-apply.md");
    let bytes = [0xff, 0xfe, b'x', b'\n'];
    fs::write(&apply, bytes).unwrap();
    let env = HostEnv {
        home: Some(temp.home().to_path_buf()),
        codex_home: Some(temp.home().join(".codex")),
        ..HostEnv::default()
    };
    assert_eq!(
        integrations::legacy::find_edited_global_prompts(&env),
        vec![apply.to_string_lossy().into_owned()]
    );
    assert!(integrations::legacy::detect_global_prompts(&env).is_empty());
    let out = temp.run(&["compat", "openspec", "update", "--force"]);
    assert!(out.status.success(), "{}{}", text(&out), stderr(&out));
    assert!(apply.exists());
    assert_eq!(fs::read(&apply).unwrap(), bytes);
    let output = text(&out);
    assert!(
        output.contains("Kept 1 prompt file in your home folder"),
        "{output}"
    );
    assert!(output.contains(&*apply.to_string_lossy()), "{output}");
}

#[test]
fn init_extend_mode_move_migrates_profile_and_moved_tools() {
    let temp = Temp::new();
    assert!(
        temp.init_project(temp.project(), &["--tools", "claude"])
            .status
            .success()
    );
    let shared = temp.project().join(".agents/skills");
    for name in [
        "openspec-propose",
        "openspec-update-change",
        "openspec-sync-specs",
        "openspec-archive-change",
        "openspec",
    ] {
        let dir = shared.join(name);
        if dir.exists() {
            fs::remove_dir_all(&dir).unwrap();
        }
    }
    // Keep explore and apply, and add verify (non-core: custom profile set).
    assert!(shared.join("openspec-explore/SKILL.md").is_file());
    assert!(shared.join("openspec-apply-change/SKILL.md").is_file());
    let verify = shared.join("openspec-verify-change/SKILL.md");
    fs::create_dir_all(verify.parent().unwrap()).unwrap();
    fs::write(
        &verify,
        integrations::assets::skill_markdown("openspec-verify-change").unwrap_or_default(),
    )
    .unwrap();
    let out = temp.run(&["compat", "openspec", "init", "--scope", "global"]);
    assert!(out.status.success(), "{}{}", text(&out), stderr(&out));
    assert!(temp.canonical().is_dir());
    assert!(temp.canonical().join("openspec-explore").is_dir());
    assert!(temp.canonical().join("openspec-verify-change").is_dir());
    assert!(!temp.project().join(".agents").exists());
    let config = fs::read_to_string(temp.project().join("openspec/config.yaml")).unwrap();
    assert!(!config.contains("skillsScope"), "{config}");
    let global_config: serde_json::Value =
        serde_json::from_str(&fs::read_to_string(temp.config_path()).unwrap()).unwrap();
    assert_eq!(global_config["profile"], "custom");
    assert_eq!(
        global_config["workflows"],
        serde_json::json!(["explore", "apply", "verify"])
    );
    assert!(
        text(&out).contains("Migrated: custom profile with 3 workflows"),
        "{}",
        text(&out)
    );
    let claude_link = temp.home().join(".claude/skills/openspec-explore");
    assert!(claude_link.exists(), "moved tool set up globally");
}

#[test]
fn exhaustive_pinned_agent_table_dirs_flags_and_env_overrides() {
    let temp = Temp::new();
    let env = HostEnv {
        home: Some(temp.home().to_path_buf()),
        userprofile: None,
        xdg_config_home: Some(temp.root.join("custom-config")),
        xdg_data_home: None,
        xdg_state_home: Some(temp.root.join("custom-state")),
        app_data: Some(temp.root.join("AppData/Roaming")),
        local_app_data: None,
        codex_home: Some(temp.root.join("custom-codex")),
        claude_config_dir: Some(temp.root.join("custom-claude")),
        autohand_home: Some(temp.root.join("custom-autohand")),
        grok_home: Some(temp.root.join("custom-grok")),
        hermes_home: Some(temp.root.join("custom-hermes")),
        vibe_home: Some(temp.root.join("custom-vibe")),
        reasonix_home: Some(temp.root.join("custom-reasonix")),
        platform: Platform::Linux,
        ci: true,
        interactive: None,
        skills_scope: None,
    };
    let expected: &[(&str, &str, Option<&str>, bool, bool)] = &[
        (
            "aider-desk",
            ".aider-desk/skills",
            Some("home/.aider-desk/skills"),
            false,
            false,
        ),
        (
            "amp",
            ".agents/skills",
            Some("custom-config/agents/skills"),
            true,
            true,
        ),
        (
            "antigravity",
            ".agents/skills",
            Some("home/.gemini/config/skills"),
            true,
            false,
        ),
        (
            "antigravity-cli",
            ".agents/skills",
            Some("home/.gemini/config/skills"),
            true,
            false,
        ),
        (
            "astrbot",
            "data/skills",
            Some("home/.astrbot/data/skills"),
            false,
            false,
        ),
        (
            "autohand-code",
            ".autohand/skills",
            Some("custom-autohand/skills"),
            false,
            false,
        ),
        (
            "augment",
            ".augment/skills",
            Some("home/.augment/skills"),
            false,
            false,
        ),
        ("bob", ".bob/skills", Some("home/.bob/skills"), false, false),
        (
            "claude-code",
            ".claude/skills",
            Some("custom-claude/skills"),
            false,
            false,
        ),
        (
            "openclaw",
            "skills",
            Some("home/.openclaw/skills"),
            false,
            false,
        ),
        (
            "cline",
            ".agents/skills",
            Some("home/.agents/skills"),
            true,
            true,
        ),
        (
            "codearts-agent",
            ".codeartsdoer/skills",
            Some("home/.codeartsdoer/skills"),
            false,
            false,
        ),
        (
            "codebuddy",
            ".codebuddy/skills",
            Some("home/.codebuddy/skills"),
            false,
            false,
        ),
        (
            "codemaker",
            ".codemaker/skills",
            Some("home/.codemaker/skills"),
            false,
            false,
        ),
        (
            "codestudio",
            ".codestudio/skills",
            Some("home/.codestudio/skills"),
            false,
            false,
        ),
        (
            "codex",
            ".agents/skills",
            Some("home/.agents/skills"),
            true,
            true,
        ),
        (
            "command-code",
            ".commandcode/skills",
            Some("home/.commandcode/skills"),
            false,
            false,
        ),
        (
            "continue",
            ".continue/skills",
            Some("home/.continue/skills"),
            false,
            false,
        ),
        (
            "cortex",
            ".cortex/skills",
            Some("home/.snowflake/cortex/skills"),
            false,
            false,
        ),
        (
            "crush",
            ".crush/skills",
            Some("home/.config/crush/skills"),
            false,
            false,
        ),
        (
            "cursor",
            ".agents/skills",
            Some("home/.cursor/skills"),
            true,
            true,
        ),
        (
            "deepagents",
            ".agents/skills",
            Some("home/.deepagents/agent/skills"),
            true,
            true,
        ),
        (
            "devin",
            ".devin/skills",
            Some("custom-config/devin/skills"),
            false,
            false,
        ),
        (
            "dexto",
            ".agents/skills",
            Some("home/.agents/skills"),
            true,
            true,
        ),
        (
            "droid",
            ".agents/skills",
            Some("home/.factory/skills"),
            true,
            true,
        ),
        ("eve", "agent/skills", None, false, false),
        (
            "firebender",
            ".agents/skills",
            Some("home/.firebender/skills"),
            true,
            true,
        ),
        (
            "forgecode",
            ".forge/skills",
            Some("home/.forge/skills"),
            false,
            false,
        ),
        (
            "fx",
            ".agents/skills",
            Some("home/.agents/skills"),
            true,
            true,
        ),
        (
            "gemini-cli",
            ".agents/skills",
            Some("home/.gemini/skills"),
            true,
            true,
        ),
        (
            "github-copilot",
            ".agents/skills",
            Some("home/.copilot/skills"),
            true,
            true,
        ),
        (
            "goose",
            ".goose/skills",
            Some("custom-config/goose/skills"),
            false,
            false,
        ),
        (
            "grok",
            ".grok/skills",
            Some("custom-grok/skills"),
            false,
            false,
        ),
        (
            "hermes-agent",
            ".hermes/skills",
            Some("custom-hermes/skills"),
            false,
            false,
        ),
        (
            "inference-sh",
            ".inferencesh/skills",
            Some("home/.inferencesh/skills"),
            false,
            false,
        ),
        (
            "jazz",
            ".jazz/skills",
            Some("home/.jazz/skills"),
            false,
            false,
        ),
        (
            "junie",
            ".junie/skills",
            Some("home/.junie/skills"),
            false,
            false,
        ),
        (
            "iflow-cli",
            ".iflow/skills",
            Some("home/.iflow/skills"),
            false,
            false,
        ),
        (
            "kilo",
            ".agents/skills",
            Some("home/.kilo/skills"),
            true,
            true,
        ),
        (
            "kimchi",
            ".kimchi/skills",
            Some("home/.config/kimchi/harness/skills"),
            false,
            false,
        ),
        (
            "kimi-code-cli",
            ".agents/skills",
            Some("home/.agents/skills"),
            true,
            true,
        ),
        (
            "kiro-cli",
            ".kiro/skills",
            Some("home/.kiro/skills"),
            false,
            false,
        ),
        (
            "kode",
            ".kode/skills",
            Some("home/.kode/skills"),
            false,
            false,
        ),
        (
            "lingma",
            ".lingma/skills",
            Some("home/.lingma/skills"),
            false,
            false,
        ),
        (
            "loaf",
            ".agents/skills",
            Some("home/.agents/skills"),
            true,
            true,
        ),
        (
            "mcpjam",
            ".mcpjam/skills",
            Some("home/.mcpjam/skills"),
            false,
            false,
        ),
        (
            "minimax-code",
            ".minimax/skills",
            Some("home/.minimax/skills"),
            false,
            false,
        ),
        (
            "mistral-vibe",
            ".vibe/skills",
            Some("custom-vibe/skills"),
            false,
            false,
        ),
        (
            "moxby",
            ".moxby/skills",
            Some("home/.moxby/skills"),
            false,
            false,
        ),
        ("mux", ".mux/skills", Some("home/.mux/skills"), false, false),
        (
            "opencode",
            ".agents/skills",
            Some("custom-config/opencode/skills"),
            true,
            true,
        ),
        (
            "openhands",
            ".openhands/skills",
            Some("home/.openhands/skills"),
            false,
            false,
        ),
        ("ona", ".ona/skills", Some("home/.ona/skills"), false, false),
        (
            "pi",
            ".agents/skills",
            Some("home/.agents/skills"),
            true,
            true,
        ),
        (
            "posit-assistant",
            ".posit/assistant/skills",
            Some("home/.posit/assistant/skills"),
            false,
            false,
        ),
        (
            "qoder",
            ".qoder/skills",
            Some("home/.qoder/skills"),
            false,
            false,
        ),
        (
            "qoder-cn",
            ".qoder/skills",
            Some("home/.qoder-cn/skills"),
            false,
            false,
        ),
        (
            "qwen-code",
            ".qwen/skills",
            Some("home/.qwen/skills"),
            false,
            false,
        ),
        (
            "replit",
            ".agents/skills",
            Some("custom-config/agents/skills"),
            true,
            true,
        ),
        (
            "reasonix",
            ".reasonix/skills",
            Some("custom-reasonix/skills"),
            false,
            false,
        ),
        (
            "rovodev",
            ".rovodev/skills",
            Some("home/.rovodev/skills"),
            false,
            false,
        ),
        ("roo", ".roo/skills", Some("home/.roo/skills"), false, false),
        (
            "sarvam-code",
            ".agents/skills",
            Some("home/.agents/skills"),
            true,
            true,
        ),
        (
            "tabnine-cli",
            ".tabnine/agent/skills",
            Some("home/.tabnine/agent/skills"),
            false,
            false,
        ),
        (
            "terramind",
            ".terramind/skills",
            Some("home/.terramind/skills"),
            false,
            false,
        ),
        (
            "tinycloud",
            ".tinycloud/skills",
            Some("home/.tinycloud/skills"),
            false,
            false,
        ),
        (
            "trae",
            ".trae/skills",
            Some("home/.trae/skills"),
            false,
            false,
        ),
        (
            "trae-cn",
            ".trae/skills",
            Some("home/.trae-cn/skills"),
            false,
            false,
        ),
        (
            "warp",
            ".agents/skills",
            Some("home/.agents/skills"),
            true,
            true,
        ),
        (
            "windsurf",
            ".windsurf/skills",
            Some("home/.codeium/windsurf/skills"),
            false,
            false,
        ),
        (
            "zed",
            ".agents/skills",
            Some("home/.agents/skills"),
            true,
            true,
        ),
        (
            "zcode",
            ".zcode/skills",
            Some("home/.zcode/skills"),
            false,
            false,
        ),
        (
            "zencoder",
            ".zencoder/skills",
            Some("home/.zencoder/skills"),
            false,
            false,
        ),
        (
            "zenflow",
            ".zencoder/skills",
            Some("home/.zencoder/skills"),
            false,
            false,
        ),
        (
            "neovate",
            ".neovate/skills",
            Some("home/.neovate/skills"),
            false,
            false,
        ),
        (
            "pochi",
            ".pochi/skills",
            Some("home/.pochi/skills"),
            false,
            false,
        ),
        ("promptscript", ".agents/skills", None, true, true),
        (
            "adal",
            ".adal/skills",
            Some("home/.adal/skills"),
            false,
            false,
        ),
        (
            "universal",
            ".agents/skills",
            Some("custom-config/agents/skills"),
            true,
            true,
        ),
    ];
    let agents = global_skills::installer_agents();
    assert_eq!(agents.len(), expected.len());
    for (agent, (id, skills_dir, global_rel, universal, reads_canonical)) in
        agents.iter().zip(expected.iter())
    {
        assert_eq!(agent.id, *id, "table order");
        assert_eq!(agent.skills_dir, *skills_dir, "{id} skills_dir");
        assert_eq!(agent.universal(), *universal, "{id} universal");
        assert_eq!(
            agent.global_reads_canonical(),
            *reads_canonical,
            "{id} reads canonical"
        );
        assert_eq!(
            agent.supports_global(),
            global_rel.is_some(),
            "{id} supports global"
        );
        let expected_dir = global_rel.map(|relative| temp.root.join(relative));
        assert_eq!(
            global_skills::raw_global_skills_dir(&env, agent),
            expected_dir,
            "{id} global dir"
        );
    }
}

#[test]
fn invalid_truthy_saved_skills_scope_resolves_project_and_falsy_defaults_global() {
    for body in [
        "{\"skillsScope\":\"bogus\"}",
        "{\"skillsScope\":true}",
        "{\"skillsScope\":1}",
        "{\"skillsScope\":[]}",
        "{\"skillsScope\":{}}",
    ] {
        let temp = Temp::new();
        temp.global_config(body);
        let out = temp.run(&["compat", "openspec", "init", "--tools", "claude"]);
        assert!(
            out.status.success(),
            "{body}: {}{}",
            text(&out),
            stderr(&out)
        );
        assert!(!temp.canonical().exists(), "{body}: no global skills");
        assert!(!temp.lock_path().exists(), "{body}: no global lock");
        assert!(
            temp.project()
                .join(".agents/skills/openspec-propose/SKILL.md")
                .is_file(),
            "{body}: project setup happens"
        );
        assert!(
            temp.project().join("openspec/config.yaml").is_file(),
            "{body}"
        );
        assert_eq!(
            fs::read_to_string(temp.config_path()).unwrap(),
            body,
            "{body}: saved global config untouched"
        );
    }

    for body in [
        "{\"skillsScope\":null}",
        "{\"skillsScope\":false}",
        "{\"skillsScope\":0}",
        "{\"skillsScope\":\"\"}",
    ] {
        let temp = Temp::new();
        temp.global_config(body);
        let out = temp.run(&["compat", "openspec", "init", "--tools", "claude"]);
        assert!(
            out.status.success(),
            "{body}: {}{}",
            text(&out),
            stderr(&out)
        );
        assert!(
            temp.canonical_skill("openspec-propose").is_file(),
            "{body}: falsy saved scope falls through to default global"
        );
        assert!(
            !temp.project().join(".agents/skills").exists(),
            "{body}: no project skill setup"
        );
        assert_eq!(fs::read_dir(temp.project()).unwrap().count(), 1, "{body}");
    }

    let temp = Temp::new();
    temp.global_config("{\"skillsScope\":\"global\"}");
    let out = temp.run(&["compat", "openspec", "init", "--tools", "claude"]);
    assert!(out.status.success(), "{}{}", text(&out), stderr(&out));
    assert!(temp.canonical_skill("openspec-propose").is_file());
    assert!(!temp.project().join(".agents/skills").exists());
}

#[test]
fn legacy_upgrade_onboarding_after_auto_and_interactive_cleanup() {
    // Noninteractive released project cleanup with no configured tools.
    let temp = Temp::new();
    fs::create_dir_all(temp.project().join("openspec")).unwrap();
    fs::write(
        temp.project().join("openspec/config.yaml"),
        "schema: spec-driven\n",
    )
    .unwrap();
    let legacy = temp.project().join(".cursor/commands/openspec-proposal.md");
    fs::create_dir_all(legacy.parent().unwrap()).unwrap();
    fs::write(&legacy, fixture("i15-released-command.md")).unwrap();
    let out = temp.run(&["compat", "openspec", "update"]);
    assert!(out.status.success(), "{}{}", text(&out), stderr(&out));
    assert!(!legacy.exists(), "released legacy command removed");
    assert!(
        temp.project()
            .join(".agents/skills/openspec-propose/SKILL.md")
            .is_file()
    );
    assert!(
        temp.project()
            .join(".agents/skills/.openspec-target")
            .is_file()
    );
    let output = text(&out);
    assert!(output.contains("Setting up skills for: cursor"), "{output}");
    assert!(
        output.contains("No additional refresh needed after legacy migration."),
        "{output}"
    );
    assert!(output.contains("Getting started:"), "{output}");
    assert!(output.contains("/openspec-propose"), "{output}");
    assert!(
        output.contains("Learn more: https://github.com/Fission-AI/OpenSpec"),
        "{output}"
    );
    assert!(!output.contains("tool(s) up to date"), "{output}");
    assert!(!output.contains("✓ All "), "{output}");

    // Interactive approved cleanup with configured claude + edited cursor.
    if support::script_available() {
        let temp = Temp::new();
        assert!(
            temp.init_project(temp.project(), &["--tools", "claude"])
                .status
                .success()
        );
        let edited = temp.project().join(".cursor/commands/openspec-proposal.md");
        fs::create_dir_all(edited.parent().unwrap()).unwrap();
        fs::write(&edited, "my edited cursor command\n").unwrap();
        let out = temp.pty(temp.project(), &["compat", "openspec", "update"], "y\n\n");
        let output = combined_pty(&out);
        assert!(out.status.success(), "{output}");
        assert!(
            !edited.exists(),
            "approved cleanup removed edited cursor command"
        );
        assert!(
            output.contains("No additional refresh needed after legacy migration."),
            "{output}"
        );
        assert!(output.contains("Getting started:"), "{output}");
        assert!(output.contains("/openspec-propose"), "{output}");
        assert!(
            output.contains("Learn more: https://github.com/Fission-AI/OpenSpec"),
            "{output}"
        );
        assert!(!output.contains("tool(s) up to date"), "{output}");
        assert!(!output.contains("✓ All "), "{output}");
        let marker =
            fs::read_to_string(temp.project().join(".agents/skills/.openspec-target")).unwrap();
        assert!(marker.contains("cursor"), "{marker}");
        assert!(marker.contains("claude own-files"), "{marker}");
    } else {
        eprintln!("SKIP legacy_upgrade_onboarding_after_auto_and_interactive_cleanup PTY case");
    }
}

#[test]
fn legacy_multiselect_title_toggle_filter_none_and_eof() {
    if !support::script_available() {
        eprintln!("SKIP legacy_multiselect_title_toggle_filter_none_and_eof: script unavailable");
        return;
    }
    let seed = |temp: &Temp| {
        assert!(
            temp.init_project(temp.project(), &["--tools", "claude"])
                .status
                .success()
        );
        for (relative, content) in [
            (".cursor/commands/openspec-proposal.md", "edited cursor\n"),
            (
                ".windsurf/workflows/openspec-proposal.md",
                "edited windsurf\n",
            ),
        ] {
            let path = temp.project().join(relative);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(&path, content).unwrap();
        }
    };

    // Numeric toggle changes the pre-selected choice.
    let temp = Temp::new();
    seed(&temp);
    let out = temp.pty(
        temp.project(),
        &["compat", "openspec", "update"],
        "y\n1\n\n",
    );
    let output = combined_pty(&out);
    assert!(out.status.success(), "{output}");
    assert!(
        output.contains("Select tools to set up with the new skill system:"),
        "{output}"
    );
    assert!(output.contains("1. [x] Cursor"), "{output}");
    assert!(
        output.contains("2. [x] Devin Desktop (formerly Windsurf)"),
        "{output}"
    );
    assert!(output.contains("1. [ ] Cursor"), "{output}");
    assert!(!output.contains("[ ] Devin Desktop"), "{output}");
    let marker =
        fs::read_to_string(temp.project().join(".agents/skills/.openspec-target")).unwrap();
    assert!(marker.contains("devin own-files"), "{marker}");
    assert!(!marker.contains("cursor"), "{marker}");

    // Filter/search narrows choices and re-indexes; `none` skips setup.
    let temp = Temp::new();
    seed(&temp);
    let out = temp.pty(
        temp.project(),
        &["compat", "openspec", "update"],
        "y\ndev\nnone\n",
    );
    let output = combined_pty(&out);
    assert!(out.status.success(), "{output}");
    assert!(
        output.contains("Select tools to set up with the new skill system:"),
        "{output}"
    );
    assert!(
        output.contains("2. [x] Devin Desktop (formerly Windsurf)"),
        "unfiltered choice list: {output}"
    );
    assert!(
        output.contains("1. [x] Devin Desktop (formerly Windsurf)"),
        "filtered choice list: {output}"
    );
    assert!(output.contains("Skipping tool setup."), "{output}");
    let marker =
        fs::read_to_string(temp.project().join(".agents/skills/.openspec-target")).unwrap();
    assert!(!marker.contains("devin"), "{marker}");
    assert!(!marker.contains("cursor"), "{marker}");

    // EOF during the multi-select is prompt_eof and preserves the legacy files.
    let temp = Temp::new();
    seed(&temp);
    let out = temp.pty(temp.project(), &["compat", "openspec", "update"], "y\n");
    let output = combined_pty(&out);
    assert!(!out.status.success(), "{output}");
    assert!(
        output.contains("Closed stdin before selecting tools."),
        "{output}"
    );
    assert!(
        temp.project()
            .join(".cursor/commands/openspec-proposal.md")
            .is_file()
    );
    assert!(
        temp.project()
            .join(".windsurf/workflows/openspec-proposal.md")
            .is_file()
    );
}

#[test]
fn update_switch_hosted_copilot_confirmation_paths() {
    if !support::script_available() {
        eprintln!("SKIP update_switch_hosted_copilot_confirmation_paths: script unavailable");
        return;
    }
    let seed = |temp: &Temp| {
        assert!(
            temp.init_project(
                temp.project(),
                &["--tools", "github-copilot", "--copilot-cloud"]
            )
            .status
            .success()
        );
        fs::write(
            temp.project().join("openspec/config.yaml"),
            "schema: spec-driven\n",
        )
        .unwrap();
    };
    let cloud_files = |temp: &Temp| {
        [
            temp.project()
                .join(".github/workflows/copilot-setup-steps.yml"),
            temp.project().join(".github/agents/openspec.agent.md"),
        ]
    };

    // Accept turns hosted Copilot off and moves the project to global skills.
    let temp = Temp::new();
    seed(&temp);
    let [workflow, agent] = cloud_files(&temp);
    assert!(workflow.is_file() && agent.is_file());
    let out = temp.pty(temp.project(), &["compat", "openspec", "update"], "2\ny\n");
    let output = combined_pty(&out);
    assert!(out.status.success(), "{output}");
    assert!(
        output.contains("Turn off hosted Copilot for this repo to switch to global skills? [y/N] "),
        "{output}"
    );
    assert!(!workflow.exists() && !agent.exists(), "cloud files removed");
    assert!(temp.canonical_skill("openspec-propose").is_file());
    let config = fs::read_to_string(temp.project().join("openspec/config.yaml")).unwrap();
    assert!(config.contains("cloudAgent: false"), "{config}");
    assert!(
        !temp
            .project()
            .join(".agents/skills/openspec-propose/SKILL.md")
            .exists()
    );

    // Decline and EOF both keep the project unchanged and continue update.
    for input in ["2\nn\n", "2\n"] {
        let temp = Temp::new();
        seed(&temp);
        let [workflow, agent] = cloud_files(&temp);
        let workflow_before = fs::read(&workflow).unwrap();
        let agent_before = fs::read(&agent).unwrap();
        let config_path = temp.project().join("openspec/config.yaml");
        let config_before = fs::read(&config_path).unwrap();
        let out = temp.pty(temp.project(), &["compat", "openspec", "update"], input);
        let output = combined_pty(&out);
        assert!(out.status.success(), "input {input:?}: {output}");
        assert!(
            output.contains("Turn off hosted Copilot for this repo to switch to global skills?"),
            "{output}"
        );
        assert!(
            !temp.canonical().exists(),
            "input {input:?}: no global install"
        );
        assert_eq!(fs::read(&workflow).unwrap(), workflow_before);
        assert_eq!(fs::read(&agent).unwrap(), agent_before);
        assert_eq!(fs::read(&config_path).unwrap(), config_before);
        assert!(
            temp.project()
                .join(".agents/skills/openspec-propose/SKILL.md")
                .is_file()
        );
    }

    // Cancel (Ctrl-C) at the confirmation terminates without writes.
    let temp = Temp::new();
    seed(&temp);
    let [workflow, agent] = cloud_files(&temp);
    let config_path = temp.project().join("openspec/config.yaml");
    let config_before = fs::read(&config_path).unwrap();
    let out = temp
        .pty_builder(temp.project(), &["compat", "openspec", "update"])
        .expect_input("2. Switch to global", b"2\n".to_vec())
        .expect_input(
            "Turn off hosted Copilot for this repo to switch to global skills?",
            vec![0x03],
        )
        .run();
    let output = combined_pty(&out);
    assert!(!out.status.success(), "{output}");
    assert!(
        output.contains("Turn off hosted Copilot for this repo to switch to global skills?"),
        "{output}"
    );
    assert!(!temp.canonical().exists());
    assert_eq!(fs::read(&config_path).unwrap(), config_before);
    assert!(workflow.is_file() && agent.is_file());
    assert!(
        temp.project()
            .join(".agents/skills/openspec-propose/SKILL.md")
            .is_file()
    );
}

#[test]
fn move_cloud_unlink_failure_restores_already_removed_files() {
    if unsafe { libc_geteuid() } == 0 {
        eprintln!("SKIP move_cloud_unlink_failure_restores_already_removed_files: root");
        return;
    }
    let temp = Temp::new();
    assert!(
        temp.init_project(
            temp.project(),
            &["--tools", "github-copilot", "--copilot-cloud"]
        )
        .status
        .success()
    );
    let workflow = temp
        .project()
        .join(".github/workflows/copilot-setup-steps.yml");
    let agent = temp.project().join(".github/agents/openspec.agent.md");
    let workflow_before = fs::read(&workflow).unwrap();
    let agent_before = fs::read(&agent).unwrap();
    let config = temp.project().join("openspec/config.yaml");
    let config_before = fs::read(&config).unwrap();
    let agent_parent = agent.parent().unwrap().to_path_buf();
    fs::set_permissions(&agent_parent, fs::Permissions::from_mode(0o500)).unwrap();
    let out = temp.run(&[
        "compat",
        "openspec",
        "init",
        "--scope",
        "global",
        "--tools",
        "github-copilot",
        "--no-copilot-cloud",
    ]);
    fs::set_permissions(&agent_parent, fs::Permissions::from_mode(0o755)).unwrap();
    assert_eq!(out.status.code(), Some(1), "{}{}", text(&out), stderr(&out));
    let error = stderr(&out);
    assert!(
        error.contains(".github/agents/openspec.agent.md"),
        "{error}"
    );
    assert!(error.contains("Permission denied"), "{error}");
    assert!(workflow.is_file(), "already-removed cloud file restored");
    assert_eq!(fs::read(&workflow).unwrap(), workflow_before);
    assert_eq!(fs::read(&agent).unwrap(), agent_before);
    assert_eq!(fs::read(&config).unwrap(), config_before);
    assert!(
        temp.project()
            .join(".agents/skills/openspec-propose/SKILL.md")
            .is_file(),
        "project skills kept"
    );
    assert!(
        temp.canonical_skill("openspec-propose").is_file(),
        "global install stays"
    );
}

#[test]
fn released_openspec_agents_auto_cleans_without_consent() {
    let temp = Temp::new();
    assert!(
        temp.init_project(temp.project(), &["--tools", "claude"])
            .status
            .success()
    );
    let agents = temp.project().join("openspec/AGENTS.md");
    fs::write(&agents, fixture("i15-released-command.md")).unwrap();
    let plan = temp.run(&["compat", "openspec", "update", "--dry-run", "--json"]);
    assert!(plan.status.success(), "{}{}", text(&plan), stderr(&plan));
    let value = json(&plan);
    assert_eq!(value["asks"], false, "{value}");
    assert!(
        value["changes"]
            .as_array()
            .unwrap()
            .iter()
            .any(|change| change["path"] == "openspec/AGENTS.md" && change["action"] == "delete"),
        "{value}"
    );
    let out = temp.run(&["compat", "openspec", "update"]);
    assert!(out.status.success(), "{}{}", text(&out), stderr(&out));
    assert!(!agents.exists(), "released openspec/AGENTS.md auto-cleans");
}

#[test]
fn escaping_symlinked_former_skill_folder_does_not_fail_update() {
    let temp = Temp::new();
    assert!(
        temp.init_project(temp.project(), &["--tools", "github-copilot"])
            .status
            .success()
    );
    let outside = temp.root.join("outside-former-skills");
    fs::create_dir_all(&outside).unwrap();
    fs::write(outside.join("keep.txt"), "outside\n").unwrap();
    let former = temp.project().join(".github/skills");
    fs::create_dir_all(former.parent().unwrap()).unwrap();
    symlink(&outside, &former).unwrap();
    let out = temp.run(&["compat", "openspec", "update", "--force"]);
    assert!(out.status.success(), "{}{}", text(&out), stderr(&out));
    assert!(
        temp.project()
            .join(".agents/skills/openspec-propose/SKILL.md")
            .is_file()
    );
    assert_eq!(
        fs::read_to_string(outside.join("keep.txt")).unwrap(),
        "outside\n"
    );
    assert_eq!(fs::read_link(&former).unwrap(), outside);

    // An escaping linked target is still a tool failure and refuses mutation.
    let temp = Temp::new();
    assert!(
        temp.init_project(temp.project(), &["--tools", "claude"])
            .status
            .success()
    );
    let claude_dir = temp.project().join(".claude");
    let outside = temp.root.join("outside-linked-target");
    fs::rename(&claude_dir, &outside).unwrap();
    fs::write(outside.join("keep.txt"), "outside\n").unwrap();
    symlink(&outside, &claude_dir).unwrap();
    let config_before = fs::read(temp.project().join("openspec/config.yaml")).unwrap();
    let out = temp.run(&["compat", "openspec", "update", "--force"]);
    assert_eq!(out.status.code(), Some(1), "{}{}", text(&out), stderr(&out));
    assert!(
        text(&out).contains("Path is outside the allowed directory: "),
        "stdout: {} stderr: {}",
        text(&out),
        stderr(&out)
    );
    assert_eq!(
        fs::read(temp.project().join("openspec/config.yaml")).unwrap(),
        config_before
    );
    assert_eq!(
        fs::read_to_string(outside.join("keep.txt")).unwrap(),
        "outside\n"
    );
    assert_eq!(fs::read_link(&claude_dir).unwrap(), outside);
}

fn entry_names(root: &Path) -> Vec<String> {
    let mut names: Vec<String> = fs::read_dir(root)
        .map(|entries| {
            entries
                .flatten()
                .map(|entry| entry.file_name().to_string_lossy().into_owned())
                .collect()
        })
        .unwrap_or_default();
    names.sort();
    names
}

fn dir_names(root: &Path) -> Vec<String> {
    let mut names: Vec<String> = fs::read_dir(root)
        .map(|entries| {
            entries
                .flatten()
                .filter(|entry| entry.file_type().map(|kind| kind.is_dir()).unwrap_or(false))
                .map(|entry| entry.file_name().to_string_lossy().into_owned())
                .collect()
        })
        .unwrap_or_default();
    names.sort();
    names
}

#[test]
fn former_own_skills_clean_for_core_and_zero_workflow_profiles() {
    let seed_former = |temp: &Temp| {
        let former = temp
            .project()
            .join(".cursor/skills/openspec-propose/SKILL.md");
        fs::create_dir_all(former.parent().unwrap()).unwrap();
        fs::write(&former, "legacy cursor copy\n").unwrap();
        former
    };
    let seed_note = |temp: &Temp| {
        let note = temp.project().join(".cursor/skills/mine/note.txt");
        fs::create_dir_all(note.parent().unwrap()).unwrap();
        fs::write(&note, "my notes\n").unwrap();
        note
    };

    // Core init cleans the former-own OpenSpec folder and keeps user files.
    let temp = Temp::new();
    let former = seed_former(&temp);
    let note = seed_note(&temp);
    let out = temp.init_project(temp.project(), &["--tools", "cursor"]);
    assert!(out.status.success(), "{}{}", text(&out), stderr(&out));
    assert!(!former.exists(), "former OpenSpec folder removed on init");
    assert_eq!(fs::read_to_string(&note).unwrap(), "my notes\n");
    assert!(temp.project().join(".cursor/skills").is_dir());
    assert!(
        temp.project()
            .join(".agents/skills/openspec-propose/SKILL.md")
            .is_file()
    );

    // Core update --force performs the same cleanup.
    fs::create_dir_all(former.parent().unwrap()).unwrap();
    fs::write(&former, "legacy again\n").unwrap();
    let out = temp.run(&["compat", "openspec", "update", "--force"]);
    assert!(out.status.success(), "{}{}", text(&out), stderr(&out));
    assert!(!former.exists(), "former OpenSpec folder removed on update");
    assert_eq!(fs::read_to_string(&note).unwrap(), "my notes\n");
    assert!(temp.project().join(".cursor/skills").is_dir());

    // Empty former-own parents are pruned when no user files remain.
    let temp = Temp::new();
    let former = seed_former(&temp);
    let out = temp.init_project(temp.project(), &["--tools", "cursor"]);
    assert!(out.status.success(), "{}{}", text(&out), stderr(&out));
    assert!(!former.exists());
    assert!(
        !temp.project().join(".cursor").exists(),
        "empty .cursor/skills and .cursor are pruned"
    );

    // Zero-workflow init cleans the former-own OpenSpec folder too.
    let temp = Temp::new();
    temp.global_config("{\"featureFlags\":{},\"profile\":\"custom\",\"workflows\":[]}");
    let former = seed_former(&temp);
    let note = seed_note(&temp);
    let out = temp.init_project(temp.project(), &["--tools", "cursor"]);
    assert!(out.status.success(), "{}{}", text(&out), stderr(&out));
    assert!(!former.exists());
    assert_eq!(fs::read_to_string(&note).unwrap(), "my notes\n");
    assert!(
        !temp
            .project()
            .join(".agents/skills/openspec-propose")
            .exists()
    );

    // Zero-workflow update --force cleans shared and former-own skills.
    let temp = Temp::new();
    assert!(
        temp.init_project(temp.project(), &["--tools", "cursor"])
            .status
            .success()
    );
    let former = seed_former(&temp);
    let note = seed_note(&temp);
    temp.global_config("{\"featureFlags\":{},\"profile\":\"custom\",\"workflows\":[]}");
    let out = temp.run(&["compat", "openspec", "update", "--force"]);
    assert!(out.status.success(), "{}{}", text(&out), stderr(&out));
    assert!(!former.exists());
    assert_eq!(fs::read_to_string(&note).unwrap(), "my notes\n");
    assert!(
        !temp
            .project()
            .join(".agents/skills/openspec-propose")
            .exists()
    );
    assert!(!temp.project().join(".agents").exists());
}

#[test]
fn move_cleanup_prune_does_not_follow_symlinked_parent() {
    let temp = Temp::new();
    fs::create_dir_all(temp.project().join(".agents/skills")).unwrap();
    fs::write(
        temp.project().join(".agents/skills/.openspec-target"),
        "cursor\n",
    )
    .unwrap();
    let outside = temp.root.join("outside-cursor-prune");
    fs::create_dir_all(outside.join("skills")).unwrap();
    let cursor_link = temp.project().join(".cursor");
    symlink(&outside, &cursor_link).unwrap();
    let out = temp.run(&[
        "compat", "openspec", "init", "--scope", "global", "--tools", "cursor",
    ]);
    assert!(out.status.success(), "{}{}", text(&out), stderr(&out));
    assert!(
        outside.join("skills").is_dir(),
        "pruning must not follow .cursor into outside/skills"
    );
    assert_eq!(fs::read_link(&cursor_link).unwrap(), outside);
    assert!(temp.canonical_skill("openspec-propose").is_file());
}

#[test]
fn profile_override_keeps_saved_custom_workflows() {
    let custom = "{\"featureFlags\":{},\"profile\":\"custom\",\"workflows\":[\"propose\"]}";
    // Global: install with saved custom, then repeat with --profile custom.
    let temp = Temp::new();
    temp.global_config(custom);
    let out = temp.run(&["compat", "openspec", "init", "--tools", "claude"]);
    assert!(out.status.success(), "{}{}", text(&out), stderr(&out));
    assert_eq!(
        dir_names(&temp.canonical()),
        vec!["openspec".to_owned(), "openspec-propose".to_owned()]
    );
    let out = temp.run(&[
        "compat",
        "openspec",
        "init",
        "--scope",
        "global",
        "--tools",
        "claude",
        "--profile",
        "custom",
    ]);
    assert!(out.status.success(), "{}{}", text(&out), stderr(&out));
    let output = text(&out);
    assert!(
        output.contains("2 skills in ~/.agents/skills/ for every project on this machine"),
        "{output}"
    );
    assert!(!output.contains("Removed"), "{output}");
    assert_eq!(
        dir_names(&temp.canonical()),
        vec!["openspec".to_owned(), "openspec-propose".to_owned()]
    );
    assert_eq!(fs::read_to_string(temp.config_path()).unwrap(), custom);

    // Project: --profile custom keeps saved workflows and installs only 2 skills.
    let temp = Temp::new();
    temp.global_config(custom);
    let out = temp.init_project(
        temp.project(),
        &["--tools", "claude", "--profile", "custom"],
    );
    assert!(out.status.success(), "{}{}", text(&out), stderr(&out));
    let project = temp.project();
    assert_eq!(
        dir_names(&project.join(".agents/skills")),
        vec!["openspec".to_owned(), "openspec-propose".to_owned()]
    );
    assert_eq!(
        entry_names(&project.join(".claude/skills")),
        vec!["openspec".to_owned(), "openspec-propose".to_owned()]
    );
    assert!(text(&out).contains("2 skills in .agents/skills/ (also in .claude/skills/)"));

    // Saved profile custom with no override still installs the saved workflows.
    let temp = Temp::new();
    temp.global_config(custom);
    let out = temp.init_project(temp.project(), &["--tools", "claude"]);
    assert!(out.status.success(), "{}{}", text(&out), stderr(&out));
    assert_eq!(
        dir_names(&temp.project().join(".agents/skills")),
        vec!["openspec".to_owned(), "openspec-propose".to_owned()]
    );
}

#[test]
fn extend_mode_migration_precedes_generation_for_skills_and_commands() {
    // Released pre-list shared skill migrates custom propose before generation.
    let temp = Temp::new();
    let openspec = temp.project().join("openspec");
    fs::create_dir_all(&openspec).unwrap();
    fs::write(openspec.join("config.yaml"), "schema: spec-driven\n").unwrap();
    let propose = temp
        .project()
        .join(".agents/skills/openspec-propose/SKILL.md");
    fs::create_dir_all(propose.parent().unwrap()).unwrap();
    fs::write(&propose, fixture("i17/codex-agents-skill-propose.md")).unwrap();
    let out = temp.init_project(temp.project(), &["--tools", "claude"]);
    assert!(out.status.success(), "{}{}", text(&out), stderr(&out));
    let saved: serde_json::Value =
        serde_json::from_str(&fs::read_to_string(temp.config_path()).unwrap()).unwrap();
    assert_eq!(saved["profile"], "custom");
    assert_eq!(saved["workflows"], serde_json::json!(["propose"]));
    assert_eq!(
        dir_names(&temp.project().join(".agents/skills")),
        vec!["openspec".to_owned(), "openspec-propose".to_owned()]
    );
    assert_eq!(
        entry_names(&temp.project().join(".claude/skills")),
        vec!["openspec".to_owned(), "openspec-propose".to_owned()]
    );
    let output = text(&out);
    assert!(
        output.contains("Migrated: custom profile with 1 workflows"),
        "{output}"
    );
    assert!(
        output.contains("2 skills in .agents/skills/ (also in .claude/skills/)"),
        "{output}"
    );

    // Commands-only extend project migrates explore without injecting propose.
    let temp = Temp::new();
    let openspec = temp.project().join("openspec");
    fs::create_dir_all(&openspec).unwrap();
    fs::write(openspec.join("config.yaml"), "schema: spec-driven\n").unwrap();
    let command = temp.project().join(".claude/commands/opsx/explore.md");
    fs::create_dir_all(command.parent().unwrap()).unwrap();
    fs::write(&command, "# explore\n").unwrap();
    let out = temp.init_project(temp.project(), &["--tools", "claude"]);
    assert!(out.status.success(), "{}{}", text(&out), stderr(&out));
    let saved: serde_json::Value =
        serde_json::from_str(&fs::read_to_string(temp.config_path()).unwrap()).unwrap();
    assert_eq!(saved["profile"], "custom");
    assert_eq!(saved["workflows"], serde_json::json!(["explore"]));
    assert_eq!(
        dir_names(&temp.project().join(".agents/skills")),
        vec!["openspec".to_owned(), "openspec-explore".to_owned()]
    );
    assert!(
        !temp
            .project()
            .join(".agents/skills/openspec-propose")
            .exists()
    );
    assert_eq!(fs::read_to_string(&command).unwrap(), "# explore\n");
    let output = text(&out);
    assert!(
        output.contains("Kept 1 command file that does not match what OpenSpec generated"),
        "{output}"
    );
    assert!(
        output.contains("Done. Run 'openspec config profile' to configure your workflows."),
        "{output}"
    );
    assert!(!output.contains("Start your first change:"), "{output}");
}

#[test]
fn extend_mode_migration_write_failure_stops_before_generation() {
    if unsafe { libc_geteuid() } == 0 {
        return;
    }
    let temp = Temp::new();
    let openspec = temp.project().join("openspec");
    fs::create_dir_all(&openspec).unwrap();
    fs::write(openspec.join("config.yaml"), "schema: spec-driven\n").unwrap();
    let propose = temp
        .project()
        .join(".agents/skills/openspec-propose/SKILL.md");
    fs::create_dir_all(propose.parent().unwrap()).unwrap();
    fs::write(&propose, fixture("i17/codex-agents-skill-propose.md")).unwrap();
    temp.global_config("{\"featureFlags\":{}}");
    let config_dir = temp.config_path().parent().unwrap().to_path_buf();
    fs::set_permissions(&config_dir, fs::Permissions::from_mode(0o500)).unwrap();
    let out = temp.init_project(temp.project(), &["--tools", "claude"]);
    fs::set_permissions(&config_dir, fs::Permissions::from_mode(0o755)).unwrap();
    assert_eq!(out.status.code(), Some(1), "{}{}", text(&out), stderr(&out));
    assert!(
        stderr(&out).contains("Permission denied"),
        "{}",
        stderr(&out)
    );
    assert_eq!(
        fs::read_to_string(temp.config_path()).unwrap(),
        "{\"featureFlags\":{}}"
    );
    assert!(!temp.project().join(".claude/skills").exists());
    assert!(!temp.project().join(".agents/skills/openspec").exists());
}

#[test]
fn update_exact_core_migration_classifies_partial_core_custom() {
    // Dry-run and real update classify missing propose as custom, write the
    // custom config and do not restore propose.
    let temp = Temp::new();
    assert!(
        temp.init_project(temp.project(), &["--tools", "claude"])
            .status
            .success()
    );
    let propose = temp.project().join(".agents/skills/openspec-propose");
    fs::remove_dir_all(&propose).unwrap();
    let dry = temp.run(&["compat", "openspec", "update", "--dry-run", "--json"]);
    assert!(dry.status.success(), "{}{}", text(&dry), stderr(&dry));
    let plan = json(&dry);
    let changes = plan["changes"].as_array().unwrap();
    assert!(
        changes.iter().any(|change| change["path"]
            .as_str()
            .is_some_and(|path| path.ends_with("config/openspec/config.json"))),
        "{plan}"
    );
    assert!(
        !changes
            .iter()
            .any(|change| change["path"] == ".agents/skills/openspec-propose/SKILL.md"),
        "{plan}"
    );
    assert!(
        !temp.config_path().exists(),
        "dry run does not write config"
    );
    let out = temp.run(&["compat", "openspec", "update"]);
    assert!(out.status.success(), "{}{}", text(&out), stderr(&out));
    let saved: serde_json::Value =
        serde_json::from_str(&fs::read_to_string(temp.config_path()).unwrap()).unwrap();
    assert_eq!(saved["profile"], "custom");
    assert_eq!(
        saved["workflows"],
        serde_json::json!(["explore", "apply", "update", "sync", "archive"])
    );
    assert!(
        !propose.exists(),
        "partial core does not restore the missing propose skill"
    );

    // Switch preview uses the same custom workflows and removes propose from
    // the machine-wide set instead of restoring it.
    let temp = Temp::new();
    let uses_global = temp.project_dir("uses-global");
    assert!(
        temp.run_in(
            &uses_global,
            &["compat", "openspec", "init", "--tools", "claude"]
        )
        .status
        .success()
    );
    let team = temp.project_dir("team");
    assert!(
        temp.init_project(&team, &["--tools", "claude"])
            .status
            .success()
    );
    fs::write(team.join("openspec/config.yaml"), "schema: spec-driven\n").unwrap();
    fs::remove_dir_all(team.join(".agents/skills/openspec-propose")).unwrap();
    let plan = temp.run_in(
        &team,
        &["compat", "openspec", "update", "--dry-run", "--json"],
    );
    assert!(plan.status.success(), "{}{}", text(&plan), stderr(&plan));
    let value = json(&plan);
    assert!(
        value["changes"]
            .as_array()
            .unwrap()
            .iter()
            .any(|change| change["path"]
                .as_str()
                .is_some_and(|path| path.ends_with("config/openspec/config.json"))),
        "{value}"
    );
    let global_changes = value["globalSkills"]["changes"].as_array().unwrap();
    assert!(
        global_changes.iter().any(|change| change["path"]
            .as_str()
            .is_some_and(|path| path.starts_with("~/.agents/skills/openspec-propose/"))
            && change["action"] == "delete"),
        "{value}"
    );
    assert!(
        !global_changes
            .iter()
            .any(|change| change["path"].as_str().is_some_and(|path| path
                .starts_with("~/.agents/skills/openspec-propose/")
                && change["action"] == "add")),
        "{value}"
    );
}

#[test]
fn restart_hint_uses_only_affected_successful_tools() {
    // Project init: non-restart claude gets no hint; cursor gets one.
    let temp = Temp::new();
    let out = temp.init_project(temp.project(), &["--tools", "claude"]);
    assert!(out.status.success(), "{}{}", text(&out), stderr(&out));
    assert!(!text(&out).contains("Restart your IDE to refresh skills."));
    let temp = Temp::new();
    let out = temp.init_project(temp.project(), &["--tools", "cursor"]);
    assert!(out.status.success(), "{}{}", text(&out), stderr(&out));
    assert!(text(&out).contains("Restart your IDE to refresh skills."));

    // Update: only non-restart claude updated => no hint even with cursor configured.
    let temp = Temp::new();
    assert!(
        temp.init_project(temp.project(), &["--tools", "claude,cursor"])
            .status
            .success()
    );
    let claude_command = temp.project().join(".claude/commands/opsx/propose.md");
    fs::create_dir_all(claude_command.parent().unwrap()).unwrap();
    fs::write(
        &claude_command,
        integrations::adapters::current_commands()
            .get("claude")
            .and_then(|paths| paths.get(".claude/commands/opsx/propose.md"))
            .unwrap(),
    )
    .unwrap();
    let out = temp.run(&["compat", "openspec", "update"]);
    assert!(out.status.success(), "{}{}", text(&out), stderr(&out));
    assert!(
        !text(&out).contains("Restart your IDE to refresh skills."),
        "{}",
        text(&out)
    );
    assert!(!claude_command.exists());

    // Update: cursor updated => restart hint.
    let temp = Temp::new();
    assert!(
        temp.init_project(temp.project(), &["--tools", "claude,cursor"])
            .status
            .success()
    );
    let cursor_command = temp.project().join(".cursor/commands/opsx-propose.md");
    fs::create_dir_all(cursor_command.parent().unwrap()).unwrap();
    fs::write(
        &cursor_command,
        integrations::adapters::current_commands()
            .get("cursor")
            .and_then(|paths| paths.get(".cursor/commands/opsx-propose.md"))
            .unwrap(),
    )
    .unwrap();
    let out = temp.run(&["compat", "openspec", "update"]);
    assert!(out.status.success(), "{}{}", text(&out), stderr(&out));
    assert!(
        text(&out).contains("Restart your IDE to refresh skills."),
        "{}",
        text(&out)
    );
    assert!(!cursor_command.exists());
}

#[test]
fn move_custom_profile_output_reports_effective_workflows() {
    // Propose-only custom move reports 11 missing workflows and propose start hint.
    let temp = Temp::new();
    let cursor_skill = temp
        .project()
        .join(".cursor/skills/openspec-propose/SKILL.md");
    fs::create_dir_all(cursor_skill.parent().unwrap()).unwrap();
    fs::write(&cursor_skill, "legacy cursor skill\n").unwrap();
    let out = temp.run(&["compat", "openspec", "init", "--scope", "global"]);
    assert!(out.status.success(), "{}{}", text(&out), stderr(&out));
    let output = text(&out);
    assert!(output.contains("Getting started:"), "{output}");
    assert!(
        output.contains("  Start your first change: /openspec-propose \"your idea\""),
        "{output}"
    );
    assert!(
        output.contains(
            "Note: 11 more workflows are available (explore, new, continue, apply, update, ff, sync, archive, bulk-archive, verify, onboard)."
        ),
        "{output}"
    );
    assert!(
        output.contains("Add them with `openspec config profile`."),
        "{output}"
    );
    assert!(!output.contains("Note: 6 more workflows"), "{output}");

    // New-only custom move advertises new and omits it from missing workflows.
    let temp = Temp::new();
    let cursor_skill = temp
        .project()
        .join(".cursor/skills/openspec-new-change/SKILL.md");
    fs::create_dir_all(cursor_skill.parent().unwrap()).unwrap();
    fs::write(&cursor_skill, "legacy cursor skill\n").unwrap();
    let out = temp.run(&["compat", "openspec", "init", "--scope", "global"]);
    assert!(out.status.success(), "{}{}", text(&out), stderr(&out));
    let output = text(&out);
    assert!(
        output.contains("  Start your first change: /openspec-new-change \"your idea\""),
        "{output}"
    );
    assert!(
        output.contains(
            "Note: 11 more workflows are available (propose, explore, continue, apply, update, ff, sync, archive, bulk-archive, verify, onboard)."
        ),
        "{output}"
    );
}

#[test]
fn mixed_legacy_command_directory_prints_kept_line() {
    let temp = Temp::new();
    assert!(
        temp.init_project(temp.project(), &["--tools", "claude"])
            .status
            .success()
    );
    let dir = temp.project().join(".claude/commands/openspec");
    fs::create_dir_all(&dir).unwrap();
    fs::write(dir.join("proposal.md"), fixture("i15-released-command.md")).unwrap();
    fs::write(dir.join("custom.md"), "mine\n").unwrap();
    let out = temp.run(&["compat", "openspec", "update", "--force"]);
    assert!(out.status.success(), "{}{}", text(&out), stderr(&out));
    assert!(!dir.join("proposal.md").exists());
    assert_eq!(fs::read_to_string(dir.join("custom.md")).unwrap(), "mine\n");
    let output = text(&out);
    assert!(output.contains("Cleaned up legacy files:"), "{output}");
    assert!(
        output.contains("  ✓ Removed .claude/commands/openspec/proposal.md"),
        "{output}"
    );
    assert!(
        output.contains("  • Kept .claude/commands/openspec/custom.md (not created by OpenSpec)"),
        "{output}"
    );
}
