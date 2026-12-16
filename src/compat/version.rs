//! I5 compat `version` and `install` surfaces.
//!
//! The engine is offline-first: the target OpenSpec version is reported
//! locally, the registry check is pinned to `disabled`, and standalone
//! installation refuses before any network or filesystem effect (I5-D-01/02).

use serde::Serialize;
use std::{env, path::Path};

pub const TARGET_VERSION: &str = "2.4.1";

#[derive(Debug, Serialize)]
struct InstallInfo {
    location: Option<String>,
    #[serde(rename = "packageManager")]
    package_manager: Option<String>,
    scope: Option<&'static str>,
}

#[derive(Debug, Serialize)]
struct UpdateInfo {
    status: &'static str,
    latest: Option<String>,
    command: Option<String>,
    #[serde(rename = "canSelfUpgrade")]
    can_self_upgrade: bool,
}

#[derive(Debug, Serialize)]
struct VersionOutput {
    #[serde(rename = "schemaVersion")]
    schema_version: u32,
    version: &'static str,
    install: InstallInfo,
    #[serde(skip_serializing_if = "Option::is_none")]
    update: Option<UpdateInfo>,
}

fn install_info() -> InstallInfo {
    let location = env::current_exe()
        .ok()
        .and_then(|path| path.parent().map(Path::to_path_buf))
        .map(|path| path.to_string_lossy().into_owned());
    InstallInfo {
        location,
        package_manager: None,
        scope: Some("standalone"),
    }
}

fn human_version(check: bool) -> String {
    let mut lines = vec![format!("OpenSpec {TARGET_VERSION} (standalone)")];
    if check {
        lines.push("Update check disabled.".to_owned());
    }
    lines.join("\n")
}

fn version_json(check: bool) -> String {
    let output = VersionOutput {
        schema_version: 1,
        version: TARGET_VERSION,
        install: install_info(),
        update: check.then_some(UpdateInfo {
            status: "disabled",
            latest: None,
            command: None,
            can_self_upgrade: false,
        }),
    };
    serde_json::to_string_pretty(&output).expect("version report serializes")
}

fn usage_error(message: &str) -> i32 {
    eprintln!("error: {message}");
    1
}

fn print_version_help() {
    println!("Usage: pentapro compat openspec version [options]");
    println!();
    println!("Report the installed OpenSpec version and update availability");
    println!();
    println!("Options:");
    println!("  --json   Output as JSON");
    println!("  --check  Check the registry for a newer version");
    println!("  -h, --help  Show this help");
}

/// `compat openspec --version` / `-V`: raw upstream-compatible version line.
pub fn cli_raw_version() -> i32 {
    println!("{TARGET_VERSION}");
    0
}

/// `compat openspec version [--json] [--check]`.
pub fn cli_version(args: &[String]) -> i32 {
    let mut json = false;
    let mut check = false;
    for argument in args {
        match argument.as_str() {
            "--json" => json = true,
            "--check" => check = true,
            "-h" | "--help" => {
                print_version_help();
                return 0;
            }
            other if other.starts_with('-') => {
                return usage_error(&format!("unknown option '{other}'"));
            }
            _ => return usage_error("too many arguments"),
        }
    }
    if json {
        println!("{}", version_json(check));
    } else {
        println!("{}", human_version(check));
    }
    0
}

fn print_install_help() {
    println!("Usage: pentapro compat openspec install [version]");
    println!();
    println!("Install the standalone openspec, which runs without Node.js");
    println!("(latest release unless [version] is given)");
    println!();
    println!("Options:");
    println!("  -h, --help  Show this help");
}

fn valid_release(version: &str) -> bool {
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
            !part.is_empty() && part.len() <= 10 && part.bytes().all(|b| b.is_ascii_digit())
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
                    .all(|b| b.is_ascii_alphanumeric() || b == b'.' || b == b'-')
        }
    }
}

/// `compat openspec install [version]`.
///
/// I5 validates the requested release and then refuses: the pinned download is
/// a network effect owned by I9 (I5-D-02). No file, subprocess or request is
/// created.
pub fn cli_install(args: &[String]) -> i32 {
    let mut version: Option<&str> = None;
    for argument in args {
        match argument.as_str() {
            "-h" | "--help" => {
                print_install_help();
                return 0;
            }
            other if other.starts_with('-') => {
                return usage_error(&format!("unknown option '{other}'"));
            }
            other if version.is_none() => version = Some(other),
            _ => return usage_error("too many arguments"),
        }
    }

    if let Some(version) = version
        && !valid_release(version)
    {
        eprintln!(
            "✖ Error: Not a release version: {version}. Use one like 1.15.0, or leave it out for the latest."
        );
        return 1;
    }

    eprintln!(
        "✖ Error: Standalone installation requires a network download, which this offline engine does not perform."
    );
    eprintln!(
        "Fix: Install the released binary with your package manager or an offline mirror, then run 'pentapro compat openspec version'."
    );
    1
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn release_shapes_match_the_pinned_contract() {
        for valid in [
            "latest",
            "2.4.1",
            "v2.3.0",
            "v0.0.1",
            "1.15.0-beta.1",
            "v10.20.30-rc-1",
        ] {
            assert!(valid_release(valid), "{valid}");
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
            assert!(!valid_release(invalid), "{invalid}");
        }
    }

    #[test]
    fn version_json_key_order_and_install_mapping() {
        let text = version_json(true);
        let schema = text.find("\"schemaVersion\"").unwrap();
        let version = text.find("\"version\"").unwrap();
        let install = text.find("\"install\"").unwrap();
        let update = text.find("\"update\"").unwrap();
        assert!(schema < version && version < install && install < update);
        let value: serde_json::Value = serde_json::from_str(&text).unwrap();
        assert_eq!(value["schemaVersion"], 1);
        assert_eq!(value["version"], "2.4.1");
        assert_eq!(value["install"]["scope"], "standalone");
        assert!(value["install"]["packageManager"].is_null());
        assert_eq!(value["update"]["status"], "disabled");
        assert!(value["update"]["latest"].is_null());
        assert!(value["update"]["command"].is_null());
        assert_eq!(value["update"]["canSelfUpgrade"], false);
    }

    #[test]
    fn human_check_line_matches() {
        assert_eq!(
            human_version(true),
            "OpenSpec 2.4.1 (standalone)\nUpdate check disabled."
        );
        assert_eq!(human_version(false), "OpenSpec 2.4.1 (standalone)");
    }
}
