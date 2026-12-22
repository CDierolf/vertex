"""Runs one fixture and says everything that is not as it expects."""

import os
import re
import stat

from . import elf, process, tree
from .fixture import Program
from .text import shown, unescaped_characters

HEADER = re.compile(rb"^.+?:[0-9]+:[0-9]+: error\[[^\]]*\]: ", re.MULTILINE)
OUTPUT = b"out"
PERMISSIONS = 0o777


class Runner:
    """An executable to test, and the time each process may take."""

    def __init__(self, vertex, seconds):
        self.vertex = os.fsencode(vertex)
        self.seconds = seconds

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
        check = self._vertex(directory, [b"check", name])
        said = _named("check", _compiler(check, fixture, name) + tree.changes(before, directory.entries()))
        build = self._vertex(directory, [b"build", name, b"-o", OUTPUT])
        after = directory.entries()
        built = [OUTPUT] if fixture.ran else []
        said += _named("build", _compiler(build, fixture, name) + tree.changes(before, after, built))
        if fixture.error:
            if check.stderr != build.stderr:
                said.append("check and build do not write the same on standard error")
            return said
        return said + self._built(fixture, directory, OUTPUT, 0o022) + self._rebuilt(name, directory)

    def _built(self, fixture, directory, output, umask):
        """The executable: its entry in the directory, its form, and what it
        does when it runs."""
        path = directory.join(output)
        said = _named("build", _executable(path, output, umask))
        if said:
            return said
        with open(path, "rb") as file:
            said += _named("ELF", elf.problems(file.read()))
        before = directory.entries()
        outcome = process.run([path], directory.path, self.seconds)
        return said + _named("program", _ran(outcome, fixture.ran) + tree.changes(before, directory.entries()))

    def _rebuilt(self, name, directory):
        """The same command line again, after the first output is taken away."""
        path = directory.join(OUTPUT)
        if not os.path.lexists(path):
            return []
        with open(path, "rb") as file:
            first = file.read()
        os.unlink(path)
        again = self._vertex(directory, [b"build", name, b"-o", OUTPUT])
        if again.ending() != "exit status 0" or not os.path.lexists(path):
            return [f"second build: {again.ending()}, and the first gave an output"]
        with open(path, "rb") as file:
            second = file.read()
        if first != second:
            at = next((i for i, (a, b) in enumerate(zip(first, second)) if a != b), min(len(first), len(second)))
            return [f"two builds of the same source differ: {len(first)} and {len(second)} bytes, first at {at}"]
        return []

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
        said = _named("vertex", _compiler(outcome, case, case.path, case.stdout == "usage")
                      + tree.changes(before, directory.entries(), built))
        if built:
            said += self._built(case, directory, case.executable, case.umask)
        return said


def _named(step, faults):
    return [f"{step}: {fault}" for fault in faults]


def _compiler(outcome, fixture, path, usage=False):
    """What is wrong with one run of the compiler, its files aside."""
    said = []
    if outcome.ending() != f"exit status {fixture.status}":
        said.append(f"{outcome.ending()}, expected {fixture.status}; on standard error {shown(outcome.stderr)}")
    if usage and not all(word in outcome.stdout for word in (b"build", b"check", b"-o")):
        said.append(f"the usage on standard output does not show the two forms: {shown(outcome.stdout)}")
    if not usage and outcome.stdout:
        said.append(f"standard output has {shown(outcome.stdout)}, expected nothing")
    said += _diagnostic(outcome.stderr, fixture.error, path)
    marks = [f"U+{ord(c):04X}" for c in unescaped_characters(outcome.stderr)]
    if marks:
        said.append(f"standard error has {', '.join(marks)}, not escaped")
    return said


def _diagnostic(stderr, error, path):
    """The first header line against the one expected, or against none."""
    header = HEADER.search(stderr)
    line = stderr[header.start():].split(b"\n", 1)[0] if header else b""
    if error is None:
        return [f"a diagnostic where none can be: {shown(line)}"] if header else []
    expected = b"%s:%d:%d: error[%s]: " % (path, error.line, error.column, error.kind.encode())
    if not header:
        return [f"no diagnostic on standard error, expected {shown(expected)}"]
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
    if mode & umask:
        said.append(f"{name}: its mode is {mode & PERMISSIONS:04o} under the umask {umask:03o}")
    return said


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
