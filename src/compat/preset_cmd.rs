//! `openspec preset add|update|extract` (I14-R4..R6, extended for I16-R1..R4).
//!
//! Preset add/update/extract resolve roots without implicit preset preparation;
//! add/update download repository collections through the pinned user-Git
//! profile when needed, while extract keeps default preparation for existing
//! repo links but its target remains a local folder.

use crate::compat::{
    preset_download, preset_edit,
    presets::{
        self, PresetCollection, PresetError, PresetLink, folder_link_path, is_kebab_id,
        is_same_folder, is_same_repo, repo_url_problem, resolve_from_cwd,
    },
    project_config, root,
};
use std::{
    collections::BTreeSet,
    fs,
    io::Write,
    path::{Path, PathBuf},
    sync::{
        Arc,
        atomic::{AtomicBool, AtomicU64, Ordering},
    },
};

fn emit_error(error: &PresetError) -> i32 {
    eprintln!("Error: {}", error.message);
    if let Some(fix) = &error.fix {
        eprintln!("Fix: {fix}");
    }
    1
}

fn resolve_project(prepare_presets: bool) -> Result<root::ResolvedRoot, PresetError> {
    let cwd = std::env::current_dir().map_err(|_| {
        PresetError::new(
            "preset_error",
            None,
            "Could not determine the current directory.",
            None,
        )
    })?;
    let context = root::Context::host();
    let selector = root::Selector::default();
    let resolved = root::resolve(&selector, &cwd, false, &context).map_err(|error| {
        PresetError::new(
            "preset_error",
            None,
            error.message.clone(),
            (!error.fix.is_empty()).then_some(error.fix.clone()),
        )
    })?;
    root::emit_banner(&resolved, false);
    if prepare_presets {
        presets::prepare_for_root(&resolved, &cwd, false)?;
    }
    Ok(resolved)
}

fn assert_preset_name(name: &str) -> Result<(), PresetError> {
    if is_kebab_id(name) {
        return Ok(());
    }
    Err(PresetError::new(
        "preset_not_found",
        Some("preset"),
        format!(
            "'{name}' can't be a preset's name. It must be kebab-case with lowercase letters, numbers, and single hyphen separators."
        ),
        Some("Check the order of the arguments: presets go before the repo or path.".to_owned()),
    ))
}

fn wants_help(args: &[String]) -> bool {
    args.iter()
        .any(|arg| matches!(arg.as_str(), "-h" | "--help"))
}

fn invalid_add_source_error() -> PresetError {
    PresetError::new(
        "preset_link_invalid",
        Some("preset"),
        "That isn't a folder on this machine, or a repo URL that OpenSpec can use.",
        Some(
            "Give the path of a folder, or a URL like https://github.com/acme/presets or git@github.com:acme/presets.git. An HTTPS URL can't include a username or password."
                .to_owned(),
        ),
    )
}

fn invalid_extract_folder_error() -> PresetError {
    PresetError::new(
        "preset_link_invalid",
        None,
        "The preset collection must be a folder on this machine.",
        Some("Give the path of a folder. If it doesn't exist, OpenSpec creates it.".to_owned()),
    )
}

fn config_path_for(root_path: &Path) -> PathBuf {
    project_config::config_path(root_path)
        .unwrap_or_else(|| root_path.join("openspec").join("config.yaml"))
}

fn config_edit_failed(path: &Path) -> PresetError {
    PresetError::new(
        "preset_edit_failed",
        None,
        format!("Couldn't edit {} automatically.", path.display()),
        Some("Edit it by hand.".to_owned()),
    )
}

fn config_read_failed(path: &Path, reason: &str) -> PresetError {
    let first = reason.lines().next().unwrap_or(reason);
    PresetError::new(
        "preset_edit_failed",
        None,
        format!("Couldn't read {}: {first}", path.display()),
        Some(format!("Fix the YAML in {}.", path.display())),
    )
}

fn read_config_source(project_root: &Path, config_path: &Path) -> Result<String, PresetError> {
    let canonical_root = fs::canonicalize(project_root).map_err(|error| {
        config_edit_failed(config_path).with_context(&format!("project root: {error}"))
    })?;
    match fs::symlink_metadata(config_path) {
        Ok(metadata) => {
            let resolved = fs::canonicalize(config_path).map_err(|_| {
                config_read_failed(config_path, "the config path cannot be resolved")
            })?;
            if !resolved.starts_with(&canonical_root) {
                return Err(config_edit_failed(config_path));
            }
            let _ = metadata;
        }
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            if let Some(parent) = config_path.parent()
                && parent.exists()
            {
                let resolved_parent =
                    fs::canonicalize(parent).map_err(|_| config_edit_failed(config_path))?;
                if !resolved_parent.starts_with(&canonical_root) {
                    return Err(config_edit_failed(config_path));
                }
            }
        }
        Err(error) => return Err(config_read_failed(config_path, &error.to_string())),
    }
    match fs::read(config_path) {
        Ok(bytes) => String::from_utf8(bytes)
            .map_err(|_| config_read_failed(config_path, "file is not valid UTF-8")),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(String::new()),
        Err(error) => Err(config_read_failed(config_path, &error.to_string())),
    }
}

impl PresetError {
    fn with_context(mut self, reason: &str) -> Self {
        self.message = format!("{} ({reason})", self.message);
        self
    }
}

pub fn cli(args: &[String]) -> i32 {
    let Some(command) = args.first().map(String::as_str) else {
        return print_help_error();
    };
    match command {
        "add" => add(&args[1..]),
        "update" => update(&args[1..]),
        "extract" => extract(&args[1..]),
        "--help" | "-h" => {
            print_help();
            0
        }
        other => {
            eprintln!("Error: unknown preset command '{other}'.");
            eprintln!("Fix: Use openspec preset add|update|extract.");
            1
        }
    }
}

fn print_help_error() -> i32 {
    print_help();
    2
}

fn print_help() {
    println!("Usage: openspec preset <command> [options]");
    println!();
    println!("Manage preset collections linked to this project");
    println!();
    println!("Commands:");
    println!("  add <preset...> <repo-or-path>  Link presets from a repo or a local folder");
    println!(
        "  update [repo]                   Move linked presets to the latest commit of their repos"
    );
    println!("  extract <preset> <folder>       Move the project's setup into a local preset");
}

enum AddSource {
    Folder { resolved: PathBuf },
    Repo { repo: String },
}

struct UpdatedPresets {
    repo: String,
    from: String,
    to: String,
    presets: Vec<String>,
    changes: UpdateChanges,
}

enum UpdateChanges {
    Diff { diff: String, changed: Vec<String> },
    Unknown(String),
}

fn source_is_repo(source: &AddSource) -> bool {
    matches!(source, AddSource::Repo { .. })
}

fn is_from_source(link: &PresetLink, source: &AddSource) -> bool {
    match (link, source) {
        (PresetLink::Folder { path, .. }, AddSource::Folder { resolved }) => {
            is_same_folder(Path::new(path), resolved)
        }
        (PresetLink::Repo { repo, .. }, AddSource::Repo { repo: other }) => {
            is_same_repo(repo, other)
        }
        _ => false,
    }
}

fn already_linked_error(
    name: &str,
    link: &PresetLink,
    source: &AddSource,
    config_path: &Path,
) -> PresetError {
    PresetError::new(
        "preset_name_conflict",
        Some("preset"),
        format!(
            "'{name}' is already linked from {}.",
            link.collection_name()
        ),
        Some(if source_is_repo(source) {
            format!(
                "To use this one instead, remove '{name}' from presets in {} first.",
                config_path.display()
            )
        } else {
            format!(
                "To use the local folder instead, edit {} by hand.",
                config_path.display()
            )
        }),
    )
}

fn write_config_text(config_path: &Path, text: &str) -> Result<(), PresetError> {
    if let Some(parent) = config_path.parent()
        && let Err(error) = fs::create_dir_all(parent)
    {
        return Err(PresetError::new(
            "preset_edit_failed",
            None,
            format!("Couldn't edit {} automatically.", config_path.display()),
            Some(format!("Could not create {}: {error}", parent.display())),
        ));
    }
    fs::write(config_path, text.as_bytes()).map_err(|error| {
        PresetError::new(
            "preset_edit_failed",
            None,
            format!("Couldn't edit {} automatically.", config_path.display()),
            Some(error.to_string()),
        )
    })
}

struct AddNamePlan {
    added: Vec<String>,
    already_linked: Vec<String>,
    replacing: Vec<(usize, Vec<String>)>,
    replaced: Vec<(String, String)>,
    existing_index: Option<usize>,
}

fn plan_add_names(
    links: &[PresetLink],
    names: &[String],
    source: &AddSource,
    config_path: &Path,
) -> Result<AddNamePlan, PresetError> {
    let existing_index = links.iter().position(|link| is_from_source(link, source));
    let mut added = Vec::new();
    let mut already_linked = Vec::new();
    let mut replacing: Vec<(usize, Vec<String>)> = Vec::new();
    let mut replaced = Vec::new();
    for name in names {
        let found = links
            .iter()
            .enumerate()
            .find(|(_, link)| link.names().iter().any(|entry| entry == name));
        if let Some((index, link)) = found {
            if is_from_source(link, source) {
                already_linked.push(name.clone());
                continue;
            }
            if link.is_repo() || !source_is_repo(source) {
                return Err(already_linked_error(name, link, source, config_path));
            }
            if let PresetLink::Folder { path, .. } = link {
                replaced.push((name.clone(), path.clone()));
            }
            if let Some((_, list)) = replacing.iter_mut().find(|(entry, _)| *entry == index) {
                list.push(name.clone());
            } else {
                replacing.push((index, vec![name.clone()]));
            }
            added.push(name.clone());
            continue;
        }
        added.push(name.clone());
    }
    Ok(AddNamePlan {
        added,
        already_linked,
        replacing,
        replaced,
        existing_index,
    })
}

fn link_identity(link: &PresetLink) -> (String, String) {
    match link {
        PresetLink::Repo { repo, sha, .. } => (format!("repo:{repo}"), sha.clone()),
        PresetLink::Folder { path, .. } => (format!("folder:{path}"), String::new()),
    }
}

fn add_plan_still_matches(
    initial_links: &[PresetLink],
    initial: &AddNamePlan,
    current_links: &[PresetLink],
    current: &AddNamePlan,
) -> bool {
    if current.added != initial.added || current.already_linked != initial.already_linked {
        return false;
    }
    if current.replaced != initial.replaced {
        return false;
    }
    let identity_at = |links: &[PresetLink], index: Option<usize>| {
        index.and_then(|index| links.get(index).map(link_identity))
    };
    if identity_at(initial_links, initial.existing_index)
        != identity_at(current_links, current.existing_index)
    {
        return false;
    }
    let normalized_replacing = |links: &[PresetLink], replacing: &[(usize, Vec<String>)]| {
        let mut list: Vec<((String, String), Vec<String>)> = replacing
            .iter()
            .filter_map(|(index, names)| {
                links
                    .get(*index)
                    .map(|link| (link_identity(link), names.clone()))
            })
            .collect();
        list.sort();
        list
    };
    normalized_replacing(initial_links, &initial.replacing)
        == normalized_replacing(current_links, &current.replacing)
}

fn add_config_changed_error(config_path: &Path) -> PresetError {
    PresetError::new(
        "preset_config_changed",
        Some("config.presets"),
        format!(
            "{} changed while OpenSpec was adding its presets.",
            config_path.display()
        ),
        Some("Run the command again.".to_owned()),
    )
}

fn say_downloading(repo: &str) {
    eprintln!("Downloading the preset collection {repo}...");
}

fn add(args: &[String]) -> i32 {
    if wants_help(args) {
        println!("Usage: openspec preset add <preset...> <repo-or-path>");
        return 0;
    }
    if args.is_empty() || args.len() < 2 {
        return emit_error(&PresetError::new(
            "preset_arguments_missing",
            None,
            "Give at least one preset, and then the repo or path to link it from.",
            Some("Use: openspec preset add <preset...> <repo-or-path>".to_owned()),
        ));
    }
    let names_arg = &args[..args.len() - 1];
    let source_arg = &args[args.len() - 1];
    let mut names: Vec<String> = Vec::new();
    for name in names_arg {
        if !names.iter().any(|existing| existing == name) {
            names.push(name.clone());
        }
    }
    for name in &names {
        if let Err(error) = assert_preset_name(name) {
            return emit_error(&error);
        }
    }
    if source_arg.starts_with('-') {
        return emit_error(&invalid_add_source_error());
    }
    crate::compat::telemetry::begin_action("preset:add", false);
    let resolved = match resolve_project(false) {
        Ok(resolved) => resolved,
        Err(error) => return emit_error(&error),
    };
    let folder_path = resolve_from_cwd(source_arg);
    let source = if folder_path.is_dir() {
        AddSource::Folder {
            resolved: folder_path,
        }
    } else {
        if repo_url_problem(source_arg).is_some() {
            return emit_error(&invalid_add_source_error());
        }
        AddSource::Repo {
            repo: source_arg.clone(),
        }
    };

    let config_path = config_path_for(&resolved.path);
    if let Err(error) = read_config_source(&resolved.path, &config_path) {
        return emit_error(&error);
    }
    let links = match presets::read_preset_links(&resolved.path) {
        Ok(links) => links,
        Err(error) => return emit_error(&error),
    };
    let initial_plan = match plan_add_names(&links, &names, &source, &config_path) {
        Ok(plan) => plan,
        Err(error) => return emit_error(&error),
    };
    let existing_index = initial_plan.existing_index;
    let added = initial_plan.added.clone();
    let already_linked = initial_plan.already_linked.clone();
    let replaced = initial_plan.replaced.clone();

    let (from, sha) = match &source {
        AddSource::Folder { resolved } => {
            let existing = existing_index.and_then(|index| links.get(index));
            let from = existing
                .map(|link| link.collection_name().to_owned())
                .unwrap_or_else(|| resolved.display().to_string());
            (from, None)
        }
        AddSource::Repo { repo } => {
            if let Some(link) = existing_index.and_then(|index| links.get(index))
                && let PresetLink::Repo {
                    repo: existing_repo,
                    sha,
                    ..
                } = link
            {
                (existing_repo.clone(), Some(sha.clone()))
            } else {
                match preset_download::get_latest_commit(repo) {
                    Ok(sha) => (repo.clone(), Some(sha)),
                    Err(error) => return emit_error(&error),
                }
            }
        }
    };

    if added.is_empty() {
        let from_text = match &sha {
            Some(sha) => format!("{from} at {sha}"),
            None => from,
        };
        println!(
            "Already linked from {from_text}: {}.",
            already_linked.join(", ")
        );
        return 0;
    }

    let collection_dir = match &source {
        AddSource::Folder { resolved } => existing_index
            .and_then(|index| links.get(index))
            .and_then(|link| match link {
                PresetLink::Folder { path, .. } => Some(PathBuf::from(path)),
                PresetLink::Repo { .. } => None,
            })
            .unwrap_or_else(|| resolved.clone()),
        AddSource::Repo { repo } => {
            let effective_repo = existing_index
                .and_then(|index| links.get(index))
                .and_then(|link| match link {
                    PresetLink::Repo { repo, .. } => Some(repo.clone()),
                    PresetLink::Folder { .. } => None,
                })
                .unwrap_or_else(|| repo.clone());
            match sha.as_deref() {
                Some(sha) => match preset_download::get_preset_collection(
                    &effective_repo,
                    sha,
                    &mut say_downloading,
                ) {
                    Ok(dir) => dir,
                    Err(error) => return emit_error(&error),
                },
                None => {
                    return emit_error(&PresetError::new(
                        "preset_error",
                        None,
                        "Could not determine the repository commit to download.",
                        None,
                    ));
                }
            }
        }
    };
    let collection = PresetCollection {
        name: from.clone(),
        dir: collection_dir,
        downloaded: source_is_repo(&source),
    };
    for name in &added {
        if let Err(error) = presets::check_preset(name, &collection, &resolved.path) {
            if let Some(PresetLink::Repo {
                repo: existing_repo,
                ..
            }) = existing_index.and_then(|index| links.get(index))
                && error.code == "preset_not_found"
            {
                return emit_error(&PresetError::new(
                    "preset_not_found",
                    Some("preset"),
                    format!(
                        "There's no preset named '{name}' in {existing_repo} at the commit this project links."
                    ),
                    Some(
                        "If the preset is newer than that commit, run \"openspec preset update\", then this command again. Otherwise, check the name."
                            .to_owned(),
                    ),
                ));
            }
            return emit_error(&error);
        }
    }

    // Re-read immediately before editing so unrelated concurrent config edits
    // made during ls-remote/download are preserved instead of overwritten.
    let current_source = match read_config_source(&resolved.path, &config_path) {
        Ok(source) => source,
        Err(error) => return emit_error(&error),
    };
    let current_links = match presets::parse_preset_links_source(&config_path, &current_source) {
        Ok(links) => links,
        Err(error) => return emit_error(&error),
    };
    let current_plan = match plan_add_names(&current_links, &names, &source, &config_path) {
        Ok(plan) => plan,
        Err(error) => return emit_error(&error),
    };
    if !add_plan_still_matches(&links, &initial_plan, &current_links, &current_plan) {
        return emit_error(&add_config_changed_error(&config_path));
    }
    let current_existing_index = current_plan.existing_index;
    let current_replacing = current_plan.replacing;
    let default_name = current_links
        .first()
        .and_then(|link| link.names().first())
        .map(String::as_str);
    let written_folder = folder_link_path(&config_path, source_arg);
    let target = match &source {
        AddSource::Folder { .. } => preset_edit::PresetAddTarget::Folder {
            path: &written_folder,
        },
        AddSource::Repo { repo } => preset_edit::PresetAddTarget::Repo {
            repo: current_existing_index
                .and_then(|index| current_links.get(index))
                .and_then(|link| match link {
                    PresetLink::Repo { repo, .. } => Some(repo.as_str()),
                    PresetLink::Folder { .. } => None,
                })
                .unwrap_or(repo.as_str()),
            sha: sha.as_deref().unwrap_or(""),
        },
    };
    let edit = preset_edit::PresetAddEdit {
        target,
        names: &added,
        existing_index: current_existing_index,
        replacing: &current_replacing,
        default_name,
    };
    let edited = match preset_edit::edit_add_presets(&config_path, &current_source, &edit) {
        Ok(text) => text,
        Err(error) => return emit_error(&error),
    };
    if let Err(error) = write_config_text(&config_path, &edited) {
        return emit_error(&error);
    }

    let from_text = match &sha {
        Some(sha) => format!("{from} at {sha}"),
        None => from,
    };
    println!("Linked {} from {from_text}.", added.join(", "));
    if !already_linked.is_empty() {
        println!(
            "Already linked from {from_text}: {}.",
            already_linked.join(", ")
        );
    }
    for (name, path) in &replaced {
        println!("Replaced the link to {name} in {path}.");
    }
    if current_links.is_empty() {
        let schema = project_config::read_config(&resolved.path)
            .config
            .schema
            .unwrap_or_else(|| "spec-driven".to_owned());
        println!(
            "New changes now use the preset {} instead of the schema {schema}.",
            added[0]
        );
    }
    0
}

fn update(args: &[String]) -> i32 {
    if wants_help(args) {
        println!("Usage: openspec preset update [repo]");
        return 0;
    }
    let mut repo_arg: Option<String> = None;
    for arg in args {
        if arg.starts_with('-') {
            eprintln!("unsupported compatibility syntax");
            return 2;
        }
        if repo_arg.is_some() {
            eprintln!("error: too many arguments");
            return 1;
        }
        repo_arg = Some(arg.clone());
    }
    crate::compat::telemetry::begin_action("preset:update", false);
    let resolved = match resolve_project(false) {
        Ok(resolved) => resolved,
        Err(error) => return emit_error(&error),
    };
    let links = match presets::read_preset_links(&resolved.path) {
        Ok(links) => links,
        Err(error) => return emit_error(&error),
    };
    let repo_links: Vec<(usize, &PresetLink)> = links
        .iter()
        .enumerate()
        .filter(|(_, link)| link.is_repo())
        .collect();
    let chosen: Vec<(usize, &PresetLink)> = match &repo_arg {
        Some(repo) => repo_links
            .iter()
            .filter(|(_, link)| match link {
                PresetLink::Repo { repo: linked, .. } => is_same_repo(linked, repo),
                PresetLink::Folder { .. } => false,
            })
            .copied()
            .collect(),
        None => repo_links.clone(),
    };
    if let Some(_) = &repo_arg
        && chosen.is_empty()
    {
        let fix = if repo_links.is_empty() {
            "It doesn't link any repos. Link one with: openspec preset add <preset> <repo>"
                .to_owned()
        } else {
            format!(
                "Use one of the repos it links: {}",
                repo_links
                    .iter()
                    .map(|(_, link)| match link {
                        PresetLink::Repo { repo, .. } => repo.clone(),
                        PresetLink::Folder { path, .. } => path.clone(),
                    })
                    .collect::<Vec<_>>()
                    .join(", ")
            )
        };
        return emit_error(&PresetError::new(
            "preset_not_linked",
            Some("preset"),
            "This project doesn't link that repo.",
            Some(fix),
        ));
    }
    if repo_arg.is_none() && repo_links.is_empty() {
        println!("There's nothing to update. This project doesn't link any presets from a repo.");
        return 0;
    }

    let mut planned: Vec<(usize, UpdatedPresets)> = Vec::new();
    for (index, link) in &chosen {
        match plan_update(link, &resolved.path) {
            Ok(update) => planned.push((*index, update)),
            Err(error) => return emit_error(&error),
        }
    }

    let updates: Vec<(usize, String)> = planned
        .iter()
        .filter(|(_, update)| update.from != update.to)
        .map(|(index, update)| (*index, update.to.clone()))
        .collect();
    if !updates.is_empty() {
        let config_path = config_path_for(&resolved.path);
        let source = match read_config_source(&resolved.path, &config_path) {
            Ok(source) => source,
            Err(error) => return emit_error(&error),
        };
        let verify = |current_source: &str| -> Result<(), PresetError> {
            let current = presets::parse_preset_links_source(&config_path, current_source)?;
            if current != links {
                return Err(PresetError::new(
                    "preset_config_changed",
                    None,
                    format!(
                        "{} changed while OpenSpec was updating its presets.",
                        config_path.display()
                    ),
                    Some("Run the command again.".to_owned()),
                ));
            }
            Ok(())
        };
        let edited = match preset_edit::edit_update_preset_shas(
            &config_path,
            &source,
            links.len(),
            &updates,
            &verify,
        ) {
            Ok(text) => text,
            Err(error) => return emit_error(&error),
        };
        if let Err(error) = write_config_text(&config_path, &edited) {
            return emit_error(&error);
        }
    }

    let updates: Vec<&UpdatedPresets> = planned.iter().map(|(_, update)| update).collect();
    println!(
        "{}",
        updates
            .iter()
            .map(|update| describe_update(update))
            .collect::<Vec<_>>()
            .join("\n\n")
    );
    0
}

fn cannot_update(
    repo: &str,
    from: &str,
    latest: &str,
    error: &PresetError,
    project_root: &Path,
) -> PresetError {
    PresetError::new(
        error.code,
        Some("preset"),
        format!(
            "Couldn't update {repo} from {from} to {latest}: {}",
            error.message
        ),
        Some(if error.code == "preset_lifecycle_conflict" {
            error.fix.clone().unwrap_or_else(|| {
                format!(
                    "Fix the preset in that repo, or remove it from presets in {}.",
                    config_path_for(project_root).display()
                )
            })
        } else {
            format!(
                "Fix the preset in that repo, or remove it from presets in {}.",
                config_path_for(project_root).display()
            )
        }),
    )
}

fn plan_update(link: &PresetLink, project_root: &Path) -> Result<UpdatedPresets, PresetError> {
    let PresetLink::Repo {
        repo,
        sha: from,
        use_: presets_list,
    } = link
    else {
        return Err(PresetError::new(
            "preset_error",
            None,
            "Update only applies to repository preset links.",
            None,
        ));
    };
    let to = preset_download::get_latest_commit(repo)?;
    if from == &to {
        return Ok(UpdatedPresets {
            repo: repo.clone(),
            from: from.clone(),
            to,
            presets: presets_list.clone(),
            changes: UpdateChanges::Diff {
                diff: String::new(),
                changed: Vec::new(),
            },
        });
    }
    let new_dir = preset_download::get_preset_collection(repo, &to, &mut say_downloading)?;
    let new_collection = PresetCollection {
        name: repo.clone(),
        dir: new_dir.clone(),
        downloaded: true,
    };
    for name in presets_list {
        if let Err(error) = presets::check_preset(name, &new_collection, project_root) {
            return Err(cannot_update(repo, from, &to, &error, project_root));
        }
    }
    let changes = match (|| -> Result<UpdateChanges, PresetError> {
        let old_dir = preset_download::get_preset_collection(repo, from, &mut say_downloading)?;
        show_changes(&old_dir, &new_dir, repo, presets_list)
    })() {
        Ok(changes) => changes,
        Err(error) => UpdateChanges::Unknown(error.message),
    };
    Ok(UpdatedPresets {
        repo: repo.clone(),
        from: from.clone(),
        to,
        presets: presets_list.clone(),
        changes,
    })
}

static PRESET_DIFF_COUNTER: AtomicU64 = AtomicU64::new(0);

fn copy_tree_preserving_links(from: &Path, to: &Path) -> Result<(), String> {
    let metadata = fs::symlink_metadata(from).map_err(|error| error.to_string())?;
    if metadata.file_type().is_symlink() {
        let target = fs::read_link(from).map_err(|error| error.to_string())?;
        if let Some(parent) = to.parent() {
            fs::create_dir_all(parent).map_err(|error| error.to_string())?;
        }
        #[cfg(unix)]
        {
            std::os::unix::fs::symlink(&target, to).map_err(|error| error.to_string())?;
        }
        #[cfg(windows)]
        {
            let is_dir = fs::metadata(from).map(|m| m.is_dir()).unwrap_or(false);
            if is_dir {
                std::os::windows::fs::symlink_dir(&target, to)
                    .map_err(|error| error.to_string())?;
            } else {
                std::os::windows::fs::symlink_file(&target, to)
                    .map_err(|error| error.to_string())?;
            }
        }
        return Ok(());
    }
    if metadata.is_dir() {
        fs::create_dir_all(to).map_err(|error| error.to_string())?;
        let entries = fs::read_dir(from).map_err(|error| error.to_string())?;
        for entry in entries {
            let entry = entry.map_err(|error| error.to_string())?;
            copy_tree_preserving_links(&entry.path(), &to.join(entry.file_name()))?;
        }
        let _ = fs::set_permissions(to, metadata.permissions());
        return Ok(());
    }
    if let Some(parent) = to.parent() {
        fs::create_dir_all(parent).map_err(|error| error.to_string())?;
    }
    fs::copy(from, to).map_err(|error| error.to_string())?;
    let _ = fs::set_permissions(to, metadata.permissions());
    Ok(())
}

fn entries_same(left: &Path, right: &Path) -> bool {
    let first = fs::symlink_metadata(left).ok();
    let second = fs::symlink_metadata(right).ok();
    if first.is_none() || second.is_none() {
        return first.is_none() && second.is_none();
    }
    let (first, second) = (first.unwrap(), second.unwrap());
    if first.is_dir() || second.is_dir() {
        if !first.is_dir() || !second.is_dir() {
            return false;
        }
        let mut names = BTreeSet::new();
        if let Ok(entries) = fs::read_dir(left) {
            for entry in entries.flatten() {
                names.insert(entry.file_name());
            }
        }
        if let Ok(entries) = fs::read_dir(right) {
            for entry in entries.flatten() {
                names.insert(entry.file_name());
            }
        }
        return names
            .into_iter()
            .all(|name| entries_same(&left.join(&name), &right.join(&name)));
    }
    if first.file_type().is_symlink() || second.file_type().is_symlink() {
        return first.file_type().is_symlink()
            && second.file_type().is_symlink()
            && fs::read_link(left).ok() == fs::read_link(right).ok();
    }
    fs::read(left).ok() == fs::read(right).ok()
}

fn remove_temp_tree(path: &Path) {
    for attempt in 1..=5 {
        match fs::remove_dir_all(path) {
            Ok(()) => return,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => return,
            Err(_) if attempt < 5 => std::thread::sleep(std::time::Duration::from_millis(100)),
            Err(_) => return,
        }
    }
}

fn show_changes(
    old_dir: &Path,
    new_dir: &Path,
    repo: &str,
    presets_list: &[String],
) -> Result<UpdateChanges, PresetError> {
    let mut files: BTreeSet<PathBuf> = BTreeSet::new();
    let mut files_of: Vec<(String, BTreeSet<PathBuf>)> = Vec::new();
    for name in presets_list {
        let mut own: BTreeSet<PathBuf> = BTreeSet::new();
        own.insert(Path::new("presets").join(format!("{name}.yaml")));
        for dir in [old_dir, new_dir] {
            let collection = PresetCollection {
                name: repo.to_owned(),
                dir: dir.to_path_buf(),
                downloaded: true,
            };
            if let Ok(preset) = presets::read_preset(name, &collection)
                && let Ok(schema_dir) = preset.schema.dir.strip_prefix(dir)
                && !schema_dir.as_os_str().is_empty()
            {
                own.insert(schema_dir.to_path_buf());
            }
        }
        for file in &own {
            files.insert(file.clone());
        }
        files_of.push((name.clone(), own));
    }

    let temp = {
        let mut created = None;
        for _ in 0..16 {
            let counter = PRESET_DIFF_COUNTER.fetch_add(1, Ordering::Relaxed);
            let candidate = std::env::temp_dir().join(format!(
                "openspec-preset-{}-{}",
                std::process::id(),
                counter
            ));
            match fs::create_dir(&candidate) {
                Ok(()) => {
                    #[cfg(unix)]
                    {
                        use std::os::unix::fs::PermissionsExt;
                        let _ = fs::set_permissions(&candidate, fs::Permissions::from_mode(0o700));
                    }
                    created = Some(candidate);
                    break;
                }
                Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => continue,
                Err(error) => {
                    return Err(PresetError::new(
                        "preset_error",
                        None,
                        error.to_string(),
                        None,
                    ));
                }
            }
        }
        created.ok_or_else(|| {
            PresetError::new(
                "preset_error",
                None,
                "Could not create a temporary directory.",
                None,
            )
        })?
    };
    let result = (|| -> Result<UpdateChanges, PresetError> {
        for (label, dir) in [("old", old_dir), ("new", new_dir)] {
            let target_root = temp.join(label);
            fs::create_dir_all(&target_root)
                .map_err(|error| PresetError::new("preset_error", None, error.to_string(), None))?;
            for file in &files {
                let source = dir.join(file);
                if source.exists() {
                    copy_tree_preserving_links(&source, &target_root.join(file))
                        .map_err(|error| PresetError::new("preset_error", None, error, None))?;
                }
            }
        }
        let raw = preset_download::diff_folders(&temp, "old", "new")
            .map_err(|error| PresetError::new("preset_error", None, error.message, None))?;
        let diff = preset_download::readable_diff(&raw);
        let changed: Vec<String> = files_of
            .iter()
            .filter(|(_, own)| {
                own.iter().any(|file| {
                    !entries_same(&temp.join("old").join(file), &temp.join("new").join(file))
                })
            })
            .map(|(name, _)| name.clone())
            .collect();
        Ok(UpdateChanges::Diff { diff, changed })
    })();
    remove_temp_tree(&temp);
    result
}

fn describe_update(update: &UpdatedPresets) -> String {
    if update.from == update.to {
        return format!("{} is already up to date.", update.repo);
    }
    let moved = format!(
        "Updated {}\nfrom {}\nto {}",
        update.repo, update.from, update.to
    );
    let names = update.presets.join(", ");
    match &update.changes {
        UpdateChanges::Unknown(reason) => {
            format!("{moved}\n\nCan't show what changed in {names}. {reason}")
        }
        UpdateChanges::Diff { diff, changed } if diff.is_empty() => {
            format!("{moved}\n\nNo changes to {names}.")
        }
        UpdateChanges::Diff { diff, changed } => {
            let mut longest = 2usize;
            let mut current = 0usize;
            for ch in diff.chars() {
                if ch == '`' {
                    current += 1;
                    longest = longest.max(current);
                } else {
                    current = 0;
                }
            }
            let fence = "`".repeat(longest + 1);
            let changed = if changed.is_empty() {
                names
            } else {
                changed.join(", ")
            };
            format!(
                "{moved}\n\nChanges to {changed}:\n\n{fence}diff\n{}\n{fence}",
                diff.trim_end()
            )
        }
    }
}

struct WriteBefore {
    path: PathBuf,
    before: Option<Vec<u8>>,
}

impl WriteBefore {
    fn new(path: PathBuf) -> Self {
        let before = fs::read(&path).ok();
        Self { path, before }
    }

    fn write(&self, bytes: &[u8]) -> Result<(), String> {
        if let Some(parent) = self.path.parent() {
            fs::create_dir_all(parent).map_err(|error| error.to_string())?;
        }
        match fs::symlink_metadata(&self.path) {
            Ok(metadata) => {
                if metadata.file_type().is_symlink() || !metadata.is_file() {
                    return Err(format!("{} is not a regular file.", self.path.display()));
                }
                fs::write(&self.path, bytes).map_err(|error| error.to_string())
            }
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                let mut file = fs::OpenOptions::new()
                    .write(true)
                    .create_new(true)
                    .open(&self.path)
                    .map_err(|error| error.to_string())?;
                file.write_all(bytes).map_err(|error| error.to_string())
            }
            Err(error) => Err(error.to_string()),
        }
    }

    fn undo(&self) -> Result<(), String> {
        match &self.before {
            None => match fs::remove_file(&self.path) {
                Ok(()) => Ok(()),
                Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
                Err(error) => Err(error.to_string()),
            },
            Some(before) => {
                let current = fs::read(&self.path).ok();
                if current.as_deref() == Some(before.as_slice()) {
                    return Ok(());
                }
                fs::write(&self.path, before).map_err(|error| error.to_string())
            }
        }
    }
}

struct Step {
    run: Box<dyn FnMut() -> Result<(), String>>,
    undo: Box<dyn FnMut() -> Result<(), String>>,
    creates: Option<PathBuf>,
}

struct ExtractPlan {
    steps: Vec<Step>,
    folder: PathBuf,
    preset_path: PathBuf,
    updated_changes: Vec<String>,
    moved_settings: Vec<String>,
    changes_losing_settings: Vec<String>,
    moved_warning: bool,
}

fn remove_dir_force(path: &Path) -> Result<(), String> {
    match fs::remove_dir_all(path) {
        Ok(()) => Ok(()),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(error) => Err(error.to_string()),
    }
}

fn make_created_dirs_writable(path: &Path) -> Result<(), String> {
    let metadata = match fs::symlink_metadata(path) {
        Ok(metadata) => metadata,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(()),
        Err(error) => return Err(error.to_string()),
    };
    if metadata.file_type().is_symlink() || !metadata.is_dir() {
        return Ok(());
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mode = metadata.permissions().mode();
        if mode & 0o700 != 0o700 {
            let mut permissions = metadata.permissions();
            permissions.set_mode(mode | 0o700);
            fs::set_permissions(path, permissions).map_err(|error| error.to_string())?;
        }
    }
    for entry in fs::read_dir(path).map_err(|error| error.to_string())? {
        let entry = entry.map_err(|error| error.to_string())?;
        make_created_dirs_writable(&entry.path())?;
    }
    Ok(())
}

fn remove_created_dir_force(path: &Path) -> Result<(), String> {
    match fs::symlink_metadata(path) {
        Ok(metadata) if metadata.file_type().is_symlink() => return remove_file_force(path),
        Ok(_) => {}
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(()),
        Err(error) => return Err(error.to_string()),
    }
    make_created_dirs_writable(path)?;
    remove_dir_force(path)
}

fn remove_file_force(path: &Path) -> Result<(), String> {
    match fs::remove_file(path) {
        Ok(()) => Ok(()),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(error) => Err(error.to_string()),
    }
}

fn remove_if_empty(path: &Path) -> Result<(), String> {
    let _ = fs::remove_dir(path);
    Ok(())
}

fn copy_folder(from: &Path, to: &Path) -> Result<(), String> {
    let root_metadata = fs::metadata(from).map_err(|error| error.to_string())?;
    fs::create_dir_all(to).map_err(|error| error.to_string())?;
    let entries = fs::read_dir(from).map_err(|error| error.to_string())?;
    for entry in entries {
        let entry = entry.map_err(|error| error.to_string())?;
        let source = entry.path();
        let target = to.join(entry.file_name());
        let metadata = fs::metadata(&source).map_err(|error| error.to_string())?;
        if metadata.is_dir() {
            copy_folder(&source, &target)?;
        } else {
            fs::copy(&source, &target).map_err(|error| error.to_string())?;
        }
    }
    fs::set_permissions(to, root_metadata.permissions()).map_err(|error| error.to_string())
}

fn write_step(path: PathBuf, content: Vec<u8>) -> Step {
    let state = WriteBefore::new(path);
    let run_state = state;
    let undo_state = WriteBefore::new(run_state.path.clone());
    Step {
        run: Box::new(move || run_state.write(&content)),
        undo: Box::new(move || undo_state.undo()),
        creates: None,
    }
}

fn invalid_collection_entry(path: &Path, reason: &str) -> PresetError {
    PresetError::new(
        "preset_invalid",
        None,
        format!("The preset collection can't be used: {reason}"),
        Some(format!(
            "Remove or replace {} with a regular folder or file, then run the command again.",
            path.display()
        )),
    )
}

fn ensure_collection_subdir(folder: &Path, leaf: &str) -> Result<(), PresetError> {
    let path = folder.join(leaf);
    match fs::symlink_metadata(folder) {
        Ok(_) => {}
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(()),
        Err(error) => return Err(invalid_collection_entry(&path, &error.to_string())),
    }
    let canonical_folder = fs::canonicalize(folder)
        .map_err(|error| invalid_collection_entry(&path, &error.to_string()))?;
    match fs::symlink_metadata(&path) {
        Ok(metadata) => {
            if metadata.file_type().is_symlink() || !metadata.is_dir() {
                return Err(invalid_collection_entry(
                    &path,
                    &format!("{} is not a regular folder.", path.display()),
                ));
            }
            let canonical = fs::canonicalize(&path)
                .map_err(|error| invalid_collection_entry(&path, &error.to_string()))?;
            if !canonical.starts_with(&canonical_folder) {
                return Err(invalid_collection_entry(
                    &path,
                    &format!("{} is outside the selected collection.", path.display()),
                ));
            }
            Ok(())
        }
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(error) => Err(invalid_collection_entry(&path, &error.to_string())),
    }
}

fn ensure_preset_path_free(preset_path: &Path) -> Result<(), std::io::Error> {
    match fs::symlink_metadata(preset_path) {
        Ok(_) => Err(std::io::Error::new(
            std::io::ErrorKind::AlreadyExists,
            "an entry already exists at the preset path",
        )),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(error) => Err(error),
    }
}

fn plan_extract(
    resolved: &root::ResolvedRoot,
    name: &str,
    folder_arg: &str,
) -> Result<ExtractPlan, PresetError> {
    assert_preset_name(name)?;
    let folder = resolve_from_cwd(folder_arg);
    if !folder.is_dir() && (folder.exists() || repo_url_problem(folder_arg).is_none()) {
        return Err(invalid_extract_folder_error());
    }
    let links = presets::read_preset_links(&resolved.path)?;
    let preset_path = folder.join("presets").join(format!("{name}.yaml"));
    let taken = |problem: String| {
        PresetError::new(
            "preset_name_conflict",
            None,
            problem,
            Some("Use a different preset name or folder.".to_owned()),
        )
    };
    if links
        .iter()
        .any(|link| link.names().iter().any(|entry| entry == name))
    {
        return Err(taken(format!(
            "This project already links a preset named '{name}'."
        )));
    }
    match ensure_preset_path_free(&preset_path) {
        Ok(()) => {}
        Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => {
            return Err(taken(format!(
                "There's already a preset named '{name}': {}",
                preset_path.display()
            )));
        }
        Err(error) => {
            return Err(invalid_collection_entry(&preset_path, &error.to_string()));
        }
    }
    let config_path = config_path_for(&resolved.path);
    let config_text = read_config_source(&resolved.path, &config_path)?;
    const MOVED: [&str; 3] = ["rules", "operations", "lifecycle"];
    let spans =
        preset_edit::top_level_spans(&config_text).map_err(|_| config_edit_failed(&config_path))?;
    let parsed = crate::compat::yaml::load_optional_document(&config_text)
        .map_err(|_| config_edit_failed(&config_path))?;
    let parsed_keys: Vec<String> = parsed
        .as_ref()
        .and_then(|document| crate::compat::yaml::mapping_node(document.root()))
        .map(|mapping| {
            mapping
                .iter()
                .filter_map(|(key, _)| crate::compat::yaml::scalar_str(key).map(str::to_owned))
                .collect()
        })
        .unwrap_or_default();
    for key in ["schema", "presets", "rules", "operations", "lifecycle"] {
        if parsed_keys.iter().any(|name| name == key) && !spans.iter().any(|(name, _)| name == key)
        {
            return Err(config_edit_failed(&config_path));
        }
    }
    let mut moved: Vec<(String, String)> = Vec::new();
    for (name, span) in &spans {
        if MOVED.contains(&name.as_str()) {
            moved.push((name.clone(), config_text[span.start..span.end].to_owned()));
        }
    }
    presets::validate_project_preset_settings(&config_path, &config_text)?;
    let (schema_name, schema_dir, schema_source) =
        presets::project_default_schema(&resolved.path, &config_path)?;
    let new_schema_dir = folder.join("schemas").join(&schema_name);
    let schema_entry_exists = match fs::symlink_metadata(&new_schema_dir) {
        Ok(_) => true,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => false,
        Err(error) => {
            return Err(invalid_collection_entry(
                &new_schema_dir,
                &error.to_string(),
            ));
        }
    };
    if schema_entry_exists {
        return Err(taken(format!(
            "The preset would use the schema '{schema_name}', and there's already a schema with that name: {}",
            new_schema_dir.display()
        )));
    }
    let lifecycle = project_config::read_lifecycle(&resolved.path);
    if let project_config::LifecycleRead::Invalid { issues, .. } = &lifecycle {
        return Err(PresetError::new(
            "preset_invalid",
            None,
            format!(
                "The project's lifecycle actions aren't valid: {}",
                issues.join(" ")
            ),
            Some(format!("Fix lifecycle in {}.", config_path.display())),
        ));
    }
    ensure_collection_subdir(&folder, "presets")?;
    ensure_collection_subdir(&folder, "schemas")?;
    let mut preset_text = format!(
        "schema: {}\n",
        crate::compat::yaml::quote_scalar(&schema_name)
    );
    for (index, (_, text)) in moved.iter().enumerate() {
        let normalized = text.replace("\r\n", "\n");
        if index == 0 {
            preset_text.push('\n');
        }
        if index + 1 < moved.len() && !normalized.ends_with('\n') {
            return Err(config_edit_failed(&config_path));
        }
        preset_text.push_str(&normalized);
    }
    if !moved.is_empty() {
        let original_mapping = parsed
            .as_ref()
            .and_then(|document| crate::compat::yaml::mapping_node(document.root()))
            .ok_or_else(|| config_edit_failed(&config_path))?;
        let preset_document = crate::compat::yaml::load_optional_document(&preset_text)
            .map_err(|_| config_edit_failed(&config_path))?;
        let preset_mapping = preset_document
            .as_ref()
            .and_then(|document| crate::compat::yaml::mapping_node(document.root()))
            .ok_or_else(|| config_edit_failed(&config_path))?;
        for (name, _) in &moved {
            let original_value = crate::compat::yaml::get(original_mapping, name)
                .ok_or_else(|| config_edit_failed(&config_path))?;
            let preset_value = crate::compat::yaml::get(preset_mapping, name)
                .ok_or_else(|| config_edit_failed(&config_path))?;
            if original_value != preset_value {
                return Err(config_edit_failed(&config_path));
            }
        }
    }
    let existing_index = links.iter().position(|link| match link {
        PresetLink::Folder { path, .. } => is_same_folder(Path::new(path), &folder),
        PresetLink::Repo { .. } => false,
    });
    let written_folder = folder_link_path(&config_path, folder_arg);
    let moved_keys: Vec<&str> = moved.iter().map(|(key, _)| key.as_str()).collect();
    let new_config = preset_edit::edit_extract_config(
        &config_path,
        &config_text,
        &moved_keys,
        &written_folder,
        name,
        existing_index,
    )?;
    let changes_dir = resolved.path.join("openspec/changes");
    let mut change_names: Vec<String> = fs::read_dir(&changes_dir)
        .map(|entries| {
            entries
                .flatten()
                .filter(|entry| {
                    entry.file_type().is_ok_and(|kind| kind.is_dir())
                        && entry.file_name() != "archive"
                        && !entry.file_name().to_string_lossy().starts_with('.')
                })
                .map(|entry| entry.file_name().to_string_lossy().into_owned())
                .collect()
        })
        .unwrap_or_default();
    change_names.sort();
    let mut updated_changes: Vec<(String, PathBuf, Vec<u8>, bool)> = Vec::new();
    let mut others: Vec<String> = Vec::new();
    for change_name in &change_names {
        let metadata_path = changes_dir.join(change_name).join(".openspec.yaml");
        match fs::symlink_metadata(&metadata_path) {
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                let text = format!("preset: {}\n", crate::compat::yaml::quote_scalar(name));
                updated_changes.push((
                    change_name.clone(),
                    metadata_path,
                    text.into_bytes(),
                    false,
                ));
                continue;
            }
            Ok(metadata) if metadata.is_file() && !metadata.file_type().is_symlink() => {}
            Ok(_) | Err(_) => {
                others.push(change_name.clone());
                continue;
            }
        }
        let Ok(source) = fs::read_to_string(&metadata_path) else {
            others.push(change_name.clone());
            continue;
        };
        if uses_only_schema(&source, &schema_name) {
            let text = preset_edit::replace_setting_scalar(
                &metadata_path,
                &source,
                "schema",
                "preset",
                name,
            )?;
            updated_changes.push((change_name.clone(), metadata_path, text.into_bytes(), true));
        } else {
            others.push(change_name.clone());
        }
    }
    let new_folders: Vec<PathBuf> = [
        folder.join("schemas"),
        folder.join("presets"),
        folder.clone(),
    ]
    .into_iter()
    .filter(|dir| !dir.exists())
    .collect();
    let mut steps: Vec<Step> = Vec::new();
    {
        let folders = new_folders.clone();
        steps.push(Step {
            run: Box::new(|| Ok(())),
            undo: Box::new(move || {
                for dir in &folders {
                    remove_if_empty(dir)?;
                }
                Ok(())
            }),
            creates: None,
        });
    }
    if schema_source != "built-in" {
        let from = schema_dir.clone();
        let to = new_schema_dir.clone();
        let undo_to = new_schema_dir.clone();
        let creates = new_schema_dir.clone();
        steps.push(Step {
            run: Box::new(move || copy_folder(&from, &to)),
            undo: Box::new(move || remove_created_dir_force(&undo_to)),
            creates: Some(creates),
        });
    }
    {
        let path = preset_path.clone();
        let text = preset_text.clone();
        let creates = preset_path.clone();
        let collection = PresetCollection {
            name: folder.display().to_string(),
            dir: folder.clone(),
            downloaded: false,
        };
        let validation_name = name.to_owned();
        let created = Arc::new(AtomicBool::new(false));
        let created_run = Arc::clone(&created);
        let created_undo = Arc::clone(&created);
        steps.push(Step {
            run: Box::new(move || {
                if let Some(parent) = path.parent() {
                    fs::create_dir_all(parent).map_err(|error| error.to_string())?;
                    let metadata =
                        fs::symlink_metadata(parent).map_err(|error| error.to_string())?;
                    if metadata.file_type().is_symlink() || !metadata.is_dir() {
                        return Err(format!("{} is not a regular folder.", parent.display()));
                    }
                }
                let mut file = fs::OpenOptions::new()
                    .write(true)
                    .create_new(true)
                    .open(&path)
                    .map_err(|error| error.to_string())?;
                created_run.store(true, Ordering::SeqCst);
                file.write_all(text.as_bytes())
                    .map_err(|error| error.to_string())?;
                presets::read_preset(&validation_name, &collection)
                    .map_err(|error| error.message)?;
                Ok(())
            }),
            undo: Box::new({
                let path = preset_path.clone();
                move || {
                    if created_undo.load(Ordering::SeqCst) {
                        remove_file_force(&path)
                    } else {
                        Ok(())
                    }
                }
            }),
            creates: Some(creates),
        });
    }
    steps.push(write_step(config_path.clone(), new_config.into_bytes()));
    for (_, path, content, _) in &updated_changes {
        steps.push(write_step(path.clone(), content.clone()));
    }
    if schema_source == "project" {
        let from = schema_dir.clone();
        let copy_from = new_schema_dir.clone();
        let copy_to = schema_dir.clone();
        steps.push(Step {
            run: Box::new(move || remove_dir_force(&from)),
            undo: Box::new(move || copy_folder(&copy_from, &copy_to)),
            creates: None,
        });
    }
    let moved_settings: Vec<String> = MOVED
        .iter()
        .filter(|key| moved.iter().any(|(name, _)| name == *key))
        .map(|key| (*key).to_owned())
        .collect();
    Ok(ExtractPlan {
        steps,
        folder,
        preset_path,
        updated_changes: updated_changes
            .iter()
            .map(|(name, _, _, _)| name.clone())
            .collect(),
        moved_settings,
        changes_losing_settings: if moved.is_empty() { Vec::new() } else { others },
        moved_warning: !moved.is_empty(),
    })
}

fn uses_only_schema(source: &str, schema_name: &str) -> bool {
    let Ok(Some(document)) = crate::compat::yaml::load_optional_document(source) else {
        return false;
    };
    let Some(mapping) = crate::compat::yaml::mapping_node(document.root()) else {
        return false;
    };
    crate::compat::yaml::get(mapping, "schema").and_then(crate::compat::yaml::scalar_str)
        == Some(schema_name)
        && crate::compat::yaml::get(mapping, "preset").is_none()
}

fn sentence(message: &str) -> String {
    if message.ends_with('.') {
        message.to_owned()
    } else {
        format!("{message}.")
    }
}

fn run_extract(
    mut plan: ExtractPlan,
    name: &str,
) -> Result<(Vec<String>, Vec<String>), PresetError> {
    let mut started: Vec<usize> = Vec::new();
    let mut failure: Option<String> = None;
    for (index, step) in plan.steps.iter_mut().enumerate() {
        started.push(index);
        if let Err(error) = (step.run)() {
            failure = Some(sentence(&error));
            break;
        }
    }
    if let Some(reason) = failure {
        let mut undo_errors: Vec<String> = Vec::new();
        let mut kept: Vec<String> = Vec::new();
        for index in started.into_iter().rev() {
            let Some(step) = plan.steps.get_mut(index) else {
                continue;
            };
            if !undo_errors.is_empty()
                && let Some(creates) = &step.creates
            {
                kept.push(creates.display().to_string());
                continue;
            }
            if let Err(error) = (step.undo)() {
                undo_errors.push(sentence(&error));
            }
        }
        if !undo_errors.is_empty() {
            let kept_text = if kept.is_empty() {
                String::new()
            } else {
                format!(" Kept {}, so that nothing is lost.", kept.join(" and "))
            };
            return Err(PresetError::new(
                "preset_extract_incomplete",
                None,
                format!(
                    "Couldn't create the preset: {reason} Then couldn't put everything back: {}{kept_text}",
                    undo_errors.join(" ")
                ),
                Some(format!(
                    "Undo the rest by hand. Check {} and the project's openspec folder.",
                    plan.folder.display()
                )),
            ));
        }
        return Err(PresetError::new(
            "preset_extract_failed",
            None,
            format!("Couldn't create the preset: {reason} Nothing was changed."),
            Some("Fix the problem, then run the command again.".to_owned()),
        ));
    }
    let _ = name;
    Ok((plan.updated_changes, plan.changes_losing_settings))
}

fn extract(args: &[String]) -> i32 {
    if wants_help(args) {
        println!("Usage: openspec preset extract <preset> <folder>");
        return 0;
    }
    if args.len() != 2 {
        eprintln!("Error: preset extract requires a preset name and a folder.");
        eprintln!("Fix: Use: openspec preset extract <preset> <folder>");
        return 1;
    }
    let name = &args[0];
    let folder_arg = &args[1];
    if let Err(error) = assert_preset_name(name) {
        return emit_error(&error);
    }
    if folder_arg.starts_with('-') {
        return emit_error(&invalid_extract_folder_error());
    }
    crate::compat::telemetry::begin_action("preset:extract", false);
    let resolved = match resolve_project(true) {
        Ok(resolved) => resolved,
        Err(error) => return emit_error(&error),
    };
    let read = project_config::read_config(&resolved.path);
    project_config::print_warnings(&read.warnings);
    let plan = match plan_extract(&resolved, name, folder_arg) {
        Ok(plan) => plan,
        Err(error) => return emit_error(&error),
    };
    let folder_display = plan.folder.display().to_string();
    let preset_display = plan.preset_path.display().to_string();
    let moved = plan.moved_settings.clone();
    let warning = plan.moved_warning;
    match run_extract(plan, name) {
        Ok((updated, others_success)) => {
            println!("Created the preset {name}: {preset_display}");
            if !updated.is_empty() {
                println!("Changes that now use it: {}", updated.join(", "));
            }
            if warning && !others_success.is_empty() {
                eprintln!(
                    "Warning: these changes no longer get the project's {}: {}",
                    moved.join(", "),
                    others_success.join(", ")
                );
            }
            println!(
                "\nThe preset is linked by its path, which works only on this machine. Once you push {folder_display} to a git repo, link it from there:\n  openspec preset add {name} <repo>"
            );
            0
        }
        Err(error) => emit_error(&error),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn test_plan(steps: Vec<Step>, folder: PathBuf) -> ExtractPlan {
        ExtractPlan {
            steps,
            preset_path: folder.join("presets/mine.yaml"),
            folder,
            updated_changes: vec![],
            moved_settings: vec![],
            changes_losing_settings: vec![],
            moved_warning: false,
        }
    }

    fn marker_step(path: PathBuf, content: &'static str, fail_run: bool, fail_undo: bool) -> Step {
        let creates = Some(path.clone());
        let run_path = path.clone();
        Step {
            run: Box::new(move || {
                if fail_run {
                    return Err("injected run failure".to_owned());
                }
                if let Some(parent) = run_path.parent() {
                    fs::create_dir_all(parent).map_err(|error| error.to_string())?;
                }
                fs::write(&run_path, content).map_err(|error| error.to_string())?;
                Ok(())
            }),
            undo: Box::new(move || {
                if fail_undo {
                    return Err("injected undo failure".to_owned());
                }
                remove_file_force(&path)
            }),
            creates,
        }
    }

    #[test]
    fn extract_rollback_failure_restores_prior_steps() {
        let base =
            std::env::temp_dir().join(format!("pentapro-extract-unit-{}", std::process::id()));
        let _ = fs::remove_dir_all(&base);
        fs::create_dir_all(&base).unwrap();
        let first = base.join("first.txt");
        let folder = base.join("collection");
        let plan = test_plan(
            vec![
                marker_step(first.clone(), "one", false, false),
                marker_step(base.join("second.txt"), "two", true, false),
            ],
            folder,
        );
        let error = run_extract(plan, "mine").unwrap_err();
        assert_eq!(error.code, "preset_extract_failed");
        assert!(error.message.contains("Nothing was changed."));
        assert!(!first.exists());
        let _ = fs::remove_dir_all(&base);
    }

    #[test]
    fn extract_incomplete_rollback_keeps_new_paths() {
        let base = std::env::temp_dir().join(format!(
            "pentapro-extract-incomplete-{}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&base);
        fs::create_dir_all(&base).unwrap();
        let kept = base.join("kept.txt");
        let folder = base.join("collection");
        let plan = test_plan(
            vec![
                marker_step(kept.clone(), "kept", false, false),
                marker_step(base.join("undo-fails.txt"), "two", false, true),
                marker_step(base.join("run-fails.txt"), "three", true, false),
            ],
            folder.clone(),
        );
        let error = run_extract(plan, "mine").unwrap_err();
        assert_eq!(error.code, "preset_extract_incomplete");
        assert!(error.message.contains("Then couldn't put everything back:"));
        assert!(error.message.contains("injected undo failure."));
        assert!(error.message.contains(&format!(
            "Kept {}, so that nothing is lost.",
            kept.display()
        )));
        assert!(kept.is_file());
        let fix = error.fix.unwrap();
        assert!(fix.contains(&folder.display().to_string()));
        let _ = fs::remove_dir_all(&base);
    }

    #[test]
    fn extract_steps_run_in_order_and_undo_reverse_on_failure() {
        let base =
            std::env::temp_dir().join(format!("pentapro-extract-order-{}", std::process::id()));
        let _ = fs::remove_dir_all(&base);
        fs::create_dir_all(&base).unwrap();
        let first = base.join("a.txt");
        let second = base.join("b.txt");
        let folder = base.join("collection");
        let plan = test_plan(
            vec![
                marker_step(first.clone(), "a", false, false),
                marker_step(second.clone(), "b", false, false),
                marker_step(base.join("c.txt"), "c", true, false),
            ],
            folder,
        );
        let error = run_extract(plan, "mine").unwrap_err();
        assert_eq!(error.code, "preset_extract_failed");
        assert!(!first.exists());
        assert!(!second.exists());
        let _ = fs::remove_dir_all(&base);
    }
}
