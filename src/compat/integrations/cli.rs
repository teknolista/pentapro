//! Command-line adapters for `init` and `update`.
//!
//! Argument parsing, human/JSON rendering and exit mapping live here; the
//! integration flows own the filesystem effects and diagnostics.

use super::{HostEnv, InitOptions, IntegrationError, UpdateOptions, init, plan_json_text, update};
use std::path::PathBuf;

fn usage_error(message: &str) -> i32 {
    eprintln!("error: {message}");
    1
}

fn print_init_help() {
    println!("Usage: pentapro compat openspec init [path] [options]");
    println!();
    println!("Initialize OpenSpec in your project");
    println!();
    println!("Options:");
    println!(
        "  --tools <ids>              Configure AI tools non-interactively (all, none, or comma-separated ids)"
    );
    println!("  --language <language>      Write new OpenSpec artifacts in this language");
    println!(
        "  --force                    Clean up legacy files and discard affected global skill edits without prompting"
    );
    println!("  --profile <core|custom>    Override global config profile");
    println!("  --no-animation             Show a static welcome screen");
    println!("  --copilot-cloud            Generate GitHub Copilot cloud files");
    println!("  --no-copilot-cloud         Skip GitHub Copilot cloud files");
    println!("  --scope <project|global>   Where the skills go: this project or this machine");
    println!("  -h, --help                 Show this help");
}

fn print_update_help() {
    println!("Usage: pentapro compat openspec update [path] [options]");
    println!();
    println!("Update OpenSpec instruction files");
    println!();
    println!("Options:");
    println!(
        "  --force       Rewrite current skills and discard affected global skill edits without prompting"
    );
    println!("  --dry-run     Report what the update would change without writing anything");
    println!("  --json        With --dry-run, print the planned changes as JSON");
    println!("  -h, --help    Show this help");
}

fn take_value(args: &[String], index: &mut usize, name: &str) -> Result<String, i32> {
    if *index + 1 >= args.len() {
        return Err(usage_error(&format!("option '{name}' argument missing")));
    }
    *index += 1;
    Ok(args[*index].clone())
}

fn init_options(args: &[String]) -> Result<InitOptions, i32> {
    let mut options = InitOptions {
        path: None,
        tools: None,
        language: None,
        force: false,
        profile: None,
        no_animation: false,
        copilot_cloud: None,
        scope: None,
    };
    let mut index = 0;
    while index < args.len() {
        let argument = args[index].as_str();
        match argument {
            "-h" | "--help" => {
                print_init_help();
                return Err(0);
            }
            "--force" => options.force = true,
            "--no-animation" => options.no_animation = true,
            "--copilot-cloud" => options.copilot_cloud = Some(true),
            "--no-copilot-cloud" => options.copilot_cloud = Some(false),
            "--tools" => options.tools = Some(take_value(args, &mut index, "--tools")?),
            "--language" => options.language = Some(take_value(args, &mut index, "--language")?),
            "--profile" => options.profile = Some(take_value(args, &mut index, "--profile")?),
            "--scope" => options.scope = Some(take_value(args, &mut index, "--scope")?),
            value if value.starts_with("--tools=") => {
                options.tools = Some(value["--tools=".len()..].to_owned())
            }
            value if value.starts_with("--language=") => {
                options.language = Some(value["--language=".len()..].to_owned())
            }
            value if value.starts_with("--profile=") => {
                options.profile = Some(value["--profile=".len()..].to_owned())
            }
            value if value.starts_with("--scope=") => {
                options.scope = Some(value["--scope=".len()..].to_owned())
            }
            other if other.starts_with('-') => {
                return Err(usage_error(&format!("unknown option '{other}'")));
            }
            other if options.path.is_none() => options.path = Some(PathBuf::from(other)),
            _ => return Err(usage_error("too many arguments")),
        }
        index += 1;
    }
    Ok(options)
}

fn update_options(args: &[String]) -> Result<UpdateOptions, i32> {
    let mut options = UpdateOptions {
        path: None,
        force: false,
        dry_run: false,
        json: false,
    };
    let mut index = 0;
    while index < args.len() {
        let argument = args[index].as_str();
        match argument {
            "-h" | "--help" => {
                print_update_help();
                return Err(0);
            }
            "--force" => options.force = true,
            "--dry-run" => options.dry_run = true,
            "--json" => options.json = true,
            other if other.starts_with('-') => {
                return Err(usage_error(&format!("unknown option '{other}'")));
            }
            other if options.path.is_none() => options.path = Some(PathBuf::from(other)),
            _ => return Err(usage_error("too many arguments")),
        }
        index += 1;
    }
    Ok(options)
}

fn print_error(error: &IntegrationError) {
    eprintln!("✖ Error: {}", error.message);
    if let Some(fix) = &error.fix {
        eprintln!("Fix: {fix}");
    }
}

pub fn cli_init(args: &[String]) -> i32 {
    cli_init_with(args, || {})
}

pub fn cli_init_with(args: &[String], on_parsed: impl FnOnce()) -> i32 {
    let options = match init_options(args) {
        Ok(options) => options,
        Err(code) => return code,
    };
    on_parsed();
    match init::run(&HostEnv::capture(), &options) {
        Ok(outcome) => {
            for line in &outcome.stderr_lines {
                eprintln!("{line}");
            }
            for line in &outcome.lines {
                println!("{line}");
            }
            if outcome.failed > 0 { 1 } else { 0 }
        }
        Err(error) => {
            print_error(&error);
            1
        }
    }
}

pub fn cli_update(args: &[String]) -> i32 {
    let options = match update_options(args) {
        Ok(options) => options,
        Err(code) => return code,
    };
    if options.json && !options.dry_run {
        eprintln!("--json is only available with --dry-run.");
        return 1;
    }
    match update::run(&HostEnv::capture(), &options) {
        Ok(outcome) => {
            if options.json {
                if let Some(plan) = &outcome.plan {
                    print!("{}", plan_json_text(plan));
                }
            } else {
                for line in &outcome.lines {
                    println!("{line}");
                }
            }
            outcome.exit_code
        }
        Err(error) => {
            if options.json {
                print!("{}", update::json_error_payload(&error));
            } else {
                print_error(&error);
            }
            1
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn init_flag_parsing_preserves_values_and_rejects_unknowns() {
        let options = init_options(&[
            "target".to_owned(),
            "--tools".to_owned(),
            "claude,codex".to_owned(),
            "--scope=project".to_owned(),
            "--force".to_owned(),
        ])
        .expect("options");
        assert_eq!(options.path, Some(PathBuf::from("target")));
        assert_eq!(options.tools.as_deref(), Some("claude,codex"));
        assert_eq!(options.scope.as_deref(), Some("project"));
        assert!(options.force);
        assert!(init_options(&["--no-interactive".to_owned()]).is_err());
    }

    #[test]
    fn update_flag_parsing() {
        let options =
            update_options(&[".".to_owned(), "--dry-run".to_owned(), "--json".to_owned()])
                .expect("options");
        assert!(options.dry_run && options.json && !options.force);
    }

    #[test]
    fn error_json_is_one_document_with_status() {
        let error =
            IntegrationError::new("update_error", "--json is only available with --dry-run.");
        let text = update::json_error_payload(&error);
        let value: serde_json::Value = serde_json::from_str(&text).unwrap();
        assert_eq!(value["changes"], serde_json::json!([]));
        assert_eq!(value["status"][0]["code"], "update_error");
        let order = ["\"changes\"", "\"notes\"", "\"failures\"", "\"status\""]
            .iter()
            .map(|key| text.find(key).unwrap())
            .collect::<Vec<_>>();
        assert!(order.windows(2).all(|pair| pair[0] < pair[1]));
    }
}
