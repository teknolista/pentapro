//! Delivery receipt closeout classification and validation (factory helper parity).

use crate::events;
use crate::run_state::{self, error};
use crate::strict_json::{self, Value};
use serde_json::json;
use std::path::{Path, PathBuf};

fn git_bytes(repo: &Path, args: &[&str]) -> std::result::Result<Vec<u8>, String> {
    run_state::git(repo, args).map_err(|e| e.message)
}

fn revision(repo: &Path, value: &str) -> std::result::Result<String, String> {
    let resolved = if value == "HEAD" {
        String::from_utf8(git_bytes(repo, &["rev-parse", "--verify", "HEAD"])?)
            .map_err(|_| "HEAD is not UTF-8".to_owned())?
            .trim()
            .to_owned()
    } else {
        value.to_owned()
    };
    if !matches!(resolved.len(), 40 | 64)
        || !resolved
            .bytes()
            .all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase())
    {
        return Err("Expected a complete commit SHA".into());
    }
    let spec = format!("{resolved}^{{commit}}");
    git_bytes(repo, &["cat-file", "-e", &spec])
        .map_err(|_| format!("Commit does not exist: {resolved}"))?;
    Ok(resolved)
}

fn record_name(path: &str) -> Option<(String, String)> {
    let rest = path.strip_prefix("docs/agents/runs/")?;
    let mut parts = rest.split('/');
    let run_id = parts.next()?;
    let file = parts.next()?;
    if parts.next().is_some() || !matches!(file, "run.json" | "events.jsonl") {
        return None;
    }
    if run_id.is_empty()
        || !run_id.split('-').all(|p| {
            !p.is_empty()
                && p.bytes()
                    .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit())
        })
    {
        return None;
    }
    Some((run_id.to_owned(), file.to_owned()))
}

fn full(reason: &str) -> Value {
    Value::object([
        ("mode", Value::string("full")),
        ("reason", Value::string(reason)),
        ("paths", Value::Array(vec![])),
    ])
}

fn event_rows(data: &[u8]) -> std::result::Result<Vec<Value>, String> {
    if data.is_empty() {
        return Ok(Vec::new());
    }
    if !data.ends_with(b"\n") {
        return Err("Truncated event history".into());
    }
    let mut rows = Vec::new();
    for line in data[..data.len() - 1].split(|b| *b == b'\n') {
        if line.is_empty() {
            return Err("Blank event history row".into());
        }
        rows.push(strict_json::parse(line).map_err(|e| e.0)?);
    }
    Ok(rows)
}

fn validated_events(data: &[u8], run_id: &str) -> std::result::Result<(Vec<Value>, bool), String> {
    let events_out = event_rows(data)?;
    let invocations = events::validate_history(&events_out, run_id).map_err(|e| e.message)?;
    for series in invocations.values() {
        let last = series.last().ok_or("Empty invocation")?;
        if matches!(
            last.get("event_type").and_then(Value::as_str),
            Some("dispatch_requested" | "dispatched")
        ) {
            return Err("Unfinished invocation in closeout".into());
        }
    }
    let shipper = invocations.values().any(|series| {
        let first = &series[0];
        let last = series.last().unwrap();
        matches!(
            first.get("role").and_then(Value::as_str),
            Some("factory_shipper" | "factory-shipper")
        ) && matches!(
            last.get("event_type").and_then(Value::as_str),
            Some("completed" | "result_accepted")
        )
    });
    Ok((events_out, shipper))
}

fn event_list(data: &[u8], run_id: &str) -> std::result::Result<Vec<Value>, String> {
    let (events_out, shipper) = validated_events(data, run_id)?;
    if !shipper {
        return Err("Missing finished primary shipper invocation".into());
    }
    Ok(events_out)
}

fn target_blob(
    repo: &Path,
    run_id: &str,
    filename: &str,
    target: Option<&str>,
    staged: bool,
) -> std::result::Result<Option<Vec<u8>>, String> {
    let path = format!("docs/agents/runs/{run_id}/{filename}");
    let listed = if staged {
        git_bytes(repo, &["ls-files", "--stage", "--", &path])?
    } else {
        let target = target.ok_or("Missing comparison target".to_owned())?;
        git_bytes(repo, &["ls-tree", target, "--", &path])?
    };
    if listed.is_empty() {
        return Ok(None);
    }
    let object = if staged {
        format!(":{path}")
    } else {
        format!(
            "{}:{path}",
            target.ok_or("Missing comparison target".to_owned())?
        )
    };
    git_bytes(repo, &["show", &object]).map(Some)
}

enum ReceiptLaneState {
    Receipts,
    DirectDelivery,
    Invalid,
}

fn receipt_lane_state(
    repo: &Path,
    run_id: &str,
    target: Option<&str>,
    staged: bool,
) -> ReceiptLaneState {
    let record_data = match target_blob(repo, run_id, "run.json", target, staged) {
        Ok(Some(data)) => data,
        _ => return ReceiptLaneState::Invalid,
    };
    let Ok(record) = strict_json::parse(&record_data) else {
        return ReceiptLaneState::Invalid;
    };
    if run_state::validate(&record, None).is_err() {
        return ReceiptLaneState::Invalid;
    }
    let events_data = match target_blob(repo, run_id, "events.jsonl", target, staged) {
        Ok(Some(data)) => data,
        Ok(None) => return ReceiptLaneState::DirectDelivery,
        Err(_) => return ReceiptLaneState::Invalid,
    };
    match validated_events(&events_data, run_id) {
        Ok((_, true)) => ReceiptLaneState::Receipts,
        Ok((_, false)) => ReceiptLaneState::DirectDelivery,
        Err(_) => ReceiptLaneState::Invalid,
    }
}

fn check(repo: &Path, base_arg: &str, head_arg: &str, staged: bool, validate: bool) -> Value {
    let classify =
        || -> std::result::Result<(String, Vec<String>, String, Option<String>), String> {
            let base =
                revision(repo, base_arg).map_err(|reason| format!("{reason}; run full checks"))?;
            let target = if staged {
                None
            } else {
                Some(
                    revision(repo, head_arg)
                        .map_err(|reason| format!("{reason}; run full checks"))?,
                )
            };
            let mut args = vec!["diff"];
            if staged {
                args.push("--cached");
            }
            args.extend(["--raw", "-z", "--no-renames", &base]);
            if let Some(target) = &target {
                args.push(target);
            }
            args.push("--");
            let raw = git_bytes(repo, &args)
                .map_err(|_| "Unknown comparison history; run full checks".to_owned())?;
            let rows: Vec<&[u8]> = raw
                .split(|b| *b == 0)
                .filter(|part| !part.is_empty())
                .collect();
            if rows.is_empty() || !rows.len().is_multiple_of(2) {
                return Err("Empty or unrecognized comparison; run full checks".into());
            }
            let mut paths = Vec::new();
            let mut run_ids = std::collections::BTreeSet::new();
            for chunk in rows.chunks(2) {
                let meta = String::from_utf8_lossy(chunk[0]);
                let name = String::from_utf8_lossy(chunk[1]).into_owned();
                let fields: Vec<&str> = meta.split_whitespace().collect();
                let matched = if fields.len() == 5
                    && fields[0] == ":100644"
                    && fields[1] == "100644"
                    && fields[4] == "M"
                {
                    record_name(&name)
                } else {
                    None
                };
                let Some((run_id, _)) = matched else {
                    return Err(
                    "Changes include source, unknown records, additions, removals or mode changes"
                        .into(),
                );
                };
                paths.push(name);
                run_ids.insert(run_id);
            }
            if run_ids.len() != 1 {
                return Err("Closeout must concern exactly one run".into());
            }
            Ok((run_ids.into_iter().next().unwrap(), paths, base, target))
        };
    let (run_id, paths, resolved_base, target) = match classify() {
        Ok(value) => value,
        Err(reason) => return full(&reason),
    };
    if matches!(
        receipt_lane_state(repo, &run_id, target.as_deref(), staged),
        ReceiptLaneState::DirectDelivery
    ) {
        return full(
            "Records-only change has no finished primary factory-shipper invocation; run full checks",
        );
    }
    let base_arg = resolved_base.as_str();
    let mut result = Value::object([
        ("mode", Value::string("receipts")),
        (
            "reason",
            Value::string("Only existing regular records of one run changed"),
        ),
        ("run_id", Value::string(run_id.clone())),
        (
            "paths",
            Value::Array(paths.iter().map(|p| Value::string(p.as_str())).collect()),
        ),
        ("base", Value::string(resolved_base.as_str())),
    ]);
    if !validate {
        return result;
    }
    let validate_inner = || -> std::result::Result<(), String> {
        let base = revision(repo, base_arg)?;
        let target = if staged {
            None
        } else {
            Some(revision(repo, head_arg)?)
        };
        let directory = format!("docs/agents/runs/{run_id}");
        for filename in ["run.json", "events.jsonl"] {
            let path = format!("{directory}/{filename}");
            let base_entry = git_bytes(repo, &["ls-tree", base.as_str(), "--", &path])
                .map_err(|_| "Required record blob or whitespace validation failed".to_owned())?;
            if !base_entry.starts_with(b"100644 ") {
                return Err("Expected both regular tracked record files".into());
            }
            let current_entry = if staged {
                git_bytes(repo, &["ls-files", "--stage", "--", &path]).map_err(|_| {
                    "Required record blob or whitespace validation failed".to_owned()
                })?
            } else {
                git_bytes(repo, &["ls-tree", target.as_deref().unwrap(), "--", &path]).map_err(
                    |_| "Required record blob or whitespace validation failed".to_owned(),
                )?
            };
            if !current_entry.starts_with(b"100644 ") {
                return Err("Expected both regular tracked record files".into());
            }
        }
        let read_blob = |path: &str, previous: bool| -> std::result::Result<Vec<u8>, String> {
            let result = if previous {
                git_bytes(repo, &["show", &format!("{base}:{path}")])
            } else if staged {
                git_bytes(repo, &["show", &format!(":{path}")])
            } else {
                git_bytes(
                    repo,
                    &["show", &format!("{}:{path}", target.as_deref().unwrap())],
                )
            };
            result.map_err(|_| "Required record blob or whitespace validation failed".to_owned())
        };
        let old = strict_json::parse(&read_blob(&format!("{directory}/run.json"), true)?)
            .map_err(|e| e.0)?;
        let current = strict_json::parse(&read_blob(&format!("{directory}/run.json"), false)?)
            .map_err(|e| e.0)?;
        run_state::validate(&old, None).map_err(|e| e.message)?;
        run_state::validate(&current, None).map_err(|e| e.message)?;
        if current.get("run_id").and_then(Value::as_str) != Some(run_id.as_str())
            || old.get("run_id").and_then(Value::as_str) != Some(run_id.as_str())
        {
            return Err("Run identity changed".into());
        }
        for field in [
            "repository",
            "objective",
            "orchestrator",
            "contracts",
            "gates",
        ] {
            if current.get(field) != old.get(field) {
                return Err(format!("Closeout changed governing {field}"));
            }
        }
        let old_snap = old
            .get("snapshot")
            .and_then(Value::as_object)
            .ok_or("Invalid snapshot")?;
        let cur_snap = current
            .get("snapshot")
            .and_then(Value::as_object)
            .ok_or("Invalid snapshot")?;
        let get = |obj: &[(String, Value)], key: &str| {
            obj.iter().find(|(k, _)| k == key).map(|(_, v)| v.clone())
        };
        if get(old_snap, "fingerprint") != get(cur_snap, "fingerprint") {
            return Err("Source fingerprint changed".into());
        }
        if get(cur_snap, "head").and_then(|v| v.as_str().map(str::to_owned)) != Some(base.clone()) {
            return Err("Receipt does not identify the published primary commit".into());
        }
        let old_ver = old
            .get("record_version")
            .and_then(Value::as_u64)
            .ok_or("Invalid record version")?;
        let cur_ver = current
            .get("record_version")
            .and_then(Value::as_u64)
            .ok_or("Invalid record version")?;
        if cur_ver < old_ver {
            return Err("Record version regressed".into());
        }
        if current != old && cur_ver <= old_ver {
            return Err("Changed run requires a new checkpoint version".into());
        }
        let gates = current
            .get("gates")
            .and_then(Value::as_array)
            .ok_or("Invalid gates")?;
        if gates.is_empty() {
            return Err("Closeout needs recorded source gates".into());
        }
        let old_ops = old
            .get("operations")
            .and_then(Value::as_array)
            .map(|v| v.to_vec())
            .unwrap_or_default();
        let cur_ops = current
            .get("operations")
            .and_then(Value::as_array)
            .map(|v| v.to_vec())
            .unwrap_or_default();
        for op in &old_ops {
            if op.get("status").and_then(Value::as_str) == Some("confirmed")
                && !cur_ops.contains(op)
            {
                return Err("Confirmed operation history was removed or changed".into());
            }
        }
        let old_hist = old
            .get("history")
            .and_then(Value::as_array)
            .map(|v| v.to_vec())
            .unwrap_or_default();
        let cur_hist = current
            .get("history")
            .and_then(Value::as_array)
            .map(|v| v.to_vec())
            .unwrap_or_default();
        if cur_hist.len() < old_hist.len() || cur_hist[..old_hist.len()] != old_hist {
            return Err("Checkpoint history was rewritten".into());
        }
        for gate in gates {
            if gate.get("required").and_then(Value::as_bool) == Some(true)
                && gate.get("status").and_then(Value::as_str) != Some("passed")
            {
                return Err("Required gate incomplete".into());
            }
        }
        for kind in ["commit", "push"] {
            let ok = cur_ops.iter().any(|op| {
                op.get("kind").and_then(Value::as_str) == Some(kind)
                    && op.get("status").and_then(Value::as_str) == Some("confirmed")
                    && op.get("expected_revision").and_then(Value::as_str) == Some(base.as_str())
            });
            if !ok {
                return Err("Primary commit and push must be confirmed".into());
            }
        }
        let previous = read_blob(&format!("{directory}/events.jsonl"), true)?;
        let latest = read_blob(&format!("{directory}/events.jsonl"), false)?;
        if !latest.starts_with(&previous) {
            return Err("Event history was rewritten".into());
        }
        if !previous.is_empty() && !previous.ends_with(b"\n") {
            return Err("Truncated previous event history".into());
        }
        let previous_events = event_rows(&previous).map_err(|reason| {
            if reason == "Truncated event history" {
                "Truncated previous event history".to_owned()
            } else {
                reason
            }
        })?;
        events::validate_history(&previous_events, &run_id).map_err(|e| e.message)?;
        event_list(&latest, &run_id)?;
        let mut args = vec!["diff", "--check"];
        if staged {
            args.extend(["--cached", base.as_str()]);
        } else {
            args.extend([base.as_str(), target.as_deref().unwrap()]);
        }
        args.push("--");
        git_bytes(repo, &args)
            .map_err(|_| "Required record blob or whitespace validation failed".to_owned())?;
        Ok(())
    };
    if let Err(message) = validate_inner() {
        return Value::object([
            ("mode", Value::string("invalid")),
            ("reason", Value::string(message)),
            ("paths", Value::Array(vec![])),
        ]);
    }
    if let Value::Object(items) = &mut result {
        items.push(("validated".into(), Value::Bool(true)));
    }
    result
}

fn fail(json_mode: bool, message: &str) -> i32 {
    if json_mode {
        eprintln!(
            "{}",
            json!({"schema_version": 1, "command": "delivery receipt", "error": {"code": "invalid_content", "message": message}})
        );
    } else {
        eprintln!("receipt validation: {message}");
    }
    2
}

fn usage_fail(json_mode: bool, message: &str) -> i32 {
    if json_mode {
        eprintln!(
            "{}",
            json!({"schema_version": 1, "command": "delivery receipt", "error": {"code": "usage_error", "message": message}})
        );
    } else {
        eprintln!("usage_error: {message}");
    }
    2
}

pub fn cli(args: &[String]) -> i32 {
    if crate::factory::help_requested(args) {
        println!(
            "usage: pro5 delivery receipt --base <sha> [--head <sha|HEAD>] [--staged] [--validate] [--github-output] [--project <git-root>] [--json]"
        );
        println!(
            "Classifies and optionally validates receipt-only closeouts; --validate exits 2 unless the comparison is a valid receipt closeout."
        );
        return 0;
    }
    let json_requested = crate::factory::json_requested(args);
    let mut project = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
    let mut base: Option<String> = None;
    let mut head = "HEAD".to_owned();
    let mut staged = false;
    let mut validate = false;
    let mut github_output = false;
    let json_mode = json_requested;
    let mut index = 0;
    while index < args.len() {
        match args[index].as_str() {
            "--project" => {
                index += 1;
                let Some(value) = args.get(index).filter(|value| !value.starts_with("--")) else {
                    return usage_fail(json_requested, "--project requires a value");
                };
                project = PathBuf::from(value);
            }
            "--base" => {
                index += 1;
                let Some(value) = args.get(index).filter(|value| !value.starts_with("--")) else {
                    return usage_fail(json_requested, "--base requires a value");
                };
                base = Some(value.clone());
            }
            "--head" => {
                index += 1;
                let Some(value) = args.get(index).filter(|value| !value.starts_with("--")) else {
                    return usage_fail(json_requested, "--head requires a value");
                };
                head = value.clone();
            }
            "--staged" => staged = true,
            "--validate" => validate = true,
            "--github-output" => github_output = true,
            "--json" => {}
            other => {
                return usage_fail(json_requested, &format!("unexpected argument: {other}"));
            }
        }
        index += 1;
    }
    let Some(base) = base else {
        return usage_fail(json_requested, "--base required");
    };
    let repo = match run_state::project_root(&project) {
        Ok(root) => root,
        Err(e) => {
            let _ = error("project_not_found", e.message.clone());
            return fail(json_mode, &e.message);
        }
    };
    let result = check(&repo, &base, &head, staged, validate);
    let mode = result.get("mode").and_then(Value::as_str).unwrap_or("full");
    if validate
        && (mode != "receipts" || result.get("validated").and_then(Value::as_bool) != Some(true))
    {
        let reason = result
            .get("reason")
            .and_then(Value::as_str)
            .unwrap_or("receipt validation failed");
        return fail(json_mode, reason);
    }
    if github_output {
        println!("receipts_only={}", mode == "receipts");
        return 0;
    }
    let serde_value = serde_json::from_str(&result.compact()).unwrap_or(serde_json::Value::Null);
    if json_mode {
        println!(
            "{}",
            json!({"schema_version": 1, "command": "delivery receipt", "data": serde_value})
        );
    } else {
        println!("mode: {mode}");
        if let Some(reason) = result.get("reason").and_then(Value::as_str) {
            println!("reason: {reason}");
        }
        if let Some(run_id) = result.get("run_id").and_then(Value::as_str) {
            println!("run_id: {run_id}");
        }
        if let Some(paths) = result.get("paths").and_then(Value::as_array) {
            for path in paths {
                if let Some(path) = path.as_str() {
                    println!("path: {path}");
                }
            }
        }
        if result.get("validated").and_then(Value::as_bool) == Some(true) {
            println!("validated: true");
        }
    }
    0
}
