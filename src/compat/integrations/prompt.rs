//! Functional TTY tool picker for `init` (I5-INIT-09, I5-R18).
//!
//! The pinned prompt is a searchable multi-select; under I5-D-05 the rendering
//! is functional but the content, ordering, defaults and validation match:
//! configured tools are pre-selected, project-detected tools are pre-selected
//! only on first setup, machine-agent detections are shown, at least one tool
//! is required, and an empty search points at the universal target.

use std::io::Write;
use std::path::Path;

use super::{
    HostEnv, IntegrationError,
    catalog::{self, Tool},
};

#[derive(Debug, Clone)]
pub struct Choice {
    pub value: String,
    pub name: String,
    pub aliases: Vec<String>,
    pub configured: bool,
    pub detected: bool,
    pub pre_selected: bool,
}

/// Project-local detections plus machine-agent detections from the catalog's
/// installer global skill directory.
pub fn detected_ids(project_detected: &[&Tool], env: &HostEnv) -> Vec<String> {
    let mut ids: Vec<String> = project_detected
        .iter()
        .map(|tool| tool.value.clone())
        .collect();
    if let Some(home) = env.home_dir() {
        for tool in catalog::tools() {
            let Some(relative) = &tool.installer_global_skills_dir_relative else {
                continue;
            };
            let global = home.join(relative);
            let exists = global.parent().map(Path::exists).unwrap_or(false) || global.exists();
            if exists && !ids.iter().any(|id| id == &tool.value) {
                ids.push(tool.value.clone());
            }
        }
    }
    ids
}

pub fn build_choices(
    project_detected: &[&Tool],
    configured: &[String],
    env: &HostEnv,
    extend_mode: bool,
) -> Vec<Choice> {
    let detected = detected_ids(project_detected, env);
    let configured_ids: Vec<&str> = configured.iter().map(String::as_str).collect();
    let first_setup = !extend_mode && configured_ids.is_empty();
    let mut choices: Vec<Choice> = catalog::tools()
        .iter()
        .map(|tool| {
            let is_configured = configured_ids.contains(&tool.value.as_str());
            let is_detected = detected.iter().any(|id| id == &tool.value);
            Choice {
                value: tool.value.clone(),
                name: tool.name.clone(),
                aliases: tool.search_aliases.clone(),
                configured: is_configured,
                detected: is_detected,
                pre_selected: is_configured || (first_setup && is_detected && !is_configured),
            }
        })
        .collect();
    // Configured first, then detected (not configured), then the rest; the
    // pinned sort is stable, so catalog order survives within each group.
    choices.sort_by_key(|choice| {
        if choice.configured {
            0
        } else if choice.detected {
            1
        } else {
            2
        }
    });
    choices
}

pub fn pick_tools(
    _project: &Path,
    project_detected: &[&Tool],
    configured: &[String],
    env: &HostEnv,
    extend_mode: bool,
) -> Result<Vec<String>, IntegrationError> {
    let choices = build_choices(project_detected, configured, env, extend_mode);
    let first_setup = !extend_mode && configured.is_empty();
    let universal_hint = catalog::universal_tool().map(|tool| {
        format!(
            "Tool not listed? Clear the search and pick \"{}\".",
            tool.name
        )
    });
    let mut selected: Vec<String> = choices
        .iter()
        .filter(|choice| choice.pre_selected)
        .map(|choice| choice.value.clone())
        .collect();
    let mut filter = String::new();

    println!("Select tools to set up ({} available)", choices.len());
    let configured_names: Vec<&str> = choices
        .iter()
        .filter(|choice| choice.configured)
        .map(|choice| choice.name.as_str())
        .collect();
    if !configured_names.is_empty() {
        println!(
            "OpenSpec configured: {} (pre-selected)",
            configured_names.join(", ")
        );
    }
    let detected_names: Vec<&str> = choices
        .iter()
        .filter(|choice| choice.detected && !choice.configured)
        .map(|choice| choice.name.as_str())
        .collect();
    if !detected_names.is_empty() {
        println!(
            "Detected tool directories: {} ({})",
            detected_names.join(", "),
            if first_setup {
                "pre-selected for first-time setup"
            } else {
                "not pre-selected"
            }
        );
    }

    loop {
        let term = filter.trim().to_lowercase();
        let visible: Vec<&Choice> = choices
            .iter()
            .filter(|choice| {
                term.is_empty()
                    || choice.name.to_lowercase().contains(&term)
                    || choice.value.to_lowercase().contains(&term)
                    || choice
                        .aliases
                        .iter()
                        .any(|alias| alias.to_lowercase().contains(&term))
            })
            .collect();
        if visible.is_empty() {
            println!("No matching tools.");
            if let Some(hint) = &universal_hint {
                println!("{hint}");
            }
        } else {
            for (index, choice) in visible.iter().take(15).enumerate() {
                let marker = if selected.iter().any(|id| id == &choice.value) {
                    "x"
                } else {
                    " "
                };
                println!("  {}. [{}] {}", index + 1, marker, choice.name);
            }
            if visible.len() > 15 {
                println!("  ... {} more (type to search)", visible.len() - 15);
            }
        }
        print!("> ");
        let _ = std::io::stdout().flush();
        let mut line = String::new();
        let read = std::io::stdin()
            .read_line(&mut line)
            .map_err(|error| IntegrationError::new("prompt_io", error.to_string()))?;
        if read == 0 {
            return Err(IntegrationError::new(
                "prompt_eof",
                "Closed stdin before selecting tools.",
            ));
        }
        let line = line.trim();
        if line.is_empty() {
            if selected.is_empty() {
                println!("Select at least one tool");
                continue;
            }
            return Ok(selected);
        }
        let tokens: Vec<&str> = line
            .split([',', ' ', '\t'])
            .filter(|token| !token.is_empty())
            .collect();
        if !tokens.is_empty() && tokens.iter().all(|token| token.parse::<usize>().is_ok()) {
            for token in tokens {
                let Ok(number) = token.parse::<usize>() else {
                    continue;
                };
                if number == 0 || number > visible.len() {
                    continue;
                }
                let value = visible[number - 1].value.clone();
                if let Some(position) = selected.iter().position(|id| id == &value) {
                    selected.remove(position);
                } else {
                    selected.push(value);
                }
            }
            continue;
        }
        filter = line.to_owned();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn choices_preselect_configured_and_first_setup_detected() {
        let claude = catalog::tool("claude").unwrap();
        let bob = catalog::tool("bob").unwrap();
        let env = HostEnv::default();
        let choices = build_choices(&[claude, bob], &["bob".to_owned()], &env, false);
        let by_value = |value: &str| choices.iter().find(|choice| choice.value == value).unwrap();
        assert!(by_value("bob").pre_selected);
        assert!(
            !by_value("claude").pre_selected,
            "detected is not preselected when configured exist"
        );
        assert_eq!(choices[0].value, "bob", "configured choices sort first");
        assert_eq!(choices[1].value, "claude");
    }

    #[test]
    fn first_setup_preselects_project_detected() {
        let claude = catalog::tool("claude").unwrap();
        let env = HostEnv::default();
        let choices = build_choices(&[claude], &[], &env, false);
        let claude = choices
            .iter()
            .find(|choice| choice.value == "claude")
            .unwrap();
        assert!(claude.pre_selected);
    }

    #[test]
    fn later_setup_does_not_preselect_detected() {
        let claude = catalog::tool("claude").unwrap();
        let env = HostEnv::default();
        let choices = build_choices(&[claude], &[], &env, true);
        let claude = choices
            .iter()
            .find(|choice| choice.value == "claude")
            .unwrap();
        assert!(!claude.pre_selected);
    }
}
