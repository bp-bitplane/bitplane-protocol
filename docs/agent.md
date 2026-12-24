---
title: Agents
---

# Agents

The `agent` module tracks the coding agents running on the host, in agent terminals or run by another module: what each is doing, and which conversation a terminal resumes. Its method and events are in the [Reference](/reference/daemon/agent); this page is how they behave together and with [sessions](session).

The module needs `session` (see [Capabilities](handshake#capabilities)). It is available whenever `session` is; a missing agent binary makes its **kind** unavailable, not the module.

## Concepts

- An **agent kind** names one coding agent, such as `claude`. `agent.list` lists the kinds this daemon runs, each with whether it can be launched on this host and, if not, why. Today a daemon runs exactly one kind, `claude`.
- An **agent terminal** is a session opened with `session.open { agent: { kind } }`: its PTY child is the agent itself, with no shell. `Session.agent` marks it. A regular terminal is never tracked, even when the user starts an agent in it by hand.
- An **agent session** is one conversation of the agent, named by the agent's own id (`agentSession`). One agent terminal runs a succession of them: `/clear`, `/branch` or an in-session resume start a new one.
- An **agent** is the daemon's record of one agent session: its kind, state, `cwd`, `name`, `lastError`, tracking, and the `session` it runs in or the module that runs it (`runBy`). The daemon lists **at most one agent per session**: the one it last started.
- An agent that runs **in no terminal** is run by another module of the daemon. Its `session` is `null`, and `runBy` names the module and the agent's id there. See [Agents in no terminal](#agents-in-no-terminal).
- An agent terminal's **agent link** is the agent session that `session.restart` and a daemon restart resume, and where it ran. The link is daemon state and is not on the wire; a client sees it only through what a relaunch resumes.
- **Tracking** says where an agent's state comes from: `hooks`, the agent reporting each event to the daemon as it happens; `poll`, the daemon reading the agent's own registry of running agents because the hooks did not load; or `module`, the module that runs the agent reporting it. How hooks reach the daemon is internal to the host and not part of this protocol.

## Agent lifecycle

This is the lifecycle of an agent in an agent terminal; [Agents in no terminal](#agents-in-no-terminal) says what differs for the others.

```mermaid
stateDiagram-v2
  [*] --> resuming: launched resuming an agent session
  [*] --> idle: the agent reports its start
  [*] --> busy: adopted from the registry
  resuming --> idle: the agent reports its start or the registry adopts it
  idle --> busy: a prompt is submitted
  busy --> idle: the turn ends
  busy --> waiting: the agent needs permission or input
  waiting --> busy: the registry sees the turn go on
  waiting --> idle: the turn ends
  resuming --> exited: the process exits
  idle --> exited: the agent session ends
  busy --> exited: the agent session ends
  waiting --> exited: the agent session ends
  exited --> resuming: resumed in a session
  idle --> [*]: replaced in its session
  exited --> [*]: replaced in its session
```

**Appearing.** An agent in an agent terminal is listed when its agent session starts, not when the terminal opens:

- With hooks, on the agent's start report, `idle`, `tracking: "hooks"`.
- Launched resuming an agent session (`session.open` with `resume`, `session.restart`, or a daemon restart relaunching the link), at once, `resuming`. The same agent session already listed is updated in place, not added again.
- Without hooks, once the registry lists the terminal's agent with an id, `tracking: "poll"`, in whatever state the registry reports. The daemon waits 2 s after a launch for a start report before it reads the registry for this.

So an agent terminal can run for a while, or for good, with no agent listed. A client **MUST** handle an agent terminal without an agent.

**State.**

- `busy` is a turn running; `idle` is waiting for the next prompt; `waiting` is a turn blocked on the user, with `reason` `permission` or `input` from hooks, and `other` only from the registry.
- `lastError` is set when a turn ends on an API error, and polling never reports it. The next prompt clears it; a turn that ends normally does not.
- In an agent terminal, `name` comes only from the registry. It is never cleared once set.
- `tracking` changes from `poll` to `hooks` if a start report arrives later.
- The registry is authoritative: when it disagrees with the last hook, the next read wins, so a state reached by a hook can flip back for up to one poll. Any transition between `idle`, `busy` and `waiting` can come from a poll.

**Exit.** An agent becomes `exited` when the agent reports its session ended, its terminal's process exits or is replaced (`session.restart`), its process leaves the terminal (moved to the agent's background), or its session is closed. An exited agent stays listed.

**Replacement.** When an agent terminal starts a different agent session, the previous agent of that session, in any state, is removed with `agent.removed` before the new one's `agent.changed`. Otherwise `agent.removed` is sent only for an [agent in no terminal](#agents-in-no-terminal).

:::caution Open question

`resuming` has no timeout of its own. It ends on the start report, on the process exiting, or when the registry adoption after 2 s finds the agent with an id; a resumed agent without hooks whose registry entry has no id stays `resuming` while its process runs.

:::

## Agents in no terminal

A module can run an agent itself, without a PTY. Such an agent is in `agent.list` and `agent.changed` like any other, with `session: null`, `runBy: { module, id }` and `tracking: "module"`. It is listed, and its `state`, `name` and `lastError` change, when that module reports it: hooks, the registry and the agent link play no part.

`session: null` alone does not mean that an agent has exited:

| `session` | `runBy` | The agent |
| --- | --- | --- |
| an id | absent | runs, or last ran, in that session |
| `null` | set | is run by that module, in no terminal |
| `null` | absent | ran in a session that was closed, or was released by its module |

A client **MUST** read `state` to learn whether an agent has exited, and **MUST** accept a `runBy.module` it does not know: the agent's state still holds, but the client has no way to open it.

- **While the module has the agent open**, in any state and also between turns, `session.open` with `resume` gets [`AGENT_LIVE`](/reference/errors#AGENT_LIVE), without `detail.session`, since there is no session to name.
- **When the module releases the agent**, it stays listed as `exited`, without `runBy`, and can be resumed in a terminal like one whose session was closed. An agent that never had a turn has nothing to resume and is removed with `agent.removed` instead.

## Agent terminals

`session.open { agent: { kind, resume?, cwd? } }` opens an agent terminal. Its fields are documented on [`SessionOpenAgent`](/reference/types#SessionOpenAgent); together with the session they behave as follows.

- **Where it starts.** The agent starts in the first of: `cwd`; when resuming, where the daemon knows that agent session ran; the root. `cwd` may lie outside the root. Later launches of the session start where its link says.
- **Resuming.** `resume` **MUST** be an agent session id of letters, digits, `-` and `_` that does not start with `-` (else `-32602`). An agent session that is `resuming`, `idle`, `busy` or `waiting` in another session gets [`AGENT_LIVE`](/reference/errors#AGENT_LIVE), with that session in `detail.session`, and no session is created. An `exited` agent, including one whose session was closed, can be resumed anywhere; its agent moves to the new session. For an agent that a module runs, see [Agents in no terminal](#agents-in-no-terminal).
- **Launch failures.** An unknown kind, a kind whose binary is missing, or a `cwd` that is not a directory still creates the session, `spawnFailed { error }`, persisted with its link; `session.restart` launches it once the cause is fixed. A client **SHOULD** offer only kinds that `agent.list` reports `available`.
- **The link.** A launch resuming an agent session sets the link to it. Otherwise the link moves to a new agent session only once that agent session has had a turn, since an agent session with no conversation cannot be resumed; an agent session started by an in-session resume takes the link at once. Exiting never clears the link: only `session.close` forgets it. Without hooks, the link follows the registry's id once the registry sees it in a turn.
- **Restart.** `session.restart` of an agent terminal relaunches the agent resuming the link, or fresh without one. The agents the old process ran become `exited` first.
- **Exit.** When the agent exits, the session is `exited { code }` and its agent `exited`; the link stays, so `session.restart` resumes the conversation.
- **Close.** After `session.close`, the session's agent stays listed, `exited` with `session: null`.

:::caution Open question

`AGENT_LIVE` is checked only by `session.open`. `session.restart` of a session whose link is live in another session leaves it `spawnFailed`, with the `AGENT_LIVE` message as its `error` and no error code.

:::

:::caution Open question

A failed launch on `session.open` lists no agent, even when resuming. The same failure on a daemon restart lists the link's agent `exited` (see [Across daemon restarts](#across-daemon-restarts)).

:::

:::caution Open question

`cwd` is not checked to be absolute; a relative one resolves against the daemon's working directory.

:::

## Agent kinds

`agent.list` returns `kinds` and `agents` together. Each call resolves the kind's binary afresh, so installing or removing the agent shows without a daemon restart.

`agent.kind.changed` carries one kind's new status whenever a resolution finds it changed. Resolutions happen on `agent.list` and on every agent terminal launch, so the event can precede the `agent.list` response that found the change.

:::caution Open question

The daemon does not watch for the binary appearing or disappearing: until a client calls `agent.list` or something launches an agent terminal, `agent.kind.changed` does not fire.

:::

## Events

Every agent event is **broadcast** to every connection.

- `agent.changed` carries the whole agent after any change to it: listed, state, `lastError`, `name`, tracking, `runBy`, or its session moving or closing. It fires only when the agent actually changed, except that an agent session starting again (a resume, or a start report for the agent session already listed) always sends one. A client **SHOULD** replace its copy wholesale, keyed by `agentSession`.
- `agent.removed` drops an agent: its session started another agent session, or its module released it before its first turn.
- `agent.kind.changed`: see [Agent kinds](#agent-kinds).

A client **MAY** keep its agent list current from `agent.list` plus these events alone.

## Ordering and concurrency

- The agent module follows the session module, so its events can run ahead of or behind the session's. A client **MUST** accept an `agent.changed` naming a session it has not seen yet: `session.open` with `resume` emits the `resuming` agent before the response and before that session's `session.changed`.
- On `session.close`, `session.removed` comes first, then `agent.changed` with `session: null`.
- On process exit, the session's `session.changed` (`exited`) and the agent's `agent.changed` (`exited`) arrive in either order; the agent's own end report can precede both.
- A turn ending (`busy` to `idle` or `waiting`) updates the `lastActiveAt` of the agent's session, if it runs in one, which sends a `session.changed` after the `agent.changed`.
- Hooks change state at once. The registry is read every 3 s while any agent in a terminal is `busy`, `waiting` or tracked by poll, every 30 s while any is live, and not at all otherwise. A client **SHOULD NOT** depend on these intervals.
- Agents whose session was closed, or that their module released, stay listed until the daemon restarts.

### Across daemon restarts

The daemon does not persist agents, only each agent terminal's link. After a daemon restart (a new `instance` in [`hello`](handshake#the-hello-result)):

- An agent terminal that was running with a link is relaunched resuming it, and its agent is listed `resuming`. One without a link is relaunched fresh, with no agent until it starts.
- An agent terminal whose agent had exited comes back `exited` with no process; one whose root is gone comes back `exited` too, and one that cannot be launched `spawnFailed`. For each, the agent of its link is listed `exited`.
- Agents of closed sessions, and those their module released, are gone, with no `agent.removed`. An agent a module still has open is listed again when that module reports it. `name` and `lastError` are gone until the agent reports them again.

A client that sees a new `instance` **MUST** drop its agent list and call `agent.list`.

## Errors and recovery

| Situation | What the client gets | What it should do |
| --- | --- | --- |
| Resuming an agent session live in another session | `AGENT_LIVE` with `detail.session` | Show that session instead |
| Resuming an agent session that a module has open | `AGENT_LIVE` without `detail.session` | Say that it is open there; it can be resumed once the module releases it |
| A malformed `resume` id | `-32602` | Fix the id; nothing was created |
| The kind cannot be launched | `available: false` with `error`; the session `spawnFailed` | Show the error; `session.restart` once fixed |
| The agent's `cwd` is not a directory | the session `spawnFailed`, link kept | `session.restart` once the directory is back |
| The agent's hooks did not load | `tracking: "poll"` | Warn that state is coarse and lags; no `lastError` |
| The agent of an agent terminal exited | the agent `exited`, the session `exited` | Offer `session.restart` to resume |
| The `session` module is unavailable | [`MODULE_UNAVAILABLE`](/reference/errors#MODULE_UNAVAILABLE) on `agent.list` | Hide agent features |
| The daemon restarted | a new `instance` | Re-list agents and sessions |

## Example: open, work, clear

1. `agent.list` → `kinds: [{ kind: "claude", available: true }]`.
2. `session.open { root, agent: { kind: "claude" } }` → the session, `running`, with `agent: { kind: "claude" }`; `session.changed` follows.
3. `agent.changed`: agent `A`, `idle`, `tracking: "hooks"`, in that session.
4. The user submits a prompt: `agent.changed` `A` `busy`; then `A` `idle`, and `session.changed` with a new `lastActiveAt`.
5. The user types `/clear`: `agent.removed { agentSession: A }`, then `agent.changed` agent `B`, `idle`. The link moves to `B` once `B` has a turn.
6. The user types `/exit`: `agent.changed` `B` `exited`, `session.changed` `exited`. `session.restart` relaunches resuming `B` (or `A`, if `B` never had a turn): `agent.changed` `resuming`, then `idle`.

See the method's examples in the [Reference](/reference/daemon/agent).

## Open questions

The boxes above, and:

:::caution Open question

The agent link is not on the wire: a client cannot tell what `session.restart` of an exited agent terminal will resume, or whether it will start fresh.

:::
