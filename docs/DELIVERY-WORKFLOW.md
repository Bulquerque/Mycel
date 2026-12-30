# Delivery Workflow

Use `--task delivery` to investigate CI, workflow tooling or release readiness. The same agent can continue into an implementation fix or a documentation update within the agreed scope.

Read this together with:

- [`AGENTS.md`](../AGENTS.md)
- [`AGENT-REGISTRY.md`](./AGENT-REGISTRY.md)
- [`AGENT-HANDOFF.md`](./AGENT-HANDOFF.md)
- [`ROLE-CHECKLISTS/agent.md`](./ROLE-CHECKLISTS/agent.md)

## Purpose

Use the last completed CI run, its failed steps and local reproduction to decide what needs to change. For a new batch, choose `coding` for product fixes, `doc` for wording alone or `delivery` for workflow changes.

## Default Loop

Use this delivery loop unless the user gives a narrower instruction:

1. check the current branch, issues and draft PRs for ownership. In a shared checkout also confirm active peers in `.agent-local/agents.json`
2. check the latest completed CI result for the previous push
3. choose one narrow scope such as one failing workflow, one flaky test family,
   or one merge-readiness blocker
4. classify the problem
5. fix an in-scope problem directly or identify the next owner if coordination is needed
6. verify the change with the relevant local commands
7. record a continuation only if work remains, and a planning note if another agent needs to follow up

## Action versions

External Actions use full commit SHAs. The comment beside each SHA records
the upstream tag or branch. Verify updates against the upstream repository,
including each action subdirectory. Review the matching Dependabot changes
together when several workflows use the same action.

## Default CI Triage Commands

Use the commands below when GitHub CLI is available. A host with GitHub access can supply the equivalent [connector observations](AGENT-ENVIRONMENT.md#connector-workflow). If the CI lookup fails, report the missing evidence and reproduce the relevant checks locally.

### 1. Check the latest completed workflow run

Start with the latest completed run on `main`:

```bash
gh run list --branch main --limit 5 --json databaseId,status,conclusion,workflowName,displayTitle,headSha,updatedAt
```

Use this to answer:

- which workflow failed
- whether the run is completed rather than still in progress
- which commit and title the failure belongs to

For this repo, the most common workflow names are:

- `CI`
- `Pages`

### 2. Inspect one failing run in detail

After choosing one failing run id, inspect the run summary:

```bash
gh run view <run-id>
```

Then inspect the failing logs:

```bash
gh run view <run-id> --log-failed
```

Use this step to classify the failure before touching code.

### 3. Map the failure to the checked-in workflow

If the failing workflow is `CI`, read:

```bash
sed -n '1,220p' .github/workflows/ci.yml
```

If the failing workflow is `Pages`, read:

```bash
sed -n '1,220p' .github/workflows/pages.yml .github/workflows/pages-lint.yml
```

This tells `delivery` whether the failure came from:

- formatting, compile, workspace tests, or simulator smoke inside `CI`
- Pages artifact or deployment flow inside `Pages`

### 4. Reproduce only the relevant step locally

For the `CI` workflow, the default local repro ladder is:

```bash
cargo fmt --all --check
cargo check
cargo nextest run --workspace
cargo test --workspace --doc
./sim/negative-validation/smoke.py --summary-only
```

The Pages pull request check and the deployment build share
[`pages-lint.yml`](../.github/workflows/pages-lint.yml). Only a successful
deployment build uploads the validated site. Only the deploy job receives
Pages write and OIDC permissions.

To reproduce the build locally, run the following commands. The generator
updates the tracked `pages/docs.html`.

```bash
npm ci --engine-strict --ignore-scripts
python3 scripts/generate_docs_index.py
npm run lint:docs
```

Then, if the question is deployment visibility rather than static-page content,
check the live Pages surface:

```bash
curl -I -L https://mycellayer.github.io/Mycel/
```

Use only the narrowest command set needed to confirm the failing step.

### 5. Check release-facing public surfaces when relevant

If the work touches outward-facing surfaces such as `README` or `pages/`, use:

```bash
gh run list -R MycelLayer/Mycel --limit 5
gh api repos/MycelLayer/Mycel/community/profile
curl -I -L https://mycellayer.github.io/Mycel/
curl -I https://mycellayer.github.io/Mycel/social-preview.png
```

Use [`docs/OUTWARD-RELEASE-CHECKLIST.md`](./OUTWARD-RELEASE-CHECKLIST.md) as
the narrow companion checklist for this case.

## Command Interpretation

Use the first matching rule:

1. `gh run list` shows the latest completed run is green
   outcome: do not invent a CI problem; move to merge-readiness or blocker
   triage instead
2. `gh run view --log-failed` points to `cargo fmt`, `cargo check`, `cargo nextest`,
   `cargo test --doc`,
   or simulator smoke
   outcome: likely `coding`, unless the root cause is obviously CI-only wiring
3. `gh run view --log-failed` points to workflow config, runner setup, caching,
   artifact upload, or deployment wiring
   outcome: likely `delivery`
4. public-surface checks fail but the underlying content is already correct
   outcome: likely `delivery`
5. public-surface checks imply wording/status drift rather than tooling failure
   outcome: update affected wording and flag any remaining planning work

## Classification Rules

Distinguish product regressions, intermittent failures, workflow wiring and documentation drift. Record the failing command, observed output and reproduction result. A passing rerun alone leaves the original cause unresolved.

## Delivery-Owned Work

`delivery` should usually fix the problem directly when the work is mainly:

- GitHub Actions or workflow file updates
- CI script wiring
- cache key or setup corrections
- retry or timeout tuning with clear evidence
- release or merge gate process updates
- flaky-test isolation work that does not require a real product behavior change

Keep the scope narrow. One delivery slice should usually address one of:

- one failing workflow
- one flaky test family
- one process bottleneck
- one release-readiness blocker

## Handoff Rules

Finish in-scope changes under the current UID. When handing off, include the failed step, evidence and smallest useful next check. Use [AGENT-HANDOFF.md](AGENT-HANDOFF.md) for continuation and planning notes.

## Verification Expectations

Prefer evidence that matches the scope:

- latest completed CI metadata when triaging
- failing-step logs when classifying
- targeted local repro commands when confirming a workflow or script fix
- focused automated tests when a delivery-owned code path changed

When possible, record the exact `gh` or `curl` commands used in the mailbox
handoff so the next agent can reproduce the same evidence quickly.

Do not inflate the scope just to run a full repo validation pass unless the
change really needs it.

## End-Of-Cycle Output

Report the relevant run, local result, changed files and any remaining uncertainty. Wait until the next applicable task to check the completed CI result for a new push.
