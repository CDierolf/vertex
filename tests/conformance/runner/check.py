"""Runs one fixture and says everything that is not as it expects."""

import collections
import dataclasses
import os
import re
import stat

from . import elf, process, tree
from .fixture import Program
from .process import Stderr
from .text import has_raw_byte, has_raw_line_feed, shown, unescaped_characters

# The kinds of the table of section 6.2, in its order.
KINDS = (b"source-too-large", b"invalid-token", b"integer-out-of-range", b"syntax", b"unknown-name", b"not-a-function",
         b"not-a-value", b"wrong-arity", b"duplicate-declaration", b"immutable-assignment", b"type-mismatch",
         b"missing-return", b"main-signature", b"missing-main")
# A line of this form is taken for the header of a diagnostic. With a word that
# is no kind it is not: the form of the other lines is the compiler's own (C5).
HEADER = re.compile(rb"^.+?:[0-9]+:[0-9]+: error\[(?:" + b"|".join(KINDS) + rb")\]: ", re.MULTILINE)
NOTHING_THERE = ("the runner lets `check` and `build` write nothing there with status 0, since it cannot tell a warning (S6) "
                 "from another line; the specification does not decide about another line (issue #127)")
OUTPUT = b"out"
PERMISSIONS = 0o777
# How a program that traps is run again, and what the report calls it.
WITHOUT_A_READER = {Stderr.CLOSED: "with standard error closed", Stderr.BROKEN_PIPE: "with a broken pipe as standard error"}


class Runner:
    """An executable to test, and the time each process may take.
    `trap_runs` counts the further runs of programs that trap."""

    def __init__(self, vertex, seconds):
        self.vertex = os.fsencode(vertex)
        self.seconds = seconds
        self.trap_runs = collections.Counter()

    def problems(self, fixture):
        """What is wrong, each with the step it was seen in; empty if the
        fixture passes."""
        with tree.Directory() as directory:
            if isinstance(fixture, Program):
                return self._program(fixture, directory)
            return self._case(fixture, directory)

    def _vertex(self, directory, arguments, umask=0o022, stdout=None):
        return process.run([self.vertex, *arguments], directory.path, self.seconds, umask, stdout)

    # ---- a source, checked, built twice and run

    def _program(self, fixture, directory):
        name = fixture.source_name
        directory.write(name, fixture.source)
        before = directory.entries()
        arguments = [b"check", name]
        check = self._vertex(directory, arguments)
        said = _named("check", _compiler(check, fixture, name, arguments) + tree.changes(before, directory.entries()))
        build, faults = self._build(fixture, directory, before)
        said += _named("build", faults)
        if fixture.error:
            if check.stderr != build.stderr:
                said.append("check and build do not write the same on standard error")
            return said
        return said + self._built(fixture, directory, OUTPUT, 0o022) + self._rebuilt(fixture, directory)

    def _build(self, fixture, directory, before):
        """One `build` of the source, and what is wrong with it, its output
        aside. `before` is what the directory held."""
        arguments = [b"build", fixture.source_name, b"-o", OUTPUT]
        build = self._vertex(directory, arguments)
        built = [OUTPUT] if fixture.ran else []
        return build, (_compiler(build, fixture, fixture.source_name, arguments)
                       + tree.changes(before, directory.entries(), built))

    def _built(self, fixture, directory, output, umask):
        """The executable: its entry in the directory, its form, and what it
        does when it runs."""
        path = directory.join(output)
        said = _named("build", _executable(path, output, umask))
        if said:
            return said
        with open(path, "rb") as file:
            said += _named("ELF", elf.problems(file.read()))
        said += _named("program", self._run_program(path, directory, fixture.ran))
        return said + (self._run_trap_again(path, directory, fixture.ran) if fixture.ran.traps else [])

    def _run_program(self, path, directory, expected, stderr=Stderr.READ):
        before = directory.entries()
        outcome = process.run([path], directory.path, self.seconds, stderr=stderr)
        return _ran(outcome, expected) + tree.changes(before, directory.entries())

    def _run_trap_again(self, path, directory, expected):
        """ADR-0005, "Validation": each trapping fixture is also run with
        standard error closed and with a pipe whose reader has gone. The
        status is the same, and the message is lost."""
        lost = dataclasses.replace(expected, stderr=b"")
        said = []
        for stderr, words in WITHOUT_A_READER.items():
            self.trap_runs[stderr] += 1
            said += _named(f"program {words}", self._run_program(path, directory, lost, stderr))
        return said

    def _rebuilt(self, fixture, directory):
        """The same command line again, after the first output is taken away.
        It is held to what the first build is, and its output has the first's
        bytes, so it is not looked into and run again."""
        path = directory.join(OUTPUT)
        first = _content(path)
        if first is None:
            return []  # `_built` has said what is there instead
        os.unlink(path)
        _, faults = self._build(fixture, directory, directory.entries())
        said = _named("second build", faults + _executable(path, OUTPUT, 0o022))
        second = _content(path)
        if second is not None and first != second:
            at = next((i for i, (a, b) in enumerate(zip(first, second)) if a != b), min(len(first), len(second)))
            said.append(f"two builds of the same source differ: {len(first)} and {len(second)} bytes, first at {at}")
        return said

    # ---- one command line

    def _case(self, case, directory):
        for line in case.make:
            try:
                directory.make(line)
            except (OSError, ValueError) as reason:
                return [f"make: {line[:60]!r} cannot be made: {reason}"]
        before = directory.entries()
        if case.stdout == "/dev/full":
            with open("/dev/full", "wb", buffering=0) as full:
                outcome = self._vertex(directory, case.arguments, case.umask, full)
        else:
            outcome = self._vertex(directory, case.arguments, case.umask)
        built = [case.executable] if case.executable is not None else []
        said = _named("vertex", _compiler(outcome, case, case.path, case.arguments, case.stdout == "usage")
                      + tree.changes(before, directory.entries(), built))
        if built:
            said += self._built(case, directory, case.executable, case.umask)
        return said


def _named(step, faults):
    return [f"{step}: {fault}" for fault in faults]


def _compiler(outcome, fixture, path, arguments, usage=False):
    """What is wrong with one run of the compiler, its files aside."""
    said = []
    if outcome.ending() != f"exit status {fixture.status}":
        said.append(f"{outcome.ending()}, expected {fixture.status}; on standard error {shown(outcome.stderr)}")
    if usage and not all(word in outcome.stdout for word in (b"build", b"check", b"-o")):
        said.append(f"the usage on standard output does not show the two forms: {shown(outcome.stdout)}")
    if not usage and outcome.stdout:
        said.append(f"standard output has {shown(outcome.stdout)}, expected nothing")
    said += _diagnostic(outcome.stderr, fixture.error, path)
    # The runner's own rule. S6 excludes warnings, and whether `check` and
    # `build` may write another line the specification does not decide (issue
    # #127). Of `--help` and `-h` nothing is asked: ADR-0010, "Follow-up".
    if fixture.status == 0 and not usage and outcome.stderr:
        said.append(f"standard error has {shown(outcome.stderr)}, and {NOTHING_THERE}")
    return said + _escapes(outcome.stderr, arguments, fixture.error)


def _escapes(stderr, arguments, error):
    """What is not escaped as section 6.2 says. Rule 2 is for every line, so
    a character of the table, and a line feed of an argument, may stand in
    none. Rule 1 is for paths and arguments alone. The message for an error of
    the source is neither, and may have the same byte from the source, so with
    one no byte is looked for: `_diagnostic` has compared the path."""
    said = []
    marks = [f"U+{ord(c):04X}" for c in unescaped_characters(stderr)]
    if marks:
        said.append(f"standard error has {', '.join(marks)}, not escaped")
    if any(has_raw_line_feed(stderr, argument) for argument in arguments):
        said.append(f"standard error has a line feed of an argument, not escaped: {shown(stderr)}")
    if error is None and any(has_raw_byte(stderr, argument) for argument in arguments):
        said.append(f"standard error has a byte of an argument, not escaped: {shown(stderr)}")
    return said


def _diagnostic(stderr, error, path):
    """The first header line against the one expected, or against none."""
    header = HEADER.search(stderr)
    line = stderr[header.start():].split(b"\n", 1)[0] if header else b""
    if error is None:
        return [f"a diagnostic where none can be: {shown(line)}"] if header else []
    expected = b"%s:%d:%d: error[%s]: " % (path, error.line, error.column, error.kind.encode())
    if not header:
        return [f"no diagnostic on standard error, which has {shown(stderr)}, expected {shown(expected)}"]
    if not line.startswith(expected):
        return [f"the first diagnostic is {shown(line)}, expected {shown(expected)}"]
    return []


def _executable(path, output, umask):
    """What is wrong with the entry that `build` left."""
    name = shown(output)
    if not os.path.lexists(path):
        return [f"{name}: there is no output"]
    mode = os.lstat(path).st_mode
    if not stat.S_ISREG(mode):
        return [f"{name}: the output path does not name a regular file"]
    said = []
    if not mode & stat.S_IXUSR:
        said.append(f"{name}: not executable, its mode is {mode & PERMISSIONS:04o}")
    if not mode & stat.S_IRUSR:
        said.append(f"{name}: its owner may not read it, its mode is {mode & PERMISSIONS:04o}, so the runner cannot look into it")
    if mode & umask:
        said.append(f"{name}: its mode is {mode & PERMISSIONS:04o} under the umask {umask:03o}")
    return said


def _content(path):
    """The bytes of a regular file that its owner may read, or None where
    there is none. Nothing else is opened: a FIFO would keep the runner
    waiting, and a link leads away."""
    if not os.path.lexists(path):
        return None
    mode = os.lstat(path).st_mode
    if not stat.S_ISREG(mode) or not mode & stat.S_IRUSR:
        return None
    with open(path, "rb") as file:
        return file.read()


def _ran(outcome, expected):
    """What is wrong with one run of the built program, its files aside."""
    said = []
    if outcome.ending() != f"exit status {expected.status}":
        said.append(f"{outcome.ending()}, expected {expected.status}")
    if outcome.stdout != expected.stdout:
        said.append(f"standard output has {shown(outcome.stdout)}, expected {shown(expected.stdout)}")
    if outcome.stderr != expected.stderr:
        said.append(f"standard error has {shown(outcome.stderr)}, expected {shown(expected.stderr)}")
    return said
