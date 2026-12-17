//! OpenSpec 2.4.1 preset collections and change preset loading.
//!
//! Local collections are read fresh on every command. Repository-backed links
//! resolve to downloaded commit directories under the global data directory;
//! implicit preparation downloads missing commits through the user's Git.

use crate::compat::{
    preset_download,
    project_config::{
        self, LifecycleConfig, LifecycleRead, MAX_CONTEXT_SIZE, OperationsConfig, ProjectConfig,
    },
    root::{self, ResolvedRoot},
    view, yaml,
};
use regex::Regex;
use saphyr::{LoadableYamlNode, MarkedYamlOwned, ScalarOwned, YamlDataOwned, YamlOwned};
use std::{
    collections::{BTreeMap, HashSet},
    fs,
    path::{Component, Path, PathBuf},
    sync::OnceLock,
};

pub const PRESET_FIELDS: [&str; 5] = ["schema", "context", "rules", "operations", "lifecycle"];

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PresetError {
    pub code: &'static str,
    pub target: Option<String>,
    pub message: String,
    pub fix: Option<String>,
}

impl PresetError {
    pub fn new(
        code: &'static str,
        target: Option<&str>,
        message: impl Into<String>,
        fix: Option<String>,
    ) -> Self {
        Self {
            code,
            target: target.map(str::to_owned),
            message: message.into(),
            fix,
        }
    }

    pub fn diagnostic(&self) -> crate::compat::diagnostic::StatusEntry {
        crate::compat::diagnostic::StatusEntry::error(
            self.code,
            self.message.clone(),
            self.target.clone(),
            self.fix.clone(),
            None,
        )
    }
}

impl std::fmt::Display for PresetError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(&self.message)
    }
}

impl std::error::Error for PresetError {}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PresetLink {
    Repo {
        repo: String,
        sha: String,
        use_: Vec<String>,
    },
    Folder {
        /// The path as written in config.yaml, already resolved to an absolute
        /// path for the current platform (or preserved verbatim when it is an
        /// absolute path from another platform).
        path: String,
        use_: Vec<String>,
    },
}

impl PresetLink {
    pub fn names(&self) -> &[String] {
        match self {
            Self::Repo { use_, .. } | Self::Folder { use_, .. } => use_,
        }
    }

    pub fn collection_name(&self) -> &str {
        match self {
            Self::Repo { repo, .. } => repo,
            Self::Folder { path, .. } => path,
        }
    }

    pub fn is_repo(&self) -> bool {
        matches!(self, Self::Repo { .. })
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PresetCollection {
    pub name: String,
    pub dir: PathBuf,
    pub downloaded: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PresetSchema {
    pub name: String,
    pub dir: PathBuf,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PresetSettings {
    pub schema: Option<String>,
    pub context: Option<String>,
    pub rules: BTreeMap<String, Vec<String>>,
    pub operations: OperationsConfig,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Preset {
    pub name: String,
    pub file_path: PathBuf,
    pub collection: PresetCollection,
    pub schema: PresetSchema,
    pub settings: PresetSettings,
}

pub fn is_kebab_id(value: &str) -> bool {
    project_config::is_kebab_id(value)
}

pub fn builtin_schema_dir(name: &str) -> Option<PathBuf> {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("src/compat/schema/assets");
    let dir = root.join(name);
    (dir.join("schema.yaml").is_file()).then_some(dir)
}

fn lexical_absolute(path: &Path) -> PathBuf {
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
                normalized.pop();
            }
            other => normalized.push(other.as_os_str()),
        }
    }
    normalized
}

fn canonicalize_potential(path: &Path) -> Result<PathBuf, std::io::Error> {
    let mut existing = lexical_absolute(path);
    let mut missing: Vec<std::ffi::OsString> = Vec::new();
    loop {
        match fs::symlink_metadata(&existing) {
            Ok(metadata) => {
                if metadata.file_type().is_symlink() && fs::metadata(&existing).is_err() {
                    return Err(std::io::Error::new(
                        std::io::ErrorKind::NotFound,
                        format!(
                            "Cannot verify dangling symbolic link: {}",
                            existing.display()
                        ),
                    ));
                }
                let canonical = fs::canonicalize(&existing).unwrap_or(existing.clone());
                let mut result = canonical;
                for segment in missing.iter().rev() {
                    result.push(segment);
                }
                return Ok(result);
            }
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                let Some(name) = existing.file_name().map(|name| name.to_os_string()) else {
                    return Ok(existing);
                };
                missing.push(name);
                let Some(parent) = existing.parent().map(Path::to_path_buf) else {
                    return Ok(existing);
                };
                existing = parent;
            }
            Err(error) => return Err(error),
        }
    }
}

fn is_within(allowed: &Path, target: &Path) -> bool {
    target.starts_with(allowed)
}

/// Refuses a target that leaves an allowed directory, including through an
/// existing symlink, resolving missing suffixes from the nearest ancestor.
pub fn assert_path_within(allowed: &Path, target: &Path) -> Result<(), String> {
    let allowed_lex = lexical_absolute(allowed);
    let target_lex = lexical_absolute(target);
    if !is_within(&allowed_lex, &target_lex) {
        return Err(format!(
            "Path is outside the allowed directory: {}",
            target.display()
        ));
    }
    let canonical_allowed = canonicalize_potential(&allowed_lex)
        .map_err(|error| format!("Path is outside the allowed directory: {error}"))?;
    let canonical_target = canonicalize_potential(&target_lex)
        .map_err(|error| format!("Path is outside the allowed directory: {error}"))?;
    if !is_within(&canonical_allowed, &canonical_target) {
        return Err(format!(
            "Path is outside the allowed directory: {}",
            target.display()
        ));
    }
    Ok(())
}

/// `path.resolve(given)` relative to the current working directory.
fn validate_tree_within(
    allowed: &Path,
    dir: &Path,
    visited: &mut HashSet<PathBuf>,
) -> Result<(), String> {
    assert_path_within(allowed, dir)?;
    let canonical_dir = fs::canonicalize(dir)
        .map_err(|error| format!("Path is outside the allowed directory: {error}"))?;
    if !visited.insert(canonical_dir) {
        return Ok(());
    }
    let entries = fs::read_dir(dir).map_err(|error| error.to_string())?;
    for entry in entries {
        let entry = entry.map_err(|error| error.to_string())?;
        let path = entry.path();
        assert_path_within(allowed, &path)?;
        let metadata = fs::metadata(&path).map_err(|error| error.to_string())?;
        if metadata.is_dir() {
            validate_tree_within(allowed, &path, visited)?;
        }
    }
    Ok(())
}

fn validate_templates_within(allowed: &Path, schema_dir: &Path) -> Result<(), String> {
    let templates = schema_dir.join("templates");
    match fs::symlink_metadata(&templates) {
        Ok(_) => {
            let mut visited = HashSet::new();
            validate_tree_within(allowed, &templates, &mut visited)
        }
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(error) => Err(error.to_string()),
    }
}

pub fn resolve_from_cwd(given: &str) -> PathBuf {
    lexical_absolute(Path::new(given))
}

/// Resolves a link path relative to config.yaml's directory. Absolute POSIX
/// and Windows paths stay absolute on every platform.
pub fn resolve_config_relative(config_path: &Path, given: &str) -> PathBuf {
    let posix_absolute = given.starts_with('/');
    let windows_absolute = given.starts_with("\\\\")
        || (given.len() >= 2
            && given.as_bytes()[0].is_ascii_alphabetic()
            && given.as_bytes()[1] == b':'
            && matches!(given.as_bytes().get(2), Some(b'/') | Some(b'\\')));
    if posix_absolute && !windows_absolute {
        return lexical_absolute(Path::new(given));
    }
    if windows_absolute {
        // On POSIX this is intentionally not an existing absolute path, so a
        // Windows colleague's path is reported missing rather than resolved
        // relative to config.yaml.
        if cfg!(windows) {
            return lexical_absolute(Path::new(&given.replace('\\', "/")));
        }
        return PathBuf::from(given);
    }
    let parent = config_path
        .parent()
        .map(Path::to_path_buf)
        .unwrap_or_else(|| PathBuf::from("."));
    let replaced = given.replace('\\', "/");
    lexical_absolute(&parent.join(replaced))
}

/// The path text written into config.yaml for a local folder link.
pub fn folder_link_path(config_path: &Path, given: &str) -> String {
    let folder = resolve_from_cwd(given);
    if Path::new(given).is_absolute() {
        return folder.to_string_lossy().into_owned();
    }
    let config_dir = config_path.parent().unwrap_or_else(|| Path::new("."));
    let base = fs::canonicalize(config_dir).unwrap_or_else(|_| lexical_absolute(config_dir));
    let target = fs::canonicalize(&folder).unwrap_or_else(|_| folder.clone());
    let relative = relative_path(&base, &target);
    match relative {
        Some(path) if !path.is_empty() => path,
        _ if target.to_string_lossy().is_empty() => ".".to_owned(),
        _ if relative.as_deref() == Some("") => ".".to_owned(),
        _ if base != target && !target.starts_with(&base) => folder.to_string_lossy().into_owned(),
        _ => relative.unwrap_or_else(|| ".".to_owned()),
    }
}

fn relative_path(from: &Path, to: &Path) -> Option<String> {
    let from_components: Vec<Component<'_>> = from.components().collect();
    let to_components: Vec<Component<'_>> = to.components().collect();
    if from_components.first() != to_components.first() {
        return None;
    }
    let mut common = 0;
    while common < from_components.len()
        && common < to_components.len()
        && from_components[common] == to_components[common]
    {
        common += 1;
    }
    let mut parts: Vec<String> = Vec::new();
    for _ in common..from_components.len() {
        parts.push("..".to_owned());
    }
    for component in &to_components[common..] {
        match component {
            Component::Normal(part) => parts.push(part.to_string_lossy().into_owned()),
            _ => return None,
        }
    }
    Some(parts.join("/"))
}

pub fn repo_url_problem(url: &str) -> Option<(&'static str, &'static str)> {
    const NOT_ALLOWED: (&str, &str) = (
        "needs an HTTPS or SSH URL in repo.",
        "Use a URL like https://github.com/acme/presets or git@github.com:acme/presets.git. For a local folder, use path instead.",
    );
    const HTTPS_USER: (&str, &str) = (
        "has a username or password in its repo URL.",
        "Remove the @ and everything between it and https://.",
    );
    const SSH_PASSWORD: (&str, &str) = (
        "has a password in its repo URL.",
        "Remove the password: the part between the : and the @, and the : itself.",
    );
    if url.starts_with('-')
        || url
            .chars()
            .any(|ch| ch.is_whitespace() || ch == '\\' || ch.is_control())
    {
        return Some(NOT_ALLOWED);
    }
    if let Some((scheme, rest)) = url.split_once("://") {
        if !scheme.chars().all(|ch| ch.is_ascii_alphabetic()) {
            return Some(NOT_ALLOWED);
        }
        let authority = rest.split(['/', '?', '#']).next().unwrap_or("");
        let at = authority.rfind('@');
        let user = at.map(|index| &authority[..index]);
        let host = at.map(|index| &authority[index + 1..]).unwrap_or(authority);
        let is_host = |host: &str| !host.is_empty() && !host.starts_with('-');
        if scheme.eq_ignore_ascii_case("https") {
            if user.is_some() {
                return Some(HTTPS_USER);
            }
            return if scheme == "https" && is_host(host) {
                None
            } else {
                Some(NOT_ALLOWED)
            };
        }
        if scheme.eq_ignore_ascii_case("ssh") {
            if user.is_some_and(|user| user.contains(':')) {
                return Some(SSH_PASSWORD);
            }
            return if scheme == "ssh" && is_host(host) && !user.is_some_and(|u| u.starts_with('-'))
            {
                None
            } else {
                Some(NOT_ALLOWED)
            };
        }
        return Some(NOT_ALLOWED);
    }
    // Short SSH form: [user@]host:path, with a host of at least two chars.
    let Some((left, repo_path)) = url.split_once(':') else {
        return Some(NOT_ALLOWED);
    };
    if repo_path.is_empty() || repo_path.starts_with(':') || repo_path.starts_with("//") {
        return Some(NOT_ALLOWED);
    }
    let host_chars = |host: &str| {
        host.len() >= 2
            && host
                .chars()
                .all(|ch| ch.is_ascii_alphanumeric() || matches!(ch, '_' | '.' | '-'))
    };
    let host = match left.split_once('@') {
        Some((user, host)) => {
            if user.is_empty()
                || !user
                    .chars()
                    .all(|ch| ch.is_ascii_alphanumeric() || matches!(ch, '_' | '.' | '-'))
                || host.contains('@')
            {
                return Some(NOT_ALLOWED);
            }
            host
        }
        None => {
            if left.contains('@') {
                return Some(NOT_ALLOWED);
            }
            left
        }
    };
    if !host_chars(host) {
        return Some(NOT_ALLOWED);
    }
    if repo_path.split('/').next().unwrap_or("").contains('@') {
        return Some(SSH_PASSWORD);
    }
    if !host.starts_with('-') {
        None
    } else {
        Some(NOT_ALLOWED)
    }
}

fn marked_mapping(
    node: &MarkedYamlOwned,
) -> Option<&saphyr::AnnotatedMappingOwned<MarkedYamlOwned>> {
    match &node.data {
        YamlDataOwned::Mapping(mapping) => Some(mapping),
        YamlDataOwned::Tagged(_, inner) => marked_mapping(inner),
        _ => None,
    }
}

fn marked_key_string(node: &MarkedYamlOwned) -> Option<&str> {
    match &node.data {
        YamlDataOwned::Tagged(_, inner) => marked_key_string(inner),
        YamlDataOwned::Value(ScalarOwned::String(text)) => Some(text),
        YamlDataOwned::Representation(text, _, _) => Some(text),
        _ => None,
    }
}

fn marked_span_slice<'a>(source: &'a str, node: &MarkedYamlOwned) -> &'a str {
    let offsets: Vec<usize> = source
        .char_indices()
        .map(|(index, _)| index)
        .chain(std::iter::once(source.len()))
        .collect();
    let start = offsets
        .get(node.span.start.index())
        .copied()
        .unwrap_or(source.len());
    let end = offsets
        .get(node.span.end.index())
        .copied()
        .unwrap_or(source.len());
    &source[start.min(end)..end.max(start).min(source.len())]
}

fn presets_is_explicit_null(source: &str) -> bool {
    let Ok(docs) = MarkedYamlOwned::load_from_str(source) else {
        return false;
    };
    if docs.len() != 1 {
        return false;
    }
    let Some(mapping) = marked_mapping(&docs[0]) else {
        return false;
    };
    for (key, value) in mapping.iter() {
        if marked_key_string(key) != Some("presets") {
            continue;
        }
        return match &value.data {
            YamlDataOwned::BadValue => marked_span_slice(source, value).trim() == "!!null",
            YamlDataOwned::Tagged(tag, inner) => {
                tag.handle.is_empty()
                    && tag.suffix == "tag:yaml.org,2002:null"
                    && matches!(inner.data, YamlDataOwned::Value(ScalarOwned::Null))
            }
            _ => false,
        };
    }
    false
}

fn presets_value_is_null(raw: &YamlOwned, source: &str) -> bool {
    match raw {
        YamlOwned::BadValue => presets_is_explicit_null(source),
        YamlOwned::Tagged(tag, inner) => {
            tag.handle.is_empty()
                && tag.suffix == "tag:yaml.org,2002:null"
                && yaml::is_null_node(inner)
        }
        _ => yaml::is_null_node(raw),
    }
}

fn top_level_presets_key(source: &str) -> bool {
    source.lines().any(|line| {
        let rest = if let Some(rest) = line.strip_prefix('\'') {
            rest.strip_prefix("presets")
                .and_then(|rest| rest.strip_prefix('\''))
        } else if let Some(rest) = line.strip_prefix('"') {
            rest.strip_prefix("presets")
                .and_then(|rest| rest.strip_prefix('"'))
        } else {
            line.strip_prefix("presets")
        };
        rest.is_some_and(|rest| rest.trim_start().starts_with(':'))
    })
}

fn parse_yaml_for_presets(source: &str) -> Result<Option<yaml::YamlDocument>, yaml::YamlError> {
    match yaml::load_optional_document(source) {
        Ok(document) => Ok(document),
        Err(error) => {
            let forgiving = project_config::forgiving_config_text(source);
            yaml::load_optional_document(&forgiving).map_err(|_| error)
        }
    }
}

pub fn read_preset_links(root: &Path) -> Result<Vec<PresetLink>, PresetError> {
    let Some(file_path) = project_config::config_path(root) else {
        return Ok(Vec::new());
    };
    let content = match fs::read_to_string(&file_path) {
        Ok(content) => content,
        Err(_) => return Ok(Vec::new()),
    };
    parse_preset_links_source(&file_path, &content)
}

pub fn parse_preset_links_source(
    file_path: &Path,
    content: &str,
) -> Result<Vec<PresetLink>, PresetError> {
    let document = match parse_yaml_for_presets(content) {
        Ok(document) => document,
        Err(error) => {
            if !top_level_presets_key(content) {
                return Ok(Vec::new());
            }
            let reason = error.detail().lines().next().unwrap_or(error.detail());
            return Err(PresetError::new(
                "preset_link_invalid",
                Some("config.presets"),
                format!(
                    "Couldn't read presets from {}: {reason}",
                    file_path.display()
                ),
                Some(format!("Fix the YAML in {}.", file_path.display())),
            ));
        }
    };
    let Some(document) = document else {
        return Ok(Vec::new());
    };
    let Some(mapping) = yaml::mapping_node(document.root()) else {
        return Ok(Vec::new());
    };
    let Some(raw) = yaml::get(mapping, "presets") else {
        return Ok(Vec::new());
    };
    if presets_value_is_null(raw, content) {
        return Ok(Vec::new());
    }
    let parsed = parse_preset_links_node(raw, file_path)?;
    Ok(parsed
        .into_iter()
        .map(|link| match link {
            PresetLink::Folder { path, use_ } => PresetLink::Folder {
                path: resolve_config_relative(file_path, &path)
                    .to_string_lossy()
                    .into_owned(),
                use_,
            },
            other => other,
        })
        .collect())
}

fn parse_preset_links_node(
    raw: &YamlOwned,
    file_path: &Path,
) -> Result<Vec<PresetLink>, PresetError> {
    let Some(items) = yaml::sequence_node(raw) else {
        return Err(PresetError::new(
            "preset_link_invalid",
            Some("config.presets"),
            format!("presets in {} must be a list.", file_path.display()),
            Some("Start each entry under presets with \"- repo:\" or \"- path:\".".to_owned()),
        ));
    };
    let mut links = Vec::new();
    for (index, item) in items.iter().enumerate() {
        links.push(parse_preset_link(item, index, file_path)?);
    }
    let mut linked_from: BTreeMap<String, PresetLink> = BTreeMap::new();
    for link in &links {
        for name in link.names() {
            if let Some(other) = linked_from.get(name) {
                return Err(PresetError::new(
                    "preset_name_conflict",
                    Some("config.presets"),
                    format!(
                        "{} links two presets named '{}': one from {} and one from {}.",
                        file_path.display(),
                        name,
                        other.collection_name(),
                        link.collection_name()
                    ),
                    Some(format!("Remove '{name}' from one of them.")),
                ));
            }
            linked_from.insert(name.clone(), link.clone());
        }
    }
    Ok(links)
}

fn parse_preset_link(
    entry: &YamlOwned,
    index: usize,
    file_path: &Path,
) -> Result<PresetLink, PresetError> {
    let at = format!("presets[{index}] in {}", file_path.display());
    let fail = |problem: &str, fix: &str| -> PresetError {
        PresetError::new(
            "preset_link_invalid",
            Some(&format!("config.presets[{index}]")),
            format!("{at} {problem}"),
            Some(fix.to_owned()),
        )
    };
    let Some(mapping) = yaml::mapping_node(entry) else {
        return Err(fail(
            "isn't a preset collection.",
            "Set either repo and sha, or path, and list the presets to link in use.",
        ));
    };
    let repo = yaml::get(mapping, "repo");
    let folder = yaml::get(mapping, "path");
    if repo.is_some() && folder.is_some() {
        return Err(fail(
            "sets both repo and path.",
            "Keep repo and sha to link from a git repo, or path to link from a local folder.",
        ));
    }
    let unknown: Vec<String> = mapping
        .iter()
        .map(|(key, _)| js_string(key))
        .filter(|key| !["repo", "sha", "path", "use"].contains(&key.as_str()))
        .collect();
    if !unknown.is_empty() {
        let label = if unknown.len() == 1 {
            "an unknown field"
        } else {
            "unknown fields"
        };
        return Err(fail(
            &format!("has {label}: {}.", unknown.join(", ")),
            "Use only repo, sha, path, use.",
        ));
    }
    let use_ = yaml::get(mapping, "use");
    if let Some(repo_node) = repo {
        let Some(repo_text) = yaml::scalar_str(repo_node)
            .map(str::trim)
            .filter(|value| !value.is_empty())
        else {
            return Err(fail(
                "needs a git repository URL in repo.",
                "Set repo to an HTTPS or SSH URL.",
            ));
        };
        if let Some((problem, fix)) = repo_url_problem(repo_text) {
            return Err(fail(problem, fix));
        }
        let sha_node = yaml::get(mapping, "sha");
        let Some(sha) = sha_node.and_then(yaml::scalar_str).filter(|sha| {
            let valid_len = sha.len() == 40 || sha.len() == 64;
            valid_len && sha.bytes().all(|byte| byte.is_ascii_hexdigit())
        }) else {
            return Err(fail(
                "needs the full hash of a commit in sha.",
                "Set sha to all 40 characters of the commit hash, in quotes if it has only digits.",
            ));
        };
        return Ok(PresetLink::Repo {
            repo: repo_text.to_owned(),
            sha: sha.to_ascii_lowercase(),
            use_: parse_use(use_, &fail, file_path)?,
        });
    }
    if let Some(folder_node) = folder {
        let Some(folder_text) =
            yaml::scalar_str(folder_node).filter(|value| !value.trim().is_empty())
        else {
            return Err(fail(
                "needs a folder in path.",
                "Set path to the folder's path.",
            ));
        };
        if yaml::get(mapping, "sha").is_some() {
            return Err(fail(
                "sets sha with path.",
                "Remove sha. It only works with repo.",
            ));
        }
        let bytes = folder_text.as_bytes();
        let drive_relative = folder_text.starts_with('~')
            || (bytes.len() >= 2
                && bytes[0].is_ascii_alphabetic()
                && bytes[1] == b':'
                && !matches!(bytes.get(2), Some(b'/') | Some(b'\\')));
        if drive_relative {
            return Err(fail(
                &format!("has a path that OpenSpec can't use: {folder_text}."),
                "Set path to the folder's absolute path, or its path from this file's folder.",
            ));
        }
        return Ok(PresetLink::Folder {
            path: folder_text.to_owned(),
            use_: parse_use(use_, &fail, file_path)?,
        });
    }
    Err(fail(
        "doesn't say where its presets are.",
        "Set repo and sha to link from a git repo, or path to link from a local folder.",
    ))
}

fn js_string(value: &YamlOwned) -> String {
    if let Some(text) = yaml::scalar_str(value) {
        return text.to_owned();
    }
    if yaml::is_null_node(value) {
        return "null".to_owned();
    }
    if let Some(boolean) = value.as_bool() {
        return boolean.to_string();
    }
    if let Some(integer) = value.as_integer() {
        return integer.to_string();
    }
    if let Some(float) = value.as_floating_point() {
        return float.to_string();
    }
    if let Some(items) = yaml::sequence_node(value) {
        return items
            .iter()
            .map(|item| {
                if yaml::is_null_node(item) {
                    String::new()
                } else {
                    js_string(item)
                }
            })
            .collect::<Vec<_>>()
            .join(",");
    }
    if yaml::mapping_node(value).is_some() {
        return "[object Object]".to_owned();
    }
    "[object Object]".to_owned()
}

fn parse_use(
    raw: Option<&YamlOwned>,
    fail: &impl Fn(&str, &str) -> PresetError,
    _file_path: &Path,
) -> Result<Vec<String>, PresetError> {
    let Some(items) = raw
        .and_then(yaml::sequence_node)
        .filter(|items| !items.is_empty())
    else {
        return Err(fail(
            "doesn't list any presets in use.",
            "List at least one preset, such as use: [my-preset].",
        ));
    };
    let mut names: Vec<String> = Vec::new();
    for item in items {
        let name = js_string(item);
        if yaml::scalar_str(item).is_none() || !is_kebab_id(&name) {
            return Err(fail(
                &format!(
                    "lists '{name}' in use. A preset's name must be kebab-case with lowercase letters, numbers, and single hyphen separators."
                ),
                "Use the name of a file in the preset collection's presets folder, without \".yaml\".",
            ));
        }
        if names.iter().any(|existing| existing == &name) {
            return Err(fail(
                &format!("lists '{name}' twice in use."),
                "List each preset once.",
            ));
        }
        names.push(name);
    }
    Ok(names)
}

fn list_names(dir: &Path) -> Vec<String> {
    fs::read_dir(dir)
        .map(|entries| {
            entries
                .flatten()
                .map(|entry| entry.file_name().to_string_lossy().into_owned())
                .collect()
        })
        .unwrap_or_default()
}

fn shown_path_in(file: &Path, collection: &PresetCollection, repo: &str) -> String {
    if collection.downloaded {
        let relative = file
            .strip_prefix(&collection.dir)
            .unwrap_or(file)
            .to_string_lossy()
            .replace('\\', "/");
        format!("{relative} in {repo}")
    } else {
        file.display().to_string()
    }
}

fn shown_path(file: &Path, collection: &PresetCollection) -> String {
    shown_path_in(file, collection, &collection.name)
}

pub fn with_update_step(fix: String, collection: &PresetCollection) -> String {
    if collection.downloaded {
        format!("{fix} If you've already linked the preset, then run: openspec preset update")
    } else {
        fix
    }
}

fn reason(error: &str, collection: &PresetCollection) -> String {
    let line = error.lines().next().unwrap_or(error);
    if collection.downloaded {
        let prefix = format!("{}{}", collection.dir.display(), std::path::MAIN_SEPARATOR);
        line.replace(&prefix, "")
    } else {
        line.to_owned()
    }
}

fn parse_yaml_type(value: &YamlOwned) -> String {
    if yaml::is_null_node(value) {
        return "null".to_owned();
    }
    if yaml::sequence_node(value).is_some() {
        return "a nested list".to_owned();
    }
    if yaml::mapping_node(value).is_some() {
        return "a mapping".to_owned();
    }
    if value.as_integer().is_some() || value.as_floating_point().is_some() {
        return "a number".to_owned();
    }
    if value.as_bool().is_some() {
        return "a boolean".to_owned();
    }
    if yaml::scalar_str(value).is_some() {
        return "a string".to_owned();
    }
    "an unsupported value".to_owned()
}

fn parse_rules_and_operations(
    mapping: &saphyr::MappingOwned,
    mut settings: PresetSettings,
    invalid: &impl Fn(&str, &str) -> PresetError,
) -> Result<PresetSettings, PresetError> {
    if let Some(value) = yaml::get(mapping, "rules") {
        let Some(rules) = yaml::mapping_node(value) else {
            return Err(invalid("Invalid 'rules' field (must be object)", ""));
        };
        for (key, value) in rules {
            let Some(artifact) = yaml::scalar_str(key) else {
                return Err(invalid("Invalid 'rules' field (must be object)", ""));
            };
            let Some(items) = yaml::sequence_node(value) else {
                return Err(invalid(
                    &format!(
                        "Rules for '{artifact}' must be an array of strings. rules.{artifact} is {}",
                        parse_yaml_type(value)
                    ),
                    "",
                ));
            };
            let mut bad = Vec::new();
            let mut parsed = Vec::new();
            let mut has_mapping = false;
            for (index, item) in items.iter().enumerate() {
                if let Some(text) = yaml::scalar_str(item) {
                    if text.is_empty() {
                        return Err(invalid(
                            &format!("Some rules for '{artifact}' are empty strings"),
                            "",
                        ));
                    }
                    parsed.push(text.to_owned());
                } else {
                    if yaml::mapping_node(item).is_some() {
                        has_mapping = true;
                    }
                    bad.push(format!(
                        "rules.{artifact}[{index}] is {}",
                        parse_yaml_type(item)
                    ));
                }
            }
            if !bad.is_empty() {
                let hint = if has_mapping {
                    " — an unquoted \": \" makes YAML read the item as a key/value pair; quote the whole scalar to keep it a string."
                } else {
                    ""
                };
                return Err(invalid(
                    &format!(
                        "Rules for '{artifact}' must be an array of strings. {}{hint}",
                        bad.join("; ")
                    ),
                    "",
                ));
            }
            if !parsed.is_empty() {
                settings.rules.insert(artifact.to_owned(), parsed);
            }
        }
    }
    if let Some(value) = yaml::get(mapping, "operations") {
        let Some(operations) = yaml::mapping_node(value) else {
            return Err(invalid("Invalid 'operations' field (must be object)", ""));
        };
        for (key, value) in operations {
            let operation = js_string(key);
            if operation != "apply" && operation != "archive" {
                return Err(invalid(
                    &format!(
                        "Unknown operation ID '{operation}'. Supported operation IDs: apply, archive"
                    ),
                    "",
                ));
            }
            let Some(operation_map) = yaml::mapping_node(value) else {
                return Err(invalid(
                    &format!("Invalid 'operations.{operation}' field (must be object)"),
                    "",
                ));
            };
            let unknown: Vec<String> = operation_map
                .iter()
                .map(|(field, _)| js_string(field))
                .filter(|field| field != "guidance")
                .collect();
            if !unknown.is_empty() {
                return Err(invalid(
                    &format!(
                        "Unknown field(s) in 'operations.{operation}': {}. Supported fields: guidance",
                        unknown.join(", ")
                    ),
                    "",
                ));
            }
            let Some(guidance) = yaml::get(operation_map, "guidance") else {
                continue;
            };
            let Some(items) = yaml::sequence_node(guidance) else {
                return Err(invalid(
                    &format!("Guidance for operation '{operation}' must be an array of strings"),
                    "",
                ));
            };
            let mut parsed = Vec::new();
            for item in items {
                let Some(text) = yaml::scalar_str(item) else {
                    return Err(invalid(
                        &format!(
                            "Guidance for operation '{operation}' must be an array of strings"
                        ),
                        "",
                    ));
                };
                if text.is_empty() {
                    return Err(invalid(
                        &format!("Some guidance for operation '{operation}' are empty strings"),
                        "",
                    ));
                }
                parsed.push(text.to_owned());
            }
            if operation == "apply" {
                settings.operations.apply = parsed;
            } else {
                settings.operations.archive = parsed;
            }
        }
    }
    Ok(settings)
}

fn parse_preset_settings(
    mapping: &saphyr::MappingOwned,
    invalid: &impl Fn(&str, &str) -> PresetError,
) -> Result<PresetSettings, PresetError> {
    parse_preset_settings_mode(mapping, true, invalid)
}

fn parse_preset_settings_mode(
    mapping: &saphyr::MappingOwned,
    include_schema_and_context: bool,
    invalid: &impl Fn(&str, &str) -> PresetError,
) -> Result<PresetSettings, PresetError> {
    let mut settings = PresetSettings::default();
    if !include_schema_and_context {
        return parse_rules_and_operations(mapping, settings, invalid);
    }
    if let Some(value) = yaml::get(mapping, "schema") {
        match yaml::scalar_str(value).filter(|value| !value.is_empty()) {
            Some(schema) => settings.schema = Some(schema.to_owned()),
            None => {
                return Err(invalid(
                    "Invalid 'schema' field (must be non-empty string)",
                    "",
                ));
            }
        }
    }
    if let Some(value) = yaml::get(mapping, "context") {
        match yaml::scalar_str(value) {
            Some(context) => {
                if context.len() > MAX_CONTEXT_SIZE {
                    let kb = context.len() as f64 / 1024.0;
                    return Err(invalid(
                        &format!(
                            "Context too large ({kb:.1}KB, limit: {}KB)",
                            MAX_CONTEXT_SIZE / 1024
                        ),
                        "",
                    ));
                }
                settings.context = Some(context.to_owned());
            }
            None => return Err(invalid("Invalid 'context' field (must be string)", "")),
        }
    }
    parse_rules_and_operations(mapping, settings, invalid)
}

fn read_preset_lifecycle_raw(preset: &Preset) -> LifecycleRead {
    project_config::read_lifecycle_file(&preset.file_path)
}

pub fn read_preset(name: &str, collection: &PresetCollection) -> Result<Preset, PresetError> {
    let presets_dir = collection.dir.join("presets");
    let file_name = format!("{name}.yaml");
    if !list_names(&presets_dir)
        .iter()
        .any(|entry| entry == &file_name)
    {
        return Err(PresetError::new(
            "preset_not_found",
            Some("preset"),
            format!("There's no preset named '{name}' in {}.", collection.name),
            Some(format!(
                "Check the name. A preset is a file in the preset collection's presets folder, such as presets/{file_name}."
            )),
        ));
    }
    let file_path = presets_dir.join(&file_name);
    let file_to_fix = shown_path_in(&file_path, collection, "that repo");
    let invalid = |problem: String, fix: String| -> PresetError {
        PresetError::new(
            "preset_invalid",
            Some("preset"),
            format!("Preset '{}' from {} {}", name, collection.name, problem),
            Some(with_update_step(fix, collection)),
        )
    };
    let content = match (|| -> Result<String, String> {
        assert_path_within(&collection.dir, &file_path)?;
        fs::read_to_string(&file_path).map_err(|error| error.to_string())
    })() {
        Ok(content) => content,
        Err(error) => {
            let reason = reason(&error, collection);
            return Err(invalid(
                format!("can't be read: {reason}"),
                format!("Fix {file_to_fix}."),
            ));
        }
    };
    let document = match parse_yaml_for_presets(&content) {
        Ok(document) => document,
        Err(error) => {
            let reason = reason(error.detail(), collection);
            return Err(invalid(
                format!("can't be read: {reason}"),
                format!("Fix {file_to_fix}."),
            ));
        }
    };
    let Some(mapping) = document
        .as_ref()
        .and_then(|document| yaml::mapping_node(document.root()))
    else {
        return Err(invalid(
            "must set schema.".to_owned(),
            format!("Add schema to {file_to_fix}."),
        ));
    };
    let unsupported: Vec<String> = mapping
        .iter()
        .map(|(key, _)| js_string(key))
        .filter(|field| !PRESET_FIELDS.contains(&field.as_str()))
        .collect();
    if !unsupported.is_empty() {
        return Err(invalid(
            format!("sets {}, which a preset can't set.", unsupported.join(", ")),
            format!(
                "Remove it from {file_to_fix}. A preset can set schema, context, rules, operations, lifecycle."
            ),
        ));
    }
    let schema_name = match yaml::get(mapping, "schema").and_then(yaml::scalar_str) {
        Some(value) if !value.trim().is_empty() => value.to_owned(),
        _ => {
            return Err(invalid(
                "must set schema.".to_owned(),
                format!("Add schema to {file_to_fix}."),
            ));
        }
    };
    let settings = parse_preset_settings(mapping, &|problem, _fix| {
        invalid(
            format!("isn't valid: {problem}"),
            format!("Fix {file_to_fix}."),
        )
    })?;
    let schema_dir = find_schema_dir(&schema_name, collection, &invalid)?;
    Ok(Preset {
        name: name.to_owned(),
        file_path,
        collection: collection.clone(),
        schema: PresetSchema {
            name: schema_name,
            dir: schema_dir,
        },
        settings,
    })
}

fn find_schema_dir(
    name: &str,
    collection: &PresetCollection,
    invalid: &impl Fn(String, String) -> PresetError,
) -> Result<PathBuf, PresetError> {
    if name == "." || name == ".." || name.contains(['\\', '/', ':']) {
        return Err(invalid(
            format!("sets schema to a path, {name}."),
            "Use the schema's name: the name of its folder in the preset collection's schemas folder, or of a built-in schema."
                .to_owned(),
        ));
    }
    let schemas_dir = collection.dir.join("schemas");
    let dir = schemas_dir.join(name);
    let to_fix = |file: &Path| shown_path_in(file, collection, "that repo");
    let mut schema_dir: Option<PathBuf> = None;
    if list_names(&schemas_dir).iter().any(|entry| entry == name) {
        let containment = assert_path_within(&collection.dir, &dir)
            .and_then(|_| assert_path_within(&collection.dir, &dir.join("schema.yaml")))
            .and_then(|_| assert_path_within(&collection.dir, &dir.join("templates")))
            .and_then(|_| validate_templates_within(&collection.dir, &dir));
        if containment.is_err() {
            return Err(invalid(
                format!("uses the schema '{name}', which is outside its preset collection."),
                format!("Replace {} with a copy of the schema.", to_fix(&dir)),
            ));
        }
        if dir.join("schema.yaml").is_file() {
            schema_dir = Some(dir.clone());
        }
    }
    if schema_dir.is_none()
        && let Some(builtin) = builtin_schema_dir(name)
    {
        schema_dir = Some(builtin);
    }
    let Some(schema_dir) = schema_dir else {
        return Err(invalid(
            format!("uses the schema '{name}', which isn't in its preset collection or built in."),
            format!(
                "Add the schema as {}, or use a built-in schema.",
                to_fix(&dir)
            ),
        ));
    };
    if let Err(error) = view::load_schema_from_dir(&schema_dir) {
        let reason = reason(&error, collection);
        return Err(invalid(
            format!("uses the schema '{name}', which isn't valid: {reason}"),
            format!("Fix {}.", to_fix(&schema_dir.join("schema.yaml"))),
        ));
    }
    Ok(schema_dir)
}

pub fn find_preset_collection(link: &PresetLink) -> Result<PresetCollection, PresetError> {
    match link {
        PresetLink::Repo { repo, sha, .. } => {
            let dir = preset_download::preset_collection_dir(repo, sha)?;
            if !is_directory(&dir) {
                return Err(PresetError::new(
                    "preset_collection_missing",
                    Some("config.presets"),
                    format!("The preset collection {repo} isn't downloaded yet."),
                    Some("Download it with: openspec list".to_owned()),
                ));
            }
            Ok(PresetCollection {
                name: repo.clone(),
                dir,
                downloaded: true,
            })
        }
        PresetLink::Folder { path, use_, .. } => {
            let resolved = PathBuf::from(path);
            if !resolved.is_absolute() || !resolved.is_dir() {
                return Err(PresetError::new(
                    "preset_collection_missing",
                    Some("config.presets"),
                    format!("The preset collection at {path} isn't on this machine."),
                    Some(format!(
                        "To link its presets from a git repo instead, run: openspec preset add {} <repo>",
                        use_.join(" ")
                    )),
                ));
            }
            Ok(PresetCollection {
                name: path.clone(),
                dir: resolved,
                downloaded: false,
            })
        }
    }
}

pub fn check_preset(
    name: &str,
    collection: &PresetCollection,
    project_root: &Path,
) -> Result<Preset, PresetError> {
    let preset = read_preset(name, collection)?;
    let lifecycle = read_preset_lifecycle(&preset);
    if let LifecycleRead::Invalid {
        issues,
        file_path,
        fix,
    } = &lifecycle
    {
        return Err(PresetError::new(
            "preset_invalid",
            Some("preset"),
            format!(
                "Preset '{name}' from {} has invalid lifecycle actions: {}",
                collection.name,
                issues.join(" ")
            ),
            Some(
                fix.clone()
                    .unwrap_or_else(|| format!("Fix lifecycle in {}.", file_path.display())),
            ),
        ));
    }
    let project = project_config::read_lifecycle(project_root);
    if matches!(project, LifecycleRead::Ok { .. }) {
        let combined = combine_lifecycle_configs(&preset, &lifecycle, &project);
        if let LifecycleRead::Invalid { issues, fix, .. } = &combined {
            return Err(PresetError::new(
                "preset_lifecycle_conflict",
                Some("preset"),
                issues.join(" "),
                fix.clone(),
            ));
        }
    }
    Ok(preset)
}

pub fn linked_preset_names(root: &Path) -> Result<Vec<String>, PresetError> {
    Ok(read_preset_links(root)?
        .into_iter()
        .flat_map(|link| match link {
            PresetLink::Repo { use_, .. } | PresetLink::Folder { use_, .. } => use_,
        })
        .collect())
}

pub fn prepare_linked_presets(
    root: &Path,
    on_download: &mut dyn FnMut(&str),
) -> Result<(), PresetError> {
    for link in read_preset_links(root)? {
        if let PresetLink::Repo { repo, sha, .. } = &link {
            preset_download::get_preset_collection(repo, sha, on_download)?;
        }
        let collection = find_preset_collection(&link)?;
        for name in link.names() {
            read_preset(name, &collection)?;
        }
    }
    Ok(())
}

pub fn load_linked_preset(
    name: &str,
    root: &Path,
    change_name: Option<&str>,
) -> Result<Preset, PresetError> {
    let links = read_preset_links(root)?;
    let link = links
        .iter()
        .find(|link| link.names().iter().any(|entry| entry == name));
    let Some(link) = link else {
        let linked: Vec<String> = links
            .iter()
            .flat_map(|link| link.names().iter().cloned())
            .collect();
        let shown_name = project_config::sanitize_inline(name, 100);
        let lead = match change_name {
            None => format!("There's no linked preset named '{shown_name}'. "),
            Some(change) => format!(
                "Change '{}' uses the preset '{shown_name}', which isn't linked. ",
                project_config::sanitize_inline(change, 100)
            ),
        };
        let tail = if linked.is_empty() {
            "This project doesn't link any presets.".to_owned()
        } else {
            format!("Linked presets: {}.", linked.join(", "))
        };
        let name_arg = if is_kebab_id(name) { name } else { "<preset>" };
        let fix = format!(
            "{} with: openspec preset add {name_arg} <repo-or-path>",
            if change_name.is_none() {
                "Link it"
            } else {
                "Link it again"
            }
        );
        return Err(PresetError::new(
            "preset_not_linked",
            Some("preset"),
            format!("{lead}{tail}"),
            Some(fix),
        ));
    };
    let collection = find_preset_collection(link)?;
    read_preset(name, &collection)
}

pub fn load_linked_presets(root: &Path) -> Result<Vec<Preset>, PresetError> {
    let mut presets = Vec::new();
    for link in read_preset_links(root)? {
        let collection = find_preset_collection(&link)?;
        for name in link.names() {
            presets.push(read_preset(name, &collection)?);
        }
    }
    Ok(presets)
}

pub fn assert_pointer_links_no_presets(
    pointer_root: &Path,
    store_id: &str,
) -> Result<(), PresetError> {
    let Some(file_path) = project_config::config_path(pointer_root) else {
        return Ok(());
    };
    let Ok(content) = fs::read_to_string(&file_path) else {
        return Ok(());
    };
    let Ok(Some(document)) = parse_yaml_for_presets(&content) else {
        return Ok(());
    };
    let Some(mapping) = yaml::mapping_node(document.root()) else {
        return Ok(());
    };
    if yaml::get(mapping, "presets").is_some() {
        return Err(PresetError::new(
            "preset_link_invalid",
            Some("config.presets"),
            format!(
                "{} only points to the store '{store_id}', so its presets would be ignored.",
                file_path.display()
            ),
            Some("Move presets to the store's openspec/config.yaml.".to_owned()),
        ));
    }
    Ok(())
}

fn line_mentions_preset_key(line: &str) -> bool {
    let trimmed = line.trim_start();
    let rest = if let Some(rest) = trimmed.strip_prefix('\'') {
        rest.strip_prefix("preset")
            .and_then(|rest| rest.strip_prefix('\''))
    } else if let Some(rest) = trimmed.strip_prefix('"') {
        rest.strip_prefix("preset")
            .and_then(|rest| rest.strip_prefix('"'))
    } else {
        trimmed.strip_prefix("preset")
    };
    rest.is_some_and(|rest| rest.trim_start().starts_with(':'))
}

pub fn load_change_preset(change_dir: &Path, root: &Path) -> Result<Option<Preset>, PresetError> {
    let change_name = change_dir
        .file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_default();
    let path = change_dir.join(".openspec.yaml");
    let unreadable = || {
        PresetError::new(
            "preset_unreadable",
            Some("preset"),
            format!(
                "Can't tell which preset the change '{}' uses.",
                project_config::sanitize_inline(&change_name, 100)
            ),
            Some(format!("Fix preset in {}.", path.display())),
        )
    };
    let Ok(content) = fs::read_to_string(&path) else {
        return Ok(None);
    };
    let document = match yaml::load_optional_document(&content) {
        Ok(document) => document,
        Err(_) => {
            let names_preset = content.lines().any(line_mentions_preset_key);
            return if names_preset {
                Err(unreadable())
            } else {
                Ok(None)
            };
        }
    };
    let Some(document) = document else {
        return Ok(None);
    };
    let Some(mapping) = yaml::mapping_node(document.root()) else {
        return Ok(None);
    };
    let Some(preset) = yaml::get(mapping, "preset") else {
        return Ok(None);
    };
    let Some(name) = yaml::scalar_str(preset).filter(|value| !value.is_empty()) else {
        return Err(unreadable());
    };
    load_linked_preset(name, root, Some(&change_name)).map(Some)
}

pub fn choose_preset_for_new_change(
    preset: Option<&str>,
    schema: Option<&str>,
    root: &Path,
) -> Result<Option<Preset>, PresetError> {
    if preset.is_some() && schema.is_some_and(|value| !value.is_empty()) {
        return Err(PresetError::new(
            "preset_and_schema",
            Some("preset"),
            "Choose either --preset or --schema. They can't be used together.",
            Some(
                "Remove --schema to use the preset's schema, or --preset to use no preset."
                    .to_owned(),
            ),
        ));
    }
    if schema.is_some_and(|value| !value.is_empty()) {
        return Ok(None);
    }
    let name = match preset {
        Some(name) => Some(name.to_owned()),
        None => linked_preset_names(root)?.into_iter().next(),
    };
    match name {
        Some(name) => load_linked_preset(&name, root, None).map(Some),
        None => Ok(None),
    }
}

pub fn combine_settings(preset: Option<&Preset>, config: &ProjectConfig) -> ProjectConfig {
    let Some(preset) = preset else {
        return config.clone();
    };
    let context = [
        preset.settings.context.as_deref(),
        config.context.as_deref(),
    ]
    .into_iter()
    .flatten()
    .map(str::trim)
    .filter(|value| !value.is_empty())
    .collect::<Vec<_>>()
    .join("\n\n");
    let mut rules: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for source in [&preset.settings.rules, &config.rules] {
        for (artifact, list) in source {
            rules
                .entry(artifact.clone())
                .or_default()
                .extend(list.iter().cloned());
        }
    }
    let apply = [&preset.settings.operations.apply, &config.operations.apply]
        .into_iter()
        .flat_map(|list| list.iter().cloned())
        .collect();
    let archive = [
        &preset.settings.operations.archive,
        &config.operations.archive,
    ]
    .into_iter()
    .flat_map(|list| list.iter().cloned())
    .collect();
    ProjectConfig {
        context: (!context.is_empty()).then_some(context),
        rules,
        operations: OperationsConfig { apply, archive },
        references: config.references.clone(),
        schema: Some(preset.schema.name.clone()),
        store: config.store.clone(),
        skills_scope: config.skills_scope.clone(),
    }
}

pub fn read_preset_lifecycle(preset: &Preset) -> LifecycleRead {
    let read = read_preset_lifecycle_raw(preset);
    let collection = &preset.collection;
    if matches!(read, LifecycleRead::Unconfigured) || !collection.downloaded {
        return read;
    }
    let file_path = shown_path(&preset.file_path, collection);
    match read {
        LifecycleRead::Ok { config, .. } => LifecycleRead::Ok {
            config,
            file_path: PathBuf::from(file_path),
        },
        LifecycleRead::Invalid { issues, fix, .. } => LifecycleRead::Invalid {
            issues,
            file_path: PathBuf::from(&file_path),
            fix: Some(with_update_step(
                fix.unwrap_or_else(|| format!("Fix lifecycle in {file_path}.")),
                collection,
            )),
        },
        LifecycleRead::Unconfigured => LifecycleRead::Unconfigured,
    }
}

pub fn combine_lifecycle_configs(
    preset: &Preset,
    preset_read: &LifecycleRead,
    project: &LifecycleRead,
) -> LifecycleRead {
    if matches!(preset_read, LifecycleRead::Invalid { .. })
        || matches!(project, LifecycleRead::Unconfigured)
    {
        return preset_read.clone();
    }
    if matches!(project, LifecycleRead::Invalid { .. })
        || matches!(preset_read, LifecycleRead::Unconfigured)
    {
        return project.clone();
    }
    let (
        LifecycleRead::Ok {
            config: preset_config,
            file_path: preset_file,
        },
        LifecycleRead::Ok {
            config: project_config_value,
            file_path: project_file,
        },
    ) = (preset_read, project)
    else {
        return preset_read.clone();
    };
    let shared: Vec<String> = preset_config
        .actions
        .keys()
        .filter(|id| project_config_value.actions.contains_key(*id))
        .cloned()
        .collect();
    if !shared.is_empty() {
        let names = shared
            .iter()
            .map(|id| format!("'{id}'"))
            .collect::<Vec<_>>()
            .join(", ");
        let suffix = if preset.collection.downloaded {
            " If you change the preset and it's already linked, then run: openspec preset update"
        } else {
            ""
        };
        return LifecycleRead::Invalid {
            issues: shared
                .iter()
                .map(|id| {
                    format!(
                        "The action '{id}' is in both {} and {}.",
                        preset_file.display(),
                        project_file.display()
                    )
                })
                .collect(),
            file_path: project_file.clone(),
            fix: Some(format!(
                "Rename or remove {names} in one of these files: {}, {}.{suffix}",
                preset_file.display(),
                project_file.display()
            )),
        };
    }
    let mut actions = BTreeMap::new();
    for (id, action) in &preset_config.actions {
        actions.insert(id.clone(), action.clone());
    }
    for (id, action) in &project_config_value.actions {
        actions.insert(id.clone(), action.clone());
    }
    let mut triggers = preset_config.triggers.clone();
    triggers.extend(project_config_value.triggers.iter().cloned());
    LifecycleRead::Ok {
        config: LifecycleConfig { actions, triggers },
        file_path: project_file.clone(),
    }
}

pub fn check_lifecycle_configs(root: &ResolvedRoot, start: &Path) -> Option<Vec<String>> {
    let project = project_config::read_lifecycle_for_root(root, start);
    let mut issues: Vec<String> = match &project {
        LifecycleRead::Invalid { issues, .. } => issues.clone(),
        _ => Vec::new(),
    };
    let mut configured = !matches!(project, LifecycleRead::Unconfigured);
    if let Ok(presets) = load_linked_presets(&root.path) {
        for preset in presets {
            let read = read_preset_lifecycle(&preset);
            let read_file = match &read {
                LifecycleRead::Ok { file_path, .. } | LifecycleRead::Invalid { file_path, .. } => {
                    Some(file_path.display().to_string())
                }
                LifecycleRead::Unconfigured => None,
            };
            configured |= !matches!(read, LifecycleRead::Unconfigured);
            let combined = if matches!(project, LifecycleRead::Ok { .. }) {
                combine_lifecycle_configs(&preset, &read, &project)
            } else {
                read.clone()
            };
            if matches!(read, LifecycleRead::Invalid { .. }) {
                let file = read_file.unwrap_or_default();
                if let LifecycleRead::Invalid { issues: list, .. } = &read {
                    issues.extend(
                        list.iter()
                            .map(|issue| format!("Preset '{}' ({file}): {issue}", preset.name)),
                    );
                }
            } else if matches!(combined, LifecycleRead::Invalid { .. })
                && let LifecycleRead::Invalid { issues: list, .. } = combined
            {
                issues.extend(list);
            }
        }
    }
    configured.then_some(issues)
}

/// Strictly validates the project's `rules`/`operations` as preset settings.
pub fn validate_project_preset_settings(
    config_path: &Path,
    source: &str,
) -> Result<(), PresetError> {
    let document = match parse_yaml_for_presets(source) {
        Ok(document) => document,
        Err(error) => {
            return Err(PresetError::new(
                "preset_invalid",
                None,
                format!(
                    "The project's settings aren't valid: {}",
                    error.detail().lines().next().unwrap_or(error.detail())
                ),
                Some(format!("Fix {}.", config_path.display())),
            ));
        }
    };
    let Some(document) = document else {
        return Ok(());
    };
    let Some(mapping) = yaml::mapping_node(document.root()) else {
        return Ok(());
    };
    parse_preset_settings_mode(mapping, false, &|problem, _| {
        PresetError::new(
            "preset_invalid",
            None,
            format!("The project's settings aren't valid: {problem}"),
            Some(format!("Fix {}.", config_path.display())),
        )
    })
    .map(|_| ())
}

/// Reads a project's default schema and resolves its directory/origin.
pub fn project_default_schema(
    root: &Path,
    config_path: &Path,
) -> Result<(String, PathBuf, &'static str), PresetError> {
    let name = project_config::read_config(root)
        .config
        .schema
        .unwrap_or_else(|| "spec-driven".to_owned());
    static SUFFIX: OnceLock<Regex> = OnceLock::new();
    let suffix = SUFFIX.get_or_init(|| Regex::new(r"\.ya?ml$").expect("suffix regex"));
    let name = suffix.replace(&name, "").into_owned();
    match view::resolve_schema_dir(&name, root) {
        Ok((dir, source)) => {
            view::load_schema_from_dir(&dir).map_err(|error| {
                PresetError::new(
                    "preset_invalid",
                    None,
                    format!("Can't use the project's default schema: {error}"),
                    Some(format!("Fix schema in {}.", config_path.display())),
                )
            })?;
            Ok((name, dir, source))
        }
        Err(error) => Err(PresetError::new(
            "preset_invalid",
            None,
            format!("Can't use the project's default schema: {error}"),
            Some(format!("Fix schema in {}.", config_path.display())),
        )),
    }
}

pub fn is_same_repo(left: &str, right: &str) -> bool {
    let normalize = |url: &str| {
        let trimmed = url.trim().trim_end_matches('/');
        trimmed.strip_suffix(".git").unwrap_or(trimmed).to_owned()
    };
    normalize(left) == normalize(right)
}

pub fn is_directory(dir: &Path) -> bool {
    fs::metadata(dir).is_ok_and(|metadata| metadata.is_dir())
}

pub fn is_same_folder(left: &Path, right: &Path) -> bool {
    let canonical = |path: &Path| fs::canonicalize(path).unwrap_or_else(|_| lexical_absolute(path));
    canonical(left) == canonical(right)
}

/// Command-scoped preset preparation: rejects a pointer-only repository that
/// also declares presets, then downloads missing repository commits and reads
/// every linked preset (schema/settings/containment, not lifecycle checks).
pub fn prepare_for_root(
    resolved: &ResolvedRoot,
    cwd: &Path,
    json: bool,
) -> Result<(), PresetError> {
    if let Some(store_id) = &resolved.store_id
        && let Some(pointer_root) = root::find_declaring_project_root(store_id, cwd)
    {
        assert_pointer_links_no_presets(&pointer_root, store_id)?;
    }
    prepare_linked_presets(&resolved.path, &mut |repo| {
        if !json {
            eprintln!("Downloading the preset collection {repo}...");
        }
    })
}
