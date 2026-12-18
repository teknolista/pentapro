// I4/I5 store and workset suites assert POSIX link/home conventions.
#![cfg(not(windows))]

//! I4 slice 3b: `store register`, `unregister` and `remove` contract tests.

mod support;

use serde_json::Value;
use std::{
    fs,
    path::{Path, PathBuf},
    process::{Command, Output},
    sync::atomic::{AtomicUsize, Ordering},
};

static NEXT: AtomicUsize = AtomicUsize::new(0);

struct Temp(PathBuf);

impl Temp {
    fn new() -> Self {
        let path = std::env::temp_dir().join(format!(
            "pentapro-store-mutate-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir_all(path.join("home")).unwrap();
        fs::create_dir_all(path.join("project")).unwrap();
        fs::create_dir_all(path.join("data")).unwrap();
        fs::create_dir_all(path.join("config")).unwrap();
        fs::write(path.join("gitconfig"), "").unwrap();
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

    fn data_base(&self) -> PathBuf {
        self.0.join("data")
    }

    fn data_dir(&self) -> PathBuf {
        self.data_base().join("openspec")
    }

    fn registry_path(&self) -> PathBuf {
        self.data_dir().join("stores/registry.yaml")
    }

    fn run(&self, args: &[&str]) -> Output {
        self.run_in(&self.project(), args)
    }

    fn run_in(&self, cwd: &Path, args: &[&str]) -> Output {
        Command::new(env!("CARGO_BIN_EXE_pentapro"))
            .current_dir(cwd)
            .env("HOME", self.home())
            .env("OPENSPEC_TELEMETRY", "0")
            .env("OPENSPEC_NO_UPDATE_CHECK", "1")
            .env("OPENSPEC_NO_COMPLETIONS", "1")
            .env("XDG_DATA_HOME", self.data_base())
            .env("XDG_CONFIG_HOME", self.0.join("config"))
            .env("GIT_CONFIG_GLOBAL", self.0.join("gitconfig"))
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .env("OPEN_SPEC_INTERACTIVE", "0")
            .env_remove("CI")
            .env("GIT_AUTHOR_NAME", "Store Test")
            .env("GIT_AUTHOR_EMAIL", "store@example.test")
            .env("GIT_COMMITTER_NAME", "Store Test")
            .env("GIT_COMMITTER_EMAIL", "store@example.test")
            .args(["compat", "openspec", "store"])
            .args(args)
            .output()
            .expect("pentapro")
    }

    fn git_ok(&self, root: &Path, args: &[&str]) -> String {
        let output = Command::new("git")
            .arg("-C")
            .arg(root)
            .args(args)
            .env("HOME", self.home())
            .env("GIT_CONFIG_GLOBAL", self.0.join("gitconfig"))
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .env("GIT_AUTHOR_NAME", "Store Test")
            .env("GIT_AUTHOR_EMAIL", "store@example.test")
            .env("GIT_COMMITTER_NAME", "Store Test")
            .env("GIT_COMMITTER_EMAIL", "store@example.test")
            .output()
            .expect("git");
        assert!(
            output.status.success(),
            "git {args:?} failed: {}",
            String::from_utf8_lossy(&output.stderr)
        );
        String::from_utf8_lossy(&output.stdout).into_owned()
    }

    fn healthy_root(&self, root: &Path, config_name: &str, config: &str) {
        fs::create_dir_all(root.join("openspec/specs")).unwrap();
        fs::create_dir_all(root.join("openspec/changes/archive")).unwrap();
        fs::write(root.join("openspec").join(config_name), config).unwrap();
    }

    fn metadata(&self, root: &Path, body: &str) {
        fs::create_dir_all(root.join(".openspec-store")).unwrap();
        fs::write(root.join(".openspec-store/store.yaml"), body).unwrap();
    }

    fn write_registry(&self, body: &str) {
        let path = self.registry_path();
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, body).unwrap();
    }

    fn registry_one(&self, id: &str, root: &Path) {
        self.write_registry(&format!(
            "version: 1\nstores:\n  {id}:\n    backend:\n      type: git\n      local_path: {}\n",
            path_str(root)
        ));
    }

    fn registry_two(&self, first: (&str, &Path), second: (&str, &Path)) {
        self.write_registry(&format!(
            "version: 1\nstores:\n  {}:\n    backend:\n      type: git\n      local_path: {}\n  {}:\n    backend:\n      type: git\n      local_path: {}\n",
            first.0,
            path_str(first.1),
            second.0,
            path_str(second.1)
        ));
    }
}

impl Drop for Temp {
    fn drop(&mut self) {
        // Permission-guard tests restore modes, but be defensive.
        if let Ok(entries) = fs::read_dir(&self.0) {
            for entry in entries.flatten() {
                let path = entry.path();
                if path.is_dir() {
                    set_mode_recursive(&path, 0o755);
                }
            }
        }
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[cfg(unix)]
fn set_mode_recursive(path: &Path, mode: u32) {
    use std::os::unix::fs::PermissionsExt;
    let _ = fs::set_permissions(path, fs::Permissions::from_mode(mode));
    if let Ok(entries) = fs::read_dir(path) {
        for entry in entries.flatten() {
            let child = entry.path();
            if child.is_dir() {
                set_mode_recursive(&child, mode);
            }
        }
    }
}

#[cfg(not(unix))]
fn set_mode_recursive(_path: &Path, _mode: u32) {}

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

fn assert_register_failure(output: &Output, code: &str) -> Value {
    assert_eq!(
        output.status.code(),
        Some(1),
        "stdout:\n{}\nstderr:\n{}",
        text(output),
        stderr(output)
    );
    let raw = text(output);
    let payload = json(output);
    assert!(payload["store"].is_null(), "{raw}");
    assert!(payload["registry"].is_null(), "{raw}");
    assert!(payload["git"].is_null(), "{raw}");
    assert_eq!(payload["created_files"], serde_json::json!([]), "{raw}");
    assert_eq!(payload["status"][0]["code"], code, "{raw}");
    assert_key_order(
        &raw,
        &["store", "registry", "git", "created_files", "status"],
    );
    payload
}

fn assert_cleanup_failure(output: &Output, code: &str) -> Value {
    assert_eq!(
        output.status.code(),
        Some(1),
        "stdout:\n{}\nstderr:\n{}",
        text(output),
        stderr(output)
    );
    let raw = text(output);
    let payload = json(output);
    assert!(payload["store"].is_null(), "{raw}");
    assert!(payload["registry"].is_null(), "{raw}");
    assert!(payload["files"].is_null(), "{raw}");
    assert_eq!(payload["status"][0]["code"], code, "{raw}");
    assert_key_order(&raw, &["store", "registry", "files", "status"]);
    payload
}

fn assert_register_order(raw: &str) {
    assert_key_order(
        raw,
        &["store", "registry", "git", "created_files", "status"],
    );
    assert_key_order(raw, &["id", "root", "metadata_path"]);
    assert_key_order(raw, &["path", "registered", "already_registered"]);
    assert_key_order(raw, &["is_repository", "initialized", "committed"]);
}

fn assert_cleanup_order(raw: &str) {
    assert_key_order(raw, &["store", "registry", "files", "status"]);
    assert_key_order(raw, &["id", "root", "metadata_path"]);
    assert_key_order(raw, &["path", "removed"]);
    assert_key_order(raw, &["deleted", "deleted_path", "left_on_disk"]);
}

fn git_available() -> bool {
    Command::new("git")
        .arg("--version")
        .output()
        .map(|output| output.status.success())
        .unwrap_or(false)
}

#[test]
fn store_help_variants_exit_zero_without_a_json_failure() {
    let temp = Temp::new();
    for args in [
        vec!["--help"],
        vec!["list", "--help"],
        vec!["doctor", "--help"],
        vec!["--json", "--help"],
    ] {
        let output = temp.run(&args);
        assert!(
            output.status.success(),
            "{args:?}: {}",
            String::from_utf8_lossy(&output.stderr)
        );
        assert!(
            String::from_utf8_lossy(&output.stdout).contains("Usage: openspec store"),
            "{args:?}"
        );
        assert!(output.stderr.is_empty(), "{args:?}");
    }
}

#[test]
fn register_path_errors() {
    let temp = Temp::new();

    let output = temp.run(&["register", "--json"]);
    assert_register_failure(&output, "store_path_required");

    let missing = temp.root().join("stores/missing");
    let output = temp.run(&["register", path_str(&missing), "--json"]);
    let payload = assert_register_failure(&output, "store_path_missing");
    assert!(
        payload["status"][0]["fix"]
            .as_str()
            .unwrap()
            .contains("Clone or create the store folder"),
        "{payload}"
    );

    let file = temp.root().join("stores/a-file");
    fs::create_dir_all(file.parent().unwrap()).unwrap();
    fs::write(&file, "not a directory\n").unwrap();
    let output = temp.run(&["register", path_str(&file), "--json"]);
    assert_register_failure(&output, "store_path_not_directory");
    assert_eq!(fs::read_to_string(&file).unwrap(), "not a directory\n");
    assert!(!temp.registry_path().exists());
}

#[test]
fn register_healthy_root_writes_registry_and_no_commit() {
    let temp = Temp::new();
    let root = temp.root().join("stores/acme");
    temp.healthy_root(&root, "config.yaml", "schema: spec-driven\n");
    temp.metadata(&root, "version: 1\nid: acme\n");
    let before = fs::read_to_string(root.join("openspec/config.yaml")).unwrap();

    let output = temp.run(&["register", path_str(&root), "--id", "acme", "--json"]);
    assert!(
        output.status.success(),
        "stdout:\n{}\nstderr:\n{}",
        text(&output),
        stderr(&output)
    );
    assert!(output.stderr.is_empty(), "{}", stderr(&output));
    let raw = text(&output);
    assert_register_order(&raw);
    let payload = json(&output);
    let canonical = fs::canonicalize(&root).unwrap();
    assert_eq!(payload["store"]["id"], "acme");
    assert_eq!(payload["store"]["root"], path_str(&canonical));
    assert_eq!(
        payload["store"]["metadata_path"],
        path_str(&canonical.join(".openspec-store/store.yaml"))
    );
    assert_eq!(
        payload["registry"],
        serde_json::json!({
            "path": path_str(&temp.registry_path()),
            "registered": true,
            "already_registered": false,
        })
    );
    assert_eq!(
        payload["git"],
        serde_json::json!({
            "is_repository": false,
            "initialized": false,
            "committed": false,
        })
    );
    assert_eq!(payload["created_files"], serde_json::json!([]));
    assert_eq!(payload["status"], serde_json::json!([]));

    assert_eq!(
        fs::read_to_string(temp.registry_path()).unwrap(),
        format!(
            "version: 1\nstores:\n  acme:\n    backend:\n      type: git\n      local_path: {}\n",
            path_str(&canonical)
        )
    );
    assert_eq!(
        fs::read_to_string(root.join("openspec/config.yaml")).unwrap(),
        before
    );
    assert!(!root.join(".git").exists());
    assert!(!temp.data_dir().join("stores/registry.yaml.lock").exists());
    assert_eq!(fs::read_dir(temp.project()).unwrap().count(), 0);
    assert_eq!(fs::read_dir(temp.home()).unwrap().count(), 0);
}

#[test]
fn register_without_metadata_requires_yes_and_creates_only_metadata() {
    let temp = Temp::new();
    let root = temp.root().join("stores/inferred");
    temp.healthy_root(&root, "config.yml", "schema: spec-driven\n# keep\n");
    let before_config = fs::read_to_string(root.join("openspec/config.yml")).unwrap();

    let output = temp.run(&["register", path_str(&root), "--json"]);
    let payload = assert_register_failure(&output, "store_register_identity_confirmation_required");
    assert!(
        payload["status"][0]["message"]
            .as_str()
            .unwrap()
            .contains("Turn this OpenSpec root into store 'inferred'?"),
        "{payload}"
    );
    assert!(
        payload["status"][0]["fix"]
            .as_str()
            .unwrap()
            .contains("--yes"),
        "{payload}"
    );
    assert!(!root.join(".openspec-store").exists());
    assert!(!temp.registry_path().exists());

    let output = temp.run(&["register", path_str(&root), "--yes", "--json"]);
    assert!(
        output.status.success(),
        "stdout:\n{}\nstderr:\n{}",
        text(&output),
        stderr(&output)
    );
    let raw = text(&output);
    assert_register_order(&raw);
    let payload = json(&output);
    assert_eq!(payload["store"]["id"], "inferred");
    assert_eq!(
        payload["created_files"],
        serde_json::json!([".openspec-store/store.yaml"])
    );
    assert_eq!(
        payload["git"],
        serde_json::json!({
            "is_repository": false,
            "initialized": false,
            "committed": false,
        })
    );
    assert_eq!(
        fs::read_to_string(root.join(".openspec-store/store.yaml")).unwrap(),
        "version: 1\nid: inferred\n"
    );
    assert_eq!(
        fs::read_to_string(root.join("openspec/config.yml")).unwrap(),
        before_config
    );
    assert!(!root.join(".git").exists());
    assert!(!root.join("openspec/specs/.gitkeep").exists());
}

#[test]
fn register_id_precedence_metadata_then_explicit_then_folder() {
    let temp = Temp::new();
    let metadata_root = temp.root().join("stores/folder-name");
    temp.healthy_root(&metadata_root, "config.yaml", "schema: spec-driven\n");
    temp.metadata(&metadata_root, "version: 1\nid: metadata-id\n");
    let output = temp.run(&["register", path_str(&metadata_root), "--json"]);
    assert!(output.status.success(), "{}", stderr(&output));
    assert_eq!(json(&output)["store"]["id"], "metadata-id");

    let explicit_root = temp.root().join("stores/another-folder");
    temp.healthy_root(&explicit_root, "config.yaml", "schema: spec-driven\n");
    let output = temp.run(&[
        "register",
        path_str(&explicit_root),
        "--id",
        "explicit-id",
        "--yes",
        "--json",
    ]);
    assert!(output.status.success(), "{}", stderr(&output));
    assert_eq!(json(&output)["store"]["id"], "explicit-id");
}

#[test]
fn register_rejects_a_non_kebab_folder_basename() {
    let temp = Temp::new();
    let root = temp.root().join("stores/Bad_Name");
    temp.healthy_root(&root, "config.yaml", "schema: spec-driven\n");
    let output = temp.run(&["register", path_str(&root), "--yes", "--json"]);
    let payload = assert_register_failure(&output, "invalid_store_id");
    assert_eq!(payload["status"][0]["target"], "store.id");
    assert!(!root.join(".openspec-store").exists());
    assert!(!temp.registry_path().exists());
}

#[test]
fn register_metadata_id_mismatch_and_registered_elsewhere_fix() {
    let temp = Temp::new();
    let root = temp.root().join("stores/acme");
    temp.healthy_root(&root, "config.yaml", "schema: spec-driven\n");
    temp.metadata(&root, "version: 1\nid: team\n");

    let output = temp.run(&["register", path_str(&root), "--id", "acme", "--json"]);
    let payload = assert_register_failure(&output, "store_metadata_id_mismatch");
    assert_eq!(payload["status"][0]["target"], "store.id");
    assert_eq!(
        payload["status"][0]["message"],
        "Store metadata id 'team' does not match --id 'acme'. The id comes from the store's committed .openspec-store/store.yaml."
    );
    assert_eq!(
        payload["status"][0]["fix"],
        "Use --id team or register a different folder."
    );

    let other = temp.root().join("stores/team-elsewhere");
    fs::create_dir_all(&other).unwrap();
    temp.registry_one("team", &other);
    let output = temp.run(&["register", path_str(&root), "--id", "acme", "--json"]);
    let payload = assert_register_failure(&output, "store_metadata_id_mismatch");
    let fix = payload["status"][0]["fix"].as_str().unwrap();
    assert!(fix.contains("'team' is already registered"), "{fix}");
    assert!(fix.contains("openspec store unregister team"), "{fix}");
    assert!(!root.join(".openspec-store/store.yaml").is_symlink());
    assert_eq!(
        fs::read_to_string(root.join(".openspec-store/store.yaml")).unwrap(),
        "version: 1\nid: team\n"
    );
}

#[test]
fn register_pointer_and_unhealthy_roots() {
    let temp = Temp::new();
    let pointer = temp.root().join("stores/pointer");
    fs::create_dir_all(pointer.join("openspec")).unwrap();
    fs::write(pointer.join("openspec/config.yaml"), "store: other\n").unwrap();
    let output = temp.run(&["register", path_str(&pointer), "--yes", "--json"]);
    assert_register_failure(&output, "store_root_pointer_declared");

    let malformed = temp.root().join("stores/malformed");
    fs::create_dir_all(malformed.join("openspec")).unwrap();
    fs::write(malformed.join("openspec/config.yaml"), "store: [broken\n").unwrap();
    let output = temp.run(&["register", path_str(&malformed), "--yes", "--json"]);
    assert_register_failure(&output, "invalid_store_pointer");

    let unhealthy = temp.root().join("stores/unhealthy");
    fs::create_dir_all(unhealthy.join("openspec/specs")).unwrap();
    temp.metadata(&unhealthy, "version: 1\nid: unhealthy\n");
    let output = temp.run(&["register", path_str(&unhealthy), "--json"]);
    let payload = assert_register_failure(&output, "store_register_root_unhealthy");
    assert_eq!(payload["status"][0]["target"], "openspec.root");
    assert!(
        !payload["status"][0]["message"]
            .as_str()
            .unwrap()
            .contains("Git repository with no commits"),
        "{payload}"
    );

    if git_available() {
        let clone = temp.root().join("stores/empty-clone");
        fs::create_dir_all(&clone).unwrap();
        temp.git_ok(&clone, &["init", "-q"]);
        let output = temp.run(&["register", path_str(&clone), "--json"]);
        let payload = assert_register_failure(&output, "store_register_root_unhealthy");
        let message = payload["status"][0]["message"].as_str().unwrap();
        assert!(
            message.contains("Git repository with no commits"),
            "{message}"
        );
        assert!(
            payload["status"][0]["fix"]
                .as_str()
                .unwrap()
                .contains("commit and push the origin store"),
            "{payload}"
        );
    }
}

#[test]
fn register_conflicts_and_already_registered() {
    let temp = Temp::new();
    let root = temp.root().join("stores/acme");
    temp.healthy_root(&root, "config.yaml", "schema: spec-driven\n");
    temp.metadata(&root, "version: 1\nid: acme\n");
    let other = temp.root().join("stores/other");
    fs::create_dir_all(&other).unwrap();
    temp.registry_one("acme", &other);

    let output = temp.run(&["register", path_str(&root), "--json"]);
    assert_register_failure(&output, "store_id_conflict");

    temp.registry_one("other", &root);
    let output = temp.run(&["register", path_str(&root), "--json"]);
    assert_register_failure(&output, "store_path_conflict");

    fs::remove_file(temp.registry_path()).unwrap();
    let output = temp.run(&["register", path_str(&root), "--json"]);
    assert!(output.status.success(), "{}", stderr(&output));
    let first = fs::read_to_string(temp.registry_path()).unwrap();

    let output = temp.run(&["register", path_str(&root), "--json"]);
    assert!(output.status.success(), "{}", stderr(&output));
    let payload = json(&output);
    assert_eq!(payload["registry"]["registered"], false);
    assert_eq!(payload["registry"]["already_registered"], true);
    assert_eq!(payload["status"][0]["code"], "store_already_registered");
    assert_eq!(payload["status"][0]["severity"], "info");
    assert_eq!(payload["status"][0]["target"], "store.registry");
    assert_eq!(fs::read_to_string(temp.registry_path()).unwrap(), first);
}

#[test]
fn register_observed_origin_goes_to_registry_only() {
    if !git_available() {
        return;
    }
    let temp = Temp::new();
    let root = temp.root().join("stores/observed");
    temp.healthy_root(&root, "config.yaml", "schema: spec-driven\n");
    temp.metadata(
        &root,
        "version: 1\nid: observed\nremote: https://canonical.test/observed.git\n",
    );
    temp.git_ok(&root, &["init", "-q"]);
    temp.git_ok(
        &root,
        &[
            "remote",
            "add",
            "origin",
            "https://observed.test/team/observed.git",
        ],
    );

    let output = temp.run(&["register", path_str(&root), "--json"]);
    assert!(output.status.success(), "{}", stderr(&output));
    let registry = fs::read_to_string(temp.registry_path()).unwrap();
    assert!(
        registry.contains("remote: https://observed.test/team/observed.git"),
        "{registry}"
    );
    assert!(!registry.contains("canonical.test"), "{registry}");
    assert_eq!(
        fs::read_to_string(root.join(".openspec-store/store.yaml")).unwrap(),
        "version: 1\nid: observed\nremote: https://canonical.test/observed.git\n"
    );

    let output = temp.run(&["register", path_str(&root)]);
    assert!(output.status.success(), "{}", stderr(&output));
    let stdout = text(&output);
    assert!(stdout.contains("Store registered: observed"), "{stdout}");
    assert!(
        stdout.contains(
            "Share it: teammates clone https://canonical.test/observed.git and run openspec store register <path>."
        ),
        "{stdout}"
    );
}

#[test]
fn register_human_output_uses_tilde_and_next_steps() {
    let temp = Temp::new();
    let root = temp.home().join("openspec/human");
    temp.healthy_root(&root, "config.yaml", "schema: spec-driven\n");
    temp.metadata(&root, "version: 1\nid: human\n");

    let output = temp.run(&["register", "~/openspec/human"]);
    assert!(output.status.success(), "{}", stderr(&output));
    assert_eq!(
        text(&output),
        "Store registered: human\nLocation: ~/openspec/human\nOpenSpec root: ready\nRegistry: registered\n\nNext: run normal OpenSpec commands against this store, for example:\n  openspec new change <change-id> --store human\n"
    );
}

#[test]
fn unregister_removes_registry_entry_and_keeps_files() {
    let temp = Temp::new();
    let root = temp.root().join("stores/acme");
    temp.healthy_root(&root, "config.yaml", "schema: spec-driven\n");
    temp.metadata(&root, "version: 1\nid: acme\n");
    temp.registry_one("acme", &root);

    let output = temp.run(&["unregister", "acme", "--json"]);
    assert!(
        output.status.success(),
        "stdout:\n{}\nstderr:\n{}",
        text(&output),
        stderr(&output)
    );
    let raw = text(&output);
    assert_cleanup_order(&raw);
    let payload = json(&output);
    assert_eq!(payload["store"]["id"], "acme");
    assert_eq!(payload["store"]["root"], path_str(&root));
    assert_eq!(
        payload["store"]["metadata_path"],
        path_str(&root.join(".openspec-store/store.yaml"))
    );
    assert_eq!(
        payload["registry"],
        serde_json::json!({
            "path": path_str(&temp.registry_path()),
            "removed": true,
        })
    );
    assert_eq!(
        payload["files"],
        serde_json::json!({
            "deleted": false,
            "deleted_path": serde_json::Value::Null,
            "left_on_disk": path_str(&root),
        })
    );
    assert_eq!(payload["status"], serde_json::json!([]));
    assert!(root.join(".openspec-store/store.yaml").is_file());
    assert_eq!(
        fs::read_to_string(temp.registry_path()).unwrap(),
        "version: 1\nstores: {}\n"
    );

    let output = temp.run(&["unregister", "acme", "--json"]);
    assert_cleanup_failure(&output, "store_not_found");
    assert!(root.is_dir());

    let output = temp.run(&["unregister", "Bad_Id", "--json"]);
    assert_cleanup_failure(&output, "invalid_store_id");
}

#[test]
fn unregister_human_reports_kept_files() {
    let temp = Temp::new();
    let root = temp.home().join("openspec/kept");
    temp.healthy_root(&root, "config.yaml", "schema: spec-driven\n");
    temp.metadata(&root, "version: 1\nid: kept\n");
    temp.registry_one("kept", &root);

    let output = temp.run(&["unregister", "kept"]);
    assert!(output.status.success(), "{}", stderr(&output));
    assert_eq!(
        text(&output),
        "Unregistered store: kept\nFiles kept at: ~/openspec/kept\n"
    );
    assert!(root.is_dir());
}

#[test]
fn remove_success_deletes_after_registry_write() {
    let temp = Temp::new();
    let root = temp.root().join("stores/gone");
    temp.healthy_root(&root, "config.yaml", "schema: spec-driven\n");
    temp.metadata(&root, "version: 1\nid: gone\n");
    temp.registry_one("gone", &root);

    let output = temp.run(&["remove", "gone", "--yes", "--json"]);
    assert!(
        output.status.success(),
        "stdout:\n{}\nstderr:\n{}",
        text(&output),
        stderr(&output)
    );
    let raw = text(&output);
    assert_cleanup_order(&raw);
    let payload = json(&output);
    assert_eq!(payload["store"]["id"], "gone");
    assert_eq!(
        payload["files"],
        serde_json::json!({
            "deleted": true,
            "deleted_path": path_str(&root),
            "left_on_disk": serde_json::Value::Null,
        })
    );
    assert_eq!(payload["status"], serde_json::json!([]));
    assert!(!root.exists());
    assert_eq!(
        fs::read_to_string(temp.registry_path()).unwrap(),
        "version: 1\nstores: {}\n"
    );

    let output = temp.run(&["remove", "gone", "--yes", "--json"]);
    assert_cleanup_failure(&output, "store_not_found");
}

#[test]
fn remove_human_success() {
    let temp = Temp::new();
    let root = temp.home().join("openspec/bye");
    temp.healthy_root(&root, "config.yaml", "schema: spec-driven\n");
    temp.metadata(&root, "version: 1\nid: bye\n");
    temp.registry_one("bye", &root);

    let output = temp.run(&["remove", "bye", "--yes"]);
    assert!(output.status.success(), "{}", stderr(&output));
    assert_eq!(
        text(&output),
        "Removed store: bye\nDeleted: ~/openspec/bye\n"
    );
    assert!(!root.exists());
}

#[test]
fn remove_without_yes_requires_confirmation() {
    let temp = Temp::new();
    let root = temp.root().join("stores/kept");
    temp.healthy_root(&root, "config.yaml", "schema: spec-driven\n");
    temp.metadata(&root, "version: 1\nid: kept\n");
    temp.registry_one("kept", &root);

    let output = temp.run(&["remove", "kept", "--json"]);
    let payload = assert_cleanup_failure(&output, "store_remove_confirmation_required");
    assert_eq!(payload["status"][0]["target"], "store.root");
    assert_eq!(
        payload["status"][0]["fix"],
        "openspec store remove kept --yes"
    );
    assert!(root.is_dir());
    assert!(temp.registry_path().is_file());

    let output = temp.run(&["remove", "kept"]);
    assert_eq!(output.status.code(), Some(1));
    assert!(stderr(&output).contains("Error: Pass --yes to delete store files"));
    assert!(root.is_dir());
}

#[test]
fn remove_missing_root_unregisters_and_warns() {
    let temp = Temp::new();
    let root = temp.root().join("stores/missing");
    temp.registry_one("missing", &root);

    let output = temp.run(&["remove", "missing", "--yes", "--json"]);
    assert!(output.status.success(), "{}", stderr(&output));
    let raw = text(&output);
    assert_cleanup_order(&raw);
    let payload = json(&output);
    assert_eq!(
        payload["files"],
        serde_json::json!({
            "deleted": false,
            "deleted_path": serde_json::Value::Null,
            "left_on_disk": serde_json::Value::Null,
        })
    );
    assert_eq!(payload["status"][0]["severity"], "warning");
    assert_eq!(payload["status"][0]["code"], "store_root_missing");
    assert_eq!(payload["status"][0]["target"], "store.root");
    assert_eq!(
        payload["status"][0]["message"],
        "Store files were already missing."
    );
    assert_eq!(
        fs::read_to_string(temp.registry_path()).unwrap(),
        "version: 1\nstores: {}\n"
    );

    let output = temp.run(&["remove", "missing", "--yes"]);
    assert_eq!(output.status.code(), Some(1));
}

#[test]
fn remove_missing_root_human_line() {
    let temp = Temp::new();
    let root = temp.home().join("openspec/missing");
    temp.registry_one("missing", &root);

    let output = temp.run(&["remove", "missing", "--yes"]);
    assert!(output.status.success(), "{}", stderr(&output));
    assert_eq!(
        text(&output),
        "Removed store: missing\nFiles were already missing: ~/openspec/missing\nNote: Store files were already missing.\n"
    );
}

#[test]
fn remove_non_directory_is_refused() {
    let temp = Temp::new();
    let root = temp.root().join("stores/a-file");
    fs::create_dir_all(root.parent().unwrap()).unwrap();
    fs::write(&root, "keep\n").unwrap();
    temp.registry_one("a-file", &root);

    let output = temp.run(&["remove", "a-file", "--yes", "--json"]);
    let payload = assert_cleanup_failure(&output, "store_remove_path_not_directory");
    assert_eq!(payload["status"][0]["target"], "store.root");
    assert_eq!(fs::read_to_string(&root).unwrap(), "keep\n");
    assert!(temp.registry_path().is_file());
}

#[cfg(unix)]
#[test]
fn remove_symlinked_root_and_broken_symlink_are_refused() {
    use std::os::unix::fs::symlink;

    let temp = Temp::new();
    let target = temp.root().join("stores/real");
    temp.healthy_root(&target, "config.yaml", "schema: spec-driven\n");
    temp.metadata(&target, "version: 1\nid: real\n");
    let link = temp.root().join("stores/link");
    symlink(&target, &link).unwrap();
    temp.registry_one("link", &link);

    for path in [path_str(&link).to_owned(), format!("{}/", path_str(&link))] {
        temp.registry_one("link", &PathBuf::from(&path));
        let output = temp.run(&["remove", "link", "--yes", "--json"]);
        let payload = assert_cleanup_failure(&output, "store_remove_symlinked_root");
        assert_eq!(payload["status"][0]["target"], "store.root");
        assert_eq!(
            payload["status"][0]["message"],
            format!(
                "Store remove refuses to delete a symlinked store root: {}.",
                path
            )
        );
        assert_eq!(
            payload["status"][0]["fix"],
            "Run \"openspec store unregister link\" to forget the registration without deleting files."
        );
        assert!(target.is_dir());
        assert!(
            fs::symlink_metadata(&link)
                .unwrap()
                .file_type()
                .is_symlink()
        );
        assert!(temp.registry_path().is_file());
    }

    let broken = temp.root().join("stores/broken");
    symlink(temp.root().join("stores/nowhere"), &broken).unwrap();
    temp.registry_one("broken", &broken);
    let output = temp.run(&["remove", "broken", "--yes", "--json"]);
    assert_cleanup_failure(&output, "store_remove_symlinked_root");
    assert!(
        fs::symlink_metadata(&broken)
            .unwrap()
            .file_type()
            .is_symlink()
    );

    let output = temp.run(&["unregister", "broken", "--json"]);
    assert!(output.status.success(), "{}", stderr(&output));
    assert!(
        fs::symlink_metadata(&broken)
            .unwrap()
            .file_type()
            .is_symlink()
    );
}

#[cfg(unix)]
#[test]
fn remove_trailing_slash_and_dot_normalize_before_lstat() {
    use std::os::unix::fs::symlink;

    let temp = Temp::new();
    let real = temp.root().join("stores/real");
    temp.healthy_root(&real, "config.yaml", "schema: spec-driven\n");
    temp.metadata(&real, "version: 1\nid: real\n");
    let link = temp.root().join("stores/link");
    symlink(&real, &link).unwrap();

    // A trailing separator on a symlink must not follow the link.
    temp.registry_one("link", &PathBuf::from(format!("{}/", path_str(&link))));
    let output = temp.run(&["remove", "link", "--yes", "--json"]);
    assert_cleanup_failure(&output, "store_remove_symlinked_root");

    // A trailing separator on a real directory is normalized away.
    let success = temp.root().join("stores/slash");
    temp.healthy_root(&success, "config.yaml", "schema: spec-driven\n");
    temp.metadata(&success, "version: 1\nid: slash\n");
    temp.registry_one("slash", &PathBuf::from(format!("{}/", path_str(&success))));
    let output = temp.run(&["remove", "slash", "--yes", "--json"]);
    assert!(output.status.success(), "{}", stderr(&output));
    assert!(!success.exists());

    // A `.` component is removed rather than followed as a distinct target.
    let dot = temp.root().join("stores/dot");
    temp.healthy_root(&dot, "config.yaml", "schema: spec-driven\n");
    temp.metadata(&dot, "version: 1\nid: dot\n");
    temp.registry_one("dot", &PathBuf::from(format!("{}/.", path_str(&dot))));
    let output = temp.run(&["remove", "dot", "--yes", "--json"]);
    assert!(output.status.success(), "{}", stderr(&output));
    assert!(!dot.exists());
}

#[cfg(unix)]
#[test]
fn remove_dotdot_component_is_refused() {
    let temp = Temp::new();
    let root = temp.root().join("stores/up");
    temp.healthy_root(&root, "config.yaml", "schema: spec-driven\n");
    temp.metadata(&root, "version: 1\nid: up\n");
    let traversal = root.join("..").join("up");
    temp.registry_one("up", &traversal);

    let output = temp.run(&["remove", "up", "--yes", "--json"]);
    let payload = assert_cleanup_failure(&output, "store_remove_unsafe_path");
    assert_eq!(payload["status"][0]["target"], "store.root");
    assert_eq!(
        payload["status"][0]["message"],
        format!(
            "Store remove refuses a store path containing '..': {}.",
            path_str(&traversal)
        )
    );
    assert!(
        payload["status"][0]["fix"]
            .as_str()
            .unwrap()
            .contains("openspec store unregister up"),
        "{payload}"
    );
    assert!(root.is_dir());
    assert!(temp.registry_path().is_file());
}

#[test]
fn remove_metadata_missing_and_id_mismatch() {
    let temp = Temp::new();
    let root = temp.root().join("stores/nometa");
    temp.healthy_root(&root, "config.yaml", "schema: spec-driven\n");
    temp.registry_one("nometa", &root);
    let output = temp.run(&["remove", "nometa", "--yes", "--json"]);
    let payload = assert_cleanup_failure(&output, "store_remove_metadata_missing");
    assert_eq!(payload["status"][0]["target"], "store.metadata");

    let mismatch = temp.root().join("stores/mismatch");
    temp.healthy_root(&mismatch, "config.yaml", "schema: spec-driven\n");
    temp.metadata(&mismatch, "version: 1\nid: other\n");
    temp.registry_one("mismatch", &mismatch);
    let output = temp.run(&["remove", "mismatch", "--yes", "--json"]);
    let payload = assert_cleanup_failure(&output, "store_metadata_id_mismatch");
    assert_eq!(
        payload["status"][0]["message"],
        "Store metadata id 'other' does not match requested id 'mismatch'."
    );
    assert!(mismatch.is_dir());
    assert!(temp.registry_path().is_file());
}

#[test]
fn remove_home_directory_is_refused() {
    let temp = Temp::new();
    let home = temp.home();
    temp.metadata(&home, "version: 1\nid: home\n");
    temp.registry_one("home", &home);

    let output = temp.run(&["remove", "home", "--yes", "--json"]);
    let payload = assert_cleanup_failure(&output, "store_remove_unsafe_home");
    assert_eq!(payload["status"][0]["target"], "store.root");
    assert_eq!(
        payload["status"][0]["message"],
        format!(
            "Store remove refuses to delete the user home directory: {}.",
            path_str(&home)
        )
    );
    assert!(home.is_dir());
    assert!(temp.registry_path().is_file());
}

#[test]
fn remove_nested_registered_store_is_refused() {
    let temp = Temp::new();
    let outer = temp.root().join("stores/outer");
    let inner = outer.join("inner");
    temp.healthy_root(&outer, "config.yaml", "schema: spec-driven\n");
    temp.metadata(&outer, "version: 1\nid: outer\n");
    temp.healthy_root(&inner, "config.yaml", "schema: spec-driven\n");
    temp.metadata(&inner, "version: 1\nid: inner\n");
    temp.registry_two(("outer", &outer), ("inner", &inner));

    let output = temp.run(&["remove", "outer", "--yes", "--json"]);
    let payload = assert_cleanup_failure(&output, "store_remove_contains_registered_store");
    let message = payload["status"][0]["message"].as_str().unwrap();
    assert!(message.contains("another registered store"), "{message}");
    assert!(
        message.contains(&format!("'inner' ({})", path_str(&inner))),
        "{message}"
    );
    assert!(
        payload["status"][0]["fix"]
            .as_str()
            .unwrap()
            .contains("openspec store unregister inner"),
        "{payload}"
    );
    assert!(outer.is_dir());
    assert!(inner.is_dir());
    assert!(temp.registry_path().is_file());
}

#[cfg(unix)]
#[test]
fn remove_deletion_failure_keeps_registry_removed_and_warns() {
    use std::os::unix::fs::PermissionsExt;

    let temp = Temp::new();
    let root = temp.root().join("stores/locked");
    temp.healthy_root(&root, "config.yaml", "schema: spec-driven\n");
    temp.metadata(&root, "version: 1\nid: locked\n");
    let locked = root.join("locked-child");
    fs::create_dir_all(&locked).unwrap();
    fs::write(locked.join("file.txt"), "content\n").unwrap();
    fs::set_permissions(&locked, fs::Permissions::from_mode(0o555)).unwrap();
    // Running as root bypasses the permission denial; skip that environment.
    if fs::write(locked.join("probe"), b"x").is_ok() {
        fs::remove_file(locked.join("probe")).unwrap();
        fs::set_permissions(&locked, fs::Permissions::from_mode(0o755)).unwrap();
        return;
    }
    temp.registry_one("locked", &root);

    let output = temp.run(&["remove", "locked", "--yes", "--json"]);
    assert!(output.status.success(), "{}", stderr(&output));
    let payload = json(&output);
    assert_eq!(
        payload["files"],
        serde_json::json!({
            "deleted": false,
            "deleted_path": serde_json::Value::Null,
            "left_on_disk": serde_json::Value::Null,
        })
    );
    assert_eq!(payload["status"][0]["severity"], "warning");
    assert_eq!(payload["status"][0]["code"], "store_files_left_on_disk");
    assert_eq!(
        payload["status"][0]["fix"],
        format!("Delete the folder manually: {}", path_str(&root))
    );
    assert!(
        payload["status"][0]["message"]
            .as_str()
            .unwrap()
            .starts_with("The registration was removed, but deleting "),
        "{payload}"
    );
    assert!(
        fs::read_to_string(temp.registry_path())
            .unwrap()
            .contains("stores: {}")
    );
    assert!(root.is_dir());

    fs::set_permissions(&locked, fs::Permissions::from_mode(0o755)).unwrap();
}

#[cfg(unix)]
#[test]
fn managed_registry_symlink_refuses_unregister_write() {
    use std::os::unix::fs::symlink;

    let temp = Temp::new();
    let root = temp.root().join("stores/acme");
    temp.healthy_root(&root, "config.yaml", "schema: spec-driven\n");
    temp.metadata(&root, "version: 1\nid: acme\n");
    let real = temp.root().join("stores/registry-target.yaml");
    fs::create_dir_all(real.parent().unwrap()).unwrap();
    fs::write(
        &real,
        format!(
            "version: 1\nstores:\n  acme:\n    backend:\n      type: git\n      local_path: {}\n",
            path_str(&root)
        ),
    )
    .unwrap();
    fs::create_dir_all(temp.registry_path().parent().unwrap()).unwrap();
    symlink(&real, temp.registry_path()).unwrap();

    // Read-only list still follows the link.
    let output = temp.run(&["list", "--json"]);
    assert!(output.status.success(), "{}", stderr(&output));
    assert_eq!(json(&output)["stores"][0]["id"], "acme");

    let output = temp.run(&["unregister", "acme", "--json"]);
    let payload = assert_cleanup_failure(&output, "unsafe_managed_path");
    assert_eq!(payload["status"][0]["target"], "store.registry");
    assert_eq!(
        payload["status"][0]["message"],
        format!(
            "Refusing to use {}: managed state path is a symlink.",
            path_str(&temp.registry_path())
        )
    );
    assert_eq!(
        payload["status"][0]["fix"],
        "Replace it with a regular file or remove it."
    );
    assert!(
        fs::symlink_metadata(temp.registry_path())
            .unwrap()
            .file_type()
            .is_symlink()
    );
    assert!(fs::read_to_string(&real).unwrap().contains("acme"));

    // Register writes the registry through the same guarded writer.
    let beta = temp.root().join("stores/beta");
    temp.healthy_root(&beta, "config.yaml", "schema: spec-driven\n");
    temp.metadata(&beta, "version: 1\nid: beta\n");
    let output = temp.run(&["register", path_str(&beta), "--json"]);
    let payload = assert_register_failure(&output, "unsafe_managed_path");
    assert_eq!(payload["status"][0]["target"], "store.registry");
    assert!(beta.join(".openspec-store/store.yaml").is_file());
    assert!(!fs::read_to_string(&real).unwrap().contains("beta"));
}

#[cfg(unix)]
#[test]
fn managed_metadata_symlink_refuses_register_identity_write() {
    use std::os::unix::fs::symlink;

    let temp = Temp::new();
    let root = temp.root().join("stores/acme");
    temp.healthy_root(&root, "config.yaml", "schema: spec-driven\n");
    fs::create_dir_all(root.join(".openspec-store")).unwrap();
    let broken = root.join(".openspec-store/store.yaml");
    symlink(root.join(".openspec-store/missing-target"), &broken).unwrap();

    let output = temp.run(&["register", path_str(&root), "--yes", "--json"]);
    let payload = assert_register_failure(&output, "unsafe_managed_path");
    assert_eq!(payload["status"][0]["target"], "store.metadata");
    assert_eq!(
        payload["status"][0]["message"],
        format!(
            "Refusing to use {}: managed state path is a symlink.",
            path_str(&broken)
        )
    );
    assert_eq!(
        payload["status"][0]["fix"],
        "Replace it with a regular file or remove it."
    );
    assert!(
        fs::symlink_metadata(&broken)
            .unwrap()
            .file_type()
            .is_symlink()
    );
    assert!(!temp.registry_path().exists());
}

#[cfg(unix)]
#[test]
fn managed_metadata_symlink_refuses_setup_write() {
    use std::os::unix::fs::symlink;

    let temp = Temp::new();
    let root = temp.root().join("stores/acme");
    temp.healthy_root(&root, "config.yaml", "schema: spec-driven\n");
    fs::create_dir_all(root.join(".openspec-store")).unwrap();
    let broken = root.join(".openspec-store/store.yaml");
    symlink(root.join(".openspec-store/missing-target"), &broken).unwrap();

    let output = temp.run(&[
        "setup",
        "acme",
        "--path",
        path_str(&root),
        "--no-init-git",
        "--json",
    ]);
    let payload = assert_register_failure(&output, "unsafe_managed_path");
    assert_eq!(payload["status"][0]["target"], "store.metadata");
    assert!(
        fs::symlink_metadata(&broken)
            .unwrap()
            .file_type()
            .is_symlink()
    );
    assert_eq!(
        fs::read_to_string(root.join("openspec/config.yaml")).unwrap(),
        "schema: spec-driven\n"
    );
}

fn mutate_pty(temp: &Temp, args: &[&str]) -> support::Pty {
    support::Pty::new(env!("CARGO_BIN_EXE_pentapro"))
        .args(["compat", "openspec", "store"])
        .args(args)
        .current_dir(temp.project())
        .env("HOME", temp.home())
        .env("OPENSPEC_TELEMETRY", "0")
        .env("OPENSPEC_NO_UPDATE_CHECK", "1")
        .env("OPENSPEC_NO_COMPLETIONS", "1")
        .env("XDG_DATA_HOME", temp.data_base())
        .env("XDG_CONFIG_HOME", temp.0.join("config"))
        .env("GIT_CONFIG_GLOBAL", temp.0.join("gitconfig"))
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env_remove("CI")
        .env_remove("OPEN_SPEC_INTERACTIVE")
}

#[test]
fn interactive_register_confirms_conversion_and_decline_writes_nothing() {
    if !support::script_available() {
        eprintln!("skipping: script(1) unavailable");
        return;
    }
    let temp = Temp::new();
    let root = temp.root().join("stores/acme");
    temp.healthy_root(&root, "config.yaml", "schema: spec-driven\n");

    let declined = mutate_pty(&temp, &["register", path_str(&root)])
        .input("\n")
        .run();
    let out = support::normalize_pty(&declined.stdout);
    let err = support::normalize_pty(&declined.stderr);
    assert_eq!(
        declined.status.code(),
        Some(1),
        "stdout:\n{out}\nstderr:\n{err}"
    );
    assert!(
        out.contains("Turn this OpenSpec root into store 'acme'? (y/N)"),
        "{out}"
    );
    assert!(out.contains("Error: Store register cancelled."), "{out}");
    assert!(!root.join(".openspec-store/store.yaml").exists());
    assert!(!temp.registry_path().exists());

    let accepted = mutate_pty(&temp, &["register", path_str(&root)])
        .input("y\n")
        .run();
    let out = support::normalize_pty(&accepted.stdout);
    let err = support::normalize_pty(&accepted.stderr);
    assert_eq!(
        accepted.status.code(),
        Some(0),
        "stdout:\n{out}\nstderr:\n{err}"
    );
    assert!(out.contains("Store registered: acme"), "{out}");
    assert!(root.join(".openspec-store/store.yaml").is_file());
    assert!(temp.registry_path().is_file());
    assert!(!root.join(".git").exists());
}

#[test]
fn interactive_remove_confirms_after_registration_and_registry_goes_first() {
    if !support::script_available() {
        eprintln!("skipping: script(1) unavailable");
        return;
    }
    let temp = Temp::new();
    let root = temp.root().join("stores/acme");
    temp.healthy_root(&root, "config.yaml", "schema: spec-driven\n");
    temp.metadata(&root, "version: 1\nid: acme\n");
    temp.registry_one("acme", &root);

    let declined = mutate_pty(&temp, &["remove", "acme"]).input("\n").run();
    let out = support::normalize_pty(&declined.stdout);
    let err = support::normalize_pty(&declined.stderr);
    assert_eq!(
        declined.status.code(),
        Some(1),
        "stdout:\n{out}\nstderr:\n{err}"
    );
    assert!(
        out.contains(&format!(
            "Delete local store folder {}? (y/N)",
            path_str(&root)
        )),
        "{out}"
    );
    assert!(out.contains("Error: Store remove cancelled."), "{out}");
    assert!(root.is_dir());
    assert!(temp.registry_path().is_file());

    let accepted = mutate_pty(&temp, &["remove", "acme"]).input("y\n").run();
    let out = support::normalize_pty(&accepted.stdout);
    let err = support::normalize_pty(&accepted.stderr);
    assert_eq!(
        accepted.status.code(),
        Some(0),
        "stdout:\n{out}\nstderr:\n{err}"
    );
    assert!(out.contains("Removed store: acme"), "{out}");
    assert!(!root.exists());
    assert_eq!(
        fs::read_to_string(temp.registry_path()).unwrap(),
        "version: 1\nstores: {}\n"
    );
}

#[test]
fn interactive_remove_unknown_id_fails_before_the_prompt() {
    if !support::script_available() {
        eprintln!("skipping: script(1) unavailable");
        return;
    }
    let temp = Temp::new();
    let output = mutate_pty(&temp, &["remove", "missing"]).input("\n").run();
    let out = support::normalize_pty(&output.stdout);
    let err = support::normalize_pty(&output.stderr);
    assert_eq!(
        output.status.code(),
        Some(1),
        "stdout:\n{out}\nstderr:\n{err}"
    );
    assert!(!out.contains("Delete local store folder"), "{out}");
    assert!(out.contains("Unknown store 'missing'"), "{out}");
}
