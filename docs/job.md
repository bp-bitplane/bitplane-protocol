---
title: Jobs
---

# Jobs

The `job.*` methods are root methods: every daemon serves them, whatever its [capabilities](handshake#capabilities). They track work that outlives the client that started it. Their shapes are in the [Reference](/reference/daemon/root#job-list); this page is how they behave together.

## Concepts

- A **job** is one piece of long-running work on the host, with an id, a status, a phase, a log, and cancel. It keeps running when the client that started it disconnects or quits.
- A job's **kind** says what work it does. Modules contribute kinds; the root owns the one job table, so a client handles every kind with the same methods. Today the only kind is `plane.create`, started by [`plane.create`](/reference/daemon/plane#plane-create), whose reply carries the job id.
- A job's **detail** is the kind's own object; `plane.create`'s is a [`PlaneCreateDetail`](/reference/types#PlaneCreateDetail).
- `startedBy` is the `client` from the [`hello`](/reference/daemon/root#hello) of the host connection that started the job. It is for display only: **any** client may cancel or dismiss any job.
- A job's **log** is a list of text lines, kept in memory by the daemon. For `plane.create` each line is one line of `bp`'s stderr, without its newline.

## Job lifecycle

```mermaid
stateDiagram-v2
  [*] --> running: plane.create
  running --> running: phase advances
  running --> finished: the work ends, or the daemon restarts
  state finished {
    succeeded
    scriptFailed
    nothingCreated
    partial
    failed
  }
  finished --> [*]: job.dismiss, or evicted
```

- A job starts `running`. Every other status is **final**: once a job leaves `running` it never changes again, and `finishedAt` is set.
- `phase` is absent until the work reports one, and only moves forward: `fetching`, `addingWorktrees`, `runningScripts`. It stays at the furthest step reached when the job finishes. For `plane.create` it is the furthest step **any** member has started.
- `detail` may change when the job finishes; `plane.create` adds `bp`'s answer (`root`, `response` or `envelope`) then. A client **SHOULD** replace its copy of a job wholesale on every `job.changed`.
- A finished job stays in the table until a client dismisses it or the daemon evicts it. The daemon keeps at most **50** finished jobs; when another job finishes, the ones finished earliest past that count are removed, each with a `job.removed`.

### What a `plane.create` job's status means

The final status is `bp`'s answer alone; the daemon never inspects the plane on disk to decide it.

| `status.state` | Meaning |
| --- | --- |
| `succeeded` | The plane was created |
| `scriptFailed` | The plane was created, and a script it ran failed |
| `nothingCreated` | `bp` refused, or unwound everything it had made |
| `partial` | `bp` could not take back all it made; the plane is a remnant |
| `failed` | No answer: `bp` could not be run or waited for, died, answered with something else, or the daemon restarted under it. `reason` says which |

### Cancel

`job.cancel` interrupts a running job (for `plane.create`, a SIGINT to `bp`'s process group) and replies at once. It does **not** finish the job: the job keeps running until the work answers, and its final status arrives as `job.changed`. There is no `cancelled` status. A cancelled `plane.create` ends with whatever `bp` answers after unwinding, which can be `nothingCreated`, `partial`, or `succeeded` when it was interrupted too late to unwind.

A client **MUST NOT** treat a successful `job.cancel` as the end of the job.

### Across daemon restarts

The daemon persists the job table (not the logs). After a daemon restart, which a client sees as a new `instance` in [`hello`](handshake#the-hello-result):

- every job comes back under the **same id**;
- a job that was `running` comes back `failed` with `reason: "daemon restarted"` and `finishedAt` set to the restart; the work it stood for may have been left half done;
- every restored job's log is a single note line saying the log was lost.

No `job.changed` or `job.removed` is sent for this. A client that sees a new `instance` **MUST** call `job.list` and replace its jobs, and **MUST** send `job.watch` again for the logs it wants.

## Job events

`job.changed` and `job.removed` are **broadcast** to every connection.

- `job.changed` carries the whole job when it starts, when its phase advances, and when it finishes. Log lines do not cause one.
- `job.removed` follows `job.dismiss`, and each eviction of an old finished job.

A client **MAY** keep its job list current from `job.list` plus these two events alone. `job.list` returns running jobs and finished ones not yet removed.

:::caution Open question

`job.list` returns jobs in the order the daemon took them on, which the [type](/reference/types#JobListResult) calls oldest first. After a restart in which the daemon adopts another daemon version's jobs, those follow its own, so the list is not strictly ordered by `startedAt`.

:::

## Logs

Logs are **scoped**: `job.log` goes only to connections that asked for that job with `job.watch`.

- `job.watch { jobs }` **replaces** the connection's log scope; `jobs: []` empties it. The scope belongs to the host connection and ends with it.
- For each job new to the scope, the daemon first sends the job's **backlog**: every line it still holds, as one `job.log`. Then it sends **live** lines as the job writes them, in `job.log` events of one or more lines each. A job already in the previous scope gets no second backlog.
- Backlog and live lines together are the log without gaps or repeats: no line is lost or sent twice between them.
- A job whose log is still empty gets no backlog event; its first lines arrive live.
- A finished job sends its backlog and nothing after it.
- A job id the daemon does not have gets `job.removed` on that connection at once, and is not added to the scope.

The daemon keeps the **tail** of each log: at most **10 000** lines and **1 MiB** of line text. On a backlog, `dropped` counts the earlier lines evicted since the job started; it is absent when none were. Live events never carry `dropped`.

A client **SHOULD** watch only the jobs whose log it shows, and **SHOULD** send `job.watch` again after every reconnect.

:::caution Open question

The `job.removed` a `job.watch` sends for an unknown job goes only to the watching connection, while the [Reference](/reference/daemon/root#job-removed) describes `job.removed` as broadcast.

:::

## Ordering and concurrency

- `job.watch` answers **before** it sends any backlog: on that connection the response comes first, then the backlogs, then live lines.
- On a watching connection, every `job.log` line of a job arrives before the `job.changed` that finishes it.
- Broadcast events and responses are not ordered relative to each other. The `job.changed` for a new job can arrive before or after the `plane.create` response that names it, and the `job.removed` for a dismissed job before or after the `job.dismiss` response. A client **MUST** accept a `job.changed` for a job it has not heard of yet, and **MUST** accept a response or event about a job it already removed.
- When a connection falls too far behind on broadcast events it can miss some without being told (see [Handshake](handshake#after-the-handshake)); a client **SHOULD** call `job.list` again after any long stall.

## Errors and recovery

| Situation | What the client gets | What it should do |
| --- | --- | --- |
| The job id is unknown: never started, dismissed, or evicted | `UNKNOWN_JOB` (`detail.job` is the id) | Drop the job; re-list |
| `job.cancel` on a finished job | `JOB_FINISHED`, `detail` holds `job` and its final `status` | Show the final status |
| `job.dismiss` on a running job | `-32600` (invalid request) | Cancel it, wait for its final `job.changed`, then dismiss |
| `job.watch` names an unknown job | `job.removed` for it, on this connection | Drop the job |
| The job ended `failed` | `reason` | Show it; for `daemon restarted`, offer to inspect or repair the plane |
| The connection dropped | — | Reconnect, handshake, compare `instance`, `job.list`, `job.watch` again |
| The daemon restarted | a new `instance` | Replace all jobs from `job.list`; running ones are now `failed` |

:::caution Open question

`job.dismiss` on a running job is refused with the generic JSON-RPC `-32600` and no `data.code`, where `job.cancel` on a finished job has its own protocol code. The refusal is not listed among `job.dismiss`'s errors in the Reference.

:::

## Example: create a plane and follow it

```mermaid
sequenceDiagram
  participant C as client
  participant D as daemon
  C->>D: plane.create { args }
  D-->>C: event job.changed { running }
  D-->>C: result { job: "j1" }
  C->>D: job.watch { jobs: ["j1"] }
  D-->>C: result {}
  D-->>C: event job.log { j1, backlog }
  D-->>C: event job.changed { phase: addingWorktrees }
  D-->>C: event job.log { j1, live lines }
  D-->>C: event job.changed { succeeded, detail.root }
  C->>D: job.dismiss { job: "j1" }
  D-->>C: event job.removed { j1 }
  D-->>C: result {}
```

1. `plane.create { args }` → `{ job }`; a broadcast `job.changed` announces the job `running`, before or after the response.
2. `job.watch { jobs: [job] }` → `{}`, then the backlog, then live `job.log` lines.
3. `job.changed` events advance `phase`, and the last one carries the final status and `detail`.
4. `job.watch { jobs: [] }` when the log is no longer shown.
5. `job.dismiss { job }` once the user has seen the outcome; every connection gets `job.removed`.

See each method's examples in the [Reference](/reference/daemon/root#job-list).
