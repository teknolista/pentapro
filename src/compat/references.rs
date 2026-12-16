//! Referenced-store index and working-set assembly for OpenSpec 2.3.0.
//!
//! The index is built read-only from the selected root's `references:`
//! declarations and the registered checkouts on this machine. No network or
//! clone is performed. Text/human rendering applies the I13-D-17 safety
//! divergence: sanitize first, then escape the instruction envelope tags.
//! JSON keeps the raw identifiers and diagnostics.

use crate::compat::{
    env::{self, Env, Platform},
    root::ResolvedRoot,
    store::{self, StoreRegistry, inspect::RegisteredInspection},
};
use serde::Serialize;
use std::{
    fs,
    path::{Path, PathBuf},
};

pub const MAX_RENDERED_INDEX_SIZE: usize = 50 * 1024;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Diagnostic {
    pub severity: &'static str,
    pub code: String,
    pub message: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub target: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fix: Option<String>,
}

impl Diagnostic {
    pub fn warning(
        code: impl Into<String>,
        message: impl Into<String>,
        fix: impl Into<String>,
    ) -> Self {
        Self {
            severity: "warning",
            code: code.into(),
            message: message.into(),
            target: Some("references".to_owned()),
            fix: Some(fix.into()),
        }
    }

    pub fn registry_unreadable() -> Self {
        Self::warning(
            "relationship_registry_unreadable",
            "The store registry is unreadable; reference health cannot be checked.",
            "Run: openspec store doctor",
        )
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ReferenceSpecEntry {
    pub id: String,
    pub summary: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ReferenceIndexEntry {
    pub store_id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub root: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub specs: Option<Vec<ReferenceSpecEntry>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fetch: Option<String>,
    pub status: Vec<Diagnostic>,
}

#[derive(Debug, Clone)]
pub struct RegistrySnapshot {
    pub registry: Option<StoreRegistry>,
    pub unreadable: bool,
}

pub fn registry_snapshot() -> RegistrySnapshot {
    let data_dir = env::global_data_dir(&Env::capture(), Platform::host());
    let Some(data_dir) = data_dir else {
        return RegistrySnapshot {
            registry: None,
            unreadable: false,
        };
    };
    let path = store::store_registry_path(&data_dir);
    match fs::metadata(&path) {
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            return RegistrySnapshot {
                registry: None,
                unreadable: false,
            };
        }
        Err(_) => {
            return RegistrySnapshot {
                registry: None,
                unreadable: true,
            };
        }
        Ok(metadata) if !metadata.is_file() => {
            return RegistrySnapshot {
                registry: None,
                unreadable: true,
            };
        }
        Ok(_) => {}
    }
    match store::read_store_registry(Some(&data_dir)) {
        Ok(Some(registry)) => RegistrySnapshot {
            registry: Some(registry),
            unreadable: false,
        },
        // An existing registry file that reads as absent was unreadable; a
        // missing file is handled above.
        Ok(None) | Err(_) => RegistrySnapshot {
            registry: None,
            unreadable: true,
        },
    }
}

fn shell_safe_remote(remote: &str) -> bool {
    !remote.starts_with('-')
        && remote
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || b"@:/._~+-".contains(&byte))
}

fn register_fix(id: &str, remote: Option<&str>) -> String {
    if let Some(remote) = remote.filter(|remote| shell_safe_remote(remote)) {
        let home = Env::capture().home.unwrap_or_default();
        let checkout = home.join("openspec").join(id);
        let quoted = if cfg!(target_os = "windows") {
            format!("\"{}\"", checkout.display())
        } else {
            format!("'{}'", checkout.display())
        };
        return format!(
            "git clone -- {remote} {quoted} && openspec store register {quoted} --id {id}"
        );
    }
    format!("Get a checkout from a teammate and run: openspec store register <path> --id {id}")
}

/// One tolerant first-Purpose-line extraction, fence-aware and tolerant of a
/// CommonMark closing hash run.
pub fn extract_first_purpose_line(markdown: &str) -> String {
    let mut in_purpose = false;
    let mut fence: Option<&str> = None;
    for line in markdown.split('\n') {
        let line = line.strip_suffix('\r').unwrap_or(line);
        let trimmed = line.trim_start();
        if let Some(marker) = trimmed
            .strip_prefix("```")
            .or_else(|| trimmed.strip_prefix("~~~"))
        {
            let kind = if trimmed.starts_with("```") {
                "```"
            } else {
                "~~~"
            };
            match fence {
                None => fence = Some(kind),
                Some(current) if current == kind && marker.is_empty() => fence = None,
                Some(_) => {}
            }
            continue;
        }
        if fence.is_some() {
            continue;
        }
        if let Some(title) = heading_title(line) {
            if in_purpose {
                return String::new();
            }
            in_purpose = title.eq_ignore_ascii_case("purpose");
            continue;
        }
        if in_purpose {
            let text = line.trim();
            if !text.is_empty() {
                return text.to_owned();
            }
        }
    }
    String::new()
}

fn heading_title(line: &str) -> Option<String> {
    let level = line.bytes().take_while(|byte| *byte == b'#').count();
    if level == 0 || level > 6 || line.len() == level {
        return None;
    }
    let rest = &line[level..];
    if !rest.starts_with([' ', '\t']) {
        return None;
    }
    let mut title = rest.trim().to_owned();
    let bytes = title.as_bytes();
    let mut end = bytes.len();
    while end > 0 && (bytes[end - 1] as char).is_whitespace() {
        end -= 1;
    }
    let hash_end = end;
    while end > 0 && bytes[end - 1] == b'#' {
        end -= 1;
    }
    if end == hash_end || end == 0 || !(bytes[end - 1] as char).is_whitespace() {
        title.truncate(hash_end);
        return Some(title.trim().to_owned());
    }
    title.truncate(end);
    Some(title.trim().to_owned())
}

fn collect_spec_entries(root: &Path) -> Vec<ReferenceSpecEntry> {
    let specs_root = root.join("openspec").join("specs");
    let mut files = Vec::new();
    collect_spec_files(&specs_root, &specs_root, &mut files);
    files.sort();
    files
        .into_iter()
        .map(|(id, path)| {
            let summary = fs::read_to_string(path)
                .ok()
                .map(|content| sanitize_inline(&extract_first_purpose_line(&content), 300))
                .unwrap_or_default();
            ReferenceSpecEntry { id, summary }
        })
        .collect()
}

fn collect_spec_files(root: &Path, directory: &Path, out: &mut Vec<(String, PathBuf)>) {
    let Ok(entries) = fs::read_dir(directory) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        let Ok(kind) = entry.file_type() else {
            continue;
        };
        if kind.is_dir() {
            collect_spec_files(root, &path, out);
        } else if kind.is_file()
            && entry.file_name() == "spec.md"
            && let Some(parent) = path.parent()
            && let Ok(relative) = parent.strip_prefix(root)
        {
            let id = relative
                .components()
                .map(|component| component.as_os_str().to_string_lossy())
                .collect::<Vec<_>>()
                .join("/");
            if !id.is_empty() {
                out.push((id, path));
            }
        }
    }
}

pub fn fetch_recipe(store_id: &str) -> String {
    format!("openspec show <spec-id> --type spec --store {store_id}")
}

fn canonical(path: &Path) -> PathBuf {
    fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf())
}

pub fn assemble(
    declarations: &[crate::compat::project_config::ReferenceDecl],
    resolved: &ResolvedRoot,
    snapshot: &RegistrySnapshot,
) -> Vec<ReferenceIndexEntry> {
    assemble_inner(declarations, resolved, snapshot, true)
}

/// Health-mode index used by `doctor`: no spec-file reads and no `specs` or
/// `fetch` fields on entries.
pub fn assemble_health(
    declarations: &[crate::compat::project_config::ReferenceDecl],
    resolved: &ResolvedRoot,
    snapshot: &RegistrySnapshot,
) -> Vec<ReferenceIndexEntry> {
    assemble_inner(declarations, resolved, snapshot, false)
}

fn assemble_inner(
    declarations: &[crate::compat::project_config::ReferenceDecl],
    resolved: &ResolvedRoot,
    snapshot: &RegistrySnapshot,
    include_specs: bool,
) -> Vec<ReferenceIndexEntry> {
    if declarations.is_empty() {
        return Vec::new();
    }
    let resolved_path = canonical(&resolved.path);
    let mut entries: Vec<ReferenceIndexEntry> = Vec::new();

    for declaration in declarations {
        let id = &declaration.id;
        if store::validate_store_id(id).is_err() {
            entries.push(ReferenceIndexEntry {
                store_id: id.clone(),
                root: None,
                specs: None,
                fetch: None,
                status: vec![Diagnostic::warning(
                    "reference_invalid_id",
                    format!("Reference '{id}' is not a valid store id."),
                    "Use kebab-case store ids in the references list.",
                )],
            });
            continue;
        }
        if resolved.store_id.as_deref() == Some(id.as_str()) {
            continue;
        }
        if snapshot.unreadable {
            entries.push(ReferenceIndexEntry {
                store_id: id.clone(),
                root: None,
                specs: None,
                fetch: None,
                status: vec![Diagnostic::warning(
                    "reference_registry_unreadable",
                    format!(
                        "Referenced store '{id}' cannot be checked: the store registry is unreadable."
                    ),
                    "Run: openspec store doctor",
                )],
            });
            continue;
        }
        let Some(backend) = snapshot
            .registry
            .as_ref()
            .and_then(|registry| registry.get(id))
        else {
            entries.push(ReferenceIndexEntry {
                store_id: id.clone(),
                root: None,
                specs: None,
                fetch: None,
                status: vec![Diagnostic::warning(
                    "reference_unresolved",
                    format!("Referenced store '{id}' is not registered on this machine."),
                    register_fix(id, declaration.remote.as_deref()),
                )],
            });
            continue;
        };
        let store_root = backend.local_path().as_ref();
        let inspection = store::inspect::inspect_registered_store(id, store_root);
        let root = match inspection {
            RegisteredInspection::Ok(root) => root,
            RegisteredInspection::MetadataError(error) => {
                entries.push(ReferenceIndexEntry {
                    store_id: id.clone(),
                    root: None,
                    specs: None,
                    fetch: None,
                    status: vec![Diagnostic::warning(
                        "reference_root_unhealthy",
                        format!(
                            "Referenced store '{id}' is registered but not usable ({}).",
                            error.message
                        ),
                        format!("Run: openspec store doctor {id}"),
                    )],
                });
                continue;
            }
            RegisteredInspection::MetadataMissing(_) => {
                entries.push(ReferenceIndexEntry {
                    store_id: id.clone(),
                    root: None,
                    specs: None,
                    fetch: None,
                    status: vec![Diagnostic::warning(
                        "reference_root_unhealthy",
                        format!("Referenced store '{id}' is registered but not usable."),
                        format!("Run: openspec store doctor {id}"),
                    )],
                });
                continue;
            }
            RegisteredInspection::MetadataIdMismatch(actual) => {
                entries.push(ReferenceIndexEntry {
                    store_id: id.clone(),
                    root: None,
                    specs: None,
                    fetch: None,
                    status: vec![Diagnostic::warning(
                        "reference_root_unhealthy",
                        format!(
                            "Referenced store '{id}' is registered but not usable (store metadata names '{actual}')."
                        ),
                        format!("Run: openspec store doctor {id}"),
                    )],
                });
                continue;
            }
            RegisteredInspection::UnhealthyRoot(problem) => {
                entries.push(ReferenceIndexEntry {
                    store_id: id.clone(),
                    root: None,
                    specs: None,
                    fetch: None,
                    status: vec![Diagnostic::warning(
                        "reference_root_unhealthy",
                        format!(
                            "Referenced store '{id}' is registered but not usable ({problem})."
                        ),
                        format!("Run: openspec store doctor {id}"),
                    )],
                });
                continue;
            }
        };
        if canonical(&root) == resolved_path {
            continue;
        }
        if !include_specs {
            entries.push(ReferenceIndexEntry {
                store_id: id.clone(),
                root: Some(root.display().to_string()),
                specs: None,
                fetch: None,
                status: Vec::new(),
            });
            continue;
        }
        let specs = collect_spec_entries(&root);
        let entry = ReferenceIndexEntry {
            store_id: id.clone(),
            root: Some(root.display().to_string()),
            specs: Some(specs.clone()),
            fetch: Some(fetch_recipe(id)),
            status: Vec::new(),
        };
        entries.push(entry);
        let last = entries.len() - 1;
        if rendered_size(&entries) > MAX_RENDERED_INDEX_SIZE {
            let mut low = 0usize;
            let mut high = specs.len();
            while low < high {
                let mid = (low + high).div_ceil(2);
                entries[last].specs = Some(specs[..mid].to_vec());
                if rendered_size(&entries) > MAX_RENDERED_INDEX_SIZE {
                    high = mid - 1;
                } else {
                    low = mid;
                }
            }
            entries[last].specs = Some(specs[..low].to_vec());
            entries[last].status.push(Diagnostic::warning(
                "reference_index_truncated",
                format!(
                    "Referenced store '{id}' index truncated at the 50KB budget ({} of {} specs listed).",
                    low,
                    specs.len()
                ),
                format!("List the rest directly: openspec list --specs --store {id}"),
            ));
        }
    }

    entries
}

fn rendered_size(entries: &[ReferenceIndexEntry]) -> usize {
    render_block(entries).len()
}

/// Artifact-instructions XML block.
pub fn render_block(entries: &[ReferenceIndexEntry]) -> String {
    let mut lines = vec![
        "<referenced_stores>".to_owned(),
        "<!-- Read-only upstream context. Fetch what you need; cite what you use. -->".to_owned(),
    ];
    for entry in entries {
        lines.extend(entry_lines(entry));
    }
    lines.push("</referenced_stores>".to_owned());
    lines.join("\n")
}

/// Apply-instructions Markdown section.
pub fn render_section(entries: &[ReferenceIndexEntry]) -> String {
    let mut lines = vec![
        "### Referenced Stores".to_owned(),
        String::new(),
        "Read-only upstream context. Fetch what you need; cite what you use.".to_owned(),
        String::new(),
    ];
    for entry in entries {
        lines.extend(entry_lines(entry));
    }
    lines.join("\n")
}

fn safe(value: &str) -> String {
    crate::compat::project_config::escape_envelope_tags(&sanitize_inline(value, usize::MAX))
}

fn entry_lines(entry: &ReferenceIndexEntry) -> Vec<String> {
    let mut lines = Vec::new();
    let store_id = safe(&entry.store_id);
    if let Some(root) = &entry.root {
        lines.push(format!("Store {store_id} ({}):", safe(root)));
        for spec in entry.specs.as_deref().unwrap_or(&[]) {
            let id = safe(&sanitize_inline(&spec.id, 100));
            if spec.summary.is_empty() {
                lines.push(format!("  - {id}"));
            } else {
                lines.push(format!("  - {id}: {}", safe(&spec.summary)));
            }
        }
        if let Some(fetch) = &entry.fetch {
            lines.push(format!("  Fetch: {fetch}"));
        }
        for diagnostic in &entry.status {
            lines.push(format!("  Note: {}", safe(&diagnostic.message)));
            if let Some(fix) = &diagnostic.fix {
                lines.push(format!("  Fix: {}", safe(fix)));
            }
        }
    } else {
        for diagnostic in &entry.status {
            lines.push(format!("Store {store_id}: {}", safe(&diagnostic.message)));
            if let Some(fix) = &diagnostic.fix {
                lines.push(format!("  Fix: {}", safe(fix)));
            }
        }
    }
    lines
}

/// Flatten control characters/newlines to one line, then cap when requested.
pub fn sanitize_inline(value: &str, max_length: usize) -> String {
    crate::compat::project_config::sanitize_inline(value, max_length)
}
