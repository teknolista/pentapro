//! The workset opener table: built-ins plus global `openers` overrides.
//!
//! Every tool is one of two launch styles: `workspace-file` (invoke with the
//! generated `.code-workspace`) or `attach-dirs` (one attach flag per member).
//! I4 only validates and renders the table; no process is spawned.

use crate::compat::diagnostic::ModelError;
use serde_json::{Map, Value};
use std::path::Path;

const DEFAULT_ATTACH_FLAG: &str = "--add-dir";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OpenerStyle {
    WorkspaceFile,
    AttachDirs,
}

impl OpenerStyle {
    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "workspace-file" => Some(Self::WorkspaceFile),
            "attach-dirs" => Some(Self::AttachDirs),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OpenerDefinition {
    pub id: String,
    pub label: String,
    pub style: OpenerStyle,
    pub command: String,
    pub args: Vec<String>,
    pub attach_flag: String,
}

fn definition(
    id: &str,
    label: &str,
    style: OpenerStyle,
    command: &str,
    args: &[&str],
) -> OpenerDefinition {
    OpenerDefinition {
        id: id.to_owned(),
        label: label.to_owned(),
        style,
        command: command.to_owned(),
        args: args.iter().map(|value| (*value).to_owned()).collect(),
        attach_flag: DEFAULT_ATTACH_FLAG.to_owned(),
    }
}

pub fn builtin_openers() -> Vec<OpenerDefinition> {
    vec![
        definition("code", "VS Code", OpenerStyle::WorkspaceFile, "code", &[]),
        definition(
            "cursor",
            "Cursor",
            OpenerStyle::WorkspaceFile,
            "cursor",
            &[],
        ),
        definition(
            "claude",
            "Claude Code",
            OpenerStyle::AttachDirs,
            "claude",
            &[],
        ),
        definition(
            "codex",
            "codex",
            OpenerStyle::AttachDirs,
            "codex",
            &["--sandbox", "workspace-write"],
        ),
    ]
}

pub fn host_cli_agent_openers_enabled() -> bool {
    std::env::var_os("OPENSPEC_ENABLE_CLI_AGENT_OPENERS")
        .is_some_and(|value| value == std::ffi::OsStr::new("1"))
}

pub fn is_opener_enabled(opener: &OpenerDefinition, cli_agent_openers_enabled: bool) -> bool {
    cli_agent_openers_enabled || opener.style != OpenerStyle::AttachDirs
}

fn invalid(message: impl Into<String>, config_path: &Path) -> ModelError {
    ModelError::new(
        "invalid_opener_config",
        "openers.config",
        format!("Invalid openers config: {}", message.into()),
        format!(
            "Each entry under \"openers\" in {} may set style ('workspace-file' or 'attach-dirs'), label, command, args, and attach_flag; new tools must set style.",
            config_path.display()
        ),
    )
}

fn non_empty_string(
    row: &Map<String, Value>,
    field: &str,
    id: &str,
    path: &Path,
) -> Result<Option<String>, ModelError> {
    match row.get(field) {
        None => Ok(None),
        Some(Value::String(value)) if !value.is_empty() => Ok(Some(value.clone())),
        Some(_) => Err(invalid(
            format!("'{id}' field '{field}' must be a non-empty string"),
            path,
        )),
    }
}

/// Merge the raw global `openers` value over the built-in table.
pub fn merge_opener_table(
    raw: Option<&Value>,
    config_path: &Path,
) -> Result<Vec<OpenerDefinition>, ModelError> {
    let Some(raw) = raw.filter(|value| !value.is_null()) else {
        return Ok(builtin_openers());
    };
    let Some(rows) = raw.as_object() else {
        return Err(invalid(
            "expected a mapping of tool ids to settings",
            config_path,
        ));
    };

    let mut table = builtin_openers();
    for (id, value) in rows {
        let Some(row) = value.as_object() else {
            return Err(invalid(format!("'{id}' must be a mapping"), config_path));
        };
        for key in row.keys() {
            if !matches!(
                key.as_str(),
                "style" | "label" | "command" | "args" | "attach_flag"
            ) {
                return Err(invalid(
                    format!("'{id}' has an unrecognized key '{key}'"),
                    config_path,
                ));
            }
        }

        let style = match row.get("style") {
            None => None,
            Some(Value::String(value)) => match OpenerStyle::parse(value) {
                Some(style) => Some(style),
                None => {
                    return Err(invalid(
                        format!("'{id}' style must be 'workspace-file' or 'attach-dirs'"),
                        config_path,
                    ));
                }
            },
            Some(_) => {
                return Err(invalid(
                    format!("'{id}' style must be 'workspace-file' or 'attach-dirs'"),
                    config_path,
                ));
            }
        };
        let label = non_empty_string(row, "label", id, config_path)?;
        let command = non_empty_string(row, "command", id, config_path)?;
        let attach_flag = non_empty_string(row, "attach_flag", id, config_path)?;
        let args = match row.get("args") {
            None => None,
            Some(Value::Array(values)) => {
                let mut parsed = Vec::with_capacity(values.len());
                for value in values {
                    let Some(value) = value.as_str() else {
                        return Err(invalid(
                            format!("'{id}' field 'args' must be an array of strings"),
                            config_path,
                        ));
                    };
                    parsed.push(value.to_owned());
                }
                Some(parsed)
            }
            Some(_) => {
                return Err(invalid(
                    format!("'{id}' field 'args' must be an array of strings"),
                    config_path,
                ));
            }
        };

        if let Some(existing) = table.iter_mut().find(|opener| opener.id == *id) {
            if let Some(style) = style {
                existing.style = style;
            }
            if let Some(label) = label {
                existing.label = label;
            }
            if let Some(command) = command {
                existing.command = command;
            }
            if let Some(args) = args {
                existing.args = args;
            }
            if let Some(attach_flag) = attach_flag {
                existing.attach_flag = attach_flag;
            }
            continue;
        }

        let Some(style) = style else {
            return Err(invalid(
                format!(
                    "'{id}' adds a new tool and must set style ('workspace-file' or 'attach-dirs')"
                ),
                config_path,
            ));
        };
        table.push(OpenerDefinition {
            id: id.clone(),
            label: label.unwrap_or_else(|| id.clone()),
            style,
            command: command.unwrap_or_else(|| id.clone()),
            args: args.unwrap_or_default(),
            attach_flag: attach_flag.unwrap_or_else(|| DEFAULT_ATTACH_FLAG.to_owned()),
        });
    }
    Ok(table)
}

pub fn find_opener<'a>(table: &'a [OpenerDefinition], id: &str) -> Option<&'a OpenerDefinition> {
    table.iter().find(|opener| opener.id == id)
}

/// Enabled ids in table order, used by the unknown-tool fix.
pub fn enabled_tool_ids(table: &[OpenerDefinition], cli_agent_openers_enabled: bool) -> Vec<&str> {
    table
        .iter()
        .filter(|opener| is_opener_enabled(opener, cli_agent_openers_enabled))
        .map(|opener| opener.id.as_str())
        .collect()
}

pub fn tool_unknown(tool: &str, table: &[OpenerDefinition], config_path: &Path) -> ModelError {
    let enabled = enabled_tool_ids(table, host_cli_agent_openers_enabled());
    ModelError::new(
        "workset_tool_unknown",
        "workset.tool",
        format!("Unknown tool '{tool}'."),
        format!(
            "Known tools: {}. Add new tools under \"openers\" in {}.",
            enabled.join(", "),
            config_path.display()
        ),
    )
}

pub fn cli_opener_disabled(opener: &OpenerDefinition, name: &str) -> ModelError {
    ModelError::new(
        "workset_cli_opener_disabled",
        "workset.tool",
        format!(
            "Opening a workset in {} is temporarily disabled while CLI-agent opening is reworked. Worksets open in an IDE for now.",
            opener.label
        ),
        format!("Open in VS Code or Cursor: openspec workset open {name} --tool code"),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn config_path() -> &'static Path {
        Path::new("/home/dev/.config/openspec/config.json")
    }

    #[test]
    fn defaults_are_the_four_builtins() {
        let table = merge_opener_table(None, config_path()).expect("table");
        assert_eq!(
            table
                .iter()
                .map(|opener| opener.id.as_str())
                .collect::<Vec<_>>(),
            ["code", "cursor", "claude", "codex"]
        );
        assert_eq!(
            find_opener(&table, "codex").expect("codex").args,
            ["--sandbox", "workspace-write"]
        );
        assert_eq!(enabled_tool_ids(&table, false), ["code", "cursor"]);
        assert_eq!(
            enabled_tool_ids(&table, true),
            ["code", "cursor", "claude", "codex"]
        );
    }

    #[test]
    fn overrides_merge_fields_and_new_rows_require_style() {
        let raw = serde_json::json!({
            "code": {"label": "Code", "args": ["--reuse-window"]},
            "sublime": {"style": "workspace-file", "command": "subl", "label": "Sublime"}
        });
        let table = merge_opener_table(Some(&raw), config_path()).expect("table");
        let code = find_opener(&table, "code").expect("code");
        assert_eq!(code.label, "Code");
        assert_eq!(code.args, ["--reuse-window"]);
        let sublime = find_opener(&table, "sublime").expect("sublime");
        assert_eq!(sublime.command, "subl");
        assert_eq!(sublime.label, "Sublime");
        assert_eq!(sublime.attach_flag, DEFAULT_ATTACH_FLAG);

        let error = merge_opener_table(
            Some(&serde_json::json!({"newtool": {"label": "New"}})),
            config_path(),
        )
        .expect_err("style");
        assert_eq!(error.code, "invalid_opener_config");
        assert_eq!(error.target, "openers.config");
        assert!(error.message.contains("must set style"));
        assert!(error.fix.starts_with("Each entry under \"openers\""));
    }

    #[test]
    fn malformed_rows_are_typed_errors() {
        for raw in [
            serde_json::json!([]),
            serde_json::json!({"code": []}),
            serde_json::json!({"code": {"style": "bogus"}}),
            serde_json::json!({"code": {"label": ""}}),
            serde_json::json!({"code": {"command": 5}}),
            serde_json::json!({"code": {"args": [1]}}),
            serde_json::json!({"code": {"attach_flag": ""}}),
            serde_json::json!({"code": {"extra": true}}),
        ] {
            let error = merge_opener_table(Some(&raw), config_path()).expect_err("invalid");
            assert_eq!(error.code, "invalid_opener_config", "raw: {raw}");
            assert!(error.message.starts_with("Invalid openers config: "));
        }
    }
}
