//! Read model for the global `config.json`.
//!
//! I4 only reads: the defaults and invalid-file semantics mirror upstream
//! `getGlobalConfig`. The warning is returned as data so the command layer can
//! decide when to print it (upstream warns once per process).

use crate::compat::{
    env::{self, Env, Platform},
    ordered_json::Json,
};
use serde_json::{Map, Value};
use std::{
    collections::HashSet,
    fs, io,
    io::Write,
    path::{Path, PathBuf},
    sync::{Mutex, OnceLock},
};

#[derive(Debug, Clone, PartialEq)]
pub enum RawConfigRead {
    Missing,
    Object(Json),
    Invalid { syntax_error: bool },
}

/// Read a JSON config file preserving object key order. Only syntax errors set
/// `syntax_error`; valid non-object roots and unreadable files are silent.
pub fn read_raw_config_file(path: &Path) -> RawConfigRead {
    match fs::metadata(path) {
        Err(error) if error.kind() == io::ErrorKind::NotFound => return RawConfigRead::Missing,
        Err(_) => {
            return RawConfigRead::Invalid {
                syntax_error: false,
            };
        }
        Ok(metadata) if !metadata.is_file() => {
            return RawConfigRead::Invalid {
                syntax_error: false,
            };
        }
        Ok(_) => {}
    }
    let Ok(bytes) = fs::read(path) else {
        return RawConfigRead::Invalid {
            syntax_error: false,
        };
    };
    let Ok(source) = String::from_utf8(bytes) else {
        return RawConfigRead::Invalid {
            syntax_error: false,
        };
    };
    match serde_json::from_str::<Value>(&source) {
        Err(_) => RawConfigRead::Invalid { syntax_error: true },
        Ok(value) if !value.is_object() => RawConfigRead::Invalid {
            syntax_error: false,
        },
        Ok(_) => match Json::parse(&source) {
            Ok(json) => RawConfigRead::Object(json),
            Err(_) => RawConfigRead::Invalid {
                syntax_error: false,
            },
        },
    }
}

fn warned_invalid_json_paths() -> &'static Mutex<HashSet<String>> {
    static WARNED: OnceLock<Mutex<HashSet<String>>> = OnceLock::new();
    WARNED.get_or_init(|| Mutex::new(HashSet::new()))
}

/// Claim the once-per-process syntax-error warning for a config path.
pub fn claim_invalid_json_warning(path: &Path) -> bool {
    let key = path.display().to_string();
    match warned_invalid_json_paths().lock() {
        Ok(mut warned) => warned.insert(key),
        Err(mut poisoned) => poisoned.get_mut().insert(key),
    }
}

pub fn invalid_json_warning_line(path: &Path) -> String {
    format!(
        "Warning: Invalid JSON in {}, using defaults",
        path.display()
    )
}

/// Print the pinned invalid-JSON warning at most once per path per process.
pub fn warn_invalid_json_once(path: &Path) {
    if claim_invalid_json_warning(path) {
        eprintln!("{}", invalid_json_warning_line(path));
    }
}

/// The one-line refusal every telemetry/global-config writer reports when it
/// declines to overwrite a file it could not read.
pub fn unreadable_config_message(path: &Path) -> String {
    format!(
        "Refusing to overwrite {0}: it could not be parsed, so saving would replace every setting in it. Fix it with \"openspec config edit\", or reset it with \"openspec config reset --all\".",
        path.display()
    )
}

/// Atomic owner-only (0600) temp-write + rename used by global config writers.
pub fn atomic_write_private(path: &Path, text: &str) -> io::Result<()> {
    use std::sync::atomic::{AtomicU64, Ordering};
    static NEXT: AtomicU64 = AtomicU64::new(0);
    let parent = path
        .parent()
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "path has no parent"))?;
    fs::create_dir_all(parent)?;
    let file_name = path
        .file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_else(|| "config.json".to_owned());
    let temporary: PathBuf = parent.join(format!(
        ".{file_name}.{}.{}.tmp",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ));
    let mut options = fs::OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    let result = (|| {
        let mut file = options.open(&temporary)?;
        file.write_all(text.as_bytes())?;
        file.sync_all()?;
        fs::rename(&temporary, path)?;
        Ok(())
    })();
    if result.is_err() {
        let _ = fs::remove_file(&temporary);
    }
    result
}

#[derive(Debug, Clone, PartialEq)]
pub struct GlobalConfig {
    /// `defaultStore`, when it is a non-empty JSON string.
    pub default_store: Option<String>,
    /// The raw `openers` value; validation belongs to the opener table.
    pub openers: Option<Value>,
    /// One-line warning for invalid JSON syntax, returned instead of printed.
    pub warning: Option<String>,
}

impl GlobalConfig {
    pub fn defaults() -> Self {
        Self {
            default_store: None,
            openers: None,
            warning: None,
        }
    }

    /// Parse `config.json` bytes. `path` is used only in the warning text.
    pub fn parse(source: &str, path: &Path) -> Self {
        match serde_json::from_str::<Value>(source) {
            Ok(Value::Object(object)) => Self::from_object(&object),
            Ok(_) => Self::defaults(),
            Err(_) => Self {
                default_store: None,
                openers: None,
                warning: Some(format!(
                    "Warning: Invalid JSON in {}, using defaults",
                    path.display()
                )),
            },
        }
    }

    fn from_object(object: &Map<String, Value>) -> Self {
        let default_store = object
            .get("defaultStore")
            .and_then(Value::as_str)
            .filter(|id| !id.is_empty())
            .map(str::to_owned);
        Self {
            default_store,
            openers: object.get("openers").cloned(),
            warning: None,
        }
    }
}

/// Read `<global config dir>/config.json`; absent or unreadable files read as
/// defaults, matching upstream.
pub fn load(env: &Env, platform: Platform) -> GlobalConfig {
    let Some(path) = env::global_config_path(env, platform) else {
        return GlobalConfig::defaults();
    };
    if !fs::metadata(&path).is_ok_and(|metadata| metadata.is_file()) {
        return GlobalConfig::defaults();
    }
    match fs::read(&path) {
        Ok(bytes) => {
            let Ok(source) = String::from_utf8(bytes) else {
                return GlobalConfig::defaults();
            };
            let mut config = GlobalConfig::parse(&source, &path);
            if config.warning.is_some() && !claim_invalid_json_warning(&path) {
                config.warning = None;
            }
            config
        }
        Err(_) => GlobalConfig::defaults(),
    }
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

    struct TempDir(PathBuf);

    impl TempDir {
        fn new() -> Self {
            let path = std::env::temp_dir().join(format!(
                "pentapro-i4-global-config-{}-{}",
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

    fn env_for(home: &Path) -> Env {
        Env {
            home: Some(home.to_path_buf()),
            ..Env::default()
        }
    }

    fn config_dir(home: &Path) -> PathBuf {
        home.join(".config").join("openspec")
    }

    #[test]
    fn missing_file_reads_defaults() {
        let temp = TempDir::new();
        let config = load(&env_for(temp.path()), Platform::Linux);
        assert_eq!(config, GlobalConfig::defaults());
    }

    #[test]
    fn missing_config_directory_reads_defaults() {
        let temp = TempDir::new();
        let config = load(
            &env_for(&temp.path().join("does-not-exist")),
            Platform::Linux,
        );
        assert_eq!(config, GlobalConfig::defaults());
    }

    #[test]
    fn unreachable_config_directory_reads_defaults() {
        let config = load(&Env::default(), Platform::Linux);
        assert_eq!(config, GlobalConfig::defaults());
    }

    #[test]
    fn invalid_json_warns_with_the_pinned_line() {
        let temp = TempDir::new();
        let dir = config_dir(temp.path());
        fs::create_dir_all(&dir).expect("config dir");
        let path = dir.join("config.json");
        fs::write(&path, "{ not json").expect("write config");

        let config = load(&env_for(temp.path()), Platform::Linux);
        assert_eq!(config.default_store, None);
        assert_eq!(config.openers, None);
        assert_eq!(
            config.warning,
            Some(format!(
                "Warning: Invalid JSON in {}, using defaults",
                path.display()
            ))
        );
    }

    #[test]
    fn invalid_utf8_config_is_unreadable_without_warning() {
        let temp = TempDir::new();
        let dir = config_dir(temp.path());
        fs::create_dir_all(&dir).expect("config dir");
        let path = dir.join("config.json");
        let bytes = b"{\"a\":\"\xff\"}\n";
        fs::write(&path, bytes).expect("write config");
        match read_raw_config_file(&path) {
            RawConfigRead::Invalid { syntax_error } => assert!(!syntax_error),
            other => panic!("unexpected {other:?}"),
        }
        let config = load(&env_for(temp.path()), Platform::Linux);
        assert_eq!(config, GlobalConfig::defaults());
        assert_eq!(fs::read(&path).unwrap(), bytes);
    }

    #[test]
    fn invalid_json_parse_returns_defaults_and_warning() {
        let path = Path::new("/tmp/config.json");
        let config = GlobalConfig::parse("{", path);
        assert_eq!(config.default_store, None);
        assert_eq!(config.openers, None);
        assert_eq!(
            config.warning.as_deref(),
            Some("Warning: Invalid JSON in /tmp/config.json, using defaults")
        );
    }

    #[test]
    fn valid_non_object_reads_defaults_silently() {
        for source in ["null", "[]", "\"text\"", "5", "true", "[1, 2]"] {
            let config = GlobalConfig::parse(source, Path::new("/tmp/config.json"));
            assert_eq!(config, GlobalConfig::defaults(), "source: {source}");
        }
    }

    #[test]
    fn object_reads_default_store_and_raw_openers() {
        let source = r#"{
            "defaultStore": "acme",
            "openers": {"code": {"label": "Visual Studio Code"}}
        }"#;
        let config = GlobalConfig::parse(source, Path::new("/tmp/config.json"));
        assert_eq!(config.default_store.as_deref(), Some("acme"));
        assert_eq!(
            config.openers,
            Some(serde_json::json!({
                "code": {"label": "Visual Studio Code"}
            }))
        );
        assert_eq!(config.warning, None);
    }

    #[test]
    fn empty_or_non_string_default_store_is_unset() {
        for source in [
            r#"{"defaultStore": ""}"#,
            r#"{"defaultStore": 5}"#,
            r#"{"defaultStore": null}"#,
            r#"{"defaultStore": ["acme"]}"#,
            "{}",
        ] {
            let config = GlobalConfig::parse(source, Path::new("/tmp/config.json"));
            assert_eq!(config.default_store, None, "source: {source}");
            assert_eq!(config.warning, None, "source: {source}");
        }
    }

    #[test]
    fn read_file_uses_parsed_values() {
        let temp = TempDir::new();
        let dir = config_dir(temp.path());
        fs::create_dir_all(&dir).expect("config dir");
        fs::write(
            dir.join("config.json"),
            r#"{"defaultStore": "team", "openers": null}"#,
        )
        .expect("write config");

        let config = load(&env_for(temp.path()), Platform::Linux);
        assert_eq!(config.default_store.as_deref(), Some("team"));
        assert_eq!(config.openers, Some(Value::Null));
        assert_eq!(config.warning, None);
    }

    #[test]
    fn xdg_config_home_selects_the_config_file() {
        let temp = TempDir::new();
        let xdg = temp.path().join("xdg");
        fs::create_dir_all(&xdg).expect("xdg dir");
        let home = temp.path().join("home");
        fs::create_dir_all(config_dir(&home)).expect("home config dir");
        fs::write(
            config_dir(&home).join("config.json"),
            r#"{"defaultStore": "from-home"}"#,
        )
        .expect("home config");
        let xdg_config = xdg.join("openspec");
        fs::create_dir_all(&xdg_config).expect("xdg openspec dir");
        fs::write(
            xdg_config.join("config.json"),
            r#"{"defaultStore": "from-xdg"}"#,
        )
        .expect("xdg config");

        let model = Env {
            home: Some(home),
            xdg_config_home: Some(xdg),
            ..Env::default()
        };
        let config = load(&model, Platform::Linux);
        assert_eq!(config.default_store.as_deref(), Some("from-xdg"));
    }
}
