//! OpenSpec 2.3.0 project configuration reader for the compatibility facade.
//!
//! The forgiving fields (`context`, `rules`, `operations`, `references`)
//! follow the pinned reader: invalid values are ignored with a warning. The
//! `lifecycle:` block is separate and strict so an invalid block never blocks
//! unrelated commands while lifecycle reads report the exact issue.

use crate::compat::{
    root::ResolvedRoot,
    yaml::{self, YamlDocument},
};
use regex::Regex;
use saphyr::YamlOwned;
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    path::{Component, Path, PathBuf},
    sync::OnceLock,
};

pub const MAX_CONTEXT_SIZE: usize = 50 * 1024;

const LIFECYCLE_HOOKS: &[&str] = &[
    "change.create.before",
    "change.create.completed",
    "change.apply.before",
    "change.apply.completed",
    "change.archive.before",
    "change.archive.completed",
];

const LIFECYCLE_KEYS: &[&str] = &["actions", "triggers"];
const ACTION_KEYS: &[&str] = &["instructions", "title", "description"];
const TRIGGER_KEYS: &[&str] = &["on", "action", "mode"];

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ProjectConfig {
    pub context: Option<String>,
    pub rules: BTreeMap<String, Vec<String>>,
    pub operations: OperationsConfig,
    pub references: Vec<ReferenceDecl>,
    pub schema: Option<String>,
    pub store: Option<String>,
    pub skills_scope: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct OperationsConfig {
    pub apply: Vec<String>,
    pub archive: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReferenceDecl {
    pub id: String,
    pub remote: Option<String>,
}

#[derive(Debug, Clone)]
pub struct ConfigRead {
    pub config: ProjectConfig,
    pub warnings: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LifecycleConfig {
    pub actions: BTreeMap<String, LifecycleAction>,
    pub triggers: Vec<LifecycleTrigger>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LifecycleAction {
    pub instructions: String,
    pub title: Option<String>,
    pub description: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LifecycleTrigger {
    pub on: String,
    pub action: String,
    pub mode: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LifecycleRead {
    Unconfigured,
    Ok {
        config: LifecycleConfig,
        file_path: PathBuf,
    },
    Invalid {
        issues: Vec<String>,
        file_path: PathBuf,
    },
}

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct LifecycleActionItem {
    pub id: String,
    pub mode: String,
    pub title: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    pub instructions: String,
}

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct OperationLifecycle {
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub before: Vec<LifecycleActionItem>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub completed: Vec<LifecycleActionItem>,
    pub handling: String,
}

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct LifecycleError {
    pub message: String,
    pub issues: Vec<String>,
    pub fix: String,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct LifecycleFields {
    pub lifecycle: Option<OperationLifecycle>,
    pub lifecycle_error: Option<LifecycleError>,
}

impl ProjectConfig {
    pub fn guidance(&self, operation: &str) -> &[String] {
        match operation {
            "apply" => &self.operations.apply,
            "archive" => &self.operations.archive,
            _ => &[],
        }
    }

    pub fn rules_for(&self, artifact: &str) -> &[String] {
        self.rules.get(artifact).map(Vec::as_slice).unwrap_or(&[])
    }

    /// Untrimmed context when it is not blank, matching `loadOperationInputs`.
    pub fn operation_context(&self) -> Option<&str> {
        self.context
            .as_deref()
            .filter(|context| !context.trim().is_empty())
    }

    /// Trimmed context for artifact instructions.
    pub fn artifact_context(&self) -> Option<&str> {
        self.context
            .as_deref()
            .map(str::trim)
            .filter(|context| !context.is_empty())
    }
}

pub fn config_path(root: &Path) -> Option<PathBuf> {
    let yaml = root.join("openspec/config.yaml");
    if yaml.is_file() {
        return Some(yaml);
    }
    let yml = root.join("openspec/config.yml");
    yml.is_file().then_some(yml)
}

fn warning_header(path: &Path, error: &yaml::YamlError) -> String {
    let first = error.detail().split('\n').next().unwrap_or(error.detail());
    format!(
        "Warning: could not parse {} ({first}); ignoring it.",
        path.display()
    )
}

pub fn read_config(root: &Path) -> ConfigRead {
    let Some(path) = config_path(root) else {
        return ConfigRead {
            config: ProjectConfig::default(),
            warnings: Vec::new(),
        };
    };
    let text = match fs::read_to_string(&path) {
        Ok(text) => text,
        Err(error) => {
            return ConfigRead {
                config: ProjectConfig::default(),
                warnings: vec![format!(
                    "Warning: could not parse {} ({error}); ignoring it.",
                    path.display()
                )],
            };
        }
    };
    // A valid document is authoritative (anchors, tags, explicit/flow keys);
    // only a document that cannot be loaded falls back to the forgiving
    // lifecycle-stripped text.
    let document = match yaml::load_optional_document(&text) {
        Ok(Some(document)) => Some(document),
        Ok(None) => None,
        Err(_) => match yaml::load_optional_document(&forgiving_config_text(&text)) {
            Ok(document) => document,
            Err(error) => {
                return ConfigRead {
                    config: ProjectConfig::default(),
                    warnings: vec![warning_header(&path, &error)],
                };
            }
        },
    };
    let Some(document) = document else {
        return ConfigRead {
            config: ProjectConfig::default(),
            warnings: Vec::new(),
        };
    };
    let mut warnings = Vec::new();
    let config = parse_config(&document, &path, &mut warnings);
    ConfigRead { config, warnings }
}

fn parse_config(document: &YamlDocument, path: &Path, warnings: &mut Vec<String>) -> ProjectConfig {
    let mut config = ProjectConfig::default();
    let Some(mapping) = yaml::mapping_node(document.root()) else {
        warnings.push("openspec/config.yaml is not a valid YAML object".to_owned());
        return config;
    };
    if let Some(value) = yaml::get(mapping, "schema") {
        match value.as_str() {
            Some(value) if !value.is_empty() => config.schema = Some(value.to_owned()),
            _ => warnings
                .push("Invalid 'schema' field in config (must be non-empty string)".to_owned()),
        }
    }
    if let Some(value) = yaml::get(mapping, "context") {
        match value.as_str() {
            Some(value) => {
                if value.len() > MAX_CONTEXT_SIZE {
                    warnings.push(format!(
                        "Context too large ({:.1}KB, limit: {}KB)",
                        value.len() as f64 / 1024.0,
                        MAX_CONTEXT_SIZE / 1024
                    ));
                    warnings.push("Ignoring context field".to_owned());
                } else {
                    config.context = Some(value.to_owned());
                }
            }
            None => warnings.push("Invalid 'context' field in config (must be string)".to_owned()),
        }
    }
    if let Some(value) = yaml::get(mapping, "rules") {
        parse_rules(value, &mut config, warnings);
    }
    if let Some(value) = yaml::get(mapping, "operations") {
        parse_operations(value, &mut config, warnings);
    }
    if let Some(value) = yaml::get(mapping, "references") {
        parse_references(value, &mut config, warnings);
    }
    if let Some(value) = yaml::get(mapping, "store") {
        if let Some(value) = value.as_str() {
            config.store = Some(value.to_owned());
        } else {
            warnings.push(format!(
                "Warning: ignoring invalid store: field in {} (must be a single store id string).",
                path.display()
            ));
        }
    }
    if let Some(value) = yaml::get(mapping, "skillsScope") {
        match value.as_str() {
            Some("project" | "global") => {
                config.skills_scope = value.as_str().map(str::to_owned);
            }
            _ => warnings.push(
                "Invalid 'skillsScope' field in config (must be \"project\" or \"global\")"
                    .to_owned(),
            ),
        }
    }
    config
}

fn describe_yaml_type(value: &YamlOwned) -> String {
    if value.is_null() {
        return "null".to_owned();
    }
    if yaml::sequence_node(value).is_some() {
        return "a nested list".to_owned();
    }
    if yaml::mapping_node(value).is_some() {
        return "a mapping".to_owned();
    }
    if value.as_integer().is_some() || value.as_floating_point().is_some() {
        return "a number".to_owned();
    }
    if value.as_bool().is_some() {
        return "a boolean".to_owned();
    }
    if value.as_str().is_some() {
        return "a string".to_owned();
    }
    "an unsupported value".to_owned()
}

fn parse_rules(value: &YamlOwned, config: &mut ProjectConfig, warnings: &mut Vec<String>) {
    let Some(rules) = yaml::mapping_node(value) else {
        warnings.push("Invalid 'rules' field in config (must be object)".to_owned());
        return;
    };
    for (key, value) in rules {
        let Some(artifact) = key.as_str() else {
            warnings.push("Invalid 'rules' field in config (must be object)".to_owned());
            return;
        };
        let base = format!(
            "Rules for '{artifact}' must be an array of strings, ignoring this artifact's rules"
        );
        let Some(items) = yaml::sequence_node(value) else {
            warnings.push(format!(
                "{base}. rules.{artifact} is {}",
                describe_yaml_type(value)
            ));
            continue;
        };
        let mut bad = Vec::new();
        for (index, item) in items.iter().enumerate() {
            if item.as_str().is_none() {
                bad.push(format!(
                    "rules.{artifact}[{index}] is {}",
                    describe_yaml_type(item)
                ));
            }
        }
        if !bad.is_empty() {
            let has_mapping = items.iter().any(|item| yaml::mapping_node(item).is_some());
            let hint = if has_mapping {
                " — an unquoted \": \" makes YAML read the item as a key/value pair; quote the whole scalar to keep it a string."
            } else {
                ""
            };
            warnings.push(format!("{base}. {}{hint}", bad.join("; ")));
            continue;
        }
        let parsed: Vec<String> = items
            .iter()
            .filter_map(YamlOwned::as_str)
            .filter(|rule| !rule.is_empty())
            .map(str::to_owned)
            .collect();
        if parsed.len() < items.len() {
            warnings.push(format!(
                "Some rules for '{artifact}' are empty strings, ignoring them"
            ));
        }
        if !parsed.is_empty() {
            config.rules.insert(artifact.to_owned(), parsed);
        }
    }
}

fn parse_operations(value: &YamlOwned, config: &mut ProjectConfig, warnings: &mut Vec<String>) {
    let Some(operations) = yaml::mapping_node(value) else {
        warnings.push("Invalid 'operations' field in config (must be object)".to_owned());
        return;
    };
    for (key, value) in operations {
        let Some(operation) = key.as_str() else {
            continue;
        };
        if operation != "apply" && operation != "archive" {
            warnings.push(format!(
                "Unknown operation ID '{operation}' in config. Supported operation IDs: apply, archive"
            ));
            continue;
        }
        let Some(operation_map) = yaml::mapping_node(value) else {
            warnings.push(format!(
                "Invalid 'operations.{operation}' field in config (must be object), ignoring this operation"
            ));
            continue;
        };
        let unknown: Vec<&str> = operation_map
            .iter()
            .filter_map(|(field, _)| field.as_str())
            .filter(|field| *field != "guidance")
            .collect();
        if !unknown.is_empty() {
            warnings.push(format!(
                "Unknown field(s) in 'operations.{operation}': {}. Supported fields: guidance",
                unknown.join(", ")
            ));
        }
        let Some(guidance) = yaml::get(operation_map, "guidance") else {
            continue;
        };
        let Some(items) = yaml::sequence_node(guidance) else {
            warnings.push(format!(
                "Guidance for operation '{operation}' must be an array of strings, ignoring this operation's guidance"
            ));
            continue;
        };
        if items.iter().any(|item| item.as_str().is_none()) {
            warnings.push(format!(
                "Guidance for operation '{operation}' must be an array of strings, ignoring this operation's guidance"
            ));
            continue;
        }
        let parsed: Vec<String> = items
            .iter()
            .filter_map(YamlOwned::as_str)
            .filter(|entry| !entry.is_empty())
            .map(str::to_owned)
            .collect();
        if parsed.len() < items.len() {
            warnings.push(format!(
                "Some guidance for operation '{operation}' are empty strings, ignoring them"
            ));
        }
        if parsed.is_empty() {
            continue;
        }
        if operation == "apply" {
            config.operations.apply = parsed;
        } else {
            config.operations.archive = parsed;
        }
    }
}

fn parse_references(value: &YamlOwned, config: &mut ProjectConfig, warnings: &mut Vec<String>) {
    let Some(entries) = yaml::sequence_node(value) else {
        warnings.push(
            "Invalid 'references' field in config (must be an array of store ids)".to_owned(),
        );
        return;
    };
    let mut by_id: BTreeMap<String, ReferenceDecl> = BTreeMap::new();
    let mut order: Vec<String> = Vec::new();
    let mut dropped_entries = false;
    let mut dropped_remotes = false;
    for entry in entries {
        let declaration = match entry.as_str() {
            Some(id) => Some(ReferenceDecl {
                id: id.to_owned(),
                remote: None,
            }),
            None => yaml::mapping_node(entry).and_then(|map| {
                let id = yaml::get(map, "id")?.as_str()?.to_owned();
                let remote = match yaml::get(map, "remote") {
                    None => None,
                    Some(node) => match node.as_str() {
                        Some(value) if !value.is_empty() => Some(value.to_owned()),
                        _ => {
                            dropped_remotes = true;
                            None
                        }
                    },
                };
                Some(ReferenceDecl { id, remote })
            }),
        };
        let Some(declaration) = declaration else {
            dropped_entries = true;
            continue;
        };
        if let Some(existing) = by_id.get_mut(&declaration.id) {
            if existing.remote.is_none() && declaration.remote.is_some() {
                existing.remote = declaration.remote;
            }
        } else {
            order.push(declaration.id.clone());
            by_id.insert(declaration.id.clone(), declaration);
        }
    }
    if dropped_entries {
        warnings.push("Some 'references' entries are invalid, ignoring them".to_owned());
    }
    if dropped_remotes {
        warnings.push(
            "Some 'references' remotes are not non-empty strings; the ids are kept without a clone source"
                .to_owned(),
        );
    }
    config.references = order
        .into_iter()
        .filter_map(|id| by_id.remove(&id))
        .collect();
}

fn indent_width(line: &str) -> usize {
    line.chars()
        .take_while(|ch| *ch == ' ' || *ch == '\t')
        .count()
}

fn trim_yaml_start(text: &str) -> &str {
    text.trim_start_matches(|ch: char| ch == '\u{feff}' || ch.is_whitespace())
}

fn strip_yaml_properties(text: &str) -> &str {
    let mut rest = text.trim_start();
    loop {
        if let Some(after) = rest.strip_prefix('&') {
            rest = after
                .find(char::is_whitespace)
                .map(|index| &after[index..])
                .unwrap_or("")
                .trim_start();
        } else if let Some(after) = rest.strip_prefix("!<") {
            rest = after
                .find('>')
                .map(|index| &after[index + 1..])
                .unwrap_or("")
                .trim_start();
        } else if rest.starts_with('!') {
            rest = rest
                .find(char::is_whitespace)
                .map(|index| &rest[index..])
                .unwrap_or("")
                .trim_start();
        } else {
            return rest;
        }
    }
}

fn decode_yaml_key(text: &str) -> Option<String> {
    let key = trim_yaml_start(text)
        .strip_prefix('?')
        .map(str::trim)
        .unwrap_or_else(|| trim_yaml_start(text));
    let key = strip_yaml_properties(key).trim();
    if let Some(inner) = key
        .strip_prefix('"')
        .and_then(|value| value.strip_suffix('"'))
    {
        let mut out = String::new();
        let mut chars = inner.chars().peekable();
        while let Some(ch) = chars.next() {
            if ch != '\\' {
                out.push(ch);
                continue;
            }
            match chars.next()? {
                'n' => out.push('\n'),
                't' => out.push('\t'),
                'r' => out.push('\r'),
                '0' => out.push('\0'),
                '"' => out.push('"'),
                '\\' => out.push('\\'),
                '/' => out.push('/'),
                'x' => {
                    let digits: String = (0..2).filter_map(|_| chars.next()).collect();
                    out.push(char::from_u32(u32::from_str_radix(&digits, 16).ok()?)?);
                }
                'u' => {
                    let digits: String = (0..4).filter_map(|_| chars.next()).collect();
                    out.push(char::from_u32(u32::from_str_radix(&digits, 16).ok()?)?);
                }
                other => out.push(other),
            }
        }
        Some(out)
    } else if let Some(inner) = key
        .strip_prefix('\'')
        .and_then(|value| value.strip_suffix('\''))
    {
        Some(inner.replace("''", "'"))
    } else {
        Some(key.to_owned())
    }
}

fn lifecycle_key(text: &str) -> bool {
    decode_yaml_key(text).as_deref() == Some("lifecycle")
}

fn is_document_marker(trimmed: &str) -> bool {
    trimmed == "---"
        || trimmed.starts_with("--- ")
        || trimmed == "..."
        || trimmed.starts_with("... ")
}

fn is_standalone_property_line(trimmed: &str) -> bool {
    let rest = strip_yaml_properties(trimmed).trim_start();
    rest.is_empty() || rest.starts_with('#')
}

fn block_base_indent(lines: &[&str]) -> usize {
    lines
        .iter()
        .filter(|line| {
            let trimmed = trim_yaml_start(line);
            !trimmed.is_empty()
                && !trimmed.starts_with('#')
                && !trimmed.starts_with('%')
                && !is_document_marker(trimmed)
                && !is_standalone_property_line(trimmed)
        })
        .map(|line| indent_width(line))
        .min()
        .unwrap_or(0)
}

fn block_lifecycle_ranges(text: &str) -> Vec<(usize, usize)> {
    let lines: Vec<&str> = text.lines().collect();
    let base = block_base_indent(&lines);
    let mut ranges = Vec::new();
    let mut index = 0;
    while index < lines.len() {
        let line = lines[index];
        let indent = indent_width(line);
        let trimmed = trim_yaml_start(line);
        let explicit = indent == base
            && trimmed
                .strip_prefix('?')
                .is_some_and(|key| lifecycle_key(key.trim()));
        let key = line
            .find(':')
            .filter(|_| indent == base && !explicit)
            .map(|colon| &line[..colon]);
        if explicit || key.is_some_and(lifecycle_key) {
            let start = index;
            index += 1;
            while index < lines.len() {
                let next = lines[index];
                let next_trimmed = trim_yaml_start(next);
                if explicit && indent_width(next) == base && next_trimmed.starts_with(':') {
                    index += 1;
                    continue;
                }
                if !next_trimmed.is_empty() && indent_width(next) <= base {
                    break;
                }
                index += 1;
            }
            ranges.push((start, index));
        } else {
            index += 1;
        }
    }
    ranges
}

/// First significant character (skipping whitespace and comments).
fn first_significant(text: &str) -> Option<char> {
    let mut rest = text;
    loop {
        rest = trim_yaml_start(rest);
        if rest.starts_with('#') || rest.starts_with('%') {
            let index = rest.find('\n')?;
            rest = &rest[index + 1..];
        } else if let Some(after) = rest.strip_prefix("---") {
            rest = after;
        } else if let Some(after) = rest.strip_prefix("...") {
            rest = after;
        } else if let Some(after) = rest.strip_prefix("!<") {
            rest = after
                .find('>')
                .map(|index| &after[index + 1..])
                .unwrap_or("");
        } else if rest.starts_with('!') || rest.starts_with('&') {
            rest = rest
                .find(char::is_whitespace)
                .map(|index| &rest[index..])
                .unwrap_or("");
        } else {
            return rest.chars().next();
        }
    }
}

/// Byte ranges of top-level entries named `lifecycle` in a flow root mapping.
fn flow_lifecycle_ranges(text: &str) -> Option<Vec<(usize, usize)>> {
    if first_significant(text) != Some('{') {
        return None;
    }
    let bytes = text.as_bytes();
    let mut ranges = Vec::new();
    let mut entry_start = 0;
    let mut colon: Option<usize> = None;
    let mut braces = 0usize;
    let mut brackets = 0usize;
    let mut quote: Option<u8> = None;
    let mut escape = false;
    let mut comment = false;
    for (position, byte) in bytes.iter().copied().enumerate() {
        if comment {
            if byte == b'\n' {
                comment = false;
                if text[entry_start..position].trim().is_empty() {
                    entry_start = position + 1;
                    colon = None;
                }
            }
            continue;
        }
        if let Some(active) = quote {
            if escape {
                escape = false;
            } else if byte == b'\\' && active == b'"' {
                escape = true;
            } else if byte == active {
                quote = None;
            }
            continue;
        }
        match byte {
            b'"' | b'\'' => quote = Some(byte),
            b'#' => comment = true,
            b'{' => {
                if braces == 0 {
                    entry_start = position + 1;
                }
                braces += 1;
            }
            b'}' => {
                if braces == 1 && brackets == 0 {
                    finalize_flow_entry(text, entry_start, position, colon, &mut ranges);
                    break;
                }
                braces = braces.saturating_sub(1);
            }
            b'[' => brackets += 1,
            b']' => brackets = brackets.saturating_sub(1),
            b':' if braces == 1 && brackets == 0 && colon.is_none() => colon = Some(position),
            b',' if braces == 1 && brackets == 0 => {
                finalize_flow_entry(text, entry_start, position, colon, &mut ranges);
                entry_start = position + 1;
                colon = None;
            }
            _ => {}
        }
    }
    Some(ranges)
}

fn finalize_flow_entry(
    text: &str,
    start: usize,
    end: usize,
    colon: Option<usize>,
    ranges: &mut Vec<(usize, usize)>,
) {
    let Some(colon) = colon.filter(|colon| *colon >= start && *colon < end) else {
        return;
    };
    let key = text[start..colon].split(" #").next().unwrap_or("").trim();
    if lifecycle_key(key) {
        ranges.push((start, end));
    }
}

fn lifecycle_ranges(text: &str) -> Vec<(usize, usize)> {
    flow_lifecycle_ranges(text).unwrap_or_else(|| block_lifecycle_ranges(text))
}

fn parsed_lifecycle_count(text: &str) -> Option<usize> {
    match yaml::load_optional_document(text) {
        Ok(Some(document)) => Some(
            yaml::mapping_node(document.root())
                .map(|mapping| {
                    mapping
                        .iter()
                        .filter(|(key, _)| yaml::scalar_str(key) == Some("lifecycle"))
                        .count()
                })
                .unwrap_or(0),
        ),
        Ok(None) => Some(0),
        Err(_) => None,
    }
}

fn top_level_lifecycle_count(text: &str) -> usize {
    parsed_lifecycle_count(text).unwrap_or_else(|| lifecycle_ranges(text).len())
}

fn remove_flow_entry(text: &str, start: usize, end: usize) -> String {
    let mut out = text.to_owned();
    let bytes = out.as_bytes();
    let mut remove_start = start;
    let mut remove_end = end;
    let mut next = end;
    while next < bytes.len() && bytes[next].is_ascii_whitespace() {
        next += 1;
    }
    if next < bytes.len() && bytes[next] == b',' {
        remove_end = next + 1;
    } else {
        let mut previous = start;
        while previous > 0 && bytes[previous - 1].is_ascii_whitespace() {
            previous -= 1;
        }
        if previous > 0 && bytes[previous - 1] == b',' {
            remove_start = previous - 1;
        }
    }
    out.replace_range(remove_start..remove_end, "");
    out
}

/// The config text with top-level `lifecycle` entries removed. Root selection
/// uses this so a broken lifecycle entry cannot masquerade as a broken store
/// pointer, matching the pinned resolver.
pub fn forgiving_config_text(text: &str) -> String {
    if first_significant(text) == Some('{') {
        let mut out = text.to_owned();
        for (start, end) in lifecycle_ranges(text).into_iter().rev() {
            out = remove_flow_entry(&out, start, end);
        }
        return out;
    }
    let lines: Vec<&str> = text.lines().collect();
    let base = block_base_indent(&lines);
    let ranges = block_lifecycle_ranges(text);
    let mut remaining = String::new();
    for (index, line) in lines.iter().enumerate() {
        if ranges
            .iter()
            .any(|(start, end)| index >= *start && index < *end)
        {
            continue;
        }
        let trimmed = trim_yaml_start(line);
        if is_document_marker(trimmed) {
            continue;
        }
        if indent_width(line) >= base && line.len() >= base {
            remaining.push_str(&line[base..]);
        } else {
            remaining.push_str(line);
        }
        remaining.push('\n');
    }
    remaining
}

pub fn read_lifecycle(root: &Path) -> LifecycleRead {
    let Some(path) = config_path(root) else {
        return LifecycleRead::Unconfigured;
    };
    let text = match fs::read_to_string(&path) {
        Ok(text) => text,
        Err(error) => {
            return LifecycleRead::Invalid {
                issues: vec![format!("Could not read {} ({error}).", path.display())],
                file_path: path,
            };
        }
    };
    let count = top_level_lifecycle_count(&text);
    if count > 1 {
        return LifecycleRead::Invalid {
            issues: vec![format!(
                "Duplicate top-level 'lifecycle' key in {}. Combine all actions and triggers under one 'lifecycle:' block.",
                path.display()
            )],
            file_path: path,
        };
    }
    let document = match yaml::load_optional_document(&text) {
        Ok(Some(document)) => document,
        Ok(None) => return LifecycleRead::Unconfigured,
        Err(error) => {
            return LifecycleRead::Invalid {
                issues: vec![format!(
                    "Could not parse {} ({}).",
                    path.display(),
                    error.detail().split('\n').next().unwrap_or(error.detail())
                )],
                file_path: path,
            };
        }
    };
    let Some(mapping) = yaml::mapping_node(document.root()) else {
        return LifecycleRead::Unconfigured;
    };
    let Some(raw) = yaml::get(mapping, "lifecycle") else {
        return LifecycleRead::Unconfigured;
    };
    match parse_lifecycle(raw) {
        Ok(config) => LifecycleRead::Ok {
            config,
            file_path: path,
        },
        Err(issues) => LifecycleRead::Invalid {
            issues,
            file_path: path,
        },
    }
}

fn parse_lifecycle(raw: &YamlOwned) -> Result<LifecycleConfig, Vec<String>> {
    let mut issues = Vec::new();
    if yaml::is_null_node(raw) {
        return Ok(LifecycleConfig {
            actions: BTreeMap::new(),
            triggers: Vec::new(),
        });
    }
    let Some(mapping) = yaml::mapping_node(raw) else {
        return Err(vec![
            "lifecycle must be a mapping with 'actions' and 'triggers'.".to_owned(),
        ]);
    };
    collect_semantic_duplicates(raw, "lifecycle", &mut issues);
    for (key, _) in mapping {
        if yaml::scalar_str(key).is_none() {
            issues.push("lifecycle contains a non-string key.".to_owned());
        }
    }
    let extra: Vec<&str> = mapping
        .iter()
        .filter_map(|(key, _)| yaml::scalar_str(key))
        .filter(|key| !LIFECYCLE_KEYS.contains(key))
        .collect();
    if !extra.is_empty() {
        issues.push(format!(
            "Unknown key(s) in lifecycle: {}. Supported keys: actions, triggers.",
            extra.join(", ")
        ));
    }
    let actions = validate_actions(yaml::get(mapping, "actions"), &mut issues);
    let triggers = validate_triggers(
        yaml::get(mapping, "triggers"),
        &actions.keys().cloned().collect(),
        &mut issues,
    );
    if issues.is_empty() {
        Ok(LifecycleConfig { actions, triggers })
    } else {
        Err(issues)
    }
}

fn collect_semantic_duplicates(node: &YamlOwned, at: &str, issues: &mut Vec<String>) {
    if let Some(mapping) = yaml::mapping_node(node) {
        let mut seen = BTreeSet::new();
        for (key, value) in mapping {
            let name = yaml::scalar_str(key).unwrap_or("<non-string>");
            if !seen.insert(name.to_owned()) {
                if at == "lifecycle.actions" {
                    issues.push(format!(
                        "Duplicate action id '{name}' in lifecycle.actions."
                    ));
                } else {
                    issues.push(format!("Duplicate key '{name}' in {at}."));
                }
            }
            collect_semantic_duplicates(value, &format!("{at}.{name}"), issues);
        }
    } else if let Some(items) = yaml::sequence_node(node) {
        for (index, item) in items.iter().enumerate() {
            collect_semantic_duplicates(item, &format!("{at}[{index}]"), issues);
        }
    }
}

fn unknown_keys(mapping: &saphyr::MappingOwned, allowed: &[&str]) -> Vec<String> {
    mapping
        .iter()
        .filter_map(|(key, _)| yaml::scalar_str(key))
        .filter(|key| !allowed.contains(key))
        .map(str::to_owned)
        .collect()
}

fn validate_actions(
    raw: Option<&YamlOwned>,
    issues: &mut Vec<String>,
) -> BTreeMap<String, LifecycleAction> {
    let mut actions = BTreeMap::new();
    let Some(raw) = raw else {
        return actions;
    };
    if yaml::is_null_node(raw) {
        return actions;
    }
    let Some(mapping) = yaml::mapping_node(raw) else {
        issues.push("lifecycle.actions must be a mapping of action ids to actions.".to_owned());
        return actions;
    };
    for (key, value) in mapping {
        let Some(id) = yaml::scalar_str(key) else {
            issues.push("lifecycle.actions contains a non-string action id.".to_owned());
            continue;
        };
        let at = format!("lifecycle.actions.{id}");
        if !is_kebab_id(id) {
            issues.push(format!(
                "Invalid action id '{id}': action ids must be kebab-case (for example requirements-review)."
            ));
        }
        let Some(action) = yaml::mapping_node(value) else {
            issues.push(format!(
                "{at} must be a mapping with an 'instructions' field."
            ));
            continue;
        };
        for (field, _) in action {
            if yaml::scalar_str(field).is_none() {
                issues.push(format!("{at} contains a non-string key."));
            }
        }
        let extra = unknown_keys(action, ACTION_KEYS);
        if !extra.is_empty() {
            issues.push(format!(
                "Unknown key(s) in {at}: {}. Supported keys: instructions, title, description.",
                extra.join(", ")
            ));
        }
        let instructions = yaml::get(action, "instructions").and_then(YamlOwned::as_str);
        if instructions.is_none_or(|value| value.trim().is_empty()) {
            issues.push(format!(
                "{at}.instructions is required and must be a non-empty string."
            ));
        }
        for (field, node) in [
            ("title", yaml::get(action, "title")),
            ("description", yaml::get(action, "description")),
        ] {
            if let Some(node) = node
                && node.as_str().is_none_or(|value| value.trim().is_empty())
            {
                issues.push(format!("{at}.{field} must be a non-empty string when set."));
            }
        }
        if let Some(instructions) = instructions {
            let title = yaml::get(action, "title")
                .and_then(YamlOwned::as_str)
                .map(str::trim)
                .filter(|value| !value.is_empty())
                .map(str::to_owned);
            let description = yaml::get(action, "description")
                .and_then(YamlOwned::as_str)
                .map(str::trim)
                .filter(|value| !value.is_empty())
                .map(str::to_owned);
            actions.insert(
                id.to_owned(),
                LifecycleAction {
                    instructions: instructions.trim().to_owned(),
                    title,
                    description,
                },
            );
        }
    }
    actions
}

fn validate_triggers(
    raw: Option<&YamlOwned>,
    action_ids: &BTreeSet<String>,
    issues: &mut Vec<String>,
) -> Vec<LifecycleTrigger> {
    let mut triggers = Vec::new();
    let Some(raw) = raw else {
        return triggers;
    };
    if yaml::is_null_node(raw) {
        return triggers;
    }
    let Some(items) = yaml::sequence_node(raw) else {
        issues.push("lifecycle.triggers must be a list of triggers.".to_owned());
        return triggers;
    };
    let mut seen_pairs = BTreeSet::new();
    for (index, item) in items.iter().enumerate() {
        let at = format!("lifecycle.triggers[{index}]");
        let Some(trigger) = yaml::mapping_node(item) else {
            issues.push(format!(
                "{at} must be a mapping with 'on', 'action', and 'mode'."
            ));
            continue;
        };
        if yaml::get(trigger, "policy").is_some() {
            issues.push(format!(
                "{at} sets 'policy', which is not supported yet. Remove it: triggers support 'mode' (suggest or auto) only."
            ));
        }
        for (field, _) in trigger {
            if yaml::scalar_str(field).is_none() {
                issues.push(format!("{at} contains a non-string key."));
            }
        }
        let extra: Vec<String> = unknown_keys(trigger, TRIGGER_KEYS)
            .into_iter()
            .filter(|key| key != "policy")
            .collect();
        if !extra.is_empty() {
            issues.push(format!(
                "Unknown key(s) in {at}: {}. Supported keys: on, action, mode.",
                extra.join(", ")
            ));
        }
        let on = yaml::get(trigger, "on").and_then(YamlOwned::as_str);
        let action = yaml::get(trigger, "action").and_then(YamlOwned::as_str);
        let mode = yaml::get(trigger, "mode").and_then(YamlOwned::as_str);
        let mut valid = true;
        match on {
            None => {
                issues.push(format!("{at}.on is required and must be a hook name."));
                valid = false;
            }
            Some(on) => {
                if let Some(problem) = hook_problem(on) {
                    issues.push(format!("{at}.on: {problem}"));
                    valid = false;
                }
            }
        }
        match action {
            None => {
                issues.push(format!("{at}.action is required and must be an action id."));
                valid = false;
            }
            Some(action) if !action_ids.contains(action) => {
                issues.push(format!(
                    "{at}.action '{action}' does not match any action in lifecycle.actions."
                ));
                valid = false;
            }
            Some(_) => {}
        }
        match mode {
            None => {
                issues.push(format!("{at}.mode is required: use suggest or auto."));
                valid = false;
            }
            Some(mode) if !matches!(mode, "suggest" | "auto") => {
                issues.push(format!(
                    "{at}.mode '{mode}' is not supported: use suggest or auto."
                ));
                valid = false;
            }
            Some(_) => {}
        }
        if !valid {
            continue;
        }
        let (Some(on), Some(action), Some(mode)) = (on, action, mode) else {
            continue;
        };
        if !seen_pairs.insert((on.to_owned(), action.to_owned())) {
            issues.push(format!(
                "{at} duplicates an earlier trigger for action '{action}' on '{on}'."
            ));
            continue;
        }
        triggers.push(LifecycleTrigger {
            on: on.to_owned(),
            action: action.to_owned(),
            mode: mode.to_owned(),
        });
    }
    triggers
}

pub fn is_kebab_id(value: &str) -> bool {
    static PATTERN: OnceLock<Regex> = OnceLock::new();
    PATTERN
        .get_or_init(|| Regex::new(r"^[a-z0-9]+(?:-[a-z0-9]+)*$").expect("kebab regex"))
        .is_match(value)
}

pub fn hook_problem(value: &str) -> Option<String> {
    if LIFECYCLE_HOOKS.contains(&value) {
        return None;
    }
    if let Some(rest) = value.strip_prefix("custom.") {
        if rest.split('.').all(is_kebab_id) {
            return None;
        }
        return Some(format!(
            "Invalid custom hook '{value}': each segment after 'custom.' must be kebab-case (for example custom.security-review.completed)."
        ));
    }
    Some(format!(
        "Unknown hook '{value}'. Use a built-in hook ({}) or a custom hook starting with 'custom.'.",
        LIFECYCLE_HOOKS.join(", ")
    ))
}

pub fn resolve_lifecycle_actions(config: &LifecycleConfig, hook: &str) -> Vec<LifecycleActionItem> {
    config
        .triggers
        .iter()
        .filter(|trigger| trigger.on == hook)
        .filter_map(|trigger| {
            let action = config.actions.get(&trigger.action)?;
            Some(LifecycleActionItem {
                id: trigger.action.clone(),
                mode: trigger.mode.clone(),
                title: action
                    .title
                    .clone()
                    .unwrap_or_else(|| trigger.action.clone()),
                description: action.description.clone(),
                instructions: action.instructions.clone(),
            })
        })
        .collect()
}

pub fn with_store_flag(root: &ResolvedRoot, command: &str) -> String {
    match &root.store_id {
        Some(id) => format!("{command} --store {id}"),
        None => command.to_owned(),
    }
}

fn to_lifecycle_error(read: &LifecycleRead, root: &ResolvedRoot) -> LifecycleError {
    let (issues, file_path) = match read {
        LifecycleRead::Invalid { issues, file_path } => (issues.clone(), file_path),
        _ => unreachable!("only invalid reads become errors"),
    };
    let count = issues.len();
    LifecycleError {
        message: format!(
            "Invalid lifecycle config in {} ({count} {}). Lifecycle actions were not loaded.",
            file_path.display(),
            if count == 1 { "problem" } else { "problems" }
        ),
        issues,
        fix: format!(
            "Fix lifecycle: in {}, then check it with {}.",
            file_path.display(),
            with_store_flag(root, "openspec lifecycle actions")
        ),
    }
}

fn canonical_directory(start: &Path) -> PathBuf {
    let mut normalized = PathBuf::new();
    let joined = if start.is_absolute() {
        start.to_path_buf()
    } else {
        std::env::current_dir()
            .map(|cwd| cwd.join(start))
            .unwrap_or_else(|_| start.to_path_buf())
    };
    for component in joined.components() {
        match component {
            Component::CurDir => {}
            Component::ParentDir => {
                normalized.pop();
            }
            other => normalized.push(other.as_os_str()),
        }
    }
    match fs::metadata(&normalized) {
        Ok(metadata) if metadata.is_dir() => fs::canonicalize(&normalized).unwrap_or(normalized),
        Ok(_) => {
            let directory = normalized
                .parent()
                .map(Path::to_path_buf)
                .unwrap_or(normalized);
            fs::canonicalize(&directory).unwrap_or(directory)
        }
        Err(_) => normalized,
    }
}

pub fn read_lifecycle_for_root(root: &ResolvedRoot, start: &Path) -> LifecycleRead {
    match pointer_repo_lifecycle_issue(root, start) {
        Some((issue, file_path)) => LifecycleRead::Invalid {
            issues: vec![issue],
            file_path,
        },
        None => read_lifecycle(&root.path),
    }
}

fn pointer_repo_lifecycle_issue(root: &ResolvedRoot, start: &Path) -> Option<(String, PathBuf)> {
    let store_id = root.store_id.as_deref()?;
    let mut current = canonical_directory(start);
    loop {
        let openspec = current.join("openspec");
        if openspec.is_dir() {
            let has_planning = openspec.join("specs").is_dir() || openspec.join("changes").is_dir();
            if !has_planning {
                let config = config_path(&current)?;
                let text = fs::read_to_string(&config).ok()?;
                let (pointer, has_lifecycle) = match yaml::load_optional_document(&text) {
                    Ok(Some(document)) => {
                        let mapping = yaml::mapping_node(document.root());
                        (
                            mapping
                                .and_then(|mapping| yaml::get(mapping, "store"))
                                .and_then(YamlOwned::as_str)
                                .map(str::to_owned),
                            mapping.is_some_and(|mapping| {
                                mapping
                                    .iter()
                                    .any(|(key, _)| yaml::scalar_str(key) == Some("lifecycle"))
                            }),
                        )
                    }
                    Ok(None) => (None, false),
                    Err(_) => {
                        let forgiving = forgiving_config_text(&text);
                        let pointer = yaml::load_optional_document(&forgiving)
                            .ok()
                            .flatten()
                            .and_then(|document| {
                                yaml::mapping_node(document.root())
                                    .and_then(|mapping| yaml::get(mapping, "store"))
                                    .and_then(YamlOwned::as_str)
                                    .map(str::to_owned)
                            });
                        (pointer, top_level_lifecycle_count(&text) > 0)
                    }
                };
                if pointer.as_deref() == Some(store_id) && has_lifecycle {
                    return Some((
                        format!(
                            "{} only points at store '{store_id}', so its lifecycle: block would be ignored. Move lifecycle: into the store's openspec/config.yaml ({}).",
                            config.display(),
                            root.path.display()
                        ),
                        config,
                    ));
                }
                return None;
            }
            return None;
        }
        let parent = current.parent()?;
        if parent == current {
            return None;
        }
        current = parent.to_path_buf();
    }
}

pub fn operation_lifecycle(root: &ResolvedRoot, operation: &str, start: &Path) -> LifecycleFields {
    let read = read_lifecycle_for_root(root, start);
    if matches!(read, LifecycleRead::Invalid { .. }) {
        return LifecycleFields {
            lifecycle: None,
            lifecycle_error: Some(to_lifecycle_error(&read, root)),
        };
    }
    match read {
        LifecycleRead::Unconfigured => LifecycleFields::default(),
        LifecycleRead::Invalid { .. } => LifecycleFields {
            lifecycle: None,
            lifecycle_error: Some(to_lifecycle_error(&read, root)),
        },
        LifecycleRead::Ok { config, .. } => {
            let before = resolve_lifecycle_actions(&config, &format!("change.{operation}.before"));
            let completed =
                resolve_lifecycle_actions(&config, &format!("change.{operation}.completed"));
            if before.is_empty() && completed.is_empty() {
                return LifecycleFields::default();
            }
            LifecycleFields {
                lifecycle: Some(OperationLifecycle {
                    handling: describe_handling(operation, &before, &completed),
                    before,
                    completed,
                }),
                lifecycle_error: None,
            }
        }
    }
}

fn describe_handling(
    operation: &str,
    before: &[LifecycleActionItem],
    completed: &[LifecycleActionItem],
) -> String {
    let mut parts = Vec::new();
    if !before.is_empty() {
        parts.push(
            "Handle `before` actions once, before you change any files for this operation."
                .to_owned(),
        );
    }
    if !completed.is_empty() {
        parts.push(if operation == "create" {
            "Handle `completed` actions once after `openspec new change` succeeds, before writing any planning artifacts.".to_owned()
        } else {
            "Handle `completed` actions once, after the operation finishes.".to_owned()
        });
    }
    parts.push("Keep the listed order.".to_owned());
    let modes: BTreeSet<&str> = before
        .iter()
        .chain(completed)
        .map(|action| action.mode.as_str())
        .collect();
    if modes.contains("suggest") {
        parts.push("`suggest`: offer the action by its title and description, then stop and wait for the user's answer before doing anything else, including later actions and any file changes. Follow its instructions only if the user accepts.".to_owned());
    }
    if modes.contains("auto") {
        parts.push("`auto`: follow its instructions without asking first. Your normal tool permissions still apply.".to_owned());
    }
    parts.join(" ")
}

pub fn escape_envelope_tags(value: &str) -> String {
    static PATTERN: OnceLock<Regex> = OnceLock::new();
    let pattern = PATTERN.get_or_init(|| {
        Regex::new(
            r"(?i)<(/?)(artifact|dependencies|dependency|description|instruction|output|path|project_context|referenced_stores|rules|success_criteria|task|template|unlocks|warning)(\s[^<>]*)?>",
        )
        .expect("envelope regex")
    });
    pattern
        .replace_all(value, |caps: &regex::Captures| {
            format!(
                "&lt;{}{}{}&gt;",
                &caps[1],
                &caps[2],
                caps.get(3).map_or("", |value| value.as_str())
            )
        })
        .into_owned()
}

pub fn escape_envelope_attribute(value: &str) -> String {
    value
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

pub fn sanitize_inline(value: &str, max_length: usize) -> String {
    let mut out = String::with_capacity(value.len());
    let mut in_control = false;
    for ch in value.chars() {
        if is_control(ch) {
            if !in_control {
                out.push(' ');
                in_control = true;
            }
        } else {
            out.push(ch);
            in_control = false;
        }
    }
    let trimmed = out.trim();
    if max_length != usize::MAX && trimmed.chars().count() > max_length {
        let mut truncated: String = trimmed.chars().take(max_length).collect();
        truncated.push('…');
        truncated
    } else {
        trimmed.to_owned()
    }
}

fn is_control(ch: char) -> bool {
    matches!(
        ch as u32,
        0x00..=0x1f | 0x7f..=0x9f | 0x061c | 0x200e | 0x200f | 0x2028..=0x202e | 0x2066..=0x206f
    )
}

pub fn print_warnings(warnings: &[String]) {
    for warning in warnings {
        eprintln!("{warning}");
    }
}
