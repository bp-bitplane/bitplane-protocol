---
title: Transport
---

# Transport

A **connection** is one ordered, reliable, bidirectional byte stream or WebSocket between a client and a server. Every connection starts with a [handshake](handshake). There are two kinds:

- a **daemon connection**, which carries the daemon protocol: every method except `gateway.*`, plus [frames](frames)
- a **gateway connection**, which carries only the `gateway.*` methods

A connection's state (its handshake, attachments, watch scopes and job log scopes) belongs to that connection alone and ends with it. Sessions, agents and jobs live on in the daemon.

## Frames on a stream

On a stream transport (stdio, or a remote command over SSH), every [frame](frames) is wrapped in an **envelope**:

```text
u32 length (big-endian) · u8 kind · body
```

`length` counts the kind byte and the body, not itself. JSON-RPC messages travel as JSON frames (kind `0x00`). A reader **MUST** close the connection on an envelope error (see [Frames](frames#errors)), and **MUST** wait for more bytes when it holds fewer than `length` promises.

## Frames on a WebSocket

On a WebSocket the transport already delimits messages, so there is no envelope:

- A JSON-RPC message is one **text** message holding the JSON.
- Every other frame is one **binary** message holding `u8 kind · body`.

A peer **MUST NOT** send a JSON frame as a binary message on a gateway connection. On a host connection, the gateway turns a text message into a JSON frame and a binary message into the bare frame it holds, and back.

## stdio

`bitplane-sessiond stdio` carries one daemon connection over its stdin and stdout, using envelopes. It bridges byte for byte to the newest running instance that accepts its protocol range. Without `--no-start` it starts its own daemon when no running instance accepts. This is how the gateway reaches every host.

## Gateway

The gateway listens for WebSockets, by default at `ws://127.0.0.1:7420`. It has no TLS and no authentication: anyone who can reach the port controls its hosts.

| Path | Connection |
| --- | --- |
| `/ws` | The gateway connection: `gateway.*` only |
| `/ws/hosts/<id>` | A host connection: a daemon connection to host `<id>`, relayed |

- The gateway **MUST** refuse a WebSocket request that carries an `Origin` header (HTTP 403), so that no web page can drive it.
- An unknown host id gets HTTP 404.
- A client gets host ids from `gateway.hosts.watch`. It **MAY** connect to a host in any state: a host nobody is connected to is `idle`, not `ready`.

[Endpoints](/reference/gateway/endpoints) in the Reference sums up both paths and the order to open them in.

:::caution Open question

Refusing every `Origin` also refuses every browser client, and a browser client of the gateway is in development.

:::

### Host connections

Each host connection is a **separate daemon connection**. The gateway starts a new upstream for it: `bitplane-sessiond stdio --no-start` for a local instance, or that command over `ssh` for a remote host. It relays bytes without parsing the JSON. As a result:

- The client **MUST** perform the daemon [handshake](handshake#daemon-connection) (`hello`) on every host connection.
- The client **MAY** send its first messages before the upstream is up; the gateway buffers them and delivers them in order.
- Attachments, watch scopes and job log scopes are per host connection.

The gateway ends a host connection with one of these WebSocket close codes:

| Code | Meaning | Client action |
| --- | --- | --- |
| `4000` | The upstream ended after it was live, or sent a bad frame | Reconnect; compare `daemon.instance` to tell a restarted daemon |
| `4001` | The upstream could not be opened; the close reason carries the message | Show the reason; the host's status in `gateway.hosts.changed` explains it too |
| `4003` | The gateway is shutting down | Reconnect to a new gateway |
| `4004` | The host's daemon is restarting | Reconnect once the host is no longer `restarting` |

### The gateway connection

- It carries text messages only. A binary message gets close code `1003`.
- A refused `gateway.hello` gets its error response, then close code `1008`.
- When the gateway shuts down, it closes the gateway connection with `1001`.

:::caution Open question

The gateway reads every message on the gateway connection as a request, so a notification gets a `-32700` parse error. Before `gateway.hello` that also drops the connection.

:::

## Closing

Either end **MAY** close a connection at any time. Closing cancels nothing in the daemon: sessions keep running, jobs keep working, and agents keep their state. When a connection closes, the daemon drops that connection's attachments, watch scopes and job log scope.

A client that reconnects **SHOULD** repeat the handshake, compare `daemon.instance` with the one it had to learn whether the daemon restarted, and re-list (`session.list`, `agent.list`, `job.list`, …) before relying on what it knew.
