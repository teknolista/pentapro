//! `store bind` and `store unbind` (I14-R11).
//!
//! Binds and removes only the project-local binding file; never creates,
//! moves, clones or deletes a store checkout.

use super::binding::{
    StoreCheckoutBinding, StoreCheckoutBindingRead, find_nested_git_checkout, get_local_state_dir,
    get_store_checkout_binding_path, read_store_checkout_binding, remove_store_checkout_binding,
    write_store_checkout_binding,
};
use crate::compat::{root, yaml};
use serde::Serialize;
use std::{
    fs, io,
    path::{Path, PathBuf},
};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BindError {
    pub code: &'static str,
    pub message: String,
    pub fix: Option<String>,
    pub recovery: Option<&'static str>,
}

impl BindError {
    fn new(code: &'static str, message: impl Into<String>, fix: Option<String>) -> Self {
        Self {
            code,
            message: message.into(),
            fix,
            recovery: None,
        }
    }

    fn from_root(error: root::RootError) -> Self {
        Self {
            code: error.code,
            message: error.message,
            fix: (!error.fix.is_empty()).then_some(error.fix),
            recovery: root::recovery_for_code(error.code),
        }
    }

    pub fn diagnostic(&self) -> crate::compat::diagnostic::StatusEntry {
        crate::compat::diagnostic::StatusEntry::error(
            self.code,
            self.message.clone(),
            Some("store.checkout".to_owned()),
            self.fix.clone(),
            self.recovery,
        )
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BindResult {
    pub store: String,
    pub project: String,
    pub path: String,
    pub binding: String,
    pub changed: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UnbindResult {
    pub project: String,
    pub path: Option<String>,
    pub removed: bool,
}

fn canonical_string(path: &Path) -> String {
    fs::canonicalize(path)
        .unwrap_or_else(|_| root::resolve_lexical(path))
        .to_string_lossy()
        .into_owned()
}

fn nested_git_error(nested: &Path, project: &Path) -> BindError {
    BindError {
        code: "store_checkout_project_mismatch",
        message: format!(
            "{} is a separate Git checkout inside {} and has no openspec/config.yaml of its own. The store checkout bound to {} belongs to that directory, not this one.",
            nested.display(),
            project.display(),
            project.display()
        ),
        fix: Some(
            "Bring openspec/config.yaml into this checkout (for example by updating its branch), then rerun."
                .to_owned(),
        ),
        recovery: Some("user"),
    }
}

fn ensure_not_nested(cwd: &Path, project: &Path) -> Result<(), BindError> {
    if let Some(nested) = find_nested_git_checkout(cwd, project) {
        return Err(nested_git_error(&nested, project));
    }
    Ok(())
}

fn find_project(cwd: &Path) -> Result<PathBuf, BindError> {
    root::find_qualifying_root(cwd).ok_or_else(|| {
        BindError::new(
            "store_bind_no_project",
            "No project that declares a store was found from the current directory.",
            Some(
                "Run this from inside a project whose openspec/config.yaml declares a store."
                    .to_owned(),
            ),
        )
    })
}

fn is_regular_or_dir(metadata: &fs::Metadata) -> bool {
    metadata.file_type().is_file() || metadata.file_type().is_dir()
}

fn unsafe_managed_error(path: &Path) -> BindError {
    BindError::new(
        "store_bind_unsafe_path",
        format!(
            "The project's local state path is not a real directory or regular file: {}.",
            path.display()
        ),
        Some("Inspect it and remove the symlink or file yourself before binding again.".to_owned()),
    )
}

/// Refuses a symlinked or special non-regular managed `.local` directory or
/// binding file. A plain-file `.local` is left to the raw write path.
fn check_managed_paths(project: &Path) -> Result<(), BindError> {
    let local = get_local_state_dir(project);
    match fs::symlink_metadata(&local) {
        Ok(metadata) => {
            if metadata.file_type().is_symlink() || !is_regular_or_dir(&metadata) {
                return Err(unsafe_managed_error(&local));
            }
        }
        Err(error)
            if error.kind() == io::ErrorKind::NotFound
                || error.kind() == io::ErrorKind::NotADirectory
                || error.raw_os_error() == Some(20) => {}
        Err(error) => {
            return Err(BindError::new(
                "store_error",
                format!("Could not inspect {}: {error}", local.display()),
                None,
            ));
        }
    }
    let binding = get_store_checkout_binding_path(project);
    if let Ok(metadata) = fs::symlink_metadata(&binding)
        && (metadata.file_type().is_symlink() || !metadata.file_type().is_file())
    {
        return Err(unsafe_managed_error(&binding));
    }
    Ok(())
}

fn qualified_mapping(root_path: &Path) -> crate::compat::root::PointerRootFacts {
    root::pointer_root_facts(root_path)
}

pub fn bind_store_checkout(
    cwd: &Path,
    target_path: &str,
    context: &root::Context,
) -> Result<BindResult, BindError> {
    let project = find_project(cwd)?;
    let facts = qualified_mapping(&project);
    if facts.has_planning_shape {
        return Err(BindError::new(
            "store_bind_not_a_pointer_project",
            format!(
                "{} is itself an OpenSpec root, so it has no store checkout to bind.",
                project.display()
            ),
            Some("Run this from a project whose openspec/config.yaml declares a store.".to_owned()),
        ));
    }
    let config_path = facts
        .pointer
        .file_path
        .clone()
        .unwrap_or_else(|| project.join("openspec").join("config.yaml"));
    let Some(store_id) = facts
        .pointer
        .value
        .clone()
        .filter(|_| facts.pointer.checkout == Some(root::StoreCheckout::Dedicated))
    else {
        return Err(BindError::new(
            "store_bind_not_dedicated",
            format!(
                "{} does not declare a store with checkout: dedicated, so there is nothing to bind.",
                config_path.display()
            ),
            Some(format!(
                "Declare the store as a map with \"checkout: dedicated\" in {}, or keep using the registered checkout.",
                config_path.display()
            )),
        ));
    };
    ensure_not_nested(cwd, &project)?;
    let lexical_target = root::resolve_lexical(&cwd.join(target_path));
    let target = match root::check_store_checkout(&store_id, &lexical_target) {
        Ok(root) => root,
        Err(problem) => {
            return Err(BindError::new(
                "store_bind_not_a_checkout",
                problem,
                Some(format!(
                    "Bind an existing checkout of the {store_id} repository."
                )),
            ));
        }
    };
    let registered =
        root::read_registered_checkout(&store_id, context).map_err(BindError::from_root)?;
    if let Some((registered_path, _)) = registered
        && registered_path == target
    {
        return Err(BindError::new(
            "store_bind_registered_checkout",
            format!(
                "{} is the registered (shared) checkout of '{store_id}'. A project with checkout: dedicated cannot bind it.",
                target.display()
            ),
            Some(
                "Create a new, separate checkout based on it and bind that. If you cannot, stop and tell the user."
                    .to_owned(),
            ),
        ));
    }
    check_managed_paths(&project)?;
    let wanted = StoreCheckoutBinding {
        store: store_id.clone(),
        path: canonical_string(&target),
        project: canonical_string(&project),
    };
    let mut existing = read_store_checkout_binding(&project);
    if matches!(existing, StoreCheckoutBindingRead::None { .. }) {
        let local = get_local_state_dir(&project);
        if fs::symlink_metadata(&local).is_ok_and(|metadata| metadata.file_type().is_file()) {
            // A plain-file `.local` follows the raw write path: the OS error is
            // surfaced as store_error while the original file is preserved.
            let error = fs::create_dir_all(&local).expect_err("plain file blocks local state");
            return Err(BindError::new("store_error", error.to_string(), None));
        }
        match write_store_checkout_binding(&project, &wanted) {
            Ok(binding) => {
                return Ok(BindResult {
                    store: wanted.store,
                    project: wanted.project,
                    path: wanted.path,
                    binding: binding.display().to_string(),
                    changed: true,
                });
            }
            Err(error) if error.kind() == io::ErrorKind::AlreadyExists => {
                existing = read_store_checkout_binding(&project);
            }
            Err(error) => {
                return Err(BindError::new("store_error", error.to_string(), None));
            }
        }
    }
    match existing {
        StoreCheckoutBindingRead::Ok { file_path, binding }
            if binding.path == wanted.path
                && binding.project == wanted.project
                && binding.store == wanted.store =>
        {
            Ok(BindResult {
                store: wanted.store,
                project: wanted.project,
                path: wanted.path,
                binding: file_path.display().to_string(),
                changed: false,
            })
        }
        StoreCheckoutBindingRead::Ok { binding, file_path } => Err(BindError::new(
            "store_bind_already_bound",
            format!(
                "This directory already has a store checkout binding ({}).",
                binding.path
            ),
            Some(
                "Stop and tell the user. To switch checkouts on purpose, run openspec store unbind first."
                    .to_owned(),
            ),
        )
        .with_binding_path(file_path)),
        StoreCheckoutBindingRead::Unreadable { file_path, .. } => Err(BindError::new(
            "store_bind_already_bound",
            format!(
                "This directory already has a store checkout binding ({}).",
                file_path.display()
            ),
            Some(
                "Stop and tell the user. To switch checkouts on purpose, run openspec store unbind first."
                    .to_owned(),
            ),
        )),
        StoreCheckoutBindingRead::None { .. } => Err(BindError::new(
            "store_error",
            "Could not write the store checkout binding.",
            None,
        )),
    }
}

impl BindError {
    fn with_binding_path(self, _path: PathBuf) -> Self {
        self
    }
}

pub fn unbind_store_checkout(cwd: &Path) -> Result<UnbindResult, BindError> {
    let project = find_project(cwd)?;
    ensure_not_nested(cwd, &project)?;
    check_managed_paths(&project)?;
    let existing = read_store_checkout_binding(&project);
    let removed = remove_store_checkout_binding(&project)
        .map_err(|error| BindError::new("store_error", error.to_string(), None))?;
    let path = match existing {
        StoreCheckoutBindingRead::Ok { binding, .. } => Some(binding.path),
        _ => None,
    };
    Ok(UnbindResult {
        project: canonical_string(&project),
        path,
        removed,
    })
}

#[derive(Serialize)]
pub struct BindSuccess<'a> {
    pub store: &'a str,
    pub project: &'a str,
    pub path: &'a str,
    pub binding: &'a str,
    pub changed: bool,
    pub status: Vec<serde_json::Value>,
}

#[derive(Serialize)]
pub struct UnbindSuccess<'a> {
    pub project: &'a str,
    pub path: Option<&'a str>,
    pub removed: bool,
    pub status: Vec<serde_json::Value>,
}

// Keep the YAML helper referenced for binding file diagnostics.
#[allow(dead_code)]
fn _quote(value: &str) -> String {
    yaml::quote_scalar(value).into_owned()
}
