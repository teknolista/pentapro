//! Skills-only `init`/`update` integrations (OpenSpec 2.4.1 parity).
//!
//! The module owns the 87-tool catalog, the pinned asset bundle, project-local
//! detection, the shared skill/links/target install, the dry-run plan recorder,
//! the `init`/`update` flows, legacy cleanup and profile migration.
//!
//! Everything here is self-contained: it depends only on `std`, `serde` and
//! `serde_json`, so the same sources compile both in the binary crate (once the
//! orchestrator wires `pub mod integrations;` into `compat.rs`) and in the
//! `test/integrations.rs` harness through a `#[path]` include.
//!
//! Supports project and machine-wide global skill scope (I17): global scope
//! installs into the canonical `~/.agents/skills` tree plus each tool's global
//! directory, while project sets install the router skill in `.agents/skills`
//! whenever the profile has at least one workflow (I15-D-02; zero-workflow
//! profiles install no skills).
#![allow(dead_code)]
#![allow(clippy::collapsible_if)]
#![allow(clippy::collapsible_match)]
#![allow(clippy::chunks_exact_to_as_chunks)]
#![allow(clippy::trim_split_whitespace)]

use serde::Serialize;
use std::{
    env, fmt, fs,
    path::{Path, PathBuf},
};

pub mod adapters;
pub mod assets;
pub mod catalog;
pub mod cli;
pub mod detect;
pub mod glob;
pub mod global_skills;
pub mod init;
pub mod legacy;
pub mod plan;
pub mod pointer;
pub mod profile_config;
pub mod prompt;
pub mod scope_config;
pub mod skills;
pub mod update;

#[allow(unused_imports)]
pub use init::{InitOptions, InitOutcome};
#[allow(unused_imports)]
pub use plan::{Plan, PlanAction, PlanChange, PlanFailure, PlanNote};
#[allow(unused_imports)]
pub use update::{UpdateOptions, UpdateOutcome};

pub const OPENSPEC_DIR_NAME: &str = "openspec";
pub const SHARED_SKILLS_ROOT: &str = ".agents";
pub const SHARED_SKILLS_DIR: &str = ".agents/skills";
pub const TARGET_FILE_NAME: &str = ".openspec-target";
pub const GLOBAL_DIR_NAME: &str = "openspec";
pub const GLOBAL_CONFIG_FILE_NAME: &str = "config.json";
pub const KNOWN_PROJECTS_FILE_NAME: &str = "projects.json";
pub const OPENSPEC_TARGET_VERSION: &str = "2.4.1";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Platform {
    Linux,
    MacOs,
    Windows,
}

impl Platform {
    pub fn host() -> Self {
        if cfg!(target_os = "windows") {
            Self::Windows
        } else if cfg!(target_os = "macos") {
            Self::MacOs
        } else {
            Self::Linux
        }
    }
}

/// The environment snapshot the integration flows depend on.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HostEnv {
    pub home: Option<PathBuf>,
    pub userprofile: Option<PathBuf>,
    pub xdg_config_home: Option<PathBuf>,
    pub xdg_data_home: Option<PathBuf>,
    pub xdg_state_home: Option<PathBuf>,
    pub app_data: Option<PathBuf>,
    pub local_app_data: Option<PathBuf>,
    pub codex_home: Option<PathBuf>,
    pub claude_config_dir: Option<PathBuf>,
    pub autohand_home: Option<PathBuf>,
    pub grok_home: Option<PathBuf>,
    pub hermes_home: Option<PathBuf>,
    pub vibe_home: Option<PathBuf>,
    pub reasonix_home: Option<PathBuf>,
    pub platform: Platform,
    pub ci: bool,
    pub interactive: Option<String>,
    pub skills_scope: Option<String>,
}

impl Default for HostEnv {
    fn default() -> Self {
        Self {
            home: None,
            userprofile: None,
            xdg_config_home: None,
            xdg_data_home: None,
            xdg_state_home: None,
            app_data: None,
            local_app_data: None,
            codex_home: None,
            claude_config_dir: None,
            autohand_home: None,
            grok_home: None,
            hermes_home: None,
            vibe_home: None,
            reasonix_home: None,
            platform: Platform::host(),
            ci: false,
            interactive: None,
            skills_scope: None,
        }
    }
}

impl HostEnv {
    /// Read the process environment once. Tests construct the struct directly.
    pub fn capture() -> Self {
        Self {
            home: var_path("HOME"),
            userprofile: var_path("USERPROFILE"),
            xdg_config_home: var_path("XDG_CONFIG_HOME"),
            xdg_data_home: var_path("XDG_DATA_HOME"),
            xdg_state_home: var_path("XDG_STATE_HOME"),
            app_data: var_path("APPDATA"),
            local_app_data: var_path("LOCALAPPDATA"),
            codex_home: trimmed_var_path("CODEX_HOME"),
            claude_config_dir: trimmed_var_path("CLAUDE_CONFIG_DIR"),
            autohand_home: trimmed_var_path("AUTOHAND_HOME"),
            grok_home: trimmed_var_path("GROK_HOME"),
            hermes_home: trimmed_var_path("HERMES_HOME"),
            vibe_home: trimmed_var_path("VIBE_HOME"),
            reasonix_home: trimmed_var_path("REASONIX_HOME"),
            platform: Platform::host(),
            ci: env::var_os("CI").is_some(),
            interactive: env::var("OPEN_SPEC_INTERACTIVE").ok(),
            skills_scope: env::var("OPENSPEC_SKILLS_SCOPE").ok(),
        }
    }

    /// The home directory the pinned path rules use (`HOME`, then `USERPROFILE`).
    pub fn home_dir(&self) -> Option<&Path> {
        self.home
            .as_deref()
            .filter(|path| !path.as_os_str().is_empty())
            .or_else(|| {
                self.userprofile
                    .as_deref()
                    .filter(|path| !path.as_os_str().is_empty())
            })
    }

    pub fn global_config_dir(&self) -> Option<PathBuf> {
        if let Some(base) = configured(&self.xdg_config_home) {
            return Some(base.join(GLOBAL_DIR_NAME));
        }
        match self.platform {
            Platform::Windows => match configured(&self.app_data) {
                Some(base) => Some(base.join(GLOBAL_DIR_NAME)),
                None => self
                    .home_dir()
                    .map(|home| home.join("AppData").join("Roaming").join(GLOBAL_DIR_NAME)),
            },
            Platform::Linux | Platform::MacOs => self
                .home_dir()
                .map(|home| home.join(".config").join(GLOBAL_DIR_NAME)),
        }
    }

    pub fn global_config_path(&self) -> Option<PathBuf> {
        self.global_config_dir()
            .map(|dir| dir.join(GLOBAL_CONFIG_FILE_NAME))
    }

    pub fn global_data_dir(&self) -> Option<PathBuf> {
        if let Some(base) = configured(&self.xdg_data_home) {
            return Some(base.join(GLOBAL_DIR_NAME));
        }
        match self.platform {
            Platform::Windows => match configured(&self.local_app_data) {
                Some(base) => Some(base.join(GLOBAL_DIR_NAME)),
                None => self
                    .home_dir()
                    .map(|home| home.join("AppData").join("Local").join(GLOBAL_DIR_NAME)),
            },
            Platform::Linux | Platform::MacOs => self
                .home_dir()
                .map(|home| home.join(".local").join("share").join(GLOBAL_DIR_NAME)),
        }
    }

    pub fn known_projects_path(&self) -> Option<PathBuf> {
        self.global_data_dir()
            .map(|dir| dir.join(KNOWN_PROJECTS_FILE_NAME))
    }

    /// The pinned noninteractive predicate for init prompts (I5-INIT-04).
    pub fn interactive(&self) -> bool {
        if self.ci {
            return false;
        }
        if self.interactive.as_deref() == Some("0") {
            return false;
        }
        is_stdin_tty()
    }
}

fn configured(value: &Option<PathBuf>) -> Option<&Path> {
    value.as_deref().filter(|path| !path.as_os_str().is_empty())
}

fn var_path(key: &str) -> Option<PathBuf> {
    env::var_os(key)
        .filter(|value| !value.is_empty())
        .map(PathBuf::from)
}

fn trimmed_var_path(key: &str) -> Option<PathBuf> {
    let value = env::var(key).ok()?;
    let trimmed = value.trim();
    (!trimmed.is_empty()).then(|| PathBuf::from(trimmed))
}

fn is_stdin_tty() -> bool {
    #[cfg(unix)]
    unsafe {
        libc_isatty(0) == 1
    }
    #[cfg(not(unix))]
    {
        false
    }
}

#[cfg(unix)]
unsafe fn libc_isatty(fd: i32) -> i32 {
    // `isatty(3)` has no Rust std equivalent. Declaring it here avoids a
    // dependency for the one predicate the flows need.
    unsafe extern "C" {
        fn isatty(fd: i32) -> i32;
    }
    unsafe { isatty(fd) }
}

/// A typed failure carrying the diagnostic code the command layer reports.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IntegrationError {
    pub code: &'static str,
    pub message: String,
    pub fix: Option<String>,
}

impl IntegrationError {
    pub fn new(code: &'static str, message: impl Into<String>) -> Self {
        Self {
            code,
            message: message.into(),
            fix: None,
        }
    }

    pub fn with_fix(mut self, fix: impl Into<String>) -> Self {
        self.fix = Some(fix.into());
        self
    }

    pub fn io(code: &'static str, path: &Path, error: &std::io::Error) -> Self {
        Self::new(code, format!("{}: {error}", path.display()))
    }
}

impl fmt::Display for IntegrationError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.message)
    }
}

impl std::error::Error for IntegrationError {}

/// Read a managed file only when it is a regular file (never a FIFO/device).
pub fn read_regular_text(path: &Path) -> Option<String> {
    fs::metadata(path)
        .ok()
        .filter(|metadata| metadata.is_file())
        .and_then(|_| fs::read_to_string(path).ok())
}

/// Pinned `isGlobalConfigUnreadable`: an existing global config that cannot
/// be read, parsed, or whose JSON root is not an object (array/scalar/null)
/// must never be overwritten by the profile migration or another save.
pub fn global_config_is_unreadable(env: &HostEnv) -> bool {
    let Some(path) = env.global_config_path() else {
        return false;
    };
    if !path.exists() {
        return false;
    }
    let Some(text) = read_regular_text(&path) else {
        return true;
    };
    match serde_json::from_str::<serde_json::Value>(&text) {
        Ok(value) => !value.is_object(),
        Err(_) => true,
    }
}

/// Convert a path to POSIX separators (deterministic output on every host).
pub fn to_posix(path: &Path) -> String {
    path.components()
        .map(|component| component.as_os_str().to_string_lossy())
        .collect::<Vec<_>>()
        .join("/")
}

/// Project-relative POSIX path, `~/...` under home, otherwise absolute POSIX.
pub fn display_path(project: &Path, home: Option<&Path>, path: &Path) -> String {
    let absolute = normalize(path);
    if let Ok(relative) = absolute.strip_prefix(project) {
        if !relative.as_os_str().is_empty() {
            return to_posix(relative);
        }
    }
    if let Some(home) = home {
        let home = normalize(home);
        if let Ok(relative) = absolute.strip_prefix(&home) {
            if !relative.as_os_str().is_empty() {
                return format!("~/{}", to_posix(relative));
            }
        }
    }
    to_posix(&absolute)
}

/// Lexical normalization: make absolute without requiring the path to exist.
pub fn normalize(path: &Path) -> PathBuf {
    if path.is_absolute() {
        path.to_path_buf()
    } else {
        std::env::current_dir()
            .map(|cwd| cwd.join(path))
            .unwrap_or_else(|_| path.to_path_buf())
    }
}

fn lexical_resolve(path: &Path) -> PathBuf {
    use std::path::Component;
    let mut out = PathBuf::new();
    for component in path.components() {
        match component {
            Component::CurDir => {}
            Component::ParentDir => {
                if !out.pop() {
                    out.push(component.as_os_str());
                }
            }
            other => out.push(other.as_os_str()),
        }
    }
    out
}

fn canonicalize_potential(path: &Path) -> Result<PathBuf, String> {
    let mut existing = path.to_path_buf();
    let mut missing: Vec<std::ffi::OsString> = Vec::new();
    loop {
        match fs::symlink_metadata(&existing) {
            Ok(metadata) => {
                if metadata.file_type().is_symlink() {
                    let canonical = fs::canonicalize(&existing).map_err(|_| {
                        format!(
                            "Cannot verify dangling symbolic link: {}",
                            existing.display()
                        )
                    })?;
                    let mut out = canonical;
                    for segment in missing.iter().rev() {
                        out.push(segment);
                    }
                    return Ok(out);
                }
                let canonical = fs::canonicalize(&existing).unwrap_or(existing.clone());
                let mut out = canonical;
                for segment in missing.iter().rev() {
                    out.push(segment);
                }
                return Ok(out);
            }
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                let Some(parent) = existing.parent() else {
                    return Err(format!(
                        "Cannot resolve an existing parent for {}",
                        path.display()
                    ));
                };
                if parent == existing {
                    return Err(format!(
                        "Cannot resolve an existing parent for {}",
                        path.display()
                    ));
                }
                if let Some(name) = existing.file_name() {
                    missing.push(name.to_os_string());
                }
                existing = parent.to_path_buf();
            }
            Err(error) => return Err(error.to_string()),
        }
    }
}

fn path_is_within(base: &Path, target: &Path) -> bool {
    target.strip_prefix(base).is_ok()
}

/// Whether every existing path component from `root` to `target` is reached
/// without a symbolic link. Lexical containment is required first.
pub(crate) fn reaches_without_link_path(root: &Path, target: &Path) -> bool {
    let Ok(relative) = target.strip_prefix(root) else {
        return false;
    };
    let mut current = root.to_path_buf();
    for component in relative.components() {
        current.push(component.as_os_str());
        if fs::symlink_metadata(&current)
            .map(|metadata| metadata.file_type().is_symlink())
            .unwrap_or(false)
        {
            return false;
        }
    }
    true
}

/// Pinned `assertPathWithin`: refuse a path that resolves outside the allowed
/// directory, including through an existing symlink in the target or any parent.
pub fn assert_path_within(allowed_directory: &Path, target_path: &Path) -> Result<(), String> {
    let resolved_directory = lexical_resolve(&normalize(allowed_directory));
    let resolved_target = lexical_resolve(&normalize(target_path));
    if !path_is_within(&resolved_directory, &resolved_target) {
        return Err(format!(
            "Path is outside the allowed directory: {}",
            target_path.display()
        ));
    }
    let canonical_directory = canonicalize_potential(&resolved_directory)?;
    let canonical_target = canonicalize_potential(&resolved_target)?;
    if !path_is_within(&canonical_directory, &canonical_target) {
        return Err(format!(
            "Path is outside the allowed directory: {}",
            target_path.display()
        ));
    }
    Ok(())
}

/// The engine comparator (I5-D-09): case-insensitive code-point primary, then
/// original code-point tie-break.
pub fn compare_strings(left: &str, right: &str) -> std::cmp::Ordering {
    let primary = left
        .chars()
        .map(|ch| ch.to_lowercase().collect::<String>())
        .collect::<String>();
    let other = right
        .chars()
        .map(|ch| ch.to_lowercase().collect::<String>())
        .collect::<String>();
    primary.cmp(&other).then_with(|| left.cmp(right))
}

/// A JSON document with the pinned key order for plan output (I5-PLAN-02).
pub fn plan_json(plan: &Plan) -> serde_json::Value {
    serde_json::to_value(plan.document()).unwrap_or(serde_json::Value::Null)
}

/// The plan JSON bytes, with the pinned `changes`, `notes`, `failures` order.
pub fn plan_json_text(plan: &Plan) -> String {
    to_pretty_json(&plan.document())
}

/// Pretty JSON with the pinned two-space indent and trailing newline.
pub fn to_pretty_json<T: Serialize>(value: &T) -> String {
    let mut text = serde_json::to_string_pretty(value).unwrap_or_else(|_| "null".to_owned());
    text.push('\n');
    text
}

// ── Known projects (I5-INIT-19, I5-UPD-15, I5-ENV-04) ───────────────────────

const MAX_KNOWN_PROJECTS_BYTES: u64 = 1024 * 1024;

fn project_state(path: &Path) -> &'static str {
    match std::fs::metadata(path.join(OPENSPEC_DIR_NAME)) {
        Ok(metadata) if metadata.is_dir() => "project",
        Ok(_) => "gone",
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => "gone",
        Err(_) => "unknown",
    }
}

fn is_plain_path(entry: &str) -> bool {
    let path = Path::new(entry);
    path.is_absolute()
        && !entry
            .chars()
            .any(|ch| ch.is_control() || ('\u{7f}'..='\u{9f}').contains(&ch))
}

fn recorded_paths(path: &Path) -> Vec<String> {
    let Ok(metadata) = std::fs::metadata(path) else {
        return Vec::new();
    };
    if metadata.len() > MAX_KNOWN_PROJECTS_BYTES {
        return Vec::new();
    }
    let Some(text) = read_regular_text(path) else {
        return Vec::new();
    };
    let Ok(value) = serde_json::from_str::<serde_json::Value>(&text) else {
        return Vec::new();
    };
    let Some(items) = value.get("projects").and_then(serde_json::Value::as_array) else {
        return Vec::new();
    };
    let mut seen = std::collections::BTreeSet::new();
    items
        .iter()
        .filter_map(serde_json::Value::as_str)
        .filter(|entry| is_plain_path(entry))
        .filter(|entry| seen.insert((*entry).to_owned()))
        .map(str::to_owned)
        .collect()
}

/// The recorded projects that still hold `openspec/`.
fn sort_known_projects(values: &mut [String]) {
    values.sort_by_key(|entry| entry.encode_utf16().collect::<Vec<u16>>());
}

pub fn read_known_projects(env: &HostEnv) -> Vec<String> {
    let Some(path) = env.known_projects_path() else {
        return Vec::new();
    };
    recorded_paths(&path)
        .into_iter()
        .filter(|project| project_state(Path::new(project)) == "project")
        .collect()
}

/// Note a project as using OpenSpec. Silent best-effort: failures never change
/// the command's outcome.
pub fn remember_project(env: &HostEnv, project: &Path) {
    let Some(path) = env.known_projects_path() else {
        return;
    };
    let canonical = std::fs::canonicalize(project).unwrap_or_else(|_| project.to_path_buf());
    let canonical_text = canonical.to_string_lossy().into_owned();
    if project_state(&canonical) != "project" {
        return;
    }
    let recorded = recorded_paths(&path);
    if recorded.iter().any(|entry| entry == &canonical_text) {
        return;
    }
    let mut kept: Vec<String> = recorded
        .into_iter()
        .filter(|entry| project_state(Path::new(entry)) != "gone")
        .collect();
    kept.push(canonical_text);
    sort_known_projects(&mut kept);
    let content = format!(
        "{}\n",
        serde_json::to_string_pretty(&serde_json::json!({ "projects": kept }))
            .unwrap_or_else(|_| "{\"projects\":[]}".to_owned())
    );
    let _ = write_atomic_umask(&path, &content);
}

fn write_atomic_umask(path: &Path, content: &str) -> std::io::Result<()> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let temporary = path.with_extension(format!("tmp.{}", std::process::id()));
    std::fs::write(&temporary, content)?;
    std::fs::rename(&temporary, path)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn known_projects_sort_by_utf16_code_units() {
        let mut values = vec!["\u{e000}".to_owned(), "\u{1f600}".to_owned()];
        sort_known_projects(&mut values);
        assert_eq!(values, ["\u{1f600}", "\u{e000}"]);
    }
}
