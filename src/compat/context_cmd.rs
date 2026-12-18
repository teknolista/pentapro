//! OpenSpec-compatible `context` and `doctor` commands.
//!
//! `context` returns the 2.3.0 working set (root + referenced-store members).
//! `context --code-workspace` intentionally refuses targets outside the
//! selected root (I9-R22), which is a documented safety divergence from the
//! pinned oracle that accepts an absolute outside path. `doctor` keeps the I9
//! behavior; reference-driven health remains the recorded I13-D-13 divergence.

use crate::compat::{
    diagnostic::StatusEntry,
    presets::{self, PresetError},
    project_config::{self, print_warnings},
    references::{self, Diagnostic, ReferenceIndexEntry},
    root,
};
use serde::Serialize;
use std::{
    fs,
    path::{Path, PathBuf},
};

#[derive(Serialize)]
struct RootOut<'a> {
    path: &'a Path,
    source: &'a str,
    #[serde(skip_serializing_if = "Option::is_none")]
    store_id: Option<&'a str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    binding: Option<&'a Path>,
    role: &'static str,
}

#[derive(Serialize)]
struct MemberOut {
    role: &'static str,
    id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    path: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    fetch: Option<String>,
    status: Vec<Diagnostic>,
}

#[derive(Serialize)]
struct ContextOut<'a> {
    root: Option<RootOut<'a>>,
    members: Vec<MemberOut>,
    status: Vec<Diagnostic>,
}

#[derive(Serialize)]
struct DoctorRoot<'a> {
    path: &'a Path,
    source: &'a str,
    #[serde(skip_serializing_if = "Option::is_none")]
    store_id: Option<&'a str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    binding: Option<&'a Path>,
    healthy: bool,
    status: Vec<Diagnostic>,
}

#[derive(Serialize)]
struct DoctorFailure {
    root: Option<()>,
    store: Option<()>,
    references: Vec<serde_json::Value>,
    status: Vec<StatusEntry>,
}

#[derive(Serialize)]
struct ContextFailure<'a> {
    root: Option<root::RootJson<'a>>,
    members: Vec<MemberOut>,
    status: Vec<StatusEntry>,
}

#[derive(Serialize, Clone)]
struct DoctorStoreMetadata {
    present: bool,
    valid: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    remote: Option<String>,
}

#[derive(Serialize, Clone)]
struct DoctorDrift {
    behind: u64,
    ahead: u64,
}

#[derive(Serialize, Clone)]
struct DoctorStore {
    id: String,
    metadata: DoctorStoreMetadata,
    #[serde(skip_serializing_if = "Option::is_none")]
    origin_url: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    drift: Option<DoctorDrift>,
    status: Vec<Diagnostic>,
}

#[derive(Serialize)]
struct DoctorHealth<'a> {
    root: DoctorRoot<'a>,
    store: Option<DoctorStore>,
    references: Vec<ReferenceIndexEntry>,
    status: Vec<Diagnostic>,
}

struct Common {
    json: bool,
    store: Option<String>,
    store_path: Option<String>,
}

fn status_value(error: &PresetError) -> StatusEntry {
    error.diagnostic()
}

fn root_error_value(error: &root::RootError) -> StatusEntry {
    root::root_error_entry(error)
}

pub fn cli_context(args: &[String]) -> i32 {
    let mut common = Common {
        json: false,
        store: None,
        store_path: None,
    };
    let mut workspace: Option<String> = None;
    let mut force = false;
    let mut index = 0;
    while index < args.len() {
        match args[index].as_str() {
            "--json" => common.json = true,
            "--force" => force = true,
            "--code-workspace" => {
                if index + 1 >= args.len() {
                    eprintln!("error: option '--code-workspace <path>' argument missing");
                    return 1;
                }
                workspace = Some(args[index + 1].clone());
                index += 1;
            }
            value if value.starts_with("--code-workspace=") => {
                workspace = Some(value["--code-workspace=".len()..].to_owned());
            }
            "--store" => {
                if index + 1 >= args.len() {
                    eprintln!("error: option '--store <id>' argument missing");
                    return 1;
                }
                common.store = Some(args[index + 1].clone());
                index += 1;
            }
            "--store-path" => {
                if index + 1 >= args.len() {
                    eprintln!("error: option '--store-path <path>' argument missing");
                    return 1;
                }
                common.store_path = Some(args[index + 1].clone());
                index += 1;
            }
            "-h" | "--help" => {
                println!(
                    "Usage: pentapro compat openspec context [--json] [--code-workspace <path>] [--force]"
                );
                return 0;
            }
            other => {
                eprintln!("error: unexpected argument '{other}'");
                return 1;
            }
        }
        index += 1;
    }
    crate::compat::telemetry::begin_action("context", common.json);
    let cwd = match std::env::current_dir() {
        Ok(cwd) => cwd,
        Err(_) => return 2,
    };
    let context = root::Context::host();
    let selector = root::Selector {
        store: common.store.clone(),
        store_path: common.store_path.clone(),
    };
    let resolved = match root::resolve(&selector, &cwd, false, &context) {
        Ok(resolved) => resolved,
        Err(error) => {
            if common.json {
                println!(
                    "{}",
                    serde_json::to_string_pretty(&ContextFailure {
                        root: None,
                        members: Vec::new(),
                        status: vec![root_error_value(&error)],
                    })
                    .expect("context failure serializes")
                );
            } else {
                eprintln!("Error: {}", error.message);
                if !error.fix.is_empty() {
                    eprintln!("Fix: {}", error.fix);
                }
            }
            return 1;
        }
    };
    root::emit_banner(&resolved, common.json);
    if let Err(error) = presets::prepare_for_root(&resolved, &cwd, common.json) {
        if common.json {
            println!(
                "{}",
                serde_json::to_string_pretty(&ContextFailure {
                    root: Some(root::RootJson::of(&resolved)),
                    members: Vec::new(),
                    status: vec![status_value(&error)],
                })
                .expect("context failure serializes")
            );
        } else {
            eprintln!("Error: {}", error.message);
            if let Some(fix) = &error.fix {
                eprintln!("Fix: {fix}");
            }
        }
        return 1;
    }

    let config = project_config::read_config(&resolved.path);
    print_warnings(&config.warnings);
    let snapshot = references::registry_snapshot();
    let entries = references::assemble(&config.config.references, &resolved, &snapshot);
    let declared_count = config.config.references.len();
    let mut members = Vec::new();
    for entry in &entries {
        members.push(member_from_entry(entry));
    }
    let mut status = Vec::new();
    if snapshot.unreadable {
        status.push(Diagnostic::registry_unreadable());
    }

    if common.json {
        println!(
            "{}",
            serde_json::to_string_pretty(&ContextOut {
                root: Some(root_out(&resolved)),
                members,
                status,
            })
            .expect("context serializes")
        );
    } else {
        print_human(&resolved, &entries, declared_count, &status);
    }

    let Some(workspace) = workspace else {
        return 0;
    };
    let requested = if Path::new(&workspace).is_absolute() {
        PathBuf::from(&workspace)
    } else {
        cwd.join(&workspace)
    };
    let path = root::resolve_lexical(&requested);
    let root_path = fs::canonicalize(&resolved.path).unwrap_or_else(|_| resolved.path.clone());
    let parent_escape = {
        let mut ancestor = path.parent();
        loop {
            match ancestor {
                Some(parent) if parent.exists() => {
                    break fs::canonicalize(parent)
                        .map(|canonical| !canonical.starts_with(&root_path))
                        .unwrap_or(true);
                }
                Some(parent) => ancestor = parent.parent(),
                None => break false,
            }
        }
    };
    if !path.starts_with(&root_path) || parent_escape {
        eprintln!(
            "\u{1b}[31m\u{2716}\u{1b}[39m Error: --code-workspace must be inside the OpenSpec root: {}",
            path.display()
        );
        return 1;
    }
    if path.exists() && !force {
        eprintln!("Error: Refusing to overwrite {}.", path.display());
        eprintln!("Fix: Pass --force to overwrite, or choose a different path.");
        return 1;
    }
    if fs::symlink_metadata(&path).is_ok_and(|metadata| metadata.file_type().is_symlink()) {
        eprintln!(
            "\u{1b}[31m\u{2716}\u{1b}[39m Error: --code-workspace target is a symbolic link: {}",
            path.display()
        );
        return 1;
    }
    if let Some(parent) = path.parent()
        && let Err(error) = fs::create_dir_all(parent)
    {
        eprintln!("Error: cannot create {}: {error}", parent.display());
        return 1;
    }
    let name = root_label(&resolved);
    let mut folders = vec![serde_json::json!({
        "name": name,
        "path": resolved.path.display().to_string()
    })];
    let mut available = 1usize;
    let mut skipped = Vec::new();
    for entry in &entries {
        if entry.root.is_some() && entry.status.is_empty() {
            folders.push(serde_json::json!({
                "name": format!("ref:{}", entry.store_id),
                "path": entry.root.clone().unwrap_or_default()
            }));
            available += 1;
        } else {
            skipped.push(entry.store_id.clone());
        }
    }
    let body = serde_json::json!({ "folders": folders });
    let text = serde_json::to_string_pretty(&body).unwrap();
    if let Err(error) = fs::write(&path, format!("{text}\n")) {
        eprintln!("Error: cannot write {}: {error}", path.display());
        return 1;
    }
    if skipped.is_empty() {
        eprintln!("Wrote {} ({available} folders)", path.display());
    } else {
        eprintln!(
            "Wrote {} ({available} folders; not available: {})",
            path.display(),
            skipped.join(", ")
        );
    }
    0
}

fn root_out(resolved: &root::ResolvedRoot) -> RootOut<'_> {
    RootOut {
        path: &resolved.path,
        source: resolved.source.as_str(),
        store_id: resolved.store_id.as_deref(),
        binding: resolved.binding.as_deref(),
        role: "openspec_root",
    }
}

fn member_from_entry(entry: &ReferenceIndexEntry) -> MemberOut {
    MemberOut {
        role: "referenced_store",
        id: entry.store_id.clone(),
        path: entry.root.clone(),
        fetch: if entry.root.is_some() && entry.status.is_empty() {
            entry.fetch.clone()
        } else {
            None
        },
        status: entry.status.clone(),
    }
}

fn root_label(resolved: &root::ResolvedRoot) -> String {
    resolved.store_id.clone().unwrap_or_else(|| {
        resolved
            .path
            .file_name()
            .map(|name| name.to_string_lossy().into_owned())
            .unwrap_or_else(|| resolved.path.display().to_string())
    })
}

fn safe(value: &str) -> String {
    project_config::escape_envelope_tags(&project_config::sanitize_inline(value, usize::MAX))
}

fn print_human(
    resolved: &root::ResolvedRoot,
    entries: &[ReferenceIndexEntry],
    declared_count: usize,
    status: &[Diagnostic],
) {
    let label = safe(&root_label(resolved));
    println!(
        "Working context for {label} ({})",
        safe(&resolved.path.display().to_string())
    );
    println!();
    println!("OpenSpec root");
    println!("  {label}  {}", safe(&resolved.path.display().to_string()));

    let available: Vec<&ReferenceIndexEntry> = entries
        .iter()
        .filter(|entry| entry.root.is_some() && entry.status.is_empty())
        .collect();
    let unavailable: Vec<&ReferenceIndexEntry> = entries
        .iter()
        .filter(|entry| !(entry.root.is_some() && entry.status.is_empty()))
        .collect();

    if !available.is_empty() {
        println!();
        println!("Referenced stores");
        for entry in available {
            let id = safe(&entry.store_id);
            println!("  {id}  {}", safe(entry.root.as_deref().unwrap_or("")));
            if let Some(fetch) = &entry.fetch {
                println!("    Fetch: {fetch}");
            }
        }
    }

    if entries.is_empty() {
        println!();
        println!(
            "{}",
            if declared_count > 0 {
                "Declared references all resolve to this root; the working set is this root alone."
            } else {
                "No references declared; the working set is this root alone."
            }
        );
    }

    if !unavailable.is_empty() || !status.is_empty() {
        println!();
        println!("Not available on this machine");
        for entry in unavailable {
            if entry.status.is_empty() {
                println!("  - {}", safe(&entry.store_id));
                continue;
            }
            for diagnostic in &entry.status {
                println!(
                    "  - {}: {}",
                    safe(&entry.store_id),
                    safe(&diagnostic.message)
                );
                if let Some(fix) = &diagnostic.fix {
                    println!("    Fix: {}", safe(fix));
                }
            }
        }
        for diagnostic in status {
            println!("  Note: {}", safe(&diagnostic.message));
            if let Some(fix) = &diagnostic.fix {
                println!("    Fix: {}", safe(fix));
            }
        }
    }
}

pub fn cli_doctor(args: &[String]) -> i32 {
    let mut common = Common {
        json: false,
        store: None,
        store_path: None,
    };
    let mut index = 0;
    while index < args.len() {
        match args[index].as_str() {
            "--json" => common.json = true,
            "--store" => {
                if index + 1 >= args.len() {
                    eprintln!("error: option '--store <id>' argument missing");
                    return 1;
                }
                common.store = Some(args[index + 1].clone());
                index += 1;
            }
            "--store-path" => {
                if index + 1 >= args.len() {
                    eprintln!("error: option '--store-path <path>' argument missing");
                    return 1;
                }
                common.store_path = Some(args[index + 1].clone());
                index += 1;
            }
            "-h" | "--help" => {
                println!(
                    "Usage: pentapro compat openspec doctor [--json] [--store <id>] [--store-path <path>]"
                );
                return 0;
            }
            other => {
                eprintln!("error: unexpected argument '{other}'");
                return 1;
            }
        }
        index += 1;
    }
    crate::compat::telemetry::begin_action("doctor", common.json);
    let cwd = match std::env::current_dir() {
        Ok(cwd) => cwd,
        Err(_) => return 2,
    };
    let context = root::Context::host();
    let selector = root::Selector {
        store: common.store.clone(),
        store_path: common.store_path.clone(),
    };
    let resolved = match root::resolve(&selector, &cwd, false, &context) {
        Ok(resolved) => resolved,
        Err(error) => {
            if common.json {
                println!(
                    "{}",
                    serde_json::to_string_pretty(&DoctorFailure {
                        root: None,
                        store: None,
                        references: Vec::new(),
                        status: vec![root_error_value(&error)],
                    })
                    .expect("doctor failure serializes")
                );
            } else {
                eprintln!("Error: {}", error.message);
                if !error.fix.is_empty() {
                    eprintln!("Fix: {}", error.fix);
                }
            }
            return 1;
        }
    };
    root::emit_banner(&resolved, common.json);

    let inspection = crate::compat::store::inspect::inspect_openspec_root(&resolved.path);
    let healthy = inspection.healthy;
    let root_status: Vec<Diagnostic> = inspection
        .status
        .iter()
        .map(root_status_to_doctor)
        .collect();

    let snapshot = references::registry_snapshot();
    let config = project_config::read_config(&resolved.path);
    let declared_count = config.config.references.len();
    let entries = references::assemble_health(&config.config.references, &resolved, &snapshot);

    let mut top_status: Vec<Diagnostic> = Vec::new();
    if snapshot.unreadable {
        top_status.push(doctor_warning(
            "relationship_registry_unreadable",
            "relationships",
            "The store registry is unreadable; reference health cannot be checked.",
            "Run: openspec store doctor",
        ));
    }
    if resolved.source == root::RootSource::Nearest {
        let facts = root::pointer_root_facts(&resolved.path);
        if facts.has_planning_shape {
            let file = facts
                .pointer
                .file_path
                .as_deref()
                .unwrap_or_else(|| Path::new("openspec/config.yaml"));
            if let Some(value) = &facts.pointer.value {
                top_status.push(doctor_warning(
                    "root_pointer_ignored",
                    "relationships",
                    format!(
                        "{} declares store '{}', but this directory is a real OpenSpec root; the declaration is ignored.",
                        file.display(),
                        value
                    ),
                    &format!(
                        "Remove the store: line from {}, or move the planning files into the store.",
                        file.display()
                    ),
                ));
            } else if let Some(reason) = facts.pointer.malformed {
                let problem = root::store_pointer_problem(reason);
                top_status.push(doctor_warning(
                    "root_pointer_invalid",
                    "relationships",
                    format!(
                        "{} declares a store: pointer that cannot be used ({}).",
                        file.display(),
                        problem
                    ),
                    &format!("Fix or remove the store: line in {}.", file.display()),
                ));
            }
        }
    }
    if resolved.source == root::RootSource::Declared
        && let Some(pointer_root) =
            crate::compat::integrations::pointer::find_repo_planning_root(&cwd)
    {
        let pointer_read = project_config::read_config(&pointer_root);
        if !pointer_read.config.references.is_empty() {
            let file = doctor_config_path(&pointer_root);
            top_status.push(doctor_warning(
                "pointer_declarations_inert",
                "relationships",
                format!(
                    "{} declares references, but commands read the resolved store's config — these declarations are inert.",
                    file.display()
                ),
                "Move the references declarations into the store's openspec/config.yaml.",
            ));
        }
    }

    let store = resolved.store_id.as_deref().map(|store_id| {
        let metadata = crate::compat::store::read_optional_store_metadata(&resolved.path);
        let (present, valid, remote) = match metadata {
            Ok(Some(metadata)) => (
                true,
                true,
                metadata.remote().map(str::to_owned),
            ),
            _ => (false, false, None),
        };
        let is_repo = crate::compat::git::is_git_repository_at_root(&resolved.path);
        let origin_url = is_repo
            .then(|| crate::compat::git::origin_url(&resolved.path))
            .flatten();
        let drift = is_repo
            .then(|| crate::compat::git::tracking_drift(&resolved.path))
            .flatten()
            .map(|(behind, ahead)| DoctorDrift { behind, ahead });
        let mut store_status = Vec::new();
        if let (Some(canonical), Some(origin)) = (remote.as_deref(), origin_url.as_deref())
            && canonical != origin
        {
            store_status.push(doctor_info(
                "store_remote_divergence",
                "store.metadata",
                format!(
                    "The store.yaml remote ({}) differs from the checkout's origin ({}).",
                    project_config::sanitize_inline(canonical, 200),
                    project_config::sanitize_inline(origin, 200)
                ),
            ));
        }
        if let Some(drift) = &drift
            && drift.behind > 0
        {
            let message = if drift.ahead > 0 {
                format!(
                    "This store checkout has diverged from its upstream tracking branch ({} behind, {} ahead); teammates on newer commits may resolve different specs.",
                    drift.behind, drift.ahead
                )
            } else {
                format!(
                    "This store checkout is {} commit{} behind its upstream tracking branch; teammates on newer commits may resolve different specs.",
                    drift.behind,
                    if drift.behind == 1 { "" } else { "s" }
                )
            };
            store_status.push(doctor_info(
                "store_checkout_drift",
                "store.git",
                message,
            ));
        }
        DoctorStore {
            id: store_id.to_owned(),
            metadata: DoctorStoreMetadata {
                present,
                valid,
                remote,
            },
            origin_url,
            drift,
            status: store_status,
        }
    });

    if common.json {
        let doctor_root = DoctorRoot {
            path: &resolved.path,
            source: resolved.source.as_str(),
            store_id: resolved.store_id.as_deref(),
            binding: resolved.binding.as_deref(),
            healthy,
            status: root_status.clone(),
        };
        println!(
            "{}",
            serde_json::to_string_pretty(&DoctorHealth {
                root: doctor_root,
                store: store.clone(),
                references: entries.clone(),
                status: top_status.clone(),
            })
            .expect("doctor serializes")
        );
    } else {
        print_doctor_human(
            &resolved,
            healthy,
            &root_status,
            store.as_ref(),
            &entries,
            declared_count,
            &top_status,
        );
    }
    0
}

fn root_status_to_doctor(diagnostic: &crate::compat::diagnostic::Diagnostic) -> Diagnostic {
    use crate::compat::diagnostic::Severity;
    Diagnostic {
        severity: match diagnostic.severity {
            Severity::Error => "error",
            Severity::Warning => "warning",
            Severity::Info => "info",
        },
        code: diagnostic.code.to_owned(),
        message: diagnostic.message.clone(),
        target: diagnostic.target.map(str::to_owned),
        fix: diagnostic.fix.clone(),
    }
}

fn doctor_warning(code: &str, target: &str, message: impl Into<String>, fix: &str) -> Diagnostic {
    Diagnostic {
        severity: "warning",
        code: code.to_owned(),
        message: message.into(),
        target: Some(target.to_owned()),
        fix: Some(fix.to_owned()),
    }
}

fn doctor_info(code: &str, target: &str, message: impl Into<String>) -> Diagnostic {
    Diagnostic {
        severity: "info",
        code: code.to_owned(),
        message: message.into(),
        target: Some(target.to_owned()),
        fix: None,
    }
}

fn doctor_config_path(project_root: &Path) -> PathBuf {
    let yaml = project_root.join("openspec/config.yaml");
    if yaml.exists() {
        return yaml;
    }
    let yml = project_root.join("openspec/config.yml");
    if yml.exists() {
        return yml;
    }
    yaml
}

fn print_doctor_human(
    resolved: &root::ResolvedRoot,
    healthy: bool,
    root_status: &[Diagnostic],
    store: Option<&DoctorStore>,
    references: &[ReferenceIndexEntry],
    declared_count: usize,
    top_status: &[Diagnostic],
) {
    println!("Doctor");
    println!();
    println!("Root");
    println!("  Location: {}", resolved.path.display());
    println!(
        "  OpenSpec root: {}",
        if healthy { "ok" } else { "unhealthy" }
    );
    if let Some(store) = store {
        println!(
            "  Store: {} (metadata {})",
            store.id,
            if store.metadata.valid {
                "ok"
            } else {
                "invalid"
            }
        );
    }
    if let Some(binding) = &resolved.binding {
        println!("  Bound checkout: {}", resolved.path.display());
        println!("  Binding file: {}", binding.display());
    }
    for diagnostic in root_status
        .iter()
        .chain(store.map(|store| store.status.as_slice()).unwrap_or(&[]))
    {
        println!("  - {}", diagnostic.message);
        if let Some(fix) = &diagnostic.fix {
            println!("    Fix: {fix}");
        }
    }
    println!();
    println!("References");
    if references.is_empty() {
        println!(
            "  {}",
            if declared_count > 0 {
                "(declared references all resolve to this root)"
            } else {
                "(none declared)"
            }
        );
    } else {
        for entry in references {
            if entry.status.is_empty() {
                let suffix = entry
                    .root
                    .as_ref()
                    .map(|root| format!(" ({root})"))
                    .unwrap_or_default();
                println!("  - {}: ok{suffix}", entry.store_id);
            } else {
                for diagnostic in &entry.status {
                    println!("  - {}: {}", entry.store_id, diagnostic.message);
                    if let Some(fix) = &diagnostic.fix {
                        println!("    Fix: {fix}");
                    }
                }
            }
        }
    }
    for diagnostic in top_status {
        println!();
        println!("Note: {}", diagnostic.message);
        if let Some(fix) = &diagnostic.fix {
            println!("Fix: {fix}");
        }
    }
}
