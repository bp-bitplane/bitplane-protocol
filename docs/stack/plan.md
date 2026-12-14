# bitplane stack — plan

The stack's rough implementation plan, approved on 2026-10-18 after a grilling session, and the context every milestone map shares. It was kept outside the repo until [Map: bitplane stack](https://github.com/bp-bitplane/bitplane-protocol/issues/1) was split into per-milestone maps on 2026-12-12. The plan is kept as written. Where a later decision overrode a line, the line is followed by *Superseded by* and the ticket that holds the current answer.

Repo table and diagrams: [stack overview](overview.md).

## Maps

Each milestone is a wayfinder map (label `wayfinder:map`) in this repo. Its decisions live in its tickets; the map indexes them.

| Map | State |
|---|---|
| [Map: M1 — bitplane-sessiond locally, with bitplane-cc moved onto it](https://github.com/bp-bitplane/bitplane-protocol/issues/42) | done |
| [Map: M1.1 — sessiond and cc settings](https://github.com/bp-bitplane/bitplane-protocol/issues/43) | done |
| [Map: M2 — personal gateway over system SSH](https://github.com/bp-bitplane/bitplane-protocol/issues/44) | decisions done, spec next |
| [Map: M2.1 — cc in the tray and a second agent backend](https://github.com/bp-bitplane/bitplane-protocol/issues/45) | decisions only |
| [Map: M2.5 — gateway auth](https://github.com/bp-bitplane/bitplane-protocol/issues/46) | decisions only |
| [Map: M3 — Docker driver](https://github.com/bp-bitplane/bitplane-protocol/issues/47) | decisions only |
| [Map: M4 — shared mode](https://github.com/bp-bitplane/bitplane-protocol/issues/48) | decisions only |
| [Map: adjutant](https://github.com/bp-bitplane/bitplane-protocol/issues/33) | charting (feature map) |
| [Map: mobile client](https://github.com/bp-bitplane/bitplane-protocol/issues/49) | decisions only (feature map) |
| [Map: bitplane stack](https://github.com/bp-bitplane/bitplane-protocol/issues/1) | closed, history |

## Working on the maps

- **Domain.** A stack of simple tools composed into agent setups: `bp` (planes), `bitplane-sessiond` (sessions on a host), `bitplane-gateway` (`bpg-server` + `bpg`: hosts, transport, routing), `bitplane-protocol` (wire schema), `bitplane-cc` (UI). Use cases: local dev, remote server, container.
- **Read first.** This plan holds every decision settled before charting: treat it as input, not as open questions, minus the superseded lines.
- **Vocabulary.** bitplane's `CONTEXT.md` (`bp-bitplane/bitplane-cli/CONTEXT.md`) and bitplane-cc's `GLOSSARY.md` are binding. **host** is the place planes live (local, server, container); "realm" is not used. cc's **session**, **agent session** and **agent link** carry over to the daemon.
- **Skills every session should consult.** `grilling` and `domain-modeling`.
- **Standing preferences.** Plan, don't do. Tools talk only through documented interfaces.
- **Prior art** in bitplane's own map: `bp-bitplane/bitplane-cli/.alfonz/issues/bitplane-architecture/` (esp. `02-prior-art-remote-servant-bootstrap`, `01-prior-art-worktree-managers`).

## Milestone labels

Tickets a milestone needs, open or closed, carry its label in their repo: `M1`, `M1.1`, `M2`, `M2.1`, `M2.5`, `M3`, `M4`. The milestone's `/to-spec` starts from them. Feature maps use their own label (`Adjutant`, `Mobile`).

## Unscheduled

Ruled out of a milestone, with no milestone yet.

- **Service setup for a gateway** — the user runs and supervises a remote gateway ([The gateway's host registry and the bpg CLI](https://github.com/bp-bitplane/bitplane-gateway/issues/3)).
- **Hot reload of settings files** — M1.1 reads `settings.toml` at startup only and offers a daemon restart instead.
- **Per-plane and per-project env** — M1.1 has host-wide `[env]` and `[agent.claude.env]` only.
- **sessiond settings other than env and launching** — scrollback size and knobs unrelated to launching wait for a need ([sessiond settings beyond env](https://github.com/bp-bitplane/bitplane-sessiond/issues/56)).
- **[Upstream the libghostty-vt formatter gaps](https://github.com/bp-bitplane/bitplane-protocol/issues/7)** — M1 accepts the gap ([Primary screen under an alt-screen app](https://github.com/bp-bitplane/bitplane-sessiond/issues/8)).
- **Opening remote planes in an editor** — M2 opens only local planes in VS Code ([Opening a remote plane in an editor](https://github.com/bp-bitplane/bitplane-cc/issues/64)).

---

# bitplane stack — rough implementation plan

A stack of simple tools, one responsibility each, that can be composed into different agent setups: a local multi-agent workspace (Orca-like), a GUI client (T3 Code-like), or a centralized remote setup for company employees. Each tool stands alone and talks to the others only through documented interfaces. The tools are a public building kit; the setups built on top are their first proof.

Use cases driving the design:

1. Local development.
2. Development on a remote server.
3. Development inside a container.

## Decisions

### Shape of the stack

- **Building kit first.** Every tool is usable alone; products built on top prove the split.
- **Separate binaries, documented interfaces.** Tools talk via CLI + JSON, stdio, or sockets — never by importing each other's internals. `bitplane-protocol` is shared because it holds definitions only.
- **Open source core.** Company concerns (SSO, quotas, audit) plug into the gateway; they are not in the core.
- **Reframe, not pivot.** `bitplane` and `bitplane-cc` become the first pieces of the stack.
- **Hosts:** Linux and macOS. No Windows (ConPTY would be its own project).

### Tools

| Repo | Binary | Responsibility |
|---|---|---|
| `bitplane` | `bp` | Planes. Stays local and stateless. `SshEngine` stays, limited to running `bp --json` over ssh as a CLI convenience. |
| `bitplane-sessiond` (new) | `bitplane-sessiond` | Long-lived daemon on every host: owns PTYs, keeps shells and agents alive across disconnects, multi-client attach, scrollback, agent-session tracking. Exposes `bp.dispatch`. Optional embedded SSH server. |
| `bitplane-gateway` (new) | `bpg-server`, `bpg` | Host registry, transport, bootstrap, routing by host id, identity in shared mode, Docker provisioning driver. |
| `bitplane-protocol` (new) | — | Wire protocol schema + Rust/TS types. Home of the stack's wayfinder map. |
| `bitplane-cc` | desktop app | UI only. One client path: the protocol, to the local daemon or to `bpg-server`. |

*Superseded:*
- sessiond's `bp.dispatch` is now `plane.dispatch`, one method of the `plane.*` module ([How sessiond is split into modules](https://github.com/bp-bitplane/bitplane-sessiond/issues/4)). The embedded SSH server is out of M2 ([How the gateway reaches a host's daemon over system SSH](https://github.com/bp-bitplane/bitplane-gateway/issues/5)) and waits for [Map: M3](https://github.com/bp-bitplane/bitplane-protocol/issues/47).
- M2 ships only `bpg-server`, configured by hand; no `bpg` CLI ([The gateway's host registry and the bpg CLI](https://github.com/bp-bitplane/bitplane-gateway/issues/3)).
- bitplane-protocol holds one map per milestone (see [Maps](#maps)).
- From M2, cc reaches every daemon, `local` included, only through a gateway; no direct socket client ([How cc gets a gateway, and who owns the local daemon](https://github.com/bp-bitplane/bitplane-cc/issues/62)).

- New tools are Rust; the client SDK for cc is TypeScript.
- **Host = realm.** "host" (bitplane's existing term) is the place planes live: local, server, container. No second word.
- **Agents:** Claude Code first, behind a small adapter in `bitplane-sessiond`. Agent integration (e.g. the resume hooks cc writes today) moves out of cc into the daemon.

### Session daemon

- Runs on each host and outlives every connection. Clients connect, list sessions, attach (scrollback + live output), and continue.
- `bitplane-sessiond connect` is a per-connection **bridge** from stdio to the daemon's Unix socket; it starts the daemon if absent.
  *Superseded by* [How the gateway reaches a host's daemon over system SSH](https://github.com/bp-bitplane/bitplane-gateway/issues/5): the bridge is `bitplane-sessiond stdio`, run once per host connection; probe and bootstrap only when it fails.
- **Lifecycle:** a systemd user service / launchd agent where available (with `loginctl enable-linger`), on-demand start otherwise; in a container the daemon is the main process.
  *Superseded by* [How a host is bootstrapped](https://github.com/bp-bitplane/bitplane-gateway/issues/2) (systemd template unit + linger; macOS LaunchAgent pending [Spike: does a launchd agent in user/<uid> survive SSH logout](https://github.com/bp-bitplane/bitplane-sessiond/issues/3)) and [How cc gets a gateway, and who owns the local daemon](https://github.com/bp-bitplane/bitplane-cc/issues/62) (the gateway owns every daemon, `local` included).
- **Multi-client attach:** several clients may attach to one session at once, any may type. Input arbitration and resize semantics: research ticket.
  *Superseded by* [What the session daemon must do, and what to build on](https://github.com/bp-bitplane/bitplane-sessiond/issues/1): any client may type, the latest active client wins resize.
- **Wraps `bp`:** `bp.dispatch` runs `bp --json` locally. cc uses it even locally, so it has one client path.
  *Superseded by* [How sessiond is split into modules](https://github.com/bp-bitplane/bitplane-sessiond/issues/4) and [`bp create` reports structured progress](https://github.com/bp-bitplane/bitplane-cli/issues/37): `plane.dispatch` runs the `bp` CLI with a `Request` on stdin.
- Build vs reuse is a research question (prior art: shpool, abduco/dtach, tmux control mode, zellij).
  *Superseded by* [What the session daemon must do, and what to build on](https://github.com/bp-bitplane/bitplane-sessiond/issues/1): built from scratch in Rust.

### Protocol

- JSON-RPC 2.0 for control; binary frames for PTY data with byte-ack flow control (reuse cc's ADR 0005 design).
  *Superseded by* [Source of truth for the protocol schema](https://github.com/bp-bitplane/bitplane-protocol/issues/2) (PTY frames hand-specified, see [frames](../frames.md)) and [Moving bitplane-cc onto the session daemon](https://github.com/bp-bitplane/bitplane-cc/issues/26) (a new ADR supersedes cc ADRs 0004 and 0005).
- Same message shapes on every hop: Unix socket or stdio to the daemon, WebSocket from client to gateway. The gateway adds a host id, not a new API.
  *Superseded by* [How cc talks to the gateway over a WebSocket](https://github.com/bp-bitplane/bitplane-gateway/issues/4): one `/ws` connection speaking only `gateway.*`, and one connection per host on `/ws/hosts/<id>`, relayed at the byte level.
- `bitplane-protocol` is versioned independently; every connection starts with a version handshake. The gateway bootstraps `bp` + daemon versions matching its protocol version.
  *Superseded by* [How a host is bootstrapped](https://github.com/bp-bitplane/bitplane-gateway/issues/2) (the gateway embeds the daemon and requires an exact version match) and [How cc gets a gateway, and who owns the local daemon](https://github.com/bp-bitplane/bitplane-cc/issues/62) (cc and gateway match on the protocol major only).

### Gateway

- **Owns the network.** bp stays a local utility.
- **One binary, two modes:** personal (your laptop/devbox, your hosts) and shared (central, multi-user; identity via plugin).
- **Proxies everything,** PTY bytes included: one place for auth, audit and NAT traversal.
- **Stores only the host registry** (id, how to reach it, credentials). Never caches planes or sessions — ask the host.
  *Superseded by* [The gateway's host registry and the bpg CLI](https://github.com/bp-bitplane/bitplane-gateway/issues/3): in M2 the registry is a hand-written `config.toml` (`[hosts.<id>]` with `destination`/`ssh_args`), with no credentials of its own.
- **Every host looks like an SSH host from outside.** Per-host transport, user-configurable:
  - `system` — OpenSSH `ssh` binary against the host's `sshd`, using the user's keys and config. A preset of `command`.
  - `embedded` — the gateway's own SSH client and keypair, against an SSH server built into `bitplane-sessiond serve --ssh`. That server accepts only the bitplane subsystem: no shell, no scp.
  - `command` — any argv yielding a byte stream (`kubectl exec`, `docker exec`, …); escape hatch.
  - `local` — Unix socket.

  *Superseded:* M2 has `system` only; `embedded` and `command` move to [Map: M3](https://github.com/bp-bitplane/bitplane-protocol/issues/47) ([How the gateway reaches a host's daemon over system SSH](https://github.com/bp-bitplane/bitplane-gateway/issues/5)). `local` goes through the same `stdio` child path as a remote host ([How cc gets a gateway, and who owns the local daemon](https://github.com/bp-bitplane/bitplane-cc/issues/62)).
- **Defaults:** personal mode + server host → `system`; Docker-provisioned host → `embedded`; shared mode → `embedded` everywhere (the company gateway has its own identity and never borrows an OS user's keys).
- **Embedded auth:** each gateway generates an ed25519 key; hosts trust it via `~/.config/bitplane/authorized_keys` (written at bootstrap over `system`, or mounted by the Docker driver). Host keys pinned on first use. In shared mode user identity travels inside the protocol, not in the SSH key.
  *Library chosen in* [Which embedded SSH library to use](https://github.com/bp-bitplane/bitplane-gateway/issues/1) (russh, ed25519 only, host key pinned); M3.
- **Bootstrap:** upload static musl `bp` + `bitplane-sessiond` for the host's arch into `~/.local/share/bitplane/bin/<version>/` over the transport; version check on every connect. Containers may bake the binaries in instead. Prior art: bitplane's `02-prior-art-remote-servant-bootstrap` (DevPod `inject.sh`).
  *Superseded by* [How a host is bootstrapped](https://github.com/bp-bitplane/bitplane-gateway/issues/2): six embedded targets (gnu/musl/Darwin × x86_64/aarch64), uploaded over `system` only, exact version match, one daemon per version.
- **v1 attaches to existing hosts.** Provisioning comes via drivers; the Docker driver is provisioning-only — create the container, mount binaries and the gateway's public key, publish the embedded SSH port, register the host as `embedded`. No `docker exec` at runtime.
- Personal mode auth: localhost only + token in a 0600 file. Real auth (OIDC/SSO) is a shared-mode plugin.
  *Superseded by* [The gateway's host registry and the bpg CLI](https://github.com/bp-bitplane/bitplane-gateway/issues/3): M2 has no auth and rejects requests carrying `Origin`; auth is [Gateway auth](https://github.com/bp-bitplane/bitplane-gateway/issues/7) on [Map: M2.5](https://github.com/bp-bitplane/bitplane-protocol/issues/46).

## Milestones

*Superseded by* [Maps](#maps), which adds M1.1, M2.1 and M2.5.

| | Milestone | Unlocks |
|---|---|---|
| M1 | `bitplane-sessiond` locally; cc moves PTYs, agent resume and `bp` calls into it | Use case 1; sessions survive cc restarts; protocol proven before networking |
| M2 | `bpg-server` personal mode, `system` and `embedded` ssh hosts, bootstrap | Use case 2 |
| M3 | Docker provisioning driver | Use case 3 |
| M4 | Shared mode: multi-user, auth plugin, audit | Company setup |

M2 reaches hosts over `system` only; `embedded` moved to M3 ([How the gateway reaches a host's daemon over system SSH](https://github.com/bp-bitplane/bitplane-gateway/issues/5)).

## Handoff

Wayfinder map: bitplane stack. Destination: build-ready specs for M1–M2; M3–M4 stay at the level of the decisions above.

*Superseded by* [Maps](#maps).
