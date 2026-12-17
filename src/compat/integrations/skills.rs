//! Profile workflows and the shared skill install (I5-INIT-11/12/14/21).
//!
//! Every tool's project skills live in `.agents/skills/`; linked tools get a
//! relative link (or a copy where links are unavailable) in their own folder.
//! Project sets install the router skill whenever the profile has any workflow
//! (I15-D-02 supersedes the I5-D-03 router omission).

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

/// The skill directories a project install writes, in workflow order plus the
/// router skill (`openspec`) whenever the profile has at least one workflow.
pub fn project_skill_dirs(workflows: &[String]) -> Vec<String> {
    if workflows.is_empty() {
        return Vec::new();
    }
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
    if let Some(router) = catalog::skill_dir_for_workflow(ROUTER_WORKFLOW)
        && !dirs.iter().any(|existing| existing == router)
    {
        dirs.push(router.to_owned());
    }
    dirs
}

fn expected_skill_files(skill: &str) -> BTreeSet<String> {
    assets::skill_files(skill)
        .iter()
        .map(|(relative, _)| (*relative).to_owned())
        .collect()
}

fn skill_dir_is_current_expected(dir: &Path, skill: &str, ops: &dyn Ops) -> bool {
    for (relative, bytes) in assets::skill_files(skill) {
        let target = dir.join(relative);
        if !ops.exists(&target) || ops.is_dir(&target) || ops.link_target(&target).is_some() {
            return false;
        }
        let expected =
            assets::normalize_generated_file(std::str::from_utf8(bytes).unwrap_or_default());
        match ops.read(&target) {
            Ok(content) if assets::normalize_generated_file(&content) == expected => {}
            _ => return false,
        }
    }
    true
}

fn prune_unexpected_skill_entries(
    ops: &mut dyn Ops,
    current: &Path,
    prefix: &str,
    expected: &BTreeSet<String>,
) -> std::io::Result<()> {
    for name in ops.list_dir(current) {
        let full = current.join(&name);
        let relative = if prefix.is_empty() {
            name.clone()
        } else {
            format!("{prefix}/{name}")
        };
        if ops.link_target(&full).is_some() {
            if !expected.contains(&relative) {
                ops.remove_file(&full, "openspec")?;
            }
            continue;
        }
        if ops.is_dir(&full) {
            let nested_prefix = format!("{relative}/");
            if expected.iter().any(|path| path.starts_with(&nested_prefix)) {
                prune_unexpected_skill_entries(ops, &full, &relative, expected)?;
                if ops.list_dir(&full).is_empty() {
                    ops.remove_dir(&full, "openspec")?;
                }
            } else {
                ops.remove_dir(&full, "openspec")?;
            }
        } else if !expected.contains(&relative) {
            ops.remove_file(&full, "openspec")?;
        }
    }
    Ok(())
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

fn former_own_skills_root(project: &Path, tool: &Tool) -> Option<PathBuf> {
    let skills_dir = tool.skills_dir.as_deref()?;
    if skills_dir == ".agents" {
        return None;
    }
    Some(project.join(skills_dir).join("skills"))
}

fn tool_legacy_skills_roots(project: &Path, tool: &Tool) -> Vec<PathBuf> {
    tool.legacy_skills_dirs
        .iter()
        .map(|root| project.join(root).join("skills"))
        .collect()
}

pub(crate) fn add_cleanup_root(project: &Path, root: PathBuf, roots: &mut Vec<PathBuf>) {
    if super::assert_path_within(project, &root).is_err() {
        return;
    }
    if !super::reaches_without_link_path(project, &root) {
        return;
    }
    if !roots.iter().any(|existing| existing == &root) {
        roots.push(root);
    }
}

fn add_legacy_cleanup_root(project: &Path, shared: &Path, root: PathBuf, roots: &mut Vec<PathBuf>) {
    if root == shared {
        return;
    }
    if super::assert_path_within(project, &root).is_err() {
        return;
    }
    if !super::reaches_without_link_path(project, &root) {
        return;
    }
    if let (Ok(root_real), Ok(shared_real)) =
        (std::fs::canonicalize(&root), std::fs::canonicalize(shared))
        && root_real == shared_real
    {
        return;
    }
    if !roots.iter().any(|existing| existing == &root) {
        roots.push(root);
    }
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
    if !ops.exists(&link) {
        return LinkSpot::Missing;
    }
    if !ops.is_dir(&link) {
        return LinkSpot::User;
    }
    let mut all_current = true;
    for (relative, bytes) in assets::skill_files(skill) {
        let segments: Vec<&str> = relative.split('/').collect();
        let mut parent = link.clone();
        for segment in &segments[..segments.len().saturating_sub(1)] {
            parent.push(segment);
            if ops.link_target(&parent).is_some() || (ops.exists(&parent) && !ops.is_dir(&parent)) {
                return LinkSpot::User;
            }
        }
        let file = link.join(relative);
        if ops.link_target(&file).is_some() || ops.is_dir(&file) {
            return LinkSpot::User;
        }
        if !ops.exists(&file) {
            all_current = false;
            continue;
        }
        let Ok(content) = ops.read(&file) else {
            return LinkSpot::User;
        };
        let expected =
            assets::normalize_generated_file(std::str::from_utf8(bytes).unwrap_or_default());
        if assets::normalize_generated_file(&content) == expected {
            continue;
        }
        all_current = false;
        if !is_released_generated(&content) {
            return LinkSpot::User;
        }
    }
    if all_current {
        LinkSpot::Copy
    } else {
        LinkSpot::Released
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
    super::assert_path_within(project, &shared)
        .map_err(|message| IntegrationError::new("skill_install_failed", message))?;

    // Pinned `installSharedSkills` validates each tool's link/former skill
    // folders before any write or removal, collecting per-tool failures.
    let mut failed_tools: Vec<String> = Vec::new();
    for tool in tools {
        if tool.skills_dir.is_none() || tool.global_skills_dir.is_some() {
            continue;
        }
        let mut failure: Option<String> = None;
        if tool.linked {
            let target = project.join(&tool.project_skills_dir);
            if let Err(message) = super::assert_path_within(project, &target) {
                failure = Some(message);
            }
        }
        if failure.is_none()
            && let Some(skills_dir) = &tool.skills_dir
            && skills_dir != ".agents"
        {
            let former = project.join(skills_dir).join("skills");
            if super::assert_path_within(project, &former).is_err() {
                // Pinned asserts former skill folders inside its legacy-handling
                // try/catch: an escaping folder only skips that legacy handling
                // and never fails the tool's shared install.
                continue;
            }
        }
        if let Some(error) = failure {
            if let Some(existing) = result
                .failures
                .iter_mut()
                .find(|entry| entry.tool == tool.value)
            {
                existing.error = error;
            } else {
                result.failures.push(ToolFailure {
                    tool: tool.value.clone(),
                    error,
                });
            }
            if !failed_tools.iter().any(|id| id == &tool.value) {
                failed_tools.push(tool.value.clone());
            }
        }
    }

    // Pinned `installSharedSkills` adds each tool's former-own folder to its
    // legacy cleanup set for every workflow set; legacy `skillsDirs` roots are
    // included only when the profile installs no skills.
    let mut legacy_roots: Vec<PathBuf> = Vec::new();
    for tool in tools {
        if tool.skills_dir.is_none() || tool.global_skills_dir.is_some() {
            continue;
        }
        if failed_tools.iter().any(|id| id == &tool.value) {
            continue;
        }
        let target = tool.linked.then(|| project.join(&tool.project_skills_dir));
        let mut old_folders: Vec<PathBuf> = Vec::new();
        if let Some(former) = former_own_skills_root(project, tool) {
            old_folders.push(former);
        }
        if skill_dirs.is_empty() {
            old_folders.extend(tool_legacy_skills_roots(project, tool));
        }
        for old in old_folders {
            if target.as_ref().is_some_and(|target| target == &old) || old == shared {
                continue;
            }
            add_legacy_cleanup_root(project, &shared, old, &mut legacy_roots);
        }
    }

    if skill_dirs.is_empty() {
        // A profile with no workflows installs nothing (and gets no router).
        // Remove OpenSpec skill folders from the shared target, linked tool
        // targets, former-own folders and pinned legacy roots, never other
        // files inside those roots, then prune empty roots.
        let mut roots: Vec<PathBuf> = Vec::new();
        add_cleanup_root(project, shared.clone(), &mut roots);
        for tool in tools {
            if tool.skills_dir.is_none() || tool.global_skills_dir.is_some() {
                continue;
            }
            if failed_tools.iter().any(|id| id == &tool.value) {
                continue;
            }
            if tool.linked {
                add_cleanup_root(project, project.join(&tool.project_skills_dir), &mut roots);
            }
        }
        for root in roots.iter().chain(legacy_roots.iter()) {
            for name in catalog::skill_names() {
                let spot = root.join(name);
                if ops.exists(&spot) || ops.link_target(&spot).is_some() {
                    ops.remove_skill(&spot, "openspec").map_err(|error| {
                        IntegrationError::io("skill_remove_failed", &spot, &error)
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
        for root in roots.iter().chain(legacy_roots.iter()) {
            ops.prune_empty_dir(root);
        }
        return Ok(result);
    }

    for skill in &skill_dirs {
        let skill_dir = shared.join(skill);
        if ops.link_target(&skill_dir).is_some() {
            return Err(IntegrationError::new(
                "skill_write_failed",
                format!(
                    "Refusing to refresh a symlinked managed skill folder: {}",
                    skill_dir.display()
                ),
            ));
        }
        let needs_refresh = !skill_dir_is_current_expected(&skill_dir, skill, ops);
        if needs_refresh {
            let expected = expected_skill_files(skill);
            prune_unexpected_skill_entries(ops, &skill_dir, "", &expected)
                .map_err(|error| IntegrationError::io("skill_write_failed", &skill_dir, &error))?;
        }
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
        if skill_dirs.iter().any(|skill| skill == name) {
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
        if !tool.linked || failed_tools.iter().any(|id| id == &tool.value) {
            continue;
        }
        for skill in &skill_dirs {
            let link = link_skill_dir(project, tool, skill);
            let target = shared_skill_dir(project, skill);
            match link_spot(project, tool, skill, ops) {
                LinkSpot::Link | LinkSpot::Copy => {}
                LinkSpot::Missing | LinkSpot::Released => {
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
        let own_root = project.join(&tool.project_skills_dir);
        for name in ops.list_dir(&own_root) {
            if catalog::skill_names().iter().any(|skill| skill == &name)
                && !skill_dirs.iter().any(|skill| skill == &name)
            {
                let dir = own_root.join(&name);
                match ops.remove_skill(&dir, &tool.value) {
                    Ok(()) => result.removed += 1,
                    Err(error) => result.failures.push(ToolFailure {
                        tool: tool.value.clone(),
                        error: format!("could not remove {}: {error}", dir.display()),
                    }),
                }
            }
        }
    }

    // Former-own legacy folders clean only OpenSpec skill folders for normal
    // project installs too, preserving user files and selected symlinks.
    for root in &legacy_roots {
        for name in catalog::skill_names() {
            let spot = root.join(name);
            if !(ops.exists(&spot) || ops.link_target(&spot).is_some()) {
                continue;
            }
            if skill_dirs.iter().any(|skill| skill == name) && ops.link_target(&spot).is_some() {
                continue;
            }
            ops.remove_skill(&spot, "openspec")
                .map_err(|error| IntegrationError::io("skill_remove_failed", &spot, &error))?;
        }
    }

    let marker = target_list_path(project);
    let list = format_target_list(tools);
    if ops.read(&marker).ok().as_deref() != Some(list.as_str()) {
        ops.write_file(&marker, &list, "openspec")
            .map_err(|error| IntegrationError::io("target_list_write_failed", &marker, &error))?;
    }

    let mut prune_roots: Vec<PathBuf> = Vec::new();
    add_cleanup_root(project, shared.clone(), &mut prune_roots);
    for tool in tools {
        if !tool.linked || failed_tools.iter().any(|id| id == &tool.value) {
            continue;
        }
        add_cleanup_root(
            project,
            project.join(&tool.project_skills_dir),
            &mut prune_roots,
        );
    }
    for root in legacy_roots {
        if !prune_roots.iter().any(|existing| existing == &root) {
            prune_roots.push(root);
        }
    }
    for root in &prune_roots {
        ops.prune_empty_dir(root);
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
        for dir in &dirs {
            if !ops.is_dir(dir) {
                continue;
            }
            for (relative, bytes) in assets::skill_files(&skill) {
                let expected = assets::normalize_generated_file(
                    std::str::from_utf8(bytes).unwrap_or_default(),
                );
                let file = dir.join(&skill).join(relative);
                if !ops.exists(&file) {
                    return true;
                }
                let Ok(content) = ops.read(&file) else {
                    return true;
                };
                if assets::normalize_generated_file(&content) != expected {
                    return true;
                }
            }
        }
    }
    false
}

/// Installed workflow ids across available tools, including former own and
/// pinned legacy skill roots plus current/former command files (profile
/// migration scan parity).
pub fn scan_installed_workflows_for_migration(
    project: &Path,
    tools: &[&Tool],
    ops: &dyn Ops,
) -> Vec<String> {
    let mut installed = Vec::new();
    for workflow in ALL_WORKFLOWS {
        let workflow: &str = workflow;
        let dir = catalog::skill_dir_for_workflow(workflow).unwrap_or_default();
        let present = tools.iter().any(|tool| {
            if tool.skills_dir.is_none() && tool.global_skills_dir.is_none() {
                return false;
            }
            let mut dirs: Vec<PathBuf> = Vec::new();
            if tool.global_skills_dir.is_none() {
                if super::detect::is_tool_listed(project, &tool.value, ops) {
                    dirs.push(shared_skills_dir(project));
                }
                if let Some(former) = former_own_skills_root(project, tool)
                    && !dirs.contains(&former)
                {
                    dirs.push(former);
                }
                for legacy in tool_legacy_skills_roots(project, tool) {
                    if !dirs.contains(&legacy) {
                        dirs.push(legacy);
                    }
                }
            }
            if dirs
                .iter()
                .any(|base| ops.exists(&base.join(dir).join("SKILL.md")))
            {
                return true;
            }
            if !super::adapters::is_adapter_backed(&tool.value) {
                return false;
            }
            super::adapters::command_paths_including_former_roots(&tool.value)
                .into_iter()
                .any(|(candidate_workflow, path)| {
                    candidate_workflow == workflow
                        && ops
                            .exists(&project.join(path.replace('/', std::path::MAIN_SEPARATOR_STR)))
                })
        });
        if present {
            installed.push(workflow.to_owned());
        }
    }
    installed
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
    fn core_project_set_has_seven_skills_with_router() {
        let workflows = profile_workflows(Profile::Core, None);
        assert_eq!(
            workflows,
            vec!["propose", "explore", "apply", "update", "sync", "archive"]
        );
        let dirs = project_skill_dirs(&workflows);
        assert_eq!(dirs.len(), 7);
        assert_eq!(dirs.last().map(String::as_str), Some("openspec"));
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
