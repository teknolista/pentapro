//! I8 explicit run-local metrics.
//!
//! Records are explicit and append-only. Unknown values stay `null` and are never
//! converted to zero; summaries aggregate numeric values only and make no
//! telemetry, provider-price or savings claim.

use crate::closeout::{self, sha256};
use crate::factory::{self, Opts};
use crate::platform::PlatformOpenOptions;
use crate::run_state::{Result, error, is_identifier, project_root};
use crate::strict_json::Value;
use crate::time_util;
use serde_json::{Value as Json, json};
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::io::Write;
use std::path::Path;

const UNITS: [&str; 5] = ["ms", "count", "tokens", "cost_usd", "cost_credits"];
const SOURCES: [&str; 3] = ["observed", "reported", "unknown"];
const COVERAGES: [&str; 3] = ["complete", "partial", "none"];

pub(crate) fn cli(args: &[String]) -> i32 {
    if let Some(code) = factory::help(
        args,
        "metrics",
        "usage: pro5 metrics record|summarize --run <run-id> [--input <file>] [--project <git-root>] [--json] [--strict]",
        &[
            ("record", "append validated run-local metric records"),
            ("summarize", "summarize the run-local metrics ledger"),
        ],
    ) {
        return code;
    }
    let parsed = match Opts::parse(args, &["project", "run", "input"]) {
        Ok(parsed) => parsed,
        Err(message) => return factory::usage_fail(args, "metrics", &message),
    };
    let command = parsed.command();
    let action = parsed.words.get(1).map(String::as_str);
    let result = (|| -> Result<(Json, Vec<String>)> {
        let root = project_root(&parsed.project)?;
        let run = parsed.required("run")?.to_owned();
        if !is_identifier(&run) {
            return Err(error("invalid_content", "Invalid --run"));
        }
        let run_relative = format!("docs/agents/runs/{run}");
        closeout::require_real_dir(&root, &run_relative)?;
        let run_dir = closeout::safe_join(&root, &run_relative)?;
        let record_path = closeout::safe_join(&root, &format!("{run_relative}/run.json"))?;
        let metadata = fs::symlink_metadata(&record_path).map_err(|e| {
            if e.kind() == std::io::ErrorKind::NotFound {
                error("not_found", format!("Run does not exist: {run}"))
            } else {
                closeout::io_error(&record_path, e)
            }
        })?;
        if metadata.file_type().is_symlink()
            || !metadata.is_file()
            || !crate::platform::single_link_path(&record_path, &metadata)
                .map_err(|e| error("unsafe_path", e.0))?
        {
            return Err(error("unsafe_path", "Refusing unsafe run record"));
        }
        let ledger = run_dir.join("metrics.jsonl");
        match action {
            Some("record") => record(&ledger, &run, parsed.required("input")?),
            Some("summarize") => summarize(&ledger),
            _ => Err(error(
                "usage_error",
                "usage: metrics record|summarize --run <run-id>",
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

fn read_ledger(path: &Path) -> Result<Vec<Value>> {
    let metadata = match fs::symlink_metadata(path) {
        Ok(metadata) => metadata,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(e) => return Err(closeout::io_error(path, e)),
    };
    if metadata.file_type().is_symlink() || !metadata.is_file() {
        return Err(error(
            "unsafe_path",
            "Metrics ledger must be a regular file",
        ));
    }
    if !crate::platform::single_link_path(path, &metadata).map_err(|e| error("unsafe_path", e.0))? {
        return Err(error(
            "unsafe_path",
            "Metrics ledger must not be hard-linked",
        ));
    }
    let bytes = fs::read(path).map_err(|e| closeout::io_error(path, e))?;
    if bytes.is_empty() {
        return Ok(Vec::new());
    }
    if !bytes.ends_with(b"\n") {
        return Err(error(
            "invalid_content",
            "Metrics ledger does not end with a newline",
        ));
    }
    let text = String::from_utf8(bytes)
        .map_err(|_| error("invalid_content", "Metrics ledger is not UTF-8"))?;
    let mut records = Vec::new();
    for (index, line) in text.split_terminator('\n').enumerate() {
        if line.is_empty() {
            return Err(error(
                "invalid_content",
                format!("Empty metrics line at {}", index + 1),
            ));
        }
        let value = crate::strict_json::parse(line.as_bytes()).map_err(|e| {
            error(
                "invalid_content",
                format!("Invalid metrics line {}: {}", index + 1, e.0),
            )
        })?;
        if !numbers_are_finite(&value) {
            return Err(error(
                "invalid_content",
                format!("Non-finite number in metrics line {}", index + 1),
            ));
        }
        records.push(value);
    }
    Ok(records)
}

fn record(ledger: &Path, run: &str, input: &str) -> Result<(Json, Vec<String>)> {
    let bytes = closeout::read_absolute(Path::new(input))?;
    let mut candidates: Vec<Value> = Vec::new();
    match crate::strict_json::parse(&bytes) {
        Ok(Value::Array(items)) => candidates = items,
        Ok(Value::Object(_)) => candidates = vec![crate::strict_json::parse(&bytes).unwrap()],
        Ok(_) => {
            return Err(error(
                "invalid_content",
                "Metrics input must be an object or array",
            ));
        }
        Err(_) => {
            let text = String::from_utf8(bytes)
                .map_err(|_| error("invalid_content", "Metrics input is not UTF-8"))?;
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
                candidates.push(value);
            }
        }
    }
    if candidates.is_empty() {
        return Err(error("invalid_content", "No metric records supplied"));
    }
    for candidate in &candidates {
        validate(candidate, run)?;
    }
    let existing = read_ledger(ledger)?;
    let mut known: BTreeMap<String, String> = BTreeMap::new();
    for record in &existing {
        if let Some(id) = record.get("metric_id").and_then(Value::as_str) {
            known.insert(id.to_owned(), record.compact_sorted());
        }
    }
    let mut appended = Vec::new();
    let mut skipped = Vec::new();
    let mut buffer = Vec::new();
    for candidate in &candidates {
        let id = candidate
            .get("metric_id")
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_owned();
        let canonical = candidate.compact_sorted();
        match known.get(&id) {
            Some(previous) if previous == &canonical => {
                skipped.push(id);
            }
            Some(_) => {
                return Err(error(
                    "conflict",
                    format!("metric_id `{id}` was reused with different content"),
                ));
            }
            None => {
                known.insert(id.clone(), canonical);
                appended.push(id);
                buffer.extend_from_slice(candidate.compact_sorted().as_bytes());
                buffer.push(b'\n');
            }
        }
    }
    if !buffer.is_empty() {
        let mut options = fs::OpenOptions::new();
        options.append(true).create(true).private();
        let mut file = options
            .open(ledger)
            .map_err(|e| closeout::io_error(ledger, e))?;
        file.write_all(&buffer)
            .map_err(|e| closeout::io_error(ledger, e))?;
        file.sync_all().map_err(|e| closeout::io_error(ledger, e))?;
    }
    let (existing, unknown) = summarize_ledger(&read_ledger(ledger)?)?;
    let data = json!({
        "run_id": run,
        "appended": appended,
        "skipped": skipped,
        "records": existing,
        "unknown_count": unknown,
        "ledger_sha256": sha256(&fs::read(ledger).unwrap_or_default()),
    });
    Ok((data, Vec::new()))
}

fn validate(record: &Value, run: &str) -> Result<()> {
    let items = record
        .as_object()
        .ok_or_else(|| error("invalid_content", "Metric record must be an object"))?;
    let keys: BTreeSet<&str> = items.iter().map(|(key, _)| key.as_str()).collect();
    let allowed: BTreeSet<&str> = [
        "schema_version",
        "metric_id",
        "run_id",
        "role",
        "phase",
        "metric",
        "value",
        "unit",
        "source",
        "coverage",
        "recorded_at",
        "details",
    ]
    .into_iter()
    .collect();
    if !keys.is_subset(&allowed) {
        return Err(error("invalid_content", "Unknown or missing metric fields"));
    }
    for field in [
        "schema_version",
        "metric_id",
        "run_id",
        "role",
        "phase",
        "metric",
        "value",
        "unit",
        "source",
        "coverage",
        "recorded_at",
    ] {
        if !keys.contains(field) {
            return Err(error("invalid_content", "Unknown or missing metric fields"));
        }
    }
    if record.get("schema_version").and_then(Value::as_u64) != Some(1) {
        return Err(error("invalid_content", "schema_version must be 1"));
    }
    let metric_id = record
        .get("metric_id")
        .and_then(Value::as_str)
        .unwrap_or_default();
    if !bounded_token(metric_id, true) {
        return Err(error("invalid_content", "Invalid metric_id"));
    }
    if record.get("run_id").and_then(Value::as_str) != Some(run) {
        return Err(error("invalid_content", "Metric run_id must match --run"));
    }
    for field in ["role", "phase"] {
        let value = record
            .get(field)
            .and_then(Value::as_str)
            .unwrap_or_default();
        if !is_identifier(value) {
            return Err(error(
                "invalid_content",
                format!("Invalid {field} identifier"),
            ));
        }
    }
    let metric = record
        .get("metric")
        .and_then(Value::as_str)
        .unwrap_or_default();
    if !bounded_token(metric, false) {
        return Err(error("invalid_content", "Invalid metric name"));
    }
    let unit = record
        .get("unit")
        .and_then(Value::as_str)
        .unwrap_or_default();
    if !UNITS.contains(&unit) {
        return Err(error("invalid_content", "Invalid metric unit"));
    }
    let source = record
        .get("source")
        .and_then(Value::as_str)
        .unwrap_or_default();
    if !SOURCES.contains(&source) {
        return Err(error("invalid_content", "Invalid metric source"));
    }
    let coverage = record
        .get("coverage")
        .and_then(Value::as_str)
        .unwrap_or_default();
    if !COVERAGES.contains(&coverage) {
        return Err(error("invalid_content", "Invalid metric coverage"));
    }
    let value = record
        .get("value")
        .ok_or_else(|| error("invalid_content", "value is required"))?;
    match (source, value, coverage) {
        ("unknown", Value::Null, "none") => {}
        ("unknown", Value::Null, _) => {
            return Err(error(
                "invalid_content",
                "source unknown requires coverage none",
            ));
        }
        ("unknown", _, _) => {
            return Err(error(
                "invalid_content",
                "source unknown requires value null",
            ));
        }
        (_, Value::Null, _) => {
            return Err(error(
                "invalid_content",
                "observed/reported metrics require a numeric value",
            ));
        }
        (_, Value::Number(_), "none") => {
            return Err(error(
                "invalid_content",
                "numeric metrics require complete or partial coverage",
            ));
        }
        (_, Value::Number(raw), _) => {
            let number: f64 = raw
                .parse()
                .map_err(|_| error("invalid_content", "value must be numeric"))?;
            if !number.is_finite() || number < 0.0 {
                return Err(error(
                    "invalid_content",
                    "value must be finite and nonnegative",
                ));
            }
        }
        _ => return Err(error("invalid_content", "value must be numeric or null")),
    }
    if let Some(stamp) = record.get("recorded_at").and_then(Value::as_str) {
        time_util::parse(stamp)?;
    } else {
        return Err(error("invalid_content", "recorded_at is required"));
    }
    if let Some(details) = record.get("details")
        && !details_is_valid(details)
    {
        return Err(error("invalid_content", "Invalid details object"));
    }
    Ok(())
}

fn numbers_are_finite(value: &Value) -> bool {
    match value {
        Value::Number(raw) => raw.parse::<f64>().is_ok_and(f64::is_finite),
        Value::Array(items) => items.iter().all(numbers_are_finite),
        Value::Object(items) => items.iter().all(|(_, item)| numbers_are_finite(item)),
        _ => true,
    }
}

fn details_is_valid(value: &Value) -> bool {
    match value {
        Value::Null => true,
        Value::Object(items) => {
            items.len() <= 16
                && items.iter().all(|(_, value)| {
                    matches!(
                        value,
                        Value::Null | Value::Bool(_) | Value::Number(_) | Value::String(_)
                    ) && numbers_are_finite(value)
                })
                && value.compact().len() <= 8192
        }
        _ => false,
    }
}

fn bounded_token(value: &str, allow_hyphen: bool) -> bool {
    !value.is_empty()
        && value.len() <= 64
        && value.as_bytes()[0].is_ascii_lowercase()
        && value.bytes().all(|byte| {
            byte.is_ascii_lowercase()
                || byte.is_ascii_digit()
                || byte == b'_'
                || (allow_hyphen && byte == b'-')
        })
}

struct Group {
    count: usize,
    numeric: usize,
    sum: f64,
    min: f64,
    max: f64,
    unknown: usize,
    coverage: BTreeSet<String>,
}

fn number(value: f64) -> Json {
    if value.fract() == 0.0 && value.abs() < 9.0e15 {
        json!(value as i64)
    } else {
        json!(value)
    }
}

fn summarize(ledger: &Path) -> Result<(Json, Vec<String>)> {
    let records = read_ledger(ledger)?;
    if records.is_empty() {
        return Ok((
            json!({
                "records": 0,
                "groups": [],
                "unknown_count": 0,
                "coverage": "none",
            }),
            Vec::new(),
        ));
    }
    let (total, unknown) = summarize_ledger(&records)?;
    let mut groups: BTreeMap<(String, String, String), Group> = BTreeMap::new();
    let mut overall = BTreeSet::new();
    for record in &records {
        let role = record
            .get("role")
            .and_then(Value::as_str)
            .unwrap_or_default();
        let phase = record
            .get("phase")
            .and_then(Value::as_str)
            .unwrap_or_default();
        let metric = record
            .get("metric")
            .and_then(Value::as_str)
            .unwrap_or_default();
        let coverage = record
            .get("coverage")
            .and_then(Value::as_str)
            .unwrap_or("none");
        overall.insert(coverage.to_owned());
        let group = groups
            .entry((role.to_owned(), phase.to_owned(), metric.to_owned()))
            .or_insert(Group {
                count: 0,
                numeric: 0,
                sum: 0.0,
                min: f64::MAX,
                max: f64::MIN,
                unknown: 0,
                coverage: BTreeSet::new(),
            });
        group.count += 1;
        group.coverage.insert(coverage.to_owned());
        match record.get("value") {
            Some(Value::Number(raw)) => {
                if let Ok(number) = raw.parse::<f64>() {
                    group.numeric += 1;
                    group.sum += number;
                    group.min = group.min.min(number);
                    group.max = group.max.max(number);
                }
            }
            _ => group.unknown += 1,
        }
    }
    let groups: Vec<Json> = groups
        .into_iter()
        .map(|((role, phase, metric), group)| {
            json!({
                "role": role,
                "phase": phase,
                "metric": metric,
                "count": group.count,
                "numeric_count": group.numeric,
                "sum": number(group.sum),
                "min": if group.numeric > 0 { number(group.min) } else { json!(null) },
                "max": if group.numeric > 0 { number(group.max) } else { json!(null) },
                "unknown_count": group.unknown,
                "coverage": group.coverage.into_iter().collect::<Vec<_>>(),
            })
        })
        .collect();
    let coverage = if overall.contains("partial") || overall.contains("none") {
        "partial"
    } else {
        "complete"
    };
    Ok((
        json!({
            "records": total,
            "groups": groups,
            "unknown_count": unknown,
            "coverage": coverage,
        }),
        Vec::new(),
    ))
}

fn summarize_ledger(records: &[Value]) -> Result<(usize, usize)> {
    let mut unknown = 0;
    for record in records {
        if matches!(record.get("value"), Some(Value::Null) | None) {
            unknown += 1;
        }
    }
    Ok((records.len(), unknown))
}
