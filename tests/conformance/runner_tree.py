"""What the runner's own tests share: the texts of their fixtures, and a tree
with a copy of the runner in it."""

import os
import pathlib
import shutil
import subprocess
import sys
import tempfile
import unittest

import stand_in

HERE = pathlib.Path(__file__).resolve().parent

ACCEPTED = """section: 5.3
why: the stand-in's program exits with 7
compiler: 0
compiler-stdout: empty
output: executable
program: 7
program-stdout: empty
program-stderr: empty
"""
TRAPS = ACCEPTED.replace("program: 7", "program: 70").replace(
    "program-stderr: empty", "program-stderr: line vertex: trap: division by zero")
SEVENTY = ACCEPTED.replace("program: 7", "program: 70")
REJECTED = """section: 6.2
why: the @ is the third byte of line 2
compiler: 1
error: 2:3 invalid-token
compiler-stdout: empty
output: none
"""
USAGE_ERROR = """section: 6.1
why: no such command
make: file ok.vtx text\\n
argument: frob
argument:
compiler: 2
compiler-stdout: empty
after: unchanged
"""
HELP = """section: 6.1
why: the usage
argument: --help
compiler: 0
compiler-stdout: usage
after: unchanged
"""
REPLACES = """section: 6.1
why: the link is replaced and its target kept
make: file ok.vtx text\\n
make: file target older\\n
make: symlink out target
argument: build
argument: ok.vtx
argument: -o
argument: out
umask: 077
compiler: 0
compiler-stdout: empty
after: executable out
program: 7
program-stdout: empty
program-stderr: empty
"""
PATH_CASE = """section: 6.2
why: the path as the stand-in writes it
make: file a.vtx one\\nxx@
argument: check
argument: a.vtx
compiler: 1
error: 2:3 invalid-token
path: a.vtx
compiler-stdout: empty
after: unchanged
"""


TWO_ERRORS = REJECTED.replace("compiler: 1\n", "errors: 2\ncompiler: 1\n")


def counts_of(*directories):
    """A `counts.txt` that states what these directories hold."""
    return "".join(f"{one.name}: {sum(path.suffix in ('.expect', '.case') for path in one.rglob('*'))}\n" for one in directories)


class RunnerTest(unittest.TestCase):
    """A tree with the runner, its two directories of fixtures and the
    recipe, and one stand-in for each test. The fixtures with two errors are
    one that is right, the recipe calls the stand-in the official
    executable, and `counts.txt` states as many fixtures as there are when
    the runner starts, unless a test says more."""

    def setUp(self):
        self._scratch = tempfile.TemporaryDirectory(prefix="vertex-runner-test-")
        self.addCleanup(self._scratch.cleanup)
        self.scratch = pathlib.Path(self._scratch.name)
        self.conformance_directory = self.scratch / "tree/tests/conformance"
        shutil.copytree(HERE / "runner", self.conformance_directory / "runner", ignore=shutil.ignore_patterns("__pycache__"))
        shutil.copy(HERE / "run.py", self.conformance_directory)
        self.fixtures = self.conformance_directory / "fixtures"
        self.fixtures.mkdir()
        self.two_errors = self.conformance_directory / "two-errors"
        self.recipe = self.scratch / "tree/orchestration/release-build.sh"
        self.recipe.parent.mkdir()
        self.set_recipe(stand_in.recipe())
        self.counts = self.conformance_directory / "counts.txt"
        self.counts_are_right = True
        self.add("first.expect", TWO_ERRORS, b"one\nxx@ @\n", self.two_errors)

    def set_recipe(self, text):
        self.recipe.write_text(text, encoding="utf-8")
        self.recipe.chmod(0o755)

    def state(self, text):
        """What `counts.txt` holds from now on, right or not."""
        self.counts.write_text(text, encoding="utf-8")
        self.counts_are_right = False

    def add(self, name, expected, source=None, directory=None):
        path = (directory or self.fixtures) / name
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(expected, encoding="utf-8")
        if source is not None:
            path.with_suffix(".vtx").write_bytes(source)

    def add_all(self):
        self.add("5.3-exit/seven.expect", ACCEPTED, b"text\n")
        self.add("5.2-traps/trap.expect", TRAPS, b"TRAP\n")
        self.add("6.2-diagnostics/rejected.expect", REJECTED, b"one\nxx@\n")
        self.add("6.1-command/usage-error.case", USAGE_ERROR)
        self.add("6.1-command/help.case", HELP)
        self.add("6.1-command/replaces.case", REPLACES)
        self.add("6.2-diagnostics/path.case", PATH_CASE)

    def run_with(self, defect="none", *options, **start):
        vertex = self.scratch / "vertex"
        vertex.write_text(stand_in.script(defect), encoding="utf-8")
        vertex.chmod(0o755)
        return self.run_on(vertex, *options, **start)

    def run_on(self, vertex, *options, **start):
        if self.counts_are_right:
            self.counts.write_text(counts_of(self.fixtures, self.two_errors), encoding="utf-8")
        run = subprocess.run(
            [sys.executable, "-I", str(self.conformance_directory / "run.py"), *options, str(vertex)],
            capture_output=True, text=True, timeout=120, check=False, **{"stdin": subprocess.DEVNULL, **start})
        self.output = run.stdout + run.stderr
        lines = run.stdout.strip().split("\n")
        self.last = lines[-1]
        self.conformance = "".join(line for line in lines if line.startswith("conformance fixtures: "))
        self.apart = "".join(line for line in lines if line.startswith("two errors, never counted as conformance: "))
        if os.environ.get("SHOW"):
            print(f"--- {self.id()}, status {run.returncode}\n{self.output}", file=sys.stderr)
        return run.returncode

    def assert_noticed(self, defect, fixture, *words, seconds=3, **start):
        """The runner fails, for that fixture and for that reason. Returns
        what it said of the fixture."""
        self.assertEqual(self.run_with(defect, "--time-limit", str(seconds), **start), 1, self.output)
        self.assertIn(f"FAIL  {fixture}\n", self.output)
        failure = self.output.split(f"FAIL  {fixture}\n", 1)[1]
        reasons = failure[:failure.find("\n\n")] if "\n\n" in failure else failure
        for word in words:
            self.assertIn(word, reasons)
        self.assertIn("result: FAILED", self.last)
        return reasons
