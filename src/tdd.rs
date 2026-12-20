//! Receipt-backed TDD evidence (I6 SL5).

use crate::platform::PlatformOpenOptions;
use crate::run_state::{Error, Lock, Result, error, is_hash, project_root, record_path, text};
use crate::strict_json::{self, Value};
use crate::time_util;
use serde_json::json;
use sha2::{Digest, Sha256};
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};

const TDD: &str = "tdd.jsonl";
const FIELDS: [&str; 8] = [
    "schema_version",
    "record_id",
    "run_id",
    "task_id",
    "criterion_id",
    "phase",
    "receipt",
    "occurred_at",
];
const PHASES: [&str; 3] = ["red", "green", "refactor"];

fn hex(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        out.push_str(&format!("{byte:02x}"));
    }
    out
}

fn path(root: &Path, run_id: &str) -> Result<PathBuf> {
    let (record, _) = crate::run_state::read_identity(root, run_id)?;
    Ok(record.parent().unwrap().join(TDD))
}

fn read(path: &Path, run_id: &str) -> Result<Vec<Value>> {
    if let Ok(metadata) = fs::symlink_metadata(path)
        && (metadata.file_type().is_symlink()
            || !metadata.is_file()
            || !crate::platform::single_link_path(path, &metadata)
                .map_err(|e| error("unsafe_path", e.0))?)
    {
        return Err(error("unsafe_path", "Refusing unsafe TDD file"));
    }
    let bytes = match fs::read(path) {
        Ok(bytes) => bytes,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(e) => return Err(error("io_error", format!("{}: {e}", path.display()))),
    };
    if !bytes.is_empty() && !bytes.ends_with(b"\n") {
        return Err(error("tdd_invalid_phase", "Truncated TDD history"));
    }
    let mut records = Vec::new();
    for line in bytes.split(|b| *b == b'\n') {
        if line.is_empty() {
            continue;
        }
        let record = strict_json::parse(line).map_err(|e| error("tdd_invalid_phase", e.0))?;
        validate(&record, run_id)?;
        records.push(record);
    }
    Ok(records)
}

fn validate(record: &Value, run_id: &str) -> Result<()> {
    crate::run_state::fields(record, &FIELDS, "tdd")?;
    if record.get("schema_version").and_then(Value::as_i64) != Some(1) {
        return Err(error("tdd_invalid_phase", "Unsupported TDD schema"));
    }
    for key in ["record_id", "task_id", "criterion_id"] {
        let value = text(record.get(key))
            .ok_or_else(|| error("tdd_invalid_phase", format!("Invalid {key}")))?;
        if !crate::run_state::is_identifier(value) {
            return Err(error("tdd_invalid_phase", format!("Invalid {key}")));
        }
    }
    if text(record.get("run_id")) != Some(run_id) {
        return Err(error("tdd_invalid_phase", "TDD run identity mismatch"));
    }
    let phase = text(record.get("phase")).unwrap_or("");
    if !PHASES.contains(&phase) {
        return Err(error("tdd_invalid_phase", "Invalid TDD phase"));
    }
    time_util::parse(
        text(record.get("occurred_at"))
            .ok_or_else(|| error("tdd_invalid_phase", "Invalid timestamp"))?,
    )?;
    let receipt = record
        .get("receipt")
        .ok_or_else(|| error("tdd_invalid_phase", "Invalid receipt reference"))?;
    crate::run_state::fields(receipt, &["path", "sha256"], "receipt reference")?;
    if text(receipt.get("path")).is_none()
        || receipt
            .get("sha256")
            .and_then(Value::as_str)
            .is_none_or(|v| !is_hash(v))
    {
        return Err(error("tdd_invalid_phase", "Invalid receipt reference"));
    }
    Ok(())
}

fn load_receipt(root: &Path, reference: &Value, phase: &str) -> Result<(String, Value)> {
    let relative = text(reference.get("path")).unwrap();
    let full = root.join(relative);
    crate::run_state::reject_symlink_parents(root, &full)?;
    let bytes = fs::read(&full)
        .map_err(|e| error("tdd_receipt_mismatch", format!("{}: {e}", full.display())))?;
    let digest = hex(Sha256::digest(&bytes).as_slice());
    if reference.get("sha256").and_then(Value::as_str) != Some(digest.as_str()) {
        return Err(error("tdd_receipt_mismatch", "Receipt hash does not match"));
    }
    let receipt = strict_json::parse(&bytes).map_err(|e| error("tdd_receipt_mismatch", e.0))?;
    crate::receipts::validate_receipt(&receipt)?;
    let started = time_util::parse(
        receipt
            .get("started_at")
            .and_then(Value::as_str)
            .ok_or_else(|| error("tdd_receipt_mismatch", "Receipt timestamp missing"))?,
    )?;
    if started.seconds > time_util::Timestamp::now().seconds + 300 {
        return Err(error("tdd_environment_failure", "Future-dated receipt"));
    }
    let exit = receipt
        .get("exit_code")
        .and_then(Value::as_i64)
        .unwrap_or(0);
    let timed_out = receipt
        .get("timed_out")
        .and_then(Value::as_bool)
        .unwrap_or(false);
    let interrupted = receipt
        .get("interruption_signal")
        .and_then(Value::as_i64)
        .is_some();
    if phase == "red" {
        if timed_out || interrupted || exit <= 0 || [124, 126, 127].contains(&exit) {
            return Err(error(
                "tdd_environment_failure",
                "Environment-class receipt cannot be assertion RED",
            ));
        }
    } else if timed_out || interrupted || exit != 0 {
        return Err(error(
            "tdd_environment_failure",
            "Passing TDD phase requires a clean zero-exit receipt",
        ));
    }
    Ok((digest, receipt))
}

fn ancestry(root: &Path, receipt: &Value) -> Result<()> {
    let head = receipt
        .get("git")
        .and_then(|g| g.get("head"))
        .and_then(Value::as_str)
        .ok_or_else(|| error("tdd_receipt_mismatch", "Receipt HEAD missing"))?;
    let status = std::process::Command::new("git")
        .args(["merge-base", "--is-ancestor", head, "HEAD"])
        .current_dir(root)
        .status()
        .map_err(|e| error("io_error", format!("git: {e}")))?;
    if !status.success() {
        return Err(error(
            "tdd_ancestry_mismatch",
            "Receipt HEAD is not an ancestor of the current HEAD",
        ));
    }
    Ok(())
}

fn append_record(root: &Path, run_id: &str, record: Value) -> Result<serde_json::Value> {
    let target = path(root, run_id)?;
    let lock = Lock::acquire(&record_path(root, run_id)?)?;
    let existing = read(&target, run_id)?;
    let phase = text(record.get("phase")).unwrap().to_owned();
    let task = text(record.get("task_id")).unwrap().to_owned();
    let criterion = text(record.get("criterion_id")).unwrap().to_owned();
    let record_id = text(record.get("record_id")).unwrap().to_owned();
    if let Some(previous) = existing
        .iter()
        .find(|e| text(e.get("record_id")) == Some(record_id.as_str()))
    {
        let same = previous
            .as_object()
            .zip(record.as_object())
            .is_some_and(|(a, b)| {
                a.iter().all(|(key, value)| {
                    key == "occurred_at"
                        || b.iter()
                            .any(|(other, other_value)| other == key && other_value == value)
                }) && a.len() == b.len()
            });
        if same {
            drop(lock);
            return Ok(json!({"status": "unchanged", "record_id": record_id}));
        }
        return Err(error("tdd_record_conflict", "Conflicting record ID"));
    }
    let mut phases = Vec::new();
    let mut last_time = None;
    for item in &existing {
        if text(item.get("task_id")) == Some(task.as_str())
            && text(item.get("criterion_id")) == Some(criterion.as_str())
        {
            phases.push(text(item.get("phase")).unwrap().to_owned());
            last_time = Some(time_util::parse(text(item.get("occurred_at")).unwrap())?);
        }
    }
    let invalid = match phase.as_str() {
        "red" => phases.iter().any(|p| p == "green"),
        "green" => {
            !phases.iter().any(|p| p == "red")
                || phases.iter().any(|p| p == "green" || p == "refactor")
        }
        "refactor" => !phases.iter().any(|p| p == "green"),
        _ => true,
    };
    if invalid {
        return Err(error("tdd_invalid_phase", "Invalid TDD phase ordering"));
    }
    let now = time_util::parse(text(record.get("occurred_at")).unwrap())?;
    if let Some(last) = last_time
        && now < last
    {
        return Err(error(
            "tdd_invalid_phase",
            "TDD timestamps must not go backwards",
        ));
    }
    validate(&record, run_id)?;
    let mut file = fs::OpenOptions::new()
        .append(true)
        .create(true)
        .private()
        .open(&target)
        .map_err(|e| error("io_error", format!("{}: {e}", target.display())))?;
    file.write_all(record.compact_sorted().as_bytes())
        .and_then(|_| file.write_all(b"\n"))
        .and_then(|_| file.sync_all())
        .map_err(|e| error("io_error", format!("{}: {e}", target.display())))?;
    drop(lock);
    Ok(json!({"status": "appended", "record_id": record_id}))
}

pub fn record(
    root: &Path,
    run_id: &str,
    record_id: &str,
    task: &str,
    criterion: &str,
    phase: &str,
    receipt_path: &str,
) -> Result<serde_json::Value> {
    if !PHASES.contains(&phase) {
        return Err(error("tdd_invalid_phase", "Invalid TDD phase"));
    }
    // Validate run identity before reading the plan so a missing run reports
    // run_not_found rather than plan_missing.
    let (record_file, _) = crate::run_state::read_identity(root, run_id)?;
    let plan_path = record_file.parent().unwrap().join("plan.json");
    let plan = crate::plan::read_plan(&plan_path)?;
    let tasks = plan
        .get("tasks")
        .and_then(Value::as_array)
        .ok_or_else(|| error("plan_invalid", "Invalid plan"))?;
    let task_value = tasks
        .iter()
        .find(|t| text(t.get("id")) == Some(task))
        .ok_or_else(|| error("task_not_found", "Task not found"))?;
    if !task_value
        .get("criteria")
        .and_then(Value::as_array)
        .unwrap()
        .iter()
        .any(|c| text(c.get("id")) == Some(criterion))
    {
        return Err(error("criterion_not_found", "Criterion not found"));
    }
    if receipt_path.is_empty()
        || Path::new(receipt_path).is_absolute()
        || receipt_path
            .split('/')
            .any(|part| part == "." || part == "..")
    {
        return Err(error(
            "unsafe_path",
            "Receipt path must stay inside the project",
        ));
    }
    let full = root.join(receipt_path);
    crate::run_state::reject_symlink_parents(root, &full)?;
    let metadata = match fs::symlink_metadata(&full) {
        Ok(metadata) => metadata,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            return Err(error("receipt_missing", "TDD receipt does not exist"));
        }
        Err(e) => {
            return Err(error(
                "tdd_receipt_mismatch",
                format!("{}: {e}", full.display()),
            ));
        }
    };
    if metadata.file_type().is_symlink()
        || !metadata.is_file()
        || !crate::platform::single_link_path(&full, &metadata)
            .map_err(|e| error("unsafe_path", e.0))?
    {
        return Err(error(
            "unsafe_path",
            "TDD receipt must be a regular, single-link, non-symlinked file",
        ));
    }
    let canonical = fs::canonicalize(&full)
        .map_err(|e| error("tdd_receipt_mismatch", format!("{}: {e}", full.display())))?;
    if !canonical.starts_with(root) {
        return Err(error("unsafe_path", "Receipt path escapes the project"));
    }
    let reference = Value::object([
        ("path", Value::string(receipt_path)),
        (
            "sha256",
            Value::string(hex(Sha256::digest(
                fs::read(&full).map_err(|e| error("tdd_receipt_mismatch", e.to_string()))?,
            )
            .as_slice())),
        ),
    ]);
    let (_, receipt) = load_receipt(root, &reference, phase)?;
    ancestry(root, &receipt)?;
    let record = Value::object([
        ("schema_version", Value::int(1)),
        ("record_id", Value::string(record_id)),
        ("run_id", Value::string(run_id)),
        ("task_id", Value::string(task)),
        ("criterion_id", Value::string(criterion)),
        ("phase", Value::string(phase)),
        ("receipt", reference),
        (
            "occurred_at",
            Value::string(time_util::Timestamp::now().format()),
        ),
    ]);
    append_record(root, run_id, record)
}

pub fn criterion_green(root: &Path, run_id: &str, task: &str, criterion: &str) -> bool {
    let Ok(target) = path(root, run_id) else {
        return false;
    };
    let Ok(records) = read(&target, run_id) else {
        return false;
    };
    let mut red = false;
    let mut green = false;
    for r in records.iter().filter(|r| {
        text(r.get("task_id")) == Some(task) && text(r.get("criterion_id")) == Some(criterion)
    }) {
        match text(r.get("phase")) {
            Some("red") => red = true,
            Some("green" | "refactor") => green = true,
            _ => {}
        }
    }
    red && green
}

pub fn verify(
    root: &Path,
    run_id: &str,
    task: Option<&str>,
    criterion: Option<&str>,
) -> Result<serde_json::Value> {
    let target = path(root, run_id)?;
    let records = read(&target, run_id)?;
    let plan_path = record_path(root, run_id)?
        .parent()
        .unwrap()
        .join("plan.json");
    let plan = crate::plan::read_plan(&plan_path)?;
    let mut tasks = Vec::new();
    for task_value in plan.get("tasks").and_then(Value::as_array).unwrap() {
        let task_id = text(task_value.get("id")).unwrap();
        if task.is_some_and(|value| value != task_id) {
            continue;
        }
        let mut criteria = Vec::new();
        for criterion_value in task_value
            .get("criteria")
            .and_then(Value::as_array)
            .unwrap()
        {
            let criterion_id = text(criterion_value.get("id")).unwrap();
            if criterion.is_some_and(|value| value != criterion_id) {
                continue;
            }
            let phases: Vec<&str> = records
                .iter()
                .filter(|r| {
                    text(r.get("task_id")) == Some(task_id)
                        && text(r.get("criterion_id")) == Some(criterion_id)
                })
                .filter_map(|r| text(r.get("phase")))
                .collect();
            let status = if phases.contains(&"refactor") {
                "refactor_observed"
            } else if phases.contains(&"green") {
                "green_observed"
            } else if phases.contains(&"red") {
                "red_only"
            } else {
                "pending"
            };
            let latest = records
                .iter()
                .rev()
                .find(|r| {
                    text(r.get("task_id")) == Some(task_id)
                        && text(r.get("criterion_id")) == Some(criterion_id)
                })
                .map(|r| {
                    json!({
                        "path": r.get("receipt").and_then(|x| x.get("path")).and_then(Value::as_str),
                        "sha256": r.get("receipt").and_then(|x| x.get("sha256")).and_then(Value::as_str),
                        "phase": r.get("phase").and_then(Value::as_str),
                        "occurred_at": r.get("occurred_at").and_then(Value::as_str),
                    })
                });
            criteria.push(
                json!({"criterion_id": criterion_id, "status": status, "latest_receipt": latest}),
            );
        }
        if !criteria.is_empty() {
            tasks.push(json!({"task_id": task_id, "criteria": criteria}));
        }
    }
    if task.is_some() && tasks.is_empty() {
        return Err(error("task_not_found", "Selected task not found"));
    }
    if criterion.is_some()
        && tasks.iter().all(|task| {
            task.get("criteria")
                .and_then(serde_json::Value::as_array)
                .is_some_and(Vec::is_empty)
        })
    {
        return Err(error("criterion_not_found", "Selected criterion not found"));
    }
    Ok(json!({"run_id": run_id, "tasks": tasks}))
}

fn all_green(data: &serde_json::Value) -> bool {
    data.get("tasks")
        .and_then(serde_json::Value::as_array)
        .is_none_or(|tasks| {
            tasks.iter().all(|task| {
                task.get("criteria")
                    .and_then(serde_json::Value::as_array)
                    .is_none_or(|criteria| {
                        criteria.iter().all(|criterion| {
                            matches!(
                                criterion.get("status").and_then(serde_json::Value::as_str),
                                Some("green_observed" | "refactor_observed")
                            )
                        })
                    })
            })
        })
}

fn envelope(command: &str, data: serde_json::Value) -> serde_json::Value {
    json!({"schema_version": 1, "command": command, "data": data})
}

fn fail(command: &str, json: bool, error: Error) -> i32 {
    if json {
        eprintln!(
            "{}",
            serde_json::json!({"schema_version": 1, "command": command, "error": {"code": error.code, "message": error.message}})
        );
    } else {
        eprintln!("{}: {}", error.code, error.message);
    }
    if error.code == "usage_error" { 2 } else { 1 }
}

fn human_text(value: Option<&serde_json::Value>) -> Option<&str> {
    value.and_then(serde_json::Value::as_str)
}

fn print_human(command: &str, data: &serde_json::Value) {
    match command {
        "tdd record" => {
            let id = human_text(data.get("record_id")).unwrap_or("unknown");
            if human_text(data.get("status")) == Some("unchanged") {
                println!("TDD record {id} already present; no change.");
            } else {
                println!("TDD record {id} appended.");
            }
        }
        "tdd verify" => {
            println!(
                "TDD verification for run {}:",
                human_text(data.get("run_id")).unwrap_or("unknown")
            );
            let mut total = 0;
            let mut green = 0;
            if let Some(tasks) = data.get("tasks").and_then(serde_json::Value::as_array) {
                for task in tasks {
                    let task_id = human_text(task.get("task_id")).unwrap_or("unknown");
                    if let Some(criteria) =
                        task.get("criteria").and_then(serde_json::Value::as_array)
                    {
                        for criterion in criteria {
                            total += 1;
                            let status = human_text(criterion.get("status")).unwrap_or("unknown");
                            if matches!(status, "green_observed" | "refactor_observed") {
                                green += 1;
                            }
                            let latest = criterion.get("latest_receipt");
                            let receipt = match latest {
                                None | Some(serde_json::Value::Null) => "no receipt".to_owned(),
                                Some(latest) => format!(
                                    "latest {} {}",
                                    human_text(latest.get("phase")).unwrap_or("unknown"),
                                    human_text(latest.get("path")).unwrap_or("unknown")
                                ),
                            };
                            println!(
                                "  {}/{}: {} ({receipt})",
                                task_id,
                                human_text(criterion.get("criterion_id")).unwrap_or("unknown"),
                                status
                            );
                        }
                    }
                }
            }
            if total == 0 {
                println!("TDD verification: no criteria selected.");
            } else if green == total {
                println!("TDD verification: all selected criteria are green.");
            } else {
                println!("TDD verification: not all selected criteria are green.");
            }
        }
        _ => println!("{command} completed."),
    }
}

pub fn cli(args: &[String]) -> i32 {
    if crate::factory::help_requested(args) {
        println!(
            "usage: pro5 tdd record --run-id <id> --record-id <id> --task <id> --criterion <id> --phase <phase> --receipt <file> [--project <git-root>] [--json]"
        );
        println!(
            "       pro5 tdd verify --run-id <id> [--task <id>] [--criterion <id>] [--project <git-root>] [--json]"
        );
        return 0;
    }
    let json_requested = crate::factory::json_requested(args);
    let command = args.first().map(String::as_str).unwrap_or("");
    if !["record", "verify"].contains(&command) {
        let message = if command.is_empty() || command.starts_with('-') {
            "missing command"
        } else {
            "unknown command"
        };
        return fail("tdd", json_requested, error("usage_error", message));
    }
    let full = format!("tdd {command}");
    let mut root = match std::env::current_dir() {
        Ok(root) => root,
        Err(e) => return fail(&full, json_requested, error("io_error", e.to_string())),
    };
    let mut run_id = None;
    let mut record_id = None;
    let mut task = None;
    let mut criterion = None;
    let mut phase = None;
    let mut receipt = None;
    let mut json = json_requested;
    let mut index = 1;
    while index < args.len() {
        match args[index].as_str() {
            "--project" => {
                index += 1;
                let Some(value) = args.get(index).filter(|value| !value.starts_with("--")) else {
                    return fail(
                        &full,
                        json_requested,
                        error("usage_error", "--project requires a value"),
                    );
                };
                root = PathBuf::from(value);
            }
            "--run-id" => {
                index += 1;
                let Some(value) = args.get(index).filter(|value| !value.starts_with("--")) else {
                    return fail(
                        &full,
                        json_requested,
                        error("usage_error", "--run-id requires a value"),
                    );
                };
                run_id = Some(value.clone());
            }
            "--record-id" => {
                index += 1;
                let Some(value) = args.get(index).filter(|value| !value.starts_with("--")) else {
                    return fail(
                        &full,
                        json_requested,
                        error("usage_error", "--record-id requires a value"),
                    );
                };
                record_id = Some(value.clone());
            }
            "--task" => {
                index += 1;
                let Some(value) = args.get(index).filter(|value| !value.starts_with("--")) else {
                    return fail(
                        &full,
                        json_requested,
                        error("usage_error", "--task requires a value"),
                    );
                };
                task = Some(value.clone());
            }
            "--criterion" => {
                index += 1;
                let Some(value) = args.get(index).filter(|value| !value.starts_with("--")) else {
                    return fail(
                        &full,
                        json_requested,
                        error("usage_error", "--criterion requires a value"),
                    );
                };
                criterion = Some(value.clone());
            }
            "--phase" => {
                index += 1;
                let Some(value) = args.get(index).filter(|value| !value.starts_with("--")) else {
                    return fail(
                        &full,
                        json_requested,
                        error("usage_error", "--phase requires a value"),
                    );
                };
                phase = Some(value.clone());
            }
            "--receipt" => {
                index += 1;
                let Some(value) = args.get(index).filter(|value| !value.starts_with("--")) else {
                    return fail(
                        &full,
                        json_requested,
                        error("usage_error", "--receipt requires a value"),
                    );
                };
                receipt = Some(value.clone());
            }
            "--json" => json = true,
            other => {
                return fail(
                    &full,
                    json_requested,
                    error("usage_error", format!("unexpected argument: {other}")),
                );
            }
        }
        index += 1;
    }
    let Some(run_id) = run_id else {
        return fail(
            &full,
            json_requested,
            error("usage_error", "--run-id required"),
        );
    };
    if command == "record"
        && (record_id.is_none()
            || task.is_none()
            || criterion.is_none()
            || phase.is_none()
            || receipt.is_none())
    {
        return fail(
            &full,
            json,
            error(
                "usage_error",
                "record requires --record-id, --task, --criterion, --phase, --receipt",
            ),
        );
    }
    let root = match project_root(&root) {
        Ok(root) => root,
        Err(error) => return fail(&full, json, error),
    };
    let result = if command == "record" {
        match (record_id, task, criterion, phase, receipt) {
            (Some(record_id), Some(task), Some(criterion), Some(phase), Some(receipt)) => record(
                &root, &run_id, &record_id, &task, &criterion, &phase, &receipt,
            ),
            _ => {
                return fail(
                    &full,
                    json,
                    error(
                        "usage_error",
                        "record requires --record-id, --task, --criterion, --phase, --receipt",
                    ),
                );
            }
        }
    } else {
        verify(&root, &run_id, task.as_deref(), criterion.as_deref())
    };
    match result {
        Ok(data) => {
            let green = all_green(&data);
            if json {
                println!("{}", envelope(&full, data));
            } else {
                print_human(&full, &data);
            }
            if command == "verify" && !green { 1 } else { 0 }
        }
        Err(error) => fail(&full, json, error),
    }
}
