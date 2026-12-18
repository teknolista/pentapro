//! OpenSpec-compatible `validate` command (I9 S2).

use crate::{
    compat::{
        delta,
        presets::{self, PresetError},
        root, view,
    },
    spec_parser, validation_core,
};
use serde::Serialize;
use std::{fs, path::Path, time::Instant};

const NO_DELTA: &str = "Change must have at least one delta. No deltas found. Ensure your change has a specs/ directory with capability folders (e.g. specs/http-server/spec.md) containing .md files that use delta headers (## ADDED/MODIFIED/REMOVED/RENAMED Requirements) and that each requirement includes at least one \"#### Scenario:\" block. If this change intentionally modifies no specs (pure refactor, tooling, docs), set \"skip_specs: true\" in the change's .openspec.yaml instead. Tip: run \"openspec change show <change-id> --json --deltas-only\" to inspect parsed deltas.";

#[derive(Serialize, Clone)]
pub(crate) struct Issue {
    pub(crate) level: String,
    pub(crate) path: String,
    pub(crate) message: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) line: Option<u64>,
}

#[derive(Serialize, Clone)]
pub(crate) struct ItemResult {
    pub(crate) id: String,
    #[serde(rename = "type")]
    pub(crate) kind: String,
    pub(crate) valid: bool,
    pub(crate) issues: Vec<Issue>,
    #[serde(rename = "durationMs")]
    pub(crate) duration_ms: u128,
}

#[derive(Serialize)]
struct Totals {
    items: u64,
    passed: u64,
    failed: u64,
}

#[derive(Serialize)]
struct TypeTotals {
    items: u64,
    passed: u64,
    failed: u64,
}

#[derive(Serialize)]
struct ByType {
    #[serde(skip_serializing_if = "Option::is_none")]
    change: Option<TypeTotals>,
    #[serde(skip_serializing_if = "Option::is_none")]
    spec: Option<TypeTotals>,
    #[serde(skip_serializing_if = "Option::is_none")]
    config: Option<TypeTotals>,
}

#[derive(Serialize)]
struct Summary {
    totals: Totals,
    #[serde(rename = "byType")]
    by_type: ByType,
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
struct Output<'a> {
    items: Vec<ItemResult>,
    summary: Summary,
    version: &'static str,
    root: RootOut<'a>,
}

#[derive(Serialize)]
struct ReportMeta<'a> {
    kind: &'static str,
    version: &'static str,
    scope: &'a str,
    #[serde(rename = "returnedItems")]
    returned_items: usize,
    #[serde(rename = "totalItems")]
    total_items: usize,
}

#[derive(Serialize)]
struct FindingsOutput<'a> {
    report: ReportMeta<'a>,
    #[serde(rename = "itemFindings")]
    item_findings: Vec<ItemResult>,
    summary: Summary,
    root: RootOut<'a>,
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
struct ErrorOut<'a> {
    status: Vec<Status<'a>>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Scope {
    Item,
    All,
    Changes,
    Specs,
    Archived,
}

struct Options {
    json: bool,
    strict: bool,
    scope: Scope,
    report: Option<String>,
    kind: Option<String>,
    concurrency: Option<u64>,
    store: Option<String>,
    store_path: Option<String>,
    item: Option<String>,
}

pub fn cli(args: &[String]) -> i32 {
    let options = match parse(args) {
        Ok(options) => options,
        Err(code) => return code,
    };
    crate::compat::telemetry::begin_action("validate", options.json);
    if options.scope == Scope::Item && options.item.is_none() {
        return error_out(
            options.json,
            "validation_error",
            "No items specified. Provide an item, or use --all, --changes, --specs, or --archived.",
            None,
        );
    }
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
            return error_out_diagnostic(
                options.json,
                error.code,
                &error.message,
                (!error.target.is_empty()).then(|| error.target.to_owned()),
                (!error.fix.is_empty()).then(|| error.fix.clone()),
                root::recovery_for_code(error.code),
            );
        }
    };
    root::emit_banner(&resolved, options.json);
    if let Err(error) = presets::prepare_for_root(&resolved, &cwd, options.json) {
        return error_out_preset(options.json, &error);
    }
    if let Some(error) = root::read_config_parse_error(&resolved.path) {
        let (code, message, fix) = match error {
            root::ConfigParseError::Read { path, message } => (
                "unreadable_config",
                format!("Could not read {} ({message}).", path.display()),
                format!("Make {} a readable file, or remove it.", path.display()),
            ),
            root::ConfigParseError::Parse { path, message } => (
                "unparseable_config",
                format!("Could not parse {} ({message}).", path.display()),
                format!("Fix the YAML syntax in {}.", path.display()),
            ),
        };
        return error_out(options.json, code, &message, Some(fix.as_str()));
    }
    if options.scope == Scope::Item {
        let Some(item) = options.item.as_deref() else {
            return error_out(
                options.json,
                "validation_error",
                "No item specified and no interactive terminal.",
                None,
            );
        };
        if let Some(report) = &options.report {
            let _ = report;
            return error_out(
                options.json,
                "invalid_validation_report_request",
                "A validation report cannot be combined with an item name.",
                Some(
                    "Use --report full|findings with --all, --changes, --specs, or --archived, without an item name. Do not combine archived and active scopes.",
                ),
            );
        }
        return validate_item(&resolved, item, options.kind.as_deref(), &options);
    }
    if options.item.is_some() {
        return error_out(
            options.json,
            "invalid_validation_scope",
            "An item name cannot be combined with an aggregate scope.",
            None,
        );
    }
    validate_bulk(&resolved, &options)
}

fn parse(args: &[String]) -> Result<Options, i32> {
    let mut options = Options {
        json: false,
        strict: false,
        scope: Scope::Item,
        report: None,
        kind: None,
        concurrency: None,
        store: None,
        store_path: None,
        item: None,
    };
    let mut saw_all = false;
    let mut saw_changes = false;
    let mut saw_specs = false;
    let mut saw_archived = false;
    let mut index = 0;
    while index < args.len() {
        match args[index].as_str() {
            "--json" => options.json = true,
            "--strict" => options.strict = true,
            "--all" => saw_all = true,
            "--changes" => saw_changes = true,
            "--specs" => saw_specs = true,
            "--archived" => saw_archived = true,
            "--no-interactive" => {}
            "--report" => {
                if index + 1 >= args.len() {
                    eprintln!("error: option '--report <full|findings>' argument missing");
                    return Err(1);
                }
                options.report = Some(args[index + 1].clone());
                index += 1;
            }
            value if value.starts_with("--report=") => {
                options.report = Some(value["--report=".len()..].to_owned());
            }
            "--type" => {
                if index + 1 >= args.len() {
                    eprintln!("error: option '--type <type>' argument missing");
                    return Err(1);
                }
                options.kind = Some(args[index + 1].clone());
                index += 1;
            }
            value if value.starts_with("--type=") => {
                options.kind = Some(value["--type=".len()..].to_owned());
            }
            "--concurrency" => {
                if index + 1 >= args.len() {
                    eprintln!("error: option '--concurrency <n>' argument missing");
                    return Err(1);
                }
                options.concurrency = args[index + 1].parse().ok();
                index += 1;
            }
            value if value.starts_with("--concurrency=") => {
                options.concurrency = value["--concurrency=".len()..].parse().ok();
            }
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
                if options.item.is_some() {
                    eprintln!("unsupported compatibility syntax");
                    return Err(2);
                }
                options.item = Some(value.to_owned());
            }
        }
        index += 1;
    }
    if let Some(report) = &options.report
        && !matches!(report.as_str(), "full" | "findings")
    {
        eprintln!("error: option '--report <full|findings>' argument '{report}' is invalid");
        return Err(1);
    }
    let scopes = [saw_all, saw_changes, saw_specs, saw_archived]
        .iter()
        .filter(|value| **value)
        .count();
    if scopes > 1 {
        eprintln!("error: choose only one of --all, --changes, --specs, --archived");
        return Err(1);
    }
    options.scope = if saw_all {
        Scope::All
    } else if saw_changes {
        Scope::Changes
    } else if saw_specs {
        Scope::Specs
    } else if saw_archived {
        Scope::Archived
    } else {
        Scope::Item
    };
    Ok(options)
}

fn print_help() {
    println!("Usage: pentapro compat openspec validate [options] [item-name]");
    println!();
    println!("Validate changes and specs");
    println!();
    println!("Options:");
    println!("  --all                     Validate all changes and specs");
    println!("  --changes                 Validate all changes");
    println!("  --specs                   Validate all specs");
    println!("  --archived                Validate archived changes");
    println!("  --report <full|findings>  Select bulk report content: full|findings");
    println!("  --type <type>             Specify item type when ambiguous: change|spec");
    println!("  --strict                  Enable strict validation mode");
    println!("  --json                    Output validation results as JSON");
    println!("  --concurrency <n>         Max concurrent validations");
    println!("  --no-interactive          Disable interactive prompts");
    println!("  --store <id>              Store id to use as the OpenSpec root");
    println!("  -h, --help                display help for command");
}

fn validate_item(
    resolved: &root::ResolvedRoot,
    item: &str,
    kind: Option<&str>,
    options: &Options,
) -> i32 {
    let change_dir = resolved.path.join("openspec/changes").join(item);
    let spec_path = resolved
        .path
        .join("openspec/specs")
        .join(item)
        .join("spec.md");
    let is_change = item != "archive"
        && !item.starts_with('.')
        && fs::symlink_metadata(&change_dir)
            .map(|metadata| metadata.file_type().is_dir())
            .unwrap_or(false);
    let is_spec = spec_path.is_file();
    let kind = match kind {
        Some("change") => "change",
        Some("spec") => "spec",
        Some(other) => {
            return error_out(
                options.json,
                "validation_error",
                &format!("Invalid type '{other}'. Use --type change|spec."),
                None,
            );
        }
        None => match (is_change, is_spec) {
            (true, true) => {
                if options.json {
                    return error_out(
                        true,
                        "ambiguous_item",
                        &format!("Ambiguous item '{item}' matches both a change and a spec."),
                        Some("Pass --type change|spec."),
                    );
                }
                eprintln!("Ambiguous item '{item}' matches both a change and a spec.");
                eprintln!(
                    "Pass --type change|spec, or use: openspec change validate / openspec spec validate"
                );
                return 1;
            }
            (true, false) => "change",
            (false, true) => "spec",
            (false, false) => {
                return crate::compat::show_cmd::unknown_item(&resolved.path, item, options.json);
            }
        },
    };
    if kind == "change"
        && let Err(error) = presets::load_change_preset(&change_dir, &resolved.path)
    {
        return error_out_preset(options.json, &error);
    }
    let result = if kind == "change" {
        validate_change(&resolved.path, item)
    } else {
        validate_spec(&spec_path, item)
    };
    let valid = result.valid;
    if options.json {
        let summary = summarize(std::slice::from_ref(&result));
        println!(
            "{}",
            serde_json::to_string_pretty(&Output {
                items: vec![result],
                summary,
                version: "1.0",
                root: root_out(resolved),
            })
            .expect("validation serializes")
        );
    } else {
        print_single(&result);
    }
    if valid { 0 } else { 1 }
}

pub(crate) fn validate_change(project: &Path, id: &str) -> ItemResult {
    let start = Instant::now();
    let change_dir = project.join("openspec/changes").join(id);
    if let Err(error) = presets::load_change_preset(&change_dir, project) {
        return ItemResult {
            id: id.to_owned(),
            kind: "change".to_owned(),
            valid: false,
            issues: vec![Issue {
                level: "ERROR".to_owned(),
                path: "preset".to_owned(),
                message: error.message.clone(),
                line: None,
            }],
            duration_ms: start.elapsed().as_millis(),
        };
    }
    let change = delta::load(&change_dir).unwrap_or(delta::Change { deltas: vec![] });
    let mut issues = Vec::new();
    if change.deltas.is_empty() && !skip_specs(&change_dir) {
        issues.push(Issue {
            level: "ERROR".to_owned(),
            path: "file".to_owned(),
            message: NO_DELTA.to_owned(),
            line: None,
        });
    }
    for entry in &change.deltas {
        if !matches!(entry.operation, "MODIFIED" | "REMOVED") {
            continue;
        }
        let Some(requirement) = &entry.requirement else {
            continue;
        };
        let main = project
            .join("openspec/specs")
            .join(&entry.spec)
            .join("spec.md");
        let exists = fs::read_to_string(&main)
            .ok()
            .and_then(|content| spec_parser::parse(&content).ok())
            .is_some_and(|(_, requirements)| {
                requirements
                    .iter()
                    .any(|candidate| candidate.name == requirement.name)
            });
        if !exists {
            issues.push(Issue {
                level: "INFO".to_owned(),
                path: format!("{}/spec.md", entry.spec),
                message: format!(
                    "Archive would refuse this delta: {} {} failed for header \"### Requirement: {}\" - not found",
                    entry.spec, entry.operation, requirement.name
                ),
                line: None,
            });
        }
    }
    let valid = !issues.iter().any(|issue| issue.level == "ERROR");
    ItemResult {
        id: id.to_owned(),
        kind: "change".to_owned(),
        valid,
        issues,
        duration_ms: start.elapsed().as_millis(),
    }
}

pub(crate) fn validate_spec(path: &Path, id: &str) -> ItemResult {
    let start = Instant::now();
    let issues = match fs::read_to_string(path) {
        Ok(content) => validation_core::validate_content(&content),
        Err(error) => vec![serde_json::json!({
            "level": "ERROR",
            "path": "file",
            "message": format!("{}: {}", error.kind(), error),
        })],
    };
    let converted: Vec<Issue> = issues
        .iter()
        .map(|issue| Issue {
            level: issue["level"].as_str().unwrap_or("ERROR").to_owned(),
            path: issue["path"].as_str().unwrap_or("file").to_owned(),
            message: issue["message"].as_str().unwrap_or("").to_owned(),
            line: issue["line"].as_u64(),
        })
        .collect();
    let valid = !converted.iter().any(|issue| issue.level == "ERROR");
    ItemResult {
        id: id.to_owned(),
        kind: "spec".to_owned(),
        valid,
        issues: converted,
        duration_ms: start.elapsed().as_millis(),
    }
}

fn skip_specs(dir: &Path) -> bool {
    fs::read_to_string(dir.join(".openspec.yaml"))
        .ok()
        .is_some_and(|content| {
            content.lines().any(|line| {
                let line = line.trim();
                line == "skip_specs: true" || line == "skipSpecs: true"
            })
        })
}

fn validate_bulk(resolved: &root::ResolvedRoot, options: &Options) -> i32 {
    let project = &resolved.path;
    let mut results = Vec::new();
    match options.scope {
        Scope::All => {
            results.extend(change_results(project, false));
            results.extend(spec_results(project));
        }
        Scope::Changes => results.extend(change_results(project, false)),
        Scope::Specs => results.extend(spec_results(project)),
        Scope::Archived => results.extend(change_results(project, true)),
        Scope::Item => unreachable!(),
    }
    results.sort_by(|left, right| left.id.cmp(&right.id));
    if options.strict {
        for result in &mut results {
            if result.valid && result.issues.iter().any(|issue| issue.level == "WARNING") {
                result.valid = false;
            }
        }
    }
    if options.scope == Scope::All {
        let start = std::env::current_dir().unwrap_or_else(|_| project.to_path_buf());
        if let Some(issues) = presets::check_lifecycle_configs(resolved, &start) {
            results.push(ItemResult {
                id: "lifecycle".to_owned(),
                kind: "config".to_owned(),
                valid: issues.is_empty(),
                issues: issues
                    .into_iter()
                    .map(|message| Issue {
                        level: "ERROR".to_owned(),
                        path: "lifecycle".to_owned(),
                        message,
                        line: None,
                    })
                    .collect(),
                duration_ms: 0,
            });
        }
    }
    let summary = summarize(&results);
    let failed = summary.totals.failed;
    let findings = options.report.as_deref() == Some("findings");
    if options.json {
        if findings {
            let item_findings: Vec<ItemResult> = results
                .iter()
                .filter(|result| !result.issues.is_empty())
                .cloned()
                .collect();
            println!(
                "{}",
                serde_json::to_string_pretty(&FindingsOutput {
                    report: ReportMeta {
                        kind: "validation-findings",
                        version: "1.0",
                        scope: scope_name(options.scope),
                        returned_items: item_findings.len(),
                        total_items: results.len(),
                    },
                    item_findings,
                    summary,
                    root: root_out(resolved),
                })
                .expect("validation serializes")
            );
        } else {
            println!(
                "{}",
                serde_json::to_string_pretty(&Output {
                    items: results,
                    summary,
                    version: "1.0",
                    root: root_out(resolved),
                })
                .expect("validation serializes")
            );
        }
    } else if findings {
        print_findings(&results, options.scope, &summary);
    } else {
        print_bulk(&results, &summary, options.strict);
    }
    if failed > 0 { 1 } else { 0 }
}

fn change_results(project: &Path, archived: bool) -> Vec<ItemResult> {
    let dir = if archived {
        project.join("openspec/changes/archive")
    } else {
        project.join("openspec/changes")
    };
    let mut results = Vec::new();
    let Ok(reader) = fs::read_dir(&dir) else {
        return results;
    };
    for entry in reader.flatten() {
        if entry.file_name() == "archive" || !entry.file_type().is_ok_and(|kind| kind.is_dir()) {
            continue;
        }
        let id = entry.file_name().to_string_lossy().into_owned();
        if id.starts_with('.') {
            continue;
        }
        results.push(if archived {
            validate_archived_change(project, &entry.path(), &id)
        } else {
            validate_change(project, &id)
        });
    }
    results
}

fn spec_results(project: &Path) -> Vec<ItemResult> {
    let dir = project.join("openspec/specs");
    let mut results = Vec::new();
    let Ok(reader) = fs::read_dir(&dir) else {
        return results;
    };
    for entry in reader.flatten() {
        if !entry.file_type().is_ok_and(|kind| kind.is_dir()) {
            continue;
        }
        let id = entry.file_name().to_string_lossy().into_owned();
        if id.starts_with('.') {
            continue;
        }
        let path = entry.path().join("spec.md");
        if !path.is_file() {
            continue;
        }
        results.push(validate_spec(&path, &id));
    }
    results
}

fn validate_archived_change(project: &Path, dir: &Path, id: &str) -> ItemResult {
    let start = Instant::now();
    let (completed, total) = view::task_progress_counts(dir, project);
    let mut issues = Vec::new();
    if total > completed {
        let missing = total - completed;
        issues.push(Issue {
            level: "ERROR".to_owned(),
            path: "tasks.md".to_owned(),
            message: format!(
                "{missing} incomplete task{} ({completed}/{total} completed)",
                if missing == 1 { "" } else { "s" }
            ),
            line: None,
        });
    }
    ItemResult {
        id: id.to_owned(),
        kind: "change".to_owned(),
        valid: issues.is_empty(),
        issues,
        duration_ms: start.elapsed().as_millis(),
    }
}

fn summarize(results: &[ItemResult]) -> Summary {
    let mut totals = Totals {
        items: results.len() as u64,
        passed: 0,
        failed: 0,
    };
    let mut change = TypeTotals {
        items: 0,
        passed: 0,
        failed: 0,
    };
    let mut spec = TypeTotals {
        items: 0,
        passed: 0,
        failed: 0,
    };
    let mut config = TypeTotals {
        items: 0,
        passed: 0,
        failed: 0,
    };
    for result in results {
        if result.valid {
            totals.passed += 1;
        } else {
            totals.failed += 1;
        }
        let bucket = match result.kind.as_str() {
            "change" => &mut change,
            "config" => &mut config,
            _ => &mut spec,
        };
        bucket.items += 1;
        if result.valid {
            bucket.passed += 1;
        } else {
            bucket.failed += 1;
        }
    }
    Summary {
        totals,
        by_type: ByType {
            change: (change.items > 0).then_some(change),
            spec: (spec.items > 0).then_some(spec),
            config: (config.items > 0).then_some(config),
        },
    }
}

fn print_single(result: &ItemResult) {
    let label = if result.kind == "change" {
        "Change"
    } else {
        "Specification"
    };
    if result.valid {
        println!("{label} '{}' is valid", result.id);
    } else {
        eprintln!("{label} '{}' has issues", result.id);
    }
    let mut no_delta = false;
    for issue in &result.issues {
        no_delta |= issue.message == NO_DELTA;
        print_issue(issue, "");
    }
    if no_delta {
        eprintln!("Next steps:");
        eprintln!(
            "  - Ensure change has deltas in specs/: use headers ## ADDED/MODIFIED/REMOVED/RENAMED Requirements"
        );
        eprintln!("  - Each requirement MUST include at least one #### Scenario: block");
        eprintln!(
            "  - Debug parsed deltas: openspec show {} --json --deltas-only",
            result.id
        );
    }
}

fn print_issue(issue: &Issue, indent: &str) {
    let marker = match issue.level.as_str() {
        "ERROR" => "✗",
        "WARNING" => "⚠",
        _ => "ℹ",
    };
    eprintln!(
        "{indent}{marker} [{}] {}: {}",
        issue.level, issue.path, issue.message
    );
}

fn print_bulk(results: &[ItemResult], summary: &Summary, strict: bool) {
    for result in results.iter().filter(|result| result.valid) {
        println!("✓ {}/{}", result.kind, result.id);
        for issue in &result.issues {
            print_issue(issue, "  ");
        }
    }
    for result in results.iter().filter(|result| !result.valid) {
        eprintln!("✗ {}/{}", result.kind, result.id);
        for issue in &result.issues {
            print_issue(issue, "  ");
        }
    }
    println!(
        "Totals: {} passed, {} failed ({} items)",
        summary.totals.passed, summary.totals.failed, summary.totals.items
    );
    if let Some(failed) = results.iter().find(|result| !result.valid) {
        println!(
            "Details: openspec validate {} --type {}",
            failed.id, failed.kind
        );
    }
    let _ = strict;
}

fn print_findings(results: &[ItemResult], scope: Scope, summary: &Summary) {
    println!("Scope: {} ({} items)", scope_name(scope), results.len());
    for result in results.iter().filter(|result| !result.issues.is_empty()) {
        eprintln!("{}/{}", result.kind, result.id);
        for issue in &result.issues {
            eprintln!("  [{}] {}: {}", issue.level, issue.path, issue.message);
        }
    }
    println!(
        "Totals: {} passed, {} failed ({} items)",
        summary.totals.passed, summary.totals.failed, summary.totals.items
    );
    if let Some(failed) = results.iter().find(|result| !result.valid) {
        println!(
            "Details: openspec validate {} --type {}",
            failed.id, failed.kind
        );
    }
}

fn scope_name(scope: Scope) -> &'static str {
    match scope {
        Scope::All => "all",
        Scope::Changes => "changes",
        Scope::Specs => "specs",
        Scope::Archived => "archived",
        Scope::Item => "item",
    }
}

fn root_out(resolved: &root::ResolvedRoot) -> RootOut<'_> {
    RootOut {
        path: &resolved.path,
        source: resolved.source.as_str(),
        store_id: resolved.store_id.as_deref(),
        binding: resolved.binding.as_deref(),
    }
}

fn error_out(json: bool, code: &str, message: &str, fix: Option<&str>) -> i32 {
    error_out_diagnostic(json, code, message, None, fix.map(str::to_owned), None)
}

fn error_out_diagnostic(
    json: bool,
    code: &str,
    message: &str,
    target: Option<String>,
    fix: Option<String>,
    recovery: Option<&'static str>,
) -> i32 {
    if json {
        println!(
            "{}",
            serde_json::to_string_pretty(&ErrorOut {
                status: vec![Status {
                    severity: "error",
                    code,
                    message: message.to_owned(),
                    target,
                    fix: fix.clone(),
                    recovery,
                }],
            })
            .expect("error serializes")
        );
    } else {
        eprintln!("\u{1b}[31m✖\u{1b}[39m Error: {message}");
        if let Some(fix) = fix {
            eprintln!("{fix}");
        }
    }
    1
}

fn error_out_preset(json: bool, error: &PresetError) -> i32 {
    error_out_diagnostic(
        json,
        error.code,
        &error.message,
        error.target.clone(),
        error.fix.clone(),
        None,
    )
}
