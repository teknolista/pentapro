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
            "pentapro-completions-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&path).unwrap();
        fs::create_dir(path.join("home")).unwrap();
        fs::create_dir_all(path.join("project/openspec/changes/archive")).unwrap();
        fs::create_dir_all(path.join("project/openspec/specs")).unwrap();
        Self(path)
    }

    fn home(&self) -> PathBuf {
        self.0.join("home")
    }

    fn project(&self) -> PathBuf {
        self.0.join("project")
    }

    fn run(&self, args: &[&str]) -> Output {
        self.run_env(args, &[])
    }

    fn run_env(&self, args: &[&str], variables: &[(&str, &str)]) -> Output {
        let mut command = Command::new(env!("CARGO_BIN_EXE_pentapro"));
        command
            .current_dir(self.project())
            .env("HOME", self.home())
            .env("OPENSPEC_TELEMETRY", "0")
            .env("OPENSPEC_NO_UPDATE_CHECK", "1")
            .env("OPENSPEC_NO_COMPLETIONS", "1")
            .env_remove("XDG_CONFIG_HOME")
            .env_remove("XDG_DATA_HOME")
            .env_remove("SHELL")
            .env_remove("ZDOTDIR")
            .env_remove("ZSH")
            .env_remove("ZSH_CUSTOM")
            .env_remove("PROFILE")
            .env_remove("OPENSPEC_NO_AUTO_CONFIG")
            .args(args);
        for (name, value) in variables {
            command.env(name, value);
        }
        command.output().unwrap()
    }

    fn change(&self, name: &str) {
        fs::create_dir_all(self.project().join("openspec/changes").join(name)).unwrap();
    }

    fn archived(&self, name: &str) {
        fs::create_dir_all(self.project().join("openspec/changes/archive").join(name)).unwrap();
    }

    fn spec(&self, id: &str) {
        let dir = self.project().join("openspec/specs").join(id);
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join("spec.md"), "# x").unwrap();
    }

    fn schema(&self, id: &str) {
        let dir = self.project().join("openspec/schemas").join(id);
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join("schema.yaml"), "name: x\n").unwrap();
    }
}

impl Drop for Temp {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).ok();
    }
}

#[test]
fn generate_all_shells_with_engine_tree() {
    let t = Temp::new();
    for (shell, markers) in [
        (
            "bash",
            vec![
                "complete -F _pentapro_completion pentapro",
                "compat openspec",
            ],
        ),
        (
            "zsh",
            vec!["#compdef pentapro", "compdef _pentapro pentapro"],
        ),
        ("fish", vec!["complete -c pentapro", "__pentapro_complete"]),
        (
            "powershell",
            vec!["Register-ArgumentCompleter", "-CommandName pentapro"],
        ),
    ] {
        let out = t.run(&["compat", "openspec", "completion", "generate", shell]);
        assert!(
            out.status.success(),
            "{shell}: {}",
            String::from_utf8_lossy(&out.stderr)
        );
        let script = String::from_utf8(out.stdout).unwrap();
        for marker in markers {
            assert!(script.contains(marker), "{shell}: {marker}");
        }
        for marker in ["compat openspec", "config", "show", "--json", "__complete"] {
            assert!(script.contains(marker), "{shell}: {marker}");
        }
        assert!(out.stderr.is_empty(), "{shell}");
    }
}

#[test]
fn generate_is_case_insensitive_and_rejects_unsupported_shells() {
    let t = Temp::new();
    let upper = t.run(&["compat", "openspec", "completion", "generate", "BASH"]);
    assert!(upper.status.success());

    let unsupported = t.run(&["compat", "openspec", "completion", "generate", "tcsh"]);
    assert_eq!(unsupported.status.code(), Some(1));
    let stderr = String::from_utf8_lossy(&unsupported.stderr);
    assert!(
        stderr.contains("Shell 'tcsh' is not supported yet"),
        "{stderr}"
    );
    assert!(stderr.contains("zsh, bash, fish, powershell"), "{stderr}");

    let unknown = t.run(&["compat", "openspec", "completion", "generate", "--bogus"]);
    assert_eq!(unknown.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&unknown.stderr).contains("unknown option"));
}

#[test]
fn complete_changes_specs_schemas_and_archive() {
    let t = Temp::new();
    t.change("beta");
    t.change("alpha");
    t.change(".hidden");
    t.archived("old");
    t.spec("zeta");
    t.spec("group/alpha");
    t.schema("custom");

    let changes = t.run(&["compat", "openspec", "__complete", "changes"]);
    assert!(changes.status.success());
    assert_eq!(
        String::from_utf8_lossy(&changes.stdout),
        "alpha\tactive change\nbeta\tactive change\n"
    );

    let archived = t.run(&["compat", "openspec", "__complete", "archived-changes"]);
    assert_eq!(
        String::from_utf8_lossy(&archived.stdout),
        "old\tarchived change\n"
    );

    let specs = t.run(&["compat", "openspec", "__complete", "specs"]);
    assert_eq!(
        String::from_utf8_lossy(&specs.stdout),
        "group/alpha\tspecification\nzeta\tspecification\n"
    );

    let schemas = t.run(&["compat", "openspec", "__complete", "schemas"]);
    assert_eq!(
        String::from_utf8_lossy(&schemas.stdout),
        "custom\tschema\nspec-driven\tschema\n"
    );

    let upper = t.run(&["compat", "openspec", "__complete", "CHANGES"]);
    assert_eq!(upper.stdout, changes.stdout);
}

#[test]
fn complete_invalid_and_outside_project() {
    let t = Temp::new();
    let invalid = t.run(&["compat", "openspec", "__complete", "bogus"]);
    assert_eq!(invalid.status.code(), Some(1));
    assert!(invalid.stdout.is_empty());

    let missing = t.run(&["compat", "openspec", "__complete"]);
    assert_eq!(missing.status.code(), Some(1));

    let extra = t.run(&["compat", "openspec", "__complete", "changes", "specs"]);
    assert_eq!(extra.status.code(), Some(1));

    let empty = t.0.join("empty");
    fs::create_dir(&empty).unwrap();
    let out = Command::new(env!("CARGO_BIN_EXE_pentapro"))
        .current_dir(&empty)
        .env("HOME", t.home())
        .env("OPENSPEC_TELEMETRY", "0")
        .env("OPENSPEC_NO_UPDATE_CHECK", "1")
        .env("OPENSPEC_NO_COMPLETIONS", "1")
        .args(["compat", "openspec", "__complete", "changes"])
        .output()
        .unwrap();
    assert!(out.status.success());
    assert!(out.stdout.is_empty());
}

#[test]
fn complete_does_not_create_global_state() {
    let t = Temp::new();
    t.change("alpha");
    let out = t.run(&["compat", "openspec", "__complete", "changes"]);
    assert!(out.status.success());
    assert!(!t.home().join(".config").exists());
    assert!(!t.home().join(".local").exists());
}

#[test]
fn zsh_install_round_trip_restores_rc_bytes() {
    let t = Temp::new();
    let zshrc = t.home().join(".zshrc");
    fs::write(&zshrc, "before\n").unwrap();

    let first = t.run(&["compat", "openspec", "completion", "install", "zsh"]);
    assert!(
        first.status.success(),
        "{}",
        String::from_utf8_lossy(&first.stderr)
    );
    let stdout = String::from_utf8_lossy(&first.stdout);
    assert!(
        stdout.contains("Completion script installed and .zshrc configured"),
        "{stdout}"
    );
    let script = t.home().join(".zsh/completions/_pentapro");
    assert!(script.is_file());
    let configured = fs::read_to_string(&zshrc).unwrap();
    assert!(configured.contains("# OPENSPEC:START"));
    assert!(configured.contains("fpath=("));
    assert!(configured.contains("compinit"));
    assert!(configured.ends_with("before\n"));

    let second = t.run(&["compat", "openspec", "completion", "install", "zsh"]);
    assert!(second.status.success());
    assert!(
        String::from_utf8_lossy(&second.stdout)
            .contains("Completion script is already installed (up to date)")
    );

    let uninstall = t.run(&["compat", "openspec", "completion", "uninstall", "zsh", "-y"]);
    assert!(
        uninstall.status.success(),
        "{}",
        String::from_utf8_lossy(&uninstall.stderr)
    );
    assert!(!script.exists());
    assert_eq!(fs::read_to_string(&zshrc).unwrap(), "before\n");
}

#[test]
fn bash_install_no_auto_config_and_uninstall() {
    let t = Temp::new();
    let bashrc = t.home().join(".bashrc");
    fs::write(&bashrc, "keep-bash\n").unwrap();

    let installed = t.run_env(
        &["compat", "openspec", "completion", "install", "bash"],
        &[("OPENSPEC_NO_AUTO_CONFIG", "1")],
    );
    assert!(installed.status.success());
    let installed_stdout = String::from_utf8_lossy(&installed.stdout);
    assert!(installed_stdout.contains("Completion script installed successfully for Bash"));
    assert!(installed_stdout.contains("manually"));
    let script = t
        .home()
        .join(".local/share/bash-completion/completions/pentapro");
    assert!(script.is_file());
    assert_eq!(fs::read_to_string(&bashrc).unwrap(), "keep-bash\n");

    let uninstall = t.run(&[
        "compat",
        "openspec",
        "completion",
        "uninstall",
        "bash",
        "-y",
    ]);
    assert!(uninstall.status.success());
    assert!(!script.exists());
    assert_eq!(fs::read_to_string(&bashrc).unwrap(), "keep-bash\n");
}

#[test]
fn omz_zsh_target_skips_rc_configuration() {
    let t = Temp::new();
    let zsh_root = t.0.join("omz");
    fs::create_dir_all(&zsh_root).unwrap();
    let installed = t.run_env(
        &["compat", "openspec", "completion", "install", "zsh"],
        &[("ZSH", zsh_root.to_str().unwrap())],
    );
    assert!(installed.status.success());
    let script = zsh_root.join("custom/completions/_pentapro");
    assert!(script.is_file());
    assert!(!t.home().join(".zshrc").exists());
}

#[test]
fn fish_backup_and_uninstall() {
    let t = Temp::new();
    let script = t.home().join(".config/fish/completions/pentapro.fish");
    fs::create_dir_all(script.parent().unwrap()).unwrap();
    fs::write(&script, "old\n").unwrap();

    let installed = t.run(&["compat", "openspec", "completion", "install", "fish"]);
    assert!(installed.status.success());
    assert!(
        String::from_utf8_lossy(&installed.stdout)
            .contains("Completion script updated successfully (previous version backed up)")
    );
    let backups = fs::read_dir(script.parent().unwrap())
        .unwrap()
        .filter_map(Result::ok)
        .filter(|entry| entry.file_name().to_string_lossy().contains(".backup-"))
        .count();
    assert_eq!(backups, 1);

    let uninstall = t.run(&[
        "compat",
        "openspec",
        "completion",
        "uninstall",
        "fish",
        "-y",
    ]);
    assert!(uninstall.status.success());
    assert!(!script.exists());
}

#[test]
fn uninstall_requires_confirmation_outside_a_terminal() {
    let t = Temp::new();
    let out = t.run(&["compat", "openspec", "completion", "uninstall", "fish"]);
    assert_eq!(out.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&out.stderr).contains("requires confirmation"));

    let absent = t.run(&[
        "compat",
        "openspec",
        "completion",
        "uninstall",
        "fish",
        "-y",
    ]);
    assert_eq!(absent.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&absent.stderr).contains("not installed"));
}

#[test]
fn half_marker_install_keeps_the_script_and_prints_manual_instructions() {
    let t = Temp::new();
    let bashrc = t.home().join(".bashrc");
    fs::write(&bashrc, "# OPENSPEC:START\nbody\n").unwrap();

    let out = t.run(&["compat", "openspec", "completion", "install", "bash"]);
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(stdout.contains("Invalid marker state"), "{stdout}");
    assert!(stdout.contains("manually"), "{stdout}");
    assert!(
        t.home()
            .join(".local/share/bash-completion/completions/pentapro")
            .is_file()
    );
}
