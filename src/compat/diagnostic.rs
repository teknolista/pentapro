//! Typed diagnostics shared by the I4 store, workset and root surfaces.
//!
//! Codes and targets are stable identifiers from the I4 behavior matrix; the
//! message and fix carry the user-facing detail. Later slices render these as
//! JSON `status` entries or `Error:`/`Fix:` lines.

use serde::Serialize;
use std::{fmt, io, path::Path};

/// POSIX-style code for an I/O failure, matching the pinned upstream's
/// `error.code` values instead of Rust's `ErrorKind` debug names.
pub fn io_error_code(error: &io::Error) -> String {
    match error.kind() {
        io::ErrorKind::PermissionDenied => "EACCES".to_owned(),
        io::ErrorKind::NotFound => "ENOENT".to_owned(),
        io::ErrorKind::AlreadyExists => "EEXIST".to_owned(),
        _ => error
            .raw_os_error()
            .map(|code| format!("OS{code}"))
            .unwrap_or_else(|| format!("{:?}", error.kind())),
    }
}

/// Node-style filesystem failure text for cross-command fallback diagnostics.
pub fn node_style_io_message(error: &io::Error, action: &str, path: &Path) -> String {
    let code = match error.kind() {
        io::ErrorKind::NotFound => "ENOENT",
        io::ErrorKind::PermissionDenied => "EACCES",
        io::ErrorKind::IsADirectory => "EISDIR",
        _ => "EIO",
    };
    match code {
        "EACCES" => format!("EACCES: permission denied, {action} '{}'", path.display()),
        "ENOENT" => format!(
            "ENOENT: no such file or directory, {action} '{}'",
            path.display()
        ),
        "EISDIR" => "EISDIR: illegal operation on a directory, read".to_owned(),
        _ => format!("{code}: {}: '{}'", error, path.display()),
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Severity {
    Error,
    Warning,
    Info,
}

/// A rendered status entry. Root and store surfaces share this envelope:
/// failure JSON carries these in `status`, human output renders `Error:`/
/// `Fix:` (or the compat `✖ Error:` form).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Diagnostic {
    pub severity: Severity,
    pub code: &'static str,
    pub message: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub target: Option<&'static str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fix: Option<String>,
}

impl Diagnostic {
    pub fn error(
        code: &'static str,
        target: Option<&'static str>,
        message: impl Into<String>,
        fix: Option<String>,
    ) -> Self {
        Self {
            severity: Severity::Error,
            code,
            message: message.into(),
            target,
            fix,
        }
    }

    pub fn warning(
        code: &'static str,
        target: Option<&'static str>,
        message: impl Into<String>,
        fix: Option<String>,
    ) -> Self {
        Self {
            severity: Severity::Warning,
            code,
            message: message.into(),
            target,
            fix,
        }
    }

    #[allow(dead_code)]
    pub fn info(code: &'static str, message: impl Into<String>) -> Self {
        Self {
            severity: Severity::Info,
            code,
            message: message.into(),
            target: None,
            fix: None,
        }
    }

    pub fn from_model(error: &ModelError) -> Self {
        if error.code == "store_registry_io" {
            return Self::error("store_error", None, error.message.clone(), None);
        }
        Self::error(
            error.code,
            Some(error.target),
            error.message.clone(),
            Some(error.fix.clone()),
        )
    }
}

/// Ordered JSON status entry shared by compatibility error payloads.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct StatusEntry {
    pub severity: &'static str,
    pub code: String,
    pub message: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub target: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fix: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub recovery: Option<&'static str>,
}

impl StatusEntry {
    pub fn error(
        code: impl Into<String>,
        message: impl Into<String>,
        target: Option<String>,
        fix: Option<String>,
        recovery: Option<&'static str>,
    ) -> Self {
        Self {
            severity: "error",
            code: code.into(),
            message: message.into(),
            target,
            fix,
            recovery,
        }
    }

    pub fn warning(
        code: impl Into<String>,
        message: impl Into<String>,
        target: Option<String>,
        fix: Option<String>,
    ) -> Self {
        Self {
            severity: "warning",
            code: code.into(),
            message: message.into(),
            target,
            fix,
            recovery: None,
        }
    }

    pub fn from_diagnostic(diagnostic: &Diagnostic) -> Self {
        let severity = match diagnostic.severity {
            Severity::Error => "error",
            Severity::Warning => "warning",
            Severity::Info => "info",
        };
        Self {
            severity,
            code: diagnostic.code.to_owned(),
            message: diagnostic.message.clone(),
            target: diagnostic.target.map(str::to_owned),
            fix: diagnostic.fix.clone(),
            recovery: None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct StatusPayload {
    pub status: Vec<StatusEntry>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ModelError {
    pub code: &'static str,
    pub target: &'static str,
    pub message: String,
    pub fix: String,
}

impl ModelError {
    pub fn new(
        code: &'static str,
        target: &'static str,
        message: impl Into<String>,
        fix: impl Into<String>,
    ) -> Self {
        Self {
            code,
            target,
            message: message.into(),
            fix: fix.into(),
        }
    }
}

impl fmt::Display for ModelError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.message)
    }
}

impl std::error::Error for ModelError {}
