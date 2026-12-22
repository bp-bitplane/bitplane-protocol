//! The gateway connection (`/ws`): `gateway.*` only. Host connections
//! (`/ws/hosts/<id>`) carry the daemon protocol unchanged.

use serde::{Deserialize, Serialize};

use crate::ClientInfo;

/// `gateway.hello`, the first request on a gateway connection. The ranges
/// are the same protocol versions the daemon `hello` negotiates.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub struct GatewayHelloParams {
    pub protocol_version: u32,
    pub min_protocol_version: u32,
    pub client: ClientInfo,
}

/// `daemonVersion` is the daemon version the gateway embeds for its
/// gateway-run hosts.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub struct GatewayHelloResult {
    pub protocol_version: u32,
    pub gateway: GatewayInfo,
    pub daemon_version: String,
}

/// `instance` is random per gateway process.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
pub struct GatewayInfo {
    pub name: String,
    pub version: String,
    pub instance: String,
    pub mode: GatewayMode,
}

/// Who started the gateway, which decides when it exits.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub enum GatewayMode {
    /// Started by cc; exits a while after its last client.
    OnDemand,
    /// Run by the user; runs until stopped.
    Explicit,
    /// Any mode this build does not know, from a newer peer.
    Unknown,
}

crate::open_enum::deserialize_as_unknown!(GatewayMode, [OnDemand, Explicit]);

/// The reply to `gateway.hosts.watch` and every `gateway.hosts.changed`:
/// always the whole host list.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub struct GatewayHosts {
    pub hosts: Vec<GatewayHost>,
    /// The config file holds changes the running gateway doesn't use yet. Absent from gateways
    /// that can't save changes.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pending_restart: Option<bool>,
}

/// One host the gateway relays to, at `/ws/hosts/<id>`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
pub struct GatewayHost {
    pub id: String,
    pub run: HostRun,
    pub transport: HostTransport,
    pub status: HostStatus,
    /// The icon the host's config names for it; clients pick a default when absent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub icon: Option<String>,
    /// The icon saved to the config file, while it differs from `icon`; `""` when it was removed.
    #[serde(default, rename = "savedIcon", skip_serializing_if = "Option::is_none")]
    pub saved_icon: Option<String>,
}

/// Who starts the host's daemon.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub enum HostRun {
    /// The gateway unpacks, starts, restarts and updates it.
    Gateway,
    /// The user does; the gateway only connects.
    User,
    /// Any value this build does not know, from a newer peer.
    Unknown,
}

crate::open_enum::deserialize_as_unknown!(HostRun, [Gateway, User]);

/// How the gateway reaches the host's daemon.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub enum HostTransport {
    /// A local instance on the gateway's own machine.
    Local,
    /// System `ssh`.
    System,
    /// Any value this build does not know, from a newer peer.
    Unknown,
}

crate::open_enum::deserialize_as_unknown!(HostTransport, [Local, System]);

/// The gateway's link to the host's daemon.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[serde(tag = "state", rename_all = "camelCase")]
pub enum HostStatus {
    /// No host connection; the last one ended cleanly.
    Idle,
    /// A bridge is not live yet, unpacking the local binary included.
    Connecting,
    Restarting,
    /// At least one host connection is live.
    Ready,
    /// Cleared by the next success.
    Error {
        phase: HostErrorPhase,
        message: String,
    },
    /// Any state this build does not know, from a newer peer.
    Unknown,
}

crate::open_enum::deserialize_tagged_as_unknown!(
    HostStatus,
    "state",
    [
        Idle,
        Connecting,
        Restarting,
        Ready,
        Error {
            phase: HostErrorPhase,
            message: String
        }
    ]
);

/// Where reaching the host failed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub enum HostErrorPhase {
    /// `ssh` failed; the message is its stderr.
    Ssh,
    /// The host answered but no compatible daemon could be bridged.
    Bridge,
    /// The gateway could not unpack or check its local daemon.
    Install,
    /// A restart's shutdown did not finish in time.
    Shutdown,
    /// The local instance is already running outside this gateway.
    Owned,
    /// Any phase this build does not know, from a newer peer.
    Unknown,
}

crate::open_enum::deserialize_as_unknown!(HostErrorPhase, [Ssh, Bridge, Install, Shutdown, Owned]);

/// `gateway.hosts.restart`: gateway-run hosts only. `update` starts the
/// gateway's daemon version instead of the running one.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
pub struct GatewayHostsRestartParams {
    pub id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub update: Option<bool>,
}

/// `gateway.hosts.setIcon`: `None` removes the host's icon, leaving the client's default.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
pub struct GatewayHostsSetIconParams {
    pub id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub icon: Option<String>,
}

/// WebSocket close codes on a host connection.
pub mod close {
    /// The upstream ended after it was live.
    pub const UPSTREAM_ENDED: u16 = 4000;
    /// The upstream could not be opened; the reason carries the message.
    pub const CONNECT_FAILED: u16 = 4001;
    pub const GATEWAY_SHUTTING_DOWN: u16 = 4003;
    pub const DAEMON_RESTART: u16 = 4004;
}
