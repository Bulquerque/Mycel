# Agent task checklist

Follow [AGENTS.md](../../AGENTS.md) for shared rules. Each UID uses this checklist across tasks.

## New chat bootstrap

- Confirm the active agents and check for overlapping work. <!-- item-id: agent.startup.registry-state -->
- For code or delivery work, check the latest completed CI result and flag failures. <!-- item-id: agent.startup.check-latest-ci -->
- Review any relevant open continuation from an inactive agent. <!-- item-id: agent.startup.review-same-role-handoff -->

## Work Cycle Workflow

- Consult the code-quality hotspot scan before changing a large or repetitive module. <!-- item-id: agent.cycle.consult-hotspot-scan -->
- Update affected documentation and verify planning claims against landed changes and relevant handoffs. <!-- item-id: agent.cycle.documentation -->
