//! Pinned OpenSpec root selection for the compat commands.
//!
//! Precedence: `--store` > nearest qualifying `openspec/` ancestor (planning
//! shape or config-only, no Git requirement) > declared `store:` pointer >
//! global `defaultStore` > registered-store hint > implicit root where the
//! command permits it. A Git-origin match is only ever named in the hint; it is
//! never selected.

use crate::compat::{
    diagnostic::{ModelError, node_style_io_message},
    env::{self, Env, Platform},
    git, global_config,
    store::{
        self, StoreRegistry,
        inspect::{self, RegisteredInspection},
    },
    yaml,
};
use std::{
    fs,
    path::{Component, Path, PathBuf},
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RootSource {
    Store,
    Declared,
    GlobalDefault,
    Nearest,
    Implicit,
}

impl RootSource {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Store => "store",
            Self::Declared => "declared",
            Self::GlobalDefault => "global_default",
            Self::Nearest => "nearest",
            Self::Implicit => "implicit",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ResolvedRoot {
    pub path: PathBuf,
    pub source: RootSource,
    pub store_id: Option<String>,
    pub binding: Option<PathBuf>,
}

pub(crate) fn root_error_entry(error: &RootError) -> crate::compat::diagnostic::StatusEntry {
    crate::compat::diagnostic::StatusEntry::error(
        error.code,
        error.message.clone(),
        (!error.target.is_empty()).then(|| error.target.to_owned()),
        (!error.fix.is_empty()).then(|| error.fix.clone()),
        recovery_for_code(error.code),
    )
}

pub fn recovery_for_code(code: &str) -> Option<&'static str> {
    match code {
        "store_checkout_unbound" => Some("agent"),
        "store_checkout_binding_invalid" | "store_checkout_project_mismatch" => Some("user"),
        _ => None,
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RootError {
    pub code: &'static str,
    pub target: &'static str,
    pub message: String,
    pub fix: String,
}

impl RootError {
    fn from_model(error: &ModelError) -> Self {
        if matches!(error.code, "store_registry_io" | "store_metadata_io") {
            return Self {
                code: error.code,
                target: "",
                message: error.message.clone(),
                fix: String::new(),
            };
        }
        Self {
            code: error.code,
            target: error.target,
            message: error.message.clone(),
            fix: error.fix.clone(),
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Selector {
    pub store: Option<String>,
    pub store_path: Option<String>,
}

#[derive(Debug, Clone)]
pub struct Context {
    pub env: Env,
    pub platform: Platform,
}

impl Context {
    pub fn host() -> Self {
        Self {
            env: Env::capture(),
            platform: Platform::host(),
        }
    }

    fn global_data_dir(&self) -> Option<PathBuf> {
        env::global_data_dir(&self.env, self.platform)
    }
}

fn store_path_error() -> RootError {
    RootError {
        code: "store_path_not_supported",
        target: "store.id",
        message:
            "--store-path is not supported. Register the path with openspec store register <path>, then select it with --store <id>."
                .to_owned(),
        fix: "openspec store register <path>, then rerun with --store <id>.".to_owned(),
    }
}

fn no_registered_stores(id: &str) -> RootError {
    RootError {
        code: "no_registered_stores",
        target: "store.id",
        message: format!("Unknown store '{id}'. No stores are registered."),
        fix: format!("Run openspec store setup {id} or openspec store register <path> first."),
    }
}

fn unknown_store(id: &str, registered: &[String]) -> RootError {
    RootError {
        code: "unknown_store",
        target: "store.id",
        message: format!(
            "Unknown store '{id}'. Registered stores: {}.",
            registered.join(", ")
        ),
        fix: "Pass a registered store id, or run openspec store list.".to_owned(),
    }
}

fn doctor_fix(id: &str) -> String {
    format!("Run openspec store doctor {id} to inspect it.")
}

fn no_openspec_root() -> RootError {
    RootError {
        code: "no_openspec_root",
        target: "openspec.root",
        message: "No OpenSpec root found from the current directory.".to_owned(),
        fix: "Run openspec init to create a root here.".to_owned(),
    }
}

pub(crate) fn resolve_lexical(path: &Path) -> PathBuf {
    let joined = if path.is_absolute() {
        path.to_path_buf()
    } else {
        std::env::current_dir()
            .map(|cwd| cwd.join(path))
            .unwrap_or_else(|_| path.to_path_buf())
    };

    let mut normalized = PathBuf::new();
    for component in joined.components() {
        match component {
            Component::CurDir => {}
            Component::ParentDir => {
                if !normalized.pop() {
                    normalized.push(component.as_os_str());
                }
            }
            other => normalized.push(other.as_os_str()),
        }
    }
    normalized
}

/// The canonical start directory: a directory as-is, a file's parent, or the
/// lexically resolved path when `stat` fails.
fn canonical_directory(start: &Path) -> PathBuf {
    let resolved = resolve_lexical(start);
    match fs::metadata(&resolved) {
        Ok(metadata) => {
            let directory = if metadata.is_dir() {
                resolved
            } else {
                resolved.parent().map(Path::to_path_buf).unwrap_or(resolved)
            };
            fs::canonicalize(&directory).unwrap_or(directory)
        }
        Err(_) => resolved,
    }
}

fn find_repo_planning_root(start: &Path) -> Option<PathBuf> {
    let mut current = canonical_directory(start);
    loop {
        let is_directory = fs::metadata(current.join("openspec"))
            .map(|metadata| metadata.is_dir())
            .unwrap_or(false);
        if is_directory {
            return Some(fs::canonicalize(&current).unwrap_or(current));
        }
        let parent = current.parent()?;
        if parent == current {
            return None;
        }
        current = parent.to_path_buf();
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum PointerMalformed {
    Unparseable,
    NonString,
    InvalidMap,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum StoreCheckout {
    Shared,
    Dedicated,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct StorePointer {
    pub(crate) value: Option<String>,
    pub(crate) checkout: Option<StoreCheckout>,
    pub(crate) malformed: Option<PointerMalformed>,
    pub(crate) file_path: Option<PathBuf>,
}

pub(crate) fn store_pointer_problem(reason: PointerMalformed) -> &'static str {
    match reason {
        PointerMalformed::Unparseable => "the config file could not be read as YAML",
        PointerMalformed::NonString => {
            "the store key must be a store id, or a map with id and checkout"
        }
        PointerMalformed::InvalidMap => {
            "a store map needs an id, and may only add checkout set to 'shared' or 'dedicated'"
        }
    }
}

pub(crate) fn store_pointer_fix(reason: PointerMalformed, file_path: &Path) -> String {
    match reason {
        PointerMalformed::Unparseable => format!("Fix the YAML syntax in {}.", file_path.display()),
        PointerMalformed::NonString => format!(
            "Edit {} so the store key is a registered store id, or remove it.",
            file_path.display()
        ),
        PointerMalformed::InvalidMap => format!(
            "Edit {} so store is an id, or a map with id and an optional checkout ('shared' or 'dedicated').",
            file_path.display()
        ),
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct Classification {
    has_planning_shape: bool,
    pointer: StorePointer,
}

/// The facts store setup needs to refuse a config-only pointer root. A real
/// planning shape wins over a declaration, matching the resolver.
pub(crate) struct PointerRootFacts {
    pub(crate) has_planning_shape: bool,
    pub(crate) pointer: StorePointer,
}

pub(crate) fn pointer_root_facts(project_root: &Path) -> PointerRootFacts {
    let classification = classify(project_root);
    PointerRootFacts {
        has_planning_shape: classification.has_planning_shape,
        pointer: classification.pointer,
    }
}

fn is_regular_file(path: &Path) -> bool {
    fs::metadata(path).is_ok_and(|metadata| metadata.is_file())
}

fn resolve_config_file_path(project_root: &Path) -> Option<PathBuf> {
    let yaml_path = project_root.join("openspec").join("config.yaml");
    if is_regular_file(&yaml_path) {
        return Some(yaml_path);
    }
    let yml_path = project_root.join("openspec").join("config.yml");
    is_regular_file(&yml_path).then_some(yml_path)
}

pub(crate) fn parse_store_declaration(
    value: &saphyr::YamlOwned,
) -> Result<(String, Option<StoreCheckout>), PointerMalformed> {
    if let Some(text) = crate::compat::yaml::scalar_str(value) {
        return Ok((text.to_owned(), None));
    }
    let Some(mapping) = crate::compat::yaml::mapping_node(value) else {
        return Err(PointerMalformed::NonString);
    };
    let checkout = match crate::compat::yaml::get(mapping, "checkout") {
        None => None,
        Some(node) => match crate::compat::yaml::scalar_str(node) {
            Some("shared") => Some(StoreCheckout::Shared),
            Some("dedicated") => Some(StoreCheckout::Dedicated),
            _ => return Err(PointerMalformed::InvalidMap),
        },
    };
    let id = crate::compat::yaml::get(mapping, "id")
        .and_then(crate::compat::yaml::scalar_str)
        .map(str::to_owned);
    let mut unknown = false;
    for (key, _) in mapping.iter() {
        match crate::compat::yaml::scalar_str(key) {
            Some("id" | "checkout") => {}
            _ => unknown = true,
        }
    }
    match id {
        Some(id) if !unknown => Ok((id, checkout)),
        _ => Err(PointerMalformed::InvalidMap),
    }
}

fn read_store_pointer(project_root: &Path) -> StorePointer {
    let none = |file_path: Option<PathBuf>| StorePointer {
        value: None,
        checkout: None,
        malformed: None,
        file_path,
    };
    let Some(config_path) = resolve_config_file_path(project_root) else {
        return none(None);
    };
    let bytes = match fs::read(&config_path) {
        Ok(bytes) => bytes,
        Err(_) => {
            return StorePointer {
                value: None,
                checkout: None,
                malformed: Some(PointerMalformed::Unparseable),
                file_path: Some(config_path),
            };
        }
    };
    let source = String::from_utf8_lossy(&bytes);
    let document = match yaml::load_optional_document(&source) {
        Ok(document) => document,
        Err(_) => {
            let forgiving = crate::compat::project_config::forgiving_config_text(&source);
            match yaml::load_optional_document(&forgiving) {
                Ok(Some(document)) => Some(document),
                Ok(None) => None,
                Err(_) => {
                    return StorePointer {
                        value: None,
                        checkout: None,
                        malformed: Some(PointerMalformed::Unparseable),
                        file_path: Some(config_path),
                    };
                }
            }
        }
    };
    let Some(document) = document else {
        return none(Some(config_path));
    };
    let Some(mapping) = yaml::mapping_node(document.root()) else {
        return none(Some(config_path));
    };
    let Some(value) = yaml::get(mapping, "store") else {
        return none(Some(config_path));
    };
    match parse_store_declaration(value) {
        Ok((id, checkout)) => StorePointer {
            value: Some(id),
            checkout,
            malformed: None,
            file_path: Some(config_path),
        },
        Err(malformed) => StorePointer {
            value: None,
            checkout: None,
            malformed: Some(malformed),
            file_path: Some(config_path),
        },
    }
}

fn is_planning_directory(path: &Path) -> bool {
    fs::metadata(path)
        .map(|metadata| metadata.is_dir())
        .unwrap_or(false)
        && !path
            .join(store::STORE_METADATA_DIR_NAME)
            .join(store::STORE_METADATA_FILE_NAME)
            .exists()
}

fn classify(project_root: &Path) -> Classification {
    let openspec = project_root.join("openspec");
    let has_planning_shape = is_planning_directory(&openspec.join("specs"))
        || is_planning_directory(&openspec.join("changes"));
    Classification {
        has_planning_shape,
        pointer: read_store_pointer(project_root),
    }
}

pub(crate) fn find_qualifying_root(start: &Path) -> Option<PathBuf> {
    let mut candidate = find_repo_planning_root(start);
    while let Some(root) = candidate {
        let classification = classify(&root);
        if classification.has_planning_shape || classification.pointer.file_path.is_some() {
            return Some(root);
        }
        let parent = root.parent()?;
        if parent == root {
            return None;
        }
        candidate = find_repo_planning_root(parent);
    }
    None
}

fn registry_entries(registry: Option<&StoreRegistry>) -> Vec<(String, store::StoreBackend)> {
    registry
        .map(|registry| {
            registry
                .stores()
                .map(|(id, backend)| (id.to_owned(), backend.clone()))
                .collect()
        })
        .unwrap_or_default()
}

/// Resolve one registered store, with the pinned identity/health order and
/// error mapping. One hop only: the destination store's own config/pointer is
/// never followed.
fn resolve_store_root(
    id: &str,
    source: RootSource,
    context: &Context,
) -> Result<ResolvedRoot, RootError> {
    store::validate_store_id(id).map_err(|error| RootError::from_model(&error))?;

    let registry = store::read_store_registry(context.global_data_dir().as_deref())
        .map_err(|error| RootError::from_model(&error))?;
    let entries = registry_entries(registry.as_ref());
    let Some((_, backend)) = entries.iter().find(|(entry_id, _)| entry_id == id) else {
        if entries.is_empty() {
            return Err(no_registered_stores(id));
        }
        let ids: Vec<String> = entries
            .iter()
            .map(|(entry_id, _)| entry_id.clone())
            .collect();
        return Err(unknown_store(id, &ids));
    };

    let store_root = PathBuf::from(backend.local_path());
    match inspect::inspect_registered_store(id, &store_root) {
        RegisteredInspection::MetadataError(error) => Err(RootError::from_model(&error)),
        RegisteredInspection::MetadataMissing(metadata_path) => Err(RootError {
            code: "store_identity_mismatch",
            target: "store.metadata",
            message: format!(
                "Store '{id}' is missing identity metadata at {}. {}",
                metadata_path.display(),
                doctor_fix(id)
            ),
            fix: doctor_fix(id),
        }),
        RegisteredInspection::MetadataIdMismatch(actual) => Err(RootError {
            code: "store_identity_mismatch",
            target: "store.metadata",
            message: format!(
                "Store '{id}' metadata id '{actual}' does not match its registered id. {}",
                doctor_fix(id)
            ),
            fix: doctor_fix(id),
        }),
        RegisteredInspection::UnhealthyRoot(problems) => Err(RootError {
            code: "unhealthy_store_root",
            target: "openspec.root",
            message: format!(
                "Store '{id}' does not have a healthy OpenSpec root at {}: {problems} {}",
                store_root.display(),
                doctor_fix(id)
            ),
            fix: doctor_fix(id),
        }),
        RegisteredInspection::Ok(canonical) => Ok(ResolvedRoot {
            path: canonical,
            source,
            store_id: Some(id.to_owned()),
            binding: None,
        }),
    }
}

fn resolve_default_store(id: &str, context: &Context) -> Result<ResolvedRoot, RootError> {
    resolve_store_root(id, RootSource::GlobalDefault, context).map_err(|error| {
        if matches!(error.code, "store_registry_io" | "store_metadata_io") {
            return error;
        }
        let stale_fix = if error.code == "unknown_store" || error.code == "no_registered_stores" {
            format!(
                "Register the store (openspec store register <path> --id {id}) or clear the stale global default (openspec config unset defaultStore)."
            )
        } else {
            error.fix
        };
        RootError {
            code: error.code,
            target: error.target,
            message: format!("Global defaultStore '{id}': {}", error.message),
            fix: stale_fix,
        }
    })
}

fn invalid_pointer_error(malformed: PointerMalformed, file_path: &Path) -> RootError {
    RootError {
        code: "invalid_store_pointer",
        target: "store.pointer",
        message: format!(
            "Invalid store declaration in {}: {}.",
            file_path.display(),
            store_pointer_problem(malformed)
        ),
        fix: store_pointer_fix(malformed, file_path),
    }
}

fn resolve_declared(
    id: &str,
    checkout: Option<StoreCheckout>,
    pointer_file: &Path,
    project_root: &Path,
    start: &Path,
    context: &Context,
) -> Result<ResolvedRoot, RootError> {
    if checkout == Some(StoreCheckout::Dedicated) {
        return resolve_dedicated(id, project_root, start, context);
    }
    resolve_store_root(id, RootSource::Declared, context).map_err(|error| {
        if matches!(error.code, "store_registry_io" | "store_metadata_io") {
            return error;
        }
        let declaration_fix = if error.code == "unknown_store" {
            format!(
                "Register the store (openspec store register <path> --id {id}) or edit {} to name a registered store.",
                pointer_file.display()
            )
        } else {
            error.fix
        };
        RootError {
            code: error.code,
            target: error.target,
            message: format!("Declared in {}: {}", pointer_file.display(), error.message),
            fix: declaration_fix,
        }
    })
}

fn assert_not_nested_git_checkout(start: &Path, project_root: &Path) -> Result<(), RootError> {
    let Some(nested) = store::binding::find_nested_git_checkout(start, project_root) else {
        return Ok(());
    };
    Err(RootError {
        code: "store_checkout_project_mismatch",
        target: "store.checkout",
        message: format!(
            "{} is a separate Git checkout inside {} and has no openspec/config.yaml of its own. The store checkout bound to {} belongs to that directory, not this one.",
            nested.display(),
            project_root.display(),
            project_root.display()
        ),
        fix: "Bring openspec/config.yaml into this checkout (for example by updating its branch), then rerun."
            .to_owned(),
    })
}

pub(crate) fn read_registered_checkout(
    id: &str,
    context: &Context,
) -> Result<Option<(PathBuf, Option<String>)>, RootError> {
    let registry = store::read_store_registry(context.global_data_dir().as_deref())
        .map_err(|error| RootError::from_model(&error))?;
    let Some(backend) = registry.as_ref().and_then(|registry| registry.get(id)) else {
        return Ok(None);
    };
    let path = PathBuf::from(backend.local_path());
    let canonical = fs::canonicalize(&path).unwrap_or_else(|_| resolve_lexical(&path));
    let remote = backend.remote().map(str::to_owned).or_else(|| {
        store::read_optional_store_metadata(&canonical)
            .ok()
            .flatten()
            .and_then(|metadata| metadata.remote().map(str::to_owned))
    });
    Ok(Some((canonical, remote)))
}

pub(crate) fn check_store_checkout(id: &str, checkout_path: &Path) -> Result<PathBuf, String> {
    if fs::metadata(checkout_path).is_err() {
        return Err(format!("{} does not exist.", checkout_path.display()));
    }
    match inspect::inspect_registered_store(id, checkout_path) {
        RegisteredInspection::Ok(root) => Ok(root),
        RegisteredInspection::MetadataMissing(metadata_path) => Err(format!(
            "{} is not a store checkout (no {}).",
            checkout_path.display(),
            metadata_path.display()
        )),
        RegisteredInspection::MetadataIdMismatch(actual) => Err(format!(
            "{} is a checkout of store '{}'.",
            checkout_path.display(),
            actual
        )),
        RegisteredInspection::UnhealthyRoot(problems) => Err(format!(
            "{} is not a healthy OpenSpec root: {}",
            checkout_path.display(),
            problems
        )),
        RegisteredInspection::MetadataError(error) => Err(format!(
            "{} has unreadable store metadata: {}",
            checkout_path.display(),
            error.message
        )),
    }
}

fn find_enclosing_store_checkout(start: &Path, id: &str) -> Option<PathBuf> {
    let mut current = canonical_directory(start);
    loop {
        if fs::symlink_metadata(
            current
                .join(store::STORE_METADATA_DIR_NAME)
                .join(store::STORE_METADATA_FILE_NAME),
        )
        .is_ok()
        {
            return match inspect::inspect_registered_store(id, &current) {
                RegisteredInspection::Ok(root) => Some(root),
                _ => None,
            };
        }
        let parent = current.parent()?.to_path_buf();
        if parent == current {
            return None;
        }
        current = parent;
    }
}

fn resolve_dedicated(
    id: &str,
    project_root: &Path,
    start: &Path,
    context: &Context,
) -> Result<ResolvedRoot, RootError> {
    store::validate_store_id(id).map_err(|error| RootError::from_model(&error))?;
    assert_not_nested_git_checkout(start, project_root)?;
    let read = store::binding::read_store_checkout_binding(project_root);
    let problem = match read {
        store::binding::StoreCheckoutBindingRead::None { .. } => {
            let registered = read_registered_checkout(id, context).ok().flatten();
            let base = match registered {
                Some((path, remote)) => format!(
                    " You can base it on the registered checkout at {}{}, but that checkout itself cannot be bound.",
                    path.display(),
                    remote
                        .map(|remote| format!(" (remote: {remote})"))
                        .unwrap_or_default()
                ),
                None => String::new(),
            };
            let suggestion = project_root.join("openspec").join(".local").join(id);
            return Err(RootError {
                code: "store_checkout_unbound",
                target: "store.checkout",
                message: format!("This project needs its own checkout of '{id}'."),
                fix: format!(
                    "Create a new, separate checkout of the {id} repository for this directory.{base} Do not reuse a checkout that already exists unless the user named it. If the user or project has not said where to put it, or you cannot write outside this project, clone it into {} (Git ignores that folder once bound). Then run: openspec store bind <new-path>. If you cannot create it, stop and tell the user.",
                    suggestion.display()
                ),
            });
        }
        store::binding::StoreCheckoutBindingRead::Unreadable { file_path, problem } => {
            format!(
                "the binding file {} cannot be read ({}).",
                file_path.display(),
                problem
            )
        }
        store::binding::StoreCheckoutBindingRead::Ok { file_path, binding } => {
            if binding.store != id {
                format!(
                    "the binding is for store '{}', but this project declares '{id}'.",
                    binding.store
                )
            } else if binding.project != project_root.to_string_lossy() {
                format!(
                    "the binding was made for {}. This directory looks copied or moved.",
                    binding.project
                )
            } else {
                match check_store_checkout(id, Path::new(&binding.path)) {
                    Ok(root) => {
                        return Ok(ResolvedRoot {
                            path: root,
                            source: RootSource::Declared,
                            store_id: Some(id.to_owned()),
                            binding: Some(file_path),
                        });
                    }
                    Err(problem) => problem,
                }
            }
        }
    };
    Err(RootError {
        code: "store_checkout_binding_invalid",
        target: "store.checkout",
        message: format!("This project's store checkout is unavailable: {problem}"),
        fix: "Stop and tell the user. Do not create a replacement checkout: the old one may hold uncommitted planning work. Once they confirm, run openspec store unbind, then openspec store bind <path>."
            .to_owned(),
    })
}

fn resolve_nearest_or_declared(
    nearest: &Path,
    start: &Path,
    context: &Context,
) -> Result<ResolvedRoot, RootError> {
    let classification = classify(nearest);
    if classification.has_planning_shape {
        if let (Some(value), Some(file_path)) = (
            &classification.pointer.value,
            &classification.pointer.file_path,
        ) {
            eprintln!(
                "Warning: {} declares store '{value}', but this directory is a real OpenSpec root; the declaration is ignored.",
                file_path.display()
            );
        }
        return Ok(ResolvedRoot {
            path: nearest.to_path_buf(),
            source: RootSource::Nearest,
            store_id: None,
            binding: None,
        });
    }
    if let Some(malformed) = classification.pointer.malformed {
        let file_path = classification
            .pointer
            .file_path
            .as_deref()
            .unwrap_or_else(|| Path::new("openspec/config.yaml"));
        return Err(invalid_pointer_error(malformed, file_path));
    }
    let Some(value) = classification.pointer.value else {
        return Ok(ResolvedRoot {
            path: nearest.to_path_buf(),
            source: RootSource::Nearest,
            store_id: None,
            binding: None,
        });
    };
    let file_path = classification
        .pointer
        .file_path
        .as_deref()
        .unwrap_or_else(|| Path::new("openspec/config.yaml"));
    resolve_declared(
        &value,
        classification.pointer.checkout,
        file_path,
        nearest,
        start,
        context,
    )
}

fn suggest_store_from_git_remote(start: &Path, registered: &[String]) -> Option<String> {
    let directory = canonical_directory(start);
    let url = git::origin_url(&directory)?;
    let repo_name = git::repo_name_from_git_url(&url)?;
    let candidate = store::to_kebab_case(&repo_name);
    if !store::is_kebab_id(&candidate) {
        return None;
    }
    registered
        .iter()
        .find(|id| id.as_str() == candidate)
        .cloned()
}

fn no_root_with_registered_stores(
    start: &Path,
    registered: &[String],
    context: &Context,
) -> RootError {
    let _ = context;
    if let Some(suggested) = suggest_store_from_git_remote(start, registered) {
        return RootError {
            code: "no_root_with_registered_stores",
            target: "openspec.root",
            message: format!(
                "No OpenSpec root found in the current directory or its ancestors. This repo's origin name matches the registered store \"{suggested}\". To use it, rerun with --store {suggested}, or add \"store: {suggested}\" to openspec/config.yaml so every command here uses it."
            ),
            fix: format!(
                "Rerun with --store {suggested}, or add \"store: {suggested}\" to openspec/config.yaml."
            ),
        };
    }

    RootError {
        code: "no_root_with_registered_stores",
        target: "openspec.root",
        message: format!(
            "No OpenSpec root found in the current directory or its ancestors. Registered stores: {}. Pass --store <id> to use one, or run openspec init to create a local root.",
            registered.join(", ")
        ),
        fix: format!(
            "Rerun with --store <id> (registered: {}) or run openspec init.",
            registered.join(", ")
        ),
    }
}

pub fn resolve(
    selector: &Selector,
    start: &Path,
    allow_implicit: bool,
    context: &Context,
) -> Result<ResolvedRoot, RootError> {
    if selector.store_path.is_some() {
        return Err(store_path_error());
    }

    if let Some(id) = &selector.store {
        if let Some(enclosing) = find_enclosing_store_checkout(start, id) {
            return Ok(ResolvedRoot {
                path: enclosing,
                source: RootSource::Store,
                store_id: Some(id.clone()),
                binding: None,
            });
        }
        if let Some(project) = find_qualifying_root(start) {
            let classification = classify(&project);
            if !classification.has_planning_shape {
                if let Some(malformed) = classification.pointer.malformed {
                    let file_path = classification
                        .pointer
                        .file_path
                        .as_deref()
                        .unwrap_or_else(|| Path::new("openspec/config.yaml"));
                    return Err(invalid_pointer_error(malformed, file_path));
                }
                if classification.pointer.value.as_deref() == Some(id.as_str())
                    && classification.pointer.checkout == Some(StoreCheckout::Dedicated)
                {
                    return resolve_dedicated(id, &project, start, context);
                }
            }
        }
        return resolve_store_root(id, RootSource::Store, context);
    }

    if let Some(nearest) = find_qualifying_root(start) {
        return resolve_nearest_or_declared(&nearest, start, context);
    }

    let global = global_config::load(&context.env, context.platform);
    if let Some(warning) = &global.warning {
        eprintln!("{warning}");
    }
    if let Some(default_store) = &global.default_store {
        return resolve_default_store(default_store, context);
    }

    let registry = store::read_store_registry(context.global_data_dir().as_deref())
        .map_err(|error| RootError::from_model(&error))?;
    let entries = registry_entries(registry.as_ref());
    if !entries.is_empty() {
        let registered: Vec<String> = entries
            .iter()
            .map(|(entry_id, _)| entry_id.clone())
            .collect();
        return Err(no_root_with_registered_stores(start, &registered, context));
    }

    if !allow_implicit {
        return Err(no_openspec_root());
    }

    Ok(ResolvedRoot {
        path: canonical_directory(start),
        source: RootSource::Implicit,
        store_id: None,
        binding: None,
    })
}

#[derive(serde::Serialize)]
pub(crate) struct RootJson<'a> {
    pub(crate) path: &'a Path,
    pub(crate) source: &'a str,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) store_id: Option<&'a str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) binding: Option<&'a Path>,
}

impl<'a> RootJson<'a> {
    pub(crate) fn of(resolved: &'a ResolvedRoot) -> Self {
        Self {
            path: &resolved.path,
            source: resolved.source.as_str(),
            store_id: resolved.store_id.as_deref(),
            binding: resolved.binding.as_deref(),
        }
    }
}

pub fn emit_banner(resolved: &ResolvedRoot, json: bool) {
    if json {
        return;
    }
    if let Some(store_id) = &resolved.store_id {
        eprintln!(
            "Using OpenSpec root: {store_id} ({})",
            resolved.path.display()
        );
        if let Some(binding) = &resolved.binding {
            eprintln!("Bound in: {}", binding.display());
        }
    }
}

/// The nearest project whose config-only `store:` pointer names `store_id`.
pub fn find_declaring_project_root(store_id: &str, start: &Path) -> Option<PathBuf> {
    let nearest = find_qualifying_root(start)?;
    let classification = classify(&nearest);
    if classification.has_planning_shape
        || classification.pointer.value.as_deref() != Some(store_id)
    {
        return None;
    }
    Some(nearest)
}

/// The pinned `validate` project-config pre-check: an unreadable or
/// syntactically unparseable config fails before item discovery.
pub enum ConfigParseError {
    Read { path: PathBuf, message: String },
    Parse { path: PathBuf, message: String },
}

pub fn read_config_parse_error(project_root: &Path) -> Option<ConfigParseError> {
    let path = resolve_config_file_path(project_root)?;
    let bytes = match fs::read(&path) {
        Ok(bytes) => bytes,
        Err(error) => {
            return Some(ConfigParseError::Read {
                message: node_style_io_message(&error, "open", &path),
                path,
            });
        }
    };
    let source = String::from_utf8_lossy(&bytes);
    if yaml::check_parseable(&source).is_ok() {
        return None;
    }
    let forgiving = crate::compat::project_config::forgiving_config_text(&source);
    match yaml::check_parseable(&forgiving) {
        Ok(()) => None,
        Err(error) => Some(ConfigParseError::Parse {
            path,
            message: error.detail().to_owned(),
        }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{
        env as process_env,
        sync::atomic::{AtomicUsize, Ordering},
    };

    static NEXT: AtomicUsize = AtomicUsize::new(0);

    struct Temp(PathBuf);

    impl Temp {
        fn new() -> Self {
            let path = process_env::temp_dir().join(format!(
                "pentapro-i4-root-{}-{}",
                std::process::id(),
                NEXT.fetch_add(1, Ordering::Relaxed)
            ));
            fs::create_dir_all(&path).expect("temp dir");
            Self(path)
        }

        fn home(&self) -> PathBuf {
            self.0.join("home")
        }

        fn project(&self) -> PathBuf {
            self.0.join("project")
        }

        fn context(&self) -> Context {
            Context {
                env: Env {
                    home: Some(self.home()),
                    ..Env::default()
                },
                platform: Platform::Linux,
            }
        }

        fn data_dir(&self) -> PathBuf {
            self.home().join(".local/share/openspec")
        }

        fn registry(&self, body: &str) {
            let path = self.data_dir().join("stores/registry.yaml");
            fs::create_dir_all(path.parent().expect("parent")).expect("stores dir");
            fs::write(path, body).expect("registry");
        }

        fn store(&self, id: &str, config: &str) -> PathBuf {
            let root = self.0.join("stores").join(id);
            fs::create_dir_all(root.join("openspec/specs")).expect("specs");
            fs::create_dir_all(root.join("openspec/changes")).expect("changes");
            fs::write(root.join("openspec/config.yaml"), config).expect("config");
            fs::create_dir_all(root.join(".openspec-store")).expect("metadata dir");
            fs::write(
                root.join(".openspec-store/store.yaml"),
                format!("version: 1\nid: {id}\n"),
            )
            .expect("metadata");
            root
        }

        fn project_root(&self) -> PathBuf {
            fs::create_dir_all(self.project().join("openspec/specs")).expect("project specs");
            self.project()
        }
    }

    impl Drop for Temp {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    fn resolve_at(
        temp: &Temp,
        selector: Selector,
        allow_implicit: bool,
    ) -> Result<ResolvedRoot, RootError> {
        resolve(&selector, &temp.project(), allow_implicit, &temp.context())
    }

    fn registry_one(id: &str, root: &Path) -> String {
        format!(
            "version: 1\nstores:\n  {id}:\n    backend:\n      type: git\n      local_path: {}\n",
            root.display()
        )
    }

    #[test]
    fn store_flag_wins_over_a_nearest_root() {
        let temp = Temp::new();
        temp.project_root();
        let store = temp.store("acme", "schema: spec-driven\n");
        temp.registry(&registry_one("acme", &store));

        let root = resolve_at(
            &temp,
            Selector {
                store: Some("acme".to_owned()),
                ..Selector::default()
            },
            true,
        )
        .expect("store root");
        assert_eq!(root.source, RootSource::Store);
        assert_eq!(root.store_id.as_deref(), Some("acme"));
        assert_eq!(root.path, fs::canonicalize(&store).expect("canonical"));
    }

    #[test]
    fn nearest_planning_root_wins_without_git() {
        let temp = Temp::new();
        temp.project_root();
        let root = resolve_at(&temp, Selector::default(), false).expect("nearest");
        assert_eq!(root.source, RootSource::Nearest);
        assert_eq!(
            root.path,
            fs::canonicalize(temp.project()).expect("canonical")
        );
    }

    #[test]
    fn config_only_root_is_a_root_when_the_pointer_is_absent() {
        let temp = Temp::new();
        fs::create_dir_all(temp.project().join("openspec")).expect("openspec");
        fs::write(
            temp.project().join("openspec/config.yaml"),
            "schema: spec-driven\n",
        )
        .expect("config");
        let root = resolve_at(&temp, Selector::default(), false).expect("config-only root");
        assert_eq!(root.source, RootSource::Nearest);
    }

    #[test]
    fn empty_or_comments_only_config_is_not_a_pointer() {
        for body in ["", "# only a comment\n", "null\n", "[]\n"] {
            let temp = Temp::new();
            fs::create_dir_all(temp.project().join("openspec")).expect("openspec");
            fs::write(temp.project().join("openspec/config.yaml"), body).expect("config");
            let root = resolve_at(&temp, Selector::default(), false).expect(body);
            assert_eq!(root.source, RootSource::Nearest, "body: {body:?}");
        }
    }

    #[test]
    fn declared_pointer_resolves_and_errors_are_prefixed() {
        let temp = Temp::new();
        fs::create_dir_all(temp.project().join("openspec")).expect("openspec");
        let store = temp.store("team", "schema: spec-driven\n");
        temp.registry(&registry_one("team", &store));
        fs::write(temp.project().join("openspec/config.yaml"), "store: team\n").expect("config");

        let root = resolve_at(&temp, Selector::default(), false).expect("declared");
        assert_eq!(root.source, RootSource::Declared);
        assert_eq!(root.store_id.as_deref(), Some("team"));

        fs::write(
            temp.project().join("openspec/config.yaml"),
            "store: missing\n",
        )
        .expect("config");
        let error = resolve_at(&temp, Selector::default(), false).expect_err("missing");
        assert_eq!(error.code, "unknown_store");
        assert!(error.message.starts_with("Declared in "));
        assert!(error.message.contains("Registered stores: team"));
        assert!(error.fix.contains("openspec store register"));
    }

    #[test]
    fn real_planning_root_ignores_a_pointer_one_hop_only() {
        let temp = Temp::new();
        let store = temp.store("team", "store: other\n");
        temp.registry(&format!(
            "version: 1\nstores:\n  team:\n    backend:\n      type: git\n      local_path: {}\n  other:\n    backend:\n      type: git\n      local_path: /does/not/exist\n",
            store.display()
        ));
        temp.project_root();
        fs::write(temp.project().join("openspec/config.yaml"), "store: team\n").expect("config");
        let root = resolve_at(&temp, Selector::default(), false).expect("nearest wins");
        assert_eq!(root.source, RootSource::Nearest);
        assert_eq!(root.store_id, None);
        assert_eq!(
            root.path,
            fs::canonicalize(temp.project()).expect("canonical")
        );
    }

    #[test]
    fn config_only_pointer_chains_at_most_one_hop() {
        let temp = Temp::new();
        let store = temp.store("team", "store: other\n");
        temp.registry(&format!(
            "version: 1\nstores:\n  team:\n    backend:\n      type: git\n      local_path: {}\n",
            store.display()
        ));
        fs::create_dir_all(temp.project().join("openspec")).expect("openspec");
        fs::write(temp.project().join("openspec/config.yaml"), "store: team\n").expect("config");
        let root = resolve_at(&temp, Selector::default(), false).expect("declared");
        assert_eq!(root.source, RootSource::Declared);
        assert_eq!(root.store_id.as_deref(), Some("team"));
    }

    #[test]
    fn malformed_and_non_string_pointers_fail_distinctly() {
        let temp = Temp::new();
        fs::create_dir_all(temp.project().join("openspec")).expect("openspec");
        let config = temp.project().join("openspec/config.yaml");
        fs::write(&config, "store: [unclosed\n").expect("config");
        let error = resolve_at(&temp, Selector::default(), false).expect_err("unparseable");
        assert_eq!(error.code, "invalid_store_pointer");
        assert!(error.message.contains("could not be read as YAML"));

        fs::write(&config, "store:\n  nested: id\n").expect("config");
        let error = resolve_at(&temp, Selector::default(), false).expect_err("invalid map");
        assert_eq!(error.code, "invalid_store_pointer");
        assert!(error.message.contains(
            "a store map needs an id, and may only add checkout set to 'shared' or 'dedicated'"
        ));

        fs::write(&config, "store: 123\n").expect("config");
        let error = resolve_at(&temp, Selector::default(), false).expect_err("non-string");
        assert_eq!(error.code, "invalid_store_pointer");
        assert!(
            error
                .message
                .contains("the store key must be a store id, or a map with id and checkout")
        );
    }

    #[test]
    fn yaml_config_is_preferred_over_yml() {
        let temp = Temp::new();
        fs::create_dir_all(temp.project().join("openspec")).expect("openspec");
        fs::write(
            temp.project().join("openspec/config.yml"),
            "store: missing\n",
        )
        .expect("yml");
        fs::write(
            temp.project().join("openspec/config.yaml"),
            "schema: spec-driven\n",
        )
        .expect("yaml");
        let root = resolve_at(&temp, Selector::default(), false).expect("yaml wins");
        assert_eq!(root.source, RootSource::Nearest);
    }

    #[test]
    fn yml_only_config_resolves_a_declared_store() {
        let temp = Temp::new();
        let store = temp.store("team", "schema: spec-driven\n");
        temp.registry(&registry_one("team", &store));
        fs::create_dir_all(temp.project().join("openspec")).expect("openspec");
        fs::write(temp.project().join("openspec/config.yml"), "store: team\n").expect("yml");
        let root = resolve_at(&temp, Selector::default(), false).expect("declared from yml");
        assert_eq!(root.source, RootSource::Declared);
        assert_eq!(root.store_id.as_deref(), Some("team"));
        let pointer = read_store_pointer(&temp.project());
        assert!(
            pointer
                .file_path
                .as_deref()
                .is_some_and(|path| path.ends_with("openspec/config.yml"))
        );
    }

    #[test]
    fn phantom_store_layout_does_not_qualify_a_parent() {
        let temp = Temp::new();
        // $HOME/openspec/<id> is the recommended store layout and must not make
        // the home directory a phantom root for a command run below it.
        let phantom = temp.home().join("openspec/specs");
        fs::create_dir_all(phantom.join(".openspec-store")).expect("phantom");
        fs::write(
            phantom.join(".openspec-store/store.yaml"),
            "version: 1\nid: specs\n",
        )
        .expect("metadata");
        let work = temp.home().join("work");
        fs::create_dir_all(&work).expect("work");
        let error = resolve(&Selector::default(), &work, false, &temp.context())
            .expect_err("phantom ignored");
        assert_eq!(error.code, "no_openspec_root");
    }

    #[test]
    fn a_file_start_resolves_through_its_parent() {
        let temp = Temp::new();
        temp.project_root();
        let file = temp.project().join("notes.md");
        fs::write(&file, "notes").expect("file");
        let root = resolve(&Selector::default(), &file, false, &temp.context()).expect("root");
        assert_eq!(
            root.path,
            fs::canonicalize(temp.project()).expect("canonical")
        );
    }

    #[cfg(unix)]
    #[test]
    fn symlinked_start_is_canonicalized_and_symlinked_specs_counts() {
        use std::os::unix::fs::symlink;
        let temp = Temp::new();
        temp.project_root();
        let link = temp.0.join("link");
        symlink(temp.project(), &link).expect("start link");
        let root = resolve(&Selector::default(), &link, false, &temp.context()).expect("root");
        assert_eq!(
            root.path,
            fs::canonicalize(temp.project()).expect("canonical")
        );

        let second = Temp::new();
        fs::create_dir_all(second.project().join("openspec")).expect("openspec");
        let real_specs = second.0.join("real-specs");
        fs::create_dir_all(&real_specs).expect("real specs");
        symlink(&real_specs, second.project().join("openspec/specs")).expect("specs link");
        let root = resolve(
            &Selector::default(),
            &second.project(),
            false,
            &second.context(),
        )
        .expect("symlinked specs");
        assert_eq!(root.source, RootSource::Nearest);
    }

    #[test]
    fn global_default_is_used_after_nearest_and_declared() {
        let temp = Temp::new();
        let store = temp.store("machine", "schema: spec-driven\n");
        temp.registry(&registry_one("machine", &store));
        let config = temp.home().join(".config/openspec");
        fs::create_dir_all(&config).expect("config dir");
        fs::write(config.join("config.json"), r#"{"defaultStore": "machine"}"#).expect("config");
        let work = temp.0.join("work");
        fs::create_dir_all(&work).expect("work");

        let root = resolve(&Selector::default(), &work, false, &temp.context()).expect("default");
        assert_eq!(root.source, RootSource::GlobalDefault);
        assert_eq!(root.store_id.as_deref(), Some("machine"));

        // A nearest root wins.
        temp.project_root();
        let root = resolve(
            &Selector::default(),
            &temp.project(),
            false,
            &temp.context(),
        )
        .expect("nearest");
        assert_eq!(root.source, RootSource::Nearest);
    }

    #[test]
    fn stale_global_default_is_prefixed_with_a_clear_fix() {
        let temp = Temp::new();
        let config = temp.home().join(".config/openspec");
        fs::create_dir_all(&config).expect("config dir");
        fs::write(config.join("config.json"), r#"{"defaultStore": "gone"}"#).expect("config");
        let work = temp.0.join("work");
        fs::create_dir_all(&work).expect("work");
        let error =
            resolve(&Selector::default(), &work, false, &temp.context()).expect_err("stale");
        assert_eq!(error.code, "no_registered_stores");
        assert!(error.message.starts_with("Global defaultStore 'gone': "));
        assert!(error.fix.contains("clear the stale global default"));
    }

    #[test]
    fn registered_store_hint_names_an_origin_match_without_selecting_it() {
        let temp = Temp::new();
        let repo = temp.0.join("repo");
        fs::create_dir_all(&repo).expect("repo");
        let status = std::process::Command::new("git")
            .arg("-C")
            .arg(&repo)
            .args(["init", "-q"])
            .status()
            .expect("git init");
        assert!(status.success());
        let status = std::process::Command::new("git")
            .arg("-C")
            .arg(&repo)
            .args([
                "remote",
                "add",
                "origin",
                "https://example.test/acme/MyRepo.git",
            ])
            .status()
            .expect("git remote");
        assert!(status.success());
        let store = temp.store("my-repo", "schema: spec-driven\n");
        temp.registry(&registry_one("my-repo", &store));

        let error = resolve(&Selector::default(), &repo, false, &temp.context()).expect_err("hint");
        assert_eq!(error.code, "no_root_with_registered_stores");
        assert!(error.message.contains("registered store \"my-repo\""));
        assert!(error.fix.contains("--store my-repo"));
    }

    #[test]
    fn registered_store_hint_matches_file_origin_url() {
        let temp = Temp::new();
        let repo = temp.0.join("repo-file");
        fs::create_dir_all(&repo).expect("repo");
        let status = std::process::Command::new("git")
            .arg("-C")
            .arg(&repo)
            .args(["init", "-q"])
            .status()
            .expect("git init");
        assert!(status.success());
        let status = std::process::Command::new("git")
            .arg("-C")
            .arg(&repo)
            .args(["remote", "add", "origin", "file:///srv/git/team.git"])
            .status()
            .expect("git remote");
        assert!(status.success());
        let store = temp.store("team", "schema: spec-driven\n");
        temp.registry(&registry_one("team", &store));
        let error = resolve(&Selector::default(), &repo, false, &temp.context()).expect_err("hint");
        assert_eq!(error.code, "no_root_with_registered_stores");
        assert!(
            error.message.contains("registered store \"team\""),
            "{}",
            error.message
        );
        assert!(error.fix.contains("--store team"), "{}", error.fix);
    }

    #[test]
    fn registered_store_hint_without_origin_lists_ids() {
        let temp = Temp::new();
        let store = temp.store("team", "schema: spec-driven\n");
        temp.registry(&registry_one("team", &store));
        let work = temp.0.join("work");
        fs::create_dir_all(&work).expect("work");
        let error = resolve(&Selector::default(), &work, false, &temp.context()).expect_err("hint");
        assert_eq!(error.code, "no_root_with_registered_stores");
        assert!(error.message.contains("Registered stores: team"));
        assert!(error.fix.contains("registered: team"));
    }

    #[test]
    fn unknown_store_and_empty_registry_are_distinct() {
        let temp = Temp::new();
        let work = temp.0.join("work");
        fs::create_dir_all(&work).expect("work");
        let selector = Selector {
            store: Some("acme".to_owned()),
            ..Selector::default()
        };
        let error = resolve(&selector, &work, false, &temp.context()).expect_err("empty");
        assert_eq!(error.code, "no_registered_stores");

        let store = temp.store("team", "schema: spec-driven\n");
        temp.registry(&registry_one("team", &store));
        let error = resolve(&selector, &work, false, &temp.context()).expect_err("unknown");
        assert_eq!(error.code, "unknown_store");
        assert!(error.message.contains("Registered stores: team"));
    }

    #[test]
    fn invalid_store_id_is_checked_before_registry_lookup() {
        let temp = Temp::new();
        let work = temp.0.join("work");
        fs::create_dir_all(&work).expect("work");
        let selector = Selector {
            store: Some("Not_Kebab".to_owned()),
            ..Selector::default()
        };
        let error = resolve(&selector, &work, false, &temp.context()).expect_err("id");
        assert_eq!(error.code, "invalid_store_id");
    }

    #[test]
    fn store_path_is_rejected_before_registry_access() {
        let temp = Temp::new();
        let work = temp.0.join("work");
        fs::create_dir_all(&work).expect("work");
        let selector = Selector {
            store: Some("valid".to_owned()),
            store_path: Some("/tmp/store".to_owned()),
        };
        let error = resolve(&selector, &work, false, &temp.context()).expect_err("store-path");
        assert_eq!(error.code, "store_path_not_supported");
        assert!(error.message.contains("Register the path"));
    }

    #[test]
    fn store_resolution_checks_metadata_then_health() {
        let temp = Temp::new();
        let store = temp.store("team", "schema: spec-driven\n");
        temp.registry(&registry_one("team", &store));
        let selector = Selector {
            store: Some("team".to_owned()),
            ..Selector::default()
        };

        fs::remove_file(store.join(".openspec-store/store.yaml")).expect("remove metadata");
        let error = resolve(&selector, &temp.0, true, &temp.context()).expect_err("metadata");
        assert_eq!(error.code, "store_identity_mismatch");

        fs::write(
            store.join(".openspec-store/store.yaml"),
            "version: 1\nid: other\n",
        )
        .expect("metadata");
        let error = resolve(&selector, &temp.0, true, &temp.context()).expect_err("mismatch");
        assert_eq!(error.code, "store_identity_mismatch");
        assert!(error.message.contains("metadata id 'other'"));

        fs::write(
            store.join(".openspec-store/store.yaml"),
            "version: 1\nid: team\n",
        )
        .expect("metadata");
        fs::remove_file(store.join("openspec/config.yaml")).expect("config");
        let error = resolve(&selector, &temp.0, true, &temp.context()).expect_err("unhealthy");
        assert_eq!(error.code, "unhealthy_store_root");
    }

    #[test]
    fn invalid_registry_is_not_an_empty_registry() {
        let temp = Temp::new();
        temp.registry("version: 1\nstores: [broken\n");
        let work = temp.0.join("work");
        fs::create_dir_all(&work).expect("work");
        let error = resolve(&Selector::default(), &work, false, &temp.context())
            .expect_err("invalid registry");
        assert_eq!(error.code, "invalid_store_registry");
    }

    #[test]
    fn implicit_root_is_policy_controlled() {
        let temp = Temp::new();
        let work = temp.0.join("work");
        fs::create_dir_all(&work).expect("work");
        let error =
            resolve(&Selector::default(), &work, false, &temp.context()).expect_err("no root");
        assert_eq!(error.code, "no_openspec_root");
        let root = resolve(&Selector::default(), &work, true, &temp.context()).expect("implicit");
        assert_eq!(root.source, RootSource::Implicit);
        assert_eq!(root.path, fs::canonicalize(&work).expect("canonical"));
    }

    #[test]
    fn validate_config_precheck_distinguishes_read_and_parse() {
        let temp = Temp::new();
        fs::create_dir_all(temp.project().join("openspec")).expect("openspec");
        fs::write(
            temp.project().join("openspec/config.yaml"),
            "schema: spec-driven\n",
        )
        .expect("config");
        assert!(read_config_parse_error(&temp.project()).is_none());

        fs::write(
            temp.project().join("openspec/config.yaml"),
            "schema: [broken\n",
        )
        .expect("config");
        match read_config_parse_error(&temp.project()) {
            Some(ConfigParseError::Parse { .. }) => {}
            _ => panic!("expected a parse error"),
        }
    }
}
