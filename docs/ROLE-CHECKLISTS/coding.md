# Coding Role Checklist

Status: canonical source for `coding` role work

Use this tracked file as the source for a per-agent checklist copy. Do not mark
progress in this file directly. For the standard per-agent copy path pattern,
see [`README.md`](./README.md).

## New chat bootstrap

- Confirm the registry state and active peers before taking implementation scope. <!-- item-id: coding.startup.registry-state -->
- Check the latest completed CI result for the previous push before starting the next coding slice. <!-- item-id: coding.startup.check-latest-ci -->
- Review any open same-role handoff for overlap with the requested work. <!-- item-id: coding.startup.review-same-role-handoff -->

## Work Cycle Workflow

- When touching a large module or repeated-helper-heavy area, consult the current code-quality hotspot scan (`python3 scripts/check_code_quality_hotspots.py --github-warning`) so the coding slice stays aligned with the repo's warning-only CI surface. <!-- item-id: coding.cycle.consult-hotspot-scan -->
- Hand planning-relevant implementation state to `doc` through the registry mailbox instead of running planning-refresh work directly. <!-- item-id: coding.cycle.handoff-planning-state -->

## Verification

## Commit And Push

## Handoff And Finish
