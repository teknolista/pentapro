//! OpenSpec-compatible `list` command (I9 S2).
//!
//! Captured from the pinned oracle (OpenSpec 2.2.0, commit
//! `f1cd852f4edce22b8df9548a4df889172ca8ff25`): changes are listed by default,
//! archived changes are grouped separately in human output, `--all` returns the
//! archived group then the active group in JSON, and `--sort` accepts
//! `recent` (default) or `name`. Unknown sort values fall back to `recent`.

use crate::compat::{diagnostic::StatusEntry, presets, root, view};
use serde::Serialize;
use std::{
    fs, io,
    path::Path,
    time::{Duration, SystemTime, UNIX_EPOCH},
};

#[derive(Clone, Copy, PartialEq, Eq)]
enum Group {
    Active,
    Archived,
    All,
}

#[derive(Clone, Copy)]
enum Sort {
    Recent,
    Name,
}

#[derive(Serialize)]
struct ChangeItem {
    name: String,
    #[serde(rename = "completedTasks")]
    completed_tasks: usize,
    #[serde(rename = "totalTasks")]
    total_tasks: usize,
    #[serde(rename = "lastModified")]
    last_modified: String,
    status: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    archived: Option<bool>,
}

#[derive(Serialize)]
struct Root<'a> {
    path: &'a Path,
    source: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    store_id: Option<&'a str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    binding: Option<&'a Path>,
}

#[derive(Serialize)]
struct Listing<'a> {
    changes: Vec<ChangeItem>,
    root: Root<'a>,
}

#[derive(Serialize)]
struct PresetFailure<'a> {
    changes: Vec<serde_json::Value>,
    root: root::RootJson<'a>,
    status: Vec<StatusEntry>,
}

#[derive(Serialize)]
struct RootFailure {
    changes: Vec<serde_json::Value>,
    root: Option<()>,
    status: Vec<StatusEntry>,
}

struct Entry {
    item: ChangeItem,
    modified: SystemTime,
}

pub fn cli_list(args: &[String]) -> i32 {
    let mut json = false;
    let mut specs = false;
    let mut archived_flag = false;
    let mut all_flag = false;
    let mut sort = Sort::Recent;
    let mut store = None;
    let mut store_path = None;
    let mut index = 0;
    while index < args.len() {
        match args[index].as_str() {
            "--json" => json = true,
            "--specs" => specs = true,
            "--changes" => {}
            "--archived" => archived_flag = true,
            "--all" => all_flag = true,
            "-h" | "--help" => {
                print_help();
                return 0;
            }
            "--store" => {
                if store.is_some() {
                    eprintln!("unsupported compatibility syntax");
                    return 2;
                }
                if index + 1 >= args.len() {
                    eprintln!("error: option '--store <id>' argument missing");
                    return 1;
                }
                store = Some(args[index + 1].clone());
                index += 1;
            }
            value if value.starts_with("--store=") => {
                if store.is_some() {
                    eprintln!("unsupported compatibility syntax");
                    return 2;
                }
                store = Some(value["--store=".len()..].to_owned());
            }
            "--store-path" => {
                if store_path.is_some() {
                    eprintln!("unsupported compatibility syntax");
                    return 2;
                }
                if index + 1 >= args.len() {
                    eprintln!("error: option '--store-path <path>' argument missing");
                    return 1;
                }
                store_path = Some(args[index + 1].clone());
                index += 1;
            }
            value if value.starts_with("--store-path=") => {
                if store_path.is_some() {
                    eprintln!("unsupported compatibility syntax");
                    return 2;
                }
                store_path = Some(value["--store-path=".len()..].to_owned());
            }
            "--sort" => {
                if index + 1 >= args.len() {
                    eprintln!("error: option '--sort <order>' argument missing");
                    return 1;
                }
                sort = parse_sort(&args[index + 1]);
                index += 1;
            }
            value if value.starts_with("--sort=") => sort = parse_sort(&value[7..]),
            _ => {
                eprintln!("unsupported compatibility syntax");
                return 2;
            }
        }
        index += 1;
    }
    let group = if all_flag {
        Group::All
    } else if archived_flag {
        Group::Archived
    } else {
        Group::Active
    };
    crate::compat::telemetry::begin_action("list", json);
    if specs {
        if group != Group::Active {
            eprintln!(
                "\u{1b}[31m✖\u{1b}[39m Error: --archived and --all can only be used when listing changes."
            );
            return 1;
        }
        let selector = root::Selector { store, store_path };
        return crate::compat::run("list", None, json, false, &selector);
    }
    let cwd = match std::env::current_dir() {
        Ok(cwd) => cwd,
        Err(_) => {
            eprintln!("unsupported filesystem error");
            return 2;
        }
    };
    let context = root::Context::host();
    let selector = root::Selector { store, store_path };
    let resolved = match root::resolve(&selector, &cwd, true, &context) {
        Ok(resolved) => resolved,
        Err(error) => {
            if json {
                println!(
                    "{}",
                    serde_json::to_string_pretty(&RootFailure {
                        changes: Vec::new(),
                        root: None,
                        status: vec![root::root_error_entry(&error)],
                    })
                    .unwrap()
                );
            } else {
                eprintln!("{}", error.message);
                if !error.fix.is_empty() {
                    eprintln!("Fix: {}", error.fix);
                }
            }
            return 1;
        }
    };
    root::emit_banner(&resolved, json);
    if let Err(error) = presets::prepare_for_root(&resolved, &cwd, json) {
        if json {
            println!(
                "{}",
                serde_json::to_string_pretty(&PresetFailure {
                    changes: Vec::new(),
                    root: root::RootJson::of(&resolved),
                    status: vec![error.diagnostic()],
                })
                .unwrap()
            );
        } else {
            eprintln!("Error: {}", error.message);
            if let Some(fix) = &error.fix {
                eprintln!("Fix: {fix}");
            }
        }
        return 1;
    }
    let changes_dir = resolved.path.join("openspec/changes");
    let (archived, active) = match discover(&changes_dir, &resolved.path, group) {
        Ok(value) => value,
        Err(message) => {
            eprintln!("{message}");
            return 1;
        }
    };
    let mut archived = archived;
    let mut active = active;
    if group == Group::All {
        for entry in &mut active {
            entry.item.archived = Some(false);
        }
    }
    sort_entries(&mut archived, sort);
    sort_entries(&mut active, sort);

    let root_out = Root {
        path: &resolved.path,
        source: resolved.source.as_str(),
        store_id: resolved.store_id.as_deref(),
        binding: resolved.binding.as_deref(),
    };
    if json {
        let changes: Vec<ChangeItem> = match group {
            Group::Active => active.into_iter().map(|entry| entry.item).collect(),
            Group::Archived => archived.into_iter().map(|entry| entry.item).collect(),
            Group::All => {
                let mut all = archived;
                all.extend(active);
                sort_entries(&mut all, sort);
                all.into_iter().map(|entry| entry.item).collect()
            }
        };
        println!(
            "{}",
            serde_json::to_string_pretty(&Listing {
                changes,
                root: root_out
            })
            .expect("list serializes")
        );
        return 0;
    }
    let now = SystemTime::now();
    match group {
        Group::Active => {
            if active.is_empty() {
                println!("No active changes found.");
            } else {
                println!("Changes:");
                print_group(&active, now);
            }
        }
        Group::Archived => {
            if archived.is_empty() {
                println!("No archived changes found.");
            } else {
                println!("Archived Changes:");
                print_group(&archived, now);
            }
        }
        Group::All => {
            if active.is_empty() && archived.is_empty() {
                println!("No changes found.");
            } else {
                if !active.is_empty() {
                    println!("Changes:");
                    print_group(&active, now);
                }
                if !active.is_empty() && !archived.is_empty() {
                    println!();
                }
                if !archived.is_empty() {
                    println!("Archived Changes:");
                    print_group(&archived, now);
                }
            }
        }
    }
    0
}

fn parse_sort(value: &str) -> Sort {
    if value == "name" {
        Sort::Name
    } else {
        Sort::Recent
    }
}

fn print_help() {
    println!("Usage: pentapro compat openspec list [options]");
    println!();
    println!("List items (changes by default). Use --specs to list specs.");
    println!();
    println!("Options:");
    println!("  --specs         List specs instead of changes");
    println!("  --changes       List changes explicitly (default)");
    println!("  --archived      Show only archived changes");
    println!("  --all           Show both active and archived changes");
    println!("  --sort <order>  Sort order: \"recent\" (default) or \"name\"");
    println!("  --json          Output as JSON (for programmatic use)");
    println!("  --store <id>    Store id to use as the OpenSpec root");
    println!("  -h, --help      display help for command");
}

fn discover(
    changes_dir: &Path,
    project_root: &Path,
    group: Group,
) -> Result<(Vec<Entry>, Vec<Entry>), String> {
    let mut archived = Vec::new();
    let mut active = Vec::new();
    if group != Group::Archived {
        active = read_group(changes_dir, project_root, false)?;
    }
    if group != Group::Active {
        archived = read_group(&changes_dir.join("archive"), project_root, true)?;
    }
    Ok((archived, active))
}

fn read_group(dir: &Path, project_root: &Path, archived: bool) -> Result<Vec<Entry>, String> {
    let mut entries = Vec::new();
    let reader = match fs::read_dir(dir) {
        Ok(reader) => reader,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(entries),
        Err(error) if error.kind() == io::ErrorKind::PermissionDenied => {
            return Err(format!(
                "EACCES: permission denied, scandir '{}'",
                dir.display()
            ));
        }
        Err(_) => return Err("unsupported filesystem error".to_owned()),
    };
    for entry in reader {
        let entry = entry.map_err(|_| "unsupported filesystem error".to_owned())?;
        let file_type = entry
            .file_type()
            .map_err(|_| "unsupported filesystem error".to_owned())?;
        if !file_type.is_dir() || file_type.is_symlink() {
            continue;
        }
        let name = entry
            .file_name()
            .to_str()
            .ok_or_else(|| "unsupported change identifier".to_owned())?
            .to_owned();
        if !archived && name == "archive" {
            continue;
        }
        let path = entry.path();
        let (completed, total) = view::task_progress_counts(&path, project_root);
        let status = if total == 0 {
            "no-tasks"
        } else if completed >= total {
            "complete"
        } else {
            "in-progress"
        };
        let modified = change_modified(&path);
        entries.push(Entry {
            item: ChangeItem {
                name,
                completed_tasks: completed,
                total_tasks: total,
                last_modified: rfc3339_millis(modified),
                status,
                archived: archived.then_some(true),
            },
            modified,
        });
    }
    Ok(entries)
}

fn change_modified(dir: &Path) -> SystemTime {
    let mut newest = UNIX_EPOCH;
    if let Ok(reader) = fs::read_dir(dir) {
        for entry in reader.flatten() {
            let file_type = match entry.file_type() {
                Ok(file_type) => file_type,
                Err(_) => continue,
            };
            if file_type.is_file()
                && let Ok(modified) = entry.metadata().and_then(|metadata| metadata.modified())
                && modified > newest
            {
                newest = modified;
            }
        }
    }
    if newest == UNIX_EPOCH {
        return fs::metadata(dir)
            .and_then(|metadata| metadata.modified())
            .unwrap_or(UNIX_EPOCH);
    }
    newest
}

fn sort_entries(entries: &mut [Entry], sort: Sort) {
    match sort {
        Sort::Name => entries.sort_by(|left, right| left.item.name.cmp(&right.item.name)),
        Sort::Recent => entries.sort_by(|left, right| {
            right
                .modified
                .cmp(&left.modified)
                .then_with(|| left.item.name.cmp(&right.item.name))
        }),
    }
}

fn print_group(entries: &[Entry], now: SystemTime) {
    let width = entries
        .iter()
        .map(|entry| entry.item.name.len())
        .max()
        .unwrap_or(0)
        + 5;
    for entry in entries {
        let status = match entry.item.status {
            "complete" => "✓ Complete".to_owned(),
            "no-tasks" => "No tasks".to_owned(),
            _ => format!(
                "{}/{} tasks",
                entry.item.completed_tasks, entry.item.total_tasks
            ),
        };
        let ago = relative_time(now, entry.modified);
        println!("  {:width$}{:<14}{ago}", entry.item.name, status);
    }
}

fn relative_time(now: SystemTime, then: SystemTime) -> String {
    let seconds = now.duration_since(then).unwrap_or(Duration::ZERO).as_secs();
    if seconds < 60 {
        "just now".to_owned()
    } else if seconds < 60 * 60 {
        format!("{}m ago", seconds / 60)
    } else if seconds < 24 * 60 * 60 {
        format!("{}h ago", seconds / (60 * 60))
    } else {
        format!("{}d ago", seconds / (24 * 60 * 60))
    }
}

fn rfc3339_millis(time: SystemTime) -> String {
    let duration = time.duration_since(UNIX_EPOCH).unwrap_or(Duration::ZERO);
    let millis_total =
        duration.as_secs() * 1_000 + u64::from(duration.subsec_nanos().div_ceil(1_000_000));
    let seconds = (millis_total / 1_000) as i64;
    let millis = millis_total % 1_000;
    let days = seconds.div_euclid(86_400);
    let remainder = seconds.rem_euclid(86_400);
    let (year, month, day) = civil_from_days(days);
    let hour = remainder / 3_600;
    let minute = (remainder % 3_600) / 60;
    let second = remainder % 60;
    format!("{year:04}-{month:02}-{day:02}T{hour:02}:{minute:02}:{second:02}.{millis:03}Z")
}

fn civil_from_days(days: i64) -> (i64, u32, u32) {
    let z = days + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let year = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = mp + if mp < 10 { 3 } else { -9 };
    (
        year + if month <= 2 { 1 } else { 0 },
        month as u32,
        day as u32,
    )
}

pub(crate) fn date_utc() -> String {
    let seconds = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or(Duration::ZERO)
        .as_secs() as i64;
    let (year, month, day) = civil_from_days(seconds.div_euclid(86_400));
    format!("{year:04}-{month:02}-{day:02}")
}
