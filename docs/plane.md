---
title: Planes
---

# Planes

The `plane` module shows a host's planes and drafts and runs `bp` for clients. Its methods are in the [Reference](/reference/daemon/plane); this page is how they behave together. Building a plane is a [job](job).

## Concepts

- The **planes directory** is the one directory on the host that holds plane roots. The daemon resolves it once, at startup, from its captured environment: `BITPLANE_PLANES_DIR` (a leading `~` expanded), else `planes` under `BITPLANE_HOME_DIR`, else under `HOME`. It passes that directory to every `bp` it runs. `PlanesModel.planesDir` names it, and `planesDirExists` says whether it exists now.
- A **plane** is a directory in the planes directory holding `plane.toml`, as `bp list` reports it: row `kind: "plane"`, with its **members** (each a `member` as `bp create` takes it, and the absolute `path` of its worktree, which is what `git.*` takes) and its **findings** (`bp list`'s health tags, such as `member_worktree_missing`).
- A **draft** is any other directory in the planes directory, except dot-directories: row `kind: "draft"`, with no members or findings. Its id is the directory name, whatever it is. `bp` turns a draft into a plane; the daemon does nothing special for it.
- A **gone row** (`kind: "gone"`) is a plane or draft this daemon process listed that has since vanished. It is the only signal that a plane went away. It stays until the id comes back or the daemon restarts. Sessions in a gone plane keep running; the daemon never ties sessions to planes.
- A row's **id** is its plane root's name, and its **root** the plane root, absolute. Rows are sorted by id, and ids are unique: a plane `bp list` reports wins over a draft of the same name.
- **`bp`'s version.** At startup the daemon runs `bp --version --json` once. Its answer is `hello`'s `plane` capability `info` (a [`PlaneInfo`](/reference/types#PlaneInfo)): `version` is the binary's, and `contract` the version of `bp`'s own wire. No `bp` on the captured `PATH`, or a failed probe, makes the module unavailable (see [Capabilities](handshake#capabilities)). The daemon never probes again; a `bp` that disappears later fails each call.
- **`bp`'s wire is opaque.** `bp`'s requests, responses, error envelopes and progress events are `bp`'s types, not this protocol's. The daemon passes them through as JSON, and decodes only the fields it needs for the planes model, the projects list and `plane.create`'s outcome.

Every call runs its own `bp --stdin --json`, with the request on stdin, the daemon's captured login-shell environment (with git's interactive prompts turned off), `HOME` from that environment (else `/`) as its working directory, and as the leader of a new process group. There is no queue in the daemon: calls run concurrently, and `bp`'s own locks serialise what must be.

## The planes model

The daemon keeps one **planes model**, a [`PlanesModel`](/reference/types#PlanesModel), for every connection. It rebuilds it in a **re-list**: one `bp list` (cheap health checks) plus a scan of the planes directory for drafts, merged into rows. Every re-list ends with a `plane.changed` broadcast carrying the whole model.

```mermaid
stateDiagram-v2
  [*] --> draft: a directory without plane.toml appears
  [*] --> plane: bp list reports it
  draft --> plane: bp makes it a plane
  plane --> gone: neither listed nor a draft
  draft --> gone: no longer on disk
  gone --> plane: the id is back as a plane
  gone --> draft: the id is back as a draft
```

- `plane.list` answers with the model as it stands; it never runs `bp`. Until the first re-list has finished, `refreshedAt` is absent and `planes` is empty. A client **MUST NOT** read an empty model without `refreshedAt` as "no planes"; it **SHOULD** wait for `plane.changed`.
- `plane.changed` replaces the model: a client **SHOULD** replace its copy wholesale, and **MAY** keep it current from `plane.list` plus `plane.changed` alone.
- A re-list whose `bp list` fails sets `listError` and keeps the rows the last successful `bp list` gave; drafts and gone rows are still recomputed. `listError.envelope` is `bp`'s error envelope when it refused, and absent otherwise. The next successful `bp list` clears `listError`.

:::caution Open question

`refreshedAt` is documented as when `bp list` last answered, but every re-list sets it to the time it finished, including one whose `bp list` failed.

:::

:::caution Open question

`listError.envelope` is documented as absent when `bp` could not be run. It is also absent when `bp list` answered but its response could not be decoded (a wrong `action` or a missing field); `message` then says so, without saying `bp` could not be run.

:::

## Methods

- [`plane.list`](/reference/daemon/plane#plane-list): the current model.
- [`plane.refresh`](/reference/daemon/plane#plane-refresh): asks for a re-list and answers `{}` at once; the model arrives as `plane.changed`.
- [`plane.projects`](/reference/daemon/plane#plane-projects): runs `bp project list` and answers with its projects, sorted by name. A project whose row `bp` could not read has `sourceRepoPresent: false`.
- [`plane.createDraft`](/reference/daemon/plane#plane-createDraft): makes `<planesDir>/<id>`, and the planes directory if needed, without running `bp`. The id **MUST** follow `bp`'s plane id rules (else `-32602`): `[a-z0-9][a-z0-9._-]*`, at most 64 characters, not starting with `bp-`. Any existing entry of that name gets `PLANE_EXISTS`. On success it asks for a re-list.
- [`plane.dispatch`](/reference/daemon/plane#plane-dispatch): runs one `bp` request, given as JSON, and answers with `bp`'s response. The daemon neither validates nor reshapes either.
- [`plane.create`](/reference/daemon/plane#plane-create): starts a `plane.create` job (see [Creating a plane](#creating-a-plane)).
- [`plane.changed`](/reference/daemon/plane#plane-changed): the event, **broadcast** to every connection.

## Ordering and concurrency

### When the model is re-listed

One task re-lists, one run at a time, so `plane.changed` events go out in the order their runs finished. A re-list is requested:

- when the module starts;
- by `plane.refresh`;
- by a successful `plane.createDraft`;
- when a `plane.create` job finishes, after its final `job.changed`;
- by the planes-directory watcher, 250 ms after the last change it saw. It watches, none recursively, the planes directory (its parent while it does not exist), and the root and `<root>/.bitplane` of every row that is not gone.

Requests that arrive while a re-list runs coalesce into one more run after it. There is no periodic re-list. A re-list broadcasts `plane.changed` even when nothing changed.

- The response to `plane.refresh` or `plane.createDraft` comes **before** the `plane.changed` it causes. A client **MUST NOT** expect the new draft in the model when the response arrives.
- If the watcher cannot be set up, the daemon runs without it; only the other triggers re-list.
- A client **SHOULD** call `plane.refresh` after a `plane.dispatch` that changes planes: neither `plane.dispatch` nor `plane.projects` requests a re-list.

:::caution Open question

A `plane.dispatch` that changes planes shows in the model only through the watcher, which sees no change below a plane root's top level or its `.bitplane` directory.

:::

:::caution Open question

No `bp` run has a timeout (only the startup probe does, 5 s). A `bp list` that never exits stalls the re-list task: no `plane.changed` follows, while `plane.refresh` still answers `{}`.

:::

### How a `bp` answer is judged

`plane.projects`, `plane.dispatch` and the re-list judge a finished `bp` run the same way:

| `bp` | Result |
| --- | --- |
| exits `0` or `3` with JSON on stdout | the answer: `plane.dispatch`'s `response`, verbatim |
| exits with any other code, and the last line of stderr holds an error envelope (from its last `{"error":`, with a string `error`) | `BP_REFUSED`: `message` is the envelope's `message`, `data.detail` the envelope verbatim, whatever its `error` tag |
| fails to start, dies on a signal, or answers nothing of the above | internal error `-32603`, whose message starts `bp could not be run:` and ends with the tail of stderr (its last 20 lines, at most about 2000 characters) |

Exit `3` is `bp`'s success with a finding; it is not an error. A `bp` run is never killed: when the connection that asked closes, `bp` runs to its end and only the answer is dropped.

### The planes directory and `bp`

The daemon passes its planes directory to every `bp` with `--planes-dir`, so `bp` never uses one of its own choosing.

:::caution Open question

The daemon resolves the planes directory from the environment only, never from `bp`'s config file. A user whose `bp` config sets `planes_dir` sees one set of planes in a terminal's `bp` and another through the daemon.

:::

:::caution Open question

The daemon does not check `bp`'s `contract`; nothing says which contracts a client decoding `bp`'s responses must accept.

:::

## Creating a plane

`plane.create` runs one `bp` as a [job](job) of kind `plane.create`. Job state, the log, cancel, dismiss and restarts behave as for every job.

```mermaid
sequenceDiagram
  participant C as client
  participant D as daemon
  participant B as bp
  C->>D: plane.create { args }
  D->>B: spawn bp with progress on fd 3
  D-->>C: job.changed (running)
  D-->>C: result { job }
  D->>B: the request on stdin
  B-->>D: progress events
  D-->>C: job.changed (phase)
  B-->>D: stderr lines
  D-->>C: job.log (to watchers)
  B-->>D: exit, response or error envelope
  D-->>C: job.changed (final status, detail)
  D-->>C: plane.changed
```

- `args` is `bp`'s plane-create request. It **MUST** be a JSON object (else `-32602`); the daemon sets its `action` to `plane_create`, overwriting any given, and validates nothing else. The id rules are `bp`'s: a bad id is `bp`'s refusal, and ends the job `nothingCreated`.
- If `bp` cannot be started, the call fails with an internal error and no job exists. Otherwise the job is created, its `job.changed` is broadcast, and the response names it. The `job.changed` **MAY** arrive before the response.
- A refusal by `bp` is never a `BP_REFUSED` error on `plane.create`: it is the job's outcome.
- While the job runs, `detail` is a [`PlaneCreateDetail`](/reference/types#PlaneCreateDetail) holding only `plane`, the request's `id` when it is a string. `bp` may pick the id itself; the final `detail` carries the one it used.
- `phase` is the furthest step any member has started, from `bp`'s progress events: `fetch` → `fetching`, `worktree` → `addingWorktrees`, `script` → `runningScripts`. Other events change nothing.
- The log is `bp`'s stderr, one line per entry, verbatim, without the newline; a final line without a newline is logged too. The error envelope, being stderr's last line, is in the log as well.
- Cancel sends SIGINT to `bp`'s process group, scripts included. The job then ends with whatever `bp` answers after unwinding.
- When the job has finished, the model is re-listed: the new plane appears in the `plane.changed` after the job's final `job.changed`. The watcher may show the plane earlier, before its worktrees exist; a client **MUST** take the outcome from the job, never from the model.

### How the job ends

The final status comes from `bp`'s answer alone, never from the disk, checked in this order:

| `bp`'s answer | `status.state` | `detail` gains |
| --- | --- | --- |
| A create response on stdout (with an `id`), whatever the exit code, with `remnant: true` | `partial` | `plane`, `root`, `response` |
| … with `interrupted: true` and no member kept (a member is kept when its `outcome` is `ok` and its `detail.unwound` is `false`) | `nothingCreated` | `plane`, `root`, `response` |
| … otherwise, including an interrupt after members were kept | `succeeded` | `plane`, `root`, `response` |
| An error envelope with `error: "script_failed"` | `scriptFailed` | `envelope` |
| An envelope with `error: "create_aborted"` whose `remedy` starts `Nothing was left behind` | `nothingCreated` | `envelope` |
| Any other `create_aborted` envelope | `partial` | `envelope` |
| An envelope with any other `error` | `nothingCreated` | `envelope` |
| Nothing of the above: `bp` died, or answered something else | `failed`, with a `reason` naming the cause | nothing |

`root` is the response's `directory`, absolute.

:::caution Open question

`bp`'s `create_aborted` envelope does not say whether it left a remnant, so the daemon tells a clean unwind from a remnant by the wording of its `remedy`.

:::

## Errors and recovery

| Situation | What the client gets | What it should do |
| --- | --- | --- |
| The module is unavailable (no `bp`, or its probe failed) | `MODULE_UNAVAILABLE` on every `plane.*` call; the capability's `reason` names the fix | Hide plane features and show the reason |
| `bp` ran and said no (`plane.projects`, `plane.dispatch`) | `BP_REFUSED`, `data.detail` the envelope | Show the envelope's `message` and `remedy`; retry a `lock_timeout` later |
| `bp` ran and said no (re-list) | `plane.changed` with `listError.envelope`; the last good rows kept | Show the error beside the stale rows |
| `bp` could not be run, died, or answered garbage | internal error `-32603` naming the cause and stderr's tail; `listError` without `envelope` on a re-list; `failed` on a `plane.create` job | Show it as a broken `bp` install |
| `plane.createDraft` with an id `bp` would refuse | `-32602`, with a message saying which rule failed | Let the user fix the id |
| `plane.createDraft` names an existing entry | `PLANE_EXISTS`, `data.detail` `{ id }` | Pick another id |
| The planes directory or the draft could not be made | internal error `-32603` naming the path | Show it |
| `plane.create` with `args` not an object, or params that do not parse | `-32602` | Fix the request |
| `bp` refused or failed during `plane.create` | the job's final status, with `detail.envelope` | Show the outcome from the job |
| The daemon restarted | a new `instance` | Call `plane.list` and wait for `plane.changed`; gone rows from before are lost |

:::caution Open question

The checked example of `PLANE_EXISTS` has the message `login-fix already exists in /home/ada/planes` and no `detail`. The daemon sends `login-fix already exists` with `detail: { "id": "login-fix" }`.

:::

## Example: a draft and a plane

1. `plane.list` → the model; `refreshedAt` set, so it is current.
2. `plane.createDraft { id: "scratch" }` → `{}`; a `plane.changed` follows with a `draft` row `scratch`.
3. `plane.projects` → the projects to offer as members.
4. `plane.create { args: { id: "login-fix", members: ["@acme/api"], … } }` → `{ job }`; a `job.changed` (`running`, `detail.plane: "login-fix"`) is broadcast.
5. `job.watch { jobs: [job] }` for the log; `job.changed` moves `phase` through `fetching`, `addingWorktrees`, `runningScripts`.
6. `job.changed` with `status.state: "succeeded"` and `detail.root`; then `plane.changed` shows `login-fix` as a `plane` row with its members.

See each method's examples in the [Reference](/reference/daemon/plane).
