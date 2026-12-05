//! Bounded brace expansion and glob matching for artifact output patterns.
//!
//! `globset` 0.4 is not available in the offline crate cache, so this module
//! implements the subset the plan needs: brace alternation with the pinned
//! 16-level and 1024-pattern caps, `*` (single path segment), `**` (zero or
//! more segments), `?`, character classes, dotfile exclusion and deterministic
//! dedupe/sort. The dependency gap is recorded in the run report.

use globset::{GlobBuilder, GlobSet, GlobSetBuilder};
use std::fmt;

const MAX_BRACE_DEPTH: usize = 16;
const MAX_EXPANDED_PATTERNS: usize = 1024;
const TRUNCATE: usize = 80;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GlobError {
    BracesTooDeep { pattern: String },
    TooManyPatterns { pattern: String },
    EscapesProject { pattern: String },
    InvalidPattern { pattern: String, detail: String },
}

impl GlobError {
    fn truncate(pattern: &str) -> String {
        let mut truncated: String = pattern.chars().take(TRUNCATE).collect();
        if pattern.chars().count() > TRUNCATE {
            truncated.push_str("...");
        }
        truncated
    }
}

impl fmt::Display for GlobError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::BracesTooDeep { pattern } => write!(
                formatter,
                "Artifact output pattern nests braces more than {MAX_BRACE_DEPTH} levels deep: {}",
                Self::truncate(pattern)
            ),
            Self::TooManyPatterns { pattern } => write!(
                formatter,
                "Artifact output pattern expands to more than {MAX_EXPANDED_PATTERNS} patterns: {}",
                Self::truncate(pattern)
            ),
            Self::EscapesProject { pattern } => {
                write!(
                    formatter,
                    "Artifact output pattern escapes the project: {pattern}"
                )
            }
            Self::InvalidPattern { pattern, detail } => {
                write!(
                    formatter,
                    "Invalid artifact output pattern {pattern}: {detail}"
                )
            }
        }
    }
}

impl std::error::Error for GlobError {}

/// Expand brace alternation into literal patterns.
pub fn expand_braces(pattern: &str) -> Result<Vec<String>, GlobError> {
    let mut out = Vec::new();
    expand_into(pattern, 0, &mut out)?;
    Ok(out)
}

fn expand_into(pattern: &str, depth: usize, out: &mut Vec<String>) -> Result<(), GlobError> {
    if depth > MAX_BRACE_DEPTH {
        return Err(GlobError::BracesTooDeep {
            pattern: pattern.to_owned(),
        });
    }
    let Some((start, end)) = outer_braces(pattern) else {
        if out.len() >= MAX_EXPANDED_PATTERNS {
            return Err(GlobError::TooManyPatterns {
                pattern: pattern.to_owned(),
            });
        }
        out.push(pattern.to_owned());
        return Ok(());
    };
    if depth + 1 > MAX_BRACE_DEPTH {
        return Err(GlobError::BracesTooDeep {
            pattern: pattern.to_owned(),
        });
    }
    let before = &pattern[..start];
    let body = &pattern[start + 1..end];
    let after = &pattern[end + 1..];
    for alternative in split_alternatives(body) {
        let combined = format!("{before}{alternative}{after}");
        expand_into(&combined, depth + 1, out)?;
    }
    Ok(())
}

fn outer_braces(pattern: &str) -> Option<(usize, usize)> {
    let bytes = pattern.as_bytes();
    let mut start = None;
    let mut depth = 0usize;
    for (index, byte) in bytes.iter().enumerate() {
        match byte {
            b'\\' => {}
            b'{' => {
                if start.is_none() {
                    start = Some(index);
                }
                depth += 1;
            }
            b'}' => {
                if depth > 0 {
                    depth -= 1;
                    if depth == 0 {
                        return start.map(|start| (start, index));
                    }
                }
            }
            _ => {}
        }
    }
    None
}

fn split_alternatives(body: &str) -> Vec<String> {
    let mut parts = Vec::new();
    let mut depth = 0usize;
    let mut current = String::new();
    for ch in body.chars() {
        match ch {
            '{' => {
                depth += 1;
                current.push(ch);
            }
            '}' => {
                depth = depth.saturating_sub(1);
                current.push(ch);
            }
            ',' if depth == 0 => {
                parts.push(std::mem::take(&mut current));
            }
            _ => current.push(ch),
        }
    }
    parts.push(current);
    parts
}

/// Refuse absolute patterns and any `..` component.
pub fn guard(pattern: &str) -> Result<(), GlobError> {
    if pattern.starts_with('/') || pattern.starts_with('\\') {
        return Err(GlobError::EscapesProject {
            pattern: pattern.to_owned(),
        });
    }
    if pattern.split(['/', '\\']).any(|segment| segment == "..") {
        return Err(GlobError::EscapesProject {
            pattern: pattern.to_owned(),
        });
    }
    Ok(())
}

/// Whether a POSIX-relative path matches an expanded glob pattern.
pub fn matches(pattern: &str, path: &str) -> bool {
    let pattern_segments: Vec<&str> = pattern.split('/').filter(|s| !s.is_empty()).collect();
    let path_segments: Vec<&str> = path.split('/').filter(|s| !s.is_empty()).collect();
    match_segments(&pattern_segments, &path_segments)
}

fn match_segments(pattern: &[&str], path: &[&str]) -> bool {
    if pattern.is_empty() {
        return path.is_empty();
    }
    if pattern[0] == "**" {
        if match_segments(&pattern[1..], path) {
            return true;
        }
        if let Some((first, rest)) = path.split_first() {
            if !first.starts_with('.') {
                return match_segments(pattern, rest);
            }
        }
        return false;
    }
    let Some((first, rest)) = path.split_first() else {
        return false;
    };
    if first.starts_with('.') && !pattern[0].starts_with('.') {
        return false;
    }
    segment_matches(pattern[0], first) && match_segments(&pattern[1..], rest)
}

fn segment_matches(pattern: &str, text: &str) -> bool {
    let pattern: Vec<char> = pattern.chars().collect();
    let text: Vec<char> = text.chars().collect();
    segment_match_at(&pattern, &text)
}

fn segment_match_at(pattern: &[char], text: &[char]) -> bool {
    if pattern.is_empty() {
        return text.is_empty();
    }
    match pattern[0] {
        '*' => {
            // `*` never crosses a path separator (segments are already split).
            for take in 0..=text.len() {
                if segment_match_at(&pattern[1..], &text[take..]) {
                    return true;
                }
            }
            false
        }
        '?' => !text.is_empty() && segment_match_at(&pattern[1..], &text[1..]),
        '[' => {
            let Some((matches, consumed)) = class_matches(&pattern[1..], text.first().copied())
            else {
                return false;
            };
            matches && segment_match_at(&pattern[1 + consumed..], &text[1..])
        }
        '\\' => {
            if pattern.len() > 1 && !text.is_empty() && pattern[1] == text[0] {
                segment_match_at(&pattern[2..], &text[1..])
            } else {
                false
            }
        }
        literal => {
            !text.is_empty() && literal == text[0] && segment_match_at(&pattern[1..], &text[1..])
        }
    }
}

/// Parse a `[...]` class, returning whether it matched and how many chars the
/// class consumed (including the closing bracket).
fn class_matches(pattern: &[char], value: Option<char>) -> Option<(bool, usize)> {
    let value = value?;
    let mut index = 0;
    let negate = matches!(pattern.first(), Some('!') | Some('^'));
    if negate {
        index += 1;
    }
    let mut matched = false;
    while index < pattern.len() && pattern[index] != ']' {
        if index + 2 < pattern.len() && pattern[index + 1] == '-' && pattern[index + 2] != ']' {
            if pattern[index] <= value && value <= pattern[index + 2] {
                matched = true;
            }
            index += 3;
        } else {
            if pattern[index] == value {
                matched = true;
            }
            index += 1;
        }
    }
    if index >= pattern.len() {
        return None;
    }
    Some((matched != negate, index + 1))
}

/// Expand, guard and match every pattern; files only, deduped and sorted.
pub fn match_files(patterns: &[String], files: &[String]) -> Result<Vec<String>, GlobError> {
    let mut expanded = Vec::new();
    for pattern in patterns {
        guard(pattern)?;
        expanded.extend(expand_braces(pattern)?);
    }
    let set = compile(&expanded)?;
    // `globset` compiles and performs the structural match; the bounded matcher
    // keeps the pinned dotfile and `**`-zero-component semantics, which differ
    // from globset's defaults.
    let mut matched: Vec<String> = files
        .iter()
        .filter(|file| set.is_match(file) && expanded.iter().any(|pattern| matches(pattern, file)))
        .cloned()
        .collect();
    matched.sort();
    matched.dedup();
    Ok(matched)
}

fn compile(patterns: &[String]) -> Result<GlobSet, GlobError> {
    let mut builder = GlobSetBuilder::new();
    for pattern in patterns {
        let glob = GlobBuilder::new(pattern)
            .literal_separator(true)
            .build()
            .map_err(|error| GlobError::InvalidPattern {
                pattern: pattern.clone(),
                detail: error.to_string(),
            })?;
        builder.add(glob);
    }
    builder.build().map_err(|error| GlobError::InvalidPattern {
        pattern: patterns.join(", "),
        detail: error.to_string(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn braces_expand_and_guard() {
        assert_eq!(expand_braces("a/{b,c}/d").unwrap(), vec!["a/b/d", "a/c/d"]);
        assert!(guard("/etc/passwd").is_err());
        assert!(guard("../x").is_err());
    }

    #[test]
    fn star_and_double_star_semantics() {
        assert!(matches("a/*/c", "a/b/c"));
        assert!(!matches("a/*/c", "a/b/d/c"));
        assert!(matches("a/**/c", "a/c"));
        assert!(matches("a/**/c", "a/b/d/c"));
        assert!(!matches("**/x", ".hidden/x"));
        assert!(matches("**/.hidden", "a/.hidden"));
    }

    #[test]
    fn brace_depth_and_pattern_caps_have_pinned_errors() {
        let mut deep = "a".to_owned();
        for _ in 0..17 {
            deep = format!("{{{deep},b}}");
        }
        let error = expand_braces(&deep).unwrap_err();
        assert!(
            error
                .to_string()
                .starts_with("Artifact output pattern nests braces more than 16 levels deep: ")
        );

        let wide = format!("{{{} }}", "a,".repeat(1100));
        let error = expand_braces(&wide).unwrap_err();
        assert!(
            error
                .to_string()
                .starts_with("Artifact output pattern expands to more than 1024 patterns: ")
        );
    }

    #[test]
    fn match_files_uses_globset_with_pinned_dot_and_double_star_rules() {
        let files = vec![
            "a/c".to_owned(),
            "a/b/c".to_owned(),
            "a/.hidden/c".to_owned(),
            "a/.hidden".to_owned(),
        ];
        let matched = match_files(&["a/**/c".to_owned()], &files).unwrap();
        assert_eq!(matched, vec!["a/b/c", "a/c"]);
        let matched = match_files(&["a/**/.hidden".to_owned()], &files).unwrap();
        assert_eq!(matched, vec!["a/.hidden"]);
        assert_eq!(
            match_files(&["a/*/c".to_owned()], &files).unwrap(),
            vec!["a/b/c"]
        );
    }

    #[test]
    fn match_files_dedupes_and_sorts() {
        let files = vec![
            "b/a.md".to_owned(),
            "a/a.md".to_owned(),
            "a/b.md".to_owned(),
        ];
        let matched = match_files(&["{a,b}/*.md".to_owned()], &files).unwrap();
        assert_eq!(matched, vec!["a/a.md", "a/b.md", "b/a.md"]);
    }
}
