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
import tarfile
import tempfile
import unittest

HERE = pathlib.Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))

import components  # noqa: E402  (Python runs with -I, which leaves this directory out)
import materials  # noqa: E402
import recipe  # noqa: E402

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
        for kind, names in (("function", {"not_referred_to": ["regexecc"]}), ("member", {"not_linked": ["regexx.o"]}),
                            ("function", {"not_referred_to": ["regex.o"]}), ("member", {"not_linked": ["regexec"]})):
            entry = {"open": [{**self.entry["open"][2], **names}]}
            [name] = [*names.values()][0]
            with self.subTest(name), self.assertRaises(components.Refused) as caught:
                materials.open_entries(entry, self.directory, self.linker, set())
            self.assertEqual(str(caught.exception), f"CVE-2026-145112: libc.a has no {kind} {name}, and the record does not say so")

    def from_another_machine(self, pack):
        """Writes into the pack what it would hold from a machine that is not
        like this one: the linker's plugin, and the archives that libm.a names,
        have paths that are not there, and only the pack has the archives.
        Review MT-24: with this host's own pack the host's files take the place
        of what the page's words leave out."""
        [script] = self.directory.rglob("libm.a")
        words, text = (self.directory / "response.txt").read_text(encoding="utf-8"), script.read_text(encoding="utf-8")
        archives = re.findall(r"(?<= )/usr/(\S+\.a)", text)
        self.assertEqual((len(archives), words.count("-plugin /usr/")), (2, 1))
        files = {"response.txt": words.replace("-plugin /usr/", "-plugin /nowhere/").encode(), str(script.relative_to(self.directory)): text.replace(" /usr/", " /nowhere/").encode(),
                 **{f"nowhere/{name}": (self.directory / "usr" / name).read_bytes() for name in archives}}
        with tarfile.open(pack, "a") as archive:
            materials.put(archive, self.pack.stem, [(name, data, 0o644) for name, data in files.items()], 0)

    def first_way(self, heading, path):
        """RELINK.md's commands under a heading, as they stand, with this
        host's own libc.a as `yours`, and with one that is not there."""
        page = (ROOT / "docs/release/RELINK.md").read_text(encoding="utf-8")
        [listed] = re.findall(r"^listed\(\) [({]\n.*?^[)}]\n", page, re.M | re.S)
        [text] = re.findall(r"^```sh\n(.*?)^```$", page.partition(f"## {heading}\n")[2].partition("\n## ")[0], re.M | re.S)
        text = listed + text
        here = self.top / heading
        here.mkdir()
        shutil.copy(self.pack, here / f"{self.pack.name}.xz")  # tar looks at what is in it
        self.from_another_machine(here / f"{self.pack.name}.xz")
        (here / "SHA256SUMS").write_text(f"{components.sha256(here / f'{self.pack.name}.xz')}  {self.pack.name}.xz\n", encoding="utf-8")
        [library] = self.directory.rglob("libc.a")
        shutil.copy(library, here / "mine.a")
        for a, b in (("/path/to/your/libc.a", "../mine.a"), ("your-program.vtx", str(ROOT / "examples/factorial.vtx"))):
            self.assertEqual(text.count(a), 1)
            text = text.replace(a, b)

        def run(words):
            return subprocess.run([str(ROOT / "orchestration/capped"), "sh", "-c", words], cwd=here, stdin=subprocess.DEVNULL, capture_output=True, text=True,
                                  env={**os.environ, "PATH": path}, check=False)
        # Review MT-17: without the changed library the link went on, and gave the released executable
        self.assertNotEqual(run(text.replace("../mine.a", "../none.a")).returncode, 0)
        self.assertFalse((here / self.pack.stem / "vertex").exists())
        done = run(text)
        self.assertEqual(done.returncode, 0, done.stdout + done.stderr)
        return here / self.pack.stem / "vertex", done.stdout + done.stderr

    def test_the_first_way_of_relink_needs_a_c_toolchain_alone(self):
        """Nothing of Rust: the linker is GNU ld, and no other directory is on PATH."""
        made, said = self.first_way("From the inputs of the link", "/usr/bin:/bin")
        # The two functions that the page names, and no other warning
        self.assertEqual(sorted(re.findall(r"warning: (.*)$", said, re.M)), [
            f"Using '{name}' in statically linked applications requires at runtime the shared libraries from the glibc version used for linking" for name in ("getaddrinfo", "getpwuid_r")])
        recipe.run(ROOT, "--check", str(made))

    def test_with_the_releases_linker_it_gives_the_released_executable(self):
        made, said = self.first_way("The same file, with the release's own linker", f"{self.linker.parent}:{os.environ['PATH']}")
        self.assertEqual((components.sha256(made), said), (self.said["sha-256"], f"{self.pack.name}.xz: OK\n"))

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
