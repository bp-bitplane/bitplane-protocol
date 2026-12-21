//! Protocol v1 of the bitplane stack (ADR 0021, ADR 0024): wire types and
//! frame codecs, no logic.

pub mod agent;
pub mod error;
pub mod frame;
pub mod fs;
pub mod gateway;
pub mod git;
pub mod hello;
pub mod job;
pub mod method;
mod open_enum;
pub mod plane;
pub mod rpc;
pub mod session;
pub mod settings;
pub mod subcommand;

pub use error::{ErrorCode, ErrorData, RpcError};
pub use frame::{Frame, FrameError, Kind, decode_envelope};
pub use hello::{
    Capability, ClientInfo, DaemonInfo, DaemonShutdownParams, HelloParams, HelloResult,
    MIN_PROTOCOL_VERSION, PROTOCOL_VERSION,
};
pub use method::Method;
pub use rpc::{Empty, Id, Message, Notification, Request, Response};
