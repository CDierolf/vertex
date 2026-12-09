"""Checks the agent harness under .claude/ the way check_board.py checks the
board: every agent and skill is well formed, every file they name exists,
and the command guard still gives the right answer on its own cases.

    python3 -I orchestration/check_harness.py
"""

import json
import os
import pathlib
import re
import subprocess
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
MODELS = {"fable", "opus", "sonnet", "haiku", "inherit"}
NAMED_PATH = re.compile(r"`((?:\.claude|orchestration|docs|compiler|tools|tests|examples)/[\w./-]*\w)`")


def front_matter(path):
    """The fields between the two `---` lines at the top of a file."""
    lines = path.read_text(encoding="utf-8").split("\n")
    if lines[0] != "---" or "---" not in lines[1:]:
        raise ValueError(f"{path.relative_to(ROOT)}: no front matter")
    fields = {}
    for line in lines[1:lines.index("---", 1)]:
        key, colon, value = line.partition(":")
        if not colon or not re.fullmatch(r"[A-Za-z_-]+", key):
            raise ValueError(f"{path.relative_to(ROOT)}: not `key: value`: {line!r}")
        fields[key] = value.strip()
    return fields


def check_named_paths(path, problems):
    for named in NAMED_PATH.findall(path.read_text(encoding="utf-8")):
        if not (ROOT / named).exists():
            problems.append(f"{path.relative_to(ROOT)}: names `{named}`, which does not exist")


def check_agents(problems):
    agents = sorted((ROOT / ".claude/agents").glob("*.md"))
    for path in agents:
        fields = front_matter(path)
        if fields.get("name") != path.stem:
            problems.append(f"{path.relative_to(ROOT)}: name must be {path.stem}")
        if len(fields.get("description", "")) < 40:
            problems.append(f"{path.relative_to(ROOT)}: description says too little to choose by")
        if fields.get("model") not in MODELS:
            problems.append(f"{path.relative_to(ROOT)}: model must be one of {sorted(MODELS)}")
        if not fields.get("tools"):
            problems.append(f"{path.relative_to(ROOT)}: tools must be listed, not inherited")
        check_named_paths(path, problems)
    return len(agents)


def check_skills(problems):
    skills = sorted((ROOT / ".claude/skills").glob("*/SKILL.md"))
    for path in skills:
        fields = front_matter(path)
        if fields.get("name") != path.parent.name:
            problems.append(f"{path.relative_to(ROOT)}: name must be {path.parent.name}")
        if len(fields.get("description", "")) < 40:
            problems.append(f"{path.relative_to(ROOT)}: description says too little to choose by")
        check_named_paths(path, problems)
    for directory in (ROOT / ".claude/skills").iterdir():
        if directory.is_dir() and not (directory / "SKILL.md").exists():
            problems.append(f"{directory.relative_to(ROOT)}: no SKILL.md")
    return len(skills)


def check_settings(problems):
    settings = json.loads((ROOT / ".claude/settings.json").read_text(encoding="utf-8"))
    for entries in settings.get("hooks", {}).values():
        for entry in entries:
            for hook in entry["hooks"]:
                for script in re.findall(r"\$\{CLAUDE_PROJECT_DIR\}/([\w./-]+)", hook["command"]):
                    if not (ROOT / script).exists():
                        problems.append(f".claude/settings.json: hook runs {script}, which does not exist")
    for script in ("orchestration/capped", "orchestration/checks.sh", "orchestration/watch.sh"):
        if not os.access(ROOT / script, os.X_OK):
            problems.append(f"{script}: not executable")


def hook_status(command, agent=False):
    """The exit status of the guard for one Bash call, given to it as
    Claude Code gives it: JSON on standard input."""
    call = {"tool_name": "Bash", "tool_input": {"command": command}, "cwd": str(ROOT)}
    if agent:
        call["agent_id"] = "check"
    guard = subprocess.run(
        [sys.executable, "-I", str(ROOT / ".claude/hooks/guard.py")],
        input=json.dumps(call), capture_output=True, text=True, check=False,
    )
    return guard.returncode


def check_guard(problems):
    guard = subprocess.run(
        [sys.executable, "-I", str(ROOT / ".claude/hooks/guard.py"), "--self-test"],
        capture_output=True, text=True, check=False,
    )
    if guard.returncode != 0:
        problems.append("the command guard fails its own cases:\n" + guard.stdout)
    through_the_hook = [
        ("git status", False, 0),
        ("git push --force origin feat/x", False, 2),
        ("cargo test --workspace", False, 2),
        ("gh pr merge 1 --squash --match-head-commit abc", True, 2),
    ]
    for command, agent, expected in through_the_hook:
        if hook_status(command, agent) != expected:
            problems.append(f"the guard, run as a hook, does not exit {expected} for: {command}")
    settings = json.loads((ROOT / ".claude/settings.json").read_text(encoding="utf-8"))
    wired = any(
        "Bash" in entry.get("matcher", "").split("|") and any("guard.py" in hook["command"] for hook in entry["hooks"])
        for entry in settings.get("hooks", {}).get("PreToolUse", [])
    )
    if not wired:
        problems.append(".claude/settings.json: no PreToolUse hook runs guard.py for Bash")


def main():
    problems = []
    agents = check_agents(problems)
    skills = check_skills(problems)
    check_settings(problems)
    check_guard(problems)
    for path in (ROOT / ".claude/README.md", ROOT / "CLAUDE.md"):
        check_named_paths(path, problems)
    for problem in problems:
        print(problem)
    if problems:
        return 1
    print(f"Validated {agents} agents, {skills} skills, the settings and the command guard.")
    return 0


if __name__ == "__main__":
    sys.exit(main())
