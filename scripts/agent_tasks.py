"""Task selection and compatibility with existing Mycel agent records."""

from __future__ import annotations

from typing import Any


AGENT_ROLE = "agent"
TASKS = ("coding", "doc", "delivery")
# Old registry entries may still be in an open work cycle.
READABLE_ROLES = {AGENT_ROLE, *TASKS}
CONTINUATION_HEADINGS = {
    AGENT_ROLE: "Work Continuation Handoff",
    "coding": "Work Continuation Handoff",
    "delivery": "Delivery Continuation Note",
    "doc": "Doc Continuation Note",
}


def task_for(entry: dict[str, Any]) -> str:
    task = entry.get("task") or entry.get("role")
    return task if task in TASKS else "coding"


def accepts_continuation(role: str, heading: str | None) -> bool:
    if role == AGENT_ROLE:
        return heading in CONTINUATION_HEADINGS.values()
    return heading is not None and heading == CONTINUATION_HEADINGS.get(role)
