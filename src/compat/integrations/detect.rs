//! Project-local tool detection (I5-INIT-05, I5-TOOL-03).
//!
//! Detection never looks at a machine-global skill tree: only the selected
//! project's own paths, the `.agents/skills` target list and per-tool links.

use std::path::{Path, PathBuf};

use super::{
    SHARED_SKILLS_DIR, TARGET_FILE_NAME,
    catalog::{self, Tool},
    plan::Ops,
};

pub fn shared_skills_dir(project: &Path) -> PathBuf {
    project.join(SHARED_SKILLS_DIR)
}

pub fn target_list_path(project: &Path) -> PathBuf {
    shared_skills_dir(project).join(TARGET_FILE_NAME)
}

fn is_openspec_source(source: &str) -> bool {
    let mut text = source.trim().to_lowercase();
    for prefix in [
        "https://github.com/",
        "http://github.com/",
        "git@github.com:",
    ] {
        if let Some(rest) = text.strip_prefix(prefix) {
            text = rest.to_owned();
            break;
        }
    }
    while text.ends_with('/') {
        text.pop();
    }
    if let Some(rest) = text.strip_suffix("/skills") {
        text = rest.to_owned();
    }
    if let Some(rest) = text.strip_suffix(".git") {
        text = rest.to_owned();
    }
    text == "fission-ai/openspec"
}

fn infer_pre_list_tool(project: &Path, ops: &dyn Ops) -> Option<String> {
    let shared = shared_skills_dir(project);
    if !ops.exists(&shared) {
        return None;
    }
    let mut found_generic = false;
    for name in catalog::skill_names() {
        let skill_file = shared.join(name).join("SKILL.md");
        if !ops.exists(&skill_file) {
            continue;
        }
        let Ok(content) = ops.read(&skill_file) else {
            continue;
        };
        if !super::skills::is_released_generated(&content) {
            continue;
        }
        if content.contains("$openspec-") {
            return Some("codex".to_owned());
        }
        if content.contains("/openspec-") {
            found_generic = true;
        }
    }
    found_generic.then(|| "agents".to_owned())
}

fn infer_skills_lock_tool(project: &Path, ops: &dyn Ops) -> Option<String> {
    let lock_file = project.join("skills-lock.json");
    let text = ops.read(&lock_file).ok()?;
    let value: serde_json::Value = serde_json::from_str(&text).ok()?;
    let skills = value.get("skills")?.as_object()?;
    let names: Vec<String> = catalog::skill_names()
        .iter()
        .filter(|name| {
            skills
                .get(name.as_str())
                .and_then(|entry| entry.get("source"))
                .and_then(serde_json::Value::as_str)
                .is_some_and(is_openspec_source)
        })
        .cloned()
        .collect();
    if names.is_empty() {
        return None;
    }
    let shared = shared_skills_dir(project);
    if names
        .iter()
        .any(|name| ops.exists(&shared.join(name).join("SKILL.md")))
    {
        Some("agents".to_owned())
    } else {
        None
    }
}

/// The known tools named by `.agents/skills/.openspec-target`, with pinned
/// pre-list released-output and `skills-lock.json` inference fallbacks.
pub fn read_tool_list(project: &Path, ops: &dyn Ops) -> Vec<String> {
    let path = target_list_path(project);
    let known: Vec<&str> = catalog::tools()
        .iter()
        .map(|tool| tool.value.as_str())
        .collect();
    let explicit: Vec<String> = ops
        .read(&path)
        .map(|text| {
            text.split(['\n', '\r'])
                .map(str::trim)
                .filter(|line| !line.is_empty())
                .map(|line| {
                    let first = line.split_whitespace().next().unwrap_or(line);
                    catalog::resolve_alias(first)
                })
                .filter(|id| known.contains(&id.as_str()))
                .collect()
        })
        .unwrap_or_default();
    if !explicit.is_empty() {
        return explicit;
    }
    infer_pre_list_tool(project, ops)
        .or_else(|| infer_skills_lock_tool(project, ops))
        .into_iter()
        .collect()
}

/// The listed tools OpenSpec gave files of their own (links/commands).
pub fn listed_tools_with_own_files(project: &Path, ops: &dyn Ops) -> Vec<String> {
    let path = target_list_path(project);
    let Ok(text) = ops.read(&path) else {
        return Vec::new();
    };
    text.split(['\n', '\r'])
        .filter_map(|line| {
            let mut tokens = line.trim().split_whitespace();
            let id = catalog::resolve_alias(tokens.next()?);
            (tokens.next() == Some("own-files")).then_some(id)
        })
        .collect()
}

pub fn is_tool_listed(project: &Path, tool_id: &str, ops: &dyn Ops) -> bool {
    read_tool_list(project, ops).iter().any(|id| id == tool_id)
}

pub fn has_open_spec_skill(dir: &Path, ops: &dyn Ops) -> bool {
    catalog::skill_names()
        .iter()
        .any(|skill| ops.exists(&dir.join(skill).join("SKILL.md")))
}

/// Where a tool's OpenSpec skills live, most current first (shared copy when
/// listed, then its own link folder).
pub fn skill_dirs_for_tool(project: &Path, tool: &Tool, ops: &dyn Ops) -> Vec<PathBuf> {
    let mut dirs = Vec::new();
    if tool.linked {
        dirs.push(project.join(&tool.project_skills_dir));
    }
    if is_tool_listed(project, &tool.value, ops) {
        dirs.push(shared_skills_dir(project));
    }
    if !tool.linked && tool.skills_dir.as_deref() != Some(".agents") {
        if let Some(skills_dir) = &tool.skills_dir {
            let own = project.join(skills_dir).join("skills");
            if !dirs.contains(&own) {
                dirs.push(own);
            }
        }
    }
    dirs
}

/// Whether a listed tool still has evidence of its own (a link, or a command
/// file). A listed skills-only tool with no own files is present by listing.
pub fn is_listed_tool_present(project: &Path, tool: &Tool, ops: &dyn Ops) -> bool {
    if !is_tool_listed(project, &tool.value, ops) {
        return false;
    }
    if !listed_tools_with_own_files(project, ops)
        .iter()
        .any(|id| id == &tool.value)
    {
        return true;
    }
    if tool.linked {
        let link_dir = project.join(&tool.project_skills_dir);
        return catalog::skill_names().iter().any(|skill| {
            ops.exists(&link_dir.join(skill)) || ops.exists(&link_dir.join(skill).join("SKILL.md"))
        });
    }
    true
}

/// Tools present in the project from their project-local signals only.
pub fn available_tools(project: &Path, ops: &dyn Ops) -> Vec<&'static Tool> {
    let listed = read_tool_list(project, ops);
    catalog::tools()
        .iter()
        .filter(|tool| {
            if !tool.detection_paths.is_empty() {
                let shared_skill_root = ".agents";
                return tool.detection_paths.iter().any(|detection| {
                    let relative = detection.trim_start_matches("./");
                    if tool.skills_dir.as_deref() == Some(shared_skill_root)
                        && (relative == shared_skill_root
                            || relative.starts_with(&format!("{shared_skill_root}/skills")))
                    {
                        return false;
                    }
                    if !ops.exists(&project.join(relative)) {
                        return false;
                    }
                    if relative.ends_with("/skills")
                        && !listed.is_empty()
                        && !listed.iter().any(|id| id == &tool.value)
                    {
                        return has_open_spec_skill(&project.join(relative), ops);
                    }
                    true
                }) || (is_tool_listed(project, &tool.value, ops)
                    && is_listed_tool_present(project, tool, ops));
            }
            if let Some(skills_dir) = &tool.skills_dir {
                if skills_dir != ".agents" && ops.is_dir(&project.join(skills_dir)) {
                    return true;
                }
            }
            is_tool_listed(project, &tool.value, ops) && is_listed_tool_present(project, tool, ops)
        })
        .collect()
}

/// Tools currently configured in the project (skills, links or commands).
pub fn configured_tools(project: &Path, ops: &dyn Ops) -> Vec<&'static Tool> {
    catalog::tools()
        .iter()
        .filter(|tool| {
            let dirs = skill_dirs_for_tool(project, tool, ops);
            dirs.iter().any(|dir| has_open_spec_skill(dir, ops))
                || is_listed_tool_present(project, tool, ops)
        })
        .collect()
}

/// The configured tool ids in catalog order.
pub fn configured_tool_ids(project: &Path, ops: &dyn Ops) -> Vec<String> {
    configured_tools(project, ops)
        .into_iter()
        .map(|tool| tool.value.clone())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::super::plan::RealOps;
    use super::*;
    use std::fs;

    #[test]
    fn bare_agents_and_github_do_not_detect() {
        let root = std::env::temp_dir().join(format!("i5-detect-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(root.join(".agents")).unwrap();
        fs::create_dir_all(root.join(".github")).unwrap();
        let ops = RealOps::default();
        assert!(available_tools(&root, &ops).is_empty());
        let _ = fs::remove_dir_all(&root);
    }
}
