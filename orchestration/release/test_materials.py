"""Tests of what is asked of the link's inputs, on the real link of this host:
the record's entries hold for it, and stop holding once a linked object calls
what they say nothing calls.
"""

import json
import os
import pathlib
import re
import shutil
import subprocess
import sys
import tempfile
import unittest

HERE = pathlib.Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))

import components  # noqa: E402  (Python runs with -I, which leaves this directory out)
import materials  # noqa: E402

ROOT = HERE.parents[1]
CALLS = """
#include <locale.h>
#include <regex.h>
#include <stddef.h>
int __xpg_strerror_r(int number, char *into, size_t size) {
    regex_t made;
    if (size) into[0] = 0;
    return setlocale(LC_ALL, "") == NULL || regcomp(&made, "a", 0) != number;
}
"""


class TheRealLink(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        scratch = tempfile.TemporaryDirectory()
        cls.addClassCleanup(scratch.cleanup)
        cls.top = pathlib.Path(scratch.name).resolve()
        pack = cls.pack = cls.top / "vertex-v0.1.0-link-inputs.tar"
        cls.said, opened, _ = components.of_release(ROOT, cls.top, components.read()[0], pack)
        cls.linker = materials.linker()
        cls.directory = materials.unpacked(pack, opened, cls.top / "unpacked")
        # The release's version, whatever version this host has
        cls.entry = json.loads(materials.RECORD.read_text(encoding="utf-8"))["versions"][0]

    def test_the_records_entries_hold_for_it(self):
        digest, members = materials.relinked(self.directory, self.linker)
        self.assertEqual(digest, self.said["sha-256"])
        entries = materials.open_entries(self.entry, self.directory, self.linker, members)
        self.assertEqual([one["id"] for one in entries], [one["id"] for one in self.entry["open"]])
        print("open entries on this host: nothing of", ", ".join(one["id"] for one in entries), "is linked or called, with", self.said["C library"])

    def test_a_name_that_this_library_does_not_have_is_refused(self):
        for names in ({"not_referred_to": ["regexecc"]}, {"not_linked": ["regexx.o"]}):
            entry = {"open": [{**self.entry["open"][2], **names}]}
            [name] = [*names.values()][0]
            with self.subTest(name), self.assertRaises(components.Refused) as caught:
                materials.open_entries(entry, self.directory, self.linker, set())
            self.assertEqual(str(caught.exception), f"CVE-2026-145112: libc.a has no {name}, and the record does not say so")

    def test_every_way_to_a_mode_with_a_character_set_is_on_record(self):
        """Review MT-5. glibc's own members open files by a name that is not
        for others, _IO_new_fopen, and with a mode of their own."""
        [entry] = [one for one in self.entry["open"] if one["id"] == "CVE-2026-121757"]
        self.assertLessEqual({"fopen", "fopen64", "freopen", "freopen64", "setmntent"}, set(entry["not_referred_to"]))

    def test_the_first_way_of_relink_gives_the_released_executable(self):
        """Its commands as they stand, with this host's own libc.a as `yours`."""
        page = (ROOT / "docs/release/RELINK.md").read_text(encoding="utf-8").partition("## From the inputs of the link\n")[2].partition("\n## ")[0]
        [text] = re.findall(r"^```sh\n(.*?)^```$", page, re.M | re.S)
        here = self.top / "first way"
        here.mkdir()
        shutil.copy(self.pack, here / f"{self.pack.name}.xz")  # tar looks at what is in it
        [library] = self.directory.rglob("libc.a")
        shutil.copy(library, here / "mine.a")
        for a, b in (("/path/to/your/libc.a", "../mine.a"), ("your-program.vtx", str(ROOT / "examples/factorial.vtx"))):
            self.assertEqual(text.count(a), 1)
            text = text.replace(a, b)
        done = subprocess.run([str(ROOT / "orchestration/capped"), "sh", "-e", "-c", text], cwd=here, stdin=subprocess.DEVNULL, capture_output=True, text=True,
                              env={**os.environ, "PATH": f"{self.linker.parent}:{os.environ['PATH']}"}, check=False)
        self.assertEqual((done.returncode, done.stdout), (0, ""), done.stderr)
        self.assertEqual(components.sha256(here / self.pack.stem / "vertex"), self.said["sha-256"])

    def test_a_linked_object_that_calls_it_is_named(self):
        changed = self.top / "changed"
        shutil.copytree(self.directory, changed)
        (self.top / "calls.c").write_text(CALLS, encoding="utf-8")
        [library] = changed.rglob("libc.a")
        for command in (["cc", "-O2", "-fPIC", "-c", "calls.c", "-o", "xpg-strerror.o"], ["ar", "r", str(library), "xpg-strerror.o"]):
            subprocess.run([str(ROOT / "orchestration/capped"), *command], cwd=self.top, stdin=subprocess.DEVNULL, capture_output=True, check=True)
        digest, members = materials.relinked(changed, self.linker)
        self.assertNotEqual(digest, self.said["sha-256"])
        with self.assertRaises(components.Refused) as caught:
            materials.open_entries(self.entry, changed, self.linker, members)
        said = str(caught.exception).splitlines()
        self.assertIn("CVE-2026-145112: the record says that regex.o is not linked, and it is", said)
        self.assertIn("CVE-2026-121757: the record says that nothing linked refers to setlocale, and this does: libc.a(xpg-strerror.o)", said)


if __name__ == "__main__":
    unittest.main()
