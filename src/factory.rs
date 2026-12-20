//! I8 shared CLI plumbing for the native host/setup/bundle/lessons/profile/metrics
//! families. It owns argument parsing, the native envelope, stable human output and
//! the findings/strict exit convention; domain rules live in the family modules.

use crate::closeout;
use crate::run_state::{Error, Result, error};
use serde_json::Value;
use std::path::PathBuf;

pub(crate) struct Opts {
    pub words: Vec<String>,
    pub project: PathBuf,
    pub json: bool,
    pub strict: bool,
    values: Vec<(String, String)>,
}

impl Opts {
    pub(crate) fn parse(
        args: &[String],
        value_options: &[&str],
    ) -> std::result::Result<Self, String> {
        let mut parsed = Opts {
            words: Vec::new(),
            project: std::env::current_dir().map_err(|e| e.to_string())?,
            json: false,
            strict: false,
            values: Vec::new(),
        };
        let mut index = 0;
        while index < args.len() {
            let argument = args[index].as_str();
            match argument {
                "--json" => parsed.json = true,
                "--strict" => parsed.strict = true,
                "--project" => {
                    index += 1;
                    let value = args
                        .get(index)
                        .filter(|value| !value.starts_with("--"))
                        .ok_or("--project requires a value")?;
                    parsed.project = PathBuf::from(value);
                }
                other if other.starts_with("--") => {
                    let name = &other[2..];
                    if !value_options.contains(&name) {
                        return Err(format!("unexpected argument: {other}"));
                    }
                    index += 1;
                    let value = args
                        .get(index)
                        .filter(|value| !value.starts_with("--"))
                        .ok_or(format!("{other} requires a value"))?;
                    parsed.values.push((name.to_owned(), value.clone()));
                }
                other => parsed.words.push(other.to_owned()),
            }
            index += 1;
        }
        if parsed.words.is_empty() {
            return Err("missing command".to_owned());
        }
        Ok(parsed)
    }

    pub(crate) fn get(&self, name: &str) -> Option<&str> {
        self.values
            .iter()
            .find(|(key, _)| key == name)
            .map(|(_, value)| value.as_str())
    }

    pub(crate) fn all(&self, name: &str) -> Vec<&str> {
        self.values
            .iter()
            .filter(|(key, _)| key == name)
            .map(|(_, value)| value.as_str())
            .collect()
    }

    pub(crate) fn required(&self, name: &str) -> Result<&str> {
        self.get(name)
            .ok_or_else(|| error("usage_error", format!("--{name} is required")))
    }

    pub(crate) fn command(&self) -> String {
        self.words.join(" ")
    }
}

/// Exit code for a runtime failure: 1 for operational/validation errors and 2
/// for usage/configuration errors.
pub(crate) fn exit_code(error: &Error) -> i32 {
    if error.code == "usage_error" { 2 } else { 1 }
}

/// Pro5-owned options end at the first literal `--`; child command arguments
/// after that delimiter must not change Pro5's own mode or help handling.
pub(crate) fn option_region(args: &[String]) -> &[String] {
    match args.iter().position(|argument| argument == "--") {
        Some(index) => &args[..index],
        None => args,
    }
}

pub(crate) fn json_requested(args: &[String]) -> bool {
    option_region(args)
        .iter()
        .any(|argument| argument == "--json")
}

pub(crate) fn help_requested(args: &[String]) -> bool {
    option_region(args)
        .iter()
        .any(|argument| argument == "--help" || argument == "-h")
}

pub(crate) fn usage_fail(args: &[String], family: &str, message: &str) -> i32 {
    let json = json_requested(args);
    fail(family, json, error("usage_error", message))
}

pub(crate) fn fail(command: &str, json: bool, error: Error) -> i32 {
    let code = exit_code(&error);
    if json {
        eprintln!(
            "{}",
            serde_json::json!({"schema_version": 1, "command": command, "error": {"code": error.code, "message": error.message}})
        );
    } else {
        eprintln!("{}: {}", error.code, error.message);
    }
    code
}

/// Print family or action help for a native I8 family. Returns the exit code
/// when `--help`/`-h` was requested, otherwise `None` so the caller continues.
pub(crate) fn help(
    args: &[String],
    family: &str,
    synopsis: &str,
    actions: &[(&str, &str)],
) -> Option<i32> {
    if !help_requested(args) {
        return None;
    }
    println!("{synopsis}");
    println!();
    for (action, description) in actions {
        println!("  {family} {action:<10} {description}");
    }
    println!();
    println!("Global options: --project <git-root> --json --strict (where supported)");
    Some(0)
}

pub(crate) fn emit(
    command: &str,
    json: bool,
    data: Value,
    findings: &[String],
    strict: bool,
) -> i32 {
    if json {
        println!("{}", closeout::envelope(command, data));
    } else {
        print_human(&data, findings);
    }
    if strict && !findings.is_empty() { 1 } else { 0 }
}

fn plain(text: &str) -> String {
    text.chars()
        .map(|character| {
            if character.is_control() {
                '?'
            } else {
                character
            }
        })
        .collect()
}

fn print_human(data: &Value, findings: &[String]) {
    match data {
        Value::Object(items) => {
            for (key, value) in items {
                if key == "findings" {
                    continue;
                }
                match value {
                    Value::String(text) => println!("{key}: {}", plain(text)),
                    Value::Bool(flag) => println!("{key}: {flag}"),
                    Value::Number(number) => println!("{key}: {number}"),
                    Value::Array(items) => println!("{key}: {} items", items.len()),
                    Value::Null => println!("{key}: unknown"),
                    Value::Object(_) => println!("{key}: object"),
                }
            }
        }
        other => println!("{other}"),
    }
    for finding in findings {
        println!("finding: {}", plain(finding));
    }
}

pub(crate) fn read_json(path: &str, code: &'static str) -> Result<crate::strict_json::Value> {
    let bytes = closeout::read_absolute(std::path::Path::new(path))?;
    crate::strict_json::parse(&bytes).map_err(|e| error(code, e.0))
}

pub(crate) fn serde(value: &crate::strict_json::Value) -> Value {
    closeout::to_serde(value)
}
