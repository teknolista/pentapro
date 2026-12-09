//! OpenSpec-compatible `new change` command (I9 S3).

use crate::compat::{list_cmd, root};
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
}

#[derive(Serialize)]
struct Root<'a> {
    path: &'a Path,
    source: &'a str,
    #[serde(skip_serializing_if = "Option::is_none")]
    store_id: Option<&'a str>,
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
}

struct Options {
    name: String,
    description: Option<String>,
    goal: Option<String>,
    schema: String,
    json: bool,
    store: Option<String>,
    store_path: Option<String>,
}

pub fn cli(args: &[String]) -> i32 {
    let options = match parse(args) {
        Ok(options) => options,
        Err(code) => return code,
    };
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
        Err(failure) => return error(&options, &failure.message, None),
    };
    if let Err(message) = validate_name(&options.name) {
        return error(&options, &message, None);
    }
    if !schema_exists(&resolved.path, &options.schema) {
        let available = available_schemas(&resolved.path);
        let message = format!(
            "Schema '{}' not found. Available schemas:\n  {}",
            options.schema,
            available.join("\n  ")
        );
        return error(&options, &message, None);
    }
    if !options.json {
        eprintln!(
            "- Creating change '{}' with schema '{}'...",
            options.name, options.schema
        );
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
    if let Err(message) = create(&change_dir, &options) {
        return error(&options, &message, None);
    }
    if options.json {
        let root_out = Root {
            path: &resolved.path,
            source: resolved.source.as_str(),
            store_id: resolved.store_id.as_deref(),
        };
        println!(
            "{}",
            serde_json::to_string_pretty(&Output {
                change: Some(ChangeInfo {
                    id: options.name.clone(),
                    path: change_dir.display().to_string(),
                    metadata_path: change_dir.join(".openspec.yaml").display().to_string(),
                    schema: options.schema.clone(),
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
    println!("Schema: {}", options.schema);
    println!("Next: openspec status --change {}", options.name);
    0
}

fn parse(args: &[String]) -> Result<Options, i32> {
    let mut description = None;
    let mut goal = None;
    let mut schema = "spec-driven".to_owned();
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
                schema = args[index + 1].clone();
                index += 1;
            }
            value if value.starts_with("--schema=") => {
                schema = value["--schema=".len()..].to_owned();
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
    println!("  --schema <name>       Workflow schema to use (default: spec-driven)");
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

fn schema_exists(project: &Path, name: &str) -> bool {
    if name == "spec-driven" {
        return true;
    }
    project.join("openspec/schemas").join(name).is_dir()
}

fn available_schemas(project: &Path) -> Vec<String> {
    let mut names = vec!["spec-driven".to_owned()];
    if let Ok(reader) = fs::read_dir(project.join("openspec/schemas")) {
        for entry in reader.flatten() {
            if entry.file_type().is_ok_and(|kind| kind.is_dir()) {
                let name = entry.file_name().to_string_lossy().into_owned();
                if !names.contains(&name) {
                    names.push(name);
                }
            }
        }
    }
    names.sort();
    names
}

fn create(dir: &PathBuf, options: &Options) -> Result<(), String> {
    fs::create_dir_all(dir).map_err(|error| format!("cannot create {}: {error}", dir.display()))?;
    let mut metadata = format!(
        "schema: {}\ncreated: {}\n",
        options.schema,
        list_cmd::date_utc()
    );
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
                }]),
            })
            .expect("new change error serializes")
        );
    } else {
        eprintln!("\u{1b}[31m✖\u{1b}[39m Error: {message}");
        if let Some(fix) = fix {
            eprintln!("{fix}");
        }
    }
    1
}
