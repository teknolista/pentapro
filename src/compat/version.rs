//! I5/I18 compat `version` and `install` surfaces.
//!
//! `version` without `--check` remains local. `version --check` performs the
//! pinned standalone GitHub release check through the bounded transport, and
//! `install [version]` performs the validated standalone installer flow
//! (I18-D-03/I18-D-04).

use crate::compat::{
    telemetry,
    version_check::{self, UpdateReport},
};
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
struct VersionOutput {
    #[serde(rename = "schemaVersion")]
    schema_version: u32,
    version: &'static str,
    install: InstallInfo,
    #[serde(skip_serializing_if = "Option::is_none")]
    update: Option<UpdateReport>,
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

fn human_version_from_update(update: Option<&UpdateReport>) -> String {
    version_check::human_version_lines(update).join("\n")
}

fn version_json_from_update(update: Option<UpdateReport>) -> String {
    let output = VersionOutput {
        schema_version: 1,
        version: TARGET_VERSION,
        install: install_info(),
        update,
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
    telemetry::begin_action("version", json);
    let update = check.then(|| {
        let result = version_check::check_for_cli_update(true);
        version_check::build_update_report(result)
    });
    if json {
        println!("{}", version_json_from_update(update));
    } else {
        println!("{}", human_version_from_update(update.as_ref()));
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

/// `compat openspec install [version]`.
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
        && !version_check::is_install_release(version)
    {
        // Argument validation failure: skip action hooks.
        eprintln!(
            "✖ Error: Not a release version: {version}. Use one like 1.15.0, or leave it out for the latest."
        );
        return 1;
    }
    telemetry::begin_action("install", false);

    match version_check::install_standalone(version) {
        Ok(lines) => {
            for line in lines {
                println!("{line}");
            }
            0
        }
        Err(message) => {
            eprintln!("✖ Error: {message}");
            1
        }
    }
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
            assert!(version_check::is_install_release(valid), "{valid}");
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
            assert!(!version_check::is_install_release(invalid), "{invalid}");
        }
    }

    #[test]
    fn version_json_key_order_and_install_mapping() {
        let update = UpdateReport {
            status: "disabled",
            latest: None,
            command: None,
            can_self_upgrade: false,
        };
        let text = version_json_from_update(Some(update));
        let schema = text.find("\"schemaVersion\"").unwrap();
        let version = text.find("\"version\"").unwrap();
        let install = text.find("\"install\"").unwrap();
        let update_at = text.find("\"update\"").unwrap();
        assert!(schema < version && version < install && install < update_at);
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
        let disabled = UpdateReport {
            status: "disabled",
            latest: None,
            command: None,
            can_self_upgrade: false,
        };
        assert_eq!(
            human_version_from_update(Some(&disabled)),
            "OpenSpec 2.4.1 (standalone)\nUpdate check disabled."
        );
        assert_eq!(
            human_version_from_update(None),
            "OpenSpec 2.4.1 (standalone)"
        );
        let available = UpdateReport {
            status: "available",
            latest: Some("2.5.0".to_owned()),
            command: Some("openspec install".to_owned()),
            can_self_upgrade: false,
        };
        assert_eq!(
            human_version_from_update(Some(&available)),
            "OpenSpec 2.4.1 (standalone)\nUpdate available: 2.5.0\n  openspec install"
        );
    }
}
