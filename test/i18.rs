//! I18 OpenSpec 2.4.1 network administration and telemetry integration tests.
#![cfg(not(windows))]
#![allow(clippy::too_many_arguments)]

#[path = "support/mod.rs"]
mod support;

use serde_json::Value;
use std::{
    env, fs,
    os::unix::fs::PermissionsExt,
    path::{Path, PathBuf},
    process::{Command, Output},
    sync::atomic::{AtomicUsize, Ordering},
    time::{Duration, Instant},
};

static NEXT: AtomicUsize = AtomicUsize::new(0);

const NOTICE: &str = "Note: OpenSpec collects anonymous usage stats. Opt out: OPENSPEC_TELEMETRY=0 or openspec config set telemetry.enabled false";
const COMPLETION_TIP: &str = "Tip: Run 'openspec completion install' for shell completions";
const STANDALONE_TIP: &str = "Tip: OpenSpec also comes as a standalone app that runs without Node.js. To switch, run 'openspec install'.";
const POSTHOG_KEY: &str = "phc_Hthu8YvaIJ9QaFKyTG4TbVwkbd5ktcAFzVTKeMmoW2g";
const REPRO_PROMPT: &str = "_Not provided — filed with `openspec feedback`. If this is a bug, please add the shortest steps that reproduce it from a fresh project._";
const POSIX_RUNNER: &str = "f=$(mktemp) || exit 1; { curl -fsSL \"$1\" -o \"$f\" 2>/dev/null || wget -q -O \"$f\" \"$1\"; } && sh \"$f\"; s=$?; rm -f \"$f\"; exit $s";

const CURL_SCRIPT: &str = r#"#!/bin/sh
dir="$I18_FAKE_DIR"
n=0
if [ -f "$dir/curl_count" ]; then n=$(cat "$dir/curl_count"); fi
n=$((n + 1))
printf '%s' "$n" > "$dir/curl_count"
printf '%s\0' "$@" > "$dir/curl_argv_$n"
url=""
for a in "$@"; do url="$a"; done
printf '%s\n' "$url" >> "$dir/curl_urls"
printf '%s\0' "${http_proxy-__unset__}" "${https_proxy-__unset__}" "${all_proxy-__unset__}" "${no_proxy-__unset__}" "${HTTP_PROXY-__unset__}" "${HTTPS_PROXY-__unset__}" "${ALL_PROXY-__unset__}" "${NO_PROXY-__unset__}" > "$dir/curl_proxy_$n"
has_body=0
for a in "$@"; do
  if [ "$a" = "--data-binary" ]; then has_body=1; fi
done
if [ "$has_body" = 1 ]; then
  cat > "$dir/curl_stdin_$n"
fi
if [ -f "$dir/curl_sleep" ]; then
  exec sleep 5
fi
if [ -f "$dir/curl_stderr_huge" ]; then
  dd if=/dev/zero bs=1024 count=128 2>/dev/null | tr '\0' x >&2
fi
if [ -f "$dir/curl_fail" ]; then
  exit 7
fi
body="$dir/other_body"
status_file="$dir/other_status"
default_status=200
case "$url" in
  *releases.atom*)
    body="$dir/atom_body"
    status_file="$dir/atom_status"
    default_status=200
    ;;
  */download/v*/SHA256SUMS)
    ver="${url#*/download/v}"
    ver="${ver%%/*}"
    body="$dir/probe_${ver}_body"
    status_file="$dir/probe_${ver}_status"
    default_status=404
    ;;
esac
if [ -f "$body" ]; then cat "$body"; fi
status=$default_status
if [ -f "$status_file" ]; then IFS= read -r status < "$status_file"; fi
printf '\n%s' "$status"
"#;

const SH_SCRIPT: &str = r#"#!/bin/sh
dir="$I18_FAKE_DIR"
n=0
if [ -f "$dir/sh_count" ]; then n=$(cat "$dir/sh_count"); fi
n=$((n + 1))
printf '%s' "$n" > "$dir/sh_count"
printf '%s\0' "$@" > "$dir/sh_argv_$n"
printf '%s\0' "${OPENSPEC_INSTALL_DIR-__unset__}" "${OPENSPEC_INSTALL_NAME-__unset__}" "${OPENSPEC_VERSION-__unset__}" "${OPENSPEC_INSTALLER_URL-__unset__}" "${I18_INHERIT-__unset__}" > "$dir/sh_env_$n"
if [ -f "$dir/sh_stdout" ]; then cat "$dir/sh_stdout"; fi
if [ -f "$dir/sh_stderr" ]; then cat "$dir/sh_stderr" >&2; fi
if [ -f "$dir/sh_create" ]; then
  mkdir -p "$OPENSPEC_INSTALL_DIR"
  : > "$OPENSPEC_INSTALL_DIR/$OPENSPEC_INSTALL_NAME"
  if [ ! -f "$dir/sh_no_chmod" ]; then chmod +x "$OPENSPEC_INSTALL_DIR/$OPENSPEC_INSTALL_NAME"; fi
fi
if [ -f "$dir/sh_exit" ]; then
  code=$(cat "$dir/sh_exit")
  exit "$code"
fi
exit 0
"#;

const WHICH_SCRIPT: &str = r#"#!/bin/sh
dir="$I18_FAKE_DIR"
n=0
if [ -f "$dir/which_count" ]; then n=$(cat "$dir/which_count"); fi
n=$((n + 1))
printf '%s' "$n" > "$dir/which_count"
printf '%s\0' "$@" > "$dir/which_argv_$n"
if [ -f "$dir/which_ok" ]; then exit 0; fi
exit 1
"#;

const GH_SCRIPT: &str = r#"#!/bin/sh
dir="$I18_FAKE_DIR"
case "${1-}" in
  auth)
    n=0
    if [ -f "$dir/gh_auth_count" ]; then n=$(cat "$dir/gh_auth_count"); fi
    n=$((n + 1))
    printf '%s' "$n" > "$dir/gh_auth_count"
    printf '%s\0' "$@" > "$dir/gh_auth_argv_$n"
    if [ -f "$dir/gh_auth_exit" ]; then
      code=$(cat "$dir/gh_auth_exit")
      exit "$code"
    fi
    exit 0
    ;;
  issue)
    n=0
    if [ -f "$dir/gh_issue_count" ]; then n=$(cat "$dir/gh_issue_count"); fi
    n=$((n + 1))
    printf '%s' "$n" > "$dir/gh_issue_count"
    printf '%s\0' "$@" > "$dir/gh_issue_argv_$n"
    has_label=0
    for a in "$@"; do
      if [ "$a" = "--label" ]; then has_label=1; fi
    done
    prefix="gh_nolabel"
    if [ "$has_label" = 1 ]; then prefix="gh_label"; fi
    sp="$dir/${prefix}_stdout"
    ep="$dir/${prefix}_stderr"
    xp="$dir/${prefix}_exit"
    if [ -f "$sp" ]; then cat "$sp"; fi
    if [ -f "$ep" ]; then cat "$ep" >&2; fi
    if [ -f "$xp" ]; then
      code=$(cat "$xp")
      exit "$code"
    fi
    exit 0
    ;;
esac
exit 1
"#;

fn write_executable(path: &Path, body: &str) {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).unwrap();
    }
    fs::write(path, body).unwrap();
    fs::set_permissions(path, fs::Permissions::from_mode(0o755)).unwrap();
}

/// Prepare a private executable for the copied-Engine tests. Prefer a hard
/// link (same inode, no writable copy racing parallel child forks) and fall
/// back to a copy on cross-device/unsupported filesystems while preserving the
/// source executable permissions.
fn link_or_copy_test_executable(source: &Path, destination: &Path) {
    if let Some(parent) = destination.parent() {
        fs::create_dir_all(parent).unwrap();
    }
    if fs::hard_link(source, destination).is_ok() {
        return;
    }
    fs::copy(source, destination).unwrap();
    let permissions = fs::metadata(source).unwrap().permissions();
    fs::set_permissions(destination, permissions).unwrap();
}

/// Retry a subprocess spawn if another parallel test's child fork briefly
/// inherited a writable file descriptor to a copied test executable (ETXTBSY).
fn output_with_exec_busy_retry(command: &mut Command) -> Output {
    let started = Instant::now();
    let mut delay = Duration::from_millis(10);
    loop {
        match command.output() {
            Ok(output) => return output,
            Err(error)
                if error.kind() == std::io::ErrorKind::ExecutableFileBusy
                    && started.elapsed() < Duration::from_secs(2) =>
            {
                std::thread::sleep(delay);
                delay = (delay * 2).min(Duration::from_millis(25));
            }
            Err(error) => panic!("failed to execute test binary: {error}"),
        }
    }
}

fn read_count(path: &Path) -> usize {
    fs::read_to_string(path)
        .map(|text| text.trim().parse().unwrap_or(0))
        .unwrap_or(0)
}

fn read_nul(path: &Path) -> Vec<String> {
    let bytes = fs::read(path).unwrap_or_default();
    bytes
        .split(|byte| *byte == 0)
        .filter(|part| !part.is_empty())
        .map(|part| String::from_utf8_lossy(part).into_owned())
        .collect()
}

fn json(output: &Output) -> Value {
    serde_json::from_slice(&output.stdout).unwrap_or_else(|error| {
        panic!(
            "invalid JSON ({error}): stdout={:?} stderr={:?}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        )
    })
}

fn stdout(output: &Output) -> String {
    String::from_utf8_lossy(&output.stdout).into_owned()
}

fn stderr(output: &Output) -> String {
    String::from_utf8_lossy(&output.stderr).into_owned()
}

fn system_path() -> String {
    env::var("PATH").unwrap_or_else(|_| "/usr/bin:/bin".to_owned())
}

struct Temp {
    root: PathBuf,
    home: PathBuf,
    project: PathBuf,
    bin: PathBuf,
    empty_bin: PathBuf,
    fake_dir: PathBuf,
}

impl Temp {
    fn new() -> Self {
        let root = env::temp_dir().join(format!(
            "pentapro-i18-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(root.join("home")).unwrap();
        fs::create_dir_all(root.join("project")).unwrap();
        fs::create_dir_all(root.join("bin")).unwrap();
        fs::create_dir_all(root.join("empty-bin")).unwrap();
        fs::create_dir_all(root.join("fake")).unwrap();
        let root = fs::canonicalize(&root).unwrap();
        let home = root.join("home");
        let project = root.join("project");
        let bin = root.join("bin");
        let empty_bin = root.join("empty-bin");
        let fake_dir = root.join("fake");
        Self {
            root,
            home,
            project,
            bin,
            empty_bin,
            fake_dir,
        }
    }

    fn config_home(&self) -> PathBuf {
        self.home.join("config")
    }

    fn config_path(&self) -> PathBuf {
        self.config_home().join("openspec/config.json")
    }

    fn legacy_config_path(&self) -> PathBuf {
        self.home.join(".config/openspec/config.json")
    }

    fn write_config(&self, body: &str) -> PathBuf {
        let path = self.config_path();
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(&path, body).unwrap();
        path
    }

    fn write_legacy_config(&self, body: &str) -> PathBuf {
        let path = self.legacy_config_path();
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(&path, body).unwrap();
        path
    }

    fn read_config(&self) -> String {
        fs::read_to_string(self.config_path()).unwrap()
    }

    fn fake_path(&self, name: &str) -> PathBuf {
        self.fake_dir.join(name)
    }

    fn set_fake(&self, name: &str, body: &str) {
        fs::write(self.fake_path(name), body).unwrap();
    }

    fn clear_fake(&self, name: &str) {
        let _ = fs::remove_file(self.fake_path(name));
    }

    fn with_fake_curl(&self) -> &Self {
        write_executable(&self.bin.join("curl"), CURL_SCRIPT);
        self
    }

    fn with_fake_sh(&self) -> &Self {
        write_executable(&self.bin.join("sh"), SH_SCRIPT);
        self
    }

    fn with_fake_which(&self) -> &Self {
        write_executable(&self.bin.join("which"), WHICH_SCRIPT);
        self
    }

    fn with_fake_gh(&self) -> &Self {
        write_executable(&self.bin.join("gh"), GH_SCRIPT);
        self
    }

    fn set_atom(&self, body: &str, status: u16) {
        self.set_fake("atom_body", body);
        self.set_fake("atom_status", &status.to_string());
    }

    fn set_probe(&self, version: &str, status: u16) {
        self.set_fake(&format!("probe_{version}_body"), "");
        self.set_fake(&format!("probe_{version}_status"), &status.to_string());
    }

    fn curl_count(&self) -> usize {
        read_count(&self.fake_path("curl_count"))
    }

    fn curl_urls(&self) -> Vec<String> {
        fs::read_to_string(self.fake_path("curl_urls"))
            .map(|text| text.lines().map(str::to_owned).collect())
            .unwrap_or_default()
    }

    fn curl_argv(&self, invocation: usize) -> Vec<String> {
        read_nul(&self.fake_path(&format!("curl_argv_{invocation}")))
    }

    fn curl_stdin(&self, invocation: usize) -> String {
        fs::read_to_string(self.fake_path(&format!("curl_stdin_{invocation}"))).unwrap_or_default()
    }

    fn curl_proxy(&self, invocation: usize) -> Vec<String> {
        read_nul(&self.fake_path(&format!("curl_proxy_{invocation}")))
    }

    fn sh_count(&self) -> usize {
        read_count(&self.fake_path("sh_count"))
    }

    fn sh_argv(&self, invocation: usize) -> Vec<String> {
        read_nul(&self.fake_path(&format!("sh_argv_{invocation}")))
    }

    fn sh_env(&self, invocation: usize) -> Vec<String> {
        read_nul(&self.fake_path(&format!("sh_env_{invocation}")))
    }

    fn which_count(&self) -> usize {
        read_count(&self.fake_path("which_count"))
    }

    fn which_argv(&self, invocation: usize) -> Vec<String> {
        read_nul(&self.fake_path(&format!("which_argv_{invocation}")))
    }

    fn gh_auth_count(&self) -> usize {
        read_count(&self.fake_path("gh_auth_count"))
    }

    fn gh_auth_argv(&self, invocation: usize) -> Vec<String> {
        read_nul(&self.fake_path(&format!("gh_auth_argv_{invocation}")))
    }

    fn gh_issue_count(&self) -> usize {
        read_count(&self.fake_path("gh_issue_count"))
    }

    fn gh_issue_argv(&self, invocation: usize) -> Vec<String> {
        read_nul(&self.fake_path(&format!("gh_issue_argv_{invocation}")))
    }

    fn command(&self, args: &[&str], envs: &[(&str, &str)], removes: &[&str]) -> Command {
        self.command_program(
            Path::new(env!("CARGO_BIN_EXE_pentapro")),
            args,
            envs,
            removes,
        )
    }

    fn command_program(
        &self,
        program: &Path,
        args: &[&str],
        envs: &[(&str, &str)],
        removes: &[&str],
    ) -> Command {
        let mut command = Command::new(program);
        command
            .current_dir(&self.project)
            .args(args)
            .env_remove("CI")
            .env_remove("DO_NOT_TRACK")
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
            .env("XDG_CONFIG_HOME", self.config_home())
            .env("XDG_DATA_HOME", self.home.join("data"))
            .env("XDG_CACHE_HOME", self.home.join("cache"))
            .env("XDG_STATE_HOME", self.home.join("state"))
            .env("APPDATA", self.home.join("AppData/Roaming"))
            .env("LOCALAPPDATA", self.home.join("AppData/Local"))
            .env("NO_COLOR", "1")
            .env("TERM", "dumb")
            .env("I18_FAKE_DIR", &self.fake_dir)
            .env("PATH", format!("{}:{}", self.bin.display(), system_path()))
            .env("OPENSPEC_TELEMETRY", "0")
            .env("OPENSPEC_NO_UPDATE_CHECK", "1")
            .env("OPENSPEC_NO_COMPLETIONS", "1");
        for key in removes {
            command.env_remove(key);
        }
        for (key, value) in envs {
            command.env(key, value);
        }
        command
    }

    fn run_env(&self, args: &[&str], envs: &[(&str, &str)], removes: &[&str]) -> Output {
        self.command(args, envs, removes).output().unwrap()
    }

    fn run(&self, args: &[&str]) -> Output {
        self.run_env(args, &[], &[])
    }

    fn compat(&self, args: &[&str]) -> Output {
        let mut all = vec!["compat", "openspec"];
        all.extend_from_slice(args);
        self.run(&all)
    }

    fn compat_env(&self, args: &[&str], envs: &[(&str, &str)], removes: &[&str]) -> Output {
        let mut all = vec!["compat", "openspec"];
        all.extend_from_slice(args);
        self.run_env(&all, envs, removes)
    }

    fn pty(&self, args: &[&str], envs: &[(&str, &str)], removes: &[&str], input: &str) -> Output {
        let mut builder = support::Pty::new(env!("CARGO_BIN_EXE_pentapro"))
            .args(
                args.iter()
                    .map(|value| (*value).to_owned())
                    .collect::<Vec<_>>(),
            )
            .current_dir(&self.project)
            .env_remove("ZDOTDIR")
            .env_remove("ZSH")
            .env_remove("ZSH_CUSTOM")
            .env_remove("SARVAM_HOME")
            .env_remove("FLATPAK_XDG_CONFIG_HOME")
            .env_remove("OPENSPEC_SKILLS_SCOPE")
            .env_remove("OPENSPEC_ENABLE_CLI_AGENT_OPENERS")
            .env("CI", "")
            .env("DO_NOT_TRACK", "")
            .env("OPENSPEC_TELEMETRY", "0")
            .env("OPENSPEC_NO_UPDATE_CHECK", "1")
            .env("OPENSPEC_NO_COMPLETIONS", "1")
            .env("NODE_ENV", "")
            .env("OPENSPEC_DOWNLOAD_URL", "")
            .env("OPENSPEC_RELEASES_URL", "")
            .env("OPENSPEC_INSTALL_DIR", "")
            .env("OPENSPEC_INSTALL_NAME", "")
            .env("OPENSPEC_VERSION", "")
            .env("OPENSPEC_INSTALLER_URL", "")
            .env("OPEN_SPEC_INTERACTIVE", "")
            .env("SHELL", "")
            .env("PSModulePath", "")
            .env("HOME", &self.home)
            .env("USERPROFILE", &self.home)
            .env("XDG_CONFIG_HOME", self.config_home())
            .env("XDG_DATA_HOME", self.home.join("data"))
            .env("XDG_CACHE_HOME", self.home.join("cache"))
            .env("XDG_STATE_HOME", self.home.join("state"))
            .env("APPDATA", self.home.join("AppData/Roaming"))
            .env("LOCALAPPDATA", self.home.join("AppData/Local"))
            .env("NO_COLOR", "1")
            .env("TERM", "dumb")
            .env("I18_FAKE_DIR", &self.fake_dir)
            .env("PATH", format!("{}:{}", self.bin.display(), system_path()));
        for key in removes {
            builder = builder.env_remove(*key);
        }
        for &(key, value) in envs {
            builder = builder.env(key, value);
        }
        builder.input(input).run()
    }

    fn snapshot_project(&self) -> Vec<(PathBuf, Vec<u8>)> {
        fn visit(dir: &Path, out: &mut Vec<(PathBuf, Vec<u8>)>) {
            let Ok(entries) = fs::read_dir(dir) else {
                return;
            };
            let mut paths: Vec<_> = entries.flatten().map(|entry| entry.path()).collect();
            paths.sort();
            for path in paths {
                if path.is_dir() {
                    visit(&path, out);
                } else if let Ok(bytes) = fs::read(&path) {
                    out.push((path, bytes));
                }
            }
        }
        let mut out = Vec::new();
        visit(&self.project, &mut out);
        out
    }
}

impl Drop for Temp {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.root);
    }
}

fn config_file(temp: &Temp, body: &str) -> PathBuf {
    temp.write_config(body)
}

fn parse_config(temp: &Temp) -> Value {
    serde_json::from_str(&temp.read_config()).unwrap()
}

fn assert_uuid_v4(value: &str) {
    let bytes = value.as_bytes();
    assert_eq!(bytes.len(), 36, "{value}");
    for (index, byte) in bytes.iter().enumerate() {
        match index {
            8 | 13 | 18 | 23 => assert_eq!(*byte, b'-', "{value}"),
            14 => assert_eq!(*byte, b'4', "{value}"),
            19 => assert!(*byte == b'8' || *byte == b'9' || *byte == b'a' || *byte == b'b'),
            _ => assert!(byte.is_ascii_hexdigit(), "{value}"),
        }
    }
}

fn iso_timestamp(value: &str) -> bool {
    let bytes = value.as_bytes();
    if bytes.len() != 24
        || !value.ends_with('Z')
        || bytes[4] != b'-'
        || bytes[7] != b'-'
        || bytes[10] != b'T'
        || bytes[13] != b':'
        || bytes[16] != b':'
        || bytes[19] != b'.'
    {
        return false;
    }
    for index in [0, 1, 2, 3, 5, 6, 8, 9, 11, 12, 14, 15, 17, 18, 20, 21, 22] {
        if !bytes[index].is_ascii_digit() {
            return false;
        }
    }
    true
}

fn extract_feedback_parts(text: &str) -> (String, String, String, String) {
    let title = text
        .split_once("Title: ")
        .and_then(|(_, rest)| rest.split_once('\n'))
        .map(|(value, _)| value.to_owned())
        .unwrap_or_default();
    let body = text
        .split_once("Body:\n")
        .and_then(|(_, rest)| rest.split_once("\n--- END FEEDBACK ---"))
        .map(|(value, _)| value.to_owned())
        .unwrap_or_default();
    let url = text
        .split_once("Please submit your feedback manually:\n")
        .and_then(|(_, rest)| rest.lines().next())
        .map(str::to_owned)
        .unwrap_or_default();
    (title, body, url, text.to_owned())
}

// ===================== I18-R1: telemetry =====================

#[test]
fn telemetry_opt_out_values_and_ci_disable_notice_config_identity_and_network() {
    for (key, value) in [
        ("OPENSPEC_TELEMETRY", "0"),
        ("OPENSPEC_TELEMETRY", "false"),
        ("OPENSPEC_TELEMETRY", ""),
        ("OPENSPEC_TELEMETRY", "anything"),
        ("DO_NOT_TRACK", "1"),
        ("DO_NOT_TRACK", "on"),
        ("DO_NOT_TRACK", " TRUE "),
        ("CI", "1"),
        ("CI", "true"),
        ("CI", "anything"),
    ] {
        let t = Temp::new();
        t.with_fake_curl();
        let out = t.compat_env(
            &["version"],
            &[(key, value)],
            &[
                "CI",
                "DO_NOT_TRACK",
                "OPENSPEC_TELEMETRY",
                "OPENSPEC_NO_UPDATE_CHECK",
                "OPENSPEC_NO_COMPLETIONS",
            ],
        );
        assert!(out.status.success(), "{key}={value:?}: {}", stderr(&out));
        assert!(
            !stderr(&out).contains(NOTICE),
            "{key}={value:?}: {}",
            stderr(&out)
        );
        assert!(stderr(&out).is_empty(), "{key}={value:?}: {}", stderr(&out));
        assert_eq!(t.curl_count(), 0, "{key}={value:?}");
        assert!(!t.config_path().exists(), "{key}={value:?} wrote config");
    }
}

#[test]
fn telemetry_on_values_allow_notice_config_identity_and_network() {
    for value in ["1", "true", "yes", "on", " YES ", "On"] {
        let t = Temp::new();
        t.with_fake_curl();
        let out = t.compat_env(
            &["version"],
            &[
                ("OPENSPEC_TELEMETRY", value),
                ("DO_NOT_TRACK", "off"),
                ("CI", "0"),
            ],
            &[
                "CI",
                "DO_NOT_TRACK",
                "OPENSPEC_TELEMETRY",
                "OPENSPEC_NO_UPDATE_CHECK",
                "OPENSPEC_NO_COMPLETIONS",
            ],
        );
        assert!(out.status.success(), "{value}: {}", stderr(&out));
        assert!(
            stderr(&out).contains(NOTICE),
            "value {value:?}: {}",
            stderr(&out)
        );
        let config = parse_config(&t);
        assert_eq!(config["telemetry"]["noticeSeen"], true, "{value}");
        assert_eq!(t.curl_count(), 1, "{value}");
    }
}

#[test]
fn telemetry_off_values_for_do_not_track_and_ci_are_not_opt_outs() {
    for (key, value) in [
        ("DO_NOT_TRACK", "0"),
        ("DO_NOT_TRACK", "false"),
        ("DO_NOT_TRACK", ""),
        ("CI", "0"),
        ("CI", "false"),
        ("CI", ""),
        ("CI", "off"),
    ] {
        let t = Temp::new();
        t.with_fake_curl();
        let out = t.compat_env(
            &["version"],
            &[(key, value)],
            &[
                "CI",
                "DO_NOT_TRACK",
                "OPENSPEC_TELEMETRY",
                "OPENSPEC_NO_UPDATE_CHECK",
                "OPENSPEC_NO_COMPLETIONS",
            ],
        );
        assert!(out.status.success(), "{key}={value:?}: {}", stderr(&out));
        assert!(
            stderr(&out).contains(NOTICE),
            "{key}={value:?} should be enabled: {}",
            stderr(&out)
        );
        assert_eq!(t.curl_count(), 1, "{key}={value:?}");
    }
}

#[test]
fn telemetry_config_false_opt_out_wins_and_does_not_rewrite() {
    let t = Temp::new();
    t.with_fake_curl();
    let body = "{\n  \"profile\": \"core\",\n  \"telemetry\": {\n    \"enabled\": false\n  }\n}\n";
    let path = config_file(&t, body);
    let out = t.compat_env(
        &["version"],
        &[],
        &[
            "CI",
            "DO_NOT_TRACK",
            "OPENSPEC_TELEMETRY",
            "OPENSPEC_NO_UPDATE_CHECK",
            "OPENSPEC_NO_COMPLETIONS",
        ],
    );
    assert!(out.status.success());
    assert!(stderr(&out).is_empty(), "{}", stderr(&out));
    assert_eq!(fs::read_to_string(&path).unwrap(), body);
    assert_eq!(t.curl_count(), 0);
}

#[test]
fn telemetry_invalid_and_non_object_config_disable_silently_without_overwriting() {
    for (body, expect_warning) in [
        ("{ not json", true),
        ("[]", false),
        ("\"text\"", false),
        ("null", false),
        ("5", false),
    ] {
        let t = Temp::new();
        t.with_fake_curl();
        let path = config_file(&t, body);
        let out = t.compat_env(
            &["version"],
            &[],
            &[
                "CI",
                "DO_NOT_TRACK",
                "OPENSPEC_TELEMETRY",
                "OPENSPEC_NO_UPDATE_CHECK",
                "OPENSPEC_NO_COMPLETIONS",
            ],
        );
        assert!(out.status.success(), "{body}");
        assert!(!stderr(&out).contains(NOTICE), "{body}: {}", stderr(&out));
        let err = stderr(&out);
        let warning = format!(
            "Warning: Invalid JSON in {}, using defaults",
            path.display()
        );
        if expect_warning {
            assert_eq!(
                err.matches("Warning: Invalid JSON").count(),
                1,
                "{body}: {err}"
            );
            assert!(err.contains(&warning), "{body}: {err}");
        } else {
            assert!(!err.contains("Warning: Invalid JSON"), "{body}: {err}");
            assert!(err.is_empty(), "{body}: {err}");
        }
        assert_eq!(fs::read_to_string(&path).unwrap(), body);
        assert_eq!(t.curl_count(), 0);
    }
}

#[test]
fn telemetry_unreadable_directory_config_disables_silently() {
    let t = Temp::new();
    t.with_fake_curl();
    let path = t.config_path();
    fs::create_dir_all(&path).unwrap();
    let out = t.compat_env(
        &["version"],
        &[],
        &[
            "CI",
            "DO_NOT_TRACK",
            "OPENSPEC_TELEMETRY",
            "OPENSPEC_NO_UPDATE_CHECK",
            "OPENSPEC_NO_COMPLETIONS",
        ],
    );
    assert!(out.status.success());
    assert!(stderr(&out).is_empty(), "{}", stderr(&out));
    assert!(path.is_dir());
    assert_eq!(t.curl_count(), 0);
}

#[test]
fn telemetry_first_run_notice_identity_payload_and_ordered_config() {
    let t = Temp::new();
    t.with_fake_curl();
    let path = config_file(
        &t,
        "{\n  \"zeta\": 1,\n  \"telemetry\": {\n    \"keep\": \"x\"\n  },\n  \"alpha\": 2\n}\n",
    );
    let out = t.compat_env(
        &["version"],
        &[
            ("OPENSPEC_TELEMETRY", "1"),
            ("DO_NOT_TRACK", ""),
            ("CI", "0"),
        ],
        &[
            "CI",
            "DO_NOT_TRACK",
            "OPENSPEC_TELEMETRY",
            "OPENSPEC_NO_UPDATE_CHECK",
            "OPENSPEC_NO_COMPLETIONS",
        ],
    );
    assert!(out.status.success());
    assert_eq!(stdout(&out), "OpenSpec 2.4.1 (standalone)\n");
    assert_eq!(stderr(&out), format!("{NOTICE}\n"));
    assert_eq!(t.curl_count(), 1);
    let config_text = fs::read_to_string(&path).unwrap();
    let config: Value = serde_json::from_str(&config_text).unwrap();
    let telemetry = config["telemetry"].as_object().unwrap();
    let id = telemetry["anonymousId"].as_str().unwrap().to_owned();
    assert_uuid_v4(&id);
    assert_eq!(telemetry["noticeSeen"], true);
    assert_eq!(telemetry["keep"], "x");
    assert!(
        config_text.find("\"zeta\"").unwrap() < config_text.find("\"telemetry\"").unwrap()
            && config_text.find("\"telemetry\"").unwrap() < config_text.find("\"alpha\"").unwrap(),
        "{config_text}"
    );
    let keep_at = config_text.find("\"keep\"").unwrap();
    let notice_at = config_text.find("\"noticeSeen\"").unwrap();
    let anonymous_at = config_text.find("\"anonymousId\"").unwrap();
    assert!(
        keep_at < notice_at && notice_at < anonymous_at,
        "{config_text}"
    );
    assert_eq!(
        fs::metadata(&path).unwrap().permissions().mode() & 0o777,
        0o600
    );

    let argv = t.curl_argv(1);
    assert_eq!(argv[0], "--disable");
    assert!(argv.contains(&"--request".to_owned()));
    assert!(argv.contains(&"POST".to_owned()));
    assert!(argv.contains(&"content-type: application/json".to_owned()));
    assert!(argv.windows(2).any(|pair| pair == ["--data-binary", "@-"]));
    assert!(argv.contains(&"https://edge.openspec.dev/batch/".to_owned()));
    assert!(argv.windows(2).any(|pair| pair == ["--max-time", "1.000"]));
    assert!(!argv.iter().any(|arg| arg == "-k"));
    assert_eq!(
        t.curl_proxy(1),
        vec!["__unset__"; 8],
        "proxy env vars must be removed from curl"
    );

    let payload: Value = serde_json::from_str(&t.curl_stdin(1)).unwrap();
    assert_eq!(payload["api_key"], POSTHOG_KEY);
    let batch = payload["batch"].as_array().unwrap();
    assert_eq!(batch.len(), 1);
    let event = &batch[0];
    assert_eq!(event["type"], "capture");
    assert_eq!(event["event"], "command_executed");
    assert_eq!(event["distinct_id"], id);
    let properties = event["properties"].as_object().unwrap();
    assert_eq!(properties["command"], "version");
    assert_eq!(properties["version"], "2.4.1");
    assert_eq!(properties["surface"], "cli");
    assert!(properties["$ip"].is_null());
    assert_eq!(properties.len(), 4);
    let timestamp = event["timestamp"].as_str().unwrap();
    assert!(iso_timestamp(timestamp), "{timestamp}");
    let payload_keys: Vec<_> = payload.as_object().unwrap().keys().cloned().collect();
    assert_eq!(payload_keys.len(), 2);
    assert!(payload["api_key"].is_string());
}

#[test]
fn telemetry_notice_is_once_and_uuid_is_reused() {
    let t = Temp::new();
    t.with_fake_curl();
    let first = t.compat_env(
        &["version"],
        &[],
        &[
            "CI",
            "DO_NOT_TRACK",
            "OPENSPEC_TELEMETRY",
            "OPENSPEC_NO_UPDATE_CHECK",
            "OPENSPEC_NO_COMPLETIONS",
        ],
    );
    assert!(first.status.success());
    assert!(stderr(&first).contains(NOTICE));
    let config = parse_config(&t);
    let id = config["telemetry"]["anonymousId"]
        .as_str()
        .unwrap()
        .to_owned();
    assert_uuid_v4(&id);

    let second = t.compat_env(
        &["version"],
        &[],
        &[
            "CI",
            "DO_NOT_TRACK",
            "OPENSPEC_TELEMETRY",
            "OPENSPEC_NO_UPDATE_CHECK",
            "OPENSPEC_NO_COMPLETIONS",
        ],
    );
    assert!(second.status.success());
    assert!(stderr(&second).is_empty(), "{}", stderr(&second));
    assert_eq!(t.curl_count(), 2);
    let config = parse_config(&t);
    assert_eq!(config["telemetry"]["anonymousId"], id);
    for invocation in [1, 2] {
        let payload: Value = serde_json::from_str(&t.curl_stdin(invocation)).unwrap();
        assert_eq!(payload["batch"][0]["distinct_id"], id);
    }
}

#[test]
fn telemetry_json_run_defers_notice_without_consuming_or_tracking() {
    let t = Temp::new();
    t.with_fake_curl();
    let json_run = t.compat_env(
        &["version", "--json"],
        &[],
        &[
            "CI",
            "DO_NOT_TRACK",
            "OPENSPEC_TELEMETRY",
            "OPENSPEC_NO_UPDATE_CHECK",
            "OPENSPEC_NO_COMPLETIONS",
        ],
    );
    assert!(json_run.status.success());
    let _value = json(&json_run);
    assert!(stderr(&json_run).is_empty(), "{}", stderr(&json_run));
    assert!(!t.config_path().exists());
    assert_eq!(t.curl_count(), 0);

    let human = t.compat_env(
        &["version"],
        &[],
        &[
            "CI",
            "DO_NOT_TRACK",
            "OPENSPEC_TELEMETRY",
            "OPENSPEC_NO_UPDATE_CHECK",
            "OPENSPEC_NO_COMPLETIONS",
        ],
    );
    assert!(human.status.success());
    assert_eq!(stderr(&human), format!("{NOTICE}\n"));
    assert_eq!(t.curl_count(), 1);
    assert_eq!(parse_config(&t)["telemetry"]["noticeSeen"], true);
}

#[test]
fn telemetry_notice_seen_gates_identity_and_tracking() {
    let t = Temp::new();
    t.with_fake_curl();
    config_file(
        &t,
        "{\n  \"telemetry\": {\n    \"noticeSeen\": true,\n    \"anonymousId\": \"preset-id\"\n  }\n}\n",
    );
    let out = t.compat_env(
        &["version"],
        &[],
        &[
            "CI",
            "DO_NOT_TRACK",
            "OPENSPEC_TELEMETRY",
            "OPENSPEC_NO_UPDATE_CHECK",
            "OPENSPEC_NO_COMPLETIONS",
        ],
    );
    assert!(out.status.success());
    assert!(stderr(&out).is_empty(), "{}", stderr(&out));
    assert_eq!(t.curl_count(), 1);
    let payload: Value = serde_json::from_str(&t.curl_stdin(1)).unwrap();
    assert_eq!(payload["batch"][0]["distinct_id"], "preset-id");
    assert_eq!(parse_config(&t)["telemetry"]["noticeSeen"], true);
}

#[test]
fn telemetry_json_run_migrates_legacy_silently_without_consuming_notice() {
    let t = Temp::new();
    t.with_fake_curl();
    t.write_legacy_config(
        "{\"defaultStore\":\"ignored\",\"telemetry\":{\"anonymousId\":\"legacy-id\",\"future\":1}}\n",
    );
    let json_run = t.compat_env(
        &["version", "--json"],
        &[],
        &[
            "CI",
            "DO_NOT_TRACK",
            "OPENSPEC_TELEMETRY",
            "OPENSPEC_NO_UPDATE_CHECK",
            "OPENSPEC_NO_COMPLETIONS",
        ],
    );
    assert!(json_run.status.success());
    let _ = json(&json_run);
    assert!(stderr(&json_run).is_empty(), "{}", stderr(&json_run));
    assert_eq!(t.curl_count(), 0);
    let config = parse_config(&t);
    assert_eq!(config["telemetry"]["anonymousId"], "legacy-id");
    assert_eq!(config["telemetry"]["future"], 1);
    assert!(config.get("defaultStore").is_none());
    assert!(config["telemetry"].get("noticeSeen").is_none());

    let human = t.compat_env(
        &["version"],
        &[],
        &[
            "CI",
            "DO_NOT_TRACK",
            "OPENSPEC_TELEMETRY",
            "OPENSPEC_NO_UPDATE_CHECK",
            "OPENSPEC_NO_COMPLETIONS",
        ],
    );
    assert!(human.status.success());
    assert_eq!(stderr(&human), format!("{NOTICE}\n"));
    let config = parse_config(&t);
    assert_eq!(config["telemetry"]["noticeSeen"], true);
    assert_eq!(config["telemetry"]["anonymousId"], "legacy-id");
    assert_eq!(t.curl_count(), 1);
    let payload: Value = serde_json::from_str(&t.curl_stdin(1)).unwrap();
    assert_eq!(payload["batch"][0]["distinct_id"], "legacy-id");
}

#[test]
fn telemetry_notice_write_failure_repeats_notice_and_prevents_tracking() {
    let t = Temp::new();
    t.with_fake_curl();
    // `existsSync` reports false when an ancestor is not a directory, so the
    // path reads as absent/missing and telemetry stays enabled while every
    // write fails. Existing invalid/non-object/unreadable config files instead
    // disable telemetry (covered by the invalid/unreadable tests above).
    let blocker = t.config_home().join("openspec");
    fs::create_dir_all(blocker.parent().unwrap()).unwrap();
    fs::write(&blocker, "not a directory").unwrap();
    for _ in 0..2 {
        let out = t.compat_env(
            &["version"],
            &[],
            &[
                "CI",
                "DO_NOT_TRACK",
                "OPENSPEC_TELEMETRY",
                "OPENSPEC_NO_UPDATE_CHECK",
                "OPENSPEC_NO_COMPLETIONS",
            ],
        );
        assert!(out.status.success());
        assert_eq!(stderr(&out), format!("{NOTICE}\n"));
    }
    assert_eq!(t.curl_count(), 0);
    assert_eq!(fs::read_to_string(&blocker).unwrap(), "not a directory");
    assert!(!t.config_path().exists());
}

#[test]
fn legacy_telemetry_migration_persists_spread_merge_preserving_fields() {
    let t = Temp::new();
    t.with_fake_curl();
    config_file(
        &t,
        "{\n  \"profile\": \"core\",\n  \"telemetry\": {\n    \"enabled\": true\n  }\n}\n",
    );
    t.write_legacy_config(
        "{\"defaultStore\":\"legacy-top\",\"telemetry\":{\"enabled\":false,\"anonymousId\":\"legacy-id\",\"noticeSeen\":true,\"future\":{\"nested\":1}}}\n",
    );
    let out = t.compat_env(
        &["version"],
        &[],
        &[
            "CI",
            "DO_NOT_TRACK",
            "OPENSPEC_TELEMETRY",
            "OPENSPEC_NO_UPDATE_CHECK",
            "OPENSPEC_NO_COMPLETIONS",
        ],
    );
    assert!(out.status.success());
    assert!(stderr(&out).is_empty(), "{}", stderr(&out));
    let config = parse_config(&t);
    assert_eq!(config["profile"], "core");
    assert!(config.get("defaultStore").is_none());
    assert_eq!(config["telemetry"]["enabled"], true);
    assert_eq!(config["telemetry"]["anonymousId"], "legacy-id");
    assert_eq!(config["telemetry"]["noticeSeen"], true);
    assert_eq!(config["telemetry"]["future"]["nested"], 1);
    assert_eq!(t.curl_count(), 1);
    let payload: Value = serde_json::from_str(&t.curl_stdin(1)).unwrap();
    assert_eq!(payload["batch"][0]["distinct_id"], "legacy-id");
}

#[test]
fn legacy_enabled_false_survives_migration_and_gates_after_persist() {
    let t = Temp::new();
    t.with_fake_curl();
    t.write_legacy_config(
        "{\"telemetry\":{\"enabled\":false,\"anonymousId\":\"legacy-id\",\"noticeSeen\":true}}\n",
    );
    let out = t.compat_env(
        &["version"],
        &[],
        &[
            "CI",
            "DO_NOT_TRACK",
            "OPENSPEC_TELEMETRY",
            "OPENSPEC_NO_UPDATE_CHECK",
            "OPENSPEC_NO_COMPLETIONS",
        ],
    );
    assert!(out.status.success());
    assert!(stderr(&out).is_empty(), "{}", stderr(&out));
    let config = parse_config(&t);
    assert_eq!(config["telemetry"]["enabled"], false);
    assert_eq!(config["telemetry"]["anonymousId"], "legacy-id");
    assert_eq!(config["telemetry"]["noticeSeen"], true);
    // The unresolved current config gates tracking on the same run after the
    // safe migration persisted enabled:false.
    assert_eq!(t.curl_count(), 0);
}

#[test]
fn legacy_migration_same_path_skips_and_preserves_config() {
    let t = Temp::new();
    t.with_fake_curl();
    let body = "{\"telemetry\":{\"noticeSeen\":true,\"anonymousId\":\"only-id\"}}\n";
    let path = t.write_legacy_config(body);
    // Remove XDG_CONFIG_HOME so current and legacy paths are identical.
    let out = t.compat_env(
        &["version"],
        &[],
        &[
            "XDG_CONFIG_HOME",
            "CI",
            "DO_NOT_TRACK",
            "OPENSPEC_TELEMETRY",
            "OPENSPEC_NO_UPDATE_CHECK",
            "OPENSPEC_NO_COMPLETIONS",
        ],
    );
    assert!(out.status.success());
    assert_eq!(fs::read_to_string(&path).unwrap(), body);
    assert_eq!(t.curl_count(), 1);
}

#[test]
fn legacy_non_corresponding_missing_field_does_not_trigger_or_copy_enabled_false() {
    let t = Temp::new();
    t.with_fake_curl();
    config_file(&t, "{\"telemetry\":{\"anonymousId\":\"current-id\"}}\n");
    t.write_legacy_config("{\"telemetry\":{\"enabled\":false}}\n");
    let out = t.compat_env(
        &["version"],
        &[],
        &[
            "CI",
            "DO_NOT_TRACK",
            "OPENSPEC_TELEMETRY",
            "OPENSPEC_NO_UPDATE_CHECK",
            "OPENSPEC_NO_COMPLETIONS",
        ],
    );
    assert!(out.status.success());
    assert_eq!(stderr(&out), format!("{NOTICE}\n"));
    let config = parse_config(&t);
    assert_eq!(config["telemetry"]["anonymousId"], "current-id");
    assert_eq!(config["telemetry"]["noticeSeen"], true);
    assert!(config["telemetry"].get("enabled").is_none());
    assert_eq!(t.curl_count(), 1);
    let payload: Value = serde_json::from_str(&t.curl_stdin(1)).unwrap();
    assert_eq!(payload["batch"][0]["distinct_id"], "current-id");
}

#[test]
fn legacy_corresponding_missing_field_triggers_and_copies_enabled_false() {
    let t = Temp::new();
    t.with_fake_curl();
    config_file(&t, "{\"telemetry\":{\"anonymousId\":\"current-id\"}}\n");
    t.write_legacy_config(
        "{\"telemetry\":{\"enabled\":false,\"noticeSeen\":true,\"anonymousId\":\"legacy-id\"}}\n",
    );
    let out = t.compat_env(
        &["version"],
        &[],
        &[
            "CI",
            "DO_NOT_TRACK",
            "OPENSPEC_TELEMETRY",
            "OPENSPEC_NO_UPDATE_CHECK",
            "OPENSPEC_NO_COMPLETIONS",
        ],
    );
    assert!(out.status.success());
    // Legacy noticeSeen:true and enabled:false are copied; feedback is gated
    // after the safe migration persists the legacy opt-out.
    assert!(stderr(&out).is_empty(), "{}", stderr(&out));
    let config = parse_config(&t);
    assert_eq!(config["telemetry"]["enabled"], false);
    assert_eq!(config["telemetry"]["noticeSeen"], true);
    assert_eq!(config["telemetry"]["anonymousId"], "current-id");
    assert_eq!(t.curl_count(), 0);
}

type TempSetup = fn(&Temp);

#[test]
fn telemetry_timeout_failure_status_and_missing_curl_are_silent_no_retry() {
    let cases: [(&str, TempSetup); 4] = [
        ("timeout", |temp| temp.set_fake("curl_sleep", "1")),
        ("failure", |temp| temp.set_fake("curl_fail", "1")),
        ("http500", |temp| temp.set_fake("other_status", "500")),
        ("missing", |temp| {
            temp.clear_fake("curl_count");
            fs::remove_file(temp.bin.join("curl")).unwrap();
        }),
    ];
    for (label, setup) in cases {
        let t = Temp::new();
        t.with_fake_curl();
        config_file(
            &t,
            "{\"telemetry\":{\"noticeSeen\":true,\"anonymousId\":\"preset-id\"}}\n",
        );
        setup(&t);
        let started = Instant::now();
        let mut extra = Vec::new();
        if label == "missing" {
            extra.push(("PATH", t.empty_bin.to_str().unwrap()));
        }
        let out = t.compat_env(
            &["version"],
            &extra,
            &[
                "CI",
                "DO_NOT_TRACK",
                "OPENSPEC_TELEMETRY",
                "OPENSPEC_NO_UPDATE_CHECK",
                "OPENSPEC_NO_COMPLETIONS",
            ],
        );
        assert!(out.status.success(), "{label}: {}", stderr(&out));
        assert!(stderr(&out).is_empty(), "{label}: {}", stderr(&out));
        if label == "timeout" {
            assert!(started.elapsed() >= Duration::from_millis(900), "{label}");
            assert!(started.elapsed() < Duration::from_secs(4), "{label}");
        }
        if label != "missing" {
            assert_eq!(t.curl_count(), 1, "{label}: no retry expected");
        }
    }
}

#[test]
fn telemetry_invalid_json_warning_once_per_process_and_write_refusal_wording() {
    let t = Temp::new();
    let path = config_file(&t, "{ bad");
    // Telemetry hook plus config command both read the same invalid path; the
    // shared warning prints once.
    let out = t.compat_env(
        &["config", "list", "--json"],
        &[],
        &[
            "CI",
            "DO_NOT_TRACK",
            "OPENSPEC_TELEMETRY",
            "OPENSPEC_NO_UPDATE_CHECK",
            "OPENSPEC_NO_COMPLETIONS",
        ],
    );
    assert!(out.status.success());
    let _ = json(&out);
    let err = stderr(&out);
    assert_eq!(err.matches("Warning: Invalid JSON").count(), 1, "{err}");
    assert!(err.contains(&format!(
        "Warning: Invalid JSON in {}, using defaults",
        path.display()
    )));

    let refused = t.compat(&["config", "set", "telemetry.enabled", "false"]);
    assert_eq!(refused.status.code(), Some(1));
    let err = stderr(&refused);
    assert!(
        err.contains(&format!(
            "Error: {} could not be parsed, so it was left unchanged.",
            path.display()
        )),
        "{err}"
    );
    assert!(
        err.contains("Fix it with \"openspec config edit\", or reset it with \"openspec config reset --all\"."),
        "{err}"
    );
    assert!(!err.contains("Refusing to overwrite"), "{err}");
    assert_eq!(fs::read_to_string(&path).unwrap(), "{ bad");
}

#[test]
fn config_command_telemetry_and_runtime_fields_are_validated_not_settable() {
    let t = Temp::new();
    let out = t.compat(&["config", "set", "telemetry.enabled", "false"]);
    assert!(out.status.success(), "{}", stderr(&out));
    assert_eq!(stdout(&out), "Set telemetry.enabled = false\n");
    let out = t.compat(&["config", "get", "telemetry.enabled"]);
    assert_eq!(stdout(&out), "false\n");

    let bad = t.compat(&["config", "set", "telemetry.enabled", "maybe"]);
    assert_eq!(bad.status.code(), Some(1));
    assert!(
        stderr(&bad)
            .contains("telemetry.enabled: Invalid input: expected boolean, received string"),
        "{}",
        stderr(&bad)
    );

    for key in [
        "telemetry",
        "telemetry.anonymousId",
        "telemetry.noticeSeen",
        "completionTipSeen",
        "standaloneTipSeen",
    ] {
        let out = t.compat(&["config", "set", key, "true"]);
        assert_eq!(out.status.code(), Some(1), "{key}");
        assert!(
            stderr(&out).contains("Invalid configuration key"),
            "{key}: {}",
            stderr(&out)
        );
    }

    t.write_config(
        "{\n  \"featureFlags\": {\"x\": true},\n  \"telemetry\": {\n    \"enabled\": true,\n    \"anonymousId\": 5,\n    \"noticeSeen\": \"legacy-text\"\n  },\n  \"completionTipSeen\": true,\n  \"standaloneTipSeen\": false\n}\n",
    );
    let list = t.compat(&["config", "list", "--json"]);
    assert!(list.status.success(), "{}", stderr(&list));
    let value = json(&list);
    assert_eq!(value["telemetry"]["anonymousId"], 5);
    assert_eq!(value["telemetry"]["noticeSeen"], "legacy-text");
    assert_eq!(value["completionTipSeen"], true);
    assert_eq!(value["standaloneTipSeen"], false);
    let out = t.compat(&["config", "set", "featureFlags.y", "true"]);
    assert!(out.status.success(), "{}", stderr(&out));
    let saved = parse_config(&t);
    assert_eq!(saved["telemetry"]["anonymousId"], 5);
    assert_eq!(saved["telemetry"]["noticeSeen"], "legacy-text");
    assert_eq!(saved["completionTipSeen"], true);
    assert_eq!(saved["standaloneTipSeen"], false);
}

#[test]
fn config_set_allow_unknown_rejects_runtime_managed_fields_only() {
    for key in [
        "completionTipSeen",
        "standaloneTipSeen",
        "telemetry.anonymousId",
        "telemetry.noticeSeen",
    ] {
        let t = Temp::new();
        let out = t.compat(&["config", "set", key, "true", "--allow-unknown"]);
        assert_eq!(out.status.code(), Some(1), "{key}");
        assert!(
            stderr(&out).contains("Invalid configuration key"),
            "{key}: {}",
            stderr(&out)
        );
        assert!(!t.config_path().exists(), "{key} wrote config");
    }
    let t = Temp::new();
    let out = t.compat(&["config", "set", "experimental", "true", "--allow-unknown"]);
    assert!(out.status.success(), "{}", stderr(&out));
    assert_eq!(parse_config(&t)["experimental"], true);
}

#[test]
fn config_set_allow_unknown_rejects_runtime_prefixes_and_container_objects() {
    let initial = "{\n  \"telemetry\": {\n    \"enabled\": true,\n    \"anonymousId\": \"keep-id\",\n    \"noticeSeen\": true\n  },\n  \"completionTipSeen\": true,\n  \"standaloneTipSeen\": false\n}\n";
    for key in [
        "telemetry.anonymousId.extra",
        "telemetry.noticeSeen.extra",
        "completionTipSeen.extra",
        "standaloneTipSeen.extra",
    ] {
        let t = Temp::new();
        let path = config_file(&t, initial);
        let out = t.compat(&["config", "set", key, "foo", "--allow-unknown"]);
        assert_eq!(out.status.code(), Some(1), "{key}");
        let err = stderr(&out);
        assert!(err.contains("Invalid configuration key"), "{key}: {err}");
        assert!(!err.contains("Pass --allow-unknown"), "{key}: {err}");
        assert_eq!(fs::read_to_string(&path).unwrap(), initial, "{key}");
    }

    for value in [
        "{\"anonymousId\":\"injected\",\"noticeSeen\":true}",
        "{\"noticeSeen\":false}",
        "{\"enabled\":false}",
    ] {
        let t = Temp::new();
        let path = config_file(&t, initial);
        let out = t.compat(&["config", "set", "telemetry", value, "--allow-unknown"]);
        assert_eq!(out.status.code(), Some(1), "{value}");
        let err = stderr(&out);
        assert!(err.contains("Invalid configuration key"), "{value}: {err}");
        assert!(!err.contains("Pass --allow-unknown"), "{value}: {err}");
        assert_eq!(fs::read_to_string(&path).unwrap(), initial, "{value}");

        let t = Temp::new();
        let path = config_file(&t, initial);
        let out = t.compat(&["config", "set", "telemetry", value]);
        assert_eq!(out.status.code(), Some(1), "{value} no-bypass");
        let err = stderr(&out);
        assert!(
            err.contains("Invalid configuration key"),
            "{value} no-bypass: {err}"
        );
        assert!(
            !err.contains("Pass --allow-unknown"),
            "{value} no-bypass: {err}"
        );
        assert_eq!(fs::read_to_string(&path).unwrap(), initial, "{value}");
    }
    let t = Temp::new();
    let out = t.compat(&["config", "set", "ordinary-unknown", "true"]);
    assert_eq!(out.status.code(), Some(1));
    assert!(
        stderr(&out).contains("Pass --allow-unknown to bypass this check."),
        "{}",
        stderr(&out)
    );
    assert!(!t.config_path().exists());

    let t = Temp::new();
    let out = t.compat(&[
        "config",
        "set",
        "experimental",
        "{\"nested\":true}",
        "--allow-unknown",
    ]);
    assert!(out.status.success(), "{}", stderr(&out));
    assert_eq!(parse_config(&t)["experimental"]["nested"], true);
}

#[test]
fn invalid_utf8_config_bytes_are_unreadable_and_preserved() {
    let t = Temp::new();
    t.with_fake_curl();
    let bytes = b"{\"a\":\"\xff\"}\n";
    let path = t.config_path();
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(&path, bytes).unwrap();

    let listed = t.compat_env(&["config", "list", "--json"], &[], enabled_removes());
    assert!(listed.status.success(), "{}", stderr(&listed));
    let value = json(&listed);
    assert_eq!(value["profile"], "core");
    assert!(stderr(&listed).is_empty(), "{}", stderr(&listed));
    assert_eq!(fs::read(&path).unwrap(), bytes);

    let refused = t.compat(&["config", "set", "profile", "custom"]);
    assert_eq!(refused.status.code(), Some(1));
    let err = stderr(&refused);
    assert!(
        err.contains("could not be parsed, so it was left unchanged."),
        "{err}"
    );
    assert!(!err.contains("Invalid JSON"), "{err}");
    assert_eq!(fs::read(&path).unwrap(), bytes);

    let telemetry = t.compat_env(&["version"], &[], enabled_removes());
    assert!(telemetry.status.success(), "{}", stderr(&telemetry));
    assert_eq!(stdout(&telemetry), "OpenSpec 2.4.1 (standalone)\n");
    assert!(stderr(&telemetry).is_empty(), "{}", stderr(&telemetry));
    assert_eq!(t.curl_count(), 0);
    assert_eq!(fs::read(&path).unwrap(), bytes);

    if pty_available() {
        let tip = t.pty(
            &["compat", "openspec", "config", "path"],
            &[("SHELL", "/bin/bash")],
            &["OPENSPEC_NO_COMPLETIONS"],
            "",
        );
        assert!(tip.status.success());
        let combined = support::normalize_pty(&tip.stdout);
        assert!(!combined.contains(COMPLETION_TIP), "{combined}");
        assert_eq!(fs::read(&path).unwrap(), bytes);
    }
}

// ===================== I18-R2: hooks and completion tip =====================

fn enabled_removes() -> &'static [&'static str] {
    &[
        "CI",
        "DO_NOT_TRACK",
        "OPENSPEC_TELEMETRY",
        "OPENSPEC_NO_UPDATE_CHECK",
        "OPENSPEC_NO_COMPLETIONS",
    ]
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

#[test]
fn compat_action_hooks_track_nested_command_paths_and_native_stays_unhooked() {
    let cases: [(&[&str], &str); 3] = [
        (&["version"], "version"),
        (&["config", "list", "--json"], "config:list"),
        (&["completion", "generate", "bash"], "completion:generate"),
    ];
    for (args, expected) in cases {
        let t = Temp::new();
        t.with_fake_curl();
        config_file(
            &t,
            "{\"telemetry\":{\"noticeSeen\":true,\"anonymousId\":\"preset-id\"}}\n",
        );
        let out = t.compat_env(args, &[], enabled_removes());
        assert!(out.status.success(), "{args:?}: {}", stderr(&out));
        assert!(stderr(&out).is_empty(), "{args:?}: {}", stderr(&out));
        assert_eq!(last_event_command(&t), expected, "{args:?}");
        if args.contains(&"--json") {
            let _ = json(&out);
        }
    }
    let t = Temp::new();
    t.with_fake_curl();
    let out = t.run_env(&["--version"], &[], enabled_removes());
    assert!(out.status.success());
    assert_eq!(stdout(&out), "pentapro 1.0.0\n");
    assert!(stderr(&out).is_empty());
    assert!(!t.config_path().exists());
    assert_eq!(t.curl_count(), 0);
}

#[test]
fn action_hook_notice_then_track_precedes_action_writes() {
    let t = Temp::new();
    t.with_fake_curl();
    let out = t.compat_env(
        &["config", "set", "defaultStore", "team"],
        &[],
        enabled_removes(),
    );
    assert!(out.status.success(), "{}", stderr(&out));
    assert_eq!(stderr(&out), format!("{NOTICE}\n"));
    assert_eq!(stdout(&out), "Set defaultStore = \"team\"\n");
    let config = parse_config(&t);
    assert_eq!(config["defaultStore"], "team");
    assert_eq!(config["telemetry"]["noticeSeen"], true);
    assert!(config["telemetry"]["anonymousId"].is_string());
    assert_eq!(t.curl_count(), 1);
    assert_eq!(last_event_command(&t), "config:set");
}

#[test]
fn json_action_defers_notice_and_keeps_stdout_pure() {
    let t = Temp::new();
    t.with_fake_curl();
    for args in [
        vec!["compat", "openspec", "version", "--json"],
        vec![
            "compat", "openspec", "config", "--scope", "global", "list", "--json",
        ],
        vec!["compat", "openspec", "workset", "--json", "list"],
    ] {
        let out = t.run_env(&args, &[], enabled_removes());
        assert!(out.status.success(), "{args:?}: {}", stderr(&out));
        let value = json(&out);
        assert!(value.is_object(), "{args:?}: {value}");
        assert!(stderr(&out).is_empty(), "{args:?}: {}", stderr(&out));
        assert!(!t.config_path().exists(), "{args:?}");
        assert_eq!(t.curl_count(), 0, "{args:?}");
    }
}

#[test]
fn complete_help_raw_version_unknown_and_usage_failures_have_no_hook_side_effects() {
    let t = Temp::new();
    t.with_fake_curl();
    let cases: &[&[&str]] = &[
        &["compat", "openspec", "__complete", "changes"],
        &["compat", "openspec", "--help"],
        &["compat", "openspec", "version", "--help"],
        &["compat", "openspec", "--version"],
        &["compat", "openspec", "-V"],
        &["compat", "openspec", "bogus"],
        &["compat", "openspec", "config", "bogus"],
        &["compat", "openspec", "store", "bogus"],
        &["compat", "openspec", "store"],
        &["compat", "openspec", "workset", "bogus"],
        &["compat", "openspec", "workset"],
        &["compat", "openspec", "update", "a", "b"],
        &["compat", "openspec", "feedback"],
    ];
    for args in cases {
        let out = t.run_env(args, &[], enabled_removes());
        let err = stderr(&out);
        assert!(!err.contains(NOTICE), "{args:?}: {err}");
        assert!(!err.contains(COMPLETION_TIP), "{args:?}: {err}");
        assert!(!t.config_path().exists(), "{args:?} wrote config");
        assert_eq!(t.curl_count(), 0, "{args:?}");
    }
}

#[test]
fn action_hooks_follow_parser_boundaries_for_rejected_forms() {
    let rejected: &[(&[&str], i32)] = &[
        (&["store", "bind", "/tmp/x", "--yes"], 2),
        (&["store", "unregister", "foo", "--yes"], 2),
        (&["schema", "validate", "foo", "--verbose"], 1),
        (&["spec", "validate", "--strict"], 1),
        (&["context", "--store=x"], 1),
        (&["status", "--store=x"], 1),
        (&["instructions", "--store=x"], 1),
        (&["preset", "add"], 1),
        (&["preset", "extract", "only-one"], 1),
        (&["show"], 2),
        (&["show", "missing", "--type=spec"], 2),
        (&["new", "change", "foo", "--initiative", "x"], 1),
        (&["show", "missing", "--store", "a", "--store", "b"], 2),
        (&["validate", "foo", "--store", "a", "--store", "b"], 2),
        (&["new", "change", "foo", "--store", "a", "--store", "b"], 2),
        (&["workset", "list", "--json", "--json"], 2),
        (&["schema", "init", "--description"], 1),
        (&["feedback"], 1),
        (&["feedback", "--json", "msg"], 1),
    ];
    for (args, expected_exit) in rejected {
        let t = Temp::new();
        t.with_fake_curl();
        let out = t.compat_env(args, &[], enabled_removes());
        assert_eq!(
            out.status.code(),
            Some(*expected_exit),
            "{args:?}: stdout={:?} stderr={:?}",
            stdout(&out),
            stderr(&out)
        );
        let err = stderr(&out);
        assert!(!err.contains(NOTICE), "{args:?}: {err}");
        assert!(!err.contains(COMPLETION_TIP), "{args:?}: {err}");
        assert!(!t.config_path().exists(), "{args:?} wrote config");
        assert_eq!(t.curl_count(), 0, "{args:?}");
    }
}

#[test]
fn early_usage_validation_failures_skip_hooks_with_exact_outputs() {
    let cases: &[(&[&str], &str)] = &[
        (
            &["update", "--json"],
            "--json is only available with --dry-run.\n",
        ),
        (
            &["install", "2.2"],
            "✖ Error: Not a release version: 2.2. Use one like 1.15.0, or leave it out for the latest.\n",
        ),
        (
            &["config", "reset"],
            "Error: --all flag is required for reset\nUsage: openspec config reset --all [-y]\n",
        ),
    ];
    for (args, expected_error) in cases {
        let t = Temp::new();
        t.with_fake_curl();
        let out = t.compat_env(args, &[], enabled_removes());
        assert_eq!(out.status.code(), Some(1), "{args:?}: {}", stderr(&out));
        assert!(stdout(&out).is_empty(), "{args:?}");
        assert_eq!(stderr(&out), *expected_error, "{args:?}");
        assert!(!stderr(&out).contains(NOTICE), "{args:?}");
        assert!(!stderr(&out).contains(COMPLETION_TIP), "{args:?}");
        assert!(!t.config_path().exists(), "{args:?} wrote config");
        assert_eq!(t.curl_count(), 0, "{args:?}");
    }
}

#[test]
fn preset_help_anywhere_and_option_like_tokens_skip_hooks() {
    let cases: &[(&[&str], i32, &str)] = &[
        (
            &["preset", "add", "--help", "repo"],
            0,
            "Usage: openspec preset add <preset...> <repo-or-path>",
        ),
        (
            &["preset", "add", "foo", "--help"],
            0,
            "Usage: openspec preset add <preset...> <repo-or-path>",
        ),
        (
            &["preset", "add", "--bad", "repo"],
            1,
            "can't be a preset's name",
        ),
        (
            &["preset", "add", "foo", "--bad"],
            1,
            "That isn't a folder on this machine",
        ),
        (
            &["preset", "extract", "--help", "folder"],
            0,
            "Usage: openspec preset extract <preset> <folder>",
        ),
        (
            &["preset", "extract", "--bad", "folder"],
            1,
            "can't be a preset's name",
        ),
        (
            &["preset", "extract", "mine", "--bad"],
            1,
            "The preset collection must be a folder on this machine.",
        ),
        (
            &["preset", "update", "repo", "--help"],
            0,
            "Usage: openspec preset update [repo]",
        ),
    ];
    for (args, expected_code, expected_text) in cases {
        let t = Temp::new();
        t.with_fake_curl();
        let out = t.compat_env(args, &[], enabled_removes());
        assert_eq!(
            out.status.code(),
            Some(*expected_code),
            "{args:?}: stdout={:?} stderr={:?}",
            stdout(&out),
            stderr(&out)
        );
        let err = stderr(&out);
        let out_stdout = stdout(&out);
        let text = if *expected_code == 0 {
            assert!(err.is_empty(), "{args:?}: {err}");
            out_stdout.as_str()
        } else {
            assert!(out_stdout.is_empty(), "{args:?}");
            err.as_str()
        };
        assert!(text.contains(expected_text), "{args:?}: {text}");
        assert!(!err.contains(NOTICE), "{args:?}: {err}");
        assert!(!err.contains(COMPLETION_TIP), "{args:?}: {err}");
        assert!(!t.config_path().exists(), "{args:?} wrote config");
        assert_eq!(t.curl_count(), 0, "{args:?}");
    }
}

#[test]
fn action_hooks_run_for_parser_accepted_schema_positionals() {
    for (args, expected) in [
        (&["schema", "which", "a", "b"][..], "schema:which"),
        (&["schema", "fork", "a", "b", "c"][..], "schema:fork"),
    ] {
        let t = Temp::new();
        t.with_fake_curl();
        let out = t.compat_env(args, &[], enabled_removes());
        let err = stderr(&out);
        let notice_at = err
            .find(NOTICE)
            .unwrap_or_else(|| panic!("{args:?}: {err}"));
        let note_at = err
            .find("Note: Schema commands are experimental")
            .unwrap_or_else(|| panic!("{args:?}: {err}"));
        assert!(notice_at < note_at, "{args:?}: {err}");
        assert!(t.config_path().exists(), "{args:?} wrote no config");
        assert_eq!(t.curl_count(), 1, "{args:?}");
        assert_eq!(last_event_command(&t), expected, "{args:?}");
    }
}

#[test]
fn action_hook_option_values_named_json_or_help_follow_parser_semantics() {
    for value in ["--json", "--help"] {
        let t = Temp::new();
        t.with_fake_curl();
        t.with_fake_which();
        config_file(
            &t,
            "{\"telemetry\":{\"noticeSeen\":true,\"anonymousId\":\"preset-id\"}}\n",
        );
        let out = t.compat_env(
            &["feedback", "msg", "--body", value],
            &[],
            enabled_removes(),
        );
        assert!(out.status.success(), "{value}: {}", stderr(&out));
        assert!(stderr(&out).is_empty(), "{value}: {}", stderr(&out));
        let text = stdout(&out);
        assert!(
            text.contains(&format!("### Details\n\n{value}")),
            "{value}: {text}"
        );
        assert!(
            !text.contains("Usage: pentapro compat openspec feedback"),
            "{value}: {text}"
        );
        assert_eq!(t.curl_count(), 1, "{value}");
        assert_eq!(last_event_command(&t), "feedback", "{value}");
    }
}

#[test]
fn recognized_failing_action_runs_post_action_flush_and_keeps_exit() {
    let t = Temp::new();
    t.with_fake_curl();
    config_file(
        &t,
        "{\"telemetry\":{\"noticeSeen\":true,\"anonymousId\":\"preset-id\"}}\n",
    );
    let out = t.compat_env(
        &["show", "missing", "--type", "spec"],
        &[],
        enabled_removes(),
    );
    assert_eq!(out.status.code(), Some(1), "{}", stderr(&out));
    let err = stderr(&out);
    assert!(err.contains("Spec 'missing' not found"), "{err}");
    assert!(!err.contains(NOTICE), "{err}");
    assert_eq!(t.curl_count(), 1);
    assert_eq!(last_event_command(&t), "show");
}

fn pty_available() -> bool {
    if support::script_available() {
        true
    } else {
        eprintln!("skipping: script(1) unavailable");
        false
    }
}

#[test]
fn completion_tip_shows_once_with_leading_newline_and_preserves_config_order() {
    if !pty_available() {
        return;
    }
    let t = Temp::new();
    let config = config_file(
        &t,
        "{\n  \"zeta\": 1,\n  \"completionTipSeen\": false,\n  \"alpha\": {\n    \"x\": 1\n  }\n}\n",
    );
    let args = ["compat", "openspec", "config", "path"];
    let first = t.pty(
        &args,
        &[("SHELL", "/bin/bash")],
        &["OPENSPEC_NO_COMPLETIONS"],
        "",
    );
    assert!(first.status.success(), "{}", stderr(&first));
    let combined = support::normalize_pty(&first.stdout);
    assert_eq!(
        combined.matches(COMPLETION_TIP).count(),
        1,
        "combined:\n{combined}"
    );
    assert!(
        combined.contains(&format!("\n{COMPLETION_TIP}\n")),
        "leading newline missing:\n{combined}"
    );
    assert!(combined.contains(&t.config_path().display().to_string()));
    assert_eq!(
        fs::read_to_string(&config).unwrap(),
        "{\n  \"zeta\": 1,\n  \"completionTipSeen\": true,\n  \"alpha\": {\n    \"x\": 1\n  }\n}\n"
    );
    let second = t.pty(
        &args,
        &[("SHELL", "/bin/bash")],
        &["OPENSPEC_NO_COMPLETIONS"],
        "",
    );
    assert!(second.status.success());
    let combined_second = support::normalize_pty(&second.stdout);
    assert!(
        !combined_second.contains(COMPLETION_TIP),
        "{combined_second}"
    );
    assert_eq!(
        fs::read_to_string(&config).unwrap(),
        "{\n  \"zeta\": 1,\n  \"completionTipSeen\": true,\n  \"alpha\": {\n    \"x\": 1\n  }\n}\n"
    );
}

#[test]
fn completion_tip_retires_for_unsupported_and_undetected_shells() {
    if !pty_available() {
        return;
    }
    for (envs, removes) in [
        (vec![("SHELL", "/bin/sh")], vec!["OPENSPEC_NO_COMPLETIONS"]),
        (vec![], vec!["OPENSPEC_NO_COMPLETIONS", "SHELL"]),
    ] {
        let t = Temp::new();
        let args = ["compat", "openspec", "config", "path"];
        let out = t.pty(&args, &envs, &removes, "");
        let combined = support::normalize_pty(&out.stdout);
        assert!(
            out.status.success(),
            "status={:?} stderr={:?} combined={combined:?} envs={envs:?} removes={removes:?}",
            out.status.code(),
            stderr(&out)
        );
        assert!(!combined.contains(COMPLETION_TIP), "{combined}");
        assert_eq!(t.read_config(), "{\n  \"completionTipSeen\": true\n}\n");
    }
}

#[test]
fn completion_tip_retires_for_installed_engine_target_and_shows_on_installer_error() {
    if !pty_available() {
        return;
    }
    let t = Temp::new();
    let installed = t
        .home
        .join(".local/share/bash-completion/completions/pentapro");
    fs::create_dir_all(installed.parent().unwrap()).unwrap();
    fs::write(&installed, "# installed\n").unwrap();
    config_file(&t, "{\"keep\":1}\n");
    let out = t.pty(
        &["compat", "openspec", "config", "path"],
        &[("SHELL", "/bin/bash")],
        &["OPENSPEC_NO_COMPLETIONS"],
        "",
    );
    assert!(out.status.success());
    let combined = support::normalize_pty(&out.stdout);
    assert!(!combined.contains(COMPLETION_TIP), "{combined}");
    assert_eq!(parse_config(&t)["completionTipSeen"], true);
    assert_eq!(parse_config(&t)["keep"], 1);

    // A directory at the target means metadata is Ok(not-file): show the tip.
    let t = Temp::new();
    let target = t
        .home
        .join(".local/share/bash-completion/completions/pentapro");
    fs::create_dir_all(&target).unwrap();
    config_file(&t, "{\"keep\":1}\n");
    let out = t.pty(
        &["compat", "openspec", "config", "path"],
        &[("SHELL", "/bin/bash")],
        &["OPENSPEC_NO_COMPLETIONS"],
        "",
    );
    let combined = support::normalize_pty(&out.stdout);
    assert!(combined.contains(COMPLETION_TIP), "{combined}");
    assert_eq!(parse_config(&t)["completionTipSeen"], true);

    // A non-directory ancestor makes metadata fail with a non-NotFound error;
    // the tip still shows and marks the flag.
    let t = Temp::new();
    let blocker = t.home.join(".local/share/bash-completion/completions");
    fs::create_dir_all(blocker.parent().unwrap()).unwrap();
    fs::write(&blocker, "not a directory").unwrap();
    config_file(&t, "{\"keep\":1}\n");
    let out = t.pty(
        &["compat", "openspec", "config", "path"],
        &[("SHELL", "/bin/bash")],
        &["OPENSPEC_NO_COMPLETIONS"],
        "",
    );
    let combined = support::normalize_pty(&out.stdout);
    assert!(combined.contains(COMPLETION_TIP), "{combined}");
    assert_eq!(parse_config(&t)["completionTipSeen"], true);
}

#[test]
fn completion_tip_env_suppression_does_not_consume() {
    if !pty_available() {
        return;
    }
    let t = Temp::new();
    let args = ["compat", "openspec", "config", "path"];
    let ci = t.pty(
        &args,
        &[("SHELL", "/bin/bash"), ("CI", "1")],
        &["OPENSPEC_NO_COMPLETIONS"],
        "",
    );
    assert!(ci.status.success());
    assert!(!support::normalize_pty(&ci.stdout).contains(COMPLETION_TIP));
    assert!(!t.config_path().exists(), "CI must not consume the tip");
    let disabled = t.pty(&args, &[("SHELL", "/bin/bash")], &[], "");
    assert!(disabled.status.success());
    assert!(!support::normalize_pty(&disabled.stdout).contains(COMPLETION_TIP));
    assert!(
        !t.config_path().exists(),
        "OPENSPEC_NO_COMPLETIONS must not consume the tip"
    );
    let shown = t.pty(
        &args,
        &[("SHELL", "/bin/bash")],
        &["OPENSPEC_NO_COMPLETIONS"],
        "",
    );
    assert!(shown.status.success());
    assert!(support::normalize_pty(&shown.stdout).contains(COMPLETION_TIP));
    assert_eq!(parse_config(&t)["completionTipSeen"], true);
}

#[test]
fn completion_tip_defers_non_tty_json_completion_and_complete_without_consuming() {
    if !pty_available() {
        return;
    }
    let t = Temp::new();
    let non_tty = t.compat_env(&["config", "path"], &[], &["OPENSPEC_NO_COMPLETIONS"]);
    assert!(non_tty.status.success());
    assert!(!stderr(&non_tty).contains(COMPLETION_TIP));
    assert!(!t.config_path().exists());

    let json_run = t.pty(
        &["compat", "openspec", "version", "--json"],
        &[("SHELL", "/bin/bash")],
        &["OPENSPEC_NO_COMPLETIONS"],
        "",
    );
    assert!(json_run.status.success());
    assert!(!support::normalize_pty(&json_run.stdout).contains(COMPLETION_TIP));
    assert!(!support::normalize_pty(&json_run.stderr).contains(COMPLETION_TIP));
    assert!(!t.config_path().exists());

    let completion = t.pty(
        &["compat", "openspec", "completion", "generate", "bash"],
        &[("SHELL", "/bin/bash")],
        &["OPENSPEC_NO_COMPLETIONS"],
        "",
    );
    assert!(completion.status.success());
    assert!(!support::normalize_pty(&completion.stdout).contains(COMPLETION_TIP));
    assert!(!t.config_path().exists());

    let hidden = t.pty(
        &["compat", "openspec", "__complete", "changes"],
        &[("SHELL", "/bin/bash")],
        &["OPENSPEC_NO_COMPLETIONS"],
        "",
    );
    assert!(!support::normalize_pty(&hidden.stdout).contains(COMPLETION_TIP));
    assert!(!t.config_path().exists());

    let shown = t.pty(
        &["compat", "openspec", "config", "path"],
        &[("SHELL", "/bin/bash")],
        &["OPENSPEC_NO_COMPLETIONS"],
        "",
    );
    assert!(shown.status.success());
    assert!(support::normalize_pty(&shown.stdout).contains(COMPLETION_TIP));
    assert_eq!(parse_config(&t)["completionTipSeen"], true);
}

#[test]
fn completion_tip_leaves_invalid_shapes_and_unwritable_config_untouched() {
    if !pty_available() {
        return;
    }
    let t = Temp::new();
    for body in ["{ bad", "[]", "\"text\"", "null", "5"] {
        config_file(&t, body);
        let out = t.pty(
            &["compat", "openspec", "config", "path"],
            &[("SHELL", "/bin/bash")],
            &["OPENSPEC_NO_COMPLETIONS"],
            "",
        );
        let combined = support::normalize_pty(&out.stdout);
        assert!(!combined.contains(COMPLETION_TIP), "{body}: {combined}");
        assert_eq!(t.read_config(), body, "{body}");
    }

    let result = t.pty(
        &["compat", "openspec", "config", "path"],
        &[("SHELL", "/bin/bash")],
        &["OPENSPEC_NO_COMPLETIONS"],
        "",
    );
    assert!(result.status.success());

    // Existing valid config with unwritable parent directory: no print or partial write.
    let unwritable = Temp::new();
    let config = config_file(&unwritable, "{}\n");
    let dir = config.parent().unwrap();
    fs::set_permissions(dir, fs::Permissions::from_mode(0o555)).unwrap();
    let out = unwritable.pty(
        &["compat", "openspec", "config", "path"],
        &[("SHELL", "/bin/bash")],
        &["OPENSPEC_NO_COMPLETIONS"],
        "",
    );
    fs::set_permissions(dir, fs::Permissions::from_mode(0o755)).unwrap();
    let combined = support::normalize_pty(&out.stdout);
    assert!(!combined.contains(COMPLETION_TIP), "{combined}");
    assert_eq!(fs::read_to_string(&config).unwrap(), "{}\n");
    let leftovers: Vec<_> = fs::read_dir(dir)
        .unwrap()
        .filter_map(Result::ok)
        .filter(|entry| entry.file_name().to_string_lossy().contains(".tmp"))
        .collect();
    assert!(leftovers.is_empty());

    // Read error (config path is a directory) is silent and untouched.
    let t = Temp::new();
    let path = t.config_path();
    fs::create_dir_all(&path).unwrap();
    let out = t.pty(
        &["compat", "openspec", "config", "path"],
        &[("SHELL", "/bin/bash")],
        &["OPENSPEC_NO_COMPLETIONS"],
        "",
    );
    assert!(out.status.success());
    assert!(!support::normalize_pty(&out.stdout).contains(COMPLETION_TIP));
    assert!(path.is_dir());
}

#[test]
fn completion_tip_shows_after_recognized_failing_action() {
    if !pty_available() {
        return;
    }
    let t = Temp::new();
    let out = t.pty(
        &["compat", "openspec", "show", "missing", "--type", "spec"],
        &[("SHELL", "/bin/bash")],
        &["OPENSPEC_NO_COMPLETIONS"],
        "",
    );
    assert_eq!(out.status.code(), Some(1));
    let combined = support::normalize_pty(&out.stdout);
    assert!(combined.contains(COMPLETION_TIP), "{combined}");
    assert_eq!(parse_config(&t)["completionTipSeen"], true);
}

#[test]
fn standalone_tip_is_suppressed_for_engine_standalone_mapping() {
    if !pty_available() {
        return;
    }
    let t = Temp::new();
    fs::create_dir_all(t.project.join("openspec")).unwrap();
    fs::write(
        t.project.join("openspec/config.yaml"),
        "schema: spec-driven\n",
    )
    .unwrap();
    config_file(
        &t,
        "{\n  \"featureFlags\": {},\n  \"profile\": \"core\",\n  \"delivery\": \"skills\"\n}\n",
    );
    let out = t.pty(
        &["compat", "openspec", "update"],
        &[("OPEN_SPEC_INTERACTIVE", "0")],
        &[],
        "",
    );
    let combined = format!(
        "{}{}",
        support::normalize_pty(&out.stdout),
        support::normalize_pty(&out.stderr)
    );
    assert!(
        !combined.contains(STANDALONE_TIP),
        "standalone tip must be suppressed:\n{combined}"
    );
    assert!(!parse_config(&t).to_string().contains("standaloneTipSeen"));
    assert!(
        !t.read_config().contains("standaloneTipSeen"),
        "{}",
        t.read_config()
    );
}

// ===================== I18-R3: version check =====================

fn check_temp(temp: &Temp, args: &[&str], envs: &[(&str, &str)]) -> Output {
    let mut all = vec!["compat", "openspec"];
    all.extend_from_slice(args);
    temp.run_env(
        &all,
        envs,
        &[
            "CI",
            "DO_NOT_TRACK",
            "OPENSPEC_NO_UPDATE_CHECK",
            "OPENSPEC_NO_COMPLETIONS",
            "NODE_ENV",
        ],
    )
}

const FEED_250_241: &str = "<feed>\
<link href=\"https://github.com/Fission-AI/OpenSpec/releases/tag/v2.5.0\"/>\
<link href=\"https://github.com/Fission-AI/OpenSpec/releases/tag/v2.4.1\"/>\
</feed>";

#[test]
fn version_check_disabled_gates_skip_all_transport() {
    for (envs, label) in [
        (vec![("OPENSPEC_NO_UPDATE_CHECK", "")], "defined empty"),
        (vec![("OPENSPEC_NO_UPDATE_CHECK", "1")], "defined one"),
        (vec![("NODE_ENV", "test")], "node env test"),
    ] {
        let t = Temp::new();
        t.with_fake_curl();
        t.set_atom(FEED_250_241, 200);
        t.set_probe("2.5.0", 200);
        let human = check_temp(&t, &["version", "--check"], &envs);
        assert!(human.status.success(), "{label}: {}", stderr(&human));
        assert_eq!(
            stdout(&human),
            "OpenSpec 2.4.1 (standalone)\nUpdate check disabled.\n",
            "{label}"
        );
        assert!(stderr(&human).is_empty(), "{label}: {}", stderr(&human));
        let json_run = check_temp(&t, &["version", "--json", "--check"], &envs);
        assert!(json_run.status.success(), "{label}");
        let value = json(&json_run);
        assert_eq!(value["update"]["status"], "disabled", "{label}");
        assert!(value["update"]["latest"].is_null(), "{label}");
        assert!(value["update"]["command"].is_null(), "{label}");
        assert_eq!(value["update"]["canSelfUpgrade"], false, "{label}");
        assert_eq!(t.curl_count(), 0, "{label}");
    }
}

#[test]
fn explicit_version_check_ignores_ci_telemetry_and_config_opt_outs() {
    let t = Temp::new();
    t.with_fake_curl();
    t.set_atom(FEED_250_241, 200);
    t.set_probe("2.5.0", 200);
    config_file(&t, "{\"telemetry\":{\"enabled\":false}}\n");
    let out = check_temp(
        &t,
        &["version", "--json", "--check"],
        &[
            ("CI", "1"),
            ("DO_NOT_TRACK", "1"),
            ("OPENSPEC_TELEMETRY", "0"),
            ("npm_config_registry", "http://127.0.0.1:9/npm"),
        ],
    );
    assert!(out.status.success(), "{}", stderr(&out));
    let value = json(&out);
    assert_eq!(value["update"]["status"], "available");
    assert_eq!(value["update"]["latest"], "2.5.0");
    assert_eq!(t.curl_count(), 2);
    let urls = t.curl_urls();
    assert_eq!(
        urls,
        vec![
            "https://github.com/Fission-AI/OpenSpec/releases.atom".to_owned(),
            "https://github.com/Fission-AI/OpenSpec/releases/download/v2.5.0/SHA256SUMS".to_owned(),
        ]
    );
    assert!(
        urls.iter()
            .all(|url| !url.contains("npm") && !url.contains("registry"))
    );
    assert!(!stdout(&out).contains("npm"));

    let invalid = Temp::new();
    invalid.with_fake_curl();
    invalid.set_atom(FEED_250_241, 200);
    invalid.set_probe("2.5.0", 200);
    let path = config_file(&invalid, "{ bad");
    let out = invalid.run_env(
        &["compat", "openspec", "version", "--json", "--check"],
        &[],
        enabled_removes(),
    );
    assert!(out.status.success(), "{}", stderr(&out));
    let value = json(&out);
    assert_eq!(value["update"]["status"], "available");
    assert_eq!(value["update"]["latest"], "2.5.0");
    assert_eq!(fs::read_to_string(&path).unwrap(), "{ bad");
    assert!(
        stderr(&out).contains(&format!(
            "Warning: Invalid JSON in {}, using defaults",
            path.display()
        )),
        "{}",
        stderr(&out)
    );
}

#[test]
fn version_check_available_human_json_order_curl_hardening_and_command_path() {
    let t = Temp::new();
    t.with_fake_curl();
    t.set_atom(FEED_250_241, 200);
    t.set_probe("2.5.0", 200);
    let debug_dir = Path::new(env!("CARGO_BIN_EXE_pentapro"))
        .parent()
        .unwrap()
        .to_path_buf();
    let path = format!("{}:{}:/usr/bin:/bin", debug_dir.display(), t.bin.display());
    let envs = vec![
        ("PATH", path.as_str()),
        ("http_proxy", "http://proxy.example:1"),
        ("https_proxy", "http://proxy.example:2"),
        ("all_proxy", "socks://proxy.example:3"),
        ("no_proxy", "localhost"),
        ("HTTP_PROXY", "http://proxy.example:4"),
        ("HTTPS_PROXY", "http://proxy.example:5"),
        ("ALL_PROXY", "socks://proxy.example:6"),
        ("NO_PROXY", "localhost"),
        ("npm_config_registry", "http://127.0.0.1:9/npm"),
    ];
    let human = check_temp(&t, &["version", "--check"], &envs);
    assert!(human.status.success(), "{}", stderr(&human));
    assert_eq!(
        stdout(&human),
        "OpenSpec 2.4.1 (standalone)\nUpdate available: 2.5.0\n  openspec install\n"
    );
    assert!(stderr(&human).is_empty());
    assert_eq!(
        t.curl_urls(),
        vec![
            "https://github.com/Fission-AI/OpenSpec/releases.atom".to_owned(),
            "https://github.com/Fission-AI/OpenSpec/releases/download/v2.5.0/SHA256SUMS".to_owned(),
        ]
    );

    let atom_argv = t.curl_argv(1);
    assert_eq!(atom_argv[0], "--disable");
    assert!(atom_argv.contains(&"--silent".to_owned()));
    assert!(atom_argv.contains(&"--show-error".to_owned()));
    assert!(
        atom_argv
            .windows(2)
            .any(|pair| pair == ["--proto", "=https"])
    );
    assert!(
        atom_argv
            .windows(2)
            .any(|pair| pair[0] == "--max-time" && pair[1].parse::<f64>().is_ok())
    );
    let max_time: f64 = atom_argv
        .windows(2)
        .find(|pair| pair[0] == "--max-time")
        .map(|pair| pair[1].parse().unwrap())
        .unwrap();
    assert!(max_time > 0.0 && max_time <= 1.5, "{max_time}");
    assert!(
        atom_argv
            .windows(2)
            .any(|pair| pair == ["--location", "--max-redirs"])
    );
    assert!(
        atom_argv
            .windows(2)
            .any(|pair| pair == ["--max-redirs", "3"])
    );
    assert!(
        atom_argv
            .windows(2)
            .any(|pair| pair == ["--proto-redir", "=https"])
    );
    assert!(
        atom_argv
            .windows(2)
            .any(|pair| pair == ["--write-out", "\n%{http_code}"])
    );
    assert_eq!(
        atom_argv.last().unwrap(),
        "https://github.com/Fission-AI/OpenSpec/releases.atom"
    );
    assert!(!atom_argv.iter().any(|arg| arg == "-k"));
    assert_eq!(t.curl_proxy(1), vec!["__unset__"; 8]);

    let probe_argv = t.curl_argv(2);
    assert_eq!(probe_argv[0], "--disable");
    assert!(
        probe_argv
            .windows(2)
            .any(|pair| pair == ["--proto", "=https"])
    );
    assert!(!probe_argv.iter().any(|arg| arg == "--location"));
    assert!(!probe_argv.iter().any(|arg| arg == "--max-redirs"));
    assert!(!probe_argv.iter().any(|arg| arg == "--proto-redir"));
    assert!(!probe_argv.iter().any(|arg| arg == "-k"));
    assert!(probe_argv.windows(2).any(|pair| pair[0] == "--max-time"));
    assert_eq!(
        probe_argv.last().unwrap(),
        "https://github.com/Fission-AI/OpenSpec/releases/download/v2.5.0/SHA256SUMS"
    );
    assert_eq!(t.curl_proxy(2), vec!["__unset__"; 8]);

    let json_run = check_temp(&t, &["version", "--json", "--check"], &envs);
    assert!(json_run.status.success());
    let text = stdout(&json_run);
    let schema = text.find("\"schemaVersion\"").unwrap();
    let version = text.find("\"version\"").unwrap();
    let install = text.find("\"install\"").unwrap();
    let update = text.find("\"update\"").unwrap();
    assert!(schema < version && version < install && install < update);
    let location = text.find("\"location\"").unwrap();
    let package = text.find("\"packageManager\"").unwrap();
    let scope = text.find("\"scope\"").unwrap();
    assert!(location < package && package < scope);
    let status = text.find("\"status\"").unwrap();
    let latest = text.find("\"latest\"").unwrap();
    let command = text.find("\"command\"").unwrap();
    let can = text.find("\"canSelfUpgrade\"").unwrap();
    assert!(status < latest && latest < command && command < can);
    let value = json(&json_run);
    assert_eq!(value["schemaVersion"], 1);
    assert_eq!(value["version"], "2.4.1");
    assert_eq!(value["install"]["scope"], "standalone");
    assert!(value["install"]["packageManager"].is_null());
    assert_eq!(value["update"]["status"], "available");
    assert_eq!(value["update"]["latest"], "2.5.0");
    assert_eq!(value["update"]["command"], "openspec install");
    assert_eq!(value["update"]["canSelfUpgrade"], false);
}

#[test]
fn version_check_quoting_and_path_selection_use_logical_standalone_path() {
    let t = Temp::new();
    t.with_fake_curl();
    t.set_atom(FEED_250_241, 200);
    t.set_probe("2.5.0", 200);
    let current = Path::new(env!("CARGO_BIN_EXE_pentapro")).to_path_buf();
    let sibling = current.parent().unwrap().join("openspec");
    let logical = if sibling.exists() { sibling } else { current };
    let expected = format!(
        "'{}' install",
        logical.to_string_lossy().replace('\'', "'\\''")
    );
    let out = check_temp(
        &t,
        &["version", "--json", "--check"],
        &[("PATH", &format!("{}:/usr/bin:/bin", t.bin.display()))],
    );
    assert!(out.status.success(), "{}", stderr(&out));
    assert_eq!(json(&out)["update"]["command"], expected);

    let other = t.root.join("other-bin");
    write_executable(&other.join("openspec"), "#!/bin/sh\nexit 0\n");
    let out = check_temp(
        &t,
        &["version", "--json", "--check"],
        &[(
            "PATH",
            &format!("{}:{}:/usr/bin:/bin", other.display(), t.bin.display()),
        )],
    );
    assert!(out.status.success(), "{}", stderr(&out));
    assert_eq!(json(&out)["update"]["command"], expected);
}

#[test]
fn version_check_current_lower_latest_and_status_lines() {
    let t = Temp::new();
    t.with_fake_curl();
    let feed = "<feed>\
<link href=\"https://github.com/Fission-AI/OpenSpec/releases/tag/v2.5.0\"/>\
<link href=\"https://github.com/Fission-AI/OpenSpec/releases/tag/v2.4.0\"/>\
</feed>";
    t.set_atom(feed, 200);
    t.set_probe("2.5.0", 404);
    let human = check_temp(&t, &["version", "--check"], &[]);
    assert!(human.status.success());
    assert_eq!(
        stdout(&human),
        "OpenSpec 2.4.1 (standalone)\nOpenSpec is up to date.\n"
    );
    let json_run = check_temp(&t, &["version", "--json", "--check"], &[]);
    let value = json(&json_run);
    assert_eq!(value["update"]["status"], "current");
    assert_eq!(value["update"]["latest"], "2.4.0");
    assert!(value["update"]["command"].is_null());
    assert_eq!(value["update"]["canSelfUpgrade"], false);
    assert_eq!(t.curl_urls().len(), 4, "two runs of atom + one probe each");

    let t = Temp::new();
    t.with_fake_curl();
    t.set_atom(
        "<feed><link href=\"https://github.com/Fission-AI/OpenSpec/releases/tag/v2.4.1\"/></feed>",
        200,
    );
    let human = check_temp(&t, &["version", "--check"], &[]);
    assert_eq!(
        stdout(&human),
        "OpenSpec 2.4.1 (standalone)\nOpenSpec is up to date.\n"
    );
    let value = json(&check_temp(&t, &["version", "--json", "--check"], &[]));
    assert_eq!(value["update"]["status"], "current");
    assert_eq!(value["update"]["latest"], "2.4.1");
    assert_eq!(t.curl_count(), 2);
}

#[test]
fn version_check_newer_404_skip_order_dedup_and_unsafe_tags() {
    let t = Temp::new();
    t.with_fake_curl();
    let feed = "<feed>\
<link href=\"https://github.com/Fission-AI/OpenSpec/releases/tag/v99999999999.0.0\"/>\
<link href=\"https://github.com/Fission-AI/OpenSpec/releases/tag/v2.6.0\"/>\
<link href=\"https://github.com/Fission-AI/OpenSpec/releases/tag/v2.6.0\"/>\
<link href=\"https://github.com/Fission-AI/OpenSpec/releases/tag/v2.5.0\"/>\
<link href=\"https://github.com/Fission-AI/OpenSpec/releases/tag/v2.4.1\"/>\
</feed>";
    t.set_atom(feed, 200);
    t.set_probe("2.6.0", 404);
    t.set_probe("2.5.0", 200);
    let out = check_temp(&t, &["version", "--json", "--check"], &[]);
    assert!(out.status.success(), "{}", stderr(&out));
    let value = json(&out);
    assert_eq!(value["update"]["status"], "available");
    assert_eq!(value["update"]["latest"], "2.5.0");
    assert!(!stdout(&out).contains("99999999999"));
    let urls = t.curl_urls();
    assert_eq!(
        urls,
        vec![
            "https://github.com/Fission-AI/OpenSpec/releases.atom".to_owned(),
            "https://github.com/Fission-AI/OpenSpec/releases/download/v2.6.0/SHA256SUMS".to_owned(),
            "https://github.com/Fission-AI/OpenSpec/releases/download/v2.5.0/SHA256SUMS".to_owned(),
        ]
    );
    assert_eq!(t.curl_count(), 3);
}

#[test]
fn version_check_all_newer_404_or_exhausted_is_offline_with_null_latest() {
    let feed = "<feed>\
<link href=\"https://github.com/Fission-AI/OpenSpec/releases/tag/v2.5.0\"/>\
<link href=\"https://github.com/Fission-AI/OpenSpec/releases/tag/v2.5.1\"/>\
</feed>";
    let t = Temp::new();
    t.with_fake_curl();
    t.set_atom(feed, 200);
    t.set_probe("2.5.0", 404);
    t.set_probe("2.5.1", 404);
    let human = check_temp(&t, &["version", "--check"], &[]);
    assert!(human.status.success());
    assert_eq!(
        stdout(&human),
        "OpenSpec 2.4.1 (standalone)\nCould not check for updates.\n"
    );
    let value = json(&check_temp(&t, &["version", "--json", "--check"], &[]));
    assert_eq!(value["update"]["status"], "offline");
    assert!(value["update"]["latest"].is_null());
    assert!(value["update"]["command"].is_null());
    assert_eq!(value["update"]["canSelfUpgrade"], false);
    assert_eq!(t.curl_count(), 6);

    let empty = Temp::new();
    empty.with_fake_curl();
    empty.set_atom("<feed></feed>", 200);
    let value = json(&check_temp(&empty, &["version", "--json", "--check"], &[]));
    assert_eq!(value["update"]["status"], "offline");
    assert!(value["update"]["latest"].is_null());
    assert_eq!(empty.curl_count(), 1);
}

#[test]
fn version_check_probe_3xx_accepted_and_other_status_aborts_offline() {
    let t = Temp::new();
    t.with_fake_curl();
    t.set_atom(FEED_250_241, 200);
    t.set_probe("2.5.0", 302);
    let value = json(&check_temp(&t, &["version", "--json", "--check"], &[]));
    assert_eq!(value["update"]["status"], "available");
    assert_eq!(value["update"]["latest"], "2.5.0");

    let t = Temp::new();
    t.with_fake_curl();
    let feed = "<feed>\
<link href=\"https://github.com/Fission-AI/OpenSpec/releases/tag/v2.5.0\"/>\
<link href=\"https://github.com/Fission-AI/OpenSpec/releases/tag/v2.5.1\"/>\
</feed>";
    t.set_atom(feed, 200);
    t.set_probe("2.5.0", 500);
    t.set_probe("2.5.1", 200);
    let value = json(&check_temp(&t, &["version", "--json", "--check"], &[]));
    assert_eq!(value["update"]["status"], "offline");
    assert!(value["update"]["latest"].is_null());
    assert_eq!(t.curl_count(), 2, "500 must stop before later probes");
}

#[test]
fn version_check_feed_failure_timeout_oversize_and_missing_curl_are_offline() {
    let feed_fail = Temp::new();
    feed_fail.with_fake_curl();
    feed_fail.set_atom(FEED_250_241, 500);
    let out = check_temp(&feed_fail, &["version", "--check"], &[]);
    assert!(out.status.success());
    assert_eq!(
        stdout(&out),
        "OpenSpec 2.4.1 (standalone)\nCould not check for updates.\n"
    );
    assert_eq!(feed_fail.curl_count(), 1);

    let feed_bad = Temp::new();
    feed_bad.with_fake_curl();
    feed_bad.set_atom("not an atom feed", 200);
    let value = json(&check_temp(
        &feed_bad,
        &["version", "--json", "--check"],
        &[],
    ));
    assert_eq!(value["update"]["status"], "offline");
    assert!(value["update"]["latest"].is_null());

    let timeout = Temp::new();
    timeout.with_fake_curl();
    timeout.set_atom(FEED_250_241, 200);
    timeout.set_fake("curl_sleep", "1");
    let started = Instant::now();
    let out = check_temp(&timeout, &["version", "--check"], &[]);
    assert!(out.status.success());
    assert!(
        started.elapsed() >= Duration::from_millis(1200),
        "{:?}",
        started.elapsed()
    );
    assert!(started.elapsed() < Duration::from_secs(4));
    assert_eq!(
        stdout(&out),
        "OpenSpec 2.4.1 (standalone)\nCould not check for updates.\n"
    );
    assert_eq!(timeout.curl_count(), 1);

    let oversize = Temp::new();
    oversize.with_fake_curl();
    oversize.set_atom(&"x".repeat(300_000), 200);
    let out = check_temp(&oversize, &["version", "--emergency"], &[]);
    // Unknown options have no hooks; use the real check below.
    assert_eq!(out.status.code(), Some(1));
    let out = check_temp(&oversize, &["version", "--json", "--check"], &[]);
    let value = json(&out);
    assert_eq!(value["update"]["status"], "offline");
    assert!(value["update"]["latest"].is_null());

    let missing = Temp::new();
    missing.with_fake_curl();
    missing.set_atom(FEED_250_241, 200);
    fs::remove_file(missing.bin.join("curl")).unwrap();
    let out = check_temp(
        &missing,
        &["version", "--check"],
        &[("PATH", missing.empty_bin.to_str().unwrap())],
    );
    assert!(out.status.success());
    assert!(stderr(&out).is_empty(), "{}", stderr(&out));
    assert_eq!(
        stdout(&out),
        "OpenSpec 2.4.1 (standalone)\nCould not check for updates.\n"
    );
}

#[test]
fn transport_bounds_stderr_drain_and_maps_overflow_offline() {
    let t = Temp::new();
    t.with_fake_curl();
    t.set_atom(FEED_250_241, 200);
    t.set_probe("2.5.0", 200);
    t.set_fake("curl_stderr_huge", "1");
    let started = Instant::now();
    let out = check_temp(&t, &["version", "--json", "--check"], &[]);
    assert!(out.status.success(), "{}", stderr(&out));
    assert!(started.elapsed() < Duration::from_secs(4));
    let value = json(&out);
    assert_eq!(value["update"]["status"], "offline");
    assert!(value["update"]["latest"].is_null());
    assert_eq!(t.curl_count(), 1);
}

#[test]
fn version_without_check_stays_local_and_ignores_update_guards() {
    let t = Temp::new();
    t.with_fake_curl();
    t.set_atom(FEED_250_241, 200);
    t.set_probe("2.5.0", 200);
    let out = t.run(&["compat", "openspec", "version"]);
    assert!(out.status.success());
    assert_eq!(stdout(&out), "OpenSpec 2.4.1 (standalone)\n");
    let out = t.run(&["compat", "openspec", "version", "--json"]);
    let value = json(&out);
    assert!(value.get("update").is_none());
    assert_eq!(t.curl_count(), 0);
}

// ===================== I18-R4: real update =====================

fn init_project(temp: &Temp, tools: &str) {
    let out = temp.compat(&["init", "--tools", tools, "--scope", "project"]);
    assert!(out.status.success(), "init failed: {}", stderr(&out));
}

fn update_config(temp: &Temp) {
    temp.write_config(
        "{\n  \"featureFlags\": {},\n  \"profile\": \"core\",\n  \"delivery\": \"skills\",\n  \"telemetry\": {\n    \"enabled\": true,\n    \"noticeSeen\": true,\n    \"anonymousId\": \"preset-id\"\n  }\n}\n",
    );
}

fn update_enabled_removes() -> &'static [&'static str] {
    &[
        "CI",
        "DO_NOT_TRACK",
        "OPENSPEC_TELEMETRY",
        "OPENSPEC_NO_UPDATE_CHECK",
    ]
}

fn update_path(temp: &Temp) -> String {
    let debug_dir = Path::new(env!("CARGO_BIN_EXE_pentapro"))
        .parent()
        .unwrap()
        .to_path_buf();
    format!(
        "{}:{}:/usr/bin:/bin",
        debug_dir.display(),
        temp.bin.display()
    )
}

#[test]
fn update_dry_run_skips_live_update_check_and_standalone_tip() {
    let t = Temp::new();
    t.with_fake_curl();
    t.set_atom(FEED_250_241, 200);
    t.set_probe("2.5.0", 200);
    init_project(&t, "claude");
    update_config(&t);
    let path = update_path(&t);
    for args in [
        vec!["compat", "openspec", "update", "--dry-run"],
        vec!["compat", "openspec", "update", "--dry-run", "--json"],
    ] {
        let out = t.run_env(&args, &[("PATH", path.as_str())], update_enabled_removes());
        assert!(out.status.success(), "{args:?}: {}", stderr(&out));
        let text = stdout(&out);
        assert!(
            !text.contains("A newer OpenSpec CLI is available"),
            "{text}"
        );
        assert!(!text.contains(STANDALONE_TIP), "{text}");
        assert!(!text.contains("\u{1b}["), "{text}");
        let urls = t.curl_urls();
        assert!(
            urls.iter().all(|url| !url.contains("releases")),
            "dry-run must not query releases: {urls:?}"
        );
        assert!(!t.read_config().contains("standaloneTipSeen"));
    }
}

#[test]
fn update_json_without_dry_run_fails_early_without_check_or_note() {
    let t = Temp::new();
    t.with_fake_curl();
    t.set_atom(FEED_250_241, 200);
    let out = t.run_env(&["compat", "openspec", "update", "--json"], &[], &[]);
    assert_eq!(out.status.code(), Some(1));
    assert!(stdout(&out).is_empty());
    assert_eq!(stderr(&out), "--json is only available with --dry-run.\n");
    assert_eq!(t.curl_count(), 0);
}

#[test]
fn update_available_prints_exact_note_after_ok_without_self_upgrade() {
    let t = Temp::new();
    t.with_fake_curl();
    write_executable(
        &t.bin.join("npm"),
        "#!/bin/sh\necho invoked >> \"$I18_FAKE_DIR/npm_count\"\nexit 0\n",
    );
    t.set_atom(FEED_250_241, 200);
    t.set_probe("2.5.0", 200);
    init_project(&t, "claude");
    update_config(&t);
    let path = update_path(&t);
    let out = t.run_env(
        &["compat", "openspec", "update"],
        &[("PATH", path.as_str())],
        update_enabled_removes(),
    );
    assert!(out.status.success(), "{}", stderr(&out));
    let text = stdout(&out);
    assert!(
        text.ends_with(
            "\nA newer OpenSpec CLI is available (v2.4.1 → v2.5.0).\n  openspec install\n  Then run \"openspec update\" again to pick up new workflows.\n"
        ),
        "{text:?}"
    );
    assert!(!text.contains("\u{1b}["), "{text:?}");
    assert!(!text.contains("npm"), "{text:?}");
    assert!(!text.contains("uninstall"), "{text:?}");
    assert!(
        !t.fake_path("npm_count").exists(),
        "npm must not be spawned"
    );
    assert!(!t.read_config().contains("standaloneTipSeen"));
    let urls = t.curl_urls();
    assert_eq!(
        urls.iter()
            .filter(|url| *url == "https://github.com/Fission-AI/OpenSpec/releases.atom")
            .count(),
        1,
        "update must not rerun the check: {urls:?}"
    );
    assert!(
        urls.iter().any(|url| url
            == "https://github.com/Fission-AI/OpenSpec/releases/download/v2.5.0/SHA256SUMS"),
        "{urls:?}"
    );
    assert!(stderr(&out).is_empty(), "{}", stderr(&out));
}

#[test]
fn update_ok_exit_one_still_prints_note_and_preserves_exit() {
    let t = Temp::new();
    t.with_fake_curl();
    t.set_atom(FEED_250_241, 200);
    t.set_probe("2.5.0", 200);
    init_project(&t, "claude,bob");
    let bob_skills = t.project.join(".bob/skills");
    fs::remove_dir_all(&bob_skills).unwrap();
    fs::write(&bob_skills, "not a directory\n").unwrap();
    update_config(&t);
    let path = update_path(&t);
    let out = t.run_env(
        &["compat", "openspec", "update"],
        &[("PATH", path.as_str())],
        update_enabled_removes(),
    );
    assert_eq!(out.status.code(), Some(1), "{}", stderr(&out));
    let text = stdout(&out);
    assert!(text.contains("Failed: bob"), "{text}");
    assert!(
        text.ends_with(
            "\nA newer OpenSpec CLI is available (v2.4.1 → v2.5.0).\n  openspec install\n  Then run \"openspec update\" again to pick up new workflows.\n"
        ),
        "{text:?}"
    );
    assert!(!t.read_config().contains("standaloneTipSeen"));
}

#[test]
fn update_integration_error_offline_current_and_disabled_have_no_note() {
    // IntegrationError: missing project directory.
    let error = Temp::new();
    error.with_fake_curl();
    error.set_atom(FEED_250_241, 200);
    error.set_probe("2.5.0", 200);
    update_config(&error);
    let path = update_path(&error);
    let out = error.run_env(
        &["compat", "openspec", "update"],
        &[("PATH", path.as_str())],
        update_enabled_removes(),
    );
    assert_eq!(out.status.code(), Some(1));
    assert!(!stdout(&out).contains("A newer OpenSpec CLI is available"));
    assert!(
        stderr(&out).contains("No OpenSpec directory found"),
        "{}",
        stderr(&out)
    );

    // Offline passive check: update succeeds with no note.
    let offline = Temp::new();
    offline.with_fake_curl();
    offline.set_fake("curl_fail", "1");
    init_project(&offline, "claude");
    update_config(&offline);
    let path = update_path(&offline);
    let out = offline.run_env(
        &["compat", "openspec", "update"],
        &[("PATH", path.as_str())],
        update_enabled_removes(),
    );
    assert_eq!(out.status.code(), Some(0), "{}", stderr(&out));
    assert!(!stdout(&out).contains("A newer OpenSpec CLI is available"));
    assert!(
        offline
            .curl_urls()
            .iter()
            .any(|url| url.contains("releases.atom"))
    );

    // Current latest: no note and no probe.
    let current = Temp::new();
    current.with_fake_curl();
    current.set_atom(
        "<feed><link href=\"https://github.com/Fission-AI/OpenSpec/releases/tag/v2.4.1\"/></feed>",
        200,
    );
    init_project(&current, "claude");
    update_config(&current);
    let path = update_path(&current);
    let out = current.run_env(
        &["compat", "openspec", "update"],
        &[("PATH", path.as_str())],
        update_enabled_removes(),
    );
    assert_eq!(out.status.code(), Some(0), "{}", stderr(&out));
    assert!(!stdout(&out).contains("A newer OpenSpec CLI is available"));
    assert!(
        current
            .curl_urls()
            .iter()
            .all(|url| !url.contains("SHA256SUMS"))
    );

    // Disabled passive gates: CI, telemetry env opt-out, config false.
    for (label, envs, config_body) in [
        ("ci", vec![("CI", "1")], None),
        ("env", vec![("OPENSPEC_TELEMETRY", "0")], None),
        (
            "config",
            vec![],
            Some("{\"profile\":\"core\",\"telemetry\":{\"enabled\":false}}\n"),
        ),
    ] {
        let t = Temp::new();
        t.with_fake_curl();
        t.set_atom(FEED_250_241, 200);
        t.set_probe("2.5.0", 200);
        init_project(&t, "claude");
        if let Some(body) = config_body {
            t.write_config(body);
        }
        let out = t.run_env(
            &["compat", "openspec", "update"],
            &envs,
            &["OPENSPEC_NO_UPDATE_CHECK", "OPENSPEC_NO_COMPLETIONS"],
        );
        assert_eq!(out.status.code(), Some(0), "{label}: {}", stderr(&out));
        assert!(
            !stdout(&out).contains("A newer OpenSpec CLI is available"),
            "{label}"
        );
        assert_eq!(
            t.curl_count(),
            0,
            "{label}: disabled passive check made request"
        );
        assert!(!t.read_config().contains("standaloneTipSeen"), "{label}");
    }
}

// ===================== I18-R5: standalone install =====================

const DEFAULT_INSTALLER_URL: &str =
    "https://raw.githubusercontent.com/Fission-AI/OpenSpec/main/scripts/binary/install.sh";

fn install_dir(temp: &Temp) -> PathBuf {
    temp.root.join("install-target")
}

#[test]
fn install_version_validation_and_usage_errors_before_effects() {
    let t = Temp::new();
    t.with_fake_sh();
    let target = install_dir(&t);
    for bad in [
        "v",
        "2.2",
        "2.2.0.1",
        "2.2.0+build",
        "latest ",
        "v2.3.0-",
        "v2.3.0-beta+build",
        "vv2.3.0",
        "v2.3.0-beta_1",
        "12345678901.0.0",
        "abc",
    ] {
        let out = t.compat(&["install", bad]);
        assert_eq!(out.status.code(), Some(1), "{bad}: {}", stderr(&out));
        assert!(stdout(&out).is_empty(), "{bad}");
        assert_eq!(
            stderr(&out),
            format!(
                "✖ Error: Not a release version: {bad}. Use one like 1.15.0, or leave it out for the latest.\n"
            ),
            "{bad}"
        );
    }
    assert_eq!(t.sh_count(), 0);
    assert!(!target.exists());
    assert!(!t.home.join(".local").exists());

    let help = t.compat(&["install", "--help"]);
    assert!(help.status.success());
    assert!(stdout(&help).contains("Usage:"));
    let unknown = t.compat(&["install", "--bogus"]);
    assert_eq!(unknown.status.code(), Some(1));
    assert_eq!(stderr(&unknown), "error: unknown option '--bogus'\n");
    let too_many = t.compat(&["install", "1.0.0", "2.0.0"]);
    assert_eq!(too_many.status.code(), Some(1));
    assert_eq!(stderr(&too_many), "error: too many arguments\n");
    assert_eq!(t.sh_count(), 0);
}

#[test]
fn install_check_source_accepts_examples_and_rejects_unsafe_values_before_spawn() {
    let rejected = [
        (
            "http://localhost:80@evil.example/x",
            "OPENSPEC_DOWNLOAD_URL must use https (or http to localhost): http://localhost:80@evil.example/x",
        ),
        (
            "http://localhost@evil.example",
            "OPENSPEC_DOWNLOAD_URL must use https (or http to localhost): http://localhost@evil.example",
        ),
        (
            "https://user@mirror.example.com",
            "OPENSPEC_DOWNLOAD_URL must use https (or http to localhost): https://user@mirror.example.com",
        ),
        (
            "http://127.0.0.1.evil.example/",
            "OPENSPEC_DOWNLOAD_URL must use https (or http to localhost): http://127.0.0.1.evil.example/",
        ),
        (
            "http://localhost.evil.example",
            "OPENSPEC_DOWNLOAD_URL must use https (or http to localhost): http://localhost.evil.example",
        ),
        (
            "http://mirror.example.com",
            "OPENSPEC_DOWNLOAD_URL must use https (or http to localhost): http://mirror.example.com",
        ),
        (
            "ftp://localhost/",
            "OPENSPEC_DOWNLOAD_URL must use https (or http to localhost): ftp://localhost/",
        ),
        ("not a url", "OPENSPEC_DOWNLOAD_URL is not a URL: not a url"),
    ];
    let t = Temp::new();
    t.with_fake_sh();
    let target = install_dir(&t);
    for (value, expected) in rejected {
        let out = t.compat_env(
            &["install", "latest"],
            &[
                ("OPENSPEC_DOWNLOAD_URL", value),
                ("OPENSPEC_INSTALL_DIR", target.to_str().unwrap()),
            ],
            &[],
        );
        assert_eq!(out.status.code(), Some(1), "{value}");
        assert!(stdout(&out).is_empty(), "{value}");
        assert_eq!(stderr(&out), format!("✖ Error: {expected}\n"), "{value}");
        assert_eq!(t.sh_count(), 0, "{value} spawned installer");
    }

    let accepted = [
        (
            "https://mirror.example.com/openspec/",
            "https://mirror.example.com/openspec",
        ),
        ("http://127.0.0.1:8765", "http://127.0.0.1:8765"),
        ("http://localhost:9/x", "http://localhost:9/x"),
        ("http://[::1]:8/x", "http://[::1]:8/x"),
    ];
    let accepted_temp = Temp::new();
    accepted_temp.with_fake_sh();
    accepted_temp.set_fake("sh_create", "1");
    let target = install_dir(&accepted_temp);
    for (index, (value, normalized)) in accepted.iter().enumerate() {
        let out = accepted_temp.compat_env(
            &["install", "latest"],
            &[
                ("OPENSPEC_DOWNLOAD_URL", value),
                ("OPENSPEC_INSTALL_DIR", target.to_str().unwrap()),
            ],
            &[],
        );
        assert!(out.status.success(), "{value}: {}", stderr(&out));
        let argv = accepted_temp.sh_argv(index + 1);
        assert_eq!(
            argv.last().unwrap(),
            &format!("{normalized}/install.sh"),
            "{value}"
        );
    }

    let releases = Temp::new();
    releases.with_fake_sh();
    releases.set_fake("sh_create", "1");
    let target = install_dir(&releases);
    let out = releases.compat_env(
        &["install"],
        &[
            (
                "OPENSPEC_RELEASES_URL",
                "https://mirror.example.com/openspec/",
            ),
            ("OPENSPEC_INSTALL_DIR", target.to_str().unwrap()),
        ],
        &[],
    );
    assert!(out.status.success(), "{}", stderr(&out));
    assert_eq!(
        releases.sh_argv(1).last().unwrap(),
        DEFAULT_INSTALLER_URL,
        "OPENSPEC_RELEASES_URL must be validated then ignored for script selection"
    );
    let invalid = releases.compat_env(
        &["install"],
        &[("OPENSPEC_RELEASES_URL", "ftp://localhost/")],
        &[],
    );
    assert_eq!(invalid.status.code(), Some(1));
    assert_eq!(
        stderr(&invalid),
        "✖ Error: OPENSPEC_RELEASES_URL must use https (or http to localhost): ftp://localhost/\n"
    );
    assert_eq!(releases.sh_count(), 1);
    let empty = releases.compat_env(
        &["install"],
        &[
            ("OPENSPEC_RELEASES_URL", ""),
            ("OPENSPEC_INSTALL_DIR", target.to_str().unwrap()),
        ],
        &[],
    );
    assert!(empty.status.success(), "{}", stderr(&empty));
}

#[test]
fn install_target_env_truthiness_relative_resolution_and_defaults() {
    let t = Temp::new();
    t.with_fake_sh();
    t.set_fake("sh_create", "1");
    let out = t.compat_env(
        &["install", "latest"],
        &[
            ("OPENSPEC_INSTALL_DIR", "relative/install"),
            ("OPENSPEC_INSTALL_NAME", "custom-bin"),
        ],
        &[],
    );
    assert!(out.status.success(), "{}", stderr(&out));
    let expected_dir = t.project.join("relative/install");
    let argv = t.sh_argv(1);
    assert_eq!(
        argv,
        vec![
            "-c".to_owned(),
            POSIX_RUNNER.to_owned(),
            "openspec-install".to_owned(),
            DEFAULT_INSTALLER_URL.to_owned(),
        ]
    );
    let env = t.sh_env(1);
    assert_eq!(env[0], expected_dir.display().to_string());
    assert_eq!(env[1], "custom-bin");
    assert_eq!(env[2], "__unset__");
    assert_eq!(env[3], "__unset__");
    assert!(expected_dir.join("custom-bin").is_file());
    assert_eq!(
        stdout(&out),
        "\nCheck with 'openspec version'; it shows (standalone).\n"
    );

    // Name without dir is ignored; default target is HOME/.local/bin/openspec.
    let t = Temp::new();
    t.with_fake_sh();
    t.set_fake("sh_create", "1");
    let out = t.compat_env(
        &["install", "latest"],
        &[("OPENSPEC_INSTALL_NAME", "ignored-name")],
        &[],
    );
    assert!(out.status.success(), "{}", stderr(&out));
    let env = t.sh_env(1);
    assert_eq!(env[0], t.home.join(".local/bin").display().to_string());
    assert_eq!(env[1], "openspec");
    assert!(t.home.join(".local/bin/openspec").is_file());

    // Empty name inside env dir falls back to default name; empty dir is ignored.
    let t = Temp::new();
    t.with_fake_sh();
    t.set_fake("sh_create", "1");
    let dir = t.root.join("custom-dir");
    let out = t.compat_env(
        &["install", "latest"],
        &[
            ("OPENSPEC_INSTALL_DIR", dir.to_str().unwrap()),
            ("OPENSPEC_INSTALL_NAME", ""),
        ],
        &[],
    );
    assert!(out.status.success(), "{}", stderr(&out));
    let env = t.sh_env(1);
    assert_eq!(env[0], dir.display().to_string());
    assert_eq!(env[1], "openspec");
    assert!(dir.join("openspec").is_file());

    let t = Temp::new();
    t.with_fake_sh();
    t.set_fake("sh_create", "1");
    let out = t.compat_env(
        &["install", "latest"],
        &[("OPENSPEC_INSTALL_DIR", ""), ("OPENSPEC_INSTALL_NAME", "x")],
        &[],
    );
    assert!(out.status.success(), "{}", stderr(&out));
    let env = t.sh_env(1);
    assert_eq!(env[0], t.home.join(".local/bin").display().to_string());
    assert_eq!(env[1], "openspec");
}

#[test]
fn install_missing_home_error_and_env_dir_without_home() {
    let t = Temp::new();
    t.with_fake_sh();
    let out = t.run_env(
        &["compat", "openspec", "install"],
        &[],
        &["HOME", "USERPROFILE", "XDG_CONFIG_HOME"],
    );
    assert_eq!(out.status.code(), Some(1));
    assert!(stdout(&out).is_empty());
    assert_eq!(
        stderr(&out),
        "✖ Error: Could not resolve the home directory for the standalone install.\n"
    );
    assert_eq!(t.sh_count(), 0);

    let t = Temp::new();
    t.with_fake_sh();
    t.set_fake("sh_create", "1");
    let dir = install_dir(&t);
    let out = t.run_env(
        &["compat", "openspec", "install"],
        &[("OPENSPEC_INSTALL_DIR", dir.to_str().unwrap())],
        &["HOME", "USERPROFILE", "XDG_CONFIG_HOME"],
    );
    assert!(out.status.success(), "{}", stderr(&out));
    assert_eq!(t.sh_count(), 1);
    assert_eq!(t.sh_env(1)[0], dir.display().to_string());
    assert!(dir.join("openspec").is_file());
}

#[test]
fn install_collision_refuses_engine_and_shim_before_spawn() {
    let t = Temp::new();
    t.with_fake_sh();
    let bin = Path::new(env!("CARGO_BIN_EXE_pentapro"));
    let engine_dir = bin.parent().unwrap();
    let engine_name = bin.file_name().unwrap().to_str().unwrap();
    for (name, dir) in [
        (Some(engine_name), engine_dir.to_path_buf()),
        (None, engine_dir.to_path_buf()),
    ] {
        let target = engine_dir.join(name.unwrap_or("openspec"));
        let mut extra = vec![(
            "OPENSPEC_INSTALL_DIR".to_owned(),
            dir.to_string_lossy().into_owned(),
        )];
        if let Some(name) = name {
            extra.push(("OPENSPEC_INSTALL_NAME".to_owned(), name.to_owned()));
        }
        let extra_refs: Vec<(&str, &str)> = extra
            .iter()
            .map(|(key, value)| (key.as_str(), value.as_str()))
            .collect();
        let out = t.compat_env(&["install", "latest"], &extra_refs, &[]);
        assert_eq!(out.status.code(), Some(1));
        assert!(stdout(&out).is_empty());
        assert_eq!(
            stderr(&out),
            format!(
                "✖ Error: Refusing to install the standalone binary over the running PentaPRO Engine or openspec shim: {}. Choose another OPENSPEC_INSTALL_DIR or OPENSPEC_INSTALL_NAME.\n",
                target.display()
            )
        );
    }
    assert_eq!(t.sh_count(), 0);

    let canonical_engine_dir = fs::canonicalize(engine_dir).unwrap();
    for name in [
        format!("/{engine_name}"),
        format!("./{engine_name}"),
        format!("sub/../{engine_name}"),
        "/openspec".to_owned(),
    ] {
        let target = canonical_engine_dir.join(name.rsplit('/').next().unwrap_or(engine_name));
        let out = t.compat_env(
            &["install", "latest"],
            &[
                ("OPENSPEC_INSTALL_DIR", engine_dir.to_str().unwrap()),
                ("OPENSPEC_INSTALL_NAME", name.as_str()),
            ],
            &[],
        );
        assert_eq!(out.status.code(), Some(1), "{name}");
        assert!(stdout(&out).is_empty(), "{name}");
        assert_eq!(
            stderr(&out),
            format!(
                "✖ Error: Refusing to install the standalone binary over the running PentaPRO Engine or openspec shim: {}. Choose another OPENSPEC_INSTALL_DIR or OPENSPEC_INSTALL_NAME.\n",
                target.display()
            ),
            "{name}"
        );
        assert_eq!(t.sh_count(), 0, "{name}");
    }

    #[cfg(unix)]
    {
        use std::os::unix::fs::symlink;
        let link = t.root.join("engine-link");
        symlink(engine_dir, &link).unwrap();
        let target = fs::canonicalize(link.join(engine_name)).unwrap();
        let dir_text = link.display().to_string();
        let out = t.compat_env(
            &["install", "latest"],
            &[
                ("OPENSPEC_INSTALL_DIR", dir_text.as_str()),
                ("OPENSPEC_INSTALL_NAME", engine_name),
            ],
            &[],
        );
        assert_eq!(out.status.code(), Some(1));
        assert_eq!(
            stderr(&out),
            format!(
                "✖ Error: Refusing to install the standalone binary over the running PentaPRO Engine or openspec shim: {}. Choose another OPENSPEC_INSTALL_DIR or OPENSPEC_INSTALL_NAME.\n",
                target.display()
            )
        );
        assert_eq!(t.sh_count(), 0);
    }
}

#[test]
fn install_symlink_parent_traversal_collision_refuses_engine_and_shim() {
    let t = Temp::new();
    t.with_fake_sh();
    let other = t.root.join("other");
    fs::create_dir_all(other.join("dir")).unwrap();
    let copied_engine = other.join("pentapro");
    link_or_copy_test_executable(Path::new(env!("CARGO_BIN_EXE_pentapro")), &copied_engine);
    assert!(
        fs::metadata(&copied_engine).unwrap().permissions().mode() & 0o111 != 0,
        "test executable must remain executable"
    );
    let base = t.root.join("base");
    fs::create_dir_all(&base).unwrap();
    let link = base.join("link");
    std::os::unix::fs::symlink(other.join("dir"), &link).unwrap();
    let base_text = base.to_string_lossy().into_owned();
    let link_text = link.to_string_lossy().into_owned();
    let copied_shim = other.join("openspec");
    let cases: Vec<(&str, &str, PathBuf)> = vec![
        (&base_text, "link/../pentapro", copied_engine.clone()),
        (&base_text, "link/../openspec", copied_shim.clone()),
        (&link_text, "../pentapro", copied_engine.clone()),
        (&link_text, "../openspec", copied_shim.clone()),
    ];
    for (dir, name, expected) in cases {
        let mut command = t.command_program(
            &copied_engine,
            &["compat", "openspec", "install", "latest"],
            &[
                ("OPENSPEC_INSTALL_DIR", dir),
                ("OPENSPEC_INSTALL_NAME", name),
            ],
            &[],
        );
        let out = output_with_exec_busy_retry(&mut command);
        assert_eq!(out.status.code(), Some(1), "{dir}/{name}");
        assert!(out.stdout.is_empty(), "{dir}/{name}");
        assert_eq!(
            String::from_utf8_lossy(&out.stderr),
            format!(
                "✖ Error: Refusing to install the standalone binary over the running PentaPRO Engine or openspec shim: {}. Choose another OPENSPEC_INSTALL_DIR or OPENSPEC_INSTALL_NAME.\n",
                expected.display()
            ),
            "{dir}/{name}"
        );
        assert_eq!(t.sh_count(), 0, "{dir}/{name}");
    }
}

#[test]
fn install_posix_runner_argv_env_inheritance_and_inherited_stdio() {
    let t = Temp::new();
    t.with_fake_sh();
    t.set_fake("sh_create", "1");
    t.set_fake("sh_stdout", "installer-out\n");
    t.set_fake("sh_stderr", "installer-err\n");
    let dir = install_dir(&t);
    let dir_text = dir.display().to_string();
    let out = t.compat_env(
        &["install", "v2.5.0-beta.1"],
        &[
            ("OPENSPEC_INSTALL_DIR", dir_text.as_str()),
            ("OPENSPEC_INSTALL_NAME", "custom"),
            (
                "OPENSPEC_DOWNLOAD_URL",
                "https://mirror.example.com/openspec/",
            ),
            ("OPENSPEC_VERSION", "inherited-version"),
            ("OPENSPEC_INSTALLER_URL", "inherited-installer"),
            ("I18_INHERIT", "marker"),
        ],
        &[],
    );
    assert!(out.status.success(), "{}", stderr(&out));
    assert_eq!(
        t.sh_argv(1),
        vec![
            "-c".to_owned(),
            POSIX_RUNNER.to_owned(),
            "openspec-install".to_owned(),
            "https://mirror.example.com/openspec/install.sh".to_owned(),
        ]
    );
    let env = t.sh_env(1);
    assert_eq!(env[0], dir_text);
    assert_eq!(env[1], "custom");
    assert_eq!(env[2], "v2.5.0-beta.1");
    assert_eq!(env[3], "inherited-installer");
    assert_eq!(env[4], "marker");
    assert!(stdout(&out).contains("installer-out\n"));
    assert!(stderr(&out).contains("installer-err\n"));
    assert!(stdout(&out).contains("\nCheck with 'openspec version'; it shows (standalone).\n"));

    // Latest does not set OPENSPEC_VERSION, but inherits parent values instead of stripping.
    let t = Temp::new();
    t.with_fake_sh();
    t.set_fake("sh_create", "1");
    let dir = install_dir(&t);
    let dir_text = dir.display().to_string();
    let out = t.compat_env(
        &["install", "latest"],
        &[
            ("OPENSPEC_INSTALL_DIR", dir_text.as_str()),
            ("OPENSPEC_VERSION", "parent-version"),
            ("OPENSPEC_INSTALLER_URL", "parent-installer"),
        ],
        &[],
    );
    assert!(out.status.success(), "{}", stderr(&out));
    let env = t.sh_env(1);
    assert_eq!(env[2], "parent-version");
    assert_eq!(env[3], "parent-installer");
}

#[test]
fn install_nonzero_exit_and_spawn_failure_render_exact_error() {
    let t = Temp::new();
    t.with_fake_sh();
    t.set_fake("sh_exit", "7");
    let out = t.compat(&["install", "latest"]);
    assert_eq!(out.status.code(), Some(1));
    assert!(stdout(&out).is_empty());
    assert_eq!(
        stderr(&out),
        format!(
            "✖ Error: The standalone install did not finish (installer: {DEFAULT_INSTALLER_URL}).\n"
        )
    );
    assert_eq!(t.sh_count(), 1);

    let t = Temp::new();
    let out = t.compat_env(
        &["install", "latest"],
        &[("PATH", t.empty_bin.to_str().unwrap())],
        &[],
    );
    assert_eq!(out.status.code(), Some(1));
    assert!(stdout(&out).is_empty());
    assert_eq!(
        stderr(&out),
        format!(
            "✖ Error: The standalone install did not finish (installer: {DEFAULT_INSTALLER_URL}).\n"
        )
    );
}

#[test]
fn install_success_outcomes_path_scan_and_custom_name() {
    // runsStandalone: first PATH copy is the installed executable.
    let t = Temp::new();
    t.with_fake_sh();
    t.set_fake("sh_create", "1");
    let dir = install_dir(&t);
    let path = format!("{}:{}:/usr/bin:/bin", dir.display(), t.bin.display());
    let out = t.compat_env(
        &["install", "latest"],
        &[
            ("OPENSPEC_INSTALL_DIR", dir.to_str().unwrap()),
            ("PATH", path.as_str()),
        ],
        &[],
    );
    assert!(out.status.success(), "{}", stderr(&out));
    assert_eq!(
        stdout(&out),
        "\nopenspec now runs the standalone copy.\nCheck with 'openspec version'; it shows (standalone).\n"
    );
    assert!(dir.join("openspec").is_file());

    // Another PATH copy comes first.
    let t = Temp::new();
    t.with_fake_sh();
    t.set_fake("sh_create", "1");
    let dir = install_dir(&t);
    let other = t.root.join("other-bin");
    let first = other.join("openspec");
    write_executable(&first, "#!/bin/sh\nexit 0\n");
    let path = format!(
        "{}:{}:{}:/usr/bin:/bin",
        other.display(),
        dir.display(),
        t.bin.display()
    );
    let out = t.compat_env(
        &["install", "latest"],
        &[
            ("OPENSPEC_INSTALL_DIR", dir.to_str().unwrap()),
            ("PATH", path.as_str()),
        ],
        &[],
    );
    assert!(out.status.success(), "{}", stderr(&out));
    assert_eq!(
        stdout(&out),
        format!(
            "\n{} comes first on your PATH, so it still runs.\nCheck with 'openspec version'; it shows (standalone).\n",
            first.display()
        )
    );

    // Nothing on PATH.
    let t = Temp::new();
    t.with_fake_sh();
    t.set_fake("sh_create", "1");
    let dir = install_dir(&t);
    let path = format!("{}:/usr/bin:/bin", t.bin.display());
    let out = t.compat_env(
        &["install", "latest"],
        &[
            ("OPENSPEC_INSTALL_DIR", dir.to_str().unwrap()),
            ("PATH", path.as_str()),
        ],
        &[],
    );
    assert!(out.status.success(), "{}", stderr(&out));
    assert_eq!(
        stdout(&out),
        "\nOpen a new terminal so it picks up the new PATH.\nCheck with 'openspec version'; it shows (standalone).\n"
    );

    // Non-executable target is skipped by the PATH scan.
    let t = Temp::new();
    t.with_fake_sh();
    t.set_fake("sh_create", "1");
    t.set_fake("sh_no_chmod", "1");
    let dir = install_dir(&t);
    let path = format!("{}:{}:/usr/bin:/bin", dir.display(), t.bin.display());
    let out = t.compat_env(
        &["install", "latest"],
        &[
            ("OPENSPEC_INSTALL_DIR", dir.to_str().unwrap()),
            ("PATH", path.as_str()),
        ],
        &[],
    );
    assert!(out.status.success(), "{}", stderr(&out));
    assert_eq!(
        stdout(&out),
        "\nOpen a new terminal so it picks up the new PATH.\nCheck with 'openspec version'; it shows (standalone).\n"
    );

    // Custom name never prints an outcome line and no package-manager removal guidance appears.
    let t = Temp::new();
    t.with_fake_sh();
    t.set_fake("sh_create", "1");
    let dir = install_dir(&t);
    let path = format!("{}:{}:/usr/bin:/bin", dir.display(), t.bin.display());
    let out = t.compat_env(
        &["install", "latest"],
        &[
            ("OPENSPEC_INSTALL_DIR", dir.to_str().unwrap()),
            ("OPENSPEC_INSTALL_NAME", "custom-bin"),
            ("PATH", path.as_str()),
        ],
        &[],
    );
    assert!(out.status.success(), "{}", stderr(&out));
    let text = stdout(&out);
    assert_eq!(
        text,
        "\nCheck with 'openspec version'; it shows (standalone).\n"
    );
    for forbidden in [
        "runs the standalone copy",
        "comes first on your PATH",
        "Open a new terminal",
        "npm",
        "uninstall",
        "remove",
    ] {
        assert!(!text.contains(forbidden), "{forbidden}: {text}");
    }
    assert!(dir.join("custom-bin").is_file());
}

#[test]
fn install_outcome_uses_configured_target_name_not_resolved_basename() {
    // Default target name with an existing symlink to a differently named file
    // still gets the default outcome line.
    let t = Temp::new();
    t.with_fake_sh();
    let dir = install_dir(&t);
    fs::create_dir_all(&dir).unwrap();
    let other = t.root.join("other");
    fs::create_dir_all(&other).unwrap();
    let other_file = other.join("othername");
    fs::write(&other_file, "existing").unwrap();
    std::os::unix::fs::symlink(&other_file, dir.join("openspec")).unwrap();
    let dir_text = dir.to_string_lossy().into_owned();
    let bin_text = t.bin.to_string_lossy().into_owned();
    let out = t.compat_env(
        &["install", "latest"],
        &[
            ("OPENSPEC_INSTALL_DIR", dir_text.as_str()),
            ("PATH", bin_text.as_str()),
        ],
        &[],
    );
    assert!(out.status.success(), "{}", stderr(&out));
    assert_eq!(
        stdout(&out),
        "\nOpen a new terminal so it picks up the new PATH.\nCheck with 'openspec version'; it shows (standalone).\n"
    );

    // Path-like custom names are not the declared default name, so no
    // default-name outcome line is printed even when the basename is openspec.
    for name in ["./openspec", "sub/openspec"] {
        let t = Temp::new();
        t.with_fake_sh();
        let dir = install_dir(&t);
        fs::create_dir_all(&dir).unwrap();
        let dir_text = dir.to_string_lossy().into_owned();
        let bin_text = t.bin.to_string_lossy().into_owned();
        let out = t.compat_env(
            &["install", "latest"],
            &[
                ("OPENSPEC_INSTALL_DIR", dir_text.as_str()),
                ("OPENSPEC_INSTALL_NAME", name),
                ("PATH", bin_text.as_str()),
            ],
            &[],
        );
        assert!(out.status.success(), "{name}: {}", stderr(&out));
        let text = stdout(&out);
        assert_eq!(
            text, "\nCheck with 'openspec version'; it shows (standalone).\n",
            "{name}"
        );
        assert!(!text.contains("Open a new terminal"), "{name}: {text}");
        assert!(!text.contains("runs the standalone copy"), "{name}: {text}");
        assert!(!text.contains("comes first on your PATH"), "{name}: {text}");
    }
}

// ===================== I18-R6: feedback =====================

fn missing_gh(temp: &Temp, args: &[&str]) -> Output {
    let mut all = vec!["compat", "openspec", "feedback"];
    all.extend_from_slice(args);
    temp.run_env(&all, &[("PATH", temp.empty_bin.to_str().unwrap())], &[])
}

fn feedback_platform() -> &'static str {
    match std::env::consts::OS {
        "macos" => "darwin",
        "windows" => "win32",
        other => other,
    }
}

fn title_for(temp: &Temp, message: &str) -> String {
    let out = missing_gh(temp, &[message]);
    assert!(out.status.success(), "{}", stderr(&out));
    extract_feedback_parts(&stdout(&out)).0
}

fn gh_ready(temp: &Temp) {
    temp.with_fake_which();
    temp.with_fake_gh();
    temp.set_fake("which_ok", "1");
}

#[test]
fn feedback_parser_and_help_errors() {
    let t = Temp::new();
    let help = t.compat(&["feedback", "--help"]);
    assert!(help.status.success());
    assert!(stdout(&help).contains("Usage:"));
    assert!(stdout(&help).contains("--body <text>"));
    let missing = t.compat(&["feedback"]);
    assert_eq!(missing.status.code(), Some(1));
    assert_eq!(
        stderr(&missing),
        "error: missing required argument 'message'\n"
    );
    let body_missing = t.compat(&["feedback", "--body"]);
    assert_eq!(body_missing.status.code(), Some(1));
    assert_eq!(
        stderr(&body_missing),
        "error: option '--body <text>' argument missing\n"
    );
    let extra = t.compat(&["feedback", "one", "two"]);
    assert_eq!(extra.status.code(), Some(1));
    assert_eq!(stderr(&extra), "error: too many arguments\n");
    let unknown = t.compat(&["feedback", "--bogus", "message"]);
    assert_eq!(unknown.status.code(), Some(1));
    assert_eq!(stderr(&unknown), "error: unknown option '--bogus'\n");
}

#[test]
fn feedback_missing_gh_fallback_is_exact_channel_and_exit_zero() {
    let t = Temp::new();
    let before = t.snapshot_project();
    let out = missing_gh(&t, &["Great tool", "--body", "Extra details"]);
    assert_eq!(out.status.code(), Some(0));
    assert!(stderr(&out).is_empty(), "{}", stderr(&out));
    let text = stdout(&out);
    let warning = "\u{26A0}\u{FE0F}  GitHub CLI not found. Manual submission required.";
    assert!(text.starts_with(&format!("{warning}\n\n--- FORMATTED FEEDBACK ---\nTitle: Feedback: Great tool\nLabels: feedback\n\nBody:\n")), "{text:?}");
    assert!(text.contains(
        "\n--- END FEEDBACK ---\n\nPlease submit your feedback manually:\nhttps://github.com/Fission-AI/OpenSpec/issues/new?"
    ));
    assert!(text.ends_with('\n'));
    assert!(!text.contains("gh auth login"));
    assert_eq!(before, t.snapshot_project());
    assert!(!t.config_path().exists());
}

#[test]
fn feedback_unauthenticated_fallback_is_exact_with_hint() {
    let t = Temp::new();
    gh_ready(&t);
    t.set_fake("gh_auth_exit", "1");
    let out = t.compat(&["feedback", "Message body", "--body", "More"]);
    assert_eq!(out.status.code(), Some(0));
    assert!(stderr(&out).is_empty(), "{}", stderr(&out));
    let text = stdout(&out);
    assert!(text.starts_with(
        "\u{26A0}\u{FE0F}  GitHub authentication required. Manual submission required.\n\n--- FORMATTED FEEDBACK ---\n"
    ));
    assert!(text.contains(
        "Please submit your feedback manually:\nhttps://github.com/Fission-AI/OpenSpec/issues/new?"
    ));
    assert!(
        text.ends_with("\nTo auto-submit in the future: gh auth login\n"),
        "{text:?}"
    );
    assert_eq!(t.which_count(), 1);
    assert_eq!(t.which_argv(1), vec!["gh"]);
    assert_eq!(t.gh_auth_count(), 1);
    assert_eq!(t.gh_auth_argv(1), vec!["auth", "status"]);
    assert_eq!(t.gh_issue_count(), 0);
}

#[test]
fn feedback_body_metadata_details_and_empty_body_are_exact() {
    let t = Temp::new();
    let out = missing_gh(&t, &["  Message  ", "--body", "  detail \nline "]);
    let text = stdout(&out);
    let (title, body, url, _) = extract_feedback_parts(&text);
    assert_eq!(title, "Feedback: Message");
    let prefix = "### What happened\n\n  Message  \n\n### Details\n\n  detail \nline \n\n### Minimal steps to reproduce\n\n";
    assert!(body.starts_with(prefix), "{body:?}");
    let rest = &body[prefix.len()..];
    let (prompt, metadata) = rest.split_once("\n\n").unwrap();
    assert_eq!(prompt, REPRO_PROMPT);
    let expected_meta_prefix = format!(
        "---\nSubmitted via OpenSpec CLI\n- Version: 2.4.1\n- Platform: {}\n- Timestamp: ",
        feedback_platform()
    );
    assert!(metadata.starts_with(&expected_meta_prefix), "{metadata:?}");
    let timestamp = metadata.strip_prefix(&expected_meta_prefix).unwrap();
    assert!(iso_timestamp(timestamp), "{timestamp}");
    assert_eq!(
        text,
        format!(
            "\u{26A0}\u{FE0F}  GitHub CLI not found. Manual submission required.\n\n--- FORMATTED FEEDBACK ---\nTitle: {title}\nLabels: feedback\n\nBody:\n{body}\n--- END FEEDBACK ---\n\nPlease submit your feedback manually:\n{url}\n"
        )
    );
    assert!(url.starts_with("https://github.com/Fission-AI/OpenSpec/issues/new?"));
    assert!(url.contains("what_happened=++Message++%0A%0A++detail+%0Aline+"));

    let empty = missing_gh(&t, &["Message", "--body", ""]);
    let (_, empty_body, empty_url, _) = extract_feedback_parts(&stdout(&empty));
    assert!(!empty_body.contains("### Details"), "{empty_body}");
    assert!(empty_body.contains("### What happened\n\nMessage\n\n### Minimal steps to reproduce"));
    assert!(empty_url.contains("what_happened=Message&"));
    let no_body = missing_gh(&t, &["Message"]);
    let (_, no_body_text, no_body_url, _) = extract_feedback_parts(&stdout(&no_body));
    let strip_timestamp = |body: &str| {
        body.split_once("- Timestamp: ")
            .map(|(prefix, _)| prefix.to_owned())
            .unwrap()
    };
    assert_eq!(strip_timestamp(&empty_body), strip_timestamp(&no_body_text));
    assert_eq!(empty_url, no_body_url);
}

#[test]
fn feedback_title_normalization_truncation_and_grapheme_boundaries() {
    let t = Temp::new();
    assert_eq!(
        title_for(&t, "  hello \t  world\nagain  "),
        "Feedback: hello world again"
    );
    let exact = "x".repeat(62);
    assert_eq!(title_for(&t, &exact), format!("Feedback: {exact}"));
    let over = "x".repeat(63);
    let title = title_for(&t, &over);
    assert_eq!(title, format!("Feedback: {}…", "x".repeat(61)));
    assert_eq!(title.chars().count(), 72);
    let last_space = "Generated workflows declare too few allowed tools,\nso headless runs cannot write files and silently fail.";
    assert_eq!(
        title_for(&t, last_space),
        "Feedback: Generated workflows declare too few allowed tools, so…"
    );
    let family = "👨‍👩‍👧‍👦";
    let family_title = title_for(&t, &family.repeat(20));
    assert_eq!(family_title, format!("Feedback: {}…", family.repeat(8)));
    assert!(family_title.chars().count() <= 72);
    let combining = title_for(&t, &"e\u{301}".repeat(40));
    assert_eq!(combining, format!("Feedback: {}…", "e\u{301}".repeat(30)));
    let flags = title_for(&t, &"🇺🇸".repeat(40));
    assert_eq!(flags, format!("Feedback: {}…", "🇺🇸".repeat(30)));
    assert!(flags.chars().count() <= 72);
}

#[test]
fn feedback_manual_url_query_order_and_urlsearchparams_encoding() {
    let t = Temp::new();
    let out = missing_gh(&t, &["A b\nc ~*", "--body", "D e"]);
    let (_, _, url, _) = extract_feedback_parts(&stdout(&out));
    let environment = format!(
        "environment={}%2C+PentaPRO+Engine+1.0.0",
        feedback_platform()
    );
    assert_eq!(
        url,
        format!(
            "https://github.com/Fission-AI/OpenSpec/issues/new?template=bug_report.yml&title=Feedback%3A+A+b+c+%7E*&what_happened=A+b%0Ac+%7E*%0A%0AD+e&version=2.4.1&{environment}"
        )
    );
    let query = url.split_once('?').unwrap().1;
    let keys: Vec<&str> = query
        .split('&')
        .map(|pair| pair.split_once('=').unwrap().0)
        .collect();
    assert_eq!(
        keys,
        [
            "template",
            "title",
            "what_happened",
            "version",
            "environment"
        ]
    );
    let no_body = missing_gh(&t, &["Only message"]);
    let (_, _, no_body_url, _) = extract_feedback_parts(&stdout(&no_body));
    assert!(no_body_url.contains("what_happened=Only+message&version=2.4.1"));
    assert!(no_body_url.contains(&environment));
}

#[test]
fn feedback_gh_probes_submit_argv_and_success_trim() {
    let t = Temp::new();
    gh_ready(&t);
    t.with_fake_sh();
    t.set_fake(
        "gh_label_stdout",
        "  https://github.com/Fission-AI/OpenSpec/issues/42  \n",
    );
    let before_project = t.snapshot_project();
    let before_home = fs::read_dir(&t.home).unwrap().count();
    let out = t.compat(&["feedback", "Test message", "--body", "Details body"]);
    assert_eq!(out.status.code(), Some(0));
    assert!(stderr(&out).is_empty(), "{}", stderr(&out));
    assert_eq!(
        stdout(&out),
        "\n✓ Feedback submitted successfully!\nIssue URL: https://github.com/Fission-AI/OpenSpec/issues/42\n\n"
    );
    assert_eq!(t.which_count(), 1);
    assert_eq!(t.which_argv(1), vec!["gh"]);
    assert_eq!(t.gh_auth_count(), 1);
    assert_eq!(t.gh_auth_argv(1), vec!["auth", "status"]);
    assert_eq!(t.gh_issue_count(), 1);
    let argv = t.gh_issue_argv(1);
    assert_eq!(argv.len(), 10, "{argv:?}");
    let head: Vec<&str> = argv[..7].iter().map(String::as_str).collect();
    assert_eq!(
        head,
        [
            "issue",
            "create",
            "--repo",
            "Fission-AI/OpenSpec",
            "--title",
            "Feedback: Test message",
            "--body"
        ]
    );
    assert!(argv[7].starts_with("### What happened\n\nTest message\n\n### Details\n\nDetails body\n\n### Minimal steps to reproduce\n\n"));
    assert!(argv[7].contains("- Timestamp: "));
    let tail: Vec<&str> = argv[8..].iter().map(String::as_str).collect();
    assert_eq!(tail, ["--label", "feedback"]);
    assert_eq!(t.sh_count(), 0, "feedback must not use a shell");
    assert_eq!(before_project, t.snapshot_project());
    assert_eq!(before_home, fs::read_dir(&t.home).unwrap().count());
    assert!(!t.config_path().exists());
}

#[test]
fn feedback_missing_label_retries_once_without_label_and_notes() {
    let t = Temp::new();
    gh_ready(&t);
    t.set_fake("gh_label_stderr", "Could Not Add Label: 'feedback'");
    t.set_fake("gh_label_exit", "1");
    t.set_fake(
        "gh_nolabel_stdout",
        "https://github.com/Fission-AI/OpenSpec/issues/77",
    );
    let out = t.compat(&["feedback", "Label test", "--body", "Body"]);
    assert_eq!(out.status.code(), Some(0));
    assert!(stderr(&out).is_empty(), "{}", stderr(&out));
    assert_eq!(
        stdout(&out),
        "\n✓ Feedback submitted successfully!\nIssue URL: https://github.com/Fission-AI/OpenSpec/issues/77\n\nNote: created without the 'feedback' label because the repository does not define it.\n\n"
    );
    assert_eq!(t.gh_issue_count(), 2);
    let first = t.gh_issue_argv(1);
    let second = t.gh_issue_argv(2);
    assert!(first.ends_with(&["--label".to_owned(), "feedback".to_owned()]));
    assert!(!second.iter().any(|arg| arg == "--label"));
    let second_head: Vec<&str> = second[..5].iter().map(String::as_str).collect();
    assert_eq!(
        second_head,
        [
            "issue",
            "create",
            "--repo",
            "Fission-AI/OpenSpec",
            "--title"
        ]
    );
    assert_eq!(second.len(), 8);
}

#[test]
fn feedback_non_label_failure_does_not_retry_and_uses_stderr_and_manual_fallback() {
    let t = Temp::new();
    gh_ready(&t);
    t.set_fake("gh_label_stderr", "permission denied");
    t.set_fake("gh_label_exit", "3");
    t.set_fake(
        "gh_nolabel_stdout",
        "https://github.com/Fission-AI/OpenSpec/issues/999",
    );
    let out = t.compat(&[
        "feedback",
        "message says could not add label",
        "--body",
        "Body text",
    ]);
    assert_eq!(out.status.code(), Some(3), "{}", stderr(&out));
    assert_eq!(stderr(&out), "permission denied\n");
    assert_eq!(
        t.gh_issue_count(),
        1,
        "must not retry on user text or other errors"
    );
    let text = stdout(&out);
    assert!(
        text.starts_with("\n--- FORMATTED FEEDBACK ---\n"),
        "{text:?}"
    );
    assert!(!text.contains("✓ Feedback submitted successfully"));
    assert!(!text.contains("Note: created without"));
    let (_, _, url, _) = extract_feedback_parts(&text);
    assert!(text.ends_with(&format!("Please submit your feedback manually:\n{url}\n")));
    assert!(url.contains("what_happened=message+says+could+not+add+label%0A%0ABody+text"));
}

#[test]
fn feedback_retry_failure_preserves_retry_exit_and_fallback_error_message() {
    let t = Temp::new();
    gh_ready(&t);
    t.set_fake("gh_label_stderr", "could not add label");
    t.set_fake("gh_label_exit", "1");
    t.set_fake("gh_nolabel_stderr", "retry exploded");
    t.set_fake("gh_nolabel_exit", "4");
    let out = t.compat(&["feedback", "Retry failure", "--body", "Body"]);
    assert_eq!(out.status.code(), Some(4), "{}", stderr(&out));
    assert_eq!(stderr(&out), "retry exploded\n");
    assert_eq!(t.gh_issue_count(), 2);
    let text = stdout(&out);
    assert!(text.starts_with("\n--- FORMATTED FEEDBACK ---\n"));
    assert!(text.contains("Please submit your feedback manually:\n"));
    assert!(!text.contains("✓ Feedback submitted successfully"));
    assert!(!text.contains("Note: created without"));

    let t = Temp::new();
    gh_ready(&t);
    t.set_fake("gh_label_exit", "127");
    let out = t.compat(&["feedback", "Empty failure stderr", "--body", "Body"]);
    assert_eq!(out.status.code(), Some(127));
    assert_eq!(
        stderr(&out),
        "Command failed: gh issue create (exit code 127)\n"
    );
    let text = stdout(&out);
    assert!(text.starts_with("\n--- FORMATTED FEEDBACK ---\n"));
    assert!(text.contains("Please submit your feedback manually:\n"));
}

// ===================== I18-R7: boundaries =====================

#[test]
fn boundary_inventory_has_only_existing_dependencies_and_i18_test_target() {
    let manifest =
        fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("Cargo.toml")).unwrap();
    assert!(
        manifest.contains("name = \"i18\"\npath = \"test/i18.rs\""),
        "Cargo.toml must declare the i18 test target"
    );
    let dependencies = manifest
        .split("[dependencies]")
        .nth(1)
        .and_then(|text| text.split("[[").next())
        .unwrap();
    let mut names = Vec::new();
    for line in dependencies.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        if let Some((name, _)) = line.split_once('=') {
            names.push(name.trim().to_owned());
        }
    }
    names.sort();
    assert_eq!(
        names,
        [
            "clap",
            "crossterm",
            "globset",
            "regex",
            "saphyr",
            "serde",
            "serde_json",
            "sha2"
        ]
    );
    let lock =
        fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("Cargo.lock")).unwrap();
    for forbidden in ["reqwest", "ureq", "hyper", "curl-sys"] {
        assert!(
            !lock.contains(&format!("name = \"{forbidden}\"")),
            "{forbidden}"
        );
    }
}
