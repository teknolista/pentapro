//! Read-only inspection of a store root for `store doctor` and root health.
//!
//! Nothing here writes, repairs, clones, fetches or pushes. Every Git fact is a
//! bounded local probe; an unavailable answer is `null`, never `false`.

use super::{
    MetadataReadError, StoreBackend, StoreRegistry, read_optional_store_metadata,
    read_store_registry, store_metadata_path,
};
use crate::compat::{
    diagnostic::{Diagnostic, ModelError, node_style_io_message},
    git,
};
use serde::Serialize;
use std::{
    fs, io,
    path::{Path, PathBuf},
};

pub const OPENSPEC_DIR: &str = "openspec";
pub const CONFIG_YAML: &str = "openspec/config.yaml";
pub const CONFIG_YML: &str = "openspec/config.yml";
pub const SPECS_DIR: &str = "openspec/specs";
pub const CHANGES_DIR: &str = "openspec/changes";
pub const ARCHIVE_DIR: &str = "openspec/changes/archive";
pub const ANCHORED_DIRS: [&str; 2] = [SPECS_DIR, ARCHIVE_DIR];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum PathKind {
    Missing,
    Directory,
    File,
    Other,
}

fn path_kind(path: &Path) -> PathKind {
    match fs::metadata(path) {
        Ok(metadata) if metadata.is_dir() => PathKind::Directory,
        Ok(metadata) if metadata.is_file() => PathKind::File,
        Ok(_) => PathKind::Other,
        Err(error) if error.kind() == io::ErrorKind::NotFound => PathKind::Missing,
        Err(_) => PathKind::Other,
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct ConfigStatus {
    pub present: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub path: Option<&'static str>,
}

#[derive(Debug, Clone, Serialize)]
pub struct OpenSpecRootStatus {
    pub present: Option<bool>,
    pub config: ConfigStatus,
    pub specs: BoolStatus,
    pub changes: BoolStatus,
    pub archive: BoolStatus,
    pub healthy: bool,
    pub status: Vec<Diagnostic>,
}

#[derive(Debug, Clone, Serialize)]
pub struct BoolStatus {
    pub present: Option<bool>,
}

impl BoolStatus {
    fn unresolved() -> Self {
        Self { present: None }
    }
}

impl OpenSpecRootStatus {
    fn unresolved() -> Self {
        Self {
            present: None,
            config: ConfigStatus {
                present: None,
                path: None,
            },
            specs: BoolStatus::unresolved(),
            changes: BoolStatus::unresolved(),
            archive: BoolStatus::unresolved(),
            healthy: false,
            status: Vec::new(),
        }
    }
}

fn structural_error(
    code: &'static str,
    message: impl Into<String>,
    target: &'static str,
) -> Diagnostic {
    Diagnostic::error(code, Some(target), message, None)
}

/// Inspect `openspec/` presence, config and planning directories. This mirrors
/// the pinned health rules: `openspec/` must be a directory, a config file must
/// be present, and no structural diagnostic may remain.
pub fn inspect_openspec_root(store_root: &Path) -> OpenSpecRootStatus {
    let mut inspection = OpenSpecRootStatus::unresolved();

    match path_kind(store_root) {
        PathKind::Missing => {
            inspection.status.push(structural_error(
                "openspec_store_root_missing",
                "Store root does not exist.",
                "store.root",
            ));
            return inspection;
        }
        PathKind::Directory => {}
        _ => {
            inspection.status.push(structural_error(
                "openspec_store_root_not_directory",
                "Store root is not a directory.",
                "store.root",
            ));
            return inspection;
        }
    }

    let openspec = store_root.join(OPENSPEC_DIR);
    let openspec_kind = path_kind(&openspec);
    inspection.present = Some(openspec_kind == PathKind::Directory);

    match openspec_kind {
        PathKind::Missing => {
            inspection.status.push(structural_error(
                "openspec_root_missing",
                "Missing openspec/ directory.",
                "openspec.root",
            ));
            return inspection;
        }
        PathKind::Directory => {}
        _ => {
            inspection.status.push(structural_error(
                "openspec_root_not_directory",
                "openspec/ exists but is not a directory.",
                "openspec.root",
            ));
            return inspection;
        }
    }

    let yaml_kind = path_kind(&store_root.join(CONFIG_YAML));
    let yml_kind = path_kind(&store_root.join(CONFIG_YML));
    if yaml_kind == PathKind::File {
        inspection.config = ConfigStatus {
            present: Some(true),
            path: Some(CONFIG_YAML),
        };
    } else if yml_kind == PathKind::File {
        inspection.config = ConfigStatus {
            present: Some(true),
            path: Some(CONFIG_YML),
        };
    } else {
        inspection.config = ConfigStatus {
            present: Some(false),
            path: None,
        };
        let (code, message) = if yaml_kind != PathKind::Missing || yml_kind != PathKind::Missing {
            (
                "openspec_config_not_file",
                "OpenSpec config path exists but is not a file.",
            )
        } else {
            (
                "openspec_config_missing",
                "Missing openspec/config.yaml or openspec/config.yml.",
            )
        };
        inspection
            .status
            .push(structural_error(code, message, "openspec.config"));
    }

    inspection.specs.present = Some(inspect_optional_dir(
        &mut inspection.status,
        store_root,
        SPECS_DIR,
        "openspec_specs_not_directory",
        "openspec.specs",
    ));

    let changes_kind = path_kind(&store_root.join(CHANGES_DIR));
    inspection.changes.present = Some(inspect_optional_dir(
        &mut inspection.status,
        store_root,
        CHANGES_DIR,
        "openspec_changes_not_directory",
        "openspec.changes",
    ));
    if changes_kind == PathKind::Directory {
        inspection.archive.present = Some(inspect_optional_dir(
            &mut inspection.status,
            store_root,
            ARCHIVE_DIR,
            "openspec_archive_not_directory",
            "openspec.archive",
        ));
    } else {
        inspection.archive.present = Some(false);
    }

    inspection.healthy = inspection.present == Some(true)
        && inspection.config.present == Some(true)
        && inspection.status.is_empty();
    inspection
}

fn inspect_optional_dir(
    diagnostics: &mut Vec<Diagnostic>,
    store_root: &Path,
    relative: &str,
    code: &'static str,
    target: &'static str,
) -> bool {
    let kind = path_kind(&store_root.join(relative));
    if kind == PathKind::Directory || kind == PathKind::Missing {
        return kind == PathKind::Directory;
    }
    diagnostics.push(structural_error(
        code,
        format!("{relative}/ exists but is not a directory."),
        target,
    ));
    false
}

/// Join the structural diagnostics the way the resolver reports an unhealthy
/// store root in one sentence.
pub fn root_problems(inspection: &OpenSpecRootStatus) -> String {
    let joined = inspection
        .status
        .iter()
        .map(|diagnostic| diagnostic.message.as_str())
        .collect::<Vec<_>>()
        .join(" ");
    if joined.is_empty() {
        "OpenSpec root is missing or incomplete.".to_owned()
    } else {
        joined
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct MetadataStatus {
    pub present: Option<bool>,
    pub valid: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    pub remote: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct GitStatus {
    pub is_repository: Option<bool>,
    pub has_commits: Option<bool>,
    pub has_uncommitted_changes: Option<bool>,
    pub has_remote: Option<bool>,
    pub origin_url: Option<String>,
}

impl GitStatus {
    fn unknown() -> Self {
        Self {
            is_repository: None,
            has_commits: None,
            has_uncommitted_changes: None,
            has_remote: None,
            origin_url: None,
        }
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct StoreInspection {
    pub id: String,
    pub root: String,
    pub metadata_path: String,
    pub openspec_root: OpenSpecRootStatus,
    pub metadata: MetadataStatus,
    pub git: GitStatus,
    pub status: Vec<Diagnostic>,
}

fn inspect_git(root: &Path) -> GitStatus {
    let mut status = GitStatus::unknown();
    if !git::is_git_repository_at_root(root) {
        status.is_repository = Some(false);
        return status;
    }

    status.is_repository = Some(true);
    status.has_commits = git::has_commits(root);
    status.has_uncommitted_changes = git::has_uncommitted_changes(root);
    status.has_remote = git::has_remote(root);
    status.origin_url = git::origin_url(root);
    status
}

fn inspect_store(id: &str, root: &Path) -> StoreInspection {
    let mut diagnostics = Vec::new();
    let mut metadata = MetadataStatus {
        present: None,
        valid: None,
        id: None,
        remote: None,
    };
    let mut git_status = GitStatus::unknown();

    // Computed before the kind branch so a missing/non-directory root still
    // reports `present: null`, matching the pinned inspection model.
    let mut openspec_root = inspect_openspec_root(root);
    let kind = path_kind(root);

    match kind {
        PathKind::Missing => {
            diagnostics.push(Diagnostic::error(
                "store_root_missing",
                Some("store.root"),
                "Store location does not exist.",
                Some(format!(
                    "Run openspec store register /path/to/{id} --id {id}."
                )),
            ));
        }
        PathKind::Directory => {
            openspec_root = inspect_openspec_root(root);
            diagnostics.extend(openspec_root.status.iter().cloned());

            match read_optional_store_metadata(root) {
                Ok(None) => {
                    metadata = MetadataStatus {
                        present: Some(false),
                        valid: Some(false),
                        id: None,
                        remote: None,
                    };
                    diagnostics.push(Diagnostic::error(
                        "store_metadata_missing",
                        Some("store.metadata"),
                        "Store metadata is missing.",
                        Some(format!(
                            "Create {} or rerun store register.",
                            store_metadata_path(root).display()
                        )),
                    ));
                }
                Ok(Some(parsed)) if parsed.id() != id => {
                    metadata = MetadataStatus {
                        present: Some(true),
                        valid: Some(false),
                        id: Some(parsed.id().to_owned()),
                        remote: None,
                    };
                    diagnostics.push(Diagnostic::error(
                        "store_metadata_id_mismatch",
                        Some("store.metadata"),
                        format!(
                            "Store metadata id '{}' does not match registry id '{id}'.",
                            parsed.id()
                        ),
                        Some(
                            "Repair the local registry or store metadata so the ids match."
                                .to_owned(),
                        ),
                    ));
                }
                Ok(Some(parsed)) => {
                    metadata = MetadataStatus {
                        present: Some(true),
                        valid: Some(true),
                        id: Some(parsed.id().to_owned()),
                        remote: parsed.remote().map(str::to_owned),
                    };
                }
                Err(MetadataReadError::Parse(error)) => {
                    metadata = MetadataStatus {
                        present: Some(true),
                        valid: Some(false),
                        id: None,
                        remote: None,
                    };
                    diagnostics.push(Diagnostic::from_model(&error));
                }
                Err(MetadataReadError::Io(error)) => {
                    metadata = MetadataStatus {
                        present: Some(true),
                        valid: Some(false),
                        id: None,
                        remote: None,
                    };
                    diagnostics.push(Diagnostic::error(
                        "store_metadata_invalid",
                        Some("store.metadata"),
                        node_style_io_message(&error, "open", &store_metadata_path(root)),
                        Some(format!("Repair {}.", store_metadata_path(root).display())),
                    ));
                }
            }

            git_status = inspect_git(root);

            if git_status.has_commits == Some(false) {
                diagnostics.push(Diagnostic::warning(
                    "store_git_no_commits",
                    Some("store.git"),
                    "Git repository has no commits yet; clones of this store will be empty until an initial commit exists.",
                    Some("Commit the store files, then push to share them.".to_owned()),
                ));
            } else if git_status.has_commits == Some(true) {
                let mut fragile = Vec::new();
                for relative in ANCHORED_DIRS {
                    if path_kind(&root.join(relative)) != PathKind::Directory {
                        continue;
                    }
                    if git::directory_has_tracked_files(root, relative) == Some(false) {
                        fragile.push(format!("{relative}/"));
                    }
                }
                if !fragile.is_empty() {
                    diagnostics.push(Diagnostic::warning(
                        "store_clone_fragile_directories",
                        Some("store.git"),
                        format!(
                            "These directories contain no tracked files and will be lost in clones: {}.",
                            fragile.join(", ")
                        ),
                        Some(
                            "Track a file in each directory (for example .gitkeep) and commit it."
                                .to_owned(),
                        ),
                    ));
                }
            }
        }
        _ => {
            diagnostics.push(Diagnostic::error(
                "store_root_not_directory",
                Some("store.root"),
                "Store location is not a directory.",
                Some("Register a directory path for this store.".to_owned()),
            ));
        }
    }

    StoreInspection {
        id: id.to_owned(),
        root: root.to_string_lossy().into_owned(),
        metadata_path: store_metadata_path(root).to_string_lossy().into_owned(),
        openspec_root,
        metadata,
        git: git_status,
        status: diagnostics,
    }
}

pub fn store_root(backend: &StoreBackend) -> PathBuf {
    PathBuf::from(backend.local_path())
}

/// `store doctor [id]`: read-only inspection. A missing registry is the empty
/// state; an invalid one is an error.
pub fn doctor_stores(
    global_data_dir: Option<&Path>,
    id: Option<&str>,
) -> Result<Vec<StoreInspection>, ModelError> {
    if let Some(id) = id {
        super::validate_store_id(id)?;
    }
    let registry = read_store_registry(global_data_dir)?;
    let entries = registry_entries(registry.as_ref());

    let Some(id) = id else {
        return Ok(entries
            .iter()
            .map(|(entry_id, backend)| inspect_store(entry_id, &store_root(backend)))
            .collect());
    };

    match entries.iter().find(|(entry_id, _)| entry_id == id) {
        Some((entry_id, backend)) => Ok(vec![inspect_store(entry_id, &store_root(backend))]),
        None => Err(doctor_store_not_found(id)),
    }
}

fn doctor_store_not_found(id: &str) -> ModelError {
    ModelError::new(
        "store_not_found",
        "store.id",
        format!("Unknown store '{id}'."),
        "Run openspec store list to see registered stores.",
    )
}

fn registry_entries(registry: Option<&StoreRegistry>) -> Vec<(String, StoreBackend)> {
    registry
        .map(|registry| {
            registry
                .stores()
                .map(|(id, backend)| (id.to_owned(), backend.clone()))
                .collect()
        })
        .unwrap_or_default()
}

pub fn store_not_found(id: &str) -> ModelError {
    ModelError::new(
        "store_not_found",
        "store.id",
        format!("Unknown store '{id}'"),
        "Run openspec store list to see registered stores.",
    )
}

/// Shared root-selection inspection: identity metadata first, then health.
pub enum RegisteredInspection {
    Ok(PathBuf),
    MetadataError(ModelError),
    MetadataMissing(PathBuf),
    MetadataIdMismatch(String),
    UnhealthyRoot(String),
}

pub fn inspect_registered_store(id: &str, root: &Path) -> RegisteredInspection {
    match read_optional_store_metadata(root) {
        Err(MetadataReadError::Parse(error)) => RegisteredInspection::MetadataError(error),
        Err(MetadataReadError::Io(error)) => RegisteredInspection::MetadataError(ModelError::new(
            "store_metadata_io",
            "store.metadata",
            node_style_io_message(&error, "open", &store_metadata_path(root)),
            String::new(),
        )),
        Ok(None) => RegisteredInspection::MetadataMissing(store_metadata_path(root)),
        Ok(Some(metadata)) if metadata.id() != id => {
            RegisteredInspection::MetadataIdMismatch(metadata.id().to_owned())
        }
        Ok(Some(_)) => {
            let inspection = inspect_openspec_root(root);
            if inspection.healthy {
                RegisteredInspection::Ok(
                    fs::canonicalize(root).unwrap_or_else(|_| root.to_path_buf()),
                )
            } else {
                RegisteredInspection::UnhealthyRoot(root_problems(&inspection))
            }
        }
    }
}
