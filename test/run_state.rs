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

// ---- check-records (FSR-R1) tests ----

fn cr_change(temp: &Temp, name: &str, process: &str) {
    let dir = temp.0.join("pentapro/changes").join(name);
    fs::create_dir_all(&dir).unwrap();
    fs::write(dir.join("change.md"), "# Change\n").unwrap();
    fs::write(dir.join("process.md"), process).unwrap();
}

fn cr_init(temp: &Temp, run_id: &str, contract: &str) {
    ok(
        &temp.0,
        &[
            "run",
            "init",
            "--run-id",
            run_id,
            "--objective",
            "test",
            "--contract",
            contract,
            "--json",
        ],
    );
}

fn cr_record_path(temp: &Temp, run_id: &str) -> PathBuf {
    temp.0
        .join("docs/agents/runs")
        .join(run_id)
        .join("run.json")
}

fn cr_advance(rec: &mut Value) {
    let version = rec["record_version"].as_u64().unwrap() + 1;
    rec["record_version"] = json!(version);
    let state = rec["state"].as_str().unwrap().to_owned();
    let orchestrator = rec["orchestrator"].as_str().unwrap().to_owned();
    let fingerprint = rec["snapshot"]["fingerprint"].as_str().unwrap().to_owned();
    rec["history"].as_array_mut().unwrap().push(json!({
        "record_version": version,
        "state": state,
        "orchestrator": orchestrator,
        "snapshot": fingerprint,
    }));
}

fn cr_mutate(temp: &Temp, run_id: &str, state: &str, tasks: Value) {
    let path = cr_record_path(temp, run_id);
    let mut rec: Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
    rec["state"] = json!(state);
    rec["tasks"] = tasks;
    cr_advance(&mut rec);
    fs::write(&path, serde_json::to_vec_pretty(&rec).unwrap()).unwrap();
}

fn cr_task(id: &str, status: &str) -> Value {
    json!({"id": id, "owner": "o", "status": status, "evidence": if status == "done" { json!("ev") } else { Value::Null }})
}

fn cr_check(temp: &Temp, run_id: &str) -> Output {
    run(
        &temp.0,
        &["run", "check-records", "--run-id", run_id, "--json"],
    )
}

#[test]
fn check_records_active_consistent() {
    let temp = Temp::new();
    temp.seed();
    cr_change(
        &temp,
        "demo",
        "# PROCESS\n## Tasks\n- [x] T1 done\n- [ ] T2 pending\n- [ ] T3 running\n",
    );
    cr_init(&temp, "demo-run", "pentapro/changes/demo/change.md");
    cr_mutate(
        &temp,
        "demo-run",
        "BUILD",
        json!([
            cr_task("T1", "done"),
            cr_task("T2", "pending"),
            cr_task("T3", "running")
        ]),
    );
    let output = cr_check(&temp, "demo-run");
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let data = json(&output)["data"].clone();
    assert_eq!(data["scope"], json!("active"));
    assert_eq!(data["applicable"], json!(true));
    assert_eq!(data["change"], json!("pentapro/changes/demo"));
    assert_eq!(data["tasks_checked"], json!(3));
    assert_eq!(data["findings"], json!([]));
    assert_eq!(json(&output)["command"], json!("run check-records"));
}

#[test]
fn check_records_task_finding_codes() {
    let temp = Temp::new();
    temp.seed();
    cr_change(
        &temp,
        "demo",
        "# PROCESS\n## Tasks\n- [ ] T1 done-but-unchecked\n- [x] T2 pending-but-checked\n- [x] T3 duplicate-one\n- [x] T3 duplicate-two\n- [x] T4 conflict-one\n- [ ] T4 conflict-two\n",
    );
    cr_init(&temp, "demo-run", "pentapro/changes/demo/change.md");
    cr_mutate(
        &temp,
        "demo-run",
        "BUILD",
        json!([
            cr_task("T1", "done"),
            cr_task("T2", "pending"),
            cr_task("T3", "done"),
            cr_task("T4", "done"),
            cr_task("T5", "pending"),
        ]),
    );
    let output = cr_check(&temp, "demo-run");
    assert_eq!(output.status.code(), Some(1));
    let findings = json(&output)["data"]["findings"]
        .as_array()
        .unwrap()
        .clone();
    let codes: Vec<&str> = findings
        .iter()
        .map(|f| f["code"].as_str().unwrap())
        .collect();
    assert!(codes.contains(&"unchecked_done_task"), "{codes:?}");
    assert!(codes.contains(&"checked_unfinished_task"), "{codes:?}");
    assert!(codes.contains(&"duplicate_task_checkbox"), "{codes:?}");
    assert!(codes.contains(&"conflicting_task_checkbox"), "{codes:?}");
    assert!(codes.contains(&"missing_task_checkbox"), "{codes:?}");
}

#[test]
fn check_records_change_missing_precedes_task_findings() {
    let temp = Temp::new();
    temp.seed();
    cr_change(&temp, "demo", "- [ ] T1 done-but-unchecked\n");
    cr_init(&temp, "demo-run", "pentapro/changes/demo/change.md");
    cr_mutate(&temp, "demo-run", "BUILD", json!([cr_task("T1", "done")]));
    let path = cr_record_path(&temp, "demo-run");
    let mut rec: Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
    rec["contracts"] = json!([
        "pentapro/changes/demo/change.md",
        "pentapro/changes/gone/change.md"
    ]);
    cr_advance(&mut rec);
    fs::write(&path, serde_json::to_vec_pretty(&rec).unwrap()).unwrap();
    let output = cr_check(&temp, "demo-run");
    assert_eq!(output.status.code(), Some(1));
    let findings = json(&output)["data"]["findings"]
        .as_array()
        .unwrap()
        .clone();
    assert_eq!(findings[0]["code"], json!("change_missing"));
    assert_eq!(findings[1]["code"], json!("unchecked_done_task"));
}

#[test]
fn check_records_done_change_active() {
    let temp = Temp::new();
    temp.seed();
    cr_change(&temp, "demo", "# PROCESS\n## Tasks\n- [x] T1 done\n");
    cr_init(&temp, "demo-run", "pentapro/changes/demo/change.md");
    let path = cr_record_path(&temp, "demo-run");
    let mut rec: Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
    rec["state"] = json!("DONE");
    rec["tasks"] = json!([cr_task("T1", "done")]);
    rec["gates"] = json!([{"id": "accept", "kind": "review", "required": true, "status": "passed", "snapshot": "a".repeat(64), "evidence": "ev", "reason": null}]);
    rec["operations"] = json!([]);
    rec["blockers"] = json!([]);
    cr_advance(&mut rec);
    fs::write(&path, serde_json::to_vec_pretty(&rec).unwrap()).unwrap();
    let output = cr_check(&temp, "demo-run");
    assert_eq!(output.status.code(), Some(1));
    let findings = json(&output)["data"]["findings"]
        .as_array()
        .unwrap()
        .clone();
    assert_eq!(findings.len(), 1);
    assert_eq!(findings[0]["code"], json!("done_change_active"));
    assert_eq!(findings[0]["task"], Value::Null);
}

#[test]
fn check_records_scope_none_archived_missing() {
    // scope none: no change contract.
    let none = Temp::new();
    none.seed();
    cr_init(&none, "none-run", "README.md");
    cr_mutate(&none, "none-run", "BUILD", json!([]));
    let output = cr_check(&none, "none-run");
    assert!(output.status.success());
    let data = json(&output)["data"].clone();
    assert_eq!(data["scope"], json!("none"));
    assert_eq!(data["applicable"], json!(false));
    assert_eq!(data["change"], Value::Null);
    assert_eq!(data["tasks_checked"], json!(0));
    assert_eq!(data["findings"], json!([]));

    // pure archived: active-form reference resolves to a strict-date archive sibling.
    let archived = Temp::new();
    archived.seed();
    let archive_dir = archived.0.join("pentapro/changes/archive/2026-12-22_demo");
    fs::create_dir_all(&archive_dir).unwrap();
    fs::write(archive_dir.join("change.md"), "# Change\n").unwrap();
    fs::write(
        archive_dir.join("process.md"),
        "- [ ] T1 mismatched-prose-ignored\n",
    )
    .unwrap();
    cr_init(&archived, "arch-run", "pentapro/changes/demo/change.md");
    cr_mutate(
        &archived,
        "arch-run",
        "BUILD",
        json!([cr_task("T1", "done")]),
    );
    let output = cr_check(&archived, "arch-run");
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let data = json(&output)["data"].clone();
    assert_eq!(data["scope"], json!("archived"));
    assert_eq!(data["applicable"], json!(false));
    assert_eq!(
        data["change"],
        json!("pentapro/changes/archive/2026-12-22_demo")
    );
    assert_eq!(data["findings"], json!([]));

    // archived + missing: findings and exit 1.
    let mixed = Temp::new();
    mixed.seed();
    let archive_dir = mixed.0.join("pentapro/changes/archive/2026-12-22_demo");
    fs::create_dir_all(&archive_dir).unwrap();
    fs::write(archive_dir.join("change.md"), "# Change\n").unwrap();
    fs::write(archive_dir.join("process.md"), "- [x] T1\n").unwrap();
    cr_init(&mixed, "mixed-run", "pentapro/changes/demo/change.md");
    // add a second missing contract by rewriting the record contracts list.
    let path = cr_record_path(&mixed, "mixed-run");
    let mut rec: Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
    rec["contracts"] = json!([
        "pentapro/changes/demo/change.md",
        "pentapro/changes/gone/change.md"
    ]);
    cr_advance(&mut rec);
    fs::write(&path, serde_json::to_vec_pretty(&rec).unwrap()).unwrap();
    cr_mutate(&mixed, "mixed-run", "BUILD", json!([cr_task("T1", "done")]));
    let output = cr_check(&mixed, "mixed-run");
    assert_eq!(output.status.code(), Some(1));
    let data = json(&output)["data"].clone();
    assert_eq!(data["scope"], json!("archived"));
    let findings = data["findings"].as_array().unwrap().clone();
    assert_eq!(findings.len(), 1);
    assert_eq!(findings[0]["code"], json!("change_missing"));
    assert!(
        findings[0]["message"]
            .as_str()
            .unwrap()
            .contains("pentapro/changes/gone")
    );

    // missing-only.
    let missing = Temp::new();
    missing.seed();
    cr_init(&missing, "miss-run", "pentapro/changes/gone/change.md");
    cr_mutate(&missing, "miss-run", "BUILD", json!([]));
    let output = cr_check(&missing, "miss-run");
    assert_eq!(output.status.code(), Some(1));
    let data = json(&output)["data"].clone();
    assert_eq!(data["scope"], json!("missing"));
    assert_eq!(data["change"], Value::Null);
    let findings = data["findings"].as_array().unwrap().clone();
    assert_eq!(findings[0]["code"], json!("change_missing"));
}

#[test]
fn check_records_resolution_rules() {
    // explicit archive reference wins over an existing active directory.
    let temp = Temp::new();
    temp.seed();
    cr_change(&temp, "demo", "- [x] T1\n");
    let archive_dir = temp.0.join("pentapro/changes/archive/2026-12-22_demo");
    fs::create_dir_all(&archive_dir).unwrap();
    fs::write(archive_dir.join("change.md"), "# Change\n").unwrap();
    fs::write(archive_dir.join("process.md"), "- [x] T1\n").unwrap();
    cr_init(
        &temp,
        "r",
        "pentapro/changes/archive/2026-12-22_demo/change.md",
    );
    cr_mutate(&temp, "r", "BUILD", json!([cr_task("T1", "done")]));
    let output = cr_check(&temp, "r");
    assert!(output.status.success());
    assert_eq!(json(&output)["data"]["scope"], json!("archived"));

    // non-matching suffix collision does not resolve to an archive.
    let collide = Temp::new();
    collide.seed();
    let foo = collide.0.join("pentapro/changes/archive/foo_demo");
    fs::create_dir_all(&foo).unwrap();
    fs::write(foo.join("change.md"), "# Change\n").unwrap();
    cr_init(&collide, "c", "pentapro/changes/demo/change.md");
    cr_mutate(&collide, "c", "BUILD", json!([]));
    let output = cr_check(&collide, "c");
    assert_eq!(output.status.code(), Some(1));
    assert_eq!(json(&output)["data"]["scope"], json!("missing"));

    // ambiguous archive matches fail closed.
    let ambiguous = Temp::new();
    ambiguous.seed();
    for name in ["2026-12-21_demo", "2026-12-22_demo"] {
        let dir = ambiguous.0.join("pentapro/changes/archive").join(name);
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join("change.md"), "# Change\n").unwrap();
    }
    cr_init(&ambiguous, "a", "pentapro/changes/demo/change.md");
    cr_mutate(&ambiguous, "a", "BUILD", json!([]));
    let output = cr_check(&ambiguous, "a");
    assert_eq!(output.status.code(), Some(1));
    let error: Value = serde_json::from_slice(&output.stderr).unwrap();
    assert_eq!(error["error"]["code"], json!("invalid_content"));

    // multiple active changes fail closed.
    let multi = Temp::new();
    multi.seed();
    cr_change(&multi, "a", "- [x] T1\n");
    cr_change(&multi, "b", "- [x] T1\n");
    cr_init(&multi, "m", "pentapro/changes/a/change.md");
    let path = cr_record_path(&multi, "m");
    let mut rec: Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
    rec["contracts"] = json!([
        "pentapro/changes/a/change.md",
        "pentapro/changes/b/change.md"
    ]);
    cr_advance(&mut rec);
    fs::write(&path, serde_json::to_vec_pretty(&rec).unwrap()).unwrap();
    cr_mutate(&multi, "m", "BUILD", json!([]));
    let output = cr_check(&multi, "m");
    assert_eq!(output.status.code(), Some(1));
    let error: Value = serde_json::from_slice(&output.stderr).unwrap();
    assert_eq!(error["error"]["code"], json!("invalid_content"));

    // README.md, absolute and ./-prefixed references are ignored (scope none).
    let ignored = Temp::new();
    ignored.seed();
    cr_init(&ignored, "i", "pentapro/changes/archive/README.md");
    cr_mutate(&ignored, "i", "BUILD", json!([]));
    let path = cr_record_path(&ignored, "i");
    let mut rec: Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
    rec["contracts"] = json!([
        "pentapro/changes/archive/README.md",
        "/abs/pentapro/changes/demo/change.md",
        "./pentapro/changes/demo/change.md"
    ]);
    cr_advance(&mut rec);
    fs::write(&path, serde_json::to_vec_pretty(&rec).unwrap()).unwrap();
    let output = cr_check(&ignored, "i");
    assert!(output.status.success());
    assert_eq!(json(&output)["data"]["scope"], json!("none"));

    // malformed change references fail closed.
    for bad in [
        "pentapro/changes/../secret/change.md",
        "pentapro/changes/demo/",
        "pentapro/changes/demo",
        "pentapro/changes/",
    ] {
        let bad_temp = Temp::new();
        bad_temp.seed();
        cr_init(&bad_temp, "b", bad);
        cr_mutate(&bad_temp, "b", "BUILD", json!([]));
        let output = cr_check(&bad_temp, "b");
        assert_eq!(output.status.code(), Some(1), "ref {bad:?}");
        let error: Value = serde_json::from_slice(&output.stderr).unwrap();
        assert_eq!(
            error["error"]["code"],
            json!("invalid_content"),
            "ref {bad:?}"
        );
    }
}

#[test]
fn check_records_identity_and_cli() {
    // stored run_id mismatch.
    let temp = Temp::new();
    temp.seed();
    cr_change(&temp, "demo", "- [x] T1\n");
    cr_init(&temp, "demo-run", "pentapro/changes/demo/change.md");
    cr_mutate(&temp, "demo-run", "BUILD", json!([cr_task("T1", "done")]));
    let path = cr_record_path(&temp, "demo-run");
    let mut rec: Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
    rec["run_id"] = json!("other");
    cr_advance(&mut rec);
    fs::write(&path, serde_json::to_vec_pretty(&rec).unwrap()).unwrap();
    let output = cr_check(&temp, "demo-run");
    assert_eq!(output.status.code(), Some(1));
    let error: Value = serde_json::from_slice(&output.stderr).unwrap();
    assert_eq!(error["error"]["code"], json!("invalid_content"));

    // repository root mismatch.
    let root_temp = Temp::new();
    root_temp.seed();
    cr_change(&root_temp, "demo", "- [x] T1\n");
    cr_init(&root_temp, "r", "pentapro/changes/demo/change.md");
    cr_mutate(&root_temp, "r", "BUILD", json!([]));
    let path = cr_record_path(&root_temp, "r");
    let mut rec: Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
    rec["repository"]["root"] = json!("/tmp/definitely-not-the-project-root");
    cr_advance(&mut rec);
    fs::write(&path, serde_json::to_vec_pretty(&rec).unwrap()).unwrap();
    let output = cr_check(&root_temp, "r");
    assert_eq!(output.status.code(), Some(1));
    let error: Value = serde_json::from_slice(&output.stderr).unwrap();
    assert_eq!(error["error"]["code"], json!("run_root_mismatch"));

    // missing run.
    let missing = Temp::new();
    missing.seed();
    let output = run(
        &missing.0,
        &["run", "check-records", "--run-id", "nope", "--json"],
    );
    assert_eq!(output.status.code(), Some(1));
    let error: Value = serde_json::from_slice(&output.stderr).unwrap();
    assert_eq!(error["error"]["code"], json!("run_not_found"));

    // forbidden option is a parse-stage usage error with command "run".
    let forbidden = Temp::new();
    forbidden.seed();
    let output = run(
        &forbidden.0,
        &[
            "run",
            "check-records",
            "--run-id",
            "x",
            "--objective",
            "y",
            "--json",
        ],
    );
    assert_eq!(output.status.code(), Some(2));
    let error: Value = serde_json::from_slice(&output.stderr).unwrap();
    assert_eq!(error["command"], json!("run"));
    assert_eq!(error["error"]["code"], json!("usage_error"));

    // missing --run-id uses command "run check-records".
    let no_run = Temp::new();
    no_run.seed();
    let output = run(&no_run.0, &["run", "check-records", "--json"]);
    assert_eq!(output.status.code(), Some(2));
    let error: Value = serde_json::from_slice(&output.stderr).unwrap();
    assert_eq!(error["command"], json!("run check-records"));
    assert_eq!(error["error"]["code"], json!("usage_error"));

    // no file writes: run.json bytes unchanged after check-records.
    let stable = Temp::new();
    stable.seed();
    cr_change(&stable, "demo", "- [x] T1\n- [ ] T2\n");
    cr_init(&stable, "s", "pentapro/changes/demo/change.md");
    cr_mutate(
        &stable,
        "s",
        "BUILD",
        json!([cr_task("T1", "done"), cr_task("T2", "pending")]),
    );
    let path = cr_record_path(&stable, "s");
    let before = fs::read(&path).unwrap();
    let output = cr_check(&stable, "s");
    assert!(output.status.success());
    assert_eq!(fs::read(&path).unwrap(), before);
    assert!(!path.parent().unwrap().join(".run.lock").exists());
}

#[cfg(unix)]
#[test]
fn check_records_safety_unix() {
    // symlinked active change directory is refused.
    let symlinked = Temp::new();
    symlinked.seed();
    fs::create_dir_all(symlinked.0.join("pentapro/changes")).unwrap();
    let real = symlinked.0.join("outside-demo");
    fs::create_dir_all(&real).unwrap();
    fs::write(real.join("change.md"), "# Change\n").unwrap();
    fs::write(real.join("process.md"), "- [x] T1\n").unwrap();
    std::os::unix::fs::symlink(&real, symlinked.0.join("pentapro/changes/demo")).unwrap();
    cr_init(&symlinked, "s", "pentapro/changes/demo/change.md");
    cr_mutate(&symlinked, "s", "BUILD", json!([]));
    let output = cr_check(&symlinked, "s");
    assert_eq!(output.status.code(), Some(1));
    let error: Value = serde_json::from_slice(&output.stderr).unwrap();
    assert_eq!(error["error"]["code"], json!("unsafe_path"));

    // symlinked change.md file is refused (unsafe_path).
    let change_symlink = Temp::new();
    change_symlink.seed();
    cr_change(&change_symlink, "demo", "- [x] T1\n");
    let external_change = change_symlink.0.join("outside-change.md");
    fs::write(&external_change, "# Change\n").unwrap();
    let change_path = change_symlink.0.join("pentapro/changes/demo/change.md");
    fs::remove_file(&change_path).unwrap();
    std::os::unix::fs::symlink(&external_change, &change_path).unwrap();
    cr_init(&change_symlink, "cs", "pentapro/changes/demo/change.md");
    cr_mutate(&change_symlink, "cs", "BUILD", json!([]));
    let output = cr_check(&change_symlink, "cs");
    assert_eq!(output.status.code(), Some(1));
    let error: Value = serde_json::from_slice(&output.stderr).unwrap();
    assert_eq!(error["error"]["code"], json!("unsafe_path"));

    // symlinked process.md file is refused (unsafe_path).
    let process_symlink = Temp::new();
    process_symlink.seed();
    cr_change(&process_symlink, "demo", "- [x] T1\n");
    let external_process = process_symlink.0.join("outside-process.md");
    fs::write(&external_process, "- [x] T1\n").unwrap();
    let process_path = process_symlink.0.join("pentapro/changes/demo/process.md");
    fs::remove_file(&process_path).unwrap();
    std::os::unix::fs::symlink(&external_process, &process_path).unwrap();
    cr_init(&process_symlink, "ps", "pentapro/changes/demo/change.md");
    cr_mutate(&process_symlink, "ps", "BUILD", json!([]));
    let output = cr_check(&process_symlink, "ps");
    assert_eq!(output.status.code(), Some(1));
    let error: Value = serde_json::from_slice(&output.stderr).unwrap();
    assert_eq!(error["error"]["code"], json!("unsafe_path"));

    // hard-linked active process.md is refused (invalid_content).
    let hardlink = Temp::new();
    hardlink.seed();
    cr_change(&hardlink, "demo", "- [x] T1\n");
    let process = hardlink.0.join("pentapro/changes/demo/process.md");
    let link_target = hardlink.0.join("process-link.md");
    fs::write(&link_target, "- [x] T1\n").unwrap();
    fs::remove_file(&process).unwrap();
    fs::hard_link(&link_target, &process).unwrap();
    cr_init(&hardlink, "h", "pentapro/changes/demo/change.md");
    cr_mutate(&hardlink, "h", "BUILD", json!([]));
    let output = cr_check(&hardlink, "h");
    assert_eq!(output.status.code(), Some(1));
    let error: Value = serde_json::from_slice(&output.stderr).unwrap();
    assert_eq!(error["error"]["code"], json!("invalid_content"));

    // invalid UTF-8 process.md is refused.
    let invalid = Temp::new();
    invalid.seed();
    cr_change(&invalid, "demo", "- [x] T1\n");
    fs::write(
        invalid.0.join("pentapro/changes/demo/process.md"),
        [0xff, 0xfe, 0xfd],
    )
    .unwrap();
    cr_init(&invalid, "inv", "pentapro/changes/demo/change.md");
    cr_mutate(&invalid, "inv", "BUILD", json!([]));
    let output = cr_check(&invalid, "inv");
    assert_eq!(output.status.code(), Some(1));
    let error: Value = serde_json::from_slice(&output.stderr).unwrap();
    assert_eq!(error["error"]["code"], json!("invalid_content"));

    // missing process.md is refused.
    let missing = Temp::new();
    missing.seed();
    cr_change(&missing, "demo", "- [x] T1\n");
    fs::remove_file(missing.0.join("pentapro/changes/demo/process.md")).unwrap();
    cr_init(&missing, "m", "pentapro/changes/demo/change.md");
    cr_mutate(&missing, "m", "BUILD", json!([]));
    let output = cr_check(&missing, "m");
    assert_eq!(output.status.code(), Some(1));
    let error: Value = serde_json::from_slice(&output.stderr).unwrap();
    assert_eq!(error["error"]["code"], json!("invalid_content"));
}

#[test]
fn check_records_human_output_and_mixed_references() {
    let temp = Temp::new();
    temp.seed();
    cr_change(&temp, "demo", "# PROCESS\n## Tasks\n- [x] T1 done\n");
    cr_init(&temp, "r", "pentapro/changes/demo/change.md");
    cr_mutate(&temp, "r", "BUILD", json!([cr_task("T1", "done")]));
    let consistent = run(&temp.0, &["run", "check-records", "--run-id", "r"]);
    assert!(
        consistent.status.success(),
        "{}",
        String::from_utf8_lossy(&consistent.stderr)
    );
    let human = String::from_utf8_lossy(&consistent.stdout);
    assert!(
        human.contains(
            "Records consistent: run r (1 tasks match process.md in pentapro/changes/demo)"
        ),
        "{human}"
    );
    assert!(consistent.stderr.is_empty(), "{human}");

    cr_change(&temp, "demo", "# PROCESS\n## Tasks\n- [ ] T1 done\n");
    let failed = run(&temp.0, &["run", "check-records", "--run-id", "r"]);
    assert_eq!(failed.status.code(), Some(1));
    let human = String::from_utf8_lossy(&failed.stdout);
    assert!(
        human.contains("Records check failed for run r (1 finding(s)):"),
        "{human}"
    );
    assert!(human.contains("[unchecked_done_task]"), "{human}");
    assert!(failed.stderr.is_empty(), "{human}");

    // Active-form reference wins over an explicit archive reference for the same change.
    let mixed = Temp::new();
    mixed.seed();
    cr_change(&mixed, "demo", "- [x] T1\n");
    let archive_dir = mixed.0.join("pentapro/changes/archive/2026-12-22_demo");
    fs::create_dir_all(&archive_dir).unwrap();
    fs::write(archive_dir.join("change.md"), "# Change\n").unwrap();
    fs::write(archive_dir.join("process.md"), "- [ ] T1 ignored\n").unwrap();
    cr_init(&mixed, "m", "pentapro/changes/demo/change.md");
    let path = cr_record_path(&mixed, "m");
    let mut rec: Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
    rec["contracts"] = json!([
        "pentapro/changes/demo/change.md",
        "pentapro/changes/archive/2026-12-22_demo/change.md"
    ]);
    cr_advance(&mut rec);
    fs::write(&path, serde_json::to_vec_pretty(&rec).unwrap()).unwrap();
    cr_mutate(&mixed, "m", "BUILD", json!([cr_task("T1", "done")]));
    let output = cr_check(&mixed, "m");
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let data = json(&output)["data"].clone();
    assert_eq!(data["scope"], json!("active"));
    assert_eq!(data["applicable"], json!(true));
    assert_eq!(data["change"], json!("pentapro/changes/demo"));
    assert_eq!(data["tasks_checked"], json!(1));
    assert_eq!(data["findings"], json!([]));
}
