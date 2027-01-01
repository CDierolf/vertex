#!/usr/bin/env python3
"""The tests of orchestration/mutate.py: which worktree it changes and puts
back.

    python3 -I orchestration/test_mutate.py

mutate.py ends with `git checkout -- .`, which discards what is not
committed, so the worst it can do is to run that in somebody else's checkout.
Each test makes a repository of its own with a neighbour beside the scratch
copy, and starts the real script with the real git. Cargo is a stand-in that
notes where it was started and passes, so nothing is built.
"""
import json
import os
import pathlib
import subprocess
import sys
import tempfile
import unittest

SCRIPT = pathlib.Path(__file__).resolve().parent / "mutate.py"
COMMITTED = "a line\n"
UNCOMMITTED = "a line\nand a day's work that is not committed\n"


class Worktrees(unittest.TestCase):
    def setUp(self):
        scratch = tempfile.TemporaryDirectory()
        self.addCleanup(scratch.cleanup)
        self.top = pathlib.Path(scratch.name).resolve()
        programs = self.top / "bin"
        programs.mkdir()
        # No systemd-run here, as on a machine without one.
        for name, text in {"cargo": f"pwd >>'{self.top}/started'", "systemd-run": "exit 1"}.items():
            (programs / name).write_text(f"#!/bin/sh\n{text}\n", encoding="utf-8")
            (programs / name).chmod(0o755)
        self.environment = {
            "PATH": f"{programs}:/usr/bin:/bin", "HOME": str(self.top), "GIT_CONFIG_NOSYSTEM": "1",
            **{f"GIT_{who}_{what}": "nobody" for who in ("AUTHOR", "COMMITTER") for what in ("NAME", "EMAIL")},
        }
        self.neighbour = self.top / "copy"
        self.neighbour.mkdir()
        self.git("init", "-q")
        (self.neighbour / "file").write_text(COMMITTED, encoding="utf-8")
        self.git("add", "file")
        self.git("commit", "-q", "-m", "a file")
        (self.top / "list.json").write_text(
            json.dumps([{"name": "a defect", "file": "file", "old": "a line", "new": "another"}]), encoding="utf-8")

    def git(self, *arguments):
        subprocess.run(["git", *arguments], cwd=self.neighbour, env=self.environment, check=True)

    def mutate(self, directory, **environment):
        """Starts mutate.py in `directory`, and gives what it did."""
        return subprocess.run(
            [sys.executable, "-I", str(SCRIPT), "--list", str(self.top / "list.json")],
            cwd=directory, env={**self.environment, **environment}, capture_output=True, text=True, check=False)

    def test_a_neighbour_whose_name_is_almost_the_same_keeps_its_work(self):
        for end in ("\n", " ", "\t", "\r", "\n\n"):
            with self.subTest(end=end):
                copy = self.top / f"copy{end}"
                self.git("worktree", "add", "-q", "--detach", str(copy))
                (self.neighbour / "file").write_text(UNCOMMITTED, encoding="utf-8")

                run = self.mutate(copy)

                self.assertEqual((self.neighbour / "file").read_text(encoding="utf-8"), UNCOMMITTED)
                self.assertEqual((copy / "file").read_text(encoding="utf-8"), COMMITTED)
                self.assertIn("SURVIVED  a defect", run.stdout, run.stderr)
                self.assertEqual(run.returncode, 0, run.stderr)

    def test_a_worktree_it_was_not_started_in_is_refused(self):
        # Git speaks of the worktree that these two variables name.
        named, started = self.top / "named", self.top / "started in"
        for copy in (named, started):
            self.git("worktree", "add", "-q", "--detach", str(copy))

        run = self.mutate(
            started, GIT_DIR=str(self.neighbour / ".git/worktrees/named"), GIT_WORK_TREE=str(named))

        self.assertIn(f"mutate.py: git speaks of {str(named)!r}, and this was started in {str(started)!r}", run.stderr)
        self.assertEqual(run.returncode, 1)
        self.assertFalse((self.top / "started").exists(), "Cargo was started")


if __name__ == "__main__":
    unittest.main()
