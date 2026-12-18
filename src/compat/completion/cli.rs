//! `completion` group and hidden `__complete` resolver.

use super::{install, resolver, scripts};
use std::env;
#[cfg(target_os = "linux")]
use std::process::Command;

const SUPPORTED: [&str; 4] = ["zsh", "bash", "fish", "powershell"];

fn usage_error(message: &str) -> i32 {
    eprintln!("error: {message}");
    1
}

fn print_group_help() {
    println!("Usage: pentapro compat openspec completion <command> [options]");
    println!();
    println!("Manage shell completions for the engine");
    println!();
    println!("Commands:");
    println!("  generate [shell]   Generate completion script for a shell (stdout)");
    println!("  install [shell]    Install completion script for a shell");
    println!("  uninstall [shell]  Uninstall completion script for a shell");
    println!();
    println!("Supported shells: zsh, bash, fish, powershell");
}

fn print_generate_help() {
    println!("Usage: pentapro compat openspec completion generate [shell]");
}

fn print_install_help() {
    println!("Usage: pentapro compat openspec completion install [shell] [--verbose]");
}

fn print_uninstall_help() {
    println!("Usage: pentapro compat openspec completion uninstall [shell] [-y/--yes]");
}

fn match_shell(name: &str) -> Option<&'static str> {
    let executable = name
        .trim()
        .to_lowercase()
        .rsplit('/')
        .next()
        .unwrap_or("")
        .trim_start_matches('-')
        .to_owned();
    match executable.as_str() {
        "zsh" => Some("zsh"),
        "bash" => Some("bash"),
        "fish" => Some("fish"),
        _ => None,
    }
}

fn parent_process_name() -> Option<String> {
    #[cfg(target_os = "linux")]
    {
        let stat = std::fs::read_to_string("/proc/self/stat").ok()?;
        let after_name = stat.rsplit_once(") ")?.1;
        let ppid = after_name.split_whitespace().nth(1)?.parse::<u32>().ok()?;
        if ppid <= 1 {
            return None;
        }
        let output = Command::new("ps")
            .args(["-p", &ppid.to_string(), "-o", "comm="])
            .output()
            .ok()?;
        let name = String::from_utf8_lossy(&output.stdout).trim().to_owned();
        if name.is_empty() { None } else { Some(name) }
    }
    #[cfg(not(target_os = "linux"))]
    {
        None
    }
}

pub(crate) fn detect_shell() -> (Option<&'static str>, Option<String>) {
    if let Some(name) = parent_process_name()
        && let Some(shell) = match_shell(&name)
    {
        return (Some(shell), Some(shell.to_owned()));
    }

    if let Some(value) = env::var_os("SHELL").filter(|value| !value.is_empty()) {
        let value = value.to_string_lossy();
        if let Some(shell) = match_shell(&value) {
            return (Some(shell), Some(shell.to_owned()));
        }
        let detected = value
            .rsplit('/')
            .next()
            .unwrap_or(value.as_ref())
            .to_owned();
        return (None, Some(detected));
    }

    if cfg!(target_os = "windows") {
        if let Some(module_path) = env::var_os("PSModulePath") {
            let normalized = module_path
                .to_string_lossy()
                .to_lowercase()
                .replace('/', "\\");
            let personal = normalized.split(';').any(|entry| {
                let entry = entry.trim_end_matches('\\');
                (entry.ends_with("\\windowspowershell\\modules")
                    || entry.ends_with("\\powershell\\modules"))
                    && !entry.contains("\\program files")
            });
            if personal {
                return (Some("powershell"), Some("powershell".to_owned()));
            }
        }
        if env::var_os("COMSPEC")
            .is_some_and(|value| value.to_string_lossy().to_lowercase().contains("cmd.exe"))
        {
            return (None, Some("cmd.exe".to_owned()));
        }
        return (None, None);
    }

    if env::var_os("PSModulePath").is_some_and(|value| !value.is_empty()) {
        return (Some("powershell"), Some("powershell".to_owned()));
    }

    (None, None)
}

fn resolve_shell(shell: Option<&str>, operation: &str) -> Result<&'static str, i32> {
    if let Some(shell) = shell {
        let normalized = shell.to_lowercase();
        return match normalized.as_str() {
            "zsh" => Ok("zsh"),
            "bash" => Ok("bash"),
            "fish" => Ok("fish"),
            "powershell" => Ok("powershell"),
            other => {
                eprintln!(
                    "Error: Shell '{other}' is not supported yet. Currently supported: {}",
                    SUPPORTED.join(", ")
                );
                Err(1)
            }
        };
    }

    let (detected, raw) = detect_shell();
    if let Some(shell) = detected {
        return Ok(shell);
    }
    if let Some(raw) = raw {
        eprintln!(
            "Error: Shell '{raw}' is not supported yet. Currently supported: {}",
            SUPPORTED.join(", ")
        );
        return Err(1);
    }
    eprintln!("Error: Could not auto-detect shell. Please specify shell explicitly.");
    eprintln!("Usage: openspec completion {operation} [shell]");
    eprintln!("Currently supported: {}", SUPPORTED.join(", "));
    Err(1)
}

fn run_generate(args: &[String]) -> i32 {
    let mut shell: Option<&str> = None;
    for argument in args {
        match argument.as_str() {
            "-h" | "--help" => {
                print_generate_help();
                return 0;
            }
            other if other.starts_with('-') => {
                return usage_error(&format!("unknown option '{other}'"));
            }
            other if shell.is_none() => shell = Some(other),
            _ => return usage_error("too many arguments"),
        }
    }
    crate::compat::telemetry::begin_action("completion:generate", false);
    let shell = match resolve_shell(shell, "generate") {
        Ok(shell) => shell,
        Err(code) => return code,
    };
    match scripts::generate(shell) {
        Ok(script) => {
            print!("{script}");
            0
        }
        Err(other) => {
            eprintln!(
                "Error: Shell '{other}' is not supported yet. Currently supported: {}",
                SUPPORTED.join(", ")
            );
            1
        }
    }
}

fn run_install(args: &[String]) -> i32 {
    let mut shell: Option<&str> = None;
    let mut verbose = false;
    for argument in args {
        match argument.as_str() {
            "-h" | "--help" => {
                print_install_help();
                return 0;
            }
            "--verbose" => verbose = true,
            other if other.starts_with('-') => {
                return usage_error(&format!("unknown option '{other}'"));
            }
            other if shell.is_none() => shell = Some(other),
            _ => return usage_error("too many arguments"),
        }
    }
    crate::compat::telemetry::begin_action("completion:install", false);
    let shell = match resolve_shell(shell, "install") {
        Ok(shell) => shell,
        Err(code) => return code,
    };
    install::install_shell(shell, verbose)
}

fn run_uninstall(args: &[String]) -> i32 {
    let mut shell: Option<&str> = None;
    let mut yes = false;
    for argument in args {
        match argument.as_str() {
            "-h" | "--help" => {
                print_uninstall_help();
                return 0;
            }
            "-y" | "--yes" => yes = true,
            other if other.starts_with('-') => {
                return usage_error(&format!("unknown option '{other}'"));
            }
            other if shell.is_none() => shell = Some(other),
            _ => return usage_error("too many arguments"),
        }
    }
    crate::compat::telemetry::begin_action("completion:uninstall", false);
    let shell = match resolve_shell(shell, "uninstall") {
        Ok(shell) => shell,
        Err(code) => return code,
    };
    install::uninstall_shell(shell, yes)
}

pub fn cli_completion(args: &[String]) -> i32 {
    let Some(command) = args.first() else {
        print_group_help();
        return 1;
    };
    let options = &args[1..];
    match command.as_str() {
        "-h" | "--help" => {
            print_group_help();
            0
        }
        "generate" => run_generate(options),
        "install" => run_install(options),
        "uninstall" => run_uninstall(options),
        other => usage_error(&format!("unknown command '{other}'")),
    }
}

pub fn cli_complete(args: &[String]) -> i32 {
    let mut kind: Option<&str> = None;
    for argument in args {
        match argument.as_str() {
            "-h" | "--help" => {
                println!("Usage: pentapro compat openspec __complete <type>");
                return 0;
            }
            other if other.starts_with('-') => {
                return usage_error(&format!("unknown option '{other}'"));
            }
            other if kind.is_none() => kind = Some(other),
            _ => return usage_error("too many arguments"),
        }
    }
    let Some(kind) = kind else {
        return usage_error("missing required argument 'type'");
    };
    let normalized = kind.to_ascii_lowercase();
    let Some(values) = resolver::complete(&normalized) else {
        return 1;
    };
    let description = resolver::description(&normalized).unwrap_or("item");
    for value in values {
        println!("{value}\t{description}");
    }
    0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn supported_shell_matching_is_exact() {
        assert_eq!(match_shell("/bin/zsh"), Some("zsh"));
        assert_eq!(match_shell("-zsh"), Some("zsh"));
        assert_eq!(match_shell("bash"), Some("bash"));
        assert_eq!(match_shell("fish-lsp"), None);
        assert_eq!(match_shell("pwsh"), None);
    }
}
