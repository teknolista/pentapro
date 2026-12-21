use serde_json::{Value, json};
use std::fs;
#[cfg(unix)]
#[cfg(target_os = "linux")]
use std::os::unix::ffi::OsStringExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::sync::atomic::{AtomicU64, Ordering};

static NEXT: AtomicU64 = AtomicU64::new(0);

struct Temp(PathBuf);

impl Temp {
    fn new() -> Self {
        let path = std::env::temp_dir().join(format!(
            "pentapro-run-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&path).unwrap();
        Self(path)
    }

    fn git(&self, args: &[&str]) {
        let output = Command::new("git")
            .args(args)
            .current_dir(&self.0)
            .output()
            .unwrap();
        assert!(
            output.status.success(),
            "git {:?}: {}",
            args,
            String::from_utf8_lossy(&output.stderr)
        );
    }

    fn seed(&self) {
        self.git(&["init", "-q"]);
        self.git(&["config", "user.email", "test@example.com"]);
        self.git(&["config", "user.name", "Test"]);
        let excludes = self.0.join(".git").join("pentapro-empty-exclude");
        fs::write(&excludes, b"").unwrap();
        let excludes_value = excludes.to_string_lossy().replace('\\', "/");
        self.git(&["config", "core.excludesfile", &excludes_value]);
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
    Command::new(env!("CARGO_BIN_EXE_pro5"))
        .current_dir(dir)
        .env("OPENSPEC_TELEMETRY", "0")
        .env("OPENSPEC_NO_UPDATE_CHECK", "1")
        .env("OPENSPEC_NO_COMPLETIONS", "1")
        .args(args)
        .output()
        .unwrap()
}

fn json(output: &Output) -> Value {
    serde_json::from_slice(&output.stdout).unwrap_or_else(|_| {
        panic!(
            "stdout is not JSON: {}; stderr: {}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        )
    })
}

fn ok(dir: &Path, args: &[&str]) -> Value {
    let output = run(dir, args);
    assert!(
        output.status.success(),
        "command {:?} failed: {}",
        args,
        String::from_utf8_lossy(&output.stderr)
    );
    json(&output)
}

#[test]
fn scoped_gates_keep_code_evidence_after_a_contract_only_edit() {
    let temp = Temp::new();
    temp.seed();
    let change = temp.0.join("pentapro/changes/demo/change.md");
    fs::create_dir_all(change.parent().unwrap()).unwrap();
    fs::write(&change, "First contract wording\n").unwrap();
    ok(
        &temp.0,
        &[
            "run",
            "init",
            "--run-id",
            "scoped-run",
            "--objective",
            "Scoped gate fixture",
            "--json",
        ],
    );
    let record_path = temp.0.join("docs/agents/runs/scoped-run/run.json");
    let scope = ok(&temp.0, &["run", "scope", "--json"])["data"].clone();
    let mut record: Value = serde_json::from_slice(&fs::read(&record_path).unwrap()).unwrap();
    record["gates"] = serde_json::json!([
        {"id": "code-review", "kind": "review", "required": true, "status": "passed",
         "snapshot": scope["source"], "evidence": "review.txt", "reason": null, "basis": "source"},
        {"id": "contract-review", "kind": "spec-review", "required": true, "status": "passed",
         "snapshot": scope["change"], "evidence": "spec.txt", "reason": null, "basis": "change"}
    ]);
    fs::write(&record_path, serde_json::to_vec_pretty(&record).unwrap()).unwrap();
    assert!(
        run(
            &temp.0,
            &["run", "check", "--run-id", "scoped-run", "--json"]
        )
        .status
        .success()
    );

    fs::write(&change, "Non-normative contract wording\n").unwrap();
    let snapshot = ok(&temp.0, &["run", "snapshot", "--json"]);
    record["snapshot"] = snapshot["data"].clone();
    record["history"][0]["snapshot"] = snapshot["data"]["fingerprint"].clone();
    fs::write(&record_path, serde_json::to_vec_pretty(&record).unwrap()).unwrap();
    let stale = run(
        &temp.0,
        &["run", "check", "--run-id", "scoped-run", "--json"],
    );
    assert!(!stale.status.success());

    record["gates"][1] = serde_json::json!({
        "id": "contract-review", "kind": "spec-review", "required": true, "status": "pending",
        "snapshot": null, "evidence": null, "reason": null, "basis": "change"
    });
    fs::write(&record_path, serde_json::to_vec_pretty(&record).unwrap()).unwrap();
    let checked = run(
        &temp.0,
        &["run", "check", "--run-id", "scoped-run", "--json"],
    );
    assert!(
        checked.status.success(),
        "{}",
        String::from_utf8_lossy(&checked.stderr)
    );
}

#[test]
fn snapshot_excludes_records_and_logs_and_accepts_detached_head() {
    let temp = Temp::new();
    temp.seed();
    fs::create_dir_all(temp.0.join("nested/deep")).unwrap();
    fs::write(temp.0.join("nested/deep/file.txt"), "content\n").unwrap();
    fs::create_dir_all(temp.0.join("docs/agents/runs/example")).unwrap();
    fs::write(temp.0.join("docs/agents/runs/example/run.json"), "{}\n").unwrap();
    fs::write(temp.0.join("AGENTS.log"), "ignored\n").unwrap();

    let native = ok(&temp.0, &["run", "snapshot", "--json"]);
    let fingerprint = native["data"]["fingerprint"].as_str().unwrap().to_owned();
    assert_eq!(fingerprint.len(), 64);
    assert!(
        fingerprint
            .bytes()
            .all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase())
    );
    let head = native["data"]["head"].as_str().unwrap().to_owned();
    assert_eq!(head.len(), 40);

    // Run metadata and root logs are excluded; ordinary source changes are not.
    fs::write(
        temp.0.join("docs/agents/runs/example/run.json"),
        "{\"changed\":true}\n",
    )
    .unwrap();
    fs::write(temp.0.join("AGENTS.log"), "changed\n").unwrap();
    let ignored = ok(&temp.0, &["run", "snapshot", "--json"]);
    assert_eq!(ignored["data"]["fingerprint"], fingerprint.as_str());
    fs::write(temp.0.join("nested/deep/file.txt"), "changed\n").unwrap();
    let changed = ok(&temp.0, &["run", "snapshot", "--json"]);
    assert_ne!(changed["data"]["fingerprint"], fingerprint.as_str());

    temp.git(&["checkout", "-q", "--detach", "HEAD"]);
    let detached = ok(&temp.0, &["run", "snapshot", "--json"]);
    assert_eq!(detached["data"]["head"], head.as_str());
    assert_eq!(
        detached["data"]["fingerprint"],
        changed["data"]["fingerprint"]
    );
}

#[test]
fn init_check_save_and_cas() {
    let temp = Temp::new();
    temp.seed();
    let initialized = ok(
        &temp.0,
        &[
            "run",
            "init",
            "--run-id",
            "sample-run",
            "--objective",
            "Exercise the native run record",
            "--contract",
            "README.md",
            "--json",
        ],
    );
    assert_eq!(initialized["data"]["run_id"], "sample-run");
    let record_path = temp.0.join("docs/agents/runs/sample-run/run.json");
    assert!(record_path.is_file());

    let checked = ok(
        &temp.0,
        &["run", "check", "--run-id", "sample-run", "--json"],
    );
    assert_eq!(checked["data"]["run_id"], "sample-run");

    let mut record: Value = serde_json::from_slice(&fs::read(&record_path).unwrap()).unwrap();
    record["state"] = Value::String("CONTRACT".into());
    record["next_action"] = Value::String("Review the contract".into());
    let candidate = temp.0.join("docs/agents/runs/sample-run/candidate.json");
    fs::write(&candidate, serde_json::to_vec_pretty(&record).unwrap()).unwrap();
    let saved = ok(
        &temp.0,
        &[
            "run",
            "save",
            "--run-id",
            "sample-run",
            "--input",
            candidate.to_str().unwrap(),
            "--expect-version",
            "1",
            "--json",
        ],
    );
    assert_eq!(saved["data"]["run_id"], "sample-run");
    let stored: Value = serde_json::from_slice(&fs::read(&record_path).unwrap()).unwrap();
    assert_eq!(stored["record_version"], 2);
    assert_eq!(stored["state"], "CONTRACT");

    let stale = run(
        &temp.0,
        &[
            "run",
            "save",
            "--run-id",
            "sample-run",
            "--input",
            candidate.to_str().unwrap(),
            "--expect-version",
            "1",
            "--json",
        ],
    );
    assert!(!stale.status.success());
    let error: Value = serde_json::from_slice(&stale.stderr).unwrap();
    assert_eq!(error["error"]["code"], "run_version_conflict");
}

#[test]
fn duplicate_candidate_key_is_rejected() {
    let temp = Temp::new();
    temp.seed();
    ok(
        &temp.0,
        &[
            "run",
            "init",
            "--run-id",
            "duplicate-key",
            "--objective",
            "Reject duplicate JSON",
            "--json",
        ],
    );
    let candidate = temp.0.join("candidate.json");
    fs::write(&candidate, br#"{"schema_version":1,"schema_version":1}"#).unwrap();
    let output = run(
        &temp.0,
        &[
            "run",
            "save",
            "--run-id",
            "duplicate-key",
            "--input",
            candidate.to_str().unwrap(),
            "--expect-version",
            "1",
            "--json",
        ],
    );
    assert!(!output.status.success());
    let error: Value = serde_json::from_slice(&output.stderr).unwrap();
    assert_eq!(error["error"]["code"], "invalid_content");
}

#[test]
fn init_refuses_existing_run() {
    let temp = Temp::new();
    temp.seed();
    ok(
        &temp.0,
        &[
            "run",
            "init",
            "--run-id",
            "once-only",
            "--objective",
            "Create once",
            "--json",
        ],
    );
    let output = run(
        &temp.0,
        &[
            "run",
            "init",
            "--run-id",
            "once-only",
            "--objective",
            "Create twice",
            "--json",
        ],
    );
    assert!(!output.status.success());
    let error: Value = serde_json::from_slice(&output.stderr).unwrap();
    assert_eq!(error["error"]["code"], "already_exists");
}

#[test]
fn init_writes_stable_documented_format() {
    let temp = Temp::new();
    temp.seed();
    let initialized = ok(
        &temp.0,
        &[
            "run",
            "init",
            "--run-id",
            "diff-run",
            "--objective",
            "Deterministic run record",
            "--contract",
            "README.md",
            "--json",
        ],
    );
    let record_path = temp.0.join("docs/agents/runs/diff-run/run.json");
    let first = fs::read(&record_path).unwrap();
    assert!(first.ends_with(b"\n"));
    let record: Value = serde_json::from_slice(&first).unwrap();
    assert_eq!(record["schema_version"], 1);
    assert_eq!(record["run_id"], "diff-run");
    assert_eq!(record["record_version"], 1);
    assert_eq!(record["state"], "INTAKE");
    assert_eq!(record["objective"], "Deterministic run record");
    assert_eq!(record["contracts"], json!(["README.md"]));
    let branch = Command::new("git")
        .args(["symbolic-ref", "--short", "HEAD"])
        .current_dir(&temp.0)
        .output()
        .unwrap();
    assert_eq!(
        record["repository"]["branch"].as_str().unwrap(),
        String::from_utf8_lossy(&branch.stdout).trim()
    );
    assert_eq!(record["orchestrator"], "main-session");
    assert_eq!(record["history"].as_array().unwrap().len(), 1);
    assert_eq!(record["history"][0]["state"], "INTAKE");
    assert_eq!(
        fs::canonicalize(initialized["data"]["path"].as_str().unwrap()).unwrap(),
        fs::canonicalize(&record_path).unwrap()
    );

    fs::remove_dir_all(temp.0.join("docs/agents/runs/diff-run")).unwrap();
    ok(
        &temp.0,
        &[
            "run",
            "init",
            "--run-id",
            "diff-run",
            "--objective",
            "Deterministic run record",
            "--contract",
            "README.md",
            "--json",
        ],
    );
    let second = fs::read(&record_path).unwrap();
    assert_eq!(first, second);
}

#[test]
fn status_and_reconcile_use_data_with_expected_exits() {
    let temp = Temp::new();
    temp.seed();
    ok(
        &temp.0,
        &[
            "run",
            "init",
            "--run-id",
            "status-run",
            "--objective",
            "Status and reconcile",
            "--json",
        ],
    );
    let status = ok(
        &temp.0,
        &["run", "status", "--run-id", "status-run", "--json"],
    );
    assert_eq!(status["data"]["snapshot_stale"], false);

    fs::write(temp.0.join("README.md"), "changed\n").unwrap();
    let reconcile = run(
        &temp.0,
        &["run", "reconcile", "--run-id", "status-run", "--json"],
    );
    assert_eq!(reconcile.status.code(), Some(1));
    let data: Value = serde_json::from_slice(&reconcile.stdout).unwrap();
    assert_eq!(data["data"]["snapshot_stale"], true);
    assert!(reconcile.stderr.is_empty());
}

#[test]
fn reconcile_reports_a_malformed_plan() {
    let temp = Temp::new();
    temp.seed();
    ok(
        &temp.0,
        &[
            "run",
            "init",
            "--run-id",
            "plan-report-run",
            "--objective",
            "Plan report",
            "--json",
        ],
    );
    fs::write(
        temp.0.join("docs/agents/runs/plan-report-run/plan.json"),
        "{not-json\n",
    )
    .unwrap();
    let status = ok(
        &temp.0,
        &["run", "status", "--run-id", "plan-report-run", "--json"],
    );
    assert_eq!(status["data"]["plan_present"], true);
    assert_eq!(status["data"]["plan_invalid"], true);
    let reconcile = run(
        &temp.0,
        &["run", "reconcile", "--run-id", "plan-report-run", "--json"],
    );
    assert_eq!(reconcile.status.code(), Some(1));
    let data: Value = serde_json::from_slice(&reconcile.stdout).unwrap();
    assert_eq!(data["data"]["plan_present"], true);
    assert_eq!(data["data"]["plan_invalid"], true);
    assert!(reconcile.stderr.is_empty());
}

#[cfg(target_os = "linux")]
#[test]
fn fingerprint_edge_cases_are_stable() {
    let temp = Temp::new();
    temp.seed();
    std::os::unix::fs::symlink("README.md", temp.0.join("link.md")).unwrap();
    fs::create_dir_all(temp.0.join("sub")).unwrap();
    fs::write(temp.0.join("sub/AGENTS.log"), "nested\n").unwrap();
    let name = std::ffi::OsString::from_vec(b"bad-\xff.txt".to_vec());
    fs::write(temp.0.join(&name), "bytes\n").unwrap();
    temp.git(&["add", "-A"]);
    temp.git(&["commit", "-qm", "edges"]);
    let listed = Command::new("git")
        .args(["ls-files", "-z"])
        .current_dir(&temp.0)
        .output()
        .unwrap();
    assert!(listed.status.success());
    for expected in [
        b"README.md".as_slice(),
        b"link.md".as_slice(),
        b"sub/AGENTS.log".as_slice(),
        b"bad-\xff.txt".as_slice(),
    ] {
        assert!(
            listed
                .stdout
                .split(|byte| *byte == 0)
                .any(|item| item == expected),
            "fixture inventory missing {:?}: {}",
            String::from_utf8_lossy(expected),
            String::from_utf8_lossy(&listed.stdout)
        );
    }
    let native = ok(&temp.0, &["run", "snapshot", "--json"]);
    assert_eq!(
        native["data"]["fingerprint"],
        "b197549036fc3f0f0454b1f22c387134d30bce96dd1ac109371c43eadc0ca954"
    );
    let expected_head = Command::new("git")
        .args(["rev-parse", "HEAD"])
        .current_dir(&temp.0)
        .output()
        .unwrap();
    assert_eq!(
        native["data"]["head"],
        String::from_utf8_lossy(&expected_head.stdout).trim()
    );
}

#[cfg(not(windows))]
#[test]
fn fingerprint_ascii_metacharacter_paths_are_stable() {
    let temp = Temp::new();
    temp.seed();
    // Every ASCII JSON metacharacter, DEL/control and valid non-ASCII name in
    // the recorded fixture must retain the canonical unevolved fingerprint.
    for name in [
        "a\"b.txt",
        "back\\slash.txt",
        "new\nline.txt",
        "tab\tchar.txt",
        "ctrl\u{01}.txt",
        "del\u{7f}.txt",
        "has space.txt",
        "café.txt",
        "日本.txt",
    ] {
        fs::write(temp.0.join(name), b"content\n").unwrap();
    }
    temp.git(&["add", "-A"]);
    temp.git(&["commit", "-qm", "metacharacter names"]);
    let native = ok(&temp.0, &["run", "snapshot", "--json"]);
    assert_eq!(
        native["data"]["fingerprint"],
        "22b827053b1b6ba64e93678518480c65c11a4f14382c62ebcef7d9019e487cc1"
    );
    let expected_head = Command::new("git")
        .args(["rev-parse", "HEAD"])
        .current_dir(&temp.0)
        .output()
        .unwrap();
    assert_eq!(
        native["data"]["head"],
        String::from_utf8_lossy(&expected_head.stdout).trim()
    );
}

#[test]
fn leading_global_json_before_run_subcommand() {
    let temp = Temp::new();
    temp.seed();
    let output = run(&temp.0, &["--json", "run", "snapshot"]);
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let value: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(value["schema_version"], 1);
    assert_eq!(value["command"], "run snapshot");
}

#[test]
fn corrupt_record_status_returns_error_without_panic() {
    let temp = Temp::new();
    temp.seed();
    ok(
        &temp.0,
        &[
            "run",
            "init",
            "--run-id",
            "corrupt-run",
            "--objective",
            "Corrupt",
            "--json",
        ],
    );
    let record = temp.0.join("docs/agents/runs/corrupt-run/run.json");
    fs::write(&record, "{}").unwrap();
    let output = run(
        &temp.0,
        &["run", "status", "--run-id", "corrupt-run", "--json"],
    );
    assert_eq!(output.status.code(), Some(1));
    let error: Value = serde_json::from_slice(&output.stderr).unwrap();
    assert_eq!(error["error"]["code"], "invalid_content");
}

#[test]
fn save_missing_run_returns_run_not_found_without_side_effects() {
    let temp = Temp::new();
    temp.seed();
    let candidate = temp.0.join("candidate.json");
    fs::write(&candidate, br#"{"schema_version":1}"#).unwrap();
    let output = run(
        &temp.0,
        &[
            "run",
            "save",
            "--run-id",
            "never-created",
            "--input",
            candidate.to_str().unwrap(),
            "--expect-version",
            "1",
            "--json",
        ],
    );
    assert_eq!(output.status.code(), Some(1));
    let error: Value = serde_json::from_slice(&output.stderr).unwrap();
    assert_eq!(error["error"]["code"], "run_not_found");
    let run_dir = temp.0.join("docs/agents/runs/never-created");
    assert!(
        !run_dir.exists(),
        "missing run must not create the run directory"
    );
    assert!(!run_dir.join(".run.lock").exists());
}

#[cfg(unix)]
#[test]
fn status_and_reconcile_refuse_unsafe_plan_files() {
    let temp = Temp::new();
    temp.seed();
    ok(
        &temp.0,
        &[
            "run",
            "init",
            "--run-id",
            "unsafe-plan-run",
            "--objective",
            "Unsafe plan",
            "--json",
        ],
    );
    let plan_path = temp.0.join("docs/agents/runs/unsafe-plan-run/plan.json");
    let outside = temp.0.join("plan-outside.json");
    fs::write(
        &outside,
        br#"{"schema_version":1,"run_id":"unsafe-plan-run","plan_version":1,"tasks":[]}"#,
    )
    .unwrap();
    let check = || {
        for command in [["run", "status"], ["run", "reconcile"]] {
            let output = run(
                &temp.0,
                &[
                    command[0],
                    command[1],
                    "--run-id",
                    "unsafe-plan-run",
                    "--json",
                ],
            );
            assert_eq!(output.status.code(), Some(1), "command {command:?}");
            let error: Value = serde_json::from_slice(&output.stderr).unwrap();
            assert_eq!(error["error"]["code"], "unsafe_path", "command {command:?}");
            assert!(
                output.stdout.is_empty(),
                "command {command:?} must not report through the plan link"
            );
        }
    };

    std::os::unix::fs::symlink(&outside, &plan_path).unwrap();
    check();
    fs::remove_file(&plan_path).unwrap();

    std::os::unix::fs::symlink(temp.0.join("missing-plan.json"), &plan_path).unwrap();
    check();
    fs::remove_file(&plan_path).unwrap();

    fs::hard_link(&outside, &plan_path).unwrap();
    check();
    fs::remove_file(&plan_path).unwrap();

    fs::create_dir(&plan_path).unwrap();
    check();
    fs::remove_dir(&plan_path).unwrap();
}

#[cfg(unix)]
#[test]
fn status_and_reconcile_refuse_unsafe_event_files() {
    let temp = Temp::new();
    temp.seed();
    ok(
        &temp.0,
        &[
            "run",
            "init",
            "--run-id",
            "unsafe-events-run",
            "--objective",
            "Unsafe events",
            "--json",
        ],
    );
    let events_path = temp
        .0
        .join("docs/agents/runs/unsafe-events-run/events.jsonl");
    let outside = temp.0.join("events-outside.jsonl");
    fs::write(
        &outside,
        b"{\"event_type\":\"dispatch_requested\",\"invocation_id\":\"i1\"}\n",
    )
    .unwrap();
    let check = || {
        for command in [["run", "status"], ["run", "reconcile"]] {
            let output = run(
                &temp.0,
                &[
                    command[0],
                    command[1],
                    "--run-id",
                    "unsafe-events-run",
                    "--json",
                ],
            );
            assert_eq!(output.status.code(), Some(1), "command {command:?}");
            let error: Value = serde_json::from_slice(&output.stderr).unwrap();
            assert_eq!(error["error"]["code"], "unsafe_path", "command {command:?}");
            assert!(
                output.stdout.is_empty(),
                "command {command:?} must not report through the events link"
            );
        }
    };

    std::os::unix::fs::symlink(&outside, &events_path).unwrap();
    check();
    fs::remove_file(&events_path).unwrap();

    std::os::unix::fs::symlink(temp.0.join("missing-events.jsonl"), &events_path).unwrap();
    check();
    fs::remove_file(&events_path).unwrap();

    fs::hard_link(&outside, &events_path).unwrap();
    check();
    fs::remove_file(&events_path).unwrap();

    fs::create_dir(&events_path).unwrap();
    check();
    fs::remove_dir(&events_path).unwrap();

    // A regular file still reports open invocations.
    fs::write(
        &events_path,
        b"{\"event_type\":\"dispatch_requested\",\"invocation_id\":\"i1\"}\n",
    )
    .unwrap();
    let status = ok(
        &temp.0,
        &["run", "status", "--run-id", "unsafe-events-run", "--json"],
    );
    assert_eq!(status["data"]["open_invocations"], 1);
}

#[test]
fn wrong_typed_record_status_returns_error_and_compat_value_is_not_blocked() {
    let temp = Temp::new();
    temp.seed();
    ok(
        &temp.0,
        &[
            "run",
            "init",
            "--run-id",
            "typed-run",
            "--objective",
            "Typed",
            "--json",
        ],
    );
    let record = temp.0.join("docs/agents/runs/typed-run/run.json");
    let mut value: Value = serde_json::from_slice(&fs::read(&record).unwrap()).unwrap();
    value["snapshot"] = Value::Number(42.into());
    fs::write(&record, serde_json::to_vec(&value).unwrap()).unwrap();
    let output = run(
        &temp.0,
        &["run", "status", "--run-id", "typed-run", "--json"],
    );
    assert_eq!(output.status.code(), Some(1));
    let error: Value = serde_json::from_slice(&output.stderr).unwrap();
    assert_eq!(error["error"]["code"], "invalid_content");

    // A non-leading `compat` value reaches its command instead of the old guard.
    let compat = run(&temp.0, &["show", "compat", "--json"]);
    assert!(!compat.status.success());
    let error: Value = serde_json::from_slice(&compat.stderr).unwrap();
    assert_eq!(error["error"]["code"], "project-not-found");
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
fn human_output_is_plain_text_for_run_commands() {
    let temp = Temp::new();
    temp.seed();

    let snapshot = run(&temp.0, &["run", "snapshot"]);
    assert!(snapshot.status.success());
    assert_plain(&snapshot, &["Snapshot:", "at HEAD"]);

    let init = run(
        &temp.0,
        &[
            "run",
            "init",
            "--run-id",
            "human-run",
            "--objective",
            "Human output",
        ],
    );
    assert!(init.status.success());
    assert_plain(
        &init,
        &[
            "Initialized run human-run",
            "record version 1",
            "state INTAKE",
        ],
    );

    let check = run(&temp.0, &["run", "check", "--run-id", "human-run"]);
    assert!(check.status.success());
    assert_plain(&check, &["Checked run human-run", "record version 1"]);

    let status = run(&temp.0, &["run", "status", "--run-id", "human-run"]);
    assert!(status.status.success());
    assert_plain(
        &status,
        &[
            "Run human-run: record version 1",
            "Snapshot: current",
            "Plan: absent",
            "Open invocations: 0",
        ],
    );

    let record_path = temp.0.join("docs/agents/runs/human-run/run.json");
    let mut record: Value = serde_json::from_slice(&fs::read(&record_path).unwrap()).unwrap();
    record["state"] = Value::String("CONTRACT".into());
    record["next_action"] = Value::String("Review the contract".into());
    let candidate = temp.0.join("docs/agents/runs/human-run/candidate.json");
    fs::write(&candidate, serde_json::to_vec_pretty(&record).unwrap()).unwrap();

    let saved = run(
        &temp.0,
        &[
            "run",
            "save",
            "--run-id",
            "human-run",
            "--input",
            candidate.to_str().unwrap(),
            "--expect-version",
            "1",
        ],
    );
    assert!(saved.status.success());
    assert_plain(
        &saved,
        &["Saved run human-run", "record version 2", "state CONTRACT"],
    );

    let reconcile_ok = run(&temp.0, &["run", "reconcile", "--run-id", "human-run"]);
    assert!(reconcile_ok.status.success());
    assert_plain(&reconcile_ok, &["Reconcile: consistent"]);

    fs::write(temp.0.join("README.md"), "changed\n").unwrap();
    let reconcile = run(&temp.0, &["run", "reconcile", "--run-id", "human-run"]);
    assert_eq!(reconcile.status.code(), Some(1));
    assert_plain(
        &reconcile,
        &["Snapshot: stale", "Reconcile: findings present"],
    );
}

#[test]
fn missing_run_id_is_a_usage_error() {
    let temp = Temp::new();
    temp.seed();
    for args in [
        &["run", "init", "--objective", "x"][..],
        &["run", "check"][..],
        &[
            "run",
            "save",
            "--input",
            "candidate.json",
            "--expect-version",
            "1",
        ][..],
        &["run", "status"][..],
        &["run", "reconcile"][..],
    ] {
        let output = run(&temp.0, args);
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert_eq!(output.status.code(), Some(2), "{args:?}: {stderr}");
        assert!(stderr.contains("usage_error"), "{args:?}: {stderr}");
        assert!(!stderr.contains("invalid_content"), "{args:?}: {stderr}");
    }
}

#[test]
fn archived_save_preserves_prearchive_change_gate_and_rejects_new_change_stamps() {
    let empty = Temp::new();
    empty.seed();
    ok(
        &empty.0,
        &[
            "run",
            "init",
            "--run-id",
            "empty-change-run",
            "--objective",
            "Empty change scope guard",
            "--json",
        ],
    );
    let record_path = empty.0.join("docs/agents/runs/empty-change-run/run.json");
    let scope = ok(&empty.0, &["run", "scope", "--json"]);
    assert_eq!(
        scope["data"]["change"],
        "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
    );
    let mut record: Value = serde_json::from_slice(&fs::read(&record_path).unwrap()).unwrap();
    record["gates"] = serde_json::json!([{
        "id": "spec-review",
        "kind": "spec-review",
        "required": true,
        "status": "passed",
        "snapshot": scope["data"]["change"],
        "evidence": "spec.txt",
        "reason": null,
        "basis": "change"
    }]);
    let candidate = empty
        .0
        .join("docs/agents/runs/empty-change-run/candidate.json");
    fs::write(&candidate, serde_json::to_vec_pretty(&record).unwrap()).unwrap();
    let save = |version: &str| {
        run(
            &empty.0,
            &[
                "run",
                "save",
                "--run-id",
                "empty-change-run",
                "--input",
                candidate.to_str().unwrap(),
                "--expect-version",
                version,
                "--json",
            ],
        )
    };
    let rejected = save("1");
    assert_eq!(rejected.status.code(), Some(1));
    let error: Value = serde_json::from_slice(&rejected.stderr).unwrap();
    assert_eq!(error["error"]["code"], "invalid_content");
    assert!(
        error["error"]["message"]
            .as_str()
            .unwrap()
            .contains("empty active change scope"),
        "{error}"
    );
    let stored: Value = serde_json::from_slice(&fs::read(&record_path).unwrap()).unwrap();
    assert_eq!(stored["record_version"], 1);

    record["gates"][0]["snapshot"] = Value::String("a".repeat(64));
    fs::write(&candidate, serde_json::to_vec_pretty(&record).unwrap()).unwrap();
    let fabricated = save("1");
    assert_eq!(fabricated.status.code(), Some(1));
    let error: Value = serde_json::from_slice(&fabricated.stderr).unwrap();
    assert_eq!(error["error"]["code"], "invalid_content");
    assert!(
        error["error"]["message"]
            .as_str()
            .unwrap()
            .contains("preserved unchanged after archive"),
        "{error}"
    );

    record["gates"] = serde_json::json!([{
        "id": "spec-review",
        "kind": "spec-review",
        "required": true,
        "status": "pending",
        "snapshot": null,
        "evidence": null,
        "reason": null,
        "basis": "change"
    }]);
    fs::write(&candidate, serde_json::to_vec_pretty(&record).unwrap()).unwrap();
    let pending = save("1");
    assert!(
        pending.status.success(),
        "{}",
        String::from_utf8_lossy(&pending.stderr)
    );

    let archived = Temp::new();
    archived.seed();
    let change = archived.0.join("pentapro/changes/demo/change.md");
    fs::create_dir_all(change.parent().unwrap()).unwrap();
    fs::write(&change, "Reviewed contract\n").unwrap();
    ok(
        &archived.0,
        &[
            "run",
            "init",
            "--run-id",
            "archived-run",
            "--objective",
            "Archive gate transition",
            "--json",
        ],
    );
    let record_path = archived.0.join("docs/agents/runs/archived-run/run.json");
    let scope = ok(&archived.0, &["run", "scope", "--json"]);
    let change_hash = scope["data"]["change"].as_str().unwrap().to_owned();
    assert_ne!(
        change_hash,
        "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
    );
    let mut record: Value = serde_json::from_slice(&fs::read(&record_path).unwrap()).unwrap();
    record["gates"] = serde_json::json!([{
        "id": "spec-review",
        "kind": "spec-review",
        "required": true,
        "status": "passed",
        "snapshot": change_hash,
        "evidence": "spec.txt",
        "reason": null,
        "basis": "change"
    }]);
    let candidate = archived
        .0
        .join("docs/agents/runs/archived-run/candidate.json");
    fs::write(&candidate, serde_json::to_vec_pretty(&record).unwrap()).unwrap();
    let saved = run(
        &archived.0,
        &[
            "run",
            "save",
            "--run-id",
            "archived-run",
            "--input",
            candidate.to_str().unwrap(),
            "--expect-version",
            "1",
            "--json",
        ],
    );
    assert!(
        saved.status.success(),
        "{}",
        String::from_utf8_lossy(&saved.stderr)
    );

    fs::create_dir_all(archived.0.join("pentapro/changes/archive")).unwrap();
    fs::rename(
        change.parent().unwrap(),
        archived.0.join("pentapro/changes/archive/2026-12-21_demo"),
    )
    .unwrap();
    let snapshot = ok(&archived.0, &["run", "snapshot", "--json"]);
    let mut record: Value = serde_json::from_slice(&fs::read(&record_path).unwrap()).unwrap();
    record["snapshot"] = snapshot["data"].clone();
    let preserved = record["gates"][0].clone();
    record["gates"] = serde_json::json!([
        preserved,
        {
            "id": "acceptance",
            "kind": "review",
            "required": true,
            "status": "passed",
            "snapshot": snapshot["data"]["fingerprint"],
            "evidence": "acceptance.txt",
            "reason": null,
            "basis": "all"
        }
    ]);
    fs::write(&candidate, serde_json::to_vec_pretty(&record).unwrap()).unwrap();
    let archived_save = run(
        &archived.0,
        &[
            "run",
            "save",
            "--run-id",
            "archived-run",
            "--input",
            candidate.to_str().unwrap(),
            "--expect-version",
            "2",
            "--json",
        ],
    );
    assert!(
        archived_save.status.success(),
        "{}",
        String::from_utf8_lossy(&archived_save.stderr)
    );
    let stored: Value = serde_json::from_slice(&fs::read(&record_path).unwrap()).unwrap();
    assert_eq!(stored["record_version"], 3);
    assert_eq!(stored["gates"][0]["snapshot"], change_hash.as_str());
    assert_eq!(
        stored["gates"][1]["snapshot"],
        snapshot["data"]["fingerprint"]
    );
    let checked = run(
        &archived.0,
        &["run", "check", "--run-id", "archived-run", "--json"],
    );
    assert!(
        checked.status.success(),
        "{}",
        String::from_utf8_lossy(&checked.stderr)
    );
    let status = ok(
        &archived.0,
        &["run", "status", "--run-id", "archived-run", "--json"],
    );
    assert_eq!(
        status["data"]["stale_required_gates"],
        serde_json::json!([])
    );
    let reconciled = run(
        &archived.0,
        &["run", "reconcile", "--run-id", "archived-run", "--json"],
    );
    assert!(
        reconciled.status.success(),
        "{}",
        String::from_utf8_lossy(&reconciled.stderr)
    );

    record = stored;
    record["gates"][0]["reason"] = Value::String("restamped after archive".into());
    fs::write(&candidate, serde_json::to_vec_pretty(&record).unwrap()).unwrap();
    let restamp = run(
        &archived.0,
        &[
            "run",
            "save",
            "--run-id",
            "archived-run",
            "--input",
            candidate.to_str().unwrap(),
            "--expect-version",
            "3",
            "--json",
        ],
    );
    assert_eq!(restamp.status.code(), Some(1));
    let error: Value = serde_json::from_slice(&restamp.stderr).unwrap();
    assert_eq!(error["error"]["code"], "invalid_content");
    assert!(
        error["error"]["message"]
            .as_str()
            .unwrap()
            .contains("preserved unchanged after archive"),
        "{error}"
    );
}
