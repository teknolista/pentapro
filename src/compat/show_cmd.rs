//! OpenSpec-compatible `show` command (I9 S2).

use crate::{
    compat::{
        delta,
        presets::{self, PresetError},
        root,
    },
    spec_parser::{self, Requirement},
};
use serde::Serialize;
use std::{fs, path::Path};

#[derive(Serialize)]
struct Root<'a> {
    path: &'a Path,
    source: &'a str,
    #[serde(skip_serializing_if = "Option::is_none")]
    store_id: Option<&'a str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    binding: Option<&'a Path>,
}

#[derive(Serialize)]
struct Metadata {
    version: &'static str,
    format: &'static str,
}

#[derive(Serialize)]
struct SpecOut<'a> {
    id: &'a str,
    title: &'a str,
    overview: String,
    #[serde(rename = "requirementCount")]
    requirement_count: usize,
    requirements: Vec<Requirement>,
    metadata: Metadata,
    root: Root<'a>,
}

#[derive(Serialize)]
struct ChangeOut<'a> {
    id: &'a str,
    title: &'a str,
    #[serde(rename = "deltaCount")]
    delta_count: usize,
    deltas: Vec<delta::Delta>,
    root: Root<'a>,
}

#[derive(Serialize)]
struct Status<'a> {
    severity: &'a str,
    code: &'a str,
    message: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    target: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    fix: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    recovery: Option<&'static str>,
}

#[derive(Serialize)]
struct ErrorOut<'a> {
    status: Vec<Status<'a>>,
}

struct Options {
    json: bool,
    kind: Option<String>,
    deltas_only: bool,
    requirements_only: bool,
    requirements_only_compat: bool,
    diff: bool,
    no_scenarios: bool,
    requirement: Option<usize>,
    store: Option<String>,
    store_path: Option<String>,
    item: Option<String>,
}

pub fn cli(args: &[String]) -> i32 {
    let options = match parse(args) {
        Ok(options) => options,
        Err(code) => return code,
    };
    crate::compat::telemetry::begin_action("show", options.json);
    let cwd = match std::env::current_dir() {
        Ok(cwd) => cwd,
        Err(_) => {
            eprintln!("unsupported filesystem error");
            return 2;
        }
    };
    let context = root::Context::host();
    let selector = root::Selector {
        store: options.store.clone(),
        store_path: options.store_path.clone(),
    };
    let resolved = match root::resolve(&selector, &cwd, true, &context) {
        Ok(resolved) => resolved,
        Err(error) => {
            return error_out_diagnostic(
                options.json,
                error.code,
                &error.message,
                (!error.target.is_empty()).then(|| error.target.to_owned()),
                (!error.fix.is_empty()).then(|| error.fix.clone()),
                root::recovery_for_code(error.code),
            );
        }
    };
    root::emit_banner(&resolved, options.json);
    if let Err(error) = presets::prepare_for_root(&resolved, &cwd, options.json) {
        return error_out_preset(options.json, &error);
    }
    let Some(item) = options.item.as_deref() else {
        if options.json {
            return error_out(
                true,
                "show_error",
                "No item specified and no interactive terminal.",
                None,
            );
        }
        println!("Nothing to show. Try one of:");
        println!("  openspec show <item>");
        println!("  openspec change show");
        println!("  openspec spec show");
        println!("Or run in an interactive terminal.");
        return 0;
    };
    let spec_path = resolved
        .path
        .join("openspec/specs")
        .join(item)
        .join("spec.md");
    let change_dir = resolved.path.join("openspec/changes").join(item);
    let change_path = change_dir.join("proposal.md");
    let spec_exists = safe_file(&spec_path);
    let change_exists = item != "archive"
        && !item.starts_with('.')
        && fs::symlink_metadata(&change_dir)
            .map(|metadata| metadata.file_type().is_dir())
            .unwrap_or(false);
    let kind = match options.kind.as_deref() {
        Some("spec") => "spec",
        Some("change") => "change",
        Some(other) => {
            return error_out(
                options.json,
                "show_error",
                &format!("Invalid type '{other}'. Use --type change|spec."),
                None,
            );
        }
        None => match (change_exists, spec_exists) {
            (true, true) => {
                if options.json {
                    return error_out(
                        true,
                        "ambiguous_item",
                        &format!("Ambiguous item '{item}' matches both a change and a spec."),
                        Some("Pass --type change|spec."),
                    );
                }
                eprintln!("Ambiguous item '{item}' matches both a change and a spec.");
                eprintln!(
                    "Pass --type change|spec, or use: openspec change show / openspec spec show"
                );
                return 1;
            }
            (true, false) => "change",
            (false, true) => "spec",
            (false, false) => {
                return unknown_item(&resolved.path, item, options.json);
            }
        },
    };
    if kind == "change" {
        if !change_exists {
            return error_out(
                options.json,
                "show_error",
                &format!("Change \"{item}\" not found at {}", change_path.display()),
                None,
            );
        }
        return show_change(&resolved, item, &change_dir, &options);
    }
    if !spec_exists {
        return error_out(
            options.json,
            "show_error",
            &format!("Spec '{item}' not found at {}", spec_path.display()),
            None,
        );
    }
    show_spec(&resolved, item, &spec_path, &options)
}

fn parse(args: &[String]) -> Result<Options, i32> {
    let mut options = Options {
        json: false,
        kind: None,
        deltas_only: false,
        requirements_only: false,
        requirements_only_compat: false,
        diff: false,
        no_scenarios: false,
        requirement: None,
        store: None,
        store_path: None,
        item: None,
    };
    let mut index = 0;
    while index < args.len() {
        match args[index].as_str() {
            "--json" => options.json = true,
            "--no-interactive" => {}
            "--deltas-only" => options.deltas_only = true,
            "--requirements-only" => options.requirements_only_compat = true,
            "--requirements" => options.requirements_only = true,
            "--diff" => options.diff = true,
            "--no-scenarios" => options.no_scenarios = true,
            "--type" => {
                if index + 1 >= args.len() {
                    eprintln!("error: option '--type <type>' argument missing");
                    return Err(1);
                }
                options.kind = Some(args[index + 1].clone());
                index += 1;
            }
            value if value.starts_with("--type=") => {
                options.kind = Some(value["--type=".len()..].to_owned());
            }
            "-r" | "--requirement" => {
                if index + 1 >= args.len() {
                    eprintln!("error: option '--requirement <id>' argument missing");
                    return Err(1);
                }
                options.requirement = args[index + 1].parse().ok();
                index += 1;
            }
            value if value.starts_with("--requirement=") => {
                options.requirement = value["--requirement=".len()..].parse().ok();
            }
            "--store" => {
                if options.store.is_some() {
                    eprintln!("unsupported compatibility syntax");
                    return Err(2);
                }
                if index + 1 >= args.len() {
                    eprintln!("error: option '--store <id>' argument missing");
                    return Err(1);
                }
                options.store = Some(args[index + 1].clone());
                index += 1;
            }
            value if value.starts_with("--store=") => {
                options.store = Some(value["--store=".len()..].to_owned());
            }
            "--store-path" => {
                if options.store_path.is_some() {
                    eprintln!("unsupported compatibility syntax");
                    return Err(2);
                }
                if index + 1 >= args.len() {
                    eprintln!("error: option '--store-path <path>' argument missing");
                    return Err(1);
                }
                options.store_path = Some(args[index + 1].clone());
                index += 1;
            }
            value if value.starts_with("--store-path=") => {
                options.store_path = Some(value["--store-path=".len()..].to_owned());
            }
            "-h" | "--help" => {
                print_help();
                return Err(0);
            }
            value if value.starts_with('-') => {
                eprintln!("unsupported compatibility syntax");
                return Err(2);
            }
            value => {
                if options.item.is_some() {
                    eprintln!("unsupported compatibility syntax");
                    return Err(2);
                }
                options.item = Some(value.to_owned());
            }
        }
        index += 1;
    }
    Ok(options)
}

fn print_help() {
    println!("Usage: pentapro compat openspec show [options] [item-name]");
    println!();
    println!("Show a change or spec");
    println!();
    println!("Options:");
    println!("  --json                  Output as JSON");
    println!("  --type <type>           Specify item type when ambiguous: change|spec");
    println!("  --no-interactive        Disable interactive prompts");
    println!("  --deltas-only           Show only deltas (JSON only, change)");
    println!("  --requirements-only     Alias for --deltas-only (deprecated, change)");
    println!("  --diff                  Show per-requirement diffs for delta specs (change)");
    println!("  --requirements          JSON only: Show only requirements (exclude scenarios)");
    println!("  --no-scenarios          JSON only: Exclude scenario content");
    println!("  -r, --requirement <id>  JSON only: Show specific requirement by ID (1-based)");
    println!("  --store <id>            Store id to use as the OpenSpec root");
    println!("  -h, --help              display help for command");
}

fn show_spec(resolved: &root::ResolvedRoot, item: &str, path: &Path, options: &Options) -> i32 {
    if options.deltas_only {
        eprintln!("Warning: Ignoring flags not applicable to spec: deltasOnly");
    }
    if options.diff {
        eprintln!("Warning: Ignoring flags not applicable to spec: diff");
    }
    let content = match fs::read_to_string(path) {
        Ok(content) => content,
        Err(_) => return 2,
    };
    if !options.json {
        println!("{content}");
        return 0;
    }
    let (overview, mut requirements) = match spec_parser::parse(&content) {
        Ok(value) => value,
        Err(error) => return error_out(true, "show_error", error, None),
    };
    if let Some(number) = options.requirement {
        if number == 0 || number > requirements.len() {
            return error_out(
                true,
                "show_error",
                &format!("Requirement {number} not found"),
                None,
            );
        }
        requirements = vec![requirements.remove(number - 1)];
    }
    if options.requirements_only || options.no_scenarios {
        for requirement in &mut requirements {
            requirement.scenarios = Vec::new();
        }
    }
    println!(
        "{}",
        serde_json::to_string_pretty(&SpecOut {
            id: item,
            title: item,
            overview,
            requirement_count: requirements.len(),
            requirements,
            metadata: Metadata {
                version: "1.0.0",
                format: "openspec",
            },
            root: Root {
                path: &resolved.path,
                source: resolved.source.as_str(),
                store_id: resolved.store_id.as_deref(),
                binding: resolved.binding.as_deref(),
            },
        })
        .expect("show serializes")
    );
    0
}

fn show_change(
    resolved: &root::ResolvedRoot,
    item: &str,
    change_dir: &Path,
    options: &Options,
) -> i32 {
    if options.requirements_only {
        eprintln!("Warning: Ignoring flags not applicable to change: requirements");
    }
    let _ = options.requirements_only_compat;
    if options.no_scenarios {
        eprintln!("Warning: Ignoring flags not applicable to change: scenarios");
    }
    if options.requirement.is_some() {
        eprintln!("Warning: Ignoring flags not applicable to change: requirement");
    }
    if let Err(error) = presets::load_change_preset(change_dir, &resolved.path) {
        return error_out_preset(options.json, &error);
    }
    let proposal_path = change_dir.join("proposal.md");
    let content = match fs::read_to_string(&proposal_path) {
        Ok(content) => content,
        Err(_) => return 2,
    };
    let change = match delta::load(change_dir) {
        Ok(change) => change,
        Err(_) => return 2,
    };
    if !options.json {
        println!("{content}");
        if options.diff {
            print_diffs(&change.deltas);
        }
        return 0;
    }
    println!(
        "{}",
        serde_json::to_string_pretty(&ChangeOut {
            id: item,
            title: item,
            delta_count: change.deltas.len(),
            deltas: change.deltas,
            root: Root {
                path: &resolved.path,
                source: resolved.source.as_str(),
                store_id: resolved.store_id.as_deref(),
                binding: resolved.binding.as_deref(),
            },
        })
        .expect("show serializes")
    );
    0
}

fn print_diffs(deltas: &[delta::Delta]) {
    println!("\nSpecifications Changed (diffs)");
    let mut current = None;
    for delta in deltas {
        if current.as_deref() != Some(delta.spec.as_str()) {
            current = Some(delta.spec.clone());
            println!("\n{}", delta.spec);
        }
        let Some(requirement) = &delta.requirement else {
            continue;
        };
        println!("\n  {}: {}", delta.operation, requirement.name);
        let block = requirement_block(requirement);
        for line in block.lines() {
            println!("    {line}");
        }
    }
    println!();
}

fn requirement_block(requirement: &Requirement) -> String {
    let mut lines = vec![
        format!("### Requirement: {}", requirement.name),
        requirement.text.clone(),
        String::new(),
    ];
    for scenario in &requirement.scenarios {
        lines.push(format!("#### Scenario: {}", scenario.name));
        lines.push(scenario.raw_text.clone());
        lines.push(String::new());
    }
    while lines.last().is_some_and(|line| line.is_empty()) {
        lines.pop();
    }
    lines.join("\n")
}

fn safe_file(path: &Path) -> bool {
    fs::metadata(path).is_ok_and(|metadata| metadata.is_file())
}

pub(crate) fn unknown_item(project: &Path, item: &str, json: bool) -> i32 {
    let mut changes = Vec::new();
    if let Ok(reader) = fs::read_dir(project.join("openspec/changes")) {
        for entry in reader.flatten() {
            if entry.file_name() == "archive" || !entry.file_type().is_ok_and(|kind| kind.is_dir())
            {
                continue;
            }
            let name = entry.file_name().to_string_lossy().into_owned();
            if !name.starts_with('.') {
                changes.push(name);
            }
        }
    }
    changes.sort();
    let mut specs = Vec::new();
    if let Ok(reader) = fs::read_dir(project.join("openspec/specs")) {
        for entry in reader.flatten() {
            if !entry.file_type().is_ok_and(|kind| kind.is_dir()) {
                continue;
            }
            let name = entry.file_name().to_string_lossy().into_owned();
            if !name.starts_with('.') {
                specs.push(name);
            }
        }
    }
    specs.sort();
    let mut candidates = changes;
    candidates.extend(specs);
    let suggestions = crate::compat::r#match::nearest_matches(item, &candidates, 5);
    let message = if suggestions.is_empty() {
        format!("Unknown item '{item}'.")
    } else {
        format!(
            "Unknown item '{item}'. Did you mean: {}?",
            suggestions.join(", ")
        )
    };
    if json {
        return error_out(true, "unknown_item", &message, None);
    }
    eprintln!("{message}");
    1
}

fn error_out(json: bool, code: &str, message: &str, fix: Option<&str>) -> i32 {
    error_out_diagnostic(json, code, message, None, fix.map(str::to_owned), None)
}

fn error_out_diagnostic(
    json: bool,
    code: &str,
    message: &str,
    target: Option<String>,
    fix: Option<String>,
    recovery: Option<&'static str>,
) -> i32 {
    if json {
        println!(
            "{}",
            serde_json::to_string_pretty(&ErrorOut {
                status: vec![Status {
                    severity: "error",
                    code,
                    message: message.to_owned(),
                    target,
                    fix: fix.clone(),
                    recovery,
                }],
            })
            .expect("error serializes")
        );
    } else {
        eprintln!("\u{1b}[31m✖\u{1b}[39m Error: {message}");
        if let Some(fix) = fix {
            eprintln!("{fix}");
        }
    }
    1
}

fn error_out_preset(json: bool, error: &PresetError) -> i32 {
    error_out_diagnostic(
        json,
        error.code,
        &error.message,
        error.target.clone(),
        error.fix.clone(),
        None,
    )
}
