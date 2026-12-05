//! Minimal line-oriented prompts for the I5 store/workset surfaces.
//!
//! The pinned commands use `@inquirer`; this engine keeps the same prompt
//! content, defaults, validation and decline/Ctrl-C exits with a plain
//! line reader (I5-D-05 keeps rendering content-equivalent, not byte-equal).
//! Only stdin TTY presence is checked; stdout may be redirected.

use std::{
    io::{self, IsTerminal, Write},
    sync::{
        atomic::{AtomicBool, Ordering},
        mpsc,
    },
    thread,
    time::Duration,
};

const POLL: Duration = Duration::from_millis(25);

static INTERRUPTED: AtomicBool = AtomicBool::new(false);

#[cfg(unix)]
mod platform {
    pub const SIGINT: i32 = 2;
    pub const SIGTERM: i32 = 15;

    unsafe extern "C" {
        pub fn signal(signum: i32, handler: usize) -> usize;
    }
}

#[cfg(unix)]
extern "C" fn mark_interrupt(_signal: i32) {
    INTERRUPTED.store(true, Ordering::SeqCst);
}

#[cfg(unix)]
extern "C" fn ignore_signal(_signal: i32) {}

/// The pinned predicate: `!json && stdin.isTTY && OPEN_SPEC_INTERACTIVE != "0"`
/// and no `CI` key (presence alone disables prompts, even empty/false).
pub fn is_interactive(json: bool) -> bool {
    !json
        && io::stdin().is_terminal()
        && !std::env::var_os("CI").is_some()
        && !std::env::var_os("OPEN_SPEC_INTERACTIVE")
            .is_some_and(|value| value == std::ffi::OsStr::new("0"))
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PromptError {
    Cancelled,
    Closed,
}

impl PromptError {
    fn is_cancelled(self) -> bool {
        matches!(self, Self::Cancelled | Self::Closed)
    }
}

/// Installs a SIGINT flag for a prompt flow; the caller decides whether the
/// interruption is a decline or a `Cancelled.`/130 exit.
#[cfg(unix)]
fn handler_pointer(handler: extern "C" fn(i32)) -> usize {
    handler as *const () as usize
}

#[cfg(unix)]
pub struct InterruptGuard {
    previous: usize,
}

#[cfg(unix)]
impl InterruptGuard {
    pub fn install() -> Self {
        INTERRUPTED.store(false, Ordering::SeqCst);
        let previous =
            unsafe { platform::signal(platform::SIGINT, handler_pointer(mark_interrupt)) };
        Self { previous }
    }
}

#[cfg(unix)]
impl Drop for InterruptGuard {
    fn drop(&mut self) {
        unsafe {
            platform::signal(platform::SIGINT, self.previous);
        }
    }
}

#[cfg(not(unix))]
pub struct InterruptGuard;

#[cfg(not(unix))]
impl InterruptGuard {
    pub fn install() -> Self {
        Self
    }
}

/// Ignores SIGINT/SIGTERM in the parent during a terminal handoff. The
/// dispositions are caught handlers, not `SIG_IGN`, so `exec` resets them in
/// the child and Ctrl-C still reaches the launched tool.
#[cfg(unix)]
pub struct HandoffGuard {
    previous_int: usize,
    previous_term: usize,
}

#[cfg(unix)]
impl HandoffGuard {
    pub fn install() -> Self {
        let previous_int =
            unsafe { platform::signal(platform::SIGINT, handler_pointer(ignore_signal)) };
        let previous_term =
            unsafe { platform::signal(platform::SIGTERM, handler_pointer(ignore_signal)) };
        Self {
            previous_int,
            previous_term,
        }
    }
}

#[cfg(unix)]
impl Drop for HandoffGuard {
    fn drop(&mut self) {
        unsafe {
            platform::signal(platform::SIGINT, self.previous_int);
            platform::signal(platform::SIGTERM, self.previous_term);
        }
    }
}

#[cfg(not(unix))]
pub struct HandoffGuard;

#[cfg(not(unix))]
impl HandoffGuard {
    pub fn install() -> Self {
        Self
    }
}

pub fn cancelled_line() {
    eprintln!("Cancelled.");
}

fn write_prompt(prompt: &str) {
    print!("{prompt}");
    let _ = io::stdout().flush();
}

/// Read one line. A blocked `read_line` thread is polled so a SIGINT flag can
/// end the prompt; on cancellation the thread is abandoned and the process
/// either exits or stops prompting.
fn read_line(prompt: &str) -> Result<String, PromptError> {
    write_prompt(prompt);
    let (sender, receiver) = mpsc::channel();
    thread::spawn(move || {
        let mut line = String::new();
        let result = match io::stdin().read_line(&mut line) {
            Ok(0) => Err(PromptError::Closed),
            Ok(_) => Ok(line),
            Err(_) => Err(PromptError::Closed),
        };
        let _ = sender.send(result);
    });

    loop {
        match receiver.recv_timeout(POLL) {
            Ok(result) => return result,
            Err(mpsc::RecvTimeoutError::Timeout) => {
                if INTERRUPTED.load(Ordering::SeqCst) {
                    return Err(PromptError::Cancelled);
                }
            }
            Err(mpsc::RecvTimeoutError::Disconnected) => return Err(PromptError::Closed),
        }
    }
}

fn strip_line_ending(line: &str) -> &str {
    line.strip_suffix("\r\n")
        .or_else(|| line.strip_suffix('\n'))
        .unwrap_or(line)
}

fn trimmed(line: &str) -> String {
    strip_line_ending(line).trim().to_owned()
}

/// A required value with caller-supplied validation; invalid answers print the
/// validation message and prompt again.
pub fn required(
    prompt: &str,
    validate: impl Fn(&str) -> Result<(), String>,
) -> Result<String, PromptError> {
    loop {
        let value = trimmed(&read_line(prompt)?);
        if value.is_empty() {
            println!("A value is required.");
            continue;
        }
        match validate(&value) {
            Ok(()) => return Ok(value),
            Err(message) => println!("{message}"),
        }
    }
}

/// A required value with an editable default: an empty answer takes the
/// default, and the prompt shows it.
pub fn with_default(prompt: &str, default: &str) -> Result<String, PromptError> {
    let value = trimmed(&read_line(&format!("{prompt} [{default}] "))?);
    if value.is_empty() {
        Ok(default.to_owned())
    } else {
        Ok(value)
    }
}

/// A required value that takes the default only when one is supplied.
pub fn path_input(prompt: &str, default: Option<&str>) -> Result<String, PromptError> {
    match default {
        Some(default) => with_default(prompt, default),
        None => required(prompt, |_| Ok(())),
    }
}

fn parse_yes_no(answer: &str, default: bool) -> Option<bool> {
    let answer = answer.trim();
    if answer.is_empty() {
        return Some(default);
    }
    let lower = answer.to_ascii_lowercase();
    if lower.starts_with('y') {
        return Some(true);
    }
    if lower.starts_with('n') {
        return Some(false);
    }
    None
}

pub fn confirm(prompt: &str, default: bool) -> Result<bool, PromptError> {
    let suffix = if default { "(Y/n)" } else { "(y/N)" };
    loop {
        let answer = strip_line_ending(&read_line(&format!("{prompt} {suffix} "))?).to_owned();
        if let Some(value) = parse_yes_no(&answer, default) {
            return Ok(value);
        }
        println!("Please answer yes or no.");
    }
}

fn parse_choice(answer: &str, len: usize, default: usize) -> Option<usize> {
    let answer = answer.trim();
    if answer.is_empty() {
        return (default < len).then_some(default);
    }
    if let Ok(number) = answer.parse::<usize>()
        && (1..=len).contains(&number)
    {
        return Some(number - 1);
    }
    None
}

/// Numbered select. The message and choices match the pinned prompt content;
/// keys/redraw are intentionally functional (I5-D-05).
pub fn select(prompt: &str, labels: &[String], default: usize) -> Result<usize, PromptError> {
    println!("{prompt}");
    for (index, label) in labels.iter().enumerate() {
        println!("  {}) {label}", index + 1);
    }
    loop {
        let answer =
            strip_line_ending(&read_line(&format!("Choice [{}]: ", default + 1))?).to_owned();
        if let Some(index) = parse_choice(&answer, labels.len(), default) {
            return Ok(index);
        }
        if let Some(index) = labels
            .iter()
            .position(|label| label.eq_ignore_ascii_case(answer.trim()))
        {
            return Ok(index);
        }
        println!("Choose 1-{}.", labels.len());
    }
}

/// Maps prompt cancellation (Ctrl-C or a closed stdin) to the pinned
/// `Cancelled.`/130 behavior.
pub fn cancellation_exit(error: PromptError) -> i32 {
    debug_assert!(error.is_cancelled());
    cancelled_line();
    130
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn yes_no_parser_matches_the_inquirer_prefix_rule() {
        assert_eq!(parse_yes_no("", true), Some(true));
        assert_eq!(parse_yes_no("", false), Some(false));
        assert_eq!(parse_yes_no("y", false), Some(true));
        assert_eq!(parse_yes_no("YES", false), Some(true));
        assert_eq!(parse_yes_no("n", true), Some(false));
        assert_eq!(parse_yes_no("no", true), Some(false));
        assert_eq!(parse_yes_no("maybe", true), None);
    }

    #[test]
    fn choice_parser_accepts_blank_numbers_and_bounds() {
        assert_eq!(parse_choice("", 2, 0), Some(0));
        assert_eq!(parse_choice("2", 2, 0), Some(1));
        assert_eq!(parse_choice("0", 2, 0), None);
        assert_eq!(parse_choice("3", 2, 0), None);
        assert_eq!(parse_choice("x", 2, 0), None);
    }

    #[test]
    fn line_ending_helper_strips_lf_and_crlf() {
        assert_eq!(strip_line_ending("value\n"), "value");
        assert_eq!(strip_line_ending("value\r\n"), "value");
        assert_eq!(strip_line_ending("value"), "value");
    }
}
