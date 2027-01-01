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
import shutil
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
            self.program(name, text)
        self.environment = {
            "PATH": f"{programs}:/usr/bin:/bin", "HOME": str(self.top), "GIT_CONFIG_NOSYSTEM": "1",
            **{f"GIT_{who}_{what}": "nobody" for who in ("AUTHOR", "COMMITTER") for what in ("NAME", "EMAIL")},
        }
        # The user's own settings, which Git finds by HOME.
        (self.top / ".config/git").mkdir(parents=True)
        (self.top / ".config/git/ignore").write_text("notes\n", encoding="utf-8")
        self.neighbour = self.top / "copy"
        self.neighbour.mkdir()
        self.git("init", "-q")
        for name in ("earlier", "file"):
            (self.neighbour / name).write_text(COMMITTED, encoding="utf-8")
        self.git("add", ".")
        self.git("commit", "-q", "-m", "two files")
        (self.top / "list.json").write_text(
            json.dumps([{"name": "a defect", "file": "file", "old": "a line", "new": "another"}]), encoding="utf-8")

    def program(self, name, text):
        (self.top / "bin" / name).write_text(f"#!/bin/sh\n{text}\n", encoding="utf-8")
        (self.top / "bin" / name).chmod(0o755)

    def git(self, *arguments, cwd=None):
        subprocess.run(["git", *arguments], cwd=cwd or self.neighbour, env=self.environment, check=True)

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
                (copy / "notes").write_text("ignored by the user's settings\n", encoding="utf-8")

                run = self.mutate(copy)

                self.assertEqual((self.neighbour / "file").read_text(encoding="utf-8"), UNCOMMITTED)
                self.assertEqual((copy / "file").read_text(encoding="utf-8"), COMMITTED)
                self.assertIn("SURVIVED  a defect", run.stdout, run.stderr)
                self.assertEqual(run.returncode, 0, run.stderr)

    def test_a_worktree_it_was_not_started_in_is_refused(self):
        # Git speaks of the worktree that its configuration names.
        named, started = self.top / "named", self.top / "started in"
        for copy in (named, started):
            self.git("worktree", "add", "-q", "--detach", str(copy))

        self.git("config", "extensions.worktreeConfig", "true")
        self.git("config", "--worktree", "core.worktree", str(named), cwd=started)
        # And it is the Git that PATH names.
        real = shutil.which("git", path="/usr/bin:/bin")
        self.program("git", f"echo asked >>'{self.top}/asked'; exec {real} \"$@\"")

        run = self.mutate(started)

        self.assertIn(f"mutate.py: git speaks of {str(named)!r}, and this was started in {str(started)!r}", run.stderr)
        self.assertEqual(run.returncode, 1)
        self.assertFalse((self.top / "started").exists(), "Cargo was started")
        self.assertTrue((self.top / "asked").exists(), "another Git was started")

    def somebody_works_around_the_scratch_copies(self):
        """The checkout in which the scratch copies lie, below worktrees/, and
        its file, to which a line is added whenever Cargo is started."""
        outer, file = self.neighbour, self.neighbour / "file"
        (outer / ".git/info/exclude").write_text("/worktrees/\n/target/\n", encoding="utf-8")
        self.program(
            "cargo", f"pwd >>'{self.top}/started'; cat '{file}' >>'{self.top}/seen'; echo meanwhile >>'{file}'")
        return outer, file

    def test_no_variable_leads_it_to_the_checkout_around_the_scratch_copy(self):
        outer, file = self.somebody_works_around_the_scratch_copies()
        for number, variables in enumerate((["GIT_WORK_TREE"], ["GIT_WORK_TREE", "GIT_DIR"])):
            with self.subTest(variables=variables):
                file.write_text(COMMITTED, encoding="utf-8")
                copy = outer / f"worktrees/copy{number}"
                self.git("worktree", "add", "-q", "--detach", str(copy))
                values = {"GIT_WORK_TREE": str(outer), "GIT_DIR": str(outer / ".git")}

                run = self.mutate(copy, **{name: values[name] for name in variables})

                self.assertEqual(file.read_text(encoding="utf-8"), COMMITTED + "meanwhile\n" * 2, run.stderr)
                self.assertNotIn("another", (self.top / "seen").read_text(encoding="utf-8"))
                self.assertEqual((self.top / "started").read_text(encoding="utf-8"), f"{copy}\n" * 2)
                self.assertIn("SURVIVED  a defect", run.stdout, run.stderr)
                self.assertEqual(run.returncode, 0, run.stderr)
                (self.top / "started").unlink()

    def test_no_configuration_leads_it_to_the_checkout_around_the_scratch_copy(self):
        outer, file = self.somebody_works_around_the_scratch_copies()
        self.git("config", "extensions.worktreeConfig", "true")
        # The scratch copy's own configuration, and then the one that the
        # repository's worktrees share.
        for whose in ("--worktree", "--local"):
            with self.subTest(whose=whose):
                copy = outer / f"worktrees/copy{whose}"
                self.git("worktree", "add", "-q", "--detach", str(copy))
                self.git("config", whose, "core.worktree", str(outer), cwd=copy)
                (copy / "below").mkdir()

                for started in (copy, copy / "below"):
                    run = self.mutate(started)

                    why = f"mutate.py: git speaks of {str(outer)!r}, and this was started in {str(started)!r}"
                    self.assert_refused(run, copy, why, COMMITTED)
                    self.assertEqual(file.read_text(encoding="utf-8"), COMMITTED)

    def test_no_variable_makes_a_primary_checkout_pass_for_a_scratch_copy(self):
        # Detached, so that no branch gives it away. What the worktrees of a
        # repository share would be in the directory that the variable names.
        self.git("checkout", "-q", "--detach")
        shutil.copytree(self.neighbour / ".git", self.top / "shared")

        run = self.mutate(self.neighbour, GIT_COMMON_DIR=str(self.top / "shared"))

        self.assert_refused(run, self.neighbour, "this is the primary checkout", COMMITTED)

    def assert_refused(self, run, copy, why, text=UNCOMMITTED):
        self.assertEqual((copy / "file").read_text(encoding="utf-8"), text)
        self.assertIn(why, run.stderr)
        self.assertEqual(run.returncode, 1)
        self.assertFalse((self.top / "started").exists(), "Cargo was started")

    def test_no_variable_hides_work_that_is_not_committed(self):
        # Another worktree's index, in which Git is told not to look at the file.
        self.git("worktree", "add", "-q", "--detach", str(self.top / "other"))
        self.git("update-index", "--assume-unchanged", "file", cwd=self.top / "other")
        other = self.neighbour / ".git/worktrees/other"
        for name, value in {"GIT_INDEX_FILE": other / "index", "GIT_DIR": other}.items():
            with self.subTest(name=name):
                copy = self.top / name
                self.git("worktree", "add", "-q", "--detach", str(copy))
                (copy / "file").write_text(UNCOMMITTED, encoding="utf-8")

                self.assert_refused(self.mutate(copy, **{name: str(value)}), copy, "uncommitted changes")

    def test_work_that_git_is_told_not_to_look_for_is_refused(self):
        told = {
            "assumed": [["update-index", "--assume-unchanged", "file"]],
            "skipped": [["update-index", "--skip-worktree", "file"]],
            "by the configuration": [],
        }
        for name, commands in told.items():
            with self.subTest(name=name):
                copy = self.top / name
                self.git("config", "core.ignoreStat", "false" if commands else "true")
                self.git("worktree", "add", "-q", "--detach", str(copy))
                self.git("config", "--unset", "core.ignoreStat")
                for command in commands:
                    self.git(*command, cwd=copy)
                (copy / "file").write_text(UNCOMMITTED, encoding="utf-8")
                # From below the root, where Git lists what is there and no more.
                (copy / "below").mkdir()

                # By the configuration it is both files, and the first is named.
                named = "'file', one of 1" if commands else "'earlier', one of 2"
                self.assert_refused(self.mutate(copy / "below"), copy, f"told not to look for changes in {named}")


if __name__ == "__main__":
    unittest.main()
