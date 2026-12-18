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
            "pentapro-config-{}-{}",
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

    fn config(&self) -> PathBuf {
        #[cfg(windows)]
        {
            self.home()
                .join("AppData")
                .join("Roaming")
                .join("openspec")
                .join("config.json")
        }
        #[cfg(not(windows))]
        {
            self.home().join(".config/openspec/config.json")
        }
    }

    fn run(&self, args: &[&str]) -> Output {
        let mut command = Command::new(env!("CARGO_BIN_EXE_pentapro"));
        command
            .current_dir(self.0.join("project"))
            .env("HOME", self.home())
            .env("OPENSPEC_TELEMETRY", "0")
            .env("OPENSPEC_NO_UPDATE_CHECK", "1")
            .env("OPENSPEC_NO_COMPLETIONS", "1")
            .env_remove("CI")
            .env_remove("DO_NOT_TRACK")
            .env_remove("EDITOR")
            .env_remove("VISUAL")
            .env_remove("USERPROFILE")
            .env_remove("XDG_CONFIG_HOME")
            .env_remove("XDG_DATA_HOME");
        #[cfg(windows)]
        command
            .env("APPDATA", self.home().join("AppData").join("Roaming"))
            .env("LOCALAPPDATA", self.home().join("AppData").join("Local"));
        command.args(args).output().unwrap()
    }

    fn write_config(&self, body: &str) {
        fs::create_dir_all(self.config().parent().unwrap()).unwrap();
        fs::write(self.config(), body).unwrap();
    }

    fn read_config(&self) -> String {
        fs::read_to_string(self.config()).unwrap()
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
fn path_and_default_listing() {
    let t = Temp::new();
    let path = t.run(&["compat", "openspec", "config", "path"]);
    assert!(path.status.success());
    assert_eq!(
        String::from_utf8_lossy(&path.stdout).trim(),
        t.config().to_string_lossy()
    );

    let list = t.run(&["compat", "openspec", "config", "list", "--json"]);
    assert!(list.status.success());
    assert_eq!(
        String::from_utf8_lossy(&list.stdout),
        "{\n  \"featureFlags\": {},\n  \"profile\": \"core\",\n  \"delivery\": \"skills\"\n}\n"
    );

    let human = t.run(&["compat", "openspec", "config", "list"]);
    assert!(human.status.success());
    let stdout = String::from_utf8_lossy(&human.stdout);
    assert!(stdout.contains("featureFlags: {}"), "{stdout}");
    assert!(stdout.contains("Profile settings:"), "{stdout}");
    assert!(
        stdout.contains("delivery: skills (retired in 2.0, ignored)"),
        "{stdout}"
    );
    assert!(
        stdout.contains(
            "workflows: propose, explore, apply, update, sync, archive (from core profile)"
        ),
        "{stdout}"
    );
}

#[test]
fn get_and_set_coercion_preserve_order_and_mode() {
    let t = Temp::new();
    let missing = t.run(&["compat", "openspec", "config", "get", "defaultStore"]);
    assert_eq!(missing.status.code(), Some(1));
    assert!(missing.stdout.is_empty());

    let set = t.run(&[
        "compat",
        "openspec",
        "config",
        "set",
        "defaultStore",
        "team",
    ]);
    assert!(set.status.success());
    assert_eq!(
        String::from_utf8_lossy(&set.stdout),
        "Set defaultStore = \"team\"\n"
    );
    assert_eq!(
        t.read_config(),
        "{\n  \"featureFlags\": {},\n  \"profile\": \"core\",\n  \"defaultStore\": \"team\"\n}\n"
    );
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mode = fs::metadata(t.config()).unwrap().permissions().mode() & 0o777;
        assert_eq!(mode, 0o600);
    }

    let get = t.run(&["compat", "openspec", "config", "get", "defaultStore"]);
    assert!(get.status.success());
    assert_eq!(String::from_utf8_lossy(&get.stdout), "team\n");

    let flag = t.run(&[
        "compat",
        "openspec",
        "config",
        "set",
        "featureFlags.alpha",
        "true",
    ]);
    assert!(flag.status.success());
    assert_eq!(
        String::from_utf8_lossy(&flag.stdout),
        "Set featureFlags.alpha = true\n"
    );

    let value = t.run(&["compat", "openspec", "config", "get", "featureFlags"]);
    assert!(value.status.success());
    assert_eq!(String::from_utf8_lossy(&value.stdout), "{\"alpha\":true}\n");
}

#[test]
fn invalid_types_unknown_keys_and_unreadable_config() {
    let t = Temp::new();
    let invalid = t.run(&["compat", "openspec", "config", "set", "profile", "nope"]);
    assert_eq!(invalid.status.code(), Some(1));
    assert!(!t.config().exists());

    let unknown = t.run(&[
        "compat",
        "openspec",
        "config",
        "set",
        "experimental",
        "true",
    ]);
    assert_eq!(unknown.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&unknown.stderr).contains("Invalid configuration key"));

    let allowed = t.run(&[
        "compat",
        "openspec",
        "config",
        "set",
        "experimental",
        "true",
        "--allow-unknown",
    ]);
    assert!(allowed.status.success());
    assert!(t.read_config().contains("\"experimental\": true"));

    t.write_config("{ not json");
    let read = t.run(&["compat", "openspec", "config", "list", "--json"]);
    assert!(read.status.success());
    assert_eq!(json(&read)["profile"], "core");
    assert!(String::from_utf8_lossy(&read.stderr).contains("Invalid JSON"));

    let before = t.read_config();
    let refused = t.run(&["compat", "openspec", "config", "set", "profile", "custom"]);
    assert_eq!(refused.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&refused.stderr).contains("could not be parsed"));
    assert_eq!(t.read_config(), before);
}

#[test]
fn unset_reset_and_profile() {
    let t = Temp::new();
    t.write_config(
        "{\n  \"featureFlags\": {},\n  \"profile\": \"custom\",\n  \"delivery\": \"both\",\n  \"defaultStore\": \"team\",\n  \"workflows\": [\"explore\"]\n}\n",
    );

    let unset = t.run(&["compat", "openspec", "config", "unset", "defaultStore"]);
    assert!(unset.status.success());
    assert_eq!(
        String::from_utf8_lossy(&unset.stdout),
        "Unset defaultStore (reverted to default)\n"
    );
    assert!(!t.read_config().contains("defaultStore"));

    let again = t.run(&["compat", "openspec", "config", "unset", "defaultStore"]);
    assert!(again.status.success());
    assert_eq!(
        String::from_utf8_lossy(&again.stdout),
        "Key \"defaultStore\" was not set\n"
    );

    let no_all = t.run(&["compat", "openspec", "config", "reset"]);
    assert_eq!(no_all.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&no_all.stderr).contains("--all flag is required"));

    let no_yes = t.run(&["compat", "openspec", "config", "reset", "--all"]);
    assert_eq!(no_yes.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&no_yes.stderr).contains("requires confirmation"));

    let reset = t.run(&["compat", "openspec", "config", "reset", "--all", "-y"]);
    assert!(reset.status.success());
    assert_eq!(
        String::from_utf8_lossy(&reset.stdout),
        "Configuration reset to defaults\n"
    );
    assert_eq!(
        t.read_config(),
        "{\n  \"featureFlags\": {},\n  \"profile\": \"core\",\n  \"delivery\": \"skills\"\n}\n"
    );

    let profile = t.run(&["compat", "openspec", "config", "profile", "core"]);
    assert!(profile.status.success());
    assert!(String::from_utf8_lossy(&profile.stdout).contains("Run `openspec update`"));
    let stored = t.read_config();
    let profile_at = stored.find("\"profile\"").unwrap();
    let workflows_at = stored.find("\"workflows\"").unwrap();
    assert!(profile_at < workflows_at);

    let unknown = t.run(&["compat", "openspec", "config", "profile", "custom"]);
    assert_eq!(unknown.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&unknown.stderr).contains("Available presets: core"));
}

#[test]
fn edit_scope_and_unknown_commands() {
    let t = Temp::new();
    let edit = t.run(&["compat", "openspec", "config", "edit"]);
    assert_eq!(edit.status.code(), Some(1));
    assert!(edit.stdout.is_empty());
    assert_eq!(
        String::from_utf8_lossy(&edit.stderr),
        "Error: No editor configured\nSet the EDITOR or VISUAL environment variable to your preferred editor\nExample: export EDITOR=vim\n"
    );
    assert!(!t.config().exists());

    let scope = t.run(&["compat", "openspec", "config", "--scope", "project", "list"]);
    assert_eq!(scope.status.code(), Some(1));
    assert!(
        String::from_utf8_lossy(&scope.stderr)
            .contains("Project-local config is not yet implemented")
    );

    let global = t.run(&[
        "compat", "openspec", "config", "--scope", "global", "list", "--json",
    ]);
    assert!(global.status.success());

    let unknown = t.run(&["compat", "openspec", "config", "bogus"]);
    assert_eq!(unknown.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&unknown.stderr).contains("unknown command"));
}

#[test]
fn list_json_preserves_raw_key_and_flag_order() {
    let t = Temp::new();
    t.write_config(
        "{\n  \"defaultStore\": \"team\",\n  \"profile\": \"custom\",\n  \"featureFlags\": {\n    \"zeta\": true,\n    \"alpha\": false\n  }\n}\n",
    );
    let out = t.run(&["compat", "openspec", "config", "list", "--json"]);
    assert!(out.status.success());
    assert_eq!(
        String::from_utf8_lossy(&out.stdout),
        "{\n  \"featureFlags\": {\n    \"zeta\": true,\n    \"alpha\": false\n  },\n  \"profile\": \"custom\",\n  \"delivery\": \"skills\",\n  \"defaultStore\": \"team\"\n}\n"
    );

    let flags = t.run(&["compat", "openspec", "config", "get", "featureFlags"]);
    assert_eq!(
        String::from_utf8_lossy(&flags.stdout),
        "{\"zeta\":true,\"alpha\":false}\n"
    );
}
#[test]
fn boolean_type_error_uses_the_pinned_wording() {
    let t = Temp::new();
    let out = t.run(&[
        "compat",
        "openspec",
        "config",
        "set",
        "featureFlags.alpha",
        "bar",
        "--string",
    ]);
    assert_eq!(out.status.code(), Some(1));
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(
        stderr.contains("featureFlags.alpha: Invalid input: expected boolean, received string"),
        "{stderr}"
    );
}

#[cfg(unix)]
#[test]
fn config_commands_do_not_hang_on_a_global_config_fifo() {
    use std::process::Command;
    let t = Temp::new();
    fs::create_dir_all(t.config().parent().unwrap()).unwrap();
    assert!(
        Command::new("mkfifo")
            .arg(t.config())
            .status()
            .unwrap()
            .success()
    );
    let list = t.run(&["compat", "openspec", "config", "list", "--json"]);
    assert!(list.status.success());
    let get = t.run(&["compat", "openspec", "config", "get", "profile"]);
    assert!(get.status.success());
}
