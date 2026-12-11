//! Journaled per-file transactions with explicit recovery.
//!
//! The journal records intent, preconditions, backups and staged copies before
//! any target is written. Recovery acts only on the named transaction; nothing
//! is retried, cleaned or repaired automatically.

use super::{
    Ctx, Result, cleanup_publication_temp, create_dir_safe, expect_fields, io_error, is_hash, now,
    object, publish_new, publish_replace, read_managed, read_transaction_file, remove_file_durable,
    sha256, text_field, timestamp_field, validate_relative,
};
use crate::run_state::{self, error};
use crate::strict_json::Value;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

const STATUSES: [&str; 5] = ["staged", "applying", "complete", "failed", "rolled_back"];
const KINDS: [&str; 2] = ["consolidate", "archive"];
const ACTIONS: [&str; 4] = ["modify", "add", "move", "update"];

#[derive(Clone)]
pub(crate) struct JournalFile {
    pub target: String,
    pub source: Option<String>,
    pub action: String,
    pub backup: Option<String>,
    pub staged: String,
    pub before: Option<String>,
    pub after: String,
    pub applied: bool,
}

#[derive(Clone)]
pub(crate) struct Journal {
    pub id: String,
    pub kind: String,
    pub run_id: String,
    pub change_id: String,
    pub approval_id: String,
    pub plan_id: String,
    pub status: String,
    pub created_at: String,
    pub updated_at: String,
    pub files: Vec<JournalFile>,
    pub result: Option<(String, String)>,
}

impl Journal {
    fn value(&self) -> Value {
        object(vec![
            ("schema_version", Value::uint(1)),
            ("transaction_id", Value::string(&self.id)),
            ("kind", Value::string(&self.kind)),
            ("run_id", Value::string(&self.run_id)),
            ("change_id", Value::string(&self.change_id)),
            ("approval_id", Value::string(&self.approval_id)),
            ("plan_id", Value::string(&self.plan_id)),
            ("status", Value::string(&self.status)),
            ("created_at", Value::string(&self.created_at)),
            ("updated_at", Value::string(&self.updated_at)),
            (
                "files",
                Value::Array(self.files.iter().map(file_value).collect()),
            ),
            (
                "result_snapshot",
                match &self.result {
                    Some((fingerprint, head)) => object(vec![
                        ("fingerprint", Value::string(fingerprint)),
                        ("head", Value::string(head)),
                    ]),
                    None => Value::Null,
                },
            ),
        ])
    }
}

fn file_value(file: &JournalFile) -> Value {
    object(vec![
        ("target", Value::string(&file.target)),
        (
            "source",
            match &file.source {
                Some(source) => Value::string(source),
                None => Value::Null,
            },
        ),
        ("action", Value::string(&file.action)),
        (
            "backup",
            match &file.backup {
                Some(backup) => Value::string(backup),
                None => Value::Null,
            },
        ),
        ("staged", Value::string(&file.staged)),
        (
            "before_sha256",
            match &file.before {
                Some(before) => Value::string(before),
                None => Value::Null,
            },
        ),
        ("after_sha256", Value::string(&file.after)),
        ("applied", Value::Bool(file.applied)),
    ])
}

fn parse_file(value: &Value) -> Result<JournalFile> {
    expect_fields(
        value,
        &["target", "action", "staged", "after_sha256", "applied"],
        &["source", "backup", "before_sha256"],
        "journal file",
        "invalid_content",
    )?;
    let target = text_field(value, "target", "journal file")?;
    validate_relative(&target)?;
    let action = text_field(value, "action", "journal file")?;
    if !ACTIONS.contains(&action.as_str()) {
        return Err(error("invalid_content", "Invalid journal action"));
    }
    let staged = text_field(value, "staged", "journal file")?;
    validate_relative(&staged)?;
    let after = text_field(value, "after_sha256", "journal file")?;
    if !is_hash(&after) {
        return Err(error("invalid_content", "Invalid after_sha256"));
    }
    let before = match value.get("before_sha256") {
        None | Some(Value::Null) => None,
        Some(item) => {
            let hash = item
                .as_str()
                .filter(|s| is_hash(s))
                .ok_or_else(|| error("invalid_content", "Invalid before_sha256"))?;
            Some(hash.to_owned())
        }
    };
    let source = match value.get("source") {
        None | Some(Value::Null) => None,
        Some(item) => {
            let path = item
                .as_str()
                .ok_or_else(|| error("invalid_content", "Invalid journal source"))?;
            validate_relative(path)?;
            Some(path.to_owned())
        }
    };
    let backup = match value.get("backup") {
        None | Some(Value::Null) => None,
        Some(item) => {
            let path = item
                .as_str()
                .ok_or_else(|| error("invalid_content", "Invalid journal backup"))?;
            validate_relative(path)?;
            Some(path.to_owned())
        }
    };
    let applied = value
        .get("applied")
        .and_then(Value::as_bool)
        .ok_or_else(|| error("invalid_content", "Invalid journal applied"))?;
    Ok(JournalFile {
        target,
        source,
        action,
        backup,
        staged,
        before,
        after,
        applied,
    })
}

fn parse_value(value: &Value) -> Result<Journal> {
    expect_fields(
        value,
        &[
            "schema_version",
            "transaction_id",
            "kind",
            "run_id",
            "change_id",
            "approval_id",
            "plan_id",
            "status",
            "created_at",
            "updated_at",
            "files",
            "result_snapshot",
        ],
        &[],
        "journal",
        "invalid_content",
    )?;
    if value.get("schema_version").and_then(Value::as_u64) != Some(1) {
        return Err(error("invalid_content", "Unsupported journal schema"));
    }
    let id = text_field(value, "transaction_id", "journal")?;
    let kind = text_field(value, "kind", "journal")?;
    if !KINDS.contains(&kind.as_str()) {
        return Err(error("invalid_content", "Invalid journal kind"));
    }
    let status = text_field(value, "status", "journal")?;
    if !STATUSES.contains(&status.as_str()) {
        return Err(error("invalid_content", "Invalid journal status"));
    }
    timestamp_field(value, "created_at", "journal")?;
    timestamp_field(value, "updated_at", "journal")?;
    let files_value = value
        .get("files")
        .and_then(Value::as_array)
        .ok_or_else(|| error("invalid_content", "Invalid journal files"))?;
    let mut files = Vec::with_capacity(files_value.len());
    for file in files_value {
        files.push(parse_file(file)?);
    }
    let result = match value.get("result_snapshot") {
        None | Some(Value::Null) => None,
        Some(item) => {
            let (fingerprint, head) = super::parse_snapshot(item, "result_snapshot")?;
            Some((fingerprint, head))
        }
    };
    Ok(Journal {
        id,
        kind,
        run_id: text_field(value, "run_id", "journal")?,
        change_id: text_field(value, "change_id", "journal")?,
        approval_id: text_field(value, "approval_id", "journal")?,
        plan_id: text_field(value, "plan_id", "journal")?,
        status,
        created_at: text_field(value, "created_at", "journal")?,
        updated_at: text_field(value, "updated_at", "journal")?,
        files,
        result,
    })
}

pub(crate) fn journal_path(ctx: &Ctx, id: &str) -> PathBuf {
    ctx.transactions_dir().join(id).join("journal.json")
}

pub(crate) fn load(ctx: &Ctx, id: &str) -> Result<Journal> {
    if !super::is_identifier(id) {
        return Err(error("transaction_missing", "Invalid transaction ID"));
    }
    super::require_real_dir(
        &ctx.root,
        &format!("docs/agents/runs/{}/closeout/transactions", ctx.run_id),
    )?;
    super::require_real_dir(
        &ctx.root,
        &format!("docs/agents/runs/{}/closeout/transactions/{id}", ctx.run_id),
    )?;
    let path = journal_path(ctx, id);
    if !path.is_file() {
        return Err(error(
            "transaction_missing",
            format!("Transaction does not exist: {id}"),
        ));
    }
    let bytes = read_transaction_file(&path, "journal")?;
    let value = crate::strict_json::parse(&bytes).map_err(|e| error("invalid_content", e.0))?;
    let journal = parse_value(&value)?;
    if journal.id != id {
        return Err(error("invalid_content", "Journal ID does not match"));
    }
    Ok(journal)
}

pub(crate) fn list(ctx: &Ctx) -> Result<Vec<Journal>> {
    let dir = ctx.transactions_dir();
    super::require_real_dir(
        &ctx.root,
        &format!("docs/agents/runs/{}/closeout/transactions", ctx.run_id),
    )?;
    let mut out = Vec::new();
    let entries = match fs::read_dir(&dir) {
        Ok(entries) => entries,
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(out),
        Err(e) => return Err(io_error(&dir, e)),
    };
    for entry in entries {
        let entry = entry.map_err(|e| io_error(&dir, e))?;
        if !entry.path().is_dir() {
            return Err(error("invalid_content", "Unexpected transaction entry"));
        }
        let name = entry.file_name().to_string_lossy().into_owned();
        if !super::is_identifier(&name) {
            return Err(error("invalid_content", "Invalid transaction ID"));
        }
        out.push(load(ctx, &name)?);
    }
    out.sort_by(|a, b| a.id.cmp(&b.id));
    Ok(out)
}

pub(crate) fn latest_complete(ctx: &Ctx, kind: &str) -> Result<Option<Journal>> {
    let mut found: Option<Journal> = None;
    for journal in list(ctx)? {
        if journal.kind != kind || journal.status != "complete" {
            continue;
        }
        let later = match &found {
            None => true,
            Some(current) => {
                (journal.updated_at.as_str(), journal.id.as_str())
                    > (current.updated_at.as_str(), current.id.as_str())
            }
        };
        if later {
            found = Some(journal);
        }
    }
    Ok(found)
}

pub(crate) fn save(ctx: &Ctx, journal: &mut Journal) -> Result<()> {
    journal.updated_at = now();
    let value = journal.value();
    run_state::atomic_write(&journal_path(ctx, &journal.id), &value)
}

pub(crate) fn prepare(ctx: &Ctx, id: &str) -> Result<PathBuf> {
    if !super::is_identifier(id) {
        return Err(error("transaction_missing", "Invalid transaction ID"));
    }
    let dir = ctx.transactions_dir().join(id);
    if journal_path(ctx, id).exists() {
        return Err(error(
            "transaction_conflict",
            format!("Transaction already exists: {id}"),
        ));
    }
    create_dir_safe(
        &ctx.root,
        &format!("docs/agents/runs/{}/closeout/transactions", ctx.run_id),
    )?;
    create_dir_safe(
        &ctx.root,
        &format!(
            "docs/agents/runs/{}/closeout/transactions/{id}/backups",
            ctx.run_id
        ),
    )?;
    create_dir_safe(
        &ctx.root,
        &format!(
            "docs/agents/runs/{}/closeout/transactions/{id}/staged",
            ctx.run_id
        ),
    )?;
    Ok(dir)
}

pub(crate) fn capture(
    ctx: &Ctx,
    id: &str,
    area: &str,
    index: usize,
    bytes: &[u8],
) -> Result<String> {
    let relative = format!("closeout/transactions/{id}/{area}/{index:03}.bin");
    let target = ctx.run_dir.join(&relative);
    if let Some(parent) = target.parent() {
        fs::create_dir_all(parent).map_err(|e| io_error(parent, e))?;
    }
    super::atomic_write_bytes(&target, bytes, 0o600)?;
    Ok(relative)
}

pub(crate) fn create(
    ctx: &Ctx,
    kind: &str,
    plan_id: &str,
    approval_id: &str,
    files: Vec<JournalFile>,
) -> Result<Journal> {
    let mut journal = Journal {
        id: plan_id.to_owned(),
        kind: kind.to_owned(),
        run_id: ctx.run_id.clone(),
        change_id: ctx.run_id.clone(),
        approval_id: approval_id.to_owned(),
        plan_id: plan_id.to_owned(),
        status: "staged".to_owned(),
        created_at: now(),
        updated_at: now(),
        files,
        result: None,
    };
    save(ctx, &mut journal)?;
    Ok(journal)
}

fn target_mode(root: &Path, relative: &str) -> u32 {
    fs::metadata(root.join(relative))
        .map(|metadata| crate::platform::mode_bits(&metadata).unwrap_or(0))
        .unwrap_or(0o644)
}

fn verify_precondition(ctx: &Ctx, file: &JournalFile) -> Result<()> {
    let target_exists = ctx.root.join(&file.target).exists();
    match file.action.as_str() {
        "add" | "move" => {
            if target_exists {
                return Err(error(
                    "transaction_conflict",
                    format!("Target already exists: {}", file.target),
                ));
            }
        }
        _ => {
            if !target_exists {
                return Err(error(
                    "transaction_conflict",
                    format!("Target is missing: {}", file.target),
                ));
            }
            if let Some(before) = &file.before {
                let actual = super::file_hash(&ctx.root, &file.target, "target")?;
                if &actual != before {
                    return Err(error(
                        "baseline_changed",
                        format!("Target changed since planning: {}", file.target),
                    ));
                }
            }
        }
    }
    if let Some(source) = &file.source {
        let actual = super::file_hash(&ctx.root, source, "source")?;
        if let Some(before) = &file.before
            && &actual != before
        {
            return Err(error(
                "baseline_changed",
                format!("Source changed since planning: {source}"),
            ));
        }
    }
    Ok(())
}

fn publication_index(file: &JournalFile) -> Result<usize> {
    Path::new(&file.staged)
        .file_stem()
        .and_then(|stem| stem.to_str())
        .and_then(|stem| stem.parse::<usize>().ok())
        .ok_or_else(|| error("invalid_content", "Invalid staged index"))
}

fn ensure_target_parent(ctx: &Ctx, target: &str) -> Result<()> {
    if let Some(parent) = Path::new(target).parent()
        && let Some(parent) = parent.to_str()
        && !parent.is_empty()
    {
        create_dir_safe(&ctx.root, parent)?;
    }
    Ok(())
}

fn apply_one(ctx: &Ctx, journal: &mut Journal, index: usize) -> Result<()> {
    let file = journal.files[index].clone();
    if file.applied {
        return Ok(());
    }
    let publication = publication_index(&file)?;
    let target = ctx.abs(&file.target)?;
    cleanup_publication_temp(&target, &journal.id, publication, &file.after)?;
    verify_precondition(ctx, &file)?;
    let staged = read_managed(&ctx.run_dir, &file.staged, "staged copy")?;
    if sha256(&staged) != file.after {
        return Err(error(
            "plan_invalid",
            format!("Staged copy changed: {}", file.staged),
        ));
    }
    verify_precondition(ctx, &file)?;
    ensure_target_parent(ctx, &file.target)?;
    let mode = target_mode(&ctx.root, &file.target);
    crate::tx_fault::crash(format!("before-publish-{publication}"));
    match file.action.as_str() {
        "add" | "move" => publish_new(
            &target,
            &staged,
            mode,
            &journal.id,
            publication,
            &file.after,
        )?,
        _ => publish_replace(
            &target,
            &staged,
            mode,
            &journal.id,
            publication,
            &file.after,
        )?,
    }
    crate::tx_fault::crash(format!("after-publish-{publication}"));
    let actual = super::file_hash(&ctx.root, &file.target, "target")?;
    if actual != file.after {
        return Err(error(
            "io_error",
            format!("Target hash mismatch after write: {}", file.target),
        ));
    }
    journal.files[index].applied = true;
    save(ctx, journal)?;
    crate::tx_fault::crash(format!("after-applied-{publication}"));
    Ok(())
}

fn observed_hash(ctx: &Ctx, relative: &str) -> Result<Option<String>> {
    let path = ctx.root.join(relative);
    match fs::symlink_metadata(&path) {
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(io_error(&path, e)),
        Ok(metadata) => {
            if metadata.file_type().is_symlink() || !metadata.is_file() {
                return Err(error(
                    "unsafe_path",
                    format!("Refusing non-regular target: {relative}"),
                ));
            }
            Ok(Some(super::file_hash(&ctx.root, relative, "target")?))
        }
    }
}

pub(crate) fn cleanup_temps(ctx: &Ctx, journal: &Journal) -> Result<()> {
    for file in &journal.files {
        let publication = publication_index(file)?;
        let target = ctx.abs(&file.target)?;
        cleanup_publication_temp(&target, &journal.id, publication, &file.after)?;
    }
    Ok(())
}

pub(crate) fn reconcile(ctx: &Ctx, journal: &mut Journal) -> Result<()> {
    let mut changed = false;
    for index in 0..journal.files.len() {
        let file = journal.files[index].clone();
        let observed = observed_hash(ctx, &file.target)?;
        if file.applied {
            match observed.as_deref() {
                Some(hash) if hash == file.after => {}
                _ => {
                    return Err(error(
                        "baseline_changed",
                        format!("Applied target changed: {}", file.target),
                    ));
                }
            }
            continue;
        }
        match observed {
            None => match file.action.as_str() {
                "add" => {}
                "move" => {
                    if file
                        .source
                        .as_ref()
                        .is_some_and(|source| !ctx.root.join(source).exists())
                    {
                        return Err(error(
                            "transaction_conflict",
                            format!("Move target and source are both missing: {}", file.target),
                        ));
                    }
                }
                _ => {
                    return Err(error(
                        "transaction_conflict",
                        format!("Recorded target is missing: {}", file.target),
                    ));
                }
            },
            Some(hash) if hash == file.after => {
                journal.files[index].applied = true;
                changed = true;
            }
            Some(hash) if Some(hash.as_str()) == file.before.as_deref() => {
                match file.action.as_str() {
                    "modify" | "update" => {}
                    _ => {
                        return Err(error(
                            "baseline_changed",
                            format!("Target already holds the pre-state: {}", file.target),
                        ));
                    }
                }
            }
            Some(_) => {
                return Err(error(
                    "baseline_changed",
                    format!("Target changed since planning: {}", file.target),
                ));
            }
        }
    }
    if changed {
        save(ctx, journal)?;
    }
    Ok(())
}

pub(crate) fn complete_moves(ctx: &Ctx, journal: &Journal) -> Result<()> {
    for file in &journal.files {
        if file.action != "move" {
            continue;
        }
        let publication = publication_index(file)?;
        let actual = super::file_hash(&ctx.root, &file.target, "target")?;
        if actual != file.after {
            return Err(error(
                "baseline_changed",
                format!("Move target changed: {}", file.target),
            ));
        }
        let source = file
            .source
            .as_ref()
            .ok_or_else(|| error("invalid_content", "Move without source"))?;
        let source_path = ctx.root.join(source);
        match fs::symlink_metadata(&source_path) {
            Err(e) if e.kind() == io::ErrorKind::NotFound => {}
            Err(e) => return Err(io_error(&source_path, e)),
            Ok(metadata) => {
                if metadata.file_type().is_symlink() || !metadata.is_file() {
                    return Err(error(
                        "unsafe_path",
                        format!("Refusing non-regular move source: {source}"),
                    ));
                }
                let current = super::file_hash(&ctx.root, source, "source")?;
                if Some(current.as_str()) != file.before.as_deref() {
                    return Err(error(
                        "baseline_changed",
                        format!("Source changed before removal: {source}"),
                    ));
                }
                remove_file_durable(&source_path)?;
                crate::tx_fault::crash(format!("after-source-remove-{publication}"));
            }
        }
    }
    Ok(())
}

fn remove_empty_dirs(path: &Path) {
    if let Ok(entries) = fs::read_dir(path) {
        for entry in entries.flatten() {
            if entry.file_type().map(|kind| kind.is_dir()).unwrap_or(false) {
                remove_empty_dirs(&entry.path());
            }
        }
    }
    let _ = fs::remove_dir(path);
}

pub(crate) fn cleanup_archive_dirs(ctx: &Ctx, journal: &Journal) {
    if journal.kind == "archive" && super::is_identifier(&journal.change_id) {
        remove_empty_dirs(&ctx.root.join("pentapro/changes").join(&journal.change_id));
    }
}

pub(crate) fn begin(ctx: &Ctx, journal: &mut Journal) -> Result<()> {
    if journal.status == "complete" {
        return Ok(());
    }
    if journal.status == "rolled_back" {
        return Err(error(
            "transaction_conflict",
            "Rolled-back transaction cannot be applied",
        ));
    }
    journal.status = "applying".to_owned();
    save(ctx, journal)
}

pub(crate) fn apply_remaining(ctx: &Ctx, journal: &mut Journal) -> Result<()> {
    for index in 0..journal.files.len() {
        if journal.files[index].applied {
            continue;
        }
        apply_one(ctx, journal, index)?;
    }
    Ok(())
}

pub(crate) fn mark_failed(ctx: &Ctx, journal: &mut Journal) {
    if journal.status != "complete" {
        journal.status = "failed".to_owned();
        let _ = save(ctx, journal);
    }
}

pub(crate) fn finish(ctx: &Ctx, journal: &mut Journal) -> Result<()> {
    crate::tx_fault::crash("before-finish".to_owned());
    let snapshot = ctx.snapshot()?;
    for file in &journal.files {
        let actual = super::file_hash(&ctx.root, &file.target, "target")?;
        if actual != file.after {
            return Err(error(
                "io_error",
                format!("Final hash mismatch: {}", file.target),
            ));
        }
    }
    journal.status = "complete".to_owned();
    journal.result = Some((snapshot.fingerprint, snapshot.head));
    save(ctx, journal)
}

fn remove_target(ctx: &Ctx, file: &JournalFile) -> Result<()> {
    let target = ctx.root.join(&file.target);
    match fs::symlink_metadata(&target) {
        Ok(_) => {
            let bytes = read_transaction_file(&target, "target")?;
            if sha256(&bytes) != file.after {
                return Err(error(
                    "transaction_conflict",
                    format!("Target changed before rollback: {}", file.target),
                ));
            }
            remove_file_durable(&target)
        }
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(()),
        Err(e) => Err(io_error(&target, e)),
    }
}

fn restore_backup(ctx: &Ctx, file: &JournalFile, destination: &str) -> Result<()> {
    let backup = file
        .backup
        .as_ref()
        .ok_or_else(|| error("invalid_content", "Missing rollback backup"))?;
    let bytes = read_managed(&ctx.run_dir, backup, "backup")?;
    let target = ctx.abs(destination)?;
    if let Some(parent) = Path::new(destination).parent()
        && let Some(parent) = parent.to_str()
        && !parent.is_empty()
    {
        super::create_dir_safe(&ctx.root, parent)?;
    }
    let mode = target_mode(&ctx.root, destination);
    super::atomic_write_bytes(&target, &bytes, mode)
}

fn source_state(ctx: &Ctx, source: &str) -> Result<Option<String>> {
    let path = ctx.root.join(source);
    match fs::symlink_metadata(&path) {
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(io_error(&path, e)),
        Ok(metadata) => {
            if metadata.file_type().is_symlink() || !metadata.is_file() {
                return Err(error(
                    "unsafe_path",
                    format!("Refusing non-regular source: {source}"),
                ));
            }
            Ok(Some(super::file_hash(&ctx.root, source, "source")?))
        }
    }
}

pub(crate) fn rollback(ctx: &Ctx, journal: &mut Journal) -> Result<()> {
    if journal.status == "rolled_back" {
        return Ok(());
    }
    cleanup_temps(ctx, journal)?;
    for index in (0..journal.files.len()).rev() {
        let file = journal.files[index].clone();
        let observed = observed_hash(ctx, &file.target)?;
        match file.action.as_str() {
            "add" => match observed {
                None => {}
                Some(hash) if hash == file.after => remove_target(ctx, &file)?,
                Some(_) => {
                    return Err(error(
                        "transaction_conflict",
                        format!("Target changed before rollback: {}", file.target),
                    ));
                }
            },
            "move" => {
                let source_path = file
                    .source
                    .as_ref()
                    .ok_or_else(|| error("invalid_content", "Move without source"))?;
                let source = source_state(ctx, source_path)?;
                if let Some(hash) = &source
                    && Some(hash.as_str()) != file.before.as_deref()
                {
                    return Err(error(
                        "transaction_conflict",
                        format!("Source changed before rollback: {source_path}"),
                    ));
                }
                match observed {
                    None => {}
                    Some(hash) if hash == file.after => remove_target(ctx, &file)?,
                    Some(_) => {
                        return Err(error(
                            "transaction_conflict",
                            format!("Target changed before rollback: {}", file.target),
                        ));
                    }
                }
                if source.is_none() {
                    restore_backup(ctx, &file, source_path)?;
                }
            }
            _ => match observed {
                None => {
                    if file.before.is_some() {
                        restore_backup(ctx, &file, &file.target)?;
                    }
                }
                Some(hash) if Some(hash.as_str()) == file.before.as_deref() => {}
                Some(hash) if hash == file.after => restore_backup(ctx, &file, &file.target)?,
                Some(_) => {
                    return Err(error(
                        "transaction_conflict",
                        format!("Target changed before rollback: {}", file.target),
                    ));
                }
            },
        }
        journal.files[index].applied = false;
        save(ctx, journal)?;
        crate::tx_fault::crash(format!("after-rollback-{index}"));
    }
    journal.status = "rolled_back".to_owned();
    journal.result = None;
    save(ctx, journal)
}

pub(crate) fn verify_target_links(ctx: &Ctx, journal: &Journal) -> Result<()> {
    for file in &journal.files {
        let bytes = read_managed(&ctx.root, &file.target, "target")?;
        let content = String::from_utf8(bytes).map_err(|_| {
            error(
                "invalid_content",
                format!("Non-UTF-8 target: {}", file.target),
            )
        })?;
        let unresolved = super::links(&content, &file.target, &ctx.root);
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
    }
    Ok(())
}

pub(crate) fn unresolved(ctx: &Ctx) -> Result<Vec<Journal>> {
    Ok(list(ctx)?
        .into_iter()
        .filter(|journal| matches!(journal.status.as_str(), "staged" | "applying" | "failed"))
        .collect())
}

pub(crate) fn recover(ctx: &Ctx, id: &str, action: &str) -> Result<Value> {
    let _lock = run_state::Lock::acquire(&ctx.run_dir.join("run.json"))?;
    if !matches!(action, "rollback" | "complete") {
        return Err(error("invalid_content", "Invalid recovery action"));
    }
    let mut journal = load(ctx, id)?;
    let stored = super::approval::load(ctx, &journal.approval_id)?;
    if action == "rollback" {
        if stored.decision == "rejected" {
            return Err(error(
                "authority_denied",
                "Rejected approval cannot recover a transaction",
            ));
        }
    } else {
        let active = super::approval::active(ctx)?
            .ok_or_else(|| error("approval_missing", "Recovery requires an active approval"))?;
        if active.id != journal.approval_id {
            return Err(error(
                "authority_denied",
                "Recovery requires the transaction's approval",
            ));
        }
        super::approval::authorize(&active, &journal.kind, &[])?;
    }
    if action == "rollback" {
        rollback(ctx, &mut journal)?;
        remove_empty_destination(ctx, &journal);
    } else {
        if journal.status == "complete" {
            return Ok(recovery_output(&journal));
        }
        if journal.status == "rolled_back" {
            return Err(error(
                "transaction_conflict",
                "Rolled-back transaction cannot be completed",
            ));
        }
        let run = (|| {
            cleanup_temps(ctx, &journal)?;
            begin(ctx, &mut journal)?;
            crate::tx_fault::crash("after-begin".to_owned());
            reconcile(ctx, &mut journal)?;
            for file in &journal.files {
                ensure_target_parent(ctx, &file.target)?;
            }
            apply_remaining(ctx, &mut journal)?;
            verify_target_links(ctx, &journal)?;
            complete_moves(ctx, &journal)?;
            cleanup_archive_dirs(ctx, &journal);
            finish(ctx, &mut journal)
        })();
        if let Err(failure) = run {
            mark_failed(ctx, &mut journal);
            return Err(failure);
        }
    }
    Ok(recovery_output(&journal))
}

fn remove_empty_destination(ctx: &Ctx, journal: &Journal) {
    let mut directories: Vec<PathBuf> = journal
        .files
        .iter()
        .filter_map(|file| {
            ctx.abs(&file.target)
                .ok()
                .and_then(|path| path.parent().map(Path::to_path_buf))
        })
        .collect();
    directories.sort();
    directories.dedup();
    for directory in directories.into_iter().rev() {
        let _ = fs::remove_dir(&directory);
    }
}

fn recovery_output(journal: &Journal) -> Value {
    object(vec![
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

#[allow(dead_code)]
pub(crate) fn read_text(ctx: &Ctx, relative: &str) -> Result<String> {
    let bytes = read_managed(&ctx.root, relative, "file")?;
    String::from_utf8(bytes).map_err(|_| error("invalid_content", "Non-UTF-8 file"))
}
