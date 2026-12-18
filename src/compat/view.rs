//! Static `openspec view` dashboard.
//!
//! The pinned baseline renders one document and exits; there is no TUI, stdin
//! loop, JSON mode or refresh. Discovery, classification, ordering and the
//! schema/artifact subset follow the pinned `view`, `spec-discovery`,
//! `task-progress` and `artifact-graph` sources. Filesystem and terminal access
//! stay at this edge; the formatting helpers are pure.

use super::{
    env,
    presets::{self, Preset, PresetError},
    root, yaml,
};
use crate::spec_parser;
use std::{
    collections::BTreeSet,
    fs,
    io::{self, IsTerminal, Write},
    path::{Path, PathBuf},
};

const RULE: &str = "════════════════════════════════════════════════════════════";
const SECTION_RULE: &str = "────────────────────────────────────────────────────────────";
const FOOTER: &str = "Use openspec list --changes or openspec list --specs for detailed views";

const BOLD: &str = "1";
const DIM: &str = "2";
const GRAY: &str = "90";
const RED: &str = "31";
const GREEN: &str = "32";
const YELLOW: &str = "33";
const BLUE: &str = "34";
const MAGENTA: &str = "35";
const CYAN: &str = "36";
const WHITE: &str = "37";

struct ViewOptions {
    store: Option<String>,
    store_path: Option<String>,
    no_color: bool,
}

enum Parsed {
    Options(ViewOptions),
    Help,
    Error(String),
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct TaskProgress {
    total: usize,
    completed: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ArtifactState {
    Done,
    Ready,
    Skipped,
    Blocked,
}

#[derive(Debug, Clone)]
pub(crate) struct WorkflowStatus {
    pub(crate) schema: String,
    pub(crate) artifacts: Vec<(String, ArtifactState)>,
}

#[derive(Debug)]
struct ActiveChange {
    name: String,
    progress: TaskProgress,
    workflow: Option<WorkflowStatus>,
}

#[derive(Debug, Default)]
struct Dashboard {
    draft: Vec<String>,
    active: Vec<ActiveChange>,
    completed: Vec<String>,
    specs: Vec<SpecEntry>,
}

#[derive(Debug)]
struct SpecEntry {
    name: String,
    requirement_count: usize,
}

#[derive(Debug, Clone)]
pub(crate) struct Artifact {
    pub(crate) id: String,
    pub(crate) generates: String,
    pub(crate) requires: Vec<String>,
    pub(crate) template: String,
    pub(crate) description: String,
    pub(crate) instruction: String,
}

#[derive(Debug, Clone)]
pub(crate) struct Schema {
    pub(crate) description: String,
    pub(crate) artifacts: Vec<Artifact>,
    pub(crate) tracks: Option<String>,
    pub(crate) apply_requires: Vec<String>,
}

#[derive(Debug, Clone)]
pub(crate) struct ChangeMetadata {
    pub(crate) schema: Option<String>,
    pub(crate) skip_specs: bool,
}

#[derive(Debug, Clone)]
pub(crate) struct ChangeLoadError {
    pub(crate) code: String,
    pub(crate) target: Option<String>,
    pub(crate) message: String,
    pub(crate) fix: Option<String>,
}

impl ChangeLoadError {
    pub(crate) fn new(code: &str, message: impl Into<String>) -> Self {
        Self {
            code: code.to_owned(),
            target: None,
            message: message.into(),
            fix: None,
        }
    }

    pub(crate) fn status_value(&self) -> crate::compat::diagnostic::StatusEntry {
        crate::compat::diagnostic::StatusEntry::error(
            self.code.clone(),
            self.message.clone(),
            self.target.clone(),
            self.fix.clone(),
            None,
        )
    }
}

impl From<String> for ChangeLoadError {
    fn from(message: String) -> Self {
        Self::new("change_error", message)
    }
}

impl From<PresetError> for ChangeLoadError {
    fn from(error: PresetError) -> Self {
        Self {
            code: error.code.to_owned(),
            target: error.target,
            message: error.message,
            fix: error.fix,
        }
    }
}

#[derive(Debug, Clone)]
pub(crate) struct ResolvedChange {
    pub(crate) schema_name: String,
    pub(crate) schema: Schema,
    pub(crate) schema_dir: PathBuf,
    pub(crate) preset: Option<Preset>,
    pub(crate) metadata: Option<ChangeMetadata>,
}

/// `compat openspec view [--store <id>] [--store-path <path>] [--no-color]`.
pub fn cli_view(args: &[String]) -> i32 {
    match parse_args(args) {
        Parsed::Help => {
            print_help();
            0
        }
        Parsed::Error(message) => {
            eprintln!("{message}");
            1
        }
        Parsed::Options(options) => {
            crate::compat::telemetry::begin_action("view", false);
            run(options)
        }
    }
}

fn parse_args(args: &[String]) -> Parsed {
    let mut options = ViewOptions {
        store: None,
        store_path: None,
        no_color: false,
    };
    let mut positionals = 0usize;
    let mut index = 0usize;
    while index < args.len() {
        let argument = args[index].as_str();
        match argument {
            "-h" | "--help" => return Parsed::Help,
            "--no-color" => options.no_color = true,
            "--store" => {
                index += 1;
                let Some(value) = args.get(index).filter(|value| !value.starts_with('-')) else {
                    return Parsed::Error("error: option '--store <id>' argument missing".into());
                };
                options.store = Some(value.clone());
            }
            "--store-path" => {
                index += 1;
                let Some(value) = args.get(index).filter(|value| !value.starts_with('-')) else {
                    return Parsed::Error(
                        "error: option '--store-path <path>' argument missing".into(),
                    );
                };
                options.store_path = Some(value.clone());
            }
            value if value.starts_with("--store=") => {
                options.store = Some(value["--store=".len()..].to_owned());
            }
            value if value.starts_with("--store-path=") => {
                options.store_path = Some(value["--store-path=".len()..].to_owned());
            }
            value if value.starts_with('-') => {
                return Parsed::Error(format!("error: unknown option '{value}'"));
            }
            _ => positionals += 1,
        }
        index += 1;
    }
    if positionals > 0 {
        return Parsed::Error(format!(
            "error: too many arguments for 'view'. Expected 0 arguments but got {positionals}."
        ));
    }
    Parsed::Options(options)
}

fn print_help() {
    println!("Usage: pentapro compat openspec view [options]");
    println!();
    println!("Display an interactive dashboard of specs and changes");
    println!();
    println!("Options:");
    println!("  --store <id>  Store id to use as the OpenSpec root (a store is a standalone");
    println!("                OpenSpec repo you've registered)");
    println!("  -h, --help    display help for command");
}

fn run(options: ViewOptions) -> i32 {
    let cwd = match std::env::current_dir() {
        Ok(cwd) => cwd,
        Err(_) => {
            eprintln!("✖ Error: unsupported filesystem error");
            return 1;
        }
    };
    let selector = root::Selector {
        store: options.store,
        store_path: options.store_path,
    };
    let context = root::Context::host();
    let resolved = match root::resolve(&selector, &cwd, true, &context) {
        Ok(resolved) => resolved,
        Err(error) => {
            eprintln!("✖ Error: {}", error.message);
            if !error.fix.is_empty() {
                eprintln!("Fix: {}", error.fix);
            }
            return 1;
        }
    };
    root::emit_banner(&resolved, false);
    if let Err(error) = presets::prepare_for_root(&resolved, &cwd, false) {
        eprintln!("✖ Error: {}", error.message);
        if let Some(fix) = &error.fix {
            eprintln!("Fix: {fix}");
        }
        return 1;
    }

    let color = !options.no_color && io::stdout().is_terminal();
    let openspec = resolved.path.join("openspec");
    if !openspec.exists() {
        eprintln!("{}", paint(RED, "No openspec directory found", color));
        return 1;
    }

    let mut header = String::new();
    write_header(&mut header, color);
    print!("{header}");
    let _ = io::stdout().flush();

    let dashboard = match collect_dashboard(&resolved.path, color) {
        Ok(dashboard) => dashboard,
        Err(message) => {
            eprintln!("✖ Error: {message}");
            return 1;
        }
    };

    let mut body = String::new();
    write_body(&mut body, &dashboard, color);
    if color {
        let mut plain = String::new();
        write_header(&mut plain, false);
        write_body(&mut plain, &dashboard, false);
        match crate::compat::tui::run(&plain) {
            Ok(()) => return 0,
            Err(_) => {
                print!("{body}");
                let _ = io::stdout().flush();
                return 0;
            }
        }
    }
    print!("{body}");
    let _ = io::stdout().flush();
    0
}

fn write_header(out: &mut String, color: bool) {
    out.push('\n');
    out.push_str(&paint(BOLD, "OpenSpec Dashboard", color));
    out.push('\n');
    out.push('\n');
    out.push_str(RULE);
    out.push('\n');
}

fn write_body(out: &mut String, dashboard: &Dashboard, color: bool) {
    let total_specs = dashboard.specs.len();
    let total_requirements: usize = dashboard
        .specs
        .iter()
        .map(|spec| spec.requirement_count)
        .sum();
    let total_tasks: usize = dashboard.active.iter().map(|c| c.progress.total).sum();
    let completed_tasks: usize = dashboard.active.iter().map(|c| c.progress.completed).sum();

    out.push_str(&paint(BOLD, "Summary:", color));
    out.push('\n');
    out.push_str("  ");
    out.push_str(&paint(CYAN, "●", color));
    out.push_str(" Specifications: ");
    out.push_str(&paint(BOLD, &total_specs.to_string(), color));
    out.push_str(" specs, ");
    out.push_str(&paint(BOLD, &total_requirements.to_string(), color));
    out.push_str(" requirements");
    out.push('\n');
    if !dashboard.draft.is_empty() {
        out.push_str("  ");
        out.push_str(&paint(GRAY, "●", color));
        out.push_str(" Draft Changes: ");
        out.push_str(&paint(BOLD, &dashboard.draft.len().to_string(), color));
        out.push('\n');
    }
    out.push_str("  ");
    out.push_str(&paint(YELLOW, "●", color));
    out.push_str(" Active Changes: ");
    out.push_str(&paint(BOLD, &dashboard.active.len().to_string(), color));
    out.push_str(" in progress");
    out.push('\n');
    out.push_str("  ");
    out.push_str(&paint(GREEN, "●", color));
    out.push_str(" Completed Changes: ");
    out.push_str(&paint(BOLD, &dashboard.completed.len().to_string(), color));
    out.push('\n');
    if total_tasks > 0 {
        let percentage = ((completed_tasks as f64 / total_tasks as f64) * 100.0).round() as i64;
        out.push_str("  ");
        out.push_str(&paint(MAGENTA, "●", color));
        out.push_str(" Task Progress: ");
        out.push_str(&paint(
            BOLD,
            &format!("{completed_tasks}/{total_tasks}"),
            color,
        ));
        out.push_str(&format!(" ({percentage}% complete)"));
        out.push('\n');
    }

    if !dashboard.draft.is_empty() {
        out.push('\n');
        out.push_str(&paint("1;90", "Draft Changes", color));
        out.push('\n');
        out.push_str(SECTION_RULE);
        out.push('\n');
        for change in &dashboard.draft {
            out.push_str("  ");
            out.push_str(&paint(GRAY, "○", color));
            out.push(' ');
            out.push_str(change);
            out.push('\n');
        }
    }

    if !dashboard.active.is_empty() {
        out.push('\n');
        out.push_str(&paint("1;36", "Active Changes", color));
        out.push('\n');
        out.push_str(SECTION_RULE);
        out.push('\n');
        let width = active_name_width(&dashboard.active);
        for change in &dashboard.active {
            let bar = progress_bar(change.progress.completed, change.progress.total, color);
            let percentage = if change.progress.total > 0 {
                ((change.progress.completed as f64 / change.progress.total as f64) * 100.0).round()
                    as i64
            } else {
                0
            };
            out.push_str("  ");
            out.push_str(&paint(YELLOW, "◉", color));
            out.push(' ');
            out.push_str(&paint(BOLD, &pad_end(&change.name, width), color));
            out.push(' ');
            out.push_str(&bar);
            out.push(' ');
            out.push_str(&paint(DIM, &format!("{percentage}%"), color));
            out.push('\n');
            if let Some(workflow) = &change.workflow {
                out.push_str("    ");
                out.push_str(&paint(
                    DIM,
                    &format!("└─ [{}]", sanitize_workflow_text(&workflow.schema)),
                    color,
                ));
                out.push(' ');
                for (index, (id, state)) in workflow.artifacts.iter().enumerate() {
                    if index > 0 {
                        out.push(' ');
                    }
                    out.push_str(&format_artifact(id, *state, color));
                }
                out.push('\n');
            }
        }
    }

    if !dashboard.completed.is_empty() {
        out.push('\n');
        out.push_str(&paint("1;32", "Completed Changes", color));
        out.push('\n');
        out.push_str(SECTION_RULE);
        out.push('\n');
        for change in &dashboard.completed {
            out.push_str("  ");
            out.push_str(&paint(GREEN, "✓", color));
            out.push(' ');
            out.push_str(change);
            out.push('\n');
        }
    }

    if !dashboard.specs.is_empty() {
        out.push('\n');
        out.push_str(&paint("1;34", "Specifications", color));
        out.push('\n');
        out.push_str(SECTION_RULE);
        out.push('\n');
        for spec in &dashboard.specs {
            let label = if spec.requirement_count == 1 {
                "1 requirement".to_owned()
            } else {
                format!("{} requirements", spec.requirement_count)
            };
            out.push_str("  ");
            out.push_str(&paint(BLUE, "▪", color));
            out.push(' ');
            out.push_str(&paint(BOLD, &pad_end(&spec.name, 30), color));
            out.push(' ');
            out.push_str(&paint(DIM, &label, color));
            out.push('\n');
        }
    }

    out.push('\n');
    out.push_str(RULE);
    out.push('\n');
    out.push('\n');
    out.push_str(&footer(color));
    out.push('\n');
}

fn footer(color: bool) -> String {
    if !color {
        return FOOTER.to_owned();
    }
    format!(
        "\x1b[2mUse \x1b[{WHITE}mopenspec list --changes\x1b[0m\x1b[2m or \x1b[{WHITE}mopenspec list --specs\x1b[0m\x1b[2m for detailed views\x1b[0m"
    )
}

fn paint(code: &str, text: &str, color: bool) -> String {
    if color {
        format!("\x1b[{code}m{text}\x1b[0m")
    } else {
        text.to_owned()
    }
}

fn format_artifact(id: &str, state: ArtifactState, color: bool) -> String {
    let id = sanitize_workflow_text(id);
    match state {
        ArtifactState::Done => format!("{id}{}", paint(GREEN, "✓", color)),
        ArtifactState::Ready => format!("{id}{}", paint(CYAN, "→", color)),
        ArtifactState::Skipped => paint(DIM, &format!("{id} (skipped)"), color),
        ArtifactState::Blocked => paint(DIM, &id, color),
    }
}

fn progress_bar(completed: usize, total: usize, color: bool) -> String {
    let width = 20;
    if total == 0 {
        return paint(DIM, &"─".repeat(width), color);
    }
    let filled = ((completed as f64 / total as f64) * width as f64).round() as usize;
    let empty = width.saturating_sub(filled);
    format!(
        "[{}{}]",
        paint(GREEN, &"█".repeat(filled), color),
        paint(DIM, &"░".repeat(empty), color)
    )
}

fn active_name_width(changes: &[ActiveChange]) -> usize {
    let longest = changes
        .iter()
        .map(|change| utf16_len(&change.name))
        .max()
        .unwrap_or(0);
    longest.clamp(30, 48)
}

fn utf16_len(value: &str) -> usize {
    value.encode_utf16().count()
}

fn pad_end(value: &str, width: usize) -> String {
    let length = utf16_len(value);
    if length >= width {
        return value.to_owned();
    }
    let mut padded = value.to_owned();
    padded.push_str(&" ".repeat(width - length));
    padded
}

fn sanitize_workflow_text(value: &str) -> String {
    value
        .chars()
        .map(|character| {
            if matches!(character, '\u{0000}'..='\u{001f}' | '\u{007f}'..='\u{009f}') {
                '?'
            } else {
                character
            }
        })
        .collect()
}

fn collect_dashboard(project_root: &Path, color: bool) -> Result<Dashboard, String> {
    let openspec = project_root.join("openspec");
    let changes_dir = openspec.join("changes");
    let specs_dir = openspec.join("specs");

    let mut dashboard = Dashboard::default();
    let mut changes = Vec::new();
    match fs::read_dir(&changes_dir) {
        Ok(entries) => {
            for entry in entries {
                let entry = entry.map_err(|error| error.to_string())?;
                let file_type = entry.file_type().map_err(|error| error.to_string())?;
                let name = entry.file_name().to_string_lossy().into_owned();
                if file_type.is_dir() && name != "archive" {
                    changes.push(name);
                }
            }
        }
        Err(error) if error.kind() == io::ErrorKind::NotFound => {}
        Err(error) => return Err(error.to_string()),
    }

    for name in changes {
        let change_dir = changes_dir.join(&name);
        let progress = task_progress(&change_dir, project_root);
        if progress.total == 0 {
            dashboard.draft.push(name);
        } else if progress.completed == progress.total {
            dashboard.completed.push(name);
        } else {
            let workflow = match workflow_status(&change_dir, project_root) {
                Ok(workflow) => Some(workflow),
                Err(error) => {
                    let warning = sanitize_workflow_text(&format!(
                        "Could not load workflow status for \"{name}\": {}",
                        error.message
                    ));
                    eprintln!("{}", paint(YELLOW, &warning, color));
                    None
                }
            };
            dashboard.active.push(ActiveChange {
                name,
                progress,
                workflow,
            });
        }
    }

    dashboard
        .draft
        .sort_by(|left, right| compare_names(left, right));
    dashboard
        .completed
        .sort_by(|left, right| compare_names(left, right));
    dashboard.active.sort_by(|left, right| {
        let left_ratio = left.progress.completed as f64 / left.progress.total as f64;
        let right_ratio = right.progress.completed as f64 / right.progress.total as f64;
        left_ratio
            .partial_cmp(&right_ratio)
            .unwrap_or(std::cmp::Ordering::Equal)
            .then_with(|| compare_names(&left.name, &right.name))
    });

    dashboard.specs = discover_specs(&specs_dir)?;
    dashboard
        .specs
        .sort_by_key(|spec| std::cmp::Reverse(spec.requirement_count));
    Ok(dashboard)
}

fn compare_names(left: &str, right: &str) -> std::cmp::Ordering {
    let lower = |value: &str| -> String {
        value
            .chars()
            .map(|character| character.to_lowercase().next().unwrap_or(character))
            .collect()
    };
    lower(left).cmp(&lower(right)).then_with(|| left.cmp(right))
}

fn discover_specs(specs_dir: &Path) -> Result<Vec<SpecEntry>, String> {
    let mut discovered = Vec::new();
    let mut segments = Vec::new();
    let project = specs_dir
        .parent()
        .and_then(Path::parent)
        .unwrap_or(specs_dir);
    walk_specs(specs_dir, project, &mut segments, &mut discovered)?;
    discovered.sort_by(|left, right| left.0.cmp(&right.0));
    Ok(discovered
        .into_iter()
        .map(|(name, path)| SpecEntry {
            requirement_count: requirement_count(&path),
            name,
        })
        .collect())
}

fn walk_specs(
    directory: &Path,
    project: &Path,
    segments: &mut Vec<String>,
    discovered: &mut Vec<(String, PathBuf)>,
) -> Result<(), String> {
    let entries = match fs::read_dir(directory) {
        Ok(entries) => entries,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(()),
        Err(error) => return Err(error.to_string()),
    };
    for entry in entries {
        let entry = entry.map_err(|error| error.to_string())?;
        let name = entry.file_name().to_string_lossy().into_owned();
        if name.starts_with('.') {
            continue;
        }
        let file_type = entry.file_type().map_err(|error| error.to_string())?;
        if file_type.is_dir() {
            segments.push(name);
            let result = walk_specs(&entry.path(), project, segments, discovered);
            segments.pop();
            result?;
        } else if name == "spec.md" && !segments.is_empty() {
            let path = entry.path();
            let is_file = if file_type.is_file() {
                true
            } else if file_type.is_symlink() {
                fs::metadata(&path)
                    .map(|metadata| metadata.is_file())
                    .unwrap_or(false)
            } else {
                false
            };
            if is_file {
                let real = fs::canonicalize(&path).map_err(|error| error.to_string())?;
                let root = fs::canonicalize(project).unwrap_or_else(|_| project.to_path_buf());
                if !real.starts_with(&root) {
                    return Err(format!(
                        "Path is outside the allowed directory: {}",
                        path.display()
                    ));
                }
                discovered.push((segments.join("/"), path));
            }
        }
    }
    Ok(())
}

fn read_regular(path: &Path) -> Option<Vec<u8>> {
    fs::metadata(path)
        .ok()
        .filter(|metadata| metadata.is_file())
        .and_then(|_| fs::read(path).ok())
}

fn requirement_count(path: &Path) -> usize {
    let Some(bytes) = read_regular(path) else {
        return 0;
    };
    let content = String::from_utf8_lossy(&bytes);
    spec_parser::parse(&content)
        .map(|(_, requirements)| requirements.len())
        .unwrap_or(0)
}

pub(crate) fn task_progress_counts(change_dir: &Path, project_root: &Path) -> (usize, usize) {
    let progress = task_progress(change_dir, project_root);
    (progress.completed, progress.total)
}

fn task_progress(change_dir: &Path, project_root: &Path) -> TaskProgress {
    let generates = load_change_context(change_dir, project_root, None)
        .ok()
        .and_then(|resolved| {
            tracked_tasks_glob(&resolved.schema).map(|generates| generates.to_owned())
        });
    let mut files = generates
        .as_deref()
        .map(|generates| resolve_artifact_outputs(change_dir, generates))
        .unwrap_or_default();
    if files.is_empty() {
        files.push(change_dir.join("tasks.md"));
    }
    let mut total = 0;
    let mut completed = 0;
    for file in files {
        if let Some(bytes) = read_regular(&file) {
            let (file_total, file_completed) = count_tasks(&String::from_utf8_lossy(&bytes));
            total += file_total;
            completed += file_completed;
        }
    }
    TaskProgress { total, completed }
}

fn count_tasks(content: &str) -> (usize, usize) {
    let mut total = 0;
    let mut completed = 0;
    for line in content.split('\n') {
        if let Some(done) = task_line_done(line) {
            total += 1;
            if done {
                completed += 1;
            }
        }
    }
    (total, completed)
}

/// One task line, matching the pinned checkbox pattern's observable rule:
/// any list marker, one optional non-space marker, and a closing bracket that
/// does not continue a link bullet. Only `x`/`X` counts as done.
fn task_line_done(line: &str) -> Option<bool> {
    let line = line.trim_start_matches(spec_parser::js_space);
    let mut rest = line;
    if let Some(after) = rest.strip_prefix(['-', '*', '+']) {
        rest = after;
    } else {
        let digits = rest.bytes().take_while(u8::is_ascii_digit).count();
        if !(1..=9).contains(&digits) {
            return None;
        }
        rest = &rest[digits..];
        if !rest.starts_with(['.', ')']) {
            return None;
        }
        rest = &rest[1..];
    }
    rest = rest.trim_start_matches(spec_parser::js_space);
    let rest = rest.strip_prefix('[')?;
    let close = rest.find(']')?;
    let inside = &rest[..close];
    let after = rest[close + 1..].chars().next();
    let trimmed = inside.trim_matches(spec_parser::js_space);
    let marker = if trimmed.is_empty() {
        None
    } else if trimmed.chars().count() == 1 {
        trimmed.chars().next()
    } else {
        return None;
    };
    if marker.is_some() && matches!(after, Some('(' | '[')) {
        return None;
    }
    Some(marker.is_some_and(|marker| marker.eq_ignore_ascii_case(&'x')))
}

pub(crate) fn load_change_context(
    change_dir: &Path,
    project_root: &Path,
    explicit_schema: Option<&str>,
) -> Result<ResolvedChange, ChangeLoadError> {
    let preset = presets::load_change_preset(change_dir, project_root)?;
    let metadata = read_change_metadata(change_dir, project_root)?;
    let explicit = explicit_schema.filter(|value| !value.is_empty());
    let (schema_name, schema_dir) = if let Some(name) = explicit {
        let (dir, _) = resolve_schema_dir(name, project_root).map_err(ChangeLoadError::from)?;
        (name.to_owned(), dir)
    } else if let Some(preset) = &preset {
        (preset.schema.name.clone(), preset.schema.dir.clone())
    } else if let Some(schema) = metadata.as_ref().and_then(|meta| meta.schema.clone()) {
        let (dir, _) = resolve_schema_dir(&schema, project_root).map_err(ChangeLoadError::from)?;
        (schema, dir)
    } else {
        let schema = read_project_schema(project_root).unwrap_or_else(|| "spec-driven".to_owned());
        let (dir, _) = resolve_schema_dir(&schema, project_root).map_err(ChangeLoadError::from)?;
        (schema, dir)
    };
    let schema = load_schema_from_dir(&schema_dir)
        .map_err(|error| ChangeLoadError::new("change_error", error))?;
    Ok(ResolvedChange {
        schema_name,
        schema,
        schema_dir,
        preset,
        metadata,
    })
}

pub(crate) fn workflow_status_for(change_dir: &Path, resolved: &ResolvedChange) -> WorkflowStatus {
    let schema = &resolved.schema;
    let mut completed = BTreeSet::new();
    for artifact in &schema.artifacts {
        if !resolve_artifact_outputs(change_dir, &artifact.generates).is_empty() {
            completed.insert(artifact.id.clone());
        }
    }
    let mut skipped = BTreeSet::new();
    if resolved
        .metadata
        .as_ref()
        .is_some_and(|metadata| metadata.skip_specs)
    {
        for artifact in &schema.artifacts {
            if is_specs_artifact_path(&artifact.generates) && !completed.contains(&artifact.id) {
                completed.insert(artifact.id.clone());
                skipped.insert(artifact.id.clone());
            }
        }
    }
    let artifacts = schema
        .artifacts
        .iter()
        .map(|artifact| {
            let state = if skipped.contains(&artifact.id) {
                ArtifactState::Skipped
            } else if completed.contains(&artifact.id) {
                ArtifactState::Done
            } else if artifact
                .requires
                .iter()
                .all(|required| completed.contains(required))
            {
                ArtifactState::Ready
            } else {
                ArtifactState::Blocked
            };
            (artifact.id.clone(), state)
        })
        .collect();
    WorkflowStatus {
        schema: resolved.schema_name.clone(),
        artifacts,
    }
}

pub(crate) fn workflow_status(
    change_dir: &Path,
    project_root: &Path,
) -> Result<WorkflowStatus, ChangeLoadError> {
    let resolved = load_change_context(change_dir, project_root, None)?;
    Ok(workflow_status_for(change_dir, &resolved))
}

pub(crate) fn read_project_schema(project_root: &Path) -> Option<String> {
    let openspec = project_root.join("openspec");
    let yaml_path = openspec.join("config.yaml");
    let path = if yaml_path.exists() {
        yaml_path
    } else {
        let yml_path = openspec.join("config.yml");
        if yml_path.exists() {
            yml_path
        } else {
            return None;
        }
    };
    let bytes = read_regular(&path)?;
    let document = yaml::load_optional_document(&String::from_utf8_lossy(&bytes)).ok()??;
    let mapping = yaml::mapping_node(document.root())?;
    let value = yaml::get(mapping, "schema")?.as_str()?;
    (!value.is_empty()).then(|| value.to_owned())
}

fn read_change_metadata(
    change_dir: &Path,
    project_root: &Path,
) -> Result<Option<ChangeMetadata>, ChangeLoadError> {
    let path = change_dir.join(".openspec.yaml");
    if !path.exists() {
        return Ok(None);
    }
    let error = |message: String| ChangeLoadError::new("change_error", message);
    let bytes = read_regular(&path)
        .ok_or_else(|| error("Failed to read metadata: not a regular file".to_owned()))?;
    let source = String::from_utf8_lossy(&bytes);
    let document = yaml::load_optional_document(&source)
        .map_err(|parse| error(format!("Invalid YAML in metadata file: {}", parse.detail())))?;
    let Some(document) = document else {
        return Err(error(
            "Invalid metadata: expected an object with a schema or preset".to_owned(),
        ));
    };
    let Some(mapping) = yaml::mapping_node(document.root()) else {
        return Err(error(
            "Invalid metadata: expected an object with a schema or preset".to_owned(),
        ));
    };
    let schema = match yaml::get(mapping, "schema") {
        Some(value) => Some(
            value
                .as_str()
                .filter(|value| !value.is_empty())
                .ok_or_else(|| {
                    error("Invalid metadata: schema must be a non-empty string".to_owned())
                })?
                .to_owned(),
        ),
        None => None,
    };
    let preset = match yaml::get(mapping, "preset") {
        Some(value) => Some(
            value
                .as_str()
                .filter(|value| !value.is_empty())
                .ok_or_else(|| {
                    error("Invalid metadata: preset must be a non-empty string".to_owned())
                })?
                .to_owned(),
        ),
        None => None,
    };
    if schema.is_none() && preset.is_none() {
        return Err(error("Invalid metadata: schema is required".to_owned()));
    }
    if let Some(value) = yaml::get(mapping, "skip_specs")
        && value.as_bool().is_none()
    {
        return Err(error(
            "Invalid metadata: skip_specs must be a boolean".to_owned(),
        ));
    }
    if let Some(value) = yaml::get(mapping, "retire_capabilities")
        && value.as_bool().is_none()
    {
        return Err(error(
            "Invalid metadata: retire_capabilities must be a boolean".to_owned(),
        ));
    }
    if let Some(value) = yaml::get(mapping, "created") {
        let text = value
            .as_str()
            .ok_or_else(|| error("Invalid metadata: created must be a string".to_owned()))?;
        if !is_date(text) {
            return Err(error(
                "Invalid metadata: created must be YYYY-MM-DD format".to_owned(),
            ));
        }
    }
    if let Some(value) = yaml::get(mapping, "goal")
        && value.as_str().is_none_or(str::is_empty)
    {
        return Err(error(
            "Invalid metadata: goal must be a non-empty string".to_owned(),
        ));
    }
    if let Some(value) = yaml::get(mapping, "affected_areas") {
        let areas = value
            .as_vec()
            .ok_or_else(|| error("Invalid metadata: affected_areas must be an array".to_owned()))?;
        if areas
            .iter()
            .any(|area| area.as_str().is_none_or(str::is_empty))
        {
            return Err(error(
                "Invalid metadata: affected_areas must contain non-empty strings".to_owned(),
            ));
        }
    }
    if let Some(value) = yaml::get(mapping, "initiative") {
        let initiative = value
            .as_mapping()
            .ok_or_else(|| error("Invalid metadata: initiative must be a mapping".to_owned()))?;
        for key in initiative.keys() {
            let Some(name) = key.as_str() else {
                return Err(error(
                    "Invalid metadata: initiative has a non-string key".to_owned(),
                ));
            };
            if !matches!(name, "store" | "id") {
                return Err(error(format!(
                    "Invalid metadata: initiative has an unrecognized key '{name}'"
                )));
            }
        }
        for key in ["store", "id"] {
            let value = yaml::get(initiative, key)
                .ok_or_else(|| error(format!("Invalid metadata: initiative is missing '{key}'")))?;
            let text = value.as_str().ok_or_else(|| {
                error(format!(
                    "Invalid metadata: initiative '{key}' must be a string"
                ))
            })?;
            if !is_kebab_id(text) {
                return Err(error(format!(
                    "Invalid metadata: initiative '{key}' must be kebab-case"
                )));
            }
        }
    }
    if preset.is_none()
        && let Some(schema_name) = &schema
    {
        let available = list_schema_names(project_root);
        if !available.contains(schema_name) {
            return Err(error(format!(
                "Unknown schema '{schema_name}'. Available: {}",
                available.join(", ")
            )));
        }
    }
    let skip_specs = yaml::get(mapping, "skip_specs")
        .and_then(|value| value.as_bool())
        .unwrap_or(false);
    Ok(Some(ChangeMetadata { schema, skip_specs }))
}

fn is_date(value: &str) -> bool {
    let bytes = value.as_bytes();
    bytes.len() == 10
        && bytes[4] == b'-'
        && bytes[7] == b'-'
        && bytes[..4].iter().all(u8::is_ascii_digit)
        && bytes[5..7].iter().all(u8::is_ascii_digit)
        && bytes[8..].iter().all(u8::is_ascii_digit)
}

fn is_kebab_id(value: &str) -> bool {
    !value.is_empty()
        && !value.starts_with('-')
        && !value.ends_with('-')
        && !value.contains("--")
        && value
            .bytes()
            .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-')
}

pub(crate) fn list_schema_names(project_root: &Path) -> Vec<String> {
    let mut names = BTreeSet::new();
    names.insert("spec-driven".to_owned());
    if let Some(data_dir) = env::global_data_dir(&env::Env::capture(), env::Platform::host()) {
        collect_schema_names(&data_dir.join("schemas"), &mut names);
    }
    collect_schema_names(&project_root.join("openspec").join("schemas"), &mut names);
    names.into_iter().collect()
}

fn collect_schema_names(directory: &Path, names: &mut BTreeSet<String>) {
    let Ok(entries) = fs::read_dir(directory) else {
        return;
    };
    for entry in entries.flatten() {
        let name = entry.file_name().to_string_lossy().into_owned();
        if is_owned_transient_schema_dir(&name) {
            continue;
        }
        let is_directory = entry
            .file_type()
            .map(|file_type| {
                if file_type.is_dir() {
                    true
                } else if file_type.is_symlink() {
                    fs::metadata(entry.path())
                        .map(|metadata| metadata.is_dir())
                        .unwrap_or(false)
                } else {
                    false
                }
            })
            .unwrap_or(false);
        if is_directory && entry.path().join("schema.yaml").exists() {
            names.insert(name);
        }
    }
}

fn is_owned_transient_schema_dir(name: &str) -> bool {
    name.starts_with(".fork-staging-")
        || name.contains(".fork-backup-")
        || name.starts_with(".init-staging-")
        || name.contains(".init-backup-")
}

pub(crate) fn resolve_schema(name: &str, project_root: &Path) -> Result<Schema, String> {
    let (dir, _) = resolve_schema_dir(name, project_root)?;
    load_schema_from_dir(&dir)
}

/// Resolves a schema's directory and origin (`project`, `user`, `built-in`).
pub(crate) fn resolve_schema_dir(
    name: &str,
    project_root: &Path,
) -> Result<(PathBuf, &'static str), String> {
    let normalized = name
        .strip_suffix(".yaml")
        .or_else(|| name.strip_suffix(".yml"))
        .unwrap_or(name);
    if !is_schema_name(normalized) {
        return Err(not_found_schema(normalized, project_root));
    }
    let project_dir = project_root
        .join("openspec")
        .join("schemas")
        .join(normalized);
    if schema_candidate(&project_root.join("openspec").join("schemas"), normalized).is_some() {
        return Ok((project_dir, "project"));
    }
    if let Some(data_dir) = env::global_data_dir(&env::Env::capture(), env::Platform::host()) {
        let user_dir = data_dir.join("schemas").join(normalized);
        if schema_candidate(&data_dir.join("schemas"), normalized).is_some() {
            return Ok((user_dir, "user"));
        }
    }
    if normalized == "spec-driven" {
        return Ok((
            PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("src/compat/schema/assets/spec-driven"),
            "built-in",
        ));
    }
    Err(not_found_schema(normalized, project_root))
}

fn is_schema_name(name: &str) -> bool {
    !name.is_empty()
        && name != "."
        && name != ".."
        && !name.contains(['/', '\\'])
        && !name.starts_with("..")
}

fn schema_candidate(base: &Path, name: &str) -> Option<PathBuf> {
    let directory = base.join(name);
    let path = directory.join("schema.yaml");
    fs::metadata(&path)
        .is_ok_and(|metadata| metadata.is_file())
        .then_some(path)
}

pub(crate) fn load_schema_from_dir(directory: &Path) -> Result<Schema, String> {
    load_schema_file(&directory.join("schema.yaml"))
}

fn load_schema_file(path: &Path) -> Result<Schema, String> {
    let bytes = read_regular(path).ok_or_else(|| {
        format!(
            "Failed to read schema at '{}': not a regular file",
            path.display()
        )
    })?;
    parse_schema(&String::from_utf8_lossy(&bytes))
        .map_err(|error| format!("Invalid schema at '{}': {error}", path.display()))
}

fn not_found_schema(name: &str, project_root: &Path) -> String {
    format!(
        "Schema '{name}' not found. Available schemas: {}",
        list_schema_names(project_root).join(", ")
    )
}

fn parse_schema(source: &str) -> Result<Schema, String> {
    let document = yaml::load_single_document(source)
        .map_err(|error| format!("Failed to parse schema: {}", error.detail()))?;
    let mapping = yaml::mapping_node(document.root())
        .ok_or_else(|| "Invalid schema: schema must be a mapping".to_owned())?;
    yaml::get(mapping, "name")
        .and_then(|node| node.as_str())
        .filter(|value| !value.is_empty())
        .ok_or_else(|| "Invalid schema: name is required".to_owned())?;
    let description = yaml::get(mapping, "description")
        .and_then(|node| node.as_str())
        .unwrap_or("")
        .to_owned();
    let version = yaml::get(mapping, "version")
        .and_then(|node| node.as_integer())
        .ok_or_else(|| "Invalid schema: version must be an integer".to_owned())?;
    if version <= 0 {
        return Err("Invalid schema: version must be a positive integer".to_owned());
    }
    let nodes = yaml::get(mapping, "artifacts")
        .and_then(|node| yaml::sequence_node(node))
        .ok_or_else(|| "Invalid schema: at least one artifact required".to_owned())?;
    if nodes.is_empty() {
        return Err("Invalid schema: at least one artifact required".to_owned());
    }
    let mut artifacts = Vec::new();
    let mut apply_requires = Vec::new();
    for node in nodes {
        let artifact = node
            .as_mapping()
            .ok_or_else(|| "Invalid schema: artifact must be a mapping".to_owned())?;
        let id = yaml::get(artifact, "id")
            .and_then(|node| node.as_str())
            .filter(|value| !value.is_empty())
            .ok_or_else(|| "Invalid schema: artifact id is required".to_owned())?
            .to_owned();
        let generates = yaml::get(artifact, "generates")
            .and_then(|node| node.as_str())
            .filter(|value| !value.is_empty())
            .ok_or_else(|| format!("Invalid schema: generates is required for artifact '{id}'"))?
            .to_owned();
        if !is_relative_path(&generates) {
            return Err(format!(
                "Invalid schema: generates for artifact '{id}' must be a relative path inside its allowed directory"
            ));
        }
        yaml::get(artifact, "description")
            .and_then(|node| node.as_str())
            .ok_or_else(|| {
                format!("Invalid schema: description is required for artifact '{id}'")
            })?;
        let template = yaml::get(artifact, "template")
            .and_then(|node| node.as_str())
            .filter(|value| !value.is_empty())
            .ok_or_else(|| format!("Invalid schema: template is required for artifact '{id}'"))?;
        if !is_relative_path(template) {
            return Err(format!(
                "Invalid schema: template for artifact '{id}' must be a relative path inside its allowed directory"
            ));
        }
        let description = yaml::get(artifact, "description")
            .and_then(|node| node.as_str())
            .unwrap_or("")
            .to_owned();
        let instruction = yaml::get(artifact, "instruction")
            .and_then(|node| node.as_str())
            .unwrap_or("")
            .to_owned();
        let requires = match yaml::get(artifact, "requires") {
            Some(value) => value
                .as_vec()
                .ok_or_else(|| {
                    format!("Invalid schema: requires for artifact '{id}' must be a sequence")
                })?
                .iter()
                .map(|entry| {
                    entry.as_str().map(str::to_owned).ok_or_else(|| {
                        format!("Invalid schema: requires for artifact '{id}' must contain strings")
                    })
                })
                .collect::<Result<Vec<_>, _>>()?,
            None => Vec::new(),
        };
        artifacts.push(Artifact {
            id,
            generates,
            requires,
            template: template.to_owned(),
            description,
            instruction,
        });
    }

    let mut seen = BTreeSet::new();
    for artifact in &artifacts {
        if !seen.insert(artifact.id.as_str()) {
            return Err(format!(
                "Invalid schema: Duplicate artifact ID: {}",
                artifact.id
            ));
        }
    }
    let ids: BTreeSet<&str> = artifacts
        .iter()
        .map(|artifact| artifact.id.as_str())
        .collect();
    for artifact in &artifacts {
        for required in &artifact.requires {
            if !ids.contains(required.as_str()) {
                return Err(format!(
                    "Invalid schema: Invalid dependency reference in artifact '{}': '{}' does not exist",
                    artifact.id, required
                ));
            }
        }
    }

    let mut tracks = None;
    if let Some(apply) = yaml::get(mapping, "apply") {
        let apply = apply
            .as_mapping()
            .ok_or_else(|| "Invalid schema: apply must be a mapping".to_owned())?;
        let requires = yaml::get(apply, "requires")
            .and_then(|node| yaml::sequence_node(node))
            .ok_or_else(|| {
                "Invalid schema: apply.requires must declare at least one artifact".to_owned()
            })?;
        if requires.is_empty() {
            return Err(
                "Invalid schema: apply.requires must declare at least one artifact".to_owned(),
            );
        }
        apply_requires = requires
            .iter()
            .filter_map(|node| node.as_str().map(str::to_owned))
            .collect();
        for required in requires {
            let required = required
                .as_str()
                .ok_or_else(|| "Invalid schema: apply.requires must contain strings".to_owned())?;
            if !ids.contains(required) {
                return Err(format!(
                    "Invalid schema: Invalid apply.requires reference: '{required}' does not exist"
                ));
            }
        }
        if let Some(value) = yaml::get(apply, "tracks") {
            if value.as_str().is_none() && !value.is_null() {
                return Err("Invalid schema: apply.tracks must be a string or null".to_owned());
            }
            tracks = value.as_str().map(str::to_owned);
        }
    }

    if has_cycle(&artifacts) {
        return Err("Invalid schema: Cyclic dependency detected".to_owned());
    }

    Ok(Schema {
        description,
        artifacts,
        tracks,
        apply_requires,
    })
}

fn is_relative_path(value: &str) -> bool {
    if value.is_empty() || value.contains('\0') {
        return false;
    }
    let bytes = value.as_bytes();
    let drive_path = bytes.len() >= 2 && bytes[0].is_ascii_alphabetic() && bytes[1] == b':';
    !Path::new(value).is_absolute()
        && !value.split(['/', '\\']).any(|segment| segment == "..")
        && !value.starts_with('/')
        && !value.starts_with('\\')
        && !drive_path
}

fn has_cycle(artifacts: &[Artifact]) -> bool {
    fn visit<'a>(
        id: &'a str,
        artifacts: &'a [Artifact],
        visiting: &mut BTreeSet<&'a str>,
        visited: &mut BTreeSet<&'a str>,
    ) -> bool {
        if visiting.contains(id) {
            return true;
        }
        if !visited.insert(id) {
            return false;
        }
        visiting.insert(id);
        if let Some(artifact) = artifacts.iter().find(|artifact| artifact.id == id) {
            for required in &artifact.requires {
                if visit(required, artifacts, visiting, visited) {
                    return true;
                }
            }
        }
        visiting.remove(id);
        false
    }

    let mut visiting = BTreeSet::new();
    let mut visited = BTreeSet::new();
    artifacts
        .iter()
        .any(|artifact| visit(&artifact.id, artifacts, &mut visiting, &mut visited))
}

fn tracked_tasks_glob(schema: &Schema) -> Option<&str> {
    match &schema.tracks {
        Some(tracks) => schema
            .artifacts
            .iter()
            .find(|artifact| artifact.generates == *tracks)
            .map(|artifact| artifact.generates.as_str()),
        None => schema
            .artifacts
            .iter()
            .find(|artifact| artifact.id == "tasks")
            .map(|artifact| artifact.generates.as_str()),
    }
}

pub(crate) fn is_specs_artifact_path(generates: &str) -> bool {
    let normalized = generates.replace('\\', "/");
    if normalized.starts_with('/') {
        return false;
    }
    let trailing_slash = normalized.ends_with('/');
    let mut parts: Vec<&str> = Vec::new();
    for segment in normalized.split('/') {
        match segment {
            "" | "." => {}
            ".." => {
                if parts.last().is_some_and(|part| *part != "..") {
                    parts.pop();
                } else {
                    parts.push("..");
                }
            }
            other => parts.push(other),
        }
    }
    let joined = parts.join("/");
    if joined == "specs" && trailing_slash {
        true
    } else {
        joined.starts_with("specs/")
    }
}

pub(crate) fn resolve_artifact_outputs(change_dir: &Path, generates: &str) -> Vec<PathBuf> {
    let normalized = generates.replace('\\', "/");
    if !is_relative_path(&normalized) {
        return Vec::new();
    }
    if !is_glob_pattern(&normalized) {
        let path = change_dir.join(&normalized);
        return fs::metadata(&path)
            .map(|metadata| metadata.is_file())
            .unwrap_or(false)
            .then_some(path)
            .into_iter()
            .collect();
    }

    let patterns = expand_braces(&normalized);
    let mut files = Vec::new();
    collect_files(change_dir, change_dir, &mut files);
    let mut matches: Vec<PathBuf> = files
        .into_iter()
        .filter(|relative| {
            let relative = relative.replace('\\', "/");
            patterns
                .iter()
                .any(|pattern| glob_match(pattern, &relative))
        })
        .map(|relative| change_dir.join(relative))
        .collect();
    matches.sort();
    matches.dedup();
    matches
}

fn collect_files(root: &Path, directory: &Path, files: &mut Vec<String>) {
    let Ok(entries) = fs::read_dir(directory) else {
        return;
    };
    for entry in entries.flatten() {
        let name = entry.file_name().to_string_lossy().into_owned();
        if name.starts_with('.') {
            continue;
        }
        let Ok(file_type) = entry.file_type() else {
            continue;
        };
        let path = entry.path();
        if file_type.is_dir() {
            collect_files(root, &path, files);
        } else {
            let is_file = file_type.is_file()
                || (file_type.is_symlink()
                    && fs::metadata(&path)
                        .map(|metadata| metadata.is_file())
                        .unwrap_or(false));
            if is_file && let Ok(relative) = path.strip_prefix(root) {
                files.push(relative.to_string_lossy().replace('\\', "/"));
            }
        }
    }
}

fn is_glob_pattern(pattern: &str) -> bool {
    pattern.contains('*')
        || pattern.contains('?')
        || pattern.contains('[')
        || has_brace_expansion(pattern)
}

fn has_brace_expansion(pattern: &str) -> bool {
    let mut openings = Vec::new();
    for (index, character) in pattern.char_indices() {
        if character == '{' {
            openings.push(index);
        } else if character == '}'
            && let Some(open) = openings.pop()
        {
            let body = &pattern[open + 1..index];
            if body.contains(',') || body.contains("..") {
                return true;
            }
        }
    }
    false
}

fn expand_braces(pattern: &str) -> Vec<String> {
    const MAX_DEPTH: usize = 16;
    const MAX_PATTERNS: usize = 1024;
    fn expand(pattern: &str, depth: usize, output: &mut Vec<String>) {
        if depth > MAX_DEPTH || output.len() >= MAX_PATTERNS {
            return;
        }
        let Some((start, end)) = first_brace_group(pattern) else {
            if !output.iter().any(|existing| existing == pattern) {
                output.push(pattern.to_owned());
            }
            return;
        };
        let body = &pattern[start + 1..end];
        let alternatives: Vec<String> = if body.contains(',') {
            split_top_level(body, ',')
        } else if let Some((from, to)) = expand_range(body) {
            (from..=to).map(|value| value.to_string()).collect()
        } else {
            if !output.iter().any(|existing| existing == pattern) {
                output.push(pattern.to_owned());
            }
            return;
        };
        for alternative in alternatives {
            if output.len() >= MAX_PATTERNS {
                return;
            }
            let next = format!(
                "{}{}{}",
                &pattern[..start],
                alternative,
                &pattern[end + 1..]
            );
            expand(&next, depth + 1, output);
        }
    }
    let mut expanded = Vec::new();
    expand(pattern, 0, &mut expanded);
    expanded
}

fn first_brace_group(pattern: &str) -> Option<(usize, usize)> {
    let mut stack = Vec::new();
    for (index, character) in pattern.char_indices() {
        if character == '{' {
            stack.push(index);
        } else if character == '}'
            && let Some(open) = stack.pop()
        {
            let body = &pattern[open + 1..index];
            if body.contains(',') || body.contains("..") {
                return Some((open, index));
            }
        }
    }
    None
}

fn split_top_level(body: &str, separator: char) -> Vec<String> {
    let mut parts = Vec::new();
    let mut depth = 0usize;
    let mut current = String::new();
    for character in body.chars() {
        if character == '{' {
            depth += 1;
            current.push(character);
        } else if character == '}' {
            depth = depth.saturating_sub(1);
            current.push(character);
        } else if character == separator && depth == 0 {
            parts.push(std::mem::take(&mut current));
        } else {
            current.push(character);
        }
    }
    parts.push(current);
    parts
}

fn expand_range(body: &str) -> Option<(i64, i64)> {
    let (from, to) = body.split_once("..")?;
    let from: i64 = from.parse().ok()?;
    let to: i64 = to.parse().ok()?;
    Some((from, to))
}

fn glob_match(pattern: &str, path: &str) -> bool {
    let pattern: Vec<&str> = pattern.split('/').collect();
    let path: Vec<&str> = path.split('/').collect();
    match_segments(&pattern, &path)
}

fn match_segments(pattern: &[&str], path: &[&str]) -> bool {
    let Some((head, rest)) = pattern.split_first() else {
        return path.is_empty();
    };
    if *head == "**" {
        if match_segments(rest, path) {
            return true;
        }
        if let Some((_, tail)) = path.split_first() {
            return match_segments(pattern, tail);
        }
        return false;
    }
    let Some((part, tail)) = path.split_first() else {
        return false;
    };
    segment_match(head, part) && match_segments(rest, tail)
}

fn segment_match(pattern: &str, text: &str) -> bool {
    let pattern: Vec<char> = pattern.chars().collect();
    let text: Vec<char> = text.chars().collect();
    segment_match_chars(&pattern, &text)
}

fn segment_match_chars(pattern: &[char], text: &[char]) -> bool {
    let Some((head, rest)) = pattern.split_first() else {
        return text.is_empty();
    };
    match *head {
        '*' => {
            if segment_match_chars(rest, text) {
                return true;
            }
            match text.split_first() {
                Some((_, tail)) => segment_match_chars(pattern, tail),
                None => false,
            }
        }
        '?' => match text.split_first() {
            Some((_, tail)) => segment_match_chars(rest, tail),
            None => false,
        },
        '[' => {
            let Some((matched, consumed)) = match_class(rest, text.first().copied()) else {
                return text.split_first().is_some_and(|(character, tail)| {
                    *character == '[' && segment_match_chars(rest, tail)
                });
            };
            if !matched {
                return false;
            }
            segment_match_chars(&rest[consumed..], &text[1..])
        }
        character => match text.split_first() {
            Some((value, tail)) => *value == character && segment_match_chars(rest, tail),
            None => false,
        },
    }
}

fn match_class(pattern: &[char], value: Option<char>) -> Option<(bool, usize)> {
    let close = pattern.iter().position(|character| *character == ']')?;
    let mut body = &pattern[..close];
    let mut negate = false;
    if let Some((first, rest)) = body.split_first()
        && matches!(*first, '!' | '^')
    {
        negate = true;
        body = rest;
    }
    let value = value?;
    let mut matched = false;
    let mut index = 0;
    while index < body.len() {
        if index + 2 < body.len() && body[index + 1] == '-' {
            if body[index] <= value && value <= body[index + 2] {
                matched = true;
            }
            index += 3;
        } else {
            if body[index] == value {
                matched = true;
            }
            index += 1;
        }
    }
    Some((matched != negate, close + 1))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn task_lines_match_pinned_checkboxes() {
        assert_eq!(count_tasks("- [x] done\n- [ ] todo\n"), (2, 1));
        assert_eq!(count_tasks("1. [X] done\n  - [~] maybe\n"), (2, 1));
        assert_eq!(count_tasks("- [](x)\n- [ ](link)\n"), (2, 0));
        assert_eq!(count_tasks("- [Some doc](./doc.md)\n"), (0, 0));
        assert_eq!(count_tasks("- [WIP] text\n"), (0, 0));
        assert_eq!(count_tasks("  - [ x ] nested\n"), (1, 1));
    }

    #[test]
    fn globs_match_nested_and_zero_components() {
        assert!(glob_match("specs/**/*.md", "specs/a/spec.md"));
        assert!(glob_match("specs/**/*.md", "specs/a/b/spec.md"));
        assert!(glob_match("**/tasks.md", "tasks.md"));
        assert!(glob_match("**/tasks.md", "a/tasks.md"));
        assert!(!glob_match("tasks/*.md", "a/tasks.md"));
        assert!(glob_match("tasks/*.md", "tasks/a.md"));
        assert!(
            expand_braces("x/{a,b}.md")
                .iter()
                .any(|pattern| glob_match(pattern, "x/a.md"))
        );
    }

    #[test]
    fn name_column_is_clamped_and_utf16_aware() {
        assert_eq!(active_name_width(&[]), 30);
        assert_eq!(pad_end("abc", 30).len(), 30);
        let long = "a".repeat(60);
        assert_eq!(
            active_name_width(&[ActiveChange {
                name: long.clone(),
                progress: TaskProgress {
                    total: 1,
                    completed: 0
                },
                workflow: None,
            }]),
            48
        );
        assert_eq!(pad_end(&long, 48), long);
        assert_eq!(utf16_len("設計"), 2);
    }

    #[test]
    fn style_helpers_are_plain_without_color() {
        assert_eq!(paint(BOLD, "x", false), "x");
        assert!(paint(BOLD, "x", true).contains("\x1b[1m"));
        assert!(!footer(false).contains('\x1b'));
        assert!(footer(true).contains('\x1b'));
        assert_eq!(progress_bar(1, 2, false), "[██████████░░░░░░░░░░]");
    }

    #[test]
    fn schema_driven_parses_with_declaration_order() {
        let schema = parse_schema(include_str!("schema/assets/spec-driven/schema.yaml")).unwrap();
        let ids: Vec<&str> = schema
            .artifacts
            .iter()
            .map(|artifact| artifact.id.as_str())
            .collect();
        assert_eq!(ids, ["proposal", "specs", "design", "tasks"]);
        assert_eq!(tracked_tasks_glob(&schema), Some("tasks.md"));
    }

    #[test]
    fn invalid_schemas_are_rejected() {
        assert!(parse_schema("name: x\nversion: 1\nartifacts: []\n").is_err());
        assert!(
            parse_schema(
                "name: x\nversion: 1\nartifacts:\n  - id: a\n    generates: a.md\n    requires: [b]\n    description: d\n    template: t.md\n"
            )
            .is_err()
        );
    }
    #[test]
    fn specs_path_normalization_matches_posix() {
        assert!(is_specs_artifact_path("specs/**/*.md"));
        assert!(is_specs_artifact_path("./specs/spec.md"));
        assert!(is_specs_artifact_path("specs/"));
        assert!(is_specs_artifact_path("foo/../specs/a.md"));
        assert!(!is_specs_artifact_path("specs/.."));
        assert!(!is_specs_artifact_path("specs/../other.md"));
        assert!(!is_specs_artifact_path("/specs/a.md"));
        assert!(!is_specs_artifact_path("../specs/a.md"));
        assert!(!is_specs_artifact_path("specs/."));
    }
}
