# Repo Working Agreements

## Choose the workflow

Start with the lightest path that covers the request. Apply [local settings](./AGENTS-LOCAL.md) in every mode.

| Request | What to do |
| --- | --- |
| Discussion, explanation or locating a file | Answer directly. Skip bootstrap, registry, checklists and handoff. |
| Read-only review | Check `git status -sb` and identify the reviewed revision with `git rev-parse --short HEAD`. Note any relevant local changes. Report findings, evidence and limits. Leave the registry and mailbox unchanged. |
| Implementation, publishing or coordinated work | Use the tracked cycle below. This includes writing a report into the repo, taking over a task and leaving a durable handoff. |

When a review turns into a fix, start tracking before the first edit. A follow-up question within an active cycle stays in that cycle. Honor explicit role or bootstrap requests. These paths do not change GitHub identity, write permissions or agent blocks.

## Git workflow

- Land only the requested commits for the current work item on `origin/main`. Use `python3 scripts/agent_push.py <tip-sha> --agent-id <agent-uid>` after the commit succeeds. Keep commit and push serial. <!-- item-id: git.push-after-own-change -->
- Inspect `git log --oneline origin/main..<tip-sha>`. A single commit is the default. For a batch, add one `--include <sha>` per earlier intended commit. Every outgoing commit must carry the same single `Agent-Id` trailer. Use `--dry-run` for a remote check without a branch update.
- If another chat's unpushed work is in the range, isolate your own commits on the current remote base. Never add a foreign SHA to the allowlist to pass the check.
- If `origin/main` moved, fetch and rebase your own work, review the updated range and use the new SHAs. Never force-push or push a local branch name.
- During rebase conflicts, preserve user changes first, then already-pushed `origin/main` changes from other chats, and then re-apply this chat's work on top; if the conflict cannot be resolved confidently, stop and ask the user instead of guessing.
- Use `scripts/check-plan-refresh.py` to manage planning cadence: `sync doc` is due after 10 commits, `sync issue` is due after 10 commits, and `sync web` is due after 20 commits.
- The `doc` role owns `scripts/check-plan-refresh.py` and must run it after each completed work item while preparing next items; if it reports `due`, include the due planning surfaces in the next items. `coding` and `delivery` agents must not run it.
- When `coding` or `delivery` work produces roadmap, checklist, progress-page, issue-triage, or process-status material that may affect planning sync, hand that material to `doc` through the registry mailbox instead of running `scripts/check-plan-refresh.py` directly.
- Before starting `sync doc` or `sync web`, `doc` must scan the relevant handoff mailboxes for recent open or unresolved planning notes and use them as collection input for the sync batch.
- If the planning-refresh cadence checker reports `due`, use [`docs/PLANNING-SYNC-PLAN.md`](docs/PLANNING-SYNC-PLAN.md) as the single entry point for the next planning-sync batch.
- Do not check CI immediately after each push, since the workflow may still be running.
- Only the `coding` and `delivery` roles check the latest completed CI status for the previous push before starting the next piece of work and report any failures.
- When deciding whether a checklist closure claim still stands after follow-up fixes, treat the latest green landed commit for that change as the validation point; the first commit that introduced the change does not itself need to be the green one if a later landed fix preserves the same substantive closure.
- The `doc` role does not check CI.

## Git identity (User vs Agent)
- User commits should keep the user's normal local git identity.
- Agent commits should use a distinct agent identity instead of the user's identity.
- When [`AGENTS-LOCAL.md`](./AGENTS-LOCAL.md) defines the concrete agent git identity rules for this workspace, use that file as the local source of truth for the per-commit `user.name` and `user.email` values.
- Preferred setup: keep repo `user.name/user.email` for the user; the agent overrides per commit:
  - `git -c user.name='<agent-name>' -c user.email='<agent-email>' commit --no-gpg-sign -m "..."`
- Use `python3 scripts/agent_safe_commit.py --name '<agent-name>' --email '<agent-email>' --agent-id '<agent-uid>' -m "..." -- <path>...`. It checks for unrelated staged paths and prepares the commit in a private index. A rejected commit leaves the original staging intact. <!-- item-id: git.agent-safe-commit -->
- The helper records `Agent-Id` and `Model`. If session lookup is unavailable, the registered model or an explicit `--model-id` supplies the fallback. Unavailable effort or token counts are omitted. An invalid explicit `--state-db` stops the commit. These metadata rules never substitute a different GitHub identity.

## Local overlays
- If [`AGENTS-LOCAL.md`](./AGENTS-LOCAL.md) exists, apply it together with this file for repo-local or user-local communication, language, timezone, or workflow overlays.

## Documentation layering
- Treat this file, [`AGENTS.md`](./AGENTS.md), as the canonical source for shared agent-process rules that apply across roles and chats.
- Treat [`AGENTS-LOCAL.md`](./AGENTS-LOCAL.md) as the canonical overlay for repo-local or user-local variations on those shared rules.
- Treat [`docs/AGENT-REGISTRY.md`](docs/AGENT-REGISTRY.md) as the registry-specific source for agent identity, mailbox, lifecycle, recovery, and coordination details; keep shared workflow restatements there short and point back to this file when possible.
- Treat [`docs/ROLE-CHECKLISTS/README.md`](docs/ROLE-CHECKLISTS/README.md) as the checklist-system source for role-checklist layout, copy locations, and shared checklist conventions.
- Treat the tracked role checklist sources under [`docs/ROLE-CHECKLISTS/`](docs/ROLE-CHECKLISTS/README.md) as role-specific delta documents; they should add role-specific requirements and avoid restating shared process rules except for a short pointer when needed.
- When multiple agent-process Markdown files overlap, keep the normative shared rule in the highest-layer document and trim lower-layer documents to the role-specific or system-specific details plus a clear link back here.

## Terminology
- `work item` means the concrete task the agent is currently trying to complete for the user.
- A tracked cycle runs from `agent_work_cycle.py begin` to a successful `agent_work_cycle.py end` for one work item.
- `bootstrap batch 1` means the first workcycle batch created as part of a fresh-chat bootstrap.
- `next-stage options` means the concrete follow-up choices offered to the user at the end of a completed work cycle.

## Communication
- When replying, assume the agent and user are on the same team; use “we/our” phrasing where appropriate.
- If the user misuses a technical or product term, correct it plainly and continue the answer using the correct term; do not mirror the incorrect term in the response except when briefly identifying the mistake.
- Respect the user's preferred response language, including locale-specific variants when the user or repo overlay specifies them. <!-- item-id: communication.preferred-response-language -->
- Agents may directly tighten wording in `AGENTS.md` when the edit only removes ambiguity from an already-required behavior and does not change scope, authority, or enforcement. If the proposed rule edit would expand workflow obligations, decision rights, or who is bound by the rule, ask the user first. <!-- item-id: communication.rule-clarification-vs-ask-first -->
- Lead with the result and relevant evidence. Keep the generated timestamps, file tables and next-work suggestions available for diagnostics. Include them in chat only when requested or useful for a decision.
- When alternatives matter, explain the tradeoff and give a recommendation. For prioritization, consider the current roadmap and recent code quality findings.
- As the project grows, proactively suggest mature modules, libraries, or frameworks at the right time when they would clearly reduce maintenance risk or simplify the design. Do not wait for the user to ask if the need is becoming obvious (for example, suggesting `clap` once CLI argument parsing becomes complex).
- When code or tests start showing large repeated patterns, actively consider whether a mature module or tool should replace the repetition with a clearer structure (for example, `rstest` cases for repeated validation matrices).
- When suggesting a mature module, library, or framework, explain why now is the right time, what problem it solves, and the main tradeoff of adopting it.

## New chat bootstrap
- Only tracked work needs bootstrap. A fresh bootstrap opens batch 1, so do not run a second `begin` for the same task.
- Bootstrap fast path for a fresh chat:
  - scan the repo root with `ls`
  - read `AGENTS-LOCAL.md` if it exists, then read `.agent-local/dev-setup-status.md`
  - read [`docs/ROLE-CHECKLISTS/README.md`](docs/ROLE-CHECKLISTS/README.md), then read [`docs/AGENT-REGISTRY.md`](docs/AGENT-REGISTRY.md) and `.agent-local/agents.json`
  - run `scripts/agent_bootstrap.py <role> --model-id <model_id>` or `scripts/agent_bootstrap.py auto --model-id <model_id>`
  - if the role is `coding` or `delivery`, check the latest completed CI result for the previous push before starting implementation or delivery follow-up
- The fast path is the default startup flow. Defer broad context gathering until task work begins unless recovery, takeover, or an explicit user request requires it sooner.
- Default deferred reads after bootstrap:
  - `ROADMAP.md` and other broad planning docs
  - full mailbox scans unless the chat is resuming, taking over, or doing `doc` planning-sync work
  - full registry dumps beyond confirming active peers and the claimed agent state
  - broad `.md` sweeps outside the task area
- Scan the repo root with `ls` for a quick top-level layout before using narrower file discovery commands when needed. <!-- item-id: bootstrap.repo-layout -->
- Dev setup:
  - Before repeating environment checks, read `.agent-local/dev-setup-status.md` if it exists. <!-- item-id: bootstrap.read-dev-setup-status -->
  - If `.agent-local/dev-setup-status.md` says `Status: ready` and records the required tool/setup checks for this workspace, a new chat does not need to re-check dev setup during bootstrap. <!-- item-id: bootstrap.skip-dev-setup-when-ready -->
  - During bootstrap, run one lightweight runtime preflight with `scripts/check-runtime-preflight.py` for the baseline agent shell tools used in this workspace. If a required command is missing or exits `126`/`127`, report it as an environment block before starting task work. Do not repeat this generic preflight in every later work cycle unless the user is explicitly debugging the environment. <!-- item-id: bootstrap.runtime-preflight -->
  - If `.agent-local/dev-setup-status.md` is missing or does not say `Status: ready`, read [`docs/DEV-SETUP.md`](docs/DEV-SETUP.md), ensure the required setup items are satisfied, and refresh `.agent-local/dev-setup-status.md` with the repo-local dev-setup status tool. <!-- item-id: bootstrap.refresh-dev-setup-when-needed -->
  - Use [`.agent-local/DEV-SETUP-STATUS.example.md`](.agent-local/DEV-SETUP-STATUS.example.md) as the template for the local status file. <!-- item-id: bootstrap.dev-setup-template -->
- Agent startup:
  - Before starting role-specific checklist work, read [`docs/ROLE-CHECKLISTS/README.md`](docs/ROLE-CHECKLISTS/README.md) as the entry point for canonical role checklist sources and per-agent checklist copy locations. <!-- item-id: bootstrap.read-role-checklists -->
  - For multi-agent startup and role assignment, read [`docs/AGENT-REGISTRY.md`](docs/AGENT-REGISTRY.md) first, then read the local registry file `.agent-local/agents.json`, and use the registry tool for role assignment and startup state. <!-- item-id: bootstrap.read-agent-registry -->
  - Preferred fast path after reading the startup instructions: `scripts/agent_bootstrap.py <role> --model-id <model_id>` to perform the repo-standard bootstrap flow without front-loading broader task research.
  - If the user has already assigned a role, or has explicitly asked to bootstrap/start/claim an agent after reading `AGENTS.md`, complete the repo-standard bootstrap flow immediately instead of asking for confirmation to start bootstrap. A request to inspect, review, quote, or edit `AGENTS.md` by itself is not a bootstrap trigger. <!-- item-id: bootstrap.no-confirm-after-role-read -->
  - If the user did not assign a role for the new chat, use the registry tool to auto-claim a role, then tell the user which role was claimed before moving on to task work. <!-- item-id: bootstrap.claim-auto -->
  - A new chat should claim a fresh agent for itself, even when the role matches an older inactive agent. Only use `resume-check` or `recover` when the same returning chat is resuming its own existing `agent_uid`. <!-- item-id: bootstrap.claim-fresh-agent-for-new-chat -->
  - At the end of bootstrap, read the latest open same-role handoff from another agent when one exists, review it and flag any overlap with the task. <!-- item-id: bootstrap.review-latest-same-role-handoff -->
  - The registry tool generates the agent's bootstrap checklist template at `.agent-local/agents/<agent_uid>/checklists/AGENTS-bootstrap-checklist.md` if it does not exist yet.

## Work Cycle Workflow

- For a returning agent, run `python3 scripts/agent_work_cycle.py begin <agent_ref> --scope "<work item>"` once. The tool already updates the registry. <!-- item-id: workflow.touch-work-cycle -->
- Check `git status -sb` and preserve unrelated changes. <!-- item-id: bootstrap.git-status -->
- Install additional tools only as needed unless the user opts out. <!-- item-id: workflow.install-needed-tools -->
- Before editing, share the plan and relevant repository state. <!-- item-id: workflow.reply-with-plan-and-status -->
- Record touched source files with `python3 scripts/agent_work_cycle.py record-paths <agent_ref> <path>...`. Summarize what changed, verification, push status and remaining limits. Include a detailed table only when helpful. <!-- item-id: workflow.files-changed-summary -->
- After bootstrap batch 1, leave exactly one open same-role handoff and at most one open cross-role handoff. Use `scripts/mailbox_handoff.py` to supersede the previous entry automatically. <!-- item-id: workflow.mailbox-handoff-each-cycle -->
- For an assigned GitHub issue, report the result, verification and remaining work there when authorized. <!-- item-id: workflow.github-issue-update-after-cycle -->
- Run `python3 scripts/agent_work_cycle.py end <agent_ref>`. It checks the shared and role workcycle lists, plus their bootstrap lists in batch 1, handoffs and publication of owned changes. On failure, correct the reported problem in the same batch and retry `end`. Only successful closeout marks the agent inactive. <!-- item-id: workflow.finish-work-cycle -->

The tool retains timestamps and suggested next steps locally. It also handles mailbox and checklist retention. The normal success signal is exit code zero. A blocked closeout is a separate recovery operation.

## Item-ID Checklists
- When an agent reads a Markdown file that carries `item-id` annotations, treat the tracked file as the canonical instruction source; do not use the tracked file itself as the personal work log.
- Before self-tracking progress, the agent should create its own checklist copy under its agent-local checklist directory, preferably with `scripts/item_id_checklist.py`.
- For `AGENTS.md`, the registry and work-cycle tools already generate the standard bootstrap/workcycle checklist copies automatically; use `scripts/item_id_checklist.py` directly when you need another source file or need to regenerate manually.
- In that agent-local copy, every `item-id` line should use checklist-style prefixes such as `- [ ]`, `- [X]`, `- [-]`, and `- [!]` so the agent can mark work in place without changing the tracked source file.
- Use these meanings consistently in the agent-local copy: `- [ ]` means not checked yet, `- [X]` means checked and completed without problems, `- [-]` means not needed for this work cycle, and `- [!]` means checked but problems were found.
- A small set of workcycle items are **scrutinized**: marking them `not-needed` (`[-]`) causes `scripts/agent_work_cycle.py end` to fail with exit code 2. Only mark a scrutinized item `not-needed` if it genuinely does not apply to the current cycle. Scrutinized item IDs and their applicable conditions: <!-- item-id: checklist.scrutinized-not-needed -->
  - `workflow.files-changed-summary` — required whenever this agent changed any source file in the current cycle; pre-existing unrelated worktree changes do not make it required by themselves, the agent must also record each touched source path with `python3 scripts/agent_work_cycle.py record-paths <agent_ref> <path>...`, and the reply should summarize the change
  - `workflow.reply-with-plan-and-status` — required at the start of every batch > 1; the tool auto-marks it `not-needed` on batch 1, so it is legitimately `[-]` there
- When an item is marked `- [!]`, the agent should add an indented subitem immediately below it explaining the problem.
- Agents may update their own checklist copy with `scripts/item_id_checklist_mark.py`. Use `--update <item-id>=<state>` (batch-friendly) or `--state <state>` (single item); do not pass the state as a bare positional argument.
  - Single item: `python3 scripts/item_id_checklist_mark.py <checklist_md> <item_id> --state checked`
  - Batch: `python3 scripts/item_id_checklist_mark.py <checklist_md> --update id1=checked --update id2=not-needed`
  - Valid states: `checked`, `unchecked`, `not-needed`, `problem`, `toggle`
- When the tracked checklist source file changes during an agent's active lifecycle, the agent should refresh its own agent-local checklist copy before continuing checklist-driven work. Use `scripts/item_id_checklist.py --refresh <existing_checklist_md>` so the refreshed copy keeps matching `item-id` state instead of starting over. <!-- item-id: checklist.refresh-when-source-changes -->
- To decide whether refresh is needed, run `scripts/check_checklist_refresh.py <existing_checklist_md>` against the agent-local checklist copy. If it reports `refresh-needed`, refresh that copy before continuing checklist-driven work. <!-- item-id: checklist.check-refresh-needed -->
- When the tracked checklist source changes and an agent needs to reload its own copy without losing progress, use `scripts/item_id_checklist.py --refresh <existing_checklist_md>` so the tool rewrites that agent-local checklist in place and preserves matching `item-id` states. For `AGENTS.md`, pass `--section bootstrap` or `--section workcycle` with the corresponding existing checklist path. <!-- item-id: checklist.refresh-preserve-state -->
- Only update checklist state in the agent's own checklist copy unless the source instructions themselves are being intentionally edited.

## Markdown reads
- Read the Markdown files needed for the current task, the explicit bootstrap flow, or an explicit user request; do not treat the mere existence of `.md` files as a requirement to read them all.
- When a narrower task can be completed with targeted reads, prefer those targeted reads over broad Markdown sweeps.

## Scripts
- Do not inline Python code inside `scripts/*.sh`.
- If a script job is better expressed in Python, implement it as a real `scripts/*.py` file and use the `.py` file itself as the entrypoint instead of adding a `.sh` wrapper.
- For stdin-driven files-changed summaries, prefer `scripts/render_files_changed_from_json.py` when note text would otherwise require fragile shell quoting; it reads a JSON spec with `rows[].path`, `rows[].added`, `rows[].removed`, and `rows[].note`, then emits the same Markdown table format as `scripts/render_files_changed_table.py`.
- Before calling any `scripts/*.py` tool with a subcommand for the first time in a conversation, always run `python3 scripts/<tool>.py <subcommand> --help` first; only then assemble the real call. Reading `AGENTS.md`, docs, or prior output does not count as confirmed — only a successful call of that exact subcommand in the current conversation confirms the argument syntax. <!-- item-id: scripts.check-help-before-call -->

## Feature policy
- For new features, default to no backward compatibility unless the user explicitly requests compatibility support.
