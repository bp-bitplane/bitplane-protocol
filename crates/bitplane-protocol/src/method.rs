//! Every method and event, with its params, result, direction and protocol
//! errors. The names stay available as `&str` constants.

use serde::{Serialize, de::DeserializeOwned};

use crate::{ErrorCode, agent, fs, gateway, git, hello, job, plane, rpc::Empty, session, settings};

/// Who sends a method, and whether it is answered.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub enum Direction {
    /// Client to server, answered by one response.
    Request,
    /// Client to server, never answered.
    Notification,
    /// Server to client, never answered.
    Event,
}

/// The connection a method is spoken on.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub enum Endpoint {
    /// A daemon connection: a gateway host connection (`/ws/hosts/<id>`).
    Daemon,
    /// A gateway connection (`/ws`).
    Gateway,
}

/// One method of the protocol. `Params = ()` means the request carries no
/// `params`; events and notifications have `Result = ()`.
pub trait Method {
    const NAME: &'static str;
    const DIRECTION: Direction;
    const ENDPOINT: Endpoint;
    /// The protocol errors (`data.code`) this method answers with, besides
    /// the ones any request can get.
    const ERRORS: &'static [ErrorCode];
    type Params: Serialize + DeserializeOwned + 'static;
    type Result: Serialize + DeserializeOwned + 'static;
}

/// Visits every method's type, in declaration order.
pub trait Visitor {
    fn visit<M: Method>(&mut self);
}

/// A method as data: what `schema/methods.json` lists.
#[cfg(feature = "schemars")]
#[derive(Debug, Clone, Serialize)]
pub struct Description {
    pub name: &'static str,
    pub doc: String,
    pub direction: Direction,
    pub endpoint: Endpoint,
    pub errors: &'static [ErrorCode],
    /// `None` when the method takes no params.
    pub params: Option<schemars::Schema>,
    /// `None` for events and notifications.
    pub result: Option<schemars::Schema>,
}

macro_rules! methods {
    ($(
        $(#[doc = $doc:literal])*
        $konst:ident $ty:ident = $name:literal:
            $endpoint:ident $direction:ident ($params:ty) -> $result:ty
            $(, errors [$($error:ident),* $(,)?])?;
    )*) => {
        $(
            $(#[doc = $doc])*
            pub const $konst: &str = $name;

            $(#[doc = $doc])*
            #[derive(Debug, Clone, Copy, PartialEq, Eq)]
            pub struct $ty;

            impl Method for $ty {
                const NAME: &'static str = $name;
                const DIRECTION: Direction = Direction::$direction;
                const ENDPOINT: Endpoint = Endpoint::$endpoint;
                const ERRORS: &'static [ErrorCode] = &[$($(ErrorCode::$error),*)?];
                type Params = $params;
                type Result = $result;
            }
        )*

        /// Every method name, in declaration order.
        pub const ALL: &[&str] = &[$($name),*];

        pub fn visit(visitor: &mut impl Visitor) {
            $(visitor.visit::<$ty>();)*
        }

        /// Every method as data, its types registered in `generator`.
        #[cfg(feature = "schemars")]
        pub fn describe(generator: &mut schemars::SchemaGenerator) -> Vec<Description> {
            vec![$(
                Description {
                    name: $name,
                    doc: doc_of(&[$($doc),*]),
                    direction: Direction::$direction,
                    endpoint: Endpoint::$endpoint,
                    errors: <$ty as Method>::ERRORS,
                    params: schema_of::<$params>(generator),
                    result: schema_of::<$result>(generator),
                }
            ),*]
        }
    };
}

methods! {
    /// The first request on a daemon connection: negotiates the protocol
    /// version and returns the daemon's capabilities.
    HELLO Hello = "hello": Daemon Request(hello::HelloParams) -> hello::HelloResult,
        errors [HelloRepeated, VersionMismatch];

    /// Gateway connection only; must be its first request.
    GATEWAY_HELLO GatewayHello = "gateway.hello":
        Gateway Request(gateway::GatewayHelloParams) -> gateway::GatewayHelloResult,
        errors [HelloRepeated, VersionMismatch];
    /// Answers with the host list, then sends `gateway.hosts.changed`.
    GATEWAY_HOSTS_WATCH GatewayHostsWatch = "gateway.hosts.watch":
        Gateway Request(()) -> gateway::GatewayHosts;
    /// The whole host list.
    GATEWAY_HOSTS_CHANGED GatewayHostsChanged = "gateway.hosts.changed":
        Gateway Event(gateway::GatewayHosts) -> ();
    /// Resolves once the host is `ready` again; refused on user-run hosts.
    GATEWAY_HOSTS_RESTART GatewayHostsRestart = "gateway.hosts.restart":
        Gateway Request(gateway::GatewayHostsRestartParams) -> Empty,
        errors [NotFound];
    /// Saves a host's icon to the gateway's config file; it takes effect when the gateway restarts.
    GATEWAY_HOSTS_SET_ICON GatewayHostsSetIcon = "gateway.hosts.setIcon":
        Gateway Request(gateway::GatewayHostsSetIconParams) -> Empty,
        errors [NotFound];
    /// Replies, then the gateway exits; refused by an explicit gateway.
    GATEWAY_SHUTDOWN GatewayShutdown = "gateway.shutdown": Gateway Request(()) -> Empty;
    /// Replies once the sessions are saved or hung up, then the daemon exits.
    DAEMON_SHUTDOWN DaemonShutdown = "daemon.shutdown":
        Daemon Request(hello::DaemonShutdownParams) -> Empty;

    /// The host's sessiond settings file.
    SETTINGS_GET SettingsGet = "settings.get": Daemon Request(()) -> settings::Settings;
    /// Patches the host's sessiond settings file.
    SETTINGS_SET SettingsSet = "settings.set": Daemon Request(settings::SettingsSetParams) -> settings::Settings,
        errors [SettingsChanged, SettingsInvalid];

    /// Running jobs and finished ones not yet dismissed.
    JOB_LIST JobList = "job.list": Daemon Request(()) -> job::JobListResult;
    /// Replaces this connection's log scope.
    JOB_WATCH JobWatch = "job.watch": Daemon Request(job::JobWatchParams) -> Empty;
    /// Interrupts the work; its final status arrives as `job.changed`.
    JOB_CANCEL JobCancel = "job.cancel": Daemon Request(job::JobRef) -> Empty,
        errors [UnknownJob, JobFinished];
    /// Forgets a finished job.
    JOB_DISMISS JobDismiss = "job.dismiss": Daemon Request(job::JobRef) -> Empty,
        errors [UnknownJob];
    /// Broadcast.
    JOB_CHANGED JobChanged = "job.changed": Daemon Event(job::JobChanged) -> ();
    /// Broadcast.
    JOB_REMOVED JobRemoved = "job.removed": Daemon Event(job::JobRef) -> ();
    /// Sent only to connections watching the job.
    JOB_LOG JobLog = "job.log": Daemon Event(job::JobLog) -> ();

    SESSION_LIST SessionList = "session.list": Daemon Request(()) -> session::SessionListResult;
    SESSION_OPEN SessionOpen = "session.open": Daemon Request(session::SessionOpenParams) -> session::SessionResult,
        errors [NotFound, AgentLive];
    SESSION_CLOSE SessionClose = "session.close": Daemon Request(session::SessionRef) -> Empty,
        errors [UnknownSession];
    /// A new shell under the same id; the stream's offsets keep counting.
    SESSION_RESTART SessionRestart = "session.restart":
        Daemon Request(session::SessionRef) -> session::SessionResult,
        errors [UnknownSession, RootGone];
    SESSION_BUSY SessionBusy = "session.busy": Daemon Request(session::SessionRef) -> session::SessionBusyResult,
        errors [UnknownSession];
    SESSION_RENAME SessionRename = "session.rename":
        Daemon Request(session::SessionRenameParams) -> session::SessionResult,
        errors [UnknownSession];
    SESSION_ATTACHMENT_OPEN SessionAttachmentOpen = "session.attachment.open":
        Daemon Request(session::AttachmentOpenParams) -> session::AttachmentOpenResult,
        errors [UnknownSession];
    SESSION_ATTACHMENT_RESIZE SessionAttachmentResize = "session.attachment.resize":
        Daemon Request(session::AttachmentResizeParams) -> Empty,
        errors [UnknownAttachment];
    SESSION_ATTACHMENT_CLOSE SessionAttachmentClose = "session.attachment.close":
        Daemon Request(session::AttachmentRef) -> Empty,
        errors [UnknownAttachment];
    /// A client notification.
    SESSION_ATTACHMENT_ACK SessionAttachmentAck = "session.attachment.ack":
        Daemon Notification(session::AttachmentAckParams) -> ();
    /// Broadcast.
    SESSION_CHANGED SessionChanged = "session.changed": Daemon Event(session::SessionResult) -> ();
    /// Broadcast.
    SESSION_REMOVED SessionRemoved = "session.removed": Daemon Event(session::SessionRef) -> ();
    /// To the connection whose INPUT frame failed.
    SESSION_ATTACHMENT_ERROR SessionAttachmentError = "session.attachment.error":
        Daemon Event(session::AttachmentError) -> ();

    AGENT_LIST AgentList = "agent.list": Daemon Request(()) -> agent::AgentListResult;
    /// Broadcast. Carries the agent's `session` always, `null` when it runs in
    /// no terminal or once that session is closed.
    AGENT_CHANGED AgentChanged = "agent.changed": Daemon Event(agent::AgentResult) -> ();
    /// Broadcast.
    AGENT_REMOVED AgentRemoved = "agent.removed": Daemon Event(agent::AgentRef) -> ();
    /// Broadcast. Follows a kind's availability.
    AGENT_KIND_CHANGED AgentKindChanged = "agent.kind.changed":
        Daemon Event(agent::AgentKindStatus) -> ();

    FS_LIST FsList = "fs.list": Daemon Request(fs::FsPathParams) -> fs::FsListResult,
        errors [NotFound];
    FS_READ FsRead = "fs.read": Daemon Request(fs::FsReadParams) -> fs::Blob,
        errors [NotFound];
    /// Replaces this connection's `fs` watch scope.
    FS_WATCH FsWatch = "fs.watch": Daemon Request(fs::WatchParams) -> Empty;
    /// Scoped to the connections watching the path.
    FS_CHANGED FsChanged = "fs.changed": Daemon Event(fs::FsChanged) -> ();

    GIT_STATUS GitStatus = "git.status": Daemon Request(git::GitStatusParams) -> git::GitStatusResult;
    GIT_SHOW GitShow = "git.show": Daemon Request(git::GitShowParams) -> fs::Blob,
        errors [NotFound];
    /// Replaces this connection's `git` watch scope.
    GIT_WATCH GitWatch = "git.watch": Daemon Request(fs::WatchParams) -> Empty;
    /// Scoped to the connections watching the repo.
    GIT_CHANGED GitChanged = "git.changed": Daemon Event(git::GitRepo) -> ();

    PLANE_LIST PlaneList = "plane.list": Daemon Request(()) -> plane::PlanesModel;
    /// Re-runs `bp list`; the answer arrives as `plane.changed`.
    PLANE_REFRESH PlaneRefresh = "plane.refresh": Daemon Request(()) -> Empty;
    PLANE_PROJECTS PlaneProjects = "plane.projects": Daemon Request(()) -> plane::PlaneProjectsResult,
        errors [BpRefused];
    PLANE_CREATE_DRAFT PlaneCreateDraft = "plane.createDraft":
        Daemon Request(plane::PlaneCreateDraftParams) -> Empty,
        errors [PlaneExists];
    /// Starts a `plane.create` job.
    PLANE_CREATE PlaneCreate = "plane.create":
        Daemon Request(plane::PlaneCreateParams) -> plane::PlaneCreateResult;
    PLANE_DISPATCH PlaneDispatch = "plane.dispatch":
        Daemon Request(plane::PlaneDispatchParams) -> plane::PlaneDispatchResult,
        errors [BpRefused];
    /// Broadcast: the whole model.
    PLANE_CHANGED PlaneChanged = "plane.changed": Daemon Event(plane::PlanesModel) -> ();
}

#[cfg(feature = "schemars")]
fn schema_of<T: schemars::JsonSchema + 'static>(
    generator: &mut schemars::SchemaGenerator,
) -> Option<schemars::Schema> {
    (std::any::TypeId::of::<T>() != std::any::TypeId::of::<()>())
        .then(|| generator.subschema_for::<T>())
}

#[cfg(feature = "schemars")]
fn doc_of(lines: &[&str]) -> String {
    lines
        .iter()
        .map(|line| line.strip_prefix(' ').unwrap_or(line))
        .collect::<Vec<_>>()
        .join("\n")
}
