//! Immutable approval records and the active-authority chain.

use super::{
    Ctx, Result, create_dir_safe, expect_fields, id_field, is_hash, is_identifier, object,
    parse_snapshot, require_fingerprint, string_array, text_field, timestamp_field,
    validate_relative,
};
use crate::run_state::{self, error};
use crate::strict_json::Value;
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;

const EFFECTS: [&str; 4] = ["consolidate", "archive", "commit", "push"];
const DECISIONS: [&str; 3] = ["accepted", "rejected", "cancelled"];

#[derive(Clone)]
#[allow(dead_code)]
pub(crate) struct Cancellation {
    pub reason: String,
    pub partial_effects: Vec<String>,
    pub recovery_decision: String,
    pub resolution: String,
}

#[derive(Clone)]
pub(crate) struct Approval {
    pub id: String,
    pub decision: String,
    pub effects: Vec<String>,
    pub paths: Vec<String>,
    pub branch: String,
    pub remote: String,
    pub reference: String,
    pub reviewed_fingerprint: String,
    pub reviewed_head: String,
    pub supersedes: Option<String>,
    pub cancellation: Option<Cancellation>,
    pub value: Value,
}

fn allowed_effect(value: &str) -> bool {
    EFFECTS.contains(&value)
}

fn parse_record(ctx: &Ctx, value: &Value, label: &str) -> Result<Approval> {
    expect_fields(
        value,
        &[
            "schema_version",
            "approval_id",
            "run_id",
            "change_id",
            "decision",
            "authority",
            "reviewed_snapshot",
            "effects",
            "paths",
            "branch",
            "remote",
            "ref",
            "evidence",
            "recorded_at",
        ],
        &["supersedes", "cancellation"],
        label,
        "invalid_content",
    )?;
    if value.get("schema_version").and_then(Value::as_u64) != Some(1) {
        return Err(error("invalid_content", "Unsupported approval schema"));
    }
    let id = id_field(value, "approval_id", label)?;
    if text_field(value, "run_id", label)? != ctx.run_id {
        return Err(error(
            "invalid_content",
            "Approval run_id does not match the run",
        ));
    }
    if text_field(value, "change_id", label)? != ctx.run_id {
        return Err(error(
            "invalid_content",
            "Approval change_id does not match the change",
        ));
    }
    let decision = text_field(value, "decision", label)?;
    if !DECISIONS.contains(&decision.as_str()) {
        return Err(error("invalid_content", "Invalid approval decision"));
    }
    text_field(value, "authority", label)?;
    let reviewed = value
        .get("reviewed_snapshot")
        .ok_or_else(|| error("invalid_content", "Missing reviewed_snapshot"))?;
    let (reviewed_fingerprint, reviewed_head) = parse_snapshot(reviewed, "reviewed_snapshot")?;

    let effects = string_array(value.get("effects"), "effects")?;
    for effect in &effects {
        if !allowed_effect(effect) {
            return Err(error(
                "invalid_content",
                format!("Unknown effect: {effect}"),
            ));
        }
    }
    if decision != "accepted" && !effects.is_empty() {
        return Err(error(
            "authority_denied",
            "Only an accepted approval may authorize effects",
        ));
    }

    let raw_paths = string_array(value.get("paths"), "paths")?;
    if raw_paths.is_empty() {
        return Err(error("invalid_content", "Approval paths must not be empty"));
    }
    let mut paths = Vec::new();
    for path in raw_paths {
        let prefix = super::normalize_prefix(&path)?;
        paths.push(prefix);
    }
    let branch = text_field(value, "branch", label)?;
    let remote = value
        .get("remote")
        .and_then(Value::as_str)
        .ok_or_else(|| error("invalid_content", "Invalid remote in approval"))?
        .to_owned();
    let reference = value
        .get("ref")
        .and_then(Value::as_str)
        .ok_or_else(|| error("invalid_content", "Invalid ref in approval"))?
        .to_owned();
    let needs_remote = effects.iter().any(|e| e == "commit" || e == "push");
    if needs_remote {
        if remote.trim().is_empty() {
            return Err(error(
                "invalid_content",
                "remote is required for commit/push",
            ));
        }
        if !reference.starts_with("refs/") {
            return Err(error("invalid_content", "ref must be a full refs/ name"));
        }
    }
    if branch.trim().is_empty() {
        return Err(error("invalid_content", "branch must not be empty"));
    }

    let evidence = string_array(value.get("evidence"), "evidence")?;
    for reference in &evidence {
        super::managed_file(&ctx.root, reference, "approval evidence")?;
    }
    timestamp_field(value, "recorded_at", label)?;

    let supersedes = match value.get("supersedes") {
        None | Some(Value::Null) => None,
        Some(item) => {
            let id = item
                .as_str()
                .filter(|s| is_identifier(s))
                .ok_or_else(|| error("invalid_content", "Invalid supersedes"))?;
            Some(id.to_owned())
        }
    };

    let cancellation = match value.get("cancellation") {
        None | Some(Value::Null) => None,
        Some(item) => {
            expect_fields(
                item,
                &[
                    "reason",
                    "partial_effects",
                    "recovery_decision",
                    "resolution",
                ],
                &[],
                "cancellation",
                "invalid_content",
            )?;
            let reason = text_field(item, "reason", "cancellation")?;
            let partial_effects = string_array(item.get("partial_effects"), "partial_effects")?;
            let recovery_decision = text_field(item, "recovery_decision", "cancellation")?;
            let resolution = text_field(item, "resolution", "cancellation")?;
            if !matches!(resolution.as_str(), "pending" | "resolved") {
                return Err(error("invalid_content", "Invalid cancellation resolution"));
            }
            Some(Cancellation {
                reason,
                partial_effects,
                recovery_decision,
                resolution,
            })
        }
    };
    if decision == "cancelled" && cancellation.is_none() {
        return Err(error("invalid_content", "cancelled requires cancellation"));
    }
    if decision != "cancelled" && cancellation.is_some() {
        return Err(error(
            "invalid_content",
            "cancellation is only valid when cancelled",
        ));
    }

    Ok(Approval {
        id,
        decision,
        effects,
        paths,
        branch,
        remote,
        reference,
        reviewed_fingerprint,
        reviewed_head,
        supersedes,
        cancellation,
        value: value.clone(),
    })
}

pub(crate) fn all(ctx: &Ctx) -> Result<BTreeMap<String, Approval>> {
    let dir = ctx.approvals_dir();
    super::require_real_dir(
        &ctx.root,
        &format!("docs/agents/runs/{}/approvals", ctx.run_id),
    )?;
    let mut out = BTreeMap::new();
    let entries = match fs::read_dir(&dir) {
        Ok(entries) => entries,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(out),
        Err(e) => return Err(super::io_error(&dir, e)),
    };
    for entry in entries {
        let entry = entry.map_err(|e| super::io_error(&dir, e))?;
        let path = entry.path();
        let name = entry.file_name();
        let name = name.to_string_lossy();
        if !name.ends_with(".json") {
            continue;
        }
        let metadata = fs::symlink_metadata(&path).map_err(|e| super::io_error(&path, e))?;
        if metadata.file_type().is_symlink()
            || !metadata.is_file()
            || !crate::platform::single_link_path(&path, &metadata)
                .map_err(|e| error("unsafe_path", e.0))?
        {
            return Err(error("unsafe_path", "Refusing unsafe approval file"));
        }
        let bytes = fs::read(&path).map_err(|e| super::io_error(&path, e))?;
        let value = crate::strict_json::parse(&bytes)
            .map_err(|e| error("invalid_content", format!("{}: {}", path.display(), e.0)))?;
        let record = parse_record(ctx, &value, &path.display().to_string())?;
        if record.id != name.trim_end_matches(".json") {
            return Err(error(
                "invalid_content",
                "Approval file name does not match approval_id",
            ));
        }
        if out.insert(record.id.clone(), record).is_some() {
            return Err(error("approval_conflict", "Duplicate approval ID"));
        }
    }
    Ok(out)
}

pub(crate) fn active(ctx: &Ctx) -> Result<Option<Approval>> {
    let records = all(ctx)?;
    let mut superseded: BTreeSet<String> = BTreeSet::new();
    for record in records.values() {
        if let Some(target) = &record.supersedes {
            let target_record = records.get(target).ok_or_else(|| {
                error(
                    "approval_conflict",
                    format!("supersedes references missing approval {target}"),
                )
            })?;
            if target_record.decision == "cancelled" {
                return Err(error(
                    "approval_conflict",
                    "A cancelled approval is terminal and cannot be superseded",
                ));
            }
            if target_record.decision != "accepted" {
                return Err(error(
                    "approval_conflict",
                    "Only an accepted approval can be superseded",
                ));
            }
            if target == &record.id {
                return Err(error("approval_conflict", "Approval supersedes itself"));
            }
            superseded.insert(target.clone());
        }
    }
    for record in records.values() {
        let mut seen: BTreeSet<&str> = BTreeSet::new();
        let mut current = record;
        while let Some(target) = &current.supersedes {
            if !seen.insert(target.as_str()) {
                return Err(error("approval_conflict", "Supersedes cycle"));
            }
            current = records
                .get(target)
                .ok_or_else(|| error("approval_conflict", "Broken supersedes chain"))?;
        }
    }
    let candidates: Vec<&Approval> = records
        .values()
        .filter(|record| {
            !superseded.contains(&record.id)
                && matches!(record.decision.as_str(), "accepted" | "cancelled")
        })
        .collect();
    match candidates.len() {
        0 => Ok(None),
        1 => Ok(Some(candidates[0].clone())),
        _ => Err(error(
            "approval_conflict",
            "More than one active approval exists",
        )),
    }
}

pub(crate) fn load(ctx: &Ctx, id: &str) -> Result<Approval> {
    if !is_identifier(id) {
        return Err(error("approval_missing", "Invalid approval ID"));
    }
    super::require_real_dir(
        &ctx.root,
        &format!("docs/agents/runs/{}/approvals", ctx.run_id),
    )?;
    let path = ctx.approvals_dir().join(format!("{id}.json"));
    if !path.is_file() {
        return Err(error(
            "approval_missing",
            format!("Approval does not exist: {id}"),
        ));
    }
    let bytes = fs::read(&path).map_err(|e| super::io_error(&path, e))?;
    let value = crate::strict_json::parse(&bytes).map_err(|e| error("invalid_content", e.0))?;
    parse_record(ctx, &value, &path.display().to_string())
}

pub(crate) fn authorize(approval: &Approval, effect: &str, paths: &[&str]) -> Result<()> {
    if approval.decision != "accepted" {
        return Err(error(
            "authority_denied",
            "Approval does not authorize effects",
        ));
    }
    if !approval.effects.iter().any(|granted| granted == effect) {
        return Err(error(
            "authority_denied",
            format!("Approval does not grant {effect}"),
        ));
    }
    authorize_paths(approval, paths)
}

pub(crate) fn authorize_paths(approval: &Approval, paths: &[&str]) -> Result<()> {
    for path in paths {
        let normalized = super::normalize_prefix(path)?;
        let allowed = approval
            .paths
            .iter()
            .any(|prefix| normalized == *prefix || normalized.starts_with(&format!("{prefix}/")));
        if !allowed {
            return Err(error(
                "scope_denied",
                format!("Path outside the approved scope: {path}"),
            ));
        }
    }
    Ok(())
}

fn change_files(ctx: &Ctx) -> Result<()> {
    let dir = ctx.change_dir();
    if !dir.is_dir() {
        return Err(error(
            "change_not_found",
            format!("Change does not exist: {}", ctx.run_id),
        ));
    }
    for required in [
        "change.md",
        "product.md",
        "project.md",
        "production.md",
        "proof.md",
        "process.md",
    ] {
        if !dir.join(required).is_file() {
            return Err(error(
                "change_not_found",
                format!("Required change record is missing: {required}"),
            ));
        }
    }
    Ok(())
}

fn write(ctx: &Ctx, approval: &Approval) -> Result<()> {
    create_dir_safe(&ctx.root, "docs/agents/runs")?;
    let path = ctx.approvals_dir().join(format!("{}.json", approval.id));
    if path.exists() {
        let bytes = fs::read(&path).map_err(|e| super::io_error(&path, e))?;
        let existing = crate::strict_json::parse(&bytes)
            .map_err(|_| error("approval_conflict", "Existing approval is invalid"))?;
        if existing == approval.value {
            return Ok(());
        }
        return Err(error(
            "approval_conflict",
            "Approval ID exists with different bytes",
        ));
    }
    create_dir_safe(
        &ctx.root,
        &format!("docs/agents/runs/{}/approvals", ctx.run_id),
    )?;
    run_state::atomic_write(&path, &approval.value)
}

pub(crate) fn approve(ctx: &Ctx, input: &Path) -> Result<Value> {
    let _lock = run_state::Lock::acquire(&ctx.run_dir.join("run.json"))?;
    change_files(ctx)?;
    let value = super::parse_input(input, "invalid_content")?;
    let approval = parse_record(ctx, &value, "approval")?;
    if approval.decision == "cancelled" {
        return Err(error(
            "invalid_content",
            "Use change cancel to record a cancellation",
        ));
    }
    let snapshot = ctx.snapshot()?;
    require_fingerprint(
        &snapshot,
        &approval.reviewed_fingerprint,
        Some(&approval.reviewed_head),
    )?;
    let active = active(ctx)?;
    if approval.decision == "accepted" {
        match &active {
            Some(current) if current.decision == "cancelled" => {
                return Err(error(
                    "approval_conflict",
                    "A cancelled approval closes this change identity",
                ));
            }
            Some(current) => {
                if approval.supersedes.as_deref() != Some(current.id.as_str()) {
                    return Err(error(
                        "approval_conflict",
                        "Accepted approval must supersede the active accepted record",
                    ));
                }
            }
            None => {
                if approval.supersedes.is_some() {
                    return Err(error(
                        "approval_conflict",
                        "No active approval to supersede",
                    ));
                }
            }
        }
    } else if approval.supersedes.is_some() {
        return Err(error(
            "approval_conflict",
            "A rejected approval does not supersede an active record",
        ));
    }
    write(ctx, &approval)?;
    Ok(object(vec![
        ("approval_id", Value::string(&approval.id)),
        ("decision", Value::string(&approval.decision)),
        ("run_id", Value::string(&ctx.run_id)),
        (
            "path",
            Value::string(format!(
                "docs/agents/runs/{}/approvals/{}.json",
                ctx.run_id, approval.id
            )),
        ),
        (
            "reviewed_snapshot",
            object(vec![
                ("fingerprint", Value::string(&approval.reviewed_fingerprint)),
                ("head", Value::string(&approval.reviewed_head)),
            ]),
        ),
    ]))
}

pub(crate) fn cancel(ctx: &Ctx, input: &Path) -> Result<Value> {
    let _lock = run_state::Lock::acquire(&ctx.run_dir.join("run.json"))?;
    change_files(ctx)?;
    let value = super::parse_input(input, "invalid_content")?;
    let approval = parse_record(ctx, &value, "approval")?;
    if approval.decision != "cancelled" {
        return Err(error(
            "invalid_content",
            "change cancel requires decision: cancelled",
        ));
    }
    let snapshot = ctx.snapshot()?;
    require_fingerprint(
        &snapshot,
        &approval.reviewed_fingerprint,
        Some(&approval.reviewed_head),
    )?;
    let active = active(ctx)?;
    match &active {
        Some(current) if current.decision == "cancelled" => {
            return Err(error(
                "approval_conflict",
                "A cancelled approval is already terminal",
            ));
        }
        Some(current) => {
            if approval.supersedes.as_deref() != Some(current.id.as_str()) {
                return Err(error(
                    "approval_conflict",
                    "Cancellation must supersede the active accepted record",
                ));
            }
        }
        None => {
            if approval.supersedes.is_some() {
                return Err(error(
                    "approval_conflict",
                    "No active approval to supersede",
                ));
            }
        }
    }
    write(ctx, &approval)?;
    Ok(object(vec![
        ("approval_id", Value::string(&approval.id)),
        ("decision", Value::string("cancelled")),
        ("run_id", Value::string(&ctx.run_id)),
        (
            "resolution",
            Value::string(
                approval
                    .cancellation
                    .as_ref()
                    .map(|c| c.resolution.clone())
                    .unwrap_or_else(|| "pending".to_owned()),
            ),
        ),
    ]))
}

#[allow(dead_code)]
pub(crate) fn effects_match(approval: &Approval, effects: &[&str]) -> bool {
    effects
        .iter()
        .all(|effect| approval.effects.iter().any(|granted| granted == effect))
}

#[allow(dead_code)]
pub(crate) fn is_hash_field(value: &str) -> bool {
    is_hash(value)
}

#[allow(dead_code)]
pub(crate) fn relative(path: &str) -> Result<()> {
    validate_relative(path)
}
