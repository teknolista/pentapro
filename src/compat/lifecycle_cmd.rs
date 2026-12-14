//! OpenSpec-compatible `lifecycle actions` (2.3.0).
//!
//! Read-only: resolves which configured actions apply at a hook. It never
//! executes an action, launches an agent or writes a file.

use crate::compat::{project_config, root};
use serde::Serialize;
use std::path::Path;

#[derive(Serialize)]
struct RootOut<'a> {
    path: &'a Path,
    source: &'a str,
    #[serde(skip_serializing_if = "Option::is_none")]
    store_id: Option<&'a str>,
}

#[derive(Serialize)]
struct HookOut {
    hook: String,
    actions: Vec<project_config::LifecycleActionItem>,
}

#[derive(Serialize)]
struct HooksOut<'a> {
    root: RootOut<'a>,
    hooks: Vec<HookOut>,
}

#[derive(Serialize)]
struct AtOut<'a> {
    hook: &'a str,
    root: RootOut<'a>,
    actions: Vec<project_config::LifecycleActionItem>,
}

#[derive(Serialize)]
struct Status<'a> {
    severity: &'static str,
    code: &'a str,
    message: String,
    target: &'a str,
    fix: String,
}

#[derive(Serialize)]
struct HookFailure<'a> {
    hook: &'a str,
    status: Vec<Status<'a>>,
}

#[derive(Serialize)]
struct Failure<'a> {
    status: Vec<Status<'a>>,
}

struct Options {
    json: bool,
    at: Option<String>,
    store: Option<String>,
    store_path: Option<String>,
}

pub fn cli(args: &[String]) -> i32 {
    let options = match parse(args) {
        Ok(options) => options,
        Err(code) => return code,
    };
    if let Some(at) = options.at.as_deref()
        && let Some(problem) = project_config::hook_problem(at)
    {
        return fail(
            &options,
            vec![Status {
                severity: "error",
                code: "invalid_lifecycle_hook",
                message: problem,
                target: "hook",
                fix: "Pass a built-in hook such as change.apply.before, or a custom hook such as custom.security-review.completed.".to_owned(),
            }],
        );
    }
    let cwd = match std::env::current_dir() {
        Ok(cwd) => cwd,
        Err(_) => return 2,
    };
    let context = root::Context::host();
    let selector = root::Selector {
        store: options.store.clone(),
        store_path: options.store_path.clone(),
    };
    let resolved = match root::resolve(&selector, &cwd, true, &context) {
        Ok(resolved) => resolved,
        Err(error) => {
            let mut status = serde_json::json!({
                "severity": "error",
                "code": error.code,
                "message": error.message,
            });
            if !error.target.is_empty() {
                status["target"] = serde_json::Value::String(error.target.to_owned());
            }
            if !error.fix.is_empty() {
                status["fix"] = serde_json::Value::String(error.fix.clone());
            }
            if options.json {
                if let Some(at) = options.at.as_deref() {
                    println!(
                        "{}",
                        serde_json::to_string_pretty(&serde_json::json!({
                            "hook": at,
                            "status": [status]
                        }))
                        .unwrap()
                    );
                } else {
                    println!(
                        "{}",
                        serde_json::to_string_pretty(&serde_json::json!({ "status": [status] }))
                            .unwrap()
                    );
                }
            } else {
                eprintln!("Error: {}", error.message);
                if !error.fix.is_empty() {
                    eprintln!("Fix: {}", error.fix);
                }
            }
            return 1;
        }
    };
    let root_out = RootOut {
        path: &resolved.path,
        source: resolved.source.as_str(),
        store_id: resolved.store_id.as_deref(),
    };
    let read = project_config::read_lifecycle_for_root(&resolved, &cwd);
    if let project_config::LifecycleRead::Invalid { issues, file_path } = &read {
        let fix = format!(
            "Fix lifecycle: in {}, then check it with {}.",
            file_path.display(),
            project_config::with_store_flag(&resolved, "openspec lifecycle actions")
        );
        return fail(
            &options,
            issues
                .iter()
                .map(|issue| Status {
                    severity: "error",
                    code: "invalid_lifecycle_config",
                    message: issue.clone(),
                    target: "lifecycle",
                    fix: fix.clone(),
                })
                .collect(),
        );
    }
    let config = match read {
        project_config::LifecycleRead::Ok { config, .. } => config,
        _ => project_config::LifecycleConfig {
            actions: Default::default(),
            triggers: Vec::new(),
        },
    };
    if let Some(at) = options.at.as_deref() {
        let actions = project_config::resolve_lifecycle_actions(&config, at);
        if options.json {
            println!(
                "{}",
                serde_json::to_string_pretty(&AtOut {
                    hook: at,
                    root: root_out,
                    actions,
                })
                .expect("lifecycle output serializes")
            );
        } else if actions.is_empty() {
            println!("No lifecycle actions are configured for {at}.");
        } else {
            println!("{at}");
            print_actions(&actions, true);
        }
        return 0;
    }
    let mut seen = Vec::new();
    for trigger in &config.triggers {
        if !seen.contains(&trigger.on) {
            seen.push(trigger.on.clone());
        }
    }
    let hooks: Vec<HookOut> = seen
        .into_iter()
        .map(|hook| HookOut {
            actions: project_config::resolve_lifecycle_actions(&config, &hook),
            hook,
        })
        .collect();
    if options.json {
        println!(
            "{}",
            serde_json::to_string_pretty(&HooksOut {
                root: root_out,
                hooks,
            })
            .expect("lifecycle output serializes")
        );
        return 0;
    }
    if hooks.is_empty() {
        println!("No lifecycle actions are configured.");
        println!(
            "Add actions and triggers under lifecycle: in openspec/config.yaml to attach agent instructions to workflow hooks."
        );
        return 0;
    }
    println!("Lifecycle actions ({})", resolved.path.display());
    for hook in &hooks {
        println!();
        println!("{}", hook.hook);
        print_actions(&hook.actions, false);
    }
    println!();
    println!(
        "Show one hook with its instructions: {}",
        project_config::with_store_flag(&resolved, "openspec lifecycle actions --at <hook>")
    );
    0
}

fn print_actions(actions: &[project_config::LifecycleActionItem], with_instructions: bool) {
    for (index, action) in actions.iter().enumerate() {
        println!(
            "  {}. {} ({}): {}",
            index + 1,
            action.id,
            action.mode,
            project_config::sanitize_inline(&action.title, usize::MAX)
        );
        if let Some(description) = &action.description {
            println!(
                "     {}",
                project_config::sanitize_inline(description, usize::MAX)
            );
        }
        if with_instructions {
            for line in action.instructions.split('\n') {
                println!("     | {line}");
            }
        }
    }
}

fn fail(options: &Options, status: Vec<Status<'_>>) -> i32 {
    if options.json {
        if let Some(at) = options.at.as_deref() {
            println!(
                "{}",
                serde_json::to_string_pretty(&HookFailure { hook: at, status }).unwrap()
            );
        } else {
            println!(
                "{}",
                serde_json::to_string_pretty(&Failure { status }).unwrap()
            );
        }
    } else {
        for entry in &status {
            eprintln!("Error: {}", entry.message);
        }
        if let Some(first) = status.first() {
            eprintln!("Fix: {}", first.fix);
        }
    }
    1
}

fn parse(args: &[String]) -> Result<Options, i32> {
    let mut options = Options {
        json: false,
        at: None,
        store: None,
        store_path: None,
    };
    let mut index = 0;
    while index < args.len() {
        match args[index].as_str() {
            "--json" => options.json = true,
            "--at" => {
                let Some(value) = args.get(index + 1) else {
                    eprintln!("error: option '--at <hook>' argument missing");
                    return Err(1);
                };
                options.at = Some(value.clone());
                index += 1;
            }
            value if value.starts_with("--at=") => {
                options.at = Some(value["--at=".len()..].to_owned());
            }
            "--store" => {
                let Some(value) = args.get(index + 1) else {
                    eprintln!("error: option '--store <id>' argument missing");
                    return Err(1);
                };
                options.store = Some(value.clone());
                index += 1;
            }
            value if value.starts_with("--store=") => {
                options.store = Some(value["--store=".len()..].to_owned());
            }
            "--store-path" => {
                let Some(value) = args.get(index + 1) else {
                    eprintln!("error: option '--store-path <path>' argument missing");
                    return Err(1);
                };
                options.store_path = Some(value.clone());
                index += 1;
            }
            value if value.starts_with("--store-path=") => {
                options.store_path = Some(value["--store-path=".len()..].to_owned());
            }
            "-h" | "--help" => {
                println!(
                    "Usage: pentapro compat openspec lifecycle actions [--at <hook>] [--json] [--store <id>]"
                );
                return Err(0);
            }
            other => {
                eprintln!("error: unexpected argument '{other}'");
                return Err(1);
            }
        }
        index += 1;
    }
    Ok(options)
}
