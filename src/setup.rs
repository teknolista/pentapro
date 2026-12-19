//! I8 setup planning, authorization-bound application and explicit recovery.
//!
//! The plan is create-only plus idempotent `.gitignore`/`.gitattributes` line
//! ensures. Apply is journaled under the run directory and never automatic.
//! README/AGENTS/CLAUDE replacement or merging stays a manual item.

use crate::closeout::{self, object, sha256};
use crate::factory::{self, Opts};
use crate::run_state::{self, Result, error, is_identifier, project_root};
use crate::strict_json::Value;
use crate::time_util;
use serde_json::{Value as Json, json};
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

const ROUTES: [&str; 3] = ["plugin", "skills-cli", "manual"];
const DECISION_PATHS: [(&str, &str); 4] = [
    ("readme", "README.md"),
    ("license", "LICENSE"),
    ("agents_md", "AGENTS.md"),
    ("claude_md", "CLAUDE.md"),
];

struct Create {
    path: String,
    source: String,
    sha256: String,
}

struct Ensure {
    path: String,
    lines: Vec<String>,
}

struct Plan {
    plan_id: String,
    run_id: String,
    host: String,
    route: String,
    fingerprint: String,
    head: String,
    create: Vec<Create>,
    ensure: Vec<Ensure>,
    hash: String,
}

#[derive(Clone)]
struct Action {
    kind: String,
    path: String,
    source: Option<String>,
    lines: Vec<String>,
    before: Option<String>,
    after: Option<String>,
    backup: Option<String>,
    state: String,
    created: bool,
}

struct Journal {
    transaction_id: String,
    plan_id: String,
    run_id: String,
    status: String,
    created_at: String,
    updated_at: String,
    plan_sha256: String,
    authorization_sha256: String,
    pre_fingerprint: String,
    pre_head: String,
    result: Option<(String, String)>,
    actions: Vec<Action>,
}

pub(crate) fn cli(args: &[String]) -> i32 {
    if let Some(code) = factory::help(
        args,
        "setup",
        "usage: pro5 setup plan|apply|recover|git-templates [--project <git-root>] [--json] [--strict]",
        &[
            ("plan", "validate and canonicalize a strict setup plan"),
            (
                "apply",
                "apply an authorized plan with a recoverable journal",
            ),
            ("recover", "rollback or complete an interrupted transaction"),
            (
                "git-templates",
                "merge bundled .gitignore/.gitattributes defaults preserving existing rules",
            ),
        ],
    ) {
        return code;
    }
    let parsed = match Opts::parse(
        args,
        &[
            "project",
            "plan",
            "authorization",
            "run",
            "transaction",
            "action",
            "assets",
        ],
    ) {
        Ok(parsed) => parsed,
        Err(message) => return factory::usage_fail(args, "setup", &message),
    };
    let command = parsed.command();
    let action = parsed.words.get(1).map(String::as_str);
    let result = (|| -> Result<(Json, Vec<String>)> {
        let root = project_root(&parsed.project)?;
        match action {
            Some("plan") => plan_cli(&root, &parsed),
            Some("apply") => apply(&root, &parsed),
            Some("recover") => recover(&root, &parsed),
            Some("git-templates") => git_templates_cli(&root, &parsed),
            _ => Err(error(
                "usage_error",
                "usage: setup plan|apply|recover|git-templates",
            )),
        }
    })();
    match result {
        Ok((data, messages)) => {
            if action == Some("git-templates") && !parsed.json {
                if let Some(outcomes) = data.get("outcomes").and_then(|value| value.as_array()) {
                    for outcome in outcomes {
                        if let Some(line) = outcome.as_str() {
                            println!("{line}");
                        }
                    }
                }
                return 0;
            }
            factory::emit(&command, parsed.json, data, &messages, parsed.strict)
        }
        Err(e) => factory::fail(&command, parsed.json, e),
    }
}

fn python_splitlines(text: &str) -> Vec<String> {
    let mut lines = Vec::new();
    let mut current = String::new();
    let mut chars = text.chars().peekable();
    while let Some(ch) = chars.next() {
        if ch == '\r' {
            if chars.peek() == Some(&'\n') {
                chars.next();
            }
            lines.push(std::mem::take(&mut current));
        } else if ch == '\n' {
            lines.push(std::mem::take(&mut current));
        } else {
            current.push(ch);
        }
    }
    if !current.is_empty() {
        lines.push(current);
    }
    lines
}

fn merged_git_bytes(template: &[u8], existing: Option<&[u8]>) -> Result<Vec<u8>> {
    let Some(existing) = existing else {
        return Ok(template.to_vec());
    };
    let bom: &[u8] = if existing.starts_with(b"\xef\xbb\xbf") {
        b"\xef\xbb\xbf"
    } else {
        b""
    };
    let body = &existing[bom.len()..];
    let existing_text = std::str::from_utf8(body)
        .map_err(|_| error("invalid_content", "Existing Git template is not UTF-8"))?;
    let template_text = std::str::from_utf8(template)
        .map_err(|_| error("invalid_content", "Bundled Git template is not UTF-8"))?;
    let mut seen: std::collections::BTreeSet<String> =
        python_splitlines(existing_text).into_iter().collect();
    let mut missing = Vec::new();
    for line in python_splitlines(template_text) {
        if !line.is_empty() && seen.insert(line.clone()) {
            missing.push(line);
        }
    }
    if missing.is_empty() {
        return Ok(existing.to_vec());
    }
    let newline: &[u8] = if body.windows(2).any(|pair| pair == b"\r\n") {
        b"\r\n"
    } else {
        b"\n"
    };
    let mut result = bom.to_vec();
    for line in &missing {
        result.extend_from_slice(line.as_bytes());
        result.extend_from_slice(newline);
    }
    if !body.is_empty() {
        result.extend_from_slice(newline);
    }
    result.extend_from_slice(body);
    Ok(result)
}

fn snapshot_template(path: &Path) -> Result<Option<(Vec<u8>, Option<fs::Permissions>)>> {
    match fs::symlink_metadata(path) {
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(closeout::io_error(path, e)),
        Ok(metadata) => {
            if metadata.file_type().is_symlink()
                || !metadata.is_file()
                || !crate::platform::single_link_path(path, &metadata)
                    .map_err(|e| error("unsafe_path", e.0))?
            {
                return Err(error(
                    "unsafe_path",
                    format!(
                        "Refusing symlink, hard-linked or non-regular target: {}",
                        path.display()
                    ),
                ));
            }
            let bytes = fs::read(path).map_err(|e| closeout::io_error(path, e))?;
            Ok(Some((bytes, Some(metadata.permissions()))))
        }
    }
}

fn git_templates_cli(root: &Path, parsed: &Opts) -> Result<(Json, Vec<String>)> {
    let assets = if let Some(path) = parsed.get("assets") {
        PathBuf::from(path)
    } else {
        [
            root.join("skills/setup-pentapro/assets"),
            root.join(".agents/skills/setup-pentapro/assets"),
        ]
        .into_iter()
        .find(|candidate| candidate.is_dir())
        .ok_or_else(|| {
            error(
                "usage_error",
                "template assets directory not found; pass --assets",
            )
        })?
    };
    let templates = [
        (
            "gitignore",
            assets.join("gitignore"),
            root.join(".gitignore"),
        ),
        (
            "gitattributes",
            assets.join("gitattributes"),
            root.join(".gitattributes"),
        ),
    ];
    let mut prepared = Vec::new();
    for (name, template_path, target) in templates {
        let template =
            fs::read(&template_path).map_err(|e| closeout::io_error(&template_path, e))?;
        let before = snapshot_template(&target)?;
        let after = merged_git_bytes(
            &template,
            before.as_ref().map(|(bytes, _)| bytes.as_slice()),
        )?;
        prepared.push((name, target, before, after));
    }
    let mut outcomes = Vec::new();
    let mut changed = false;
    for (name, target, before, after) in prepared {
        let current = snapshot_template(&target)?;
        if current.as_ref().map(|(bytes, _)| bytes.as_slice())
            != before.as_ref().map(|(bytes, _)| bytes.as_slice())
        {
            return Err(error(
                "conflict",
                format!(
                    "Target changed during merge; inspect and rerun: {}",
                    target.display()
                ),
            ));
        }
        let before_bytes = before.as_ref().map(|(bytes, _)| bytes.as_slice());
        if Some(after.as_slice()) == before_bytes {
            outcomes.push(format!("unchanged .{name}"));
            continue;
        }
        changed = true;
        if before.is_none() {
            let mut file = fs::OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(&target)
                .map_err(|e| closeout::io_error(&target, e))?;
            use std::io::Write;
            file.write_all(&after)
                .map_err(|e| closeout::io_error(&target, e))?;
        } else {
            let staged = root.join(format!(
                ".pro5-git-template-{}-{}",
                std::process::id(),
                time_util::Timestamp::now().seconds
            ));
            {
                use std::io::Write;
                let mut file = fs::OpenOptions::new()
                    .write(true)
                    .create_new(true)
                    .open(&staged)
                    .map_err(|e| closeout::io_error(&staged, e))?;
                file.write_all(&after)
                    .map_err(|e| closeout::io_error(&staged, e))?;
            }
            if let Some((_, Some(permissions))) = &before {
                let _ = fs::set_permissions(&staged, permissions.clone());
            }
            if snapshot_template(&target)?.map(|(bytes, _)| bytes)
                != before_bytes.map(|b| b.to_vec())
            {
                let _ = fs::remove_file(&staged);
                return Err(error(
                    "conflict",
                    format!(
                        "Target changed during merge; inspect and rerun: {}",
                        target.display()
                    ),
                ));
            }
            if let Err(e) = fs::rename(&staged, &target) {
                let _ = fs::remove_file(&staged);
                return Err(closeout::io_error(&target, e));
            }
        }
        outcomes.push(format!(
            "{} .{name}",
            if before.is_none() {
                "created"
            } else {
                "merged"
            }
        ));
    }
    Ok((
        json!({"root": root.to_string_lossy(), "outcomes": outcomes, "changed": changed}),
        Vec::new(),
    ))
}

fn plan_cli(root: &Path, parsed: &Opts) -> Result<(Json, Vec<String>)> {
    let input = parsed.required("plan")?;
    let value = factory::read_json(input, "plan_invalid")?;
    let plan = validate_plan(root, &value)?;
    let mut messages = Vec::new();
    let current = run_state::fingerprint(root)?;
    if plan.fingerprint != current.source {
        messages.push(format!(
            "snapshot_stale: plan snapshot {} differs from the current source snapshot {}",
            plan.fingerprint, current.source
        ));
    }
    let findings: Vec<Json> = messages
        .iter()
        .map(|message| {
            let (code, rest) = message.split_once(": ").unwrap_or(("finding", message));
            json!({"code": code, "message": rest})
        })
        .collect();
    let data = json!({
        "plan": factory::serde(&value),
        "plan_sha256": plan.hash,
        "run_id": plan.run_id,
        "host": plan.host,
        "route": plan.route,
        "current_source": current.source,
        "findings": findings,
    });
    Ok((data, messages))
}

fn validate_plan(root: &Path, value: &Value) -> Result<Plan> {
    let fields: Vec<&str> = value
        .as_object()
        .ok_or_else(|| error("plan_invalid", "Plan must be an object"))?
        .iter()
        .map(|(key, _)| key.as_str())
        .collect();
    let allowed = [
        "schema_version",
        "plan_id",
        "run_id",
        "host",
        "route",
        "snapshot",
        "decisions",
        "create",
        "ensure_lines",
        "preserve",
        "manual",
    ];
    if fields.len() != allowed.len() || fields.iter().any(|field| !allowed.contains(field)) {
        return Err(error("plan_invalid", "Unknown or missing plan fields"));
    }
    if value.get("schema_version").and_then(Value::as_u64) != Some(1) {
        return Err(error("plan_invalid", "schema_version must be 1"));
    }
    let plan_id = identifier(value, "plan_id")?;
    let run_id = identifier(value, "run_id")?;
    let host = text(value, "host")?;
    if !crate::host::CATALOG
        .iter()
        .any(|(name, _, _)| name == &host)
    {
        return Err(error("plan_invalid", format!("Unsupported host: {host}")));
    }
    let route = text(value, "route")?;
    if !ROUTES.contains(&route.as_str()) {
        return Err(error("plan_invalid", format!("Unsupported route: {route}")));
    }
    let snapshot = value
        .get("snapshot")
        .ok_or_else(|| error("plan_invalid", "snapshot is required"))?;
    strict_fields(snapshot, &["fingerprint", "head"], "snapshot")?;
    let fingerprint = text(snapshot, "fingerprint")?;
    if !run_state::is_hash(&fingerprint) {
        return Err(error("plan_invalid", "Invalid snapshot fingerprint"));
    }
    let head = text(snapshot, "head")?;
    if !(40..=64).contains(&head.len())
        || !head
            .bytes()
            .all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase())
    {
        return Err(error("plan_invalid", "Invalid snapshot head"));
    }
    let decisions_value = value
        .get("decisions")
        .ok_or_else(|| error("plan_invalid", "decisions is required"))?;
    strict_fields(
        decisions_value,
        &["readme", "license", "agents_md", "claude_md"],
        "decisions",
    )?;
    let mut decisions = BTreeMap::new();
    for (key, allowed_values) in [
        ("readme", &["preserve", "create"][..]),
        ("license", &["preserve", "create", "none"][..]),
        ("agents_md", &["preserve", "create"][..]),
        ("claude_md", &["preserve", "create", "skip"][..]),
    ] {
        let decision = text(decisions_value, key)?;
        if !allowed_values.contains(&decision.as_str()) {
            return Err(error(
                "plan_invalid",
                format!("Invalid decision for {key}: {decision}"),
            ));
        }
        decisions.insert(key.to_owned(), decision);
    }
    let create_values = array(value, "create")?;
    let mut create = Vec::new();
    let mut create_paths = Vec::new();
    for item in create_values {
        strict_fields(item, &["path", "source", "sha256"], "create action")?;
        let path = text(item, "path")?;
        closeout::validate_relative(&path)?;
        if path.starts_with("docs/agents/runs/") || path == "docs/agents/runs" {
            return Err(error(
                "plan_invalid",
                "create target cannot be a run record",
            ));
        }
        if is_legacy_log(&path) {
            return Err(error(
                "plan_invalid",
                "create target cannot be a legacy log",
            ));
        }
        if create_paths.contains(&path) {
            return Err(error("plan_invalid", "Duplicate create target"));
        }
        let source = text(item, "source")?;
        closeout::validate_relative(&source)?;
        if source.starts_with("docs/agents/runs/") {
            return Err(error(
                "plan_invalid",
                "create source cannot be a run record",
            ));
        }
        let digest = text(item, "sha256")?;
        if !run_state::is_hash(&digest) {
            return Err(error("plan_invalid", "Invalid create sha256"));
        }
        let source_bytes = closeout::read_managed(root, &source, "create source")?;
        if sha256(&source_bytes) != digest {
            return Err(error(
                "plan_invalid",
                format!("create source hash mismatch: {source}"),
            ));
        }
        let target = managed_target(root, &path)?;
        if target.exists() {
            let existing = fs::read(&target).map_err(|e| closeout::io_error(&target, e))?;
            if existing != source_bytes {
                return Err(error(
                    "conflict",
                    format!("create target already exists with different content: {path}"),
                ));
            }
        }
        create_paths.push(path.clone());
        create.push(Create {
            path,
            source,
            sha256: digest,
        });
    }
    let ensure_values = array(value, "ensure_lines")?;
    let mut ensure = Vec::new();
    let mut seen_lines: Vec<(String, String)> = Vec::new();
    let mut ensure_paths: Vec<String> = Vec::new();
    for item in ensure_values {
        strict_fields(item, &["path", "lines"], "ensure_lines action")?;
        let path = text(item, "path")?;
        if path != ".gitignore" && path != ".gitattributes" {
            return Err(error(
                "plan_invalid",
                format!("ensure_lines target is not supported: {path}"),
            ));
        }
        if ensure_paths.contains(&path) {
            return Err(error("plan_invalid", "Duplicate ensure_lines target"));
        }
        if create_paths.contains(&path) {
            return Err(error(
                "plan_invalid",
                "ensure_lines target cannot also be a create target",
            ));
        }
        managed_target(root, &path)?;
        let lines = value
            .get("ensure_lines")
            .and_then(|_| item.get("lines"))
            .and_then(Value::as_array)
            .ok_or_else(|| error("plan_invalid", "Invalid ensure_lines lines"))?;
        let mut collected = Vec::new();
        for line in lines {
            let line = line
                .as_str()
                .filter(|line| !line.is_empty() && !line.contains(['\r', '\n']))
                .ok_or_else(|| error("plan_invalid", "Invalid ensure_lines line"))?;
            if seen_lines
                .iter()
                .any(|(seen_path, seen)| seen == line && seen_path == &path)
            {
                return Err(error("plan_invalid", "Duplicate ensure_lines line"));
            }
            if seen_lines.iter().any(|(_, seen)| seen == line) {
                return Err(error(
                    "plan_invalid",
                    "ensure_lines line appears more than once in the plan",
                ));
            }
            seen_lines.push((path.clone(), line.to_owned()));
            collected.push(line.to_owned());
        }
        if collected.is_empty() {
            return Err(error(
                "plan_invalid",
                "ensure_lines must contain at least one line",
            ));
        }
        ensure_paths.push(path.clone());
        ensure.push(Ensure {
            path,
            lines: collected,
        });
    }
    for (key, conventional) in DECISION_PATHS {
        let decision = decisions[key].as_str();
        let has_create = create.iter().any(|action| action.path == conventional);
        match decision {
            "create" => {
                if !has_create {
                    return Err(error(
                        "plan_invalid",
                        format!(
                            "decision {key}=create requires a create action for {conventional}"
                        ),
                    ));
                }
            }
            "preserve" => {
                if has_create {
                    return Err(error(
                        "plan_invalid",
                        format!(
                            "decision {key}=preserve forbids a create action for {conventional}"
                        ),
                    ));
                }
                if !root.join(conventional).is_file() {
                    return Err(error(
                        "plan_invalid",
                        format!("decision {key}=preserve requires an existing {conventional}"),
                    ));
                }
            }
            _ => {
                if has_create {
                    return Err(error(
                        "plan_invalid",
                        format!("decision {key}={decision} forbids a create action"),
                    ));
                }
            }
        }
    }
    let preserve_values = array(value, "preserve")?;
    let mut preserve = Vec::new();
    for item in preserve_values {
        strict_fields(item, &["path", "reason"], "preserve entry")?;
        let path = text(item, "path")?;
        let full = managed_target(root, &path)?;
        if !full.is_file() {
            return Err(error(
                "plan_invalid",
                format!("preserve path does not exist: {path}"),
            ));
        }
        if preserve.contains(&path) {
            return Err(error("plan_invalid", "Duplicate preserve path"));
        }
        if create_paths.contains(&path) {
            return Err(error(
                "plan_invalid",
                "preserve path cannot also be a create target",
            ));
        }
        preserve.push(path);
    }
    let manual_values = array(value, "manual")?;
    for item in manual_values {
        strict_fields(item, &["path", "reason"], "manual entry")?;
        let path = text(item, "path")?;
        closeout::validate_relative(&path)?;
    }
    let hash = sha256(value.compact_sorted().as_bytes());
    let _ = (&decisions, &preserve);
    Ok(Plan {
        plan_id,
        run_id,
        host,
        route,
        fingerprint,
        head,
        create,
        ensure,
        hash,
    })
}

fn managed_target(root: &Path, path: &str) -> Result<PathBuf> {
    let full = closeout::safe_join(root, path)?;
    match fs::symlink_metadata(&full) {
        Ok(metadata) if metadata.file_type().is_symlink() => Err(error(
            "unsafe_path",
            format!("Refusing symlinked target: {path}"),
        )),
        Ok(metadata) if !metadata.is_file() => Err(error(
            "unsafe_path",
            format!("Refusing non-regular target: {path}"),
        )),
        Ok(metadata)
            if !crate::platform::single_link_path(&full, &metadata)
                .map_err(|e| error("unsafe_path", e.0))? =>
        {
            Err(error(
                "unsafe_path",
                format!("Refusing linked target: {path}"),
            ))
        }
        Ok(_) => Ok(full),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(full),
        Err(e) => Err(closeout::io_error(&full, e)),
    }
}

fn read_target(root: &Path, path: &str) -> Result<Option<Vec<u8>>> {
    let target = managed_target(root, path)?;
    match fs::symlink_metadata(&target) {
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(closeout::io_error(&target, e)),
        Ok(_) => Ok(Some(closeout::read_transaction_file(
            &target,
            "setup target",
        )?)),
    }
}

fn create_parent(root: &Path, path: &str) -> Result<()> {
    if let Some(parent) = Path::new(path).parent() {
        let relative = parent.to_string_lossy();
        if relative.is_empty() {
            return Ok(());
        }
        closeout::create_dir_safe(root, &relative)?;
    }
    Ok(())
}

fn target_mode(root: &Path, path: &str) -> u32 {
    fs::metadata(root.join(path))
        .map(|metadata| crate::platform::mode_bits(&metadata).unwrap_or(0))
        .unwrap_or(0o644)
}

fn is_legacy_log(path: &str) -> bool {
    let name = path.rsplit('/').next().unwrap_or(path);
    name == "AGENTS.log" || name.starts_with("AGENTS.log.")
}

fn strict_fields(value: &Value, allowed: &[&str], label: &str) -> Result<()> {
    let fields: Vec<&str> = value
        .as_object()
        .ok_or_else(|| error("plan_invalid", format!("{label} must be an object")))?
        .iter()
        .map(|(key, _)| key.as_str())
        .collect();
    if fields.len() != allowed.len() || fields.iter().any(|field| !allowed.contains(field)) {
        return Err(error(
            "plan_invalid",
            format!("Unknown or missing fields in {label}"),
        ));
    }
    Ok(())
}

fn text(value: &Value, key: &str) -> Result<String> {
    value
        .get(key)
        .and_then(Value::as_str)
        .map(str::to_owned)
        .ok_or_else(|| error("plan_invalid", format!("{key} must be a string")))
}

fn identifier(value: &Value, key: &str) -> Result<String> {
    let text = text(value, key)?;
    if !is_identifier(&text) {
        return Err(error(
            "plan_invalid",
            format!("{key} must be lowercase hyphenated"),
        ));
    }
    Ok(text)
}

fn array<'a>(value: &'a Value, key: &str) -> Result<&'a [Value]> {
    value
        .get(key)
        .and_then(Value::as_array)
        .ok_or_else(|| error("plan_invalid", format!("{key} must be an array")))
}

fn run_record(root: &Path, run_id: &str) -> Result<PathBuf> {
    let path = closeout::safe_join(root, &format!("docs/agents/runs/{run_id}/run.json"))?;
    match fs::symlink_metadata(&path) {
        Ok(metadata) => {
            let unsafe_record = metadata.file_type().is_symlink()
                || !metadata.is_file()
                || !crate::platform::single_link_path(&path, &metadata)
                    .map_err(|e| error("unsafe_path", e.0))?;
            if unsafe_record {
                Err(error(
                    "unsafe_path",
                    format!("Refusing unsafe run record: docs/agents/runs/{run_id}/run.json"),
                ))
            } else {
                Ok(path)
            }
        }
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            Err(error("not_found", format!("Run does not exist: {run_id}")))
        }
        Err(e) => Err(closeout::io_error(&path, e)),
    }
}

fn journal_target(root: &Path, run_id: &str, plan_id: &str) -> Result<PathBuf> {
    closeout::safe_join(
        root,
        &format!("docs/agents/runs/{run_id}/setup/{plan_id}/journal.json"),
    )
}

fn load_journal(path: &Path) -> Result<Journal> {
    let bytes = closeout::read_transaction_file(path, "journal")?;
    let value = crate::strict_json::parse(&bytes).map_err(|e| error("invalid_content", e.0))?;
    parse_journal(&value)
}

fn parse_journal(value: &Value) -> Result<Journal> {
    let fields: Vec<&str> = value
        .as_object()
        .ok_or_else(|| error("invalid_content", "Journal must be an object"))?
        .iter()
        .map(|(key, _)| key.as_str())
        .collect();
    let allowed = [
        "schema_version",
        "transaction_id",
        "plan_id",
        "run_id",
        "status",
        "created_at",
        "updated_at",
        "plan_sha256",
        "authorization_sha256",
        "pre_apply_snapshot",
        "result_snapshot",
        "actions",
    ];
    if fields.len() != allowed.len() || fields.iter().any(|field| !allowed.contains(field)) {
        return Err(error(
            "invalid_content",
            "Unknown or missing journal fields",
        ));
    }
    if value.get("schema_version").and_then(Value::as_u64) != Some(1) {
        return Err(error("invalid_content", "Journal schema_version must be 1"));
    }
    let pre = value
        .get("pre_apply_snapshot")
        .ok_or_else(|| error("invalid_content", "pre_apply_snapshot is required"))?;
    let (pre_fingerprint, pre_head) = snapshot_pair(pre)?;
    let result = match value.get("result_snapshot") {
        Some(Value::Null) => None,
        Some(snapshot) => {
            let (fingerprint, head) = snapshot_pair(snapshot)?;
            Some((fingerprint, head))
        }
        None => return Err(error("invalid_content", "result_snapshot is required")),
    };
    let actions = value
        .get("actions")
        .and_then(Value::as_array)
        .ok_or_else(|| error("invalid_content", "actions must be an array"))?
        .iter()
        .map(parse_action)
        .collect::<Result<Vec<_>>>()?;
    let status = text(value, "status")?;
    if !["applying", "complete", "failed", "rolled_back"].contains(&status.as_str()) {
        return Err(error("invalid_content", "Invalid journal status"));
    }
    Ok(Journal {
        transaction_id: text(value, "transaction_id")?,
        plan_id: text(value, "plan_id")?,
        run_id: text(value, "run_id")?,
        status,
        created_at: text(value, "created_at")?,
        updated_at: text(value, "updated_at")?,
        plan_sha256: text(value, "plan_sha256")?,
        authorization_sha256: text(value, "authorization_sha256")?,
        pre_fingerprint,
        pre_head,
        result,
        actions,
    })
}

fn snapshot_pair(value: &Value) -> Result<(String, String)> {
    strict_fields(value, &["fingerprint", "head"], "snapshot")?;
    Ok((text(value, "fingerprint")?, text(value, "head")?))
}

fn parse_action(value: &Value) -> Result<Action> {
    let kind = text(value, "kind")?;
    let action = match kind.as_str() {
        "create" => {
            strict_fields(
                value,
                &[
                    "kind",
                    "path",
                    "source",
                    "before_sha256",
                    "after_sha256",
                    "backup",
                    "state",
                    "created",
                ],
                "create action",
            )?;
            Action {
                kind,
                path: text(value, "path")?,
                source: Some(text(value, "source")?),
                lines: Vec::new(),
                before: optional_hash(value, "before_sha256")?,
                after: optional_hash(value, "after_sha256")?,
                backup: optional_text(value, "backup")?,
                state: text(value, "state")?,
                created: value
                    .get("created")
                    .and_then(Value::as_bool)
                    .ok_or_else(|| error("invalid_content", "created must be a boolean"))?,
            }
        }
        "ensure_lines" => {
            strict_fields(
                value,
                &[
                    "kind",
                    "path",
                    "lines",
                    "before_sha256",
                    "after_sha256",
                    "backup",
                    "state",
                    "created",
                ],
                "ensure_lines action",
            )?;
            let lines = value
                .get("lines")
                .and_then(Value::as_array)
                .ok_or_else(|| error("invalid_content", "lines must be an array"))?
                .iter()
                .map(|line| {
                    line.as_str()
                        .map(str::to_owned)
                        .ok_or_else(|| error("invalid_content", "Invalid journal line"))
                })
                .collect::<Result<Vec<_>>>()?;
            Action {
                kind,
                path: text(value, "path")?,
                source: None,
                lines,
                before: optional_hash(value, "before_sha256")?,
                after: optional_hash(value, "after_sha256")?,
                backup: optional_text(value, "backup")?,
                state: text(value, "state")?,
                created: value
                    .get("created")
                    .and_then(Value::as_bool)
                    .ok_or_else(|| error("invalid_content", "created must be a boolean"))?,
            }
        }
        other => {
            return Err(error(
                "invalid_content",
                format!("Unknown journal action kind: {other}"),
            ));
        }
    };
    Ok(action)
}

fn optional_hash(value: &Value, key: &str) -> Result<Option<String>> {
    match value.get(key) {
        Some(Value::Null) => Ok(None),
        Some(Value::String(hash)) if run_state::is_hash(hash) => Ok(Some(hash.clone())),
        _ => Err(error("invalid_content", format!("Invalid {key}"))),
    }
}

fn optional_text(value: &Value, key: &str) -> Result<Option<String>> {
    match value.get(key) {
        Some(Value::Null) => Ok(None),
        Some(Value::String(text)) => Ok(Some(text.clone())),
        _ => Err(error("invalid_content", format!("Invalid {key}"))),
    }
}

fn journal_value(journal: &Journal) -> Value {
    let actions: Vec<Value> = journal
        .actions
        .iter()
        .map(|action| {
            let mut fields = vec![
                ("kind", Value::string(action.kind.clone())),
                ("path", Value::string(action.path.clone())),
            ];
            if action.kind == "create" {
                fields.push((
                    "source",
                    Value::string(action.source.clone().unwrap_or_default()),
                ));
            } else {
                fields.push((
                    "lines",
                    Value::Array(
                        action
                            .lines
                            .iter()
                            .map(|line| Value::string(line.clone()))
                            .collect(),
                    ),
                ));
            }
            fields.push(("before_sha256", opt_hash(action.before.clone())));
            fields.push(("after_sha256", opt_hash(action.after.clone())));
            fields.push(("backup", opt_hash(action.backup.clone())));
            fields.push(("state", Value::string(action.state.clone())));
            fields.push(("created", Value::Bool(action.created)));
            object(fields)
        })
        .collect();
    let result = match &journal.result {
        Some((fingerprint, head)) => object(vec![
            ("fingerprint", Value::string(fingerprint.clone())),
            ("head", Value::string(head.clone())),
        ]),
        None => Value::Null,
    };
    object(vec![
        ("schema_version", Value::uint(1)),
        (
            "transaction_id",
            Value::string(journal.transaction_id.clone()),
        ),
        ("plan_id", Value::string(journal.plan_id.clone())),
        ("run_id", Value::string(journal.run_id.clone())),
        ("status", Value::string(journal.status.clone())),
        ("created_at", Value::string(journal.created_at.clone())),
        ("updated_at", Value::string(journal.updated_at.clone())),
        ("plan_sha256", Value::string(journal.plan_sha256.clone())),
        (
            "authorization_sha256",
            Value::string(journal.authorization_sha256.clone()),
        ),
        (
            "pre_apply_snapshot",
            object(vec![
                (
                    "fingerprint",
                    Value::string(journal.pre_fingerprint.clone()),
                ),
                ("head", Value::string(journal.pre_head.clone())),
            ]),
        ),
        ("result_snapshot", result),
        ("actions", Value::Array(actions)),
    ])
}

fn opt_hash(value: Option<String>) -> Value {
    value.map(Value::string).unwrap_or(Value::Null)
}

fn save_journal(path: &Path, journal: &mut Journal) -> Result<()> {
    journal.updated_at = closeout::now();
    let mut bytes = journal_value(journal).compact_sorted().into_bytes();
    bytes.push(b'\n');
    closeout::atomic_write_bytes(path, &bytes, 0o600)
}

fn verify_completed(root: &Path, journal: &Journal) -> Result<()> {
    for action in &journal.actions {
        let target = managed_target(root, &action.path)?;
        let bytes = closeout::read_transaction_file(&target, "setup target").map_err(|_| {
            error(
                "conflict",
                format!("Applied target is missing: {}", action.path),
            )
        })?;
        if action.after.as_deref() != Some(sha256(&bytes).as_str()) {
            return Err(error(
                "conflict",
                format!("Applied target drifted: {}", action.path),
            ));
        }
        if action.kind == "ensure_lines"
            && let Some(backup) = &action.backup
        {
            let before =
                closeout::read_transaction_file(&closeout::safe_join(root, backup)?, "backup")?;
            if !bytes.starts_with(&before) {
                return Err(error(
                    "conflict",
                    format!("Existing prefix changed: {}", action.path),
                ));
            }
        }
    }
    Ok(())
}

struct Authorization {
    run_id: String,
    snapshot: (String, String),
    paths: Vec<String>,
    plan_sha256: String,
    authorization_sha256: String,
}

fn load_authorization(path: &str) -> Result<Authorization> {
    let bytes = closeout::read_absolute(Path::new(path))?;
    let value =
        crate::strict_json::parse(&bytes).map_err(|e| error("authorization_required", e.0))?;
    let allowed = [
        "schema_version",
        "authorization_id",
        "run_id",
        "kind",
        "authority",
        "snapshot",
        "paths",
        "plan_sha256",
        "recorded_at",
    ];
    let fields: Vec<&str> = value
        .as_object()
        .ok_or_else(|| error("authorization_required", "Authorization must be an object"))?
        .iter()
        .map(|(key, _)| key.as_str())
        .collect();
    if fields.len() != allowed.len() || fields.iter().any(|field| !allowed.contains(field)) {
        return Err(error(
            "authorization_required",
            "Unknown or missing authorization fields",
        ));
    }
    if value.get("schema_version").and_then(Value::as_u64) != Some(1) {
        return Err(error("authorization_required", "schema_version must be 1"));
    }
    let authorization_id = text(&value, "authorization_id")
        .map_err(|_| error("authorization_required", "Invalid authorization_id"))?;
    if !is_identifier(&authorization_id) {
        return Err(error(
            "authorization_required",
            "authorization_id must be lowercase hyphenated",
        ));
    }
    let run_id =
        text(&value, "run_id").map_err(|_| error("authorization_required", "Invalid run_id"))?;
    if text(&value, "kind").map_err(|_| error("authorization_required", "Invalid kind"))? != "setup"
    {
        return Err(error("authorization_required", "kind must be setup"));
    }
    if text(&value, "authority")
        .map_err(|_| error("authorization_required", "Invalid authority"))?
        .trim()
        .is_empty()
    {
        return Err(error(
            "authorization_required",
            "authority must be nonempty",
        ));
    }
    let snapshot = value
        .get("snapshot")
        .ok_or_else(|| error("authorization_required", "snapshot is required"))?;
    let snapshot = snapshot_pair(snapshot)
        .map_err(|_| error("authorization_required", "Invalid authorization snapshot"))?;
    let prefixes = value
        .get("paths")
        .and_then(Value::as_array)
        .ok_or_else(|| error("authorization_required", "paths must be an array"))?;
    if prefixes.is_empty() {
        return Err(error("authorization_required", "paths must be nonempty"));
    }
    let mut paths = Vec::new();
    for prefix in prefixes {
        let prefix = prefix
            .as_str()
            .ok_or_else(|| error("authorization_required", "Invalid path prefix"))?;
        let normalized = closeout::normalize_prefix(prefix)
            .map_err(|_| error("authorization_required", "Unsafe path prefix"))?;
        paths.push(normalized);
    }
    let plan_sha256 = text(&value, "plan_sha256")
        .map_err(|_| error("authorization_required", "Invalid plan_sha256"))?;
    if !run_state::is_hash(&plan_sha256) {
        return Err(error("authorization_required", "Invalid plan_sha256"));
    }
    let recorded_at = text(&value, "recorded_at")
        .map_err(|_| error("authorization_required", "Invalid recorded_at"))?;
    time_util::parse(&recorded_at)
        .map_err(|_| error("authorization_required", "Invalid recorded_at"))?;
    Ok(Authorization {
        run_id,
        snapshot,
        paths,
        plan_sha256,
        authorization_sha256: sha256(&bytes),
    })
}

fn allowed(path: &str, prefixes: &[String]) -> bool {
    prefixes
        .iter()
        .any(|prefix| path == prefix || path.starts_with(&format!("{prefix}/")))
}

fn require_allowed(path: &str, prefixes: &[String]) -> Result<()> {
    if allowed(path, prefixes) {
        Ok(())
    } else {
        Err(error(
            "authorization_denied",
            format!("Authorization does not allow: {path}"),
        ))
    }
}

fn apply(root: &Path, parsed: &Opts) -> Result<(Json, Vec<String>)> {
    let plan_path = parsed.required("plan")?;
    let auth_path = parsed.required("authorization")?;
    let plan_value = factory::read_json(plan_path, "plan_invalid")?;
    let plan = validate_plan(root, &plan_value)?;
    let current = run_state::fingerprint(root)?;
    let run_relative = format!("docs/agents/runs/{}", plan.run_id);
    closeout::require_real_dir(root, &run_relative)?;
    let run_dir = closeout::safe_join(root, &run_relative)?;
    let record = run_record(root, &plan.run_id)?;
    let _lock = run_state::Lock::acquire(&record)?;
    let authorization = load_authorization(auth_path)?;
    if authorization.run_id != plan.run_id {
        return Err(error(
            "authorization_stale",
            "Authorization run_id differs from the plan",
        ));
    }
    if authorization.snapshot != (plan.fingerprint.clone(), plan.head.clone()) {
        return Err(error(
            "authorization_stale",
            "Authorization snapshot differs from the plan snapshot",
        ));
    }
    if authorization.plan_sha256 != plan.hash {
        return Err(error(
            "authorization_stale",
            "Authorization plan_sha256 differs from the canonical plan hash",
        ));
    }
    for action in &plan.create {
        require_allowed(&action.path, &authorization.paths)?;
        require_allowed(&action.source, &authorization.paths)?;
    }
    for action in &plan.ensure {
        require_allowed(&action.path, &authorization.paths)?;
    }
    let path = journal_target(root, &plan.run_id, &plan.plan_id)?;
    let mut journal = if path.exists() {
        let journal = load_journal(&path)?;
        match journal.status.as_str() {
            "complete" => {
                if journal.plan_sha256 != plan.hash
                    || journal.authorization_sha256 != authorization.authorization_sha256
                {
                    return Err(error(
                        "conflict",
                        "Completed transaction has a different plan or authorization",
                    ));
                }
                let result = journal.result.as_ref().ok_or_else(|| {
                    error(
                        "invalid_content",
                        "Completed journal has no result snapshot",
                    )
                })?;
                if result.0 != current.source {
                    return Err(error(
                        "snapshot_stale",
                        "Current source differs from the completed result snapshot",
                    ));
                }
                verify_completed(root, &journal)?;
                let data = json!({
                    "transaction_id": plan.plan_id,
                    "run_id": plan.run_id,
                    "status": "complete",
                    "idempotent": true,
                    "journal": path.strip_prefix(root).unwrap_or(&path).to_string_lossy(),
                    "result_snapshot": {"fingerprint": result.0, "head": result.1},
                });
                return Ok((data, Vec::new()));
            }
            "applying" | "failed" => {
                return Err(error(
                    "conflict",
                    "Transaction is not terminal; run setup recover before applying again",
                ));
            }
            "rolled_back" => {
                return Err(error(
                    "conflict",
                    "Transaction was rolled back and cannot be reused; plan a new transaction",
                ));
            }
            other => {
                return Err(error(
                    "invalid_content",
                    format!("Invalid journal status: {other}"),
                ));
            }
        }
    } else {
        if current.source != plan.fingerprint {
            return Err(error(
                "snapshot_stale",
                format!(
                    "Current source snapshot {} differs from plan snapshot {}",
                    current.source, plan.fingerprint
                ),
            ));
        }
        let auth_bytes =
            fs::read(auth_path).map_err(|e| closeout::io_error(Path::new(auth_path), e))?;
        build_journal(root, &run_dir, &plan, &authorization, &auth_bytes)?
    };
    if let Err(e) = apply_actions(root, &run_dir, &path, &mut journal) {
        if journal.status != "complete" {
            journal.status = "failed".to_owned();
            let _ = save_journal(&path, &mut journal);
        }
        return Err(e);
    }
    let result = run_state::fingerprint(root)?;
    crate::tx_fault::crash("before-finish".to_owned());
    journal.status = "complete".to_owned();
    journal.result = Some((result.source, result.head));
    save_journal(&path, &mut journal)?;
    let data = json!({
        "transaction_id": plan.plan_id,
        "run_id": plan.run_id,
        "status": "complete",
        "idempotent": false,
        "journal": path.strip_prefix(root).unwrap_or(&path).to_string_lossy(),
        "actions": journal.actions.iter().map(|action| json!({
            "kind": action.kind,
            "path": action.path,
            "state": action.state,
            "created": action.created,
        })).collect::<Vec<_>>(),
        "result_snapshot": {"fingerprint": journal.result.as_ref().unwrap().0, "head": journal.result.as_ref().unwrap().1},
    });
    Ok((data, Vec::new()))
}

fn build_journal(
    root: &Path,
    run_dir: &Path,
    plan: &Plan,
    authorization: &Authorization,
    auth_bytes: &[u8],
) -> Result<Journal> {
    let transaction_dir = run_dir.join("setup").join(&plan.plan_id);
    let transaction_relative = format!("docs/agents/runs/{}/setup/{}", plan.run_id, plan.plan_id);
    closeout::create_dir_safe(root, &format!("{transaction_relative}/backups"))?;
    closeout::create_dir_safe(root, &format!("{transaction_relative}/staged"))?;
    closeout::atomic_write_bytes(
        &transaction_dir.join("authorization.json"),
        auth_bytes,
        0o600,
    )?;
    let mut actions = Vec::new();
    for action in &plan.create {
        let existing = read_target(root, &action.path)?;
        let source = closeout::read_managed(root, &action.source, "create source")?;
        let staged_name = format!("create-{}.bin", actions.len());
        closeout::atomic_write_bytes(
            &transaction_dir.join("staged").join(&staged_name),
            &source,
            0o600,
        )?;
        actions.push(Action {
            kind: "create".to_owned(),
            path: action.path.clone(),
            source: Some(action.source.clone()),
            lines: Vec::new(),
            before: None,
            after: Some(action.sha256.clone()),
            backup: None,
            state: "pending".to_owned(),
            created: existing.is_none(),
        });
    }
    for action in &plan.ensure {
        let existing = read_target(root, &action.path)?;
        let before = sha256(existing.as_deref().unwrap_or_default());
        let after_bytes = ensure_content(existing.as_deref().unwrap_or_default(), &action.lines);
        let after = sha256(&after_bytes);
        let backup = match &existing {
            Some(bytes) => {
                let backup_name = format!("ensure-{}.bin", actions.len());
                closeout::atomic_write_bytes(
                    &transaction_dir.join("backups").join(&backup_name),
                    bytes,
                    0o600,
                )?;
                Some(format!("{transaction_relative}/backups/{backup_name}"))
            }
            None => None,
        };
        actions.push(Action {
            kind: "ensure_lines".to_owned(),
            path: action.path.clone(),
            source: None,
            lines: action.lines.clone(),
            before: Some(before),
            after: Some(after),
            backup,
            state: "pending".to_owned(),
            created: existing.is_none(),
        });
    }
    let mut journal = Journal {
        transaction_id: plan.plan_id.clone(),
        plan_id: plan.plan_id.clone(),
        run_id: plan.run_id.clone(),
        status: "applying".to_owned(),
        created_at: closeout::now(),
        updated_at: closeout::now(),
        plan_sha256: plan.hash.clone(),
        authorization_sha256: authorization.authorization_sha256.clone(),
        pre_fingerprint: plan.fingerprint.clone(),
        pre_head: plan.head.clone(),
        result: None,
        actions,
    };
    let path = journal_target(root, &plan.run_id, &plan.plan_id)?;
    save_journal(&path, &mut journal)?;
    crate::tx_fault::crash("after-journal".to_owned());
    Ok(journal)
}

fn ensure_content(existing: &[u8], lines: &[String]) -> Vec<u8> {
    let text = String::from_utf8_lossy(existing);
    let mut missing = Vec::new();
    for line in lines {
        let present = text.lines().any(|candidate| candidate == line);
        if !present {
            missing.push(line);
        }
    }
    let mut output = existing.to_vec();
    if missing.is_empty() {
        return output;
    }
    if !output.is_empty() && !output.ends_with(b"\n") {
        output.push(b'\n');
    }
    for line in missing {
        output.extend_from_slice(line.as_bytes());
        output.push(b'\n');
    }
    output
}

fn apply_actions(
    root: &Path,
    run_dir: &Path,
    journal_path_value: &Path,
    journal: &mut Journal,
) -> Result<()> {
    for index in 0..journal.actions.len() {
        let action = journal.actions[index].clone();
        match action.state.as_str() {
            "applied" | "skipped" => continue,
            _ => {}
        }
        let after = action.after.clone().unwrap_or_default();
        let raw_target = closeout::safe_join(root, &action.path)?;
        closeout::cleanup_publication_temp(&raw_target, &journal.plan_id, index, &after)?;
        let target = managed_target(root, &action.path)?;
        match action.kind.as_str() {
            "create" => {
                let staged = closeout::read_transaction_file(
                    &run_dir
                        .join("setup")
                        .join(&journal.plan_id)
                        .join("staged")
                        .join(format!("create-{index}.bin")),
                    "staged copy",
                )?;
                let existing = read_target(root, &action.path)?;
                match existing {
                    Some(bytes) if sha256(&bytes) == after => {
                        journal.actions[index].state = if action.created {
                            "applied".to_owned()
                        } else {
                            "skipped".to_owned()
                        };
                    }
                    Some(_) => {
                        journal.status = "failed".to_owned();
                        save_journal(journal_path_value, journal)?;
                        return Err(error(
                            "conflict",
                            format!("Target changed before apply: {}", action.path),
                        ));
                    }
                    None => {
                        crate::tx_fault::crash(format!("before-write-{index}"));
                        create_parent(root, &action.path)?;
                        closeout::publish_new(
                            &target,
                            &staged,
                            0o644,
                            &journal.plan_id,
                            index,
                            &after,
                        )?;
                        crate::tx_fault::crash(format!("after-write-{index}"));
                        journal.actions[index].state = "applied".to_owned();
                        journal.actions[index].created = true;
                    }
                }
            }
            "ensure_lines" => {
                let before = action.before.clone().unwrap_or_default();
                let existing = read_target(root, &action.path)?;
                if action.backup.is_none() {
                    match existing {
                        None => {
                            let content = ensure_content(&[], &action.lines);
                            crate::tx_fault::crash(format!("before-write-{index}"));
                            create_parent(root, &action.path)?;
                            closeout::publish_new(
                                &target,
                                &content,
                                0o644,
                                &journal.plan_id,
                                index,
                                &after,
                            )?;
                            crate::tx_fault::crash(format!("after-write-{index}"));
                            journal.actions[index].state = "applied".to_owned();
                            journal.actions[index].created = true;
                        }
                        Some(bytes) if sha256(&bytes) == after => {
                            journal.actions[index].state = "applied".to_owned();
                        }
                        Some(_) => {
                            journal.status = "failed".to_owned();
                            save_journal(journal_path_value, journal)?;
                            return Err(error(
                                "conflict",
                                format!("Target changed before apply: {}", action.path),
                            ));
                        }
                    }
                } else {
                    match existing {
                        Some(bytes) => {
                            let hash = sha256(&bytes);
                            if hash == before {
                                let content = ensure_content(&bytes, &action.lines);
                                if content == bytes {
                                    journal.actions[index].state = "skipped".to_owned();
                                    crate::tx_fault::crash(format!("before-state-{index}"));
                                    save_journal(journal_path_value, journal)?;
                                    crate::tx_fault::crash(format!("after-state-{index}"));
                                    continue;
                                }
                                crate::tx_fault::crash(format!("before-write-{index}"));
                                create_parent(root, &action.path)?;
                                let current = read_target(root, &action.path)?;
                                if current.as_deref().map(sha256) != Some(before.clone()) {
                                    journal.status = "failed".to_owned();
                                    save_journal(journal_path_value, journal)?;
                                    return Err(error(
                                        "conflict",
                                        format!("Target changed before publish: {}", action.path),
                                    ));
                                }
                                closeout::publish_replace(
                                    &target,
                                    &content,
                                    target_mode(root, &action.path),
                                    &journal.plan_id,
                                    index,
                                    &after,
                                )?;
                                crate::tx_fault::crash(format!("after-write-{index}"));
                                journal.actions[index].state = "applied".to_owned();
                            } else if hash == after {
                                journal.actions[index].state = "applied".to_owned();
                            } else {
                                journal.status = "failed".to_owned();
                                save_journal(journal_path_value, journal)?;
                                return Err(error(
                                    "conflict",
                                    format!("Target changed before apply: {}", action.path),
                                ));
                            }
                        }
                        None => {
                            journal.status = "failed".to_owned();
                            save_journal(journal_path_value, journal)?;
                            return Err(error(
                                "conflict",
                                format!("Recorded target is missing: {}", action.path),
                            ));
                        }
                    }
                }
            }
            _ => {}
        }
        crate::tx_fault::crash(format!("before-state-{index}"));
        save_journal(journal_path_value, journal)?;
        crate::tx_fault::crash(format!("after-state-{index}"));
    }
    for index in 0..journal.actions.len() {
        let path_value = journal.actions[index].path.clone();
        let expected = journal.actions[index].after.clone();
        let kind = journal.actions[index].kind.clone();
        let backup = journal.actions[index].backup.clone();
        let target = managed_target(root, &path_value)?;
        let bytes = closeout::read_transaction_file(&target, "setup target").map_err(|_| {
            error(
                "conflict",
                format!("Applied target is missing: {path_value}"),
            )
        })?;
        if expected.as_deref() != Some(sha256(&bytes).as_str()) {
            journal.status = "failed".to_owned();
            save_journal(journal_path_value, journal)?;
            return Err(error(
                "io_error",
                format!("Verification failed for {path_value}"),
            ));
        }
        if kind == "ensure_lines"
            && let Some(backup) = backup
        {
            let before =
                closeout::read_transaction_file(&closeout::safe_join(root, &backup)?, "backup")?;
            if !bytes.starts_with(&before) {
                journal.status = "failed".to_owned();
                save_journal(journal_path_value, journal)?;
                return Err(error(
                    "io_error",
                    format!("Existing prefix was not preserved: {path_value}"),
                ));
            }
        }
    }
    Ok(())
}

fn cleanup_action_temps(root: &Path, journal: &Journal) -> Result<()> {
    for (index, action) in journal.actions.iter().enumerate() {
        let target = closeout::safe_join(root, &action.path)?;
        closeout::cleanup_publication_temp(
            &target,
            &journal.plan_id,
            index,
            &action.after.clone().unwrap_or_default(),
        )?;
    }
    Ok(())
}

fn restore_setup_backup(root: &Path, action: &Action, target: &Path) -> Result<()> {
    let backup = action
        .backup
        .as_ref()
        .ok_or_else(|| error("invalid_content", "Missing rollback backup"))?;
    let before = closeout::read_transaction_file(&closeout::safe_join(root, backup)?, "backup")?;
    closeout::atomic_write_bytes(target, &before, target_mode(root, &action.path))
}

fn recover(root: &Path, parsed: &Opts) -> Result<(Json, Vec<String>)> {
    let run = parsed.required("run")?.to_owned();
    if !is_identifier(&run) {
        return Err(error("invalid_content", "Invalid --run"));
    }
    let transaction = parsed.required("transaction")?.to_owned();
    if !is_identifier(&transaction) {
        return Err(error("invalid_content", "Invalid --transaction"));
    }
    let action = parsed.required("action")?.to_owned();
    if action != "rollback" && action != "complete" {
        return Err(error(
            "usage_error",
            "--action must be rollback or complete",
        ));
    }
    let run_relative = format!("docs/agents/runs/{run}");
    closeout::require_real_dir(root, &run_relative)?;
    let run_dir = closeout::safe_join(root, &run_relative)?;
    let record = run_record(root, &run)?;
    let path = journal_target(root, &run, &transaction)?;
    if !path.is_file() {
        return Err(error(
            "not_found",
            format!("Transaction does not exist: {transaction}"),
        ));
    }
    let _lock = run_state::Lock::acquire(&record)?;
    let mut journal = load_journal(&path)?;
    if journal.run_id != run {
        return Err(error("conflict", "Transaction belongs to another run"));
    }
    let authorization = load_authorization(parsed.required("authorization")?)?;
    if authorization.authorization_sha256 != journal.authorization_sha256 {
        return Err(error(
            "authorization_stale",
            "Authorization does not match the journal",
        ));
    }
    if authorization.plan_sha256 != journal.plan_sha256 {
        return Err(error(
            "authorization_stale",
            "Authorization plan_sha256 does not match the journal",
        ));
    }
    if journal.status == "complete" && action == "rollback" {
        return Err(error(
            "conflict",
            "Completed transactions are immutable; no rollback after completion",
        ));
    }
    if action == "complete" {
        if journal.status == "rolled_back" {
            return Err(error(
                "conflict",
                "Rolled-back transactions cannot complete",
            ));
        }
        cleanup_action_temps(root, &journal)?;
        if let Err(e) = apply_actions(root, &run_dir, &path, &mut journal) {
            if journal.status != "complete" {
                journal.status = "failed".to_owned();
                let _ = save_journal(&path, &mut journal);
            }
            return Err(e);
        }
        let result = run_state::fingerprint(root)?;
        crate::tx_fault::crash("before-finish".to_owned());
        journal.status = "complete".to_owned();
        journal.result = Some((result.source, result.head));
        save_journal(&path, &mut journal)?;
    } else {
        cleanup_action_temps(root, &journal)?;
        for index in (0..journal.actions.len()).rev() {
            let action = journal.actions[index].clone();
            let target = managed_target(root, &action.path)?;
            let observed = read_target(root, &action.path)?;
            match action.kind.as_str() {
                "create" => {
                    if action.state == "skipped" {
                        // A pre-existing identical target is never removed.
                    } else if action.state == "applied" {
                        if !action.created {
                            return Err(error(
                                "conflict",
                                format!("Applied skip cannot be rolled back: {}", action.path),
                            ));
                        }
                        match observed.as_deref() {
                            None => {}
                            Some(bytes) if Some(sha256(bytes)) == action.after => {
                                closeout::remove_file_durable(&target)?;
                            }
                            Some(_) => {
                                return Err(error(
                                    "conflict",
                                    format!("Target changed since apply: {}", action.path),
                                ));
                            }
                        }
                    } else if action.created {
                        match observed.as_deref() {
                            None => {}
                            Some(bytes) if Some(sha256(bytes)) == action.after => {
                                closeout::remove_file_durable(&target)?;
                            }
                            Some(_) => {
                                return Err(error(
                                    "conflict",
                                    format!("Target changed since apply: {}", action.path),
                                ));
                            }
                        }
                    }
                }
                _ => {
                    if action.state == "skipped" {
                        // A satisfied pre-existing file is never rewritten by rollback.
                    } else {
                        match observed.as_deref() {
                            None => {
                                if action.backup.is_some() {
                                    restore_setup_backup(root, &action, &target)?;
                                }
                            }
                            Some(bytes) if Some(sha256(bytes)) == action.before => {}
                            Some(bytes) if Some(sha256(bytes)) == action.after => {
                                if let Some(backup) = &action.backup {
                                    let backup_path = closeout::safe_join(root, backup)?;
                                    let before =
                                        closeout::read_transaction_file(&backup_path, "backup")?;
                                    closeout::atomic_write_bytes(
                                        &target,
                                        &before,
                                        target_mode(root, &action.path),
                                    )?;
                                } else {
                                    closeout::remove_file_durable(&target)?;
                                }
                            }
                            Some(_) => {
                                return Err(error(
                                    "conflict",
                                    format!("Target changed since apply: {}", action.path),
                                ));
                            }
                        }
                    }
                }
            }
            if action.state != "skipped" {
                journal.actions[index].state = "pending".to_owned();
            }
            save_journal(&path, &mut journal)?;
            crate::tx_fault::crash(format!("after-rollback-{index}"));
        }
        journal.status = "rolled_back".to_owned();
        journal.result = None;
        save_journal(&path, &mut journal)?;
    }
    let data = json!({
        "transaction_id": journal.transaction_id,
        "run_id": journal.run_id,
        "status": journal.status,
        "action": action,
        "journal": path.strip_prefix(root).unwrap_or(&path).to_string_lossy(),
        "result_snapshot": journal.result.as_ref().map(|(fingerprint, head)| json!({"fingerprint": fingerprint, "head": head})),
    });
    Ok((data, Vec::new()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ensure_content_appends_only_missing_lines() {
        let content = ensure_content(b"target\n", &["target".to_owned(), "new".to_owned()]);
        assert_eq!(content, b"target\nnew\n");
    }

    #[test]
    fn ensure_content_preserves_prefix_without_newline() {
        let content = ensure_content(b"target", &["next".to_owned()]);
        assert_eq!(content, b"target\nnext\n");
    }

    #[test]
    fn prefixes_allow_exact_and_children() {
        let prefixes = vec!["docs".to_owned()];
        assert!(allowed("docs", &prefixes));
        assert!(allowed("docs/file.md", &prefixes));
        assert!(!allowed("docsx/file.md", &prefixes));
    }
}
