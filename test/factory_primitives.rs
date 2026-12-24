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
            "pentapro-prim-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&path).unwrap();
        let t = Self(path);
        t.git(&["init", "-q", "-b", "main"]);
        t.git(&["config", "user.email", "test@example.com"]);
        t.git(&["config", "user.name", "Test"]);
        fs::write(t.0.join("README.md"), "seed\n").unwrap();
        t.git(&["add", "README.md"]);
        t.git(&["commit", "-qm", "seed"]);
        t
    }
    fn git(&self, args: &[&str]) -> String {
        let out = Command::new("git")
            .args(args)
            .current_dir(&self.0)
            .output()
            .unwrap();
        assert!(
            out.status.success(),
            "git {:?}: {}",
            args,
            String::from_utf8_lossy(&out.stderr)
        );
        String::from_utf8(out.stdout).unwrap()
    }
    fn write(&self, rel: &str, text: &str) {
        let p = self.0.join(rel);
        if let Some(parent) = p.parent() {
            fs::create_dir_all(parent).unwrap();
        }
        fs::write(p, text).unwrap();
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
fn ok_json(dir: &Path, args: &[&str]) -> Value {
    let out = run(dir, args);
    assert!(
        out.status.success(),
        "args {:?} stderr {}",
        args,
        String::from_utf8_lossy(&out.stderr)
    );
    serde_json::from_slice(&out.stdout)
        .unwrap_or_else(|_| panic!("not json: {}", String::from_utf8_lossy(&out.stdout)))
}
#[test]
fn run_scope_reports_source_change_all_and_active_contract_hashes() {
    let temp = Temp::new();
    temp.write("pentapro/changes/alpha/change.md", "contract\n");
    temp.write(
        "pentapro/changes/archive/2026-01-01_old/change.md",
        "archived\n",
    );
    temp.write("docs/agents/note.md", "process\n");
    temp.git(&["add", "pentapro", "docs/agents"]);
    temp.git(&["commit", "-qm", "change"]);
    let native = ok_json(&temp.0, &["run", "scope", "--json"]);
    let data = &native["data"];
    for key in ["source", "change", "all"] {
        let value = data[key].as_str().unwrap();
        assert_eq!(value.len(), 64, "{key}");
        assert!(
            value
                .bytes()
                .all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase())
        );
    }
    assert_eq!(data["head"].as_str().unwrap().len(), 40);
    assert_ne!(data["change"], data["all"]);
    assert_ne!(data["source"], data["all"]);
    let contracts = data["contracts"].as_object().unwrap();
    assert!(contracts.contains_key("pentapro/changes/alpha/change.md"));
    assert!(!contracts.contains_key("pentapro/changes/archive/2026-01-01_old/change.md"));
    assert_eq!(
        contracts["pentapro/changes/alpha/change.md"]
            .as_str()
            .unwrap()
            .len(),
        64
    );
    assert!(!contracts.contains_key("docs/agents/note.md"));

    let before = data.clone();
    temp.write("pentapro/changes/alpha/change.md", "changed contract\n");
    let edited = ok_json(&temp.0, &["run", "scope", "--json"])["data"].clone();
    assert_eq!(edited["source"], before["source"]);
    assert_ne!(edited["change"], before["change"]);
    assert_ne!(edited["all"], before["all"]);
    assert_ne!(
        edited["contracts"]["pentapro/changes/alpha/change.md"],
        contracts["pentapro/changes/alpha/change.md"]
    );
    temp.write("docs/agents/note.md", "changed process\n");
    let process_edit = ok_json(&temp.0, &["run", "scope", "--json"])["data"].clone();
    assert_eq!(process_edit["source"], edited["source"]);
    assert_ne!(process_edit["all"], edited["all"]);

    let human = run(&temp.0, &["run", "scope"]);
    assert!(human.status.success());
    assert!(String::from_utf8_lossy(&human.stdout).contains("Scope: source "));
}

fn init_run_with_shipper(temp: &Temp) {
    ok_json(
        &temp.0,
        &[
            "run",
            "init",
            "--run-id",
            "demo-run",
            "--objective",
            "Receipt fixture",
            "--contract",
            "issue/1",
            "--json",
        ],
    );
    let scope = ok_json(&temp.0, &["run", "scope", "--json"]);
    let source = scope["data"]["source"].as_str().unwrap();
    let events = [
        json!({"schema_version":1,"event_id":"ship-request","invocation_id":"ship-1","run_id":"demo-run","event_type":"dispatch_requested","occurred_at":"2026-12-19T12:00:00Z","role":"factory-shipper","task_id":"ship","attempt":1,"reason":"publish","expected_outcome":"pushed","input_snapshot":source}),
        json!({"schema_version":1,"event_id":"ship-dispatched","invocation_id":"ship-1","run_id":"demo-run","event_type":"dispatched","occurred_at":"2026-12-19T12:00:01Z","agent_id":"agent-1"}),
        json!({"schema_version":1,"event_id":"ship-completed","invocation_id":"ship-1","run_id":"demo-run","event_type":"completed","occurred_at":"2026-12-19T12:00:02Z","outcome":"pushed"}),
    ];
    let unique = NEXT.fetch_add(1, Ordering::Relaxed);
    for (index, event) in events.iter().enumerate() {
        let path = std::env::temp_dir().join(format!(
            "pentapro-event-{}-{unique}-{index}.json",
            std::process::id()
        ));
        fs::write(&path, serde_json::to_vec(event).unwrap()).unwrap();
        ok_json(
            &temp.0,
            &[
                "events",
                "append",
                "--run-id",
                "demo-run",
                "--input",
                path.to_str().unwrap(),
                "--json",
            ],
        );
        let _ = fs::remove_file(&path);
    }
    let scope = ok_json(&temp.0, &["run", "scope", "--json"]);
    let record_path = temp.0.join("docs/agents/runs/demo-run/run.json");
    let mut record: Value = serde_json::from_slice(&fs::read(&record_path).unwrap()).unwrap();
    record["gates"] = json!([{"id":"check-1","kind":"review","required":true,"status":"passed","snapshot":scope["data"]["source"],"evidence":"report","reason":null}]);
    fs::write(&record_path, serde_json::to_vec_pretty(&record).unwrap()).unwrap();
    temp.git(&["add", "docs/agents/runs/demo-run"]);
    temp.git(&["commit", "-qm", "base run records"]);
}

#[test]
fn delivery_receipt_classifies_and_validates_closeout_like_python_helper() {
    let temp = Temp::new();
    init_run_with_shipper(&temp);
    let base = temp.git(&["rev-parse", "HEAD"]).trim().to_owned();
    let scope = ok_json(&temp.0, &["run", "scope", "--json"]);
    let path = temp.0.join("docs/agents/runs/demo-run/run.json");
    let mut record: Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
    record["record_version"] = json!(2);
    record["snapshot"] = json!({"fingerprint": scope["data"]["all"], "head": base});
    record["history"] = json!([
        {"record_version":1,"state":"INTAKE","snapshot":scope["data"]["all"],"orchestrator":"main-session"},
        {"record_version":2,"state":"DONE","snapshot":scope["data"]["all"],"orchestrator":"main-session"}
    ]);
    record["state"] = json!("DONE");
    record["tasks"] = json!([{"id":"t1","owner":"orchestrator","status":"done","evidence":"done"}]);
    record["operations"] = json!([
        {"id":"commit-1","kind":"commit","authorization":"dev","status":"confirmed","expected_revision":base,"observation":"commit"},
        {"id":"push-1","kind":"push","authorization":"dev","status":"confirmed","expected_revision":base,"observation":"push"}
    ]);
    record["next_action"] = json!("done");
    fs::write(&path, serde_json::to_vec_pretty(&record).unwrap()).unwrap();
    temp.git(&["add", "docs/agents/runs/demo-run/run.json"]);
    let result = run(
        &temp.0,
        &[
            "delivery",
            "receipt",
            "--project",
            temp.0.to_str().unwrap(),
            "--base",
            &base,
            "--staged",
            "--validate",
            "--json",
        ],
    );
    assert!(
        result.status.success(),
        "stderr {}",
        String::from_utf8_lossy(&result.stderr)
    );
    let value: Value = serde_json::from_slice(&result.stdout).unwrap();
    assert_eq!(value["data"]["mode"], "receipts");
    assert_eq!(value["data"]["run_id"], "demo-run");
    assert_eq!(value["data"]["validated"], true);
    let gh = run(
        &temp.0,
        &[
            "delivery",
            "receipt",
            "--project",
            temp.0.to_str().unwrap(),
            "--base",
            &base,
            "--staged",
            "--github-output",
        ],
    );
    assert!(gh.status.success());
    assert_eq!(
        String::from_utf8_lossy(&gh.stdout).trim(),
        "receipts_only=true"
    );

    fs::write(temp.0.join("README.md"), "changed\n").unwrap();
    temp.git(&["add", "README.md"]);
    let full = run(
        &temp.0,
        &[
            "delivery",
            "receipt",
            "--project",
            temp.0.to_str().unwrap(),
            "--base",
            &base,
            "--staged",
            "--json",
        ],
    );
    assert!(full.status.success());
    let value: Value = serde_json::from_slice(&full.stdout).unwrap();
    assert_eq!(value["data"]["mode"], "full");
    assert!(
        !run(
            &temp.0,
            &[
                "delivery",
                "receipt",
                "--project",
                temp.0.to_str().unwrap(),
                "--base",
                &base,
                "--staged",
                "--validate"
            ]
        )
        .status
        .success()
    );
}

#[test]
fn host_check_reports_metadata_and_body_drift_and_matches_python_statuses() {
    let temp = Temp::new();
    let templates =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("skills/setup-pentapro/assets/agents");
    let roles = [
        "factory-spec",
        "factory-implementer",
        "factory-verifier",
        "factory-reviewer",
        "factory-retrospective",
        "factory-shipper",
    ];
    for role in roles {
        let text = fs::read_to_string(templates.join(role).join("opencode.md")).unwrap();
        let custom = if role == "factory-verifier" {
            text.replacen("---\n", "---\nmodel: custom-model\n", 1)
        } else if role == "factory-spec" {
            format!("{text}\nextra body line\n")
        } else {
            text
        };
        temp.write(&format!(".opencode/agents/{role}.md"), &custom);
    }
    let out = run(
        &temp.0,
        &[
            "host",
            "check",
            "--project",
            temp.0.to_str().unwrap(),
            "--templates",
            templates.to_str().unwrap(),
            "--host",
            "opencode",
            "--json",
        ],
    );
    assert_eq!(
        out.status.code(),
        Some(1),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let value: Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(value["status"], "review-required");
    assert_eq!(value["hosts"], json!(["opencode"]));
    let profiles = value["profiles"].as_array().unwrap();
    assert_eq!(profiles.len(), 6);
    let spec = profiles
        .iter()
        .find(|p| p["role"] == "factory-spec")
        .unwrap();
    assert_eq!(spec["status"], "review-required");
    assert_eq!(spec["metadata_customized"], false);
    assert!(spec["expected_body_sha256"].as_str().unwrap().len() == 64);
    let verifier = profiles
        .iter()
        .find(|p| p["role"] == "factory-verifier")
        .unwrap();
    assert_eq!(verifier["status"], "current");
    assert_eq!(verifier["metadata_customized"], true);
    let empty = Temp::new();
    let none = run(
        &empty.0,
        &[
            "host",
            "check",
            "--project",
            empty.0.to_str().unwrap(),
            "--templates",
            templates.to_str().unwrap(),
            "--json",
        ],
    );
    assert_eq!(none.status.code(), Some(2));
    let value: Value = serde_json::from_slice(&none.stdout).unwrap();
    assert_eq!(value["status"], "unconfigured");
}

#[test]
fn setup_git_templates_matches_python_merge_and_is_idempotent() {
    let temp = Temp::new();
    let templates = Path::new(env!("CARGO_MANIFEST_DIR")).join("skills/setup-pentapro/assets");
    temp.write(".gitignore", "\u{feff}project-only\r\nseed\r\n");
    let first = ok_json(
        &temp.0,
        &[
            "setup",
            "git-templates",
            "--project",
            temp.0.to_str().unwrap(),
            "--assets",
            templates.to_str().unwrap(),
            "--json",
        ],
    );
    let outcomes: Vec<String> = first["data"]["outcomes"]
        .as_array()
        .unwrap()
        .iter()
        .map(|v| v.as_str().unwrap().to_owned())
        .collect();
    assert!(outcomes.iter().any(|o| o == "merged .gitignore"));
    assert!(outcomes.iter().any(|o| o == "created .gitattributes"));
    assert!(
        fs::read_to_string(temp.0.join(".gitignore"))
            .unwrap()
            .starts_with('\u{feff}')
    );
    let content = fs::read(temp.0.join(".gitignore")).unwrap();
    assert!(content.windows(2).any(|pair| pair == b"\r\n"));
    let second = ok_json(
        &temp.0,
        &[
            "setup",
            "git-templates",
            "--project",
            temp.0.to_str().unwrap(),
            "--assets",
            templates.to_str().unwrap(),
            "--json",
        ],
    );
    assert_eq!(second["data"]["changed"], false);
    assert!(
        second["data"]["outcomes"]
            .as_array()
            .unwrap()
            .iter()
            .all(|v| v.as_str().unwrap().starts_with("unchanged"))
    );
    assert_eq!(fs::read(temp.0.join(".gitignore")).unwrap(), content);
}

#[test]
fn delivery_receipt_rejects_corrupt_closeouts_and_reports_full_scope() {
    let temp = Temp::new();
    init_run_with_shipper(&temp);
    let base = temp.git(&["rev-parse", "HEAD"]).trim().to_owned();
    let scope = ok_json(&temp.0, &["run", "scope", "--json"]);
    let path = temp.0.join("docs/agents/runs/demo-run/run.json");
    let good: Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
    let write_closeout = |record: &Value| {
        fs::write(&path, serde_json::to_vec_pretty(record).unwrap()).unwrap();
    };
    let mut record = good.clone();
    record["record_version"] = json!(2);
    record["snapshot"] = json!({"fingerprint": scope["data"]["all"], "head": base});
    record["history"] = json!([
        {"record_version":1,"state":"INTAKE","snapshot":scope["data"]["all"],"orchestrator":"main-session"},
        {"record_version":2,"state":"DONE","snapshot":scope["data"]["all"],"orchestrator":"main-session"}
    ]);
    record["state"] = json!("DONE");
    record["tasks"] = json!([{"id":"t1","owner":"orchestrator","status":"done","evidence":"done"}]);
    record["operations"] = json!([
        {"id":"commit-1","kind":"commit","authorization":"dev","status":"confirmed","expected_revision":base,"observation":"commit"},
        {"id":"push-1","kind":"push","authorization":"dev","status":"confirmed","expected_revision":base,"observation":"push"}
    ]);
    record["next_action"] = json!("done");

    // Staged validation rejects an unstaged dirty file when the index is what is validated.
    write_closeout(&record);
    temp.git(&["add", "docs/agents/runs/demo-run/run.json"]);
    fs::write(&path, "{bad json").unwrap();
    let staged = run(
        &temp.0,
        &[
            "delivery",
            "receipt",
            "--project",
            temp.0.to_str().unwrap(),
            "--base",
            &base,
            "--staged",
            "--validate",
            "--json",
        ],
    );
    assert!(
        staged.status.success(),
        "{}",
        String::from_utf8_lossy(&staged.stderr)
    );
    let value: Value = serde_json::from_slice(&staged.stdout).unwrap();
    assert_eq!(value["data"]["validated"], true);

    // Restore clean valid state, then reject a restamped fingerprint.
    write_closeout(&record);
    temp.git(&["add", "docs/agents/runs/demo-run/run.json"]);
    let mut corrupt = record.clone();
    corrupt["snapshot"]["fingerprint"] = json!("a".repeat(64));
    corrupt["history"][1]["snapshot"] = json!("a".repeat(64));
    write_closeout(&corrupt);
    temp.git(&["add", "docs/agents/runs/demo-run/run.json"]);
    let bad = run(
        &temp.0,
        &[
            "delivery",
            "receipt",
            "--project",
            temp.0.to_str().unwrap(),
            "--base",
            &base,
            "--staged",
            "--validate",
            "--json",
        ],
    );
    assert_eq!(bad.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&bad.stderr).contains("Source fingerprint changed"));

    // A pending required gate cannot be hidden inside a receipt-only closeout.
    corrupt = record.clone();
    corrupt["gates"][0]["status"] = json!("pending");
    write_closeout(&corrupt);
    temp.git(&["add", "docs/agents/runs/demo-run/run.json"]);
    assert_eq!(
        run(
            &temp.0,
            &[
                "delivery",
                "receipt",
                "--project",
                temp.0.to_str().unwrap(),
                "--base",
                &base,
                "--staged",
                "--validate"
            ]
        )
        .status
        .code(),
        Some(2)
    );

    // A planned primary operation is rejected during receipt validation.
    corrupt = record.clone();
    corrupt["state"] = json!("SHIP");
    corrupt["history"][1]["state"] = json!("SHIP");
    corrupt["operations"][1]["status"] = json!("planned");
    write_closeout(&corrupt);
    temp.git(&["add", "docs/agents/runs/demo-run/run.json"]);
    let unconfirmed = run(
        &temp.0,
        &[
            "delivery",
            "receipt",
            "--project",
            temp.0.to_str().unwrap(),
            "--base",
            &base,
            "--staged",
            "--validate",
            "--json",
        ],
    );
    assert_eq!(unconfirmed.status.code(), Some(2));
    assert!(
        String::from_utf8_lossy(&unconfirmed.stderr)
            .contains("Primary commit and push must be confirmed"),
        "{}",
        String::from_utf8_lossy(&unconfirmed.stderr)
    );

    // Unknown history and source edits classify as full scope, not receipts.
    let unknown = run(
        &temp.0,
        &[
            "delivery",
            "receipt",
            "--project",
            temp.0.to_str().unwrap(),
            "--base",
            &"0".repeat(40),
            "--json",
        ],
    );
    assert!(unknown.status.success());
    let value: Value = serde_json::from_slice(&unknown.stdout).unwrap();
    assert_eq!(value["data"]["mode"], "full");
    assert!(
        value["data"]["reason"]
            .as_str()
            .unwrap()
            .contains("Commit does not exist"),
        "{value}"
    );

    let short = run(
        &temp.0,
        &[
            "delivery",
            "receipt",
            "--project",
            temp.0.to_str().unwrap(),
            "--base",
            "abc",
            "--json",
        ],
    );
    assert!(short.status.success());
    let value: Value = serde_json::from_slice(&short.stdout).unwrap();
    assert_eq!(value["data"]["mode"], "full");
    assert!(
        value["data"]["reason"]
            .as_str()
            .unwrap()
            .contains("Expected a complete commit SHA"),
        "{value}"
    );
    assert!(
        !value["data"]["reason"]
            .as_str()
            .unwrap()
            .contains("Unknown comparison history"),
        "{value}"
    );
    let short_validate = run(
        &temp.0,
        &[
            "delivery",
            "receipt",
            "--project",
            temp.0.to_str().unwrap(),
            "--base",
            "abc",
            "--validate",
            "--json",
        ],
    );
    assert_eq!(short_validate.status.code(), Some(2));
    let error: Value = serde_json::from_slice(&short_validate.stderr).unwrap();
    assert_eq!(error["error"]["code"], "invalid_content");
    let message = error["error"]["message"].as_str().unwrap();
    assert!(
        message.contains("Expected a complete commit SHA"),
        "{error}"
    );
    assert!(!message.contains("Unknown comparison history"), "{error}");
    assert!(!message.contains("Not a receipt-only closeout"), "{error}");
    let unknown_validate = run(
        &temp.0,
        &[
            "delivery",
            "receipt",
            "--project",
            temp.0.to_str().unwrap(),
            "--base",
            &"0".repeat(40),
            "--validate",
            "--json",
        ],
    );
    assert_eq!(unknown_validate.status.code(), Some(2));
    let error: Value = serde_json::from_slice(&unknown_validate.stderr).unwrap();
    assert!(
        error["error"]["message"]
            .as_str()
            .unwrap()
            .contains("Commit does not exist"),
        "{error}"
    );
    let gh = run(
        &temp.0,
        &[
            "delivery",
            "receipt",
            "--project",
            temp.0.to_str().unwrap(),
            "--base",
            &"0".repeat(40),
            "--github-output",
        ],
    );
    assert_eq!(
        String::from_utf8_lossy(&gh.stdout).trim(),
        "receipts_only=false"
    );
    write_closeout(&record);
    temp.git(&["add", "docs/agents/runs/demo-run/run.json"]);
    temp.git(&["commit", "-qm", "closeout"]);
    let head = temp.git(&["rev-parse", "HEAD"]).trim().to_owned();
    let committed = run(
        &temp.0,
        &[
            "delivery",
            "receipt",
            "--project",
            temp.0.to_str().unwrap(),
            "--base",
            &base,
            "--head",
            &head,
            "--validate",
            "--json",
        ],
    );
    assert!(
        committed.status.success(),
        "{}",
        String::from_utf8_lossy(&committed.stderr)
    );
    let value: Value = serde_json::from_slice(&committed.stdout).unwrap();
    assert_eq!(value["data"]["base"], base);
    assert_eq!(value["data"]["validated"], true);
    temp.write("README.md", "changed\n");
    temp.git(&["add", "README.md"]);
    let mixed = run(
        &temp.0,
        &[
            "delivery",
            "receipt",
            "--project",
            temp.0.to_str().unwrap(),
            "--base",
            &base,
            "--staged",
            "--json",
        ],
    );
    let value: Value = serde_json::from_slice(&mixed.stdout).unwrap();
    assert_eq!(value["data"]["mode"], "full");
}

#[test]
fn host_check_rejects_symlink_root_and_reports_codex_metadata_drift() {
    let temp = Temp::new();
    let templates =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("skills/setup-pentapro/assets/agents");
    let roles = [
        "factory-spec",
        "factory-implementer",
        "factory-verifier",
        "factory-reviewer",
        "factory-retrospective",
        "factory-shipper",
    ];
    for role in roles {
        let text = fs::read_to_string(templates.join(role).join("codex.toml")).unwrap();
        let custom = if role == "factory-verifier" {
            text.replacen(
                "name = \"factory_verifier\"",
                "name = \"custom_verifier\"",
                1,
            )
        } else {
            text
        };
        temp.write(&format!(".codex/agents/{role}.toml"), &custom);
    }
    let out = run(
        &temp.0,
        &[
            "host",
            "check",
            "--project",
            temp.0.to_str().unwrap(),
            "--templates",
            templates.to_str().unwrap(),
            "--host",
            "codex",
            "--json",
        ],
    );
    assert_eq!(
        out.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let value: Value = serde_json::from_slice(&out.stdout).unwrap();
    let verifier = value["profiles"]
        .as_array()
        .unwrap()
        .iter()
        .find(|p| p["role"] == "factory-verifier")
        .unwrap();
    assert_eq!(verifier["status"], "current");
    assert_eq!(verifier["metadata_customized"], true);
    let spec = value["profiles"]
        .as_array()
        .unwrap()
        .iter()
        .find(|p| p["role"] == "factory-spec")
        .unwrap();
    assert_eq!(spec["metadata_customized"], false);

    #[cfg(unix)]
    {
        use std::os::unix::fs::symlink;
        let link = temp
            .0
            .parent()
            .unwrap()
            .join(format!("pentapro-profile-link-{}", std::process::id()));
        let _ = fs::remove_file(&link);
        symlink(&temp.0, &link).unwrap();
        let linked = run(
            &temp.0,
            &[
                "host",
                "check",
                "--project",
                link.to_str().unwrap(),
                "--templates",
                templates.to_str().unwrap(),
                "--json",
            ],
        );
        assert_eq!(linked.status.code(), Some(2));
        let value: Value = serde_json::from_slice(&linked.stdout).unwrap();
        assert_eq!(value["status"], "invalid");
        let _ = fs::remove_file(&link);

        let profile = temp.0.join(".codex/agents/factory-spec.toml");
        let outside = temp.0.join("outside.txt");
        fs::write(&outside, "outside\n").unwrap();
        fs::remove_file(&profile).unwrap();
        symlink(&outside, &profile).unwrap();
        let symlinked = run(
            &temp.0,
            &[
                "host",
                "check",
                "--project",
                temp.0.to_str().unwrap(),
                "--templates",
                templates.to_str().unwrap(),
                "--host",
                "codex",
                "--json",
            ],
        );
        assert_eq!(symlinked.status.code(), Some(1));
        let value: Value = serde_json::from_slice(&symlinked.stdout).unwrap();
        let spec = value["profiles"]
            .as_array()
            .unwrap()
            .iter()
            .find(|p| p["role"] == "factory-spec")
            .unwrap();
        assert_eq!(spec["status"], "invalid");
        assert_eq!(spec["reason"], "symbolic-link path refused");
    }
}

#[test]
fn tracked_copilot_profiles_are_current_against_shipped_templates() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let templates = root.join("skills/setup-pentapro/assets/agents");
    let out = run(
        root,
        &[
            "host",
            "check",
            "--project",
            root.to_str().unwrap(),
            "--templates",
            templates.to_str().unwrap(),
            "--host",
            "github-copilot",
            "--json",
        ],
    );
    assert_eq!(
        out.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let value: Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(value["status"], "current");
    let profiles = value["profiles"].as_array().unwrap();
    assert_eq!(profiles.len(), 6);
    let roles: std::collections::BTreeSet<&str> = profiles
        .iter()
        .map(|profile| profile["role"].as_str().unwrap())
        .collect();
    assert_eq!(
        roles,
        [
            "factory-implementer",
            "factory-retrospective",
            "factory-reviewer",
            "factory-shipper",
            "factory-spec",
            "factory-verifier",
        ]
        .into_iter()
        .collect()
    );
    for profile in profiles {
        assert_eq!(profile["status"], "current");
        assert_eq!(profile["metadata_customized"], false);
    }
}

#[test]
fn host_inventory_recognizes_canonical_antigravity_metadata() {
    let temp = Temp::new();
    let templates =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("skills/setup-pentapro/assets/agents");
    let roles = [
        "factory-spec",
        "factory-implementer",
        "factory-verifier",
        "factory-reviewer",
        "factory-retrospective",
        "factory-shipper",
    ];
    temp.write(".agents/agents/.keep", "");
    for role in roles {
        let text = fs::read_to_string(templates.join(role).join("antigravity.md")).unwrap();
        temp.write(&format!(".agents/agents/{role}.md"), &text);
    }
    let out = run(
        &temp.0,
        &[
            "host",
            "inventory",
            "--project",
            temp.0.to_str().unwrap(),
            "--json",
        ],
    );
    assert_eq!(
        out.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let value: Value = serde_json::from_slice(&out.stdout).unwrap();
    let antigravity = value["data"]["hosts"]
        .as_array()
        .unwrap()
        .iter()
        .find(|host| host["host"] == "antigravity")
        .unwrap();
    let profiles = antigravity["profiles"].as_array().unwrap();
    assert_eq!(profiles.len(), 6);
    for profile in profiles {
        assert_eq!(profile["status"], "valid");
        assert_eq!(profile["unknown_key_count"], 0, "{profile}");
        assert_eq!(profile["declared"]["subagent"], "true");
    }
}

#[test]
fn host_check_validates_toml_tables_and_rejects_unterminated_profiles() {
    let temp = Temp::new();
    let templates =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("skills/setup-pentapro/assets/agents");
    let roles = [
        "factory-spec",
        "factory-implementer",
        "factory-verifier",
        "factory-reviewer",
        "factory-retrospective",
        "factory-shipper",
    ];
    let spec_template = fs::read_to_string(templates.join("factory-spec/codex.toml")).unwrap();
    for role in roles {
        let text = fs::read_to_string(templates.join(role).join("codex.toml")).unwrap();
        temp.write(&format!(".codex/agents/{role}.toml"), &text);
    }
    temp.write(
        ".codex/agents/factory-spec.toml",
        &format!("{spec_template}\n[extra] # valid table comment\nvalue = \"ok\"\n"),
    );
    let out = run(
        &temp.0,
        &[
            "host",
            "check",
            "--project",
            temp.0.to_str().unwrap(),
            "--templates",
            templates.to_str().unwrap(),
            "--host",
            "codex",
            "--json",
        ],
    );
    assert_eq!(
        out.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let value: Value = serde_json::from_slice(&out.stdout).unwrap();
    let spec = value["profiles"]
        .as_array()
        .unwrap()
        .iter()
        .find(|p| p["role"] == "factory-spec")
        .unwrap();
    assert_eq!(spec["status"], "current");
    assert_eq!(spec["metadata_customized"], true);

    let semantic_templates = temp.0.join("templates");
    for role in roles {
        let text = fs::read_to_string(templates.join(role).join("codex.toml")).unwrap();
        let text = if role == "factory-spec" {
            format!("{text}\nextra = {{ list = [1, 2], name = \"x\" }}\n")
        } else {
            text
        };
        let path = semantic_templates.join(role).join("codex.toml");
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, text).unwrap();
    }
    temp.write(
        ".codex/agents/factory-spec.toml",
        &format!("{spec_template}\n[extra]\nlist = [\n  1, # comment\n  2,\n]\nname = 'x'\n"),
    );
    let semantic = run(
        &temp.0,
        &[
            "host",
            "check",
            "--project",
            temp.0.to_str().unwrap(),
            "--templates",
            semantic_templates.to_str().unwrap(),
            "--host",
            "codex",
            "--json",
        ],
    );
    assert_eq!(
        semantic.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&semantic.stderr)
    );
    let value: Value = serde_json::from_slice(&semantic.stdout).unwrap();
    let spec = value["profiles"]
        .as_array()
        .unwrap()
        .iter()
        .find(|p| p["role"] == "factory-spec")
        .unwrap();
    assert_eq!(spec["status"], "current");
    assert_eq!(spec["metadata_customized"], false);

    let unterminated = spec_template.trim_end().strip_suffix("\"\"\"").unwrap();
    let trailing = format!("{}garbage\n", spec_template.trim_end());
    let nested = format!("nested = {}1{}\n", "[".repeat(200), "]".repeat(200));
    let long_key = format!(
        "{} = 1\n",
        (0..100)
            .map(|index| format!("k{index}"))
            .collect::<Vec<_>>()
            .join(".")
    );
    for (label, content) in [
        ("unterminated", format!("{unterminated}\n")),
        ("trailing", trailing),
        ("nested", nested),
        ("long_key", long_key),
        ("unicode_escape", "x = \"\\u\u{20ac}\u{20ac}\"\n".to_owned()),
    ] {
        temp.write(".codex/agents/factory-spec.toml", &content);
        let invalid = run(
            &temp.0,
            &[
                "host",
                "check",
                "--project",
                temp.0.to_str().unwrap(),
                "--templates",
                templates.to_str().unwrap(),
                "--host",
                "codex",
                "--json",
            ],
        );
        assert_eq!(invalid.status.code(), Some(1), "{label}");
        let value: Value = serde_json::from_slice(&invalid.stdout).unwrap();
        let spec = value["profiles"]
            .as_array()
            .unwrap()
            .iter()
            .find(|p| p["role"] == "factory-spec")
            .unwrap();
        assert_eq!(spec["status"], "invalid", "{label}");
        assert!(
            spec["reason"].as_str().unwrap().contains("TOML"),
            "{label}: {spec}"
        );
    }
}

#[test]
fn host_check_rejects_invalid_explicit_template_path() {
    let temp = Temp::new();
    temp.write(
        ".opencode/agents/factory-spec.md",
        "---\ndescription: \"Spec\"\nmode: subagent\n---\nbody\n",
    );
    let missing = temp.0.join("missing-templates");
    let regular = temp.0.join("templates-file");
    fs::write(&regular, "not a directory\n").unwrap();
    #[cfg(unix)]
    let cases = {
        let real =
            Path::new(env!("CARGO_MANIFEST_DIR")).join("skills/setup-pentapro/assets/agents");
        let mut cases = vec![("missing", missing), ("regular-file", regular)];
        let link = temp.0.join("linked-templates");
        std::os::unix::fs::symlink(&real, &link).unwrap();
        cases.push(("symlink-directory", link));
        let linked_parent = temp.0.join("linked-parent");
        let parent_target = temp.0.join("real-parent");
        fs::create_dir_all(parent_target.join("agents")).unwrap();
        std::os::unix::fs::symlink(&parent_target, &linked_parent).unwrap();
        cases.push(("symlink-parent", linked_parent.join("agents")));
        cases
    };
    #[cfg(not(unix))]
    let cases = vec![("missing", missing), ("regular-file", regular)];
    for (label, path) in cases {
        for json_flag in [true, false] {
            let mut args = vec![
                "host",
                "check",
                "--project",
                temp.0.to_str().unwrap(),
                "--templates",
                path.to_str().unwrap(),
                "--host",
                "opencode",
            ];
            if json_flag {
                args.push("--json");
            }
            let out = run(&temp.0, &args);
            assert_eq!(
                out.status.code(),
                Some(2),
                "{label} json={json_flag}: {}",
                String::from_utf8_lossy(&out.stderr)
            );
            let value: Value = serde_json::from_slice(&out.stdout).unwrap_or_else(|_| {
                panic!(
                    "{label} json={json_flag}: {}",
                    String::from_utf8_lossy(&out.stdout)
                )
            });
            assert_eq!(value["status"], "invalid", "{label} json={json_flag}");
            assert!(
                value["reason"]
                    .as_str()
                    .unwrap_or_default()
                    .contains("template directory"),
                "{label} json={json_flag}: {value}"
            );
        }
    }
}

#[test]
fn setup_git_templates_refuses_unsafe_targets_without_partial_writes() {
    #[cfg(unix)]
    {
        use std::os::unix::fs::symlink;
        let temp = Temp::new();
        let templates = Path::new(env!("CARGO_MANIFEST_DIR")).join("skills/setup-pentapro/assets");
        let outside = temp
            .0
            .parent()
            .unwrap()
            .join(format!("pentapro-git-outside-{}", std::process::id()));
        fs::write(&outside, "keep").unwrap();
        symlink(&outside, temp.0.join(".gitattributes")).unwrap();
        let out = run(
            &temp.0,
            &[
                "setup",
                "git-templates",
                "--project",
                temp.0.to_str().unwrap(),
                "--assets",
                templates.to_str().unwrap(),
                "--json",
            ],
        );
        assert!(!out.status.success());
        assert!(
            !temp.0.join(".gitignore").exists(),
            "first target must not be written before preflight succeeds"
        );
        assert_eq!(fs::read_to_string(&outside).unwrap(), "keep");
        let _ = fs::remove_file(&outside);

        let invalid = Temp::new();
        invalid.write(".gitignore", "");
        fs::write(invalid.0.join(".gitignore"), [0xff, 0xfe]).unwrap();
        let before = fs::read(invalid.0.join(".gitignore")).unwrap();
        let out = run(
            &invalid.0,
            &[
                "setup",
                "git-templates",
                "--project",
                invalid.0.to_str().unwrap(),
                "--assets",
                templates.to_str().unwrap(),
                "--json",
            ],
        );
        assert!(!out.status.success());
        assert_eq!(fs::read(invalid.0.join(".gitignore")).unwrap(), before);
        assert!(!invalid.0.join(".gitattributes").exists());
    }
}

#[test]
fn events_summary_preserves_invocation_order_and_is_read_only() {
    let temp = Temp::new();
    ok_json(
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
    let scope = ok_json(&temp.0, &["run", "scope", "--json"]);
    let source = scope["data"]["source"].as_str().unwrap();
    let events = [
        json!({"schema_version":1,"event_id":"req-b","invocation_id":"inv-b","run_id":"events-run","event_type":"dispatch_requested","occurred_at":"2026-12-19T12:00:00Z","role":"factory_verifier","task_id":"verify","attempt":1,"reason":"v","expected_outcome":"o","input_snapshot":source}),
        json!({"schema_version":1,"event_id":"req-a","invocation_id":"inv-a","run_id":"events-run","event_type":"dispatch_requested","occurred_at":"2026-12-19T12:00:00Z","role":"factory_implementer","task_id":"impl","attempt":1,"reason":"i","expected_outcome":"o","input_snapshot":source,"model_requested":"m1"}),
        json!({"schema_version":1,"event_id":"disp-a","invocation_id":"inv-a","run_id":"events-run","event_type":"dispatched","occurred_at":"2026-12-19T12:00:01.500000+00:00","agent_id":"agent-a","usage":{"input_tokens":42}}),
        json!({"schema_version":1,"event_id":"done-a","invocation_id":"inv-a","run_id":"events-run","event_type":"completed","occurred_at":"2026-12-19T12:01:01.500000+00:00","outcome":"done","model_observed":"m1","usage":{"input_tokens":null,"output_tokens":11}}),
    ];
    for (index, event) in events.iter().enumerate() {
        let path = std::env::temp_dir().join(format!(
            "pentapro-events-{}-{index}.json",
            std::process::id()
        ));
        fs::write(&path, serde_json::to_vec(event).unwrap()).unwrap();
        ok_json(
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
        );
        let _ = fs::remove_file(&path);
    }
    let summary = ok_json(
        &temp.0,
        &["events", "summary", "--run-id", "events-run", "--json"],
    );
    assert_eq!(summary["data"]["invocation_count"], 2);
    assert_eq!(summary["data"]["invocations"][0]["invocation_id"], "inv-b");
    assert_eq!(summary["data"]["invocations"][1]["invocation_id"], "inv-a");
    assert_eq!(summary["data"]["invocations"][1]["duration_seconds"], 60.0);
    assert_eq!(
        summary["data"]["invocations"][1]["usage"],
        json!({"input_tokens":42,"output_tokens":11,"cost_usd":null})
    );
    assert_eq!(
        summary["data"]["outcomes"],
        json!({"dispatch_requested":1,"completed":1})
    );
    assert_eq!(summary["data"]["open_count"], 1);
    assert!(
        !temp
            .0
            .join("docs/agents/runs/events-run/.run.lock")
            .exists()
    );
    temp.git(&["checkout", "-qb", "other"]);
    let after_branch = ok_json(
        &temp.0,
        &["events", "summary", "--run-id", "events-run", "--json"],
    );
    assert_eq!(
        after_branch["data"]["outcomes"],
        summary["data"]["outcomes"]
    );
}

fn shipper_events(source: &str, terminal: &str, outcome: &str) -> Vec<Value> {
    vec![
        json!({"schema_version":1,"event_id":"ship-request","invocation_id":"ship-1","run_id":"demo-run","event_type":"dispatch_requested","occurred_at":"2026-12-19T12:00:00Z","role":"factory-shipper","task_id":"ship","attempt":1,"reason":"publish","expected_outcome":"pushed","input_snapshot":source}),
        json!({"schema_version":1,"event_id":"ship-dispatched","invocation_id":"ship-1","run_id":"demo-run","event_type":"dispatched","occurred_at":"2026-12-19T12:00:01Z","agent_id":"agent-1"}),
        json!({"schema_version":1,"event_id":"ship-terminal","invocation_id":"ship-1","run_id":"demo-run","event_type":terminal,"occurred_at":"2026-12-19T12:00:02Z","outcome":outcome}),
    ]
}

fn write_events_file(temp: &Temp, events: &[Value]) {
    let mut content = String::new();
    for event in events {
        content.push_str(&serde_json::to_string(event).unwrap());
        content.push('\n');
    }
    temp.write("docs/agents/runs/demo-run/events.jsonl", &content);
}

fn init_run_with_event_file(temp: &Temp, events: &[Value]) -> Value {
    ok_json(
        &temp.0,
        &[
            "run",
            "init",
            "--run-id",
            "demo-run",
            "--objective",
            "Receipt fixture",
            "--contract",
            "issue/1",
            "--json",
        ],
    );
    let scope = ok_json(&temp.0, &["run", "scope", "--json"]);
    write_events_file(temp, events);
    let record_path = temp.0.join("docs/agents/runs/demo-run/run.json");
    let mut record: Value = serde_json::from_slice(&fs::read(&record_path).unwrap()).unwrap();
    record["gates"] = json!([{"id":"check-1","kind":"review","required":true,"status":"passed","snapshot":scope["data"]["source"],"evidence":"report","reason":null}]);
    fs::write(&record_path, serde_json::to_vec_pretty(&record).unwrap()).unwrap();
    temp.git(&["add", "docs/agents/runs/demo-run"]);
    temp.git(&["commit", "-qm", "base run records"]);
    scope["data"].clone()
}

fn write_closeout_record(temp: &Temp, base: &str) {
    let scope = ok_json(&temp.0, &["run", "scope", "--json"]);
    let record_path = temp.0.join("docs/agents/runs/demo-run/run.json");
    let mut record: Value = serde_json::from_slice(&fs::read(&record_path).unwrap()).unwrap();
    record["record_version"] = json!(2);
    record["snapshot"] = json!({"fingerprint": scope["data"]["all"], "head": base});
    record["history"] = json!([
        {"record_version":1,"state":"INTAKE","snapshot":scope["data"]["all"],"orchestrator":"main-session"},
        {"record_version":2,"state":"DONE","snapshot":scope["data"]["all"],"orchestrator":"main-session"}
    ]);
    record["state"] = json!("DONE");
    record["tasks"] = json!([{"id":"t1","owner":"orchestrator","status":"done","evidence":"done"}]);
    record["operations"] = json!([
        {"id":"commit-1","kind":"commit","authorization":"dev","status":"confirmed","expected_revision":base,"observation":"commit"},
        {"id":"push-1","kind":"push","authorization":"dev","status":"confirmed","expected_revision":base,"observation":"push"}
    ]);
    record["next_action"] = json!("done");
    fs::write(&record_path, serde_json::to_vec_pretty(&record).unwrap()).unwrap();
}

fn receipt(temp: &Temp, args: &[&str], base: &str) -> Output {
    let mut all = vec![
        "delivery",
        "receipt",
        "--project",
        temp.0.to_str().unwrap(),
        "--base",
        base,
    ];
    all.extend_from_slice(args);
    run(&temp.0, &all)
}

#[test]
fn delivery_receipt_classifies_direct_delivery_failed_shipper_as_full_scope() {
    let source = "a".repeat(64);
    let temp = Temp::new();
    let failed_events = shipper_events(&source, "failed", "host usage limit");
    init_run_with_event_file(&temp, &failed_events);
    let base = temp.git(&["rev-parse", "HEAD"]).trim().to_owned();
    write_closeout_record(&temp, &base);
    temp.git(&["add", "docs/agents/runs/demo-run/run.json"]);
    let reason =
        "Records-only change has no finished primary factory-shipper invocation; run full checks";

    let staged = receipt(&temp, &["--staged", "--json"], &base);
    assert!(
        staged.status.success(),
        "{}",
        String::from_utf8_lossy(&staged.stderr)
    );
    let value: Value = serde_json::from_slice(&staged.stdout).unwrap();
    assert_eq!(value["data"]["mode"], "full");
    assert_eq!(value["data"]["reason"], reason);
    let gh = receipt(&temp, &["--staged", "--github-output"], &base);
    assert!(gh.status.success());
    assert_eq!(
        String::from_utf8_lossy(&gh.stdout).trim(),
        "receipts_only=false"
    );
    let staged_validate = receipt(&temp, &["--staged", "--validate", "--json"], &base);
    assert_eq!(staged_validate.status.code(), Some(2));
    let error: Value = serde_json::from_slice(&staged_validate.stderr).unwrap();
    assert_eq!(error["error"]["code"], "invalid_content");
    assert_eq!(error["error"]["message"], reason);

    temp.git(&["commit", "-qm", "direct records commit"]);
    let head = temp.git(&["rev-parse", "HEAD"]).trim().to_owned();
    let committed = receipt(&temp, &["--head", &head, "--json"], &base);
    assert!(committed.status.success());
    let value: Value = serde_json::from_slice(&committed.stdout).unwrap();
    assert_eq!(value["data"]["mode"], "full");
    assert_eq!(value["data"]["reason"], reason);
    let gh = receipt(&temp, &["--head", &head, "--github-output"], &base);
    assert!(gh.status.success());
    assert_eq!(
        String::from_utf8_lossy(&gh.stdout).trim(),
        "receipts_only=false"
    );
    let committed_validate = receipt(&temp, &["--head", &head, "--validate", "--json"], &base);
    assert_eq!(committed_validate.status.code(), Some(2));
    let error: Value = serde_json::from_slice(&committed_validate.stderr).unwrap();
    assert_eq!(error["error"]["message"], reason);

    // A dirty working-tree events file cannot turn the committed direct
    // delivery into an eligible receipt-only closeout.
    let completed_events = shipper_events(&source, "completed", "pushed");
    write_events_file(&temp, &completed_events);
    let dirty = receipt(&temp, &["--head", &head, "--json"], &base);
    assert!(dirty.status.success());
    let value: Value = serde_json::from_slice(&dirty.stdout).unwrap();
    assert_eq!(value["data"]["mode"], "full");
    assert_eq!(value["data"]["reason"], reason);
}

#[test]
fn delivery_receipt_classifies_events_only_direct_delivery_as_full_scope() {
    let source = "a".repeat(64);
    let temp = Temp::new();
    let mut open_events = shipper_events(&source, "failed", "host usage limit");
    open_events.truncate(2);
    init_run_with_event_file(&temp, &open_events);
    let base = temp.git(&["rev-parse", "HEAD"]).trim().to_owned();
    let failed_events = shipper_events(&source, "failed", "host usage limit");
    write_events_file(&temp, &failed_events);
    temp.git(&["add", "docs/agents/runs/demo-run/events.jsonl"]);
    temp.git(&["commit", "-qm", "record failed shipper"]);
    let head = temp.git(&["rev-parse", "HEAD"]).trim().to_owned();
    assert_eq!(
        temp.git(&["diff-tree", "--no-commit-id", "--name-only", "-r", &head])
            .trim(),
        "docs/agents/runs/demo-run/events.jsonl"
    );
    let classified = receipt(&temp, &["--head", &head, "--json"], &base);
    assert!(classified.status.success());
    let value: Value = serde_json::from_slice(&classified.stdout).unwrap();
    assert_eq!(value["data"]["mode"], "full");
    assert_eq!(
        value["data"]["reason"],
        "Records-only change has no finished primary factory-shipper invocation; run full checks"
    );
    let gh = receipt(&temp, &["--head", &head, "--github-output"], &base);
    assert_eq!(
        String::from_utf8_lossy(&gh.stdout).trim(),
        "receipts_only=false"
    );
    let validate = receipt(&temp, &["--head", &head, "--validate", "--json"], &base);
    assert_eq!(validate.status.code(), Some(2));
    let error: Value = serde_json::from_slice(&validate.stderr).unwrap();
    assert_eq!(
        error["error"]["message"],
        "Records-only change has no finished primary factory-shipper invocation; run full checks"
    );
}

#[test]
fn delivery_receipt_keeps_malformed_and_unfinished_records_in_receipt_lane() {
    let source = "a".repeat(64);

    // Unfinished invocation history stays in the receipt lane and fails validation.
    let unfinished = Temp::new();
    let mut open_events = shipper_events(&source, "completed", "pushed");
    open_events.truncate(2);
    init_run_with_event_file(&unfinished, &open_events);
    let base = unfinished.git(&["rev-parse", "HEAD"]).trim().to_owned();
    write_closeout_record(&unfinished, &base);
    unfinished.git(&["add", "docs/agents/runs/demo-run/run.json"]);
    let classified = receipt(&unfinished, &["--staged", "--json"], &base);
    assert!(classified.status.success());
    let value: Value = serde_json::from_slice(&classified.stdout).unwrap();
    assert_eq!(value["data"]["mode"], "receipts");
    assert_eq!(value["data"]["run_id"], "demo-run");
    let gh = receipt(&unfinished, &["--staged", "--github-output"], &base);
    assert_eq!(
        String::from_utf8_lossy(&gh.stdout).trim(),
        "receipts_only=true"
    );
    let validate = receipt(&unfinished, &["--staged", "--validate", "--json"], &base);
    assert_eq!(validate.status.code(), Some(2));
    let error: Value = serde_json::from_slice(&validate.stderr).unwrap();
    assert!(
        error["error"]["message"]
            .as_str()
            .unwrap()
            .contains("Unfinished invocation in closeout"),
        "{error}"
    );

    // Transition-invalid events stay in the receipt lane and fail validation.
    let invalid = Temp::new();
    let mut invalid_events = shipper_events(&source, "completed", "pushed");
    invalid_events.remove(1);
    init_run_with_event_file(&invalid, &invalid_events);
    let base = invalid.git(&["rev-parse", "HEAD"]).trim().to_owned();
    write_closeout_record(&invalid, &base);
    invalid.git(&["add", "docs/agents/runs/demo-run/run.json"]);
    let classified = receipt(&invalid, &["--staged", "--json"], &base);
    assert!(classified.status.success());
    let value: Value = serde_json::from_slice(&classified.stdout).unwrap();
    assert_eq!(value["data"]["mode"], "receipts");
    let gh = receipt(&invalid, &["--staged", "--github-output"], &base);
    assert_eq!(
        String::from_utf8_lossy(&gh.stdout).trim(),
        "receipts_only=true"
    );
    let validate = receipt(&invalid, &["--staged", "--validate", "--json"], &base);
    assert_eq!(validate.status.code(), Some(2));
    let error: Value = serde_json::from_slice(&validate.stderr).unwrap();
    assert!(
        error["error"]["message"]
            .as_str()
            .unwrap()
            .contains("Invalid invocation transition"),
        "{error}"
    );

    // A malformed target run.json is not granted full-lane relief.
    let malformed = Temp::new();
    let failed_events = shipper_events(&source, "failed", "host usage limit");
    init_run_with_event_file(&malformed, &failed_events);
    let base = malformed.git(&["rev-parse", "HEAD"]).trim().to_owned();
    fs::write(
        malformed.0.join("docs/agents/runs/demo-run/run.json"),
        "{not json\n",
    )
    .unwrap();
    malformed.git(&["add", "docs/agents/runs/demo-run/run.json"]);
    malformed.git(&["commit", "-qm", "malformed record"]);
    let head = malformed.git(&["rev-parse", "HEAD"]).trim().to_owned();
    let classified = receipt(&malformed, &["--head", &head, "--json"], &base);
    assert!(classified.status.success());
    let value: Value = serde_json::from_slice(&classified.stdout).unwrap();
    assert_eq!(value["data"]["mode"], "receipts");
    let gh = receipt(&malformed, &["--head", &head, "--github-output"], &base);
    assert_eq!(
        String::from_utf8_lossy(&gh.stdout).trim(),
        "receipts_only=true"
    );
    let validate = receipt(
        &malformed,
        &["--head", &head, "--validate", "--json"],
        &base,
    );
    assert_eq!(validate.status.code(), Some(2));
    let error: Value = serde_json::from_slice(&validate.stderr).unwrap();
    assert_eq!(error["error"]["code"], "invalid_content");
    assert_eq!(
        error["error"]["message"], "JSON object key must be a string",
        "{error}"
    );

    // A parse-invalid target events.jsonl stays in the receipt lane with its
    // specific strict-JSON error.
    let malformed_events = Temp::new();
    let failed_events = shipper_events(&source, "failed", "host usage limit");
    init_run_with_event_file(&malformed_events, &failed_events);
    let base = malformed_events
        .git(&["rev-parse", "HEAD"])
        .trim()
        .to_owned();
    write_closeout_record(&malformed_events, &base);
    let events_path = malformed_events
        .0
        .join("docs/agents/runs/demo-run/events.jsonl");
    let mut events_content = fs::read_to_string(&events_path).unwrap();
    events_content.push_str("{not json\n");
    fs::write(&events_path, events_content).unwrap();
    malformed_events.git(&[
        "add",
        "docs/agents/runs/demo-run/run.json",
        "docs/agents/runs/demo-run/events.jsonl",
    ]);
    malformed_events.git(&["commit", "-qm", "malformed events"]);
    let head = malformed_events
        .git(&["rev-parse", "HEAD"])
        .trim()
        .to_owned();
    let classified = receipt(&malformed_events, &["--head", &head, "--json"], &base);
    assert!(classified.status.success());
    let value: Value = serde_json::from_slice(&classified.stdout).unwrap();
    assert_eq!(value["data"]["mode"], "receipts");
    let gh = receipt(
        &malformed_events,
        &["--head", &head, "--github-output"],
        &base,
    );
    assert_eq!(
        String::from_utf8_lossy(&gh.stdout).trim(),
        "receipts_only=true"
    );
    let validate = receipt(
        &malformed_events,
        &["--head", &head, "--validate", "--json"],
        &base,
    );
    assert_eq!(validate.status.code(), Some(2));
    let error: Value = serde_json::from_slice(&validate.stderr).unwrap();
    assert_eq!(
        error["error"]["message"],
        "JSON object key must be a string"
    );
}

#[test]
fn delivery_receipt_reads_target_state_and_handles_absent_events() {
    let source = "a".repeat(64);

    // --staged uses index events: a dirty working-tree completion cannot make a
    // staged no-shipper record eligible for the receipt lane.
    let inverse = Temp::new();
    let failed_events = shipper_events(&source, "failed", "host usage limit");
    init_run_with_event_file(&inverse, &failed_events);
    let base = inverse.git(&["rev-parse", "HEAD"]).trim().to_owned();
    write_closeout_record(&inverse, &base);
    inverse.git(&["add", "docs/agents/runs/demo-run/run.json"]);
    let completed_events = shipper_events(&source, "completed", "pushed");
    write_events_file(&inverse, &completed_events);
    let classified = receipt(&inverse, &["--staged", "--json"], &base);
    assert!(classified.status.success());
    let value: Value = serde_json::from_slice(&classified.stdout).unwrap();
    assert_eq!(value["data"]["mode"], "full");
    let gh = receipt(&inverse, &["--staged", "--github-output"], &base);
    assert_eq!(
        String::from_utf8_lossy(&gh.stdout).trim(),
        "receipts_only=false"
    );

    // --staged uses index events for validation even when the working tree
    // holds valid failed-shipper events (which would classify full if read).
    let temp = Temp::new();
    init_run_with_shipper(&temp);
    let base = temp.git(&["rev-parse", "HEAD"]).trim().to_owned();
    write_closeout_record(&temp, &base);
    temp.git(&["add", "docs/agents/runs/demo-run/run.json"]);
    write_events_file(&temp, &failed_events);
    let classified = receipt(&temp, &["--staged", "--json"], &base);
    assert!(classified.status.success());
    let value: Value = serde_json::from_slice(&classified.stdout).unwrap();
    assert_eq!(value["data"]["mode"], "receipts");
    let gh = receipt(&temp, &["--staged", "--github-output"], &base);
    assert_eq!(
        String::from_utf8_lossy(&gh.stdout).trim(),
        "receipts_only=true"
    );
    let validate = receipt(&temp, &["--staged", "--validate", "--json"], &base);
    assert!(
        validate.status.success(),
        "{}",
        String::from_utf8_lossy(&validate.stderr)
    );
    let value: Value = serde_json::from_slice(&validate.stdout).unwrap();
    assert_eq!(value["data"]["validated"], true);

    // --head reads the compared commit even when the index holds completed
    // shipper events, and ignores a dirty working-tree events file.
    let committed_target = Temp::new();
    init_run_with_event_file(&committed_target, &failed_events);
    let base = committed_target
        .git(&["rev-parse", "HEAD"])
        .trim()
        .to_owned();
    write_closeout_record(&committed_target, &base);
    committed_target.git(&["add", "docs/agents/runs/demo-run/run.json"]);
    committed_target.git(&["commit", "-qm", "direct records commit"]);
    let head = committed_target
        .git(&["rev-parse", "HEAD"])
        .trim()
        .to_owned();
    write_events_file(&committed_target, &completed_events);
    committed_target.git(&["add", "docs/agents/runs/demo-run/events.jsonl"]);
    let classified = receipt(&committed_target, &["--head", &head, "--json"], &base);
    assert!(classified.status.success());
    let value: Value = serde_json::from_slice(&classified.stdout).unwrap();
    assert_eq!(value["data"]["mode"], "full");
    let gh = receipt(
        &committed_target,
        &["--head", &head, "--github-output"],
        &base,
    );
    assert_eq!(
        String::from_utf8_lossy(&gh.stdout).trim(),
        "receipts_only=false"
    );
    write_events_file(&committed_target, &completed_events);

    // A committed positive receipt lane ignores an opposite dirty working tree.
    let positive = Temp::new();
    init_run_with_shipper(&positive);
    let base = positive.git(&["rev-parse", "HEAD"]).trim().to_owned();
    write_closeout_record(&positive, &base);
    positive.git(&["add", "docs/agents/runs/demo-run/run.json"]);
    positive.git(&["commit", "-qm", "receipt closeout"]);
    let head = positive.git(&["rev-parse", "HEAD"]).trim().to_owned();
    write_events_file(&positive, &failed_events);
    let classified = receipt(&positive, &["--head", &head, "--json"], &base);
    assert!(classified.status.success());
    let value: Value = serde_json::from_slice(&classified.stdout).unwrap();
    assert_eq!(value["data"]["mode"], "receipts");
    let validate = receipt(&positive, &["--head", &head, "--validate", "--json"], &base);
    assert!(
        validate.status.success(),
        "{}",
        String::from_utf8_lossy(&validate.stderr)
    );
    let value: Value = serde_json::from_slice(&validate.stdout).unwrap();
    assert_eq!(value["data"]["validated"], true);

    // A run with no events.jsonl and a structurally valid record is a
    // zero-invocation direct delivery, not a receipt-only closeout.
    let absent = Temp::new();
    ok_json(
        &absent.0,
        &[
            "run",
            "init",
            "--run-id",
            "demo-run",
            "--objective",
            "Receipt fixture",
            "--contract",
            "issue/1",
            "--json",
        ],
    );
    let scope = ok_json(&absent.0, &["run", "scope", "--json"]);
    let record_path = absent.0.join("docs/agents/runs/demo-run/run.json");
    let mut record: Value = serde_json::from_slice(&fs::read(&record_path).unwrap()).unwrap();
    record["gates"] = json!([{"id":"check-1","kind":"review","required":true,"status":"passed","snapshot":scope["data"]["source"],"evidence":"report","reason":null}]);
    fs::write(&record_path, serde_json::to_vec_pretty(&record).unwrap()).unwrap();
    absent.git(&["add", "docs/agents/runs/demo-run"]);
    absent.git(&["commit", "-qm", "base run record without events"]);
    let base = absent.git(&["rev-parse", "HEAD"]).trim().to_owned();
    write_closeout_record(&absent, &base);
    absent.git(&["add", "docs/agents/runs/demo-run/run.json"]);
    let classified = receipt(&absent, &["--staged", "--json"], &base);
    assert!(classified.status.success());
    let value: Value = serde_json::from_slice(&classified.stdout).unwrap();
    assert_eq!(value["data"]["mode"], "full");
    assert_eq!(
        value["data"]["reason"],
        "Records-only change has no finished primary factory-shipper invocation; run full checks"
    );
    let gh = receipt(&absent, &["--staged", "--github-output"], &base);
    assert_eq!(
        String::from_utf8_lossy(&gh.stdout).trim(),
        "receipts_only=false"
    );
    let reason =
        "Records-only change has no finished primary factory-shipper invocation; run full checks";
    let staged_validate = receipt(&absent, &["--staged", "--validate", "--json"], &base);
    assert_eq!(staged_validate.status.code(), Some(2));
    let error: Value = serde_json::from_slice(&staged_validate.stderr).unwrap();
    assert_eq!(error["error"]["message"], reason);
    absent.git(&["commit", "-qm", "direct records commit"]);
    let head = absent.git(&["rev-parse", "HEAD"]).trim().to_owned();
    let committed = receipt(&absent, &["--head", &head, "--json"], &base);
    assert!(committed.status.success());
    let value: Value = serde_json::from_slice(&committed.stdout).unwrap();
    assert_eq!(value["data"]["mode"], "full");
    let committed_validate = receipt(&absent, &["--head", &head, "--validate", "--json"], &base);
    assert_eq!(committed_validate.status.code(), Some(2));
    let error: Value = serde_json::from_slice(&committed_validate.stderr).unwrap();
    assert_eq!(error["error"]["message"], reason);
}
