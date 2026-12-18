//! Completion install/uninstall for the engine-native scripts.
//!
//! Targets use engine file names and marker blocks (`# OPENSPEC:START` /
//! `# OPENSPEC:END`). Backups are timestamped and never restored automatically;
//! uninstall never deletes completion directories (I5-D-11, I5-D-15).

use super::scripts;
use crate::compat::env::Env;
use std::{
    env, fs,
    io::{self, IsTerminal, Write},
    path::{Path, PathBuf},
    time::{SystemTime, UNIX_EPOCH},
};

const START: &str = "# OPENSPEC:START";
const END: &str = "# OPENSPEC:END";
const ZSH_CONFIG: &str = "# OpenSpec shell completions configuration";
const RELOAD_NOTE: &str = "Restart your shell or run:";

#[derive(Debug)]
pub struct InstallOutcome {
    pub success: bool,
    pub message: String,
    pub installed_path: Option<PathBuf>,
    pub backup_path: Option<PathBuf>,
    pub config_updated: bool,
    pub config_warning: Option<String>,
}

struct Target {
    script: PathBuf,
    /// rc/profile file and managed block, when the shell needs one.
    config: Option<(PathBuf, String)>,
}

fn home() -> PathBuf {
    Env::capture().home.unwrap_or_else(|| PathBuf::from("~"))
}

fn expand_home(path: &Path) -> PathBuf {
    let text = path.to_string_lossy();
    if let Some(rest) = text.strip_prefix("~/") {
        return home().join(rest);
    }
    path.to_path_buf()
}

fn shell_quote(value: &Path) -> String {
    let text = value.to_string_lossy();
    format!("'{}'", text.replace('\'', "'\\''"))
}

fn zsh_target() -> Target {
    let home = home();
    let oh_my_zsh = env::var_os("ZSH").is_some() || home.join(".oh-my-zsh").is_dir();
    if oh_my_zsh {
        let root = env::var_os("ZSH")
            .map(PathBuf::from)
            .unwrap_or_else(|| home.join(".oh-my-zsh"));
        let custom = env::var_os("ZSH_CUSTOM")
            .map(PathBuf::from)
            .unwrap_or_else(|| root.join("custom"));
        return Target {
            script: custom.join("completions").join("_pentapro"),
            config: None,
        };
    }

    let script = home.join(".zsh/completions/_pentapro");
    let zdotdir = env::var_os("ZDOTDIR").map(PathBuf::from);
    let zshrc = match zdotdir {
        Some(dir) if dir.is_absolute() => dir.join(".zshrc"),
        _ => home.join(".zshrc"),
    };
    let directory = script.parent().unwrap_or(Path::new("."));
    let block = [
        ZSH_CONFIG.to_owned(),
        format!("fpath=({} $fpath)", shell_quote(directory)),
        "autoload -Uz compinit".to_owned(),
        "compinit".to_owned(),
    ]
    .join("\n");
    Target {
        script,
        config: Some((zshrc, block)),
    }
}

fn bash_target() -> Target {
    let home = home();
    let script = home
        .join(".local/share/bash-completion/completions")
        .join("pentapro");
    let directory = script.parent().unwrap_or(Path::new("."));
    let quoted = shell_quote(directory);
    let block = [
        ZSH_CONFIG.to_owned(),
        format!("if [ -d {quoted} ]; then"),
        format!("  for f in {quoted}/*; do"),
        "    [ -f \"$f\" ] && . \"$f\"".to_owned(),
        "  done".to_owned(),
        "fi".to_owned(),
    ]
    .join("\n");
    Target {
        script,
        config: Some((home.join(".bashrc"), block)),
    }
}

fn fish_target() -> Target {
    Target {
        script: home()
            .join(".config/fish/completions")
            .join("pentapro.fish"),
        config: None,
    }
}

fn powershell_profiles() -> Vec<PathBuf> {
    if let Some(profile) = env::var_os("PROFILE").filter(|value| !value.is_empty()) {
        return vec![expand_home(Path::new(&profile))];
    }
    let home = home();
    if cfg!(target_os = "windows") {
        vec![
            home.join("Documents/PowerShell/Microsoft.PowerShell_profile.ps1"),
            home.join("Documents/WindowsPowerShell/Microsoft.PowerShell_profile.ps1"),
        ]
    } else {
        vec![home.join(".config/powershell/Microsoft.PowerShell_profile.ps1")]
    }
}

fn powershell_target() -> Target {
    let profile = powershell_profiles()
        .into_iter()
        .next()
        .unwrap_or_else(|| home().join(".config/powershell/Microsoft.PowerShell_profile.ps1"));
    let directory = profile.parent().unwrap_or(Path::new(".")).to_path_buf();
    let script = directory.join("PentaproCompletion.ps1");
    let block = [
        ZSH_CONFIG.to_owned(),
        format!("if (Test-Path \"{}\") {{", script.display()),
        format!("    . \"{}\"", script.display()),
        "}".to_owned(),
    ]
    .join("\n");
    Target {
        script,
        config: Some((profile, block)),
    }
}

fn target(shell: &str) -> Option<Target> {
    match shell {
        "zsh" => Some(zsh_target()),
        "bash" => Some(bash_target()),
        "fish" => Some(fish_target()),
        "powershell" => Some(powershell_target()),
        _ => None,
    }
}

/// Whether the Engine-native completion script for `shell` is a regular file.
/// Used by the first-run completion tip; unexpected filesystem errors surface
/// as `Err` so the caller shows the tip instead of retiring it.
pub(crate) fn is_installed_for_tip(shell: &str) -> Result<bool, ()> {
    let Some(target) = target(shell) else {
        return Err(());
    };
    match fs::metadata(&target.script) {
        Ok(metadata) => Ok(metadata.is_file()),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(false),
        Err(_) => Err(()),
    }
}

fn civil_from_days(days: i64) -> (i64, u32, u32) {
    let z = days + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    (if m <= 2 { y + 1 } else { y }, m, d)
}

fn iso_timestamp() -> String {
    let seconds = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs() as i64;
    let days = seconds.div_euclid(86_400);
    let seconds_of_day = seconds.rem_euclid(86_400);
    let (year, month, day) = civil_from_days(days);
    format!(
        "{year:04}-{month:02}-{day:02}T{:02}-{:02}-{:02}-000Z",
        seconds_of_day / 3600,
        (seconds_of_day % 3600) / 60,
        seconds_of_day % 60
    )
}

fn backup(path: &Path) -> io::Result<PathBuf> {
    let timestamp = iso_timestamp();
    let mut candidate = PathBuf::from(format!("{}.backup-{timestamp}", path.display()));
    let mut counter = 1;
    while candidate.exists() {
        candidate = PathBuf::from(format!("{}.backup-{timestamp}-{counter}", path.display()));
        counter += 1;
    }
    fs::copy(path, &candidate)?;
    Ok(candidate)
}

fn line_ending(content: &str) -> &'static str {
    if content.contains("\r\n") {
        "\r\n"
    } else {
        "\n"
    }
}

fn lines_with_endings(content: &str) -> Vec<String> {
    let mut lines = Vec::new();
    let mut start = 0;
    for (index, byte) in content.bytes().enumerate() {
        if byte == b'\n' {
            lines.push(content[start..=index].to_owned());
            start = index + 1;
        }
    }
    if start < content.len() {
        lines.push(content[start..].to_owned());
    }
    lines
}

fn marker_index(lines: &[String], marker: &str, from: usize) -> Option<usize> {
    lines
        .iter()
        .enumerate()
        .skip(from)
        .find(|(_, line)| line.trim_end() == marker)
        .map(|(index, _)| index)
}

fn insert_block(content: &str, block: &str) -> Result<String, String> {
    let ending = line_ending(content);
    let lines = lines_with_endings(content);
    let start = marker_index(&lines, START, 0);
    let end = start.and_then(|start| marker_index(&lines, END, start + 1));
    let block_lines = block.lines().collect::<Vec<_>>();
    match (start, end) {
        (Some(start), Some(end)) => {
            let mut output = String::new();
            output.push_str(&lines[..start].concat());
            output.push_str(START);
            output.push_str(ending);
            for line in &block_lines {
                output.push_str(line);
                output.push_str(ending);
            }
            output.push_str(END);
            output.push_str(ending);
            output.push_str(&lines[end + 1..].concat());
            Ok(output)
        }
        (None, None) => {
            let mut output = String::new();
            output.push_str(START);
            output.push_str(ending);
            for line in &block_lines {
                output.push_str(line);
                output.push_str(ending);
            }
            output.push_str(END);
            output.push_str(ending);
            output.push_str(ending);
            output.push_str(content);
            Ok(output)
        }
        _ => Err(format!(
            "Invalid marker state in the target file. Found start: {}, found end: {}",
            start.is_some(),
            end.is_some()
        )),
    }
}

fn remove_block(content: &str) -> Result<(String, bool), String> {
    let lines = lines_with_endings(content);
    let Some(start) = marker_index(&lines, START, 0) else {
        return Ok((content.to_owned(), false));
    };
    let Some(end) = marker_index(&lines, END, start + 1) else {
        return Err(
            "Invalid marker state in the target file. Found start: true, found end: false"
                .to_owned(),
        );
    };
    let mut stop = end + 1;
    if lines.get(stop).is_some_and(|line| line.trim().is_empty()) {
        stop += 1;
    }
    let output = format!("{}{}", lines[..start].concat(), lines[stop..].concat());
    Ok((output, true))
}

fn write_if_writable(path: &Path, text: &str) -> io::Result<()> {
    if path.exists() && path.metadata()?.permissions().readonly() {
        return Err(io::Error::new(
            io::ErrorKind::PermissionDenied,
            format!("{} is not writable", path.display()),
        ));
    }
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::write(path, text)
}

fn configure(shell: &str, target: &Target) -> Result<bool, String> {
    let Some((config_path, block)) = &target.config else {
        return Ok(false);
    };
    if shell != "powershell"
        && env::var_os("OPENSPEC_NO_AUTO_CONFIG").is_some_and(|value| value == "1")
    {
        return Ok(false);
    }
    let existing = fs::read_to_string(config_path).unwrap_or_default();
    let updated = insert_block(&existing, block)?;
    write_if_writable(config_path, &updated)
        .map_err(|error| format!("Unable to configure {}: {error}", config_path.display()))?;
    Ok(true)
}

fn deconfigure(shell: &str, target: &Target) -> Result<bool, String> {
    let Some((config_path, _)) = &target.config else {
        return Ok(false);
    };
    if shell != "powershell"
        && env::var_os("OPENSPEC_NO_AUTO_CONFIG").is_some_and(|value| value == "1")
    {
        return Ok(false);
    }
    let Ok(existing) = fs::read_to_string(config_path) else {
        return Ok(false);
    };
    let (updated, removed) = remove_block(&existing)?;
    if removed {
        write_if_writable(config_path, &updated)
            .map_err(|error| format!("Unable to clean {}: {error}", config_path.display()))?;
    }
    Ok(removed)
}

fn install(shell: &str) -> InstallOutcome {
    let Some(target) = target(shell) else {
        return InstallOutcome {
            success: false,
            message: format!("Unsupported shell '{shell}'"),
            installed_path: None,
            backup_path: None,
            config_updated: false,
            config_warning: None,
        };
    };
    let script = match scripts::generate(shell) {
        Ok(script) => script,
        Err(_) => {
            return InstallOutcome {
                success: false,
                message: format!("Failed to generate the {shell} completion script"),
                installed_path: None,
                backup_path: None,
                config_updated: false,
                config_warning: None,
            };
        }
    };

    let existing = fs::read_to_string(&target.script).ok();
    if existing.as_deref() == Some(script.as_str()) {
        return InstallOutcome {
            success: true,
            message: "Completion script is already installed (up to date)".to_owned(),
            installed_path: Some(target.script),
            backup_path: None,
            config_updated: false,
            config_warning: None,
        };
    }

    let backup_path = if existing.is_some() {
        match backup(&target.script) {
            Ok(path) => Some(path),
            Err(error) => {
                return InstallOutcome {
                    success: false,
                    message: format!("Failed to back up the existing completion script: {error}"),
                    installed_path: None,
                    backup_path: None,
                    config_updated: false,
                    config_warning: None,
                };
            }
        }
    } else {
        None
    };

    if let Err(error) = write_if_writable(&target.script, &script) {
        return InstallOutcome {
            success: false,
            message: format!("Failed to install completion script: {error}"),
            installed_path: None,
            backup_path,
            config_updated: false,
            config_warning: None,
        };
    }

    let auto_disabled = shell != "powershell"
        && env::var_os("OPENSPEC_NO_AUTO_CONFIG").is_some_and(|value| value == "1");
    let (config_updated, config_warning) = if auto_disabled {
        (
            false,
            Some(
                "Automatic shell configuration is disabled by OPENSPEC_NO_AUTO_CONFIG=1."
                    .to_owned(),
            ),
        )
    } else {
        match configure(shell, &target) {
            Ok(updated) => (updated, None),
            Err(message) => (false, Some(message)),
        }
    };

    let message = if existing.is_some() {
        if backup_path.is_some() {
            "Completion script updated successfully (previous version backed up)".to_owned()
        } else {
            "Completion script updated successfully".to_owned()
        }
    } else {
        match shell {
            "zsh" if config_updated => {
                "Completion script installed and .zshrc configured successfully".to_owned()
            }
            "zsh" => "Completion script installed successfully for Zsh".to_owned(),
            "bash" if config_updated => {
                "Completion script installed and .bashrc configured successfully".to_owned()
            }
            "bash" => "Completion script installed successfully for Bash".to_owned(),
            "fish" => "Completion script installed successfully for Fish".to_owned(),
            "powershell" if config_updated => {
                "Completion script installed and PowerShell profile configured successfully"
                    .to_owned()
            }
            _ => "Completion script installed successfully for PowerShell".to_owned(),
        }
    };

    InstallOutcome {
        success: true,
        message,
        installed_path: Some(target.script),
        backup_path,
        config_updated,
        config_warning,
    }
}

fn uninstall(shell: &str) -> (bool, String) {
    let Some(target) = target(shell) else {
        return (false, format!("Unsupported shell '{shell}'"));
    };
    let script_removed = match fs::remove_file(&target.script) {
        Ok(()) => true,
        Err(error) if error.kind() == io::ErrorKind::NotFound => false,
        Err(error) => {
            return (
                false,
                format!("Failed to uninstall completion script: {error}"),
            );
        }
    };

    let config_removed = match deconfigure(shell, &target) {
        Ok(removed) => removed,
        Err(message) => return (false, message),
    };

    if shell == "bash" && !script_removed {
        return (false, "Completion script is not installed".to_owned());
    }
    if !script_removed && !config_removed {
        return (false, "Completion script is not installed".to_owned());
    }

    let mut messages = Vec::new();
    if script_removed && shell == "zsh" {
        messages.push(format!(
            "Completion script removed from {}",
            target.script.display()
        ));
    }
    if config_removed && let Some((path, _)) = &target.config {
        messages.push(format!(
            "Removed OpenSpec configuration from {}",
            path.display()
        ));
    }
    if shell != "zsh" {
        return (
            true,
            "Completion script uninstalled successfully".to_owned(),
        );
    }
    if messages.is_empty() {
        return (false, "Completion script is not installed".to_owned());
    }
    (true, messages.join(". "))
}

fn print_outcome(outcome: &InstallOutcome, shell: &str, verbose: bool) {
    if outcome.success {
        println!("✓ {}", outcome.message);
    } else {
        eprintln!("✗ {}", outcome.message);
    }
    if !outcome.success {
        return;
    }
    if let Some(warning) = &outcome.config_warning {
        println!("⚠ {warning}");
        println!("To enable completions manually, add the OpenSpec block to your shell profile.");
    }
    if verbose {
        if let Some(path) = &outcome.installed_path {
            println!("  Installed to: {}", path.display());
        }
        if let Some(path) = &outcome.backup_path {
            println!("  Backup created: {}", path.display());
        }
        if outcome.config_updated {
            let label = match shell {
                "zsh" => "~/.zshrc",
                "bash" => "~/.bashrc",
                "powershell" => "$PROFILE",
                _ => "config file",
            };
            println!("  {label} configured automatically");
        }
    }
    if outcome.config_updated {
        println!();
        let reload = match shell {
            "zsh" => "exec zsh".to_owned(),
            "bash" => "exec bash".to_owned(),
            "fish" => "exec fish".to_owned(),
            "powershell" => ". $PROFILE".to_owned(),
            other => format!("restart your {other} shell"),
        };
        println!("{RELOAD_NOTE} {reload}");
    }
}

fn confirm_uninstall(shell: &str) -> Option<bool> {
    if !io::stdin().is_terminal() {
        eprintln!(
            "Error: Uninstall requires confirmation. Pass -y/--yes when not running in a terminal."
        );
        return None;
    }
    let label = match shell {
        "zsh" => "~/.zshrc",
        "bash" => "~/.bashrc",
        "fish" => "Fish configuration",
        "powershell" => "$PROFILE",
        other => other,
    };
    print!("Remove OpenSpec configuration from {label}? (y/N) ");
    let _ = io::stdout().flush();
    let mut input = String::new();
    match io::stdin().read_line(&mut input) {
        Ok(_) => Some(matches!(
            input.trim().to_ascii_lowercase().as_str(),
            "y" | "yes"
        )),
        Err(_) => None,
    }
}

pub fn install_shell(shell: &str, verbose: bool) -> i32 {
    let outcome = install(shell);
    print_outcome(&outcome, shell, verbose);
    if outcome.success { 0 } else { 1 }
}

pub fn uninstall_shell(shell: &str, yes: bool) -> i32 {
    if !yes {
        match confirm_uninstall(shell) {
            Some(true) => {}
            Some(false) => {
                println!("Uninstall cancelled.");
                return 0;
            }
            None => return 1,
        }
    }
    let (success, message) = uninstall(shell);
    if success {
        println!("✓ {message}");
        0
    } else {
        eprintln!("✗ {message}");
        1
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn marker_block_round_trips_lf_and_crlf() {
        for ending in ["\n", "\r\n"] {
            let original = format!("before{ending}after{ending}");
            let block = format!("line one{}line two", ending);
            let inserted = insert_block(&original, &block).unwrap();
            assert!(inserted.contains(START));
            assert!(inserted.contains(END));
            let (removed, changed) = remove_block(&inserted).unwrap();
            assert!(changed);
            assert_eq!(removed, original);
        }
    }

    #[test]
    fn marker_block_is_replaced_not_duplicated() {
        let original = "keep\n";
        let first = insert_block(original, "one").unwrap();
        let second = insert_block(&first, "two").unwrap();
        assert_eq!(second.matches(START).count(), 1);
        assert!(second.contains("two"));
        assert!(!second.contains("one"));
    }

    #[test]
    fn half_markers_are_rejected() {
        assert!(insert_block("# OPENSPEC:START\nbody\n", "x").is_err());
        assert!(remove_block("# OPENSPEC:END\n").unwrap().0 == "# OPENSPEC:END\n");
    }

    #[test]
    fn timestamp_shape_is_stable() {
        let value = iso_timestamp();
        assert_eq!(value.len(), 24, "{value}");
        assert!(value.ends_with('Z'));
    }
}
