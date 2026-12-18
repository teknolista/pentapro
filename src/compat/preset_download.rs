//! OpenSpec 2.4.1 repository-backed preset collection download and cache.
//!
//! Repository links are fetched with the user's own `git` executable under the
//! pinned 2.4.1 profile and stored under the global data directory. Completed
//! commit folders are reused without spawning Git; each command only cleans the
//! temporary folder it created itself.

use crate::compat::{
    env::{self, Env, Platform},
    git,
    presets::PresetError,
};
use regex::Regex;
use sha2::{Digest, Sha256};
use std::{
    fs,
    io::Read,
    path::{Path, PathBuf},
    process::{Command, Stdio},
    sync::{
        Arc,
        atomic::{AtomicBool, AtomicU64, Ordering},
    },
    thread,
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};

pub const GIT_TIME_LIMIT_MS: u64 = 120_000;
pub const GIT_TIME_LIMIT_SECONDS: u64 = GIT_TIME_LIMIT_MS / 1000;
pub const OUTPUT_CAP: usize = 64 * 1024 * 1024;
const REMOVE_RETRIES: usize = 5;
const REMOVE_RETRY_DELAY: Duration = Duration::from_millis(100);

const GIT_REPO_LOCATION_ENV_VARS: [&str; 6] = [
    "GIT_DIR",
    "GIT_WORK_TREE",
    "GIT_INDEX_FILE",
    "GIT_OBJECT_DIRECTORY",
    "GIT_ALTERNATE_OBJECT_DIRECTORIES",
    "GIT_COMMON_DIR",
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GitFailure {
    NotInstalled,
    TimedOut,
    Offline,
    NoSuchCommit,
    Other,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GitError {
    pub failure: GitFailure,
    pub message: String,
}

impl GitError {
    pub fn new(failure: GitFailure, message: impl Into<String>) -> Self {
        Self {
            failure,
            message: message.into(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RawFailure {
    Git(GitError),
    PermissionDenied(String),
    Other(String),
}

impl From<GitError> for RawFailure {
    fn from(error: GitError) -> Self {
        Self::Git(error)
    }
}

fn raw_permission_error_code(code: i32) -> bool {
    #[cfg(unix)]
    {
        code == libc::EPERM || code == libc::EACCES || code == libc::EROFS
    }
    #[cfg(windows)]
    {
        // Win32 ERROR_ACCESS_DENIED / ERROR_WRITE_PROTECT.
        matches!(code, 5 | 19)
    }
    #[cfg(not(any(unix, windows)))]
    {
        let _ = code;
        false
    }
}

fn io_failure(error: &std::io::Error) -> RawFailure {
    let permission = matches!(
        error.kind(),
        std::io::ErrorKind::PermissionDenied | std::io::ErrorKind::ReadOnlyFilesystem
    ) || error.raw_os_error().is_some_and(raw_permission_error_code);
    if permission {
        RawFailure::PermissionDenied(error.to_string())
    } else {
        RawFailure::Other(error.to_string())
    }
}

#[derive(Debug, Clone)]
pub struct GitRunSpec {
    pub program: String,
    pub args: Vec<String>,
    pub cwd: PathBuf,
    pub env_remove: Vec<String>,
    pub env_set: Vec<(String, String)>,
    pub timeout_ms: u64,
    pub output_cap: usize,
}

#[derive(Debug, Clone)]
pub struct GitProcessOutput {
    pub status_code: Option<i32>,
    pub stdout: String,
    pub stderr: String,
    pub killed: bool,
    pub overflow: Option<&'static str>,
    pub spawn_error: Option<String>,
    pub spawn_not_found: bool,
}

#[cfg(test)]
impl GitProcessOutput {
    fn success(stdout: impl Into<String>) -> Self {
        Self {
            status_code: Some(0),
            stdout: stdout.into(),
            stderr: String::new(),
            killed: false,
            overflow: None,
            spawn_error: None,
            spawn_not_found: false,
        }
    }

    fn failure(stderr: impl Into<String>) -> Self {
        Self {
            status_code: Some(1),
            stdout: String::new(),
            stderr: stderr.into(),
            killed: false,
            overflow: None,
            spawn_error: None,
            spawn_not_found: false,
        }
    }
}

pub trait GitBackend: Send + Sync {
    fn var(&self, key: &str) -> Option<String>;
    fn execute(&self, spec: &GitRunSpec) -> GitProcessOutput;
}

#[derive(Debug, Default)]
pub struct SystemGit;

impl GitBackend for SystemGit {
    fn var(&self, key: &str) -> Option<String> {
        std::env::var(key).ok().filter(|value| !value.is_empty())
    }

    fn execute(&self, spec: &GitRunSpec) -> GitProcessOutput {
        execute_process(spec)
    }
}

static TEMP_COUNTER: AtomicU64 = AtomicU64::new(0);

fn cap_reader(mut reader: impl Read, cap: usize, overflow: Arc<AtomicBool>) -> Vec<u8> {
    let mut collected = Vec::new();
    let mut buffer = [0u8; 8192];
    loop {
        match reader.read(&mut buffer) {
            Ok(0) => break,
            Ok(read) => {
                if collected.len() + read > cap {
                    let room = cap.saturating_sub(collected.len());
                    collected.extend_from_slice(&buffer[..read.min(room)]);
                    overflow.store(true, Ordering::SeqCst);
                    break;
                }
                collected.extend_from_slice(&buffer[..read]);
            }
            Err(_) => break,
        }
    }
    collected
}

fn terminate_child(child: &mut std::process::Child) {
    #[cfg(unix)]
    {
        let pid = child.id() as i32;
        if pid > 0 {
            unsafe {
                libc::kill(-pid, libc::SIGKILL);
            }
        }
    }
    let _ = child.kill();
    let _ = child.wait();
}

fn execute_process(spec: &GitRunSpec) -> GitProcessOutput {
    let mut command = Command::new(&spec.program);
    command
        .args(&spec.args)
        .current_dir(&spec.cwd)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    for variable in &spec.env_remove {
        command.env_remove(variable);
    }
    for (key, value) in &spec.env_set {
        command.env(key, value);
    }
    #[cfg(unix)]
    {
        use std::os::unix::process::CommandExt;
        command.process_group(0);
    }
    let mut child = match command.spawn() {
        Ok(child) => child,
        Err(error) => {
            return GitProcessOutput {
                status_code: None,
                stdout: String::new(),
                stderr: String::new(),
                killed: false,
                overflow: None,
                spawn_error: Some(error.to_string()),
                spawn_not_found: error.kind() == std::io::ErrorKind::NotFound,
            };
        }
    };
    let Some(stdout) = child.stdout.take() else {
        return GitProcessOutput {
            status_code: None,
            stdout: String::new(),
            stderr: String::new(),
            killed: false,
            overflow: None,
            spawn_error: Some("stdout pipe unavailable".to_owned()),
            spawn_not_found: false,
        };
    };
    let Some(stderr) = child.stderr.take() else {
        return GitProcessOutput {
            status_code: None,
            stdout: String::new(),
            stderr: String::new(),
            killed: false,
            overflow: None,
            spawn_error: Some("stderr pipe unavailable".to_owned()),
            spawn_not_found: false,
        };
    };
    let stdout_overflow = Arc::new(AtomicBool::new(false));
    let stderr_overflow = Arc::new(AtomicBool::new(false));
    let output_cap = spec.output_cap;
    let stdout_reader = thread::spawn({
        let flag = Arc::clone(&stdout_overflow);
        move || cap_reader(stdout, output_cap, flag)
    });
    let stderr_reader = thread::spawn({
        let flag = Arc::clone(&stderr_overflow);
        move || cap_reader(stderr, output_cap, flag)
    });

    let deadline = Instant::now() + Duration::from_millis(spec.timeout_ms);
    let mut killed = false;
    let mut overflow: Option<&'static str> = None;
    let status = loop {
        let stdout_hit = stdout_overflow.load(Ordering::SeqCst);
        let stderr_hit = stderr_overflow.load(Ordering::SeqCst);
        if stdout_hit || stderr_hit {
            terminate_child(&mut child);
            overflow = Some(if stdout_hit { "stdout" } else { "stderr" });
            break None;
        }
        match child.try_wait() {
            Ok(Some(status)) => break Some(status),
            Ok(None) => {
                if Instant::now() >= deadline {
                    terminate_child(&mut child);
                    killed = true;
                    break None;
                }
                thread::sleep(Duration::from_millis(5));
            }
            Err(_) => {
                terminate_child(&mut child);
                killed = true;
                break None;
            }
        }
    };
    let (stdout_bytes, stderr_bytes) = if killed || overflow.is_some() {
        drop(stdout_reader);
        drop(stderr_reader);
        (Vec::new(), Vec::new())
    } else {
        let stdout_bytes = stdout_reader.join().unwrap_or_default();
        let stderr_bytes = stderr_reader.join().unwrap_or_default();
        if stdout_overflow.load(Ordering::SeqCst) {
            overflow = Some("stdout");
        } else if stderr_overflow.load(Ordering::SeqCst) {
            overflow = Some("stderr");
        }
        if overflow.is_some() {
            killed = false;
        }
        (stdout_bytes, stderr_bytes)
    };
    GitProcessOutput {
        status_code: status.and_then(|status| status.code()),
        stdout: String::from_utf8_lossy(&stdout_bytes).into_owned(),
        stderr: String::from_utf8_lossy(&stderr_bytes).into_owned(),
        killed,
        overflow,
        spawn_error: None,
        spawn_not_found: false,
    }
}

const OFFLINE_PATTERN: &str = r"(?i)could not resolve (?:host|proxy)|name resolution|failed to connect|couldn't connect|connection (?:refused|timed out|reset)|network is (?:unreachable|down)|no route to host|operation (?:timed out|not permitted)|connect tunnel failed|proxy connect aborted";
const NO_SUCH_COMMIT_PATTERN: &str = r"(?i)not our ref|unadvertised object|couldn't find remote ref|no such remote ref|did not send all necessary objects";

fn pattern(pattern: &'static str) -> &'static Regex {
    use std::sync::OnceLock;
    static OFFLINE: OnceLock<Regex> = OnceLock::new();
    static NO_COMMIT: OnceLock<Regex> = OnceLock::new();
    if pattern == OFFLINE_PATTERN {
        OFFLINE.get_or_init(|| Regex::new(pattern).expect("offline regex"))
    } else {
        NO_COMMIT.get_or_init(|| Regex::new(pattern).expect("no-commit regex"))
    }
}

fn git_reason(stderr: &str) -> String {
    let lines: Vec<&str> = stderr
        .split('\n')
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .collect();
    let permission = Regex::new(r"(?i)permission denied|host key verification failed")
        .expect("permission regex");
    let prefixed = Regex::new(r"(?i)^(?:fatal|error)").expect("fatal regex");
    let line = lines
        .iter()
        .copied()
        .find(|text| permission.is_match(text))
        .or_else(|| lines.iter().copied().find(|text| prefixed.is_match(text)))
        .or_else(|| lines.last().copied())
        .unwrap_or("");
    let stripped = Regex::new(r"(?i)^(?:fatal|error):\s*")
        .expect("prefix regex")
        .replace(line, "");
    let redacted = Regex::new(r"://[^/@\s']*@")
        .expect("credential regex")
        .replace_all(&stripped, "://");
    let trimmed = redacted.strip_suffix('.').unwrap_or(&redacted);
    trimmed.chars().take(300).collect()
}

#[cfg(test)]
fn to_git_error_from_output(
    args: &[String],
    stdout: &str,
    stderr: &str,
    killed: bool,
    status_code: Option<i32>,
    spawn_error: Option<&str>,
    spawn_not_found: bool,
) -> Option<GitError> {
    to_git_error_from_output_with_overflow(
        args,
        stdout,
        stderr,
        None,
        killed,
        status_code,
        spawn_error,
        spawn_not_found,
    )
}

#[allow(clippy::too_many_arguments)]
fn to_git_error_from_output_with_overflow(
    args: &[String],
    stdout: &str,
    stderr: &str,
    overflow: Option<&str>,
    killed: bool,
    status_code: Option<i32>,
    spawn_error: Option<&str>,
    spawn_not_found: bool,
) -> Option<GitError> {
    if spawn_not_found {
        return Some(GitError::new(
            GitFailure::NotInstalled,
            "Git isn't installed.",
        ));
    }
    if let Some(error) = spawn_error {
        let first = error.split('\n').next().unwrap_or(error);
        return Some(GitError::new(GitFailure::Other, first.to_owned()));
    }
    if let Some(stream) = overflow {
        let reason = if stream == "stderr" {
            "stderr maxBuffer length exceeded"
        } else {
            "stdout maxBuffer length exceeded"
        };
        return Some(GitError::new(GitFailure::Other, reason));
    }
    if killed {
        return Some(GitError::new(GitFailure::TimedOut, "It took too long."));
    }
    if status_code == Some(0) {
        return None;
    }
    let mut message = format!("Command failed: git {}", args.join(" "));
    if !stderr.is_empty() {
        message.push('\n');
        message.push_str(stderr);
    }
    let _ = stdout;
    let reason = git_reason(stderr);
    let reason = if reason.is_empty() {
        message.split('\n').next().unwrap_or("").to_owned()
    } else {
        reason
    };
    if pattern(OFFLINE_PATTERN).is_match(stderr) {
        return Some(GitError::new(GitFailure::Offline, reason));
    }
    if pattern(NO_SUCH_COMMIT_PATTERN).is_match(stderr) {
        return Some(GitError::new(GitFailure::NoSuchCommit, reason));
    }
    Some(GitError::new(GitFailure::Other, reason))
}

fn git_error_from_process_output(args: &[String], output: &GitProcessOutput) -> Option<GitError> {
    to_git_error_from_output_with_overflow(
        args,
        &output.stdout,
        &output.stderr,
        output.overflow,
        output.killed,
        output.status_code,
        output.spawn_error.as_deref(),
        output.spawn_not_found,
    )
}

fn run_raw(runner: &dyn GitBackend, mut spec: GitRunSpec) -> Result<GitProcessOutput, GitError> {
    if spec.program.is_empty() {
        spec.program = "git".to_owned();
    }
    let output = runner.execute(&spec);
    if let Some(error) = git_error_from_process_output(&spec.args, &output) {
        return Err(error);
    }
    Ok(output)
}

fn run_git(runner: &dyn GitBackend, spec: GitRunSpec) -> Result<String, GitError> {
    Ok(run_raw(runner, spec)?.stdout)
}

fn base_profile_env() -> Vec<(String, String)> {
    vec![
        ("GIT_TERMINAL_PROMPT".to_owned(), "0".to_owned()),
        ("GCM_INTERACTIVE".to_owned(), "never".to_owned()),
        ("GIT_ASKPASS".to_owned(), String::new()),
        ("GIT_ALLOW_PROTOCOL".to_owned(), "https:ssh".to_owned()),
        ("GIT_LFS_SKIP_SMUDGE".to_owned(), "1".to_owned()),
        ("LC_ALL".to_owned(), "C".to_owned()),
        ("LANGUAGE".to_owned(), "C".to_owned()),
    ]
}

fn ssh_without_prompts(command: &str, program: Option<&str>) -> String {
    let ssh = if !command.is_empty() {
        command.to_owned()
    } else if let Some(program) = program.filter(|value| !value.is_empty()) {
        format!("'{}'", program.replace('\'', r"'\''"))
    } else {
        "ssh".to_owned()
    };
    if Regex::new(r"(?i)plink")
        .expect("plink regex")
        .is_match(&ssh)
    {
        format!("{ssh} -batch")
    } else {
        format!("{ssh} -o BatchMode=yes")
    }
}

struct ConfiguredGit<'a> {
    backend: &'a dyn GitBackend,
    cwd: PathBuf,
    env_remove: Vec<String>,
    env_set: Vec<(String, String)>,
    timeout_ms: u64,
    output_cap: usize,
    config_args: Vec<String>,
}

impl<'a> ConfiguredGit<'a> {
    fn run(&self, args: &[String]) -> Result<String, GitError> {
        let mut full = self.config_args.clone();
        full.extend(args.iter().cloned());
        run_git(
            self.backend,
            GitRunSpec {
                program: "git".to_owned(),
                args: full,
                cwd: self.cwd.clone(),
                env_remove: self.env_remove.clone(),
                env_set: self.env_set.clone(),
                timeout_ms: self.timeout_ms,
                output_cap: self.output_cap,
            },
        )
    }
}

fn configured_git<'a>(
    repo: &str,
    cwd: &Path,
    backend: &'a dyn GitBackend,
) -> Result<ConfiguredGit<'a>, GitError> {
    let mut env_set = base_profile_env();
    let env_remove: Vec<String> = GIT_REPO_LOCATION_ENV_VARS
        .iter()
        .map(|value| (*value).to_owned())
        .collect();
    let timeout_ms = GIT_TIME_LIMIT_MS;
    let output_cap = OUTPUT_CAP;
    if !repo.starts_with("https://") {
        let configured = match backend.var("GIT_SSH_COMMAND") {
            Some(command) if !command.is_empty() => command,
            _ => {
                let query = GitRunSpec {
                    program: "git".to_owned(),
                    args: vec![
                        "config".to_owned(),
                        "--get".to_owned(),
                        "core.sshCommand".to_owned(),
                    ],
                    cwd: cwd.to_path_buf(),
                    env_remove: env_remove.clone(),
                    env_set: env_set.clone(),
                    timeout_ms,
                    output_cap,
                };
                run_raw(backend, query)
                    .map(|output| output.stdout.trim().to_owned())
                    .unwrap_or_default()
            }
        };
        let program = backend.var("GIT_SSH");
        let ssh = ssh_without_prompts(&configured, program.as_deref());
        if let Some(existing) = env_set.iter_mut().find(|(key, _)| key == "GIT_SSH_COMMAND") {
            existing.1 = ssh;
        } else {
            env_set.push(("GIT_SSH_COMMAND".to_owned(), ssh));
        }
    }
    let hooks_path = cwd.join(".git").join("hooks");
    let config = [
        ("core.askPass", String::new()),
        ("core.hooksPath", hooks_path.to_string_lossy().into_owned()),
        ("core.fsmonitor", "false".to_owned()),
        ("submodule.recurse", "false".to_owned()),
        ("core.autocrlf", "false".to_owned()),
        ("core.eol", "lf".to_owned()),
        ("core.longpaths", "true".to_owned()),
        ("gc.auto", "0".to_owned()),
        ("maintenance.auto", "false".to_owned()),
    ];
    let mut config_args = Vec::new();
    for (key, value) in config {
        config_args.push("-c".to_owned());
        config_args.push(format!("{key}={value}"));
    }
    Ok(ConfiguredGit {
        backend,
        cwd: cwd.to_path_buf(),
        env_remove,
        env_set,
        timeout_ms,
        output_cap,
        config_args,
    })
}

const FETCH_OPTIONS: [&str; 3] = ["--quiet", "--no-tags", "--no-recurse-submodules"];

pub fn download_commit_with(
    repo: &str,
    sha: &str,
    dir: &Path,
    backend: &dyn GitBackend,
) -> Result<(), GitError> {
    let git = configured_git(repo, dir, backend)?;
    let mut init = vec![
        "init".to_owned(),
        "--quiet".to_owned(),
        "--template=".to_owned(),
    ];
    if sha.len() == 64 {
        init.push("--object-format=sha256".to_owned());
    }
    git.run(&init)?;
    let mut fetch = vec!["fetch".to_owned()];
    fetch.extend(FETCH_OPTIONS.iter().map(|value| (*value).to_owned()));
    fetch.extend([
        "--depth=1".to_owned(),
        "--".to_owned(),
        repo.to_owned(),
        sha.to_owned(),
    ]);
    match git.run(&fetch) {
        Err(error) if error.failure == GitFailure::NoSuchCommit => {
            let mut fallback = vec!["fetch".to_owned()];
            fallback.extend(FETCH_OPTIONS.iter().map(|value| (*value).to_owned()));
            fallback.extend([
                "--".to_owned(),
                repo.to_owned(),
                "+refs/heads/*:refs/remotes/origin/*".to_owned(),
                "+refs/tags/*:refs/tags/*".to_owned(),
            ]);
            git.run(&fallback)?;
            if git
                .run(&[
                    "cat-file".to_owned(),
                    "-e".to_owned(),
                    format!("{sha}^{{commit}}"),
                ])
                .is_err()
            {
                return Err(error);
            }
        }
        Err(error) => return Err(error),
        Ok(_) => {}
    }
    git.run(&[
        "checkout".to_owned(),
        "--quiet".to_owned(),
        "--detach".to_owned(),
        sha.to_owned(),
    ])?;
    Ok(())
}

pub fn find_latest_commit_with(
    repo: &str,
    cwd: &Path,
    backend: &dyn GitBackend,
) -> Result<String, GitError> {
    let git = configured_git(repo, cwd, backend)?;
    let output = git.run(&[
        "ls-remote".to_owned(),
        "--".to_owned(),
        repo.to_owned(),
        "HEAD".to_owned(),
    ])?;
    let regex = Regex::new(r"(?m)^([0-9a-f]{40,64})\s+HEAD$").expect("latest sha regex");
    match regex
        .captures(&output)
        .map(|captures| captures[1].to_owned())
    {
        Some(sha) => Ok(sha),
        None => Err(GitError::new(
            GitFailure::Other,
            "it has no commits on its default branch",
        )),
    }
}

fn diff_output_from_process(
    args: &[String],
    output: &GitProcessOutput,
) -> Result<String, GitError> {
    if output.status_code == Some(1)
        && !output.stdout.is_empty()
        && output.overflow.is_none()
        && !output.killed
        && output.spawn_error.is_none()
        && !output.spawn_not_found
    {
        return Ok(output.stdout.clone());
    }
    if let Some(error) = git_error_from_process_output(args, output) {
        return Err(error);
    }
    Ok(output.stdout.clone())
}

pub fn diff_folders(cwd: &Path, before: &str, after: &str) -> Result<String, GitError> {
    let args = vec![
        "-c".to_owned(),
        "core.autocrlf=false".to_owned(),
        "-c".to_owned(),
        "core.fsmonitor=false".to_owned(),
        "diff".to_owned(),
        "--no-index".to_owned(),
        "--no-color".to_owned(),
        "--no-ext-diff".to_owned(),
        "--no-textconv".to_owned(),
        "--no-prefix".to_owned(),
        before.to_owned(),
        after.to_owned(),
    ];
    let spec = GitRunSpec {
        program: "git".to_owned(),
        args,
        cwd: cwd.to_path_buf(),
        env_remove: GIT_REPO_LOCATION_ENV_VARS
            .iter()
            .map(|value| (*value).to_owned())
            .collect(),
        env_set: vec![("LC_ALL".to_owned(), "C".to_owned())],
        timeout_ms: GIT_TIME_LIMIT_MS,
        output_cap: OUTPUT_CAP,
    };
    let output = SystemGit.execute(&spec);
    diff_output_from_process(&spec.args, &output)
}

pub fn data_dir() -> Option<PathBuf> {
    env::global_data_dir(&Env::capture(), Platform::host())
}

pub fn missing_data_dir_error(repo: &str) -> PresetError {
    PresetError::new(
        "preset_download_failed",
        Some("preset"),
        format!(
            "Couldn't download the preset collection {repo}: couldn't determine the global data directory."
        ),
        Some("Set HOME or XDG_DATA_HOME so OpenSpec can store downloaded presets.".to_owned()),
    )
}

pub fn require_data_dir(repo: &str) -> Result<PathBuf, PresetError> {
    data_dir().ok_or_else(|| missing_data_dir_error(repo))
}

pub fn cache_repo_name(repo: &str) -> String {
    let name = git::repo_name_from_git_url(repo).unwrap_or_else(|| "presets".to_owned());
    // Upstream operates on UTF-16 code units: every non-ASCII `\w`, `.` or
    // `-` code unit becomes `-` (an astral scalar becomes two hyphens), then
    // the result is sliced to 40 code units. After ASCII replacement each
    // output byte is one UTF-16 code unit.
    let mut output = String::new();
    let mut units = 0usize;
    for ch in name.chars() {
        if units == 40 {
            break;
        }
        if ch.is_ascii_alphanumeric() || matches!(ch, '_' | '.' | '-') {
            output.push(ch);
            units += 1;
        } else {
            let width = ch.len_utf16();
            for _ in 0..width.min(40 - units) {
                output.push('-');
                units += 1;
            }
        }
    }
    output
}

pub fn preset_collection_dir_at(data: &Path, repo: &str, sha: &str) -> PathBuf {
    let name = cache_repo_name(repo);
    let digest = Sha256::digest(repo.as_bytes());
    let hash: String = format!("{digest:x}").chars().take(12).collect();
    data.join("presets")
        .join(format!("{name}-{hash}"))
        .join(sha)
}

pub fn preset_collection_dir(repo: &str, sha: &str) -> Result<PathBuf, PresetError> {
    let data = require_data_dir(repo)?;
    Ok(preset_collection_dir_at(&data, repo, sha))
}

fn make_temp_dir(parent: &Path) -> Result<PathBuf, std::io::Error> {
    fs::create_dir_all(parent)?;
    for _ in 0..200 {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|value| value.as_nanos())
            .unwrap_or(0);
        let counter = TEMP_COUNTER.fetch_add(1, Ordering::Relaxed);
        let suffix = format!("{:x}{:x}{:x}", std::process::id(), nanos, counter);
        let path = parent.join(format!(".tmp-{suffix}"));
        #[cfg_attr(not(unix), allow(unused_mut))]
        let mut builder = fs::DirBuilder::new();
        #[cfg(unix)]
        {
            use std::os::unix::fs::DirBuilderExt;
            builder.mode(0o700);
        }
        match builder.create(&path) {
            Ok(()) => return Ok(path),
            Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(error) => return Err(error),
        }
    }
    Err(std::io::Error::new(
        std::io::ErrorKind::AlreadyExists,
        "could not create a unique temporary directory",
    ))
}

fn remove_dir_force(dir: &Path) -> Result<(), std::io::Error> {
    let mut last_error = None;
    for attempt in 1..=REMOVE_RETRIES {
        match fs::remove_dir_all(dir) {
            Ok(()) => return Ok(()),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(()),
            Err(error) => {
                last_error = Some(error);
                if attempt < REMOVE_RETRIES {
                    thread::sleep(REMOVE_RETRY_DELAY);
                }
            }
        }
    }
    Err(last_error.unwrap_or_else(|| std::io::Error::other("failed to remove temporary directory")))
}

fn is_transient_rename(error: &std::io::Error) -> bool {
    if error.kind() == std::io::ErrorKind::PermissionDenied {
        return true;
    }
    match error.raw_os_error() {
        #[cfg(unix)]
        Some(code) => code == libc::EPERM || code == libc::EACCES || code == libc::EBUSY,
        #[cfg(windows)]
        // Win32 ERROR_ACCESS_DENIED / ERROR_SHARING_VIOLATION / ERROR_LOCK_VIOLATION.
        Some(code) => matches!(code, 5 | 32 | 33),
        #[cfg(not(any(unix, windows)))]
        Some(_) => false,
        None => false,
    }
}

pub fn move_into_place_with(
    temp: &Path,
    dir: &Path,
    mut rename: impl FnMut(&Path, &Path) -> std::io::Result<()>,
) -> std::io::Result<()> {
    for attempt in 1..=10 {
        match rename(temp, dir) {
            Ok(()) => return Ok(()),
            Err(error) => {
                if dir.exists() {
                    return Ok(());
                }
                if attempt == 10 || !is_transient_rename(&error) {
                    return Err(error);
                }
                thread::sleep(Duration::from_millis(50 * attempt as u64));
            }
        }
    }
    unreachable!("move retry loop always returns")
}

pub fn move_into_place(temp: &Path, dir: &Path) -> std::io::Result<()> {
    move_into_place_with(temp, dir, |from, to| fs::rename(from, to))
}

fn cache_write_message(data: Option<&Path>) -> String {
    match data {
        Some(data) => format!("can't write to {}.", data.join("presets").display()),
        None => "can't write to the global preset cache.".to_owned(),
    }
}

pub fn to_preset_error(failure: &RawFailure, repo: &str, sha: Option<&str>) -> PresetError {
    let could_not = format!("Couldn't download the preset collection {repo}");
    let elsewhere = match sha {
        None => "Run this command somewhere with internet access, such as your own terminal."
            .to_owned(),
        Some(_) => concat!(
            "Run openspec list somewhere with internet access, such as your own terminal. ",
            "Or clone the repo yourself, and in openspec/config.yaml replace repo and sha with path."
        )
        .to_owned(),
    };
    let failed = |reason: String, fix: String| {
        PresetError::new(
            "preset_download_failed",
            Some("preset"),
            format!("{could_not}: {reason}"),
            Some(fix),
        )
    };
    match failure {
        RawFailure::Git(error) => match error.failure {
            GitFailure::NotInstalled => failed(
                "Git isn't installed.".to_owned(),
                "Install Git: https://git-scm.com/downloads".to_owned(),
            ),
            GitFailure::TimedOut => failed(
                format!(
                    "it timed out after {} minutes.",
                    GIT_TIME_LIMIT_SECONDS / 60
                ),
                format!("Try again. {elsewhere}"),
            ),
            GitFailure::Offline => failed(
                format!("this machine can't reach its git host ({}).", error.message),
                elsewhere,
            ),
            GitFailure::NoSuchCommit => {
                let shown_sha = sha.unwrap_or("undefined");
                PresetError::new(
                    "preset_commit_missing",
                    Some("preset"),
                    format!("The preset collection {repo} doesn't have the commit {shown_sha}."),
                    Some("Move to its latest commit with: openspec preset update".to_owned()),
                )
            }
            GitFailure::Other => failed(
                format!("{}.", error.message),
                "Check the URL, and that you can clone the repo with Git on this machine."
                    .to_owned(),
            ),
        },
        RawFailure::PermissionDenied(_) => {
            failed(cache_write_message(data_dir().as_deref()), elsewhere)
        }
        RawFailure::Other(message) => failed(message.clone(), "Try again.".to_owned()),
    }
}

pub fn get_preset_collection_with(
    repo: &str,
    sha: &str,
    on_download: &mut dyn FnMut(&str),
    backend: &dyn GitBackend,
    data: Option<&Path>,
) -> Result<PathBuf, PresetError> {
    let resolved_data = match data {
        Some(data) => data.to_path_buf(),
        None => require_data_dir(repo)?,
    };
    let dir = preset_collection_dir_at(&resolved_data, repo, sha);
    if dir.exists() {
        return Ok(dir);
    }

    on_download(repo);
    let parent = dir
        .parent()
        .map(Path::to_path_buf)
        .unwrap_or_else(|| resolved_data.join("presets"));
    let temp = match make_temp_dir(&parent) {
        Ok(temp) => temp,
        Err(error) => return Err(to_preset_error(&io_failure(&error), repo, None)),
    };
    let result = (|| -> Result<(), RawFailure> {
        download_commit_with(repo, sha, &temp, backend).map_err(RawFailure::Git)?;
        remove_dir_force(&temp.join(".git")).map_err(|error| io_failure(&error))?;
        move_into_place(&temp, &dir).map_err(|error| io_failure(&error))?;
        Ok(())
    })();
    let mapped = result.map_err(|failure| to_preset_error(&failure, repo, Some(sha)));
    let _ = remove_dir_force(&temp);
    mapped.map(|()| dir)
}

pub fn get_preset_collection(
    repo: &str,
    sha: &str,
    on_download: &mut dyn FnMut(&str),
) -> Result<PathBuf, PresetError> {
    get_preset_collection_with(repo, sha, on_download, &SystemGit, None)
}

pub fn get_latest_commit_with(
    repo: &str,
    backend: &dyn GitBackend,
    data: Option<&Path>,
) -> Result<String, PresetError> {
    let resolved_data = match data {
        Some(data) => data.to_path_buf(),
        None => require_data_dir(repo)?,
    };
    let parent = resolved_data.join("presets");
    let temp = match make_temp_dir(&parent) {
        Ok(temp) => temp,
        Err(error) => return Err(to_preset_error(&io_failure(&error), repo, None)),
    };
    let result = find_latest_commit_with(repo, &temp, backend).map_err(RawFailure::Git);
    let _ = remove_dir_force(&temp);
    result.map_err(|failure| to_preset_error(&failure, repo, None))
}

pub fn get_latest_commit(repo: &str) -> Result<String, PresetError> {
    get_latest_commit_with(repo, &SystemGit, None)
}

/// Makes invisible/control characters visible in a diff so a preset cannot
/// hide its changes with them.
pub fn readable_diff(text: &str) -> String {
    let normalized = text.replace("\r\n", "\n");
    let format = Regex::new(r"^\p{Cf}$").expect("format regex");
    let mut output = String::with_capacity(normalized.len());
    for ch in normalized.chars() {
        if ch == '\n' || ch == '\t' {
            output.push(ch);
        } else if ch.is_control() || (!ch.is_ascii() && format.is_match(&ch.to_string())) {
            output.push('?');
        } else {
            output.push(ch);
        }
    }
    output
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeMap;
    use std::sync::Mutex;

    type FakeAnswer = Box<dyn FnMut(&GitRunSpec) -> GitProcessOutput + Send>;

    struct FakeGit {
        calls: Mutex<Vec<GitRunSpec>>,
        answers: Mutex<Vec<FakeAnswer>>,
        vars: BTreeMap<String, String>,
    }

    impl FakeGit {
        fn new(vars: &[(&str, &str)]) -> Self {
            Self {
                calls: Mutex::new(Vec::new()),
                answers: Mutex::new(Vec::new()),
                vars: vars
                    .iter()
                    .map(|(key, value)| ((*key).to_owned(), (*value).to_owned()))
                    .collect(),
            }
        }

        fn answer(&self, f: impl FnMut(&GitRunSpec) -> GitProcessOutput + Send + 'static) {
            self.answers.lock().unwrap().push(Box::new(f));
        }
    }

    impl GitBackend for FakeGit {
        fn var(&self, key: &str) -> Option<String> {
            self.vars.get(key).cloned()
        }

        fn execute(&self, spec: &GitRunSpec) -> GitProcessOutput {
            self.calls.lock().unwrap().push(spec.clone());
            let mut answers = self.answers.lock().unwrap();
            if answers.is_empty() {
                return GitProcessOutput::success("");
            }
            let answer = &mut answers[0];
            let output = answer(spec);
            let _ = answers.remove(0);
            output
        }
    }

    #[test]
    fn download_uses_pinned_argv_and_profile() {
        let fake = FakeGit::new(&[]);
        fake.answer(|_| GitProcessOutput::success(""));
        fake.answer(|_| GitProcessOutput::success(""));
        fake.answer(|_| GitProcessOutput::success(""));
        fake.answer(|_| GitProcessOutput::success(""));
        let dir = Path::new("/tmp/preset-download-unit");
        download_commit_with(
            "https://github.com/acme/presets",
            "3f9c2e1a7b5d4c0e9f8a1b2c3d4e5f6a7b8c9d0e",
            dir,
            &fake,
        )
        .expect("download");
        let calls = fake.calls.lock().unwrap();
        let commands: Vec<&str> = calls
            .iter()
            .map(|call| {
                call.args
                    .iter()
                    .position(|arg| arg == "init" || arg == "fetch" || arg == "checkout")
                    .map(|index| call.args[index].as_str())
                    .unwrap_or("")
            })
            .collect();
        assert_eq!(commands, vec!["init", "fetch", "checkout"]);
        assert_eq!(calls[0].timeout_ms, GIT_TIME_LIMIT_MS);
        assert_eq!(calls[0].output_cap, OUTPUT_CAP);
        assert_eq!(
            calls[0]
                .env_set
                .iter()
                .find(|(key, _)| key == "LC_ALL")
                .unwrap()
                .1,
            "C"
        );
        let hooks_path = dir.join(".git").join("hooks");
        assert!(calls[0].args.windows(2).any(|pair| pair
            == [
                "-c".to_owned(),
                format!("core.hooksPath={}", hooks_path.display())
            ]));
        assert_eq!(
            calls[1].args[calls[1].args.len() - 3..],
            [
                "--".to_owned(),
                "https://github.com/acme/presets".to_owned(),
                "3f9c2e1a7b5d4c0e9f8a1b2c3d4e5f6a7b8c9d0e".to_owned()
            ]
        );
    }

    #[test]
    fn ssh_profile_matches_command_precedence_and_plink() {
        for (vars, config_output, expected) in [
            (vec![], "", "ssh -o BatchMode=yes"),
            (
                vec![("GIT_SSH_COMMAND", "ssh -i key")],
                "",
                "ssh -i key -o BatchMode=yes",
            ),
            (vec![], "ssh -i key\n", "ssh -i key -o BatchMode=yes"),
            (
                vec![("GIT_SSH", "/opt/my ssh")],
                "",
                "'/opt/my ssh' -o BatchMode=yes",
            ),
            (
                vec![("GIT_SSH", r"C:\PuTTY\plink.exe")],
                "",
                r"'C:\PuTTY\plink.exe' -batch",
            ),
        ] {
            let fake = FakeGit::new(&vars);
            fake.answer(move |spec| {
                if spec.args.iter().any(|arg| arg == "config") {
                    GitProcessOutput::success(config_output)
                } else {
                    GitProcessOutput::success("")
                }
            });
            fake.answer(|_| GitProcessOutput::success(""));
            fake.answer(|_| GitProcessOutput::success(""));
            let git = configured_git(
                "git@github.com:acme/presets.git",
                Path::new("/tmp/x"),
                &fake,
            )
            .expect("configured");
            git.run(&["init".to_owned()]).expect("init");
            let calls = fake.calls.lock().unwrap();
            let last = &calls[calls.len() - 1];
            assert_eq!(
                last.env_set
                    .iter()
                    .find(|(key, _)| key == "GIT_SSH_COMMAND")
                    .map(|(_, value)| value.as_str()),
                Some(expected)
            );
        }
    }

    #[test]
    fn fallback_fetch_and_cat_file_preserve_original_error() {
        let fake = FakeGit::new(&[]);
        fake.answer(|_| GitProcessOutput::success(""));
        fake.answer(|_| {
            GitProcessOutput::failure("fatal: remote error: upload-pack: not our ref abc")
        });
        fake.answer(|_| GitProcessOutput::success(""));
        fake.answer(|_| GitProcessOutput::failure("fatal: bad object abc"));
        let error = download_commit_with(
            "https://github.com/acme/presets",
            "3f9c2e1a7b5d4c0e9f8a1b2c3d4e5f6a7b8c9d0e",
            Path::new("/tmp/x"),
            &fake,
        )
        .expect_err("missing commit");
        assert_eq!(error.failure, GitFailure::NoSuchCommit);
        let calls = fake.calls.lock().unwrap();
        assert_eq!(calls.len(), 4);
        assert!(!calls[2].args.contains(&"--depth=1".to_owned()));
    }

    #[test]
    fn error_classification_matches_precedence_and_redaction() {
        let offline = to_git_error_from_output(
            &["fetch".to_owned()],
            "",
            "fatal: unable to access 'https://user:s3cret@github.com/acme/': Could not resolve host: github.com\n",
            false,
            Some(128),
            None,
            false,
        )
        .unwrap();
        assert_eq!(offline.failure, GitFailure::Offline);
        assert_eq!(
            offline.message,
            "unable to access 'https://github.com/acme/': Could not resolve host: github.com"
        );

        let missing = to_git_error_from_output(
            &["fetch".to_owned()],
            "",
            "fatal: remote error: upload-pack: not our ref abc\n",
            false,
            Some(128),
            None,
            false,
        )
        .unwrap();
        assert_eq!(missing.failure, GitFailure::NoSuchCommit);

        let denied = to_git_error_from_output(
            &["fetch".to_owned()],
            "",
            "git@github.com: Permission denied (publickey).\nfatal: Could not read from remote repository.\n",
            false,
            Some(128),
            None,
            false,
        )
        .unwrap();
        assert_eq!(denied.failure, GitFailure::Other);
        assert_eq!(
            denied.message,
            "git@github.com: Permission denied (publickey)"
        );

        let missing_git = to_git_error_from_output(
            &["fetch".to_owned()],
            "",
            "",
            false,
            None,
            Some("No such file or directory"),
            true,
        )
        .unwrap();
        assert_eq!(missing_git.failure, GitFailure::NotInstalled);

        let timed_out =
            to_git_error_from_output(&["fetch".to_owned()], "", "", true, None, None, false)
                .unwrap();
        assert_eq!(timed_out.failure, GitFailure::TimedOut);
    }

    #[test]
    fn placement_retries_transient_errors_and_accepts_existing_target() {
        use std::cell::Cell;
        let base =
            std::env::temp_dir().join(format!("pentapro-preset-move-unit-{}", std::process::id()));
        let _ = fs::remove_dir_all(&base);
        fs::create_dir_all(&base).unwrap();
        let from = base.join("from");
        let to = base.join("to");
        let transient = || std::io::Error::new(std::io::ErrorKind::PermissionDenied, "busy");
        let attempts = Cell::new(0usize);
        move_into_place_with(&from, &to, |_, _| {
            attempts.set(attempts.get() + 1);
            if attempts.get() == 1 {
                Err(transient())
            } else {
                Ok(())
            }
        })
        .unwrap();
        assert_eq!(attempts.get(), 2);

        let attempts = Cell::new(0usize);
        let result = move_into_place_with(&from, &to, |_, _| {
            attempts.set(attempts.get() + 1);
            Err(std::io::Error::other("no space left"))
        });
        assert!(result.is_err());
        assert_eq!(attempts.get(), 1);

        fs::create_dir_all(&to).unwrap();
        let attempts = Cell::new(0usize);
        move_into_place_with(&from, &to, |_, _| {
            attempts.set(attempts.get() + 1);
            Err(transient())
        })
        .unwrap();
        assert_eq!(attempts.get(), 1);

        let _ = fs::remove_dir_all(&to);
        // Platform-specific raw error codes are covered only on their host OS.
        #[cfg(unix)]
        {
            let attempts = Cell::new(0usize);
            move_into_place_with(&from, &to, |_, _| {
                attempts.set(attempts.get() + 1);
                if attempts.get() == 1 {
                    Err(std::io::Error::from_raw_os_error(libc::EBUSY))
                } else {
                    Ok(())
                }
            })
            .unwrap();
            assert_eq!(attempts.get(), 2);
        }
        #[cfg(windows)]
        {
            let attempts = Cell::new(0usize);
            move_into_place_with(&from, &to, |_, _| {
                attempts.set(attempts.get() + 1);
                if attempts.get() == 1 {
                    Err(std::io::Error::from_raw_os_error(32))
                } else {
                    Ok(())
                }
            })
            .unwrap();
            assert_eq!(attempts.get(), 2);
        }
        let _ = fs::remove_dir_all(&base);
    }

    #[cfg(unix)]
    #[test]
    fn temporary_directory_is_private_and_unique() {
        use std::os::unix::fs::PermissionsExt;
        let base =
            std::env::temp_dir().join(format!("pentapro-preset-temp-mode-{}", std::process::id()));
        let _ = fs::remove_dir_all(&base);
        let first = make_temp_dir(&base).expect("first temp");
        let second = make_temp_dir(&base).expect("second temp");
        assert_ne!(first, second);
        assert!(
            first
                .file_name()
                .unwrap()
                .to_string_lossy()
                .starts_with(".tmp-")
        );
        let mode = fs::metadata(&first).unwrap().permissions().mode() & 0o777;
        assert_eq!(mode, 0o700);
        let _ = fs::remove_dir_all(&base);
    }

    #[test]
    fn cache_names_follow_case_insensitive_suffix_and_ascii_replacement() {
        let sha = "3f9c2e1a7b5d4c0e9f8a1b2c3d4e5f6a7b8c9d0e";
        let data = Path::new("/tmp/preset-cache-unit");
        let parent_name = |repo: &str| {
            preset_collection_dir_at(data, repo, sha)
                .parent()
                .unwrap()
                .file_name()
                .unwrap()
                .to_string_lossy()
                .into_owned()
        };
        let hash = |repo: &str| {
            let digest = format!("{:x}", Sha256::digest(repo.as_bytes()));
            digest[..12].to_owned()
        };
        assert_eq!(
            parent_name("https://github.com/acme/PRESETS.GIT"),
            format!("PRESETS-{}", hash("https://github.com/acme/PRESETS.GIT"))
        );
        assert_eq!(
            parent_name("https://github.com/acme/PRESETS.GiT/"),
            format!("PRESETS-{}", hash("https://github.com/acme/PRESETS.GiT/"))
        );
        assert_eq!(
            parent_name("https://github.com/acme/café"),
            format!("caf--{}", hash("https://github.com/acme/café"))
        );
        assert_eq!(
            parent_name("https://github.com/acme/repo.git.git/"),
            format!("repo.git-{}", hash("https://github.com/acme/repo.git.git/"))
        );
        let long = format!("https://github.com/acme/{}", "a".repeat(50));
        assert_eq!(
            parent_name(&long),
            format!("{}-{}", "a".repeat(40), hash(&long))
        );
        let astral = "https://github.com/acme/😀-repo";
        assert_eq!(parent_name(astral), format!("---repo-{}", hash(astral)));
        let truncated_astral = format!("https://github.com/acme/{}😀b", "a".repeat(39));
        assert_eq!(
            parent_name(&truncated_astral),
            format!("{}--{}", "a".repeat(39), hash(&truncated_astral))
        );
    }

    #[test]
    fn io_and_transient_error_classification_is_platform_aware() {
        let denied = io_failure(&std::io::Error::new(
            std::io::ErrorKind::PermissionDenied,
            "denied",
        ));
        assert!(matches!(denied, RawFailure::PermissionDenied(_)));
        #[cfg(unix)]
        {
            let codes = [libc::EPERM, libc::EACCES, libc::EROFS];
            for code in codes {
                let failure = io_failure(&std::io::Error::from_raw_os_error(code));
                assert!(
                    matches!(failure, RawFailure::PermissionDenied(_)),
                    "code {code}"
                );
                assert!(raw_permission_error_code(code));
            }
            assert!(!raw_permission_error_code(libc::ENOENT));
            assert!(is_transient_rename(&std::io::Error::from_raw_os_error(
                libc::EBUSY
            )));
            assert!(!is_transient_rename(&std::io::Error::from_raw_os_error(
                libc::ENOSPC
            )));
        }
        #[cfg(windows)]
        {
            assert!(raw_permission_error_code(5));
            assert!(raw_permission_error_code(19));
            assert!(!raw_permission_error_code(1));
            assert!(!raw_permission_error_code(13));
            assert!(is_transient_rename(&std::io::Error::from_raw_os_error(32)));
            assert!(!is_transient_rename(&std::io::Error::from_raw_os_error(16)));
        }
    }

    #[test]
    fn download_error_mapping_matches_pinned_messages_and_fixes() {
        let repo = "https://example.test/repo";
        let sha = "3f9c2e1a7b5d4c0e9f8a1b2c3d4e5f6a7b8c9d0e";

        let missing = to_preset_error(
            &RawFailure::Git(GitError::new(GitFailure::NotInstalled, "ignored")),
            repo,
            Some(sha),
        );
        assert_eq!(missing.code, "preset_download_failed");
        assert_eq!(missing.target.as_deref(), Some("preset"));
        assert_eq!(
            missing.message,
            format!("Couldn't download the preset collection {repo}: Git isn't installed.")
        );
        assert_eq!(
            missing.fix.as_deref(),
            Some("Install Git: https://git-scm.com/downloads")
        );

        let timed_out = to_preset_error(
            &RawFailure::Git(GitError::new(GitFailure::TimedOut, "ignored")),
            repo,
            Some(sha),
        );
        assert_eq!(
            timed_out.message,
            format!(
                "Couldn't download the preset collection {repo}: it timed out after 2 minutes."
            )
        );
        assert_eq!(
            timed_out.fix.as_deref(),
            Some(
                "Try again. Run openspec list somewhere with internet access, such as your own terminal. Or clone the repo yourself, and in openspec/config.yaml replace repo and sha with path."
            )
        );

        let offline = to_preset_error(
            &RawFailure::Git(GitError::new(GitFailure::Offline, "Could not resolve host")),
            repo,
            None,
        );
        assert_eq!(
            offline.message,
            format!(
                "Couldn't download the preset collection {repo}: this machine can't reach its git host (Could not resolve host)."
            )
        );
        assert_eq!(
            offline.fix.as_deref(),
            Some("Run this command somewhere with internet access, such as your own terminal.")
        );

        let absent = to_preset_error(
            &RawFailure::Git(GitError::new(GitFailure::NoSuchCommit, "not our ref")),
            repo,
            Some(sha),
        );
        assert_eq!(absent.code, "preset_commit_missing");
        assert_eq!(
            absent.message,
            format!("The preset collection {repo} doesn't have the commit {sha}.")
        );
        assert_eq!(
            absent.fix.as_deref(),
            Some("Move to its latest commit with: openspec preset update")
        );

        let other = to_preset_error(
            &RawFailure::Git(GitError::new(GitFailure::Other, "Permission denied")),
            repo,
            Some(sha),
        );
        assert_eq!(
            other.message,
            format!("Couldn't download the preset collection {repo}: Permission denied.")
        );
        assert_eq!(
            other.fix.as_deref(),
            Some("Check the URL, and that you can clone the repo with Git on this machine.")
        );
    }

    #[test]
    fn cache_directory_name_and_hash_follow_oracle() {
        let data = Path::new("/tmp/preset-cache-unit");
        let sha = "3f9c2e1a7b5d4c0e9f8a1b2c3d4e5f6a7b8c9d0e";
        let path = preset_collection_dir_at(data, "https://github.com/acme/presets", sha);
        let parent = path.parent().unwrap();
        let parent_name = parent.file_name().unwrap().to_string_lossy();
        let hash = format!("{:x}", Sha256::digest(b"https://github.com/acme/presets"));
        assert_eq!(
            path,
            data.join("presets")
                .join(format!("presets-{}", &hash[..12]))
                .join(sha)
        );
        assert_eq!(parent_name.len(), "presets-".len() + 12);
        let odd = preset_collection_dir_at(
            data,
            "https://github.com/acme/some%20repo-name-that-is-longer-than-forty-characters-total",
            sha,
        );
        let odd_name = odd.parent().unwrap().file_name().unwrap().to_string_lossy();
        assert!(odd_name.starts_with("some-20repo-name"));
        assert_eq!(odd_name.len(), 40 + 1 + 12);
        let fallback = preset_collection_dir_at(data, "not-a-url", sha);
        assert!(
            fallback
                .parent()
                .unwrap()
                .file_name()
                .unwrap()
                .to_string_lossy()
                .starts_with("presets-")
        );
    }

    #[test]
    fn missing_and_write_error_mapping_uses_expected_fix_variants() {
        let other = to_preset_error(
            &RawFailure::Other("boom".to_owned()),
            "https://example.test/repo",
            Some("a".repeat(40).as_str()),
        );
        assert_eq!(other.code, "preset_download_failed");
        assert_eq!(
            other.message,
            "Couldn't download the preset collection https://example.test/repo: boom"
        );
        assert_eq!(other.fix.as_deref(), Some("Try again."));

        let permission = to_preset_error(
            &RawFailure::PermissionDenied("EACCES".to_owned()),
            "https://example.test/repo",
            Some("a".repeat(40).as_str()),
        );
        let fix = permission.fix.as_deref().unwrap();
        assert!(fix.contains("Run openspec list somewhere with internet access"));
        assert!(permission.message.contains("can't write to "));

        assert_eq!(
            cache_write_message(None),
            "can't write to the global preset cache."
        );

        let unknown = to_preset_error(
            &RawFailure::PermissionDenied("EACCES".to_owned()),
            "https://example.test/repo",
            None,
        );
        assert_eq!(
            unknown.fix.as_deref(),
            Some("Run this command somewhere with internet access, such as your own terminal.")
        );
    }

    #[test]
    fn readable_diff_hides_control_and_format_characters() {
        assert_eq!(
            readable_diff("a\r\nb\u{202e}c\u{001b}[2K\tz\n"),
            "a\nb?c?[2K\tz\n"
        );
    }

    #[test]
    fn diff_output_classification_rejects_overflow_and_killed_exit_one() {
        let args = vec!["diff".to_owned()];
        let overflow = GitProcessOutput {
            status_code: Some(1),
            stdout: "--- old\n+++ new\npartial".to_owned(),
            stderr: String::new(),
            killed: false,
            overflow: Some("stdout"),
            spawn_error: None,
            spawn_not_found: false,
        };
        let error = diff_output_from_process(&args, &overflow).unwrap_err();
        assert_eq!(error.failure, GitFailure::Other);
        assert_eq!(error.message, "stdout maxBuffer length exceeded");

        let killed = GitProcessOutput {
            status_code: Some(1),
            stdout: "--- old\n+++ new\npartial".to_owned(),
            stderr: String::new(),
            killed: true,
            overflow: None,
            spawn_error: None,
            spawn_not_found: false,
        };
        let error = diff_output_from_process(&args, &killed).unwrap_err();
        assert_eq!(error.failure, GitFailure::TimedOut);

        let normal = GitProcessOutput {
            status_code: Some(1),
            stdout: "--- old\n+++ new\n".to_owned(),
            stderr: String::new(),
            killed: false,
            overflow: None,
            spawn_error: None,
            spawn_not_found: false,
        };
        assert_eq!(
            diff_output_from_process(&args, &normal).unwrap(),
            "--- old\n+++ new\n"
        );
    }

    #[cfg(unix)]
    #[test]
    fn process_runner_times_out_kills_and_bounds_output() {
        let started = Instant::now();
        let spec = GitRunSpec {
            program: "sh".to_owned(),
            args: vec!["-c".to_owned(), "sleep 5".to_owned()],
            cwd: std::env::temp_dir(),
            env_remove: vec![],
            env_set: vec![],
            timeout_ms: 50,
            output_cap: 1024,
        };
        let output = SystemGit.execute(&spec);
        assert!(output.killed);
        assert_eq!(output.overflow, None);
        assert!(started.elapsed() < Duration::from_secs(2));
        let error = git_error_from_process_output(&spec.args, &output).unwrap();
        assert_eq!(error.failure, GitFailure::TimedOut);

        let spec = GitRunSpec {
            program: "sh".to_owned(),
            args: vec![
                "-c".to_owned(),
                "yes abcdefghijklmnopqrstuvwxyz | head -c 10000".to_owned(),
            ],
            cwd: std::env::temp_dir(),
            env_remove: vec![],
            env_set: vec![],
            timeout_ms: 5_000,
            output_cap: 32,
        };
        let output = SystemGit.execute(&spec);
        assert_eq!(output.overflow, Some("stdout"));
        assert!(!output.killed);
        assert!(output.stdout.len() <= 32);
        let error = git_error_from_process_output(&spec.args, &output).unwrap();
        assert_eq!(error.failure, GitFailure::Other);
        assert_eq!(error.message, "stdout maxBuffer length exceeded");
        let mapped = to_preset_error(
            &RawFailure::Git(error),
            "https://example.test/repo",
            Some("3f9c2e1a7b5d4c0e9f8a1b2c3d4e5f6a7b8c9d0e"),
        );
        assert_eq!(mapped.code, "preset_download_failed");
        assert!(
            mapped
                .message
                .ends_with(": stdout maxBuffer length exceeded.")
        );
        assert_eq!(
            mapped.fix.as_deref(),
            Some("Check the URL, and that you can clone the repo with Git on this machine.")
        );

        let overflow_error = to_git_error_from_output_with_overflow(
            &["fetch".to_owned()],
            "",
            "",
            Some("stderr"),
            false,
            Some(0),
            None,
            false,
        )
        .unwrap();
        assert_eq!(overflow_error.failure, GitFailure::Other);
        assert_eq!(overflow_error.message, "stderr maxBuffer length exceeded");
    }
}
