//! The pinned 87-id supported-tools catalog (I5-TOOL-01/02).
//!
//! The data is captured from the pinned OpenSpec 2.2.0 checkout into
//! `assets/tool-catalog.json`; this module only exposes pure lookups.

use serde::Deserialize;
use std::sync::OnceLock;

const CATALOG_JSON: &str = include_str!("assets/tool-catalog.json");

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Catalog {
    pub commit: String,
    pub count: usize,
    pub aliases: std::collections::BTreeMap<String, String>,
    pub retired: Vec<RetiredTool>,
    pub skill_names: Vec<String>,
    pub skill_templates: Vec<SkillTemplate>,
    pub tools: Vec<Tool>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct RetiredTool {
    pub id: String,
    pub name: String,
    pub folder: String,
    pub reason: String,
    pub successor: String,
    #[serde(rename = "successorName")]
    pub successor_name: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SkillTemplate {
    pub dir_name: String,
    pub workflow_id: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Tool {
    pub value: String,
    pub name: String,
    pub success_label: String,
    pub skills_dir: Option<String>,
    #[serde(default)]
    pub legacy_skills_dirs: Vec<String>,
    pub global_skills_dir: Option<String>,
    #[serde(default)]
    pub detection_paths: Vec<String>,
    #[serde(default)]
    pub search_aliases: Vec<String>,
    pub setup_note: Option<String>,
    #[serde(default)]
    pub requires_ide_restart: bool,
    pub installer_id: String,
    #[serde(default)]
    pub installer_global_skills_dir_relative: Option<String>,
    pub universal: bool,
    pub project_skills_dir: String,
    pub linked: bool,
}

pub fn catalog() -> &'static Catalog {
    static CATALOG: OnceLock<Catalog> = OnceLock::new();
    CATALOG.get_or_init(|| {
        serde_json::from_str(CATALOG_JSON).expect("captured tool catalog must parse")
    })
}

pub fn tools() -> &'static [Tool] {
    &catalog().tools
}

pub fn tool(id: &str) -> Option<&'static Tool> {
    tools().iter().find(|tool| tool.value == id)
}

/// Public `--tools` alias resolution (`windsurf → devin`).
pub fn resolve_alias(id: &str) -> String {
    catalog()
        .aliases
        .get(id)
        .cloned()
        .unwrap_or_else(|| id.to_owned())
}

pub fn retired(id: &str) -> Option<&'static RetiredTool> {
    catalog().retired.iter().find(|tool| tool.id == id)
}

pub fn universal_tool() -> Option<&'static Tool> {
    tool("agents")
}

/// The pinned noninteractive error hint pointing at the universal target.
pub fn universal_fallback_hint(offered: &[String]) -> Option<String> {
    let universal = universal_tool()?;
    offered.contains(&universal.value).then(|| {
        format!(
            "Tool not listed? Use --tools {}: the vendor-neutral target that writes {}/skills/ for any assistant.",
            universal.value, universal.skills_dir.as_deref().unwrap_or(".agents")
        )
    })
}

/// The pinned retired-tool error line (`init --tools amazon-q`).
pub fn retired_error(tool: &RetiredTool) -> String {
    format!(
        "{} is no longer supported: {}. Set up {} instead: openspec init --tools {}",
        tool.name, tool.reason, tool.successor_name, tool.successor
    )
}

/// The 13 skill directory names (including the router `openspec`).
pub fn skill_names() -> &'static [String] {
    &catalog().skill_names
}

pub fn skill_templates() -> &'static [SkillTemplate] {
    &catalog().skill_templates
}

/// The skill directory a workflow installs, if the workflow is in the profile.
pub fn skill_dir_for_workflow(workflow: &str) -> Option<&'static str> {
    skill_templates()
        .iter()
        .find(|template| template.workflow_id == workflow)
        .map(|template| template.dir_name.as_str())
}

/// Public ids that install skills (`--tools all`), in catalog order.
pub fn skill_capable_ids() -> Vec<&'static str> {
    tools().iter().map(|tool| tool.value.as_str()).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn catalog_is_pinned_shape() {
        let catalog = catalog();
        assert_eq!(catalog.count, 87);
        assert_eq!(catalog.commit, "f1cd852f4edce22b8df9548a4df889172ca8ff25");
        assert_eq!(catalog.tools.len(), 87);
        assert_eq!(resolve_alias("windsurf"), "devin");
        assert_eq!(resolve_alias("claude"), "claude");
        assert!(retired("amazon-q").is_some());
        assert_eq!(
            universal_tool().map(|tool| tool.value.as_str()),
            Some("agents")
        );
        assert_eq!(skill_names().len(), 13);
        assert_eq!(tool("claude").unwrap().installer_id, "claude-code");
        assert_eq!(tool("agents").unwrap().installer_id, "universal");
        assert!(tool("agents").unwrap().universal);
        assert_eq!(
            tools().iter().filter(|tool| tool.linked).count(),
            54,
            "linked tool count from the pinned snapshot"
        );
    }

    #[test]
    fn retired_error_names_kiro() {
        let tool = retired("amazon-q").unwrap();
        let line = retired_error(tool);
        assert!(line.starts_with("Amazon Q Developer is no longer supported"));
        assert!(line.contains("openspec init --tools kiro"));
    }
}
