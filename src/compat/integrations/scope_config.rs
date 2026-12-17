//! Project `skillsScope: project` persistence for `init` and `update` (I15-R3/R4).
//!
//! Existing ordinary configs keep unrelated bytes/comments/BOM/CRLF. Flow-style
//! mappings requiring a write are an explicit non-fatal Engine limit; parse or
//! permission failures stay non-fatal with pinned guidance.

use super::to_posix;
use saphyr::{LoadableYamlNode, MarkedYamlOwned, ScalarOwned, YamlDataOwned, YamlOwned};
use std::{
    fs::{self, OpenOptions},
    io::{self, Write},
    path::{Path, PathBuf},
    sync::atomic::{AtomicU64, Ordering},
};

pub const SAVED_SCOPE_MESSAGE_PREFIX: &str = "Saved \"skillsScope: project\". Commit ";
pub const SAVED_SCOPE_MESSAGE_SUFFIX: &str = " to share this choice with your team.";
pub const SKIPPED_POINTER_SCOPE_MESSAGE: &str = "Skipped saving the skills choice because this config points to an external store. Update may ask again.";

pub const REASON_VALID_MAPPING: &str = "The config must be a valid YAML mapping.";
pub const REASON_FLOW_MAPPING: &str =
    "The config uses YAML flow mapping syntax; rewrite it as a block mapping first.";
pub const REASON_ANCHOR_ALIAS: &str = "The skillsScope setting uses a YAML anchor or alias. Separate it from any linked settings first.";
pub const REASON_READ_ONLY: &str = "The config is not writable.";
pub const REASON_UNSAFE_PATH: &str = "The config path is not a safe regular file.";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScopeSaveFailure {
    pub config_relative: String,
    pub reason: String,
}

impl ScopeSaveFailure {
    pub fn guidance_lines(&self) -> [String; 2] {
        [
            format!(
                "Could not save the skills location in {}. {}",
                self.config_relative, self.reason
            ),
            "Update may ask again. To keep skills in this repo, set \"skillsScope: project\" by hand."
                .to_owned(),
        ]
    }
}

fn path_present(path: &Path) -> bool {
    fs::symlink_metadata(path).is_ok()
}

fn existing_config_path(project_root: &Path) -> Option<PathBuf> {
    let yaml_path = project_root.join("openspec/config.yaml");
    if path_present(&yaml_path) {
        return Some(yaml_path);
    }
    let yml_path = project_root.join("openspec/config.yml");
    if path_present(&yml_path) {
        return Some(yml_path);
    }
    None
}

/// Validate the shared config save path without following links. Existing
/// ancestors must be real directories inside the canonical project root, a
/// leaf must be a regular file, and an absent target must still resolve under
/// the project root. Init preflight keeps hard `unsafe_path` refusals; the
/// update interactive path turns this into non-fatal save guidance.
fn guard_scope_path(project_root: &Path, path: &Path) -> Result<(), &'static str> {
    let root_canonical = fs::canonicalize(project_root).map_err(|_| REASON_UNSAFE_PATH)?;
    let relative = path
        .strip_prefix(project_root)
        .map_err(|_| REASON_UNSAFE_PATH)?;
    let components: Vec<_> = relative.components().collect();
    if components.is_empty() {
        return Err(REASON_UNSAFE_PATH);
    }
    let mut current = project_root.to_path_buf();
    for (index, component) in components.iter().enumerate() {
        current.push(component.as_os_str());
        let is_last = index + 1 == components.len();
        match fs::symlink_metadata(&current) {
            Ok(metadata) => {
                if metadata.file_type().is_symlink() {
                    return Err(REASON_UNSAFE_PATH);
                }
                if is_last {
                    if !metadata.file_type().is_file() {
                        return Err(REASON_UNSAFE_PATH);
                    }
                } else if !metadata.file_type().is_dir() {
                    return Err(REASON_UNSAFE_PATH);
                }
            }
            Err(error) if error.kind() == io::ErrorKind::NotFound => break,
            Err(_) => return Err(REASON_UNSAFE_PATH),
        }
    }
    if let Some(parent) = path.parent() {
        let mut ancestor = parent;
        loop {
            match fs::canonicalize(ancestor) {
                Ok(canonical) if canonical.starts_with(&root_canonical) => break,
                Ok(_) => return Err(REASON_UNSAFE_PATH),
                Err(error) if error.kind() == io::ErrorKind::NotFound => {
                    ancestor = ancestor.parent().ok_or(REASON_UNSAFE_PATH)?;
                }
                Err(_) => return Err(REASON_UNSAFE_PATH),
            }
        }
    }
    if path_present(path) {
        let canonical = fs::canonicalize(path).map_err(|_| REASON_UNSAFE_PATH)?;
        if !canonical.starts_with(&root_canonical) {
            return Err(REASON_UNSAFE_PATH);
        }
    }
    Ok(())
}

fn relative_config_path(project_root: &Path, path: &Path) -> String {
    path.strip_prefix(project_root)
        .map(to_posix)
        .unwrap_or_else(|_| to_posix(path))
}

fn fail(project_root: &Path, path: &Path, reason: &str) -> ScopeSaveFailure {
    ScopeSaveFailure {
        config_relative: relative_config_path(project_root, path),
        reason: reason.to_owned(),
    }
}

fn parse_source(source: &str) -> &str {
    source.strip_prefix('\u{feff}').unwrap_or(source)
}

fn load_optional(source: &str) -> Result<Option<YamlOwned>, ()> {
    let mut docs = YamlOwned::load_from_str(source).map_err(|_| ())?;
    match docs.len() {
        0 => Ok(None),
        1 => Ok(Some(docs.remove(0))),
        _ => Err(()),
    }
}

fn mapping_node(node: &YamlOwned) -> Option<&saphyr::MappingOwned> {
    match node {
        YamlOwned::Tagged(_, inner) => mapping_node(inner),
        _ => node.as_mapping(),
    }
}

fn scalar_str(node: &YamlOwned) -> Option<&str> {
    match node {
        YamlOwned::Tagged(_, inner) => scalar_str(inner),
        _ => node.as_str(),
    }
}

fn get<'a>(mapping: &'a saphyr::MappingOwned, key: &str) -> Option<&'a YamlOwned> {
    mapping
        .iter()
        .find(|(key_node, _)| scalar_str(key_node) == Some(key))
        .map(|(_, value)| value)
}

fn strip_document_marker<'a>(text: &'a str, marker: &str) -> Option<&'a str> {
    let after = text.strip_prefix(marker)?;
    if after.is_empty() || after.starts_with(char::is_whitespace) {
        Some(after)
    } else {
        None
    }
}

fn trim_yaml_start(text: &str) -> &str {
    text.trim_start_matches(|ch: char| ch == '\u{feff}' || ch.is_whitespace())
}

fn first_significant(text: &str) -> Option<char> {
    let mut rest = trim_yaml_start(text);
    loop {
        if rest.starts_with('#') || rest.starts_with('%') {
            rest = rest
                .find('\n')
                .map(|index| &rest[index + 1..])
                .unwrap_or("");
            rest = trim_yaml_start(rest);
        } else if let Some(after) = strip_document_marker(rest, "---") {
            rest = trim_yaml_start(after);
        } else if let Some(after) = strip_document_marker(rest, "...") {
            rest = trim_yaml_start(after);
        } else {
            return rest.chars().next();
        }
    }
}

fn root_is_flow_mapping(source: &str) -> bool {
    first_significant(source) == Some('{')
}

fn setting_has_anchor_or_alias(setting: &str) -> bool {
    let mut chars = setting.chars().peekable();
    let mut quote: Option<char> = None;
    let mut escape = false;
    let mut token_start = true;
    while let Some(ch) = chars.next() {
        if let Some(active) = quote {
            if active == '"' {
                if escape {
                    escape = false;
                } else if ch == '\\' {
                    escape = true;
                } else if ch == '"' {
                    quote = None;
                    token_start = false;
                }
            } else if ch == '\'' {
                if chars.peek() == Some(&'\'') {
                    chars.next();
                } else {
                    quote = None;
                    token_start = false;
                }
            }
            continue;
        }
        if ch == '#' && token_start {
            for next in chars.by_ref() {
                if next == '\n' {
                    break;
                }
            }
            token_start = true;
            continue;
        }
        match ch {
            '"' | '\'' if token_start => quote = Some(ch),
            '&' | '*' if token_start => return true,
            ' ' | '\t' | '\r' | '\n' | ':' | ',' | '[' | '{' | '?' => token_start = true,
            _ => token_start = false,
        }
    }
    false
}

/// Whether the update target project's config already declares
/// `skillsScope: project` (including an alias resolving to `project`).
pub fn saved_project_scope(project_root: &Path) -> bool {
    let Some(path) = existing_config_path(project_root) else {
        return false;
    };
    if guard_scope_path(project_root, &path).is_err() {
        return false;
    }
    let Some(source) = super::read_regular_text(&path) else {
        return false;
    };
    let Ok(Some(document)) = load_optional(parse_source(&source)) else {
        return false;
    };
    let Some(mapping) = mapping_node(&document) else {
        return false;
    };
    get(mapping, "skillsScope").and_then(scalar_str) == Some("project")
}

pub fn message_for_saved_path(relative: &str) -> String {
    format!("{SAVED_SCOPE_MESSAGE_PREFIX}{relative}{SAVED_SCOPE_MESSAGE_SUFFIX}")
}

static TEMP_COUNTER: AtomicU64 = AtomicU64::new(0);

fn temp_path(path: &Path) -> PathBuf {
    let parent = path.parent().unwrap_or_else(|| Path::new("."));
    let name = path
        .file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_else(|| "config.yaml".to_owned());
    let serial = TEMP_COUNTER.fetch_add(1, Ordering::Relaxed);
    parent.join(format!(".{name}.{}.{serial}.tmp", std::process::id()))
}

fn write_atomic_existing(
    project_root: &Path,
    path: &Path,
    content: &str,
) -> Result<(), ScopeSaveFailure> {
    guard_scope_path(project_root, path).map_err(|reason| fail(project_root, path, reason))?;
    let metadata =
        fs::symlink_metadata(path).map_err(|error| fail(project_root, path, &error.to_string()))?;
    if !metadata.is_file() {
        return Err(fail(project_root, path, REASON_UNSAFE_PATH));
    }
    if metadata.permissions().readonly() {
        return Err(fail(project_root, path, REASON_READ_ONLY));
    }
    let root_canonical =
        fs::canonicalize(project_root).map_err(|_| fail(project_root, path, REASON_UNSAFE_PATH))?;
    let temp = temp_path(path);
    let mut options = OpenOptions::new();
    options.write(true).create_new(true);
    let mut file = options
        .open(&temp)
        .map_err(|error| fail(project_root, path, &error.to_string()))?;
    if !fs::canonicalize(&temp)
        .map(|resolved| resolved.starts_with(&root_canonical))
        .unwrap_or(false)
    {
        drop(file);
        let _ = fs::remove_file(&temp);
        return Err(fail(project_root, path, REASON_UNSAFE_PATH));
    }
    let write_result = (|| -> io::Result<()> {
        file.write_all(content.as_bytes())?;
        file.sync_all()?;
        Ok(())
    })();
    if let Err(error) = write_result {
        drop(file);
        let _ = fs::remove_file(&temp);
        return Err(fail(project_root, path, &error.to_string()));
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::{MetadataExt, PermissionsExt};
        let mode = metadata.mode() & 0o777;
        let _ = file.set_permissions(fs::Permissions::from_mode(mode));
        let gid = metadata.gid();
        unsafe extern "C" {
            fn fchown(fd: i32, owner: u32, group: u32) -> i32;
        }
        use std::os::unix::io::AsRawFd;
        unsafe {
            let _ = fchown(file.as_raw_fd(), u32::MAX, gid);
        }
    }
    #[cfg(not(unix))]
    {
        let _ = file.set_permissions(metadata.permissions());
    }
    drop(file);
    fs::rename(&temp, path).map_err(|error| {
        let _ = fs::remove_file(&temp);
        fail(project_root, path, &error.to_string())
    })
}

fn write_atomic_new(
    project_root: &Path,
    path: &Path,
    content: &str,
) -> Result<(), ScopeSaveFailure> {
    guard_scope_path(project_root, path).map_err(|reason| fail(project_root, path, reason))?;
    if let Some(parent) = path.parent()
        && !parent.exists()
    {
        fs::create_dir_all(parent).map_err(|error| fail(project_root, path, &error.to_string()))?;
    }
    let root_canonical =
        fs::canonicalize(project_root).map_err(|_| fail(project_root, path, REASON_UNSAFE_PATH))?;
    let temp = temp_path(path);
    let mut options = OpenOptions::new();
    options.write(true).create_new(true);
    let mut file = options
        .open(&temp)
        .map_err(|error| fail(project_root, path, &error.to_string()))?;
    if !fs::canonicalize(&temp)
        .map(|resolved| resolved.starts_with(&root_canonical))
        .unwrap_or(false)
    {
        drop(file);
        let _ = fs::remove_file(&temp);
        return Err(fail(project_root, path, REASON_UNSAFE_PATH));
    }
    let write_result = (|| -> io::Result<()> {
        file.write_all(content.as_bytes())?;
        file.sync_all()?;
        Ok(())
    })();
    if let Err(error) = write_result {
        drop(file);
        let _ = fs::remove_file(&temp);
        return Err(fail(project_root, path, &error.to_string()));
    }
    drop(file);
    fs::rename(&temp, path).map_err(|error| {
        let _ = fs::remove_file(&temp);
        fail(project_root, path, &error.to_string())
    })
}

fn append_newline_layout(source: &str, key_line: &str) -> String {
    let newline = if source.contains("\r\n") {
        "\r\n"
    } else {
        "\n"
    };
    let mut edited = source.to_owned();
    if !edited.ends_with('\n') {
        edited.push_str(newline);
    }
    edited.push_str(key_line);
    edited
}

fn comment_only_save(source: &str) -> String {
    let newline = if source.contains("\r\n") {
        "\r\n"
    } else {
        "\n"
    };
    let key_line = format!("skillsScope: project{newline}");
    let body = source
        .strip_suffix("\r\n")
        .or_else(|| source.strip_suffix('\n'))
        .unwrap_or(source);
    let last_line_blank = body
        .rsplit('\n')
        .next()
        .is_some_and(|line| line.trim_matches('\r').trim().is_empty());
    if last_line_blank {
        let needs_newline = !source.ends_with('\n');
        if needs_newline {
            format!("{}{}{key_line}", source, newline)
        } else {
            format!("{source}{key_line}")
        }
    } else {
        let mut edited = source.to_owned();
        if !edited.ends_with('\n') {
            edited.push_str(newline);
        }
        edited.push_str(newline);
        edited.push_str(&key_line);
        edited
    }
}

// ── Marked top-level setting spans (byte-preserving edit) ────────────────────

#[derive(Debug, Clone, Copy)]
struct Span {
    start: usize,
    end: usize,
}

fn marked_mapping(
    node: &MarkedYamlOwned,
) -> Option<&saphyr::AnnotatedMappingOwned<MarkedYamlOwned>> {
    match &node.data {
        YamlDataOwned::Mapping(mapping) => Some(mapping),
        YamlDataOwned::Tagged(_, inner) => marked_mapping(inner),
        _ => None,
    }
}

fn marked_scalar_string(node: &MarkedYamlOwned) -> Option<String> {
    match &node.data {
        YamlDataOwned::Tagged(_, inner) => marked_scalar_string(inner),
        YamlDataOwned::Value(ScalarOwned::String(text)) => Some(text.clone()),
        YamlDataOwned::Representation(text, _, _) => Some(text.clone()),
        _ => None,
    }
}

fn marked_is_collection(node: &MarkedYamlOwned) -> bool {
    match &node.data {
        YamlDataOwned::Mapping(_) | YamlDataOwned::Sequence(_) => true,
        YamlDataOwned::Tagged(_, inner) => marked_is_collection(inner),
        _ => false,
    }
}

fn char_byte_offsets(source: &str) -> Vec<usize> {
    let mut offsets: Vec<usize> = source.char_indices().map(|(index, _)| index).collect();
    offsets.push(source.len());
    offsets
}

fn byte_at(offsets: &[usize], char_index: usize) -> usize {
    offsets
        .get(char_index)
        .copied()
        .unwrap_or_else(|| offsets.last().copied().unwrap_or(0))
}

fn line_end_including_newline(source: &str, byte_index: usize) -> usize {
    let start = byte_index.min(source.len());
    match source[start..].find('\n') {
        Some(offset) => start + offset + 1,
        None => source.len(),
    }
}

fn node_is_flow_end(source: &str, end: usize) -> bool {
    source
        .as_bytes()
        .get(end)
        .is_some_and(|byte| matches!(byte, b']' | b'}'))
}

fn marked_content_end_byte(node: &MarkedYamlOwned, source: &str, offsets: &[usize]) -> usize {
    match &node.data {
        YamlDataOwned::Mapping(mapping) => {
            let end = byte_at(offsets, node.span.end.index());
            if node_is_flow_end(source, end) {
                return line_end_including_newline(source, end);
            }
            let mut max = byte_at(offsets, node.span.start.index());
            for (key, value) in mapping.iter() {
                max = max.max(marked_content_end_byte(key, source, offsets));
                max = max.max(marked_content_end_byte(value, source, offsets));
            }
            max
        }
        YamlDataOwned::Sequence(sequence) => {
            let end = byte_at(offsets, node.span.end.index());
            if node_is_flow_end(source, end) {
                return line_end_including_newline(source, end);
            }
            let mut max = byte_at(offsets, node.span.start.index());
            for item in sequence {
                max = max.max(marked_content_end_byte(item, source, offsets));
            }
            max
        }
        YamlDataOwned::Tagged(_, inner) => marked_content_end_byte(inner, source, offsets),
        _ => {
            let start = byte_at(offsets, node.span.start.index());
            let end = byte_at(offsets, node.span.end.index());
            if end > start && source.as_bytes().get(end.wrapping_sub(1)) == Some(&b'\n') {
                end
            } else {
                line_end_including_newline(source, end)
            }
        }
    }
}

fn top_level_spans(source: &str) -> Result<Vec<(String, Span)>, ()> {
    let docs = MarkedYamlOwned::load_from_str(source).map_err(|_| ())?;
    if docs.is_empty() {
        return Ok(Vec::new());
    }
    if docs.len() != 1 {
        return Err(());
    }
    let Some(mapping) = marked_mapping(&docs[0]) else {
        return Ok(Vec::new());
    };
    let offsets = char_byte_offsets(source);
    let mut result = Vec::new();
    for (key_node, value_node) in mapping.iter() {
        let Some(name) = marked_scalar_string(key_node) else {
            return Err(());
        };
        let raw_key_start = byte_at(&offsets, key_node.span.start.index());
        let key_line_start = source[..raw_key_start]
            .rfind('\n')
            .map(|index| index + 1)
            .unwrap_or(0);
        let prefix = &source[key_line_start..raw_key_start];
        let prefix_without_bom = if key_line_start == 0 && source.starts_with('\u{feff}') {
            prefix.strip_prefix('\u{feff}').unwrap_or(prefix)
        } else {
            prefix
        };
        if !prefix_without_bom.chars().all(|ch| ch == ' ' || ch == '\t') {
            return Err(());
        }
        let mut span_start = key_line_start;
        if key_line_start == 0 && source.starts_with('\u{feff}') {
            span_start = '\u{feff}'.len_utf8();
        }
        let value_start = byte_at(&offsets, value_node.span.start.index());
        let value_end = byte_at(&offsets, value_node.span.end.index());
        let ends_with_newline = value_end > value_start
            && source.as_bytes().get(value_end.wrapping_sub(1)) == Some(&b'\n');
        let span_end = if marked_is_collection(value_node) {
            marked_content_end_byte(value_node, source, &offsets)
        } else if ends_with_newline {
            value_end
        } else if value_end <= value_start {
            line_end_including_newline(source, value_end.max(span_start))
        } else {
            line_end_including_newline(source, value_end)
        };
        result.push((
            name,
            Span {
                start: span_start,
                end: span_end.max(span_start),
            },
        ));
    }
    Ok(result)
}

fn find_colon(line: &str) -> Option<usize> {
    let bytes = line.as_bytes();
    let mut quote: Option<u8> = None;
    let mut escape = false;
    let mut brackets = 0i32;
    let mut index = 0usize;
    while index < bytes.len() {
        let byte = bytes[index];
        if let Some(active) = quote {
            if escape {
                escape = false;
            } else if byte == b'\\' && active == b'"' {
                escape = true;
            } else if byte == active {
                quote = None;
            }
            index += 1;
            continue;
        }
        match byte {
            b'"' | b'\'' => quote = Some(byte),
            b'[' | b'{' => brackets += 1,
            b']' | b'}' => brackets -= 1,
            b':' if brackets == 0 => {
                let next = bytes.get(index + 1).copied();
                if next.is_none()
                    || next.is_some_and(|b| {
                        b.is_ascii_whitespace() || matches!(b, b'#' | b'\r' | b'\n')
                    })
                {
                    return Some(index);
                }
            }
            b'#' if index == 0 || bytes[index - 1].is_ascii_whitespace() => break,
            _ => {}
        }
        index += 1;
    }
    None
}

fn replace_scope_setting(source: &str, span: Span) -> Result<String, ()> {
    let setting = &source[span.start..span.end];
    let first_line_end = setting
        .find('\n')
        .map(|index| index + 1)
        .unwrap_or(setting.len());
    let first_line = &setting[..first_line_end];
    let line_ending = if first_line.ends_with("\r\n") {
        "\r\n"
    } else if first_line.ends_with('\n') {
        "\n"
    } else {
        ""
    };
    let body = first_line.trim_end_matches(['\r', '\n']);
    let colon = find_colon(body).ok_or(())?;
    let key_part = &body[..=colon];
    let after = &body[colon + 1..];
    let mut quote: Option<char> = None;
    let mut escape = false;
    let mut comment_start = None;
    let mut previous_whitespace = true;
    for (index, ch) in after.char_indices() {
        if let Some(active) = quote {
            if active == '"' {
                if escape {
                    escape = false;
                } else if ch == '\\' {
                    escape = true;
                } else if ch == '"' {
                    quote = None;
                    previous_whitespace = false;
                }
            } else if ch == '\'' {
                quote = None;
                previous_whitespace = false;
            }
            continue;
        }
        match ch {
            '"' | '\'' => {
                quote = Some(ch);
                previous_whitespace = false;
            }
            '#' if previous_whitespace => {
                comment_start = Some(index);
                break;
            }
            ch if ch.is_whitespace() => previous_whitespace = true,
            _ => previous_whitespace = false,
        }
    }
    let suffix = comment_start
        .map(|index| format!(" {}", &after[index..]))
        .unwrap_or_default();
    let new_line = format!("{key_part} project{suffix}{line_ending}");
    let mut result = String::with_capacity(source.len());
    result.push_str(&source[..span.start]);
    result.push_str(&new_line);
    result.push_str(&source[span.end..]);
    Ok(result)
}

/// Persist `skillsScope: project` in the existing config (or create config.yaml
/// with schema+scope when absent). Returns the relative POSIX config path when
/// a write occurred, or `None` when the config already declares project.
pub fn remember_project_skills(project_root: &Path) -> Result<Option<String>, ScopeSaveFailure> {
    let Some(path) = existing_config_path(project_root) else {
        let path = project_root.join("openspec/config.yaml");
        let relative = relative_config_path(project_root, &path);
        let content = "schema: spec-driven\nskillsScope: project\n";
        write_atomic_new(project_root, &path, content)
            .map_err(|error| fail(project_root, &path, &error.reason))?;
        return Ok(Some(relative));
    };
    let relative = relative_config_path(project_root, &path);
    guard_scope_path(project_root, &path).map_err(|reason| fail(project_root, &path, reason))?;
    let source = super::read_regular_text(&path)
        .ok_or_else(|| fail(project_root, &path, REASON_VALID_MAPPING))?;
    let parsed = load_optional(parse_source(&source));
    let document = match parsed {
        Ok(Some(document)) => document,
        Ok(None) => {
            let trimmed = parse_source(&source);
            let has_comment = trimmed
                .lines()
                .any(|line| line.trim_start().starts_with('#'));
            let edited = if has_comment {
                comment_only_save(&source)
            } else {
                "skillsScope: project\n".to_owned()
            };
            write_atomic_existing(project_root, &path, &edited)
                .map_err(|error| fail(project_root, &path, &error.reason))?;
            return Ok(Some(relative));
        }
        Err(()) => return Err(fail(project_root, &path, REASON_VALID_MAPPING)),
    };
    let Some(mapping) = mapping_node(&document) else {
        return Err(fail(project_root, &path, REASON_VALID_MAPPING));
    };
    if get(mapping, "skillsScope").and_then(scalar_str) == Some("project") {
        return Ok(None);
    }
    if root_is_flow_mapping(&source) {
        return Err(fail(project_root, &path, REASON_FLOW_MAPPING));
    }
    let spans =
        top_level_spans(&source).map_err(|_| fail(project_root, &path, REASON_VALID_MAPPING))?;
    let edited = if let Some((_, span)) = spans.iter().find(|(key, _)| key == "skillsScope") {
        let setting = &source[span.start..span.end];
        if setting_has_anchor_or_alias(setting) {
            return Err(fail(project_root, &path, REASON_ANCHOR_ALIAS));
        }
        replace_scope_setting(&source, *span)
            .map_err(|_| fail(project_root, &path, REASON_VALID_MAPPING))?
    } else {
        let newline = if source.contains("\r\n") {
            "\r\n"
        } else {
            "\n"
        };
        append_newline_layout(&source, &format!("skillsScope: project{newline}"))
    };
    write_atomic_existing(project_root, &path, &edited)
        .map_err(|error| fail(project_root, &path, &error.reason))?;
    Ok(Some(relative))
}

// ── Clearing `skillsScope: project` on a move to global scope (I17) ─────────

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ForgetScopeFailure {
    pub config_relative: String,
    pub reason: String,
}

fn fail_forget(project_root: &Path, path: &Path, reason: &str) -> ForgetScopeFailure {
    ForgetScopeFailure {
        config_relative: relative_config_path(project_root, path),
        reason: reason.to_owned(),
    }
}

impl ForgetScopeFailure {
    pub fn guidance_lines(&self) -> [String; 2] {
        [
            format!(
                "Could not clear skillsScope in {}. {}",
                self.config_relative, self.reason
            ),
            "Project skills were kept. Check file permissions and locks, then retry the switch."
                .to_owned(),
        ]
    }
}

/// Remove the top-level `skillsScope` setting while preserving every other
/// byte (BOM, comments, CRLF, mode and gid). Existing configs that cannot be
/// edited safely fail closed with the pinned reasons.
pub fn forget_project_skills(project_root: &Path) -> Result<bool, ForgetScopeFailure> {
    let Some(path) = existing_config_path(project_root) else {
        return Ok(false);
    };
    if let Err(reason) = guard_scope_path(project_root, &path) {
        return Err(fail_forget(project_root, &path, reason));
    }
    let metadata = match fs::symlink_metadata(&path) {
        Ok(metadata) => metadata,
        Err(error) => return Err(fail_forget(project_root, &path, &error.to_string())),
    };
    if metadata.file_type().is_symlink() || !metadata.file_type().is_file() {
        return Err(fail_forget(project_root, &path, REASON_UNSAFE_PATH));
    }
    let source = match fs::read_to_string(&path) {
        Ok(source) => source,
        Err(error) => return Err(fail_forget(project_root, &path, &error.to_string())),
    };
    let parsed = load_optional(parse_source(&source));
    let document = match parsed {
        Ok(Some(document)) => document,
        Ok(None) | Err(()) => {
            return Err(fail_forget(project_root, &path, REASON_VALID_MAPPING));
        }
    };
    let Some(mapping) = mapping_node(&document) else {
        return Err(fail_forget(project_root, &path, REASON_VALID_MAPPING));
    };
    if get(mapping, "skillsScope").is_none() {
        return Ok(false);
    }
    if root_is_flow_mapping(&source) {
        return Err(fail_forget(project_root, &path, REASON_FLOW_MAPPING));
    }
    let spans = top_level_spans(&source)
        .map_err(|_| fail_forget(project_root, &path, REASON_VALID_MAPPING))?;
    let Some((_, span)) = spans.iter().find(|(key, _)| key == "skillsScope") else {
        return Err(fail_forget(project_root, &path, REASON_VALID_MAPPING));
    };
    let setting = &source[span.start..span.end];
    if setting_has_anchor_or_alias(setting) {
        return Err(fail_forget(project_root, &path, REASON_ANCHOR_ALIAS));
    }
    if metadata.permissions().readonly() {
        return Err(fail_forget(project_root, &path, REASON_READ_ONLY));
    }
    let mut edited = String::with_capacity(source.len());
    edited.push_str(&source[..span.start]);
    edited.push_str(&source[span.end..]);
    write_atomic_existing(project_root, &path, &edited)
        .map_err(|failure| fail_forget(project_root, &path, &failure.reason))?;
    Ok(true)
}
