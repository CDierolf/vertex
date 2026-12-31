"""Tests of what is read from dpkg's and apt's answers: from stand-ins that
print a given answer, and once from this host's own.
"""

import os
import pathlib
import subprocess
import sys
import tempfile
import unittest
from unittest import mock

HERE = pathlib.Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))

import packages  # noqa: E402  (Python runs with -I, which leaves this directory out)
from packages import Package  # noqa: E402

LIBC = Package("libc6-dev", "2.39-0ubuntu8.14", "glibc", "2.39-0ubuntu8.14")
PATH = "/usr/lib/x86_64-linux-gnu/libc.a"
FIELDS = "libc6-dev\t2.39-0ubuntu8.14\tglibc\t2.39-0ubuntu8.14\n"


class Answers(unittest.TestCase):
    def setUp(self):
        scratch = tempfile.TemporaryDirectory()
        self.addCleanup(scratch.cleanup)
        self.bin = pathlib.Path(scratch.name)
        patch = mock.patch.dict(os.environ, {"PATH": f"{self.bin}:/usr/bin:/bin"})
        patch.start()
        self.addCleanup(patch.stop)

    def answer(self, program, said="", error="", status=0, only=""):
        """`program` answers this; with `only`, when its first word is that."""
        path = self.bin / program
        rest = path.read_text(encoding="utf-8").removeprefix("#!/bin/sh\n") if only and path.exists() else ""
        body = f"cat <<'OUT'\n{said}OUT\ncat >&2 <<'ERR'\n{error}ERR\nexit {status}\n"
        path.write_text("#!/bin/sh\n" + (f"if [ \"$1\" = {only} ]; then\n{body}fi\n" if only else body) + rest, encoding="utf-8")
        path.chmod(0o755)


class Owner(Answers):
    def of(self, said, error="", status=0, fields=FIELDS, fields_status=0):
        (self.bin / "dpkg-query").unlink(missing_ok=True)
        self.answer("dpkg-query", said, error, status, only="-S")
        self.answer("dpkg-query", fields, status=fields_status, only="-W")
        return packages.owner(PATH)

    def test_the_package_and_its_source(self):
        self.assertEqual(self.of(f"libc6-dev:amd64: {PATH}\n"), LIBC)
        self.assertEqual(self.of(f"libc6-dev: {PATH}\n"), LIBC)

    def test_a_file_of_no_package(self):
        self.assertIsNone(self.of("", f"dpkg-query: no path found matching pattern {PATH}\n", 1))

    def test_every_other_answer_is_none_that_is_known(self):
        for case, arguments in (
                ("two packages", (f"libc6-dev:amd64, musl-dev:amd64: {PATH}\n",)),
                ("two lines", (f"libc6-dev:amd64: {PATH}\nmusl-dev:amd64: {PATH}\n",)),
                ("a diversion", (f"diversion by musl-dev from: {PATH}\n",)),
                ("another path", (f"libc6-dev:amd64: {PATH}.old\n",)),
                ("no words", ("",)),
                ("an error", ("", "dpkg-query: error: the database is locked\n", 2)),
                ("status 1 for another reason", ("", "dpkg-query: something else\n", 1)),
                ("no version", (f"libc6-dev:amd64: {PATH}\n", "", 0, "libc6-dev\t\tglibc\t2.39\n")),
                ("two versions", (f"libc6-dev:amd64: {PATH}\n", "", 0, FIELDS * 2)),
                ("no fields", (f"libc6-dev:amd64: {PATH}\n", "", 0, "", 1))):
            with self.subTest(case), self.assertRaises(packages.Unknown):
                self.of(*arguments)

    def test_without_dpkg(self):
        with mock.patch.dict(os.environ, {"PATH": str(self.bin)}), self.assertRaises(packages.Unknown):
            packages.owner(PATH)


class Altered(Answers):
    def of(self, *answer, **more):
        self.answer("dpkg", *answer, **more)
        return packages.altered(LIBC)

    def test_nothing_is(self):
        self.assertEqual(self.of(), [])

    def test_the_files_that_are(self):
        said = f"??5??????   {PATH}\nmissing     /usr/share/doc/libc6-dev/copyright\n??5?????? c /etc/a file\nmissing   c /etc/b\n"
        for status in (0, 1):  # dpkg's versions differ in it
            with self.subTest(status):
                self.assertEqual(self.of(said, status=status), [PATH, "/usr/share/doc/libc6-dev/copyright", "/etc/a file", "/etc/b"])

    def test_every_other_answer_is_none_that_is_known(self):
        for case, answer in (("an error", ("", "dpkg: error\n", 2)), ("words on standard error", ("", "dpkg: warning\n", 0)),
                             ("status 1 and nothing", ("", "", 1)), ("another line", ("package libc6-dev is broken\n", "", 1))):
            with self.subTest(case), self.assertRaises(packages.Unknown):
                self.of(*answer)


class Offered(Answers):
    def of(self, said, status=0):
        self.answer("apt-cache", said, status=status)
        return packages.offered(LIBC)

    def test_the_candidate(self):
        table = "  Version table:\n *** 2.39-0ubuntu8.14 500\n"
        self.assertEqual(self.of(f"libc6-dev:\n  Installed: 2.39-0ubuntu8.14\n  Candidate: 2.39-0ubuntu8.14\n{table}"), "2.39-0ubuntu8.14")
        self.assertEqual(self.of(f"libc6-dev:\n  Installed: 2.39-0ubuntu8.14\n  Candidate: 2.39-0ubuntu8.15\n{table}"), "2.39-0ubuntu8.15")

    def test_every_other_answer_is_none_that_is_known(self):
        for case, said, status in (
                ("nothing", "", 0),
                ("no candidate", "libc6-dev:\n  Installed: 2.39-0ubuntu8.14\n  Candidate: (none)\n", 0),
                ("another version installed", "libc6-dev:\n  Installed: 2.39-0ubuntu8.12\n  Candidate: 2.39-0ubuntu8.14\n", 0),
                ("no installed version", "libc6-dev:\n  Candidate: 2.39-0ubuntu8.14\n", 0),
                ("an error", "libc6-dev:\n  Installed: 2.39-0ubuntu8.14\n  Candidate: 2.39-0ubuntu8.14\n", 100)):
            with self.subTest(case), self.assertRaises(packages.Unknown):
                self.of(said, status)


class ThisHost(unittest.TestCase):
    """The programs themselves answer in the words that are known here."""

    def test_the_c_librarys_package(self):
        archive = subprocess.run(["cc", "-print-file-name=libc.a"], capture_output=True, text=True, check=True).stdout.strip()
        package = packages.owner(os.path.realpath(archive))
        self.assertEqual((package.name, package.source), ("libc6-dev", "glibc"))
        self.assertNotIn(os.path.realpath(archive), packages.altered(package))
        self.assertRegex(packages.offered(package), r"\A[0-9][0-9A-Za-z.+~:-]+\Z")
        self.assertIsNone(packages.owner(str(HERE / "packages.py")))


if __name__ == "__main__":
    unittest.main()
