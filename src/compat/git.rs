//! Bounded, read-only Git probes.
//!
//! Only fixed argv runs here: no shell, no network-capable command, no clone,
//! fetch, pull or push. Probes have a 15 s timeout, a 16 MiB output cap and
//! reader threads so a large `git status` cannot deadlock on a full pipe. A
//! degraded probe yields `None` (unknown), never `false`.

use std::{
    ffi::OsStr,
    io::Read,
    path::Path,
    process::{Child, Command, Stdio},
    thread,
    time::{Duration, Instant},
};

const PROBE_TIMEOUT: Duration = Duration::from_secs(15);
const WRITE_TIMEOUT: Duration = Duration::from_secs(120);
const TERMINATE_GRACE: Duration = Duration::from_secs(5);
const OUTPUT_CAP: usize = 16 * 1024 * 1024;

/// Repository-location environment variables that can point Git at a
/// repository other than the `-C` target. Git sets some of these for hooks.
pub const GIT_REPO_LOCATION_ENV_VARS: [&str; 6] = [
    "GIT_DIR",
    "GIT_WORK_TREE",
    "GIT_INDEX_FILE",
    "GIT_OBJECT_DIRECTORY",
    "GIT_ALTERNATE_OBJECT_DIRECTORIES",
    "GIT_COMMON_DIR",
];

enum Probe {
    Output(String),
    Exit(Option<i32>),
    Missing,
    Failed,
}

fn read_capped(mut reader: impl Read) -> (Vec<u8>, bool) {
    let mut collected = Vec::new();
    let mut buffer = [0u8; 8192];
    let mut overflow = false;
    loop {
        match reader.read(&mut buffer) {
            Ok(0) => break,
            Ok(read) => {
                if collected.len() + read > OUTPUT_CAP {
                    overflow = true;
                    let room = OUTPUT_CAP.saturating_sub(collected.len());
                    collected.extend_from_slice(&buffer[..read.min(room)]);
                } else {
                    collected.extend_from_slice(&buffer[..read]);
                }
            }
            Err(_) => break,
        }
    }
    (collected, overflow)
}

fn degraded_probe_warning(root: &Path, args: &[&str]) -> String {
    format!(
        "Warning: git {} did not complete in {}; store Git facts are unavailable for this run.",
        args.join(" "),
        root.display()
    )
}

fn probe(root: &Path, args: &[&str], scrub_repository_env: bool) -> Probe {
    let mut command = Command::new("git");
    command
        .arg("-C")
        .arg(root)
        .args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    if scrub_repository_env {
        for variable in GIT_REPO_LOCATION_ENV_VARS {
            command.env_remove(variable);
        }
    }

    let mut child = match command.spawn() {
        Ok(child) => child,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Probe::Missing,
        Err(_) => return Probe::Failed,
    };
    let Some(stdout) = child.stdout.take() else {
        return Probe::Failed;
    };
    let Some(stderr) = child.stderr.take() else {
        return Probe::Failed;
    };
    let stdout_reader = thread::spawn(move || read_capped(stdout));
    let stderr_reader = thread::spawn(move || read_capped(stderr));

    let deadline = Instant::now() + PROBE_TIMEOUT;
    let status = loop {
        match child.try_wait() {
            Ok(Some(status)) => break Some(status),
            Ok(None) => {
                if Instant::now() >= deadline {
                    let _ = child.kill();
                    let _ = child.wait();
                    break None;
                }
                thread::sleep(Duration::from_millis(10));
            }
            Err(_) => {
                let _ = child.kill();
                let _ = child.wait();
                break None;
            }
        }
    };

    let (stdout, stdout_overflow) = stdout_reader.join().unwrap_or_default();
    let (_, stderr_overflow) = stderr_reader.join().unwrap_or_default();

    let Some(status) = status else {
        eprintln!("{}", degraded_probe_warning(root, args));
        return Probe::Failed;
    };
    if stdout_overflow || stderr_overflow {
        eprintln!("{}", degraded_probe_warning(root, args));
        return Probe::Failed;
    }
    if status.success() {
        Probe::Output(String::from_utf8_lossy(&stdout).into_owned())
    } else {
        Probe::Exit(status.code())
    }
}

pub fn is_git_repository_at_root(root: &Path) -> bool {
    match std::fs::metadata(root.join(".git")) {
        Ok(metadata) => metadata.is_dir() || metadata.is_file(),
        Err(_) => false,
    }
}

/// The configured `origin` URL from local config only. Repository-location
/// variables are removed so a hook-inherited override cannot substitute
/// another repository.
pub fn origin_url(root: &Path) -> Option<String> {
    match probe(root, &["remote", "get-url", "origin"], true) {
        Probe::Output(output) => {
            let url = output.trim();
            if url.is_empty() {
                None
            } else {
                Some(url.to_owned())
            }
        }
        _ => None,
    }
}

/// Local upstream tracking drift (`@{upstream}...HEAD`): `(behind, ahead)`.
/// Null when there is no repository, no upstream, detached HEAD, degraded Git
/// or parseable counts are unavailable.
pub fn tracking_drift(root: &Path) -> Option<(u64, u64)> {
    match probe(
        root,
        &["rev-list", "--left-right", "--count", "@{upstream}...HEAD"],
        false,
    ) {
        Probe::Output(output) => {
            let mut parts = output.split_whitespace();
            let behind = parts.next()?.parse::<u64>().ok()?;
            let ahead = parts.next()?.parse::<u64>().ok()?;
            if parts.next().is_some() {
                return None;
            }
            Some((behind, ahead))
        }
        _ => None,
    }
}

pub fn has_commits(root: &Path) -> Option<bool> {
    match probe(root, &["rev-parse", "--verify", "--quiet", "HEAD"], false) {
        Probe::Output(_) => Some(true),
        Probe::Exit(Some(1)) => Some(false),
        _ => None,
    }
}

fn output_fact(root: &Path, args: &[&str]) -> Option<bool> {
    match probe(root, args, false) {
        Probe::Output(output) => Some(!output.trim().is_empty()),
        _ => None,
    }
}

pub fn has_uncommitted_changes(root: &Path) -> Option<bool> {
    output_fact(root, &["status", "--porcelain"])
}

pub fn has_remote(root: &Path) -> Option<bool> {
    output_fact(root, &["remote"])
}

pub fn directory_has_tracked_files(root: &Path, relative_dir: &str) -> Option<bool> {
    output_fact(root, &["ls-files", "--", relative_dir])
}

/// Git write failures. Writes are bounded at 120 s and are never killed with
/// SIGKILL during a commit: git traps SIGTERM to remove `.git/index.lock`.
#[derive(Debug)]
pub enum GitWriteError {
    Missing,
    Failed(String),
    TimedOut(String),
}

impl GitWriteError {
    pub fn message(&self) -> String {
        match self {
            Self::Missing => "git is not available".to_owned(),
            Self::Failed(message) | Self::TimedOut(message) => message.clone(),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GitIdentityError {
    Missing,
    Unusable,
}

fn wait_for_child(child: &mut Child, timeout: Duration) -> Option<std::process::ExitStatus> {
    let deadline = Instant::now() + timeout;
    loop {
        match child.try_wait() {
            Ok(Some(status)) => return Some(status),
            Ok(None) => {
                if Instant::now() >= deadline {
                    return None;
                }
                thread::sleep(Duration::from_millis(10));
            }
            Err(_) => return None,
        }
    }
}

#[cfg(unix)]
fn terminate_gracefully(child: &mut Child) {
    unsafe extern "C" {
        fn kill(pid: i32, signal: i32) -> i32;
    }
    // SAFETY: `kill` only signals the child process this call owns. SIGTERM
    // lets git clean up its index lock; we never escalate to SIGKILL here.
    unsafe {
        kill(child.id() as i32, 15);
    }
}

#[cfg(not(unix))]
fn terminate_gracefully(child: &mut Child) {
    let _ = child.kill();
}

fn run_write<S: AsRef<OsStr>>(root: &Path, args: &[S]) -> Result<(), GitWriteError> {
    let mut child = Command::new("git")
        .current_dir(root)
        .args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|error| {
            if error.kind() == std::io::ErrorKind::NotFound {
                GitWriteError::Missing
            } else {
                GitWriteError::Failed(error.to_string())
            }
        })?;

    let Some(stdout) = child.stdout.take() else {
        return Err(GitWriteError::Failed("git stdout unavailable".to_owned()));
    };
    let Some(stderr) = child.stderr.take() else {
        return Err(GitWriteError::Failed("git stderr unavailable".to_owned()));
    };
    let stdout_reader = thread::spawn(move || read_capped(stdout));
    let stderr_reader = thread::spawn(move || read_capped(stderr));
    let command = args
        .iter()
        .map(|argument| argument.as_ref().to_string_lossy())
        .collect::<Vec<_>>()
        .join(" ");

    let Some(status) = wait_for_child(&mut child, WRITE_TIMEOUT) else {
        terminate_gracefully(&mut child);
        if wait_for_child(&mut child, TERMINATE_GRACE).is_none() {
            // Do not SIGKILL a commit that is still unwinding. Detach the
            // waiter so git can finish its own cleanup after SIGTERM.
            let _ = thread::spawn(move || {
                let _ = child.wait();
            });
            return Err(GitWriteError::TimedOut(format!(
                "git {command} did not complete within {} seconds",
                WRITE_TIMEOUT.as_secs()
            )));
        }
        return Err(GitWriteError::TimedOut(format!(
            "git {command} did not complete within {} seconds",
            WRITE_TIMEOUT.as_secs()
        )));
    };

    let (_stdout, stdout_overflow) = stdout_reader.join().unwrap_or_default();
    let (stderr, stderr_overflow) = stderr_reader.join().unwrap_or_default();
    if stdout_overflow || stderr_overflow {
        return Err(GitWriteError::Failed(format!(
            "git {command} exceeded the output limit"
        )));
    }
    if status.success() {
        return Ok(());
    }

    let detail = String::from_utf8_lossy(&stderr).trim().to_owned();
    let message = if detail.is_empty() {
        format!("git {command} exited with status {status}")
    } else {
        detail
    };
    Err(GitWriteError::Failed(message))
}

/// Initialize a repository when the root does not already have one. Returns
/// whether this call created it.
pub fn init_repository(root: &Path) -> Result<bool, GitWriteError> {
    if is_git_repository_at_root(root) {
        return Ok(false);
    }
    run_write(root, &["init"])?;
    Ok(true)
}

/// `git var` resolves identity exactly as the initial commit would, before any
/// file is created.
pub fn assert_commit_identity(probe_cwd: &Path) -> Result<(), GitIdentityError> {
    for ident_var in ["GIT_COMMITTER_IDENT", "GIT_AUTHOR_IDENT"] {
        match probe(probe_cwd, &["var", ident_var], false) {
            Probe::Output(_) => {}
            Probe::Missing => return Err(GitIdentityError::Missing),
            Probe::Exit(_) | Probe::Failed => return Err(GitIdentityError::Unusable),
        }
    }
    Ok(())
}

fn unstage_store_files<S: AsRef<OsStr>>(root: &Path, pathspecs: &[S]) {
    let mut args: Vec<&OsStr> = vec![
        OsStr::new("rm"),
        OsStr::new("--cached"),
        OsStr::new("-r"),
        OsStr::new("-f"),
        OsStr::new("-q"),
        OsStr::new("--"),
    ];
    args.extend(pathspecs.iter().map(AsRef::as_ref));
    let _ = run_write(root, &args);
}

/// Index-preserving initial commit. The pathspec on `commit` keeps files the
/// user had already staged out of this commit; they stay staged.
pub fn commit_store_files(
    root: &Path,
    id: &str,
    pathspecs: &[String],
) -> Result<bool, GitWriteError> {
    if pathspecs.is_empty() {
        return Ok(false);
    }

    let mut add = vec!["add".to_owned(), "--".to_owned()];
    add.extend(pathspecs.iter().cloned());
    if let Err(error) = run_write(root, &add) {
        unstage_store_files(root, pathspecs);
        return Err(error);
    }

    let mut commit = vec![
        "commit".to_owned(),
        "-m".to_owned(),
        format!("Initialize OpenSpec store {id}"),
        "--".to_owned(),
    ];
    commit.extend(pathspecs.iter().cloned());
    match run_write(root, &commit) {
        Ok(_) => Ok(true),
        Err(error) => {
            unstage_store_files(root, pathspecs);
            Err(error)
        }
    }
}

/// `git rev-parse --show-toplevel` for setup's nested-repository guard.
pub fn top_level(root: &Path) -> Option<String> {
    match probe(root, &["rev-parse", "--show-toplevel"], false) {
        Probe::Output(output) => {
            let top = output.trim();
            if top.is_empty() {
                None
            } else {
                Some(top.to_owned())
            }
        }
        _ => None,
    }
}

/// The last path segment of an origin URL, without host or `.git` suffix.
pub fn repo_name_from_git_url(url: &str) -> Option<String> {
    let trimmed = url.trim();
    let lower = trimmed.to_ascii_lowercase();
    let without_suffix = if lower.ends_with(".git/") {
        &trimmed[..trimmed.len() - 5]
    } else if lower.ends_with(".git") {
        &trimmed[..trimmed.len() - 4]
    } else {
        trimmed
    };

    let url_like = regex::Regex::new(r"(?i)^[a-z][a-z0-9+.-]*://[^/]+(?:/(.*))?$")
        .expect("url-like regex")
        .captures(without_suffix);
    let path = if let Some(captures) = url_like {
        captures.get(1).map(|capture| capture.as_str().to_owned())?
    } else {
        let scp_like = regex::Regex::new(r"^(?:[A-Za-z0-9_.-]+@)?[A-Za-z0-9_.-]+:(.+)$")
            .expect("scp-like regex")
            .captures(without_suffix)?;
        scp_like[1].to_owned()
    };

    let last = path.rsplit('/').find(|segment| !segment.is_empty())?;
    if last == "." || last == ".." {
        return None;
    }
    Some(last.to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{
        fs,
        path::PathBuf,
        sync::atomic::{AtomicUsize, Ordering},
    };

    static NEXT: AtomicUsize = AtomicUsize::new(0);

    struct Temp(PathBuf);

    impl Temp {
        fn new() -> Self {
            let path = std::env::temp_dir().join(format!(
                "pentapro-i4-git-{}-{}",
                std::process::id(),
                NEXT.fetch_add(1, Ordering::Relaxed)
            ));
            fs::create_dir_all(&path).expect("temp dir");
            Self(path)
        }
    }

    impl Drop for Temp {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn degraded_probe_warning_matches_the_pinned_shape() {
        let warning = degraded_probe_warning(Path::new("/tmp/store"), &["status", "--porcelain"]);
        assert_eq!(
            warning,
            "Warning: git status --porcelain did not complete in /tmp/store; store Git facts are unavailable for this run."
        );
    }

    fn git(root: &Path, args: &[&str]) {
        let status = Command::new("git")
            .arg("-C")
            .arg(root)
            .args(args)
            .env("GIT_AUTHOR_NAME", "Store Test")
            .env("GIT_AUTHOR_EMAIL", "store@example.test")
            .env("GIT_COMMITTER_NAME", "Store Test")
            .env("GIT_COMMITTER_EMAIL", "store@example.test")
            .status()
            .expect("git");
        assert!(status.success(), "git {args:?} failed");
    }

    #[test]
    fn repo_names_follow_the_pinned_spellings() {
        let cases = [
            ("git@github.com:user/repo.git", Some("repo")),
            ("https://github.com/user/repo.git", Some("repo")),
            ("ssh://git@github.com/user/repo.git", Some("repo")),
            ("https://github.com/user/repo", Some("repo")),
            ("https://github.com/user/repo/", Some("repo")),
            ("git@github.com:user/MyRepo.git", Some("MyRepo")),
            ("https://github.com/user/PRESETS.GIT", Some("PRESETS")),
            ("https://github.com/user/PRESETS.GIT/", Some("PRESETS")),
            ("git@github.com:user/café.git", Some("café")),
            ("file:///srv/git/team.git", Some("team")),
            ("file:///srv/git/team", Some("team")),
            ("file:/srv/git/team.git", Some("team")),
            ("git@café.com:user/repo.git", None),
            ("no-url", None),
            ("https://github.com/", None),
        ];
        for (url, expected) in cases {
            assert_eq!(
                repo_name_from_git_url(url).as_deref(),
                expected,
                "url: {url}"
            );
        }
    }

    #[test]
    fn repository_detection_uses_the_root_dot_git() {
        let temp = Temp::new();
        assert!(!is_git_repository_at_root(&temp.0));
        fs::create_dir_all(temp.0.join(".git")).expect("dot git");
        assert!(is_git_repository_at_root(&temp.0));
        fs::remove_dir_all(temp.0.join(".git")).expect("remove dot git");
        fs::write(temp.0.join(".git"), "gitdir: elsewhere").expect("git file");
        assert!(is_git_repository_at_root(&temp.0));
    }

    #[test]
    fn origin_probe_ignores_git_dir_decoys() {
        let temp = Temp::new();
        let store = temp.0.join("store");
        let decoy = temp.0.join("decoy");
        fs::create_dir_all(&store).expect("store");
        fs::create_dir_all(&decoy).expect("decoy");
        git(&store, &["init", "-q"]);
        git(
            &store,
            &[
                "remote",
                "add",
                "origin",
                "https://example.test/acme/store.git",
            ],
        );
        git(&decoy, &["init", "-q"]);
        git(
            &decoy,
            &[
                "remote",
                "add",
                "origin",
                "https://example.test/decoy/other.git",
            ],
        );

        assert_eq!(
            origin_url(&store).as_deref(),
            Some("https://example.test/acme/store.git")
        );
        // The decoy only wins when the location variables are inherited; the
        // origin probe removes them.
        let output = Command::new("git")
            .arg("-C")
            .arg(&store)
            .args(["remote", "get-url", "origin"])
            .env("GIT_DIR", decoy.join(".git"))
            .env("GIT_WORK_TREE", &decoy)
            .output()
            .expect("git");
        assert!(String::from_utf8_lossy(&output.stdout).contains("decoy"));
        assert_eq!(
            repo_name_from_git_url(&origin_url(&store).expect("origin")).as_deref(),
            Some("store")
        );
    }

    #[test]
    fn commit_and_dirty_facts_are_typed() {
        let temp = Temp::new();
        let store = temp.0.join("store");
        fs::create_dir_all(store.join("openspec/specs")).expect("tree");
        git(&store, &["init", "-q"]);
        assert_eq!(has_commits(&store), Some(false));
        fs::write(store.join("openspec/specs/a.md"), "content").expect("file");
        assert_eq!(has_uncommitted_changes(&store), Some(true));
        assert_eq!(
            directory_has_tracked_files(&store, "openspec/specs"),
            Some(false)
        );
        git(&store, &["add", "--", "openspec/specs/a.md"]);
        git(&store, &["commit", "-q", "-m", "initial"]);
        assert_eq!(has_commits(&store), Some(true));
        assert_eq!(has_uncommitted_changes(&store), Some(false));
        assert_eq!(
            directory_has_tracked_files(&store, "openspec/specs"),
            Some(true)
        );
        assert_eq!(has_remote(&store), Some(false));
    }
}
