# bitplane stack — overview

**Historical record.** For how the stack works today, see [System architecture](https://bitplane.cloud/docs/architecture/overview).

Written on 2026-10-18 with the [plan](plan.md) and kept as written. Where a later decision overrode a part, it is followed by *Superseded by* and the ticket that holds the current answer.

Simple tools, one responsibility each, talking only through documented interfaces.
Use cases: local dev, dev on a remote server, dev inside a container.

## Repos

| Repo | Binary | Runs where | Responsibility | Never does |
|---|---|---|---|---|
| `bitplane` | `bp` | every host | Planes: create/track/destroy sets of git worktrees. `SshEngine` = thin `bp --json` over ssh, CLI convenience only. | Run agents, hold sessions, network beyond that pass-through |
| `bitplane-sessiond` *(new)* | `bitplane-sessiond` | every host, long-lived daemon | Sessions: owns PTYs, keeps shells/agents alive across disconnects, multi-client attach, scrollback, agent-session tracking (Claude Code resume). Wraps `bp` via `bp.dispatch`. Optional embedded SSH server (bitplane subsystem only). | Know about other hosts, users or the gateway |
| `bitplane-gateway` *(new)* | `bpg-server`, `bpg` | your machine (personal) or a central server (shared) | Hosts: registry, transport (system ssh / embedded ssh / command), bootstrap of `bp` + `sessiond`, routing by host id, identity (shared mode, plugin). Docker driver = provisioning only. | Cache planes or sessions; add new API — it speaks the sessiond protocol plus a host id |
| `bitplane-protocol` *(new)* | — (library) | — | Wire protocol: JSON-RPC 2.0 control + binary PTY frames with byte-ack flow control. Schema + Rust/TS types, no logic. Hosts the stack's wayfinder map. | Contain behaviour |
| `bitplane-cc` | desktop app | your machine | UI: planes sidebar, tabs, tools. Client of local `sessiond` or of `bpg-server` — same protocol either way. | Own PTYs or agent integration (moves to `sessiond`) |

*Superseded:*
- `bp.dispatch` is `plane.dispatch` ([How sessiond is split into modules](https://github.com/bp-bitplane/bitplane-sessiond/issues/4)); the embedded SSH server waits for M3 ([How the gateway reaches a host's daemon over system SSH](https://github.com/bp-bitplane/bitplane-gateway/issues/5)).
- M2 ships `bpg-server` only, no `bpg` CLI, and `system` ssh only ([The gateway's host registry and the bpg CLI](https://github.com/bp-bitplane/bitplane-gateway/issues/3), gateway#5). The gateway adds its own `gateway.*` methods and per-host WebSocket paths ([How cc talks to the gateway over a WebSocket](https://github.com/bp-bitplane/bitplane-gateway/issues/4)).
- bitplane-protocol holds one map per milestone ([plan: Maps](plan.md#maps)).
- From M2, cc is a client of a gateway only, `local` included ([How cc gets a gateway, and who owns the local daemon](https://github.com/bp-bitplane/bitplane-cc/issues/62)).

## How it connects

```mermaid
flowchart LR
  subgraph me["Your machine"]
    cc["bitplane-cc<br/>(UI)"]
    bpg["bpg<br/>(CLI)"]
    gw["bpg-server<br/>(gateway)"]
    lsd["bitplane-sessiond<br/>(local daemon)"]
  end

  subgraph srv["Server host"]
    bridge["sessiond connect<br/>(bridge, per connection)"]
    sd["bitplane-sessiond<br/>(daemon)"]
    s1(["shell"])
    s2(["claude"])
    bp1["bp"]
  end

  subgraph ctr["Container host"]
    sd2["bitplane-sessiond<br/>(daemon + embedded SSH)"]
    s3(["claude"])
  end

  cc -- "unix socket" --> lsd
  cc -- "WebSocket" --> gw
  bpg -- "WebSocket" --> gw
  gw -- "system ssh" --> bridge
  bridge -- "unix socket" --> sd
  gw -- "embedded ssh" --> sd2
  sd --> s1
  sd --> s2
  sd --> bp1
  sd2 --> s3
```

- **Local dev** needs no gateway: cc talks straight to the local daemon.
- **Remote / container**: cc talks to `bpg-server`, which routes by host id. Every host looks like an SSH host from outside; system vs embedded SSH is a per-host setting.
- **The daemon outlives connections.** The bridge dies with the ssh connection; shells and agents keep running.

*Superseded (M2):*
- The bridge is `bitplane-sessiond stdio` ([How the gateway reaches a host's daemon over system SSH](https://github.com/bp-bitplane/bitplane-gateway/issues/5)).
- cc reaches the local daemon through a local gateway too, which starts it as a `stdio` child; "local dev needs no gateway" held for M1 only ([How cc gets a gateway, and who owns the local daemon](https://github.com/bp-bitplane/bitplane-cc/issues/62)).
- There is no `bpg` CLI in M2 ([The gateway's host registry and the bpg CLI](https://github.com/bp-bitplane/bitplane-gateway/issues/3)).
- The container host over embedded SSH is [Map: M3](https://github.com/bp-bitplane/bitplane-protocol/issues/47).

## Reconnecting to running work

```mermaid
sequenceDiagram
  participant cc as bitplane-cc
  participant gw as bpg-server
  participant d as sessiond on devbox

  Note over d: claude keeps working while you are away
  cc->>gw: connect (host = devbox)
  gw->>d: ssh → bridge → socket (starts daemon if absent)
  cc->>d: sessions.list
  d-->>cc: shell, claude
  cc->>d: sessions.attach(claude)
  d-->>cc: scrollback + live output
  cc->>d: input
```

*Superseded:* the methods are `session.list` and `session.attachment.*` ([Protocol v1: the method set](https://github.com/bp-bitplane/bitplane-protocol/issues/3)); cc connects on `/ws/hosts/<id>` ([How cc talks to the gateway over a WebSocket](https://github.com/bp-bitplane/bitplane-gateway/issues/4)), and the gateway bridges first, probing and bootstrapping only on failure ([How the gateway reaches a host's daemon over system SSH](https://github.com/bp-bitplane/bitplane-gateway/issues/5)).

## Milestones

*Superseded by* [plan: Maps](plan.md#maps).

| | Milestone | Unlocks |
|---|---|---|
| M1 | `bitplane-sessiond` locally; cc moves PTYs + agent resume into it | Local dev; sessions survive cc restarts |
| M2 | `bpg-server` personal mode, ssh host | Remote server dev |
| M3 | Docker provisioning driver | Container dev |
| M4 | Shared mode: multi-user, auth plugin, audit | Company setup |
