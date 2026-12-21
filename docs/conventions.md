---
title: Conventions
---

# Conventions

## Requirement keywords

The key words **MUST**, **MUST NOT**, **REQUIRED**, **SHALL**, **SHALL NOT**, **SHOULD**, **SHOULD NOT**, **RECOMMENDED**, **MAY** and **OPTIONAL** are to be read as described in [RFC 2119](https://www.rfc-editor.org/rfc/rfc2119) and [RFC 8174](https://www.rfc-editor.org/rfc/rfc8174) when, and only when, they appear in bold capitals.

A **server** is whichever end answers requests on a connection: the daemon on a daemon connection, the gateway on a gateway connection. The **client** is the other end.

:::caution Open question

Boxes like this one mark places where the implementations disagree with each other, or where today's behaviour looks accidental. They describe what the code does now. Until the question is decided, an implementation **SHOULD** behave as described and **MUST NOT** rely on it staying that way.

:::

## JSON-RPC

Control messages are [JSON-RPC 2.0](https://www.jsonrpc.org/specification), with these constraints:

- Every message **MUST** carry `"jsonrpc": "2.0"`.
- A message is classified by its keys: `method` with `id` is a **request**, `method` without `id` is a **notification**, and anything else is a **response**.
- Only clients send requests. A server **MUST NOT** send a request, and **MUST** ignore a response it receives.
- A request's `id` is a number or a string, chosen by the client. A client **MUST NOT** reuse an `id` while a request with that `id` is unanswered.
- `params`, when present, is a JSON object. A method that takes no params is sent without `params`.
- A server **MAY** answer requests in any order; a client **MUST** match responses to requests by `id`. Requests on one connection run concurrently.
- A server answers every request with exactly one response, and never answers a notification.
- Batches (JSON arrays of messages) are not used. A client **MUST NOT** send one.

Messages that a server sends unprompted are **events**: notifications from server to client. The client never answers them. Which connections receive an event is stated per method in the [Reference](/reference): **broadcast** events go to every connection past its handshake, and **scoped** events only to connections that asked for them (for example with `fs.watch`).

Errors use JSON-RPC's numeric codes. Protocol errors add a name in `data.code`; see [Errors](/reference/errors).

## Reading and writing messages

- A reader **MUST** ignore object members it does not know. Peers add fields in newer builds without changing the protocol version.
- A writer **MAY** omit an optional field; it is absent, not `null`. A field the Reference types as `T | null` is always present, and `null` has the meaning documented on the field.
- Every enum is **open**: a reader **MUST** accept a value it does not know, treat it as the enum's `unknown` value, and keep reading the message. A writer **MUST NOT** send `unknown`.
- A reader **MUST** treat a protocol error code it does not know as `UNKNOWN`.

## Values

| Kind | Encoding |
| --- | --- |
| Timestamps | Unix time in milliseconds, as an integer |
| Paths | Absolute paths on the host, unless the field says relative |
| Bytes in JSON | Base64, standard alphabet, padded |
| 64-bit integers | JSON numbers. A JavaScript reader **MUST** refuse a value above `Number.MAX_SAFE_INTEGER` rather than lose precision |
| Ids | Opaque strings (sessions, jobs, agent sessions) or integers local to one connection (attachments) |
