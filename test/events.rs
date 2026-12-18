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
            "pentapro-events-{}-{}",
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
fn ok(dir: &Path, args: &[&str]) -> Value {
    let out = run(dir, args);
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    serde_json::from_slice(&out.stdout).unwrap()
}
fn init(temp: &Temp) -> String {
    let out = ok(
        &temp.0,
        &[
            "run",
            "init",
            "--run-id",
            "events-run",
            "--objective",
            "Events",
            "--json",
        ],
    );
    out["data"]["record"]["snapshot"]["fingerprint"]
        .as_str()
        .unwrap()
        .to_owned()
}
fn append(temp: &Temp, name: &str, event: Value) -> Output {
    let path = temp.0.join(name);
    fs::write(&path, serde_json::to_vec(&event).unwrap()).unwrap();
    run(
        &temp.0,
        &[
            "events",
            "append",
            "--run-id",
            "events-run",
            "--input",
            path.to_str().unwrap(),
            "--json",
        ],
    )
}
fn request(snapshot: &str) -> Value {
    json!({
        "schema_version": 1,
        "event_id": "e1",
        "invocation_id": "inv-1",
        "run_id": "events-run",
        "event_type": "dispatch_requested",
        "occurred_at": "2026-12-06T21:00:00+00:00",
        "role": "factory_spec",
        "task_id": "review",
        "attempt": 1,
        "reason": "review",
        "expected_outcome": "verdict",
        "input_snapshot": snapshot,
    })
}

#[test]
fn append_idempotent_conflict_and_summary() {
    let temp = Temp::new();
    temp.seed();
    let snapshot = init(&temp);
    let first = append(&temp, "request.json", request(&snapshot));
    assert!(
        first.status.success(),
        "{}",
        String::from_utf8_lossy(&first.stderr)
    );
    let duplicate = append(&temp, "request2.json", request(&snapshot));
    let value: Value = serde_json::from_slice(&duplicate.stdout).unwrap();
    assert_eq!(value["data"]["status"], "unchanged");

    let mut conflict = request(&snapshot);
    conflict["reason"] = Value::String("different".into());
    let conflicting = append(&temp, "conflict.json", conflict);
    assert!(!conflicting.status.success());
    let error: Value = serde_json::from_slice(&conflicting.stderr).unwrap();
    assert_eq!(error["error"]["code"], "events_conflict");

    let dispatched = json!({
        "schema_version": 1,
        "event_id": "e2",
        "invocation_id": "inv-1",
        "run_id": "events-run",
        "event_type": "dispatched",
        "occurred_at": "2026-12-06T21:00:01+00:00",
        "agent_id": "agent-1",
    });
    assert!(
        append(&temp, "dispatched.json", dispatched)
            .status
            .success()
    );
    let completed = json!({
        "schema_version": 1,
        "event_id": "e3",
        "invocation_id": "inv-1",
        "run_id": "events-run",
        "event_type": "completed",
        "occurred_at": "2026-12-06T21:00:02+00:00",
        "outcome": "Observed",
        "usage": {"input_tokens": 10, "output_tokens": 5, "cost_usd": null},
    });
    assert!(append(&temp, "completed.json", completed).status.success());
    let accepted = json!({
        "schema_version": 1,
        "event_id": "e4",
        "invocation_id": "inv-1",
        "run_id": "events-run",
        "event_type": "result_accepted",
        "occurred_at": "2026-12-06T21:00:03+00:00",
        "outcome": "accepted",
    });
    assert!(append(&temp, "accepted.json", accepted).status.success());

    let summary = ok(
        &temp.0,
        &["events", "summary", "--run-id", "events-run", "--json"],
    );
    assert_eq!(summary["data"]["invocation_count"], 1);
    assert_eq!(summary["data"]["open_count"], 0);
    assert_eq!(
        summary["data"]["invocations"][0]["status"],
        "result_accepted"
    );
    assert_eq!(
        summary["data"]["invocations"][0]["usage"]["input_tokens"],
        10
    );
}

#[test]
fn malformed_non_ascii_timestamp_returns_error_without_panic() {
    let temp = Temp::new();
    temp.seed();
    let snapshot = init(&temp);
    let mut event = request(&snapshot);
    event["occurred_at"] = Value::String("202é-12-06T21:00:00Z".into());
    let out = append(&temp, "bad-time.json", event);
    assert_eq!(out.status.code(), Some(1));
    let error: Value = serde_json::from_slice(&out.stderr).unwrap();
    assert_eq!(error["error"]["code"], "events_invalid");
    assert!(!String::from_utf8_lossy(&out.stderr).contains("panicked"));
    assert!(
        !temp
            .0
            .join("docs/agents/runs/events-run/events.jsonl")
            .exists()
    );
}

#[test]
fn rejects_invalid_transition_and_backward_time() {
    let temp = Temp::new();
    temp.seed();
    let snapshot = init(&temp);
    let mut incomplete = request(&snapshot);
    incomplete["event_type"] = Value::String("completed".into());
    incomplete["outcome"] = Value::String("too early".into());
    incomplete.as_object_mut().unwrap().remove("role");
    incomplete.as_object_mut().unwrap().remove("task_id");
    incomplete.as_object_mut().unwrap().remove("attempt");
    incomplete.as_object_mut().unwrap().remove("reason");
    incomplete
        .as_object_mut()
        .unwrap()
        .remove("expected_outcome");
    incomplete.as_object_mut().unwrap().remove("input_snapshot");
    let out = append(&temp, "early.json", incomplete);
    assert!(!out.status.success());

    assert!(
        append(&temp, "request.json", request(&snapshot))
            .status
            .success()
    );
    let dispatched = json!({
        "schema_version": 1,
        "event_id": "e2",
        "invocation_id": "inv-1",
        "run_id": "events-run",
        "event_type": "dispatched",
        "occurred_at": "2026-12-06T20:59:00+00:00",
        "agent_id": "agent-1",
    });
    let out = append(&temp, "backwards.json", dispatched);
    assert!(!out.status.success());
    let error: Value = serde_json::from_slice(&out.stderr).unwrap();
    assert_eq!(error["error"]["code"], "events_invalid");
}

#[test]
fn truncated_and_malformed_event_history_use_normative_codes() {
    let temp = Temp::new();
    temp.seed();
    let snapshot = init(&temp);
    assert!(
        append(&temp, "request.json", request(&snapshot))
            .status
            .success()
    );
    let events = temp.0.join("docs/agents/runs/events-run/events.jsonl");
    let valid = fs::read(&events).unwrap();
    assert!(valid.ends_with(b"\n"));

    fs::write(&events, &valid[..valid.len() - 1]).unwrap();
    let out = run(
        &temp.0,
        &["events", "summary", "--run-id", "events-run", "--json"],
    );
    assert_eq!(out.status.code(), Some(1));
    let error: Value = serde_json::from_slice(&out.stderr).unwrap();
    assert_eq!(error["error"]["code"], "events_truncated");

    let mut malformed = valid[..valid.len() - 1].to_vec();
    malformed.extend_from_slice(b"{}\n");
    fs::write(&events, malformed).unwrap();
    let out = run(
        &temp.0,
        &["events", "summary", "--run-id", "events-run", "--json"],
    );
    assert_eq!(out.status.code(), Some(1));
    let error: Value = serde_json::from_slice(&out.stderr).unwrap();
    assert_eq!(error["error"]["code"], "events_invalid");
}

#[test]
fn summary_usage_skips_explicit_null_like_python() {
    let temp = Temp::new();
    temp.seed();
    let snapshot = init(&temp);
    let events = [
        json!({
            "schema_version": 1,
            "event_id": "u1",
            "invocation_id": "usage-inv",
            "run_id": "events-run",
            "event_type": "dispatch_requested",
            "occurred_at": "2026-12-06T21:00:00+00:00",
            "role": "factory_implementer",
            "task_id": "usage",
            "attempt": 1,
            "reason": "usage",
            "expected_outcome": "usage",
            "input_snapshot": snapshot,
            "usage": {"input_tokens": 10},
        }),
        json!({
            "schema_version": 1,
            "event_id": "u2",
            "invocation_id": "usage-inv",
            "run_id": "events-run",
            "event_type": "dispatched",
            "occurred_at": "2026-12-06T21:00:01+00:00",
            "agent_id": "agent-1",
        }),
        json!({
            "schema_version": 1,
            "event_id": "u3",
            "invocation_id": "usage-inv",
            "run_id": "events-run",
            "event_type": "completed",
            "occurred_at": "2026-12-06T21:00:02+00:00",
            "outcome": "Observed",
            "usage": {"input_tokens": null, "output_tokens": 5},
        }),
        json!({
            "schema_version": 1,
            "event_id": "u4",
            "invocation_id": "usage-inv",
            "run_id": "events-run",
            "event_type": "result_accepted",
            "occurred_at": "2026-12-06T21:00:03+00:00",
            "outcome": "accepted",
            "usage": {"input_tokens": null},
        }),
    ];
    let helper =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("skills/software-factory/scripts/run_events.py");
    for (index, event) in events.iter().enumerate() {
        let input = temp.0.join(format!("usage-{index}.json"));
        fs::write(&input, serde_json::to_vec(event).unwrap()).unwrap();
        let python = Command::new("python3")
            .arg(&helper)
            .args([
                "append",
                "--project",
                temp.0.to_str().unwrap(),
                "--run-id",
                "events-run",
                "--input",
                input.to_str().unwrap(),
            ])
            .output()
            .unwrap();
        assert!(
            python.status.success(),
            "{}",
            String::from_utf8_lossy(&python.stderr)
        );
    }
    let native = ok(
        &temp.0,
        &["events", "summary", "--run-id", "events-run", "--json"],
    );
    let python = Command::new("python3")
        .arg(&helper)
        .args([
            "summary",
            "--project",
            temp.0.to_str().unwrap(),
            "--run-id",
            "events-run",
        ])
        .output()
        .unwrap();
    assert!(
        python.status.success(),
        "{}",
        String::from_utf8_lossy(&python.stderr)
    );
    let expected: Value = serde_json::from_slice(&python.stdout).unwrap();
    assert_eq!(native["data"], expected);
    assert_eq!(
        native["data"]["invocations"][0]["usage"]["input_tokens"],
        10
    );
    assert_eq!(
        native["data"]["invocations"][0]["usage"]["output_tokens"],
        5
    );
    assert_eq!(
        native["data"]["invocations"][0]["usage"]["cost_usd"],
        Value::Null
    );
}

#[test]
fn event_bytes_match_python_helper() {
    let temp = Temp::new();
    temp.seed();
    let snapshot = init(&temp);
    let event = request(&snapshot);
    let input = temp.0.join("event.json");
    fs::write(&input, serde_json::to_vec(&event).unwrap()).unwrap();
    let helper =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("skills/software-factory/scripts/run_events.py");
    let python = Command::new("python3")
        .arg(&helper)
        .args([
            "append",
            "--project",
            temp.0.to_str().unwrap(),
            "--run-id",
            "events-run",
            "--input",
            input.to_str().unwrap(),
        ])
        .output()
        .unwrap();
    assert!(
        python.status.success(),
        "{}",
        String::from_utf8_lossy(&python.stderr)
    );
    let events = temp.0.join("docs/agents/runs/events-run/events.jsonl");
    let expected = fs::read(&events).unwrap();
    fs::remove_file(&events).unwrap();
    assert!(append(&temp, "native.json", event).status.success());
    let actual = fs::read(&events).unwrap();
    assert_eq!(
        String::from_utf8_lossy(&actual),
        String::from_utf8_lossy(&expected)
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
    assert!(
        output.stderr.is_empty(),
        "unexpected stderr: {}",
        String::from_utf8_lossy(&output.stderr)
    );
}

#[test]
fn human_output_reports_append_and_summary() {
    let temp = Temp::new();
    temp.seed();
    let snapshot = init(&temp);
    let input = temp.0.join("request.json");
    fs::write(&input, serde_json::to_vec(&request(&snapshot)).unwrap()).unwrap();

    let appended = run(
        &temp.0,
        &[
            "events",
            "append",
            "--run-id",
            "events-run",
            "--input",
            input.to_str().unwrap(),
        ],
    );
    assert!(appended.status.success());
    assert_plain(&appended, &["Event e1 appended."]);

    let duplicate = run(
        &temp.0,
        &[
            "events",
            "append",
            "--run-id",
            "events-run",
            "--input",
            input.to_str().unwrap(),
        ],
    );
    assert!(duplicate.status.success());
    assert_plain(&duplicate, &["Event e1 already present; no change."]);

    let summary = run(&temp.0, &["events", "summary", "--run-id", "events-run"]);
    assert!(summary.status.success());
    assert_plain(
        &summary,
        &[
            "Run events-run: 1 invocation(s), 1 open, 0 retried",
            "Roles: factory_spec=1",
            "Outcomes: dispatch_requested=1",
            "inv-1: factory_spec dispatch_requested attempt 1 (open)",
        ],
    );
}

#[test]
fn float_usage_bytes_match_python_helper() {
    let temp = Temp::new();
    temp.seed();
    let snapshot = init(&temp);
    let raw = format!(
        r#"{{"schema_version":1,"event_id":"float-1","invocation_id":"float-inv","run_id":"events-run","event_type":"dispatch_requested","occurred_at":"2026-12-06T21:00:00+00:00","role":"factory_spec","task_id":"float-task","attempt":1,"reason":"float","expected_outcome":"float","input_snapshot":"{}","usage":{{"input_tokens":1,"cost_usd":1e2}}}}"#,
        snapshot
    );
    let input = temp.0.join("float.json");
    fs::write(&input, raw).unwrap();
    let helper =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("skills/software-factory/scripts/run_events.py");
    let python = Command::new("python3")
        .arg(&helper)
        .args([
            "append",
            "--project",
            temp.0.to_str().unwrap(),
            "--run-id",
            "events-run",
            "--input",
            input.to_str().unwrap(),
        ])
        .output()
        .unwrap();
    assert!(
        python.status.success(),
        "{}",
        String::from_utf8_lossy(&python.stderr)
    );
    let events = temp.0.join("docs/agents/runs/events-run/events.jsonl");
    let expected = fs::read(&events).unwrap();
    fs::remove_file(&events).unwrap();
    let native = run(
        &temp.0,
        &[
            "events",
            "append",
            "--run-id",
            "events-run",
            "--input",
            input.to_str().unwrap(),
            "--json",
        ],
    );
    assert!(
        native.status.success(),
        "{}",
        String::from_utf8_lossy(&native.stderr)
    );
    let actual = fs::read(&events).unwrap();
    assert_eq!(
        String::from_utf8_lossy(&actual),
        String::from_utf8_lossy(&expected)
    );
}
