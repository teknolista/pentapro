//! Command receipts (I6 SL3): explicit argv, timeout, process group, v1 receipt.

use crate::platform::PlatformOpenOptions;
use crate::run_state::{Error, Result, error, fingerprint};
use crate::strict_json::{self, Value};
use crate::time_util;
use serde_json::json;
use sha2::{Digest, Sha256};
use std::ffi::OsString;
use std::fs;
use std::io::Write;
#[cfg(unix)]
use std::os::unix::process::{CommandExt, ExitStatusExt};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
#[cfg(unix)]
use std::sync::atomic::{AtomicI32, Ordering};
use std::time::{Duration, Instant};

#[cfg(unix)]
static INTERRUPTED: AtomicI32 = AtomicI32::new(0);

#[cfg(unix)]
extern "C" fn interrupt(signal: libc::c_int) {
    INTERRUPTED.store(signal, Ordering::SeqCst);
}

#[cfg(unix)]
type SignalHandler = libc::sighandler_t;
#[cfg(not(unix))]
type SignalHandler = ();

#[cfg(unix)]
fn install_handlers() -> (SignalHandler, SignalHandler) {
    let previous_int =
        unsafe { libc::signal(libc::SIGINT, interrupt as *const () as libc::sighandler_t) };
    let previous_term =
        unsafe { libc::signal(libc::SIGTERM, interrupt as *const () as libc::sighandler_t) };
    (previous_int, previous_term)
}

#[cfg(not(unix))]
fn install_handlers() -> (SignalHandler, SignalHandler) {
    ((), ())
}

#[cfg(unix)]
fn restore_handlers(previous_int: SignalHandler, previous_term: SignalHandler) {
    unsafe {
        libc::signal(libc::SIGINT, previous_int);
        libc::signal(libc::SIGTERM, previous_term);
    }
}

#[cfg(not(unix))]
fn restore_handlers(_: SignalHandler, _: SignalHandler) {}

fn interrupted() -> i32 {
    #[cfg(unix)]
    {
        INTERRUPTED.load(Ordering::SeqCst)
    }
    #[cfg(not(unix))]
    {
        0
    }
}

#[cfg(unix)]
fn terminate(_child: &mut Child, pid: i32) {
    unsafe { libc::kill(-pid, libc::SIGKILL) };
}

#[cfg(test)]
thread_local! {
    static TEST_TASKKILL_MISSING: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

#[cfg(not(unix))]
fn terminate(child: &mut Child, pid: i32) {
    #[cfg(test)]
    {
        // Test-only seam: forces the helper to be unavailable so the
        // failed-helper path can be exercised end to end. Thread-local keeps
        // parallel unit tests independent.
        if TEST_TASKKILL_MISSING.with(std::cell::Cell::get) {
            windows_tree::terminate_tree_with(None, child, pid);
            return;
        }
    }
    windows_tree::terminate_tree(child, pid);
}

/// Windows timeout termination: an absolute System32 `taskkill /T /F`, bounded
/// to five seconds, followed by an unconditional `child.kill()` so a failed
/// helper can never leave `child.wait()` blocked.
#[cfg(windows)]
mod windows_tree {
    use std::ffi::OsString;
    use std::os::windows::ffi::OsStringExt;
    use std::os::windows::process::CommandExt;
    use std::path::PathBuf;
    use std::process::{Child, Command, Stdio};
    use std::time::{Duration, Instant};

    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    const MAX_SYSTEM_DIRECTORY: usize = 32_768;
    const HELPER_BOUND: Duration = Duration::from_secs(5);

    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GetSystemDirectoryW(buffer: *mut u16, size: u32) -> u32;
    }

    fn system_taskkill() -> Option<PathBuf> {
        let mut buffer = vec![0u16; MAX_SYSTEM_DIRECTORY];
        let length = unsafe { GetSystemDirectoryW(buffer.as_mut_ptr(), buffer.len() as u32) };
        if length == 0 || length as usize >= buffer.len() {
            return None;
        }
        buffer.truncate(length as usize);
        let directory = PathBuf::from(OsString::from_wide(&buffer));
        let tool = directory.join("taskkill.exe");
        (tool.is_absolute() && tool.is_file()).then_some(tool)
    }

    #[cfg(test)]
    pub fn resolved_taskkill_is_system_absolute() -> bool {
        system_taskkill().is_some_and(|path| {
            path.is_absolute()
                && path
                    .parent()
                    .and_then(|parent| parent.file_name())
                    .and_then(|name| name.to_str())
                    .is_some_and(|name| name.eq_ignore_ascii_case("System32"))
        })
    }

    pub fn terminate_tree(child: &mut Child, pid: i32) {
        terminate_tree_with(system_taskkill(), child, pid);
    }

    pub fn terminate_tree_with(tool: Option<PathBuf>, child: &mut Child, pid: i32) {
        if let Some(tool) = tool.filter(|path| path.is_absolute() && path.is_file()) {
            let mut command = Command::new(tool);
            command
                .arg("/PID")
                .arg(pid.to_string())
                .arg("/T")
                .arg("/F")
                .stdin(Stdio::null())
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .creation_flags(CREATE_NO_WINDOW)
                .current_dir(std::env::temp_dir());
            if let Ok(mut helper) = command.spawn() {
                let deadline = Instant::now() + HELPER_BOUND;
                loop {
                    match helper.try_wait() {
                        Ok(Some(_)) | Err(_) => break,
                        Ok(None) => {
                            if Instant::now() >= deadline {
                                let _ = helper.kill();
                                let _ = helper.wait();
                                break;
                            }
                            std::thread::sleep(Duration::from_millis(25));
                        }
                    }
                }
            }
        }
        let _ = child.kill();
    }
}

fn platform_exit_code(status: std::process::ExitStatus) -> i64 {
    #[cfg(unix)]
    {
        status.code().map_or_else(
            || -(status.signal().unwrap_or(0) as i64),
            |code| code as i64,
        )
    }
    #[cfg(not(unix))]
    {
        status.code().map_or(-1, |code| code as i64)
    }
}

fn reraise(signal: i32) {
    #[cfg(unix)]
    unsafe {
        libc::signal(signal, libc::SIG_DFL);
        libc::raise(signal);
    }
    #[cfg(not(unix))]
    {
        let _ = signal;
    }
}

fn hex(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        out.push_str(&format!("{byte:02x}"));
    }
    out
}

fn argv_hash(argv: &[OsString]) -> String {
    let mut canonical = String::from("[");
    for (index, argument) in argv.iter().enumerate() {
        if index > 0 {
            canonical.push(',');
        }
        canonical.push_str(&strict_json::python_ascii_bytes(
            argument.as_encoded_bytes(),
        ));
    }
    canonical.push(']');
    hex(Sha256::digest(canonical.as_bytes()).as_slice())
}

fn receipt_value(
    started_at: String,
    duration: f64,
    argv: &[OsString],
    exit_code: i64,
    timed_out: bool,
    interruption: Option<i32>,
    snapshot: &crate::run_state::Snapshot,
) -> Value {
    Value::object([
        ("version", Value::int(1)),
        ("started_at", Value::string(started_at)),
        ("duration_seconds", Value::Number(format!("{duration:.6}"))),
        (
            "command",
            Value::object([
                ("argument_count", Value::int(argv.len() as i64)),
                ("argv_sha256", Value::string(argv_hash(argv))),
            ]),
        ),
        ("exit_code", Value::int(exit_code)),
        ("timed_out", Value::Bool(timed_out)),
        (
            "interruption_signal",
            interruption.map_or(Value::Null, |s| Value::int(s as i64)),
        ),
        (
            "git",
            Value::object([
                ("fingerprint", Value::string(snapshot.fingerprint.clone())),
                ("head", Value::string(snapshot.head.clone())),
            ]),
        ),
    ])
}

pub fn exec(repo: &Path, receipt: &Path, timeout: f64, argv: &[OsString]) -> Result<i32> {
    if argv.is_empty() || !timeout.is_finite() || timeout <= 0.0 {
        return Err(error(
            "usage_error",
            "provide a command and a finite positive timeout",
        ));
    }
    let timeout = Duration::try_from_secs_f64(timeout)
        .map_err(|_| error("usage_error", "timeout is outside the supported range"))?;
    let receipt = if receipt.is_absolute() {
        receipt.to_path_buf()
    } else {
        std::env::current_dir()
            .map_err(|e| error("io_error", e.to_string()))?
            .join(receipt)
    };
    let parent = receipt
        .parent()
        .ok_or_else(|| error("invalid_content", "receipt requires a parent directory"))?
        .to_path_buf();
    if !parent.is_dir() {
        return Err(error(
            "invalid_content",
            "receipt parent must be an existing directory",
        ));
    }
    let canonical_parent =
        fs::canonicalize(&parent).map_err(|e| error("io_error", format!("receipt parent: {e}")))?;
    if canonical_parent != parent {
        return Err(error(
            "unsafe_path",
            "receipt parent must not contain symlinks",
        ));
    }
    match fs::symlink_metadata(&receipt) {
        Ok(_) => return Err(error("already_exists", "receipt already exists")),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
        Err(e) => return Err(error("io_error", format!("{}: {e}", receipt.display()))),
    }
    let snapshot = fingerprint(repo)?;
    let started_at = time_util::Timestamp::now().format();
    let begin = Instant::now();
    let deadline = begin
        .checked_add(timeout)
        .ok_or_else(|| error("usage_error", "timeout is outside the supported range"))?;
    #[cfg(unix)]
    INTERRUPTED.store(0, Ordering::SeqCst);
    let (previous_int, previous_term) = install_handlers();
    let mut command = Command::new(&argv[0]);
    command
        .args(&argv[1..])
        .current_dir(repo)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    #[cfg(unix)]
    command.process_group(0);
    let mut child = match command.spawn() {
        Ok(child) => child,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            restore_handlers(previous_int, previous_term);
            let value = receipt_value(
                started_at,
                begin.elapsed().as_secs_f64(),
                argv,
                127,
                false,
                None,
                &snapshot,
            );
            publish(&receipt, &value)?;
            return Ok(127);
        }
        Err(e) if e.kind() == std::io::ErrorKind::PermissionDenied => {
            restore_handlers(previous_int, previous_term);
            let value = receipt_value(
                started_at,
                begin.elapsed().as_secs_f64(),
                argv,
                126,
                false,
                None,
                &snapshot,
            );
            publish(&receipt, &value)?;
            return Ok(126);
        }
        Err(e) => {
            restore_handlers(previous_int, previous_term);
            return Err(error(
                "io_error",
                format!("spawn {}: {e}", argv[0].to_string_lossy()),
            ));
        }
    };
    let pid = child.id() as i32;
    let mut timed_out = false;
    let status = loop {
        if let Some(status) = child
            .try_wait()
            .map_err(|e| error("io_error", format!("wait: {e}")))?
        {
            break Some(status);
        }
        if interrupted() != 0 {
            terminate(&mut child, pid);
            break Some(
                child
                    .wait()
                    .map_err(|e| error("io_error", format!("wait: {e}")))?,
            );
        }
        if Instant::now() >= deadline {
            timed_out = true;
            terminate(&mut child, pid);
            let _ = child.wait();
            break None;
        }
        std::thread::sleep(Duration::from_millis(10));
    };
    let interruption = match interrupted() {
        0 => None,
        signal => Some(signal),
    };
    if interruption.is_some() {
        terminate(&mut child, pid);
    }
    let exit_code = if timed_out {
        124
    } else {
        platform_exit_code(status.expect("status unless timed out"))
    };
    let value = receipt_value(
        started_at,
        begin.elapsed().as_secs_f64(),
        argv,
        exit_code,
        timed_out,
        interruption,
        &snapshot,
    );
    publish(&receipt, &value)?;
    restore_handlers(previous_int, previous_term);
    if let Some(signal) = interruption {
        reraise(signal);
    }
    Ok(if exit_code < 0 {
        128 - exit_code as i32
    } else {
        exit_code as i32
    })
}

static TEMP_COUNTER: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

/// Removes the publication temp file when dropped, including every error path.
struct TempGuard {
    path: PathBuf,
}

impl Drop for TempGuard {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.path);
    }
}

#[derive(Clone, Copy, Default)]
struct PublishFaults {
    write: bool,
    sync: bool,
    link: bool,
}

fn temp_path(target: &Path) -> PathBuf {
    use std::sync::atomic::Ordering;
    let parent = target.parent().unwrap_or_else(|| Path::new("."));
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|duration| duration.as_nanos())
        .unwrap_or(0);
    let counter = TEMP_COUNTER.fetch_add(1, Ordering::Relaxed);
    let name = target
        .file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_default();
    parent.join(format!(
        ".receipt-{}-{}-{}-{}",
        std::process::id(),
        nanos,
        counter,
        name
    ))
}

fn publish(target: &Path, value: &Value) -> Result<()> {
    publish_with(target, value, PublishFaults::default())
}

fn publish_with(target: &Path, value: &Value, faults: PublishFaults) -> Result<()> {
    let mut last = None;
    for _ in 0..32 {
        let temp = temp_path(target);
        let mut file = match fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .private()
            .open(&temp)
        {
            Ok(file) => file,
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {
                // Never remove a file this process did not create.
                last = Some(e);
                continue;
            }
            Err(e) => {
                return Err(error("io_error", format!("{}: {e}", temp.display())));
            }
        };
        let guard = TempGuard { path: temp.clone() };
        if faults.write {
            return Err(error(
                "io_error",
                format!("{}: injected write failure", temp.display()),
            ));
        }
        let written = file.write_all(value.pretty().as_bytes()).and_then(|_| {
            if faults.sync {
                return Err(std::io::Error::other("injected sync failure"));
            }
            file.sync_all()
        });
        drop(file);
        if let Err(e) = written {
            return Err(error("io_error", format!("{}: {e}", temp.display())));
        }
        if faults.link {
            return Err(error(
                "io_error",
                format!("{}: injected hard-link failure", target.display()),
            ));
        }
        if let Err(e) = fs::hard_link(&temp, target) {
            return Err(error("io_error", format!("{}: {e}", target.display())));
        }
        // The guard removes the temp; a removal failure is best-effort and does
        // not invalidate the published target.
        drop(guard);
        return Ok(());
    }
    let detail = last
        .map(|e| e.to_string())
        .unwrap_or_else(|| "no unique temp name".to_owned());
    Err(error("io_error", format!("{}: {detail}", target.display())))
}

pub(crate) fn validate_receipt(value: &Value) -> Result<()> {
    crate::run_state::fields(
        value,
        &[
            "version",
            "started_at",
            "duration_seconds",
            "command",
            "exit_code",
            "timed_out",
            "interruption_signal",
            "git",
        ],
        "receipt",
    )?;
    if value.get("version").and_then(Value::as_i64) != Some(1)
        || !value
            .get("duration_seconds")
            .and_then(Value::as_f64)
            .is_some_and(|v| v >= 0.0)
        || value.get("exit_code").and_then(Value::as_i64).is_none()
        || !matches!(value.get("timed_out"), Some(Value::Bool(_)))
    {
        return Err(error("invalid_content", "Invalid receipt fields"));
    }
    time_util::parse(
        value
            .get("started_at")
            .and_then(Value::as_str)
            .ok_or_else(|| error("invalid_content", "Invalid receipt timestamp"))?,
    )?;
    if !matches!(value.get("interruption_signal"), Some(Value::Null))
        && value
            .get("interruption_signal")
            .and_then(Value::as_i64)
            .is_none()
    {
        return Err(error("invalid_content", "Invalid interruption signal"));
    }
    let command = value
        .get("command")
        .ok_or_else(|| error("invalid_content", "Invalid receipt command"))?;
    crate::run_state::fields(
        command,
        &["argument_count", "argv_sha256"],
        "receipt command",
    )?;
    if command
        .get("argument_count")
        .and_then(Value::as_u64)
        .is_none()
        || command
            .get("argv_sha256")
            .and_then(Value::as_str)
            .is_none_or(|v| !crate::run_state::is_hash(v))
    {
        return Err(error("invalid_content", "Invalid receipt command"));
    }
    let git = value
        .get("git")
        .ok_or_else(|| error("invalid_content", "Invalid receipt git"))?;
    crate::run_state::fields(git, &["fingerprint", "head"], "receipt git")?;
    if git
        .get("fingerprint")
        .and_then(Value::as_str)
        .is_none_or(|v| !crate::run_state::is_hash(v))
        || git.get("head").and_then(Value::as_str).is_none_or(|v| {
            !(40..=64).contains(&v.len()) || !v.bytes().all(|b| b.is_ascii_hexdigit())
        })
    {
        return Err(error("invalid_content", "Invalid receipt git identity"));
    }
    Ok(())
}

pub fn verify(
    repo: &Path,
    receipt: &Path,
    expect_exit: Option<i64>,
    expect_fingerprint: Option<&str>,
    expect_head: Option<&str>,
    expect_sha256: Option<&str>,
) -> Result<serde_json::Value> {
    if !repo.is_dir() {
        return Err(error(
            "usage_error",
            format!("--repo must be an existing directory: {}", repo.display()),
        ));
    }
    let metadata = match fs::symlink_metadata(receipt) {
        Ok(metadata) => metadata,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            return Err(error("receipt_missing", "Receipt does not exist"));
        }
        Err(e) => return Err(error("io_error", format!("{}: {e}", receipt.display()))),
    };
    if !metadata.is_file()
        || metadata.file_type().is_symlink()
        || !crate::platform::single_link_path(receipt, &metadata)
            .map_err(|e| error("invalid_content", e.0))?
    {
        return Err(error("invalid_content", "Receipt must be a regular file"));
    }
    let bytes =
        fs::read(receipt).map_err(|e| error("io_error", format!("{}: {e}", receipt.display())))?;
    let value = strict_json::parse(&bytes).map_err(|e| error("invalid_content", e.0))?;
    validate_receipt(&value)?;
    let digest = hex(Sha256::digest(&bytes).as_slice());
    if let Some(expected) = expect_exit
        && value.get("exit_code").and_then(Value::as_i64) != Some(expected)
    {
        return Err(error("receipt_mismatch", "Receipt exit does not match"));
    }
    if let Some(expected) = expect_fingerprint
        && value
            .get("git")
            .and_then(|git| git.get("fingerprint"))
            .and_then(Value::as_str)
            != Some(expected)
    {
        return Err(error(
            "receipt_mismatch",
            "Receipt fingerprint does not match",
        ));
    }
    if let Some(expected) = expect_head
        && value
            .get("git")
            .and_then(|git| git.get("head"))
            .and_then(Value::as_str)
            != Some(expected)
    {
        return Err(error("receipt_mismatch", "Receipt HEAD does not match"));
    }
    if let Some(expected) = expect_sha256
        && digest != expected
    {
        return Err(error("receipt_mismatch", "Receipt digest does not match"));
    }
    Ok(json!({
        "valid": true,
        "receipt": {
            "version": value.get("version").and_then(Value::as_i64),
            "exit_code": value.get("exit_code").and_then(Value::as_i64),
            "timed_out": value.get("timed_out").and_then(Value::as_bool),
            "interruption_signal": value.get("interruption_signal").and_then(Value::as_i64),
            "git": {
                "fingerprint": value.get("git").and_then(|g| g.get("fingerprint")).and_then(Value::as_str),
                "head": value.get("git").and_then(|g| g.get("head")).and_then(Value::as_str),
            }
        },
        "receipt_sha256": digest,
    }))
}

fn envelope(command: &str, data: serde_json::Value) -> serde_json::Value {
    json!({"schema_version": 1, "command": command, "data": data})
}

fn emit_error(command: &str, json: bool, error: &Error) {
    if json {
        eprintln!(
            "{}",
            json!({"schema_version": 1, "command": command, "error": {"code": error.code, "message": error.message}})
        );
    } else {
        eprintln!("{}: {}", error.code, error.message);
    }
}

fn fail(command: &str, json: bool, error: Error) -> i32 {
    emit_error(command, json, &error);
    if error.code == "usage_error" { 2 } else { 1 }
}

fn print_human(command: &str, data: &serde_json::Value) {
    match command {
        "receipt verify" => {
            let receipt = data.get("receipt");
            let field = |name: &str| receipt.and_then(|receipt| receipt.get(name));
            println!(
                "Receipt verified: exit {}, timed out {}, sha256 {}",
                field("exit_code")
                    .and_then(serde_json::Value::as_i64)
                    .map(|code| code.to_string())
                    .unwrap_or_else(|| "unknown".to_owned()),
                field("timed_out")
                    .and_then(serde_json::Value::as_bool)
                    .unwrap_or(false),
                data.get("receipt_sha256")
                    .and_then(serde_json::Value::as_str)
                    .unwrap_or("unknown")
            );
            if let Some(signal) = field("interruption_signal").and_then(serde_json::Value::as_i64) {
                println!("Interruption signal: {signal}");
            }
            let git = field("git");
            println!(
                "Git: fingerprint {}, HEAD {}",
                git.and_then(|git| git.get("fingerprint"))
                    .and_then(serde_json::Value::as_str)
                    .unwrap_or("unknown"),
                git.and_then(|git| git.get("head"))
                    .and_then(serde_json::Value::as_str)
                    .unwrap_or("unknown")
            );
        }
        _ => println!("{command} completed."),
    }
}

pub fn cli(args: &[String]) -> i32 {
    let args: Vec<OsString> = args.iter().map(OsString::from).collect();
    cli_os(&args)
}

pub fn cli_os(args: &[OsString]) -> i32 {
    let option_end = args
        .iter()
        .position(|value| value.to_str() == Some("--"))
        .unwrap_or(args.len());
    let options = &args[..option_end];
    let json_requested = options.iter().any(|value| value.to_str() == Some("--json"));
    let help_requested = options
        .iter()
        .any(|value| matches!(value.to_str(), Some("--help" | "-h")));
    if help_requested {
        println!(
            "usage: pro5 receipt exec --repo <path> --receipt <new-file> --timeout <seconds> [--json] -- <command> [args...]"
        );
        println!(
            "       pro5 receipt verify --receipt <file> [--repo <path>] [--expect-exit <n>] [--expect-fingerprint <sha256>] [--expect-head <sha>] [--expect-sha256 <sha256>] [--json]"
        );
        return 0;
    }
    let command = args.first().and_then(|value| value.to_str()).unwrap_or("");
    if !["exec", "verify"].contains(&command) {
        let message = if command.is_empty() || command.starts_with('-') {
            "missing command"
        } else {
            "unknown command"
        };
        return fail("receipt", json_requested, error("usage_error", message));
    }
    let full = format!("receipt {command}");
    let mut repo = match std::env::current_dir() {
        Ok(repo) => repo,
        Err(e) => return fail(&full, json_requested, error("io_error", e.to_string())),
    };
    let mut receipt = None;
    let mut timeout = None;
    let mut expect_exit = None;
    let mut expect_fingerprint = None;
    let mut expect_head = None;
    let mut expect_sha = None;
    let json = json_requested;
    let mut argv: Vec<OsString> = Vec::new();
    let mut index = 1;
    while index < args.len() {
        let flag = args[index].to_str().unwrap_or("");
        match flag {
            "--" => {
                argv = args[index + 1..].to_vec();
                break;
            }
            "--repo" => {
                index += 1;
                let Some(value) = args
                    .get(index)
                    .filter(|value| !value.to_string_lossy().starts_with("--"))
                else {
                    return fail(
                        &full,
                        json_requested,
                        error("usage_error", "--repo requires a value"),
                    );
                };
                repo = PathBuf::from(value);
            }
            "--receipt" => {
                index += 1;
                match args
                    .get(index)
                    .filter(|value| !value.to_string_lossy().starts_with("--"))
                {
                    Some(value) => receipt = Some(PathBuf::from(value)),
                    None => {
                        return fail(
                            &full,
                            json_requested,
                            error("usage_error", "--receipt requires a value"),
                        );
                    }
                }
            }
            "--timeout" => {
                index += 1;
                let Some(value) = args
                    .get(index)
                    .filter(|value| !value.to_string_lossy().starts_with("--"))
                    .and_then(|value| value.to_str())
                else {
                    return fail(
                        &full,
                        json_requested,
                        error("usage_error", "--timeout requires a value"),
                    );
                };
                timeout = value.parse::<f64>().ok();
            }
            "--expect-exit" => {
                index += 1;
                let Some(value) = args
                    .get(index)
                    .filter(|value| !value.to_string_lossy().starts_with("--"))
                    .and_then(|value| value.to_str())
                else {
                    return fail(
                        &full,
                        json_requested,
                        error("usage_error", "--expect-exit requires a value"),
                    );
                };
                match value.parse::<i64>() {
                    Ok(value) => expect_exit = Some(value),
                    Err(_) => {
                        return fail(
                            &full,
                            json_requested,
                            error("usage_error", "invalid --expect-exit"),
                        );
                    }
                }
            }
            "--expect-fingerprint" => {
                index += 1;
                let Some(value) = args
                    .get(index)
                    .filter(|value| !value.to_string_lossy().starts_with("--"))
                    .and_then(|value| value.to_str())
                else {
                    return fail(
                        &full,
                        json_requested,
                        error("usage_error", "--expect-fingerprint requires a value"),
                    );
                };
                expect_fingerprint = Some(value.to_owned());
            }
            "--expect-head" => {
                index += 1;
                let Some(value) = args
                    .get(index)
                    .filter(|value| !value.to_string_lossy().starts_with("--"))
                    .and_then(|value| value.to_str())
                else {
                    return fail(
                        &full,
                        json_requested,
                        error("usage_error", "--expect-head requires a value"),
                    );
                };
                expect_head = Some(value.to_owned());
            }
            "--expect-sha256" => {
                index += 1;
                let Some(value) = args
                    .get(index)
                    .filter(|value| !value.to_string_lossy().starts_with("--"))
                    .and_then(|value| value.to_str())
                else {
                    return fail(
                        &full,
                        json_requested,
                        error("usage_error", "--expect-sha256 requires a value"),
                    );
                };
                expect_sha = Some(value.to_owned());
            }
            "--json" => {}
            other => {
                return fail(
                    &full,
                    json_requested,
                    error("usage_error", format!("unexpected argument: {other}")),
                );
            }
        }
        index += 1;
    }
    let Some(receipt) = receipt else {
        return fail(
            &full,
            json_requested,
            error("usage_error", "--receipt required"),
        );
    };
    if command == "exec" {
        let Some(timeout) = timeout else {
            return fail(
                &full,
                json_requested,
                error("usage_error", "--timeout required"),
            );
        };
        return match exec(&repo, &receipt, timeout, &argv) {
            Ok(code) => {
                if !json {
                    println!(
                        "Receipt written to {} (child exit {code}).",
                        receipt.display()
                    );
                }
                code
            }
            Err(error) => {
                emit_error(&full, json, &error);
                if matches!(
                    error.code,
                    "usage_error"
                        | "invalid_content"
                        | "unsafe_path"
                        | "already_exists"
                        | "io_error"
                        | "project_not_found"
                ) {
                    2
                } else {
                    1
                }
            }
        };
    }
    match verify(
        &repo,
        &receipt,
        expect_exit,
        expect_fingerprint.as_deref(),
        expect_head.as_deref(),
        expect_sha.as_deref(),
    ) {
        Ok(data) => {
            if json {
                println!("{}", envelope(&full, data));
            } else {
                print_human(&full, &data);
            }
            0
        }
        Err(error) => fail(&full, json, error),
    }
}

#[cfg(all(test, unix))]
mod publication_tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn temp_dir() -> PathBuf {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let dir =
            std::env::temp_dir().join(format!("pentapro-publish-{}-{nanos}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn sample() -> Value {
        Value::object([("version", Value::int(1))])
    }

    fn temps(dir: &Path) -> Vec<String> {
        let mut names: Vec<String> = fs::read_dir(dir)
            .unwrap()
            .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
            .filter(|name| name.starts_with(".receipt-"))
            .collect();
        names.sort();
        names
    }

    #[test]
    fn stale_and_same_pid_temp_names_do_not_block_publication() {
        let dir = temp_dir();
        let target = dir.join("receipt.json");
        let stale_name = format!(".receipt-{}-receipt.json", std::process::id());
        let stale = dir.join(&stale_name);
        fs::write(&stale, b"stale").unwrap();

        publish(&target, &sample()).unwrap();
        publish(&dir.join("second.json"), &sample()).unwrap();

        assert!(target.is_file());
        assert!(dir.join("second.json").is_file());
        assert!(stale.is_file(), "the old-style temp must not be reused");
        assert_eq!(
            temps(&dir),
            vec![stale_name],
            "only the pre-existing temp may remain"
        );

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn every_error_path_removes_the_temp() {
        for (label, faults) in [
            (
                "write",
                PublishFaults {
                    write: true,
                    ..PublishFaults::default()
                },
            ),
            (
                "sync",
                PublishFaults {
                    sync: true,
                    ..PublishFaults::default()
                },
            ),
            (
                "link",
                PublishFaults {
                    link: true,
                    ..PublishFaults::default()
                },
            ),
        ] {
            let dir = temp_dir();
            let target = dir.join(format!("{label}.json"));
            let failure = publish_with(&target, &sample(), faults).unwrap_err();
            assert_eq!(failure.code, "io_error");
            assert!(!target.exists(), "{label}: target must not exist");
            assert!(
                temps(&dir).is_empty(),
                "{label}: temp leaked {:?}",
                temps(&dir)
            );
            let _ = fs::remove_dir_all(&dir);
        }
    }
}

#[cfg(all(test, windows))]
mod windows_tests {
    use super::*;

    fn temp_git_dir() -> PathBuf {
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let dir =
            std::env::temp_dir().join(format!("pentapro-exec-{}-{nanos}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        // `receipt::exec` compares `canonicalize(parent)` with the supplied
        // parent; Windows canonicalization yields a verbatim `\\?\` path.
        let dir = fs::canonicalize(&dir).unwrap();
        let git = |args: &[&str]| {
            let status = Command::new("git")
                .args(args)
                .current_dir(&dir)
                .status()
                .unwrap();
            assert!(status.success(), "git {args:?}");
        };
        git(&["init", "-q"]);
        git(&["config", "user.email", "test@example.com"]);
        git(&["config", "user.name", "Test"]);
        fs::write(dir.join("README.md"), "seed\n").unwrap();
        git(&["add", "README.md"]);
        git(&["commit", "-qm", "seed"]);
        dir
    }

    #[test]
    fn taskkill_resolution_is_absolute_system32() {
        assert!(
            windows_tree::resolved_taskkill_is_system_absolute(),
            "taskkill must resolve to an absolute System32 path"
        );
    }

    #[test]
    fn failed_helper_still_kills_the_direct_child() {
        let mut child = Command::new("cmd")
            .args(["/C", "ping -n 60 127.0.0.1 > nul"])
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .unwrap();
        assert!(
            child.try_wait().unwrap().is_none(),
            "the direct child must be alive before termination"
        );
        let started = Instant::now();
        let pid = child.id() as i32;
        windows_tree::terminate_tree_with(
            Some(PathBuf::from(r"C:\__pentapro_missing_taskkill.exe")),
            &mut child,
            pid,
        );
        let status = child.wait().unwrap();
        assert!(started.elapsed() < Duration::from_secs(8));
        assert!(!status.success());
    }

    #[test]
    fn failed_helper_receipt_exec_returns_124() {
        let dir = temp_git_dir();
        let receipt = dir.join("receipt.json");
        TEST_TASKKILL_MISSING.with(|flag| flag.set(true));
        let started = Instant::now();
        let argv = vec![
            OsString::from("cmd"),
            OsString::from("/C"),
            OsString::from("ping -n 60 127.0.0.1 > nul"),
        ];
        let code = exec(&dir, &receipt, 2.0, &argv).unwrap();
        TEST_TASKKILL_MISSING.with(|flag| flag.set(false));
        assert_eq!(code, 124);
        assert!(started.elapsed() < Duration::from_secs(8));
        assert!(
            receipt.is_file(),
            "the timed-out receipt must still publish"
        );
        let _ = fs::remove_dir_all(&dir);
    }
}
