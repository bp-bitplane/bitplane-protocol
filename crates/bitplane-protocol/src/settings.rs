//! The root's `settings.get` / `settings.set`: the host's
//! `~/.config/bitplane/sessiond/settings.toml`, read by the daemon at
//! startup only. Writes are per-key patches that keep the file's comments.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use serde_json::Value;

/// The reply to `settings.get` and `settings.set`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub struct Settings {
    pub path: String,
    /// A hash of the file's bytes; `null` while the file is missing.
    pub revision: Option<String>,
    pub file: SettingsFile,
    /// What this daemon instance started with.
    pub loaded: SettingsLoaded,
    /// The file differs from what this instance loaded.
    pub pending_restart: bool,
    /// What is running.
    pub effective: Resolved,
    /// The file now, resolved against this instance's login-shell capture.
    /// Its `capture.status` is the capture it was resolved against, not a
    /// prediction of the next start's.
    pub next: NextSettings,
}

/// The file as it is now, saved edits not yet in effect included.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
pub struct SettingsFile {
    pub status: FileStatus,
    /// The TOML document as JSON; `null` unless the file parses.
    #[cfg_attr(feature = "specta", specta(type = Option<specta_typescript::Unknown>))]
    pub document: Option<Value>,
}

/// The file as this daemon instance loaded it at startup.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
pub struct SettingsLoaded {
    pub revision: Option<String>,
    pub status: FileStatus,
    pub warnings: Vec<SettingsWarning>,
}

/// `invalid`, `unreadable` and `newerVersion` mean the daemon loads no settings and
/// `settings.set` refuses to write.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub enum FileStatus {
    Ok,
    Missing,
    /// Not valid TOML; `line` and `col` are 1-based.
    Invalid {
        message: String,
        line: u32,
        col: u32,
    },
    /// The file exists but couldn't be read, e.g. permission denied.
    Unreadable {
        message: String,
    },
    /// Written for a daemon that knows a newer `version`.
    NewerVersion {
        version: u32,
    },
    /// Any status this build does not know, from a newer peer.
    Unknown,
}

impl<'de> Deserialize<'de> for FileStatus {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        #[derive(Deserialize)]
        #[serde(rename_all = "camelCase")]
        enum Known {
            Ok,
            Missing,
            Invalid {
                message: String,
                line: u32,
                col: u32,
            },
            Unreadable {
                message: String,
            },
            NewerVersion {
                version: u32,
            },
        }
        let value = Value::deserialize(deserializer)?;
        if !is_known_tag(
            &value,
            &["ok", "missing"],
            &["invalid", "unreadable", "newerVersion"],
        ) {
            return Ok(FileStatus::Unknown);
        }
        Ok(
            match Known::deserialize(value).map_err(serde::de::Error::custom)? {
                Known::Ok => FileStatus::Ok,
                Known::Missing => FileStatus::Missing,
                Known::Invalid { message, line, col } => FileStatus::Invalid { message, line, col },
                Known::Unreadable { message } => FileStatus::Unreadable { message },
                Known::NewerVersion { version } => FileStatus::NewerVersion { version },
            },
        )
    }
}

/// Settings with defaults applied and `${VAR}` expanded.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub struct Resolved {
    /// Only the variables the file names; `null` is unset.
    pub env: BTreeMap<String, Option<String>>,
    pub agent_claude_env: BTreeMap<String, Option<String>>,
    pub claude_command: ClaudeCommand,
    pub shell: Shell,
    pub capture: Capture,
}

/// What the next daemon start would run, and the file's warnings.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub struct NextSettings {
    #[serde(flatten)]
    pub resolved: Resolved,
    pub warnings: Vec<SettingsWarning>,
}

impl std::ops::Deref for NextSettings {
    type Target = Resolved;
    fn deref(&self) -> &Resolved {
        &self.resolved
    }
}

/// `path` is `null` when no `claude` was found.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
pub struct ClaudeCommand {
    pub path: Option<String>,
    pub source: ClaudeCommandSource,
}

/// Where the `claude` command came from.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub enum ClaudeCommandSource {
    /// `[agent.claude] command`.
    Setting,
    /// The first `claude` on the Claude-terminal `PATH`.
    Path,
    Unknown,
}

crate::open_enum::deserialize_as_unknown!(ClaudeCommandSource, [Setting, Path]);

/// The login shell a session runs unless it is an agent terminal.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
pub struct Shell {
    pub path: String,
    pub source: ShellSource,
}

/// Where the shell came from.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub enum ShellSource {
    /// `[terminal] shell`.
    Setting,
    /// `$SHELL`, the account database, then `/bin/sh`.
    Fallback,
    Unknown,
}

crate::open_enum::deserialize_as_unknown!(ShellSource, [Setting, Fallback]);

/// Capturing the login shell's environment, the base layer of every session's environment.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub struct Capture {
    pub enabled: bool,
    pub timeout_secs: u32,
    pub status: CaptureStatus,
}

/// `failed`: the daemon's own environment is the base layer instead.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub enum CaptureStatus {
    Ok,
    Disabled,
    Failed(String),
    Unknown,
}

impl<'de> Deserialize<'de> for CaptureStatus {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        #[derive(Deserialize)]
        #[serde(rename_all = "camelCase")]
        enum Known {
            Ok,
            Disabled,
            Failed(String),
        }
        let value = Value::deserialize(deserializer)?;
        if !is_known_tag(&value, &["ok", "disabled"], &["failed"]) {
            return Ok(CaptureStatus::Unknown);
        }
        Ok(
            match Known::deserialize(value).map_err(serde::de::Error::custom)? {
                Known::Ok => CaptureStatus::Ok,
                Known::Disabled => CaptureStatus::Disabled,
                Known::Failed(reason) => CaptureStatus::Failed(reason),
            },
        )
    }
}

/// A problem with one entry; the rest of the file still applies.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
pub struct SettingsWarning {
    pub path: Vec<String>,
    pub kind: WarningKind,
    pub message: String,
}

/// What is wrong with a settings entry.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub enum WarningKind {
    /// `${VAR}` names a variable the layer below doesn't define.
    UndefinedVariable,
    /// A malformed `${…}`; the entry is ignored.
    BadExpansion,
    /// A variable the daemon sets itself; the entry is ignored.
    ProtectedVariable,
    /// A value of the wrong type or out of range; the default applies.
    InvalidValue,
    /// `[agent.claude] command` is relative, missing or not executable.
    BadCommand,
    /// `[terminal] shell` is relative, missing or not executable.
    BadShell,
    /// A key this daemon doesn't know; ignored.
    UnknownKey,
    Unknown,
}

crate::open_enum::deserialize_as_unknown!(
    WarningKind,
    [
        UndefinedVariable,
        BadExpansion,
        ProtectedVariable,
        InvalidValue,
        BadCommand,
        BadShell,
        UnknownKey,
    ]
);

/// `settings.set`: `ops` apply all or none. `revision` is the one the client
/// last read (`null` for a missing file); a mismatch is `SETTINGS_CHANGED`.
/// A write that would leave the file unloadable, or any write to an
/// `invalid` / `newerVersion` file, is `INVALID_PARAMS` with `SETTINGS_INVALID`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
pub struct SettingsSetParams {
    pub revision: Option<String>,
    pub ops: Vec<SettingsOp>,
}

/// One edit; `path` is the TOML key path, such as `["terminal", "shell"]`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[serde(tag = "op", rename_all = "camelCase")]
pub enum SettingsOp {
    Set {
        path: Vec<String>,
        value: SettingValue,
    },
    Remove {
        path: Vec<String>,
    },
}

/// In `[env]` and `[agent.claude.env]`, `false` unsets the variable.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[serde(untagged)]
pub enum SettingValue {
    String(String),
    Boolean(bool),
    Integer(i32),
}

/// `hello`'s settings: enough to badge a host without `settings.get`.
/// `warnings` counts the loaded file's.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub struct SettingsSummary {
    /// The file was not loaded: invalid TOML or a newer `version`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub capture_error: Option<String>,
    pub warnings: u32,
}

fn is_known_tag(value: &Value, units: &[&str], objects: &[&str]) -> bool {
    match value {
        Value::String(tag) => units.contains(&tag.as_str()),
        Value::Object(map) => {
            map.len() == 1 && map.keys().all(|key| objects.contains(&key.as_str()))
        }
        _ => false,
    }
}
