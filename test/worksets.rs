// I4/I5 store and workset suites assert POSIX link/home conventions.
#![cfg(not(windows))]

//! I4 slice 4: noninteractive `workset` create/list/remove, opener validation
//! and the I5 interactive/open surfaces.

mod support;

use serde_json::Value;
use std::{
    fs,
    path::{Path, PathBuf},
    process::{Command, Output},
    sync::atomic::{AtomicUsize, Ordering},
    time::Duration,
};

static NEXT: AtomicUsize = AtomicUsize::new(0);

struct Temp(PathBuf);

impl Temp {
    fn new() -> Self {
        let path = std::env::temp_dir().join(format!(
            "pentapro-worksets-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        for child in ["home", "project", "data", "config"] {
            fs::create_dir_all(path.join(child)).unwrap();
        }
        Self(path)
    }

    fn root(&self) -> &Path {
        &self.0
    }

    fn home(&self) -> PathBuf {
        self.0.join("home")
    }

    fn project(&self) -> PathBuf {
        self.0.join("project")
    }

    fn data_dir(&self) -> PathBuf {
        self.0.join("data/openspec")
    }

    fn worksets_dir(&self) -> PathBuf {
        self.data_dir().join("worksets")
    }

    fn worksets_file(&self) -> PathBuf {
        self.worksets_dir().join("worksets.yaml")
    }

    fn config_file(&self) -> PathBuf {
        self.0.join("config/openspec/config.json")
    }

    fn write_config(&self, body: &str) {
        let path = self.config_file();
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, body).unwrap();
    }

    fn folder(&self, relative: &str) -> PathBuf {
        let path = self.project().join(relative);
        fs::create_dir_all(&path).unwrap();
        path
    }

    fn run(&self, args: &[&str]) -> Output {
        self.run_env(args, &[])
    }

    fn run_env(&self, args: &[&str], extra: &[(&str, &str)]) -> Output {
        let mut command = Command::new(env!("CARGO_BIN_EXE_pentapro"));
        command
            .current_dir(self.project())
            .env("HOME", self.home())
            .env("OPENSPEC_TELEMETRY", "0")
            .env("OPENSPEC_NO_UPDATE_CHECK", "1")
            .env("OPENSPEC_NO_COMPLETIONS", "1")
            .env("XDG_DATA_HOME", self.root().join("data"))
            .env("XDG_CONFIG_HOME", self.root().join("config"))
            .env("OPEN_SPEC_INTERACTIVE", "0")
            .env_remove("CI")
            .env_remove("OPENSPEC_ENABLE_CLI_AGENT_OPENERS")
            .args(["compat", "openspec", "workset"])
            .args(args);
        for (key, value) in extra {
            command.env(key, value);
        }
        command.output().expect("pentapro")
    }
}

impl Drop for Temp {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn path_str(path: &Path) -> &str {
    path.to_str().expect("utf-8 path")
}

fn text(output: &Output) -> String {
    String::from_utf8_lossy(&output.stdout).into_owned()
}

fn stderr(output: &Output) -> String {
    String::from_utf8_lossy(&output.stderr).into_owned()
}

fn json(output: &Output) -> Value {
    serde_json::from_slice(&output.stdout).unwrap_or_else(|error| {
        panic!(
            "invalid JSON: {error}\nstdout:\n{}\nstderr:\n{}",
            text(output),
            stderr(output)
        )
    })
}

fn assert_key_order(raw: &str, keys: &[&str]) {
    let mut offset = 0;
    for key in keys {
        let needle = format!("\"{key}\"");
        let index = raw[offset..]
            .find(&needle)
            .unwrap_or_else(|| panic!("missing key {key} in {raw}"));
        offset += index + needle.len();
    }
}

fn assert_failure(output: &Output, key: &str, code: &str, exit: i32) -> Value {
    assert_eq!(
        output.status.code(),
        Some(exit),
        "stdout:\n{}\nstderr:\n{}",
        text(output),
        stderr(output)
    );
    let raw = text(output);
    let payload = json(output);
    assert!(payload[key].is_null(), "{raw}");
    assert_eq!(payload["status"][0]["code"], code, "{raw}");
    assert_key_order(&raw, &[key, "status"]);
    payload
}

#[cfg(unix)]
fn tree(path: &Path) -> Vec<String> {
    let mut entries = Vec::new();
    fn walk(base: &Path, current: &Path, entries: &mut Vec<String>) {
        let Ok(read) = fs::read_dir(current) else {
            return;
        };
        for entry in read.flatten() {
            let path = entry.path();
            let relative = path
                .strip_prefix(base)
                .unwrap_or(&path)
                .to_string_lossy()
                .into_owned();
            if path.is_dir() {
                entries.push(format!("{relative}/"));
                walk(base, &path, entries);
            } else {
                entries.push(relative);
            }
        }
    }
    walk(path, path, &mut entries);
    entries.sort();
    entries
}

#[cfg(unix)]
#[test]
fn create_path_member_json_writes_only_state() {
    use std::os::unix::fs::PermissionsExt;

    let temp = Temp::new();
    let app = temp.folder("app");
    let member_before = tree(&app);
    let home_before = tree(&temp.home());

    let output = temp.run(&["create", "alpha", "--member", path_str(&app), "--json"]);
    assert!(
        output.status.success(),
        "stdout:\n{}\nstderr:\n{}",
        text(&output),
        stderr(&output)
    );
    assert!(output.stderr.is_empty(), "{}", stderr(&output));
    let raw = text(&output);
    assert_key_order(&raw, &["workset", "status"]);
    assert_key_order(&raw, &["name", "members"]);
    assert_key_order(&raw, &["name", "path"]);
    let payload = json(&output);
    assert_eq!(
        payload["workset"],
        serde_json::json!({
            "name": "alpha",
            "members": [{"name": "app", "path": path_str(&app)}],
        })
    );
    assert_eq!(payload["status"], serde_json::json!([]));

    let expected = format!(
        "version: 1\nworksets:\n  alpha:\n    members:\n      - name: app\n        path: {}\n",
        path_str(&app)
    );
    assert_eq!(fs::read_to_string(temp.worksets_file()).unwrap(), expected);
    let mode = fs::metadata(temp.worksets_file())
        .unwrap()
        .permissions()
        .mode()
        & 0o777;
    assert_eq!(mode, 0o600);
    assert_eq!(tree(&temp.worksets_dir()), vec!["worksets.yaml".to_owned()]);
    assert_eq!(tree(&app), member_before);
    assert_eq!(tree(&temp.home()), home_before);
}

#[cfg(unix)]
#[test]
fn create_labelled_tilde_symlink_and_relative_members() {
    let temp = Temp::new();
    let service = temp.home().join("stores/service");
    fs::create_dir_all(&service).unwrap();
    let real = temp.folder("real");
    let link = temp.project().join("linked");
    std::os::unix::fs::symlink(&real, &link).unwrap();
    let relative = temp.folder("relative");

    let tilde = temp.run(&[
        "create",
        "mixed",
        "--member",
        "api=~/stores/service",
        "--member",
        &format!("linked={}", path_str(&link)),
        "--member",
        "relative",
        "--json",
    ]);
    assert!(
        tilde.status.success(),
        "stdout:\n{}\nstderr:\n{}",
        text(&tilde),
        stderr(&tilde)
    );
    let payload = json(&tilde);
    assert_eq!(
        payload["workset"]["members"],
        serde_json::json!([
            {"name": "api", "path": path_str(&service)},
            {"name": "linked", "path": path_str(&link)},
            {"name": "relative", "path": path_str(&relative)},
        ]),
        "symlinked member paths stay lexical"
    );
}

#[test]
fn create_and_remove_human_lines_are_pinned() {
    let temp = Temp::new();
    let app = temp.folder("app");

    let created = temp.run(&["create", "human", "--member", path_str(&app)]);
    assert!(created.status.success(), "{}", stderr(&created));
    assert_eq!(
        text(&created),
        "\nSaved workset 'human' (1 member) to your machine.\nOpen it any time with: openspec workset open human\n"
    );

    let removed = temp.run(&["remove", "human", "--yes"]);
    assert!(removed.status.success(), "{}", stderr(&removed));
    assert_eq!(
        text(&removed),
        "Removed workset 'human'. Member folders were not touched.\n"
    );
}

#[test]
fn create_rejects_bad_names_members_and_duplicates() {
    let temp = Temp::new();
    let app = temp.folder("app");
    let other = temp.folder("other");

    let output = temp.run(&["create", "--member", path_str(&app), "--json"]);
    assert_failure(&output, "workset", "workset_name_required", 1);

    let output = temp.run(&["create", "Bad_Name", "--member", path_str(&app), "--json"]);
    assert_failure(&output, "workset", "invalid_workset_name", 1);

    let output = temp.run(&["create", "alpha", "--json"]);
    assert_failure(&output, "workset", "workset_members_required", 1);

    let missing = temp.project().join("missing");
    for member in [
        path_str(&missing).to_owned(),
        format!("app={}", missing.display()),
        "api=".to_owned(),
    ] {
        let output = temp.run(&["create", "alpha", "--member", &member, "--json"]);
        let payload = assert_failure(&output, "workset", "workset_member_invalid", 1);
        assert!(
            payload["status"][0]["message"]
                .as_str()
                .unwrap()
                .starts_with("Invalid workset member: "),
            "{payload}"
        );
    }

    let duplicate_labels = temp.run(&[
        "create",
        "alpha",
        "--member",
        &format!("app={}", app.display()),
        "--member",
        &format!("app={}", other.display()),
        "--json",
    ]);
    let payload = assert_failure(&duplicate_labels, "workset", "workset_member_invalid", 1);
    assert!(
        payload["status"][0]["message"]
            .as_str()
            .unwrap()
            .contains("duplicate member name 'app'"),
        "{payload}"
    );

    let created = temp.run(&["create", "alpha", "--member", path_str(&app), "--json"]);
    assert!(created.status.success(), "{}", stderr(&created));
    let duplicate = temp.run(&["create", "alpha", "--member", path_str(&other), "--json"]);
    let payload = assert_failure(&duplicate, "workset", "workset_exists", 1);
    assert_eq!(payload["status"][0]["target"], "workset.name");
}

#[test]
fn create_validates_tool_configuration_only_when_named() {
    let temp = Temp::new();
    let app = temp.folder("app");

    let known = temp.run(&[
        "create",
        "alpha",
        "--member",
        path_str(&app),
        "--tool",
        "code",
        "--json",
    ]);
    assert!(known.status.success(), "{}", stderr(&known));
    assert_eq!(json(&known)["workset"]["tool"], "code");

    let unknown = temp.run(&[
        "create",
        "beta",
        "--member",
        path_str(&app),
        "--tool",
        "sublime",
        "--json",
    ]);
    let payload = assert_failure(&unknown, "workset", "workset_tool_unknown", 1);
    let fix = payload["status"][0]["fix"].as_str().unwrap();
    assert!(fix.starts_with("Known tools: code, cursor."), "{fix}");
    assert!(
        fix.contains(&path_str(&temp.config_file()).to_owned()),
        "{fix}"
    );

    let disabled = temp.run(&[
        "create",
        "beta",
        "--member",
        path_str(&app),
        "--tool",
        "claude",
        "--json",
    ]);
    assert_failure(&disabled, "workset", "workset_cli_opener_disabled", 1);

    let enabled = temp.run_env(
        &[
            "create",
            "beta",
            "--member",
            path_str(&app),
            "--tool",
            "claude",
            "--json",
        ],
        &[("OPENSPEC_ENABLE_CLI_AGENT_OPENERS", "1")],
    );
    assert!(enabled.status.success(), "{}", stderr(&enabled));
    assert_eq!(json(&enabled)["workset"]["tool"], "claude");

    temp.write_config(r#"{"openers":{"newtool":{"label":"New"}}}"#);
    let invalid = temp.run(&[
        "create",
        "gamma",
        "--member",
        path_str(&app),
        "--tool",
        "code",
        "--json",
    ]);
    let payload = assert_failure(&invalid, "workset", "invalid_opener_config", 1);
    assert_eq!(payload["status"][0]["target"], "openers.config");
    assert!(
        payload["status"][0]["fix"]
            .as_str()
            .unwrap()
            .starts_with("Each entry under \"openers\"")
    );

    let list_invalid = temp.run(&["list", "--json"]);
    assert!(
        list_invalid.status.success(),
        "JSON list must not load openers: {}",
        stderr(&list_invalid)
    );
    let payload = json(&list_invalid);
    let names: Vec<_> = payload["worksets"]
        .as_array()
        .unwrap()
        .iter()
        .map(|workset| workset["name"].as_str().unwrap())
        .collect();
    assert_eq!(names, ["alpha", "beta"]);
    assert_eq!(payload["status"], serde_json::json!([]));

    let human_invalid = temp.run(&["list"]);
    assert_eq!(human_invalid.status.code(), Some(1));
    assert!(text(&human_invalid).is_empty());
    assert!(
        stderr(&human_invalid).contains("Invalid openers config"),
        "{}",
        stderr(&human_invalid)
    );

    let ignored = temp.run(&["create", "tool-less", "--member", path_str(&app), "--json"]);
    assert!(
        ignored.status.success(),
        "tool-less create must not read openers: {}",
        stderr(&ignored)
    );
}

#[test]
fn invalid_global_config_warns_only_when_openers_are_loaded() {
    let temp = Temp::new();
    let app = temp.folder("app");
    temp.write_config("{ not json");

    let created = temp.run(&[
        "create",
        "alpha",
        "--member",
        path_str(&app),
        "--tool",
        "code",
        "--json",
    ]);
    assert!(created.status.success(), "{}", stderr(&created));
    let warning = format!(
        "Warning: Invalid JSON in {}, using defaults",
        path_str(&temp.config_file())
    );
    assert!(stderr(&created).contains(&warning), "{}", stderr(&created));

    let tool_less = temp.run(&["create", "plain", "--member", path_str(&app), "--json"]);
    assert!(tool_less.status.success(), "{}", stderr(&tool_less));
    assert!(
        !stderr(&tool_less).contains("Invalid JSON"),
        "tool-less create must not load openers: {}",
        stderr(&tool_less)
    );

    let list_json = temp.run(&["list", "--json"]);
    assert!(list_json.status.success(), "{}", stderr(&list_json));
    assert!(
        !stderr(&list_json).contains("Invalid JSON"),
        "JSON list must not load openers: {}",
        stderr(&list_json)
    );

    let list_human = temp.run(&["list"]);
    assert!(list_human.status.success(), "{}", stderr(&list_human));
    assert_eq!(
        stderr(&list_human).matches("Invalid JSON").count(),
        1,
        "{}",
        stderr(&list_human)
    );
}

#[test]
fn create_sorts_state_and_holds_a_busy_lock() {
    let temp = Temp::new();
    let app = temp.folder("app");
    for name in ["beta", "alpha"] {
        let output = temp.run(&["create", name, "--member", path_str(&app), "--json"]);
        assert!(output.status.success(), "{}", stderr(&output));
    }
    let bytes = fs::read_to_string(temp.worksets_file()).unwrap();
    assert!(
        bytes.find("  alpha:").unwrap() < bytes.find("  beta:").unwrap(),
        "{bytes}"
    );

    fs::create_dir_all(temp.worksets_dir()).unwrap();
    let lock = temp.worksets_dir().join("worksets.yaml.lock");
    fs::write(&lock, "another-owner").unwrap();
    let output = temp.run(&["create", "gamma", "--member", path_str(&app), "--json"]);
    let payload = assert_failure(&output, "workset", "workset_file_busy", 1);
    assert_eq!(payload["status"][0]["target"], "workset.file");
    assert_eq!(fs::read_to_string(&lock).unwrap(), "another-owner");
    assert_eq!(fs::read_to_string(temp.worksets_file()).unwrap(), bytes);
}

#[cfg(unix)]
#[test]
fn symlinked_worksets_file_is_refused_for_writes_only() {
    let temp = Temp::new();
    let app = temp.folder("app");
    fs::create_dir_all(temp.worksets_dir()).unwrap();
    let target = temp.root().join("elsewhere.yaml");
    fs::write(&target, "version: 1\nworksets: {}\n").unwrap();
    let link = temp.worksets_file();
    std::os::unix::fs::symlink(&target, &link).unwrap();

    let output = temp.run(&["create", "alpha", "--member", path_str(&app), "--json"]);
    let payload = assert_failure(&output, "workset", "unsafe_managed_path", 1);
    assert_eq!(payload["status"][0]["target"], "workset.file");
    assert_eq!(
        payload["status"][0]["message"],
        format!(
            "Refusing to use {}: managed state path is a symlink.",
            link.display()
        )
    );
    assert_eq!(
        payload["status"][0]["fix"],
        "Replace it with a regular file or remove it."
    );
    assert_eq!(
        fs::read_to_string(&target).unwrap(),
        "version: 1\nworksets: {}\n"
    );

    let removed = temp.run(&["remove", "alpha", "--yes", "--json"]);
    let payload = assert_failure(&removed, "removed", "unsafe_managed_path", 1);
    assert_eq!(payload["status"][0]["target"], "workset.file");
    assert_eq!(
        fs::read_to_string(&target).unwrap(),
        "version: 1\nworksets: {}\n"
    );

    let listed = temp.run(&["list", "--json"]);
    assert!(
        listed.status.success(),
        "read-only list follows the link: {}",
        stderr(&listed)
    );
    assert_eq!(json(&listed)["worksets"], serde_json::json!([]));
}

#[test]
fn list_empty_sorted_and_human_rows() {
    let temp = Temp::new();
    let empty = temp.run(&["list"]);
    assert!(empty.status.success());
    assert_eq!(
        text(&empty),
        "No worksets saved. Create one with: openspec workset create\n"
    );

    let app = temp.folder("app");
    let lib = temp.folder("lib");
    let solo = temp.folder("solo");
    let alpha = temp.run(&[
        "create",
        "alpha",
        "--member",
        path_str(&app),
        "--member",
        path_str(&lib),
        "--tool",
        "code",
        "--json",
    ]);
    assert!(alpha.status.success(), "{}", stderr(&alpha));
    let beta = temp.run(&["create", "beta", "--member", path_str(&solo), "--json"]);
    assert!(beta.status.success(), "{}", stderr(&beta));

    let payload = json(&temp.run(&["list", "--json"]));
    assert_eq!(
        payload["worksets"]
            .as_array()
            .unwrap()
            .iter()
            .map(|workset| workset["name"].as_str().unwrap())
            .collect::<Vec<_>>(),
        ["alpha", "beta"]
    );

    let human = text(&temp.run(&["list"]));
    assert!(human.contains("alpha  (opens in VS Code)\n"), "{human}");
    assert!(
        human.contains(&format!("  app  {}\n", path_str(&app))),
        "{human}"
    );
    assert!(
        human.contains(&format!("  lib  {}\n", path_str(&lib))),
        "{human}"
    );
    assert!(human.contains("beta\n"), "{human}");
    assert_eq!(human.matches("(opens in").count(), 1, "{human}");
}

#[test]
fn corrupt_state_fails_every_command_and_is_never_rewritten() {
    let temp = Temp::new();
    let app = temp.folder("app");
    fs::create_dir_all(temp.worksets_dir()).unwrap();
    let corrupt = "version: 1\nworksets: [broken\n";
    fs::write(temp.worksets_file(), corrupt).unwrap();

    for (args, key) in [
        (
            vec!["create", "alpha", "--member", path_str(&app), "--json"],
            "workset",
        ),
        (vec!["list", "--json"], "worksets"),
        (vec!["remove", "alpha", "--yes", "--json"], "removed"),
    ] {
        let output = temp.run(&args);
        assert_eq!(output.status.code(), Some(1), "{args:?}");
        let payload = json(&output);
        if key == "worksets" {
            assert_eq!(payload[key], serde_json::json!([]), "{args:?}");
        } else {
            assert!(payload[key].is_null(), "{args:?}");
        }
        assert_eq!(
            payload["status"][0]["code"], "invalid_workset_file",
            "{args:?}"
        );
        assert_eq!(payload["status"][0]["target"], "workset.file", "{args:?}");
        assert_eq!(
            fs::read_to_string(temp.worksets_file()).unwrap(),
            corrupt,
            "{args:?}"
        );
    }
    assert!(!temp.worksets_dir().join("alpha.code-workspace").exists());
}

#[test]
fn remove_requires_yes_reports_unknown_and_deletes_the_derived_file() {
    let temp = Temp::new();
    let app = temp.folder("app");
    let created = temp.run(&["create", "alpha", "--member", path_str(&app), "--json"]);
    assert!(created.status.success(), "{}", stderr(&created));
    let derived = temp.worksets_dir().join("alpha.code-workspace");
    fs::write(&derived, "{}\n").unwrap();

    let no_yes = temp.run(&["remove", "alpha", "--json"]);
    let payload = assert_failure(
        &no_yes,
        "removed",
        "workset_remove_confirmation_required",
        1,
    );
    assert_eq!(
        payload["status"][0]["fix"],
        "openspec workset remove alpha --yes"
    );
    assert!(derived.exists());

    let unknown = temp.run(&["remove", "beta", "--yes", "--json"]);
    let payload = assert_failure(&unknown, "removed", "workset_not_found", 1);
    assert_eq!(
        payload["status"][0]["fix"],
        "Saved worksets: alpha. See them with: openspec workset list"
    );

    let removed = temp.run(&["remove", "alpha", "--yes", "--json"]);
    assert!(
        removed.status.success(),
        "stdout:\n{}\nstderr:\n{}",
        text(&removed),
        stderr(&removed)
    );
    let raw = text(&removed);
    assert_key_order(&raw, &["removed", "status"]);
    assert_eq!(
        json(&removed)["removed"],
        serde_json::json!({"name": "alpha"})
    );
    assert!(!derived.exists());
    assert!(app.is_dir());
    assert_eq!(
        fs::read_to_string(temp.worksets_file()).unwrap(),
        "version: 1\nworksets: {}\n"
    );

    let again = temp.run(&["create", "beta", "--member", path_str(&app), "--json"]);
    assert!(again.status.success(), "{}", stderr(&again));
    let removed_without_file = temp.run(&["remove", "beta", "--yes", "--json"]);
    assert!(
        removed_without_file.status.success(),
        "absent derived file is tolerated: {}",
        stderr(&removed_without_file)
    );
}

#[test]
fn open_json_is_refused_before_reading_or_writing() {
    let temp = Temp::new();
    let machine = temp.run(&["open", "alpha", "--json"]);
    assert_eq!(machine.status.code(), Some(1));
    let raw = text(&machine);
    let payload = json(&machine);
    assert_eq!(payload["status"][0]["severity"], "error");
    assert_eq!(
        payload["status"][0]["code"],
        "workset_open_json_unsupported"
    );
    assert_eq!(payload["status"][0]["target"], "workset.tool");
    assert_eq!(
        payload["status"][0]["fix"],
        "Inspect worksets with: openspec workset list --json"
    );
    assert_key_order(&raw, &["status"]);
    assert!(!temp.data_dir().exists());
    assert!(!temp.worksets_dir().exists());
}

#[test]
fn interactive_create_wizard_saves_before_declining_open_now() {
    if !support::script_available() {
        eprintln!("skipping: script(1) unavailable");
        return;
    }
    let temp = Temp::new();
    let bin = temp.root().join("bin");
    fs::create_dir_all(&bin).unwrap();
    let code = bin.join("code");
    fs::write(&code, "#!/bin/sh\nexit 0\n").unwrap();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(&code, fs::Permissions::from_mode(0o755)).unwrap();
    }
    let path = format!("{}:/usr/bin:/bin", bin.display());
    let output = support::Pty::new(env!("CARGO_BIN_EXE_pentapro"))
        .args(["compat", "openspec", "workset", "create"])
        .current_dir(temp.project())
        .env("HOME", temp.home())
        .env("OPENSPEC_TELEMETRY", "0")
        .env("OPENSPEC_NO_UPDATE_CHECK", "1")
        .env("OPENSPEC_NO_COMPLETIONS", "1")
        .env("XDG_DATA_HOME", temp.root().join("data"))
        .env("XDG_CONFIG_HOME", temp.root().join("config"))
        .env("PATH", path)
        .env_remove("CI")
        .env_remove("OPEN_SPEC_INTERACTIVE")
        .input("alpha\n\n1\n1\nn\n")
        .run();
    let out = support::normalize_pty(&output.stdout);
    assert_eq!(
        output.status.code(),
        Some(0),
        "stdout:\n{out}\nstderr:\n{}",
        support::normalize_pty(&output.stderr)
    );
    for line in [
        "[1/3] Name the workset",
        "Workset name:",
        "[2/3] Add member folders",
        "Folder path:",
        "[3/3] Choose your tool",
        "Open with:",
        "Saved workset 'alpha' (1 member) to your machine.",
        "Open it now in VS Code?",
        "Open it any time with: openspec workset open alpha",
    ] {
        assert!(out.contains(line), "missing {line:?} in:\n{out}");
    }
    assert!(
        fs::read_to_string(temp.worksets_file())
            .unwrap()
            .contains("    tool: code\n")
    );
    assert!(temp.project().is_dir());
}

#[test]
fn interactive_create_accepts_a_known_but_disabled_cli_agent_tool() {
    if !support::script_available() {
        eprintln!("skipping: script(1) unavailable");
        return;
    }
    let temp = Temp::new();
    let bin = temp.root().join("bin");
    fs::create_dir_all(&bin).unwrap();
    let code = bin.join("code");
    fs::write(&code, "#!/bin/sh\nexit 0\n").unwrap();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(&code, fs::Permissions::from_mode(0o755)).unwrap();
    }
    let path = format!("{}:/usr/bin:/bin", bin.display());
    let output = support::Pty::new(env!("CARGO_BIN_EXE_pentapro"))
        .args([
            "compat", "openspec", "workset", "create", "--tool", "claude",
        ])
        .current_dir(temp.project())
        .env("HOME", temp.home())
        .env("OPENSPEC_TELEMETRY", "0")
        .env("OPENSPEC_NO_UPDATE_CHECK", "1")
        .env("OPENSPEC_NO_COMPLETIONS", "1")
        .env("XDG_DATA_HOME", temp.root().join("data"))
        .env("XDG_CONFIG_HOME", temp.root().join("config"))
        .env("PATH", path)
        .env_remove("CI")
        .env_remove("OPEN_SPEC_INTERACTIVE")
        .env_remove("OPENSPEC_ENABLE_CLI_AGENT_OPENERS")
        .input("alpha\n\n1\nn\n")
        .run();
    let out = support::normalize_pty(&output.stdout);
    assert_eq!(
        output.status.code(),
        Some(0),
        "stdout:\n{out}\nstderr:\n{}",
        support::normalize_pty(&output.stderr)
    );
    assert!(
        fs::read_to_string(temp.worksets_file())
            .unwrap()
            .contains("    tool: claude\n")
    );
    assert!(out.contains("Open it now in Claude Code?"), "{out}");
}

#[test]
fn interactive_remove_confirms_after_showing_members() {
    if !support::script_available() {
        eprintln!("skipping: script(1) unavailable");
        return;
    }
    let temp = Temp::new();
    let app = temp.folder("app");
    let created = temp.run(&["create", "alpha", "--member", path_str(&app), "--json"]);
    assert!(created.status.success(), "{}", stderr(&created));

    let declined = support::Pty::new(env!("CARGO_BIN_EXE_pentapro"))
        .args(["compat", "openspec", "workset", "remove", "alpha"])
        .current_dir(temp.project())
        .env("HOME", temp.home())
        .env("OPENSPEC_TELEMETRY", "0")
        .env("OPENSPEC_NO_UPDATE_CHECK", "1")
        .env("OPENSPEC_NO_COMPLETIONS", "1")
        .env("XDG_DATA_HOME", temp.root().join("data"))
        .env("XDG_CONFIG_HOME", temp.root().join("config"))
        .env_remove("CI")
        .env_remove("OPEN_SPEC_INTERACTIVE")
        .input("\n")
        .run();
    let out = support::normalize_pty(&declined.stdout);
    let err = support::normalize_pty(&declined.stderr);
    assert_eq!(
        declined.status.code(),
        Some(1),
        "stdout:\n{out}\nstderr:\n{err}"
    );
    assert!(out.contains("Workset 'alpha':"), "{out}");
    assert!(out.contains(&format!("  app  {}", path_str(&app))), "{out}");
    assert!(
        out.contains("Remove workset 'alpha'? (member folders are never touched)"),
        "{out}"
    );
    assert!(out.contains("Error: Workset remove cancelled."), "{out}");
    assert!(
        fs::read_to_string(temp.worksets_file())
            .unwrap()
            .contains("  alpha:")
    );

    let accepted = support::Pty::new(env!("CARGO_BIN_EXE_pentapro"))
        .args(["compat", "openspec", "workset", "remove", "alpha"])
        .current_dir(temp.project())
        .env("HOME", temp.home())
        .env("OPENSPEC_TELEMETRY", "0")
        .env("OPENSPEC_NO_UPDATE_CHECK", "1")
        .env("OPENSPEC_NO_COMPLETIONS", "1")
        .env("XDG_DATA_HOME", temp.root().join("data"))
        .env("XDG_CONFIG_HOME", temp.root().join("config"))
        .env_remove("CI")
        .env_remove("OPEN_SPEC_INTERACTIVE")
        .input("y\n")
        .run();
    let out = support::normalize_pty(&accepted.stdout);
    assert_eq!(
        accepted.status.code(),
        Some(0),
        "stdout:\n{out}\nstderr:\n{}",
        support::normalize_pty(&accepted.stderr)
    );
    assert!(
        out.contains("Removed workset 'alpha'. Member folders were not touched."),
        "{out}"
    );
    assert!(
        !fs::read_to_string(temp.worksets_file())
            .unwrap()
            .contains("  alpha:")
    );
    assert!(app.is_dir());
}

#[test]
fn interactive_ctrl_c_exits_130_without_mutation() {
    if !support::script_available() {
        eprintln!("skipping: script(1) unavailable");
        return;
    }
    let temp = Temp::new();
    let app = temp.folder("app");
    let created = temp.run(&["create", "alpha", "--member", path_str(&app), "--json"]);
    assert!(created.status.success(), "{}", stderr(&created));

    let output = support::Pty::new(env!("CARGO_BIN_EXE_pentapro"))
        .args(["compat", "openspec", "workset", "remove", "alpha"])
        .current_dir(temp.project())
        .env("HOME", temp.home())
        .env("OPENSPEC_TELEMETRY", "0")
        .env("OPENSPEC_NO_UPDATE_CHECK", "1")
        .env("OPENSPEC_NO_COMPLETIONS", "1")
        .env("XDG_DATA_HOME", temp.root().join("data"))
        .env("XDG_CONFIG_HOME", temp.root().join("config"))
        .env_remove("CI")
        .env_remove("OPEN_SPEC_INTERACTIVE")
        .delayed_input(Duration::from_millis(400), "\u{3}")
        .run();
    let out = support::normalize_pty(&output.stdout);
    let err = support::normalize_pty(&output.stderr);
    assert_eq!(
        output.status.code(),
        Some(130),
        "stdout:\n{out}\nstderr:\n{err}"
    );
    assert!(out.contains("Cancelled."), "{out}");
    assert!(
        fs::read_to_string(temp.worksets_file())
            .unwrap()
            .contains("  alpha:")
    );
}

#[test]
fn group_surface_help_envelopes_and_supported_subset() {
    let temp = Temp::new();

    let missing = temp.run(&["--json"]);
    assert_eq!(missing.status.code(), Some(1));
    let payload = json(&missing);
    assert_eq!(payload["status"][0]["code"], "unknown_workset_subcommand");
    assert_eq!(
        payload["status"][0]["message"],
        "Missing subcommand for 'openspec workset'. Workset subcommands: create, list (ls), open, remove."
    );

    let unknown = temp.run(&["frobnicate", "--json"]);
    assert_eq!(unknown.status.code(), Some(1));
    assert_eq!(
        json(&unknown)["status"][0]["message"],
        "Unknown command 'frobnicate' for 'openspec workset'. Workset subcommands: create, list (ls), open, remove."
    );

    let human = temp.run(&["frobnicate"]);
    assert_eq!(human.status.code(), Some(1));
    assert!(stderr(&human).contains("Error: Unknown command 'frobnicate'"));

    let help = temp.run(&["--help"]);
    assert!(help.status.success());
    let usage = text(&help);
    assert!(usage.contains("create [name]"), "{usage}");
    assert!(usage.contains("list, ls"), "{usage}");
    assert!(usage.contains("open <name>"), "{usage}");
    assert!(usage.contains("remove <name>"), "{usage}");
    assert!(temp.run(&["create", "--help"]).status.success());

    let app = temp.folder("app");
    let create_error = temp.run(&["create", "Bad_Name", "--member", path_str(&app), "--json"]);
    let payload = assert_failure(&create_error, "workset", "invalid_workset_name", 1);
    assert_eq!(payload["status"][0]["target"], "workset.name");

    fs::create_dir_all(temp.worksets_dir()).unwrap();
    fs::write(temp.worksets_file(), "version: 1\nworksets: [broken\n").unwrap();
    let list_error = temp.run(&["list", "--json"]);
    assert_eq!(list_error.status.code(), Some(1));
    let payload = json(&list_error);
    assert_eq!(payload["worksets"], serde_json::json!([]));
    assert_eq!(payload["status"][0]["code"], "invalid_workset_file");
    assert_eq!(payload["status"][0]["target"], "workset.file");

    let remove_error = temp.run(&["remove", "alpha", "--yes", "--json"]);
    let payload = assert_failure(&remove_error, "removed", "invalid_workset_file", 1);
    assert_eq!(payload["status"][0]["target"], "workset.file");
}
