---
title: Files
---

# Files

The `fs` module lists folders, reads files and watches folders on the host. Its methods are in the [Reference](/reference/daemon/fs); this page is how they behave together.

## Concepts

- A **path** is an absolute path on the host. Every `fs.*` method **MUST** be given absolute paths (else `-32602`). The daemon reads any path its OS account can read; it never restricts requests to a plane or a session root. Symlinks are followed.
- An **entry** is one item of a listed folder: its `name`, and its `kind` once symlinks are followed, `file` or `directory`.
- An entry is **ignored** when the ignore rules of the repo holding the folder match it, or when it is `.git` or inside a `.git` folder. See [Listing](#listing).
- A **blob** is a file's raw bytes with their size, the reply of `fs.read` and of `git.show`. A blob over the read limit carries only its size.
- **`READ_LIMIT`** is 8 MiB (8 388 608 bytes): no blob carries more data than that.
- A **watch scope** is the set of folders one connection watches. Each host connection has its own `fs` scope, separate from its [`git` scope](git) and from every other connection's.

The `fs` module needs no tool on the host. It is unavailable only when the daemon cannot start a file watcher; then every `fs.*` method, `fs.list` and `fs.read` included, gets `MODULE_UNAVAILABLE`.

## Listing

[`fs.list`](/reference/daemon/fs#fs-list) returns the entries of one folder, not recursively.

- The path **MUST** name a folder the daemon can read; a missing path, a file and an unreadable folder all get `NOT_FOUND`.
- Entries are sorted by `name` in code point order (`Z` before `a`). `.` and `..` are not entries.
- `kind` is `directory` when the entry, symlinks followed, is a folder, and `file` otherwise, including when the daemon cannot tell.

An entry is `ignored` when any of these holds:

1. its name is `.git`, whatever it is;
2. the listed folder, as given or with symlinks resolved, lies inside a folder named `.git`: then every entry is ignored;
3. a symlink on the given path is itself ignored by the repo it lives in: then every entry is ignored;
4. `git check-ignore`, run in the nearest folder at or above the listed one that holds a `.git`, matches it.

Rules 3 and 4 need `git` on the host. Without it, or outside any repo, or when `git` fails, only rules 1 and 2 apply. A client **MUST NOT** treat `ignored` as more than a display hint.

:::caution Open question

`kind` is `file` for anything that is not a folder once followed: a broken symlink, a socket or a FIFO are all `file`, and `fs.read` on them gets `NOT_FOUND`. A name that is not valid UTF-8 is sent with replacement characters, so it cannot be joined back into a path that `fs.read` or `fs.list` accepts.

:::

## Reading

[`fs.read`](/reference/daemon/fs#fs-read) returns one file as a blob.

- The path **MUST** name a regular file, symlinks followed; a missing path, a folder, any other kind of file and an unreadable file all get `NOT_FOUND`.
- The limit is `maxBytes`, capped at `READ_LIMIT`, and `READ_LIMIT` when absent. A larger `maxBytes` is not an error.
- A file larger than the limit gets `{ size }` without `data`. A file at or below it gets `{ size, data }`, the whole file in base64.
- A client **MUST** check for `data` rather than compare `size` with the limit it asked for.

:::caution Open question

The size is checked before the file is read and the file is read whole, so a file that grows in between comes back larger than the limit. With `data`, `size` is the number of bytes read; without, it is the size the file had when checked.

:::

## Watch scopes

[`fs.watch { paths }`](/reference/daemon/fs#fs-watch) makes `paths` the connection's whole `fs` scope; `[]` empties it. There is no unwatch: a client **MUST** send every path it still wants on every call.

A watch is **non-recursive**: a watched path is one folder, and it changes when an entry directly in it is created, removed, renamed or modified, or the folder itself is. A change deeper down is not its change; a client watches every folder it shows.

### Lifecycle of a path in a scope

```mermaid
stateDiagram-v2
  [*] --> watched: fs.watch names a folder, then fs.changed
  [*] --> refused: fs.watch names anything else, then fs.changed gone
  refused --> [*]
  watched --> watched: a change, then fs.changed
  watched --> watched: fs.watch names it again, nothing sent
  watched --> [*]: fs.watch leaves it out, nothing sent
  watched --> [*]: the folder vanishes or is replaced, then fs.changed gone
  watched --> [*]: the connection closes
```

- **Resolving.** Each path is resolved when it is watched: symlinks are followed, and the result **MUST** be an existing folder. Anything else (missing, not a folder, or behind a folder the daemon cannot enter) is never added to the scope and gets `fs.changed { path, gone: true }` right after the reply, on every call that names it.
- **Initial event.** A path that is **new to the scope** gets one `fs.changed { path }` right after the reply, so a watch alone tells the client to read it. A path already in the scope gets nothing. A path whose resolved folder changed since the last call (a retargeted symlink) counts as new.
- **Changes.** After that, the daemon sends `fs.changed { path }` when the folder changes. The event carries no detail: the client **SHOULD** call `fs.list` to see what changed.
- **Gone.** A watched folder that disappears, or is replaced by another folder under the same path (deleted and recreated), gets `fs.changed { path, gone: true }` once and leaves the scope of **every** connection watching it. The daemon never re-arms it, even if the folder comes back; a client that wants it again **MUST** watch it again, and it then gets an initial event like any new path. The daemon notices on the folder's own change events, and otherwise within about 1.5 seconds.
- **Spellings.** Events carry the path exactly as the connection spelled it. Two spellings of one folder in one scope are two paths, each with its own events. Repeated identical paths in one call count once.
- **Closing.** Closing the connection drops its scope.

## Ordering and concurrency

- On one connection, the daemon applies an `fs.watch` and the folder changes in one order, and sends, for each `fs.watch`: the **reply**, then the `gone` events for paths it could not resolve, then the **initial** events. Change events for the new scope come after the reply.
- After the reply, no event is sent for a path the call left out. After a path's `gone`, no event is sent for it until it is watched again.
- A `gone` for a path of the **previous** scope can arrive just **before** an `fs.watch` reply: the daemon checks for vanished folders before applying each call. If the call names that path again, a second `gone` follows the reply. A client **MUST** accept events for paths of its previous scope until the reply.
- Change events are **debounced** at 250 ms: OS events that arrive together become one batch, and each watched folder the batch touches gets one `fs.changed`, per spelling, per connection. A folder that keeps changing keeps getting events; a client **MUST NOT** assume one event per change.
- Several connections watching one folder share one OS watcher. Each gets its own events, under its own spelling.

:::caution Open question

Requests on one connection run concurrently, so two `fs.watch` calls in flight are applied in either order, and the scope is that of the one applied last. Replies are sent in the order the calls were applied. A client **SHOULD** wait for one `fs.watch` reply before sending the next.

:::

:::caution Open question

When the OS refuses to watch a folder that resolved (too many watches, for example), the daemon only logs it: the path stays in the scope and gets its initial event, but no change events, and still gets `gone` if it vanishes.

:::

## Errors and recovery

| Situation | What the client gets | What it should do |
| --- | --- | --- |
| A path is not absolute | `-32602`; for `fs.watch`, the scope is unchanged | Fix the request |
| `fs.list` on a missing path, a file or an unreadable folder | `NOT_FOUND` | Drop the folder from the view; its parent's `fs.changed` brings it back |
| `fs.read` on a missing path, a folder or an unreadable file | `NOT_FOUND` | Show it as unavailable |
| The file is over the limit | a blob with `size` and no `data` | Show the size; read it some other way |
| A watched path cannot be resolved | `fs.changed { gone: true }` after the reply | Stop showing it as live |
| A watched folder vanished | `fs.changed { gone: true }`; it left the scope | Drop it from the view and the client's own set; watch again if it returns |
| The module is unavailable | `MODULE_UNAVAILABLE` on every `fs.*` call | Hide the file features; show the capability's `reason` |
| The connection dropped, or the daemon restarted | — | Reconnect, handshake, send `fs.watch` with the whole set; every path is new and gets an initial event |

## Example: watch a tree

1. `fs.watch { paths: ["/p/api", "/p/api/src", "/p/gone"] }` → `{}`, then `fs.changed { "/p/gone", gone: true }`, then `fs.changed { "/p/api" }` and `fs.changed { "/p/api/src" }`.
2. `fs.list { "/p/api" }` and `fs.list { "/p/api/src" }` fill the tree.
3. An editor saves `/p/api/src/main.rs`: about 250 ms later, `fs.changed { "/p/api/src" }`; the client lists `/p/api/src` again.
4. The user collapses `src`: `fs.watch { paths: ["/p/api"] }` → `{}`, and nothing else.
5. `/p/api` is deleted: `fs.changed { "/p/api", gone: true }`; the scope is now empty.

See each method's examples in the [Reference](/reference/daemon/fs).
