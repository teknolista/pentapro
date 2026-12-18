// I4/I5 store and workset suites assert POSIX link/home conventions.
#![cfg(not(windows))]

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
            "pentapro-store-setup-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir_all(path.join("home")).expect("home");
        fs::create_dir_all(path.join("project")).expect("project");
        fs::create_dir_all(path.join("data")).expect("data");
        fs::create_dir_all(path.join("config")).expect("config");
        fs::write(path.join("gitconfig"), "").expect("gitconfig");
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

    fn config_base(&self) -> PathBuf {
        self.0.join("config")
    }

    fn data_dir(&self) -> PathBuf {
        self.data_base().join("openspec")
    }

    fn gitconfig(&self) -> PathBuf {
        self.0.join("gitconfig")
    }

    fn registry_path(&self) -> PathBuf {
        self.data_dir().join("stores/registry.yaml")
    }

    fn setup(&self, args: &[&str]) -> Output {
        self.setup_in_with(&self.project(), args, &self.gitconfig(), true)
    }

    fn setup_in(&self, cwd: &Path, args: &[&str]) -> Output {
        self.setup_in_with(cwd, args, &self.gitconfig(), true)
    }

    #[cfg(unix)]
    fn setup_with_gitconfig(&self, args: &[&str], gitconfig: &Path) -> Output {
        self.setup_in_with(&self.project(), args, gitconfig, true)
    }

    fn setup_without_identity(&self, args: &[&str], gitconfig: &Path) -> Output {
        self.setup_in_with(&self.project(), args, gitconfig, false)
    }

    fn setup_in_with(&self, cwd: &Path, args: &[&str], gitconfig: &Path, identity: bool) -> Output {
        let mut command = Command::new(env!("CARGO_BIN_EXE_pentapro"));
        command
            .current_dir(cwd)
            .env("HOME", self.home())
            .env("OPENSPEC_TELEMETRY", "0")
            .env("OPENSPEC_NO_UPDATE_CHECK", "1")
            .env("OPENSPEC_NO_COMPLETIONS", "1")
            .env("XDG_DATA_HOME", self.data_base())
            .env("XDG_CONFIG_HOME", self.config_base())
            .env("GIT_CONFIG_GLOBAL", gitconfig)
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .env("OPEN_SPEC_INTERACTIVE", "0")
            .env_remove("CI")
            .args(["compat", "openspec", "store", "setup"])
            .args(args);
        if identity {
            command
                .env("GIT_AUTHOR_NAME", "Store Test")
                .env("GIT_AUTHOR_EMAIL", "store@example.test")
                .env("GIT_COMMITTER_NAME", "Store Test")
                .env("GIT_COMMITTER_EMAIL", "store@example.test");
        } else {
            command
                .env_remove("GIT_AUTHOR_NAME")
                .env_remove("GIT_AUTHOR_EMAIL")
                .env_remove("GIT_COMMITTER_NAME")
                .env_remove("GIT_COMMITTER_EMAIL");
        }
        command.output().expect("pentapro")
    }

    fn git(&self, root: &Path, args: &[&str]) -> Output {
        Command::new("git")
            .arg("-C")
            .arg(root)
            .args(args)
            .env("HOME", self.home())
            .env("GIT_CONFIG_GLOBAL", self.gitconfig())
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .env("GIT_AUTHOR_NAME", "Store Test")
            .env("GIT_AUTHOR_EMAIL", "store@example.test")
            .env("GIT_COMMITTER_NAME", "Store Test")
            .env("GIT_COMMITTER_EMAIL", "store@example.test")
            .output()
            .expect("git")
    }

    fn git_ok(&self, root: &Path, args: &[&str]) -> String {
        let output = self.git(root, args);
        assert!(
            output.status.success(),
            "git {args:?} failed: {}",
            String::from_utf8_lossy(&output.stderr)
        );
        String::from_utf8_lossy(&output.stdout).into_owned()
    }

    fn healthy_root(&self, root: &Path, config_name: &str, config: &str) {
        fs::create_dir_all(root.join("openspec/specs")).expect("specs");
        fs::create_dir_all(root.join("openspec/changes/archive")).expect("archive");
        fs::write(root.join("openspec").join(config_name), config).expect("config");
    }

    fn write_metadata(&self, root: &Path, body: &str) {
        fs::create_dir_all(root.join(".openspec-store")).expect("metadata dir");
        fs::write(root.join(".openspec-store/store.yaml"), body).expect("metadata");
    }
}

impl Drop for Temp {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn git_available() -> bool {
    Command::new("git")
        .arg("--version")
        .output()
        .map(|output| output.status.success())
        .unwrap_or(false)
}

fn require_git() -> bool {
    if git_available() {
        true
    } else {
        eprintln!("skipping: git is not available on PATH");
        false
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

fn assert_failure_envelope(output: &Output, code: &str) {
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
    assert_eq!(payload["created_files"], serde_json::json!([]));
    assert_eq!(payload["status"][0]["code"], code, "{raw}");
    assert_key_order(
        &raw,
        &["store", "registry", "git", "created_files", "status"],
    );
}

fn assert_no_registry(temp: &Temp) {
    assert!(
        !temp.registry_path().exists(),
        "registry unexpectedly exists at {}",
        temp.registry_path().display()
    );
}

const CONFIG_TEMPLATE: &str = "schema: spec-driven\n\n# Project context (optional)\n# Add only constraints that should guide OpenSpec artifacts and workflows.\n# Include constraints an agent cannot infer by reading the code.\n# Keep general project documentation and discoverable codebase facts out.\n# Example:\n#   context: |\n#     Designs and tasks must cover Windows, macOS, and Linux\n#     Write all artifacts in Spanish\n\n# Per-artifact rules (optional)\n# Add custom rules for specific artifacts.\n# Example:\n#   rules:\n#     proposal:\n#       - Keep proposals under 500 words\n#       - Always state what is out of scope\n#     tasks:\n#       - Break tasks into chunks of max 2 hours\n\n# Per-operation guidance (optional)\n# Add advisory guidance for how apply and archive work should be conducted.\n# This is separate from artifact rules above.\n# Example:\n#   operations:\n#     apply:\n#       guidance:\n#         - Keep test summaries concise\n#     archive:\n#       guidance:\n#         - Summarize the archive outcome before finishing\n";

const NEW_ARTIFACTS: [&str; 8] = [
    "openspec/",
    "openspec/specs/",
    "openspec/changes/",
    "openspec/changes/archive/",
    "openspec/config.yaml",
    "openspec/specs/.gitkeep",
    "openspec/changes/archive/.gitkeep",
    ".openspec-store/store.yaml",
];

fn expect_created(payload: &Value, expected: &[&str]) {
    assert_eq!(
        payload["created_files"],
        serde_json::json!(expected),
        "{payload}"
    );
}

#[test]
fn setup_new_store_without_git_writes_exact_artifacts() {
    let temp = Temp::new();
    let target = temp.root().join("stores/acme");
    let output = temp.setup(&[
        "acme",
        "--path",
        path_str(&target),
        "--no-init-git",
        "--json",
    ]);
    assert!(
        output.status.success(),
        "stdout:\n{}\nstderr:\n{}",
        text(&output),
        stderr(&output)
    );
    assert!(output.stderr.is_empty(), "{}", stderr(&output));
    let raw = text(&output);
    assert_key_order(
        &raw,
        &["store", "registry", "git", "created_files", "status"],
    );
    assert_key_order(&raw, &["id", "root", "metadata_path"]);
    assert_key_order(&raw, &["path", "registered", "already_registered"]);
    assert_key_order(&raw, &["is_repository", "initialized", "committed"]);

    let payload = json(&output);
    let canonical = fs::canonicalize(&target).expect("canonical");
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
    expect_created(&payload, &NEW_ARTIFACTS);
    assert_eq!(payload["status"], serde_json::json!([]));

    assert_eq!(
        fs::read_to_string(target.join("openspec/config.yaml")).expect("config"),
        CONFIG_TEMPLATE
    );
    assert_eq!(
        fs::read(target.join("openspec/specs/.gitkeep")).expect("specs anchor"),
        b""
    );
    assert_eq!(
        fs::read(target.join("openspec/changes/archive/.gitkeep")).expect("archive anchor"),
        b""
    );
    assert_eq!(
        fs::read_to_string(target.join(".openspec-store/store.yaml")).expect("metadata"),
        "version: 1\nid: acme\n"
    );
    assert_eq!(
        fs::read_to_string(temp.registry_path()).expect("registry"),
        format!(
            "version: 1\nstores:\n  acme:\n    backend:\n      type: git\n      local_path: {}\n",
            path_str(&canonical)
        )
    );
    assert!(!target.join(".git").exists());
    assert!(!temp.data_dir().join("stores/registry.yaml.lock").exists());
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mode = fs::metadata(temp.registry_path())
            .expect("registry metadata")
            .permissions()
            .mode()
            & 0o777;
        assert_eq!(mode, 0o600);
    }

    // The invocation wrote inside the target and the data directory only.
    assert_eq!(
        fs::read_dir(temp.project()).expect("project").count(),
        0,
        "project directory was modified"
    );
    assert_eq!(
        fs::read_dir(temp.home()).expect("home").count(),
        0,
        "home directory was modified"
    );
}

#[test]
fn setup_empty_directory_and_dot_path() {
    let temp = Temp::new();
    let empty = temp.root().join("stores/empty");
    fs::create_dir_all(&empty).expect("empty");
    let output = temp.setup(&[
        "empty",
        "--path",
        path_str(&empty),
        "--no-init-git",
        "--json",
    ]);
    assert!(output.status.success(), "{}", stderr(&output));
    let payload = json(&output);
    expect_created(&payload, &NEW_ARTIFACTS);
    assert_eq!(
        payload["store"]["root"],
        path_str(&fs::canonicalize(&empty).expect("canonical"))
    );

    let dot = temp.root().join("stores/dot");
    fs::create_dir_all(&dot).expect("dot");
    let output = temp.setup_in(&dot, &["dot", "--path", ".", "--no-init-git", "--json"]);
    assert!(output.status.success(), "{}", stderr(&output));
    let payload = json(&output);
    expect_created(&payload, &NEW_ARTIFACTS);
    assert_eq!(
        payload["store"]["root"],
        path_str(&fs::canonicalize(&dot).expect("canonical"))
    );
}

#[test]
fn setup_git_only_directory_is_safe_and_preserves_git() {
    if !require_git() {
        return;
    }
    let temp = Temp::new();
    let target = temp.root().join("stores/git-only");
    fs::create_dir_all(&target).expect("target");
    temp.git_ok(&target, &["init", "-q"]);
    let output = temp.setup(&[
        "git-only",
        "--path",
        path_str(&target),
        "--no-init-git",
        "--json",
    ]);
    assert!(output.status.success(), "{}", stderr(&output));
    let payload = json(&output);
    expect_created(&payload, &NEW_ARTIFACTS);
    assert_eq!(
        payload["git"],
        serde_json::json!({
            "is_repository": true,
            "initialized": false,
            "committed": false,
        })
    );
    assert!(target.join(".git").exists());
}

#[test]
fn setup_healthy_root_preserves_bytes_and_beta_files() {
    let temp = Temp::new();
    let target = temp.root().join("stores/healthy");
    temp.healthy_root(&target, "config.yml", "schema: spec-driven\n# user edit\n");
    fs::write(target.join("openspec/specs/note.md"), "keep\n").expect("note");
    fs::write(target.join("workspace.yaml"), "old: beta\n").expect("workspace");
    fs::write(target.join("AGENTS.md"), "old guidance\n").expect("agents");
    fs::create_dir_all(target.join("initiatives")).expect("initiatives");

    let output = temp.setup(&[
        "healthy",
        "--path",
        path_str(&target),
        "--no-init-git",
        "--json",
    ]);
    assert!(output.status.success(), "{}", stderr(&output));
    let payload = json(&output);
    expect_created(
        &payload,
        &[
            "openspec/changes/archive/.gitkeep",
            ".openspec-store/store.yaml",
        ],
    );
    assert_eq!(
        fs::read_to_string(target.join("openspec/config.yml")).expect("config"),
        "schema: spec-driven\n# user edit\n"
    );
    assert!(!target.join("openspec/config.yaml").exists());
    assert_eq!(
        fs::read_to_string(target.join("openspec/specs/note.md")).expect("note"),
        "keep\n"
    );
    assert_eq!(
        fs::read_to_string(target.join("workspace.yaml")).expect("workspace"),
        "old: beta\n"
    );
    assert_eq!(
        fs::read_to_string(target.join("AGENTS.md")).expect("agents"),
        "old guidance\n"
    );
    assert!(target.join("initiatives").is_dir());
}

#[test]
fn setup_refuses_beta_only_non_empty_and_file_paths() {
    let temp = Temp::new();
    let beta = temp.root().join("stores/beta-only");
    fs::create_dir_all(beta.join("initiatives")).expect("initiatives");
    fs::write(beta.join("workspace.yaml"), "old: beta\n").expect("workspace");
    let output = temp.setup(&[
        "beta-only",
        "--path",
        path_str(&beta),
        "--no-init-git",
        "--json",
    ]);
    assert_failure_envelope(&output, "store_setup_non_empty_directory");
    assert!(!beta.join("openspec").exists());
    assert!(!beta.join(".openspec-store").exists());

    let non_empty = temp.root().join("stores/non-empty");
    fs::create_dir_all(&non_empty).expect("non-empty");
    fs::write(non_empty.join("notes.md"), "hello\n").expect("notes");
    let output = temp.setup(&[
        "non-empty",
        "--path",
        path_str(&non_empty),
        "--no-init-git",
        "--json",
    ]);
    assert_failure_envelope(&output, "store_setup_non_empty_directory");
    assert_eq!(
        fs::read_to_string(non_empty.join("notes.md")).expect("notes"),
        "hello\n"
    );

    let file = temp.root().join("stores/a-file");
    fs::write(&file, "not a directory\n").expect("file");
    let output = temp.setup(&[
        "a-file",
        "--path",
        path_str(&file),
        "--no-init-git",
        "--json",
    ]);
    assert_failure_envelope(&output, "store_setup_path_not_directory");
    assert_eq!(
        fs::read_to_string(&file).expect("file"),
        "not a directory\n"
    );
    assert_no_registry(&temp);
}

#[test]
fn setup_nested_git_refusal_and_no_init_git_opt_out() {
    if !require_git() {
        return;
    }
    let temp = Temp::new();
    let repo = temp.root().join("outer");
    fs::create_dir_all(&repo).expect("repo");
    temp.git_ok(&repo, &["init", "-q"]);
    temp.git_ok(
        &repo,
        &[
            "remote",
            "add",
            "origin",
            "https://example.test/outer/repo.git",
        ],
    );
    let target = repo.join("team-context");

    let output = temp.setup(&["team-context", "--path", path_str(&target), "--json"]);
    assert_failure_envelope(&output, "store_setup_inside_git_repo");
    assert!(!target.exists());

    let output = temp.setup(&[
        "team-context",
        "--path",
        path_str(&target),
        "--no-init-git",
        "--json",
    ]);
    assert!(output.status.success(), "{}", stderr(&output));
    let payload = json(&output);
    assert_eq!(
        payload["git"],
        serde_json::json!({
            "is_repository": false,
            "initialized": false,
            "committed": false,
        })
    );
    assert!(!target.join(".git").exists());
    let registry = fs::read_to_string(temp.registry_path()).expect("registry");
    assert!(
        !registry.contains("outer/repo.git"),
        "the enclosing repository origin leaked into the registry: {registry}"
    );

    // A `.git` file whose gitdir cannot be resolved still marks an enclosing
    // repository through the ancestor fallback.
    let git_like = temp.root().join("git-like");
    fs::create_dir_all(&git_like).expect("git-like");
    fs::write(
        git_like.join(".git"),
        format!("gitdir: {}\n", temp.root().join("missing-gitdir").display()),
    )
    .expect("git file");
    let nested = git_like.join("nested");
    let output = temp.setup(&["nested", "--path", path_str(&nested), "--json"]);
    assert_failure_envelope(&output, "store_setup_inside_git_repo");
    assert!(!nested.exists());
}

#[test]
fn setup_pointer_roots_are_refused() {
    let temp = Temp::new();
    let pointer = temp.root().join("stores/pointer");
    fs::create_dir_all(pointer.join("openspec")).expect("openspec");
    fs::write(
        pointer.join("openspec/config.yaml"),
        "store: other-context\n",
    )
    .expect("config");
    let output = temp.setup(&[
        "pointer-context",
        "--path",
        path_str(&pointer),
        "--no-init-git",
        "--json",
    ]);
    assert_failure_envelope(&output, "store_root_pointer_declared");
    assert!(!pointer.join("openspec/specs").exists());
    assert!(!pointer.join(".openspec-store").exists());

    let malformed = temp.root().join("stores/malformed");
    fs::create_dir_all(malformed.join("openspec")).expect("openspec");
    fs::write(malformed.join("openspec/config.yaml"), "store: [broken\n").expect("config");
    let output = temp.setup(&[
        "malformed-context",
        "--path",
        path_str(&malformed),
        "--no-init-git",
        "--json",
    ]);
    assert_failure_envelope(&output, "invalid_store_pointer");
    assert!(!malformed.join("openspec/specs").exists());

    let non_string = temp.root().join("stores/non-string");
    fs::create_dir_all(non_string.join("openspec")).expect("openspec");
    fs::write(
        non_string.join("openspec/config.yaml"),
        "store:\n  nested: id\n",
    )
    .expect("config");
    let output = temp.setup(&[
        "non-string-context",
        "--path",
        path_str(&non_string),
        "--no-init-git",
        "--json",
    ]);
    assert_failure_envelope(&output, "invalid_store_pointer");
    assert_no_registry(&temp);
}

#[test]
fn setup_metadata_id_mismatch_and_remote_hand_edit() {
    let temp = Temp::new();
    let mismatch = temp.root().join("stores/mismatch");
    temp.write_metadata(&mismatch, "version: 1\nid: other\n");
    let output = temp.setup(&[
        "acme",
        "--path",
        path_str(&mismatch),
        "--no-init-git",
        "--json",
    ]);
    assert_failure_envelope(&output, "store_metadata_id_mismatch");
    assert!(!mismatch.join("openspec").exists());
    assert_eq!(
        fs::read_to_string(mismatch.join(".openspec-store/store.yaml")).expect("metadata"),
        "version: 1\nid: other\n"
    );

    let existing = temp.root().join("stores/existing");
    temp.write_metadata(&existing, "version: 1\nid: acme\n");
    let output = temp.setup(&[
        "acme",
        "--path",
        path_str(&existing),
        "--remote",
        "https://example.test/acme.git",
        "--no-init-git",
        "--json",
    ]);
    assert_failure_envelope(&output, "store_remote_requires_hand_edit");
    assert_eq!(
        fs::read_to_string(existing.join(".openspec-store/store.yaml")).expect("metadata"),
        "version: 1\nid: acme\n"
    );
    assert_no_registry(&temp);
}

#[test]
fn setup_remote_validation_metadata_and_observed_origin() {
    if !require_git() {
        return;
    }
    let temp = Temp::new();
    let empty_remote = temp.root().join("stores/empty-remote");
    let output = temp.setup(&[
        "empty-remote",
        "--path",
        path_str(&empty_remote),
        "--remote",
        "",
        "--no-init-git",
        "--json",
    ]);
    assert_failure_envelope(&output, "store_remote_empty");
    assert!(!empty_remote.exists());

    let fresh = temp.root().join("stores/fresh-remote");
    let output = temp.setup(&[
        "fresh-remote",
        "--path",
        path_str(&fresh),
        "--remote",
        "https://canonical.test/fresh.git",
        "--no-init-git",
        "--json",
    ]);
    assert!(output.status.success(), "{}", stderr(&output));
    assert_eq!(
        fs::read_to_string(fresh.join(".openspec-store/store.yaml")).expect("metadata"),
        "version: 1\nid: fresh-remote\nremote: https://canonical.test/fresh.git\n"
    );
    let registry = fs::read_to_string(temp.registry_path()).expect("registry");
    assert!(
        !registry.contains("canonical.test"),
        "the registry must not record --remote: {registry}"
    );

    let observed = temp.root().join("stores/observed");
    fs::create_dir_all(&observed).expect("observed");
    temp.git_ok(&observed, &["init", "-q"]);
    temp.git_ok(
        &observed,
        &[
            "remote",
            "add",
            "origin",
            "https://observed.test/team/store.git",
        ],
    );
    let output = temp.setup(&[
        "observed",
        "--path",
        path_str(&observed),
        "--remote",
        "https://canonical.test/observed.git",
        "--no-init-git",
        "--json",
    ]);
    assert!(output.status.success(), "{}", stderr(&output));
    let raw = text(&output);
    assert!(
        !raw.contains("\"remotes\""),
        "internal remotes leaked into JSON: {raw}"
    );
    assert_eq!(
        fs::read_to_string(observed.join(".openspec-store/store.yaml")).expect("metadata"),
        "version: 1\nid: observed\nremote: https://canonical.test/observed.git\n"
    );
    let registry = fs::read_to_string(temp.registry_path()).expect("registry");
    assert!(
        registry.contains("remote: https://observed.test/team/store.git"),
        "registry must record the observed origin: {registry}"
    );
    assert!(
        !registry.contains("canonical.test"),
        "registry must not record --remote: {registry}"
    );

    // Human sharing guidance prefers the canonical remote over the origin.
    let output = temp.setup(&["observed", "--path", path_str(&observed)]);
    assert!(output.status.success(), "{}", stderr(&output));
    let stdout = text(&output);
    assert!(
        stdout.contains(
            "Share it: teammates clone https://canonical.test/observed.git and run openspec store register <path>."
        ),
        "{stdout}"
    );
}

#[test]
fn setup_git_initializes_and_commits_the_store_shape() {
    if !require_git() {
        return;
    }
    let temp = Temp::new();
    let target = temp.root().join("stores/committed");
    let output = temp.setup(&["committed", "--path", path_str(&target), "--json"]);
    assert!(output.status.success(), "{}", stderr(&output));
    let payload = json(&output);
    assert_eq!(
        payload["git"],
        serde_json::json!({
            "is_repository": true,
            "initialized": true,
            "committed": true,
        })
    );
    assert_eq!(
        temp.git_ok(&target, &["log", "--format=%s"]).trim(),
        "Initialize OpenSpec store committed"
    );
    let committed = temp.git_ok(&target, &["show", "--name-only", "--format=", "HEAD"]);
    let committed: Vec<&str> = committed.lines().collect();
    assert!(committed.contains(&"openspec/config.yaml"), "{committed:?}");
    assert!(
        committed.contains(&".openspec-store/store.yaml"),
        "{committed:?}"
    );
    assert!(
        committed.contains(&"openspec/specs/.gitkeep"),
        "{committed:?}"
    );
    assert!(
        committed.contains(&"openspec/changes/archive/.gitkeep"),
        "{committed:?}"
    );
    assert_eq!(temp.git_ok(&target, &["status", "--porcelain"]).trim(), "");
}

#[test]
fn setup_existing_repository_commits_only_created_files_and_keeps_staged_work() {
    if !require_git() {
        return;
    }
    let temp = Temp::new();
    let target = temp.root().join("stores/staged");
    fs::create_dir_all(target.join("openspec")).expect("openspec");
    fs::write(
        target.join("openspec/config.yaml"),
        "schema: spec-driven\n# user edit\n",
    )
    .expect("config");
    temp.git_ok(&target, &["init", "-q"]);
    temp.git_ok(&target, &["add", "-A"]);
    temp.git_ok(&target, &["commit", "-q", "-m", "user base"]);
    fs::write(target.join("user-staged.txt"), "user work\n").expect("staged");
    temp.git_ok(&target, &["add", "user-staged.txt"]);

    let output = temp.setup(&["staged", "--path", path_str(&target), "--json"]);
    assert!(output.status.success(), "{}", stderr(&output));
    let payload = json(&output);
    assert_eq!(
        payload["git"],
        serde_json::json!({
            "is_repository": true,
            "initialized": false,
            "committed": true,
        })
    );
    let committed = temp.git_ok(&target, &["show", "--name-only", "--format=", "HEAD"]);
    let committed: Vec<&str> = committed.lines().collect();
    assert!(
        committed.contains(&".openspec-store/store.yaml"),
        "{committed:?}"
    );
    assert!(
        committed.contains(&"openspec/specs/.gitkeep"),
        "{committed:?}"
    );
    assert!(
        committed.contains(&"openspec/changes/archive/.gitkeep"),
        "{committed:?}"
    );
    assert!(
        !committed.contains(&"user-staged.txt"),
        "user-staged file leaked into the setup commit: {committed:?}"
    );
    assert!(
        !committed.contains(&"openspec/config.yaml"),
        "pre-existing config must not be added by a pre-existing-repo commit: {committed:?}"
    );
    let status = temp.git_ok(&target, &["status", "--porcelain"]);
    assert!(status.contains("A  user-staged.txt"), "{status}");
    assert_eq!(
        fs::read_to_string(target.join("openspec/config.yaml")).expect("config"),
        "schema: spec-driven\n# user edit\n"
    );

    let before = temp.git_ok(&target, &["rev-list", "--count", "HEAD"]);
    let output = temp.setup(&["staged", "--path", path_str(&target), "--json"]);
    assert!(output.status.success(), "{}", stderr(&output));
    let payload = json(&output);
    expect_created(&payload, &[]);
    assert_eq!(payload["status"][0]["code"], "store_already_registered");
    assert_eq!(payload["registry"]["registered"], false);
    assert_eq!(payload["registry"]["already_registered"], true);
    assert_eq!(payload["git"]["committed"], false);
    let after = temp.git_ok(&target, &["rev-list", "--count", "HEAD"]);
    assert_eq!(before, after, "a rerun must not commit");
}

#[test]
fn setup_identity_preflight_leaves_no_files() {
    if !require_git() {
        return;
    }
    let temp = Temp::new();
    let strict = temp.root().join("strict-gitconfig");
    fs::write(&strict, "[user]\n\tuseConfigOnly = true\n").expect("strict config");
    let target = temp.root().join("stores/no-identity");
    let output = temp.setup_without_identity(
        &["no-identity", "--path", path_str(&target), "--json"],
        &strict,
    );
    assert_failure_envelope(&output, "store_git_identity_missing");
    let payload = json(&output);
    assert!(
        payload["status"][0]["fix"]
            .as_str()
            .unwrap()
            .contains("git config --global user.name"),
        "{payload}"
    );
    assert!(!target.exists(), "identity preflight must precede writes");
    assert_no_registry(&temp);

    let output = temp.setup_without_identity(
        &[
            "no-identity",
            "--path",
            path_str(&target),
            "--no-init-git",
            "--json",
        ],
        &strict,
    );
    assert!(output.status.success(), "{}", stderr(&output));
    assert!(!target.join(".git").exists());
}

#[cfg(unix)]
#[test]
fn setup_commit_failure_unstages_and_rolls_back_created_files() {
    if !require_git() {
        return;
    }
    use std::os::unix::fs::PermissionsExt;

    let temp = Temp::new();
    let hooks = temp.root().join("hooks");
    fs::create_dir_all(&hooks).expect("hooks");
    let hook = hooks.join("pre-commit");
    fs::write(&hook, "#!/bin/sh\nexit 1\n").expect("hook");
    fs::set_permissions(&hook, fs::Permissions::from_mode(0o755)).expect("hook mode");
    let config = temp.root().join("hooked-gitconfig");
    fs::write(
        &config,
        format!("[core]\n\thooksPath = {}\n", hooks.display()),
    )
    .expect("hooked config");

    let target = temp.root().join("stores/rollback-new");
    let output = temp.setup_with_gitconfig(
        &["rollback-new", "--path", path_str(&target), "--json"],
        &config,
    );
    assert_failure_envelope(&output, "store_git_commit_failed");
    assert!(
        !target.exists(),
        "a half-made repository must be rolled back"
    );
    assert_no_registry(&temp);

    // A pre-existing repository keeps its history and its .git directory, but
    // the files this run created are removed.
    let existing = temp.root().join("stores/rollback-existing");
    temp.healthy_root(&existing, "config.yaml", "schema: spec-driven\n");
    temp.git_ok(&existing, &["init", "-q"]);
    temp.git_ok(&existing, &["add", "-A"]);
    temp.git_ok(&existing, &["commit", "-q", "-m", "user base"]);
    let head = temp.git_ok(&existing, &["rev-parse", "HEAD"]);
    let output = temp.setup_with_gitconfig(
        &["rollback-existing", "--path", path_str(&existing), "--json"],
        &config,
    );
    assert_failure_envelope(&output, "store_git_commit_failed");
    assert!(existing.join(".git").exists());
    assert_eq!(
        fs::read_to_string(existing.join("openspec/config.yaml")).expect("config"),
        "schema: spec-driven\n"
    );
    assert!(!existing.join(".openspec-store").exists());
    assert!(!existing.join("openspec/specs/.gitkeep").exists());
    assert!(!existing.join("openspec/changes/archive/.gitkeep").exists());
    assert_eq!(temp.git_ok(&existing, &["rev-parse", "HEAD"]), head);
    assert_eq!(
        temp.git_ok(&existing, &["status", "--porcelain"]),
        "",
        "a failed commit must not leave setup's files staged"
    );
    assert_no_registry(&temp);
}

#[test]
fn setup_rerun_missing_artifact_remote_refresh_and_init_git() {
    if !require_git() {
        return;
    }
    let temp = Temp::new();
    let target = temp.root().join("stores/rerun");
    let output = temp.setup(&[
        "rerun",
        "--path",
        path_str(&target),
        "--no-init-git",
        "--json",
    ]);
    assert!(output.status.success(), "{}", stderr(&output));

    fs::remove_file(target.join("openspec/config.yaml")).expect("remove config");
    let output = temp.setup(&["rerun", "--path", path_str(&target), "--json"]);
    assert!(output.status.success(), "{}", stderr(&output));
    let payload = json(&output);
    expect_created(&payload, &["openspec/config.yaml"]);
    assert_eq!(payload["registry"]["registered"], false);
    assert_eq!(payload["registry"]["already_registered"], true);
    assert_eq!(
        payload["git"],
        serde_json::json!({
            "is_repository": false,
            "initialized": false,
            "committed": false,
        })
    );
    assert_eq!(
        fs::read_to_string(target.join("openspec/config.yaml")).expect("config"),
        CONFIG_TEMPLATE
    );

    let output = temp.setup(&["rerun", "--path", path_str(&target), "--init-git", "--json"]);
    assert!(output.status.success(), "{}", stderr(&output));
    let payload = json(&output);
    expect_created(&payload, &[]);
    assert_eq!(payload["status"][0]["code"], "store_already_registered");
    assert_eq!(
        payload["git"],
        serde_json::json!({
            "is_repository": true,
            "initialized": true,
            "committed": true,
        })
    );
    assert_eq!(
        temp.git_ok(&target, &["log", "--format=%s"]).trim(),
        "Initialize OpenSpec store rerun"
    );

    temp.git_ok(
        &target,
        &["remote", "add", "origin", "https://observed.test/rerun.git"],
    );
    let output = temp.setup(&["rerun", "--path", path_str(&target), "--json"]);
    assert!(output.status.success(), "{}", stderr(&output));
    let payload = json(&output);
    expect_created(&payload, &[]);
    assert_eq!(payload["status"][0]["code"], "store_already_registered");
    assert_eq!(payload["registry"]["registered"], true);
    assert_eq!(payload["registry"]["already_registered"], true);
    let registry = fs::read_to_string(temp.registry_path()).expect("registry");
    assert!(
        registry.contains("remote: https://observed.test/rerun.git"),
        "{registry}"
    );
}

#[test]
fn setup_registry_conflicts() {
    let temp = Temp::new();
    let registered = temp.root().join("stores/registered");
    fs::create_dir_all(&registered).expect("registered");
    let registry = format!(
        "version: 1\nstores:\n  acme:\n    backend:\n      type: git\n      local_path: {}\n",
        path_str(&fs::canonicalize(&registered).expect("canonical"))
    );
    fs::create_dir_all(temp.registry_path().parent().expect("stores")).expect("stores");
    fs::write(temp.registry_path(), &registry).expect("registry");

    let other = temp.root().join("stores/other-checkout");
    let output = temp.setup(&[
        "acme",
        "--path",
        path_str(&other),
        "--no-init-git",
        "--json",
    ]);
    assert_failure_envelope(&output, "store_id_conflict");
    assert!(!other.exists());

    let output = temp.setup(&[
        "other",
        "--path",
        path_str(&registered),
        "--no-init-git",
        "--json",
    ]);
    assert_failure_envelope(&output, "store_path_conflict");
    assert!(!registered.join("openspec").exists());
    assert!(!registered.join(".openspec-store").exists());
    assert_eq!(
        fs::read_to_string(temp.registry_path()).expect("registry"),
        registry
    );
}

#[test]
fn setup_registry_busy_rolls_back_and_reports_the_lock() {
    let temp = Temp::new();
    let lock = temp.data_dir().join("stores/registry.yaml.lock");
    fs::create_dir_all(lock.parent().expect("stores")).expect("stores");
    fs::write(&lock, "other-owner").expect("lock");
    let target = temp.root().join("stores/busy");
    let output = temp.setup(&[
        "busy",
        "--path",
        path_str(&target),
        "--no-init-git",
        "--json",
    ]);
    assert_failure_envelope(&output, "store_registry_busy");
    assert!(!target.exists(), "created files must be rolled back");
    assert_eq!(fs::read_to_string(&lock).expect("lock"), "other-owner");
    assert!(!temp.registry_path().exists());
}

#[test]
fn setup_human_output_substitutes_home_and_failure_uses_error_lines() {
    let temp = Temp::new();
    let target = temp.home().join("openspec/human");
    let target_string = target.to_string_lossy();
    let output = temp.setup(&["human", "--path", &target_string, "--no-init-git"]);
    assert!(output.status.success(), "{}", stderr(&output));
    assert_eq!(
        text(&output),
        "Store ready: human\nLocation: ~/openspec/human\nOpenSpec root: ready\nRegistry: registered\n\nNext: run normal OpenSpec commands against this store, for example:\n  openspec new change <change-id> --store human\n"
    );

    let non_empty = temp.root().join("stores/human-failure");
    fs::create_dir_all(&non_empty).expect("dir");
    fs::write(non_empty.join("notes.md"), "x\n").expect("notes");
    let output = temp.setup(&[
        "human-failure",
        "--path",
        path_str(&non_empty),
        "--no-init-git",
    ]);
    assert_eq!(output.status.code(), Some(1));
    assert!(output.stdout.is_empty());
    let stderr = stderr(&output);
    assert!(
        stderr.contains("Error: Store setup does not support initializing a non-empty folder"),
        "{stderr}"
    );
    assert!(stderr.contains("Fix: Choose an empty folder"), "{stderr}");
}

#[cfg(unix)]
#[test]
fn setup_preflights_a_symlinked_registry_parent_before_creating_anything() {
    use std::os::unix::fs::symlink;

    let temp = Temp::new();
    let data_dir = temp.data_dir();
    fs::create_dir_all(&data_dir).expect("data dir");
    let real = temp.root().join("real-stores");
    fs::create_dir_all(&real).expect("real stores");
    symlink(&real, data_dir.join("stores")).expect("stores link");
    let target = temp.root().join("stores/acme");

    let output = temp.setup(&[
        "acme",
        "--path",
        path_str(&target),
        "--no-init-git",
        "--json",
    ]);
    assert_eq!(output.status.code(), Some(1));
    let payload = json(&output);
    assert_eq!(payload["status"][0]["code"], "unsafe_managed_path");
    assert_eq!(payload["status"][0]["target"], "store.registry");
    assert!(
        payload["status"][0]["message"]
            .as_str()
            .unwrap()
            .contains("managed state directory is a symlink")
    );
    assert!(!target.exists(), "preflight must not create the store root");
    assert!(!real.join("registry.yaml").exists(), "no registry write");
}

#[test]
fn setup_requires_id_path_and_a_kebab_id() {
    let temp = Temp::new();
    let output = temp.setup(&["--json"]);
    assert_failure_envelope(&output, "store_setup_id_required");

    let output = temp.setup(&["acme", "--json"]);
    assert_failure_envelope(&output, "store_setup_path_required");

    let target = temp.root().join("stores/bad-id");
    let output = temp.setup(&[
        "Bad_Id",
        "--path",
        path_str(&target),
        "--no-init-git",
        "--json",
    ]);
    assert_failure_envelope(&output, "invalid_store_id");
    assert!(!target.exists());
    assert_no_registry(&temp);
}

#[test]
fn setup_help_and_unknown_option() {
    let temp = Temp::new();
    let output = temp.setup(&["--help"]);
    assert!(output.status.success());
    let stdout = text(&output);
    assert!(stdout.contains("Usage: openspec store setup"), "{stdout}");
    assert!(stdout.contains("--path"), "{stdout}");
    assert!(stdout.contains("--no-init-git"), "{stdout}");

    let output = temp.setup(&["acme", "--path", "/tmp/acme", "--unknown"]);
    assert_eq!(output.status.code(), Some(2));
    assert!(output.stdout.is_empty());
}

fn setup_pty(temp: &Temp) -> support::Pty {
    support::Pty::new(env!("CARGO_BIN_EXE_pentapro"))
        .args(["compat", "openspec", "store", "setup", "--no-init-git"])
        .current_dir(temp.project())
        .env("HOME", temp.home())
        .env("OPENSPEC_TELEMETRY", "0")
        .env("OPENSPEC_NO_UPDATE_CHECK", "1")
        .env("OPENSPEC_NO_COMPLETIONS", "1")
        .env("XDG_DATA_HOME", temp.data_base())
        .env("XDG_CONFIG_HOME", temp.config_base())
        .env("GIT_CONFIG_GLOBAL", temp.gitconfig())
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env_remove("CI")
        .env_remove("OPEN_SPEC_INTERACTIVE")
}

#[test]
fn interactive_setup_prompts_summary_and_declines_without_writes() {
    if !support::script_available() {
        eprintln!("skipping: script(1) unavailable");
        return;
    }
    let temp = Temp::new();
    let output = setup_pty(&temp).input("acme\n\nn\n").run();
    let out = support::normalize_pty(&output.stdout);
    let err = support::normalize_pty(&output.stderr);
    assert_eq!(
        output.status.code(),
        Some(1),
        "stdout:\n{out}\nstderr:\n{err}"
    );
    for line in [
        "Store name:",
        "Where should this store live? [~/openspec/acme]",
        "OpenSpec will create:",
        "  Store: acme",
        "  Location: ~/openspec/acme",
        "  Git: not initialized",
        "Create this store? (Y/n)",
    ] {
        assert!(out.contains(line), "missing {line:?} in:\n{out}");
    }
    assert!(out.contains("Error: Store setup cancelled."), "{out}");
    assert!(
        out.contains("Fix: Rerun setup when you are ready."),
        "{out}"
    );
    assert!(!temp.home().join("openspec/acme").exists());
    assert_no_registry(&temp);
}

#[test]
fn interactive_setup_accepts_the_defaults() {
    if !support::script_available() {
        eprintln!("skipping: script(1) unavailable");
        return;
    }
    let temp = Temp::new();
    let output = setup_pty(&temp).input("acme\n\n\n").run();
    let out = support::normalize_pty(&output.stdout);
    let err = support::normalize_pty(&output.stderr);
    assert_eq!(
        output.status.code(),
        Some(0),
        "stdout:\n{out}\nstderr:\n{err}"
    );
    let store = temp.home().join("openspec/acme");
    assert!(store.join("openspec/config.yaml").is_file(), "{out}");
    assert!(store.join(".openspec-store/store.yaml").is_file());
    assert!(temp.registry_path().is_file());
    assert!(out.contains("Store ready: acme"), "{out}");
    assert!(out.contains("Registry: registered"), "{out}");
}

#[test]
fn interactive_setup_ctrl_c_exits_130_without_writes() {
    if !support::script_available() {
        eprintln!("skipping: script(1) unavailable");
        return;
    }
    let temp = Temp::new();
    let output = setup_pty(&temp)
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
    assert_no_registry(&temp);
    assert!(!temp.home().join("openspec").exists());
}
