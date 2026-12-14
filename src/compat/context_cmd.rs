//! OpenSpec-compatible `context` and `doctor` commands.
//!
//! `context` returns the 2.3.0 working set (root + referenced-store members).
//! `context --code-workspace` intentionally refuses targets outside the
//! selected root (I9-R22), which is a documented safety divergence from the
//! pinned oracle that accepts an absolute outside path. `doctor` keeps the I9
//! behavior; reference-driven health remains the recorded I13-D-13 divergence.

use crate::compat::{
    project_config::{self, print_warnings},
    references::{self, Diagnostic, ReferenceIndexEntry},
    root,
};
use serde::Serialize;
use std::{
    fs,
    path::{Path, PathBuf},
};

#[derive(Serialize)]
struct RootOut<'a> {
    path: &'a Path,
    source: &'a str,
    #[serde(skip_serializing_if = "Option::is_none")]
    store_id: Option<&'a str>,
    role: &'static str,
}

#[derive(Serialize)]
struct MemberOut {
    role: &'static str,
    id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    path: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    fetch: Option<String>,
    status: Vec<Diagnostic>,
}

#[derive(Serialize)]
struct ContextOut<'a> {
    root: Option<RootOut<'a>>,
    members: Vec<MemberOut>,
    status: Vec<Diagnostic>,
}

#[derive(Serialize)]
struct DoctorRoot<'a> {
    path: &'a Path,
    source: &'a str,
    healthy: bool,
    status: Vec<String>,
}

#[derive(Serialize)]
struct DoctorOut<'a> {
    root: DoctorRoot<'a>,
    store: Option<serde_json::Value>,
    references: Vec<serde_json::Value>,
    status: Vec<String>,
}

struct Common {
    json: bool,
    store: Option<String>,
    store_path: Option<String>,
}

fn status_from_root_error(error: &root::RootError) -> Diagnostic {
    Diagnostic {
        severity: "error",
        code: error.code.to_owned(),
        message: error.message.clone(),
        target: (!error.target.is_empty()).then(|| error.target.to_owned()),
        fix: (!error.fix.is_empty()).then(|| error.fix.clone()),
    }
}

pub fn cli_context(args: &[String]) -> i32 {
    let mut common = Common {
        json: false,
        store: None,
        store_path: None,
    };
    let mut workspace: Option<String> = None;
    let mut force = false;
    let mut index = 0;
    while index < args.len() {
        match args[index].as_str() {
            "--json" => common.json = true,
            "--force" => force = true,
            "--code-workspace" => {
                if index + 1 >= args.len() {
                    eprintln!("error: option '--code-workspace <path>' argument missing");
                    return 1;
                }
                workspace = Some(args[index + 1].clone());
                index += 1;
            }
            value if value.starts_with("--code-workspace=") => {
                workspace = Some(value["--code-workspace=".len()..].to_owned());
            }
            "--store" => {
                if index + 1 >= args.len() {
                    eprintln!("error: option '--store <id>' argument missing");
                    return 1;
                }
                common.store = Some(args[index + 1].clone());
                index += 1;
            }
            "--store-path" => {
                if index + 1 >= args.len() {
                    eprintln!("error: option '--store-path <path>' argument missing");
                    return 1;
                }
                common.store_path = Some(args[index + 1].clone());
                index += 1;
            }
            "-h" | "--help" => {
                println!(
                    "Usage: pentapro compat openspec context [--json] [--code-workspace <path>] [--force]"
                );
                return 0;
            }
            other => {
                eprintln!("error: unexpected argument '{other}'");
                return 1;
            }
        }
        index += 1;
    }
    let cwd = match std::env::current_dir() {
        Ok(cwd) => cwd,
        Err(_) => return 2,
    };
    let context = root::Context::host();
    let selector = root::Selector {
        store: common.store.clone(),
        store_path: common.store_path.clone(),
    };
    let resolved = match root::resolve(&selector, &cwd, false, &context) {
        Ok(resolved) => resolved,
        Err(error) => {
            if common.json {
                println!(
                    "{}",
                    serde_json::to_string_pretty(&serde_json::json!({
                        "root": serde_json::Value::Null,
                        "members": [],
                        "status": [status_from_root_error(&error)],
                    }))
                    .expect("context failure serializes")
                );
            } else {
                eprintln!("Error: {}", error.message);
                if !error.fix.is_empty() {
                    eprintln!("Fix: {}", error.fix);
                }
            }
            return 1;
        }
    };
    if !common.json
        && let Some(store_id) = &resolved.store_id
    {
        eprintln!(
            "Using OpenSpec root: {store_id} ({})",
            resolved.path.display()
        );
    }

    let config = project_config::read_config(&resolved.path);
    print_warnings(&config.warnings);
    let snapshot = references::registry_snapshot();
    let entries = references::assemble(&config.config.references, &resolved, &snapshot);
    let declared_count = config.config.references.len();
    let mut members = Vec::new();
    for entry in &entries {
        members.push(member_from_entry(entry));
    }
    let mut status = Vec::new();
    if snapshot.unreadable {
        status.push(Diagnostic::registry_unreadable());
    }

    if common.json {
        println!(
            "{}",
            serde_json::to_string_pretty(&ContextOut {
                root: Some(root_out(&resolved)),
                members,
                status,
            })
            .expect("context serializes")
        );
    } else {
        print_human(&resolved, &entries, declared_count, &status);
    }

    let Some(workspace) = workspace else {
        return 0;
    };
    let requested = if Path::new(&workspace).is_absolute() {
        PathBuf::from(&workspace)
    } else {
        cwd.join(&workspace)
    };
    let path = root::resolve_lexical(&requested);
    let root_path = fs::canonicalize(&resolved.path).unwrap_or_else(|_| resolved.path.clone());
    let parent_escape = {
        let mut ancestor = path.parent();
        loop {
            match ancestor {
                Some(parent) if parent.exists() => {
                    break fs::canonicalize(parent)
                        .map(|canonical| !canonical.starts_with(&root_path))
                        .unwrap_or(true);
                }
                Some(parent) => ancestor = parent.parent(),
                None => break false,
            }
        }
    };
    if !path.starts_with(&root_path) || parent_escape {
        eprintln!(
            "\u{1b}[31m\u{2716}\u{1b}[39m Error: --code-workspace must be inside the OpenSpec root: {}",
            path.display()
        );
        return 1;
    }
    if path.exists() && !force {
        eprintln!("Error: Refusing to overwrite {}.", path.display());
        eprintln!("Fix: Pass --force to overwrite, or choose a different path.");
        return 1;
    }
    if fs::symlink_metadata(&path).is_ok_and(|metadata| metadata.file_type().is_symlink()) {
        eprintln!(
            "\u{1b}[31m\u{2716}\u{1b}[39m Error: --code-workspace target is a symbolic link: {}",
            path.display()
        );
        return 1;
    }
    if let Some(parent) = path.parent()
        && let Err(error) = fs::create_dir_all(parent)
    {
        eprintln!("Error: cannot create {}: {error}", parent.display());
        return 1;
    }
    let name = root_label(&resolved);
    let mut folders = vec![serde_json::json!({
        "name": name,
        "path": resolved.path.display().to_string()
    })];
    let mut available = 1usize;
    let mut skipped = Vec::new();
    for entry in &entries {
        if entry.root.is_some() && entry.status.is_empty() {
            folders.push(serde_json::json!({
                "name": format!("ref:{}", entry.store_id),
                "path": entry.root.clone().unwrap_or_default()
            }));
            available += 1;
        } else {
            skipped.push(entry.store_id.clone());
        }
    }
    let body = serde_json::json!({ "folders": folders });
    let text = serde_json::to_string_pretty(&body).unwrap();
    if let Err(error) = fs::write(&path, format!("{text}\n")) {
        eprintln!("Error: cannot write {}: {error}", path.display());
        return 1;
    }
    if skipped.is_empty() {
        eprintln!("Wrote {} ({available} folders)", path.display());
    } else {
        eprintln!(
            "Wrote {} ({available} folders; not available: {})",
            path.display(),
            skipped.join(", ")
        );
    }
    0
}

fn root_out(resolved: &root::ResolvedRoot) -> RootOut<'_> {
    RootOut {
        path: &resolved.path,
        source: resolved.source.as_str(),
        store_id: resolved.store_id.as_deref(),
        role: "openspec_root",
    }
}

fn member_from_entry(entry: &ReferenceIndexEntry) -> MemberOut {
    MemberOut {
        role: "referenced_store",
        id: entry.store_id.clone(),
        path: entry.root.clone(),
        fetch: if entry.root.is_some() && entry.status.is_empty() {
            entry.fetch.clone()
        } else {
            None
        },
        status: entry.status.clone(),
    }
}

fn root_label(resolved: &root::ResolvedRoot) -> String {
    resolved.store_id.clone().unwrap_or_else(|| {
        resolved
            .path
            .file_name()
            .map(|name| name.to_string_lossy().into_owned())
            .unwrap_or_else(|| resolved.path.display().to_string())
    })
}

fn safe(value: &str) -> String {
    project_config::escape_envelope_tags(&project_config::sanitize_inline(value, usize::MAX))
}

fn print_human(
    resolved: &root::ResolvedRoot,
    entries: &[ReferenceIndexEntry],
    declared_count: usize,
    status: &[Diagnostic],
) {
    let label = safe(&root_label(resolved));
    println!(
        "Working context for {label} ({})",
        safe(&resolved.path.display().to_string())
    );
    println!();
    println!("OpenSpec root");
    println!("  {label}  {}", safe(&resolved.path.display().to_string()));

    let available: Vec<&ReferenceIndexEntry> = entries
        .iter()
        .filter(|entry| entry.root.is_some() && entry.status.is_empty())
        .collect();
    let unavailable: Vec<&ReferenceIndexEntry> = entries
        .iter()
        .filter(|entry| !(entry.root.is_some() && entry.status.is_empty()))
        .collect();

    if !available.is_empty() {
        println!();
        println!("Referenced stores");
        for entry in available {
            let id = safe(&entry.store_id);
            println!("  {id}  {}", safe(entry.root.as_deref().unwrap_or("")));
            if let Some(fetch) = &entry.fetch {
                println!("    Fetch: {fetch}");
            }
        }
    }

    if entries.is_empty() {
        println!();
        println!(
            "{}",
            if declared_count > 0 {
                "Declared references all resolve to this root; the working set is this root alone."
            } else {
                "No references declared; the working set is this root alone."
            }
        );
    }

    if !unavailable.is_empty() || !status.is_empty() {
        println!();
        println!("Not available on this machine");
        for entry in unavailable {
            if entry.status.is_empty() {
                println!("  - {}", safe(&entry.store_id));
                continue;
            }
            for diagnostic in &entry.status {
                println!(
                    "  - {}: {}",
                    safe(&entry.store_id),
                    safe(&diagnostic.message)
                );
                if let Some(fix) = &diagnostic.fix {
                    println!("    Fix: {}", safe(fix));
                }
            }
        }
        for diagnostic in status {
            println!("  Note: {}", safe(&diagnostic.message));
            if let Some(fix) = &diagnostic.fix {
                println!("    Fix: {}", safe(fix));
            }
        }
    }
}

pub fn cli_doctor(args: &[String]) -> i32 {
    let mut common = Common {
        json: false,
        store: None,
        store_path: None,
    };
    let mut index = 0;
    while index < args.len() {
        match args[index].as_str() {
            "--json" => common.json = true,
            "--store" => {
                if index + 1 >= args.len() {
                    eprintln!("error: option '--store <id>' argument missing");
                    return 1;
                }
                common.store = Some(args[index + 1].clone());
                index += 1;
            }
            "--store-path" => {
                if index + 1 >= args.len() {
                    eprintln!("error: option '--store-path <path>' argument missing");
                    return 1;
                }
                common.store_path = Some(args[index + 1].clone());
                index += 1;
            }
            "-h" | "--help" => {
                println!("Usage: pentapro compat openspec doctor [--json] [--store <id>]");
                return 0;
            }
            other => {
                eprintln!("error: unexpected argument '{other}'");
                return 1;
            }
        }
        index += 1;
    }
    let cwd = match std::env::current_dir() {
        Ok(cwd) => cwd,
        Err(_) => return 2,
    };
    let context = root::Context::host();
    let selector = root::Selector {
        store: common.store.clone(),
        store_path: common.store_path.clone(),
    };
    let resolved = match root::resolve(&selector, &cwd, true, &context) {
        Ok(resolved) => resolved,
        Err(error) => {
            eprintln!("Error: {}", error.message);
            return 1;
        }
    };
    if common.json {
        println!(
            "{}",
            serde_json::to_string_pretty(&DoctorOut {
                root: DoctorRoot {
                    path: &resolved.path,
                    source: resolved.source.as_str(),
                    healthy: true,
                    status: Vec::new(),
                },
                store: None,
                references: Vec::new(),
                status: Vec::new(),
            })
            .expect("doctor serializes")
        );
    } else {
        println!("Doctor");
        println!();
        println!("Root");
        println!("  Location: {}", resolved.path.display());
        println!("  OpenSpec root: ok");
        println!();
        println!("References");
        println!("  (none declared)");
    }
    0
}
