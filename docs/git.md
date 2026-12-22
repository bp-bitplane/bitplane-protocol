---
title: Git
---

# Git

The `git` module reports the state of git repos on the host, reads files as git has them, and tells a client when a repo it watches changes. Its methods are in the [Reference](/reference/daemon/git); this page is how they behave together.

The module is available only when `git` is on the host's `PATH` and the daemon could start a file watcher (see [Capabilities](handshake#capabilities)); otherwise every `git.*` request gets [`MODULE_UNAVAILABLE`](/reference/errors#MODULE_UNAVAILABLE). Availability is decided once, when the daemon starts.

## Concepts

- A **repo path** is the absolute path of a worktree's top-level folder: the folder that holds `.git`, as a directory or as a `gitdir:` file (a linked worktree or a submodule). Any other path is **not a repo**: a missing path, a file, a folder inside a worktree, a bare repo. The daemon never searches upward for an enclosing repo.
- Every repo path a client sends **MUST** be absolute, or the whole request fails with `-32602`. The daemon answers and reports each path under the **spelling the client sent**; two spellings of one repo are two paths.
- A repo's **state** is a [`GitRepo`](/reference/types#GitRepo) with exactly one of:
  - `status`: a [`GitStatus`](/reference/types#GitStatus), read from `git status`;
  - `gone: true`: the path is not a repo (and, in an event, has left the watch scope);
  - `error`: the path is a repo but git failed, with git's own message.
- **Gone is decided by the filesystem, error by git.** A folder with a `.git` that git cannot read is an `error`, not `gone`.
- A **status** has:
  - `head`: a `branch` by name (also on a branch with no commits yet), or `detached` with the commit's first 7 hex digits.
  - `tracking`: commits ahead of and behind the upstream; absent when the branch has no upstream or the upstream is gone.
  - `staged` and `unstaged`: one [`GitChange`](/reference/types#GitChange) per path that differs in the index, or in the worktree, respectively. A path changed in both appears in both. `from` is set only on `renamed` and `copied`. A path with a merge conflict appears once, in `unstaged`, as `conflicted`.
  - `untracked`: paths git does not track and does not ignore. Ignored paths are never listed.
  - Every path in a status is relative to the repo path.
- A **rev** names where `git.show` reads a file: `head`, the commit `HEAD` points at, or `index`, the staged copy (stage 0).
- A **blob** is a file's bytes as a [`Blob`](/reference/types#Blob), the same shape `fs.read` replies with.

:::caution Open question

The status is git's own output for the host's git configuration, read with the daemon's environment. Settings such as `status.showUntrackedFiles` and `status.renames` change what is listed, and by default an untracked folder is listed once, as its path with a trailing `/`, not file by file. A client **MUST** accept an `untracked` entry that names a folder.

:::

## Methods

### `git.status`

[`git.status`](/reference/daemon/git#git-status) reads every path's state and replies with one `GitRepo` per requested path, **in request order**, duplicates included. A path that is not a repo is `gone`; a repo git cannot read is `error`. Neither fails the request. The reads run in parallel, and need no watch.

### `git.show`

[`git.show`](/reference/daemon/git#git-show) reads one file at a rev.

- `repo` **MUST** be absolute (else `-32602`).
- `path` **MUST** be non-empty and relative, with no `.` or `..` segments (else `-32602`). It names the file in the repo.
- A `rev` this daemon does not know gets `-32602`.
- A `repo` that is not a repo, or a file not present at `rev`, gets [`NOT_FOUND`](/reference/errors#NOT_FOUND), with `repo` and `path` in `data`.
- `maxBytes` defaults to, and is capped at, `READ_LIMIT` (8 MiB). A blob larger than the limit is replied to with its `size` and no `data`; otherwise `data` holds all of it.

:::caution Open question

Every git failure of `git.show` is reported as `NOT_FOUND`, including a corrupt repo, a refused one, or git failing to start. And `path` naming a folder (a tree) gets `NOT_FOUND` only when the tree is within `maxBytes`; past it, the reply is a `Blob` with the tree's size and no `data`.

:::

### `git.watch` and `git.changed`

[`git.watch`](/reference/daemon/git#git-watch) sets the connection's **watch scope**: the repo paths it wants [`git.changed`](/reference/daemon/git#git-changed) events for. The events are **scoped**: each goes only to connections whose scope holds the path, under that connection's spelling.

## The watch scope

Each connection has one `git` scope, separate from its [`fs` scope](fs#watch-scopes). Scopes belong to one [host connection](transport#host-connections): another connection, even from the same client, has its own.

```mermaid
stateDiagram-v2
  [*] --> outside
  outside --> watched: git.watch names it, it is a repo
  outside --> outside: git.watch names it, not a repo (git.changed gone)
  watched --> watched: status or error changed (git.changed)
  watched --> outside: repo vanished or replaced (git.changed gone)
  watched --> outside: git.watch omits it, or the connection closes
```

- `git.watch { paths }` **replaces** the scope with exactly `paths`; `[]` empties it. The client **MUST** send every path it wants each time. A path repeated in one call counts once.
- A path **new** to the scope gets one **initial** `git.changed` with its state (`status` or `error`). A path already in the scope gets nothing.
- A path that is not a repo gets `git.changed { path, gone: true }` and does not enter the scope. Since it is never in the scope, every `git.watch` that names it gets that event again.
- A path removed from the scope gets no event.
- A watched repo that **vanishes** gets `gone` once and leaves the scope. Vanishing means the folder or its `.git` no longer exists, or either was replaced by a new one at the same path (for example a re-clone). The daemon never re-arms it: to follow the repo again, the client **MUST** send a `git.watch` naming it.
- A path whose spelling now resolves to a different repo (a moved symlink) counts as new on the next `git.watch`.
- Closing the connection drops its scope.

A client merging several views **MUST** send the union of their paths and route events by `path` itself.

## Ordering and concurrency

### What `git.watch` sends

1. The **response** `{}`.
2. `gone` for every named path that is not a repo.
3. The **initial** event for every path new to the scope. A client **MUST NOT** rely on their order.

Then only changes. After the response, the connection gets no `git.changed` for a path the new scope dropped, and nothing for a path after its `gone`.

The response is sent only once the scope is applied. A `git.watch` with an invalid path changes nothing.

### What triggers `git.changed`

The daemon watches each repo recursively: the worktree, plus the git dir and (for a linked worktree) the common dir when they lie outside it. OS events are debounced over **250 ms** and handled in batches. A batch touches a repo when it holds:

- a change in the git dir, other than lock files (`*.lock`), `objects/`, `logs/` and `fsmonitor--daemon/`;
- a change in the common dir, other than those and other worktrees' `worktrees/` state;
- a change in the worktree that git does not ignore. A tracked file always counts; a change inside a nested repo's `.git` never does.

Every touched repo is read once with `git status`, and the result goes to each of its watchers. A watcher gets `git.changed` only when the state **differs** from the last state sent to it. So a `git.changed` always means the status or the error changed.

Besides OS events, the daemon checks watched repos for having vanished every **1.5 s**, so `gone` may lag a removal by that long.

:::caution Open question

Because events are deduplicated by status, editing a file that is already `modified` sends no `git.changed`. A client showing a diff cannot rely on `git.changed` to refresh it.

:::

:::caution Open question

If the OS refuses to watch a repo (for example a watch limit is reached), the daemon only logs it: the path stays in the scope, gets its initial event, and never changes again. The client is not told.

:::

### How git runs

The daemon runs the `git` binary it found at startup, in the repo path, with the login-shell environment the daemon captured, no stdin, and prompts disabled (`GIT_TERMINAL_PROMPT=0`, ssh in batch mode). It reads status with `git --no-optional-locks status --porcelain=v2 --branch -z`, blobs with `git cat-file`, and ignore rules with `git check-ignore`. The daemon never writes to a repo.

A status read fails, giving `error`, when:

- git exits non-zero: `error` is git's stderr, or the exit status when stderr is empty;
- git cannot be started: `error` starts with `couldn't run git:`;
- git's output cannot be read as a status.

A client **SHOULD** show `error` verbatim and **MUST NOT** parse it. If `git check-ignore` fails, every worktree change counts.

:::caution Open question

No git command has a timeout. All of a module's watches are served by one task, which waits for each batch's status reads: a hung `git status` delays every `git.watch` response and every `git.changed`, on every connection, until it exits. `git.status` and `git.show` run separately and are not delayed.

:::

### Responses and events

`git.status` and `git.show` responses are not ordered against `git.changed`. A `git.status` reply may be older or newer than the latest event for the same repo; a client keeping a watched repo current **SHOULD** take state from events and use `git.status` only for paths it does not watch.

## Errors and recovery

| Situation | What the client gets | What it should do |
| --- | --- | --- |
| A path is not absolute | `-32602` for the whole request | Fix the path; the scope is unchanged |
| A path is not a repo | `gone: true` (status, watch) or `NOT_FOUND` (show) | Stop showing it as a repo |
| A watched repo vanished or was replaced | `git.changed` with `gone` | Drop it; send `git.watch` with it again only if it should be followed anew |
| git fails on a repo | `error` with git's message | Show the message; the next change that fixes it sends a status |
| The file is not at the rev | `NOT_FOUND` | Show the file as absent there (new, or not staged) |
| The blob is larger than `maxBytes` | `Blob` without `data` | Show its size; do not retry with a larger limit past `READ_LIMIT` |
| git is not installed | `MODULE_UNAVAILABLE` | Hide git features; show the capability's `reason` |
| The connection dropped | — | Reconnect, handshake, and send the whole `git.watch` again; every path gets an initial event |

## Example: watch a repo, then stage a file

1. `git.watch { paths: ["/home/ada/planes/login-fix/acme/api", "/home/ada/notes"] }` → `{}`.
2. `git.changed { path: "/home/ada/notes", gone: true }`: not a repo, not in the scope.
3. `git.changed { path: "/home/ada/planes/login-fix/acme/api", status }`: the initial state, with `src/auth.rs` in `unstaged`.
4. The user stages `src/auth.rs`. After the debounce, `git.changed { path: "…/api", status }` lists it in `staged`.
5. `git.show { repo: "…/api", path: "src/auth.rs", rev: "head" }` and `rev: "index"` give the two sides of the staged diff.
6. `git.watch { paths: [] }` → `{}`; no further events.

See each method's examples in the [Reference](/reference/daemon/git).
