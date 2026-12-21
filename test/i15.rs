//! I15 OpenSpec local replacement: shim, router, scope config, update asks,
//! legacy consent, doctor health, skip_specs rendering and explicit-null YAML.
#![allow(clippy::too_many_arguments)]

mod compat_helpers {
    use std::{
        fs,
        path::{Path, PathBuf},
        process::{Command, Output},
        sync::atomic::{AtomicUsize, Ordering},
    };

    static NEXT: AtomicUsize = AtomicUsize::new(0);

    #[cfg(unix)]
    pub fn write_executable(path: &Path, bytes: &[u8]) {
        use std::{
            io::Write,
            process::{Command, Stdio},
        };
        // Create executable targets outside this multithreaded test process:
        // another test thread's fork can briefly inherit an open write
        // descriptor and make our exec fail with ETXTBSY on Linux.
        let mut child = Command::new("sh")
            .args(["-c", "umask 022 && cat > \"$1\" && chmod 755 \"$1\"", "sh"])
            .arg(path)
            .stdin(Stdio::piped())
            .spawn()
            .unwrap();
        child.stdin.take().unwrap().write_all(bytes).unwrap();
        assert!(
            child.wait().unwrap().success(),
            "failed to create executable {}",
            path.display()
        );
    }

    #[cfg(unix)]
    pub fn copy_executable(from: &Path, to: &Path) {
        use std::{os::unix::fs::PermissionsExt, process::Command};
        let status = Command::new("cp").arg(from).arg(to).status().unwrap();
        assert!(
            status.success(),
            "failed to copy executable to {}",
            to.display()
        );
        fs::set_permissions(to, fs::Permissions::from_mode(0o755)).unwrap();
    }

    #[cfg(not(unix))]
    pub fn copy_executable(from: &Path, to: &Path) {
        fs::copy(from, to).unwrap();
    }

    pub struct Temp(pub PathBuf);

    impl Temp {
        pub fn new() -> Self {
            let path = std::env::temp_dir().join(format!(
                "pentapro-i15-{}-{}",
                std::process::id(),
                NEXT.fetch_add(1, Ordering::Relaxed)
            ));
            fs::create_dir_all(path.join("home")).unwrap();
            fs::create_dir_all(path.join("project")).unwrap();
            Self(path)
        }

        pub fn project(&self) -> PathBuf {
            self.0.join("project")
        }

        pub fn home(&self) -> PathBuf {
            self.0.join("home")
        }

        pub fn run(&self, args: &[&str]) -> Output {
            self.run_in(&self.project(), args)
        }

        pub fn run_in(&self, cwd: &Path, args: &[&str]) -> Output {
            let mut command = Command::new(env!("CARGO_BIN_EXE_pro5"));
            command
                .current_dir(cwd)
                .env("HOME", self.home())
                .env("OPENSPEC_SKILLS_SCOPE", "project")
                .env("OPENSPEC_TELEMETRY", "0")
                .env("OPENSPEC_NO_UPDATE_CHECK", "1")
                .env("OPENSPEC_NO_COMPLETIONS", "1")
                .env("XDG_CONFIG_HOME", self.home().join(".config"))
                .env("XDG_DATA_HOME", self.home().join(".local/share"))
                .env("USERPROFILE", self.home())
                .env("APPDATA", self.home().join("AppData/Roaming"))
                .env("LOCALAPPDATA", self.home().join("AppData/Local"))
                .env_remove("CI")
                .env_remove("OPEN_SPEC_INTERACTIVE")
                .args(args);
            command.output().unwrap()
        }

        pub fn config(&self, body: &str) {
            fs::create_dir_all(self.project().join("openspec")).unwrap();
            fs::write(self.project().join("openspec/config.yaml"), body).unwrap();
        }

        pub fn init_project(&self, extra: &[&str]) -> Output {
            let mut args = vec!["compat", "openspec", "init", "--tools", "claude"];
            args.extend_from_slice(extra);
            self.run(&args)
        }
    }

    impl Drop for Temp {
        fn drop(&mut self) {
            fs::remove_dir_all(&self.0).ok();
        }
    }

    pub fn text(out: &Output) -> String {
        String::from_utf8_lossy(&out.stdout).into_owned()
    }

    pub fn stderr(out: &Output) -> String {
        String::from_utf8_lossy(&out.stderr).into_owned()
    }

    pub fn json(out: &Output) -> serde_json::Value {
        serde_json::from_slice(&out.stdout).unwrap_or_else(|error| {
            panic!(
                "invalid JSON ({error}); stdout={:?} stderr={:?}",
                text(out),
                stderr(out)
            )
        })
    }

    pub fn list_files(root: &Path) -> Vec<String> {
        fn walk(base: &Path, current: &Path, out: &mut Vec<String>) {
            let Ok(entries) = fs::read_dir(current) else {
                return;
            };
            for entry in entries.flatten() {
                let path = entry.path();
                let kind = entry.file_type().unwrap();
                if kind.is_dir() {
                    walk(base, &path, out);
                } else if kind.is_file() {
                    out.push(
                        path.strip_prefix(base)
                            .unwrap()
                            .to_string_lossy()
                            .replace('\\', "/"),
                    );
                }
            }
        }
        let mut out = Vec::new();
        walk(root, root, &mut out);
        out.sort();
        out
    }

    pub fn tree_bytes(root: &Path) -> Vec<(String, Vec<u8>)> {
        fn walk(base: &Path, current: &Path, out: &mut Vec<(String, Vec<u8>)>) {
            let Ok(entries) = fs::read_dir(current) else {
                return;
            };
            let mut children: Vec<_> = entries.flatten().collect();
            children.sort_by_key(|entry| entry.file_name());
            for entry in children {
                let path = entry.path();
                let relative = path
                    .strip_prefix(base)
                    .unwrap()
                    .to_string_lossy()
                    .replace('\\', "/");
                let metadata = fs::symlink_metadata(&path).unwrap();
                if metadata.file_type().is_symlink() {
                    out.push((
                        relative,
                        format!("link:{}", fs::read_link(&path).unwrap().display()).into_bytes(),
                    ));
                } else if metadata.is_dir() {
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
}
use compat_helpers::{Temp, json, list_files, stderr, text, tree_bytes};

#[cfg(unix)]
#[path = "support/mod.rs"]
mod support;

const RELEASED_COMMAND: &str = include_str!("fixtures/i15-released-command.md");
const RELEASED_CLAUDE_BLOCK: &str = include_str!("fixtures/i15-released-claude-block.md");

const LEGACY_NOTE: &str = "Legacy OpenSpec artifacts were found. Update cleans them up only with --force or when you confirm at a terminal, so this plan leaves them alone; --dry-run --force lists that cleanup.";
const LEGACY_WARNING: &str =
    "⚠ Run with --force to auto-cleanup legacy files, or run interactively.";
const SKIP_WARNING: &str = "This change declares skip_specs: true in .openspec.yaml (no spec-level behavior changes), so this artifact is skipped.\nDo not create spec files - they will conflict with that marker. If requirements now change, remove skip_specs from .openspec.yaml and rerun this command.";

fn temp() -> Temp {
    Temp::new()
}

#[test]
fn shim_forwards_success_failure_stdin_and_missing_sibling() {
    let t = temp();
    let out = t.run(&["compat", "openspec", "--version"]);
    assert!(out.status.success());
    assert_eq!(text(&out), "2.4.1\n");

    let shim = std::process::Command::new(env!("CARGO_BIN_EXE_openspec"))
        .arg("-V")
        .output()
        .unwrap();
    assert!(shim.status.success());
    assert_eq!(String::from_utf8_lossy(&shim.stdout), "2.4.1\n");

    let failing = std::process::Command::new(env!("CARGO_BIN_EXE_openspec"))
        .arg("bogus-command")
        .output()
        .unwrap();
    let direct = t.run(&["compat", "openspec", "bogus-command"]);
    assert!(!failing.status.success());
    assert_eq!(failing.status.code(), direct.status.code());
    assert_eq!(failing.stdout, direct.stdout);
    assert_eq!(failing.stderr, direct.stderr);

    let copy = t.0.join("isolated");
    std::fs::create_dir(&copy).unwrap();
    let isolated = copy.join(format!("openspec{}", std::env::consts::EXE_SUFFIX));
    compat_helpers::copy_executable(
        std::path::Path::new(env!("CARGO_BIN_EXE_openspec")),
        &isolated,
    );
    let out = std::process::Command::new(&isolated)
        .arg("--version")
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(1));
    assert!(out.stdout.is_empty());
    assert!(String::from_utf8_lossy(&out.stderr).contains("could not run sibling pro5 binary"));
    assert_eq!(
        std::fs::read_dir(&copy).unwrap().count(),
        1,
        "no files created on failure"
    );

    let native = t.run(&["--version"]);
    assert_eq!(text(&native), "pro5 1.1.0\n");

    #[cfg(unix)]
    {
        use std::{
            io::Write,
            process::{Command, Stdio},
        };
        let fake = t.0.join("fake-sibling");
        std::fs::create_dir(&fake).unwrap();
        let shim = fake.join("openspec");
        compat_helpers::copy_executable(
            std::path::Path::new(env!("CARGO_BIN_EXE_openspec")),
            &shim,
        );
        let sibling = fake.join("pro5");
        compat_helpers::write_executable(
            &sibling,
            b"#!/bin/sh\nprintf '%s\\n' \"$*\" >&2\ncat\nexit 7\n",
        );
        let mut child = Command::new(&shim)
            .args(["list", "--json"])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        child
            .stdin
            .take()
            .unwrap()
            .write_all(b"from-stdin\n")
            .unwrap();
        let out = child.wait_with_output().unwrap();
        assert_eq!(out.status.code(), Some(7));
        assert_eq!(String::from_utf8_lossy(&out.stdout), "from-stdin\n");
        assert_eq!(
            String::from_utf8_lossy(&out.stderr),
            "compat openspec list --json\n"
        );
    }
}

#[test]
fn router_installs_for_nonempty_profiles_and_removes_for_empty_profile() {
    let t = temp();
    let out = t.init_project(&["--scope", "project"]);
    assert!(out.status.success(), "{} {}", text(&out), stderr(&out));
    let project = t.project();
    let router_files = list_files(&project.join(".agents/skills/openspec"));
    assert_eq!(
        router_files,
        vec![
            "SKILL.md",
            "references/answers.md",
            "references/project-config.md",
            "references/where-things-stand.md"
        ]
    );
    assert!(project.join(".claude/skills/openspec/SKILL.md").exists());
    assert!(text(&out).contains("7 skills in .agents/skills/ (also in .claude/skills/)"));
    assert!(text(&out).contains(
        "Saved \"skillsScope: project\". Commit openspec/config.yaml to share this choice with your team."
    ));

    let custom = temp();
    let config = custom.home().join(".config/openspec/config.json");
    std::fs::create_dir_all(config.parent().unwrap()).unwrap();
    std::fs::write(
        &config,
        "{\"featureFlags\":{},\"profile\":\"custom\",\"workflows\":[\"explore\"]}\n",
    )
    .unwrap();
    let out = custom.init_project(&["--scope", "project"]);
    assert!(out.status.success(), "{} {}", text(&out), stderr(&out));
    assert!(
        custom
            .project()
            .join(".agents/skills/openspec/SKILL.md")
            .exists()
    );
    assert!(
        custom
            .project()
            .join(".agents/skills/openspec-explore/SKILL.md")
            .exists()
    );

    let empty = temp();
    let config = empty.home().join(".config/openspec/config.json");
    std::fs::create_dir_all(config.parent().unwrap()).unwrap();
    std::fs::write(
        &config,
        "{\"featureFlags\":{},\"profile\":\"custom\",\"workflows\":[]}\n",
    )
    .unwrap();
    let out = empty.init_project(&["--scope", "project"]);
    assert!(out.status.success(), "{} {}", text(&out), stderr(&out));
    assert!(!empty.project().join(".agents/skills").exists());
    assert!(!text(&out).contains("7 skills in .agents/skills/"));

    // Non-empty custom workflows that already name only router (or an unknown
    // id) still get the router skill; router is removed only at zero workflows.
    for workflows in [r#"["router"]"#, r#"["router","explore"]"#, r#"["unknown"]"#] {
        let custom = temp();
        let config = custom.home().join(".config/openspec/config.json");
        std::fs::create_dir_all(config.parent().unwrap()).unwrap();
        std::fs::write(
            &config,
            format!("{{\"featureFlags\":{{}},\"profile\":\"custom\",\"workflows\":{workflows}}}\n"),
        )
        .unwrap();
        let out = custom.init_project(&["--scope", "project"]);
        assert!(
            out.status.success(),
            "{workflows}: {} {}",
            text(&out),
            stderr(&out)
        );
        let project = custom.project();
        let skill_dirs: Vec<String> = std::fs::read_dir(project.join(".agents/skills"))
            .unwrap()
            .flatten()
            .map(|entry| entry.file_name().to_string_lossy().into_owned())
            .collect();
        assert!(
            skill_dirs.iter().any(|name| name == "openspec"),
            "{workflows}: {skill_dirs:?}"
        );
        if workflows == r#"["router","explore"]"# {
            assert!(skill_dirs.iter().any(|name| name == "openspec-explore"));
        }
    }

    // Update from a non-empty profile to empty removes router and skills.
    let shrink = temp();
    let config = shrink.home().join(".config/openspec/config.json");
    std::fs::create_dir_all(config.parent().unwrap()).unwrap();
    std::fs::write(
        &config,
        "{\"featureFlags\":{},\"profile\":\"custom\",\"workflows\":[\"explore\"]}\n",
    )
    .unwrap();
    let out = shrink.init_project(&["--scope", "project"]);
    assert!(out.status.success(), "{} {}", text(&out), stderr(&out));
    assert!(
        shrink
            .project()
            .join(".agents/skills/openspec/SKILL.md")
            .exists()
    );
    std::fs::write(
        &config,
        "{\"featureFlags\":{},\"profile\":\"custom\",\"workflows\":[]}\n",
    )
    .unwrap();
    let out = shrink.run(&["compat", "openspec", "update"]);
    assert!(out.status.success(), "{} {}", text(&out), stderr(&out));
    assert!(!shrink.project().join(".agents/skills/openspec").exists());
    assert!(
        !shrink
            .project()
            .join(".agents/skills/openspec-explore")
            .exists()
    );
}

#[test]
fn router_refreshes_stale_extra_and_preserves_current_and_user_copies() {
    let t = temp();
    t.init_project(&["--scope", "project"]);
    let project = t.project();
    // Stale router + extra reference triggers whole-folder replacement.
    let router = project.join(".agents/skills/openspec");
    std::fs::write(router.join("SKILL.md"), "stale\n").unwrap();
    std::fs::write(router.join("references/without-skills.md"), "old\n").unwrap();
    let out = t.run(&["compat", "openspec", "update"]);
    assert!(out.status.success(), "{} {}", text(&out), stderr(&out));
    assert_eq!(
        list_files(&router),
        vec![
            "SKILL.md",
            "references/answers.md",
            "references/project-config.md",
            "references/where-things-stand.md"
        ]
    );
    assert_eq!(
        std::fs::read_to_string(router.join("SKILL.md")).unwrap(),
        include_str!("../src/compat/integrations/assets/skills/openspec/SKILL.md")
    );

    // Lone extra in a current shared skill is preserved and reported up to date.
    let shared_skill = project.join(".agents/skills/openspec-propose");
    std::fs::create_dir_all(shared_skill.join("references")).unwrap();
    std::fs::write(shared_skill.join("references/user-own.md"), "mine\n").unwrap();
    let out = t.run(&["compat", "openspec", "update"]);
    assert!(out.status.success(), "{} {}", text(&out), stderr(&out));
    assert!(shared_skill.join("references/user-own.md").exists());
    assert!(text(&out).contains("All 1 tool(s) up to date"));

    // Current linked real copy + lone extra is preserved/up-to-date.
    let link = project.join(".claude/skills/openspec-propose");
    std::fs::remove_dir_all(&link).unwrap();
    let copy_from = project.join(".agents/skills/openspec-propose");
    copy_dir(&copy_from, &link);
    std::fs::create_dir_all(link.join("references")).unwrap();
    std::fs::write(link.join("references/user-own.md"), "mine\n").unwrap();
    let out = t.run(&["compat", "openspec", "update"]);
    assert!(out.status.success(), "{} {}", text(&out), stderr(&out));
    assert!(link.is_dir() && !link.is_symlink());
    assert!(link.join("references/user-own.md").exists());
    assert!(text(&out).contains("up to date"));

    // Edited real copy is a declared safety divergence: preserved + drift.
    std::fs::write(link.join("SKILL.md"), "my own linked edit\n").unwrap();
    let out = t.run(&["compat", "openspec", "update"]);
    assert!(out.status.success(), "{} {}", text(&out), stderr(&out));
    assert_eq!(
        std::fs::read_to_string(link.join("SKILL.md")).unwrap(),
        "my own linked edit\n"
    );
    assert!(text(&out).contains("skill files differ from the generated content"));
}

#[test]
fn linked_copy_preserves_edited_references_and_non_regular_expected_files() {
    // Edited non-SKILL file in a linked real copy is a user copy: preserve it.
    let edited = temp();
    edited.init_project(&["--scope", "project"]);
    let project = edited.project();
    let link = project.join(".claude/skills/openspec");
    std::fs::remove_dir_all(&link).unwrap();
    copy_dir(&project.join(".agents/skills/openspec"), &link);
    let reference = link.join("references/answers.md");
    std::fs::write(&reference, "MY IMPORTANT EDIT\n").unwrap();
    let out = edited.run(&["compat", "openspec", "update"]);
    assert!(out.status.success(), "{} {}", text(&out), stderr(&out));
    assert!(link.is_dir() && !link.is_symlink());
    assert_eq!(
        std::fs::read_to_string(&reference).unwrap(),
        "MY IMPORTANT EDIT\n"
    );
    assert!(
        text(&out).contains("skill files differ from the generated content"),
        "{}",
        text(&out)
    );

    // Missing expected reference is generated output refresh: replace copy with link.
    let missing = temp();
    missing.init_project(&["--scope", "project"]);
    let project = missing.project();
    let link = project.join(".claude/skills/openspec");
    std::fs::remove_dir_all(&link).unwrap();
    copy_dir(&project.join(".agents/skills/openspec"), &link);
    std::fs::remove_file(link.join("references/answers.md")).unwrap();
    let out = missing.run(&["compat", "openspec", "update"]);
    assert!(out.status.success(), "{} {}", text(&out), stderr(&out));
    #[cfg(unix)]
    assert!(std::fs::read_link(&link).is_ok());
    #[cfg(windows)]
    assert!(link.is_dir() && !link.is_symlink());
    assert!(link.join("references/answers.md").is_file());

    // Non-regular expected file is user-owned and preserved unchanged.
    let non_regular = temp();
    non_regular.init_project(&["--scope", "project"]);
    let project = non_regular.project();
    let link = project.join(".claude/skills/openspec");
    std::fs::remove_dir_all(&link).unwrap();
    copy_dir(&project.join(".agents/skills/openspec"), &link);
    let reference = link.join("references/answers.md");
    std::fs::remove_file(&reference).unwrap();
    std::fs::create_dir(&reference).unwrap();
    std::fs::write(reference.join("mine.txt"), "mine\n").unwrap();
    let out = non_regular.run(&["compat", "openspec", "update"]);
    assert!(out.status.success(), "{} {}", text(&out), stderr(&out));
    assert!(link.is_dir() && !link.is_symlink());
    assert_eq!(
        std::fs::read_to_string(reference.join("mine.txt")).unwrap(),
        "mine\n"
    );
    assert!(
        text(&out).contains("skill files differ from the generated content"),
        "{}",
        text(&out)
    );

    // Unreadable expected file also classifies as user-owned and is preserved.
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let unreadable = temp();
        unreadable.init_project(&["--scope", "project"]);
        let project = unreadable.project();
        let link = project.join(".claude/skills/openspec");
        std::fs::remove_dir_all(&link).unwrap();
        copy_dir(&project.join(".agents/skills/openspec"), &link);
        let reference = link.join("references/answers.md");
        std::fs::set_permissions(&reference, std::fs::Permissions::from_mode(0o000)).unwrap();
        let out = unreadable.run(&["compat", "openspec", "update"]);
        assert!(out.status.success(), "{} {}", text(&out), stderr(&out));
        assert!(link.is_dir() && !link.is_symlink());
        assert!(
            text(&out).contains("skill files differ from the generated content"),
            "{}",
            text(&out)
        );
        std::fs::set_permissions(&reference, std::fs::Permissions::from_mode(0o644)).unwrap();
    }
}

fn copy_dir(from: &std::path::Path, to: &std::path::Path) {
    std::fs::create_dir_all(to).unwrap();
    for entry in std::fs::read_dir(from).unwrap() {
        let entry = entry.unwrap();
        let target = to.join(entry.file_name());
        if entry.file_type().unwrap().is_dir() {
            copy_dir(&entry.path(), &target);
        } else {
            std::fs::copy(entry.path(), &target).unwrap();
        }
    }
}

#[test]
fn init_saves_scope_for_fresh_configs_and_preserves_ordinary_config_bytes() {
    let t = temp();
    let out = t.init_project(&["--scope", "project"]);
    assert!(out.status.success(), "{} {}", text(&out), stderr(&out));
    let config = std::fs::read_to_string(t.project().join("openspec/config.yaml")).unwrap();
    assert!(
        config.starts_with("schema: spec-driven\nskillsScope: project\n\n# Project context"),
        "{config}"
    );

    let lang = temp();
    let out = lang.init_project(&["--scope", "project", "--language", "Spanish"]);
    assert!(out.status.success(), "{} {}", text(&out), stderr(&out));
    let config = std::fs::read_to_string(lang.project().join("openspec/config.yaml")).unwrap();
    assert!(
        config.contains(
            "context: |\n  Language: Spanish\n  All artifacts must be written in Spanish.\n  Keep OpenSpec structural headings and SHALL/MUST keywords in English.\nskillsScope: project\n\n# Per-artifact rules"
        ),
        "{config}"
    );

    let existing = temp();
    existing.config("\u{feff}schema: spec-driven\r\n# keep\r\n");
    let out = existing.init_project(&["--scope", "project"]);
    assert!(out.status.success(), "{} {}", text(&out), stderr(&out));
    assert_eq!(
        std::fs::read_to_string(existing.project().join("openspec/config.yaml")).unwrap(),
        "\u{feff}schema: spec-driven\r\n# keep\r\nskillsScope: project\r\n"
    );

    let yml = temp();
    std::fs::create_dir_all(yml.project().join("openspec")).unwrap();
    std::fs::write(
        yml.project().join("openspec/config.yml"),
        "schema: spec-driven\n",
    )
    .unwrap();
    let out = yml.init_project(&["--scope", "project"]);
    assert!(out.status.success(), "{} {}", text(&out), stderr(&out));
    assert_eq!(
        std::fs::read_to_string(yml.project().join("openspec/config.yml")).unwrap(),
        "schema: spec-driven\nskillsScope: project\n"
    );
    assert!(
        text(&out).contains(
            "Saved \"skillsScope: project\". Commit openspec/config.yml to share this choice with your team."
        ),
        "{}",
        text(&out)
    );
    assert!(
        !yml.run(&["compat", "openspec", "update"])
            .status
            .code()
            .is_some_and(|code| code != 0)
    );
}

#[test]
fn init_scope_config_edge_forms_and_nonfatal_failures() {
    for (body, expected) in [
        ("", "skillsScope: project\n"),
        ("  \n\n", "skillsScope: project\n"),
        ("# keep\n", "# keep\n\nskillsScope: project\n"),
        ("# keep\n\n", "# keep\n\nskillsScope: project\n"),
        ("# one\n# two\n", "# one\n# two\n\nskillsScope: project\n"),
    ] {
        let t = temp();
        t.config(body);
        let out = t.init_project(&["--scope", "project"]);
        assert!(out.status.success(), "{body:?}: {}", text(&out));
        assert_eq!(
            std::fs::read_to_string(t.project().join("openspec/config.yaml")).unwrap(),
            expected,
            "{body:?}"
        );
    }

    for body in [
        "{}\n",
        "{schema: spec-driven}\n",
        "{schema: spec-driven, skillsScope: global}\n",
    ] {
        let t = temp();
        t.config(body);
        let out = t.init_project(&["--scope", "project"]);
        assert!(out.status.success(), "{body:?}");
        assert!(text(&out).contains(
            "Could not save the skills location in openspec/config.yaml. The config uses YAML flow mapping syntax; rewrite it as a block mapping first."
        ), "{body:?}: {}", text(&out));
        assert!(text(&out).contains(
            "Update may ask again. To keep skills in this repo, set \"skillsScope: project\" by hand."
        ));
        assert_eq!(
            std::fs::read_to_string(t.project().join("openspec/config.yaml")).unwrap(),
            body
        );
        assert!(
            !std::fs::read_dir(t.project().join("openspec"))
                .unwrap()
                .flatten()
                .any(|entry| entry.file_name().to_string_lossy().ends_with(".tmp"))
        );
    }

    for (body, expected) in [
        (
            "schema: spec-driven\nskillsScope: global # team\n",
            "schema: spec-driven\nskillsScope: project # team\n",
        ),
        (
            "schema: spec-driven\nskillsScope: null\n",
            "schema: spec-driven\nskillsScope: project\n",
        ),
        (
            "schema: spec-driven\nskillsScope: [a, b]\n",
            "schema: spec-driven\nskillsScope: project\n",
        ),
        (
            "schema: spec-driven\nskillsScope: {a: b}\n",
            "schema: spec-driven\nskillsScope: project\n",
        ),
        (
            "schema: spec-driven\nskillsScope: !!null # note\n",
            "schema: spec-driven\nskillsScope: project # note\n",
        ),
    ] {
        let t = temp();
        t.config(body);
        let out = t.init_project(&["--scope", "project"]);
        assert!(out.status.success(), "{body:?}: {}", text(&out));
        assert_eq!(
            std::fs::read_to_string(t.project().join("openspec/config.yaml")).unwrap(),
            expected,
            "{body:?}"
        );
    }

    // Flow mapping already project is a no-op with no Saved line/write.
    let flow_project = temp();
    flow_project.config("{skillsScope: project}\n");
    let out = flow_project.init_project(&["--scope", "project"]);
    assert!(out.status.success());
    assert!(!text(&out).contains("Saved \"skillsScope: project\""));
    assert_eq!(
        std::fs::read_to_string(flow_project.project().join("openspec/config.yaml")).unwrap(),
        "{skillsScope: project}\n"
    );

    // Alias resolving to project is a no-op.
    let alias_project = temp();
    alias_project.config("base: &scope project\nskillsScope: *scope\nschema: spec-driven\n");
    let out = alias_project.init_project(&["--scope", "project"]);
    assert!(out.status.success());
    assert!(!text(&out).contains("Saved \"skillsScope: project\""));
    assert_eq!(
        std::fs::read_to_string(alias_project.project().join("openspec/config.yaml")).unwrap(),
        "base: &scope project\nskillsScope: *scope\nschema: spec-driven\n"
    );

    // Anchor/alias requiring a write fails non-fatally with guidance.
    let anchor = temp();
    let body = "base: &scope global\nskillsScope: *scope\nschema: spec-driven\n";
    anchor.config(body);
    let out = anchor.init_project(&["--scope", "project"]);
    assert!(out.status.success());
    let output = text(&out);
    assert!(output.contains(
        "Could not save the skills location in openspec/config.yaml. The skillsScope setting uses a YAML anchor or alias. Separate it from any linked settings first."
    ), "{output}");
    assert_eq!(
        std::fs::read_to_string(anchor.project().join("openspec/config.yaml")).unwrap(),
        body
    );

    // Non-mapping and bare document marker are non-fatal valid-mapping failures.
    for body in ["- item\n", "---\n"] {
        let t = temp();
        t.config(body);
        let out = t.init_project(&["--scope", "project"]);
        assert!(out.status.success(), "{body:?}");
        assert!(text(&out).contains(
            "Could not save the skills location in openspec/config.yaml. The config must be a valid YAML mapping."
        ), "{body:?}: {}", text(&out));
        assert_eq!(
            std::fs::read_to_string(t.project().join("openspec/config.yaml")).unwrap(),
            body
        );
    }

    // Planning-shaped root with unparseable config installs and reports guidance.
    let planning = temp();
    std::fs::create_dir_all(planning.project().join("openspec/specs")).unwrap();
    std::fs::write(
        planning.project().join("openspec/config.yaml"),
        "store: [\n",
    )
    .unwrap();
    let out = planning.init_project(&["--scope", "project"]);
    assert!(out.status.success(), "{} {}", text(&out), stderr(&out));
    assert!(
        planning
            .project()
            .join(".agents/skills/openspec/SKILL.md")
            .exists()
    );
    assert_eq!(
        std::fs::read_to_string(planning.project().join("openspec/config.yaml")).unwrap(),
        "store: [\n"
    );
    assert!(text(&out).contains(
        "Could not save the skills location in openspec/config.yaml. The config must be a valid YAML mapping."
    ));
    assert!(!text(&out).contains("Saved \"skillsScope: project\""));

    // No-planning-shape unparseable config remains a hard preflight refusal.
    let hard = temp();
    hard.config("store: [\n");
    let out = hard.init_project(&["--scope", "project"]);
    assert_eq!(out.status.code(), Some(1));
    assert!(stderr(&out).contains("store declaration"));
    assert!(!hard.project().join(".agents").exists());
}

#[test]
fn init_scope_skips_pointer_none_and_failed_tools_and_preserves_mode_and_readonly() {
    // Pointer repo with tools prints skipped line and preserves config.
    let pointer = temp();
    pointer.config("schema: spec-driven\nstore: team\n");
    let out = pointer.init_project(&["--scope", "project"]);
    assert!(out.status.success(), "{} {}", text(&out), stderr(&out));
    assert!(text(&out).contains(
        "Skipped saving the skills choice because this config points to an external store. Update may ask again."
    ));
    assert_eq!(
        std::fs::read_to_string(pointer.project().join("openspec/config.yaml")).unwrap(),
        "schema: spec-driven\nstore: team\n"
    );

    // Pointer repo with no tools omits the skipped line too.
    let pointer_none = temp();
    pointer_none.config("schema: spec-driven\nstore: team\n");
    let out = pointer_none.run(&[
        "compat", "openspec", "init", "--tools", "none", "--scope", "project",
    ]);
    assert!(out.status.success());
    assert!(!text(&out).contains("Skipped saving the skills choice"));

    // --tools none and omitted scope do not save.
    let none = temp();
    let out = none.run(&[
        "compat", "openspec", "init", "--tools", "none", "--scope", "project",
    ]);
    assert!(out.status.success());
    let config = std::fs::read_to_string(none.project().join("openspec/config.yaml")).unwrap();
    assert!(!config.contains("skillsScope"), "{config}");
    assert!(!text(&out).contains("Saved \"skillsScope: project\""));

    let omitted = temp();
    let out = omitted.run(&["compat", "openspec", "init", "--tools", "claude"]);
    assert!(out.status.success(), "{} {}", text(&out), stderr(&out));
    let config = std::fs::read_to_string(omitted.project().join("openspec/config.yaml")).unwrap();
    assert!(!config.contains("skillsScope"), "{config}");
    assert!(!text(&out).contains("Saved \"skillsScope: project\""));

    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        // Existing config mode preserved and no temp files remain.
        let mode = temp();
        mode.config("schema: spec-driven\n");
        let config_path = mode.project().join("openspec/config.yaml");
        std::fs::set_permissions(&config_path, std::fs::Permissions::from_mode(0o640)).unwrap();
        let out = mode.init_project(&["--scope", "project"]);
        assert!(out.status.success());
        assert_eq!(
            std::fs::metadata(&config_path)
                .unwrap()
                .permissions()
                .mode()
                & 0o777,
            0o640
        );
        assert!(
            !std::fs::read_dir(mode.project().join("openspec"))
                .unwrap()
                .flatten()
                .any(|entry| entry.file_name().to_string_lossy().ends_with(".tmp"))
        );
        if let Ok(status) = std::fs::read_to_string("/proc/self/status")
            && let Some(groups) = status.lines().find_map(|line| line.strip_prefix("Groups:"))
        {
            use std::os::unix::fs::{MetadataExt, chown};
            let gid = std::fs::metadata(&config_path).unwrap().gid();
            if let Some(other) = groups
                .split_whitespace()
                .filter_map(|value| value.parse::<u32>().ok())
                .find(|candidate| *candidate != gid)
            {
                let group = temp();
                group.config("schema: spec-driven\n");
                let group_path = group.project().join("openspec/config.yaml");
                if chown(&group_path, None, Some(other)).is_ok() {
                    let out = group.init_project(&["--scope", "project"]);
                    assert!(out.status.success(), "{} {}", text(&out), stderr(&out));
                    assert_eq!(std::fs::metadata(&group_path).unwrap().gid(), other);
                }
            }
        }

        // Read-only config fails non-fatally with guidance and unchanged bytes.
        let readonly = temp();
        readonly.config("schema: spec-driven\n");
        let config_path = readonly.project().join("openspec/config.yaml");
        std::fs::set_permissions(&config_path, std::fs::Permissions::from_mode(0o444)).unwrap();
        let out = readonly.init_project(&["--scope", "project"]);
        assert!(out.status.success(), "{} {}", text(&out), stderr(&out));
        assert!(text(&out).contains(
            "Could not save the skills location in openspec/config.yaml. The config is not writable."
        ));
        assert_eq!(
            std::fs::read_to_string(&config_path).unwrap(),
            "schema: spec-driven\n"
        );
        std::fs::set_permissions(&config_path, std::fs::Permissions::from_mode(0o644)).unwrap();

        // Failed tool setup suppresses persistence/Saved line.
        let failed = temp();
        let outside = failed.0.join("outside-claude");
        std::fs::create_dir_all(&outside).unwrap();
        std::os::unix::fs::symlink(&outside, failed.project().join(".claude")).unwrap();
        let out = failed.init_project(&["--scope", "project"]);
        assert_eq!(out.status.code(), Some(1));
        let config =
            std::fs::read_to_string(failed.project().join("openspec/config.yaml")).unwrap();
        assert!(!config.contains("skillsScope"), "{config}");
        assert!(!text(&out).contains("Saved \"skillsScope: project\""));
    }
}

#[test]
fn init_refuses_directory_at_config_path_and_preserves_files() {
    let t = temp();
    let project = t.project();
    let config_dir = project.join("openspec/config.yaml");
    std::fs::create_dir_all(&config_dir).unwrap();
    std::fs::write(config_dir.join("keep.txt"), "keep\n").unwrap();
    let out = t.init_project(&["--scope", "project"]);
    assert_eq!(
        out.status.code(),
        Some(1),
        "{} {}",
        text(&out),
        stderr(&out)
    );
    let err = stderr(&out);
    assert!(
        err.contains("non-regular") || err.contains("unsafe_path") || err.contains("outside"),
        "{err}"
    );
    assert!(config_dir.is_dir());
    assert_eq!(
        std::fs::read_to_string(config_dir.join("keep.txt")).unwrap(),
        "keep\n"
    );
    assert!(!project.join(".agents").exists());
    assert!(!project.join(".claude").exists());
}

#[test]
fn update_dry_run_asks_predicate_and_scope_prompt_decisions() {
    // Omitted scope + installed project skills => scope prompt due.
    let unsaved = temp();
    let out = unsaved.run(&["compat", "openspec", "init", "--tools", "claude"]);
    assert!(out.status.success(), "{} {}", text(&out), stderr(&out));
    let out = unsaved.run(&["compat", "openspec", "update", "--dry-run", "--json"]);
    assert!(out.status.success(), "{} {}", text(&out), stderr(&out));
    assert_eq!(json(&out)["asks"], true);
    let before = std::fs::read_to_string(unsaved.project().join("openspec/config.yaml")).unwrap();
    assert!(!before.contains("skillsScope"));
    // Noninteractive real update does not prompt or write scope.
    let out = unsaved.run(&["compat", "openspec", "update"]);
    assert!(out.status.success(), "{} {}", text(&out), stderr(&out));
    assert_eq!(
        std::fs::read_to_string(unsaved.project().join("openspec/config.yaml")).unwrap(),
        before
    );
    // Force clears asks.
    let out = unsaved.run(&[
        "compat",
        "openspec",
        "update",
        "--dry-run",
        "--json",
        "--force",
    ]);
    assert_eq!(json(&out)["asks"], false);

    // Saved project scope suppresses scope prompt.
    let saved = temp();
    saved.init_project(&["--scope", "project"]);
    let out = saved.run(&["compat", "openspec", "update", "--dry-run", "--json"]);
    assert_eq!(json(&out)["asks"], false);
    // Alias resolving to project also suppresses.
    saved.config("base: &scope project\nskillsScope: *scope\nschema: spec-driven\n");
    let out = saved.run(&["compat", "openspec", "update", "--dry-run", "--json"]);
    assert_eq!(json(&out)["asks"], false);

    // Devin condition contributes independently.
    let devin = temp();
    devin.init_project(&["--scope", "project"]);
    std::fs::create_dir_all(devin.project().join(".windsurf/skills/openspec-propose")).unwrap();
    let out = devin.run(&["compat", "openspec", "update", "--dry-run", "--json"]);
    assert_eq!(json(&out)["asks"], true);
    let out = devin.run(&[
        "compat",
        "openspec",
        "update",
        "--dry-run",
        "--json",
        "--force",
    ]);
    assert_eq!(json(&out)["asks"], false);

    // Target-only configured tool state still predicates own skills.
    let target = temp();
    std::fs::create_dir_all(target.project().join("openspec")).unwrap();
    std::fs::create_dir_all(target.project().join(".agents/skills")).unwrap();
    std::fs::write(
        target.project().join(".agents/skills/.openspec-target"),
        "claude\n",
    )
    .unwrap();
    target.config("schema: spec-driven\n");
    let out = target.run(&["compat", "openspec", "update", "--dry-run", "--json"]);
    assert_eq!(json(&out)["asks"], true);

    // Saved scope in a resolved store's config does not substitute for the update target's own config.
    let store_scope = temp();
    let store = make_store(&store_scope, "stores/team", "team", None);
    std::fs::write(
        store.join("openspec/config.yaml"),
        "schema: spec-driven\nskillsScope: project\n",
    )
    .unwrap();
    write_registry(&store_scope, &[("team", &store)]);
    std::fs::create_dir_all(store_scope.project().join(".agents/skills")).unwrap();
    std::fs::write(
        store_scope
            .project()
            .join(".agents/skills/.openspec-target"),
        "claude\n",
    )
    .unwrap();
    store_scope.config("schema: spec-driven\nstore: team\n");
    let out = store_scope.run(&["compat", "openspec", "update", "--dry-run", "--json"]);
    assert!(out.status.success(), "{} {}", text(&out), stderr(&out));
    assert_eq!(json(&out)["asks"], true);

    // No configured tools / no own skills => false.
    let none = temp();
    none.config("schema: spec-driven\n");
    let out = none.run(&["compat", "openspec", "update", "--dry-run", "--json"]);
    assert_eq!(json(&out)["asks"], false);
}

#[cfg(unix)]
#[test]
fn update_interactive_scope_prompt_accepts_declines_and_reports_save_failure() {
    if !support::script_available() {
        eprintln!(
            "SKIP update_interactive_scope_prompt_accepts_declines_and_reports_save_failure: script unavailable"
        );
        return;
    }
    let pty_update = |temp: &Temp, input: &str| {
        support::Pty::new(env!("CARGO_BIN_EXE_pro5"))
            .args(["compat", "openspec", "update"])
            .current_dir(temp.project())
            .env("HOME", temp.home())
            .env("OPENSPEC_TELEMETRY", "0")
            .env("OPENSPEC_NO_UPDATE_CHECK", "1")
            .env("OPENSPEC_NO_COMPLETIONS", "1")
            .env_remove("CI")
            .env_remove("OPEN_SPEC_INTERACTIVE")
            .env_remove("XDG_CONFIG_HOME")
            .env_remove("XDG_DATA_HOME")
            .input(input)
            .run()
    };

    let accept = temp();
    accept.run(&["compat", "openspec", "init", "--tools", "claude"]);
    let out = pty_update(&accept, "\n");
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let output = support::normalize_pty(&out.stdout);
    assert!(
        output.contains("Where should OpenSpec keep this project\u{2019}s skills?"),
        "{output}"
    );
    assert!(
        output.contains("1. Keep in this project   Keep the skills in this repo."),
        "{output}"
    );
    assert!(
        output.contains("2. Switch to global       Install the skills globally, for every project on this machine."),
        "{output}"
    );
    assert!(output.contains(
        "Saved \"skillsScope: project\". Commit openspec/config.yaml to share this choice with your team."
    ), "{output}");
    assert!(
        std::fs::read_to_string(accept.project().join("openspec/config.yaml"))
            .unwrap()
            .contains("skillsScope: project\n")
    );

    let decline = temp();
    decline.run(&["compat", "openspec", "init", "--tools", "claude"]);
    let before = std::fs::read_to_string(decline.project().join("openspec/config.yaml")).unwrap();
    let out = pty_update(&decline, "");
    assert!(!out.status.success());
    assert!(!support::normalize_pty(&out.stdout).contains("Saved \"skillsScope: project\""));
    assert!(
        format!(
            "{}{}",
            support::normalize_pty(&out.stdout),
            support::normalize_pty(&out.stderr)
        )
        .contains("Closed stdin")
    );
    assert_eq!(
        std::fs::read_to_string(decline.project().join("openspec/config.yaml")).unwrap(),
        before
    );

    let readonly = temp();
    readonly.run(&["compat", "openspec", "init", "--tools", "claude"]);
    let config = readonly.project().join("openspec/config.yaml");
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&config, std::fs::Permissions::from_mode(0o444)).unwrap();
    }
    let out = pty_update(&readonly, "\n");
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let output = support::normalize_pty(&out.stdout);
    assert!(output.contains(
        "Could not save the skills location in openspec/config.yaml. The config is not writable."
    ), "{output}");
    assert!(output.contains(
        "Update may ask again. To keep skills in this repo, set \"skillsScope: project\" by hand."
    ));
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&config, std::fs::Permissions::from_mode(0o644)).unwrap();
    }
}

#[cfg(unix)]
#[test]
fn update_interactive_scope_save_refuses_symlinked_managed_paths() {
    if !support::script_available() {
        eprintln!(
            "SKIP update_interactive_scope_save_refuses_symlinked_managed_paths: script unavailable"
        );
        return;
    }
    let pty_update = |temp: &Temp, input: &str| {
        support::Pty::new(env!("CARGO_BIN_EXE_pro5"))
            .args(["compat", "openspec", "update"])
            .current_dir(temp.project())
            .env("HOME", temp.home())
            .env("OPENSPEC_TELEMETRY", "0")
            .env("OPENSPEC_NO_UPDATE_CHECK", "1")
            .env("OPENSPEC_NO_COMPLETIONS", "1")
            .env_remove("CI")
            .env_remove("OPEN_SPEC_INTERACTIVE")
            .env_remove("XDG_CONFIG_HOME")
            .env_remove("XDG_DATA_HOME")
            .input(input)
            .run()
    };
    let guidance = |output: &str| {
        assert!(
            output.contains("Could not save the skills location in openspec/config.yaml."),
            "{output}"
        );
        assert!(
            output.contains(
                "Update may ask again. To keep skills in this repo, set \"skillsScope: project\" by hand."
            ),
            "{output}"
        );
    };

    // Symlinked project `openspec` directory pointing outside must not be written.
    let dir_link = temp();
    dir_link.run(&["compat", "openspec", "init", "--tools", "claude"]);
    let project = dir_link.project();
    let outside_dir = dir_link.0.join("outside-openspec");
    std::fs::rename(project.join("openspec"), &outside_dir).unwrap();
    std::os::unix::fs::symlink(&outside_dir, project.join("openspec")).unwrap();
    let before_dir = tree_bytes(&outside_dir);
    let before_project = tree_bytes(&project);
    let out = pty_update(&dir_link, "\n");
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let output = support::normalize_pty(&out.stdout);
    assert!(
        output.contains("Where should OpenSpec keep this project\u{2019}s skills?"),
        "{output}"
    );
    guidance(&output);
    assert_eq!(tree_bytes(&outside_dir), before_dir);
    assert_eq!(tree_bytes(&project), before_project);
    assert!(project.join("openspec").is_symlink());

    // Symlinked config.yaml leaf is neither followed nor replaced.
    let leaf_link = temp();
    leaf_link.run(&["compat", "openspec", "init", "--tools", "claude"]);
    let project = leaf_link.project();
    let config = project.join("openspec/config.yaml");
    let outside_config = leaf_link.0.join("outside-config.yaml");
    std::fs::rename(&config, &outside_config).unwrap();
    std::os::unix::fs::symlink(&outside_config, &config).unwrap();
    let before_config = std::fs::read(&outside_config).unwrap();
    let before_project = tree_bytes(&project);
    let out = pty_update(&leaf_link, "\n");
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let output = support::normalize_pty(&out.stdout);
    assert!(
        output.contains("Where should OpenSpec keep this project\u{2019}s skills?"),
        "{output}"
    );
    guidance(&output);
    assert_eq!(std::fs::read(&outside_config).unwrap(), before_config);
    assert_eq!(tree_bytes(&project), before_project);
    assert!(config.is_symlink());

    // Dangling config symlink is also refused without creating its target.
    let dangling = temp();
    dangling.run(&["compat", "openspec", "init", "--tools", "claude"]);
    let project = dangling.project();
    let config = project.join("openspec/config.yaml");
    std::fs::remove_file(&config).unwrap();
    let missing_target = dangling.0.join("missing-config.yaml");
    std::os::unix::fs::symlink(&missing_target, &config).unwrap();
    let before_project = tree_bytes(&project);
    let out = pty_update(&dangling, "\n");
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let output = support::normalize_pty(&out.stdout);
    guidance(&output);
    assert!(!missing_target.exists());
    assert_eq!(tree_bytes(&project), before_project);
    assert!(config.is_symlink());
}

// ── Helper builders for store/doctor/instructions/preset tests ───────────────

fn write_registry(temp: &Temp, entries: &[(&str, &std::path::Path)]) {
    let path = temp
        .home()
        .join(".local/share/openspec/stores/registry.yaml");
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    let mut body = String::from("version: 1\nstores:\n");
    for (id, root) in entries {
        body.push_str(&format!(
            "  {id}:\n    backend:\n      type: git\n      local_path: {}\n",
            root.display()
        ));
    }
    std::fs::write(path, body).unwrap();
}

fn make_store(temp: &Temp, relative: &str, id: &str, remote: Option<&str>) -> std::path::PathBuf {
    let root = temp.0.join(relative);
    std::fs::create_dir_all(root.join("openspec")).unwrap();
    std::fs::write(root.join("openspec/config.yaml"), "schema: spec-driven\n").unwrap();
    let metadata = root.join(".openspec-store/store.yaml");
    std::fs::create_dir_all(metadata.parent().unwrap()).unwrap();
    let mut body = format!("version: 1\nid: {id}\n");
    if let Some(remote) = remote {
        body.push_str(&format!("remote: {remote}\n"));
    }
    std::fs::write(metadata, body).unwrap();
    root
}

fn make_collection(temp: &Temp, name: &str) -> std::path::PathBuf {
    let dir = temp.project().join("collections").join(name);
    std::fs::create_dir_all(dir.join("presets")).unwrap();
    std::fs::write(dir.join("presets/one.yaml"), "schema: spec-driven\n").unwrap();
    dir
}

fn create_change(temp: &Temp, id: &str, metadata: Option<&str>, files: &[(&str, &str)]) {
    let dir = temp.project().join("openspec/changes").join(id);
    std::fs::create_dir_all(&dir).unwrap();
    if let Some(metadata) = metadata {
        std::fs::write(dir.join(".openspec.yaml"), metadata).unwrap();
    }
    for (relative, content) in files {
        let path = dir.join(relative);
        let parent = path.parent().unwrap();
        std::fs::create_dir_all(parent).unwrap();
        std::fs::write(path, content).unwrap();
    }
}

fn git(root: &std::path::Path, args: &[&str]) -> bool {
    let status = std::process::Command::new("git")
        .arg("-C")
        .arg(root)
        .args(args)
        .env("GIT_AUTHOR_NAME", "Test")
        .env("GIT_AUTHOR_EMAIL", "test@example.com")
        .env("GIT_COMMITTER_NAME", "Test")
        .env("GIT_COMMITTER_EMAIL", "test@example.com")
        .status();
    status.is_ok_and(|status| status.success())
}

// ── Update legacy all-or-nothing consent ─────────────────────────────────────

#[test]
fn update_legacy_mixed_consent_preserves_all_until_confirmed_or_forced() {
    let t = temp();
    t.init_project(&["--scope", "project"]);
    let project = t.project();
    std::fs::create_dir_all(project.join(".cursor/commands")).unwrap();
    std::fs::write(
        project.join(".cursor/commands/openspec-proposal.md"),
        "mine\n",
    )
    .unwrap();
    let dir = project.join(".claude/commands/openspec");
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("proposal.md"), RELEASED_COMMAND).unwrap();

    let out = t.run(&["compat", "openspec", "update", "--dry-run", "--json"]);
    assert!(out.status.success(), "{} {}", text(&out), stderr(&out));
    let value = json(&out);
    assert_eq!(value["asks"], true);
    assert!(
        value["notes"]
            .as_array()
            .unwrap()
            .iter()
            .any(|note| note["code"] == "legacy-artifacts" && note["message"] == LEGACY_NOTE),
        "{value}"
    );
    assert!(
        project
            .join(".cursor/commands/openspec-proposal.md")
            .exists()
    );
    assert!(dir.join("proposal.md").exists());

    let out = t.run(&["compat", "openspec", "update"]);
    assert!(out.status.success(), "{} {}", text(&out), stderr(&out));
    assert!(text(&out).contains(LEGACY_WARNING), "{}", text(&out));
    assert!(
        project
            .join(".cursor/commands/openspec-proposal.md")
            .exists()
    );
    assert!(dir.join("proposal.md").exists());

    let out = t.run(&["compat", "openspec", "update", "--force"]);
    assert!(out.status.success(), "{} {}", text(&out), stderr(&out));
    assert!(
        !project
            .join(".cursor/commands/openspec-proposal.md")
            .exists()
    );
    assert!(
        project.join(".cursor/commands").is_dir(),
        "file-based parent directory is not pruned"
    );
    assert!(!dir.exists(), "directory-based empty legacy dir pruned");
    assert!(project.join(".claude/commands").is_dir());
}

#[test]
fn update_legacy_released_only_auto_removes_and_project_md_only_consents() {
    let t = temp();
    t.init_project(&["--scope", "project"]);
    let project = t.project();
    let released = project.join(".cursor/commands/openspec-proposal.md");
    std::fs::create_dir_all(released.parent().unwrap()).unwrap();
    std::fs::write(&released, RELEASED_COMMAND).unwrap();
    let out = t.run(&["compat", "openspec", "update", "--dry-run", "--json"]);
    let value = json(&out);
    assert_eq!(value["asks"], false, "{value}");
    let out = t.run(&["compat", "openspec", "update"]);
    assert!(out.status.success(), "{} {}", text(&out), stderr(&out));
    assert!(!released.exists());
    assert!(project.join(".cursor/commands").is_dir());

    // project.md alone triggers consent and is never removed.
    let t = temp();
    t.init_project(&["--scope", "project"]);
    let project = t.project();
    let project_md = project.join("openspec/project.md");
    std::fs::write(&project_md, "# project context\n").unwrap();
    let out = t.run(&["compat", "openspec", "update", "--dry-run", "--json"]);
    assert!(out.status.success(), "{} {}", text(&out), stderr(&out));
    let value = json(&out);
    assert_eq!(value["asks"], true);
    assert!(
        value["notes"]
            .as_array()
            .unwrap()
            .iter()
            .any(|note| note["code"] == "legacy-artifacts" && note["message"] == LEGACY_NOTE),
        "{value}"
    );
    let out = t.run(&["compat", "openspec", "update"]);
    assert!(out.status.success(), "{} {}", text(&out), stderr(&out));
    assert!(text(&out).contains(LEGACY_WARNING));
    assert!(text(&out).contains("openspec/project.md"));
    assert_eq!(
        std::fs::read_to_string(&project_md).unwrap(),
        "# project context\n"
    );
    let out = t.run(&["compat", "openspec", "update", "--force"]);
    assert!(out.status.success());
    assert!(project_md.exists());

    // project.md + released removable set: released set auto-removes, asks false.
    let t = temp();
    t.init_project(&["--scope", "project"]);
    let project = t.project();
    std::fs::write(project.join("openspec/project.md"), "# project\n").unwrap();
    let file = project.join(".cursor/commands/openspec-proposal.md");
    std::fs::create_dir_all(file.parent().unwrap()).unwrap();
    std::fs::write(&file, RELEASED_COMMAND).unwrap();
    let out = t.run(&["compat", "openspec", "update", "--dry-run", "--json"]);
    assert_eq!(json(&out)["asks"], false);
    let out = t.run(&["compat", "openspec", "update"]);
    assert!(out.status.success(), "{} {}", text(&out), stderr(&out));
    assert!(!file.exists());
    assert!(project.join("openspec/project.md").exists());
}

#[cfg(unix)]
#[test]
fn update_legacy_file_patterns_ignore_non_regular_files() {
    use std::os::unix::fs::FileTypeExt;
    use std::os::unix::net::UnixListener;

    let t = temp();
    t.config("schema: spec-driven\nskillsScope: project\n");
    let exact_dir = t.project().join(".clinerules");
    std::fs::create_dir_all(&exact_dir).unwrap();
    let exact_socket = exact_dir.join("openspec-apply.md");
    let _exact = UnixListener::bind(&exact_socket).unwrap();
    let glob_dir = t.project().join(".cursor/commands");
    std::fs::create_dir_all(&glob_dir).unwrap();
    let glob_socket = glob_dir.join("openspec-proposal.md");
    let _glob = UnixListener::bind(&glob_socket).unwrap();

    let out = t.run(&["compat", "openspec", "update", "--dry-run", "--json"]);
    assert!(out.status.success(), "{} {}", text(&out), stderr(&out));
    let value = json(&out);
    assert_eq!(value["asks"], false, "{value}");
    assert!(
        !value["notes"]
            .as_array()
            .unwrap()
            .iter()
            .any(|note| note["code"] == "legacy-artifacts"),
        "{value}"
    );
    let out = t.run(&["compat", "openspec", "update", "--force"]);
    assert!(out.status.success(), "{} {}", text(&out), stderr(&out));
    assert!(
        std::fs::symlink_metadata(&exact_socket)
            .unwrap()
            .file_type()
            .is_socket()
    );
    assert!(
        std::fs::symlink_metadata(&glob_socket)
            .unwrap()
            .file_type()
            .is_socket()
    );
}

#[test]
fn update_legacy_marker_aware_dirs_empty_dirs_and_symlink_safety() {
    // Markerless same-name file is user content and is never removed.
    let t = temp();
    t.init_project(&["--scope", "project"]);
    let project = t.project();
    let dir = project.join(".claude/commands/openspec");
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("proposal.md"), "mine\n").unwrap();
    let out = t.run(&["compat", "openspec", "update", "--force"]);
    assert!(out.status.success(), "{} {}", text(&out), stderr(&out));
    assert_eq!(
        std::fs::read_to_string(dir.join("proposal.md")).unwrap(),
        "mine\n"
    );
    assert!(dir.exists());

    // Mixed directory: released managed marker file removed, user file and dir kept.
    let t = temp();
    t.init_project(&["--scope", "project"]);
    let project = t.project();
    let dir = project.join(".claude/commands/openspec");
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("proposal.md"), RELEASED_COMMAND).unwrap();
    std::fs::write(dir.join("custom.md"), "mine\n").unwrap();
    let out = t.run(&["compat", "openspec", "update"]);
    assert!(out.status.success(), "{} {}", text(&out), stderr(&out));
    assert!(!dir.join("proposal.md").exists());
    assert!(dir.join("custom.md").exists());

    // Empty detected directory (including .lingma) auto-prunes.
    let t = temp();
    t.init_project(&["--scope", "project"]);
    let project = t.project();
    std::fs::create_dir_all(project.join(".claude/commands/openspec")).unwrap();
    std::fs::create_dir_all(project.join(".lingma/commands/openspec")).unwrap();
    let out = t.run(&["compat", "openspec", "update", "--dry-run", "--json"]);
    assert_eq!(json(&out)["asks"], false);
    let out = t.run(&["compat", "openspec", "update"]);
    assert!(out.status.success(), "{} {}", text(&out), stderr(&out));
    assert!(!project.join(".claude/commands/openspec").exists());
    assert!(!project.join(".lingma/commands/openspec").exists());

    // Marker config and AGENTS rules: released block auto-strips; edited needs consent.
    let t = temp();
    t.init_project(&["--scope", "project"]);
    let project = t.project();
    std::fs::write(project.join("CLAUDE.md"), RELEASED_CLAUDE_BLOCK).unwrap();
    let out = t.run(&["compat", "openspec", "update", "--dry-run", "--json"]);
    assert_eq!(json(&out)["asks"], false);
    let out = t.run(&["compat", "openspec", "update"]);
    assert!(out.status.success(), "{} {}", text(&out), stderr(&out));
    assert!(project.join("CLAUDE.md").exists());
    assert!(
        !std::fs::read_to_string(project.join("CLAUDE.md"))
            .unwrap()
            .contains("<!-- OPENSPEC:START -->")
    );

    let t = temp();
    t.init_project(&["--scope", "project"]);
    let project = t.project();
    let edited = "user\n<!-- OPENSPEC:START -->\nmanaged\n<!-- OPENSPEC:END -->\n";
    std::fs::write(project.join("CLAUDE.md"), edited).unwrap();
    let out = t.run(&["compat", "openspec", "update", "--dry-run", "--json"]);
    assert_eq!(json(&out)["asks"], true);
    let out = t.run(&["compat", "openspec", "update"]);
    assert!(out.status.success());
    assert_eq!(
        std::fs::read_to_string(project.join("CLAUDE.md")).unwrap(),
        edited
    );
    let out = t.run(&["compat", "openspec", "update", "--force"]);
    assert!(out.status.success());
    assert_eq!(
        std::fs::read_to_string(project.join("CLAUDE.md")).unwrap(),
        "user\n"
    );

    // Symlinked legacy directory is preserved and never followed (Unix).
    #[cfg(unix)]
    {
        let t = temp();
        t.init_project(&["--scope", "project"]);
        let outside = t.0.join("outside-legacy");
        std::fs::create_dir_all(&outside).unwrap();
        std::fs::write(outside.join("openspec-proposal.md"), RELEASED_COMMAND).unwrap();
        std::fs::create_dir_all(t.project().join(".cursor")).unwrap();
        std::os::unix::fs::symlink(&outside, t.project().join(".cursor/commands")).unwrap();
        let out = t.run(&["compat", "openspec", "update", "--force"]);
        assert!(out.status.success(), "{} {}", text(&out), stderr(&out));
        assert!(outside.join("openspec-proposal.md").exists());
        assert!(t.project().join(".cursor/commands").is_symlink());
    }
}

#[test]
fn legacy_file_patterns_match_pinned_exact_allowlists() {
    let user_files = [
        ".clinerules/openspec-custom.md",
        ".kilocode/workflows/openspec-custom.md",
        ".kilocode/workflows/opsx-custom.md",
        ".qwen/commands/openspec-custom.md",
    ];
    let t = temp();
    t.init_project(&["--scope", "project"]);
    let project = t.project();
    for relative in user_files {
        let path = project.join(relative);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(&path, "user content\n").unwrap();
    }
    let out = t.run(&["compat", "openspec", "update", "--dry-run", "--json"]);
    assert!(out.status.success(), "{} {}", text(&out), stderr(&out));
    let value = json(&out);
    assert_eq!(value["asks"], false, "{value}");
    assert!(
        !value["notes"]
            .as_array()
            .unwrap()
            .iter()
            .any(|note| note["code"] == "legacy-artifacts"),
        "{value}"
    );
    let out = t.run(&["compat", "openspec", "update", "--force"]);
    assert!(out.status.success(), "{} {}", text(&out), stderr(&out));
    for relative in user_files {
        assert_eq!(
            std::fs::read_to_string(project.join(relative)).unwrap(),
            "user content\n",
            "{relative}"
        );
    }

    // Init unconditional cleanup preserves non-matching user files too.
    let init = temp();
    let project = init.project();
    for relative in user_files {
        let path = project.join(relative);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(&path, "user content\n").unwrap();
    }
    let out = init.init_project(&["--scope", "project"]);
    assert!(out.status.success(), "{} {}", text(&out), stderr(&out));
    for relative in user_files {
        assert_eq!(
            std::fs::read_to_string(project.join(relative)).unwrap(),
            "user content\n",
            "{relative}"
        );
    }

    // Exact upstream allowlist names are still detected and removed.
    let exact = temp();
    exact.init_project(&["--scope", "project"]);
    let project = exact.project();
    let exact_files = [
        ".clinerules/openspec-proposal.md",
        ".kilocode/workflows/opsx-propose.md",
        ".kilocode/workflows/openspec-proposal.md",
        ".qwen/commands/openspec-archive.md",
        ".clinerules/workflows/openspec-custom.md",
    ];
    for relative in exact_files {
        let path = project.join(relative);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(&path, RELEASED_COMMAND).unwrap();
    }
    let out = exact.run(&["compat", "openspec", "update", "--force"]);
    assert!(out.status.success(), "{} {}", text(&out), stderr(&out));
    for relative in exact_files {
        assert!(!project.join(relative).exists(), "{relative}");
    }
}

#[test]
fn update_legacy_agents_file_and_inline_marker_consent() {
    // Edited openspec/AGENTS.md is consent-gated and force-removed.
    let agents = temp();
    agents.init_project(&["--scope", "project"]);
    let project = agents.project();
    let agents_file = project.join("openspec/AGENTS.md");
    std::fs::write(&agents_file, "edited agents\n").unwrap();
    let out = agents.run(&["compat", "openspec", "update", "--dry-run", "--json"]);
    assert_eq!(json(&out)["asks"], true);
    let out = agents.run(&["compat", "openspec", "update"]);
    assert!(out.status.success(), "{} {}", text(&out), stderr(&out));
    assert_eq!(
        std::fs::read_to_string(&agents_file).unwrap(),
        "edited agents\n"
    );
    let out = agents.run(&["compat", "openspec", "update", "--force"]);
    assert!(out.status.success(), "{} {}", text(&out), stderr(&out));
    assert!(!agents_file.exists());

    // Inline-only markers trigger consent but own-line cleanup is a no-op.
    let inline = temp();
    inline.init_project(&["--scope", "project"]);
    let project = inline.project();
    let claude = project.join("CLAUDE.md");
    let content = "text <!-- OPENSPEC:START --> x <!-- OPENSPEC:END -->\n";
    std::fs::write(&claude, content).unwrap();
    let out = inline.run(&["compat", "openspec", "update", "--dry-run", "--json"]);
    assert_eq!(json(&out)["asks"], true);
    let out = inline.run(&["compat", "openspec", "update"]);
    assert!(out.status.success(), "{} {}", text(&out), stderr(&out));
    assert_eq!(std::fs::read_to_string(&claude).unwrap(), content);
    let out = inline.run(&["compat", "openspec", "update", "--force"]);
    assert!(out.status.success(), "{} {}", text(&out), stderr(&out));
    assert_eq!(std::fs::read_to_string(&claude).unwrap(), content);
}

// ── Doctor relationship health ───────────────────────────────────────────────

#[test]
fn doctor_reports_reference_health_registry_and_top_level_diagnostics() {
    let unresolved = temp();
    unresolved.config("schema: spec-driven\nreferences:\n  - ghost-store\n");
    let out = unresolved.run(&["compat", "openspec", "doctor", "--json"]);
    assert!(out.status.success(), "{} {}", text(&out), stderr(&out));
    let raw = text(&out);
    let value: serde_json::Value = serde_json::from_str(&raw).unwrap();
    assert_eq!(value["root"]["healthy"], true);
    assert!(value["store"].is_null());
    assert_eq!(value["references"][0]["store_id"], "ghost-store");
    assert_eq!(
        value["references"][0]["status"][0]["code"],
        "reference_unresolved"
    );
    assert!(value["references"][0].get("specs").is_none());
    assert!(value["references"][0].get("fetch").is_none());
    let human = unresolved.run(&["compat", "openspec", "doctor"]);
    assert!(text(&human).contains("References\n  - ghost-store:"));
    assert!(text(&human).contains("    Fix: "));

    // Corrupt registry: top-level diagnostic + per-reference blast radius.
    let corrupt = temp();
    corrupt.config("schema: spec-driven\nreferences:\n  - ghost-store\n");
    let registry = corrupt
        .home()
        .join(".local/share/openspec/stores/registry.yaml");
    std::fs::create_dir_all(registry.parent().unwrap()).unwrap();
    std::fs::write(&registry, ":[ broken\n").unwrap();
    let out = corrupt.run(&["compat", "openspec", "doctor", "--json"]);
    assert!(out.status.success());
    let value = json(&out);
    assert_eq!(
        value["status"][0]["code"],
        "relationship_registry_unreadable"
    );
    assert_eq!(value["status"][0]["target"], "relationships");
    assert_eq!(value["status"][0]["fix"], "Run: openspec store doctor");
    assert_eq!(
        value["references"][0]["status"][0]["code"],
        "reference_registry_unreadable"
    );

    // Both-shapes and malformed pointer top-level diagnostics on a real root.
    let both = temp();
    std::fs::create_dir_all(both.project().join("openspec/specs")).unwrap();
    both.config("schema: spec-driven\nstore: team\n");
    let out = both.run(&["compat", "openspec", "doctor", "--json"]);
    let value = json(&out);
    assert_eq!(value["root"]["healthy"], true);
    assert_eq!(value["status"][0]["code"], "root_pointer_ignored");
    assert!(
        value["status"][0]["message"]
            .as_str()
            .unwrap()
            .contains("declares store 'team'")
    );
    assert_eq!(value["status"][0]["target"], "relationships");

    let malformed = temp();
    std::fs::create_dir_all(malformed.project().join("openspec/specs")).unwrap();
    malformed.config("schema: spec-driven\nstore: [broken]\n");
    let out = malformed.run(&["compat", "openspec", "doctor", "--json"]);
    let value = json(&out);
    assert_eq!(value["status"][0]["code"], "root_pointer_invalid");
    assert!(
        value["status"][0]["message"]
            .as_str()
            .unwrap()
            .contains("cannot be used")
    );

    // Inert pointer declarations on resolved store root.
    let inert = temp();
    let store = make_store(&inert, "stores/team", "team", None);
    write_registry(&inert, &[("team", &store)]);
    let pointer = inert.0.join("pointer-repo");
    std::fs::create_dir_all(pointer.join("openspec")).unwrap();
    std::fs::write(
        pointer.join("openspec/config.yaml"),
        "store: team\nreferences:\n  - ghost-store\n",
    )
    .unwrap();
    let out = inert.run_in(&pointer, &["compat", "openspec", "doctor", "--json"]);
    assert!(out.status.success(), "{} {}", text(&out), stderr(&out));
    let value = json(&out);
    assert_eq!(value["root"]["source"], "declared");
    assert_eq!(
        value["root"]["path"],
        std::fs::canonicalize(&store).unwrap().display().to_string()
    );
    assert_eq!(value["status"][0]["code"], "pointer_declarations_inert");
    assert!(
        value["status"][0]["message"]
            .as_str()
            .unwrap()
            .contains("references")
    );
    assert_eq!(value["references"], serde_json::json!([]));

    // Self-reference omitted vs none declared.
    let store = make_store(&inert, "stores/self", "self", None);
    std::fs::write(
        store.join("openspec/config.yaml"),
        "schema: spec-driven\nreferences:\n  - self\n",
    )
    .unwrap();
    write_registry(&inert, &[("self", &store)]);
    let out = inert.run(&["compat", "openspec", "doctor", "--json", "--store", "self"]);
    assert!(out.status.success(), "{} {}", text(&out), stderr(&out));
    assert_eq!(json(&out)["references"], serde_json::json!([]));
    let human = inert.run(&["compat", "openspec", "doctor", "--store", "self"]);
    assert!(text(&human).contains("  (declared references all resolve to this root)"));
    assert!(!text(&human).contains("  (none declared)"));
}

#[test]
fn doctor_reports_store_remote_and_local_git_drift_with_json_key_order() {
    if !git(std::path::Path::new("/"), &["--version"]) {
        return;
    }
    let t = temp();
    let store = make_store(
        &t,
        "stores/team",
        "team",
        Some("https://canonical.example/repo.git"),
    );
    write_registry(&t, &[("team", &store)]);
    assert!(git(&store, &["init", "-b", "main"]));
    assert!(git(&store, &["config", "user.email", "test@example.com"]));
    assert!(git(&store, &["config", "user.name", "Test"]));
    assert!(git(&store, &["add", "-A"]));
    assert!(git(&store, &["commit", "-m", "base"]));
    assert!(git(
        &store,
        &["remote", "add", "origin", "https://origin.example/fork.git"]
    ));

    let out = t.run(&["compat", "openspec", "doctor", "--json", "--store", "team"]);
    assert!(out.status.success(), "{} {}", text(&out), stderr(&out));
    let raw = text(&out);
    let value: serde_json::Value = serde_json::from_str(&raw).unwrap();
    assert_eq!(value["store"]["id"], "team");
    assert_eq!(value["store"]["metadata"]["present"], true);
    assert_eq!(value["store"]["metadata"]["valid"], true);
    assert_eq!(
        value["store"]["metadata"]["remote"],
        "https://canonical.example/repo.git"
    );
    assert_eq!(
        value["store"]["origin_url"],
        "https://origin.example/fork.git"
    );
    assert_eq!(
        value["store"]["status"][0]["code"],
        "store_remote_divergence"
    );
    assert_eq!(value["store"]["status"][0]["severity"], "info");
    assert_eq!(value["store"]["status"][0]["target"], "store.metadata");
    assert!(value["store"].get("drift").is_none());

    // One commit behind upstream.
    assert!(git(&store, &["branch", "tracking"]));
    assert!(git(&store, &["checkout", "tracking"]));
    std::fs::write(store.join("upstream.txt"), "theirs\n").unwrap();
    assert!(git(&store, &["add", "-A"]));
    assert!(git(&store, &["commit", "-m", "advance upstream"]));
    assert!(git(&store, &["checkout", "main"]));
    assert!(git(
        &store,
        &["branch", "--set-upstream-to=tracking", "main"]
    ));

    let out = t.run(&["compat", "openspec", "doctor", "--json", "--store", "team"]);
    let raw = text(&out);
    let value: serde_json::Value = serde_json::from_str(&raw).unwrap();
    assert_eq!(value["store"]["drift"]["behind"], 1);
    assert_eq!(value["store"]["drift"]["ahead"], 0);
    assert!(
        raw.find("\"behind\": 1").unwrap() < raw.find("\"ahead\": 0").unwrap(),
        "{raw}"
    );
    let drift_status = value["store"]["status"]
        .as_array()
        .unwrap()
        .iter()
        .find(|status| status["code"] == "store_checkout_drift")
        .unwrap();
    assert!(
        drift_status["message"]
            .as_str()
            .unwrap()
            .contains("1 commit behind its upstream tracking branch")
    );
    let human = t.run(&["compat", "openspec", "doctor", "--store", "team"]);
    assert!(text(&human).contains("behind its upstream tracking branch"));

    // Diverge: local commit ahead as well.
    std::fs::write(store.join("local.txt"), "mine\n").unwrap();
    assert!(git(&store, &["add", "-A"]));
    assert!(git(&store, &["commit", "-m", "local work"]));
    let out = t.run(&["compat", "openspec", "doctor", "--json", "--store", "team"]);
    let value = json(&out);
    assert_eq!(value["store"]["drift"]["behind"], 1);
    assert_eq!(value["store"]["drift"]["ahead"], 1);
    let drift_status = value["store"]["status"]
        .as_array()
        .unwrap()
        .iter()
        .find(|status| status["code"] == "store_checkout_drift")
        .unwrap();
    let message = drift_status["message"].as_str().unwrap();
    assert!(message.contains("diverged"));
    assert!(message.contains("1 behind, 1 ahead"));

    // Away-only is quiet: drift object, no drift status.
    let ahead = temp();
    let store = make_store(&ahead, "stores/ahead", "ahead", None);
    write_registry(&ahead, &[("ahead", &store)]);
    assert!(git(&store, &["init", "-b", "main"]));
    assert!(git(&store, &["config", "user.email", "test@example.com"]));
    assert!(git(&store, &["config", "user.name", "Test"]));
    assert!(git(&store, &["add", "-A"]));
    assert!(git(&store, &["commit", "-m", "base"]));
    assert!(git(&store, &["branch", "tracking"]));
    assert!(git(
        &store,
        &["branch", "--set-upstream-to=tracking", "main"]
    ));
    std::fs::write(store.join("local.txt"), "mine\n").unwrap();
    assert!(git(&store, &["add", "-A"]));
    assert!(git(&store, &["commit", "-m", "local"]));
    let out = ahead.run(&["compat", "openspec", "doctor", "--json", "--store", "ahead"]);
    let value = json(&out);
    assert_eq!(value["store"]["drift"]["behind"], 0);
    assert_eq!(value["store"]["drift"]["ahead"], 1);
    assert_eq!(value["store"]["status"], serde_json::json!([]));

    // No upstream: drift omitted.
    let no_upstream = temp();
    let store = make_store(&no_upstream, "stores/base", "base", None);
    write_registry(&no_upstream, &[("base", &store)]);
    assert!(git(&store, &["init", "-b", "main"]));
    assert!(git(&store, &["config", "user.email", "test@example.com"]));
    assert!(git(&store, &["config", "user.name", "Test"]));
    assert!(git(&store, &["add", "-A"]));
    assert!(git(&store, &["commit", "-m", "base"]));
    let out = no_upstream.run(&["compat", "openspec", "doctor", "--json", "--store", "base"]);
    let value = json(&out);
    assert!(value["store"].get("drift").is_none(), "{value}");

    // Nested non-repo never inherits the enclosing repo's origin/drift.
    let nested = temp();
    let outer = nested.0.join("outer");
    std::fs::create_dir_all(&outer).unwrap();
    assert!(git(&outer, &["init", "-b", "main"]));
    assert!(git(&outer, &["config", "user.email", "test@example.com"]));
    assert!(git(&outer, &["config", "user.name", "Test"]));
    let store = make_store(&nested, "outer/sub/store", "sub", None);
    std::fs::write(outer.join("file.txt"), "x\n").unwrap();
    assert!(git(&outer, &["add", "-A"]));
    assert!(git(&outer, &["commit", "-m", "outer"]));
    assert!(git(
        &outer,
        &["remote", "add", "origin", "https://outer.example/repo.git"]
    ));
    write_registry(&nested, &[("sub", &store)]);
    let out = nested.run(&["compat", "openspec", "doctor", "--json", "--store", "sub"]);
    let value = json(&out);
    assert!(value["store"].get("origin_url").is_none(), "{value}");
    assert!(value["store"].get("drift").is_none(), "{value}");
    assert_eq!(value["store"]["status"], serde_json::json!([]));
}

#[test]
fn doctor_remote_sanitization_limits_failure_payload_and_read_only_tree() {
    let t = temp();
    let long_remote = format!("https://canonical.example/{}", "a".repeat(230));
    let store = make_store(&t, "stores/team", "team", Some(&long_remote));
    write_registry(&t, &[("team", &store)]);
    if git(std::path::Path::new("/"), &["--version"]) {
        assert!(git(&store, &["init", "-b", "main"]));
        assert!(git(&store, &["config", "user.email", "test@example.com"]));
        assert!(git(&store, &["config", "user.name", "Test"]));
        assert!(git(&store, &["add", "-A"]));
        assert!(git(&store, &["commit", "-m", "base"]));
        assert!(git(
            &store,
            &["remote", "add", "origin", "https://origin.example/fork.git"]
        ));
        let out = t.run(&["compat", "openspec", "doctor", "--json", "--store", "team"]);
        assert!(out.status.success(), "{} {}", text(&out), stderr(&out));
        let value = json(&out);
        let message = value["store"]["status"][0]["message"].as_str().unwrap();
        assert!(message.contains('…'), "{message}");
    }

    // Non-BMP boundary uses the documented Engine scalar-count helper limit.
    let non_bmp = temp();
    let emoji_remote = format!("https://x/{}", "😀".repeat(110));
    let store = make_store(&non_bmp, "stores/emoji", "emoji", Some(&emoji_remote));
    write_registry(&non_bmp, &[("emoji", &store)]);
    if git(std::path::Path::new("/"), &["--version"]) {
        assert!(git(&store, &["init", "-b", "main"]));
        assert!(git(&store, &["config", "user.email", "test@example.com"]));
        assert!(git(&store, &["config", "user.name", "Test"]));
        assert!(git(&store, &["add", "-A"]));
        assert!(git(&store, &["commit", "-m", "base"]));
        assert!(git(
            &store,
            &["remote", "add", "origin", "https://origin.example/fork.git"]
        ));
        let out = non_bmp.run(&["compat", "openspec", "doctor", "--json", "--store", "emoji"]);
        let value = json(&out);
        let message = value["store"]["status"][0]["message"].as_str().unwrap();
        assert!(message.contains(&emoji_remote), "{message}");
        assert!(!message.contains('…'), "{message}");
    }

    // Control-character remote uses the existing sanitize_inline collapse.
    let control = temp();
    let store = control.0.join("stores/ctrl");
    std::fs::create_dir_all(store.join("openspec")).unwrap();
    std::fs::write(store.join("openspec/config.yaml"), "schema: spec-driven\n").unwrap();
    let metadata = store.join(".openspec-store/store.yaml");
    std::fs::create_dir_all(metadata.parent().unwrap()).unwrap();
    std::fs::write(
        &metadata,
        "version: 1\nid: ctrl\nremote: \"https://control.example/a\\tb\\u0001c\"\n",
    )
    .unwrap();
    write_registry(&control, &[("ctrl", &store)]);
    if git(std::path::Path::new("/"), &["--version"]) {
        assert!(git(&store, &["init", "-b", "main"]));
        assert!(git(&store, &["config", "user.email", "test@example.com"]));
        assert!(git(&store, &["config", "user.name", "Test"]));
        assert!(git(&store, &["add", "-A"]));
        assert!(git(&store, &["commit", "-m", "base"]));
        assert!(git(
            &store,
            &["remote", "add", "origin", "https://origin.example/fork.git"]
        ));
        let out = control.run(&["compat", "openspec", "doctor", "--json", "--store", "ctrl"]);
        assert!(out.status.success(), "{} {}", text(&out), stderr(&out));
        let value = json(&out);
        let status = value["store"]["status"]
            .as_array()
            .unwrap()
            .iter()
            .find(|status| status["code"] == "store_remote_divergence")
            .unwrap();
        let message = status["message"].as_str().unwrap();
        assert!(
            message.contains("https://control.example/a b c"),
            "{message:?}"
        );
        assert!(
            !message.contains('\u{1}') && !message.contains('\t'),
            "{message:?}"
        );
    }

    // Failure payload shape/key order on a missing root.
    let empty = temp();
    let bare = empty.0.join("bare");
    std::fs::create_dir_all(&bare).unwrap();
    let before = tree_bytes(&empty.0);
    let out = empty.run_in(&bare, &["compat", "openspec", "doctor", "--json"]);
    assert_eq!(out.status.code(), Some(1));
    let raw = text(&out);
    let value: serde_json::Value = serde_json::from_str(&raw).unwrap();
    assert!(value["root"].is_null());
    assert!(value["store"].is_null());
    assert_eq!(value["references"], serde_json::json!([]));
    assert_eq!(value["status"][0]["code"], "no_openspec_root");
    let positions =
        ["\"root\"", "\"store\"", "\"references\"", "\"status\""].map(|key| raw.find(key).unwrap());
    assert!(positions.windows(2).all(|pair| pair[0] < pair[1]), "{raw}");
    let severity = raw.find("\"severity\": \"error\"").unwrap();
    let code = raw.find("\"code\": \"no_openspec_root\"").unwrap();
    let message = raw.find("\"message\"").unwrap();
    let target = raw.find("\"target\": \"openspec.root\"").unwrap();
    let fix = raw.find("\"fix\"").unwrap();
    assert!(severity < code && code < message && message < target && target < fix);
    assert_eq!(tree_bytes(&empty.0), before);

    // Existing --store-path option remains rejected with the pinned taxonomy.
    let out = empty.run_in(
        &bare,
        &[
            "compat",
            "openspec",
            "doctor",
            "--json",
            "--store-path",
            "/tmp/store",
        ],
    );
    assert_eq!(out.status.code(), Some(1));
    assert_eq!(json(&out)["status"][0]["code"], "store_path_not_supported");

    // Read-only healthy doctor leaves the project and registry trees untouched.
    let store = make_store(&empty, "stores/readonly", "readonly", None);
    write_registry(&empty, &[("readonly", &store)]);
    std::fs::write(
        store.join("openspec/config.yaml"),
        "schema: spec-driven\nreferences:\n  - missing-other\n",
    )
    .unwrap();
    let project_before = tree_bytes(&store);
    let home_before = tree_bytes(&empty.home());
    let out = empty.run(&[
        "compat", "openspec", "doctor", "--json", "--store", "readonly",
    ]);
    assert!(out.status.success(), "{} {}", text(&out), stderr(&out));
    assert_eq!(tree_bytes(&store), project_before);
    assert_eq!(tree_bytes(&empty.home()), home_before);
}

// ── skip_specs and blocked instructions rendering ────────────────────────────

#[test]
fn instructions_skip_specs_json_text_and_blocked_dependencies() {
    let t = temp();
    t.init_project(&["--scope", "project"]);
    create_change(
        &t,
        "demo",
        Some("schema: spec-driven\nskip_specs: true\n"),
        &[
            ("proposal.md", "# Proposal\n"),
            ("design.md", "# Design\n"),
            ("tasks.md", "- [ ] 1. Do it\n"),
        ],
    );
    let out = t.run(&[
        "compat",
        "openspec",
        "instructions",
        "specs",
        "--change",
        "demo",
        "--json",
    ]);
    assert!(out.status.success(), "{} {}", text(&out), stderr(&out));
    let raw = text(&out);
    let value: serde_json::Value = serde_json::from_str(&raw).unwrap();
    assert_eq!(value["skipped"], true);
    assert_eq!(value["warning"], SKIP_WARNING);
    let skipped_at = raw.find("\"skipped\"").unwrap();
    let warning_at = raw.find("\"warning\"").unwrap();
    let template_at = raw.find("\"template\"").unwrap();
    assert!(skipped_at < warning_at && warning_at < template_at, "{raw}");

    let out = t.run(&[
        "compat",
        "openspec",
        "instructions",
        "specs",
        "--change",
        "demo",
    ]);
    assert!(out.status.success(), "{} {}", text(&out), stderr(&out));
    let output = text(&out);
    assert!(
        output.contains(&format!(
            "<warning>\n{SKIP_WARNING}\n</warning>\n\n</artifact>"
        )),
        "{output}"
    );
    assert!(!output.contains("<task>"), "{output}");
    assert!(!output.contains("<template>"), "{output}");

    // Tasks depend on skipped specs (done+skipped) and design (done): no blocked warning.
    let out = t.run(&[
        "compat",
        "openspec",
        "instructions",
        "tasks",
        "--change",
        "demo",
        "--json",
    ]);
    assert!(out.status.success(), "{} {}", text(&out), stderr(&out));
    let value = json(&out);
    let dependencies = value["dependencies"].as_array().unwrap();
    let specs_dep = dependencies
        .iter()
        .find(|dep| dep["id"] == "specs")
        .unwrap();
    assert_eq!(specs_dep["done"], true);
    assert_eq!(specs_dep["skipped"], true);
    assert!(specs_dep.get("path").is_some());
    assert!(specs_dep.get("description").is_some());
    let design_dep = dependencies
        .iter()
        .find(|dep| dep["id"] == "design")
        .unwrap();
    assert_eq!(design_dep["done"], true);
    assert!(design_dep.get("skipped").is_none());

    let out = t.run(&[
        "compat",
        "openspec",
        "instructions",
        "tasks",
        "--change",
        "demo",
    ]);
    let output = text(&out);
    assert!(
        !output.contains("This artifact has unmet dependencies"),
        "{output}"
    );
    assert!(
        output.contains("<dependency id=\"specs\" status=\"skipped\">\n  <description>Skipped: the change declares skip_specs, so this artifact has no files to read.</description>\n</dependency>"),
        "{output}"
    );

    // Blocked non-skip artifact: missing dependency status and exact warning.
    create_change(&t, "blocked", Some("schema: spec-driven\n"), &[]);
    let out = t.run(&[
        "compat",
        "openspec",
        "instructions",
        "specs",
        "--change",
        "blocked",
    ]);
    assert!(out.status.success(), "{} {}", text(&out), stderr(&out));
    let output = text(&out);
    let warning = "<warning>\nThis artifact has unmet dependencies. Complete them first or proceed with caution.\nMissing: proposal\n</warning>\n\n";
    let warning_at = output.find(warning).unwrap();
    let task_at = output.find("<task>").unwrap();
    assert!(warning_at < task_at, "{output}");
    assert!(
        output.contains("<dependency id=\"proposal\" status=\"missing\">"),
        "{output}"
    );
    assert!(
        !output.contains("<dependency id=\"proposal\" status=\"pending\">"),
        "{output}"
    );

    // Non-skip JSON omits skipped/warning fields; status sees specs as skipped.
    let out = t.run(&[
        "compat",
        "openspec",
        "instructions",
        "proposal",
        "--change",
        "blocked",
        "--json",
    ]);
    let value = json(&out);
    assert!(value.get("skipped").is_none());
    assert!(value.get("warning").is_none());
    let out = t.run(&["compat", "openspec", "status", "--change", "demo", "--json"]);
    let status = json(&out);
    let specs = status["artifacts"]
        .as_array()
        .unwrap()
        .iter()
        .find(|artifact| artifact["id"] == "specs")
        .unwrap();
    assert_eq!(specs["status"], "skipped");
    let out = t.run(&[
        "compat",
        "openspec",
        "instructions",
        "apply",
        "--change",
        "demo",
        "--json",
    ]);
    assert!(out.status.success(), "{} {}", text(&out), stderr(&out));
    let apply = json(&out);
    if let Some(missing) = apply.get("missingArtifacts").and_then(|v| v.as_array()) {
        assert!(!missing.iter().any(|id| id == "specs"), "{apply}");
    }
}

// ── Explicit-null YAML presets ───────────────────────────────────────────────

#[test]
fn explicit_null_presets_accept_forms_preserve_bytes_and_reject_uppercase() {
    let forms = [
        (
            "same-line",
            "schema: spec-driven\npresets: !!null # tag\ncontext: stay\n",
            Some("  # tag"),
        ),
        (
            "next-line",
            "schema: spec-driven\npresets:\n  !!null\ncontext: stay\n",
            None,
        ),
        (
            "next-line-null-cap",
            "schema: spec-driven\npresets:\n  NULL\ncontext: stay\n",
            None,
        ),
        (
            "uri-lowercase",
            "schema: spec-driven\npresets: !<tag:yaml.org,2002:null>\ncontext: stay\n",
            None,
        ),
        (
            "null",
            "schema: spec-driven\npresets: null\ncontext: stay\n",
            None,
        ),
        (
            "null-cap",
            "schema: spec-driven\npresets: Null # note\ncontext: stay\n",
            Some("  # note"),
        ),
        (
            "tilde",
            "schema: spec-driven\npresets: ~\ncontext: stay\n",
            None,
        ),
        (
            "empty",
            "schema: spec-driven\npresets:\ncontext: stay\n",
            None,
        ),
        (
            "empty-inline-comment",
            "schema: spec-driven\npresets: # keep\ncontext: stay\n",
            Some("  # keep"),
        ),
        (
            "flow-empty",
            "schema: spec-driven\npresets: [] # keep\ncontext: stay\n",
            Some("  # keep"),
        ),
    ];
    for (label, body, comment) in forms {
        let t = temp();
        t.config(body);
        let collection = make_collection(&t, "base");
        let out = t.run(&["compat", "openspec", "list", "--json"]);
        assert!(
            out.status.success(),
            "{label}: {} {}",
            text(&out),
            stderr(&out)
        );
        let out = t.run(&[
            "compat",
            "openspec",
            "preset",
            "add",
            "one",
            "./collections/base",
        ]);
        assert!(
            out.status.success(),
            "{label}: {} {}",
            text(&out),
            stderr(&out)
        );
        let config = std::fs::read_to_string(t.project().join("openspec/config.yaml")).unwrap();
        assert!(
            config.contains("  - path: ../collections/base\n"),
            "{label}: {config}"
        );
        assert!(config.contains("    use: [one]\n"), "{label}: {config}");
        assert!(config.contains("context: stay\n"), "{label}: {config}");
        assert!(!config.contains("!!null"), "{label}: {config}");
        assert!(!config.contains("null>"), "{label}: {config}");
        if let Some(comment) = comment {
            assert!(
                config.contains(&format!("{comment}\n")),
                "{label}: {config}"
            );
        }
        let _ = collection;
    }

    // BOM + CRLF preserved for same-line and next-line explicit null.
    let t = temp();
    t.config("\u{feff}schema: spec-driven\r\npresets: !!null # tag\r\ncontext: stay\r\n");
    make_collection(&t, "base");
    let out = t.run(&[
        "compat",
        "openspec",
        "preset",
        "add",
        "one",
        "./collections/base",
    ]);
    assert!(out.status.success(), "{} {}", text(&out), stderr(&out));
    let bytes = std::fs::read(t.project().join("openspec/config.yaml")).unwrap();
    assert!(bytes.starts_with(b"\xef\xbb\xbf"));
    let config = String::from_utf8(bytes).unwrap();
    assert!(config.contains("\r\n  # tag\r\n"), "{config:?}");
    assert!(config.contains("context: stay\r\n"), "{config:?}");
    assert!(!config.contains("!!null"), "{config:?}");

    let t = temp();
    t.config("\u{feff}schema: spec-driven\r\npresets:\r\n  !!null\r\ncontext: stay\r\n");
    make_collection(&t, "base");
    let out = t.run(&[
        "compat",
        "openspec",
        "preset",
        "add",
        "one",
        "./collections/base",
    ]);
    assert!(out.status.success(), "{} {}", text(&out), stderr(&out));
    let bytes = std::fs::read(t.project().join("openspec/config.yaml")).unwrap();
    assert!(bytes.starts_with(b"\xef\xbb\xbf"));
    let config = String::from_utf8(bytes).unwrap();
    assert!(
        config.contains("presets:\r\n  - path: ../collections/base\r\n"),
        "{config:?}"
    );
    assert!(!config.contains("!!null"), "{config:?}");

    // Accepted next-line null placeholder also works for extract.
    let extract_null = temp();
    extract_null.config("schema: spec-driven\npresets:\n  NULL\ncontext: stay\n");
    let folder = extract_null.0.join("extracted-null");
    let out = extract_null.run(&[
        "compat",
        "openspec",
        "preset",
        "extract",
        "mine",
        folder.to_str().unwrap(),
    ]);
    assert!(out.status.success(), "{} {}", text(&out), stderr(&out));
    let config =
        std::fs::read_to_string(extract_null.project().join("openspec/config.yaml")).unwrap();
    assert!(config.contains("    use: [mine]"), "{config}");
    assert!(config.contains("context: stay"), "{config}");
    assert!(!config.contains("NULL"), "{config}");
    assert!(folder.join("presets/mine.yaml").is_file());

    // Uppercase null forms are rejected as a non-list with exact shape/no writes.
    for (label, body) in [
        (
            "upper-short",
            "\u{feff}schema: spec-driven\r\npresets: !!NULL # note\r\n",
        ),
        (
            "upper-uri",
            "\u{feff}schema: spec-driven\npresets: !<TAG:yaml.org,2002:null>\n",
        ),
    ] {
        let t = temp();
        t.config(body);
        make_collection(&t, "base");
        let out = t.run(&["compat", "openspec", "list", "--json"]);
        assert_eq!(out.status.code(), Some(1), "{label}: list");
        let value = json(&out);
        assert_eq!(
            value["status"][0]["code"], "preset_link_invalid",
            "{label}: {value}"
        );
        assert_eq!(value["status"][0]["target"], "config.presets", "{label}");
        assert!(
            value["status"][0]["message"]
                .as_str()
                .unwrap()
                .contains("must be a list."),
            "{label}: {value}"
        );
        assert_eq!(
            value["status"][0]["fix"],
            "Start each entry under presets with \"- repo:\" or \"- path:\"."
        );
        let out = t.run(&[
            "compat",
            "openspec",
            "preset",
            "add",
            "one",
            "./collections/base",
        ]);
        assert_eq!(out.status.code(), Some(1), "{label}: add");
        let err = stderr(&out);
        assert!(err.contains("must be a list."), "{label}: {err}");
        assert!(
            err.contains("Start each entry under presets with \"- repo:\" or \"- path:\"."),
            "{label}: {err}"
        );
        assert_eq!(
            std::fs::read_to_string(t.project().join("openspec/config.yaml")).unwrap(),
            body
        );
        let folder = t.0.join("extracted");
        let out = t.run(&[
            "compat",
            "openspec",
            "preset",
            "extract",
            "mine",
            folder.to_str().unwrap(),
        ]);
        assert_eq!(out.status.code(), Some(1), "{label}: extract");
        assert!(
            stderr(&out).contains("must be a list."),
            "{label}: {}",
            stderr(&out)
        );
        assert!(!folder.exists(), "{label}: extract creates no folder");
    }
}

#[cfg(unix)]
#[test]
fn update_legacy_interactive_confirm_decline_and_eof() {
    if !support::script_available() {
        eprintln!("SKIP update_legacy_interactive_confirm_decline_and_eof: script unavailable");
        return;
    }
    let pty_update = |temp: &Temp, input: &str| {
        support::Pty::new(env!("CARGO_BIN_EXE_pro5"))
            .args(["compat", "openspec", "update"])
            .current_dir(temp.project())
            .env("HOME", temp.home())
            .env("OPENSPEC_TELEMETRY", "0")
            .env("OPENSPEC_NO_UPDATE_CHECK", "1")
            .env("OPENSPEC_NO_COMPLETIONS", "1")
            .env_remove("CI")
            .env_remove("OPEN_SPEC_INTERACTIVE")
            .env_remove("XDG_CONFIG_HOME")
            .env_remove("XDG_DATA_HOME")
            .input(input)
            .run()
    };
    let seed = |temp: &Temp| -> std::path::PathBuf {
        temp.init_project(&["--scope", "project"]);
        let file = temp.project().join(".cursor/commands/openspec-proposal.md");
        std::fs::create_dir_all(file.parent().unwrap()).unwrap();
        std::fs::write(&file, "mine\n").unwrap();
        file
    };

    let accept = temp();
    let file = seed(&accept);
    let out = pty_update(&accept, "\n\n");
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let output = support::normalize_pty(&out.stdout);
    assert!(
        output.contains("Upgrade and clean up legacy files?"),
        "{output}"
    );
    assert!(!file.exists(), "{output}");

    let decline = temp();
    let file = seed(&decline);
    let out = pty_update(&decline, "n\n");
    assert!(out.status.success());
    let output = support::normalize_pty(&out.stdout);
    assert!(
        output.contains("Skipping legacy cleanup. Continuing with skill update..."),
        "{output}"
    );
    assert!(file.exists());

    let eof = temp();
    let file = seed(&eof);
    let out = pty_update(&eof, "");
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let output = support::normalize_pty(&out.stdout);
    assert!(
        output.contains("Skipping legacy cleanup. Continuing with skill update..."),
        "{output}"
    );
    assert!(file.exists());
}

#[test]
fn doctor_resolved_invalid_unhealthy_and_trim_edge_limits() {
    // Healthy resolved reference entry has root/status[] and no specs/fetch.
    let t = temp();
    let store = make_store(&t, "stores/upstream", "upstream", None);
    std::fs::write(
        store.join("openspec/config.yaml"),
        "schema: spec-driven\nreferences:\n  - upstream\n",
    )
    .unwrap();
    write_registry(&t, &[("upstream", &store)]);
    t.config("schema: spec-driven\nreferences:\n  - upstream\n");
    let out = t.run(&["compat", "openspec", "doctor", "--json"]);
    assert!(out.status.success(), "{} {}", text(&out), stderr(&out));
    let value = json(&out);
    assert_eq!(value["references"][0]["store_id"], "upstream");
    assert_eq!(
        value["references"][0]["root"],
        std::fs::canonicalize(&store).unwrap().display().to_string()
    );
    assert_eq!(value["references"][0]["status"], serde_json::json!([]));
    assert!(value["references"][0].get("specs").is_none());
    assert!(value["references"][0].get("fetch").is_none());

    // Invalid id and unhealthy registered root.
    let t = temp();
    let broken = t.0.join("stores/broken");
    std::fs::create_dir_all(broken.join(".openspec-store")).unwrap();
    std::fs::write(
        broken.join(".openspec-store/store.yaml"),
        "version: 1\nid: broken\n",
    )
    .unwrap();
    write_registry(&t, &[("broken", &broken)]);
    t.config("schema: spec-driven\nreferences:\n  - Bad_ID\n  - broken\n  - healthy\n");
    let healthy = make_store(&t, "stores/healthy", "healthy", None);
    let registry = t.home().join(".local/share/openspec/stores/registry.yaml");
    let mut body = std::fs::read_to_string(&registry).unwrap();
    body.push_str(&format!(
        "  healthy:\n    backend:\n      type: git\n      local_path: {}\n",
        healthy.display()
    ));
    std::fs::write(&registry, body).unwrap();
    let out = t.run(&["compat", "openspec", "doctor", "--json"]);
    assert!(out.status.success(), "{} {}", text(&out), stderr(&out));
    let value = json(&out);
    let refs = value["references"].as_array().unwrap();
    let invalid = refs
        .iter()
        .find(|entry| entry["store_id"] == "Bad_ID")
        .unwrap();
    assert_eq!(invalid["status"][0]["code"], "reference_invalid_id");
    let broken_entry = refs
        .iter()
        .find(|entry| entry["store_id"] == "broken")
        .unwrap();
    assert_eq!(
        broken_entry["status"][0]["code"],
        "reference_root_unhealthy"
    );
    let healthy_entry = refs
        .iter()
        .find(|entry| entry["store_id"] == "healthy")
        .unwrap();
    assert_eq!(healthy_entry["status"], serde_json::json!([]));

    // Trim-edge BOM boundary is an explicit Engine limit: Rust trim keeps it.
    let t = temp();
    let store = make_store(&t, "stores/bom", "bom", Some("https://bom.example/repo"));
    write_registry(&t, &[("bom", &store)]);
    if git(std::path::Path::new("/"), &["--version"]) {
        assert!(git(&store, &["init", "-b", "main"]));
        assert!(git(&store, &["config", "user.email", "test@example.com"]));
        assert!(git(&store, &["config", "user.name", "Test"]));
        assert!(git(&store, &["add", "-A"]));
        assert!(git(&store, &["commit", "-m", "base"]));
        assert!(git(
            &store,
            &[
                "remote",
                "add",
                "origin",
                "https://origin.example/fork.git\u{feff}",
            ]
        ));
        let out = t.run(&["compat", "openspec", "doctor", "--json", "--store", "bom"]);
        assert!(out.status.success(), "{} {}", text(&out), stderr(&out));
        let value = json(&out);
        let status = value["store"]["status"]
            .as_array()
            .unwrap()
            .iter()
            .find(|status| status["code"] == "store_remote_divergence")
            .unwrap();
        let message = status["message"].as_str().unwrap();
        assert!(message.contains('\u{feff}'), "{message:?}");
    }
}
