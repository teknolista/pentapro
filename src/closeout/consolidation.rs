//! Loss-aware consolidation plans: staged files, declared IDs and journaled apply.

use super::{
    Ctx, Result, create_dir_safe, expect_fields, id_field, is_hash, object, parse_input,
    read_managed, require_fingerprint, sha256, string_array, text_field,
};
use crate::run_state::{self, error};
use crate::strict_json::Value;
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone)]
pub(crate) struct FilePlan {
    pub target: String,
    pub operation: String,
    pub base: Option<String>,
    pub staged: String,
    pub final_hash: String,
    pub pattern: String,
    pub base_ids: Vec<String>,
    pub final_ids: Vec<String>,
    pub removed: Vec<(String, String)>,
}

#[derive(Clone)]
pub(crate) struct Plan {
    pub id: String,
    pub run_id: String,
    pub change_id: String,
    pub approval_id: String,
    pub files: Vec<FilePlan>,
    pub value: Value,
}

fn parse_removed(value: Option<&Value>) -> Result<Vec<(String, String)>> {
    let items = value
        .and_then(Value::as_array)
        .ok_or_else(|| error("plan_invalid", "Invalid removed_ids"))?;
    let mut out = Vec::with_capacity(items.len());
    for item in items {
        expect_fields(
            item,
            &["id", "reason"],
            &[],
            "removed_ids entry",
            "plan_invalid",
        )?;
        let id = text_field(item, "id", "removed_ids entry")?;
        let reason = text_field(item, "reason", "removed_ids entry")?;
        if !reason.trim().is_empty() {
            out.push((id, reason));
        }
    }
    let unique: BTreeSet<&str> = out.iter().map(|(id, _)| id.as_str()).collect();
    if unique.len() != out.len() {
        return Err(error("plan_invalid", "Duplicate removed ID"));
    }
    Ok(out)
}

fn parse_file(value: &Value) -> Result<FilePlan> {
    expect_fields(
        value,
        &[
            "target",
            "operation",
            "staged_path",
            "final_sha256",
            "id_pattern",
            "base_ids",
            "final_ids",
            "removed_ids",
        ],
        &["base_sha256"],
        "consolidation file",
        "plan_invalid",
    )?;
    let target = text_field(value, "target", "consolidation file")?;
    super::validate_relative(&target)?;
    let operation = text_field(value, "operation", "consolidation file")?;
    if !matches!(operation.as_str(), "add" | "modify") {
        return Err(error("plan_invalid", "operation must be add or modify"));
    }
    let staged = text_field(value, "staged_path", "consolidation file")?;
    super::validate_relative(&staged)?;
    let final_hash = text_field(value, "final_sha256", "consolidation file")?;
    if !is_hash(&final_hash) {
        return Err(error("plan_invalid", "Invalid final_sha256"));
    }
    let base = match value.get("base_sha256") {
        None | Some(Value::Null) => None,
        Some(item) => {
            let hash = item
                .as_str()
                .filter(|value| is_hash(value))
                .ok_or_else(|| error("plan_invalid", "Invalid base_sha256"))?;
            Some(hash.to_owned())
        }
    };
    if operation == "modify" && base.is_none() {
        return Err(error("plan_invalid", "modify requires base_sha256"));
    }
    if operation == "add" && base.is_some() {
        return Err(error("plan_invalid", "add must not declare base_sha256"));
    }
    let pattern = text_field(value, "id_pattern", "consolidation file")?;
    let base_ids = string_array(value.get("base_ids"), "base_ids")?;
    let final_ids = string_array(value.get("final_ids"), "final_ids")?;
    let removed = parse_removed(value.get("removed_ids"))?;
    Ok(FilePlan {
        target,
        operation,
        base,
        staged,
        final_hash,
        pattern,
        base_ids,
        final_ids,
        removed,
    })
}

pub(crate) fn parse_plan(value: &Value) -> Result<Plan> {
    expect_fields(
        value,
        &[
            "schema_version",
            "plan_id",
            "run_id",
            "change_id",
            "approval_id",
            "files",
        ],
        &[],
        "consolidation plan",
        "plan_invalid",
    )?;
    if value.get("schema_version").and_then(Value::as_u64) != Some(1) {
        return Err(error("plan_invalid", "Unsupported plan schema"));
    }
    let files = value
        .get("files")
        .and_then(Value::as_array)
        .ok_or_else(|| error("plan_invalid", "Invalid files"))?;
    if files.is_empty() {
        return Err(error("plan_invalid", "Plan has no files"));
    }
    let mut parsed = Vec::with_capacity(files.len());
    for file in files {
        parsed.push(parse_file(file)?);
    }
    Ok(Plan {
        id: id_field(value, "plan_id", "consolidation plan")?,
        run_id: text_field(value, "run_id", "consolidation plan")?,
        change_id: text_field(value, "change_id", "consolidation plan")?,
        approval_id: text_field(value, "approval_id", "consolidation plan")?,
        files: parsed,
        value: value.clone(),
    })
}

pub(crate) fn validate_ids(
    target: &str,
    before: &str,
    after: &str,
    pattern: &str,
    base_ids: &[String],
    final_ids: &[String],
    removed: &[(String, String)],
) -> Result<()> {
    let base_set = super::extraction(pattern, before)?;
    let final_set = super::extraction(pattern, after)?;
    let declared_base: BTreeSet<String> = base_ids.iter().cloned().collect();
    let declared_final: BTreeSet<String> = final_ids.iter().cloned().collect();
    if base_set != declared_base {
        return Err(error(
            "plan_invalid",
            format!("base_ids do not match the ID pattern in {target}"),
        ));
    }
    if final_set != declared_final {
        return Err(error(
            "plan_invalid",
            format!("final_ids do not match the staged content of {target}"),
        ));
    }
    let removed_set: BTreeSet<&str> = removed.iter().map(|(id, _)| id.as_str()).collect();
    for id in &base_set {
        if !final_set.contains(id) && !removed_set.contains(id.as_str()) {
            return Err(error(
                "id_lost",
                format!("Base ID {id} is missing from {target} without a removal"),
            ));
        }
    }
    for (id, reason) in removed {
        if reason.trim().is_empty() {
            return Err(error("plan_invalid", "Removed ID requires a reason"));
        }
        if !base_set.contains(id) {
            return Err(error(
                "plan_invalid",
                format!("Removed ID {id} was not declared in base_ids"),
            ));
        }
        if final_set.contains(id) {
            return Err(error(
                "plan_invalid",
                format!("Removed ID {id} is still present in the staged content"),
            ));
        }
    }
    Ok(())
}

fn staged_prefix(ctx: &Ctx) -> String {
    format!("docs/agents/runs/{}/closeout/staged/", ctx.run_id)
}

pub(crate) fn read_staged(ctx: &Ctx, path: &str) -> Result<Vec<u8>> {
    if !path.starts_with(&staged_prefix(ctx)) {
        return Err(error(
            "plan_invalid",
            "Staged files must live under the run closeout/staged area",
        ));
    }
    read_managed(&ctx.root, path, "staged file")
}

pub(crate) fn plan_path(ctx: &Ctx, id: &str) -> std::path::PathBuf {
    ctx.plans_dir().join(format!("{id}.json"))
}

pub(crate) fn check_plan(ctx: &Ctx, id: &str, value: &Value) -> Result<()> {
    super::require_real_dir(
        &ctx.root,
        &format!("docs/agents/runs/{}/closeout/plans", ctx.run_id),
    )?;
    let path = plan_path(ctx, id);
    if !path.exists() {
        return Ok(());
    }
    let stored = super::parse_input(&path, "plan_conflict")?;
    if &stored == value {
        return Ok(());
    }
    Err(error(
        "plan_conflict",
        "Plan ID exists with different bytes",
    ))
}

fn store_plan(ctx: &Ctx, plan: &Plan) -> Result<()> {
    super::require_real_dir(
        &ctx.root,
        &format!("docs/agents/runs/{}/closeout/plans", ctx.run_id),
    )?;
    let path = plan_path(ctx, &plan.id);
    if path.exists() {
        let value = super::parse_input(&path, "plan_conflict")?;
        if value == plan.value {
            return Ok(());
        }
        return Err(error(
            "plan_conflict",
            "Plan ID exists with different bytes",
        ));
    }
    create_dir_safe(
        &ctx.root,
        &format!("docs/agents/runs/{}/closeout/plans", ctx.run_id),
    )?;
    run_state::atomic_write(&path, &plan.value)
}

fn output(journal: &super::transaction::Journal) -> Value {
    object(vec![
        ("plan_id", Value::string(&journal.plan_id)),
        ("transaction_id", Value::string(&journal.id)),
        ("kind", Value::string(&journal.kind)),
        ("status", Value::string(&journal.status)),
        (
            "result_snapshot",
            match &journal.result {
                Some((fingerprint, head)) => object(vec![
                    ("fingerprint", Value::string(fingerprint)),
                    ("head", Value::string(head)),
                ]),
                None => Value::Null,
            },
        ),
        (
            "files",
            Value::Array(
                journal
                    .files
                    .iter()
                    .map(|file| {
                        object(vec![
                            ("target", Value::string(&file.target)),
                            ("applied", Value::Bool(file.applied)),
                        ])
                    })
                    .collect(),
            ),
        ),
    ])
}

pub(crate) fn consolidate(ctx: &Ctx, input: &std::path::Path) -> Result<Value> {
    let _lock = run_state::Lock::acquire(&ctx.run_dir.join("run.json"))?;
    let value = parse_input(input, "plan_invalid")?;
    let plan = parse_plan(&value)?;
    if plan.run_id != ctx.run_id || plan.change_id != ctx.run_id {
        return Err(error(
            "plan_invalid",
            "Plan identity does not match the run",
        ));
    }
    let approval = super::approval::active(ctx)?
        .ok_or_else(|| error("approval_missing", "No active approval"))?;
    if approval.id != plan.approval_id {
        return Err(error(
            "approval_stale",
            "Plan references an approval that is not active",
        ));
    }
    super::approval::authorize(&approval, "consolidate", &[])?;
    super::require_no_blockers(ctx)?;
    check_plan(ctx, &plan.id, &plan.value)?;

    if super::transaction::journal_path(ctx, &plan.id).exists() {
        let existing = super::transaction::load(ctx, &plan.id)?;
        if existing.kind != "consolidate" || existing.plan_id != plan.id {
            return Err(error("plan_conflict", "Transaction kind or plan differs"));
        }
        if existing.status == "complete" {
            return Ok(output(&existing));
        }
        return Err(error(
            "transaction_conflict",
            format!(
                "Transaction {} is {}; use closeout recover",
                existing.id, existing.status
            ),
        ));
    }

    let snapshot = ctx.snapshot()?;
    require_fingerprint(
        &snapshot,
        &approval.reviewed_fingerprint,
        Some(&approval.reviewed_head),
    )?;

    let planned: BTreeSet<String> = plan.files.iter().map(|file| file.target.clone()).collect();
    let mut seen_targets: BTreeSet<String> = BTreeSet::new();
    let mut files = Vec::new();
    let mut staged_bytes: BTreeMap<String, Vec<u8>> = BTreeMap::new();
    let staged_root = staged_prefix(ctx);
    for file in &plan.files {
        if !seen_targets.insert(file.target.clone()) {
            return Err(error("plan_invalid", "Duplicate target"));
        }
        if file.target.starts_with("docs/agents/runs/") {
            return Err(error("plan_invalid", "Run records cannot be targets"));
        }
        super::approval::authorize(&approval, "consolidate", &[&file.target])?;
        if !file.staged.starts_with(&staged_root) {
            return Err(error(
                "plan_invalid",
                "Staged files must live under the run closeout/staged area",
            ));
        }
        let staged = read_staged(ctx, &file.staged)?;
        if sha256(&staged) != file.final_hash {
            return Err(error(
                "baseline_changed",
                format!("Staged hash mismatch: {}", file.staged),
            ));
        }
        let before = if file.operation == "add" {
            if ctx.root.join(&file.target).exists() {
                return Err(error(
                    "plan_invalid",
                    format!("Add target already exists: {}", file.target),
                ));
            }
            Vec::new()
        } else {
            let current = super::read_managed(&ctx.root, &file.target, "target")?;
            let current_hash = sha256(&current);
            if file.base.as_deref() != Some(current_hash.as_str()) {
                return Err(error(
                    "baseline_changed",
                    format!("Base hash mismatch: {}", file.target),
                ));
            }
            current
        };
        let before_text = String::from_utf8(before).map_err(|_| {
            error(
                "invalid_content",
                format!("Non-UTF-8 target: {}", file.target),
            )
        })?;
        let after_text = String::from_utf8(staged.clone()).map_err(|_| {
            error(
                "invalid_content",
                format!("Non-UTF-8 staged file: {}", file.staged),
            )
        })?;
        validate_ids(
            &file.target,
            &before_text,
            &after_text,
            &file.pattern,
            &file.base_ids,
            &file.final_ids,
            &file.removed,
        )?;
        let unresolved = super::links_with(
            &after_text,
            &file.target,
            &ctx.root,
            &planned,
            &BTreeSet::new(),
        );
        if !unresolved.is_empty() {
            return Err(error(
                "link_unresolved",
                format!(
                    "Unresolved links in {}: {}",
                    file.target,
                    unresolved.join(", ")
                ),
            ));
        }
        staged_bytes.insert(file.target.clone(), staged);
        files.push(file.clone());
    }

    store_plan(ctx, &plan)?;
    super::transaction::prepare(ctx, &plan.id)?;
    let mut journal_files = Vec::new();
    for (index, file) in files.iter().enumerate() {
        let backup = if file.operation == "modify" {
            let current = super::read_managed(&ctx.root, &file.target, "target")?;
            Some(super::transaction::capture(
                ctx, &plan.id, "backups", index, &current,
            )?)
        } else {
            None
        };
        let staged = super::transaction::capture(
            ctx,
            &plan.id,
            "staged",
            index,
            &staged_bytes[&file.target],
        )?;
        journal_files.push(super::transaction::JournalFile {
            target: file.target.clone(),
            source: None,
            action: file.operation.clone(),
            backup,
            staged,
            before: file.base.clone(),
            after: file.final_hash.clone(),
            applied: false,
        });
    }
    let mut journal =
        super::transaction::create(ctx, "consolidate", &plan.id, &approval.id, journal_files)?;
    crate::tx_fault::crash("after-journal".to_owned());
    if let Err(failure) = (|| {
        super::transaction::begin(ctx, &mut journal)?;
        super::transaction::apply_remaining(ctx, &mut journal)?;
        super::transaction::verify_target_links(ctx, &journal)?;
        super::transaction::finish(ctx, &mut journal)
    })() {
        super::transaction::mark_failed(ctx, &mut journal);
        return Err(failure);
    }
    Ok(output(&journal))
}
