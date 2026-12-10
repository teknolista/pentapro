//! I8 skill-bundle inventory and drift verification.
//!
//! Inventory and verification share one Engine-owned v1 schema so inventory
//! output is directly usable as a manifest. Both commands are read-only.

use crate::closeout::{self, object, sha256};
use crate::factory::{self, Opts};
use crate::run_state::{Result, error, project_root};
use crate::strict_json::Value;
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;

const MAX_FILE: u64 = 64 * 1024 * 1024;
const MAX_DEPTH: usize = 12;

pub(crate) fn cli(args: &[String]) -> i32 {
    if let Some(code) = factory::help(
        args,
        "bundle",
        "usage: pentapro bundle inventory|verify --bundle <dir> [--manifest <file>] [--project <git-root>] [--json] [--strict]",
        &[
            ("inventory", "emit a SHA-256 manifest for a skill bundle"),
            ("verify", "compare a bundle with a manifest"),
        ],
    ) {
        return code;
    }
    let parsed = match Opts::parse(args, &["project", "bundle", "manifest"]) {
        Ok(parsed) => parsed,
        Err(message) => return factory::usage_fail(args, "bundle", &message),
    };
    let command = parsed.command();
    let action = parsed.words.get(1).map(String::as_str);
    let result = (|| -> Result<(Value, Vec<String>, bool)> {
        let root = project_root(&parsed.project)?;
        let bundle = parsed.required("bundle")?.to_owned();
        let (data, messages) = match action {
            Some("inventory") => inventory(&root, &bundle)?,
            Some("verify") => {
                let manifest = parsed.required("manifest")?;
                verify(&root, &bundle, manifest)?
            }
            _ => {
                return Err(error(
                    "usage_error",
                    "usage: bundle inventory|verify --bundle <dir>",
                ));
            }
        };
        let verified = data
            .get("findings")
            .and_then(Value::as_array)
            .is_none_or(|items| items.is_empty());
        Ok((data, messages, verified))
    })();
    match result {
        Ok((data, messages, _)) => factory::emit(
            &command,
            parsed.json,
            factory::serde(&data),
            &messages,
            parsed.strict,
        ),
        Err(e) => factory::fail(&command, parsed.json, e),
    }
}

fn resolve(root: &Path, bundle: &str) -> Result<std::path::PathBuf> {
    closeout::validate_relative(bundle)?;
    let full = closeout::safe_join(root, bundle)?;
    let metadata = fs::symlink_metadata(&full).map_err(|e| {
        if e.kind() == std::io::ErrorKind::NotFound {
            error("not_found", format!("Bundle does not exist: {bundle}"))
        } else {
            closeout::io_error(&full, e)
        }
    })?;
    if metadata.file_type().is_symlink() || !metadata.is_dir() {
        return Err(error("unsafe_path", "Bundle must be a real directory"));
    }
    Ok(full)
}

fn inventory(root: &Path, bundle: &str) -> Result<(Value, Vec<String>)> {
    let full = resolve(root, bundle)?;
    let mut files: Vec<(String, String, String)> = Vec::new();
    let mut findings: Vec<(String, String)> = Vec::new();
    walk(&full, "", 0, &mut files)?;
    files.sort_by(|a, b| a.0.cmp(&b.0));
    let mut skill_ids: Vec<String> = Vec::new();
    for entry in fs::read_dir(&full).map_err(|e| closeout::io_error(&full, e))? {
        let entry = entry.map_err(|e| closeout::io_error(&full, e))?;
        let name = entry.file_name().to_string_lossy().into_owned();
        let path = entry.path();
        let metadata = fs::symlink_metadata(&path).map_err(|e| closeout::io_error(&path, e))?;
        if metadata.file_type().is_symlink() || !metadata.is_dir() {
            continue;
        }
        let skill_md = path.join("SKILL.md");
        if !skill_md.is_file() {
            findings.push((
                "missing_skill".to_owned(),
                format!("{bundle}/{name}: immediate directory has no SKILL.md"),
            ));
            continue;
        }
        skill_ids.push(name.clone());
    }
    skill_ids.sort();
    let mut skills = Vec::new();
    for id in &skill_ids {
        let skill_path = format!("{id}/SKILL.md");
        let bytes = fs::read(full.join(&skill_path))
            .map_err(|e| closeout::io_error(&full.join(&skill_path), e))?;
        let text = String::from_utf8_lossy(&bytes);
        let meta = skill_meta(&text);
        if let Some(name) = &meta.0
            && name != id
        {
            findings.push((
                "name_mismatch".to_owned(),
                format!("{bundle}/{skill_path}: declared name `{name}` differs from the directory"),
            ));
        }
        if !full.join(format!("{id}/LICENSE")).is_file() {
            findings.push((
                "missing_license".to_owned(),
                format!("{bundle}/{id}: no LICENSE file"),
            ));
        }
        let resources: Vec<Value> = files
            .iter()
            .filter(|(path, _, kind)| {
                path.starts_with(&format!("{id}/")) && kind != "skill" && kind != "license"
            })
            .map(|(path, _, _)| Value::string(path.clone()))
            .collect();
        skills.push(object(vec![
            ("id", Value::string(id.clone())),
            ("path", Value::string(skill_path)),
            ("description", opt_string(meta.1)),
            ("version", opt_string(meta.3)),
            ("license", opt_string(meta.2)),
            ("resources", Value::Array(resources)),
        ]));
    }
    let file_values: Vec<Value> = files
        .iter()
        .map(|(path, hash, kind)| {
            object(vec![
                ("path", Value::string(path.clone())),
                ("sha256", Value::string(hash.clone())),
                ("kind", Value::string(kind.clone())),
            ])
        })
        .collect();
    let finding_values: Vec<Value> = findings
        .iter()
        .map(|(code, message)| {
            object(vec![
                ("code", Value::string(code.clone())),
                ("message", Value::string(message.clone())),
            ])
        })
        .collect();
    let bundle_id = bundle.rsplit('/').next().unwrap_or(bundle).to_owned();
    let data = object(vec![
        ("schema_version", Value::uint(1)),
        ("bundle_id", Value::string(bundle_id)),
        ("version", Value::Null),
        ("license", Value::Null),
        ("origin", Value::Null),
        ("root", Value::string(bundle)),
        ("skills", Value::Array(skills)),
        ("files", Value::Array(file_values)),
        ("findings", Value::Array(finding_values)),
    ]);
    let messages = findings
        .iter()
        .map(|(code, message)| format!("{code}: {message}"))
        .collect();
    Ok((data, messages))
}

fn opt_string(value: Option<String>) -> Value {
    value.map(Value::string).unwrap_or(Value::Null)
}

fn walk(
    dir: &Path,
    relative: &str,
    depth: usize,
    files: &mut Vec<(String, String, String)>,
) -> Result<()> {
    if depth > MAX_DEPTH {
        return Err(error("unsafe_path", "Bundle nesting is too deep"));
    }
    let mut entries = Vec::new();
    for entry in fs::read_dir(dir).map_err(|e| closeout::io_error(dir, e))? {
        let entry = entry.map_err(|e| closeout::io_error(dir, e))?;
        entries.push(entry.file_name().to_string_lossy().into_owned());
    }
    entries.sort();
    for name in entries {
        let path = dir.join(&name);
        let child = if relative.is_empty() {
            name.clone()
        } else {
            format!("{relative}/{name}")
        };
        let metadata = fs::symlink_metadata(&path).map_err(|e| closeout::io_error(&path, e))?;
        if metadata.file_type().is_symlink() {
            return Err(error(
                "unsafe_path",
                format!("Symlinked bundle entry: {child}"),
            ));
        }
        if metadata.is_dir() {
            walk(&path, &child, depth + 1, files)?;
            continue;
        }
        if !metadata.is_file() {
            return Err(error(
                "unsafe_path",
                format!("Non-regular bundle entry: {child}"),
            ));
        }
        if !crate::platform::single_link_path(&path, &metadata)
            .map_err(|e| error("unsafe_path", e.0))?
        {
            return Err(error(
                "unsafe_path",
                format!("Hard-linked bundle entry: {child}"),
            ));
        }
        if metadata.len() > MAX_FILE {
            return Err(error(
                "invalid_content",
                format!("Bundle file is too large: {child}"),
            ));
        }
        let bytes = fs::read(&path).map_err(|e| closeout::io_error(&path, e))?;
        files.push((child.clone(), sha256(&bytes), classify(&child)));
    }
    Ok(())
}

fn classify(path: &str) -> String {
    let parts: Vec<&str> = path.split('/').collect();
    let name = parts.last().copied().unwrap_or(path);
    if parts.len() == 2 && name == "SKILL.md" {
        return "skill".to_owned();
    }
    if parts.len() == 2 && name.starts_with("LICENSE") {
        return "license".to_owned();
    }
    if parts.len() >= 3 {
        match parts[1] {
            "references" => return "reference".to_owned(),
            "assets" => return "asset".to_owned(),
            "scripts" => return "script".to_owned(),
            "evals" => return "eval".to_owned(),
            "agents" => return "agent".to_owned(),
            _ => {}
        }
    }
    "other".to_owned()
}

fn skill_meta(
    text: &str,
) -> (
    Option<String>,
    Option<String>,
    Option<String>,
    Option<String>,
) {
    use saphyr::YamlOwned;
    let Some(start) = text.find("---\n") else {
        return (None, None, None, None);
    };
    let rest = &text[start + 4..];
    let Some(end) = rest.find("\n---") else {
        return (None, None, None, None);
    };
    let document = match crate::compat::yaml::load_single_document(&rest[..end]) {
        Ok(document) => document,
        Err(_) => return (None, None, None, None),
    };
    let Some(mapping) = document.root().as_mapping() else {
        return (None, None, None, None);
    };
    let scalar = |value: &YamlOwned| {
        let mut clone = value.clone();
        if clone.is_representation() {
            clone.parse_representation();
        }
        clone.as_str().map(str::to_owned)
    };
    let mut name = None;
    let mut description = None;
    let mut license = None;
    let mut version = None;
    for (key, value) in mapping {
        match key.as_str() {
            Some("name") => name = scalar(value),
            Some("description") => description = scalar(value),
            Some("license") => license = scalar(value),
            Some("metadata") => {
                if let Some(inner) = value.as_mapping()
                    && let Some(found) = inner
                        .iter()
                        .find(|(key, _)| key.as_str() == Some("version"))
                {
                    version = scalar(found.1);
                }
            }
            _ => {}
        }
    }
    (name, description, license, version)
}

fn verify(root: &Path, bundle: &str, manifest_path: &str) -> Result<(Value, Vec<String>)> {
    let manifest = factory::read_json(manifest_path, "invalid_content")?;
    let (actual, _) = inventory(root, bundle)?;
    let fields: Vec<&str> = manifest
        .as_object()
        .ok_or_else(|| error("invalid_content", "Manifest must be an object"))?
        .iter()
        .map(|(key, _)| key.as_str())
        .collect();
    let allowed = [
        "schema_version",
        "bundle_id",
        "version",
        "license",
        "origin",
        "root",
        "skills",
        "files",
        "findings",
    ];
    if fields.iter().any(|field| !allowed.contains(field)) {
        return Err(error("invalid_content", "Unknown manifest field"));
    }
    if manifest.get("schema_version").and_then(Value::as_u64) != Some(1) {
        return Err(error(
            "invalid_content",
            "Manifest schema_version must be 1",
        ));
    }
    if manifest
        .get("bundle_id")
        .and_then(Value::as_str)
        .is_none_or(str::is_empty)
    {
        return Err(error("invalid_content", "Manifest bundle_id is required"));
    }
    let manifest_files = manifest
        .get("files")
        .and_then(Value::as_array)
        .ok_or_else(|| error("invalid_content", "Manifest files must be an array"))?;
    let mut declared: BTreeMap<String, String> = BTreeMap::new();
    let mut findings: Vec<(String, String)> = Vec::new();
    for file in manifest_files {
        let fields: BTreeSet<&str> = file
            .as_object()
            .ok_or_else(|| error("invalid_content", "Manifest file must be an object"))?
            .iter()
            .map(|(key, _)| key.as_str())
            .collect();
        let allowed: BTreeSet<&str> = ["path", "sha256", "kind"].into_iter().collect();
        if fields != allowed {
            return Err(error(
                "invalid_content",
                "Manifest file has unknown or missing fields",
            ));
        }
        let kind = file
            .get("kind")
            .and_then(Value::as_str)
            .ok_or_else(|| error("invalid_content", "Invalid manifest file kind"))?;
        if ![
            "skill",
            "license",
            "reference",
            "asset",
            "script",
            "eval",
            "agent",
            "other",
        ]
        .contains(&kind)
        {
            return Err(error("invalid_content", "Invalid manifest file kind"));
        }
        let path = file
            .get("path")
            .and_then(Value::as_str)
            .filter(|p| !p.is_empty())
            .ok_or_else(|| error("invalid_content", "Invalid manifest file path"))?
            .to_owned();
        closeout::validate_relative(&path)?;
        let hash = file
            .get("sha256")
            .and_then(Value::as_str)
            .filter(|v| crate::run_state::is_hash(v))
            .ok_or_else(|| error("invalid_content", "Invalid manifest file hash"))?
            .to_owned();
        if declared.insert(path.clone(), hash).is_some() {
            findings.push((
                "duplicate_path".to_owned(),
                format!("Duplicate manifest path: {path}"),
            ));
        }
    }
    let actual_files: Vec<Value> = actual
        .get("files")
        .and_then(Value::as_array)
        .map(|files| files.to_vec())
        .unwrap_or_default();
    let mut actual_map: BTreeMap<String, String> = BTreeMap::new();
    for file in &actual_files {
        if let (Some(path), Some(hash)) = (
            file.get("path").and_then(Value::as_str),
            file.get("sha256").and_then(Value::as_str),
        ) {
            actual_map.insert(path.to_owned(), hash.to_owned());
        }
    }
    let mut missing = Vec::new();
    let mut changed = Vec::new();
    let mut extra = Vec::new();
    for (path, hash) in &declared {
        match actual_map.get(path) {
            None => missing.push(path.clone()),
            Some(actual_hash) if actual_hash != hash => changed.push(path.clone()),
            Some(_) => {}
        }
    }
    for path in actual_map.keys() {
        if !declared.contains_key(path) {
            extra.push(path.clone());
        }
    }
    for path in &missing {
        findings.push((
            "missing_file".to_owned(),
            format!("Manifest file is missing: {path}"),
        ));
    }
    for path in &changed {
        findings.push((
            "changed_file".to_owned(),
            format!("File hash differs: {path}"),
        ));
    }
    for path in &extra {
        findings.push((
            "extra_file".to_owned(),
            format!("File is not in the manifest: {path}"),
        ));
    }
    if let Some(declared_root) = manifest.get("root").and_then(Value::as_str)
        && declared_root != bundle
    {
        findings.push((
            "root_mismatch".to_owned(),
            format!("Manifest root `{declared_root}` differs from --bundle `{bundle}`"),
        ));
    }
    let skills = match manifest.get("skills") {
        None => &[][..],
        Some(Value::Array(items)) => items.as_slice(),
        Some(_) => {
            return Err(error("invalid_content", "Manifest skills must be an array"));
        }
    };
    for skill in skills {
        let fields: BTreeSet<&str> = skill
            .as_object()
            .ok_or_else(|| error("invalid_content", "Manifest skill must be an object"))?
            .iter()
            .map(|(key, _)| key.as_str())
            .collect();
        let allowed: BTreeSet<&str> = [
            "id",
            "path",
            "description",
            "version",
            "license",
            "resources",
        ]
        .into_iter()
        .collect();
        if !fields.is_subset(&allowed) || !fields.contains("id") || !fields.contains("path") {
            return Err(error(
                "invalid_content",
                "Manifest skill has unknown or missing fields",
            ));
        }
        for optional in ["description", "version", "license"] {
            if let Some(value) = skill.get(optional)
                && !matches!(value, Value::Null | Value::String(_))
            {
                return Err(error(
                    "invalid_content",
                    "Manifest skill metadata must be string or null",
                ));
            }
        }
        if let Some(resources) = skill.get("resources") {
            let items = resources
                .as_array()
                .ok_or_else(|| error("invalid_content", "Manifest resources must be an array"))?;
            if items.iter().any(|item| item.as_str().is_none()) {
                return Err(error(
                    "invalid_content",
                    "Manifest resources must contain strings",
                ));
            }
        }
        {
            let id = skill.get("id").and_then(Value::as_str).unwrap_or_default();
            let path = skill
                .get("path")
                .and_then(Value::as_str)
                .unwrap_or_default();
            let first = path.split('/').next().unwrap_or_default();
            if first != id {
                findings.push((
                    "skill_mismatch".to_owned(),
                    format!("Skill `{id}` path `{path}` is not in directory `{id}`"),
                ));
            }
        }
    }
    if let Some(items) = actual.get("findings").and_then(Value::as_array) {
        for item in items {
            let code = item
                .get("code")
                .and_then(Value::as_str)
                .unwrap_or("finding");
            let message = item.get("message").and_then(Value::as_str).unwrap_or("");
            findings.push((code.to_owned(), message.to_owned()));
        }
    }
    let finding_values: Vec<Value> = findings
        .iter()
        .map(|(code, message)| {
            object(vec![
                ("code", Value::string(code.clone())),
                ("message", Value::string(message.clone())),
            ])
        })
        .collect();
    let data = object(vec![
        ("schema_version", Value::uint(1)),
        (
            "bundle_id",
            actual.get("bundle_id").cloned().unwrap_or(Value::Null),
        ),
        ("root", Value::string(bundle)),
        (
            "missing",
            Value::Array(missing.iter().map(|p| Value::string(p.clone())).collect()),
        ),
        (
            "extra",
            Value::Array(extra.iter().map(|p| Value::string(p.clone())).collect()),
        ),
        (
            "changed",
            Value::Array(changed.iter().map(|p| Value::string(p.clone())).collect()),
        ),
        ("findings", Value::Array(finding_values)),
    ]);
    let messages = findings
        .iter()
        .map(|(code, message)| format!("{code}: {message}"))
        .collect();
    Ok((data, messages))
}
