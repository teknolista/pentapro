//! Native run-state compatibility with the Python factory helpers (I6 SL1).
//!
//! This module owns Git identity, the v1 source fingerprint, strict run.json
//! validation, the shared per-run lock and compare-and-swap saves. It never
//! executes record content and never mutates Git.

use crate::platform::PlatformOpenOptions;
use crate::strict_json::{self, Value};
use serde_json::json;
use sha2::{Digest, Sha256};
use std::collections::HashSet;
use std::fs;
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicU64, Ordering};

const RUNS: &str = "docs/agents/runs";
const LOCK: &str = ".run.lock";
const EMPTY_SHA256: &str = "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855";
const STATES: [&str; 12] = [
    "INTAKE",
    "CONTRACT",
    "PLAN",
    "BUILD",
    "VERIFY",
    "REVIEW",
    "RECORDS",
    "SHIP",
    "ARCHIVE",
    "RETROSPECTIVE",
    "DONE",
    "BLOCKED",
];
static TEMP: AtomicU64 = AtomicU64::new(0);

#[derive(Debug, Clone)]
pub(crate) struct Error {
    pub code: &'static str,
    pub message: String,
}

pub(crate) type Result<T> = std::result::Result<T, Error>;

pub(crate) fn error(code: &'static str, message: impl Into<String>) -> Error {
    Error {
        code,
        message: message.into(),
    }
}

fn io_error(path: &Path, e: io::Error) -> Error {
    error("io_error", format!("{}: {e}", path.display()))
}

pub(crate) fn git(cwd: &Path, args: &[&str]) -> Result<Vec<u8>> {
    let output = Command::new("git")
        .args(args)
        .current_dir(cwd)
        .output()
        .map_err(|e| error("io_error", format!("git: {e}")))?;
    if !output.status.success() {
        return Err(error(
            "io_error",
            format!(
                "git {} failed: {}",
                args.join(" "),
                String::from_utf8_lossy(&output.stderr).trim()
            ),
        ));
    }
    Ok(output.stdout)
}

pub(crate) fn same_project_root(recorded: Option<&str>, root: &Path) -> bool {
    let Some(recorded) = recorded else {
        return false;
    };
    fs::canonicalize(recorded).is_ok_and(|path| path == root)
}

pub(crate) fn project_root(project: &Path) -> Result<PathBuf> {
    let project = fs::canonicalize(project).map_err(|e| io_error(project, e))?;
    let top = git(&project, &["rev-parse", "--show-toplevel"])?;
    let top =
        String::from_utf8(top).map_err(|_| error("invalid_content", "Git root is not UTF-8"))?;
    let actual =
        fs::canonicalize(top.trim()).map_err(|e| error("io_error", format!("Git root: {e}")))?;
    if actual != project {
        return Err(error(
            "project_not_found",
            "--project must identify the target Git root",
        ));
    }
    for operation in [
        "MERGE_HEAD",
        "CHERRY_PICK_HEAD",
        "REVERT_HEAD",
        "rebase-merge",
        "rebase-apply",
    ] {
        let path = git(&project, &["rev-parse", "--git-path", operation])?;
        let path = String::from_utf8(path)
            .map_err(|_| error("invalid_content", "Git path is not UTF-8"))?;
        let path = PathBuf::from(path.trim());
        let path = if path.is_absolute() {
            path
        } else {
            project.join(path)
        };
        if path.exists() {
            return Err(error(
                "io_error",
                format!("Reconcile active Git operation before recording: {operation}"),
            ));
        }
    }
    Ok(project)
}

pub(crate) fn branch(project: &Path) -> Result<String> {
    let name = git(project, &["symbolic-ref", "--quiet", "--short", "HEAD"])?;
    let name = String::from_utf8(name)
        .map_err(|_| error("invalid_content", "Branch name is not UTF-8"))?;
    let name = name.trim().to_owned();
    if name.is_empty() {
        return Err(error(
            "invalid_content",
            "Detached HEAD is not a factory execution branch",
        ));
    }
    Ok(name)
}

#[derive(Clone, Debug, PartialEq)]
pub struct Snapshot {
    pub fingerprint: String,
    pub source: String,
    pub change: String,
    pub head: String,
}

fn python_ascii_path(bytes: &[u8]) -> String {
    strict_json::python_ascii_bytes(bytes)
}

fn excluded(relative: &[u8]) -> bool {
    if relative == b"docs/agents/runs".as_slice() || relative.starts_with(b"docs/agents/runs/") {
        return true;
    }
    if relative.contains(&b'/') {
        return false;
    }
    relative == b"AGENTS.log".as_slice() || relative.starts_with(b"AGENTS.log.")
}

fn in_changes(relative: &[u8]) -> bool {
    relative == b"pentapro/changes".as_slice() || relative.starts_with(b"pentapro/changes/")
}

fn in_archive(relative: &[u8]) -> bool {
    relative == b"pentapro/changes/archive".as_slice()
        || relative.starts_with(b"pentapro/changes/archive/")
}

fn in_agents(relative: &[u8]) -> bool {
    relative == b"docs/agents".as_slice() || relative.starts_with(b"docs/agents/")
}

pub(crate) fn fingerprint(project: &Path) -> Result<Snapshot> {
    Ok(scan(project)?.0)
}

pub(crate) fn scopes(project: &Path) -> Result<(Snapshot, Vec<(String, String)>)> {
    scan(project)
}

fn scan(project: &Path) -> Result<(Snapshot, Vec<(String, String)>)> {
    let root = project_root(project)?;
    let listing = git(
        &root,
        &[
            "ls-files",
            "--cached",
            "--others",
            "--exclude-standard",
            "-z",
        ],
    )?;
    let mut paths: Vec<Vec<u8>> = listing
        .split(|b| *b == 0)
        .filter(|p| !p.is_empty())
        .map(|p| p.to_vec())
        .collect();
    paths.sort();
    paths.dedup();
    let mut all = Sha256::new();
    let mut source = Sha256::new();
    let mut change = Sha256::new();
    let mut contracts: Vec<(String, String)> = Vec::new();
    for raw in paths {
        if excluded(&raw) {
            continue;
        }
        let relative = PathBuf::from(crate::platform::os_string_from_bytes(raw.clone()));
        let full = root.join(&relative);
        for parent in full.parent().unwrap().ancestors() {
            if parent == root {
                break;
            }
            if let Ok(metadata) = fs::symlink_metadata(parent)
                && metadata.file_type().is_symlink()
            {
                return Err(error(
                    "unsafe_path",
                    format!(
                        "Source inventory contains symlink parent: {}",
                        relative.display()
                    ),
                ));
            }
        }
        let metadata = match fs::symlink_metadata(&full) {
            Ok(metadata) => metadata,
            Err(e) if e.kind() == io::ErrorKind::NotFound => continue,
            Err(e) => return Err(io_error(&full, e)),
        };
        let (kind, mode, payload) = if metadata.file_type().is_symlink() {
            let target = fs::read_link(&full).map_err(|e| io_error(&full, e))?;
            (
                "symlink",
                "link",
                crate::platform::os_bytes(target.as_os_str()),
            )
        } else if metadata.is_file() {
            let before = fs::metadata(&full).map_err(|e| io_error(&full, e))?;
            let payload = fs::read(&full).map_err(|e| io_error(&full, e))?;
            let after = fs::metadata(&full).map_err(|e| io_error(&full, e))?;
            if (before.len(), crate::platform::file_token(&before))
                != (after.len(), crate::platform::file_token(&after))
            {
                return Err(error(
                    "invalid_content",
                    format!(
                        "Source changed during snapshot capture: {}",
                        relative.display()
                    ),
                ));
            }
            let mode = if crate::platform::is_executable(&before) {
                "executable"
            } else {
                "regular"
            };
            ("file", mode, payload)
        } else {
            return Err(error(
                "invalid_content",
                format!("Unsupported source input: {}", relative.display()),
            ));
        };
        let digest = Sha256::digest(&payload);
        let digest = digest.as_slice();
        let item = format!(
            "[{},\"{}\",\"{}\",\"{}\"]\n",
            python_ascii_path(&raw),
            kind,
            mode,
            hex(digest)
        );
        all.update(item.as_bytes());
        if in_changes(&raw) {
            if !in_archive(&raw) {
                change.update(item.as_bytes());
                contracts.push((String::from_utf8_lossy(&raw).into_owned(), hex(digest)));
            }
        } else if !in_agents(&raw) {
            source.update(item.as_bytes());
        }
    }
    let head = git(&root, &["rev-parse", "HEAD"])?;
    let head = String::from_utf8(head)
        .map_err(|_| error("invalid_content", "HEAD is not UTF-8"))?
        .trim()
        .to_owned();
    if !is_head(&head) {
        return Err(error("invalid_content", "Invalid HEAD"));
    }
    Ok((
        Snapshot {
            fingerprint: hex(all.finalize().as_slice()),
            source: hex(source.finalize().as_slice()),
            change: hex(change.finalize().as_slice()),
            head,
        },
        contracts,
    ))
}

fn hex(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        out.push_str(&format!("{byte:02x}"));
    }
    out
}

pub(crate) fn is_hash(value: &str) -> bool {
    value.len() == 64
        && value
            .bytes()
            .all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase())
}

fn is_head(value: &str) -> bool {
    (40..=64).contains(&value.len())
        && value
            .bytes()
            .all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase())
}

pub(crate) fn is_identifier(value: &str) -> bool {
    !value.is_empty()
        && value.split('-').all(|part| {
            !part.is_empty()
                && part
                    .bytes()
                    .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit())
        })
}

pub(crate) fn text(value: Option<&Value>) -> Option<&str> {
    value
        .and_then(Value::as_str)
        .filter(|s| !s.trim().is_empty())
}

pub(crate) fn fields(value: &Value, required: &[&str], label: &str) -> Result<()> {
    fields_with_optional(value, required, &[], label)
}

fn fields_with_optional(
    value: &Value,
    required: &[&str],
    optional: &[&str],
    label: &str,
) -> Result<()> {
    let object = value
        .as_object()
        .ok_or_else(|| error("invalid_content", format!("Invalid fields: {label}")))?;
    let keys: HashSet<&str> = object.iter().map(|(k, _)| k.as_str()).collect();
    let required: HashSet<&str> = required.iter().copied().collect();
    let allowed: HashSet<&str> = required.iter().chain(optional.iter()).copied().collect();
    if !required.is_subset(&keys) || !keys.is_subset(&allowed) {
        return Err(error("invalid_content", format!("Invalid fields: {label}")));
    }
    Ok(())
}

fn null_or_text(value: Option<&Value>) -> bool {
    value.is_none_or(|v| matches!(v, Value::Null) || text(Some(v)).is_some())
}

fn null_or_head(value: Option<&Value>) -> bool {
    value.is_none_or(|v| matches!(v, Value::Null) || v.as_str().is_some_and(is_head))
}

fn require(condition: bool, message: impl Into<String>) -> Result<()> {
    if condition {
        Ok(())
    } else {
        Err(error("invalid_content", message))
    }
}

fn text_list(value: Option<&Value>, label: &str) -> Result<()> {
    let items = value
        .and_then(Value::as_array)
        .ok_or_else(|| error("invalid_content", format!("Invalid {label}")))?;
    require(
        items
            .iter()
            .all(|item| item.as_str().is_some_and(|s| !s.trim().is_empty())),
        format!("Invalid {label}"),
    )
}

fn history_entry(record_version: u64, state: &str, orchestrator: &str, snapshot: &str) -> Value {
    Value::object([
        ("record_version", Value::uint(record_version)),
        ("state", Value::string(state)),
        ("orchestrator", Value::string(orchestrator)),
        ("snapshot", Value::string(snapshot)),
    ])
}

pub(crate) fn validate(record: &Value, current: Option<&Snapshot>) -> Result<()> {
    fields(
        record,
        &[
            "schema_version",
            "run_id",
            "record_version",
            "objective",
            "contracts",
            "repository",
            "orchestrator",
            "state",
            "snapshot",
            "gates",
            "tasks",
            "operations",
            "blockers",
            "next_action",
            "history",
        ],
        "run",
    )?;
    require(
        record.get("schema_version").and_then(Value::as_i64) == Some(1),
        "Unsupported schema",
    )?;
    let run_id =
        text(record.get("run_id")).ok_or_else(|| error("invalid_content", "Invalid run ID"))?;
    require(is_identifier(run_id), "Invalid run ID")?;
    let record_version = record
        .get("record_version")
        .and_then(Value::as_u64)
        .ok_or_else(|| error("invalid_content", "Invalid record version"))?;
    require(record_version >= 1, "Invalid record version")?;
    require(
        text(record.get("objective")).is_some()
            && text(record.get("orchestrator")).is_some()
            && text(record.get("next_action")).is_some(),
        "Objective, orchestrator and next action required",
    )?;
    let state =
        text(record.get("state")).ok_or_else(|| error("invalid_content", "Invalid state"))?;
    require(STATES.contains(&state), "Invalid state")?;
    text_list(record.get("contracts"), "contracts")?;
    text_list(record.get("blockers"), "blockers")?;
    let repository = record
        .get("repository")
        .ok_or_else(|| error("invalid_content", "Invalid repository"))?;
    fields(repository, &["root", "branch", "base_commit"], "repository")?;
    require(
        ["root", "branch", "base_commit"]
            .iter()
            .all(|key| text(repository.get(key)).is_some()),
        "Repository identity required",
    )?;
    let snapshot = record
        .get("snapshot")
        .ok_or_else(|| error("invalid_content", "Invalid snapshot"))?;
    fields(snapshot, &["fingerprint", "head"], "snapshot")?;
    let fingerprint_value = text(snapshot.get("fingerprint"))
        .ok_or_else(|| error("invalid_content", "Invalid fingerprint"))?;
    require(is_hash(fingerprint_value), "Invalid fingerprint")?;
    let head_value =
        text(snapshot.get("head")).ok_or_else(|| error("invalid_content", "Invalid HEAD"))?;
    require(is_head(head_value), "Invalid HEAD")?;
    if let Some(current) = current {
        require(
            fingerprint_value == current.fingerprint && head_value == current.head,
            "Record snapshot differs from actual project; reconcile before continuing",
        )?;
    }
    for group in ["gates", "tasks", "operations"] {
        let items = record
            .get(group)
            .and_then(Value::as_array)
            .ok_or_else(|| error("invalid_content", format!("Invalid {group}")))?;
        let mut ids = HashSet::new();
        for item in items {
            let id = text(item.get("id"))
                .ok_or_else(|| error("invalid_content", format!("Missing {group} ID")))?;
            require(ids.insert(id.to_owned()), format!("Duplicate {group} ID"))?;
        }
    }
    let gates = record.get("gates").and_then(Value::as_array).unwrap();
    for gate in gates {
        fields_with_optional(
            gate,
            &[
                "id", "kind", "required", "status", "snapshot", "evidence", "reason",
            ],
            &["basis"],
            "gate",
        )?;
        let basis = match gate.get("basis") {
            None => "all",
            Some(Value::String(value)) if ["source", "change", "all"].contains(&value.as_str()) => {
                value
            }
            _ => return Err(error("invalid_content", "Invalid gate basis")),
        };
        let kind = text(gate.get("kind")).unwrap_or("");
        require(
            ["check", "review", "spec-review"].contains(&kind),
            "Invalid gate kind",
        )?;
        require(
            gate.get("required").and_then(Value::as_bool).is_some(),
            "Gate required must be boolean",
        )?;
        let status = text(gate.get("status")).unwrap_or("");
        require(
            [
                "pending",
                "passed",
                "failed",
                "unavailable",
                "not-applicable",
            ]
            .contains(&status),
            "Invalid gate status",
        )?;
        match gate.get("snapshot") {
            Some(Value::Null) | None => {}
            Some(Value::String(value)) => require(is_hash(value), "Invalid gate snapshot")?,
            _ => return Err(error("invalid_content", "Invalid gate snapshot")),
        }
        require(
            null_or_text(gate.get("evidence")),
            "Invalid evidence reference",
        )?;
        require(
            gate.get("reason")
                .is_none_or(|v| matches!(v, Value::Null) || text(Some(v)).is_some()),
            "Invalid gate reason",
        )?;
        if status == "passed" {
            let gate_snapshot = gate.get("snapshot").and_then(Value::as_str);
            require(
                gate_snapshot.is_some_and(is_hash) && text(gate.get("evidence")).is_some(),
                format!(
                    "Passed gate has invalid snapshot or missing evidence: {}",
                    text(gate.get("id")).unwrap_or("")
                ),
            )?;
            if let Some(current) = current {
                let expected = match basis {
                    "source" => &current.source,
                    "change" => &current.change,
                    _ => &current.fingerprint,
                };
                if !(basis == "change" && current.change == EMPTY_SHA256) {
                    require(
                        gate_snapshot == Some(expected.as_str()),
                        format!(
                            "Passed gate has stale snapshot ({}): {}",
                            basis,
                            text(gate.get("id")).unwrap_or("")
                        ),
                    )?;
                }
            }
        }
        if status == "not-applicable" {
            require(
                gate.get("required").and_then(Value::as_bool) == Some(false)
                    && text(gate.get("reason")).is_some(),
                "Required gate cannot be marked not applicable",
            )?;
        }
    }
    let tasks = record.get("tasks").and_then(Value::as_array).unwrap();
    for task in tasks {
        fields(task, &["id", "owner", "status", "evidence"], "task")?;
        let status = text(task.get("status")).unwrap_or("");
        require(text(task.get("owner")).is_some(), "Invalid task")?;
        require(
            ["pending", "running", "done", "blocked"].contains(&status),
            "Invalid task",
        )?;
        require(null_or_text(task.get("evidence")), "Invalid task evidence")?;
        if status == "done" {
            require(
                text(task.get("evidence")).is_some(),
                "Completed task needs evidence reference",
            )?;
        }
    }
    let operations = record.get("operations").and_then(Value::as_array).unwrap();
    for operation in operations {
        fields(
            operation,
            &[
                "id",
                "kind",
                "authorization",
                "status",
                "expected_revision",
                "observation",
            ],
            "operation",
        )?;
        let kind = text(operation.get("kind")).unwrap_or("");
        require(
            [
                "commit", "push", "pr", "merge", "archive", "release", "deploy",
            ]
            .contains(&kind),
            "Invalid operation kind",
        )?;
        require(
            text(operation.get("authorization")).is_some(),
            "Operation needs authority reference",
        )?;
        let status = text(operation.get("status")).unwrap_or("");
        require(
            ["planned", "uncertain", "confirmed", "failed"].contains(&status),
            "Invalid operation status",
        )?;
        require(
            null_or_head(operation.get("expected_revision")),
            "Invalid expected revision",
        )?;
        require(
            null_or_text(operation.get("observation")),
            "Invalid operation observation",
        )?;
        if status == "confirmed" {
            require(
                text(operation.get("observation")).is_some(),
                "Confirmed operation needs observed evidence",
            )?;
            if kind == "commit" || kind == "push" {
                require(
                    operation
                        .get("expected_revision")
                        .and_then(Value::as_str)
                        .is_some(),
                    "Git confirmation needs revision",
                )?;
            }
        }
    }
    let history = record
        .get("history")
        .and_then(Value::as_array)
        .ok_or_else(|| error("invalid_content", "Invalid history"))?;
    for entry in history {
        fields(
            entry,
            &["record_version", "state", "orchestrator", "snapshot"],
            "history",
        )?;
        let version = entry
            .get("record_version")
            .and_then(Value::as_u64)
            .ok_or_else(|| error("invalid_content", "Invalid history entry"))?;
        require(version >= 1, "Invalid history entry")?;
        require(
            text(entry.get("state")).is_some_and(|s| STATES.contains(&s))
                && text(entry.get("orchestrator")).is_some(),
            "Invalid history entry",
        )?;
        require(
            entry
                .get("snapshot")
                .and_then(Value::as_str)
                .is_some_and(is_hash),
            "Invalid history snapshot",
        )?;
    }
    let versions: Vec<u64> = history
        .iter()
        .filter_map(|entry| entry.get("record_version").and_then(Value::as_u64))
        .collect();
    require(
        versions == (1..=record_version).collect::<Vec<_>>(),
        "Incomplete history",
    )?;
    let last = history.last().unwrap();
    let expected = history_entry(
        record_version,
        state,
        text(record.get("orchestrator")).unwrap(),
        fingerprint_value,
    );
    require(last == &expected, "History does not match current record")?;
    if state == "SHIP" || state == "DONE" {
        let blockers = record.get("blockers").and_then(Value::as_array).unwrap();
        require(
            blockers.is_empty(),
            "Resolve blockers before shipping or completion",
        )?;
        let contracts = record.get("contracts").and_then(Value::as_array).unwrap();
        require(
            !contracts.is_empty() && !gates.is_empty(),
            "Define contract references and gates before shipping or completion",
        )?;
        require(
            operations
                .iter()
                .all(|o| text(o.get("status")) != Some("uncertain")),
            "Reconcile uncertain effects before dependent shipping",
        )?;
        require(
            gates
                .iter()
                .filter(|g| g.get("required").and_then(Value::as_bool) == Some(true))
                .all(|g| text(g.get("status")) == Some("passed")),
            "Required gates pending or failed",
        )?;
    }
    if state == "DONE" {
        require(
            tasks.iter().all(|t| text(t.get("status")) == Some("done")),
            "Unfinished tasks",
        )?;
        require(
            operations
                .iter()
                .all(|o| text(o.get("status")) == Some("confirmed")),
            "Unconfirmed operations; inspect actual effects before retrying",
        )?;
    }
    Ok(())
}

pub(crate) fn record_path(project: &Path, run_id: &str) -> Result<PathBuf> {
    require(is_identifier(run_id), "Invalid run ID")?;
    let target = project.join(RUNS).join(run_id).join("run.json");
    for path in std::iter::once(target.as_path()).chain(target.as_path().ancestors()) {
        if path == project.parent().unwrap_or(project) {
            break;
        }
        let metadata = match fs::symlink_metadata(path) {
            Ok(metadata) => metadata,
            Err(e) if e.kind() == io::ErrorKind::NotFound => continue,
            Err(e) => return Err(io_error(path, e)),
        };
        require(
            !metadata.file_type().is_symlink(),
            "Refusing symlink record path",
        )?;
        if path == target.as_path() {
            require(
                metadata.is_file()
                    && crate::platform::single_link_path(path, &metadata)
                        .map_err(|e| error("unsafe_path", e.0))?,
                "Refusing non-regular or hard-linked record",
            )?;
        } else {
            require(metadata.is_dir(), "Record parent must be directory")?;
        }
    }
    Ok(target)
}

pub(crate) fn read_record(path: &Path) -> Result<Value> {
    let mut bytes = Vec::new();
    let mut file = fs::File::open(path).map_err(|e| {
        if e.kind() == io::ErrorKind::NotFound {
            error("run_not_found", "Run does not exist")
        } else {
            io_error(path, e)
        }
    })?;
    file.read_to_end(&mut bytes)
        .map_err(|e| io_error(path, e))?;
    strict_json::parse(&bytes).map_err(|e| error("invalid_content", e.0))
}

pub(crate) struct Lock {
    path: PathBuf,
}

impl Lock {
    pub(crate) fn acquire(target: &Path) -> Result<Self> {
        let path = target.parent().unwrap().join(LOCK);
        fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .private()
            .open(&path)
            .map_err(|e| {
                if e.kind() == io::ErrorKind::AlreadyExists {
                    error(
                        "run_locked",
                        format!(
                            "Operation lock exists: {} (inspect before recovery)",
                            path.display()
                        ),
                    )
                } else {
                    io_error(&path, e)
                }
            })?;
        Ok(Self { path })
    }
}

impl Drop for Lock {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.path);
    }
}

pub(crate) fn atomic_write(target: &Path, record: &Value) -> Result<()> {
    if let Ok(metadata) = fs::symlink_metadata(target)
        && (metadata.file_type().is_symlink()
            || !metadata.is_file()
            || !crate::platform::single_link_path(target, &metadata)
                .map_err(|e| error("unsafe_path", e.0))?)
    {
        return Err(error("unsafe_path", "Refusing unsafe state target"));
    }
    let parent = target.parent().unwrap();
    let name = format!(
        ".run-{}-{}",
        std::process::id(),
        TEMP.fetch_add(1, Ordering::Relaxed)
    );
    let temporary = parent.join(name);
    let mut file = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .private()
        .open(&temporary)
        .map_err(|e| io_error(&temporary, e))?;
    file.write_all(record.pretty().as_bytes())
        .map_err(|e| io_error(&temporary, e))?;
    file.sync_all().map_err(|e| io_error(&temporary, e))?;
    drop(file);
    fs::rename(&temporary, target).map_err(|e| {
        let _ = fs::remove_file(&temporary);
        io_error(target, e)
    })?;
    if let Err(e) = crate::platform::sync_dir(parent)
        && !matches!(
            e.kind(),
            io::ErrorKind::InvalidInput | io::ErrorKind::Unsupported
        )
    {
        return Err(io_error(parent, e));
    }
    Ok(())
}

fn initialize(
    project: &Path,
    run_id: &str,
    objective: &str,
    contracts: &[String],
    orchestrator: &str,
) -> Result<(PathBuf, Value)> {
    let root = project_root(project)?;
    let target = record_path(&root, run_id)?;
    let snapshot = fingerprint(&root)?;
    let branch = branch(&root)?;
    let mut record = Value::object([
        ("schema_version", Value::int(1)),
        ("run_id", Value::string(run_id)),
        ("record_version", Value::uint(1)),
        ("objective", Value::string(objective)),
        (
            "contracts",
            Value::Array(
                contracts
                    .iter()
                    .map(|c| Value::string(c.as_str()))
                    .collect(),
            ),
        ),
        (
            "repository",
            Value::object([
                ("root", Value::string(root.to_string_lossy())),
                ("branch", Value::string(branch)),
                ("base_commit", Value::string(snapshot.head.clone())),
            ]),
        ),
        ("orchestrator", Value::string(orchestrator)),
        ("state", Value::string("INTAKE")),
        (
            "snapshot",
            Value::object([
                ("fingerprint", Value::string(snapshot.fingerprint.clone())),
                ("head", Value::string(snapshot.head.clone())),
            ]),
        ),
        ("gates", Value::Array(vec![])),
        ("tasks", Value::Array(vec![])),
        ("operations", Value::Array(vec![])),
        ("blockers", Value::Array(vec![])),
        (
            "next_action",
            Value::string("Define scope, required gates and role packets."),
        ),
    ]);
    let entry = history_entry(1, "INTAKE", orchestrator, &snapshot.fingerprint);
    if let Value::Object(items) = &mut record {
        items.push(("history".into(), Value::Array(vec![entry])));
    }
    validate(&record, Some(&snapshot))?;
    fs::create_dir_all(target.parent().unwrap().parent().unwrap())
        .map_err(|e| io_error(target.parent().unwrap(), e))?;
    fs::create_dir(target.parent().unwrap()).map_err(|e| {
        if e.kind() == io::ErrorKind::AlreadyExists {
            error("already_exists", "Run already exists")
        } else {
            io_error(target.parent().unwrap(), e)
        }
    })?;
    let _lock = Lock::acquire(&target)?;
    atomic_write(&target, &record)?;
    Ok((target, record))
}

fn read_checked(
    project: &Path,
    run_id: &str,
    current: Option<&Snapshot>,
) -> Result<(PathBuf, Value)> {
    let root = project_root(project)?;
    let target = record_path(&root, run_id)?;
    let record = read_record(&target)?;
    validate(&record, current)?;
    let repository = record.get("repository").unwrap();
    require(
        same_project_root(text(repository.get("root")), &root),
        "Record project/run identity mismatch",
    )?;
    let branch_name = branch(&root)?;
    require(
        text(repository.get("branch")) == Some(branch_name.as_str()),
        "Branch changed; reconcile execution identity",
    )?;
    Ok((target, record))
}

pub(crate) fn read_identity(project: &Path, run_id: &str) -> Result<(PathBuf, Value)> {
    let root = project_root(project)?;
    let target = record_path(&root, run_id)?;
    let record = read_record(&target)?;
    validate(&record, None)?;
    let repository = record.get("repository").unwrap();
    if !same_project_root(text(repository.get("root")), &root) {
        return Err(error(
            "run_root_mismatch",
            "Record project/run identity mismatch",
        ));
    }
    let branch_name = branch(&root)?;
    if text(repository.get("branch")) != Some(branch_name.as_str()) {
        return Err(error(
            "run_branch_mismatch",
            "Branch changed; reconcile execution identity",
        ));
    }
    Ok((target, record))
}

pub(crate) fn reject_symlink_parents(root: &Path, path: &Path) -> Result<()> {
    for parent in path.parent().unwrap_or(path).ancestors() {
        if parent == root {
            break;
        }
        if let Ok(metadata) = fs::symlink_metadata(parent)
            && metadata.file_type().is_symlink()
        {
            return Err(error("unsafe_path", "Symlinked parent inside the project"));
        }
    }
    Ok(())
}

fn check_archived_change_gates(old: &Value, candidate: &Value, current: &Snapshot) -> Result<()> {
    if current.change != EMPTY_SHA256 {
        return Ok(());
    }
    let old_gates = old.get("gates").and_then(Value::as_array).unwrap_or(&[]);
    let candidate_gates = candidate
        .get("gates")
        .and_then(Value::as_array)
        .unwrap_or(&[]);
    for gate in candidate_gates {
        let basis = text(gate.get("basis")).unwrap_or("all");
        if basis != "change" || text(gate.get("status")) != Some("passed") {
            continue;
        }
        let id = text(gate.get("id")).unwrap_or("");
        if gate.get("snapshot").and_then(Value::as_str) == Some(EMPTY_SHA256) {
            return Err(error(
                "invalid_content",
                format!(
                    "Passed change-scope gate cannot be stamped with an empty active change scope: {id}"
                ),
            ));
        }
        let Some(old_gate) = old_gates
            .iter()
            .find(|old_gate| text(old_gate.get("id")) == Some(id))
        else {
            return Err(error(
                "invalid_content",
                format!("Passed change-scope gate must be preserved unchanged after archive: {id}"),
            ));
        };
        if old_gate != gate {
            return Err(error(
                "invalid_content",
                format!("Passed change-scope gate must be preserved unchanged after archive: {id}"),
            ));
        }
    }
    Ok(())
}

fn save(project: &Path, run_id: &str, candidate: Value, expected: u64) -> Result<Value> {
    let root = project_root(project)?;
    let target = record_path(&root, run_id)?;
    // Classify an absent run before creating the per-run lock, so a missing run
    // reports run_not_found instead of failing to create the lock file.
    if !target.parent().unwrap().is_dir() {
        return Err(error("run_not_found", "Run does not exist"));
    }
    let _lock = Lock::acquire(&target)?;
    let old = read_record(&target)?;
    validate(&old, None)?;
    if old.get("record_version").and_then(Value::as_u64) != Some(expected) {
        return Err(error(
            "run_version_conflict",
            "Concurrent record update; reread latest state",
        ));
    }
    let repository = old.get("repository").unwrap();
    let root_text = root.to_string_lossy().into_owned();
    if text(repository.get("root")) != Some(root_text.as_str()) {
        return Err(error("run_root_mismatch", "Project/run identity changed"));
    }
    let branch_name = branch(&root)?;
    if text(repository.get("branch")) != Some(branch_name.as_str()) {
        return Err(error(
            "run_branch_mismatch",
            "Branch changed; reconcile execution identity",
        ));
    }
    for key in ["schema_version", "run_id", "repository", "orchestrator"] {
        require(
            candidate.get(key) == old.get(key),
            format!("Immutable execution identity changed: {key}"),
        )?;
    }
    require(
        text(old.get("run_id")) == Some(run_id),
        "Project/run identity changed",
    )?;
    require(
        candidate.get("record_version").and_then(Value::as_u64) == Some(expected),
        "Candidate must preserve version and history; helper advances them",
    )?;
    require(
        candidate.get("history") == old.get("history"),
        "Candidate must preserve version and history; helper advances them",
    )?;
    let current = fingerprint(&root)?;
    let candidate_snapshot = candidate
        .get("snapshot")
        .ok_or_else(|| error("run_snapshot_stale", "Candidate snapshot missing"))?;
    if text(candidate_snapshot.get("fingerprint")) != Some(current.fingerprint.as_str())
        || text(candidate_snapshot.get("head")) != Some(current.head.as_str())
    {
        return Err(error(
            "run_snapshot_stale",
            "Record snapshot differs from actual project; reconcile before continuing",
        ));
    }
    check_archived_change_gates(&old, &candidate, &current)?;
    let mut candidate = candidate;
    let next = expected + 1;
    if let Value::Object(items) = &mut candidate {
        for (key, value) in items.iter_mut() {
            if key == "record_version" {
                *value = Value::uint(next);
            }
        }
        let state = text(candidate.get("state")).unwrap_or("INTAKE").to_owned();
        let orchestrator = text(candidate.get("orchestrator")).unwrap_or("").to_owned();
        let fingerprint_value = candidate
            .get("snapshot")
            .and_then(|s| s.get("fingerprint"))
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_owned();
        let entry = history_entry(next, &state, &orchestrator, &fingerprint_value);
        if let Some(Value::Array(history)) = candidate.get_mut("history") {
            history.push(entry);
        }
    }
    validate(&candidate, Some(&current))?;
    atomic_write(&target, &candidate)?;
    Ok(candidate)
}

pub(crate) fn status(
    project: &Path,
    run_id: &str,
    reconcile: bool,
) -> Result<(serde_json::Value, bool)> {
    let root = project_root(project)?;
    let target = record_path(&root, run_id)?;
    let record = read_record(&target)?;
    validate(&record, None)?;
    let current = fingerprint(&root)?;
    let stored = record.get("snapshot").unwrap();
    let stale = text(stored.get("fingerprint")) != Some(current.fingerprint.as_str())
        || text(stored.get("head")) != Some(current.head.as_str());
    let gates: Vec<Value> = record
        .get("gates")
        .and_then(Value::as_array)
        .map(|v| v.to_vec())
        .unwrap_or_default();
    let tasks: Vec<Value> = record
        .get("tasks")
        .and_then(Value::as_array)
        .map(|v| v.to_vec())
        .unwrap_or_default();
    let operations: Vec<Value> = record
        .get("operations")
        .and_then(Value::as_array)
        .map(|v| v.to_vec())
        .unwrap_or_default();
    let blockers: Vec<String> = record
        .get("blockers")
        .and_then(Value::as_array)
        .map(|v| {
            v.iter()
                .filter_map(Value::as_str)
                .map(str::to_owned)
                .collect()
        })
        .unwrap_or_default();
    let pending_gates: Vec<String> = gates
        .iter()
        .filter(|g| {
            g.get("required").and_then(Value::as_bool) == Some(true)
                && text(g.get("status")) != Some("passed")
        })
        .map(|g| text(g.get("id")).unwrap_or("").to_owned())
        .collect();
    let stale_gates: Vec<String> = gates
        .iter()
        .filter(|g| {
            if g.get("required").and_then(Value::as_bool) != Some(true)
                || text(g.get("status")) != Some("passed")
            {
                return false;
            }
            let basis = text(g.get("basis")).unwrap_or("all");
            if basis == "change" && current.change == EMPTY_SHA256 {
                return false;
            }
            text(g.get("snapshot"))
                != Some(match basis {
                    "source" => current.source.as_str(),
                    "change" => current.change.as_str(),
                    _ => current.fingerprint.as_str(),
                })
        })
        .map(|g| text(g.get("id")).unwrap_or("").to_owned())
        .collect();
    let uncertain: Vec<String> = operations
        .iter()
        .filter(|o| text(o.get("status")) == Some("uncertain"))
        .map(|o| text(o.get("id")).unwrap_or("").to_owned())
        .collect();
    let unfinished: Vec<String> = tasks
        .iter()
        .filter(|t| text(t.get("status")) != Some("done"))
        .map(|t| text(t.get("id")).unwrap_or("").to_owned())
        .collect();
    let plan_path = target.parent().unwrap().join("plan.json");
    let mut plan_present = false;
    let mut plan_invalid = false;
    let mut plan_diagnostics: Vec<String> = Vec::new();
    let mut plan_unfinished: Vec<String> = Vec::new();
    let mut duplicate_task_ids: Vec<String> = Vec::new();
    match crate::plan::read_plan(&plan_path) {
        Ok(plan) => {
            plan_present = true;
            if let Some(plan_tasks) = plan.get("tasks").and_then(Value::as_array) {
                let run_ids: HashSet<String> = tasks
                    .iter()
                    .filter_map(|t| text(t.get("id")).map(str::to_owned))
                    .collect();
                for task in plan_tasks {
                    let id = text(task.get("id")).unwrap_or("").to_owned();
                    if run_ids.contains(&id) && !duplicate_task_ids.contains(&id) {
                        duplicate_task_ids.push(id.clone());
                    }
                    if text(task.get("status")) != Some("done") && !id.is_empty() {
                        plan_unfinished.push(id);
                    }
                }
            } else {
                plan_invalid = true;
                plan_diagnostics.push("Invalid plan tasks".to_owned());
            }
        }
        Err(e) if e.code == "plan_missing" => {}
        Err(e) if e.code == "plan_invalid" => {
            plan_present = true;
            plan_invalid = true;
            plan_diagnostics.push(e.message);
        }
        Err(e) => return Err(e),
    }
    let open_invocations = open_invocations(&target)?;
    let findings = stale
        || !blockers.is_empty()
        || !pending_gates.is_empty()
        || !stale_gates.is_empty()
        || !uncertain.is_empty()
        || open_invocations > 0
        || plan_invalid
        || !plan_unfinished.is_empty()
        || !duplicate_task_ids.is_empty();
    let data = json!({
        "run_id": run_id,
        "record_version": record.get("record_version").and_then(Value::as_u64),
        "state": record.get("state").and_then(Value::as_str),
        "snapshot_stale": stale,
        "blockers": blockers,
        "pending_required_gates": pending_gates,
        "stale_required_gates": stale_gates,
        "uncertain_operations": uncertain,
        "unfinished_tasks": unfinished,
        "open_invocations": open_invocations,
        "plan_present": plan_present,
        "plan_invalid": plan_invalid,
        "plan_diagnostics": plan_diagnostics,
        "plan_unfinished_tasks": plan_unfinished,
        "duplicate_run_plan_task_ids": duplicate_task_ids,
    });
    Ok((data, reconcile && findings))
}

fn open_invocations(target: &Path) -> Result<usize> {
    let path = target.parent().unwrap().join("events.jsonl");
    let metadata = match fs::symlink_metadata(&path) {
        Ok(metadata) => metadata,
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(0),
        Err(e) => return Err(io_error(&path, e)),
    };
    if metadata.file_type().is_symlink()
        || !metadata.is_file()
        || !crate::platform::single_link_path(&path, &metadata)
            .map_err(|e| error("unsafe_path", e.0))?
    {
        return Err(error(
            "unsafe_path",
            "Refusing symlink, hard-linked or non-regular event file",
        ));
    }
    let bytes = match fs::read(&path) {
        Ok(bytes) => bytes,
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(0),
        Err(e) => return Err(io_error(&path, e)),
    };
    let mut open = HashSet::new();
    let mut closed = HashSet::new();
    for line in bytes.split(|b| *b == b'\n') {
        if line.is_empty() {
            continue;
        }
        let event = strict_json::parse(line).map_err(|e| error("events_invalid", e.0))?;
        let invocation = text(event.get("invocation_id")).unwrap_or("").to_owned();
        let kind = text(event.get("event_type")).unwrap_or("");
        if kind == "dispatch_requested" || kind == "dispatched" {
            open.insert(invocation.clone());
        } else {
            closed.insert(invocation);
        }
    }
    Ok(open.difference(&closed).count())
}

// ---- check-records (FSR-R1): read-only run/change prose consistency gate ----

const CHANGE_PREFIX: &str = "pentapro/changes/";

fn is_strict_archive_date(value: &str) -> bool {
    let bytes = value.as_bytes();
    bytes.len() == 10
        && bytes[4] == b'-'
        && bytes[7] == b'-'
        && bytes[..4].iter().all(|b| b.is_ascii_digit())
        && bytes[5..7].iter().all(|b| b.is_ascii_digit())
        && bytes[8..10].iter().all(|b| b.is_ascii_digit())
}

fn matches_archive_entry(entry_name: &str, active_name: &str) -> bool {
    if entry_name == active_name {
        return true;
    }
    if let Some(prefix) = entry_name.strip_suffix(&format!("_{active_name}")) {
        return is_strict_archive_date(prefix);
    }
    false
}

fn push_unique_path(list: &mut Vec<PathBuf>, path: PathBuf) {
    if !list.contains(&path) {
        list.push(path);
    }
}

fn push_unique_text(list: &mut Vec<String>, value: String) {
    if !list.contains(&value) {
        list.push(value);
    }
}

fn read_check_records_file(path: &Path, label: &str) -> Result<Vec<u8>> {
    let metadata = match fs::symlink_metadata(path) {
        Ok(metadata) => metadata,
        Err(e) if e.kind() == io::ErrorKind::NotFound => {
            return Err(error("invalid_content", format!("{label} is missing")));
        }
        Err(e) => return Err(io_error(path, e)),
    };
    if metadata.file_type().is_symlink() {
        return Err(error("unsafe_path", format!("{label} is a symlink")));
    }
    if !metadata.is_file() {
        return Err(error(
            "invalid_content",
            format!("{label} is not a regular file"),
        ));
    }
    match crate::platform::single_link_path(path, &metadata) {
        Ok(true) => {}
        Ok(false) => return Err(error("invalid_content", format!("{label} is hard-linked"))),
        Err(e) => return Err(error("unsafe_path", e.0)),
    }
    let mut file = crate::platform::open_read_nofollow(path).map_err(|e| io_error(path, e))?;
    let mut bytes = Vec::new();
    file.read_to_end(&mut bytes)
        .map_err(|e| io_error(path, e))?;
    Ok(bytes)
}

fn resolve_change_references(
    root: &Path,
    contracts: &[String],
) -> Result<(Vec<PathBuf>, Vec<PathBuf>, Vec<String>)> {
    let mut active: Vec<PathBuf> = Vec::new();
    let mut archived: Vec<PathBuf> = Vec::new();
    let mut missing: Vec<String> = Vec::new();
    for contract in contracts {
        if !contract.starts_with(CHANGE_PREFIX) {
            continue;
        }
        let rest = &contract[CHANGE_PREFIX.len()..];
        if rest.is_empty() || rest.contains('\\') {
            return Err(error("invalid_content", "malformed change reference"));
        }
        let segments: Vec<&str> = rest.split('/').collect();
        if segments
            .iter()
            .any(|segment| segment.is_empty() || *segment == "." || *segment == "..")
        {
            return Err(error("invalid_content", "malformed change reference"));
        }
        if segments[0] == "archive" {
            if segments.len() < 3 {
                if segments.len() == 2 && segments[1] == "README.md" {
                    continue;
                }
                return Err(error(
                    "invalid_content",
                    "archive change reference requires a directory and file",
                ));
            }
            let dir = segments[1];
            let path = root.join(CHANGE_PREFIX).join("archive").join(dir);
            reject_symlink_parents(root, &path)?;
            match fs::symlink_metadata(&path) {
                Ok(metadata) => {
                    if metadata.file_type().is_symlink() {
                        return Err(error(
                            "unsafe_path",
                            "archive change directory is a symlink",
                        ));
                    }
                    if !metadata.is_dir() {
                        return Err(error(
                            "invalid_content",
                            "archive change reference is not a directory",
                        ));
                    }
                    push_unique_path(&mut archived, path);
                }
                Err(e) if e.kind() == io::ErrorKind::NotFound => {
                    push_unique_text(&mut missing, format!("{}archive/{}", CHANGE_PREFIX, dir))
                }
                Err(e) => return Err(io_error(&path, e)),
            }
        } else {
            let name = segments[0];
            if segments.len() < 2 {
                return Err(error(
                    "invalid_content",
                    "change reference requires a file segment",
                ));
            }
            let active_path = root.join(CHANGE_PREFIX).join(name);
            reject_symlink_parents(root, &active_path)?;
            match fs::symlink_metadata(&active_path) {
                Ok(metadata) => {
                    if metadata.file_type().is_symlink() {
                        return Err(error("unsafe_path", "active change directory is a symlink"));
                    }
                    if !metadata.is_dir() {
                        return Err(error(
                            "invalid_content",
                            "active change reference is not a directory",
                        ));
                    }
                    push_unique_path(&mut active, active_path);
                }
                Err(e) if e.kind() == io::ErrorKind::NotFound => {
                    let archive_root = root.join(CHANGE_PREFIX).join("archive");
                    let archive_exists = match fs::symlink_metadata(&archive_root) {
                        Ok(metadata) => {
                            if metadata.file_type().is_symlink() {
                                return Err(error("unsafe_path", "archive directory is a symlink"));
                            }
                            if !metadata.is_dir() {
                                return Err(error(
                                    "invalid_content",
                                    "archive directory is not a directory",
                                ));
                            }
                            true
                        }
                        Err(e) if e.kind() == io::ErrorKind::NotFound => false,
                        Err(e) => return Err(io_error(&archive_root, e)),
                    };
                    let mut candidates: Vec<PathBuf> = Vec::new();
                    if archive_exists {
                        for entry in
                            fs::read_dir(&archive_root).map_err(|e| io_error(&archive_root, e))?
                        {
                            let entry = entry.map_err(|e| io_error(&archive_root, e))?;
                            let entry_name = entry.file_name().to_string_lossy().into_owned();
                            if !matches_archive_entry(&entry_name, name) {
                                continue;
                            }
                            let entry_path = entry.path();
                            let metadata = fs::symlink_metadata(&entry_path)
                                .map_err(|e| io_error(&entry_path, e))?;
                            if metadata.file_type().is_symlink() {
                                return Err(error(
                                    "unsafe_path",
                                    "matching archive entry is a symlink",
                                ));
                            }
                            if !metadata.is_dir() {
                                return Err(error(
                                    "invalid_content",
                                    "matching archive entry is not a directory",
                                ));
                            }
                            candidates.push(entry_path);
                        }
                    }
                    if candidates.len() > 1 {
                        return Err(error(
                            "invalid_content",
                            "ambiguous archived change for active reference",
                        ));
                    }
                    match candidates.into_iter().next() {
                        Some(path) => push_unique_path(&mut archived, path),
                        None => push_unique_text(&mut missing, format!("{CHANGE_PREFIX}{name}")),
                    }
                }
                Err(e) => return Err(io_error(&active_path, e)),
            }
        }
    }
    Ok((active, archived, missing))
}

fn normalize_task_token(token: &str) -> String {
    const TRAILING: [char; 5] = [':', ',', '.', ';', '`'];
    let mut value = token;
    loop {
        let trimmed = value.trim_end_matches(TRAILING);
        if trimmed == value {
            break;
        }
        value = trimmed;
    }
    value = value.trim_matches('`');
    value.trim_end_matches(TRAILING).to_string()
}

fn parse_checkboxes(text: &str) -> std::collections::HashMap<String, Vec<bool>> {
    let mut map: std::collections::HashMap<String, Vec<bool>> = std::collections::HashMap::new();
    for line in text.lines() {
        let trimmed = line.trim_start();
        match trimmed.as_bytes().first() {
            Some(b'-') | Some(b'*') => {}
            _ => continue,
        }
        let after = &trimmed[1..];
        if !after.starts_with(|c: char| c.is_whitespace()) {
            continue;
        }
        let after_ws = after.trim_start();
        let Some(inner) = after_ws.strip_prefix('[') else {
            continue;
        };
        let Some(close) = inner.find(']') else {
            continue;
        };
        let mark = &inner[..close];
        if mark.len() != 1 {
            continue;
        }
        let checked = match mark.as_bytes()[0] {
            b'x' | b'X' => true,
            b' ' => false,
            _ => continue,
        };
        let after_close = &inner[close + 1..];
        if !after_close.starts_with(|c: char| c.is_whitespace()) {
            continue;
        }
        let token = after_close.split_whitespace().next().unwrap_or("");
        if token.is_empty() {
            continue;
        }
        let id = normalize_task_token(token);
        if id.is_empty() {
            continue;
        }
        map.entry(id).or_default().push(checked);
    }
    map
}

fn relative_change_path(root: &Path, path: &Path) -> String {
    path.strip_prefix(root)
        .map(|relative| relative.to_string_lossy().replace('\\', "/"))
        .unwrap_or_else(|_| path.to_string_lossy().into_owned())
}

pub(crate) fn check_records(project: &Path, run_id: &str) -> Result<(serde_json::Value, bool)> {
    let root = project_root(project)?;
    let target = record_path(&root, run_id)?;
    let record = read_record(&target)?;
    validate(&record, None)?;
    if text(record.get("run_id")) != Some(run_id) {
        return Err(error(
            "invalid_content",
            "run record ID does not match requested run",
        ));
    }
    let repository = record
        .get("repository")
        .ok_or_else(|| error("invalid_content", "Invalid repository"))?;
    if !same_project_root(text(repository.get("root")), &root) {
        return Err(error(
            "run_root_mismatch",
            "Record project/run identity mismatch",
        ));
    }
    let state = text(record.get("state")).unwrap_or("").to_owned();
    let contracts: Vec<String> = record
        .get("contracts")
        .and_then(Value::as_array)
        .map(|items| {
            items
                .iter()
                .filter_map(Value::as_str)
                .map(str::to_owned)
                .collect()
        })
        .unwrap_or_default();
    let tasks: &[Value] = record.get("tasks").and_then(Value::as_array).unwrap_or(&[]);
    let (active, archived, missing) = resolve_change_references(&root, &contracts)?;
    if active.len() > 1 {
        return Err(error(
            "invalid_content",
            "multiple active changes referenced",
        ));
    }
    let mut findings: Vec<serde_json::Value> = Vec::new();
    for expected in &missing {
        findings.push(json!({
            "code": "change_missing",
            "task": null,
            "message": format!("linked change is missing: {expected}")
        }));
    }
    let (scope, applicable, change, tasks_checked);
    if let Some(active_path) = active.first() {
        let process_path = active_path.join("process.md");
        let change_file = active_path.join("change.md");
        read_check_records_file(&change_file, "change.md")?;
        let process_bytes = read_check_records_file(&process_path, "process.md")?;
        let process_text = String::from_utf8(process_bytes)
            .map_err(|_| error("invalid_content", "process.md is not valid UTF-8"))?;
        let checkboxes = parse_checkboxes(&process_text);
        for task in tasks {
            let id = text(task.get("id")).unwrap_or("");
            let status = text(task.get("status")).unwrap_or("");
            let matches: Vec<bool> = checkboxes.get(id).cloned().unwrap_or_default();
            if matches.is_empty() {
                findings.push(json!({
                    "code": "missing_task_checkbox",
                    "task": id,
                    "message": format!("run task '{id}' has no process.md checkbox")
                }));
            } else if matches.len() > 1 {
                let all_checked = matches.iter().all(|checked| *checked);
                let any_checked = matches.iter().any(|checked| *checked);
                let code = if all_checked != any_checked {
                    "conflicting_task_checkbox"
                } else {
                    "duplicate_task_checkbox"
                };
                findings.push(json!({
                    "code": code,
                    "task": id,
                    "message": format!("run task '{id}' has {} matching checkboxes", matches.len())
                }));
            } else {
                let checked = matches[0];
                if status == "done" && !checked {
                    findings.push(json!({
                        "code": "unchecked_done_task",
                        "task": id,
                        "message": format!("run task '{id}' is done but its checkbox is unchecked")
                    }));
                } else if status != "done" && checked {
                    findings.push(json!({
                        "code": "checked_unfinished_task",
                        "task": id,
                        "message": format!("run task '{id}' is {status} but its checkbox is checked")
                    }));
                }
            }
        }
        if state == "DONE" {
            findings.push(json!({
                "code": "done_change_active",
                "task": null,
                "message": "run state DONE requires the change to be archived"
            }));
        }
        scope = "active";
        applicable = true;
        change = Some(relative_change_path(&root, active_path));
        tasks_checked = tasks.len();
    } else if !archived.is_empty() {
        scope = "archived";
        applicable = false;
        change = if archived.len() == 1 {
            Some(relative_change_path(&root, &archived[0]))
        } else {
            None
        };
        tasks_checked = 0;
    } else if !missing.is_empty() {
        scope = "missing";
        applicable = false;
        change = None;
        tasks_checked = 0;
    } else {
        scope = "none";
        applicable = false;
        change = None;
        tasks_checked = 0;
    }
    let has_findings = !findings.is_empty();
    let data = json!({
        "run_id": run_id,
        "state": state,
        "scope": scope,
        "applicable": applicable,
        "change": change,
        "tasks_checked": tasks_checked,
        "findings": findings,
    });
    Ok((data, has_findings))
}

fn print_check_records_human(data: &serde_json::Value) {
    let run_id = data
        .get("run_id")
        .and_then(|v| v.as_str())
        .unwrap_or("unknown");
    let scope = data
        .get("scope")
        .and_then(|v| v.as_str())
        .unwrap_or("unknown");
    let findings = data
        .get("findings")
        .and_then(|v| v.as_array())
        .cloned()
        .unwrap_or_default();
    if !findings.is_empty() {
        println!(
            "Records check failed for run {run_id} ({} finding(s)):",
            findings.len()
        );
        for finding in &findings {
            let code = finding
                .get("code")
                .and_then(|v| v.as_str())
                .unwrap_or("unknown");
            let message = finding
                .get("message")
                .and_then(|v| v.as_str())
                .unwrap_or("");
            println!("  - [{code}] {message}");
        }
        return;
    }
    match scope {
        "active" => {
            let tasks = data
                .get("tasks_checked")
                .and_then(|v| v.as_u64())
                .unwrap_or(0);
            let change = data
                .get("change")
                .and_then(|v| v.as_str())
                .unwrap_or("unknown");
            println!(
                "Records consistent: run {run_id} ({tasks} tasks match process.md in {change})"
            );
        }
        "archived" => println!(
            "Records check not applicable: run {run_id} change is an archived frozen snapshot."
        ),
        _ => println!("Records check not applicable: run {run_id} links no change contract."),
    }
}

struct Args {
    command: String,
    project: PathBuf,
    json: bool,
    run_id: Option<String>,
    objective: Option<String>,
    contracts: Vec<String>,
    orchestrator: String,
    input: Option<PathBuf>,
    expect_version: Option<u64>,
}

fn parse_args(args: &[String]) -> std::result::Result<Args, String> {
    let command = args.first().ok_or("missing run command")?.clone();
    if ![
        "snapshot",
        "scope",
        "init",
        "check",
        "check-records",
        "save",
        "status",
        "reconcile",
    ]
    .contains(&command.as_str())
    {
        return Err(format!("unknown run command: {command}"));
    }
    if command == "check-records" {
        for argument in &args[1..] {
            if [
                "--objective",
                "--contract",
                "--orchestrator",
                "--input",
                "--expect-version",
            ]
            .iter()
            .any(|flag| argument == flag || argument.starts_with(&format!("{flag}=")))
            {
                return Err(format!("unexpected argument: {argument}"));
            }
        }
    }
    let mut parsed = Args {
        command,
        project: std::env::current_dir().map_err(|e| e.to_string())?,
        json: false,
        run_id: None,
        objective: None,
        contracts: Vec::new(),
        orchestrator: "main-session".into(),
        input: None,
        expect_version: None,
    };
    let mut index = 1;
    while index < args.len() {
        let argument = args[index].as_str();
        match argument {
            "--json" => parsed.json = true,
            "--project" => {
                index += 1;
                let value = args
                    .get(index)
                    .filter(|value| !value.starts_with("--"))
                    .ok_or("--project requires a value")?;
                parsed.project = PathBuf::from(value);
            }
            "--run-id" => {
                index += 1;
                let value = args
                    .get(index)
                    .filter(|value| !value.starts_with("--"))
                    .ok_or("--run-id requires a value")?;
                parsed.run_id = Some(value.clone());
            }
            "--objective" => {
                index += 1;
                let value = args
                    .get(index)
                    .filter(|value| !value.starts_with("--"))
                    .ok_or("--objective requires a value")?;
                parsed.objective = Some(value.clone());
            }
            "--contract" => {
                index += 1;
                let value = args
                    .get(index)
                    .filter(|value| !value.starts_with("--"))
                    .ok_or("--contract requires a value")?;
                parsed.contracts.push(value.clone());
            }
            "--orchestrator" => {
                index += 1;
                let value = args
                    .get(index)
                    .filter(|value| !value.starts_with("--"))
                    .ok_or("--orchestrator requires a value")?;
                parsed.orchestrator = value.clone();
            }
            "--input" => {
                index += 1;
                let value = args
                    .get(index)
                    .filter(|value| !value.starts_with("--"))
                    .ok_or("--input requires a value")?;
                parsed.input = Some(PathBuf::from(value));
            }
            "--expect-version" => {
                index += 1;
                let value = args
                    .get(index)
                    .filter(|value| !value.starts_with("--"))
                    .ok_or("--expect-version requires a value")?;
                parsed.expect_version = Some(
                    value
                        .parse()
                        .map_err(|_| "--expect-version must be a positive integer")?,
                );
            }
            _ => return Err(format!("unexpected argument: {argument}")),
        }
        index += 1;
    }
    Ok(parsed)
}

fn envelope(command: &str, data: serde_json::Value) -> serde_json::Value {
    json!({"schema_version": 1, "command": command, "data": data})
}

fn human_value(value: Option<&serde_json::Value>) -> String {
    match value {
        Some(serde_json::Value::String(text)) => text.clone(),
        Some(serde_json::Value::Bool(flag)) => flag.to_string(),
        Some(serde_json::Value::Number(number)) => number.to_string(),
        _ => "unknown".to_owned(),
    }
}

fn human_list(value: Option<&serde_json::Value>) -> String {
    value
        .and_then(serde_json::Value::as_array)
        .map(|items| {
            items
                .iter()
                .filter_map(serde_json::Value::as_str)
                .collect::<Vec<_>>()
                .join(", ")
        })
        .filter(|joined| !joined.is_empty())
        .unwrap_or_else(|| "none".to_owned())
}

fn print_human(command: &str, data: &serde_json::Value, findings: bool) {
    match command {
        "run snapshot" => println!(
            "Snapshot: {} at HEAD {}",
            human_value(data.get("fingerprint")),
            human_value(data.get("head"))
        ),
        "run scope" => {
            println!(
                "Scope: source {} change {} all {} at HEAD {}",
                human_value(data.get("source")),
                human_value(data.get("change")),
                human_value(data.get("all")),
                human_value(data.get("head"))
            );
            println!(
                "Contracts: {}",
                data.get("contracts")
                    .and_then(|value| value.as_object())
                    .map(|items| items.len().to_string())
                    .unwrap_or_else(|| "0".to_owned())
            );
        }
        "run init" => print_record("Initialized", data),
        "run check" => print_record("Checked", data),
        "run save" => print_record("Saved", data),
        "run status" | "run reconcile" => print_status(data, command == "run reconcile", findings),
        _ => println!("{command} completed."),
    }
}

fn print_record(action: &str, data: &serde_json::Value) {
    let record = data.get("record");
    println!(
        "{action} run {} (record version {}, state {})",
        human_value(data.get("run_id")),
        human_value(record.and_then(|record| record.get("record_version"))),
        human_value(record.and_then(|record| record.get("state")))
    );
}

fn print_status(data: &serde_json::Value, reconcile: bool, findings: bool) {
    println!(
        "Run {}: record version {}, state {}",
        human_value(data.get("run_id")),
        human_value(data.get("record_version")),
        human_value(data.get("state"))
    );
    println!(
        "Snapshot: {}",
        if data
            .get("snapshot_stale")
            .and_then(serde_json::Value::as_bool)
            == Some(true)
        {
            "stale"
        } else {
            "current"
        }
    );
    println!("Blockers: {}", human_list(data.get("blockers")));
    println!(
        "Pending required gates: {}",
        human_list(data.get("pending_required_gates"))
    );
    println!(
        "Stale required gates: {}",
        human_list(data.get("stale_required_gates"))
    );
    println!(
        "Uncertain operations: {}",
        human_list(data.get("uncertain_operations"))
    );
    println!(
        "Unfinished run tasks: {}",
        human_list(data.get("unfinished_tasks"))
    );
    println!(
        "Open invocations: {}",
        data.get("open_invocations")
            .and_then(serde_json::Value::as_u64)
            .unwrap_or(0)
    );
    let plan_invalid = data
        .get("plan_invalid")
        .and_then(serde_json::Value::as_bool)
        == Some(true);
    let plan = if plan_invalid {
        "invalid"
    } else if data
        .get("plan_present")
        .and_then(serde_json::Value::as_bool)
        == Some(true)
    {
        "present"
    } else {
        "absent"
    };
    println!("Plan: {plan}");
    println!(
        "Plan unfinished tasks: {}",
        human_list(data.get("plan_unfinished_tasks"))
    );
    println!(
        "Duplicate run/plan task IDs: {}",
        human_list(data.get("duplicate_run_plan_task_ids"))
    );
    if plan_invalid {
        println!(
            "Plan diagnostics: {}",
            human_list(data.get("plan_diagnostics"))
        );
    }
    if reconcile {
        println!(
            "Reconcile: {}",
            if findings {
                "findings present"
            } else {
                "consistent"
            }
        );
    }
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
    if error.code == "usage_error" { 2 } else { 1 }
}

pub fn cli(args: &[String]) -> i32 {
    if crate::factory::help_requested(args) {
        println!(
            "usage: pro5 run snapshot|scope|init|check|check-records|save|status|reconcile [--project <git-root>] [--run-id <id>] [--objective <text>] [--contract <ref>]... [--input <file>] [--expect-version <n>] [--json]"
        );
        println!(
            "Run records are stored at docs/agents/runs/<run-id>/run.json; --json wraps data in a schema_version 1 envelope."
        );
        return 0;
    }
    let json_requested = crate::factory::json_requested(args);
    let parsed = match parse_args(args) {
        Ok(parsed) => parsed,
        Err(message) => {
            return fail("run", json_requested, error("usage_error", message));
        }
    };
    let command = format!("run {}", parsed.command);
    if parsed.command == "status" || parsed.command == "reconcile" {
        let run_id = match parsed.run_id.as_deref() {
            Some(value) => value,
            None => {
                return fail(
                    &command,
                    parsed.json,
                    error("usage_error", "--run-id required"),
                );
            }
        };
        return match status(&parsed.project, run_id, parsed.command == "reconcile") {
            Ok((data, findings)) => {
                if parsed.json {
                    println!("{}", envelope(&command, data));
                } else {
                    print_human(&command, &data, findings);
                }
                if findings { 1 } else { 0 }
            }
            Err(error) => fail(&command, parsed.json, error),
        };
    }
    if parsed.command == "check-records" {
        let run_id = match parsed.run_id.as_deref() {
            Some(value) => value,
            None => {
                return fail(
                    &command,
                    parsed.json,
                    error("usage_error", "--run-id required"),
                );
            }
        };
        return match check_records(&parsed.project, run_id) {
            Ok((data, findings)) => {
                if parsed.json {
                    println!("{}", envelope(&command, data));
                } else {
                    print_check_records_human(&data);
                }
                if findings { 1 } else { 0 }
            }
            Err(error) => fail(&command, parsed.json, error),
        };
    }
    let result: Result<serde_json::Value> = (|| match parsed.command.as_str() {
        "snapshot" => {
            let snapshot = fingerprint(&parsed.project)?;
            Ok(json!({"fingerprint": snapshot.fingerprint, "head": snapshot.head}))
        }
        "scope" => {
            let (snapshot, contracts) = scopes(&parsed.project)?;
            let mut map = serde_json::Map::new();
            map.insert("source".into(), json!(snapshot.source));
            map.insert("change".into(), json!(snapshot.change));
            map.insert("all".into(), json!(snapshot.fingerprint));
            map.insert("head".into(), json!(snapshot.head));
            let contracts = contracts
                .into_iter()
                .map(|(k, v)| (k, json!(v)))
                .collect::<serde_json::Map<_, _>>();
            map.insert("contracts".into(), serde_json::Value::Object(contracts));
            Ok(serde_json::Value::Object(map))
        }
        "init" => {
            let run_id = parsed
                .run_id
                .as_deref()
                .ok_or_else(|| error("usage_error", "--run-id required"))?;
            let objective = parsed
                .objective
                .as_deref()
                .ok_or_else(|| error("usage_error", "--objective required"))?;
            let (target, record) = initialize(
                &parsed.project,
                run_id,
                objective,
                &parsed.contracts,
                &parsed.orchestrator,
            )?;
            let record_json: serde_json::Value =
                serde_json::from_str(&record.compact()).unwrap_or(serde_json::Value::Null);
            Ok(json!({
                "run_id": run_id,
                "path": target.to_string_lossy(),
                "record": record_json,
            }))
        }
        "check" => {
            let run_id = parsed
                .run_id
                .as_deref()
                .ok_or_else(|| error("usage_error", "--run-id required"))?;
            let root = project_root(&parsed.project)?;
            let snapshot = fingerprint(&root)?;
            let (_target, record) = read_checked(&root, run_id, Some(&snapshot))?;
            Ok(
                json!({"run_id": run_id, "record": serde_json::from_str::<serde_json::Value>(&record.compact()).unwrap_or(serde_json::Value::Null)}),
            )
        }
        "save" => {
            let run_id = parsed
                .run_id
                .as_deref()
                .ok_or_else(|| error("usage_error", "--run-id required"))?;
            let input = parsed
                .input
                .as_ref()
                .ok_or_else(|| error("usage_error", "--input required"))?;
            let expected = parsed
                .expect_version
                .ok_or_else(|| error("usage_error", "--expect-version required"))?;
            let root = project_root(&parsed.project)?;
            let target = record_path(&root, run_id)?;
            if fs::canonicalize(input).ok() == fs::canonicalize(&target).ok() {
                return Err(error(
                    "invalid_content",
                    "Use a separate candidate file; preserve the saved record",
                ));
            }
            let bytes = fs::read(input).map_err(|e| io_error(input, e))?;
            let candidate =
                strict_json::parse(&bytes).map_err(|e| error("invalid_content", e.0))?;
            let saved = save(&parsed.project, run_id, candidate, expected)?;
            Ok(
                json!({"run_id": run_id, "record": serde_json::from_str::<serde_json::Value>(&saved.compact()).unwrap_or(serde_json::Value::Null)}),
            )
        }
        _ => unreachable!(),
    })();
    match result {
        Ok(data) => {
            if parsed.json {
                println!("{}", envelope(&command, data));
            } else {
                print_human(&command, &data, false);
            }
            0
        }
        Err(error) => fail(&command, parsed.json, error),
    }
}
