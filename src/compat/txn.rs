//! Archive transaction: exclusive lock, durable journal and explicit recovery.
//!
//! The lock reuses the accepted I6 create-exclusive semantics. The journal is
//! project-contained under `.pentapro/archive/<transaction>/` and records the
//! pre-state, before/after hashes, staged bytes and backups for every target.
//! There is no automatic recovery and no multi-file atomicity claim.

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{
    fs, io,
    io::Write,
    path::{Path, PathBuf},
    time::{SystemTime, UNIX_EPOCH},
};

const LOCK: &str = ".pentapro-engine.lock";
const JOURNAL_DIR: &str = ".pentapro/archive";

pub struct Lock {
    path: PathBuf,
}

impl Lock {
    pub fn acquire(root: &Path) -> Result<Self, String> {
        let path = root.join(LOCK);
        match fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&path)
        {
            Ok(mut file) => {
                let _ = writeln!(file, "pid={}", std::process::id());
                Ok(Self { path })
            }
            Err(error) if error.kind() == io::ErrorKind::AlreadyExists => Err(format!(
                "Operation lock exists: {} (inspect before recovery)",
                path.display()
            )),
            Err(error) => Err(format!("cannot create {}: {error}", path.display())),
        }
    }
}

impl Drop for Lock {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.path);
    }
}

#[derive(Serialize, Deserialize, Clone)]
pub struct SpecEntry {
    pub path: String,
    pub pre_state: String,
    pub before_sha256: Option<String>,
    pub after_sha256: Option<String>,
    pub staged: Option<String>,
    pub backup: Option<String>,
}

#[derive(Serialize, Deserialize, Clone)]
pub struct MoveEntry {
    pub from: String,
    pub to: String,
    pub done: bool,
}

#[derive(Serialize, Deserialize, Clone)]
pub struct Journal {
    pub version: u32,
    pub transaction: String,
    pub root: String,
    pub change: String,
    pub archived_as: String,
    pub state: String,
    pub specs: Vec<SpecEntry>,
    #[serde(rename = "move")]
    pub moved: MoveEntry,
}

pub fn sha256_file(path: &Path) -> Option<String> {
    let bytes = fs::read(path).ok()?;
    Some(format!("{:x}", Sha256::digest(&bytes)))
}

pub fn sha256_bytes(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}

fn transaction_id() -> String {
    let seconds = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs() as i64;
    let days = seconds.div_euclid(86_400);
    let remainder = seconds.rem_euclid(86_400);
    let (year, month, day) = civil_from_days(days);
    format!(
        "{year:04}{month:02}{day:02}T{:02}{:02}{:02}Z-{}",
        remainder / 3_600,
        (remainder % 3_600) / 60,
        remainder % 60,
        std::process::id()
    )
}

fn civil_from_days(days: i64) -> (i64, u32, u32) {
    let z = days + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let year = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = mp + if mp < 10 { 3 } else { -9 };
    (
        year + if month <= 2 { 1 } else { 0 },
        month as u32,
        day as u32,
    )
}

pub struct Prepared<'a> {
    pub path: &'a Path,
    pub staged: Option<&'a [u8]>,
    pub backup: Option<&'a [u8]>,
    pub after_sha256: Option<String>,
}

pub fn create(
    root: &Path,
    change: &str,
    archived_as: &str,
    specs: &[Prepared<'_>],
    from: &Path,
    to: &Path,
) -> Result<Journal, String> {
    let mut transaction = transaction_id();
    let mut suffix = 1;
    while root.join(JOURNAL_DIR).join(&transaction).exists() {
        transaction = format!("{}-{suffix}", transaction_id());
        suffix += 1;
    }
    let dir = root.join(JOURNAL_DIR).join(&transaction);
    fs::create_dir_all(&dir).map_err(|error| format!("cannot create journal: {error}"))?;
    let mut entries = Vec::new();
    for (index, spec) in specs.iter().enumerate() {
        let relative = spec
            .path
            .strip_prefix(root)
            .map_err(|_| "spec path is outside the root".to_owned())?
            .to_string_lossy()
            .replace('\\', "/");
        let staged_name = spec.staged.map(|_| format!("staged/{index}"));
        if let (Some(staged), Some(name)) = (spec.staged, &staged_name) {
            write_durable(&dir.join(name), staged)?;
        }
        let (pre_state, before, backup_name) = match spec.backup {
            Some(bytes) => {
                let name = format!("backup/{index}");
                write_durable(&dir.join(&name), bytes)?;
                ("file", sha256_file(spec.path), Some(name))
            }
            None => ("absent", None, None),
        };
        entries.push(SpecEntry {
            path: relative,
            pre_state: pre_state.to_owned(),
            before_sha256: before,
            after_sha256: spec.after_sha256.clone(),
            staged: staged_name,
            backup: backup_name,
        });
    }
    let journal = Journal {
        version: 1,
        transaction: transaction.clone(),
        root: root.display().to_string(),
        change: change.to_owned(),
        archived_as: archived_as.to_owned(),
        state: "applying".to_owned(),
        specs: entries,
        moved: MoveEntry {
            from: relative(root, from)?,
            to: relative(root, to)?,
            done: false,
        },
    };
    write_journal(&dir, &journal)?;
    Ok(journal)
}

pub fn write_journal(dir: &Path, journal: &Journal) -> Result<(), String> {
    let bytes = serde_json::to_vec_pretty(journal).map_err(|error| error.to_string())?;
    write_durable(&dir.join("journal.json"), &bytes)
}

fn write_durable(path: &Path, bytes: &[u8]) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|error| format!("cannot create journal: {error}"))?;
    }
    let temporary = path.with_extension(format!("tmp{}", std::process::id()));
    {
        let mut file = fs::File::create(&temporary)
            .map_err(|error| format!("cannot write {}: {error}", temporary.display()))?;
        file.write_all(bytes)
            .map_err(|error| format!("cannot write {}: {error}", temporary.display()))?;
        file.sync_all()
            .map_err(|error| format!("cannot flush {}: {error}", temporary.display()))?;
    }
    fs::rename(&temporary, path)
        .map_err(|error| format!("cannot publish {}: {error}", path.display()))
}

pub fn atomic_write(path: &Path, bytes: &[u8]) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)
            .map_err(|error| format!("cannot create {}: {error}", parent.display()))?;
    }
    let temporary = path.with_extension(format!("tmp{}", std::process::id()));
    {
        let mut file = fs::File::create(&temporary)
            .map_err(|error| format!("cannot write {}: {error}", temporary.display()))?;
        file.write_all(bytes)
            .map_err(|error| format!("cannot write {}: {error}", temporary.display()))?;
        file.sync_all()
            .map_err(|error| format!("cannot flush {}: {error}", temporary.display()))?;
    }
    fs::rename(&temporary, path)
        .map_err(|error| format!("cannot publish {}: {error}", path.display()))
}

pub fn remove(root: &Path, transaction: &str) {
    let directory = root.join(JOURNAL_DIR).join(transaction);
    let _ = fs::remove_dir_all(&directory);
    let _ = fs::remove_dir(root.join(JOURNAL_DIR));
    let _ = fs::remove_dir(root.join(".pentapro"));
}

pub fn load(root: &Path, transaction: &str) -> Result<(PathBuf, Journal), String> {
    if transaction.is_empty()
        || transaction.contains('/')
        || transaction.contains('\\')
        || transaction == ".."
    {
        return Err("Invalid transaction id.".to_owned());
    }
    let dir = root.join(JOURNAL_DIR).join(transaction);
    let bytes = fs::read(dir.join("journal.json"))
        .map_err(|_| format!("Transaction '{transaction}' not found."))?;
    let journal: Journal =
        serde_json::from_slice(&bytes).map_err(|_| "Journal is not valid.".to_owned())?;
    if journal.version != 1 {
        return Err("Journal version is not supported.".to_owned());
    }
    Ok((dir, journal))
}

fn restore_backup(
    _root: &Path,
    dir: &Path,
    entry: &SpecEntry,
    path: &Path,
    restored: &mut usize,
) -> Result<(), String> {
    let backup = entry
        .backup
        .as_deref()
        .ok_or_else(|| "Journal is missing a backup.".to_owned())?;
    let bytes = fs::read(dir.join(backup)).map_err(|_| "Journal backup is missing.".to_owned())?;
    atomic_write(path, &bytes)?;
    *restored += 1;
    Ok(())
}

pub struct RecoverReport {
    pub transaction: String,
    pub action: String,
    pub state: String,
    pub restored: usize,
    pub removed: usize,
    pub moved: bool,
}

pub fn recover(root: &Path, transaction: &str, action: &str) -> Result<RecoverReport, String> {
    if !matches!(action, "rollback" | "complete") {
        return Err("Action must be rollback or complete.".to_owned());
    }
    let _lock = Lock::acquire(root)?;
    let (dir, mut journal) = load(root, transaction)?;
    let canonical_root = fs::canonicalize(root).unwrap_or_else(|_| root.to_path_buf());
    let stored_root = PathBuf::from(&journal.root);
    if fs::canonicalize(&stored_root).unwrap_or(stored_root) != canonical_root {
        return Err("Journal belongs to a different root.".to_owned());
    }
    let mut restored = 0;
    let mut removed = 0;
    for entry in &journal.specs {
        let path = root.join(&entry.path);
        let current = sha256_file(&path);
        if action == "rollback" {
            if entry.pre_state == "absent" {
                match current.as_deref() {
                    None => {}
                    Some(hash) if entry.after_sha256.as_deref() == Some(hash) => {
                        fs::remove_file(&path).map_err(|error| {
                            format!("cannot remove {}: {error}", path.display())
                        })?;
                        removed += 1;
                    }
                    Some(_) => {
                        return Err(format!(
                            "Refusing to roll back {}: current content is neither the before nor the after state.",
                            entry.path
                        ));
                    }
                }
            } else {
                let before = entry
                    .before_sha256
                    .as_deref()
                    .ok_or_else(|| "Journal is missing a before hash.".to_owned())?;
                match current.as_deref() {
                    Some(hash) if hash == before => {}
                    Some(hash) if entry.after_sha256.as_deref() == Some(hash) => {
                        restore_backup(root, &dir, entry, &path, &mut restored)?;
                    }
                    None if entry.after_sha256.is_none() => {
                        restore_backup(root, &dir, entry, &path, &mut restored)?;
                    }
                    _ => {
                        return Err(format!(
                            "Refusing to roll back {}: current content does not match the journal.",
                            entry.path
                        ));
                    }
                }
            }
        } else if entry.after_sha256.is_none() {
            if current.is_none() {
                continue;
            }
            if current.as_deref() == entry.before_sha256.as_deref() {
                fs::remove_file(&path)
                    .map_err(|error| format!("cannot remove {}: {error}", path.display()))?;
                removed += 1;
            } else {
                return Err(format!(
                    "Refusing to complete {}: current content does not match the journal.",
                    entry.path
                ));
            }
        } else if current.as_deref() == entry.after_sha256.as_deref() {
            continue;
        } else if current.as_deref() == entry.before_sha256.as_deref() {
            let staged = entry
                .staged
                .as_deref()
                .ok_or_else(|| "Journal staged content is missing.".to_owned())?;
            let bytes = fs::read(dir.join(staged))
                .map_err(|_| "Journal staged content is missing.".to_owned())?;
            atomic_write(&path, &bytes)?;
            restored += 1;
        } else {
            return Err(format!(
                "Refusing to complete {}: current content does not match the journal.",
                entry.path
            ));
        }
    }
    let from = root.join(&journal.moved.from);
    let to = root.join(&journal.moved.to);
    let mut moved = false;
    if action == "rollback" {
        if to.is_dir() && !from.exists() {
            fs::rename(&to, &from).map_err(|error| format!("cannot restore change: {error}"))?;
            moved = true;
        } else if !(from.is_dir() && !to.exists()) {
            return Err(
                "Refusing to roll back: change location does not match the journal.".to_owned(),
            );
        }
    } else if from.is_dir() && !to.exists() {
        if let Some(parent) = to.parent() {
            fs::create_dir_all(parent)
                .map_err(|error| format!("cannot create archive: {error}"))?;
        }
        fs::rename(&from, &to).map_err(|error| format!("cannot complete change move: {error}"))?;
        moved = true;
    } else if !(to.is_dir() && !from.exists()) {
        return Err("Refusing to complete: change location does not match the journal.".to_owned());
    }
    journal.state = if action == "rollback" {
        "rolled-back".to_owned()
    } else {
        "completed".to_owned()
    };
    journal.moved.done = action == "complete";
    write_journal(&dir, &journal)?;
    Ok(RecoverReport {
        transaction: journal.transaction,
        action: action.to_owned(),
        state: journal.state,
        restored,
        removed,
        moved,
    })
}

fn relative(root: &Path, path: &Path) -> Result<String, String> {
    path.strip_prefix(root)
        .map(|relative| relative.to_string_lossy().replace('\\', "/"))
        .map_err(|_| "target is outside the root".to_owned())
}

pub fn journal_dir(root: &Path, transaction: &str) -> PathBuf {
    root.join(JOURNAL_DIR).join(transaction)
}
