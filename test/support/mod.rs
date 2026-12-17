//! Shared PTY helper for the targeted interactive tests.
//!
//! The engine's prompts require a stdin TTY; Cargo's normal `Command` pipes
//! are not terminals. `script(1)` allocates a pty and forwards piped input so
//! the same binary can exercise the prompt flows. The helper is Linux/Unix
//! oriented, matching the exercised runtime (I5-D-07); tests skip when the
//! `script` utility is unavailable.

#![allow(dead_code)]

use std::{
    ffi::OsString,
    io::Write,
    path::{Path, PathBuf},
    process::{Command, Output, Stdio},
    thread,
    time::Duration,
};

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
