//! The noninteractive `workset` command group.
//!
//! `create`, `list` and `remove` are implemented; `open` is refused because
//! spawning tools and terminal handoff belong to the deferred interaction
//! surface. Interactive composition and removal confirmation are refused with
//! `unsupported_interactive_mode` instead of prompting.

use super::{
    Workset, WorksetMember, file_state, member_list_problem, validate_workset_name,
    workset_not_found,
};
use crate::compat::{
    diagnostic::{Diagnostic, ModelError},
    env::{self, Env, Platform},
    global_config, interactive, openers, root,
};
use serde::Serialize;
use std::{
    fs,
    path::PathBuf,
    process::{Command, Stdio},
};

const SUBCOMMANDS: &str = "create, list (ls), open, remove";
const GROUP_FIX: &str = "Run one of the workset subcommands.";
const MEMBER_FIX: &str =
    "Pass --member <path> with an existing folder, or --member <name>=<path> to label it.";

#[derive(Debug, Clone, PartialEq, Eq)]
struct CreateOptions {
    name: Option<String>,
    member: Vec<String>,
    tool: Option<String>,
    json: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct ListOptions {
    json: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct RemoveOptions {
    name: Option<String>,
    yes: bool,
    json: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct OpenOptions {
    name: Option<String>,
    tool: Option<String>,
    json: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct Created {
    name: String,
    workset: Workset,
}

#[derive(Serialize)]
struct WorksetView<'a> {
    name: &'a str,
    #[serde(skip_serializing_if = "Option::is_none")]
    tool: Option<&'a str>,
    members: &'a [WorksetMember],
}

#[derive(Serialize)]
struct CreateOutput<'a> {
    workset: Option<WorksetView<'a>>,
    status: Vec<Diagnostic>,
}

#[derive(Serialize)]
struct ListOutput<'a> {
    worksets: Vec<WorksetView<'a>>,
    status: Vec<Diagnostic>,
}

#[derive(Serialize)]
struct Removed<'a> {
    name: &'a str,
}

#[derive(Serialize)]
struct RemoveOutput<'a> {
    removed: Option<Removed<'a>>,
    status: Vec<Diagnostic>,
}

#[derive(Serialize)]
struct StatusOnly {
    status: Vec<Diagnostic>,
}

fn print_json<T: Serialize>(payload: &T) {
    match serde_json::to_string_pretty(payload) {
        Ok(text) => println!("{text}"),
        Err(_) => eprintln!("Error: could not serialize output"),
    }
}

fn data_dir() -> Result<PathBuf, ModelError> {
    env::global_data_dir(&Env::capture(), Platform::host()).ok_or_else(|| {
        ModelError::new(
            "workset_error",
            "workset.file",
            "Could not resolve the global data directory for worksets.",
            "Set HOME or XDG_DATA_HOME and rerun.",
        )
    })
}

fn config_path() -> PathBuf {
    env::global_config_path(&Env::capture(), Platform::host())
        .unwrap_or_else(|| PathBuf::from("config.json"))
}

fn load_opener_table() -> Result<Vec<openers::OpenerDefinition>, ModelError> {
    let config = global_config::load(&Env::capture(), Platform::host());
    if let Some(warning) = &config.warning {
        eprintln!("{warning}");
    }
    openers::merge_opener_table(config.openers.as_ref(), &config_path())
}

fn name_required() -> ModelError {
    ModelError::new(
        "workset_name_required",
        "workset.name",
        "Pass a workset name.",
        "openspec workset create <name> --member <path>",
    )
}

fn members_required(name: &str) -> ModelError {
    ModelError::new(
        "workset_members_required",
        "workset.member",
        "Pass at least one member folder.",
        format!("openspec workset create {name} --member <path> --member <name>=<path>"),
    )
}

fn member_invalid(problem: impl Into<String>) -> ModelError {
    ModelError::new(
        "workset_member_invalid",
        "workset.member",
        format!("Invalid workset member: {}.", problem.into()),
        MEMBER_FIX,
    )
}

fn confirmation_required(name: &str) -> ModelError {
    ModelError::new(
        "workset_remove_confirmation_required",
        "workset.name",
        "Pass --yes to remove a workset non-interactively.",
        format!("openspec workset remove {name} --yes"),
    )
}

fn resolve_existing_folder(raw_path: &str) -> Result<PathBuf, String> {
    let env = Env::capture();
    let expanded =
        env::expand_user_path(&env, raw_path).unwrap_or_else(|| PathBuf::from(raw_path.trim()));
    let resolved = root::resolve_lexical(&expanded);
    if !fs::metadata(&resolved).is_ok_and(|metadata| metadata.is_dir()) {
        return Err(format!("'{raw_path}' is not an existing folder"));
    }
    Ok(resolved)
}

/// `--member <path>` or `--member <name>=<path>`; the first `=` splits.
fn resolve_member(raw: &str) -> Result<WorksetMember, ModelError> {
    let separator = raw.find('=');
    let label = separator
        .filter(|index| *index > 0)
        .map(|index| &raw[..index]);
    let raw_path = match separator.filter(|index| *index > 0) {
        Some(index) => &raw[index + 1..],
        None => raw,
    };
    if raw_path.is_empty() {
        return Err(member_invalid(format!("'{raw}' has no path")));
    }

    let resolved = resolve_existing_folder(raw_path).map_err(member_invalid)?;

    let name = match label {
        Some(label) => label.to_owned(),
        None => resolved
            .file_name()
            .and_then(std::ffi::OsStr::to_str)
            .unwrap_or("")
            .to_owned(),
    };
    if let Some(problem) = crate::compat::store::folder_style_name_problem(&name, "member name") {
        return Err(member_invalid(problem));
    }

    Ok(WorksetMember::new(
        name,
        resolved.to_string_lossy().into_owned(),
    ))
}

fn finalize_members(
    members: &[WorksetMember],
    tool: Option<&str>,
    table: &[openers::OpenerDefinition],
) -> Result<(), ModelError> {
    if let Some(problem) = member_list_problem(members) {
        return Err(member_invalid(problem));
    }
    if let Some(tool) = tool
        && openers::find_opener(table, tool).is_none()
    {
        return Err(openers::tool_unknown(tool, table, &config_path()));
    }
    Ok(())
}

fn execute_create(options: &CreateOptions) -> Result<Created, ModelError> {
    let Some(name) = options.name.as_deref() else {
        return Err(name_required());
    };
    validate_workset_name(name)?;
    if options.member.is_empty() {
        return Err(members_required(name));
    }

    let mut members = Vec::with_capacity(options.member.len());
    for raw in &options.member {
        members.push(resolve_member(raw)?);
    }
    if let Some(problem) = member_list_problem(&members) {
        return Err(member_invalid(problem));
    }

    if let Some(tool) = options.tool.as_deref() {
        let table = load_opener_table()?;
        let cli_enabled = openers::host_cli_agent_openers_enabled();
        match openers::find_opener(&table, tool) {
            Some(opener) if !openers::is_opener_enabled(opener, cli_enabled) => {
                return Err(openers::cli_opener_disabled(opener, name));
            }
            Some(_) => {}
            None => {
                return Err(openers::tool_unknown(tool, &table, &config_path()));
            }
        }
    }

    let data = data_dir()?;
    let workset = Workset::new(options.tool.clone(), members);
    file_state::create_workset(&data, name, workset.clone())?;
    Ok(Created {
        name: name.to_owned(),
        workset,
    })
}

enum ComposeFailure {
    Prompt(interactive::PromptError),
    Model(ModelError),
}

impl From<interactive::PromptError> for ComposeFailure {
    fn from(error: interactive::PromptError) -> Self {
        Self::Prompt(error)
    }
}

impl From<ModelError> for ComposeFailure {
    fn from(error: ModelError) -> Self {
        Self::Model(error)
    }
}

fn compose_interactively(
    options: &CreateOptions,
    table: &[openers::OpenerDefinition],
    cli_enabled: bool,
) -> Result<(String, Workset), ComposeFailure> {
    println!("[1/3] Name the workset");
    let name = match options.name.as_deref() {
        Some(name) => {
            validate_workset_name(name)?;
            println!("  Workset name: {name}");
            name.to_owned()
        }
        None => interactive::required("Workset name: ", |value| {
            validate_workset_name(value).map_err(|error| error.message)
        })?,
    };

    // Flag-provided pieces are validated before prompting, matching upstream.
    if let Some(tool) = options.tool.as_deref()
        && openers::find_opener(table, tool).is_none()
    {
        return Err(openers::tool_unknown(tool, table, &config_path()).into());
    }

    println!();
    println!("[2/3] Add member folders (the first one is the primary - sessions start there)");
    let mut members = Vec::new();
    for raw in &options.member {
        members.push(resolve_member(raw)?);
    }
    if !members.is_empty() {
        finalize_members(&members, options.tool.as_deref(), table)?;
        for member in &members {
            println!("  Added '{}' ({})", member.name(), member.path());
        }
    }

    loop {
        if !members.is_empty() {
            let choice = interactive::select(
                "Add another folder or finish:",
                &["Finish".to_owned(), "Add another folder".to_owned()],
                0,
            )?;
            if choice == 0 {
                break;
            }
        }

        let default = members.is_empty().then_some(".");
        let raw_path = loop {
            let value = interactive::path_input("Folder path:", default)?;
            match resolve_existing_folder(&value) {
                Ok(_) => break value,
                Err(problem) => println!("{problem}"),
            }
        };
        let resolved = resolve_existing_folder(&raw_path).map_err(member_invalid)?;
        let mut label = resolved
            .file_name()
            .and_then(std::ffi::OsStr::to_str)
            .unwrap_or("")
            .to_owned();
        let collision = members.iter().any(|member| member.name() == label);
        if crate::compat::store::folder_style_name_problem(&label, "member name").is_some()
            || collision
        {
            label = interactive::required("Name this member (the folder label): ", |value| {
                if let Some(problem) =
                    crate::compat::store::folder_style_name_problem(value, "member name")
                {
                    return Err(problem);
                }
                if members.iter().any(|member| member.name() == value) {
                    return Err(format!("duplicate member name '{value}'"));
                }
                Ok(())
            })?;
        }
        members.push(WorksetMember::new(
            label.clone(),
            resolved.to_string_lossy().into_owned(),
        ));
        println!("  Added '{label}' ({})", resolved.display());
    }

    println!();
    println!("[3/3] Choose your tool");
    let mut tool = options.tool.clone();
    if tool.is_none() {
        let choices = openers::list_opener_choices(table, cli_enabled);
        let available: Vec<&openers::OpenerChoice> =
            choices.iter().filter(|choice| choice.available).collect();
        if available.is_empty() {
            println!("  None of the known tools is on PATH; not saving a preference.");
            let known = choices
                .iter()
                .map(|choice| {
                    format!(
                        "{} {}",
                        choice.opener.id,
                        choice.note.as_deref().unwrap_or("")
                    )
                    .trim()
                    .to_owned()
                })
                .collect::<Vec<_>>()
                .join(", ");
            println!("  (Known tools: {known})");
        } else {
            let labels: Vec<String> = available
                .iter()
                .map(|choice| choice.opener.label.clone())
                .collect();
            let selected = interactive::select("Open with:", &labels, 0)?;
            tool = Some(available[selected].opener.id.clone());
        }
    }

    finalize_members(&members, tool.as_deref(), table)?;
    Ok((name, Workset::new(tool, members)))
}

fn render_interactive_success(
    name: &str,
    workset: Workset,
    table: &[openers::OpenerDefinition],
) -> i32 {
    let count = workset.members().len();
    let plural = if count == 1 { "" } else { "s" };
    println!();
    println!("Saved workset '{name}' ({count} member{plural}) to your machine.");

    if let Some(tool) = workset.tool() {
        let label = openers::find_opener(table, tool)
            .map(|opener| opener.label.clone())
            .unwrap_or_else(|| tool.to_owned());
        let open_now =
            interactive::confirm(&format!("Open it now in {label}?"), true).unwrap_or_default();
        if open_now {
            println!();
            return run_open(&OpenOptions {
                name: Some(name.to_owned()),
                tool: None,
                json: false,
            });
        }
    }

    println!("Open it any time with: openspec workset open {name}");
    0
}

fn run_create(options: &CreateOptions) -> i32 {
    if !interactive::is_interactive(options.json) {
        return match execute_create(options) {
            Ok(created) => render_create_success(options.json, &created),
            Err(error) => render_create_error(options.json, &error),
        };
    }

    let _guard = interactive::InterruptGuard::install();
    let table = match load_opener_table() {
        Ok(table) => table,
        Err(error) => return render_create_error(false, &error),
    };
    let cli_enabled = openers::host_cli_agent_openers_enabled();
    let (name, workset) = match compose_interactively(options, &table, cli_enabled) {
        Ok(composed) => composed,
        Err(ComposeFailure::Prompt(error)) => return interactive::cancellation_exit(error),
        Err(ComposeFailure::Model(error)) => return render_create_error(false, &error),
    };
    let data = match data_dir() {
        Ok(data) => data,
        Err(error) => return render_create_error(false, &error),
    };
    if let Err(error) = file_state::create_workset(&data, &name, workset.clone()) {
        return render_create_error(false, &error);
    }
    render_interactive_success(&name, workset, &table)
}

fn render_create_error(json: bool, error: &ModelError) -> i32 {
    let diagnostic = Diagnostic::from_model(error);
    if json {
        print_json(&CreateOutput {
            workset: None,
            status: vec![diagnostic],
        });
    } else {
        eprintln!("Error: {}", diagnostic.message);
        if let Some(fix) = &diagnostic.fix {
            eprintln!("Fix: {fix}");
        }
    }
    1
}

fn render_create_success(json: bool, created: &Created) -> i32 {
    let view = WorksetView {
        name: &created.name,
        tool: created.workset.tool(),
        members: created.workset.members(),
    };
    if json {
        print_json(&CreateOutput {
            workset: Some(view),
            status: Vec::new(),
        });
        return 0;
    }

    let count = created.workset.members().len();
    let plural = if count == 1 { "" } else { "s" };
    println!();
    println!(
        "Saved workset '{}' ({count} member{plural}) to your machine.",
        created.name
    );
    println!(
        "Open it any time with: openspec workset open {}",
        created.name
    );
    0
}

fn render_list_error(json: bool, error: &ModelError) -> i32 {
    let diagnostic = Diagnostic::from_model(error);
    if json {
        print_json(&ListOutput {
            worksets: Vec::new(),
            status: vec![diagnostic],
        });
    } else {
        eprintln!("Error: {}", diagnostic.message);
        if let Some(fix) = &diagnostic.fix {
            eprintln!("Fix: {fix}");
        }
    }
    1
}

fn format_member_rows(members: &[WorksetMember]) -> Vec<String> {
    let width = members
        .iter()
        .map(|member| member.name().len())
        .max()
        .unwrap_or(0);
    members
        .iter()
        .map(|member| format!("{:<width$}  {}", member.name(), member.path()))
        .collect()
}

fn run_list(json: bool) -> i32 {
    let data = match data_dir() {
        Ok(data) => data,
        Err(error) => return render_list_error(json, &error),
    };
    let state = match file_state::read_worksets_state(&data) {
        Ok(state) => state,
        Err(error) => return render_list_error(json, &error),
    };

    let views: Vec<WorksetView> = state
        .worksets()
        .map(|(name, workset)| WorksetView {
            name,
            tool: workset.tool(),
            members: workset.members(),
        })
        .collect();

    // JSON list is a pure state read: it never loads or validates openers.
    if json {
        print_json(&ListOutput {
            worksets: views,
            status: Vec::new(),
        });
        return 0;
    }

    let needs_table = views.iter().any(|view| view.tool.is_some());
    let table = if needs_table {
        match load_opener_table() {
            Ok(table) => table,
            Err(error) => return render_list_error(json, &error),
        }
    } else {
        Vec::new()
    };

    if views.is_empty() {
        println!("No worksets saved. Create one with: openspec workset create");
        return 0;
    }

    for view in &views {
        let label = view.tool.map(|tool| {
            openers::find_opener(&table, tool)
                .map(|opener| opener.label.as_str())
                .unwrap_or(tool)
        });
        match label {
            Some(label) => println!("{}  (opens in {label})", view.name),
            None => println!("{}", view.name),
        }
        for row in format_member_rows(view.members) {
            println!("  {row}");
        }
    }
    0
}

fn render_remove_error(json: bool, error: &ModelError) -> i32 {
    let diagnostic = Diagnostic::from_model(error);
    if json {
        print_json(&RemoveOutput {
            removed: None,
            status: vec![diagnostic],
        });
    } else {
        eprintln!("Error: {}", diagnostic.message);
        if let Some(fix) = &diagnostic.fix {
            eprintln!("Fix: {fix}");
        }
    }
    1
}

fn render_remove_success(json: bool, name: &str) -> i32 {
    if json {
        print_json(&RemoveOutput {
            removed: Some(Removed { name }),
            status: Vec::new(),
        });
        return 0;
    }
    println!("Removed workset '{name}'. Member folders were not touched.");
    0
}

fn remove_cancelled() -> ModelError {
    ModelError::new(
        "workset_remove_cancelled",
        "workset.name",
        "Workset remove cancelled.",
        "Rerun remove when you are ready.",
    )
}

fn run_remove(options: &RemoveOptions) -> i32 {
    let Some(name) = options.name.as_deref() else {
        eprintln!("error: missing required argument 'name'");
        return 1;
    };
    crate::compat::telemetry::begin_action("workset:remove", options.json);
    let data = match data_dir() {
        Ok(data) => data,
        Err(error) => return render_remove_error(options.json, &error),
    };

    if !options.yes {
        let state = match file_state::read_worksets_state(&data) {
            Ok(state) => state,
            Err(error) => return render_remove_error(options.json, &error),
        };
        let Some(workset) = state.get(name) else {
            return render_remove_error(options.json, &workset_not_found(name, &state));
        };
        if !interactive::is_interactive(options.json) {
            return render_remove_error(options.json, &confirmation_required(name));
        }

        println!("Workset '{name}':");
        for row in format_member_rows(workset.members()) {
            println!("  {row}");
        }
        let _guard = interactive::InterruptGuard::install();
        match interactive::confirm(
            &format!("Remove workset '{name}'? (member folders are never touched)"),
            false,
        ) {
            Ok(true) => {}
            Ok(false) => return render_remove_error(false, &remove_cancelled()),
            Err(error) => return interactive::cancellation_exit(error),
        }
    }

    match file_state::remove_workset(&data, name) {
        Ok(()) => render_remove_success(options.json, name),
        Err(error) => render_remove_error(options.json, &error),
    }
}

fn tool_required(name: &str) -> ModelError {
    ModelError::new(
        "workset_tool_required",
        "workset.tool",
        format!("Workset '{name}' has no saved tool."),
        format!("openspec workset open {name} --tool <id>"),
    )
}

fn open_json_refusal() -> i32 {
    print_json(&StatusOnly {
        status: vec![Diagnostic::error(
            "workset_open_json_unsupported",
            Some("workset.tool"),
            "workset open hands this terminal to the chosen tool and has no JSON mode.",
            Some("Inspect worksets with: openspec workset list --json".to_owned()),
        )],
    });
    1
}

fn render_open_failure(prepared: Option<&file_state::PreparedOpen>, error: &ModelError) -> i32 {
    eprintln!("Error: {}", error.message);
    eprintln!("Fix: {}", error.fix);
    if let Some(prepared) = prepared {
        eprintln!("Open manually:");
        eprintln!(
            "  Workspace file: {}",
            prepared.code_workspace_path.display()
        );
        eprintln!("  Members:");
        for row in format_member_rows(&prepared.surviving) {
            eprintln!("    {row}");
        }
    }
    1
}

struct LaunchOutcome {
    code: Option<i32>,
    signal: Option<i32>,
}

fn launch_failed(command: &openers::LaunchCommand, error: &std::io::Error) -> ModelError {
    ModelError::new(
        "workset_launch_failed",
        "workset.tool",
        format!("Could not launch {}: {error}", command.label),
        format!(
            "Check that '{}' runs from this terminal, or pass --tool with another installed tool.",
            command.executable
        ),
    )
}

fn signal_of(status: &std::process::ExitStatus) -> Option<i32> {
    #[cfg(unix)]
    {
        use std::os::unix::process::ExitStatusExt;
        status.signal()
    }
    #[cfg(not(unix))]
    {
        let _ = status;
        None
    }
}

fn launch_opener(command: &openers::LaunchCommand) -> Result<LaunchOutcome, ModelError> {
    let handoff = interactive::HandoffGuard::install();
    let child = Command::new(&command.executable)
        .args(&command.args)
        .current_dir(&command.cwd)
        .stdin(Stdio::inherit())
        .stdout(Stdio::inherit())
        .stderr(Stdio::inherit())
        .spawn();
    let mut child = match child {
        Ok(child) => child,
        Err(error) => {
            #[cfg(unix)]
            drop(handoff);
            #[cfg(not(unix))]
            let _ = handoff;
            return Err(launch_failed(command, &error));
        }
    };
    let status = child.wait();
    #[cfg(unix)]
    drop(handoff);
    #[cfg(not(unix))]
    let _ = handoff;
    match status {
        Ok(status) => Ok(LaunchOutcome {
            code: status.code(),
            signal: signal_of(&status),
        }),
        Err(error) => Err(launch_failed(command, &error)),
    }
}

fn run_open(options: &OpenOptions) -> i32 {
    let Some(name) = options.name.as_deref() else {
        if options.json {
            return open_json_refusal();
        }
        eprintln!("error: missing required argument 'name'");
        return 1;
    };
    crate::compat::telemetry::begin_action("workset:open", options.json);
    if options.json {
        return open_json_refusal();
    }
    let data = match data_dir() {
        Ok(data) => data,
        Err(error) => return render_open_failure(None, &error),
    };
    let prepared = match file_state::prepare_open(&data, name) {
        Ok(prepared) => prepared,
        Err(error) => return render_open_failure(None, &error),
    };

    for member in &prepared.skipped {
        eprintln!(
            "Skipped '{}' ({} is not available).",
            member.name(),
            member.path()
        );
    }
    if prepared.workset.members().first() != prepared.surviving.first()
        && let Some(primary) = prepared.surviving.first()
    {
        eprintln!(
            "Using '{}' ({}) as the primary for this open.",
            primary.name(),
            primary.path()
        );
    }

    let table = match load_opener_table() {
        Ok(table) => table,
        Err(error) => return render_open_failure(Some(&prepared), &error),
    };
    let cli_enabled = openers::host_cli_agent_openers_enabled();
    let tool_id = options.tool.as_deref().or(prepared.workset.tool());

    let opener = if let Some(tool) = tool_id {
        let Some(found) = openers::find_opener(&table, tool) else {
            return render_open_failure(
                Some(&prepared),
                &openers::tool_unknown(tool, &table, &config_path()),
            );
        };
        if !openers::is_opener_enabled(found, cli_enabled) {
            return render_open_failure(
                Some(&prepared),
                &openers::cli_opener_disabled(found, name),
            );
        }
        if !openers::is_command_available(&found.command) {
            return render_open_failure(
                Some(&prepared),
                &openers::tool_unavailable(found, &table, name, cli_enabled),
            );
        }
        found.clone()
    } else {
        if !interactive::is_interactive(false) {
            return render_open_failure(Some(&prepared), &tool_required(name));
        }
        let choices = openers::list_opener_choices(&table, cli_enabled);
        let available: Vec<&openers::OpenerChoice> =
            choices.iter().filter(|choice| choice.available).collect();
        if available.is_empty() {
            return render_open_failure(
                Some(&prepared),
                &openers::no_tool_installed(&table, name, cli_enabled),
            );
        }
        let labels: Vec<String> = available
            .iter()
            .map(|choice| choice.opener.label.clone())
            .collect();
        let _guard = interactive::InterruptGuard::install();
        let selected = match interactive::select("Open with:", &labels, 0) {
            Ok(selected) => selected,
            Err(error) => return interactive::cancellation_exit(error),
        };
        available[selected].opener.clone()
    };

    let launch = match openers::build_launch_command(
        &opener,
        &prepared.surviving,
        &prepared.code_workspace_path,
    ) {
        Ok(launch) => launch,
        Err(error) => return render_open_failure(Some(&prepared), &error),
    };

    if opener.style == openers::OpenerStyle::WorkspaceFile {
        println!(
            "Opening '{name}' in {} (a window opens; this command returns).",
            opener.label
        );
    } else {
        println!(
            "Handing this terminal to {} for '{name}' (the session ends when you exit).",
            opener.label
        );
    }

    let outcome = match launch_opener(&launch) {
        Ok(outcome) => outcome,
        Err(mut error) => {
            if let Some(alternative) =
                openers::first_installed_alternative(&table, Some(&opener.id), cli_enabled)
            {
                error.fix = format!("Run: openspec workset open {name} --tool {alternative}");
            }
            return render_open_failure(Some(&prepared), &error);
        }
    };

    if let Some(signal) = outcome.signal {
        return 128 + signal;
    }
    outcome.code.unwrap_or(0)
}

fn group_failure(args: &[String], json: bool) -> i32 {
    let attempted: Vec<&String> = args
        .iter()
        .filter(|argument| !argument.starts_with('-'))
        .collect();
    let json = json || args.iter().any(|argument| argument == "--json");
    let message = if let Some(first) = attempted.first() {
        format!(
            "Unknown command '{first}' for 'openspec workset'. Workset subcommands: {SUBCOMMANDS}."
        )
    } else {
        format!("Missing subcommand for 'openspec workset'. Workset subcommands: {SUBCOMMANDS}.")
    };

    if json {
        print_json(&StatusOnly {
            status: vec![Diagnostic::error(
                "unknown_workset_subcommand",
                None,
                message,
                Some(GROUP_FIX.to_owned()),
            )],
        });
    } else {
        eprintln!("Error: {message}");
    }
    1
}

enum Parsed<T> {
    Help,
    Options(T),
    Unsupported,
}

fn parse_create(args: &[String], global_json: bool) -> Parsed<CreateOptions> {
    let mut options = CreateOptions {
        name: None,
        member: Vec::new(),
        tool: None,
        json: global_json,
    };
    let mut index = 0;
    while index < args.len() {
        let argument = args[index].as_str();
        match argument {
            "--help" | "-h" => return Parsed::Help,
            "--json" if !options.json => options.json = true,
            "--member" if index + 1 < args.len() => {
                options.member.push(args[index + 1].clone());
                index += 1;
            }
            "--tool" if options.tool.is_none() && index + 1 < args.len() => {
                options.tool = Some(args[index + 1].clone());
                index += 1;
            }
            value if value.starts_with("--member=") => {
                options.member.push(value["--member=".len()..].to_owned());
            }
            value if value.starts_with("--tool=") && options.tool.is_none() => {
                options.tool = Some(value["--tool=".len()..].to_owned());
            }
            value if !value.starts_with('-') && options.name.is_none() => {
                options.name = Some(value.to_owned());
            }
            _ => return Parsed::Unsupported,
        }
        index += 1;
    }
    Parsed::Options(options)
}

fn parse_list(args: &[String], global_json: bool) -> Parsed<ListOptions> {
    let mut options = ListOptions { json: global_json };
    for argument in args {
        match argument.as_str() {
            "--help" | "-h" => return Parsed::Help,
            "--json" if !options.json => options.json = true,
            _ => return Parsed::Unsupported,
        }
    }
    Parsed::Options(options)
}

fn parse_remove(args: &[String], global_json: bool) -> Parsed<RemoveOptions> {
    let mut options = RemoveOptions {
        name: None,
        yes: false,
        json: global_json,
    };
    for argument in args {
        match argument.as_str() {
            "--help" | "-h" => return Parsed::Help,
            "--json" if !options.json => options.json = true,
            "--yes" if !options.yes => options.yes = true,
            value if !value.starts_with('-') && options.name.is_none() => {
                options.name = Some(value.to_owned());
            }
            _ => return Parsed::Unsupported,
        }
    }
    Parsed::Options(options)
}

fn parse_open(args: &[String], global_json: bool) -> Parsed<OpenOptions> {
    let mut options = OpenOptions {
        name: None,
        tool: None,
        json: global_json,
    };
    let mut index = 0;
    while index < args.len() {
        let argument = args[index].as_str();
        match argument {
            "--help" | "-h" => return Parsed::Help,
            "--json" if !options.json => options.json = true,
            "--tool" if options.tool.is_none() && index + 1 < args.len() => {
                options.tool = Some(args[index + 1].clone());
                index += 1;
            }
            value if value.starts_with("--tool=") && options.tool.is_none() => {
                options.tool = Some(value["--tool=".len()..].to_owned());
            }
            value if !value.starts_with('-') && options.name.is_none() => {
                options.name = Some(value.to_owned());
            }
            _ => return Parsed::Unsupported,
        }
        index += 1;
    }
    Parsed::Options(options)
}

fn print_group_usage() {
    println!("Compose, keep, and open personal working views (purely local)");
    println!();
    println!("Usage: openspec workset <command> [options]");
    println!();
    println!("Commands:");
    println!("  create [name]      Compose and save a named working view of folders you choose");
    println!("  list, ls           Show saved worksets with their members");
    println!("  open <name>        Open a saved workset in your tool");
    println!("  remove <name>      Delete a saved workset (member folders are never touched)");
    println!();
    println!("Options:");
    println!("  --json             Output as JSON");
    println!("  --help             Show this help");
}

fn print_create_usage() {
    println!("Compose and save a named working view of folders you choose");
    println!();
    println!(
        "Usage: openspec workset create [name] --member <path|name=path> [--tool <id>] [--json]"
    );
    println!();
    println!("Options:");
    println!("  --member <member>  Member folder; repeatable, first is the primary");
    println!("  --tool <id>        Preferred tool to open this workset with");
    println!("  --json             Output as JSON");
    println!("  --help             Show this help");
}

fn print_list_usage() {
    println!("Show saved worksets with their members");
    println!();
    println!("Usage: openspec workset list [--json]");
    println!();
    println!("Options:");
    println!("  --json             Output as JSON");
    println!("  --help             Show this help");
}

fn print_remove_usage() {
    println!("Delete a saved workset (member folders are never touched)");
    println!();
    println!("Usage: openspec workset remove <name> [--yes] [--json]");
    println!();
    println!("Options:");
    println!("  --yes              Confirm removal non-interactively");
    println!("  --json             Output as JSON");
    println!("  --help             Show this help");
}

fn print_open_usage() {
    println!("Open a saved workset in your tool");
    println!();
    println!("Usage: openspec workset open <name> [--tool <id>] [--json]");
}

pub fn run(args: &[String]) -> i32 {
    let original = args;
    let mut global_json = false;
    let mut start = 0;
    while args.get(start).is_some_and(|argument| argument == "--json") {
        global_json = true;
        start += 1;
    }
    let args = args.get(start..).unwrap_or(&[]);
    let Some(subcommand) = args.first().map(String::as_str) else {
        return group_failure(original, global_json);
    };

    if matches!(subcommand, "--help" | "-h") {
        print_group_usage();
        return 0;
    }

    match subcommand {
        "create" => match parse_create(&args[1..], global_json) {
            Parsed::Help => {
                print_create_usage();
                0
            }
            Parsed::Options(options) => {
                crate::compat::telemetry::begin_action("workset:create", options.json);
                run_create(&options)
            }
            Parsed::Unsupported => {
                eprintln!("unsupported compatibility syntax");
                2
            }
        },
        "list" | "ls" => match parse_list(&args[1..], global_json) {
            Parsed::Help => {
                print_list_usage();
                0
            }
            Parsed::Options(options) => {
                crate::compat::telemetry::begin_action("workset:list", options.json);
                run_list(options.json)
            }
            Parsed::Unsupported => {
                eprintln!("unsupported compatibility syntax");
                2
            }
        },
        "remove" => match parse_remove(&args[1..], global_json) {
            Parsed::Help => {
                print_remove_usage();
                0
            }
            Parsed::Options(options) => run_remove(&options),
            Parsed::Unsupported => {
                eprintln!("unsupported compatibility syntax");
                2
            }
        },
        "open" => match parse_open(&args[1..], global_json) {
            Parsed::Help => {
                print_open_usage();
                0
            }
            Parsed::Options(options) => run_open(&options),
            Parsed::Unsupported => {
                eprintln!("error: unknown option or argument for 'workset open'");
                1
            }
        },
        _ => group_failure(args, global_json),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn open_parse_keeps_name_tool_and_json() {
        match parse_open(
            &[
                "alpha".to_owned(),
                "--tool".to_owned(),
                "cursor".to_owned(),
                "--json".to_owned(),
            ],
            false,
        ) {
            Parsed::Options(options) => {
                assert_eq!(options.name.as_deref(), Some("alpha"));
                assert_eq!(options.tool.as_deref(), Some("cursor"));
                assert!(options.json);
            }
            _ => panic!("expected options"),
        }
    }

    #[test]
    fn member_flag_splits_only_at_the_first_nonzero_equals() {
        let temp = std::env::temp_dir().join(format!(
            "pentapro-workset-member-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|value| value.as_nanos())
                .unwrap_or_default()
        ));
        let folder = temp.join("app");
        fs::create_dir_all(&folder).expect("folder");
        let raw = format!("api={}", folder.display());
        let member = resolve_member(&raw).expect("member");
        assert_eq!(member.name(), "api");
        assert_eq!(member.path(), folder.to_string_lossy());

        let unlabelled = resolve_member(&folder.to_string_lossy()).expect("unlabelled");
        assert_eq!(unlabelled.name(), "app");
        let _ = fs::remove_dir_all(&temp);
    }

    #[test]
    fn member_errors_use_the_pinned_wrapper() {
        for raw in ["", "missing==", "name=", "label=/does/not/exist"] {
            let error = resolve_member(raw).expect_err(raw);
            assert_eq!(error.code, "workset_member_invalid", "raw: {raw}");
            assert_eq!(error.target, "workset.member", "raw: {raw}");
            assert!(error.message.starts_with("Invalid workset member: "));
            assert_eq!(error.fix, MEMBER_FIX);
        }
    }

    #[test]
    fn parse_accepts_the_supported_subset() {
        let args: Vec<String> = [
            "alpha",
            "--member",
            "/srv/app",
            "--member=api=/srv/api",
            "--tool",
            "code",
            "--json",
        ]
        .into_iter()
        .map(str::to_owned)
        .collect();
        match parse_create(&args, false) {
            Parsed::Options(options) => {
                assert_eq!(options.name.as_deref(), Some("alpha"));
                assert_eq!(options.member, ["/srv/app", "api=/srv/api"]);
                assert_eq!(options.tool.as_deref(), Some("code"));
                assert!(options.json);
            }
            _ => panic!("expected options"),
        }
        match parse_remove(&["alpha".to_owned(), "--yes".to_owned()], false) {
            Parsed::Options(options) => {
                assert_eq!(options.name.as_deref(), Some("alpha"));
                assert!(options.yes);
            }
            _ => panic!("expected options"),
        }
    }

    #[test]
    fn state_empty_helper_is_usable() {
        assert!(crate::compat::workset::WorksetsState::empty().is_empty());
    }
}
