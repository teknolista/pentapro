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
fn root_help_lists_every_routed_family() {
    let temp = Temp::new();
    let out = run(&temp.0, &["--help"]);
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let help = String::from_utf8_lossy(&out.stdout);
    for line in [
        "pro5 init",
        "pro5 new <name>",
        "pro5 list",
        "pro5 show <name>",
        "pro5 validate [name]",
        "pro5 run snapshot|scope|init|check|check-records|save|status|reconcile",
        "pro5 events append|summary",
        "pro5 receipt exec|verify",
        "pro5 task init|plan|validate|show|next|status|evidence|check|recover",
        "pro5 tdd record|verify",
        "pro5 change approve|consolidate|archive|cancel",
        "pro5 closeout status|reconcile|recover",
        "pro5 delivery plan|record|verify|receipt",
        "pro5 host inventory|diagnose|check",
        "pro5 setup plan|apply|recover|git-templates",
        "pro5 bundle inventory|verify",
        "pro5 lessons check|candidates",
        "pro5 profile resolve",
        "pro5 metrics record|summarize",
        "pro5 prototype check|build",
        "pro5 quiz publish",
        "pro5 audit report",
    ] {
        assert!(help.contains(line), "root help missing {line:?}:\n{help}");
    }
}

#[cfg(target_os = "linux")]
#[test]
fn stdout_write_failure_reports_operational_error_without_panic() {
    let temp = Temp::new();
    let full = fs::OpenOptions::new()
        .write(true)
        .open("/dev/full")
        .expect("open /dev/full");
    let out = Command::new(env!("CARGO_BIN_EXE_pro5"))
        .current_dir(&temp.0)
        .args([
            "host",
            "inventory",
            "--project",
            temp.0.to_str().unwrap(),
            "--json",
        ])
        .stdout(std::process::Stdio::from(full))
        .stderr(std::process::Stdio::piped())
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(1));
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(err.contains("io_error"), "{err}");
    assert!(!err.to_lowercase().contains("panicked"), "{err}");
}

#[cfg(target_os = "linux")]
#[test]
fn stderr_write_failure_reports_operational_error_without_panic() {
    let temp = Temp::new();
    let full = fs::OpenOptions::new()
        .write(true)
        .open("/dev/full")
        .expect("open /dev/full");
    let out = Command::new(env!("CARGO_BIN_EXE_pro5"))
        .current_dir(&temp.0)
        .args([
            "host",
            "inventory",
            "--project",
            temp.0.to_str().unwrap(),
            "--bogus",
            "--json",
        ])
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::from(full))
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(1));
    assert!(out.stdout.is_empty());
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
        let expected = if args[0] == "delivery" {
            "delivery receipt".to_owned()
        } else if args[0] == "task" || args[0] == "run" {
            args[0].to_owned()
        } else {
            format!("{} {}", args[0], args[1])
        };
        assert_json_usage(&out, &expected);
    }
}

fn assert_json_usage(out: &Output, command: &str) {
    assert_eq!(
        out.status.code(),
        Some(2),
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(out.stdout.is_empty());
    let value: Value = serde_json::from_slice(&out.stderr).unwrap_or_else(|_| {
        panic!(
            "usage error is not JSON: {}",
            String::from_utf8_lossy(&out.stderr)
        )
    });
    assert_eq!(value["schema_version"], 1);
    assert_eq!(value["command"], command);
    assert_eq!(value["error"]["code"], "usage_error");
}

#[test]
fn runtime_usage_errors_honor_json_envelope_matrix() {
    let temp = Temp::new();
    let dir = temp.0.to_str().unwrap();
    let cases: Vec<(Vec<&str>, &str)> = vec![
        (vec!["events", "append", "--json"], "events append"),
        (vec!["events", "bogus", "--json"], "events"),
        (
            vec!["events", "append", "--run-id", "--json"],
            "events append",
        ),
        (
            vec![
                "events", "summary", "--run-id", "demo", "--input", "x", "--json",
            ],
            "events summary",
        ),
        (vec!["tdd", "verify", "--json"], "tdd verify"),
        (vec!["tdd", "bogus", "--json"], "tdd"),
        (vec!["tdd", "verify", "--run-id", "--json"], "tdd verify"),
        (vec!["receipt", "verify", "--json"], "receipt verify"),
        (
            vec!["receipt", "exec", "--receipt", "--json"],
            "receipt exec",
        ),
        (
            vec!["receipt", "verify", "--receipt", "--json"],
            "receipt verify",
        ),
        (vec!["run", "scope", "--project", "--json"], "run"),
        (vec!["run", "check", "--json"], "run check"),
        (vec!["run", "reconcile", "--json"], "run reconcile"),
        (vec!["run", "status", "--json"], "run status"),
        (vec!["run", "bogus", "--json"], "run"),
        (
            vec!["run", "init", "--run-id", "demo", "--json"],
            "run init",
        ),
        (
            vec!["run", "save", "--run-id", "demo", "--json"],
            "run save",
        ),
        (
            vec![
                "run",
                "save",
                "--run-id",
                "demo",
                "--input",
                "x",
                "--expect-version",
                "bad",
                "--json",
            ],
            "run",
        ),
        (
            vec!["run", "save", "--run-id", "demo", "--input", "x", "--json"],
            "run save",
        ),
        (
            vec![
                "receipt",
                "verify",
                "--receipt",
                "x",
                "--expect-exit",
                "bad",
                "--json",
            ],
            "receipt verify",
        ),
        (vec!["receipt", "bogus", "--json"], "receipt"),
        (
            vec!["tdd", "record", "--run-id", "demo", "--json"],
            "tdd record",
        ),
        (vec!["task", "--json"], "task"),
        (vec!["--json", "task"], "task"),
        (
            vec!["task", "bogus", "--run-id", "demo", "--json"],
            "task bogus",
        ),
        (vec!["task", "status", "--run-id", "--json"], "task"),
        (vec!["task", "status", "--json"], "task"),
        (
            vec!["events", "append", "--run-id", "demo", "--input", "--json"],
            "events append",
        ),
        (vec!["delivery", "receipt", "--json"], "delivery receipt"),
        (
            vec!["delivery", "receipt", "--base", "--json"],
            "delivery receipt",
        ),
        (
            vec!["delivery", "receipt", "--unknown", "--json"],
            "delivery receipt",
        ),
        (vec!["audit", "report", "--json"], "audit"),
        (vec!["audit", "report", "--run", "--json"], "audit"),
        (vec!["audit", "bogus", "--json"], "audit"),
        (vec!["audit", "--json"], "audit"),
        (vec!["quiz", "--json"], "quiz"),
        (vec!["quiz", "bogus", "--json"], "quiz"),
        (vec!["quiz", "publish", "--json"], "quiz publish"),
        (vec!["prototype", "--json"], "prototype"),
        (vec!["prototype", "bogus", "--json"], "prototype"),
        (vec!["prototype", "check", "--json"], "prototype check"),
        (
            vec!["prototype", "check", "--template", "--json"],
            "prototype check",
        ),
        (vec!["prototype", "build", "--json"], "prototype build"),
        (vec!["--json", "quiz"], "quiz"),
        (vec!["--json", "prototype"], "prototype"),
        (vec!["--json", "audit"], "audit"),
        (vec!["--json", "events", "append"], "events append"),
        (vec!["--project", dir, "quiz", "--json"], "quiz"),
        (
            vec!["--project", dir, "receipt", "verify", "--json"],
            "receipt",
        ),
        (vec!["--project", dir, "audit", "report", "--json"], "audit"),
    ];
    for (args, command) in cases {
        let out = run(&temp.0, &args);
        assert_json_usage(&out, command);
    }
    let human = run(&temp.0, &["--project", dir, "quiz"]);
    assert_eq!(human.status.code(), Some(2));
    assert!(human.stdout.is_empty());
    assert!(String::from_utf8_lossy(&human.stderr).contains("usage_error"));
    for args in [
        vec!["events", "append"],
        vec!["run", "wat"],
        vec!["run", "scope", "--project"],
        vec!["delivery", "receipt"],
        vec!["audit"],
        vec!["quiz", "publish"],
        vec!["prototype", "build"],
    ] {
        let out = run(&temp.0, &args);
        assert_eq!(out.status.code(), Some(2), "{args:?}");
        assert!(out.stdout.is_empty(), "{args:?}");
        let stderr = String::from_utf8_lossy(&out.stderr);
        assert!(stderr.contains("usage"), "{args:?}: {stderr}");
    }
}

#[test]
fn help_and_usage_boundaries_are_consistent() {
    let temp = Temp::new();
    for (args, needle) in [
        (vec!["run", "--help"], "pro5 run"),
        (vec!["run", "scope", "--help"], "snapshot|scope"),
        (vec!["events", "append", "--help"], "events append"),
        (vec!["tdd", "verify", "--help"], "tdd verify"),
        (vec!["receipt", "exec", "--help"], "receipt exec"),
        (vec!["receipt", "verify", "--help"], "receipt verify"),
        (vec!["task", "status", "--help"], "pro5 task"),
        (vec!["task", "plan", "--help"], "pro5 task"),
        (vec!["delivery", "--help"], "delivery receipt"),
        (vec!["delivery", "receipt", "--help"], "delivery receipt"),
        (vec!["quiz", "publish", "--help"], "quiz publish"),
        (vec!["prototype", "check", "--help"], "prototype check"),
        (vec!["prototype", "build", "--help"], "prototype build"),
        (vec!["audit", "--help"], "audit report"),
        (vec!["audit", "report", "--help"], "audit report"),
        (vec!["host", "--json", "--help"], "usage: pro5 host"),
        (vec!["--json", "run", "scope", "--help"], "snapshot|scope"),
        (
            vec!["--project", temp.0.to_str().unwrap(), "quiz", "--help"],
            "quiz publish",
        ),
        (
            vec!["--project", temp.0.to_str().unwrap(), "receipt", "--help"],
            "receipt exec",
        ),
        (
            vec!["--project", temp.0.to_str().unwrap(), "audit", "--help"],
            "audit report",
        ),
    ] {
        let out = run(&temp.0, &args);
        assert!(
            out.status.success(),
            "{args:?}: {}",
            String::from_utf8_lossy(&out.stderr)
        );
        assert!(out.stderr.is_empty(), "{args:?}");
        let stdout = String::from_utf8_lossy(&out.stdout);
        assert!(stdout.contains(needle), "{args:?}: {stdout}");
    }
    for args in [vec!["quiz"], vec!["prototype"]] {
        let out = run(&temp.0, &args);
        assert_eq!(out.status.code(), Some(2), "{args:?}");
        assert!(out.stdout.is_empty(), "{args:?}");
        assert!(String::from_utf8_lossy(&out.stderr).contains("usage:"));
    }
    let audit = run(&temp.0, &["audit"]);
    assert_eq!(audit.status.code(), Some(2));
    assert!(audit.stdout.is_empty());
    assert!(String::from_utf8_lossy(&audit.stderr).contains("usage_error"));
}

#[cfg(unix)]
#[test]
fn receipt_exec_preserves_child_arguments_after_delimiter() {
    let temp = Temp::new();
    let repo = temp.0.to_str().unwrap();
    for (prefix, receipt_name) in [
        (Vec::<&str>::new(), "child-receipt.json"),
        (vec!["--json"], "leading-receipt.json"),
    ] {
        let receipt = temp.0.join(receipt_name);
        let mut args = prefix;
        args.extend([
            "receipt",
            "exec",
            "--repo",
            repo,
            "--receipt",
            receipt.to_str().unwrap(),
            "--timeout",
            "10",
            "--json",
            "--",
            "sh",
            "-c",
            "test \"$1\" = --help && test \"$2\" = --json",
            "x",
            "--help",
            "--json",
        ]);
        let out = run(&temp.0, &args);
        assert!(
            out.status.success(),
            "{args:?}: {}",
            String::from_utf8_lossy(&out.stderr)
        );
        assert!(out.stdout.is_empty(), "{args:?}");
        assert!(out.stderr.is_empty(), "{args:?}");
        assert!(receipt.is_file(), "{args:?}");
    }

    use std::ffi::OsString;
    use std::os::unix::ffi::OsStringExt;
    let bad = OsString::from_vec(b"arg-\xff".to_vec());
    let receipt = temp.0.join(".git/frr-nonutf8.json");
    let out = Command::new(env!("CARGO_BIN_EXE_pro5"))
        .current_dir(&temp.0)
        .env("OPENSPEC_TELEMETRY", "0")
        .env("OPENSPEC_NO_UPDATE_CHECK", "1")
        .env("OPENSPEC_NO_COMPLETIONS", "1")
        .args([
            OsString::from("--json"),
            OsString::from("receipt"),
            OsString::from("exec"),
            OsString::from("--repo"),
            OsString::from("."),
            OsString::from("--receipt"),
            receipt.clone().into_os_string(),
            OsString::from("--timeout"),
            OsString::from("5"),
            OsString::from("--"),
            OsString::from("sh"),
            OsString::from("-c"),
            OsString::from("exit 0"),
            bad,
        ])
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(out.stdout.is_empty());
    assert!(out.stderr.is_empty());
    let receipt: Value = serde_json::from_slice(&fs::read(&receipt).unwrap()).unwrap();
    assert_eq!(receipt["command"]["argument_count"], 4);
    assert_eq!(
        receipt["command"]["argv_sha256"],
        "1f03e5da94b588b077214b8c2c6390bf48fd760fdf57c169be9aa1aa9080ad4e"
    );
}

#[test]
fn non_runtime_routes_and_validation_exit_classes_stay_compatible() {
    let temp = Temp::new();
    let dir = temp.0.to_str().unwrap();
    let routed = run(&temp.0, &["--project", dir, "run", "scope", "--json"]);
    assert!(routed.status.success());
    let value: Value = serde_json::from_slice(&routed.stdout).unwrap();
    assert_eq!(value["command"], "run scope");
    assert!(routed.stderr.is_empty());

    let delimiter_json = run(
        &temp.0,
        &["--project", dir, "receipt", "exec", "--", "true", "--json"],
    );
    assert_eq!(delimiter_json.status.code(), Some(2));
    assert!(delimiter_json.stdout.is_empty());
    let stderr = String::from_utf8_lossy(&delimiter_json.stderr);
    assert!(stderr.contains("usage_error"), "{stderr}");
    assert!(!stderr.trim_start().starts_with('{'), "{stderr}");

    let quiz_delimiter = run(&temp.0, &["--project", dir, "quiz", "--", "--json"]);
    assert_eq!(quiz_delimiter.status.code(), Some(2));
    let stderr = String::from_utf8_lossy(&quiz_delimiter.stderr);
    assert!(stderr.contains("usage_error"), "{stderr}");
    assert!(!stderr.trim_start().starts_with('{'), "{stderr}");

    let compat = run(&temp.0, &["--json", "compat", "openspec", "version"]);
    assert!(compat.status.success());
    assert_eq!(
        String::from_utf8_lossy(&compat.stdout).trim(),
        "OpenSpec 2.4.1 (standalone)"
    );
    assert!(compat.stderr.is_empty());

    let archive = run(
        &temp.0,
        &[
            "--project",
            temp.0.to_str().unwrap(),
            "archive",
            "recover",
            "--help",
        ],
    );
    assert!(archive.status.success());
    assert!(String::from_utf8_lossy(&archive.stdout).contains("archive recover"));

    let audit = run(
        &temp.0,
        &["audit", "report", "--run", "missing-run", "--json"],
    );
    assert_eq!(audit.status.code(), Some(1));
    let value: Value = serde_json::from_slice(&audit.stderr).unwrap();
    assert_eq!(value["command"], "audit");
    assert_eq!(value["error"]["code"], "audit_error");

    let quiz = run(&temp.0, &["quiz", "publish", "0", "unused.json", "--json"]);
    assert_eq!(quiz.status.code(), Some(1));
    let value: Value = serde_json::from_slice(&quiz.stderr).unwrap();
    assert_eq!(value["command"], "quiz publish");
    assert_eq!(value["error"]["code"], "invalid_content");

    let prototype = run(
        &temp.0,
        &["prototype", "check", "missing-tokens.json", "--json"],
    );
    assert_eq!(prototype.status.code(), Some(1));
    let value: Value = serde_json::from_slice(&prototype.stderr).unwrap();
    assert_eq!(value["command"], "prototype check");
    assert_eq!(value["error"]["code"], "invalid_content");

    let receipt = run(
        &temp.0,
        &[
            "delivery",
            "receipt",
            "--project",
            temp.0.to_str().unwrap(),
            "--base",
            "HEAD",
            "--validate",
            "--json",
        ],
    );
    assert_eq!(receipt.status.code(), Some(2));
    let value: Value = serde_json::from_slice(&receipt.stderr).unwrap();
    assert_eq!(value["command"], "delivery receipt");
    assert_eq!(value["error"]["code"], "invalid_content");
}
