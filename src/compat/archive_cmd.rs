//! OpenSpec-compatible `archive` command (I9 S3).
//!
//! Captured from the pinned oracle: archive validates the change, applies its
//! delta specs to the main specs, moves the change to
//! `openspec/changes/archive/YYYY-MM-DD-<name>` and reports per-operation
//! totals. Delta application is computed in memory before any write so a
//! failed operation leaves both the change and the main specs unchanged.

use crate::{
    compat::{
        delta,
        diagnostic::{StatusEntry, StatusPayload},
        list_cmd,
        presets::{self, PresetError},
        root, txn, validate_cmd, view,
    },
    spec_parser::Requirement,
};
use serde::Serialize;
use std::{
    fs,
    io::{self, Read, Write},
    path::{Path, PathBuf},
};

#[derive(Serialize)]
struct ArchiveInfo {
    change: String,
    #[serde(rename = "archivedAs")]
    archived_as: String,
    path: String,
    #[serde(rename = "specsUpdated")]
    specs_updated: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    totals: Option<Totals>,
}

#[derive(Serialize, Default, Clone, Copy)]
struct Totals {
    added: usize,
    modified: usize,
    removed: usize,
    renamed: usize,
}

#[derive(Serialize)]
struct RootOut<'a> {
    path: &'a Path,
    source: &'a str,
    #[serde(skip_serializing_if = "Option::is_none")]
    store_id: Option<&'a str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    binding: Option<&'a Path>,
}

#[derive(Serialize)]
struct Status<'a> {
    severity: &'a str,
    code: &'a str,
    message: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    target: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    fix: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    recovery: Option<&'static str>,
}

#[derive(Serialize)]
struct Output<'a> {
    archive: Option<ArchiveInfo>,
    #[serde(skip_serializing_if = "Option::is_none")]
    root: Option<RootOut<'a>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    status: Option<Vec<Status<'a>>>,
}

struct Options {
    name: Option<String>,
    yes: bool,
    skip_specs: bool,
    no_validate: bool,
    json: bool,
    store: Option<String>,
    store_path: Option<String>,
}

pub fn cli(args: &[String]) -> i32 {
    let options = match parse(args) {
        Ok(options) => options,
        Err(code) => return code,
    };
    crate::compat::telemetry::begin_action("archive", options.json);
    let cwd = match std::env::current_dir() {
        Ok(cwd) => cwd,
        Err(_) => return 2,
    };
    let context = root::Context::host();
    let selector = root::Selector {
        store: options.store.clone(),
        store_path: options.store_path.clone(),
    };
    let resolved = match root::resolve(&selector, &cwd, true, &context) {
        Ok(resolved) => resolved,
        Err(error) => {
            return fail_no_root(&options, &error);
        }
    };
    root::emit_banner(&resolved, options.json);
    if let Err(error) = presets::prepare_for_root(&resolved, &cwd, options.json) {
        return fail_preset(&options, &resolved, &error);
    }
    let Some(name) = options.name.as_deref() else {
        return fail(
            &options,
            &resolved,
            "archive_error",
            "Missing change name.",
            None,
        );
    };
    let change_dir = resolved.path.join("openspec/changes").join(name);
    let change_exists = name != "archive"
        && !name.starts_with('.')
        && fs::symlink_metadata(&change_dir)
            .map(|metadata| metadata.file_type().is_dir())
            .unwrap_or(false);
    if !change_exists {
        let available = available_changes(&resolved.path);
        let message = format!(
            "Change '{name}' not found. Available changes: {}",
            if available.is_empty() {
                "(none)".to_owned()
            } else {
                available.join(", ")
            }
        );
        return fail(&options, &resolved, "change_not_found", &message, None);
    }
    if let Err(error) = presets::load_change_preset(&change_dir, &resolved.path) {
        return fail_preset(&options, &resolved, &error);
    }
    if !options.no_validate {
        let result = validate_cmd::validate_change(&resolved.path, name);
        if !result.valid {
            for issue in &result.issues {
                eprintln!(
                    "{} [{}] {}: {}",
                    if issue.level == "ERROR" { "✗" } else { "ℹ" },
                    issue.level,
                    issue.path,
                    issue.message
                );
            }
            return fail(
                &options,
                &resolved,
                "validation_failed",
                &format!("Change '{name}' is not valid."),
                None,
            );
        }
    }
    let _lock = match txn::Lock::acquire(&resolved.path) {
        Ok(lock) => lock,
        Err(message) => {
            return fail(
                &options,
                &resolved,
                "locked",
                &message,
                Some("Inspect the lock owner before removing it."),
            );
        }
    };
    let change = delta::load(&change_dir).unwrap_or(delta::Change { deltas: vec![] });
    let (completed, total) = view::task_progress_counts(&change_dir, &resolved.path);
    let warnings = proposal_warnings(&change_dir);
    if !options.json {
        if !options.json && options.no_validate {
            println!();
            println!("⚠️  WARNING: Skipping validation may archive invalid specs.");
            println!("[{}] Validation skipped for change: {name}", now_iso());
            println!("Affected files: {}", change_dir.display());
        }
        if !warnings.is_empty() && !options.no_validate {
            println!();
            println!("Proposal warnings in proposal.md (non-blocking):");
            for warning in &warnings {
                println!("  ⚠ {warning}");
            }
        }
        let status = if total == 0 {
            "No tasks".to_owned()
        } else if completed >= total {
            "✓ Complete".to_owned()
        } else {
            format!("{completed}/{total} tasks")
        };
        println!("Task status: {status}");
        if completed < total {
            println!(
                "Warning: {} incomplete task(s) found. Continuing due to --yes flag.",
                total - completed
            );
        }
    }
    let archived_as = format!("{}-{name}", list_cmd::date_utc());
    let destination = resolved
        .path
        .join("openspec/changes/archive")
        .join(&archived_as);
    if destination.exists() {
        return fail(
            &options,
            &resolved,
            "archive_failed",
            &format!("Archive '{archived_as}' already exists."),
            None,
        );
    }
    if !options.skip_specs {
        let plans = plan_specs(&resolved.path, &change.deltas);
        if !options.json {
            println!();
            println!("Specs to update:");
            for (spec, kind) in &plans {
                println!("  {spec}: {kind}");
            }
        }
        if !options.yes {
            let count = plans.len();
            return confirmation(&options, &resolved, count, name);
        }
    } else if !options.json {
        println!("Skipping spec updates (--skip-specs flag provided).");
        if !options.yes {
            // The oracle archives without applying specs and without prompting.
        }
    }
    let staged = if options.skip_specs {
        None
    } else {
        match apply_deltas(
            &resolved.path,
            &change.deltas,
            name,
            retire_capabilities(&change_dir),
        ) {
            Ok(value) => Some(value),
            Err(ApplyFailure::Delta(spec, message)) => {
                if options.json {
                    return fail(
                        &options,
                        &resolved,
                        "archive_failed",
                        &format!("{spec} {message}"),
                        None,
                    );
                }
                println!("{spec} {message}");
                println!("Aborted. No files were changed.");
                return 1;
            }
            Err(ApplyFailure::Retire(spec, purpose_len)) => {
                if options.json {
                    return fail(
                        &options,
                        &resolved,
                        "archive_failed",
                        &format!("Change removes the last requirement of '{spec}'."),
                        Some("Add retire_capabilities: true to the change's .openspec.yaml."),
                    );
                }
                println!();
                println!("Validation errors in rebuilt spec for {spec} (will not write changes):");
                println!("  ✗ Spec must have at least one requirement");
                if purpose_len < 50 {
                    println!("  ⚠ Purpose section is too brief (less than 50 characters)");
                }
                println!(
                    "  → This change removes the last requirement '{spec}' has. To retire the capability and delete its spec, add `retire_capabilities: true` to the change's .openspec.yaml (alongside its `schema:`, which that file requires), then rerun."
                );
                println!("Aborted. No files were changed.");
                return 1;
            }
        }
    };
    let backups: Vec<Option<Vec<u8>>> = staged
        .as_ref()
        .map(|staged| {
            staged
                .files
                .iter()
                .map(|(path, _)| fs::read(path).ok())
                .collect()
        })
        .unwrap_or_default();
    let deletions: Vec<Option<Vec<u8>>> = staged
        .as_ref()
        .map(|staged| {
            staged
                .deletions
                .iter()
                .map(|path| fs::read(path).ok())
                .collect()
        })
        .unwrap_or_default();
    let prepared: Vec<txn::Prepared<'_>> = match &staged {
        Some(staged) => {
            let mut prepared = Vec::new();
            for (index, (path, content)) in staged.files.iter().enumerate() {
                prepared.push(txn::Prepared {
                    path,
                    staged: Some(content.as_bytes()),
                    backup: backups[index].as_deref(),
                    after_sha256: Some(txn::sha256_bytes(content.as_bytes())),
                });
            }
            for (index, path) in staged.deletions.iter().enumerate() {
                prepared.push(txn::Prepared {
                    path,
                    staged: None,
                    backup: deletions[index].as_deref(),
                    after_sha256: None,
                });
            }
            prepared
        }
        None => Vec::new(),
    };
    let mut journal = match txn::create(
        &resolved.path,
        name,
        &archived_as,
        &prepared,
        &change_dir,
        &destination,
    ) {
        Ok(journal) => journal,
        Err(message) => {
            return fail(&options, &resolved, "archive_failed", &message, None);
        }
    };
    crash_after("after-journal");
    if let Some(staged) = &staged {
        for (path, content) in &staged.files {
            if let Err(error) = txn::atomic_write(path, content.as_bytes()) {
                return partial(&options, &resolved, &journal, &error);
            }
        }
        for path in &staged.deletions {
            if let Err(error) = fs::remove_file(path) {
                return partial(
                    &options,
                    &resolved,
                    &journal,
                    &format!("cannot delete {}: {error}", path.display()),
                );
            }
            let specs_root = resolved.path.join("openspec/specs");
            let mut parent = path.parent();
            while let Some(directory) = parent {
                if directory == specs_root || !directory.starts_with(&specs_root) {
                    break;
                }
                if fs::remove_dir(directory).is_err() {
                    break;
                }
                parent = directory.parent();
            }
        }
        if !options.json {
            for warning in &staged.warnings {
                println!("{warning}");
            }
            let no_changes = staged.totals.added
                + staged.totals.modified
                + staged.totals.removed
                + staged.totals.renamed
                == 0
                && staged.deletions.is_empty();
            if no_changes {
                println!(
                    "Totals: + {}, ~ {}, - {}, → {}",
                    staged.totals.added,
                    staged.totals.modified,
                    staged.totals.removed,
                    staged.totals.renamed
                );
                println!("Specs already in sync; no files changed.");
            } else {
                for (spec, totals) in &staged.per_spec {
                    if staged.deletions.iter().any(|path| {
                        path == &resolved
                            .path
                            .join("openspec/specs")
                            .join(spec)
                            .join("spec.md")
                    }) {
                        println!(
                            "Retiring openspec/specs/{spec}/spec.md: all requirements removed."
                        );
                        println!(
                            "   If it was committed, restore it with: git checkout HEAD -- \":(top)openspec/specs/{spec}/spec.md\""
                        );
                    } else if totals.added + totals.modified + totals.removed + totals.renamed > 0 {
                        println!("Applying changes to openspec/specs/{spec}/spec.md:");
                        print_totals_human(*totals);
                    }
                }
                println!(
                    "Totals: + {}, ~ {}, - {}, → {}",
                    staged.totals.added,
                    staged.totals.modified,
                    staged.totals.removed,
                    staged.totals.renamed
                );
                println!("Specs updated successfully.");
            }
        }
    }
    journal.state = "specs-applied".to_owned();
    let journal_dir = txn::journal_dir(&resolved.path, &journal.transaction);
    if let Err(error) = txn::write_journal(&journal_dir, &journal) {
        return partial(&options, &resolved, &journal, &error);
    }
    crash_after("after-specs");
    let archive_dir = resolved.path.join("openspec/changes/archive");
    if let Err(error) = fs::create_dir_all(&archive_dir) {
        return partial(
            &options,
            &resolved,
            &journal,
            &format!("cannot create {}: {error}", archive_dir.display()),
        );
    }
    if let Err(error) = fs::rename(&change_dir, &destination) {
        return partial(
            &options,
            &resolved,
            &journal,
            &format!("cannot move change: {error}"),
        );
    }
    journal.moved.done = true;
    journal.state = "applied".to_owned();
    if let Err(error) = txn::write_journal(&journal_dir, &journal) {
        return partial(&options, &resolved, &journal, &error);
    }
    crash_after("after-move");
    txn::remove(&resolved.path, &journal.transaction);
    if options.json {
        println!(
            "{}",
            serde_json::to_string_pretty(&Output {
                archive: Some(ArchiveInfo {
                    change: name.to_owned(),
                    archived_as: archived_as.clone(),
                    path: destination.display().to_string(),
                    specs_updated: !options.skip_specs,
                    totals: staged.as_ref().map(|staged| staged.totals),
                }),
                root: Some(RootOut {
                    path: &resolved.path,
                    source: resolved.source.as_str(),
                    store_id: resolved.store_id.as_deref(),
                    binding: resolved.binding.as_deref(),
                }),
                status: None,
            })
            .expect("archive serializes")
        );
    } else {
        println!("Change '{name}' archived as '{archived_as}'.");
    }
    0
}

pub fn cli_recover(args: &[String]) -> i32 {
    let mut transaction = None;
    let mut action = None;
    let mut json = false;
    let mut store = None;
    let mut store_path = None;
    let mut index = 0;
    while index < args.len() {
        match args[index].as_str() {
            "--transaction" => {
                if index + 1 >= args.len() {
                    eprintln!("error: option '--transaction <id>' argument missing");
                    return 1;
                }
                transaction = Some(args[index + 1].clone());
                index += 1;
            }
            value if value.starts_with("--transaction=") => {
                transaction = Some(value["--transaction=".len()..].to_owned());
            }
            "--action" => {
                if index + 1 >= args.len() {
                    eprintln!("error: option '--action <rollback|complete>' argument missing");
                    return 1;
                }
                action = Some(args[index + 1].clone());
                index += 1;
            }
            value if value.starts_with("--action=") => {
                action = Some(value["--action=".len()..].to_owned());
            }
            "--json" => json = true,
            "--store" => {
                if index + 1 >= args.len() {
                    eprintln!("error: option '--store <id>' argument missing");
                    return 1;
                }
                store = Some(args[index + 1].clone());
                index += 1;
            }
            "--store-path" => {
                if index + 1 >= args.len() {
                    eprintln!("error: option '--store-path <path>' argument missing");
                    return 1;
                }
                store_path = Some(args[index + 1].clone());
                index += 1;
            }
            "-h" | "--help" => {
                println!(
                    "Usage: pentapro archive recover --transaction <id> --action rollback|complete [--json]"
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
    let (Some(transaction), Some(action)) = (transaction, action) else {
        eprintln!("error: --transaction and --action are required");
        return 1;
    };
    let cwd = match std::env::current_dir() {
        Ok(cwd) => cwd,
        Err(_) => return 2,
    };
    let context = root::Context::host();
    let selector = root::Selector { store, store_path };
    let resolved = match root::resolve(&selector, &cwd, true, &context) {
        Ok(resolved) => resolved,
        Err(error) => {
            eprintln!("\u{1b}[31m\u{2716}\u{1b}[39m Error: {}", error.message);
            return 1;
        }
    };
    match txn::recover(&resolved.path, &transaction, &action) {
        Ok(report) => {
            if json {
                println!(
                    "{}",
                    serde_json::to_string_pretty(&serde_json::json!({
                        "transaction": report.transaction,
                        "action": report.action,
                        "state": report.state,
                        "restored": report.restored,
                        "removed": report.removed,
                        "moved": report.moved,
                    }))
                    .expect("recovery serializes")
                );
            } else {
                println!(
                    "Recovered transaction {} ({}): state={}, restored={}, removed={}, moved={}.",
                    report.transaction,
                    report.action,
                    report.state,
                    report.restored,
                    report.removed,
                    report.moved
                );
            }
            0
        }
        Err(message) => {
            if json {
                println!(
                    "{}",
                    serde_json::to_string_pretty(&StatusPayload {
                        status: vec![StatusEntry::error(
                            "recovery_error",
                            message,
                            None,
                            None,
                            None,
                        )],
                    })
                    .expect("recovery error serializes")
                );
            } else {
                eprintln!("\u{1b}[31m\u{2716}\u{1b}[39m Error: {message}");
            }
            1
        }
    }
}

fn now_iso() -> String {
    let duration = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default();
    let seconds = duration.as_secs() as i64;
    let millis = duration.subsec_millis();
    let days = seconds.div_euclid(86_400);
    let remainder = seconds.rem_euclid(86_400);
    let z = days + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let year = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = mp + if mp < 10 { 3 } else { -9 };
    let year = year + if month <= 2 { 1 } else { 0 };
    format!(
        "{year:04}-{month:02}-{day:02}T{:02}:{:02}:{:02}.{millis:03}Z",
        remainder / 3_600,
        (remainder % 3_600) / 60,
        remainder % 60
    )
}

fn crash_after(stage: &str) {
    if std::env::var("PENTAPRO_ARCHIVE_TEST_CRASH").as_deref() == Ok(stage) {
        std::process::exit(70);
    }
}

fn partial(
    options: &Options,
    resolved: &root::ResolvedRoot,
    journal: &txn::Journal,
    message: &str,
) -> i32 {
    let journal_path = txn::journal_dir(&resolved.path, &journal.transaction);
    if options.json {
        return fail(
            options,
            resolved,
            "archive_partial",
            &format!(
                "{message}. Partial effect may exist; journal preserved at {}.",
                journal_path.display()
            ),
            Some("pentapro archive recover --transaction <id> --action rollback"),
        );
    }
    eprintln!("\u{1b}[31m\u{2716}\u{1b}[39m Error: {message}");
    eprintln!(
        "Partial effect may exist; journal preserved at {}.",
        journal_path.display()
    );
    eprintln!(
        "Fix: pentapro archive recover --transaction {} --action rollback",
        journal.transaction
    );
    1
}

fn parse(args: &[String]) -> Result<Options, i32> {
    let mut options = Options {
        name: None,
        yes: false,
        skip_specs: false,
        no_validate: false,
        json: false,
        store: None,
        store_path: None,
    };
    let mut index = 0;
    while index < args.len() {
        match args[index].as_str() {
            "-y" | "--yes" => options.yes = true,
            "--skip-specs" => options.skip_specs = true,
            "--no-validate" => options.no_validate = true,
            "--json" => options.json = true,
            "--store" => {
                if options.store.is_some() {
                    eprintln!("unsupported compatibility syntax");
                    return Err(2);
                }
                if index + 1 >= args.len() {
                    eprintln!("error: option '--store <id>' argument missing");
                    return Err(1);
                }
                options.store = Some(args[index + 1].clone());
                index += 1;
            }
            value if value.starts_with("--store=") => {
                options.store = Some(value["--store=".len()..].to_owned());
            }
            "--store-path" => {
                if options.store_path.is_some() {
                    eprintln!("unsupported compatibility syntax");
                    return Err(2);
                }
                if index + 1 >= args.len() {
                    eprintln!("error: option '--store-path <path>' argument missing");
                    return Err(1);
                }
                options.store_path = Some(args[index + 1].clone());
                index += 1;
            }
            value if value.starts_with("--store-path=") => {
                options.store_path = Some(value["--store-path=".len()..].to_owned());
            }
            "-h" | "--help" => {
                print_help();
                return Err(0);
            }
            value if value.starts_with('-') => {
                eprintln!("unsupported compatibility syntax");
                return Err(2);
            }
            value => {
                if options.name.is_some() {
                    eprintln!("unsupported compatibility syntax");
                    return Err(2);
                }
                options.name = Some(value.to_owned());
            }
        }
        index += 1;
    }
    Ok(options)
}

fn print_help() {
    println!("Usage: pentapro compat openspec archive [options] [change-name]");
    println!();
    println!("Archive a completed change and update main specs");
    println!();
    println!("Options:");
    println!("  -y, --yes      Skip confirmation prompts");
    println!("  --skip-specs   Skip spec update operations");
    println!("  --no-validate  Skip validation (not recommended)");
    println!("  --json         Output as JSON (non-interactive)");
    println!("  --store <id>   Store id to use as the OpenSpec root");
    println!("  -h, --help     display help for command");
}

fn available_changes(project: &Path) -> Vec<String> {
    let mut names = Vec::new();
    if let Ok(reader) = fs::read_dir(project.join("openspec/changes")) {
        for entry in reader.flatten() {
            if entry.file_name() == "archive" || !entry.file_type().is_ok_and(|kind| kind.is_dir())
            {
                continue;
            }
            let name = entry.file_name().to_string_lossy().into_owned();
            if !name.starts_with('.') {
                names.push(name);
            }
        }
    }
    names.sort();
    names
}

fn proposal_warnings(dir: &Path) -> Vec<String> {
    let Ok(text) = fs::read_to_string(dir.join("proposal.md")) else {
        return Vec::new();
    };
    let mut in_why = false;
    let mut why = String::new();
    for line in text.lines() {
        if line.trim() == "## Why" {
            in_why = true;
            continue;
        }
        if in_why {
            if line.starts_with("## ") {
                break;
            }
            why.push_str(line);
            why.push('\n');
        }
    }
    if why.trim().chars().count() < 50 {
        vec!["Why section must be at least 50 characters".to_owned()]
    } else {
        Vec::new()
    }
}

fn plan_specs(project: &Path, deltas: &[delta::Delta]) -> Vec<(String, &'static str)> {
    let mut plans: Vec<(String, &'static str)> = Vec::new();
    for entry in deltas {
        if plans.iter().any(|(spec, _)| spec == &entry.spec) {
            continue;
        }
        let exists = project
            .join("openspec/specs")
            .join(&entry.spec)
            .join("spec.md")
            .is_file();
        plans.push((entry.spec.clone(), if exists { "update" } else { "create" }));
    }
    plans
}

struct Staged {
    files: Vec<(PathBuf, String)>,
    deletions: Vec<PathBuf>,
    totals: Totals,
    per_spec: Vec<(String, Totals)>,
    warnings: Vec<String>,
}

enum ApplyFailure {
    Delta(String, String),
    Retire(String, usize),
}

fn apply_deltas(
    project: &Path,
    deltas: &[delta::Delta],
    change: &str,
    retire: bool,
) -> Result<Staged, ApplyFailure> {
    let mut files = Vec::new();
    let mut deletions = Vec::new();
    let mut warnings = Vec::new();
    let mut totals = Totals::default();
    let mut per_spec = Vec::new();
    let mut specs: Vec<String> = Vec::new();
    for entry in deltas {
        if !specs.contains(&entry.spec) {
            specs.push(entry.spec.clone());
        }
    }
    for spec in specs {
        let path = project.join("openspec/specs").join(&spec).join("spec.md");
        let mut content = match fs::read_to_string(&path) {
            Ok(content) => content,
            Err(_) => format!(
                "# {spec} Specification\n\n## Purpose\n\nTBD - created by archiving change {change}. Update Purpose after archive.\n\n## Requirements\n"
            ),
        };
        let mut spec_totals = Totals::default();
        for entry in deltas.iter().filter(|entry| entry.spec == spec) {
            match entry.operation {
                "ADDED" => {
                    let Some(requirement) = &entry.requirement else {
                        continue;
                    };
                    if heading_exists(&content, &requirement.name) {
                        return Err(ApplyFailure::Delta(
                            spec,
                            format!(
                                "ADDED failed for header \"### Requirement: {}\" - already exists",
                                requirement.name
                            ),
                        ));
                    }
                    content = append_requirement(&content, requirement);
                    spec_totals.added += 1;
                }
                "MODIFIED" => {
                    let Some(requirement) = &entry.requirement else {
                        continue;
                    };
                    content = replace_requirement(&content, requirement).ok_or_else(|| {
                        ApplyFailure::Delta(
                            spec.clone(),
                            format!(
                                "MODIFIED failed for header \"### Requirement: {}\" - not found",
                                requirement.name
                            ),
                        )
                    })?;
                    spec_totals.modified += 1;
                }
                "REMOVED" => {
                    let Some(requirement) = &entry.requirement else {
                        continue;
                    };
                    match remove_requirement(&content, &requirement.name) {
                        Some(value) => {
                            content = value;
                            spec_totals.removed += 1;
                        }
                        None => warnings.push(format!(
                            "⚠️  Warning: {spec} - REMOVED requirement \"{}\" is not in the current spec; treating it as already removed.",
                            requirement.name
                        )),
                    }
                }
                "RENAMED" => {
                    let Some(rename) = &entry.rename else {
                        continue;
                    };
                    content = rename_requirement(&content, &rename.from, &rename.to).ok_or_else(
                        || {
                            ApplyFailure::Delta(
                                spec.clone(),
                                format!(
                                    "RENAMED failed for header \"### Requirement: {}\" - source not found",
                                    rename.from
                                ),
                            )
                        },
                    )?;
                    spec_totals.renamed += 1;
                }
                _ => {}
            }
        }
        let requirement_count = crate::spec_parser::parse(&content)
            .map(|(_, requirements)| requirements.len())
            .unwrap_or(0);
        if requirement_count == 0 {
            if retire {
                deletions.push(path);
            } else {
                let purpose_len = crate::spec_parser::parse(&content)
                    .map(|(purpose, _)| purpose.chars().count())
                    .unwrap_or(0);
                return Err(ApplyFailure::Retire(spec, purpose_len));
            }
        } else {
            files.push((path, content));
        }
        totals.added += spec_totals.added;
        totals.modified += spec_totals.modified;
        totals.removed += spec_totals.removed;
        totals.renamed += spec_totals.renamed;
        per_spec.push((spec, spec_totals));
    }
    Ok(Staged {
        files,
        deletions,
        totals,
        per_spec,
        warnings,
    })
}

fn heading_exists(content: &str, name: &str) -> bool {
    let heading = format!("### Requirement: {name}");
    content.lines().any(|line| line.trim_end() == heading)
}

fn retire_capabilities(dir: &Path) -> bool {
    fs::read_to_string(dir.join(".openspec.yaml"))
        .ok()
        .is_some_and(|content| {
            content.lines().any(|line| {
                let line = line.trim();
                line == "retire_capabilities: true" || line == "retireCapabilities: true"
            })
        })
}

fn requirement_block(requirement: &Requirement) -> String {
    let mut block = format!(
        "### Requirement: {}\n{}\n",
        requirement.name, requirement.text
    );
    for scenario in &requirement.scenarios {
        block.push_str(&format!(
            "\n#### Scenario: {}\n{}\n",
            scenario.name, scenario.raw_text
        ));
    }
    block
}

fn append_requirement(content: &str, requirement: &Requirement) -> String {
    let mut value = content.trim_end_matches('\n').to_owned();
    value.push_str("\n\n");
    value.push_str(requirement_block(requirement).trim_end_matches('\n'));
    value.push('\n');
    value
}

fn block_range(lines: &[&str], name: &str) -> Option<(usize, usize)> {
    let heading = format!("### Requirement: {name}");
    let start = lines.iter().position(|line| line.trim_end() == heading)?;
    let mut end = lines.len();
    for (index, line) in lines.iter().enumerate().skip(start + 1) {
        if line.starts_with("### ") || line.starts_with("## ") {
            end = index;
            break;
        }
    }
    Some((start, end))
}

fn replace_requirement(content: &str, requirement: &Requirement) -> Option<String> {
    let mut lines: Vec<&str> = content.split('\n').collect();
    let (start, end) = block_range(&lines, &requirement.name)?;
    let inserted = requirement_block(requirement);
    let mut replacement: Vec<&str> = inserted.trim_end_matches('\n').split('\n').collect();
    if end < lines.len() {
        replacement.push("");
    }
    lines.splice(start..end, replacement);
    Some(lines.join("\n"))
}

fn remove_requirement(content: &str, name: &str) -> Option<String> {
    let mut lines: Vec<&str> = content.split('\n').collect();
    let (start, end) = block_range(&lines, name)?;
    let mut remove_start = start;
    if remove_start > 0 && lines[remove_start - 1].trim().is_empty() {
        remove_start -= 1;
    }
    lines.drain(remove_start..end);
    while lines.last().is_some_and(|line| line.is_empty()) {
        lines.pop();
    }
    Some(lines.join("\n") + "\n")
}

fn rename_requirement(content: &str, from: &str, to: &str) -> Option<String> {
    let heading = format!("### Requirement: {from}");
    let replacement = format!("### Requirement: {to}");
    let mut changed = false;
    let mut lines: Vec<String> = content
        .split('\n')
        .map(|line| {
            if line.trim_end() == heading {
                changed = true;
                replacement.clone()
            } else {
                line.to_owned()
            }
        })
        .collect();
    if !changed {
        return None;
    }
    while lines.last().is_some_and(|line| line.is_empty()) {
        lines.pop();
    }
    Some(lines.join("\n") + "\n")
}

fn print_totals_human(totals: Totals) {
    if totals.added > 0 {
        println!("  + {} added", totals.added);
    }
    if totals.modified > 0 {
        println!("  ~ {} modified", totals.modified);
    }
    if totals.removed > 0 {
        println!("  - {} removed", totals.removed);
    }
    if totals.renamed > 0 {
        println!("  → {} renamed", totals.renamed);
    }
}

fn confirmation(options: &Options, resolved: &root::ResolvedRoot, count: usize, name: &str) -> i32 {
    if options.json {
        return fail(
            options,
            resolved,
            "archive_confirmation_required",
            &format!("Updating {count} spec(s) requires confirmation: rerun with --yes."),
            Some("openspec archive <change-name> --json --yes"),
        );
    }
    print!("Proceed with spec updates? (Y/n) ");
    let _ = io::stdout().flush();
    let mut input = String::new();
    let read = io::stdin().read_line(&mut input).unwrap_or(0);
    let answer = input.trim().to_lowercase();
    if read > 0 && (answer.is_empty() || answer == "y" || answer == "yes") {
        return 0;
    }
    let _ = io::stdin().read_to_string(&mut input);
    eprintln!(
        "\u{1b}[31m✖\u{1b}[39m Error: Updating {count} spec(s) requires confirmation, and no answer could be read from stdin."
    );
    eprintln!("Fix: openspec archive {name} --yes");
    1
}

fn fail(
    options: &Options,
    resolved: &root::ResolvedRoot,
    code: &str,
    message: &str,
    fix: Option<&str>,
) -> i32 {
    fail_with(
        options,
        Some(resolved),
        code,
        message,
        None,
        fix.map(str::to_owned),
        None,
    )
}

fn fail_with(
    options: &Options,
    resolved: Option<&root::ResolvedRoot>,
    code: &str,
    message: &str,
    target: Option<String>,
    fix: Option<String>,
    recovery: Option<&'static str>,
) -> i32 {
    if options.json {
        println!(
            "{}",
            serde_json::to_string_pretty(&Output {
                archive: None,
                root: resolved.map(|resolved| RootOut {
                    path: &resolved.path,
                    source: resolved.source.as_str(),
                    store_id: resolved.store_id.as_deref(),
                    binding: resolved.binding.as_deref(),
                }),
                status: Some(vec![Status {
                    severity: "error",
                    code,
                    message: message.to_owned(),
                    target,
                    fix,
                    recovery,
                }]),
            })
            .expect("archive error serializes")
        );
    } else {
        eprintln!("\u{1b}[31m✖\u{1b}[39m Error: {message}");
        if let Some(fix) = fix {
            eprintln!("Fix: {fix}");
        }
    }
    1
}

fn fail_no_root(options: &Options, error: &root::RootError) -> i32 {
    fail_with(
        options,
        None,
        error.code,
        &error.message,
        (!error.target.is_empty()).then(|| error.target.to_owned()),
        (!error.fix.is_empty()).then(|| error.fix.clone()),
        root::recovery_for_code(error.code),
    )
}

fn fail_preset(options: &Options, resolved: &root::ResolvedRoot, error: &PresetError) -> i32 {
    fail_with(
        options,
        Some(resolved),
        error.code,
        &error.message,
        error.target.clone(),
        error.fix.clone(),
        None,
    )
}
