# Dev Setup Status

> Example only. Generate your workspace record in `.agent-local/dev-setup-status.md` with
> `python3 scripts/update-dev-setup-status.py --actor agent-1`. Replace the actor label with your own.

- Status: ready
- Checked at: 2026-12-30 09:00:00 UTC+8
- Checked by: agent-1
- Workspace: <workspace-root>
- Evidence source:
  - `scripts/check-dev-env.py --json` (passed)
  - `scripts/check-dev-env.py --full --json` (passed)
- Notes:
  - This file is generated from the repo-local dev environment checks.
  - Reuse only checks that still apply to this workspace and task.

## Tool Checks

| Item | Status | Detail |
|---|---|---|
| `cargo` | found | `cargo <version>` |
| `rustup` | found | `rustup <version>` |
| `rustc` | found | `rustc <version>` |
| `gh` | found | `gh <version>` |
| `rg` | found | `rg <version>` |
| `cargo-nextest` | found | `cargo-nextest <version>` |
| `ast-grep` | found | `ast-grep <version>` |

## Rust Components

| Item | Status | Detail |
|---|---|---|
| `rustfmt` | found | `1.94.0` |
| `clippy` | found | `1.94.0` |

## Repo Validation

- Full validation run: yes
- Full validation status: passed

| Check | Status | Command |
|---|---|---|
| fmt | passed | `cargo fmt --all --check` |
| clippy | passed | `cargo clippy --workspace --all-targets -- -D warnings` |
| check | passed | `cargo check` |
| workspace-tests | passed | `cargo nextest run --workspace` |
| doctests | passed | `cargo test --workspace --doc` |
| sim-smoke | passed | `./sim/negative-validation/smoke.sh --summary-only` |
| ast-grep-quality | passed | `ast-grep scan --config sgconfig.yml --report-style short --format github` |
