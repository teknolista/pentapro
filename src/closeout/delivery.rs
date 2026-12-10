//! Read-only delivery planning plus an append-only, verified delivery ledger.

use super::{
    Ctx, Result, expect_fields, object, parse_input, require_fingerprint, text_field,
    timestamp_field,
};
use crate::platform::PlatformOpenOptions;
use crate::run_state::error;
use crate::strict_json::Value;
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::io::{self, Write};
use std::path::Path;

const KINDS: [&str; 3] = ["commit", "push", "ci"];
const STATUSES: [&str; 4] = ["planned", "confirmed", "failed", "uncertain"];
const CONCLUSIONS: [&str; 5] = ["success", "failure", "cancelled", "skipped", "unknown"];

#[derive(Clone)]
#[allow(dead_code)]
pub(crate) struct Remote {
    remote: String,
    reference: String,
    revision: String,
    observed_at: String,
}

#[derive(Clone)]
#[allow(dead_code)]
pub(crate) struct Ci {
    workflow: String,
    workflow_run_id: String,
    conclusion: String,
    revision: String,
}

#[derive(Clone)]
pub(crate) struct Record {
    pub id: String,
    pub run_id: String,
    pub approval_id: String,
    pub operation_id: String,
    pub kind: String,
    pub status: String,
    pub revision: String,
    remote: Option<Remote>,
    ci: Option<Ci>,
    value: Value,
}

fn revision_field(value: &Value, key: &str, label: &str) -> Result<String> {
    let revision = text_field(value, key, label)?;
    if !(40..=64).contains(&revision.len())
        || !revision
            .bytes()
            .all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase())
    {
        return Err(error(
            "invalid_content",
            format!("Invalid {key} in {label}"),
        ));
    }
    Ok(revision)
}

fn parse_remote(value: &Value) -> Result<Remote> {
    expect_fields(
        value,
        &["remote", "ref", "revision", "observed_at"],
        &[],
        "remote_observation",
        "invalid_content",
    )?;
    let observed_at = timestamp_field(value, "observed_at", "remote_observation")?;
    Ok(Remote {
        remote: text_field(value, "remote", "remote_observation")?,
        reference: text_field(value, "ref", "remote_observation")?,
        revision: revision_field(value, "revision", "remote_observation")?,
        observed_at,
    })
}

fn parse_ci(value: &Value) -> Result<Ci> {
    expect_fields(
        value,
        &["workflow", "workflow_run_id", "conclusion", "revision"],
        &[],
        "ci_observation",
        "invalid_content",
    )?;
    let conclusion = text_field(value, "conclusion", "ci_observation")?;
    if !CONCLUSIONS.contains(&conclusion.as_str()) {
        return Err(error("invalid_content", "Invalid CI conclusion"));
    }
    Ok(Ci {
        workflow: text_field(value, "workflow", "ci_observation")?,
        workflow_run_id: text_field(value, "workflow_run_id", "ci_observation")?,
        conclusion,
        revision: revision_field(value, "revision", "ci_observation")?,
    })
}

pub(crate) fn parse_record(value: &Value) -> Result<Record> {
    expect_fields(
        value,
        &[
            "schema_version",
            "record_id",
            "run_id",
            "approval_id",
            "operation_id",
            "kind",
            "status",
            "expected_revision",
            "observation",
            "occurred_at",
        ],
        &["remote_observation", "ci_observation"],
        "delivery record",
        "invalid_content",
    )?;
    if value.get("schema_version").and_then(Value::as_u64) != Some(1) {
        return Err(error("invalid_content", "Unsupported delivery schema"));
    }
    let kind = text_field(value, "kind", "delivery record")?;
    if !KINDS.contains(&kind.as_str()) {
        return Err(error("invalid_content", "Invalid delivery kind"));
    }
    let status = text_field(value, "status", "delivery record")?;
    if !STATUSES.contains(&status.as_str()) {
        return Err(error("invalid_content", "Invalid delivery status"));
    }
    let remote = match value.get("remote_observation") {
        None | Some(Value::Null) => None,
        Some(item) => Some(parse_remote(item)?),
    };
    let ci = match value.get("ci_observation") {
        None | Some(Value::Null) => None,
        Some(item) => Some(parse_ci(item)?),
    };
    text_field(value, "observation", "delivery record")?;
    timestamp_field(value, "occurred_at", "delivery record")?;
    let record = Record {
        id: text_field(value, "record_id", "delivery record")?,
        run_id: text_field(value, "run_id", "delivery record")?,
        approval_id: text_field(value, "approval_id", "delivery record")?,
        operation_id: text_field(value, "operation_id", "delivery record")?,
        kind,
        status,
        revision: revision_field(value, "expected_revision", "delivery record")?,
        remote,
        ci,
        value: value.clone(),
    };
    Ok(record)
}

fn canonical(value: &Value) -> String {
    value.compact()
}

pub(crate) fn ledger(ctx: &Ctx) -> Result<Vec<Record>> {
    let path = ctx.delivery_path();
    let metadata = match fs::symlink_metadata(&path) {
        Ok(metadata) => metadata,
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(e) => return Err(super::io_error(&path, e)),
    };
    if metadata.file_type().is_symlink()
        || !metadata.is_file()
        || !crate::platform::single_link_path(&path, &metadata)
            .map_err(|e| error("unsafe_path", e.0))?
    {
        return Err(error("unsafe_path", "Refusing unsafe delivery ledger"));
    }
    let bytes = fs::read(&path).map_err(|e| super::io_error(&path, e))?;
    let text = String::from_utf8(bytes)
        .map_err(|_| error("invalid_content", "Delivery ledger is not UTF-8"))?;
    let mut records = Vec::new();
    let mut ids = BTreeSet::new();
    for (index, line) in text.lines().enumerate() {
        if line.trim().is_empty() {
            return Err(error(
                "invalid_content",
                format!("Empty delivery ledger line {}", index + 1),
            ));
        }
        let value = crate::strict_json::parse(line.as_bytes()).map_err(|e| {
            error(
                "invalid_content",
                format!("Ledger line {}: {}", index + 1, e.0),
            )
        })?;
        let record = parse_record(&value)?;
        if record.run_id != ctx.run_id {
            return Err(error(
                "invalid_content",
                format!("Ledger line {} has a different run", index + 1),
            ));
        }
        if !ids.insert(record.id.clone()) {
            return Err(error("delivery_conflict", "Duplicate delivery record ID"));
        }
        records.push(record);
    }
    validate_transitions(&records)?;
    Ok(records)
}

fn validate_transitions(records: &[Record]) -> Result<()> {
    let mut last: BTreeMap<String, (String, String)> = BTreeMap::new();
    for record in records {
        if let Some((status, _)) = last.get(&record.operation_id) {
            let allowed = match status.as_str() {
                "planned" => matches!(record.status.as_str(), "confirmed" | "failed" | "uncertain"),
                "uncertain" => matches!(record.status.as_str(), "confirmed" | "failed"),
                "confirmed" | "failed" => false,
                _ => false,
            };
            if !allowed {
                return Err(error(
                    "delivery_conflict",
                    format!(
                        "Invalid delivery transition {} -> {} for {}",
                        status, record.status, record.operation_id
                    ),
                ));
            }
        }
        last.insert(
            record.operation_id.clone(),
            (record.status.clone(), record.id.clone()),
        );
    }
    Ok(())
}

fn same_record(a: &Value, b: &Value) -> bool {
    canonical(a) == canonical(b)
}

fn write_line(ctx: &Ctx, value: &Value) -> Result<()> {
    let path = ctx.delivery_path();
    if let Ok(metadata) = fs::symlink_metadata(&path)
        && (metadata.file_type().is_symlink()
            || !metadata.is_file()
            || !crate::platform::single_link_path(&path, &metadata)
                .map_err(|e| error("unsafe_path", e.0))?)
    {
        return Err(error("unsafe_path", "Refusing unsafe delivery ledger"));
    }
    let mut options = fs::OpenOptions::new();
    options.append(true).create(true).private();
    let mut file = options.open(&path).map_err(|e| super::io_error(&path, e))?;
    file.write_all(canonical(value).as_bytes())
        .map_err(|e| super::io_error(&path, e))?;
    file.write_all(b"\n")
        .map_err(|e| super::io_error(&path, e))?;
    file.sync_all().map_err(|e| super::io_error(&path, e))
}

fn expected_chain(ctx: &Ctx, approval: &super::approval::Approval) -> Result<(String, String)> {
    if let Some(journal) = super::transaction::latest_complete(ctx, "archive")? {
        return journal
            .result
            .ok_or_else(|| error("transaction_missing", "Archive has no result snapshot"));
    }
    if let Some(journal) = super::transaction::latest_complete(ctx, "consolidate")? {
        return journal.result.ok_or_else(|| {
            error(
                "transaction_missing",
                "Consolidation has no result snapshot",
            )
        });
    }
    Ok((
        approval.reviewed_fingerprint.clone(),
        approval.reviewed_head.clone(),
    ))
}

fn preconditions(
    ctx: &Ctx,
    require_gates: bool,
    require_head: bool,
) -> Result<super::approval::Approval> {
    let approval = super::approval::active(ctx)?
        .ok_or_else(|| error("approval_missing", "No active approval"))?;
    if approval.decision != "accepted" {
        return Err(error(
            "authority_denied",
            "Approval does not authorize delivery",
        ));
    }
    if !approval
        .effects
        .iter()
        .any(|effect| effect == "commit" || effect == "push")
    {
        return Err(error(
            "authority_denied",
            "Approval does not authorize commit or push",
        ));
    }
    if require_gates {
        let findings = super::delivery_gate_findings(&ctx.run_record()?);
        if !findings.is_empty() {
            return Err(error("delivery_incomplete", findings.join("; ")));
        }
    }
    if !super::transaction::unresolved(ctx)?.is_empty() {
        return Err(error(
            "transaction_uncertain",
            "An unresolved transaction blocks delivery",
        ));
    }
    let snapshot = ctx.snapshot()?;
    let (fingerprint, head) = expected_chain(ctx, &approval)?;
    require_fingerprint(
        &snapshot,
        &fingerprint,
        if require_head { Some(&head) } else { None },
    )?;
    Ok(approval)
}

pub(crate) fn plan(ctx: &Ctx) -> Result<Value> {
    let approval = preconditions(ctx, true, true)?;
    super::require_no_blockers(ctx)?;
    for record in ledger(ctx)? {
        if matches!(record.status.as_str(), "planned" | "uncertain" | "failed") {
            return Err(error(
                "delivery_incomplete",
                format!(
                    "Delivery operation {} is {}",
                    record.operation_id, record.status
                ),
            ));
        }
    }
    let snapshot = ctx.snapshot()?;
    let consolidation = super::transaction::latest_complete(ctx, "consolidate")?;
    let archive = super::transaction::latest_complete(ctx, "archive")?;
    if approval.effects.iter().any(|effect| effect == "archive") && archive.is_none() {
        return Err(error(
            "transaction_missing",
            "Approval authorizes archive but no archive is complete",
        ));
    }
    if approval
        .effects
        .iter()
        .any(|effect| effect == "consolidate")
        && consolidation.is_none()
        && archive.is_none()
    {
        return Err(error(
            "transaction_missing",
            "Approval authorizes consolidation but none is complete",
        ));
    }
    let closeout = object(vec![
        (
            "consolidation",
            Value::string(
                consolidation
                    .as_ref()
                    .map(|journal| journal.status.as_str())
                    .unwrap_or("none"),
            ),
        ),
        (
            "archive",
            Value::string(
                archive
                    .as_ref()
                    .map(|journal| journal.status.as_str())
                    .unwrap_or("none"),
            ),
        ),
    ]);
    Ok(object(vec![
        ("run_id", Value::string(&ctx.run_id)),
        ("change_id", Value::string(&ctx.run_id)),
        ("approval_id", Value::string(&approval.id)),
        ("effects", super::strings(&approval.effects)),
        ("paths", super::strings(&approval.paths)),
        ("branch", Value::string(&approval.branch)),
        ("remote", Value::string(&approval.remote)),
        ("ref", Value::string(&approval.reference)),
        ("base_revision", Value::string(&snapshot.head)),
        (
            "snapshot",
            object(vec![
                ("fingerprint", Value::string(&snapshot.fingerprint)),
                ("head", Value::string(&snapshot.head)),
            ]),
        ),
        ("closeout", closeout),
        ("findings", Value::Array(Vec::new())),
    ]))
}

fn active_effects(approval: &super::approval::Approval, kind: &str) -> bool {
    approval.effects.iter().any(|effect| effect == kind)
}

pub(crate) fn record(ctx: &Ctx, input: &Path) -> Result<Value> {
    let _lock = crate::run_state::Lock::acquire(&ctx.run_dir.join("run.json"))?;
    let value = parse_input(input, "invalid_content")?;
    let record = parse_record(&value)?;
    if record.run_id != ctx.run_id {
        return Err(error("invalid_content", "Delivery run does not match"));
    }
    let approval = super::approval::active(ctx)?
        .ok_or_else(|| error("approval_missing", "No active approval"))?;
    if approval.decision != "accepted" {
        return Err(error(
            "authority_denied",
            "Approval does not authorize delivery",
        ));
    }
    if record.approval_id != approval.id {
        return Err(error(
            "approval_stale",
            "Delivery record references a non-active approval",
        ));
    }
    let permitted = if record.kind == "ci" {
        active_effects(&approval, "commit") || active_effects(&approval, "push")
    } else {
        active_effects(&approval, &record.kind)
    };
    if !permitted {
        return Err(error(
            "authority_denied",
            format!("Approval does not authorize {}", record.kind),
        ));
    }
    preconditions(ctx, false, false)?;
    let records = ledger(ctx)?;
    if let Some(existing) = records.iter().find(|item| item.id == record.id) {
        if same_record(&existing.value, &value) {
            return Ok(record_output(&record, true));
        }
        return Err(error(
            "delivery_conflict",
            "Delivery record ID exists with different bytes",
        ));
    }
    if let Some(last) = records
        .iter()
        .rev()
        .find(|item| item.operation_id == record.operation_id)
    {
        let allowed = match last.status.as_str() {
            "planned" => matches!(record.status.as_str(), "confirmed" | "failed" | "uncertain"),
            "uncertain" => matches!(record.status.as_str(), "confirmed" | "failed"),
            "confirmed" | "failed" => false,
            _ => false,
        };
        if !allowed {
            return Err(error(
                "delivery_conflict",
                format!(
                    "Invalid delivery transition {} -> {}",
                    last.status, record.status
                ),
            ));
        }
    }
    if record.status == "confirmed" {
        match record.kind.as_str() {
            "commit" => {}
            "push" => {
                let remote = record.remote.as_ref().ok_or_else(|| {
                    error(
                        "remote_unverified",
                        "Confirmed push requires remote_observation",
                    )
                })?;
                if remote.remote != approval.remote || remote.reference != approval.reference {
                    return Err(error(
                        "remote_unverified",
                        "Remote observation does not match the approved remote/ref",
                    ));
                }
                if remote.revision != record.revision {
                    return Err(error(
                        "remote_unverified",
                        "Remote observation revision does not match the push",
                    ));
                }
                let commit = records
                    .iter()
                    .rev()
                    .find(|item| item.kind == "commit" && item.status == "confirmed")
                    .ok_or_else(|| {
                        error("delivery_incomplete", "Push requires a confirmed commit")
                    })?;
                if commit.revision != record.revision {
                    return Err(error(
                        "delivery_incomplete",
                        "Push revision does not match the confirmed commit",
                    ));
                }
            }
            "ci" => {
                let ci = record.ci.as_ref().ok_or_else(|| {
                    error(
                        "invalid_content",
                        "Confirmed CI record requires ci_observation",
                    )
                })?;
                let confirmed = records
                    .iter()
                    .rev()
                    .find(|item| {
                        matches!(item.kind.as_str(), "commit" | "push")
                            && item.status == "confirmed"
                    })
                    .map(|item| item.revision.clone());
                let expected = match confirmed {
                    Some(revision) => revision,
                    None => expected_chain(ctx, &approval)?.1,
                };
                if ci.revision != expected {
                    return Err(error(
                        "delivery_incomplete",
                        "CI revision does not match the confirmed effect",
                    ));
                }
            }
            _ => {}
        }
    }
    write_line(ctx, &value)?;
    Ok(record_output(&record, false))
}

fn record_output(record: &Record, idempotent: bool) -> Value {
    object(vec![
        ("record_id", Value::string(&record.id)),
        ("operation_id", Value::string(&record.operation_id)),
        ("kind", Value::string(&record.kind)),
        ("status", Value::string(&record.status)),
        ("idempotent", Value::Bool(idempotent)),
    ])
}

pub(crate) fn verify(ctx: &Ctx) -> Result<(Value, bool)> {
    let approval = preconditions(ctx, true, false)?;
    let snapshot = ctx.snapshot()?;
    let (fingerprint, chain_head) = expected_chain(ctx, &approval)?;
    if snapshot.fingerprint != fingerprint {
        return Err(error(
            "snapshot_stale",
            "Current source differs from the expected delivery snapshot",
        ));
    }
    let records = ledger(ctx)?;
    for record in &records {
        if record.approval_id != approval.id {
            return Err(error(
                "approval_stale",
                "Ledger contains records for another approval",
            ));
        }
        if matches!(record.status.as_str(), "planned" | "uncertain" | "failed") {
            return Err(error(
                "delivery_incomplete",
                format!(
                    "Delivery operation {} is {}",
                    record.operation_id, record.status
                ),
            ));
        }
    }
    let commit = records
        .iter()
        .rev()
        .find(|item| item.kind == "commit" && item.status == "confirmed");
    let push = records
        .iter()
        .rev()
        .find(|item| item.kind == "push" && item.status == "confirmed");
    if active_effects(&approval, "commit") && commit.is_none() {
        return Err(error("delivery_incomplete", "No confirmed commit record"));
    }
    if active_effects(&approval, "push") {
        let push = push.ok_or_else(|| error("delivery_incomplete", "No confirmed push record"))?;
        let remote = push
            .remote
            .as_ref()
            .ok_or_else(|| error("remote_unverified", "Push lacks a remote observation"))?;
        if remote.remote != approval.remote
            || remote.reference != approval.reference
            || remote.revision != push.revision
        {
            return Err(error(
                "remote_unverified",
                "Push remote observation does not match the approval",
            ));
        }
        if let Some(commit) = commit
            && commit.revision != push.revision
        {
            return Err(error(
                "delivery_incomplete",
                "Push revision does not match the commit",
            ));
        }
    }
    let expected_revision = records
        .iter()
        .rev()
        .find(|item| matches!(item.kind.as_str(), "commit" | "push") && item.status == "confirmed")
        .map(|item| item.revision.clone())
        .unwrap_or(chain_head);
    for record in records.iter().filter(|item| item.kind == "ci") {
        let ci = record
            .ci
            .as_ref()
            .ok_or_else(|| error("delivery_incomplete", "A CI record lacks ci_observation"))?;
        if ci.conclusion != "success" {
            return Err(error(
                "delivery_incomplete",
                "A present CI record is not successful",
            ));
        }
        if ci.revision != expected_revision {
            return Err(error(
                "delivery_incomplete",
                "CI revision does not match the confirmed effect",
            ));
        }
    }
    Ok((
        object(vec![
            ("run_id", Value::string(&ctx.run_id)),
            ("approval_id", Value::string(&approval.id)),
            ("verified", Value::Bool(true)),
            (
                "commit",
                match commit {
                    Some(record) => Value::string(&record.revision),
                    None => Value::Null,
                },
            ),
            (
                "push",
                match push {
                    Some(record) => Value::string(&record.revision),
                    None => Value::Null,
                },
            ),
            (
                "snapshot",
                object(vec![
                    ("fingerprint", Value::string(&snapshot.fingerprint)),
                    ("head", Value::string(&snapshot.head)),
                ]),
            ),
        ]),
        false,
    ))
}
