# Agent checklist

[AGENTS.md](../../AGENTS.md) defines the tracked workflow. [agent.md](agent.md) is the single task checklist. Multiple agents can use it concurrently. Each chat owns its own UID and selects checks with `--task`.

| Task | Checks |
| --- | --- |
| `coding` (default) | Check completed CI, verify the change locally and update affected docs. |
| `delivery` | Check completed CI, classify the failure and reproduce the relevant step. |
| `doc` | Verify wording against landed work and check planning cadence. Skip CI for docs alone. |

Bootstrap and `begin` generate private copies under `.agent-local/agents/<agent_uid>/checklists/`. Update those copies with `scripts/item_id_checklist_mark.py`. Keep tracked sources free of progress marks.

- `AGENTS-bootstrap-checklist.md` and `ROLE-agent-bootstrap-checklist.md` apply to batch 1.
- `AGENTS-workcycle-checklist-<n>.md` and `ROLE-agent-workcycle-checklist-<n>.md` belong to the current batch.
- Mark conditional items `not-needed` only when they do not apply. Revisit bootstrap defaults if batch 1 includes implementation.

An existing agent may finish its open batch using its original checklist files. Its next `begin` selects the common checklist. The old role filenames are pointers for existing links.
