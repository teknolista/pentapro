//! OpenSpec-compatible `context` and `doctor` commands (I9 S6).
//!
//! `context --code-workspace` intentionally refuses targets outside the
//! selected root (I9-R22), which is a documented safety divergence from the
//! pinned oracle that accepts an absolute outside path.

use crate::compat::root;
use serde::Serialize;
use std::{fs, path::Path};

#[derive(Serialize)]
struct RootOut<'a> {
    path: &'a Path,
    source: &'a str,
    role: &'static str,
}

#[derive(Serialize)]
struct ContextOut<'a> {
    root: RootOut<'a>,
    members: Vec<String>,
    status: Vec<String>,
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
            serde_json::to_string_pretty(&ContextOut {
                root: RootOut {
                    path: &resolved.path,
                    source: resolved.source.as_str(),
                    role: "openspec_root",
                },
                members: Vec::new(),
                status: Vec::new(),
            })
            .expect("context serializes")
        );
    } else {
        print_context(&resolved.path);
    }
    let Some(workspace) = workspace else {
        return 0;
    };
    let requested = cwd.join(&workspace);
    let path = if requested.is_absolute() {
        requested
    } else {
        cwd.join(&workspace)
    };
    if !path.starts_with(&resolved.path) {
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
    if path.exists()
        && fs::symlink_metadata(&path).is_ok_and(|metadata| metadata.file_type().is_symlink())
    {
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
    let name = resolved
        .path
        .file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_else(|| resolved.path.display().to_string());
    let body = serde_json::json!({
        "folders": [{"name": name, "path": resolved.path.display().to_string()}]
    });
    let text = serde_json::to_string_pretty(&body).unwrap();
    if let Err(error) = fs::write(&path, format!("{text}\n")) {
        eprintln!("Error: cannot write {}: {error}", path.display());
        return 1;
    }
    eprintln!("Wrote {} (1 folders)", path.display());
    0
}

fn print_context(path: &Path) {
    let name = path
        .file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_else(|| path.display().to_string());
    println!("Working context for {name} ({})", path.display());
    println!();
    println!("OpenSpec root");
    println!("  {name}  {}", path.display());
    println!();
    println!("No references declared; the working set is this root alone.");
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
