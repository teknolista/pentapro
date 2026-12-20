//! Task plan, DAG, eligibility, status and criterion evidence (I6 SL4).

use crate::run_state::{
    Error, Lock, Result, error, fields, is_hash, is_identifier, project_root, text,
};
use crate::strict_json::{self, Value};
use serde_json::json;
use sha2::{Digest, Sha256};
use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};

const PLAN: &str = "plan.json";
const TASK_FIELDS: [&str; 8] = [
    "id",
    "deps",
    "owner",
    "write_scopes",
    "criteria",
    "tdd",
    "status",
    "evidence",
];
const STATUSES: [&str; 4] = ["pending", "running", "done", "blocked"];
const KINDS: [&str; 4] = ["receipt", "test", "review", "document"];

fn hex(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        out.push_str(&format!("{byte:02x}"));
    }
    out
}

fn plan_path(project: &Path, run_id: &str) -> Result<PathBuf> {
    let root = project_root(project)?;
    let (record, _) = crate::run_state::read_identity(&root, run_id)?;
    Ok(record.parent().unwrap().join(PLAN))
}

pub(crate) fn read_plan(path: &Path) -> Result<Value> {
    let metadata = match fs::symlink_metadata(path) {
        Ok(metadata) => metadata,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            return Err(error("plan_missing", "Plan does not exist"));
        }
        Err(e) => return Err(error("io_error", format!("{}: {e}", path.display()))),
    };
    if metadata.file_type().is_symlink()
        || !metadata.is_file()
        || !crate::platform::single_link_path(path, &metadata)
            .map_err(|e| error("unsafe_path", e.0))?
    {
        return Err(error(
            "unsafe_path",
            "Refusing symlink, hard-linked or non-regular plan file",
        ));
    }
    let bytes =
        fs::read(path).map_err(|e| error("io_error", format!("{}: {e}", path.display())))?;
    strict_json::parse(&bytes).map_err(|e| error("plan_invalid", e.0))
}

fn validate_plan(value: &Value, run_id: &str, root: &Path) -> Result<()> {
    fields(
        value,
        &["schema_version", "run_id", "plan_version", "tasks"],
        "plan",
    )?;
    if value.get("schema_version").and_then(Value::as_i64) != Some(1) {
        return Err(error("plan_invalid", "Unsupported plan schema"));
    }
    if text(value.get("run_id")) != Some(run_id) {
        return Err(error("plan_invalid", "Plan run identity mismatch"));
    }
    if value
        .get("plan_version")
        .and_then(Value::as_u64)
        .is_none_or(|version| version < 1)
    {
        return Err(error("plan_invalid", "Invalid plan version"));
    }
    let tasks = value
        .get("tasks")
        .and_then(Value::as_array)
        .ok_or_else(|| error("plan_invalid", "Invalid tasks"))?;
    let mut ids = HashSet::new();
    let mut criteria_ids = HashSet::new();
    for task in tasks {
        fields(task, &TASK_FIELDS, "task")?;
        let id = text(task.get("id")).ok_or_else(|| error("plan_invalid", "Task ID required"))?;
        if !is_identifier(id) || !ids.insert(id.to_owned()) {
            return Err(error(
                "task_duplicate_id",
                format!("Duplicate or invalid task ID: {id}"),
            ));
        }
        if text(task.get("owner")).is_none() {
            return Err(error("plan_invalid", format!("Task owner required: {id}")));
        }
        if !matches!(task.get("tdd"), Some(Value::Bool(_))) {
            return Err(error(
                "plan_invalid",
                format!("Task tdd must be boolean: {id}"),
            ));
        }
        let status = text(task.get("status")).unwrap_or("");
        if !STATUSES.contains(&status) {
            return Err(error("plan_invalid", format!("Invalid task status: {id}")));
        }
        let deps = task
            .get("deps")
            .and_then(Value::as_array)
            .ok_or_else(|| error("plan_invalid", "Invalid dependencies"))?;
        let mut seen_deps: HashSet<String> = HashSet::new();
        for dep in deps {
            let dep = dep
                .as_str()
                .ok_or_else(|| error("plan_invalid", "Invalid dependency"))?;
            if !is_identifier(dep) || !seen_deps.insert(dep.to_owned()) {
                return Err(error(
                    "task_unknown_dep",
                    format!("Duplicate or invalid dependency: {dep}"),
                ));
            }
        }
        let scopes = task
            .get("write_scopes")
            .and_then(Value::as_array)
            .ok_or_else(|| error("plan_invalid", "Invalid write scopes"))?;
        let mut seen_scopes: HashSet<String> = HashSet::new();
        for scope in scopes {
            let scope = scope
                .as_str()
                .ok_or_else(|| error("plan_invalid", "Invalid write scope"))?;
            validate_scope(scope, root)?;
            if !seen_scopes.insert(normalized_scope(scope).to_owned()) {
                return Err(error("plan_invalid", "Duplicate write scope"));
            }
        }
        let criteria = task
            .get("criteria")
            .and_then(Value::as_array)
            .ok_or_else(|| error("plan_invalid", "Invalid criteria"))?;
        if criteria.is_empty() {
            return Err(error("plan_invalid", "Task requires criteria"));
        }
        for criterion in criteria {
            fields(criterion, &["id", "statement"], "criterion")?;
            let cid = text(criterion.get("id"))
                .ok_or_else(|| error("plan_invalid", "Criterion ID required"))?;
            if !is_identifier(cid) || !criteria_ids.insert(cid.to_owned()) {
                return Err(error("plan_invalid", "Duplicate or invalid criterion ID"));
            }
            if text(criterion.get("statement")).is_none() {
                return Err(error("plan_invalid", "Criterion statement required"));
            }
        }
        let evidence = task
            .get("evidence")
            .and_then(Value::as_array)
            .ok_or_else(|| error("plan_invalid", "Invalid evidence"))?;
        for item in evidence {
            let object = item
                .as_object()
                .ok_or_else(|| error("plan_invalid", "Invalid evidence"))?;
            let keys: HashSet<&str> = object.iter().map(|(k, _)| k.as_str()).collect();
            if !["criterion_id", "kind", "locator"]
                .iter()
                .all(|key| keys.contains(key))
                || !keys.iter().all(|key| {
                    [
                        "criterion_id",
                        "kind",
                        "locator",
                        "receipt_sha256",
                        "observed",
                    ]
                    .contains(key)
                })
            {
                return Err(error("plan_invalid", "Invalid evidence fields"));
            }
            let cid = text(item.get("criterion_id"))
                .ok_or_else(|| error("plan_invalid", "Evidence criterion required"))?;
            if !criteria.iter().any(|c| text(c.get("id")) == Some(cid)) {
                return Err(error("plan_invalid", "Evidence criterion does not exist"));
            }
            let kind = text(item.get("kind")).unwrap_or("");
            if !KINDS.contains(&kind) {
                return Err(error("plan_invalid", "Invalid evidence kind"));
            }
            text(item.get("locator"))
                .ok_or_else(|| error("plan_invalid", "Evidence locator required"))?;
            if kind == "receipt" {
                if !item
                    .get("receipt_sha256")
                    .and_then(Value::as_str)
                    .is_some_and(is_hash)
                {
                    return Err(error("plan_invalid", "Receipt digest required"));
                }
                let observed = item
                    .get("observed")
                    .ok_or_else(|| error("plan_invalid", "Observed receipt fields required"))?;
                validate_observed(observed)?;
            } else if item.get("receipt_sha256").is_some() || item.get("observed").is_some() {
                return Err(error(
                    "plan_invalid",
                    "Observed fields only apply to receipts",
                ));
            }
        }
    }
    // Dependencies and cycles.
    for task in tasks {
        let id = text(task.get("id")).unwrap();
        for dep in task.get("deps").and_then(Value::as_array).unwrap() {
            let dep = dep.as_str().unwrap();
            if dep == id {
                return Err(error("plan_invalid", format!("Self dependency: {id}")));
            }
            if !ids.contains(dep) {
                return Err(error(
                    "task_unknown_dep",
                    format!("Unknown dependency: {dep}"),
                ));
            }
        }
    }
    let mut stack = Vec::new();
    let mut visited = HashSet::new();
    for task in tasks {
        cycle(task, tasks, &mut stack, &mut visited)?;
    }
    Ok(())
}

fn normalized_scope(scope: &str) -> &str {
    scope.strip_suffix('/').unwrap_or(scope)
}

fn validate_scope(scope: &str, root: &Path) -> Result<()> {
    let normalized = normalized_scope(scope);
    if normalized.is_empty()
        || normalized.starts_with('/')
        || normalized.contains('\\')
        || normalized
            .split('/')
            .any(|part| part.is_empty() || part == "." || part == "..")
    {
        return Err(error("plan_invalid", "Invalid write scope"));
    }
    let mut current = root.to_path_buf();
    for component in normalized.split('/') {
        current.push(component);
        if let Ok(metadata) = fs::symlink_metadata(&current)
            && metadata.file_type().is_symlink()
        {
            return Err(error(
                "plan_invalid",
                format!("Write scope resolves through a symlink: {scope}"),
            ));
        }
    }
    Ok(())
}

fn validate_observed(value: &Value) -> Result<()> {
    fields(
        value,
        &[
            "exit_code",
            "timed_out",
            "interruption_signal",
            "fingerprint",
            "head",
        ],
        "observed",
    )?;
    let valid_signal = match value.get("interruption_signal") {
        Some(Value::Null) => true,
        Some(signal) => signal.as_i64().is_some(),
        None => false,
    };
    if value.get("exit_code").and_then(Value::as_i64).is_none()
        || !matches!(value.get("timed_out"), Some(Value::Bool(_)))
        || !valid_signal
        || value
            .get("fingerprint")
            .and_then(Value::as_str)
            .is_none_or(|v| !is_hash(v))
        || value.get("head").and_then(Value::as_str).is_none_or(|v| {
            !(40..=64).contains(&v.len()) || !v.bytes().all(|b| b.is_ascii_hexdigit())
        })
    {
        return Err(error("plan_invalid", "Invalid observed receipt fields"));
    }
    Ok(())
}

fn cycle_members(stack: &[String], id: &str) -> String {
    let start = stack.iter().position(|item| item == id).unwrap_or(0);
    let mut members = stack[start..].to_vec();
    members.sort();
    format!(
        "Dependency cycle: {}",
        serde_json::to_string(&members).unwrap_or_else(|_| "[]".into())
    )
}

fn cycle(
    task: &Value,
    tasks: &[Value],
    stack: &mut Vec<String>,
    visited: &mut HashSet<String>,
) -> Result<()> {
    let id = text(task.get("id")).unwrap().to_owned();
    if visited.contains(&id) {
        return Ok(());
    }
    if stack.iter().any(|item| item == &id) {
        return Err(error("task_cycle", cycle_members(stack, &id)));
    }
    stack.push(id.clone());
    for dep in task.get("deps").and_then(Value::as_array).unwrap() {
        let dep = dep.as_str().unwrap();
        if let Some(next) = tasks.iter().find(|t| text(t.get("id")) == Some(dep)) {
            cycle(next, tasks, stack, visited)?;
        }
    }
    stack.pop();
    visited.insert(id);
    Ok(())
}

fn depths(tasks: &[Value]) -> Result<std::collections::HashMap<String, usize>> {
    let mut result = std::collections::HashMap::new();
    fn visit(
        task: &Value,
        tasks: &[Value],
        result: &mut std::collections::HashMap<String, usize>,
        stack: &mut Vec<String>,
    ) -> Result<usize> {
        let id = text(task.get("id")).unwrap().to_owned();
        if let Some(value) = result.get(&id) {
            return Ok(*value);
        }
        if stack.iter().any(|item| item == &id) {
            return Err(error("task_cycle", cycle_members(stack, &id)));
        }
        stack.push(id.clone());
        let mut depth = 0;
        for dep in task.get("deps").and_then(Value::as_array).unwrap() {
            let dep = dep.as_str().unwrap();
            if let Some(next) = tasks.iter().find(|t| text(t.get("id")) == Some(dep)) {
                depth = depth.max(visit(next, tasks, result, stack)? + 1);
            }
        }
        stack.pop();
        result.insert(id, depth);
        Ok(depth)
    }
    let mut stack = Vec::new();
    for task in tasks {
        visit(task, tasks, &mut result, &mut stack)?;
    }
    Ok(result)
}

fn prefix_overlap(a: &str, b: &str) -> bool {
    let a = normalized_scope(a);
    let b = normalized_scope(b);
    a == b
        || a.strip_prefix(b).is_some_and(|rest| rest.starts_with('/'))
        || b.strip_prefix(a).is_some_and(|rest| rest.starts_with('/'))
}

fn scope_conflicts(a: &Value, b: &Value) -> Vec<(String, String)> {
    let mut conflicts = Vec::new();
    let sa = a.get("write_scopes").and_then(Value::as_array).unwrap();
    let sb = b.get("write_scopes").and_then(Value::as_array).unwrap();
    for x in sa {
        for y in sb {
            if prefix_overlap(x.as_str().unwrap(), y.as_str().unwrap()) {
                conflicts.push((
                    text(a.get("id")).unwrap().to_owned(),
                    text(b.get("id")).unwrap().to_owned(),
                ));
            }
        }
    }
    conflicts
}

fn active_conflicts(tasks: &[Value], proposed: &[&Value]) -> Vec<(String, String)> {
    let mut active: Vec<&Value> = tasks
        .iter()
        .filter(|t| text(t.get("status")) == Some("running"))
        .collect();
    active.extend(proposed);
    let mut conflicts = Vec::new();
    for i in 0..active.len() {
        for j in i + 1..active.len() {
            conflicts.extend(scope_conflicts(active[i], active[j]));
        }
    }
    conflicts
}

fn deps_done(task: &Value, tasks: &[Value]) -> bool {
    task.get("deps")
        .and_then(Value::as_array)
        .unwrap()
        .iter()
        .all(|dep| {
            tasks
                .iter()
                .find(|t| text(t.get("id")) == dep.as_str())
                .is_some_and(|t| text(t.get("status")) == Some("done"))
        })
}

fn evidence_complete(task: &Value) -> bool {
    let criteria = task.get("criteria").and_then(Value::as_array).unwrap();
    let evidence = task.get("evidence").and_then(Value::as_array).unwrap();
    criteria.iter().all(|criterion| {
        let id = text(criterion.get("id")).unwrap();
        evidence
            .iter()
            .any(|e| text(e.get("criterion_id")) == Some(id))
    })
}

fn next(project: &Path, run_id: &str, all: bool) -> Result<(serde_json::Value, i32)> {
    let root = project_root(project)?;
    let path = plan_path(project, run_id)?;
    let plan = read_plan(&path)?;
    if let Err(error) = validate_plan(&plan, run_id, &root) {
        return Ok((
            json!({
                "run_id": run_id,
                "status": "invalid",
                "tasks": [],
                "conflicts": [],
                "diagnostics": [error.message],
            }),
            1,
        ));
    }
    let tasks = plan.get("tasks").and_then(Value::as_array).unwrap();
    let depth = depths(tasks)?;
    let mut eligible: Vec<&Value> = tasks
        .iter()
        .filter(|task| text(task.get("status")) == Some("pending") && deps_done(task, tasks))
        .collect();
    eligible.sort_by(|a, b| {
        let da = depth[text(a.get("id")).unwrap()];
        let db = depth[text(b.get("id")).unwrap()];
        da.cmp(&db)
            .then_with(|| text(a.get("id")).cmp(&text(b.get("id"))))
    });
    if eligible.is_empty() {
        let done = tasks
            .iter()
            .all(|task| text(task.get("status")) == Some("done"));
        let status = if done {
            "complete"
        } else if tasks
            .iter()
            .any(|task| text(task.get("status")) == Some("pending"))
        {
            "blocked"
        } else {
            "in_progress"
        };
        let mut responsible: Vec<String> = if status == "blocked" {
            tasks
                .iter()
                .filter(|task| {
                    text(task.get("status")) == Some("pending") && !deps_done(task, tasks)
                })
                .map(|task| text(task.get("id")).unwrap_or("").to_owned())
                .collect()
        } else {
            tasks
                .iter()
                .filter(|task| matches!(text(task.get("status")), Some("running" | "blocked")))
                .map(|task| text(task.get("id")).unwrap_or("").to_owned())
                .collect()
        };
        responsible.sort();
        let responsible: Vec<serde_json::Value> =
            responsible.into_iter().map(|id| json!(id)).collect();
        return Ok((
            json!({
                "run_id": run_id,
                "status": status,
                "tasks": responsible,
                "conflicts": [],
                "diagnostics": [],
            }),
            if done { 0 } else { 1 },
        ));
    }
    let proposed: Vec<&Value> = if all {
        eligible.clone()
    } else {
        vec![eligible[0]]
    };
    let conflicts = active_conflicts(tasks, &proposed);
    if !conflicts.is_empty() {
        return Ok((
            json!({
                "run_id": run_id,
                "status": "scope_overlap",
                "tasks": [],
                "conflicts": conflicts,
                "diagnostics": [],
            }),
            1,
        ));
    }
    let selected: Vec<serde_json::Value> = proposed
        .iter()
        .map(|task| {
            json!({
                "id": task.get("id").and_then(Value::as_str),
                "owner": task.get("owner").and_then(Value::as_str),
                "write_scopes": task.get("write_scopes").map(value_json).unwrap_or_default(),
                "criteria": task.get("criteria").and_then(Value::as_array).map(|c| c.iter().filter_map(|x| x.get("id").and_then(Value::as_str)).collect::<Vec<_>>()).unwrap_or_default(),
            })
        })
        .collect();
    Ok((
        json!({
            "run_id": run_id,
            "status": "task",
            "tasks": selected,
            "conflicts": [],
            "diagnostics": [],
        }),
        0,
    ))
}

fn receipt_observed(path: &Path) -> Result<(String, Value)> {
    let bytes =
        fs::read(path).map_err(|e| error("io_error", format!("{}: {e}", path.display())))?;
    let receipt = strict_json::parse(&bytes).map_err(|e| error("receipt_mismatch", e.0))?;
    crate::receipts::validate_receipt(&receipt)?;
    let digest = hex(Sha256::digest(&bytes).as_slice());
    let exit_code = receipt
        .get("exit_code")
        .and_then(Value::as_i64)
        .ok_or_else(|| error("invalid_content", "Invalid receipt fields"))?;
    let timed_out = receipt
        .get("timed_out")
        .and_then(Value::as_bool)
        .ok_or_else(|| error("invalid_content", "Invalid receipt fields"))?;
    let observed = Value::object([
        ("exit_code", Value::int(exit_code)),
        ("timed_out", Value::Bool(timed_out)),
        (
            "interruption_signal",
            receipt
                .get("interruption_signal")
                .and_then(Value::as_i64)
                .map_or(Value::Null, Value::int),
        ),
        (
            "fingerprint",
            Value::string(
                receipt
                    .get("git")
                    .and_then(|g| g.get("fingerprint"))
                    .and_then(Value::as_str)
                    .unwrap_or(""),
            ),
        ),
        (
            "head",
            Value::string(
                receipt
                    .get("git")
                    .and_then(|g| g.get("head"))
                    .and_then(Value::as_str)
                    .unwrap_or(""),
            ),
        ),
    ]);
    Ok((digest, observed))
}

fn mutate(
    project: &Path,
    run_id: &str,
    expected: u64,
    change: impl FnOnce(&mut Value) -> Result<bool>,
) -> Result<(Value, bool)> {
    let root = project_root(project)?;
    let path = plan_path(project, run_id)?;
    let lock = Lock::acquire(&path.with_file_name("run.json"))?;
    let mut plan = read_plan(&path)?;
    validate_plan(&plan, run_id, &root)?;
    if plan.get("plan_version").and_then(Value::as_u64) != Some(expected) {
        return Err(error("plan_version_conflict", "Concurrent plan update"));
    }
    let changed = change(&mut plan)?;
    if !changed {
        drop(lock);
        return Ok((plan, false));
    }
    if let Value::Object(items) = &mut plan {
        for (key, value) in items.iter_mut() {
            if key == "plan_version" {
                *value = Value::uint(expected + 1);
            }
        }
    }
    validate_plan(&plan, run_id, &root)?;
    crate::run_state::atomic_write(&path, &plan)?;
    drop(lock);
    Ok((plan, true))
}

fn locator_path(root: &Path, locator: &str) -> Result<PathBuf> {
    if locator.is_empty()
        || Path::new(locator).is_absolute()
        || locator.split('/').any(|part| part == "." || part == "..")
    {
        return Err(error(
            "unsafe_path",
            "Evidence locator must stay inside the project",
        ));
    }
    let full = root.join(locator);
    crate::run_state::reject_symlink_parents(root, &full)?;
    let metadata = fs::symlink_metadata(&full)
        .map_err(|e| error("evidence_missing", format!("{}: {e}", full.display())))?;
    if metadata.file_type().is_symlink() {
        return Err(error(
            "unsafe_path",
            "Evidence target must not be a symlink",
        ));
    }
    let canonical = fs::canonicalize(&full)
        .map_err(|e| error("evidence_missing", format!("{}: {e}", full.display())))?;
    if !canonical.starts_with(root) {
        return Err(error("unsafe_path", "Evidence locator escapes the project"));
    }
    Ok(canonical)
}

fn read_regular(path: &Path) -> Result<Vec<u8>> {
    let metadata = fs::symlink_metadata(path)
        .map_err(|e| error("evidence_missing", format!("{}: {e}", path.display())))?;
    if !metadata.is_file()
        || metadata.file_type().is_symlink()
        || !crate::platform::single_link_path(path, &metadata)
            .map_err(|e| error("evidence_missing", e.0))?
    {
        return Err(error(
            "evidence_missing",
            "Evidence target must be a regular file",
        ));
    }
    fs::read(path).map_err(|e| error("io_error", format!("{}: {e}", path.display())))
}

fn verify_evidence(root: &Path, task: &Value) -> Result<()> {
    for item in task.get("evidence").and_then(Value::as_array).unwrap() {
        let locator = text(item.get("locator")).unwrap();
        let path = locator_path(root, locator)?;
        let bytes = read_regular(&path)?;
        if text(item.get("kind")) == Some("receipt") {
            let digest = hex(Sha256::digest(&bytes).as_slice());
            if item.get("receipt_sha256").and_then(Value::as_str) != Some(digest.as_str()) {
                return Err(error("evidence_mismatch", "Receipt evidence changed"));
            }
        }
    }
    Ok(())
}

fn status_change(
    project: &Path,
    run_id: &str,
    task_id: &str,
    status: &str,
    expected: u64,
) -> Result<(Value, bool)> {
    mutate(project, run_id, expected, |plan| {
        let tasks = match plan.get_mut("tasks").unwrap() {
            Value::Array(tasks) => tasks,
            _ => unreachable!(),
        };
        let index = tasks
            .iter()
            .position(|t| text(t.get("id")) == Some(task_id))
            .ok_or_else(|| error("task_not_found", "Task not found"))?;
        let current = text(tasks[index].get("status")).unwrap().to_owned();
        if current == status {
            return Ok(false);
        }
        let allowed = match current.as_str() {
            "pending" => ["running", "blocked"].contains(&status),
            "running" => ["done", "blocked"].contains(&status),
            "blocked" => ["pending", "running"].contains(&status),
            "done" => false,
            _ => false,
        };
        if !allowed {
            return Err(error(
                "task_status_invalid",
                format!("Invalid transition {current} -> {status}"),
            ));
        }
        if status == "running" {
            if !deps_done(&tasks[index], tasks) {
                return Err(error("task_not_eligible", "Dependencies not done"));
            }
            let proposed = [&tasks[index]];
            let conflicts = active_conflicts(tasks, &proposed);
            if !conflicts.is_empty() {
                return Err(error(
                    "task_scope_overlap",
                    format!("Scope overlap: {conflicts:?}"),
                ));
            }
        }
        if status == "done" && !deps_done(&tasks[index], tasks) {
            return Err(error("task_not_eligible", "Dependencies not done"));
        }
        if status == "done" {
            let root = project_root(project)?;
            verify_evidence(&root, &tasks[index])?;
            if !evidence_complete(&tasks[index]) {
                return Err(error("evidence_missing", "Criterion evidence missing"));
            }
            if tasks[index].get("tdd").and_then(Value::as_bool) == Some(true) {
                for criterion in tasks[index]
                    .get("criteria")
                    .and_then(Value::as_array)
                    .unwrap()
                {
                    let id = text(criterion.get("id")).unwrap();
                    if !crate::tdd::criterion_green(&root, run_id, task_id, id) {
                        return Err(error(
                            "evidence_missing",
                            format!("TDD GREEN missing for criterion {id}"),
                        ));
                    }
                }
            }
        }
        if let Value::Object(items) = &mut tasks[index] {
            items.iter_mut().find(|(key, _)| key == "status").unwrap().1 = Value::string(status);
        }
        Ok(true)
    })
}

fn add_evidence(
    project: &Path,
    run_id: &str,
    task_id: &str,
    criterion: &str,
    kind: &str,
    locator: &str,
    expected: u64,
) -> Result<(Value, bool)> {
    if !KINDS.contains(&kind) {
        return Err(error("plan_invalid", "Invalid evidence kind"));
    }
    let root = project_root(project)?;
    let path = locator_path(&root, locator)?;
    let (digest, observed) = if kind == "receipt" {
        let bytes = read_regular(&path)?;
        let digest = hex(Sha256::digest(&bytes).as_slice());
        let (stored, observed) = receipt_observed(&path)?;
        if digest != stored {
            return Err(error("receipt_mismatch", "Receipt digest changed"));
        }
        (Some(digest), Some(observed))
    } else {
        let bytes = read_regular(&path)?;
        if bytes.is_empty() {
            return Err(error(
                "evidence_missing",
                "Evidence target must not be empty",
            ));
        }
        (None, None)
    };
    mutate(project, run_id, expected, |plan| {
        let tasks = match plan.get_mut("tasks").unwrap() {
            Value::Array(tasks) => tasks,
            _ => unreachable!(),
        };
        let task = tasks
            .iter_mut()
            .find(|t| text(t.get("id")) == Some(task_id))
            .ok_or_else(|| error("task_not_found", "Task not found"))?;
        if text(task.get("status")) == Some("done") {
            return Err(error("plan_immutable_change", "Done task is immutable"));
        }
        if !task
            .get("criteria")
            .and_then(Value::as_array)
            .unwrap()
            .iter()
            .any(|c| text(c.get("id")) == Some(criterion))
        {
            return Err(error("criterion_not_found", "Criterion not found"));
        }
        let mut entry = Value::object([
            ("criterion_id", Value::string(criterion)),
            ("kind", Value::string(kind)),
            ("locator", Value::string(locator)),
        ]);
        if let (Some(digest), Some(observed)) = (digest, observed)
            && let Value::Object(items) = &mut entry
        {
            items.push(("receipt_sha256".into(), Value::string(digest)));
            items.push(("observed".into(), observed));
        }
        let evidence = match task.get_mut("evidence").unwrap() {
            Value::Array(evidence) => evidence,
            _ => unreachable!(),
        };
        if evidence.iter().any(|existing| {
            text(existing.get("criterion_id")) == Some(criterion)
                && text(existing.get("kind")) == Some(kind)
                && text(existing.get("locator")) == Some(locator)
        }) {
            if evidence.contains(&entry) {
                return Ok(false);
            }
            return Err(error("evidence_mismatch", "Conflicting evidence link"));
        }
        evidence.push(entry);
        Ok(true)
    })
}

fn value_json(value: &Value) -> serde_json::Value {
    serde_json::from_str(&value.compact()).unwrap_or(serde_json::Value::Null)
}

fn envelope(command: &str, data: serde_json::Value) -> serde_json::Value {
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
    if error.code == "usage_error" { 2 } else { 1 }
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

fn plan_heading(plan: Option<&serde_json::Value>) -> String {
    format!(
        "run {}: version {}, {} task(s)",
        human_value(plan.and_then(|plan| plan.get("run_id"))),
        human_value(plan.and_then(|plan| plan.get("plan_version"))),
        plan.and_then(|plan| plan.get("tasks"))
            .and_then(serde_json::Value::as_array)
            .map_or(0, Vec::len)
    )
}

fn human_conflicts(value: Option<&serde_json::Value>) -> String {
    value
        .and_then(serde_json::Value::as_array)
        .map(|pairs| {
            pairs
                .iter()
                .filter_map(|pair| {
                    let pair = pair.as_array()?;
                    Some(format!(
                        "{}/{}",
                        pair.first()?.as_str()?,
                        pair.get(1)?.as_str()?
                    ))
                })
                .collect::<Vec<_>>()
                .join(", ")
        })
        .filter(|joined| !joined.is_empty())
        .unwrap_or_else(|| "none".to_owned())
}

fn human_task_ids(value: Option<&serde_json::Value>) -> String {
    value
        .and_then(serde_json::Value::as_array)
        .map(|tasks| {
            tasks
                .iter()
                .filter_map(|task| task.get("id").and_then(serde_json::Value::as_str))
                .collect::<Vec<_>>()
                .join(", ")
        })
        .filter(|joined| !joined.is_empty())
        .unwrap_or_else(|| "none".to_owned())
}

fn print_next(data: &serde_json::Value) {
    match data
        .get("status")
        .and_then(serde_json::Value::as_str)
        .unwrap_or("unknown")
    {
        "task" => {
            let tasks = data
                .get("tasks")
                .and_then(serde_json::Value::as_array)
                .map(|tasks| tasks.to_vec())
                .unwrap_or_default();
            if tasks.len() == 1 {
                let task = &tasks[0];
                println!(
                    "Next task: {} (owner {}, scopes {}, criteria {})",
                    human_value(task.get("id")),
                    human_value(task.get("owner")),
                    human_list(task.get("write_scopes")),
                    human_list(task.get("criteria"))
                );
                return;
            }
            println!("Eligible tasks: {}", human_task_ids(data.get("tasks")));
            for task in tasks {
                println!(
                    "  {}: owner {}, scopes {}, criteria {}",
                    human_value(task.get("id")),
                    human_value(task.get("owner")),
                    human_list(task.get("write_scopes")),
                    human_list(task.get("criteria"))
                );
            }
        }
        "complete" => println!("All plan tasks are complete."),
        "blocked" => println!(
            "Blocked; waiting on tasks: {}.",
            human_list(data.get("tasks"))
        ),
        "in_progress" => println!(
            "In progress; active tasks: {}.",
            human_list(data.get("tasks"))
        ),
        "scope_overlap" => println!(
            "Scope overlap between task pairs: {}.",
            human_conflicts(data.get("conflicts"))
        ),
        "invalid" => {
            println!("Plan invalid:");
            if let Some(diagnostics) = data
                .get("diagnostics")
                .and_then(serde_json::Value::as_array)
            {
                for diagnostic in diagnostics {
                    println!("  {}", diagnostic.as_str().unwrap_or("unknown diagnostic"));
                }
            }
        }
        status => println!("Plan status: {status}."),
    }
}

fn print_human(command: &str, data: &serde_json::Value) {
    match command {
        "task plan init" => println!("Initialized plan for {}.", plan_heading(data.get("plan"))),
        "task plan update" => println!("Updated plan for {}.", plan_heading(data.get("plan"))),
        "task plan show" => {
            println!(
                "Plan for {}; {}.",
                plan_heading(data.get("plan")),
                if data.get("valid").and_then(serde_json::Value::as_bool) == Some(true) {
                    "valid"
                } else {
                    "invalid"
                }
            );
            if let Some(tasks) = data
                .get("plan")
                .and_then(|plan| plan.get("tasks"))
                .and_then(serde_json::Value::as_array)
            {
                for task in tasks {
                    println!(
                        "  {}: {} (owner {})",
                        human_value(task.get("id")),
                        human_value(task.get("status")),
                        human_value(task.get("owner"))
                    );
                }
            }
        }
        "task validate" => {
            if data.get("valid").and_then(serde_json::Value::as_bool) == Some(true) {
                println!("Plan valid.");
            } else {
                println!("Plan invalid:");
                if let Some(diagnostics) = data
                    .get("diagnostics")
                    .and_then(serde_json::Value::as_array)
                {
                    for diagnostic in diagnostics {
                        println!("  {}", diagnostic.as_str().unwrap_or("unknown diagnostic"));
                    }
                }
            }
        }
        "task next" => print_next(data),
        "task status" => {
            if data.get("status").and_then(serde_json::Value::as_str) == Some("unchanged") {
                println!("Task status unchanged; the task already has the requested status.");
            } else {
                println!(
                    "Task status updated; plan is now {}.",
                    plan_heading(data.get("plan"))
                );
            }
        }
        "task evidence" => {
            if data.get("status").and_then(serde_json::Value::as_str) == Some("unchanged") {
                println!("Criterion evidence unchanged; the links already match.");
            } else {
                println!(
                    "Criterion evidence linked; plan is now {}.",
                    plan_heading(data.get("plan"))
                );
            }
        }
        _ => println!("{command} completed."),
    }
}

fn parse_common(
    args: &[String],
) -> std::result::Result<(PathBuf, String, bool, Vec<String>), String> {
    let mut project = std::env::current_dir().map_err(|e| e.to_string())?;
    let mut run_id = None;
    let mut json = false;
    let mut rest = Vec::new();
    let mut index = 0;
    while index < args.len() {
        match args[index].as_str() {
            "--project" => {
                index += 1;
                let value = args
                    .get(index)
                    .filter(|value| !value.starts_with("--"))
                    .ok_or("--project requires a value")?;
                project = PathBuf::from(value);
            }
            "--run-id" => {
                index += 1;
                let value = args
                    .get(index)
                    .filter(|value| !value.starts_with("--"))
                    .ok_or("--run-id requires a value")?;
                run_id = Some(value.clone());
            }
            "--json" => json = true,
            other => rest.push(other.to_owned()),
        }
        index += 1;
    }
    Ok((project, run_id.ok_or("--run-id required")?, json, rest))
}

pub fn cli(args: &[String]) -> i32 {
    if crate::factory::help_requested(args) {
        println!(
            "usage: pro5 task <init|plan|validate|show|next|status|evidence|check|recover> [--run-id <id>] [--project <git-root>] [--json]"
        );
        println!("Run 'pro5 task' without arguments for usage errors without a panic.");
        return 0;
    }
    let json_requested = crate::factory::json_requested(args);
    let Some(command) = args.first().map(String::as_str) else {
        return crate::factory::usage_fail(args, "task", "missing command");
    };
    if command.starts_with('-') {
        return crate::factory::usage_fail(args, "task", "missing command");
    }
    let (project, run_id, json, mut rest) = match parse_common(&args[1..]) {
        Ok(value) => value,
        Err(message) => return crate::factory::usage_fail(args, "task", &message),
    };
    if rest.first().map(String::as_str) == Some(command) {
        rest.remove(0);
    }
    let full = if command == "plan" {
        match rest.first() {
            Some(sub) => format!("task plan {sub}"),
            None => "task plan".to_owned(),
        }
    } else {
        format!("task {command}")
    };
    let rest = rest.as_slice();
    let result: Result<(serde_json::Value, i32)> = match command {
        "plan" => plan_command(&project, &run_id, rest),
        "validate" => {
            if let Some(argument) = rest.first() {
                return fail(&full, json, error("usage_error", argument));
            }
            let root = match project_root(&project) {
                Ok(root) => root,
                Err(error) => return fail(&full, json, error),
            };
            let path = plan_path(&project, &run_id);
            match path.and_then(|p| read_plan(&p)) {
                Ok(plan) => match validate_plan(&plan, &run_id, &root) {
                    Ok(()) => {
                        let mut diagnostics = Vec::new();
                        for task in plan.get("tasks").and_then(Value::as_array).unwrap() {
                            if let Err(error) = verify_evidence(&root, task) {
                                diagnostics.push(error.message);
                            }
                        }
                        Ok((
                            json!({"valid": diagnostics.is_empty(), "diagnostics": diagnostics}),
                            if diagnostics.is_empty() { 0 } else { 1 },
                        ))
                    }
                    Err(error) => Ok((json!({"valid": false, "diagnostics": [error.message]}), 1)),
                },
                Err(error) => Err(error),
            }
        }
        "next" => {
            let mut all = false;
            for argument in rest {
                if argument == "--all" {
                    all = true;
                } else {
                    return fail(&full, json, error("usage_error", argument));
                }
            }
            next(&project, &run_id, all)
        }
        "status" => {
            let mut task = None;
            let mut status = None;
            let mut expected = None;
            let mut index = 0;
            while index < rest.len() {
                match rest[index].as_str() {
                    "--task" => {
                        index += 1;
                        task = rest.get(index).cloned();
                    }
                    "--status" => {
                        index += 1;
                        status = rest.get(index).cloned();
                    }
                    "--expect-version" => {
                        index += 1;
                        expected = rest.get(index).and_then(|v| v.parse().ok());
                    }
                    other => return fail(&full, json, error("usage_error", other)),
                }
                index += 1;
            }
            match (task, status, expected) {
                (Some(task), Some(status), Some(expected)) => {
                    match status_change(&project, &run_id, &task, &status, expected) {
                        Ok((_plan, false)) => Ok((json!({"status": "unchanged"}), 0)),
                        Ok((plan, true)) => {
                            Ok((json!({"changed": true, "plan": value_json(&plan)}), 0))
                        }
                        Err(error) => Err(error),
                    }
                }
                _ => Err(error(
                    "usage_error",
                    "task status requires --task, --status, --expect-version",
                )),
            }
        }
        "evidence" => {
            let mut task = None;
            let mut criterion = None;
            let mut kind = None;
            let mut locator = None;
            let mut expected = None;
            let mut index = 0;
            while index < rest.len() {
                match rest[index].as_str() {
                    "--task" => {
                        index += 1;
                        task = rest.get(index).cloned();
                    }
                    "--criterion" => {
                        index += 1;
                        criterion = rest.get(index).cloned();
                    }
                    "--kind" => {
                        index += 1;
                        kind = rest.get(index).cloned();
                    }
                    "--locator" => {
                        index += 1;
                        locator = rest.get(index).cloned();
                    }
                    "--expect-version" => {
                        index += 1;
                        expected = rest.get(index).and_then(|v| v.parse().ok());
                    }
                    other => return fail(&full, json, error("usage_error", other)),
                }
                index += 1;
            }
            match (task, criterion, kind, locator, expected) {
                (Some(task), Some(criterion), Some(kind), Some(locator), Some(expected)) => {
                    match add_evidence(
                        &project, &run_id, &task, &criterion, &kind, &locator, expected,
                    ) {
                        Ok((_plan, false)) => Ok((json!({"status": "unchanged"}), 0)),
                        Ok((plan, true)) => {
                            Ok((json!({"changed": true, "plan": value_json(&plan)}), 0))
                        }
                        Err(error) => Err(error),
                    }
                }
                _ => Err(error(
                    "usage_error",
                    "task evidence requires --task, --criterion, --kind, --locator, --expect-version",
                )),
            }
        }
        _ => {
            return fail(
                &full,
                json_requested,
                error("usage_error", "unknown command"),
            );
        }
    };
    match result {
        Ok((data, code)) => {
            if json {
                println!("{}", envelope(&full, data));
            } else {
                print_human(&full, &data);
            }
            code
        }
        Err(error) => fail(&full, json, error),
    }
}

fn plan_command(project: &Path, run_id: &str, rest: &[String]) -> Result<(serde_json::Value, i32)> {
    let sub = rest.first().map(String::as_str).unwrap_or("");
    let mut input = None;
    let mut expected = None;
    let mut index = 1;
    while index < rest.len() {
        match rest[index].as_str() {
            "--input" if matches!(sub, "init" | "update") => {
                index += 1;
                input = rest.get(index).map(PathBuf::from);
            }
            "--expect-version" if sub == "update" => {
                index += 1;
                expected = rest.get(index).and_then(|v| v.parse().ok());
            }
            other => return Err(error("usage_error", other)),
        }
        index += 1;
    }
    match sub {
        "init" => {
            let input = input.ok_or_else(|| error("usage_error", "--input required"))?;
            let root = project_root(project)?;
            let path = plan_path(project, run_id)?;
            match fs::symlink_metadata(&path) {
                Ok(_) => return Err(error("already_exists", "Plan already exists")),
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
                Err(e) => return Err(error("io_error", format!("{}: {e}", path.display()))),
            }
            let bytes = fs::read(&input).map_err(|e| error("io_error", e.to_string()))?;
            let plan = strict_json::parse(&bytes).map_err(|e| error("plan_invalid", e.0))?;
            validate_plan(&plan, run_id, &root)?;
            if plan.get("plan_version").and_then(Value::as_u64) != Some(1) {
                return Err(error("plan_invalid", "Initial plan version must be 1"));
            }
            for task in plan.get("tasks").and_then(Value::as_array).unwrap() {
                if text(task.get("status")) != Some("pending")
                    || !task
                        .get("evidence")
                        .and_then(Value::as_array)
                        .is_some_and(|evidence| evidence.is_empty())
                {
                    return Err(error(
                        "plan_immutable_change",
                        "New tasks must be pending with empty evidence",
                    ));
                }
            }
            let _lock = Lock::acquire(&path.with_file_name("run.json"))?;
            crate::run_state::atomic_write(&path, &plan)?;
            Ok((json!({"plan": value_json(&plan)}), 0))
        }
        "show" => {
            let root = project_root(project)?;
            let path = plan_path(project, run_id)?;
            let plan = read_plan(&path)?;
            let valid = validate_plan(&plan, run_id, &root).is_ok();
            Ok((json!({"valid": valid, "plan": value_json(&plan)}), 0))
        }
        "update" => {
            let input = input.ok_or_else(|| error("usage_error", "--input required"))?;
            let expected =
                expected.ok_or_else(|| error("usage_error", "--expect-version required"))?;
            let bytes = fs::read(&input).map_err(|e| error("io_error", e.to_string()))?;
            let candidate = strict_json::parse(&bytes).map_err(|e| error("plan_invalid", e.0))?;
            let (plan, _) = mutate(project, run_id, expected, |current| {
                let root = project_root(project)?;
                validate_plan(&candidate, run_id, &root)?;
                if candidate.get("plan_version").and_then(Value::as_u64) != Some(expected) {
                    return Err(error("plan_version_conflict", "Candidate version mismatch"));
                }
                let current_tasks = current.get("tasks").and_then(Value::as_array).unwrap();
                let candidate_tasks = candidate.get("tasks").and_then(Value::as_array).unwrap();
                if candidate_tasks.len() < current_tasks.len() {
                    return Err(error("plan_immutable_change", "Existing tasks removed"));
                }
                for (index, old) in current_tasks.iter().enumerate() {
                    let new = candidate_tasks
                        .get(index)
                        .ok_or_else(|| error("plan_immutable_change", "Task removed"))?;
                    for key in [
                        "id",
                        "deps",
                        "owner",
                        "write_scopes",
                        "tdd",
                        "status",
                        "evidence",
                    ] {
                        if old.get(key) != new.get(key) {
                            return Err(error(
                                "plan_immutable_change",
                                format!("Task field changed: {key}"),
                            ));
                        }
                    }
                    let old_criteria = old.get("criteria").and_then(Value::as_array).unwrap();
                    let new_criteria = new.get("criteria").and_then(Value::as_array).unwrap();
                    if new_criteria.len() < old_criteria.len()
                        || old_criteria
                            .iter()
                            .enumerate()
                            .any(|(index, criterion)| new_criteria.get(index) != Some(criterion))
                    {
                        return Err(error("plan_immutable_change", "Existing criteria changed"));
                    }
                    if new_criteria.len() > old_criteria.len()
                        && text(old.get("status")) != Some("pending")
                    {
                        return Err(error(
                            "plan_immutable_change",
                            "Criteria may only be added to pending tasks",
                        ));
                    }
                }
                for new in candidate_tasks.iter().skip(current_tasks.len()) {
                    if text(new.get("status")) != Some("pending")
                        || !new
                            .get("evidence")
                            .and_then(Value::as_array)
                            .is_some_and(|v| v.is_empty())
                    {
                        return Err(error(
                            "plan_immutable_change",
                            "New tasks must be pending with empty evidence",
                        ));
                    }
                }
                *current = candidate;
                Ok(true)
            })?;
            Ok((json!({"plan": value_json(&plan)}), 0))
        }
        _ => Err(error("usage_error", "task plan init|update|show")),
    }
}
