//! Deprecated `change`/`spec` subcommands (I9 S2).
//!
//! The pinned oracle keeps `change list|show|validate` and `spec list|show|
//! validate` with deprecation warnings, names-only list output and a legacy
//! single-item validation JSON shape.

use crate::compat::{
    delta,
    diagnostic::StatusPayload,
    presets::{self, PresetError},
    root, validate_cmd, view,
};
use serde::Serialize;
use std::{fs, path::Path};

const CHANGE_WARNING: &str = "Warning: The \"openspec change ...\" commands are deprecated. Prefer verb-first commands (e.g., \"openspec list\", \"openspec validate --changes\").";
const SPEC_WARNING: &str = "Warning: The \"openspec spec ...\" commands are deprecated. Prefer verb-first commands (e.g., \"openspec show\", \"openspec validate --specs\").";

#[derive(Serialize)]
struct ChangeListEntry {
    id: String,
    title: String,
    #[serde(rename = "deltaCount")]
    delta_count: usize,
    #[serde(rename = "taskStatus")]
    task_status: TaskStatus,
}

#[derive(Serialize)]
struct TaskStatus {
    total: usize,
    completed: usize,
}

#[derive(Serialize)]
struct SpecListEntry {
    id: String,
    title: String,
    #[serde(rename = "requirementCount")]
    requirement_count: usize,
}

#[derive(Serialize)]
struct LegacySummary {
    errors: usize,
    warnings: usize,
    info: usize,
}

#[derive(Serialize)]
struct LegacyValidation {
    valid: bool,
    issues: Vec<validate_cmd::Issue>,
    summary: LegacySummary,
}

fn preset_failure(json: bool, error: &PresetError) -> i32 {
    if json {
        println!(
            "{}",
            serde_json::to_string_pretty(&StatusPayload {
                status: vec![error.diagnostic()],
            })
            .unwrap()
        );
    } else {
        eprintln!("Error: {}", error.message);
        if let Some(fix) = &error.fix {
            eprintln!("Fix: {fix}");
        }
    }
    1
}

fn root_failure(json: bool, error: &root::RootError) -> i32 {
    if json {
        println!(
            "{}",
            serde_json::to_string_pretty(&StatusPayload {
                status: vec![root::root_error_entry(error)],
            })
            .unwrap()
        );
    } else {
        eprintln!("{}", error.message);
        if !error.fix.is_empty() {
            eprintln!("Fix: {}", error.fix);
        }
    }
    1
}

pub fn cli(kind: &str, args: &[String]) -> i32 {
    let Some(sub) = args.first().map(String::as_str) else {
        eprintln!("error: missing subcommand");
        return 1;
    };
    match sub {
        "list" => list(kind, &args[1..]),
        "show" => show(kind, &args[1..]),
        "validate" => validate(kind, &args[1..]),
        other => {
            eprintln!("error: unknown command '{other}'");
            1
        }
    }
}

fn list(kind: &str, args: &[String]) -> i32 {
    let mut json = false;
    for argument in args {
        match argument.as_str() {
            "--json" => json = true,
            "-h" | "--help" => {
                println!("Usage: pentapro compat openspec {kind} list [--json]");
                return 0;
            }
            other => {
                eprintln!("error: unknown option '{other}'");
                return 1;
            }
        }
    }
    crate::compat::telemetry::begin_action(&format!("{kind}:list"), json);
    print_group_warning(kind);
    if kind == "change" {
        eprintln!("Warning: \"openspec change list\" is deprecated. Use \"openspec list\".");
    }
    let cwd = match std::env::current_dir() {
        Ok(cwd) => cwd,
        Err(_) => return 2,
    };
    let context = root::Context::host();
    let selector = root::Selector {
        store: None,
        store_path: None,
    };
    let resolved = match root::resolve(&selector, &cwd, true, &context) {
        Ok(resolved) => resolved,
        Err(error) => return root_failure(json, &error),
    };
    root::emit_banner(&resolved, json);
    if let Err(error) = presets::prepare_for_root(&resolved, &cwd, json) {
        return preset_failure(json, &error);
    }
    if kind == "change" {
        let entries = change_entries(&resolved.path);
        if json {
            println!(
                "{}",
                serde_json::to_string_pretty(&entries).expect("legacy list serializes")
            );
        } else {
            for entry in entries {
                println!("{}", entry.id);
            }
        }
    } else {
        let entries = spec_entries(&resolved.path);
        if json {
            println!(
                "{}",
                serde_json::to_string_pretty(&entries).expect("legacy list serializes")
            );
        } else {
            for entry in entries {
                println!("{}", entry.id);
            }
        }
    }
    0
}

fn change_entries(project: &Path) -> Vec<ChangeListEntry> {
    let mut entries = Vec::new();
    let Ok(reader) = fs::read_dir(project.join("openspec/changes")) else {
        return entries;
    };
    for entry in reader.flatten() {
        if entry.file_name() == "archive" || !entry.file_type().is_ok_and(|kind| kind.is_dir()) {
            continue;
        }
        let id = entry.file_name().to_string_lossy().into_owned();
        if id.starts_with('.') {
            continue;
        }
        let change = delta::load(&entry.path()).unwrap_or(delta::Change { deltas: vec![] });
        let (completed, total) = view::task_progress_counts(&entry.path(), project);
        entries.push(ChangeListEntry {
            id: id.clone(),
            title: id,
            delta_count: change.deltas.len(),
            task_status: TaskStatus { total, completed },
        });
    }
    entries.sort_by(|left, right| left.id.cmp(&right.id));
    entries
}

fn spec_entries(project: &Path) -> Vec<SpecListEntry> {
    let mut entries = Vec::new();
    let Ok(reader) = fs::read_dir(project.join("openspec/specs")) else {
        return entries;
    };
    for entry in reader.flatten() {
        if !entry.file_type().is_ok_and(|kind| kind.is_dir()) {
            continue;
        }
        let id = entry.file_name().to_string_lossy().into_owned();
        if id.starts_with('.') {
            continue;
        }
        let count = fs::read_to_string(entry.path().join("spec.md"))
            .ok()
            .and_then(|content| crate::spec_parser::parse(&content).ok())
            .map(|(_, requirements)| requirements.len())
            .unwrap_or(0);
        entries.push(SpecListEntry {
            id: id.clone(),
            title: id,
            requirement_count: count,
        });
    }
    entries.sort_by(|left, right| left.id.cmp(&right.id));
    entries
}

fn validate(kind: &str, args: &[String]) -> i32 {
    let mut json = false;
    let mut strict = false;
    let mut item: Option<&str> = None;
    for argument in args {
        match argument.as_str() {
            "--json" => json = true,
            "--strict" if kind == "change" => strict = true,
            "--no-interactive" => {}
            "-h" | "--help" => {
                println!(
                    "Usage: pentapro compat openspec {kind} validate <item> [--json] [--strict]"
                );
                return 0;
            }
            other if other.starts_with('-') => {
                eprintln!("error: unknown option '{other}'");
                return 1;
            }
            other => {
                if item.is_some() {
                    eprintln!("error: too many arguments");
                    return 1;
                }
                item = Some(other);
            }
        }
    }
    let Some(item) = item else {
        eprintln!("error: missing required argument 'item-name'");
        return 1;
    };
    crate::compat::telemetry::begin_action(&format!("{kind}:validate"), json);
    print_group_warning(kind);
    let cwd = match std::env::current_dir() {
        Ok(cwd) => cwd,
        Err(_) => return 2,
    };
    let context = root::Context::host();
    let selector = root::Selector {
        store: None,
        store_path: None,
    };
    let resolved = match root::resolve(&selector, &cwd, true, &context) {
        Ok(resolved) => resolved,
        Err(error) => return root_failure(json, &error),
    };
    root::emit_banner(&resolved, json);
    if let Err(error) = presets::prepare_for_root(&resolved, &cwd, json) {
        return preset_failure(json, &error);
    }
    if kind == "change" {
        let change_dir = resolved.path.join("openspec/changes").join(item);
        if let Err(error) = presets::load_change_preset(&change_dir, &resolved.path) {
            return preset_failure(json, &error);
        }
    }
    let result = if kind == "change" {
        validate_cmd::validate_change(&resolved.path, item)
    } else {
        let path = resolved
            .path
            .join("openspec/specs")
            .join(item)
            .join("spec.md");
        if !path.is_file() {
            eprintln!("Specification '{item}' not found");
            return 1;
        }
        validate_cmd::validate_spec(&path, item)
    };
    let mut issues = result.issues.clone();
    let valid = if strict {
        !issues
            .iter()
            .any(|issue| issue.level == "ERROR" || issue.level == "WARNING")
    } else {
        result.valid
    };
    let summary = LegacySummary {
        errors: issues.iter().filter(|issue| issue.level == "ERROR").count(),
        warnings: issues
            .iter()
            .filter(|issue| issue.level == "WARNING")
            .count(),
        info: issues.iter().filter(|issue| issue.level == "INFO").count(),
    };
    if json {
        println!(
            "{}",
            serde_json::to_string_pretty(&LegacyValidation {
                valid,
                issues: std::mem::take(&mut issues),
                summary,
            })
            .expect("legacy validation serializes")
        );
    } else if valid {
        if kind == "change" {
            println!("Change \"{item}\" is valid");
        } else {
            println!("Specification '{item}' is valid");
        }
        for issue in &issues {
            if kind == "change" || issue.level == "ERROR" {
                print_issue(issue);
            }
        }
    } else {
        if kind == "change" {
            eprintln!("Change \"{item}\" has issues");
        } else {
            eprintln!("Specification '{item}' has issues");
        }
        let mut no_delta = false;
        for issue in &issues {
            no_delta |= issue.level == "ERROR"
                && issue
                    .message
                    .contains("Change must have at least one delta");
            print_issue(issue);
        }
        if no_delta {
            eprintln!("Next steps:");
            eprintln!(
                "  - Ensure change has deltas in specs/: use headers ## ADDED/MODIFIED/REMOVED/RENAMED Requirements"
            );
            eprintln!("  - Each requirement MUST include at least one #### Scenario: block");
            eprintln!("  - Debug parsed deltas: openspec change show <id> --json --deltas-only");
        }
    }
    if kind == "change" && json {
        return 0;
    }
    if valid { 0 } else { 1 }
}

fn print_group_warning(kind: &str) {
    if kind == "change" {
        eprintln!("{CHANGE_WARNING}");
    } else {
        eprintln!("{SPEC_WARNING}");
    }
}

fn show(kind: &str, args: &[String]) -> i32 {
    let mut json = false;
    let mut deltas_only = false;
    let mut requirements_only = false;
    let mut no_scenarios = false;
    let mut requirement: Option<usize> = None;
    let mut item: Option<&str> = None;
    let mut index = 0;
    while index < args.len() {
        match args[index].as_str() {
            "--json" => json = true,
            "--deltas-only" | "--requirements-only" => deltas_only = true,
            "--requirements" => requirements_only = true,
            "--no-scenarios" => no_scenarios = true,
            "--no-interactive" | "--diff" => {}
            "-r" | "--requirement" => {
                if index + 1 >= args.len() {
                    eprintln!("error: option '--requirement <id>' argument missing");
                    return 1;
                }
                requirement = args[index + 1].parse().ok();
                index += 1;
            }
            "-h" | "--help" => {
                println!("Usage: pentapro compat openspec {kind} show <item> [--json]");
                return 0;
            }
            other if other.starts_with('-') => {
                eprintln!("error: unknown option '{other}'");
                return 1;
            }
            other => {
                if item.is_some() {
                    eprintln!("error: too many arguments");
                    return 1;
                }
                item = Some(other);
            }
        }
        index += 1;
    }
    let Some(item) = item else {
        eprintln!("error: missing required argument 'item-name'");
        return 1;
    };
    crate::compat::telemetry::begin_action(&format!("{kind}:show"), json);
    print_group_warning(kind);
    let cwd = match std::env::current_dir() {
        Ok(cwd) => cwd,
        Err(_) => return 2,
    };
    let context = root::Context::host();
    let selector = root::Selector {
        store: None,
        store_path: None,
    };
    let resolved = match root::resolve(&selector, &cwd, true, &context) {
        Ok(resolved) => resolved,
        Err(error) => return root_failure(json, &error),
    };
    root::emit_banner(&resolved, json);
    if let Err(error) = presets::prepare_for_root(&resolved, &cwd, json) {
        return preset_failure(json, &error);
    }
    if kind == "change" {
        let dir = resolved.path.join("openspec/changes").join(item);
        if let Err(error) = presets::load_change_preset(&dir, &resolved.path) {
            return preset_failure(json, &error);
        }
        let path = dir.join("proposal.md");
        let content = match fs::read_to_string(&path) {
            Ok(content) => content,
            Err(_) => {
                eprintln!("Change \"{item}\" not found at {}", path.display());
                return 1;
            }
        };
        let change = delta::load(&dir).unwrap_or(delta::Change { deltas: vec![] });
        if json {
            #[derive(Serialize)]
            struct Out<'a> {
                id: &'a str,
                title: &'a str,
                #[serde(rename = "deltaCount")]
                delta_count: usize,
                deltas: Vec<delta::Delta>,
            }
            let _ = deltas_only;
            let deltas = change.deltas;
            println!(
                "{}",
                serde_json::to_string_pretty(&Out {
                    id: item,
                    title: item,
                    delta_count: deltas.len(),
                    deltas,
                })
                .expect("legacy show serializes")
            );
        } else {
            println!("{content}");
        }
        return 0;
    }
    let path = resolved
        .path
        .join("openspec/specs")
        .join(item)
        .join("spec.md");
    let content = match fs::read_to_string(&path) {
        Ok(content) => content,
        Err(_) => {
            eprintln!("Spec '{item}' not found at {}", path.display());
            return 1;
        }
    };
    if !json {
        println!("{content}");
        return 0;
    }
    let (overview, mut requirements) = match crate::spec_parser::parse(&content) {
        Ok(value) => value,
        Err(error) => {
            eprintln!("{error}");
            return 1;
        }
    };
    if let Some(number) = requirement {
        if number == 0 || number > requirements.len() {
            eprintln!("Requirement {number} not found");
            return 1;
        }
        requirements = vec![requirements.remove(number - 1)];
    }
    if requirements_only || no_scenarios {
        for entry in &mut requirements {
            entry.scenarios.clear();
        }
    }
    #[derive(Serialize)]
    struct Meta {
        version: &'static str,
        format: &'static str,
    }
    #[derive(Serialize)]
    struct Out<'a> {
        id: &'a str,
        title: &'a str,
        overview: String,
        #[serde(rename = "requirementCount")]
        requirement_count: usize,
        requirements: Vec<crate::spec_parser::Requirement>,
        metadata: Meta,
    }
    println!(
        "{}",
        serde_json::to_string_pretty(&Out {
            id: item,
            title: item,
            overview,
            requirement_count: requirements.len(),
            requirements,
            metadata: Meta {
                version: "1.0.0",
                format: "openspec"
            },
        })
        .expect("legacy show serializes")
    );
    0
}

fn print_issue(issue: &validate_cmd::Issue) {
    let marker = match issue.level.as_str() {
        "ERROR" => "✗",
        "WARNING" => "⚠",
        _ => "ℹ",
    };
    eprintln!(
        "{marker} [{}] {}: {}",
        issue.level, issue.path, issue.message
    );
}
