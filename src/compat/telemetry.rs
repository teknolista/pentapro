//! I18 telemetry opt-outs, config migration/identity, notice and tracking plus
//! compat action-hook command classification.

use crate::compat::{
    env::{Env, Platform},
    global_config::{self, RawConfigRead},
    network::{self, HttpMethod, HttpRequest},
    ordered_json::Json,
};
use serde::Serialize;
use std::{
    env as std_env,
    path::{Path, PathBuf},
    sync::Mutex,
    time::Duration,
};

pub const TELEMETRY_NOTICE: &str = "Note: OpenSpec collects anonymous usage stats. Opt out: OPENSPEC_TELEMETRY=0 or openspec config set telemetry.enabled false";
pub const POSTHOG_API_KEY: &str = "phc_Hthu8YvaIJ9QaFKyTG4TbVwkbd5ktcAFzVTKeMmoW2g";
pub const TELEMETRY_ENDPOINT: &str = "https://edge.openspec.dev/batch/";
pub const TELEMETRY_TIMEOUT_MS: u64 = 1000;

const ON_VALUES: [&str; 4] = ["1", "true", "yes", "on"];
const OFF_VALUES: [&str; 5] = ["", "0", "false", "no", "off"];

fn normalized(value: &str) -> String {
    value.trim().to_lowercase()
}

pub fn openspec_telemetry_disabled(value: Option<&str>) -> bool {
    value.is_some_and(|value| !ON_VALUES.contains(&normalized(value).as_str()))
}

pub fn do_not_track_set(value: Option<&str>) -> bool {
    value.is_some_and(|value| !OFF_VALUES.contains(&normalized(value).as_str()))
}

pub fn is_ci_environment(value: Option<&str>) -> bool {
    value.is_some_and(|value| !OFF_VALUES.contains(&normalized(value).as_str()))
}

pub fn is_telemetry_opted_out_by_env(
    openspec_telemetry: Option<&str>,
    do_not_track: Option<&str>,
) -> bool {
    openspec_telemetry_disabled(openspec_telemetry) || do_not_track_set(do_not_track)
}

fn environment_string(name: &str) -> Option<String> {
    std_env::var_os(name).map(|value| value.to_string_lossy().into_owned())
}

fn current_config_path() -> Option<PathBuf> {
    crate::compat::env::global_config_path(&Env::capture(), Platform::host())
}

struct CurrentConfigState {
    config: Json,
    persistable: bool,
    path: Option<PathBuf>,
}

fn empty_object() -> Json {
    Json::object(Vec::new())
}

fn read_current_telemetry_state_at(path: &Path) -> CurrentConfigState {
    match global_config::read_raw_config_file(path) {
        RawConfigRead::Missing => CurrentConfigState {
            config: empty_object(),
            persistable: true,
            path: Some(path.to_path_buf()),
        },
        RawConfigRead::Object(config) => CurrentConfigState {
            config,
            persistable: true,
            path: Some(path.to_path_buf()),
        },
        RawConfigRead::Invalid { .. } => CurrentConfigState {
            config: empty_object(),
            persistable: false,
            path: Some(path.to_path_buf()),
        },
    }
}

fn read_current_telemetry_state() -> CurrentConfigState {
    let Some(path) = current_config_path() else {
        return CurrentConfigState {
            config: empty_object(),
            persistable: false,
            path: None,
        };
    };
    read_current_telemetry_state_at(&path)
}

fn telemetry_object(config: &Json) -> Json {
    match config.get("telemetry") {
        Some(Json::Object(entries)) => Json::object(entries.to_vec()),
        _ => empty_object(),
    }
}

fn has_missing_telemetry_fields(config: &Json) -> bool {
    match config.get("telemetry") {
        Some(Json::Object(entries)) => {
            !entries.iter().any(|(key, _)| key == "anonymousId")
                || !entries.iter().any(|(key, _)| key == "noticeSeen")
        }
        _ => true,
    }
}

fn legacy_config_path(env: &Env) -> Option<PathBuf> {
    env.home
        .as_ref()
        .filter(|path| !path.as_os_str().is_empty())
        .map(|home| home.join(".config").join("openspec").join("config.json"))
}

fn migrate_legacy_telemetry_from_paths(
    config: Json,
    persist: bool,
    config_path: &Path,
    legacy_path: Option<&Path>,
) -> Json {
    if !has_missing_telemetry_fields(&config) {
        return config;
    }
    let Some(legacy_path) = legacy_path else {
        return config;
    };
    if network::normalize_absolute(config_path) == network::normalize_absolute(legacy_path) {
        return config;
    }
    let RawConfigRead::Object(legacy_root) = global_config::read_raw_config_file(legacy_path)
    else {
        return config;
    };
    let Some(Json::Object(legacy_entries)) = legacy_root.get("telemetry") else {
        return config;
    };
    let current_telemetry = telemetry_object(&config);
    let current_entries = current_telemetry.as_object().unwrap_or(&[]);
    let current_has_anonymous = current_entries.iter().any(|(key, _)| key == "anonymousId");
    let current_has_notice = current_entries.iter().any(|(key, _)| key == "noticeSeen");
    let legacy_has_anonymous = legacy_entries.iter().any(|(key, _)| key == "anonymousId");
    let legacy_has_notice = legacy_entries.iter().any(|(key, _)| key == "noticeSeen");
    let should_migrate = (!current_has_anonymous && legacy_has_anonymous)
        || (!current_has_notice && legacy_has_notice);
    if !should_migrate {
        return config;
    }
    let mut merged_telemetry = Json::object(legacy_entries.to_vec());
    for (key, value) in current_entries {
        merged_telemetry.insert(key.clone(), value.clone());
    }
    let mut migrated = if config.as_object().is_some() {
        config
    } else {
        empty_object()
    };
    migrated.insert("telemetry", merged_telemetry);
    if persist {
        let text = migrated.to_pretty() + "\n";
        let _ = global_config::atomic_write_private(config_path, &text);
    }
    migrated
}

fn migrate_legacy_telemetry(config: Json, persist: bool, config_path: Option<&Path>) -> Json {
    let Some(config_path) = config_path else {
        return config;
    };
    let env = Env::capture();
    let legacy_path = legacy_config_path(&env);
    migrate_legacy_telemetry_from_paths(config, persist, config_path, legacy_path.as_deref())
}

fn load_migrated_config() -> (Json, Option<PathBuf>) {
    let state = read_current_telemetry_state();
    let migrated = if state.path.is_some() {
        migrate_legacy_telemetry(state.config, state.persistable, state.path.as_deref())
    } else {
        state.config
    };
    (migrated, state.path)
}

/// Current migrated telemetry section (read API, including in-memory invalid
/// current legacy merge).
pub fn get_telemetry_config() -> Json {
    let (config, _) = load_migrated_config();
    telemetry_object(&config)
}

fn json_truthy(value: Option<&Json>) -> bool {
    match value {
        None | Some(Json::Null) => false,
        Some(Json::Bool(value)) => *value,
        Some(Json::Number(value)) => value.as_f64().is_some_and(|number| number != 0.0),
        Some(Json::String(value)) => !value.is_empty(),
        Some(Json::Array(_) | Json::Object(_)) => true,
    }
}

/// Check telemetry enabled from the unresolved current config (I18-R1).
pub fn is_telemetry_enabled() -> bool {
    let openspec_telemetry = environment_string("OPENSPEC_TELEMETRY");
    let do_not_track = environment_string("DO_NOT_TRACK");
    if is_telemetry_opted_out_by_env(openspec_telemetry.as_deref(), do_not_track.as_deref()) {
        return false;
    }
    let ci = environment_string("CI");
    if is_ci_environment(ci.as_deref()) {
        return false;
    }
    let Some(path) = current_config_path() else {
        return true;
    };
    if !path.exists() {
        return true;
    }
    match global_config::read_raw_config_file(&path) {
        RawConfigRead::Missing => true,
        RawConfigRead::Object(config) => {
            config
                .get("telemetry")
                .and_then(|telemetry| telemetry.get("enabled"))
                != Some(&Json::Bool(false))
        }
        RawConfigRead::Invalid { syntax_error } => {
            if syntax_error {
                global_config::warn_invalid_json_once(&path);
            }
            false
        }
    }
}

fn update_telemetry_config_at(
    path: &Path,
    legacy_path: Option<&Path>,
    updates: &[(&str, Json)],
) -> Result<(), String> {
    let state = read_current_telemetry_state_at(path);
    if !state.persistable {
        return Err(global_config::unreadable_config_message(path));
    }
    let migrated =
        migrate_legacy_telemetry_from_paths(state.config, state.persistable, path, legacy_path);
    let mut existing_telemetry = telemetry_object(&migrated);
    for (key, value) in updates {
        existing_telemetry.insert(*key, value.clone());
    }
    let mut config = if migrated.as_object().is_some() {
        migrated
    } else {
        empty_object()
    };
    config.insert("telemetry", existing_telemetry);
    let text = config.to_pretty() + "\n";
    global_config::atomic_write_private(path, &text)
        .map_err(|error| format!("Could not write {} ({error}).", path.display()))
}

/// Update the telemetry section preserving top-level fields and order.
pub fn update_telemetry_config(updates: &[(&str, Json)]) -> Result<(), String> {
    let Some(path) = current_config_path() else {
        return Err(
            "Could not resolve the global config path (set HOME or XDG_CONFIG_HOME).".to_owned(),
        );
    };
    let env = Env::capture();
    let legacy_path = legacy_config_path(&env);
    update_telemetry_config_at(&path, legacy_path.as_deref(), updates)
}

/// Show the first-run notice when enabled and not already seen.
pub fn maybe_show_telemetry_notice(silent: bool) {
    if !is_telemetry_enabled() {
        return;
    }
    let config = get_telemetry_config();
    if json_truthy(config.get("noticeSeen")) {
        return;
    }
    if silent {
        return;
    }
    eprintln!("{TELEMETRY_NOTICE}");
    let _ = update_telemetry_config(&[("noticeSeen", Json::Bool(true))]);
}

#[derive(Serialize)]
struct EventProperties<'a> {
    command: &'a str,
    version: &'a str,
    surface: &'static str,
    #[serde(rename = "$ip")]
    ip: Option<()>,
}

#[derive(Serialize)]
struct Event<'a> {
    #[serde(rename = "type")]
    kind: &'static str,
    event: &'a str,
    distinct_id: &'a str,
    properties: EventProperties<'a>,
    timestamp: String,
}

#[derive(Serialize)]
struct BatchBody<'a> {
    api_key: &'static str,
    batch: [Event<'a>; 1],
}

static PENDING_EVENTS: Mutex<Vec<String>> = Mutex::new(Vec::new());
static ANONYMOUS_ID: Mutex<Option<String>> = Mutex::new(None);

fn lock_or_recover<T>(mutex: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    match mutex.lock() {
        Ok(guard) => guard,
        Err(poisoned) => poisoned.into_inner(),
    }
}

#[cfg(unix)]
fn fill_random(bytes: &mut [u8; 16]) -> Option<()> {
    use std::io::Read;
    let mut file = std::fs::File::open("/dev/urandom").ok()?;
    file.read_exact(bytes).ok()
}

#[cfg(windows)]
fn fill_random(bytes: &mut [u8; 16]) -> Option<()> {
    use std::ffi::c_void;
    #[link(name = "bcrypt")]
    unsafe extern "system" {
        fn BCryptGenRandom(algorithm: *mut c_void, buffer: *mut u8, length: u32, flags: u32)
        -> i32;
    }
    const BCRYPT_USE_SYSTEM_PREFERRED_RNG: u32 = 2;
    let status = unsafe {
        BCryptGenRandom(
            std::ptr::null_mut(),
            bytes.as_mut_ptr(),
            bytes.len() as u32,
            BCRYPT_USE_SYSTEM_PREFERRED_RNG,
        )
    };
    (status == 0).then_some(())
}

#[cfg(not(any(unix, windows)))]
fn fill_random(bytes: &mut [u8; 16]) -> Option<()> {
    use std::sync::atomic::{AtomicU64, Ordering};
    static COUNTER: AtomicU64 = AtomicU64::new(0);
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|duration| duration.as_nanos() as u64)
        .unwrap_or(0);
    let seed = nanos
        ^ ((std::process::id() as u64) << 32)
        ^ COUNTER
            .fetch_add(1, Ordering::Relaxed)
            .wrapping_mul(0x9e3779b97f4a7c15);
    let mut state = seed | 1;
    for chunk in bytes.chunks_mut(8) {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        let value = state.to_le_bytes();
        chunk.copy_from_slice(&value[..chunk.len()]);
    }
    Some(())
}

fn uuid_v4() -> String {
    let mut bytes = [0u8; 16];
    if fill_random(&mut bytes).is_none() {
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|duration| duration.as_nanos())
            .unwrap_or(0);
        let mixed = (nanos as u64) ^ ((std::process::id() as u64) << 32);
        bytes = mixed
            .to_le_bytes()
            .repeat(2)
            .try_into()
            .unwrap_or([0u8; 16]);
    }
    bytes[6] = (bytes[6] & 0x0f) | 0x40;
    bytes[8] = (bytes[8] & 0x3f) | 0x80;
    format!(
        "{:02x}{:02x}{:02x}{:02x}-{:02x}{:02x}-{:02x}{:02x}-{:02x}{:02x}-{:02x}{:02x}{:02x}{:02x}{:02x}{:02x}",
        bytes[0],
        bytes[1],
        bytes[2],
        bytes[3],
        bytes[4],
        bytes[5],
        bytes[6],
        bytes[7],
        bytes[8],
        bytes[9],
        bytes[10],
        bytes[11],
        bytes[12],
        bytes[13],
        bytes[14],
        bytes[15]
    )
}

fn get_or_create_anonymous_id() -> Result<String, String> {
    if let Some(cached) = lock_or_recover(&ANONYMOUS_ID).clone() {
        return Ok(cached);
    }
    let config = get_telemetry_config();
    if let Some(existing) = config
        .get("anonymousId")
        .and_then(Json::as_str)
        .filter(|value| !value.is_empty())
    {
        *lock_or_recover(&ANONYMOUS_ID) = Some(existing.to_owned());
        return Ok(existing.to_owned());
    }
    let generated = uuid_v4();
    *lock_or_recover(&ANONYMOUS_ID) = Some(generated.clone());
    update_telemetry_config(&[("anonymousId", Json::String(generated.clone()))])?;
    Ok(generated)
}

fn send_event(distinct_id: &str, event: &str, command: &str, version: &str) {
    let body = BatchBody {
        api_key: POSTHOG_API_KEY,
        batch: [Event {
            kind: "capture",
            event,
            distinct_id,
            properties: EventProperties {
                command,
                version,
                surface: "cli",
                ip: None,
            },
            timestamp: network::iso_timestamp_millis(),
        }],
    };
    let Ok(serialized) = serde_json::to_string(&body) else {
        return;
    };
    lock_or_recover(&PENDING_EVENTS).push(serialized);
}

/// Queue one anonymous `command_executed` event after disclosure.
pub fn track_command(command: &str, version: &str) {
    if !is_telemetry_enabled() {
        return;
    }
    let config = get_telemetry_config();
    if !json_truthy(config.get("noticeSeen")) {
        return;
    }
    let Ok(user_id) = get_or_create_anonymous_id() else {
        return;
    };
    send_event(&user_id, "command_executed", command, version);
}

/// Flush queued telemetry events within the pinned 1000 ms per-request bound.
pub fn shutdown() {
    let events: Vec<String> = std::mem::take(&mut *lock_or_recover(&PENDING_EVENTS));
    for body in events {
        let _ = network::https_request(&HttpRequest {
            method: HttpMethod::Post,
            url: TELEMETRY_ENDPOINT,
            body: Some(body.as_bytes()),
            follow_redirects: true,
            timeout: Duration::from_millis(TELEMETRY_TIMEOUT_MS),
        });
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ActionContext {
    pub command_path: String,
    pub is_json: bool,
    pub is_completion: bool,
}

impl ActionContext {
    fn new(command_path: impl Into<String>, is_json: bool) -> Self {
        let command_path = command_path.into();
        let is_completion = command_path == "completion"
            || command_path.starts_with("completion:")
            || command_path == "__complete";
        Self {
            command_path,
            is_json,
            is_completion,
        }
    }
}

static ACTIVE_ACTION: Mutex<Option<ActionContext>> = Mutex::new(None);

/// Clear any action recorded by a previous dispatch in this process.
pub fn reset_action_state() {
    *lock_or_recover(&ACTIVE_ACTION) = None;
}

/// Report that the actual command parser accepted an action and completed its
/// argument validation. Runs the pre-action notice/tracking immediately and
/// records the parsed action for the post-action completion tip and bounded
/// telemetry flush. Only the first action in a process is recorded.
pub fn begin_action(command_path: &str, is_json: bool) {
    let action = ActionContext::new(command_path, is_json);
    {
        let mut active = lock_or_recover(&ACTIVE_ACTION);
        if active.is_some() {
            return;
        }
        *active = Some(action.clone());
    }
    pre_action(&action);
}

/// Take the recognized action recorded by the parser boundary, if any.
pub fn take_action() -> Option<ActionContext> {
    lock_or_recover(&ACTIVE_ACTION).take()
}

/// Pre-action notice (silent for JSON) followed by command tracking.
fn pre_action(action: &ActionContext) {
    if action.command_path == "__complete" {
        return;
    }
    maybe_show_telemetry_notice(action.is_json);
    track_command(&action.command_path, crate::compat::version::TARGET_VERSION);
}

pub fn should_defer_completion_tip(action: &ActionContext, stderr_is_tty: bool) -> bool {
    action.is_json || action.is_completion || !stderr_is_tty
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn opt_out_predicates_use_exact_sets_and_trim_lowercase() {
        for value in ["1", "true", "yes", "on", " YES ", "On", " TRUE "] {
            assert!(!openspec_telemetry_disabled(Some(value)), "{value}");
        }
        for value in ["", "0", "false", "no", "off", "anything"] {
            assert!(openspec_telemetry_disabled(Some(value)), "{value}");
        }
        assert!(!openspec_telemetry_disabled(None));

        for value in ["", "0", "false", " NO ", "off"] {
            assert!(!do_not_track_set(Some(value)), "{value}");
            assert!(!is_ci_environment(Some(value)), "{value}");
        }
        for value in ["1", "true", " YES ", "on", "anything"] {
            assert!(do_not_track_set(Some(value)), "{value}");
            assert!(is_ci_environment(Some(value)), "{value}");
        }
        assert!(!do_not_track_set(None));
        assert!(!is_ci_environment(None));
        assert!(is_telemetry_opted_out_by_env(Some("0"), None));
        assert!(is_telemetry_opted_out_by_env(None, Some("true")));
        assert!(!is_telemetry_opted_out_by_env(Some("on"), Some("off")));
    }

    #[test]
    fn uuid_shape_and_version() {
        let value = uuid_v4();
        assert_eq!(value.len(), 36, "{value}");
        assert_eq!(value.as_bytes()[14], b'4');
        assert!(matches!(value.as_bytes()[19], b'8' | b'9' | b'a' | b'b'));
        assert!(
            value
                .chars()
                .all(|character| character == '-' || character.is_ascii_hexdigit())
        );
    }

    #[test]
    fn action_context_completion_and_json_flags() {
        let completion = ActionContext::new("completion:generate", false);
        assert!(completion.is_completion);
        assert!(!completion.is_json);
        assert!(should_defer_completion_tip(&completion, true));
        let json = ActionContext::new("version", true);
        assert!(!json.is_completion);
        assert!(should_defer_completion_tip(&json, true));
        let human = ActionContext::new("version", false);
        assert!(!should_defer_completion_tip(&human, true));
        assert!(should_defer_completion_tip(&human, false));
    }

    struct TempDir(PathBuf);

    impl TempDir {
        fn new() -> Self {
            static NEXT: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
            let path = std_env::temp_dir().join(format!(
                "pentapro-i18-telemetry-{}-{}",
                std::process::id(),
                NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
            ));
            let _ = std::fs::remove_dir_all(&path);
            std::fs::create_dir_all(&path).expect("temp dir");
            Self(path)
        }
    }

    impl Drop for TempDir {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn legacy_migration_spreads_keys_with_current_precedence_and_persists() {
        let temp = TempDir::new();
        let current_path = temp.0.join("current.json");
        let legacy_path = temp.0.join("legacy.json");
        std::fs::write(
            &current_path,
            "{\"profile\":\"core\",\"telemetry\":{\"enabled\":true,\"noticeSeen\":false}}\n",
        )
        .unwrap();
        std::fs::write(
            &legacy_path,
            "{\"defaultStore\":\"legacy\",\"telemetry\":{\"enabled\":false,\"anonymousId\":\"legacy-id\",\"noticeSeen\":true,\"unknown\":{\"a\":1}}}\n",
        )
        .unwrap();
        let current = match global_config::read_raw_config_file(&current_path) {
            RawConfigRead::Object(value) => value,
            other => panic!("unexpected {other:?}"),
        };
        let migrated =
            migrate_legacy_telemetry_from_paths(current, true, &current_path, Some(&legacy_path));
        assert_eq!(
            telemetry_object(&migrated).to_compact(),
            r#"{"enabled":true,"anonymousId":"legacy-id","noticeSeen":false,"unknown":{"a":1}}"#
        );
        assert_eq!(
            std::fs::read_to_string(&current_path).unwrap(),
            "{\n  \"profile\": \"core\",\n  \"telemetry\": {\n    \"enabled\": true,\n    \"anonymousId\": \"legacy-id\",\n    \"noticeSeen\": false,\n    \"unknown\": {\n      \"a\": 1\n    }\n  }\n}\n"
        );
        // A legacy opt-out key survives when the current config omits enabled.
        std::fs::write(&current_path, "{}\n").unwrap();
        std::fs::write(
            &legacy_path,
            "{\"telemetry\":{\"enabled\":false,\"anonymousId\":\"legacy-id\"}}\n",
        )
        .unwrap();
        let current = match global_config::read_raw_config_file(&current_path) {
            RawConfigRead::Object(value) => value,
            other => panic!("unexpected {other:?}"),
        };
        let migrated =
            migrate_legacy_telemetry_from_paths(current, true, &current_path, Some(&legacy_path));
        assert_eq!(
            telemetry_object(&migrated).to_compact(),
            r#"{"enabled":false,"anonymousId":"legacy-id"}"#
        );
    }

    #[test]
    fn legacy_migration_skips_triggerless_and_same_path_cases() {
        let temp = TempDir::new();
        let current_path = temp.0.join("config.json");
        let legacy_path = temp.0.join("legacy.json");
        std::fs::write(
            &current_path,
            "{\"telemetry\":{\"anonymousId\":\"current-id\",\"noticeSeen\":true}}\n",
        )
        .unwrap();
        std::fs::write(
            &legacy_path,
            "{\"telemetry\":{\"enabled\":false,\"anonymousId\":\"legacy-id\",\"extra\":1}}\n",
        )
        .unwrap();
        let current = match global_config::read_raw_config_file(&current_path) {
            RawConfigRead::Object(value) => value,
            other => panic!("unexpected {other:?}"),
        };
        let unchanged = migrate_legacy_telemetry_from_paths(
            current.clone(),
            true,
            &current_path,
            Some(&legacy_path),
        );
        assert_eq!(unchanged.to_compact(), current.to_compact());
        // Same current/legacy path never rewrites or merges.
        let same = migrate_legacy_telemetry_from_paths(
            Json::parse("{\"profile\":\"core\"}").unwrap(),
            true,
            &legacy_path,
            Some(&legacy_path),
        );
        assert_eq!(same.to_compact(), r#"{"profile":"core"}"#);
    }

    #[test]
    fn legacy_migration_requires_corresponding_missing_field_trigger() {
        let temp = TempDir::new();
        let legacy_path = temp.0.join("legacy.json");
        let read_current = |path: &Path, body: &str| {
            std::fs::write(path, body).unwrap();
            match global_config::read_raw_config_file(path) {
                RawConfigRead::Object(value) => value,
                other => panic!("unexpected {other:?}"),
            }
        };

        // Current presents anonymousId and lacks noticeSeen; legacy supplies
        // noticeSeen, so migration triggers and copies all legacy telemetry
        // keys under current precedence.
        let current_path = temp.0.join("current.json");
        std::fs::write(
            &legacy_path,
            "{\"telemetry\":{\"enabled\":false,\"noticeSeen\":true,\"anonymousId\":\"legacy-id\",\"legacyOnly\":1}}\n",
        )
        .unwrap();
        let current = read_current(
            &current_path,
            "{\"profile\":\"core\",\"telemetry\":{\"anonymousId\":\"current-id\"}}\n",
        );
        let migrated =
            migrate_legacy_telemetry_from_paths(current, true, &current_path, Some(&legacy_path));
        assert_eq!(
            telemetry_object(&migrated).to_compact(),
            r#"{"enabled":false,"noticeSeen":true,"anonymousId":"current-id","legacyOnly":1}"#
        );
        assert_eq!(
            std::fs::read_to_string(&current_path).unwrap(),
            "{\n  \"profile\": \"core\",\n  \"telemetry\": {\n    \"enabled\": false,\n    \"noticeSeen\": true,\n    \"anonymousId\": \"current-id\",\n    \"legacyOnly\": 1\n  }\n}\n"
        );

        // Reverse corresponding case: current presents noticeSeen and legacy
        // supplies the missing anonymousId.
        std::fs::write(
            &legacy_path,
            "{\"telemetry\":{\"anonymousId\":\"legacy-id\",\"enabled\":false}}\n",
        )
        .unwrap();
        let current = read_current(&current_path, "{\"telemetry\":{\"noticeSeen\":true}}\n");
        let migrated =
            migrate_legacy_telemetry_from_paths(current, true, &current_path, Some(&legacy_path));
        assert_eq!(
            telemetry_object(&migrated).to_compact(),
            r#"{"anonymousId":"legacy-id","enabled":false,"noticeSeen":true}"#
        );

        // A legacy value for only the non-corresponding missing field
        // (current has anonymousId, legacy lacks noticeSeen) does not trigger:
        // the legacy enabled:false and anonymousId values are not copied.
        let body = "{\"telemetry\":{\"anonymousId\":\"current-id\"}}\n";
        std::fs::write(
            &legacy_path,
            "{\"telemetry\":{\"anonymousId\":\"legacy-id\",\"enabled\":false}}\n",
        )
        .unwrap();
        let current = read_current(&current_path, body);
        let unchanged =
            migrate_legacy_telemetry_from_paths(current, true, &current_path, Some(&legacy_path));
        assert_eq!(
            unchanged.to_compact(),
            r#"{"telemetry":{"anonymousId":"current-id"}}"#
        );
        assert_eq!(std::fs::read_to_string(&current_path).unwrap(), body);

        let body = "{\"telemetry\":{\"noticeSeen\":true}}\n";
        std::fs::write(
            &legacy_path,
            "{\"telemetry\":{\"noticeSeen\":false,\"enabled\":false}}\n",
        )
        .unwrap();
        let current = read_current(&current_path, body);
        let unchanged =
            migrate_legacy_telemetry_from_paths(current, true, &current_path, Some(&legacy_path));
        assert_eq!(
            unchanged.to_compact(),
            r#"{"telemetry":{"noticeSeen":true}}"#
        );
        assert_eq!(std::fs::read_to_string(&current_path).unwrap(), body);

        // Legacy telemetry without either identity/seen field never triggers.
        let body = "{}\n";
        std::fs::write(
            &legacy_path,
            "{\"telemetry\":{\"enabled\":false,\"unknown\":1}}\n",
        )
        .unwrap();
        let current = read_current(&current_path, body);
        let unchanged =
            migrate_legacy_telemetry_from_paths(current, true, &current_path, Some(&legacy_path));
        assert_eq!(unchanged.to_compact(), "{}");
        assert_eq!(std::fs::read_to_string(&current_path).unwrap(), body);
    }

    #[test]
    fn invalid_current_returns_in_memory_legacy_merge_without_persisting() {
        let temp = TempDir::new();
        let current_path = temp.0.join("config.json");
        let legacy_path = temp.0.join("legacy.json");
        std::fs::write(&current_path, "{ broken").unwrap();
        std::fs::write(
            &legacy_path,
            "{\"telemetry\":{\"anonymousId\":\"legacy-id\",\"noticeSeen\":true}}\n",
        )
        .unwrap();
        let merged = migrate_legacy_telemetry_from_paths(
            empty_object(),
            false,
            &current_path,
            Some(&legacy_path),
        );
        assert_eq!(
            telemetry_object(&merged).to_compact(),
            r#"{"anonymousId":"legacy-id","noticeSeen":true}"#
        );
        assert_eq!(std::fs::read_to_string(&current_path).unwrap(), "{ broken");
        let error = update_telemetry_config_at(
            &current_path,
            Some(&legacy_path),
            &[("noticeSeen", Json::Bool(true))],
        )
        .unwrap_err();
        assert_eq!(
            error,
            global_config::unreadable_config_message(&current_path)
        );
        assert!(error.starts_with("Refusing to overwrite "));
        assert!(error.contains("it could not be parsed, so saving would replace every setting in it. Fix it with \"openspec config edit\", or reset it with \"openspec config reset --all\"."));
        assert_eq!(std::fs::read_to_string(&current_path).unwrap(), "{ broken");
    }

    #[test]
    fn update_preserves_top_level_and_telemetry_order_with_private_mode() {
        let temp = TempDir::new();
        let path = temp.0.join("config.json");
        std::fs::write(
            &path,
            "{\n  \"zeta\": 1,\n  \"telemetry\": {\n    \"keep\": \"x\"\n  },\n  \"alpha\": 2\n}\n",
        )
        .unwrap();
        update_telemetry_config_at(
            &path,
            None,
            &[
                ("noticeSeen", Json::Bool(true)),
                ("anonymousId", Json::String("id".to_owned())),
            ],
        )
        .unwrap();
        assert_eq!(
            std::fs::read_to_string(&path).unwrap(),
            "{\n  \"zeta\": 1,\n  \"telemetry\": {\n    \"keep\": \"x\",\n    \"noticeSeen\": true,\n    \"anonymousId\": \"id\"\n  },\n  \"alpha\": 2\n}\n"
        );
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mode = std::fs::metadata(&path).unwrap().permissions().mode() & 0o777;
            assert_eq!(mode, 0o600);
        }
        let leftovers: Vec<_> = std::fs::read_dir(&temp.0)
            .unwrap()
            .filter_map(Result::ok)
            .filter(|entry| entry.file_name().to_string_lossy().ends_with(".tmp"))
            .collect();
        assert!(leftovers.is_empty());
    }
}
