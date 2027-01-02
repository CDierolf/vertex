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
A program that does not end, prints without end or was not built fails its
example, whatever the page shows, and so does one that a signal ended, unless
the next command is `echo $?`: a shell would print more than it did. Text of
the page is printed quoted only.

Exits with 0 when every session prints exactly what the guide shows, with 1
when one does not, and with 2 when VERTEX or the guide is refused, a guide
with another number of examples among them.
"""
import difflib
import os
import re
import select
import subprocess
import sys
import tempfile
import time
from pathlib import Path

NAME = r"[A-Za-z][A-Za-z0-9_-]*"
COMPILE = re.compile(rf"vertex (?:check ({NAME}\.vtx)|build ({NAME}\.vtx) -o {NAME})")
START = re.compile(rf"\./({NAME})")
STATUS = "echo $?"
COUNT = re.compile("[1-9][0-9]{0,3}")
FENCES = ("```", "~~~")
TAGS = ("vertex", "console")
SECONDS = 20
BYTES = 1 << 16


class Stopped(Exception):
    """Why a session went no further. It fails then, whatever the page shows."""


def quoted(text):
    """`text` of a page or a program as Python writes it: ASCII on one line.

    GitHub's runner takes a line for a command to itself when it begins with
    `::`, after any blanks, or has `##[` anywhere. Here it begins with a quote.
    """
    return ascii(text).replace("##[", "#\\x23[")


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
            raise ValueError(f"line {number}: not a fence this check knows: {quoted(line)}")
    if tag is not None:
        raise ValueError("the last code block has no end")
    return found


def commands_of(session):
    """What a session has behind `$ `, in order."""
    return [line[2:] for line in session.split("\n") if line.startswith("$ ")]


def source_name(session):
    """The program's file name, once every command of the session is accepted."""
    commands = commands_of(session)
    for command in commands:
        if not (command == STATUS or START.fullmatch(command) or COMPILE.fullmatch(command)):
            raise ValueError(f"not a command this check runs: {quoted(command)}")
    names = {match[1] or match[2] for match in map(COMPILE.fullmatch, commands) if match}
    if len(names) != 1:
        raise ValueError(f"a session has to compile one program, and no other: {quoted(session)}")
    return names.pop()


def examples(text):
    """The file name, the program and the session of each example, in order."""
    found = blocks(text)
    if [tag for tag, _ in found] != list(TAGS) * (len(found) // 2):
        raise ValueError("each `vertex` block needs one `console` block after it")
    pairs = zip(found[::2], found[1::2])
    return [(source_name(session), program, session) for (_, program), (_, session) in pairs]


def output_of(words, directory):
    """What a program prints and its status, if it ends in time and prints no
    more than it may. The status is negative when a signal ended it."""
    end, output = time.monotonic() + SECONDS, b""
    with subprocess.Popen(words, cwd=directory, bufsize=0, stdin=subprocess.DEVNULL,
                          stdout=subprocess.PIPE, stderr=subprocess.STDOUT) as process:
        try:
            while True:
                left = end - time.monotonic()
                if left <= 0 or not select.select([process.stdout], [], [], left)[0]:
                    raise Stopped(f"stopped after {SECONDS} seconds")
                part = process.stdout.read(BYTES + 1)
                if not part:
                    break
                output += part
                if len(output) > BYTES:
                    raise Stopped(f"printed more than {BYTES} bytes")
            # A program may close its output and go on.
            status = process.wait(max(0, end - time.monotonic()))
        except subprocess.TimeoutExpired:
            raise Stopped(f"stopped after {SECONDS} seconds") from None
        finally:
            process.kill()
    # Bytes that are not UTF-8 become what no page can hold.
    return output.decode("utf-8", "surrogateescape"), status


def execute(command, vertex, directory, status):
    """What an accepted command prints, and the status after it."""
    if command == STATUS:
        # For a program that a signal ended, the status that a shell gives it.
        return f"{status if status >= 0 else 128 - status}\n", 0
    built = START.fullmatch(command)
    if not built:
        return output_of([str(vertex), *command.split(" ")[1:]], directory)
    program = Path(directory, built[1])
    if not program.is_file():
        raise Stopped("not built")
    return output_of([str(program)], directory)


def run(vertex, name, program, session):
    """What the session prints when its commands are run, and why it was
    stopped, if it was."""
    printed, status = "", 0
    with tempfile.TemporaryDirectory() as directory:
        Path(directory, name).write_text(program, encoding="utf-8")
        commands = commands_of(session)
        for command, after in zip(commands, [*commands[1:], None]):
            printed += f"$ {command}\n"
            try:
                output, status = execute(command, vertex, directory, status)
            except Stopped as reason:
                return printed, f"{command}: {reason}"
            printed += output
            if status < 0 and after != STATUS:
                return printed, f"{command}: ended by signal {-status}, without `{STATUS}` after it"
    return printed, None


def check(vertex, guide, count):
    """Runs every example of `guide`, reports each, and returns the status."""
    found = examples(guide.read_text(encoding="utf-8"))
    if len(found) != count:
        raise ValueError(f"{len(found)} examples, and not {count}")
    failed = 0
    for name, program, session in found:
        printed, stopped = run(vertex, name, program, session)
        if printed == session and not stopped:
            print(f"pass  {name}")
            continue
        failed += 1
        print(f"FAIL  {name}")
        if stopped:
            print(stopped)
        lines = [[quoted(line) for line in text.split("\n")] for text in (session, printed)]
        for line in difflib.unified_diff(*lines, "guide", "run", lineterm=""):
            print(line)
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
