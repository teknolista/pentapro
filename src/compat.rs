use crate::spec_parser;
use serde::Serialize;
use std::{
    fs, io,
    path::{Path, PathBuf},
};

// Foundation modules for the I4 store/workset surface and I5 extensions.
pub mod archive_cmd;
pub mod completion;
pub mod config_cmd;
pub mod config_edit;
pub mod context_cmd;
pub mod delta;
pub mod diagnostic;
pub mod env;
pub mod feedback_cmd;
pub mod git;
pub mod global_config;
pub mod instructions_cmd;
pub mod integrations;
pub mod interactive;
pub mod legacy_cmd;
pub mod lifecycle_cmd;
pub mod list_cmd;
pub mod r#match;
pub mod network;
pub mod new_cmd;
pub mod openers;
pub mod ordered_json;
pub mod preset_cmd;
pub mod preset_download;
pub mod preset_edit;
pub mod presets;
pub mod project_config;
pub mod references;
pub mod root;
pub mod schema_cmd;
pub mod show_cmd;
pub mod status_cmd;
pub mod store;
pub mod telemetry;
pub mod tips;
pub mod tui;
pub mod txn;
pub mod validate_cmd;
pub mod version;
pub mod version_check;
pub mod view;
pub mod workset;
pub mod yaml;

#[derive(Serialize)]
struct Root<'a> {
    path: &'a Path,
    source: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    store_id: Option<&'a str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    binding: Option<&'a Path>,
}

impl<'a> Root<'a> {
    fn of(root: &'a root::ResolvedRoot) -> Self {
        Self {
            path: &root.path,
            source: root.source.as_str(),
            store_id: root.store_id.as_deref(),
            binding: root.binding.as_deref(),
        }
    }
}
#[derive(Serialize)]
struct Item {
    id: String,
    #[serde(rename = "requirementCount")]
    requirement_count: usize,
}
#[derive(Serialize)]
struct Listing<'a> {
    specs: Vec<Item>,
    root: Root<'a>,
}
#[derive(Serialize)]
struct Show<'a> {
    id: &'a str,
    title: &'a str,
    overview: String,
    #[serde(rename = "requirementCount")]
    requirement_count: usize,
    requirements: Vec<spec_parser::Requirement>,
    metadata: Meta,
    root: Root<'a>,
}
#[derive(Serialize)]
struct Meta {
    version: &'static str,
    format: &'static str,
}
#[derive(Serialize)]
struct Status<'a> {
    severity: &'static str,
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
#[derive(Serialize)]
struct ListError<'a> {
    specs: Vec<Item>,
    root: Option<Root<'a>>,
    status: Vec<Status<'a>>,
}
fn refuse(s: &str) -> i32 {
    eprintln!("{s}");
    2
}
fn err(cmd: &str, json: bool, msg: String, fix: Option<&'static str>) -> i32 {
    let status = Status {
        severity: "error",
        code: if cmd == "list" {
            "list_error"
        } else if cmd == "validate" {
            "validate_error"
        } else {
            "show_error"
        },
        message: msg.clone(),
        target: None,
        fix: fix.map(str::to_owned),
        recovery: None,
    };
    if json {
        if cmd == "list" {
            println!(
                "{}",
                serde_json::to_string_pretty(&ListError {
                    specs: vec![],
                    root: None,
                    status: vec![status]
                })
                .unwrap()
            )
        } else {
            println!(
                "{}",
                serde_json::to_string_pretty(&ErrorOut {
                    status: vec![status]
                })
                .unwrap()
            )
        }
    } else {
        eprintln!("✖ Error: {msg}");
        if let Some(f) = fix {
            eprintln!("Fix: {f}")
        }
    }
    1
}
fn walk(dir: &Path, root: &Path, ids: &mut Vec<(String, PathBuf)>) -> Result<(), String> {
    let entries = match fs::read_dir(dir) {
        Ok(x) => x,
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(()),
        Err(e) if e.kind() == io::ErrorKind::PermissionDenied => {
            return Err(format!(
                "EACCES: permission denied, scandir '{}'",
                dir.display()
            ));
        }
        Err(_) => return Err("unsupported filesystem error".into()),
    };
    for e in entries {
        let e = e.map_err(|_| "unsupported filesystem error")?;
        let n = e.file_name();
        if n.to_string_lossy().starts_with('.') {
            continue;
        }
        let p = e.path();
        let t = e.file_type().map_err(|_| "unsupported filesystem error")?;
        if t.is_dir() {
            walk(&p, root, ids)?
        } else if n == "spec.md" && dir != root && (t.is_file() || t.is_symlink()) {
            if !p.exists() {
                continue;
            }
            if !fs::metadata(&p)
                .map_err(|_| "unsupported filesystem error")?
                .is_file()
            {
                continue;
            }
            let real = fs::canonicalize(&p).map_err(|_| "unsupported filesystem error")?;
            let project = root
                .parent()
                .and_then(Path::parent)
                .ok_or("unsupported filesystem error")?;
            if !real.starts_with(project) {
                return Err(format!(
                    "Path is outside the allowed directory: {}",
                    p.display()
                ));
            }
            let id = dir
                .strip_prefix(root)
                .map_err(|_| "unsupported filesystem error")?
                .to_str()
                .ok_or("unsupported spec identifier ordering")?
                .to_string();
            ids.push((id, p));
        }
    }
    Ok(())
}
fn safe_ids(ids: &[(String, PathBuf)]) -> bool {
    let valid = ids.iter().all(|(s, _)| {
        s.split('/')
            .all(|x| !x.is_empty() && x.bytes().all(|b| b.is_ascii_lowercase()))
    });
    valid && (ids.len() <= 1 || ids.iter().all(|(s, _)| !s.contains('/')))
}
fn read(p: &Path) -> io::Result<String> {
    Ok(String::from_utf8_lossy(&fs::read(p)?).into_owned())
}

fn root_status(error: &root::RootError) -> Status<'_> {
    Status {
        severity: "error",
        code: error.code,
        message: error.message.clone(),
        target: (!error.target.is_empty()).then(|| error.target.to_owned()),
        fix: (!error.fix.is_empty()).then(|| error.fix.clone()),
        recovery: root::recovery_for_code(error.code),
    }
}

fn root_failure(cmd: &str, json: bool, error: &root::RootError) -> i32 {
    let status = root_status(error);
    if json {
        if cmd == "list" {
            println!(
                "{}",
                serde_json::to_string_pretty(&ListError {
                    specs: vec![],
                    root: None,
                    status: vec![status]
                })
                .unwrap()
            );
        } else {
            println!(
                "{}",
                serde_json::to_string_pretty(&ErrorOut {
                    status: vec![status]
                })
                .unwrap()
            );
        }
    } else {
        eprintln!("✖ Error: {}", error.message);
        eprintln!("Fix: {}", error.fix);
    }
    1
}

fn config_failure(json: bool, error: root::ConfigParseError) -> i32 {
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
    if json {
        let status = Status {
            severity: "error",
            code,
            message,
            target: None,
            fix: Some(fix),
            recovery: None,
        };
        println!(
            "{}",
            serde_json::to_string_pretty(&ErrorOut {
                status: vec![status]
            })
            .unwrap()
        );
    } else {
        eprintln!("Error: {message}");
        eprintln!("Fix: {fix}");
    }
    1
}

pub fn store_cli(args: &[String]) -> i32 {
    store::cli::run(args)
}

pub fn workset_cli(args: &[String]) -> i32 {
    workset::cli::run(args)
}

pub fn spec_requirement_error(json: bool, value: &str) -> i32 {
    err("show", json, format!("Requirement {value} not found"), None)
}

#[derive(Default)]
pub struct SpecView {
    pub requirements_only: bool,
    pub no_scenarios: bool,
    pub requirement: Option<usize>,
}

pub fn run(
    cmd: &str,
    id: Option<&str>,
    json: bool,
    strict: bool,
    selector: &root::Selector,
) -> i32 {
    run_view(cmd, id, json, strict, selector, None)
}

pub fn run_view(
    cmd: &str,
    id: Option<&str>,
    json: bool,
    strict: bool,
    selector: &root::Selector,
    view: Option<&SpecView>,
) -> i32 {
    let cwd = match std::env::current_dir() {
        Ok(cwd) => cwd,
        Err(_) => return refuse("unsupported filesystem error"),
    };
    let allow_implicit = match cmd {
        "list" => cwd.join("openspec/project.md").exists(),
        _ => true,
    };
    let context = root::Context::host();
    let resolved = match root::resolve(selector, &cwd, allow_implicit, &context) {
        Ok(resolved) => resolved,
        Err(error) => {
            if matches!(error.code, "store_registry_io" | "store_metadata_io") {
                return err(cmd, json, error.message, None);
            }
            return root_failure(cmd, json, &error);
        }
    };
    root::emit_banner(&resolved, json);
    if let Err(error) = presets::prepare_for_root(&resolved, &cwd, json) {
        let status = Status {
            severity: "error",
            code: error.code,
            message: error.message.clone(),
            target: error.target.clone(),
            fix: error.fix.clone(),
            recovery: None,
        };
        if json {
            if cmd == "list" {
                println!(
                    "{}",
                    serde_json::to_string_pretty(&ListError {
                        specs: vec![],
                        root: Some(Root::of(&resolved)),
                        status: vec![status],
                    })
                    .unwrap()
                );
            } else {
                println!(
                    "{}",
                    serde_json::to_string_pretty(&ErrorOut {
                        status: vec![status]
                    })
                    .unwrap()
                );
            }
        } else {
            eprintln!("✖ Error: {}", error.message);
            if let Some(fix) = &error.fix {
                eprintln!("Fix: {fix}");
            }
        }
        return 1;
    }
    let project = resolved.path.as_path();
    if cmd == "validate"
        && let Some(error) = root::read_config_parse_error(project)
    {
        return config_failure(json, error);
    }
    let specs = project.join("openspec/specs");
    let mut ids = Vec::new();
    if cmd == "validate" {
        let changes = project.join("openspec/changes");
        match fs::read_dir(&changes) {
            Ok(entries) => {
                for entry in entries {
                    if entry.is_err() {
                        return refuse("unsupported filesystem error");
                    }
                }
            }
            Err(e) if e.kind() == io::ErrorKind::NotFound => (),
            Err(e) if e.kind() == io::ErrorKind::PermissionDenied => {
                return err(
                    cmd,
                    json,
                    format!("EACCES: permission denied, scandir '{}'", changes.display()),
                    None,
                );
            }
            Err(_) => return refuse("unsupported filesystem error"),
        }
    }
    if let Err(e) = walk(&specs, &specs, &mut ids) {
        if e == "unsupported filesystem error" {
            return refuse(&e);
        }
        return err(cmd, json, e, None);
    }
    ids.sort_by(|a, b| a.0.cmp(&b.0));
    if cmd == "list" && !safe_ids(&ids) {
        return refuse("unsupported spec identifier ordering");
    }
    if cmd == "list" {
        let mut entries = Vec::new();
        for (id, p) in ids {
            let n = read(&p)
                .ok()
                .and_then(|s| spec_parser::parse(&s).ok())
                .map(|x| x.1.len())
                .unwrap_or(0);
            entries.push(Item {
                id,
                requirement_count: n,
            })
        }
        if json {
            println!(
                "{}",
                serde_json::to_string_pretty(&Listing {
                    specs: entries,
                    root: Root::of(&resolved)
                })
                .unwrap()
            )
        } else if entries.is_empty() {
            println!("No specs found.")
        } else {
            println!("Specs:");
            let width = entries.iter().map(|e| e.id.len()).max().unwrap_or(0);
            for e in entries {
                println!("  {:width$}     requirements {}", e.id, e.requirement_count)
            }
        }
        return 0;
    }
    let id = id.unwrap();
    if cmd == "validate" {
        return validate(&resolved, &specs, id, json, strict);
    }
    if id.starts_with("../") || id == ".." || id.starts_with('/') {
        let mut path = specs.clone();
        for part in id.split('/') {
            if part == ".." {
                path.pop();
            } else if !part.is_empty() && part != "." {
                path.push(part);
            }
        }
        path.push("spec.md");
        return err(
            cmd,
            json,
            format!("Path is outside the allowed directory: {}", path.display()),
            None,
        );
    }
    if id
        .split('/')
        .any(|s| s.is_empty() || !s.bytes().all(|b| b.is_ascii_lowercase()))
    {
        return refuse("unsupported spec identifier");
    }
    let path = specs.join(id).join("spec.md");
    if fs::symlink_metadata(&path).is_ok_and(|m| m.file_type().is_symlink()) && !path.exists() {
        return err(
            cmd,
            json,
            format!("Cannot verify dangling symbolic link: {}", path.display()),
            None,
        );
    }
    if path.exists() {
        if !fs::metadata(&path).is_ok_and(|m| m.is_file()) {
            return refuse("unsupported filesystem error");
        }
        let file_real = match fs::canonicalize(&path) {
            Ok(x) => x,
            Err(_) => return refuse("unsupported filesystem error"),
        };
        let parent_real = match fs::canonicalize(path.parent().unwrap()) {
            Ok(x) => x,
            Err(_) => return refuse("unsupported filesystem error"),
        };
        let specs_real = match fs::canonicalize(&specs) {
            Ok(x) => x,
            Err(_) => return refuse("unsupported filesystem error"),
        };
        // Upstream accepts a selected capability directory as its own trust root.
        // The project-wide fallback applies only to a final file symlink whose
        // parent itself resolves within the canonical specs root.
        if !file_real.starts_with(&specs_real) && !file_real.starts_with(&parent_real) {
            let is_file_link =
                fs::symlink_metadata(&path).is_ok_and(|m| m.file_type().is_symlink());
            let denied = if is_file_link && !parent_real.starts_with(&specs_real) {
                Some(path.parent().unwrap())
            } else if !is_file_link || !file_real.starts_with(project) {
                Some(path.as_path())
            } else {
                None
            };
            if let Some(denied) = denied {
                return err(
                    cmd,
                    json,
                    format!(
                        "Path is outside the allowed directory: {}",
                        denied.display()
                    ),
                    None,
                );
            }
        }
    }
    if !path.exists() {
        return err(
            cmd,
            json,
            format!("Spec '{id}' not found at {}", path.display()),
            None,
        );
    }
    let content = match read(&path) {
        Ok(x) => x,
        Err(_) => return refuse("unsupported filesystem error"),
    };
    if !json {
        println!("{content}");
        return 0;
    }
    match spec_parser::parse(&content) {
        Ok((overview, mut requirements)) => {
            if let Some(view) = view {
                if let Some(number) = view.requirement {
                    if number == 0 || number > requirements.len() {
                        return err(cmd, json, format!("Requirement {number} not found"), None);
                    }
                    requirements = vec![requirements.remove(number - 1)];
                }
                if view.requirements_only || view.no_scenarios {
                    for requirement in &mut requirements {
                        requirement.scenarios.clear();
                    }
                }
            }
            println!(
                "{}",
                serde_json::to_string_pretty(&Show {
                    id,
                    title: id,
                    overview,
                    requirement_count: requirements.len(),
                    requirements,
                    metadata: Meta {
                        version: "1.0.0",
                        format: "openspec"
                    },
                    root: Root::of(&resolved)
                })
                .unwrap()
            );
            0
        }
        Err(e) => err(cmd, json, e.into(), None),
    }
}

fn validate(
    resolved: &root::ResolvedRoot,
    specs: &Path,
    id: &str,
    machine: bool,
    strict: bool,
) -> i32 {
    use crate::validation_core;
    use serde::Serialize;
    use serde_json::json;
    use std::time::Instant;
    for segment in id.split('/') {
        let problem = if segment.is_empty() {
            Some("Spec id must not be empty".to_string())
        } else if segment == "." || segment == ".." {
            Some(format!("Spec id must not be '{segment}'"))
        } else if segment.contains('\\') {
            Some("Spec id must not contain path separators".to_string())
        } else {
            None
        };
        if let Some(message) = problem {
            if machine {
                println!(
                    "{}",
                    serde_json::to_string_pretty(&ErrorOut {
                        status: vec![Status {
                            severity: "error",
                            code: "invalid_item",
                            message,
                            target: None,
                            fix: None,
                            recovery: None,
                        }]
                    })
                    .unwrap()
                );
            } else {
                eprintln!("{message}");
            }
            return 1;
        }
    }
    if id
        .split('/')
        .any(|s| s.is_empty() || !s.bytes().all(|b| b.is_ascii_lowercase()))
    {
        return refuse("unsupported spec identifier");
    }
    let path = specs.join(id).join("spec.md");
    let start = Instant::now();
    let issues = match read(&path) {
        Ok(content) => validation_core::validate_content(&content),
        Err(e) if e.kind() == io::ErrorKind::NotFound => vec![
            json!({"level":"ERROR","path":"file","message":format!("ENOENT: no such file or directory, open '{}'",path.display())}),
        ],
        Err(e) if e.kind() == io::ErrorKind::PermissionDenied => vec![
            json!({"level":"ERROR","path":"file","message":format!("EACCES: permission denied, open '{}'",path.display())}),
        ],
        Err(e) if e.kind() == io::ErrorKind::IsADirectory => vec![
            json!({"level":"ERROR","path":"file","message":"EISDIR: illegal operation on a directory, read"}),
        ],
        Err(_) => return refuse("unsupported filesystem error"),
    };
    let valid = !issues
        .iter()
        .any(|issue| issue["level"] == "ERROR" || (strict && issue["level"] == "WARNING"));
    #[derive(Serialize)]
    struct Issue<'a> {
        level: &'a str,
        path: &'a str,
        #[serde(skip_serializing_if = "Option::is_none")]
        line: Option<u64>,
        message: &'a str,
    }
    #[derive(Serialize)]
    struct Item<'a> {
        id: &'a str,
        #[serde(rename = "type")]
        kind: &'static str,
        valid: bool,
        issues: Vec<Issue<'a>>,
        #[serde(rename = "durationMs")]
        duration_ms: u128,
    }
    #[derive(Serialize)]
    struct Totals {
        items: u8,
        passed: u8,
        failed: u8,
    }
    #[derive(Serialize)]
    struct ByType {
        spec: Totals,
    }
    #[derive(Serialize)]
    struct Summary {
        totals: Totals,
        #[serde(rename = "byType")]
        by_type: ByType,
    }
    #[derive(Serialize)]
    struct Output<'a> {
        items: Vec<Item<'a>>,
        summary: Summary,
        version: &'static str,
        root: Root<'a>,
    }
    if machine {
        let structured = issues
            .iter()
            .map(|i| Issue {
                level: i["level"].as_str().unwrap(),
                path: i["path"].as_str().unwrap(),
                line: i["line"].as_u64(),
                message: i["message"].as_str().unwrap(),
            })
            .collect();
        let totals = || Totals {
            items: 1,
            passed: u8::from(valid),
            failed: u8::from(!valid),
        };
        println!(
            "{}",
            serde_json::to_string_pretty(&Output {
                items: vec![Item {
                    id,
                    kind: "spec",
                    valid,
                    issues: structured,
                    duration_ms: start.elapsed().as_millis()
                }],
                summary: Summary {
                    totals: totals(),
                    by_type: ByType { spec: totals() }
                },
                version: "1.0",
                root: Root::of(resolved)
            })
            .unwrap()
        );
    } else {
        if valid {
            println!("Specification '{id}' is valid");
        } else {
            eprintln!("Specification '{id}' has issues");
        }
        for issue in &issues {
            let level = issue["level"].as_str().unwrap();
            let symbol = if level == "ERROR" {
                "✗"
            } else if level == "WARNING" {
                "⚠"
            } else {
                "ℹ"
            };
            eprintln!(
                "{symbol} [{level}] {}: {}",
                issue["path"].as_str().unwrap(),
                issue["message"].as_str().unwrap()
            );
        }
        if !valid {
            eprintln!(
                "Next steps:\n  - Ensure spec includes ## Purpose and ## Requirements sections\n  - Each requirement MUST include at least one #### Scenario: block\n  - Re-run with --json to see structured report"
            );
        }
    }
    if valid { 0 } else { 1 }
}
