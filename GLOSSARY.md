# bitplane

The shared vocabulary of the bitplane stack: a set of small tools (`bp`, `bitplane-sessiond`, `bitplane-gateway`, `bitplane-cc`) that create planes and run agent sessions in them. This file is the source of the terms the protocol's spec uses; no other repo copies it. A term only one tool uses is defined in that tool's docs on [bitplane.cloud](https://bitplane.cloud/docs/introduction/glossary).

## Stack and access

**Host**:
A place where one daemon runs and keeps its sessions, such as your laptop, a server or a container.
_Avoid_: Machine (when meaning the host), server, box

**Host id**:
The name a gateway knows a host by; unique within that gateway's host list, so the same host may have different ids on different gateways.
_Avoid_: Host name, alias

**User**:
A human using any of the bitplane tools; holds one or more identities.
_Avoid_: Person, account

**Identity**:
A named principal the gateway knows, such as `alice`, `team-a` or `ci-bot`, that the access list grants hosts to; bots have identities but no user.
_Avoid_: User (when meaning the principal), principal, account

**Access list**:
In shared mode, the gateway's mapping of identities to the hosts they may reach; the only boundary between identities, since everyone on a host is fully trusted there.

**Gateway**:
The service that reaches the hosts on its host list and routes clients to their daemons.

**Client**:
Any program that connects to a gateway or a daemon and sends it requests, such as an app, a chat bot or a CI job.
_Avoid_: Frontend, UI

**Personal mode**:
A gateway serving one user and their own hosts, with the single implicit identity `local`.

**Shared mode**:
A gateway serving many users of one organisation, who sign in through an auth plugin; not built yet.

## Sessions

**Daemon**:
The long-lived `bitplane-sessiond` of a host; it owns that host's sessions and jobs, and there is exactly one per host.
_Avoid_: Host agent, server, per-user daemon, sessiond (when meaning the running process)

**Daemon instance**:
One running `bitplane-sessiond` process; after an update the old instance hands its sessions over to the new one and exits.
_Avoid_: Daemon (when meaning one version's process), versioned daemon

**Daemon restart**:
Stopping the session daemon on request so a new daemon instance starts and restores every session; it is how saved settings and newly installed tools take effect.
_Avoid_: Restart (alone; that is restarting an exited session), reload

**Daemon update**:
A daemon restart that starts a newer daemon version, which takes over the old instance's sessions; it happens only when the user asks for it.
_Avoid_: Upgrade, auto-update

**Module**:
A part of the daemon that owns one namespace of protocol methods and events, such as `session` or `agent`; a host may lack one, and the client is told at hello. The root module owns `hello`, `daemon.shutdown`, `settings.*` and `job.*`, and every host has it.
_Avoid_: Plugin, service, component

**Session**:
One process with its own terminal, which may belong to a plane: a shell, or the agent itself in an agent terminal.
_Avoid_: Terminal, shell, tab

**Session root**:
The directory a session's shell starts in; for a plane's session, its plane root.
_Avoid_: Cwd, plane path, working directory

**Attachment**:
One client's live view of a session; a session may have several at once.
_Avoid_: Connection, subscription, client (when meaning the view)

**Job**:
A long-running operation on a host, with phases, a log and cancel, that outlives the client that started it; creating a plane is one.
_Avoid_: Create (as a noun), task, operation

**Agent session**:
One conversation of a coding agent such as Claude Code, run inside a session or by a module, and resumable by its own id.
_Avoid_: Session (when meaning the agent's conversation), chat

**Agent link**:
The record of which agent session a session last ran; restoring the session resumes that agent session.
_Avoid_: Agent binding, resume token

**Agent**:
The daemon's live record of one agent session: its kind, state, cwd, last error, tracking, and the session it runs in or the module that runs it.

**Agent state**:
Whether an agent is working or its conversation ended: resuming, idle, busy, waiting or exited.
_Avoid_: Busy session, Exited session (those are about a session's terminal, not the agent's turn or conversation)

**Agent terminal**:
A session whose PTY child is the agent itself, such as `claude`, with no shell.
_Avoid_: Claude terminal (except for the agent terminal of the claude kind)

## Planes

**Plane**:
A named set of `(project, branch)` worktrees sharing one lifecycle, on a single host, in one plane root; at most one worktree per project, and the plane itself has no branch.
_Avoid_: Worktree group, workspace, task, group, topic

**Plane root**:
`<planes-dir>/<plane-id>/`, the one directory holding a single plane's worktrees; its name is the plane id, so renaming a plane is moving it.
_Avoid_: Plane directory, plane path, plane folder

**Planes directory**:
The directory on a host under which plane roots are created, defaulting to `~/planes`; exactly one per host, though hosts can share one.

**Plane id**:
The name of a plane root, unique per host and mutable by design; generated ids start with the reserved `bp-` prefix.

**Member**:
One worktree in a plane, together with what it is a worktree of: a project or an ad-hoc repo.
_Avoid_: Worktree (on its own), project, repo (when meaning a plane's member)

**Draft**:
A directory in the planes directory with no `plane.toml` yet; sessions can be opened in it as in a plane, until `bp` turns it into one.
_Avoid_: Empty plane, pending plane

**Gone plane**:
A plane or draft that disappeared or was renamed after the daemon listed it, until its id comes back or the daemon restarts; its sessions keep running.
_Avoid_: Dead plane, orphan

## Projects

**Project**:
One repo registered with `bp`; the thing a plane can contain.
_Avoid_: Source repo (when meaning the project), repository, registry entry
