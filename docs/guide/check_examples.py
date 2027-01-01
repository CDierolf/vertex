#!/usr/bin/env python3
"""Run the examples of a guide and compare them with what the guide shows.

    orchestration/capped python3 -I docs/guide/check_examples.py VERTEX GUIDE

VERTEX is the `vertex` command and GUIDE a Markdown file. In it, each block
tagged `vertex` is a program, and the block tagged `console` after it is a
session with that program: lines that begin with `$ ` are commands, the
others what they print. The first `.vtx` name in the session is the
program's file name. Each session runs in an empty directory of its own.

Exits with 0 when every session prints exactly what the guide shows, with 1
when one does not, and with 2 when the guide cannot be read this way.
"""
import difflib
import os
import re
import shlex
import signal
import subprocess
import sys
import tempfile
from pathlib import Path

BLOCK = re.compile(r"^```(vertex|console)\n(.*?)^```$", re.MULTILINE | re.DOTALL)
SOURCE_NAME = re.compile(r"[\w-]+\.vtx")
SECONDS = 20


def examples(text):
    """The pairs of a program and its session, in order."""
    blocks = BLOCK.findall(text)
    tags = [tag for tag, _ in blocks]
    if not blocks or tags != ["vertex", "console"] * (len(blocks) // 2):
        raise ValueError("each `vertex` block needs one `console` block after it")
    return [(blocks[i][1], blocks[i + 1][1]) for i in range(0, len(blocks), 2)]


def script(session):
    """A shell script that prints the session: each command, then its output."""
    lines = ["status=0"]
    for line in session.splitlines():
        if line.startswith("$ "):
            lines.append(f"printf '%s\\n' {shlex.quote(line)}")
            # `(exit N)` gives the command the `$?` of the one before it.
            lines.append(f"(exit $status); eval {shlex.quote(line[2:])}; status=$?")
    return "\n".join(lines)


def run(command, program, session):
    """What the session prints when it is run."""
    name = SOURCE_NAME.search(session)
    if name is None:
        raise ValueError(f"no .vtx file in the session:\n{session}")
    with tempfile.TemporaryDirectory() as directory:
        Path(directory, name.group()).write_text(program, encoding="utf-8")
        environment = {**os.environ, "PATH": f"{command.parent}:{os.environ['PATH']}"}
        # A session of its own, so that a program that does not end is
        # stopped with the shell that started it.
        shell = subprocess.Popen(
            ["sh", "-c", script(session)], cwd=directory, env=environment, text=True,
            stdout=subprocess.PIPE, stderr=subprocess.STDOUT, start_new_session=True)
        try:
            printed, _ = shell.communicate(timeout=SECONDS)
        except subprocess.TimeoutExpired:
            os.killpg(shell.pid, signal.SIGKILL)
            printed, _ = shell.communicate()
            printed += f"(stopped after {SECONDS} seconds)\n"
    return name.group(), printed


def main():
    if len(sys.argv) != 3:
        print("usage: check_examples.py VERTEX GUIDE", file=sys.stderr)
        return 2
    command, guide = Path(sys.argv[1]).resolve(), Path(sys.argv[2])
    if command.name != "vertex" or not command.is_file():
        print(f"{command}: not a file named `vertex`", file=sys.stderr)
        return 2
    failed = 0
    try:
        pairs = examples(guide.read_text(encoding="utf-8"))
        for program, session in pairs:
            name, printed = run(command, program, session)
            same = printed == session
            failed += not same
            print(f"{'pass' if same else 'FAIL'}  {name}")
            if not same:
                sys.stdout.writelines(difflib.unified_diff(
                    session.splitlines(True), printed.splitlines(True), "guide", "run"))
    except (OSError, ValueError) as error:
        print(f"{guide}: {error}", file=sys.stderr)
        return 2
    print(f"{len(pairs) - failed} of {len(pairs)} examples print what {guide.name} shows")
    return 1 if failed else 0


if __name__ == "__main__":
    sys.exit(main())
