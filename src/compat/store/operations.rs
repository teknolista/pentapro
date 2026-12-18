//! `store register`, `store unregister` and `store remove`.
//!
//! The pinned noninteractive surface: identity conversion is explicit via
//! `--yes`, deletion requires `--yes`, and every write refuses a managed-state
//! symlink. Deletion adds the ENG-027 guards (path normalization, no symlink
//! follow, filesystem-root/home refusal and nested-store refusal) before the
//! registry entry is removed.

use super::{
    MetadataReadError, StoreBackend, StoreMetadata, StoreRegistry, assert_managed_path_not_symlink,
    inspect::{inspect_openspec_root, root_problems, store_not_found},
    read_optional_store_metadata, read_store_registry, registry, store_metadata_dir,
    store_metadata_path, validate_store_id,
};
use crate::compat::{
    diagnostic::{Diagnostic, ModelError, Severity, node_style_io_message},
    env::{self, Env},
    git, interactive, root,
};
use serde::Serialize;
use std::{
    fs, io,
    path::{Component, Path, PathBuf},
};

const STORE_METADATA_FILE: &str = ".openspec-store/store.yaml";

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

fn data_dir() -> Result<PathBuf, ModelError> {
    super::host_global_data_dir().ok_or_else(|| {
        ModelError::new(
            "store_error",
            "store.registry",
            "Could not resolve the global data directory for the store registry.",
            "Set HOME or XDG_DATA_HOME and rerun.",
        )
    })
}

fn unregister_fix(id: &str) -> String {
    format!(
        "Run \"openspec store unregister {id}\" to forget the registration without deleting files."
    )
}

fn normalize_for_comparison(path: &Path) -> PathBuf {
    fs::canonicalize(path).unwrap_or_else(|_| root::resolve_lexical(path))
}

fn registered_at_path(registry: Option<&StoreRegistry>, id: &str, store_root: &Path) -> bool {
    registry
        .and_then(|registry| registry.get(id))
        .is_some_and(|backend| {
            normalize_for_comparison(Path::new(backend.local_path()))
                == normalize_for_comparison(store_root)
        })
}

fn read_metadata(store_root: &Path) -> Result<Option<StoreMetadata>, ModelError> {
    match read_optional_store_metadata(store_root) {
        Ok(metadata) => Ok(metadata),
        Err(MetadataReadError::Parse(error)) => Err(error),
        Err(MetadataReadError::Io(error)) => Err(ModelError::new(
            "invalid_store_metadata",
            "store.metadata",
            node_style_io_message(&error, "open", &store_metadata_path(store_root)),
            format!("Repair {}.", store_metadata_path(store_root).display()),
        )),
    }
}

fn resolve_backend_with_observed_origin(store_root: &Path) -> StoreBackend {
    let observed = if git::is_git_repository_at_root(store_root) {
        git::origin_url(store_root)
    } else {
        None
    };
    StoreBackend::git(
        normalize_for_comparison(store_root)
            .to_string_lossy()
            .into_owned(),
        observed,
        None,
    )
}

fn write_metadata(store_root: &Path, id: &str, remote: Option<&str>) -> Result<(), ModelError> {
    let path = store_metadata_path(store_root);
    assert_managed_path_not_symlink(&path, "store.metadata")?;
    fs::create_dir_all(store_metadata_dir(store_root)).map_err(|error| {
        ModelError::new(
            "store_error",
            "store.metadata",
            format!(
                "Could not create {}: {error}",
                store_metadata_dir(store_root).display()
            ),
            format!("Repair {}.", path.display()),
        )
    })?;
    let metadata = StoreMetadata::new(id, remote.map(str::to_owned));
    fs::write(&path, metadata.to_canonical_yaml().as_bytes()).map_err(|error| {
        ModelError::new(
            "store_error",
            "store.metadata",
            format!("Could not write {}: {error}", path.display()),
            format!("Repair {}.", path.display()),
        )
    })
}

fn path_required() -> ModelError {
    ModelError::new(
        "store_path_required",
        "store.root",
        "Pass a store path.",
        "openspec store register /path/to/store",
    )
}

fn path_missing(store_root: &Path) -> ModelError {
    ModelError::new(
        "store_path_missing",
        "store.root",
        format!("Store path does not exist: {}", store_root.display()),
        "Clone or create the store folder before registering it.",
    )
}

fn path_not_directory(store_root: &Path) -> ModelError {
    ModelError::new(
        "store_path_not_directory",
        "store.root",
        format!("Store path is not a directory: {}", store_root.display()),
        "Pass an existing store directory.",
    )
}

fn infer_store_id(store_root: &Path) -> String {
    store_root
        .file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_default()
}

#[derive(Debug, Clone)]
struct RegisterOptions {
    path: Option<String>,
    id: Option<String>,
    yes: bool,
    json: bool,
}

#[derive(Debug)]
struct RegisterOutcome {
    id: String,
    root: PathBuf,
    metadata_path: PathBuf,
    registry_path: PathBuf,
    registered: bool,
    already_registered: bool,
    is_repository: bool,
    created_files: Vec<String>,
    status: Vec<Diagnostic>,
    canonical_remote: Option<String>,
    observed_remote: Option<String>,
}

fn execute_register(options: &RegisterOptions) -> Result<RegisterOutcome, ModelError> {
    let Some(input) = options.path.as_deref() else {
        return Err(path_required());
    };
    if input.trim().is_empty() {
        return Err(path_required());
    }
    let expanded = env::expand_user_path(&Env::capture(), input)
        .unwrap_or_else(|| PathBuf::from(input.trim()));
    let store_root = root::resolve_lexical(&expanded);

    match path_kind(&store_root) {
        PathKind::Missing => return Err(path_missing(&store_root)),
        PathKind::Directory => {}
        PathKind::File | PathKind::Other => return Err(path_not_directory(&store_root)),
    }

    if let Some(error) = super::config_only_pointer_error(&store_root) {
        return Err(error);
    }

    let inspection = inspect_openspec_root(&store_root);
    if !inspection.healthy {
        let problems = root_problems(&inspection);
        let empty_clone = git::is_git_repository_at_root(&store_root)
            && git::has_commits(&store_root) == Some(false);
        let hint = if empty_clone {
            " This folder is a Git repository with no commits — if it is a clone, the origin store needs an initial commit before the clone has any files."
        } else {
            ""
        };
        let fix = if empty_clone {
            "If this is a store clone: commit and push the origin store, pull it into this clone, then rerun register."
        } else {
            "Run openspec store setup for a new store, or point register at a checkout whose openspec/ files are present."
        };
        return Err(ModelError::new(
            "store_register_root_unhealthy",
            "openspec.root",
            format!("Store register requires an existing healthy OpenSpec root. {problems}{hint}"),
            fix,
        ));
    }

    let metadata = read_metadata(&store_root)?;
    let explicit_id = match options.id.as_deref() {
        Some(id) => {
            validate_store_id(id)?;
            Some(id.to_owned())
        }
        None => None,
    };

    if let (Some(metadata), Some(explicit)) = (&metadata, &explicit_id)
        && metadata.id() != explicit
    {
        let registry = read_store_registry(super::host_global_data_dir().as_deref())?;
        let registered_elsewhere = registry.as_ref().is_some_and(|registry| {
            registry.get(metadata.id()).is_some()
                && !registered_at_path(Some(registry), metadata.id(), &store_root)
        });
        let fix = if registered_elsewhere {
            format!(
                "One checkout per store id is supported, and '{}' is already registered. Run openspec store unregister {} first to register this checkout instead.",
                metadata.id(),
                metadata.id()
            )
        } else {
            format!("Use --id {} or register a different folder.", metadata.id())
        };
        return Err(ModelError::new(
            "store_metadata_id_mismatch",
            "store.id",
            format!(
                "Store metadata id '{}' does not match --id '{}'. The id comes from the store's committed .openspec-store/store.yaml.",
                metadata.id(),
                explicit
            ),
            fix,
        ));
    }

    let id = if let Some(metadata) = &metadata {
        metadata.id().to_owned()
    } else if let Some(explicit) = explicit_id {
        explicit
    } else {
        let inferred = infer_store_id(&store_root);
        validate_store_id(&inferred)?;
        inferred
    };

    if metadata.is_none() && !options.yes {
        return Err(ModelError::new(
            "store_register_identity_confirmation_required",
            "store.metadata",
            format!("Turn this OpenSpec root into store '{id}'?"),
            format!(
                "Run interactively or pass --yes to create {}.",
                store_metadata_path(&store_root).display()
            ),
        ));
    }

    let backend = resolve_backend_with_observed_origin(&store_root);
    let data_dir = data_dir()?;
    let registry = read_store_registry(Some(&data_dir))?;
    registry::assert_no_conflict(registry.as_ref(), &id, &backend)?;
    let is_repository = git::is_git_repository_at_root(&store_root);

    let mut created_files = Vec::new();
    let metadata_created = if metadata.is_none() {
        write_metadata(&store_root, &id, None)?;
        created_files.push(STORE_METADATA_FILE.to_owned());
        true
    } else {
        false
    };

    let registration = match registry::commit_registration(&data_dir, &id, &backend) {
        Ok(registration) => registration,
        Err(error) => {
            if metadata_created {
                let current = read_store_registry(Some(&data_dir)).ok();
                let committed = current
                    .as_ref()
                    .and_then(|registry| registry.as_ref())
                    .is_some_and(|registry| registry.get(&id).is_some());
                if !committed {
                    let _ = fs::remove_file(store_metadata_path(&store_root));
                    let _ = fs::remove_dir(store_metadata_dir(&store_root));
                }
            }
            return Err(error);
        }
    };

    let status = if registration.already_registered && created_files.is_empty() {
        vec![Diagnostic {
            severity: Severity::Info,
            code: "store_already_registered",
            message: format!("Store '{id}' is already registered at this path."),
            target: Some("store.registry"),
            fix: None,
        }]
    } else {
        Vec::new()
    };

    let root = registration.store_root;
    Ok(RegisterOutcome {
        id,
        metadata_path: store_metadata_path(&root),
        root,
        registry_path: registration.path,
        registered: registration.registered,
        already_registered: registration.already_registered,
        is_repository,
        created_files,
        status,
        canonical_remote: metadata.and_then(|metadata| metadata.remote().map(str::to_owned)),
        observed_remote: backend.remote().map(str::to_owned),
    })
}

#[derive(Debug, Clone)]
struct CleanupOptions {
    id: Option<String>,
    yes: bool,
    json: bool,
}

#[derive(Debug)]
struct CleanupOutcome {
    id: String,
    store_root: PathBuf,
    registry_path: PathBuf,
    deleted: bool,
    deleted_path: Option<PathBuf>,
    left_on_disk: Option<PathBuf>,
    status: Vec<Diagnostic>,
}

fn unregister(id: &str) -> Result<CleanupOutcome, ModelError> {
    validate_store_id(id)?;
    let data_dir = data_dir()?;
    let registry = read_store_registry(Some(&data_dir))?;
    let expected = registry
        .as_ref()
        .and_then(|registry| registry.get(id))
        .cloned()
        .ok_or_else(|| store_not_found(id))?;
    let removal = registry::unregister_registration(&data_dir, id, Some(&expected))?;
    let store_root = PathBuf::from(removal.backend.local_path());
    Ok(CleanupOutcome {
        id: id.to_owned(),
        left_on_disk: Some(store_root.clone()),
        store_root,
        registry_path: removal.path,
        deleted: false,
        deleted_path: None,
        status: Vec::new(),
    })
}

enum RemoveTarget {
    Missing,
    Delete(PathBuf),
}

fn normalize_remove_path(path: &Path, id: &str) -> Result<PathBuf, ModelError> {
    let mut normalized = PathBuf::new();
    for component in path.components() {
        match component {
            Component::Prefix(prefix) => normalized.push(prefix.as_os_str()),
            Component::RootDir => normalized.push(component.as_os_str()),
            Component::CurDir => {}
            Component::ParentDir => {
                return Err(ModelError::new(
                    "store_remove_unsafe_path",
                    "store.root",
                    format!(
                        "Store remove refuses a store path containing '..': {}.",
                        path.display()
                    ),
                    unregister_fix(id),
                ));
            }
            Component::Normal(part) => normalized.push(part),
        }
    }
    Ok(normalized)
}

fn assert_no_nested_store(
    id: &str,
    store_root: &Path,
    canonical_root: &Path,
    remaining: &StoreRegistry,
) -> Result<(), ModelError> {
    let mut nested: Vec<(&str, String)> = Vec::new();
    for (other_id, backend) in remaining.stores() {
        let other = normalize_for_comparison(Path::new(backend.local_path()));
        if other != canonical_root && other.starts_with(canonical_root) {
            nested.push((other_id, backend.local_path().to_owned()));
        }
    }
    if nested.is_empty() {
        return Ok(());
    }

    let listed = nested
        .iter()
        .map(|(other_id, other_root)| format!("'{other_id}' ({other_root})"))
        .collect::<Vec<_>>()
        .join(", ");
    let unregister = nested
        .iter()
        .map(|(other_id, _)| format!("openspec store unregister {other_id}"))
        .collect::<Vec<_>>()
        .join(", then ");
    let (subject, fix_subject) = if nested.len() == 1 {
        ("another registered store", "that store")
    } else {
        ("other registered stores", "those stores")
    };
    Err(ModelError::new(
        "store_remove_contains_registered_store",
        "store.root",
        format!(
            "Store remove refuses to delete {}: it contains {subject}: {listed}.",
            store_root.display()
        ),
        format!(
            "Unregister or remove {fix_subject} first ({unregister}), or run \"openspec store unregister {id}\" to forget '{id}' without deleting files."
        ),
    ))
}

fn evaluate_remove_target(
    id: &str,
    backend: &StoreBackend,
    remaining: &StoreRegistry,
) -> Result<RemoveTarget, ModelError> {
    let store_root = PathBuf::from(backend.local_path());
    let normalized = normalize_remove_path(&store_root, id)?;

    match fs::symlink_metadata(&normalized) {
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(RemoveTarget::Missing),
        Err(error) => {
            return Err(ModelError::new(
                "store_error",
                "store.root",
                format!("Could not inspect {}: {error}", store_root.display()),
                unregister_fix(id),
            ));
        }
        Ok(metadata) => {
            if metadata.file_type().is_symlink() {
                return Err(ModelError::new(
                    "store_remove_symlinked_root",
                    "store.root",
                    format!(
                        "Store remove refuses to delete a symlinked store root: {}.",
                        store_root.display()
                    ),
                    unregister_fix(id),
                ));
            }
            if !metadata.is_dir() {
                return Err(ModelError::new(
                    "store_remove_path_not_directory",
                    "store.root",
                    format!("Store path is not a directory: {}", store_root.display()),
                    "Run \"openspec store unregister <id>\" if you only want to forget this local registry entry."
                        .to_owned(),
                ));
            }
        }
    }

    let Some(metadata) = read_metadata(&normalized)? else {
        return Err(ModelError::new(
            "store_remove_metadata_missing",
            "store.metadata",
            "Store remove refuses to delete a folder without store metadata.",
            "Run \"openspec store unregister <id>\" if you only want to forget this local registry entry."
                .to_owned(),
        ));
    };
    if metadata.id() != id {
        return Err(ModelError::new(
            "store_metadata_id_mismatch",
            "store.metadata",
            format!(
                "Store metadata id '{}' does not match requested id '{id}'.",
                metadata.id()
            ),
            "Repair the registry or run store unregister instead of deleting this folder.",
        ));
    }

    let canonical = fs::canonicalize(&normalized).map_err(|error| {
        ModelError::new(
            "store_error",
            "store.root",
            format!("Could not resolve {}: {error}", store_root.display()),
            unregister_fix(id),
        )
    })?;
    let home = Env::capture()
        .home
        .map(|home| fs::canonicalize(&home).unwrap_or_else(|_| root::resolve_lexical(&home)));
    assert_safe_canonical_target(id, &store_root, &canonical, home.as_deref())?;

    assert_no_nested_store(id, &store_root, &canonical, remaining)?;
    Ok(RemoveTarget::Delete(normalized))
}

fn assert_safe_canonical_target(
    id: &str,
    store_root: &Path,
    canonical: &Path,
    home: Option<&Path>,
) -> Result<(), ModelError> {
    if canonical.parent().is_none() {
        return Err(ModelError::new(
            "store_remove_unsafe_root",
            "store.root",
            format!(
                "Store remove refuses to delete the filesystem root: {}.",
                store_root.display()
            ),
            unregister_fix(id),
        ));
    }
    if home.is_some_and(|home| canonical == home) {
        return Err(ModelError::new(
            "store_remove_unsafe_home",
            "store.root",
            format!(
                "Store remove refuses to delete the user home directory: {}.",
                store_root.display()
            ),
            unregister_fix(id),
        ));
    }
    Ok(())
}

fn remove_without_yes(id: &str, prompt_would_occur: bool) -> ModelError {
    if prompt_would_occur {
        return ModelError::new(
            "unsupported_interactive_mode",
            "store.root",
            "Interactive store remove is not supported by this build.",
            format!("Pass --yes to delete the store folder: openspec store remove {id} --yes"),
        );
    }
    ModelError::new(
        "store_remove_confirmation_required",
        "store.root",
        "Pass --yes to delete store files non-interactively.",
        format!("openspec store remove {id} --yes"),
    )
}

fn remove_cancelled() -> ModelError {
    ModelError::new(
        "store_remove_cancelled",
        "store.root",
        "Store remove cancelled.",
        "Run \"openspec store unregister <id>\" if you only want to forget the local registration.",
    )
}

fn register_cancelled() -> ModelError {
    ModelError::new(
        "store_register_cancelled",
        "store.metadata",
        "Store register cancelled.",
        "Rerun register when you are ready to create store identity metadata.",
    )
}

/// The registered root for the interactive remove confirmation; the id must be
/// registered before we ask.
pub fn preview_remove_root(id: &str) -> Result<PathBuf, ModelError> {
    validate_store_id(id)?;
    let data_dir = data_dir()?;
    let registry = read_store_registry(Some(&data_dir))?;
    let backend = registry
        .as_ref()
        .and_then(|registry| registry.get(id))
        .ok_or_else(|| store_not_found(id))?;
    Ok(PathBuf::from(backend.local_path()))
}

fn remove(id: &str, yes: bool, prompt_would_occur: bool) -> Result<CleanupOutcome, ModelError> {
    validate_store_id(id)?;
    let data_dir = data_dir()?;
    let registry = read_store_registry(Some(&data_dir))?;
    let expected = registry
        .as_ref()
        .and_then(|registry| registry.get(id))
        .cloned()
        .ok_or_else(|| store_not_found(id))?;
    if !yes {
        return Err(remove_without_yes(id, prompt_would_occur));
    }

    let mut target = None;
    let removal = registry::remove_registration_with(
        &data_dir,
        id,
        Some(&expected),
        |backend, remaining| {
            target = Some(evaluate_remove_target(id, backend, remaining)?);
            Ok(())
        },
    )?;

    let store_root = PathBuf::from(removal.backend.local_path());
    let mut diagnostics = Vec::new();
    let (deleted, deleted_path, left_on_disk) = match target {
        Some(RemoveTarget::Missing) => {
            diagnostics.push(Diagnostic::warning(
                "store_root_missing",
                Some("store.root"),
                "Store files were already missing.",
                None,
            ));
            (false, None, None)
        }
        Some(RemoveTarget::Delete(normalized)) => match fs::remove_dir_all(&normalized) {
            Ok(()) => (true, Some(store_root.clone()), None),
            Err(error) => {
                diagnostics.push(Diagnostic::warning(
                    "store_files_left_on_disk",
                    Some("store.root"),
                    format!(
                        "The registration was removed, but deleting {} failed ({error}).",
                        store_root.display()
                    ),
                    Some(format!(
                        "Delete the folder manually: {}",
                        store_root.display()
                    )),
                ));
                (false, None, None)
            }
        },
        None => {
            return Err(ModelError::new(
                "store_error",
                "store.root",
                "Store removal plan was not evaluated.",
                unregister_fix(id),
            ));
        }
    };

    Ok(CleanupOutcome {
        id: id.to_owned(),
        store_root,
        registry_path: removal.path,
        deleted,
        deleted_path,
        left_on_disk,
        status: diagnostics,
    })
}

#[derive(Serialize)]
struct StoreInfo {
    id: String,
    root: String,
    metadata_path: String,
}

#[derive(Serialize)]
struct RegistryInfo {
    path: String,
    registered: bool,
    already_registered: bool,
}

#[derive(Serialize)]
struct GitInfo {
    is_repository: bool,
    initialized: bool,
    committed: bool,
}

#[derive(Serialize)]
struct StoreMutationOutput {
    store: Option<StoreInfo>,
    registry: Option<RegistryInfo>,
    git: Option<GitInfo>,
    created_files: Vec<String>,
    status: Vec<Diagnostic>,
}

#[derive(Serialize)]
struct CleanupRegistryInfo {
    path: String,
    removed: bool,
}

#[derive(Serialize)]
struct CleanupFiles {
    deleted: bool,
    deleted_path: Option<String>,
    left_on_disk: Option<String>,
}

#[derive(Serialize)]
struct StoreCleanupOutput {
    store: Option<StoreInfo>,
    registry: Option<CleanupRegistryInfo>,
    files: Option<CleanupFiles>,
    status: Vec<Diagnostic>,
}

fn print_json<T: Serialize>(payload: &T) {
    match serde_json::to_string_pretty(payload) {
        Ok(text) => println!("{text}"),
        Err(_) => eprintln!("Error: could not serialize output"),
    }
}

fn render_register_error(json: bool, error: &ModelError, exit: i32) -> i32 {
    let diagnostic = Diagnostic::from_model(error);
    if json {
        print_json(&StoreMutationOutput {
            store: None,
            registry: None,
            git: None,
            created_files: Vec::new(),
            status: vec![diagnostic],
        });
    } else {
        eprintln!("Error: {}", diagnostic.message);
        if let Some(fix) = &diagnostic.fix {
            eprintln!("Fix: {fix}");
        }
    }
    exit
}

fn render_cleanup_error(json: bool, error: &ModelError, exit: i32) -> i32 {
    let diagnostic = Diagnostic::from_model(error);
    if json {
        print_json(&StoreCleanupOutput {
            store: None,
            registry: None,
            files: None,
            status: vec![diagnostic],
        });
    } else {
        eprintln!("Error: {}", diagnostic.message);
        if let Some(fix) = &diagnostic.fix {
            eprintln!("Fix: {fix}");
        }
    }
    exit
}

fn human_status(status: &[Diagnostic]) {
    for status in status {
        let label = if matches!(status.severity, Severity::Error) {
            "Issue"
        } else {
            "Note"
        };
        println!("{label}: {}", status.message);
    }
}

fn render_register_success(json: bool, outcome: &RegisterOutcome) -> i32 {
    if json {
        print_json(&StoreMutationOutput {
            store: Some(StoreInfo {
                id: outcome.id.clone(),
                root: outcome.root.display().to_string(),
                metadata_path: outcome.metadata_path.display().to_string(),
            }),
            registry: Some(RegistryInfo {
                path: outcome.registry_path.display().to_string(),
                registered: outcome.registered,
                already_registered: outcome.already_registered,
            }),
            git: Some(GitInfo {
                is_repository: outcome.is_repository,
                initialized: false,
                committed: false,
            }),
            created_files: outcome.created_files.clone(),
            status: outcome.status.clone(),
        });
        return 0;
    }

    println!("Store registered: {}", outcome.id);
    println!(
        "Location: {}",
        super::setup::format_path_for_human(&outcome.root)
    );
    println!("OpenSpec root: ready");
    println!(
        "Registry: {}",
        if outcome.already_registered {
            "already registered"
        } else {
            "registered"
        }
    );
    human_status(&outcome.status);
    println!();
    println!("Next: run normal OpenSpec commands against this store, for example:");
    println!("  openspec new change <change-id> --store {}", outcome.id);
    if outcome.is_repository {
        let share = outcome
            .canonical_remote
            .as_deref()
            .or(outcome.observed_remote.as_deref());
        match share {
            Some(remote) => println!(
                "Share it: teammates clone {remote} and run openspec store register <path>."
            ),
            None => println!("Share this store by committing and pushing it like any Git repo."),
        }
    }
    0
}

fn render_cleanup_success(json: bool, title: &str, outcome: &CleanupOutcome) -> i32 {
    let metadata_path = store_metadata_path(&outcome.store_root);
    if json {
        print_json(&StoreCleanupOutput {
            store: Some(StoreInfo {
                id: outcome.id.clone(),
                root: outcome.store_root.display().to_string(),
                metadata_path: metadata_path.display().to_string(),
            }),
            registry: Some(CleanupRegistryInfo {
                path: outcome.registry_path.display().to_string(),
                removed: true,
            }),
            files: Some(CleanupFiles {
                deleted: outcome.deleted,
                deleted_path: outcome
                    .deleted_path
                    .as_ref()
                    .map(|path| path.display().to_string()),
                left_on_disk: outcome
                    .left_on_disk
                    .as_ref()
                    .map(|path| path.display().to_string()),
            }),
            status: outcome.status.clone(),
        });
        return 0;
    }

    println!("{title}: {}", outcome.id);
    if let Some(path) = &outcome.deleted_path {
        println!("Deleted: {}", super::setup::format_path_for_human(path));
    } else if let Some(path) = &outcome.left_on_disk {
        println!(
            "Files kept at: {}",
            super::setup::format_path_for_human(path)
        );
    } else if !outcome.deleted {
        println!(
            "Files were already missing: {}",
            super::setup::format_path_for_human(&outcome.store_root)
        );
    }
    human_status(&outcome.status);
    0
}

fn print_register_usage() {
    println!("Register an existing local store");
    println!();
    println!("Usage: openspec store register [path] [--id <id>] [--yes] [--json]");
    println!();
    println!("Options:");
    println!("  --id <id>           Store id; defaults to metadata or folder name");
    println!("  --yes               Create store identity metadata for a healthy OpenSpec root");
    println!("  --json              Output as JSON");
    println!("  --help              Show this help");
}

fn print_unregister_usage() {
    println!("Forget a local store registration without deleting files");
    println!();
    println!("Usage: openspec store unregister <id> [--json]");
    println!();
    println!("Options:");
    println!("  --json              Output as JSON");
    println!("  --help              Show this help");
}

fn print_remove_usage() {
    println!("Forget a local store registration and delete its local folder");
    println!();
    println!("Usage: openspec store remove <id> [--yes] [--json]");
    println!();
    println!("Options:");
    println!("  --yes               Confirm local store folder deletion");
    println!("  --json              Output as JSON");
    println!("  --help              Show this help");
}

enum Parsed<T> {
    Help,
    Options(T),
    Unsupported,
}

fn parse_register(args: &[String]) -> Parsed<RegisterOptions> {
    let mut options = RegisterOptions {
        path: None,
        id: None,
        yes: false,
        json: false,
    };
    let mut index = 0;
    while index < args.len() {
        let argument = args[index].as_str();
        match argument {
            "--help" | "-h" => return Parsed::Help,
            "--json" if !options.json => options.json = true,
            "--yes" if !options.yes => options.yes = true,
            "--id" if options.id.is_none() && index + 1 < args.len() => {
                options.id = Some(args[index + 1].clone());
                index += 1;
            }
            value if value.starts_with("--id=") && options.id.is_none() => {
                options.id = Some(value["--id=".len()..].to_owned());
            }
            value if !value.starts_with('-') && options.path.is_none() => {
                options.path = Some(value.to_owned());
            }
            _ => return Parsed::Unsupported,
        }
        index += 1;
    }
    Parsed::Options(options)
}

fn parse_unregister(args: &[String]) -> Parsed<CleanupOptions> {
    let mut options = CleanupOptions {
        id: None,
        yes: false,
        json: false,
    };
    let mut index = 0;
    while index < args.len() {
        let argument = args[index].as_str();
        match argument {
            "--help" | "-h" => return Parsed::Help,
            "--json" if !options.json => options.json = true,
            value if !value.starts_with('-') && options.id.is_none() => {
                options.id = Some(value.to_owned());
            }
            _ => return Parsed::Unsupported,
        }
        index += 1;
    }
    Parsed::Options(options)
}

fn parse_remove(args: &[String]) -> Parsed<CleanupOptions> {
    let mut options = CleanupOptions {
        id: None,
        yes: false,
        json: false,
    };
    let mut index = 0;
    while index < args.len() {
        let argument = args[index].as_str();
        match argument {
            "--help" | "-h" => return Parsed::Help,
            "--json" if !options.json => options.json = true,
            "--yes" if !options.yes => options.yes = true,
            value if !value.starts_with('-') && options.id.is_none() => {
                options.id = Some(value.to_owned());
            }
            _ => return Parsed::Unsupported,
        }
        index += 1;
    }
    Parsed::Options(options)
}

pub fn run_register(args: &[String]) -> i32 {
    let options = match parse_register(args) {
        Parsed::Help => {
            print_register_usage();
            return 0;
        }
        Parsed::Options(options) => options,
        Parsed::Unsupported => {
            eprintln!("unsupported compatibility syntax");
            return 2;
        }
    };
    crate::compat::telemetry::begin_action("store:register", options.json);

    match execute_register(&options) {
        Ok(outcome) => render_register_success(options.json, &outcome),
        Err(error)
            if error.code == "store_register_identity_confirmation_required"
                && super::host_prompt_would_occur(options.json) =>
        {
            let _guard = interactive::InterruptGuard::install();
            match interactive::confirm(&error.message, false) {
                Ok(true) => {
                    let mut accepted = options.clone();
                    accepted.yes = true;
                    match execute_register(&accepted) {
                        Ok(outcome) => render_register_success(false, &outcome),
                        Err(error) => render_register_error(false, &error, 1),
                    }
                }
                Ok(false) => render_register_error(false, &register_cancelled(), 1),
                Err(error) => interactive::cancellation_exit(error),
            }
        }
        Err(error) => render_register_error(options.json, &error, 1),
    }
}

pub fn run_unregister(args: &[String]) -> i32 {
    let options = match parse_unregister(args) {
        Parsed::Help => {
            print_unregister_usage();
            return 0;
        }
        Parsed::Options(options) => options,
        Parsed::Unsupported => {
            eprintln!("unsupported compatibility syntax");
            return 2;
        }
    };
    let Some(id) = options.id.as_deref() else {
        eprintln!("unsupported compatibility syntax");
        return 2;
    };
    crate::compat::telemetry::begin_action("store:unregister", options.json);
    match unregister(id) {
        Ok(outcome) => render_cleanup_success(options.json, "Unregistered store", &outcome),
        Err(error) => render_cleanup_error(options.json, &error, 1),
    }
}

pub fn run_remove(args: &[String]) -> i32 {
    let options = match parse_remove(args) {
        Parsed::Help => {
            print_remove_usage();
            return 0;
        }
        Parsed::Options(options) => options,
        Parsed::Unsupported => {
            eprintln!("unsupported compatibility syntax");
            return 2;
        }
    };
    let Some(id) = options.id.as_deref() else {
        eprintln!("unsupported compatibility syntax");
        return 2;
    };
    crate::compat::telemetry::begin_action("store:remove", options.json);

    let mut confirmed = options.yes;
    if !confirmed && super::host_prompt_would_occur(options.json) {
        let root = match preview_remove_root(id) {
            Ok(root) => root,
            Err(error) => return render_cleanup_error(false, &error, 1),
        };
        let _guard = interactive::InterruptGuard::install();
        let message = format!(
            "Delete local store folder {}?",
            super::setup::format_path_for_human(&root)
        );
        confirmed = match interactive::confirm(&message, false) {
            Ok(value) => value,
            Err(error) => return interactive::cancellation_exit(error),
        };
        if !confirmed {
            return render_cleanup_error(false, &remove_cancelled(), 1);
        }
    }

    match remove(id, confirmed, false) {
        Ok(outcome) => render_cleanup_success(options.json, "Removed store", &outcome),
        Err(error) => render_cleanup_error(options.json, &error, 1),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[cfg(unix)]
    #[test]
    fn unreadable_metadata_is_an_io_message_with_the_metadata_wrapper() {
        use std::os::unix::fs::PermissionsExt;

        let root = std::env::temp_dir().join(format!(
            "pentapro-store-metadata-io-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|duration| duration.as_nanos())
                .unwrap_or_default()
        ));
        let metadata = store_metadata_path(&root);
        fs::create_dir_all(metadata.parent().expect("parent")).expect("metadata dir");
        fs::write(&metadata, "version: 1\nid: acme\n").expect("metadata");
        fs::set_permissions(&metadata, fs::Permissions::from_mode(0o000))
            .expect("unreadable metadata");

        let result = read_metadata(&root);
        let readable_as_privileged = fs::read(&metadata).is_ok();
        fs::set_permissions(&metadata, fs::Permissions::from_mode(0o644)).expect("restore");
        let _ = fs::remove_dir_all(&root);
        if readable_as_privileged {
            return;
        }

        let error = result.expect_err("unreadable metadata");
        assert_eq!(error.code, "invalid_store_metadata");
        assert_eq!(error.target, "store.metadata");
        assert_eq!(
            error.message,
            format!("EACCES: permission denied, open '{}'", metadata.display())
        );
        assert_eq!(error.fix, format!("Repair {}.", metadata.display()));
    }

    #[test]
    fn normalization_strips_separators_and_dot_but_rejects_parent() {
        let temp = std::env::temp_dir().join(format!(
            "pentapro-store-remove-normalize-{}",
            std::process::id()
        ));
        assert_eq!(
            normalize_remove_path(&temp.join("store/").join("."), "acme").unwrap(),
            root::resolve_lexical(&temp.join("store"))
        );
        assert_eq!(
            normalize_remove_path(Path::new("/"), "acme").unwrap(),
            PathBuf::from("/")
        );
        let error =
            normalize_remove_path(&temp.join("store/../store"), "acme").expect_err("dotdot");
        assert_eq!(error.code, "store_remove_unsafe_path");
        assert_eq!(error.target, "store.root");
        assert!(error.message.contains("containing '..'"));
    }

    #[test]
    fn filesystem_root_guard_uses_the_canonical_parent() {
        let canonical = fs::canonicalize("/").expect("root");
        assert!(canonical.parent().is_none());
        let nested = fs::canonicalize(std::env::temp_dir()).expect("temp");
        assert!(nested.parent().is_some());
    }

    #[test]
    fn canonical_root_and_home_guards_are_explicit() {
        let root = assert_safe_canonical_target(
            "acme",
            Path::new("/"),
            Path::new("/"),
            Some(Path::new("/home/dev")),
        )
        .expect_err("root");
        assert_eq!(root.code, "store_remove_unsafe_root");
        assert_eq!(
            root.message,
            "Store remove refuses to delete the filesystem root: /."
        );

        let home = assert_safe_canonical_target(
            "acme",
            Path::new("/home/dev"),
            Path::new("/home/dev"),
            Some(Path::new("/home/dev")),
        )
        .expect_err("home");
        assert_eq!(home.code, "store_remove_unsafe_home");
        assert_eq!(
            home.message,
            "Store remove refuses to delete the user home directory: /home/dev."
        );

        assert!(
            assert_safe_canonical_target(
                "acme",
                Path::new("/srv/acme"),
                Path::new("/srv/acme"),
                Some(Path::new("/home/dev")),
            )
            .is_ok()
        );
    }

    #[test]
    fn interactive_and_confirmation_refusals_are_distinct() {
        let interactive = remove_without_yes("acme", true);
        assert_eq!(interactive.code, "unsupported_interactive_mode");
        let confirmation = remove_without_yes("acme", false);
        assert_eq!(confirmation.code, "store_remove_confirmation_required");
        assert_eq!(remove_cancelled().code, "store_remove_cancelled");
        assert_eq!(register_cancelled().code, "store_register_cancelled");
    }
}
