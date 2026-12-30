# Starting Mycel in a fresh environment

Start from [AGENTS.md](../AGENTS.md) and the [GitHub identity policy](../AGENTS-LOCAL.md). A solo task needs Git, Python 3.10+ and a checkout. The commands below use `python3`. On Windows, `py -3` also works when it selects a compatible interpreter. Keep your Git author, the verified GitHub account and the session UID separate.

## Reconstruct the work

1. Open the requested repository and compare its current `main` with your checkout. Preserve unrelated edits. Run `python3 scripts/agent_bootstrap.py --model-id MODEL --task coding --scope "work item" --json`. Use `doc` for documentation alone or `delivery` for CI and workflow changes. Keep the returned `solo_...` UID for this work item.
2. Review `repo_status`, `head`, `main`, recent commits and branches. A missing remote observation or a stale checkout needs investigation before publication. The task can inspect local files and run tests offline.
3. For an unassigned “continue development” request, look at open issues, PRs including drafts, and the most recent landed changes. Check [progress](PROGRESS.md), the [roadmap](project/ROADMAP.md) and [implementation checklist](development/IMPLEMENTATION-CHECKLIST.en.md) to identify a narrow next step. Check current ownership. Prefer the user's explicit scope when given. Never assume that an empty local mailbox means a task is available.
4. Run checks for the files you will change. A tool listed under `tools` is on PATH. Verify it actually runs before relying on it. See [dev setup](DEV-SETUP.md) for Rust and CI parity. For code or delivery, examine the last completed CI for the relevant SHA. Record failures and unavailable results separately.
5. Stage only the intended paths using the [safe commit command](../AGENTS.md#git-identity-user-vs-agent) with `--agent-id UID --model-id MODEL`. Keep the printed UID even when there is no session database. Record what you verified and use the publication path below. For solo work with changes, check `python3 scripts/check-plan-refresh.py` at closeout.

Solo startup reads the checkout without creating a registry, heartbeat, mailbox or checklist. It makes no assumption about future storage. Use `--offline` to skip network probes. A shared POSIX checkout uses `--coordinated` and the [registry workflow](AGENT-REGISTRY.md). Resolve active peers before writing. Separate workspaces coordinate through published Git refs, issues and PRs. Recovery of the same local UID is only for the original session.

## Choose a publication path

The startup suggestion is advisory. Verify identity and the current remote head again at publication. Permission to inspect a repo does not grant permission to write. Keep the same actor on every path. Never silently select a personal account.

| Available capability | Action |
| --- | --- |
| Git HTTPS and verified GitHub CLI | Use `python3 scripts/agent_push.py TIP --agent-id UID`. The helper pins Git to the verified credential and ignores ambient GitHub user tokens. |
| Git HTTPS with an explicit agent token and no CLI | The helper checks the token against the GitHub user endpoint. Supply secrets only through the environment's secret manager. |
| SSH to GitHub | The helper checks the account greeting using noninteractive SSH and strict host key checking. A successful account check alone cannot prove write access. |
| Host GitHub connector | Use the two read-only checks below. The host performs authenticated operations. |
| No usable publishing route | Export a portable patch, preserve it outside the workspace, and report publication as pending. |

For Git, review `git log --oneline origin/main..TIP` and run the helper with `--dry-run` first. Each extra intended commit requires an explicit `--include SHA` and the same single `Agent-Id` trailer. After publishing, verify the remote head. Do not force a branch update. If main advances, fetch and rebase your own commits, repeat verification and regenerate any plan.

## Connector workflow

A shell cannot discover the host's connected accounts. The host must call its authenticated user lookup for the selected connection and fetch `MycelLayer/Mycel`'s current `main`. Pass the observations via stdin using `--github-context -` at startup or coordinated `begin`. A private JSON path is also accepted. Use the same schema for `--connector`. This example is illustrative. Replace all observations with fresh values.

```json
{
  "repository": "MycelLayer/Mycel",
  "login": "Mycel-agent",
  "head": "0123456789abcdef0123456789abcdef01234567",
  "issues": [12, 13],
  "external_only": [13, 7],
  "pull_requests": [15],
  "runs": [
    {
      "workflowName": "CI",
      "status": "completed",
      "headSha": "0123456789abcdef0123456789abcdef01234567",
      "conclusion": "success"
    }
  ]
}
```

When fetching runs for a commit on `main`, explicitly set `event=push`. A connector may default to `pull_request` and return an empty list even for a failed push. Match the `CI` workflow to the queried SHA and inspect failed jobs before reporting the result.

Supply up to 20 recent issue and PR numbers, plus completed CI runs newest first. Omit optional fields when a lookup is unavailable. Use `[]` for a successful lookup that found nothing. A missing CI result is never a passing check. Never include credentials or session data. The report conveys observations only. Neither local connector command writes a GitHub ref.

### Issue selection

For a connector report, fetch **all** open issues labeled `external-only` separately from the recent `issues` sample. Search `repo:MycelLayer/Mycel is:issue is:open label:external-only` and include every page in `external_only`. Omit the field if the search is incomplete. The verified CLI path reads all open issue pages and excludes pull requests.

Use `internal_issues` for internal selection. The example yields `[12]` and an `external_only_count` of 2, including the older reservation #7. The unfiltered `issues` field is for context. Check ownership and scope before starting. If the reservations are unknown, the candidate list and count are null. Check GitHub before choosing a task.

For `sync issue`, refresh the report and check `issue_notice`. Fewer than three open reservations triggers a reminder. An unknown count calls for verification. Coordinated startup and later `begin` calls also capture the list for filtering numbered handoff steps. Refresh it before acting on an older suggestion.

### Publish through the connector

1. Run `python3 scripts/agent_push.py TIP --agent-id UID --connector REPORT`. Check that `expected_sha` is still the live base. The plan accepts one direct child of that base. Inspect the message and the complete list of changed entries.
2. For each entry with a blob SHA, read its exact bytes with `git cat-file blob SHA` and upload via the verified connector. Compare the returned SHA. Preserve path and mode. Pass deletions as null SHA entries. Build on `base_tree` and require the resulting tree SHA to equal `tree`.
3. Create one commit with the exact planned message, tree and parent. Check the actual GitHub author and committer are `Mycel-agent`. Fetch the unreferenced candidate by SHA. Run the same plan command with `--verify-commit CANDIDATE_SHA`. This checks parent, tree, message, ownership, block state and outgoing range. A new commit SHA is expected when GitHub supplies new author or timestamp metadata.
4. Only after verification, update `main` through that same connection with `expected_sha` and `force=false`. Stop and recheck if the head changed. Read back the published SHA and compare the trees. When the local and published commits differ only in metadata, align the clean local branch with a compare-and-swap against its old tip. Keep unrelated changes intact.
5. Report the actual GitHub commit link. A prepared plan, a candidate commit and a verified patch all remain unpublished until the branch update succeeds.

## Offline handoff and return

```sh
python3 scripts/agent_push.py TIP --agent-id UID --patch ../mycel-work.patch --base BASE_SHA
```

Use a known base from the reviewed checkout. Omitting `--base` uses the local remote-tracking ref. The helper writes a new file only, enforces the same range and block checks and returns `published: false` with base and tree IDs. Attach the patch to the user's private handoff and keep the receipt. A file left solely in scratch can disappear.

In a clean clone at the recorded base, run `git apply --check PATCH` and `git apply --index PATCH` for a single change, then compare `git write-tree` with the receipt. For a series, use `git am` on an isolated branch and compare its final tree. Review and retest before publishing. A replacement session uses its own UID and fresh commits. Never borrow an old session's identity to satisfy an ownership check.

For unfinished work, use an authorized branch or draft PR and record the issue, base and tip, files, checks, blocker and next step. When external posting is outside the task, include this information in the private handoff. Keep credentials and local state out of commits. A local mailbox is only a convenience for peers sharing that checkout.

## Cold-start test

Run `python3 -m unittest scripts.tests.test_agent_portable`. The suite starts from fresh clones, tests missing tools and identity mismatches, reconstructs a binary patch, checks connector candidates, and rejects unrelated commits and blocked sessions. All fixtures are local.
