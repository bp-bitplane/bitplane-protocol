//! The JSON lines sessiond's host-side subcommands print on stdout, read by
//! the gateway.

use serde::{Deserialize, Serialize};

/// `bitplane-sessiond version`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VersionLine {
    pub name: String,
    pub version: String,
    pub protocol_version: u32,
    pub min_protocol_version: u32,
}

/// `bitplane-sessiond status --instance <name>`, for the running daemon.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StatusLine {
    pub sessions: u32,
    pub busy_agents: u32,
}
