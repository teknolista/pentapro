// Linux/POSIX differential suite (I9-D-21); Windows uses native journeys.
#![cfg(not(windows))]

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
        let p = std::env::temp_dir().join(format!(
            "pentapro-compat-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&p).unwrap();
        #[cfg(target_os = "macos")]
        let p = fs::canonicalize(&p).unwrap();
        fs::create_dir(p.join("home")).unwrap();
        fs::create_dir(p.join("project")).unwrap();
        Self(p)
    }
    fn project(&self) -> PathBuf {
        self.0.join("project")
    }
    fn home(&self) -> PathBuf {
        self.0.join("home")
    }
    fn run(&self, args: &[&str]) -> Output {
        self.run_in(&self.project(), args)
    }
    fn run_in(&self, directory: &Path, args: &[&str]) -> Output {
        self.run_env_in(directory, args, &[])
    }
    fn run_env(&self, args: &[&str], envs: &[(&str, &str)]) -> Output {
        self.run_env_in(&self.project(), args, envs)
    }
    fn run_env_in(&self, directory: &Path, args: &[&str], envs: &[(&str, &str)]) -> Output {
        let mut command = Command::new(env!("CARGO_BIN_EXE_pro5"));
        command
            .current_dir(directory)
            .env("HOME", self.home())
            .env("OPENSPEC_TELEMETRY", "0")
            .env("OPENSPEC_NO_UPDATE_CHECK", "1")
            .env("OPENSPEC_NO_COMPLETIONS", "1")
            .env_remove("XDG_CONFIG_HOME")
            .env_remove("XDG_DATA_HOME")
            .args(args);
        for (key, value) in envs {
            command.env(key, value);
        }
        command.output().unwrap()
    }
    fn spec(&self, name: &str, bytes: &[u8]) {
        let p = self.project().join("openspec/specs").join(name);
        fs::create_dir_all(&p).unwrap();
        fs::write(p.join("spec.md"), bytes).unwrap();
    }
    fn global_config(&self, body: &str) {
        let dir = self.home().join(".config/openspec");
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join("config.json"), body).unwrap();
    }
    fn registry(&self, body: &str) {
        let path = self
            .home()
            .join(".local/share/openspec/stores/registry.yaml");
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, body).unwrap();
    }
    fn registry_one(&self, id: &str, root: &Path) {
        self.registry(&format!(
            "version: 1\nstores:\n  {id}:\n    backend:\n      type: git\n      local_path: {}\n",
            root.display()
        ));
    }
    fn make_store(&self, id: &str, config: &str) -> PathBuf {
        let root = self.0.join("stores").join(id);
        fs::create_dir_all(root.join("openspec/specs")).unwrap();
        fs::create_dir_all(root.join("openspec/changes/archive")).unwrap();
        fs::write(root.join("openspec/config.yaml"), config).unwrap();
        fs::create_dir_all(root.join(".openspec-store")).unwrap();
        fs::write(
            root.join(".openspec-store/store.yaml"),
            format!("version: 1\nid: {id}\n"),
        )
        .unwrap();
        root
    }
    fn store_spec(&self, store: &Path, id: &str, bytes: &[u8]) {
        let p = store.join("openspec/specs").join(id);
        fs::create_dir_all(&p).unwrap();
        fs::write(p.join("spec.md"), bytes).unwrap();
    }
}
impl Drop for Temp {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).ok();
    }
}
fn v(out: &Output) -> serde_json::Value {
    serde_json::from_slice(&out.stdout).unwrap()
}
const SPEC: &str = "# Alpha\n\n## Purpose\n\nA capability.\n\n## Requirements\n\n### Requirement: Login\n\nThe system SHALL allow access.\n\n#### Scenario: Success\n\n- **WHEN** login\n- **THEN** yes\n";
#[test]
fn basic_journey_and_unsupported() {
    let t = Temp::new();
    t.spec("alpha", SPEC.as_bytes());
    let before = fs::read(t.project().join("openspec/specs/alpha/spec.md")).unwrap();
    let out = t.run(&["compat", "openspec", "list", "--specs", "--json"]);
    assert!(out.status.success());
    assert_eq!(v(&out)["specs"][0]["requirementCount"], 1);
    let out = t.run(&[
        "compat", "openspec", "show", "alpha", "--type", "spec", "--json",
    ]);
    assert!(out.status.success());
    let json = v(&out);
    assert_eq!(
        json["requirements"][0]["text"],
        "The system SHALL allow access."
    );
    assert_eq!(json["requirements"][0]["scenarios"][0]["name"], "Success");
    let out = t.run(&["compat", "openspec", "show", "alpha", "--type", "spec"]);
    assert_eq!(out.stdout, [SPEC.as_bytes(), b"\n"].concat());
    // I9-R9 removes the pre-I9 requirement to pass --type for an
    // unambiguous single-item validation; the item is auto-detected.
    let out = t.run(&["compat", "openspec", "validate", "alpha"]);
    assert!(out.status.success());
    assert!(String::from_utf8_lossy(&out.stdout).contains("Specification 'alpha' is valid"));
    assert_eq!(
        before,
        fs::read(t.project().join("openspec/specs/alpha/spec.md")).unwrap()
    );
}
#[test]
fn parsing_bad_utf8_fences_and_errors() {
    let t = Temp::new();
    t.spec("alpha",b"\xef\xbb\xbf# X\r\n## Purpose\r\nInvalid \xff text\r\n## Requirements\r\n```\r\n### Fake\r\n```\r\n### Requirement: Real ###\r\n**ID**: A\r\nText\r\n#### Scenario: Here ###\r\nBody\r\n");
    let out = t.run(&[
        "compat", "openspec", "show", "alpha", "--type", "spec", "--json",
    ]);
    assert!(out.status.success());
    let x = v(&out);
    assert_eq!(x["overview"], "Invalid \u{fffd} text");
    assert_eq!(x["requirementCount"], 1);
    assert_eq!(x["requirements"][0]["name"], "Real");
    assert_eq!(x["requirements"][0]["text"], "Text");
    assert_eq!(x["requirements"][0]["scenarios"][0]["name"], "Here");
    t.spec("alpha", b"# Missing purpose\n");
    let list = t.run(&["compat", "openspec", "list", "--specs", "--json"]);
    assert_eq!(v(&list)["specs"][0]["requirementCount"], 0);
    let show = t.run(&[
        "compat", "openspec", "show", "alpha", "--type", "spec", "--json",
    ]);
    assert_eq!(show.status.code(), Some(1));
    assert_eq!(
        v(&show)["status"][0]["message"],
        "Spec must have a Purpose section"
    );
}
#[test]
fn missing_root_and_conservative_rules() {
    let t = Temp::new();
    let list = t.run(&["compat", "openspec", "list", "--specs", "--json"]);
    assert_eq!(list.status.code(), Some(1));
    assert_eq!(v(&list)["status"][0]["code"], "no_openspec_root");
    let show = t.run(&[
        "compat", "openspec", "show", "alpha", "--type", "spec", "--json",
    ]);
    assert_eq!(v(&show)["status"][0]["code"], "show_error");
    t.spec("alpha", SPEC.as_bytes());
    let config = t.project().join("openspec/config.yaml");
    let malformed = "schema: [broken\n";
    fs::write(&config, malformed).unwrap();
    // I4: a malformed pointer in a planning-shaped root no longer refuses;
    // the nearest root wins and the pointer is ignored.
    let out = t.run(&["compat", "openspec", "list", "--specs", "--json"]);
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let json = v(&out);
    assert_eq!(json["root"]["source"], "nearest");
    assert_eq!(json["specs"][0]["id"], "alpha");
    assert_eq!(fs::read_to_string(&config).unwrap(), malformed);
}

#[test]
fn unsupported_ordering() {
    let t = Temp::new();
    t.spec("alpha", SPEC.as_bytes());
    t.spec("nested/second", SPEC.as_bytes());
    let out = t.run(&["compat", "openspec", "list", "--specs", "--json"]);
    assert_eq!(out.status.code(), Some(2));
    assert_eq!(out.stderr, b"unsupported spec identifier ordering\n");
}
#[cfg(unix)]
#[test]
fn symlink_discovery_containment() {
    use std::os::unix::fs::symlink;
    let t = Temp::new();
    t.spec("real", SPEC.as_bytes());
    let specs = t.project().join("openspec/specs");
    fs::create_dir(specs.join("inside")).unwrap();
    symlink("../real/spec.md", specs.join("inside/spec.md")).unwrap();
    fs::create_dir(specs.join("bad")).unwrap();
    let outside = t.0.join("outside.md");
    fs::write(&outside, "outside").unwrap();
    symlink(&outside, specs.join("bad/spec.md")).unwrap();
    let out = t.run(&[
        "compat", "openspec", "show", "real", "--type", "spec", "--json",
    ]);
    assert_eq!(out.status.code(), Some(1));
    assert!(
        v(&out)["status"][0]["message"]
            .as_str()
            .unwrap()
            .contains("outside the allowed directory")
    );
    fs::remove_file(specs.join("bad/spec.md")).unwrap();
    let out = t.run(&[
        "compat", "openspec", "show", "inside", "--type", "spec", "--json",
    ]);
    assert!(out.status.success());
    fs::create_dir(specs.join("broken")).unwrap();
    symlink("missing.md", specs.join("broken/spec.md")).unwrap();
    let out = t.run(&[
        "compat", "openspec", "show", "broken", "--type", "spec", "--json",
    ]);
    assert!(
        v(&out)["status"][0]["message"]
            .as_str()
            .unwrap()
            .contains("dangling symbolic link")
    );
}
#[test]
fn nested_explicit_root_unchanged() {
    let t = Temp::new();
    t.spec("alpha", SPEC.as_bytes());
    let sub = t.project().join("nested");
    fs::create_dir(&sub).unwrap();
    let out = Command::new(env!("CARGO_BIN_EXE_pro5"))
        .current_dir(&sub)
        .env("HOME", t.0.join("home"))
        .env("OPENSPEC_TELEMETRY", "0")
        .env("OPENSPEC_NO_UPDATE_CHECK", "1")
        .env("OPENSPEC_NO_COMPLETIONS", "1")
        .env_remove("XDG_CONFIG_HOME")
        .env_remove("XDG_DATA_HOME")
        .args(["compat", "openspec", "list", "--specs", "--json"])
        .output()
        .unwrap();
    assert_eq!(v(&out)["root"]["path"], t.project().to_str().unwrap());
    assert!(Path::new(&t.project()).exists());
}

#[test]
fn ecmascript_whitespace_in_spec_content() {
    let t = Temp::new();
    t.spec(
        "alpha",
        "# X\n## Purpose\n\u{feff}Hello\u{feff}\n## Requirements\n### Requirement: A\nBody\n"
            .as_bytes(),
    );
    let out = t.run(&[
        "compat", "openspec", "show", "alpha", "--type", "spec", "--json",
    ]);
    assert!(out.status.success());
    assert_eq!(v(&out)["overview"], "Hello");
    t.spec(
        "alpha",
        "# X\n## Purpose\n\u{0085}Hello\u{0085}\n## Requirements\n### Requirement: A\nBody\n"
            .as_bytes(),
    );
    let out = t.run(&[
        "compat", "openspec", "show", "alpha", "--type", "spec", "--json",
    ]);
    assert!(out.status.success());
    assert_eq!(v(&out)["overview"], "\u{0085}Hello\u{0085}");
}

#[test]
fn reject_global_config_and_store_without_mutation() {
    let t = Temp::new();
    t.spec("alpha", SPEC.as_bytes());
    t.global_config("sentinel");
    // I4: the nearest root wins before the global config is read.
    let out = t.run(&["compat", "openspec", "list", "--specs", "--json"]);
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert_eq!(v(&out)["specs"][0]["id"], "alpha");
    assert!(out.stderr.is_empty());
    assert_eq!(
        fs::read_to_string(t.home().join(".config/openspec/config.json")).unwrap(),
        "sentinel"
    );
    fs::remove_dir_all(t.home().join(".config")).unwrap();
    // The marker path is specs/.openspec-store/store.yaml; a different
    // sentinel under specs/ does not disqualify the planning shape.
    let sentinel = t.project().join("openspec/specs/.openspec-store");
    fs::write(&sentinel, "sentinel").unwrap();
    let out = t.run(&["compat", "openspec", "list", "--specs", "--json"]);
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert_eq!(v(&out)["specs"][0]["id"], "alpha");
    assert_eq!(fs::read_to_string(&sentinel).unwrap(), "sentinel");
}

#[cfg(unix)]
#[test]
fn explicit_directory_symlink_and_mode_zero_preflight() {
    use std::os::unix::fs::{PermissionsExt, symlink};
    let t = Temp::new();
    t.spec("real", SPEC.as_bytes());
    let specs = t.project().join("openspec/specs");
    symlink("real", specs.join("alias")).unwrap();
    let out = t.run(&[
        "compat", "openspec", "show", "alias", "--type", "spec", "--json",
    ]);
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert_eq!(v(&out)["id"], "alias");
    fs::set_permissions(&specs, fs::Permissions::from_mode(0o0)).unwrap();
    let out = t.run(&["compat", "openspec", "list", "--specs", "--json"]);
    fs::set_permissions(&specs, fs::Permissions::from_mode(0o755)).unwrap();
    // I4 follows upstream: an unreadable specs directory is a list_error.
    assert_eq!(out.status.code(), Some(1));
    let json = v(&out);
    assert_eq!(json["status"][0]["code"], "list_error");
    assert!(
        json["status"][0]["message"]
            .as_str()
            .unwrap()
            .contains("EACCES: permission denied, scandir"),
        "{json}"
    );
}

#[cfg(unix)]
#[test]
fn permission_matrix_selected_read_error_and_preflight_refusal() {
    use std::os::unix::fs::PermissionsExt;
    let t = Temp::new();
    t.spec("alpha", SPEC.as_bytes());
    fs::create_dir_all(t.project().join("openspec/changes")).unwrap();
    fs::write(
        t.project().join("openspec/config.yaml"),
        "schema: spec-driven\n",
    )
    .unwrap();
    let spec = t.project().join("openspec/specs/alpha/spec.md");
    fs::set_permissions(&spec, fs::Permissions::from_mode(0o0)).unwrap();
    let out = t.run(&[
        "compat", "openspec", "validate", "alpha", "--type", "spec", "--json",
    ]);
    fs::set_permissions(&spec, fs::Permissions::from_mode(0o644)).unwrap();
    assert_eq!(out.status.code(), Some(1));
    let report = v(&out);
    assert_eq!(report["items"][0]["issues"][0]["path"], "file");
    let message = report["items"][0]["issues"][0]["message"].as_str().unwrap();
    assert!(
        message.contains("EACCES: permission denied, open"),
        "{message}"
    );
    assert_eq!(report["items"][0]["issues"].as_array().unwrap().len(), 1);
    let capability = t.project().join("openspec/specs/alpha");
    fs::set_permissions(&capability, fs::Permissions::from_mode(0o0)).unwrap();
    let out = t.run(&[
        "compat", "openspec", "validate", "alpha", "--type", "spec", "--json",
    ]);
    fs::set_permissions(&capability, fs::Permissions::from_mode(0o755)).unwrap();
    assert_eq!(out.status.code(), Some(1));
    let report = v(&out);
    assert_eq!(report["status"][0]["code"], "validate_error");
    let message = report["status"][0]["message"].as_str().unwrap();
    assert!(
        message.contains("EACCES: permission denied, scandir"),
        "{message}"
    );
    assert!(out.stderr.is_empty());
    // I4 has no blanket root preflight: each mode-zero path now yields its
    // command-specific upstream outcome instead of exit 2.
    for (relative, expected) in [
        ("openspec/specs", "validate_error"),
        ("openspec/changes", "validate_error"),
        ("openspec/config.yaml", "unreadable_config"),
        ("openspec", "validate_error"),
    ] {
        let target = t.project().join(relative);
        let original = if target.is_dir() { 0o755 } else { 0o644 };
        fs::set_permissions(&target, fs::Permissions::from_mode(0o0)).unwrap();
        let out = t.run(&[
            "compat", "openspec", "validate", "alpha", "--type", "spec", "--json",
        ]);
        fs::set_permissions(&target, fs::Permissions::from_mode(original)).unwrap();
        assert_eq!(out.status.code(), Some(1), "{relative}");
        let report = v(&out);
        assert_eq!(report["status"][0]["code"], expected, "{relative}");
        if expected == "unreadable_config" {
            assert!(
                report["status"][0]["message"]
                    .as_str()
                    .unwrap()
                    .starts_with("Could not read "),
                "{relative}"
            );
        }
    }
}

#[test]
fn ecmascript_line_terminators_in_headings_and_fence_info() {
    let t = Temp::new();
    let prefix = "# Alpha\n\n## Purpose\n\nPurpose text\n\n## Requirements\n\n";
    for separator in ['\u{2028}', '\u{2029}'] {
        for suffix in [
            format!("### Requirement: A{separator}B\nBody\n"),
            format!("### Requirement: A{separator}\nBody\n"),
            format!("```foo{separator}`\n### Requirement: Hidden\nBody\n```\n"),
        ] {
            t.spec("alpha", format!("{prefix}{suffix}").as_bytes());
            let out = t.run(&[
                "compat", "openspec", "show", "alpha", "--type", "spec", "--json",
            ]);
            assert!(
                out.status.success(),
                "{}",
                String::from_utf8_lossy(&out.stderr)
            );
            assert_eq!(v(&out)["requirementCount"], 0, "{suffix:?}");
        }
    }
    t.spec(
        "alpha",
        format!("{prefix}### Requirement: Normal\nBody\n").as_bytes(),
    );
    let out = t.run(&[
        "compat", "openspec", "show", "alpha", "--type", "spec", "--json",
    ]);
    assert!(out.status.success());
    assert_eq!(v(&out)["requirementCount"], 1);
}

#[cfg(unix)]
#[test]
fn external_directory_file_link_back_into_project_is_rejected() {
    use std::os::unix::fs::symlink;
    let t = Temp::new();
    let specs = t.project().join("openspec/specs");
    fs::create_dir_all(&specs).unwrap();
    let docs = t.project().join("docs");
    fs::create_dir(&docs).unwrap();
    fs::write(docs.join("spec.md"), SPEC).unwrap();
    let outside = t.0.join("outside");
    fs::create_dir(&outside).unwrap();
    symlink(docs.join("spec.md"), outside.join("spec.md")).unwrap();
    symlink(&outside, specs.join("alpha")).unwrap();
    let expected = format!(
        "Path is outside the allowed directory: {}",
        specs.join("alpha").display()
    );
    let out = t.run(&[
        "compat", "openspec", "show", "alpha", "--type", "spec", "--json",
    ]);
    assert_eq!(
        out.status.code(),
        Some(1),
        "{}",
        String::from_utf8_lossy(&out.stdout)
    );
    assert_eq!(v(&out)["status"][0]["message"], expected);
    let out = t.run(&["compat", "openspec", "show", "alpha", "--type", "spec"]);
    assert_eq!(out.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&out.stderr).contains(&expected));
    assert_eq!(fs::read_to_string(docs.join("spec.md")).unwrap(), SPEC);
}

#[test]
fn validate_single_spec_warning_and_strict() {
    let t = Temp::new();
    t.spec("alpha", SPEC.as_bytes());
    let normal = t.run(&[
        "compat", "openspec", "validate", "alpha", "--type", "spec", "--json",
    ]);
    assert!(
        normal.status.success(),
        "{}",
        String::from_utf8_lossy(&normal.stderr)
    );
    assert_eq!(v(&normal)["items"][0]["valid"], true);
    let strict = t.run(&[
        "compat", "openspec", "validate", "alpha", "--type", "spec", "--json", "--strict",
    ]);
    assert_eq!(strict.status.code(), Some(1));
    assert_eq!(v(&strict)["items"][0]["valid"], false);
}

#[test]
fn validate_implicit_root_missing_and_unsupported_syntax() {
    let t = Temp::new();
    let out = t.run(&[
        "compat", "openspec", "validate", "alpha", "--type", "spec", "--json",
    ]);
    assert_eq!(out.status.code(), Some(1));
    let x = v(&out);
    assert_eq!(x["root"]["source"], "implicit");
    assert!(
        x["items"][0]["issues"][0]["message"]
            .as_str()
            .unwrap()
            .starts_with("ENOENT:")
    );
    for args in [
        vec![
            "compat", "openspec", "validate", "alpha", "--type", "spec", "--json", "--json",
        ],
        vec![
            "compat", "openspec", "validate", "alpha", "--type", "spec", "--all",
        ],
    ] {
        let out = t.run(&args);
        assert_eq!(out.status.code(), Some(2));
        assert!(out.stdout.is_empty());
    }
}

#[cfg(unix)]
#[test]
fn validate_follows_composed_link_but_show_rejects_it() {
    use std::os::unix::fs::symlink;
    let t = Temp::new();
    let project = t.project();
    let outside = t.0.join("external");
    fs::create_dir(&outside).unwrap();
    fs::create_dir_all(project.join("openspec/specs")).unwrap();
    fs::create_dir_all(project.join("docs")).unwrap();
    let contents = "# Alpha\n\n## Purpose\nThis capability has a sufficiently descriptive purpose for a test fixture.\n\n## Requirements\n### Requirement: X\nThe system SHALL work.\n#### Scenario: Works\n- **WHEN** started\n- **THEN** it works\n";
    fs::write(project.join("docs/spec.md"), contents).unwrap();
    symlink(project.join("docs/spec.md"), outside.join("spec.md")).unwrap();
    symlink(&outside, project.join("openspec/specs/alpha")).unwrap();
    let show = t.run(&[
        "compat", "openspec", "show", "alpha", "--type", "spec", "--json",
    ]);
    assert_eq!(show.status.code(), Some(1));
    let validate = t.run(&[
        "compat", "openspec", "validate", "alpha", "--type", "spec", "--json",
    ]);
    assert!(
        validate.status.success(),
        "{}",
        String::from_utf8_lossy(&validate.stderr)
    );
    assert_eq!(v(&validate)["items"][0]["valid"], true);
    assert_eq!(
        fs::read_to_string(project.join("docs/spec.md")).unwrap(),
        contents
    );
}

#[test]
fn validate_directory_as_spec_reports_item_error() {
    let t = Temp::new();
    fs::create_dir_all(t.project().join("openspec/specs/alpha/spec.md")).unwrap();
    let out = t.run(&[
        "compat", "openspec", "validate", "alpha", "--type", "spec", "--json",
    ]);
    assert_eq!(out.status.code(), Some(1));
    assert_eq!(
        v(&out)["items"][0]["issues"][0]["message"],
        "EISDIR: illegal operation on a directory, read"
    );
}

#[test]
fn validate_options_permute_and_discovery_precedes_name_guard() {
    let t = Temp::new();
    t.spec("alpha", SPEC.as_bytes());
    fn permute(
        units: &[Vec<&str>],
        start: usize,
        order: &mut Vec<usize>,
        out: &mut Vec<Vec<String>>,
    ) {
        if start == units.len() {
            out.push(
                order
                    .iter()
                    .flat_map(|&i| units[i].iter().map(|s| s.to_string()))
                    .collect(),
            );
            return;
        }
        for i in start..units.len() {
            order.swap(start, i);
            permute(units, start + 1, order, out);
            order.swap(start, i);
        }
    }
    let units: Vec<Vec<&str>> = vec![
        vec!["alpha"],
        vec!["--type", "spec"],
        vec!["--json"],
        vec!["--strict"],
    ];
    let mut order: Vec<usize> = (0..units.len()).collect();
    let mut permutations = Vec::new();
    permute(&units, 0, &mut order, &mut permutations);
    assert_eq!(permutations.len(), 24);
    for args in permutations {
        let mut all = vec!["compat", "openspec", "validate"];
        all.extend(args.iter().map(String::as_str));
        let out = t.run(&all);
        assert_eq!(out.status.code(), Some(1), "{args:?}");
        assert_eq!(v(&out)["items"][0]["valid"], false, "{args:?}");
    }
    let x = t.run(&[
        "compat",
        "openspec",
        "validate",
        "../escape",
        "--type",
        "spec",
        "--json",
    ]);
    assert_eq!(x.status.code(), Some(1));
    assert_eq!(v(&x)["status"][0]["code"], "invalid_item");
    assert_eq!(v(&x)["status"][0]["message"], "Spec id must not be '..'");
}

fn git_in(root: &Path, args: &[&str]) {
    let status = Command::new("git")
        .arg("-C")
        .arg(root)
        .args(args)
        .env("GIT_AUTHOR_NAME", "Store Test")
        .env("GIT_AUTHOR_EMAIL", "store@example.test")
        .env("GIT_COMMITTER_NAME", "Store Test")
        .env("GIT_COMMITTER_EMAIL", "store@example.test")
        .status()
        .expect("git");
    assert!(status.success(), "git {args:?}");
}

#[test]
fn root_store_flag_precedence_banner_and_json() {
    let t = Temp::new();
    let store = t.make_store("acme", "schema: spec-driven\n");
    t.store_spec(&store, "beta", SPEC.as_bytes());
    t.registry_one("acme", &store);
    // The project has its own root; --store must still win.
    t.spec("alpha", SPEC.as_bytes());
    let canonical = fs::canonicalize(&store).unwrap();

    for args in [
        vec!["compat", "openspec", "list", "--specs", "--store", "acme"],
        vec!["compat", "openspec", "list", "--store=acme", "--specs"],
    ] {
        let out = t.run(&args);
        assert!(
            out.status.success(),
            "{}",
            String::from_utf8_lossy(&out.stderr)
        );
        let stdout = String::from_utf8_lossy(&out.stdout);
        assert!(stdout.contains("beta"), "{stdout}");
        assert!(!stdout.contains("alpha"), "{stdout}");
        let stderr = String::from_utf8_lossy(&out.stderr);
        assert!(
            stderr.contains(&format!(
                "Using OpenSpec root: acme ({})",
                canonical.display()
            )),
            "{stderr}"
        );
    }

    let out = t.run(&[
        "compat", "openspec", "list", "--specs", "--json", "--store", "acme",
    ]);
    assert!(out.status.success());
    let json = v(&out);
    assert_eq!(json["root"]["source"], "store");
    assert_eq!(json["root"]["store_id"], "acme");
    assert_eq!(json["root"]["path"], canonical.to_str().unwrap());
    assert!(out.stderr.is_empty());

    let out = t.run(&[
        "compat", "openspec", "show", "beta", "--type", "spec", "--store", "acme",
    ]);
    assert!(out.status.success());
    assert_eq!(out.stdout, [SPEC.as_bytes(), b"\n"].concat());
    assert!(String::from_utf8_lossy(&out.stderr).contains("Using OpenSpec root: acme"));

    let out = t.run(&[
        "compat", "openspec", "validate", "beta", "--type", "spec", "--json", "--store", "acme",
    ]);
    assert!(out.status.success());
    assert_eq!(v(&out)["root"]["source"], "store");
    assert_eq!(v(&out)["root"]["store_id"], "acme");
    assert!(out.stderr.is_empty());
}

#[test]
fn root_store_selection_errors_and_store_path() {
    let t = Temp::new();
    let out = t.run(&[
        "compat",
        "openspec",
        "list",
        "--specs",
        "--json",
        "--store-path",
        "/tmp/store",
    ]);
    assert_eq!(out.status.code(), Some(1));
    let json = v(&out);
    assert_eq!(json["status"][0]["code"], "store_path_not_supported");
    assert_eq!(json["root"], serde_json::Value::Null);
    assert_eq!(json["specs"].as_array().unwrap().len(), 0);

    let out = t.run(&[
        "compat",
        "openspec",
        "show",
        "alpha",
        "--type",
        "spec",
        "--store-path=/tmp/store",
    ]);
    assert_eq!(out.status.code(), Some(1));
    assert!(out.stdout.is_empty());
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(stderr.contains("✖ Error: --store-path is not supported"));
    assert!(stderr.contains("Fix: openspec store register <path>"));

    let out = t.run(&[
        "compat", "openspec", "list", "--specs", "--json", "--store", "Bad_Id",
    ]);
    assert_eq!(v(&out)["status"][0]["code"], "invalid_store_id");

    let out = t.run(&[
        "compat", "openspec", "list", "--specs", "--json", "--store", "acme",
    ]);
    assert_eq!(v(&out)["status"][0]["code"], "no_registered_stores");

    let store = t.make_store("acme", "schema: spec-driven\n");
    t.registry_one("acme", &store);
    let out = t.run(&[
        "compat", "openspec", "list", "--specs", "--json", "--store", "missing",
    ]);
    assert_eq!(out.status.code(), Some(1));
    let json = v(&out);
    assert_eq!(json["status"][0]["code"], "unknown_store");
    assert!(
        json["status"][0]["message"]
            .as_str()
            .unwrap()
            .contains("Registered stores: acme")
    );
}

#[test]
fn root_declared_global_default_and_pointer_warning() {
    let t = Temp::new();
    let store = t.make_store("acme", "schema: spec-driven\n");
    t.store_spec(&store, "beta", SPEC.as_bytes());
    t.registry_one("acme", &store);

    // Config-only project root declares the store.
    fs::create_dir_all(t.project().join("openspec")).unwrap();
    fs::write(t.project().join("openspec/config.yaml"), "store: acme\n").unwrap();
    let out = t.run(&["compat", "openspec", "list", "--specs", "--json"]);
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let json = v(&out);
    assert_eq!(json["root"]["source"], "declared");
    assert_eq!(json["root"]["store_id"], "acme");
    assert_eq!(json["specs"][0]["id"], "beta");
    let out = t.run(&["compat", "openspec", "list", "--specs"]);
    assert!(out.status.success());
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(stdout.contains("beta"), "{stdout}");
    assert!(String::from_utf8_lossy(&out.stderr).contains("Using OpenSpec root: acme"));

    // A real planning shape wins and the pointer is only warned about.
    fs::create_dir_all(t.project().join("openspec/specs/alpha")).unwrap();
    fs::write(t.project().join("openspec/specs/alpha/spec.md"), SPEC).unwrap();
    let out = t.run(&["compat", "openspec", "list", "--specs", "--json"]);
    assert!(out.status.success());
    let json = v(&out);
    assert_eq!(json["root"]["source"], "nearest");
    assert_eq!(json["specs"][0]["id"], "alpha");
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(stderr.contains("declaration is ignored"), "{stderr}");
}

#[test]
fn root_global_default_and_stale_default() {
    let t = Temp::new();
    let store = t.make_store("acme", "schema: spec-driven\n");
    t.registry_one("acme", &store);
    t.global_config(r#"{"defaultStore": "acme"}"#);

    let out = t.run(&["compat", "openspec", "list", "--specs", "--json"]);
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let json = v(&out);
    assert_eq!(json["root"]["source"], "global_default");
    assert_eq!(json["root"]["store_id"], "acme");
    let out = t.run(&["compat", "openspec", "list", "--specs"]);
    assert!(out.status.success());
    assert!(String::from_utf8_lossy(&out.stderr).contains("Using OpenSpec root: acme"));

    // A nearest root beats the machine default.
    t.spec("alpha", SPEC.as_bytes());
    let out = t.run(&["compat", "openspec", "list", "--specs", "--json"]);
    assert!(out.status.success());
    assert_eq!(v(&out)["root"]["source"], "nearest");

    let stale = Temp::new();
    stale.global_config(r#"{"defaultStore": "gone"}"#);
    let out = stale.run(&["compat", "openspec", "list", "--specs", "--json"]);
    assert_eq!(out.status.code(), Some(1));
    let json = v(&out);
    assert_eq!(json["status"][0]["code"], "no_registered_stores");
    assert!(
        json["status"][0]["message"]
            .as_str()
            .unwrap()
            .starts_with("Global defaultStore 'gone': ")
    );
    assert!(
        json["status"][0]["fix"]
            .as_str()
            .unwrap()
            .contains("clear the stale global default")
    );
}

#[test]
fn root_registered_store_hint_and_implicit_policy() {
    let t = Temp::new();
    let store = t.make_store("acme", "schema: spec-driven\n");
    t.registry_one("acme", &store);
    let out = t.run(&["compat", "openspec", "list", "--specs", "--json"]);
    assert_eq!(out.status.code(), Some(1));
    let json = v(&out);
    assert_eq!(json["status"][0]["code"], "no_root_with_registered_stores");
    assert!(
        json["status"][0]["message"]
            .as_str()
            .unwrap()
            .contains("Registered stores: acme")
    );

    // Registered stores block the implicit fallback even for show, so the
    // resolver error is the same one list reports.
    let out = t.run(&[
        "compat", "openspec", "show", "alpha", "--type", "spec", "--json",
    ]);
    assert_eq!(out.status.code(), Some(1));
    assert_eq!(
        v(&out)["status"][0]["code"],
        "no_root_with_registered_stores"
    );

    // Without registered stores, a legacy project.md enables the list
    // implicit root.
    let legacy = Temp::new();
    fs::create_dir_all(legacy.project().join("openspec")).unwrap();
    fs::write(
        legacy.project().join("openspec/project.md"),
        "# Legacy project\n",
    )
    .unwrap();
    let out = legacy.run(&["compat", "openspec", "list", "--specs", "--json"]);
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let json = v(&out);
    assert_eq!(json["root"]["source"], "implicit");
    assert_eq!(json["specs"].as_array().unwrap().len(), 0);
}

#[test]
fn store_list_empty_many_json_and_human() {
    let t = Temp::new();
    let out = t.run(&["compat", "openspec", "store", "list"]);
    assert!(out.status.success());
    assert_eq!(
        String::from_utf8_lossy(&out.stdout),
        "No stores registered.\n\nNext:\n  openspec store setup team-context --path ~/openspec/team-context\n  openspec store register /path/to/store\n"
    );
    assert!(out.stderr.is_empty());

    let out = t.run(&["compat", "openspec", "store", "list", "--json"]);
    assert!(out.status.success());
    assert_eq!(v(&out)["stores"], serde_json::Value::Array(Vec::new()));
    assert_eq!(v(&out)["status"], serde_json::Value::Array(Vec::new()));

    let zed = t.make_store("zed", "schema: spec-driven\n");
    let acme = t.make_store("acme", "schema: spec-driven\n");
    t.registry(&format!(
        "version: 1\nstores:\n  zed:\n    backend:\n      type: git\n      local_path: {}\n  acme:\n    backend:\n      type: git\n      local_path: {}\n",
        zed.display(),
        acme.display()
    ));
    let out = t.run(&["compat", "openspec", "store", "ls", "--json"]);
    assert!(out.status.success());
    let json = v(&out);
    assert_eq!(json["stores"][0]["id"], "acme");
    assert_eq!(json["stores"][0]["root"], acme.to_str().unwrap());
    assert_eq!(json["stores"][1]["id"], "zed");
    assert_eq!(json["status"].as_array().unwrap().len(), 0);

    let out = t.run(&["compat", "openspec", "store", "list"]);
    assert!(out.status.success());
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(stdout.contains("OpenSpec stores (2)"), "{stdout}");
    assert!(stdout.contains("ID              Location"), "{stdout}");
    assert!(
        stdout.find("acme").unwrap() < stdout.find("zed").unwrap(),
        "{stdout}"
    );

    t.registry("version: 1\nstores: [broken\n");
    let out = t.run(&["compat", "openspec", "store", "list", "--json"]);
    assert_eq!(out.status.code(), Some(1));
    let json = v(&out);
    assert_eq!(json["stores"].as_array().unwrap().len(), 0);
    assert_eq!(json["status"][0]["code"], "invalid_store_registry");
}

#[test]
fn store_doctor_healthy_human_and_json() {
    let t = Temp::new();
    let store = t.make_store("acme", "schema: spec-driven\n");
    t.registry_one("acme", &store);

    let out = t.run(&["compat", "openspec", "store", "doctor", "--json"]);
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let json = v(&out);
    assert_eq!(json["status"].as_array().unwrap().len(), 0);
    let inspected = &json["stores"][0];
    assert_eq!(inspected["id"], "acme");
    assert_eq!(inspected["root"], store.to_str().unwrap());
    assert_eq!(
        inspected["metadata_path"],
        store.join(".openspec-store/store.yaml").to_str().unwrap()
    );
    assert_eq!(inspected["openspec_root"]["present"], true);
    assert_eq!(inspected["openspec_root"]["config"]["present"], true);
    assert_eq!(inspected["openspec_root"]["healthy"], true);
    assert_eq!(inspected["metadata"]["present"], true);
    assert_eq!(inspected["metadata"]["valid"], true);
    assert_eq!(inspected["metadata"]["id"], "acme");
    assert_eq!(inspected["metadata"]["remote"], serde_json::Value::Null);
    assert_eq!(inspected["git"]["is_repository"], false);
    assert_eq!(inspected["git"]["has_commits"], serde_json::Value::Null);
    assert_eq!(inspected["status"].as_array().unwrap().len(), 0);

    let out = t.run(&["compat", "openspec", "store", "doctor"]);
    assert!(out.status.success());
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(stdout.contains("Store doctor"), "{stdout}");
    assert!(stdout.contains("OpenSpec root: ok"), "{stdout}");
    assert!(stdout.contains("Metadata: ok"), "{stdout}");
    assert!(stdout.contains("Git: not detected"), "{stdout}");
    assert!(stdout.contains("Issues: none"), "{stdout}");
}

#[test]
fn store_doctor_failure_states() {
    let t = Temp::new();
    let out = t.run(&["compat", "openspec", "store", "doctor", "--json"]);
    assert!(out.status.success());
    assert_eq!(v(&out)["stores"].as_array().unwrap().len(), 0);

    let out = t.run(&["compat", "openspec", "store", "doctor", "missing", "--json"]);
    assert_eq!(out.status.code(), Some(1));
    let json = v(&out);
    assert_eq!(json["stores"].as_array().unwrap().len(), 0);
    assert_eq!(json["status"][0]["code"], "store_not_found");

    let out = t.run(&["compat", "openspec", "store", "doctor", "Bad_Id", "--json"]);
    assert_eq!(v(&out)["status"][0]["code"], "invalid_store_id");

    let store = t.make_store("acme", "schema: spec-driven\n");
    t.registry_one("acme", &store);

    // Incomplete root: a missing config is reported, metadata stays healthy.
    fs::remove_file(store.join("openspec/config.yaml")).unwrap();
    let out = t.run(&["compat", "openspec", "store", "doctor", "--json"]);
    let json = v(&out);
    assert_eq!(json["stores"][0]["openspec_root"]["healthy"], false);
    assert!(
        json["stores"][0]["openspec_root"]["status"]
            .as_array()
            .unwrap()
            .iter()
            .any(|status| status["code"] == "openspec_config_missing")
    );

    // Missing root.
    let missing = t.0.join("stores/gone");
    t.registry_one("acme", &missing);
    let out = t.run(&["compat", "openspec", "store", "doctor", "--json"]);
    let json = v(&out);
    assert_eq!(json["stores"][0]["status"][0]["code"], "store_root_missing");
    assert_eq!(
        json["stores"][0]["openspec_root"]["present"],
        serde_json::Value::Null
    );

    // Not a directory.
    let file = t.0.join("stores/not-a-dir");
    fs::write(&file, "file").unwrap();
    t.registry_one("acme", &file);
    let out = t.run(&["compat", "openspec", "store", "doctor", "--json"]);
    assert_eq!(
        v(&out)["stores"][0]["status"][0]["code"],
        "store_root_not_directory"
    );

    // Metadata missing, then invalid YAML.
    let healthy = t.make_store("beta", "schema: spec-driven\n");
    t.registry_one("beta", &healthy);
    fs::remove_file(healthy.join(".openspec-store/store.yaml")).unwrap();
    let out = t.run(&["compat", "openspec", "store", "doctor", "--json"]);
    let json = v(&out);
    assert_eq!(
        json["stores"][0]["status"][0]["code"],
        "store_metadata_missing"
    );
    assert_eq!(json["stores"][0]["metadata"]["present"], false);

    fs::write(
        healthy.join(".openspec-store/store.yaml"),
        "version: [broken\n",
    )
    .unwrap();
    let out = t.run(&["compat", "openspec", "store", "doctor", "--json"]);
    assert_eq!(
        v(&out)["stores"][0]["status"][0]["code"],
        "invalid_store_metadata"
    );
}

#[test]
fn store_doctor_git_facts_and_fragile_dirs() {
    let t = Temp::new();
    let store = t.make_store("acme", "schema: spec-driven\n");
    t.registry_one("acme", &store);
    git_in(&store, &["init", "-q"]);
    git_in(&store, &["add", "-A"]);
    git_in(&store, &["commit", "-q", "-m", "initial"]);

    let out = t.run(&["compat", "openspec", "store", "doctor", "--json"]);
    assert!(out.status.success());
    let json = v(&out);
    let inspected = &json["stores"][0];
    assert_eq!(inspected["git"]["is_repository"], true);
    assert_eq!(inspected["git"]["has_commits"], true);
    assert_eq!(inspected["git"]["has_uncommitted_changes"], false);
    assert_eq!(inspected["git"]["has_remote"], false);
    assert_eq!(inspected["git"]["origin_url"], serde_json::Value::Null);
    assert!(
        inspected["status"]
            .as_array()
            .unwrap()
            .iter()
            .any(|status| status["code"] == "store_clone_fragile_directories")
    );
    assert!(
        inspected["status"]
            .as_array()
            .unwrap()
            .iter()
            .any(|status| status["message"]
                .as_str()
                .unwrap()
                .contains("openspec/specs/"))
    );

    let no_commits = t.make_store("beta", "schema: spec-driven\n");
    t.registry_one("beta", &no_commits);
    git_in(&no_commits, &["init", "-q"]);
    let out = t.run(&["compat", "openspec", "store", "doctor", "beta", "--json"]);
    assert!(out.status.success());
    let json = v(&out);
    assert_eq!(json["stores"][0]["git"]["has_commits"], false);
    assert!(
        json["stores"][0]["status"]
            .as_array()
            .unwrap()
            .iter()
            .any(|status| status["code"] == "store_git_no_commits")
    );
}

#[test]
fn store_group_surface_and_unsupported_mutations() {
    let t = Temp::new();
    let out = t.run(&["compat", "openspec", "store"]);
    assert_eq!(out.status.code(), Some(1));
    assert!(out.stdout.is_empty());
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(
        stderr.contains("Error: missing subcommand for 'openspec store'."),
        "{stderr}"
    );
    assert!(
        stderr.contains(
            "Store subcommands manage store registration: setup, register, unregister, bind, unbind, remove, list (ls), doctor."
        ),
        "{stderr}"
    );
    assert!(
        stderr.contains("openspec new change <change-id> --store <id>"),
        "{stderr}"
    );

    let out = t.run(&["compat", "openspec", "store", "--json"]);
    assert_eq!(out.status.code(), Some(1));
    let json = v(&out);
    assert_eq!(json["status"][0]["code"], "unknown_store_subcommand");
    assert!(
        json["status"][0]["message"]
            .as_str()
            .unwrap()
            .starts_with("Missing subcommand")
    );

    let out = t.run(&["compat", "openspec", "store", "frobnicate", "--json"]);
    assert_eq!(out.status.code(), Some(1));
    assert_eq!(
        v(&out)["status"][0]["message"],
        "Unknown command 'frobnicate' for 'openspec store'. Store subcommands: setup, register, unregister, bind, unbind, remove, list (ls), doctor."
    );

    let out = t.run(&["compat", "openspec", "store", "context-store"]);
    assert_eq!(out.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&out.stderr).contains("unknown command 'context-store'"));

    let out = t.run(&["compat", "openspec", "store", "new", "change", "demo"]);
    assert_eq!(out.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&out.stderr).contains("openspec new change demo --store <id>"));

    // Setup and the noninteractive mutations are implemented; a missing
    // operand keeps the shared unsupported-syntax refusal.
    let out = t.run(&["compat", "openspec", "store", "setup", "--json"]);
    assert_eq!(out.status.code(), Some(1));
    assert_eq!(v(&out)["status"][0]["code"], "store_setup_id_required");
    let out = t.run(&["compat", "openspec", "store", "register", "--json"]);
    assert_eq!(out.status.code(), Some(1));
    assert_eq!(v(&out)["status"][0]["code"], "store_path_required");
    for subcommand in ["unregister", "remove"] {
        let out = t.run(&["compat", "openspec", "store", subcommand]);
        assert_eq!(out.status.code(), Some(2), "{subcommand}");
        assert!(out.stdout.is_empty(), "{subcommand}");
    }
    assert!(
        !t.home()
            .join(".local/share/openspec/stores/registry.yaml")
            .exists()
    );

    let out = t.run(&["compat", "openspec", "store", "--help"]);
    assert!(out.status.success());
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(stdout.contains("list, ls"));
    assert!(stdout.contains("doctor"));
}

#[test]
fn bound_store_flag_duplicates_and_unknown_flags_refuse() {
    let t = Temp::new();
    t.spec("alpha", SPEC.as_bytes());
    for args in [
        vec![
            "compat", "openspec", "list", "--specs", "--store", "a", "--store", "b",
        ],
        vec![
            "compat",
            "openspec",
            "show",
            "alpha",
            "--type",
            "spec",
            "--store-path",
            "/a",
            "--store-path",
            "/b",
        ],
        vec!["compat", "openspec", "list", "--specs", "--unknown"],
    ] {
        let out = t.run(&args);
        assert_eq!(out.status.code(), Some(2), "{args:?}");
        assert!(out.stdout.is_empty(), "{args:?}");
    }
}

fn make_change(t: &Temp, name: &str, tasks: &str) {
    let dir = t.project().join("openspec/changes").join(name);
    fs::create_dir_all(&dir).unwrap();
    fs::write(dir.join("proposal.md"), "# Proposal\n").unwrap();
    fs::write(dir.join("tasks.md"), tasks).unwrap();
}

fn make_archived(t: &Temp, name: &str, tasks: &str) {
    let dir = t.project().join("openspec/changes/archive").join(name);
    fs::create_dir_all(&dir).unwrap();
    fs::write(dir.join("proposal.md"), "# Proposal\n").unwrap();
    fs::write(dir.join("tasks.md"), tasks).unwrap();
}

#[test]
fn list_changes_match_the_pinned_oracle_shape() {
    let t = Temp::new();
    make_change(&t, "add-search", "# Tasks\n\n- [x] 1.1 Done\n");
    make_change(&t, "update-core", "# Tasks\n\n- [ ] 1.1 Open\n");
    make_archived(&t, "2024-01-01_old", "# Tasks\n\n- [x] 1.1 Done\n");

    let out = t.run(&["compat", "openspec", "list"]);
    assert!(out.status.success());
    let text = String::from_utf8_lossy(&out.stdout);
    assert!(text.starts_with("Changes:\n"), "{text}");
    assert!(text.contains("add-search"));
    assert!(text.contains("✓ Complete"));
    assert!(text.contains("0/1 tasks"));

    let out = t.run(&["compat", "openspec", "list", "--json"]);
    assert!(out.status.success());
    let json = v(&out);
    let changes = json["changes"].as_array().unwrap();
    assert_eq!(changes.len(), 2);
    assert!(changes.iter().all(|c| c.get("archived").is_none()));
    assert!(
        changes
            .iter()
            .any(|c| c["name"] == "add-search" && c["status"] == "complete")
    );
    assert!(
        changes
            .iter()
            .any(|c| c["name"] == "update-core" && c["status"] == "in-progress")
    );
    assert!(changes[0]["lastModified"].as_str().unwrap().ends_with('Z'));

    let out = t.run(&["compat", "openspec", "list", "--archived", "--json"]);
    assert!(out.status.success());
    let json = v(&out);
    let changes = json["changes"].as_array().unwrap();
    assert_eq!(changes.len(), 1);
    assert_eq!(changes[0]["name"], "2024-01-01_old");
    assert_eq!(changes[0]["archived"], true);

    let out = t.run(&["compat", "openspec", "list", "--all", "--json"]);
    assert!(out.status.success());
    let json = v(&out);
    let changes = json["changes"].as_array().unwrap();
    assert_eq!(changes.len(), 3);
    assert_eq!(
        changes
            .iter()
            .find(|c| c["name"] == "2024-01-01_old")
            .unwrap()["archived"],
        true
    );
    assert_eq!(
        changes.iter().find(|c| c["name"] == "add-search").unwrap()["archived"],
        false
    );

    let out = t.run(&["compat", "openspec", "list", "--sort", "name", "--json"]);
    assert!(out.status.success());
    let json = v(&out);
    let names: Vec<_> = json["changes"]
        .as_array()
        .unwrap()
        .iter()
        .map(|c| c["name"].as_str().unwrap())
        .collect();
    assert_eq!(names, ["add-search", "update-core"]);

    let out = t.run(&["compat", "openspec", "list", "--archived"]);
    assert!(out.status.success());
    assert!(String::from_utf8_lossy(&out.stdout).starts_with("Archived Changes:\n"));

    let out = t.run(&["compat", "openspec", "list", "--specs", "--archived"]);
    assert_eq!(out.status.code(), Some(1));
    assert!(
        String::from_utf8_lossy(&out.stderr)
            .contains("--archived and --all can only be used when listing changes.")
    );
}

#[test]
fn list_reports_empty_groups_like_the_oracle() {
    let t = Temp::new();
    fs::create_dir_all(t.project().join("openspec/changes/archive")).unwrap();
    let out = t.run(&["compat", "openspec", "list"]);
    assert!(out.status.success());
    assert_eq!(out.stdout, b"No active changes found.\n");
    let out = t.run(&["compat", "openspec", "list", "--all"]);
    assert!(out.status.success());
    assert_eq!(out.stdout, b"No changes found.\n");
    let out = t.run(&["compat", "openspec", "list", "--archived"]);
    assert!(out.status.success());
    assert_eq!(out.stdout, b"No archived changes found.\n");
}

const CHANGE_SPEC: &str = "## ADDED Requirements\n\n### Requirement: Search finds text\nThe system SHALL find matching text.\n\n#### Scenario: Basic search\n- **WHEN** the user searches for \"alpha\"\n- **THEN** matching results are shown\n";

#[test]
fn show_change_and_spec_match_the_pinned_oracle_shape() {
    let t = Temp::new();
    let dir = t.project().join("openspec/changes/add-search");
    fs::create_dir_all(dir.join("specs/search")).unwrap();
    fs::write(
        dir.join("proposal.md"),
        "# Proposal\n\n## Why\n\nUsers need search.\n",
    )
    .unwrap();
    fs::write(dir.join("tasks.md"), "# Tasks\n\n- [x] 1.1 Done\n").unwrap();
    fs::write(dir.join("specs/search/spec.md"), CHANGE_SPEC).unwrap();
    t.spec("alpha", SPEC.as_bytes());

    let out = t.run(&["compat", "openspec", "show", "add-search", "--json"]);
    assert!(out.status.success());
    let json = v(&out);
    assert_eq!(json["deltaCount"], 1);
    assert_eq!(json["deltas"][0]["spec"], "search");
    assert_eq!(json["deltas"][0]["operation"], "ADDED");
    assert_eq!(
        json["deltas"][0]["description"],
        "Add requirement: The system SHALL find matching text."
    );

    let out = t.run(&["compat", "openspec", "show", "add-search"]);
    assert_eq!(
        out.stdout,
        b"# Proposal\n\n## Why\n\nUsers need search.\n\n"
    );
}

#[test]
fn validate_change_no_delta_and_archived_tasks() {
    let t = Temp::new();
    let dir = t.project().join("openspec/changes/empty-change");
    fs::create_dir_all(&dir).unwrap();
    fs::write(dir.join("proposal.md"), "# Proposal\n").unwrap();
    fs::write(dir.join("tasks.md"), "# Tasks\n\n- [ ] 1\n").unwrap();

    let out = t.run(&["compat", "openspec", "validate", "empty-change", "--json"]);
    assert_eq!(out.status.code(), Some(1));
    let json = v(&out);
    assert_eq!(json["items"][0]["valid"], false);
    assert!(
        json["items"][0]["issues"][0]["message"]
            .as_str()
            .unwrap()
            .contains("Change must have at least one delta")
    );

    let archived = t.project().join("openspec/changes/archive/2024-01-01_old");
    fs::create_dir_all(&archived).unwrap();
    fs::write(archived.join("tasks.md"), "# Tasks\n\n- [x] 1\n- [ ] 2\n").unwrap();
    let out = t.run(&["compat", "openspec", "validate", "--archived", "--json"]);
    assert_eq!(out.status.code(), Some(1));
    let json = v(&out);
    assert_eq!(json["items"][0]["valid"], false);
    assert_eq!(
        json["items"][0]["issues"][0]["message"],
        "1 incomplete task (1/2 completed)"
    );
}

#[test]
fn legacy_change_and_spec_aliases_keep_legacy_shapes() {
    let t = Temp::new();
    make_change(&t, "add-search", "# Tasks\n\n- [x] 1.1 Done\n");
    let delta_dir = t.project().join("openspec/changes/add-search/specs/search");
    fs::create_dir_all(&delta_dir).unwrap();
    fs::write(delta_dir.join("spec.md"), CHANGE_SPEC).unwrap();
    t.spec("alpha", SPEC.as_bytes());

    let out = t.run(&["compat", "openspec", "change", "list", "--json"]);
    assert!(out.status.success());
    let json = v(&out);
    assert_eq!(json[0]["id"], "add-search");
    assert_eq!(json[0]["deltaCount"], 1);
    assert_eq!(json[0]["taskStatus"]["completed"], 1);
    assert!(String::from_utf8_lossy(&out.stderr).contains("deprecated"));

    let out = t.run(&["compat", "openspec", "spec", "list", "--json"]);
    assert!(out.status.success());
    let json = v(&out);
    assert_eq!(json[0]["id"], "alpha");
    assert_eq!(json[0]["requirementCount"], 1);

    let out = t.run(&[
        "compat",
        "openspec",
        "change",
        "show",
        "add-search",
        "--json",
    ]);
    assert!(out.status.success());
    let json = v(&out);
    assert!(json.get("root").is_none());
    assert_eq!(json["id"], "add-search");

    let out = t.run(&[
        "compat",
        "openspec",
        "change",
        "validate",
        "add-search",
        "--json",
    ]);
    assert!(out.status.success());
    let json = v(&out);
    assert_eq!(json["valid"], true);
    assert_eq!(json["summary"]["errors"], 0);
}

#[test]
fn new_change_matches_the_pinned_oracle_shape() {
    let t = Temp::new();
    fs::create_dir_all(t.project().join("openspec/changes/archive")).unwrap();

    let out = t.run(&["compat", "openspec", "new", "change", "add-feature"]);
    assert!(out.status.success());
    let text = String::from_utf8_lossy(&out.stdout);
    assert!(text.contains("Created change 'add-feature' at openspec/changes/add-feature/"));
    assert!(String::from_utf8_lossy(&out.stderr).contains("- Creating change 'add-feature'"));
    let metadata = fs::read_to_string(
        t.project()
            .join("openspec/changes/add-feature/.openspec.yaml"),
    )
    .unwrap();
    assert!(metadata.starts_with("schema: spec-driven\ncreated: "));

    let out = t.run(&[
        "compat",
        "openspec",
        "new",
        "change",
        "json-feature",
        "--description",
        "A feature",
        "--goal",
        "Ship it",
        "--json",
    ]);
    assert!(out.status.success());
    let json = v(&out);
    assert_eq!(json["change"]["id"], "json-feature");
    assert_eq!(json["change"]["schema"], "spec-driven");
    assert!(json["root"]["path"].as_str().unwrap().ends_with("/project"));
    let readme =
        fs::read_to_string(t.project().join("openspec/changes/json-feature/README.md")).unwrap();
    assert_eq!(readme, "# json-feature\n\nA feature\n");
    let metadata = fs::read_to_string(
        t.project()
            .join("openspec/changes/json-feature/.openspec.yaml"),
    )
    .unwrap();
    assert!(metadata.contains("goal: Ship it"));

    let out = t.run(&["compat", "openspec", "new", "change", "add-feature"]);
    assert_eq!(out.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&out.stderr).contains("already exists"));

    let out = t.run(&["compat", "openspec", "new", "change", "Upper"]);
    assert_eq!(out.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&out.stderr).contains("must be lowercase"));

    let out = t.run(&[
        "compat", "openspec", "new", "change", "schema-x", "--schema", "nope",
    ]);
    assert_eq!(out.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&out.stderr).contains("Schema 'nope' not found"));
}

fn archive_fixture(t: &Temp) {
    t.spec("core", SPEC.as_bytes());
    let dir = t.project().join("openspec/changes/update-core");
    fs::create_dir_all(dir.join("specs/core")).unwrap();
    fs::write(dir.join("proposal.md"), "# Proposal\n\n## Why\n\nA sufficiently long reason for this change to avoid warnings.\n\n## What Changes\n\nUpdate core.\n\n## Capabilities\n\n### New Capabilities\n\n### Modified Capabilities\n- `core`: update\n").unwrap();
    fs::write(dir.join("tasks.md"), "# Tasks\n\n- [x] 1.1 Done\n").unwrap();
    fs::write(
        dir.join("specs/core/spec.md"),
        "## MODIFIED Requirements\n\n### Requirement: Login\nThe system SHALL allow secure access.\n\n#### Scenario: Success\n- **WHEN** login\n- **THEN** yes\n",
    )
    .unwrap();
}

#[test]
fn archive_applies_deltas_and_moves_the_change() {
    let t = Temp::new();
    archive_fixture(&t);
    let out = t.run(&[
        "compat",
        "openspec",
        "archive",
        "update-core",
        "--yes",
        "--json",
    ]);
    assert!(out.status.success());
    let json = v(&out);
    assert_eq!(json["archive"]["change"], "update-core");
    assert_eq!(json["archive"]["specsUpdated"], true);
    assert_eq!(json["archive"]["totals"]["modified"], 1);
    assert!(
        json["archive"]["path"]
            .as_str()
            .unwrap()
            .contains("openspec/changes/archive/")
    );
    let spec = fs::read_to_string(t.project().join("openspec/specs/core/spec.md")).unwrap();
    assert!(spec.contains("The system SHALL allow secure access."));
    assert!(!t.project().join("openspec/changes/update-core").exists());
    assert!(
        js_archive_dir(&t).join("update-core").is_dir()
            || js_archive_dir(&t)
                .read_dir()
                .unwrap()
                .flatten()
                .any(|entry| entry
                    .file_name()
                    .to_string_lossy()
                    .ends_with("-update-core"))
    );
}

fn js_archive_dir(t: &Temp) -> PathBuf {
    t.project().join("openspec/changes/archive")
}

#[test]
fn archive_aborts_without_writing_on_bad_delta() {
    let t = Temp::new();
    archive_fixture(&t);
    fs::write(
        t.project().join("openspec/changes/update-core/specs/core/spec.md"),
        "## MODIFIED Requirements\n\n### Requirement: Missing thing\nX.\n\n#### Scenario: S\n- **WHEN** x\n- **THEN** y\n",
    )
    .unwrap();
    let before = fs::read(t.project().join("openspec/specs/core/spec.md")).unwrap();
    let out = t.run(&["compat", "openspec", "archive", "update-core", "--yes"]);
    assert_eq!(out.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&out.stdout).contains("Aborted. No files were changed."));
    assert_eq!(
        before,
        fs::read(t.project().join("openspec/specs/core/spec.md")).unwrap()
    );
    assert!(t.project().join("openspec/changes/update-core").is_dir());
}

#[test]
fn archive_skip_specs_and_confirmation_error() {
    let t = Temp::new();
    archive_fixture(&t);
    let before = fs::read(t.project().join("openspec/specs/core/spec.md")).unwrap();
    let out = t.run(&[
        "compat",
        "openspec",
        "archive",
        "update-core",
        "--skip-specs",
        "--yes",
        "--json",
    ]);
    assert!(out.status.success());
    assert_eq!(v(&out)["archive"]["specsUpdated"], false);
    assert_eq!(
        before,
        fs::read(t.project().join("openspec/specs/core/spec.md")).unwrap()
    );

    let t = Temp::new();
    archive_fixture(&t);
    let out = t.run(&["compat", "openspec", "archive", "update-core", "--json"]);
    assert_eq!(out.status.code(), Some(1));
    assert_eq!(
        v(&out)["status"][0]["code"],
        "archive_confirmation_required"
    );
    assert!(t.project().join("openspec/changes/update-core").is_dir());
}

#[test]
fn archive_crash_after_specs_recover_rollback_and_complete() {
    let t = Temp::new();
    archive_fixture(&t);
    let out = t.run_env(
        &["compat", "openspec", "archive", "update-core", "--yes"],
        &[("PENTAPRO_ARCHIVE_TEST_CRASH", "after-specs")],
    );
    assert_eq!(out.status.code(), Some(70));
    let archive_root = t.project().join(".pentapro/archive");
    let transaction = fs::read_dir(&archive_root)
        .unwrap()
        .flatten()
        .next()
        .unwrap()
        .file_name()
        .to_string_lossy()
        .into_owned();
    let spec = fs::read_to_string(t.project().join("openspec/specs/core/spec.md")).unwrap();
    assert!(spec.contains("secure access"));
    assert!(t.project().join("openspec/changes/update-core").is_dir());
    assert!(t.project().join(".pentapro-engine.lock").is_file());

    fs::remove_file(t.project().join(".pentapro-engine.lock")).unwrap();
    let out = t.run(&[
        "archive",
        "recover",
        "--transaction",
        &transaction,
        "--action",
        "rollback",
        "--json",
    ]);
    assert!(out.status.success());
    assert_eq!(v(&out)["state"], "rolled-back");
    let spec = fs::read_to_string(t.project().join("openspec/specs/core/spec.md")).unwrap();
    assert!(!spec.contains("secure access"));
    assert!(t.project().join("openspec/changes/update-core").is_dir());

    let t = Temp::new();
    archive_fixture(&t);
    let out = t.run_env(
        &["compat", "openspec", "archive", "update-core", "--yes"],
        &[("PENTAPRO_ARCHIVE_TEST_CRASH", "after-specs")],
    );
    assert_eq!(out.status.code(), Some(70));
    let transaction = fs::read_dir(t.project().join(".pentapro/archive"))
        .unwrap()
        .flatten()
        .next()
        .unwrap()
        .file_name()
        .to_string_lossy()
        .into_owned();
    fs::remove_file(t.project().join(".pentapro-engine.lock")).unwrap();
    let out = t.run(&[
        "archive",
        "recover",
        "--transaction",
        &transaction,
        "--action",
        "complete",
        "--json",
    ]);
    assert!(out.status.success());
    assert_eq!(v(&out)["state"], "completed");
    assert!(!t.project().join("openspec/changes/update-core").exists());
    assert!(
        t.project()
            .join("openspec/changes/archive")
            .read_dir()
            .unwrap()
            .flatten()
            .any(|entry| entry
                .file_name()
                .to_string_lossy()
                .ends_with("-update-core"))
    );
}

#[test]
fn archive_refuses_a_concurrent_lock() {
    let t = Temp::new();
    archive_fixture(&t);
    fs::write(t.project().join(".pentapro-engine.lock"), "pid=1\n").unwrap();
    let out = t.run(&["compat", "openspec", "archive", "update-core", "--yes"]);
    assert_eq!(out.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&out.stderr).contains("Operation lock exists"));
    assert!(!t.project().join(".pentapro/archive").exists());
    assert!(t.project().join("openspec/changes/update-core").is_dir());
}

#[test]
fn spec_show_projections_auto_detection_and_suggestions() {
    let t = Temp::new();
    t.spec("alpha", SPEC.as_bytes());
    t.spec("beta", SPEC.as_bytes());

    let out = t.run(&["compat", "openspec", "show", "alpha"]);
    assert!(out.status.success());
    assert_eq!(out.stdout, [SPEC.as_bytes(), b"\n"].concat());

    let out = t.run(&[
        "compat",
        "openspec",
        "show",
        "alpha",
        "--requirements",
        "--json",
    ]);
    assert!(out.status.success());
    let json = v(&out);
    assert_eq!(
        json["requirements"][0]["scenarios"]
            .as_array()
            .unwrap()
            .len(),
        0
    );

    let out = t.run(&["compat", "openspec", "show", "alpha", "-r", "1", "--json"]);
    assert!(out.status.success());
    assert_eq!(v(&out)["requirements"][0]["name"], "Login");

    let out = t.run(&["compat", "openspec", "show", "alpha", "-r", "9", "--json"]);
    assert_eq!(out.status.code(), Some(1));
    assert_eq!(v(&out)["status"][0]["message"], "Requirement 9 not found");

    let out = t.run(&["compat", "openspec", "validate", "alpha"]);
    assert!(out.status.success());

    let out = t.run(&["compat", "openspec", "show", "alpa"]);
    assert_eq!(out.status.code(), Some(1));
    let message = String::from_utf8_lossy(&out.stderr);
    assert!(message.contains("Did you mean:"));
    assert!(message.contains("alpha"));
}

#[test]
fn status_reports_artifacts_like_the_pinned_oracle() {
    let t = Temp::new();
    archive_fixture(&t);
    let out = t.run(&[
        "compat",
        "openspec",
        "status",
        "--change",
        "update-core",
        "--json",
    ]);
    assert!(out.status.success());
    let json = v(&out);
    assert_eq!(json["changeName"], "update-core");
    assert_eq!(json["schemaName"], "spec-driven");
    assert_eq!(json["isComplete"], false);
    assert_eq!(json["applyRequires"][0], "tasks");
    assert_eq!(
        json["artifactPaths"]["proposal"]["outputPath"],
        "proposal.md"
    );
    let statuses: Vec<_> = json["artifacts"]
        .as_array()
        .unwrap()
        .iter()
        .map(|artifact| {
            (
                artifact["id"].as_str().unwrap(),
                artifact["status"].as_str().unwrap(),
            )
        })
        .collect();
    assert_eq!(
        statuses,
        [
            ("proposal", "done"),
            ("specs", "done"),
            ("design", "ready"),
            ("tasks", "done")
        ]
    );
    assert!(
        json["nextSteps"][0]
            .as_str()
            .unwrap()
            .contains("instructions design")
    );

    let out = t.run(&["compat", "openspec", "status", "--change", "update-core"]);
    assert!(out.status.success());
    let text = String::from_utf8_lossy(&out.stdout);
    assert!(text.starts_with("Change: update-core\n"));
    assert!(text.contains("Progress: 3/4 artifacts complete"));
    assert!(text.contains("Next: openspec instructions design --change \"update-core\" --json"));

    let out = t.run(&["compat", "openspec", "status"]);
    assert_eq!(out.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&out.stderr).contains("Missing required option --change"));
}

#[test]
fn schema_listing_resolution_validation_and_templates() {
    let t = Temp::new();
    fs::create_dir_all(t.project().join("openspec/changes/archive")).unwrap();

    let out = t.run(&["compat", "openspec", "schemas", "--json"]);
    assert!(out.status.success());
    let json = v(&out);
    assert_eq!(json[0]["name"], "spec-driven");
    assert_eq!(json[0]["source"], "package");
    assert!(
        json[0]["artifacts"]
            .as_array()
            .unwrap()
            .iter()
            .any(|id| id == "tasks")
    );

    let out = t.run(&[
        "compat",
        "openspec",
        "schema",
        "which",
        "spec-driven",
        "--json",
    ]);
    assert!(out.status.success());
    let json = v(&out);
    assert_eq!(json["source"], "package");
    assert!(json["path"].as_str().unwrap().ends_with("spec-driven"));
    assert_eq!(json["shadows"].as_array().unwrap().len(), 0);

    let out = t.run(&[
        "compat",
        "openspec",
        "schema",
        "validate",
        "spec-driven",
        "--json",
    ]);
    assert!(out.status.success());
    let json = v(&out);
    assert_eq!(json["valid"], true);
    assert_eq!(json["issues"].as_array().unwrap().len(), 0);

    let out = t.run(&["compat", "openspec", "templates", "--json"]);
    assert!(out.status.success());
    let json = v(&out);
    assert!(
        json["proposal"]["path"]
            .as_str()
            .unwrap()
            .ends_with("proposal.md")
    );
    assert_eq!(json["tasks"]["source"], "package");

    let out = t.run(&["compat", "openspec", "schema", "validate", "nope"]);
    assert_eq!(out.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&out.stderr).contains("Schema 'nope' not found"));
}

#[test]
fn instructions_artifacts_apply_and_archive_match_the_oracle() {
    let t = Temp::new();
    archive_fixture(&t);

    let out = t.run(&[
        "compat",
        "openspec",
        "instructions",
        "proposal",
        "--change",
        "update-core",
        "--json",
    ]);
    assert!(out.status.success());
    let json = v(&out);
    assert_eq!(json["artifactId"], "proposal");
    assert_eq!(json["schemaName"], "spec-driven");
    assert!(
        json["instruction"]
            .as_str()
            .unwrap()
            .contains("Create the proposal")
    );
    assert!(json["template"].as_str().unwrap().starts_with("# Proposal"));
    assert_eq!(json["unlocks"][0], "specs");

    let out = t.run(&[
        "compat",
        "openspec",
        "instructions",
        "specs",
        "--change",
        "update-core",
        "--json",
    ]);
    assert!(out.status.success());
    let json = v(&out);
    assert_eq!(json["dependencies"][0]["id"], "proposal");
    assert_eq!(json["dependencies"][0]["done"], true);

    let out = t.run(&[
        "compat",
        "openspec",
        "instructions",
        "apply",
        "--change",
        "update-core",
        "--json",
    ]);
    assert!(out.status.success());
    let json = v(&out);
    assert_eq!(json["state"], "all_done");
    assert_eq!(json["progress"]["total"], 1);
    assert_eq!(json["tasks"][0]["done"], true);
    assert!(json.get("specs").is_none());

    let out = t.run(&[
        "compat",
        "openspec",
        "instructions",
        "archive",
        "--change",
        "update-core",
        "--json",
    ]);
    assert!(out.status.success());
    let json = v(&out);
    assert_eq!(json["changeName"], "update-core");

    let out = t.run(&[
        "compat",
        "openspec",
        "instructions",
        "--change",
        "update-core",
    ]);
    assert_eq!(out.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&out.stderr).contains("Missing required argument <artifact>"));
}

#[test]
fn context_and_doctor_match_the_oracle_and_contain_workspace_writes() {
    let t = Temp::new();
    fs::create_dir_all(t.project().join("openspec/changes/archive")).unwrap();
    let out = t.run(&["compat", "openspec", "context", "--json"]);
    assert!(out.status.success());
    let json = v(&out);
    assert_eq!(json["root"]["role"], "openspec_root");
    assert_eq!(json["members"].as_array().unwrap().len(), 0);

    fs::write(
        t.project().join("openspec/config.yaml"),
        "schema: spec-driven\n",
    )
    .unwrap();
    let out = t.run(&["compat", "openspec", "doctor", "--json"]);
    assert!(out.status.success());
    let json = v(&out);
    assert_eq!(json["root"]["healthy"], true);
    assert!(json["store"].is_null());

    let workspace = t.project().join("demo.code-workspace");
    let out = t.run(&[
        "compat",
        "openspec",
        "context",
        "--code-workspace",
        "demo.code-workspace",
    ]);
    assert!(out.status.success());
    assert!(String::from_utf8_lossy(&out.stderr).contains("Wrote"));
    let body = fs::read_to_string(&workspace).unwrap();
    assert!(body.contains("\"folders\""));
    assert!(body.contains(&t.project().display().to_string()));

    let out = t.run(&[
        "compat",
        "openspec",
        "context",
        "--code-workspace",
        "demo.code-workspace",
    ]);
    assert_eq!(out.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&out.stderr).contains("Refusing to overwrite"));

    let out = t.run(&[
        "compat",
        "openspec",
        "context",
        "--code-workspace",
        "demo.code-workspace",
        "--force",
    ]);
    assert!(out.status.success());

    let external = t.0.join("outside.code-workspace");
    let out = t.run(&[
        "compat",
        "openspec",
        "context",
        "--code-workspace",
        external.to_str().unwrap(),
    ]);
    assert_eq!(out.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&out.stderr).contains("must be inside the OpenSpec root"));
    assert!(!external.exists());
}

#[test]
fn feedback_extracts_message_and_falls_back_without_side_effects() {
    let t = Temp::new();
    fs::create_dir_all(t.project().join("openspec/changes/archive")).unwrap();
    let before: Vec<_> = walk_files(&t.project());
    let out = t.run(&["compat", "openspec", "feedback"]);
    assert_eq!(out.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&out.stderr).contains("missing required argument 'message'"));
    // An empty PATH makes the `which gh` probe fail deterministically without
    // invoking a host-installed gh; feedback must fall back with exit 0.
    let empty = t.0.join("empty-bin");
    fs::create_dir_all(&empty).unwrap();
    let out = t.run_env(
        &[
            "compat",
            "openspec",
            "feedback",
            "Great tool",
            "--body",
            "details",
        ],
        &[("PATH", empty.to_str().unwrap())],
    );
    assert_eq!(out.status.code(), Some(0));
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(stdout.contains("⚠️  GitHub CLI not found. Manual submission required."));
    assert!(stdout.contains("--- FORMATTED FEEDBACK ---"));
    assert!(stdout.contains("Title: Feedback: Great tool\n"));
    assert!(stdout.contains("### Details\n\ndetails\n"));
    assert!(stdout.contains(
        "Please submit your feedback manually:\nhttps://github.com/Fission-AI/OpenSpec/issues/new?"
    ));
    assert!(out.stderr.is_empty());
    assert_eq!(before, walk_files(&t.project()));

    let out = t.run(&["compat", "openspec", "config", "--scope", "global", "list"]);
    assert!(out.status.success());
    let out = t.run(&["compat", "openspec", "config", "--scope", "project", "list"]);
    assert_eq!(out.status.code(), Some(1));
    assert!(
        String::from_utf8_lossy(&out.stderr)
            .contains("Project-local config is not yet implemented")
    );
}

fn walk_files(root: &Path) -> Vec<PathBuf> {
    let mut files = Vec::new();
    let mut stack = vec![root.to_path_buf()];
    while let Some(directory) = stack.pop() {
        let Ok(reader) = fs::read_dir(&directory) else {
            continue;
        };
        for entry in reader.flatten() {
            let path = entry.path();
            if path.is_dir() {
                stack.push(path);
            } else if path.is_file() {
                files.push(path);
            }
        }
    }
    files.sort();
    files
}

#[test]
fn schema_fork_and_init_write_project_local_copies() {
    let t = Temp::new();
    fs::create_dir_all(t.project().join("openspec/changes/archive")).unwrap();
    fs::write(
        t.project().join("openspec/config.yaml"),
        "schema: spec-driven\n",
    )
    .unwrap();

    let out = t.run(&["compat", "openspec", "schema", "fork", "spec-driven"]);
    assert!(out.status.success());
    let forked = t.project().join("openspec/schemas/spec-driven-custom");
    let yaml = fs::read_to_string(forked.join("schema.yaml")).unwrap();
    assert!(yaml.starts_with("name: spec-driven-custom\n"));
    assert!(forked.join("templates/proposal.md").is_file());

    let out = t.run(&["compat", "openspec", "schema", "fork", "spec-driven"]);
    assert_eq!(out.status.code(), Some(1));
    let out = t.run(&[
        "compat",
        "openspec",
        "schema",
        "fork",
        "spec-driven",
        "custom-one",
        "--force",
    ]);
    assert!(out.status.success());

    let out = t.run(&[
        "compat",
        "openspec",
        "schema",
        "init",
        "workflow",
        "--description",
        "My schema",
        "--artifacts",
        "proposal,tasks",
        "--default",
        "--json",
    ]);
    assert!(out.status.success());
    let json = v(&out);
    assert_eq!(json["schema"], "workflow");
    assert_eq!(json["setAsDefault"], true);
    let yaml =
        fs::read_to_string(t.project().join("openspec/schemas/workflow/schema.yaml")).unwrap();
    assert!(yaml.contains("name: workflow"));
    assert!(yaml.contains("description: My schema"));
    assert!(yaml.contains("  - id: proposal"));
    assert!(!yaml.contains("  - id: specs"));
    assert!(yaml.contains("apply:"));
    assert!(
        t.project()
            .join("openspec/schemas/workflow/templates/proposal.md")
            .is_file()
    );
    assert!(
        t.project()
            .join("openspec/schemas/workflow/templates/tasks.md")
            .is_file()
    );
    let config = fs::read_to_string(t.project().join("openspec/config.yaml")).unwrap();
    assert!(config.starts_with("schema: workflow\n"));

    let out = t.run(&["compat", "openspec", "schema", "init", "Bad_Name"]);
    assert_eq!(out.status.code(), Some(1));
}

#[test]
fn audit_report_composes_one_run_read_only() {
    let t = Temp::new();
    let run_dir = t.project().join("docs/agents/runs/r1");
    fs::create_dir_all(&run_dir).unwrap();
    fs::write(
        run_dir.join("run.json"),
        r#"{"schema_version":1,"run_id":"r1","record_version":2,"objective":"Test run","repository":{"root":"/x","branch":"main","base_commit":"abc"},"orchestrator":"main-session","state":"VERIFY","snapshot":{"fingerprint":"f","head":"abc"},"gates":[{"id":"g1","kind":"check","required":true,"status":"passed","basis":"source","snapshot":"f","evidence":"e.md","reason":null},{"id":"g2","kind":"review","required":true,"status":"pending","basis":"source","snapshot":null,"evidence":null,"reason":null}],"tasks":[{"id":"t1","owner":"o","status":"done","evidence":"docs/e.md"}],"operations":[],"blockers":[],"next_action":"Continue","history":[]}"#,
    )
    .unwrap();
    fs::write(
        run_dir.join("events.jsonl"),
        "{\"event_id\":\"e1\",\"invocation_id\":\"i1\",\"event_type\":\"dispatch_requested\",\"role\":\"factory-verifier\",\"task_id\":\"t1\",\"attempt\":1,\"occurred_at\":\"2026-01-01T00:00:00+00:00\"}\n{\"event_id\":\"e1d\",\"invocation_id\":\"i1\",\"event_type\":\"dispatched\",\"agent_id\":\"agent-1\",\"occurred_at\":\"2026-01-01T00:00:10+00:00\"}\n{\"event_id\":\"e2\",\"invocation_id\":\"i1\",\"event_type\":\"completed\",\"outcome\":\"PASS; lesson LL-019\",\"occurred_at\":\"2026-01-01T00:01:10+00:00\"}\n",
    )
    .unwrap();
    fs::write(
        run_dir.join("metrics.jsonl"),
        "{\"name\":\"duration\",\"value\":1}\nnot-json\n",
    )
    .unwrap();
    let before: Vec<_> = walk_files(&t.project());
    let out = t.run(&["audit", "report", "--run", "r1", "--json"]);
    assert!(out.status.success());
    let json = v(&out);
    assert_eq!(json["runId"], "r1");
    assert_eq!(json["state"], "VERIFY");
    assert_eq!(json["invocations"][0]["invocationId"], "i1");
    assert_eq!(json["invocations"][0]["open"], false);
    assert_eq!(json["invocations"][0]["modelRequested"], "unknown");
    assert_eq!(json["invocations"][0]["durationSeconds"], 60.0);
    assert_eq!(json["invocations"][0]["agentId"], "agent-1");
    assert_eq!(json["lessonReferences"][0], "LL-019");
    assert_eq!(json["skillUsage"], "unknown");
    assert_eq!(json["metrics"]["malformedLines"], 1);
    assert!(
        json["coverageGaps"]
            .as_array()
            .unwrap()
            .iter()
            .any(|gap| gap.as_str().unwrap().contains("g2"))
    );
    assert_eq!(before, walk_files(&t.project()));

    let out = t.run(&["audit", "report", "--run", "nope"]);
    assert_eq!(out.status.code(), Some(1));

    // Human output and lookup from a project subdirectory still work.
    let nested = t.project().join("nested/deeper");
    fs::create_dir_all(&nested).unwrap();
    let out = t.run_in(&nested, &["audit", "report", "--run", "r1"]);
    assert!(out.status.success());
    let human = String::from_utf8_lossy(&out.stdout);
    assert!(human.contains("Audit report: r1"), "{human}");
    assert!(human.contains("State: VERIFY"), "{human}");
}

#[test]
fn audit_report_classifies_only_pending_dispatch_states_as_open() {
    let t = Temp::new();
    let run_dir = t.project().join("docs/agents/runs/r1");
    fs::create_dir_all(&run_dir).unwrap();
    fs::write(
        run_dir.join("run.json"),
        r#"{"schema_version":1,"run_id":"r1","record_version":2,"objective":"Test run","repository":{"root":"/x","branch":"main","base_commit":"abc"},"orchestrator":"main-session","state":"VERIFY","snapshot":{"fingerprint":"f","head":"abc"},"gates":[],"tasks":[],"operations":[],"blockers":[],"next_action":"Continue","history":[]}"#,
    )
    .unwrap();
    let events = [
        ("i-open-request", "dispatch_requested"),
        ("i-open-dispatched", "dispatch_requested"),
        ("i-open-dispatched", "dispatched"),
        ("i-interrupted", "dispatch_requested"),
        ("i-interrupted", "dispatched"),
        ("i-interrupted", "interrupted"),
        ("i-dispatch-failed", "dispatch_requested"),
        ("i-dispatch-failed", "dispatch_failed"),
        ("i-failed", "dispatch_requested"),
        ("i-failed", "dispatched"),
        ("i-failed", "failed"),
        ("i-cancelled", "dispatch_requested"),
        ("i-cancelled", "dispatched"),
        ("i-cancelled", "cancelled"),
        ("i-accepted", "dispatch_requested"),
        ("i-accepted", "dispatched"),
        ("i-accepted", "completed"),
        ("i-accepted", "result_accepted"),
        ("i-rejected", "dispatch_requested"),
        ("i-rejected", "dispatched"),
        ("i-rejected", "completed"),
        ("i-rejected", "result_rejected"),
    ];
    let mut lines = String::new();
    for (index, (invocation, event_type)) in events.iter().enumerate() {
        lines.push_str(
            &serde_json::json!({
                "event_id": format!("e{index}"),
                "invocation_id": invocation,
                "event_type": event_type,
            })
            .to_string(),
        );
        lines.push('\n');
    }
    fs::write(run_dir.join("events.jsonl"), lines).unwrap();

    let out = t.run(&["audit", "report", "--run", "r1", "--json"]);
    assert!(out.status.success());
    let report = v(&out);
    let invocations = report["invocations"].as_array().unwrap();
    assert_eq!(invocations.len(), 8);
    for (invocation, open) in [
        ("i-open-request", true),
        ("i-open-dispatched", true),
        ("i-interrupted", false),
        ("i-dispatch-failed", false),
        ("i-failed", false),
        ("i-cancelled", false),
        ("i-accepted", false),
        ("i-rejected", false),
    ] {
        let entry = invocations
            .iter()
            .find(|entry| entry["invocationId"] == invocation)
            .unwrap_or_else(|| panic!("missing invocation {invocation}"));
        assert_eq!(entry["open"], open, "{invocation}");
    }
    let gaps: Vec<_> = report["coverageGaps"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|gap| gap.as_str())
        .collect();
    assert_eq!(
        gaps,
        vec![
            "invocation 'i-open-request' is open",
            "invocation 'i-open-dispatched' is open"
        ]
    );

    let out = t.run(&["audit", "report", "--run", "r1"]);
    assert!(out.status.success());
    let human = String::from_utf8_lossy(&out.stdout);
    assert!(human.contains("Invocations: 8 (2 open)"), "{human}");
}

#[test]
fn audit_report_duration_uses_first_terminal_and_unknown_fallbacks() {
    let t = Temp::new();
    let run_dir = t.project().join("docs/agents/runs/r1");
    fs::create_dir_all(&run_dir).unwrap();
    fs::write(
        run_dir.join("run.json"),
        r#"{"schema_version":1,"run_id":"r1","record_version":2,"objective":"Test run","repository":{"root":"/x","branch":"main","base_commit":"abc"},"orchestrator":"main-session","state":"VERIFY","snapshot":{"fingerprint":"f","head":"abc"},"gates":[],"tasks":[],"operations":[],"blockers":[],"next_action":"Continue","history":[]}"#,
    )
    .unwrap();
    let events = [
        ("i-failed", "dispatched", "2026-01-01T00:00:00+00:00"),
        ("i-failed", "failed", "2026-01-01T00:00:05+00:00"),
        ("i-cancelled", "dispatched", "2026-01-01T00:00:00+00:00"),
        ("i-cancelled", "cancelled", "2026-01-01T00:00:01.5+00:00"),
        ("i-interrupted", "dispatched", "2026-01-01T00:00:00+00:00"),
        ("i-interrupted", "interrupted", "2026-01-01T00:00:02+00:00"),
        ("i-open", "dispatch_requested", "2026-01-01T00:00:00+00:00"),
        (
            "i-missing",
            "dispatch_requested",
            "2026-01-01T00:00:00+00:00",
        ),
        ("i-unparseable", "dispatched", "not-a-time"),
        ("i-unparseable", "completed", "also-not-a-time"),
        ("i-order", "dispatched", "2026-01-01T00:00:10+00:00"),
        ("i-order", "failed", "2026-01-01T00:00:12+00:00"),
        ("i-order", "completed", "2026-01-01T00:00:20+00:00"),
        ("i-negative", "dispatched", "2026-01-01T00:00:10+00:00"),
        ("i-negative", "completed", "2026-01-01T00:00:05+00:00"),
    ];
    let mut lines = String::new();
    for (index, (invocation, event_type, occurred_at)) in events.iter().enumerate() {
        lines.push_str(
            &serde_json::json!({
                "event_id": format!("e{index}"),
                "invocation_id": invocation,
                "event_type": event_type,
                "occurred_at": occurred_at,
            })
            .to_string(),
        );
        lines.push('\n');
    }
    fs::write(run_dir.join("events.jsonl"), lines).unwrap();
    let out = t.run(&["audit", "report", "--run", "r1", "--json"]);
    assert!(out.status.success());
    let report = v(&out);
    let invocations = report["invocations"].as_array().unwrap();
    for (id, expected) in [
        ("i-failed", serde_json::json!(5.0)),
        ("i-cancelled", serde_json::json!(1.5)),
        ("i-interrupted", serde_json::json!(2.0)),
        ("i-open", serde_json::json!("unknown")),
        ("i-missing", serde_json::json!("unknown")),
        ("i-unparseable", serde_json::json!("unknown")),
        ("i-order", serde_json::json!(2.0)),
        ("i-negative", serde_json::json!("unknown")),
    ] {
        let entry = invocations
            .iter()
            .find(|entry| entry["invocationId"] == id)
            .unwrap_or_else(|| panic!("missing invocation {id}"));
        assert_eq!(entry["durationSeconds"], expected, "{id}");
    }
    assert_eq!(report["skillUsage"], "unknown");
}

#[test]
fn audit_report_rejects_unsafe_paths_and_identity_mismatch() {
    fn write_run(dir: &Path, id: &str, objective: &str) {
        fs::create_dir_all(dir).unwrap();
        fs::write(
            dir.join("run.json"),
            format!(
                r#"{{"schema_version":1,"run_id":"{id}","record_version":1,"objective":"{objective}","repository":{{"root":"/x","branch":"main","base_commit":"abc"}},"orchestrator":"main-session","state":"VERIFY","snapshot":{{"fingerprint":"f","head":"abc"}},"gates":[],"tasks":[],"operations":[],"blockers":[],"next_action":"Continue","history":[]}}"#
            ),
        )
        .unwrap();
    }
    fn assert_rejected(t: &Temp, run: &str, expected: &str, forbidden: &str) {
        let out = t.run(&["audit", "report", "--run", run, "--json"]);
        assert_eq!(
            out.status.code(),
            Some(1),
            "run={run}: {}",
            String::from_utf8_lossy(&out.stderr)
        );
        assert!(out.stdout.is_empty(), "leaked stdout for run={run}");
        let stderr = String::from_utf8_lossy(&out.stderr);
        assert!(
            stderr.contains(expected),
            "run={run}: expected {expected:?}, got {stderr}"
        );
        assert!(
            !stderr.contains(forbidden),
            "leaked external content for run={run}: {stderr}"
        );
        assert!(stderr.contains("audit_error"), "{stderr}");
    }

    let t = Temp::new();
    let runs = t.project().join("docs").join("agents").join("runs");
    fs::create_dir_all(&runs).unwrap();
    let secret = "OUTSIDE-SECRET-CONTENT";
    // Seed the real joined target so traversal would succeed if ID validation regressed.
    write_run(
        &t.project().join("docs").join("agents").join("outside-run"),
        "outside-run",
        secret,
    );
    for value in ["../outside-run", "a/b", "Bad_ID", "..", "."] {
        assert_rejected(&t, value, "invalid run ID", secret);
    }

    // Symlinked run directory whose stored id matches the request.
    let linked_source = t.0.join("linked-source");
    write_run(&linked_source, "linked", secret);
    std::os::unix::fs::symlink(&linked_source, runs.join("linked")).unwrap();
    assert_rejected(&t, "linked", "symlinked or non-directory run", secret);

    // Symlinked run.json leaf whose stored id matches the request.
    let linked_record = runs.join("linked-record");
    fs::create_dir_all(&linked_record).unwrap();
    let linked_record_source = t.0.join("linked-record-source");
    write_run(&linked_record_source, "linked-record", secret);
    std::os::unix::fs::symlink(
        linked_record_source.join("run.json"),
        linked_record.join("run.json"),
    )
    .unwrap();
    assert_rejected(
        &t,
        "linked-record",
        "symlinked or non-regular run.json",
        secret,
    );

    // Requested ID differs from the stored record identity.
    write_run(&runs.join("requested"), "other", "safe");
    let out = t.run(&["audit", "report", "--run", "requested", "--json"]);
    assert_eq!(out.status.code(), Some(1));
    assert!(out.stdout.is_empty());
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(stderr.contains("does not match requested run"), "{stderr}");

    // Symlinked events and metrics files must not be read.
    let events_run = runs.join("event-link");
    write_run(&events_run, "event-link", "safe");
    let external_events = t.0.join("outside-events.jsonl");
    fs::write(
        &external_events,
        "{\"event_id\":\"e1\",\"invocation_id\":\"i1\",\"event_type\":\"completed\",\"outcome\":\"SECRET-EVENT\"}\n",
    )
    .unwrap();
    std::os::unix::fs::symlink(&external_events, events_run.join("events.jsonl")).unwrap();
    assert_rejected(
        &t,
        "event-link",
        "symlinked or non-regular events.jsonl",
        "SECRET-EVENT",
    );

    let metrics_run = runs.join("metric-link");
    write_run(&metrics_run, "metric-link", "safe");
    let external_metrics = t.0.join("outside-metrics.jsonl");
    fs::write(&external_metrics, "{\"name\":\"SECRET-METRIC\"}\n").unwrap();
    std::os::unix::fs::symlink(&external_metrics, metrics_run.join("metrics.jsonl")).unwrap();
    assert_rejected(
        &t,
        "metric-link",
        "symlinked or non-regular metrics.jsonl",
        "SECRET-METRIC",
    );

    // Non-regular record/events/metrics entries fail with the specific refusal.
    let dir_record = runs.join("dir-record");
    fs::create_dir_all(dir_record.join("run.json")).unwrap();
    assert_rejected(&t, "dir-record", "non-regular run.json", secret);
    let dir_events = runs.join("dir-events");
    write_run(&dir_events, "dir-events", "safe");
    fs::create_dir_all(dir_events.join("events.jsonl")).unwrap();
    assert_rejected(&t, "dir-events", "non-regular events.jsonl", secret);
    let dir_metrics = runs.join("dir-metrics");
    write_run(&dir_metrics, "dir-metrics", "safe");
    fs::create_dir_all(dir_metrics.join("metrics.jsonl")).unwrap();
    assert_rejected(&t, "dir-metrics", "non-regular metrics.jsonl", secret);

    // Non-directory docs/agents/runs root is refused.
    let file_root = Temp::new();
    fs::create_dir_all(file_root.project().join("docs/agents")).unwrap();
    fs::write(
        file_root.project().join("docs/agents/runs"),
        "not a directory",
    )
    .unwrap();
    assert_rejected(&file_root, "r1", "non-directory docs/agents/runs", secret);

    // Symlinked docs/agents/runs root is refused before discovery.
    let root_link = Temp::new();
    fs::create_dir_all(root_link.project().join("docs/agents")).unwrap();
    let external_runs = root_link.0.join("external-runs");
    write_run(&external_runs.join("leaked"), "leaked", secret);
    std::os::unix::fs::symlink(&external_runs, root_link.project().join("docs/agents/runs"))
        .unwrap();
    assert_rejected(
        &root_link,
        "leaked",
        "symlinked or non-directory docs/agents/runs",
        secret,
    );

    // Symlinked intermediate docs or agents component is refused.
    let docs_link = Temp::new();
    let external_docs = docs_link.0.join("external-docs");
    write_run(&external_docs.join("agents/runs/leaked"), "leaked", secret);
    std::os::unix::fs::symlink(&external_docs, docs_link.project().join("docs")).unwrap();
    assert_rejected(
        &docs_link,
        "leaked",
        "refusing symlinked docs/agents/runs path",
        secret,
    );
    let agents_link = Temp::new();
    fs::create_dir_all(agents_link.project().join("docs")).unwrap();
    let external_agents = agents_link.0.join("external-agents");
    write_run(&external_agents.join("runs/leaked"), "leaked", secret);
    std::os::unix::fs::symlink(&external_agents, agents_link.project().join("docs/agents"))
        .unwrap();
    assert_rejected(
        &agents_link,
        "leaked",
        "refusing symlinked docs/agents/runs path",
        secret,
    );

    // A regular file named docs or agents in a nested directory does not stop root walk-up.
    let nested = Temp::new();
    write_run(&nested.project().join("docs/agents/runs/r1"), "r1", "ok");
    let blocked = nested.project().join("blocked");
    fs::create_dir_all(&blocked).unwrap();
    fs::write(blocked.join("docs"), "not a directory").unwrap();
    let out = nested.run_in(&blocked, &["audit", "report", "--run", "r1", "--json"]);
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert_eq!(v(&out)["runId"], "r1");
}

#[test]
fn archive_edge_cases_match_the_oracle() {
    // Destination collision is refused before the spec plan.
    let t = Temp::new();
    archive_fixture(&t);
    let t = Temp::new();
    archive_fixture(&t);
    let archive_dir = t.project().join("openspec/changes/archive");
    let date = utc_date();
    fs::create_dir_all(archive_dir.join(format!("{date}-update-core"))).unwrap();
    let out = t.run(&["compat", "openspec", "archive", "update-core", "--yes"]);
    assert_eq!(out.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&out.stderr).contains("already exists"));
    assert!(t.project().join("openspec/changes/update-core").is_dir());

    // Duplicate ADDED aborts without writing.
    let t = Temp::new();
    archive_fixture(&t);
    fs::write(
        t.project().join("openspec/changes/update-core/specs/core/spec.md"),
        "## ADDED Requirements\n\n### Requirement: Login\nDuplicate.\n\n#### Scenario: S\n- **WHEN** x\n- **THEN** y\n",
    )
    .unwrap();
    let out = t.run(&["compat", "openspec", "archive", "update-core", "--yes"]);
    assert_eq!(out.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&out.stdout).contains("already exists"));

    // Missing REMOVED warns and archives without rewriting the spec.
    let t = Temp::new();
    archive_fixture(&t);
    fs::write(
        t.project()
            .join("openspec/changes/update-core/specs/core/spec.md"),
        "## REMOVED Requirements\n\n### Requirement: Missing\n**Reason**: x\n",
    )
    .unwrap();
    let before = fs::read(t.project().join("openspec/specs/core/spec.md")).unwrap();
    let out = t.run(&["compat", "openspec", "archive", "update-core", "--yes"]);
    assert!(out.status.success());
    assert!(String::from_utf8_lossy(&out.stdout).contains("treating it as already removed"));
    assert_eq!(
        before,
        fs::read(t.project().join("openspec/specs/core/spec.md")).unwrap()
    );

    // Retiring the last requirement requires retire_capabilities.
    let t = Temp::new();
    archive_fixture(&t);
    fs::write(
        t.project()
            .join("openspec/changes/update-core/specs/core/spec.md"),
        "## REMOVED Requirements\n\n### Requirement: Login\n**Reason**: x\n",
    )
    .unwrap();
    let out = t.run(&["compat", "openspec", "archive", "update-core", "--yes"]);
    assert_eq!(out.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&out.stdout).contains("retire_capabilities: true"));
    assert!(t.project().join("openspec/specs/core/spec.md").is_file());

    fs::write(
        t.project()
            .join("openspec/changes/update-core/.openspec.yaml"),
        "schema: spec-driven\nretire_capabilities: true\n",
    )
    .unwrap();
    let out = t.run(&["compat", "openspec", "archive", "update-core", "--yes"]);
    assert!(out.status.success());
    assert!(!t.project().join("openspec/specs/core").exists());
}

fn utc_date() -> String {
    let seconds = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_secs() as i64;
    let days = seconds.div_euclid(86_400);
    let z = days + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let year = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = mp + if mp < 10 { 3 } else { -9 };
    let year = year + if month <= 2 { 1 } else { 0 };
    format!("{year:04}-{month:02}-{day:02}")
}
