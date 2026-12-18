use serde_json::{Value, json};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::sync::atomic::{AtomicU64, Ordering};

static NEXT: AtomicU64 = AtomicU64::new(0);
struct Temp(PathBuf);
impl Temp {
    fn new() -> Self {
        let path = std::env::temp_dir().join(format!(
            "pentapro-tdd-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&path).unwrap();
        #[cfg(any(windows, target_os = "macos"))]
        let path = fs::canonicalize(&path).unwrap();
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
fn ok(dir: &Path, args: &[&str]) -> Value {
    let out = run(dir, args);
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    serde_json::from_slice(&out.stdout).unwrap()
}
fn receipt(temp: &Temp, name: &str, command: &str) -> Output {
    let path = temp.0.join(name);
    #[cfg(unix)]
    let shell = ["sh", "-c", command];
    #[cfg(windows)]
    let shell = ["cmd", "/c", command];
    run(
        &temp.0,
        &[
            "receipt",
            "exec",
            "--repo",
            temp.0.to_str().unwrap(),
            "--receipt",
            path.to_str().unwrap(),
            "--timeout",
            "5",
            "--",
            shell[0],
            shell[1],
            shell[2],
        ],
    )
}
fn setup(temp: &Temp) {
    temp.seed();
    ok(
        &temp.0,
        &[
            "run",
            "init",
            "--run-id",
            "tdd-run",
            "--objective",
            "TDD",
            "--json",
        ],
    );
    let plan = json!({
        "schema_version": 1,
        "run_id": "tdd-run",
        "plan_version": 1,
        "tasks": [{
            "id": "a",
            "deps": [],
            "owner": "factory_implementer",
            "write_scopes": ["src/a/"],
            "criteria": [{"id": "a-1", "statement": "Assertion is demonstrated."}],
            "tdd": true,
            "status": "pending",
            "evidence": []
        }]
    });
    let path = temp.0.join("plan.json");
    fs::write(&path, serde_json::to_vec(&plan).unwrap()).unwrap();
    assert!(
        run(
            &temp.0,
            &[
                "task",
                "plan",
                "init",
                "--run-id",
                "tdd-run",
                "--input",
                path.to_str().unwrap(),
                "--json"
            ]
        )
        .status
        .success()
    );
}

#[test]
fn red_green_and_environment_failure() {
    let temp = Temp::new();
    setup(&temp);
    assert_eq!(receipt(&temp, "red.json", "exit 1").status.code(), Some(1));
    let red = run(
        &temp.0,
        &[
            "tdd",
            "record",
            "--run-id",
            "tdd-run",
            "--record-id",
            "red-1",
            "--task",
            "a",
            "--criterion",
            "a-1",
            "--phase",
            "red",
            "--receipt",
            "red.json",
            "--json",
        ],
    );
    assert!(
        red.status.success(),
        "{}",
        String::from_utf8_lossy(&red.stderr)
    );
    let red_only = run(&temp.0, &["tdd", "verify", "--run-id", "tdd-run", "--json"]);
    assert_eq!(red_only.status.code(), Some(1));

    assert_eq!(
        receipt(&temp, "green.json", "exit 0").status.code(),
        Some(0)
    );
    let green = run(
        &temp.0,
        &[
            "tdd",
            "record",
            "--run-id",
            "tdd-run",
            "--record-id",
            "green-1",
            "--task",
            "a",
            "--criterion",
            "a-1",
            "--phase",
            "green",
            "--receipt",
            "green.json",
            "--json",
        ],
    );
    assert!(
        green.status.success(),
        "{}",
        String::from_utf8_lossy(&green.stderr)
    );
    let verified = ok(&temp.0, &["tdd", "verify", "--run-id", "tdd-run", "--json"]);
    assert_eq!(
        verified["data"]["tasks"][0]["criteria"][0]["status"],
        "green_observed"
    );
    assert!(verified["data"].get("all_green").is_none());

    assert!(
        run(
            &temp.0,
            &[
                "task",
                "status",
                "--run-id",
                "tdd-run",
                "--task",
                "a",
                "--status",
                "running",
                "--expect-version",
                "1",
                "--json"
            ]
        )
        .status
        .success()
    );
    // I6-R12 / I6-PLAN-17: a valid RED+GREEN chain is not enough; every
    // criterion also needs linked evidence, so this done transition is refused.
    let done = run(
        &temp.0,
        &[
            "task",
            "status",
            "--run-id",
            "tdd-run",
            "--task",
            "a",
            "--status",
            "done",
            "--expect-version",
            "2",
            "--json",
        ],
    );
    assert_eq!(done.status.code(), Some(1));
    let done_error: Value = serde_json::from_slice(&done.stderr).unwrap();
    assert_eq!(done_error["error"]["code"], "evidence_missing");

    let backfill = run(
        &temp.0,
        &[
            "tdd",
            "record",
            "--run-id",
            "tdd-run",
            "--record-id",
            "red-2",
            "--task",
            "a",
            "--criterion",
            "a-1",
            "--phase",
            "red",
            "--receipt",
            "red.json",
            "--json",
        ],
    );
    assert!(!backfill.status.success());

    let out = run(
        &temp.0,
        &[
            "tdd",
            "record",
            "--run-id",
            "tdd-run",
            "--record-id",
            "env-1",
            "--task",
            "a",
            "--criterion",
            "a-1",
            "--phase",
            "red",
            "--receipt",
            "missing.json",
            "--json",
        ],
    );
    assert!(!out.status.success());
    let error: Value = serde_json::from_slice(&out.stderr).unwrap();
    assert_eq!(error["error"]["code"], "receipt_missing");
}

#[cfg(unix)]
#[test]
fn tdd_record_rejects_final_symlink_receipt() {
    let temp = Temp::new();
    setup(&temp);
    assert_eq!(receipt(&temp, "red.json", "exit 1").status.code(), Some(1));
    std::os::unix::fs::symlink("red.json", temp.0.join("red-link.json")).unwrap();
    let out = run(
        &temp.0,
        &[
            "tdd",
            "record",
            "--run-id",
            "tdd-run",
            "--record-id",
            "red-link",
            "--task",
            "a",
            "--criterion",
            "a-1",
            "--phase",
            "red",
            "--receipt",
            "red-link.json",
            "--json",
        ],
    );
    assert_eq!(out.status.code(), Some(1));
    let error: Value = serde_json::from_slice(&out.stderr).unwrap();
    assert_eq!(error["error"]["code"], "unsafe_path");
    assert!(!temp.0.join("docs/agents/runs/tdd-run/tdd.jsonl").exists());
}

#[test]
fn tdd_done_without_criterion_evidence_is_rejected() {
    let temp = Temp::new();
    setup(&temp);
    assert_eq!(receipt(&temp, "red.json", "exit 1").status.code(), Some(1));
    assert!(
        run(
            &temp.0,
            &[
                "tdd",
                "record",
                "--run-id",
                "tdd-run",
                "--record-id",
                "red-1",
                "--task",
                "a",
                "--criterion",
                "a-1",
                "--phase",
                "red",
                "--receipt",
                "red.json",
                "--json",
            ],
        )
        .status
        .success()
    );
    assert_eq!(
        receipt(&temp, "green.json", "exit 0").status.code(),
        Some(0)
    );
    assert!(
        run(
            &temp.0,
            &[
                "tdd",
                "record",
                "--run-id",
                "tdd-run",
                "--record-id",
                "green-1",
                "--task",
                "a",
                "--criterion",
                "a-1",
                "--phase",
                "green",
                "--receipt",
                "green.json",
                "--json",
            ],
        )
        .status
        .success()
    );
    assert!(
        run(
            &temp.0,
            &[
                "task",
                "status",
                "--run-id",
                "tdd-run",
                "--task",
                "a",
                "--status",
                "running",
                "--expect-version",
                "1",
                "--json",
            ],
        )
        .status
        .success()
    );
    let done = run(
        &temp.0,
        &[
            "task",
            "status",
            "--run-id",
            "tdd-run",
            "--task",
            "a",
            "--status",
            "done",
            "--expect-version",
            "2",
            "--json",
        ],
    );
    assert_eq!(done.status.code(), Some(1));
    let error: Value = serde_json::from_slice(&done.stderr).unwrap();
    assert_eq!(error["error"]["code"], "evidence_missing");
    let shown = ok(
        &temp.0,
        &["task", "plan", "show", "--run-id", "tdd-run", "--json"],
    );
    assert_eq!(shown["data"]["plan"]["tasks"][0]["status"], "running");
    assert_eq!(shown["data"]["plan"]["tasks"][0]["evidence"], json!([]));
}

#[test]
fn green_without_red_refactor_repeat_and_future_receipt() {
    let temp = Temp::new();
    setup(&temp);
    // GREEN first is rejected.
    assert_eq!(
        receipt(&temp, "green0.json", "exit 0").status.code(),
        Some(0)
    );
    let green_first = run(
        &temp.0,
        &[
            "tdd",
            "record",
            "--run-id",
            "tdd-run",
            "--record-id",
            "green-0",
            "--task",
            "a",
            "--criterion",
            "a-1",
            "--phase",
            "green",
            "--receipt",
            "green0.json",
            "--json",
        ],
    );
    assert!(!green_first.status.success());

    // RED then GREEN then two REFACTOR records.
    assert_eq!(receipt(&temp, "red.json", "exit 1").status.code(), Some(1));
    for (id, phase, file) in [
        ("red-1", "red", "red.json"),
        ("green-1", "green", "green0.json"),
        ("refactor-1", "refactor", "green0.json"),
        ("refactor-2", "refactor", "green0.json"),
    ] {
        let out = run(
            &temp.0,
            &[
                "tdd",
                "record",
                "--run-id",
                "tdd-run",
                "--record-id",
                id,
                "--task",
                "a",
                "--criterion",
                "a-1",
                "--phase",
                phase,
                "--receipt",
                file,
                "--json",
            ],
        );
        assert!(
            out.status.success(),
            "{}",
            String::from_utf8_lossy(&out.stderr)
        );
    }

    // A future-dated receipt is environment failure.
    assert_eq!(
        receipt(&temp, "future.json", "exit 1").status.code(),
        Some(1)
    );
    let future = temp.0.join("future.json");
    let mut value: Value = serde_json::from_slice(&fs::read(&future).unwrap()).unwrap();
    value["started_at"] = Value::String("2035-01-01T00:00:00+00:00".into());
    fs::write(&future, serde_json::to_vec(&value).unwrap()).unwrap();
    let out = run(
        &temp.0,
        &[
            "tdd",
            "record",
            "--run-id",
            "tdd-run",
            "--record-id",
            "future-1",
            "--task",
            "a",
            "--criterion",
            "a-1",
            "--phase",
            "red",
            "--receipt",
            "future.json",
            "--json",
        ],
    );
    assert!(!out.status.success());

    // Unknown selections are errors.
    let unknown = run(
        &temp.0,
        &[
            "tdd", "verify", "--run-id", "tdd-run", "--task", "nope", "--json",
        ],
    );
    assert!(!unknown.status.success());
}

#[cfg(unix)]
#[test]
fn tdd_commands_use_the_safe_plan_reader() {
    let temp = Temp::new();
    setup(&temp);
    let plan_path = temp.0.join("docs/agents/runs/tdd-run/plan.json");
    let outside = temp.0.join("plan-outside.json");
    fs::copy(&plan_path, &outside).unwrap();
    let verify = ["tdd", "verify", "--run-id", "tdd-run", "--json"];
    let record = [
        "tdd",
        "record",
        "--run-id",
        "tdd-run",
        "--record-id",
        "safe-plan",
        "--task",
        "a",
        "--criterion",
        "a-1",
        "--phase",
        "red",
        "--receipt",
        "red.json",
        "--json",
    ];

    fs::remove_file(&plan_path).unwrap();
    std::os::unix::fs::symlink(&outside, &plan_path).unwrap();
    for args in [&verify[..], &record[..]] {
        let out = run(&temp.0, args);
        assert_eq!(out.status.code(), Some(1), "command {args:?}");
        let error: Value = serde_json::from_slice(&out.stderr).unwrap();
        assert_eq!(error["error"]["code"], "unsafe_path", "command {args:?}");
    }

    fs::remove_file(&plan_path).unwrap();
    std::os::unix::fs::symlink(temp.0.join("missing-plan.json"), &plan_path).unwrap();
    for args in [&verify[..], &record[..]] {
        let out = run(&temp.0, args);
        assert_eq!(out.status.code(), Some(1), "command {args:?}");
        let error: Value = serde_json::from_slice(&out.stderr).unwrap();
        assert_eq!(error["error"]["code"], "unsafe_path", "command {args:?}");
    }

    fs::remove_file(&plan_path).unwrap();
    fs::hard_link(&outside, &plan_path).unwrap();
    for args in [&verify[..], &record[..]] {
        let out = run(&temp.0, args);
        assert_eq!(out.status.code(), Some(1), "command {args:?}");
        let error: Value = serde_json::from_slice(&out.stderr).unwrap();
        assert_eq!(error["error"]["code"], "unsafe_path", "command {args:?}");
    }
}

#[test]
fn missing_run_reports_run_not_found_before_reading_plan() {
    let temp = Temp::new();
    temp.seed();
    let output = run(
        &temp.0,
        &[
            "tdd",
            "record",
            "--run-id",
            "never-created",
            "--record-id",
            "r1",
            "--task",
            "a",
            "--criterion",
            "a-1",
            "--phase",
            "red",
            "--receipt",
            "missing.json",
            "--json",
        ],
    );
    assert_eq!(output.status.code(), Some(1));
    let error: Value = serde_json::from_slice(&output.stderr).unwrap();
    assert_eq!(error["error"]["code"], "run_not_found");
    let run_dir = temp.0.join("docs/agents/runs/never-created");
    assert!(!run_dir.exists(), "missing run must not be created");
    assert!(!run_dir.join("tdd.jsonl").exists());
}

#[test]
fn future_receipt_is_rejected_on_a_fresh_criterion() {
    let temp = Temp::new();
    setup(&temp);
    assert_eq!(
        receipt(&temp, "future.json", "exit 1").status.code(),
        Some(1)
    );
    let path = temp.0.join("future.json");
    let mut value: Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
    value["started_at"] = Value::String("2035-01-01T00:00:00+00:00".into());
    fs::write(&path, serde_json::to_vec(&value).unwrap()).unwrap();
    let out = run(
        &temp.0,
        &[
            "tdd",
            "record",
            "--run-id",
            "tdd-run",
            "--record-id",
            "future-fresh",
            "--task",
            "a",
            "--criterion",
            "a-1",
            "--phase",
            "red",
            "--receipt",
            "future.json",
            "--json",
        ],
    );
    assert!(!out.status.success());
    let error: Value = serde_json::from_slice(&out.stderr).unwrap();
    assert_eq!(error["error"]["code"], "tdd_environment_failure");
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
    assert!(
        output.stderr.is_empty(),
        "unexpected stderr: {}",
        String::from_utf8_lossy(&output.stderr)
    );
}

#[test]
fn human_output_for_record_and_verify() {
    let temp = Temp::new();
    setup(&temp);
    assert_eq!(
        receipt(&temp, "red-human.json", "exit 1").status.code(),
        Some(1)
    );

    let red = run(
        &temp.0,
        &[
            "tdd",
            "record",
            "--run-id",
            "tdd-run",
            "--record-id",
            "red-human",
            "--task",
            "a",
            "--criterion",
            "a-1",
            "--phase",
            "red",
            "--receipt",
            "red-human.json",
        ],
    );
    assert!(red.status.success());
    assert_plain(&red, &["TDD record red-human appended."]);

    let red_only = run(&temp.0, &["tdd", "verify", "--run-id", "tdd-run"]);
    assert_eq!(red_only.status.code(), Some(1));
    assert_plain(
        &red_only,
        &[
            "TDD verification for run tdd-run:",
            "a/a-1: red_only (latest red red-human.json)",
            "TDD verification: not all selected criteria are green.",
        ],
    );

    assert_eq!(
        receipt(&temp, "green-human.json", "exit 0").status.code(),
        Some(0)
    );
    let green = run(
        &temp.0,
        &[
            "tdd",
            "record",
            "--run-id",
            "tdd-run",
            "--record-id",
            "green-human",
            "--task",
            "a",
            "--criterion",
            "a-1",
            "--phase",
            "green",
            "--receipt",
            "green-human.json",
        ],
    );
    assert!(green.status.success());
    assert_plain(&green, &["TDD record green-human appended."]);

    let verified = run(&temp.0, &["tdd", "verify", "--run-id", "tdd-run"]);
    assert!(verified.status.success());
    assert_plain(
        &verified,
        &[
            "a/a-1: green_observed (latest green green-human.json)",
            "TDD verification: all selected criteria are green.",
        ],
    );

    let duplicate = run(
        &temp.0,
        &[
            "tdd",
            "record",
            "--run-id",
            "tdd-run",
            "--record-id",
            "green-human",
            "--task",
            "a",
            "--criterion",
            "a-1",
            "--phase",
            "green",
            "--receipt",
            "green-human.json",
        ],
    );
    assert!(duplicate.status.success());
    assert_plain(
        &duplicate,
        &["TDD record green-human already present; no change."],
    );
}
