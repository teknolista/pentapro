//! Read-only native run audit (PP-15, I9 S9).
//!
//! Composes one existing run record, its invocation events and an optional
//! metrics ledger into a bounded report. Missing values stay `unknown`; no
//! event, usage or timestamp is fabricated and no other run is scanned.

use crate::time_util;
use serde_json::{Map, Value, json};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    io::Read,
    path::{Path, PathBuf},
};

fn usage_fail(json: bool, message: &str) -> i32 {
    if json {
        eprintln!(
            "{}",
            serde_json::json!({"schema_version": 1, "command": "audit", "error": {"code": "usage_error", "message": message}})
        );
    } else {
        eprintln!("usage_error: {message}");
    }
    2
}

fn audit_fail(json: bool, message: &str) -> i32 {
    if json {
        eprintln!(
            "{}",
            serde_json::json!({"schema_version": 1, "command": "audit", "error": {"code": "audit_error", "message": message}})
        );
    } else {
        eprintln!("Error: {message}");
    }
    1
}

pub fn cli(args: &[String]) -> i32 {
    if crate::factory::help_requested(args) {
        print_help();
        return 0;
    }
    let json_out = crate::factory::json_requested(args);
    let command = args.first().map(String::as_str).unwrap_or("");
    if command.is_empty() || command.starts_with('-') {
        return usage_fail(json_out, "missing audit command");
    }
    if command != "report" {
        return usage_fail(json_out, "unknown audit command");
    }
    let mut run = None;
    let mut root: Option<PathBuf> = None;
    let mut index = 1;
    while index < args.len() {
        match args[index].as_str() {
            "--run" => {
                let Some(value) = args.get(index + 1).filter(|value| !value.starts_with("--"))
                else {
                    return usage_fail(json_out, "option '--run <id>' argument missing");
                };
                run = Some(value.clone());
                index += 1;
            }
            value if value.starts_with("--run=") => {
                run = Some(value["--run=".len()..].to_owned());
            }
            "--json" => {}
            "--root" => {
                let Some(value) = args.get(index + 1).filter(|value| !value.starts_with("--"))
                else {
                    return usage_fail(json_out, "option '--root <path>' argument missing");
                };
                root = Some(PathBuf::from(value));
                index += 1;
            }
            "-h" | "--help" => {
                print_help();
                return 0;
            }
            other => {
                return usage_fail(json_out, &format!("unexpected argument '{other}'"));
            }
        }
        index += 1;
    }
    let Some(run) = run else {
        return usage_fail(json_out, "missing required option '--run <id>'");
    };
    if !crate::run_state::is_identifier(&run) {
        return audit_fail(
            json_out,
            "invalid run ID; expected lowercase letters, digits and single hyphens",
        );
    }
    let base = match root {
        Some(root) => root,
        None => match std::env::current_dir() {
            Ok(cwd) => cwd,
            Err(_) => return audit_fail(json_out, "cannot determine current directory"),
        },
    };
    let run_dir = match find_run_dir(&base, &run) {
        Ok(Some(path)) => path,
        Ok(None) => {
            return audit_fail(
                json_out,
                &format!("run '{run}' not found under docs/agents/runs"),
            );
        }
        Err(message) => return audit_fail(json_out, &message),
    };
    let report = match build(&run_dir, &run) {
        Ok(report) => report,
        Err(message) => return audit_fail(json_out, &message),
    };
    if json_out {
        println!(
            "{}",
            serde_json::to_string_pretty(&report).expect("audit serializes")
        );
    } else {
        print_human(&report);
    }
    0
}

fn print_help() {
    println!("Usage: pro5 audit report --run <run-id> [--json] [--root <path>]");
    println!();
    println!("Compose a read-only audit of one factory run.");
    println!(
        "Reads only docs/agents/runs/<run-id>; never writes, calls a model or scans other runs."
    );
}

fn find_run_dir(base: &Path, run: &str) -> Result<Option<PathBuf>, String> {
    let base = fs::canonicalize(base)
        .map_err(|error| format!("cannot resolve project root {}: {error}", base.display()))?;
    let mut current = Some(base.as_path());
    while let Some(directory) = current {
        let runs = directory.join("docs").join("agents").join("runs");
        match fs::symlink_metadata(&runs) {
            Ok(metadata) => {
                if metadata.file_type().is_symlink() || !metadata.is_dir() {
                    return Err("refusing symlinked or non-directory docs/agents/runs".to_owned());
                }
                let canonical_runs = fs::canonicalize(&runs)
                    .map_err(|error| format!("cannot resolve docs/agents/runs: {error}"))?;
                if canonical_runs != runs {
                    return Err("refusing symlinked docs/agents/runs path".to_owned());
                }
                let candidate = runs.join(run);
                match fs::symlink_metadata(&candidate) {
                    Ok(metadata) => {
                        if metadata.file_type().is_symlink() || !metadata.is_dir() {
                            return Err(format!("refusing symlinked or non-directory run '{run}'"));
                        }
                        let canonical_candidate = fs::canonicalize(&candidate)
                            .map_err(|error| format!("cannot resolve run '{run}': {error}"))?;
                        if canonical_candidate.parent() != Some(canonical_runs.as_path())
                            || canonical_candidate != canonical_runs.join(run)
                        {
                            return Err(format!("refusing run '{run}' outside docs/agents/runs"));
                        }
                        let record = candidate.join("run.json");
                        match fs::symlink_metadata(&record) {
                            Ok(metadata)
                                if metadata.is_file() && !metadata.file_type().is_symlink() =>
                            {
                                return Ok(Some(candidate));
                            }
                            Ok(_) => {
                                return Err(format!(
                                    "refusing symlinked or non-regular run.json for run '{run}'"
                                ));
                            }
                            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
                            Err(error) => {
                                return Err(format!(
                                    "cannot inspect run.json for run '{run}': {error}"
                                ));
                            }
                        }
                    }
                    Err(error)
                        if matches!(
                            error.kind(),
                            std::io::ErrorKind::NotFound | std::io::ErrorKind::NotADirectory
                        ) => {}
                    Err(error) => {
                        return Err(format!("cannot inspect run '{run}': {error}"));
                    }
                }
            }
            Err(error)
                if matches!(
                    error.kind(),
                    std::io::ErrorKind::NotFound | std::io::ErrorKind::NotADirectory
                ) => {}
            Err(error) => return Err(format!("cannot inspect docs/agents/runs: {error}")),
        }
        current = directory.parent();
    }
    Ok(None)
}

fn read_regular_text(path: &Path, label: &str) -> Result<Option<String>, String> {
    let metadata = match fs::symlink_metadata(path) {
        Ok(metadata) => metadata,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(format!("cannot inspect {label}: {error}")),
    };
    if metadata.file_type().is_symlink() || !metadata.is_file() {
        return Err(format!("refusing symlinked or non-regular {label}"));
    }
    let mut file = crate::platform::open_read_nofollow(path)
        .map_err(|error| format!("cannot open {label}: {error}"))?;
    let mut bytes = Vec::new();
    file.read_to_end(&mut bytes)
        .map_err(|error| format!("cannot read {label}: {error}"))?;
    String::from_utf8(bytes)
        .map(Some)
        .map_err(|_| format!("{label} is not valid UTF-8"))
}

fn build(run_dir: &Path, run: &str) -> Result<Value, String> {
    let record_text = read_regular_text(&run_dir.join("run.json"), "run.json")?
        .ok_or_else(|| "run.json is missing".to_owned())?;
    let record: Value = serde_json::from_str(&record_text)
        .map_err(|error| format!("run.json is not valid JSON: {error}"))?;
    let stored_run = record
        .get("run_id")
        .and_then(Value::as_str)
        .ok_or_else(|| "run.json is missing run_id".to_owned())?;
    if stored_run != run {
        return Err(format!(
            "run.json run_id '{stored_run}' does not match requested run '{run}'"
        ));
    }
    let events = read_events(&run_dir.join("events.jsonl"))?;
    let metrics = read_metrics(&run_dir.join("metrics.jsonl"))?;

    let gates = record
        .get("gates")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    let tasks = record
        .get("tasks")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    let invocations = group_invocations(&events);
    let mut gaps = Vec::new();
    for gate in &gates {
        let status = gate["status"].as_str().unwrap_or("unknown");
        if status == "passed"
            && gate
                .get("evidence")
                .and_then(Value::as_str)
                .is_none_or(str::is_empty)
        {
            gaps.push(format!(
                "gate '{}' is passed without evidence",
                gate["id"].as_str().unwrap_or("unknown")
            ));
        }
        if gate["required"].as_bool().unwrap_or(true) && status == "pending" {
            gaps.push(format!(
                "required gate '{}' is pending",
                gate["id"].as_str().unwrap_or("unknown")
            ));
        }
    }
    for task in &tasks {
        if task["status"] == "done"
            && task
                .get("evidence")
                .and_then(Value::as_str)
                .is_none_or(str::is_empty)
        {
            gaps.push(format!(
                "task '{}' is done without evidence",
                task["id"].as_str().unwrap_or("unknown")
            ));
        }
        if task["status"] == "blocked" {
            gaps.push(format!(
                "task '{}' is blocked",
                task["id"].as_str().unwrap_or("unknown")
            ));
        }
    }
    for invocation in &invocations {
        if invocation["open"].as_bool().unwrap_or(false) {
            gaps.push(format!(
                "invocation '{}' is open",
                invocation["invocationId"].as_str().unwrap_or("unknown")
            ));
        }
    }
    let lesson_references = lesson_references(&record, &events);
    let skill_usage = json!("unknown");
    let mut metrics_summary = Value::Null;
    if let Some((entries, malformed)) = metrics {
        metrics_summary = json!({"entries": entries, "malformedLines": malformed});
    }
    Ok(json!({
        "runId": stored_run,
        "path": run_dir.display().to_string(),
        "state": record.get("state").cloned().unwrap_or(Value::Null),
        "recordVersion": record.get("record_version").cloned().unwrap_or(Value::Null),
        "objective": record.get("objective").cloned().unwrap_or(Value::Null),
        "repository": record.get("repository").cloned().unwrap_or(Value::Null),
        "snapshot": record.get("snapshot").cloned().unwrap_or(Value::Null),
        "gates": gates,
        "tasks": tasks,
        "invocations": invocations,
        "operations": record.get("operations").cloned().unwrap_or_else(|| json!([])),
        "blockers": record.get("blockers").cloned().unwrap_or_else(|| json!([])),
        "nextAction": record.get("next_action").cloned().unwrap_or(Value::Null),
        "metrics": metrics_summary,
        "lessonReferences": lesson_references,
        "skillUsage": skill_usage,
        "coverageGaps": gaps,
    }))
}

fn read_events(path: &Path) -> Result<Vec<Value>, String> {
    let Some(text) = read_regular_text(path, "events.jsonl")? else {
        return Ok(Vec::new());
    };
    let mut events = Vec::new();
    for line in text.lines().filter(|line| !line.trim().is_empty()) {
        let event: Value = serde_json::from_str(line)
            .map_err(|error| format!("events.jsonl contains invalid JSON: {error}"))?;
        events.push(event);
    }
    Ok(events)
}

fn read_metrics(path: &Path) -> Result<Option<(Vec<Value>, usize)>, String> {
    let Some(text) = read_regular_text(path, "metrics.jsonl")? else {
        return Ok(None);
    };
    let mut entries = Vec::new();
    let mut malformed = 0;
    for line in text.lines().filter(|line| !line.trim().is_empty()) {
        match serde_json::from_str::<Value>(line) {
            Ok(value) => entries.push(value),
            Err(_) => malformed += 1,
        }
    }
    Ok(Some((entries, malformed)))
}

fn group_invocations(events: &[Value]) -> Vec<Value> {
    let mut order = Vec::new();
    let mut series: BTreeMap<String, Vec<&Value>> = BTreeMap::new();
    for event in events {
        let Some(id) = event.get("invocation_id").and_then(Value::as_str) else {
            continue;
        };
        if !series.contains_key(id) {
            order.push(id.to_owned());
        }
        series.entry(id.to_owned()).or_default().push(event);
    }
    order
        .into_iter()
        .map(|id| {
            let invocation = series.remove(&id).unwrap_or_default();
            let mut entry = Map::new();
            entry.insert("invocationId".to_owned(), Value::String(id));
            for event in &invocation {
                for (source, target) in [
                    ("role", "role"),
                    ("task_id", "taskId"),
                    ("attempt", "attempt"),
                    ("agent_id", "agentId"),
                    ("occurred_at", "lastEventAt"),
                    ("outcome", "outcome"),
                    ("evidence", "evidence"),
                    ("model_requested", "modelRequested"),
                    ("model_observed", "modelObserved"),
                    ("effort_requested", "effortRequested"),
                    ("effort_observed", "effortObserved"),
                    ("usage", "usage"),
                ] {
                    if let Some(value) = event.get(source)
                        && !value.is_null()
                    {
                        entry.insert(target.to_owned(), value.clone());
                    }
                }
                let event_type = event
                    .get("event_type")
                    .and_then(Value::as_str)
                    .unwrap_or("");
                if !event_type.is_empty() {
                    entry.insert(
                        "lastEventType".to_owned(),
                        Value::String(event_type.to_owned()),
                    );
                }
            }
            let open = matches!(
                entry.get("lastEventType").and_then(Value::as_str),
                Some("dispatch_requested" | "dispatched")
            );
            entry.insert("open".to_owned(), Value::Bool(open));
            let timestamp = |predicate: &dyn Fn(&str) -> bool| {
                invocation
                    .iter()
                    .find(|event| {
                        event
                            .get("event_type")
                            .and_then(Value::as_str)
                            .is_some_and(predicate)
                    })
                    .and_then(|event| event.get("occurred_at").and_then(Value::as_str))
            };
            let duration = match (
                timestamp(&|kind| kind == "dispatched"),
                timestamp(&|kind| {
                    matches!(kind, "completed" | "failed" | "cancelled" | "interrupted")
                }),
            ) {
                (Some(start), Some(end)) => {
                    match (time_util::parse(start), time_util::parse(end)) {
                        (Ok(start), Ok(end)) if end >= start => Some(
                            (end.seconds - start.seconds) as f64
                                + (end.nanos as f64 - start.nanos as f64) / 1_000_000_000.0,
                        ),
                        _ => None,
                    }
                }
                _ => None,
            };
            entry.insert(
                "durationSeconds".to_owned(),
                duration.map_or_else(|| json!("unknown"), |seconds| json!(seconds)),
            );
            for field in [
                "modelRequested",
                "modelObserved",
                "effortRequested",
                "effortObserved",
                "usage",
            ] {
                entry
                    .entry(field.to_owned())
                    .or_insert(Value::String("unknown".to_owned()));
            }
            Value::Object(entry)
        })
        .collect()
}

fn lesson_references(record: &Value, events: &[Value]) -> Vec<String> {
    let mut found = BTreeSet::new();
    let mut inspect = |value: &Value| {
        let text = value.to_string();
        for part in
            text.split(|character: char| !(character.is_ascii_alphanumeric() || character == '-'))
        {
            if part.starts_with("LL-") && part[3..].chars().all(|c| c.is_ascii_digit()) {
                found.insert(part.to_owned());
            }
        }
    };
    inspect(record);
    for event in events {
        inspect(event);
    }
    found.into_iter().collect()
}

fn print_human(report: &Value) {
    println!(
        "Audit report: {}",
        report["runId"].as_str().unwrap_or("unknown")
    );
    println!(
        "State: {} (record v{})",
        report["state"].as_str().unwrap_or("unknown"),
        report["recordVersion"]
    );
    println!("Path: {}", report["path"].as_str().unwrap_or("unknown"));
    if let Some(objective) = report["objective"].as_str() {
        println!("Objective: {objective}");
    }
    let gates = report["gates"].as_array().cloned().unwrap_or_default();
    let passed = gates
        .iter()
        .filter(|gate| gate["status"] == "passed")
        .count();
    let pending = gates
        .iter()
        .filter(|gate| gate["status"] == "pending")
        .count();
    println!(
        "Gates: {passed} passed, {pending} pending, {} total",
        gates.len()
    );
    let tasks = report["tasks"].as_array().cloned().unwrap_or_default();
    println!("Tasks: {} total", tasks.len());
    let invocations = report["invocations"]
        .as_array()
        .cloned()
        .unwrap_or_default();
    println!(
        "Invocations: {} ({} open)",
        invocations.len(),
        invocations
            .iter()
            .filter(|invocation| invocation["open"] == true)
            .count()
    );
    if let Some(next) = report["nextAction"].as_str() {
        println!("Next action: {next}");
    }
    let gaps = report["coverageGaps"]
        .as_array()
        .cloned()
        .unwrap_or_default();
    if gaps.is_empty() {
        println!("Coverage gaps: none recorded");
    } else {
        println!("Coverage gaps:");
        for gap in gaps {
            if let Some(gap) = gap.as_str() {
                println!("  - {gap}");
            }
        }
    }
}
