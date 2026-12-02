// Adapted from OpenSpec v2.2.0 f1cd852, Copyright Fission AI Inc., MIT.
// See OPENSPEC-LICENSE.
use crate::spec_parser::Requirement;

#[derive(Debug, PartialEq, Eq)]
pub struct Issue {
    pub path: String,
    pub message: &'static str,
}

pub fn schema_issues(requirements: &[Requirement]) -> Vec<Issue> {
    let mut issues = Vec::new();
    for (index, req) in requirements.iter().enumerate() {
        if req.text.is_empty() {
            issues.push(Issue {
                path: format!("requirements.{index}.text"),
                message: "Requirement text cannot be empty",
            });
        }
        for (scenario_index, scenario) in req.scenarios.iter().enumerate() {
            if scenario.raw_text.is_empty() {
                issues.push(Issue {
                    path: format!("requirements.{index}.scenarios.{scenario_index}.rawText"),
                    message: "Scenario text cannot be empty",
                });
            }
        }
        if req.scenarios.is_empty() {
            issues.push(Issue {
                path: format!("requirements.{index}.scenarios"),
                message: "Requirement must have at least one scenario",
            });
        }
    }
    if requirements.is_empty() {
        issues.push(Issue {
            path: "requirements".into(),
            message: "Spec must have at least one requirement",
        });
    }
    issues
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn empty_spec_produces_schema_error() {
        assert_eq!(
            schema_issues(&[]),
            vec![Issue {
                path: "requirements".into(),
                message: "Spec must have at least one requirement"
            }]
        );
    }
    #[test]
    fn missing_scenario_uses_zod_path() {
        let req = Requirement {
            name: "Login".into(),
            text: "Users SHALL log in.".into(),
            scenarios: vec![],
        };
        assert_eq!(
            schema_issues(&[req]),
            vec![Issue {
                path: "requirements.0.scenarios".into(),
                message: "Requirement must have at least one scenario"
            }]
        );
    }
}

#[derive(Debug, PartialEq, Eq)]
pub struct StructuralIssue {
    pub line: usize,
    pub message: String,
}

pub fn structural_issues(input: &str) -> Vec<StructuralIssue> {
    use crate::spec_parser::{fences, js_space};
    use regex::Regex;
    use std::collections::HashMap;
    const WS: &str = r"[\x09-\x0d\x20\x{00a0}\x{1680}\x{2000}-\x{200a}\x{2028}\x{2029}\x{202f}\x{205f}\x{3000}\x{feff}]";
    let req_section =
        Regex::new(&format!(r"^##{WS}+(?i-u:Requirements)(?:[ \t]+#+)?{WS}*$")).unwrap();
    let top = Regex::new(&format!(r"^##{WS}+")).unwrap();
    let delta = Regex::new(&format!(
        r"^##{WS}+(?i-u:ADDED|MODIFIED|REMOVED|RENAMED){WS}+(?i-u:Requirements)(?:[ \t]+#+)?{WS}*$"
    ))
    .unwrap();
    let requirement = Regex::new(&format!(
        r"^###{WS}*(?i-u:Requirement:){WS}*([^\n\r\x{{2028}}\x{{2029}}]+){WS}*$"
    ))
    .unwrap();
    let closing = Regex::new(r"[ \t]+#+[ \t]*$").unwrap();
    let normalized = input.replace("\r\n", "\n").replace('\r', "\n");
    let lines: Vec<_> = normalized.split('\n').collect();
    let mask = fences(&lines);
    let start = lines
        .iter()
        .enumerate()
        .find(|(i, l)| !mask[*i] && req_section.is_match(l))
        .map(|(i, _)| i);
    let end = start.map_or(lines.len(), |i| {
        (i + 1..lines.len())
            .find(|j| !mask[*j] && top.is_match(lines[*j]))
            .unwrap_or(lines.len())
    });
    let mut seen = HashMap::new();
    let mut issues = Vec::new();
    for (i, line) in lines.iter().enumerate() {
        if mask[i] || line.trim_matches(js_space).is_empty() {
            continue;
        }
        let trimmed = line.trim_matches(js_space);
        if delta.is_match(line) {
            issues.push(StructuralIssue {line: i + 1, message: format!("Main spec contains delta header \"{trimmed}\". Delta headers are only valid inside openspec/changes/<name>/specs/<capability-path>/spec.md and truncate the parsed ## Requirements section.")});
            continue;
        }
        let Some(caps) = requirement.captures(line) else {
            continue;
        };
        if !start.is_some_and(|j| i > j && i < end) {
            issues.push(StructuralIssue {line: i + 1, message: format!("Requirement header \"{trimmed}\" appears outside the main ## Requirements section. Main specs only parse requirements inside that section, so this requirement is currently invisible to validate, list, and archive.")});
            continue;
        }
        let raw = caps.get(1).unwrap().as_str();
        let name = closing.replace(raw, "").trim_matches(js_space).to_string();
        if let Some(previous) = seen.get(&name) {
            issues.push(StructuralIssue {line: i + 1, message: format!("Requirement header \"{trimmed}\" duplicates the requirement declared on line {previous}. Requirement names must be unique so spec updates cannot discard one block while updating another.")});
        } else {
            seen.insert(name, i + 1);
        }
    }
    issues
}

#[cfg(test)]
mod structural_tests {
    use super::*;
    #[test]
    fn detects_duplicates_delta_and_outside_but_not_fenced() {
        let input = "## Purpose\n### Requirement: Outside\n## Requirements\n### Requirement: A\n### Requirement: A ###\n```md\n### Requirement: Hidden\n```\n## ADDED Requirements\n";
        let issues = structural_issues(input);
        assert_eq!(
            issues.iter().map(|i| i.line).collect::<Vec<_>>(),
            vec![2, 5, 9]
        );
        assert!(issues[0].message.contains("outside"));
        assert!(issues[1].message.contains("declared on line 4"));
        assert!(issues[2].message.contains("delta header"));
    }
}

#[cfg(test)]
mod structure_reference_tests {
    use super::*;
    #[test]
    fn pinned_reference_cases() {
        let cases: serde_json::Value =
            serde_json::from_str(include_str!("../test/fixtures/i3-structure.json")).unwrap();
        for case in cases.as_array().unwrap() {
            let input = case["input"].as_str().unwrap();
            let actual = structural_issues(input);
            let expected = case["issues"].as_array().unwrap();
            assert_eq!(actual.len(), expected.len(), "fixture {input:?}");
            for (issue, expected) in actual.iter().zip(expected) {
                assert_eq!(
                    issue.line,
                    expected["line"].as_u64().unwrap() as usize,
                    "fixture {input:?}"
                );
                assert_eq!(
                    issue.message,
                    expected["message"].as_str().unwrap(),
                    "fixture {input:?}"
                );
            }
        }
    }
}

pub fn placeholder_line(overview: &str, content: &str) -> Option<Option<usize>> {
    use crate::spec_parser::{fences, js_space};
    use regex::Regex;
    const PREFIX: &str = "TBD - created by archiving change ";
    const SUFFIX: &str = ". Update Purpose after archive.";
    let normalized = overview.replace("\r\n", "\n").replace('\r', "\n");
    let lines: Vec<_> = normalized.split('\n').collect();
    let mask = fences(&lines);
    let prose = lines
        .iter()
        .enumerate()
        .filter_map(|(i, l)| (!mask[i]).then_some(*l))
        .collect::<Vec<_>>()
        .join("\n");
    let prose = prose.trim_matches(js_space);
    let marker = ["TBD", "TODO"]
        .into_iter()
        .find_map(|word| {
            let prefix = prose.get(..word.len())?;
            if !prefix.eq_ignore_ascii_case(word) {
                return None;
            }
            let tail = &prose[word.len()..];
            let continues_word = tail.chars().next().is_some_and(|ch| {
                ch == '_'
                    || Regex::new(r"^[\p{L}\p{N}\p{M}]$")
                        .unwrap()
                        .is_match(&ch.to_string())
            });
            if continues_word {
                return None;
            }
            let punctuation = tail
                .trim_start_matches([' ', '\t'])
                .chars()
                .next()
                .is_none_or(|c| "\n:-–—.,;()[]{}".contains(c));
            (prefix == word || punctuation).then_some(())
        })
        .is_some();
    fn generated_index(text: &str, prefix: &str, suffix: &str) -> Option<usize> {
        let mut offset = 0;
        while let Some(next) = text[offset..].find(suffix) {
            let suffix_pos = offset + next;
            if let Some(prefix_pos) = text[..suffix_pos].rfind(prefix) {
                return Some(prefix_pos);
            }
            offset = suffix_pos + suffix.len();
        }
        None
    }
    let generated = generated_index(prose, PREFIX, SUFFIX).is_some();
    if !marker && !generated {
        return None;
    }
    let normalized_content = content.replace("\r\n", "\n").replace('\r', "\n");
    let lines: Vec<_> = normalized_content.split('\n').collect();
    let mask = fences(&lines);
    let header = Regex::new(r"(?i-u)^ {0,3}##[ \t]+Purpose(?:[ \t]+#+)?[ \t]*$").unwrap();
    let top = Regex::new(r"^ {0,3}#{1,2}[ \t]+").unwrap();
    let start = lines
        .iter()
        .enumerate()
        .find(|(i, l)| !mask[*i] && header.is_match(l))
        .map(|(i, _)| i);
    let mut visible = Vec::new();
    if let Some(start) = start {
        for (i, line) in lines.iter().enumerate().skip(start + 1) {
            if mask[i] {
                continue;
            }
            if top.is_match(line) {
                break;
            }
            if marker && !line.trim_matches(js_space).is_empty() {
                return Some(Some(i + 1));
            }
            visible.push((i + 1, *line));
        }
    }
    let text = visible
        .iter()
        .map(|(_, l)| *l)
        .collect::<Vec<_>>()
        .join("\n");
    if let Some(pos) = generated_index(&text, PREFIX, SUFFIX) {
        let line_index = text[..pos].bytes().filter(|b| *b == b'\n').count();
        return Some(visible.get(line_index).map(|(n, _)| *n));
    }
    Some(None)
}

#[cfg(test)]
mod placeholder_reference_tests {
    use super::*;
    #[test]
    fn pinned_reference_cases() {
        let cases: serde_json::Value =
            serde_json::from_str(include_str!("../test/fixtures/i3-placeholder.json")).unwrap();
        for case in cases.as_array().unwrap() {
            let overview = case["overview"].as_str().unwrap();
            let expected = if case["expected"].is_null() {
                None
            } else {
                Some(case["expected"]["line"].as_u64().map(|n| n as usize))
            };
            assert_eq!(
                placeholder_line(overview, case["content"].as_str().unwrap()),
                expected,
                "fixture {overview:?}"
            );
        }
    }
}
