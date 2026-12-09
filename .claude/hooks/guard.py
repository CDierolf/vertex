"""Stops a shell command that breaks one of this repository's standing rules.

Claude Code runs this before every Bash command (see .claude/settings.json),
with the call as JSON on standard input. Exit status 2 refuses the command
and gives the reason on standard error; status 0 lets it through.

It reads the command as text, so it is a guard against mistakes and not a
security boundary: the rules of record are GOVERNANCE.md and the rulesets
of the repository.

    python3 -I .claude/hooks/guard.py --self-test
"""

import json
import os
import re
import subprocess
import sys

FORCE = (
    "Refused: a forced push. AGENTS.md: no force-pushing; add a commit instead."
)
MAIN_PUSH = (
    "Refused: a push to main. Work reaches main only through a reviewed pull "
    "request (GOVERNANCE.md)."
)
MAIN_COMMIT = (
    "Refused: a commit on main. Make a branch or a worktree first "
    "(orchestration/PLAYBOOK.md)."
)
MERGE = (
    "Refused: `gh pr merge` needs both --squash and --match-head-commit <the "
    "reviewed SHA>. A merge is of the exact revision the review approved "
    "(.claude/skills/vertex-merge/SKILL.md)."
)
RULESET = (
    "Refused: a change to the repository's rulesets or branch protection. "
    "That is the owner's alone."
)
UNCAPPED = (
    "Refused: this runs code the repository builds, without limits. Put "
    "`orchestration/capped` in front of it (or use orchestration/checks.sh). "
    "An uncapped run has exhausted this machine's memory before."
)

HEAVY = re.compile(r"\bcargo\s+(\+\S+\s+)?(test|bench|run|nextest|miri)\b")
BUILT = re.compile(r"(^|[\s/])target/(debug|release)/\S")
CAPPED = re.compile(r"orchestration/(capped|checks\.sh|mutate\.py)\b")
WRITE_METHOD = re.compile(
    r"(-X|--method)[ =]*(POST|PUT|PATCH|DELETE)\b|\s(-f|-F|--field|--raw-field|--input)\b",
    re.IGNORECASE,
)


def segments(command):
    """The simple commands of a command line, split where the shell would."""
    return [part.strip() for part in re.split(r"&&|\|\||[;|\n]", command) if part.strip()]


def directory_after(segment, directory):
    """Where the shell is after a `cd`, when that can be read off the text."""
    moved = re.match(r"cd\s+(\"[^\"$]+\"|'[^']+'|[^\s\"'$]+)\s*$", segment)
    if not moved:
        return directory
    target = moved.group(1).strip("\"'")
    return os.path.normpath(os.path.join(directory, os.path.expanduser(target)))


def branch_of(directory):
    """The branch checked out in a directory, or None when there is none."""
    try:
        found = subprocess.run(
            ["git", "-C", directory, "rev-parse", "--abbrev-ref", "HEAD"],
            capture_output=True, text=True, timeout=5, check=False,
        )
    except (OSError, subprocess.SubprocessError):
        return None
    return found.stdout.strip() or None if found.returncode == 0 else None


def git_words(segment):
    """The words after `git` and its own options, or None for another command."""
    word = r"(?:[^\s'\"]|'[^']*'|\"[^\"]*\")+"
    found = re.search(rf"(?:^|\s)git((?:\s+(?:-[cC]\s+{word}|--\S+))*)\s+(\S.*)$", " " + segment)
    if not found:
        return None
    return found.group(1), found.group(2)


def git_refusal(segment, directory, branch_at):
    parts = git_words(segment)
    if parts is None:
        return None
    options, rest = parts
    elsewhere = re.search(r"-C\s+(\S+)", options)
    if elsewhere:
        directory = os.path.normpath(os.path.join(directory, elsewhere.group(1)))
    if re.match(r"commit\b", rest) and branch_at(directory) == "main":
        return MAIN_COMMIT
    if not re.match(r"push\b", rest):
        return None
    rest = " " + rest
    if re.search(r"\s(--force\S*|-[a-zA-Z]*f[a-zA-Z]*|\+\S+)(?=\s|$)", rest):
        return FORCE
    if re.search(r"[\s:](refs/heads/)?main(?=\s|$)", rest):
        return MAIN_PUSH
    names_a_branch = len([word for word in rest.split()[1:] if not word.startswith("-")]) >= 2
    if not names_a_branch and branch_at(directory) == "main":
        return MAIN_PUSH
    return None


def refusal(command, directory=".", branch_at=branch_of):
    """Why a command is refused, or None when it may run."""
    capped = bool(CAPPED.search(command)) or (
        "ulimit -v" in command and re.search(r"\btimeout\b", command) is not None
    )
    for segment in segments(command):
        reason = git_refusal(segment, directory, branch_at)
        if reason:
            return reason
        directory = directory_after(segment, directory)
        if re.search(r"\bgh\s+pr\s+merge\b", segment) and not (
            "--squash" in segment and "--match-head-commit" in segment
        ):
            return MERGE
        if re.search(r"\bgh\s+api\b", segment) and re.search(r"rulesets|/protection", segment):
            if WRITE_METHOD.search(segment):
                return RULESET
        if not capped and (HEAVY.search(segment) or BUILT.search(segment)):
            return UNCAPPED
    return None


CASES = [
    # (command, branch of the directory, refused?)
    ("git push -u origin feat/VTX-018-lowering", "feat/VTX-018-lowering", False),
    ("git push -q", "feat/VTX-018-lowering", False),
    ("git -c user.name='Claude Opcode' push --follow-tags origin fix/x", "fix/x", False),
    ("git push origin feat/main-loop", "feat/main-loop", False),
    ("git push 2>&1 | grep -v main", "fix/x", False),
    ("git push --force origin feat/x", "feat/x", True),
    ("git push --force-with-lease", "feat/x", True),
    ("git push -uf origin feat/x", "feat/x", True),
    ("git push origin +feat/x", "feat/x", True),
    ("git push origin main", "feat/x", True),
    ("git push origin HEAD:main", "feat/x", True),
    ("git push origin feat/x:refs/heads/main", "feat/x", True),
    ("git push", "main", True),
    ("cd /somewhere && git push -q", "main", True),
    ("git commit -m 'fix: x'", "main", True),
    ("git -c user.name='Claude Opcode' commit -q -m 'docs: x'", "main", True),
    ("git commit -m 'fix: the main loop'", "fix/x", False),
    ("git log --oneline main", "main", False),
    ("gh pr merge 9 --squash --admin --match-head-commit abc123", "x", False),
    ("gh pr merge 9 --squash --admin", "x", True),
    ("gh pr merge 9 --merge --match-head-commit abc123", "x", True),
    ("gh pr view 9 --json state", "x", False),
    ("gh api repos/o/r/rulesets", "x", False),
    ("gh api -X DELETE repos/o/r/rulesets/7", "x", True),
    ("gh api repos/o/r/rulesets --input rules.json", "x", True),
    ("gh api --method PUT repos/o/r/branches/main/protection", "x", True),
    ("cargo test --workspace --locked", "x", True),
    ("cd compiler && cargo +nightly bench", "x", True),
    ("cargo run -p vertex-cli -- examples/factorial.vtx", "x", True),
    ("./target/release/vertex big.vtx", "x", True),
    ("orchestration/capped cargo test --workspace --locked", "x", False),
    ("orchestration/capped ./target/release/vertex big.vtx", "x", False),
    ("(ulimit -v 8000000; timeout 300 cargo test -j 4 -- --test-threads=4)", "x", False),
    ("orchestration/checks.sh", "x", False),
    ("python3 -I orchestration/mutate.py --list m.json --filter ir::lower", "x", False),
    ("cargo fmt --all --check && cargo clippy --workspace -- -D warnings", "x", False),
    ("cargo build --release", "x", False),
    ("grep -rn 'cargo test' docs/", "x", True),  # read as text: a false refusal, kept on purpose
    ("ls target/debug/", "x", False),
]


def self_test():
    failures = [
        (command, branch, expected)
        for command, branch, expected in CASES
        if (refusal(command, ".", lambda _directory, branch=branch: branch) is not None) != expected
    ]
    for command, branch, expected in failures:
        print(f"wrong on {command!r} (branch {branch}): expected refused={expected}")
    print(f"guard: {len(CASES) - len(failures)} of {len(CASES)} cases right")
    return 1 if failures else 0


def main():
    if "--self-test" in sys.argv[1:]:
        return self_test()
    try:
        call = json.load(sys.stdin)
    except ValueError:
        return 0
    if call.get("tool_name") != "Bash":
        return 0
    command = (call.get("tool_input") or {}).get("command") or ""
    reason = refusal(command, call.get("cwd") or ".")
    if reason is None:
        return 0
    print(reason, file=sys.stderr)
    return 2


if __name__ == "__main__":
    sys.exit(main())
