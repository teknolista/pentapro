//! I19 OpenSpec 2.4.1 editor launch and `config edit` integration tests.
#![cfg(not(windows))]

use serde_json::Value;
use std::{
    env,
    ffi::OsString,
    fs,
    io::{Read, Write},
    os::unix::{
        ffi::OsStringExt,
        fs::{PermissionsExt, symlink},
    },
    path::{Path, PathBuf},
    process::{Command, Output, Stdio},
    sync::atomic::{AtomicUsize, Ordering},
    thread,
    time::{Duration, Instant},
};

static NEXT: AtomicUsize = AtomicUsize::new(0);

const EDIT_HELP: &str = "Usage: pentapro compat openspec config edit [options]\n\nOpen config in $EDITOR\n\nOptions:\n  -h, --help  display help for command\n";
const NO_EDITOR_STDERR: &str = "Error: No editor configured\nSet the EDITOR or VISUAL environment variable to your preferred editor\nExample: export EDITOR=vim\n";
const HINT: &str = "Set EDITOR or VISUAL to an installed editor command, for example: export EDITOR=\"code --wait\"";
const NOTICE: &str = "Note: OpenSpec collects anonymous usage stats. Opt out: OPENSPEC_TELEMETRY=0 or openspec config set telemetry.enabled false";
const DEFAULT_CONFIG: &str = "{\n  \"featureFlags\": {},\n  \"profile\": \"core\"\n}\n";
const HOOK_ENABLED_REMOVE: [&str; 5] = [
    "CI",
    "DO_NOT_TRACK",
    "OPENSPEC_TELEMETRY",
    "OPENSPEC_NO_UPDATE_CHECK",
    "OPENSPEC_NO_COMPLETIONS",
];

const FAKE_EDITOR: &str = r#"#!/bin/sh
log="$I19_EDITOR_LOG"
printf '%s\0' "$@" > "$log.args"
printf '%s' "$PWD" > "$log.cwd"
printf '%s' "${I19_INHERIT-__unset__}" > "$log.inherit"
last=""
for a in "$@"; do last="$a"; done
if [ -n "${I19_EDITOR_WRITE-}" ]; then printf '%s' "$I19_EDITOR_WRITE" > "$last"; fi
if [ -n "${I19_EDITOR_WRITE_FILE-}" ]; then cp "$I19_EDITOR_WRITE_FILE" "$last"; fi
if [ -n "${I19_EDITOR_DELETE-}" ]; then rm -f "$last"; fi
if [ -n "${I19_EDITOR_SIGNAL-}" ]; then kill -s "$I19_EDITOR_SIGNAL" $$; fi
if [ -n "${I19_EDITOR_KILL_PARENT-}" ]; then kill -s "$I19_EDITOR_KILL_PARENT" $PPID; fi
if [ -n "${I19_EDITOR_SLEEP-}" ]; then sleep "$I19_EDITOR_SLEEP"; fi
if [ "${I19_EDITOR_READ_STDIN-}" = 1 ]; then
  IFS= read -r stdin_line
  printf '%s' "$stdin_line" > "$log.stdin"
fi
if [ "${I19_EDITOR_EMIT-}" = 1 ]; then
  printf 'editor-out\n'
  printf 'editor-err\n' >&2
fi
exit "${I19_EDITOR_EXIT:-0}"
"#;

const FAKE_CURL: &str = r#"#!/bin/sh
dir="$I19_FAKE_DIR"
n=0
if [ -f "$dir/curl_count" ]; then n=$(cat "$dir/curl_count"); fi
n=$((n + 1))
printf '%s' "$n" > "$dir/curl_count"
printf '%s\0' "$@" > "$dir/curl_argv_$n"
has_body=0
for a in "$@"; do
  if [ "$a" = "--data-binary" ]; then has_body=1; fi
done
if [ "$has_body" = 1 ]; then cat > "$dir/curl_stdin_$n"; fi
status=200
if [ -f "$dir/curl_status" ]; then IFS= read -r status < "$dir/curl_status"; fi
printf '\n%s' "$status"
"#;

fn write_executable(path: &Path, body: &str) {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).unwrap();
    }
    fs::write(path, body).unwrap();
    fs::set_permissions(path, fs::Permissions::from_mode(0o755)).unwrap();
}

fn system_path() -> String {
    env::var("PATH").unwrap_or_else(|_| "/usr/bin:/bin".to_owned())
}

fn stdout(output: &Output) -> String {
    String::from_utf8_lossy(&output.stdout).into_owned()
}

fn stderr(output: &Output) -> String {
    String::from_utf8_lossy(&output.stderr).into_owned()
}

fn read_nul(path: &Path) -> Vec<String> {
    let bytes = fs::read(path).unwrap_or_default();
    bytes
        .split(|byte| *byte == 0)
        .filter(|part| !part.is_empty())
        .map(|part| String::from_utf8_lossy(part).into_owned())
        .collect()
}

fn wait_with_output_timeout(mut child: std::process::Child, timeout: Duration) -> Output {
    let start = Instant::now();
    loop {
        if let Some(status) = child.try_wait().expect("try_wait") {
            let mut out = Vec::new();
            let mut err = Vec::new();
            if let Some(mut pipe) = child.stdout.take() {
                pipe.read_to_end(&mut out).expect("read stdout");
            }
            if let Some(mut pipe) = child.stderr.take() {
                pipe.read_to_end(&mut err).expect("read stderr");
            }
            return Output {
                status,
                stdout: out,
                stderr: err,
            };
        }
        if start.elapsed() >= timeout {
            let _ = child.kill();
            let _ = child.wait();
            panic!("command timed out after {timeout:?}");
        }
        thread::sleep(Duration::from_millis(10));
    }
}

fn output_with_timeout(mut command: Command, timeout: Duration) -> Output {
    command.stdout(Stdio::piped()).stderr(Stdio::piped());
    let child = command.spawn().expect("spawn command");
    wait_with_output_timeout(child, timeout)
}

struct Temp {
    root: PathBuf,
    home: PathBuf,
    project: PathBuf,
    bin: PathBuf,
    fake_dir: PathBuf,
    config_home: PathBuf,
    editor_log: PathBuf,
}

impl Temp {
    fn new() -> Self {
        Self::with_config_dir("config")
    }

    fn with_config_dir(config_dir: &str) -> Self {
        let root = env::temp_dir().join(format!(
            "pentapro-i19-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(root.join("home")).unwrap();
        fs::create_dir_all(root.join("project")).unwrap();
        fs::create_dir_all(root.join("bin")).unwrap();
        fs::create_dir_all(root.join("fake")).unwrap();
        let root = fs::canonicalize(&root).unwrap();
        let temp = Self {
            home: root.join("home"),
            project: root.join("project"),
            bin: root.join("bin"),
            fake_dir: root.join("fake"),
            config_home: root.join(config_dir),
            editor_log: root.join("editor-log"),
            root,
        };
        write_executable(&temp.editor_path(), FAKE_EDITOR);
        temp
    }

    fn config_path(&self) -> PathBuf {
        self.config_home.join("openspec/config.json")
    }

    fn editor_path(&self) -> PathBuf {
        self.root.join("fake editor").join("editor.sh")
    }

    fn editor_text(&self) -> String {
        self.editor_path().to_string_lossy().into_owned()
    }

    fn fake_path(&self, name: &str) -> PathBuf {
        self.fake_dir.join(name)
    }

    fn with_fake_curl(&self) -> &Self {
        write_executable(&self.bin.join("curl"), FAKE_CURL);
        self
    }

    fn write_config(&self, body: &str) -> PathBuf {
        self.write_config_bytes(body.as_bytes())
    }

    fn write_config_bytes(&self, bytes: &[u8]) -> PathBuf {
        let path = self.config_path();
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(&path, bytes).unwrap();
        path
    }

    fn read_config(&self) -> String {
        fs::read_to_string(self.config_path()).unwrap()
    }

    fn clear_editor_log(&self) {
        for suffix in ["args", "cwd", "inherit", "stdin"] {
            let _ = fs::remove_file(format!("{}.{suffix}", self.editor_log.display()));
        }
    }

    fn editor_args(&self) -> Vec<String> {
        read_nul(Path::new(&format!("{}.args", self.editor_log.display())))
    }

    fn editor_meta(&self, suffix: &str) -> String {
        fs::read_to_string(format!("{}.{suffix}", self.editor_log.display())).unwrap_or_default()
    }

    fn curl_count(&self) -> usize {
        fs::read_to_string(self.fake_path("curl_count"))
            .map(|text| text.trim().parse().unwrap_or(0))
            .unwrap_or(0)
    }

    fn curl_stdin(&self, invocation: usize) -> String {
        fs::read_to_string(self.fake_path(&format!("curl_stdin_{invocation}"))).unwrap_or_default()
    }

    fn command_program(&self, program: &Path, args: &[&str]) -> Command {
        let mut command = Command::new(program);
        command
            .current_dir(&self.project)
            .args(args)
            .env_remove("CI")
            .env_remove("DO_NOT_TRACK")
            .env_remove("EDITOR")
            .env_remove("VISUAL")
            .env_remove("OPENSPEC_TELEMETRY")
            .env_remove("OPENSPEC_NO_UPDATE_CHECK")
            .env_remove("OPENSPEC_NO_COMPLETIONS")
            .env_remove("NODE_ENV")
            .env_remove("OPENSPEC_DOWNLOAD_URL")
            .env_remove("OPENSPEC_RELEASES_URL")
            .env_remove("OPENSPEC_INSTALL_DIR")
            .env_remove("OPENSPEC_INSTALL_NAME")
            .env_remove("OPENSPEC_VERSION")
            .env_remove("OPENSPEC_INSTALLER_URL")
            .env_remove("OPENSPEC_SKILLS_SCOPE")
            .env_remove("SARVAM_HOME")
            .env_remove("FLATPAK_XDG_CONFIG_HOME")
            .env_remove("OPENSPEC_ENABLE_CLI_AGENT_OPENERS")
            .env_remove("OPEN_SPEC_INTERACTIVE")
            .env_remove("http_proxy")
            .env_remove("https_proxy")
            .env_remove("all_proxy")
            .env_remove("no_proxy")
            .env_remove("HTTP_PROXY")
            .env_remove("HTTPS_PROXY")
            .env_remove("ALL_PROXY")
            .env_remove("NO_PROXY")
            .env_remove("SHELL")
            .env_remove("ZDOTDIR")
            .env_remove("ZSH")
            .env_remove("ZSH_CUSTOM")
            .env_remove("PSModulePath")
            .env("HOME", &self.home)
            .env("USERPROFILE", &self.home)
            .env("XDG_CONFIG_HOME", &self.config_home)
            .env("XDG_DATA_HOME", self.home.join("data"))
            .env("XDG_CACHE_HOME", self.home.join("cache"))
            .env("XDG_STATE_HOME", self.home.join("state"))
            .env("APPDATA", self.home.join("AppData/Roaming"))
            .env("LOCALAPPDATA", self.home.join("AppData/Local"))
            .env("NO_COLOR", "1")
            .env("TERM", "dumb")
            .env("I19_FAKE_DIR", &self.fake_dir)
            .env("I19_EDITOR_LOG", &self.editor_log)
            .env("PATH", format!("{}:{}", self.bin.display(), system_path()))
            .env("OPENSPEC_TELEMETRY", "0")
            .env("OPENSPEC_NO_UPDATE_CHECK", "1")
            .env("OPENSPEC_NO_COMPLETIONS", "1");
        command
    }

    fn command(&self, args: &[&str]) -> Command {
        self.command_program(Path::new(env!("CARGO_BIN_EXE_pentapro")), args)
    }

    fn compat_command(&self, args: &[&str]) -> Command {
        let mut all = vec!["compat", "openspec"];
        all.extend_from_slice(args);
        self.command(&all)
    }

    fn compat(&self, args: &[&str]) -> Output {
        self.compat_command(args).output().unwrap()
    }

    fn hooks_command(&self, args: &[&str]) -> Command {
        let mut command = self.compat_command(args);
        for key in HOOK_ENABLED_REMOVE {
            command.env_remove(key);
        }
        command
    }

    fn hooks_compat(&self, args: &[&str], envs: &[(&str, &str)]) -> Output {
        let mut command = self.hooks_command(args);
        for &(key, value) in envs {
            command.env(key, value);
        }
        command.output().unwrap()
    }

    fn shim(&self, args: &[&str]) -> Output {
        self.command_program(Path::new(env!("CARGO_BIN_EXE_openspec")), args)
            .output()
            .unwrap()
    }
}

impl Drop for Temp {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.root);
    }
}

fn parse_config(temp: &Temp) -> Value {
    serde_json::from_str(&temp.read_config()).unwrap()
}

fn last_event_command(temp: &Temp) -> String {
    let count = temp.curl_count();
    assert!(count > 0, "expected a telemetry request");
    let payload: Value = serde_json::from_str(&temp.curl_stdin(count)).unwrap();
    payload["batch"][0]["properties"]["command"]
        .as_str()
        .unwrap()
        .to_owned()
}

fn assert_failure(temp: &Temp, args: &[&str], code: i32, expected_stderr: &str) {
    let out = temp.compat(args);
    assert_eq!(
        out.status.code(),
        Some(code),
        "{args:?}: stdout={:?} stderr={:?}",
        stdout(&out),
        stderr(&out)
    );
    assert!(stdout(&out).is_empty(), "{args:?}: {:?}", stdout(&out));
    assert_eq!(stderr(&out), expected_stderr, "{args:?}");
}

#[test]
fn edit_help_and_group_help_are_exact_and_remove_refusal_text() {
    let t = Temp::new();
    for args in [
        &["config", "edit", "--help"][..],
        &["config", "edit", "-h"][..],
    ] {
        let out = t.compat(args);
        assert_eq!(out.status.code(), Some(0), "{args:?}");
        assert_eq!(stdout(&out), EDIT_HELP, "{args:?}");
        assert!(stderr(&out).is_empty(), "{args:?}: {}", stderr(&out));
    }
    let group = t.compat(&["config", "--help"]);
    assert_eq!(group.status.code(), Some(0));
    let group_out = stdout(&group);
    assert!(
        group_out.contains("  edit             Open config in $EDITOR\n"),
        "{group_out}"
    );
    assert!(!group_out.contains("refused"), "{group_out}");
    assert!(stderr(&group).is_empty());
    assert!(!t.config_path().exists());
}

#[test]
fn parser_and_scope_precedence_matrix_is_exact() {
    let t = Temp::new();

    for args in [
        &["config", "edit", "--bogus", "--help"][..],
        &["config", "edit", "extra", "--help"][..],
        &["config", "edit", "--scope", "project", "--help"][..],
        &["config", "edit", "--scope", "--", "--help"][..],
        &["config", "edit", "--help", "--scope", "project"][..],
        &["config", "edit", "--scope=project", "--help"][..],
        &["config", "--scope", "project", "edit", "--help"][..],
    ] {
        let out = t.compat(args);
        assert_eq!(out.status.code(), Some(0), "{args:?}: {}", stderr(&out));
        assert_eq!(stdout(&out), EDIT_HELP, "{args:?}");
        assert!(stderr(&out).is_empty(), "{args:?}");
    }

    for args in [
        &["config", "edit", "--scope"][..],
        &["config", "edit", "--help", "--scope"][..],
        &["config", "edit", "--bogus", "--scope"][..],
        &["config", "edit", "extra", "--scope"][..],
        &["config", "edit", "--scope=global", "--help", "--scope"][..],
    ] {
        assert_failure(
            &t,
            args,
            1,
            "error: option '--scope <scope>' argument missing\n",
        );
    }

    // Engine adaptation I19-D-04: the oracle prints 2.4.1 for --version/-V and
    // accepts --no-color; Engine treats them as unknown options on config edit.
    for (args, token) in [
        (&["config", "edit", "--hel"][..], "--hel"),
        (&["config", "edit", "--scop"][..], "--scop"),
        (&["config", "edit", "--help="][..], "--help="),
        (&["config", "edit", "-hx"][..], "-hx"),
        (&["config", "edit", "--help=foo"][..], "--help=foo"),
        (&["config", "edit", "--version"][..], "--version"),
        (&["config", "edit", "-V"][..], "-V"),
        (&["config", "edit", "--no-color"][..], "--no-color"),
        (&["config", "edit", "extra", "--bogus"][..], "--bogus"),
        (
            &["config", "edit", "--scope=global", "--bogus"][..],
            "--bogus",
        ),
        (
            &["config", "edit", "--scope", "--", "--bogus"][..],
            "--bogus",
        ),
    ] {
        let out = t.compat(args);
        assert_eq!(out.status.code(), Some(1), "{args:?}");
        assert!(stdout(&out).is_empty(), "{args:?}");
        let expected = format!("error: unknown option '{token}'\n");
        assert_eq!(stderr(&out), expected, "{args:?}");
        assert!(!stderr(&out).contains("Did you mean"), "{args:?}");
    }

    for (args, count) in [
        (&["config", "edit", "extra"][..], 1),
        (&["config", "edit", "a", "b"][..], 2),
        (&["config", "edit", "-"][..], 1),
        (&["config", "edit", "-", "x"][..], 2),
        (&["config", "edit", "--", "a", "b"][..], 2),
        (&["config", "edit", "--", "--help"][..], 1),
    ] {
        let expected = format!(
            "error: too many arguments for 'edit'. Expected 0 arguments but got {count}.\n"
        );
        assert_failure(&t, args, 1, &expected);
    }

    for args in [
        &["config", "--scope", "project", "edit"][..],
        &["config", "edit", "--scope", "project"][..],
        &["config", "edit", "--scope=project"][..],
        &["config", "edit", "--scope", "--"][..],
        &["config", "edit", "--scope", "--help"][..],
        &["config", "edit", "--scope", "global", "--scope", "project"][..],
        &["config", "--scope", "global", "edit", "--scope", "project"][..],
    ] {
        assert_failure(
            &t,
            args,
            1,
            "Error: Project-local config is not yet implemented\n",
        );
    }

    for args in [
        &["config", "edit", "--scope", "global"][..],
        &["config", "--scope", "global", "edit"][..],
        &["config", "edit", "--scope="][..],
        &["config", "edit", "--scope", ""][..],
        &["config", "--scope=", "edit"][..],
        &["config", "--scope", "project", "edit", "--scope", "global"][..],
        &["config", "edit", "--scope", "project", "--scope=global"][..],
    ] {
        assert_failure(&t, args, 1, NO_EDITOR_STDERR);
    }
    assert!(!t.config_path().exists());
}

#[test]
fn parser_help_and_scope_failures_skip_hooks_and_side_effects() {
    let t = Temp::new();
    t.with_fake_curl();
    for (args, expected_code) in [
        (&["config", "edit", "--help"][..], 0),
        (&["config", "edit", "--help", "--scope"][..], 1),
        (&["config", "edit", "--bogus"][..], 1),
        (&["config", "edit", "--version"][..], 1),
        (&["config", "edit", "extra"][..], 1),
        (&["config", "edit", "--scope", "project"][..], 1),
    ] {
        let out = t.hooks_command(args).output().unwrap();
        assert_eq!(out.status.code(), Some(expected_code), "{args:?}");
        let err = stderr(&out);
        assert!(!err.contains(NOTICE), "{args:?}: {err}");
        assert!(!err.contains("Tip:"), "{args:?}: {err}");
        assert!(!t.config_path().exists(), "{args:?} wrote config");
        assert_eq!(t.curl_count(), 0, "{args:?}");
    }
}

#[test]
fn editor_selection_and_no_editor_guidance() {
    let t = Temp::new();
    assert_failure(&t, &["config", "edit"], 1, NO_EDITOR_STDERR);
    assert!(!t.config_path().exists());

    let t = Temp::new();
    let visual = t.editor_text();
    let out = t
        .compat_command(&["config", "edit"])
        .env("EDITOR", "")
        .env("VISUAL", &visual)
        .output()
        .unwrap();
    assert!(out.status.success(), "{}", stderr(&out));
    assert_eq!(
        t.editor_args(),
        vec![t.config_path().to_string_lossy().into_owned()]
    );
    assert_eq!(t.read_config(), DEFAULT_CONFIG);

    let t = Temp::new();
    let editor = t.editor_text();
    let out = t
        .compat_command(&["config", "edit"])
        .env("EDITOR", &editor)
        .env("VISUAL", "/definitely/missing/visual")
        .output()
        .unwrap();
    assert!(out.status.success(), "{}", stderr(&out));
    assert_eq!(
        t.editor_args(),
        vec![t.config_path().to_string_lossy().into_owned()]
    );

    let t = Temp::new();
    let out = t
        .compat_command(&["config", "edit"])
        .env("EDITOR", "")
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(1));
    assert_eq!(stderr(&out), NO_EDITOR_STDERR);
    assert!(!t.config_path().exists());

    let t = Temp::new();
    let out = t
        .compat_command(&["config", "edit"])
        .env("EDITOR", "   ")
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(1));
    assert_eq!(
        stderr(&out),
        "Error: Could not start editor \"   \": the value is blank\n"
    );
    assert_eq!(t.read_config(), DEFAULT_CONFIG);

    let t = Temp::new();
    let out = t
        .compat_command(&["config", "edit"])
        .env_remove("HOME")
        .env_remove("XDG_CONFIG_HOME")
        .env_remove("USERPROFILE")
        .env("EDITOR", "true")
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(1));
    assert_eq!(
        stderr(&out),
        "Error: Could not resolve the global config path (set HOME or XDG_CONFIG_HOME).\n"
    );
    assert!(!t.config_path().exists());
}

#[test]
fn editor_argv_split_absolute_path_and_no_shell_execution() {
    let t = Temp::new();
    let editor_path = t.editor_path();
    let editor = editor_path.to_string_lossy().into_owned();
    let config_path = t.config_path().to_string_lossy().into_owned();
    let escaped = editor.replace(' ', "\\ ");
    let marker = t.root.join("shell-marker");
    let marker_text = marker.to_string_lossy().into_owned();

    let cases: Vec<(String, Vec<String>)> = vec![
        (
            format!("\"{editor}\" --wait"),
            vec!["--wait".to_owned(), config_path.clone()],
        ),
        (
            format!("'{editor}' -w"),
            vec!["-w".to_owned(), config_path.clone()],
        ),
        (
            format!("{escaped} -w"),
            vec!["-w".to_owned(), config_path.clone()],
        ),
        (editor.clone(), vec![config_path.clone()]),
        (
            format!("\"{editor}\" --wait ; touch {marker_text} && | $HOME `id`"),
            vec![
                "--wait".to_owned(),
                ";".to_owned(),
                "touch".to_owned(),
                marker_text.clone(),
                "&&".to_owned(),
                "|".to_owned(),
                "$HOME".to_owned(),
                "`id`".to_owned(),
                config_path.clone(),
            ],
        ),
    ];

    for (editor_value, expected_args) in cases {
        t.clear_editor_log();
        let out = t
            .compat_command(&["config", "edit"])
            .env("EDITOR", &editor_value)
            .output()
            .unwrap();
        assert!(
            out.status.success(),
            "EDITOR={editor_value:?}: {}",
            stderr(&out)
        );
        assert!(stdout(&out).is_empty(), "EDITOR={editor_value:?}");
        assert!(stderr(&out).is_empty(), "EDITOR={editor_value:?}");
        assert_eq!(t.editor_args(), expected_args, "EDITOR={editor_value:?}");
        assert!(!marker.exists(), "shell evaluated EDITOR={editor_value:?}");
    }
    assert_eq!(t.read_config(), DEFAULT_CONFIG);
}

#[test]
fn config_path_with_spaces_is_one_argument_and_stdio_env_cwd_are_inherited() {
    let t = Temp::with_config_dir("config home");
    let editor = t.editor_text();
    let out = t
        .compat_command(&["config", "edit"])
        .env("EDITOR", &editor)
        .env("I19_INHERIT", "marker-value")
        .env("I19_EDITOR_EMIT", "1")
        .output()
        .unwrap();
    assert!(out.status.success(), "{}", stderr(&out));
    assert_eq!(stdout(&out), "editor-out\n");
    assert_eq!(stderr(&out), "editor-err\n");
    let config_path = t.config_path().to_string_lossy().into_owned();
    assert!(config_path.contains(' '), "{config_path}");
    assert_eq!(t.editor_args(), vec![config_path]);
    assert_eq!(
        t.editor_meta("cwd"),
        t.project.to_string_lossy().into_owned()
    );
    assert_eq!(t.editor_meta("inherit"), "marker-value");
    assert_eq!(t.read_config(), DEFAULT_CONFIG);
    #[cfg(unix)]
    {
        let mode = fs::metadata(t.config_path()).unwrap().permissions().mode() & 0o777;
        assert_eq!(mode, 0o600);
    }
}

#[test]
fn missing_program_non_executable_empty_program_and_split_errors() {
    let t = Temp::new();
    let out = t
        .compat_command(&["config", "edit"])
        .env("EDITOR", "definitely-missing-editor --wait")
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(1));
    assert!(stdout(&out).is_empty());
    let err = stderr(&out);
    let lines: Vec<&str> = err.lines().collect();
    assert_eq!(lines.len(), 2, "{err}");
    assert!(
        lines[0]
            .starts_with("Error: Could not start editor \"definitely-missing-editor --wait\": "),
        "{err}"
    );
    assert!(
        lines[0].len()
            > "Error: Could not start editor \"definitely-missing-editor --wait\": ".len()
    );
    assert_eq!(lines[1], HINT);
    assert_eq!(t.read_config(), DEFAULT_CONFIG);

    let t = Temp::new();
    let nonexec = t.root.join("not-executable");
    fs::write(&nonexec, "#!/bin/sh\nexit 0\n").unwrap();
    fs::set_permissions(&nonexec, fs::Permissions::from_mode(0o644)).unwrap();
    let out = t
        .compat_command(&["config", "edit"])
        .env("EDITOR", nonexec.as_os_str())
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(1));
    let err = stderr(&out);
    assert!(
        err.starts_with(&format!(
            "Error: Could not start editor \"{}\": ",
            nonexec.display()
        )),
        "{err}"
    );
    assert!(!err.contains(HINT), "{err}");
    assert_eq!(t.read_config(), DEFAULT_CONFIG);

    let t = Temp::new();
    let directory = t.root.join("editor-directory");
    fs::create_dir(&directory).unwrap();
    let out = t
        .compat_command(&["config", "edit"])
        .env("EDITOR", directory.as_os_str())
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(1));
    let err = stderr(&out);
    assert!(
        err.starts_with(&format!(
            "Error: Could not start editor \"{}\": ",
            directory.display()
        )),
        "{err}"
    );
    assert!(!err.contains(HINT), "{err}");
    assert_eq!(t.read_config(), DEFAULT_CONFIG);

    let t = Temp::new();
    let out = t
        .compat_command(&["config", "edit"])
        .env("EDITOR", "\"\"")
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(1));
    let err = stderr(&out);
    assert!(
        err.starts_with("Error: Could not start editor \"\"\"\": "),
        "{err}"
    );
    assert!(!err.contains(HINT), "{err}");
    assert_eq!(t.read_config(), DEFAULT_CONFIG);

    let t = Temp::new();
    let out = t
        .compat_command(&["config", "edit"])
        .env("EDITOR", "\"code --wait")
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(1));
    assert_eq!(
        stderr(&out),
        "Error: Could not start editor \"\"code --wait\": the value has an unterminated quote\n"
    );
    assert_eq!(t.read_config(), DEFAULT_CONFIG);

    let t = Temp::new();
    let out = t
        .compat_command(&["config", "edit"])
        .env("EDITOR", "")
        .env("VISUAL", "   ")
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(1));
    assert_eq!(
        stderr(&out),
        "Error: Could not start editor \"   \": the value is blank\n"
    );
}

#[test]
fn lossy_non_utf8_editor_and_visual_values() {
    let t = Temp::new();
    let raw_editor = OsString::from_vec(b"missing-\xff-editor".to_vec());
    let out = t
        .compat_command(&["config", "edit"])
        .env("EDITOR", raw_editor)
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(1));
    let err = stderr(&out);
    let expected_raw = "missing-\u{FFFD}-editor";
    assert!(
        err.starts_with(&format!(
            "Error: Could not start editor \"{expected_raw}\": "
        )),
        "{err}"
    );
    assert!(err.contains(HINT), "{err}");
    assert_eq!(t.read_config(), DEFAULT_CONFIG);

    let t = Temp::new();
    let raw_visual = OsString::from_vec(b"visual-\xfe-editor".to_vec());
    let out = t
        .compat_command(&["config", "edit"])
        .env("EDITOR", "")
        .env("VISUAL", raw_visual)
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(1));
    let err = stderr(&out);
    let expected_raw = "visual-\u{FFFD}-editor";
    assert!(
        err.starts_with(&format!(
            "Error: Could not start editor \"{expected_raw}\": "
        )),
        "{err}"
    );
    assert!(err.contains(HINT), "{err}");
    assert_eq!(t.read_config(), DEFAULT_CONFIG);
}

#[test]
fn editor_exit_and_signal_failures_do_not_validate_and_parent_handoff_survives() {
    let t = Temp::new();
    let editor = t.editor_text();
    let out = t
        .compat_command(&["config", "edit"])
        .env("EDITOR", &editor)
        .env("I19_EDITOR_WRITE", "{ not json")
        .env("I19_EDITOR_EXIT", "3")
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(1));
    assert!(stdout(&out).is_empty());
    assert_eq!(
        stderr(&out),
        format!("Error: Editor \"{editor}\" exited with code 3\n")
    );
    assert!(!stderr(&out).contains("Invalid JSON"));
    assert_eq!(t.read_config(), "{ not json");

    for signal in ["TERM", "KILL"] {
        let t = Temp::new();
        let editor = t.editor_text();
        let out = t
            .compat_command(&["config", "edit"])
            .env("EDITOR", &editor)
            .env("I19_EDITOR_SIGNAL", signal)
            .output()
            .unwrap();
        assert_eq!(out.status.code(), Some(1), "{signal}");
        assert!(stdout(&out).is_empty(), "{signal}");
        assert_eq!(
            stderr(&out),
            format!("Error: Editor \"{editor}\" was terminated by SIG{signal}\n")
        );
        assert_eq!(t.read_config(), DEFAULT_CONFIG);
    }

    let t = Temp::new();
    let editor = t.editor_text();
    let out = t
        .compat_command(&["config", "edit"])
        .env("EDITOR", &editor)
        .env("I19_EDITOR_KILL_PARENT", "TERM")
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(0), "{}", stderr(&out));
    assert!(stdout(&out).is_empty());
    assert!(stderr(&out).is_empty());
    assert_eq!(t.read_config(), DEFAULT_CONFIG);
    assert_eq!(
        t.editor_args(),
        vec![t.config_path().to_string_lossy().into_owned()]
    );
}

#[test]
fn default_creation_existing_preservation_and_broken_symlink() {
    let t = Temp::new();
    let editor = t.editor_text();
    let out = t
        .compat_command(&["config", "edit"])
        .env("EDITOR", &editor)
        .output()
        .unwrap();
    assert!(out.status.success());
    assert!(stdout(&out).is_empty());
    assert!(stderr(&out).is_empty());
    assert_eq!(t.read_config(), DEFAULT_CONFIG);
    assert_eq!(
        t.editor_args(),
        vec![t.config_path().to_string_lossy().into_owned()]
    );
    #[cfg(unix)]
    {
        let mode = fs::metadata(t.config_path()).unwrap().permissions().mode() & 0o777;
        assert_eq!(mode, 0o600);
    }
    assert!(!t.read_config().contains("delivery"));

    let t = Temp::new();
    let editor = t.editor_text();
    let custom = "{\n    \"profile\": \"custom\",\n    \"unknown\": {\"x\": 1}\n}\n";
    let path = t.write_config(custom);
    let out = t
        .compat_command(&["config", "edit"])
        .env("EDITOR", &editor)
        .output()
        .unwrap();
    assert!(out.status.success());
    assert!(stdout(&out).is_empty());
    assert!(stderr(&out).is_empty());
    assert_eq!(fs::read_to_string(&path).unwrap(), custom);
    assert_eq!(t.editor_args(), vec![path.to_string_lossy().into_owned()]);

    let t = Temp::new();
    let editor = t.editor_text();
    let target = t.root.join("target-config.json");
    let target_body = "{\"profile\":\"custom\"}\n";
    fs::write(&target, target_body).unwrap();
    fs::create_dir_all(t.config_path().parent().unwrap()).unwrap();
    symlink(&target, t.config_path()).unwrap();
    let out = t
        .compat_command(&["config", "edit"])
        .env("EDITOR", &editor)
        .output()
        .unwrap();
    assert!(out.status.success(), "{}", stderr(&out));
    assert!(stderr(&out).is_empty());
    assert!(
        fs::symlink_metadata(t.config_path())
            .unwrap()
            .file_type()
            .is_symlink()
    );
    assert_eq!(fs::read_link(t.config_path()).unwrap(), target);
    assert_eq!(fs::read_to_string(&target).unwrap(), target_body);

    let t = Temp::new();
    let editor = t.editor_text();
    let target = t.root.join("absent-target.json");
    fs::create_dir_all(t.config_path().parent().unwrap()).unwrap();
    symlink(&target, t.config_path()).unwrap();
    let out = t
        .compat_command(&["config", "edit"])
        .env("EDITOR", &editor)
        .output()
        .unwrap();
    assert!(out.status.success(), "{}", stderr(&out));
    assert!(stderr(&out).is_empty());
    let metadata = fs::symlink_metadata(t.config_path()).unwrap();
    assert!(!metadata.file_type().is_symlink());
    assert!(metadata.is_file());
    assert_eq!(t.read_config(), DEFAULT_CONFIG);
    assert!(
        !target.exists(),
        "broken symlink target must stay untouched"
    );
}

#[test]
fn config_creation_failures_report_engine_errors_without_spawn() {
    let t = Temp::new();
    let editor = t.editor_text();
    fs::create_dir_all(&t.config_home).unwrap();
    let parent = t.config_path().parent().unwrap().to_path_buf();
    fs::write(&parent, "not a directory").unwrap();
    let out = t
        .compat_command(&["config", "edit"])
        .env("EDITOR", &editor)
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(1));
    assert!(stdout(&out).is_empty());
    let err = stderr(&out);
    assert!(
        err.starts_with(&format!("Error: Could not create {} (", parent.display())),
        "{err}"
    );
    assert_eq!(err.lines().count(), 1, "{err}");
    assert!(!t.editor_log.with_extension("args").exists());

    // Root bypasses directory permissions; the parent-is-file case above is
    // unconditional, while this read-only permission check runs for non-root.
    if unsafe { libc::geteuid() } != 0 {
        let t = Temp::new();
        let editor = t.editor_text();
        let parent = t.config_path().parent().unwrap().to_path_buf();
        fs::create_dir_all(&parent).unwrap();
        fs::set_permissions(&parent, fs::Permissions::from_mode(0o500)).unwrap();
        let out = t
            .compat_command(&["config", "edit"])
            .env("EDITOR", &editor)
            .output()
            .unwrap();
        fs::set_permissions(&parent, fs::Permissions::from_mode(0o700)).unwrap();
        assert_eq!(out.status.code(), Some(1));
        assert!(stdout(&out).is_empty());
        let err = stderr(&out);
        assert!(
            err.starts_with(&format!(
                "Error: Could not write {} (",
                t.config_path().display()
            )),
            "{err}"
        );
        assert_eq!(err.lines().count(), 1, "{err}");
        assert!(!t.editor_log.with_extension("args").exists());
    }
}

#[test]
fn post_edit_read_classification_and_byte_preservation() {
    let t = Temp::new();
    let editor = t.editor_text();
    let out = t
        .compat_command(&["config", "edit"])
        .env("EDITOR", &editor)
        .env("I19_EDITOR_DELETE", "1")
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(1));
    assert_eq!(
        stderr(&out),
        format!(
            "Error: Config file not found at {}\n",
            t.config_path().display()
        )
    );
    assert!(!t.config_path().exists());

    let t = Temp::new();
    let editor = t.editor_text();
    let path = t.config_path();
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    assert!(
        Command::new("mkfifo")
            .arg(&path)
            .status()
            .unwrap()
            .success()
    );
    let mut command = t.compat_command(&["config", "edit"]);
    command.env("EDITOR", &editor);
    let out = output_with_timeout(command, Duration::from_secs(5));
    assert_eq!(out.status.code(), Some(1));
    assert_eq!(
        stderr(&out),
        format!(
            "Error: Unable to validate configuration - {} is not a regular file\n",
            path.display()
        )
    );

    if unsafe { libc::geteuid() } != 0 {
        let t = Temp::new();
        let editor = t.editor_text();
        let path = t.write_config("{\"profile\":\"core\"}\n");
        fs::set_permissions(&path, fs::Permissions::from_mode(0o000)).unwrap();
        let out = t
            .compat_command(&["config", "edit"])
            .env("EDITOR", &editor)
            .output()
            .unwrap();
        fs::set_permissions(&path, fs::Permissions::from_mode(0o600)).unwrap();
        assert_eq!(out.status.code(), Some(1));
        let err = stderr(&out);
        assert!(
            err.starts_with("Error: Unable to validate configuration - "),
            "{err}"
        );
        assert!(!err.contains("is not a regular file"), "{err}");
        assert_eq!(err.lines().count(), 1, "{err}");
    }

    let t = Temp::new();
    let editor = t.editor_text();
    let invalid = t.write_config("{ not json");
    let out = t
        .compat_command(&["config", "edit"])
        .env("EDITOR", &editor)
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(1));
    let err = stderr(&out);
    let mut lines = err.lines();
    let expected_first = format!("Error: Invalid JSON in {}", invalid.display());
    assert_eq!(lines.next(), Some(expected_first.as_str()));
    assert!(lines.next().is_some_and(|line| !line.is_empty()), "{err}");
    assert_eq!(fs::read(&invalid).unwrap(), b"{ not json");
    assert_eq!(
        t.editor_args(),
        vec![invalid.to_string_lossy().into_owned()]
    );

    let t = Temp::new();
    let editor = t.editor_text();
    let invalid_utf8 = t.write_config_bytes(&[b'{', 0xFF, b'}']);
    let out = t
        .compat_command(&["config", "edit"])
        .env("EDITOR", &editor)
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(1));
    let err = stderr(&out);
    let mut lines = err.lines();
    let expected_first = format!("Error: Invalid JSON in {}", invalid_utf8.display());
    assert_eq!(lines.next(), Some(expected_first.as_str()));
    let detail = lines.next().unwrap_or_default();
    assert!(detail.to_ascii_lowercase().contains("utf-8"), "{err}");
    assert_eq!(fs::read(&invalid_utf8).unwrap(), vec![b'{', 0xFF, b'}']);

    let t = Temp::new();
    let editor = t.editor_text();
    let non_object = t.write_config("null");
    let out = t
        .compat_command(&["config", "edit"])
        .env("EDITOR", &editor)
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(1));
    assert_eq!(
        stderr(&out),
        "Error: Invalid configuration - : Invalid input: expected object, received null\n"
    );
    assert_eq!(fs::read_to_string(&non_object).unwrap(), "null");
    assert_eq!(
        t.editor_args(),
        vec![non_object.to_string_lossy().into_owned()]
    );

    let t = Temp::new();
    let editor = t.editor_text();
    let directory = t.config_path();
    fs::create_dir_all(&directory).unwrap();
    let marker = directory.join("keep");
    fs::write(&marker, "inside").unwrap();
    let out = t
        .compat_command(&["config", "edit"])
        .env("EDITOR", &editor)
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(1));
    assert_eq!(
        stderr(&out),
        format!(
            "Error: Unable to validate configuration - {} is not a regular file\n",
            directory.display()
        )
    );
    assert!(directory.is_dir());
    assert_eq!(fs::read_to_string(&marker).unwrap(), "inside");
    assert_eq!(
        t.editor_args(),
        vec![directory.to_string_lossy().into_owned()]
    );

    let t = Temp::new();
    let editor = t.editor_text();
    let duplicate = t.write_config(r#"{"profile":"core","profile":"custom"}"#);
    let out = t
        .compat_command(&["config", "edit"])
        .env("EDITOR", &editor)
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(1));
    let err = stderr(&out);
    let mut lines = err.lines();
    let expected_first = format!("Error: Invalid JSON in {}", duplicate.display());
    assert_eq!(lines.next(), Some(expected_first.as_str()));
    assert!(lines.next().is_some_and(|line| !line.is_empty()), "{err}");
    assert_eq!(
        fs::read_to_string(&duplicate).unwrap(),
        r#"{"profile":"core","profile":"custom"}"#
    );

    for body in [
        "{}\n",
        "{\n  \"unknown\": {\"x\": 1},\n  \"telemetry\": {\"enabled\": false, \"extra\": [1]},\n  \"featureFlags\": {\"a\": true}\n}\n",
    ] {
        let t = Temp::new();
        let editor = t.editor_text();
        let path = t.write_config(body);
        let out = t
            .compat_command(&["config", "edit"])
            .env("EDITOR", &editor)
            .output()
            .unwrap();
        assert!(out.status.success(), "{body}: {}", stderr(&out));
        assert!(stdout(&out).is_empty(), "{body}");
        assert!(stderr(&out).is_empty(), "{body}: {}", stderr(&out));
        assert_eq!(fs::read_to_string(&path).unwrap(), body);
    }

    let t = Temp::new();
    let editor = t.editor_text();
    let written = "{\n  \"profile\" : \"custom\",\n  \"future\": {\"keep\": true}\n}\n";
    let out = t
        .compat_command(&["config", "edit"])
        .env("EDITOR", &editor)
        .env("I19_EDITOR_WRITE", written)
        .output()
        .unwrap();
    assert!(out.status.success(), "{}", stderr(&out));
    assert!(stdout(&out).is_empty());
    assert!(stderr(&out).is_empty());
    assert_eq!(t.read_config(), written);
}

#[test]
fn editor_written_invalid_json_utf8_and_escaped_surrogate_are_invalid_json() {
    let t = Temp::new();
    let editor = t.editor_text();
    let path = t.write_config("{}\n");
    let out = t
        .compat_command(&["config", "edit"])
        .env("EDITOR", &editor)
        .env("I19_EDITOR_WRITE", "{ not json")
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(1));
    let err = stderr(&out);
    let mut lines = err.lines();
    let expected_first = format!("Error: Invalid JSON in {}", path.display());
    assert_eq!(lines.next(), Some(expected_first.as_str()));
    assert!(lines.next().is_some_and(|line| !line.is_empty()), "{err}");
    assert_eq!(fs::read(&path).unwrap(), b"{ not json");

    let t = Temp::new();
    let editor = t.editor_text();
    let source = t.root.join("invalid-utf8-source");
    let invalid_bytes = [b'{', 0xFF, b'}'];
    fs::write(&source, invalid_bytes).unwrap();
    let path = t.write_config("{}\n");
    let out = t
        .compat_command(&["config", "edit"])
        .env("EDITOR", &editor)
        .env("I19_EDITOR_WRITE_FILE", &source)
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(1));
    let err = stderr(&out);
    let mut lines = err.lines();
    let expected_first = format!("Error: Invalid JSON in {}", path.display());
    assert_eq!(lines.next(), Some(expected_first.as_str()));
    let detail = lines.next().unwrap_or_default();
    assert!(detail.to_ascii_lowercase().contains("utf-8"), "{err}");
    assert_eq!(fs::read(&path).unwrap(), invalid_bytes);

    for body in [r#"{"unknown":"\ud800"}"#, r#"{"profile":"\ud800"}"#] {
        let t = Temp::new();
        let editor = t.editor_text();
        let path = t.write_config(body);
        let out = t
            .compat_command(&["config", "edit"])
            .env("EDITOR", &editor)
            .output()
            .unwrap();
        assert_eq!(out.status.code(), Some(1), "{body}");
        let err = stderr(&out);
        let mut lines = err.lines();
        let expected_first = format!("Error: Invalid JSON in {}", path.display());
        assert_eq!(lines.next(), Some(expected_first.as_str()), "{body}");
        assert!(
            lines.next().is_some_and(|line| !line.is_empty()),
            "{body}: {err}"
        );
        assert_eq!(fs::read_to_string(&path).unwrap(), body);
    }
}

#[test]
fn editor_inherits_stdin() {
    let t = Temp::new();
    t.write_config("{}\n");
    let editor = t.editor_text();
    let mut command = t.compat_command(&["config", "edit"]);
    command
        .env("EDITOR", &editor)
        .env("I19_EDITOR_READ_STDIN", "1")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    let mut child = command.spawn().expect("spawn config edit");
    {
        let mut stdin = child.stdin.take().expect("child stdin");
        stdin.write_all(b"inherited-stdin-line\n").unwrap();
        stdin.flush().unwrap();
    }
    let out = wait_with_output_timeout(child, Duration::from_secs(5));
    assert!(out.status.success(), "{}", stderr(&out));
    assert!(stdout(&out).is_empty());
    assert!(stderr(&out).is_empty());
    assert_eq!(t.editor_meta("stdin"), "inherited-stdin-line");
    assert_eq!(t.read_config(), "{}\n");
}

#[test]
fn validation_schema_messages_and_shared_config_set() {
    let t = Temp::new();
    let editor = t.editor_text();
    let invalid_cases: &[(&str, &str)] = &[
        ("null", ": Invalid input: expected object, received null"),
        ("[]", ": Invalid input: expected object, received array"),
        (
            "\"text\"",
            ": Invalid input: expected object, received string",
        ),
        ("42", ": Invalid input: expected object, received number"),
        ("true", ": Invalid input: expected object, received boolean"),
        (
            r#"{"featureFlags":null}"#,
            "featureFlags: Invalid input: expected record, received null",
        ),
        (
            r#"{"featureFlags":[]}"#,
            "featureFlags: Invalid input: expected record, received array",
        ),
        (
            r#"{"featureFlags":{"b":1,"2":2,"a":3,"1":4}}"#,
            "featureFlags.1: Invalid input: expected boolean, received number; \
             featureFlags.2: Invalid input: expected boolean, received number; \
             featureFlags.b: Invalid input: expected boolean, received number; \
             featureFlags.a: Invalid input: expected boolean, received number",
        ),
        (
            r#"{"profile":null,"delivery":null,"skillsScope":null}"#,
            "profile: Invalid option: expected one of \"core\"|\"custom\"; \
             delivery: Invalid option: expected one of \"both\"|\"skills\"|\"commands\"; \
             skillsScope: Invalid option: expected one of \"global\"|\"project\"",
        ),
        (
            r#"{"workflows":null}"#,
            "workflows: Invalid input: expected array, received null",
        ),
        (
            r#"{"workflows":"x"}"#,
            "workflows: Invalid input: expected array, received string",
        ),
        (
            r#"{"workflows":["ok",1,null]}"#,
            "workflows.1: Invalid input: expected string, received number; \
             workflows.2: Invalid input: expected string, received null",
        ),
        (
            r#"{"defaultStore":null}"#,
            "defaultStore: Invalid input: expected string, received null",
        ),
        (
            r#"{"defaultStore":false}"#,
            "defaultStore: Invalid input: expected string, received boolean",
        ),
        (
            r#"{"telemetry":[]}"#,
            "telemetry: Invalid input: expected object, received array",
        ),
        (
            r#"{"telemetry":{"enabled":null,"x":1}}"#,
            "telemetry.enabled: Invalid input: expected boolean, received null",
        ),
        (
            r#"{"completionTipSeen":null,"standaloneTipSeen":null}"#,
            "completionTipSeen: Invalid input: expected boolean, received null; \
             standaloneTipSeen: Invalid input: expected boolean, received null",
        ),
        (
            r#"{"completionTipSeen":"yes","standaloneTipSeen":1}"#,
            "completionTipSeen: Invalid input: expected boolean, received string; \
             standaloneTipSeen: Invalid input: expected boolean, received number",
        ),
        (
            r#"{"skillsScope":"x","standaloneTipSeen":1,"completionTipSeen":1,"telemetry":1,"defaultStore":1,"workflows":1,"featureFlags":false,"delivery":true,"profile":1}"#,
            "featureFlags: Invalid input: expected record, received boolean; \
             profile: Invalid option: expected one of \"core\"|\"custom\"; \
             delivery: Invalid option: expected one of \"both\"|\"skills\"|\"commands\"; \
             workflows: Invalid input: expected array, received number; \
             defaultStore: Invalid input: expected string, received number; \
             telemetry: Invalid input: expected object, received number; \
             completionTipSeen: Invalid input: expected boolean, received number; \
             standaloneTipSeen: Invalid input: expected boolean, received number; \
             skillsScope: Invalid option: expected one of \"global\"|\"project\"",
        ),
    ];
    for (body, issues) in invalid_cases {
        t.write_config(body);
        let out = t
            .compat_command(&["config", "edit"])
            .env("EDITOR", &editor)
            .output()
            .unwrap();
        assert_eq!(out.status.code(), Some(1), "{body}");
        assert!(stdout(&out).is_empty(), "{body}");
        assert_eq!(
            stderr(&out),
            format!("Error: Invalid configuration - {issues}\n"),
            "{body}"
        );
    }
    for body in [
        "{}",
        r#"{"future":{"nested":true}}"#,
        r#"{"featureFlags":{"a":true},"profile":"custom","delivery":"both","workflows":["x"],"defaultStore":"s","telemetry":{"enabled":false,"unknown":[1],"anonymousId":3},"completionTipSeen":true,"standaloneTipSeen":false,"skillsScope":"project"}"#,
    ] {
        t.write_config(body);
        let out = t
            .compat_command(&["config", "edit"])
            .env("EDITOR", &editor)
            .output()
            .unwrap();
        assert!(out.status.success(), "{body}: {}", stderr(&out));
        assert!(stdout(&out).is_empty(), "{body}");
        assert!(stderr(&out).is_empty(), "{body}");
    }

    let shared_cases: &[(&[&str], &str)] = &[
        (
            &["config", "set", "profile", "nope"],
            "profile: Invalid option: expected one of \"core\"|\"custom\"",
        ),
        (
            &["config", "set", "delivery", "nope"],
            "delivery: Invalid option: expected one of \"both\"|\"skills\"|\"commands\"",
        ),
        (
            &["config", "set", "skillsScope", "nope"],
            "skillsScope: Invalid option: expected one of \"global\"|\"project\"",
        ),
        (
            &["config", "set", "telemetry.enabled", "nope"],
            "telemetry.enabled: Invalid input: expected boolean, received string",
        ),
        (
            &["config", "set", "featureFlags.alpha", "bar", "--string"],
            "featureFlags.alpha: Invalid input: expected boolean, received string",
        ),
    ];
    let t = Temp::new();
    for (args, issues) in shared_cases {
        assert_failure(
            &t,
            args,
            1,
            &format!("Error: Invalid configuration - {issues}\n"),
        );
        assert!(!t.config_path().exists(), "{args:?}");
    }
    let out = t.compat(&["config", "set", "defaultStore", "team"]);
    assert!(out.status.success(), "{}", stderr(&out));
    assert_eq!(stdout(&out), "Set defaultStore = \"team\"\n");
    assert_eq!(
        t.read_config(),
        "{\n  \"featureFlags\": {},\n  \"profile\": \"core\",\n  \"defaultStore\": \"team\"\n}\n"
    );
}

#[test]
fn feature_flags_proto_key_validation_matches_zod_and_shared_config_set() {
    let t = Temp::new();
    let editor = t.editor_text();
    let valid = t.write_config("{\"featureFlags\":{\"__proto__\":1}}\n");
    let out = t
        .compat_command(&["config", "edit"])
        .env("EDITOR", &editor)
        .output()
        .unwrap();
    assert!(out.status.success(), "{}", stderr(&out));
    assert!(stdout(&out).is_empty());
    assert!(stderr(&out).is_empty());
    assert_eq!(
        fs::read_to_string(&valid).unwrap(),
        "{\"featureFlags\":{\"__proto__\":1}}\n"
    );

    for (body, issues) in [
        (
            r#"{"featureFlags":{"__proto__":null,"a":1}}"#,
            "featureFlags.a: Invalid input: expected boolean, received number",
        ),
        (
            r#"{"featureFlags":{"__proto__":1,"constructor":2,"prototype":3}}"#,
            "featureFlags.constructor: Invalid input: expected boolean, received number; \
             featureFlags.prototype: Invalid input: expected boolean, received number",
        ),
        (
            r#"{"featureFlags":{"__proto__":1,"b":2,"1":3}}"#,
            "featureFlags.1: Invalid input: expected boolean, received number; \
             featureFlags.b: Invalid input: expected boolean, received number",
        ),
    ] {
        let path = t.write_config(body);
        let out = t
            .compat_command(&["config", "edit"])
            .env("EDITOR", &editor)
            .output()
            .unwrap();
        assert_eq!(out.status.code(), Some(1), "{body}");
        assert_eq!(
            stderr(&out),
            format!("Error: Invalid configuration - {issues}\n"),
            "{body}"
        );
        assert_eq!(fs::read_to_string(&path).unwrap(), body);
    }

    let t = Temp::new();
    t.write_config("{\"featureFlags\":{\"__proto__\":1}}\n");
    let out = t.compat(&["config", "set", "defaultStore", "team"]);
    assert!(out.status.success(), "{}", stderr(&out));
    assert_eq!(stdout(&out), "Set defaultStore = \"team\"\n");
    assert_eq!(
        t.read_config(),
        "{\n  \"featureFlags\": {\n    \"__proto__\": 1\n  },\n  \"profile\": \"core\",\n  \"defaultStore\": \"team\"\n}\n"
    );
}

#[test]
fn hook_enabled_config_edit_runs_accepted_hooks_once() {
    let t = Temp::new();
    t.with_fake_curl();
    let out = t.hooks_compat(&["config", "edit"], &[]);
    assert_eq!(out.status.code(), Some(1));
    assert!(stdout(&out).is_empty());
    assert_eq!(stderr(&out), format!("{NOTICE}\n{NO_EDITOR_STDERR}"));
    let config = parse_config(&t);
    assert_eq!(config["telemetry"]["noticeSeen"], true);
    assert!(config["telemetry"]["anonymousId"].is_string());
    assert_eq!(t.curl_count(), 1);
    assert_eq!(last_event_command(&t), "config:edit");
    let payload: Value = serde_json::from_str(&t.curl_stdin(1)).unwrap();
    let properties = payload["batch"][0]["properties"].as_object().unwrap();
    assert!(!properties.contains_key("args"), "{properties:?}");
    assert!(!properties.contains_key("path"), "{properties:?}");
    assert!(!properties.contains_key("paths"), "{properties:?}");
    assert!(
        !t.curl_stdin(1)
            .contains(&t.config_path().display().to_string()),
        "tracking payload must not include the config path"
    );

    let t = Temp::new();
    t.with_fake_curl();
    let editor = t.editor_text();
    let out = t.hooks_compat(&["config", "edit"], &[("EDITOR", editor.as_str())]);
    assert!(out.status.success(), "{}", stderr(&out));
    assert!(stdout(&out).is_empty());
    assert_eq!(stderr(&out), format!("{NOTICE}\n"));
    let config = parse_config(&t);
    assert_eq!(config["telemetry"]["noticeSeen"], true);
    assert!(config.get("featureFlags").is_none(), "{config}");
    assert!(config.get("profile").is_none(), "{config}");
    assert_eq!(t.curl_count(), 1);
    assert_eq!(last_event_command(&t), "config:edit");

    let t = Temp::new();
    t.with_fake_curl();
    for (args, expected_code) in [
        (&["config", "edit", "--help"][..], 0),
        (&["config", "edit", "--help", "--scope"][..], 1),
        (&["config", "edit", "--bogus"][..], 1),
        (&["config", "edit", "--version"][..], 1),
        (&["config", "edit", "extra"][..], 1),
        (&["config", "edit", "--scope", "project"][..], 1),
    ] {
        let out = t.hooks_command(args).output().unwrap();
        assert_eq!(out.status.code(), Some(expected_code), "{args:?}");
        let err = stderr(&out);
        assert!(!err.contains(NOTICE), "{args:?}: {err}");
        assert!(!err.contains("Tip:"), "{args:?}: {err}");
        assert!(!t.config_path().exists(), "{args:?} wrote config");
        assert_eq!(t.curl_count(), 0, "{args:?}");
    }
}

#[test]
fn shim_forwards_config_edit_help_and_no_editor() {
    let t = Temp::new();
    let shim = t.shim(&["config", "edit", "--help"]);
    let direct = t.compat(&["config", "edit", "--help"]);
    assert_eq!(shim.status.code(), direct.status.code());
    assert_eq!(shim.stdout, direct.stdout);
    assert_eq!(shim.stderr, direct.stderr);
    assert_eq!(stdout(&shim), EDIT_HELP);

    let shim = t.shim(&["config", "edit"]);
    let direct = t.compat(&["config", "edit"]);
    assert_eq!(shim.status.code(), direct.status.code());
    assert_eq!(shim.stdout, direct.stdout);
    assert_eq!(shim.stderr, direct.stderr);
    assert_eq!(stderr(&shim), NO_EDITOR_STDERR);
    assert!(!t.config_path().exists());
}
