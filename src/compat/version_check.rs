//! I18 standalone version check, update note, installer source/target/runner
//! and logical standalone command helpers.
//!
//! The Engine compat mapping is standalone (I5-D-12): checks use the pinned
//! GitHub releases Atom feed through the bounded `curl` transport, never an npm
//! registry, and `canSelfUpgrade` is always false (I18-D-03/I18-D-04).

use crate::compat::{
    env::{Env, Platform},
    network::{self, HttpMethod, HttpRequest, MAX_RESPONSE_BYTES},
    telemetry,
};
use serde::Serialize;
use std::{
    env as std_env,
    io::IsTerminal,
    path::{Path, PathBuf},
    process::{Command, Stdio},
    time::{Duration, Instant},
};

pub const CURRENT_VERSION: &str = "2.4.1";
pub const RELEASES_URL: &str = "https://github.com/Fission-AI/OpenSpec/releases";
pub const RELEASES_ATOM_URL: &str = "https://github.com/Fission-AI/OpenSpec/releases.atom";
pub const INSTALLER_BASE: &str =
    "https://raw.githubusercontent.com/Fission-AI/OpenSpec/main/scripts/binary";
pub const POSIX_RUNNER: &str = "f=$(mktemp) || exit 1; { curl -fsSL \"$1\" -o \"$f\" 2>/dev/null || wget -q -O \"$f\" \"$1\"; } && sh \"$f\"; s=$?; rm -f \"$f\"; exit $s";
pub const WINDOWS_RUNNER: &str = "irm $env:OPENSPEC_INSTALLER_URL | iex";

const CHECK_TIMEOUT_MS: u64 = 1500;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UpdateStatus {
    Available,
    Current,
    Disabled,
    Offline,
}

impl UpdateStatus {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Available => "available",
            Self::Current => "current",
            Self::Disabled => "disabled",
            Self::Offline => "offline",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CliUpdateCheck {
    pub status: UpdateStatus,
    pub latest: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct UpdateReport {
    pub status: &'static str,
    pub latest: Option<String>,
    pub command: Option<String>,
    #[serde(rename = "canSelfUpgrade")]
    pub can_self_upgrade: bool,
}

/// Strict version text safe to print (pinned `SAFE_VERSION`).
pub fn is_safe_version(version: &str) -> bool {
    let mut build_split = version.splitn(2, '+');
    let main = build_split.next().unwrap_or("");
    if let Some(build) = build_split.next()
        && (build.is_empty()
            || build.len() > 64
            || !build
                .bytes()
                .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'.' | b'-')))
    {
        return false;
    }
    let (core, prerelease) = match main.split_once('-') {
        Some((core, prerelease)) => (core, Some(prerelease)),
        None => (main, None),
    };
    if let Some(prerelease) = prerelease
        && (prerelease.is_empty()
            || prerelease.len() > 64
            || !prerelease
                .bytes()
                .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'.' | b'-')))
    {
        return false;
    }
    let mut parts = core.split('.');
    (0..3).all(|_| {
        parts.next().is_some_and(|part| {
            !part.is_empty() && part.len() <= 10 && part.bytes().all(|byte| byte.is_ascii_digit())
        })
    }) && parts.next().is_none()
}

/// Installer release argument shape (pinned `RELEASE_VERSION`).
pub fn is_install_release(version: &str) -> bool {
    if version == "latest" {
        return true;
    }
    let rest = version.strip_prefix('v').unwrap_or(version);
    let (core, prerelease) = match rest.split_once('-') {
        Some((core, prerelease)) => (core, Some(prerelease)),
        None => (rest, None),
    };
    let mut parts = core.split('.');
    let valid_core = (0..3).all(|_| {
        parts.next().is_some_and(|part| {
            !part.is_empty() && part.len() <= 10 && part.bytes().all(|byte| byte.is_ascii_digit())
        })
    }) && parts.next().is_none();
    if !valid_core {
        return false;
    }
    match prerelease {
        None => true,
        Some(value) => {
            !value.is_empty()
                && value.len() <= 64
                && value
                    .bytes()
                    .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'.' | b'-'))
        }
    }
}

fn parse_core_component(component: &str) -> u64 {
    let digits: String = component
        .chars()
        .take_while(|character| character.is_ascii_digit())
        .collect();
    digits.parse().unwrap_or(0)
}

fn compare_numeric_identifiers(left: &str, right: &str) -> i32 {
    let left = left.trim_start_matches('0');
    let right = right.trim_start_matches('0');
    if left.len() != right.len() {
        return if left.len() > right.len() { 1 } else { -1 };
    }
    if left == right {
        0
    } else if left > right {
        1
    } else {
        -1
    }
}

fn compare_prerelease(left: &str, right: &str) -> i32 {
    if left == right {
        return 0;
    }
    if left.is_empty() {
        return 1;
    }
    if right.is_empty() {
        return -1;
    }
    let left_parts: Vec<&str> = left.split('.').collect();
    let right_parts: Vec<&str> = right.split('.').collect();
    let length = left_parts.len().max(right_parts.len());
    for index in 0..length {
        let (Some(left_part), Some(right_part)) = (left_parts.get(index), right_parts.get(index))
        else {
            if left_parts.get(index).is_none() {
                return -1;
            }
            return 1;
        };
        let left_numeric =
            !left_part.is_empty() && left_part.bytes().all(|byte| byte.is_ascii_digit());
        let right_numeric =
            !right_part.is_empty() && right_part.bytes().all(|byte| byte.is_ascii_digit());
        if left_numeric && right_numeric {
            let order = compare_numeric_identifiers(left_part, right_part);
            if order != 0 {
                return order;
            }
            continue;
        }
        if left_numeric != right_numeric {
            return if left_numeric { -1 } else { 1 };
        }
        if left_part != right_part {
            return if left_part > right_part { 1 } else { -1 };
        }
    }
    0
}

/// Compare SemVer-ish versions: 1 when `left > right`, -1 when `left < right`.
pub fn compare_versions(left: &str, right: &str) -> i32 {
    fn parse(version: &str) -> ([u64; 3], &str) {
        let trimmed = version.trim();
        let without_v = trimmed.strip_prefix('v').unwrap_or(trimmed);
        let without_build = without_v.split('+').next().unwrap_or("");
        let (core, prerelease) = match without_build.split_once('-') {
            Some((core, prerelease)) => (core, prerelease),
            None => (without_build, ""),
        };
        let mut numbers = [0u64; 3];
        for (index, part) in core.split('.').take(3).enumerate() {
            numbers[index] = parse_core_component(part);
        }
        (numbers, prerelease)
    }

    let (left_numbers, left_prerelease) = parse(left);
    let (right_numbers, right_prerelease) = parse(right);
    for index in 0..3 {
        if left_numbers[index] > right_numbers[index] {
            return 1;
        }
        if left_numbers[index] < right_numbers[index] {
            return -1;
        }
    }
    compare_prerelease(left_prerelease, right_prerelease)
}

/// Extract unique `v<X.Y.Z>` release tags in feed order, filtered by `SAFE_VERSION`.
pub fn extract_feed_tags(feed: &str) -> Vec<String> {
    const MARKER: &str = "/releases/tag/v";
    let bytes = feed.as_bytes();
    let mut tags = Vec::new();
    let mut cursor = 0;
    while let Some(relative) = feed[cursor..].find(MARKER) {
        let start = cursor + relative + MARKER.len();
        let mut index = start;
        let mut valid = true;
        for part in 0..3 {
            let digit_start = index;
            while index < bytes.len() && bytes[index].is_ascii_digit() {
                index += 1;
            }
            if index == digit_start {
                valid = false;
                break;
            }
            if part < 2 {
                if index < bytes.len() && bytes[index] == b'.' {
                    index += 1;
                } else {
                    valid = false;
                    break;
                }
            }
        }
        if valid && index < bytes.len() && bytes[index] == b'"' {
            let tag = &feed[start..index];
            if is_safe_version(tag) && !tags.iter().any(|existing| existing == tag) {
                tags.push(tag.to_owned());
            }
            cursor = index + 1;
        } else if start >= feed.len() {
            break;
        } else {
            let advance = feed[start..]
                .chars()
                .next()
                .map(char::len_utf8)
                .unwrap_or(1);
            cursor = start + advance;
        }
    }
    tags
}

fn remaining(deadline: Instant) -> Option<Duration> {
    let now = Instant::now();
    (deadline > now).then(|| deadline - now)
}

fn fetch_latest_standalone_release() -> Option<String> {
    let deadline = Instant::now() + Duration::from_millis(CHECK_TIMEOUT_MS);
    let feed_timeout = remaining(deadline)?;
    let feed = network::https_request(&HttpRequest {
        method: HttpMethod::Get,
        url: RELEASES_ATOM_URL,
        body: None,
        follow_redirects: true,
        timeout: feed_timeout,
    })
    .ok()?;
    if feed.status != 200 || feed.body.len() > MAX_RESPONSE_BYTES {
        return None;
    }
    let body = String::from_utf8_lossy(&feed.body);
    let versions = extract_feed_tags(&body);
    for version in versions {
        if compare_versions(&version, CURRENT_VERSION) <= 0 {
            return Some(version);
        }
        let timeout = remaining(deadline)?;
        let probe_url = format!("{RELEASES_URL}/download/v{version}/SHA256SUMS");
        let probe = network::https_request(&HttpRequest {
            method: HttpMethod::Get,
            url: &probe_url,
            body: None,
            follow_redirects: false,
            timeout,
        })
        .ok()?;
        if probe.status == 200 || (300..400).contains(&probe.status) {
            return Some(version);
        }
        if probe.status == 404 {
            continue;
        }
        return None;
    }
    None
}

fn is_check_enabled(requested: bool) -> bool {
    if std_env::var_os("OPENSPEC_NO_UPDATE_CHECK").is_some() {
        return false;
    }
    if std_env::var_os("NODE_ENV")
        .map(|value| value.to_string_lossy() == "test")
        .unwrap_or(false)
    {
        return false;
    }
    if requested {
        return true;
    }
    telemetry::is_telemetry_enabled()
}

/// Standalone release check. `requested` is an explicit `version --check`.
pub fn check_for_cli_update(requested: bool) -> CliUpdateCheck {
    if !is_check_enabled(requested) {
        return CliUpdateCheck {
            status: UpdateStatus::Disabled,
            latest: None,
        };
    }
    let latest = fetch_latest_standalone_release();
    match latest {
        None => CliUpdateCheck {
            status: UpdateStatus::Offline,
            latest: None,
        },
        Some(latest) => {
            let status = if compare_versions(&latest, CURRENT_VERSION) > 0 {
                UpdateStatus::Available
            } else {
                UpdateStatus::Current
            };
            CliUpdateCheck {
                status,
                latest: Some(latest),
            }
        }
    }
}

/// The logical standalone binary path: the sibling `openspec` shim when
/// present beside the running Engine, otherwise the current executable.
pub fn logical_standalone_binary_path() -> Option<PathBuf> {
    let current = std_env::current_exe().ok()?;
    let parent = current.parent()?;
    let shim_name = if cfg!(windows) {
        "openspec.exe"
    } else {
        "openspec"
    };
    let shim = parent.join(shim_name);
    if shim.exists() {
        Some(shim)
    } else {
        Some(current)
    }
}

pub fn standalone_upgrade_command_for(
    binary: &Path,
    first_on_path: Option<&Path>,
    platform: Platform,
) -> String {
    if first_on_path.is_some_and(|first| network::same_path_with_platform(first, binary, platform))
    {
        return "openspec install".to_owned();
    }
    let value = binary.to_string_lossy();
    if platform == Platform::Windows {
        format!("& '{}' install", value.replace('\'', "''"))
    } else {
        format!("'{}' install", value.replace('\'', "'\\''"))
    }
}

fn standalone_upgrade_command() -> Option<String> {
    let binary = logical_standalone_binary_path()?;
    let first = network::find_copies_on_path("openspec").into_iter().next();
    Some(standalone_upgrade_command_for(
        &binary,
        first.as_deref(),
        Platform::host(),
    ))
}

pub fn build_update_report(check: CliUpdateCheck) -> UpdateReport {
    let command = if check.status == UpdateStatus::Available {
        standalone_upgrade_command()
    } else {
        None
    };
    UpdateReport {
        status: check.status.as_str(),
        latest: check.latest,
        command,
        can_self_upgrade: false,
    }
}

pub fn human_version_lines(update: Option<&UpdateReport>) -> Vec<String> {
    let mut lines = vec![format!("OpenSpec {CURRENT_VERSION} (standalone)")];
    let Some(update) = update else {
        return lines;
    };
    match update.status {
        "available" => {
            if let Some(latest) = &update.latest {
                lines.push(format!("Update available: {latest}"));
            }
            if let Some(command) = &update.command {
                lines.push(format!("  {command}"));
            }
        }
        "current" => lines.push("OpenSpec is up to date.".to_owned()),
        "disabled" => lines.push("Update check disabled.".to_owned()),
        _ => lines.push("Could not check for updates.".to_owned()),
    }
    lines
}

pub fn human_update_note(latest: &str, command: Option<&str>) -> Vec<String> {
    let mut lines = vec![
        String::new(),
        format!("A newer OpenSpec CLI is available (v{CURRENT_VERSION} → v{latest})."),
    ];
    if let Some(command) = command {
        lines.push(format!("  {command}"));
    }
    lines.push("  Then run \"openspec update\" again to pick up new workflows.".to_owned());
    lines
}

fn update_usage_error(message: &str) -> i32 {
    eprintln!("error: {message}");
    1
}

fn print_update_help() {
    println!("Usage: pentapro compat openspec update [path] [options]");
    println!();
    println!("Update OpenSpec instruction files");
    println!();
    println!("Options:");
    println!(
        "  --force       Rewrite current skills and discard affected global skill edits without prompting"
    );
    println!("  --dry-run     Report what the update would change without writing anything");
    println!("  --json        With --dry-run, print the planned changes as JSON");
    println!("  -h, --help    Show this help");
}

struct ParsedUpdate {
    path: Option<PathBuf>,
    force: bool,
    dry_run: bool,
    json: bool,
}

fn parse_update_args(args: &[String]) -> Result<ParsedUpdate, i32> {
    let mut parsed = ParsedUpdate {
        path: None,
        force: false,
        dry_run: false,
        json: false,
    };
    for argument in args {
        match argument.as_str() {
            "-h" | "--help" => {
                print_update_help();
                return Err(0);
            }
            "--force" => parsed.force = true,
            "--dry-run" => parsed.dry_run = true,
            "--json" => parsed.json = true,
            other if other.starts_with('-') => {
                return Err(update_usage_error(&format!("unknown option '{other}'")));
            }
            other if parsed.path.is_none() => parsed.path = Some(PathBuf::from(other)),
            _ => return Err(update_usage_error("too many arguments")),
        }
    }
    Ok(parsed)
}

/// `compat openspec update` with the Engine live-update note and without any
/// package-manager prompt, spawn or re-run (I18-R4).
pub fn cli_update(args: &[String]) -> i32 {
    let parsed = match parse_update_args(args) {
        Ok(parsed) => parsed,
        Err(code) => return code,
    };
    if parsed.json && !parsed.dry_run {
        // Usage/argument validation failure: skip action hooks.
        eprintln!("--json is only available with --dry-run.");
        return 1;
    }
    crate::compat::telemetry::begin_action("update", parsed.json);
    if parsed.dry_run {
        return crate::compat::integrations::cli::cli_update(args);
    }

    let available_latest = {
        let check = check_for_cli_update(false);
        (check.status == UpdateStatus::Available)
            .then_some(check.latest)
            .flatten()
    };

    let options = crate::compat::integrations::UpdateOptions {
        path: parsed.path,
        force: parsed.force,
        dry_run: false,
        json: false,
    };
    match crate::compat::integrations::update::run(
        &crate::compat::integrations::HostEnv::capture(),
        &options,
    ) {
        Ok(outcome) => {
            for line in &outcome.lines {
                println!("{line}");
            }
            if let Some(latest) = available_latest {
                let command = standalone_upgrade_command();
                for line in human_update_note(&latest, command.as_deref()) {
                    println!("{line}");
                }
            }
            crate::compat::tips::maybe_show_standalone_tip(!std::io::stderr().is_terminal());
            outcome.exit_code
        }
        Err(error) => {
            eprintln!("✖ Error: {}", error.message);
            if let Some(fix) = &error.fix {
                eprintln!("Fix: {fix}");
            }
            1
        }
    }
}

#[derive(Debug)]
pub struct InstallTarget {
    pub dir: PathBuf,
    pub name: String,
}

fn windows_path_components(path: &str) -> (String, bool, Vec<String>) {
    let normalized = path.replace('/', "\\");
    let (prefix, rest, rooted) = if let Some(rest) = normalized.strip_prefix("\\\\") {
        let mut parts = rest.splitn(3, '\\');
        let server = parts.next().unwrap_or("");
        let share = parts.next().unwrap_or("");
        let remainder = parts.next().unwrap_or("");
        if server.is_empty() || share.is_empty() {
            ("\\\\".to_owned(), remainder.to_owned(), true)
        } else {
            (format!("\\\\{server}\\{share}"), remainder.to_owned(), true)
        }
    } else if let Some(rest) = normalized.strip_prefix("\\") {
        ("".to_owned(), rest.to_owned(), true)
    } else if normalized.len() >= 2
        && normalized.as_bytes()[1] == b':'
        && normalized.as_bytes()[0].is_ascii_alphabetic()
    {
        let prefix = normalized[..2].to_owned();
        let remainder = &normalized[2..];
        if let Some(rest) = remainder.strip_prefix('\\') {
            (prefix, rest.to_owned(), true)
        } else {
            (prefix, remainder.to_owned(), false)
        }
    } else {
        ("".to_owned(), normalized, false)
    };
    let components = rest
        .split('\\')
        .filter(|part| !part.is_empty() && *part != ".")
        .map(str::to_owned)
        .collect();
    (prefix, rooted, components)
}

fn normalize_windows_components(prefix: &str, rooted: bool, components: Vec<String>) -> String {
    let mut normalized: Vec<String> = Vec::new();
    for component in components {
        if component == ".." {
            if normalized.last().is_some_and(|last| last != "..") {
                normalized.pop();
            } else if !rooted {
                normalized.push(component);
            }
        } else {
            normalized.push(component);
        }
    }
    let body = normalized.join("\\");
    if prefix.starts_with("\\\\") {
        if body.is_empty() {
            prefix.to_owned()
        } else {
            format!("{prefix}\\{body}")
        }
    } else if !prefix.is_empty() {
        if body.is_empty() {
            format!("{prefix}\\")
        } else {
            format!("{prefix}\\{body}")
        }
    } else if rooted {
        if body.is_empty() {
            "\\".to_owned()
        } else {
            format!("\\{body}")
        }
    } else {
        body
    }
}

fn windows_join_absolute(base: &str, child: &str) -> String {
    let (base_prefix, base_rooted, mut components) = windows_path_components(base);
    let normalized_child = child.trim().replace('/', "\\");
    let trimmed = normalized_child.trim_start_matches('\\');
    if !trimmed.is_empty() {
        for component in trimmed.split('\\') {
            if component.is_empty() || component == "." {
                continue;
            }
            components.push(component.to_owned());
        }
    }
    normalize_windows_components(&base_prefix, base_rooted, components)
}

impl InstallTarget {
    fn literal_posix_path(&self) -> String {
        let mut joined = self.dir.to_string_lossy().into_owned();
        joined.push('/');
        joined.push_str(&self.name);
        joined
    }

    fn literal_windows_path(&self) -> String {
        let mut joined = self.dir.to_string_lossy().into_owned();
        joined.push('\\');
        joined.push_str(&self.name);
        joined
    }

    /// Fallible safety resolution: returns `Err(())` when the host filesystem
    /// path shape cannot be resolved safely (for example Windows drive-relative
    /// symlink targets or reparse resolution failures). Non-host platform values
    /// use the pure lexical join for portable unit assertions.
    pub fn try_resolved_path(&self, platform: Platform) -> Result<PathBuf, ()> {
        if platform == Platform::Windows {
            if cfg!(windows) {
                if !self.dir.is_absolute() || !self.dir.has_root() {
                    return Err(());
                }
                network::try_resolve_potential_path(Path::new(&self.literal_windows_path()))
            } else {
                Ok(PathBuf::from(windows_join_absolute(
                    &self.dir.to_string_lossy(),
                    &self.name,
                )))
            }
        } else if cfg!(windows) {
            let joined = self.literal_posix_path();
            Ok(network::normalize_absolute(Path::new(&joined)))
        } else {
            network::try_resolve_potential_path(Path::new(&self.literal_posix_path()))
        }
    }

    /// Resolve the installed file path using the host installer join rules
    /// (POSIX literal `<dir>/<name>` concatenation; Windows
    /// Join-Path/path-combine) and then filesystem symlink/`..` resolution.
    #[allow(dead_code)]
    pub fn resolved_path(&self, platform: Platform) -> PathBuf {
        self.try_resolved_path(platform).unwrap_or_else(|_| {
            let literal = if platform == Platform::Windows {
                self.literal_windows_path()
            } else {
                self.literal_posix_path()
            };
            network::normalize_absolute(Path::new(&literal))
        })
    }
}

pub struct InstallEnv<'a> {
    pub install_dir: Option<&'a str>,
    pub install_name: Option<&'a str>,
    pub home: Option<&'a Path>,
    pub local_app_data: Option<&'a Path>,
}

const MISSING_HOME: &str = "Could not resolve the home directory for the standalone install.";

/// Resolve the installer target with the Engine fail-closed policy (I18-D-04).
pub fn resolve_install_target(
    platform: Platform,
    install_env: &InstallEnv<'_>,
) -> Result<InstallTarget, String> {
    let default_name = if platform == Platform::Windows {
        "openspec.exe"
    } else {
        "openspec"
    };
    if let Some(dir) = install_env.install_dir.filter(|value| !value.is_empty()) {
        // Resolve initial Windows drive/root-relative dirs to absolute using OS
        // semantics; if that fails, retain the raw text so try_resolved_path
        // fails closed before spawn instead of passing a non-absolute target.
        let resolved_dir = network::make_absolute_preserving_checked(Path::new(dir))
            .unwrap_or_else(|_| PathBuf::from(dir));
        let name = install_env
            .install_name
            .filter(|value| !value.is_empty())
            .unwrap_or(default_name)
            .to_owned();
        return Ok(InstallTarget {
            dir: resolved_dir,
            name,
        });
    }
    if platform == Platform::Windows {
        let base = match install_env
            .local_app_data
            .filter(|path| !path.as_os_str().is_empty())
        {
            Some(path) => path.to_path_buf(),
            None => {
                let home = install_env
                    .home
                    .filter(|path| !path.as_os_str().is_empty())
                    .ok_or_else(|| MISSING_HOME.to_owned())?;
                home.join("AppData").join("Local")
            }
        };
        let dir = network::normalize_absolute(&base.join("Programs").join("openspec"));
        return Ok(InstallTarget {
            dir,
            name: default_name.to_owned(),
        });
    }
    let home = install_env
        .home
        .filter(|path| !path.as_os_str().is_empty())
        .ok_or_else(|| MISSING_HOME.to_owned())?;
    let dir = network::normalize_absolute(&home.join(".local").join("bin"));
    Ok(InstallTarget {
        dir,
        name: default_name.to_owned(),
    })
}

pub fn installer_base_from(
    releases_url: Option<&str>,
    download_url: Option<&str>,
) -> Result<String, String> {
    if let Some(value) = releases_url.filter(|value| !value.is_empty()) {
        network::check_source("OPENSPEC_RELEASES_URL", value)?;
    }
    if let Some(value) = download_url.filter(|value| !value.is_empty()) {
        return network::check_source("OPENSPEC_DOWNLOAD_URL", value);
    }
    Ok(INSTALLER_BASE.to_owned())
}

fn nonempty_env(name: &str) -> Option<String> {
    std_env::var_os(name)
        .filter(|value| !value.is_empty())
        .map(|value| value.to_string_lossy().into_owned())
}

fn installer_script_name(platform: Platform) -> &'static str {
    if platform == Platform::Windows {
        "install.ps1"
    } else {
        "install.sh"
    }
}

fn installer_invocation(
    platform: Platform,
    script_url: &str,
    target: &InstallTarget,
    explicit_version: Option<&str>,
) -> (String, Vec<String>, Vec<(String, String)>) {
    let (program, args) = if platform == Platform::Windows {
        (
            "powershell.exe".to_owned(),
            vec![
                "-NoProfile".to_owned(),
                "-ExecutionPolicy".to_owned(),
                "Bypass".to_owned(),
                "-Command".to_owned(),
                WINDOWS_RUNNER.to_owned(),
            ],
        )
    } else {
        (
            "sh".to_owned(),
            vec![
                "-c".to_owned(),
                POSIX_RUNNER.to_owned(),
                "openspec-install".to_owned(),
                script_url.to_owned(),
            ],
        )
    };
    let mut envs = vec![
        (
            "OPENSPEC_INSTALL_DIR".to_owned(),
            target.dir.to_string_lossy().into_owned(),
        ),
        ("OPENSPEC_INSTALL_NAME".to_owned(), target.name.clone()),
    ];
    if platform == Platform::Windows {
        envs.push(("OPENSPEC_INSTALLER_URL".to_owned(), script_url.to_owned()));
    }
    if let Some(version) = explicit_version.filter(|version| *version != "latest") {
        envs.push(("OPENSPEC_VERSION".to_owned(), version.to_owned()));
    }
    (program, args, envs)
}

fn run_installer(
    platform: Platform,
    script_url: &str,
    target: &InstallTarget,
    explicit_version: Option<&str>,
) -> Result<(), String> {
    let failure = || format!("The standalone install did not finish (installer: {script_url}).");
    let (program, args, envs) =
        installer_invocation(platform, script_url, target, explicit_version);
    let mut command = Command::new(program);
    command.args(args);
    for (key, value) in envs {
        command.env(key, value);
    }
    command.stdin(Stdio::inherit());
    command.stdout(Stdio::inherit());
    command.stderr(Stdio::inherit());
    let status = command.status().map_err(|_| failure())?;
    if !status.success() {
        return Err(failure());
    }
    Ok(())
}

/// Real standalone install: validation, source, target, collision refusal,
/// pinned installer runner and success output lines (I18-R5).
pub fn install_standalone(version: Option<&str>) -> Result<Vec<String>, String> {
    if let Some(version) = version
        && version != "latest"
        && !is_install_release(version)
    {
        return Err(format!(
            "Not a release version: {version}. Use one like 1.15.0, or leave it out for the latest."
        ));
    }
    let platform = Platform::host();
    let source_base = installer_base_from(
        nonempty_env("OPENSPEC_RELEASES_URL").as_deref(),
        nonempty_env("OPENSPEC_DOWNLOAD_URL").as_deref(),
    )?;
    let script_url = format!("{source_base}/{}", installer_script_name(platform));

    let env = Env::capture();
    let install_dir = nonempty_env("OPENSPEC_INSTALL_DIR");
    let install_name = nonempty_env("OPENSPEC_INSTALL_NAME");
    let target = resolve_install_target(
        platform,
        &InstallEnv {
            install_dir: install_dir.as_deref(),
            install_name: install_name.as_deref(),
            home: env.home.as_deref(),
            local_app_data: env.local_app_data.as_deref(),
        },
    )?;

    let installed_path = match target.try_resolved_path(platform) {
        Ok(path) => path,
        Err(()) => {
            let literal = if platform == Platform::Windows {
                target.literal_windows_path()
            } else {
                target.literal_posix_path()
            };
            return Err(format!(
                "Refusing to install the standalone binary over the running PentaPRO Engine or openspec shim: {literal}. Choose another OPENSPEC_INSTALL_DIR or OPENSPEC_INSTALL_NAME."
            ));
        }
    };
    if let Ok(current_exe) = std_env::current_exe() {
        let mut protected = vec![current_exe.clone()];
        if let Some(parent) = current_exe.parent() {
            let shim = parent.join(if platform == Platform::Windows {
                "openspec.exe"
            } else {
                "openspec"
            });
            protected.push(shim);
        }
        if protected.iter().any(|candidate| {
            network::same_path_potential_with_platform(&installed_path, candidate, platform)
        }) {
            return Err(format!(
                "Refusing to install the standalone binary over the running PentaPRO Engine or openspec shim: {}. Choose another OPENSPEC_INSTALL_DIR or OPENSPEC_INSTALL_NAME.",
                installed_path.display()
            ));
        }
    }

    run_installer(
        platform,
        &script_url,
        &target,
        version.filter(|version| *version != "latest"),
    )?;

    let default_name = if platform == Platform::Windows {
        "openspec.exe"
    } else {
        "openspec"
    };
    // Outcome classification uses the configured target name, not the resolved
    // filesystem basename (a default-name symlink still gets default outcomes;
    // path-like custom names such as `./openspec` do not).
    let default_name_matches = if platform == Platform::Windows {
        target.name.eq_ignore_ascii_case(default_name)
    } else {
        target.name == default_name
    };
    let first = if default_name_matches {
        network::find_copies_on_path("openspec").into_iter().next()
    } else {
        None
    };
    let runs_standalone = first
        .as_ref()
        .is_some_and(|first| network::same_path_with_platform(first, &installed_path, platform));
    let mut lines = Vec::new();
    lines.push(String::new());
    if runs_standalone {
        lines.push("openspec now runs the standalone copy.".to_owned());
    } else if let Some(first) = &first {
        lines.push(format!(
            "{} comes first on your PATH, so it still runs.",
            first.display()
        ));
    } else if default_name_matches {
        lines.push("Open a new terminal so it picks up the new PATH.".to_owned());
    }
    lines.push("Check with 'openspec version'; it shows (standalone).".to_owned());
    Ok(lines)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn semver_comparison_matches_the_pinned_rules() {
        assert_eq!(compare_versions("1.7.0", "1.6.0"), 1);
        assert_eq!(compare_versions("1.6.0", "1.7.0"), -1);
        assert_eq!(compare_versions("1.6.0", "1.6.0"), 0);
        assert_eq!(compare_versions("1.10.0", "1.9.0"), 1);
        assert_eq!(compare_versions("1.7.0-beta.1", "1.7.0"), -1);
        assert_eq!(compare_versions("1.7.0-beta.10", "1.7.0-beta.2"), 1);
        assert_eq!(compare_versions("1.7.0-1", "1.7.0-alpha"), -1);
        assert_eq!(compare_versions("1.7.0-beta.1.1", "1.7.0-beta.1"), 1);
        assert_eq!(compare_versions("v1.7.0", "1.6.0"), 1);
        assert_eq!(compare_versions("1.7", "1.7.0"), 0);
        assert_eq!(compare_versions("1.7.0+build.5", "1.7.0"), 0);
    }

    #[test]
    fn safe_versions_and_tags() {
        assert!(is_safe_version("2.4.1"));
        assert!(is_safe_version("2.4.1-beta.1+abc"));
        assert!(!is_safe_version("2.4.1\n"));
        assert!(!is_safe_version(&format!("9.9.9-{}", "a".repeat(500))));
        let feed = concat!(
            "<link href=\"https://github.com/Fission-AI/OpenSpec/releases/tag/v2.5.0\"/>",
            "<link href=\"https://github.com/Fission-AI/OpenSpec/releases/tag/v2.5.0-beta.1\"/>",
            "<link href=\"https://github.com/Fission-AI/OpenSpec/releases/tag/v2.4.1\"/>",
            "<link href=\"https://github.com/Fission-AI/OpenSpec/releases/tag/v2.5.0\"/>"
        );
        assert_eq!(extract_feed_tags(feed), vec!["2.5.0", "2.4.1"]);
    }

    #[test]
    fn install_release_shape() {
        for valid in [
            "latest",
            "2.4.1",
            "v2.3.0",
            "v0.0.1",
            "1.15.0-beta.1",
            "v10.20.30-rc-1",
        ] {
            assert!(is_install_release(valid), "{valid}");
        }
        for invalid in [
            "",
            "v",
            "2.2",
            "2.2.0.1",
            "2.2.0+build",
            "latest ",
            "v2.3.0-",
            "v2.3.0-beta+build",
            "vv2.3.0",
            "v2.3.0-beta_1",
        ] {
            assert!(!is_install_release(invalid), "{invalid}");
        }
    }

    #[test]
    fn quote_command_accounts_for_apostrophes() {
        let path = Path::new("/tmp/it's bin/openspec");
        assert_eq!(
            standalone_upgrade_command_for(path, None, Platform::Linux),
            "'/tmp/it'\\''s bin/openspec' install"
        );
        assert_eq!(
            standalone_upgrade_command_for(
                Path::new("C:\\it's\\openspec.exe"),
                None,
                Platform::Windows
            ),
            "& 'C:\\it''s\\openspec.exe' install"
        );
    }

    #[test]
    fn target_resolution_and_source_validation() {
        let home =
            std::env::temp_dir().join(format!("pentapro-i18-target-home-{}", std::process::id()));
        let target = resolve_install_target(
            Platform::Linux,
            &InstallEnv {
                install_dir: None,
                install_name: Some("ignored"),
                home: Some(&home),
                local_app_data: None,
            },
        )
        .unwrap();
        assert_eq!(
            target.dir,
            network::normalize_absolute(&home.join(".local").join("bin"))
        );
        assert_eq!(target.name, "openspec");

        let target = resolve_install_target(
            Platform::Linux,
            &InstallEnv {
                install_dir: Some("relative/bin"),
                install_name: Some(""),
                home: None,
                local_app_data: None,
            },
        )
        .unwrap();
        assert!(target.dir.is_absolute());
        assert_eq!(target.name, "openspec");

        let target = resolve_install_target(
            Platform::Linux,
            &InstallEnv {
                install_dir: Some("relative/bin"),
                install_name: Some("custom"),
                home: None,
                local_app_data: None,
            },
        )
        .unwrap();
        assert_eq!(target.name, "custom");

        let missing_home = resolve_install_target(
            Platform::Linux,
            &InstallEnv {
                install_dir: None,
                install_name: None,
                home: None,
                local_app_data: None,
            },
        )
        .unwrap_err();
        assert_eq!(missing_home, MISSING_HOME);

        let local_app_data =
            std::env::temp_dir().join(format!("pentapro-i18-target-lad-{}", std::process::id()));
        let windows_local = resolve_install_target(
            Platform::Windows,
            &InstallEnv {
                install_dir: None,
                install_name: None,
                home: None,
                local_app_data: Some(&local_app_data),
            },
        )
        .unwrap();
        assert_eq!(
            windows_local.dir,
            network::normalize_absolute(&local_app_data.join("Programs").join("openspec"))
        );
        assert_eq!(windows_local.name, "openspec.exe");

        let windows_home = resolve_install_target(
            Platform::Windows,
            &InstallEnv {
                install_dir: None,
                install_name: None,
                home: Some(&home),
                local_app_data: None,
            },
        )
        .unwrap();
        assert_eq!(
            windows_home.dir,
            network::normalize_absolute(
                &home
                    .join("AppData")
                    .join("Local")
                    .join("Programs")
                    .join("openspec")
            )
        );
        assert_eq!(windows_home.name, "openspec.exe");

        assert_eq!(
            resolve_install_target(
                Platform::Windows,
                &InstallEnv {
                    install_dir: None,
                    install_name: None,
                    home: None,
                    local_app_data: None,
                },
            )
            .unwrap_err(),
            MISSING_HOME
        );
        let windows_env_dir = resolve_install_target(
            Platform::Windows,
            &InstallEnv {
                install_dir: Some("relative"),
                install_name: Some(""),
                home: None,
                local_app_data: None,
            },
        )
        .unwrap();
        assert!(windows_env_dir.dir.is_absolute());
        assert_eq!(windows_env_dir.name, "openspec.exe");

        assert_eq!(
            installer_base_from(None, Some("http://127.0.0.1:8765/")).unwrap(),
            "http://127.0.0.1:8765"
        );
        assert!(
            installer_base_from(Some("http://localhost:80@evil.example/"), None)
                .unwrap_err()
                .contains("OPENSPEC_RELEASES_URL")
        );
        assert_eq!(
            installer_base_from(Some("https://mirror.example.com/openspec/"), None).unwrap(),
            INSTALLER_BASE
        );
    }

    #[test]
    fn install_target_join_uses_host_installer_semantics_without_base_discard() {
        // Pure Windows Join-Path/path-combine assertions are host-independent.
        assert_eq!(windows_join_absolute("C:\\dir", "foo"), "C:\\dir\\foo");
        assert_eq!(windows_join_absolute("C:\\dir", "\\foo"), "C:\\dir\\foo");
        assert_eq!(
            windows_join_absolute("C:\\dir", "D:\\foo"),
            "C:\\dir\\D:\\foo"
        );
        assert_eq!(windows_join_absolute("C:\\dir", "C:foo"), "C:\\dir\\C:foo");
        assert_eq!(
            windows_join_absolute("C:\\dir", "\\\\server\\share\\x"),
            "C:\\dir\\server\\share\\x"
        );
        assert_eq!(windows_join_absolute("C:\\dir", "..\\x"), "C:\\x");
        assert_eq!(
            windows_join_absolute("\\\\server\\share\\dir", "foo"),
            "\\\\server\\share\\dir\\foo"
        );

        use std::fs;
        let root = std::env::temp_dir().join(format!("pentapro-i18-join-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(root.join("bin")).unwrap();
        let root = fs::canonicalize(&root).unwrap();
        let base = root.join("bin");
        let host_name = if cfg!(windows) {
            "openspec.exe"
        } else {
            "openspec"
        };
        assert_eq!(
            InstallTarget {
                dir: base.clone(),
                name: host_name.to_owned(),
            }
            .resolved_path(Platform::host()),
            base.join(host_name)
        );

        #[cfg(not(windows))]
        {
            let posix = |name: &str| {
                InstallTarget {
                    dir: base.clone(),
                    name: name.to_owned(),
                }
                .resolved_path(Platform::Linux)
            };
            // POSIX installer concatenates literally, so a leading separator
            // does not reset the directory.
            assert_eq!(posix("/pentapro"), base.join("pentapro"));
            assert_eq!(posix("./../pentapro"), root.join("pentapro"));
            assert_eq!(posix("sub/tool"), base.join("sub").join("tool"));
            let mut host_root = root.clone();
            while let Some(parent) = host_root.parent() {
                host_root = parent.to_path_buf();
            }
            let escaped = posix("../../../../../../../../escaped");
            assert_eq!(escaped, host_root.join("escaped"));
            assert!(
                !escaped
                    .components()
                    .any(|component| matches!(component, std::path::Component::ParentDir))
            );
            assert!(!escaped.to_string_lossy().contains("/../"));
        }
        let _ = fs::remove_dir_all(&root);
    }

    #[cfg(windows)]
    #[test]
    fn windows_drive_and_root_relative_install_dirs_resolve_absolute() {
        use std::path::Component;
        let cwd = std::env::current_dir().unwrap();
        let prefix = cwd
            .components()
            .find_map(|component| match component {
                Component::Prefix(prefix) => {
                    Some(prefix.as_os_str().to_string_lossy().into_owned())
                }
                _ => None,
            })
            .expect("windows cwd has a prefix");
        if !(prefix.len() == 2 && prefix.as_bytes()[1] == b':') {
            return;
        }
        for form in [
            prefix.clone(),
            format!("{prefix}."),
            format!("{prefix}relative"),
            format!("{}root-relative", std::path::MAIN_SEPARATOR),
        ] {
            let target = resolve_install_target(
                Platform::Windows,
                &InstallEnv {
                    install_dir: Some(&form),
                    install_name: Some("openspec.exe"),
                    home: None,
                    local_app_data: None,
                },
            )
            .unwrap();
            assert!(target.dir.is_absolute(), "{form}: {:?}", target.dir);
            assert!(target.dir.has_root(), "{form}: {:?}", target.dir);
            let resolved = target
                .try_resolved_path(Platform::Windows)
                .unwrap_or_else(|()| panic!("{form} target must resolve absolutely"));
            assert!(resolved.is_absolute(), "{form}: {resolved:?}");
            assert!(resolved.has_root(), "{form}: {resolved:?}");
        }
    }

    #[test]
    fn installer_invocation_matches_posix_and_windows_runners() {
        let install_dir = std::env::temp_dir().join("pentapro i18 install dir");
        let install_dir_text = install_dir.to_string_lossy().into_owned();
        let target = InstallTarget {
            dir: install_dir,
            name: "custom".to_owned(),
        };
        let script_url = "https://mirror.example.com/install.sh";
        let (program, args, envs) =
            installer_invocation(Platform::Linux, script_url, &target, None);
        assert_eq!(program, "sh");
        assert_eq!(
            args,
            vec![
                "-c".to_owned(),
                POSIX_RUNNER.to_owned(),
                "openspec-install".to_owned(),
                script_url.to_owned(),
            ]
        );
        assert_eq!(
            envs,
            vec![
                ("OPENSPEC_INSTALL_DIR".to_owned(), install_dir_text.clone()),
                ("OPENSPEC_INSTALL_NAME".to_owned(), "custom".to_owned()),
            ]
        );
        assert_eq!(installer_script_name(Platform::Linux), "install.sh");

        let (program, args, envs) =
            installer_invocation(Platform::Linux, script_url, &target, Some("v2.5.0-beta.1"));
        assert_eq!(program, "sh");
        assert_eq!(args[2], "openspec-install");
        assert!(envs.contains(&("OPENSPEC_VERSION".to_owned(), "v2.5.0-beta.1".to_owned())));
        let (_, _, envs) =
            installer_invocation(Platform::Linux, script_url, &target, Some("latest"));
        assert!(!envs.iter().any(|(key, _)| key == "OPENSPEC_VERSION"));

        let target = InstallTarget {
            dir: PathBuf::from("C:\\Users\\Test\\Programs\\openspec"),
            name: "openspec.exe".to_owned(),
        };
        let windows_url = "https://mirror.example.com/install.ps1";
        let (program, args, envs) =
            installer_invocation(Platform::Windows, windows_url, &target, None);
        assert_eq!(program, "powershell.exe");
        assert_eq!(
            args,
            vec![
                "-NoProfile".to_owned(),
                "-ExecutionPolicy".to_owned(),
                "Bypass".to_owned(),
                "-Command".to_owned(),
                WINDOWS_RUNNER.to_owned(),
            ]
        );
        assert_eq!(WINDOWS_RUNNER, "irm $env:OPENSPEC_INSTALLER_URL | iex");
        assert_eq!(
            envs,
            vec![
                (
                    "OPENSPEC_INSTALL_DIR".to_owned(),
                    "C:\\Users\\Test\\Programs\\openspec".to_owned()
                ),
                (
                    "OPENSPEC_INSTALL_NAME".to_owned(),
                    "openspec.exe".to_owned()
                ),
                ("OPENSPEC_INSTALLER_URL".to_owned(), windows_url.to_owned()),
            ]
        );
        assert_eq!(installer_script_name(Platform::Windows), "install.ps1");
    }

    #[test]
    fn feed_tags_skip_unsafe_versions_and_compare_order() {
        let feed = concat!(
            "<link href=\"https://github.com/Fission-AI/OpenSpec/releases/tag/v99999999999.0.0\"/>",
            "<link href=\"https://github.com/Fission-AI/OpenSpec/releases/tag/v2.5.0-beta.1\"/>",
            "<link href=\"https://github.com/Fission-AI/OpenSpec/releases/tag/v2.5.0\"/>",
            "<link href=\"https://github.com/Fission-AI/OpenSpec/releases/tag/v2.5.0\"/>",
            "<link href=\"https://github.com/Fission-AI/OpenSpec/releases/tag/v2.4.1\"/>"
        );
        assert_eq!(extract_feed_tags(feed), vec!["2.5.0", "2.4.1"]);
        assert!(!is_safe_version("99999999999.0.0"));
        assert!(is_safe_version("2.5.0-beta.1"));
        assert_eq!(compare_versions("2.4.0", "2.4.1"), -1);
        assert_eq!(compare_versions("2.5.0", "2.4.1"), 1);
    }
}
