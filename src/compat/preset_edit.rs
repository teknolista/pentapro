//! Byte-preserving top-level YAML edits for `preset add` and `preset extract`.
//!
//! The strict editor touches only the named top-level settings and keeps all
//! unrelated bytes, comments and line endings. Flow mappings, anchors/aliases
//! where targeted, duplicate keys and parse errors fail closed.

use crate::compat::{presets::PresetError, yaml};
use saphyr::{LoadableYamlNode, MarkedYamlOwned, ScalarOwned, YamlDataOwned};
use std::path::Path;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Span {
    pub start: usize,
    pub end: usize,
}

fn cannot_edit(path: &Path) -> PresetError {
    PresetError::new(
        "preset_edit_failed",
        None,
        format!("Couldn't edit {} automatically.", path.display()),
        Some("Edit it by hand.".to_owned()),
    )
}

fn read_error(path: &Path, reason: &str) -> PresetError {
    let first = reason.lines().next().unwrap_or(reason);
    PresetError::new(
        "preset_edit_failed",
        None,
        format!("Couldn't read {}: {first}", path.display()),
        Some(format!("Fix the YAML in {}.", path.display())),
    )
}

fn trim_yaml_start(text: &str) -> &str {
    text.trim_start_matches(|ch: char| ch == '\u{feff}' || ch.is_whitespace())
}

fn strip_document_marker<'a>(text: &'a str, marker: &str) -> Option<&'a str> {
    let after = text.strip_prefix(marker)?;
    if after.is_empty() || after.starts_with(char::is_whitespace) {
        Some(after)
    } else {
        None
    }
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
    fn check(node: &MarkedYamlOwned, source: &str, offsets: &[usize]) -> bool {
        match &node.data {
            YamlDataOwned::Mapping(_) => {
                let start = byte_at(offsets, node.span.start.index());
                let end = byte_at(offsets, node.span.end.index());
                source.as_bytes().get(start) == Some(&b'{')
                    || source.as_bytes().get(end) == Some(&b'}')
            }
            YamlDataOwned::Tagged(_, inner) => check(inner, source, offsets),
            _ => false,
        }
    }
    let Ok(docs) = MarkedYamlOwned::load_from_str(source) else {
        return false;
    };
    let Some(document) = docs.first() else {
        return false;
    };
    let offsets = char_byte_offsets(source);
    check(document, source, &offsets)
}

fn validate_editable(file_path: &Path, source: &str) -> Result<(), PresetError> {
    match yaml::load_optional_document(source) {
        Ok(None) => Ok(()),
        Ok(Some(document)) => {
            let root = document.root();
            if yaml::mapping_node(root).is_none() {
                return Err(cannot_edit(file_path));
            }
            if first_significant(source) == Some('{') || root_is_flow_mapping(source) {
                return Err(cannot_edit(file_path));
            }
            Ok(())
        }
        Err(error) => Err(read_error(file_path, error.detail())),
    }
}

fn validate_edited(file_path: &Path, source: &str) -> Result<(), PresetError> {
    match yaml::load_optional_document(source) {
        Ok(None) => Ok(()),
        Ok(Some(document)) => {
            if yaml::mapping_node(document.root()).is_none() {
                return Err(cannot_edit(file_path));
            }
            if first_significant(source) == Some('{') || root_is_flow_mapping(source) {
                return Err(cannot_edit(file_path));
            }
            Ok(())
        }
        Err(_) => Err(cannot_edit(file_path)),
    }
}

fn verify_semantics(
    file_path: &Path,
    source: &str,
    edited: &str,
    changes: &[(&str, Option<String>)],
) -> Result<(), PresetError> {
    validate_edited(file_path, edited)?;
    let original = yaml::load_optional_document(source).map_err(|_| cannot_edit(file_path))?;
    let updated = yaml::load_optional_document(edited).map_err(|_| cannot_edit(file_path))?;
    let original_mapping = original
        .as_ref()
        .and_then(|document| yaml::mapping_node(document.root()));
    let updated_mapping = updated
        .as_ref()
        .and_then(|document| yaml::mapping_node(document.root()));
    let key_of = |key: &saphyr::YamlOwned| -> Result<String, PresetError> {
        yaml::scalar_str(key)
            .map(str::to_owned)
            .ok_or_else(|| cannot_edit(file_path))
    };
    let mut original_keys = Vec::new();
    if let Some(mapping) = original_mapping {
        for (key, value) in mapping.iter() {
            original_keys.push((key_of(key)?, value));
        }
    }
    let mut updated_keys = Vec::new();
    if let Some(mapping) = updated_mapping {
        for (key, value) in mapping.iter() {
            updated_keys.push((key_of(key)?, value));
        }
    }
    let change_keys: Vec<&str> = changes.iter().map(|(key, _)| *key).collect();
    for (key, change) in changes {
        let edited_value = updated_keys
            .iter()
            .find(|(name, _)| name == key)
            .map(|(_, value)| *value);
        match change {
            None => {
                if edited_value.is_some() {
                    return Err(cannot_edit(file_path));
                }
            }
            Some(text) => {
                let replacement =
                    yaml::load_optional_document(text).map_err(|_| cannot_edit(file_path))?;
                let Some(replacement_mapping) = replacement
                    .as_ref()
                    .and_then(|document| yaml::mapping_node(document.root()))
                else {
                    return Err(cannot_edit(file_path));
                };
                let Some(expected) = yaml::get(replacement_mapping, key) else {
                    return Err(cannot_edit(file_path));
                };
                if edited_value != Some(expected) {
                    return Err(cannot_edit(file_path));
                }
            }
        }
    }
    for (key, original_value) in &original_keys {
        if change_keys.contains(&key.as_str()) {
            continue;
        }
        let Some((_, edited_value)) = updated_keys.iter().find(|(name, _)| name == key) else {
            return Err(cannot_edit(file_path));
        };
        if edited_value != original_value {
            return Err(cannot_edit(file_path));
        }
    }
    for (key, _) in &updated_keys {
        if !original_keys.iter().any(|(name, _)| name == key)
            && !change_keys.contains(&key.as_str())
        {
            return Err(cannot_edit(file_path));
        }
    }
    Ok(())
}

fn indent_width(line: &str) -> usize {
    line.chars()
        .take_while(|ch| *ch == ' ' || *ch == '\t')
        .count()
}

fn is_blank_or_comment(trimmed: &str) -> bool {
    trimmed.is_empty() || trimmed.starts_with('#')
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

fn mapping_key_indent(line: &str, colon: usize) -> usize {
    let prefix = &line[..colon];
    let mut indent = 0usize;
    let mut seen_dash = false;
    for ch in prefix.chars() {
        if ch == ' ' || ch == '\t' {
            indent += 1;
        } else if !seen_dash && ch == '-' {
            seen_dash = true;
            indent += 1;
        } else {
            break;
        }
    }
    indent
}

fn yaml_key_name(line: &str) -> Option<String> {
    let line = line.trim_end_matches(['\r', '\n']);
    let mut trimmed = trim_yaml_start(line);
    if let Some(rest) = trimmed.strip_prefix("- ") {
        trimmed = rest.trim_start();
    }
    if trimmed.is_empty() || trimmed.starts_with('#') {
        return None;
    }
    let colon = find_colon(trimmed)?;
    let raw_key = trimmed[..colon].trim();
    if raw_key.is_empty() {
        return None;
    }
    let snippet = format!("{raw_key}: null\n");
    let document = yaml::load_optional_document(&snippet).ok().flatten()?;
    let mapping = yaml::mapping_node(document.root())?;
    let (key, _) = mapping.iter().next()?;
    yaml::scalar_str(key).map(str::to_owned)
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

/// Byte offset just after the last actual content line under a parsed node.
///
/// Collection spans from the parser can include trailing comment/blank lines;
/// leaf scalar spans can end before the line's newline/inline comment. Block
/// scalar content lines (including lines starting with `#`) are leaf content
/// and are never trimmed as comments.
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

/// Top-level setting spans in file order, derived from parsed YAML node spans.
///
/// Explicit/decorated top-level keys, non-string keys and unsupported shapes
/// fail closed so callers never derive a partial edit plan from a span mismatch.
pub fn top_level_spans(source: &str) -> Result<Vec<(String, Span)>, String> {
    let docs = MarkedYamlOwned::load_from_str(source)
        .map_err(|error| format!("malformed YAML: {error}"))?;
    if docs.is_empty() {
        return Ok(Vec::new());
    }
    if docs.len() != 1 {
        return Err(format!(
            "expected at most one YAML document, found {}",
            docs.len()
        ));
    }
    let Some(mapping) = marked_mapping(&docs[0]) else {
        return Ok(Vec::new());
    };
    let offsets = char_byte_offsets(source);
    let mut result = Vec::new();
    for (key_node, value_node) in mapping.iter() {
        let Some(name) = marked_scalar_string(key_node) else {
            return Err("unsupported top-level YAML key".to_owned());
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
            return Err("explicit or decorated top-level YAML keys aren't supported".to_owned());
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
        let span_end = span_end.max(span_start);
        result.push((
            name,
            Span {
                start: span_start,
                end: span_end,
            },
        ));
    }
    Ok(result)
}

fn full_line_at(source: &str, position: usize) -> Option<(&str, usize)> {
    let rest = source.get(position..)?;
    let index = rest.find('\n')?;
    Some((&rest[..=index], position + index + 1))
}

fn line_without_ending(line: &str) -> &str {
    let line = line.strip_suffix('\n').unwrap_or(line);
    line.strip_suffix('\r').unwrap_or(line)
}

fn marker_line_end(source: &str, position: usize) -> Option<usize> {
    let rest = source.get(position..)?;
    let after = rest.strip_prefix("---")?;
    if after.chars().next().is_some_and(|ch| !ch.is_whitespace()) {
        return None;
    }
    Some(match rest.find('\n') {
        Some(index) => position + index + 1,
        None => source.len(),
    })
}

fn strip_leading_blank_lines(text: &str) -> &str {
    let mut rest = text;
    while let Some(index) = rest.find('\n') {
        let content = line_without_ending(&rest[..=index]);
        if content.chars().all(|ch| ch == ' ' || ch == '\t') {
            rest = &rest[index + 1..];
        } else {
            break;
        }
    }
    rest
}

fn file_start_len(source: &str) -> usize {
    let base = if source.starts_with('\u{feff}') { 3 } else { 0 };
    let mut cursor = base;
    let mut header_end = None;
    loop {
        let Some((line, next)) = full_line_at(source, cursor) else {
            if let Some(next) = marker_line_end(source, cursor) {
                header_end = Some(next);
            }
            break;
        };
        let content = line_without_ending(line);
        if content.starts_with('%')
            || content.trim_start_matches([' ', '\t']).starts_with('#')
            || content.chars().all(|ch| ch == ' ' || ch == '\t')
        {
            cursor = next;
            continue;
        }
        if let Some(next) = marker_line_end(source, cursor) {
            header_end = Some(next);
        }
        break;
    }
    let post_start = header_end.unwrap_or(base);
    let mut comment_cursor = post_start;
    let mut comments = 0usize;
    while let Some((line, next)) = full_line_at(source, comment_cursor) {
        let content = line_without_ending(line);
        if content.trim_start_matches([' ', '\t']).starts_with('#') {
            comments += 1;
            comment_cursor = next;
        } else {
            break;
        }
    }
    let mut blank_cursor = comment_cursor;
    let mut blanks = 0usize;
    while let Some((line, next)) = full_line_at(source, blank_cursor) {
        let content = line_without_ending(line);
        if content.chars().all(|ch| ch == ' ' || ch == '\t') {
            blanks += 1;
            blank_cursor = next;
        } else {
            break;
        }
    }
    if comments > 0 && blanks > 0 {
        blank_cursor
    } else {
        post_start
    }
}

/// Replaces, adds or removes top-level settings. Each change carries the full
/// replacement top-level setting text (including its key); `None` removes it.
/// New settings are inserted at the top of the file in the given order.
pub fn change_settings(
    file_path: &Path,
    source: &str,
    changes: &[(&str, Option<String>)],
) -> Result<String, PresetError> {
    validate_editable(file_path, source)?;
    let newline = if source.contains("\r\n") {
        "\r\n"
    } else {
        "\n"
    };
    let spans = top_level_spans(source).map_err(|_| cannot_edit(file_path))?;
    let mut edits: Vec<(Span, String)> = Vec::new();
    let mut added: Vec<String> = Vec::new();
    for (key, change) in changes {
        let replacement = match change {
            None => String::new(),
            Some(text) => {
                let trimmed = text.trim_end();
                let with_newline = format!("{trimmed}\n");
                with_newline.replace("\r\n", "\n").replace('\n', newline)
            }
        };
        if let Some((_, span)) = spans.iter().find(|(name, _)| name == key) {
            edits.push((*span, replacement));
        } else if !replacement.is_empty() {
            added.push(replacement);
        }
    }
    let mut edited = source.to_owned();
    edits.sort_by_key(|(span, _)| std::cmp::Reverse(span.start));
    for (span, text) in edits {
        let before = edited[..span.start].to_owned();
        let mut after = edited[span.end..].to_owned();
        if text.is_empty() {
            let becomes_blank = before.ends_with("\n\n")
                || before.ends_with("\r\n\r\n")
                || before.ends_with("\r\n\n")
                || before.ends_with("\n\r\n");
            if becomes_blank {
                let trimmed_len = after
                    .char_indices()
                    .find_map(|(index, ch)| {
                        if ch == ' ' || ch == '\t' || ch == '\r' || ch == '\n' {
                            None
                        } else {
                            Some(index)
                        }
                    })
                    .unwrap_or(after.len());
                let prefix = &after[..trimmed_len];
                if prefix.contains('\n') {
                    after = after[trimmed_len..].to_owned();
                }
            }
        }
        edited = format!("{before}{text}{after}");
    }
    if !added.is_empty() {
        let start = file_start_len(source).min(edited.len());
        let before = edited[..start].to_owned();
        let after_raw = &edited[start..];
        let after_trimmed = strip_leading_blank_lines(after_raw);
        let mut parts = added;
        if !after_trimmed.is_empty() {
            parts.push(after_trimmed.to_owned());
        }
        edited = format!("{before}{}", parts.join(newline));
    }
    verify_semantics(file_path, source, &edited, changes)?;
    Ok(edited)
}

fn scan_annotation_tokens(text: &str) -> bool {
    let mut chars = text.chars().peekable();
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
            '&' | '*' | '!' if token_start => return true,
            ' ' | '\t' | '\r' | '\n' | ':' | ',' | '[' | '{' | '?' => token_start = true,
            _ => token_start = false,
        }
    }
    false
}

fn inline_comment_start(line: &str) -> Option<usize> {
    let mut quote: Option<char> = None;
    let mut escape = false;
    let mut prev_whitespace = true;
    for (index, ch) in line.char_indices() {
        if let Some(active) = quote {
            if active == '"' {
                if escape {
                    escape = false;
                } else if ch == '\\' {
                    escape = true;
                } else if ch == '"' {
                    quote = None;
                    prev_whitespace = false;
                }
            } else if ch == '\'' {
                quote = None;
                prev_whitespace = false;
            }
            continue;
        }
        match ch {
            '"' | '\'' => {
                quote = Some(ch);
                prev_whitespace = false;
            }
            '#' if prev_whitespace => return Some(index),
            ch if ch.is_whitespace() => prev_whitespace = true,
            _ => prev_whitespace = false,
        }
    }
    None
}

fn setting_has_yaml_annotations(setting: &str) -> bool {
    let first_line = setting.split_inclusive('\n').next().unwrap_or(setting);
    let first_body = first_line.trim_end_matches(['\r', '\n']);
    let block_scalar = find_colon(first_body).is_some_and(|colon| {
        let value = first_body[colon + 1..].trim_start();
        value.starts_with('|') || value.starts_with('>')
    });
    if block_scalar {
        scan_annotation_tokens(first_line)
    } else {
        scan_annotation_tokens(setting)
    }
}

/// Replaces top-level `old_key: old_value` with `new_key: new_value`, keeping
/// indentation, trailing comments and every other line intact.
pub fn replace_setting_scalar(
    file_path: &Path,
    source: &str,
    old_key: &str,
    new_key: &str,
    new_value: &str,
) -> Result<String, PresetError> {
    validate_editable(file_path, source)?;
    let spans = top_level_spans(source).map_err(|_| cannot_edit(file_path))?;
    let Some((_, span)) = spans.iter().find(|(key, _)| key == old_key) else {
        return Err(cannot_edit(file_path));
    };
    let setting = &source[span.start..span.end];
    if setting_has_yaml_annotations(setting) {
        return Err(cannot_edit(file_path));
    }
    let line_end = setting
        .find('\n')
        .map(|index| index + 1)
        .unwrap_or(setting.len());
    let first_line = &setting[..line_end];
    let Some(colon) = find_colon(first_line) else {
        return Err(cannot_edit(file_path));
    };
    let line_ending = if first_line.ends_with("\r\n") {
        "\r\n"
    } else if first_line.ends_with('\n') {
        "\n"
    } else {
        ""
    };
    let body = first_line.trim_end_matches(['\r', '\n']);
    let key_start = indent_width(first_line);
    let after_colon = &body[colon + 1..];
    let value_leading_len = after_colon
        .char_indices()
        .take_while(|(_, ch)| *ch == ' ' || *ch == '\t')
        .count();
    let value_start = colon + 1 + value_leading_len;
    let value_text = &body[value_start..];
    let mut quote: Option<char> = None;
    let mut escape = false;
    let mut value_end = body.len();
    for (rel, ch) in value_text.char_indices() {
        if let Some(active) = quote {
            if escape {
                escape = false;
            } else if ch == '\\' && active == '"' {
                escape = true;
            } else if ch == active {
                quote = None;
            }
            continue;
        }
        match ch {
            '"' | '\'' => quote = Some(ch),
            '#' if rel == 0
                || value_text[..rel]
                    .chars()
                    .next_back()
                    .is_some_and(char::is_whitespace) =>
            {
                value_end = value_start + rel;
                break;
            }
            _ => {}
        }
    }
    while value_end > value_start && body.as_bytes()[value_end - 1].is_ascii_whitespace() {
        value_end -= 1;
    }
    let quoted = yaml::quote_scalar(new_value);
    let replacement = format!("{new_key}: {quoted}");
    let raw_suffix = &body[value_end..];
    let suffix = if raw_suffix.is_empty() || raw_suffix.starts_with([' ', '\t']) {
        raw_suffix.to_owned()
    } else {
        format!(" {raw_suffix}")
    };
    let new_line = format!(
        "{prefix}{replacement}{suffix}{line_ending}",
        prefix = &first_line[..key_start],
    );
    let multi_line = span.end > span.start + line_end;
    let value_trimmed = value_text.trim_start();
    let block_scalar = value_trimmed.starts_with('|') || value_trimmed.starts_with('>');
    let value_is_empty = value_text.trim().is_empty() || value_trimmed.starts_with('#');
    let mut preserved_comments = String::new();
    if multi_line && value_is_empty && !block_scalar {
        let fallback_ending = if line_ending.is_empty() {
            "\n"
        } else {
            line_ending
        };
        for line in setting[line_end..].split_inclusive('\n') {
            let content = line.trim_end_matches(['\r', '\n']);
            if content.trim_start().starts_with('#') {
                preserved_comments.push_str(line);
                if !line.ends_with('\n') {
                    preserved_comments.push_str(fallback_ending);
                }
            } else if let Some(comment_start) = inline_comment_start(content) {
                let indent_len = content
                    .char_indices()
                    .take_while(|(_, ch)| *ch == ' ' || *ch == '\t')
                    .map(|(index, ch)| index + ch.len_utf8())
                    .last()
                    .unwrap_or(0);
                let ending = if line.ends_with("\r\n") {
                    "\r\n"
                } else if line.ends_with('\n') {
                    "\n"
                } else {
                    fallback_ending
                };
                preserved_comments.push_str(&format!(
                    "{}{}{ending}",
                    &content[..indent_len],
                    &content[comment_start..]
                ));
            }
        }
    }
    let mut result = String::with_capacity(source.len());
    result.push_str(&source[..span.start]);
    result.push_str(&preserved_comments);
    result.push_str(&new_line);
    if !multi_line {
        result.push_str(&setting[line_end..]);
    }
    result.push_str(&source[span.end..]);
    verify_renamed_scalar(file_path, source, &result, old_key, new_key, new_value)?;
    Ok(result)
}

fn verify_renamed_scalar(
    file_path: &Path,
    source: &str,
    edited: &str,
    old_key: &str,
    new_key: &str,
    new_value: &str,
) -> Result<(), PresetError> {
    validate_edited(file_path, edited)?;
    let original = yaml::load_optional_document(source).map_err(|_| cannot_edit(file_path))?;
    let updated = yaml::load_optional_document(edited).map_err(|_| cannot_edit(file_path))?;
    let original_mapping = original
        .as_ref()
        .and_then(|document| yaml::mapping_node(document.root()))
        .ok_or_else(|| cannot_edit(file_path))?;
    let updated_mapping = updated
        .as_ref()
        .and_then(|document| yaml::mapping_node(document.root()))
        .ok_or_else(|| cannot_edit(file_path))?;
    if yaml::get(updated_mapping, old_key).is_some() {
        return Err(cannot_edit(file_path));
    }
    if yaml::get(updated_mapping, new_key).and_then(yaml::scalar_str) != Some(new_value) {
        return Err(cannot_edit(file_path));
    }
    if old_key != new_key && yaml::get(original_mapping, new_key).is_some() {
        return Err(cannot_edit(file_path));
    }
    let mut old_seen = 0usize;
    for (key, original_value) in original_mapping.iter() {
        let Some(name) = yaml::scalar_str(key) else {
            return Err(cannot_edit(file_path));
        };
        if name == old_key {
            old_seen += 1;
            continue;
        }
        let Some(updated_value) = yaml::get(updated_mapping, name) else {
            return Err(cannot_edit(file_path));
        };
        if updated_value != original_value {
            return Err(cannot_edit(file_path));
        }
    }
    if old_seen != 1 {
        return Err(cannot_edit(file_path));
    }
    for (key, _) in updated_mapping.iter() {
        let Some(name) = yaml::scalar_str(key) else {
            return Err(cannot_edit(file_path));
        };
        if name == new_key {
            continue;
        }
        if name == old_key || yaml::get(original_mapping, name).is_none() {
            return Err(cannot_edit(file_path));
        }
    }
    Ok(())
}

/// Find a top-level block sequence item in the `presets:` setting and return
/// the line index range of each item, plus the span of the setting itself.
struct PresetsBlock<'a> {
    lines: Vec<&'a str>,
    newline: &'static str,
}

fn empty_flow_list(value: &str) -> bool {
    value.starts_with('[') && value.ends_with(']') && value[1..value.len() - 1].trim().is_empty()
}

fn empty_presets_value(value: &str) -> bool {
    value.eq_ignore_ascii_case("null")
        || value == "!!null"
        || value == "~"
        || value == "!<tag:yaml.org,2002:null>"
        || empty_flow_list(value)
}

fn next_line_null_placeholder(lines: &[&str]) -> Option<(usize, Option<String>)> {
    let key_indent = indent_width(lines.first()?);
    let mut found = None;
    for (index, line) in lines.iter().enumerate().skip(1) {
        let trimmed = trim_yaml_start(line).trim_end_matches(['\r', '\n']);
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        if indent_width(line) <= key_indent {
            return None;
        }
        let (value, comment) = match trimmed.find(" #") {
            Some(hash) => {
                let comment = trimmed[hash + 1..]
                    .trim_end_matches(['\r', '\n'])
                    .to_owned();
                (trimmed[..hash].trim(), Some(comment))
            }
            None => (trimmed.trim(), None),
        };
        if !matches!(
            value,
            "!!null" | "null" | "Null" | "NULL" | "~" | "!<tag:yaml.org,2002:null>"
        ) {
            return None;
        }
        if found.is_some() {
            return None;
        }
        found = Some((index, comment));
    }
    found
}

fn reset_presets_header(lines: &mut [String], first: &str, newline: &str) -> Option<String> {
    let colon = find_colon(first).unwrap_or(0);
    let ending = if first.ends_with("\r\n") {
        "\r\n"
    } else if first.ends_with('\n') {
        "\n"
    } else {
        newline
    };
    let after = &first[colon + 1..];
    let comment = after
        .find('#')
        .map(|index| after[index..].trim_end_matches(['\r', '\n']).to_owned());
    lines[0] = format!("{}{ending}", &first[..colon + 1]);
    comment
}

fn presets_block<'a>(
    source: &'a str,
    file_path: &Path,
) -> Result<Option<PresetsBlock<'a>>, PresetError> {
    let Some((_, span)) = top_level_spans(source)
        .map_err(|_| cannot_edit(file_path))?
        .into_iter()
        .find(|(key, _)| key == "presets")
    else {
        return Ok(None);
    };
    let text = &source[span.start..span.end];
    let first_line = text.lines().next().unwrap_or("");
    let colon = find_colon(first_line).ok_or_else(|| cannot_edit(file_path))?;
    let after = first_line[colon + 1..].trim();
    let after_value = after.split('#').next().unwrap_or("").trim();
    if !after_value.is_empty() && !empty_presets_value(after_value) && !after_value.starts_with('-')
    {
        // Alias (`*links`) or a flow sequence/mapping.
        return Err(cannot_edit(file_path));
    }
    if (after_value.starts_with('[') && !empty_flow_list(after_value))
        || after_value.starts_with('{')
        || after_value.starts_with('*')
    {
        return Err(cannot_edit(file_path));
    }
    let mut lines = Vec::new();
    for line in text.split_inclusive('\n') {
        lines.push(line);
    }
    if lines.is_empty() {
        lines.push(text);
    }
    Ok(Some(PresetsBlock {
        lines,
        newline: if source.contains("\r\n") {
            "\r\n"
        } else {
            "\n"
        },
    }))
}

fn block_item_ranges(block: &PresetsBlock<'_>) -> Vec<(usize, usize)> {
    let key_indent = indent_width(block.lines[0]);
    let item_indent = block
        .lines
        .iter()
        .skip(1)
        .filter(|line| {
            let trimmed = trim_yaml_start(line).trim_end();
            trimmed.starts_with('-') && indent_width(line) >= key_indent
        })
        .map(|line| indent_width(line))
        .min();
    let Some(item_indent) = item_indent else {
        return Vec::new();
    };
    let mut starts = Vec::new();
    for (index, line) in block.lines.iter().enumerate().skip(1) {
        let trimmed = trim_yaml_start(line).trim_end();
        if indent_width(line) == item_indent && (trimmed == "-" || trimmed.starts_with("- ")) {
            starts.push(index);
        }
    }
    let mut ranges = Vec::new();
    for (position, start) in starts.iter().enumerate() {
        let end = starts
            .get(position + 1)
            .copied()
            .unwrap_or(block.lines.len());
        ranges.push((*start, end));
    }
    ranges
}

fn append_to_use(
    block: &PresetsBlock<'_>,
    entry_range: (usize, usize),
    names: &[String],
    file_path: &Path,
) -> Result<Vec<String>, PresetError> {
    let (start, end) = entry_range;
    let entry_indent = indent_width(block.lines[start]);
    let mut use_line = None;
    for (index, line) in block.lines.iter().enumerate().take(end).skip(start) {
        if yaml_key_name(line).as_deref() == Some("use") {
            use_line = Some(index);
            break;
        }
    }
    let mut lines: Vec<String> = block.lines.iter().map(|line| (*line).to_owned()).collect();
    let Some(use_index) = use_line else {
        // Add a use line to the entry.
        let indent = " ".repeat(entry_indent + 2);
        let insert_at = end;
        let item_names: Vec<String> = names.to_vec();
        lines.insert(
            insert_at,
            format!(
                "{indent}use: [{}]{newline}",
                item_names.join(", "),
                newline = block.newline
            ),
        );
        return Ok(lines);
    };
    let line = lines[use_index].clone();
    let colon = find_colon(&line).ok_or_else(|| cannot_edit(file_path))?;
    let after_colon = &line[colon + 1..];
    let value_trimmed = after_colon.trim_start();
    // Comment after a scalar/alias is not a sequence value.
    if value_trimmed.starts_with('*') {
        return Err(cannot_edit(file_path));
    }
    if value_trimmed.starts_with('[') {
        let open = colon + 1 + after_colon.find('[').unwrap_or(0);
        let Some(close_rel) = line[open..].find(']') else {
            return Err(cannot_edit(file_path));
        };
        let close = open + close_rel;
        let inside = line[open + 1..close].trim();
        let suffix = line[close + 1..].trim_end_matches(['\r', '\n']);
        let ending = if line.ends_with("\r\n") {
            "\r\n"
        } else if line.ends_with('\n') {
            "\n"
        } else {
            ""
        };
        let addition = if inside.is_empty() {
            names.join(", ")
        } else {
            format!("{inside}, {}", names.join(", "))
        };
        lines[use_index] = format!("{}[{addition}]{suffix}{ending}", &line[..open]);
        return Ok(lines);
    }
    if value_trimmed.starts_with('{') {
        return Err(cannot_edit(file_path));
    }
    let value_after_comment = value_trimmed.split('#').next().unwrap_or("").trim();
    if !value_after_comment.is_empty() {
        // A scalar use value is not an editable list.
        return Err(cannot_edit(file_path));
    }
    // Block sequence items below `use:`.
    let use_indent = mapping_key_indent(&line, colon);
    let mut insert_at = use_index + 1;
    let mut child_indent = use_indent + 2;
    let mut index = use_index + 1;
    while index < end {
        let trimmed = trim_yaml_start(&lines[index]);
        if trimmed.trim_end().is_empty() {
            index += 1;
            continue;
        }
        let indent = indent_width(&lines[index]);
        let starts_dash = trimmed.starts_with('-');
        if indent < use_indent || (indent == use_indent && !starts_dash) {
            break;
        }
        if starts_dash {
            child_indent = indent;
        }
        insert_at = index + 1;
        index += 1;
    }
    let prefix = " ".repeat(child_indent);
    for (position, name) in names.iter().enumerate() {
        lines.insert(
            insert_at + position,
            format!("{prefix}- {name}{}", block.newline),
        );
    }
    Ok(lines)
}

fn build_presets_text(block_lines: &[String]) -> String {
    let mut text: String = block_lines.concat();
    if !text.ends_with('\n') {
        text.push('\n');
    }
    text
}

#[derive(Debug, Clone, Copy)]
pub enum PresetAddTarget<'a> {
    Folder { path: &'a str },
    Repo { repo: &'a str, sha: &'a str },
}

pub struct PresetAddEdit<'a> {
    pub target: PresetAddTarget<'a>,
    pub names: &'a [String],
    pub existing_index: Option<usize>,
    /// Original entry index and the names removed from it (local replacement).
    pub replacing: &'a [(usize, Vec<String>)],
    pub default_name: Option<&'a str>,
}

fn item_ranges_owned(lines: &[String]) -> Vec<(usize, usize)> {
    let key_indent = indent_width(lines.first().map(String::as_str).unwrap_or(""));
    let item_indent = lines
        .iter()
        .skip(1)
        .filter(|line| {
            let trimmed = trim_yaml_start(line).trim_end();
            trimmed.starts_with('-') && indent_width(line) >= key_indent
        })
        .map(|line| indent_width(line))
        .min();
    let Some(item_indent) = item_indent else {
        return Vec::new();
    };
    let mut starts = Vec::new();
    for (index, line) in lines.iter().enumerate().skip(1) {
        let trimmed = trim_yaml_start(line).trim_end();
        if indent_width(line) == item_indent && (trimmed == "-" || trimmed.starts_with("- ")) {
            starts.push(index);
        }
    }
    let mut ranges = Vec::new();
    for (position, start) in starts.iter().enumerate() {
        let end = starts.get(position + 1).copied().unwrap_or(lines.len());
        ranges.push((*start, end));
    }
    ranges
}

fn split_flow_tokens(inside: &str) -> Vec<String> {
    let mut tokens = Vec::new();
    let mut current = String::new();
    let mut quote: Option<char> = None;
    let mut escape = false;
    for ch in inside.chars() {
        if let Some(active) = quote {
            current.push(ch);
            if escape {
                escape = false;
            } else if ch == '\\' && active == '"' {
                escape = true;
            } else if ch == active {
                quote = None;
            }
            continue;
        }
        match ch {
            '"' | '\'' => {
                quote = Some(ch);
                current.push(ch);
            }
            ',' => {
                if !current.trim().is_empty() {
                    tokens.push(current.trim().to_owned());
                }
                current.clear();
            }
            _ => current.push(ch),
        }
    }
    if !current.trim().is_empty() {
        tokens.push(current.trim().to_owned());
    }
    tokens
}

fn scalar_token_value(token: &str) -> String {
    let trimmed = token.trim();
    if let Ok(Some(document)) = yaml::load_optional_document(&format!("v: {trimmed}\n"))
        && let Some(mapping) = yaml::mapping_node(document.root())
        && let Some((_, value)) = mapping.iter().next()
        && let Some(text) = yaml::scalar_str(value)
    {
        return text.to_owned();
    }
    trimmed
        .trim_matches(|ch| ch == '\'' || ch == '"')
        .to_owned()
}

fn find_use_line(lines: &[String], range: (usize, usize)) -> Option<usize> {
    (range.0..range.1).find(|index| yaml_key_name(&lines[*index]).as_deref() == Some("use"))
}

fn line_ending(line: &str) -> &'static str {
    if line.ends_with("\r\n") {
        "\r\n"
    } else if line.ends_with('\n') {
        "\n"
    } else {
        ""
    }
}

/// Removes and/or appends names in an entry's `use` list. Returns true when
/// the list has no remaining items.
fn edit_use_names(
    lines: &mut Vec<String>,
    range: (usize, usize),
    remove: &[String],
    append: &[String],
    newline: &str,
    file_path: &Path,
) -> Result<bool, PresetError> {
    let Some(use_index) = find_use_line(lines, range) else {
        if remove.is_empty() {
            let entry_indent = indent_width(&lines[range.0]);
            let indent = " ".repeat(entry_indent + 2);
            lines.insert(
                range.1,
                format!("{indent}use: [{}]{newline}", append.join(", ")),
            );
            return Ok(append.is_empty());
        }
        return Ok(false);
    };
    let line = lines[use_index].clone();
    let colon = find_colon(&line).ok_or_else(|| cannot_edit(file_path))?;
    let after_colon = &line[colon + 1..];
    let value_trimmed = after_colon.trim_start();
    if value_trimmed.starts_with('*') {
        return Err(cannot_edit(file_path));
    }
    if value_trimmed.starts_with('[') {
        let open = colon + 1 + after_colon.find('[').unwrap_or(0);
        let Some(close_rel) = line[open..].find(']') else {
            return Err(cannot_edit(file_path));
        };
        let close = open + close_rel;
        let inside = &line[open + 1..close];
        let mut tokens = split_flow_tokens(inside);
        if !remove.is_empty() {
            tokens.retain(|token| !remove.iter().any(|name| scalar_token_value(token) == *name));
        }
        for name in append {
            if !tokens
                .iter()
                .any(|token| scalar_token_value(token) == *name)
            {
                tokens.push(name.clone());
            }
        }
        let suffix = &line[close + 1..];
        lines[use_index] = format!("{}[{}]{suffix}", &line[..open], tokens.join(", "));
        return Ok(tokens.is_empty());
    }
    if value_trimmed.starts_with('{') {
        return Err(cannot_edit(file_path));
    }
    let value_after_comment = value_trimmed.split('#').next().unwrap_or("").trim();
    if !value_after_comment.is_empty() {
        return Err(cannot_edit(file_path));
    }
    let use_indent = mapping_key_indent(&line, colon);
    let mut child_lines: Vec<usize> = Vec::new();
    let mut child_indent = use_indent + 2;
    let mut index = use_index + 1;
    let mut insert_at = use_index + 1;
    while index < range.1 {
        let trimmed = trim_yaml_start(&lines[index]);
        if trimmed.trim_end().is_empty()
            || trimmed.starts_with('#') && indent_width(&lines[index]) <= use_indent
        {
            index += 1;
            continue;
        }
        let indent = indent_width(&lines[index]);
        let starts_dash = trimmed.starts_with('-');
        if indent < use_indent || (indent == use_indent && !starts_dash) {
            break;
        }
        if starts_dash {
            child_indent = indent;
            child_lines.push(index);
        }
        insert_at = index + 1;
        index += 1;
    }
    let mut removed_count = 0usize;
    if !remove.is_empty() {
        let mut to_remove = Vec::new();
        for index in child_lines.iter().copied() {
            let trimmed = trim_yaml_start(&lines[index]);
            let rest = trimmed
                .strip_prefix("- ")
                .or_else(|| trimmed.strip_prefix('-'))
                .unwrap_or("");
            let token = rest.split('#').next().unwrap_or("").trim();
            if remove.iter().any(|name| scalar_token_value(token) == *name) {
                to_remove.push(index);
            }
        }
        removed_count = to_remove.len();
        for index in to_remove.into_iter().rev() {
            lines.remove(index);
            if index < insert_at {
                insert_at -= 1;
            }
        }
    }
    let prefix = " ".repeat(child_indent);
    for (position, name) in append.iter().enumerate() {
        lines.insert(insert_at + position, format!("{prefix}- {name}{newline}"));
    }
    let remaining = child_lines.len().saturating_sub(removed_count) + append.len();
    Ok(remaining == 0)
}

fn new_presets_setting(newline: &str, target: PresetAddTarget<'_>, names: &[String]) -> String {
    match target {
        PresetAddTarget::Folder { path } => format!(
            "presets:{newline}  - path: {path}{newline}    use: [{use_}]{newline}",
            path = yaml::quote_scalar(path),
            use_ = names.join(", "),
        ),
        PresetAddTarget::Repo { repo, sha } => format!(
            "presets:{newline}  - repo: {repo}{newline}    sha: {sha}{newline}    use: [{use_}]{newline}",
            repo = yaml::quote_scalar(repo),
            sha = yaml::quote_scalar(sha),
            use_ = names.join(", "),
        ),
    }
}

fn new_entry_lines(
    indent: usize,
    newline: &str,
    target: PresetAddTarget<'_>,
    names: &[String],
) -> Vec<String> {
    let pad = " ".repeat(indent);
    let pad2 = " ".repeat(indent + 2);
    match target {
        PresetAddTarget::Folder { path } => vec![
            format!("{pad}- path: {}{newline}", yaml::quote_scalar(path)),
            format!("{pad2}use: [{}]{newline}", names.join(", ")),
        ],
        PresetAddTarget::Repo { repo, sha } => vec![
            format!("{pad}- repo: {}{newline}", yaml::quote_scalar(repo)),
            format!("{pad2}sha: {}{newline}", yaml::quote_scalar(sha)),
            format!("{pad2}use: [{}]{newline}", names.join(", ")),
        ],
    }
}

fn move_use_name_first(
    lines: &mut Vec<String>,
    range: (usize, usize),
    name: &str,
    newline: &str,
    file_path: &Path,
) -> Result<(), PresetError> {
    let Some(use_index) = find_use_line(lines, range) else {
        return Err(cannot_edit(file_path));
    };
    let line = lines[use_index].clone();
    let colon = find_colon(&line).ok_or_else(|| cannot_edit(file_path))?;
    let after_colon = &line[colon + 1..];
    let value_trimmed = after_colon.trim_start();
    if value_trimmed.starts_with('[') {
        let open = colon + 1 + after_colon.find('[').unwrap_or(0);
        let Some(close_rel) = line[open..].find(']') else {
            return Err(cannot_edit(file_path));
        };
        let close = open + close_rel;
        let mut tokens = split_flow_tokens(&line[open + 1..close]);
        if let Some(position) = tokens
            .iter()
            .position(|token| scalar_token_value(token) == name)
        {
            let token = tokens.remove(position);
            tokens.insert(0, token);
        }
        let suffix = &line[close + 1..];
        lines[use_index] = format!("{}[{}]{suffix}", &line[..open], tokens.join(", "));
        return Ok(());
    }
    let use_indent = mapping_key_indent(&line, colon);
    let mut child_lines = Vec::new();
    let mut index = use_index + 1;
    while index < range.1 {
        let trimmed = trim_yaml_start(&lines[index]);
        if trimmed.trim_end().is_empty() || trimmed.starts_with('#') {
            index += 1;
            continue;
        }
        let indent = indent_width(&lines[index]);
        let starts_dash = trimmed.starts_with('-');
        if indent < use_indent || (indent == use_indent && !starts_dash) {
            break;
        }
        if starts_dash {
            child_lines.push(index);
        }
        index += 1;
    }
    let found = child_lines.iter().copied().find(|index| {
        let trimmed = trim_yaml_start(&lines[*index]);
        let rest = trimmed
            .strip_prefix("- ")
            .or_else(|| trimmed.strip_prefix('-'))
            .unwrap_or("");
        scalar_token_value(rest.split('#').next().unwrap_or("").trim()) == name
    });
    if let Some(position_index) = found {
        let moved = lines.remove(position_index);
        let target = child_lines[0];
        lines.insert(target, moved);
        // Re-number is unnecessary; the line count is unchanged.
        let _ = newline;
    }
    Ok(())
}

/// Adds a link (or extends an existing same-source link) in the `presets`
/// top-level setting, preserving comments and unrelated bytes.
pub fn edit_add_presets(
    config_path: &Path,
    source: &str,
    edit: &PresetAddEdit<'_>,
) -> Result<String, PresetError> {
    validate_editable(config_path, source)?;
    let newline = if source.contains("\r\n") {
        "\r\n"
    } else {
        "\n"
    };
    let mut names = edit.names.to_vec();
    let default_replaced = edit.default_name.is_some_and(|default_name| {
        edit.replacing
            .iter()
            .any(|(_, removed)| removed.iter().any(|name| name == default_name))
    });
    if default_replaced
        && let Some(default_name) = edit.default_name
        && let Some(position) = names.iter().position(|name| name == default_name)
    {
        let value = names.remove(position);
        names.insert(0, value);
    }
    let Some(block) = presets_block(source, config_path)? else {
        let new_setting = new_presets_setting(newline, edit.target, &names);
        return change_settings(config_path, source, &[("presets", Some(new_setting))]);
    };
    if edit.replacing.is_empty() {
        // Existing behavior for ordinary add/extend without local replacement.
        let ranges = block_item_ranges(&block);
        let lines: Vec<String>;
        if let Some(index) = edit.existing_index
            && let Some(range) = ranges.get(index)
        {
            lines = append_to_use(&block, *range, &names, config_path)?;
        } else {
            let first = block.lines[0];
            let colon = find_colon(first).unwrap_or(0);
            let after = first[colon + 1..].trim();
            let value = after.split('#').next().unwrap_or("").trim();
            let next_line_placeholder = if value.is_empty() && ranges.is_empty() {
                next_line_null_placeholder(&block.lines)
            } else {
                None
            };
            let mut lines: Vec<String> =
                block.lines.iter().map(|line| (*line).to_owned()).collect();
            let header_comment = if empty_presets_value(value) || value.is_empty() {
                reset_presets_header(&mut lines, first, newline)
            } else {
                None
            };
            let placeholder_comment = next_line_placeholder
                .as_ref()
                .and_then(|(_, comment)| comment.clone());
            if let Some((index, _)) = next_line_placeholder
                && index < lines.len()
            {
                lines.remove(index);
            }
            let key_indent = indent_width(block.lines[0]);
            let item_indent = ranges
                .first()
                .map(|(start, _)| indent_width(block.lines[*start]))
                .unwrap_or(key_indent + 2);
            let insert_at = ranges.last().map(|(_, end)| *end).unwrap_or_else(|| {
                let mut at = 1;
                while at < lines.len() && is_blank_or_comment(trim_yaml_start(&lines[at])) {
                    at += 1;
                }
                at
            });
            let mut entry_lines = new_entry_lines(item_indent, newline, edit.target, &names);
            if let Some(ref comment) = header_comment {
                entry_lines.push(format!("{}{comment}{newline}", " ".repeat(item_indent)));
            }
            if let Some(comment) = placeholder_comment
                && header_comment.as_deref() != Some(comment.as_str())
            {
                entry_lines.push(format!("{}{comment}{newline}", " ".repeat(item_indent)));
            }
            let entry = entry_lines.concat();
            let mut position = insert_at;
            while position > 1
                && is_blank_or_comment(trim_yaml_start(&lines[position - 1]))
                && indent_width(&lines[position - 1]) <= key_indent
            {
                position -= 1;
            }
            let before: String = lines[..position].concat();
            let after: String = lines[position..].concat();
            let combined = format!("{before}{entry}{after}");
            return change_settings(config_path, source, &[("presets", Some(combined))]);
        }
        let text = build_presets_text(&lines);
        return change_settings(config_path, source, &[("presets", Some(text))]);
    }

    // Local replacement path: remove replaced names, possibly extend an
    // existing link, insert/remove entries and transfer preceding comments.
    let mut lines: Vec<String> = block.lines.iter().map(|line| (*line).to_owned()).collect();
    let mut emptied: Vec<usize> = Vec::new();
    for (index, remove) in edit.replacing {
        let ranges = item_ranges_owned(&lines);
        let Some(range) = ranges.get(*index).copied() else {
            return Err(cannot_edit(config_path));
        };
        let empty = edit_use_names(&mut lines, range, remove, &[], block.newline, config_path)?;
        if empty {
            emptied.push(*index);
        }
    }
    if let Some(index) = edit.existing_index {
        let ranges = item_ranges_owned(&lines);
        let Some(range) = ranges.get(index).copied() else {
            return Err(cannot_edit(config_path));
        };
        let _ = edit_use_names(&mut lines, range, &[], &names, block.newline, config_path)?;
    }
    let ranges = item_ranges_owned(&lines);
    if ranges.is_empty() {
        return Err(cannot_edit(config_path));
    }
    let item_indent = indent_width(&lines[ranges[0].0]);
    let first_replaced = edit.replacing.first().map(|(index, _)| *index);

    // Pull contiguous comment lines immediately before each item into its
    // commentBefore bucket, excluding the presets key line itself.
    let first_start = ranges[0].0;
    let mut item_ranges = ranges.clone();
    let mut comments_before: Vec<Vec<String>> = vec![Vec::new(); item_ranges.len()];
    let mut consumed = vec![false; lines.len()];
    for (position, range) in item_ranges.iter().enumerate() {
        let mut start = range.0;
        while start > 1 {
            let previous = start - 1;
            if lines[previous].trim_start().starts_with('#')
                && indent_width(&lines[previous]) <= item_indent
            {
                start = previous;
            } else {
                break;
            }
        }
        if start < range.0 {
            comments_before[position] = lines[start..range.0].to_vec();
            for entry in consumed.iter_mut().take(range.0).skip(start) {
                *entry = true;
            }
        }
    }
    if first_start > lines.len() {
        return Err(cannot_edit(config_path));
    }
    let header: Vec<String> = lines[..first_start]
        .iter()
        .enumerate()
        .filter(|(index, _)| !consumed[*index])
        .map(|(_, line)| line.clone())
        .collect();
    let mut items: Vec<(usize, Vec<String>, Vec<String>)> = Vec::new();
    for (position, range) in item_ranges.drain(..).enumerate() {
        let body: Vec<String> = lines[range.0..range.1]
            .iter()
            .enumerate()
            .filter(|(offset, _)| !consumed[range.0 + offset])
            .map(|(_, line)| line.clone())
            .collect();
        items.push((position, body, comments_before[position].clone()));
    }

    let new_item = if edit.existing_index.is_none() {
        Some(new_entry_lines(item_indent, newline, edit.target, &names))
    } else {
        None
    };
    let target_orig = edit.existing_index.or(if edit.existing_index.is_none() {
        first_replaced
    } else {
        None
    });
    let new_target = edit.existing_index.is_none();
    let mut target_comment: Option<Vec<String>> = target_orig.and_then(|index| {
        if new_target {
            Some(Vec::new())
        } else {
            items
                .iter()
                .find(|(position, _, _)| *position == index)
                .map(|(_, _, comments)| comments.clone())
        }
    });
    let mut removed_comments: Vec<(usize, Vec<String>)> = Vec::new();
    for index in &emptied {
        if let Some((_, _, comments)) = items.iter().find(|(position, _, _)| position == index) {
            removed_comments.push((*index, comments.clone()));
        }
    }
    for (_, comments) in removed_comments {
        if comments.is_empty() {
            continue;
        }
        if target_comment.as_ref().is_some_and(Vec::is_empty) {
            target_comment = Some(comments);
        }
    }

    let mut result_items: Vec<(Option<usize>, Vec<String>, Vec<String>)> = Vec::new();
    let mut inserted_new = false;
    for (original, body, comments) in items {
        let removed = emptied.contains(&original);
        if !removed {
            let comments = if Some(original) == target_orig && !new_target {
                target_comment.clone().unwrap_or(comments)
            } else {
                comments
            };
            result_items.push((Some(original), body, comments));
        }
        if !inserted_new && edit.existing_index.is_none() && Some(original) == first_replaced {
            let comments = target_comment.clone().unwrap_or_default();
            result_items.push((None, new_item.clone().unwrap_or_default(), comments));
            inserted_new = true;
        }
    }

    // Apply default reorder: target entry goes to the front and its preset
    // goes first in `use`.
    if default_replaced && let Some(default_name) = edit.default_name {
        let target_position = if new_target {
            result_items
                .iter()
                .position(|(original, _, _)| original.is_none())
        } else {
            result_items
                .iter()
                .position(|(original, _, _)| *original == target_orig)
        };
        if let Some(position) = target_position {
            let mut target = result_items.remove(position);
            let target_len = target.1.len();
            move_use_name_first(
                &mut target.1,
                (0, target_len),
                default_name,
                newline,
                config_path,
            )?;
            result_items.insert(0, target);
        }
    } else if new_target
        && let Some(position) = result_items
            .iter()
            .position(|(original, _, _)| original.is_none())
    {
        // Ensure default name ordering for a new entry already done in `names`.
        let _ = position;
    }

    let mut rebuilt = header;
    for (_, body, comments) in result_items {
        rebuilt.extend(comments);
        rebuilt.extend(body);
    }
    let text = build_presets_text(&rebuilt);
    change_settings(config_path, source, &[("presets", Some(text))])
}

fn replace_sha_scalar_line(line: &str, sha: &str, file_path: &Path) -> Result<String, PresetError> {
    let colon = find_colon(line).ok_or_else(|| cannot_edit(file_path))?;
    let ending = line_ending(line);
    let body = line.trim_end_matches(['\r', '\n']);
    let after_colon = &body[colon + 1..];
    let value_lead = after_colon
        .char_indices()
        .take_while(|(_, ch)| *ch == ' ' || *ch == '\t')
        .count();
    let value_start = colon + 1 + value_lead;
    let value_text = &body[value_start..];
    if setting_has_yaml_annotations(&format!("sha: {value_text}\n")) {
        return Err(cannot_edit(file_path));
    }
    // Find the end of the scalar before an optional comment.
    let mut quote: Option<char> = None;
    let mut escape = false;
    let mut value_end = body.len();
    for (rel, ch) in value_text.char_indices() {
        if let Some(active) = quote {
            if escape {
                escape = false;
            } else if ch == '\\' && active == '"' {
                escape = true;
            } else if ch == active {
                quote = None;
            }
            continue;
        }
        match ch {
            '"' | '\'' => quote = Some(ch),
            '#' if rel == 0
                || value_text[..rel]
                    .chars()
                    .next_back()
                    .is_some_and(char::is_whitespace) =>
            {
                value_end = value_start + rel;
                break;
            }
            _ => {}
        }
    }
    while value_end > value_start && body.as_bytes()[value_end - 1].is_ascii_whitespace() {
        value_end -= 1;
    }
    let old_value = &body[value_start..value_end];
    let replacement = if old_value.starts_with('"') && old_value.ends_with('"') {
        format!("\"{sha}\"")
    } else if old_value.starts_with('\'') && old_value.ends_with('\'') {
        format!("'{sha}'")
    } else {
        yaml::quote_scalar(sha).into_owned()
    };
    let suffix = &body[value_end..];
    Ok(format!(
        "{}{}{}{ending}",
        &line[..value_start],
        replacement,
        suffix
    ))
}

/// Updates only the `sha` scalars of the selected link entries.
///
/// `verify_current` runs after the file parses as editable YAML and before any
/// line edit; it implements the link-state concurrency check.
pub fn edit_update_preset_shas(
    config_path: &Path,
    source: &str,
    links_count: usize,
    updates: &[(usize, String)],
    verify_current: &dyn Fn(&str) -> Result<(), PresetError>,
) -> Result<String, PresetError> {
    validate_editable(config_path, source)?;
    // Semantic link-state concurrency must win over structural editability
    // checks for parseable configs (for example a concurrent entry add/remove
    // or removal of the whole `presets` key). Malformed YAML still fails in
    // `validate_editable` above with its parse/edit diagnostic.
    verify_current(source)?;
    let Some(block) = presets_block(source, config_path)? else {
        return Err(cannot_edit(config_path));
    };
    let ranges = block_item_ranges(&block);
    if ranges.len() != links_count {
        return Err(cannot_edit(config_path));
    }
    let mut lines: Vec<String> = block.lines.iter().map(|line| (*line).to_owned()).collect();
    let mut edits: Vec<(usize, String)> = Vec::new();
    for (index, new_sha) in updates {
        let Some(range) = ranges.get(*index).copied() else {
            return Err(cannot_edit(config_path));
        };
        let sha_line = (range.0..range.1)
            .find(|line| yaml_key_name(&lines[*line]).as_deref() == Some("sha"))
            .ok_or_else(|| cannot_edit(config_path))?;
        let replaced = replace_sha_scalar_line(&lines[sha_line], new_sha, config_path)?;
        edits.push((sha_line, replaced));
    }
    for (index, line) in edits {
        lines[index] = line;
    }
    let text = build_presets_text(&lines);
    change_settings(config_path, source, &[("presets", Some(text))])
}

/// Removes top-level settings and adds/appends a preset link in one edit.
pub fn edit_extract_config(
    config_path: &Path,
    source: &str,
    moved_keys: &[&str],
    folder_written: &str,
    name: &str,
    existing_index: Option<usize>,
) -> Result<String, PresetError> {
    let mut changes: Vec<(&str, Option<String>)> = Vec::new();
    changes.push(("schema", None));
    for key in moved_keys {
        changes.push((*key, None));
    }
    // Compute the presets setting text (or absence) by applying the add edit
    // only to the presets portion, then let change_settings place it.
    let presets_existing = presets_block(source, config_path)?;
    let new_presets_text = if let Some(block) = presets_existing {
        let ranges = block_item_ranges(&block);
        if let Some(index) = existing_index
            && let Some(range) = ranges.get(index)
        {
            build_presets_text(&append_to_use(
                &block,
                *range,
                &[name.to_owned()],
                config_path,
            )?)
        } else {
            let first = block.lines[0];
            let colon = find_colon(first).unwrap_or(0);
            let after = first[colon + 1..].trim();
            let value = after.split('#').next().unwrap_or("").trim();
            let next_line_placeholder = if value.is_empty() && ranges.is_empty() {
                next_line_null_placeholder(&block.lines)
            } else {
                None
            };
            let mut lines: Vec<String> =
                block.lines.iter().map(|line| (*line).to_owned()).collect();
            let header_comment = if empty_presets_value(value) || value.is_empty() {
                reset_presets_header(&mut lines, first, block.newline)
            } else {
                None
            };
            let placeholder_comment = next_line_placeholder
                .as_ref()
                .and_then(|(_, comment)| comment.clone());
            if let Some((index, _)) = next_line_placeholder
                && index < lines.len()
            {
                lines.remove(index);
            }
            let key_indent = indent_width(block.lines[0]);
            let item_indent = ranges
                .first()
                .map(|(start, _)| indent_width(block.lines[*start]))
                .unwrap_or(key_indent + 2);
            let mut entry = format!(
                "{indent}- path: {path}{newline}{indent2}use: [{name}]{newline}",
                indent = " ".repeat(item_indent),
                indent2 = " ".repeat(item_indent + 2),
                path = yaml::quote_scalar(folder_written),
                newline = block.newline,
            );
            if let Some(ref comment) = header_comment {
                entry.push_str(&format!(
                    "{}{comment}{newline}",
                    " ".repeat(item_indent),
                    newline = block.newline
                ));
            }
            if let Some(comment) = placeholder_comment
                && header_comment.as_deref() != Some(comment.as_str())
            {
                entry.push_str(&format!(
                    "{}{comment}{newline}",
                    " ".repeat(item_indent),
                    newline = block.newline
                ));
            }
            let insert_at = ranges.last().map(|(_, end)| *end).unwrap_or_else(|| {
                let mut at = 1;
                while at < lines.len() && is_blank_or_comment(trim_yaml_start(&lines[at])) {
                    at += 1;
                }
                at
            });
            let mut position = insert_at;
            while position > 1
                && is_blank_or_comment(trim_yaml_start(&lines[position - 1]))
                && indent_width(&lines[position - 1]) <= key_indent
            {
                position -= 1;
            }
            let before: String = lines[..position].concat();
            let after: String = lines[position..].concat();
            format!("{before}{entry}{after}")
        }
    } else {
        let newline = if source.contains("\r\n") {
            "\r\n"
        } else {
            "\n"
        };
        format!(
            "presets:{newline}  - path: {path}{newline}    use: [{name}]{newline}",
            path = yaml::quote_scalar(folder_written)
        )
    };
    changes.push(("presets", Some(new_presets_text)));
    change_settings(config_path, source, &changes)
}
