// I8 integration tests exercise Unix permissions, symlinks and file modes.
#![cfg(unix)]

use serde_json::Value;
use sha2::{Digest, Sha256};
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::sync::atomic::{AtomicU64, Ordering};

static NEXT: AtomicU64 = AtomicU64::new(0);

struct Temp(PathBuf);

impl Temp {
    fn new() -> Self {
        let path = std::env::temp_dir().join(format!(
            "pentapro-i8-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        let _ = fs::remove_dir_all(&path);
        fs::create_dir_all(&path).unwrap();
        let temp = Self(path);
        temp.git(&["init", "-q", "-b", "main"]);
        temp.git(&["config", "user.email", "test@example.com"]);
        temp.git(&["config", "user.name", "Test"]);
        fs::write(temp.path().join("README.md"), "seed\n").unwrap();
        temp.git(&["add", "README.md"]);
        temp.git(&["commit", "-qm", "seed"]);
        temp
    }

    fn path(&self) -> &Path {
        &self.0
    }

    fn join(&self, relative: &str) -> PathBuf {
        self.0.join(relative)
    }

    fn write(&self, relative: &str, bytes: &str) {
        let path = self.join(relative);
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).unwrap();
        }
        fs::write(path, bytes).unwrap();
    }

    fn read(&self, relative: &str) -> String {
        fs::read_to_string(self.join(relative)).unwrap()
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

    fn head(&self) -> String {
        let output = Command::new("git")
            .args(["rev-parse", "HEAD"])
            .current_dir(&self.0)
            .output()
            .unwrap();
        String::from_utf8(output.stdout).unwrap().trim().to_owned()
    }
}

impl Drop for Temp {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn run(dir: &Path, args: &[&str]) -> Output {
    run_env(dir, args, &[])
}

fn run_env(dir: &Path, args: &[&str], envs: &[(&str, &str)]) -> Output {
    let mut command = Command::new(env!("CARGO_BIN_EXE_pro5"));
    command
        .current_dir(dir)
        .env("OPENSPEC_TELEMETRY", "0")
        .env("OPENSPEC_NO_UPDATE_CHECK", "1")
        .env("OPENSPEC_NO_COMPLETIONS", "1")
        .args(args);
    for (key, value) in envs {
        command.env(key, value);
    }
    command.output().unwrap()
}

fn envelope(output: &Output) -> Value {
    serde_json::from_slice(&output.stdout).unwrap_or_else(|_| {
        panic!(
            "invalid JSON: {} / {}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        )
    })
}

fn error_code(output: &Output) -> String {
    let value: Value = serde_json::from_slice(&output.stderr).unwrap_or_else(|_| {
        panic!(
            "invalid error JSON: {}",
            String::from_utf8_lossy(&output.stderr)
        )
    });
    value["error"]["code"]
        .as_str()
        .unwrap_or_default()
        .to_owned()
}

fn sha256(bytes: &[u8]) -> String {
    let digest = Sha256::digest(bytes);
    let mut out = String::new();
    for byte in digest {
        out.push_str(&format!("{byte:02x}"));
    }
    out
}

#[test]
fn host_inventory_parses_and_preserves_declarations() {
    let temp = Temp::new();
    temp.write(
        ".opencode/agents/factory_spec.md",
        "---\nname: factory_spec\ndescription: spec role\nmodel: custom-model\nmodel_reasoning_effort: high\ntools:\n  - Read\n  - Write\npermission:\n  edit: allow\n---\ninstructions\n",
    );
    temp.write(
        ".github/agents/factory-spec.agent.md",
        "---\nname: factory-spec\nmode: primary\n---\nbody\n",
    );
    temp.write(
        ".codex/agents/factory-spec.toml",
        "name = \"factory-spec\"\nmodel = \"o3\"\n",
    );
    let output = run(temp.path(), &["host", "inventory", "--json"]);
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let data = envelope(&output);
    assert_eq!(data["data"]["capability"], "unverified");
    assert_eq!(data["data"]["profile_count"], 3);
    let hosts = data["data"]["hosts"].as_array().unwrap();
    let opencode = hosts
        .iter()
        .find(|host| host["host"] == "opencode")
        .unwrap();
    let profile = &opencode["profiles"][0];
    assert_eq!(profile["role"], "factory-spec");
    assert_eq!(profile["declared"]["model"], "custom-model");
    assert_eq!(profile["declared"]["model_reasoning_effort"], "high");
    assert_eq!(
        profile["declared"]["tools"],
        serde_json::json!(["Read", "Write"])
    );
    assert_eq!(
        profile["declared"]["permission"],
        serde_json::json!(["edit"])
    );
    assert!(profile["instructions_bytes"].as_u64().unwrap() > 0);
    assert_eq!(profile["capability"], "unverified");
    let text = String::from_utf8_lossy(&output.stdout);
    assert!(!text.contains("instructions\n"), "instruction text leaked");
}

#[test]
fn host_diagnose_reports_missing_roles_and_strict_exit() {
    let temp = Temp::new();
    temp.write(
        ".claude/agents/factory-spec.md",
        "---\nname: factory-spec\n---\nbody\n",
    );
    let relaxed = run(temp.path(), &["host", "diagnose", "--json"]);
    assert!(relaxed.status.success());
    let data = envelope(&relaxed);
    let missing = data["data"]["missing_roles"].as_array().unwrap();
    assert!(missing.iter().any(|role| role == "factory-shipper"));
    let strict = run(temp.path(), &["host", "diagnose", "--json", "--strict"]);
    assert_eq!(strict.status.code(), Some(1));
    let human = run(temp.path(), &["host", "diagnose"]);
    let text = String::from_utf8_lossy(&human.stdout);
    assert!(
        text.contains("[factory-shipper]"),
        "human findings must name the role: {text}"
    );
}

#[test]
fn host_reports_unsafe_profiles_without_aborting() {
    let temp = Temp::new();
    fs::create_dir_all(temp.join(".claude/agents")).unwrap();
    let real = temp.join("real.md");
    fs::write(&real, "---\nname: factory-spec\n---\nbody\n").unwrap();
    std::os::unix::fs::symlink(&real, temp.join(".claude/agents/factory-spec.md")).unwrap();
    let output = run(temp.path(), &["host", "inventory", "--json"]);
    assert!(output.status.success());
    let data = envelope(&output);
    let hosts = data["data"]["hosts"].as_array().unwrap();
    let claude = hosts
        .iter()
        .find(|host| host["host"] == "claude-code")
        .unwrap();
    assert_eq!(claude["profiles"][0]["status"], "invalid");
}

#[test]
fn bundle_inventory_is_usable_as_manifest_and_verify_detects_drift() {
    let temp = Temp::new();
    temp.write(
        ".agents/skills/demo/SKILL.md",
        "---\nname: demo\ndescription: Demo skill\nmetadata:\n  version: 1.0.0\n---\n# Demo\n",
    );
    temp.write(".agents/skills/demo/LICENSE", "MIT\n");
    temp.write(".agents/skills/demo/references/notes.md", "notes\n");
    temp.write(".agents/skills/demo/scripts/run.sh", "#!/bin/sh\n");
    let inventory = run(
        temp.path(),
        &[
            "bundle",
            "inventory",
            "--bundle",
            ".agents/skills",
            "--json",
        ],
    );
    assert!(inventory.status.success());
    let data = envelope(&inventory);
    let kinds: Vec<&str> = data["data"]["files"]
        .as_array()
        .unwrap()
        .iter()
        .map(|file| file["kind"].as_str().unwrap())
        .collect();
    assert!(kinds.contains(&"skill"));
    assert!(kinds.contains(&"license"));
    assert!(kinds.contains(&"reference"));
    assert!(kinds.contains(&"script"));
    assert_eq!(data["data"]["findings"], serde_json::json!([]));
    let manifest = temp.join("manifest.json");
    fs::write(&manifest, serde_json::to_vec_pretty(&data["data"]).unwrap()).unwrap();
    let verify = run(
        temp.path(),
        &[
            "bundle",
            "verify",
            "--bundle",
            ".agents/skills",
            "--manifest",
            manifest.to_str().unwrap(),
            "--json",
        ],
    );
    assert!(
        verify.status.success(),
        "{}",
        String::from_utf8_lossy(&verify.stderr)
    );
    assert_eq!(envelope(&verify)["data"]["findings"], serde_json::json!([]));
    temp.write(".agents/skills/demo/references/notes.md", "changed\n");
    let drifted = run(
        temp.path(),
        &[
            "bundle",
            "verify",
            "--bundle",
            ".agents/skills",
            "--manifest",
            manifest.to_str().unwrap(),
            "--json",
            "--strict",
        ],
    );
    assert_eq!(drifted.status.code(), Some(1));
    let data = envelope(&drifted);
    let findings = data["data"]["findings"].as_array().unwrap();
    assert!(
        findings
            .iter()
            .any(|finding| finding["code"] == "changed_file")
    );
}

#[test]
fn lessons_check_reports_fields_and_aliases() {
    let temp = Temp::new();
    temp.write(
        "docs/agents/lessons.md",
        "## LL-001 — Valid entry\n\n- ID and date: LL-001, 2026-12-08.\n- Source role/task: factory-spec, review.\n- Context: local.\n- Observation/evidence: evidence.md.\n- Observation/cause/confidence: confirmed local cause.\n- Correction/result: fixed.\n- Proposed prevention and applicability limits: guard.\n- Limits/status: proposed\n- Next verification: rerun.\n\n```\n## LL-999 — Fenced\n```\n\n## LL-002 — Legacy entry\n\n- Date: 2026-12-09.\n",
    );
    fs::write(temp.join("evidence.md"), "evidence\n").unwrap();
    let output = run(
        temp.path(),
        &[
            "lessons",
            "check",
            "--lessons",
            "docs/agents/lessons.md",
            "--json",
        ],
    );
    assert!(output.status.success());
    let data = envelope(&output);
    assert_eq!(data["data"]["entry_count"], 2);
    let findings = data["data"]["findings"].as_array().unwrap();
    assert!(
        !findings
            .iter()
            .any(|finding| finding["message"].as_str().unwrap().contains("LL-001"))
    );
    assert!(
        findings
            .iter()
            .any(|finding| finding["message"].as_str().unwrap().contains("LL-002"))
    );
}

#[test]
fn lessons_candidates_validate_and_detect_conflicts() {
    let temp = Temp::new();
    fs::write(temp.join("evidence.md"), "evidence\n").unwrap();
    let candidate = serde_json::json!({
        "schema_version": 1,
        "candidate_id": "lesson-01",
        "source_role": "factory-reviewer",
        "task_id": "review-01",
        "context": "ctx",
        "evidence": ["evidence.md"],
        "cause": "confirmed cause",
        "cause_confidence": "confirmed",
        "unknown_cause": false,
        "correction_result": "fixed",
        "prevention": "guard",
        "limits": "local",
        "next_check": "rerun",
        "status": "proposed",
        "pdsa": {"attempts": 1, "outcome": "succeeded", "stop_reason": null}
    });
    let path = temp.join("candidates.json");
    fs::write(&path, serde_json::to_vec(&candidate).unwrap()).unwrap();
    let output = run(
        temp.path(),
        &[
            "lessons",
            "candidates",
            "--input",
            path.to_str().unwrap(),
            "--json",
        ],
    );
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let data = envelope(&output);
    assert_eq!(data["data"]["accepted"], serde_json::json!(["lesson-01"]));
    let mut conflicting = candidate.clone();
    conflicting["context"] = serde_json::json!("different");
    fs::write(
        &path,
        serde_json::to_vec(&[candidate, conflicting]).unwrap(),
    )
    .unwrap();
    let output = run(
        temp.path(),
        &[
            "lessons",
            "candidates",
            "--input",
            path.to_str().unwrap(),
            "--json",
        ],
    );
    assert_eq!(output.status.code(), Some(1));
    assert_eq!(error_code(&output), "conflict");
}

#[test]
fn profile_resolve_enforces_mandatory_checks() {
    let temp = Temp::new();
    let valid = serde_json::json!({
        "schema_version": 1,
        "profile_id": "delivery",
        "mode": "sdd",
        "required_checks": ["source-tests"],
        "optional_checks": ["performance"],
        "attempt_limit": 2
    });
    let path = temp.join("policy.json");
    fs::write(&path, serde_json::to_vec(&valid).unwrap()).unwrap();
    let output = run(
        temp.path(),
        &[
            "profile",
            "resolve",
            "--input",
            path.to_str().unwrap(),
            "--json",
        ],
    );
    assert!(output.status.success());
    let data = envelope(&output);
    let required: Vec<&str> = data["data"]["required_checks"]
        .as_array()
        .unwrap()
        .iter()
        .map(|item| item.as_str().unwrap())
        .collect();
    for check in [
        "scope",
        "checks",
        "developer-acceptance",
        "spec-review",
        "verification",
        "independent-review",
    ] {
        assert!(required.contains(&check), "missing {check}");
    }
    let weakening = serde_json::json!({
        "schema_version": 1,
        "profile_id": "delivery",
        "mode": "sdd",
        "required_checks": [],
        "optional_checks": ["independent-review"],
        "attempt_limit": 2
    });
    fs::write(&path, serde_json::to_vec(&weakening).unwrap()).unwrap();
    let output = run(
        temp.path(),
        &[
            "profile",
            "resolve",
            "--input",
            path.to_str().unwrap(),
            "--json",
        ],
    );
    assert_eq!(output.status.code(), Some(1));
    assert_eq!(error_code(&output), "policy_invalid");
}

#[test]
fn metrics_record_is_idempotent_and_summary_is_numeric_only() {
    let temp = Temp::new();
    fs::create_dir_all(temp.join("docs/agents/runs/demo")).unwrap();
    fs::write(temp.join("docs/agents/runs/demo/run.json"), "{}\n").unwrap();
    let records = serde_json::json!([
        {
            "schema_version": 1,
            "metric_id": "m-01",
            "run_id": "demo",
            "role": "factory-implementer",
            "phase": "implementation",
            "metric": "duration_ms",
            "value": 1200,
            "unit": "ms",
            "source": "observed",
            "coverage": "complete",
            "recorded_at": "2026-12-08T12:00:00+00:00"
        },
        {
            "schema_version": 1,
            "metric_id": "m-02",
            "run_id": "demo",
            "role": "factory-implementer",
            "phase": "implementation",
            "metric": "duration_ms",
            "value": null,
            "unit": "ms",
            "source": "unknown",
            "coverage": "none",
            "recorded_at": "2026-12-08T12:00:01+00:00"
        }
    ]);
    let path = temp.join("metrics.json");
    fs::write(&path, serde_json::to_vec(&records).unwrap()).unwrap();
    let first = run(
        temp.path(),
        &[
            "metrics",
            "record",
            "--run",
            "demo",
            "--input",
            path.to_str().unwrap(),
            "--json",
        ],
    );
    assert!(
        first.status.success(),
        "{}",
        String::from_utf8_lossy(&first.stderr)
    );
    assert_eq!(
        envelope(&first)["data"]["appended"],
        serde_json::json!(["m-01", "m-02"])
    );
    let retry = run(
        temp.path(),
        &[
            "metrics",
            "record",
            "--run",
            "demo",
            "--input",
            path.to_str().unwrap(),
            "--json",
        ],
    );
    assert!(retry.status.success());
    assert_eq!(
        envelope(&retry)["data"]["skipped"],
        serde_json::json!(["m-01", "m-02"])
    );
    let summary = run(
        temp.path(),
        &["metrics", "summarize", "--run", "demo", "--json"],
    );
    let data = envelope(&summary);
    assert_eq!(data["data"]["records"], 2);
    assert_eq!(data["data"]["unknown_count"], 1);
    let group = &data["data"]["groups"][0];
    assert_eq!(group["sum"], 1200);
    assert_eq!(group["unknown_count"], 1);
    fs::create_dir_all(temp.join("docs/agents/runs/empty")).unwrap();
    fs::write(temp.join("docs/agents/runs/empty/run.json"), "{}\n").unwrap();
    let empty = run(
        temp.path(),
        &["metrics", "summarize", "--run", "empty", "--json"],
    );
    assert!(empty.status.success());
    let data = envelope(&empty);
    assert_eq!(data["data"]["records"], 0);
    assert_eq!(data["data"]["coverage"], "none");
}

fn plan_value(
    temp: &Temp,
    run_id: &str,
    snapshot: &str,
    create: serde_json::Value,
    lines: serde_json::Value,
) -> serde_json::Value {
    serde_json::json!({
        "schema_version": 1,
        "plan_id": "setup-01",
        "run_id": run_id,
        "host": "opencode",
        "route": "plugin",
        "snapshot": {"fingerprint": snapshot, "head": temp.head()},
        "decisions": {
            "readme": "preserve",
            "license": "preserve",
            "agents_md": "preserve",
            "claude_md": "preserve"
        },
        "create": create,
        "ensure_lines": [
            {"path": ".gitignore", "lines": lines}
        ],
        "preserve": [
            {"path": "README.md", "reason": "existing"}
        ],
        "manual": [
            {"path": "AGENTS.md", "reason": "explicit merge"}
        ]
    })
}

fn seed_setup_project(temp: &Temp) {
    fs::create_dir_all(temp.join("docs/agents/runs/demo")).unwrap();
    fs::write(temp.join("docs/agents/runs/demo/run.json"), "{}\n").unwrap();
    temp.write("LICENSE", "MIT\n");
    temp.write("AGENTS.md", "instructions\n");
    temp.write("CLAUDE.md", "instructions\n");
    temp.write("docs/agents/templates/notes.md", "notes\n");
    temp.write(".gitignore", "target\n");
}

struct Scratch(PathBuf);

impl Scratch {
    fn new() -> Self {
        let path = std::env::temp_dir().join(format!(
            "pentapro-i8-scratch-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        let _ = fs::remove_dir_all(&path);
        fs::create_dir_all(&path).unwrap();
        Self(path)
    }

    fn join(&self, name: &str) -> PathBuf {
        self.0.join(name)
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn write_plan(temp: &Temp, plan: &serde_json::Value, path: &Path) {
    fs::write(path, serde_json::to_vec_pretty(plan).unwrap()).unwrap();
    let _ = temp;
}

fn write_auth(temp: &Temp, snapshot: &str, plan_sha: &str, path: &Path, paths: serde_json::Value) {
    let auth = serde_json::json!({
        "schema_version": 1,
        "authorization_id": "setup-auth-01",
        "run_id": "demo",
        "kind": "setup",
        "authority": "test authorization",
        "snapshot": {"fingerprint": snapshot, "head": temp.head()},
        "paths": paths,
        "plan_sha256": plan_sha,
        "recorded_at": "2026-12-08T12:00:00+00:00"
    });
    fs::write(path, serde_json::to_vec_pretty(&auth).unwrap()).unwrap();
}

#[test]
fn setup_plan_apply_idempotency_and_authorization() {
    let temp = Temp::new();
    seed_setup_project(&temp);
    let scratch = Scratch::new();
    let plan_path = scratch.join("plan.json");
    let auth_path = scratch.join("auth.json");
    let create = serde_json::json!([{
        "path": "docs/agents/setup-notes.md",
        "source": "docs/agents/templates/notes.md",
        "sha256": sha256(b"notes\n")
    }]);
    let mut plan = plan_value(
        &temp,
        "demo",
        &"0".repeat(64),
        create.clone(),
        serde_json::json!([".agents/", ".opencode/"]),
    );
    write_plan(&temp, &plan, &plan_path);
    let first = run(
        temp.path(),
        &[
            "setup",
            "plan",
            "--plan",
            plan_path.to_str().unwrap(),
            "--json",
        ],
    );
    assert!(first.status.success());
    let data = envelope(&first);
    let source = data["data"]["current_source"].as_str().unwrap().to_owned();
    assert!(
        data["data"]["findings"]
            .as_array()
            .unwrap()
            .iter()
            .any(|finding| finding["code"] == "snapshot_stale")
    );
    plan["snapshot"]["fingerprint"] = serde_json::json!(source);
    write_plan(&temp, &plan, &plan_path);
    let planned = run(
        temp.path(),
        &[
            "setup",
            "plan",
            "--plan",
            plan_path.to_str().unwrap(),
            "--json",
        ],
    );
    assert!(planned.status.success());
    let data = envelope(&planned);
    assert_eq!(data["data"]["findings"], serde_json::json!([]));
    let plan_sha = data["data"]["plan_sha256"].as_str().unwrap().to_owned();
    write_auth(
        &temp,
        &source,
        &plan_sha,
        &auth_path,
        serde_json::json!(["docs", ".gitignore"]),
    );
    let apply = run(
        temp.path(),
        &[
            "setup",
            "apply",
            "--plan",
            plan_path.to_str().unwrap(),
            "--authorization",
            auth_path.to_str().unwrap(),
            "--json",
        ],
    );
    assert!(
        apply.status.success(),
        "{}",
        String::from_utf8_lossy(&apply.stderr)
    );
    assert_eq!(temp.read("docs/agents/setup-notes.md"), "notes\n");
    assert_eq!(temp.read(".gitignore"), "target\n.agents/\n.opencode/\n");
    let retry = run(
        temp.path(),
        &[
            "setup",
            "apply",
            "--plan",
            plan_path.to_str().unwrap(),
            "--authorization",
            auth_path.to_str().unwrap(),
            "--json",
        ],
    );
    assert!(retry.status.success());
    assert_eq!(envelope(&retry)["data"]["idempotent"], true);
    let journal = temp.read("docs/agents/runs/demo/setup/setup-01/journal.json");
    assert!(journal.contains("\"status\":\"complete\""));
    assert!(journal.contains("result_snapshot"));
}

#[test]
fn setup_plan_rejects_unknown_fields_and_inconsistent_decisions() {
    let temp = Temp::new();
    seed_setup_project(&temp);
    let scratch = Scratch::new();
    let plan_path = scratch.join("plan.json");
    let mut plan = plan_value(
        &temp,
        "demo",
        &"0".repeat(64),
        serde_json::json!([]),
        serde_json::json!([]),
    );
    plan["unexpected"] = serde_json::json!(true);
    write_plan(&temp, &plan, &plan_path);
    let output = run(
        temp.path(),
        &[
            "setup",
            "plan",
            "--plan",
            plan_path.to_str().unwrap(),
            "--json",
        ],
    );
    assert_eq!(output.status.code(), Some(1));
    assert_eq!(error_code(&output), "plan_invalid");
    let mut plan = plan_value(
        &temp,
        "demo",
        &"0".repeat(64),
        serde_json::json!([]),
        serde_json::json!([]),
    );
    plan["decisions"]["readme"] = serde_json::json!("create");
    write_plan(&temp, &plan, &plan_path);
    let output = run(
        temp.path(),
        &[
            "setup",
            "plan",
            "--plan",
            plan_path.to_str().unwrap(),
            "--json",
        ],
    );
    assert_eq!(output.status.code(), Some(1));
    assert_eq!(error_code(&output), "plan_invalid");
}

#[test]
fn setup_failed_apply_requires_explicit_rollback() {
    let temp = Temp::new();
    seed_setup_project(&temp);
    temp.write("docs/agents/templates/ok.md", "ok\n");
    temp.write("docs/agents/templates/blocked.md", "blocked\n");
    temp.write("docs/agents/locked/keep.txt", "keep\n");
    let locked = temp.join("docs/agents/locked");
    fs::set_permissions(&locked, fs::Permissions::from_mode(0o500)).unwrap();
    let scratch = Scratch::new();
    let plan_path = scratch.join("plan.json");
    let auth_path = scratch.join("auth.json");
    let create = serde_json::json!([
        {
            "path": "docs/agents/ok.md",
            "source": "docs/agents/templates/ok.md",
            "sha256": sha256(b"ok\n")
        },
        {
            "path": "docs/agents/locked/inner.md",
            "source": "docs/agents/templates/blocked.md",
            "sha256": sha256(b"blocked\n")
        }
    ]);
    let plan = plan_value(
        &temp,
        "demo",
        &"0".repeat(64),
        create,
        serde_json::json!(["ignored/"]),
    );
    write_plan(&temp, &plan, &plan_path);
    let planned = run(
        temp.path(),
        &[
            "setup",
            "plan",
            "--plan",
            plan_path.to_str().unwrap(),
            "--json",
        ],
    );
    assert!(
        planned.status.success(),
        "{}",
        String::from_utf8_lossy(&planned.stderr)
    );
    let data = envelope(&planned);
    let source = data["data"]["current_source"].as_str().unwrap().to_owned();
    let _ = data["data"]["plan_sha256"].as_str();
    let mut plan: serde_json::Value =
        serde_json::from_slice(&fs::read(&plan_path).unwrap()).unwrap();
    plan["snapshot"]["fingerprint"] = serde_json::json!(source);
    write_plan(&temp, &plan, &plan_path);
    let replanned = run(
        temp.path(),
        &[
            "setup",
            "plan",
            "--plan",
            plan_path.to_str().unwrap(),
            "--json",
        ],
    );
    let data = envelope(&replanned);
    let plan_sha = data["data"]["plan_sha256"].as_str().unwrap().to_owned();
    write_auth(
        &temp,
        &source,
        &plan_sha,
        &auth_path,
        serde_json::json!(["docs", ".gitignore"]),
    );
    let apply = run(
        temp.path(),
        &[
            "setup",
            "apply",
            "--plan",
            plan_path.to_str().unwrap(),
            "--authorization",
            auth_path.to_str().unwrap(),
            "--json",
        ],
    );
    assert_eq!(apply.status.code(), Some(1));
    assert!(temp.join("docs/agents/ok.md").is_file());
    let journal = temp.read("docs/agents/runs/demo/setup/setup-01/journal.json");
    assert!(journal.contains("\"failed\""));
    let recover = run(
        temp.path(),
        &[
            "setup",
            "recover",
            "--run",
            "demo",
            "--transaction",
            "setup-01",
            "--action",
            "rollback",
            "--authorization",
            auth_path.to_str().unwrap(),
            "--json",
        ],
    );
    assert!(
        recover.status.success(),
        "{}",
        String::from_utf8_lossy(&recover.stderr)
    );
    let data = envelope(&recover);
    assert_eq!(data["data"]["status"], "rolled_back");
    assert!(!temp.join("docs/agents/ok.md").exists());
    fs::set_permissions(&locked, fs::Permissions::from_mode(0o755)).unwrap();
    let reuse = run(
        temp.path(),
        &[
            "setup",
            "apply",
            "--plan",
            plan_path.to_str().unwrap(),
            "--authorization",
            auth_path.to_str().unwrap(),
            "--json",
        ],
    );
    assert_eq!(reuse.status.code(), Some(1));
    assert_eq!(error_code(&reuse), "conflict");
}

#[test]
fn host_rejects_symlinked_catalog_parent() {
    let temp = Temp::new();
    let outside = Scratch::new();
    fs::create_dir_all(outside.join("agents")).unwrap();
    fs::write(
        outside.join("agents/factory-spec.md"),
        "---\nname: factory-spec\nmodel: OUTSIDE-SECRET\n---\nbody\n",
    )
    .unwrap();
    std::os::unix::fs::symlink(&outside.0, temp.join(".claude")).unwrap();
    let output = run(temp.path(), &["host", "inventory", "--json"]);
    assert!(output.status.success());
    let data = envelope(&output);
    let text = String::from_utf8_lossy(&output.stdout);
    assert!(!text.contains("OUTSIDE-SECRET"));
    assert!(
        data["data"]["findings"]
            .as_array()
            .unwrap()
            .iter()
            .any(|finding| finding["code"] == "unsafe_path")
    );
}

#[test]
fn host_multiline_recognized_value_is_unknown() {
    let temp = Temp::new();
    temp.write(
        ".opencode/agents/factory-spec.md",
        "---\nname: factory-spec\nmodel: |\n  line-one\n  line-two\n---\nbody\n",
    );
    let output = run(temp.path(), &["host", "inventory", "--json"]);
    assert!(output.status.success());
    let data = envelope(&output);
    let profile = &data["data"]["hosts"][4]["profiles"][0];
    assert_eq!(profile["declared"]["model"], serde_json::Value::Null);
}

#[test]
fn metrics_rejects_symlinked_run_and_observed_null() {
    let temp = Temp::new();
    let outside = Scratch::new();
    fs::create_dir_all(outside.0.clone()).unwrap();
    fs::write(outside.join("run.json"), "{}\n").unwrap();
    fs::create_dir_all(temp.join("docs/agents/runs")).unwrap();
    std::os::unix::fs::symlink(&outside.0, temp.join("docs/agents/runs/demo")).unwrap();
    let record = serde_json::json!({
        "schema_version": 1,
        "metric_id": "m-01",
        "run_id": "demo",
        "role": "factory-implementer",
        "phase": "implementation",
        "metric": "duration_ms",
        "value": 10,
        "unit": "ms",
        "source": "observed",
        "coverage": "complete",
        "recorded_at": "2026-12-08T12:00:00+00:00"
    });
    let path = temp.join("record.json");
    fs::write(&path, serde_json::to_vec(&record).unwrap()).unwrap();
    let output = run(
        temp.path(),
        &[
            "metrics",
            "record",
            "--run",
            "demo",
            "--input",
            path.to_str().unwrap(),
            "--json",
        ],
    );
    assert_eq!(output.status.code(), Some(1));
    assert_eq!(error_code(&output), "unsafe_path");
    assert!(!outside.join("metrics.jsonl").exists());

    let real = Temp::new();
    fs::create_dir_all(real.join("docs/agents/runs/demo")).unwrap();
    fs::write(real.join("docs/agents/runs/demo/run.json"), "{}\n").unwrap();
    let mut invalid = record.clone();
    invalid["run_id"] = serde_json::json!("demo");
    invalid["value"] = serde_json::Value::Null;
    fs::write(&path, serde_json::to_vec(&invalid).unwrap()).unwrap();
    let output = run(
        real.path(),
        &[
            "metrics",
            "record",
            "--run",
            "demo",
            "--input",
            path.to_str().unwrap(),
            "--json",
        ],
    );
    assert_eq!(output.status.code(), Some(1));
    assert_eq!(error_code(&output), "invalid_content");
}

#[test]
fn metrics_rejects_inconsistent_source_value_coverage() {
    let temp = Temp::new();
    fs::create_dir_all(temp.join("docs/agents/runs/demo")).unwrap();
    fs::write(temp.join("docs/agents/runs/demo/run.json"), "{}\n").unwrap();
    let base = serde_json::json!({
        "schema_version": 1,
        "metric_id": "m-01",
        "run_id": "demo",
        "role": "factory-implementer",
        "phase": "implementation",
        "metric": "duration_ms",
        "value": 10,
        "unit": "ms",
        "source": "observed",
        "coverage": "complete",
        "recorded_at": "2026-12-08T12:00:00+00:00"
    });
    let path = temp.join("record.json");
    for (label, source, value, coverage) in [
        (
            "unknown complete",
            "unknown",
            serde_json::Value::Null,
            "complete",
        ),
        (
            "unknown partial",
            "unknown",
            serde_json::Value::Null,
            "partial",
        ),
        ("numeric none", "observed", serde_json::json!(10), "none"),
        ("reported none", "reported", serde_json::json!(10), "none"),
    ] {
        let mut record = base.clone();
        record["source"] = serde_json::json!(source);
        record["value"] = value;
        record["coverage"] = serde_json::json!(coverage);
        fs::write(&path, serde_json::to_vec(&record).unwrap()).unwrap();
        let output = run(
            temp.path(),
            &[
                "metrics",
                "record",
                "--run",
                "demo",
                "--input",
                path.to_str().unwrap(),
                "--json",
            ],
        );
        assert_eq!(output.status.code(), Some(1), "{label}");
        assert_eq!(error_code(&output), "invalid_content", "{label}");
    }
    assert!(
        !temp.join("docs/agents/runs/demo/metrics.jsonl").exists(),
        "rejected records must not append a ledger"
    );
}

#[test]
fn setup_rejects_symlinked_target_parent() {
    let temp = Temp::new();
    seed_setup_project(&temp);
    let outside = Scratch::new();
    std::os::unix::fs::symlink(&outside.0, temp.join("linkdir")).unwrap();
    let scratch = Scratch::new();
    let plan_path = scratch.join("plan.json");
    let create = serde_json::json!([{
        "path": "linkdir/evil.md",
        "source": "docs/agents/templates/notes.md",
        "sha256": sha256(b"notes\n")
    }]);
    let plan = plan_value(
        &temp,
        "demo",
        &"0".repeat(64),
        create,
        serde_json::json!(["linkdir"]),
    );
    write_plan(&temp, &plan, &plan_path);
    let output = run(
        temp.path(),
        &[
            "setup",
            "plan",
            "--plan",
            plan_path.to_str().unwrap(),
            "--json",
        ],
    );
    assert_eq!(output.status.code(), Some(1));
    assert_eq!(error_code(&output), "unsafe_path");
    assert!(!outside.join("evil.md").exists());
}

#[test]
fn setup_rollback_refuses_tampered_create_target() {
    let temp = Temp::new();
    seed_setup_project(&temp);
    temp.write("docs/agents/templates/ok.md", "ok\n");
    temp.write("docs/agents/templates/blocked.md", "blocked\n");
    temp.write("docs/agents/locked/keep.txt", "keep\n");
    let locked = temp.join("docs/agents/locked");
    fs::set_permissions(&locked, fs::Permissions::from_mode(0o500)).unwrap();
    let scratch = Scratch::new();
    let plan_path = scratch.join("plan.json");
    let auth_path = scratch.join("auth.json");
    let create = serde_json::json!([
        {"path": "docs/agents/ok.md", "source": "docs/agents/templates/ok.md", "sha256": sha256(b"ok\n")},
        {"path": "docs/agents/locked/inner.md", "source": "docs/agents/templates/blocked.md", "sha256": sha256(b"blocked\n")}
    ]);
    let plan = plan_value(
        &temp,
        "demo",
        &"0".repeat(64),
        create,
        serde_json::json!(["ignored/"]),
    );
    write_plan(&temp, &plan, &plan_path);
    let planned = run(
        temp.path(),
        &[
            "setup",
            "plan",
            "--plan",
            plan_path.to_str().unwrap(),
            "--json",
        ],
    );
    let data = envelope(&planned);
    let source = data["data"]["current_source"].as_str().unwrap().to_owned();
    let mut plan: serde_json::Value =
        serde_json::from_slice(&fs::read(&plan_path).unwrap()).unwrap();
    plan["snapshot"]["fingerprint"] = serde_json::json!(source);
    write_plan(&temp, &plan, &plan_path);
    let replanned = run(
        temp.path(),
        &[
            "setup",
            "plan",
            "--plan",
            plan_path.to_str().unwrap(),
            "--json",
        ],
    );
    let plan_sha = envelope(&replanned)["data"]["plan_sha256"]
        .as_str()
        .unwrap()
        .to_owned();
    write_auth(
        &temp,
        &source,
        &plan_sha,
        &auth_path,
        serde_json::json!(["docs", ".gitignore"]),
    );
    let apply = run(
        temp.path(),
        &[
            "setup",
            "apply",
            "--plan",
            plan_path.to_str().unwrap(),
            "--authorization",
            auth_path.to_str().unwrap(),
            "--json",
        ],
    );
    assert_eq!(apply.status.code(), Some(1));
    assert_eq!(temp.read("docs/agents/ok.md"), "ok\n");
    temp.write("docs/agents/ok.md", "tampered\n");
    let rollback = run(
        temp.path(),
        &[
            "setup",
            "recover",
            "--run",
            "demo",
            "--transaction",
            "setup-01",
            "--action",
            "rollback",
            "--authorization",
            auth_path.to_str().unwrap(),
            "--json",
        ],
    );
    assert_eq!(rollback.status.code(), Some(1));
    assert_eq!(error_code(&rollback), "conflict");
    assert_eq!(temp.read("docs/agents/ok.md"), "tampered\n");
    fs::set_permissions(&locked, fs::Permissions::from_mode(0o755)).unwrap();
}

#[test]
fn lessons_candidates_strict_rejects_invalid_and_profile_cost_is_strict() {
    let temp = Temp::new();
    fs::write(temp.join("evidence.md"), "evidence\n").unwrap();
    let invalid = serde_json::json!([{
        "schema_version": 1,
        "candidate_id": "lesson-01",
        "source_role": "factory-reviewer",
        "task_id": "review-01",
        "context": "ctx",
        "evidence": ["evidence.md"],
        "cause": "unknown",
        "cause_confidence": "unknown",
        "unknown_cause": false,
        "correction_result": "fixed",
        "prevention": "guard",
        "limits": "local",
        "next_check": "rerun",
        "status": "proposed",
        "pdsa": {"attempts": 3, "outcome": "succeeded", "stop_reason": null}
    }]);
    let path = temp.join("candidates.json");
    fs::write(&path, serde_json::to_vec(&invalid).unwrap()).unwrap();
    let relaxed = run(
        temp.path(),
        &[
            "lessons",
            "candidates",
            "--input",
            path.to_str().unwrap(),
            "--json",
        ],
    );
    assert!(relaxed.status.success());
    let strict = run(
        temp.path(),
        &[
            "lessons",
            "candidates",
            "--input",
            path.to_str().unwrap(),
            "--json",
            "--strict",
        ],
    );
    assert_eq!(strict.status.code(), Some(1));

    let policy = serde_json::json!({
        "schema_version": 1,
        "profile_id": "delivery",
        "mode": "vibe",
        "required_checks": [],
        "optional_checks": [],
        "attempt_limit": 1,
        "cost_limit": {"unit": "tokens", "value": 10, "extra": "x"}
    });
    let policy_path = temp.join("policy.json");
    fs::write(&policy_path, serde_json::to_vec(&policy).unwrap()).unwrap();
    let output = run(
        temp.path(),
        &[
            "profile",
            "resolve",
            "--input",
            policy_path.to_str().unwrap(),
            "--json",
        ],
    );
    assert_eq!(output.status.code(), Some(1));
    assert_eq!(error_code(&output), "policy_invalid");
}

#[test]
fn usage_errors_use_the_native_envelope_with_json() {
    let temp = Temp::new();
    let output = run(temp.path(), &["profile", "resolve", "--json"]);
    assert_eq!(output.status.code(), Some(2));
    let value: Value = serde_json::from_slice(&output.stderr).unwrap();
    assert_eq!(value["error"]["code"], "usage_error");
}

#[test]
fn setup_apply_and_recover_reject_symlinked_run_directory() {
    let temp = Temp::new();
    seed_setup_project(&temp);
    let outside = Scratch::new();
    fs::create_dir_all(outside.join("setup/setup-01")).unwrap();
    fs::write(outside.join("run.json"), "{}\n").unwrap();
    let _ = fs::remove_dir_all(temp.join("docs/agents/runs/demo"));
    std::os::unix::fs::symlink(&outside.0, temp.join("docs/agents/runs/demo")).unwrap();
    let scratch = Scratch::new();
    let plan_path = scratch.join("plan.json");
    let auth_path = scratch.join("auth.json");
    let plan = plan_value(
        &temp,
        "demo",
        &"0".repeat(64),
        serde_json::json!([]),
        serde_json::json!(["ignored/"]),
    );
    write_plan(&temp, &plan, &plan_path);
    let planned = run(
        temp.path(),
        &[
            "setup",
            "plan",
            "--plan",
            plan_path.to_str().unwrap(),
            "--json",
        ],
    );
    let data = envelope(&planned);
    let source = data["data"]["current_source"].as_str().unwrap().to_owned();
    let mut plan: serde_json::Value =
        serde_json::from_slice(&fs::read(&plan_path).unwrap()).unwrap();
    plan["snapshot"]["fingerprint"] = serde_json::json!(source);
    write_plan(&temp, &plan, &plan_path);
    let replanned = run(
        temp.path(),
        &[
            "setup",
            "plan",
            "--plan",
            plan_path.to_str().unwrap(),
            "--json",
        ],
    );
    let plan_sha = envelope(&replanned)["data"]["plan_sha256"]
        .as_str()
        .unwrap()
        .to_owned();
    write_auth(
        &temp,
        &source,
        &plan_sha,
        &auth_path,
        serde_json::json!(["README.md"]),
    );
    let apply = run(
        temp.path(),
        &[
            "setup",
            "apply",
            "--plan",
            plan_path.to_str().unwrap(),
            "--authorization",
            auth_path.to_str().unwrap(),
            "--json",
        ],
    );
    assert_eq!(apply.status.code(), Some(1));
    assert_eq!(error_code(&apply), "unsafe_path");
    assert!(!outside.join(".run.lock").exists());
    let recover = run(
        temp.path(),
        &[
            "setup",
            "recover",
            "--run",
            "demo",
            "--transaction",
            "setup-01",
            "--action",
            "rollback",
            "--authorization",
            auth_path.to_str().unwrap(),
            "--json",
        ],
    );
    assert_eq!(recover.status.code(), Some(1));
    assert_eq!(error_code(&recover), "unsafe_path");
}

fn setup_plan_for_symlink_test(temp: &Temp, scratch: &Scratch) -> (PathBuf, PathBuf) {
    let plan_path = scratch.join("plan.json");
    let auth_path = scratch.join("auth.json");
    let plan = plan_value(
        temp,
        "demo",
        &"0".repeat(64),
        serde_json::json!([]),
        serde_json::json!(["ignored/"]),
    );
    write_plan(temp, &plan, &plan_path);
    let planned = run(
        temp.path(),
        &[
            "setup",
            "plan",
            "--plan",
            plan_path.to_str().unwrap(),
            "--json",
        ],
    );
    let data = envelope(&planned);
    let source = data["data"]["current_source"].as_str().unwrap().to_owned();
    let mut plan: serde_json::Value =
        serde_json::from_slice(&fs::read(&plan_path).unwrap()).unwrap();
    plan["snapshot"]["fingerprint"] = serde_json::json!(source);
    write_plan(temp, &plan, &plan_path);
    let replanned = run(
        temp.path(),
        &[
            "setup",
            "plan",
            "--plan",
            plan_path.to_str().unwrap(),
            "--json",
        ],
    );
    let plan_sha = envelope(&replanned)["data"]["plan_sha256"]
        .as_str()
        .unwrap()
        .to_owned();
    write_auth(
        temp,
        &source,
        &plan_sha,
        &auth_path,
        serde_json::json!(["README.md", ".gitignore"]),
    );
    (plan_path, auth_path)
}

#[test]
fn setup_rejects_symlinked_setup_and_transaction_directories() {
    // Symlinked `setup` directory.
    let temp = Temp::new();
    seed_setup_project(&temp);
    let outside = Scratch::new();
    fs::create_dir_all(outside.join("setup/setup-01")).unwrap();
    fs::write(outside.join("setup/setup-01/journal.json"), "{}\n").unwrap();
    std::os::unix::fs::symlink(&outside.0, temp.join("docs/agents/runs/demo/setup")).unwrap();
    let scratch = Scratch::new();
    let (plan_path, auth_path) = setup_plan_for_symlink_test(&temp, &scratch);
    let apply = run(
        temp.path(),
        &[
            "setup",
            "apply",
            "--plan",
            plan_path.to_str().unwrap(),
            "--authorization",
            auth_path.to_str().unwrap(),
            "--json",
        ],
    );
    assert_eq!(apply.status.code(), Some(1));
    assert_eq!(error_code(&apply), "unsafe_path");
    let recover = run(
        temp.path(),
        &[
            "setup",
            "recover",
            "--run",
            "demo",
            "--transaction",
            "setup-01",
            "--action",
            "rollback",
            "--authorization",
            auth_path.to_str().unwrap(),
            "--json",
        ],
    );
    assert_eq!(recover.status.code(), Some(1));
    assert_eq!(error_code(&recover), "unsafe_path");
    assert_eq!(
        fs::read_to_string(outside.join("setup/setup-01/journal.json")).unwrap(),
        "{}\n"
    );

    // Symlinked transaction directory inside a real `setup` directory.
    let temp = Temp::new();
    seed_setup_project(&temp);
    let outside = Scratch::new();
    fs::create_dir_all(outside.0.clone()).unwrap();
    fs::write(outside.join("journal.json"), "{}\n").unwrap();
    fs::create_dir_all(temp.join("docs/agents/runs/demo/setup")).unwrap();
    std::os::unix::fs::symlink(
        &outside.0,
        temp.join("docs/agents/runs/demo/setup/setup-01"),
    )
    .unwrap();
    let scratch = Scratch::new();
    let (plan_path, auth_path) = setup_plan_for_symlink_test(&temp, &scratch);
    let apply = run(
        temp.path(),
        &[
            "setup",
            "apply",
            "--plan",
            plan_path.to_str().unwrap(),
            "--authorization",
            auth_path.to_str().unwrap(),
            "--json",
        ],
    );
    assert_eq!(apply.status.code(), Some(1));
    assert_eq!(error_code(&apply), "unsafe_path");
    let recover = run(
        temp.path(),
        &[
            "setup",
            "recover",
            "--run",
            "demo",
            "--transaction",
            "setup-01",
            "--action",
            "rollback",
            "--authorization",
            auth_path.to_str().unwrap(),
            "--json",
        ],
    );
    assert_eq!(recover.status.code(), Some(1));
    assert_eq!(error_code(&recover), "unsafe_path");
    assert_eq!(
        fs::read_to_string(outside.join("journal.json")).unwrap(),
        "{}\n"
    );
}

#[test]
fn setup_and_metrics_reject_symlinked_run_record() {
    let temp = Temp::new();
    seed_setup_project(&temp);
    let outside = Scratch::new();
    fs::write(outside.join("run.json"), "{}\n").unwrap();
    let record = temp.join("docs/agents/runs/demo/run.json");
    fs::remove_file(&record).unwrap();
    std::os::unix::fs::symlink(outside.join("run.json"), &record).unwrap();
    let scratch = Scratch::new();
    let (plan_path, auth_path) = setup_plan_for_symlink_test(&temp, &scratch);
    let apply = run(
        temp.path(),
        &[
            "setup",
            "apply",
            "--plan",
            plan_path.to_str().unwrap(),
            "--authorization",
            auth_path.to_str().unwrap(),
            "--json",
        ],
    );
    assert_eq!(apply.status.code(), Some(1));
    assert_eq!(error_code(&apply), "unsafe_path");
    let recover = run(
        temp.path(),
        &[
            "setup",
            "recover",
            "--run",
            "demo",
            "--transaction",
            "setup-01",
            "--action",
            "rollback",
            "--authorization",
            auth_path.to_str().unwrap(),
            "--json",
        ],
    );
    assert_eq!(recover.status.code(), Some(1));
    assert_eq!(error_code(&recover), "unsafe_path");
    let output = run(
        temp.path(),
        &["metrics", "summarize", "--run", "demo", "--json"],
    );
    assert_eq!(output.status.code(), Some(1));
    assert_eq!(error_code(&output), "unsafe_path");
}

#[test]
fn setup_verification_rejects_tampered_journal_paths() {
    let temp = Temp::new();
    seed_setup_project(&temp);
    temp.write("docs/agents/templates/ok.md", "ok\n");
    let scratch = Scratch::new();
    let plan_path = scratch.join("plan.json");
    let auth_path = scratch.join("auth.json");
    let create = serde_json::json!([
        {"path": "docs/agents/ok.md", "source": "docs/agents/templates/ok.md", "sha256": sha256(b"ok\n")}
    ]);
    let plan = plan_value(
        &temp,
        "demo",
        &"0".repeat(64),
        create,
        serde_json::json!(["ignored/"]),
    );
    write_plan(&temp, &plan, &plan_path);
    let planned = run(
        temp.path(),
        &[
            "setup",
            "plan",
            "--plan",
            plan_path.to_str().unwrap(),
            "--json",
        ],
    );
    let data = envelope(&planned);
    let source = data["data"]["current_source"].as_str().unwrap().to_owned();
    let mut plan: serde_json::Value =
        serde_json::from_slice(&fs::read(&plan_path).unwrap()).unwrap();
    plan["snapshot"]["fingerprint"] = serde_json::json!(source);
    write_plan(&temp, &plan, &plan_path);
    let replanned = run(
        temp.path(),
        &[
            "setup",
            "plan",
            "--plan",
            plan_path.to_str().unwrap(),
            "--json",
        ],
    );
    let plan_sha = envelope(&replanned)["data"]["plan_sha256"]
        .as_str()
        .unwrap()
        .to_owned();
    write_auth(
        &temp,
        &source,
        &plan_sha,
        &auth_path,
        serde_json::json!(["docs", ".gitignore"]),
    );
    let apply = run(
        temp.path(),
        &[
            "setup",
            "apply",
            "--plan",
            plan_path.to_str().unwrap(),
            "--authorization",
            auth_path.to_str().unwrap(),
            "--json",
        ],
    );
    assert!(
        apply.status.success(),
        "{}",
        String::from_utf8_lossy(&apply.stderr)
    );
    let journal_path = temp.join("docs/agents/runs/demo/setup/setup-01/journal.json");
    let mut journal: serde_json::Value =
        serde_json::from_slice(&fs::read(&journal_path).unwrap()).unwrap();
    for action in journal["actions"].as_array_mut().unwrap() {
        if action["kind"] == "ensure_lines" {
            action["backup"] = serde_json::json!("../outside-backup");
        }
    }
    fs::write(&journal_path, serde_json::to_vec_pretty(&journal).unwrap()).unwrap();
    let outside = Scratch::new();
    fs::write(outside.join("outside-backup"), "ZZZ\n").unwrap();
    let recover = run(
        temp.path(),
        &[
            "setup",
            "recover",
            "--run",
            "demo",
            "--transaction",
            "setup-01",
            "--action",
            "complete",
            "--authorization",
            auth_path.to_str().unwrap(),
            "--json",
        ],
    );
    assert_eq!(recover.status.code(), Some(1));
    assert_eq!(error_code(&recover), "unsafe_path");
}

#[test]
fn setup_verification_rejects_tampered_action_path() {
    for symlink_form in [false, true] {
        let temp = Temp::new();
        seed_setup_project(&temp);
        temp.write("docs/agents/templates/ok.md", "ok\n");
        let scratch = Scratch::new();
        let plan_path = scratch.join("plan.json");
        let auth_path = scratch.join("auth.json");
        let create = serde_json::json!([
            {"path": "docs/agents/ok.md", "source": "docs/agents/templates/ok.md", "sha256": sha256(b"ok\n")}
        ]);
        let plan = plan_value(
            &temp,
            "demo",
            &"0".repeat(64),
            create,
            serde_json::json!(["ignored/"]),
        );
        write_plan(&temp, &plan, &plan_path);
        let planned = run(
            temp.path(),
            &[
                "setup",
                "plan",
                "--plan",
                plan_path.to_str().unwrap(),
                "--json",
            ],
        );
        let data = envelope(&planned);
        let source = data["data"]["current_source"].as_str().unwrap().to_owned();
        let mut plan: serde_json::Value =
            serde_json::from_slice(&fs::read(&plan_path).unwrap()).unwrap();
        plan["snapshot"]["fingerprint"] = serde_json::json!(source);
        write_plan(&temp, &plan, &plan_path);
        let replanned = run(
            temp.path(),
            &[
                "setup",
                "plan",
                "--plan",
                plan_path.to_str().unwrap(),
                "--json",
            ],
        );
        let plan_sha = envelope(&replanned)["data"]["plan_sha256"]
            .as_str()
            .unwrap()
            .to_owned();
        write_auth(
            &temp,
            &source,
            &plan_sha,
            &auth_path,
            serde_json::json!(["docs", ".gitignore"]),
        );
        let apply = run(
            temp.path(),
            &[
                "setup",
                "apply",
                "--plan",
                plan_path.to_str().unwrap(),
                "--authorization",
                auth_path.to_str().unwrap(),
                "--json",
            ],
        );
        assert!(
            apply.status.success(),
            "{}",
            String::from_utf8_lossy(&apply.stderr)
        );
        let journal_path = temp.join("docs/agents/runs/demo/setup/setup-01/journal.json");
        let mut journal: serde_json::Value =
            serde_json::from_slice(&fs::read(&journal_path).unwrap()).unwrap();
        let tampered = if symlink_form {
            std::os::unix::fs::symlink(
                temp.join("docs/agents/templates/ok.md"),
                temp.join("inside-link"),
            )
            .unwrap();
            "inside-link"
        } else {
            "../outside-target"
        };
        for action in journal["actions"].as_array_mut().unwrap() {
            if action["kind"] == "create" {
                action["path"] = serde_json::json!(tampered);
            }
        }
        fs::write(&journal_path, serde_json::to_vec_pretty(&journal).unwrap()).unwrap();
        let recover = run(
            temp.path(),
            &[
                "setup",
                "recover",
                "--run",
                "demo",
                "--transaction",
                "setup-01",
                "--action",
                "complete",
                "--authorization",
                auth_path.to_str().unwrap(),
                "--json",
            ],
        );
        assert_eq!(
            recover.status.code(),
            Some(1),
            "symlink_form={symlink_form}"
        );
        assert_eq!(
            error_code(&recover),
            "unsafe_path",
            "symlink_form={symlink_form}"
        );
    }
}

#[test]
fn setup_completed_retry_detects_deleted_or_drifted_target() {
    let temp = Temp::new();
    seed_setup_project(&temp);
    let scratch = Scratch::new();
    let plan_path = scratch.join("plan.json");
    let auth_path = scratch.join("auth.json");
    let create = serde_json::json!([
        {"path": "docs/agents/setup-notes.md", "source": "docs/agents/templates/notes.md", "sha256": sha256(b"notes\n")}
    ]);
    let plan = plan_value(
        &temp,
        "demo",
        &"0".repeat(64),
        create,
        serde_json::json!(["ignored/"]),
    );
    write_plan(&temp, &plan, &plan_path);
    let planned = run(
        temp.path(),
        &[
            "setup",
            "plan",
            "--plan",
            plan_path.to_str().unwrap(),
            "--json",
        ],
    );
    let data = envelope(&planned);
    let source = data["data"]["current_source"].as_str().unwrap().to_owned();
    let mut plan: serde_json::Value =
        serde_json::from_slice(&fs::read(&plan_path).unwrap()).unwrap();
    plan["snapshot"]["fingerprint"] = serde_json::json!(source);
    write_plan(&temp, &plan, &plan_path);
    let replanned = run(
        temp.path(),
        &[
            "setup",
            "plan",
            "--plan",
            plan_path.to_str().unwrap(),
            "--json",
        ],
    );
    let plan_sha = envelope(&replanned)["data"]["plan_sha256"]
        .as_str()
        .unwrap()
        .to_owned();
    write_auth(
        &temp,
        &source,
        &plan_sha,
        &auth_path,
        serde_json::json!(["docs", ".gitignore"]),
    );
    let apply = run(
        temp.path(),
        &[
            "setup",
            "apply",
            "--plan",
            plan_path.to_str().unwrap(),
            "--authorization",
            auth_path.to_str().unwrap(),
            "--json",
        ],
    );
    assert!(
        apply.status.success(),
        "{}",
        String::from_utf8_lossy(&apply.stderr)
    );
    fs::remove_file(temp.join("docs/agents/setup-notes.md")).unwrap();
    let retry = run(
        temp.path(),
        &[
            "setup",
            "apply",
            "--plan",
            plan_path.to_str().unwrap(),
            "--authorization",
            auth_path.to_str().unwrap(),
            "--json",
        ],
    );
    assert_eq!(retry.status.code(), Some(1));
    assert_eq!(error_code(&retry), "conflict");
    assert!(!temp.join("docs/agents/setup-notes.md").exists());
}

#[test]
fn strict_edges_for_bundle_lessons_metrics_and_host() {
    let temp = Temp::new();
    // Bundle file entry strictness.
    temp.write(
        ".agents/skills/demo/SKILL.md",
        "---\nname: demo\n---\n# Demo\n",
    );
    temp.write(".agents/skills/demo/LICENSE", "MIT\n");
    let inventory = run(
        temp.path(),
        &[
            "bundle",
            "inventory",
            "--bundle",
            ".agents/skills",
            "--json",
        ],
    );
    let mut manifest = envelope(&inventory)["data"].clone();
    manifest["files"][0]["bogus"] = serde_json::json!(true);
    let manifest_path = temp.join("manifest.json");
    fs::write(&manifest_path, serde_json::to_vec(&manifest).unwrap()).unwrap();
    let output = run(
        temp.path(),
        &[
            "bundle",
            "verify",
            "--bundle",
            ".agents/skills",
            "--manifest",
            manifest_path.to_str().unwrap(),
            "--json",
        ],
    );
    assert_eq!(output.status.code(), Some(1));
    assert_eq!(error_code(&output), "invalid_content");

    // Lessons cause token and superseded next.
    temp.write(
        "docs/agents/lessons.md",
        "## LL-001 — Unconfirmed\n\n- Date: 2026-12-08.\n- Source role/task: a, b.\n- Context: c.\n- Observation/evidence: e.\n- Cause/confidence: unconfirmed suspicion.\n- Correction/result: r.\n- Proposed prevention and applicability limits: p.\n- Status: proposed\n- Next verification: n.\n\n## LL-002 — Superseded\n\n- Date: 2026-12-08.\n- Source role/task: a, b.\n- Context: c.\n- Observation/evidence: e.\n- Cause/confidence: confirmed cause.\n- Correction/result: r.\n- Proposed prevention and applicability limits: p.\n- Status: superseded\n",
    );
    let output = run(
        temp.path(),
        &[
            "lessons",
            "check",
            "--lessons",
            "docs/agents/lessons.md",
            "--json",
        ],
    );
    assert!(output.status.success());
    let data = envelope(&output);
    let findings = data["data"]["findings"].as_array().unwrap();
    assert!(
        findings
            .iter()
            .any(|finding| finding["code"] == "invalid_cause")
    );
    assert!(
        !findings
            .iter()
            .any(|finding| finding["code"] == "missing_field"
                && finding["message"].as_str().unwrap().contains("LL-002"))
    );

    // Metrics details non-finite.
    fs::create_dir_all(temp.join("docs/agents/runs/demo")).unwrap();
    fs::write(temp.join("docs/agents/runs/demo/run.json"), "{}\n").unwrap();
    let raw = "{\"schema_version\":1,\"metric_id\":\"m-01\",\"run_id\":\"demo\",\"role\":\"factory-implementer\",\"phase\":\"implementation\",\"metric\":\"duration_ms\",\"value\":1,\"unit\":\"ms\",\"source\":\"observed\",\"coverage\":\"complete\",\"recorded_at\":\"2026-12-08T12:00:00+00:00\",\"details\":{\"x\":1e400}}\n";
    let path = temp.join("metric.json");
    fs::write(&path, raw).unwrap();
    let output = run(
        temp.path(),
        &[
            "metrics",
            "record",
            "--run",
            "demo",
            "--input",
            path.to_str().unwrap(),
            "--json",
        ],
    );
    assert_eq!(output.status.code(), Some(1));
    assert_eq!(error_code(&output), "invalid_content");

    // Host nested tools sequence is unknown.
    temp.write(
        ".opencode/agents/factory-spec.md",
        "---\nname: factory-spec\ntools:\n  - name: Read\n    args: x\n---\nbody\n",
    );
    let output = run(temp.path(), &["host", "inventory", "--json"]);
    assert!(output.status.success());
    let data = envelope(&output);
    assert_eq!(
        data["data"]["hosts"][4]["profiles"][0]["declared"]["tools"],
        serde_json::Value::Null
    );
}

#[test]
fn human_host_findings_sanitize_control_characters() {
    use std::os::unix::ffi::OsStrExt;
    let temp = Temp::new();
    fs::create_dir_all(temp.join(".claude/agents")).unwrap();
    let real = temp.join("real.md");
    fs::write(&real, "---\nname: factory-spec\n---\nbody\n").unwrap();
    let name = std::ffi::OsStr::from_bytes(b"factory-spec\x1b[31mundefined\x07.md");
    std::os::unix::fs::symlink(&real, temp.join(".claude/agents").join(name)).unwrap();
    let output = run(temp.path(), &["host", "inventory"]);
    assert!(output.status.success());
    let text = String::from_utf8_lossy(&output.stdout);
    assert!(!text.contains('\u{1b}'), "raw ESC in human output");
    assert!(!text.contains('\u{7}'), "raw BEL in human output");
    assert!(text.contains('?'));
}

#[test]
fn setup_plan_rejects_empty_ensure_lines() {
    let temp = Temp::new();
    seed_setup_project(&temp);
    let scratch = Scratch::new();
    let plan_path = scratch.join("plan.json");
    let plan = plan_value(
        &temp,
        "demo",
        &"0".repeat(64),
        serde_json::json!([]),
        serde_json::json!([]),
    );
    write_plan(&temp, &plan, &plan_path);
    let output = run(
        temp.path(),
        &[
            "setup",
            "plan",
            "--plan",
            plan_path.to_str().unwrap(),
            "--json",
        ],
    );
    assert_eq!(output.status.code(), Some(1));
    assert_eq!(error_code(&output), "plan_invalid");
}

#[test]
fn native_families_appear_in_global_and_family_help() {
    let temp = Temp::new();
    let global = run(temp.path(), &["--help"]);
    assert!(global.status.success());
    let text = String::from_utf8_lossy(&global.stdout);
    for family in ["host", "setup", "bundle", "lessons", "profile", "metrics"] {
        assert!(
            text.contains(&format!("pro5 {family}")),
            "missing {family}: {text}"
        );
    }
    assert!(text.contains("host inventory|diagnose"));
    assert!(text.contains("metrics record|summarize"));

    let cases = [
        ("host", "host inventory|diagnose", "inventory"),
        ("setup", "setup plan|apply|recover", "plan"),
        ("bundle", "bundle inventory|verify", "inventory"),
        ("lessons", "lessons check", "check"),
        ("profile", "profile resolve", "resolve"),
        ("metrics", "metrics record|summarize", "record"),
    ];
    for (family, expected, action) in cases {
        for flag in ["--help", "-h"] {
            let output = run(temp.path(), &[family, flag]);
            assert!(output.status.success(), "{family} {flag} failed");
            let text = String::from_utf8_lossy(&output.stdout);
            assert!(text.contains("usage:"), "{family} {flag}: {text}");
            assert!(text.contains(expected), "{family} {flag}: {text}");
        }
        let action_help = run(temp.path(), &[family, action, "--help"]);
        assert!(action_help.status.success());
        assert!(
            String::from_utf8_lossy(&action_help.stdout).contains(&format!("{family} {action}"))
        );
    }
}

#[test]
fn family_help_is_human_even_with_json_and_usage_errors_stay_typed() {
    let temp = Temp::new();
    let output = run(temp.path(), &["host", "--json", "--help"]);
    assert!(output.status.success());
    assert!(output.stderr.is_empty());
    assert!(String::from_utf8_lossy(&output.stdout).contains("usage: pro5 host"));

    let bogus = run(temp.path(), &["host", "bogus", "--json"]);
    assert_eq!(bogus.status.code(), Some(2));
    assert!(bogus.stdout.is_empty());
    assert_eq!(error_code(&bogus), "usage_error");
}

fn setup_crash_fixture(temp: &Temp) -> (Scratch, PathBuf, PathBuf) {
    setup_crash_fixture_with_gitignore(temp, None)
}

fn setup_crash_fixture_with_gitignore(
    temp: &Temp,
    gitignore: Option<&str>,
) -> (Scratch, PathBuf, PathBuf) {
    seed_setup_project(temp);
    if let Some(content) = gitignore {
        temp.write(".gitignore", content);
    }
    let scratch = Scratch::new();
    let plan_path = scratch.join("plan.json");
    let auth_path = scratch.join("auth.json");
    let create = serde_json::json!([{
        "path": "docs/agents/setup-notes.md",
        "source": "docs/agents/templates/notes.md",
        "sha256": sha256(b"notes\n")
    }]);
    let mut plan = plan_value(
        temp,
        "demo",
        &"0".repeat(64),
        create,
        serde_json::json!([".agents/"]),
    );
    plan["ensure_lines"] = serde_json::json!([
        {"path": ".gitignore", "lines": [".agents/"]},
        {"path": ".gitattributes", "lines": [".opencode/"]}
    ]);
    write_plan(temp, &plan, &plan_path);
    let first = run(
        temp.path(),
        &[
            "setup",
            "plan",
            "--plan",
            plan_path.to_str().unwrap(),
            "--json",
        ],
    );
    assert!(
        first.status.success(),
        "{}",
        String::from_utf8_lossy(&first.stderr)
    );
    let source = envelope(&first)["data"]["current_source"]
        .as_str()
        .unwrap()
        .to_owned();
    plan["snapshot"]["fingerprint"] = serde_json::json!(source);
    write_plan(temp, &plan, &plan_path);
    let planned = run(
        temp.path(),
        &[
            "setup",
            "plan",
            "--plan",
            plan_path.to_str().unwrap(),
            "--json",
        ],
    );
    assert!(
        planned.status.success(),
        "{}",
        String::from_utf8_lossy(&planned.stderr)
    );
    let plan_sha = envelope(&planned)["data"]["plan_sha256"]
        .as_str()
        .unwrap()
        .to_owned();
    write_auth(
        temp,
        &source,
        &plan_sha,
        &auth_path,
        serde_json::json!(["docs", ".gitignore", ".gitattributes"]),
    );
    (scratch, plan_path, auth_path)
}

fn crash_setup(temp: &Temp, plan: &Path, auth: &Path, stage: &str) -> Output {
    run_env(
        temp.path(),
        &[
            "setup",
            "apply",
            "--plan",
            plan.to_str().unwrap(),
            "--authorization",
            auth.to_str().unwrap(),
            "--json",
        ],
        &[("PENTAPRO_TX_TEST_CRASH", stage)],
    )
}

fn recover_setup(temp: &Temp, auth: &Path, action: &str) -> Output {
    run(
        temp.path(),
        &[
            "setup",
            "recover",
            "--run",
            "demo",
            "--transaction",
            "setup-01",
            "--action",
            action,
            "--authorization",
            auth.to_str().unwrap(),
            "--json",
        ],
    )
}

fn setup_journal_status(temp: &Temp) -> String {
    let path = temp.join("docs/agents/runs/demo/setup/setup-01/journal.json");
    let value: serde_json::Value = serde_json::from_slice(&fs::read(path).unwrap()).unwrap();
    value["status"].as_str().unwrap().to_owned()
}

fn assert_setup_journal_status(temp: &Temp, expected: &str) {
    assert_eq!(setup_journal_status(temp), expected);
}

fn setup_temp_present(dir: &Path) -> bool {
    fs::read_dir(dir)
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

fn assert_no_setup_temp(temp: &Temp) {
    for path in [".", "docs/agents", ".agents"] {
        assert!(
            !setup_temp_present(&temp.join(path)),
            "stale setup temp in {path}"
        );
    }
}

fn assert_setup_complete(temp: &Temp) {
    use std::os::unix::fs::PermissionsExt;
    assert_eq!(temp.read("docs/agents/setup-notes.md"), "notes\n");
    assert_eq!(
        fs::metadata(temp.join("docs/agents/setup-notes.md"))
            .unwrap()
            .permissions()
            .mode()
            & 0o777,
        0o644
    );
    assert_eq!(temp.read(".gitignore"), "target\n.agents/\n");
    assert_eq!(temp.read(".gitattributes"), ".opencode/\n");
    assert_no_setup_temp(temp);
}

fn assert_setup_rolled_back(temp: &Temp) {
    assert_no_setup_temp(temp);
    assert!(!temp.join("docs/agents/setup-notes.md").exists());
    assert_eq!(temp.read(".gitignore"), "target\n");
    assert!(!temp.join(".gitattributes").exists());
}

#[test]
fn setup_crash_boundaries_converge() {
    for stage in [
        "after-journal",
        "before-write-0",
        "after-temp-0",
        "after-link-0",
        "after-write-0",
        "before-state-0",
        "after-state-0",
        "before-write-1",
        "after-temp-1",
        "after-write-1",
        "before-state-1",
        "after-state-1",
        "before-write-2",
        "after-temp-2",
        "after-link-2",
        "after-write-2",
        "before-state-2",
        "after-state-2",
        "before-finish",
    ] {
        let complete = Temp::new();
        let (_scratch, plan, auth) = setup_crash_fixture(&complete);
        let out = crash_setup(&complete, &plan, &auth, stage);
        assert_eq!(out.status.code(), Some(70), "complete stage {stage}");
        assert_setup_journal_status(&complete, "applying");
        let create_target = complete.join("docs/agents/setup-notes.md");
        if stage == "after-journal" || stage == "before-write-0" {
            assert!(!create_target.exists());
        } else if stage == "after-temp-0" {
            assert!(!create_target.exists());
            assert!(setup_temp_present(&complete.join("docs/agents")));
        } else if stage == "after-link-0" {
            use std::os::unix::fs::MetadataExt;
            assert_eq!(fs::metadata(&create_target).unwrap().nlink(), 2);
            assert!(setup_temp_present(&complete.join("docs/agents")));
        } else if matches!(stage, "after-write-0" | "before-state-0" | "after-state-0") {
            assert!(create_target.exists());
            assert!(!setup_temp_present(&complete.join("docs/agents")));
        }
        if stage == "before-write-1" {
            assert_eq!(complete.read(".gitignore"), "target\n");
        } else if stage == "after-temp-1" {
            assert_eq!(complete.read(".gitignore"), "target\n");
            assert!(setup_temp_present(complete.path()));
        } else if matches!(stage, "after-write-1" | "before-state-1" | "after-state-1") {
            assert_eq!(complete.read(".gitignore"), "target\n.agents/\n");
        }
        if stage == "before-write-2" {
            assert!(!complete.join(".gitattributes").exists());
        } else if stage == "after-temp-2" {
            assert!(!complete.join(".gitattributes").exists());
            assert!(setup_temp_present(complete.path()));
        } else if stage == "after-link-2" {
            use std::os::unix::fs::MetadataExt;
            assert_eq!(
                fs::metadata(complete.join(".gitattributes"))
                    .unwrap()
                    .nlink(),
                2
            );
        } else if matches!(
            stage,
            "after-write-2" | "before-state-2" | "after-state-2" | "before-finish"
        ) {
            assert_eq!(complete.read(".gitattributes"), ".opencode/\n");
        }
        let _ = fs::remove_file(complete.join("docs/agents/runs/demo/.run.lock"));
        let recovered = recover_setup(&complete, &auth, "complete");
        assert!(
            recovered.status.success(),
            "complete stage {stage}: {}",
            String::from_utf8_lossy(&recovered.stderr)
        );
        assert_setup_complete(&complete);
        assert_setup_journal_status(&complete, "complete");
        let again = recover_setup(&complete, &auth, "complete");
        assert!(again.status.success(), "idempotent complete stage {stage}");

        let rollback = Temp::new();
        let (_scratch, plan, auth) = setup_crash_fixture(&rollback);
        let out = crash_setup(&rollback, &plan, &auth, stage);
        assert_eq!(out.status.code(), Some(70), "rollback stage {stage}");
        assert_setup_journal_status(&rollback, "applying");
        let _ = fs::remove_file(rollback.join("docs/agents/runs/demo/.run.lock"));
        let recovered = recover_setup(&rollback, &auth, "rollback");
        assert!(
            recovered.status.success(),
            "rollback stage {stage}: {}",
            String::from_utf8_lossy(&recovered.stderr)
        );
        assert_setup_rolled_back(&rollback);
        assert_setup_journal_status(&rollback, "rolled_back");
        let again = recover_setup(&rollback, &auth, "rollback");
        assert!(again.status.success(), "idempotent rollback stage {stage}");
    }
}

#[test]
fn setup_skipped_pre_existing_create_survives_rollback() {
    let temp = Temp::new();
    temp.write("docs/agents/setup-notes.md", "notes\n");
    let (_scratch, plan, auth) = setup_crash_fixture(&temp);
    let out = crash_setup(&temp, &plan, &auth, "before-state-0");
    assert_eq!(out.status.code(), Some(70));
    let _ = fs::remove_file(temp.join("docs/agents/runs/demo/.run.lock"));
    let recovered = recover_setup(&temp, &auth, "rollback");
    assert!(
        recovered.status.success(),
        "{}",
        String::from_utf8_lossy(&recovered.stderr)
    );
    assert_eq!(temp.read("docs/agents/setup-notes.md"), "notes\n");
    assert_eq!(temp.read(".gitignore"), "target\n");
    assert!(!temp.join(".gitattributes").exists());
}

#[test]
fn setup_completion_refuses_external_change_and_missing_pre_state() {
    let temp = Temp::new();
    let (_scratch, plan, auth) = setup_crash_fixture(&temp);
    let out = crash_setup(&temp, &plan, &auth, "after-write-1");
    assert_eq!(out.status.code(), Some(70));
    let _ = fs::remove_file(temp.join("docs/agents/runs/demo/.run.lock"));
    temp.write(".gitignore", "external\n");
    fs::set_permissions(temp.join(".gitignore"), fs::Permissions::from_mode(0o600)).unwrap();
    let recovered = recover_setup(&temp, &auth, "complete");
    assert_eq!(recovered.status.code(), Some(1));
    assert_eq!(error_code(&recovered), "conflict");
    assert_eq!(temp.read(".gitignore"), "external\n");
    assert_eq!(
        fs::metadata(temp.join(".gitignore"))
            .unwrap()
            .permissions()
            .mode()
            & 0o777,
        0o600
    );
    assert_setup_journal_status(&temp, "failed");

    let temp = Temp::new();
    let (_scratch, plan, auth) = setup_crash_fixture(&temp);
    let out = crash_setup(&temp, &plan, &auth, "after-journal");
    assert_eq!(out.status.code(), Some(70));
    let _ = fs::remove_file(temp.join("docs/agents/runs/demo/.run.lock"));
    fs::remove_file(temp.join(".gitignore")).unwrap();
    let recovered = recover_setup(&temp, &auth, "complete");
    assert_eq!(recovered.status.code(), Some(1));
    assert_eq!(error_code(&recovered), "conflict");
    assert!(!temp.join(".gitignore").exists());
    assert_setup_journal_status(&temp, "failed");
}

#[test]
fn setup_satisfied_ensure_lines_stays_skipped_after_completion() {
    let temp = Temp::new();
    let (_scratch, plan, auth) =
        setup_crash_fixture_with_gitignore(&temp, Some("target\n.agents/\n"));
    let out = crash_setup(&temp, &plan, &auth, "before-state-1");
    assert_eq!(out.status.code(), Some(70));
    let _ = fs::remove_file(temp.join("docs/agents/runs/demo/.run.lock"));
    let recovered = recover_setup(&temp, &auth, "complete");
    assert!(
        recovered.status.success(),
        "{}",
        String::from_utf8_lossy(&recovered.stderr)
    );
    assert_eq!(temp.read(".gitignore"), "target\n.agents/\n");
    let journal = temp.read("docs/agents/runs/demo/setup/setup-01/journal.json");
    assert!(journal.contains("\"path\":\".gitignore\""));
    assert!(journal.contains("\"state\":\"skipped\""));
}

#[test]
fn setup_plan_refuses_hard_linked_target() {
    let temp = Temp::new();
    seed_setup_project(&temp);
    let scratch = Scratch::new();
    let plan_path = scratch.join("plan.json");
    fs::hard_link(
        temp.join("README.md"),
        temp.join("docs/agents/setup-notes.md"),
    )
    .unwrap();
    let create = serde_json::json!([{
        "path": "docs/agents/setup-notes.md",
        "source": "docs/agents/templates/notes.md",
        "sha256": sha256(b"notes\n")
    }]);
    let plan = plan_value(
        &temp,
        "demo",
        &"0".repeat(64),
        create,
        serde_json::json!([".agents/"]),
    );
    write_plan(&temp, &plan, &plan_path);
    let output = run(
        temp.path(),
        &[
            "setup",
            "plan",
            "--plan",
            plan_path.to_str().unwrap(),
            "--json",
        ],
    );
    assert_eq!(output.status.code(), Some(1));
    assert_eq!(error_code(&output), "unsafe_path");
}

#[test]
fn setup_pre_existing_create_completion_records_skipped() {
    let temp = Temp::new();
    temp.write("docs/agents/setup-notes.md", "notes\n");
    let (_scratch, plan, auth) = setup_crash_fixture(&temp);
    let out = crash_setup(&temp, &plan, &auth, "before-state-0");
    assert_eq!(out.status.code(), Some(70));
    assert_setup_journal_status(&temp, "applying");
    let _ = fs::remove_file(temp.join("docs/agents/runs/demo/.run.lock"));
    let recovered = recover_setup(&temp, &auth, "complete");
    assert!(
        recovered.status.success(),
        "{}",
        String::from_utf8_lossy(&recovered.stderr)
    );
    assert_eq!(temp.read("docs/agents/setup-notes.md"), "notes\n");
    let journal = temp.read("docs/agents/runs/demo/setup/setup-01/journal.json");
    assert!(journal.contains("\"path\":\"docs/agents/setup-notes.md\""));
    assert!(journal.contains("\"state\":\"skipped\""));
}

#[test]
fn setup_recovery_refuses_hard_linked_or_symlinked_journal() {
    let temp = Temp::new();
    let (_scratch, plan, auth) = setup_crash_fixture(&temp);
    let apply = run(
        temp.path(),
        &[
            "setup",
            "apply",
            "--plan",
            plan.to_str().unwrap(),
            "--authorization",
            auth.to_str().unwrap(),
            "--json",
        ],
    );
    assert!(apply.status.success());
    let journal = temp.join("docs/agents/runs/demo/setup/setup-01/journal.json");
    let link = temp.join("docs/agents/runs/demo/setup/setup-01/journal.link");
    fs::hard_link(&journal, &link).unwrap();
    let recovered = recover_setup(&temp, &auth, "complete");
    assert_eq!(recovered.status.code(), Some(1));
    assert_eq!(error_code(&recovered), "unsafe_path");
    fs::remove_file(&link).unwrap();

    let temp = Temp::new();
    let (_scratch, plan, auth) = setup_crash_fixture(&temp);
    let apply = run(
        temp.path(),
        &[
            "setup",
            "apply",
            "--plan",
            plan.to_str().unwrap(),
            "--authorization",
            auth.to_str().unwrap(),
            "--json",
        ],
    );
    assert!(apply.status.success());
    let journal = temp.join("docs/agents/runs/demo/setup/setup-01/journal.json");
    let copy = temp.join("journal.outside.json");
    fs::copy(&journal, &copy).unwrap();
    fs::remove_file(&journal).unwrap();
    std::os::unix::fs::symlink(&copy, &journal).unwrap();
    let recovered = recover_setup(&temp, &auth, "complete");
    assert_eq!(recovered.status.code(), Some(1));
    assert_eq!(error_code(&recovered), "unsafe_path");
}

#[test]
fn setup_absent_ensure_refuses_concurrent_empty_file() {
    let temp = Temp::new();
    let (_scratch, plan, auth) = setup_crash_fixture(&temp);
    let out = crash_setup(&temp, &plan, &auth, "after-journal");
    assert_eq!(out.status.code(), Some(70));
    let _ = fs::remove_file(temp.join("docs/agents/runs/demo/.run.lock"));
    fs::write(temp.join(".gitattributes"), b"").unwrap();
    fs::set_permissions(
        temp.join(".gitattributes"),
        fs::Permissions::from_mode(0o600),
    )
    .unwrap();
    let recovered = recover_setup(&temp, &auth, "complete");
    assert_eq!(recovered.status.code(), Some(1));
    assert_eq!(error_code(&recovered), "conflict");
    assert_eq!(fs::read(temp.join(".gitattributes")).unwrap(), b"");
    assert_eq!(
        fs::metadata(temp.join(".gitattributes"))
            .unwrap()
            .permissions()
            .mode()
            & 0o777,
        0o600
    );
    assert_setup_journal_status(&temp, "failed");
}

#[test]
fn setup_interrupted_rollback_is_idempotent() {
    let temp = Temp::new();
    let (_scratch, plan, auth) = setup_crash_fixture(&temp);
    let out = crash_setup(&temp, &plan, &auth, "before-finish");
    assert_eq!(out.status.code(), Some(70));
    assert_setup_journal_status(&temp, "applying");
    let _ = fs::remove_file(temp.join("docs/agents/runs/demo/.run.lock"));
    let out = run_env(
        temp.path(),
        &[
            "setup",
            "recover",
            "--run",
            "demo",
            "--transaction",
            "setup-01",
            "--action",
            "rollback",
            "--authorization",
            auth.to_str().unwrap(),
            "--json",
        ],
        &[("PENTAPRO_TX_TEST_CRASH", "after-rollback-2")],
    );
    assert_eq!(out.status.code(), Some(70));
    assert_setup_journal_status(&temp, "applying");
    assert!(!temp.join(".gitattributes").exists());
    let _ = fs::remove_file(temp.join("docs/agents/runs/demo/.run.lock"));
    let recovered = recover_setup(&temp, &auth, "rollback");
    assert!(
        recovered.status.success(),
        "{}",
        String::from_utf8_lossy(&recovered.stderr)
    );
    assert_setup_rolled_back(&temp);
    assert_setup_journal_status(&temp, "rolled_back");
}

#[test]
fn setup_journaled_skipped_create_survives_rollback() {
    let temp = Temp::new();
    temp.write("docs/agents/setup-notes.md", "notes\n");
    let (_scratch, plan, auth) = setup_crash_fixture(&temp);
    let out = crash_setup(&temp, &plan, &auth, "after-state-0");
    assert_eq!(out.status.code(), Some(70));
    let journal = temp.read("docs/agents/runs/demo/setup/setup-01/journal.json");
    assert!(journal.contains("\"state\":\"skipped\""));
    let _ = fs::remove_file(temp.join("docs/agents/runs/demo/.run.lock"));
    let recovered = recover_setup(&temp, &auth, "rollback");
    assert!(
        recovered.status.success(),
        "{}",
        String::from_utf8_lossy(&recovered.stderr)
    );
    assert_eq!(temp.read("docs/agents/setup-notes.md"), "notes\n");
}

#[test]
fn setup_recovery_refuses_hard_linked_or_oversized_target() {
    let temp = Temp::new();
    let (_scratch, plan, auth) = setup_crash_fixture(&temp);
    let out = crash_setup(&temp, &plan, &auth, "after-journal");
    assert_eq!(out.status.code(), Some(70));
    let _ = fs::remove_file(temp.join("docs/agents/runs/demo/.run.lock"));
    fs::hard_link(temp.join("README.md"), temp.join(".gitattributes")).unwrap();
    let recovered = recover_setup(&temp, &auth, "complete");
    assert_eq!(recovered.status.code(), Some(1));
    assert_eq!(error_code(&recovered), "unsafe_path");
    assert_eq!(temp.read(".gitattributes"), "seed\n");
    assert_setup_journal_status(&temp, "failed");

    let temp = Temp::new();
    let (_scratch, plan, auth) = setup_crash_fixture(&temp);
    let out = crash_setup(&temp, &plan, &auth, "after-journal");
    assert_eq!(out.status.code(), Some(70));
    let _ = fs::remove_file(temp.join("docs/agents/runs/demo/.run.lock"));
    let sparse = fs::File::create(temp.join(".gitattributes")).unwrap();
    sparse.set_len(128 * 1024 * 1024 + 1).unwrap();
    let recovered = recover_setup(&temp, &auth, "complete");
    assert_eq!(recovered.status.code(), Some(1));
    assert_eq!(error_code(&recovered), "invalid_content");
    assert_eq!(
        fs::metadata(temp.join(".gitattributes")).unwrap().len(),
        128 * 1024 * 1024 + 1
    );
    assert_setup_journal_status(&temp, "failed");
}

#[test]
fn setup_apply_refuses_hard_linked_or_oversized_target() {
    let temp = Temp::new();
    let (_scratch, plan, auth) = setup_crash_fixture(&temp);
    fs::hard_link(temp.join("README.md"), temp.join(".gitattributes")).unwrap();
    let output = run(
        temp.path(),
        &[
            "setup",
            "apply",
            "--plan",
            plan.to_str().unwrap(),
            "--authorization",
            auth.to_str().unwrap(),
            "--json",
        ],
    );
    assert_eq!(output.status.code(), Some(1));
    assert_eq!(error_code(&output), "unsafe_path");
    assert_eq!(temp.read(".gitattributes"), "seed\n");
    assert!(
        !temp
            .join("docs/agents/runs/demo/setup/setup-01/journal.json")
            .exists(),
        "refused apply must not create a journal"
    );

    let temp = Temp::new();
    let (_scratch, plan, auth) =
        setup_crash_fixture_with_gitignore(&temp, Some("target\n.gitattributes\n"));
    let sparse = fs::File::create(temp.join(".gitattributes")).unwrap();
    sparse.set_len(128 * 1024 * 1024 + 1).unwrap();
    let output = run(
        temp.path(),
        &[
            "setup",
            "apply",
            "--plan",
            plan.to_str().unwrap(),
            "--authorization",
            auth.to_str().unwrap(),
            "--json",
        ],
    );
    assert_eq!(output.status.code(), Some(1));
    assert_eq!(error_code(&output), "invalid_content");
    assert_eq!(
        fs::metadata(temp.join(".gitattributes")).unwrap().len(),
        128 * 1024 * 1024 + 1
    );
    assert!(
        !temp
            .join("docs/agents/runs/demo/setup/setup-01/journal.json")
            .exists(),
        "refused apply must not create a journal"
    );
}
