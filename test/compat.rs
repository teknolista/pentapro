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
        Command::new(env!("CARGO_BIN_EXE_pentapro"))
            .current_dir(directory)
            .env("HOME", self.home())
            .env_remove("XDG_CONFIG_HOME")
            .env_remove("XDG_DATA_HOME")
            .args(args)
            .output()
            .unwrap()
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
    let out = t.run(&["compat", "openspec", "validate", "alpha"]);
    assert_eq!(out.status.code(), Some(2));
    assert!(out.stdout.is_empty());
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
    let out = Command::new(env!("CARGO_BIN_EXE_pentapro"))
        .current_dir(&sub)
        .env("HOME", t.0.join("home"))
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
            "Store subcommands manage store registration: setup, register, unregister, remove, list (ls), doctor."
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
        "Unknown command 'frobnicate' for 'openspec store'. Store subcommands: setup, register, unregister, remove, list (ls), doctor."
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
