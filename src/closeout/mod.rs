//! I7 approval-bound, loss-aware closeout.
//!
//! This module owns Engine-owned approval, plan, transaction and delivery
//! records. It validates structure, hashes, declared IDs and recorded
//! authority; it never executes Git publication, network calls or records.

pub(crate) mod approval;
pub(crate) mod archive;
pub(crate) mod consolidation;
pub(crate) mod delivery;
pub(crate) mod transaction;

use crate::platform::PlatformOpenOptions;
use crate::run_state::{self, Error, Result, Snapshot, error};
use crate::strict_json::Value;
use crate::time_util;
use serde_json::json;
use sha2::{Digest, Sha256};
use std::collections::BTreeSet;
use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};

pub(crate) const RUNS: &str = "docs/agents/runs";
pub(crate) const CHANGES: &str = "pentapro/changes";
pub(crate) const ARCHIVE: &str = "pentapro/changes/archive";
pub(crate) const MAX_FILE: u64 = 128 * 1024 * 1024;
pub(crate) const MAX_PATTERN: usize = 256;

pub(crate) use crate::run_state::{is_hash, is_identifier};

pub(crate) fn object(items: Vec<(&str, Value)>) -> Value {
    Value::Object(
        items
            .into_iter()
            .map(|(key, value)| (key.to_owned(), value))
            .collect(),
    )
}

pub(crate) fn strings(items: &[String]) -> Value {
    Value::Array(items.iter().map(Value::string).collect())
}

pub(crate) fn text(value: Option<&Value>) -> Option<&str> {
    value
        .and_then(Value::as_str)
        .filter(|s| !s.trim().is_empty())
}

pub(crate) fn text_field(value: &Value, key: &str, label: &str) -> Result<String> {
    text(value.get(key))
        .map(str::to_owned)
        .ok_or_else(|| error("invalid_content", format!("Invalid {key} in {label}")))
}

pub(crate) fn expect_fields(
    value: &Value,
    required: &[&str],
    optional: &[&str],
    label: &str,
    code: &'static str,
) -> Result<()> {
    let items = value
        .as_object()
        .ok_or_else(|| error(code, format!("{label} must be an object")))?;
    let keys: BTreeSet<&str> = items.iter().map(|(key, _)| key.as_str()).collect();
    let required: BTreeSet<&str> = required.iter().copied().collect();
    let allowed: BTreeSet<&str> = required.iter().chain(optional.iter()).copied().collect();
    if !required.is_subset(&keys) || !keys.is_subset(&allowed) {
        return Err(error(code, format!("Invalid fields in {label}")));
    }
    Ok(())
}

pub(crate) fn id_field(value: &Value, key: &str, label: &str) -> Result<String> {
    let id = text_field(value, key, label)?;
    if !is_identifier(&id) {
        return Err(error(
            "invalid_content",
            format!("Invalid {key} in {label}"),
        ));
    }
    Ok(id)
}

pub(crate) fn string_array(value: Option<&Value>, label: &str) -> Result<Vec<String>> {
    let items = value
        .and_then(Value::as_array)
        .ok_or_else(|| error("invalid_content", format!("Invalid {label}")))?;
    let mut out = Vec::with_capacity(items.len());
    for item in items {
        let text = item
            .as_str()
            .filter(|s| !s.trim().is_empty())
            .ok_or_else(|| error("invalid_content", format!("Invalid {label}")))?;
        out.push(text.to_owned());
    }
    let unique: BTreeSet<&str> = out.iter().map(String::as_str).collect();
    if unique.len() != out.len() {
        return Err(error(
            "invalid_content",
            format!("Duplicate entry in {label}"),
        ));
    }
    Ok(out)
}

pub(crate) fn timestamp_field(value: &Value, key: &str, label: &str) -> Result<String> {
    let stamp = text_field(value, key, label)?;
    time_util::parse(&stamp)?;
    Ok(stamp)
}

pub(crate) fn now() -> String {
    time_util::Timestamp::now().format()
}

pub(crate) fn sha256(bytes: &[u8]) -> String {
    let digest = Sha256::digest(bytes);
    let mut out = String::with_capacity(64);
    for byte in digest {
        out.push_str(&format!("{byte:02x}"));
    }
    out
}

pub(crate) struct Ctx {
    pub root: PathBuf,
    pub run_id: String,
    pub run_dir: PathBuf,
}

impl Ctx {
    pub(crate) fn load(project: &Path, run_id: &str) -> Result<Self> {
        if !is_identifier(run_id) {
            return Err(error("invalid_content", "Invalid --run-id"));
        }
        let root = run_state::project_root(project)?;
        let run_dir = root.join(RUNS).join(run_id);
        let run_meta = match fs::symlink_metadata(&run_dir) {
            Ok(metadata) => metadata,
            Err(e) if e.kind() == io::ErrorKind::NotFound => {
                return Err(error(
                    "run_not_found",
                    format!("Run does not exist: {run_id}"),
                ));
            }
            Err(e) => return Err(io_error(&run_dir, e)),
        };
        if run_meta.file_type().is_symlink() || !run_meta.is_dir() {
            return Err(error(
                "unsafe_path",
                "Run directory must be a real directory",
            ));
        }
        ensure_no_symlink_parent(&root, &run_dir)?;
        let record = run_dir.join("run.json");
        let record_meta = match fs::symlink_metadata(&record) {
            Ok(metadata) => metadata,
            Err(e) if e.kind() == io::ErrorKind::NotFound => {
                return Err(error(
                    "run_not_found",
                    format!("Run does not exist: {run_id}"),
                ));
            }
            Err(e) => return Err(io_error(&record, e)),
        };
        if record_meta.file_type().is_symlink()
            || !record_meta.is_file()
            || !crate::platform::single_link_path(&record, &record_meta)
                .map_err(|e| error("unsafe_path", e.0))?
        {
            return Err(error("unsafe_path", "Refusing unsafe run record"));
        }
        Ok(Self {
            root,
            run_id: run_id.to_owned(),
            run_dir,
        })
    }

    pub(crate) fn run_record(&self) -> Result<Value> {
        run_state::read_record(&self.run_dir.join("run.json"))
    }

    pub(crate) fn snapshot(&self) -> Result<Snapshot> {
        run_state::fingerprint(&self.root)
    }

    pub(crate) fn change_dir(&self) -> PathBuf {
        self.root.join(CHANGES).join(&self.run_id)
    }

    pub(crate) fn approvals_dir(&self) -> PathBuf {
        self.run_dir.join("approvals")
    }

    pub(crate) fn plans_dir(&self) -> PathBuf {
        self.run_dir.join("closeout").join("plans")
    }

    pub(crate) fn transactions_dir(&self) -> PathBuf {
        self.run_dir.join("closeout").join("transactions")
    }

    pub(crate) fn delivery_path(&self) -> PathBuf {
        self.run_dir.join("delivery.jsonl")
    }

    pub(crate) fn abs(&self, relative: &str) -> Result<PathBuf> {
        safe_join(&self.root, relative)
    }
}

pub(crate) fn validate_relative(value: &str) -> Result<()> {
    if value.is_empty() || value.starts_with('/') || value.contains('\\') || value.contains('\0') {
        return Err(error("unsafe_path", format!("Unsafe path: {value}")));
    }
    for part in value.split('/') {
        if part.is_empty() || part == "." || part == ".." {
            return Err(error("unsafe_path", format!("Unsafe path: {value}")));
        }
    }
    Ok(())
}

pub(crate) fn normalize_prefix(value: &str) -> Result<String> {
    let trimmed = value.trim_end_matches('/');
    validate_relative(trimmed)?;
    Ok(trimmed.to_owned())
}

pub(crate) fn safe_join(root: &Path, relative: &str) -> Result<PathBuf> {
    validate_relative(relative)?;
    let full = root.join(relative);
    ensure_no_symlink_parent(root, &full)?;
    Ok(full)
}

pub(crate) fn ensure_no_symlink_parent(root: &Path, full: &Path) -> Result<()> {
    let relative = full
        .strip_prefix(root)
        .map_err(|_| error("unsafe_path", "Path escapes the project"))?;
    let mut current = root.to_path_buf();
    for component in relative.components() {
        current.push(component);
        if current == full {
            break;
        }
        match fs::symlink_metadata(&current) {
            Ok(metadata) if metadata.file_type().is_symlink() => {
                return Err(error(
                    "unsafe_path",
                    format!("Symlinked parent: {}", current.display()),
                ));
            }
            Ok(metadata) if !metadata.is_dir() => {
                return Err(error(
                    "unsafe_path",
                    format!("Non-directory parent: {}", current.display()),
                ));
            }
            Ok(_) => {}
            Err(e) if e.kind() == io::ErrorKind::NotFound => break,
            Err(e) => return Err(io_error(&current, e)),
        }
    }
    Ok(())
}

pub(crate) fn require_real_dir(root: &Path, relative: &str) -> Result<()> {
    validate_relative(relative)?;
    let full = root.join(relative);
    match fs::symlink_metadata(&full) {
        Ok(metadata) => {
            if metadata.file_type().is_symlink() || !metadata.is_dir() {
                return Err(error(
                    "unsafe_path",
                    format!("Unsafe directory: {relative}"),
                ));
            }
        }
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(()),
        Err(e) => return Err(io_error(&full, e)),
    }
    ensure_no_symlink_parent(root, &full)
}

pub(crate) fn io_error(path: &Path, e: io::Error) -> Error {
    error("io_error", format!("{}: {e}", path.display()))
}

pub(crate) fn managed_file(root: &Path, relative: &str, label: &str) -> Result<PathBuf> {
    let full = safe_join(root, relative)?;
    let metadata = fs::symlink_metadata(&full).map_err(|e| {
        if e.kind() == io::ErrorKind::NotFound {
            error("invalid_content", format!("Missing {label}: {relative}"))
        } else {
            io_error(&full, e)
        }
    })?;
    if metadata.file_type().is_symlink()
        || !metadata.is_file()
        || !crate::platform::single_link_path(&full, &metadata)
            .map_err(|e| error("unsafe_path", e.0))?
    {
        return Err(error(
            "unsafe_path",
            format!("Refusing non-regular or linked {label}: {relative}"),
        ));
    }
    Ok(full)
}

pub(crate) fn read_managed(root: &Path, relative: &str, label: &str) -> Result<Vec<u8>> {
    let full = safe_join(root, relative)?;
    ensure_no_symlink_parent(root, &full)?;
    read_file_handle(&full, label, "invalid_content")
}

/// Read a transaction-owned file (journal, staged copy, backup, target) once.
pub(crate) fn read_transaction_file(path: &Path, label: &str) -> Result<Vec<u8>> {
    read_file_handle(path, label, "io_error")
}

pub(crate) struct PublicationFile {
    pub bytes: Vec<u8>,
    pub identity: crate::platform::FileIdentity,
    pub links: u64,
}

/// Read an Engine publication temp; only the cleanup path may accept two links.
pub(crate) fn read_publication_file(path: &Path, label: &str) -> Result<PublicationFile> {
    let mut file = open_transaction(path, label, "io_error")?;
    let metadata = file.metadata().map_err(|e| io_error(path, e))?;
    if metadata.file_type().is_symlink()
        || !metadata.is_file()
        || crate::platform::is_reparse_file(&file)
            .map_err(|e| error("unsafe_path", e.to_string()))?
    {
        return Err(error(
            "unsafe_path",
            format!("Refusing non-regular or linked {label}: {}", path.display()),
        ));
    }
    if metadata.len() > MAX_FILE {
        return Err(error("invalid_content", format!("{label} is too large")));
    }
    let links =
        crate::platform::link_count_file(&file).map_err(|e| error("unsafe_path", e.to_string()))?;
    if !(1..=2).contains(&links) {
        return Err(error(
            "unsafe_path",
            format!("Refusing unexpected {label} link count: {}", path.display()),
        ));
    }
    let identity =
        crate::platform::file_identity(&file).map_err(|e| error("unsafe_path", e.to_string()))?;
    let mut bytes = Vec::new();
    std::io::Read::read_to_end(&mut file, &mut bytes).map_err(|e| io_error(path, e))?;
    if bytes.len() as u64 > MAX_FILE {
        return Err(error("invalid_content", format!("{label} is too large")));
    }
    Ok(PublicationFile {
        bytes,
        identity,
        links,
    })
}

fn read_file_handle(path: &Path, label: &str, missing_code: &'static str) -> Result<Vec<u8>> {
    let mut file = open_transaction(path, label, missing_code)?;
    let metadata = file.metadata().map_err(|e| io_error(path, e))?;
    if metadata.file_type().is_symlink()
        || !metadata.is_file()
        || crate::platform::is_reparse_file(&file)
            .map_err(|e| error("unsafe_path", e.to_string()))?
    {
        return Err(error(
            "unsafe_path",
            format!("Refusing non-regular or linked {label}: {}", path.display()),
        ));
    }
    let links =
        crate::platform::link_count_file(&file).map_err(|e| error("unsafe_path", e.to_string()))?;
    if links != 1 {
        return Err(error(
            "unsafe_path",
            format!("Refusing non-regular or linked {label}: {}", path.display()),
        ));
    }
    if metadata.len() > MAX_FILE {
        return Err(error("invalid_content", format!("{label} is too large")));
    }
    let mut bytes = Vec::new();
    std::io::Read::read_to_end(&mut file, &mut bytes).map_err(|e| io_error(path, e))?;
    if bytes.len() as u64 > MAX_FILE {
        return Err(error("invalid_content", format!("{label} is too large")));
    }
    Ok(bytes)
}

fn open_transaction(path: &Path, label: &str, missing_code: &'static str) -> Result<fs::File> {
    crate::platform::open_read_nofollow(path).map_err(|e| {
        if e.kind() == io::ErrorKind::NotFound {
            return error(missing_code, format!("Missing {label}: {}", path.display()));
        }
        if let Some(code) = e.raw_os_error()
            && (code == libc_eloop() || code == libc_enotdir())
        {
            return error(
                "unsafe_path",
                format!("Refusing to follow a linked {label}: {}", path.display()),
            );
        }
        io_error(path, e)
    })
}

#[cfg(unix)]
fn libc_eloop() -> i32 {
    libc::ELOOP
}

#[cfg(unix)]
fn libc_enotdir() -> i32 {
    libc::ENOTDIR
}

#[cfg(not(unix))]
fn libc_eloop() -> i32 {
    -1
}

#[cfg(not(unix))]
fn libc_enotdir() -> i32 {
    -1
}

pub(crate) fn read_absolute(path: &Path) -> Result<Vec<u8>> {
    let metadata = fs::symlink_metadata(path).map_err(|e| io_error(path, e))?;
    if metadata.file_type().is_symlink() || !metadata.is_file() {
        return Err(error(
            "unsafe_path",
            format!("Not a regular file: {}", path.display()),
        ));
    }
    if metadata.len() > MAX_FILE {
        return Err(error("invalid_content", "Input file is too large"));
    }
    fs::read(path).map_err(|e| io_error(path, e))
}

pub(crate) fn parse_input(path: &Path, code: &'static str) -> Result<Value> {
    let bytes = read_absolute(path)?;
    crate::strict_json::parse(&bytes).map_err(|e| error(code, e.0))
}

pub(crate) fn file_hash(root: &Path, relative: &str, label: &str) -> Result<String> {
    Ok(sha256(&read_managed(root, relative, label)?))
}

pub(crate) fn atomic_write_bytes(target: &Path, bytes: &[u8], mode: u32) -> Result<()> {
    let parent = target
        .parent()
        .ok_or_else(|| error("unsafe_path", "Target has no parent"))?;
    let name = format!(
        ".i7-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or_default()
    );
    let temporary = parent.join(name);
    let mut file = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .private_mode(mode)
        .open(&temporary)
        .map_err(|e| io_error(&temporary, e))?;
    if let Err(e) = file.write_all(bytes) {
        let _ = fs::remove_file(&temporary);
        return Err(io_error(&temporary, e));
    }
    if let Err(e) = file.sync_all() {
        let _ = fs::remove_file(&temporary);
        return Err(io_error(&temporary, e));
    }
    drop(file);
    if let Err(e) = fs::rename(&temporary, target) {
        let _ = fs::remove_file(&temporary);
        return Err(io_error(target, e));
    }
    sync_directory(parent)?;
    Ok(())
}

pub(crate) fn publication_temp(target: &Path, tx: &str, index: usize) -> PathBuf {
    let parent = target.parent().unwrap_or_else(|| Path::new("."));
    let digest = sha256(format!("{tx}:{index}").as_bytes());
    parent.join(format!(".pentapro-tx-{}.tmp", &digest[..16]))
}

pub(crate) fn cleanup_publication_temp(
    target: &Path,
    tx: &str,
    index: usize,
    after: &str,
) -> Result<()> {
    let temp = publication_temp(target, tx, index);
    match fs::symlink_metadata(&temp) {
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(()),
        Err(e) => return Err(io_error(&temp, e)),
        Ok(_) => {}
    }
    let staged = read_publication_file(&temp, "publication temp")?;
    if sha256(&staged.bytes) != after {
        return Err(error(
            "transaction_conflict",
            format!("Unexpected publication temp: {}", temp.display()),
        ));
    }
    if staged.links == 2 {
        if matches!(
            fs::symlink_metadata(target),
            Err(e) if e.kind() == io::ErrorKind::NotFound
        ) {
            return Err(error(
                "transaction_conflict",
                format!(
                    "Publication temp is linked but the target is missing: {}",
                    target.display()
                ),
            ));
        }
        let current = read_publication_file(target, "publication target")?;
        if current.identity != staged.identity || sha256(&current.bytes) != after {
            return Err(error(
                "transaction_conflict",
                format!(
                    "Publication temp is linked to an unexpected target: {}",
                    target.display()
                ),
            ));
        }
    }
    remove_temp(&temp)?;
    sync_directory(
        temp.parent()
            .ok_or_else(|| error("unsafe_path", "Publication temp has no parent"))?,
    )
}

pub(crate) fn publish_new(
    target: &Path,
    bytes: &[u8],
    mode: u32,
    tx: &str,
    index: usize,
    after: &str,
) -> Result<()> {
    cleanup_publication_temp(target, tx, index, after)?;
    let temp = publication_temp(target, tx, index);
    write_publication_temp(&temp, bytes, mode)?;
    crate::tx_fault::crash(format!("after-temp-{index}"));
    if let Err(e) = fs::hard_link(&temp, target) {
        let _ = fs::remove_file(&temp);
        if e.kind() == io::ErrorKind::AlreadyExists {
            return Err(error(
                "transaction_conflict",
                format!("Target already exists: {}", target.display()),
            ));
        }
        return Err(io_error(target, e));
    }
    crate::tx_fault::crash(format!("after-link-{index}"));
    let linked = read_publication_file(&temp, "publication temp")?;
    let file = crate::platform::open_read_nofollow(target).map_err(|e| {
        let _ = fs::remove_file(&temp);
        io_error(target, e)
    })?;
    let identity = crate::platform::file_identity(&file).map_err(|e| {
        let _ = fs::remove_file(&temp);
        error("unsafe_path", e.to_string())
    })?;
    if identity != linked.identity || sha256(&linked.bytes) != after {
        let _ = fs::remove_file(&temp);
        return Err(error(
            "transaction_conflict",
            format!("Publication target changed: {}", target.display()),
        ));
    }
    #[cfg(unix)]
    if let Err(e) = file.sync_all() {
        let _ = fs::remove_file(&temp);
        return Err(io_error(target, e));
    }
    #[cfg(not(unix))]
    let _ = &file;
    drop(file);
    remove_temp(&temp)?;
    sync_directory(
        target
            .parent()
            .ok_or_else(|| error("unsafe_path", "Target has no parent"))?,
    )
}

pub(crate) fn publish_replace(
    target: &Path,
    bytes: &[u8],
    mode: u32,
    tx: &str,
    index: usize,
    after: &str,
) -> Result<()> {
    cleanup_publication_temp(target, tx, index, after)?;
    let temp = publication_temp(target, tx, index);
    write_publication_temp(&temp, bytes, mode)?;
    crate::tx_fault::crash(format!("after-temp-{index}"));
    if let Err(e) = fs::rename(&temp, target) {
        let _ = fs::remove_file(&temp);
        return Err(io_error(target, e));
    }
    sync_directory(
        target
            .parent()
            .ok_or_else(|| error("unsafe_path", "Target has no parent"))?,
    )
}

fn write_publication_temp(path: &Path, bytes: &[u8], mode: u32) -> Result<()> {
    let mut file = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .private_mode(mode)
        .open(path)
        .map_err(|e| {
            if e.kind() == io::ErrorKind::AlreadyExists {
                error(
                    "transaction_conflict",
                    format!("Publication temp already exists: {}", path.display()),
                )
            } else {
                io_error(path, e)
            }
        })?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        if let Err(e) = file.set_permissions(fs::Permissions::from_mode(mode)) {
            let _ = fs::remove_file(path);
            return Err(io_error(path, e));
        }
    }
    if let Err(e) = file.write_all(bytes) {
        let _ = fs::remove_file(path);
        return Err(io_error(path, e));
    }
    if let Err(e) = file.sync_all() {
        let _ = fs::remove_file(path);
        return Err(io_error(path, e));
    }
    drop(file);
    Ok(())
}

fn remove_temp(path: &Path) -> Result<()> {
    fs::remove_file(path).map_err(|e| io_error(path, e))
}

pub(crate) fn remove_file_durable(path: &Path) -> Result<()> {
    let metadata = fs::symlink_metadata(path).map_err(|e| io_error(path, e))?;
    if metadata.file_type().is_symlink()
        || !metadata.is_file()
        || !crate::platform::single_link_path(path, &metadata)
            .map_err(|e| error("unsafe_path", e.0))?
    {
        return Err(error(
            "unsafe_path",
            format!(
                "Refusing to remove non-regular or linked file: {}",
                path.display()
            ),
        ));
    }
    fs::remove_file(path).map_err(|e| io_error(path, e))?;
    sync_directory(
        path.parent()
            .ok_or_else(|| error("unsafe_path", "Removed file has no parent"))?,
    )
}

fn sync_directory(path: &Path) -> Result<()> {
    match crate::platform::sync_dir(path) {
        Ok(()) => Ok(()),
        Err(e)
            if matches!(
                e.kind(),
                io::ErrorKind::InvalidInput | io::ErrorKind::Unsupported
            ) =>
        {
            Ok(())
        }
        Err(e) => Err(io_error(path, e)),
    }
}

pub(crate) fn create_dir_safe(root: &Path, relative: &str) -> Result<PathBuf> {
    validate_relative(relative)?;
    let mut current = root.to_path_buf();
    for part in relative.split('/') {
        current.push(part);
        match fs::symlink_metadata(&current) {
            Ok(metadata) if metadata.file_type().is_symlink() || !metadata.is_dir() => {
                return Err(error(
                    "unsafe_path",
                    format!("Unsafe directory: {}", current.display()),
                ));
            }
            Ok(_) => {}
            Err(e) if e.kind() == io::ErrorKind::NotFound => {
                fs::create_dir(&current).map_err(|e| io_error(&current, e))?;
            }
            Err(e) => return Err(io_error(&current, e)),
        }
    }
    Ok(current)
}

pub(crate) fn run_gate_findings(run: &Value) -> Vec<String> {
    let mut findings = Vec::new();
    if let Some(gates) = run.get("gates").and_then(Value::as_array) {
        for gate in gates {
            let required = gate.get("required").and_then(Value::as_bool) == Some(true);
            if !required {
                continue;
            }
            let id = gate
                .get("id")
                .and_then(Value::as_str)
                .unwrap_or("unknown-gate");
            let status = gate
                .get("status")
                .and_then(Value::as_str)
                .unwrap_or("pending");
            if !matches!(status, "passed" | "not-applicable") {
                findings.push(format!("Required gate {id} is {status}"));
            }
        }
    }
    findings
}

pub(crate) fn require_no_blockers(ctx: &Ctx) -> Result<()> {
    let run = ctx.run_record()?;
    let blockers: Vec<String> = run
        .get("blockers")
        .and_then(Value::as_array)
        .map(|items| {
            items
                .iter()
                .filter_map(Value::as_str)
                .filter(|text| !text.trim().is_empty())
                .map(str::to_owned)
                .collect()
        })
        .unwrap_or_default();
    if blockers.is_empty() {
        return Ok(());
    }
    Err(error(
        "delivery_incomplete",
        format!("Run blockers block closeout: {}", blockers.join("; ")),
    ))
}

pub(crate) fn delivery_gate_findings(run: &Value) -> Vec<String> {
    let mut findings = Vec::new();
    if let Some(gates) = run.get("gates").and_then(Value::as_array) {
        for gate in gates {
            let required = gate.get("required").and_then(Value::as_bool) == Some(true);
            if !required {
                continue;
            }
            let id = gate
                .get("id")
                .and_then(Value::as_str)
                .unwrap_or("unknown-gate");
            // The closeout gate governs the delivery being planned/verified and
            // cannot be its own precondition.
            if id.starts_with("closeout-") {
                continue;
            }
            let status = gate
                .get("status")
                .and_then(Value::as_str)
                .unwrap_or("pending");
            if !matches!(status, "passed" | "not-applicable") {
                findings.push(format!("Required gate {id} is {status}"));
            }
        }
    }
    findings
}

pub(crate) fn require_fingerprint(
    actual: &Snapshot,
    expected: &str,
    head: Option<&str>,
) -> Result<()> {
    if actual.fingerprint != expected {
        return Err(error(
            "snapshot_stale",
            "Current snapshot differs from the expected effect-chain snapshot",
        ));
    }
    if let Some(head) = head
        && actual.head != head
    {
        return Err(error(
            "approval_stale",
            "Current HEAD differs from the approved snapshot",
        ));
    }
    Ok(())
}

pub(crate) fn parse_snapshot(value: &Value, label: &str) -> Result<(String, String)> {
    expect_fields(
        value,
        &["fingerprint", "head"],
        &[],
        label,
        "invalid_content",
    )?;
    let fingerprint = text_field(value, "fingerprint", label)?;
    let head = text_field(value, "head", label)?;
    if !is_hash(&fingerprint) {
        return Err(error(
            "invalid_content",
            format!("Invalid fingerprint in {label}"),
        ));
    }
    if !(40..=64).contains(&head.len())
        || !head
            .bytes()
            .all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase())
    {
        return Err(error("invalid_content", format!("Invalid head in {label}")));
    }
    Ok((fingerprint, head))
}

pub(crate) fn links(content: &str, source: &str, root: &Path) -> Vec<String> {
    links_with(content, source, root, &BTreeSet::new(), &BTreeSet::new())
}

pub(crate) fn links_with(
    content: &str,
    source: &str,
    root: &Path,
    planned: &BTreeSet<String>,
    removed: &BTreeSet<String>,
) -> Vec<String> {
    let mut targets = Vec::new();
    for line in strip_code_lines(content) {
        collect_inline_links(&line, &mut targets);
        if let Some(rest) = reference_definition(&line) {
            targets.push(rest);
        }
    }
    let mut unresolved = Vec::new();
    let base = Path::new(source).parent().unwrap_or(Path::new(""));
    for target in targets {
        let target = target.trim();
        if target.is_empty()
            || target.starts_with('#')
            || target.starts_with("//")
            || target.starts_with('/')
            || target.starts_with("mailto:")
            || target.starts_with("data:")
            || has_scheme(target)
        {
            continue;
        }
        let target = target.split('#').next().unwrap_or(target);
        let target = target.split('?').next().unwrap_or(target);
        if target.is_empty() {
            continue;
        }
        if target.contains('\\') {
            unresolved.push(target.to_owned());
            continue;
        }
        let mut relative = PathBuf::from(base);
        for part in target.split('/') {
            if part.is_empty() || part == "." {
                continue;
            }
            if part == ".." {
                if !relative.pop() {
                    unresolved.push(target.to_owned());
                    break;
                }
            } else {
                relative.push(part);
            }
        }
        if relative.as_os_str().is_empty() {
            continue;
        }
        let relative = match relative.to_str() {
            Some(value) => {
                #[cfg(windows)]
                {
                    value.replace('\\', "/")
                }
                #[cfg(not(windows))]
                {
                    value.to_owned()
                }
            }
            None => {
                unresolved.push(target.to_owned());
                continue;
            }
        };
        if validate_relative(&relative).is_err() || safe_join(root, &relative).is_err() {
            unresolved.push(target.to_owned());
            continue;
        }
        if removed.contains(&relative) && !planned.contains(&relative) {
            unresolved.push(target.to_owned());
            continue;
        }
        if planned.contains(&relative) {
            continue;
        }
        let full = root.join(&relative);
        if !full.exists() {
            unresolved.push(target.to_owned());
        }
    }
    unresolved
}

fn has_scheme(value: &str) -> bool {
    value.split_once(':').is_some_and(|(scheme, _)| {
        !scheme.is_empty()
            && scheme
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'+' | b'-' | b'.'))
    })
}

fn strip_code_lines(content: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut fence: Option<String> = None;
    for line in content.lines() {
        let trimmed = line.trim_start();
        if let Some(marker) = &fence {
            if trimmed.starts_with(marker) {
                fence = None;
            }
            continue;
        }
        if trimmed.starts_with("```") || trimmed.starts_with("~~~") {
            fence = Some(trimmed[..3].to_owned());
            continue;
        }
        out.push(strip_inline_code(line));
    }
    out
}

fn strip_inline_code(line: &str) -> String {
    let mut out = String::with_capacity(line.len());
    let mut in_code = false;
    for ch in line.chars() {
        if ch == '`' {
            in_code = !in_code;
            continue;
        }
        if !in_code {
            out.push(ch);
        }
    }
    out
}

fn collect_inline_links(line: &str, out: &mut Vec<String>) {
    let bytes = line.as_bytes();
    let mut index = 0;
    while index < bytes.len() {
        if bytes[index] == b'[' {
            let mut close = index + 1;
            let mut depth = 1;
            while close < bytes.len() {
                match bytes[close] {
                    b'[' => depth += 1,
                    b']' => {
                        depth -= 1;
                        if depth == 0 {
                            break;
                        }
                    }
                    _ => {}
                }
                close += 1;
            }
            if close < bytes.len() && bytes.get(close + 1) == Some(&b'(') {
                let mut end = close + 2;
                let mut paren = 1;
                while end < bytes.len() {
                    match bytes[end] {
                        b'(' => paren += 1,
                        b')' => {
                            paren -= 1;
                            if paren == 0 {
                                break;
                            }
                        }
                        _ => {}
                    }
                    end += 1;
                }
                if end < bytes.len() {
                    let target = &line[close + 2..end];
                    let target = target
                        .split_once('"')
                        .map(|(value, _)| value)
                        .unwrap_or(target);
                    out.push(target.trim().to_owned());
                    index = end;
                }
            }
        }
        index += 1;
    }
}

fn reference_definition(line: &str) -> Option<String> {
    let trimmed = line.trim_start();
    if trimmed.starts_with('[')
        && let Some(close) = trimmed.find("]:")
    {
        let target = trimmed[close + 2..].trim();
        if !target.is_empty() {
            return Some(
                target
                    .split_whitespace()
                    .next()
                    .unwrap_or(target)
                    .to_owned(),
            );
        }
    }
    None
}

pub(crate) fn extraction(pattern: &str, content: &str) -> Result<BTreeSet<String>> {
    if pattern.is_empty() || pattern.len() > MAX_PATTERN {
        return Err(error("plan_invalid", "ID pattern length is invalid"));
    }
    let regex = regex::RegexBuilder::new(pattern)
        .size_limit(1 << 20)
        .build()
        .map_err(|e| error("plan_invalid", format!("Invalid ID pattern: {e}")))?;
    if regex.is_match("") {
        return Err(error("plan_invalid", "ID pattern matches the empty string"));
    }
    let mut out = BTreeSet::new();
    for matched in regex.find_iter(content) {
        out.insert(matched.as_str().to_owned());
    }
    Ok(out)
}

pub(crate) fn to_serde(value: &Value) -> serde_json::Value {
    serde_json::from_str(&value.compact()).unwrap_or(serde_json::Value::Null)
}

pub(crate) fn envelope(command: &str, data: serde_json::Value) -> serde_json::Value {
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
    1
}

#[derive(Default)]
struct Args {
    command: String,
    subcommand: String,
    project: Option<PathBuf>,
    json: bool,
    run_id: Option<String>,
    input: Option<PathBuf>,
    transaction: Option<String>,
    action: Option<String>,
}

fn parse_args(args: &[String]) -> std::result::Result<Args, String> {
    let command = args.first().ok_or("missing command")?.clone();
    if !matches!(command.as_str(), "change" | "closeout" | "delivery") {
        return Err(format!("unknown command: {command}"));
    }
    let subcommand = args.get(1).ok_or("missing subcommand")?.clone();
    let allowed: &[&str] = match command.as_str() {
        "change" => &["approve", "consolidate", "archive", "cancel"],
        "closeout" => &["status", "reconcile", "recover"],
        "delivery" => &["plan", "record", "verify"],
        _ => &[],
    };
    if !allowed.contains(&subcommand.as_str()) {
        return Err(format!("unknown {command} command: {subcommand}"));
    }
    let mut parsed = Args {
        command,
        subcommand,
        ..Args::default()
    };
    let mut index = 2;
    while index < args.len() {
        let argument = args[index].as_str();
        match argument {
            "--json" => parsed.json = true,
            "--project" => {
                index += 1;
                parsed.project = Some(PathBuf::from(
                    args.get(index)
                        .filter(|value| !value.starts_with("--"))
                        .ok_or("--project requires a value")?,
                ));
            }
            "--run-id" => {
                index += 1;
                parsed.run_id = Some(
                    args.get(index)
                        .filter(|value| !value.starts_with("--"))
                        .ok_or("--run-id requires a value")?
                        .clone(),
                );
            }
            "--input" => {
                index += 1;
                parsed.input = Some(PathBuf::from(
                    args.get(index)
                        .filter(|value| !value.starts_with("--"))
                        .ok_or("--input requires a value")?,
                ));
            }
            "--transaction" => {
                index += 1;
                parsed.transaction = Some(
                    args.get(index)
                        .filter(|value| !value.starts_with("--"))
                        .ok_or("--transaction requires a value")?
                        .clone(),
                );
            }
            "--action" => {
                index += 1;
                parsed.action = Some(
                    args.get(index)
                        .filter(|value| !value.starts_with("--"))
                        .ok_or("--action requires a value")?
                        .clone(),
                );
            }
            value => return Err(format!("unexpected argument: {value}")),
        }
        index += 1;
    }
    Ok(parsed)
}

pub fn cli(args: &[String]) -> i32 {
    if args
        .iter()
        .skip(1)
        .any(|value| value == "--help" || value == "-h")
    {
        println!(
            "usage: pro5 change approve|consolidate|archive|cancel --run-id <id> --input <file> [--project <git-root>] [--json]"
        );
        println!(
            "       pro5 closeout status|reconcile --run-id <id> [--project <git-root>] [--json]"
        );
        println!(
            "       pro5 closeout recover --run-id <id> --transaction <id> --action <rollback|complete> [--project <git-root>] [--json]"
        );
        println!(
            "       pro5 delivery plan|record|verify --run-id <id> [--input <file>] [--project <git-root>] [--json]"
        );
        println!(
            "       pro5 delivery receipt --base <sha> [--head <sha|HEAD>] [--staged] [--validate] [--github-output] [--project <git-root>] [--json]"
        );
        return 0;
    }
    let parsed = match parse_args(args) {
        Ok(parsed) => parsed,
        Err(message) => return usage_error(args, &message),
    };
    let command = format!("{} {}", parsed.command, parsed.subcommand);
    let project = parsed
        .project
        .clone()
        .or_else(|| std::env::current_dir().ok())
        .unwrap_or_else(|| PathBuf::from("."));
    let run_id = match parsed.run_id.as_deref() {
        Some(value) => value,
        None => return usage_error(args, "--run-id required"),
    };
    let needs_input = matches!(
        (parsed.command.as_str(), parsed.subcommand.as_str()),
        ("change", "approve")
            | ("change", "cancel")
            | ("change", "consolidate")
            | ("change", "archive")
            | ("delivery", "record")
    );
    if needs_input && parsed.input.is_none() {
        return usage_error(args, "--input required");
    }
    if parsed.command == "closeout" && parsed.subcommand == "recover" {
        if parsed.transaction.as_deref().is_none_or(str::is_empty) {
            return usage_error(args, "--transaction required");
        }
        if parsed.action.as_deref().is_none_or(str::is_empty) {
            return usage_error(args, "--action required");
        }
        if !matches!(parsed.action.as_deref(), Some("rollback" | "complete")) {
            return usage_error(args, "--action must be rollback or complete");
        }
    }
    let ctx = match Ctx::load(&project, run_id) {
        Ok(ctx) => ctx,
        Err(error) => return fail(&command, parsed.json, error),
    };
    let result: Result<(Value, bool)> = match (parsed.command.as_str(), parsed.subcommand.as_str())
    {
        ("change", "approve") => with_input(&parsed, |input| {
            approval::approve(&ctx, input).map(|data| (data, false))
        }),
        ("change", "cancel") => with_input(&parsed, |input| {
            approval::cancel(&ctx, input).map(|data| (data, false))
        }),
        ("change", "consolidate") => with_input(&parsed, |input| {
            consolidation::consolidate(&ctx, input).map(|data| (data, false))
        }),
        ("change", "archive") => with_input(&parsed, |input| {
            archive::archive(&ctx, input).map(|data| (data, false))
        }),
        ("closeout", "status") | ("closeout", "reconcile") => {
            status(&ctx, parsed.subcommand == "reconcile")
        }
        ("closeout", "recover") => {
            let transaction = parsed.transaction.as_deref().unwrap_or("");
            let action = parsed.action.as_deref().unwrap_or("");
            transaction::recover(&ctx, transaction, action).map(|data| (data, false))
        }
        ("delivery", "plan") => delivery::plan(&ctx).map(|data| (data, false)),
        ("delivery", "record") => with_input(&parsed, |input| {
            delivery::record(&ctx, input).map(|data| (data, false))
        }),
        ("delivery", "verify") => delivery::verify(&ctx),
        _ => Err(error("invalid_content", "Unknown command")),
    };
    match result {
        Ok((data, findings)) => {
            if parsed.json {
                println!("{}", envelope(&command, to_serde(&data)));
            } else {
                print_human(&data);
            }
            if findings { 1 } else { 0 }
        }
        Err(error) => fail(&command, parsed.json, error),
    }
}

fn usage_error(args: &[String], message: &str) -> i32 {
    if args.iter().any(|argument| argument == "--json") {
        eprintln!(
            "{}",
            json!({"schema_version": 1, "command": "closeout", "error": {"code": "usage_error", "message": message}})
        );
    } else {
        eprintln!("closeout: {message}");
    }
    2
}

fn with_input<T>(parsed: &Args, action: impl FnOnce(&Path) -> Result<T>) -> Result<T> {
    let input = parsed
        .input
        .as_deref()
        .ok_or_else(|| error("invalid_content", "--input required"))?;
    action(input)
}

fn print_human(data: &Value) {
    if let Some(items) = data.as_object() {
        for (key, value) in items {
            match value {
                Value::Array(values) => {
                    if values.is_empty() {
                        println!("{key}: none");
                    } else {
                        let list: Vec<String> = values
                            .iter()
                            .map(|item| match item {
                                Value::String(text) => text.clone(),
                                Value::Object(_) => item.compact(),
                                other => other.compact(),
                            })
                            .collect();
                        println!("{key}: {}", list.join(", "));
                    }
                }
                Value::Object(_) => println!("{key}: {}", value.compact()),
                Value::String(text) => println!("{key}: {text}"),
                Value::Bool(flag) => println!("{key}: {flag}"),
                Value::Number(number) => println!("{key}: {number}"),
                Value::Null => println!("{key}: none"),
            }
        }
    }
}

fn status(ctx: &Ctx, reconcile: bool) -> Result<(Value, bool)> {
    let run = ctx.run_record()?;
    let snapshot = ctx.snapshot()?;
    let mut findings = run_gate_findings(&run);
    if let Some(blockers) = run.get("blockers").and_then(Value::as_array) {
        for blocker in blockers {
            if let Some(text) = blocker.as_str() {
                findings.push(format!("Run blocker: {text}"));
            }
        }
    }

    let active = match approval::active(ctx) {
        Ok(value) => value,
        Err(error) => {
            findings.push(format!("Approval: {}", error.message));
            None
        }
    };
    if active.is_none() {
        findings.push("No active approval".to_owned());
    }

    let transactions = match transaction::list(ctx) {
        Ok(items) => items,
        Err(error) => {
            findings.push(format!("Transactions: {}", error.message));
            Vec::new()
        }
    };
    let mut transaction_json = Vec::new();
    for journal in &transactions {
        if matches!(journal.status.as_str(), "staged" | "applying" | "failed") {
            findings.push(format!(
                "Unresolved {} transaction {} is {}",
                journal.kind, journal.id, journal.status
            ));
        }
        transaction_json.push(object(vec![
            ("transaction_id", Value::string(&journal.id)),
            ("kind", Value::string(&journal.kind)),
            ("status", Value::string(&journal.status)),
        ]));
    }

    let mut delivery_records = Vec::new();
    let mut delivery_json = Vec::new();
    match delivery::ledger(ctx) {
        Ok(records) => {
            for record in &records {
                if matches!(record.status.as_str(), "planned" | "uncertain" | "failed") {
                    findings.push(format!(
                        "Delivery operation {} is {}",
                        record.operation_id, record.status
                    ));
                }
                delivery_json.push(object(vec![
                    ("operation_id", Value::string(&record.operation_id)),
                    ("kind", Value::string(&record.kind)),
                    ("status", Value::string(&record.status)),
                ]));
            }
            delivery_records = records;
        }
        Err(error) => findings.push(format!("Delivery ledger: {}", error.message)),
    }

    let archive_result = transactions
        .iter()
        .rev()
        .find(|journal| journal.kind == "archive" && journal.status == "complete")
        .and_then(|journal| journal.result.clone());
    let consolidation_result = transactions
        .iter()
        .rev()
        .find(|journal| journal.kind == "consolidate" && journal.status == "complete")
        .and_then(|journal| journal.result.clone());
    let commit_recorded = delivery_records
        .iter()
        .any(|record| record.kind == "commit" && record.status == "confirmed");
    let mut expected: Option<(String, String)> = None;
    let mut approval_json = Value::Null;
    if let Some(approval) = &active {
        let chain = archive_result
            .clone()
            .or_else(|| consolidation_result.clone())
            .unwrap_or_else(|| {
                (
                    approval.reviewed_fingerprint.clone(),
                    approval.reviewed_head.clone(),
                )
            });
        let stale =
            chain.0 != snapshot.fingerprint || (!commit_recorded && chain.1 != snapshot.head);
        if stale {
            findings.push("Effect chain is stale for the current snapshot".to_owned());
        }
        approval_json = object(vec![
            ("approval_id", Value::string(&approval.id)),
            ("decision", Value::string(&approval.decision)),
            ("active", Value::Bool(true)),
            ("stale", Value::Bool(stale)),
            (
                "reviewed_fingerprint",
                Value::string(&approval.reviewed_fingerprint),
            ),
            ("reviewed_head", Value::string(&approval.reviewed_head)),
        ]);
        expected = Some(chain);
    }

    if let Some(approval) = &active {
        let archive_complete = archive_result.is_some();
        if approval.effects.iter().any(|effect| effect == "archive") && !archive_complete {
            findings.push("Archive is authorized but not complete".to_owned());
        }
        if approval
            .effects
            .iter()
            .any(|effect| effect == "consolidate")
            && consolidation_result.is_none()
            && !archive_complete
        {
            findings.push("Consolidation is authorized but not complete".to_owned());
        }
    }

    let ready = findings.is_empty();
    let data = object(vec![
        ("run_id", Value::string(&ctx.run_id)),
        (
            "state",
            Value::string(text(run.get("state")).unwrap_or("unknown")),
        ),
        (
            "snapshot",
            object(vec![
                ("fingerprint", Value::string(&snapshot.fingerprint)),
                ("head", Value::string(&snapshot.head)),
            ]),
        ),
        (
            "expected_snapshot",
            match expected {
                Some((fingerprint, head)) => object(vec![
                    ("fingerprint", Value::string(fingerprint)),
                    ("head", Value::string(head)),
                ]),
                None => Value::Null,
            },
        ),
        ("approval", approval_json),
        ("transactions", Value::Array(transaction_json)),
        ("delivery", Value::Array(delivery_json)),
        ("ready", Value::Bool(ready)),
        ("findings", strings(&findings)),
    ]);
    Ok((data, reconcile && !findings.is_empty()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn scratch(name: &str) -> PathBuf {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let dir = std::env::temp_dir().join(format!(
            "pentapro-closeout-unit-{name}-{}-{nanos}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn publication_new_is_no_clobber_and_single_link() {
        let dir = scratch("publish");
        let target = dir.join("target.txt");
        let after = sha256(b"planned");
        publish_new(&target, b"planned", 0o644, "tx", 0, &after).unwrap();
        assert_eq!(fs::read(&target).unwrap(), b"planned");
        #[cfg(unix)]
        {
            use std::os::unix::fs::MetadataExt;
            assert_eq!(fs::metadata(&target).unwrap().nlink(), 1);
            use std::os::unix::fs::PermissionsExt;
            assert_eq!(
                fs::metadata(&target).unwrap().permissions().mode() & 0o777,
                0o644
            );
        }
        let temp = publication_temp(&target, "tx", 0);
        assert!(!temp.exists());

        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            fs::set_permissions(&target, fs::Permissions::from_mode(0o600)).unwrap();
        }
        let err = publish_new(&target, b"other", 0o644, "tx", 0, &sha256(b"other")).unwrap_err();
        assert_eq!(err.code, "transaction_conflict");
        assert_eq!(fs::read(&target).unwrap(), b"planned");
        assert!(!publication_temp(&target, "tx", 0).exists());
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            assert_eq!(
                fs::metadata(&target).unwrap().permissions().mode() & 0o777,
                0o600
            );
        }
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn publication_cleanup_repairs_a_two_link_pair_and_refuses_mismatch() {
        let dir = scratch("two-link");
        let target = dir.join("target.txt");
        let after = sha256(b"planned");
        let temp = publication_temp(&target, "tx", 1);
        fs::write(&temp, b"planned").unwrap();
        fs::hard_link(&temp, &target).unwrap();
        #[cfg(unix)]
        {
            use std::os::unix::fs::MetadataExt;
            assert_eq!(fs::metadata(&target).unwrap().nlink(), 2);
        }
        cleanup_publication_temp(&target, "tx", 1, &after).unwrap();
        assert!(!temp.exists());
        #[cfg(unix)]
        {
            use std::os::unix::fs::MetadataExt;
            assert_eq!(fs::metadata(&target).unwrap().nlink(), 1);
        }

        let bad = publication_temp(&target, "tx", 2);
        fs::write(&bad, b"different").unwrap();
        let err = cleanup_publication_temp(&target, "tx", 2, &after).unwrap_err();
        assert_eq!(err.code, "transaction_conflict");
        assert!(bad.exists());

        let foreign = publication_temp(&target, "tx", 4);
        fs::write(&foreign, b"planned").unwrap();
        fs::hard_link(&foreign, dir.join("other.txt")).unwrap();
        fs::write(&target, b"planned").unwrap();
        let err = cleanup_publication_temp(&target, "tx", 4, &after).unwrap_err();
        assert_eq!(err.code, "transaction_conflict");
        assert!(foreign.exists());
        assert_eq!(fs::read(dir.join("other.txt")).unwrap(), b"planned");
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn publication_replace_uses_the_intended_mode_and_removes_the_temp() {
        let dir = scratch("replace");
        let target = dir.join("target.txt");
        fs::write(&target, b"old").unwrap();
        let after = sha256(b"new");
        publish_replace(&target, b"new", 0o600, "tx", 3, &after).unwrap();
        assert_eq!(fs::read(&target).unwrap(), b"new");
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            assert_eq!(
                fs::metadata(&target).unwrap().permissions().mode() & 0o777,
                0o600
            );
        }
        assert!(!publication_temp(&target, "tx", 3).exists());
        let _ = fs::remove_dir_all(&dir);
    }

    #[cfg(unix)]
    #[test]
    fn transaction_reads_refuse_symlink_hard_link_and_fifo() {
        let root = scratch("read");
        fs::write(root.join("regular.txt"), b"ok").unwrap();
        assert_eq!(read_managed(&root, "regular.txt", "file").unwrap(), b"ok");

        std::os::unix::fs::symlink("regular.txt", root.join("link.txt")).unwrap();
        assert_eq!(
            read_managed(&root, "link.txt", "file").unwrap_err().code,
            "unsafe_path"
        );

        fs::hard_link(root.join("regular.txt"), root.join("hard.txt")).unwrap();
        assert_eq!(
            read_managed(&root, "hard.txt", "file").unwrap_err().code,
            "unsafe_path"
        );

        let fifo = root.join("pipe");
        let path = std::ffi::CString::new(fifo.to_string_lossy().as_bytes()).unwrap();
        assert_eq!(unsafe { libc::mkfifo(path.as_ptr(), 0o600) }, 0);
        assert_eq!(
            read_transaction_file(&fifo, "file").unwrap_err().code,
            "unsafe_path"
        );

        let sparse = root.join("sparse");
        let file = fs::File::create(&sparse).unwrap();
        file.set_len(MAX_FILE + 1).unwrap();
        assert_eq!(
            read_transaction_file(&sparse, "file").unwrap_err().code,
            "invalid_content"
        );
        let _ = fs::remove_dir_all(&root);
    }

    #[cfg(unix)]
    #[test]
    fn directory_sync_succeeds_on_a_normal_directory() {
        let dir = scratch("sync-dir");
        assert!(crate::platform::sync_dir(&dir).is_ok());
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn publication_temp_is_derived_from_the_publication_index() {
        let target = Path::new("root/target.txt");
        let first = publication_temp(target, "tx", 0);
        let second = publication_temp(target, "tx", 1000);
        assert_ne!(first, second);
        assert!(first.to_string_lossy().contains(".pentapro-tx-"));
        assert!(second.to_string_lossy().contains(".pentapro-tx-"));
    }
}
