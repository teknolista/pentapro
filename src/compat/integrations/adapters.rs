//! Legacy command adapters and reconciliation (I5-UPD-05, I5-TOOL-05).
//!
//! OpenSpec 2.2.0 is skills-only: adapters exist only so `init`/`update` can
//! find and delete command files earlier releases generated. A file is deleted
//! only when it is byte-equal (after checkout normalization) to current or
//! released output; edited or unreadable files are kept and reported.

use serde::Deserialize;
use std::{
    collections::BTreeMap,
    path::{Path, PathBuf},
};

use super::{
    assets, catalog, legacy,
    plan::Ops,
    skills::{ALL_WORKFLOWS, is_released_generated},
};

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Adapter {
    pub tool_id: String,
    pub invocation_prefix: String,
    pub commands: BTreeMap<String, String>,
}

pub fn adapters() -> &'static [Adapter] {
    static ADAPTERS: std::sync::OnceLock<Vec<Adapter>> = std::sync::OnceLock::new();
    ADAPTERS.get_or_init(|| {
        serde_json::from_str(assets::ADAPTERS_JSON).expect("captured adapters must parse")
    })
}

pub fn adapter(tool_id: &str) -> Option<&'static Adapter> {
    adapters().iter().find(|adapter| adapter.tool_id == tool_id)
}

/// Current generated command content, keyed by tool then relative path.
pub fn current_commands() -> &'static BTreeMap<String, BTreeMap<String, String>> {
    static CURRENT: std::sync::OnceLock<BTreeMap<String, BTreeMap<String, String>>> =
        std::sync::OnceLock::new();
    CURRENT.get_or_init(|| {
        serde_json::from_str(assets::CURRENT_COMMANDS_JSON)
            .expect("captured current commands must parse")
    })
}

/// Project-relative command paths a tool's adapter knows, for every workflow
/// (current root only).
pub fn command_paths(tool_id: &str) -> Vec<(String, String)> {
    command_candidates(tool_id, false)
        .into_iter()
        .map(|candidate| (candidate.workflow, candidate.relative))
        .collect()
}

/// Project-relative command paths a tool's adapter knows at its current root
/// plus each of its pinned former roots.
pub fn command_paths_including_former_roots(tool_id: &str) -> Vec<(String, String)> {
    command_candidates(tool_id, true)
        .into_iter()
        .map(|candidate| (candidate.workflow, candidate.relative))
        .collect()
}

#[derive(Debug, Clone)]
struct CommandCandidate {
    workflow: String,
    relative: String,
    current_relative: String,
}

fn command_candidates(tool_id: &str, include_former_roots: bool) -> Vec<CommandCandidate> {
    let Some(adapter) = adapter(tool_id) else {
        return Vec::new();
    };
    let current_root = catalog::tool(tool_id).and_then(|tool| tool.skills_dir.clone());
    let former_roots: Vec<String> = if include_former_roots {
        legacy::legacy_roots_for_tool(tool_id)
            .into_iter()
            .map(|legacy| legacy.from.to_owned())
            .collect()
    } else {
        Vec::new()
    };
    let mut paths = Vec::new();
    let mut seen = std::collections::BTreeSet::new();
    for workflow in ALL_WORKFLOWS {
        let Some(path) = adapter.commands.get(*workflow) else {
            continue;
        };
        if path.starts_with('/') || path.starts_with('\\') {
            continue;
        }
        let current = path.replace('\\', "/");
        if seen.insert(current.clone()) {
            paths.push(CommandCandidate {
                workflow: (*workflow).to_owned(),
                relative: current.clone(),
                current_relative: current.clone(),
            });
        }
        if let Some(current_root) = current_root.as_deref() {
            for legacy_root in &former_roots {
                let Some(former) = legacy::legacy_command_path(&current, current_root, legacy_root)
                else {
                    continue;
                };
                if seen.insert(former.clone()) {
                    paths.push(CommandCandidate {
                        workflow: (*workflow).to_owned(),
                        relative: former,
                        current_relative: current.clone(),
                    });
                }
            }
        }
    }
    paths
}

#[derive(Debug, Clone, Default)]
pub struct ReconcileResult {
    pub removed: Vec<String>,
    pub kept: Vec<String>,
    pub unchecked: Vec<String>,
}

/// Classify a tool's current-root command files as generated (safe to delete)
/// or kept.
pub fn classify_command_files(project: &Path, tool_id: &str, ops: &dyn Ops) -> ReconcileResult {
    classify_command_files_with_former_roots(project, tool_id, ops, false)
}

/// Classify a tool's command files, optionally including its pinned
/// former-root command paths (move cleanup).
pub fn classify_command_files_with_former_roots(
    project: &Path,
    tool_id: &str,
    ops: &dyn Ops,
    include_former_roots: bool,
) -> ReconcileResult {
    let mut result = ReconcileResult::default();
    let current = current_commands().get(tool_id);
    for candidate in command_candidates(tool_id, include_former_roots) {
        let full = project.join(
            candidate
                .relative
                .replace('/', std::path::MAIN_SEPARATOR_STR),
        );
        if !ops.exists(&full) && ops.link_target(&full).is_none() {
            continue;
        }
        let Ok(content) = ops.read(&full) else {
            result.unchecked.push(candidate.relative);
            continue;
        };
        let normalized = assets::normalize_generated_file(&content);
        let matches_current = current
            .and_then(|paths| {
                paths
                    .get(&candidate.current_relative)
                    .or_else(|| paths.get(&candidate.relative))
            })
            .map(|expected| assets::normalize_generated_file(expected) == normalized)
            .unwrap_or(false);
        if matches_current || is_released_generated(&content) {
            result.removed.push(candidate.relative);
        } else {
            result.kept.push(candidate.relative);
        }
    }
    result
}

/// Delete generated command files, keeping edited ones (I5-UPD-05).
pub fn reconcile_command_files(
    project: &Path,
    tool_id: &str,
    ops: &mut dyn Ops,
) -> Result<ReconcileResult, super::IntegrationError> {
    let classified = classify_command_files(project, tool_id, ops);
    for relative in &classified.removed {
        let full = project.join(relative);
        ops.remove_file(&full, tool_id)
            .map_err(|error| super::IntegrationError::io("command_remove_failed", &full, &error))?;
    }
    Ok(classified)
}

/// Remove empty directories left by command cleanup, stopping at the project.
pub fn prune_empty_parents(project: &Path, removed: &[String]) {
    for relative in removed {
        let mut dir = project.join(relative).parent().map(Path::to_path_buf);
        while let Some(current) = dir {
            if current == project || !current.starts_with(project) {
                break;
            }
            if !super::reaches_without_link_path(project, &current) {
                break;
            }
            match std::fs::remove_dir(&current) {
                Ok(()) => dir = current.parent().map(Path::to_path_buf),
                Err(_) => break,
            }
        }
    }
}

/// Whether the tool has any command adapter (adapter-backed surface).
pub fn is_adapter_backed(tool_id: &str) -> bool {
    adapter(tool_id).is_some()
}

/// Project-relative command paths for every adapter, used by the sweep.
pub fn all_command_paths() -> BTreeMap<String, Vec<String>> {
    adapters()
        .iter()
        .map(|adapter| {
            (
                adapter.tool_id.clone(),
                command_paths(&adapter.tool_id)
                    .into_iter()
                    .map(|(_, path)| path)
                    .collect(),
            )
        })
        .collect()
}

/// Resolve a command path to a full project path (never through a link).
pub fn command_full_path(project: &Path, relative: &str) -> PathBuf {
    project.join(relative)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn registry_has_pinned_adapters() {
        assert_eq!(adapters().len(), 34);
        assert!(adapter("claude").is_some());
        assert!(adapter("cursor").is_some());
        assert!(adapter("amazon-q").is_some());
    }

    #[test]
    fn claude_command_paths_are_project_relative() {
        let paths = command_paths("claude");
        assert!(
            paths
                .iter()
                .any(|(_, path)| path == ".claude/commands/opsx/propose.md")
        );
    }
}
