//! Read model for the global `config.json`.
//!
//! I4 only reads: the defaults and invalid-file semantics mirror upstream
//! `getGlobalConfig`. The warning is returned as data so the command layer can
//! decide when to print it (upstream warns once per process).

use crate::compat::env::{self, Env, Platform};
use serde_json::{Map, Value};
use std::{fs, path::Path};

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
        Ok(bytes) => GlobalConfig::parse(&String::from_utf8_lossy(&bytes), &path),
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
