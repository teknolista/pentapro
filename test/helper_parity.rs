//! Native contract regression coverage for the runtime capabilities that
//! replaced the former package-local Python helpers.

#![cfg(not(windows))]

use serde_json::{Value, json};
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::sync::atomic::{AtomicU64, Ordering};

static NEXT: AtomicU64 = AtomicU64::new(0);
struct Temp(PathBuf);
impl Temp {
    fn new() -> Self {
        let path = std::env::temp_dir().join(format!(
            "pentapro-native-contract-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        let _ = fs::remove_dir_all(&path);
        fs::create_dir_all(&path).unwrap();
        Self(path)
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
    fn init_repo(&self) {
        self.git(&["init", "-q", "-b", "main"]);
        self.git(&["config", "user.email", "test@example.com"]);
        self.git(&["config", "user.name", "Test"]);
        fs::write(self.0.join("README.md"), "seed\n").unwrap();
        self.git(&["add", "README.md"]);
        self.git(&["commit", "-qm", "seed"]);
    }
    fn write(&self, relative: &str, content: &[u8]) {
        let path = self.0.join(relative);
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).unwrap();
        }
        fs::write(path, content).unwrap();
    }
}
impl Drop for Temp {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn root() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR"))
}

fn run_pro5(dir: &Path, args: &[&str]) -> Output {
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

fn copy_prototype_assets(destination: &Path) {
    fs::create_dir_all(destination).unwrap();
    for entry in fs::read_dir(root().join("skills/ui-design-web/assets/prototype")).unwrap() {
        let entry = entry.unwrap();
        fs::copy(entry.path(), destination.join(entry.file_name())).unwrap();
    }
}

fn tree(base: &Path) -> BTreeMap<String, Vec<u8>> {
    let mut out = BTreeMap::new();
    fn walk(base: &Path, current: &Path, out: &mut BTreeMap<String, Vec<u8>>) {
        for entry in fs::read_dir(current).unwrap() {
            let entry = entry.unwrap();
            let path = entry.path();
            let relative = path
                .strip_prefix(base)
                .unwrap()
                .to_string_lossy()
                .replace('\\', "/");
            if path.is_dir() {
                walk(base, &path, out);
            } else {
                out.insert(relative, fs::read(&path).unwrap());
            }
        }
    }
    walk(base, base, &mut out);
    out
}

#[test]
fn init_creates_exact_pending_scaffold_and_preserves_existing_files() {
    let temp = Temp::new();
    temp.init_repo();
    let out = run_pro5(
        &temp.0,
        &["--root", temp.0.to_str().unwrap(), "init", "--json"],
    );
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let value = json(&out);
    let created = value["data"]["created"].as_array().unwrap();
    assert_eq!(created.len(), 22);
    let files = tree(&temp.0.join("pentapro"));
    assert_eq!(files.len(), 22);
    assert!(files.contains_key("README.md"));
    assert!(files.contains_key("assets/README.md"));
    assert!(files.contains_key("changes/README.md"));
    assert!(files.contains_key("changes/archive/README.md"));
    for pillar in ["product", "project", "production", "proof", "process"] {
        assert!(
            files
                .keys()
                .any(|key| key.starts_with(&format!("{pillar}/")))
        );
    }
    let readme = String::from_utf8(files["README.md"].clone()).unwrap();
    for link in [
        "[PRODUCT](product/overview.md)",
        "[PROJECT](project/architecture.md)",
        "[PRODUCTION](production/environments.md)",
        "[PROOF](proof/traceability.md)",
        "[PROCESS](process/index.md)",
        "[assets](assets/)",
    ] {
        assert!(readme.contains(link), "missing {link}");
    }
    let overview = String::from_utf8(files["product/overview.md"].clone()).unwrap();
    assert!(overview.contains("Status: Pending project-specific specification."));

    temp.write("pentapro/product/domain.md", b"Owned domain\n");
    temp.write("pentapro/assets/README.md", b"Owned assets\n");
    temp.write("pentapro/README.md", b"Owned root\n");
    fs::remove_file(temp.0.join("pentapro/project/delivery.md")).unwrap();
    let rerun = run_pro5(
        &temp.0,
        &["--root", temp.0.to_str().unwrap(), "init", "--json"],
    );
    assert!(rerun.status.success());
    assert_eq!(
        fs::read(temp.0.join("pentapro/product/domain.md")).unwrap(),
        b"Owned domain\n"
    );
    assert_eq!(
        fs::read(temp.0.join("pentapro/assets/README.md")).unwrap(),
        b"Owned assets\n"
    );
    assert_eq!(
        fs::read(temp.0.join("pentapro/README.md")).unwrap(),
        b"Owned root\n"
    );
    assert!(temp.0.join("pentapro/project/delivery.md").is_file());
}

#[test]
fn prototype_check_and_build_follow_local_contract() {
    let temp = Temp::new();
    let example = temp.0.join("example");
    fs::create_dir_all(&example).unwrap();
    for entry in fs::read_dir(root().join("skills/ui-design-web/assets/prototype")).unwrap() {
        let entry = entry.unwrap();
        fs::copy(entry.path(), example.join(entry.file_name())).unwrap();
    }
    let check = run_pro5(
        &temp.0,
        &[
            "prototype",
            "check",
            example.join("tokens.json").to_str().unwrap(),
        ],
    );
    assert!(
        check.status.success(),
        "{}",
        String::from_utf8_lossy(&check.stderr)
    );
    let checked: Value = serde_json::from_slice(&check.stdout).unwrap();
    assert_eq!(checked["pairs"].as_array().unwrap().len(), 6);
    assert!(
        checked["pairs"]
            .as_array()
            .unwrap()
            .iter()
            .all(|pair| pair["passed"] == true)
    );
    let output = temp.0.join("preview.html");
    let template = root().join("skills/ui-design-web/assets/prototype/viewer.html");
    let build = run_pro5(
        &temp.0,
        &[
            "prototype",
            "build",
            example.join("manifest.json").to_str().unwrap(),
            output.to_str().unwrap(),
            "--template",
            template.to_str().unwrap(),
        ],
    );
    assert!(
        build.status.success(),
        "{}",
        String::from_utf8_lossy(&build.stderr)
    );
    let html = fs::read_to_string(&output).unwrap();
    assert!(html.contains("data-route=\"UI-S01/offline\""));
    assert!(html.contains("Calculated color pairs"));
    assert!(html.contains("--type-body"));
    assert!(!html.contains("https://"));
    assert!(html.contains("location.hash"));

    // Failure preserves the previously reviewed output and rejects bad inputs.
    let previous = fs::read(&output).unwrap();
    temp.write(
        "example/notes.html",
        b"<button data-goto=\"UI-S99/missing\">Go</button>",
    );
    let failed = run_pro5(
        &temp.0,
        &[
            "prototype",
            "build",
            example.join("manifest.json").to_str().unwrap(),
            output.to_str().unwrap(),
            "--template",
            template.to_str().unwrap(),
        ],
    );
    assert_eq!(failed.status.code(), Some(1));
    assert_eq!(fs::read(&output).unwrap(), previous);

    fs::write(
        example.join("tokens.json"),
        br##"{"themes":{"light":{"text":"#ffffff","text":"#000000"}},"pairs":[]}"##,
    )
    .unwrap();
    let duplicate = run_pro5(
        &temp.0,
        &[
            "prototype",
            "check",
            example.join("tokens.json").to_str().unwrap(),
        ],
    );
    assert_eq!(duplicate.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&duplicate.stderr).contains("duplicate JSON field"));
    assert!(!String::from_utf8_lossy(&duplicate.stderr).contains("Traceback"));
}

#[test]
fn prototype_build_resolves_relative_outputs_and_protects_inputs_and_package() {
    let temp = Temp::new();
    let example = temp.0.join("example");
    copy_prototype_assets(&example);
    let viewer = example.join("viewer.html");
    for relative in ["out.html", "./dot.html", "nested/new/out.html"] {
        let out = run_pro5(
            &example,
            &[
                "prototype",
                "build",
                "manifest.json",
                relative,
                "--template",
                viewer.to_str().unwrap(),
            ],
        );
        assert!(
            out.status.success(),
            "{relative}: {}",
            String::from_utf8_lossy(&out.stderr)
        );
        assert!(example.join(relative).is_file());
    }
    for unsafe_output in ["newparent/..", "/", example.to_str().unwrap()] {
        let out = run_pro5(
            &example,
            &[
                "prototype",
                "build",
                "manifest.json",
                unsafe_output,
                "--template",
                viewer.to_str().unwrap(),
            ],
        );
        assert_eq!(
            out.status.code(),
            Some(1),
            "{unsafe_output}: {}",
            String::from_utf8_lossy(&out.stderr)
        );
        assert!(
            !String::from_utf8_lossy(&out.stderr)
                .to_lowercase()
                .contains("panicked")
        );
    }
    assert!(!example.join("newparent").exists());

    let original_viewer = fs::read(&viewer).unwrap();
    let same_as_template = run_pro5(
        &example,
        &[
            "prototype",
            "build",
            "manifest.json",
            "viewer.html",
            "--template",
            "viewer.html",
        ],
    );
    assert_eq!(same_as_template.status.code(), Some(1));
    assert_eq!(fs::read(&viewer).unwrap(), original_viewer);

    let project = Temp::new();
    let package = project.0.join("skills/ui-design-web");
    copy_prototype_assets(&package.join("assets/prototype"));
    fs::write(package.join("KEEP.txt"), "keep").unwrap();
    let package_output = run_pro5(
        &project.0,
        &[
            "prototype",
            "build",
            "skills/ui-design-web/assets/prototype/manifest.json",
            "skills/ui-design-web/KEEP.txt",
            "--project",
            ".",
        ],
    );
    assert_eq!(
        package_output.status.code(),
        Some(1),
        "{}",
        String::from_utf8_lossy(&package_output.stderr)
    );
    assert_eq!(
        fs::read_to_string(package.join("KEEP.txt")).unwrap(),
        "keep"
    );

    let package_new_dir = run_pro5(
        &project.0,
        &[
            "prototype",
            "build",
            "skills/ui-design-web/assets/prototype/manifest.json",
            "skills/ui-design-web/newdir/out.html",
            "--project",
            ".",
        ],
    );
    assert_eq!(package_new_dir.status.code(), Some(1));
    assert!(!package.join("newdir").exists());

    let explicit_package = run_pro5(
        &project.0,
        &[
            "prototype",
            "build",
            "skills/ui-design-web/assets/prototype/manifest.json",
            "skills/ui-design-web/KEEP2.txt",
            "--template",
            "skills/ui-design-web/assets/prototype/viewer.html",
        ],
    );
    assert_eq!(explicit_package.status.code(), Some(1));
    assert!(!package.join("KEEP2.txt").exists());

    let external = temp.0.join("external/a/b");
    fs::create_dir_all(&external).unwrap();
    fs::copy(&viewer, external.join("viewer.html")).unwrap();
    let external_output = external.join("out.html");
    let external_build = run_pro5(
        &example,
        &[
            "prototype",
            "build",
            "manifest.json",
            external_output.to_str().unwrap(),
            "--template",
            external.join("viewer.html").to_str().unwrap(),
        ],
    );
    assert!(
        external_build.status.success(),
        "{}",
        String::from_utf8_lossy(&external_build.stderr)
    );
    assert!(external_output.is_file());
}

#[test]
fn prototype_markup_scanner_handles_quoted_gt_text_lt_and_entities() {
    let temp = Temp::new();
    let example = temp.0.join("example");
    copy_prototype_assets(&example);
    let viewer = example.join("viewer.html");
    let valid_markup = r#"<button title="a > b">Go</button><p>a < b and a <= b and a <3</p><p>a <b>bold</b></p><button title="a &amp; &quot;b&quot; &lpar;c&rpar;">Entities</button><p>literal --!> text</p><p title="literal --!> text">ok</p>"#;
    temp.write("example/notes.html", valid_markup.as_bytes());
    let build = run_pro5(
        &example,
        &[
            "prototype",
            "build",
            "manifest.json",
            "out.html",
            "--template",
            viewer.to_str().unwrap(),
        ],
    );
    assert!(
        build.status.success(),
        "{}",
        String::from_utf8_lossy(&build.stderr)
    );
    let previous = fs::read(example.join("out.html")).unwrap();
    for (markup, expected_error) in [
        (
            "<button title=\"unterminated>Go</button>",
            "unterminated HTML attribute",
        ),
        (
            "<script>alert(1)</script>",
            "unsupported active/embedded tag",
        ),
        (
            "<div x/onclick=\"alert(1)\">x</div>",
            "unsupported HTML attribute: onclick",
        ),
        (
            "<div x/style=\"background:url(https://example.com/a.png)\">x</div>",
            "CSS must be local",
        ),
        (
            "<a x/href=\"javascript:alert(1)\">x</a>",
            "links must be local hash links",
        ),
        (
            "<div title=a\"b><script>alert(1)</script>\"><p>ok</p></div>",
            "unsupported active/embedded tag",
        ),
        (
            "<div style=\"background:url&lpar;https://example.com/x.png&rpar;\">x</div>",
            "CSS must be local",
        ),
    ] {
        temp.write("example/notes.html", markup.as_bytes());
        let failed = run_pro5(
            &example,
            &[
                "prototype",
                "build",
                "manifest.json",
                "out.html",
                "--template",
                viewer.to_str().unwrap(),
            ],
        );
        assert_eq!(failed.status.code(), Some(1), "{markup}");
        assert!(String::from_utf8_lossy(&failed.stderr).contains(expected_error));
        assert_eq!(fs::read(example.join("out.html")).unwrap(), previous);
    }
}

#[test]
fn prototype_build_enforces_fragment_size_limit_during_read() {
    let temp = Temp::new();
    let example = temp.0.join("example");
    copy_prototype_assets(&example);
    let oversized = fs::File::create(example.join("notes.html")).unwrap();
    oversized.set_len(2 * 1024 * 1024 + 1).unwrap();
    let build = run_pro5(
        &example,
        &[
            "prototype",
            "build",
            "manifest.json",
            "out.html",
            "--template",
            example.join("viewer.html").to_str().unwrap(),
        ],
    );
    assert_eq!(build.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&build.stderr).contains("exceeds 2097152 bytes"));
    assert!(!example.join("out.html").exists());
}

#[test]
fn prototype_scanner_handles_entity_and_attribute_heavy_markup_without_stalling() {
    use std::fmt::Write as _;
    use std::time::{Duration, Instant};

    let temp = Temp::new();
    let example = temp.0.join("example");
    copy_prototype_assets(&example);
    let mut markup = String::with_capacity(1_000_000);
    markup.push_str("<button title=\"");
    for _ in 0..400_000 {
        markup.push('&');
    }
    markup.push_str("\">Go</button><span");
    for index in 0..50_000 {
        write!(markup, " data-a{index}=\"v\"").unwrap();
    }
    markup.push_str(">x</span>");
    temp.write("example/notes.html", markup.as_bytes());
    let started = Instant::now();
    let build = run_pro5(
        &example,
        &[
            "prototype",
            "build",
            "manifest.json",
            "out.html",
            "--template",
            example.join("viewer.html").to_str().unwrap(),
        ],
    );
    assert!(
        build.status.success(),
        "{}",
        String::from_utf8_lossy(&build.stderr)
    );
    assert!(
        started.elapsed() < Duration::from_secs(10),
        "scanner took {:?}",
        started.elapsed()
    );
    assert!(example.join("out.html").is_file());
}

#[test]
fn quiz_dry_run_and_validation_contract() {
    let temp = Temp::new();
    let quiz = temp.0.join("quiz.json");
    fs::write(
        &quiz,
        serde_json::to_vec(&json!({
            "questions": [
                {"question": "Why X?", "options": ["correct", "distractor", "other"], "correct": 0, "explanation": "Because X."},
                {"question": "What Y?", "options": ["a", "b"], "correct": 1, "explanation": "Because Y."}
            ]
        }))
        .unwrap(),
    )
    .unwrap();
    let dry = run_pro5(
        &temp.0,
        &[
            "quiz",
            "publish",
            "123",
            quiz.to_str().unwrap(),
            "--dry-run",
        ],
    );
    assert!(
        dry.status.success(),
        "{}",
        String::from_utf8_lossy(&dry.stderr)
    );
    let block = String::from_utf8_lossy(&dry.stdout).to_string();
    assert!(block.contains("<!-- pr-quiz:start -->"));
    assert!(block.contains("<!-- pr-quiz:end -->"));
    assert!(block.contains("## PR Quiz"));
    assert_eq!(block.matches("- [ ] **").count(), 5);
    assert_eq!(block.matches("<!-- pr-quiz-key:").count(), 1);
    let key = block
        .split("<!-- pr-quiz-key:")
        .nth(1)
        .unwrap()
        .split(" -->")
        .next()
        .unwrap();
    assert!(!key.is_empty());
    for invalid in [
        json!({"questions": []}),
        json!({"questions": [{"question": "Q", "options": ["a", "a"], "correct": 0, "explanation": "E"}]}),
        json!({"questions": [{"question": "Q", "options": ["a", "b"], "correct": 2, "explanation": "E"}]}),
        json!({"questions": [{"question": "Q", "options": ["a", "b"], "correct": true, "explanation": "E"}]}),
    ] {
        let path = temp.0.join("invalid.json");
        fs::write(&path, serde_json::to_vec(&invalid).unwrap()).unwrap();
        let result = run_pro5(
            &temp.0,
            &[
                "quiz",
                "publish",
                "123",
                path.to_str().unwrap(),
                "--dry-run",
            ],
        );
        assert_eq!(result.status.code(), Some(1), "{invalid}");
    }
    let duplicate_raw = temp.0.join("duplicate.json");
    fs::write(
        &duplicate_raw,
        br#"{"questions":[{"question":"Q","options":["a","b"],"correct":0,"correct":1,"explanation":"E"}]}"#,
    )
    .unwrap();
    assert_eq!(
        run_pro5(
            &temp.0,
            &[
                "quiz",
                "publish",
                "123",
                duplicate_raw.to_str().unwrap(),
                "--dry-run"
            ]
        )
        .status
        .code(),
        Some(1)
    );
    let bad_pr = run_pro5(
        &temp.0,
        &["quiz", "publish", "0", quiz.to_str().unwrap(), "--dry-run"],
    );
    assert_eq!(bad_pr.status.code(), Some(1));
    let missing_publish = run_pro5(&temp.0, &["quiz", "publish", "123", quiz.to_str().unwrap()]);
    assert_eq!(missing_publish.status.code(), Some(2));
}

#[test]
fn receipt_exec_records_v1_shape_and_propagates_exit() {
    let temp = Temp::new();
    temp.init_repo();
    let receipt = temp.0.join("receipt.json");
    let out = run_pro5(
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
            "--json",
            "--",
            "sh",
            "-c",
            "exit 3",
        ],
    );
    assert_eq!(out.status.code(), Some(3));
    let value: Value = serde_json::from_slice(&fs::read(&receipt).unwrap()).unwrap();
    assert_eq!(value["version"], 1);
    assert_eq!(value["exit_code"], 3);
    assert_eq!(value["timed_out"], false);
    assert_eq!(value["interruption_signal"], Value::Null);
    assert_eq!(value["command"]["argument_count"], 3);
    assert_eq!(value["command"]["argv_sha256"].as_str().unwrap().len(), 64);
    assert_eq!(value["git"]["fingerprint"].as_str().unwrap().len(), 64);
    assert_eq!(value["git"]["head"].as_str().unwrap().len(), 40);

    let missing = temp.0.join("missing.json");
    let out = run_pro5(
        &temp.0,
        &[
            "receipt",
            "exec",
            "--repo",
            temp.0.to_str().unwrap(),
            "--receipt",
            missing.to_str().unwrap(),
            "--timeout",
            "5",
            "--",
            "definitely-not-a-command-xyz",
        ],
    );
    assert_eq!(out.status.code(), Some(127));
    let value: Value = serde_json::from_slice(&fs::read(&missing).unwrap()).unwrap();
    assert_eq!(value["exit_code"], 127);

    let verified = run_pro5(
        &temp.0,
        &[
            "receipt",
            "verify",
            "--receipt",
            missing.to_str().unwrap(),
            "--expect-exit",
            "127",
            "--json",
        ],
    );
    assert!(verified.status.success());
    let data: Value = json(&verified);
    assert_eq!(data["data"]["valid"], true);

    let duplicate_target = temp.0.join("existing.json");
    fs::write(&duplicate_target, "keep").unwrap();
    let refused = run_pro5(
        &temp.0,
        &[
            "receipt",
            "exec",
            "--repo",
            temp.0.to_str().unwrap(),
            "--receipt",
            duplicate_target.to_str().unwrap(),
            "--timeout",
            "5",
            "--",
            "sh",
            "-c",
            "exit 0",
        ],
    );
    assert_eq!(refused.status.code(), Some(2));
    assert_eq!(fs::read_to_string(&duplicate_target).unwrap(), "keep");
}

#[test]
fn events_summary_matches_append_order_and_tolerates_branch_change() {
    let temp = Temp::new();
    temp.init_repo();
    let out = run_pro5(
        &temp.0,
        &[
            "run",
            "init",
            "--run-id",
            "demo-run",
            "--objective",
            "Events",
            "--contract",
            "issue/1",
            "--json",
        ],
    );
    assert!(out.status.success());
    let scope: Value = json(&run_pro5(&temp.0, &["run", "scope", "--json"]));
    let source = scope["data"]["source"].as_str().unwrap();
    let events = [
        json!({"schema_version":1,"event_id":"e2","invocation_id":"inv-b","run_id":"demo-run","event_type":"dispatch_requested","occurred_at":"2026-12-19T12:00:00Z","role":"factory_verifier","task_id":"review","attempt":1,"reason":"review","expected_outcome":"verdict","input_snapshot":source}),
        json!({"schema_version":1,"event_id":"e1","invocation_id":"inv-a","run_id":"demo-run","event_type":"dispatch_requested","occurred_at":"2026-12-19T12:00:00Z","role":"factory_implementer","task_id":"impl","attempt":1,"reason":"impl","expected_outcome":"change","input_snapshot":source,"model_requested":"model-a"}),
        json!({"schema_version":1,"event_id":"d1","invocation_id":"inv-a","run_id":"demo-run","event_type":"dispatched","occurred_at":"2026-12-19T12:00:01Z","agent_id":"agent-a"}),
        json!({"schema_version":1,"event_id":"c1","invocation_id":"inv-a","run_id":"demo-run","event_type":"completed","occurred_at":"2026-12-19T12:00:04Z","outcome":"ok","usage":{"input_tokens":10,"output_tokens":5,"cost_usd":null}}),
    ];
    for (index, event) in events.iter().enumerate() {
        let path = temp.0.join(format!("event-{index}.json"));
        fs::write(&path, serde_json::to_vec(event).unwrap()).unwrap();
        let out = run_pro5(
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
        assert!(
            out.status.success(),
            "{}",
            String::from_utf8_lossy(&out.stderr)
        );
    }
    let summary = json(&run_pro5(
        &temp.0,
        &["events", "summary", "--run-id", "demo-run", "--json"],
    ));
    let items = summary["data"]["invocations"].as_array().unwrap();
    assert_eq!(items.len(), 2);
    assert_eq!(items[0]["invocation_id"], "inv-b");
    assert_eq!(items[1]["invocation_id"], "inv-a");
    assert_eq!(items[1]["duration_seconds"], 3.0);
    assert_eq!(items[1]["usage"]["input_tokens"], 10);
    assert_eq!(items[1]["usage"]["output_tokens"], 5);
    assert_eq!(items[1]["usage"]["cost_usd"], Value::Null);
    assert_eq!(summary["data"]["invocation_count"], 2);
    assert_eq!(summary["data"]["open_count"], 1);
    assert_eq!(summary["data"]["retry_count"], 0);

    temp.git(&["checkout", "-qb", "merged-feature"]);
    let after_branch = run_pro5(
        &temp.0,
        &["events", "summary", "--run-id", "demo-run", "--json"],
    );
    assert!(after_branch.status.success());
    let after = json(&after_branch);
    assert_eq!(after["data"]["outcomes"], summary["data"]["outcomes"]);
    let input = temp.0.join("request.json");
    fs::write(&input, serde_json::to_vec(&events[0]).unwrap()).unwrap();
    let append = run_pro5(
        &temp.0,
        &[
            "events",
            "append",
            "--run-id",
            "demo-run",
            "--input",
            input.to_str().unwrap(),
            "--json",
        ],
    );
    assert!(!append.status.success());
}
