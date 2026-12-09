//! OpenSpec change delta parsing and change metadata (I9 S2/S3).
//!
//! Captured from the pinned oracle: a delta spec lives at
//! `openspec/changes/<change>/specs/<capability>/spec.md` (capability paths may
//! nest) and contains `## ADDED|MODIFIED|REMOVED|RENAMED Requirements`
//! sections. Requirement blocks reuse the main-spec grammar, so this module
//! reuses `spec_parser` on a synthetic spec body.

use crate::spec_parser::{self, Requirement};
use serde::Serialize;
use std::{
    fs, io,
    path::{Path, PathBuf},
};

#[derive(Serialize, Clone)]
pub struct Rename {
    pub from: String,
    pub to: String,
}

#[derive(Serialize, Clone)]
pub struct Delta {
    pub spec: String,
    pub operation: &'static str,
    pub description: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub requirement: Option<Requirement>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub requirements: Option<Vec<Requirement>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rename: Option<Rename>,
}

pub struct Change {
    pub deltas: Vec<Delta>,
}

pub fn load(change_dir: &Path) -> Result<Change, String> {
    let deltas = parse_specs(&change_dir.join("specs"))?;
    Ok(Change { deltas })
}

fn parse_specs(specs: &Path) -> Result<Vec<Delta>, String> {
    let mut files = Vec::new();
    collect_specs(specs, specs, &mut files)?;
    files.sort();
    let mut deltas = Vec::new();
    for (capability, path) in files {
        let content = match fs::read_to_string(&path) {
            Ok(content) => content,
            Err(_) => continue,
        };
        deltas.extend(parse_delta_content(&capability, &content));
    }
    Ok(deltas)
}

fn collect_specs(root: &Path, dir: &Path, out: &mut Vec<(String, PathBuf)>) -> Result<(), String> {
    let reader = match fs::read_dir(dir) {
        Ok(reader) => reader,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(()),
        Err(_) => return Err("unsupported filesystem error".to_owned()),
    };
    for entry in reader {
        let entry = entry.map_err(|_| "unsupported filesystem error".to_owned())?;
        let file_type = entry
            .file_type()
            .map_err(|_| "unsupported filesystem error".to_owned())?;
        if file_type.is_symlink() {
            continue;
        }
        let path = entry.path();
        if file_type.is_dir() {
            collect_specs(root, &path, out)?;
        } else if file_type.is_file() && entry.file_name() == "spec.md" {
            let relative = path
                .parent()
                .and_then(|parent| parent.strip_prefix(root).ok())
                .map(|relative| {
                    relative
                        .components()
                        .map(|part| part.as_os_str().to_string_lossy())
                        .collect::<Vec<_>>()
                        .join("/")
                })
                .unwrap_or_default();
            if !relative.is_empty() {
                out.push((relative, path));
            }
        }
    }
    Ok(())
}

fn parse_delta_content(capability: &str, content: &str) -> Vec<Delta> {
    let normalized = content
        .strip_prefix('\u{feff}')
        .unwrap_or(content)
        .replace("\r\n", "\n")
        .replace('\r', "\n");
    let lines: Vec<&str> = normalized.split('\n').collect();
    let mut deltas = Vec::new();
    let mut index = 0;
    while index < lines.len() {
        let line = lines[index];
        let trimmed = line.trim();
        let operation = match trimmed {
            "## ADDED Requirements" => Some("ADDED"),
            "## MODIFIED Requirements" => Some("MODIFIED"),
            "## REMOVED Requirements" => Some("REMOVED"),
            "## RENAMED Requirements" => Some("RENAMED"),
            _ => None,
        };
        let Some(operation) = operation else {
            index += 1;
            continue;
        };
        let start = index + 1;
        let mut end = lines.len();
        for (offset, candidate) in lines.iter().enumerate().skip(start) {
            if candidate.starts_with("## ") {
                end = offset;
                break;
            }
        }
        let body = lines[start..end].join("\n");
        if operation == "RENAMED" {
            deltas.extend(parse_renames(capability, &body));
        } else {
            deltas.extend(parse_requirements(capability, operation, &body));
        }
        index = end;
    }
    deltas
}

fn parse_requirements(capability: &str, operation: &'static str, body: &str) -> Vec<Delta> {
    let synthetic = format!("## Purpose\n\ndelta\n\n## Requirements\n\n{body}");
    let requirements = match spec_parser::parse(&synthetic) {
        Ok((_, requirements)) => requirements,
        Err(_) => return Vec::new(),
    };
    requirements
        .into_iter()
        .map(|requirement| {
            let description = match operation {
                "ADDED" => format!("Add requirement: {}", requirement.text),
                "MODIFIED" => format!("Modify requirement: {}", requirement.text),
                _ => format!("Remove requirement: {}", requirement.text),
            };
            Delta {
                spec: capability.to_owned(),
                operation,
                description,
                requirement: Some(requirement.clone()),
                requirements: Some(vec![requirement]),
                rename: None,
            }
        })
        .collect()
}

fn parse_renames(capability: &str, body: &str) -> Vec<Delta> {
    let mut deltas = Vec::new();
    let mut from = None;
    for line in body.lines() {
        let trimmed = line.trim();
        if let Some(value) = trimmed.strip_prefix("- FROM:") {
            from = requirement_name(value);
        } else if let Some(value) = trimmed.strip_prefix("- TO:")
            && let (Some(from), Some(to)) = (from.take(), requirement_name(value))
        {
            deltas.push(Delta {
                spec: capability.to_owned(),
                operation: "RENAMED",
                description: format!("Rename requirement from \"{from}\" to \"{to}\""),
                requirement: None,
                requirements: None,
                rename: Some(Rename { from, to }),
            });
        }
    }
    deltas
}

fn requirement_name(value: &str) -> Option<String> {
    let inner = value.trim().trim_matches('`');
    let name = inner.strip_prefix("### Requirement:")?.trim();
    if name.is_empty() {
        None
    } else {
        Some(name.to_owned())
    }
}
