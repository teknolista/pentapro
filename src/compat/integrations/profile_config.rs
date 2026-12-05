//! Ordered global-config migration (I5-UPD-16).
//!
//! The pinned writer preserves the stored key order: `featureFlags` and
//! `profile` form the leading default block, an explicitly set `delivery`
//! stays before stored extras, `workflows` keeps its stored position or is
//! appended last, and other keys are preserved in their original order.

use serde_json::Value;

const FIXED_KEYS: [&str; 3] = ["featureFlags", "profile", "delivery"];

/// The migrated config bytes, or `None` when the existing text is not a JSON
/// object (the caller skips migration, as the pinned writer refuses to save
/// over an unreadable config).
pub fn migrate_global_config(
    existing: Option<&str>,
    profile: &str,
    workflows: &[String],
) -> Option<String> {
    let original: Vec<(String, Value)> = match existing {
        Some(text) => parse_ordered_object(text)?,
        None => Vec::new(),
    };
    let mut values: std::collections::BTreeMap<String, Value> = original.iter().cloned().collect();

    values
        .entry("featureFlags".to_owned())
        .or_insert_with(|| Value::Object(serde_json::Map::new()));
    values.insert("profile".to_owned(), Value::String(profile.to_owned()));
    let workflows_value = Value::Array(
        workflows
            .iter()
            .map(|workflow| Value::String(workflow.clone()))
            .collect(),
    );

    let delivery = values.get("delivery").cloned();
    let mut entries: Vec<(String, Value)> = Vec::new();
    entries.push((
        "featureFlags".to_owned(),
        values.get("featureFlags").cloned().unwrap(),
    ));
    entries.push((
        "profile".to_owned(),
        values.get("profile").cloned().unwrap(),
    ));
    if let Some(delivery) = delivery {
        entries.push(("delivery".to_owned(), delivery));
    }

    let remaining: Vec<(String, Value)> = original
        .iter()
        .filter(|(key, _)| !FIXED_KEYS.contains(&key.as_str()) && key != "workflows")
        .cloned()
        .collect();
    let workflow_position = original
        .iter()
        .filter(|(key, _)| !FIXED_KEYS.contains(&key.as_str()))
        .position(|(key, _)| key == "workflows");
    for (key, value) in remaining {
        entries.push((key, value));
    }
    match workflow_position {
        Some(position) => entries.insert(
            (2 + usize::from(values.contains_key("delivery")) + position).min(entries.len()),
            ("workflows".to_owned(), workflows_value),
        ),
        None => entries.push(("workflows".to_owned(), workflows_value)),
    }

    Some(serialize(&entries))
}

fn serialize(entries: &[(String, Value)]) -> String {
    let mut out = String::from("{\n");
    for (index, (key, value)) in entries.iter().enumerate() {
        let pretty = serde_json::to_string_pretty(value).unwrap_or_else(|_| "null".to_owned());
        let indented = pretty.replace('\n', "\n  ");
        let comma = if index + 1 == entries.len() { "" } else { "," };
        let name = serde_json::to_string(key).unwrap_or_else(|_| "\"\"".to_owned());
        out.push_str(&format!("  {name}: {indented}{comma}\n"));
    }
    out.push_str("}\n");
    out
}

/// Parse a top-level JSON object, keeping key order.
fn parse_ordered_object(text: &str) -> Option<Vec<(String, Value)>> {
    let value: Value = serde_json::from_str(text).ok()?;
    if !value.is_object() {
        return None;
    }
    let keys = top_level_keys(text)?;
    let map = value.as_object()?;
    let mut entries = Vec::new();
    for key in keys {
        if let Some(value) = map.get(&key) {
            entries.push((key, value.clone()));
        }
    }
    Some(entries)
}

/// Scan top-level keys from a JSON object literal without trusting the
/// serializer's map order.
fn top_level_keys(text: &str) -> Option<Vec<String>> {
    let chars: Vec<char> = text.chars().collect();
    let mut index = 0;
    skip_whitespace(&chars, &mut index);
    if chars.get(index) != Some(&'{') {
        return None;
    }
    index += 1;
    let mut keys = Vec::new();
    loop {
        skip_whitespace(&chars, &mut index);
        match chars.get(index) {
            Some('}') => return Some(keys),
            Some('"') => {}
            _ => return None,
        }
        let key = parse_string(&chars, &mut index)?;
        skip_whitespace(&chars, &mut index);
        if chars.get(index) != Some(&':') {
            return None;
        }
        index += 1;
        skip_whitespace(&chars, &mut index);
        skip_value(&chars, &mut index)?;
        keys.push(key);
        skip_whitespace(&chars, &mut index);
        match chars.get(index) {
            Some(',') => index += 1,
            Some('}') => return Some(keys),
            _ => return None,
        }
    }
}

fn skip_whitespace(chars: &[char], index: &mut usize) {
    while matches!(chars.get(*index), Some(ch) if ch.is_whitespace()) {
        *index += 1;
    }
}

fn parse_string(chars: &[char], index: &mut usize) -> Option<String> {
    if chars.get(*index) != Some(&'"') {
        return None;
    }
    *index += 1;
    let start = *index;
    let mut escaped = false;
    while let Some(ch) = chars.get(*index) {
        if escaped {
            escaped = false;
        } else if *ch == '\\' {
            escaped = true;
        } else if *ch == '"' {
            let text: String = chars[start..*index].iter().collect();
            *index += 1;
            return serde_json::from_str(&format!("\"{text}\"")).ok();
        }
        *index += 1;
    }
    None
}

fn skip_value(chars: &[char], index: &mut usize) -> Option<()> {
    match chars.get(*index)? {
        '"' => {
            parse_string(chars, index)?;
            Some(())
        }
        '{' | '[' => {
            let mut depth = 0usize;
            let mut in_string = false;
            let mut escaped = false;
            while let Some(ch) = chars.get(*index) {
                if in_string {
                    if escaped {
                        escaped = false;
                    } else if *ch == '\\' {
                        escaped = true;
                    } else if *ch == '"' {
                        in_string = false;
                    }
                } else {
                    match ch {
                        '"' => in_string = true,
                        '{' | '[' => depth += 1,
                        '}' | ']' => {
                            depth = depth.saturating_sub(1);
                            if depth == 0 {
                                *index += 1;
                                return Some(());
                            }
                        }
                        _ => {}
                    }
                }
                *index += 1;
            }
            None
        }
        _ => {
            while let Some(ch) = chars.get(*index) {
                if *ch == ',' || *ch == '}' {
                    return Some(());
                }
                *index += 1;
            }
            None
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn workflows() -> Vec<String> {
        vec!["propose".to_owned(), "apply".to_owned()]
    }

    #[test]
    fn default_block_then_workflows_when_empty() {
        let text = migrate_global_config(None, "core", &workflows()).unwrap();
        assert_eq!(
            text,
            "{\n  \"featureFlags\": {},\n  \"profile\": \"core\",\n  \"workflows\": [\n    \"propose\",\n    \"apply\"\n  ]\n}\n"
        );
    }

    #[test]
    fn workflows_appended_last_after_extras() {
        let existing =
            "{\"featureFlags\":{},\"defaultStore\":\"x\",\"telemetry\":{\"enabled\":false}}";
        let text = migrate_global_config(Some(existing), "custom", &workflows()).unwrap();
        assert_eq!(
            text,
            "{\n  \"featureFlags\": {},\n  \"profile\": \"custom\",\n  \"defaultStore\": \"x\",\n  \"telemetry\": {\n    \"enabled\": false\n  },\n  \"workflows\": [\n    \"propose\",\n    \"apply\"\n  ]\n}\n"
        );
    }

    #[test]
    fn workflows_keep_stored_position() {
        let existing = "{\"featureFlags\":{},\"profile\":\"core\",\"workflows\":[\"propose\"],\"defaultStore\":\"x\",\"telemetry\":{\"enabled\":false}}";
        let text = migrate_global_config(Some(existing), "custom", &workflows()).unwrap();
        assert_eq!(
            text,
            "{\n  \"featureFlags\": {},\n  \"profile\": \"custom\",\n  \"workflows\": [\n    \"propose\",\n    \"apply\"\n  ],\n  \"defaultStore\": \"x\",\n  \"telemetry\": {\n    \"enabled\": false\n  }\n}\n"
        );
    }

    #[test]
    fn delivery_stays_before_stored_extras_and_is_not_added_when_absent() {
        let existing = "{\"featureFlags\":{},\"profile\":\"core\",\"delivery\":\"skills\",\"defaultStore\":\"x\"}";
        let text = migrate_global_config(Some(existing), "core", &workflows()).unwrap();
        assert_eq!(
            text,
            "{\n  \"featureFlags\": {},\n  \"profile\": \"core\",\n  \"delivery\": \"skills\",\n  \"defaultStore\": \"x\",\n  \"workflows\": [\n    \"propose\",\n    \"apply\"\n  ]\n}\n"
        );
        let text =
            migrate_global_config(Some("{\"featureFlags\":{}}"), "core", &workflows()).unwrap();
        assert!(!text.contains("\"delivery\""));
    }

    #[test]
    fn unreadable_existing_config_is_not_rewritten() {
        assert!(migrate_global_config(Some("not json"), "core", &workflows()).is_none());
        assert!(migrate_global_config(Some("[]"), "core", &workflows()).is_none());
    }
}
