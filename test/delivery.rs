use serde_json::{Value, json};
use std::fs;
use std::path::PathBuf;
use std::process::{Command, Output};
use std::sync::atomic::{AtomicU64, Ordering};

static NEXT: AtomicU64 = AtomicU64::new(0);

struct Temp(PathBuf);

impl Temp {
    fn new() -> Self {
        let root = std::env::temp_dir().join(format!(
            "pentapro-delivery-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(root.join("pentapro/changes/demo")).unwrap();
        fs::create_dir_all(root.join("docs/agents/runs/demo")).unwrap();
        fs::write(root.join("README.md"), "seed\n").unwrap();
        for name in [
            "change",
            "product",
            "project",
            "production",
            "proof",
            "process",
        ] {
            fs::write(
                root.join(format!("pentapro/changes/demo/{name}.md")),
                "# record\n",
            )
            .unwrap();
        }
        for args in [
            vec!["init", "-q", "-b", "main"],
            vec!["config", "user.email", "test@example.com"],
            vec!["config", "user.name", "Test"],
            vec!["add", "-A"],
            vec!["commit", "-qm", "seed"],
        ] {
            let output = Command::new("git")
                .args(&args)
                .current_dir(&root)
                .output()
                .unwrap();
            assert!(output.status.success(), "git {args:?}");
        }
        let run = json!({
            "schema_version": 1,
            "run_id": "demo",
            "state": "BUILD",
            "gates": [],
            "blockers": [],
            "repository": {"branch": "main"}
        });
        fs::write(
            root.join("docs/agents/runs/demo/run.json"),
            serde_json::to_string_pretty(&run).unwrap(),
        )
        .unwrap();
        Self(root)
    }

    fn path(&self, relative: &str) -> PathBuf {
        self.0.join(relative)
    }

    fn run(&self, args: &[&str]) -> Output {
        Command::new(env!("CARGO_BIN_EXE_pentapro"))
            .current_dir(&self.0)
            .env("OPENSPEC_TELEMETRY", "0")
            .env("OPENSPEC_NO_UPDATE_CHECK", "1")
            .env("OPENSPEC_NO_COMPLETIONS", "1")
            .args(args)
            .output()
            .unwrap()
    }

    fn data(&self, args: &[&str]) -> Value {
        let output = self.run(args);
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        serde_json::from_slice::<Value>(&output.stdout).unwrap()["data"].clone()
    }
}

impl Drop for Temp {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn record(id: &str) -> Value {
    json!({
        "schema_version": 1,
        "record_id": id,
        "run_id": "demo",
        "approval_id": "demo-approval-01",
        "operation_id": "push-demo",
        "kind": "push",
        "status": "confirmed",
        "expected_revision": "a".repeat(40),
        "observation": "observed",
        "occurred_at": "2026-12-08T12:00:00+00:00"
    })
}

#[test]
fn ledger_reports_operations_and_rejects_duplicate_ids() {
    let temp = Temp::new();
    fs::write(
        temp.path("docs/agents/runs/demo/delivery.jsonl"),
        format!("{}\n", serde_json::to_string(&record("push-01")).unwrap()),
    )
    .unwrap();
    let status = temp.data(&["--json", "closeout", "status", "--run-id", "demo"]);
    assert_eq!(status["delivery"][0]["operation_id"], "push-demo");
    assert_eq!(status["delivery"][0]["status"], "confirmed");

    fs::write(
        temp.path("docs/agents/runs/demo/delivery.jsonl"),
        format!(
            "{}\n{}\n",
            serde_json::to_string(&record("push-01")).unwrap(),
            serde_json::to_string(&record("push-01")).unwrap()
        ),
    )
    .unwrap();
    let status = temp.data(&["--json", "closeout", "status", "--run-id", "demo"]);
    let findings = status["findings"].as_array().unwrap();
    assert!(findings.iter().any(|finding| {
        finding
            .as_str()
            .unwrap_or("")
            .contains("Duplicate delivery record ID")
    }));
}

#[test]
fn delivery_verify_requires_an_active_approval() {
    let temp = Temp::new();
    let output = temp.run(&["delivery", "verify", "--run-id", "demo", "--project", "."]);
    assert_eq!(output.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&output.stderr).contains("approval_missing"));
}
