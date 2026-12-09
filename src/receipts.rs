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

fn terminate(_child: &mut Child, pid: i32) {
    #[cfg(unix)]
    {
        unsafe { libc::kill(-pid, libc::SIGKILL) };
    }
    #[cfg(not(unix))]
    {
        let _ = pid;
        let _ = _child.kill();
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

fn publish(target: &Path, value: &Value) -> Result<()> {
    let parent = target.parent().unwrap();
    let temp = parent.join(format!(
        ".receipt-{}-{}",
        std::process::id(),
        target.file_name().unwrap().to_string_lossy()
    ));
    let mut file = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .private()
        .open(&temp)
        .map_err(|e| error("io_error", format!("{}: {e}", temp.display())))?;
    file.write_all(value.pretty().as_bytes())
        .and_then(|_| file.sync_all())
        .map_err(|e| error("io_error", format!("{}: {e}", temp.display())))?;
    drop(file);
    fs::hard_link(&temp, target).map_err(|e| {
        let _ = fs::remove_file(&temp);
        error("io_error", format!("{}: {e}", target.display()))
    })?;
    let _ = fs::remove_file(&temp);
    Ok(())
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
    let _ = repo;
    let metadata = match fs::symlink_metadata(receipt) {
        Ok(metadata) => metadata,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            return Err(error("receipt_missing", "Receipt does not exist"));
        }
        Err(e) => return Err(error("io_error", format!("{}: {e}", receipt.display()))),
    };
    if !metadata.is_file()
        || metadata.file_type().is_symlink()
        || !crate::platform::single_link(&metadata)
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

fn fail(command: &str, json: bool, error: Error) -> i32 {
    if error.code == "usage_error" {
        eprintln!("{}: {}", error.code, error.message);
        return 2;
    }
    if json {
        eprintln!(
            "{}",
            json!({"schema_version": 1, "command": command, "error": {"code": error.code, "message": error.message}})
        );
    } else {
        eprintln!("{}: {}", error.code, error.message);
    }
    1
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
    let command = args.first().and_then(|value| value.to_str()).unwrap_or("");
    if !["exec", "verify"].contains(&command) {
        eprintln!("receipt: unknown command");
        return 2;
    }
    let full = format!("receipt {command}");
    let mut repo = match std::env::current_dir() {
        Ok(repo) => repo,
        Err(e) => return fail(&full, false, error("io_error", e.to_string())),
    };
    let mut receipt = None;
    let mut timeout = None;
    let mut expect_exit = None;
    let mut expect_fingerprint = None;
    let mut expect_head = None;
    let mut expect_sha = None;
    let mut json = false;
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
                let Some(value) = args.get(index) else {
                    eprintln!("receipt: --repo requires a value");
                    return 2;
                };
                repo = PathBuf::from(value);
            }
            "--receipt" => {
                index += 1;
                receipt = args.get(index).map(PathBuf::from);
            }
            "--timeout" => {
                index += 1;
                timeout = args
                    .get(index)
                    .and_then(|value| value.to_str())
                    .and_then(|value| value.parse::<f64>().ok());
            }
            "--expect-exit" => {
                index += 1;
                let Some(value) = args.get(index).and_then(|value| value.to_str()) else {
                    eprintln!("receipt: --expect-exit requires a value");
                    return 2;
                };
                match value.parse::<i64>() {
                    Ok(value) => expect_exit = Some(value),
                    Err(_) => {
                        eprintln!("receipt: invalid --expect-exit");
                        return 2;
                    }
                }
            }
            "--expect-fingerprint" => {
                index += 1;
                expect_fingerprint = args
                    .get(index)
                    .and_then(|value| value.to_str())
                    .map(str::to_owned);
            }
            "--expect-head" => {
                index += 1;
                expect_head = args
                    .get(index)
                    .and_then(|value| value.to_str())
                    .map(str::to_owned);
            }
            "--expect-sha256" => {
                index += 1;
                expect_sha = args
                    .get(index)
                    .and_then(|value| value.to_str())
                    .map(str::to_owned);
            }
            "--json" => json = true,
            other => {
                eprintln!("receipt: unexpected argument: {other}");
                return 2;
            }
        }
        index += 1;
    }
    let Some(receipt) = receipt else {
        eprintln!("receipt: --receipt required");
        return 2;
    };
    if command == "exec" {
        let Some(timeout) = timeout else {
            eprintln!("receipt: --timeout required");
            return 2;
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
            Err(error)
                if matches!(
                    error.code,
                    "usage_error"
                        | "invalid_content"
                        | "unsafe_path"
                        | "already_exists"
                        | "io_error"
                        | "project_not_found"
                ) =>
            {
                eprintln!("{}: {}", error.code, error.message);
                2
            }
            Err(error) => {
                eprintln!("{}: {}", error.code, error.message);
                1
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
