//! OpenSpec-compatible `new change` command (I9 S3).

use crate::compat::{
    list_cmd,
    presets::{self, PresetError},
    root, view,
};
use serde::Serialize;
use std::{
    fs,
    path::{Path, PathBuf},
};

#[derive(Serialize)]
struct ChangeInfo {
    id: String,
    path: String,
    #[serde(rename = "metadataPath")]
    metadata_path: String,
    schema: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    preset: Option<String>,
}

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
struct Output<'a> {
    change: Option<ChangeInfo>,
    #[serde(skip_serializing_if = "Option::is_none")]
    root: Option<Root<'a>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    status: Option<Vec<Status<'a>>>,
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

struct Options {
    name: String,
    description: Option<String>,
    goal: Option<String>,
    schema: Option<String>,
    preset: Option<String>,
    json: bool,
    store: Option<String>,
    store_path: Option<String>,
}

pub fn cli(args: &[String]) -> i32 {
    let options = match parse(args) {
        Ok(options) => options,
        Err(code) => return code,
    };
    crate::compat::telemetry::begin_action("new:change", options.json);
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
        Err(failure) => return error_root(&options, &failure),
    };
    root::emit_banner(&resolved, options.json);
    if let Err(error) = presets::prepare_for_root(&resolved, &cwd, options.json) {
        return error_preset(&options, &error);
    }
    if let Err(message) = validate_name(&options.name) {
        return error(&options, &message, None);
    }
    let preset = match presets::choose_preset_for_new_change(
        options.preset.as_deref(),
        options.schema.as_deref(),
        &resolved.path,
    ) {
        Ok(preset) => preset,
        Err(error) => return error_preset(&options, &error),
    };
    let explicit_schema = options.schema.as_deref().filter(|value| !value.is_empty());
    let schema_name = preset
        .as_ref()
        .map(|preset| preset.schema.name.clone())
        .or_else(|| explicit_schema.map(str::to_owned))
        .or_else(|| view::read_project_schema(&resolved.path))
        .unwrap_or_else(|| "spec-driven".to_owned());
    let available = view::list_schema_names(&resolved.path);
    if preset.is_none() && !available.contains(&schema_name) {
        let message = format!(
            "Schema '{}' not found. Available schemas:\n  {}",
            schema_name,
            available.join("\n  ")
        );
        return error(&options, &message, None);
    }
    let schema = if let Some(preset) = &preset {
        view::load_schema_from_dir(&preset.schema.dir)
    } else {
        match view::resolve_schema_dir(&schema_name, &resolved.path) {
            Ok((dir, _)) => view::load_schema_from_dir(&dir),
            Err(message) => Err(message),
        }
    };
    let schema = match schema {
        Ok(schema) => schema,
        Err(message) => return error(&options, &message, None),
    };
    let skip_specs = !schema
        .artifacts
        .iter()
        .any(|artifact| view::is_specs_artifact_path(&artifact.generates));
    if !options.json {
        if let Some(preset) = &preset {
            eprintln!(
                "- Creating change '{}' with preset '{}'...",
                options.name, preset.name
            );
        } else {
            eprintln!(
                "- Creating change '{}' with schema '{}'...",
                options.name, schema_name
            );
        }
    }
    let change_dir = resolved.path.join("openspec/changes").join(&options.name);
    if change_dir.exists() {
        let message = format!(
            "Change '{}' already exists at {}",
            options.name,
            change_dir.display()
        );
        return error(&options, &message, None);
    }
    if let Err(message) = create(
        &resolved.path,
        &change_dir,
        &options,
        &schema_name,
        preset.as_ref().map(|value| value.name.as_str()),
        skip_specs,
    ) {
        return error(&options, &message, None);
    }
    let preset_name = preset.as_ref().map(|value| value.name.clone());
    if options.json {
        let root_out = Root {
            path: &resolved.path,
            source: resolved.source.as_str(),
            store_id: resolved.store_id.as_deref(),
            binding: resolved.binding.as_deref(),
        };
        println!(
            "{}",
            serde_json::to_string_pretty(&Output {
                change: Some(ChangeInfo {
                    id: options.name.clone(),
                    path: change_dir.display().to_string(),
                    metadata_path: change_dir.join(".openspec.yaml").display().to_string(),
                    schema: schema_name.clone(),
                    preset: preset_name,
                }),
                root: Some(root_out),
                status: None,
            })
            .expect("new change serializes")
        );
        return 0;
    }
    let display = relative_display(&cwd, &change_dir);
    println!("Created change '{}' at {display}", options.name);
    println!("Schema: {schema_name}");
    if let Some(preset) = &preset_name {
        println!("Preset: {preset}");
    }
    println!("Next: openspec status --change {}", options.name);
    0
}

fn parse(args: &[String]) -> Result<Options, i32> {
    let mut description = None;
    let mut goal = None;
    let mut schema: Option<String> = None;
    let mut preset: Option<String> = None;
    let mut json = false;
    let mut store = None;
    let mut store_path = None;
    let mut name = None;
    let mut index = 0;
    while index < args.len() {
        match args[index].as_str() {
            "--json" => json = true,
            "--description" => {
                if index + 1 >= args.len() {
                    eprintln!("error: option '--description <text>' argument missing");
                    return Err(1);
                }
                description = Some(args[index + 1].clone());
                index += 1;
            }
            value if value.starts_with("--description=") => {
                description = Some(value["--description=".len()..].to_owned());
            }
            "--goal" => {
                if index + 1 >= args.len() {
                    eprintln!("error: option '--goal <text>' argument missing");
                    return Err(1);
                }
                goal = Some(args[index + 1].clone());
                index += 1;
            }
            value if value.starts_with("--goal=") => {
                goal = Some(value["--goal=".len()..].to_owned());
            }
            "--schema" => {
                if index + 1 >= args.len() {
                    eprintln!("error: option '--schema <name>' argument missing");
                    return Err(1);
                }
                schema = Some(args[index + 1].clone());
                index += 1;
            }
            value if value.starts_with("--schema=") => {
                schema = Some(value["--schema=".len()..].to_owned());
            }
            "--preset" => {
                if index + 1 >= args.len() {
                    eprintln!("error: option '--preset <name>' argument missing");
                    return Err(1);
                }
                preset = Some(args[index + 1].clone());
                index += 1;
            }
            value if value.starts_with("--preset=") => {
                preset = Some(value["--preset=".len()..].to_owned());
            }
            "--store" => {
                if store.is_some() {
                    eprintln!("unsupported compatibility syntax");
                    return Err(2);
                }
                if index + 1 >= args.len() {
                    eprintln!("error: option '--store <id>' argument missing");
                    return Err(1);
                }
                store = Some(args[index + 1].clone());
                index += 1;
            }
            value if value.starts_with("--store=") => {
                store = Some(value["--store=".len()..].to_owned());
            }
            "--store-path" => {
                if store_path.is_some() {
                    eprintln!("unsupported compatibility syntax");
                    return Err(2);
                }
                if index + 1 >= args.len() {
                    eprintln!("error: option '--store-path <path>' argument missing");
                    return Err(1);
                }
                store_path = Some(args[index + 1].clone());
                index += 1;
            }
            value if value.starts_with("--store-path=") => {
                store_path = Some(value["--store-path=".len()..].to_owned());
            }
            "-h" | "--help" => {
                print_help();
                return Err(0);
            }
            value if value.starts_with('-') => {
                eprintln!("error: unknown option '{value}'");
                return Err(1);
            }
            value => {
                if name.is_some() {
                    eprintln!("error: too many arguments");
                    return Err(1);
                }
                name = Some(value.to_owned());
            }
        }
        index += 1;
    }
    let Some(name) = name else {
        eprintln!("error: missing required argument 'name'");
        return Err(1);
    };
    Ok(Options {
        name,
        description,
        goal,
        schema,
        preset,
        json,
        store,
        store_path,
    })
}

fn print_help() {
    println!("Usage: pentapro compat openspec new change [options] <name>");
    println!();
    println!("Create a new change directory");
    println!();
    println!("Options:");
    println!("  --description <text>  Description to add to README.md");
    println!("  --goal <text>         Optional goal metadata to store with the change");
    println!("  --preset <name>       Linked preset to use (default: the first linked preset)");
    println!(
        "  --schema <name>       Workflow schema to use, with no preset (default: spec-driven)"
    );
    println!("  --json                Output as JSON");
    println!("  --store <id>          Store id to use as the OpenSpec root");
    println!("  -h, --help            display help for command");
}

fn validate_name(name: &str) -> Result<(), String> {
    if name.is_empty() {
        return Err("Change name cannot be empty".to_owned());
    }
    if name.chars().any(|character| character.is_ascii_uppercase()) {
        return Err("Change name must be lowercase (use kebab-case)".to_owned());
    }
    if name.contains('_') {
        return Err("Change name cannot contain underscores (use hyphens instead)".to_owned());
    }
    if name.contains(' ') {
        return Err("Change name cannot contain spaces (use hyphens instead)".to_owned());
    }
    if name.contains("--") {
        return Err("Change name cannot contain consecutive hyphens".to_owned());
    }
    if !name.chars().all(|character| {
        character.is_ascii_lowercase() || character.is_ascii_digit() || character == '-'
    }) {
        return Err(
            "Change name can only contain lowercase letters, numbers, and hyphens".to_owned(),
        );
    }
    Ok(())
}

fn create(
    project: &Path,
    dir: &PathBuf,
    options: &Options,
    schema_name: &str,
    preset_name: Option<&str>,
    skip_specs: bool,
) -> Result<(), String> {
    if let Some(parent) = dir.parent()
        && let Err(error) = fs::create_dir_all(parent)
    {
        return Err(format!("cannot create {}: {error}", parent.display()));
    }
    fs::create_dir(dir).map_err(|error| {
        if error.kind() == std::io::ErrorKind::AlreadyExists {
            format!(
                "Change '{}' already exists at {}",
                options.name,
                dir.display()
            )
        } else {
            format!("cannot create {}: {error}", dir.display())
        }
    })?;
    let openspec = project.join("openspec");
    fs::create_dir_all(openspec.join("specs"))
        .map_err(|error| format!("cannot create specs: {error}"))?;
    fs::create_dir_all(openspec.join("changes").join("archive"))
        .map_err(|error| format!("cannot create archive: {error}"))?;
    if !openspec.join("config.yaml").exists() && !openspec.join("config.yml").exists() {
        fs::write(openspec.join("config.yaml"), "schema: spec-driven\n")
            .map_err(|error| format!("cannot write config: {error}"))?;
    }
    let mut metadata = String::new();
    if let Some(preset_name) = preset_name {
        metadata.push_str(&format!(
            "preset: {}\n",
            crate::compat::yaml::quote_scalar(preset_name)
        ));
    } else {
        metadata.push_str(&format!(
            "schema: {}\n",
            crate::compat::yaml::quote_scalar(schema_name)
        ));
    }
    metadata.push_str(&format!("created: {}\n", list_cmd::date_utc()));
    if skip_specs {
        metadata.push_str("skip_specs: true\n");
    }
    if let Some(goal) = &options.goal {
        metadata.push_str(&format!("goal: {goal}\n"));
    }
    fs::write(dir.join(".openspec.yaml"), metadata)
        .map_err(|error| format!("cannot write metadata: {error}"))?;
    if let Some(description) = &options.description
        && !description.is_empty()
    {
        let body = format!("# {}\n\n{}\n", options.name, description.trim());
        fs::write(dir.join("README.md"), body)
            .map_err(|error| format!("cannot write README: {error}"))?;
    }
    Ok(())
}

fn relative_display(cwd: &Path, path: &Path) -> String {
    path.strip_prefix(cwd)
        .map(|relative| format!("{}/", relative.display()))
        .unwrap_or_else(|_| path.display().to_string())
}

fn error(options: &Options, message: &str, fix: Option<&str>) -> i32 {
    if options.json {
        println!(
            "{}",
            serde_json::to_string_pretty(&Output {
                change: None,
                root: None,
                status: Some(vec![Status {
                    severity: "error",
                    code: "change_error",
                    message: message.to_owned(),
                    target: None,
                    fix: fix.map(str::to_owned),
                    recovery: None,
                }]),
            })
            .expect("new change error serializes")
        );
    } else {
        eprintln!("\u{1b}[31m\u{2716}\u{1b}[39m Error: {message}");
        if let Some(fix) = fix {
            eprintln!("{fix}");
        }
    }
    1
}

fn error_preset(options: &Options, error: &PresetError) -> i32 {
    if options.json {
        println!(
            "{}",
            serde_json::to_string_pretty(&Output {
                change: None,
                root: None,
                status: Some(vec![Status {
                    severity: "error",
                    code: error.code,
                    message: error.message.clone(),
                    target: error.target.clone(),
                    fix: error.fix.clone(),
                    recovery: None,
                }]),
            })
            .expect("new change error serializes")
        );
    } else {
        eprintln!("\u{1b}[31m\u{2716}\u{1b}[39m Error: {}", error.message);
        if let Some(fix) = &error.fix {
            eprintln!("Fix: {fix}");
        }
    }
    1
}

fn error_root(options: &Options, error: &root::RootError) -> i32 {
    if options.json {
        println!(
            "{}",
            serde_json::to_string_pretty(&Output {
                change: None,
                root: None,
                status: Some(vec![Status {
                    severity: "error",
                    code: error.code,
                    message: error.message.clone(),
                    target: (!error.target.is_empty()).then(|| error.target.to_owned()),
                    fix: (!error.fix.is_empty()).then(|| error.fix.clone()),
                    recovery: root::recovery_for_code(error.code),
                }]),
            })
            .expect("new change error serializes")
        );
    } else {
        eprintln!("\u{1b}[31m\u{2716}\u{1b}[39m Error: {}", error.message);
        if !error.fix.is_empty() {
            eprintln!("Fix: {}", error.fix);
        }
    }
    1
}
