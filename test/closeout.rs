use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::fs;
use std::path::PathBuf;
use std::process::{Command, Output};
use std::sync::atomic::{AtomicU64, Ordering};

static NEXT: AtomicU64 = AtomicU64::new(0);

struct Temp {
    root: PathBuf,
}

impl Temp {
    fn new() -> Self {
        let root = std::env::temp_dir().join(format!(
            "pentapro-closeout-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(&root).unwrap();
        let temp = Self { root };
        temp.git(&["init", "-q", "-b", "main"]);
        temp.git(&["config", "user.email", "test@example.com"]);
        temp.git(&["config", "user.name", "Test"]);
        fs::create_dir_all(temp.root.join("pentapro/changes/demo")).unwrap();
        fs::create_dir_all(temp.root.join("pentapro/product")).unwrap();
        fs::create_dir_all(temp.root.join("docs/agents/runs/demo/inputs")).unwrap();
        fs::write(temp.root.join("README.md"), "seed\n").unwrap();
        fs::write(
            temp.root.join("pentapro/changes/demo/change.md"),
            "# change\n",
        )
        .unwrap();
        for name in ["product", "project", "production", "proof", "process"] {
            fs::write(
                temp.root.join(format!("pentapro/changes/demo/{name}.md")),
                format!("# {name}\n"),
            )
            .unwrap();
        }
        fs::write(
            temp.root.join("pentapro/product/features.md"),
            "ENG-017 base\n",
        )
        .unwrap();
        temp.git(&["add", "-A"]);
        temp.git(&["commit", "-qm", "seed"]);
        let run = json!({
            "schema_version": 1,
            "run_id": "demo",
            "record_version": 1,
            "objective": "closeout test",
            "contracts": ["pentapro/changes/demo/change.md"],
            "repository": {"root": temp.root.to_string_lossy(), "branch": "main", "base_commit": "0".repeat(40)},
            "orchestrator": "test",
            "state": "BUILD",
            "snapshot": {"fingerprint": "0".repeat(64), "head": "0".repeat(40)},
            "gates": [],
            "tasks": [],
            "operations": [],
            "blockers": [],
            "next_action": "test",
            "history": []
        });
        fs::write(
            temp.root.join("docs/agents/runs/demo/run.json"),
            serde_json::to_string_pretty(&run).unwrap(),
        )
        .unwrap();
        temp
    }

    fn git(&self, args: &[&str]) {
        let output = Command::new("git")
            .args(args)
            .current_dir(&self.root)
            .output()
            .unwrap();
        assert!(
            output.status.success(),
            "git {:?}: {}",
            args,
            String::from_utf8_lossy(&output.stderr)
        );
    }

    fn path(&self, relative: &str) -> PathBuf {
        self.root.join(relative)
    }

    fn write(&self, relative: &str, bytes: &[u8]) {
        let path = self.path(relative);
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).unwrap();
        }
        fs::write(path, bytes).unwrap();
    }

    fn write_json(&self, relative: &str, value: &Value) -> PathBuf {
        let path = self.path(relative);
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).unwrap();
        }
        fs::write(&path, serde_json::to_string(value).unwrap()).unwrap();
        path
    }

    fn run(&self, args: &[&str]) -> Output {
        self.run_env(args, &[])
    }

    fn run_env(&self, args: &[&str], envs: &[(&str, &str)]) -> Output {
        let mut command = Command::new(env!("CARGO_BIN_EXE_pentapro"));
        command
            .current_dir(&self.root)
            .env("OPENSPEC_TELEMETRY", "0")
            .env("OPENSPEC_NO_UPDATE_CHECK", "1")
            .env("OPENSPEC_NO_COMPLETIONS", "1")
            .args(args);
        for (key, value) in envs {
            command.env(key, value);
        }
        command.output().unwrap()
    }

    fn json(&self, args: &[&str]) -> Value {
        let mut full = vec!["--json"];
        full.extend_from_slice(args);
        let output = self.run(&full);
        assert!(
            output.status.success(),
            "{:?}: {}",
            args,
            String::from_utf8_lossy(&output.stderr)
        );
        serde_json::from_slice(&output.stdout).unwrap_or_else(|e| {
            panic!(
                "args {:?} stdout {:?} stderr {:?}: {e}",
                args,
                String::from_utf8_lossy(&output.stdout),
                String::from_utf8_lossy(&output.stderr)
            )
        })
    }

    fn data(&self, args: &[&str]) -> Value {
        self.json(args)["data"].clone()
    }

    fn error(&self, args: &[&str]) -> (i32, String) {
        let output = self.run(args);
        let stderr = String::from_utf8_lossy(&output.stderr).into_owned();
        let code = if stderr.starts_with('{') {
            serde_json::from_str::<Value>(&stderr).unwrap()["error"]["code"]
                .as_str()
                .unwrap()
                .to_owned()
        } else {
            stderr.split(':').next().unwrap_or("").trim().to_owned()
        };
        (output.status.code().unwrap_or(-1), code)
    }

    fn snapshot(&self) -> (String, String) {
        let data = self.data(&["--json", "run", "snapshot", "--project", "."]);
        (
            data["fingerprint"].as_str().unwrap().to_owned(),
            data["head"].as_str().unwrap().to_owned(),
        )
    }
}

impl Drop for Temp {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.root);
    }
}

fn sha(bytes: &[u8]) -> String {
    let digest = Sha256::digest(bytes);
    digest.iter().map(|byte| format!("{byte:02x}")).collect()
}

fn approval(
    temp: &Temp,
    id: &str,
    decision: &str,
    effects: &[&str],
    supersedes: Option<&str>,
) -> Value {
    let (fingerprint, head) = temp.snapshot();
    let mut value = json!({
        "schema_version": 1,
        "approval_id": id,
        "run_id": "demo",
        "change_id": "demo",
        "decision": decision,
        "authority": "test authority",
        "reviewed_snapshot": {"fingerprint": fingerprint, "head": head},
        "effects": effects,
        "paths": ["pentapro", "README.md"],
        "branch": "main",
        "remote": "origin",
        "ref": "refs/heads/main",
        "evidence": ["README.md"],
        "recorded_at": "2026-12-08T12:00:00+00:00"
    });
    if let Some(supersedes) = supersedes {
        value["supersedes"] = Value::String(supersedes.to_owned());
    }
    value
}

fn approve(temp: &Temp, id: &str, effects: &[&str]) {
    let value = approval(temp, id, "accepted", effects, None);
    let path = temp.write_json("docs/agents/runs/demo/inputs/approval.json", &value);
    temp.json(&[
        "change",
        "approve",
        "--run-id",
        "demo",
        "--input",
        path.to_str().unwrap(),
        "--project",
        ".",
    ]);
}

fn consolidation_plan(temp: &Temp, id: &str, staged: &str) -> PathBuf {
    let target = "pentapro/product/features.md";
    let base = fs::read(temp.path(target)).unwrap();
    let staged_path = format!("docs/agents/runs/demo/closeout/staged/{id}.md");
    temp.write(&staged_path, staged.as_bytes());
    let plan = json!({
        "schema_version": 1,
        "plan_id": id,
        "run_id": "demo",
        "change_id": "demo",
        "approval_id": "demo-approval-01",
        "files": [{
            "target": target,
            "operation": "modify",
            "base_sha256": sha(&base),
            "staged_path": staged_path,
            "final_sha256": sha(staged.as_bytes()),
            "id_pattern": "\\bENG-0(?:17|18)\\b|\\bI7-R\\d+\\b",
            "base_ids": ["ENG-017"],
            "final_ids": ["ENG-017", "I7-R1"],
            "removed_ids": []
        }]
    });
    temp.write_json(&format!("docs/agents/runs/demo/inputs/{id}.json"), &plan)
}

fn archive_plan(temp: &Temp, id: &str, disposition: &str, approval_id: &str) -> PathBuf {
    let change = "pentapro/changes/demo";
    let dest = "pentapro/changes/archive/2026-12-08_demo";
    let mut files = Vec::new();
    for entry in fs::read_dir(temp.path(change)).unwrap() {
        let entry = entry.unwrap();
        if !entry.path().is_file() {
            continue;
        }
        let name = entry.file_name().to_string_lossy().into_owned();
        let data = fs::read(entry.path()).unwrap();
        let target = format!("{dest}/{name}");
        let staged = format!("docs/agents/runs/demo/closeout/staged/archive/{name}");
        temp.write(&staged, &data);
        files.push(json!({
            "action": "move",
            "source": format!("{change}/{name}"),
            "target": target,
            "staged_path": staged,
            "source_sha256": sha(&data),
            "target_sha256": sha(&data)
        }));
    }
    let plan = json!({
        "schema_version": 1,
        "plan_id": id,
        "run_id": "demo",
        "change_id": "demo",
        "approval_id": approval_id,
        "date": "2026-12-08",
        "disposition": disposition,
        "files": files
    });
    temp.write_json(&format!("docs/agents/runs/demo/inputs/{id}.json"), &plan)
}

fn run_consolidation(temp: &Temp, id: &str, staged: &str) {
    let plan = consolidation_plan(temp, id, staged);
    temp.json(&[
        "change",
        "consolidate",
        "--run-id",
        "demo",
        "--input",
        plan.to_str().unwrap(),
        "--project",
        ".",
    ]);
}

fn run_archive(temp: &Temp, id: &str, disposition: &str, approval_id: &str) {
    let plan = archive_plan(temp, id, disposition, approval_id);
    temp.json(&[
        "change",
        "archive",
        "--run-id",
        "demo",
        "--input",
        plan.to_str().unwrap(),
        "--project",
        ".",
    ]);
}

#[test]
fn approval_is_explicit_immutable_and_reported() {
    let temp = Temp::new();
    approve(&temp, "demo-approval-01", &["consolidate"]);
    let status = temp.data(&["--json", "closeout", "status", "--run-id", "demo"]);
    assert_eq!(status["approval"]["approval_id"], "demo-approval-01");
    assert_eq!(status["approval"]["active"], true);
    assert_eq!(status["approval"]["stale"], false);

    let mut changed = approval(
        &temp,
        "demo-approval-01",
        "accepted",
        &["consolidate"],
        None,
    );
    changed["authority"] = Value::String("different".to_owned());
    let path = temp.write_json("docs/agents/runs/demo/inputs/conflict.json", &changed);
    let (code, error) = temp.error(&[
        "change",
        "approve",
        "--run-id",
        "demo",
        "--input",
        path.to_str().unwrap(),
        "--project",
        ".",
    ]);
    assert_eq!(code, 1);
    assert_eq!(error, "approval_conflict");
}

#[test]
fn missing_approval_and_stale_snapshot_fail_closed() {
    let temp = Temp::new();
    let plan = consolidation_plan(&temp, "demo-consol-01", "ENG-017 base\nI7-R1\n");
    let (code, error) = temp.error(&[
        "change",
        "consolidate",
        "--run-id",
        "demo",
        "--input",
        plan.to_str().unwrap(),
        "--project",
        ".",
    ]);
    assert_eq!(code, 1);
    assert_eq!(error, "approval_missing");

    approve(&temp, "demo-approval-01", &["consolidate"]);
    fs::write(temp.path("README.md"), "changed\n").unwrap();
    let (code, error) = temp.error(&[
        "change",
        "consolidate",
        "--run-id",
        "demo",
        "--input",
        plan.to_str().unwrap(),
        "--project",
        ".",
    ]);
    assert_eq!(code, 1);
    assert_eq!(error, "snapshot_stale");
    let status = temp.data(&["--json", "closeout", "status", "--run-id", "demo"]);
    assert_eq!(status["approval"]["stale"], true);
}

#[test]
fn consolidation_applies_and_rollback_restores_exact_bytes() {
    let temp = Temp::new();
    approve(&temp, "demo-approval-01", &["consolidate"]);
    let original = fs::read(temp.path("pentapro/product/features.md")).unwrap();
    run_consolidation(&temp, "demo-consol-01", "ENG-017 base\nI7-R1\n");
    assert_eq!(
        fs::read_to_string(temp.path("pentapro/product/features.md")).unwrap(),
        "ENG-017 base\nI7-R1\n"
    );
    temp.json(&[
        "closeout",
        "recover",
        "--run-id",
        "demo",
        "--transaction",
        "demo-consol-01",
        "--action",
        "rollback",
        "--project",
        ".",
    ]);
    assert_eq!(
        fs::read(temp.path("pentapro/product/features.md")).unwrap(),
        original
    );
    let status = temp.data(&["--json", "closeout", "status", "--run-id", "demo"]);
    assert_eq!(status["transactions"][0]["status"], "rolled_back");
}

#[test]
fn lost_identifier_fails_without_writing() {
    let temp = Temp::new();
    approve(&temp, "demo-approval-01", &["consolidate"]);
    let target = "pentapro/product/features.md";
    let base = fs::read(temp.path(target)).unwrap();
    let staged = "I7-R1 only\n";
    let staged_path = "docs/agents/runs/demo/closeout/staged/lost.md";
    temp.write(staged_path, staged.as_bytes());
    let plan = json!({
        "schema_version": 1,
        "plan_id": "demo-consol-lost",
        "run_id": "demo",
        "change_id": "demo",
        "approval_id": "demo-approval-01",
        "files": [{
            "target": target,
            "operation": "modify",
            "base_sha256": sha(&base),
            "staged_path": staged_path,
            "final_sha256": sha(staged.as_bytes()),
            "id_pattern": "\\bENG-0(?:17|18)\\b|\\bI7-R\\d+\\b",
            "base_ids": ["ENG-017"],
            "final_ids": ["I7-R1"],
            "removed_ids": []
        }]
    });
    let path = temp.write_json("docs/agents/runs/demo/inputs/lost.json", &plan);
    let (code, error) = temp.error(&[
        "change",
        "consolidate",
        "--run-id",
        "demo",
        "--input",
        path.to_str().unwrap(),
        "--project",
        ".",
    ]);
    assert_eq!(code, 1);
    assert_eq!(error, "id_lost");
    assert_eq!(fs::read(temp.path(target)).unwrap(), base);
}

#[test]
fn archive_moves_and_rollback_restores_sources() {
    let temp = Temp::new();
    approve(&temp, "demo-approval-01", &["consolidate", "archive"]);
    run_consolidation(&temp, "demo-consol-01", "ENG-017 base\nI7-R1\n");
    let original = fs::read(temp.path("pentapro/changes/demo/change.md")).unwrap();
    run_archive(&temp, "demo-archive-01", "completed", "demo-approval-01");
    assert!(!temp.path("pentapro/changes/demo").exists());
    assert!(
        temp.path("pentapro/changes/archive/2026-12-08_demo/change.md")
            .is_file()
    );
    temp.json(&[
        "closeout",
        "recover",
        "--run-id",
        "demo",
        "--transaction",
        "demo-archive-01",
        "--action",
        "rollback",
        "--project",
        ".",
    ]);
    assert_eq!(
        fs::read(temp.path("pentapro/changes/demo/change.md")).unwrap(),
        original
    );
    assert!(
        !temp
            .path("pentapro/changes/archive/2026-12-08_demo")
            .exists()
    );
}

#[test]
fn cancellation_is_terminal_and_archives_resolved() {
    let temp = Temp::new();
    approve(&temp, "demo-approval-01", &["archive"]);
    let (fingerprint, head) = temp.snapshot();
    let cancel = json!({
        "schema_version": 1,
        "approval_id": "demo-cancel-01",
        "run_id": "demo",
        "change_id": "demo",
        "decision": "cancelled",
        "supersedes": "demo-approval-01",
        "authority": "test authority",
        "reviewed_snapshot": {"fingerprint": fingerprint, "head": head},
        "effects": [],
        "paths": ["pentapro", "README.md"],
        "branch": "main",
        "remote": "origin",
        "ref": "refs/heads/main",
        "evidence": ["README.md"],
        "recorded_at": "2026-12-08T12:00:00+00:00",
        "cancellation": {
            "reason": "abandoned",
            "partial_effects": [],
            "recovery_decision": "no change",
            "resolution": "resolved"
        }
    });
    let path = temp.write_json("docs/agents/runs/demo/inputs/cancel.json", &cancel);
    temp.json(&[
        "change",
        "cancel",
        "--run-id",
        "demo",
        "--input",
        path.to_str().unwrap(),
        "--project",
        ".",
    ]);
    let mut again = approval(
        &temp,
        "demo-approval-02",
        "accepted",
        &["archive"],
        Some("demo-cancel-01"),
    );
    again["reviewed_snapshot"] = json!({"fingerprint": fingerprint, "head": head});
    let path = temp.write_json("docs/agents/runs/demo/inputs/again.json", &again);
    let (code, error) = temp.error(&[
        "change",
        "approve",
        "--run-id",
        "demo",
        "--input",
        path.to_str().unwrap(),
        "--project",
        ".",
    ]);
    assert_eq!(code, 1);
    assert_eq!(error, "approval_conflict");

    run_archive(&temp, "demo-archive-01", "cancelled", "demo-cancel-01");
    assert!(
        temp.path("pentapro/changes/archive/2026-12-08_demo/change.md")
            .is_file()
    );
}

#[test]
fn delivery_requires_a_matching_remote_observation() {
    let temp = Temp::new();
    approve(
        &temp,
        "demo-approval-01",
        &["consolidate", "archive", "commit", "push"],
    );
    run_consolidation(&temp, "demo-consol-01", "ENG-017 base\nI7-R1\n");
    run_archive(&temp, "demo-archive-01", "completed", "demo-approval-01");
    let plan = temp.data(&["--json", "delivery", "plan", "--run-id", "demo"]);
    assert_eq!(plan["effects"][0], "consolidate");

    let revision = "a".repeat(40);
    let commit = json!({
        "schema_version": 1,
        "record_id": "demo-commit-01",
        "run_id": "demo",
        "approval_id": "demo-approval-01",
        "operation_id": "commit-demo",
        "kind": "commit",
        "status": "confirmed",
        "expected_revision": revision,
        "observation": "commit created",
        "occurred_at": "2026-12-08T12:01:00+00:00"
    });
    let path = temp.write_json("docs/agents/runs/demo/inputs/commit.json", &commit);
    temp.json(&[
        "delivery",
        "record",
        "--run-id",
        "demo",
        "--input",
        path.to_str().unwrap(),
        "--project",
        ".",
    ]);

    let bad_push = json!({
        "schema_version": 1,
        "record_id": "demo-push-bad",
        "run_id": "demo",
        "approval_id": "demo-approval-01",
        "operation_id": "push-demo",
        "kind": "push",
        "status": "confirmed",
        "expected_revision": revision,
        "remote_observation": {
            "remote": "upstream",
            "ref": "refs/heads/main",
            "revision": revision,
            "observed_at": "2026-12-08T12:02:00+00:00"
        },
        "observation": "ls-remote",
        "occurred_at": "2026-12-08T12:02:00+00:00"
    });
    let path = temp.write_json("docs/agents/runs/demo/inputs/push-bad.json", &bad_push);
    let (code, error) = temp.error(&[
        "delivery",
        "record",
        "--run-id",
        "demo",
        "--input",
        path.to_str().unwrap(),
        "--project",
        ".",
    ]);
    assert_eq!(code, 1);
    assert_eq!(error, "remote_unverified");

    let missing_push = json!({
        "schema_version": 1,
        "record_id": "demo-push-missing",
        "run_id": "demo",
        "approval_id": "demo-approval-01",
        "operation_id": "push-missing",
        "kind": "push",
        "status": "confirmed",
        "expected_revision": revision,
        "observation": "ls-remote",
        "occurred_at": "2026-12-08T12:02:00+00:00"
    });
    let path = temp.write_json(
        "docs/agents/runs/demo/inputs/push-missing.json",
        &missing_push,
    );
    let (code, error) = temp.error(&[
        "delivery",
        "record",
        "--run-id",
        "demo",
        "--input",
        path.to_str().unwrap(),
        "--project",
        ".",
    ]);
    assert_eq!(code, 1);
    assert_eq!(error, "remote_unverified");

    let push = json!({
        "schema_version": 1,
        "record_id": "demo-push-01",
        "run_id": "demo",
        "approval_id": "demo-approval-01",
        "operation_id": "push-demo",
        "kind": "push",
        "status": "confirmed",
        "expected_revision": revision,
        "remote_observation": {
            "remote": "origin",
            "ref": "refs/heads/main",
            "revision": revision,
            "observed_at": "2026-12-08T12:02:00+00:00"
        },
        "observation": "ls-remote",
        "occurred_at": "2026-12-08T12:02:00+00:00"
    });
    let path = temp.write_json("docs/agents/runs/demo/inputs/push.json", &push);
    temp.json(&[
        "delivery",
        "record",
        "--run-id",
        "demo",
        "--input",
        path.to_str().unwrap(),
        "--project",
        ".",
    ]);
    let verify = temp.data(&["--json", "delivery", "verify", "--run-id", "demo"]);
    assert_eq!(verify["verified"], true);
    assert_eq!(verify["commit"], revision);
    assert_eq!(verify["push"], revision);

    let tampered_ci = json!({
        "schema_version": 1,
        "record_id": "demo-ci-01",
        "run_id": "demo",
        "approval_id": "demo-approval-01",
        "operation_id": "ci-demo",
        "kind": "ci",
        "status": "confirmed",
        "expected_revision": revision,
        "ci_observation": {
            "workflow": "ci",
            "workflow_run_id": "run-1",
            "conclusion": "success",
            "revision": "c".repeat(40)
        },
        "observation": "ci result",
        "occurred_at": "2026-12-08T12:03:00+00:00"
    });
    let ledger = temp.path("docs/agents/runs/demo/delivery.jsonl");
    let mut content = fs::read_to_string(&ledger).unwrap();
    content.push_str(&serde_json::to_string(&tampered_ci).unwrap());
    content.push('\n');
    fs::write(&ledger, content).unwrap();
    let (code, error) = temp.error(&["delivery", "verify", "--run-id", "demo", "--project", "."]);
    assert_eq!(code, 1);
    assert_eq!(error, "delivery_incomplete");
}

#[test]
fn usage_errors_exit_two_and_json_errors_use_stderr() {
    let temp = Temp::new();
    let output = temp.run(&["change", "unknown", "--run-id", "demo"]);
    assert_eq!(output.status.code(), Some(2));
    assert!(output.stdout.is_empty());

    let output = temp.run(&["change", "approve", "--project", "."]);
    assert_eq!(output.status.code(), Some(2));

    let output = temp.run(&["change", "approve", "--run-id", "demo", "--project", "."]);
    assert_eq!(output.status.code(), Some(2));
    let output = temp.run(&["closeout", "recover", "--run-id", "demo", "--project", "."]);
    assert_eq!(output.status.code(), Some(2));
    let output = temp.run(&[
        "closeout",
        "recover",
        "--run-id",
        "demo",
        "--transaction",
        "demo-consol-01",
        "--action",
        "invalid",
        "--project",
        ".",
    ]);
    assert_eq!(output.status.code(), Some(2));

    let output = temp.run(&[
        "--json",
        "change",
        "approve",
        "--run-id",
        "demo",
        "--project",
        ".",
    ]);
    assert_eq!(output.status.code(), Some(2));
    assert!(output.stdout.is_empty());
    let error: Value = serde_json::from_slice(&output.stderr).unwrap();
    assert_eq!(error["error"]["code"], "usage_error");

    let plan = consolidation_plan(&temp, "demo-consol-01", "ENG-017 base\nI7-R1\n");
    let output = temp.run(&[
        "--json",
        "change",
        "consolidate",
        "--run-id",
        "demo",
        "--input",
        plan.to_str().unwrap(),
        "--project",
        ".",
    ]);
    assert_eq!(output.status.code(), Some(1));
    assert!(output.stdout.is_empty());
    let error: Value = serde_json::from_slice(&output.stderr).unwrap();
    assert_eq!(error["error"]["code"], "approval_missing");
}

#[test]
fn identical_retry_is_idempotent_and_changed_plan_conflicts() {
    let temp = Temp::new();
    approve(&temp, "demo-approval-01", &["consolidate"]);
    let plan = consolidation_plan(&temp, "demo-consol-01", "ENG-017 base\nI7-R1\n");
    let args = [
        "change",
        "consolidate",
        "--run-id",
        "demo",
        "--input",
        plan.to_str().unwrap(),
        "--project",
        ".",
    ];
    let first = temp.data(&args);
    assert_eq!(first["transaction_id"], "demo-consol-01");
    assert_eq!(first["status"], "complete");
    let retry = temp.data(&args);
    assert_eq!(retry["transaction_id"], "demo-consol-01");
    assert_eq!(retry["status"], "complete");

    let changed = consolidation_plan(&temp, "demo-consol-01", "ENG-017 base\nI7-R2\n");
    let (code, error) = temp.error(&[
        "change",
        "consolidate",
        "--run-id",
        "demo",
        "--input",
        changed.to_str().unwrap(),
        "--project",
        ".",
    ]);
    assert_eq!(code, 1);
    assert_eq!(error, "plan_conflict");
}

fn cancel_value(temp: &Temp, id: &str, supersedes: &str, resolution: &str) -> Value {
    let (fingerprint, head) = temp.snapshot();
    json!({
        "schema_version": 1,
        "approval_id": id,
        "run_id": "demo",
        "change_id": "demo",
        "decision": "cancelled",
        "supersedes": supersedes,
        "authority": "test authority",
        "reviewed_snapshot": {"fingerprint": fingerprint, "head": head},
        "effects": [],
        "paths": ["pentapro", "README.md"],
        "branch": "main",
        "remote": "origin",
        "ref": "refs/heads/main",
        "evidence": ["README.md"],
        "recorded_at": "2026-12-08T12:00:00+00:00",
        "cancellation": {
            "reason": "abandoned",
            "partial_effects": [],
            "recovery_decision": "no change",
            "resolution": resolution
        }
    })
}

#[test]
fn pending_cancellation_blocks_archive() {
    let temp = Temp::new();
    approve(&temp, "demo-approval-01", &["archive"]);
    let cancel = cancel_value(&temp, "demo-cancel-01", "demo-approval-01", "pending");
    let path = temp.write_json("docs/agents/runs/demo/inputs/cancel.json", &cancel);
    temp.json(&[
        "change",
        "cancel",
        "--run-id",
        "demo",
        "--input",
        path.to_str().unwrap(),
        "--project",
        ".",
    ]);
    let plan = archive_plan(&temp, "demo-archive-01", "cancelled", "demo-cancel-01");
    let (code, error) = temp.error(&[
        "change",
        "archive",
        "--run-id",
        "demo",
        "--input",
        plan.to_str().unwrap(),
        "--project",
        ".",
    ]);
    assert_eq!(code, 1);
    assert_eq!(error, "delivery_incomplete");
    assert!(temp.path("pentapro/changes/demo/change.md").is_file());
}

#[test]
fn archive_update_repairs_an_incoming_link() {
    let temp = Temp::new();
    fs::create_dir_all(temp.path("pentapro/process")).unwrap();
    let base = "# Index\nI7-R1\n[change](../changes/demo/change.md)\n";
    temp.write("pentapro/process/index.md", base.as_bytes());
    temp.git(&["add", "-A"]);
    temp.git(&["commit", "-qm", "index"]);
    approve(&temp, "demo-approval-01", &["consolidate", "archive"]);
    run_consolidation(&temp, "demo-consol-01", "ENG-017 base\nI7-R1\n");

    let staged = "# Index\nI7-R1\n[change](../changes/archive/2026-12-08_demo/change.md)\n";
    let staged_path = "docs/agents/runs/demo/closeout/staged/archive/index.md";
    temp.write(staged_path, staged.as_bytes());
    let plan_path = archive_plan(&temp, "demo-archive-01", "completed", "demo-approval-01");
    let mut plan: Value = serde_json::from_str(&fs::read_to_string(plan_path).unwrap()).unwrap();
    let files = plan["files"].as_array_mut().unwrap();
    files.push(json!({
        "action": "update",
        "target": "pentapro/process/index.md",
        "staged_path": staged_path,
        "base_sha256": sha(base.as_bytes()),
        "final_sha256": sha(staged.as_bytes()),
        "id_pattern": "\\bI7-[A-Z0-9-]+\\b",
        "base_ids": ["I7-R1"],
        "final_ids": ["I7-R1"],
        "removed_ids": []
    }));
    let path = temp.write_json("docs/agents/runs/demo/inputs/archive-update.json", &plan);
    temp.json(&[
        "change",
        "archive",
        "--run-id",
        "demo",
        "--input",
        path.to_str().unwrap(),
        "--project",
        ".",
    ]);
    assert_eq!(
        fs::read_to_string(temp.path("pentapro/process/index.md")).unwrap(),
        staged
    );
    assert!(
        temp.path("pentapro/changes/archive/2026-12-08_demo/change.md")
            .is_file()
    );
}

#[test]
fn non_success_ci_fails_verification() {
    let temp = Temp::new();
    approve(
        &temp,
        "demo-approval-01",
        &["consolidate", "archive", "commit", "push"],
    );
    run_consolidation(&temp, "demo-consol-01", "ENG-017 base\nI7-R1\n");
    run_archive(&temp, "demo-archive-01", "completed", "demo-approval-01");
    let revision = "b".repeat(40);
    for (name, kind) in [("commit", "commit"), ("push", "push"), ("ci", "ci")] {
        let mut record = json!({
            "schema_version": 1,
            "record_id": format!("demo-{name}-01"),
            "run_id": "demo",
            "approval_id": "demo-approval-01",
            "operation_id": format!("{name}-demo"),
            "kind": kind,
            "status": "confirmed",
            "expected_revision": revision,
            "observation": "observed",
            "occurred_at": "2026-12-08T12:01:00+00:00"
        });
        if kind == "push" {
            record["remote_observation"] = json!({
                "remote": "origin",
                "ref": "refs/heads/main",
                "revision": revision,
                "observed_at": "2026-12-08T12:02:00+00:00"
            });
        }
        if kind == "ci" {
            record["ci_observation"] = json!({
                "workflow": "ci",
                "workflow_run_id": "run-1",
                "conclusion": "failure",
                "revision": revision
            });
        }
        let path = temp.write_json(
            &format!("docs/agents/runs/demo/inputs/{name}.json"),
            &record,
        );
        temp.json(&[
            "delivery",
            "record",
            "--run-id",
            "demo",
            "--input",
            path.to_str().unwrap(),
            "--project",
            ".",
        ]);
    }
    let (code, error) = temp.error(&["delivery", "verify", "--run-id", "demo", "--project", "."]);
    assert_eq!(code, 1);
    assert_eq!(error, "delivery_incomplete");
}

#[test]
fn path_escape_is_rejected() {
    let temp = Temp::new();
    approve(&temp, "demo-approval-01", &["consolidate"]);
    let staged = "I7-R1\n";
    temp.write(
        "docs/agents/runs/demo/closeout/staged/escape.md",
        staged.as_bytes(),
    );
    let plan = json!({
        "schema_version": 1,
        "plan_id": "demo-escape",
        "run_id": "demo",
        "change_id": "demo",
        "approval_id": "demo-approval-01",
        "files": [{
            "target": "../escape.md",
            "operation": "add",
            "staged_path": "docs/agents/runs/demo/closeout/staged/escape.md",
            "final_sha256": sha(staged.as_bytes()),
            "id_pattern": "\\bI7-R\\d+\\b",
            "base_ids": [],
            "final_ids": ["I7-R1"],
            "removed_ids": []
        }]
    });
    let path = temp.write_json("docs/agents/runs/demo/inputs/escape.json", &plan);
    let (code, error) = temp.error(&[
        "change",
        "consolidate",
        "--run-id",
        "demo",
        "--input",
        path.to_str().unwrap(),
        "--project",
        ".",
    ]);
    assert_eq!(code, 1);
    assert_eq!(error, "unsafe_path");
    assert!(!temp.root.parent().unwrap().join("escape.md").exists());
}

#[test]
fn delivery_plan_requires_passed_gates_and_reconcile_exits_one() {
    let temp = Temp::new();
    approve(
        &temp,
        "demo-approval-01",
        &["consolidate", "archive", "commit", "push"],
    );
    run_consolidation(&temp, "demo-consol-01", "ENG-017 base\nI7-R1\n");
    run_archive(&temp, "demo-archive-01", "completed", "demo-approval-01");
    let mut run: Value = serde_json::from_str(
        &fs::read_to_string(temp.path("docs/agents/runs/demo/run.json")).unwrap(),
    )
    .unwrap();
    run["gates"] = json!([{
        "id": "review-i7",
        "kind": "review",
        "required": true,
        "status": "pending",
        "snapshot": null,
        "evidence": null,
        "reason": null,
        "basis": "source"
    }]);
    fs::write(
        temp.path("docs/agents/runs/demo/run.json"),
        serde_json::to_string_pretty(&run).unwrap(),
    )
    .unwrap();
    let (code, error) = temp.error(&["delivery", "plan", "--run-id", "demo", "--project", "."]);
    assert_eq!(code, 1);
    assert_eq!(error, "delivery_incomplete");

    let status = temp.run(&["closeout", "status", "--run-id", "demo", "--project", "."]);
    assert_eq!(status.status.code(), Some(0));
    let reconcile = temp.run(&[
        "closeout",
        "reconcile",
        "--run-id",
        "demo",
        "--project",
        ".",
    ]);
    assert_eq!(reconcile.status.code(), Some(1));
}

#[test]
fn mutations_respect_the_shared_run_lock() {
    let temp = Temp::new();
    let value = approval(
        &temp,
        "demo-approval-01",
        "accepted",
        &["consolidate"],
        None,
    );
    let path = temp.write_json("docs/agents/runs/demo/inputs/approval.json", &value);
    fs::write(temp.path("docs/agents/runs/demo/.run.lock"), "").unwrap();
    let (code, error) = temp.error(&[
        "change",
        "approve",
        "--run-id",
        "demo",
        "--input",
        path.to_str().unwrap(),
        "--project",
        ".",
    ]);
    assert_eq!(code, 1);
    assert_eq!(error, "run_locked");
    assert!(temp.path("docs/agents/runs/demo/.run.lock").is_file());
}

fn consolidation_plan_with(
    temp: &Temp,
    id: &str,
    approval_id: &str,
    staged: &str,
    base_ids: &[&str],
    final_ids: &[&str],
) -> PathBuf {
    let target = "pentapro/product/features.md";
    let base = fs::read(temp.path(target)).unwrap();
    let staged_path = format!("docs/agents/runs/demo/closeout/staged/{id}.md");
    temp.write(&staged_path, staged.as_bytes());
    let plan = json!({
        "schema_version": 1,
        "plan_id": id,
        "run_id": "demo",
        "change_id": "demo",
        "approval_id": approval_id,
        "files": [{
            "target": target,
            "operation": "modify",
            "base_sha256": sha(&base),
            "staged_path": staged_path,
            "final_sha256": sha(staged.as_bytes()),
            "id_pattern": "\\bENG-0(?:17|18)\\b|\\bI7-R\\d+\\b",
            "base_ids": base_ids,
            "final_ids": final_ids,
            "removed_ids": []
        }]
    });
    temp.write_json(&format!("docs/agents/runs/demo/inputs/{id}.json"), &plan)
}

#[test]
fn delivery_plan_blocks_on_run_blockers_and_open_operations() {
    let temp = Temp::new();
    approve(
        &temp,
        "demo-approval-01",
        &["consolidate", "archive", "commit", "push"],
    );
    run_consolidation(&temp, "demo-consol-01", "ENG-017 base\nI7-R1\n");
    run_archive(&temp, "demo-archive-01", "completed", "demo-approval-01");

    let run_path = temp.path("docs/agents/runs/demo/run.json");
    let mut run: Value = serde_json::from_str(&fs::read_to_string(&run_path).unwrap()).unwrap();
    run["blockers"] = json!(["A blocking finding"]);
    fs::write(&run_path, serde_json::to_string_pretty(&run).unwrap()).unwrap();
    let (code, error) = temp.error(&["delivery", "plan", "--run-id", "demo", "--project", "."]);
    assert_eq!(code, 1);
    assert_eq!(error, "delivery_incomplete");

    run["blockers"] = json!([]);
    fs::write(&run_path, serde_json::to_string_pretty(&run).unwrap()).unwrap();
    let revision = "d".repeat(40);
    let uncertain = json!({
        "schema_version": 1,
        "record_id": "demo-commit-uncertain",
        "run_id": "demo",
        "approval_id": "demo-approval-01",
        "operation_id": "commit-demo",
        "kind": "commit",
        "status": "uncertain",
        "expected_revision": revision,
        "observation": "outcome unknown",
        "occurred_at": "2026-12-08T12:00:00+00:00"
    });
    let path = temp.write_json("docs/agents/runs/demo/inputs/uncertain.json", &uncertain);
    temp.json(&[
        "delivery",
        "record",
        "--run-id",
        "demo",
        "--input",
        path.to_str().unwrap(),
        "--project",
        ".",
    ]);
    let (code, error) = temp.error(&["delivery", "plan", "--run-id", "demo", "--project", "."]);
    assert_eq!(code, 1);
    assert_eq!(error, "delivery_incomplete");
}

#[test]
fn reapproval_and_reconsolidation_keep_delivery_usable() {
    let temp = Temp::new();
    approve(
        &temp,
        "demo-approval-01",
        &["consolidate", "archive", "commit", "push"],
    );
    run_consolidation(&temp, "demo-consol-01", "ENG-017 base\nI7-R1\n");

    let second = approval(
        &temp,
        "demo-approval-02",
        "accepted",
        &["consolidate", "archive", "commit", "push"],
        Some("demo-approval-01"),
    );
    let path = temp.write_json("docs/agents/runs/demo/inputs/approval-02.json", &second);
    temp.json(&[
        "change",
        "approve",
        "--run-id",
        "demo",
        "--input",
        path.to_str().unwrap(),
        "--project",
        ".",
    ]);

    let plan = consolidation_plan_with(
        &temp,
        "demo-consol-02",
        "demo-approval-02",
        "ENG-017 base\nI7-R1\nI7-R2\n",
        &["ENG-017", "I7-R1"],
        &["ENG-017", "I7-R1", "I7-R2"],
    );
    temp.json(&[
        "change",
        "consolidate",
        "--run-id",
        "demo",
        "--input",
        plan.to_str().unwrap(),
        "--project",
        ".",
    ]);
    run_archive(&temp, "demo-archive-02", "completed", "demo-approval-02");

    let output = temp.data(&["delivery", "plan", "--run-id", "demo"]);
    assert_eq!(output["closeout"]["archive"], "complete");
    assert!(
        output["base_revision"]
            .as_str()
            .is_some_and(|value| !value.is_empty())
    );
}

#[test]
fn cancelled_archive_enforces_approval_path_scope() {
    let temp = Temp::new();
    approve(&temp, "demo-approval-01", &["archive"]);
    let mut cancel = cancel_value(&temp, "demo-cancel-01", "demo-approval-01", "resolved");
    cancel["paths"] = json!(["pentapro"]);
    let path = temp.write_json("docs/agents/runs/demo/inputs/cancel.json", &cancel);
    temp.json(&[
        "change",
        "cancel",
        "--run-id",
        "demo",
        "--input",
        path.to_str().unwrap(),
        "--project",
        ".",
    ]);

    let plan_path = archive_plan(&temp, "demo-archive-01", "cancelled", "demo-cancel-01");
    let mut plan: Value = serde_json::from_str(&fs::read_to_string(plan_path).unwrap()).unwrap();
    let staged = "seed\nupdated\n";
    let staged_path = "docs/agents/runs/demo/closeout/staged/archive/readme.md";
    temp.write(staged_path, staged.as_bytes());
    let base = fs::read(temp.path("README.md")).unwrap();
    plan["files"].as_array_mut().unwrap().push(json!({
        "action": "update",
        "target": "README.md",
        "staged_path": staged_path,
        "base_sha256": sha(&base),
        "final_sha256": sha(staged.as_bytes()),
        "id_pattern": "\\bNOPE-\\d+\\b",
        "base_ids": [],
        "final_ids": [],
        "removed_ids": []
    }));
    let path = temp.write_json("docs/agents/runs/demo/inputs/cancelled-archive.json", &plan);
    let (code, error) = temp.error(&[
        "change",
        "archive",
        "--run-id",
        "demo",
        "--input",
        path.to_str().unwrap(),
        "--project",
        ".",
    ]);
    assert_eq!(code, 1);
    assert_eq!(error, "scope_denied");
    assert!(
        !temp
            .path("pentapro/changes/archive/2026-12-08_demo")
            .exists()
    );
}

#[test]
fn add_operation_creates_a_new_file() {
    let temp = Temp::new();
    approve(&temp, "demo-approval-01", &["consolidate"]);
    let staged = "I7-R1\n";
    let staged_path = "docs/agents/runs/demo/closeout/staged/new.md";
    temp.write(staged_path, staged.as_bytes());
    let plan = json!({
        "schema_version": 1,
        "plan_id": "demo-consol-add",
        "run_id": "demo",
        "change_id": "demo",
        "approval_id": "demo-approval-01",
        "files": [{
            "target": "pentapro/product/new.md",
            "operation": "add",
            "staged_path": staged_path,
            "final_sha256": sha(staged.as_bytes()),
            "id_pattern": "\\bI7-R\\d+\\b",
            "base_ids": [],
            "final_ids": ["I7-R1"],
            "removed_ids": []
        }]
    });
    let path = temp.write_json("docs/agents/runs/demo/inputs/add.json", &plan);
    temp.json(&[
        "change",
        "consolidate",
        "--run-id",
        "demo",
        "--input",
        path.to_str().unwrap(),
        "--project",
        ".",
    ]);
    assert_eq!(
        fs::read_to_string(temp.path("pentapro/product/new.md")).unwrap(),
        staged
    );
}

#[test]
fn consolidation_hash_mismatch_fails_without_writing() {
    let temp = Temp::new();
    approve(&temp, "demo-approval-01", &["consolidate"]);
    let plan_path = consolidation_plan(&temp, "demo-consol-01", "ENG-017 base\nI7-R1\n");
    let mut plan: Value = serde_json::from_str(&fs::read_to_string(plan_path).unwrap()).unwrap();
    plan["files"][0]["base_sha256"] = Value::String("0".repeat(64));
    let path = temp.write_json("docs/agents/runs/demo/inputs/bad-base.json", &plan);
    let (code, error) = temp.error(&[
        "change",
        "consolidate",
        "--run-id",
        "demo",
        "--input",
        path.to_str().unwrap(),
        "--project",
        ".",
    ]);
    assert_eq!(code, 1);
    assert_eq!(error, "baseline_changed");
    assert_eq!(
        fs::read_to_string(temp.path("pentapro/product/features.md")).unwrap(),
        "ENG-017 base\n"
    );
}

#[test]
fn unresolved_link_fails_consolidation() {
    let temp = Temp::new();
    approve(&temp, "demo-approval-01", &["consolidate"]);
    let plan = consolidation_plan(
        &temp,
        "demo-consol-link",
        "ENG-017 base\n[missing](../missing.md)\nI7-R1\n",
    );
    let (code, error) = temp.error(&[
        "change",
        "consolidate",
        "--run-id",
        "demo",
        "--input",
        plan.to_str().unwrap(),
        "--project",
        ".",
    ]);
    assert_eq!(code, 1);
    assert_eq!(error, "link_unresolved");
    assert_eq!(
        fs::read_to_string(temp.path("pentapro/product/features.md")).unwrap(),
        "ENG-017 base\n"
    );
}

#[test]
fn archive_destination_collision_is_refused() {
    let temp = Temp::new();
    approve(&temp, "demo-approval-01", &["consolidate", "archive"]);
    run_consolidation(&temp, "demo-consol-01", "ENG-017 base\nI7-R1\n");
    fs::create_dir_all(temp.path("pentapro/changes/archive/2026-12-08_demo")).unwrap();
    let plan = archive_plan(&temp, "demo-archive-01", "completed", "demo-approval-01");
    let (code, error) = temp.error(&[
        "change",
        "archive",
        "--run-id",
        "demo",
        "--input",
        plan.to_str().unwrap(),
        "--project",
        ".",
    ]);
    assert_eq!(code, 1);
    assert_eq!(error, "archive_exists");
    assert!(temp.path("pentapro/changes/demo/change.md").is_file());
}

#[test]
fn terminal_delivery_transition_conflicts() {
    let temp = Temp::new();
    approve(
        &temp,
        "demo-approval-01",
        &["consolidate", "archive", "commit", "push"],
    );
    run_consolidation(&temp, "demo-consol-01", "ENG-017 base\nI7-R1\n");
    run_archive(&temp, "demo-archive-01", "completed", "demo-approval-01");
    let revision = "e".repeat(40);
    for id in ["demo-commit-01", "demo-commit-02"] {
        let commit = json!({
            "schema_version": 1,
            "record_id": id,
            "run_id": "demo",
            "approval_id": "demo-approval-01",
            "operation_id": "commit-demo",
            "kind": "commit",
            "status": "confirmed",
            "expected_revision": revision,
            "observation": "commit created",
            "occurred_at": "2026-12-08T12:00:00+00:00"
        });
        let path = temp.write_json(&format!("docs/agents/runs/demo/inputs/{id}.json"), &commit);
        let args = [
            "delivery",
            "record",
            "--run-id",
            "demo",
            "--input",
            path.to_str().unwrap(),
            "--project",
            ".",
        ];
        if id == "demo-commit-01" {
            temp.json(&args);
        } else {
            let (code, error) = temp.error(&args);
            assert_eq!(code, 1);
            assert_eq!(error, "delivery_conflict");
        }
    }
}

#[test]
fn run_blockers_block_consolidation_and_archive() {
    let temp = Temp::new();
    approve(&temp, "demo-approval-01", &["consolidate", "archive"]);
    let run_path = temp.path("docs/agents/runs/demo/run.json");
    let mut run: Value = serde_json::from_str(&fs::read_to_string(&run_path).unwrap()).unwrap();
    run["blockers"] = json!(["stop the closeout"]);
    fs::write(&run_path, serde_json::to_string_pretty(&run).unwrap()).unwrap();

    let plan = consolidation_plan(&temp, "demo-consol-01", "ENG-017 base\nI7-R1\n");
    let (code, error) = temp.error(&[
        "change",
        "consolidate",
        "--run-id",
        "demo",
        "--input",
        plan.to_str().unwrap(),
        "--project",
        ".",
    ]);
    assert_eq!(code, 1);
    assert_eq!(error, "delivery_incomplete");

    let archive = archive_plan(&temp, "demo-archive-01", "completed", "demo-approval-01");
    let (code, error) = temp.error(&[
        "change",
        "archive",
        "--run-id",
        "demo",
        "--input",
        archive.to_str().unwrap(),
        "--project",
        ".",
    ]);
    assert_eq!(code, 1);
    assert_eq!(error, "delivery_incomplete");
    assert_eq!(
        fs::read_to_string(temp.path("pentapro/product/features.md")).unwrap(),
        "ENG-017 base\n"
    );
}

#[cfg(unix)]
#[test]
fn symlinked_run_directory_is_refused() {
    let temp = Temp::new();
    let run_dir = temp.path("docs/agents/runs/demo");
    let external = temp.path("external-run");
    fs::rename(&run_dir, &external).unwrap();
    std::os::unix::fs::symlink(&external, &run_dir).unwrap();
    let output = temp.run(&["closeout", "status", "--run-id", "demo", "--project", "."]);
    assert_eq!(output.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&output.stderr).contains("unsafe_path"));
    assert!(!external.join("delivery.jsonl").exists());
}

#[test]
fn approval_rejects_invalid_effects_and_missing_evidence() {
    let temp = Temp::new();

    let cases = [
        (
            "a1",
            json!(["consolidate", "consolidate"]),
            json!(["README.md"]),
        ),
        ("a2", json!(["merge"]), json!(["README.md"])),
        ("a3", json!(["consolidate"]), json!(["missing.md"])),
    ];
    for (id, effects, evidence) in cases {
        let mut value = approval(&temp, id, "accepted", &["consolidate"], None);
        value["effects"] = effects;
        value["evidence"] = evidence;
        let path = temp.write_json(&format!("docs/agents/runs/demo/inputs/{id}.json"), &value);
        let (code, error) = temp.error(&[
            "change",
            "approve",
            "--run-id",
            "demo",
            "--input",
            path.to_str().unwrap(),
            "--project",
            ".",
        ]);
        assert_eq!(code, 1);
        assert_eq!(error, "invalid_content");
    }
    assert!(
        !temp
            .path("docs/agents/runs/demo/approvals/a1.json")
            .exists()
    );
}

#[test]
fn rejected_approval_does_not_authorize() {
    let temp = Temp::new();
    let mut value = approval(
        &temp,
        "demo-rejected-01",
        "accepted",
        &["consolidate"],
        None,
    );
    value["decision"] = json!("rejected");
    value["effects"] = json!([]);
    let path = temp.write_json("docs/agents/runs/demo/inputs/rejected.json", &value);
    temp.json(&[
        "change",
        "approve",
        "--run-id",
        "demo",
        "--input",
        path.to_str().unwrap(),
        "--project",
        ".",
    ]);
    let plan = consolidation_plan(&temp, "demo-consol-01", "ENG-017 base\nI7-R1\n");
    let (code, error) = temp.error(&[
        "change",
        "consolidate",
        "--run-id",
        "demo",
        "--input",
        plan.to_str().unwrap(),
        "--project",
        ".",
    ]);
    assert_eq!(code, 1);
    assert_eq!(error, "approval_missing");
}

#[test]
fn approval_snapshot_mismatch_is_rejected_at_record_time() {
    let temp = Temp::new();
    let mut value = approval(
        &temp,
        "demo-approval-01",
        "accepted",
        &["consolidate"],
        None,
    );
    value["reviewed_snapshot"]["fingerprint"] = json!("0".repeat(64));
    let path = temp.write_json("docs/agents/runs/demo/inputs/stale.json", &value);
    let (code, error) = temp.error(&[
        "change",
        "approve",
        "--run-id",
        "demo",
        "--input",
        path.to_str().unwrap(),
        "--project",
        ".",
    ]);
    assert_eq!(code, 1);
    assert_eq!(error, "snapshot_stale");
}

#[test]
fn approval_requires_all_change_records() {
    let temp = Temp::new();
    fs::remove_file(temp.path("pentapro/changes/demo/product.md")).unwrap();
    let value = approval(
        &temp,
        "demo-approval-01",
        "accepted",
        &["consolidate"],
        None,
    );
    let path = temp.write_json("docs/agents/runs/demo/inputs/approval.json", &value);
    let (code, error) = temp.error(&[
        "change",
        "approve",
        "--run-id",
        "demo",
        "--input",
        path.to_str().unwrap(),
        "--project",
        ".",
    ]);
    assert_eq!(code, 1);
    assert_eq!(error, "change_not_found");
}

#[test]
fn consolidation_rejects_bad_pattern_duplicate_target_and_undeclared_ids() {
    let temp = Temp::new();
    approve(&temp, "demo-approval-01", &["consolidate"]);

    let path = consolidation_plan(&temp, "demo-consol-01", "ENG-017 base\nI7-R1\n");
    let mut plan: Value = serde_json::from_str(&fs::read_to_string(&path).unwrap()).unwrap();
    plan["files"][0]["id_pattern"] = json!("(");
    let bad = temp.write_json("docs/agents/runs/demo/inputs/bad-pattern.json", &plan);
    let (code, error) = temp.error(&[
        "change",
        "consolidate",
        "--run-id",
        "demo",
        "--input",
        bad.to_str().unwrap(),
        "--project",
        ".",
    ]);
    assert_eq!(code, 1);
    assert_eq!(error, "plan_invalid");

    let path = consolidation_plan(&temp, "demo-consol-02", "ENG-017 base\nI7-R1\n");
    let mut plan: Value = serde_json::from_str(&fs::read_to_string(&path).unwrap()).unwrap();
    let duplicate = plan["files"][0].clone();
    plan["files"].as_array_mut().unwrap().push(duplicate);
    let dup = temp.write_json("docs/agents/runs/demo/inputs/duplicate.json", &plan);
    let (code, error) = temp.error(&[
        "change",
        "consolidate",
        "--run-id",
        "demo",
        "--input",
        dup.to_str().unwrap(),
        "--project",
        ".",
    ]);
    assert_eq!(code, 1);
    assert_eq!(error, "plan_invalid");

    let path = consolidation_plan(&temp, "demo-consol-03", "ENG-017 base\nI7-R1\n");
    let mut plan: Value = serde_json::from_str(&fs::read_to_string(&path).unwrap()).unwrap();
    plan["files"][0]["final_ids"] = json!(["ENG-017"]);
    let undeclared = temp.write_json("docs/agents/runs/demo/inputs/undeclared.json", &plan);
    let (code, error) = temp.error(&[
        "change",
        "consolidate",
        "--run-id",
        "demo",
        "--input",
        undeclared.to_str().unwrap(),
        "--project",
        ".",
    ]);
    assert_eq!(code, 1);
    assert_eq!(error, "plan_invalid");
}

#[test]
fn archive_rejects_undeclared_sources_and_target_hash_mismatch() {
    let temp = Temp::new();
    temp.write("pentapro/changes/demo/extra.md", b"# extra\n");
    approve(&temp, "demo-approval-01", &["consolidate", "archive"]);
    run_consolidation(&temp, "demo-consol-01", "ENG-017 base\nI7-R1\n");
    let plan_path = archive_plan(&temp, "demo-archive-01", "completed", "demo-approval-01");
    let mut plan: Value = serde_json::from_str(&fs::read_to_string(plan_path).unwrap()).unwrap();
    plan["files"]
        .as_array_mut()
        .unwrap()
        .retain(|file| !file["source"].as_str().unwrap_or("").ends_with("extra.md"));
    let plan = temp.write_json("docs/agents/runs/demo/inputs/undeclared.json", &plan);
    let (code, error) = temp.error(&[
        "change",
        "archive",
        "--run-id",
        "demo",
        "--input",
        plan.to_str().unwrap(),
        "--project",
        ".",
    ]);
    assert_eq!(code, 1);
    assert_eq!(error, "plan_invalid");

    let temp = Temp::new();
    approve(&temp, "demo-approval-01", &["consolidate", "archive"]);
    run_consolidation(&temp, "demo-consol-01", "ENG-017 base\nI7-R1\n");
    let plan_path = archive_plan(&temp, "demo-archive-02", "completed", "demo-approval-01");
    let mut plan: Value = serde_json::from_str(&fs::read_to_string(plan_path).unwrap()).unwrap();
    plan["files"][0]["target_sha256"] = json!("0".repeat(64));
    let tampered = temp.write_json("docs/agents/runs/demo/inputs/target-hash.json", &plan);
    let (code, error) = temp.error(&[
        "change",
        "archive",
        "--run-id",
        "demo",
        "--input",
        tampered.to_str().unwrap(),
        "--project",
        ".",
    ]);
    assert_eq!(code, 1);
    assert_eq!(error, "baseline_changed");
    assert!(temp.path("pentapro/changes/demo/change.md").is_file());
}

#[test]
fn delivery_requires_its_explicit_effect() {
    let temp = Temp::new();
    approve(&temp, "demo-approval-01", &["consolidate", "archive"]);
    run_consolidation(&temp, "demo-consol-01", "ENG-017 base\nI7-R1\n");
    run_archive(&temp, "demo-archive-01", "completed", "demo-approval-01");
    let commit = json!({
        "schema_version": 1,
        "record_id": "demo-commit-01",
        "run_id": "demo",
        "approval_id": "demo-approval-01",
        "operation_id": "commit-demo",
        "kind": "commit",
        "status": "confirmed",
        "expected_revision": "f".repeat(40),
        "observation": "commit created",
        "occurred_at": "2026-12-08T12:00:00+00:00"
    });
    let path = temp.write_json("docs/agents/runs/demo/inputs/commit.json", &commit);
    let (code, error) = temp.error(&[
        "delivery",
        "record",
        "--run-id",
        "demo",
        "--input",
        path.to_str().unwrap(),
        "--project",
        ".",
    ]);
    assert_eq!(code, 1);
    assert_eq!(error, "authority_denied");
    assert!(!temp.path("docs/agents/runs/demo/delivery.jsonl").exists());
}

#[test]
fn delivery_ledger_is_excluded_from_the_fingerprint() {
    let temp = Temp::new();
    approve(
        &temp,
        "demo-approval-01",
        &["consolidate", "archive", "commit", "push"],
    );
    run_consolidation(&temp, "demo-consol-01", "ENG-017 base\nI7-R1\n");
    run_archive(&temp, "demo-archive-01", "completed", "demo-approval-01");
    let before = temp.snapshot();
    let commit = json!({
        "schema_version": 1,
        "record_id": "demo-commit-01",
        "run_id": "demo",
        "approval_id": "demo-approval-01",
        "operation_id": "commit-demo",
        "kind": "commit",
        "status": "confirmed",
        "expected_revision": "a".repeat(40),
        "observation": "commit created",
        "occurred_at": "2026-12-08T12:00:00+00:00"
    });
    let path = temp.write_json("docs/agents/runs/demo/inputs/commit.json", &commit);
    temp.json(&[
        "delivery",
        "record",
        "--run-id",
        "demo",
        "--input",
        path.to_str().unwrap(),
        "--project",
        ".",
    ]);
    assert_eq!(temp.snapshot().0, before.0);
}

#[test]
fn json_and_human_output_are_plain() {
    let temp = Temp::new();
    let json_output = temp.run(&[
        "--json",
        "closeout",
        "status",
        "--run-id",
        "demo",
        "--project",
        ".",
    ]);
    assert!(json_output.status.success());
    assert!(!json_output.stdout.contains(&0x1b));
    let human = temp.run(&["closeout", "status", "--run-id", "demo", "--project", "."]);
    assert!(human.status.success());
    assert!(!human.stdout.contains(&0x1b));
}

#[cfg(unix)]
#[test]
fn symlinked_state_directories_are_refused() {
    let temp = Temp::new();
    approve(&temp, "demo-approval-01", &["consolidate"]);
    let approvals = temp.path("docs/agents/runs/demo/approvals");
    let external = temp.path("external-approvals");
    fs::rename(&approvals, &external).unwrap();
    std::os::unix::fs::symlink(&external, &approvals).unwrap();
    let output = temp.run(&[
        "--json",
        "closeout",
        "status",
        "--run-id",
        "demo",
        "--project",
        ".",
    ]);
    assert!(output.status.success());
    let status: Value = serde_json::from_slice(&output.stdout).unwrap();
    let findings = status["data"]["findings"].as_array().unwrap();
    assert!(
        findings
            .iter()
            .any(|finding| finding.as_str().unwrap_or("").contains("Unsafe"))
    );
    assert!(status["data"]["approval"].is_null());
    let commit = json!({
        "schema_version": 1,
        "record_id": "demo-commit-01",
        "run_id": "demo",
        "approval_id": "demo-approval-01",
        "operation_id": "commit-demo",
        "kind": "commit",
        "status": "confirmed",
        "expected_revision": "a".repeat(40),
        "observation": "commit created",
        "occurred_at": "2026-12-08T12:00:00+00:00"
    });
    let path = temp.write_json("docs/agents/runs/demo/inputs/commit.json", &commit);
    let (code, error) = temp.error(&[
        "delivery",
        "record",
        "--run-id",
        "demo",
        "--input",
        path.to_str().unwrap(),
        "--project",
        ".",
    ]);
    assert_eq!(code, 1);
    assert_eq!(error, "unsafe_path");

    let temp = Temp::new();
    let transactions = temp.path("docs/agents/runs/demo/closeout/transactions");
    fs::create_dir_all(transactions.parent().unwrap()).unwrap();
    fs::create_dir_all(&transactions).unwrap();
    let external = temp.path("external-transactions");
    fs::rename(&transactions, &external).unwrap();
    std::os::unix::fs::symlink(&external, &transactions).unwrap();
    let output = temp.run(&[
        "--json",
        "closeout",
        "status",
        "--run-id",
        "demo",
        "--project",
        ".",
    ]);
    assert!(output.status.success());
    let status: Value = serde_json::from_slice(&output.stdout).unwrap();
    let findings = status["data"]["findings"].as_array().unwrap();
    assert!(
        findings
            .iter()
            .any(|finding| finding.as_str().unwrap_or("").contains("Unsafe"))
    );
    let (code, error) = temp.error(&[
        "closeout",
        "recover",
        "--run-id",
        "demo",
        "--transaction",
        "demo-consol-01",
        "--action",
        "rollback",
        "--project",
        ".",
    ]);
    assert_eq!(code, 1);
    assert_eq!(error, "unsafe_path");
}

#[cfg(unix)]
fn crash_consolidation(temp: &Temp, id: &str, staged: &str, stage: &str) -> Output {
    let plan = consolidation_plan(temp, id, staged);
    temp.run_env(
        &[
            "change",
            "consolidate",
            "--run-id",
            "demo",
            "--input",
            plan.to_str().unwrap(),
            "--project",
            ".",
        ],
        &[("PENTAPRO_TX_TEST_CRASH", stage)],
    )
}

#[cfg(unix)]
fn recover_closeout(temp: &Temp, id: &str, action: &str) -> Output {
    temp.run(&[
        "closeout",
        "recover",
        "--run-id",
        "demo",
        "--transaction",
        id,
        "--action",
        action,
        "--project",
        ".",
    ])
}

#[cfg(unix)]
fn assert_no_publication_temp(temp: &Temp, directory: &str) {
    let Ok(entries) = fs::read_dir(temp.path(directory)) else {
        return;
    };
    for entry in entries.flatten() {
        let name = entry.file_name().to_string_lossy().into_owned();
        assert!(
            !name.starts_with(".pentapro-tx-"),
            "stale publication temp: {name}"
        );
    }
}

#[cfg(unix)]
fn closeout_journal_status(temp: &Temp, id: &str) -> String {
    let path = temp.path(&format!(
        "docs/agents/runs/demo/closeout/transactions/{id}/journal.json"
    ));
    let value: Value = serde_json::from_slice(&fs::read(path).unwrap()).unwrap();
    value["status"].as_str().unwrap().to_owned()
}

#[cfg(unix)]
fn assert_closeout_journal_status(temp: &Temp, id: &str, expected: &str) {
    assert_eq!(closeout_journal_status(temp, id), expected, "journal {id}");
}

#[cfg(unix)]
fn output_error_code(output: &Output) -> String {
    let stderr = String::from_utf8_lossy(&output.stderr);
    if stderr.starts_with('{') {
        serde_json::from_str::<Value>(&stderr).unwrap()["error"]["code"]
            .as_str()
            .unwrap()
            .to_owned()
    } else {
        stderr.split(':').next().unwrap_or("").trim().to_owned()
    }
}

#[cfg(unix)]
fn publication_temp_present(directory: &std::path::Path) -> bool {
    fs::read_dir(directory)
        .map(|entries| {
            entries.flatten().any(|entry| {
                entry
                    .file_name()
                    .to_string_lossy()
                    .starts_with(".pentapro-tx-")
            })
        })
        .unwrap_or(false)
}

#[cfg(unix)]
#[test]
fn closeout_crash_boundaries_converge_for_modify() {
    for stage in [
        "after-journal",
        "before-publish-0",
        "after-temp-0",
        "after-publish-0",
        "after-applied-0",
        "before-finish",
    ] {
        let complete = Temp::new();
        approve(&complete, "demo-approval-01", &["consolidate"]);
        let original = fs::read(complete.path("pentapro/product/features.md")).unwrap();
        {
            use std::os::unix::fs::PermissionsExt;
            fs::set_permissions(
                complete.path("pentapro/product/features.md"),
                fs::Permissions::from_mode(0o600),
            )
            .unwrap();
        }
        let original_mode = {
            use std::os::unix::fs::PermissionsExt;
            fs::metadata(complete.path("pentapro/product/features.md"))
                .unwrap()
                .permissions()
                .mode()
                & 0o777
        };
        let out = crash_consolidation(&complete, "demo-consol-01", "ENG-017 base\nI7-R1\n", stage);
        assert_eq!(out.status.code(), Some(70), "complete stage {stage}");
        assert_closeout_journal_status(
            &complete,
            "demo-consol-01",
            if stage == "after-journal" {
                "staged"
            } else {
                "applying"
            },
        );
        let expected_pre = if matches!(
            stage,
            "after-publish-0" | "after-applied-0" | "before-finish"
        ) {
            b"ENG-017 base\nI7-R1\n".as_slice()
        } else {
            original.as_slice()
        };
        assert_eq!(
            fs::read(complete.path("pentapro/product/features.md")).unwrap(),
            expected_pre,
            "pre-recovery target stage {stage}"
        );
        if stage == "after-temp-0" {
            assert!(publication_temp_present(&complete.path("pentapro/product")));
        }
        if stage == "before-publish-0" {
            assert!(!publication_temp_present(
                &complete.path("pentapro/product")
            ));
        }
        let _ = fs::remove_file(complete.path("docs/agents/runs/demo/.run.lock"));
        let recovered = recover_closeout(&complete, "demo-consol-01", "complete");
        assert!(
            recovered.status.success(),
            "complete stage {stage}: {}",
            String::from_utf8_lossy(&recovered.stderr)
        );
        assert_eq!(
            fs::read_to_string(complete.path("pentapro/product/features.md")).unwrap(),
            "ENG-017 base\nI7-R1\n",
            "complete stage {stage}"
        );
        assert_closeout_journal_status(&complete, "demo-consol-01", "complete");
        assert_no_publication_temp(&complete, "pentapro/product");
        {
            use std::os::unix::fs::{MetadataExt, PermissionsExt};
            let metadata = fs::metadata(complete.path("pentapro/product/features.md")).unwrap();
            assert_eq!(metadata.nlink(), 1, "single link complete stage {stage}");
            assert_eq!(
                metadata.permissions().mode() & 0o777,
                original_mode,
                "mode complete stage {stage}"
            );
        }
        let again = recover_closeout(&complete, "demo-consol-01", "complete");
        assert!(again.status.success(), "idempotent complete stage {stage}");

        let rollback = Temp::new();
        approve(&rollback, "demo-approval-01", &["consolidate"]);
        {
            use std::os::unix::fs::PermissionsExt;
            fs::set_permissions(
                rollback.path("pentapro/product/features.md"),
                fs::Permissions::from_mode(0o600),
            )
            .unwrap();
        }
        let out = crash_consolidation(&rollback, "demo-consol-01", "ENG-017 base\nI7-R1\n", stage);
        assert_eq!(out.status.code(), Some(70), "rollback stage {stage}");
        let _ = fs::remove_file(rollback.path("docs/agents/runs/demo/.run.lock"));
        let recovered = recover_closeout(&rollback, "demo-consol-01", "rollback");
        assert!(
            recovered.status.success(),
            "rollback stage {stage}: {}",
            String::from_utf8_lossy(&recovered.stderr)
        );
        assert_eq!(
            fs::read(rollback.path("pentapro/product/features.md")).unwrap(),
            original,
            "rollback stage {stage}"
        );
        {
            use std::os::unix::fs::PermissionsExt;
            assert_eq!(
                fs::metadata(rollback.path("pentapro/product/features.md"))
                    .unwrap()
                    .permissions()
                    .mode()
                    & 0o777,
                0o600,
                "rollback mode stage {stage}"
            );
        }
        assert_closeout_journal_status(&rollback, "demo-consol-01", "rolled_back");
        assert_no_publication_temp(&rollback, "pentapro/product");
        let again = recover_closeout(&rollback, "demo-consol-01", "rollback");
        assert!(again.status.success(), "idempotent rollback stage {stage}");
    }
}

#[cfg(unix)]
fn consolidation_add_plan(temp: &Temp, id: &str, staged: &str) -> PathBuf {
    let target = "pentapro/product/nested/new.md";
    let staged_path = format!("docs/agents/runs/demo/closeout/staged/{id}.md");
    temp.write(&staged_path, staged.as_bytes());
    let plan = json!({
        "schema_version": 1,
        "plan_id": id,
        "run_id": "demo",
        "change_id": "demo",
        "approval_id": "demo-approval-01",
        "files": [{
            "target": target,
            "operation": "add",
            "staged_path": staged_path,
            "final_sha256": sha(staged.as_bytes()),
            "id_pattern": "\\bI12-R[0-9]+\\b",
            "base_ids": [],
            "final_ids": ["I12-R1"],
            "removed_ids": []
        }]
    });
    temp.write_json(&format!("docs/agents/runs/demo/inputs/{id}.json"), &plan)
}

#[cfg(unix)]
#[test]
fn closeout_add_crash_and_nested_parent_converge() {
    for stage in [
        "after-journal",
        "before-publish-0",
        "after-temp-0",
        "after-link-0",
        "after-publish-0",
        "after-applied-0",
        "before-finish",
    ] {
        let complete = Temp::new();
        approve(&complete, "demo-approval-01", &["consolidate"]);
        let plan = consolidation_add_plan(&complete, "demo-add-01", "I12-R1 nested\n");
        let out = complete.run_env(
            &[
                "change",
                "consolidate",
                "--run-id",
                "demo",
                "--input",
                plan.to_str().unwrap(),
                "--project",
                ".",
            ],
            &[("PENTAPRO_TX_TEST_CRASH", stage)],
        );
        assert_eq!(out.status.code(), Some(70), "complete stage {stage}");
        assert_closeout_journal_status(
            &complete,
            "demo-add-01",
            if stage == "after-journal" {
                "staged"
            } else {
                "applying"
            },
        );
        let target = complete.path("pentapro/product/nested/new.md");
        let temp_dir = complete.path("pentapro/product/nested");
        if stage == "after-temp-0" {
            assert!(!target.exists());
            assert!(publication_temp_present(&temp_dir));
        } else if stage == "after-link-0" {
            use std::os::unix::fs::MetadataExt;
            assert!(target.exists());
            assert_eq!(fs::metadata(&target).unwrap().nlink(), 2);
            assert!(publication_temp_present(&temp_dir));
        } else if matches!(
            stage,
            "after-publish-0" | "after-applied-0" | "before-finish"
        ) {
            assert!(target.exists());
            assert!(!publication_temp_present(&temp_dir));
        } else {
            assert!(!target.exists());
        }
        if stage == "before-publish-0" {
            assert!(!publication_temp_present(&temp_dir));
        }
        let _ = fs::remove_file(complete.path("docs/agents/runs/demo/.run.lock"));
        let recovered = recover_closeout(&complete, "demo-add-01", "complete");
        assert!(
            recovered.status.success(),
            "complete stage {stage}: {}",
            String::from_utf8_lossy(&recovered.stderr)
        );
        let target = complete.path("pentapro/product/nested/new.md");
        assert_eq!(fs::read_to_string(&target).unwrap(), "I12-R1 nested\n");
        assert_closeout_journal_status(&complete, "demo-add-01", "complete");
        #[cfg(unix)]
        {
            use std::os::unix::fs::MetadataExt;
            assert_eq!(fs::metadata(&target).unwrap().nlink(), 1);
        }
        assert_no_publication_temp(&complete, "pentapro/product/nested");
        let again = recover_closeout(&complete, "demo-add-01", "complete");
        assert!(again.status.success(), "idempotent complete {stage}");

        let rollback = Temp::new();
        approve(&rollback, "demo-approval-01", &["consolidate"]);
        let plan = consolidation_add_plan(&rollback, "demo-add-01", "I12-R1 nested\n");
        let out = rollback.run_env(
            &[
                "change",
                "consolidate",
                "--run-id",
                "demo",
                "--input",
                plan.to_str().unwrap(),
                "--project",
                ".",
            ],
            &[("PENTAPRO_TX_TEST_CRASH", stage)],
        );
        assert_eq!(out.status.code(), Some(70), "rollback stage {stage}");
        let _ = fs::remove_file(rollback.path("docs/agents/runs/demo/.run.lock"));
        let recovered = recover_closeout(&rollback, "demo-add-01", "rollback");
        assert!(
            recovered.status.success(),
            "rollback stage {stage}: {}",
            String::from_utf8_lossy(&recovered.stderr)
        );
        assert!(!rollback.path("pentapro/product/nested/new.md").exists());
        assert_closeout_journal_status(&rollback, "demo-add-01", "rolled_back");
        assert_no_publication_temp(&rollback, "pentapro/product/nested");
        assert!(!rollback.path("pentapro/product/nested").exists());
        let again = recover_closeout(&rollback, "demo-add-01", "rollback");
        assert!(again.status.success(), "idempotent rollback {stage}");
    }

    let temp = Temp::new();
    approve(&temp, "demo-approval-01", &["consolidate"]);
    let plan = consolidation_add_plan(&temp, "demo-add-01", "I12-R1 nested\n");
    let out = temp.run_env(
        &[
            "change",
            "consolidate",
            "--run-id",
            "demo",
            "--input",
            plan.to_str().unwrap(),
            "--project",
            ".",
        ],
        &[("PENTAPRO_TX_TEST_CRASH", "after-journal")],
    );
    assert_eq!(out.status.code(), Some(70));
    assert_closeout_journal_status(&temp, "demo-add-01", "staged");
    let _ = fs::remove_file(temp.path("docs/agents/runs/demo/.run.lock"));
    let out = temp.run_env(
        &[
            "closeout",
            "recover",
            "--run-id",
            "demo",
            "--transaction",
            "demo-add-01",
            "--action",
            "complete",
            "--project",
            ".",
        ],
        &[("PENTAPRO_TX_TEST_CRASH", "after-begin")],
    );
    assert_eq!(out.status.code(), Some(70));
    assert_closeout_journal_status(&temp, "demo-add-01", "applying");
    assert!(!temp.path("pentapro/product/nested/new.md").exists());
    let _ = fs::remove_file(temp.path("docs/agents/runs/demo/.run.lock"));
    let recovered = recover_closeout(&temp, "demo-add-01", "complete");
    assert!(
        recovered.status.success(),
        "{}",
        String::from_utf8_lossy(&recovered.stderr)
    );
    assert_eq!(
        fs::read_to_string(temp.path("pentapro/product/nested/new.md")).unwrap(),
        "I12-R1 nested\n"
    );
}

#[cfg(unix)]
#[test]
fn closeout_archive_crash_boundaries_converge() {
    for stage in [
        "after-journal",
        "before-publish-1000",
        "after-temp-1000",
        "after-link-1000",
        "after-publish-1000",
        "after-applied-1000",
        "after-source-remove-1000",
        "before-finish",
    ] {
        let complete = Temp::new();
        approve(&complete, "demo-approval-01", &["consolidate", "archive"]);
        run_consolidation(&complete, "demo-consol-01", "ENG-017 base\nI7-R1\n");
        let plan = archive_plan(
            &complete,
            "demo-archive-01",
            "completed",
            "demo-approval-01",
        );
        let out = complete.run_env(
            &[
                "change",
                "archive",
                "--run-id",
                "demo",
                "--input",
                plan.to_str().unwrap(),
                "--project",
                ".",
            ],
            &[("PENTAPRO_TX_TEST_CRASH", stage)],
        );
        assert_eq!(out.status.code(), Some(70), "complete stage {stage}");
        assert_closeout_journal_status(
            &complete,
            "demo-archive-01",
            if stage == "after-journal" {
                "staged"
            } else {
                "applying"
            },
        );
        let archive = complete.path("pentapro/changes/archive/2026-12-08_demo");
        if stage == "after-temp-1000" {
            assert!(publication_temp_present(&archive));
        } else if stage == "after-link-1000" {
            use std::os::unix::fs::MetadataExt;
            assert!(
                fs::read_dir(&archive)
                    .map(
                        |entries| entries.flatten().any(|entry| fs::metadata(entry.path())
                            .map(|m| m.nlink() == 2)
                            .unwrap_or(false))
                    )
                    .unwrap_or(false)
            );
        } else if matches!(
            stage,
            "after-publish-1000"
                | "after-applied-1000"
                | "after-source-remove-1000"
                | "before-finish"
        ) {
            assert!(archive.exists());
            assert!(!publication_temp_present(&archive));
        }
        if stage == "after-source-remove-1000" {
            assert!(
                fs::read_dir(complete.path("pentapro/changes/demo"))
                    .map(|entries| entries.count() < 6)
                    .unwrap_or(true)
            );
        }
        let _ = fs::remove_file(complete.path("docs/agents/runs/demo/.run.lock"));
        let recovered = recover_closeout(&complete, "demo-archive-01", "complete");
        assert!(
            recovered.status.success(),
            "complete stage {stage}: {}",
            String::from_utf8_lossy(&recovered.stderr)
        );
        assert!(
            complete
                .path("pentapro/changes/archive/2026-12-08_demo/change.md")
                .is_file()
        );
        assert!(!complete.path("pentapro/changes/demo").exists());
        assert_closeout_journal_status(&complete, "demo-archive-01", "complete");
        assert_no_publication_temp(&complete, "pentapro/changes/archive/2026-12-08_demo");
        {
            use std::os::unix::fs::MetadataExt;
            let value: Value = serde_json::from_slice(&fs::read(&plan).unwrap()).unwrap();
            for file in value["files"].as_array().unwrap() {
                let target = complete.path(file["target"].as_str().unwrap());
                assert_eq!(
                    sha(&fs::read(&target).unwrap()),
                    file["target_sha256"].as_str().unwrap(),
                    "archive target bytes {stage}"
                );
                assert_eq!(fs::metadata(&target).unwrap().nlink(), 1);
            }
        }
        let again = recover_closeout(&complete, "demo-archive-01", "complete");
        assert!(again.status.success(), "idempotent complete {stage}");

        let rollback = Temp::new();
        approve(&rollback, "demo-approval-01", &["consolidate", "archive"]);
        run_consolidation(&rollback, "demo-consol-01", "ENG-017 base\nI7-R1\n");
        let plan = archive_plan(
            &rollback,
            "demo-archive-01",
            "completed",
            "demo-approval-01",
        );
        let out = rollback.run_env(
            &[
                "change",
                "archive",
                "--run-id",
                "demo",
                "--input",
                plan.to_str().unwrap(),
                "--project",
                ".",
            ],
            &[("PENTAPRO_TX_TEST_CRASH", stage)],
        );
        assert_eq!(out.status.code(), Some(70), "rollback stage {stage}");
        assert_closeout_journal_status(
            &rollback,
            "demo-archive-01",
            if stage == "after-journal" {
                "staged"
            } else {
                "applying"
            },
        );
        let _ = fs::remove_file(rollback.path("docs/agents/runs/demo/.run.lock"));
        let recovered = recover_closeout(&rollback, "demo-archive-01", "rollback");
        assert!(
            recovered.status.success(),
            "rollback stage {stage}: {}",
            String::from_utf8_lossy(&recovered.stderr)
        );
        assert!(rollback.path("pentapro/changes/demo/change.md").is_file());
        assert!(
            !rollback
                .path("pentapro/changes/archive/2026-12-08_demo")
                .exists()
        );
        assert_closeout_journal_status(&rollback, "demo-archive-01", "rolled_back");
        assert_no_publication_temp(&rollback, "pentapro/changes/archive");
        {
            let value: Value = serde_json::from_slice(&fs::read(&plan).unwrap()).unwrap();
            for file in value["files"].as_array().unwrap() {
                let source = rollback.path(file["source"].as_str().unwrap());
                assert_eq!(
                    sha(&fs::read(&source).unwrap()),
                    file["source_sha256"].as_str().unwrap(),
                    "archive source bytes {stage}"
                );
                assert!(!rollback.path(file["target"].as_str().unwrap()).exists());
            }
        }
        let again = recover_closeout(&rollback, "demo-archive-01", "rollback");
        assert!(again.status.success(), "idempotent rollback {stage}");
    }
}

#[cfg(unix)]
#[test]
fn closeout_interrupted_rollback_is_idempotent() {
    let temp = Temp::new();
    approve(&temp, "demo-approval-01", &["consolidate"]);
    let original = fs::read(temp.path("pentapro/product/features.md")).unwrap();
    let staged_modify = "ENG-017 base\nI7-R1\n";
    let staged_add = "I12-R1 extra\n";
    temp.write(
        "docs/agents/runs/demo/closeout/staged/rollback-modify.md",
        staged_modify.as_bytes(),
    );
    temp.write(
        "docs/agents/runs/demo/closeout/staged/rollback-add.md",
        staged_add.as_bytes(),
    );
    let plan = json!({
        "schema_version": 1,
        "plan_id": "demo-rollback-01",
        "run_id": "demo",
        "change_id": "demo",
        "approval_id": "demo-approval-01",
        "files": [
            {
                "target": "pentapro/product/features.md",
                "operation": "modify",
                "base_sha256": sha(&original),
                "staged_path": "docs/agents/runs/demo/closeout/staged/rollback-modify.md",
                "final_sha256": sha(staged_modify.as_bytes()),
                "id_pattern": "\\bENG-0(?:17|18)\\b|\\bI7-R\\d+\\b",
                "base_ids": ["ENG-017"],
                "final_ids": ["ENG-017", "I7-R1"],
                "removed_ids": []
            },
            {
                "target": "pentapro/product/other.md",
                "operation": "add",
                "staged_path": "docs/agents/runs/demo/closeout/staged/rollback-add.md",
                "final_sha256": sha(staged_add.as_bytes()),
                "id_pattern": "\\bI12-R[0-9]+\\b",
                "base_ids": [],
                "final_ids": ["I12-R1"],
                "removed_ids": []
            }
        ]
    });
    let path = temp.write_json("docs/agents/runs/demo/inputs/rollback.json", &plan);
    let out = temp.run_env(
        &[
            "change",
            "consolidate",
            "--run-id",
            "demo",
            "--input",
            path.to_str().unwrap(),
            "--project",
            ".",
        ],
        &[("PENTAPRO_TX_TEST_CRASH", "before-finish")],
    );
    assert_eq!(out.status.code(), Some(70));
    assert_closeout_journal_status(&temp, "demo-rollback-01", "applying");
    let _ = fs::remove_file(temp.path("docs/agents/runs/demo/.run.lock"));
    let out = temp.run_env(
        &[
            "closeout",
            "recover",
            "--run-id",
            "demo",
            "--transaction",
            "demo-rollback-01",
            "--action",
            "rollback",
            "--project",
            ".",
        ],
        &[("PENTAPRO_TX_TEST_CRASH", "after-rollback-1")],
    );
    assert_eq!(out.status.code(), Some(70));
    assert_closeout_journal_status(&temp, "demo-rollback-01", "applying");
    assert!(!temp.path("pentapro/product/other.md").exists());
    assert_eq!(
        fs::read_to_string(temp.path("pentapro/product/features.md")).unwrap(),
        staged_modify
    );
    let _ = fs::remove_file(temp.path("docs/agents/runs/demo/.run.lock"));
    let recovered = recover_closeout(&temp, "demo-rollback-01", "rollback");
    assert!(
        recovered.status.success(),
        "{}",
        String::from_utf8_lossy(&recovered.stderr)
    );
    assert_closeout_journal_status(&temp, "demo-rollback-01", "rolled_back");
    assert_eq!(
        fs::read(temp.path("pentapro/product/features.md")).unwrap(),
        original
    );
    assert!(!temp.path("pentapro/product/other.md").exists());
    let again = recover_closeout(&temp, "demo-rollback-01", "rollback");
    assert!(again.status.success());
}

#[cfg(unix)]
#[test]
fn closeout_multi_file_crash_converges() {
    let temp = Temp::new();
    approve(&temp, "demo-approval-01", &["consolidate"]);
    let original = fs::read(temp.path("pentapro/product/features.md")).unwrap();
    let staged_modify = "ENG-017 base\nI7-R1\n";
    let staged_add = "I12-R1 extra\n";
    temp.write(
        "docs/agents/runs/demo/closeout/staged/multi-modify.md",
        staged_modify.as_bytes(),
    );
    temp.write(
        "docs/agents/runs/demo/closeout/staged/multi-add.md",
        staged_add.as_bytes(),
    );
    let plan = json!({
        "schema_version": 1,
        "plan_id": "demo-multi-01",
        "run_id": "demo",
        "change_id": "demo",
        "approval_id": "demo-approval-01",
        "files": [
            {
                "target": "pentapro/product/features.md",
                "operation": "modify",
                "base_sha256": sha(&original),
                "staged_path": "docs/agents/runs/demo/closeout/staged/multi-modify.md",
                "final_sha256": sha(staged_modify.as_bytes()),
                "id_pattern": "\\bENG-0(?:17|18)\\b|\\bI7-R\\d+\\b",
                "base_ids": ["ENG-017"],
                "final_ids": ["ENG-017", "I7-R1"],
                "removed_ids": []
            },
            {
                "target": "pentapro/product/other.md",
                "operation": "add",
                "staged_path": "docs/agents/runs/demo/closeout/staged/multi-add.md",
                "final_sha256": sha(staged_add.as_bytes()),
                "id_pattern": "\\bI12-R[0-9]+\\b",
                "base_ids": [],
                "final_ids": ["I12-R1"],
                "removed_ids": []
            }
        ]
    });
    let path = temp.write_json("docs/agents/runs/demo/inputs/multi.json", &plan);
    let out = temp.run_env(
        &[
            "change",
            "consolidate",
            "--run-id",
            "demo",
            "--input",
            path.to_str().unwrap(),
            "--project",
            ".",
        ],
        &[("PENTAPRO_TX_TEST_CRASH", "after-applied-0")],
    );
    assert_eq!(out.status.code(), Some(70));
    assert_eq!(
        fs::read_to_string(temp.path("pentapro/product/features.md")).unwrap(),
        staged_modify,
        "first file applied before recovery"
    );
    assert!(!temp.path("pentapro/product/other.md").exists());
    assert_closeout_journal_status(&temp, "demo-multi-01", "applying");
    let _ = fs::remove_file(temp.path("docs/agents/runs/demo/.run.lock"));
    let recovered = recover_closeout(&temp, "demo-multi-01", "complete");
    assert!(
        recovered.status.success(),
        "{}",
        String::from_utf8_lossy(&recovered.stderr)
    );
    assert_eq!(
        fs::read_to_string(temp.path("pentapro/product/features.md")).unwrap(),
        staged_modify
    );
    assert_eq!(
        fs::read_to_string(temp.path("pentapro/product/other.md")).unwrap(),
        staged_add
    );
    assert_closeout_journal_status(&temp, "demo-multi-01", "complete");
    let again = recover_closeout(&temp, "demo-multi-01", "complete");
    assert!(again.status.success(), "idempotent complete");

    let temp = Temp::new();
    approve(&temp, "demo-approval-01", &["consolidate"]);
    let original = fs::read(temp.path("pentapro/product/features.md")).unwrap();
    temp.write(
        "docs/agents/runs/demo/closeout/staged/multi-modify.md",
        staged_modify.as_bytes(),
    );
    temp.write(
        "docs/agents/runs/demo/closeout/staged/multi-add.md",
        staged_add.as_bytes(),
    );
    let path = temp.write_json("docs/agents/runs/demo/inputs/multi.json", &plan);
    let out = temp.run_env(
        &[
            "change",
            "consolidate",
            "--run-id",
            "demo",
            "--input",
            path.to_str().unwrap(),
            "--project",
            ".",
        ],
        &[("PENTAPRO_TX_TEST_CRASH", "after-applied-0")],
    );
    assert_eq!(out.status.code(), Some(70));
    assert_eq!(
        fs::read_to_string(temp.path("pentapro/product/features.md")).unwrap(),
        staged_modify,
        "first file applied before rollback"
    );
    assert!(!temp.path("pentapro/product/other.md").exists());
    assert_closeout_journal_status(&temp, "demo-multi-01", "applying");
    let _ = fs::remove_file(temp.path("docs/agents/runs/demo/.run.lock"));
    let recovered = recover_closeout(&temp, "demo-multi-01", "rollback");
    assert!(
        recovered.status.success(),
        "{}",
        String::from_utf8_lossy(&recovered.stderr)
    );
    assert_eq!(
        fs::read(temp.path("pentapro/product/features.md")).unwrap(),
        original
    );
    assert!(!temp.path("pentapro/product/other.md").exists());
    assert_closeout_journal_status(&temp, "demo-multi-01", "rolled_back");
    let again = recover_closeout(&temp, "demo-multi-01", "rollback");
    assert!(again.status.success(), "idempotent rollback");
}

#[cfg(unix)]
#[test]
fn closeout_archive_recovery_after_begin_creates_destination() {
    let temp = Temp::new();
    approve(&temp, "demo-approval-01", &["consolidate", "archive"]);
    run_consolidation(&temp, "demo-consol-01", "ENG-017 base\nI7-R1\n");
    let plan = archive_plan(&temp, "demo-archive-01", "completed", "demo-approval-01");
    let out = temp.run_env(
        &[
            "change",
            "archive",
            "--run-id",
            "demo",
            "--input",
            plan.to_str().unwrap(),
            "--project",
            ".",
        ],
        &[("PENTAPRO_TX_TEST_CRASH", "after-journal")],
    );
    assert_eq!(out.status.code(), Some(70));
    assert_closeout_journal_status(&temp, "demo-archive-01", "staged");
    let _ = fs::remove_file(temp.path("docs/agents/runs/demo/.run.lock"));
    let out = temp.run_env(
        &[
            "closeout",
            "recover",
            "--run-id",
            "demo",
            "--transaction",
            "demo-archive-01",
            "--action",
            "complete",
            "--project",
            ".",
        ],
        &[("PENTAPRO_TX_TEST_CRASH", "after-begin")],
    );
    assert_eq!(out.status.code(), Some(70));
    assert_closeout_journal_status(&temp, "demo-archive-01", "applying");
    assert!(
        !temp
            .path("pentapro/changes/archive/2026-12-08_demo")
            .exists()
    );
    let _ = fs::remove_file(temp.path("docs/agents/runs/demo/.run.lock"));
    let recovered = recover_closeout(&temp, "demo-archive-01", "complete");
    assert!(
        recovered.status.success(),
        "{}",
        String::from_utf8_lossy(&recovered.stderr)
    );
    assert!(
        temp.path("pentapro/changes/archive/2026-12-08_demo/change.md")
            .is_file()
    );
    assert!(!temp.path("pentapro/changes/demo").exists());
    assert_closeout_journal_status(&temp, "demo-archive-01", "complete");
}

#[cfg(unix)]
#[test]
fn closeout_recovery_refuses_third_state_and_applied_changes() {
    let temp = Temp::new();
    approve(&temp, "demo-approval-01", &["consolidate"]);
    let out = crash_consolidation(
        &temp,
        "demo-consol-01",
        "ENG-017 base\nI7-R1\n",
        "after-applied-0",
    );
    assert_eq!(out.status.code(), Some(70));
    assert_closeout_journal_status(&temp, "demo-consol-01", "applying");
    let _ = fs::remove_file(temp.path("docs/agents/runs/demo/.run.lock"));
    use std::os::unix::fs::PermissionsExt;
    fs::write(temp.path("pentapro/product/features.md"), "external\n").unwrap();
    fs::set_permissions(
        temp.path("pentapro/product/features.md"),
        fs::Permissions::from_mode(0o600),
    )
    .unwrap();
    let recovered = recover_closeout(&temp, "demo-consol-01", "complete");
    assert_eq!(recovered.status.code(), Some(1));
    assert_eq!(output_error_code(&recovered), "baseline_changed");
    assert_eq!(
        fs::read_to_string(temp.path("pentapro/product/features.md")).unwrap(),
        "external\n"
    );
    assert_eq!(
        fs::metadata(temp.path("pentapro/product/features.md"))
            .unwrap()
            .permissions()
            .mode()
            & 0o777,
        0o600
    );
    assert_closeout_journal_status(&temp, "demo-consol-01", "failed");
    let recovered = recover_closeout(&temp, "demo-consol-01", "rollback");
    assert_eq!(recovered.status.code(), Some(1));
    assert_eq!(output_error_code(&recovered), "transaction_conflict");
    assert_eq!(
        fs::read_to_string(temp.path("pentapro/product/features.md")).unwrap(),
        "external\n"
    );
    assert_eq!(
        fs::metadata(temp.path("pentapro/product/features.md"))
            .unwrap()
            .permissions()
            .mode()
            & 0o777,
        0o600
    );
    assert_closeout_journal_status(&temp, "demo-consol-01", "failed");
}

#[cfg(unix)]
#[test]
fn closeout_move_source_third_state_is_refused() {
    for action in ["complete", "rollback"] {
        let temp = Temp::new();
        approve(&temp, "demo-approval-01", &["consolidate", "archive"]);
        run_consolidation(&temp, "demo-consol-01", "ENG-017 base\nI7-R1\n");
        let plan = archive_plan(&temp, "demo-archive-01", "completed", "demo-approval-01");
        let plan_value: Value = serde_json::from_slice(&fs::read(&plan).unwrap()).unwrap();
        let first_target = plan_value["files"][0]["target"]
            .as_str()
            .unwrap()
            .to_owned();
        let first_hash = plan_value["files"][0]["target_sha256"]
            .as_str()
            .unwrap()
            .to_owned();
        let out = temp.run_env(
            &[
                "change",
                "archive",
                "--run-id",
                "demo",
                "--input",
                plan.to_str().unwrap(),
                "--project",
                ".",
            ],
            &[("PENTAPRO_TX_TEST_CRASH", "after-publish-1000")],
        );
        assert_eq!(out.status.code(), Some(70));
        assert_closeout_journal_status(&temp, "demo-archive-01", "applying");
        let _ = fs::remove_file(temp.path("docs/agents/runs/demo/.run.lock"));
        use std::os::unix::fs::PermissionsExt;
        let source = temp.path("pentapro/changes/demo/change.md");
        fs::write(&source, "external\n").unwrap();
        fs::set_permissions(&source, fs::Permissions::from_mode(0o600)).unwrap();
        let recovered = recover_closeout(&temp, "demo-archive-01", action);
        assert_eq!(recovered.status.code(), Some(1), "action {action}");
        let expected = if action == "complete" {
            "baseline_changed"
        } else {
            "transaction_conflict"
        };
        assert_eq!(output_error_code(&recovered), expected, "action {action}");
        assert_eq!(
            fs::read_to_string(&source).unwrap(),
            "external\n",
            "source bytes action {action}"
        );
        assert_eq!(
            fs::metadata(&source).unwrap().permissions().mode() & 0o777,
            0o600,
            "source mode action {action}"
        );
        let target = temp.path(&first_target);
        assert_eq!(
            sha(&fs::read(&target).unwrap()),
            first_hash,
            "published target bytes action {action}"
        );
        assert_closeout_journal_status(
            &temp,
            "demo-archive-01",
            if action == "complete" {
                "failed"
            } else {
                "applying"
            },
        );
    }
}
