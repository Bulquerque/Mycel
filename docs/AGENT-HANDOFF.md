# Agent Handoff Protocol

Status: active local-mailbox protocol for multi-agent coordination

## Across environments

Start from the current GitHub branch, commits, issues, draft PRs and CI. For unfinished work, record the scope, base and tip, paths, checks, blocker and next step where the next agent can find them. Post only when authorized. Otherwise return a private handoff with a [verified patch](AGENT-ENVIRONMENT.md#offline-handoff-and-return) for unpublished changes. A fresh clone has no access to other workspaces' mailboxes.

## Shared checkout

Use the local gitignored mailboxes below only for coordinated work in the same checkout.

For agent discovery and scope lookup, read [AGENT-REGISTRY.md](./AGENT-REGISTRY.md) and the local `.agent-local/agents.json` file first. Do not use mailbox traffic as a substitute for registry assignment confirmation.

For the task checklist and per-agent checklist copy locations, read [ROLE-CHECKLISTS/README.md](./ROLE-CHECKLISTS/README.md).

Live mailbox files are local and not committed. Each agent should use the mailbox path declared in `.agent-local/agents.json`.

Use `scripts/mailbox_handoff.py create` when you want the tool to render a tracked mailbox template for you. For open current-state entries, the tool appends the new entry and automatically marks older `Status: open` entries in the same handoff slot as `superseded`. Use `scripts/mailbox_handoff.py close` after an agent absorbs or otherwise closes an exact source handoff; the command records who closed it and when.

The directory is ignored by git through `.gitignore`, except for tracked template examples such as `.agent-local/mailboxes/EXAMPLE-planning-sync-handoff.md`, `.agent-local/mailboxes/EXAMPLE-planning-sync-resolution.md`, `.agent-local/mailboxes/EXAMPLE-work-continuation-handoff.md`, `.agent-local/mailboxes/EXAMPLE-delivery-continuation-note.md`, and `.agent-local/mailboxes/EXAMPLE-doc-continuation-note.md`.

## Modes

Every chat uses the same agent role. Coordinate by UID and scope. For a change that one agent can finish, update the affected code and docs together. Use the mailbox when another session needs context.

## Mailbox Files

Default pattern:

- `.agent-local/mailboxes/<agent_uid>.md`
  one mailbox per agent, with peer-to-peer handoff entries addressed by scope and stable uid

Shared fallback pattern:

- `.agent-local/coding-to-doc.md`
  implementation handoff, doc-impact notes, planning-surface follow-up, and unresolved doc requests
- `.agent-local/doc-to-coding.md`
  clarification requests, ambiguity reports, missing-source warnings, and doc-triggered follow-up requests

Append new entries to the end of each mailbox file so the mailbox reads oldest-to-newest from top to bottom.

If the file does not exist yet, create it locally when the first message is needed.

If a chat is interrupted and another agent takes over, add one short takeover line near the top of the replacement mailbox, for example:

- `taking over from agent-2 after interrupted chat`

Mailbox retention and cleanup policy:

- active working-set uid-based mailboxes stay in `.agent-local/mailboxes/`
- `.agent-local/mailboxes/EXAMPLE-planning-sync-handoff.md`, `.agent-local/mailboxes/EXAMPLE-planning-sync-resolution.md`, and `.agent-local/mailboxes/EXAMPLE-work-continuation-handoff.md` stay in place and are never deleted by cleanup
- once an agent entry has been removed from `.agent-local/agents.json`, its uid-based mailbox becomes an orphaned mailbox candidate
- orphaned uid-based mailboxes older than 3 days should be deleted; there is no archive step
- `scripts/agent_work_cycle.py end` auto-runs mailbox orphan cleanup for stale uid-based mailboxes older than the retention window
- use `scripts/mailbox_gc.py` when you need to inspect mailbox references directly or run mailbox cleanup outside the normal work-cycle closeout path
- shared fallback mailbox files should stay small; each shared fallback file is limited to `1024` bytes
- `npm run handoffs:inactive` finds inactive agents across tasks, including the three legacy roles. The earlier `handoffs:inactive-coding` command remains an alias.
- shared fallback mailbox files outside `.agent-local/mailboxes/` are not touched by `scripts/mailbox_gc.py`; remove those only by explicit team decision

## Workflow

1. For completed solo work, close the cycle without adding a note. Resolve any earlier handoff that the work absorbed.
2. For a continuation or blocked closeout, write a `Work Continuation Handoff` with the current scope, evidence and next step. A blocked batch needs an open continuation even in batch 1.
3. When planning needs a separate follow-up, leave a `Planning Sync Handoff` with the affected files and surfaces. Before a sync, compare the relevant notes with landed changes.
4. Read the latest relevant inactive handoff before taking over. An active peer retains ownership. A newer note supersedes only the previous open note of the same kind.

## Closing An Absorbed Handoff

Close the source entry only after its context has actually been absorbed, replaced, or found blocked. Bootstrap review by itself does not close a handoff.

Use the stable source `agent_uid`, exact template kind, exact scope, and the absorbing agent's reference:

```sh
python3 scripts/mailbox_handoff.py close agt_source1234 work-continuation \
  --scope 'profile ergonomics' \
  --actor-ref agent-3
```

The default terminal status is `resolved`. Use `--status blocked` or `--status superseded` when that more accurately describes the outcome, and `--note` for a short audit explanation. The command updates exactly one matching open entry and adds `Closed at` and `Closed by` fields. It makes no change if the scope is missing or matches more than one open entry.

If the work is issue-first, the same summary can also be mirrored into the issue comment, but the local mailbox remains the default agent-to-agent transport.

## Required Fields

Every mailbox entry should include:

- date
- mode
- scope
- status
- files touched
- behavior change
- protocol/schema/CLI/fixture impact
- verify commands
- docs impacted
- planning impact
- remaining follow-up

Every `Work Continuation Handoff` should also include:

- current state
- next suggested step
- blockers
- last landed commit when one exists

Optional localized continuation fields:

- `Current state (zh-TW)`
- `Next suggested step (zh-TW)`

When those localized fields are present, locale-aware closeout helpers should prefer the matching localized bullets over the base field instead of mixing languages in the rendered next-work-item output.

Allowed `status` values:

- `open`
- `resolved`
- `blocked`
- `superseded`

Suggested `planning impact` values:

- `none`
- `design-note`
- `progress`
- `roadmap`
- `checklist`
- short combinations such as `design-note + checklist`

## Entry Template

The [registry guide](AGENT-REGISTRY.md#planning-sync-handoff) includes a planning example. Use `.agent-local/mailboxes/EXAMPLE-planning-sync-resolution.md` for a reply. Existing `Doc Continuation Note` and `Delivery Continuation Note` headings remain readable.

## Work Continuation Handoff

Leave a continuation when another session needs to pick up the scope. Record the latest state, any blocker and a concrete next step. Keep the note open until it is resolved, superseded or marked blocked by the agent that takes it over.

Copyable continuation template:

```md
## Work Continuation Handoff

- Status: open
- Date: 2026-03-12 22:30 UTC+8
- Source agent: agent-2 (agt_coding1234/gpt-5.4/medium)
- Scope: <scope>
- Files changed:
  - `<path>`
  - `<path>`
- Behavior change:
  - <one short sentence>
- Verification:
  - `<command>`
  - `<command>`
- Last landed commit:
  - <short-sha subject> or `none`
- Current state:
  - <what is landed or locally understood now>
- Current state (zh-TW):
  - <optional Traditional Chinese current-state text for zh-TW closeout output>
- Next suggested step:
  - <best next narrow slice if another agent resumes>
- Next suggested step (zh-TW):
  - <optional Traditional Chinese next-step text for zh-TW closeout output>
- Blockers:
  - `none` or <one short blocker sentence>
- Notes:
  - <optional short context>
```

For a ready-made starting point, copy `.agent-local/mailboxes/EXAMPLE-work-continuation-handoff.md`, or use `scripts/mailbox_handoff.py`.

## Open Slot Rule

Each unified mailbox may contain at most one open continuation across all three heading formats, plus one open planning note. `scripts/mailbox_handoff.py create` supersedes an older continuation even after a task change. A new continuation leaves the planning note open. `end` rejects duplicates.

An already open legacy batch retains its previous checklist and closeout rules. Migrate it by starting its next batch normally.
