---
title: Handshake
---

# Handshake

Nothing on a connection means anything until both ends agree on a protocol version, so the first request on every connection is a handshake: [`hello`](/reference/daemon/root#hello) on a daemon connection, [`gateway.hello`](/reference/gateway/methods#gateway-hello) on a gateway connection.

```mermaid
sequenceDiagram
  participant C as client
  participant S as server
  C->>S: hello { protocolVersion, minProtocolVersion, client }
  alt ranges overlap
    S-->>C: result { protocolVersion, daemon, capabilities, settings }
    Note over C,S: requests, events and frames from here on
  else no overlap, or not hello first
    S-->>C: error (VERSION_MISMATCH, HELLO_REQUIRED, …)
    S--xC: connection closed
  end
```

## Version negotiation

Each end speaks a range of versions, from a minimum to a maximum. The client sends its range as `minProtocolVersion` and `protocolVersion` (the maximum). The server:

1. computes the newest version inside both ranges: `v = min(clientMax, serverMax)`, valid if `v ≥ max(clientMin, serverMin)`;
2. if there is one, **MUST** answer with `protocolVersion: v`, and both ends **MUST** speak `v` for the rest of the connection;
3. if there is none, **MUST** answer `VERSION_MISMATCH` with `detail: { minProtocolVersion, protocolVersion }` holding the server's own range, and close the connection.

A client that gets `VERSION_MISMATCH` from a daemon it ships can compare the ranges and offer to restart that daemon with its own version.

## Daemon connection

The client **MUST** send `hello` as its first message, and **MUST NOT** send anything else before the response arrives.

The daemon treats the first JSON frame as the handshake:

| First message | Response | Then |
| --- | --- | --- |
| `hello` with valid params and an overlapping range | the `hello` result | the connection is open |
| `hello` without params, or with params that don't decode | `-32602` | close |
| `hello` with no overlapping range | `VERSION_MISMATCH` | close |
| a request for any other method | `HELLO_REQUIRED`, with the request's `id` | close |
| a notification or a response | `HELLO_REQUIRED`, with `id: null` | close |
| invalid JSON | `-32700`, with `id: null` | close |
| any frame other than JSON | nothing | close |

The daemon **MUST** send the error response before it closes, and **MUST NOT** send events or frames before its `hello` response. Once the connection is open, a second `hello` gets `HELLO_REPEATED` and the connection stays open.

### The `hello` result

- `protocolVersion`: the negotiated version.
- `daemon`: `name` and `version` are for display. `instance` is random for each daemon process, so a reconnecting client can tell a dropped connection from a restarted daemon. `build` identifies the exact build, for a client that ships a daemon and wants to tell an older build still running.
- `capabilities`: one entry per daemon **module**, with whether this host can serve it (see below).
- `settings`: a summary of the host's settings file, enough to flag a problem without calling `settings.get`.

### Capabilities

A daemon's methods are grouped by namespace. The **root** methods are always available: `hello`, `daemon.shutdown`, `settings.*` and `job.*`. Every other namespace is a **module** and appears in `capabilities`:

| Module | Methods | Needs |
| --- | --- | --- |
| `session` | `session.*` | |
| `agent` | `agent.*` | `session` |
| `fs` | `fs.*` | |
| `git` | `git.*` | `git` on the host |
| `plane` | `plane.*` | `bp` on the host |

- An unavailable module carries a `reason` naming the fix. A module is unavailable when any module it needs is.
- A request to an unavailable module's method gets `MODULE_UNAVAILABLE`.
- A module **MAY** carry `info`; `plane`'s is a [`PlaneInfo`](/reference/types#PlaneInfo).
- A client **MUST** ignore modules it does not know, and **SHOULD** hide features whose module is unavailable rather than calling them.

## Gateway connection

`gateway.hello` takes the same version range as `hello` and negotiates the same way. It differs from `hello` in that:

- Every failure (not `gateway.hello` first, bad params, no overlap, invalid JSON) gets its error response, and then the gateway closes the WebSocket with code `1008`. Invalid JSON closes it without a close frame.
- The result carries `gateway` (`name`, `version`, `instance`, `mode`) instead of `daemon`, and `daemonVersion`: the daemon version the gateway runs on the hosts it manages.
- There are no capabilities. Every `gateway.*` method is always available, though `gateway.shutdown` is refused by a gateway its user started (`mode: "explicit"`).

The gateway connection and each host connection are separate connections with separate handshakes: a client that uses a gateway sends `gateway.hello` on `/ws` and `hello` on every `/ws/hosts/<id>`.

## After the handshake

- Requests run concurrently and their responses can arrive in any order (see [Conventions](conventions#json-rpc)).
- Broadcast events start right after the handshake response. Scoped events start once the client asks for them.

:::caution Open question

The daemon queues broadcast events for each connection in a buffer of 1024. A connection that falls further behind **misses events without being told**. Until this is decided, a client that may stall **SHOULD** re-list after any long pause.

:::
