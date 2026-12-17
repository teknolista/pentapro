//! Dry-run plan recorder and formatter (I5-PLAN-01..09).
//!
//! `update` performs every mutation through an [`Ops`] seam. A real run writes
//! to disk; a dry run stages the same operations, so the preview cannot drift
//! from the real effect. The plan model is deduplicated and sorted with the
//! engine comparator (I5-D-09).

use serde::Serialize;
use std::{
    collections::{BTreeMap, BTreeSet, HashMap},
    fs, io,
    path::{Path, PathBuf},
};

use super::{compare_strings, display_path, global_skills::GlobalSkillChange, to_posix};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum PlanAction {
    Add,
    Update,
    Delete,
}

impl PlanAction {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Add => "add",
            Self::Update => "update",
            Self::Delete => "delete",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct PlanChange {
    pub path: String,
    pub action: PlanAction,
    pub tool: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct PlanNote {
    pub code: String,
    pub message: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct PlanFailure {
    pub tool: String,
    pub error: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum GlobalWrite {
    Definite,
    Possible,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GlobalSkillsPlan {
    pub write: GlobalWrite,
    pub changes: Vec<GlobalSkillChange>,
    pub tool_selection_pending: Option<bool>,
}

impl Serialize for GlobalSkillsPlan {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        use serde::ser::SerializeStruct;
        let field_count = if self.tool_selection_pending.is_some() {
            3
        } else {
            2
        };
        let mut state = serializer.serialize_struct("GlobalSkillsPlan", field_count)?;
        state.serialize_field("write", &self.write)?;
        state.serialize_field("changes", &self.changes)?;
        if let Some(value) = &self.tool_selection_pending {
            if *value {
                state.serialize_field("toolSelectionPending", &true)?;
            } else {
                state.serialize_field("toolSelectionPending", value)?;
            }
        }
        state.end()
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Plan {
    pub changes: Vec<PlanChange>,
    pub notes: Vec<PlanNote>,
    pub failures: Vec<PlanFailure>,
    pub asks: bool,
    pub global_skills: Option<GlobalSkillsPlan>,
}

impl Plan {
    pub fn is_empty(&self) -> bool {
        self.changes.is_empty()
    }

    /// The pinned JSON document, with key order `changes`, `notes`, `failures`, `asks`.
    pub fn document(&self) -> PlanDocument<'_> {
        PlanDocument {
            changes: &self.changes,
            notes: &self.notes,
            failures: &self.failures,
            asks: self.asks,
            global_skills: self.global_skills.as_ref(),
        }
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct PlanDocument<'a> {
    pub changes: &'a [PlanChange],
    pub notes: &'a [PlanNote],
    pub failures: &'a [PlanFailure],
    pub asks: bool,
    #[serde(rename = "globalSkills", skip_serializing_if = "Option::is_none")]
    pub global_skills: Option<&'a GlobalSkillsPlan>,
}

/// The write seam every integration mutation goes through.
pub trait Ops {
    fn write_file(&mut self, path: &Path, content: &str, tool: &str) -> io::Result<()>;
    fn remove_file(&mut self, path: &Path, tool: &str) -> io::Result<()>;
    /// Remove a file that legitimately lives outside the project root (a home
    /// global prompt). The default stages through `remove_file` for planners.
    fn remove_global_file(&mut self, path: &Path, tool: &str) -> io::Result<()> {
        self.remove_file(path, tool)
    }
    fn remove_dir(&mut self, path: &Path, tool: &str) -> io::Result<()>;
    /// Remove a tool-owned skill directory or a tool-owned link itself without
    /// following links (used when a profile's workflows become empty).
    fn remove_skill(&mut self, path: &Path, tool: &str) -> io::Result<()>;
    fn link_skill(&mut self, link: &Path, target: &Path, tool: &str) -> io::Result<()>;
    fn move_file(&mut self, from: &Path, to: &Path, tool: &str) -> io::Result<()>;
    /// Remove now-empty parent directories up to the real run's project root.
    /// Dry-run recorders are a no-op.
    fn prune_empty_dir(&mut self, _path: &Path) {}
    fn read(&self, path: &Path) -> io::Result<String>;
    fn exists(&self, path: &Path) -> bool;
    fn is_dir(&self, path: &Path) -> bool;
    fn is_file(&self, path: &Path) -> bool;
    fn list_dir(&self, path: &Path) -> Vec<String>;
    fn link_target(&self, path: &Path) -> Option<PathBuf>;
}

/// The direct filesystem seam used by real `init`/`update` runs.
///
/// `root` enables the managed-path guard: a symlink in a managed parent (or a
/// symlinked managed file) is refused instead of followed. Without a root the
/// seam is the bare filesystem, which keeps the pure helpers/tests usable.
#[derive(Debug, Clone, Default)]
pub struct RealOps {
    root: Option<PathBuf>,
}

impl RealOps {
    pub fn at(root: impl Into<PathBuf>) -> Self {
        Self {
            root: Some(root.into()),
        }
    }

    fn guard_parents(&self, path: &Path) -> io::Result<()> {
        let Some(root) = &self.root else {
            return Ok(());
        };
        let relative = path.strip_prefix(root).map_err(|_| {
            io::Error::new(
                io::ErrorKind::PermissionDenied,
                format!("managed path escapes the project: {}", path.display()),
            )
        })?;
        let mut current = root.clone();
        for component in relative.components() {
            current.push(component.as_os_str());
            if current == path {
                break;
            }
            match fs::symlink_metadata(&current) {
                Ok(metadata) if metadata.file_type().is_symlink() => {
                    return Err(io::Error::new(
                        io::ErrorKind::PermissionDenied,
                        format!("symlinked managed path: {}", current.display()),
                    ));
                }
                Ok(_) => {}
                Err(error) if error.kind() == io::ErrorKind::NotFound => break,
                Err(error) => return Err(error),
            }
        }
        Ok(())
    }

    fn guard_file(&self, path: &Path) -> io::Result<()> {
        self.guard_parents(path)?;
        match fs::symlink_metadata(path) {
            Ok(metadata) if metadata.file_type().is_symlink() => {
                return Err(io::Error::new(
                    io::ErrorKind::PermissionDenied,
                    format!("symlinked managed path: {}", path.display()),
                ));
            }
            Ok(metadata) if !(metadata.file_type().is_file() || metadata.file_type().is_dir()) => {
                return Err(io::Error::new(
                    io::ErrorKind::PermissionDenied,
                    format!("non-regular managed path: {}", path.display()),
                ));
            }
            _ => {}
        }
        Ok(())
    }
}

fn guard_read_path(root: &Path, path: &Path) -> io::Result<()> {
    match fs::canonicalize(path) {
        Ok(canonical) => {
            let root = fs::canonicalize(root).unwrap_or_else(|_| root.to_path_buf());
            if !canonical.starts_with(&root) {
                return Err(io::Error::new(
                    io::ErrorKind::PermissionDenied,
                    format!("managed path escapes the project: {}", path.display()),
                ));
            }
            match fs::metadata(&canonical) {
                Ok(metadata) if metadata.is_file() => Ok(()),
                Ok(_) => Err(io::Error::new(
                    io::ErrorKind::PermissionDenied,
                    format!("non-regular managed path: {}", path.display()),
                )),
                Err(error) => Err(error),
            }
        }
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(()),
        Err(error) => Err(error),
    }
}

impl Ops for RealOps {
    fn write_file(&mut self, path: &Path, content: &str, _tool: &str) -> io::Result<()> {
        self.guard_file(path)?;
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        fs::write(path, content)
    }

    fn remove_file(&mut self, path: &Path, _tool: &str) -> io::Result<()> {
        self.guard_file(path)?;
        match fs::remove_file(path) {
            Ok(()) => Ok(()),
            Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(()),
            Err(error) => Err(error),
        }
    }

    fn remove_global_file(&mut self, path: &Path, _tool: &str) -> io::Result<()> {
        match fs::remove_file(path) {
            Ok(()) => Ok(()),
            Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(()),
            Err(error) => Err(error),
        }
    }

    fn remove_dir(&mut self, path: &Path, _tool: &str) -> io::Result<()> {
        self.guard_file(path)?;
        match fs::remove_dir_all(path) {
            Ok(()) => Ok(()),
            Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(()),
            Err(error) => Err(error),
        }
    }

    fn remove_skill(&mut self, path: &Path, _tool: &str) -> io::Result<()> {
        self.guard_parents(path)?;
        match fs::symlink_metadata(path) {
            Ok(metadata) if metadata.file_type().is_symlink() => {
                #[cfg(unix)]
                {
                    fs::remove_file(path)
                }
                #[cfg(not(unix))]
                {
                    fs::remove_dir(path).or_else(|_| fs::remove_file(path))
                }
            }
            Ok(metadata) if metadata.is_file() => fs::remove_file(path),
            Ok(metadata) if metadata.is_dir() => fs::remove_dir_all(path),
            Ok(_) => Err(io::Error::new(
                io::ErrorKind::PermissionDenied,
                format!("non-regular managed path: {}", path.display()),
            )),
            Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(()),
            Err(error) => Err(error),
        }
    }

    fn link_skill(&mut self, link: &Path, target: &Path, _tool: &str) -> io::Result<()> {
        self.guard_parents(link)?;
        create_skill_link(link, target)
    }

    fn prune_empty_dir(&mut self, path: &Path) {
        let Some(root) = &self.root else {
            return;
        };
        let mut current = path.to_path_buf();
        while current != *root && current.starts_with(root) {
            if !super::reaches_without_link_path(root, &current) {
                break;
            }
            if fs::symlink_metadata(&current)
                .map(|meta| meta.file_type().is_symlink())
                .unwrap_or(false)
            {
                break;
            }
            if fs::remove_dir(&current).is_err() {
                break;
            }
            match current.parent() {
                Some(parent) if parent != current => current = parent.to_path_buf(),
                _ => break,
            }
        }
    }

    fn move_file(&mut self, from: &Path, to: &Path, _tool: &str) -> io::Result<()> {
        self.guard_file(from)?;
        self.guard_file(to)?;
        if to.exists() {
            return Err(io::Error::new(
                io::ErrorKind::AlreadyExists,
                to.display().to_string(),
            ));
        }
        if let Some(parent) = to.parent() {
            fs::create_dir_all(parent)?;
        }
        fs::rename(from, to)
    }

    fn read(&self, path: &Path) -> io::Result<String> {
        if let Some(root) = &self.root {
            guard_read_path(root, path)?;
        }
        fs::read_to_string(path)
    }

    fn exists(&self, path: &Path) -> bool {
        fs::symlink_metadata(path).is_ok()
    }

    fn is_dir(&self, path: &Path) -> bool {
        fs::metadata(path)
            .map(|meta| meta.is_dir())
            .unwrap_or(false)
    }

    fn is_file(&self, path: &Path) -> bool {
        fs::symlink_metadata(path)
            .map(|meta| meta.file_type().is_file())
            .unwrap_or(false)
    }

    fn list_dir(&self, path: &Path) -> Vec<String> {
        let mut names: Vec<String> = fs::read_dir(path)
            .map(|entries| {
                entries
                    .filter_map(Result::ok)
                    .map(|entry| entry.file_name().to_string_lossy().into_owned())
                    .collect()
            })
            .unwrap_or_default();
        names.sort();
        names
    }

    fn link_target(&self, path: &Path) -> Option<PathBuf> {
        fs::read_link(path).ok()
    }
}

/// The relative link text the pinned installer writes.
pub fn skill_link_text(link: &Path, target: &Path) -> PathBuf {
    // Resolve the project root as `<root>/.agents/skills/<skill>` and make the
    // link relative to the folder it sits in.
    let project = target
        .parent()
        .and_then(Path::parent)
        .and_then(Path::parent)
        .unwrap_or_else(|| Path::new("."));
    let real_project = real_or_self(project);
    let real_target = real_project.join(target.strip_prefix(project).unwrap_or(target));
    let real_parent = real_or_self(link.parent().unwrap_or_else(|| Path::new(".")));
    relative_path(&real_parent, &real_target)
}

fn real_or_self(path: &Path) -> PathBuf {
    fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf())
}

fn relative_path(from: &Path, to: &Path) -> PathBuf {
    let from: Vec<_> = from.components().collect();
    let to: Vec<_> = to.components().collect();
    let common = from
        .iter()
        .zip(to.iter())
        .take_while(|(left, right)| left == right)
        .count();
    let mut result = PathBuf::new();
    for _ in common..from.len() {
        result.push("..");
    }
    for component in &to[common..] {
        result.push(component.as_os_str());
    }
    result
}

#[cfg(unix)]
fn create_skill_link(link: &Path, target: &Path) -> io::Result<()> {
    use std::os::unix::fs::symlink;
    if link.exists() || fs::symlink_metadata(link).is_ok() {
        fs::remove_dir_all(link).or_else(|_| fs::remove_file(link))?;
    }
    if let Some(parent) = link.parent() {
        fs::create_dir_all(parent)?;
    }
    match symlink(skill_link_text(link, target), link) {
        Ok(()) => Ok(()),
        Err(_) => copy_skill(link, target),
    }
}

#[cfg(not(unix))]
fn create_skill_link(link: &Path, target: &Path) -> io::Result<()> {
    copy_skill(link, target)
}

fn copy_skill(link: &Path, target: &Path) -> io::Result<()> {
    fs::create_dir_all(link)?;
    let skill = target.join("SKILL.md");
    if skill.exists() {
        fs::copy(&skill, link.join("SKILL.md"))?;
    }
    let references = target.join("references");
    if references.is_dir() {
        let destination = link.join("references");
        fs::create_dir_all(&destination)?;
        for entry in fs::read_dir(&references)? {
            let entry = entry?;
            if entry.file_type()?.is_file() {
                fs::copy(entry.path(), destination.join(entry.file_name()))?;
            }
        }
    }
    Ok(())
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum Stage {
    File(String),
    Deleted,
    Directory,
}

/// A plan recorder: stages operations and answers reads from the staged tree.
pub struct Recorder {
    project: PathBuf,
    home: Option<PathBuf>,
    staged: HashMap<PathBuf, Stage>,
    links: HashMap<PathBuf, PathBuf>,
    touched: BTreeMap<PathBuf, String>,
    notes: Vec<PlanNote>,
    failures: Vec<PlanFailure>,
}

impl Recorder {
    pub fn new(project: impl Into<PathBuf>, home: Option<PathBuf>) -> Self {
        Self {
            project: project.into(),
            home,
            staged: HashMap::new(),
            links: HashMap::new(),
            touched: BTreeMap::new(),
            notes: Vec::new(),
            failures: Vec::new(),
        }
    }

    pub fn add_note(&mut self, code: &str, message: impl Into<String>) {
        if self.notes.iter().any(|note| note.code == code) {
            return;
        }
        self.notes.push(PlanNote {
            code: code.to_owned(),
            message: message.into(),
        });
    }

    pub fn add_failure(&mut self, tool: &str, error: impl Into<String>) {
        self.failures.push(PlanFailure {
            tool: tool.to_owned(),
            error: error.into(),
        });
    }

    fn stage(&mut self, path: &Path, stage: Stage, tool: &str) {
        self.staged.insert(strip_curdir(path), stage);
        self.touched.insert(strip_curdir(path), tool.to_owned());
    }

    fn staged_entry(&self, path: &Path) -> Option<&Stage> {
        self.staged.get(&strip_curdir(path))
    }

    /// Fail the way the real create/unlink would when an ancestor is a file.
    fn probe_creatable_in(&self, directory: &Path) -> io::Result<()> {
        let mut current = strip_curdir(directory);
        loop {
            match self.staged_entry(&current) {
                Some(Stage::File(_)) => {
                    return Err(io::Error::new(
                        io::ErrorKind::NotADirectory,
                        current.display().to_string(),
                    ));
                }
                Some(Stage::Directory) => return Ok(()),
                Some(Stage::Deleted) => {}
                None => {
                    if self.link_target(&current).is_some() {
                        return Ok(());
                    }
                    match fs::metadata(&current) {
                        Ok(metadata) if metadata.is_dir() => return Ok(()),
                        Ok(_) => {
                            return Err(io::Error::new(
                                io::ErrorKind::NotADirectory,
                                current.display().to_string(),
                            ));
                        }
                        Err(_) => {}
                    }
                }
            }
            match current.parent() {
                Some(parent) if parent != current => current = parent.to_path_buf(),
                _ => return Ok(()),
            }
        }
    }

    fn blocked(&self, path: &Path) -> bool {
        let mut current = strip_curdir(path);
        loop {
            if let Some(Stage::Deleted) = self.staged.get(&current) {
                return true;
            }
            match current.parent() {
                Some(parent) if parent != current => current = parent.to_path_buf(),
                _ => return false,
            }
        }
    }

    fn files_under(&self, directory: &Path) -> Vec<PathBuf> {
        let mut files = Vec::new();
        collect_files(directory, &mut files);
        let prefix = format!("{}/", strip_curdir(directory).display());
        for (path, stage) in &self.staged {
            if matches!(stage, Stage::File(_))
                && path.display().to_string().starts_with(&prefix)
                && !self.blocked(path)
            {
                files.push(path.clone());
            }
        }
        files.sort();
        files.dedup();
        files
    }

    /// The plan, comparing the tree on disk with how the recorder leaves it.
    pub fn get_plan(&self) -> Plan {
        let mut by_path: HashMap<String, PlanChange> = HashMap::new();
        for (path, tool) in &self.touched {
            let before = original_entry(path);
            let after = if let Some(target) = self.links.get(path) {
                Some(format!(
                    "symlink:{}",
                    skill_link_text(path, target).display()
                ))
            } else if self.blocked(path) {
                Some("deleted".to_owned())
            } else {
                match self.staged_entry(path) {
                    Some(Stage::File(content)) => Some(content.clone()),
                    Some(Stage::Deleted) => Some("deleted".to_owned()),
                    Some(Stage::Directory) => None,
                    None => {
                        if self.blocked(path) {
                            Some("deleted".to_owned())
                        } else {
                            None
                        }
                    }
                }
            };
            let action = match after.as_deref() {
                None => continue,
                Some("deleted") => {
                    if before.is_some() {
                        PlanAction::Delete
                    } else {
                        continue;
                    }
                }
                Some(_) => match &before {
                    None => PlanAction::Add,
                    Some(previous) if previous != after.as_ref().unwrap() => PlanAction::Update,
                    Some(_) => continue,
                },
            };
            let display = display_path(&self.project, self.home.as_deref(), path);
            by_path.insert(
                display.clone(),
                PlanChange {
                    path: display,
                    action,
                    tool: tool.clone(),
                },
            );
        }
        let mut changes: Vec<PlanChange> = by_path.into_values().collect();
        changes.sort_by(|left, right| compare_strings(&left.path, &right.path));
        Plan {
            changes,
            notes: self.notes.clone(),
            failures: self.failures.clone(),
            asks: false,
            global_skills: None,
        }
    }
}

impl Ops for Recorder {
    fn write_file(&mut self, path: &Path, content: &str, tool: &str) -> io::Result<()> {
        if self.is_dir(path) {
            return Err(io::Error::new(
                io::ErrorKind::IsADirectory,
                path.display().to_string(),
            ));
        }
        if let Some(parent) = path.parent() {
            self.probe_creatable_in(parent)?;
        }
        self.stage(path, Stage::File(content.to_owned()), tool);
        Ok(())
    }

    fn remove_file(&mut self, path: &Path, tool: &str) -> io::Result<()> {
        if self.is_dir(path) {
            return Err(io::Error::new(
                io::ErrorKind::IsADirectory,
                path.display().to_string(),
            ));
        }
        if let Some(parent) = path.parent() {
            self.probe_creatable_in(parent)?;
        }
        self.stage(path, Stage::Deleted, tool);
        Ok(())
    }

    fn remove_dir(&mut self, path: &Path, tool: &str) -> io::Result<()> {
        if let Some(target) = self.links.remove(&strip_curdir(path)) {
            let _ = target;
            self.stage(path, Stage::Deleted, tool);
            return Ok(());
        }
        if self.link_target(path).is_some() {
            self.stage(path, Stage::Deleted, tool);
            return Ok(());
        }
        for file in self.files_under(path) {
            self.stage(&file, Stage::Deleted, tool);
        }
        self.stage(path, Stage::Deleted, tool);
        Ok(())
    }

    fn remove_skill(&mut self, path: &Path, tool: &str) -> io::Result<()> {
        let path = strip_curdir(path);
        if let Some(target) = self.links.remove(&path) {
            let _ = target;
            self.stage(&path, Stage::Deleted, tool);
            return Ok(());
        }
        if self.link_target(&path).is_some() {
            self.stage(&path, Stage::Deleted, tool);
            return Ok(());
        }
        if self.is_dir(&path) {
            for file in self.files_under(&path) {
                self.stage(&file, Stage::Deleted, tool);
            }
        }
        self.stage(&path, Stage::Deleted, tool);
        Ok(())
    }

    fn link_skill(&mut self, link: &Path, target: &Path, tool: &str) -> io::Result<()> {
        let link = strip_curdir(link);
        if self.link_target(&link).is_some() {
            if let Some(existing) = self.links.get(&link) {
                if existing == target {
                    return Ok(());
                }
            }
            if self.link_target(&link).as_deref() == Some(target) {
                return Ok(());
            }
            self.stage(&link, Stage::Deleted, tool);
        } else if self.is_dir(&link) {
            for file in self.files_under(&link) {
                self.stage(&file, Stage::Deleted, tool);
            }
            self.stage(&link, Stage::Deleted, tool);
        } else if self.exists(&link) {
            self.stage(&link, Stage::Deleted, tool);
        }
        if let Some(parent) = link.parent() {
            self.probe_creatable_in(parent)?;
        }
        self.links.insert(link.clone(), target.to_path_buf());
        self.touched.insert(link, tool.to_owned());
        Ok(())
    }

    fn move_file(&mut self, from: &Path, to: &Path, tool: &str) -> io::Result<()> {
        if let Some(parent) = to.parent() {
            self.probe_creatable_in(parent)?;
        }
        if self.is_dir(from) {
            let files = self.files_under(from);
            let contents: Vec<(PathBuf, String)> = files
                .iter()
                .map(|file| Ok((file.clone(), self.read(file)?)))
                .collect::<io::Result<_>>()?;
            for file in &files {
                self.stage(file, Stage::Deleted, tool);
            }
            self.stage(from, Stage::Deleted, tool);
            self.stage(to, Stage::Directory, tool);
            for (file, content) in contents {
                let relative = file.strip_prefix(from).unwrap_or(&file);
                self.stage(&to.join(relative), Stage::File(content), tool);
            }
            return Ok(());
        }
        let content = self.read(from)?;
        self.stage(from, Stage::Deleted, tool);
        self.stage(to, Stage::File(content), tool);
        Ok(())
    }

    fn read(&self, path: &Path) -> io::Result<String> {
        if self.blocked(path) {
            return Err(io::Error::new(
                io::ErrorKind::NotFound,
                path.display().to_string(),
            ));
        }
        match self.staged_entry(path) {
            Some(Stage::File(content)) => Ok(content.clone()),
            Some(Stage::Deleted) => Err(io::Error::new(
                io::ErrorKind::NotFound,
                path.display().to_string(),
            )),
            Some(Stage::Directory) => Err(io::Error::new(
                io::ErrorKind::IsADirectory,
                path.display().to_string(),
            )),
            None => {
                let absolute = if path.is_absolute() {
                    path.to_path_buf()
                } else {
                    self.project.join(strip_curdir(path))
                };
                if absolute.starts_with(&self.project) {
                    guard_read_path(&self.project, &absolute)?;
                }
                fs::read_to_string(path)
            }
        }
    }

    fn exists(&self, path: &Path) -> bool {
        if self.blocked(path) {
            return false;
        }
        if self.links.contains_key(&strip_curdir(path)) {
            return true;
        }
        match self.staged_entry(path) {
            Some(Stage::Deleted) => false,
            Some(_) => true,
            None => fs::symlink_metadata(path).is_ok(),
        }
    }

    fn is_dir(&self, path: &Path) -> bool {
        if self.blocked(path) {
            return false;
        }
        match self.staged_entry(path) {
            Some(Stage::Directory) => true,
            Some(Stage::File(_)) | Some(Stage::Deleted) => false,
            None => fs::metadata(path)
                .map(|meta| meta.is_dir())
                .unwrap_or(false),
        }
    }

    fn is_file(&self, path: &Path) -> bool {
        if self.blocked(path) {
            return false;
        }
        if self.links.contains_key(&strip_curdir(path)) {
            return false;
        }
        match self.staged_entry(path) {
            Some(Stage::File(_)) => true,
            Some(Stage::Directory) | Some(Stage::Deleted) => false,
            None => fs::symlink_metadata(path)
                .map(|meta| meta.file_type().is_file())
                .unwrap_or(false),
        }
    }

    fn list_dir(&self, path: &Path) -> Vec<String> {
        let mut names: BTreeSet<String> = BTreeSet::new();
        if let Ok(entries) = fs::read_dir(path) {
            for entry in entries.flatten() {
                names.insert(entry.file_name().to_string_lossy().into_owned());
            }
        }
        let prefix = format!("{}/", strip_curdir(path).display());
        for key in self.staged.keys().chain(self.links.keys()) {
            let text = key.display().to_string();
            if let Some(rest) = text.strip_prefix(&prefix) {
                if let Some(name) = rest.split('/').next() {
                    if !name.is_empty() {
                        names.insert(name.to_owned());
                    }
                }
            }
        }
        names.into_iter().collect()
    }

    fn link_target(&self, path: &Path) -> Option<PathBuf> {
        if let Some(target) = self.links.get(&strip_curdir(path)) {
            return Some(target.clone());
        }
        if self.staged.contains_key(&strip_curdir(path)) || self.blocked(path) {
            return None;
        }
        fs::read_link(path).ok()
    }
}

fn strip_curdir(path: &Path) -> PathBuf {
    path.components().collect()
}

fn collect_files(directory: &Path, out: &mut Vec<PathBuf>) {
    let Ok(entries) = fs::read_dir(directory) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        let Ok(file_type) = entry.file_type() else {
            continue;
        };
        if file_type.is_dir() {
            collect_files(&path, out);
        } else {
            out.push(path);
        }
    }
}

/// What is on disk now: file content, `symlink:<target>`, or `None` (absent or
/// a directory).
fn original_entry(path: &Path) -> Option<String> {
    match fs::metadata(path) {
        Ok(metadata) if metadata.is_file() => {}
        Ok(_) => return None,
        Err(_) => {
            return fs::read_link(path)
                .ok()
                .map(|target| format!("symlink:{}", target.display()));
        }
    }
    fs::read_to_string(path).ok()
}

/// The pinned human rendering of a plan (I5-PLAN-04 + I17 global plan).
pub fn format_human(plan: &Plan) -> String {
    let mut lines: Vec<String> = Vec::new();
    let global_note = plan.notes.iter().find(|note| note.code == "global-skills");
    if plan.changes.is_empty() {
        if plan.global_skills.is_none() && global_note.is_none() {
            lines.push("No changes: skills are up to date.".to_owned());
        }
    } else {
        lines.push(format!("{} file(s) would change:", plan.changes.len()));
        let width = plan
            .changes
            .iter()
            .map(|change| change.action.as_str().len())
            .max()
            .unwrap_or(0);
        for change in &plan.changes {
            lines.push(format!(
                "  {:<width$}  {}  ({})",
                change.action.as_str(),
                change.path,
                change.tool,
                width = width
            ));
        }
    }
    if let Some(global) = &plan.global_skills {
        if !lines.is_empty() {
            lines.push(String::new());
        }
        if global.tool_selection_pending == Some(true) {
            lines.push("If you set up global skills:".to_owned());
            lines.push(
                "Only shared files are shown. Setup checks tool folders for edits after you choose your tools."
                    .to_owned(),
            );
        } else {
            lines.push(
                global_note
                    .map(|note| note.message.clone())
                    .unwrap_or_else(|| "If you switch to global skills:".to_owned()),
            );
        }
        for change in &global.changes {
            let action = format!("{:<6}", change.action.as_str());
            let edit = if change.edit.as_str() == "clean" {
                String::new()
            } else {
                format!(" ({})", change.edit.as_str())
            };
            lines.push(format!("  {action}  {}{edit}", change.path));
        }
    }
    for note in &plan.notes {
        if plan.global_skills.is_some() && note.code == "global-skills" {
            continue;
        }
        if !lines.is_empty() {
            lines.push(String::new());
        }
        lines.push(format!("Note: {}", note.message));
    }
    for failure in &plan.failures {
        lines.push(String::new());
        lines.push(format!("Would fail: {} ({})", failure.tool, failure.error));
    }
    lines.join("\n")
}

/// Normalize a path for plan output when the command layer already has one.
pub fn plan_path(project: &Path, home: Option<&Path>, path: &Path) -> String {
    display_path(project, home, path)
}

/// POSIX rendering helper re-exported for the flows.
pub fn posix(path: &Path) -> String {
    to_posix(path)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn comparator_is_case_insensitive_then_codepoint() {
        assert_eq!(
            compare_strings("references/a.md", "SKILL.md"),
            std::cmp::Ordering::Less
        );
        assert_eq!(
            compare_strings("References/a.md", "references/b.md"),
            std::cmp::Ordering::Less
        );
        assert_eq!(compare_strings("a", "A"), std::cmp::Ordering::Greater);
    }

    #[test]
    fn action_serializes_lowercase() {
        assert_eq!(serde_json::to_string(&PlanAction::Add).unwrap(), "\"add\"");
        assert_eq!(
            serde_json::to_string(&PlanAction::Delete).unwrap(),
            "\"delete\""
        );
    }

    #[test]
    fn human_plan_matches_pinned_shape() {
        let plan = Plan {
            changes: vec![
                PlanChange {
                    path: "a.md".to_owned(),
                    action: PlanAction::Add,
                    tool: "claude".to_owned(),
                },
                PlanChange {
                    path: "b.md".to_owned(),
                    action: PlanAction::Update,
                    tool: "cursor".to_owned(),
                },
            ],
            notes: vec![PlanNote {
                code: "legacy-artifacts".to_owned(),
                message: "note".to_owned(),
            }],
            failures: vec![],
            asks: false,
            global_skills: None,
        };
        let text = format_human(&plan);
        assert!(text.starts_with("2 file(s) would change:\n"));
        assert!(text.contains("  add     a.md  (claude)"));
        assert!(text.contains("Note: note"));
    }
}
