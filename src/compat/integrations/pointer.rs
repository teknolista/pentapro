//! Config-only `store:` pointer repos (I5-INIT-03).
//!
//! A repo whose `openspec/` carries only a config with a `store:` pointer has
//! externalized planning: `init` may install integrations there, but must not
//! create a second local planning root. A subdirectory of such a repo refuses,
//! and a malformed pointer refuses before mutation.

use std::path::{Path, PathBuf};

use saphyr::{LoadableYamlNode, YamlOwned};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Pointer {
    Missing,
    Value(String),
    Malformed(&'static str),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Classification {
    pub has_planning_shape: bool,
    pub pointer: Pointer,
    pub config_path: Option<PathBuf>,
}

pub fn classify(project_root: &Path) -> Classification {
    let openspec = project_root.join("openspec");
    let has_planning_shape = is_planning_directory(&openspec.join("specs"))
        || is_planning_directory(&openspec.join("changes"));
    let config_path = resolve_config_path(project_root);
    let pointer = match &config_path {
        Some(path) => read_pointer(path),
        None => Pointer::Missing,
    };
    Classification {
        has_planning_shape,
        pointer,
        config_path,
    }
}

fn is_planning_directory(path: &Path) -> bool {
    path.is_dir() && !path.join(".openspec-store").join("store.yaml").exists()
}

fn resolve_config_path(project_root: &Path) -> Option<PathBuf> {
    let yaml = project_root.join("openspec").join("config.yaml");
    if yaml.exists() {
        return Some(yaml);
    }
    let yml = project_root.join("openspec").join("config.yml");
    yml.exists().then_some(yml)
}

fn read_pointer(path: &Path) -> Pointer {
    let Some(text) = super::read_regular_text(path) else {
        return Pointer::Missing;
    };
    let documents = match YamlOwned::load_from_str(&text) {
        Ok(documents) => documents,
        Err(_) => match YamlOwned::load_from_str(&forgiving_without_lifecycle(&text)) {
            Ok(documents) => documents,
            Err(_) => return Pointer::Malformed("unparseable"),
        },
    };
    let Some(document) = documents.first() else {
        return Pointer::Missing;
    };
    let Some(mapping) = mapping_node(document) else {
        return Pointer::Missing;
    };
    for (key, value) in mapping.iter() {
        if scalar_str(key) != Some("store") {
            continue;
        }
        return match parse_store_declaration(value) {
            Ok(store) => Pointer::Value(store),
            Err(reason) => Pointer::Malformed(reason),
        };
    }
    Pointer::Missing
}

fn line_key_is_lifecycle(line: &str) -> bool {
    let trimmed = line.trim();
    let Some(colon) = trimmed.find(':') else {
        return false;
    };
    let key = trimmed[..colon].trim();
    if let Some(inner) = key
        .strip_prefix('"')
        .and_then(|value| value.strip_suffix('"'))
    {
        return inner == "lifecycle";
    }
    if let Some(inner) = key
        .strip_prefix('\'')
        .and_then(|value| value.strip_suffix('\''))
    {
        return inner.replace("''", "'") == "lifecycle";
    }
    key == "lifecycle"
}

fn trim_yaml_start(text: &str) -> &str {
    text.trim_start_matches(|ch: char| ch == '\u{feff}' || ch.is_whitespace())
}

fn first_significant_char(text: &str) -> Option<char> {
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

fn flow_key_is_lifecycle(text: &str) -> bool {
    let key = text.trim();
    if let Some(inner) = key
        .strip_prefix('"')
        .and_then(|value| value.strip_suffix('"'))
    {
        return inner == "lifecycle";
    }
    if let Some(inner) = key
        .strip_prefix('\'')
        .and_then(|value| value.strip_suffix('\''))
    {
        return inner.replace("''", "'") == "lifecycle";
    }
    key == "lifecycle"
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
    if flow_key_is_lifecycle(key) {
        ranges.push((start, end));
    }
}

fn flow_lifecycle_ranges(text: &str) -> Vec<(usize, usize)> {
    let mut ranges = Vec::new();
    let bytes = text.as_bytes();
    let mut entry_start = 0usize;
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
    ranges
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

fn forgiving_without_lifecycle(text: &str) -> String {
    if first_significant_char(text) == Some('{') {
        let mut out = text.to_owned();
        for (start, end) in flow_lifecycle_ranges(text).into_iter().rev() {
            out = remove_flow_entry(&out, start, end);
        }
        return out;
    }
    let lines: Vec<&str> = text.lines().collect();
    let base = lines
        .iter()
        .filter(|line| {
            let trimmed = line.trim_start();
            !trimmed.is_empty() && !trimmed.starts_with('#')
        })
        .map(|line| {
            line.chars()
                .take_while(|ch| *ch == ' ' || *ch == '\t')
                .count()
        })
        .min()
        .unwrap_or(0);
    let mut out = String::new();
    let mut skipping = false;
    for line in lines {
        let trimmed = line.trim_start();
        let indent = line
            .chars()
            .take_while(|ch| *ch == ' ' || *ch == '\t')
            .count();
        if skipping {
            if !trimmed.is_empty() && !trimmed.starts_with('#') && indent <= base {
                skipping = false;
            } else {
                continue;
            }
        }
        if indent == base && line_key_is_lifecycle(trimmed) {
            skipping = true;
            continue;
        }
        out.push_str(line);
        out.push('\n');
    }
    out
}

fn scalar_str(node: &YamlOwned) -> Option<&str> {
    match node {
        YamlOwned::Tagged(_, inner) => scalar_str(inner),
        _ => node.as_str(),
    }
}

fn mapping_node(node: &YamlOwned) -> Option<&saphyr::MappingOwned> {
    match node {
        YamlOwned::Tagged(_, inner) => mapping_node(inner),
        _ => node.as_mapping(),
    }
}

fn parse_store_declaration(value: &YamlOwned) -> Result<String, &'static str> {
    if let Some(text) = scalar_str(value) {
        return Ok(text.to_owned());
    }
    let Some(mapping) = mapping_node(value) else {
        return Err("non_string");
    };
    let mut id: Option<String> = None;
    let mut valid = true;
    for (key, value) in mapping.iter() {
        let Some(name) = scalar_str(key) else {
            valid = false;
            continue;
        };
        match name {
            "id" => match scalar_str(value) {
                Some(text) => id = Some(text.to_owned()),
                None => valid = false,
            },
            "checkout" => match scalar_str(value) {
                Some("shared" | "dedicated") => {}
                _ => valid = false,
            },
            _ => valid = false,
        }
    }
    match (valid, id) {
        (true, Some(id)) => Ok(id),
        _ => Err("invalid_map"),
    }
}

pub fn store_pointer_problem(reason: &'static str) -> &'static str {
    match reason {
        "unparseable" => "the config file could not be read as YAML",
        "invalid_map" => {
            "a store map needs an id, and may only add checkout set to 'shared' or 'dedicated'"
        }
        _ => "the store key must be a store id, or a map with id and checkout",
    }
}

/// The nearest ancestor (including the start) that holds an `openspec/`
/// directory, matching `findRepoPlanningRootSync`.
pub fn find_repo_planning_root(start: &Path) -> Option<PathBuf> {
    let mut current = if start.is_dir() {
        start.to_path_buf()
    } else {
        start.parent()?.to_path_buf()
    };
    current = normalize_path(&current);
    loop {
        if current.join("openspec").is_dir() {
            return Some(current);
        }
        match current.parent() {
            Some(parent) if parent != current => current = parent.to_path_buf(),
            _ => return None,
        }
    }
}

/// Lexical absolute normalization (does not require the path to exist).
pub fn normalize_path(path: &Path) -> PathBuf {
    if path.is_absolute() {
        path.to_path_buf()
    } else {
        std::env::current_dir()
            .map(|cwd| cwd.join(path))
            .unwrap_or_else(|_| path.to_path_buf())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    fn temp(name: &str) -> PathBuf {
        let root = std::env::temp_dir().join(format!("i5-pointer-{}-{name}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(root.join("openspec")).unwrap();
        root
    }

    #[test]
    fn pointer_values_and_malformed_forms() {
        let root = temp("value");
        fs::write(root.join("openspec/config.yaml"), "store: team-store\n").unwrap();
        assert_eq!(
            classify(&root).pointer,
            Pointer::Value("team-store".to_owned())
        );

        let root = temp("non-string");
        fs::write(root.join("openspec/config.yaml"), "store: 123\n").unwrap();
        assert_eq!(classify(&root).pointer, Pointer::Malformed("non_string"));

        let root = temp("unparseable");
        fs::write(root.join("openspec/config.yaml"), "store: [\n").unwrap();
        assert_eq!(classify(&root).pointer, Pointer::Malformed("unparseable"));

        let root = temp("missing");
        fs::write(root.join("openspec/config.yaml"), "schema: spec-driven\n").unwrap();
        assert_eq!(classify(&root).pointer, Pointer::Missing);
    }

    #[test]
    fn planning_shape_beats_a_pointer() {
        let root = temp("shape");
        fs::create_dir_all(root.join("openspec/specs")).unwrap();
        fs::write(root.join("openspec/config.yaml"), "store: team-store\n").unwrap();
        assert!(classify(&root).has_planning_shape);
    }

    #[test]
    fn nearest_ancestor_is_the_pointer_repo() {
        let root = temp("subdir");
        let sub = root.join("packages/app");
        fs::create_dir_all(&sub).unwrap();
        assert_eq!(find_repo_planning_root(&sub), Some(normalize_path(&root)));
    }
}
