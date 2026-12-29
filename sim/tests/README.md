# Simulator Tests

This directory describes test categories for the simulator harness.

Recommended first categories:

- positive sync
- negative validation
- recovery
- deterministic comparison

Each test case should define:

- topology
- fixture set
- execution mode
- the expected run result (`pass`, `partial` or `fail`)

The runner takes the first nonempty `expected_outcomes` list from the case, topology or fixture, in that order. Each outcome is required. It evaluates each entry in `assertions` separately by `assertion_id`, including assertions whose IDs also appear in the outcome list. Severity defaults to `error`. Use `warning` or `info` for nonblocking diagnostics. Explicit `expected` strings currently have no evaluator.

To add a new check, implement its evidence collection and evaluation in [the simulator](../../crates/mycel-sim/src/run/checks.rs). Test both a matching run and a copy without the necessary evidence. Declaring the ID alone will produce an unsupported check. See [report semantics](../reports/README.md#reading-a-run).

## Schema

- `test-case.schema.json` is the formal contract for JSON test definitions in this directory.
- `three-peer-consistency.example.json` is the first example bound to that schema.
- The schema keeps test intent explicit without forcing a specific test runner.
