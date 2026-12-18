//! I5 compat `config` command group.
//!
//! Pinned semantics for the global `config.json`: defaults and deep-merged
//! `featureFlags`, insertion-order JSON, type coercion, known-key policy,
//! profile derivation and the retired `delivery` field. Writes are atomic and
//! created 0600 (I5-D-13). `config edit` launches `$EDITOR`/`$VISUAL` directly
//! (I19), initializes a missing default and validates the edited JSON.

use crate::compat::{
    config_edit,
    env::{self, Env, Platform},
    global_config,
    ordered_json::Json,
    telemetry,
};
use serde_json::Number;
use std::{
    fs,
    io::{self, IsTerminal, Write},
    path::{Path, PathBuf},
};

const CORE_WORKFLOWS: [&str; 6] = ["propose", "explore", "apply", "update", "sync", "archive"];
const ALL_WORKFLOWS: [&str; 12] = [
    "propose",
    "explore",
    "new",
    "continue",
    "apply",
    "update",
    "ff",
    "sync",
    "archive",
    "bulk-archive",
    "verify",
    "onboard",
];
const UNSAFE_SEGMENTS: [&str; 3] = ["__proto__", "constructor", "prototype"];
const DELIVERY_RETIRED_NOTE: &str =
    "Note: delivery no longer changes anything; OpenSpec 2.0 installs skills only.";

fn usage_error(message: &str) -> i32 {
    eprintln!("error: {message}");
    1
}

fn config_path() -> Result<PathBuf, String> {
    env::global_config_path(&Env::capture(), Platform::host()).ok_or_else(|| {
        "Could not resolve the global config path (set HOME or XDG_CONFIG_HOME).".to_owned()
    })
}

struct ConfigFile {
    path: PathBuf,
    raw: Option<Json>,
    unreadable: bool,
    warning: Option<String>,
}

impl ConfigFile {
    fn load(path: PathBuf) -> Self {
        match global_config::read_raw_config_file(&path) {
            global_config::RawConfigRead::Missing => Self {
                path,
                raw: None,
                unreadable: false,
                warning: None,
            },
            global_config::RawConfigRead::Object(value) => Self {
                path,
                raw: Some(value),
                unreadable: false,
                warning: None,
            },
            global_config::RawConfigRead::Invalid { syntax_error } => Self {
                warning: syntax_error.then(|| global_config::invalid_json_warning_line(&path)),
                path,
                raw: None,
                unreadable: true,
            },
        }
    }

    fn warn(&self) {
        if self.warning.is_some() {
            global_config::warn_invalid_json_once(&self.path);
        }
    }

    fn raw_has(&self, key: &str) -> bool {
        self.raw
            .as_ref()
            .and_then(Json::as_object)
            .is_some_and(|entries| entries.iter().any(|(name, _)| name == key))
    }

    /// Pinned `getGlobalConfig`: defaults first, then raw keys in stored order,
    /// with `featureFlags` deep-merged.
    fn merged(&self) -> Json {
        let mut config = Json::object(vec![
            ("featureFlags".to_owned(), Json::object(Vec::new())),
            ("profile".to_owned(), Json::String("core".to_owned())),
            ("delivery".to_owned(), Json::String("skills".to_owned())),
        ]);
        let Some(raw) = self.raw.as_ref().and_then(Json::as_object) else {
            return config;
        };
        for (key, value) in raw {
            if key == "featureFlags" {
                let mut flags = config
                    .get("featureFlags")
                    .cloned()
                    .unwrap_or_else(|| Json::object(Vec::new()));
                if let Some(entries) = value.as_object() {
                    for (name, flag) in entries {
                        flags.insert(name.clone(), flag.clone());
                    }
                } else {
                    flags = value.clone();
                }
                config.insert("featureFlags", flags);
            } else {
                config.insert(key.clone(), value.clone());
            }
        }
        config
    }

    fn save(&self, config: &Json, replace_unreadable: bool) -> Result<(), String> {
        if self.unreadable && !replace_unreadable {
            return Err(format!(
                "{0} could not be parsed, so it was left unchanged.\nFix it with \"openspec config edit\", or reset it with \"openspec config reset --all\".",
                self.path.display()
            ));
        }
        let mut output = config.clone();
        if output.get("delivery").and_then(Json::as_str) == Some("skills")
            && !self.raw_has("delivery")
            && let Some(entries) = output.as_object_mut()
        {
            entries.retain(|(key, _)| key != "delivery");
        }
        if let Some(parent) = self.path.parent() {
            fs::create_dir_all(parent)
                .map_err(|error| format!("Could not create {} ({}).", parent.display(), error))?;
        }
        global_config::atomic_write_private(&self.path, &(output.to_pretty() + "\n"))
            .map_err(|error| format!("Could not write {} ({}).", self.path.display(), error))
    }
}

fn coerce(value: &str, force_string: bool) -> Json {
    if force_string {
        return Json::String(value.to_owned());
    }
    match value {
        "true" => return Json::Bool(true),
        "false" => return Json::Bool(false),
        _ => {}
    }
    let trimmed = value.trim();
    if !trimmed.is_empty()
        && let Ok(number) = trimmed.parse::<f64>()
        && number.is_finite()
    {
        if number.fract() == 0.0 && number >= i64::MIN as f64 && number <= i64::MAX as f64 {
            return Json::Number(Number::from(number as i64));
        }
        if let Some(number) = Number::from_f64(number) {
            return Json::Number(number);
        }
    }
    let container = (trimmed.starts_with('[') && trimmed.ends_with(']'))
        || (trimmed.starts_with('{') && trimmed.ends_with('}'));
    if container && let Ok(parsed) = Json::parse(trimmed) {
        return parsed;
    }
    Json::String(value.to_owned())
}

fn unsafe_segment(path: &str) -> Option<&str> {
    path.split('.')
        .find(|segment| UNSAFE_SEGMENTS.contains(segment))
}

const RUNTIME_MANAGED_KEYS: [&str; 4] = [
    "completionTipSeen",
    "standaloneTipSeen",
    "telemetry.anonymousId",
    "telemetry.noticeSeen",
];

fn is_runtime_managed_path(path: &str) -> bool {
    RUNTIME_MANAGED_KEYS.iter().any(|reserved| {
        path == *reserved
            || path
                .strip_prefix(reserved)
                .is_some_and(|suffix| suffix.starts_with('.'))
    })
}

fn contains_runtime_managed_paths(path: &str) -> bool {
    RUNTIME_MANAGED_KEYS.iter().any(|reserved| {
        reserved
            .strip_prefix(path)
            .is_some_and(|suffix| suffix.starts_with('.'))
    })
}

fn validate_key_path(path: &str) -> Result<(), String> {
    let keys: Vec<&str> = path.split('.').collect();
    if keys.iter().any(|key| key.trim().is_empty()) {
        return Err("Key path must not be empty".to_owned());
    }
    if let Some(segment) = unsafe_segment(path) {
        return Err(format!("Key segment \"{segment}\" is not allowed"));
    }
    match keys[0] {
        "featureFlags" => {
            if keys.len() > 2 {
                Err("featureFlags values are booleans and do not support nested keys".to_owned())
            } else {
                Ok(())
            }
        }
        "telemetry" => {
            if keys.len() == 1 {
                Err("Set nested keys under telemetry (e.g. telemetry.enabled)".to_owned())
            } else if keys.len() != 2 || keys[1] != "enabled" {
                Err(format!(
                    "Unknown telemetry key \"{}\" (allowed: enabled)",
                    keys[1..].join(".")
                ))
            } else {
                Ok(())
            }
        }
        "profile" | "delivery" | "workflows" | "defaultStore" | "skillsScope" => {
            if keys.len() > 1 {
                Err(format!("\"{}\" does not support nested keys", keys[0]))
            } else {
                Ok(())
            }
        }
        root => Err(format!("Unknown top-level key \"{root}\"")),
    }
}

fn get_nested<'a>(value: &'a Json, path: &str) -> Option<&'a Json> {
    if unsafe_segment(path).is_some() {
        return None;
    }
    let mut current = value;
    for key in path.split('.') {
        current = current.get(key)?;
    }
    Some(current)
}

fn set_nested(value: &mut Json, path: &str, new_value: Json) {
    if unsafe_segment(path).is_some() {
        return;
    }
    let keys: Vec<&str> = path.split('.').collect();
    let mut current = value;
    for key in &keys[..keys.len().saturating_sub(1)] {
        if !matches!(current.get(key), Some(Json::Object(_))) {
            current.insert(*key, Json::object(Vec::new()));
        }
        current = current.get_mut(key).expect("inserted object");
    }
    if let Some(last) = keys.last() {
        current.insert(*last, new_value);
    }
}

fn delete_nested(value: &mut Json, path: &str) -> bool {
    if unsafe_segment(path).is_some() {
        return false;
    }
    let keys: Vec<&str> = path.split('.').collect();
    let Some((last, parents)) = keys.split_last() else {
        return false;
    };
    let mut current = value;
    for key in parents {
        let Some(next) = current.get_mut(key) else {
            return false;
        };
        if !matches!(next, Json::Object(_)) {
            return false;
        }
        current = next;
    }
    current.remove(last).is_some()
}

fn json_type(value: &Json) -> &'static str {
    match value {
        Json::Null => "null",
        Json::Bool(_) => "boolean",
        Json::Number(_) => "number",
        Json::String(_) => "string",
        Json::Array(_) => "array",
        Json::Object(_) => "object",
    }
}

fn js_array_index(key: &str) -> Option<u32> {
    if key.is_empty() || !key.bytes().all(|byte| byte.is_ascii_digit()) {
        return None;
    }
    if key.len() > 1 && key.starts_with('0') {
        return None;
    }
    let value: u64 = key.parse().ok()?;
    (value <= 4_294_967_294).then_some(value as u32)
}

/// JavaScript own-property order: canonical array-index keys ascending, then
/// remaining keys in first-insertion order.
fn js_own_property_order(entries: &[(String, Json)]) -> Vec<(&str, &Json)> {
    let mut indexed: Vec<(u32, &str, &Json)> = Vec::new();
    let mut named: Vec<(&str, &Json)> = Vec::new();
    for (key, value) in entries {
        match js_array_index(key) {
            Some(index) => indexed.push((index, key, value)),
            None => named.push((key, value)),
        }
    }
    indexed.sort_by_key(|(index, _, _)| *index);
    indexed
        .into_iter()
        .map(|(_, key, value)| (key, value))
        .chain(named)
        .collect()
}

fn validate(config: &Json) -> Result<(), String> {
    let Some(entries) = config.as_object() else {
        return Err(format!(
            ": Invalid input: expected object, received {}",
            json_type(config)
        ));
    };
    let field = |key: &str| {
        entries
            .iter()
            .find(|(name, _)| name == key)
            .map(|(_, value)| value)
    };
    let mut errors = Vec::new();
    if let Some(value) = field("featureFlags") {
        match value {
            Json::Object(flags) => {
                for (name, flag) in js_own_property_order(flags) {
                    if name == "__proto__" {
                        continue;
                    }
                    if !matches!(flag, Json::Bool(_)) {
                        errors.push(format!(
                            "featureFlags.{name}: Invalid input: expected boolean, received {}",
                            json_type(flag)
                        ));
                    }
                }
            }
            _ => errors.push(format!(
                "featureFlags: Invalid input: expected record, received {}",
                json_type(value)
            )),
        }
    }
    if let Some(value) = field("profile")
        && !matches!(value.as_str(), Some("core" | "custom"))
    {
        errors.push("profile: Invalid option: expected one of \"core\"|\"custom\"".to_owned());
    }
    if let Some(value) = field("delivery")
        && !matches!(value.as_str(), Some("both" | "skills" | "commands"))
    {
        errors.push(
            "delivery: Invalid option: expected one of \"both\"|\"skills\"|\"commands\"".to_owned(),
        );
    }
    if let Some(value) = field("workflows") {
        match value {
            Json::Array(workflows) => {
                for (index, workflow) in workflows.iter().enumerate() {
                    if workflow.as_str().is_none() {
                        errors.push(format!(
                            "workflows.{index}: Invalid input: expected string, received {}",
                            json_type(workflow)
                        ));
                    }
                }
            }
            _ => errors.push(format!(
                "workflows: Invalid input: expected array, received {}",
                json_type(value)
            )),
        }
    }
    if let Some(value) = field("defaultStore")
        && value.as_str().is_none()
    {
        errors.push(format!(
            "defaultStore: Invalid input: expected string, received {}",
            json_type(value)
        ));
    }
    if let Some(value) = field("telemetry") {
        match value {
            Json::Object(telemetry_entries) => {
                if let Some((_, enabled)) =
                    telemetry_entries.iter().find(|(name, _)| name == "enabled")
                    && !matches!(enabled, Json::Bool(_))
                {
                    errors.push(format!(
                        "telemetry.enabled: Invalid input: expected boolean, received {}",
                        json_type(enabled)
                    ));
                }
            }
            _ => errors.push(format!(
                "telemetry: Invalid input: expected object, received {}",
                json_type(value)
            )),
        }
    }
    for key in ["completionTipSeen", "standaloneTipSeen"] {
        if let Some(value) = field(key)
            && !matches!(value, Json::Bool(_))
        {
            errors.push(format!(
                "{key}: Invalid input: expected boolean, received {}",
                json_type(value)
            ));
        }
    }
    if let Some(value) = field("skillsScope")
        && !matches!(value.as_str(), Some("global" | "project"))
    {
        errors
            .push("skillsScope: Invalid option: expected one of \"global\"|\"project\"".to_owned());
    }
    if errors.is_empty() {
        Ok(())
    } else {
        Err(errors.join("; "))
    }
}

fn format_yaml(value: &Json, indent: usize) -> String {
    let indent_str = "  ".repeat(indent);
    match value {
        Json::Null => "null".to_owned(),
        Json::Bool(value) => value.to_string(),
        Json::Number(value) => value.to_string(),
        Json::String(value) => value.clone(),
        Json::Array(values) => {
            if values.is_empty() {
                return "[]".to_owned();
            }
            values
                .iter()
                .map(|value| format!("{indent_str}- {}", format_yaml(value, indent + 1)))
                .collect::<Vec<_>>()
                .join("\n")
        }
        Json::Object(entries) => {
            if entries.is_empty() {
                return "{}".to_owned();
            }
            entries
                .iter()
                .map(|(key, value)| {
                    let formatted = format_yaml(value, indent + 1);
                    let block = matches!(value, Json::Object(nested) if !nested.is_empty())
                        || matches!(value, Json::Array(items) if !items.is_empty());
                    if block {
                        format!("{indent_str}{key}:\n{formatted}")
                    } else {
                        format!("{indent_str}{key}: {formatted}")
                    }
                })
                .collect::<Vec<_>>()
                .join("\n")
        }
    }
}

fn print_json(value: &Json) {
    println!("{}", value.to_pretty());
}

fn profile_state(config: &Json) -> (String, Vec<String>) {
    let profile = config
        .get("profile")
        .and_then(Json::as_str)
        .unwrap_or("core")
        .to_owned();
    if profile == "core" {
        return (
            profile,
            CORE_WORKFLOWS
                .iter()
                .map(|value| value.to_string())
                .collect(),
        );
    }
    let workflows = config
        .get("workflows")
        .and_then(|value| match value {
            Json::Array(values) => Some(
                values
                    .iter()
                    .filter_map(Json::as_str)
                    .map(str::to_owned)
                    .collect(),
            ),
            _ => None,
        })
        .unwrap_or_default();
    (profile, workflows)
}

fn load() -> Result<ConfigFile, i32> {
    let path = config_path().map_err(|message| {
        eprintln!("Error: {message}");
        1
    })?;
    let file = ConfigFile::load(path);
    file.warn();
    Ok(file)
}

fn refuse_unreadable(file: &ConfigFile) -> Option<i32> {
    if !file.unreadable {
        return None;
    }
    eprintln!(
        "Error: {} could not be parsed, so it was left unchanged.",
        file.path.display()
    );
    eprintln!(
        "Fix it with \"openspec config edit\", or reset it with \"openspec config reset --all\"."
    );
    Some(1)
}

fn run_path(args: &[String]) -> i32 {
    if let Some(argument) = args.first() {
        match argument.as_str() {
            "-h" | "--help" => {
                println!("Usage: pentapro compat openspec config path");
                return 0;
            }
            other => return usage_error(&format!("unknown option '{other}'")),
        }
    }
    telemetry::begin_action("config:path", false);
    match config_path() {
        Ok(path) => {
            println!("{}", path.display());
            0
        }
        Err(message) => {
            eprintln!("Error: {message}");
            1
        }
    }
}

fn run_list(args: &[String]) -> i32 {
    let mut json = false;
    for argument in args {
        match argument.as_str() {
            "--json" => json = true,
            "-h" | "--help" => {
                println!("Usage: pentapro compat openspec config list [--json]");
                return 0;
            }
            other => return usage_error(&format!("unknown option '{other}'")),
        }
    }
    telemetry::begin_action("config:list", json);
    let file = match load() {
        Ok(file) => file,
        Err(code) => return code,
    };
    let config = file.merged();
    if json {
        print_json(&config);
        return 0;
    }
    println!("{}", format_yaml(&config, 0));
    let (profile, workflows) = profile_state(&config);
    let source = if file.raw_has("profile") {
        "(explicit)"
    } else {
        "(default)"
    };
    println!();
    println!("Profile settings:");
    println!("  profile: {profile} {source}");
    println!(
        "  delivery: {} (retired in 2.0, ignored)",
        config
            .get("delivery")
            .and_then(Json::as_str)
            .unwrap_or("skills")
    );
    if profile == "core" {
        println!(
            "  workflows: {} (from core profile)",
            CORE_WORKFLOWS.join(", ")
        );
    } else if workflows.is_empty() {
        println!("  workflows: (none)");
    } else {
        println!("  workflows: {} (explicit)", workflows.join(", "));
    }
    0
}

fn run_get(args: &[String]) -> i32 {
    let mut key: Option<&str> = None;
    for argument in args {
        match argument.as_str() {
            "-h" | "--help" => {
                println!("Usage: pentapro compat openspec config get <key>");
                return 0;
            }
            other if other.starts_with('-') => {
                return usage_error(&format!("unknown option '{other}'"));
            }
            other if key.is_none() => key = Some(other),
            _ => return usage_error("too many arguments"),
        }
    }
    let Some(key) = key else {
        return usage_error("missing required argument 'key'");
    };
    telemetry::begin_action("config:get", false);
    let file = match load() {
        Ok(file) => file,
        Err(code) => return code,
    };
    let config = file.merged();
    let Some(value) = get_nested(&config, key) else {
        return 1;
    };
    match value {
        Json::Object(_) | Json::Array(_) => println!("{}", value.to_compact()),
        other => println!("{}", other.to_js_string()),
    }
    0
}

fn display_value(value: &Json) -> String {
    match value {
        Json::String(value) => format!("\"{value}\""),
        other => other.to_js_string(),
    }
}

fn run_set(args: &[String]) -> i32 {
    let mut key: Option<&str> = None;
    let mut value: Option<&str> = None;
    let mut force_string = false;
    let mut allow_unknown = false;
    for argument in args {
        match argument.as_str() {
            "--string" => force_string = true,
            "--allow-unknown" => allow_unknown = true,
            "-h" | "--help" => {
                println!(
                    "Usage: pentapro compat openspec config set <key> <value> [--string] [--allow-unknown]"
                );
                return 0;
            }
            other if other.starts_with('-') => {
                return usage_error(&format!("unknown option '{other}'"));
            }
            other if key.is_none() => key = Some(other),
            other if value.is_none() => value = Some(other),
            _ => return usage_error("too many arguments"),
        }
    }
    let (Some(key), Some(value)) = (key, value) else {
        return usage_error("missing required arguments '<key> <value>'");
    };
    telemetry::begin_action("config:set", false);
    let runtime_managed = is_runtime_managed_path(key);
    let runtime_container = contains_runtime_managed_paths(key);
    if let Err(reason) = validate_key_path(key)
        && (runtime_managed || !allow_unknown || unsafe_segment(key).is_some())
    {
        eprintln!("Error: Invalid configuration key \"{key}\". {reason}.");
        eprintln!("Use \"openspec config list\" to see available keys.");
        if !allow_unknown && !runtime_managed && !runtime_container && unsafe_segment(key).is_none()
        {
            eprintln!("Pass --allow-unknown to bypass this check.");
        }
        return 1;
    }
    let coerced = coerce(value, force_string);
    if runtime_container && matches!(coerced, Json::Object(_)) {
        eprintln!(
            "Error: Invalid configuration key \"{key}\". This container includes runtime-managed fields; set concrete leaf keys instead."
        );
        eprintln!("Use \"openspec config list\" to see available keys.");
        return 1;
    }
    let file = match load() {
        Ok(file) => file,
        Err(code) => return code,
    };
    if let Some(code) = refuse_unreadable(&file) {
        return code;
    }
    let config = file.merged();
    let mut candidate = config.clone();
    set_nested(&mut candidate, key, coerced.clone());
    if let Err(reason) = validate(&candidate) {
        eprintln!("Error: Invalid configuration - {reason}");
        return 1;
    }
    if let Err(message) = file.save(&candidate, false) {
        eprintln!("Error: {message}");
        return 1;
    }
    println!("Set {key} = {}", display_value(&coerced));
    if key == "delivery" {
        println!("{DELIVERY_RETIRED_NOTE}");
    }
    0
}

fn run_unset(args: &[String]) -> i32 {
    let mut key: Option<&str> = None;
    for argument in args {
        match argument.as_str() {
            "-h" | "--help" => {
                println!("Usage: pentapro compat openspec config unset <key>");
                return 0;
            }
            other if other.starts_with('-') => {
                return usage_error(&format!("unknown option '{other}'"));
            }
            other if key.is_none() => key = Some(other),
            _ => return usage_error("too many arguments"),
        }
    }
    let Some(key) = key else {
        return usage_error("missing required argument 'key'");
    };
    telemetry::begin_action("config:unset", false);
    let file = match load() {
        Ok(file) => file,
        Err(code) => return code,
    };
    if let Some(code) = refuse_unreadable(&file) {
        return code;
    }
    let mut config = file.merged();
    if delete_nested(&mut config, key) {
        if let Err(message) = file.save(&config, false) {
            eprintln!("Error: {message}");
            return 1;
        }
        println!("Unset {key} (reverted to default)");
    } else {
        println!("Key \"{key}\" was not set");
    }
    0
}

fn confirm_reset() -> Option<bool> {
    if !io::stdin().is_terminal() {
        eprintln!(
            "Error: Reset requires confirmation. Pass -y/--yes when not running in a terminal."
        );
        return None;
    }
    print!("Reset all configuration to defaults? (y/N) ");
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

fn run_reset(args: &[String]) -> i32 {
    let mut all = false;
    let mut yes = false;
    for argument in args {
        match argument.as_str() {
            "--all" => all = true,
            "-y" | "--yes" => yes = true,
            "-h" | "--help" => {
                println!("Usage: pentapro compat openspec config reset --all [-y/--yes]");
                return 0;
            }
            other => return usage_error(&format!("unknown option '{other}'")),
        }
    }
    if !all {
        // Usage/argument validation failure: skip action hooks.
        eprintln!("Error: --all flag is required for reset");
        eprintln!("Usage: openspec config reset --all [-y]");
        return 1;
    }
    telemetry::begin_action("config:reset", false);
    let file = match load() {
        Ok(file) => file,
        Err(code) => return code,
    };
    if !yes {
        match confirm_reset() {
            Some(true) => {}
            Some(false) => {
                println!("Reset cancelled.");
                return 0;
            }
            None => return 1,
        }
    }
    let defaults = Json::object(vec![
        ("featureFlags".to_owned(), Json::object(Vec::new())),
        ("profile".to_owned(), Json::String("core".to_owned())),
        ("delivery".to_owned(), Json::String("skills".to_owned())),
    ]);
    if let Err(message) = file.save(&defaults, true) {
        eprintln!("Error: {message}");
        return 1;
    }
    println!("Configuration reset to defaults");
    0
}

const DEFAULT_EDIT_CONFIG_TEXT: &str = "{\n  \"featureFlags\": {},\n  \"profile\": \"core\"\n}\n";

#[derive(Debug, PartialEq, Eq)]
enum EditParseOutcome {
    Help,
    MissingScopeValue,
    UnknownOption(String),
    TooManyArguments(usize),
    ProjectScopeNotImplemented,
    Run,
}

fn parse_edit_args(args: &[String], leading_scope: Option<String>) -> EditParseOutcome {
    let mut scope = leading_scope;
    let mut help = false;
    let mut missing_scope_value = false;
    let mut unknown: Option<&str> = None;
    let mut positionals = 0usize;
    let mut options_ended = false;
    let mut index = 0usize;

    while index < args.len() {
        let token = args[index].as_str();
        if options_ended {
            positionals += 1;
            index += 1;
            continue;
        }
        match token {
            "--" => {
                options_ended = true;
                index += 1;
            }
            "--scope" => {
                if index + 1 < args.len() {
                    scope = Some(args[index + 1].clone());
                    index += 2;
                } else {
                    missing_scope_value = true;
                    index += 1;
                }
            }
            "-h" | "--help" => {
                help = true;
                index += 1;
            }
            _ if token.starts_with("--scope=") => {
                scope = Some(token["--scope=".len()..].to_owned());
                index += 1;
            }
            "-" => {
                positionals += 1;
                index += 1;
            }
            _ if token.starts_with('-') => {
                if unknown.is_none() {
                    unknown = Some(token);
                }
                index += 1;
            }
            _ => {
                positionals += 1;
                index += 1;
            }
        }
    }

    if missing_scope_value {
        return EditParseOutcome::MissingScopeValue;
    }
    if help {
        return EditParseOutcome::Help;
    }
    if let Some(token) = unknown {
        return EditParseOutcome::UnknownOption(token.to_owned());
    }
    if positionals > 0 {
        return EditParseOutcome::TooManyArguments(positionals);
    }
    if let Some(scope) = scope
        && !scope.is_empty()
        && scope != "global"
    {
        return EditParseOutcome::ProjectScopeNotImplemented;
    }
    EditParseOutcome::Run
}

fn print_edit_help() {
    println!("Usage: pentapro compat openspec config edit [options]");
    println!();
    println!("Open config in $EDITOR");
    println!();
    println!("Options:");
    println!("  -h, --help  display help for command");
}

fn create_default_config(path: &Path) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)
            .map_err(|error| format!("Could not create {} ({}).", parent.display(), error))?;
    }
    global_config::atomic_write_private(path, DEFAULT_EDIT_CONFIG_TEXT)
        .map_err(|error| format!("Could not write {} ({}).", path.display(), error))
}

fn run_edit_action() -> i32 {
    let Some(editor) = config_edit::selected_editor() else {
        eprintln!("Error: No editor configured");
        eprintln!("Set the EDITOR or VISUAL environment variable to your preferred editor");
        eprintln!("Example: export EDITOR=vim");
        return 1;
    };
    let path = match config_path() {
        Ok(path) => path,
        Err(message) => {
            eprintln!("Error: {message}");
            return 1;
        }
    };
    if !config_edit::path_exists(&path)
        && let Err(message) = create_default_config(&path)
    {
        eprintln!("Error: {message}");
        return 1;
    }
    match config_edit::run_editor(&editor, &path, Platform::host()) {
        config_edit::EditorOutcome::Exited { code: 0 } => {}
        outcome => {
            config_edit::report_editor_failure(&editor, &outcome);
            return 1;
        }
    }
    match config_edit::read_edited_config(&path) {
        config_edit::ConfigReadOutcome::Parsed(config) => {
            if let Err(reason) = validate(&config) {
                eprintln!("Error: Invalid configuration - {reason}");
                return 1;
            }
            0
        }
        config_edit::ConfigReadOutcome::Missing => {
            eprintln!("Error: Config file not found at {}", path.display());
            1
        }
        config_edit::ConfigReadOutcome::NonRegular => {
            eprintln!(
                "Error: Unable to validate configuration - {} is not a regular file",
                path.display()
            );
            1
        }
        config_edit::ConfigReadOutcome::ReadError(detail) => {
            eprintln!("Error: Unable to validate configuration - {detail}");
            1
        }
        config_edit::ConfigReadOutcome::InvalidJson(detail) => {
            eprintln!("Error: Invalid JSON in {}", path.display());
            eprintln!("{detail}");
            1
        }
    }
}

fn run_edit(args: &[String], leading_scope: Option<String>) -> i32 {
    match parse_edit_args(args, leading_scope) {
        EditParseOutcome::Help => {
            print_edit_help();
            0
        }
        EditParseOutcome::MissingScopeValue => {
            usage_error("option '--scope <scope>' argument missing")
        }
        EditParseOutcome::UnknownOption(token) => usage_error(&format!("unknown option '{token}'")),
        EditParseOutcome::TooManyArguments(count) => usage_error(&format!(
            "too many arguments for 'edit'. Expected 0 arguments but got {count}."
        )),
        EditParseOutcome::ProjectScopeNotImplemented => {
            eprintln!("Error: Project-local config is not yet implemented");
            1
        }
        EditParseOutcome::Run => {
            telemetry::begin_action("config:edit", false);
            run_edit_action()
        }
    }
}

fn run_profile(args: &[String]) -> i32 {
    let mut preset: Option<&str> = None;
    for argument in args {
        match argument.as_str() {
            "-h" | "--help" => {
                println!("Usage: pentapro compat openspec config profile [options] [name]");
                println!();
                println!("Configure workflow profile (interactive picker, or by name)");
                return 0;
            }
            other if other.starts_with('-') => {
                return usage_error(&format!("unknown option '{other}'"));
            }
            other if preset.is_none() => preset = Some(other),
            _ => return usage_error("too many arguments"),
        }
    }
    telemetry::begin_action("config:profile", false);
    let file = match load() {
        Ok(file) => file,
        Err(code) => return code,
    };
    if let Some(code) = refuse_unreadable(&file) {
        return code;
    }
    match preset {
        Some("core") => {
            let mut config = file.merged();
            config.insert("profile", Json::String("core".to_owned()));
            config.insert(
                "workflows",
                Json::Array(
                    CORE_WORKFLOWS
                        .iter()
                        .map(|workflow| Json::String((*workflow).to_owned()))
                        .collect(),
                ),
            );
            if let Err(message) = file.save(&config, false) {
                eprintln!("Error: {message}");
                return 1;
            }
            println!("Config updated. Run `openspec update` in your projects to apply.");
            0
        }
        Some(other) => {
            eprintln!("Error: Unknown profile preset \"{other}\". Available presets: core");
            1
        }
        None => {
            if !io::stdout().is_terminal() {
                eprintln!(
                    "Interactive mode required. Use `openspec config profile core` or set config via environment/flags."
                );
                return 1;
            }
            run_profile_interactive(&file)
        }
    }
}

fn read_prompt(prompt: &str) -> Option<String> {
    print!("{prompt}");
    let _ = io::stdout().flush();
    let mut input = String::new();
    io::stdin().read_line(&mut input).ok()?;
    Some(input.trim().to_owned())
}

fn derive_profile(selected: &[String]) -> &'static str {
    let core = CORE_WORKFLOWS
        .iter()
        .all(|workflow| selected.iter().any(|value| value == workflow));
    if core && selected.len() == CORE_WORKFLOWS.len() {
        "core"
    } else {
        "custom"
    }
}

fn parse_workflow_selection(input: &str) -> Result<Vec<String>, String> {
    let mut selected = Vec::new();
    for token in input
        .split(|character: char| character == ',' || character.is_whitespace())
        .filter(|token| !token.is_empty())
    {
        let workflow = if let Ok(index) = token.parse::<usize>() {
            ALL_WORKFLOWS
                .get(index.saturating_sub(1))
                .map(|value| (*value).to_owned())
        } else {
            ALL_WORKFLOWS
                .iter()
                .find(|workflow| **workflow == token)
                .map(|value| (*value).to_owned())
        };
        let Some(workflow) = workflow else {
            return Err(format!("Unknown workflow '{token}'"));
        };
        if !selected.contains(&workflow) {
            selected.push(workflow);
        }
    }
    Ok(ALL_WORKFLOWS
        .iter()
        .filter(|workflow| selected.iter().any(|value| value == *workflow))
        .map(|workflow| (*workflow).to_owned())
        .collect())
}

fn run_profile_interactive(file: &ConfigFile) -> i32 {
    let config = file.merged();
    let (profile, workflows) = profile_state(&config);
    println!();
    println!("Current profile settings");
    println!("  Workflows: {} selected ({profile})", workflows.len());
    println!("  Workflows = which actions are available (propose, explore, apply, etc.)");
    println!();
    println!("What do you want to configure?");
    println!("  1) Workflows only");
    println!("  2) Keep current settings (exit)");
    let Some(action) = read_prompt("> ") else {
        return 1;
    };
    if action.is_empty() || action == "2" || action.eq_ignore_ascii_case("keep") {
        println!("No config changes.");
        return 0;
    }
    if action != "1" && !action.eq_ignore_ascii_case("workflows") {
        eprintln!("Error: Invalid selection.");
        return 1;
    }

    println!();
    println!("Select workflows (comma-separated numbers or ids; empty for none):");
    for (index, workflow) in ALL_WORKFLOWS.iter().enumerate() {
        let mark = if workflows.iter().any(|value| value == workflow) {
            "x"
        } else {
            " "
        };
        println!("  {}. [{mark}] {workflow}", index + 1);
    }
    let Some(selection) = read_prompt("> ") else {
        return 1;
    };
    let selected = match parse_workflow_selection(&selection) {
        Ok(selected) => selected,
        Err(message) => {
            eprintln!("Error: {message}");
            return 1;
        }
    };
    let Some(confirm) = read_prompt("Apply these settings? (y/N) ") else {
        return 1;
    };
    if !matches!(confirm.to_ascii_lowercase().as_str(), "y" | "yes") {
        println!("No config changes.");
        return 0;
    }
    let profile = derive_profile(&selected);
    let mut candidate = config;
    candidate.insert("profile", Json::String(profile.to_owned()));
    candidate.insert(
        "workflows",
        Json::Array(
            selected
                .iter()
                .map(|workflow| Json::String(workflow.clone()))
                .collect(),
        ),
    );
    if let Err(message) = file.save(&candidate, false) {
        eprintln!("Error: {message}");
        return 1;
    }
    println!("Config updated. Run `openspec update` in your projects to apply.");
    0
}

fn print_group_help() {
    println!("Usage: pentapro compat openspec config [--scope global] <command>");
    println!();
    println!("View and modify global OpenSpec configuration");
    println!();
    println!("Commands:");
    println!("  path             Show config file location");
    println!("  list             Show all current settings");
    println!("  get <key>        Get a specific value (raw, scriptable)");
    println!("  set <key> <val>  Set a value (auto-coerce types)");
    println!("  unset <key>      Remove a key (revert to default)");
    println!("  reset --all      Reset configuration to defaults");
    println!("  profile [name]   Configure workflow profile (interactive picker, or by name)");
    println!("  edit             Open config in $EDITOR");
    println!();
    println!("Options:");
    println!("  --scope <scope>  Config scope (only \"global\" supported currently)");
}

/// `compat openspec config [--scope global] <command> [options]`.
pub fn cli(args: &[String]) -> i32 {
    let mut scope: Option<String> = None;
    let mut index = 0;
    while index < args.len() {
        match args[index].as_str() {
            "--scope" => {
                if index + 1 >= args.len() {
                    return usage_error("option '--scope <scope>' argument missing");
                }
                scope = Some(args[index + 1].clone());
                index += 2;
            }
            value if value.starts_with("--scope=") => {
                scope = Some(value["--scope=".len()..].to_owned());
                index += 1;
            }
            _ => break,
        }
    }
    let rest = &args[index..];
    if rest.first().map(String::as_str) == Some("edit") {
        return run_edit(&rest[1..], scope);
    }
    if let Some(scope) = scope
        && scope != "global"
    {
        eprintln!("Error: Project-local config is not yet implemented");
        return 1;
    }
    let Some(command) = rest.first() else {
        print_group_help();
        return 1;
    };
    let options = &rest[1..];
    match command.as_str() {
        "path" => run_path(options),
        "list" => run_list(options),
        "get" => run_get(options),
        "set" => run_set(options),
        "unset" => run_unset(options),
        "reset" => run_reset(options),
        "profile" => run_profile(options),
        "-h" | "--help" => {
            print_group_help();
            0
        }
        other => usage_error(&format!("unknown command '{other}'")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn coercion_matches_the_pinned_examples() {
        assert_eq!(coerce("true", false), Json::Bool(true));
        assert_eq!(coerce("false", false), Json::Bool(false));
        assert_eq!(coerce("42", false), Json::Number(Number::from(42)));
        assert_eq!(
            coerce("1.5", false),
            Json::Number(Number::from_f64(1.5).unwrap())
        );
        assert_eq!(coerce("hello", false), Json::String("hello".to_owned()));
        assert_eq!(coerce("true", true), Json::String("true".to_owned()));
        assert_eq!(coerce("", false), Json::String(String::new()));
        assert_eq!(coerce(r#"["a","b"]"#, false).to_compact(), r#"["a","b"]"#);
    }

    #[test]
    fn merged_defaults_order_and_feature_flag_merge() {
        let path = PathBuf::from("/tmp/config.json");
        let raw = Json::parse(r#"{"defaultStore":"team","featureFlags":{"x":true}}"#).unwrap();
        let file = ConfigFile {
            path,
            raw: Some(raw),
            unreadable: false,
            warning: None,
        };
        assert_eq!(
            file.merged().to_compact(),
            r#"{"featureFlags":{"x":true},"profile":"core","delivery":"skills","defaultStore":"team"}"#
        );
    }

    #[test]
    fn key_path_policy_and_nesting() {
        assert!(validate_key_path("profile").is_ok());
        assert!(validate_key_path("featureFlags.enabled").is_ok());
        assert!(validate_key_path("featureFlags.a.b").is_err());
        assert!(validate_key_path("telemetry.enabled").is_ok());
        assert!(validate_key_path("telemetry").is_err());
        assert!(validate_key_path("telemetry.anonymousId").is_err());
        assert!(validate_key_path("telemetry.noticeSeen").is_err());
        assert!(validate_key_path("completionTipSeen").is_err());
        assert!(validate_key_path("standaloneTipSeen").is_err());
        assert!(validate_key_path("profile.nested").is_err());
        assert!(validate_key_path("unknown").is_err());
        assert!(validate_key_path("__proto__.x").is_err());
    }

    #[test]
    fn validation_rejects_bad_types_and_unknown_keys_pass() {
        let bad = Json::parse(r#"{"profile":"nope"}"#).unwrap();
        assert!(validate(&bad).is_err());
        let bad = Json::parse(r#"{"featureFlags":{"x":1}}"#).unwrap();
        assert!(validate(&bad).is_err());
        let unknown = Json::parse(r#"{"experimental":true}"#).unwrap();
        assert!(validate(&unknown).is_ok());
        let telemetry_bad = Json::parse(r#"{"telemetry":{"enabled":"yes"}}"#).unwrap();
        assert!(validate(&telemetry_bad).is_err());
        let runtime_passthrough = Json::parse(
            r#"{"telemetry":{"enabled":true,"anonymousId":5,"noticeSeen":"text"},"completionTipSeen":true,"standaloneTipSeen":false}"#,
        )
        .unwrap();
        assert!(validate(&runtime_passthrough).is_ok());
        for bad_runtime in [
            r#"{"completionTipSeen":"yes"}"#,
            r#"{"standaloneTipSeen":1}"#,
        ] {
            let value = Json::parse(bad_runtime).unwrap();
            assert!(validate(&value).is_err(), "{bad_runtime}");
        }
    }

    #[test]
    fn workflow_selection_orders_and_derives_profile() {
        let selected =
            parse_workflow_selection("archive,propose,explore,apply,update,sync").unwrap();
        assert_eq!(
            selected,
            ["propose", "explore", "apply", "update", "sync", "archive"]
        );
        assert_eq!(derive_profile(&selected), "core");
        let custom = parse_workflow_selection("1,3").unwrap();
        assert_eq!(custom, ["propose", "new"]);
        assert_eq!(derive_profile(&custom), "custom");
        assert!(parse_workflow_selection("nope").is_err());
        assert_eq!(parse_workflow_selection("").unwrap(), Vec::<String>::new());
    }

    #[test]
    fn yaml_rendering_matches_the_pinned_shape() {
        let value = Json::parse(r#"{"a":1,"b":{"c":true},"d":[1,2]}"#).unwrap();
        assert_eq!(
            format_yaml(&value, 0),
            "a: 1\nb:\n  c: true\nd:\n  - 1\n  - 2"
        );
    }

    fn parse_edit(tokens: &[&str], leading_scope: Option<&str>) -> EditParseOutcome {
        let args: Vec<String> = tokens.iter().map(|token| (*token).to_owned()).collect();
        parse_edit_args(&args, leading_scope.map(str::to_owned))
    }

    #[test]
    fn edit_parser_precedence_and_scope_matrix() {
        use EditParseOutcome::*;

        assert_eq!(parse_edit(&[], None), Run);
        assert_eq!(parse_edit(&["--"], None), Run);

        for tokens in [
            &["--help"][..],
            &["-h"][..],
            &["--bogus", "--help"][..],
            &["--help", "--bogus"][..],
            &["extra", "--help"][..],
            &["--scope", "project", "--help"][..],
            &["--help", "--scope", "project"][..],
            &["--scope", "--", "--help"][..],
            &["--scope=project", "--help"][..],
        ] {
            assert_eq!(parse_edit(tokens, None), Help, "{tokens:?}");
        }
        assert_eq!(parse_edit(&["--help"], Some("project")), Help);

        for tokens in [
            &["--scope"][..],
            &["--help", "--scope"][..],
            &["--bogus", "--scope"][..],
            &["extra", "--scope"][..],
            &["--scope", "global", "--scope"][..],
            &["--scope=global", "--help", "--scope"][..],
        ] {
            assert_eq!(parse_edit(tokens, None), MissingScopeValue, "{tokens:?}");
        }

        for (tokens, expected) in [
            (&["--hel"][..], "--hel"),
            (&["--scop"][..], "--scop"),
            (&["--help="][..], "--help="),
            (&["-hx"][..], "-hx"),
            (&["--help=foo"][..], "--help=foo"),
            (&["--version"][..], "--version"),
            (&["-V"][..], "-V"),
            (&["--no-color"][..], "--no-color"),
            (&["extra", "--bogus"][..], "--bogus"),
            (&["--bogus", "extra"][..], "--bogus"),
            (&["--scope=global", "--bogus"][..], "--bogus"),
            (&["--scope", "--", "--bogus"][..], "--bogus"),
            (&["-x", "--bogus"][..], "-x"),
        ] {
            assert_eq!(
                parse_edit(tokens, None),
                UnknownOption(expected.to_owned()),
                "{tokens:?}"
            );
        }

        for (tokens, count) in [
            (&["-"][..], 1),
            (&["-", "x"][..], 2),
            (&["extra"][..], 1),
            (&["a", "b"][..], 2),
            (&["--", "a", "b"][..], 2),
            (&["--", "--help"][..], 1),
            (&["--", "--scope"][..], 1),
            (&["extra", "--scope", "project"][..], 1),
            (&["--scope", "project", "extra"][..], 1),
            (&["--scope", "--scope", "global"][..], 1),
        ] {
            assert_eq!(
                parse_edit(tokens, None),
                TooManyArguments(count),
                "{tokens:?}"
            );
        }

        for tokens in [
            &["--scope", "project"][..],
            &["--scope=project"][..],
            &["--scope", "--"][..],
            &["--scope", "--help"][..],
            &["--scope", "global", "--scope", "project"][..],
        ] {
            assert_eq!(
                parse_edit(tokens, None),
                ProjectScopeNotImplemented,
                "{tokens:?}"
            );
        }
        assert_eq!(parse_edit(&[], Some("project")), ProjectScopeNotImplemented);
        assert_eq!(
            parse_edit(&["--scope", "project"], Some("global")),
            ProjectScopeNotImplemented
        );
        assert_eq!(parse_edit(&["--scope", "global"], Some("project")), Run);
        assert_eq!(parse_edit(&[], Some("")), Run);
        assert_eq!(parse_edit(&["--scope="], None), Run);
        assert_eq!(parse_edit(&["--scope", ""], None), Run);
        assert_eq!(parse_edit(&["--scope", "global"], None), Run);
        assert_eq!(parse_edit(&["--scope=global"], None), Run);
    }

    #[test]
    fn javascript_array_index_detection_matches_property_order_rules() {
        assert_eq!(js_array_index("0"), Some(0));
        assert_eq!(js_array_index("1"), Some(1));
        assert_eq!(js_array_index("4294967294"), Some(4_294_967_294));
        assert_eq!(js_array_index("4294967295"), None);
        assert_eq!(js_array_index("00"), None);
        assert_eq!(js_array_index("01"), None);
        assert_eq!(js_array_index(""), None);
        assert_eq!(js_array_index("-1"), None);
        assert_eq!(js_array_index("1.0"), None);
        assert_eq!(js_array_index("a"), None);
    }

    fn validate_text(source: &str) -> Result<(), String> {
        validate(&Json::parse(source).expect("valid json"))
    }

    #[test]
    fn validation_messages_match_zod_wording_and_order() {
        assert_eq!(
            validate_text("null").unwrap_err(),
            ": Invalid input: expected object, received null"
        );
        assert_eq!(
            validate_text("[]").unwrap_err(),
            ": Invalid input: expected object, received array"
        );
        assert_eq!(
            validate_text(r#""text""#).unwrap_err(),
            ": Invalid input: expected object, received string"
        );
        assert_eq!(
            validate_text(r#"{"featureFlags":null}"#).unwrap_err(),
            "featureFlags: Invalid input: expected record, received null"
        );
        assert_eq!(
            validate_text(r#"{"featureFlags":[]}"#).unwrap_err(),
            "featureFlags: Invalid input: expected record, received array"
        );
        assert_eq!(
            validate_text(r#"{"featureFlags":{"b":1,"2":2,"a":3,"1":4}}"#).unwrap_err(),
            "featureFlags.1: Invalid input: expected boolean, received number; \
             featureFlags.2: Invalid input: expected boolean, received number; \
             featureFlags.b: Invalid input: expected boolean, received number; \
             featureFlags.a: Invalid input: expected boolean, received number"
        );
        assert_eq!(
            validate_text(r#"{"profile":null,"delivery":null,"skillsScope":null}"#).unwrap_err(),
            "profile: Invalid option: expected one of \"core\"|\"custom\"; \
             delivery: Invalid option: expected one of \"both\"|\"skills\"|\"commands\"; \
             skillsScope: Invalid option: expected one of \"global\"|\"project\""
        );
        assert_eq!(
            validate_text(r#"{"workflows":"x"}"#).unwrap_err(),
            "workflows: Invalid input: expected array, received string"
        );
        assert_eq!(
            validate_text(r#"{"workflows":["ok",1,null]}"#).unwrap_err(),
            "workflows.1: Invalid input: expected string, received number; \
             workflows.2: Invalid input: expected string, received null"
        );
        assert_eq!(
            validate_text(r#"{"defaultStore":false}"#).unwrap_err(),
            "defaultStore: Invalid input: expected string, received boolean"
        );
        assert_eq!(
            validate_text(r#"{"telemetry":[]}"#).unwrap_err(),
            "telemetry: Invalid input: expected object, received array"
        );
        assert_eq!(
            validate_text(r#"{"telemetry":{"enabled":null,"x":1}}"#).unwrap_err(),
            "telemetry.enabled: Invalid input: expected boolean, received null"
        );
        assert_eq!(
            validate_text(
                r#"{"skillsScope":"x","standaloneTipSeen":1,"completionTipSeen":1,"telemetry":1,"defaultStore":1,"workflows":1,"featureFlags":false,"delivery":true,"profile":1}"#
            )
            .unwrap_err(),
            "featureFlags: Invalid input: expected record, received boolean; \
             profile: Invalid option: expected one of \"core\"|\"custom\"; \
             delivery: Invalid option: expected one of \"both\"|\"skills\"|\"commands\"; \
             workflows: Invalid input: expected array, received number; \
             defaultStore: Invalid input: expected string, received number; \
             telemetry: Invalid input: expected object, received number; \
             completionTipSeen: Invalid input: expected boolean, received number; \
             standaloneTipSeen: Invalid input: expected boolean, received number; \
             skillsScope: Invalid option: expected one of \"global\"|\"project\""
        );
    }

    #[test]
    fn feature_flags_record_skips_literal_proto_key_like_zod() {
        assert!(validate_text(r#"{"featureFlags":{"__proto__":1}}"#).is_ok());
        assert_eq!(
            validate_text(r#"{"featureFlags":{"__proto__":null,"a":1}}"#).unwrap_err(),
            "featureFlags.a: Invalid input: expected boolean, received number"
        );
        assert_eq!(
            validate_text(r#"{"featureFlags":{"__proto__":1,"constructor":2,"prototype":3}}"#)
                .unwrap_err(),
            "featureFlags.constructor: Invalid input: expected boolean, received number; \
             featureFlags.prototype: Invalid input: expected boolean, received number"
        );
        assert_eq!(
            validate_text(r#"{"featureFlags":{"__proto__":1,"b":2,"1":3}}"#).unwrap_err(),
            "featureFlags.1: Invalid input: expected boolean, received number; \
             featureFlags.b: Invalid input: expected boolean, received number"
        );
        assert!(validate_text(r#"{"featureFlags":{"__proto__":1,"a":true}}"#).is_ok());
        assert_eq!(
            validate_text(r#"{"featureFlags":{"constructor":1}}"#).unwrap_err(),
            "featureFlags.constructor: Invalid input: expected boolean, received number"
        );
    }

    #[test]
    fn validation_accepts_missing_unknown_and_passthrough_fields() {
        assert!(validate_text("{}").is_ok());
        assert!(validate_text(r#"{"future":{"nested":true}}"#).is_ok());
        assert!(
            validate_text(
                r#"{"featureFlags":{"a":true},"profile":"custom","delivery":"both","workflows":["x"],"defaultStore":"s","telemetry":{"enabled":false,"unknown":[1],"anonymousId":3},"completionTipSeen":true,"standaloneTipSeen":false,"skillsScope":"project"}"#
            )
            .is_ok()
        );
        assert!(validate_text(r#"{"profile":"nope"}"#).is_err());
        assert!(validate_text(r#"{"featureFlags":{"x":1}}"#).is_err());
        assert!(validate_text(r#"{"telemetry":{"enabled":"yes"}}"#).is_err());
        assert!(validate_text(r#"{"completionTipSeen":"yes"}"#).is_err());
        assert!(validate_text(r#"{"standaloneTipSeen":1}"#).is_err());
    }

    #[test]
    fn duplicate_key_json_is_rejected_by_the_existing_strict_parser() {
        assert!(Json::parse(r#"{"profile":"core","profile":"custom"}"#).is_err());
    }
}
