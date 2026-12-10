//! Collision-safe archive plans with explicit dates, link checks and recovery.

use super::{
    ARCHIVE, CHANGES, Ctx, Result, create_dir_safe, expect_fields, id_field, is_hash, object,
    parse_input, read_managed, require_fingerprint, sha256, string_array, text_field,
    validate_relative,
};
use crate::run_state::{self, error};
use crate::strict_json::Value;
use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

#[derive(Clone)]
struct MovePlan {
    source: String,
    target: String,
    staged: String,
    source_hash: String,
    target_hash: String,
}

#[derive(Clone)]
struct UpdatePlan {
    target: String,
    staged: String,
    base: String,
    final_hash: String,
    pattern: String,
    base_ids: Vec<String>,
    final_ids: Vec<String>,
    removed: Vec<(String, String)>,
}

#[derive(Clone)]
pub(crate) struct Plan {
    id: String,
    run_id: String,
    change_id: String,
    approval_id: String,
    date: String,
    disposition: String,
    moves: Vec<MovePlan>,
    updates: Vec<UpdatePlan>,
    value: Value,
}

fn parse_move(value: &Value) -> Result<MovePlan> {
    expect_fields(
        value,
        &[
            "action",
            "source",
            "target",
            "staged_path",
            "source_sha256",
            "target_sha256",
        ],
        &[],
        "archive move",
        "plan_invalid",
    )?;
    let source = text_field(value, "source", "archive move")?;
    let target = text_field(value, "target", "archive move")?;
    let staged = text_field(value, "staged_path", "archive move")?;
    validate_relative(&source)?;
    validate_relative(&target)?;
    validate_relative(&staged)?;
    let source_hash = text_field(value, "source_sha256", "archive move")?;
    let target_hash = text_field(value, "target_sha256", "archive move")?;
    if !is_hash(&source_hash) || !is_hash(&target_hash) {
        return Err(error("plan_invalid", "Invalid archive hash"));
    }
    Ok(MovePlan {
        source,
        target,
        staged,
        source_hash,
        target_hash,
    })
}

fn parse_update(value: &Value) -> Result<UpdatePlan> {
    expect_fields(
        value,
        &[
            "action",
            "target",
            "staged_path",
            "base_sha256",
            "final_sha256",
            "id_pattern",
            "base_ids",
            "final_ids",
            "removed_ids",
        ],
        &[],
        "archive update",
        "plan_invalid",
    )?;
    let target = text_field(value, "target", "archive update")?;
    let staged = text_field(value, "staged_path", "archive update")?;
    validate_relative(&target)?;
    validate_relative(&staged)?;
    let base = text_field(value, "base_sha256", "archive update")?;
    let final_hash = text_field(value, "final_sha256", "archive update")?;
    if !is_hash(&base) || !is_hash(&final_hash) {
        return Err(error("plan_invalid", "Invalid archive hash"));
    }
    let pattern = text_field(value, "id_pattern", "archive update")?;
    let base_ids = string_array(value.get("base_ids"), "base_ids")?;
    let final_ids = string_array(value.get("final_ids"), "final_ids")?;
    let removed = parse_removed(value.get("removed_ids"))?;
    Ok(UpdatePlan {
        target,
        staged,
        base,
        final_hash,
        pattern,
        base_ids,
        final_ids,
        removed,
    })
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
        out.push((
            text_field(item, "id", "removed_ids entry")?,
            text_field(item, "reason", "removed_ids entry")?,
        ));
    }
    let unique: std::collections::BTreeSet<&str> = out.iter().map(|(id, _)| id.as_str()).collect();
    if unique.len() != out.len() {
        return Err(error("plan_invalid", "Duplicate removed ID"));
    }
    Ok(out)
}

fn parse_plan(value: &Value) -> Result<Plan> {
    expect_fields(
        value,
        &[
            "schema_version",
            "plan_id",
            "run_id",
            "change_id",
            "approval_id",
            "date",
            "disposition",
            "files",
        ],
        &[],
        "archive plan",
        "plan_invalid",
    )?;
    if value.get("schema_version").and_then(Value::as_u64) != Some(1) {
        return Err(error("plan_invalid", "Unsupported plan schema"));
    }
    let date = text_field(value, "date", "archive plan")?;
    if !valid_date(&date) {
        return Err(error("plan_invalid", "date must be a valid YYYY-MM-DD"));
    }
    let disposition = text_field(value, "disposition", "archive plan")?;
    if !matches!(disposition.as_str(), "completed" | "cancelled") {
        return Err(error("plan_invalid", "Invalid disposition"));
    }
    let files = value
        .get("files")
        .and_then(Value::as_array)
        .ok_or_else(|| error("plan_invalid", "Invalid files"))?;
    if files.is_empty() {
        return Err(error("plan_invalid", "Plan has no files"));
    }
    let mut moves = Vec::new();
    let mut updates = Vec::new();
    for file in files {
        let action = file
            .get("action")
            .and_then(Value::as_str)
            .ok_or_else(|| error("plan_invalid", "Missing action"))?;
        match action {
            "move" => moves.push(parse_move(file)?),
            "update" => updates.push(parse_update(file)?),
            _ => return Err(error("plan_invalid", "Invalid archive action")),
        }
    }
    Ok(Plan {
        id: id_field(value, "plan_id", "archive plan")?,
        run_id: text_field(value, "run_id", "archive plan")?,
        change_id: text_field(value, "change_id", "archive plan")?,
        approval_id: text_field(value, "approval_id", "archive plan")?,
        date,
        disposition,
        moves,
        updates,
        value: value.clone(),
    })
}

fn valid_date(value: &str) -> bool {
    if value.len() != 10 {
        return false;
    }
    let parts: Vec<&str> = value.split('-').collect();
    if parts.len() != 3
        || parts[0].len() != 4
        || parts[1].len() != 2
        || parts[2].len() != 2
        || !parts
            .iter()
            .all(|part| part.bytes().all(|b| b.is_ascii_digit()))
    {
        return false;
    }
    let year: i32 = parts[0].parse().unwrap_or(0);
    let month: u32 = parts[1].parse().unwrap_or(0);
    let day: u32 = parts[2].parse().unwrap_or(0);
    if !(1..=12).contains(&month) || day == 0 {
        return false;
    }
    let leap = (year % 4 == 0 && year % 100 != 0) || year % 400 == 0;
    let days = match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if leap => 29,
        2 => 28,
        _ => 0,
    };
    day <= days
}

fn collect_files(root: &Path, relative: &str) -> Result<Vec<String>> {
    let full = root.join(relative);
    let mut out = Vec::new();
    let entries = fs::read_dir(&full).map_err(|e| super::io_error(&full, e))?;
    for entry in entries {
        let entry = entry.map_err(|e| super::io_error(&full, e))?;
        let name = entry.file_name();
        let name = name
            .to_str()
            .ok_or_else(|| error("unsafe_path", "Non-UTF-8 path"))?;
        let child = format!("{relative}/{name}");
        let metadata =
            fs::symlink_metadata(entry.path()).map_err(|e| super::io_error(&entry.path(), e))?;
        if metadata.file_type().is_symlink() {
            return Err(error("unsafe_path", format!("Symlink in change: {child}")));
        }
        if metadata.is_dir() {
            out.extend(collect_files(root, &child)?);
        } else if metadata.is_file()
            && crate::platform::single_link_path(&entry.path(), &metadata)
                .map_err(|e| error("unsafe_path", e.0))?
        {
            out.push(child);
        } else {
            return Err(error(
                "unsafe_path",
                format!("Unsupported change entry: {child}"),
            ));
        }
    }
    Ok(out)
}

fn destination(plan: &Plan) -> String {
    format!("{ARCHIVE}/{}_{}", plan.date, plan.change_id)
}

fn requires_resolved_cancellation(ctx: &Ctx, approval: &super::approval::Approval) -> Result<()> {
    if approval.decision != "cancelled" {
        return Err(error(
            "authority_denied",
            "Archive requires a cancelled decision",
        ));
    }
    let cancellation = approval
        .cancellation
        .as_ref()
        .ok_or_else(|| error("invalid_content", "Missing cancellation metadata"))?;
    if cancellation.resolution != "resolved" {
        return Err(error(
            "delivery_incomplete",
            "Cancellation resolution is pending",
        ));
    }
    if !super::transaction::unresolved(ctx)?.is_empty() {
        return Err(error(
            "transaction_uncertain",
            "An unresolved transaction blocks cancellation archival",
        ));
    }
    let records = super::delivery::ledger(ctx)?;
    if records
        .iter()
        .any(|record| matches!(record.status.as_str(), "planned" | "uncertain" | "failed"))
    {
        return Err(error(
            "delivery_incomplete",
            "An unresolved delivery operation blocks cancellation archival",
        ));
    }
    if !super::run_gate_findings(&ctx.run_record()?).is_empty() {
        return Err(error(
            "delivery_incomplete",
            "A pending required gate blocks cancellation archival",
        ));
    }
    Ok(())
}

fn store_plan(ctx: &Ctx, plan: &Plan) -> Result<()> {
    let path = super::consolidation::plan_path(ctx, &plan.id);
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
    collection_output(journal)
}

pub(crate) fn collection_output(journal: &super::transaction::Journal) -> Value {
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

pub(crate) fn archive(ctx: &Ctx, input: &Path) -> Result<Value> {
    let _lock = run_state::Lock::acquire(&ctx.run_dir.join("run.json"))?;
    let value = parse_input(input, "plan_invalid")?;
    let plan = parse_plan(&value)?;
    if plan.run_id != ctx.run_id || plan.change_id != ctx.run_id {
        return Err(error(
            "plan_invalid",
            "Plan identity does not match the run",
        ));
    }
    super::consolidation::check_plan(ctx, &plan.id, &plan.value)?;
    let approval = super::approval::active(ctx)?
        .ok_or_else(|| error("approval_missing", "No active approval"))?;
    if approval.id != plan.approval_id {
        return Err(error(
            "approval_stale",
            "Plan references an approval that is not active",
        ));
    }
    let snapshot = ctx.snapshot()?;
    super::require_no_blockers(ctx)?;

    if plan.disposition == "completed" {
        super::approval::authorize(&approval, "archive", &[])?;
        let consolidation =
            super::transaction::latest_complete(ctx, "consolidate")?.ok_or_else(|| {
                error(
                    "transaction_missing",
                    "Completed archive requires a completed consolidation",
                )
            })?;
        let result = consolidation.result.ok_or_else(|| {
            error(
                "transaction_missing",
                "Consolidation has no recorded result snapshot",
            )
        })?;
        if result.0 != snapshot.fingerprint || result.1 != snapshot.head {
            return Err(error(
                "snapshot_stale",
                "Current snapshot differs from the consolidation result",
            ));
        }
    } else {
        requires_resolved_cancellation(ctx, &approval)?;
        require_fingerprint(
            &snapshot,
            &approval.reviewed_fingerprint,
            Some(&approval.reviewed_head),
        )?;
    }

    let change_dir = format!("{CHANGES}/{}", ctx.run_id);
    let change_full = ctx.root.join(&change_dir);
    if !change_full.is_dir() {
        return Err(error("change_not_found", "Active change does not exist"));
    }
    for required in [
        "change.md",
        "product.md",
        "project.md",
        "production.md",
        "proof.md",
        "process.md",
    ] {
        if !change_full.join(required).is_file() {
            return Err(error(
                "change_not_found",
                format!("Required change record is missing: {required}"),
            ));
        }
    }
    let dest = destination(&plan);
    if ctx.root.join(&dest).exists() {
        return Err(error(
            "archive_exists",
            format!("Archive destination already exists: {dest}"),
        ));
    }

    let planned: BTreeSet<String> = plan
        .moves
        .iter()
        .map(|item| item.target.clone())
        .chain(plan.updates.iter().map(|item| item.target.clone()))
        .collect();
    let removed: BTreeSet<String> = plan.moves.iter().map(|item| item.source.clone()).collect();
    let actual_files: BTreeSet<String> =
        collect_files(&ctx.root, &change_dir)?.into_iter().collect();
    let declared: BTreeSet<String> = plan.moves.iter().map(|m| m.source.clone()).collect();
    if declared.len() != plan.moves.len() {
        return Err(error("plan_invalid", "Duplicate move source"));
    }
    if actual_files != declared {
        return Err(error(
            "plan_invalid",
            "Every regular change file must be declared as a move",
        ));
    }

    let mut targets: BTreeSet<String> = BTreeSet::new();
    let mut staged_moves: Vec<(MovePlan, Vec<u8>)> = Vec::new();
    for item in &plan.moves {
        if !item.source.starts_with(&format!("{change_dir}/")) {
            return Err(error(
                "plan_invalid",
                "Move source is outside the active change",
            ));
        }
        let relative = item
            .source
            .strip_prefix(&format!("{change_dir}/"))
            .ok_or_else(|| error("plan_invalid", "Invalid move source"))?;
        let expected = format!("{dest}/{relative}");
        if item.target != expected {
            return Err(error(
                "archive_collision",
                format!("Move target must be {expected}"),
            ));
        }
        if plan.disposition == "completed" {
            super::approval::authorize(&approval, "archive", &[&item.source, &item.target])?;
        } else {
            super::approval::authorize_paths(&approval, &[&item.source, &item.target])?;
        }
        if !targets.insert(item.target.clone()) {
            return Err(error("archive_collision", "Duplicate archive target"));
        }
        let source_bytes = read_managed(&ctx.root, &item.source, "archive source")?;
        if sha256(&source_bytes) != item.source_hash {
            return Err(error(
                "baseline_changed",
                format!("Source hash mismatch: {}", item.source),
            ));
        }
        if !item
            .staged
            .starts_with(&format!("docs/agents/runs/{}/closeout/staged/", ctx.run_id))
        {
            return Err(error(
                "plan_invalid",
                "Staged files must live under closeout/staged",
            ));
        }
        let staged = super::consolidation::read_staged(ctx, &item.staged)?;
        if sha256(&staged) != item.target_hash {
            return Err(error(
                "baseline_changed",
                format!("Staged hash mismatch: {}", item.staged),
            ));
        }
        let staged_text = String::from_utf8(staged.clone())
            .map_err(|_| error("invalid_content", "Non-UTF-8 archive content"))?;
        let unresolved =
            super::links_with(&staged_text, &item.target, &ctx.root, &planned, &removed);
        if !unresolved.is_empty() {
            return Err(error(
                "link_unresolved",
                format!(
                    "Unresolved links in {}: {}",
                    item.target,
                    unresolved.join(", ")
                ),
            ));
        }
        staged_moves.push((item.clone(), staged));
    }

    let mut update_data: Vec<(&UpdatePlan, Vec<u8>, Vec<u8>)> = Vec::new();
    for item in &plan.updates {
        if item.target.starts_with("docs/agents/runs/") {
            return Err(error(
                "plan_invalid",
                "Update target cannot be a run record",
            ));
        }
        if item.target.starts_with(&format!("{change_dir}/")) {
            return Err(error(
                "plan_invalid",
                "Update target cannot be an active change file",
            ));
        }
        if plan.disposition == "completed" {
            super::approval::authorize(&approval, "archive", &[&item.target])?;
        } else {
            super::approval::authorize_paths(&approval, &[&item.target])?;
        }
        if !targets.insert(item.target.clone()) {
            return Err(error("archive_collision", "Duplicate archive target"));
        }
        let before = super::read_managed(&ctx.root, &item.target, "update target")?;
        if sha256(&before) != item.base {
            return Err(error(
                "baseline_changed",
                format!("Update base hash mismatch: {}", item.target),
            ));
        }
        let staged = super::consolidation::read_staged(ctx, &item.staged)?;
        if sha256(&staged) != item.final_hash {
            return Err(error(
                "baseline_changed",
                format!("Update staged hash mismatch: {}", item.staged),
            ));
        }
        let before_text = String::from_utf8(before.clone())
            .map_err(|_| error("invalid_content", "Non-UTF-8 update target"))?;
        let after_text = String::from_utf8(staged.clone())
            .map_err(|_| error("invalid_content", "Non-UTF-8 update content"))?;
        super::consolidation::validate_ids(
            &item.target,
            &before_text,
            &after_text,
            &item.pattern,
            &item.base_ids,
            &item.final_ids,
            &item.removed,
        )?;
        let unresolved =
            super::links_with(&after_text, &item.target, &ctx.root, &planned, &removed);
        if !unresolved.is_empty() {
            return Err(error(
                "link_unresolved",
                format!(
                    "Unresolved links in {}: {}",
                    item.target,
                    unresolved.join(", ")
                ),
            ));
        }
        update_data.push((item, before, staged));
    }

    if super::transaction::journal_path(ctx, &plan.id).exists() {
        let existing = super::transaction::load(ctx, &plan.id)?;
        if existing.kind != "archive" || existing.plan_id != plan.id {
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

    store_plan(ctx, &plan)?;
    super::transaction::prepare(ctx, &plan.id)?;
    let mut journal_files = Vec::new();
    for (index, (item, before, staged)) in update_data.iter().enumerate() {
        let backup = Some(super::transaction::capture(
            ctx, &plan.id, "backups", index, before,
        )?);
        let staged = super::transaction::capture(ctx, &plan.id, "staged", index, staged)?;
        journal_files.push(super::transaction::JournalFile {
            target: item.target.clone(),
            source: None,
            action: "update".to_owned(),
            backup,
            staged,
            before: Some(item.base.clone()),
            after: item.final_hash.clone(),
            applied: false,
        });
    }
    for (index, (item, staged)) in staged_moves.iter().enumerate() {
        let source_bytes = read_managed(&ctx.root, &item.source, "archive source")?;
        let backup = Some(super::transaction::capture(
            ctx,
            &plan.id,
            "backups",
            1000 + index,
            &source_bytes,
        )?);
        let staged = super::transaction::capture(ctx, &plan.id, "staged", 1000 + index, staged)?;
        journal_files.push(super::transaction::JournalFile {
            target: item.target.clone(),
            source: Some(item.source.clone()),
            action: "move".to_owned(),
            backup,
            staged,
            before: Some(item.source_hash.clone()),
            after: item.target_hash.clone(),
            applied: false,
        });
    }

    let mut journal =
        super::transaction::create(ctx, "archive", &plan.id, &approval.id, journal_files)?;
    if let Err(failure) = (|| {
        super::transaction::begin(ctx, &mut journal)?;
        create_dir_safe(&ctx.root, &dest)?;
        for item in &plan.moves {
            if let Some(parent) = Path::new(&item.target).parent()
                && let Some(parent) = parent.to_str()
            {
                create_dir_safe(&ctx.root, parent)?;
            }
        }
        super::transaction::apply_remaining(ctx, &mut journal)?;
        super::transaction::verify_target_links(ctx, &journal)?;
        for item in &plan.moves {
            let source = ctx.root.join(&item.source);
            let bytes = read_managed(&ctx.root, &item.source, "archive source")?;
            if sha256(&bytes) != item.source_hash {
                return Err(error(
                    "baseline_changed",
                    format!("Source changed before removal: {}", item.source),
                ));
            }
            fs::remove_file(&source).map_err(|e| super::io_error(&source, e))?;
        }
        remove_empty_dirs(&ctx.root.join(&change_dir));
        super::transaction::finish(ctx, &mut journal)
    })() {
        super::transaction::mark_failed(ctx, &mut journal);
        return Err(failure);
    }
    Ok(output(&journal))
}

fn remove_empty_dirs(path: &Path) {
    if let Ok(entries) = fs::read_dir(path) {
        for entry in entries.flatten() {
            if entry.path().is_dir() {
                remove_empty_dirs(&entry.path());
            }
        }
    }
    let _ = fs::remove_dir(path);
}
