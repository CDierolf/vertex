"""Tests that the runner takes the official executable, and none that is only
like it, for conformance: with real executables and the recipe's own check.

    orchestration/capped python3 -I tests/conformance/test_official.py OFFICIAL ORDINARY

OFFICIAL is what `orchestration/release-build.sh` built, and ORDINARY what
`cargo build` did. The others are made from OFFICIAL here. All of them work,
and pass the fixtures; that is why the runner has to ask what they are.
`test_runner.py` has the recipe's other answers, with stand-ins.
"""

import hashlib
import os
import pathlib
import re
import shutil
import struct
import subprocess
import sys
import tempfile
import unittest

sys.dont_write_bytecode = True
HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parents[1]
# Where an ELF64 file has the address at which it is entered.
ENTRY = 24
OFFICIAL, ORDINARY = None, None


class RealExecutablesTest(unittest.TestCase):
    def setUp(self):
        """A tree with the runner, the recipe and a few of the fixtures."""
        scratch = tempfile.TemporaryDirectory(prefix="vertex-official-test-")
        self.addCleanup(scratch.cleanup)
        self.scratch = pathlib.Path(scratch.name)
        conformance = self.scratch / "tree/tests/conformance"
        for part in ("runner", "fixtures/5.3-exit"):
            shutil.copytree(HERE / part, conformance / part, ignore=shutil.ignore_patterns("__pycache__"))
        (conformance / "two-errors").mkdir()
        for kind in ("expect", "vtx"):
            shutil.copy(HERE / f"two-errors/first-of-two-syntax-errors.{kind}", conformance / "two-errors")
        (conformance / "counts.txt").write_text(
            f"fixtures: {len(list((conformance / 'fixtures').rglob('*.expect')))}\ntwo-errors: 1\n", encoding="utf-8")
        self.runner = shutil.copy(HERE / "run.py", conformance)
        (self.scratch / "tree/orchestration").mkdir()
        shutil.copy(ROOT / "orchestration/release-build.sh", self.scratch / "tree/orchestration")

    def lines_of(self, vertex, status):
        """The two lines that say whether it is conformance."""
        run = subprocess.run([sys.executable, "-I", self.runner, str(vertex)], stdin=subprocess.DEVNULL,
                             capture_output=True, text=True, timeout=120, check=False)
        self.assertEqual(run.returncode, status, run.stdout + run.stderr)
        self.assertNotIn("FAIL  ", run.stdout)
        lines = run.stdout.strip().split("\n")
        return lines[-3], lines[-1]

    def assert_not_conformance(self, vertex, finding):
        conformance, last = self.lines_of(vertex, 4)
        self.assertRegex(conformance, "^conformance fixtures: NOT CONFORMANCE; ")
        self.assertIn("; executable: NOT THE OFFICIAL ONE: ", conformance)
        self.assertIn(finding, conformance)
        self.assertEqual(last, "result: NOT CONFORMANCE; conformance fixtures NOT CONFORMANCE, two errors PASSED")

    def copy(self):
        copy = self.scratch / "vertex"
        shutil.copy(OFFICIAL, copy)
        return copy

    def test_the_official_executable(self):
        conformance, last = self.lines_of(OFFICIAL, 0)
        self.assertRegex(conformance, "^conformance fixtures: PASSED; .*; executable: the official one$")
        digest = hashlib.sha256(OFFICIAL.read_bytes()).hexdigest()
        self.assertEqual(last, "result: PASSED; conformance fixtures PASSED, two errors PASSED; "
                               f"on the official executable, sha-256 {digest}")

    def test_an_ordinary_build(self):
        self.assert_not_conformance(ORDINARY, "it names a program interpreter (PT_INTERP); it needs a shared library: ")

    def test_the_official_executable_stripped(self):
        copy = self.copy()
        subprocess.run(["strip", str(copy)], check=True, timeout=60)
        self.assert_not_conformance(copy, "its symbol table holds 0 function(s) vertex_entry, not 1")

    def test_the_official_executable_entered_at_the_c_library_s_start(self):
        """It is what a build without the entry would be."""
        symbols = subprocess.run(["readelf", "-sW", str(OFFICIAL)], capture_output=True, text=True, check=True, timeout=60)
        start = int(re.search(r"(?m)^ *\d+: ([0-9a-f]+) .* _start$", symbols.stdout)[1], 16)
        copy = self.copy()
        with open(copy, "r+b") as file:
            file.seek(ENTRY)
            file.write(struct.pack("<Q", start))
        self.assert_not_conformance(copy, f"its entry address is 0x{start:x}, and vertex_entry is at 0x")


if __name__ == "__main__":
    if len(sys.argv) != 3 or not all(os.access(name, os.X_OK) for name in sys.argv[1:]):
        sys.exit("usage: test_official.py OFFICIAL ORDINARY, two executable files")
    OFFICIAL, ORDINARY = (pathlib.Path(name).resolve() for name in sys.argv[1:])
    unittest.main(argv=sys.argv[:1])
