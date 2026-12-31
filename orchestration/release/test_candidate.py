"""Tests of the command that makes a release candidate, on stand-ins: what a
candidate is, and everything that keeps one from coming to exist.
"""

import gzip
import json
import pathlib
import re
import subprocess
import sys
import tarfile
import tempfile
import unittest

HERE = pathlib.Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))

import stand_ins  # noqa: E402  (Python runs with -I, which leaves this directory out)
from stand_ins import EXECUTABLE, digest  # noqa: E402

NAME = "vertex-v0.1.0-x86_64-linux"
RUN = HERE.parents[1] / "tests/conformance"


class Candidate(unittest.TestCase):
    def setUp(self):
        scratch = tempfile.TemporaryDirectory()
        self.addCleanup(scratch.cleanup)
        self.world = stand_ins.World(scratch.name)
        self.out = self.world.out
        self.before = {path.name for path in self.world.top.iterdir()} | {"capped.log"}


class Made(Candidate):
    def setUp(self):
        super().setUp()
        done = self.world.candidate()
        self.assertEqual((done.returncode, done.stderr), (0, ""))
        self.said = done.stdout

    def test_its_files(self):
        self.assertEqual(sorted(path.name for path in self.out.iterdir()), ["SHA256SUMS", "conformance.log", "manifest.json", f"{NAME}.tar.gz"])
        self.assertEqual({path.stat().st_mode & 0o777 for path in self.out.iterdir()}, {0o644})
        self.assertEqual(self.out.stat().st_mode & 0o777, 0o755)
        self.assertEqual({path.name for path in self.world.top.iterdir()}, self.before | {"out"})

    def test_the_archive(self):
        with tarfile.open(self.out / f"{NAME}.tar.gz") as archive:
            entries = archive.getmembers()
            read = {entry.name.removeprefix(f"{NAME}/"): archive.extractfile(entry).read() for entry in entries}
        self.assertEqual(sorted(read), ["LICENSE", "NOTICE", "components.txt", "licenses/gcc/COPYING3", "licenses/glibc/COPYING.LIB",
                                        "licenses/glibc/LICENSES-2.39", "vertex"])
        self.assertEqual((read["vertex"], read["LICENSE"], read["NOTICE"]), (EXECUTABLE, b"the licence\n", b"the notice\n"))
        self.assertEqual({(entry.name == f"{NAME}/vertex", entry.mode) for entry in entries}, {(True, 0o755), (False, 0o644)})
        self.assertEqual({(entry.uid, entry.gid, entry.uname, entry.gname, entry.mtime) for entry in entries}, {(0, 0, "", "", 1798718400)})
        words = read["components.txt"].decode()
        for part in ("Vertex 0.1.0", self.world.git("rev-parse", "HEAD"), "glibc 2.39-0ubuntu8.14", "GCC's runtime files 13.3.0-6ubuntu2~24.04.2",
                     digest((self.world.top / "system/libc.a").read_bytes()), "source package glibc 2.39-0ubuntu8.14"):
            self.assertIn(part, words)

    def test_the_manifest(self):
        archive = (self.out / f"{NAME}.tar.gz").read_bytes()
        libc = digest((self.world.top / "system/libc.a").read_bytes())
        glibc = {"version": "2.39-0ubuntu8.14", "source": "glibc", "source_version": "2.39-0ubuntu8.14"}
        gcc = {"version": "13.3.0-6ubuntu2~24.04.2", "source": "gcc-13", "source_version": "13.3.0-6ubuntu2~24.04.2"}
        self.assertEqual(json.loads((self.out / "manifest.json").read_text(encoding="utf-8")), {
            "schema": 1,
            "version": "0.1.0",
            "commit": self.world.git("rev-parse", "HEAD"),
            "executable": {"file": f"{NAME}/vertex", "sha256": digest(EXECUTABLE), "bytes": len(EXECUTABLE)},
            "archive": {"file": f"{NAME}.tar.gz", "sha256": digest(archive), "bytes": len(archive)},
            "toolchain": {"rustc": "rustc 1.100.1 (stand-in)", "cargo": "cargo 1.100.1 (stand-in)",
                          "linker": "Linker: LLD 23.1.5 (stand-in)", "flags": "stand-in flags"},
            "c_library": {"package": "libc6-dev", **glibc, "banner": stand_ins.BANNER, "sha256": libc},
            "packages": [{"name": "libc6-dev", **glibc}, {"name": "libgcc-13-dev", **gcc}],
            "components": [{"name": "Vertex", "version": "0.1.0", "licence": "MIT"},
                           {"name": "glibc", "version": "2.39-0ubuntu8.14", "licence": "LGPL-2.1-or-later"},
                           {"name": "GCC's runtime files", "version": "13.3.0-6ubuntu2~24.04.2", "licence": "GPL-3.0-or-later"}],
            "conformance": {"result": "PASSED", "sha256": digest(EXECUTABLE),
                            "fixtures": {"total": 440, "ran": 440, "passed": 440, "failed": 0, "skipped": 0},
                            "two_errors": {"total": 16, "ran": 16, "passed": 16, "failed": 0, "skipped": 0}}})

    def test_the_sums_hold_for_whoever_unpacks_it(self):
        subprocess.run(["tar", "-xzf", f"{NAME}.tar.gz"], cwd=self.out, check=True)
        done = subprocess.run(["sha256sum", "--check", "--strict", "SHA256SUMS"], cwd=self.out, capture_output=True, text=True, check=False)
        self.assertEqual((done.returncode, done.stdout.splitlines()), (0, [
            "conformance.log: OK", "manifest.json: OK", f"{NAME}.tar.gz: OK", f"{NAME}/vertex: OK"]))

    def test_what_was_built_ran_under_limits_and_in_this_order(self):
        steps = [line.split() for line in self.world.capped_log.read_text(encoding="utf-8").splitlines()]
        self.assertEqual([step[0] if len(step) == 1 else step[1] for step in steps[:4]], ["release-build.sh", "release-build.sh", "--check", "--test"])
        self.assertRegex(steps[4][0], "python3")
        self.assertEqual(len(steps), 5)

    def test_conformance_ran_on_the_file_from_the_archive(self):
        log = (self.out / "conformance.log").read_text(encoding="utf-8").splitlines()
        self.assertRegex(log[0], rf"\Asha256: {digest(EXECUTABLE)} /.*/unpacked/{NAME}/vertex \(14 bytes\)\Z")
        self.assertTrue(log[-1].startswith("result: PASSED; "))

    def test_it_says_what_it_made(self):
        self.assertEqual(self.said.splitlines()[-2:], [f"sha-256: {digest(EXECUTABLE)}", f"candidate: {self.out}"])

    def test_the_same_commit_gives_the_same_archive(self):
        again = self.world.top / "again"
        self.assertEqual(self.world.candidate(str(again)).returncode, 0)
        for name in (f"{NAME}.tar.gz", "manifest.json"):
            self.assertEqual((again / name).read_bytes(), (self.out / name).read_bytes(), name)
        self.assertEqual(gzip.open(again / f"{NAME}.tar.gz").read(5), b"verte")


class Refused(Candidate):
    """Status 1, the reason, no candidate, and nothing left beside it."""

    def refused(self, words, *arguments, fault=""):
        done = self.world.candidate(*arguments, fault=fault)
        self.assertEqual(done.returncode, 1, done.stdout + done.stderr)
        self.assertIn(words, done.stderr)
        self.assertTrue(done.stderr.startswith("candidate: refused: "), done.stderr)
        self.assertNotIn("Traceback", done.stderr)
        self.assertNotIn("candidate: /", done.stdout)
        return done

    def test_what_goes_wrong_on_the_way(self):
        for fault, words in (
                ("the build fails", "could not compile"),
                ("the recipe names another digest", "is not the file that the recipe names"),
                ("the recipe saw a change", "NOT the revision alone"),
                ("another profile", "profile debug"),
                ("the recipe leaves a line out", "does not say: check"),
                ("the recipe says a line twice", "a line that is not known here: flags: other flags"),
                ("the recipe says something new", "a line that is not known here: sysroot: elsewhere"),
                ("the recipe links twice", "a second link in one build"),
                ("the list is of another output", "the linker's list is of another file"),
                ("the second link gives another file", "linked again, the executable is another file"),
                ("the linker writes no list", "the linker wrote no list"),
                ("an archive that is not on the list", "system/libz.a: the package zlib1g-dev is not on the list"),
                ("--check refuses", "PT_INTERP"),
                ("--test fails", "the tests fail"),
                ("--test names another digest", "the command's tests ran on another file"),
                ("conformance fails", "run.py gives status 1"),
                ("conformance refuses", "run.py gives status 2"),
                ("conformance skips", "run.py gives status 3"),
                ("not conformance", "run.py gives status 4"),
                ("conformance ran on another file", "conformance ran on another file"),
                ("conformance ends with another digest", "conformance ran on another file"),
                ("status 0 without the words", "does not say that every fixture passed"),
                ("status 0 with a skip", "does not say that every fixture passed"),
                ("the tested file changes at the end", "the manifest names other files than the candidate holds"),
                ("the archive changes during conformance", "the archive holds another executable"),
                ("a file changes during conformance", "the checkout changed"),
                ("a commit during conformance", "the checkout changed")):
            with self.subTest(fault):
                self.refused(words, fault=fault)
                self.assertEqual({path.name for path in self.world.top.iterdir()}, self.before)
                self.world.git("reset", "-q", "--hard")

    def test_an_input_archive_that_is_not_what_it_says_even_if_the_output_is_the_same(self):
        for fault, words in (
                ("the package's file was replaced", "system/libc.a: not as the package libc6-dev installed it"),
                ("the installed C library is another version", "does not name the package's version, 2.39-0ubuntu8.12"),
                ("the recipe names another C library", "the linker opened another libc.a than the recipe names"),
                ("the C library changes between the links", "the linker opened another libc.a than the recipe names"),
                ("the C library changes after the link", "the linker opened another libc.a than the recipe names"),
                ("apt offers a newer C library", "libc6-dev 2.39-0ubuntu8.14 is installed, and apt offers 2.39-0ubuntu8.14.1"),
                ("apt offers a newer libgcc", "libgcc-13-dev 13.3.0-6ubuntu2~24.04.2 is installed, and apt offers")):
            with self.subTest(fault):
                self.refused(words, fault=fault)
                self.assertEqual({path.name for path in self.world.top.iterdir()}, self.before)
                self.assertEqual((self.world.checkout / "target/x86_64-unknown-linux-gnu/release/vertex").read_bytes(), EXECUTABLE)
                self.world.write(self.world.top / "system/libc.a", stand_ins.BANNER + "\n")

    def test_another_file_of_the_package_does_not_matter(self):
        self.assertEqual(self.world.candidate(fault="a document of the package is gone").returncode, 0)

    def test_a_checkout_that_is_not_a_clean_commit(self):
        self.world.write(self.world.checkout / "new.txt", "new\n")
        self.refused("the checkout is not a clean commit")
        (self.world.checkout / "new.txt").unlink()
        self.world.write(self.world.checkout / "LICENSE", "changed\n")
        self.refused("the checkout is not a clean commit")
        self.assertFalse(self.world.capped_log.exists())

    def test_an_untracked_file_that_git_is_told_to_hide(self):
        self.world.git("config", "status.showUntrackedFiles", "no")
        self.world.write(self.world.checkout / "new.txt", "new\n")
        self.refused("the checkout is not a clean commit")

    def test_a_licence_text_that_is_not_the_one_on_the_list(self):
        self.world.write(self.world.checkout / "docs/release/licenses/gcc/COPYING3", "another\n")
        self.world.git("commit", "-q", "-a", "-m", "another text")
        self.refused("licenses/gcc/COPYING3: its SHA-256 is not the one on the list")
        self.assertFalse(self.world.capped_log.exists())

    def test_where_it_may_be_made(self):
        self.out.mkdir()
        inside, link = self.world.checkout / "target/out", self.world.top / "link"
        inside.parent.mkdir()
        link.symlink_to(self.world.checkout)
        for case, path, words in (("it is there", self.out, "it is there already"), ("no such parent", self.world.top / "no/out", "is not a directory"),
                                  ("in the checkout", inside, "inside the checkout"), ("in it by a link", link / "out", "inside the checkout")):
            with self.subTest(case):
                self.refused(words, str(path))
        self.assertFalse(self.world.capped_log.exists())
        self.assertEqual(list(self.out.iterdir()), [])

    def test_a_directory_that_appears_meanwhile_is_not_overwritten(self):
        self.refused("", fault="OUT appears during conformance")
        self.assertEqual([path.name for path in self.out.iterdir()], ["mine"])


class Usage(Candidate):
    def test_one_directory_and_nothing_else(self):
        for words in (["", ""], ["--help"], ["-h"], ["a", "b"], [""]):
            with self.subTest(words):
                done = self.world.candidate(*words)
                self.assertEqual((done.returncode, done.stdout), (64, ""))
                self.assertIn("usage: ", done.stderr)

    def test_a_relative_path_is_of_the_callers_directory(self):
        self.assertEqual(self.world.candidate("here", cwd=self.world.top).returncode, 0)
        self.assertTrue((self.world.top / "here/manifest.json").is_file())


class TheRunnersWords(unittest.TestCase):
    """The lines read here are the ones that the real runner prints."""

    def test_the_real_run_py(self):
        script = f"""
import sys, types
sys.path.insert(0, {str(RUN)!r})
import run
passing = types.SimpleNamespace(problems=lambda one: [])
def counts(number):
    return run._run([types.SimpleNamespace(name=str(one), needs=None) for one in range(number)], passing)
first = run._result("conformance fixtures", counts(440), ["a note", "another"], run.PASSED)
run._end(first, run._result("two errors, never counted as conformance", counts(16)), "ab" * 32)
"""
        said = subprocess.run([sys.executable, "-I", "-B", "-c", script], capture_output=True, text=True, check=True).stdout
        import candidate
        read = candidate.conformance(f"sha256: {'ab' * 32} /x/vertex (14 bytes)\n{said}")
        self.assertEqual((read["result"], read["sha256"], read["fixtures"]["passed"], read["two_errors"]["passed"]), ("PASSED", "ab" * 32, 440, 16))
        self.assertTrue(re.search("^conformance fixtures: PASSED; 440 of 440", said, re.M))


if __name__ == "__main__":
    unittest.main()
