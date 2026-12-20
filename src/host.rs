//! I8 host and profile diagnostics.
//!
//! The inventory is read-only and project-local. It parses bounded metadata with
//! the existing `saphyr` dependency for Markdown and a deliberately small
//! top-level reader for Codex TOML. Instruction text and permission/tool values
//! are never printed; capability is always reported as unverified.

use crate::closeout;
use crate::factory::{self, Opts};
use crate::run_state::{Result, error, project_root};
use serde_json::{Value, json};
use std::fs;
use std::path::Path;

pub(crate) const CATALOG: [(&str, &str, &str); 6] = [
    ("codex", ".codex/agents", "toml"),
    ("claude-code", ".claude/agents", "markdown"),
    ("cursor", ".cursor/agents", "markdown"),
    ("github-copilot", ".github/agents", "markdown"),
    ("opencode", ".opencode/agents", "markdown"),
    ("antigravity", ".agents/agents", "markdown"),
];

pub(crate) const CONVENTIONAL_ROLES: [&str; 6] = [
    "factory-spec",
    "factory-implementer",
    "factory-verifier",
    "factory-reviewer",
    "factory-retrospective",
    "factory-shipper",
];

const MAX_PROFILE: u64 = 256 * 1024;

#[derive(Default, Debug, Clone)]
struct Meta {
    name: Option<String>,
    description: Option<String>,
    model: Option<String>,
    mode: Option<String>,
    subagent: Option<String>,
    effort: Option<String>,
    tools: Option<Vec<String>>,
    permission: Option<Vec<String>>,
    instructions: Option<(u64, String)>,
    unknown_keys: Vec<String>,
    nested_unknown: Vec<String>,
}

struct Finding {
    code: &'static str,
    host: &'static str,
    path: String,
    role: Option<String>,
    message: String,
}

impl Finding {
    fn value(&self) -> Value {
        json!({
            "code": self.code,
            "host": self.host,
            "path": self.path,
            "role": self.role,
            "message": self.message,
        })
    }

    fn message(&self) -> String {
        match &self.role {
            Some(role) => format!(
                "{} {} {} [{}]: {}",
                self.code, self.host, self.path, role, self.message
            ),
            None => format!(
                "{} {} {}: {}",
                self.code, self.host, self.path, self.message
            ),
        }
    }
}

struct HostReport {
    host: &'static str,
    dir: &'static str,
    present: bool,
    profiles: Vec<Value>,
    logical: Vec<(String, String)>,
}

pub(crate) fn normalize_role(value: &str) -> String {
    value.replace('_', "-").to_lowercase()
}

fn stem(name: &str) -> String {
    for suffix in [".agent.md", ".md", ".toml"] {
        if let Some(rest) = name.strip_suffix(suffix) {
            return rest.to_owned();
        }
    }
    name.to_owned()
}

pub(crate) fn cli(args: &[String]) -> i32 {
    if let Some(code) = factory::help(
        args,
        "host",
        "usage: pro5 host inventory|diagnose|check [--project <git-root>] [--templates <dir>] [--host <name>] [--json] [--strict]",
        &[
            (
                "inventory",
                "read-only project-local host profile inventory",
            ),
            (
                "diagnose",
                "report missing, duplicate, invalid and shadowed roles",
            ),
            ("check", "compare installed factory profiles with templates"),
        ],
    ) {
        return code;
    }
    let parsed = match Opts::parse(args, &["project", "templates", "host"]) {
        Ok(parsed) => parsed,
        Err(message) => return factory::usage_fail(args, "host", &message),
    };
    let command = parsed.command();
    let action = parsed.words.get(1).map(String::as_str);
    if action == Some("check") {
        return crate::profile_check::run(&parsed);
    }
    if !matches!(action, Some("inventory") | Some("diagnose")) {
        return factory::fail(
            &command,
            parsed.json,
            error("usage_error", "usage: host inventory|diagnose|check"),
        );
    }
    let result = (|| -> Result<(Value, Vec<String>)> {
        let root = project_root(&parsed.project)?;
        let mut findings = Vec::new();
        let hosts = scan(&root, &mut findings)?;
        if action == Some("inventory") {
            let count: usize = hosts.iter().map(|host| host.logical.len()).sum();
            let data = json!({
                "hosts": hosts.iter().map(host_json).collect::<Vec<_>>(),
                "profile_count": count,
                "capability": "unverified",
                "findings": findings.iter().map(Finding::value).collect::<Vec<_>>(),
            });
            Ok((data, findings.iter().map(Finding::message).collect()))
        } else {
            let data = diagnose_json(&hosts, &mut findings);
            Ok((data, findings.iter().map(Finding::message).collect()))
        }
    })();
    match result {
        Ok((data, messages)) => {
            factory::emit(&command, parsed.json, data, &messages, parsed.strict)
        }
        Err(e) => factory::fail(&command, parsed.json, e),
    }
}

fn host_json(host: &HostReport) -> Value {
    json!({
        "host": host.host,
        "path": host.dir,
        "present": host.present,
        "profile_count": host.profiles.len(),
        "profiles": host.profiles,
        "capability": "unverified",
    })
}

fn scan(root: &Path, findings: &mut Vec<Finding>) -> Result<Vec<HostReport>> {
    let mut hosts = Vec::new();
    for (host, dir, format) in CATALOG {
        let mut report = HostReport {
            host,
            dir,
            present: false,
            profiles: Vec::new(),
            logical: Vec::new(),
        };
        let full = match closeout::safe_join(root, dir) {
            Ok(full) => full,
            Err(e) => {
                findings.push(Finding {
                    code: "unsafe_path",
                    host,
                    path: dir.to_owned(),
                    role: None,
                    message: e.message,
                });
                hosts.push(report);
                continue;
            }
        };
        match fs::symlink_metadata(&full) {
            Ok(metadata) => {
                if metadata.file_type().is_symlink() || !metadata.is_dir() {
                    findings.push(Finding {
                        code: "unsafe_path",
                        host,
                        path: dir.to_owned(),
                        role: None,
                        message: "host catalog path is not a real directory".to_owned(),
                    });
                    hosts.push(report);
                    continue;
                }
                report.present = true;
            }
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
                hosts.push(report);
                continue;
            }
            Err(e) => return Err(closeout::io_error(&full, e)),
        }
        let mut entries = Vec::new();
        for entry in fs::read_dir(&full).map_err(|e| closeout::io_error(&full, e))? {
            let entry = entry.map_err(|e| closeout::io_error(&full, e))?;
            entries.push(entry.file_name().to_string_lossy().into_owned());
        }
        entries.sort();
        for name in entries {
            let matches = match format {
                "toml" => name.ends_with(".toml"),
                _ => name.ends_with(".md"),
            };
            if !matches {
                continue;
            }
            let relative = format!("{dir}/{name}");
            let profile_path = full.join(&name);
            let role = normalize_role(&stem(&name));
            match read_profile(&profile_path, format) {
                Ok(meta) => {
                    if let Some(declared) = &meta.name
                        && normalize_role(declared) != role
                    {
                        findings.push(Finding {
                            code: "name_mismatch",
                            host,
                            path: relative.clone(),
                            role: Some(role.clone()),
                            message: format!(
                                "declared name `{declared}` differs from the filename"
                            ),
                        });
                    }
                    report.logical.push((role.clone(), relative.clone()));
                    report.profiles.push(json!({
                        "host": host,
                        "path": relative,
                        "role": role,
                        "status": "valid",
                        "name": meta.name,
                        "description": meta.description,
                        "declared": {
                            "model": meta.model,
                            "model_reasoning_effort": meta.effort,
                            "mode": meta.mode,
                            "subagent": meta.subagent,
                            "tools": meta.tools,
                            "permission": meta.permission,
                        },
                        "instructions_bytes": meta.instructions.as_ref().map(|(bytes, _)| *bytes),
                        "instructions_sha256": meta.instructions.as_ref().map(|(_, hash)| hash.clone()),
                        "unknown_key_count": meta.unknown_keys.len() + meta.nested_unknown.len(),
                        "capability": "unverified",
                    }));
                }
                Err(reason) => {
                    findings.push(Finding {
                        code: "invalid_profile",
                        host,
                        path: relative.clone(),
                        role: Some(role.clone()),
                        message: reason.clone(),
                    });
                    report.profiles.push(json!({
                        "host": host,
                        "path": relative,
                        "role": role,
                        "status": "invalid",
                        "reason": reason,
                        "capability": "unverified",
                    }));
                }
            }
        }
        let mut seen: Vec<String> = Vec::new();
        for (role, path) in &report.logical {
            if seen.contains(role) {
                findings.push(Finding {
                    code: "duplicate_role",
                    host,
                    path: path.clone(),
                    role: Some(role.clone()),
                    message: format!("duplicate logical role `{role}` in this host"),
                });
            } else {
                seen.push(role.clone());
            }
        }
        hosts.push(report);
    }
    Ok(hosts)
}

fn read_profile(path: &Path, format: &str) -> std::result::Result<Meta, String> {
    let metadata = fs::symlink_metadata(path).map_err(|e| e.to_string())?;
    if metadata.file_type().is_symlink() {
        return Err("profile is a symlink".to_owned());
    }
    if !metadata.is_file() {
        return Err("profile is not a regular file".to_owned());
    }
    if !crate::platform::single_link_path(path, &metadata).map_err(|e| e.0)? {
        return Err("profile is hard-linked".to_owned());
    }
    if metadata.len() > MAX_PROFILE {
        return Err("profile exceeds 256 KiB".to_owned());
    }
    let bytes = fs::read(path).map_err(|e| e.to_string())?;
    let text = String::from_utf8(bytes).map_err(|_| "profile is not UTF-8".to_owned())?;
    if format == "toml" {
        parse_toml(&text)
    } else {
        parse_markdown(&text)
    }
}

fn split_frontmatter(text: &str) -> Option<(&str, &str)> {
    let first_end = text.find('\n')?;
    if text[..first_end].trim_end_matches('\r') != "---" {
        return None;
    }
    let mut offset = first_end + 1;
    for line in text[offset..].split_inclusive('\n') {
        if line.trim_end_matches(['\r', '\n']) == "---" {
            let front = &text[first_end + 1..offset];
            let body = &text[offset + line.len()..];
            return Some((front, body));
        }
        offset += line.len();
    }
    None
}

fn parse_markdown(text: &str) -> std::result::Result<Meta, String> {
    let mut meta = Meta::default();
    let (front, body) = match split_frontmatter(text) {
        Some((front, body)) => (front, body),
        None => ("", text),
    };
    meta.instructions = Some((body.len() as u64, closeout::sha256(body.as_bytes())));
    if front.trim().is_empty() {
        return Ok(meta);
    }
    let document = crate::compat::yaml::load_single_document(front)
        .map_err(|e| format!("malformed frontmatter: {e}"))?;
    let mapping = document
        .root()
        .as_mapping()
        .ok_or_else(|| "frontmatter is not a mapping".to_owned())?;
    let block_keys = block_scalar_keys(front);
    for (key, value) in mapping {
        let Some(key) = key.as_str() else {
            continue;
        };
        let multiline = block_keys.iter().any(|candidate| candidate == key);
        match key {
            "name" => meta.name = if multiline { None } else { yaml_scalar(value) },
            "description" => {
                meta.description = if multiline { None } else { yaml_scalar(value) };
            }
            "model" => meta.model = if multiline { None } else { yaml_scalar(value) },
            "mode" => meta.mode = if multiline { None } else { yaml_scalar(value) },
            "subagent" => meta.subagent = if multiline { None } else { yaml_scalar(value) },
            "model_reasoning_effort" => {
                meta.effort = if multiline { None } else { yaml_scalar(value) };
            }
            "tools" => meta.tools = if multiline { None } else { yaml_names(value) },
            "permission" | "permissions" => {
                meta.permission = if multiline { None } else { yaml_names(value) };
            }
            "developer_instructions" => {}
            other => {
                if is_structured(value) {
                    meta.nested_unknown.push(other.to_owned());
                } else {
                    meta.unknown_keys.push(other.to_owned());
                }
            }
        }
    }
    Ok(meta)
}

fn block_scalar_keys(front: &str) -> Vec<String> {
    let mut keys = Vec::new();
    for line in front.lines() {
        let trimmed = line.trim_start();
        if trimmed.starts_with('#') {
            continue;
        }
        if let Some((key, value)) = trimmed.split_once(':') {
            let value = value.trim();
            if value.starts_with('|') || value.starts_with('>') {
                keys.push(key.trim().to_owned());
            }
        }
    }
    keys
}

fn resolved(value: &saphyr::YamlOwned) -> saphyr::YamlOwned {
    let mut clone = value.clone();
    if clone.is_representation() {
        clone.parse_representation();
    }
    clone
}

fn yaml_scalar(value: &saphyr::YamlOwned) -> Option<String> {
    if matches!(
        value,
        saphyr::YamlOwned::Representation(
            _,
            saphyr::ScalarStyle::Literal | saphyr::ScalarStyle::Folded,
            _
        )
    ) {
        return None;
    }
    let value = resolved(value);
    if let Some(text) = value.as_str() {
        return Some(text.to_owned());
    }
    if let Some(flag) = value.as_bool() {
        return Some(flag.to_string());
    }
    if let Some(number) = value.as_integer() {
        return Some(number.to_string());
    }
    if let Some(number) = value.as_floating_point() {
        return Some(number.to_string());
    }
    None
}

fn is_structured(value: &saphyr::YamlOwned) -> bool {
    let value = resolved(value);
    value.as_mapping().is_some() || value.as_sequence().is_some()
}

fn yaml_names(value: &saphyr::YamlOwned) -> Option<Vec<String>> {
    let value = resolved(value);
    if let Some(mapping) = value.as_mapping() {
        let mut names = Vec::new();
        for key in mapping.keys() {
            if let Some(name) = key.as_str() {
                names.push(name.to_owned());
            }
        }
        names.sort();
        return Some(names);
    }
    if let Some(sequence) = value.as_sequence() {
        let mut names = Vec::new();
        for item in sequence {
            names.push(yaml_scalar(item)?);
        }
        names.sort();
        return Some(names);
    }
    if let Some(text) = value.as_str() {
        let mut names: Vec<String> = text
            .split(',')
            .map(str::trim)
            .filter(|part| !part.is_empty())
            .map(str::to_owned)
            .collect();
        names.sort();
        return Some(names);
    }
    None
}

fn parse_toml(text: &str) -> std::result::Result<Meta, String> {
    let mut meta = Meta::default();
    let mut table = false;
    let mut block: Option<(String, String)> = None;
    for line in text.lines() {
        if let Some((key, mut collected)) = block.take() {
            if line.trim() == "\"\"\"" {
                if key == "developer_instructions" {
                    meta.instructions = Some((
                        collected.len() as u64,
                        closeout::sha256(collected.as_bytes()),
                    ));
                } else {
                    meta.nested_unknown.push(key);
                }
                continue;
            }
            if !collected.is_empty() {
                collected.push('\n');
            }
            collected.push_str(line);
            block = Some((key, collected));
            continue;
        }
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        if trimmed.starts_with('[') {
            table = true;
            continue;
        }
        let Some((key, rest)) = trimmed.split_once('=') else {
            continue;
        };
        let key = key.trim();
        let rest = rest.trim();
        if rest.starts_with("\"\"\"") {
            let remainder = rest.strip_prefix("\"\"\"").unwrap_or(rest);
            if let Some(end) = remainder.find("\"\"\"") {
                let value = &remainder[..end];
                if key == "developer_instructions" {
                    meta.instructions =
                        Some((value.len() as u64, closeout::sha256(value.as_bytes())));
                }
                continue;
            }
            block = Some((key.to_owned(), remainder.to_owned()));
            continue;
        }
        let value = toml_scalar(rest);
        let recognized = matches!(
            key,
            "name"
                | "description"
                | "model"
                | "mode"
                | "model_reasoning_effort"
                | "tools"
                | "permission"
                | "permissions"
                | "developer_instructions"
        );
        if table || value.is_none() {
            if recognized {
                meta.nested_unknown.push(key.to_owned());
            } else {
                meta.unknown_keys.push(key.to_owned());
            }
            continue;
        }
        let value = value.unwrap_or_default();
        match key {
            "name" => meta.name = Some(value),
            "description" => meta.description = Some(value),
            "model" => meta.model = Some(value),
            "mode" => meta.mode = Some(value),
            "model_reasoning_effort" => meta.effort = Some(value),
            "tools" => meta.tools = Some(split_names(&value)),
            "permission" | "permissions" => meta.permission = Some(split_names(&value)),
            "developer_instructions" => {}
            other => meta.unknown_keys.push(other.to_owned()),
        }
    }
    if let Some((_, collected)) = block
        && !collected.is_empty()
    {
        meta.nested_unknown
            .push("developer_instructions".to_owned());
    }
    Ok(meta)
}

fn split_names(value: &str) -> Vec<String> {
    let mut names: Vec<String> = value
        .split(',')
        .map(str::trim)
        .filter(|part| !part.is_empty())
        .map(str::to_owned)
        .collect();
    names.sort();
    names
}

fn toml_scalar(rest: &str) -> Option<String> {
    if rest.starts_with('[') || rest.starts_with('{') {
        return None;
    }
    if let Some(inner) = rest.strip_prefix('"').and_then(|r| r.strip_suffix('"')) {
        return Some(inner.to_owned());
    }
    if let Some(inner) = rest.strip_prefix('\'').and_then(|r| r.strip_suffix('\'')) {
        return Some(inner.to_owned());
    }
    if rest.contains('"') || rest.contains('\'') {
        return None;
    }
    Some(rest.to_owned())
}

fn diagnose_json(hosts: &[HostReport], findings: &mut Vec<Finding>) -> Value {
    let mut present: Vec<(String, &'static str, String)> = Vec::new();
    for host in hosts {
        for (role, path) in &host.logical {
            present.push((role.clone(), host.host, path.clone()));
        }
    }
    let mut missing = Vec::new();
    for role in CONVENTIONAL_ROLES {
        if !present.iter().any(|(found, _, _)| found == role) {
            missing.push(role);
            findings.push(Finding {
                code: "missing_role",
                host: "all",
                path: ".".to_owned(),
                role: Some(role.to_owned()),
                message: "conventional role has no profile in any catalog directory".to_owned(),
            });
        }
    }
    let mut shadowed = Vec::new();
    for (role, host, path) in &present {
        if host == &"cursor"
            && present.iter().any(|(other, other_host, _)| {
                other == role && (*other_host == "claude-code" || *other_host == "codex")
            })
        {
            shadowed.push(json!({
                "role": role,
                "host": "cursor",
                "path": path,
                "shadowed_hosts": present.iter()
                    .filter(|(other, other_host, _)| other == role && (*other_host == "claude-code" || *other_host == "codex"))
                    .map(|(_, host, _)| *host)
                    .collect::<Vec<_>>(),
            }));
            findings.push(Finding {
                code: "shadowed_role",
                host: "cursor",
                path: path.clone(),
                role: Some(role.clone()),
                message: "Cursor profile shadows the same role in another host".to_owned(),
            });
        }
    }
    let mut roles: Vec<Value> = CONVENTIONAL_ROLES
        .iter()
        .map(|role| {
            json!({
                "role": role,
                "profiles": present.iter()
                    .filter(|(found, _, _)| found == role)
                    .map(|(_, host, path)| json!({"host": host, "path": path}))
                    .collect::<Vec<_>>(),
            })
        })
        .collect();
    roles.sort_by(|a, b| {
        a["role"]
            .as_str()
            .unwrap_or_default()
            .cmp(b["role"].as_str().unwrap_or_default())
    });
    let invalid: Vec<Value> = hosts
        .iter()
        .flat_map(|host| {
            host.profiles.iter().filter_map(|profile| {
                if profile["status"] == "invalid" {
                    Some(json!({
                        "host": host.host,
                        "path": profile["path"],
                        "reason": profile["reason"],
                    }))
                } else {
                    None
                }
            })
        })
        .collect();
    json!({
        "hosts": hosts.iter().map(host_json).collect::<Vec<_>>(),
        "capability": "unverified",
        "roles": roles,
        "missing_roles": missing,
        "shadowed": shadowed,
        "invalid_profiles": invalid,
        "findings": findings.iter().map(Finding::value).collect::<Vec<_>>(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn markdown_scalars_and_body_hash() {
        let text = "---\nname: factory_spec\nmodel: gpt-x\nmodel_reasoning_effort: high\nsubagent: true\ntools:\n  - Read\n  - Write\npermission:\n  edit: allow\nnested:\n  a: 1\n---\nbody\n";
        let meta = parse_markdown(text).expect("parse");
        assert_eq!(meta.name.as_deref(), Some("factory_spec"));
        assert_eq!(meta.model.as_deref(), Some("gpt-x"));
        assert_eq!(meta.effort.as_deref(), Some("high"));
        assert_eq!(meta.subagent.as_deref(), Some("true"));
        assert!(meta.unknown_keys.is_empty());
        assert_eq!(meta.tools.unwrap(), vec!["Read", "Write"]);
        assert_eq!(meta.permission.unwrap(), vec!["edit"]);
        assert_eq!(meta.instructions.as_ref().unwrap().0, 5);
        assert_eq!(meta.nested_unknown, vec!["nested"]);
    }

    #[test]
    fn markdown_without_frontmatter_hashes_whole_body() {
        let meta = parse_markdown("just text\n").expect("parse");
        assert!(meta.name.is_none());
        assert_eq!(meta.instructions.unwrap().0, 10);
    }

    #[test]
    fn toml_extracts_simple_scalars_and_blocks() {
        let text = "name = \"factory_spec\"\nmodel = \"o3\"\nmodel_reasoning_effort = \"high\"\ndeveloper_instructions = \"\"\"\nline one\n\"\"\"\n[table]\nkey = \"value\"\n";
        let meta = parse_toml(text).expect("parse");
        assert_eq!(meta.name.as_deref(), Some("factory_spec"));
        assert_eq!(meta.unknown_keys, vec!["key"]);
        assert!(meta.nested_unknown.is_empty());
        assert_eq!(meta.instructions.unwrap().0, 8);
    }
}
