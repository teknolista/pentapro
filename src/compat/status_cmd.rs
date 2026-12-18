//! OpenSpec-compatible `status` command (I9 S5).

use crate::compat::{
    diagnostic::{StatusEntry, StatusPayload},
    presets, project_config, root,
    view::{self, ChangeLoadError},
};
use serde::{Serialize, Serializer, ser::SerializeMap};
use std::{
    fs,
    path::{Path, PathBuf},
};

#[derive(Serialize)]
struct PlanningHome<'a> {
    kind: &'a str,
    root: &'a Path,
    #[serde(rename = "changesDir")]
    changes_dir: PathBuf,
    #[serde(rename = "defaultSchema")]
    default_schema: String,
}

#[derive(Serialize)]
struct ArtifactPath {
    #[serde(rename = "outputPath")]
    output_path: String,
    #[serde(rename = "resolvedOutputPath")]
    resolved_output_path: String,
    #[serde(rename = "existingOutputPaths")]
    existing_output_paths: Vec<String>,
}

struct ArtifactPaths(Vec<(String, ArtifactPath)>);

impl Serialize for ArtifactPaths {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let mut map = serializer.serialize_map(Some(self.0.len()))?;
        for (key, value) in &self.0 {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}

#[derive(Serialize)]
struct ActionContext<'a> {
    mode: &'a str,
    #[serde(rename = "sourceOfTruth")]
    source_of_truth: &'a str,
    #[serde(rename = "planningArtifacts")]
    planning_artifacts: Vec<String>,
    #[serde(rename = "linkedContext")]
    linked_context: Vec<String>,
    #[serde(rename = "allowedEditRoots")]
    allowed_edit_roots: Vec<String>,
    #[serde(rename = "requiresAffectedAreaSelection")]
    requires_affected_area_selection: bool,
    constraints: Vec<&'a str>,
}

#[derive(Serialize)]
struct ArtifactStatus {
    id: String,
    #[serde(rename = "outputPath")]
    output_path: String,
    status: &'static str,
    requires: Vec<String>,
    #[serde(rename = "missingDeps", skip_serializing_if = "Option::is_none")]
    missing_deps: Option<Vec<String>>,
}

#[derive(Serialize)]
struct RootOut<'a> {
    path: &'a Path,
    source: &'a str,
    #[serde(skip_serializing_if = "Option::is_none")]
    store_id: Option<&'a str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    binding: Option<&'a Path>,
}

#[derive(Serialize)]
struct Status<'a> {
    #[serde(rename = "changeName")]
    change_name: &'a str,
    #[serde(rename = "schemaName")]
    schema_name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    preset: Option<String>,
    #[serde(rename = "planningHome")]
    planning_home: PlanningHome<'a>,
    #[serde(rename = "changeRoot")]
    change_root: String,
    #[serde(rename = "artifactPaths")]
    artifact_paths: ArtifactPaths,
    #[serde(rename = "isPlanningComplete")]
    is_planning_complete: bool,
    #[serde(rename = "isComplete")]
    is_complete: bool,
    #[serde(rename = "applyRequires")]
    apply_requires: Vec<String>,
    #[serde(rename = "nextSteps")]
    next_steps: Vec<String>,
    #[serde(rename = "actionContext")]
    action_context: ActionContext<'a>,
    artifacts: Vec<ArtifactStatus>,
    #[serde(skip_serializing_if = "Option::is_none")]
    root: Option<RootOut<'a>>,
}

#[derive(Serialize)]
struct BatchFailureEntry {
    #[serde(rename = "changeName")]
    change_name: String,
    status: Vec<StatusEntry>,
}

#[derive(Serialize)]
#[serde(untagged)]
enum BatchEntry<'a> {
    Success(Box<Status<'a>>),
    Failure(BatchFailureEntry),
}

#[derive(Serialize)]
struct AllStatus<'a> {
    changes: Vec<BatchEntry<'a>>,
    root: RootOut<'a>,
}

#[derive(Serialize)]
struct NoChangesStatus<'a> {
    changes: Vec<serde_json::Value>,
    message: &'static str,
    root: RootOut<'a>,
}

#[derive(Serialize)]
struct PresetAllFailure<'a> {
    changes: Vec<serde_json::Value>,
    root: root::RootJson<'a>,
    status: Vec<StatusEntry>,
}

#[derive(Serialize)]
struct RootAllFailure {
    changes: Vec<serde_json::Value>,
    root: Option<()>,
    status: Vec<StatusEntry>,
}

#[derive(Serialize)]
struct StatusOnlyFailure {
    status: Vec<StatusEntry>,
}

struct Options {
    change: Option<String>,
    all: bool,
    schema: Option<String>,
    json: bool,
    store: Option<String>,
    store_path: Option<String>,
}

pub fn cli(args: &[String]) -> i32 {
    let options = match parse(args) {
        Ok(options) => options,
        Err(code) => return code,
    };
    crate::compat::telemetry::begin_action("status", options.json);
    if !options.json {
        eprintln!("- Loading change status...");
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
        Err(error) => return root_failure(&options, &error),
    };
    root::emit_banner(&resolved, options.json);
    if let Err(error) = presets::prepare_for_root(&resolved, &cwd, options.json) {
        return preset_failure(&options, &resolved, &error);
    }
    let available = available_changes(&resolved.path);
    if options.change.is_none() && available.is_empty() {
        if options.json {
            println!(
                "{}",
                serde_json::to_string_pretty(&NoChangesStatus {
                    changes: Vec::new(),
                    message: "No active changes.",
                    root: RootOut {
                        path: &resolved.path,
                        source: resolved.source.as_str(),
                        store_id: resolved.store_id.as_deref(),
                        binding: resolved.binding.as_deref(),
                    },
                })
                .expect("status serializes")
            );
        } else {
            println!(
                "No active changes. Create one with: {}",
                project_config::with_store_flag(&resolved, "openspec new change <name>")
            );
        }
        return 0;
    }
    if options.all {
        let mut entries: Vec<BatchEntry> = Vec::new();
        let mut failed = false;
        let mut printed = false;
        for name in &available {
            match status_for(&resolved, name, &options, false) {
                Ok(status) => {
                    if options.json {
                        entries.push(BatchEntry::Success(Box::new(status)));
                    } else {
                        if printed {
                            println!();
                        }
                        printed = true;
                        print_status(&status);
                    }
                }
                Err(error) => {
                    failed = true;
                    if options.json {
                        entries.push(BatchEntry::Failure(BatchFailureEntry {
                            change_name: name.clone(),
                            status: vec![error.status_value()],
                        }));
                    } else {
                        if printed {
                            println!();
                        }
                        printed = true;
                        println!("\u{2717} {name}: {}", error.message);
                    }
                }
            }
        }
        if options.json {
            println!(
                "{}",
                serde_json::to_string_pretty(&AllStatus {
                    changes: entries,
                    root: RootOut {
                        path: &resolved.path,
                        source: resolved.source.as_str(),
                        store_id: resolved.store_id.as_deref(),
                        binding: resolved.binding.as_deref(),
                    },
                })
                .expect("status serializes")
            );
        }
        return if failed { 1 } else { 0 };
    }
    let Some(name) = options.change.as_deref() else {
        let message = format!(
            "Missing required option --change (or --all for every active change). Available changes:\n  {}",
            available.join("\n  ")
        );
        if options.json {
            println!(
                "{}",
                serde_json::to_string_pretty(&StatusPayload {
                    status: vec![StatusEntry::error(
                        "change_error",
                        message,
                        None,
                        None,
                        None,
                    )],
                })
                .unwrap()
            );
        } else {
            eprintln!(
                "\u{1b}[31m\u{2716}\u{1b}[39m Error: Missing required option --change (or --all for every active change). Available changes:"
            );
            for item in &available {
                eprintln!("  {item}");
            }
        }
        return 1;
    };
    if !available.iter().any(|item| item == name) {
        let message = format!(
            "Change '{name}' not found. Available changes:\n  {}",
            available.join("\n  ")
        );
        if options.json {
            println!(
                "{}",
                serde_json::to_string_pretty(&StatusPayload {
                    status: vec![StatusEntry::error(
                        "change_error",
                        message,
                        None,
                        None,
                        None,
                    )],
                })
                .unwrap()
            );
        } else {
            eprintln!(
                "\u{1b}[31m\u{2716}\u{1b}[39m Error: Change '{name}' not found. Available changes:"
            );
            for item in &available {
                eprintln!("  {item}");
            }
        }
        return 1;
    }
    match status_for(&resolved, name, &options, true) {
        Ok(status) => {
            if options.json {
                println!(
                    "{}",
                    serde_json::to_string_pretty(&status).expect("status serializes")
                );
            } else {
                print_status(&status);
            }
            0
        }
        Err(error) => {
            if options.json {
                println!(
                    "{}",
                    serde_json::to_string_pretty(&StatusOnlyFailure {
                        status: vec![error.status_value()]
                    })
                    .unwrap()
                );
            } else {
                eprintln!("\u{1b}[31m\u{2716}\u{1b}[39m Error: {}", error.message);
                if let Some(fix) = &error.fix {
                    eprintln!("Fix: {fix}");
                }
            }
            1
        }
    }
}

fn root_failure(options: &Options, error: &root::RootError) -> i32 {
    if options.json {
        let entry = root::root_error_entry(error);
        if options.all {
            println!(
                "{}",
                serde_json::to_string_pretty(&RootAllFailure {
                    changes: Vec::new(),
                    root: None,
                    status: vec![entry],
                })
                .unwrap()
            );
        } else {
            println!(
                "{}",
                serde_json::to_string_pretty(&StatusOnlyFailure {
                    status: vec![entry],
                })
                .unwrap()
            );
        }
    } else {
        eprintln!("\u{1b}[31m\u{2716}\u{1b}[39m Error: {}", error.message);
        if !error.fix.is_empty() {
            eprintln!("Fix: {}", error.fix);
        }
    }
    1
}

fn preset_failure(
    options: &Options,
    resolved: &root::ResolvedRoot,
    error: &presets::PresetError,
) -> i32 {
    if options.json {
        if options.all {
            println!(
                "{}",
                serde_json::to_string_pretty(&PresetAllFailure {
                    changes: Vec::new(),
                    root: root::RootJson::of(resolved),
                    status: vec![error.diagnostic()],
                })
                .unwrap()
            );
        } else {
            println!(
                "{}",
                serde_json::to_string_pretty(&StatusOnlyFailure {
                    status: vec![error.diagnostic()],
                })
                .unwrap()
            );
        }
    } else {
        eprintln!("\u{1b}[31m\u{2716}\u{1b}[39m Error: {}", error.message);
        if let Some(fix) = &error.fix {
            eprintln!("Fix: {fix}");
        }
    }
    1
}

fn parse(args: &[String]) -> Result<Options, i32> {
    let mut options = Options {
        change: None,
        all: false,
        schema: None,
        json: false,
        store: None,
        store_path: None,
    };
    let mut index = 0;
    while index < args.len() {
        match args[index].as_str() {
            "--change" => {
                if index + 1 >= args.len() {
                    eprintln!("error: option '--change <id>' argument missing");
                    return Err(1);
                }
                options.change = Some(args[index + 1].clone());
                index += 1;
            }
            value if value.starts_with("--change=") => {
                options.change = Some(value["--change=".len()..].to_owned());
            }
            "--all" => options.all = true,
            "--schema" => {
                if index + 1 >= args.len() {
                    eprintln!("error: option '--schema <name>' argument missing");
                    return Err(1);
                }
                options.schema = Some(args[index + 1].clone());
                index += 1;
            }
            value if value.starts_with("--schema=") => {
                options.schema = Some(value["--schema=".len()..].to_owned());
            }
            "--json" => options.json = true,
            "--store" => {
                if index + 1 >= args.len() {
                    eprintln!("error: option '--store <id>' argument missing");
                    return Err(1);
                }
                options.store = Some(args[index + 1].clone());
                index += 1;
            }
            "--store-path" => {
                if index + 1 >= args.len() {
                    eprintln!("error: option '--store-path <path>' argument missing");
                    return Err(1);
                }
                options.store_path = Some(args[index + 1].clone());
                index += 1;
            }
            "-h" | "--help" => {
                println!("Usage: pentapro compat openspec status [options]");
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

fn available_changes(project: &Path) -> Vec<String> {
    let mut names = Vec::new();
    if let Ok(reader) = fs::read_dir(project.join("openspec/changes")) {
        for entry in reader.flatten() {
            if entry.file_name() == "archive" || !entry.file_type().is_ok_and(|kind| kind.is_dir())
            {
                continue;
            }
            let name = entry.file_name().to_string_lossy().into_owned();
            if !name.starts_with('.') {
                names.push(name);
            }
        }
    }
    names.sort();
    names
}

fn status_for<'a>(
    resolved: &'a root::ResolvedRoot,
    name: &'a str,
    options: &Options,
    with_root: bool,
) -> Result<Status<'a>, ChangeLoadError> {
    let change_dir = resolved.path.join("openspec/changes").join(name);
    let loaded = view::load_change_context(&change_dir, &resolved.path, options.schema.as_deref())?;
    let workflow = view::workflow_status_for(&change_dir, &loaded);
    let schema_name = loaded.schema_name.clone();
    let schema = loaded.schema;
    let preset = loaded.preset.as_ref().map(|preset| preset.name.clone());
    let completed = workflow
        .artifacts
        .iter()
        .filter(|(_, state)| {
            matches!(
                state,
                view::ArtifactState::Done | view::ArtifactState::Skipped
            )
        })
        .count();
    let total = workflow.artifacts.len();
    let is_complete = completed == total;
    let first_incomplete = workflow
        .artifacts
        .iter()
        .find(|(_, state)| {
            !matches!(
                state,
                view::ArtifactState::Done | view::ArtifactState::Skipped
            )
        })
        .map(|(id, _)| id.clone());
    let mut next_steps = Vec::new();
    if is_complete {
        next_steps.push(format!(
            "All planning artifacts are complete. Run openspec instructions apply --change \"{name}\" --json to inspect implementation progress."
        ));
    } else if let Some(artifact) = &first_incomplete {
        next_steps.push(format!(
            "Run openspec instructions {artifact} --change \"{name}\" --json before writing that artifact."
        ));
    }
    let default_schema =
        view::read_project_schema(&resolved.path).unwrap_or_else(|| "spec-driven".to_owned());
    let artifact_paths = schema
        .artifacts
        .iter()
        .map(|artifact| {
            let existing = view::resolve_artifact_outputs(&change_dir, &artifact.generates)
                .into_iter()
                .map(|path| path.display().to_string())
                .collect();
            (
                artifact.id.clone(),
                ArtifactPath {
                    output_path: artifact.generates.clone(),
                    resolved_output_path: change_dir
                        .join(&artifact.generates)
                        .display()
                        .to_string(),
                    existing_output_paths: existing,
                },
            )
        })
        .collect();
    let done: std::collections::BTreeSet<&str> = workflow
        .artifacts
        .iter()
        .filter(|(_, state)| {
            matches!(
                state,
                view::ArtifactState::Done | view::ArtifactState::Skipped
            )
        })
        .map(|(id, _)| id.as_str())
        .collect();
    let artifacts = workflow
        .artifacts
        .iter()
        .map(|(id, state)| {
            let artifact = schema.artifacts.iter().find(|artifact| &artifact.id == id);
            ArtifactStatus {
                id: id.clone(),
                output_path: artifact
                    .map(|artifact| artifact.generates.clone())
                    .unwrap_or_default(),
                status: match state {
                    view::ArtifactState::Done => "done",
                    view::ArtifactState::Ready => "ready",
                    view::ArtifactState::Blocked => "blocked",
                    view::ArtifactState::Skipped => "skipped",
                },
                requires: artifact
                    .map(|artifact| artifact.requires.clone())
                    .unwrap_or_default(),
                missing_deps: (*state == view::ArtifactState::Blocked).then(|| {
                    artifact
                        .map(|artifact| {
                            artifact
                                .requires
                                .iter()
                                .filter(|required| !done.contains(required.as_str()))
                                .cloned()
                                .collect()
                        })
                        .unwrap_or_default()
                }),
            }
        })
        .collect();
    let planning_artifacts = schema
        .artifacts
        .iter()
        .map(|artifact| artifact.id.clone())
        .collect();
    Ok(Status {
        change_name: name,
        schema_name,
        preset,
        planning_home: PlanningHome {
            kind: "repo",
            root: &resolved.path,
            changes_dir: resolved.path.join("openspec/changes"),
            default_schema,
        },
        change_root: change_dir.display().to_string(),
        artifact_paths: ArtifactPaths(artifact_paths),
        is_planning_complete: is_complete,
        is_complete,
        apply_requires: schema.apply_requires.clone(),
        next_steps,
        action_context: ActionContext {
            mode: "repo-local",
            source_of_truth: "repo",
            planning_artifacts,
            linked_context: Vec::new(),
            allowed_edit_roots: vec![resolved.path.display().to_string()],
            requires_affected_area_selection: false,
            constraints: vec![
                "Repo-local change artifacts and implementation edits are scoped to this project.",
            ],
        },
        artifacts,
        root: with_root.then(|| RootOut {
            path: &resolved.path,
            source: resolved.source.as_str(),
            store_id: resolved.store_id.as_deref(),
            binding: resolved.binding.as_deref(),
        }),
    })
}

fn print_status(status: &Status<'_>) {
    println!("Change: {}", status.change_name);
    println!("Schema: {}", status.schema_name);
    if let Some(preset) = &status.preset {
        println!("Preset: {preset}");
    }
    println!("Change root: {}", status.change_root);
    let completed = status
        .artifacts
        .iter()
        .filter(|artifact| artifact.status == "done" || artifact.status == "skipped")
        .count();
    println!(
        "Progress: {completed}/{} artifacts complete",
        status.artifacts.len()
    );
    println!();
    for artifact in &status.artifacts {
        let marker = match artifact.status {
            "done" => "[x]",
            "blocked" => "[-]",
            "skipped" => "[~]",
            _ => "[ ]",
        };
        if artifact.status == "blocked" {
            println!(
                "{marker} {} (blocked by: {})",
                artifact.id,
                artifact.requires.join(", ")
            );
        } else {
            println!("{marker} {}", artifact.id);
        }
    }
    println!();
    if status.is_complete {
        println!("All planning artifacts complete!");
        println!(
            "Next: openspec instructions apply --change \"{}\" --json",
            status.change_name
        );
    } else if let Some(artifact) = status
        .artifacts
        .iter()
        .find(|artifact| artifact.status != "done" && artifact.status != "skipped")
    {
        println!(
            "Next: openspec instructions {} --change \"{}\" --json",
            artifact.id, status.change_name
        );
    }
}
