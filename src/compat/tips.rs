//! I18 completion-tip and standalone-tip helpers.
//!
//! The completion tip uses the Engine-native completion targets (I5-D-11) and
//! the existing Engine shell detection (I18-D-06). The standalone tip keeps
//! the pinned gates/message, but its CLI effect is suppressed because the
//! Engine compat mapping is always standalone (I5-D-12).

use crate::compat::{
    completion::{cli as completion_cli, install as completion_install},
    env::{Env, Platform},
    global_config::{self, RawConfigRead},
    ordered_json::Json,
    telemetry,
};
use std::{
    env as std_env,
    path::{Path, PathBuf},
};

pub const COMPLETION_TIP_MESSAGE: &str =
    "Tip: Run 'openspec completion install' for shell completions";
pub const STANDALONE_TIP_MESSAGE: &str = "Tip: OpenSpec also comes as a standalone app that runs without Node.js. To switch, run 'openspec install'.";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum TipDecision {
    Show,
    Retire,
}

fn environment_string(name: &str) -> Option<String> {
    std_env::var_os(name).map(|value| value.to_string_lossy().into_owned())
}

fn current_config_path() -> Option<PathBuf> {
    crate::compat::env::global_config_path(&Env::capture(), Platform::host())
}

/// Raw on-disk config object: missing is `{}`; invalid/non-object/read error is
/// `None`, so the file is left untouched.
fn read_raw_config(path: &Path) -> Option<Json> {
    match global_config::read_raw_config_file(path) {
        RawConfigRead::Missing => Some(Json::object(Vec::new())),
        RawConfigRead::Object(value) => Some(value),
        RawConfigRead::Invalid { .. } => None,
    }
}

/// Re-read raw config and write one true flag, reserializing pretty JSON while
/// preserving field order/values.
fn mark_config_flag(path: &Path, key: &str) -> Result<(), ()> {
    let Some(Json::Object(entries)) = read_raw_config(path) else {
        return Err(());
    };
    let mut current = Json::object(entries);
    current.insert(key, Json::Bool(true));
    global_config::atomic_write_private(path, &(current.to_pretty() + "\n")).map_err(|_| ())
}

fn completion_tip_suppressed_by_env() -> bool {
    let ci = environment_string("CI");
    telemetry::is_ci_environment(ci.as_deref())
        || environment_string("OPENSPEC_NO_COMPLETIONS").as_deref() == Some("1")
}

fn tip_decision_for(
    detected: Option<&'static str>,
    installed: impl FnOnce(&str) -> Result<bool, ()>,
) -> TipDecision {
    let Some(shell) = detected else {
        return TipDecision::Retire;
    };
    match installed(shell) {
        Err(()) => TipDecision::Show,
        Ok(true) => TipDecision::Retire,
        Ok(false) => TipDecision::Show,
    }
}

fn decide_completion_tip() -> TipDecision {
    let (shell, _detected) = completion_cli::detect_shell();
    tip_decision_for(shell, |shell| {
        completion_install::is_installed_for_tip(shell)
    })
}

/// Print the completion tip once when owed; `defer` leaves it unconsumed.
pub fn maybe_show_completion_tip(defer: bool) {
    if completion_tip_suppressed_by_env() {
        return;
    }
    let Some(path) = current_config_path() else {
        return;
    };
    let Some(raw) = read_raw_config(&path) else {
        return;
    };
    if raw.get("completionTipSeen") == Some(&Json::Bool(true)) {
        return;
    }
    if defer {
        return;
    }
    let decision = decide_completion_tip();
    if mark_config_flag(&path, "completionTipSeen").is_err() {
        return;
    }
    if decision == TipDecision::Show {
        eprintln!("\n{COMPLETION_TIP_MESSAGE}");
    }
}

fn standalone_tip_gates(
    standalone: bool,
    ci: bool,
    seen: bool,
    scope: Option<&str>,
    silent: bool,
) -> bool {
    !ci && !standalone && !seen && !silent && scope == Some("global")
}

fn maybe_show_standalone_tip_inner(standalone: bool, scope: Option<&str>, silent: bool) {
    let ci = environment_string("CI");
    if telemetry::is_ci_environment(ci.as_deref()) || standalone {
        return;
    }
    let Some(path) = current_config_path() else {
        return;
    };
    let Some(raw) = read_raw_config(&path) else {
        return;
    };
    let seen = raw.get("standaloneTipSeen") == Some(&Json::Bool(true));
    if !standalone_tip_gates(false, false, seen, scope, silent) {
        return;
    }
    if mark_config_flag(&path, "standaloneTipSeen").is_ok() {
        eprintln!("\n{STANDALONE_TIP_MESSAGE}");
    }
}

/// Standalone tip helper. Engine compat mapping is standalone, so CLI output
/// and config writes are always suppressed (I18-D-06).
pub fn maybe_show_standalone_tip(silent: bool) {
    maybe_show_standalone_tip_inner(true, Some("standalone"), silent);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tip_decisions_follow_pinned_gates() {
        assert_eq!(tip_decision_for(None, |_| Ok(false)), TipDecision::Retire);
        assert_eq!(
            tip_decision_for(Some("zsh"), |_| Err(())),
            TipDecision::Show
        );
        assert_eq!(
            tip_decision_for(Some("zsh"), |_| Ok(true)),
            TipDecision::Retire
        );
        assert_eq!(
            tip_decision_for(Some("zsh"), |_| Ok(false)),
            TipDecision::Show
        );
    }

    #[test]
    fn standalone_gates_match_pinned_predicate() {
        assert!(standalone_tip_gates(
            false,
            false,
            false,
            Some("global"),
            false
        ));
        assert!(!standalone_tip_gates(
            true,
            false,
            false,
            Some("global"),
            false
        ));
        assert!(!standalone_tip_gates(
            false,
            true,
            false,
            Some("global"),
            false
        ));
        assert!(!standalone_tip_gates(
            false,
            false,
            true,
            Some("global"),
            false
        ));
        assert!(!standalone_tip_gates(
            false,
            false,
            false,
            Some("project"),
            false
        ));
        assert!(!standalone_tip_gates(
            false,
            false,
            false,
            Some("global"),
            true
        ));
    }
}
