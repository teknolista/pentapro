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
        fs::create_dir(path.join("bin")).unwrap();
        Self(path)
    }

    fn home(&self) -> PathBuf {
        self.0.join("home")
    }

    fn bin(&self) -> PathBuf {
        self.0.join("bin")
    }

    fn run(&self, args: &[&str]) -> Output {
        self.run_env(args, &[], &[])
    }

    fn run_env(&self, args: &[&str], envs: &[(&str, &str)], removes: &[&str]) -> Output {
        let mut command = Command::new(env!("CARGO_BIN_EXE_pentapro"));
        command
            .current_dir(self.0.join("project"))
            .env("HOME", self.home())
            .env("OPENSPEC_TELEMETRY", "0")
            .env("OPENSPEC_NO_UPDATE_CHECK", "1")
            .env("OPENSPEC_NO_COMPLETIONS", "1")
            .env_remove("XDG_CONFIG_HOME")
            .env_remove("XDG_DATA_HOME")
            .env_remove("OPENSPEC_INSTALL_DIR")
            .env_remove("OPENSPEC_INSTALL_NAME")
            .env_remove("OPENSPEC_RELEASES_URL")
            .env_remove("OPENSPEC_DOWNLOAD_URL")
            .env_remove("OPENSPEC_VERSION")
            .env_remove("OPENSPEC_INSTALLER_URL")
            .args(args);
        for key in removes {
            command.env_remove(key);
        }
        for (key, value) in envs {
            command.env(key, value);
        }
        command.output().unwrap()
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
fn install_validates_then_refuses_unsafe_targets_without_side_effects() {
    let t = Temp::new();
    let before = fs::read_dir(t.home()).unwrap().count();

    let invalid = t.run(&["compat", "openspec", "install", "2.2"]);
    assert_eq!(invalid.status.code(), Some(1));
    assert!(invalid.stdout.is_empty());
    assert_eq!(
        String::from_utf8_lossy(&invalid.stderr),
        "✖ Error: Not a release version: 2.2. Use one like 1.15.0, or leave it out for the latest.\n"
    );

    let marker = t.0.join("installer-spawned");
    #[cfg(unix)]
    {
        use std::{fs, os::unix::fs::PermissionsExt};
        let sh = t.bin().join("sh");
        fs::write(
            &sh,
            "#!/bin/sh\n: > \"$I18_FAKE_INSTALLER_SPAWNED\"\nexit 0\n",
        )
        .unwrap();
        fs::set_permissions(&sh, fs::Permissions::from_mode(0o755)).unwrap();
    }

    let engine = std::path::Path::new(env!("CARGO_BIN_EXE_pentapro"));
    let engine_name = engine.file_name().unwrap().to_string_lossy().into_owned();
    let engine_dir = engine.parent().unwrap();
    let shim_name = format!("openspec{}", std::env::consts::EXE_SUFFIX);
    let path_separator = if cfg!(windows) { ';' } else { ':' };
    let path_value = format!(
        "{}{}{}",
        t.bin().display(),
        path_separator,
        std::env::var("PATH").unwrap_or_default()
    );
    let dir_text = engine_dir.to_string_lossy().into_owned();
    let marker_text = marker.to_string_lossy().into_owned();
    let local_source = "http://127.0.0.1:1";
    let shim_path = engine_dir.join(&shim_name);
    let expected_shim = fs::canonicalize(&shim_path).unwrap_or_else(|_| {
        fs::canonicalize(engine_dir)
            .unwrap_or_else(|_| engine_dir.to_path_buf())
            .join(&shim_name)
    });

    for (explicit_name, expected_target) in [
        (None, expected_shim),
        (
            Some(engine_name.as_str()),
            fs::canonicalize(engine).unwrap(),
        ),
    ] {
        let mut envs: Vec<(&str, &str)> = vec![
            ("OPENSPEC_INSTALL_DIR", dir_text.as_str()),
            ("OPENSPEC_DOWNLOAD_URL", local_source),
            ("PATH", path_value.as_str()),
            ("I18_FAKE_INSTALLER_SPAWNED", marker_text.as_str()),
        ];
        if let Some(name) = explicit_name {
            envs.push(("OPENSPEC_INSTALL_NAME", name));
        }
        let out = t.run_env(&["compat", "openspec", "install", "latest"], &envs, &[]);
        assert_eq!(
            out.status.code(),
            Some(1),
            "{explicit_name:?}: {}",
            String::from_utf8_lossy(&out.stderr)
        );
        assert!(out.stdout.is_empty(), "{explicit_name:?}");
        assert_eq!(
            String::from_utf8_lossy(&out.stderr),
            format!(
                "✖ Error: Refusing to install the standalone binary over the running PentaPRO Engine or openspec shim: {}. Choose another OPENSPEC_INSTALL_DIR or OPENSPEC_INSTALL_NAME.\n",
                expected_target.display()
            ),
            "{explicit_name:?}"
        );
        assert!(
            !marker.exists(),
            "{explicit_name:?}: fake installer must not run"
        );
    }

    let missing_home = t.run_env(
        &["compat", "openspec", "install"],
        &[
            ("OPENSPEC_DOWNLOAD_URL", local_source),
            ("PATH", path_value.as_str()),
            ("I18_FAKE_INSTALLER_SPAWNED", marker_text.as_str()),
        ],
        &["HOME", "USERPROFILE", "XDG_CONFIG_HOME", "LOCALAPPDATA"],
    );
    assert_eq!(missing_home.status.code(), Some(1));
    assert!(missing_home.stdout.is_empty());
    assert_eq!(
        String::from_utf8_lossy(&missing_home.stderr),
        "✖ Error: Could not resolve the home directory for the standalone install.\n"
    );
    assert!(
        !marker.exists(),
        "fake installer must not run on missing-home failure"
    );

    assert_eq!(fs::read_dir(t.home()).unwrap().count(), before);
    assert!(!t.home().join(".config").exists());
    assert!(!t.home().join(".local").exists());
}

#[cfg(windows)]
#[test]
fn windows_drive_relative_install_dir_refuses_missing_shim_before_spawn() {
    let t = Temp::new();
    let engine = std::path::Path::new(env!("CARGO_BIN_EXE_pentapro"));
    let copied_dir = t.0.join("copied");
    fs::create_dir_all(&copied_dir).unwrap();
    let copied_engine = copied_dir.join(engine.file_name().unwrap());
    if fs::hard_link(engine, &copied_engine).is_err() {
        fs::copy(engine, &copied_engine).unwrap();
    }
    let dir_text = copied_dir.to_string_lossy();
    if dir_text.len() < 2 || dir_text.as_bytes()[1] != b':' {
        return;
    }
    let drive = format!("{}:", dir_text.chars().next().unwrap());
    let shim = format!("openspec{}", std::env::consts::EXE_SUFFIX);
    assert!(!copied_dir.join(&shim).exists(), "shim must be absent");
    let expected = fs::canonicalize(&copied_dir).unwrap().join(&shim);
    let out = Command::new(&copied_engine)
        .current_dir(&copied_dir)
        .env("HOME", t.home())
        .env("USERPROFILE", t.home())
        .env("OPENSPEC_TELEMETRY", "0")
        .env("OPENSPEC_NO_UPDATE_CHECK", "1")
        .env("OPENSPEC_NO_COMPLETIONS", "1")
        .env("OPENSPEC_DOWNLOAD_URL", "http://127.0.0.1:1")
        .env("OPENSPEC_INSTALL_DIR", format!("{drive}."))
        .env("OPENSPEC_INSTALL_NAME", &shim)
        .args(["compat", "openspec", "install", "latest"])
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(1));
    assert!(out.stdout.is_empty());
    assert_eq!(
        String::from_utf8_lossy(&out.stderr),
        format!(
            "✖ Error: Refusing to install the standalone binary over the running PentaPRO Engine or openspec shim: {}. Choose another OPENSPEC_INSTALL_DIR or OPENSPEC_INSTALL_NAME.\n",
            expected.display()
        )
    );
    assert!(!copied_dir.join(&shim).exists());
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
