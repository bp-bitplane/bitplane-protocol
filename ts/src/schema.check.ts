// Generated from the bitplane-protocol crate. Do not edit.
// Each schema in schema.ts accepts every value generated.ts types as read off
// the wire, and decodes to exactly that type, up to readonly and defaulted keys.
import type * as Wire from "./generated.ts";
import type * as Schemas from "./schema.ts";

/** `T` with every key required, readonly and defined, and keys that can't hold a value dropped. */
type Normal<T> =
  T extends ReadonlyArray<infer U>
    ? ReadonlyArray<Normal<U>>
    : T extends object
      ? {
          readonly [K in keyof T as [Exclude<T[K], undefined>] extends [never]
            ? never
            : K]-?: Normal<Exclude<T[K], undefined>>;
        }
      : T;
type Same<A, B> =
  (<X>() => X extends Normal<A> ? 1 : 2) extends <X>() => X extends Normal<B> ? 1 : 2
    ? true
    : false;
type Fits<S extends { readonly Type: unknown; readonly Encoded: unknown }, Wire> = [Wire] extends [
  S["Encoded"],
]
  ? Same<S["Type"], Wire>
  : false;
type Expect<T extends true> = T;

export type Checks = [
  Expect<Fits<typeof Schemas.Agent, Wire.Agent_Deserialize>>,
  Expect<Fits<typeof Schemas.AgentError, Wire.AgentError_Deserialize>>,
  Expect<Fits<typeof Schemas.AgentKindStatus, Wire.AgentKindStatus_Deserialize>>,
  Expect<Fits<typeof Schemas.AgentListResult, Wire.AgentListResult_Deserialize>>,
  Expect<Fits<typeof Schemas.AgentRef, Wire.AgentRef>>,
  Expect<Fits<typeof Schemas.AgentResult, Wire.AgentResult_Deserialize>>,
  Expect<Fits<typeof Schemas.AgentRunBy, Wire.AgentRunBy>>,
  Expect<Fits<typeof Schemas.AgentState, Wire.AgentState>>,
  Expect<Fits<typeof Schemas.AttachmentAckParams, Wire.AttachmentAckParams>>,
  Expect<Fits<typeof Schemas.AttachmentError, Wire.AttachmentError>>,
  Expect<Fits<typeof Schemas.AttachmentOpenParams, Wire.AttachmentOpenParams_Deserialize>>,
  Expect<Fits<typeof Schemas.AttachmentOpenResult, Wire.AttachmentOpenResult_Deserialize>>,
  Expect<Fits<typeof Schemas.AttachmentRef, Wire.AttachmentRef>>,
  Expect<Fits<typeof Schemas.AttachmentResizeParams, Wire.AttachmentResizeParams>>,
  Expect<Fits<typeof Schemas.Blob, Wire.Blob_Deserialize>>,
  Expect<Fits<typeof Schemas.BpVersion, Wire.BpVersion>>,
  Expect<Fits<typeof Schemas.Capability, Wire.Capability_Deserialize>>,
  Expect<Fits<typeof Schemas.Capture, Wire.Capture>>,
  Expect<Fits<typeof Schemas.CaptureStatus, Wire.CaptureStatus>>,
  Expect<Fits<typeof Schemas.ClaudeCommand, Wire.ClaudeCommand>>,
  Expect<Fits<typeof Schemas.ClaudeCommandSource, Wire.ClaudeCommandSource>>,
  Expect<Fits<typeof Schemas.ClientInfo, Wire.ClientInfo>>,
  Expect<Fits<typeof Schemas.DaemonInfo, Wire.DaemonInfo_Deserialize>>,
  Expect<Fits<typeof Schemas.DaemonShutdownParams, Wire.DaemonShutdownParams>>,
  Expect<Fits<typeof Schemas.Empty, Wire.Empty>>,
  Expect<Fits<typeof Schemas.ErrorCode, Wire.ErrorCode>>,
  Expect<Fits<typeof Schemas.ErrorData, Wire.ErrorData_Deserialize>>,
  Expect<Fits<typeof Schemas.FileStatus, Wire.FileStatus>>,
  Expect<Fits<typeof Schemas.FsChanged, Wire.FsChanged_Deserialize>>,
  Expect<Fits<typeof Schemas.FsEntry, Wire.FsEntry>>,
  Expect<Fits<typeof Schemas.FsEntryKind, Wire.FsEntryKind>>,
  Expect<Fits<typeof Schemas.FsListResult, Wire.FsListResult>>,
  Expect<Fits<typeof Schemas.FsPathParams, Wire.FsPathParams>>,
  Expect<Fits<typeof Schemas.FsReadParams, Wire.FsReadParams_Deserialize>>,
  Expect<Fits<typeof Schemas.GatewayHelloParams, Wire.GatewayHelloParams>>,
  Expect<Fits<typeof Schemas.GatewayHelloResult, Wire.GatewayHelloResult>>,
  Expect<Fits<typeof Schemas.GatewayHost, Wire.GatewayHost_Deserialize>>,
  Expect<Fits<typeof Schemas.GatewayHosts, Wire.GatewayHosts_Deserialize>>,
  Expect<Fits<typeof Schemas.GatewayHostsRestartParams, Wire.GatewayHostsRestartParams_Deserialize>>,
  Expect<Fits<typeof Schemas.GatewayHostsSetIconParams, Wire.GatewayHostsSetIconParams_Deserialize>>,
  Expect<Fits<typeof Schemas.GatewayInfo, Wire.GatewayInfo>>,
  Expect<Fits<typeof Schemas.GatewayMode, Wire.GatewayMode>>,
  Expect<Fits<typeof Schemas.GitChange, Wire.GitChange_Deserialize>>,
  Expect<Fits<typeof Schemas.GitChangeKind, Wire.GitChangeKind>>,
  Expect<Fits<typeof Schemas.GitHead, Wire.GitHead>>,
  Expect<Fits<typeof Schemas.GitRepo, Wire.GitRepo_Deserialize>>,
  Expect<Fits<typeof Schemas.GitRev, Wire.GitRev>>,
  Expect<Fits<typeof Schemas.GitShowParams, Wire.GitShowParams_Deserialize>>,
  Expect<Fits<typeof Schemas.GitStatus, Wire.GitStatus_Deserialize>>,
  Expect<Fits<typeof Schemas.GitStatusParams, Wire.GitStatusParams>>,
  Expect<Fits<typeof Schemas.GitStatusResult, Wire.GitStatusResult_Deserialize>>,
  Expect<Fits<typeof Schemas.GitTracking, Wire.GitTracking>>,
  Expect<Fits<typeof Schemas.HelloParams, Wire.HelloParams>>,
  Expect<Fits<typeof Schemas.HelloResult, Wire.HelloResult_Deserialize>>,
  Expect<Fits<typeof Schemas.HostErrorPhase, Wire.HostErrorPhase>>,
  Expect<Fits<typeof Schemas.HostRun, Wire.HostRun>>,
  Expect<Fits<typeof Schemas.HostStatus, Wire.HostStatus>>,
  Expect<Fits<typeof Schemas.HostTransport, Wire.HostTransport>>,
  Expect<Fits<typeof Schemas.Id, Wire.Id>>,
  Expect<Fits<typeof Schemas.Job, Wire.Job_Deserialize>>,
  Expect<Fits<typeof Schemas.JobChanged, Wire.JobChanged_Deserialize>>,
  Expect<Fits<typeof Schemas.JobClient, Wire.JobClient>>,
  Expect<Fits<typeof Schemas.JobKind, Wire.JobKind>>,
  Expect<Fits<typeof Schemas.JobListResult, Wire.JobListResult_Deserialize>>,
  Expect<Fits<typeof Schemas.JobLog, Wire.JobLog_Deserialize>>,
  Expect<Fits<typeof Schemas.JobPhase, Wire.JobPhase>>,
  Expect<Fits<typeof Schemas.JobRef, Wire.JobRef>>,
  Expect<Fits<typeof Schemas.JobStatus, Wire.JobStatus>>,
  Expect<Fits<typeof Schemas.JobWatchParams, Wire.JobWatchParams>>,
  Expect<Fits<typeof Schemas.NextSettings, Wire.NextSettings>>,
  Expect<Fits<typeof Schemas.Notification, Wire.Notification_Deserialize>>,
  Expect<Fits<typeof Schemas.PlaneCreateDetail, Wire.PlaneCreateDetail_Deserialize>>,
  Expect<Fits<typeof Schemas.PlaneCreateDraftParams, Wire.PlaneCreateDraftParams>>,
  Expect<Fits<typeof Schemas.PlaneCreateParams, Wire.PlaneCreateParams>>,
  Expect<Fits<typeof Schemas.PlaneCreateResult, Wire.PlaneCreateResult>>,
  Expect<Fits<typeof Schemas.PlaneDispatchParams, Wire.PlaneDispatchParams>>,
  Expect<Fits<typeof Schemas.PlaneDispatchResult, Wire.PlaneDispatchResult>>,
  Expect<Fits<typeof Schemas.PlaneInfo, Wire.PlaneInfo>>,
  Expect<Fits<typeof Schemas.PlaneKind, Wire.PlaneKind>>,
  Expect<Fits<typeof Schemas.PlaneListError, Wire.PlaneListError_Deserialize>>,
  Expect<Fits<typeof Schemas.PlaneMember, Wire.PlaneMember>>,
  Expect<Fits<typeof Schemas.PlaneProjectsResult, Wire.PlaneProjectsResult>>,
  Expect<Fits<typeof Schemas.PlaneRow, Wire.PlaneRow>>,
  Expect<Fits<typeof Schemas.PlanesModel, Wire.PlanesModel_Deserialize>>,
  Expect<Fits<typeof Schemas.Project, Wire.Project>>,
  Expect<Fits<typeof Schemas.Request, Wire.Request_Deserialize>>,
  Expect<Fits<typeof Schemas.Resolved, Wire.Resolved>>,
  Expect<Fits<typeof Schemas.Response, Wire.Response_Deserialize>>,
  Expect<Fits<typeof Schemas.RpcError, Wire.RpcError_Deserialize>>,
  Expect<Fits<typeof Schemas.Session, Wire.Session_Deserialize>>,
  Expect<Fits<typeof Schemas.SessionAgent, Wire.SessionAgent>>,
  Expect<Fits<typeof Schemas.SessionBusyResult, Wire.SessionBusyResult_Deserialize>>,
  Expect<Fits<typeof Schemas.SessionListResult, Wire.SessionListResult_Deserialize>>,
  Expect<Fits<typeof Schemas.SessionOpenAgent, Wire.SessionOpenAgent_Deserialize>>,
  Expect<Fits<typeof Schemas.SessionOpenParams, Wire.SessionOpenParams_Deserialize>>,
  Expect<Fits<typeof Schemas.SessionRef, Wire.SessionRef>>,
  Expect<Fits<typeof Schemas.SessionRenameParams, Wire.SessionRenameParams_Deserialize>>,
  Expect<Fits<typeof Schemas.SessionResult, Wire.SessionResult_Deserialize>>,
  Expect<Fits<typeof Schemas.SessionStatus, Wire.SessionStatus>>,
  Expect<Fits<typeof Schemas.SettingValue, Wire.SettingValue>>,
  Expect<Fits<typeof Schemas.Settings, Wire.Settings>>,
  Expect<Fits<typeof Schemas.SettingsFile, Wire.SettingsFile>>,
  Expect<Fits<typeof Schemas.SettingsLoaded, Wire.SettingsLoaded>>,
  Expect<Fits<typeof Schemas.SettingsOp, Wire.SettingsOp>>,
  Expect<Fits<typeof Schemas.SettingsSetParams, Wire.SettingsSetParams>>,
  Expect<Fits<typeof Schemas.SettingsSummary, Wire.SettingsSummary_Deserialize>>,
  Expect<Fits<typeof Schemas.SettingsWarning, Wire.SettingsWarning>>,
  Expect<Fits<typeof Schemas.Shell, Wire.Shell>>,
  Expect<Fits<typeof Schemas.ShellSource, Wire.ShellSource>>,
  Expect<Fits<typeof Schemas.Size, Wire.Size>>,
  Expect<Fits<typeof Schemas.Tracking, Wire.Tracking>>,
  Expect<Fits<typeof Schemas.WaitingReason, Wire.WaitingReason>>,
  Expect<Fits<typeof Schemas.WarningKind, Wire.WarningKind>>,
  Expect<Fits<typeof Schemas.WatchParams, Wire.WatchParams>>,
];
