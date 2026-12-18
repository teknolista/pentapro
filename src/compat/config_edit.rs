//! I19 `config edit` editor seam: command splitting, environment selection,
//! argv-only launch/terminal handoff, failure reporting, signal naming and
//! post-edit read/parse classification.

use crate::compat::{env::Platform, interactive, ordered_json::Json};
use std::{
    env,
    ffi::OsString,
    fs, io,
    path::Path,
    process::{Command, ExitStatus, Stdio},
};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EditorOutcome {
    Exited {
        code: i32,
    },
    #[cfg_attr(not(unix), allow(dead_code))]
    Signaled {
        name: String,
    },
    Failed {
        detail: String,
        missing_program: bool,
    },
}

#[derive(Debug, Clone, PartialEq)]
pub enum ConfigReadOutcome {
    Parsed(Json),
    Missing,
    NonRegular,
    ReadError(String),
    InvalidJson(String),
}

fn is_ecmascript_whitespace(ch: char) -> bool {
    matches!(
        ch,
        '\u{0009}'..='\u{000D}'
            | '\u{0020}'
            | '\u{00A0}'
            | '\u{1680}'
            | '\u{2000}'..='\u{200A}'
            | '\u{2028}'
            | '\u{2029}'
            | '\u{202F}'
            | '\u{205F}'
            | '\u{3000}'
            | '\u{FEFF}'
    )
}

/// Pinned `splitEditorCommand`: quote/backslash grammar without a shell.
pub fn split_editor_command(value: &str, platform: Platform) -> Option<Vec<String>> {
    let posix = platform != Platform::Windows;
    let chars: Vec<char> = value.chars().collect();
    let mut words = Vec::new();
    let mut word = String::new();
    let mut in_word = false;
    let mut quote: Option<char> = None;
    let mut index = 0;

    while index < chars.len() {
        let ch = chars[index];
        if quote == Some('\'') {
            if ch == '\'' {
                quote = None;
            } else {
                word.push(ch);
            }
            index += 1;
            continue;
        }
        if posix && ch == '\\' && index + 1 < chars.len() {
            let next = chars[index + 1];
            if quote == Some('"') && next != '"' && next != '\\' {
                word.push(ch);
            } else {
                word.push(next);
                index += 1;
            }
            in_word = true;
            index += 1;
            continue;
        }
        if quote == Some('"') {
            if ch == '"' {
                quote = None;
            } else {
                word.push(ch);
            }
            index += 1;
            continue;
        }
        if ch == '"' || (posix && ch == '\'') {
            quote = Some(ch);
            in_word = true;
            index += 1;
            continue;
        }
        if is_ecmascript_whitespace(ch) {
            if in_word {
                words.push(std::mem::take(&mut word));
            }
            word.clear();
            in_word = false;
            index += 1;
            continue;
        }
        word.push(ch);
        in_word = true;
        index += 1;
    }

    if quote.is_some() {
        return None;
    }
    if in_word {
        words.push(word);
    }
    Some(words)
}

/// Node-compatible `path.isAbsolute` for the modeled platform.
pub fn is_absolute_path(value: &str, platform: Platform) -> bool {
    if platform != Platform::Windows {
        return value.starts_with('/');
    }
    let mut chars = value.chars();
    let Some(first) = chars.next() else {
        return false;
    };
    if first == '/' || first == '\\' {
        return true;
    }
    if !first.is_ascii_alphabetic() {
        return false;
    }
    if chars.next() != Some(':') {
        return false;
    }
    matches!(chars.next(), Some('/') | Some('\\'))
}

/// Node `existsSync` shape: metadata follows symlinks; any error is absent.
pub fn path_exists(path: &Path) -> bool {
    fs::metadata(path).is_ok()
}

pub fn editor_exists(value: &str) -> bool {
    path_exists(Path::new(value))
}

/// Absolute existing path runs as one program; otherwise split without a shell.
pub fn editor_words(value: &str, platform: Platform) -> Result<Vec<String>, &'static str> {
    if is_absolute_path(value, platform) && editor_exists(value) {
        return Ok(vec![value.to_owned()]);
    }
    let Some(words) = split_editor_command(value, platform) else {
        return Err("the value has an unterminated quote");
    };
    if words.is_empty() {
        return Err("the value is blank");
    }
    Ok(words)
}

fn decode_env_value(value: Option<OsString>) -> Option<String> {
    value.map(|value| value.to_string_lossy().into_owned())
}

pub fn choose_editor(editor: Option<String>, visual: Option<String>) -> Option<String> {
    editor
        .filter(|value| !value.is_empty())
        .or_else(|| visual.filter(|value| !value.is_empty()))
}

pub fn select_editor_from(editor: Option<OsString>, visual: Option<OsString>) -> Option<String> {
    choose_editor(decode_env_value(editor), decode_env_value(visual))
}

pub fn selected_editor() -> Option<String> {
    select_editor_from(env::var_os("EDITOR"), env::var_os("VISUAL"))
}

#[cfg(unix)]
fn unix_signal_name(signal: i32) -> Option<&'static str> {
    let table: &[(i32, &'static str)] = &[
        (libc::SIGHUP, "SIGHUP"),
        (libc::SIGINT, "SIGINT"),
        (libc::SIGQUIT, "SIGQUIT"),
        (libc::SIGILL, "SIGILL"),
        (libc::SIGTRAP, "SIGTRAP"),
        (libc::SIGABRT, "SIGABRT"),
        (libc::SIGBUS, "SIGBUS"),
        (libc::SIGFPE, "SIGFPE"),
        (libc::SIGKILL, "SIGKILL"),
        (libc::SIGUSR1, "SIGUSR1"),
        (libc::SIGSEGV, "SIGSEGV"),
        (libc::SIGUSR2, "SIGUSR2"),
        (libc::SIGPIPE, "SIGPIPE"),
        (libc::SIGALRM, "SIGALRM"),
        (libc::SIGTERM, "SIGTERM"),
        (libc::SIGCHLD, "SIGCHLD"),
        (libc::SIGCONT, "SIGCONT"),
        (libc::SIGSTOP, "SIGSTOP"),
        (libc::SIGTSTP, "SIGTSTP"),
        (libc::SIGTTIN, "SIGTTIN"),
        (libc::SIGTTOU, "SIGTTOU"),
        (libc::SIGURG, "SIGURG"),
        (libc::SIGXCPU, "SIGXCPU"),
        (libc::SIGXFSZ, "SIGXFSZ"),
        (libc::SIGVTALRM, "SIGVTALRM"),
        (libc::SIGPROF, "SIGPROF"),
        (libc::SIGWINCH, "SIGWINCH"),
        (libc::SIGIO, "SIGIO"),
        (libc::SIGSYS, "SIGSYS"),
    ];
    for &(number, name) in table {
        if number == signal {
            return Some(name);
        }
    }
    #[cfg(any(target_os = "linux", target_os = "android"))]
    {
        let linux_only: &[(i32, &'static str)] =
            &[(libc::SIGSTKFLT, "SIGSTKFLT"), (libc::SIGPWR, "SIGPWR")];
        for &(number, name) in linux_only {
            if number == signal {
                return Some(name);
            }
        }
    }
    #[cfg(target_os = "macos")]
    {
        if signal == libc::SIGEMT {
            return Some("SIGEMT");
        }
    }
    None
}

#[cfg_attr(not(unix), allow(dead_code))]
pub fn signal_name(signal: i32) -> String {
    #[cfg(unix)]
    if let Some(name) = unix_signal_name(signal) {
        return name.to_owned();
    }
    format!("signal {signal}")
}

fn editor_status_outcome(status: ExitStatus) -> EditorOutcome {
    #[cfg(unix)]
    {
        use std::os::unix::process::ExitStatusExt;
        if let Some(signal) = status.signal() {
            return EditorOutcome::Signaled {
                name: signal_name(signal),
            };
        }
    }
    let code = match status.code() {
        Some(code) => code,
        None if status.success() => 0,
        None => 1,
    };
    EditorOutcome::Exited { code }
}

/// Run the editor synchronously with inherited stdio/env/cwd and no shell.
pub fn run_editor(editor: &str, file_path: &Path, platform: Platform) -> EditorOutcome {
    let words = match editor_words(editor, platform) {
        Ok(words) => words,
        Err(message) => {
            return EditorOutcome::Failed {
                detail: message.to_owned(),
                missing_program: false,
            };
        }
    };
    let program = &words[0];
    let args = &words[1..];
    let mut command = Command::new(program);
    command
        .args(args)
        .arg(file_path)
        .stdin(Stdio::inherit())
        .stdout(Stdio::inherit())
        .stderr(Stdio::inherit());
    #[cfg(unix)]
    let handoff = interactive::HandoffGuard::install();
    #[cfg(not(unix))]
    let _handoff = interactive::HandoffGuard::install();
    let mut child = match command.spawn() {
        Ok(child) => child,
        Err(error) => {
            let missing_program = !program.is_empty() && error.kind() == io::ErrorKind::NotFound;
            return EditorOutcome::Failed {
                detail: error.to_string(),
                missing_program,
            };
        }
    };
    let status = child.wait();
    #[cfg(unix)]
    drop(handoff);
    match status {
        Ok(status) => editor_status_outcome(status),
        Err(error) => EditorOutcome::Failed {
            detail: error.to_string(),
            missing_program: false,
        },
    }
}

pub fn report_editor_failure(editor: &str, outcome: &EditorOutcome) {
    match outcome {
        EditorOutcome::Failed {
            detail,
            missing_program,
        } => {
            eprintln!("Error: Could not start editor \"{editor}\": {detail}");
            if *missing_program {
                eprintln!(
                    "Set EDITOR or VISUAL to an installed editor command, for example: export EDITOR=\"code --wait\""
                );
            }
        }
        EditorOutcome::Signaled { name } => {
            eprintln!("Error: Editor \"{editor}\" was terminated by {name}");
        }
        EditorOutcome::Exited { code } => {
            if *code != 0 {
                eprintln!("Error: Editor \"{editor}\" exited with code {code}");
            }
        }
    }
}

/// Post-edit read-only classification; non-regular paths are never opened.
pub fn read_edited_config(path: &Path) -> ConfigReadOutcome {
    let metadata = match fs::metadata(path) {
        Ok(metadata) => metadata,
        Err(error) if error.kind() == io::ErrorKind::NotFound => {
            if let Some(parent) = path.parent()
                && let Ok(metadata) = fs::metadata(parent)
                && !metadata.is_dir()
            {
                return ConfigReadOutcome::ReadError("parent path is not a directory".to_owned());
            }
            return ConfigReadOutcome::Missing;
        }
        Err(error) => return ConfigReadOutcome::ReadError(error.to_string()),
    };
    if !metadata.is_file() {
        return ConfigReadOutcome::NonRegular;
    }
    let bytes = match fs::read(path) {
        Ok(bytes) => bytes,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return ConfigReadOutcome::Missing,
        Err(error) => return ConfigReadOutcome::ReadError(error.to_string()),
    };
    let source = match String::from_utf8(bytes) {
        Ok(source) => source,
        Err(error) => return ConfigReadOutcome::InvalidJson(error.to_string()),
    };
    match Json::parse(&source) {
        Ok(value) => ConfigReadOutcome::Parsed(value),
        Err(detail) => ConfigReadOutcome::InvalidJson(detail),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{
        path::PathBuf,
        sync::atomic::{AtomicUsize, Ordering},
    };

    static NEXT: AtomicUsize = AtomicUsize::new(0);

    struct TempDir(PathBuf);

    impl TempDir {
        fn new() -> Self {
            let path = env::temp_dir().join(format!(
                "pentapro-i19-config-edit-{}-{}",
                std::process::id(),
                NEXT.fetch_add(1, Ordering::Relaxed)
            ));
            fs::create_dir_all(&path).expect("temp dir");
            Self(path)
        }

        fn path(&self) -> &Path {
            &self.0
        }
    }

    impl Drop for TempDir {
        fn drop(&mut self) {
            fs::remove_dir_all(&self.0).ok();
        }
    }

    fn words(values: &[&str]) -> Vec<String> {
        values.iter().map(|value| (*value).to_owned()).collect()
    }

    #[test]
    fn posix_split_matches_the_pinned_examples() {
        assert_eq!(
            split_editor_command("code --wait", Platform::Linux),
            Some(words(&["code", "--wait"]))
        );
        assert_eq!(
            split_editor_command("  emacsclient   -t  ", Platform::Linux),
            Some(words(&["emacsclient", "-t"]))
        );
        assert_eq!(
            split_editor_command(
                r#""/Applications/Visual Studio Code.app/Contents/Resources/app/bin/code" --wait"#,
                Platform::MacOs
            ),
            Some(words(&[
                "/Applications/Visual Studio Code.app/Contents/Resources/app/bin/code",
                "--wait"
            ]))
        );
        assert_eq!(
            split_editor_command("'/opt/Sublime Text/subl' -w", Platform::Linux),
            Some(words(&["/opt/Sublime Text/subl", "-w"]))
        );
        assert_eq!(
            split_editor_command(r"/opt/Sublime\ Text/subl -w", Platform::Linux),
            Some(words(&["/opt/Sublime Text/subl", "-w"]))
        );
        assert_eq!(
            split_editor_command(r#""a \" b" "c\\d""#, Platform::Linux),
            Some(words(&["a \" b", "c\\d"]))
        );
        assert_eq!(
            split_editor_command(r#""\x""#, Platform::Linux),
            Some(words(&["\\x"]))
        );
        assert_eq!(
            split_editor_command(r#""foo""bar""#, Platform::Linux),
            Some(words(&["foobar"]))
        );
        assert_eq!(
            split_editor_command("ed \"\"", Platform::Linux),
            Some(words(&["ed", ""]))
        );
        assert_eq!(
            split_editor_command("vim; rm -rf ~ $(id) `id` | cat", Platform::Linux),
            Some(words(&[
                "vim;", "rm", "-rf", "~", "$(id)", "`id`", "|", "cat"
            ]))
        );
        assert_eq!(split_editor_command("   ", Platform::Linux), Some(vec![]));
        assert_eq!(split_editor_command("\"code --wait", Platform::Linux), None);
        assert_eq!(split_editor_command("'code", Platform::Linux), None);
        assert_eq!(
            split_editor_command("\"\"", Platform::Linux),
            Some(vec![String::new()])
        );
        assert_eq!(
            split_editor_command("dir\\", Platform::Linux),
            Some(words(&["dir\\"]))
        );
    }

    #[test]
    fn windows_split_matches_the_pinned_examples() {
        assert_eq!(
            split_editor_command(
                r#""C:\Program Files\Microsoft VS Code\bin\code.cmd" --wait"#,
                Platform::Windows
            ),
            Some(words(&[
                r"C:\Program Files\Microsoft VS Code\bin\code.cmd",
                "--wait"
            ]))
        );
        assert_eq!(
            split_editor_command(r"C:\Users\O'Brien\npp.exe -multiInst", Platform::Windows),
            Some(words(&[r"C:\Users\O'Brien\npp.exe", "-multiInst"]))
        );
        assert_eq!(
            split_editor_command(r#""C:\a b\code.exe" -w"#, Platform::Windows),
            Some(words(&[r"C:\a b\code.exe", "-w"]))
        );
        assert_eq!(
            split_editor_command(r"'C:\a b\code.exe' -w", Platform::Windows),
            Some(words(&["'C:\\a", "b\\code.exe'", "-w"]))
        );
        assert_eq!(
            split_editor_command("'code", Platform::Windows),
            Some(words(&["'code"]))
        );
        assert_eq!(
            split_editor_command(r"C:\a\\b -w", Platform::Windows),
            Some(words(&[r"C:\a\\b", "-w"]))
        );
        assert_eq!(split_editor_command("   ", Platform::Windows), Some(vec![]));
        assert_eq!(
            split_editor_command("\"code --wait", Platform::Windows),
            None
        );
    }

    #[test]
    fn split_uses_ecmascript_whitespace_not_unicode_white_space() {
        for whitespace in [
            '\u{0009}', '\u{000B}', '\u{000C}', '\u{000D}', '\u{0020}', '\u{00A0}', '\u{1680}',
            '\u{2000}', '\u{200A}', '\u{2028}', '\u{2029}', '\u{202F}', '\u{205F}', '\u{3000}',
            '\u{FEFF}',
        ] {
            let value = format!("a{whitespace}b");
            assert_eq!(
                split_editor_command(&value, Platform::Linux),
                Some(words(&["a", "b"])),
                "U+{:04X}",
                whitespace as u32
            );
        }
        assert_eq!(
            split_editor_command("a\u{0085}b", Platform::Linux),
            Some(words(&["a\u{0085}b"]))
        );
    }

    #[test]
    fn node_absolute_path_table_matches_platform_semantics() {
        for path in ["/", "/config edit", "//server/share", "/foo/bar"] {
            assert!(is_absolute_path(path, Platform::Linux), "{path}");
            assert!(is_absolute_path(path, Platform::MacOs), "{path}");
        }
        for path in [
            "",
            "relative",
            "./foo",
            "C:/foo",
            "C:foo",
            "\\\\server\\share",
        ] {
            assert!(!is_absolute_path(path, Platform::Linux), "{path}");
            assert!(!is_absolute_path(path, Platform::MacOs), "{path}");
        }
        for path in [
            "/foo",
            "\\foo",
            "//server/share",
            "\\\\server\\share",
            "C:/foo",
            "C:\\foo",
            "c:/",
            "Z:\\",
        ] {
            assert!(is_absolute_path(path, Platform::Windows), "{path}");
        }
        for path in ["", "C:", "C:foo", "c:relative", "foo/bar", "./foo"] {
            assert!(!is_absolute_path(path, Platform::Windows), "{path}");
        }
    }

    #[test]
    fn absolute_existing_path_is_one_program_without_splitting() {
        let temp = TempDir::new();
        let editor = temp.path().join("fake editor with spaces");
        fs::write(&editor, "#!/bin/sh\n").expect("write editor");
        let raw = editor.to_string_lossy().into_owned();
        assert!(is_absolute_path(&raw, Platform::host()));
        assert!(editor_exists(&raw));
        assert_eq!(editor_words(&raw, Platform::host()), Ok(vec![raw.clone()]));

        let missing = temp.path().join("missing editor with spaces");
        let raw_missing = missing.to_string_lossy().into_owned();
        assert!(!editor_exists(&raw_missing));
        assert_eq!(
            editor_words(&raw_missing, Platform::host()),
            Ok(raw_missing.split_whitespace().map(str::to_owned).collect())
        );
    }

    #[test]
    fn editor_exists_follows_metadata_and_handles_broken_symlinks() {
        let temp = TempDir::new();
        let file = temp.path().join("editor");
        fs::write(&file, "#!/bin/sh\n").expect("write editor");
        assert!(editor_exists(&file.to_string_lossy()));
        assert!(editor_exists(&temp.path().to_string_lossy()));
        assert!(!editor_exists(
            &temp.path().join("missing").to_string_lossy()
        ));

        #[cfg(unix)]
        {
            use std::os::unix::fs::symlink;
            let good = temp.path().join("good-link");
            symlink(&file, &good).expect("good symlink");
            assert!(editor_exists(&good.to_string_lossy()));
            let broken = temp.path().join("broken-link");
            symlink(temp.path().join("target-missing"), &broken).expect("broken symlink");
            assert!(!editor_exists(&broken.to_string_lossy()));
        }
    }

    #[test]
    fn editor_selection_prefers_non_empty_editor_then_visual() {
        assert_eq!(
            choose_editor(Some("vim".to_owned()), Some("nano".to_owned())),
            Some("vim".to_owned())
        );
        assert_eq!(
            choose_editor(Some(String::new()), Some("nano".to_owned())),
            Some("nano".to_owned())
        );
        assert_eq!(
            choose_editor(Some("   ".to_owned()), Some("nano".to_owned())),
            Some("   ".to_owned())
        );
        assert_eq!(
            choose_editor(None, Some("nano".to_owned())),
            Some("nano".to_owned())
        );
        assert_eq!(
            choose_editor(Some(String::new()), Some(String::new())),
            None
        );
        assert_eq!(choose_editor(None, None), None);
        assert_eq!(
            select_editor_from(Some(OsString::from("")), Some(OsString::from("vi"))),
            Some("vi".to_owned())
        );
    }

    #[cfg(unix)]
    #[test]
    fn non_utf8_environment_values_decode_lossily_for_selection_and_splitting() {
        use std::os::unix::ffi::OsStringExt;

        let lossy_editor = OsString::from_vec(vec![b'v', b'i', 0xFF, b'm']);
        let selected = select_editor_from(Some(lossy_editor.clone()), Some(OsString::from("nano")))
            .expect("selected editor");
        assert_eq!(selected, "vi\u{FFFD}m");

        let fallback = select_editor_from(Some(OsString::from("")), Some(lossy_editor))
            .expect("visual fallback");
        assert_eq!(fallback, "vi\u{FFFD}m");

        assert_eq!(
            split_editor_command(&selected, Platform::Linux),
            Some(vec!["vi\u{FFFD}m".to_owned()])
        );
    }

    #[cfg(unix)]
    #[test]
    fn signal_names_map_to_node_names_with_engine_fallback() {
        assert_eq!(signal_name(libc::SIGTERM), "SIGTERM");
        assert_eq!(signal_name(libc::SIGKILL), "SIGKILL");
        assert_eq!(signal_name(libc::SIGINT), "SIGINT");
        assert_eq!(signal_name(libc::SIGHUP), "SIGHUP");
        assert_eq!(signal_name(libc::SIGUSR1), "SIGUSR1");
        assert_eq!(signal_name(libc::SIGUSR2), "SIGUSR2");
        assert_eq!(signal_name(libc::SIGABRT), "SIGABRT");
        assert_eq!(signal_name(9999), "signal 9999");
    }

    #[cfg(not(unix))]
    #[test]
    fn signal_names_fall_back_when_unlisted() {
        assert_eq!(signal_name(15), "signal 15");
    }

    #[test]
    fn post_edit_read_classifies_files_without_opening_non_regular_paths() {
        let temp = TempDir::new();

        assert_eq!(
            read_edited_config(&temp.path().join("missing.json")),
            ConfigReadOutcome::Missing
        );

        let directory = temp.path().join("directory-config");
        fs::create_dir(&directory).expect("directory");
        assert_eq!(
            read_edited_config(&directory),
            ConfigReadOutcome::NonRegular
        );

        let valid = temp.path().join("valid.json");
        fs::write(&valid, "{\"b\":1,\"a\":true}\n").expect("valid config");
        match read_edited_config(&valid) {
            ConfigReadOutcome::Parsed(value) => {
                assert_eq!(value.to_compact(), r#"{"b":1,"a":true}"#)
            }
            other => panic!("unexpected {other:?}"),
        }

        let invalid = temp.path().join("invalid.json");
        fs::write(&invalid, "{ not json").expect("invalid config");
        match read_edited_config(&invalid) {
            ConfigReadOutcome::InvalidJson(detail) => assert!(!detail.is_empty()),
            other => panic!("unexpected {other:?}"),
        }

        let duplicate = temp.path().join("duplicate.json");
        fs::write(&duplicate, r#"{"profile":"core","profile":"custom"}"#)
            .expect("duplicate config");
        match read_edited_config(&duplicate) {
            ConfigReadOutcome::InvalidJson(detail) => assert!(!detail.is_empty()),
            other => panic!("unexpected {other:?}"),
        }

        let invalid_utf8 = temp.path().join("invalid-utf8.json");
        fs::write(&invalid_utf8, [b'{', 0xFF, b'}']).expect("invalid utf8 config");
        match read_edited_config(&invalid_utf8) {
            ConfigReadOutcome::InvalidJson(detail) => assert!(!detail.is_empty()),
            other => panic!("unexpected {other:?}"),
        }

        let parent_file = temp.path().join("parent-file");
        fs::write(&parent_file, b"x").expect("parent file");
        match read_edited_config(&parent_file.join("config.json")) {
            ConfigReadOutcome::ReadError(detail) => assert!(!detail.is_empty()),
            other => panic!("unexpected {other:?}"),
        }

        #[cfg(unix)]
        {
            use std::ffi::CString;
            use std::os::unix::ffi::OsStrExt;

            let fifo = temp.path().join("config-fifo");
            let raw = CString::new(fifo.as_os_str().as_bytes()).expect("fifo path");
            assert_eq!(unsafe { libc::mkfifo(raw.as_ptr(), 0o600) }, 0);
            assert_eq!(read_edited_config(&fifo), ConfigReadOutcome::NonRegular);

            let broken = temp.path().join("broken-config");
            std::os::unix::fs::symlink(temp.path().join("absent-target"), &broken)
                .expect("broken symlink");
            assert_eq!(read_edited_config(&broken), ConfigReadOutcome::Missing);
        }
    }
}
