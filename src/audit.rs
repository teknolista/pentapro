//! Read-only native run audit (PP-15, I9 S9).
//!
//! Composes one existing run record, its invocation events and an optional
//! metrics ledger into a bounded report. Missing values stay `unknown`; no
//! event, usage or timestamp is fabricated and no other run is scanned.

use serde_json::{Map, Value, json};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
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
    let base = match root {
        Some(root) => root,
        None => match std::env::current_dir() {
            Ok(cwd) => cwd,
            Err(_) => return audit_fail(json_out, "cannot determine current directory"),
        },
    };
    let run_dir = match find_run_dir(&base, &run) {
        Some(path) => path,
        None => {
            return audit_fail(
                json_out,
                &format!("run '{run}' not found under docs/agents/runs"),
            );
        }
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

fn find_run_dir(base: &Path, run: &str) -> Option<PathBuf> {
    let mut current = Some(base);
    while let Some(directory) = current {
        let candidate = directory.join("docs/agents/runs").join(run);
        if candidate.join("run.json").is_file() {
            return Some(candidate);
        }
        current = directory.parent();
    }
    None
}

fn build(run_dir: &Path, run: &str) -> Result<Value, String> {
    let record: Value = serde_json::from_str(
        &fs::read_to_string(run_dir.join("run.json"))
            .map_err(|error| format!("cannot read run.json: {error}"))?,
    )
    .map_err(|error| format!("run.json is not valid JSON: {error}"))?;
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
    let skill_usage = skill_usage(&events);
    let mut metrics_summary = Value::Null;
    if let Some((entries, malformed)) = metrics {
        metrics_summary = json!({"entries": entries, "malformedLines": malformed});
    }
    Ok(json!({
        "runId": record.get("run_id").and_then(Value::as_str).unwrap_or(run),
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
    let text = match fs::read_to_string(path) {
        Ok(text) => text,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(error) => return Err(format!("cannot read events.jsonl: {error}")),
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
    let text = match fs::read_to_string(path) {
        Ok(text) => text,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(format!("cannot read metrics.jsonl: {error}")),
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
    let mut grouped: BTreeMap<String, Map<String, Value>> = BTreeMap::new();
    for event in events {
        let Some(id) = event.get("invocation_id").and_then(Value::as_str) else {
            continue;
        };
        if !grouped.contains_key(id) {
            order.push(id.to_owned());
            grouped.insert(id.to_owned(), Map::new());
        }
        let entry = grouped.get_mut(id).expect("grouped");
        entry.insert("invocationId".to_owned(), Value::String(id.to_owned()));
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
            ("duration_seconds", "durationSeconds"),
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
    order
        .into_iter()
        .map(|id| {
            let mut entry = grouped.remove(&id).unwrap_or_default();
            let open = !matches!(
                entry.get("lastEventType").and_then(Value::as_str),
                Some("result_accepted" | "completed" | "failed" | "cancelled")
            );
            entry.insert("open".to_owned(), Value::Bool(open));
            for field in [
                "modelRequested",
                "modelObserved",
                "effortRequested",
                "effortObserved",
                "durationSeconds",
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

fn skill_usage(events: &[Value]) -> Value {
    let mut skills = BTreeSet::new();
    for event in events {
        if let Some(skill) = event.get("skill").and_then(Value::as_str) {
            skills.insert(skill.to_owned());
        }
    }
    if skills.is_empty() {
        json!("unknown")
    } else {
        json!(skills.into_iter().collect::<Vec<_>>())
    }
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
