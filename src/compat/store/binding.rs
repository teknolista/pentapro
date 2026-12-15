//! Dedicated store checkout bindings and nested Git-checkout detection.
//!
//! The binding is project-local state under `openspec/.local/`, which ignores
//! itself. Only `store bind` and `store unbind` write or remove it.

use crate::compat::yaml;
use std::{
    fs::{self, OpenOptions},
    io::{self, Write},
    path::{Path, PathBuf},
};

const LOCAL_STATE_DIR_NAME: &str = ".local";
const BINDING_FILE_NAME: &str = "store-checkout.yaml";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StoreCheckoutBinding {
    pub store: String,
    pub path: String,
    pub project: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StoreCheckoutBindingRead {
    None {
        file_path: PathBuf,
    },
    Unreadable {
        file_path: PathBuf,
        problem: String,
    },
    Ok {
        file_path: PathBuf,
        binding: StoreCheckoutBinding,
    },
}

pub fn get_local_state_dir(project_root: &Path) -> PathBuf {
    project_root.join("openspec").join(LOCAL_STATE_DIR_NAME)
}

pub fn get_store_checkout_binding_path(project_root: &Path) -> PathBuf {
    get_local_state_dir(project_root).join(BINDING_FILE_NAME)
}

fn is_missing(error: &io::Error) -> bool {
    error.kind() == io::ErrorKind::NotFound
        || error.kind() == io::ErrorKind::NotADirectory
        || error.raw_os_error() == Some(20)
}

pub fn read_store_checkout_binding(project_root: &Path) -> StoreCheckoutBindingRead {
    let file_path = get_store_checkout_binding_path(project_root);
    let metadata = match fs::symlink_metadata(&file_path) {
        Ok(metadata) => metadata,
        Err(error) if is_missing(&error) => {
            return StoreCheckoutBindingRead::None { file_path };
        }
        Err(error) => {
            return StoreCheckoutBindingRead::Unreadable {
                file_path,
                problem: error.to_string(),
            };
        }
    };
    if !metadata.file_type().is_file() {
        return StoreCheckoutBindingRead::Unreadable {
            file_path,
            problem: "it is not a regular file".to_owned(),
        };
    }
    let content = match fs::read_to_string(&file_path) {
        Ok(content) => content,
        Err(error) => {
            return StoreCheckoutBindingRead::Unreadable {
                file_path,
                problem: error.to_string(),
            };
        }
    };
    let document = match yaml::load_optional_document(&content) {
        Ok(Some(document)) => document,
        Ok(None) => {
            return StoreCheckoutBindingRead::Unreadable {
                file_path,
                problem: "it needs store, path, and project".to_owned(),
            };
        }
        Err(error) => {
            return StoreCheckoutBindingRead::Unreadable {
                file_path,
                problem: error
                    .detail()
                    .lines()
                    .next()
                    .unwrap_or(error.detail())
                    .to_owned(),
            };
        }
    };
    let Some(mapping) = yaml::mapping_node(document.root()) else {
        return StoreCheckoutBindingRead::Unreadable {
            file_path,
            problem: "it needs store, path, and project".to_owned(),
        };
    };
    let field = |key: &str| {
        yaml::get(mapping, key)
            .and_then(yaml::scalar_str)
            .filter(|value| !value.is_empty())
            .map(str::to_owned)
    };
    let (Some(store), Some(path), Some(project)) =
        (field("store"), field("path"), field("project"))
    else {
        return StoreCheckoutBindingRead::Unreadable {
            file_path,
            problem: "it needs store, path, and project".to_owned(),
        };
    };
    StoreCheckoutBindingRead::Ok {
        file_path,
        binding: StoreCheckoutBinding {
            store,
            path,
            project,
        },
    }
}

pub fn write_store_checkout_binding(
    project_root: &Path,
    binding: &StoreCheckoutBinding,
) -> io::Result<PathBuf> {
    let dir = get_local_state_dir(project_root);
    fs::create_dir_all(&dir)?;
    let gitignore = dir.join(".gitignore");
    match OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&gitignore)
    {
        Ok(mut file) => file.write_all(b"*\n")?,
        Err(error) if error.kind() == io::ErrorKind::AlreadyExists => {}
        Err(error) => return Err(error),
    }
    let file_path = get_store_checkout_binding_path(project_root);
    let mut content = String::new();
    content.push_str("version: 1\n");
    content.push_str(&format!("store: {}\n", yaml::quote_scalar(&binding.store)));
    content.push_str(&format!("path: {}\n", yaml::quote_scalar(&binding.path)));
    content.push_str(&format!(
        "project: {}\n",
        yaml::quote_scalar(&binding.project)
    ));
    let mut file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&file_path)?;
    file.write_all(content.as_bytes())?;
    Ok(file_path)
}

pub fn remove_store_checkout_binding(project_root: &Path) -> io::Result<bool> {
    let path = get_store_checkout_binding_path(project_root);
    match fs::remove_file(&path) {
        Ok(()) => Ok(true),
        Err(error) if is_missing(&error) => Ok(false),
        Err(error) => Err(error),
    }
}

/// A `.git` entry strictly below the project root on the way up from
/// `start_dir` means the command ran in a separate checkout (worktree, clone
/// or submodule) that has no openspec/ of its own.
pub fn find_nested_git_checkout(start_dir: &Path, project_root: &Path) -> Option<PathBuf> {
    let mut current = fs::canonicalize(start_dir)
        .unwrap_or_else(|_| crate::compat::root::resolve_lexical(start_dir));
    let root = fs::canonicalize(project_root)
        .unwrap_or_else(|_| crate::compat::root::resolve_lexical(project_root));
    while current != root {
        if fs::symlink_metadata(current.join(".git")).is_ok() {
            return Some(current);
        }
        let parent = current.parent()?;
        if parent == current {
            return None;
        }
        current = parent.to_path_buf();
    }
    None
}
