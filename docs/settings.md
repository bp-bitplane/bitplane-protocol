---
title: Settings
---

# Settings

The `settings.*` methods are root methods: every daemon serves them, whatever its [capabilities](handshake#capabilities). They read and patch the host's settings file. Their shapes are in the [Reference](/reference/daemon/root#settings-get); this page is how they behave together.

## Concepts

- Each host has one **settings file**, a TOML document shared by every daemon version on the host. Its location is the daemon's to decide and arrives as `path`; a client **MUST NOT** compute it.
- The daemon reads the file **once, at startup**. A saved change takes effect only when the daemon restarts.
- The file's **revision** is a hash of its bytes, `null` while there is no file to read. A client **MUST** treat it as opaque and compare it only for equality.
- [`Settings`](/reference/types#Settings), the reply to both methods, shows four views:
  - `file`: the file as it is now, with its `status` and, when it parses, its `document` as JSON;
  - `loaded`: what this daemon instance read at startup: its revision, status and warnings;
  - `effective`: what this instance is running with;
  - `next`: the file as it is now, resolved as the next start would, with its warnings.
- `pendingRestart` is `true` when the file's revision differs from the one this instance loaded. A file edited and then changed back to the same bytes is not pending.
- `hello`'s `settings` is a [summary](/reference/types#SettingsSummary) of the **loaded** file, so a client can flag a problem without calling `settings.get`.

## File lifecycle

```mermaid
stateDiagram-v2
  [*] --> missing
  missing --> ok: settings.set with revision null
  ok --> ok: settings.set
  ok --> unloadable: edited by hand
  missing --> unloadable: created by hand
  unloadable --> ok: fixed by hand
  unloadable --> missing: deleted by hand
```

- `ok` and `missing` are writable. `settings.set` on a missing file creates it, starting from `version = 1`.
- `invalid` (not valid TOML), `unreadable` and `newerVersion` are **unloadable**: a daemon that starts with such a file runs on defaults and reports why, and `settings.set` refuses to write until the file is fixed by hand.
- Every write moves the file away from what the running daemon loaded (`pendingRestart: true`) until the next start. To apply it, the daemon must restart: [`gateway.hosts.restart`](/reference/gateway/methods#gateway-hosts-restart) does that for a gateway-run host; [`daemon.shutdown`](/reference/daemon/root#daemon-shutdown) with `restore: true` stops the daemon and keeps its sessions for the next start, which reads the file.

## Methods

### `settings.get`

Reads the file and resolves it again on every call. It never fails for a bad file: problems show in `file.status` and in `next.warnings`.

`next` is resolved against the login-shell environment **this** instance captured at startup; the next start captures again, so its environment can still differ. When the file disables the capture, `next` uses the daemon's own environment and `next.capture.status` is `disabled`.

### `settings.set`

`settings.set { revision, ops }` patches the file and replies with the same `Settings` a `settings.get` would return right after.

- `revision` **MUST** be the revision the client last read, `null` for a missing file. If the file now has another revision, nothing is written and the reply is `SETTINGS_CHANGED`.
- `ops` apply **in order, all or none**. `set` writes one value at a TOML key path, creating the tables above it; `remove` deletes the key at a path, and removing a key that is not there succeeds.
- A value is a string, a boolean or a 32-bit integer ([`SettingValue`](/reference/types#SettingValue)). In `[env]` and `[agent.claude.env]`, `false` unsets the variable.
- After each op the document **MUST** still load: valid TOML, at a `version` this daemon reads. An op that fails this, sets a value where the file has a table (`env`, `agent`, `agent.claude`, `agent.claude.env`, `terminal`, `capture`, or any existing table), writes below a key that is not a table, or has an empty path, fails the whole request with `SETTINGS_INVALID`, and `detail.op` is that op's index.
- An unknown key, or a value of the wrong type or out of range, is **not** refused: it is written, and reported in `next.warnings`. A client **SHOULD** check `next.warnings` in the reply.
- Comments, formatting and keys the ops do not touch are kept. A replaced value keeps its surrounding comments.
- The write is atomic: a reader sees the old file or the new one. A new file is created with mode `0666` less the daemon's umask; an existing one keeps its permissions.

:::caution Open question

`settings.set` rewrites the file even when its ops change nothing. With `ops: []` and `revision: null` on a missing file, it creates the file containing only `version = 1`.

:::

## Events

There are none. A change to the file, whether by `settings.set` from another client or by hand, is not announced: a client learns of it only by calling `settings.get`, or when its own `settings.set` gets `SETTINGS_CHANGED`. A client that shows the settings **SHOULD** call `settings.get` each time it opens them.

:::caution Open question

No event tells other connections that the settings file changed, or that a restart is now pending.

:::

## Ordering and concurrency

- `settings.set` calls are serialized across every connection to the daemon, and each checks the revision before it writes. Two clients that read the same revision cannot both write: the second gets `SETTINGS_CHANGED`.
- A hand edit between a client's read and its `settings.set` changes the revision, so it is caught the same way.
- Both methods run off the connection's request loop: their responses can arrive after those of requests sent later.

## Errors and recovery

| Situation | What the client gets | What it should do |
| --- | --- | --- |
| The file changed since it was read | `SETTINGS_CHANGED` (`-32000`), no `detail` | `settings.get`, re-apply the user's edits to the new document, retry |
| One op cannot apply, or would leave the file unloadable | `SETTINGS_INVALID` (`-32602`), `detail.op` | Show the op's problem; nothing was written |
| The file is already unloadable | `SETTINGS_INVALID` (`-32602`), no `detail` | Show `file.status`; the user fixes the file by hand |
| Params that do not decode: an unknown `op`, a value that is not a string, boolean or 32-bit integer | `-32602`, no `data.code` | Fix the request |
| The daemon could not write the file | `-32603` | Show the message; retry later |
| The loaded file had problems | `loaded.status`, `loaded.warnings`, `hello`'s `settings` | Show them; they stay until a restart |
| The saved file has problems | `file.status`, `next.warnings` | Show them before the user restarts the daemon |

:::caution Open question

[`Settings`](/reference/types#Settings) documents `revision` as `null` while the file is missing; it is also `null` while the file exists but cannot be read. A `settings.set` with `revision: null` on an unreadable file then passes the revision check and gets `SETTINGS_INVALID`.

:::

## Example: change the shell

1. `settings.get` → `revision: "r1"`, `pendingRestart: false`.
2. `settings.set { revision: "r1", ops: [{ op: "set", path: ["terminal", "shell"], value: "/bin/bash" }] }` → `revision: "r2"`, `pendingRestart: true`; `file.document` and `next.shell` show `/bin/bash`, `effective.shell` still the old shell.
3. Another client's `settings.set { revision: "r1", … }` → `SETTINGS_CHANGED`; it reads again and retries against `"r2"`.
4. The user restarts the daemon. On the new instance, `hello`'s `settings` summarizes the new file, and `settings.get` shows `loaded.revision: "r2"`, `pendingRestart: false`.

See each method's examples in the [Reference](/reference/daemon/root#settings-get).
