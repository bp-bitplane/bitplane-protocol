use serde::{Deserialize, Serialize};
use serde_json::Value;

pub const PROTOCOL_VERSION: u32 = 1;
pub const MIN_PROTOCOL_VERSION: u32 = 1;

/// `protocolVersion` is the newest version the client speaks,
/// `minProtocolVersion` the oldest.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub struct HelloParams {
    pub protocol_version: u32,
    pub min_protocol_version: u32,
    pub client: ClientInfo,
}

/// The client's name and version, for display and for jobs' `startedBy`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
pub struct ClientInfo {
    pub name: String,
    pub version: String,
}

/// `protocolVersion` is the version both ends speak from here on.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub struct HelloResult {
    pub protocol_version: u32,
    pub daemon: DaemonInfo,
    pub capabilities: Vec<Capability>,
    #[serde(default)]
    pub settings: crate::settings::SettingsSummary,
}

/// `instance` is random per daemon process, so a reconnecting client can
/// tell a dropped connection from a restarted daemon.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
pub struct DaemonInfo {
    pub name: String,
    pub version: String,
    pub instance: String,
    /// Identifies the daemon's build, which `version` doesn't: a client that
    /// ships a daemon compares it to tell an older build still running.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub build: Option<String>,
}

/// `restore: false` hangs up every session and forgets it; `true` leaves
/// them for the next daemon instance to restore (ADR 0027).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
pub struct DaemonShutdownParams {
    pub restore: bool,
}

/// One module of the daemon and whether this host can serve it; `reason`
/// names the fix when it cannot. `info` is the module's own: `plane`'s is a
/// [`PlaneInfo`](crate::plane::PlaneInfo).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
pub struct Capability {
    pub module: String,
    pub available: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "specta", specta(type = Option<specta_typescript::Unknown>))]
    pub info: Option<Value>,
}

/// The newest version inside both ranges, if any: compatibility is the
/// ranges overlapping.
pub fn negotiate(client: &HelloParams, daemon_min: u32, daemon_max: u32) -> Option<u32> {
    overlap(
        (client.min_protocol_version, client.protocol_version),
        (daemon_min, daemon_max),
    )
}

/// The newest version inside both `(min, max)` ranges, if any.
pub fn overlap(a: (u32, u32), b: (u32, u32)) -> Option<u32> {
    let version = a.1.min(b.1);
    (version >= a.0.max(b.0)).then_some(version)
}
