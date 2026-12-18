use serde_json::{Value, json};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::sync::atomic::{AtomicU64, Ordering};

static NEXT: AtomicU64 = AtomicU64::new(0);

#[cfg(unix)]
const EXIT_ZERO: [&str; 3] = ["sh", "-c", "exit 0"];
#[cfg(windows)]
const EXIT_ZERO: [&str; 3] = ["cmd", "/c", "exit 0"];
struct Temp(PathBuf);
impl Temp {
    fn new() -> Self {
        let path = std::env::temp_dir().join(format!(
            "pentapro-plan-{}-{}",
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
fn task(id: &str, deps: &[&str], scope: &str, criterion: &str) -> Value {
    json!({
        "id": id,
        "deps": deps,
        "owner": "factory_implementer",
        "write_scopes": [scope],
        "criteria": [{"id": criterion, "statement": "Criterion is demonstrated."}],
        "tdd": false,
        "status": "pending",
        "evidence": [],
    })
}
fn plan(tasks: Vec<Value>) -> Value {
    json!({"schema_version": 1, "run_id": "plan-run", "plan_version": 1, "tasks": tasks})
}
fn write_plan(temp: &Temp, value: &Value) -> PathBuf {
    let path = temp.0.join("plan-input.json");
    fs::write(&path, serde_json::to_vec(value).unwrap()).unwrap();
    path
}
fn init_run(temp: &Temp) {
    ok(
        &temp.0,
        &[
            "run",
            "init",
            "--run-id",
            "plan-run",
            "--objective",
            "Plan",
            "--json",
        ],
    );
}

#[test]
fn plan_next_status_evidence_and_done() {
    let temp = Temp::new();
    temp.seed();
    init_run(&temp);
    let input = write_plan(
        &temp,
        &plan(vec![
            task("a", &[], "src/a/", "a-1"),
            task("b", &["a"], "src/b/", "b-1"),
        ]),
    );
    assert!(
        run(
            &temp.0,
            &[
                "task",
                "plan",
                "init",
                "--run-id",
                "plan-run",
                "--input",
                input.to_str().unwrap(),
                "--json"
            ]
        )
        .status
        .success()
    );
    let validated = ok(
        &temp.0,
        &["task", "validate", "--run-id", "plan-run", "--json"],
    );
    assert_eq!(validated["data"]["valid"], true);
    let first = ok(&temp.0, &["task", "next", "--run-id", "plan-run", "--json"]);
    assert_eq!(first["data"]["tasks"][0]["id"], "a");

    assert!(
        run(
            &temp.0,
            &[
                "task",
                "status",
                "--run-id",
                "plan-run",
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
    let receipt = temp.0.join(".git/receipt.json");
    assert!(
        run(
            &temp.0,
            &[
                "receipt",
                "exec",
                "--repo",
                temp.0.to_str().unwrap(),
                "--receipt",
                receipt.to_str().unwrap(),
                "--timeout",
                "5",
                "--",
                EXIT_ZERO[0],
                EXIT_ZERO[1],
                EXIT_ZERO[2],
            ],
        )
        .status
        .success()
    );
    let evidence = run(
        &temp.0,
        &[
            "task",
            "evidence",
            "--run-id",
            "plan-run",
            "--task",
            "a",
            "--criterion",
            "a-1",
            "--kind",
            "receipt",
            "--locator",
            ".git/receipt.json",
            "--expect-version",
            "2",
            "--json",
        ],
    );
    assert!(
        evidence.status.success(),
        "{}",
        String::from_utf8_lossy(&evidence.stderr)
    );
    let valid = ok(
        &temp.0,
        &["task", "validate", "--run-id", "plan-run", "--json"],
    );
    assert_eq!(valid["data"]["valid"], true);
    fs::write(&receipt, "tampered").unwrap();
    let invalid = run(
        &temp.0,
        &["task", "validate", "--run-id", "plan-run", "--json"],
    );
    assert_eq!(invalid.status.code(), Some(1));
    let data: Value = serde_json::from_slice(&invalid.stdout).unwrap();
    assert_eq!(data["data"]["valid"], false);

    // Path traversal is refused.
    let out = run(
        &temp.0,
        &[
            "task",
            "evidence",
            "--run-id",
            "plan-run",
            "--task",
            "a",
            "--criterion",
            "a-1",
            "--kind",
            "document",
            "--locator",
            "../outside",
            "--expect-version",
            "3",
            "--json",
        ],
    );
    assert!(!out.status.success());
    let error: Value = serde_json::from_slice(&out.stderr).unwrap();
    assert_eq!(error["error"]["code"], "unsafe_path");
}

#[test]
fn cycle_overlap_and_no_execution() {
    let temp = Temp::new();
    temp.seed();
    init_run(&temp);
    let cycle_input = write_plan(
        &temp,
        &plan(vec![
            task("a", &["b"], "src/a/", "a-1"),
            task("b", &["a"], "src/b/", "b-1"),
        ]),
    );
    let out = run(
        &temp.0,
        &[
            "task",
            "plan",
            "init",
            "--run-id",
            "plan-run",
            "--input",
            cycle_input.to_str().unwrap(),
            "--json",
        ],
    );
    assert!(!out.status.success());
    let error: Value = serde_json::from_slice(&out.stderr).unwrap();
    assert_eq!(error["error"]["code"], "task_cycle");

    let overlap_input = write_plan(
        &temp,
        &plan(vec![
            task("a", &[], "src/shared/", "a-1"),
            task("b", &[], "src/shared/", "b-1"),
        ]),
    );
    assert!(
        run(
            &temp.0,
            &[
                "task",
                "plan",
                "init",
                "--run-id",
                "plan-run",
                "--input",
                overlap_input.to_str().unwrap(),
                "--json"
            ]
        )
        .status
        .success()
    );
    let out = run(
        &temp.0,
        &["task", "next", "--run-id", "plan-run", "--all", "--json"],
    );
    assert_eq!(out.status.code(), Some(1));
    let data: Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(data["data"]["status"], "scope_overlap");

    fs::remove_file(temp.0.join("docs/agents/runs/plan-run/plan.json")).unwrap();
    let marker = std::env::temp_dir().join(format!("pentapro-plan-pwn-{}", std::process::id()));
    let _ = fs::remove_file(&marker);
    let mut value = plan(vec![task("a", &[], "src/a/", "a-1")]);
    value["tasks"][0]["criteria"][0]["statement"] =
        Value::String(format!("never execute $(touch {})", marker.display()));
    let input = write_plan(&temp, &value);
    assert!(
        run(
            &temp.0,
            &[
                "task",
                "plan",
                "init",
                "--run-id",
                "plan-run",
                "--input",
                input.to_str().unwrap(),
                "--json"
            ]
        )
        .status
        .success()
    );
    let _ = ok(&temp.0, &["task", "next", "--run-id", "plan-run", "--json"]);
    assert!(!marker.exists());
}

fn init_two_task_plan(temp: &Temp, first_scope: &str, second_scope: &str) {
    temp.seed();
    init_run(temp);
    let input = write_plan(
        temp,
        &plan(vec![
            task("a", &[], first_scope, "a-1"),
            task("b", &[], second_scope, "b-1"),
        ]),
    );
    let out = run(
        &temp.0,
        &[
            "task",
            "plan",
            "init",
            "--run-id",
            "plan-run",
            "--input",
            input.to_str().unwrap(),
            "--json",
        ],
    );
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
}

fn start_running(temp: &Temp, task_id: &str, expected: &str) {
    let out = run(
        &temp.0,
        &[
            "task",
            "status",
            "--run-id",
            "plan-run",
            "--task",
            task_id,
            "--status",
            "running",
            "--expect-version",
            expected,
            "--json",
        ],
    );
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn overlap_detection_normalizes_trailing_slash_across_next_and_running() {
    let pairs = [
        ("src/shared/", "src/shared/deep/"),
        ("src/shared", "src/shared/deep"),
    ];
    for (parent, child) in pairs {
        let context = format!("{parent} vs {child}");

        let temp = Temp::new();
        init_two_task_plan(&temp, parent, child);
        let out = run(
            &temp.0,
            &["task", "next", "--run-id", "plan-run", "--all", "--json"],
        );
        assert_eq!(out.status.code(), Some(1), "next --all: {context}");
        let data: Value = serde_json::from_slice(&out.stdout).unwrap();
        assert_eq!(
            data["data"]["status"], "scope_overlap",
            "next --all: {context}"
        );

        let temp = Temp::new();
        init_two_task_plan(&temp, parent, child);
        start_running(&temp, "a", "1");
        let out = run(&temp.0, &["task", "next", "--run-id", "plan-run", "--json"]);
        assert_eq!(out.status.code(), Some(1), "next: {context}");
        let data: Value = serde_json::from_slice(&out.stdout).unwrap();
        assert_eq!(data["data"]["status"], "scope_overlap", "next: {context}");

        let temp = Temp::new();
        init_two_task_plan(&temp, parent, child);
        start_running(&temp, "a", "1");
        let out = run(
            &temp.0,
            &[
                "task",
                "status",
                "--run-id",
                "plan-run",
                "--task",
                "b",
                "--status",
                "running",
                "--expect-version",
                "2",
                "--json",
            ],
        );
        assert_eq!(out.status.code(), Some(1), "running: {context}");
        let error: Value = serde_json::from_slice(&out.stderr).unwrap();
        assert_eq!(
            error["error"]["code"], "task_scope_overlap",
            "running: {context}"
        );
        let shown = ok(
            &temp.0,
            &["task", "plan", "show", "--run-id", "plan-run", "--json"],
        );
        assert_eq!(
            shown["data"]["plan"]["plan_version"], 2,
            "running: {context}"
        );
        assert_eq!(
            shown["data"]["plan"]["tasks"][1]["status"], "pending",
            "running: {context}"
        );
    }

    let temp = Temp::new();
    init_two_task_plan(&temp, "src/shared/", "src/sharedness/");
    let out = run(
        &temp.0,
        &["task", "next", "--run-id", "plan-run", "--all", "--json"],
    );
    assert_eq!(out.status.code(), Some(0));
    let data: Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(data["data"]["status"], "task");
    assert_eq!(data["data"]["tasks"].as_array().unwrap().len(), 2);
}

fn init_task_with_scopes(temp: &Temp, scopes: &[&str]) -> Output {
    let mut value = plan(vec![task("a", &[], scopes[0], "a-1")]);
    value["tasks"][0]["write_scopes"] = json!(scopes);
    let input = write_plan(temp, &value);
    run(
        &temp.0,
        &[
            "task",
            "plan",
            "init",
            "--run-id",
            "plan-run",
            "--input",
            input.to_str().unwrap(),
            "--json",
        ],
    )
}

#[test]
fn plan_init_rejects_write_scopes_that_are_duplicates_after_normalization() {
    for scopes in [["src/x", "src/x/"], ["src/x/", "src/x"]] {
        let temp = Temp::new();
        temp.seed();
        init_run(&temp);
        let out = init_task_with_scopes(&temp, &scopes);
        assert_eq!(out.status.code(), Some(1), "{scopes:?}");
        let error: Value = serde_json::from_slice(&out.stderr).unwrap();
        assert_eq!(error["error"]["code"], "plan_invalid", "{scopes:?}");
        assert!(
            error["error"]["message"]
                .as_str()
                .is_some_and(|message| message.contains("Duplicate write scope")),
            "{scopes:?}: {}",
            error["error"]["message"]
        );
        assert!(
            !temp.0.join("docs/agents/runs/plan-run/plan.json").exists(),
            "{scopes:?}"
        );
    }

    for scopes in [["src/x", "src/y"], ["src/shared/", "src/sharedness/"]] {
        let temp = Temp::new();
        temp.seed();
        init_run(&temp);
        let out = init_task_with_scopes(&temp, &scopes);
        assert!(
            out.status.success(),
            "{scopes:?}: {}",
            String::from_utf8_lossy(&out.stderr)
        );
    }
}

#[test]
fn plan_update_rejects_write_scopes_that_are_duplicates_after_normalization() {
    for scopes in [["src/x", "src/x/"], ["src/x/", "src/x"]] {
        let temp = Temp::new();
        temp.seed();
        init_run(&temp);
        let base = write_plan(&temp, &plan(vec![task("a", &[], "src/a/", "a-1")]));
        assert!(
            run(
                &temp.0,
                &[
                    "task",
                    "plan",
                    "init",
                    "--run-id",
                    "plan-run",
                    "--input",
                    base.to_str().unwrap(),
                    "--json",
                ],
            )
            .status
            .success()
        );
        let mut candidate = plan(vec![
            task("a", &[], "src/a/", "a-1"),
            task("b", &[], "src/x", "b-1"),
        ]);
        candidate["tasks"][1]["write_scopes"] = json!(scopes);
        let input = write_plan(&temp, &candidate);
        let out = run(
            &temp.0,
            &[
                "task",
                "plan",
                "update",
                "--run-id",
                "plan-run",
                "--input",
                input.to_str().unwrap(),
                "--expect-version",
                "1",
                "--json",
            ],
        );
        assert_eq!(out.status.code(), Some(1), "{scopes:?}");
        let error: Value = serde_json::from_slice(&out.stderr).unwrap();
        assert_eq!(error["error"]["code"], "plan_invalid", "{scopes:?}");
        assert!(
            error["error"]["message"]
                .as_str()
                .is_some_and(|message| message.contains("Duplicate write scope")),
            "{scopes:?}: {}",
            error["error"]["message"]
        );
        let shown = ok(
            &temp.0,
            &["task", "plan", "show", "--run-id", "plan-run", "--json"],
        );
        assert_eq!(shown["data"]["plan"]["plan_version"], 1, "{scopes:?}");
        assert_eq!(
            shown["data"]["plan"]["tasks"].as_array().unwrap().len(),
            1,
            "{scopes:?}"
        );
    }

    let temp = Temp::new();
    temp.seed();
    init_run(&temp);
    let base = write_plan(&temp, &plan(vec![task("a", &[], "src/a/", "a-1")]));
    assert!(
        run(
            &temp.0,
            &[
                "task",
                "plan",
                "init",
                "--run-id",
                "plan-run",
                "--input",
                base.to_str().unwrap(),
                "--json",
            ],
        )
        .status
        .success()
    );
    let mut distinct = plan(vec![
        task("a", &[], "src/a/", "a-1"),
        task("b", &[], "src/shared/", "b-1"),
    ]);
    distinct["tasks"][1]["write_scopes"] = json!(["src/shared/", "src/sharedness/"]);
    let input = write_plan(&temp, &distinct);
    let out = run(
        &temp.0,
        &[
            "task",
            "plan",
            "update",
            "--run-id",
            "plan-run",
            "--input",
            input.to_str().unwrap(),
            "--expect-version",
            "1",
            "--json",
        ],
    );
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[cfg(unix)]
#[test]
fn plan_reads_reject_symlinked_and_hard_linked_files() {
    let temp = Temp::new();
    temp.seed();
    init_run(&temp);
    let input = write_plan(&temp, &plan(vec![task("a", &[], "src/a/", "a-1")]));
    assert!(
        run(
            &temp.0,
            &[
                "task",
                "plan",
                "init",
                "--run-id",
                "plan-run",
                "--input",
                input.to_str().unwrap(),
                "--json"
            ]
        )
        .status
        .success()
    );
    let plan_path = temp.0.join("docs/agents/runs/plan-run/plan.json");
    let outside = temp.0.join("plan-outside.json");
    fs::copy(&plan_path, &outside).unwrap();
    fs::remove_file(&plan_path).unwrap();
    std::os::unix::fs::symlink(&outside, &plan_path).unwrap();
    let commands: [&[&str]; 3] = [
        &["task", "plan", "show", "--run-id", "plan-run", "--json"],
        &["task", "validate", "--run-id", "plan-run", "--json"],
        &["task", "next", "--run-id", "plan-run", "--json"],
    ];
    for args in commands {
        let out = run(&temp.0, args);
        assert_eq!(out.status.code(), Some(1), "command {args:?}");
        let error: Value = serde_json::from_slice(&out.stderr).unwrap();
        assert_eq!(error["error"]["code"], "unsafe_path", "command {args:?}");
    }

    // A dangling plan symlink is unsafe, not absent.
    fs::remove_file(&plan_path).unwrap();
    let dangling = temp.0.join("plan-dangling-target.json");
    std::os::unix::fs::symlink(&dangling, &plan_path).unwrap();
    for args in commands {
        let out = run(&temp.0, args);
        assert_eq!(out.status.code(), Some(1), "command {args:?}");
        let error: Value = serde_json::from_slice(&out.stderr).unwrap();
        assert_eq!(error["error"]["code"], "unsafe_path", "command {args:?}");
    }

    fs::remove_file(&plan_path).unwrap();
    fs::hard_link(&outside, &plan_path).unwrap();
    for args in commands {
        let out = run(&temp.0, args);
        assert_eq!(out.status.code(), Some(1), "command {args:?}");
        let error: Value = serde_json::from_slice(&out.stderr).unwrap();
        assert_eq!(error["error"]["code"], "unsafe_path", "command {args:?}");
    }
}

#[cfg(unix)]
#[test]
fn plan_init_rejects_symlinked_write_scope_parent() {
    let temp = Temp::new();
    temp.seed();
    init_run(&temp);
    fs::create_dir(temp.0.join("src")).unwrap();
    std::os::unix::fs::symlink("src", temp.0.join("link")).unwrap();
    let input = write_plan(&temp, &plan(vec![task("a", &[], "link/sub/", "a-1")]));
    let out = run(
        &temp.0,
        &[
            "task",
            "plan",
            "init",
            "--run-id",
            "plan-run",
            "--input",
            input.to_str().unwrap(),
            "--json",
        ],
    );
    assert_eq!(out.status.code(), Some(1));
    let error: Value = serde_json::from_slice(&out.stderr).unwrap();
    assert_eq!(error["error"]["code"], "plan_invalid");
    assert!(!temp.0.join("docs/agents/runs/plan-run/plan.json").exists());
}

#[test]
fn malformed_receipt_evidence_is_rejected() {
    let temp = Temp::new();
    temp.seed();
    init_run(&temp);
    let input = write_plan(&temp, &plan(vec![task("a", &[], "src/a/", "a-1")]));
    assert!(
        run(
            &temp.0,
            &[
                "task",
                "plan",
                "init",
                "--run-id",
                "plan-run",
                "--input",
                input.to_str().unwrap(),
                "--json"
            ]
        )
        .status
        .success()
    );
    let malformed = temp.0.join("malformed.json");
    fs::write(
        &malformed,
        serde_json::to_vec(&json!({
            "git": {"fingerprint": "a".repeat(64), "head": "b".repeat(40)}
        }))
        .unwrap(),
    )
    .unwrap();
    let out = run(
        &temp.0,
        &[
            "task",
            "evidence",
            "--run-id",
            "plan-run",
            "--task",
            "a",
            "--criterion",
            "a-1",
            "--kind",
            "receipt",
            "--locator",
            "malformed.json",
            "--expect-version",
            "1",
            "--json",
        ],
    );
    assert_eq!(out.status.code(), Some(1));
    let error: Value = serde_json::from_slice(&out.stderr).unwrap();
    assert_eq!(error["error"]["code"], "invalid_content");
    let shown = ok(
        &temp.0,
        &["task", "plan", "show", "--run-id", "plan-run", "--json"],
    );
    assert_eq!(shown["data"]["plan"]["tasks"][0]["evidence"], json!([]));
}

#[cfg(unix)]
#[test]
fn show_is_structured_detached_head_rejected_and_symlink_parent_refused() {
    let temp = Temp::new();
    temp.seed();
    init_run(&temp);
    let input = write_plan(&temp, &plan(vec![task("a", &[], "src/a/", "a-1")]));
    assert!(
        run(
            &temp.0,
            &[
                "task",
                "plan",
                "init",
                "--run-id",
                "plan-run",
                "--input",
                input.to_str().unwrap(),
                "--json"
            ]
        )
        .status
        .success()
    );
    let shown = ok(
        &temp.0,
        &["task", "plan", "show", "--run-id", "plan-run", "--json"],
    );
    assert!(shown["data"]["plan"].is_object());

    std::os::unix::fs::symlink(".", temp.0.join("selflink")).unwrap();
    let out = run(
        &temp.0,
        &[
            "task",
            "evidence",
            "--run-id",
            "plan-run",
            "--task",
            "a",
            "--criterion",
            "a-1",
            "--kind",
            "document",
            "--locator",
            "selflink/README.md",
            "--expect-version",
            "1",
            "--json",
        ],
    );
    assert!(!out.status.success());
    let error: Value = serde_json::from_slice(&out.stderr).unwrap();
    assert_eq!(error["error"]["code"], "unsafe_path");

    temp.git(&["checkout", "-q", "--detach", "HEAD"]);
    let out = run(
        &temp.0,
        &[
            "task",
            "status",
            "--run-id",
            "plan-run",
            "--task",
            "a",
            "--status",
            "running",
            "--expect-version",
            "1",
            "--json",
        ],
    );
    assert!(!out.status.success());
}

#[cfg(unix)]
fn init_evidence_plan(temp: &Temp) {
    let input = write_plan(temp, &plan(vec![task("a", &[], "src/a/", "a-1")]));
    let out = run(
        &temp.0,
        &[
            "task",
            "plan",
            "init",
            "--run-id",
            "plan-run",
            "--input",
            input.to_str().unwrap(),
            "--json",
        ],
    );
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[cfg(unix)]
fn assert_symlinked_evidence_refused_and_done_blocked(temp: &Temp, kind: &str, locator: &str) {
    let out = run(
        &temp.0,
        &[
            "task",
            "evidence",
            "--run-id",
            "plan-run",
            "--task",
            "a",
            "--criterion",
            "a-1",
            "--kind",
            kind,
            "--locator",
            locator,
            "--expect-version",
            "1",
            "--json",
        ],
    );
    assert_eq!(out.status.code(), Some(1), "kind {kind}");
    let error: Value = serde_json::from_slice(&out.stderr).unwrap();
    assert_eq!(error["error"]["code"], "unsafe_path", "kind {kind}");

    let out = run(
        &temp.0,
        &[
            "task",
            "status",
            "--run-id",
            "plan-run",
            "--task",
            "a",
            "--status",
            "running",
            "--expect-version",
            "1",
            "--json",
        ],
    );
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );

    let out = run(
        &temp.0,
        &[
            "task",
            "status",
            "--run-id",
            "plan-run",
            "--task",
            "a",
            "--status",
            "done",
            "--expect-version",
            "2",
            "--json",
        ],
    );
    assert_eq!(out.status.code(), Some(1));
    let error: Value = serde_json::from_slice(&out.stderr).unwrap();
    assert_eq!(error["error"]["code"], "evidence_missing");

    let shown = ok(
        &temp.0,
        &["task", "plan", "show", "--run-id", "plan-run", "--json"],
    );
    assert_eq!(shown["data"]["plan"]["plan_version"], 2);
    assert_eq!(shown["data"]["plan"]["tasks"][0]["status"], "running");
    assert_eq!(shown["data"]["plan"]["tasks"][0]["evidence"], json!([]));
}

#[cfg(unix)]
#[test]
fn final_symlink_receipt_evidence_is_refused_and_done_blocked() {
    let temp = Temp::new();
    temp.seed();
    init_run(&temp);
    init_evidence_plan(&temp);
    let receipt = temp.0.join(".git/receipt.json");
    assert!(
        run(
            &temp.0,
            &[
                "receipt",
                "exec",
                "--repo",
                temp.0.to_str().unwrap(),
                "--receipt",
                receipt.to_str().unwrap(),
                "--timeout",
                "5",
                "--",
                EXIT_ZERO[0],
                EXIT_ZERO[1],
                EXIT_ZERO[2],
            ],
        )
        .status
        .success()
    );
    std::os::unix::fs::symlink(".git/receipt.json", temp.0.join("receipt-link.json")).unwrap();
    assert_symlinked_evidence_refused_and_done_blocked(&temp, "receipt", "receipt-link.json");
}

#[cfg(unix)]
#[test]
fn final_symlink_document_evidence_is_refused_and_done_blocked() {
    let temp = Temp::new();
    temp.seed();
    init_run(&temp);
    init_evidence_plan(&temp);
    fs::write(temp.0.join("doc.txt"), "documented\n").unwrap();
    std::os::unix::fs::symlink("doc.txt", temp.0.join("doc-link.txt")).unwrap();
    assert_symlinked_evidence_refused_and_done_blocked(&temp, "document", "doc-link.txt");
}

#[test]
fn plan_init_requires_pending_tasks_with_empty_evidence() {
    let temp = Temp::new();
    temp.seed();
    init_run(&temp);
    let plan_path = temp.0.join("docs/agents/runs/plan-run/plan.json");
    let init_plan = |value: &Value| {
        let input = write_plan(&temp, value);
        run(
            &temp.0,
            &[
                "task",
                "plan",
                "init",
                "--run-id",
                "plan-run",
                "--input",
                input.to_str().unwrap(),
                "--json",
            ],
        )
    };

    let mut done = plan(vec![task("a", &[], "src/a/", "a-1")]);
    done["tasks"][0]["status"] = Value::String("done".into());
    let out = init_plan(&done);
    assert_eq!(out.status.code(), Some(1));
    let error: Value = serde_json::from_slice(&out.stderr).unwrap();
    assert_eq!(error["error"]["code"], "plan_immutable_change");
    assert!(!plan_path.exists());

    let mut evidenced = plan(vec![task("a", &[], "src/a/", "a-1")]);
    evidenced["tasks"][0]["evidence"] = json!([{
        "criterion_id": "a-1",
        "kind": "document",
        "locator": "README.md",
    }]);
    let out = init_plan(&evidenced);
    assert_eq!(out.status.code(), Some(1));
    let error: Value = serde_json::from_slice(&out.stderr).unwrap();
    assert_eq!(error["error"]["code"], "plan_immutable_change");
    assert!(!plan_path.exists());
}

#[test]
fn missing_state_uses_normative_codes() {
    let temp = Temp::new();
    temp.seed();
    init_run(&temp);
    for args in [
        &["task", "plan", "show", "--run-id", "plan-run", "--json"][..],
        &["task", "validate", "--run-id", "plan-run", "--json"][..],
        &["task", "next", "--run-id", "plan-run", "--json"][..],
    ] {
        let out = run(&temp.0, args);
        assert_eq!(out.status.code(), Some(1), "command {args:?}");
        let error: Value = serde_json::from_slice(&out.stderr).unwrap();
        assert_eq!(error["error"]["code"], "plan_missing", "command {args:?}");
    }

    let out = run(&temp.0, &["task", "next", "--run-id", "nope", "--json"]);
    assert_eq!(out.status.code(), Some(1));
    let error: Value = serde_json::from_slice(&out.stderr).unwrap();
    assert_eq!(error["error"]["code"], "run_not_found");

    let input = write_plan(&temp, &plan(vec![task("a", &[], "src/a/", "a-1")]));
    let out = run(
        &temp.0,
        &[
            "task",
            "plan",
            "init",
            "--run-id",
            "nope",
            "--input",
            input.to_str().unwrap(),
            "--json",
        ],
    );
    assert_eq!(out.status.code(), Some(1));
    let error: Value = serde_json::from_slice(&out.stderr).unwrap();
    assert_eq!(error["error"]["code"], "run_not_found");
}

#[test]
fn cycle_diagnostics_report_sorted_members() {
    let temp = Temp::new();
    temp.seed();
    init_run(&temp);
    let input = write_plan(
        &temp,
        &plan(vec![
            task("a", &["b"], "src/a/", "a-1"),
            task("b", &["a"], "src/b/", "b-1"),
        ]),
    );
    let out = run(
        &temp.0,
        &[
            "task",
            "plan",
            "init",
            "--run-id",
            "plan-run",
            "--input",
            input.to_str().unwrap(),
            "--json",
        ],
    );
    assert_eq!(out.status.code(), Some(1));
    let error: Value = serde_json::from_slice(&out.stderr).unwrap();
    assert_eq!(error["error"]["code"], "task_cycle");
    assert!(
        error["error"]["message"]
            .as_str()
            .is_some_and(|message| message.contains(r#"["a","b"]"#)),
        "{}",
        error["error"]["message"]
    );
}

#[test]
fn next_blocked_reports_sorted_responsible_ids() {
    let temp = Temp::new();
    temp.seed();
    init_run(&temp);
    let input = write_plan(
        &temp,
        &plan(vec![
            task("z", &["r"], "src/z/", "z-1"),
            task("a", &["r"], "src/a/", "a-1"),
            task("r", &[], "src/r/", "r-1"),
        ]),
    );
    assert!(
        run(
            &temp.0,
            &[
                "task",
                "plan",
                "init",
                "--run-id",
                "plan-run",
                "--input",
                input.to_str().unwrap(),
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
                "plan-run",
                "--task",
                "r",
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
    let out = run(&temp.0, &["task", "next", "--run-id", "plan-run", "--json"]);
    assert_eq!(out.status.code(), Some(1));
    let data: Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(data["data"]["status"], "blocked");
    assert_eq!(data["data"]["tasks"], json!(["a", "z"]));
}

#[test]
fn next_in_progress_reports_sorted_responsible_ids() {
    let temp = Temp::new();
    temp.seed();
    init_run(&temp);
    let input = write_plan(
        &temp,
        &plan(vec![
            task("z", &[], "src/z/", "z-1"),
            task("a", &[], "src/a/", "a-1"),
        ]),
    );
    assert!(
        run(
            &temp.0,
            &[
                "task",
                "plan",
                "init",
                "--run-id",
                "plan-run",
                "--input",
                input.to_str().unwrap(),
                "--json",
            ],
        )
        .status
        .success()
    );
    for (task, expected) in [("z", "1"), ("a", "2")] {
        assert!(
            run(
                &temp.0,
                &[
                    "task",
                    "status",
                    "--run-id",
                    "plan-run",
                    "--task",
                    task,
                    "--status",
                    "blocked",
                    "--expect-version",
                    expected,
                    "--json",
                ],
            )
            .status
            .success()
        );
    }
    let out = run(&temp.0, &["task", "next", "--run-id", "plan-run", "--json"]);
    assert_eq!(out.status.code(), Some(1));
    let data: Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(data["data"]["status"], "in_progress");
    assert_eq!(data["data"]["tasks"], json!(["a", "z"]));
}

#[test]
fn plan_validation_rejects_zero_version_and_wrong_interruption_type() {
    let temp = Temp::new();
    temp.seed();
    init_run(&temp);
    let plan_path = temp.0.join("docs/agents/runs/plan-run/plan.json");

    let mut zero = plan(vec![task("a", &[], "src/a/", "a-1")]);
    zero["plan_version"] = json!(0);
    fs::write(&plan_path, serde_json::to_vec(&zero).unwrap()).unwrap();
    let out = run(
        &temp.0,
        &["task", "validate", "--run-id", "plan-run", "--json"],
    );
    assert_eq!(out.status.code(), Some(1));
    let data: Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(data["data"]["valid"], false);
    assert_eq!(data["data"]["diagnostics"][0], "Invalid plan version");

    let mut bad_signal = plan(vec![task("a", &[], "src/a/", "a-1")]);
    bad_signal["tasks"][0]["evidence"] = json!([{
        "criterion_id": "a-1",
        "kind": "receipt",
        "locator": "receipt.json",
        "receipt_sha256": "a".repeat(64),
        "observed": {
            "exit_code": 0,
            "timed_out": false,
            "interruption_signal": "SIGTERM",
            "fingerprint": "a".repeat(64),
            "head": "b".repeat(40),
        },
    }]);
    fs::write(&plan_path, serde_json::to_vec(&bad_signal).unwrap()).unwrap();
    let out = run(
        &temp.0,
        &["task", "validate", "--run-id", "plan-run", "--json"],
    );
    assert_eq!(out.status.code(), Some(1));
    let data: Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(data["data"]["valid"], false);
    assert_eq!(
        data["data"]["diagnostics"][0],
        "Invalid observed receipt fields"
    );
}

#[test]
fn plan_envelopes_and_unknown_arguments() {
    let temp = Temp::new();
    temp.seed();
    init_run(&temp);
    let input = write_plan(&temp, &plan(vec![task("a", &[], "src/a/", "a-1")]));
    ok(
        &temp.0,
        &[
            "task",
            "plan",
            "init",
            "--run-id",
            "plan-run",
            "--input",
            input.to_str().unwrap(),
            "--json",
        ],
    );
    let shown = ok(
        &temp.0,
        &["task", "plan", "show", "--run-id", "plan-run", "--json"],
    );
    assert_eq!(shown["command"], "task plan show");
    let next = ok(&temp.0, &["task", "next", "--run-id", "plan-run", "--json"]);
    assert_eq!(next["command"], "task next");

    for args in [
        &["task", "next", "--run-id", "plan-run", "--bogus", "--json"][..],
        &[
            "task", "validate", "--run-id", "plan-run", "--bogus", "--json",
        ][..],
        &[
            "task", "plan", "show", "--run-id", "plan-run", "--input", "x", "--json",
        ][..],
        &[
            "task",
            "plan",
            "init",
            "--run-id",
            "plan-run",
            "--expect-version",
            "1",
            "--json",
        ][..],
    ] {
        let out = run(&temp.0, args);
        assert_eq!(out.status.code(), Some(2), "command {args:?}");
    }
}

#[test]
fn identical_status_and_evidence_return_unchanged() {
    let temp = Temp::new();
    temp.seed();
    init_run(&temp);
    let input = write_plan(&temp, &plan(vec![task("a", &[], "src/a/", "a-1")]));
    assert!(
        run(
            &temp.0,
            &[
                "task",
                "plan",
                "init",
                "--run-id",
                "plan-run",
                "--input",
                input.to_str().unwrap(),
                "--json",
            ],
        )
        .status
        .success()
    );

    let status = ok(
        &temp.0,
        &[
            "task",
            "status",
            "--run-id",
            "plan-run",
            "--task",
            "a",
            "--status",
            "pending",
            "--expect-version",
            "1",
            "--json",
        ],
    );
    assert_eq!(status["data"]["status"], "unchanged");
    assert!(status["data"].get("changed").is_none());

    let evidence = ok(
        &temp.0,
        &[
            "task",
            "evidence",
            "--run-id",
            "plan-run",
            "--task",
            "a",
            "--criterion",
            "a-1",
            "--kind",
            "document",
            "--locator",
            "README.md",
            "--expect-version",
            "1",
            "--json",
        ],
    );
    assert_eq!(evidence["data"]["changed"], true);
    let repeated = ok(
        &temp.0,
        &[
            "task",
            "evidence",
            "--run-id",
            "plan-run",
            "--task",
            "a",
            "--criterion",
            "a-1",
            "--kind",
            "document",
            "--locator",
            "README.md",
            "--expect-version",
            "2",
            "--json",
        ],
    );
    assert_eq!(repeated["data"]["status"], "unchanged");
    assert!(repeated["data"].get("changed").is_none());
    let shown = ok(
        &temp.0,
        &["task", "plan", "show", "--run-id", "plan-run", "--json"],
    );
    assert_eq!(shown["data"]["plan"]["plan_version"], 2);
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
fn human_output_for_plan_commands() {
    let temp = Temp::new();
    temp.seed();
    init_run(&temp);
    let first = write_plan(&temp, &plan(vec![task("a", &[], "src/a/", "a-1")]));

    let init = run(
        &temp.0,
        &[
            "task",
            "plan",
            "init",
            "--run-id",
            "plan-run",
            "--input",
            first.to_str().unwrap(),
        ],
    );
    assert!(init.status.success());
    assert_plain(
        &init,
        &["Initialized plan for run plan-run: version 1, 1 task(s)."],
    );

    let show = run(&temp.0, &["task", "plan", "show", "--run-id", "plan-run"]);
    assert!(show.status.success());
    assert_plain(
        &show,
        &[
            "Plan for run plan-run: version 1, 1 task(s); valid.",
            "a: pending (owner factory_implementer)",
        ],
    );

    let validate = run(&temp.0, &["task", "validate", "--run-id", "plan-run"]);
    assert!(validate.status.success());
    assert_plain(&validate, &["Plan valid."]);

    let second = write_plan(
        &temp,
        &plan(vec![
            task("a", &[], "src/a/", "a-1"),
            task("b", &[], "src/b/", "b-1"),
        ]),
    );
    let update = run(
        &temp.0,
        &[
            "task",
            "plan",
            "update",
            "--run-id",
            "plan-run",
            "--input",
            second.to_str().unwrap(),
            "--expect-version",
            "1",
        ],
    );
    assert!(update.status.success());
    assert_plain(
        &update,
        &["Updated plan for run plan-run: version 2, 2 task(s)."],
    );

    let next = run(&temp.0, &["task", "next", "--run-id", "plan-run"]);
    assert!(next.status.success());
    assert_plain(
        &next,
        &["Next task: a (owner factory_implementer, scopes src/a/, criteria a-1)"],
    );

    let status = run(
        &temp.0,
        &[
            "task",
            "status",
            "--run-id",
            "plan-run",
            "--task",
            "a",
            "--status",
            "running",
            "--expect-version",
            "2",
        ],
    );
    assert!(status.status.success());
    assert_plain(
        &status,
        &["Task status updated; plan is now run plan-run: version 3, 2 task(s)."],
    );

    let receipt = temp.0.join(".git/plan-human-receipt.json");
    let executed = run(
        &temp.0,
        &[
            "receipt",
            "exec",
            "--repo",
            temp.0.to_str().unwrap(),
            "--receipt",
            receipt.to_str().unwrap(),
            "--timeout",
            "5",
            "--",
            EXIT_ZERO[0],
            EXIT_ZERO[1],
            EXIT_ZERO[2],
        ],
    );
    assert!(executed.status.success());

    let evidence = run(
        &temp.0,
        &[
            "task",
            "evidence",
            "--run-id",
            "plan-run",
            "--task",
            "a",
            "--criterion",
            "a-1",
            "--kind",
            "receipt",
            "--locator",
            ".git/plan-human-receipt.json",
            "--expect-version",
            "3",
        ],
    );
    assert!(evidence.status.success());
    assert_plain(
        &evidence,
        &["Criterion evidence linked; plan is now run plan-run: version 4, 2 task(s)."],
    );

    let repeated = run(
        &temp.0,
        &[
            "task",
            "evidence",
            "--run-id",
            "plan-run",
            "--task",
            "a",
            "--criterion",
            "a-1",
            "--kind",
            "receipt",
            "--locator",
            ".git/plan-human-receipt.json",
            "--expect-version",
            "4",
        ],
    );
    assert!(repeated.status.success());
    assert_plain(&repeated, &["Criterion evidence unchanged"]);

    let unchanged = run(
        &temp.0,
        &[
            "task",
            "status",
            "--run-id",
            "plan-run",
            "--task",
            "a",
            "--status",
            "running",
            "--expect-version",
            "4",
        ],
    );
    assert!(unchanged.status.success());
    assert_plain(&unchanged, &["Task status unchanged"]);
}
