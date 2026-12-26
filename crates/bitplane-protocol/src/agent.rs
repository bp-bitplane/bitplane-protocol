//! The `agent` module's method and events: the coding agents running in
//! agent terminals or run by another module, of every kind.

use serde::{Deserialize, Serialize};

use crate::session::SessionId;

/// The agent's own session id, as the agent reports it.
pub type AgentSessionId = String;

/// An agent kind, such as `claude`; open, so a newer daemon's kinds pass through.
pub type AgentKind = String;

/// A coding agent session the daemon tracks, live or resumable.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub struct Agent {
    pub kind: AgentKind,
    pub agent_session: AgentSessionId,
    /// The session the agent runs in; `null` when it runs in no terminal, or once
    /// that session is closed. Only `state` says whether the agent has exited.
    pub session: Option<SessionId>,
    /// Set while a module has the agent open, in no terminal.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub run_by: Option<AgentRunBy>,
    /// Where the agent session ran; resuming it without a `cwd` starts it there again.
    pub cwd: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    pub state: AgentState,
    /// Why the last turn failed; cleared by the next prompt. Polling never reports it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_error: Option<AgentError>,
    pub tracking: Tracking,
}

/// The module that runs an agent in no terminal.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
pub struct AgentRunBy {
    /// The module's name, as in the capabilities of `hello`.
    pub module: String,
    /// The agent's id in that module, not its `agentSession`.
    pub id: String,
}

/// A turn that ended on an API error.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
pub struct AgentError {
    /// The agent's own error type, such as `rate_limit`; each kind has its own set.
    pub error: String,
    /// What the agent showed the user, when it said.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,
}

/// What the agent is doing; `tracking` says who reports it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum AgentState {
    Idle,
    /// A turn is running.
    Busy,
    Waiting {
        reason: WaitingReason,
    },
    /// The agent was launched resuming it and has not reported its start yet.
    Resuming,
    Exited,
    /// Any state this build does not know, from a newer peer.
    Unknown,
}

crate::open_enum::deserialize_tagged_as_unknown!(
    AgentState,
    "kind",
    [
        Idle,
        Busy,
        Waiting {
            reason: WaitingReason
        },
        Resuming,
        Exited
    ]
);

/// What a `waiting` agent needs from the user.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub enum WaitingReason {
    Permission,
    Input,
    Other,
    /// Any reason this build does not know, from a newer peer.
    Unknown,
}

crate::open_enum::deserialize_as_unknown!(WaitingReason, [Permission, Input, Other]);

/// Where the agent's state comes from: its hooks, only polling the agent
/// when its hooks did not load, or the module that runs it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub enum Tracking {
    Hooks,
    Poll,
    /// Reported by the module in `runBy`.
    Module,
    /// Any mode this build does not know, from a newer peer.
    Unknown,
}

crate::open_enum::deserialize_as_unknown!(Tracking, [Hooks, Poll, Module]);

/// The reply to `agent.list`: every agent kind with its availability, and every agent.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
pub struct AgentListResult {
    pub kinds: Vec<AgentKindStatus>,
    pub agents: Vec<Agent>,
}

/// Whether an agent terminal of `kind` can be launched on this host, and
/// why not; also the `agent.kind.changed` event.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
pub struct AgentKindStatus {
    pub kind: AgentKind,
    pub available: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
}

/// The `agent.changed` event.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
pub struct AgentResult {
    pub agent: Agent,
}

/// Names one agent: the `agent.removed` event.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub struct AgentRef {
    pub agent_session: AgentSessionId,
}
