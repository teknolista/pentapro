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
            "pentapro-cli-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&path).unwrap();
        let t = Self(path);
        let out = Command::new("git")
            .args(["init", "-q"])
            .current_dir(&t.0)
            .output()
            .unwrap();
        assert!(out.status.success());
        for (key, value) in [("user.email", "test@example.com"), ("user.name", "Test")] {
            let out = Command::new("git")
                .args(["config", key, value])
                .current_dir(&t.0)
                .output()
                .unwrap();
            assert!(out.status.success());
        }
        fs::write(t.0.join("README.md"), "seed\n").unwrap();
        for args in [vec!["add", "README.md"], vec!["commit", "-qm", "seed"]] {
            let out = Command::new("git")
                .args(args)
                .current_dir(&t.0)
                .output()
                .unwrap();
            assert!(out.status.success());
        }
        t
    }
}
impl Drop for Temp {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}
fn run(dir: &Path, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_pro5"))
        .current_dir(dir)
        .env("OPENSPEC_TELEMETRY", "0")
        .env("OPENSPEC_NO_UPDATE_CHECK", "1")
        .env("OPENSPEC_NO_COMPLETIONS", "1")
        .args(args)
        .output()
        .unwrap()
}
fn no_panic(out: &Output) {
    assert!(!out.status.success(), "expected failure");
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(
        !err.to_lowercase().contains("panicked"),
        "panic leaked: {err}"
    );
    assert!(!err.contains("index out of bounds"), "panic leaked: {err}");
}

#[test]
fn task_without_arguments_or_flags_reports_usage_without_panic() {
    let temp = Temp::new();
    for args in [
        vec!["task"],
        vec!["task", "--json"],
        vec!["task", "status"],
        vec!["task", "plan"],
    ] {
        let out = run(&temp.0, &args);
        no_panic(&out);
        assert_eq!(
            out.status.code(),
            Some(2),
            "{args:?}: {}",
            String::from_utf8_lossy(&out.stderr)
        );
    }
    let json = run(&temp.0, &["task", "--json"]);
    let value: Value = serde_json::from_slice(&json.stderr).unwrap();
    assert_eq!(value["command"], "task");
    assert_eq!(value["error"]["code"], "usage_error");
}

#[test]
fn missing_values_and_unknown_flags_fail_cleanly() {
    let temp = Temp::new();
    for args in [
        vec!["run", "--project"],
        vec!["run", "scope", "--project"],
        vec!["run", "wat"],
        vec!["events", "--run-id"],
        vec!["receipt", "verify", "--receipt"],
        vec!["tdd", "--project"],
        vec!["task", "--run-id"],
        vec!["task", "status", "--task"],
        vec!["change"],
        vec!["closeout"],
        vec!["delivery", "receipt", "--base"],
        vec!["host", "inventory", "--bogus"],
        vec!["setup", "git-templates", "--assets"],
        vec!["bundle", "--bundle"],
        vec!["lessons", "check", "--lessons"],
        vec!["profile", "resolve", "--input"],
        vec!["metrics", "summarize", "--run"],
        vec!["audit", "report", "--run"],
        vec!["demo", "unknown"],
        vec!["compat"],
        vec!["compat", "openspec"],
        vec!["events", "append", "--run-id"],
        vec!["events", "append", "--input"],
        vec!["tdd", "verify", "--run-id"],
        vec!["tdd", "verify", "--task"],
        vec!["receipt", "exec", "--receipt"],
        vec!["receipt", "exec", "--expect-head"],
        vec!["receipt", "verify", "--receipt"],
        vec!["receipt", "verify", "--expect-sha256"],
        vec!["quiz", "publish"],
        vec!["quiz", "publish", "1"],
        vec!["quiz", "publish", "1", "q", "--json"],
        vec!["prototype", "check"],
        vec!["prototype", "build"],
        vec!["prototype", "build", "a", "b", "--template"],
        vec!["delivery", "receipt"],
        vec!["delivery", "receipt", "--base"],
        vec!["run", "init", "--run-id"],
        vec!["run", "save", "--input"],
        vec!["task", "plan", "init", "--input"],
        vec!["change", "approve"],
        vec!["closeout", "recover"],
        vec!["tdd"],
        vec!["events"],
        vec!["run"],
        vec!["bundle", "inventory", "--bundle"],
        vec!["profile", "resolve", "--input"],
        vec!["metrics", "record", "--run"],
        vec!["setup", "git-templates", "--project"],
        vec!["host", "check", "--project"],
        vec!["setup"],
        vec!["host"],
        vec!["bundle"],
        vec!["lessons"],
        vec!["profile"],
        vec!["metrics"],
    ] {
        let out = run(&temp.0, &args);
        assert!(!out.status.success(), "{args:?} unexpectedly succeeded");
        let err = String::from_utf8_lossy(&out.stderr);
        assert!(
            !err.to_lowercase().contains("panicked"),
            "{args:?} panic: {err}"
        );
        assert!(
            !err.contains("index out of bounds"),
            "{args:?} panic: {err}"
        );
    }
}

#[test]
fn empty_and_malformed_inputs_fail_without_panic() {
    let temp = Temp::new();
    let empty = temp.0.join("empty.json");
    fs::write(&empty, b"").unwrap();
    let malformed = temp.0.join("bad.json");
    fs::write(&malformed, b"{not json").unwrap();
    let out = run(
        &temp.0,
        &[
            "run",
            "init",
            "--run-id",
            "demo",
            "--objective",
            "x",
            "--json",
        ],
    );
    assert!(out.status.success());
    for args in [
        vec![
            "run",
            "save",
            "--run-id",
            "demo",
            "--input",
            empty.to_str().unwrap(),
            "--expect-version",
            "1",
            "--json",
        ],
        vec![
            "run",
            "save",
            "--run-id",
            "demo",
            "--input",
            malformed.to_str().unwrap(),
            "--expect-version",
            "1",
            "--json",
        ],
        vec![
            "events",
            "append",
            "--run-id",
            "demo",
            "--input",
            empty.to_str().unwrap(),
            "--json",
        ],
        vec![
            "task",
            "plan",
            "init",
            "--run-id",
            "demo",
            "--input",
            empty.to_str().unwrap(),
            "--json",
        ],
    ] {
        let out = run(&temp.0, &args);
        no_panic(&out);
    }
    let out = run(&temp.0, &["task", "validate", "--run-id", "demo", "--json"]);
    assert!(!out.status.success());
    let value: Value = serde_json::from_slice(&out.stderr).unwrap();
    assert_eq!(value["error"]["code"], "plan_missing");
}

#[test]
fn help_and_unknown_commands_are_stable_and_panic_free() {
    let temp = Temp::new();
    for args in [
        vec!["run", "--help"],
        vec!["events", "--help"],
        vec!["task", "--help"],
        vec!["tdd", "--help"],
        vec!["delivery", "--help"],
        vec!["host", "--help"],
        vec!["setup", "--help"],
        vec!["bundle", "--help"],
        vec!["lessons", "--help"],
        vec!["profile", "--help"],
        vec!["metrics", "--help"],
        vec!["prototype", "--help"],
        vec!["quiz", "--help"],
        vec!["audit", "--help"],
    ] {
        let out = run(&temp.0, &args);
        assert!(
            !String::from_utf8_lossy(&out.stderr)
                .to_lowercase()
                .contains("panicked"),
            "{args:?}"
        );
    }
    for args in [
        vec!["run", "unknown"],
        vec!["events", "unknown"],
        vec!["task", "unknown"],
        vec!["tdd", "unknown"],
        vec!["delivery", "unknown"],
        vec!["delivery", "receipt", "--unknown"],
        vec!["host", "unknown"],
        vec!["setup", "unknown"],
        vec!["prototype", "unknown"],
        vec!["quiz", "unknown"],
        vec!["audit", "unknown"],
    ] {
        let out = run(&temp.0, &args);
        assert!(!out.status.success(), "{args:?} unexpectedly succeeded");
        let err = String::from_utf8_lossy(&out.stderr).to_lowercase();
        assert!(
            !err.contains("panicked") && !err.contains("index out of bounds"),
            "{args:?}: {err}"
        );
    }
}

#[test]
fn option_missing_values_with_json_report_usage_without_panic() {
    let temp = Temp::new();
    for args in [
        vec!["events", "append", "--run-id", "--json"],
        vec!["run", "snapshot", "--project", "--json"],
        vec!["delivery", "receipt", "--base", "--json"],
        vec!["task", "status", "--run-id", "--json"],
    ] {
        let out = run(&temp.0, &args);
        assert!(!out.status.success(), "{args:?}");
        let err = String::from_utf8_lossy(&out.stderr);
        assert!(!err.to_lowercase().contains("panicked"), "{args:?}: {err}");
    }
}
