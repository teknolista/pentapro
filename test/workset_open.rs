// I4/I5 store and workset suites assert POSIX link/home conventions.
#![cfg(not(windows))]

//! I5 slice 8: real `workset open`, opener selection and `.code-workspace`
//! generation with fake editor/agent executables.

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
            "pentapro-workset-open-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        for child in ["home", "project", "data", "config", "bin"] {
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

    fn data_base(&self) -> PathBuf {
        self.0.join("data")
    }

    fn data_dir(&self) -> PathBuf {
        self.data_base().join("openspec")
    }

    fn config_dir(&self) -> PathBuf {
        self.0.join("config/openspec")
    }

    fn bin(&self) -> PathBuf {
        self.0.join("bin")
    }

    fn log(&self) -> PathBuf {
        self.0.join("launch.log")
    }

    fn workspace(&self, name: &str) -> PathBuf {
        self.data_dir()
            .join("worksets")
            .join(format!("{name}.code-workspace"))
    }

    fn folder(&self, relative: &str) -> PathBuf {
        let path = self.project().join(relative);
        fs::create_dir_all(&path).unwrap();
        path
    }

    fn write_executable(&self, name: &str, body: &str) -> PathBuf {
        let path = self.bin().join(name);
        fs::write(&path, body).unwrap();
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            fs::set_permissions(&path, fs::Permissions::from_mode(0o755)).unwrap();
        }
        path
    }

    fn fake_logger(&self, name: &str) -> PathBuf {
        self.write_executable(
            name,
            "#!/bin/sh\nprintf 'EXE:%s\\nARGV:%s\\nCWD:%s\\n' \"$0\" \"$*\" \"$PWD\" > \"$FAKE_LOG\"\nexit 0\n",
        )
    }

    fn path_env(&self) -> String {
        format!("{}:/usr/bin:/bin", self.bin().display())
    }

    fn command(&self) -> Command {
        let mut command = Command::new(env!("CARGO_BIN_EXE_pentapro"));
        command
            .current_dir(self.project())
            .env("HOME", self.home())
            .env("OPENSPEC_TELEMETRY", "0")
            .env("OPENSPEC_NO_UPDATE_CHECK", "1")
            .env("OPENSPEC_NO_COMPLETIONS", "1")
            .env("XDG_DATA_HOME", self.data_base())
            .env("XDG_CONFIG_HOME", self.0.join("config"))
            .env("PATH", self.path_env())
            .env("FAKE_LOG", self.log())
            .env("OPEN_SPEC_INTERACTIVE", "0")
            .env_remove("CI")
            .env_remove("OPENSPEC_ENABLE_CLI_AGENT_OPENERS");
        command
    }

    fn run(&self, args: &[&str]) -> Output {
        self.command()
            .args(["compat", "openspec", "workset"])
            .args(args)
            .output()
            .expect("pentapro")
    }

    fn create(&self, name: &str, members: &[&Path], tool: Option<&str>) {
        let mut command = self.command();
        command.args(["compat", "openspec", "workset", "create", name]);
        for member in members {
            command.arg("--member").arg(member);
        }
        if let Some(tool) = tool {
            command.arg("--tool").arg(tool);
        }
        command.arg("--json");
        let output = command.output().expect("create");
        assert!(
            output.status.success(),
            "create failed: stdout:\n{}\nstderr:\n{}",
            text(&output.stdout),
            text(&output.stderr)
        );
    }
}

impl Drop for Temp {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn text(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes).into_owned()
}

fn json(output: &Output) -> Value {
    serde_json::from_slice(&output.stdout).unwrap_or_else(|error| {
        panic!(
            "invalid JSON: {error}\nstdout:\n{}\nstderr:\n{}",
            text(&output.stdout),
            text(&output.stderr)
        )
    })
}

fn path_text(path: &Path) -> &str {
    path.to_str().expect("utf-8 path")
}

fn workspace_bytes(members: &[(&str, &Path)]) -> String {
    let folders: Vec<String> = members
        .iter()
        .map(|(name, path)| {
            format!(
                "    {{\n      \"name\": \"{name}\",\n      \"path\": \"{}\"\n    }}",
                path_text(path)
            )
        })
        .collect();
    format!("{{\n  \"folders\": [\n{}\n  ]\n}}\n", folders.join(",\n"))
}

#[cfg(unix)]
fn mode(path: &Path) -> u32 {
    use std::os::unix::fs::PermissionsExt;
    fs::metadata(path).unwrap().permissions().mode() & 0o777
}

#[test]
fn open_uses_the_workspace_file_and_first_member_cwd() {
    let temp = Temp::new();
    let code = temp.fake_logger("code");
    assert!(code.is_file());
    let app = temp.folder("app");
    let lib = temp.folder("lib");
    temp.create("alpha", &[&app, &lib], Some("code"));
    let member_before = fs::read_dir(&app).unwrap().count();
    let unrelated = temp.workspace("alpha");
    fs::create_dir_all(unrelated.parent().unwrap()).unwrap();
    fs::write(&unrelated, "{\"folders\":[],\"extra\":1}\n").unwrap();

    let output = temp.run(&["open", "alpha"]);
    let out = text(&output.stdout);
    let err = text(&output.stderr);
    assert_eq!(
        output.status.code(),
        Some(0),
        "stdout:\n{out}\nstderr:\n{err}"
    );
    assert_eq!(
        out,
        "Opening 'alpha' in VS Code (a window opens; this command returns).\n"
    );
    assert!(err.is_empty(), "{err}");

    assert_eq!(
        fs::read_to_string(temp.workspace("alpha")).unwrap(),
        workspace_bytes(&[("app", &app), ("lib", &lib)])
    );
    #[cfg(unix)]
    assert_eq!(mode(&temp.workspace("alpha")), 0o600);

    let log = fs::read_to_string(temp.log()).unwrap();
    assert!(
        log.contains(&format!("ARGV:{}\n", path_text(&temp.workspace("alpha")))),
        "{log}"
    );
    assert!(log.contains(&format!("CWD:{}\n", path_text(&app))), "{log}");
    assert_eq!(fs::read_dir(&app).unwrap().count(), member_before);
}

#[test]
fn open_tool_flag_wins_over_the_saved_tool_and_unknown_or_disabled_fails() {
    let temp = Temp::new();
    temp.fake_logger("code");
    temp.fake_logger("cursor");
    let app = temp.folder("app");
    temp.create("alpha", &[&app], Some("cursor"));

    let output = temp.run(&["open", "alpha", "--tool", "code"]);
    assert_eq!(output.status.code(), Some(0), "{}", text(&output.stderr));
    assert!(fs::read_to_string(temp.log()).unwrap().contains("EXE:"));
    let log = fs::read_to_string(temp.log()).unwrap();
    let exe = log
        .lines()
        .find(|line| line.starts_with("EXE:"))
        .unwrap_or_else(|| panic!("missing EXE line in {log}"));
    assert!(exe == "EXE:code" || exe.ends_with("/code"), "{exe}");

    let unknown = temp.run(&["open", "alpha", "--tool", "sublime"]);
    assert_eq!(unknown.status.code(), Some(1));
    assert!(text(&unknown.stderr).contains("Unknown tool 'sublime'."));

    let cli_agent = temp.run(&["open", "alpha", "--tool", "claude"]);
    assert_eq!(cli_agent.status.code(), Some(1));
    assert!(
        text(&cli_agent.stderr)
            .contains("temporarily disabled while CLI-agent opening is reworked")
    );
}

#[test]
fn open_skips_missing_members_in_saved_order_and_reassigns_the_primary() {
    let temp = Temp::new();
    temp.fake_logger("code");
    let first = temp.folder("first");
    let second = temp.folder("second");
    let third = temp.folder("third");
    temp.create("alpha", &[&first, &second, &third], Some("code"));
    fs::remove_dir(&first).unwrap();

    let output = temp.run(&["open", "alpha"]);
    let out = text(&output.stdout);
    let err = text(&output.stderr);
    assert_eq!(
        output.status.code(),
        Some(0),
        "stdout:\n{out}\nstderr:\n{err}"
    );
    assert_eq!(
        err,
        format!(
            "Skipped 'first' ({} is not available).\nUsing 'second' ({}) as the primary for this open.\n",
            path_text(&first),
            path_text(&second)
        )
    );
    assert_eq!(
        fs::read_to_string(temp.workspace("alpha")).unwrap(),
        workspace_bytes(&[("second", &second), ("third", &third)])
    );
    assert!(
        fs::read_to_string(temp.log())
            .unwrap()
            .contains(&format!("CWD:{}\n", path_text(&second)))
    );
}

#[test]
fn open_missing_and_all_missing_fail_without_the_manual_fallback() {
    let temp = Temp::new();
    let missing = temp.run(&["open", "alpha"]);
    assert_eq!(missing.status.code(), Some(1));
    let err = text(&missing.stderr);
    assert!(
        err.contains("Workset 'alpha' is not saved on this machine."),
        "{err}"
    );
    assert!(!err.contains("Open manually:"), "{err}");

    let app = temp.folder("app");
    temp.create("alpha", &[&app], Some("code"));
    fs::remove_dir(&app).unwrap();
    let all = temp.run(&["open", "alpha"]);
    assert_eq!(all.status.code(), Some(1));
    let err = text(&all.stderr);
    assert!(
        err.contains("No member folder of workset 'alpha' exists"),
        "{err}"
    );
    assert!(!err.contains("Open manually:"), "{err}");
    assert!(!temp.workspace("alpha").exists());
}

#[test]
fn open_json_refusal_happens_before_reading_or_writing() {
    let temp = Temp::new();
    let output = temp.run(&["open", "alpha", "--json"]);
    assert_eq!(output.status.code(), Some(1));
    let payload = json(&output);
    assert_eq!(
        payload["status"][0]["code"],
        "workset_open_json_unsupported"
    );
    assert_eq!(payload["status"][0]["target"], "workset.tool");
    assert!(!temp.data_dir().exists());
}

#[test]
fn open_without_saved_tool_is_refused_noninteractively_with_fallback() {
    let temp = Temp::new();
    temp.fake_logger("code");
    let app = temp.folder("app");
    temp.create("alpha", &[&app], None);

    let output = temp.run(&["open", "alpha"]);
    assert_eq!(output.status.code(), Some(1));
    let err = text(&output.stderr);
    assert!(err.contains("Workset 'alpha' has no saved tool."), "{err}");
    assert!(
        err.contains("Fix: openspec workset open alpha --tool <id>"),
        "{err}"
    );
    assert!(err.contains("Open manually:"), "{err}");
    assert!(
        err.contains(&format!(
            "Workspace file: {}",
            path_text(&temp.workspace("alpha"))
        )),
        "{err}"
    );
    assert!(temp.workspace("alpha").exists());
}

#[test]
fn saved_unavailable_tool_fails_with_an_installed_alternative_without_fallback_launch() {
    let temp = Temp::new();
    temp.fake_logger("code");
    fs::create_dir_all(temp.config_dir()).unwrap();
    fs::write(
        temp.config_dir().join("config.json"),
        "{\"openers\":{\"subl\":{\"style\":\"workspace-file\",\"command\":\"subl\",\"label\":\"Sublime\"}}}\n",
    )
    .unwrap();
    let app = temp.folder("app");
    temp.create("alpha", &[&app], Some("subl"));

    let output = temp.run(&["open", "alpha"]);
    assert_eq!(output.status.code(), Some(1));
    let err = text(&output.stderr);
    assert!(err.contains("Sublime ('subl') is not on PATH."), "{err}");
    assert!(
        err.contains("Fix: Install 'subl' or run: openspec workset open alpha --tool code"),
        "{err}"
    );
    assert!(err.contains("Open manually:"), "{err}");
    assert!(!temp.log().exists(), "no fallback launch");
}

#[test]
fn interactive_open_selects_an_available_opener() {
    if !support::script_available() {
        eprintln!("skipping: script(1) unavailable");
        return;
    }
    let temp = Temp::new();
    temp.fake_logger("code");
    let app = temp.folder("app");
    temp.create("alpha", &[&app], None);

    let output = support::Pty::new(env!("CARGO_BIN_EXE_pentapro"))
        .args(["compat", "openspec", "workset", "open", "alpha"])
        .current_dir(temp.project())
        .env("HOME", temp.home())
        .env("OPENSPEC_TELEMETRY", "0")
        .env("OPENSPEC_NO_UPDATE_CHECK", "1")
        .env("OPENSPEC_NO_COMPLETIONS", "1")
        .env("XDG_DATA_HOME", temp.data_base())
        .env("XDG_CONFIG_HOME", temp.root().join("config"))
        .env("PATH", temp.path_env())
        .env("FAKE_LOG", temp.log())
        .env_remove("CI")
        .env_remove("OPEN_SPEC_INTERACTIVE")
        .input("1\n")
        .run();
    let out = support::normalize_pty(&output.stdout);
    assert_eq!(
        output.status.code(),
        Some(0),
        "stdout:\n{out}\nstderr:\n{}",
        support::normalize_pty(&output.stderr)
    );
    assert!(out.contains("Open with:"), "{out}");
    assert!(out.contains("1) VS Code"), "{out}");
    let log = fs::read_to_string(temp.log()).unwrap();
    assert!(log.contains("EXE:"), "{log}");
    assert!(log.contains(&format!("CWD:{}\n", path_text(&app))), "{log}");
}

#[test]
fn child_exit_codes_propagate_without_an_error_banner() {
    let temp = Temp::new();
    temp.write_executable("code", "#!/bin/sh\nexit 7\n");
    let app = temp.folder("app");
    temp.create("alpha", &[&app], Some("code"));

    let output = temp.run(&["open", "alpha"]);
    assert_eq!(output.status.code(), Some(7));
    assert!(text(&output.stderr).is_empty(), "{}", text(&output.stderr));
}

#[test]
fn parent_survives_ctrl_c_and_the_child_receives_the_signal() {
    if !support::script_available() {
        eprintln!("skipping: script(1) unavailable");
        return;
    }
    let temp = Temp::new();
    temp.write_executable(
        "code",
        "#!/bin/sh\ntrap 'echo child-int >> \"$FAKE_LOG\"; exit 130' INT\necho started >> \"$FAKE_LOG\"\nsleep 5\n",
    );
    let app = temp.folder("app");
    temp.create("alpha", &[&app], Some("code"));

    let output = support::Pty::new(env!("CARGO_BIN_EXE_pentapro"))
        .args(["compat", "openspec", "workset", "open", "alpha"])
        .current_dir(temp.project())
        .env("HOME", temp.home())
        .env("OPENSPEC_TELEMETRY", "0")
        .env("OPENSPEC_NO_UPDATE_CHECK", "1")
        .env("OPENSPEC_NO_COMPLETIONS", "1")
        .env("XDG_DATA_HOME", temp.data_base())
        .env("XDG_CONFIG_HOME", temp.root().join("config"))
        .env("PATH", temp.path_env())
        .env("FAKE_LOG", temp.log())
        .env_remove("CI")
        .env_remove("OPEN_SPEC_INTERACTIVE")
        .delayed_input(Duration::from_millis(800), "\u{3}")
        .run();
    assert_eq!(output.status.code(), Some(130));
    let log = fs::read_to_string(temp.log()).unwrap_or_default();
    assert!(log.contains("started"), "{log}");
    assert!(
        log.contains("child-int"),
        "child never trapped SIGINT: {log}"
    );
    assert!(!log.contains("finished"), "{log}");
}
