//! Append-only invocation events (I6 SL2).

use crate::platform::PlatformOpenOptions;
use crate::run_state::{
    Error, Lock, Result, branch, error, is_hash, is_identifier, project_root, read_record,
    record_path, text, validate,
};
use crate::strict_json::{self, Value};
use crate::time_util;
use serde_json::json;
use std::collections::{BTreeMap, HashMap, HashSet};
use std::fs;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};

const BASE: [&str; 6] = [
    "schema_version",
    "event_id",
    "invocation_id",
    "run_id",
    "event_type",
    "occurred_at",
];
const REQUEST: [&str; 6] = [
    "role",
    "task_id",
    "attempt",
    "reason",
    "expected_outcome",
    "input_snapshot",
];
const OPTIONAL: [&str; 7] = [
    "model_requested",
    "effort_requested",
    "model_observed",
    "effort_observed",
    "output_snapshot",
    "parent_invocation_id",
    "usage",
];
const EVIDENCE: &str = "evidence";
const EVENTS: [&str; 9] = [
    "dispatch_requested",
    "dispatched",
    "completed",
    "failed",
    "cancelled",
    "interrupted",
    "dispatch_failed",
    "result_accepted",
    "result_rejected",
];
const TERMINAL: [&str; 7] = [
    "dispatch_failed",
    "completed",
    "failed",
    "cancelled",
    "interrupted",
    "result_accepted",
    "result_rejected",
];

fn allowed(event_type: &str) -> &'static [&'static str] {
    match event_type {
        "dispatch_requested" => &["dispatched", "dispatch_failed", "cancelled"],
        "dispatched" => &["completed", "failed", "cancelled", "interrupted"],
        "completed" => &["result_accepted", "result_rejected"],
        _ => &[],
    }
}

fn validate_shape(event: &Value, run_id: &str) -> Result<()> {
    let event_type = text(event.get("event_type"))
        .ok_or_else(|| error("events_invalid", "Invalid event type"))?;
    if !EVENTS.contains(&event_type) {
        return Err(error("events_invalid", "Invalid event type"));
    }
    let mut required: Vec<&str> = BASE.to_vec();
    if event_type == "dispatch_requested" {
        required.extend(REQUEST);
    }
    if event_type == "dispatched" {
        required.push("agent_id");
    }
    if TERMINAL.contains(&event_type) {
        required.push("outcome");
    }
    let object = event
        .as_object()
        .ok_or_else(|| error("events_invalid", "Event must be an object"))?;
    let keys: HashSet<&str> = object.iter().map(|(k, _)| k.as_str()).collect();
    let required_set: HashSet<&str> = required.iter().copied().collect();
    let mut allowed_set = required_set.clone();
    allowed_set.extend(OPTIONAL);
    allowed_set.insert(EVIDENCE);
    if !required_set.is_subset(&keys) || !keys.is_subset(&allowed_set) {
        return Err(error("events_invalid", "Invalid event fields"));
    }
    if event.get("schema_version").and_then(Value::as_i64) != Some(1) {
        return Err(error("events_invalid", "Unsupported event schema"));
    }
    if text(event.get("run_id")) != Some(run_id) {
        return Err(error("events_invalid", "Event run identity mismatch"));
    }
    for name in ["event_id", "invocation_id", "run_id"] {
        let value = text(event.get(name))
            .ok_or_else(|| error("events_invalid", format!("Invalid {name}")))?;
        if !is_identifier(value) {
            return Err(error("events_invalid", format!("Invalid {name}")));
        }
    }
    time_util::parse(
        text(event.get("occurred_at"))
            .ok_or_else(|| error("events_invalid", "Invalid timestamp"))?,
    )
    .map_err(|e| error("events_invalid", e.message))?;
    if event_type == "dispatch_requested" {
        for name in ["role", "task_id", "reason", "expected_outcome"] {
            if text(event.get(name)).is_none() {
                return Err(error("events_invalid", format!("Invalid {name}")));
            }
        }
        if event.get("attempt").and_then(Value::as_u64).unwrap_or(0) == 0 {
            return Err(error("events_invalid", "Invalid attempt"));
        }
        if !event
            .get("input_snapshot")
            .and_then(Value::as_str)
            .is_some_and(is_hash)
        {
            return Err(error("events_invalid", "Invalid input snapshot"));
        }
    }
    if event_type == "dispatched" && text(event.get("agent_id")).is_none() {
        return Err(error("events_invalid", "Invalid observed agent identity"));
    }
    if TERMINAL.contains(&event_type) && text(event.get("outcome")).is_none() {
        return Err(error("events_invalid", "Invalid outcome"));
    }
    if let Some(evidence) = event.get("evidence") {
        let items = evidence
            .as_array()
            .ok_or_else(|| error("events_invalid", "Evidence must be a list"))?;
        if !items.iter().all(|item| text(Some(item)).is_some()) {
            return Err(error(
                "events_invalid",
                "Evidence must be a list of locators",
            ));
        }
    }
    for name in [
        "model_requested",
        "effort_requested",
        "model_observed",
        "effort_observed",
    ] {
        if let Some(value) = event.get(name)
            && !matches!(value, Value::Null)
            && text(Some(value)).is_none()
        {
            return Err(error("events_invalid", format!("Invalid {name}")));
        }
    }
    if let Some(value) = event.get("parent_invocation_id")
        && !matches!(value, Value::Null)
        && !value.as_str().is_some_and(is_identifier)
    {
        return Err(error("events_invalid", "Invalid parent invocation"));
    }
    if let Some(value) = event.get("output_snapshot")
        && !matches!(value, Value::Null)
        && !value.as_str().is_some_and(is_hash)
    {
        return Err(error("events_invalid", "Invalid output snapshot"));
    }
    if let Some(usage) = event.get("usage")
        && !matches!(usage, Value::Null)
    {
        let object = usage
            .as_object()
            .ok_or_else(|| error("events_invalid", "Invalid usage fields"))?;
        for (key, value) in object {
            if !["input_tokens", "output_tokens", "cost_usd"].contains(&key.as_str()) {
                return Err(error("events_invalid", "Invalid usage fields"));
            }
            if matches!(value, Value::Null) {
                continue;
            }
            if key == "cost_usd" {
                if !value.as_f64().is_some_and(|v| v >= 0.0) {
                    return Err(error("events_invalid", "Invalid usage value"));
                }
            } else if value.as_u64().is_none() {
                return Err(error("events_invalid", "Token counts must be integers"));
            }
        }
    }
    Ok(())
}

pub(crate) fn validate_history(
    events: &[Value],
    run_id: &str,
) -> Result<HashMap<String, Vec<Value>>> {
    let mut ids = HashSet::new();
    let mut invocations: HashMap<String, Vec<Value>> = HashMap::new();
    let mut attempts: HashMap<String, u64> = HashMap::new();
    for event in events {
        validate_shape(event, run_id)?;
        let event_id = text(event.get("event_id")).unwrap().to_owned();
        if !ids.insert(event_id.clone()) {
            return Err(error("events_invalid", "Duplicate event ID in history"));
        }
        let invocation = text(event.get("invocation_id")).unwrap().to_owned();
        let kind = text(event.get("event_type")).unwrap().to_owned();
        if let Some(series) = invocations.get(&invocation) {
            let last = series.last().unwrap();
            let last_kind = text(last.get("event_type")).unwrap();
            if !allowed(last_kind).contains(&kind.as_str()) {
                return Err(error("events_invalid", "Invalid invocation transition"));
            }
            let previous = time_util::parse(text(last.get("occurred_at")).unwrap())?;
            let current = time_util::parse(text(event.get("occurred_at")).unwrap())?;
            if current < previous {
                return Err(error(
                    "events_invalid",
                    "Invocation timestamps must not go backwards",
                ));
            }
        } else {
            if kind != "dispatch_requested" {
                return Err(error(
                    "events_invalid",
                    "Invocation must begin with dispatch_requested",
                ));
            }
            let task = text(event.get("task_id")).unwrap().to_owned();
            let attempt = event.get("attempt").and_then(Value::as_u64).unwrap();
            let expected = attempts.get(&task).copied().unwrap_or(0) + 1;
            if attempt != expected {
                return Err(error(
                    "events_invalid",
                    "Task attempts must increment from one for each new invocation",
                ));
            }
            attempts.insert(task, attempt);
        }
        invocations
            .entry(invocation)
            .or_default()
            .push(event.clone());
    }
    Ok(invocations)
}

fn run_target(project: &Path, run_id: &str, require_branch: bool) -> Result<PathBuf> {
    let root = project_root(project)?;
    let target = record_path(&root, run_id)?;
    let record = read_record(&target)?;
    validate(&record, None)?;
    let repository = record.get("repository").unwrap();
    if !crate::run_state::same_project_root(text(repository.get("root")), &root) {
        return Err(error(
            "invalid_content",
            "Record project/run identity mismatch",
        ));
    }
    if require_branch {
        let branch_name = branch(&root)?;
        if text(repository.get("branch")) != Some(branch_name.as_str()) {
            return Err(error(
                "invalid_content",
                "Branch changed; reconcile execution identity",
            ));
        }
    }
    Ok(target)
}

fn read_events(path: &Path, run_id: &str) -> Result<Vec<Value>> {
    let metadata = match fs::symlink_metadata(path) {
        Ok(metadata) => metadata,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(e) => return Err(error("io_error", format!("{}: {e}", path.display()))),
    };
    if !metadata.is_file()
        || !crate::platform::single_link_path(path, &metadata)
            .map_err(|e| error("invalid_content", e.0))?
        || metadata.file_type().is_symlink()
    {
        return Err(error(
            "invalid_content",
            "Refusing symlink, hard-linked or non-regular event file",
        ));
    }
    let mut file = fs::OpenOptions::new()
        .read(true)
        .nofollow()
        .open(path)
        .map_err(|e| error("io_error", format!("{}: {e}", path.display())))?;
    let opened = file
        .metadata()
        .map_err(|e| error("io_error", format!("{}: {e}", path.display())))?;
    if !opened.is_file()
        || !crate::platform::single_link_file(&file).map_err(|e| error("invalid_content", e.0))?
        || !crate::platform::same_file(&opened, &metadata)
    {
        return Err(error(
            "invalid_content",
            "Event file changed during inspection",
        ));
    }
    let mut bytes = Vec::new();
    file.read_to_end(&mut bytes)
        .map_err(|e| error("io_error", format!("{}: {e}", path.display())))?;
    if !bytes.is_empty() && !bytes.ends_with(b"\n") {
        return Err(error(
            "events_truncated",
            "Truncated event history; preserve and reconcile",
        ));
    }
    let mut events = Vec::new();
    let lines: Vec<&[u8]> = bytes.split(|b| *b == b'\n').collect();
    for (index, line) in lines.iter().enumerate() {
        if line.is_empty() {
            if index + 1 == lines.len() {
                continue;
            }
            return Err(error("events_invalid", "Empty event history line"));
        }
        let event = strict_json::parse(line).map_err(|e| error("events_invalid", e.0))?;
        events.push(event);
    }
    validate_history(&events, run_id)?;
    Ok(events)
}

pub fn append(project: &Path, run_id: &str, event: Value) -> Result<serde_json::Value> {
    let target = run_target(project, run_id, true)?;
    let path = target.parent().unwrap().join("events.jsonl");
    let _lock = Lock::acquire(&target)?;
    run_target(project, run_id, true)?;
    let events = read_events(&path, run_id)?;
    validate_shape(&event, run_id)?;
    let existing = events
        .iter()
        .find(|e| text(e.get("event_id")) == text(event.get("event_id")));
    if let Some(existing) = existing {
        if existing == &event {
            return Ok(json!({"status": "unchanged", "event_id": text(event.get("event_id"))}));
        }
        return Err(error("events_conflict", "Conflicting duplicate event ID"));
    }
    let mut next = events.clone();
    next.push(event.clone());
    validate_history(&next, run_id)?;
    let payload = event.compact_sorted();
    let mut file = fs::OpenOptions::new()
        .append(true)
        .create(true)
        .private()
        .nofollow()
        .open(&path)
        .map_err(|e| error("io_error", format!("{}: {e}", path.display())))?;
    let opened = file
        .metadata()
        .map_err(|e| error("io_error", format!("{}: {e}", path.display())))?;
    if !opened.is_file()
        || !crate::platform::single_link_file(&file).map_err(|e| error("invalid_content", e.0))?
    {
        return Err(error("invalid_content", "Refusing non-regular event file"));
    }
    file.write_all(payload.as_bytes())
        .and_then(|_| file.write_all(b"\n"))
        .and_then(|_| file.sync_all())
        .map_err(|e| error("io_error", format!("{}: {e}", path.display())))?;
    Ok(json!({"status": "appended", "event_id": text(event.get("event_id"))}))
}

pub fn summary(project: &Path, run_id: &str) -> Result<serde_json::Value> {
    let target = run_target(project, run_id, false)?;
    let events = read_events(&target.parent().unwrap().join("events.jsonl"), run_id)?;
    let invocations = validate_history(&events, run_id)?;
    let mut order: Vec<String> = Vec::new();
    let mut seen = HashSet::new();
    for event in &events {
        if let Some(id) = text(event.get("invocation_id"))
            && seen.insert(id.to_owned())
        {
            order.push(id.to_owned());
        }
    }
    let mut roles: BTreeMap<String, u64> = BTreeMap::new();
    let mut outcomes: BTreeMap<String, u64> = BTreeMap::new();
    let mut items = Vec::new();
    for invocation in &order {
        let series = invocations.get(invocation).unwrap();
        let request = &series[0];
        let last = series.last().unwrap();
        let role = text(request.get("role")).unwrap_or("");
        *roles.entry(role.to_owned()).or_default() += 1;
        let status = text(last.get("event_type")).unwrap_or("");
        *outcomes.entry(status.to_owned()).or_default() += 1;
        let dispatched = series
            .iter()
            .find(|e| text(e.get("event_type")) == Some("dispatched"));
        let terminal = series.iter().find(|e| {
            matches!(
                text(e.get("event_type")),
                Some("completed" | "failed" | "cancelled" | "interrupted")
            )
        });
        let duration = match (dispatched, terminal) {
            (Some(a), Some(b)) => {
                let start = time_util::parse(text(a.get("occurred_at")).unwrap())?;
                let end = time_util::parse(text(b.get("occurred_at")).unwrap())?;
                Some(
                    (end.seconds - start.seconds) as f64
                        + (end.nanos as f64 - start.nanos as f64) / 1_000_000_000.0,
                )
            }
            _ => None,
        };
        let usage_records: Vec<&Value> = series
            .iter()
            .filter_map(|e| e.get("usage"))
            .filter(|u| !matches!(u, Value::Null))
            .collect();
        let usage = if usage_records.is_empty() {
            None
        } else {
            let mut usage = serde_json::Map::new();
            for key in ["cost_usd", "input_tokens", "output_tokens"] {
                let value = usage_records
                    .iter()
                    .rev()
                    .find_map(|u| u.get(key).filter(|v| !matches!(v, Value::Null)))
                    .map(|v| {
                        if let Some(n) = v.as_u64() {
                            json!(n)
                        } else if let Some(f) = v.as_f64() {
                            json!(f)
                        } else {
                            serde_json::Value::Null
                        }
                    })
                    .unwrap_or(serde_json::Value::Null);
                usage.insert(key.to_owned(), value);
            }
            Some(serde_json::Value::Object(usage))
        };
        let observed_model = series
            .iter()
            .rev()
            .find_map(|e| e.get("model_observed").and_then(Value::as_str));
        let observed_effort = series
            .iter()
            .rev()
            .find_map(|e| e.get("effort_observed").and_then(Value::as_str));
        items.push(json!({
            "invocation_id": invocation,
            "task_id": text(request.get("task_id")),
            "role": role,
            "attempt": request.get("attempt").and_then(Value::as_u64),
            "status": status,
            "open": matches!(status, "dispatch_requested" | "dispatched"),
            "agent_id": dispatched.and_then(|e| text(e.get("agent_id"))),
            "model_requested": request.get("model_requested").and_then(Value::as_str),
            "effort_requested": request.get("effort_requested").and_then(Value::as_str),
            "model_observed": observed_model,
            "effort_observed": observed_effort,
            "duration_seconds": duration,
            "usage": usage,
        }));
    }
    let open_count = items
        .iter()
        .filter(|item| item.get("open").and_then(serde_json::Value::as_bool) == Some(true))
        .count();
    let retry_count = items
        .iter()
        .filter(|item| {
            item.get("attempt")
                .and_then(serde_json::Value::as_u64)
                .unwrap_or(1)
                > 1
        })
        .count();
    Ok(json!({
        "run_id": run_id,
        "invocation_count": items.len(),
        "roles": roles,
        "outcomes": outcomes,
        "open_count": open_count,
        "retry_count": retry_count,
        "project_wall_time_seconds": serde_json::Value::Null,
        "invocations": items,
    }))
}

fn envelope(command: &str, data: serde_json::Value) -> serde_json::Value {
    json!({"schema_version": 1, "command": command, "data": data})
}

fn fail(command: &str, json: bool, error: Error) -> i32 {
    if json {
        eprintln!(
            "{}",
            json!({"schema_version": 1, "command": command, "error": {"code": error.code, "message": error.message}})
        );
    } else {
        eprintln!("{}: {}", error.code, error.message);
    }
    if error.code == "usage_error" { 2 } else { 1 }
}

fn human_counts(value: Option<&serde_json::Value>) -> String {
    value
        .and_then(serde_json::Value::as_object)
        .map(|items| {
            let mut pairs: Vec<String> = items
                .iter()
                .map(|(key, count)| {
                    format!(
                        "{key}={}",
                        count
                            .as_u64()
                            .map(|number| number.to_string())
                            .unwrap_or_else(|| "unknown".to_owned())
                    )
                })
                .collect();
            pairs.sort();
            pairs.join(", ")
        })
        .filter(|joined| !joined.is_empty())
        .unwrap_or_else(|| "none".to_owned())
}

fn human_text(value: Option<&serde_json::Value>) -> Option<&str> {
    value.and_then(serde_json::Value::as_str)
}

fn print_human(command: &str, data: &serde_json::Value) {
    match command {
        "events append" => {
            let id = human_text(data.get("event_id")).unwrap_or("unknown");
            match human_text(data.get("status")) {
                Some("appended") => println!("Event {id} appended."),
                Some("unchanged") => println!("Event {id} already present; no change."),
                Some(status) => println!("Event {id}: {status}."),
                None => println!("Event {id} recorded."),
            }
        }
        "events summary" => {
            println!(
                "Run {}: {} invocation(s), {} open, {} retried",
                human_text(data.get("run_id")).unwrap_or("unknown"),
                data.get("invocation_count")
                    .and_then(serde_json::Value::as_u64)
                    .unwrap_or(0),
                data.get("open_count")
                    .and_then(serde_json::Value::as_u64)
                    .unwrap_or(0),
                data.get("retry_count")
                    .and_then(serde_json::Value::as_u64)
                    .unwrap_or(0)
            );
            println!("Roles: {}", human_counts(data.get("roles")));
            println!("Outcomes: {}", human_counts(data.get("outcomes")));
            if let Some(items) = data
                .get("invocations")
                .and_then(serde_json::Value::as_array)
            {
                for item in items {
                    let open =
                        if item.get("open").and_then(serde_json::Value::as_bool) == Some(true) {
                            " (open)"
                        } else {
                            ""
                        };
                    println!(
                        "  {}: {} {} attempt {}{}",
                        human_text(item.get("invocation_id")).unwrap_or("unknown"),
                        human_text(item.get("role")).unwrap_or("unknown"),
                        human_text(item.get("status")).unwrap_or("unknown"),
                        item.get("attempt")
                            .and_then(serde_json::Value::as_u64)
                            .unwrap_or(0),
                        open
                    );
                }
            }
        }
        _ => println!("{command} completed."),
    }
}

pub fn cli(args: &[String]) -> i32 {
    if crate::factory::help_requested(args) {
        println!(
            "usage: pro5 events append --run-id <id> --input <event.json> [--project <git-root>] [--json]"
        );
        println!("       pro5 events summary --run-id <id> [--project <git-root>] [--json]");
        return 0;
    }
    let json_requested = crate::factory::json_requested(args);
    let command = args.first().map(String::as_str).unwrap_or("");
    if !["append", "summary"].contains(&command) {
        let message = if command.is_empty() || command.starts_with('-') {
            "missing command"
        } else {
            "unknown command"
        };
        return fail("events", json_requested, error("usage_error", message));
    }
    let full = format!("events {command}");
    let mut project = match std::env::current_dir() {
        Ok(project) => project,
        Err(e) => return fail(&full, json_requested, error("io_error", e.to_string())),
    };
    let mut run_id = None;
    let mut input = None;
    let mut json = json_requested;
    let mut index = 1;
    while index < args.len() {
        match args[index].as_str() {
            "--project" => {
                index += 1;
                match args.get(index).filter(|value| !value.starts_with("--")) {
                    Some(value) => project = PathBuf::from(value),
                    None => {
                        return fail(
                            &full,
                            json_requested,
                            error("usage_error", "--project requires a value"),
                        );
                    }
                }
            }
            "--run-id" => {
                index += 1;
                match args.get(index).filter(|value| !value.starts_with("--")) {
                    Some(value) => run_id = Some(value.clone()),
                    None => {
                        return fail(
                            &full,
                            json_requested,
                            error("usage_error", "--run-id requires a value"),
                        );
                    }
                }
            }
            "--input" => {
                index += 1;
                match args.get(index).filter(|value| !value.starts_with("--")) {
                    Some(value) => input = Some(PathBuf::from(value)),
                    None => {
                        return fail(
                            &full,
                            json_requested,
                            error("usage_error", "--input requires a value"),
                        );
                    }
                }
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
    let result = match command {
        "append" => {
            let Some(input) = input else {
                return fail(
                    &full,
                    json_requested,
                    error("usage_error", "--input required"),
                );
            };
            let bytes = match fs::read(&input) {
                Ok(bytes) => bytes,
                Err(e) => return fail(&full, json, error("io_error", e.to_string())),
            };
            let event = match strict_json::parse(&bytes) {
                Ok(event) => event,
                Err(e) => return fail(&full, json, error("invalid_content", e.0)),
            };
            append(&project, &run_id, event)
        }
        "summary" => {
            if input.is_some() {
                return fail(
                    &full,
                    json_requested,
                    error("usage_error", "--input is only for append"),
                );
            }
            summary(&project, &run_id)
        }
        _ => unreachable!(),
    };
    match result {
        Ok(data) => {
            if json {
                println!("{}", envelope(&full, data));
            } else {
                print_human(&full, &data);
            }
            0
        }
        Err(error) => fail(&full, json, error),
    }
}
