mod audit;
mod bundle;
mod closeout;
mod compat;
mod delivery_receipts;
mod events;
mod factory;
mod host;
mod lessons;
mod metrics;
mod native;
mod plan;
mod platform;
mod profile;
mod profile_check;
mod prototype;
mod quiz;
mod receipts;
mod run_state;
mod setup;
mod spec_parser;
mod strict_json;
mod tdd;
mod time_util;
mod tx_fault;
use clap::{Parser, Subcommand};
use serde_json::json;
use std::io::IsTerminal;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};

static OUTPUT_WRITE_PANIC: AtomicBool = AtomicBool::new(false);

#[derive(Parser)]
#[command(
    name = "pro5",
    version,
    about = "Pro5 — local PentaPRO specification tools",
    after_help = "Native specification commands:\n  pro5 init\n  pro5 new <name>\n  pro5 list\n  pro5 show <name>\n  pro5 validate [name]\n\nNative project automation:\n  pro5 run snapshot|scope|init|check|check-records|save|status|reconcile\n  pro5 events append|summary\n  pro5 receipt exec|verify\n  pro5 task init|plan|validate|show|next|status|evidence|check|recover\n  pro5 tdd record|verify\n  pro5 change approve|consolidate|archive|cancel\n  pro5 closeout status|reconcile|recover\n  pro5 delivery plan|record|verify|receipt\n  pro5 host inventory|diagnose|check\n  pro5 setup plan|apply|recover|git-templates\n  pro5 bundle inventory|verify\n  pro5 lessons check|candidates\n  pro5 profile resolve\n  pro5 metrics record|summarize\n  pro5 prototype check|build\n  pro5 quiz publish\n  pro5 audit report\n\nRun 'pro5 <family> --help' for family usage."
)]
struct Cli {
    #[arg(long, global = true)]
    root: Option<PathBuf>,
    #[arg(long, global = true)]
    json: bool,
    #[command(subcommand)]
    command: Command,
}
#[derive(Subcommand)]
enum Command {
    Init,
    New { name: String },
    List,
    Show { name: String },
    Validate { name: Option<String> },
}
fn main() {
    let default_hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        let message = info
            .payload()
            .downcast_ref::<String>()
            .map(String::as_str)
            .or_else(|| info.payload().downcast_ref::<&str>().copied())
            .unwrap_or("");
        if message.contains("failed printing to stdout")
            || message.contains("failed printing to stderr")
        {
            OUTPUT_WRITE_PANIC.store(true, Ordering::SeqCst);
            use std::io::Write;
            let _ = writeln!(std::io::stderr(), "io_error: failed to write output");
        } else {
            default_hook(info);
        }
    }));
    match std::panic::catch_unwind(std::panic::AssertUnwindSafe(run_cli)) {
        Ok(()) => {}
        Err(payload) => {
            if OUTPUT_WRITE_PANIC.load(Ordering::SeqCst) {
                std::process::exit(1);
            }
            std::panic::resume_unwind(payload);
        }
    }
}

fn run_cli() {
    let raw: Vec<std::ffi::OsString> = std::env::args_os().skip(1).collect();
    let mut leading_raw = Vec::new();
    let mut leading_json = false;
    let mut leading_project = false;
    let mut leading_end = 0;
    while let Some(flag) = raw.get(leading_end).and_then(|value| value.to_str()) {
        match flag {
            "--json" => {
                leading_json = true;
                leading_raw.push(raw[leading_end].clone());
                leading_end += 1;
            }
            "--project" if raw.len() > leading_end + 1 => {
                leading_project = true;
                leading_raw.push(raw[leading_end].clone());
                leading_raw.push(raw[leading_end + 1].clone());
                leading_end += 2;
            }
            _ => break,
        }
    }
    if raw.get(leading_end).and_then(|value| value.to_str()) == Some("receipt") {
        let rest = &raw[leading_end + 1..];
        let split = rest
            .iter()
            .position(|value| value.to_str() == Some("--"))
            .unwrap_or(rest.len());
        let option_json = leading_json
            || rest[..split]
                .iter()
                .any(|value| value.to_str() == Some("--json"));
        let option_help = rest[..split]
            .iter()
            .any(|value| matches!(value.to_str(), Some("--help" | "-h")));
        if leading_project && !option_help {
            let code = factory::fail(
                "receipt",
                option_json,
                run_state::error("usage_error", "--project is not supported for receipt"),
            );
            std::process::exit(code);
        }
        let mut normalized = Vec::with_capacity(rest.len() + leading_raw.len());
        normalized.extend_from_slice(&rest[..split]);
        normalized.extend(leading_raw.iter().cloned());
        normalized.extend_from_slice(&rest[split..]);
        std::process::exit(receipts::cli_os(&normalized));
    }
    let mut args: Vec<String> = raw[leading_end..]
        .iter()
        .map(|value| value.to_string_lossy().into_owned())
        .collect();
    let leading: Vec<String> = raw[..leading_end]
        .iter()
        .map(|value| value.to_string_lossy().into_owned())
        .collect();
    if !leading.is_empty() {
        let family = args.first().map(String::as_str);
        let runtime_family = family.is_some_and(|value| {
            [
                "run",
                "events",
                "receipt",
                "task",
                "tdd",
                "change",
                "closeout",
                "delivery",
                "host",
                "setup",
                "bundle",
                "lessons",
                "profile",
                "metrics",
                "quiz",
                "prototype",
                "audit",
            ]
            .contains(&value)
        });
        if runtime_family {
            let family = args.remove(0);
            let project_supported = [
                "run",
                "events",
                "task",
                "tdd",
                "change",
                "closeout",
                "delivery",
                "host",
                "setup",
                "bundle",
                "lessons",
                "profile",
                "metrics",
                "prototype",
            ]
            .contains(&family.as_str());
            let split = args
                .iter()
                .position(|value| value == "--")
                .unwrap_or(args.len());
            let option_help = args[..split]
                .iter()
                .any(|value| value == "--help" || value == "-h");
            if leading_project && !project_supported && !option_help {
                let json = leading_json || args[..split].iter().any(|value| value == "--json");
                let code = factory::fail(
                    &family,
                    json,
                    run_state::error(
                        "usage_error",
                        format!("--project is not supported for {family}"),
                    ),
                );
                std::process::exit(code);
            }
            let mut normalized = Vec::new();
            normalized.push(family);
            normalized.extend(args.drain(..split));
            normalized.extend(leading);
            normalized.extend(args);
            args = normalized;
        }
    }
    if args.first().is_some_and(|x| x == "run") {
        std::process::exit(run_state::cli(&args[1..]));
    }
    if args.first().is_some_and(|x| x == "events") {
        std::process::exit(events::cli(&args[1..]));
    }
    if args.first().is_some_and(|x| x == "receipt") {
        std::process::exit(receipts::cli(&args[1..]));
    }
    if args.first().is_some_and(|x| x == "task") {
        std::process::exit(plan::cli(&args[1..]));
    }
    if args.first().is_some_and(|x| x == "tdd") {
        std::process::exit(tdd::cli(&args[1..]));
    }
    if args.first().is_some_and(|x| x == "delivery")
        && args.get(1).map(String::as_str) == Some("receipt")
    {
        std::process::exit(delivery_receipts::cli(&args[2..]));
    }
    if args
        .first()
        .is_some_and(|x| matches!(x.as_str(), "change" | "closeout" | "delivery"))
    {
        std::process::exit(closeout::cli(&args));
    }
    if args.first().is_some_and(|x| x == "prototype") {
        std::process::exit(prototype::cli(&args[1..]));
    }
    if args.first().is_some_and(|x| x == "quiz") {
        std::process::exit(quiz::cli(&args[1..]));
    }
    if args.first().is_some_and(|x| x == "host") {
        std::process::exit(host::cli(&args));
    }
    if args.first().is_some_and(|x| x == "bundle") {
        std::process::exit(bundle::cli(&args));
    }
    if args.first().is_some_and(|x| x == "lessons") {
        std::process::exit(lessons::cli(&args));
    }
    if args.first().is_some_and(|x| x == "profile") {
        std::process::exit(profile::cli(&args));
    }
    if args.first().is_some_and(|x| x == "metrics") {
        std::process::exit(metrics::cli(&args));
    }
    if args.first().is_some_and(|x| x == "setup") {
        std::process::exit(setup::cli(&args));
    }
    if args.first().is_some_and(|x| x == "audit") {
        std::process::exit(audit::cli(&args[1..]));
    }
    if args.first().is_some_and(|x| x == "archive")
        && args.get(1).map(String::as_str) == Some("recover")
    {
        std::process::exit(compat::archive_cmd::cli_recover(&args[2..]));
    }
    if args.first().is_some_and(|x| x == "compat") {
        std::process::exit(compat_cli(&args));
    }
    let cli = Cli::parse();
    let command = match &cli.command {
        Command::Init => "init",
        Command::New { .. } => "new",
        Command::List => "list",
        Command::Show { .. } => "show",
        Command::Validate { .. } => "validate",
    };
    let result = native::run(cli.root.as_deref(), cli.command);
    match result {
        Ok((data, valid)) => {
            if cli.json {
                println!(
                    "{}",
                    json!({"schema_version": 1, "command": command, "data": data})
                );
            } else {
                native::print_human(command, &data);
            }
            if !valid {
                std::process::exit(1);
            }
        }
        Err(e) => {
            if cli.json {
                eprintln!(
                    "{}",
                    json!({"schema_version": 1, "command": command, "error": {"code": e.code, "message": e.message}})
                );
            } else {
                eprintln!("{}: {}", e.code, e.message);
            }
            std::process::exit(1);
        }
    }
}

fn openspec_root_has(relative: &str) -> bool {
    let Ok(cwd) = std::env::current_dir() else {
        return false;
    };
    cwd.join("openspec").join(relative).exists()
}

fn item_argument(args: &[String]) -> Option<&str> {
    let mut skip = false;
    for argument in args {
        if skip {
            skip = false;
            continue;
        }
        match argument.as_str() {
            "--type" | "--store" | "--store-path" | "--requirement" | "-r" | "--report"
            | "--concurrency" | "--sort" => skip = true,
            value if value.starts_with('-') => {}
            value => return Some(value),
        }
    }
    None
}

fn show_is_change(args: &[String]) -> bool {
    let mut kind = None;
    for (index, argument) in args.iter().enumerate() {
        if argument == "--type" {
            kind = args.get(index + 1).map(String::as_str);
        } else if let Some(value) = argument.strip_prefix("--type=") {
            kind = Some(value);
        }
    }
    match kind {
        Some("change") => true,
        Some(_) => false,
        None => {
            let Some(item) = item_argument(args) else {
                return false;
            };
            let change = openspec_root_has(&format!("changes/{item}/proposal.md"));
            let spec = openspec_root_has(&format!("specs/{item}/spec.md"));
            change || !spec
        }
    }
}

fn validate_is_extended(args: &[String]) -> bool {
    let mut kind = None;
    for (index, argument) in args.iter().enumerate() {
        if argument == "--type" {
            kind = args.get(index + 1).map(String::as_str);
        } else if let Some(value) = argument.strip_prefix("--type=") {
            kind = Some(value);
        }
    }
    if kind == Some("spec") {
        return false;
    }
    if args.iter().any(|argument| {
        matches!(
            argument.as_str(),
            "--all" | "--changes" | "--specs" | "--archived" | "--report"
        ) || argument.starts_with("--report=")
    }) {
        return true;
    }
    match kind {
        Some("change") => true,
        Some(_) => false,
        None => {
            let Some(item) = item_argument(args) else {
                return false;
            };
            let change = openspec_root_has(&format!("changes/{item}/proposal.md"));
            let spec = openspec_root_has(&format!("specs/{item}/spec.md"));
            change || !spec
        }
    }
}

fn compat_cli(args: &[String]) -> i32 {
    if args == ["compat", "--help"] || args == ["compat", "openspec", "--help"] {
        println!(
            "Usage: pro5 compat openspec <list --specs|show ID --type spec|validate ID --type spec|view|init|update|store <command>|workset <command>|config <command>|completion <command>|lifecycle actions|version|install> [--json] [--strict] [--store <id>]"
        );
        return 0;
    }
    if args.len() < 3 || args[1] != "openspec" {
        eprintln!("unsupported compatibility syntax");
        return 2;
    }
    compat::telemetry::reset_action_state();
    let code = compat_dispatch(args);
    if let Some(action) = compat::telemetry::take_action() {
        let defer = compat::telemetry::should_defer_completion_tip(
            &action,
            std::io::stderr().is_terminal(),
        );
        compat::tips::maybe_show_completion_tip(defer);
        compat::telemetry::shutdown();
    }
    code
}

fn compat_dispatch(args: &[String]) -> i32 {
    if args.len() >= 4 && args[2] == "--no-color" && args[3] == "view" {
        let mut view_args = Vec::with_capacity(args.len() - 3);
        view_args.push("--no-color".to_owned());
        view_args.extend_from_slice(&args[4..]);
        return compat::view::cli_view(&view_args);
    }
    let cmd = &args[2];
    if cmd == "--version" || cmd == "-V" {
        return compat::version::cli_raw_version();
    }
    if cmd == "version" {
        return compat::version::cli_version(&args[3..]);
    }
    if cmd == "list" {
        return compat::list_cmd::cli_list(&args[3..]);
    }
    if cmd == "new" && args.get(3).map(String::as_str) == Some("change") {
        return compat::new_cmd::cli(&args[4..]);
    }
    if cmd == "archive" {
        return compat::archive_cmd::cli(&args[3..]);
    }
    if cmd == "show" && show_is_change(&args[3..]) {
        return compat::show_cmd::cli(&args[3..]);
    }
    if cmd == "status" {
        return compat::status_cmd::cli(&args[3..]);
    }
    if cmd == "schemas" {
        return compat::schema_cmd::cli_schemas(&args[3..]);
    }
    if cmd == "schema" {
        return compat::schema_cmd::cli_schema(&args[3..]);
    }
    if cmd == "templates" {
        return compat::schema_cmd::cli_templates(&args[3..]);
    }
    if cmd == "instructions" {
        return compat::instructions_cmd::cli(&args[3..]);
    }
    if cmd == "lifecycle" {
        match args.get(3).map(String::as_str) {
            Some("actions") => return compat::lifecycle_cmd::cli(&args[4..]),
            Some("--help" | "-h") => {
                println!(
                    "Usage: pro5 compat openspec lifecycle actions [--at <hook>] [--json] [--store <id>]"
                );
                return 0;
            }
            _ => {
                eprintln!("unsupported compatibility command or syntax");
                return 2;
            }
        }
    }
    if cmd == "context" {
        return compat::context_cmd::cli_context(&args[3..]);
    }
    if cmd == "doctor" {
        return compat::context_cmd::cli_doctor(&args[3..]);
    }
    if cmd == "feedback" {
        return compat::feedback_cmd::cli(&args[3..]);
    }
    if cmd == "validate" && validate_is_extended(&args[3..]) {
        return compat::validate_cmd::cli(&args[3..]);
    }
    if cmd == "change" || cmd == "spec" {
        return compat::legacy_cmd::cli(cmd, &args[3..]);
    }
    if cmd == "install" {
        return compat::version::cli_install(&args[3..]);
    }
    if cmd == "init" {
        return compat::integrations::cli::cli_init_with(&args[3..], || {
            compat::telemetry::begin_action("init", false);
        });
    }
    if cmd == "update" {
        return compat::version_check::cli_update(&args[3..]);
    }
    if cmd == "config" {
        return compat::config_cmd::cli(&args[3..]);
    }
    if cmd == "completion" {
        return compat::completion::cli_completion(&args[3..]);
    }
    if cmd == "__complete" {
        return compat::completion::cli_complete(&args[3..]);
    }
    if cmd == "preset" {
        return compat::preset_cmd::cli(&args[3..]);
    }
    if cmd == "store" {
        return compat::store_cli(&args[3..]);
    }
    if cmd == "workset" {
        return compat::workset_cli(&args[3..]);
    }
    if cmd == "view" {
        return compat::view::cli_view(&args[3..]);
    }
    let mut json = false;
    let mut specs = false;
    let mut strict = false;
    let mut typ = false;
    let mut requirements_only = false;
    let mut no_scenarios = false;
    let mut requirement_raw: Option<String> = None;
    let mut deltas_only = false;
    let mut requirements_only_flag = false;
    let mut diff = false;
    let mut id: Option<String> = None;
    let mut store: Option<String> = None;
    let mut store_path: Option<String> = None;
    let mut i = 3;
    while i < args.len() {
        let argument = args[i].as_str();
        match argument {
            "--json" if !json => json = true,
            "--specs" if !specs => specs = true,
            "--strict" if !strict && cmd == "validate" => strict = true,
            "--requirements" if cmd == "show" => requirements_only = true,
            "--no-scenarios" if cmd == "show" => no_scenarios = true,
            "--deltas-only" if cmd == "show" => deltas_only = true,
            "--requirements-only" if cmd == "show" => requirements_only_flag = true,
            "--diff" if cmd == "show" => diff = true,
            "--no-interactive" if cmd == "show" || cmd == "validate" => {}
            "-r" | "--requirement" if cmd == "show" && i + 1 < args.len() => {
                requirement_raw = Some(args[i + 1].clone());
                i += 1
            }
            value if cmd == "show" && value.starts_with("--requirement=") => {
                requirement_raw = Some(value["--requirement=".len()..].to_owned());
            }
            "--type" if !typ && i + 1 < args.len() && args[i + 1] == "spec" => {
                typ = true;
                i += 1
            }
            "--store" if store.is_none() && i + 1 < args.len() => {
                store = Some(args[i + 1].clone());
                i += 1
            }
            "--store-path" if store_path.is_none() && i + 1 < args.len() => {
                store_path = Some(args[i + 1].clone());
                i += 1
            }
            value if value.starts_with("--store=") && store.is_none() => {
                store = Some(value["--store=".len()..].to_owned());
            }
            value if value.starts_with("--store-path=") && store_path.is_none() => {
                store_path = Some(value["--store-path=".len()..].to_owned());
            }
            value
                if (cmd == "show" || cmd == "validate")
                    && id.is_none()
                    && !value.starts_with('-') =>
            {
                id = Some(value.to_owned())
            }
            _ => {
                eprintln!("unsupported compatibility syntax");
                return 2;
            }
        }
        i += 1;
    }
    let selector = compat::root::Selector { store, store_path };
    match cmd.as_str() {
        "list" if specs && !typ && id.is_none() => {
            compat::telemetry::begin_action("list", json);
            compat::run("list", None, json, false, &selector)
        }
        "show" if !specs && id.is_some() => {
            let mut view = compat::SpecView {
                requirements_only,
                no_scenarios,
                requirement: None,
            };
            if let Some(raw) = &requirement_raw {
                match raw.parse() {
                    Ok(number) => view.requirement = Some(number),
                    Err(_) => return compat::spec_requirement_error(json, raw),
                }
            }
            compat::telemetry::begin_action("show", json);
            if deltas_only {
                eprintln!("Warning: Ignoring flags not applicable to spec: deltasOnly");
            }
            if requirements_only_flag {
                eprintln!("Warning: Ignoring flags not applicable to spec: requirementsOnly");
            }
            if diff {
                eprintln!("Warning: Ignoring flags not applicable to spec: diff");
            }
            compat::run_view("show", id.as_deref(), json, false, &selector, Some(&view))
        }
        "validate" if !specs && id.is_some() => {
            compat::telemetry::begin_action("validate", json);
            compat::run("validate", id.as_deref(), json, strict, &selector)
        }
        _ => {
            eprintln!("unsupported compatibility command or syntax");
            2
        }
    }
}

mod validation_schema;

mod validation_core;
