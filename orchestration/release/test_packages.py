"""Tests of what is read from dpkg's and apt's answers: from stand-ins that
print a given answer, and once from this host's own.
"""

import datetime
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
NOW = datetime.datetime(2026, 12, 31, 18, tzinfo=datetime.timezone.utc)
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


STATUS = "        100 /var/lib/dpkg/status\n"
UPDATES, SECURITY, RELEASE = (f"        500 http://archive.example/ubuntu {suite}/main amd64 Packages\n" for suite in ("noble-updates", "noble-security", "noble"))


def policy(candidate, *table):
    """What `apt-cache policy` says; each pair of the table is a version and where it comes from."""
    lines = "".join(f" {'***' if version == LIBC.version else '   '} {version} 500\n{places}" for version, places in table)
    return f"libc6-dev:\n  Installed: {LIBC.version}\n  Candidate: {candidate}\n  Version table:\n{lines}"


class Offered(Answers):
    def setUp(self):
        super().setUp()
        self.lists = self.bin / "lists"
        self.lists.mkdir()
        self.answer("apt-config", f"DIRECTORY='{self.lists}/'\n")
        self.list("noble", "Thu, 25 Apr 2024 15:10:33 UTC")
        self.list("noble-updates", "Thu, 31 Dec 2026 10:59:06 UTC")
        self.list("noble-security", "Thu, 31 Dec 2026  8:41:12 UTC")

    def list(self, suite, date, origin="Ubuntu", name="archive"):
        """The signed file of one suite, as apt keeps it."""
        (self.lists / f"{name}.example_ubuntu_dists_{suite}_InRelease").write_text(
            f"-----BEGIN PGP SIGNED MESSAGE-----\nHash: SHA512\n\nOrigin: {origin}\nLabel: {origin}\nSuite: {suite}\nVersion: 24.04\n"
            f"Codename: noble\nDate: {date}\nSHA256:\n 00 1 main/Date: x\n-----BEGIN PGP SIGNATURE-----\n", encoding="utf-8")

    def of(self, said, status=0):
        self.answer("apt-cache", said, status=status)
        return packages.offered(LIBC, NOW)

    def refused(self, words, said=policy(LIBC.version, (LIBC.version, UPDATES + SECURITY + STATUS))):
        with self.assertRaises(packages.Unknown) as caught:
            self.of(said)
        self.assertIn(words, str(caught.exception))

    def test_the_candidate(self):
        for candidate, *table in (
                (LIBC.version, (LIBC.version, UPDATES + SECURITY + STATUS), ("2.39-0ubuntu8", RELEASE)),
                (LIBC.version, (LIBC.version, SECURITY + STATUS)),
                (LIBC.version, (LIBC.version, RELEASE + STATUS)),
                (LIBC.version, (LIBC.version, STATUS + UPDATES)),
                ("2.39-0ubuntu8.15", ("2.39-0ubuntu8.15", UPDATES), (LIBC.version, SECURITY + STATUS))):
            with self.subTest(candidate, table=table):
                self.assertEqual(self.of(policy(candidate, *table)), candidate)
        phased = policy(LIBC.version, (LIBC.version, UPDATES + STATUS)).replace(" 500\n        500", " 500 (phased 20%)\n        500")
        self.assertIn("phased", phased)
        self.assertEqual(self.of(phased), LIBC.version)

    # Review R136-1, written before the fix: without lists apt names the installed version
    # as its candidate, from dpkg's own file, and every version passed.
    def test_a_version_that_no_repository_offers(self):
        words = "no repository that apt knows offers libc6-dev 2.39-0ubuntu8.14"
        self.refused(words, policy(LIBC.version, (LIBC.version, STATUS)))
        self.refused(words, policy(LIBC.version, (LIBC.version, STATUS), ("2.39-0ubuntu8.12", UPDATES), ("2.39-0ubuntu8", RELEASE)))
        self.refused(words, policy(LIBC.version, ("2.39-0ubuntu8.15", UPDATES), (LIBC.version, STATUS)))
        self.refused(words, policy(LIBC.version))

    def test_lists_that_are_old(self):
        for suite, other in (("noble-updates", "noble-security"), ("noble-security", "noble-updates")):
            for date, fresh in (("Sun, 27 Dec 2026 18:00:00 UTC", True), ("Sun, 27 Dec 2026 17:59:59 UTC", False), ("Sun, 29 Nov 2026 18:00:00 UTC", False),
                                ("Mon, 04 Jan 2027 18:00:00 UTC", True), ("Mon, 04 Jan 2027 18:00:01 UTC", False)):
                with self.subTest(suite, date=date):
                    self.list(suite, date)
                    self.list(other, "Thu, 31 Dec 2026 17:00:00 UTC")
                    if fresh:
                        self.assertEqual(self.of(policy(LIBC.version, (LIBC.version, UPDATES))), LIBC.version)
                    else:
                        self.refused(f"apt's list of {suite} is of ")

    # Review R136-7: around 1 May 2026 nothing was published in one pocket for 74 hours, and in the other for 69.
    def test_a_pocket_that_stood_still_for_as_long_as_any_was_seen_to(self):
        self.list("noble-updates", "Mon, 28 Dec 2026 15:40:00 UTC")
        self.assertEqual(self.of(policy(LIBC.version, (LIBC.version, UPDATES))), LIBC.version)

    def test_an_old_list_may_be_the_newest_there_is(self):
        self.list("noble-updates", "Sun, 27 Dec 2026 17:59:59 UTC")
        self.refused("is of 2026-12-27 17:59 UTC, more than 4 days from now: run `apt-get update --error-on=any`; if the date stays, "
                     "nothing has been published in noble-updates since, and there is no release until something is")

    # Review R136-8: each of these passed.
    def test_a_newer_version_that_apt_is_told_to_leave(self):
        pinned = "        900 http://archive.example/ubuntu noble/main amd64 Packages\n"
        table = policy(LIBC.version, ("2.39-0ubuntu8.15", UPDATES + SECURITY), (LIBC.version, pinned + STATUS), ("2.39-0ubuntu8.9", RELEASE))
        for said in (table, table.replace("  Version table:", f"  Package pin: {LIBC.version}\n  Version table:"),
                     table.replace("8.15 500", "8.15 -1"), table.replace("8.15 500", "8.15 500 (phased 0%)")):
            with self.subTest(said):
                self.assertEqual(self.of(said), "2.39-0ubuntu8.15")
        self.assertEqual(self.of(policy(LIBC.version, (LIBC.version, UPDATES), ("2.39-0ubuntu8.15", UPDATES), ("2.39-0ubuntu8.114", UPDATES),
                                        ("2.39-0ubuntu8.20", UPDATES))), "2.39-0ubuntu8.114")

    def test_an_older_version_that_apt_would_install(self):
        self.assertEqual(self.of(policy("2.39-0ubuntu8", (LIBC.version, STATUS), ("2.39-0ubuntu8", RELEASE))), "2.39-0ubuntu8")

    def test_dpkg_does_not_say_which_version_is_newer(self):
        table = policy(LIBC.version, ("2.39-0ubuntu8.15", UPDATES), (LIBC.version, UPDATES + STATUS))
        for answer in (("", "dpkg: error\n", 2), ("", "", 2), ("", "dpkg: warning: version has bad syntax\n", 1), ("words\n", "", 0)):
            with self.subTest(answer):
                self.answer("dpkg", *answer)
                self.refused("dpkg --compare-versions 2.39-0ubuntu8.15 gt 2.39-0ubuntu8.14 gives status", table)

    def test_a_suite_from_two_places_is_as_new_as_the_newer(self):
        self.list("noble-security", "Sun, 29 Nov 2026 18:00:00 UTC", name="another")
        self.assertEqual(self.of(policy(LIBC.version, (LIBC.version, UPDATES))), LIBC.version)

    def test_a_list_that_is_not_there(self):
        for suite in ("noble-updates", "noble-security"):
            with self.subTest(suite):
                path = self.lists / f"archive.example_ubuntu_dists_{suite}_InRelease"
                text = path.read_text(encoding="utf-8")
                self.list(suite, "Thu, 31 Dec 2026 10:59:06 UTC", origin="Another")
                self.refused(f"apt has no list of {suite}")
                path.unlink()
                self.refused(f"apt has no list of {suite}")
                path.write_text(text, encoding="utf-8")

    def test_a_list_without_a_date(self):
        for date in ("", "yesterday", "31.12.2026"):
            with self.subTest(date):
                self.list("noble-updates", date)
                self.refused("apt has no list of noble-updates")

    def test_a_package_from_a_repository_that_is_not_the_distributions(self):
        self.refused("apt has no list of stable-updates", policy(LIBC.version, (LIBC.version, "        500 https://elsewhere.example/deb stable/main amd64 Packages\n")))

    def test_apt_does_not_say_where_its_lists_are(self):
        for said in ("", "DIRECTORY=''\n", "DIRECTORY='relative/'\n"):
            with self.subTest(said):
                self.answer("apt-config", said)
                self.refused("apt-config")

    def test_every_other_answer_is_none_that_is_known(self):
        good = policy(LIBC.version, (LIBC.version, UPDATES + STATUS))
        self.assertEqual(self.of(good), LIBC.version)
        for case, said, status in (
                ("nothing", "", 0),
                ("no candidate", good.replace("Candidate: 2.39-0ubuntu8.14", "Candidate: (none)"), 0),
                ("two candidates", good.replace("  Version table:", "  Candidate: 2.39-0ubuntu8.15\n  Version table:"), 0),
                ("another version installed", good.replace("Installed: 2.39-0ubuntu8.14", "Installed: 2.39-0ubuntu8.12"), 0),
                ("no installed version", good.replace("  Installed: 2.39-0ubuntu8.14\n", ""), 0),
                ("an error", good, 100)):
            with self.subTest(case):
                self.assertTrue(said != good or status)
                with self.assertRaises(packages.Unknown) as caught:
                    self.of(said, status)
                self.assertIn(f"apt-cache policy libc6-dev gives status {status} and says: ", str(caught.exception))


class ThisHost(unittest.TestCase):
    """The programs themselves answer in the words that are known here."""

    def test_the_c_librarys_package(self):
        archive = subprocess.run(["cc", "-print-file-name=libc.a"], capture_output=True, text=True, check=True).stdout.strip()
        package = packages.owner(os.path.realpath(archive))
        self.assertEqual((package.name, package.source), ("libc6-dev", "glibc"))
        self.assertNotIn(os.path.realpath(archive), packages.altered(package))
        try:  # CI's runner may have no lists, or old ones, and that is said in these words
            said = packages.offered(package)
            self.assertRegex(said, r"\A[0-9][0-9A-Za-z.+~:-]+\Z")
        except packages.Unknown as reason:
            said = str(reason)
            self.assertRegex(said, r"\A(no repository that apt knows offers|apt has no list of|apt's list of) ")
        print(f"apt on this host: {package.name} {package.version}: {said}")
        self.assertIsNone(packages.owner(str(HERE / "packages.py")))


if __name__ == "__main__":
    unittest.main()
