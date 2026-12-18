// Receipt suite models POSIX shell commands and process groups.
#![cfg(not(windows))]

use serde_json::Value;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::sync::atomic::{AtomicU64, Ordering};

static NEXT: AtomicU64 = AtomicU64::new(0);
struct Temp(PathBuf);
impl Temp {
    fn new() -> Self {
        let path = std::env::temp_dir().join(format!(
            "pentapro-receipts-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&path).unwrap();
        Self(path)
    }
    fn git(&self, args: &[&str]) {
        let out = Command::new("git")
            .args(args)
            .current_dir(&self.0)
            .output()
            .unwrap();
        assert!(
            out.status.success(),
            "{}",
            String::from_utf8_lossy(&out.stderr)
        );
    }
    fn seed(&self) {
        self.git(&["init", "-q"]);
        self.git(&["config", "user.email", "test@example.com"]);
        self.git(&["config", "user.name", "Test"]);
        fs::write(self.0.join("README.md"), "seed\n").unwrap();
        self.git(&["add", "README.md"]);
        self.git(&["commit", "-qm", "seed"]);
    }
}
impl Drop for Temp {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}
fn run(dir: &Path, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_pentapro"))
        .current_dir(dir)
        .env("OPENSPEC_TELEMETRY", "0")
        .env("OPENSPEC_NO_UPDATE_CHECK", "1")
        .env("OPENSPEC_NO_COMPLETIONS", "1")
        .args(args)
        .output()
        .unwrap()
}
fn exec(temp: &Temp, name: &str, argv: &[&str]) -> Output {
    let receipt = temp.0.join(name);
    let mut args = vec![
        "receipt",
        "exec",
        "--repo",
        temp.0.to_str().unwrap(),
        "--receipt",
        receipt.to_str().unwrap(),
        "--timeout",
        "5",
        "--",
    ];
    args.extend_from_slice(argv);
    run(&temp.0, &args)
}

#[test]
fn receipt_exec_and_verify() {
    let temp = Temp::new();
    temp.seed();
    let out = exec(&temp, "ok.json", &["sh", "-c", "exit 0"]);
    assert_eq!(
        out.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let receipt: Value =
        serde_json::from_slice(&fs::read(temp.0.join("ok.json")).unwrap()).unwrap();
    assert_eq!(receipt["version"], 1);
    assert_eq!(receipt["exit_code"], 0);
    assert_eq!(receipt["timed_out"], false);
    assert_eq!(receipt["command"]["argument_count"], 3);

    let verified = run(
        &temp.0,
        &[
            "receipt",
            "verify",
            "--repo",
            temp.0.to_str().unwrap(),
            "--receipt",
            temp.0.join("ok.json").to_str().unwrap(),
            "--expect-exit",
            "0",
            "--json",
        ],
    );
    assert!(
        verified.status.success(),
        "{}",
        String::from_utf8_lossy(&verified.stderr)
    );
    let data: Value = serde_json::from_slice(&verified.stdout).unwrap();
    assert_eq!(data["data"]["valid"], true);
    assert_eq!(data["data"]["receipt"]["exit_code"], 0);
}

#[test]
fn child_exit_two_is_propagated_and_recorded() {
    let temp = Temp::new();
    temp.seed();
    let out = exec(&temp, "two.json", &["sh", "-c", "exit 2"]);
    assert_eq!(out.status.code(), Some(2));
    let receipt: Value =
        serde_json::from_slice(&fs::read(temp.0.join("two.json")).unwrap()).unwrap();
    assert_eq!(receipt["exit_code"], 2);
}

#[test]
fn timeout_and_missing_executable() {
    let temp = Temp::new();
    temp.seed();
    let receipt = temp.0.join("timeout.json");
    let out = run(
        &temp.0,
        &[
            "receipt",
            "exec",
            "--repo",
            temp.0.to_str().unwrap(),
            "--receipt",
            receipt.to_str().unwrap(),
            "--timeout",
            "0.1",
            "--",
            "sh",
            "-c",
            "sleep 5",
        ],
    );
    assert_eq!(out.status.code(), Some(124));
    let value: Value = serde_json::from_slice(&fs::read(&receipt).unwrap()).unwrap();
    assert_eq!(value["timed_out"], true);
    assert_eq!(value["exit_code"], 124);

    let missing = exec(&temp, "missing.json", &["definitely-not-a-command"]);
    assert_eq!(missing.status.code(), Some(127));
    let value: Value =
        serde_json::from_slice(&fs::read(temp.0.join("missing.json")).unwrap()).unwrap();
    assert_eq!(value["exit_code"], 127);
}

#[cfg(unix)]
#[test]
fn dangling_symlink_destination_is_refused_before_spawn() {
    let temp = Temp::new();
    temp.seed();
    let target = temp.0.join("dangling.json");
    std::os::unix::fs::symlink(temp.0.join("missing-target.json"), &target).unwrap();
    let marker = temp.0.join("marker");
    let out = run(
        &temp.0,
        &[
            "receipt",
            "exec",
            "--repo",
            temp.0.to_str().unwrap(),
            "--receipt",
            target.to_str().unwrap(),
            "--timeout",
            "5",
            "--",
            "sh",
            "-c",
            "echo ran > marker",
        ],
    );
    assert_eq!(out.status.code(), Some(2));
    assert!(fs::symlink_metadata(&target).is_ok());
    assert!(!marker.exists());
}

#[test]
fn missing_receipt_verify_uses_receipt_missing() {
    let temp = Temp::new();
    temp.seed();
    let out = run(
        &temp.0,
        &[
            "receipt",
            "verify",
            "--repo",
            ".",
            "--receipt",
            "nope.json",
            "--json",
        ],
    );
    assert_eq!(out.status.code(), Some(1));
    let error: Value = serde_json::from_slice(&out.stderr).unwrap();
    assert_eq!(error["error"]["code"], "receipt_missing");
}

#[test]
fn existing_receipt_is_never_overwritten() {
    let temp = Temp::new();
    temp.seed();
    fs::write(temp.0.join("existing.json"), "keep").unwrap();
    let out = run(
        &temp.0,
        &[
            "receipt",
            "exec",
            "--repo",
            temp.0.to_str().unwrap(),
            "--receipt",
            temp.0.join("existing.json").to_str().unwrap(),
            "--timeout",
            "5",
            "--",
            "sh",
            "-c",
            "exit 0",
        ],
    );
    assert!(!out.status.success());
    assert_eq!(
        fs::read_to_string(temp.0.join("existing.json")).unwrap(),
        "keep"
    );
}

#[test]
fn receipt_fields_match_python_helper() {
    let temp = Temp::new();
    temp.seed();
    let helper = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("skills/software-factory/scripts/command_evidence.py");
    let python_receipt = temp.0.join(".git/python-receipt.json");
    let python = Command::new("python3")
        .arg(&helper)
        .args([
            "--repo",
            temp.0.to_str().unwrap(),
            "--receipt",
            python_receipt.to_str().unwrap(),
            "--timeout",
            "5",
            "--",
            "sh",
            "-c",
            "exit 0",
        ])
        .output()
        .unwrap();
    assert!(
        python.status.success(),
        "{}",
        String::from_utf8_lossy(&python.stderr)
    );
    let native_receipt = temp.0.join(".git/native-receipt.json");
    let native = run(
        &temp.0,
        &[
            "receipt",
            "exec",
            "--repo",
            temp.0.to_str().unwrap(),
            "--receipt",
            native_receipt.to_str().unwrap(),
            "--timeout",
            "5",
            "--",
            "sh",
            "-c",
            "exit 0",
        ],
    );
    assert_eq!(native.status.code(), Some(0));
    let python: Value = serde_json::from_slice(&fs::read(&python_receipt).unwrap()).unwrap();
    let native: Value = serde_json::from_slice(&fs::read(&native_receipt).unwrap()).unwrap();
    for key in [
        "version",
        "exit_code",
        "timed_out",
        "interruption_signal",
        "command",
        "git",
    ] {
        assert_eq!(python[key], native[key], "field {key}");
    }
}

#[test]
fn argv_with_json_metacharacters_matches_python() {
    let temp = Temp::new();
    temp.seed();
    let metacharacters = ["/bin/echo", "a\"b", "back\\slash", "tab\tchar"];
    let native = exec(&temp, ".git/native-metachar.json", &metacharacters);
    assert_eq!(
        native.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&native.stderr)
    );
    let python_receipt = temp.0.join(".git/python-metachar.json");
    let helper = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("skills/software-factory/scripts/command_evidence.py");
    let python = Command::new("python3")
        .arg(&helper)
        .args([
            "--repo",
            temp.0.to_str().unwrap(),
            "--receipt",
            python_receipt.to_str().unwrap(),
            "--timeout",
            "5",
            "--",
        ])
        .args(metacharacters)
        .output()
        .unwrap();
    assert!(
        python.status.success(),
        "{}",
        String::from_utf8_lossy(&python.stderr)
    );
    let native: Value =
        serde_json::from_slice(&fs::read(temp.0.join(".git/native-metachar.json")).unwrap())
            .unwrap();
    let python: Value = serde_json::from_slice(&fs::read(&python_receipt).unwrap()).unwrap();
    assert_eq!(
        native["command"]["argv_sha256"],
        python["command"]["argv_sha256"]
    );
}

#[test]
fn over_range_timeout_is_rejected_without_panic() {
    let temp = Temp::new();
    temp.seed();
    let receipt = temp.0.join("huge-timeout.json");
    let out = run(
        &temp.0,
        &[
            "receipt",
            "exec",
            "--repo",
            ".",
            "--receipt",
            receipt.to_str().unwrap(),
            "--timeout",
            "1e308",
            "--",
            "sh",
            "-c",
            "exit 0",
        ],
    );
    assert_eq!(out.status.code(), Some(2));
    assert!(!receipt.exists());
    assert!(!String::from_utf8_lossy(&out.stderr).contains("panicked"));
}

#[test]
fn invalid_receipt_repository_exits_two() {
    let temp = Temp::new();
    temp.seed();
    fs::create_dir(temp.0.join("notgit")).unwrap();
    let receipt = temp.0.join("notgit-receipt.json");
    let out = run(
        &temp.0,
        &[
            "receipt",
            "exec",
            "--repo",
            "notgit",
            "--receipt",
            receipt.to_str().unwrap(),
            "--timeout",
            "5",
            "--",
            "sh",
            "-c",
            "exit 0",
        ],
    );
    assert_eq!(out.status.code(), Some(2));
    assert!(!receipt.exists());
}

#[test]
fn malformed_non_ascii_receipt_timestamp_returns_error() {
    let temp = Temp::new();
    temp.seed();
    let path = temp.0.join("bad-time-receipt.json");
    let receipt = serde_json::json!({
        "version": 1,
        "started_at": "202é-12-06T21:00:00Z",
        "duration_seconds": 0.0,
        "command": {"argument_count": 0, "argv_sha256": "a".repeat(64)},
        "exit_code": 0,
        "timed_out": false,
        "interruption_signal": null,
        "git": {"fingerprint": "a".repeat(64), "head": "b".repeat(40)},
    });
    fs::write(&path, serde_json::to_vec(&receipt).unwrap()).unwrap();
    let out = run(
        &temp.0,
        &[
            "receipt",
            "verify",
            "--repo",
            ".",
            "--receipt",
            path.to_str().unwrap(),
            "--json",
        ],
    );
    assert_eq!(out.status.code(), Some(1));
    let error: Value = serde_json::from_slice(&out.stderr).unwrap();
    assert_eq!(error["error"]["code"], "invalid_content");
    assert!(!String::from_utf8_lossy(&out.stderr).contains("panicked"));
}

#[cfg(unix)]
#[test]
fn relative_pre_spawn_and_non_utf8_argv_match_python() {
    let temp = Temp::new();
    temp.seed();
    // Relative receipt path is accepted.
    let relative = run(
        &temp.0,
        &[
            "receipt",
            "exec",
            "--repo",
            ".",
            "--receipt",
            "rel.json",
            "--timeout",
            "5",
            "--",
            "sh",
            "-c",
            "exit 0",
        ],
    );
    assert_eq!(
        relative.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&relative.stderr)
    );
    assert!(temp.0.join("rel.json").is_file());

    // Pre-spawn validation exits 2.
    let existing = run(
        &temp.0,
        &[
            "receipt",
            "exec",
            "--repo",
            ".",
            "--receipt",
            "rel.json",
            "--timeout",
            "5",
            "--",
            "sh",
            "-c",
            "exit 0",
        ],
    );
    assert_eq!(existing.status.code(), Some(2));
    let missing_parent = run(
        &temp.0,
        &[
            "receipt",
            "exec",
            "--repo",
            ".",
            "--receipt",
            "missing/rec.json",
            "--timeout",
            "5",
            "--",
            "sh",
            "-c",
            "exit 0",
        ],
    );
    assert_eq!(missing_parent.status.code(), Some(2));

    // Non-UTF-8 argv hashes like Python's surrogateescape.
    use std::ffi::OsString;
    use std::os::unix::ffi::OsStringExt;
    let bad = OsString::from_vec(b"arg-\xff".to_vec());
    let native_receipt = temp.0.join(".git/native-bad.json");
    let native = Command::new(env!("CARGO_BIN_EXE_pentapro"))
        .current_dir(&temp.0)
        .env("OPENSPEC_TELEMETRY", "0")
        .env("OPENSPEC_NO_UPDATE_CHECK", "1")
        .env("OPENSPEC_NO_COMPLETIONS", "1")
        .args([
            OsString::from("receipt"),
            OsString::from("exec"),
            OsString::from("--repo"),
            OsString::from("."),
            OsString::from("--receipt"),
            native_receipt.clone().into_os_string(),
            OsString::from("--timeout"),
            OsString::from("5"),
            OsString::from("--"),
            OsString::from("sh"),
            OsString::from("-c"),
            OsString::from("exit 0"),
            bad.clone(),
        ])
        .output()
        .unwrap();
    assert!(
        native.status.success(),
        "{}",
        String::from_utf8_lossy(&native.stderr)
    );
    let python_receipt = temp.0.join(".git/python-bad.json");
    let helper = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("skills/software-factory/scripts/command_evidence.py");
    let python = Command::new("python3")
        .arg(&helper)
        .args([
            "--repo",
            temp.0.to_str().unwrap(),
            "--receipt",
            python_receipt.to_str().unwrap(),
            "--timeout",
            "5",
            "--",
            "sh",
            "-c",
            "exit 0",
        ])
        .arg(bad)
        .output()
        .unwrap();
    assert!(
        python.status.success(),
        "{}",
        String::from_utf8_lossy(&python.stderr)
    );
    let native: Value = serde_json::from_slice(&fs::read(&native_receipt).unwrap()).unwrap();
    let python: Value = serde_json::from_slice(&fs::read(&python_receipt).unwrap()).unwrap();
    assert_eq!(
        native["command"]["argv_sha256"],
        python["command"]["argv_sha256"]
    );
}

fn assert_plain(output: &Output, needles: &[&str]) {
    let text = String::from_utf8_lossy(&output.stdout);
    assert!(
        serde_json::from_slice::<Value>(&output.stdout).is_err(),
        "human output must not be JSON: {text}"
    );
    for needle in needles {
        assert!(text.contains(needle), "missing {needle:?} in {text:?}");
    }
}

#[test]
fn human_output_for_exec_and_verify() {
    let temp = Temp::new();
    temp.seed();
    let receipt = temp.0.join("human.json");
    let executed = exec(&temp, "human.json", &["sh", "-c", "exit 0"]);
    assert_eq!(executed.status.code(), Some(0));
    assert_plain(&executed, &["Receipt written to", "child exit 0"]);

    let verified = run(
        &temp.0,
        &[
            "receipt",
            "verify",
            "--repo",
            temp.0.to_str().unwrap(),
            "--receipt",
            receipt.to_str().unwrap(),
            "--expect-exit",
            "0",
        ],
    );
    assert!(verified.status.success());
    assert_plain(
        &verified,
        &[
            "Receipt verified: exit 0",
            "timed out false",
            "Git: fingerprint",
        ],
    );
    assert!(
        verified.stderr.is_empty(),
        "unexpected stderr: {}",
        String::from_utf8_lossy(&verified.stderr)
    );
}

#[test]
fn verify_repo_must_be_an_existing_directory() {
    let temp = Temp::new();
    temp.seed();
    let out = exec(&temp, "ok.json", &["sh", "-c", "exit 0"]);
    assert_eq!(out.status.code(), Some(0));

    let verified = run(
        &temp.0,
        &[
            "receipt",
            "verify",
            "--repo",
            temp.0.to_str().unwrap(),
            "--receipt",
            "ok.json",
            "--json",
        ],
    );
    assert!(
        verified.status.success(),
        "relative receipt with an existing repo: {}",
        String::from_utf8_lossy(&verified.stderr)
    );

    let missing = temp.0.join("missing-dir");
    let out = run(
        &temp.0,
        &[
            "receipt",
            "verify",
            "--repo",
            missing.to_str().unwrap(),
            "--receipt",
            "ok.json",
            "--json",
        ],
    );
    assert_eq!(out.status.code(), Some(2));

    fs::write(temp.0.join("regular.txt"), b"x").unwrap();
    let regular = temp.0.join("regular.txt");
    let out = run(
        &temp.0,
        &[
            "receipt",
            "verify",
            "--repo",
            regular.to_str().unwrap(),
            "--receipt",
            "ok.json",
            "--json",
        ],
    );
    assert_eq!(out.status.code(), Some(2));

    let out = run(
        &temp.0,
        &[
            "receipt",
            "verify",
            "--repo",
            missing.to_str().unwrap(),
            "--receipt",
            "absent.json",
            "--json",
        ],
    );
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert_eq!(out.status.code(), Some(2), "{stderr}");
    assert!(stderr.contains("usage_error"), "{stderr}");
}

#[test]
fn verify_resolves_relative_receipts_from_cwd_and_accepts_absolute_external() {
    let repo = Temp::new();
    repo.seed();
    let other = Temp::new();
    other.seed();

    // cwd contains the receipt; `--repo` points at a different existing repo.
    let out = exec(&repo, "cwd.json", &["sh", "-c", "exit 0"]);
    assert_eq!(out.status.code(), Some(0));
    let verified = run(
        &repo.0,
        &[
            "receipt",
            "verify",
            "--repo",
            other.0.to_str().unwrap(),
            "--receipt",
            "cwd.json",
            "--json",
        ],
    );
    assert!(
        verified.status.success(),
        "a relative receipt must resolve from cwd, not --repo: {}",
        String::from_utf8_lossy(&verified.stderr)
    );

    // An absolute receipt outside the repo remains valid.
    let external = Temp::new();
    external.seed();
    let receipt = external.0.join("external.json");
    let out = run(
        &repo.0,
        &[
            "receipt",
            "exec",
            "--repo",
            repo.0.to_str().unwrap(),
            "--receipt",
            receipt.to_str().unwrap(),
            "--timeout",
            "5",
            "--",
            "sh",
            "-c",
            "exit 0",
        ],
    );
    assert_eq!(
        out.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let verified = run(
        &repo.0,
        &[
            "receipt",
            "verify",
            "--repo",
            other.0.to_str().unwrap(),
            "--receipt",
            receipt.to_str().unwrap(),
            "--json",
        ],
    );
    assert!(
        verified.status.success(),
        "an absolute external receipt must remain valid: {}",
        String::from_utf8_lossy(&verified.stderr)
    );
}
