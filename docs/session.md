---
title: Sessions and attachments
---

# Sessions and attachments

The `session` module runs sessions on the host and streams them to clients. Its methods are in the [Reference](/reference/daemon/session); this page is how they behave together.

## Concepts

- A **session** is one process the daemon owns, with its own terminal (a PTY). It runs whether or not any client is connected, and outlives every connection. Its process is the login shell, or, in an **agent terminal**, a coding agent (see `session.open`'s `agent`).
- A session's **root** is the directory its process starts in. A session may belong to a plane (`plane`), which the daemon stores and exports but never interprets.
- An **attachment** is one view of a session on one connection: it receives the session's output as [frames](frames) and may type into it. A session can have any number of attachments, from any number of clients, and they are equal.
- The session's **output stream** is every byte its PTY has written, numbered from 0: a byte's **offset** is its position in that stream.

## Session lifecycle

```mermaid
stateDiagram-v2
  [*] --> running: session.open
  [*] --> spawnFailed: session.open (process could not start)
  running --> exited: the process exits
  exited --> running: session.restart
  spawnFailed --> running: session.restart
  running --> running: session.restart
  running --> [*]: session.close
  exited --> [*]: session.close
  spawnFailed --> [*]: session.close
```

- `session.open` **MUST** be given an absolute `root` (else `-32602`) naming an existing directory (else `NOT_FOUND`). The session starts at 80×24 until an attachment sets its size.
- When the process exits, the session stays, `exited` with the exit code; its attachments stay open and show the last screen. `session.restart` starts a new process under the same id.
- `session.restart` hangs up the current process if there is one. The output stream **continues**: offsets keep counting, and every attachment gets a fresh SNAPSHOT of the new terminal (see [Snapshots](#snapshots)).
- If the root disappears, a running process keeps running and the session gets `rootGone: true`; `session.restart` then fails with `ROOT_GONE` until the directory is back. `session.close` always works.
- `session.close` hangs up the process and forgets the session, and every attachment to it ends, on every connection.

The process starts with `BITPLANE_SESSION_ID` set to the session id, `BITPLANE_PLANE_ID` and `BITPLANE_PLANE_DIR` when the session has a plane, and `TERM=xterm-256color`, on top of the login-shell environment and the `env` given to `session.open`.

### Across daemon restarts

The daemon persists its sessions. After a daemon restart, every session comes back under the **same id**, with its root, plane, name, env and size, as a **fresh process**: running programs, the title and the scrollback are gone. A restarted daemon has a new `instance` in [`hello`](handshake#the-hello-result), and its output streams start again at offset 0. No `session.removed` is sent for sessions that survive.

A client that sees a new `instance` **MUST** drop every attachment and offset it held, call `session.list`, and match sessions by id.

## Session events

Every session event is **broadcast** to every connection.

- `session.changed` carries the whole session after any change to it: open, restart, exit, rename, title, foreground process, size, root gone, its attachment count, its agent link, or `lastActiveAt`. A client **SHOULD** replace its copy of the session wholesale.
- `session.removed` follows `session.close`.

A client **MAY** keep its session list current from `session.list` plus these events alone.

## Attachments

### Opening

`session.attachment.open` names the session and the size the attachment draws at. The daemon then sends, in this order:

1. the **response**, with the attachment id and the session;
2. exactly one **SNAPSHOT** frame: VT bytes that redraw the terminal as it is now, scrollback included, onto a fresh terminal of the session's size, tagged with the current offset;
3. **OUTPUT** frames from exactly that offset on.

```mermaid
sequenceDiagram
  participant C as client
  participant D as daemon
  C->>D: session.attachment.open { session, cols, rows }
  D-->>C: result { attachment: 7, session }
  D-->>C: SNAPSHOT 7 @ offset 52140
  D-->>C: OUTPUT 7 @ 52140 (…)
  D-->>C: OUTPUT 7 @ 52187 (…)
  C->>D: notification session.attachment.ack { attachment: 7, bytes: … }
```

- The attachment id is valid only on the connection that opened it. A client **MUST** use the id from the response to route frames, and **MUST** be ready for frames of an attachment as soon as the response arrives.
- A SNAPSHOT replaces whatever the client was showing for that attachment: a client **MUST** write it onto a reset terminal of the session's size.
- Opening makes the program redraw (the daemon sends it a resize away and back), which every attachment sees.
- Attaching to an exited session works: it shows the last screen.

### Output and offsets

- OUTPUT frames of one attachment arrive in offset order, without gaps, from the SNAPSHOT's offset until the next SNAPSHOT. A client **MAY** check that each OUTPUT starts where the previous frame ended.
- An OUTPUT frame carries at most 16 KiB of data today; a client **MUST** accept any frame up to the [envelope limit](frames#errors).

### Snapshots

An attachment gets a SNAPSHOT when it opens, and also **later, unannounced**:

- after `session.restart`, for the new terminal;
- after it fell behind (see [Flow control](#flow-control)).

A later SNAPSHOT has an offset at or after the end of the last OUTPUT, and replaces the screen exactly like the first. A client **MUST** handle a SNAPSHOT at any time.

:::caution Open question

A SNAPSHOT taken while a full-screen program uses the alternate screen does not include the primary screen behind it, so the shell output from before the program is missing.

A later SNAPSHOT is indistinguishable from the first: nothing says whether the session restarted or the attachment fell behind. A client can only see the offset jump.

:::

### Input

The client types with **INPUT** frames on the attachment. Each frame is written to the PTY whole; frames from several attachments are not arbitrated and interleave at frame boundaries.

INPUT has no response. Its errors arrive as the `session.attachment.error` event, sent only to the connection that sent the INPUT:

| `code` | When |
| --- | --- |
| `UNKNOWN_ATTACHMENT` | No such attachment on this connection |
| `READ_ONLY` | The attachment was opened `readOnly` |
| `SESSION_EXITED` | The session has no process: exited or failed to start |

### Size

The PTY has one size, and **the latest active attachment owns it**:

- An attachment becomes active by sending INPUT or `session.attachment.resize`. Opening is not activity, so a client that only watches never changes the size.
- On activity, the session takes that attachment's size. On INPUT the resize happens first, so the program reads the input at the new size.
- An attachment opened `ignoreSize` never sets the size.
- A client **SHOULD** send `session.attachment.resize` whenever its view's size changes, so the size is right the next time it is active.

Output is always laid out for the session's current size, `Session.size`, whatever the attachment's own.

### Closing

- `session.attachment.close` answers only after the last frame of that attachment has been sent: no frame for it follows the response.
- Closing the connection closes all its attachments.
- `session.close` ends every attachment of the session, on every connection, with no event per attachment. A client **MUST** treat `session.removed` as the end of its attachments to that session.

:::caution Open question

An attachment ended by another client's `session.close` gets no notice of its own; later calls on it get `UNKNOWN_ATTACHMENT`.

:::

## Flow control

Each attachment has its own byte-acknowledged window, so a slow client never stalls the program or any other attachment.

- The client acknowledges with the notification `session.attachment.ack { attachment, bytes }`. `bytes` is **cumulative**: the total data bytes of every SNAPSHOT and OUTPUT frame of that attachment the client has drawn, since it opened. Frame headers do not count.
- The daemon stops sending OUTPUT while `sent − acked` is at least **128 KiB**, and resumes once it is at most **32 KiB**.
- A client **MUST** acknowledge as it draws, and **SHOULD** acknowledge at least every 32 KiB, or it stalls its own attachment.
- The daemon ignores an ack lower than one it already has, and treats one beyond what it sent as what it sent.

**Falling behind.** The PTY never waits on a client. While an attachment cannot send, the daemon queues its output; once that queue passes **256 KiB**, the attachment is **behind**: the queue is dropped, and on its next ack it gets a fresh SNAPSHOT at the current offset instead of the bytes it missed. Its other attachments, and every other client, are unaffected.

## Errors and recovery

| Situation | What the client gets | What it should do |
| --- | --- | --- |
| The session id is unknown | `UNKNOWN_SESSION` | Re-list; the session was closed |
| The attachment id is unknown | `UNKNOWN_ATTACHMENT` | Drop the attachment; reopen if the session still exists |
| The root is gone | `rootGone: true`, `ROOT_GONE` on restart | Offer to close the session, or restart once the directory is back |
| The process exited | `exited`, `SESSION_EXITED` on INPUT | Offer `session.restart` |
| The connection dropped | — | Reconnect, handshake, compare `instance`, re-list, reopen attachments |
| The daemon restarted | a new `instance` | Discard all attachments and offsets; re-list by id |

## Example: open, attach, type

1. `session.open { root }` → the session, `running`; a `session.changed` broadcast follows.
2. `session.attachment.open { session, cols, rows }` → `{ attachment: 1 }`, then SNAPSHOT 1, then OUTPUT 1.
3. `session.attachment.resize { attachment: 1, cols, rows }` makes the attachment active and sets the size.
4. INPUT 1 `"ls\r"`; OUTPUT 1 carries the listing.
5. `session.attachment.ack { attachment: 1, bytes }` as the output is drawn.
6. `session.attachment.close { attachment: 1 }`; the session keeps running.

See each method's examples in the [Reference](/reference/daemon/session).
