#!/usr/bin/env python3
"""Run the examples of a guide and compare them with what the guide shows.

    orchestration/capped python3 -I docs/guide/check_examples.py VERTEX GUIDE COUNT

VERTEX is the compiler's command, GUIDE a Markdown file and COUNT the number
of its examples, so that none can drop out unnoticed. In the file, each block
tagged `vertex` is a program, and the block tagged `console` after it is a
session with that program: lines that begin with `$ ` are commands, the
others what they print. Each session runs in an empty directory of its own.

A page is not trusted. No shell runs, and a command has one of four forms:

    vertex check NAME.vtx
    vertex build NAME.vtx -o NAME
    ./NAME
    echo $?

NAME holds letters, digits, `_` and `-`, so it stays in that directory, and
`vertex` is always the file VERTEX, whatever PATH says. Any other command, and
any code fence but those of the two tags, is refused before anything runs.

Exits with 0 when every session prints exactly what the guide shows, with 1
when one does not, and with 2 when VERTEX or the guide is refused, a guide
with another number of examples among them.
"""
import difflib
import os
import re
import subprocess
import sys
import tempfile
from pathlib import Path

NAME = r"[A-Za-z][A-Za-z0-9_-]*"
COMPILE = re.compile(rf"vertex (?:check ({NAME}\.vtx)|build ({NAME}\.vtx) -o {NAME})")
START = re.compile(rf"\./({NAME})")
STATUS = "echo $?"
COUNT = re.compile("[1-9][0-9]{0,3}")
FENCES = ("```", "~~~")
TAGS = ("vertex", "console")
SECONDS = 20


def blocks(text):
    """The tag and the text of each code block; any other fence is refused."""
    found, tag, body = [], None, []
    for number, line in enumerate(text.split("\n"), 1):
        if not any(fence in line for fence in FENCES):
            body.append(line + "\n")
        elif tag is None and line in [f"```{known}" for known in TAGS]:
            tag, body = line[3:], []
        elif tag is not None and line == "```":
            found.append((tag, "".join(body)))
            tag = None
        else:
            raise ValueError(f"line {number}: not a fence this check knows: {line!r}")
    if tag is not None:
        raise ValueError("the last code block has no end")
    return found


def source_name(session):
    """The program's file name, once every command of the session is accepted."""
    commands = [line[2:] for line in session.split("\n") if line.startswith("$ ")]
    for command in commands:
        if not (command == STATUS or START.fullmatch(command) or COMPILE.fullmatch(command)):
            raise ValueError(f"not a command this check runs: {command!r}")
    compiled = [match for match in map(COMPILE.fullmatch, commands) if match]
    if not compiled:
        raise ValueError(f"a session without `vertex check` or `vertex build`:\n{session}")
    return compiled[0][1] or compiled[0][2]


def examples(text):
    """The file name, the program and the session of each example, in order."""
    found = blocks(text)
    if not found or [tag for tag, _ in found] != list(TAGS) * (len(found) // 2):
        raise ValueError("each `vertex` block needs one `console` block after it")
    pairs = zip(found[::2], found[1::2])
    return [(source_name(session), program, session) for (_, program), (_, session) in pairs]


def execute(command, vertex, directory, status):
    """What an accepted command prints, and the status after it."""
    if command == STATUS:
        return f"{status}\n", 0
    built = START.fullmatch(command)
    if built and not Path(directory, built[1]).is_file():
        return f"({command} was not built)\n", 127
    words = [str(Path(directory, built[1]))] if built else [str(vertex), *command.split(" ")[1:]]
    done = subprocess.run(
        words, cwd=directory, timeout=SECONDS, check=False, stdin=subprocess.DEVNULL,
        stdout=subprocess.PIPE, stderr=subprocess.STDOUT)
    # A program that a signal ended has the status that a shell gives it.
    status = done.returncode if done.returncode >= 0 else 128 - done.returncode
    return done.stdout.decode("utf-8", "replace"), status


def run(vertex, name, program, session):
    """The session as it prints when its commands are run."""
    printed, status = "", 0
    with tempfile.TemporaryDirectory() as directory:
        Path(directory, name).write_text(program, encoding="utf-8")
        for line in session.split("\n"):
            if not line.startswith("$ "):
                continue
            try:
                output, status = execute(line[2:], vertex, directory, status)
            except subprocess.TimeoutExpired:
                return f"{printed}{line}\n(stopped after {SECONDS} seconds)\n"
            printed += f"{line}\n{output}"
    return printed


def check(vertex, guide, count):
    """Runs every example of `guide`, reports each, and returns the status."""
    found = examples(guide.read_text(encoding="utf-8"))
    if len(found) != count:
        raise ValueError(f"{len(found)} examples, and not {count}")
    failed = 0
    for name, program, session in found:
        printed = run(vertex, name, program, session)
        same = printed == session
        failed += not same
        print(f"{'pass' if same else 'FAIL'}  {name}")
        if not same:
            sys.stdout.writelines(difflib.unified_diff(
                session.splitlines(True), printed.splitlines(True), "guide", "run"))
    print(f"{len(found) - failed} of {len(found)} examples print what {guide.name} shows")
    return 1 if failed else 0


def main(arguments):
    if len(arguments) != 3 or not COUNT.fullmatch(arguments[2]):
        print("usage: check_examples.py VERTEX GUIDE COUNT", file=sys.stderr)
        return 2
    vertex, guide = Path(arguments[0]).resolve(), Path(arguments[1])
    if not (vertex.is_file() and os.access(vertex, os.X_OK)):
        print(f"{vertex}: not a file that can be run", file=sys.stderr)
        return 2
    try:
        return check(vertex, guide, int(arguments[2]))
    except (OSError, ValueError) as error:
        print(f"{guide}: {error}", file=sys.stderr)
        return 2


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
