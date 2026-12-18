//! OpenSpec-compatible `instructions` command.
//!
//! Artifact reads inject the trimmed project context, the referenced-store
//! index and per-artifact rules. Apply/archive/create carry the untrimmed
//! operation context, matching guidance and optional lifecycle fields. Generic
//! artifact reads never read lifecycle (I13-R15).

use crate::compat::{
    diagnostic::{StatusEntry, StatusPayload},
    presets::{self, Preset, PresetError},
    project_config::{self, OperationLifecycle, ProjectConfig, print_warnings},
    references::{self, ReferenceIndexEntry},
    root,
    view::{self, ChangeLoadError},
};
use serde::{Serialize, Serializer, ser::SerializeMap};
use std::{
    collections::BTreeSet,
    fs,
    path::{Path, PathBuf},
};

const SKIP_SPECS_INSTRUCTIONS_WARNING: &str = "This change declares skip_specs: true in .openspec.yaml (no spec-level behavior changes), so this artifact is skipped.\nDo not create spec files - they will conflict with that marker. If requirements now change, remove skip_specs from .openspec.yaml and rerun this command.";
const SKIPPED_DEPENDENCY_DESCRIPTION: &str =
    "Skipped: the change declares skip_specs, so this artifact has no files to read.";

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
    #[serde(skip_serializing_if = "Option::is_none")]
    skipped: Option<bool>,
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
struct ArtifactOut<'a> {
    #[serde(rename = "changeName")]
    change_name: &'a str,
    #[serde(rename = "artifactId")]
    artifact_id: &'a str,
    #[serde(rename = "schemaName")]
    schema_name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    preset: Option<String>,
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
    #[serde(skip_serializing_if = "Option::is_none")]
    skipped: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    warning: Option<String>,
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
    #[serde(skip_serializing_if = "Option::is_none")]
    preset: Option<String>,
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
    preset: Option<String>,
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
    preset: Option<String>,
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
    preset: Option<String>,
    json: bool,
    store: Option<String>,
    store_path: Option<String>,
}

struct ConfigContext {
    config: ProjectConfig,
    project_config: ProjectConfig,
    preset: Option<Preset>,
    references: Vec<ReferenceIndexEntry>,
}

fn load_config(
    resolved: &root::ResolvedRoot,
    with_references: bool,
    preset: Option<&Preset>,
) -> ConfigContext {
    let read = project_config::read_config(&resolved.path);
    print_warnings(&read.warnings);
    let references = if with_references {
        let snapshot = references::registry_snapshot();
        references::assemble(&read.config.references, resolved, &snapshot)
    } else {
        Vec::new()
    };
    let config = presets::combine_settings(preset, &read.config);
    ConfigContext {
        config,
        project_config: read.config,
        preset: preset.cloned(),
        references,
    }
}

pub fn cli(args: &[String]) -> i32 {
    let options = match parse(args) {
        Ok(options) => options,
        Err(code) => return code,
    };
    crate::compat::telemetry::begin_action("instructions", options.json);
    let create_operation =
        options.artifact.as_deref() == Some("create") && options.change.is_none();
    if options.preset.is_some() && !create_operation {
        return fail_code(
            &options,
            "change_error",
            "--preset works only with: openspec instructions create. A change already has its preset or schema.",
            None,
            None,
        );
    }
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
    let resolved = match root::resolve(&selector, &cwd, !create_operation, &context) {
        Ok(resolved) => resolved,
        Err(error) => {
            if create_operation {
                return fail_create_root(&options, &error);
            }
            return fail_root(&options, &error);
        }
    };
    root::emit_banner(&resolved, options.json);
    if let Err(error) = presets::prepare_for_root(&resolved, &cwd, options.json) {
        if create_operation {
            return fail_preset_with_root(&options, &error, &resolved);
        }
        return fail_preset(&options, &error);
    }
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
    let loaded =
        match view::load_change_context(&change_dir, &resolved.path, options.schema.as_deref()) {
            Ok(loaded) => loaded,
            Err(error) => return fail_change_error(&options, &error),
        };
    let preset = loaded.preset.clone();
    let schema_name = loaded.schema_name.clone();
    let schema = loaded.schema.clone();

    if artifact == Some("archive") {
        let context = load_config(&resolved, false, preset.as_ref());
        let fields = project_config::operation_lifecycle_with_preset(
            &resolved,
            "archive",
            &cwd,
            preset.as_ref(),
        );
        return archive(
            &options,
            &resolved,
            change,
            preset.as_ref().map(|value| value.name.as_str()),
            &context.config,
            fields,
        );
    }
    let workflow = view::workflow_status_for(&change_dir, &loaded);
    if artifact == Some("apply") {
        let context = load_config(&resolved, true, preset.as_ref());
        let fields = project_config::operation_lifecycle_with_preset(
            &resolved,
            "apply",
            &cwd,
            preset.as_ref(),
        );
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
    let Some(definition) = schema
        .artifacts
        .iter()
        .find(|entry| entry.id == artifact_id)
    else {
        return fail(&options, &format!("Unknown artifact '{artifact_id}'."));
    };
    let context = load_config(&resolved, true, preset.as_ref());
    warn_rule_keys(&context, &resolved.path);
    let template_path = loaded
        .schema_dir
        .join("templates")
        .join(&definition.template);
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
                    let state = workflow
                        .artifacts
                        .iter()
                        .find(|(id, _)| id == required)
                        .map(|(_, state)| *state);
                    let done = matches!(
                        state,
                        Some(view::ArtifactState::Done | view::ArtifactState::Skipped)
                    );
                    let skipped = matches!(state, Some(view::ArtifactState::Skipped));
                    Dependency {
                        id: required.clone(),
                        done,
                        path: entry.generates.clone(),
                        description: entry.description.clone(),
                        skipped: skipped.then_some(true),
                    }
                })
        })
        .collect();
    let artifact_skipped = workflow
        .artifacts
        .iter()
        .any(|(id, state)| id == artifact_id && matches!(state, view::ArtifactState::Skipped));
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
    let preset_name = preset.as_ref().map(|value| value.name.clone());
    if options.json {
        println!(
            "{}",
            serde_json::to_string_pretty(&ArtifactOut {
                change_name: change,
                artifact_id,
                schema_name: schema_name.clone(),
                preset: preset_name.clone(),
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
                skipped: artifact_skipped.then_some(true),
                warning: artifact_skipped.then(|| SKIP_SPECS_INSTRUCTIONS_WARNING.to_owned()),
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
        preset_name.as_deref(),
        definition,
        &template,
        &dependencies,
        &unlocks,
        &change_dir,
        &resolved_output_path,
        context_value.as_deref(),
        rules_value.as_deref(),
        &context.references,
        artifact_skipped,
    );
    0
}

#[allow(clippy::too_many_arguments)]
fn print_artifact(
    artifact_id: &str,
    change: &str,
    schema_name: &str,
    preset_name: Option<&str>,
    definition: &view::Artifact,
    template: &str,
    dependencies: &[Dependency],
    unlocks: &[String],
    change_dir: &Path,
    resolved_output_path: &str,
    context: Option<&str>,
    rules: Option<&[String]>,
    references: &[ReferenceIndexEntry],
    skipped: bool,
) {
    println!(
        "<artifact id=\"{}\" change=\"{}\" schema=\"{}\">",
        project_config::escape_envelope_attribute(artifact_id),
        project_config::escape_envelope_attribute(change),
        project_config::escape_envelope_attribute(schema_name)
    );
    println!();
    if let Some(preset_name) = preset_name {
        println!("Preset: {preset_name}");
        println!();
    }
    if skipped {
        println!("<warning>");
        println!("{SKIP_SPECS_INSTRUCTIONS_WARNING}");
        println!("</warning>");
        println!();
        println!("</artifact>");
        return;
    }
    let missing_dependencies: Vec<&str> = dependencies
        .iter()
        .filter(|dependency| !dependency.done)
        .map(|dependency| dependency.id.as_str())
        .collect();
    if !missing_dependencies.is_empty() {
        println!("<warning>");
        println!(
            "This artifact has unmet dependencies. Complete them first or proceed with caution."
        );
        println!("Missing: {}", missing_dependencies.join(", "));
        println!("</warning>");
        println!();
    }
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
            if dependency.skipped == Some(true) {
                println!("<dependency id=\"{}\" status=\"skipped\">", dependency.id);
                println!("  <description>{SKIPPED_DEPENDENCY_DESCRIPTION}</description>");
                println!("</dependency>");
                continue;
            }
            println!(
                "<dependency id=\"{}\" status=\"{}\">",
                dependency.id,
                if dependency.done { "done" } else { "missing" }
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

fn warn_rule_keys(context: &ConfigContext, project: &Path) {
    let mut valid = BTreeSet::new();
    for name in view::list_schema_names(project) {
        if let Ok(schema) = view::resolve_schema(&name, project) {
            for artifact in schema.artifacts {
                valid.insert(artifact.id);
            }
        }
    }
    if let Ok(linked) = presets::load_linked_presets(project) {
        for preset in linked {
            if let Ok(schema) = view::load_schema_from_dir(&preset.schema.dir) {
                for artifact in schema.artifacts {
                    valid.insert(artifact.id);
                }
            }
        }
    }
    for key in context.project_config.rules.keys() {
        if !valid.contains(key) {
            eprintln!(
                "Unknown artifact ID in rules: \"{key}\". It matches no artifact in any available schema. Known artifact IDs: {}",
                valid.iter().cloned().collect::<Vec<_>>().join(", ")
            );
        }
    }
    if let Some(preset) = &context.preset
        && let Ok(schema) = view::load_schema_from_dir(&preset.schema.dir)
    {
        let ids: Vec<String> = schema.artifacts.iter().map(|a| a.id.clone()).collect();
        for key in preset.settings.rules.keys() {
            if !ids.contains(key) {
                eprintln!(
                    "Preset '{}': Unknown artifact ID in rules: \"{}\". The preset's schema, {}, has: {}",
                    preset.name,
                    key,
                    preset.schema.name,
                    ids.join(", ")
                );
            }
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
                preset: context.preset.as_ref().map(|value| value.name.clone()),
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
    if let Some(preset) = &context.preset {
        println!("Preset: {}", preset.name);
    }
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
    preset_name: Option<&str>,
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
                preset: preset_name.map(str::to_owned),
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
    if let Some(preset_name) = preset_name {
        println!("Preset: {preset_name}");
        println!();
    }
    print_operation_inputs(operation_context.as_deref(), operation_guidance.as_deref());
    print_lifecycle(&fields);
    0
}

fn create(options: &Options, resolved: &root::ResolvedRoot, cwd: &Path) -> i32 {
    let preset = match presets::choose_preset_for_new_change(
        options.preset.as_deref(),
        options.schema.as_deref(),
        &resolved.path,
    ) {
        Ok(preset) => preset,
        Err(error) => return fail_preset_with_root(options, &error, resolved),
    };
    if options.preset.is_none()
        && let Some(schema) = options.schema.as_deref().filter(|value| !value.is_empty())
    {
        let available = view::list_schema_names(&resolved.path);
        if !available.iter().any(|name| name == schema) {
            let message = format!(
                "Schema '{schema}' not found. Available schemas:\n  {}",
                available.join("\n  ")
            );
            return fail_create_status(options, resolved, "change_error", &message, None, None);
        }
    }
    let read = project_config::read_config(&resolved.path);
    print_warnings(&read.warnings);
    let combined = presets::combine_settings(preset.as_ref(), &read.config);
    let fields =
        project_config::operation_lifecycle_with_preset(resolved, "create", cwd, preset.as_ref());
    let operation_context = combined
        .context
        .filter(|context| !context.trim().is_empty());
    let preset_name = preset.as_ref().map(|value| value.name.clone());
    if options.json {
        println!(
            "{}",
            serde_json::to_string_pretty(&CreateOut {
                preset: preset_name,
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
    if let Some(preset_name) = preset_name {
        println!("Preset: {preset_name}");
        println!();
    }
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
        preset: None,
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
            "--preset" => {
                if index + 1 >= args.len() {
                    eprintln!("error: option '--preset <name>' argument missing");
                    return Err(1);
                }
                options.preset = Some(args[index + 1].clone());
                index += 1;
            }
            value if value.starts_with("--preset=") => {
                options.preset = Some(value["--preset=".len()..].to_owned());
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
                    "Usage: pentapro compat openspec instructions [artifact] --change <id> [--preset <name>] [--json]"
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
        binding: resolved.binding.as_deref(),
    }
}

#[derive(Serialize)]
struct RootStatusPayload<'a> {
    root: RootOut<'a>,
    status: Vec<StatusEntry>,
}

#[derive(Serialize)]
struct NullRootStatusPayload {
    root: Option<()>,
    status: Vec<StatusEntry>,
}

fn status_entry(error: &root::RootError) -> StatusEntry {
    root::root_error_entry(error)
}

fn fail_root(options: &Options, error: &root::RootError) -> i32 {
    if options.json {
        println!(
            "{}",
            serde_json::to_string_pretty(&StatusPayload {
                status: vec![status_entry(error)],
            })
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
            serde_json::to_string_pretty(&NullRootStatusPayload {
                root: None,
                status: vec![status_entry(error)],
            })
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

fn fail_change_error(options: &Options, error: &ChangeLoadError) -> i32 {
    if options.json {
        println!(
            "{}",
            serde_json::to_string_pretty(&StatusPayload {
                status: vec![error.status_value()],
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

fn fail_preset(options: &Options, error: &PresetError) -> i32 {
    if options.json {
        println!(
            "{}",
            serde_json::to_string_pretty(&StatusPayload {
                status: vec![error.diagnostic()],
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

fn fail_preset_with_root(
    options: &Options,
    error: &PresetError,
    resolved: &root::ResolvedRoot,
) -> i32 {
    if options.json {
        println!(
            "{}",
            serde_json::to_string_pretty(&RootStatusPayload {
                root: root_out(resolved),
                status: vec![error.diagnostic()],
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

#[allow(clippy::too_many_arguments)]
fn fail_create_status(
    options: &Options,
    resolved: &root::ResolvedRoot,
    code: &str,
    message: &str,
    target: Option<&str>,
    fix: Option<&str>,
) -> i32 {
    if options.json {
        println!(
            "{}",
            serde_json::to_string_pretty(&RootStatusPayload {
                root: root_out(resolved),
                status: vec![StatusEntry::error(
                    code,
                    message,
                    target.map(str::to_owned),
                    fix.map(str::to_owned),
                    None,
                )],
            })
            .unwrap()
        );
    } else {
        eprintln!("\u{1b}[31m\u{2716}\u{1b}[39m Error: {message}");
        if let Some(fix) = fix {
            eprintln!("Fix: {fix}");
        }
    }
    1
}

fn fail_code(
    options: &Options,
    code: &str,
    message: &str,
    target: Option<&str>,
    fix: Option<&str>,
) -> i32 {
    if options.json {
        println!(
            "{}",
            serde_json::to_string_pretty(&StatusPayload {
                status: vec![StatusEntry::error(
                    code,
                    message,
                    target.map(str::to_owned),
                    fix.map(str::to_owned),
                    None,
                )],
            })
            .unwrap()
        );
    } else {
        eprintln!("\u{1b}[31m\u{2716}\u{1b}[39m Error: {message}");
        if let Some(fix) = fix {
            eprintln!("Fix: {fix}");
        }
    }
    1
}

fn fail(options: &Options, message: &str) -> i32 {
    if options.json {
        println!(
            "{}",
            serde_json::to_string_pretty(&StatusPayload {
                status: vec![StatusEntry::error(
                    "instructions_error",
                    message,
                    None,
                    None,
                    None,
                )],
            })
            .unwrap()
        );
    } else {
        eprintln!("\u{1b}[31m\u{2716}\u{1b}[39m Error: {message}");
    }
    1
}
