// PROTOTYPE: the adjutant.* method set, v1 draft. Types only, nothing runs.
// Question: https://github.com/bp-bitplane/bitplane-protocol/issues/34
// Agreed. The real contract is written as Effect schemas, with these types derived from them.
// Home: `@bitplane/adjutant-client` in the bitplane-adjutant repo; adjutant and cc both depend on it.

/** AG-UI / TanStack JSON. sessiond and cc's Rust half never look inside. */
type Opaque = unknown;

// ── Methods (client → sessiond → adjutant) ──────────────────────────────

export interface Methods {
  /** The open Adjutant sessions, and from now on the scoped events below. Like gateway.hosts.watch. */
  "adjutant.watch": { params: void; result: { sessions: AdjutantSession[]; kinds: Kind[] } };

  /** The closed Adjutant sessions of a plane, newest first. */
  "adjutant.closed": { params: { root: string }; result: { sessions: AdjutantSession[] } };

  /** A new Adjutant session, or the closed one named by `resume`. Runs nothing yet. */
  "adjutant.open": {
    /** `kind` is required for a new session; a resumed one keeps its own. */
    params: { root: string; plane?: string; kind?: AgentKind; resume?: AdjutantSessionId };
    result: { session: AdjutantSession };
    errors: "NOT_FOUND" | "AGENT_LIVE";
  };
  "adjutant.rename": { params: Ref & { name: string | null }; result: { session: AdjutantSession } };
  /** Cuts a running turn and drops the session from the list. The transcript stays. */
  "adjutant.close": { params: Ref; result: {} };

  /** Starts a turn; answers once it is accepted, not when it ends. */
  "adjutant.send": {
    params: Ref & {
      /** Minted by the client, so it can stop a turn before the response arrives. */
      run: RunId;
      /** Only the new user message, never the transcript. */
      message: Opaque;
      /** Kept as the session's settings for the next turns. */
      settings?: Settings;
    };
    result: {};
    /** UNSUPPORTED_COMMAND: `/clear` and its aliases, which never reach Claude. */
    errors: "TURN_RUNNING" | "AGENT_LIVE" | "ROOT_GONE" | "UNSUPPORTED_COMMAND";
  };
  /** Does nothing when the run already ended. */
  "adjutant.stop": { params: Ref & { run: RunId }; result: {} };
  /** The first answer wins. After 24 h without one, adjutant denies. */
  "adjutant.answer": {
    params: Ref & { ask: AskId; answer: Answer };
    result: {};
    errors: "ASK_GONE";
  };

  /** One view of a session: the stored conversation in the result, then its running turn from the
   *  start and everything after, as `adjutant.event`. No gap between the two. */
  "adjutant.attachment.open": {
    params: Ref & { limit?: number };
    result: {
      /** Allocated by sessiond; valid on this connection. */
      attachment: number;
      session: AdjutantSession;
      /** TanStack's ChatHydrationResult: messages, activeRun, page. */
      history: Opaque;
      skills: string[];
      usage: Usage | null;
    };
  };
  "adjutant.attachment.close": { params: { attachment: number }; result: {} };
  /** Older messages, a page at a time. */
  "adjutant.history": { params: Ref & { before: string; limit?: number }; result: { history: Opaque } };
}

// ── Events ──────────────────────────────────────────────────────────────

export interface Events {
  // To connections that called adjutant.watch.
  "adjutant.changed": { session: AdjutantSession };
  "adjutant.removed": Ref;
  /** adjutant exited; every attachment and watch is gone. Watch and attach again. */
  "adjutant.stopped": { error: string };

  // To the connection that owns the attachment.
  "adjutant.event": { attachment: number; run: RunId; offset: number; event: Opaque };
  /** The client was too slow, or the session was closed. */
  "adjutant.attachment.ended": { attachment: number; reason: "behind" | "closed" };
}

// ── Types ───────────────────────────────────────────────────────────────

type AdjutantSessionId = string; // also TanStack's threadId
type AgentSessionId = string; // Claude's own
type AgentKind = string; // as in the protocol's `agent.list`; v1 has only "claude"
type RunId = string;
type AskId = string;
interface Ref { session: AdjutantSessionId }

export interface AdjutantSession {
  id: AdjutantSessionId;
  /** The harness it uses now. v1 has no way to change it, but clients must not rely on that. */
  kind: AgentKind;
  /** Minted at open and passed to `claude --session-id`, so it is never null in v1. It can change:
   *  find the session's agent in `agent.list` by `runBy.id`, which is this session's `id`. */
  agentSession: AgentSessionId;
  root: string;
  plane?: string;
  /** The user's name, else the start of the first message. */
  name: string | null;
  settings: Settings;
  createdAt: number;
  lastActiveAt: number;
}

export interface Settings { model?: string; effort?: string; permissionMode?: string }
/** One harness, and whether a session of it can be opened on this host. */
export interface Kind { kind: AgentKind; available: boolean; error?: string; options: Options }
/** What cc's dropdowns offer for one kind. */
export interface Options { models: Option[]; efforts: Option[]; permissionModes: Option[] }
export interface Option { value: string; label: string }
export interface Usage { contextUsed?: number; contextSize?: number; costUsd?: number }

/** Travels in the stream as AG-UI CUSTOM `adjutant.ask`, then `adjutant.answered { ask, answer }`. */
export interface Ask {
  id: AskId;
  toolCallId: string;
  kind: "tool" | "plan"; // later: "question"
}
export type Answer =
  /** `permissionMode`: for a plan, the mode to go on in. It becomes the session's setting. */
  | { kind: "allow"; permissionMode?: string }
  | { kind: "deny"; message?: string };

// ── Agent state ───────────────────────────────────────────────────

/** adjutant → sessiond only, never forwarded: sessiond turns it into the agent's `agent.changed`. */
export interface ToSessiond {
  "adjutant.agent": {
    session: AdjutantSessionId;
    kind: AgentKind;
    agentSession: AgentSessionId;
    cwd: string;
    name?: string;
    state: { kind: "idle" | "busy" | "exited" } | { kind: "waiting"; reason: "permission" | "input" };
    lastError?: { error: string; message?: string };
  };
}

/** What the protocol's `Agent` gains. Nothing in it names adjutant. */
export interface AgentAdditions {
  /** Unchanged type; null now also means "runs in no terminal". */
  session: string | null;
  /** The module that runs the agent when no terminal does, and its id there. */
  runBy?: { module: string; id: string };
  /** `module`: reported by the module that runs it. */
  tracking: "hooks" | "poll" | "module";
}

// ── Errors ──────────────────────────────────────────────────────────────

/** adjutant's own errors. One outer code, because a protocol reader turns a code it does not know
 *  into UNKNOWN and drops its name; `detail` survives. AGENT_LIVE, ROOT_GONE, NOT_FOUND and
 *  MODULE_UNAVAILABLE stay the protocol's. */
export interface AdjutantError {
  code: -32000;
  message: string;
  data: {
    code: "ADJUTANT";
    detail: { code: "UNKNOWN_ADJUTANT_SESSION" | "TURN_RUNNING" | "UNSUPPORTED_COMMAND" | "ASK_GONE" | "ADJUTANT_STOPPED" };
  };
}
