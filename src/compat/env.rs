//! Injectable environment and global-directory model.
//!
//! Upstream reads the process environment directly; the Engine keeps the
//! decisions pure so the Linux runtime and the modeled Windows/macOS rules can
//! be tested without mutating the environment of the test process.
//!
//! The Windows/macOS branches model precedence and lexical joining; joins use
//! the host separator, so this is not a claim about native Windows path
//! normalization (I4-D-05).

use std::{
    env,
    path::{Path, PathBuf},
};

pub const GLOBAL_DIR_NAME: &str = "openspec";
pub const GLOBAL_CONFIG_FILE_NAME: &str = "config.json";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Platform {
    Linux,
    MacOs,
    Windows,
}

impl Platform {
    pub fn host() -> Self {
        if cfg!(target_os = "windows") {
            Self::Windows
        } else if cfg!(target_os = "macos") {
            Self::MacOs
        } else {
            Self::Linux
        }
    }
}

/// The environment values the global path rules depend on.
///
/// Each field is the post-truthiness value: an unset or empty variable is
/// `None`, matching upstream's `if (process.env.NAME)` checks. Construct it
/// directly in tests; [`Env::capture`] is the read-only host edge.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Env {
    pub xdg_data_home: Option<PathBuf>,
    pub xdg_config_home: Option<PathBuf>,
    pub home: Option<PathBuf>,
    pub app_data: Option<PathBuf>,
    pub local_app_data: Option<PathBuf>,
}

impl Env {
    pub fn capture() -> Self {
        Self {
            xdg_data_home: var_path("XDG_DATA_HOME"),
            xdg_config_home: var_path("XDG_CONFIG_HOME"),
            home: capture_home(),
            app_data: var_path("APPDATA"),
            local_app_data: var_path("LOCALAPPDATA"),
        }
    }
}

/// Read a path-like variable, treating an empty value as unset (upstream's
/// `if (process.env.NAME)` truthiness).
fn var_path(key: &str) -> Option<PathBuf> {
    env::var_os(key)
        .filter(|value| !value.is_empty())
        .map(PathBuf::from)
}

fn capture_home() -> Option<PathBuf> {
    var_path("HOME").or_else(|| {
        if cfg!(target_os = "windows") {
            var_path("USERPROFILE")
        } else {
            None
        }
    })
}

fn configured(value: &Option<PathBuf>) -> Option<&Path> {
    value.as_deref().filter(|path| !path.as_os_str().is_empty())
}

/// `<data dir>/openspec`, following the pinned XDG and platform precedence.
pub fn global_data_dir(env: &Env, platform: Platform) -> Option<PathBuf> {
    if let Some(base) = configured(&env.xdg_data_home) {
        return Some(base.join(GLOBAL_DIR_NAME));
    }

    match platform {
        Platform::Windows => match configured(&env.local_app_data) {
            Some(base) => Some(base.join(GLOBAL_DIR_NAME)),
            None => configured(&env.home)
                .map(|home| home.join("AppData").join("Local").join(GLOBAL_DIR_NAME)),
        },
        Platform::Linux | Platform::MacOs => configured(&env.home)
            .map(|home| home.join(".local").join("share").join(GLOBAL_DIR_NAME)),
    }
}

/// `<config dir>/openspec`, following the pinned XDG and platform precedence.
pub fn global_config_dir(env: &Env, platform: Platform) -> Option<PathBuf> {
    if let Some(base) = configured(&env.xdg_config_home) {
        return Some(base.join(GLOBAL_DIR_NAME));
    }

    match platform {
        Platform::Windows => match configured(&env.app_data) {
            Some(base) => Some(base.join(GLOBAL_DIR_NAME)),
            None => configured(&env.home)
                .map(|home| home.join("AppData").join("Roaming").join(GLOBAL_DIR_NAME)),
        },
        Platform::Linux | Platform::MacOs => {
            configured(&env.home).map(|home| home.join(".config").join(GLOBAL_DIR_NAME))
        }
    }
}

/// `<config dir>/openspec/config.json`.
pub fn global_config_path(env: &Env, platform: Platform) -> Option<PathBuf> {
    global_config_dir(env, platform).map(|dir| dir.join(GLOBAL_CONFIG_FILE_NAME))
}

/// Expand a user-supplied path the way upstream `expandUserPath` does:
/// trim, then `~`/`~/` (and the Windows `~\`) to the home directory.
///
/// Returns `None` only when a `~` expansion needs a home directory the model
/// does not have.
pub fn expand_user_path(env: &Env, input: &str) -> Option<PathBuf> {
    let trimmed = input.trim();
    if trimmed == "~" {
        return configured(&env.home).map(Path::to_path_buf);
    }

    if let Some(rest) = trimmed
        .strip_prefix("~/")
        .or_else(|| trimmed.strip_prefix("~\\"))
    {
        let home = configured(&env.home)?;
        if rest.is_empty() {
            return Some(home.to_path_buf());
        }
        return Some(home.join(rest));
    }

    Some(PathBuf::from(trimmed))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn env(home: &str) -> Env {
        Env {
            home: Some(PathBuf::from(home)),
            ..Env::default()
        }
    }

    fn xdg_data(value: &str) -> Env {
        Env {
            xdg_data_home: Some(PathBuf::from(value)),
            ..Env::default()
        }
    }

    fn xdg_config(value: &str) -> Env {
        Env {
            xdg_config_home: Some(PathBuf::from(value)),
            ..Env::default()
        }
    }

    #[test]
    fn xdg_data_home_wins_on_every_platform() {
        let model = xdg_data("/srv/xdg-data");
        for platform in [Platform::Linux, Platform::MacOs, Platform::Windows] {
            assert_eq!(
                global_data_dir(&model, platform),
                Some(PathBuf::from("/srv/xdg-data/openspec"))
            );
        }
    }

    #[test]
    fn relative_xdg_data_value_stays_relative() {
        let model = xdg_data("relative/data");
        assert_eq!(
            global_data_dir(&model, Platform::Linux),
            Some(PathBuf::from("relative/data/openspec"))
        );
        assert!(
            !global_data_dir(&model, Platform::Linux)
                .expect("resolved")
                .is_absolute()
        );
    }

    #[test]
    fn data_dir_falls_back_to_home_local_share() {
        let model = env("/home/dev");
        assert_eq!(
            global_data_dir(&model, Platform::Linux),
            Some(PathBuf::from("/home/dev/.local/share/openspec"))
        );
        assert_eq!(
            global_data_dir(&model, Platform::MacOs),
            Some(PathBuf::from("/home/dev/.local/share/openspec"))
        );
    }

    #[test]
    fn windows_data_dir_prefers_local_app_data_then_home() {
        let mut model = env("C:/Users/dev");
        model.local_app_data = Some(PathBuf::from("C:/Users/dev/AppData/Local"));
        assert_eq!(
            global_data_dir(&model, Platform::Windows),
            Some(PathBuf::from("C:/Users/dev/AppData/Local/openspec"))
        );

        model.local_app_data = None;
        assert_eq!(
            global_data_dir(&model, Platform::Windows),
            Some(PathBuf::from("C:/Users/dev/AppData/Local/openspec"))
        );
    }

    #[test]
    fn xdg_config_home_wins_on_every_platform() {
        let model = xdg_config("/srv/xdg-config");
        for platform in [Platform::Linux, Platform::MacOs, Platform::Windows] {
            assert_eq!(
                global_config_dir(&model, platform),
                Some(PathBuf::from("/srv/xdg-config/openspec"))
            );
        }
    }

    #[test]
    fn relative_xdg_config_value_stays_relative() {
        assert_eq!(
            global_config_dir(&xdg_config("relative/config"), Platform::Linux),
            Some(PathBuf::from("relative/config/openspec"))
        );
    }

    #[test]
    fn config_dir_falls_back_to_home_config() {
        assert_eq!(
            global_config_dir(&env("/home/dev"), Platform::Linux),
            Some(PathBuf::from("/home/dev/.config/openspec"))
        );
        assert_eq!(
            global_config_dir(&env("/home/dev"), Platform::MacOs),
            Some(PathBuf::from("/home/dev/.config/openspec"))
        );
    }

    #[test]
    fn windows_config_dir_prefers_app_data_then_home() {
        let mut model = env("C:/Users/dev");
        model.app_data = Some(PathBuf::from("C:/Users/dev/AppData/Roaming"));
        assert_eq!(
            global_config_dir(&model, Platform::Windows),
            Some(PathBuf::from("C:/Users/dev/AppData/Roaming/openspec"))
        );

        model.app_data = None;
        assert_eq!(
            global_config_dir(&model, Platform::Windows),
            Some(PathBuf::from("C:/Users/dev/AppData/Roaming/openspec"))
        );
    }

    #[test]
    fn missing_home_leaves_fallbacks_unresolved() {
        let model = Env::default();
        assert_eq!(global_data_dir(&model, Platform::Linux), None);
        assert_eq!(global_config_dir(&model, Platform::Linux), None);
        assert_eq!(global_config_path(&model, Platform::Linux), None);
    }

    #[test]
    fn global_config_path_joins_config_json() {
        assert_eq!(
            global_config_path(&env("/home/dev"), Platform::Linux),
            Some(PathBuf::from("/home/dev/.config/openspec/config.json"))
        );
    }

    #[test]
    fn expand_user_path_replaces_only_leading_tilde() {
        let model = env("/home/dev");
        assert_eq!(
            expand_user_path(&model, "~"),
            Some(PathBuf::from("/home/dev"))
        );
        assert_eq!(
            expand_user_path(&model, "~/stores"),
            Some(PathBuf::from("/home/dev/stores"))
        );
        assert_eq!(
            expand_user_path(&model, "~/"),
            Some(PathBuf::from("/home/dev"))
        );
        assert_eq!(
            expand_user_path(&model, "~\\stores"),
            Some(PathBuf::from("/home/dev/stores"))
        );
        assert_eq!(
            expand_user_path(&model, "~other/stores"),
            Some(PathBuf::from("~other/stores"))
        );
        assert_eq!(
            expand_user_path(&model, "relative/stores"),
            Some(PathBuf::from("relative/stores"))
        );
        assert_eq!(
            expand_user_path(&model, "  ~/trimmed  "),
            Some(PathBuf::from("/home/dev/trimmed"))
        );
        assert_eq!(
            expand_user_path(&model, "  relative  "),
            Some(PathBuf::from("relative"))
        );
    }

    #[test]
    fn expand_user_path_needs_home_for_tilde() {
        let model = Env::default();
        assert_eq!(expand_user_path(&model, "~/stores"), None);
        assert_eq!(expand_user_path(&model, "~"), None);
        assert_eq!(
            expand_user_path(&model, "/absolute/stores"),
            Some(PathBuf::from("/absolute/stores"))
        );
    }
}
