//! Noninteractive `store setup`: plan, preflight, execute, commit and register.
//!
//! The command never prompts. When upstream would prompt (a TTY without
//! `--json`, with `CI` unset and `OPEN_SPEC_INTERACTIVE != "0"`), this adapter
//! refuses with `unsupported_interactive_mode` instead of auto-answering.

use super::{
    MetadataReadError, StoreBackend, StoreMetadata, StoreRegistry,
    inspect::{
        ARCHIVE_DIR, CHANGES_DIR, CONFIG_YAML, CONFIG_YML, OPENSPEC_DIR, SPECS_DIR,
        inspect_openspec_root,
    },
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
    fs::{self, OpenOptions},
    io::{self, IsTerminal, Write},
    path::{Component, Path, PathBuf},
};

const STORE_METADATA_FILE: &str = ".openspec-store/store.yaml";
const STORE_METADATA_DIR_ARTIFACT: &str = ".openspec-store/";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum PathKind {
    Missing,
    Directory,
    File,
    Other,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum CreatedPathKind {
    File,
    Directory,
}

#[derive(Debug, Clone)]
struct CreatedPath {
    relative_path: String,
    absolute_path: PathBuf,
    kind: CreatedPathKind,
}

struct SetupError {
    diagnostic: Diagnostic,
}

impl SetupError {
    fn new(
        code: &'static str,
        target: Option<&'static str>,
        message: impl Into<String>,
        fix: Option<String>,
    ) -> Self {
        Self {
            diagnostic: Diagnostic::error(code, target, message, fix),
        }
    }

    fn generic(message: impl Into<String>) -> Self {
        Self::new("store_error", None, message, None)
    }
}

impl From<ModelError> for SetupError {
    fn from(error: ModelError) -> Self {
        Self {
            diagnostic: Diagnostic::from_model(&error),
        }
    }
}

#[derive(Debug, Clone)]
struct SetupOptions {
    id: Option<String>,
    path: Option<String>,
    init_git: Option<bool>,
    remote: Option<String>,
    json: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum OptionParse {
    Help,
    Options,
    Unsupported,
}

#[derive(Debug, Clone)]
struct PreparedSetup {
    id: String,
    root: PathBuf,
    kind: PathKind,
    backend: Option<StoreBackend>,
    registry: Option<StoreRegistry>,
    remote: Option<String>,
}

struct SetupResult {
    id: String,
    root: PathBuf,
    metadata_path: PathBuf,
    registry_path: PathBuf,
    registered: bool,
    already_registered: bool,
    is_repository: bool,
    initialized: bool,
    committed: bool,
    created_files: Vec<String>,
    status: Vec<Diagnostic>,
    canonical_remote: Option<String>,
    observed_remote: Option<String>,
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
struct StoreSetupOutput {
    store: Option<StoreInfo>,
    registry: Option<RegistryInfo>,
    git: Option<GitInfo>,
    created_files: Vec<String>,
    status: Vec<Diagnostic>,
}

fn print_json<T: Serialize>(payload: &T) {
    match serde_json::to_string_pretty(payload) {
        Ok(text) => println!("{text}"),
        Err(_) => eprintln!("Error: could not serialize output"),
    }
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

fn id_required() -> SetupError {
    SetupError::new(
        "store_setup_id_required",
        Some("store.id"),
        "Pass a store name.",
        Some("openspec store setup <id> --path ~/openspec/<id> --json".to_owned()),
    )
}

fn path_required(id: &str) -> SetupError {
    SetupError::new(
        "store_setup_path_required",
        Some("store.root"),
        "Pass --path with the folder where this store should live.",
        Some(format!("openspec store setup {id} --path ~/openspec/{id}")),
    )
}

fn setup_cancelled() -> SetupError {
    SetupError::new(
        "store_setup_cancelled",
        Some("store.root"),
        "Store setup cancelled.",
        Some("Rerun setup when you are ready.".to_owned()),
    )
}

fn prompt_store_id() -> Result<String, interactive::PromptError> {
    interactive::required("Store name: ", |value| {
        validate_store_id(value).map_err(|error| error.message)
    })
}

fn prompt_store_path(id: &str) -> Result<String, interactive::PromptError> {
    interactive::with_default("Where should this store live?", &format!("~/openspec/{id}"))
}

fn parse_options(args: &[String]) -> (OptionParse, Option<SetupOptions>) {
    let mut options = SetupOptions {
        id: None,
        path: None,
        init_git: None,
        remote: None,
        json: false,
    };
    let mut index = 0;
    while index < args.len() {
        let argument = args[index].as_str();
        match argument {
            "--help" | "-h" => return (OptionParse::Help, None),
            "--json" if !options.json => options.json = true,
            "--init-git" if options.init_git.is_none() => options.init_git = Some(true),
            "--no-init-git" if options.init_git.is_none() => options.init_git = Some(false),
            "--path" if options.path.is_none() && index + 1 < args.len() => {
                options.path = Some(args[index + 1].clone());
                index += 1;
            }
            "--remote" if options.remote.is_none() && index + 1 < args.len() => {
                options.remote = Some(args[index + 1].clone());
                index += 1;
            }
            value if value.starts_with("--path=") && options.path.is_none() => {
                options.path = Some(value["--path=".len()..].to_owned());
            }
            value if value.starts_with("--remote=") && options.remote.is_none() => {
                options.remote = Some(value["--remote=".len()..].to_owned());
            }
            value if !value.starts_with('-') && options.id.is_none() => {
                options.id = Some(value.to_owned());
            }
            _ => return (OptionParse::Unsupported, None),
        }
        index += 1;
    }
    (OptionParse::Options, Some(options))
}

/// The precise upstream prompt predicate: `!json && stdin.isTTY`, `CI` absent
/// and `OPEN_SPEC_INTERACTIVE != "0"`.
fn interactive_prompt_would_occur(
    json: bool,
    stdin_is_terminal: bool,
    ci_present: bool,
    interactive_disabled: bool,
) -> bool {
    !json && stdin_is_terminal && !ci_present && !interactive_disabled
}

fn host_prompt_would_occur(json: bool) -> bool {
    let ci_present = std::env::var_os("CI").is_some();
    let interactive_disabled = std::env::var_os("OPEN_SPEC_INTERACTIVE")
        .is_some_and(|value| value == std::ffi::OsStr::new("0"));
    interactive_prompt_would_occur(
        json,
        io::stdin().is_terminal(),
        ci_present,
        interactive_disabled,
    )
}

fn render_error(json: bool, error: &SetupError, exit: i32) -> i32 {
    if json {
        print_json(&StoreSetupOutput {
            store: None,
            registry: None,
            git: None,
            created_files: Vec::new(),
            status: vec![error.diagnostic.clone()],
        });
    } else {
        eprintln!("Error: {}", error.diagnostic.message);
        if let Some(fix) = &error.diagnostic.fix {
            eprintln!("Fix: {fix}");
        }
    }
    exit
}

fn preflight_managed(prepared: &PreparedSetup) -> Result<(), SetupError> {
    if let Some(data_dir) = super::host_global_data_dir() {
        super::assert_managed_path_not_symlink(
            &super::store_registry_path(&data_dir),
            "store.registry",
        )
        .map_err(SetupError::from)?;
    }
    super::assert_managed_path_not_symlink(&store_metadata_path(&prepared.root), "store.metadata")
        .map_err(SetupError::from)?;
    Ok(())
}

fn confirm_setup(
    prepared: &PreparedSetup,
    init_git: bool,
) -> Result<bool, interactive::PromptError> {
    println!();
    println!("OpenSpec will create:");
    println!();
    println!("  Store: {}", prepared.id);
    println!("  Location: {}", format_path_for_human(&prepared.root));
    println!(
        "  Git: {}",
        if init_git {
            "initialized"
        } else {
            "not initialized"
        }
    );
    println!();
    interactive::confirm("Create this store?", true)
}

fn run_interactive(options: SetupOptions) -> i32 {
    let _guard = interactive::InterruptGuard::install();
    let id = match options.id.as_deref() {
        Some(id) => match validate_store_id(id) {
            Ok(()) => id.to_owned(),
            Err(error) => return render_error(false, &SetupError::from(error), 1),
        },
        None => match prompt_store_id() {
            Ok(id) => id,
            Err(error) => return interactive::cancellation_exit(error),
        },
    };
    let path = match options.path.clone() {
        Some(path) => path,
        None => match prompt_store_path(&id) {
            Ok(path) => path,
            Err(error) => return interactive::cancellation_exit(error),
        },
    };
    let prepared = match prepare(&id, Some(&path), options.remote.clone(), options.init_git) {
        Ok(prepared) => prepared,
        Err(error) => return render_error(false, &error, 1),
    };
    if let Err(error) = preflight_managed(&prepared) {
        return render_error(false, &error, 1);
    }
    let git_enabled = resolve_git_enabled(&prepared, options.init_git);
    match confirm_setup(&prepared, git_enabled) {
        Ok(true) => {}
        Ok(false) => return render_error(false, &setup_cancelled(), 1),
        Err(error) => return interactive::cancellation_exit(error),
    }
    match setup_prepared(prepared, git_enabled) {
        Ok(result) => render_success(false, &result),
        Err(error) => render_error(false, &error, 1),
    }
}

fn print_usage() {
    println!("Create and register a local store");
    println!();
    println!(
        "Usage: openspec store setup [id] --path <path> [--init-git|--no-init-git] [--remote <url>] [--json]"
    );
    println!();
    println!("Options:");
    println!("  --path <path>       Folder where the store should live");
    println!("  --init-git          Initialize a Git repository with an initial commit (default)");
    println!("  --no-init-git       Skip every Git action: no init, no initial commit");
    println!("  --remote <url>      Canonical clone source recorded in store.yaml");
    println!("  --json              Output as JSON");
    println!("  --help              Show this help");
}

pub fn run(args: &[String]) -> i32 {
    let (parse, options) = parse_options(args);
    match parse {
        OptionParse::Help => {
            print_usage();
            return 0;
        }
        OptionParse::Unsupported => {
            eprintln!("unsupported compatibility syntax");
            return 2;
        }
        OptionParse::Options => {}
    }
    let Some(options) = options else {
        eprintln!("unsupported compatibility syntax");
        return 2;
    };
    crate::compat::telemetry::begin_action("store:setup", options.json);
    if host_prompt_would_occur(options.json) {
        return run_interactive(options);
    }
    match execute(options.clone()) {
        Ok(result) => render_success(options.json, &result),
        Err(error) => render_error(options.json, &error, 1),
    }
}

fn execute(options: SetupOptions) -> Result<SetupResult, SetupError> {
    let Some(id) = options.id.clone() else {
        return Err(id_required());
    };
    if options.path.is_none() {
        return Err(path_required(&id));
    }
    validate_store_id(&id).map_err(SetupError::from)?;

    let prepared = prepare(
        &id,
        options.path.as_deref(),
        options.remote.clone(),
        options.init_git,
    )?;
    // Fail before creating artifacts or a commit when a managed parent is
    // already unsafe. The write paths keep the same check so a path that
    // becomes unsafe between preflight and write still fails late.
    preflight_managed(&prepared)?;
    let git_enabled = resolve_git_enabled(&prepared, options.init_git);
    setup_prepared(prepared, git_enabled)
}

fn resolve_setup_root(id: &str, input: Option<&str>) -> Result<PathBuf, SetupError> {
    let Some(input) = input else {
        return Err(path_required(id));
    };
    if input.trim().is_empty() {
        return Err(path_required(id));
    }
    let expanded = env::expand_user_path(&Env::capture(), input)
        .unwrap_or_else(|| PathBuf::from(input.trim()));
    Ok(root::resolve_lexical(&expanded))
}

fn path_not_directory(root: &Path) -> SetupError {
    SetupError::new(
        "store_setup_path_not_directory",
        Some("store.root"),
        format!("Store setup path is not a directory: {}", root.display()),
        Some("Choose an empty directory or an existing healthy OpenSpec root.".to_owned()),
    )
}

fn remote_empty() -> SetupError {
    SetupError::new(
        "store_remote_empty",
        Some("store.metadata"),
        "Store remote must not be empty when provided.",
        Some("Pass a clone URL: --remote <url>.".to_owned()),
    )
}

fn remote_requires_hand_edit(id: &str, root: &Path) -> SetupError {
    SetupError::new(
        "store_remote_requires_hand_edit",
        Some("store.metadata"),
        format!("Store '{id}' already has an identity file; --remote cannot change it."),
        Some(format!(
            "Edit {} and commit it.",
            store_metadata_path(root).display()
        )),
    )
}

fn metadata_io_error(root: &Path, error: io::Error) -> SetupError {
    SetupError::new(
        "invalid_store_metadata",
        Some("store.metadata"),
        node_style_io_message(&error, "open", &store_metadata_path(root)),
        Some(format!("Repair {}.", store_metadata_path(root).display())),
    )
}

fn read_metadata_for_setup(root: &Path) -> Result<Option<StoreMetadata>, SetupError> {
    match read_optional_store_metadata(root) {
        Ok(metadata) => Ok(metadata),
        Err(MetadataReadError::Parse(error)) => Err(SetupError::from(error)),
        Err(MetadataReadError::Io(error)) => Err(metadata_io_error(root, error)),
    }
}

/// A real planning-shaped root may carry a `store:` pointer (it is ignored). A
/// config-only pointer declaration is not a store root and must not be
/// converted.
fn assert_not_config_only_pointer_root(root: &Path) -> Result<(), SetupError> {
    match super::config_only_pointer_error(root) {
        Some(error) => Err(SetupError::from(error)),
        None => Ok(()),
    }
}

fn is_directory_empty(directory: &Path) -> Result<bool, SetupError> {
    fs::read_dir(directory)
        .map(|mut entries| entries.next().is_none())
        .map_err(|error| {
            SetupError::generic(format!("Could not read {}: {error}", directory.display()))
        })
}

fn is_git_only_directory(root: &Path) -> Result<bool, SetupError> {
    let entries = fs::read_dir(root)
        .map_err(|error| {
            SetupError::generic(format!("Could not read {}: {error}", root.display()))
        })?
        .collect::<Result<Vec<_>, _>>()
        .map_err(|error| {
            SetupError::generic(format!("Could not read {}: {error}", root.display()))
        })?;
    Ok(entries.len() == 1
        && entries[0].file_name() == ".git"
        && git::is_git_repository_at_root(root))
}

fn canonicalize_existing(path: &Path) -> PathBuf {
    fs::canonicalize(path).unwrap_or_else(|_| root::resolve_lexical(path))
}

fn resolve_backend_with_observed_origin(root: &Path) -> StoreBackend {
    let observed = if git::is_git_repository_at_root(root) {
        git::origin_url(root)
    } else {
        None
    };
    StoreBackend::git(
        canonicalize_existing(root).to_string_lossy().into_owned(),
        observed,
        None,
    )
}

fn missing_backend(root: &Path) -> StoreBackend {
    StoreBackend::git(
        canonicalize_existing(root).to_string_lossy().into_owned(),
        None,
        None,
    )
}

fn nearest_existing_directory(target: &Path) -> Option<PathBuf> {
    let mut current = root::resolve_lexical(target);
    loop {
        match fs::metadata(&current) {
            Ok(metadata) if metadata.is_dir() => return Some(current),
            Ok(_) => return None,
            Err(error) if error.kind() == io::ErrorKind::NotFound => {
                let parent = current.parent()?.to_path_buf();
                if parent == current {
                    return None;
                }
                current = parent;
            }
            Err(_) => return None,
        }
    }
}

fn find_containing_git_repository_root(store_root: &Path) -> Option<PathBuf> {
    let resolved = root::resolve_lexical(store_root);
    let nearest_parent = nearest_existing_directory(resolved.parent()?)?;
    let canonical_parent = canonicalize_existing(&nearest_parent);
    let relative = resolved.strip_prefix(&nearest_parent).ok()?;
    let comparable = canonical_parent.join(relative);

    let contains_store = |git_root: &Path| -> Option<PathBuf> {
        let canonical_git = canonicalize_existing(git_root);
        let relative = comparable.strip_prefix(&canonical_git).ok()?;
        if relative.as_os_str().is_empty()
            || relative
                .components()
                .any(|component| matches!(component, Component::ParentDir))
        {
            return None;
        }
        Some(canonical_git)
    };

    if let Some(top) = git::top_level(&nearest_parent) {
        return contains_store(Path::new(&top));
    }

    let mut current = nearest_parent;
    loop {
        if git::is_git_repository_at_root(&current)
            && let Some(git_root) = contains_store(&current)
        {
            return Some(git_root);
        }
        let parent = current.parent()?.to_path_buf();
        if parent == current {
            return None;
        }
        current = parent;
    }
}

fn assert_setup_path_is_not_nested(
    store_root: &Path,
    allow_inside_git_repository: bool,
) -> Result<(), SetupError> {
    if allow_inside_git_repository {
        return Ok(());
    }
    let Some(git_root) = find_containing_git_repository_root(store_root) else {
        return Ok(());
    };
    Err(SetupError::new(
        "store_setup_inside_git_repo",
        Some("store.root"),
        format!(
            "Store setup path is inside another Git repository: {}",
            git_root.display()
        ),
        Some("Choose a path outside that Git repository.".to_owned()),
    ))
}

fn prepare(
    id: &str,
    input_path: Option<&str>,
    remote: Option<String>,
    init_git: Option<bool>,
) -> Result<PreparedSetup, SetupError> {
    if remote.as_deref() == Some("") {
        return Err(remote_empty());
    }
    let store_root = resolve_setup_root(id, input_path)?;
    let kind = path_kind(&store_root);
    if kind == PathKind::File || kind == PathKind::Other {
        return Err(path_not_directory(&store_root));
    }
    assert_setup_path_is_not_nested(&store_root, init_git == Some(false))?;

    let mut backend = None;
    if kind == PathKind::Directory {
        assert_not_config_only_pointer_root(&store_root)?;
        if let Some(metadata) = read_metadata_for_setup(&store_root)? {
            if metadata.id() != id {
                return Err(SetupError::new(
                    "store_metadata_id_mismatch",
                    Some("store.metadata"),
                    format!(
                        "Store metadata id '{}' does not match requested id '{id}'.",
                        metadata.id()
                    ),
                    Some(format!(
                        "Use id '{}' or choose a different setup path.",
                        metadata.id()
                    )),
                ));
            }
            if remote.is_some() {
                return Err(remote_requires_hand_edit(id, &store_root));
            }
        } else {
            let healthy = inspect_openspec_root(&store_root).healthy;
            let safe_fresh =
                is_directory_empty(&store_root)? || is_git_only_directory(&store_root)?;
            if !healthy && !safe_fresh {
                return Err(SetupError::new(
                    "store_setup_non_empty_directory",
                    Some("store.root"),
                    "Store setup does not support initializing a non-empty folder that is not a healthy OpenSpec root.",
                    Some(
                        "Choose an empty folder, a Git-only folder, or an existing healthy OpenSpec root."
                            .to_owned(),
                    ),
                ));
            }
        }
        backend = Some(resolve_backend_with_observed_origin(&store_root));
    }

    let registry =
        read_store_registry(super::host_global_data_dir().as_deref()).map_err(SetupError::from)?;
    let conflict_backend = backend
        .clone()
        .unwrap_or_else(|| missing_backend(&store_root));
    registry::assert_no_conflict(registry.as_ref(), id, &conflict_backend)
        .map_err(SetupError::from)?;

    Ok(PreparedSetup {
        id: id.to_owned(),
        root: store_root,
        kind,
        backend,
        registry,
        remote,
    })
}

fn normalized_registry_path(path: &Path) -> PathBuf {
    fs::canonicalize(path).unwrap_or_else(|_| root::resolve_lexical(path))
}

fn is_registered_at_path(registry: Option<&StoreRegistry>, id: &str, store_root: &Path) -> bool {
    registry
        .and_then(|registry| registry.get(id))
        .is_some_and(|backend| {
            normalized_registry_path(Path::new(backend.local_path()))
                == normalized_registry_path(store_root)
        })
}

fn resolve_git_enabled(prepared: &PreparedSetup, explicit: Option<bool>) -> bool {
    explicit.unwrap_or_else(|| {
        !is_registered_at_path(prepared.registry.as_ref(), &prepared.id, &prepared.root)
    })
}

fn default_config_template() -> &'static str {
    const TEMPLATE: &str = "schema: spec-driven\n\n# Project context (optional)\n# Add only constraints that should guide OpenSpec artifacts and workflows.\n# Include constraints an agent cannot infer by reading the code.\n# Keep general project documentation and discoverable codebase facts out.\n# Example:\n#   context: |\n#     Designs and tasks must cover Windows, macOS, and Linux\n#     Write all artifacts in Spanish\n\n# Per-artifact rules (optional)\n# Add custom rules for specific artifacts.\n# Example:\n#   rules:\n#     proposal:\n#       - Keep proposals under 500 words\n#       - Always state what is out of scope\n#     tasks:\n#       - Break tasks into chunks of max 2 hours\n\n# Per-operation guidance (optional)\n# Add advisory guidance for how apply and archive work should be conducted.\n# This is separate from artifact rules above.\n# Example:\n#   operations:\n#     apply:\n#       guidance:\n#         - Keep test summaries concise\n#     archive:\n#       guidance:\n#         - Summarize the archive outcome before finishing\n";
    TEMPLATE
}

fn ensure_directory(
    root: &Path,
    relative: &str,
    ledger: &mut Vec<CreatedPath>,
) -> Result<(), SetupError> {
    let absolute = root.join(relative);
    match path_kind(&absolute) {
        PathKind::Directory => Ok(()),
        PathKind::Missing => {
            fs::create_dir_all(&absolute).map_err(|error| {
                SetupError::generic(format!("Could not create {}/: {error}", relative))
            })?;
            ledger.push(CreatedPath {
                relative_path: format!("{relative}/"),
                absolute_path: absolute,
                kind: CreatedPathKind::Directory,
            });
            Ok(())
        }
        _ => Err(SetupError::generic(format!(
            "{relative}/ exists but is not a directory."
        ))),
    }
}

fn write_new_file(path: &Path, bytes: &[u8]) -> Result<bool, SetupError> {
    match OpenOptions::new().write(true).create_new(true).open(path) {
        Ok(mut file) => {
            if let Err(error) = file.write_all(bytes) {
                drop(file);
                let _ = fs::remove_file(path);
                return Err(SetupError::generic(format!(
                    "Could not write {}: {error}",
                    path.display()
                )));
            }
            Ok(true)
        }
        Err(error) if error.kind() == io::ErrorKind::AlreadyExists => Ok(false),
        Err(error) => Err(SetupError::generic(format!(
            "Could not write {}: {error}",
            path.display()
        ))),
    }
}

fn ensure_default_config(root: &Path, ledger: &mut Vec<CreatedPath>) -> Result<(), SetupError> {
    let yaml = root.join(CONFIG_YAML);
    let yml = root.join(CONFIG_YML);
    let yaml_kind = path_kind(&yaml);
    let yml_kind = path_kind(&yml);
    if yaml_kind == PathKind::File || yml_kind == PathKind::File {
        return Ok(());
    }
    if yaml_kind != PathKind::Missing || yml_kind != PathKind::Missing {
        return Err(SetupError::generic(
            "OpenSpec config path exists but is not a file.".to_owned(),
        ));
    }
    if write_new_file(&yaml, default_config_template().as_bytes())? {
        ledger.push(CreatedPath {
            relative_path: CONFIG_YAML.to_owned(),
            absolute_path: yaml,
            kind: CreatedPathKind::File,
        });
    }
    Ok(())
}

fn ensure_directory_anchor(
    root: &Path,
    relative_dir: &str,
    ledger: &mut Vec<CreatedPath>,
) -> Result<(), SetupError> {
    let directory = root.join(relative_dir);
    let mut entries = fs::read_dir(&directory)
        .map_err(|error| SetupError::generic(format!("Could not read {relative_dir}/: {error}")))?;
    if entries.next().is_some() {
        return Ok(());
    }
    let relative = format!("{relative_dir}/.gitkeep");
    let absolute = directory.join(".gitkeep");
    if write_new_file(&absolute, b"")? {
        ledger.push(CreatedPath {
            relative_path: relative,
            absolute_path: absolute,
            kind: CreatedPathKind::File,
        });
    }
    Ok(())
}

fn ensure_openspec_root(
    root: &Path,
    kind: PathKind,
    anchor_empty_directories: bool,
    ledger: &mut Vec<CreatedPath>,
) -> Result<Vec<String>, SetupError> {
    if kind == PathKind::Missing {
        fs::create_dir_all(root).map_err(|error| {
            SetupError::generic(format!("Could not create {}: {error}", root.display()))
        })?;
    } else if path_kind(root) != PathKind::Directory {
        return Err(SetupError::generic("Store root is not a directory."));
    }

    let start = ledger.len();
    ensure_directory(root, OPENSPEC_DIR, ledger)?;
    ensure_directory(root, SPECS_DIR, ledger)?;
    ensure_directory(root, CHANGES_DIR, ledger)?;
    ensure_directory(root, ARCHIVE_DIR, ledger)?;
    ensure_default_config(root, ledger)?;
    if anchor_empty_directories {
        for relative in [SPECS_DIR, ARCHIVE_DIR] {
            ensure_directory_anchor(root, relative, ledger)?;
        }
    }

    Ok(ledger[start..]
        .iter()
        .map(|entry| entry.relative_path.clone())
        .collect())
}

fn write_metadata(
    root: &Path,
    id: &str,
    remote: Option<&str>,
    ledger: &mut Vec<CreatedPath>,
    artifacts: &mut Vec<String>,
) -> Result<(), SetupError> {
    let directory = store_metadata_dir(root);
    let path = store_metadata_path(root);
    super::assert_managed_path_not_symlink(&path, "store.metadata").map_err(SetupError::from)?;
    let directory_missing = !directory.is_dir();
    fs::create_dir_all(&directory).map_err(|error| {
        SetupError::generic(format!("Could not create {}: {error}", directory.display()))
    })?;
    let metadata = StoreMetadata::new(id, remote.map(str::to_owned));
    if directory_missing {
        ledger.push(CreatedPath {
            relative_path: STORE_METADATA_DIR_ARTIFACT.to_owned(),
            absolute_path: directory,
            kind: CreatedPathKind::Directory,
        });
    }
    if write_new_file(&path, metadata.to_canonical_yaml().as_bytes())? {
        ledger.push(CreatedPath {
            relative_path: STORE_METADATA_FILE.to_owned(),
            absolute_path: path,
            kind: CreatedPathKind::File,
        });
        artifacts.push(STORE_METADATA_FILE.to_owned());
    }
    Ok(())
}

fn rollback_created_paths(paths: &[CreatedPath]) {
    for entry in paths.iter().rev() {
        match entry.kind {
            CreatedPathKind::File => {
                let _ = fs::remove_file(&entry.absolute_path);
            }
            CreatedPathKind::Directory => {
                let _ = fs::remove_dir(&entry.absolute_path);
            }
        }
    }
}

fn git_identity_error(error: git::GitIdentityError) -> SetupError {
    match error {
        git::GitIdentityError::Missing => SetupError::new(
            "store_git_init_failed",
            Some("store.git"),
            "Git is not available, so setup cannot create the initial store commit.",
            Some("Install Git or rerun setup with --no-init-git.".to_owned()),
        ),
        git::GitIdentityError::Unusable => SetupError::new(
            "store_git_identity_missing",
            Some("store.git"),
            "No usable Git commit identity is configured, so setup cannot create the initial store commit.",
            Some(
                "Run git config --global user.name \"Your Name\" and git config --global user.email \"you@example.com\", or rerun setup with --no-init-git."
                    .to_owned(),
            ),
        ),
    }
}

fn git_init_error(error: git::GitWriteError) -> SetupError {
    SetupError::new(
        "store_git_init_failed",
        Some("store.git"),
        format!("Failed to initialize Git repository: {}", error.message()),
        Some("Install Git or rerun setup with --no-init-git.".to_owned()),
    )
}

fn git_commit_error(error: git::GitWriteError) -> SetupError {
    SetupError::new(
        "store_git_commit_failed",
        Some("store.git"),
        format!(
            "Failed to create the initial store commit: {}",
            error.message()
        ),
        Some("Commit the created files manually, or rerun setup with --no-init-git.".to_owned()),
    )
}

fn setup_prepared(prepared: PreparedSetup, git_enabled: bool) -> Result<SetupResult, SetupError> {
    if prepared.kind == PathKind::Missing && prepared.root.exists() {
        return Err(SetupError::new(
            "store_setup_path_changed",
            Some("store.root"),
            format!(
                "The path {} was created while setup was waiting for confirmation.",
                prepared.root.display()
            ),
            Some("Rerun openspec store setup to re-evaluate the directory.".to_owned()),
        ));
    }

    let already_registered_here =
        is_registered_at_path(prepared.registry.as_ref(), &prepared.id, &prepared.root);
    let repo_existed = git::is_git_repository_at_root(&prepared.root);

    if git_enabled {
        let probe_cwd = nearest_existing_directory(&prepared.root)
            .or_else(|| std::env::current_dir().ok())
            .unwrap_or_else(|| PathBuf::from("."));
        git::assert_commit_identity(&probe_cwd).map_err(git_identity_error)?;
    }

    let mut created_files = Vec::new();
    let mut created_paths = Vec::new();
    let mut git_initialized = false;
    let mut committed = false;

    let result = (|| -> Result<SetupResult, SetupError> {
        let artifacts = ensure_openspec_root(
            &prepared.root,
            prepared.kind,
            !already_registered_here,
            &mut created_paths,
        )?;
        created_files.extend(artifacts);

        let backend = prepared
            .backend
            .clone()
            .unwrap_or_else(|| resolve_backend_with_observed_origin(&prepared.root));
        registry::assert_no_conflict(prepared.registry.as_ref(), &prepared.id, &backend)
            .map_err(SetupError::from)?;

        let existing_metadata = read_metadata_for_setup(&prepared.root)?;
        if existing_metadata.is_some() && prepared.remote.is_some() {
            return Err(remote_requires_hand_edit(&prepared.id, &prepared.root));
        }
        let canonical_remote = prepared.remote.clone().or_else(|| {
            existing_metadata
                .as_ref()
                .and_then(|metadata| metadata.remote().map(str::to_owned))
        });
        if existing_metadata.is_none() {
            write_metadata(
                &prepared.root,
                &prepared.id,
                prepared.remote.as_deref(),
                &mut created_paths,
                &mut created_files,
            )?;
        }

        git_initialized = if git_enabled {
            git::init_repository(&prepared.root).map_err(git_init_error)?
        } else {
            false
        };
        let is_repository = git_initialized || repo_existed;
        let commit_pathspecs: Vec<String> = if git_initialized {
            vec![OPENSPEC_DIR.to_owned(), ".openspec-store".to_owned()]
        } else {
            created_paths
                .iter()
                .filter(|entry| entry.kind == CreatedPathKind::File)
                .map(|entry| entry.relative_path.clone())
                .collect()
        };
        committed = if git_enabled && is_repository {
            git::commit_store_files(&prepared.root, &prepared.id, &commit_pathspecs)
                .map_err(git_commit_error)?
        } else {
            false
        };

        let data_dir = super::host_global_data_dir().ok_or_else(|| {
            SetupError::new(
                "store_error",
                Some("store.registry"),
                "Could not resolve the global data directory for the store registry.",
                Some("Set HOME or XDG_DATA_HOME and rerun setup.".to_owned()),
            )
        })?;
        let registration = registry::commit_registration(&data_dir, &prepared.id, &backend)
            .map_err(SetupError::from)?;

        let status = if registration.already_registered && created_files.is_empty() {
            vec![Diagnostic {
                severity: Severity::Info,
                code: "store_already_registered",
                message: format!(
                    "Store '{}' is already registered at this path.",
                    prepared.id
                ),
                target: Some("store.registry"),
                fix: None,
            }]
        } else {
            Vec::new()
        };

        Ok(SetupResult {
            id: prepared.id.clone(),
            root: registration.store_root.clone(),
            metadata_path: store_metadata_path(&registration.store_root),
            registry_path: registration.path,
            registered: registration.registered,
            already_registered: registration.already_registered,
            is_repository,
            initialized: git_initialized,
            committed,
            created_files,
            status,
            canonical_remote,
            observed_remote: backend.remote().map(str::to_owned),
        })
    })();

    match result {
        Ok(result) => Ok(result),
        Err(error) => {
            if committed {
                return Err(error);
            }
            rollback_created_paths(&created_paths);
            if git_initialized {
                let _ = fs::remove_dir_all(prepared.root.join(".git"));
            }
            if prepared.kind == PathKind::Missing {
                let _ = fs::remove_dir(&prepared.root);
            }
            Err(error)
        }
    }
}

pub(crate) fn format_path_for_human(path: &Path) -> String {
    let Some(home) = Env::capture().home else {
        return path.display().to_string();
    };
    let home = root::resolve_lexical(&home);
    let target = root::resolve_lexical(path);
    if target == home {
        return "~".to_owned();
    }
    if let Ok(relative) = target.strip_prefix(&home) {
        return format!("~{}{}", std::path::MAIN_SEPARATOR, relative.display());
    }
    target.display().to_string()
}

fn render_success(json: bool, result: &SetupResult) -> i32 {
    if json {
        print_json(&StoreSetupOutput {
            store: Some(StoreInfo {
                id: result.id.clone(),
                root: result.root.display().to_string(),
                metadata_path: result.metadata_path.display().to_string(),
            }),
            registry: Some(RegistryInfo {
                path: result.registry_path.display().to_string(),
                registered: result.registered,
                already_registered: result.already_registered,
            }),
            git: Some(GitInfo {
                is_repository: result.is_repository,
                initialized: result.initialized,
                committed: result.committed,
            }),
            created_files: result.created_files.clone(),
            status: result.status.clone(),
        });
        return 0;
    }

    println!("Store ready: {}", result.id);
    println!("Location: {}", format_path_for_human(&result.root));
    println!("OpenSpec root: ready");
    println!(
        "Registry: {}",
        if result.already_registered {
            "already registered"
        } else {
            "registered"
        }
    );
    for status in &result.status {
        let label = if matches!(status.severity, Severity::Error) {
            "Issue"
        } else {
            "Note"
        };
        println!("{label}: {}", status.message);
    }
    println!();
    println!("Next: run normal OpenSpec commands against this store, for example:");
    println!("  openspec new change <change-id> --store {}", result.id);
    if result.is_repository {
        let share_remote = result
            .canonical_remote
            .as_deref()
            .or(result.observed_remote.as_deref());
        match share_remote {
            Some(remote) => println!(
                "Share it: teammates clone {remote} and run openspec store register <path>."
            ),
            None => println!("Share this store by committing and pushing it like any Git repo."),
        }
    }
    0
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::process::Command;

    #[test]
    fn interactive_predicate_matches_the_pinned_precedence() {
        assert!(interactive_prompt_would_occur(false, true, false, false));
        assert!(!interactive_prompt_would_occur(true, true, false, false));
        assert!(!interactive_prompt_would_occur(false, false, false, false));
        assert!(!interactive_prompt_would_occur(false, true, true, false));
        assert!(!interactive_prompt_would_occur(false, true, false, true));
    }

    #[test]
    fn config_template_is_the_pinned_commented_shape() {
        let template = default_config_template();
        assert!(template.starts_with("schema: spec-driven\n\n# Project context (optional)\n"));
        assert!(template.contains("# Per-operation guidance (optional)\n"));
        assert!(template.ends_with("Summarize the archive outcome before finishing\n"));
        assert!(!template.contains('\r'));
    }

    #[test]
    fn parse_options_accepts_the_supported_subset() {
        let args: Vec<String> = [
            "acme",
            "--path",
            "~/stores/acme",
            "--no-init-git",
            "--remote",
            "https://example.test/acme.git",
            "--json",
        ]
        .into_iter()
        .map(str::to_owned)
        .collect();
        let (parse, options) = parse_options(&args);
        assert_eq!(parse, OptionParse::Options);
        let options = options.expect("options");
        assert_eq!(options.id.as_deref(), Some("acme"));
        assert_eq!(options.path.as_deref(), Some("~/stores/acme"));
        assert_eq!(options.init_git, Some(false));
        assert_eq!(
            options.remote.as_deref(),
            Some("https://example.test/acme.git")
        );
        assert!(options.json);
    }

    #[test]
    fn human_path_uses_tilde_for_the_home_tree() {
        let home = Env::capture().home;
        if let Some(home) = home {
            let nested = home.join("openspec").join("team");
            assert_eq!(
                format_path_for_human(&nested),
                format!(
                    "~{}{}",
                    std::path::MAIN_SEPARATOR,
                    nested.strip_prefix(home).expect("under home").display()
                )
            );
        }
    }

    #[test]
    fn execute_refuses_a_path_that_appeared_after_planning() {
        let temp = std::env::temp_dir().join(format!(
            "pentapro-setup-changed-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|value| value.as_nanos())
                .unwrap_or_default()
        ));
        let root = temp.join("appeared");
        fs::create_dir_all(&root).expect("root");
        let prepared = PreparedSetup {
            id: "acme".to_owned(),
            root,
            kind: PathKind::Missing,
            backend: None,
            registry: None,
            remote: None,
        };
        let error = setup_prepared(prepared, false).err().expect("changed");
        assert_eq!(error.diagnostic.code, "store_setup_path_changed");
        let _ = fs::remove_dir_all(&temp);
    }

    #[test]
    fn nested_repository_guard_ignores_the_repository_root_itself() {
        let temp = std::env::temp_dir().join(format!(
            "pentapro-setup-nested-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|value| value.as_nanos())
                .unwrap_or_default()
        ));
        let repo = temp.join("repo");
        fs::create_dir_all(repo.join("child")).expect("repo");
        let init = Command::new("git")
            .arg("init")
            .arg("-q")
            .arg(&repo)
            .status()
            .expect("git");
        if !init.success() {
            let _ = fs::remove_dir_all(&temp);
            return;
        }
        assert_eq!(find_containing_git_repository_root(&repo), None);
        assert!(find_containing_git_repository_root(&repo.join("child")).is_some());
        let _ = fs::remove_dir_all(&temp);
    }
}
