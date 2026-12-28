# Agent Lifecycle State Machine

Status: draft discussion document for the repo-local agent-cowork stack

This document is not a Mycel product roadmap item. It is a repo-local
coordination aid for discussing agent lifecycle, workcycle transitions, and
execution-policy behavior such as guard blocks and blocked closeout.

## Scope

This draft covers `--coordinated` sessions in a shared checkout. [Solo work](AGENT-ENVIRONMENT.md) has no local lifecycle transitions. The coordinated workflow covers these operations.

- registry lifecycle state
- work cycle begin/end
- guard-driven blocking
- mailbox handoff expectations
- blocked-closeout behavior

It is intentionally narrower than the full coordination docs. The goal is to
make state and transition discussion easier before we refine wording in the
canonical process docs or scripts.

## State Diagram

```mermaid
stateDiagram-v2
    [*] --> Unclaimed

    Unclaimed --> Paused: claim
    Paused --> Active: start and begin

    Inactive --> Active: begin
    Active --> Inactive: end

    Active --> Blocked: guard block
    Active --> Paused: pause / park / takeover handoff
    Paused --> Active: resume / recover

    Blocked --> Inactive: blocked_closeout

    Active --> Done: explicit completion
    Inactive --> Done: explicit completion
    Paused --> Done: abandon / retire
```

## State Intent

| State | Meaning | What it is for | What it is not |
|---|---|---|---|
| `Unclaimed` | No agent identity has been created yet. | Pre-bootstrap state. | Not a registry entry. |
| `Inactive` | The agent exists, but no work cycle is currently open. | Normal between-cycle resting state. | Not proof that the guard is clear. |
| `Active` | A work cycle is currently open. | Normal implementation / review / investigation work. | Not automatically safe to continue if an execution guard is active. |
| `Blocked` | Execution policy says the agent must not continue normal state-changing work. | Hard-stop for commit/push/normal end while a guard block is active. | Not the canonical lifecycle state by itself; the registry still owns lifecycle truth. |
| `Paused` | Work is intentionally parked. | Recovery, takeover, or deferred continuation. | Not the same as stale-active or blocked. |
| `Done` | Work is explicitly finished or retired. | Terminal-ish state for completed or abandoned work. | Not just "inactive for now". |

## Transition Table

| Current State | Event | Guard / Condition | Next State | Side Effects | Reject? | Notes |
|---|---|---|---|---|---|---|
| `Unclaimed` | `claim` | valid task | `Paused` | allocate a UID, display slot and mailbox | no | Pending confirmation. |
| `Paused` | `start` and `begin` | valid claim | `Active` | confirm the identity and create bootstrap and batch checklists | no | Bootstrap runs these steps in sequence. |
| `Inactive` | `begin` | not blocked, begin succeeds | `Active` | registry touch/start, workcycle checklist, before-work line | no | Normal cycle start. |
| `Active` | `end` | not blocked, normal closeout path | `Inactive` | registry finish, checklist scan, mailbox validation, after-work line | no | Normal cycle completion. |
| `Active` | context compaction | matching thread evidence | `Active` | show a warning | no | Continue with the current UID and batch. |
| `Active` | execution block | guard reports a blocking reason | `Blocked` | reject normal publication and closeout | yes | Guard state is separate from registry activity. |
| `Blocked` | `end` | no `--blocked-closeout` flag | rejected | none beyond error output | yes | Must not look like normal completion. |
| `Blocked` | `end --blocked-closeout` | guard block and one open continuation for the current scope | `Inactive` | explicit blocked-closeout summary, mailbox diagnostics, after-work line | no | Non-normal closeout path. |
| `Blocked` | `agent_safe_commit` | blocked | `Blocked` | print blocked message | yes | Hard-stop on state-changing work. |
| `Blocked` | `agent_push` | blocked | `Blocked` | print blocked message | yes | Hard-stop on landing work. |
| `Active` | `pause/park` | explicit workflow decision | `Paused` | registry paused, mailbox handoff | no | Useful for takeover or intentional parking. |
| `Paused` | `resume/recover` | correct continuation flow | `Active` | read handoff, reopen work cycle | no | Resume path. |
| `Blocked` | `new_chat_bootstrap + clear_guard` | allowed recovery flow | `Active` or `Inactive` | new agent/bootstrap flow, possible guard clear | no | This remains partly future design; current first-pass guard does not yet implement clear. |
| `Active` / `Inactive` / `Paused` | `mark done` | work truly finished or retired | `Done` | registry done | no | Explicit completion, not just silence. |

## State Invariants

### `Active`

- A work cycle is open.
- Normal `end` should be allowed unless guard or other validation says otherwise.
- A completed solo batch can close without a handoff. One open continuation and one open planning note are the maximum.

### `Inactive`

- No work cycle is open.
- A later `begin` is allowed.
- `Inactive` alone does not imply guard state is clear.

### `Blocked`

- `agent_safe_commit` must reject.
- `agent_push` must reject.
- Normal `end` must reject.
- `end --blocked-closeout` requires an open continuation, including in batch 1.
- The blocked reason should be explainable from persisted guard state.

### `Paused`

- Work is intentionally parked.
- Resume should rely on handoff/recovery context.
- `Paused` should not be treated as generic failure or stale-active by default.

### `Done`

- Normal work cycles should not continue without an explicit new claim or recovery decision.
- A `Done` agent is not just "inactive for now".

## Compaction and blocked closeout

Context compaction alone is a warning. Keep the current UID and batch. An explicit guard block prevents commit, push and normal closeout.

1. Leave an open continuation in the registered mailbox for the current scope. Include evidence, the blocker and the next step.
2. Use `end --blocked-closeout`. A missing, duplicate or unrelated continuation leaves the batch pending.
3. Successful blocked closeout records the interruption and marks the registry entry inactive. It does not grant permission to publish.

## Open Questions

1. Should `Blocked` remain only an execution-policy overlay, or should some guard reasons also map to a first-class registry status?
2. Should blocked closeout require a dedicated mailbox template instead of reusing the normal continuation slot?
3. When `agent_guard.py clear` is added, which flows are allowed to clear a block: only fresh bootstrap, or explicit recover/takeover too?
4. Should some stale-active outcomes write guard state, or stay purely in the registry reconciliation layer?
5. Do we want a machine-readable transition table in JSON or YAML for test generation later?

## Recommended Discussion Workflow

When reviewing this state machine, use all three of these together:

1. the Mermaid state diagram for overall shape
2. the transition table for exact behavior and side effects
3. the invariants list for test design and bug finding

That combination is usually more useful than relying on only a diagram or only prose.
