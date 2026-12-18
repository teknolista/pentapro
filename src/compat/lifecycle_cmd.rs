//! OpenSpec-compatible `lifecycle actions` (2.3.0, extended for 2.4.1 presets).
//!
//! Read-only: resolves which configured actions apply at a hook. It never
//! executes an action, launches an agent or writes a file.

use crate::compat::{
    diagnostic::StatusEntry,
    presets::{self, PresetError},
    project_config::{self, LifecycleConfig, LifecycleError},
    root,
};
use serde::Serialize;
use std::path::Path;

#[derive(Serialize)]
struct RootOut<'a> {
    path: &'a Path,
    source: &'a str,
    #[serde(skip_serializing_if = "Option::is_none")]
    store_id: Option<&'a str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    binding: Option<&'a Path>,
}

#[derive(Serialize, Clone)]
struct HookOut {
    hook: String,
    actions: Vec<project_config::LifecycleActionItem>,
}

#[derive(Serialize)]
#[serde(untagged)]
enum PresetOut {
    Error {
        name: String,
        error: LifecycleError,
    },
    Hooks {
        name: String,
        hooks: Vec<HookOut>,
    },
    Actions {
        name: String,
        actions: Vec<project_config::LifecycleActionItem>,
    },
}

#[derive(Serialize)]
struct HooksOut<'a> {
    root: RootOut<'a>,
    hooks: Vec<HookOut>,
    #[serde(skip_serializing_if = "Option::is_none")]
    presets: Option<Vec<PresetOut>>,
}

#[derive(Serialize)]
struct AtOut<'a> {
    hook: &'a str,
    root: RootOut<'a>,
    actions: Vec<project_config::LifecycleActionItem>,
    #[serde(skip_serializing_if = "Option::is_none")]
    presets: Option<Vec<PresetOut>>,
}

#[derive(Serialize)]
struct HookFailure<'a> {
    hook: &'a str,
    status: Vec<StatusEntry>,
}

#[derive(Serialize)]
struct Failure {
    status: Vec<StatusEntry>,
}

struct Options {
    json: bool,
    at: Option<String>,
    store: Option<String>,
    store_path: Option<String>,
}

struct PresetActions {
    name: String,
    hooks: Vec<HookOut>,
    error: Option<LifecycleError>,
}

fn list_hooks(config: &LifecycleConfig) -> Vec<HookOut> {
    let mut seen = Vec::new();
    for trigger in &config.triggers {
        if !seen.contains(&trigger.on) {
            seen.push(trigger.on.clone());
        }
    }
    seen.into_iter()
        .map(|hook| HookOut {
            actions: project_config::resolve_lifecycle_actions(config, &hook),
            hook,
        })
        .collect()
}

fn list_preset_actions(
    resolved: &root::ResolvedRoot,
    project: &project_config::LifecycleRead,
) -> Result<Vec<PresetActions>, PresetError> {
    let mut result = Vec::new();
    for preset in presets::load_linked_presets(&resolved.path)? {
        let read = presets::read_preset_lifecycle(&preset);
        if matches!(read, project_config::LifecycleRead::Unconfigured) {
            continue;
        }
        let combined = presets::combine_lifecycle_configs(&preset, &read, project);
        if matches!(combined, project_config::LifecycleRead::Invalid { .. }) {
            let error = project_config::to_lifecycle_error(&combined, resolved);
            result.push(PresetActions {
                name: preset.name.clone(),
                hooks: Vec::new(),
                error: Some(error),
            });
            continue;
        }
        if let project_config::LifecycleRead::Ok { config, .. } = &read {
            let hooks = list_hooks(config);
            if !hooks.is_empty() {
                result.push(PresetActions {
                    name: preset.name.clone(),
                    hooks,
                    error: None,
                });
            }
        }
    }
    Ok(result)
}

fn print_preset_actions(presets: &[PresetActions], at_hook: bool) {
    for preset in presets {
        println!();
        println!("Preset: {}", preset.name);
        if let Some(error) = &preset.error {
            for issue in &error.issues {
                println!("  Error: {issue}");
            }
            println!("  Fix: {}", error.fix);
        }
        for hook in &preset.hooks {
            if !at_hook {
                println!();
                println!("{}", hook.hook);
            }
            print_actions(&hook.actions, at_hook);
        }
    }
}

pub fn cli(args: &[String]) -> i32 {
    let options = match parse(args) {
        Ok(options) => options,
        Err(code) => return code,
    };
    crate::compat::telemetry::begin_action("lifecycle:actions", options.json);
    if let Some(at) = options.at.as_deref()
        && let Some(problem) = project_config::hook_problem(at)
    {
        return fail(
            &options,
            vec![StatusEntry::error(
                "invalid_lifecycle_hook",
                problem,
                Some("hook".to_owned()),
                Some("Pass a built-in hook such as change.apply.before, or a custom hook such as custom.security-review.completed.".to_owned()),
                None,
            )],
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
            if options.json {
                let entry = root::root_error_entry(&error);
                if let Some(at) = options.at.as_deref() {
                    println!(
                        "{}",
                        serde_json::to_string_pretty(&HookFailure {
                            hook: at,
                            status: vec![entry],
                        })
                        .unwrap()
                    );
                } else {
                    println!(
                        "{}",
                        serde_json::to_string_pretty(&Failure {
                            status: vec![entry],
                        })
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
    root::emit_banner(&resolved, options.json);
    if let Err(error) = presets::prepare_for_root(&resolved, &cwd, options.json) {
        if options.json {
            if let Some(at) = options.at.as_deref() {
                println!(
                    "{}",
                    serde_json::to_string_pretty(&HookFailure {
                        hook: at,
                        status: vec![error.diagnostic()],
                    })
                    .unwrap()
                );
            } else {
                println!(
                    "{}",
                    serde_json::to_string_pretty(&Failure {
                        status: vec![error.diagnostic()],
                    })
                    .unwrap()
                );
            }
        } else {
            eprintln!("Error: {}", error.message);
            if let Some(fix) = &error.fix {
                eprintln!("Fix: {fix}");
            }
        }
        return 1;
    }
    let root_out = RootOut {
        path: &resolved.path,
        source: resolved.source.as_str(),
        store_id: resolved.store_id.as_deref(),
        binding: resolved.binding.as_deref(),
    };
    let read = project_config::read_lifecycle_for_root(&resolved, &cwd);
    if let project_config::LifecycleRead::Invalid {
        issues,
        file_path,
        fix: explicit,
    } = &read
    {
        let fix = explicit.clone().unwrap_or_else(|| {
            format!(
                "Fix lifecycle: in {}, then check it with {}.",
                file_path.display(),
                project_config::with_store_flag(&resolved, "openspec lifecycle actions")
            )
        });
        return fail(
            &options,
            issues
                .iter()
                .map(|issue| {
                    StatusEntry::error(
                        "invalid_lifecycle_config",
                        issue.clone(),
                        Some("lifecycle".to_owned()),
                        Some(fix.clone()),
                        None,
                    )
                })
                .collect(),
        );
    }
    let config = match &read {
        project_config::LifecycleRead::Ok { config, .. } => config.clone(),
        _ => LifecycleConfig {
            actions: Default::default(),
            triggers: Vec::new(),
        },
    };
    let preset_actions = match list_preset_actions(&resolved, &read) {
        Ok(actions) => actions,
        Err(error) => {
            if options.json {
                println!(
                    "{}",
                    serde_json::to_string_pretty(&Failure {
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
            return 1;
        }
    };
    let links_presets = !presets::linked_preset_names(&resolved.path)
        .unwrap_or_default()
        .is_empty();
    if let Some(at) = options.at.as_deref() {
        let actions = project_config::resolve_lifecycle_actions(&config, at);
        let mut presets_at_hook: Vec<PresetActions> = preset_actions
            .into_iter()
            .map(|preset| {
                let hooks = if preset.error.is_some() {
                    Vec::new()
                } else {
                    preset
                        .hooks
                        .into_iter()
                        .filter(|hook| hook.hook == at)
                        .collect()
                };
                PresetActions {
                    name: preset.name,
                    hooks,
                    error: preset.error,
                }
            })
            .filter(|preset| !preset.hooks.is_empty() || preset.error.is_some())
            .collect();
        let presets_json = links_presets.then(|| {
            presets_at_hook
                .iter()
                .map(|preset| {
                    if let Some(error) = &preset.error {
                        PresetOut::Error {
                            name: preset.name.clone(),
                            error: error.clone(),
                        }
                    } else {
                        PresetOut::Actions {
                            name: preset.name.clone(),
                            actions: preset.hooks[0].actions.clone(),
                        }
                    }
                })
                .collect()
        });
        if options.json {
            println!(
                "{}",
                serde_json::to_string_pretty(&AtOut {
                    hook: at,
                    root: root_out,
                    actions,
                    presets: presets_json,
                })
                .expect("lifecycle output serializes")
            );
        } else if actions.is_empty() && presets_at_hook.is_empty() {
            println!("No lifecycle actions are configured for {at}.");
        } else {
            println!("{at}");
            print_actions(&actions, true);
            print_preset_actions(&presets_at_hook, true);
        }
        let _ = &mut presets_at_hook;
        return 0;
    }
    let hooks = list_hooks(&config);
    let presets_json = links_presets.then(|| {
        preset_actions
            .iter()
            .map(|preset| {
                if let Some(error) = &preset.error {
                    PresetOut::Error {
                        name: preset.name.clone(),
                        error: error.clone(),
                    }
                } else {
                    PresetOut::Hooks {
                        name: preset.name.clone(),
                        hooks: preset.hooks.clone(),
                    }
                }
            })
            .collect()
    });
    if options.json {
        println!(
            "{}",
            serde_json::to_string_pretty(&HooksOut {
                root: root_out,
                hooks,
                presets: presets_json,
            })
            .expect("lifecycle output serializes")
        );
        return 0;
    }
    if hooks.is_empty() && preset_actions.is_empty() {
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
    print_preset_actions(&preset_actions, false);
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

fn fail(options: &Options, status: Vec<StatusEntry>) -> i32 {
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
        if let Some(first) = status.first()
            && let Some(fix) = &first.fix
        {
            eprintln!("Fix: {fix}");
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
