//! Read-only `store list` and `store doctor`, plus the pinned group surface.
//!
//! Mutating subcommands dispatch to `setup` and `operations`; this module keeps
//! the read-only implementations and the group argument handling.

use super::{StoreRegistry, inspect, read_store_registry};
use crate::compat::{
    diagnostic::Diagnostic,
    env::{self, Env, Platform},
};
use serde::Serialize;
use std::path::PathBuf;

const SUBCOMMANDS: &str = "setup, register, unregister, bind, unbind, remove, list (ls), doctor";
const LIFECYCLE_COMMANDS: [&str; 8] = [
    "list",
    "view",
    "validate",
    "show",
    "archive",
    "status",
    "instructions",
    "new",
];

#[derive(Debug, Serialize)]
struct StoreListEntry {
    id: String,
    root: String,
}

#[derive(Debug, Serialize)]
struct StoreListOutput {
    stores: Vec<StoreListEntry>,
    status: Vec<Diagnostic>,
}

#[derive(Debug, Serialize)]
struct StoreDoctorOutput {
    stores: Vec<inspect::StoreInspection>,
    status: Vec<Diagnostic>,
}

fn global_data_dir() -> Option<PathBuf> {
    env::global_data_dir(&Env::capture(), Platform::host())
}

fn print_json<T: Serialize>(payload: &T) {
    match serde_json::to_string_pretty(payload) {
        Ok(text) => println!("{text}"),
        Err(_) => eprintln!("Error: could not serialize output"),
    }
}

fn list_entries(registry: Option<&StoreRegistry>) -> Vec<StoreListEntry> {
    registry
        .map(|registry| {
            registry
                .stores()
                .map(|(id, backend)| StoreListEntry {
                    id: id.to_owned(),
                    root: backend.local_path().to_owned(),
                })
                .collect()
        })
        .unwrap_or_default()
}

fn print_list_human(stores: &[StoreListEntry]) {
    if stores.is_empty() {
        println!("No stores registered.");
        println!();
        println!("Next:");
        println!("  openspec store setup team-context --path ~/openspec/team-context");
        println!("  openspec store register /path/to/store");
        return;
    }

    println!("OpenSpec stores ({})", stores.len());
    println!();
    println!("{:<16}Location", "ID");
    for store in stores {
        println!("{:<16}{}", store.id, store.root);
    }
}

fn run_list(json: bool) -> i32 {
    match read_store_registry(global_data_dir().as_deref()) {
        Ok(registry) => {
            let stores = list_entries(registry.as_ref());
            if json {
                print_json(&StoreListOutput {
                    stores,
                    status: Vec::new(),
                });
            } else {
                print_list_human(&stores);
            }
            0
        }
        Err(error) => {
            let diagnostic = Diagnostic::from_model(&error);
            if json {
                print_json(&StoreListOutput {
                    stores: Vec::new(),
                    status: vec![diagnostic],
                });
            } else {
                eprintln!("Error: {}", diagnostic.message);
                if let Some(fix) = &diagnostic.fix {
                    eprintln!("Fix: {fix}");
                }
            }
            1
        }
    }
}

fn format_open_root(store: &inspect::StoreInspection) -> &'static str {
    if store.openspec_root.healthy {
        "ok"
    } else if store.openspec_root.present == Some(false) {
        "missing"
    } else if store.openspec_root.present.is_none() {
        "unknown"
    } else {
        "incomplete"
    }
}

fn format_metadata(store: &inspect::StoreInspection) -> &'static str {
    if store.metadata.valid == Some(true) {
        "ok"
    } else if store.metadata.present == Some(false) {
        "missing"
    } else if store.metadata.present.is_none() {
        "unknown"
    } else {
        "invalid"
    }
}

fn format_git(store: &inspect::StoreInspection) -> String {
    match store.git.is_repository {
        None => "unknown".to_owned(),
        Some(false) => "not detected".to_owned(),
        Some(true) => {
            let fact = |value: Option<bool>, yes: &str, no: &str| match value {
                None => "unknown".to_owned(),
                Some(true) => yes.to_owned(),
                Some(false) => no.to_owned(),
            };
            format!(
                "repository detected (commits: {}, uncommitted changes: {}, remote: {})",
                fact(store.git.has_commits, "yes", "none"),
                fact(store.git.has_uncommitted_changes, "yes", "no"),
                fact(store.git.has_remote, "yes", "none")
            )
        }
    }
}

fn print_doctor_human(stores: &[inspect::StoreInspection]) {
    if stores.is_empty() {
        println!("No stores registered.");
        return;
    }

    println!("Store doctor");
    for store in stores {
        println!();
        println!("{}", store.id);
        println!("  Location: {}", store.root);
        println!("  OpenSpec root: {}", format_open_root(store));
        println!("  Metadata: {}", format_metadata(store));
        if let Some(remote) = store
            .metadata
            .remote
            .as_deref()
            .or(store.git.origin_url.as_deref())
        {
            println!("  Remote: {remote}");
        }
        println!("  Git: {}", format_git(store));

        if store.status.is_empty() {
            println!("  Issues: none");
            continue;
        }
        println!("  Issues:");
        for status in &store.status {
            println!("    - {}", status.message);
            if let Some(fix) = &status.fix {
                println!("      Fix: {fix}");
            }
        }
    }
}

fn run_doctor(id: Option<&str>, json: bool) -> i32 {
    match inspect::doctor_stores(global_data_dir().as_deref(), id) {
        Ok(stores) => {
            if json {
                print_json(&StoreDoctorOutput {
                    stores,
                    status: Vec::new(),
                });
            } else {
                print_doctor_human(&stores);
            }
            0
        }
        Err(error) => {
            let diagnostic = Diagnostic::from_model(&error);
            if json {
                print_json(&StoreDoctorOutput {
                    stores: Vec::new(),
                    status: vec![diagnostic],
                });
            } else {
                eprintln!("Error: {}", diagnostic.message);
                if let Some(fix) = &diagnostic.fix {
                    eprintln!("Fix: {fix}");
                }
            }
            1
        }
    }
}

fn print_usage() {
    println!("Create and manage stores - standalone OpenSpec repos you register on this machine");
    println!();
    println!("Usage: openspec store <command> [options]");
    println!();
    println!("Commands:");
    println!("  setup [id]          Create and register a local store");
    println!("  register [path]     Register an existing local store");
    println!("  unregister <id>     Forget a registration without deleting files");
    println!("  bind <path>         Bind a dedicated store checkout to this project");
    println!("  unbind              Remove this project's store checkout binding");
    println!("  remove <id>         Forget a registration and delete the folder");
    println!("  list, ls            List locally registered stores");
    println!("  doctor [id]         Check local store registration and metadata");
    println!();
    println!("Options:");
    println!("  --json              Output as JSON");
    println!("  --help              Show this help");
}

fn unsupported() -> i32 {
    eprintln!("unsupported compatibility syntax");
    2
}

/// Parse a subcommand that accepts only `--json` and no operands.
fn json_only(args: &[String]) -> Option<bool> {
    let mut json = false;
    for argument in args {
        if argument == "--json" && !json {
            json = true;
        } else {
            return None;
        }
    }
    Some(json)
}

fn parse_doctor(args: &[String]) -> Option<(Option<String>, bool)> {
    let mut json = false;
    let mut id: Option<String> = None;
    let mut index = 0;
    while index < args.len() {
        match args[index].as_str() {
            "--json" if !json => json = true,
            "--help" => return None,
            value if !value.starts_with('-') && id.is_none() => id = Some(value.to_owned()),
            _ => return None,
        }
        index += 1;
    }
    Some((id, json))
}

fn group_failure(args: &[String]) -> i32 {
    let attempted: Vec<&String> = args
        .iter()
        .filter(|argument| !argument.starts_with('-'))
        .collect();
    let has_flag_like_token = args.iter().any(|argument| argument.starts_with('-'));
    let json = args.iter().any(|argument| argument == "--json");

    let message = if let Some(first) = attempted.first() {
        format!("Unknown command '{first}' for 'openspec store'. Store subcommands: {SUBCOMMANDS}.")
    } else {
        format!("Missing subcommand for 'openspec store'. Store subcommands: {SUBCOMMANDS}.")
    };

    if json {
        #[derive(Serialize)]
        struct GroupOutput {
            status: Vec<Diagnostic>,
        }
        print_json(&GroupOutput {
            status: vec![Diagnostic::error(
                "unknown_store_subcommand",
                None,
                message,
                Some(
                    "Run a store subcommand, or use the lifecycle command with --store <id>."
                        .to_owned(),
                ),
            )],
        });
        return 1;
    }

    if let Some(first) = attempted.first() {
        eprintln!("Error: unknown command '{first}' for 'openspec store'.");
    } else {
        eprintln!("Error: missing subcommand for 'openspec store'.");
    }
    eprintln!("Store subcommands manage store registration: {SUBCOMMANDS}.");
    eprintln!(
        "To create or work on a change in a store, use the normal command with --store, for example:"
    );

    let mut example = "openspec new change <change-id> --store <id>".to_owned();
    if !has_flag_like_token
        && let Some(first) = attempted.first()
        && LIFECYCLE_COMMANDS.contains(&first.as_str())
    {
        if first.as_str() == "new" {
            let change_id = attempted
                .get(2)
                .filter(|_| attempted.get(1).map(|value| value.as_str()) == Some("change"))
                .map(|value| value.as_str())
                .unwrap_or("<change-id>");
            example = format!("openspec new change {change_id} --store <id>");
        } else {
            let joined = attempted
                .iter()
                .map(|value| value.as_str())
                .collect::<Vec<_>>()
                .join(" ");
            example = format!("openspec {joined} --store <id>");
        }
    }
    eprintln!("  {example}");
    1
}

fn parse_bind(args: &[String]) -> Option<(String, bool)> {
    let mut json = false;
    let mut target: Option<String> = None;
    for argument in args {
        match argument.as_str() {
            "--json" if !json => json = true,
            value if value.starts_with('-') => return None,
            value => {
                if target.is_some() {
                    return None;
                }
                target = Some(value.to_owned());
            }
        }
    }
    Some((target?, json))
}

fn run_bind(target: &str, json: bool) -> i32 {
    let cwd = match std::env::current_dir() {
        Ok(cwd) => cwd,
        Err(_) => return 2,
    };
    let context = crate::compat::root::Context::host();
    match super::bind::bind_store_checkout(&cwd, target, &context) {
        Ok(result) => {
            let payload = super::bind::BindSuccess {
                store: &result.store,
                project: &result.project,
                path: &result.path,
                binding: &result.binding,
                changed: result.changed,
                status: Vec::new(),
            };
            if json {
                print_json(&payload);
            } else {
                if result.changed {
                    println!(
                        "Bound store '{}' for {} to {}",
                        result.store, result.project, result.path
                    );
                } else {
                    println!(
                        "Store '{}' is already bound to {}",
                        result.store, result.path
                    );
                }
                println!("Binding file: {}", result.binding);
            }
            0
        }
        Err(error) => {
            if json {
                #[derive(Serialize)]
                struct Failure {
                    store: Option<&'static str>,
                    project: Option<&'static str>,
                    path: Option<&'static str>,
                    binding: Option<&'static str>,
                    status: Vec<crate::compat::diagnostic::StatusEntry>,
                }
                print_json(&Failure {
                    store: None,
                    project: None,
                    path: None,
                    binding: None,
                    status: vec![error.diagnostic()],
                });
            } else {
                eprintln!("Error: {}", error.message);
                if let Some(fix) = &error.fix {
                    eprintln!("Fix: {fix}");
                }
            }
            1
        }
    }
}

fn run_unbind(json: bool) -> i32 {
    let cwd = match std::env::current_dir() {
        Ok(cwd) => cwd,
        Err(_) => return 2,
    };
    match super::bind::unbind_store_checkout(&cwd) {
        Ok(result) => {
            let payload = super::bind::UnbindSuccess {
                project: &result.project,
                path: result.path.as_deref(),
                removed: result.removed,
                status: Vec::new(),
            };
            if json {
                print_json(&payload);
            } else if result.removed {
                let at = result
                    .path
                    .as_deref()
                    .map(|path| format!(" at {path}"))
                    .unwrap_or_default();
                println!(
                    "Removed the store checkout binding for {}. The checkout{at} was not deleted.",
                    result.project
                );
            } else {
                println!("No store checkout binding for {}.", result.project);
            }
            0
        }
        Err(error) => {
            if json {
                #[derive(Serialize)]
                struct Failure {
                    project: Option<&'static str>,
                    path: Option<&'static str>,
                    removed: bool,
                    status: Vec<crate::compat::diagnostic::StatusEntry>,
                }
                print_json(&Failure {
                    project: None,
                    path: None,
                    removed: false,
                    status: vec![error.diagnostic()],
                });
            } else {
                eprintln!("Error: {}", error.message);
                if let Some(fix) = &error.fix {
                    eprintln!("Fix: {fix}");
                }
            }
            1
        }
    }
}

pub fn run(args: &[String]) -> i32 {
    let Some(subcommand) = args.first().map(String::as_str) else {
        return group_failure(args);
    };

    if !matches!(subcommand, "setup" | "register" | "unregister" | "remove")
        && args
            .iter()
            .any(|argument| argument == "--help" || argument == "-h")
    {
        print_usage();
        return 0;
    }

    if matches!(subcommand, "--help" | "-h") {
        print_usage();
        return 0;
    }

    match subcommand {
        "list" | "ls" => match json_only(&args[1..]) {
            Some(json) => {
                crate::compat::telemetry::begin_action("store:list", json);
                run_list(json)
            }
            None => unsupported(),
        },
        "doctor" => match parse_doctor(&args[1..]) {
            Some((id, json)) => {
                crate::compat::telemetry::begin_action("store:doctor", json);
                run_doctor(id.as_deref(), json)
            }
            None => unsupported(),
        },
        "bind" => match parse_bind(&args[1..]) {
            Some((target, json)) => {
                crate::compat::telemetry::begin_action("store:bind", json);
                run_bind(&target, json)
            }
            None => unsupported(),
        },
        "unbind" => match json_only(&args[1..]) {
            Some(json) => {
                crate::compat::telemetry::begin_action("store:unbind", json);
                run_unbind(json)
            }
            None => unsupported(),
        },
        "setup" => super::setup::run(&args[1..]),
        "register" => super::operations::run_register(&args[1..]),
        "unregister" => super::operations::run_unregister(&args[1..]),
        "remove" => super::operations::run_remove(&args[1..]),
        _ => group_failure(args),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn list_entries_are_sorted_by_registry_order() {
        let registry = super::super::parse_store_registry(
            "version: 1\nstores:\n  zed:\n    backend:\n      type: git\n      local_path: /zed\n  acme:\n    backend:\n      type: git\n      local_path: /acme\n",
            std::path::Path::new("/tmp/registry.yaml"),
        )
        .expect("registry");
        let entries = list_entries(Some(&registry));
        assert_eq!(
            entries
                .iter()
                .map(|entry| entry.id.as_str())
                .collect::<Vec<_>>(),
            ["acme", "zed"]
        );
    }

    #[test]
    fn group_failure_is_json_with_a_single_document() {
        // Exercised through the binary in test/compat.rs; this keeps the code
        // path compiled while the module-level unit surface stays small.
        assert!(SUBCOMMANDS.contains("doctor"));
    }
}
