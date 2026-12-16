use std::{
    fs,
    path::PathBuf,
    process::{Command, Output},
    sync::atomic::{AtomicUsize, Ordering},
};

static NEXT: AtomicUsize = AtomicUsize::new(0);

struct Temp(PathBuf);

impl Temp {
    fn new() -> Self {
        let path = std::env::temp_dir().join(format!(
            "pentapro-version-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&path).unwrap();
        fs::create_dir(path.join("home")).unwrap();
        fs::create_dir(path.join("project")).unwrap();
        Self(path)
    }

    fn home(&self) -> PathBuf {
        self.0.join("home")
    }

    fn run(&self, args: &[&str]) -> Output {
        Command::new(env!("CARGO_BIN_EXE_pentapro"))
            .current_dir(self.0.join("project"))
            .env("HOME", self.home())
            .env_remove("XDG_CONFIG_HOME")
            .env_remove("XDG_DATA_HOME")
            .args(args)
            .output()
            .unwrap()
    }
}

impl Drop for Temp {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).ok();
    }
}

fn json(out: &Output) -> serde_json::Value {
    serde_json::from_slice(&out.stdout).unwrap()
}

#[test]
fn compat_version_reports_target_and_standalone_mapping() {
    let t = Temp::new();
    let out = t.run(&["compat", "openspec", "version"]);
    assert!(out.status.success());
    assert_eq!(
        String::from_utf8_lossy(&out.stdout),
        "OpenSpec 2.4.1 (standalone)\n"
    );
    assert!(out.stderr.is_empty());

    let out = t.run(&["compat", "openspec", "version", "--json"]);
    assert!(out.status.success());
    let value = json(&out);
    assert_eq!(value["schemaVersion"], 1);
    assert_eq!(value["version"], "2.4.1");
    assert_eq!(value["install"]["scope"], "standalone");
    assert!(value["install"]["packageManager"].is_null());
    assert!(value["install"]["location"].is_string());
    assert!(value.get("update").is_none());

    let text = String::from_utf8(out.stdout).unwrap();
    let schema = text.find("\"schemaVersion\"").unwrap();
    let version = text.find("\"version\"").unwrap();
    let install = text.find("\"install\"").unwrap();
    assert!(schema < version && version < install);
}

#[test]
fn disabled_check_and_no_network_shape() {
    let t = Temp::new();
    let human = t.run(&["compat", "openspec", "version", "--check"]);
    assert!(human.status.success());
    assert_eq!(
        String::from_utf8_lossy(&human.stdout),
        "OpenSpec 2.4.1 (standalone)\nUpdate check disabled.\n"
    );

    let out = t.run(&["compat", "openspec", "version", "--json", "--check"]);
    assert!(out.status.success());
    let value = json(&out);
    assert_eq!(value["update"]["status"], "disabled");
    assert!(value["update"]["latest"].is_null());
    assert!(value["update"]["command"].is_null());
    assert_eq!(value["update"]["canSelfUpgrade"], false);
    let text = String::from_utf8(out.stdout).unwrap();
    assert!(text.find("\"install\"").unwrap() < text.find("\"update\"").unwrap());
}

#[test]
fn install_validates_then_refuses_without_side_effects() {
    let t = Temp::new();
    let before = fs::read_dir(t.home()).unwrap().count();

    let invalid = t.run(&["compat", "openspec", "install", "2.2"]);
    assert_eq!(invalid.status.code(), Some(1));
    assert!(invalid.stdout.is_empty());
    let stderr = String::from_utf8_lossy(&invalid.stderr);
    assert!(stderr.contains("Not a release version: 2.2."), "{stderr}");

    for version in ["latest", "2.3.0", "v2.3.0-beta.1"] {
        let out = t.run(&["compat", "openspec", "install", version]);
        assert_eq!(out.status.code(), Some(1), "{version}");
        assert!(out.stdout.is_empty());
        let stderr = String::from_utf8_lossy(&out.stderr);
        assert!(stderr.contains("network download"), "{version}: {stderr}");
        assert!(stderr.contains("Fix:"), "{version}: {stderr}");
    }

    assert_eq!(fs::read_dir(t.home()).unwrap().count(), before);
    assert!(!t.home().join(".config").exists());
    assert!(!t.home().join(".local").exists());
}

#[test]
fn native_version_stays_engine_version() {
    let t = Temp::new();
    let out = t.run(&["--version"]);
    assert!(out.status.success());
    assert_eq!(String::from_utf8_lossy(&out.stdout), "pentapro 1.0.0\n");
}

#[test]
fn unsupported_options_follow_commander_exit() {
    let t = Temp::new();
    let out = t.run(&["compat", "openspec", "version", "--json", "--bogus"]);
    assert_eq!(out.status.code(), Some(1));
    assert!(out.stdout.is_empty());
    assert!(String::from_utf8_lossy(&out.stderr).contains("unknown option '--bogus'"));

    let out = t.run(&["compat", "openspec", "install", "--json"]);
    assert_eq!(out.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&out.stderr).contains("unknown option '--json'"));
}

#[test]
fn compat_version_alias_prints_raw_version() {
    let t = Temp::new();
    for flag in ["--version", "-V"] {
        let alias = t.run(&["compat", "openspec", flag]);
        assert!(alias.status.success(), "{flag}");
        assert_eq!(String::from_utf8_lossy(&alias.stdout), "2.4.1\n");
        assert!(alias.stderr.is_empty(), "{flag}");
    }
}

#[test]
fn version_help_is_available() {
    let t = Temp::new();
    for args in [
        vec!["compat", "openspec", "version", "--help"],
        vec!["compat", "openspec", "install", "-h"],
    ] {
        let out = t.run(&args);
        assert!(out.status.success(), "{args:?}");
        assert!(String::from_utf8_lossy(&out.stdout).contains("Usage:"));
    }
}
