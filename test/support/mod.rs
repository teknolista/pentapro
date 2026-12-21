//! Shared test helpers for interactive PTY and executable-fixture controls.
//!
//! The engine's prompts require a stdin TTY; Cargo's normal `Command` pipes
//! are not terminals. `script(1)` allocates a pty and forwards piped input so
//! the same binary can exercise the prompt flows. Executable fixtures are
//! created through a child process so a concurrent fork in another test thread
//! cannot inherit an open write descriptor and cause Linux ETXTBSY.

#![allow(dead_code)]

use std::{
    ffi::OsString,
    fs,
    io::{BufReader, Read, Write},
    path::{Path, PathBuf},
    process::{Command, Output, Stdio},
    sync::mpsc,
    thread,
    time::{Duration, Instant},
};

/// Create an executable fixture without holding a write descriptor in this
/// multithreaded test process (see LL-065).
pub fn write_executable(path: &Path, body: &str) {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).unwrap();
    }
    let mut child = Command::new("sh")
        .args(["-c", "umask 022 && cat > \"$1\" && chmod 755 \"$1\"", "sh"])
        .arg(path)
        .stdin(Stdio::piped())
        .spawn()
        .unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(body.as_bytes())
        .unwrap();
    assert!(
        child.wait().unwrap().success(),
        "failed to create executable {}",
        path.display()
    );
}

/// Copy an executable fixture through a child process to avoid inheriting a
/// write descriptor across concurrent test spawns (see LL-065).
pub fn copy_executable(from: &Path, to: &Path) {
    if let Some(parent) = to.parent() {
        fs::create_dir_all(parent).unwrap();
    }
    let status = Command::new("cp").arg(from).arg(to).status().unwrap();
    assert!(
        status.success(),
        "failed to copy executable to {}",
        to.display()
    );
    let permissions = fs::metadata(from).unwrap().permissions();
    fs::set_permissions(to, permissions).unwrap();
}

pub fn script_available() -> bool {
    Command::new("script")
        .arg("--version")
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .is_ok_and(|status| status.success())
}

pub fn normalize_pty(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes).replace("\r\n", "\n")
}

fn quote(value: &str) -> String {
    format!("'{}'", value.replace('\'', "'\\''"))
}

pub struct Pty {
    program: PathBuf,
    args: Vec<String>,
    cwd: Option<PathBuf>,
    envs: Vec<(String, OsString)>,
    removals: Vec<String>,
    input: Vec<u8>,
    delay: Option<Duration>,
    chunks: Option<Vec<(Duration, Vec<u8>)>>,
    prompts: Vec<(String, Vec<u8>)>,
}

impl Pty {
    pub fn new(program: impl Into<PathBuf>) -> Self {
        Self {
            program: program.into(),
            args: Vec::new(),
            cwd: None,
            envs: Vec::new(),
            removals: Vec::new(),
            input: Vec::new(),
            delay: None,
            chunks: None,
            prompts: Vec::new(),
        }
    }

    pub fn arg(mut self, value: impl Into<String>) -> Self {
        self.args.push(value.into());
        self
    }

    pub fn args<I, S>(mut self, values: I) -> Self
    where
        I: IntoIterator<Item = S>,
        S: AsRef<str>,
    {
        self.args
            .extend(values.into_iter().map(|value| value.as_ref().to_owned()));
        self
    }

    pub fn current_dir(mut self, value: impl Into<PathBuf>) -> Self {
        self.cwd = Some(value.into());
        self
    }

    pub fn env(mut self, key: impl Into<String>, value: impl Into<OsString>) -> Self {
        self.envs.push((key.into(), value.into()));
        self
    }

    pub fn env_remove(mut self, key: impl Into<String>) -> Self {
        self.removals.push(key.into());
        self
    }

    pub fn input(mut self, value: impl Into<Vec<u8>>) -> Self {
        self.input = value.into();
        self
    }

    /// Send the input after the pty has had time to start and install prompt
    /// handlers (used for Ctrl-C/SIGINT cases).
    pub fn delayed_input(mut self, delay: Duration, value: impl Into<Vec<u8>>) -> Self {
        self.delay = Some(delay);
        self.input = value.into();
        self
    }

    /// Send several input chunks with a delay before each (for prompt steps
    /// and Ctrl-C cancel after reaching a later prompt).
    pub fn timed_input(mut self, chunks: Vec<(Duration, Vec<u8>)>) -> Self {
        self.chunks = Some(chunks);
        self
    }

    /// Wait for an output marker before writing the response. Keeps
    /// interactive tests synchronized with prompt readiness instead of relying
    /// on wall-clock delays under load.
    pub fn expect_input(mut self, marker: impl Into<String>, response: impl Into<Vec<u8>>) -> Self {
        self.prompts.push((marker.into(), response.into()));
        self
    }

    pub fn run(self) -> Output {
        let mut command_text = quote(&self.program.to_string_lossy());
        for argument in &self.args {
            command_text.push(' ');
            command_text.push_str(&quote(argument));
        }

        let mut command = Command::new("script");
        command
            .arg("-qec")
            .arg(command_text)
            .arg("/dev/null")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        if let Some(cwd) = &self.cwd {
            command.current_dir(cwd);
        }
        for (key, value) in &self.envs {
            command.env(key, value);
        }
        for key in &self.removals {
            command.env_remove(key);
        }

        let mut child = command.spawn().expect("script");
        if let Some(chunks) = self.chunks {
            let mut stdin = child.stdin.take().expect("pty stdin");
            for (delay, bytes) in chunks {
                thread::sleep(delay);
                if stdin.write_all(&bytes).is_err() {
                    break;
                }
                let _ = stdin.flush();
            }
            drop(stdin);
        } else if !self.prompts.is_empty() {
            let mut stdin = child.stdin.take().expect("pty stdin");
            let stdout = child.stdout.take().expect("pty stdout");
            let stderr = child.stderr.take().expect("pty stderr");
            let (sender, receiver) = mpsc::channel::<Vec<u8>>();
            let reader = thread::spawn(move || {
                let mut reader = BufReader::new(stdout);
                let mut buffer = [0u8; 4096];
                loop {
                    match reader.read(&mut buffer) {
                        Ok(0) | Err(_) => break,
                        Ok(count) => {
                            if sender.send(buffer[..count].to_vec()).is_err() {
                                break;
                            }
                        }
                    }
                }
            });
            let stderr_reader = thread::spawn(move || {
                let mut stderr = stderr;
                let mut bytes = Vec::new();
                let _ = stderr.read_to_end(&mut bytes);
                bytes
            });
            let mut output = Vec::new();
            for (marker, response) in &self.prompts {
                let deadline = Instant::now() + Duration::from_secs(20);
                loop {
                    if String::from_utf8_lossy(&output).contains(marker.as_str()) {
                        break;
                    }
                    let remaining = deadline.saturating_duration_since(Instant::now());
                    if remaining.is_zero() {
                        panic!(
                            "timed out waiting for pty marker {marker:?}; output: {}",
                            String::from_utf8_lossy(&output)
                        );
                    }
                    match receiver.recv_timeout(remaining) {
                        Ok(chunk) => output.extend_from_slice(&chunk),
                        Err(mpsc::RecvTimeoutError::Timeout) => continue,
                        Err(mpsc::RecvTimeoutError::Disconnected) => {
                            panic!(
                                "pty closed before marker {marker:?}; output: {}",
                                String::from_utf8_lossy(&output)
                            )
                        }
                    }
                }
                stdin.write_all(response).expect("write pty response");
                let _ = stdin.flush();
            }
            drop(stdin);
            while let Ok(chunk) = receiver.recv() {
                output.extend_from_slice(&chunk);
            }
            let status = child.wait().expect("wait for pty child");
            let _ = reader.join();
            let stderr = stderr_reader.join().unwrap_or_default();
            return Output {
                status,
                stdout: output,
                stderr,
            };
        } else {
            if let Some(delay) = self.delay {
                thread::sleep(delay);
            }
            let mut stdin = child.stdin.take().expect("pty stdin");
            stdin.write_all(&self.input).expect("write pty input");
        }
        child.wait_with_output().expect("pty output")
    }
}

pub fn path_text(path: &Path) -> &str {
    path.to_str().expect("utf-8 path")
}
