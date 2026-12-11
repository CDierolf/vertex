"""Says, at the start of a session, where the project stands.

Claude Code adds what this prints to the session's context (see
.claude/settings.json). It reads the task board and looks for worktrees
with uncommitted changes, and it never fails: a session must start
whatever state the repository is in.
"""

import json
import os
import subprocess
import sys

OPEN_STATES = ("in_progress", "independent_review", "validation", "awaiting_approval")


def git(*arguments, directory="."):
    try:
        found = subprocess.run(
            ["git", "-C", directory, *arguments],
            capture_output=True, text=True, timeout=10, check=False,
        )
    except (OSError, subprocess.SubprocessError):
        return ""
    return found.stdout if found.returncode == 0 else ""


def board_lines(root):
    with open(os.path.join(root, "orchestration/tasks/board.json"), encoding="utf-8") as file:
        tasks = json.load(file)["tasks"]
    done = {task["id"] for task in tasks if task["status"] == "done"}
    lines = [f"Board: {len(done)} of {len(tasks)} tasks done."]
    for task in tasks:
        if task["status"] in OPEN_STATES:
            lines.append(f"  {task['id']} {task['status']}: {task['title']} ({task['branch']})")
    ready = [
        task for task in tasks
        if task["status"] in ("backlog", "ready") and set(task["depends_on"]) <= done
    ]
    for task in ready:
        lines.append(f"  {task['id']} can start: {task['title']}")
    return lines


def dirty_worktrees(root):
    lines = []
    for line in git("worktree", "list", "--porcelain", directory=root).splitlines():
        if not line.startswith("worktree "):
            continue
        path = line[len("worktree "):]
        changed = [entry for entry in git("status", "--porcelain", directory=path).splitlines() if entry]
        if changed:
            lines.append(f"  {path}: {len(changed)} uncommitted change(s)")
    if lines:
        lines.insert(0, (
            "Uncommitted changes. An interrupted run may have left a deliberate "
            "defect applied: read `git diff` there before building or testing."
        ))
    return lines


def main():
    root = os.environ.get("CLAUDE_PROJECT_DIR") or git("rev-parse", "--show-toplevel").strip() or "."
    lines = ["Vertex. Charter: AGENTS.md. Who does what: .claude/README.md. Start work with /vertex-next."]
    for part in (board_lines, dirty_worktrees):
        try:
            lines.extend(part(root))
        except Exception as error:  # a session must start whatever is wrong here
            lines.append(f"  ({part.__name__} could not be read: {error})")
    lines.append(
        "Standing rules: run built code only through orchestration/capped; never "
        "force-push or push to main; nothing merges except through /vertex-merge, on the other "
        "vendor's or the owner's approval of that SHA and, for Claude's changes, a reviewer agent's verdict on it."
    )
    print("\n".join(lines))
    return 0


if __name__ == "__main__":
    sys.exit(main())
