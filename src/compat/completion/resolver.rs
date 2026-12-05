//! Hidden `__complete` providers for the engine-native scripts.
//!
//! The resolver always reads the process cwd, never walks to a root and never
//! emits telemetry or the completion tip (I5-D-04). Output is plain TSV:
//! `<id>\t<description>`.

use crate::compat::env::{self, Env, Platform};
use std::{
    collections::BTreeSet,
    fs,
    path::{Path, PathBuf},
};

pub const DESCRIPTIONS: [(&str, &str); 4] = [
    ("changes", "active change"),
    ("specs", "specification"),
    ("schemas", "schema"),
    ("archived-changes", "archived change"),
];

pub fn complete(kind: &str) -> Option<Vec<String>> {
    let kind = kind.to_ascii_lowercase();
    let cwd = std::env::current_dir().ok()?;
    let values = match kind.as_str() {
        "changes" => active_change_ids(&cwd),
        "specs" => spec_ids(&cwd.join("openspec").join("specs")),
        "schemas" => schema_ids(&cwd),
        "archived-changes" => archived_change_ids(&cwd),
        _ => return None,
    };
    Some(values)
}

pub fn description(kind: &str) -> Option<&'static str> {
    DESCRIPTIONS
        .iter()
        .find(|(name, _)| *name == kind)
        .map(|(_, description)| *description)
}

fn immediate_directories(path: &Path, exclude_archive: bool) -> Vec<String> {
    let Ok(entries) = fs::read_dir(path) else {
        return Vec::new();
    };
    let mut values = Vec::new();
    for entry in entries.flatten() {
        let name = entry.file_name();
        let Some(name) = name.to_str() else {
            continue;
        };
        if name.starts_with('.') || (exclude_archive && name == "archive") {
            continue;
        }
        let Ok(file_type) = entry.file_type() else {
            continue;
        };
        if file_type.is_dir() {
            values.push(name.to_owned());
        }
    }
    values.sort();
    values
}

fn active_change_ids(root: &Path) -> Vec<String> {
    immediate_directories(&root.join("openspec").join("changes"), true)
}

fn archived_change_ids(root: &Path) -> Vec<String> {
    immediate_directories(
        &root.join("openspec").join("changes").join("archive"),
        false,
    )
}

fn spec_ids(specs: &Path) -> Vec<String> {
    let mut values = Vec::new();
    walk_specs(specs, specs, &mut values);
    values.sort();
    values
}

fn walk_specs(directory: &Path, root: &Path, values: &mut Vec<String>) {
    let Ok(entries) = fs::read_dir(directory) else {
        return;
    };
    for entry in entries.flatten() {
        let name = entry.file_name();
        let Some(name) = name.to_str() else {
            continue;
        };
        if name.starts_with('.') {
            continue;
        }
        let path = entry.path();
        let Ok(file_type) = entry.file_type() else {
            continue;
        };
        if file_type.is_dir() {
            walk_specs(&path, root, values);
        } else if name == "spec.md"
            && (file_type.is_file() || file_type.is_symlink())
            && fs::metadata(&path).is_ok_and(|metadata| metadata.is_file())
            && let Some(parent) = path.parent()
            && let Ok(relative) = parent.strip_prefix(root)
            && !relative.as_os_str().is_empty()
        {
            values.push(relative.to_string_lossy().replace('\\', "/"));
        }
    }
}

fn schema_ids(root: &Path) -> Vec<String> {
    let mut values = BTreeSet::new();
    values.insert("spec-driven".to_owned());

    let mut directories: Vec<PathBuf> = vec![root.join("openspec").join("schemas")];
    if let Some(global) = env::global_data_dir(&Env::capture(), Platform::host()) {
        directories.push(global.join("schemas"));
    }
    for directory in directories {
        let Ok(entries) = fs::read_dir(&directory) else {
            continue;
        };
        for entry in entries.flatten() {
            let name = entry.file_name();
            let Some(name) = name.to_str() else {
                continue;
            };
            if name.starts_with('.') {
                continue;
            }
            let path = entry.path();
            if fs::metadata(&path).is_ok_and(|metadata| metadata.is_dir())
                && fs::metadata(path.join("schema.yaml")).is_ok_and(|metadata| metadata.is_file())
            {
                values.insert(name.to_owned());
            }
        }
    }
    values.into_iter().collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{
        fs,
        path::PathBuf,
        sync::atomic::{AtomicUsize, Ordering},
    };

    static NEXT: AtomicUsize = AtomicUsize::new(0);

    struct Temp(PathBuf);

    impl Temp {
        fn new() -> Self {
            let path = std::env::temp_dir().join(format!(
                "pentapro-complete-{}-{}",
                std::process::id(),
                NEXT.fetch_add(1, Ordering::Relaxed)
            ));
            fs::create_dir_all(path.join("openspec/changes/archive")).unwrap();
            fs::create_dir_all(path.join("openspec/specs")).unwrap();
            Self(path)
        }
    }

    impl Drop for Temp {
        fn drop(&mut self) {
            fs::remove_dir_all(&self.0).ok();
        }
    }

    #[test]
    fn active_changes_exclude_archive_and_dot_dirs() {
        let t = Temp::new();
        for name in ["alpha", "beta", ".hidden"] {
            fs::create_dir(t.0.join("openspec/changes").join(name)).unwrap();
        }
        fs::create_dir(t.0.join("openspec/changes/archive/old")).unwrap();
        assert_eq!(active_change_ids(&t.0), ["alpha", "beta"]);
        assert_eq!(archived_change_ids(&t.0), ["old"]);
    }

    #[test]
    fn specs_nest_and_skip_dot_dirs() {
        let t = Temp::new();
        for id in ["alpha", "group/beta"] {
            let dir = t.0.join("openspec/specs").join(id);
            fs::create_dir_all(&dir).unwrap();
            fs::write(dir.join("spec.md"), "# x").unwrap();
        }
        fs::create_dir_all(t.0.join("openspec/specs/.hidden")).unwrap();
        fs::write(t.0.join("openspec/specs/.hidden/spec.md"), "# x").unwrap();
        assert_eq!(
            spec_ids(&t.0.join("openspec/specs")),
            ["alpha", "group/beta"]
        );
    }

    #[test]
    fn schema_list_merges_builtin_project_and_user() {
        let t = Temp::new();
        for (base, name) in [
            (t.0.join("openspec/schemas"), "project-schema"),
            (t.0.join("openspec/schemas"), "spec-driven"),
        ] {
            let dir = base.join(name);
            fs::create_dir_all(&dir).unwrap();
            fs::write(dir.join("schema.yaml"), "name: x").unwrap();
        }
        let values = schema_ids(&t.0);
        assert!(values.contains(&"spec-driven".to_owned()));
        assert!(values.contains(&"project-schema".to_owned()));
        assert_eq!(values, {
            let mut sorted = values.clone();
            sorted.sort();
            sorted
        });
    }
}
