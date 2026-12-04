//! Store ids, canonical paths and the strict metadata/registry schemas.
//!
//! The formats mirror the pinned OpenSpec 2.2.0 state files: strict keys,
//! `version: 1`, kebab ids, a `git` backend and canonical serialization in
//! sorted id order. The legacy top-level `repos` key is tolerated on read and
//! dropped on write.

use crate::compat::{
    diagnostic::{ModelError, node_style_io_message},
    env::{self, Env, Platform},
    root,
    yaml::{self, Emitter},
};
use std::{
    collections::BTreeMap,
    fmt, io,
    io::IsTerminal,
    path::{Path, PathBuf},
};

pub mod cli;
pub mod inspect;
pub mod operations;
pub mod registry;
pub mod setup;

pub const STORE_METADATA_DIR_NAME: &str = ".openspec-store";
pub const STORE_METADATA_FILE_NAME: &str = "store.yaml";
pub const STORES_DIR_NAME: &str = "stores";
pub const STORE_REGISTRY_FILE_NAME: &str = "registry.yaml";
pub const STORE_SCHEMA_VERSION: i64 = 1;

pub const KEBAB_ID_DESCRIPTION: &str =
    "must be kebab-case with lowercase letters, numbers, and single hyphen separators";
pub const KEBAB_ID_FIX: &str =
    "Use kebab-case with lowercase letters, numbers, and single hyphen separators.";

const METADATA_FIX: &str = "Repair .openspec-store/store.yaml.";

pub fn store_metadata_dir(store_root: &Path) -> PathBuf {
    store_root.join(STORE_METADATA_DIR_NAME)
}

pub fn store_metadata_path(store_root: &Path) -> PathBuf {
    store_metadata_dir(store_root).join(STORE_METADATA_FILE_NAME)
}

pub fn stores_dir(global_data_dir: &Path) -> PathBuf {
    global_data_dir.join(STORES_DIR_NAME)
}

pub fn store_registry_path(global_data_dir: &Path) -> PathBuf {
    stores_dir(global_data_dir).join(STORE_REGISTRY_FILE_NAME)
}

/// The host global data directory, resolved from the process environment.
pub fn host_global_data_dir() -> Option<PathBuf> {
    env::global_data_dir(&Env::capture(), Platform::host())
}

/// The folder-safe-name grammar; store ids layer the kebab grammar on top.
pub fn folder_style_name_problem(value: &str, label: &str) -> Option<String> {
    if value.is_empty() {
        return Some(format!("{label} must not be empty"));
    }
    if value == "." || value == ".." {
        return Some(format!("{label} must not be '{value}'"));
    }
    if value.contains('/') || value.contains('\\') {
        return Some(format!("{label} must not contain path separators"));
    }
    None
}

/// `^[a-z0-9]+(?:-[a-z0-9]+)*$` without a regular expression.
pub fn is_kebab_id(value: &str) -> bool {
    !value.is_empty()
        && value.split('-').all(|part| {
            !part.is_empty()
                && part
                    .bytes()
                    .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit())
        })
}

/// Best-effort normalization of a repository name into a kebab id. The result
/// is only ever a candidate and must still pass [`is_kebab_id`].
pub fn to_kebab_case(value: &str) -> String {
    let mut bounded = String::with_capacity(value.len() + 4);
    let chars: Vec<char> = value.chars().collect();
    for (index, &character) in chars.iter().enumerate() {
        if index > 0 {
            let previous = chars[index - 1];
            let next = chars.get(index + 1).copied();
            let boundary = (previous.is_ascii_lowercase() || previous.is_ascii_digit())
                && character.is_ascii_uppercase()
                || previous.is_ascii_uppercase()
                    && character.is_ascii_uppercase()
                    && next.is_some_and(|next| next.is_ascii_lowercase());
            if boundary {
                bounded.push('-');
            }
        }
        bounded.push(character);
    }

    let mut out = String::with_capacity(bounded.len());
    for character in bounded.chars() {
        if character.is_ascii_alphanumeric() {
            out.push(character.to_ascii_lowercase());
        } else if !out.ends_with('-') {
            out.push('-');
        }
    }
    out.trim_matches('-').to_owned()
}

/// Validate a store id, returning the pinned `invalid_store_id` diagnostic.
pub fn validate_store_id(id: &str) -> Result<(), ModelError> {
    if let Some(problem) = folder_style_name_problem(id, "Store id") {
        return Err(ModelError::new(
            "invalid_store_id",
            "store.id",
            problem,
            KEBAB_ID_FIX,
        ));
    }
    if !is_kebab_id(id) {
        return Err(ModelError::new(
            "invalid_store_id",
            "store.id",
            format!("Store id {KEBAB_ID_DESCRIPTION}"),
            KEBAB_ID_FIX,
        ));
    }
    Ok(())
}

/// Refuse to write a managed state file whose final component or managed
/// parent directory is a symlink, including a dangling one. Read-only
/// discovery keeps following links. The immediate parent is the state
/// directory (`stores`, `.openspec-store` or `worksets`); unrelated ancestor
/// aliases above it are not inspected.
pub fn assert_managed_path_not_symlink(
    path: &Path,
    target: &'static str,
) -> Result<(), ModelError> {
    if let Some(parent) = path.parent()
        && !parent.as_os_str().is_empty()
        && std::fs::symlink_metadata(parent).is_ok_and(|metadata| metadata.file_type().is_symlink())
    {
        return Err(ModelError::new(
            "unsafe_managed_path",
            target,
            format!(
                "Refusing to use {}: managed state directory is a symlink.",
                parent.display()
            ),
            "Replace it with a real directory or remove it.",
        ));
    }
    match std::fs::symlink_metadata(path) {
        Ok(metadata) if metadata.file_type().is_symlink() => Err(ModelError::new(
            "unsafe_managed_path",
            target,
            format!(
                "Refusing to use {}: managed state path is a symlink.",
                path.display()
            ),
            "Replace it with a regular file or remove it.",
        )),
        _ => Ok(()),
    }
}

/// A config-only root whose `store:` declaration makes it a pointer rather than
/// a store root of its own.
pub fn config_only_pointer_error(store_root: &Path) -> Option<ModelError> {
    let facts = root::pointer_root_facts(store_root);
    if facts.has_planning_shape || facts.pointer.file_path.is_none() {
        return None;
    }
    let file = facts.pointer.file_path.as_ref()?;
    if let Some(problem) = facts.pointer.malformed {
        let description = match problem {
            root::PointerMalformed::Unparseable => "the config file could not be read as YAML",
            root::PointerMalformed::NonString => "the store key must be a single store id string",
        };
        return Some(ModelError::new(
            "invalid_store_pointer",
            "store.pointer",
            format!(
                "The store declaration in {} is invalid ({}).",
                file.display(),
                description
            ),
            format!(
                "Fix or remove the store: line in {} before registering this path as a store.",
                file.display()
            ),
        ));
    }
    let value = facts.pointer.value?;
    Some(ModelError::new(
        "store_root_pointer_declared",
        "store.pointer",
        format!(
            "This repo's planning is externalized to store '{value}' ({}); it is not itself a store root.",
            file.display()
        ),
        "Register the checkout for the declared store, or remove the store: line first to convert this repo into a local store root.",
    ))
}

/// The pinned interactive predicate: `!json && stdin.isTTY`, `CI` absent and
/// `OPEN_SPEC_INTERACTIVE != "0"`.
pub fn host_prompt_would_occur(json: bool) -> bool {
    let ci_present = std::env::var_os("CI").is_some();
    let interactive_disabled = std::env::var_os("OPEN_SPEC_INTERACTIVE")
        .is_some_and(|value| value == std::ffi::OsStr::new("0"));
    !json && io::stdin().is_terminal() && !ci_present && !interactive_disabled
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StoreMetadata {
    id: String,
    remote: Option<String>,
}

impl StoreMetadata {
    pub fn new(id: impl Into<String>, remote: Option<String>) -> Self {
        Self {
            id: id.into(),
            remote,
        }
    }

    pub fn id(&self) -> &str {
        &self.id
    }

    pub fn remote(&self) -> Option<&str> {
        self.remote.as_deref()
    }

    pub fn to_canonical_yaml(&self) -> String {
        let mut emitter = Emitter::new();
        emitter.integer(0, "version", STORE_SCHEMA_VERSION);
        emitter.scalar(0, "id", &self.id);
        if let Some(remote) = &self.remote {
            emitter.scalar(0, "remote", remote);
        }
        emitter.finish()
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StoreBackend {
    local_path: String,
    remote: Option<String>,
    branch: Option<String>,
}

impl StoreBackend {
    pub fn git(
        local_path: impl Into<String>,
        remote: Option<String>,
        branch: Option<String>,
    ) -> Self {
        Self {
            local_path: local_path.into(),
            remote,
            branch,
        }
    }

    pub fn local_path(&self) -> &str {
        &self.local_path
    }

    pub fn remote(&self) -> Option<&str> {
        self.remote.as_deref()
    }

    pub fn branch(&self) -> Option<&str> {
        self.branch.as_deref()
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StoreRegistry {
    stores: BTreeMap<String, StoreBackend>,
}

impl StoreRegistry {
    pub fn empty() -> Self {
        Self {
            stores: BTreeMap::new(),
        }
    }

    pub fn get(&self, id: &str) -> Option<&StoreBackend> {
        self.stores.get(id)
    }

    pub fn insert(&mut self, id: String, backend: StoreBackend) {
        self.stores.insert(id, backend);
    }

    pub fn remove(&mut self, id: &str) -> Option<StoreBackend> {
        self.stores.remove(id)
    }

    #[allow(dead_code)]
    pub fn is_empty(&self) -> bool {
        self.stores.is_empty()
    }

    pub fn stores(&self) -> impl Iterator<Item = (&str, &StoreBackend)> {
        self.stores
            .iter()
            .map(|(id, backend)| (id.as_str(), backend))
    }

    pub fn to_canonical_yaml(&self) -> String {
        let mut emitter = Emitter::new();
        emitter.integer(0, "version", STORE_SCHEMA_VERSION);
        if self.stores.is_empty() {
            emitter.empty_mapping(0, "stores");
        } else {
            emitter.key(0, "stores");
            for (id, backend) in &self.stores {
                emitter.key(2, id);
                emitter.key(4, "backend");
                emitter.scalar(6, "type", "git");
                emitter.scalar(6, "local_path", &backend.local_path);
                if let Some(remote) = &backend.remote {
                    emitter.scalar(6, "remote", remote);
                }
                if let Some(branch) = &backend.branch {
                    emitter.scalar(6, "branch", branch);
                }
            }
        }
        emitter.finish()
    }
}

pub fn parse_store_metadata(source: &str) -> Result<StoreMetadata, ModelError> {
    let document =
        yaml::load_single_document(source).map_err(|error| invalid_metadata(error.detail()))?;
    let root = yaml::mapping(document.root(), "store metadata state").map_err(metadata_schema)?;
    yaml::only_keys(root, &["version", "id", "remote"], "store metadata state")
        .map_err(metadata_schema)?;

    let version = yaml::integer(
        yaml::required(root, "version").map_err(metadata_schema)?,
        "version",
    )
    .map_err(metadata_schema)?;
    if version != STORE_SCHEMA_VERSION {
        return Err(invalid_metadata(format!(
            "'version' must be {STORE_SCHEMA_VERSION}"
        )));
    }

    let id = yaml::string(yaml::required(root, "id").map_err(metadata_schema)?, "id")
        .map_err(metadata_schema)?;
    let remote = match yaml::optional_string(root, "remote").map_err(metadata_schema)? {
        Some("") => {
            return Err(invalid_metadata("'remote' must not be empty"));
        }
        Some(remote) => Some(remote.to_owned()),
        None => None,
    };

    validate_store_id(id)?;
    Ok(StoreMetadata {
        id: id.to_owned(),
        remote,
    })
}

pub fn parse_store_registry(
    source: &str,
    registry_path: &Path,
) -> Result<StoreRegistry, ModelError> {
    let schema = |error: yaml::SchemaError| invalid_registry(registry_path, error.message());
    let document = yaml::load_single_document(source)
        .map_err(|error| invalid_registry(registry_path, error.detail()))?;
    let root = yaml::mapping(document.root(), "store registry state").map_err(schema)?;
    yaml::only_keys(
        root,
        &["version", "stores", "repos"],
        "store registry state",
    )
    .map_err(schema)?;

    let version = yaml::integer(yaml::required(root, "version").map_err(schema)?, "version")
        .map_err(schema)?;
    if version != STORE_SCHEMA_VERSION {
        return Err(invalid_registry(
            registry_path,
            format!("'version' must be {STORE_SCHEMA_VERSION}"),
        ));
    }

    let stores =
        yaml::mapping(yaml::required(root, "stores").map_err(schema)?, "stores").map_err(schema)?;

    // Validate every entry shape before ids, matching upstream's schema pass.
    let mut parsed: Vec<(String, StoreBackend)> = Vec::new();
    for (key, value) in stores {
        let Some(id) = key.as_str() else {
            return Err(invalid_registry(
                registry_path,
                "stores contains a non-string key",
            ));
        };
        let label = format!("stores.{id}");
        let entry = yaml::mapping(value, &label).map_err(schema)?;
        yaml::only_keys(entry, &["backend"], &label).map_err(schema)?;

        let backend_label = format!("{label}.backend");
        let backend = yaml::mapping(
            yaml::required(entry, "backend").map_err(schema)?,
            &backend_label,
        )
        .map_err(schema)?;
        yaml::only_keys(
            backend,
            &["type", "local_path", "remote", "branch"],
            &backend_label,
        )
        .map_err(schema)?;

        let kind = yaml::string(yaml::required(backend, "type").map_err(schema)?, "type")
            .map_err(schema)?;
        if kind != "git" {
            return Err(invalid_registry(
                registry_path,
                format!("{backend_label}.type must be 'git'"),
            ));
        }

        let local_path = yaml::string(
            yaml::required(backend, "local_path").map_err(schema)?,
            "local_path",
        )
        .map_err(schema)?;
        if local_path.is_empty() {
            return Err(invalid_registry(
                registry_path,
                format!("{backend_label}.local_path must not be empty"),
            ));
        }

        let remote = optional_backend_string(backend, "remote", &backend_label, registry_path)?;
        let branch = optional_backend_string(backend, "branch", &backend_label, registry_path)?;
        parsed.push((
            id.to_owned(),
            StoreBackend {
                local_path: local_path.to_owned(),
                remote,
                branch,
            },
        ));
    }

    let mut entries = BTreeMap::new();
    for (id, backend) in parsed {
        if !is_kebab_id(&id) {
            return Err(invalid_registry_id(
                registry_path,
                format!("'{id}': {KEBAB_ID_DESCRIPTION}"),
            ));
        }
        entries.insert(id, backend);
    }
    Ok(StoreRegistry { stores: entries })
}

fn optional_backend_string(
    backend: &saphyr::MappingOwned,
    field: &str,
    label: &str,
    registry_path: &Path,
) -> Result<Option<String>, ModelError> {
    match yaml::optional_string(backend, field)
        .map_err(|error| invalid_registry(registry_path, error.message()))?
    {
        Some("") => Err(invalid_registry(
            registry_path,
            format!("{label}.{field} must not be empty"),
        )),
        Some(value) => Ok(Some(value.to_owned())),
        None => Ok(None),
    }
}

fn metadata_schema(error: yaml::SchemaError) -> ModelError {
    invalid_metadata(error.message())
}

fn invalid_metadata(detail: impl Into<String>) -> ModelError {
    ModelError::new(
        "invalid_store_metadata",
        "store.metadata",
        format!("Invalid store metadata state: {}", detail.into()),
        METADATA_FIX,
    )
}

fn invalid_registry(registry_path: &Path, detail: impl Into<String>) -> ModelError {
    ModelError::new(
        "invalid_store_registry",
        "store.registry",
        format!("Invalid store registry state: {}", detail.into()),
        format!("Repair or remove {}.", registry_path.display()),
    )
}

fn registry_io_error(registry_path: &Path, error: &io::Error) -> ModelError {
    ModelError::new(
        "store_registry_io",
        "store.registry",
        node_style_io_message(error, "open", registry_path),
        String::new(),
    )
}

fn invalid_registry_id(registry_path: &Path, detail: impl Into<String>) -> ModelError {
    ModelError::new(
        "invalid_store_registry",
        "store.registry",
        format!("Invalid store id: {}", detail.into()),
        format!("Repair or remove {}.", registry_path.display()),
    )
}

/// Why an optional metadata read failed. A schema/YAML problem is the pinned
/// `invalid_store_metadata` error; a raw I/O failure is deliberately distinct
/// so `store doctor` can use its non-StoreError `store_metadata_invalid`
/// fallback label.
#[derive(Debug)]
pub enum MetadataReadError {
    Parse(ModelError),
    Io(io::Error),
}

impl fmt::Display for MetadataReadError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Parse(error) => formatter.write_str(&error.message),
            Self::Io(error) => write!(formatter, "{error}"),
        }
    }
}

/// Read `<global data dir>/stores/registry.yaml`. A missing or non-regular
/// registry is the empty state; a present-but-unreadable or invalid one is the
/// store wrapper error.
pub fn read_store_registry(
    global_data_dir: Option<&Path>,
) -> Result<Option<StoreRegistry>, ModelError> {
    let Some(data_dir) = global_data_dir else {
        return Ok(None);
    };
    let path = store_registry_path(data_dir);
    let metadata = match std::fs::metadata(&path) {
        Ok(metadata) => metadata,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(_) => return Ok(None),
    };
    if !metadata.is_file() {
        return Ok(None);
    }
    let bytes = match std::fs::read(&path) {
        Ok(bytes) => bytes,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(registry_io_error(&path, &error)),
    };
    parse_store_registry(&String::from_utf8_lossy(&bytes), &path).map(Some)
}

/// Read metadata when present. A missing file is `Ok(None)`; every other read
/// failure is surfaced for the caller to classify.
pub fn read_optional_store_metadata(
    store_root: &Path,
) -> Result<Option<StoreMetadata>, MetadataReadError> {
    let path = store_metadata_path(store_root);
    let bytes = match std::fs::read(&path) {
        Ok(bytes) => bytes,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(MetadataReadError::Io(error)),
    };
    parse_store_metadata(&String::from_utf8_lossy(&bytes))
        .map(Some)
        .map_err(MetadataReadError::Parse)
}

#[cfg(test)]
mod tests {
    use super::*;

    const REGISTRY_PATH: &str = "/data/stores/registry.yaml";

    fn parse_registry(source: &str) -> Result<StoreRegistry, ModelError> {
        parse_store_registry(source, Path::new(REGISTRY_PATH))
    }

    fn yaml_string(value: &str) -> String {
        format!("version: 1\nid: acme\nremote: {value}\n")
    }

    #[test]
    fn kebab_ids() {
        for id in ["a", "acme", "team-1", "a1-b2"] {
            assert!(is_kebab_id(id), "id: {id}");
            assert!(validate_store_id(id).is_ok(), "id: {id}");
        }
        for id in [
            "",
            "Acme",
            "acme_store",
            "-acme",
            "acme-",
            "a--b",
            "acme/other",
        ] {
            assert!(!is_kebab_id(id), "id: {id}");
            assert!(validate_store_id(id).is_err(), "id: {id}");
        }
    }

    #[test]
    fn store_paths_are_lexical_joins() {
        assert_eq!(
            store_metadata_path(Path::new("/srv/store")),
            PathBuf::from("/srv/store/.openspec-store/store.yaml")
        );
        assert_eq!(
            store_registry_path(Path::new("/data/openspec")),
            PathBuf::from("/data/openspec/stores/registry.yaml")
        );
        assert_eq!(
            stores_dir(Path::new("relative/data")),
            PathBuf::from("relative/data/stores")
        );
    }

    #[test]
    fn metadata_canonical_bytes() {
        let metadata = parse_store_metadata("version: 1\nid: acme\n").expect("metadata");
        assert_eq!(metadata.id(), "acme");
        assert_eq!(metadata.remote(), None);
        assert_eq!(metadata.to_canonical_yaml(), "version: 1\nid: acme\n");

        let metadata =
            parse_store_metadata("version: 1\nid: acme\nremote: git@example.com:acme/specs.git\n")
                .expect("metadata");
        assert_eq!(metadata.remote(), Some("git@example.com:acme/specs.git"));
        assert_eq!(
            metadata.to_canonical_yaml(),
            "version: 1\nid: acme\nremote: git@example.com:acme/specs.git\n"
        );
    }

    #[test]
    fn metadata_quotes_unsafe_scalars() {
        let metadata = parse_store_metadata(&yaml_string("\"a: b\"")).expect("metadata");
        assert_eq!(metadata.remote(), Some("a: b"));
        assert_eq!(
            metadata.to_canonical_yaml(),
            "version: 1\nid: acme\nremote: \"a: b\"\n"
        );
    }

    #[test]
    fn metadata_rejects_invalid_documents() {
        for source in [
            "version: 1\nid: acme\nextra: true\n",
            "version: 2\nid: acme\n",
            "version: 1\n",
            "version: 1\nid: acme\nremote: \"\"\n",
            "version: 1\nid: acme\nremote: null\n",
            "version: true\nid: acme\n",
            "version: 1\nid: acme\nid: other\n",
            "id: acme\n",
        ] {
            let error = parse_store_metadata(source).expect_err(source);
            assert_eq!(error.code, "invalid_store_metadata", "source: {source}");
            assert_eq!(error.target, "store.metadata", "source: {source}");
            assert_eq!(error.fix, METADATA_FIX, "source: {source}");
        }
    }

    #[test]
    fn metadata_invalid_id_uses_the_id_diagnostic() {
        let error = parse_store_metadata("version: 1\nid: Acme\n").expect_err("id");
        assert_eq!(error.code, "invalid_store_id");
        assert_eq!(error.target, "store.id");
        assert_eq!(error.fix, KEBAB_ID_FIX);
        assert!(error.message.contains(KEBAB_ID_DESCRIPTION));
    }

    #[test]
    fn registry_canonical_bytes_sorts_and_keeps_optional_fields() {
        let registry = parse_registry(
            "version: 1\nstores:\n  zed:\n    backend:\n      type: git\n      local_path: /tmp/zed path\n  acme:\n    backend:\n      type: git\n      local_path: /tmp/acme\n      remote: https://example.com/acme.git\n      branch: main\n",
        )
        .expect("registry");
        assert_eq!(registry.stores().count(), 2);
        assert_eq!(
            registry.get("acme").and_then(StoreBackend::branch),
            Some("main")
        );
        assert_eq!(
            registry.to_canonical_yaml(),
            "version: 1\nstores:\n  acme:\n    backend:\n      type: git\n      local_path: /tmp/acme\n      remote: https://example.com/acme.git\n      branch: main\n  zed:\n    backend:\n      type: git\n      local_path: /tmp/zed path\n"
        );
    }

    #[test]
    fn empty_registry_is_an_empty_mapping() {
        let registry = parse_registry("version: 1\nstores: {}\n").expect("registry");
        assert!(registry.is_empty());
        assert_eq!(registry.to_canonical_yaml(), "version: 1\nstores: {}\n");
    }

    #[test]
    fn legacy_repos_is_tolerated_and_dropped() {
        let registry = parse_registry(
            "version: 1\nrepos:\n  old: anything\nstores:\n  acme:\n    backend:\n      type: git\n      local_path: /tmp/acme\n",
        )
        .expect("registry");
        let emitted = registry.to_canonical_yaml();
        assert!(!emitted.contains("repos"));
        assert_eq!(
            emitted,
            "version: 1\nstores:\n  acme:\n    backend:\n      type: git\n      local_path: /tmp/acme\n"
        );
    }

    #[test]
    fn registry_rejects_invalid_documents() {
        let cases = [
            "version: 1\nstores:\n  acme:\n    backend:\n      type: git\n      local_path: /tmp/acme\nextra: 1\n",
            "version: 1\nstores:\n  acme:\n    extra: 1\n    backend:\n      type: git\n      local_path: /tmp/acme\n",
            "version: 1\nstores:\n  acme:\n    backend:\n      type: hg\n      local_path: /tmp/acme\n",
            "version: 1\nstores:\n  acme:\n    backend:\n      type: git\n      local_path: \"\"\n",
            "version: 1\nstores:\n  acme:\n    backend:\n      type: git\n      local_path: /tmp/acme\n      remote: \"\"\n",
            "version: 1\nstores:\n  acme:\n    backend:\n      type: git\n      local_path: /tmp/acme\n      branch: \"\"\n",
            "version: 1\nstores:\n  Acme:\n    backend:\n      type: git\n      local_path: /tmp/acme\n",
            "version: 2\nstores: {}\n",
            "version: 1\nstores: []\n",
            "version: 1\n",
            "version: 1\nstores: {}\nstores: {}\n",
            "version: 1\nstores:\n  acme:\n    backend:\n      type: git\n      local_path: /tmp/acme\n      <<: {}\n",
        ];
        for source in cases {
            let error = parse_registry(source).expect_err(source);
            assert_eq!(error.code, "invalid_store_registry", "source: {source}");
            assert_eq!(error.target, "store.registry", "source: {source}");
            assert!(
                error.fix.ends_with("registry.yaml."),
                "source: {source}, fix: {}",
                error.fix
            );
        }
    }

    #[cfg(unix)]
    #[test]
    fn unreadable_registry_is_an_io_failure_not_an_invalid_state() {
        use std::os::unix::fs::PermissionsExt;

        let dir = std::env::temp_dir().join(format!(
            "pentapro-registry-io-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|duration| duration.as_nanos())
                .unwrap_or_default()
        ));
        let data = dir.join("data");
        let path = store_registry_path(&data);
        std::fs::create_dir_all(path.parent().expect("parent")).expect("registry dir");
        std::fs::write(&path, "version: 1\nstores: {}\n").expect("registry");
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o000))
            .expect("unreadable registry");

        let result = read_store_registry(Some(&data));
        let readable_as_privileged = std::fs::read(&path).is_ok();
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o644))
            .expect("restore registry");
        let _ = std::fs::remove_dir_all(&dir);
        if readable_as_privileged {
            return;
        }

        let error = result.expect_err("unreadable registry");
        assert_eq!(error.code, "store_registry_io");
        assert_eq!(
            error.message,
            format!("EACCES: permission denied, open '{}'", path.display())
        );
    }

    #[cfg(unix)]
    #[test]
    fn managed_parent_symlink_is_rejected_but_unrelated_ancestor_alias_is_not() {
        use std::os::unix::fs::symlink;

        let dir = std::env::temp_dir().join(format!(
            "pentapro-managed-parent-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|duration| duration.as_nanos())
                .unwrap_or_default()
        ));
        let real = dir.join("real");
        let stores = real.join("data/stores");
        std::fs::create_dir_all(&stores).expect("stores");
        let alias = dir.join("alias");
        symlink(&real, &alias).expect("ancestor alias");
        let path = alias.join("data/stores/registry.yaml");
        assert!(
            assert_managed_path_not_symlink(&path, "store.registry").is_ok(),
            "an unrelated ancestor alias must not be rejected"
        );

        let target = dir.join("target");
        std::fs::create_dir_all(&target).expect("target");
        std::fs::remove_dir(&stores).expect("stores");
        symlink(&target, &stores).expect("managed parent link");
        let error =
            assert_managed_path_not_symlink(&stores.join("registry.yaml"), "store.registry")
                .expect_err("parent link");
        assert_eq!(error.code, "unsafe_managed_path");
        assert_eq!(error.target, "store.registry");
        assert!(
            error
                .message
                .contains("managed state directory is a symlink")
        );

        std::fs::remove_file(&stores).expect("link");
        symlink(dir.join("missing"), &stores).expect("broken parent link");
        assert!(
            assert_managed_path_not_symlink(&stores.join("registry.yaml"), "store.registry")
                .is_err(),
            "a broken parent link must be rejected"
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn registry_non_kebab_id_reports_the_registry_wrapper() {
        let error = parse_registry(
            "version: 1\nstores:\n  Acme:\n    backend:\n      type: git\n      local_path: /tmp/acme\n",
        )
        .expect_err("id");
        assert_eq!(error.code, "invalid_store_registry");
        assert_eq!(error.target, "store.registry");
    }

    #[test]
    fn registry_duplicate_keys_are_rejected() {
        let error = parse_registry(
            "version: 1\nstores:\n  acme:\n    backend:\n      type: git\n      local_path: /a\n  acme:\n    backend:\n      type: git\n      local_path: /b\n",
        )
        .expect_err("duplicate");
        assert_eq!(error.code, "invalid_store_registry");
        assert!(error.message.contains("duplicated key") || error.message.contains("Invalid"));
    }
}
