//! OpenSpec-compatible schema listing, resolution, validation and templates
//! (I9 S5). Built-in `spec-driven` assets are embedded in the repository;
//! absolute asset paths therefore differ from the oracle installation path.

use crate::compat::{diagnostic::StatusEntry, presets, root, view};
use serde::{Serialize, Serializer, ser::SerializeMap};
use std::{
    fs,
    path::{Path, PathBuf},
};

const NOTE: &str = "Note: Schema commands are experimental and may change.";

fn builtin_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("src/compat/schema/assets")
}

#[derive(Serialize)]
struct SchemaEntry {
    name: String,
    description: String,
    artifacts: Vec<String>,
    source: &'static str,
}

#[derive(Serialize)]
struct SchemasFailure<'a> {
    schemas: Vec<serde_json::Value>,
    root: root::RootJson<'a>,
    status: Vec<StatusEntry>,
}

#[derive(Serialize)]
struct SchemasRootFailure {
    schemas: Vec<serde_json::Value>,
    root: Option<()>,
    status: Vec<StatusEntry>,
}

#[derive(Serialize)]
struct TemplateEntry {
    path: String,
    source: &'static str,
}

struct TemplateMap(Vec<(String, TemplateEntry)>);

impl Serialize for TemplateMap {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let mut map = serializer.serialize_map(Some(self.0.len()))?;
        for (key, value) in &self.0 {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}

#[derive(Serialize)]
struct ValidateOutput {
    name: String,
    path: String,
    valid: bool,
    issues: Vec<serde_json::Value>,
}

#[derive(Serialize)]
struct WhichEntry {
    name: String,
    source: &'static str,
    path: String,
    shadows: Vec<WhichEntry>,
}

pub fn cli_schemas(args: &[String]) -> i32 {
    let mut json = false;
    let mut store: Option<String> = None;
    let mut store_path: Option<String> = None;
    let mut index = 0;
    while index < args.len() {
        match args[index].as_str() {
            "--json" => json = true,
            "--store" => {
                if index + 1 >= args.len() {
                    eprintln!("error: option '--store <id>' argument missing");
                    return 1;
                }
                store = Some(args[index + 1].clone());
                index += 1;
            }
            value if value.starts_with("--store=") => {
                store = Some(value["--store=".len()..].to_owned());
            }
            "--store-path" => {
                if index + 1 >= args.len() {
                    eprintln!("error: option '--store-path <path>' argument missing");
                    return 1;
                }
                store_path = Some(args[index + 1].clone());
                index += 1;
            }
            value if value.starts_with("--store-path=") => {
                store_path = Some(value["--store-path=".len()..].to_owned());
            }
            "-h" | "--help" => {
                println!("Usage: pentapro compat openspec schemas [--json] [--store <id>]");
                return 0;
            }
            other => {
                eprintln!("error: unexpected argument '{other}'");
                return 1;
            }
        }
        index += 1;
    }
    crate::compat::telemetry::begin_action("schemas", json);
    let cwd = match std::env::current_dir() {
        Ok(cwd) => cwd,
        Err(_) => return 2,
    };
    let context = root::Context::host();
    let selector = root::Selector { store, store_path };
    let resolved = match root::resolve(&selector, &cwd, true, &context) {
        Ok(resolved) => resolved,
        Err(error) => {
            if json {
                println!(
                    "{}",
                    serde_json::to_string_pretty(&SchemasRootFailure {
                        schemas: Vec::new(),
                        root: None,
                        status: vec![root::root_error_entry(&error)],
                    })
                    .unwrap()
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
    root::emit_banner(&resolved, json);
    if let Err(error) = presets::prepare_for_root(&resolved, &cwd, json) {
        if json {
            println!(
                "{}",
                serde_json::to_string_pretty(&SchemasFailure {
                    schemas: Vec::new(),
                    root: root::RootJson::of(&resolved),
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
    let project = resolved.path;
    let mut entries = Vec::new();
    for name in project_schema_names(&project) {
        if let Ok(schema) = view::resolve_schema(&name, &project) {
            entries.push(SchemaEntry {
                name,
                description: schema.description,
                artifacts: schema.artifacts.iter().map(|a| a.id.clone()).collect(),
                source: "project",
            });
        }
    }
    for name in package_schema_names() {
        if let Ok(schema) = view::resolve_schema(&name, &project) {
            entries.push(SchemaEntry {
                name,
                description: schema.description,
                artifacts: schema.artifacts.iter().map(|a| a.id.clone()).collect(),
                source: "package",
            });
        }
    }
    if json {
        println!(
            "{}",
            serde_json::to_string_pretty(&entries).expect("schemas serialize")
        );
    } else {
        println!("Available schemas:");
        for entry in &entries {
            println!();
            println!("  {}", entry.name);
            println!("    {}", entry.description);
            println!("    Artifacts: {}", entry.artifacts.join(" → "));
        }
        println!();
    }
    0
}

pub fn cli_schema(args: &[String]) -> i32 {
    let Some(sub) = args.first().map(String::as_str) else {
        eprintln!("{NOTE}");
        eprintln!("error: missing subcommand");
        return 1;
    };
    match sub {
        "which" => which(&args[1..]),
        "validate" => validate(&args[1..]),
        "fork" => fork(&args[1..]),
        "init" => init(&args[1..]),
        other => {
            eprintln!("{NOTE}");
            eprintln!("error: unknown command '{other}'");
            1
        }
    }
}

fn which(args: &[String]) -> i32 {
    let mut all = false;
    let mut name = None;
    let mut json = false;
    for argument in args {
        match argument.as_str() {
            "--all" => all = true,
            "--json" => json = true,
            "-h" | "--help" => {
                eprintln!("{NOTE}");
                println!("Usage: pentapro compat openspec schema which [name] [--all]");
                return 0;
            }
            other if other.starts_with('-') => {
                eprintln!("{NOTE}");
                eprintln!("error: unknown option '{other}'");
                return 1;
            }
            other => name = Some(other.to_owned()),
        }
    }
    crate::compat::telemetry::begin_action("schema:which", json);
    eprintln!("{NOTE}");
    let project = match project_root(json) {
        Ok(project) => project,
        Err(code) => return code,
    };
    if all {
        let project_schemas = project_schema_names(&project);
        let package = package_schema_names();
        if json {
            let mut entries = Vec::new();
            for name in &project_schemas {
                entries.push(WhichEntry {
                    name: name.clone(),
                    source: "project",
                    path: project
                        .join("openspec/schemas")
                        .join(name)
                        .display()
                        .to_string(),
                    shadows: package_shadow(name),
                });
            }
            for name in &package {
                entries.push(WhichEntry {
                    name: name.clone(),
                    source: "package",
                    path: builtin_root().join(name).display().to_string(),
                    shadows: Vec::new(),
                });
            }
            println!("{}", serde_json::to_string_pretty(&entries).unwrap());
            return 0;
        }
        if !project_schemas.is_empty() {
            println!();
            println!("Project schemas:");
            for name in &project_schemas {
                println!("  {name}");
            }
        }
        println!();
        println!("Package schemas:");
        for name in &package {
            println!("  {name}");
        }
        return 0;
    }
    let Some(name) = name else {
        eprintln!("Error: Schema name is required (or use --all to list all schemas)");
        return 1;
    };
    let (source, path) = resolve_origin(&project, &name);
    let Some(path) = path else {
        eprintln!("Error: Schema '{name}' not found");
        eprintln!(
            "Available schemas: {}",
            available_names(&project).join(", ")
        );
        return 1;
    };
    if json {
        println!(
            "{}",
            serde_json::to_string_pretty(&WhichEntry {
                name: name.clone(),
                source,
                path: path.display().to_string(),
                shadows: if source == "project" {
                    package_shadow(&name)
                } else {
                    Vec::new()
                },
            })
            .unwrap()
        );
    } else {
        println!("Schema: {name}");
        println!("Source: {source}");
        println!("Path: {}", path.display());
    }
    0
}

fn validate(args: &[String]) -> i32 {
    let mut json = false;
    let mut name = None;
    for argument in args {
        match argument.as_str() {
            "--json" => json = true,
            "-h" | "--help" => {
                eprintln!("{NOTE}");
                println!("Usage: pentapro compat openspec schema validate [name] [--json]");
                return 0;
            }
            other if other.starts_with('-') => {
                eprintln!("{NOTE}");
                eprintln!("error: unknown option '{other}'");
                return 1;
            }
            other => name = Some(other.to_owned()),
        }
    }
    crate::compat::telemetry::begin_action("schema:validate", json);
    eprintln!("{NOTE}");
    let project = match project_root(json) {
        Ok(project) => project,
        Err(code) => return code,
    };
    let Some(name) = name else {
        eprintln!("Error: Schema name is required");
        return 1;
    };
    let (_source, path) = resolve_origin(&project, &name);
    let Some(path) = path else {
        eprintln!("Error: Schema '{name}' not found");
        eprintln!(
            "Available schemas: {}",
            available_names(&project).join(", ")
        );
        return 1;
    };
    let schema = match view::resolve_schema(&name, &project) {
        Ok(schema) => schema,
        Err(message) => {
            if json {
                println!(
                    "{}",
                    serde_json::to_string_pretty(&serde_json::json!({
                        "name": name,
                        "path": path.display().to_string(),
                        "valid": false,
                        "issues": [{"message": message}]
                    }))
                    .unwrap()
                );
            } else {
                eprintln!("✗ Schema '{name}' is invalid: {message}");
            }
            return 1;
        }
    };
    let mut issues = Vec::new();
    for artifact in &schema.artifacts {
        if artifact.template.is_empty() {
            continue;
        }
        let template = path.join("templates").join(&artifact.template);
        if !template.is_file() {
            issues.push(serde_json::json!({
                "artifact": artifact.id,
                "message": format!("Missing template: {}", template.display())
            }));
        }
    }
    let valid = issues.is_empty();
    if json {
        println!(
            "{}",
            serde_json::to_string_pretty(&ValidateOutput {
                name: name.clone(),
                path: path.display().to_string(),
                valid,
                issues,
            })
            .unwrap()
        );
    } else if valid {
        println!("✓ Schema '{name}' is valid");
    } else {
        eprintln!("✗ Schema '{name}' is invalid");
    }
    if valid { 0 } else { 1 }
}

pub fn cli_templates(args: &[String]) -> i32 {
    let mut json = false;
    let mut schema = "spec-driven".to_owned();
    let mut index = 0;
    while index < args.len() {
        match args[index].as_str() {
            "--json" => json = true,
            "--schema" => {
                if index + 1 >= args.len() {
                    eprintln!("error: option '--schema <name>' argument missing");
                    return 1;
                }
                schema = args[index + 1].clone();
                index += 1;
            }
            value if value.starts_with("--schema=") => {
                schema = value["--schema=".len()..].to_owned();
            }
            "-h" | "--help" => {
                println!("Usage: pentapro compat openspec templates [--schema <name>] [--json]");
                return 0;
            }
            other => {
                eprintln!("error: unexpected argument '{other}'");
                return 1;
            }
        }
        index += 1;
    }
    crate::compat::telemetry::begin_action("templates", json);
    let project = match project_root(json) {
        Ok(project) => project,
        Err(code) => return code,
    };
    let (source, path) = resolve_origin(&project, &schema);
    let Some(path) = path else {
        eprintln!("Error: Schema '{schema}' not found");
        return 1;
    };
    let parsed = match view::resolve_schema(&schema, &project) {
        Ok(parsed) => parsed,
        Err(message) => {
            eprintln!("Error: {message}");
            return 1;
        }
    };
    if json {
        let entries: Vec<(String, TemplateEntry)> = parsed
            .artifacts
            .iter()
            .map(|artifact| {
                (
                    artifact.id.clone(),
                    TemplateEntry {
                        path: path
                            .join("templates")
                            .join(&artifact.template)
                            .display()
                            .to_string(),
                        source,
                    },
                )
            })
            .collect();
        println!(
            "{}",
            serde_json::to_string_pretty(&TemplateMap(entries)).unwrap()
        );
    } else {
        eprintln!("- Loading templates...");
        println!("Schema: {schema}");
        println!("Source: {source}");
        println!();
        for artifact in &parsed.artifacts {
            println!("{}:", artifact.id);
            println!(
                "  {}",
                path.join("templates").join(&artifact.template).display()
            );
        }
    }
    0
}

fn fork(args: &[String]) -> i32 {
    let mut json = false;
    let mut force = false;
    let mut positional = Vec::new();
    for argument in args {
        match argument.as_str() {
            "--json" => json = true,
            "--force" => force = true,
            "-h" | "--help" => {
                eprintln!("{NOTE}");
                println!(
                    "Usage: pentapro compat openspec schema fork <source> [name] [--force] [--json]"
                );
                return 0;
            }
            other if other.starts_with('-') => {
                eprintln!("{NOTE}");
                eprintln!("error: unknown option '{other}'");
                return 1;
            }
            other => positional.push(other.to_owned()),
        }
    }
    let Some(source) = positional.first().cloned() else {
        eprintln!("{NOTE}");
        eprintln!("Error: Source schema name is required");
        return 1;
    };
    let destination = positional
        .get(1)
        .cloned()
        .unwrap_or_else(|| format!("{source}-custom"));
    if !valid_schema_name(&destination) {
        eprintln!("{NOTE}");
        eprintln!("Error: Invalid schema name '{destination}'");
        eprintln!("Schema names must be kebab-case (e.g., my-workflow)");
        return 1;
    }
    crate::compat::telemetry::begin_action("schema:fork", json);
    eprintln!("{NOTE}");
    let project = match project_root(json) {
        Ok(project) => project,
        Err(code) => return code,
    };
    let (location, source_dir) = resolve_origin(&project, &source);
    let Some(source_dir) = source_dir else {
        eprintln!("Error: Schema '{source}' not found");
        return 1;
    };
    let schemas_dir = project.join("openspec/schemas");
    let destination_dir = schemas_dir.join(&destination);
    if destination_dir.exists() && !force {
        if json {
            println!(
                "{}",
                serde_json::to_string_pretty(&serde_json::json!({
                    "forked": false,
                    "error": format!("Schema '{destination}' already exists at {}", destination_dir.display()),
                    "suggestion": "Use --force to overwrite"
                }))
                .unwrap()
            );
        } else {
            eprintln!(
                "Error: Schema '{destination}' already exists at {}",
                destination_dir.display()
            );
            eprintln!("Use --force to overwrite");
        }
        return 1;
    }
    if !json {
        eprintln!("- Forking '{source}' to '{destination}'...");
    }
    if let Err(message) = copy_schema_dir(&source_dir, &destination_dir) {
        eprintln!("\u{1b}[31m✖\u{1b}[39m Fork failed: {message}");
        return 1;
    }
    if let Err(message) = rewrite_forked_schema(&destination_dir, &destination) {
        eprintln!("\u{1b}[31m✖\u{1b}[39m Fork failed: {message}");
        return 1;
    }
    if !json {
        eprintln!("\u{1b}[32m✔\u{1b}[39m Forked '{source}' to '{destination}'");
    }
    if json {
        #[derive(Serialize)]
        struct ForkOutput<'a> {
            forked: bool,
            source: &'a str,
            #[serde(rename = "sourcePath")]
            source_path: String,
            #[serde(rename = "sourceLocation")]
            source_location: &'a str,
            destination: &'a str,
            #[serde(rename = "destinationPath")]
            destination_path: String,
        }
        println!(
            "{}",
            serde_json::to_string_pretty(&ForkOutput {
                forked: true,
                source: &source,
                source_path: source_dir.display().to_string(),
                source_location: location,
                destination: &destination,
                destination_path: destination_dir.display().to_string(),
            })
            .unwrap()
        );
    } else {
        println!();
        println!("Source: {} ({location})", source_dir.display());
        println!("Destination: {}", destination_dir.display());
        println!();
        println!("You can now customize the schema at:");
        println!("  {}/schema.yaml", destination_dir.display());
    }
    0
}

fn init(args: &[String]) -> i32 {
    let mut json = false;
    let mut force = false;
    let mut set_default = false;
    let mut description: Option<String> = None;
    let mut artifacts: Option<String> = None;
    let mut name: Option<String> = None;
    let mut index = 0;
    while index < args.len() {
        match args[index].as_str() {
            "--json" => json = true,
            "--force" => force = true,
            "--default" => set_default = true,
            "--no-default" => set_default = false,
            "--description" => {
                if index + 1 >= args.len() {
                    eprintln!("{NOTE}");
                    eprintln!("error: option '--description <text>' argument missing");
                    return 1;
                }
                description = Some(args[index + 1].clone());
                index += 1;
            }
            value if value.starts_with("--description=") => {
                description = Some(value["--description=".len()..].to_owned());
            }
            "--artifacts" => {
                if index + 1 >= args.len() {
                    eprintln!("{NOTE}");
                    eprintln!("error: option '--artifacts <list>' argument missing");
                    return 1;
                }
                artifacts = Some(args[index + 1].clone());
                index += 1;
            }
            value if value.starts_with("--artifacts=") => {
                artifacts = Some(value["--artifacts=".len()..].to_owned());
            }
            "-h" | "--help" => {
                eprintln!("{NOTE}");
                println!("Usage: pentapro compat openspec schema init <name> [options]");
                return 0;
            }
            other if other.starts_with('-') => {
                eprintln!("{NOTE}");
                eprintln!("error: unknown option '{other}'");
                return 1;
            }
            other => {
                if name.is_some() {
                    eprintln!("{NOTE}");
                    eprintln!("error: too many arguments");
                    return 1;
                }
                name = Some(other.to_owned());
            }
        }
        index += 1;
    }
    let Some(name) = name else {
        eprintln!("{NOTE}");
        eprintln!("Error: Schema name is required");
        return 1;
    };
    if !valid_schema_name(&name) {
        eprintln!("{NOTE}");
        eprintln!("Error: Invalid schema name '{name}'");
        eprintln!("Schema names must be kebab-case (e.g., my-workflow)");
        return 1;
    }
    crate::compat::telemetry::begin_action("schema:init", json);
    eprintln!("{NOTE}");
    let project = match project_root(json) {
        Ok(project) => project,
        Err(code) => return code,
    };
    let schema_dir = project.join("openspec/schemas").join(&name);
    if schema_dir.exists() && !force {
        eprintln!(
            "Error: Schema '{name}' already exists at {}",
            schema_dir.display()
        );
        eprintln!("Use --force to overwrite or \"openspec schema fork\" to copy");
        return 1;
    }
    let selected: Vec<&ArtifactDefault> = match &artifacts {
        Some(list) => {
            let mut selected = Vec::new();
            for id in list.split(',').map(str::trim) {
                match DEFAULTS.iter().find(|default| default.id == id) {
                    Some(default) => selected.push(default),
                    None => {
                        eprintln!("Error: Unknown artifact '{id}'");
                        eprintln!(
                            "Valid artifacts: {}",
                            DEFAULTS.iter().map(|d| d.id).collect::<Vec<_>>().join(", ")
                        );
                        return 1;
                    }
                }
            }
            if selected.is_empty() {
                eprintln!("Error: At least one artifact must be selected");
                return 1;
            }
            selected
        }
        None => DEFAULTS.iter().collect(),
    };
    let description = description.unwrap_or_else(|| format!("Custom workflow schema for {name}"));
    if !json {
        eprintln!("- Creating schema '{name}'...");
    }
    if let Err(message) = create_schema(
        &project,
        &schema_dir,
        &name,
        &description,
        &selected,
        set_default,
    ) {
        eprintln!("\u{1b}[31m✖\u{1b}[39m Creation failed: {message}");
        return 1;
    }
    if !json {
        eprintln!("\u{1b}[32m✔\u{1b}[39m Created schema '{name}'");
    }
    let ids: Vec<&str> = selected.iter().map(|default| default.id).collect();
    if json {
        #[derive(Serialize)]
        struct InitOutput<'a> {
            created: bool,
            path: String,
            schema: &'a str,
            artifacts: Vec<&'a str>,
            #[serde(rename = "setAsDefault")]
            set_as_default: bool,
        }
        println!(
            "{}",
            serde_json::to_string_pretty(&InitOutput {
                created: true,
                path: schema_dir.display().to_string(),
                schema: &name,
                artifacts: ids.clone(),
                set_as_default: set_default,
            })
            .unwrap()
        );
    } else {
        println!();
        println!("Schema created at: {}", schema_dir.display());
        println!();
        println!("Artifacts: {}", ids.join(", "));
        if set_default {
            println!();
            println!("Set as project default schema.");
        }
        println!();
        println!("Next steps:");
        println!(
            "  1. Edit {}/schema.yaml to customize artifacts",
            schema_dir.display()
        );
        println!("  2. Modify templates in the schema directory");
        println!("  3. Use with: openspec new --schema {name}");
    }
    0
}

struct ArtifactDefault {
    id: &'static str,
    description: &'static str,
    generates: &'static str,
    template: &'static str,
}

const DEFAULTS: [ArtifactDefault; 4] = [
    ArtifactDefault {
        id: "proposal",
        description: "High-level description of the change, its motivation, and scope",
        generates: "proposal.md",
        template: "proposal.md",
    },
    ArtifactDefault {
        id: "specs",
        description: "Detailed specifications with requirements and scenarios",
        generates: "specs/**/*.md",
        template: "specs/spec.md",
    },
    ArtifactDefault {
        id: "design",
        description: "Technical design decisions and implementation approach",
        generates: "design.md",
        template: "design.md",
    },
    ArtifactDefault {
        id: "tasks",
        description: "Implementation checklist with trackable tasks",
        generates: "tasks.md",
        template: "tasks.md",
    },
];

fn create_schema(
    project: &Path,
    schema_dir: &Path,
    name: &str,
    description: &str,
    selected: &[&ArtifactDefault],
    set_default: bool,
) -> Result<(), String> {
    let schemas_dir = project.join("openspec/schemas");
    fs::create_dir_all(&schemas_dir).map_err(|error| error.to_string())?;
    let staging = schemas_dir.join(format!(".init-staging-{}", std::process::id()));
    let _ = fs::remove_dir_all(&staging);
    fs::create_dir_all(&staging).map_err(|error| error.to_string())?;
    let ids: Vec<&str> = selected.iter().map(|default| default.id).collect();
    let mut yaml = format!("name: {name}\nversion: 1\ndescription: {description}\nartifacts:\n");
    for default in selected {
        let requires = match default.id {
            "specs" if ids.contains(&"proposal") => "\n      - proposal",
            "design" if ids.contains(&"specs") => "\n      - specs",
            "tasks" if ids.contains(&"design") => "\n      - design",
            "tasks" if ids.contains(&"specs") => "\n      - specs",
            _ => "",
        };
        if requires.is_empty() {
            yaml.push_str(&format!(
                "  - id: {}\n    generates: {}\n    description: {}\n    template: {}\n    requires: []\n",
                default.id, default.generates, default.description, default.template
            ));
        } else {
            yaml.push_str(&format!(
                "  - id: {}\n    generates: {}\n    description: {}\n    template: {}\n    requires:{}\n",
                default.id, default.generates, default.description, default.template, requires
            ));
        }
    }
    if ids.contains(&"tasks") {
        yaml.push_str("apply:\n  requires:\n    - tasks\n  tracks: tasks.md\n");
    }
    fs::write(staging.join("schema.yaml"), yaml).map_err(|error| error.to_string())?;
    let asset_templates = builtin_root().join("init-default/templates");
    for default in selected {
        let target = staging.join("templates").join(default.template);
        if let Some(parent) = target.parent() {
            fs::create_dir_all(parent).map_err(|error| error.to_string())?;
        }
        fs::copy(asset_templates.join(default.template), &target)
            .map_err(|error| format!("cannot copy template {}: {error}", default.template))?;
    }
    if schema_dir.exists() {
        fs::remove_dir_all(schema_dir).map_err(|error| error.to_string())?;
    }
    fs::rename(&staging, schema_dir).map_err(|error| error.to_string())?;
    if set_default {
        set_project_schema(project, name)?;
    }
    Ok(())
}

fn set_project_schema(project: &Path, name: &str) -> Result<(), String> {
    let config = project.join("openspec/config.yaml");
    let content = fs::read_to_string(&config).unwrap_or_default();
    let mut lines: Vec<String> = content.lines().map(str::to_owned).collect();
    if let Some(line) = lines
        .iter_mut()
        .find(|line| line.trim_start().starts_with("schema:"))
    {
        *line = format!("schema: {name}");
    } else {
        lines.insert(0, format!("schema: {name}"));
    }
    fs::write(&config, lines.join("\n") + "\n").map_err(|error| error.to_string())
}

fn rewrite_forked_schema(directory: &Path, name: &str) -> Result<(), String> {
    let path = directory.join("schema.yaml");
    let content = fs::read_to_string(&path).map_err(|error| error.to_string())?;
    let mut lines = Vec::new();
    for line in content.lines() {
        if line.starts_with("name:")
            && !lines
                .iter()
                .any(|existing: &String| existing.starts_with("name:"))
        {
            lines.push(format!("name: {name}"));
        } else if line.trim_start().starts_with("requires: [") && line.trim_end().ends_with(']') {
            let inner = line
                .trim()
                .strip_prefix("requires: [")
                .and_then(|value| value.strip_suffix(']'))
                .unwrap_or("")
                .trim();
            let spread: Vec<&str> = inner
                .split(',')
                .map(str::trim)
                .filter(|part| !part.is_empty())
                .collect();
            if spread.is_empty() {
                lines.push(line.to_owned());
            } else {
                lines.push(format!("  requires: [ {} ]", spread.join(", ")));
            }
        } else {
            lines.push(line.to_owned());
        }
    }
    fs::write(&path, lines.join("\n") + "\n").map_err(|error| error.to_string())
}

fn copy_schema_dir(source: &Path, destination: &Path) -> Result<(), String> {
    let schemas = destination
        .parent()
        .ok_or_else(|| "invalid destination".to_owned())?;
    fs::create_dir_all(schemas).map_err(|error| error.to_string())?;
    let staging = schemas.join(format!(".fork-staging-{}", std::process::id()));
    let _ = fs::remove_dir_all(&staging);
    fs::create_dir_all(&staging).map_err(|error| error.to_string())?;
    copy_tree(source, &staging)?;
    if destination.exists() {
        fs::remove_dir_all(destination).map_err(|error| error.to_string())?;
    }
    fs::rename(&staging, destination).map_err(|error| error.to_string())
}

fn copy_tree(source: &Path, destination: &Path) -> Result<(), String> {
    for entry in fs::read_dir(source).map_err(|error| error.to_string())? {
        let entry = entry.map_err(|error| error.to_string())?;
        let target = destination.join(entry.file_name());
        if entry
            .file_type()
            .map_err(|error| error.to_string())?
            .is_dir()
        {
            fs::create_dir_all(&target).map_err(|error| error.to_string())?;
            copy_tree(&entry.path(), &target)?;
        } else {
            fs::copy(entry.path(), &target).map_err(|error| error.to_string())?;
        }
    }
    Ok(())
}

fn valid_schema_name(name: &str) -> bool {
    !name.is_empty()
        && name.chars().all(|character| {
            character.is_ascii_lowercase() || character.is_ascii_digit() || character == '-'
        })
        && !name.starts_with('-')
        && !name.ends_with('-')
        && !name.contains("--")
}

fn project_root(json: bool) -> Result<PathBuf, i32> {
    let cwd = match std::env::current_dir() {
        Ok(cwd) => cwd,
        Err(_) => return Err(2),
    };
    let context = root::Context::host();
    let selector = root::Selector {
        store: None,
        store_path: None,
    };
    match root::resolve(&selector, &cwd, true, &context) {
        Ok(resolved) => {
            root::emit_banner(&resolved, json);
            if let Err(error) = presets::prepare_for_root(&resolved, &cwd, json) {
                eprintln!("Error: {}", error.message);
                if let Some(fix) = &error.fix {
                    eprintln!("Fix: {fix}");
                }
                return Err(1);
            }
            Ok(resolved.path)
        }
        Err(error) => {
            eprintln!("Error: {}", error.message);
            Err(1)
        }
    }
}

fn project_schema_names(project: &Path) -> Vec<String> {
    let mut names = Vec::new();
    if let Ok(reader) = fs::read_dir(project.join("openspec/schemas")) {
        for entry in reader.flatten() {
            if entry.file_type().is_ok_and(|kind| kind.is_dir()) {
                let name = entry.file_name().to_string_lossy().into_owned();
                if !name.starts_with('.') {
                    names.push(name);
                }
            }
        }
    }
    names.sort();
    names
}

fn package_schema_names() -> Vec<String> {
    let mut names = Vec::new();
    if let Ok(reader) = fs::read_dir(builtin_root()) {
        for entry in reader.flatten() {
            if entry.file_type().is_ok_and(|kind| kind.is_dir()) {
                names.push(entry.file_name().to_string_lossy().into_owned());
            }
        }
    }
    names.sort();
    names
}

fn available_names(project: &Path) -> Vec<String> {
    let mut names = project_schema_names(project);
    for name in package_schema_names() {
        if !names.contains(&name) {
            names.push(name);
        }
    }
    names
}

fn package_shadow(name: &str) -> Vec<WhichEntry> {
    let path = builtin_root().join(name);
    if path.is_dir() {
        vec![WhichEntry {
            name: name.to_owned(),
            source: "package",
            path: path.display().to_string(),
            shadows: Vec::new(),
        }]
    } else {
        Vec::new()
    }
}

fn resolve_origin(project: &Path, name: &str) -> (&'static str, Option<PathBuf>) {
    let project_path = project.join("openspec/schemas").join(name);
    if project_path.is_dir() {
        return ("project", Some(project_path));
    }
    let package_path = builtin_root().join(name);
    if package_path.is_dir() {
        return ("package", Some(package_path));
    }
    ("package", None)
}
