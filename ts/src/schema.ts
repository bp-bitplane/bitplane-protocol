// Generated from the bitplane-protocol crate. Do not edit.
import { Effect, Schema, SchemaTransformation } from "effect";

/** A field that decodes to `value` when its key is missing. */
function withDefault<S extends Schema.Constraint>(schema: S, value: S["Encoded"]) {
  return Schema.withDecodingDefaultKey<S>(Effect.succeed(value))(schema);
}

/** A string enum that decodes a value it does not know as `fallback`. */
function openLiterals<const L extends ReadonlyArray<string>>(fallback: L[number], literals: L) {
  return Schema.String.pipe(
    Schema.decodeTo(
      Schema.Literals(literals),
      SchemaTransformation.transform<L[number], string>({
        decode: (value) =>
          ((literals as ReadonlyArray<string>).includes(value) ? value : fallback) as L[number],
        encode: (value) => value,
      }),
    ),
  );
}

/**
 * A union of structs tagged by `tag` that decodes a missing tag, or one no
 * member has, as `{ [tag]: fallback }`; a known tag with bad fields still fails.
 */
function openTagged<const Members extends ReadonlyArray<Schema.Struct<Schema.Struct.Fields>>>(
  tag: string,
  fallback: string,
  members: Members,
) {
  const union = Schema.Union(members);
  const tags = members.map((member) => (member.fields[tag] as Schema.Literal<string>).literal);
  return Schema.Unknown.pipe(
    Schema.decodeTo(
      union,
      SchemaTransformation.transform<(typeof union)["Encoded"], unknown>({
        decode: (input) =>
          (isTagged(input, tag, tags) ? input : { [tag]: fallback }) as (typeof union)["Encoded"],
        encode: (value) => value,
      }),
    ),
  );
}

/**
 * An externally tagged union, of string literals and one-key structs, that
 * decodes anything else as `fallback`.
 */
function openExternal<const Members extends ReadonlyArray<Schema.Constraint>>(
  fallback: string,
  members: Members,
) {
  const union = Schema.Union(members);
  const units = members.flatMap((member) =>
    "literals" in member
      ? (member.literals as ReadonlyArray<string>)
      : "literal" in member
        ? [member.literal as string]
        : [],
  );
  const keys = members.flatMap((member) =>
    "fields" in member ? Object.keys(member.fields as Schema.Struct.Fields) : [],
  );
  return Schema.Unknown.pipe(
    Schema.decodeTo(
      union,
      SchemaTransformation.transform<(typeof union)["Encoded"], unknown>({
        decode: (input) =>
          (isExternallyTagged(input, units, keys) ? input : fallback) as (typeof union)["Encoded"],
        encode: (value) => value,
      }),
    ),
  );
}

function isExternallyTagged(
  input: unknown,
  units: ReadonlyArray<string>,
  keys: ReadonlyArray<string>,
): boolean {
  if (typeof input === "string") return units.includes(input);
  if (typeof input !== "object" || input === null || Array.isArray(input)) return false;
  const present = Object.keys(input);
  return present.length === 1 && keys.includes(present[0] as string);
}

function isTagged(input: unknown, tag: string, tags: ReadonlyArray<string>): boolean {
  if (typeof input !== "object" || input === null || Array.isArray(input)) return false;
  const value = (input as Record<string, unknown>)[tag];
  return typeof value === "string" && tags.includes(value);
}

/** A turn that ended on an API error. */
export const AgentError = Schema.Struct({
  /** The agent's own error type, such as `rate_limit`; each kind has its own set. */
  error: Schema.String,
  /** What the agent showed the user, when it said. */
  message: withDefault(Schema.NullOr(Schema.String), null),
});
export type AgentError = typeof AgentError.Type;

/** The module that runs an agent in no terminal. */
export const AgentRunBy = Schema.Struct({
  /** The agent's id in that module, not its `agentSession`. */
  id: Schema.String,
  /** The module's name, as in the capabilities of `hello`. */
  module: Schema.String,
});
export type AgentRunBy = typeof AgentRunBy.Type;

/** What a `waiting` agent needs from the user. */
export const WaitingReason = openLiterals("unknown", ["permission", "input", "other", "unknown"]);
export type WaitingReason = typeof WaitingReason.Type;

/** What the agent is doing; `tracking` says who reports it. */
export const AgentState = openTagged(
  "kind", "unknown",
  [
    Schema.Struct({
      kind: Schema.Literal("idle"),
    }),
    Schema.Struct({
      kind: Schema.Literal("busy"),
    }),
    Schema.Struct({
      kind: Schema.Literal("waiting"),
      reason: WaitingReason,
    }),
    Schema.Struct({
      kind: Schema.Literal("resuming"),
    }),
    Schema.Struct({
      kind: Schema.Literal("exited"),
    }),
    Schema.Struct({
      kind: Schema.Literal("unknown"),
    }),
  ],
);
export type AgentState = typeof AgentState.Type;

/**
 * Where the agent's state comes from: its hooks, only polling the agent
 * when its hooks did not load, or the module that runs it.
 */
export const Tracking = openLiterals("unknown", ["hooks", "poll", "module", "unknown"]);
export type Tracking = typeof Tracking.Type;

/** A coding agent session the daemon tracks, live or resumable. */
export const Agent = Schema.Struct({
  agentSession: Schema.String,
  /** Where the agent session ran; resuming it without a `cwd` starts it there again. */
  cwd: Schema.String,
  kind: Schema.String,
  /** Why the last turn failed; cleared by the next prompt. Polling never reports it. */
  lastError: withDefault(Schema.NullOr(AgentError), null),
  name: withDefault(Schema.NullOr(Schema.String), null),
  /** Set while a module has the agent open, in no terminal. */
  runBy: withDefault(Schema.NullOr(AgentRunBy), null),
  /**
   * The session the agent runs in; `null` when it runs in no terminal, or once
   * that session is closed. Only `state` says whether the agent has exited.
   */
  session: withDefault(Schema.NullOr(Schema.String), null),
  state: AgentState,
  tracking: Tracking,
});
export type Agent = typeof Agent.Type;

/**
 * Whether an agent terminal of `kind` can be launched on this host, and
 * why not; also the `agent.kind.changed` event.
 */
export const AgentKindStatus = Schema.Struct({
  available: Schema.Boolean,
  error: withDefault(Schema.NullOr(Schema.String), null),
  kind: Schema.String,
});
export type AgentKindStatus = typeof AgentKindStatus.Type;

/** The reply to `agent.list`: every agent kind with its availability, and every agent. */
export const AgentListResult = Schema.Struct({
  agents: Schema.Array(Agent),
  kinds: Schema.Array(AgentKindStatus),
});
export type AgentListResult = typeof AgentListResult.Type;

/** Names one agent: the `agent.removed` event. */
export const AgentRef = Schema.Struct({
  agentSession: Schema.String,
});
export type AgentRef = typeof AgentRef.Type;

/** The `agent.changed` event. */
export const AgentResult = Schema.Struct({
  agent: Agent,
});
export type AgentResult = typeof AgentResult.Type;

/**
 * The client notification `session.attachment.ack`: `bytes` is the
 * cumulative count of SNAPSHOT and OUTPUT data the client has drawn on this
 * attachment. The daemon keeps at most 128 KiB unacknowledged.
 */
export const AttachmentAckParams = Schema.Struct({
  attachment: Schema.Int.check(Schema.isGreaterThanOrEqualTo(0)),
  bytes: Schema.Int.check(Schema.isGreaterThanOrEqualTo(0)),
});
export type AttachmentAckParams = typeof AttachmentAckParams.Type;

/** A protocol error's name, in `data.code`. */
export const ErrorCode = openLiterals("UNKNOWN", ["HELLO_REQUIRED", "HELLO_REPEATED", "VERSION_MISMATCH", "MODULE_UNAVAILABLE", "UNKNOWN_SESSION", "UNKNOWN_ATTACHMENT", "READ_ONLY", "SESSION_EXITED", "ROOT_GONE", "NOT_FOUND", "AGENT_LIVE", "PLANE_EXISTS", "BP_REFUSED", "UNKNOWN_JOB", "JOB_FINISHED", "SETTINGS_CHANGED", "SETTINGS_INVALID", "UNKNOWN"]);
export type ErrorCode = typeof ErrorCode.Type;

/**
 * The event `session.attachment.error`: INPUT frames have no reply, so
 * their errors come back here.
 */
export const AttachmentError = Schema.Struct({
  attachment: Schema.Int.check(Schema.isGreaterThanOrEqualTo(0)),
  code: ErrorCode,
  message: Schema.String,
});
export type AttachmentError = typeof AttachmentError.Type;

/**
 * `session.attachment.open`: the reply comes first, then exactly one
 * SNAPSHOT frame, then OUTPUT frames from the snapshot's offset.
 */
export const AttachmentOpenParams = Schema.Struct({
  /** The size this attachment draws at. */
  cols: Schema.Int.check(Schema.isGreaterThanOrEqualTo(0), Schema.isLessThanOrEqualTo(65535)),
  /** It never sets the session's size, even when it is the latest active. */
  ignoreSize: withDefault(Schema.Boolean, false),
  /** Its INPUT gets `READ_ONLY` instead of reaching the shell. */
  readOnly: withDefault(Schema.Boolean, false),
  rows: Schema.Int.check(Schema.isGreaterThanOrEqualTo(0), Schema.isLessThanOrEqualTo(65535)),
  session: Schema.String,
});
export type AttachmentOpenParams = typeof AttachmentOpenParams.Type;

/** What an agent terminal runs. */
export const SessionAgent = Schema.Struct({
  kind: Schema.String,
});
export type SessionAgent = typeof SessionAgent.Type;

/** Whether the session's process runs. */
export const SessionStatus = openTagged(
  "state", "unknown",
  [
    Schema.Struct({
      state: Schema.Literal("running"),
    }),
    Schema.Struct({
      code: Schema.Int,
      state: Schema.Literal("exited"),
    }),
    Schema.Struct({
      error: Schema.String,
      state: Schema.Literal("spawnFailed"),
    }),
    Schema.Struct({
      state: Schema.Literal("unknown"),
    }),
  ],
);
export type SessionStatus = typeof SessionStatus.Type;

/** A terminal size in character cells. */
export const Size = Schema.Struct({
  cols: Schema.Int.check(Schema.isGreaterThanOrEqualTo(0), Schema.isLessThanOrEqualTo(65535)),
  rows: Schema.Int.check(Schema.isGreaterThanOrEqualTo(0), Schema.isLessThanOrEqualTo(65535)),
});
export type Size = typeof Size.Type;

/** One process on the host with its own PTY, outliving every client. */
export const Session = Schema.Struct({
  /** Set on an agent terminal, whose process is the agent itself, not a shell. */
  agent: withDefault(Schema.NullOr(SessionAgent), null),
  /** How many attachments the session has, across all clients. */
  attachments: Schema.Int.check(Schema.isGreaterThanOrEqualTo(0)),
  /**
   * The name of the terminal's foreground process: the shell when idle,
   * absent while no shell runs.
   */
  foreground: withDefault(Schema.NullOr(Schema.String), null),
  id: Schema.String,
  /**
   * Unix milliseconds: when the session's agent last finished a turn, else when
   * the session was created. `0` from a daemon that predates it.
   */
  lastActiveAt: withDefault(Schema.Int.check(Schema.isGreaterThanOrEqualTo(0)), 0),
  /** The user's name for the session, set by `session.rename`. */
  name: withDefault(Schema.NullOr(Schema.String), null),
  /** Opaque to the daemon: stored, exported as `BITPLANE_PLANE_ID`, returned. */
  plane: withDefault(Schema.NullOr(Schema.String), null),
  /** The session root: the directory the shell starts in. */
  root: Schema.String,
  /**
   * The root no longer exists; a running shell keeps running, and
   * `session.restart` gets `ROOT_GONE` until it is back.
   */
  rootGone: withDefault(Schema.Boolean, false),
  /** Creation order on this host. */
  seq: Schema.Int.check(Schema.isGreaterThanOrEqualTo(0)),
  /** The PTY size, set by the latest active attachment. */
  size: Size,
  status: SessionStatus,
  /** The title the program set (OSC 0/2), kept apart from `name`. */
  title: withDefault(Schema.NullOr(Schema.String), null),
});
export type Session = typeof Session.Type;

/** The reply to `session.attachment.open`. */
export const AttachmentOpenResult = Schema.Struct({
  attachment: Schema.Int.check(Schema.isGreaterThanOrEqualTo(0)),
  session: Session,
});
export type AttachmentOpenResult = typeof AttachmentOpenResult.Type;

/** Names one attachment: the params of `session.attachment.close`. */
export const AttachmentRef = Schema.Struct({
  attachment: Schema.Int.check(Schema.isGreaterThanOrEqualTo(0)),
});
export type AttachmentRef = typeof AttachmentRef.Type;

/** `session.attachment.resize`: the size this attachment draws at. */
export const AttachmentResizeParams = Schema.Struct({
  attachment: Schema.Int.check(Schema.isGreaterThanOrEqualTo(0)),
  cols: Schema.Int.check(Schema.isGreaterThanOrEqualTo(0), Schema.isLessThanOrEqualTo(65535)),
  rows: Schema.Int.check(Schema.isGreaterThanOrEqualTo(0), Schema.isLessThanOrEqualTo(65535)),
});
export type AttachmentResizeParams = typeof AttachmentResizeParams.Type;

/** A raw blob: the reply to `fs.read` and `git.show`. */
export const Blob = Schema.Struct({
  /** The bytes, base64 (standard alphabet, padded); absent past `maxBytes`. */
  data: withDefault(Schema.NullOr(Schema.String), null),
  size: Schema.Int.check(Schema.isGreaterThanOrEqualTo(0)),
});
export type Blob = typeof Blob.Type;

/** What `bp --version --json` answered. */
export const BpVersion = Schema.Struct({
  /**
   * The version of `bp`'s wire: its requests, responses, envelope and
   * progress events.
   */
  contract: Schema.Int.check(Schema.isGreaterThanOrEqualTo(0)),
  /** The binary's own version. */
  version: Schema.String,
});
export type BpVersion = typeof BpVersion.Type;

/**
 * One module of the daemon and whether this host can serve it; `reason`
 * names the fix when it cannot. `info` is the module's own: `plane`'s is a
 * [`PlaneInfo`](crate::plane::PlaneInfo).
 */
export const Capability = Schema.Struct({
  available: Schema.Boolean,
  info: withDefault(Schema.Unknown, null),
  module: Schema.String,
  reason: withDefault(Schema.NullOr(Schema.String), null),
});
export type Capability = typeof Capability.Type;

/** `failed`: the daemon's own environment is the base layer instead. */
export const CaptureStatus = openExternal(
  "unknown",
  [
    Schema.Literals(["ok", "disabled", "unknown"]),
    Schema.Struct({
      failed: Schema.String,
    }),
  ],
);
export type CaptureStatus = typeof CaptureStatus.Type;

/** Capturing the login shell's environment, the base layer of every session's environment. */
export const Capture = Schema.Struct({
  enabled: Schema.Boolean,
  status: CaptureStatus,
  timeoutSecs: Schema.Int.check(Schema.isGreaterThanOrEqualTo(0)),
});
export type Capture = typeof Capture.Type;

/** Where the `claude` command came from. */
export const ClaudeCommandSource = openLiterals("unknown", ["unknown", "setting", "path"]);
export type ClaudeCommandSource = typeof ClaudeCommandSource.Type;

/** `path` is `null` when no `claude` was found. */
export const ClaudeCommand = Schema.Struct({
  path: withDefault(Schema.NullOr(Schema.String), null),
  source: ClaudeCommandSource,
});
export type ClaudeCommand = typeof ClaudeCommand.Type;

/** The client's name and version, for display and for jobs' `startedBy`. */
export const ClientInfo = Schema.Struct({
  name: Schema.String,
  version: Schema.String,
});
export type ClientInfo = typeof ClientInfo.Type;

/**
 * `instance` is random per daemon process, so a reconnecting client can
 * tell a dropped connection from a restarted daemon.
 */
export const DaemonInfo = Schema.Struct({
  /**
   * Identifies the daemon's build, which `version` doesn't: a client that
   * ships a daemon compares it to tell an older build still running.
   */
  build: withDefault(Schema.NullOr(Schema.String), null),
  instance: Schema.String,
  name: Schema.String,
  version: Schema.String,
});
export type DaemonInfo = typeof DaemonInfo.Type;

/**
 * `restore: false` hangs up every session and forgets it; `true` leaves
 * them for the next daemon instance to restore.
 */
export const DaemonShutdownParams = Schema.Struct({
  restore: Schema.Boolean,
});
export type DaemonShutdownParams = typeof DaemonShutdownParams.Type;

/** The `{}` result of a request that answers nothing else. */
export const Empty = Schema.Struct({});
export type Empty = typeof Empty.Type;

/** The protocol part of an [`RpcError`]: which error it is, and its own detail. */
export const ErrorData = Schema.Struct({
  code: ErrorCode,
  detail: withDefault(Schema.Unknown, null),
});
export type ErrorData = typeof ErrorData.Type;

/**
 * `invalid`, `unreadable` and `newerVersion` mean the daemon loads no settings and
 * `settings.set` refuses to write.
 */
export const FileStatus = openExternal(
  "unknown",
  [
    Schema.Literals(["ok", "missing"]),
    Schema.Struct({
      invalid: Schema.Struct({
        col: Schema.Int.check(Schema.isGreaterThanOrEqualTo(0)),
        line: Schema.Int.check(Schema.isGreaterThanOrEqualTo(0)),
        message: Schema.String,
      }),
    }),
    Schema.Struct({
      unreadable: Schema.Struct({
        message: Schema.String,
      }),
    }),
    Schema.Struct({
      newerVersion: Schema.Struct({
        version: Schema.Int.check(Schema.isGreaterThanOrEqualTo(0)),
      }),
    }),
    Schema.Literal("unknown"),
  ],
);
export type FileStatus = typeof FileStatus.Type;

/**
 * The `fs.changed` event: the watched folder `path` changed, or with
 * `gone` it cannot be watched and has left the scope.
 */
export const FsChanged = Schema.Struct({
  gone: withDefault(Schema.Boolean, false),
  path: Schema.String,
});
export type FsChanged = typeof FsChanged.Type;

/** A file or a folder. */
export const FsEntryKind = openLiterals("unknown", ["file", "directory", "unknown"]);
export type FsEntryKind = typeof FsEntryKind.Type;

/** One entry of a listed folder. */
export const FsEntry = Schema.Struct({
  /**
   * Matched by the containing repo's ignore rules, or `.git` and
   * everything in it.
   */
  ignored: Schema.Boolean,
  /** What the entry is once symlinks are followed. */
  kind: FsEntryKind,
  name: Schema.String,
});
export type FsEntry = typeof FsEntry.Type;

/** The reply to `fs.list`. */
export const FsListResult = Schema.Struct({
  /** Sorted by name. */
  entries: Schema.Array(FsEntry),
});
export type FsListResult = typeof FsListResult.Type;

/** `fs.list`: a missing path gets `NOT_FOUND`. */
export const FsPathParams = Schema.Struct({
  path: Schema.String,
});
export type FsPathParams = typeof FsPathParams.Type;

/** `fs.read`: a missing path or a folder gets `NOT_FOUND`. */
export const FsReadParams = Schema.Struct({
  /** Reply without `data` past this size; capped at [`READ_LIMIT`], its default. */
  maxBytes: withDefault(Schema.NullOr(Schema.Int.check(Schema.isGreaterThanOrEqualTo(0))), null),
  path: Schema.String,
});
export type FsReadParams = typeof FsReadParams.Type;

/**
 * `gateway.hello`, the first request on a gateway connection. The ranges
 * are the same protocol versions the daemon `hello` negotiates.
 */
export const GatewayHelloParams = Schema.Struct({
  client: ClientInfo,
  minProtocolVersion: Schema.Int.check(Schema.isGreaterThanOrEqualTo(0)),
  protocolVersion: Schema.Int.check(Schema.isGreaterThanOrEqualTo(0)),
});
export type GatewayHelloParams = typeof GatewayHelloParams.Type;

/** Who started the gateway, which decides when it exits. */
export const GatewayMode = openLiterals("unknown", ["onDemand", "explicit", "unknown"]);
export type GatewayMode = typeof GatewayMode.Type;

/** `instance` is random per gateway process. */
export const GatewayInfo = Schema.Struct({
  instance: Schema.String,
  mode: GatewayMode,
  name: Schema.String,
  version: Schema.String,
});
export type GatewayInfo = typeof GatewayInfo.Type;

/**
 * `daemonVersion` is the daemon version the gateway embeds for its
 * gateway-run hosts.
 */
export const GatewayHelloResult = Schema.Struct({
  daemonVersion: Schema.String,
  gateway: GatewayInfo,
  protocolVersion: Schema.Int.check(Schema.isGreaterThanOrEqualTo(0)),
});
export type GatewayHelloResult = typeof GatewayHelloResult.Type;

/** Who starts the host's daemon. */
export const HostRun = openLiterals("unknown", ["gateway", "user", "unknown"]);
export type HostRun = typeof HostRun.Type;

/** Where reaching the host failed. */
export const HostErrorPhase = openLiterals("unknown", ["ssh", "bridge", "install", "shutdown", "owned", "unknown"]);
export type HostErrorPhase = typeof HostErrorPhase.Type;

/** The gateway's link to the host's daemon. */
export const HostStatus = openTagged(
  "state", "unknown",
  [
    Schema.Struct({
      state: Schema.Literal("idle"),
    }),
    Schema.Struct({
      state: Schema.Literal("connecting"),
    }),
    Schema.Struct({
      state: Schema.Literal("restarting"),
    }),
    Schema.Struct({
      state: Schema.Literal("ready"),
    }),
    Schema.Struct({
      message: Schema.String,
      phase: HostErrorPhase,
      state: Schema.Literal("error"),
    }),
    Schema.Struct({
      state: Schema.Literal("unknown"),
    }),
  ],
);
export type HostStatus = typeof HostStatus.Type;

/** How the gateway reaches the host's daemon. */
export const HostTransport = openLiterals("unknown", ["local", "system", "unknown"]);
export type HostTransport = typeof HostTransport.Type;

/** One host the gateway relays to, at `/ws/hosts/<id>`. */
export const GatewayHost = Schema.Struct({
  /** The icon the host's config names for it; clients pick a default when absent. */
  icon: withDefault(Schema.NullOr(Schema.String), null),
  id: Schema.String,
  run: HostRun,
  /** The icon saved to the config file, while it differs from `icon`; `""` when it was removed. */
  savedIcon: withDefault(Schema.NullOr(Schema.String), null),
  status: HostStatus,
  transport: HostTransport,
});
export type GatewayHost = typeof GatewayHost.Type;

/**
 * The reply to `gateway.hosts.watch` and every `gateway.hosts.changed`:
 * always the whole host list.
 */
export const GatewayHosts = Schema.Struct({
  hosts: Schema.Array(GatewayHost),
  /**
   * The config file holds changes the running gateway doesn't use yet. Absent from gateways
   * that can't save changes.
   */
  pendingRestart: withDefault(Schema.NullOr(Schema.Boolean), null),
});
export type GatewayHosts = typeof GatewayHosts.Type;

/**
 * `gateway.hosts.restart`: gateway-run hosts only. `update` starts the
 * gateway's daemon version instead of the running one.
 */
export const GatewayHostsRestartParams = Schema.Struct({
  id: Schema.String,
  update: withDefault(Schema.NullOr(Schema.Boolean), null),
});
export type GatewayHostsRestartParams = typeof GatewayHostsRestartParams.Type;

/** `gateway.hosts.setIcon`: `None` removes the host's icon, leaving the client's default. */
export const GatewayHostsSetIconParams = Schema.Struct({
  icon: withDefault(Schema.NullOr(Schema.String), null),
  id: Schema.String,
});
export type GatewayHostsSetIconParams = typeof GatewayHostsSetIconParams.Type;

/** How a path changed. */
export const GitChangeKind = openLiterals("unknown", ["modified", "typeChanged", "added", "deleted", "renamed", "copied", "conflicted", "unknown"]);
export type GitChangeKind = typeof GitChangeKind.Type;

/** One changed path, staged or unstaged. */
export const GitChange = Schema.Struct({
  /** The original path of a rename or copy. */
  from: withDefault(Schema.NullOr(Schema.String), null),
  kind: GitChangeKind,
  /** Repo-relative. */
  path: Schema.String,
});
export type GitChange = typeof GitChange.Type;

/** What `HEAD` points at. */
export const GitHead = openTagged(
  "kind", "unknown",
  [
    Schema.Struct({
      kind: Schema.Literal("branch"),
      name: Schema.String,
    }),
    Schema.Struct({
      kind: Schema.Literal("detached"),
      sha: Schema.String,
    }),
    Schema.Struct({
      kind: Schema.Literal("unknown"),
    }),
  ],
);
export type GitHead = typeof GitHead.Type;

/** Commits on `HEAD` the upstream lacks (`ahead`), and the reverse (`behind`). */
export const GitTracking = Schema.Struct({
  ahead: Schema.Int.check(Schema.isGreaterThanOrEqualTo(0)),
  behind: Schema.Int.check(Schema.isGreaterThanOrEqualTo(0)),
});
export type GitTracking = typeof GitTracking.Type;

/** A repo's branch, upstream and working-tree changes. */
export const GitStatus = Schema.Struct({
  head: GitHead,
  staged: Schema.Array(GitChange),
  /** Absent without an upstream, or when the upstream is gone. */
  tracking: withDefault(Schema.NullOr(GitTracking), null),
  unstaged: Schema.Array(GitChange),
  /** Repo-relative paths. */
  untracked: Schema.Array(Schema.String),
});
export type GitStatus = typeof GitStatus.Type;

/**
 * One repo path's state: also the `git.changed` event. Exactly one of
 * `status`, `gone` and `error` is set.
 */
export const GitRepo = Schema.Struct({
  /** git ran and failed, in its own words. */
  error: withDefault(Schema.NullOr(Schema.String), null),
  /** The path is missing or not a repo; in an event, it left the scope. */
  gone: withDefault(Schema.Boolean, false),
  path: Schema.String,
  status: withDefault(Schema.NullOr(GitStatus), null),
});
export type GitRepo = typeof GitRepo.Type;

/** Where `git.show` reads a blob: the `HEAD` commit or the index. */
export const GitRev = openLiterals("unknown", ["head", "index", "unknown"]);
export type GitRev = typeof GitRev.Type;

/**
 * `git.show`: `path` is relative to `repo`. A blob missing at `rev`, or a
 * `repo` that is not a repo, gets `NOT_FOUND`. Replies with a [`Blob`](crate::fs::Blob).
 */
export const GitShowParams = Schema.Struct({
  /** Reply without `data` past this size; capped at [`READ_LIMIT`](crate::fs::READ_LIMIT), its default. */
  maxBytes: withDefault(Schema.NullOr(Schema.Int.check(Schema.isGreaterThanOrEqualTo(0))), null),
  path: Schema.String,
  repo: Schema.String,
  rev: GitRev,
});
export type GitShowParams = typeof GitShowParams.Type;

/** `git.status`. */
export const GitStatusParams = Schema.Struct({
  paths: Schema.Array(Schema.String),
});
export type GitStatusParams = typeof GitStatusParams.Type;

/** The reply to `git.status`. */
export const GitStatusResult = Schema.Struct({
  /** One per requested path, in order. */
  repos: Schema.Array(GitRepo),
});
export type GitStatusResult = typeof GitStatusResult.Type;

/**
 * `protocolVersion` is the newest version the client speaks,
 * `minProtocolVersion` the oldest.
 */
export const HelloParams = Schema.Struct({
  client: ClientInfo,
  minProtocolVersion: Schema.Int.check(Schema.isGreaterThanOrEqualTo(0)),
  protocolVersion: Schema.Int.check(Schema.isGreaterThanOrEqualTo(0)),
});
export type HelloParams = typeof HelloParams.Type;

/**
 * `hello`'s settings: enough to badge a host without `settings.get`.
 * `warnings` counts the loaded file's.
 */
export const SettingsSummary = Schema.Struct({
  captureError: withDefault(Schema.NullOr(Schema.String), null),
  /** The file was not loaded: invalid TOML or a newer `version`. */
  error: withDefault(Schema.NullOr(Schema.String), null),
  warnings: Schema.Int.check(Schema.isGreaterThanOrEqualTo(0)),
});
export type SettingsSummary = typeof SettingsSummary.Type;

/** `protocolVersion` is the version both ends speak from here on. */
export const HelloResult = Schema.Struct({
  capabilities: Schema.Array(Capability),
  daemon: DaemonInfo,
  protocolVersion: Schema.Int.check(Schema.isGreaterThanOrEqualTo(0)),
  settings: withDefault(SettingsSummary, {"warnings":0}),
});
export type HelloResult = typeof HelloResult.Type;

/** A request id: a number or a string, chosen by the sender and echoed in the response. */
export const Id = Schema.Union([
  Schema.Int,
  Schema.String,
]);
export type Id = typeof Id.Type;

/** Who started a job: the `hello` client's name and version. */
export const JobClient = Schema.Struct({
  name: Schema.String,
  version: Schema.String,
});
export type JobClient = typeof JobClient.Type;

/** What work a job does; modules contribute kinds. */
export const JobKind = openLiterals("unknown", ["plane.create", "unknown"]);
export type JobKind = typeof JobKind.Type;

/**
 * For `plane.create`, the furthest step any member has started, from
 * `bp`'s progress events: fetch, worktree, script.
 */
export const JobPhase = openLiterals("unknown", ["fetching", "addingWorktrees", "runningScripts", "unknown"]);
export type JobPhase = typeof JobPhase.Type;

/**
 * Every state but `running` is final. For `plane.create` it is `bp`'s
 * answer, never what the disk looks like.
 */
export const JobStatus = openTagged(
  "state", "unknown",
  [
    Schema.Struct({
      state: Schema.Literal("running"),
    }),
    Schema.Struct({
      state: Schema.Literal("succeeded"),
    }),
    Schema.Struct({
      state: Schema.Literal("scriptFailed"),
    }),
    Schema.Struct({
      state: Schema.Literal("nothingCreated"),
    }),
    Schema.Struct({
      state: Schema.Literal("partial"),
    }),
    Schema.Struct({
      reason: Schema.String,
      state: Schema.Literal("failed"),
    }),
    Schema.Struct({
      state: Schema.Literal("unknown"),
    }),
  ],
);
export type JobStatus = typeof JobStatus.Type;

/** The reply's entries to `job.list`, and the `job.changed` event's. */
export const Job = Schema.Struct({
  /**
   * The kind's own: `plane.create`'s is a
   * [`PlaneCreateDetail`](crate::plane::PlaneCreateDetail).
   */
  detail: Schema.Unknown,
  /** Unix milliseconds; set once `status` is no longer `running`. */
  finishedAt: withDefault(Schema.NullOr(Schema.Int.check(Schema.isGreaterThanOrEqualTo(0))), null),
  id: Schema.String,
  kind: JobKind,
  /** The furthest step the work has started; absent until it reports one. */
  phase: withDefault(Schema.NullOr(JobPhase), null),
  /** Unix milliseconds. */
  startedAt: Schema.Int.check(Schema.isGreaterThanOrEqualTo(0)),
  /** The `hello` client of the connection that started it, for display. */
  startedBy: JobClient,
  status: JobStatus,
});
export type Job = typeof Job.Type;

/** The `job.changed` event, broadcast. */
export const JobChanged = Schema.Struct({
  job: Job,
});
export type JobChanged = typeof JobChanged.Type;

/**
 * The reply to `job.list`: running jobs and finished ones not yet
 * dismissed, oldest first.
 */
export const JobListResult = Schema.Struct({
  jobs: Schema.Array(Job),
});
export type JobListResult = typeof JobListResult.Type;

/**
 * The `job.log` event, sent only to connections watching the job. For
 * `plane.create` each line is `bp`'s stderr verbatim, without its newline.
 */
export const JobLog = Schema.Struct({
  /** On a backlog only: how many earlier lines the capped log evicted. */
  dropped: withDefault(Schema.NullOr(Schema.Int.check(Schema.isGreaterThanOrEqualTo(0))), null),
  job: Schema.String,
  lines: Schema.Array(Schema.String),
});
export type JobLog = typeof JobLog.Type;

/**
 * Names one job: `job.cancel` and `job.dismiss`, and the `job.removed`
 * event. `UNKNOWN_JOB` for a job the daemon does not have; `job.cancel`
 * on a finished job gets `JOB_FINISHED`, `job.dismiss` on a running one
 * `INVALID_REQUEST`.
 */
export const JobRef = Schema.Struct({
  job: Schema.String,
});
export type JobRef = typeof JobRef.Type;

/**
 * `job.watch`: replaces this connection's log scope; `[]` stops. Each job
 * new to the scope gets its backlog as one `job.log`, then live lines
 * while it runs. A job the daemon does not have gets `job.removed` at once.
 */
export const JobWatchParams = Schema.Struct({
  jobs: Schema.Array(Schema.String),
});
export type JobWatchParams = typeof JobWatchParams.Type;

/** What is wrong with a settings entry. */
export const WarningKind = openLiterals("unknown", ["unknown", "undefinedVariable", "badExpansion", "protectedVariable", "invalidValue", "badCommand", "badShell", "unknownKey"]);
export type WarningKind = typeof WarningKind.Type;

/** A problem with one entry; the rest of the file still applies. */
export const SettingsWarning = Schema.Struct({
  kind: WarningKind,
  message: Schema.String,
  path: Schema.Array(Schema.String),
});
export type SettingsWarning = typeof SettingsWarning.Type;

/** Where the shell came from. */
export const ShellSource = openLiterals("unknown", ["unknown", "setting", "fallback"]);
export type ShellSource = typeof ShellSource.Type;

/** The login shell a session runs unless it is an agent terminal. */
export const Shell = Schema.Struct({
  path: Schema.String,
  source: ShellSource,
});
export type Shell = typeof Shell.Type;

/** What the next daemon start would run, and the file's warnings. */
export const NextSettings = Schema.Struct({
  agentClaudeEnv: Schema.Record(Schema.String, Schema.NullOr(Schema.String)),
  capture: Capture,
  claudeCommand: ClaudeCommand,
  /** Only the variables the file names; `null` is unset. */
  env: Schema.Record(Schema.String, Schema.NullOr(Schema.String)),
  shell: Shell,
  warnings: Schema.Array(SettingsWarning),
});
export type NextSettings = typeof NextSettings.Type;

/** A JSON-RPC notification: never answered. */
export const Notification = Schema.Struct({
  jsonrpc: Schema.String,
  method: Schema.String,
  params: withDefault(Schema.Unknown, null),
});
export type Notification = typeof Notification.Type;

/** A `plane.create` job's `detail`. */
export const PlaneCreateDetail = Schema.Struct({
  /** `bp`'s error envelope, when it refused. */
  envelope: withDefault(Schema.Unknown, null),
  /** The plane id: the request's, or once `bp` answers, its own. */
  plane: withDefault(Schema.NullOr(Schema.String), null),
  /** `bp`'s `Response`, when it answered with one (an interrupted run too). */
  response: withDefault(Schema.Unknown, null),
  /** The plane root, absolute; known once `bp` answers with a `Response`. */
  root: withDefault(Schema.NullOr(Schema.String), null),
});
export type PlaneCreateDetail = typeof PlaneCreateDetail.Type;

/**
 * `plane.createDraft`: makes `<planesDir>/<id>`, and the planes directory
 * if needed. An id `bp` would refuse gets `INVALID_PARAMS`, an existing
 * entry `PLANE_EXISTS`. A `plane.changed` follows.
 */
export const PlaneCreateDraftParams = Schema.Struct({
  id: Schema.String,
});
export type PlaneCreateDraftParams = typeof PlaneCreateDraftParams.Type;

/**
 * `plane.create`: starts a job of kind `plane.create`, which runs
 * `bp --stdin --json --progress-fd 3` with `args` as its request.
 */
export const PlaneCreateParams = Schema.Struct({
  /**
   * `bp`'s `PlaneCreateRequest`, opaque; the daemon tags it with
   * `"action": "plane_create"`. Not an object gets `INVALID_PARAMS`.
   */
  args: Schema.Unknown,
});
export type PlaneCreateParams = typeof PlaneCreateParams.Type;

/** The reply to `plane.create`: the job that builds the plane. */
export const PlaneCreateResult = Schema.Struct({
  job: Schema.String,
});
export type PlaneCreateResult = typeof PlaneCreateResult.Type;

/** `plane.dispatch`: one `bp` `Request`, run as `bp --stdin --json`. */
export const PlaneDispatchParams = Schema.Struct({
  request: Schema.Unknown,
});
export type PlaneDispatchParams = typeof PlaneDispatchParams.Type;

/**
 * `bp`'s `Response`, from an exit of `0` or `3`. Any other exit with an
 * error envelope is `BP_REFUSED`; anything else is an internal error naming
 * the cause.
 */
export const PlaneDispatchResult = Schema.Struct({
  response: Schema.Unknown,
});
export type PlaneDispatchResult = typeof PlaneDispatchResult.Type;

/**
 * The `plane` capability's `info` in `hello`: what `bp --version --json`
 * answered at startup.
 */
export const PlaneInfo = Schema.Struct({
  bp: BpVersion,
});
export type PlaneInfo = typeof PlaneInfo.Type;

/** What a sidebar row is. */
export const PlaneKind = openLiterals("unknown", ["plane", "draft", "gone", "unknown"]);
export type PlaneKind = typeof PlaneKind.Type;

/** Why the last `bp list` failed. */
export const PlaneListError = Schema.Struct({
  /**
   * `bp`'s error envelope when it refused, as with `BP_REFUSED`; absent
   * when `bp` could not be run.
   */
  envelope: withDefault(Schema.Unknown, null),
  message: Schema.String,
});
export type PlaneListError = typeof PlaneListError.Type;

/** One member of a plane. */
export const PlaneMember = Schema.Struct({
  /** `@project` or a repo path, as `bp create` takes it. */
  member: Schema.String,
  /** The member's worktree, absolute: what `git.*` takes. */
  path: Schema.String,
});
export type PlaneMember = typeof PlaneMember.Type;

/** One project registered with `bp`. */
export const Project = Schema.Struct({
  /** Without the `@`. */
  name: Schema.String,
  /** `false` also for a project whose `project.toml` did not parse. */
  sourceRepoPresent: Schema.Boolean,
});
export type Project = typeof Project.Type;

/** The reply to `plane.projects`: `bp project list`, sorted by name. */
export const PlaneProjectsResult = Schema.Struct({
  projects: Schema.Array(Project),
});
export type PlaneProjectsResult = typeof PlaneProjectsResult.Type;

/** One sidebar row. */
export const PlaneRow = Schema.Struct({
  /**
   * `bp list`'s finding tags, such as `member_worktree_missing`; empty
   * unless `kind` is `plane`.
   */
  findings: Schema.Array(Schema.String),
  /** The plane root's name. */
  id: Schema.String,
  kind: PlaneKind,
  /** In plane file order; empty unless `kind` is `plane`. */
  members: Schema.Array(PlaneMember),
  /** The plane root, absolute. */
  root: Schema.String,
});
export type PlaneRow = typeof PlaneRow.Type;

/**
 * The reply to `plane.list` and the `plane.changed` event: every plane and
 * draft in the planes directory, sorted by id.
 */
export const PlanesModel = Schema.Struct({
  /** The last `bp list` failed; `planes` keeps what the one before found. */
  listError: withDefault(Schema.NullOr(PlaneListError), null),
  planes: Schema.Array(PlaneRow),
  planesDir: Schema.String,
  planesDirExists: Schema.Boolean,
  /**
   * When `bp list` last answered, in Unix milliseconds; absent until it
   * first has, and a `plane.changed` follows.
   */
  refreshedAt: withDefault(Schema.NullOr(Schema.Int.check(Schema.isGreaterThanOrEqualTo(0))), null),
});
export type PlanesModel = typeof PlanesModel.Type;

/** A JSON-RPC request: answered by exactly one [`Response`] with the same `id`. */
export const Request = Schema.Struct({
  id: Id,
  jsonrpc: Schema.String,
  method: Schema.String,
  params: withDefault(Schema.Unknown, null),
});
export type Request = typeof Request.Type;

/** Settings with defaults applied and `${VAR}` expanded. */
export const Resolved = Schema.Struct({
  agentClaudeEnv: Schema.Record(Schema.String, Schema.NullOr(Schema.String)),
  capture: Capture,
  claudeCommand: ClaudeCommand,
  /** Only the variables the file names; `null` is unset. */
  env: Schema.Record(Schema.String, Schema.NullOr(Schema.String)),
  shell: Shell,
});
export type Resolved = typeof Resolved.Type;

/**
 * A JSON-RPC error. Protocol errors use [`RpcError::SERVER_ERROR`] and name
 * themselves in `data.code`; the numeric codes stay JSON-RPC's own.
 */
export const RpcError = Schema.Struct({
  code: Schema.Int,
  data: withDefault(Schema.NullOr(ErrorData), null),
  message: Schema.String,
});
export type RpcError = typeof RpcError.Type;

/** `id` is `null` only when the request it answers could not be read. */
export const Response = Schema.Union([
  Schema.Struct({
    id: withDefault(Schema.NullOr(Id), null),
    jsonrpc: Schema.String,
    result: Schema.Unknown,
  }),
  Schema.Struct({
    error: RpcError,
    id: withDefault(Schema.NullOr(Id), null),
    jsonrpc: Schema.String,
  }),
]);
export type Response = typeof Response.Type;

/**
 * The result of `session.busy`: busy when the terminal's foreground process
 * is not the shell, and then that process's name.
 */
export const SessionBusyResult = Schema.Struct({
  busy: Schema.Boolean,
  processName: withDefault(Schema.NullOr(Schema.String), null),
});
export type SessionBusyResult = typeof SessionBusyResult.Type;

/** The reply to `session.list`. */
export const SessionListResult = Schema.Struct({
  sessions: Schema.Array(Session),
});
export type SessionListResult = typeof SessionListResult.Type;

/**
 * The agent an agent terminal launches. `resume` continues that agent
 * session; one live elsewhere gets `AGENT_LIVE`. The agent starts in `cwd`,
 * which may lie outside the root; without it, a resumed agent session
 * starts where the daemon knows it ran, else in the root. A `cwd` that is
 * not a directory makes the session `spawnFailed { error }` with its agent
 * link kept, so `session.restart` works once the directory is back.
 */
export const SessionOpenAgent = Schema.Struct({
  cwd: withDefault(Schema.NullOr(Schema.String), null),
  kind: Schema.String,
  resume: withDefault(Schema.NullOr(Schema.String), null),
});
export type SessionOpenAgent = typeof SessionOpenAgent.Type;

/**
 * `session.open`: `root` must be an existing directory. `env` is set on top
 * of the daemon's login-shell environment. Without `agent` the session runs
 * the login shell; with it, it is an agent terminal.
 */
export const SessionOpenParams = Schema.Struct({
  agent: withDefault(Schema.NullOr(SessionOpenAgent), null),
  env: withDefault(Schema.NullOr(Schema.Record(Schema.String, Schema.String)), null),
  name: withDefault(Schema.NullOr(Schema.String), null),
  plane: withDefault(Schema.NullOr(Schema.String), null),
  root: Schema.String,
});
export type SessionOpenParams = typeof SessionOpenParams.Type;

/**
 * Names one session: the params of `session.close`, `session.restart` and
 * `session.busy`, and the `session.removed` event.
 */
export const SessionRef = Schema.Struct({
  session: Schema.String,
});
export type SessionRef = typeof SessionRef.Type;

/** `session.rename`: no `name` clears it. Replies with [`SessionResult`]. */
export const SessionRenameParams = Schema.Struct({
  name: withDefault(Schema.NullOr(Schema.String), null),
  session: Schema.String,
});
export type SessionRenameParams = typeof SessionRenameParams.Type;

/** The result of `session.open`, and the `session.changed` event. */
export const SessionResult = Schema.Struct({
  session: Session,
});
export type SessionResult = typeof SessionResult.Type;

/** In `[env]` and `[agent.claude.env]`, `false` unsets the variable. */
export const SettingValue = Schema.Union([
  Schema.String,
  Schema.Boolean,
  Schema.Int,
]);
export type SettingValue = typeof SettingValue.Type;

/** The file as it is now, saved edits not yet in effect included. */
export const SettingsFile = Schema.Struct({
  /** The TOML document as JSON; `null` unless the file parses. */
  document: withDefault(Schema.Unknown, null),
  status: FileStatus,
});
export type SettingsFile = typeof SettingsFile.Type;

/** The file as this daemon instance loaded it at startup. */
export const SettingsLoaded = Schema.Struct({
  revision: withDefault(Schema.NullOr(Schema.String), null),
  status: FileStatus,
  warnings: Schema.Array(SettingsWarning),
});
export type SettingsLoaded = typeof SettingsLoaded.Type;

/** The reply to `settings.get` and `settings.set`. */
export const Settings = Schema.Struct({
  /** What is running. */
  effective: Resolved,
  file: SettingsFile,
  /** What this daemon instance started with. */
  loaded: SettingsLoaded,
  /**
   * The file now, resolved against this instance's login-shell capture.
   * Its `capture.status` is the capture it was resolved against, not a
   * prediction of the next start's.
   */
  next: NextSettings,
  path: Schema.String,
  /** The file differs from what this instance loaded. */
  pendingRestart: Schema.Boolean,
  /** A hash of the file's bytes; `null` while the file is missing. */
  revision: withDefault(Schema.NullOr(Schema.String), null),
});
export type Settings = typeof Settings.Type;

/** One edit; `path` is the TOML key path, such as `["terminal", "shell"]`. */
export const SettingsOp = Schema.Union([
  Schema.Struct({
    op: Schema.Literal("set"),
    path: Schema.Array(Schema.String),
    value: SettingValue,
  }),
  Schema.Struct({
    op: Schema.Literal("remove"),
    path: Schema.Array(Schema.String),
  }),
]);
export type SettingsOp = typeof SettingsOp.Type;

/**
 * `settings.set`: `ops` apply all or none. `revision` is the one the client
 * last read (`null` for a missing file); a mismatch is `SETTINGS_CHANGED`.
 * A write that would leave the file unloadable, or any write to an
 * `invalid` / `newerVersion` file, is `INVALID_PARAMS` with `SETTINGS_INVALID`.
 */
export const SettingsSetParams = Schema.Struct({
  ops: Schema.Array(SettingsOp),
  revision: withDefault(Schema.NullOr(Schema.String), null),
});
export type SettingsSetParams = typeof SettingsSetParams.Type;

/**
 * `fs.watch` and `git.watch`: replaces this connection's scope of the
 * module; `[]` stops. Only paths new to the scope get an initial event.
 */
export const WatchParams = Schema.Struct({
  paths: Schema.Array(Schema.String),
});
export type WatchParams = typeof WatchParams.Type;
