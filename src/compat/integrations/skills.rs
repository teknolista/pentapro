//! Profile workflows and the shared skill install (I5-INIT-11/12/14/21).
//!
//! Every tool's project skills live in `.agents/skills/`; linked tools get a
//! relative link (or a copy where links are unavailable) in their own folder.
//! Project sets never install the router skill (I5-D-03).

use std::{
    collections::BTreeSet,
    path::{Path, PathBuf},
};

use super::{
    IntegrationError, SHARED_SKILLS_DIR, assets,
    catalog::{self, Tool},
    detect::{
        has_open_spec_skill, is_tool_listed, read_tool_list, shared_skills_dir, target_list_path,
    },
    plan::Ops,
};

pub const CORE_WORKFLOWS: &[&str] = &["propose", "explore", "apply", "update", "sync", "archive"];
pub const ALL_WORKFLOWS: &[&str] = &[
    "propose",
    "explore",
    "new",
    "continue",
    "apply",
    "update",
    "ff",
    "sync",
    "archive",
    "bulk-archive",
    "verify",
    "onboard",
];
pub const ROUTER_WORKFLOW: &str = "router";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Profile {
    Core,
    Custom,
}

/// Resolve a profile's workflow order; `custom` inserts `sync` before archive.
pub fn profile_workflows(profile: Profile, custom: Option<&[String]>) -> Vec<String> {
    match profile {
        Profile::Core => CORE_WORKFLOWS
            .iter()
            .map(|workflow| (*workflow).to_owned())
            .collect(),
        Profile::Custom => {
            let mut workflows: Vec<String> = custom.unwrap_or(&[]).to_vec();
            let needs_sync = workflows
                .iter()
                .any(|workflow| workflow == "archive" || workflow == "bulk-archive")
                && !workflows.iter().any(|workflow| workflow == "sync");
            if needs_sync {
                if let Some(index) = workflows
                    .iter()
                    .position(|workflow| workflow == "archive" || workflow == "bulk-archive")
                {
                    workflows.insert(index, "sync".to_owned());
                }
            }
            workflows
        }
    }
}

/// The skill directories a project install writes, in workflow order. The
/// router (`openspec`) is deliberately excluded for project sets.
pub fn project_skill_dirs(workflows: &[String]) -> Vec<String> {
    let mut dirs = Vec::new();
    for workflow in workflows {
        if workflow == ROUTER_WORKFLOW {
            continue;
        }
        if let Some(dir) = catalog::skill_dir_for_workflow(workflow) {
            if !dirs.iter().any(|existing| existing == dir) {
                dirs.push(dir.to_owned());
            }
        }
    }
    dirs
}

/// The pinned `.openspec-target` bytes for a tool set.
pub fn format_target_list(tools: &[&Tool]) -> String {
    let mut rows: Vec<String> = tools
        .iter()
        .map(|tool| {
            if tool.linked {
                format!("{} own-files", tool.value)
            } else {
                tool.value.clone()
            }
        })
        .collect();
    rows.sort();
    rows.dedup();
    rows.into_iter().map(|row| format!("{row}\n")).collect()
}

fn shared_skill_dir(project: &Path, skill: &str) -> PathBuf {
    shared_skills_dir(project).join(skill)
}

/// Collapse `.` and `..` components without touching the filesystem, so a
/// dangling link to the expected target still classifies as that link.
fn lexical_normalize(path: &Path) -> PathBuf {
    use std::path::Component;
    let mut out = PathBuf::new();
    for component in path.components() {
        match component {
            Component::CurDir => {}
            Component::ParentDir => {
                if !out.pop() {
                    out.push("..");
                }
            }
            other => out.push(other.as_os_str()),
        }
    }
    out
}

fn link_skill_dir(project: &Path, tool: &Tool, skill: &str) -> PathBuf {
    project.join(&tool.project_skills_dir).join(skill)
}

/// Whether a tool's own link spot is OpenSpec's to replace.
fn link_spot(project: &Path, tool: &Tool, skill: &str, ops: &dyn Ops) -> LinkSpot {
    let link = link_skill_dir(project, tool, skill);
    let target = shared_skill_dir(project, skill);
    if let Some(linked) = ops.link_target(&link) {
        let resolved = if linked.is_absolute() {
            linked
        } else {
            link.parent().unwrap_or_else(|| Path::new(".")).join(linked)
        };
        let resolved = lexical_normalize(&resolved);
        let expected = lexical_normalize(&target);
        return if resolved == expected {
            LinkSpot::Link
        } else {
            LinkSpot::User
        };
    }
    let skill_file = link.join("SKILL.md");
    if !ops.exists(&skill_file) {
        return LinkSpot::Missing;
    }
    if ops.is_dir(&skill_file) {
        return LinkSpot::User;
    }
    let Ok(content) = ops.read(&skill_file) else {
        return LinkSpot::User;
    };
    let expected = assets::skill_markdown(skill).unwrap_or_default();
    if assets::normalize_generated_file(&content) == assets::normalize_generated_file(expected) {
        LinkSpot::Copy
    } else if is_released_generated(&content) {
        LinkSpot::Released
    } else {
        LinkSpot::User
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum LinkSpot {
    Missing,
    Link,
    Copy,
    Released,
    User,
}

pub fn is_released_generated(content: &str) -> bool {
    static RELEASED: std::sync::OnceLock<BTreeSet<String>> = std::sync::OnceLock::new();
    let released = RELEASED.get_or_init(|| {
        assets::RELEASED_FINGERPRINTS
            .lines()
            .map(str::trim)
            .filter(|line| !line.is_empty())
            .map(str::to_owned)
            .collect()
    });
    released.contains(&assets::fingerprint_generated_content(content))
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ToolFailure {
    pub tool: String,
    pub error: String,
}

#[derive(Debug, Clone, Default)]
pub struct InstallResult {
    pub written: usize,
    pub removed: usize,
    pub kept: Vec<String>,
    /// Shared `SKILL.md` files that existed and differed from the generated
    /// text before this install overwrote them (I5-DRIFT-01).
    pub edited_shared: Vec<String>,
    /// Per-tool failures; a real update reports them and exits 1, a dry run
    /// records them and exits 0.
    pub failures: Vec<ToolFailure>,
}

/// Write the shared skill copy, per-tool links and `.openspec-target`.
///
/// `tools` is every tool set up in the project (selected plus already
/// configured); `workflows` is the effective project workflow list.
pub fn install_shared_skills(
    project: &Path,
    tools: &[&Tool],
    workflows: &[String],
    ops: &mut dyn Ops,
) -> Result<InstallResult, IntegrationError> {
    let mut result = InstallResult::default();
    if tools.is_empty() {
        return Ok(result);
    }
    let skill_dirs = project_skill_dirs(workflows);
    let shared = shared_skills_dir(project);

    if skill_dirs.is_empty() {
        // A profile with no workflows installs nothing (and gets no router).
        for name in catalog::skill_names() {
            let dir = shared.join(name);
            if ops.exists(&dir) {
                ops.remove_dir(&dir, "openspec")
                    .map_err(|error| IntegrationError::io("skill_remove_failed", &dir, &error))?;
                result.removed += 1;
            }
            for tool in tools {
                if !tool.linked {
                    continue;
                }
                let own = link_skill_dir(project, tool, name);
                if ops.exists(&own) || ops.link_target(&own).is_some() {
                    ops.remove_dir(&own, &tool.value).map_err(|error| {
                        IntegrationError::io("skill_remove_failed", &own, &error)
                    })?;
                    result.removed += 1;
                }
            }
        }
        let marker = target_list_path(project);
        if ops.exists(&marker) {
            ops.remove_file(&marker, "openspec").map_err(|error| {
                IntegrationError::io("target_list_remove_failed", &marker, &error)
            })?;
        }
        return Ok(result);
    }

    for skill in &skill_dirs {
        for (relative, bytes) in assets::skill_files(skill) {
            let text = std::str::from_utf8(bytes).map_err(|error| {
                IntegrationError::new(
                    "asset_decode",
                    format!("skill asset {skill}/{relative}: {error}"),
                )
            })?;
            let target = shared.join(skill).join(relative);
            let existed = ops.exists(&target);
            let current = ops.read(&target).ok();
            let current = current
                .as_deref()
                .map(assets::normalize_generated_file)
                .unwrap_or_default();
            if current != assets::normalize_generated_file(text) {
                if existed && *relative == "SKILL.md" && !result.edited_shared.contains(skill) {
                    result.edited_shared.push(skill.clone());
                }
                ops.write_file(&target, text, "openspec")
                    .map_err(|error| IntegrationError::io("skill_write_failed", &target, &error))?;
            }
        }
    }

    // Keep the shared copy current and drop skills no workflow selects.
    for name in catalog::skill_names() {
        if skill_dirs.iter().any(|skill| skill == name)
            || catalog::skill_dir_for_workflow(ROUTER_WORKFLOW) == Some(name.as_str())
        {
            continue;
        }
        let dir = shared.join(name);
        if ops.exists(&dir) {
            ops.remove_dir(&dir, "openspec")
                .map_err(|error| IntegrationError::io("skill_remove_failed", &dir, &error))?;
            result.removed += 1;
        }
    }

    for tool in tools {
        if !tool.linked {
            continue;
        }
        for skill in &skill_dirs {
            let link = link_skill_dir(project, tool, skill);
            let target = shared_skill_dir(project, skill);
            match link_spot(project, tool, skill, ops) {
                LinkSpot::Link => {}
                LinkSpot::Missing | LinkSpot::Copy | LinkSpot::Released => {
                    if let Err(error) = ops.link_skill(&link, &target, &tool.value) {
                        result.failures.push(ToolFailure {
                            tool: tool.value.clone(),
                            error: format!("could not link {}: {error}", link.display()),
                        });
                    }
                }
                LinkSpot::User => {
                    result.kept.push(link.display().to_string());
                }
            }
        }
        // Deselected skills in the tool's own folder.
        if let Ok(entries) = std::fs::read_dir(project.join(&tool.project_skills_dir)) {
            for entry in entries.flatten() {
                let name = entry.file_name().to_string_lossy().into_owned();
                if catalog::skill_names().iter().any(|skill| skill == &name)
                    && !skill_dirs.iter().any(|skill| skill == &name)
                    && catalog::skill_dir_for_workflow(ROUTER_WORKFLOW) != Some(name.as_str())
                {
                    let dir = entry.path();
                    match ops.remove_dir(&dir, &tool.value) {
                        Ok(()) => result.removed += 1,
                        Err(error) => result.failures.push(ToolFailure {
                            tool: tool.value.clone(),
                            error: format!("could not remove {}: {error}", dir.display()),
                        }),
                    }
                }
            }
        }
    }

    let marker = target_list_path(project);
    let list = format_target_list(tools);
    if ops.read(&marker).ok().as_deref() != Some(list.as_str()) {
        ops.write_file(&marker, &list, "openspec")
            .map_err(|error| IntegrationError::io("target_list_write_failed", &marker, &error))?;
    }

    result.written = skill_dirs.len();
    Ok(result)
}

/// A tool's shared skill state, used by drift checks.
pub fn tool_skill_status(project: &Path, tool: &Tool, ops: &dyn Ops) -> (bool, usize) {
    let mut count = 0;
    let mut dirs = Vec::new();
    if tool.linked {
        dirs.push(project.join(&tool.project_skills_dir));
    }
    if is_tool_listed(project, &tool.value, ops) {
        dirs.push(shared_skills_dir(project));
    }
    if dirs.is_empty() {
        dirs.push(shared_skills_dir(project));
    }
    for skill in catalog::skill_names() {
        if dirs.iter().any(|dir| has_open_spec_skill(dir, ops)) {
            if dirs
                .iter()
                .any(|dir| ops.exists(&dir.join(skill).join("SKILL.md")))
            {
                count += 1;
            }
        }
    }
    (count > 0, count)
}

/// Whether a tool's skill files differ from the generated text.
pub fn skill_files_drift(project: &Path, tool: &Tool, workflows: &[String], ops: &dyn Ops) -> bool {
    let dirs = if tool.linked {
        vec![
            project.join(&tool.project_skills_dir),
            shared_skills_dir(project),
        ]
    } else {
        vec![shared_skills_dir(project)]
    };
    for skill in project_skill_dirs(workflows) {
        for (relative, bytes) in assets::skill_files(&skill) {
            let expected =
                assets::normalize_generated_file(std::str::from_utf8(bytes).unwrap_or_default());
            let mut found = false;
            for dir in &dirs {
                let file = dir.join(&skill).join(relative);
                if !ops.exists(&file) {
                    continue;
                }
                found = true;
                let Ok(content) = ops.read(&file) else {
                    return true;
                };
                if assets::normalize_generated_file(&content) != expected {
                    return true;
                }
            }
            if !found {
                return true;
            }
        }
    }
    false
}

/// Installed workflow ids across the given tools (for profile notes).
pub fn scan_installed_workflows(project: &Path, tools: &[&Tool], ops: &dyn Ops) -> Vec<String> {
    let mut installed = Vec::new();
    for workflow in ALL_WORKFLOWS {
        let dir = catalog::skill_dir_for_workflow(workflow).unwrap_or_default();
        let present = tools.iter().any(|tool| {
            let dirs = if tool.linked {
                vec![
                    project.join(&tool.project_skills_dir),
                    shared_skills_dir(project),
                ]
            } else {
                vec![shared_skills_dir(project)]
            };
            dirs.iter()
                .any(|base| ops.exists(&base.join(dir).join("SKILL.md")))
        });
        if present {
            installed.push((*workflow).to_owned());
        }
    }
    installed
}

/// The shared tool list, or empty when the project has none.
pub fn listed_tools(project: &Path, ops: &dyn Ops) -> Vec<String> {
    read_tool_list(project, ops)
}

/// The path of a tool's own skill folder.
pub fn own_skill_dir(project: &Path, tool: &Tool) -> PathBuf {
    project.join(&tool.project_skills_dir)
}

/// The shared skills root.
pub fn shared_root(project: &Path) -> PathBuf {
    project.join(SHARED_SKILLS_DIR)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn core_project_set_has_six_skills_and_no_router() {
        let workflows = profile_workflows(Profile::Core, None);
        assert_eq!(
            workflows,
            vec!["propose", "explore", "apply", "update", "sync", "archive"]
        );
        let dirs = project_skill_dirs(&workflows);
        assert_eq!(dirs.len(), 6);
        assert!(!dirs.iter().any(|dir| dir == "openspec"));
    }

    #[test]
    fn custom_profile_inserts_sync_before_archive() {
        let workflows = profile_workflows(
            Profile::Custom,
            Some(&["propose".to_owned(), "archive".to_owned()]),
        );
        assert_eq!(workflows, vec!["propose", "sync", "archive"]);
    }

    #[test]
    fn target_list_marks_linked_tools() {
        let tools: Vec<&Tool> = vec![
            catalog::tool("claude").unwrap(),
            catalog::tool("agents").unwrap(),
        ];
        assert_eq!(format_target_list(&tools), "agents\nclaude own-files\n");
    }
}
