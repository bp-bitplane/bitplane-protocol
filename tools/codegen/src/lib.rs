//! Generates the committed artifacts: TS types, the JSON Schema
//! record of wire changes, Effect schemas decoding it, and the method
//! manifest the docs site renders.

mod effect;

use bitplane_protocol::{
    Capability, ClientInfo, DaemonInfo, DaemonShutdownParams, Empty, ErrorCode, ErrorData,
    HelloParams, HelloResult, Id, Notification, Request, Response, RpcError,
    agent::{
        Agent, AgentError, AgentKindStatus, AgentListResult, AgentRef, AgentResult, AgentRunBy,
        AgentState, Tracking, WaitingReason,
    },
    fs::{
        Blob, FsChanged, FsEntry, FsEntryKind, FsListResult, FsPathParams, FsReadParams,
        WatchParams,
    },
    gateway::{
        GatewayHelloParams, GatewayHelloResult, GatewayHost, GatewayHosts,
        GatewayHostsRestartParams, GatewayHostsSetIconParams, GatewayInfo, GatewayMode,
        HostErrorPhase, HostRun, HostStatus, HostTransport,
    },
    git::{
        GitChange, GitChangeKind, GitHead, GitRepo, GitRev, GitShowParams, GitStatus,
        GitStatusParams, GitStatusResult, GitTracking,
    },
    job::{
        Job, JobChanged, JobClient, JobKind, JobListResult, JobLog, JobPhase, JobRef, JobStatus,
        JobWatchParams,
    },
    plane::{
        BpVersion, PlaneCreateDetail, PlaneCreateDraftParams, PlaneCreateParams, PlaneCreateResult,
        PlaneDispatchParams, PlaneDispatchResult, PlaneInfo, PlaneKind, PlaneListError,
        PlaneMember, PlaneProjectsResult, PlaneRow, PlanesModel, Project,
    },
    rpc::Outcome,
    session::{
        AttachmentAckParams, AttachmentError, AttachmentOpenParams, AttachmentOpenResult,
        AttachmentRef, AttachmentResizeParams, Session, SessionAgent, SessionBusyResult,
        SessionListResult, SessionOpenAgent, SessionOpenParams, SessionRef, SessionRenameParams,
        SessionResult, SessionStatus, Size,
    },
    settings::{
        Capture, CaptureStatus, ClaudeCommand, ClaudeCommandSource, FileStatus, NextSettings,
        Resolved, SettingValue, Settings, SettingsFile, SettingsLoaded, SettingsOp,
        SettingsSetParams, SettingsSummary, SettingsWarning, Shell, ShellSource, WarningKind,
    },
};

pub const TYPESCRIPT_PATH: &str = "ts/src/generated.ts";
pub const JSON_SCHEMA_PATH: &str = "schema/protocol.schema.json";
pub const METHODS_PATH: &str = "schema/methods.json";
pub const EFFECT_SCHEMA_PATH: &str = "ts/src/schema.ts";
pub const EFFECT_SCHEMA_CHECK_PATH: &str = "ts/src/schema.check.ts";

pub fn typescript() -> String {
    let types = specta::Types::default()
        .register::<Id>()
        .register::<Request>()
        .register::<Notification>()
        .register::<Response>()
        .register::<Outcome>()
        .register::<Empty>()
        .register::<RpcError>()
        .register::<ErrorData>()
        .register::<ErrorCode>()
        .register::<HelloParams>()
        .register::<ClientInfo>()
        .register::<HelloResult>()
        .register::<DaemonInfo>()
        .register::<Capability>()
        .register::<DaemonShutdownParams>()
        .register::<GatewayHelloParams>()
        .register::<GatewayHelloResult>()
        .register::<GatewayInfo>()
        .register::<GatewayMode>()
        .register::<GatewayHosts>()
        .register::<GatewayHost>()
        .register::<GatewayHostsRestartParams>()
        .register::<GatewayHostsSetIconParams>()
        .register::<HostTransport>()
        .register::<HostRun>()
        .register::<HostStatus>()
        .register::<HostErrorPhase>()
        .register::<Settings>()
        .register::<SettingsFile>()
        .register::<SettingsLoaded>()
        .register::<FileStatus>()
        .register::<Resolved>()
        .register::<NextSettings>()
        .register::<ClaudeCommand>()
        .register::<ClaudeCommandSource>()
        .register::<Shell>()
        .register::<ShellSource>()
        .register::<Capture>()
        .register::<CaptureStatus>()
        .register::<SettingsWarning>()
        .register::<WarningKind>()
        .register::<SettingsSetParams>()
        .register::<SettingsOp>()
        .register::<SettingValue>()
        .register::<SettingsSummary>()
        .register::<Session>()
        .register::<SessionStatus>()
        .register::<Size>()
        .register::<SessionAgent>()
        .register::<SessionOpenParams>()
        .register::<SessionOpenAgent>()
        .register::<SessionResult>()
        .register::<SessionListResult>()
        .register::<SessionRef>()
        .register::<SessionRenameParams>()
        .register::<SessionBusyResult>()
        .register::<AttachmentOpenParams>()
        .register::<AttachmentOpenResult>()
        .register::<AttachmentResizeParams>()
        .register::<AttachmentRef>()
        .register::<AttachmentAckParams>()
        .register::<AttachmentError>()
        .register::<Agent>()
        .register::<AgentRunBy>()
        .register::<AgentError>()
        .register::<AgentState>()
        .register::<WaitingReason>()
        .register::<Tracking>()
        .register::<AgentListResult>()
        .register::<AgentKindStatus>()
        .register::<AgentResult>()
        .register::<AgentRef>()
        .register::<FsPathParams>()
        .register::<FsListResult>()
        .register::<FsEntry>()
        .register::<FsEntryKind>()
        .register::<FsReadParams>()
        .register::<Blob>()
        .register::<WatchParams>()
        .register::<FsChanged>()
        .register::<GitStatusParams>()
        .register::<GitStatusResult>()
        .register::<GitRepo>()
        .register::<GitStatus>()
        .register::<GitHead>()
        .register::<GitTracking>()
        .register::<GitChange>()
        .register::<GitChangeKind>()
        .register::<GitShowParams>()
        .register::<GitRev>()
        .register::<PlaneInfo>()
        .register::<BpVersion>()
        .register::<PlanesModel>()
        .register::<PlaneListError>()
        .register::<PlaneRow>()
        .register::<PlaneMember>()
        .register::<PlaneKind>()
        .register::<PlaneProjectsResult>()
        .register::<Project>()
        .register::<PlaneCreateDraftParams>()
        .register::<PlaneDispatchParams>()
        .register::<PlaneDispatchResult>()
        .register::<PlaneCreateParams>()
        .register::<PlaneCreateResult>()
        .register::<PlaneCreateDetail>()
        .register::<Job>()
        .register::<JobKind>()
        .register::<JobPhase>()
        .register::<JobStatus>()
        .register::<JobClient>()
        .register::<JobListResult>()
        .register::<JobChanged>()
        .register::<JobRef>()
        .register::<JobWatchParams>()
        .register::<JobLog>();
    specta_typescript::Typescript::default()
        .header("// Generated from the bitplane-protocol crate. Do not edit.")
        .export(&types, specta_serde::PhasesFormat)
        .expect("protocol types export to TypeScript")
}

pub fn json_schema() -> String {
    let mut generator = schemars::SchemaGenerator::default();
    generator.subschema_for::<Request>();
    generator.subschema_for::<Notification>();
    generator.subschema_for::<Response>();
    generator.subschema_for::<HelloParams>();
    generator.subschema_for::<HelloResult>();
    generator.subschema_for::<DaemonShutdownParams>();
    generator.subschema_for::<GatewayHelloParams>();
    generator.subschema_for::<GatewayHelloResult>();
    generator.subschema_for::<GatewayHosts>();
    generator.subschema_for::<GatewayHostsRestartParams>();
    generator.subschema_for::<GatewayHostsSetIconParams>();
    generator.subschema_for::<Settings>();
    generator.subschema_for::<SettingsSetParams>();
    generator.subschema_for::<SessionOpenParams>();
    generator.subschema_for::<SessionResult>();
    generator.subschema_for::<SessionListResult>();
    generator.subschema_for::<SessionRef>();
    generator.subschema_for::<SessionRenameParams>();
    generator.subschema_for::<SessionBusyResult>();
    generator.subschema_for::<AttachmentOpenParams>();
    generator.subschema_for::<AttachmentOpenResult>();
    generator.subschema_for::<AttachmentResizeParams>();
    generator.subschema_for::<AttachmentRef>();
    generator.subschema_for::<AttachmentAckParams>();
    generator.subschema_for::<AttachmentError>();
    generator.subschema_for::<AgentListResult>();
    generator.subschema_for::<AgentResult>();
    generator.subschema_for::<AgentRef>();
    generator.subschema_for::<AgentKindStatus>();
    generator.subschema_for::<FsPathParams>();
    generator.subschema_for::<FsListResult>();
    generator.subschema_for::<FsReadParams>();
    generator.subschema_for::<Blob>();
    generator.subschema_for::<WatchParams>();
    generator.subschema_for::<FsChanged>();
    generator.subschema_for::<GitStatusParams>();
    generator.subschema_for::<GitStatusResult>();
    generator.subschema_for::<GitRepo>();
    generator.subschema_for::<GitShowParams>();
    generator.subschema_for::<PlaneInfo>();
    generator.subschema_for::<PlanesModel>();
    generator.subschema_for::<PlaneProjectsResult>();
    generator.subschema_for::<PlaneCreateDraftParams>();
    generator.subschema_for::<PlaneDispatchParams>();
    generator.subschema_for::<PlaneDispatchResult>();
    generator.subschema_for::<PlaneCreateParams>();
    generator.subschema_for::<PlaneCreateResult>();
    generator.subschema_for::<PlaneCreateDetail>();
    generator.subschema_for::<JobListResult>();
    generator.subschema_for::<JobChanged>();
    generator.subschema_for::<JobRef>();
    generator.subschema_for::<JobWatchParams>();
    generator.subschema_for::<JobLog>();
    bitplane_protocol::method::describe(&mut generator);
    let schema = serde_json::json!({
        "$schema": "https://json-schema.org/draft/2020-12/schema",
        "title": "bitplane protocol",
        "$defs": generator.take_definitions(true),
    });
    serde_json::to_string_pretty(&schema).expect("schema serializes") + "\n"
}

/// Effect schemas for every JSON Schema definition.
pub fn effect_schema() -> String {
    effect::effect_schema(&parsed_json_schema())
}

/// Type-level checks that each Effect schema matches its TS type.
pub fn effect_schema_check() -> String {
    effect::effect_schema_check(&parsed_json_schema(), &typescript())
}

/// Every method with its direction, endpoint, errors, and params and result
/// as `$ref`s into the JSON Schema's `$defs`.
pub fn methods() -> String {
    let mut generator = schemars::SchemaGenerator::default();
    let methods = bitplane_protocol::method::describe(&mut generator);
    let manifest = serde_json::json!({
        "protocolVersion": bitplane_protocol::PROTOCOL_VERSION,
        "minProtocolVersion": bitplane_protocol::MIN_PROTOCOL_VERSION,
        "schema": "protocol.schema.json",
        "methods": methods,
    });
    serde_json::to_string_pretty(&manifest).expect("manifest serializes") + "\n"
}

/// The repo root, where the artifact paths are relative to.
pub fn repo_root() -> std::path::PathBuf {
    std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn parsed_json_schema() -> serde_json::Value {
    serde_json::from_str(&json_schema()).expect("the JSON Schema parses")
}
