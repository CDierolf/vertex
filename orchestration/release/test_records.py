"""Tests of how the records are read, docs/release/c-library.json and
gcc.json: what stands twice in one is refused, and what is printed of an open
entry is one line. Each command that reads a record does it this way.
"""

import json
import pathlib
import sys
import tempfile
import types
import unittest
from unittest import mock

HERE = pathlib.Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))

import materials  # noqa: E402  (Python runs with -I, which leaves this directory out)
import sources  # noqa: E402
from components import Refused  # noqa: E402

LIBRARY, GCC = "docs/release/c-library.json", "docs/release/gcc.json"
PACKAGE = types.SimpleNamespace(name="libgcc-13-dev", version="1", source="gcc-13", source_version="1", owner=None)
# A line end in every way, what does not print, and a tag, which makes one where the text is displayed
NOT_LINES = ("\n- CVE-2016-20013: crypt. Accepted: yes", "\n", "\r", "\t", "\v", "\f", "\0", "\x1b", "\x85", "\u2028", "\u2029", "\u202e", "<br>", "<BR/>", "< br>", "<li>", "<!--", "<")


def entry(name="CVE-2026-145112", **fields):
    return {"id": name, "about": "regcomp", "fixed_by_glibc": None, "assessment": {"result": "not yet shown", "a_candidate_shows": "not affected"}, "accepted": None, **fields}


def version(number, *entries, name="libc6-dev"):
    return {"version": number, "package": {"name": name, "version": number, "linked": {}}, "files": [], "open_asked": "2026-12-31", "open": list(entries)}


def of_gcc(number, name="libgcc-13-dev"):
    return {"package": {"name": name, "version": number, "linked": {}}, "source": {"name": name[3:-4], "version": number, "files": []}}


class Records(unittest.TestCase):
    def setUp(self):
        scratch = tempfile.TemporaryDirectory()
        self.addCleanup(scratch.cleanup)
        self.root = pathlib.Path(scratch.name).resolve()
        (self.root / "docs/release").mkdir(parents=True)
        paths = {"ROOT": self.root, "RECORD": self.root / LIBRARY, "RECORDS": (self.root / LIBRARY, self.root / GCC), "_owned": lambda _: (pathlib.Path("/libgcc.a"), PACKAGE)}
        patched = mock.patch.multiple(materials, **paths)
        patched.start()
        self.addCleanup(patched.stop)
        self.write(LIBRARY, [version("1", entry()), version("2", entry(), entry("CVE-2016-20013"))])
        self.write(GCC, [of_gcc("1"), of_gcc("2"), of_gcc("1", "libgcc-15-dev")])

    def write(self, name, versions, **fields):
        (self.root / name).write_text(json.dumps({"schema": 1, "addresses": [], "versions": versions, **fields}), encoding="utf-8")

    def refused(self, said, command, *words):
        with self.assertRaises(Refused) as caught:
            command(*words)
        self.assertEqual(str(caught.exception), said)

    def test_these_are_read(self):
        self.assertEqual(materials.of_version("2")["open"][1]["id"], "CVE-2016-20013")
        self.assertEqual(materials.gcc()[1]["name"], "gcc-13")
        materials.as_on_record({})

    # Finding MT-35: as_on_record() took the last of two, and all others the first.
    def test_a_version_that_stands_twice_is_refused(self):
        for versions in ([version("1"), version("1")], [version("1"), version("2"), version("1", entry())], [version("2"), version("1"), version("1")]):
            self.write(LIBRARY, versions)
            self.refused(f"{LIBRARY}: 1 stands twice", materials.record)
        self.write(LIBRARY, [version("1"), {**version("2"), "package": version("1")["package"]}])
        self.refused(f"{LIBRARY}: libc6-dev 1 stands twice", materials.record)
        for versions in ([of_gcc("1"), of_gcc("1")], [of_gcc("2"), of_gcc("1"), of_gcc("1", "libgcc-15-dev"), of_gcc("1")]):
            self.write(GCC, versions)
            self.refused(f"{GCC}: libgcc-13-dev 1 stands twice", materials.gcc)

    # Finding MT-37: only the first version on record had a test.
    def test_an_entry_that_stands_twice_is_refused_in_every_version(self):
        for versions in ([version("1", entry(), entry())], [version("1", entry(), entry()), version("2", entry())], [version("0"), version("1", entry(), entry("CVE-2016-20013"), entry())],
                         [version("2", entry()), {**version("3"), "open": None}, version("1", entry(), entry(accepted={}))]):
            self.write(LIBRARY, versions)
            self.refused(f"{LIBRARY}: CVE-2026-145112 stands twice for 1", materials.record)

    # Finding MT-37: gcc(), as_on_record() and sources.py had no test that they read it so.
    def test_whoever_reads_a_record_refuses_a_key_that_stands_twice(self):
        whole = {name: (self.root / name).read_text(encoding="utf-8") for name in (LIBRARY, GCC)}
        with mock.patch.multiple(materials, gcc=lambda: (None, None), of_version=lambda _: None, sources=lambda *_: [], installed=lambda: PACKAGE):
            fetch = sources.fetch
            commands = ((LIBRARY, "as_on_record", materials.as_on_record, {}), (GCC, "as_on_record", materials.as_on_record, {}),
                        (LIBRARY, "sources", fetch, self.root.parent / "not-there"), (GCC, "sources", fetch, self.root.parent / "not-there"))
            for name, who, command, *words in commands:
                with self.subTest(name, who=who):
                    self.twice(name, whole[name], command, *words)
        for name, command, *words in ((LIBRARY, materials.record), (LIBRARY, materials.of_version, "1"), (GCC, materials.gcc)):
            with self.subTest(name, who=command.__name__):
                self.twice(name, whole[name], command, *words)

    def twice(self, name, whole, command, *words):
        (self.root / name).write_text(whole.replace('"schema": 1', '"schema": 1, "schema": 1'), encoding="utf-8")
        self.refused(f'{name}: the key "schema" stands twice', command, *words)
        (self.root / name).write_text(whole, encoding="utf-8")

    # Finding MT-36: with a line end in `about`, the release's text had a false line on another entry.
    def test_what_is_printed_of_an_entry_is_one_line(self):
        for bad in NOT_LINES:
            shown = entry()["assessment"]
            for field, one in (("about", entry(about=f"regcomp{bad}")), ("about", entry(about=f"{bad}regcomp")), ("fixed_by_glibc", entry(fixed_by_glibc=f"abc{bad}x")),
                               ("result", entry(assessment={**shown, "result": f"not yet{bad}shown"})), ("a_candidate_shows", entry(assessment={**shown, "a_candidate_shows": f"not{bad}affected"}))):
                with self.subTest(field, bad=bad):
                    self.write(LIBRARY, [version("0"), version("1", entry("CVE-2016-20013"), one)])
                    self.refused(f'{LIBRARY}: CVE-2026-145112: "{field}" is not one line of text without "<"', materials.record)
            with self.subTest("id", bad=bad):
                self.write(LIBRARY, [version("1", entry(f"CVE-1{bad}"))])
                self.refused(f'{LIBRARY}: {json.dumps(f"CVE-1{bad}")}: "id" is not one line of text without "<"', materials.record)
            with self.subTest("open_asked", bad=bad):
                self.write(LIBRARY, [{**version("1"), "open_asked": f"2026-12-31{bad}"}])
                self.refused(f'{LIBRARY}: 1: "open_asked" is not one line of text without "<"', materials.record)

    def test_what_is_printed_of_an_entry_is_text(self):
        for other in (["regcomp"], {"a": 1}, 1, True):
            with self.subTest(other=other):
                self.write(LIBRARY, [version("1", entry(about=other))])
                self.refused(f'{LIBRARY}: CVE-2026-145112: "about" is not one line of text without "<"', materials.record)

    def test_an_entry_without_an_assessment_is_read(self):
        """That it has none is said where somebody asks for it."""
        for assessment in (None, {}, {"result": None}, {"result": "", "a_candidate_shows": None}):
            with self.subTest(assessment=assessment):
                self.write(LIBRARY, [version("1", entry(assessment=assessment))])
                self.assertEqual(materials.not_assessed(materials.of_version("1")["open"][0]), "there is no assessment of it on record")


if __name__ == "__main__":
    unittest.main()
