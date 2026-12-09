//! I8 lessons record checking and PDSA candidate validation.
//!
//! Both commands are read-only. The Engine validates structure, PDSA attempt
//! bounds, unknown-cause honesty and canonical duplicates; adoption and English
//! prose remain orchestrator actions.

use crate::closeout;
use crate::factory::{self, Opts};
use crate::run_state::{Result, error, is_identifier, project_root};
use crate::strict_json::Value;
use serde_json::{Value as Json, json};
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

const STATUSES: [&str; 5] = [
    "proposed",
    "in test",
    "validated in context",
    "superseded",
    "discarded",
];

#[derive(Default)]
struct Entry {
    id: String,
    title: String,
    line: usize,
    fields: BTreeSet<&'static str>,
    status: Option<String>,
    cause: Option<String>,
    ending: Option<String>,
}

pub(crate) fn cli(args: &[String]) -> i32 {
    if let Some(code) = factory::help(
        args,
        "lessons",
        "usage: pentapro lessons check --lessons <file> | lessons candidates --input <file> [--project <git-root>] [--json] [--strict]",
        &[
            ("check", "validate the lessons record structure"),
            ("candidates", "validate and deduplicate lesson candidates"),
        ],
    ) {
        return code;
    }
    let parsed = match Opts::parse(args, &["project", "lessons", "input"]) {
        Ok(parsed) => parsed,
        Err(message) => return factory::usage_fail(args, "lessons", &message),
    };
    let command = parsed.command();
    let action = parsed.words.get(1).map(String::as_str);
    let result = (|| -> Result<(Json, Vec<String>)> {
        let root = project_root(&parsed.project)?;
        match action {
            Some("check") => {
                let path = parsed.required("lessons")?;
                check(&root, path)
            }
            Some("candidates") => {
                let input = parsed.required("input")?;
                candidates(&root, input)
            }
            _ => Err(error(
                "usage_error",
                "usage: lessons check --lessons <file> | lessons candidates --input <file>",
            )),
        }
    })();
    match result {
        Ok((data, messages)) => {
            factory::emit(&command, parsed.json, data, &messages, parsed.strict)
        }
        Err(e) => factory::fail(&command, parsed.json, e),
    }
}

fn label_key(raw: &str) -> String {
    raw.trim()
        .trim_start_matches('-')
        .trim()
        .to_lowercase()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

fn canonical_label(key: &str) -> Vec<&'static str> {
    match key {
        "date" | "id and date" => vec!["date"],
        "source" | "source role" | "source role/task" | "source role and task" => vec!["source"],
        "context" | "project, environment and snapshot" | "trigger and observation" => {
            vec!["context"]
        }
        "observation/evidence" | "evidence" | "evidence reference and gaps" => vec!["evidence"],
        "cause/confidence"
        | "observation/cause/confidence"
        | "cause and confidence"
        | "cause and confidence (confirmed or hypothesis)" => vec!["cause"],
        "correction/result" | "correction and observed result" => vec!["correction"],
        "prevention hypothesis" | "proposed prevention" => vec!["prevention"],
        "limits" | "applicability limits" => vec!["limits"],
        "proposed prevention and applicability limits" => vec!["prevention", "limits"],
        "status" => vec!["status"],
        "limits/status" => vec!["limits", "status"],
        "next check" | "next verification" | "next verification or supersession reference" => {
            vec!["next"]
        }
        _ => Vec::new(),
    }
}

const REQUIRED: [&str; 9] = [
    "date",
    "source",
    "context",
    "evidence",
    "cause",
    "correction",
    "prevention",
    "limits",
    "status",
];

fn check(root: &Path, path: &str) -> Result<(Json, Vec<String>)> {
    let bytes = closeout::read_managed(root, path, "lessons record")?;
    let text = String::from_utf8(bytes)
        .map_err(|_| error("invalid_content", "Lessons record is not UTF-8"))?;
    let mut entries: Vec<Entry> = Vec::new();
    let mut findings: Vec<(String, usize, String)> = Vec::new();
    let mut in_fence = false;
    let mut current: Option<Entry> = None;
    for (index, line) in text.lines().enumerate() {
        let number = index + 1;
        if line.trim_start().starts_with("```") {
            in_fence = !in_fence;
            continue;
        }
        if in_fence {
            continue;
        }
        if let Some(rest) = line.strip_prefix("## ") {
            if let Some(entry) = current.take() {
                entries.push(entry);
            }
            if let Some(heading) = parse_heading(rest) {
                current = Some(Entry {
                    id: heading.0,
                    title: heading.1,
                    line: number,
                    ..Entry::default()
                });
            } else if rest.starts_with("LL-") {
                findings.push((
                    "malformed_heading".to_owned(),
                    number,
                    format!("Malformed lessons heading: {line}"),
                ));
            }
            continue;
        }
        let Some(entry) = current.as_mut() else {
            continue;
        };
        if let Some(rest) = line.trim_start().strip_prefix("- ")
            && let Some((label, value)) = rest.split_once(':')
        {
            let key = label_key(label);
            let labels = canonical_label(&key);
            if labels.is_empty() {
                if key == "owner" || key == "persistence/publication" || key == "historical note" {
                    continue;
                }
                continue;
            }
            let value = value.trim();
            for label in labels {
                entry.fields.insert(label);
                match label {
                    "status" => entry.status = Some(value.to_owned()),
                    "cause" => entry.cause = Some(value.to_owned()),
                    "next" => entry.ending = Some(value.to_owned()),
                    _ => {}
                }
            }
        }
    }
    if let Some(entry) = current.take() {
        entries.push(entry);
    }

    let mut seen: BTreeMap<String, usize> = BTreeMap::new();
    let mut entry_values = Vec::new();
    for entry in &entries {
        if let Some(first) = seen.insert(entry.id.clone(), entry.line) {
            findings.push((
                "duplicate_id".to_owned(),
                entry.line,
                format!("Duplicate lessons ID {} (first at line {first})", entry.id),
            ));
        }
        let mut missing = Vec::new();
        for field in REQUIRED {
            if !entry.fields.contains(field) {
                missing.push(field);
                findings.push((
                    "missing_field".to_owned(),
                    entry.line,
                    format!("{} is missing `{field}`", entry.id),
                ));
            }
        }
        if !entry.fields.contains("next") && !entry.fields.contains("status") {
            // A supersession reference can replace the next verification.
        }
        let mut invalid = Vec::new();
        if let Some(status) = &entry.status {
            let normalized = status.to_lowercase();
            if !STATUSES.contains(&normalized.as_str()) {
                invalid.push("status");
                findings.push((
                    "invalid_status".to_owned(),
                    entry.line,
                    format!("{} has invalid status `{status}`", entry.id),
                ));
            }
        }
        if let Some(cause) = &entry.cause
            && !confidence_token(cause)
        {
            invalid.push("cause");
            findings.push((
                "invalid_cause".to_owned(),
                entry.line,
                format!("{} cause is neither confirmed nor hypothesis", entry.id),
            ));
        }
        let superseded = entry
            .status
            .as_deref()
            .is_some_and(|status| status.trim().eq_ignore_ascii_case("superseded"));
        if !entry.fields.contains("next") && !superseded {
            missing.push("next");
            findings.push((
                "missing_field".to_owned(),
                entry.line,
                format!("{} is missing `next`", entry.id),
            ));
        }
        entry_values.push(json!({
            "id": entry.id,
            "title": entry.title,
            "line": entry.line,
            "status": entry.status,
            "missing": missing,
            "invalid": invalid,
        }));
    }
    let data = json!({
        "path": path,
        "entries": entry_values,
        "entry_count": entries.len(),
        "language": "unverified",
        "findings": findings.iter().map(|(code, line, message)| json!({"code": code, "line": line, "message": message})).collect::<Vec<_>>(),
    });
    let messages = findings
        .iter()
        .map(|(code, line, message)| format!("{code} line {line}: {message}"))
        .collect();
    Ok((data, messages))
}

fn confidence_token(value: &str) -> bool {
    value
        .split(|character: char| !character.is_alphanumeric())
        .any(|token| {
            token.eq_ignore_ascii_case("confirmed") || token.eq_ignore_ascii_case("hypothesis")
        })
}

fn parse_heading(rest: &str) -> Option<(String, String)> {
    let (id, title) = rest.split_once(" — ")?;
    let lower = id.to_lowercase();
    if !is_identifier(&lower) || !lower.starts_with("ll-") {
        return None;
    }
    if title.trim().is_empty() {
        return None;
    }
    Some((lower.to_uppercase(), title.trim().to_owned()))
}

fn candidates(root: &Path, input: &str) -> Result<(Json, Vec<String>)> {
    let bytes = closeout::read_absolute(Path::new(input))?;
    let mut items: Vec<Value> = Vec::new();
    match crate::strict_json::parse(&bytes) {
        Ok(Value::Array(values)) => items = values,
        Ok(Value::Object(_)) => items = vec![crate::strict_json::parse(&bytes).unwrap()],
        Ok(_) => {
            return Err(error(
                "invalid_content",
                "Candidates must be an object or array",
            ));
        }
        Err(_) => {
            let text = String::from_utf8(bytes)
                .map_err(|_| error("invalid_content", "Candidates are not UTF-8"))?;
            for (index, line) in text.lines().enumerate() {
                if line.trim().is_empty() {
                    continue;
                }
                let value = crate::strict_json::parse(line.as_bytes()).map_err(|e| {
                    error(
                        "invalid_content",
                        format!("Invalid JSONL at line {}: {}", index + 1, e.0),
                    )
                })?;
                items.push(value);
            }
        }
    }
    if items.is_empty() {
        return Err(error("invalid_content", "No candidates supplied"));
    }
    let mut accepted = Vec::new();
    let mut rejected = Vec::new();
    let mut duplicates = Vec::new();
    let mut findings: Vec<(String, String)> = Vec::new();
    let mut ids: BTreeMap<String, Value> = BTreeMap::new();
    let mut keys: BTreeMap<String, String> = BTreeMap::new();
    for item in &items {
        let mut errors: Vec<String> = Vec::new();
        let Some(fields) = item.as_object() else {
            return Err(error("invalid_content", "Candidate must be an object"));
        };
        let keyset: BTreeSet<&str> = fields.iter().map(|(key, _)| key.as_str()).collect();
        let required: BTreeSet<&str> = [
            "schema_version",
            "candidate_id",
            "source_role",
            "task_id",
            "context",
            "evidence",
            "cause",
            "cause_confidence",
            "unknown_cause",
            "correction_result",
            "prevention",
            "limits",
            "next_check",
            "status",
            "pdsa",
        ]
        .into_iter()
        .collect();
        if !required.is_subset(&keyset) || !keyset.is_subset(&required) {
            errors.push("unknown or missing candidate fields".to_owned());
        }
        let id = item
            .get("candidate_id")
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_owned();
        if !is_identifier(&id) {
            errors.push("invalid candidate_id".to_owned());
        }
        if item.get("schema_version").and_then(Value::as_u64) != Some(1) {
            errors.push("schema_version must be 1".to_owned());
        }
        if !text(item.get("source_role")) {
            errors.push("source_role must be nonempty".to_owned());
        }
        if !text(item.get("task_id")) {
            errors.push("task_id must be nonempty".to_owned());
        }
        if !text(item.get("context")) {
            errors.push("context must be nonempty".to_owned());
        }
        if !text(item.get("correction_result")) {
            errors.push("correction_result must be nonempty".to_owned());
        }
        if !text(item.get("prevention")) {
            errors.push("prevention must be nonempty".to_owned());
        }
        if !text(item.get("limits")) {
            errors.push("limits must be nonempty".to_owned());
        }
        if !text(item.get("next_check")) {
            errors.push("next_check must be nonempty".to_owned());
        }
        let confidence = item
            .get("cause_confidence")
            .and_then(Value::as_str)
            .unwrap_or_default();
        let cause = item
            .get("cause")
            .and_then(Value::as_str)
            .unwrap_or_default();
        let unknown = item.get("unknown_cause").and_then(Value::as_bool);
        match confidence {
            "confirmed" | "hypothesis" => {
                if cause.trim().is_empty() {
                    errors.push("cause must be nonempty unless confidence is unknown".to_owned());
                }
                if unknown != Some(false) {
                    errors.push("unknown_cause must be false for confirmed/hypothesis".to_owned());
                }
            }
            "unknown" => {
                if unknown != Some(true) {
                    errors.push("unknown cause requires unknown_cause: true".to_owned());
                }
                if cause != "unknown" {
                    errors.push("unknown cause must set cause to \"unknown\"".to_owned());
                }
            }
            _ => errors.push("invalid cause_confidence".to_owned()),
        }
        let status = item
            .get("status")
            .and_then(Value::as_str)
            .unwrap_or_default();
        if !STATUSES.contains(&status.to_lowercase().as_str()) {
            errors.push("invalid status".to_owned());
        }
        let evidence = item.get("evidence").and_then(Value::as_array);
        match evidence {
            None => errors.push("evidence must be a nonempty array".to_owned()),
            Some([]) => {
                errors.push("evidence must be a nonempty array".to_owned());
            }
            Some(items) => {
                for locator in items {
                    let Some(locator) = locator.as_str() else {
                        errors.push("evidence locators must be strings".to_owned());
                        continue;
                    };
                    if closeout::validate_relative(locator).is_err() {
                        errors.push(format!("unsafe evidence locator: {locator}"));
                    } else if !root.join(locator).exists() {
                        findings.push((
                            "missing_evidence".to_owned(),
                            format!("{id}: evidence locator does not exist: {locator}"),
                        ));
                    }
                }
            }
        }
        match item.get("pdsa").and_then(Value::as_object) {
            None => errors.push("pdsa must be an object".to_owned()),
            Some(pdsa) => {
                let pdsa_keys: BTreeSet<&str> = pdsa.iter().map(|(key, _)| key.as_str()).collect();
                if pdsa_keys != ["attempts", "outcome", "stop_reason"].into_iter().collect() {
                    errors.push("pdsa has unknown or missing fields".to_owned());
                }
                let attempts = item
                    .get("pdsa")
                    .and_then(|value| value.get("attempts"))
                    .and_then(Value::as_u64);
                if !matches!(attempts, Some(1) | Some(2)) {
                    errors.push("pdsa.attempts must be 1 or 2".to_owned());
                }
                let outcome = item
                    .get("pdsa")
                    .and_then(|value| value.get("outcome"))
                    .and_then(Value::as_str);
                match outcome {
                    Some("succeeded") => {}
                    Some("stopped") | Some("unknown") => {
                        let reason = item
                            .get("pdsa")
                            .and_then(|value| value.get("stop_reason"))
                            .and_then(Value::as_str)
                            .unwrap_or_default();
                        if reason.trim().is_empty() {
                            errors
                                .push("pdsa.stop_reason is required when not succeeded".to_owned());
                        }
                    }
                    _ => errors.push("invalid pdsa.outcome".to_owned()),
                }
            }
        }
        if errors.is_empty() {
            if let Some(previous) = ids.get(&id) {
                if previous == item {
                    duplicates
                        .push(json!({"candidate_id": id, "reason": "identical duplicate id"}));
                    continue;
                }
                return Err(error(
                    "conflict",
                    format!("candidate_id `{id}` was reused with different content"),
                ));
            }
            ids.insert(id.clone(), item.clone());
            let dedup = format!(
                "{}\u{1f}{}\u{1f}{}\u{1f}{}",
                item.get("source_role")
                    .and_then(Value::as_str)
                    .unwrap_or_default(),
                item.get("context")
                    .and_then(Value::as_str)
                    .unwrap_or_default(),
                confidence,
                cause,
            );
            if let Some(first) = keys.get(&dedup) {
                duplicates.push(json!({"candidate_id": id, "duplicate_of": first}));
                continue;
            }
            keys.insert(dedup, id.clone());
            accepted.push(id);
        } else {
            rejected.push(json!({"candidate_id": id, "errors": errors}));
        }
    }
    let data = json!({
        "accepted": accepted,
        "duplicates": duplicates,
        "rejected": rejected,
        "findings": findings.iter().map(|(code, message)| json!({"code": code, "message": message})).collect::<Vec<_>>(),
    });
    let mut messages: Vec<String> = findings
        .iter()
        .map(|(code, message)| format!("{code}: {message}"))
        .collect();
    for item in &rejected {
        messages.push(format!("rejected: {item}"));
    }
    Ok((data, messages))
}

fn text(value: Option<&Value>) -> bool {
    value
        .and_then(Value::as_str)
        .is_some_and(|text| !text.trim().is_empty())
}
