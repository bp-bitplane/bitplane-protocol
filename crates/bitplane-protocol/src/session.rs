//! The `session` module's methods and events: sessions, and attachments to them.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::ErrorCode;
use crate::agent::{AgentKind, AgentSessionId};

/// A stable opaque string (a UUID), also the shell's `BITPLANE_SESSION_ID`.
pub type SessionId = String;

/// Unique on its connection; SNAPSHOT, OUTPUT and INPUT frames carry it.
pub type AttachmentId = u32;

/// One process on the host with its own PTY, outliving every client.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub struct Session {
    pub id: SessionId,
    /// Creation order on this host.
    pub seq: u32,
    /// Unix milliseconds: when the session's agent last finished a turn, else when
    /// the session was created. `0` from a daemon that predates it.
    #[serde(default)]
    #[cfg_attr(feature = "specta", specta(type = specta_typescript::Number))]
    pub last_active_at: u64,
    /// The session root: the directory the shell starts in.
    pub root: String,
    /// Opaque to the daemon: stored, exported as `BITPLANE_PLANE_ID`, returned.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub plane: Option<String>,
    /// The user's name for the session, set by `session.rename`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// The title the program set (OSC 0/2), kept apart from `name`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    /// The name of the terminal's foreground process: the shell when idle,
    /// absent while no shell runs.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub foreground: Option<String>,
    pub status: SessionStatus,
    /// Set on an agent terminal, whose process is the agent itself, not a shell.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub agent: Option<SessionAgent>,
    /// The root no longer exists; a running shell keeps running, and
    /// `session.restart` gets `ROOT_GONE` until it is back.
    #[serde(default)]
    pub root_gone: bool,
    /// The PTY size, set by the latest active attachment.
    pub size: Size,
    /// How many attachments the session has, across all clients.
    pub attachments: u32,
}

/// Whether the session's process runs.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[serde(tag = "state", rename_all = "camelCase")]
pub enum SessionStatus {
    Running,
    Exited {
        code: i32,
    },
    /// The shell could not be started.
    SpawnFailed {
        error: String,
    },
    /// Any state this build does not know, from a newer peer.
    Unknown,
}

crate::open_enum::deserialize_tagged_as_unknown!(
    SessionStatus,
    "state",
    [Running, Exited { code: i32 }, SpawnFailed { error: String }]
);

/// A terminal size in character cells.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
pub struct Size {
    pub cols: u16,
    pub rows: u16,
}

/// What an agent terminal runs.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub struct SessionAgent {
    pub kind: AgentKind,
    /// The agent link: the agent session `session.restart` resumes. Absent
    /// when a restart starts the agent fresh.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub agent_session: Option<AgentSessionId>,
}

/// `session.open`: `root` must be an existing directory. `env` is set on top
/// of the daemon's login-shell environment. Without `agent` the session runs
/// the login shell; with it, it is an agent terminal.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
pub struct SessionOpenParams {
    pub root: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub env: Option<BTreeMap<String, String>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub plane: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub agent: Option<SessionOpenAgent>,
}

/// The agent an agent terminal launches. `resume` continues that agent
/// session; one live elsewhere gets `AGENT_LIVE`. The agent starts in `cwd`,
/// which may lie outside the root; without it, a resumed agent session
/// starts where the daemon knows it ran, else in the root. A `cwd` that is
/// not a directory makes the session `spawnFailed { error }` with its agent
/// link kept, so `session.restart` works once the directory is back.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
pub struct SessionOpenAgent {
    pub kind: AgentKind,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub resume: Option<AgentSessionId>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cwd: Option<String>,
}

/// The result of `session.open`, and the `session.changed` event.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
pub struct SessionResult {
    pub session: Session,
}

/// The reply to `session.list`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
pub struct SessionListResult {
    pub sessions: Vec<Session>,
}

/// Names one session: the params of `session.close`, `session.restart` and
/// `session.busy`, and the `session.removed` event.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
pub struct SessionRef {
    pub session: SessionId,
}

/// `session.rename`: no `name` clears it. Replies with [`SessionResult`].
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
pub struct SessionRenameParams {
    pub session: SessionId,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
}

/// The result of `session.busy`: busy when the terminal's foreground process
/// is not the shell, and then that process's name.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub struct SessionBusyResult {
    pub busy: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub process_name: Option<String>,
}

/// `session.attachment.open`: the reply comes first, then exactly one
/// SNAPSHOT frame, then OUTPUT frames from the snapshot's offset.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub struct AttachmentOpenParams {
    pub session: SessionId,
    /// The size this attachment draws at.
    pub cols: u16,
    pub rows: u16,
    /// Its INPUT gets `READ_ONLY` instead of reaching the shell.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub read_only: bool,
    /// It never sets the session's size, even when it is the latest active.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub ignore_size: bool,
}

/// The reply to `session.attachment.open`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
pub struct AttachmentOpenResult {
    pub attachment: AttachmentId,
    pub session: Session,
}

/// `session.attachment.resize`: the size this attachment draws at.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
pub struct AttachmentResizeParams {
    pub attachment: AttachmentId,
    pub cols: u16,
    pub rows: u16,
}

/// Names one attachment: the params of `session.attachment.close`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
pub struct AttachmentRef {
    pub attachment: AttachmentId,
}

/// The client notification `session.attachment.ack`: `bytes` is the
/// cumulative count of SNAPSHOT and OUTPUT data the client has drawn on this
/// attachment. The daemon keeps at most 128 KiB unacknowledged.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
pub struct AttachmentAckParams {
    pub attachment: AttachmentId,
    #[cfg_attr(feature = "specta", specta(type = specta_typescript::Number))]
    pub bytes: u64,
}

/// The event `session.attachment.error`: INPUT frames have no reply, so
/// their errors come back here.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
pub struct AttachmentError {
    pub attachment: AttachmentId,
    pub code: ErrorCode,
    pub message: String,
}
