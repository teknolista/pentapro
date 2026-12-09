//! Personal workset state: schema, validation and canonical serialization.
//!
//! State lives under `<global data dir>/worksets/worksets.yaml`. Nothing in
//! this module touches member folders.

use crate::compat::{
    diagnostic::ModelError,
    store::{KEBAB_ID_DESCRIPTION, KEBAB_ID_FIX, folder_style_name_problem, is_kebab_id},
    yaml::{self, Emitter},
};
use serde::Serialize;
use std::{
    collections::{BTreeMap, HashSet},
    path::{Path, PathBuf},
};

pub mod cli;
pub mod file_state;

pub const WORKSETS_DIR_NAME: &str = "worksets";
pub const WORKSETS_FILE_NAME: &str = "worksets.yaml";
pub const CODE_WORKSPACE_EXTENSION: &str = ".code-workspace";
pub const WORKSETS_SCHEMA_VERSION: i64 = 1;

pub fn worksets_dir(global_data_dir: &Path) -> PathBuf {
    global_data_dir.join(WORKSETS_DIR_NAME)
}

pub fn worksets_file_path(global_data_dir: &Path) -> PathBuf {
    worksets_dir(global_data_dir).join(WORKSETS_FILE_NAME)
}

/// The derived editor workspace file for one saved workset.
pub fn code_workspace_path(global_data_dir: &Path, name: &str) -> PathBuf {
    worksets_dir(global_data_dir).join(format!("{name}{CODE_WORKSPACE_EXTENSION}"))
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct WorksetMember {
    name: String,
    path: String,
}

impl WorksetMember {
    pub fn new(name: impl Into<String>, path: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            path: path.into(),
        }
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn path(&self) -> &str {
        &self.path
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Workset {
    tool: Option<String>,
    members: Vec<WorksetMember>,
}

impl Workset {
    pub fn new(tool: Option<String>, members: Vec<WorksetMember>) -> Self {
        Self { tool, members }
    }

    pub fn tool(&self) -> Option<&str> {
        self.tool.as_deref()
    }

    pub fn members(&self) -> &[WorksetMember] {
        &self.members
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WorksetsState {
    worksets: BTreeMap<String, Workset>,
}

impl WorksetsState {
    pub fn empty() -> Self {
        Self {
            worksets: BTreeMap::new(),
        }
    }

    pub fn get(&self, name: &str) -> Option<&Workset> {
        self.worksets.get(name)
    }

    #[allow(dead_code)]
    pub fn is_empty(&self) -> bool {
        self.worksets.is_empty()
    }

    pub fn insert(&mut self, name: String, workset: Workset) {
        self.worksets.insert(name, workset);
    }

    pub fn remove(&mut self, name: &str) -> Option<Workset> {
        self.worksets.remove(name)
    }

    pub fn worksets(&self) -> impl Iterator<Item = (&str, &Workset)> {
        self.worksets
            .iter()
            .map(|(name, workset)| (name.as_str(), workset))
    }

    pub fn to_canonical_yaml(&self) -> String {
        let mut emitter = Emitter::new();
        emitter.integer(0, "version", WORKSETS_SCHEMA_VERSION);
        if self.worksets.is_empty() {
            emitter.empty_mapping(0, "worksets");
        } else {
            emitter.key(0, "worksets");
            for (name, workset) in &self.worksets {
                emitter.key(2, name);
                if let Some(tool) = &workset.tool {
                    emitter.scalar(4, "tool", tool);
                }
                if workset.members.is_empty() {
                    emitter.empty_sequence(4, "members");
                } else {
                    emitter.key(4, "members");
                    for member in &workset.members {
                        emitter.sequence_item(6, "name", &member.name);
                        emitter.scalar(8, "path", &member.path);
                    }
                }
            }
        }
        emitter.finish()
    }
}

pub fn parse_worksets_state(
    source: &str,
    worksets_path: &Path,
) -> Result<WorksetsState, ModelError> {
    let schema = |error: yaml::SchemaError| invalid_worksets(worksets_path, error.message());
    let document = yaml::load_single_document(source)
        .map_err(|error| invalid_worksets(worksets_path, error.detail()))?;
    let root = yaml::mapping(document.root(), "worksets state").map_err(schema)?;
    yaml::only_keys(root, &["version", "worksets"], "worksets state").map_err(schema)?;

    let version = yaml::integer(yaml::required(root, "version").map_err(schema)?, "version")
        .map_err(schema)?;
    if version != WORKSETS_SCHEMA_VERSION {
        return Err(invalid_worksets(
            worksets_path,
            format!("'version' must be {WORKSETS_SCHEMA_VERSION}"),
        ));
    }

    let worksets = yaml::mapping(
        yaml::required(root, "worksets").map_err(schema)?,
        "worksets",
    )
    .map_err(schema)?;

    // Validate every entry shape before names and member lists, matching the
    // upstream schema pass, and keep document order for those later checks.
    let mut parsed: Vec<(String, Option<String>, Vec<WorksetMember>)> = Vec::new();
    for (key, value) in worksets {
        let Some(name) = key.as_str() else {
            return Err(invalid_worksets(
                worksets_path,
                "worksets contains a non-string key",
            ));
        };
        let label = format!("worksets.{name}");
        let entry = yaml::mapping(value, &label).map_err(schema)?;
        yaml::only_keys(entry, &["tool", "members"], &label).map_err(schema)?;

        let tool = yaml::optional_string(entry, "tool").map_err(schema)?;
        if tool.is_some_and(|tool| tool.is_empty()) {
            return Err(invalid_worksets(
                worksets_path,
                format!("{label}.tool must not be empty"),
            ));
        }

        let members_label = format!("{label}.members");
        let members_node = yaml::required(entry, "members").map_err(schema)?;
        let members = yaml::sequence(members_node, &members_label).map_err(schema)?;

        let mut parsed_members = Vec::new();
        for (index, node) in members.iter().enumerate() {
            let member_label = format!("{members_label}.{index}");
            let member = yaml::mapping(node, &member_label).map_err(schema)?;
            yaml::only_keys(member, &["name", "path"], &member_label).map_err(schema)?;
            let member_name = yaml::string(yaml::required(member, "name").map_err(schema)?, "name")
                .map_err(schema)?;
            let member_path = yaml::string(yaml::required(member, "path").map_err(schema)?, "path")
                .map_err(schema)?;
            parsed_members.push(WorksetMember {
                name: member_name.to_owned(),
                path: member_path.to_owned(),
            });
        }

        parsed.push((name.to_owned(), tool.map(str::to_owned), parsed_members));
    }

    let mut entries = BTreeMap::new();
    for (name, tool, members) in parsed {
        if !is_kebab_id(&name) {
            return Err(invalid_worksets(
                worksets_path,
                format!("workset name '{name}' {KEBAB_ID_DESCRIPTION}"),
            ));
        }
        if let Some(problem) = member_list_problem(&members) {
            return Err(invalid_worksets(
                worksets_path,
                format!("workset '{name}': {problem}"),
            ));
        }
        entries.insert(name, Workset { tool, members });
    }
    Ok(WorksetsState { worksets: entries })
}

pub fn validate_workset_name(name: &str) -> Result<(), ModelError> {
    if !is_kebab_id(name) {
        return Err(ModelError::new(
            "invalid_workset_name",
            "workset.name",
            format!("Workset name '{name}' {KEBAB_ID_DESCRIPTION}."),
            KEBAB_ID_FIX,
        ));
    }
    Ok(())
}

pub fn workset_exists(name: &str) -> ModelError {
    ModelError::new(
        "workset_exists",
        "workset.name",
        format!("Workset '{name}' already exists."),
        format!("Choose another name, or remove it first: openspec workset remove {name}"),
    )
}

pub fn workset_not_found(name: &str, state: &WorksetsState) -> ModelError {
    let saved: Vec<&str> = state.worksets().map(|(saved, _)| saved).collect();
    let fix = if saved.is_empty() {
        format!("Create it first: openspec workset create {name}")
    } else {
        format!(
            "Saved worksets: {}. See them with: openspec workset list",
            saved.join(", ")
        )
    };
    ModelError::new(
        "workset_not_found",
        "workset.name",
        format!("Workset '{name}' is not saved on this machine."),
        fix,
    )
}

/// Validate a member list; `None` when it is usable.
pub fn member_list_problem(members: &[WorksetMember]) -> Option<String> {
    if members.is_empty() {
        return Some("members must not be empty".to_owned());
    }

    let mut seen = HashSet::new();
    for member in members {
        if let Some(problem) = folder_style_name_problem(&member.name, "member name") {
            return Some(problem);
        }
        if !seen.insert(member.name.as_str()) {
            return Some(format!(
                "duplicate member name '{}' (use the name=path form to label members distinctly)",
                member.name
            ));
        }
        if !crate::platform::is_absolute_path(Path::new(&member.path)) {
            return Some(format!("member path '{}' must be absolute", member.path));
        }
    }
    None
}

fn invalid_worksets(worksets_path: &Path, detail: impl Into<String>) -> ModelError {
    ModelError::new(
        "invalid_workset_file",
        "workset.file",
        format!("Invalid worksets file: {}", detail.into()),
        format!("Repair or remove {}.", worksets_path.display()),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    const WORKSETS_PATH: &str = "/data/openspec/worksets/worksets.yaml";

    fn parse(source: &str) -> Result<WorksetsState, ModelError> {
        parse_worksets_state(source, Path::new(WORKSETS_PATH))
    }

    #[test]
    fn workset_paths_are_lexical_joins() {
        assert_eq!(
            worksets_file_path(Path::new("/data/openspec")),
            PathBuf::from("/data/openspec/worksets/worksets.yaml")
        );
        assert_eq!(
            worksets_dir(Path::new("relative/data")),
            PathBuf::from("relative/data/worksets")
        );
    }

    #[test]
    fn canonical_bytes_sort_worksets_and_keep_member_order() {
        let state = parse(
            "version: 1\nworksets:\n  zebra:\n    members:\n      - name: server\n        path: /srv/zebra\n  alpha:\n    tool: code\n    members:\n      - name: app\n        path: /srv/app\n      - name: lib\n        path: /srv/lib dir\n",
        )
        .expect("state");
        assert_eq!(state.worksets().count(), 2);
        let alpha = state.get("alpha").expect("alpha");
        assert_eq!(alpha.tool(), Some("code"));
        assert_eq!(
            alpha
                .members()
                .iter()
                .map(WorksetMember::name)
                .collect::<Vec<_>>(),
            ["app", "lib"]
        );
        assert_eq!(
            state.to_canonical_yaml(),
            "version: 1\nworksets:\n  alpha:\n    tool: code\n    members:\n      - name: app\n        path: /srv/app\n      - name: lib\n        path: /srv/lib dir\n  zebra:\n    members:\n      - name: server\n        path: /srv/zebra\n"
        );
    }

    #[test]
    fn empty_state_is_an_empty_mapping() {
        let state = parse("version: 1\nworksets: {}\n").expect("state");
        assert!(state.is_empty());
        assert_eq!(state.to_canonical_yaml(), "version: 1\nworksets: {}\n");
    }

    #[test]
    fn member_labels_and_paths_are_quoted_when_needed() {
        let state = parse(
            "version: 1\nworksets:\n  alpha:\n    members:\n      - name: \"*star\"\n        path: /srv/a\n      - name: \"a: b\"\n        path: /srv/b\n",
        )
        .expect("state");
        assert_eq!(
            state.to_canonical_yaml(),
            "version: 1\nworksets:\n  alpha:\n    members:\n      - name: \"*star\"\n        path: /srv/a\n      - name: \"a: b\"\n        path: /srv/b\n"
        );
    }

    #[test]
    fn rejects_invalid_documents() {
        let cases = [
            "version: 1\nworksets: {}\nextra: 1\n",
            "version: 1\nworksets:\n  alpha:\n    extra: 1\n    members:\n      - name: app\n        path: /srv/app\n",
            "version: 1\nworksets:\n  alpha:\n    members:\n      - name: app\n        path: /srv/app\n        extra: 1\n",
            "version: 2\nworksets: {}\n",
            "version: 1\nworksets: []\n",
            "version: 1\n",
            "version: 1\nworksets:\n  Alpha:\n    members:\n      - name: app\n        path: /srv/app\n",
            "version: 1\nworksets:\n  alpha:\n    tool: \"\"\n    members:\n      - name: app\n        path: /srv/app\n",
            "version: 1\nworksets:\n  alpha:\n    members: []\n",
            "version: 1\nworksets:\n  alpha:\n    members:\n      - name: app\n        path: relative/app\n",
            "version: 1\nworksets:\n  alpha:\n    members:\n      - name: app\n        path: /srv/app\n      - name: app\n        path: /srv/other\n",
            "version: 1\nworksets:\n  alpha:\n    members:\n      - name: \"\"\n        path: /srv/app\n",
            "version: 1\nworksets:\n  alpha:\n    members:\n      - name: .\n        path: /srv/app\n",
            "version: 1\nworksets:\n  alpha:\n    members:\n      - name: ..\n        path: /srv/app\n",
            "version: 1\nworksets:\n  alpha:\n    members:\n      - name: a/b\n        path: /srv/app\n",
            "version: 1\nworksets:\n  alpha:\n    members:\n      - name: app\n        path: /srv/app\n  alpha:\n    members:\n      - name: other\n        path: /srv/other\n",
        ];
        for source in cases {
            let error = parse(source).expect_err(source);
            assert_eq!(error.code, "invalid_workset_file", "source: {source}");
            assert_eq!(error.target, "workset.file", "source: {source}");
            assert!(
                error.fix.ends_with("worksets.yaml."),
                "source: {source}, fix: {}",
                error.fix
            );
        }
    }

    #[test]
    fn member_list_problem_matches_the_pinned_messages() {
        assert_eq!(
            member_list_problem(&[]).as_deref(),
            Some("members must not be empty")
        );
        let relative = [WorksetMember {
            name: "app".into(),
            path: "relative/app".into(),
        }];
        assert!(
            member_list_problem(&relative)
                .expect("relative")
                .contains("must be absolute")
        );
        let duplicate = [
            WorksetMember {
                name: "app".into(),
                path: "/srv/app".into(),
            },
            WorksetMember {
                name: "app".into(),
                path: "/srv/other".into(),
            },
        ];
        assert!(
            member_list_problem(&duplicate)
                .expect("duplicate")
                .contains("duplicate member name")
        );
        let dot = [WorksetMember {
            name: "..".into(),
            path: "/srv/app".into(),
        }];
        assert!(
            member_list_problem(&dot)
                .expect("dot")
                .contains("must not be '..'")
        );
        let separator = [WorksetMember {
            name: "a/b".into(),
            path: "/srv/app".into(),
        }];
        assert!(
            member_list_problem(&separator)
                .expect("separator")
                .contains("path separators")
        );
    }
}
