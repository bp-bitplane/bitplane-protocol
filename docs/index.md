---
title: Introduction
slug: /
---

# The bitplane protocol

This is the normative reference for **protocol v1**, the wire format that bitplane clients, gateways and daemons speak. It is written for implementers: someone writing a client (such as the bitplane Command Center), a gateway, or a daemon from scratch should be able to build a conforming one from these pages alone.

## The three roles

```mermaid
flowchart LR
  client["client<br/>(e.g. bitplane-cc)"]
  subgraph gateway["gateway"]
    methods["gateway.* methods"]
    relay["relay"]
  end
  local["daemon<br/>local"]
  devbox["daemon<br/>devbox"]
  ci["daemon<br/>ci"]
  client -- "/ws" --> methods
  client -- "/ws/hosts/&lt;id&gt;" --> relay
  relay -- "stdio" --> local
  relay -- "ssh" --> devbox
  relay -- "ssh" --> ci
```

- A **daemon** runs on a [host](reference/glossary) and owns its sessions, agents, jobs and files. It is the server for almost every method.
- A **gateway** gives clients one WebSocket endpoint for many hosts. It answers the `gateway.*` methods itself, and relays every **host connection** to a daemon without reading it.
- A **client** opens connections and sends requests. It speaks the daemon protocol on each host connection and the `gateway.*` methods on the gateway connection.

The messages are the same on every hop: a hop can change the transport but never the messages ([ADR 0024](adr/0024-one-wire-format-on-every-hop)).

## How to read this spec

The pages follow the order a client implementer needs them:

1. [Conventions](conventions): requirement keywords, JSON-RPC as used here, and the rules every message follows.
2. [Transport](transport): how to open a connection and carry frames over it.
3. [Handshake](handshake): `hello` and `gateway.hello`, version negotiation and capabilities.
4. [Frames](frames): the byte layout of terminal data.
5. [Sessions and attachments](session): their lifecycle, streaming output, and flow control.
6. The other daemon modules, in any order: [Jobs](job), [Agents](agent), [Files](fs), [Git](git), [Planes](plane) and [Settings](settings).

The **[Reference](/reference)** has every method, type and error, with checked examples. It is generated from the Rust types in the `bitplane-protocol` crate, which are the protocol's schema ([ADR 0021](adr/0021-rust-types-are-the-protocol-schema)). When a spec page and the Reference disagree about a message's shape, the Reference is right; when they disagree about behaviour, the spec page is.

## Versions

This spec describes protocol version **1**. Both ends announce the range of versions they speak and agree on one in the [handshake](handshake). The spec tracks the `main` branch of `bitplane-protocol`.
