#!/usr/bin/env python3
"""Validate the local orchestration task graph; no external services required."""
import json
from pathlib import Path

def main():
    board = json.loads((Path(__file__).parent / "tasks/board.json").read_text())
    tasks = board["tasks"]
    by_id = {t["id"]: t for t in tasks}
    if len(by_id) != len(tasks):
        raise ValueError("Duplicate task IDs")
    seen, active = set(), set()
    def visit(key):
        if key in active:
            raise ValueError(f"Cycle at {key}")
        if key in seen:
            return
        if key not in by_id:
            raise ValueError(f"Unknown dependency {key}")
        active.add(key)
        for dep in by_id[key]["depends_on"]:
            visit(dep)
        active.remove(key)
        seen.add(key)
    statuses = {"backlog", "spec_required", "ready", "in_progress",
                "independent_review", "validation", "awaiting_approval",
                "done", "blocked"}
    for task in tasks:
        visit(task["id"])
        if task["status"] not in statuses:
            raise ValueError(f"Invalid status: {task['id']}")
        if task["status"] in {"ready", "in_progress", "independent_review", "validation", "awaiting_approval", "done"}:
            if any(by_id[d]["status"] != "done" for d in task["depends_on"]):
                raise ValueError(f"Unmet dependency: {task['id']}")
        if task["proposed_primary"] == task["proposed_reviewer"]:
            raise ValueError(f"Same primary and reviewer: {task['id']}")
    print(f"Validated {len(tasks)} tasks; dependency graph is acyclic.")
    print("Tasks with completed prerequisites (approval may still be required):")
    for task in tasks:
        if task["status"] in {"backlog", "spec_required", "ready"} and all(by_id[d]["status"] == "done" for d in task["depends_on"]):
            print(f"  {task['id']} [{task['status']}] {task['title']}")
if __name__ == "__main__":
    main()
