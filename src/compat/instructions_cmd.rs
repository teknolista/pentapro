//! OpenSpec-compatible `instructions` command.
//!
//! Artifact reads inject the trimmed project context, the referenced-store
//! index and per-artifact rules. Apply/archive/create carry the untrimmed
//! operation context, matching guidance and optional lifecycle fields. Generic
//! artifact reads never read lifecycle (I13-R15).

use crate::compat::{
    project_config::{self, OperationLifecycle, ProjectConfig, print_warnings},
    references::{self, ReferenceIndexEntry},
    root, view,
};
use serde::{Serialize, Serializer, ser::SerializeMap};
use std::{
    collections::BTreeSet,
    fs,
    path::{Path, PathBuf},
};

fn builtin_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("src/compat/schema/assets")
}

fn schema_dir(project: &Path, name: &str) -> Option<PathBuf> {
    let project_path = project.join("openspec/schemas").join(name);
    if project_path.is_dir() {
        return Some(project_path);
    }
    let builtin = builtin_root().join(name);
    builtin.is_dir().then_some(builtin)
}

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
struct Dependency {
    id: String,
    done: bool,
    path: String,
    description: String,
}

#[derive(Serialize)]
struct RootOut<'a> {
    path: &'a Path,
    source: &'a str,
    #[serde(skip_serializing_if = "Option::is_none")]
    store_id: Option<&'a str>,
}

#[derive(Serialize)]
struct ArtifactOut<'a> {
    #[serde(rename = "changeName")]
    change_name: &'a str,
    #[serde(rename = "artifactId")]
    artifact_id: &'a str,
    #[serde(rename = "schemaName")]
    schema_name: String,
    #[serde(rename = "changeDir")]
    change_dir: String,
    #[serde(rename = "planningHome")]
    planning_home: PlanningHome<'a>,
    #[serde(rename = "outputPath")]
    output_path: String,
    #[serde(rename = "resolvedOutputPath")]
    resolved_output_path: String,
    #[serde(rename = "existingOutputPaths")]
    existing_output_paths: Vec<String>,
    description: String,
    instruction: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    context: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    rules: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    references: Option<Vec<ReferenceIndexEntry>>,
    template: String,
    dependencies: Vec<Dependency>,
    unlocks: Vec<String>,
    root: RootOut<'a>,
}

#[derive(Serialize)]
struct Progress {
    total: usize,
    complete: usize,
    remaining: usize,
}

#[derive(Serialize, Clone)]
struct Task {
    id: String,
    description: String,
    done: bool,
    #[serde(rename = "sourcePath")]
    source_path: String,
    line: usize,
}

struct ContextFiles(Vec<(String, Vec<String>)>);

impl Serialize for ContextFiles {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let mut map = serializer.serialize_map(Some(self.0.len()))?;
        for (key, value) in &self.0 {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}

#[derive(Serialize)]
struct ApplyOut<'a> {
    #[serde(rename = "changeName")]
    change_name: &'a str,
    #[serde(rename = "changeDir")]
    change_dir: String,
    #[serde(rename = "schemaName")]
    schema_name: String,
    #[serde(rename = "contextFiles")]
    context_files: ContextFiles,
    progress: Progress,
    tasks: Vec<Task>,
    #[serde(rename = "taskTrackingConfigured")]
    task_tracking_configured: bool,
    state: &'a str,
    #[serde(rename = "missingArtifacts", skip_serializing_if = "Option::is_none")]
    missing_artifacts: Option<Vec<String>>,
    #[serde(
        rename = "missingPrerequisites",
        skip_serializing_if = "Option::is_none"
    )]
    missing_prerequisites: Option<Vec<String>>,
    instruction: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    references: Option<Vec<ReferenceIndexEntry>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    context: Option<String>,
    #[serde(rename = "operationGuidance", skip_serializing_if = "Option::is_none")]
    operation_guidance: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    lifecycle: Option<OperationLifecycle>,
    #[serde(rename = "lifecycleError", skip_serializing_if = "Option::is_none")]
    lifecycle_error: Option<project_config::LifecycleError>,
    root: RootOut<'a>,
}

#[derive(Serialize)]
struct ArchiveOut<'a> {
    #[serde(rename = "changeName")]
    change_name: &'a str,
    #[serde(skip_serializing_if = "Option::is_none")]
    context: Option<String>,
    #[serde(rename = "operationGuidance", skip_serializing_if = "Option::is_none")]
    operation_guidance: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    lifecycle: Option<OperationLifecycle>,
    #[serde(rename = "lifecycleError", skip_serializing_if = "Option::is_none")]
    lifecycle_error: Option<project_config::LifecycleError>,
    root: RootOut<'a>,
}

#[derive(Serialize)]
struct CreateOut<'a> {
    #[serde(skip_serializing_if = "Option::is_none")]
    context: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    lifecycle: Option<OperationLifecycle>,
    #[serde(rename = "lifecycleError", skip_serializing_if = "Option::is_none")]
    lifecycle_error: Option<project_config::LifecycleError>,
    root: RootOut<'a>,
}

struct Options {
    artifact: Option<String>,
    change: Option<String>,
    schema: Option<String>,
    json: bool,
    store: Option<String>,
    store_path: Option<String>,
}

struct ConfigContext {
    config: ProjectConfig,
    references: Vec<ReferenceIndexEntry>,
}

fn load_config(resolved: &root::ResolvedRoot, with_references: bool) -> ConfigContext {
    let read = project_config::read_config(&resolved.path);
    print_warnings(&read.warnings);
    let references = if with_references {
        let snapshot = references::registry_snapshot();
        references::assemble(&read.config.references, resolved, &snapshot)
    } else {
        Vec::new()
    };
    ConfigContext {
        config: read.config,
        references,
    }
}

pub fn cli(args: &[String]) -> i32 {
    let options = match parse(args) {
        Ok(options) => options,
        Err(code) => return code,
    };
    let progress = match options.artifact.as_deref() {
        Some("apply") => "- Generating apply instructions...",
        Some("archive") => "- Loading archive inputs...",
        _ => "- Generating instructions...",
    };
    if !options.json {
        eprintln!("{progress}");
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
    let create_operation = options.artifact.as_deref() == Some("create")
        && options.change.is_none()
        && options.schema.is_none();
    let resolved = match root::resolve(&selector, &cwd, !create_operation, &context) {
        Ok(resolved) => resolved,
        Err(error) => {
            if create_operation {
                return fail_create_root(&options, &error);
            }
            return fail_root(&options, &error);
        }
    };
    if create_operation {
        return create(&options, &resolved, &cwd);
    }

    let artifact = options.artifact.as_deref();
    let available = available_changes(&resolved.path);
    let Some(change) = options.change.as_deref() else {
        if available.is_empty() {
            return fail(
                &options,
                "No changes found. Create one with: `openspec new change <name>` (`openspec new change --help` for options).",
            );
        }
        return fail(
            &options,
            &format!(
                "Missing required option --change. Available changes:\n{}",
                available
                    .iter()
                    .map(|name| format!("  {name}"))
                    .collect::<Vec<_>>()
                    .join("\n")
            ),
        );
    };
    if !available.iter().any(|name| name == change) {
        return fail(
            &options,
            &format!(
                "Change '{change}' not found. Available changes:\n{}",
                available
                    .iter()
                    .map(|name| format!("  {name}"))
                    .collect::<Vec<_>>()
                    .join("\n")
            ),
        );
    }
    let change_dir = resolved.path.join("openspec/changes").join(change);

    if artifact == Some("archive") {
        let context = load_config(&resolved, false);
        let fields = project_config::operation_lifecycle(&resolved, "archive", &cwd);
        return archive(&options, &resolved, change, &context.config, fields);
    }

    let workflow = match view::workflow_status(&change_dir, &resolved.path) {
        Ok(workflow) => workflow,
        Err(message) => return fail(&options, &message),
    };
    let schema_name = options
        .schema
        .clone()
        .unwrap_or_else(|| workflow.schema.clone());
    let schema = match &options.schema {
        Some(name) => view::resolve_schema(name, &resolved.path),
        None => view::resolve_schema(&workflow.schema, &resolved.path),
    };
    let schema = match schema {
        Ok(schema) => schema,
        Err(message) => return fail(&options, &message),
    };
    if artifact == Some("apply") {
        let context = load_config(&resolved, true);
        let fields = project_config::operation_lifecycle(&resolved, "apply", &cwd);
        return apply(
            &options,
            &resolved,
            change,
            &change_dir,
            &schema_name,
            &schema,
            &workflow,
            &context,
            fields,
        );
    }
    let Some(artifact_id) = artifact else {
        return fail(
            &options,
            &format!(
                "Missing required argument <artifact>. Valid artifacts:\n{}",
                schema
                    .artifacts
                    .iter()
                    .map(|artifact| format!("  {}", artifact.id))
                    .collect::<Vec<_>>()
                    .join("\n")
            ),
        );
    };
    let Some(directory) = schema_dir(&resolved.path, &schema_name) else {
        return fail(&options, &format!("Schema '{schema_name}' not found"));
    };
    let Some(definition) = schema
        .artifacts
        .iter()
        .find(|entry| entry.id == artifact_id)
    else {
        return fail(&options, &format!("Unknown artifact '{artifact_id}'."));
    };
    let context = load_config(&resolved, true);
    if !context.config.rules.is_empty() {
        warn_unknown_rule_keys(&context.config, &resolved.path);
    }
    let template_path = directory.join("templates").join(&definition.template);
    let template = fs::read_to_string(&template_path).unwrap_or_default();
    let dependencies: Vec<Dependency> = definition
        .requires
        .iter()
        .filter_map(|required| {
            schema
                .artifacts
                .iter()
                .find(|entry| &entry.id == required)
                .map(|entry| {
                    let done = workflow
                        .artifacts
                        .iter()
                        .find(|(id, _)| id == required)
                        .is_some_and(|(_, state)| {
                            matches!(
                                state,
                                view::ArtifactState::Done | view::ArtifactState::Skipped
                            )
                        });
                    Dependency {
                        id: required.clone(),
                        done,
                        path: entry.generates.clone(),
                        description: entry.description.clone(),
                    }
                })
        })
        .collect();
    let unlocks: Vec<String> = schema
        .artifacts
        .iter()
        .filter(|entry| {
            entry
                .requires
                .iter()
                .any(|required| required == artifact_id)
        })
        .map(|entry| entry.id.clone())
        .collect();
    let existing: Vec<String> = view::resolve_artifact_outputs(&change_dir, &definition.generates)
        .into_iter()
        .map(|path| path.display().to_string())
        .collect();
    let output_path = definition.generates.clone();
    let resolved_output_path = change_dir.join(&output_path).display().to_string();
    let default_schema =
        view::read_project_schema(&resolved.path).unwrap_or_else(|| "spec-driven".to_owned());
    let context_value = context.config.artifact_context().map(str::to_owned);
    let rules_value = {
        let rules = context.config.rules_for(artifact_id);
        (!rules.is_empty()).then(|| rules.to_vec())
    };
    let references_value = (!context.references.is_empty()).then(|| context.references.clone());
    if options.json {
        println!(
            "{}",
            serde_json::to_string_pretty(&ArtifactOut {
                change_name: change,
                artifact_id,
                schema_name: schema_name.clone(),
                change_dir: change_dir.display().to_string(),
                planning_home: PlanningHome {
                    kind: "repo",
                    root: &resolved.path,
                    changes_dir: resolved.path.join("openspec/changes"),
                    default_schema,
                },
                output_path,
                resolved_output_path: resolved_output_path.clone(),
                existing_output_paths: existing,
                description: definition.description.clone(),
                instruction: definition.instruction.clone(),
                context: context_value,
                rules: rules_value,
                references: references_value,
                template,
                dependencies,
                unlocks,
                root: root_out(&resolved),
            })
            .expect("instructions serialize")
        );
        return 0;
    }
    print_artifact(
        artifact_id,
        change,
        &schema_name,
        definition,
        &template,
        &dependencies,
        &unlocks,
        &change_dir,
        &resolved_output_path,
        context_value.as_deref(),
        rules_value.as_deref(),
        &context.references,
    );
    0
}

#[allow(clippy::too_many_arguments)]
fn print_artifact(
    artifact_id: &str,
    change: &str,
    schema_name: &str,
    definition: &view::Artifact,
    template: &str,
    dependencies: &[Dependency],
    unlocks: &[String],
    change_dir: &Path,
    resolved_output_path: &str,
    context: Option<&str>,
    rules: Option<&[String]>,
    references: &[ReferenceIndexEntry],
) {
    println!(
        "<artifact id=\"{}\" change=\"{}\" schema=\"{}\">",
        project_config::escape_envelope_attribute(artifact_id),
        project_config::escape_envelope_attribute(change),
        project_config::escape_envelope_attribute(schema_name)
    );
    println!();
    println!("<task>");
    println!(
        "Create the {} artifact for change \"{}\".",
        project_config::escape_envelope_tags(artifact_id),
        project_config::escape_envelope_tags(change)
    );
    println!(
        "{}",
        project_config::escape_envelope_tags(&definition.description)
    );
    println!("</task>");
    println!();
    if let Some(context) = context {
        println!("<project_context>");
        println!(
            "<!-- This is background information for you. Do NOT include this in your output. -->"
        );
        println!("{}", project_config::escape_envelope_tags(context));
        println!("</project_context>");
        println!();
    }
    if !references.is_empty() {
        println!("{}", references::render_block(references));
        println!();
    }
    if let Some(rules) = rules.filter(|rules| !rules.is_empty()) {
        println!("<rules>");
        println!(
            "<!-- These are constraints for you to follow. Do NOT include this in your output. -->"
        );
        for rule in rules {
            println!(
                "- {}",
                project_config::escape_envelope_tags(&project_config::sanitize_inline(
                    rule,
                    usize::MAX
                ))
            );
        }
        println!("</rules>");
        println!();
    }
    if !dependencies.is_empty() {
        println!("<dependencies>");
        println!(
            "Read the current contents of these files before creating this artifact (re-read them from disk even if you saw them earlier - they may have been edited):"
        );
        println!();
        for dependency in dependencies {
            println!(
                "<dependency id=\"{}\" status=\"{}\">",
                dependency.id,
                if dependency.done { "done" } else { "pending" }
            );
            println!(
                "  <path>{}</path>",
                change_dir.join(&dependency.path).display()
            );
            println!("  <description>{}</description>", dependency.description);
            println!("</dependency>");
        }
        println!("</dependencies>");
        println!();
    }
    println!("<output>");
    println!("Write to: {resolved_output_path}");
    println!("</output>");
    println!();
    println!("<instruction>");
    print!("{}", definition.instruction);
    println!("</instruction>");
    println!();
    println!("<template>");
    println!("<!-- Use this as the structure for your output file. Fill in the sections. -->");
    print!("{template}");
    println!("</template>");
    println!();
    println!("<success_criteria>");
    println!("<!-- To be defined in schema validation rules -->");
    println!("</success_criteria>");
    if !unlocks.is_empty() {
        println!();
        println!("<unlocks>");
        println!("Completing this artifact enables: {}", unlocks.join(", "));
        println!("</unlocks>");
    }
    println!();
    println!("</artifact>");
}

fn warn_unknown_rule_keys(config: &ProjectConfig, project: &Path) {
    let mut valid = BTreeSet::new();
    for name in view::list_schema_names(project) {
        if let Ok(schema) = view::resolve_schema(&name, project) {
            for artifact in schema.artifacts {
                valid.insert(artifact.id);
            }
        }
    }
    for key in config.rules.keys() {
        if !valid.contains(key) {
            eprintln!(
                "Unknown artifact ID in rules: \"{key}\". It matches no artifact in any available schema. Known artifact IDs: {}",
                valid.iter().cloned().collect::<Vec<_>>().join(", ")
            );
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn apply(
    options: &Options,
    resolved: &root::ResolvedRoot,
    change: &str,
    change_dir: &Path,
    schema_name: &str,
    schema: &view::Schema,
    workflow: &view::WorkflowStatus,
    context: &ConfigContext,
    fields: project_config::LifecycleFields,
) -> i32 {
    let artifact_outputs: Vec<(String, Vec<String>)> = schema
        .artifacts
        .iter()
        .filter_map(|artifact| {
            let paths: Vec<String> =
                view::resolve_artifact_outputs(change_dir, &artifact.generates)
                    .into_iter()
                    .map(|path| path.display().to_string())
                    .collect();
            (!paths.is_empty()).then(|| (artifact.id.clone(), paths))
        })
        .collect();
    let tracks = schema.tracks.clone();
    let task_path = tracks
        .as_ref()
        .map(|name| change_dir.join(name))
        .unwrap_or_else(|| change_dir.join("tasks.md"));
    let tasks = parse_tasks(&task_path);
    let total = tasks.len();
    let complete = tasks.iter().filter(|task| task.done).count();
    let remaining = total - complete;
    let done: BTreeSet<&str> = workflow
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
    let missing_prerequisites: Vec<String> = schema
        .artifacts
        .iter()
        .filter(|artifact| !done.contains(artifact.id.as_str()))
        .map(|artifact| artifact.id.clone())
        .collect();
    let missing_artifacts: Vec<String> = schema
        .apply_requires
        .iter()
        .filter(|required| !done.contains(required.as_str()))
        .cloned()
        .collect();
    let (state, instruction) = if total == 0 {
        (
            "blocked",
            format!(
                "Cannot apply this change yet. Missing artifacts: {}.\nNot created yet, in build order: {}. Build the ones this change needs before applying - the schema says which are conditional.\nCreate each with `openspec instructions <artifact> --change {change}` (`openspec status --change {change}` shows what is left).",
                missing_artifacts.join(", "),
                missing_prerequisites.join(", ")
            ),
        )
    } else if remaining == 0 {
        (
            "all_done",
            "All tracked tasks are complete.\nReview or verify the change as appropriate before archiving."
                .to_owned(),
        )
    } else {
        (
            if complete > 0 { "in_progress" } else { "ready" },
            "Read context files, work through pending tasks, mark complete as you go.\nPause if you hit blockers or need clarification."
                .to_owned(),
        )
    };
    let operation_context = context.config.operation_context().map(str::to_owned);
    let guidance = context.config.guidance("apply");
    let operation_guidance = (!guidance.is_empty()).then(|| guidance.to_vec());
    let references_value = (!context.references.is_empty()).then(|| context.references.clone());
    if options.json {
        println!(
            "{}",
            serde_json::to_string_pretty(&ApplyOut {
                change_name: change,
                change_dir: change_dir.display().to_string(),
                schema_name: schema_name.to_owned(),
                context_files: ContextFiles(artifact_outputs),
                progress: Progress {
                    total,
                    complete,
                    remaining,
                },
                tasks: tasks.clone(),
                task_tracking_configured: tracks.is_some(),
                state,
                missing_artifacts: (state == "blocked").then_some(missing_artifacts),
                missing_prerequisites: (!missing_prerequisites.is_empty())
                    .then_some(missing_prerequisites),
                instruction,
                references: references_value,
                context: operation_context,
                operation_guidance,
                lifecycle: fields.lifecycle,
                lifecycle_error: fields.lifecycle_error,
                root: root_out(resolved),
            })
            .expect("instructions serialize")
        );
        return 0;
    }
    println!("## Apply: {change}");
    println!("Schema: {schema_name}");
    println!();
    if !context.references.is_empty() {
        println!("{}", references::render_section(&context.references));
        println!();
    }
    println!("### Context Files");
    for (artifact, paths) in &artifact_outputs {
        for path in paths {
            println!("- {artifact}: {path}");
        }
    }
    println!();
    println!("### Progress");
    if total > 0 && remaining == 0 {
        println!("{complete}/{total} complete ✓");
    } else {
        println!("{complete}/{total} complete");
    }
    println!();
    println!("### Tasks");
    for task in &tasks {
        println!(
            "- [{}] {}",
            if task.done { "x" } else { " " },
            task.description
        );
    }
    println!();
    println!("### Instruction");
    println!("{instruction}");
    println!();
    print_operation_inputs(operation_context.as_deref(), operation_guidance.as_deref());
    print_lifecycle(&fields);
    0
}

fn archive(
    options: &Options,
    resolved: &root::ResolvedRoot,
    change: &str,
    config: &ProjectConfig,
    fields: project_config::LifecycleFields,
) -> i32 {
    let operation_context = config.operation_context().map(str::to_owned);
    let guidance = config.guidance("archive");
    let operation_guidance = (!guidance.is_empty()).then(|| guidance.to_vec());
    if options.json {
        println!(
            "{}",
            serde_json::to_string_pretty(&ArchiveOut {
                change_name: change,
                context: operation_context,
                operation_guidance,
                lifecycle: fields.lifecycle,
                lifecycle_error: fields.lifecycle_error,
                root: root_out(resolved),
            })
            .expect("instructions serialize")
        );
        return 0;
    }
    println!("## Archive Inputs: {change}");
    println!();
    print_operation_inputs(operation_context.as_deref(), operation_guidance.as_deref());
    print_lifecycle(&fields);
    0
}

fn create(options: &Options, resolved: &root::ResolvedRoot, cwd: &Path) -> i32 {
    let context = load_config(resolved, false);
    let fields = project_config::operation_lifecycle(resolved, "create", cwd);
    let operation_context = context.config.operation_context().map(str::to_owned);
    if options.json {
        println!(
            "{}",
            serde_json::to_string_pretty(&CreateOut {
                context: operation_context,
                lifecycle: fields.lifecycle,
                lifecycle_error: fields.lifecycle_error,
                root: root_out(resolved),
            })
            .expect("instructions serialize")
        );
        return 0;
    }
    println!("## Create Inputs");
    println!();
    print_operation_inputs(operation_context.as_deref(), None);
    print_lifecycle(&fields);
    0
}

fn print_operation_inputs(context: Option<&str>, guidance: Option<&[String]>) {
    if let Some(context) = context.filter(|context| !context.is_empty()) {
        println!("### Project Context (required instruction input)");
        println!("{context}");
        println!();
    }
    if let Some(guidance) = guidance.filter(|guidance| !guidance.is_empty()) {
        println!("### Operation Guidance (advisory)");
        for line in guidance {
            println!("- {}", project_config::sanitize_inline(line, usize::MAX));
        }
        println!();
    }
    if context.is_none() && guidance.is_none() {
        println!("No project context or operation guidance configured.");
    }
}

fn print_lifecycle(fields: &project_config::LifecycleFields) {
    if let Some(error) = &fields.lifecycle_error {
        println!("### Lifecycle Config Error");
        for issue in &error.issues {
            println!("- {issue}");
        }
        println!("Fix: {}", error.fix);
        println!();
        return;
    }
    let Some(lifecycle) = &fields.lifecycle else {
        return;
    };
    println!("### Lifecycle Actions");
    for (checkpoint, actions) in [
        ("before", &lifecycle.before),
        ("completed", &lifecycle.completed),
    ] {
        for action in actions {
            println!(
                "- {checkpoint}: {} ({}): {}",
                action.id,
                action.mode,
                project_config::sanitize_inline(&action.title, usize::MAX)
            );
            if let Some(description) = &action.description {
                println!(
                    "  {}",
                    project_config::sanitize_inline(description, usize::MAX)
                );
            }
            for line in action.instructions.split('\n') {
                println!("  | {line}");
            }
        }
    }
    println!();
    println!("{}", lifecycle.handling);
    println!();
}

fn parse_tasks(path: &Path) -> Vec<Task> {
    let Ok(text) = fs::read_to_string(path) else {
        return Vec::new();
    };
    let mut tasks = Vec::new();
    for (index, line) in text.lines().enumerate() {
        let trimmed = line.trim_start();
        let (done, rest) = if let Some(rest) = trimmed.strip_prefix("- [x] ") {
            (true, rest)
        } else if let Some(rest) = trimmed.strip_prefix("- [X] ") {
            (true, rest)
        } else if let Some(rest) = trimmed.strip_prefix("- [ ] ") {
            (false, rest)
        } else {
            continue;
        };
        let id = rest.split(['.', ' ']).next().unwrap_or_default().to_owned();
        tasks.push(Task {
            id,
            description: rest.to_owned(),
            done,
            source_path: path.display().to_string(),
            line: index + 1,
        });
    }
    tasks
}

fn parse(args: &[String]) -> Result<Options, i32> {
    let mut options = Options {
        artifact: None,
        change: None,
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
                println!(
                    "Usage: pentapro compat openspec instructions [artifact] --change <id> [--json]"
                );
                return Err(0);
            }
            other if other.starts_with('-') => {
                eprintln!("error: unknown option '{other}'");
                return Err(1);
            }
            other => {
                if options.artifact.is_some() {
                    eprintln!("error: too many arguments");
                    return Err(1);
                }
                options.artifact = Some(other.to_owned());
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

fn root_out(resolved: &root::ResolvedRoot) -> RootOut<'_> {
    RootOut {
        path: &resolved.path,
        source: resolved.source.as_str(),
        store_id: resolved.store_id.as_deref(),
    }
}

fn status_entry(error: &root::RootError) -> serde_json::Value {
    let mut entry = serde_json::json!({
        "severity": "error",
        "code": error.code,
        "message": error.message,
    });
    if !error.target.is_empty() {
        entry["target"] = serde_json::Value::String(error.target.to_owned());
    }
    if !error.fix.is_empty() {
        entry["fix"] = serde_json::Value::String(error.fix.clone());
    }
    entry
}

fn fail_root(options: &Options, error: &root::RootError) -> i32 {
    if options.json {
        println!(
            "{}",
            serde_json::to_string_pretty(&serde_json::json!({
                "status": [status_entry(error)]
            }))
            .unwrap()
        );
    } else {
        eprintln!("\u{1b}[31m\u{2716}\u{1b}[39m Error: {}", error.message);
        if !error.fix.is_empty() {
            eprintln!("Fix: {}", error.fix);
        }
    }
    1
}

fn fail_create_root(options: &Options, error: &root::RootError) -> i32 {
    if options.json {
        println!(
            "{}",
            serde_json::to_string_pretty(&serde_json::json!({
                "root": serde_json::Value::Null,
                "status": [status_entry(error)]
            }))
            .unwrap()
        );
    } else {
        eprintln!("\u{1b}[31m\u{2716}\u{1b}[39m Error: {}", error.message);
        if !error.fix.is_empty() {
            eprintln!("Fix: {}", error.fix);
        }
    }
    1
}

fn fail(options: &Options, message: &str) -> i32 {
    if options.json {
        println!(
            "{}",
            serde_json::to_string_pretty(&serde_json::json!({
                "status": [{"severity": "error", "code": "instructions_error", "message": message}]
            }))
            .unwrap()
        );
    } else {
        eprintln!("\u{1b}[31m\u{2716}\u{1b}[39m Error: {message}");
    }
    1
}
