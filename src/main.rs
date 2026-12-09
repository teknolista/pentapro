mod bundle;
mod closeout;
mod compat;
mod events;
mod factory;
mod host;
mod lessons;
mod metrics;
mod native;
mod plan;
mod profile;
mod receipts;
mod run_state;
mod setup;
mod spec_parser;
mod strict_json;
mod tdd;
mod time_util;
use clap::{Parser, Subcommand};
use serde_json::json;
use std::path::PathBuf;

#[derive(Parser)]
#[command(
    name = "pentapro",
    version,
    about = "Local PentaPRO specification tools",
    after_help = "Native project automation (I8):\n  pentapro host inventory|diagnose\n  pentapro setup plan|apply|recover\n  pentapro bundle inventory|verify\n  pentapro lessons check|candidates\n  pentapro profile resolve\n  pentapro metrics record|summarize\n\nRun 'pentapro <family> --help' for family usage."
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
    let raw: Vec<std::ffi::OsString> = std::env::args_os().skip(1).collect();
    if raw.first().and_then(|value| value.to_str()) == Some("receipt") {
        std::process::exit(receipts::cli_os(&raw[1..]));
    }
    let mut args: Vec<String> = raw
        .iter()
        .map(|value| value.to_string_lossy().into_owned())
        .collect();
    // Normalize leading global options for the native run-scoped commands.
    let mut leading = Vec::new();
    loop {
        match args.first().map(String::as_str) {
            Some("--json") => {
                leading.push(args.remove(0));
            }
            Some("--project") if args.len() >= 2 => {
                leading.push(args.remove(0));
                leading.push(args.remove(0));
            }
            _ => break,
        }
    }
    if !leading.is_empty()
        && args.first().is_some_and(|value| {
            [
                "run", "events", "receipt", "task", "tdd", "change", "closeout", "delivery",
                "host", "setup", "bundle", "lessons", "profile", "metrics",
            ]
            .contains(&value.as_str())
        })
    {
        let mut normalized = Vec::new();
        normalized.push(args.remove(0));
        normalized.extend(args);
        normalized.extend(leading);
        args = normalized;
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
    if args
        .first()
        .is_some_and(|x| matches!(x.as_str(), "change" | "closeout" | "delivery"))
    {
        std::process::exit(closeout::cli(&args));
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

fn compat_cli(args: &[String]) -> i32 {
    if args == ["compat", "--help"] || args == ["compat", "openspec", "--help"] {
        println!(
            "Usage: pentapro compat openspec <list --specs|show ID --type spec|validate ID --type spec|view|init|update|store <command>|workset <command>|config <command>|completion <command>|version|install> [--json] [--strict] [--store <id>]"
        );
        return 0;
    }
    if args.len() < 3 || args[1] != "openspec" {
        eprintln!("unsupported compatibility syntax");
        return 2;
    }
    if args.len() >= 4 && args[2] == "--no-color" && args[3] == "view" {
        let mut view_args = Vec::with_capacity(args.len() - 3);
        view_args.push("--no-color".to_owned());
        view_args.extend_from_slice(&args[4..]);
        return compat::view::cli_view(&view_args);
    }
    let cmd = &args[2];
    if cmd == "--version" || cmd == "-V" {
        return compat::version::cli_version(&[]);
    }
    if cmd == "version" {
        return compat::version::cli_version(&args[3..]);
    }
    if cmd == "install" {
        return compat::version::cli_install(&args[3..]);
    }
    if cmd == "init" {
        return compat::integrations::cli::cli_init(&args[3..]);
    }
    if cmd == "update" {
        return compat::integrations::cli::cli_update(&args[3..]);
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
            compat::run("list", None, json, false, &selector)
        }
        "show" if typ && !specs && id.is_some() => {
            compat::run("show", id.as_deref(), json, false, &selector)
        }
        "validate" if typ && !specs && id.is_some() => {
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
