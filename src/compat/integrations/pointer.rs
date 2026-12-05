//! Config-only `store:` pointer repos (I5-INIT-03).
//!
//! A repo whose `openspec/` carries only a config with a `store:` pointer has
//! externalized planning: `init` may install integrations there, but must not
//! create a second local planning root. A subdirectory of such a repo refuses,
//! and a malformed pointer refuses before mutation.

use std::path::{Path, PathBuf};

use saphyr::{LoadableYamlNode, YamlOwned};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Pointer {
    Missing,
    Value(String),
    Malformed(&'static str),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Classification {
    pub has_planning_shape: bool,
    pub pointer: Pointer,
    pub config_path: Option<PathBuf>,
}

pub fn classify(project_root: &Path) -> Classification {
    let openspec = project_root.join("openspec");
    let has_planning_shape = is_planning_directory(&openspec.join("specs"))
        || is_planning_directory(&openspec.join("changes"));
    let config_path = resolve_config_path(project_root);
    let pointer = match &config_path {
        Some(path) => read_pointer(path),
        None => Pointer::Missing,
    };
    Classification {
        has_planning_shape,
        pointer,
        config_path,
    }
}

fn is_planning_directory(path: &Path) -> bool {
    path.is_dir() && !path.join(".openspec-store").join("store.yaml").exists()
}

fn resolve_config_path(project_root: &Path) -> Option<PathBuf> {
    let yaml = project_root.join("openspec").join("config.yaml");
    if yaml.exists() {
        return Some(yaml);
    }
    let yml = project_root.join("openspec").join("config.yml");
    yml.exists().then_some(yml)
}

fn read_pointer(path: &Path) -> Pointer {
    let Some(text) = super::read_regular_text(path) else {
        return Pointer::Missing;
    };
    let Ok(documents) = YamlOwned::load_from_str(&text) else {
        return Pointer::Malformed("unparseable");
    };
    let Some(document) = documents.first() else {
        return Pointer::Missing;
    };
    let Some(mapping) = document.as_mapping() else {
        return Pointer::Missing;
    };
    for (key, value) in mapping.iter() {
        if key.as_str() != Some("store") {
            continue;
        }
        return match value.as_str() {
            Some(store) => Pointer::Value(store.to_owned()),
            None => Pointer::Malformed("non_string"),
        };
    }
    Pointer::Missing
}

pub fn store_pointer_problem(reason: &'static str) -> &'static str {
    match reason {
        "unparseable" => "the config file could not be read as YAML",
        _ => "the store key must be a single store id string",
    }
}

/// The nearest ancestor (including the start) that holds an `openspec/`
/// directory, matching `findRepoPlanningRootSync`.
pub fn find_repo_planning_root(start: &Path) -> Option<PathBuf> {
    let mut current = if start.is_dir() {
        start.to_path_buf()
    } else {
        start.parent()?.to_path_buf()
    };
    current = normalize_path(&current);
    loop {
        if current.join("openspec").is_dir() {
            return Some(current);
        }
        match current.parent() {
            Some(parent) if parent != current => current = parent.to_path_buf(),
            _ => return None,
        }
    }
}

/// Lexical absolute normalization (does not require the path to exist).
pub fn normalize_path(path: &Path) -> PathBuf {
    if path.is_absolute() {
        path.to_path_buf()
    } else {
        std::env::current_dir()
            .map(|cwd| cwd.join(path))
            .unwrap_or_else(|_| path.to_path_buf())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    fn temp(name: &str) -> PathBuf {
        let root = std::env::temp_dir().join(format!("i5-pointer-{}-{name}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(root.join("openspec")).unwrap();
        root
    }

    #[test]
    fn pointer_values_and_malformed_forms() {
        let root = temp("value");
        fs::write(root.join("openspec/config.yaml"), "store: team-store\n").unwrap();
        assert_eq!(
            classify(&root).pointer,
            Pointer::Value("team-store".to_owned())
        );

        let root = temp("non-string");
        fs::write(root.join("openspec/config.yaml"), "store: 123\n").unwrap();
        assert_eq!(classify(&root).pointer, Pointer::Malformed("non_string"));

        let root = temp("unparseable");
        fs::write(root.join("openspec/config.yaml"), "store: [\n").unwrap();
        assert_eq!(classify(&root).pointer, Pointer::Malformed("unparseable"));

        let root = temp("missing");
        fs::write(root.join("openspec/config.yaml"), "schema: spec-driven\n").unwrap();
        assert_eq!(classify(&root).pointer, Pointer::Missing);
    }

    #[test]
    fn planning_shape_beats_a_pointer() {
        let root = temp("shape");
        fs::create_dir_all(root.join("openspec/specs")).unwrap();
        fs::write(root.join("openspec/config.yaml"), "store: team-store\n").unwrap();
        assert!(classify(&root).has_planning_shape);
    }

    #[test]
    fn nearest_ancestor_is_the_pointer_repo() {
        let root = temp("subdir");
        let sub = root.join("packages/app");
        fs::create_dir_all(&sub).unwrap();
        assert_eq!(find_repo_planning_root(&sub), Some(normalize_path(&root)));
    }
}
