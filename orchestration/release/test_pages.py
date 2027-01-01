"""Tests of the pages for whoever has a release, VERIFY.md and RELINK.md:
their commands as they stand there, on a candidate of stand-ins, with the
files that the release's text says to download. cosign and gh are stand-ins
too, so nothing here asks the network, or shows that a signature holds.
RELINK.md's first way is in test_materials.py, on the real link of this host.
"""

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

PAGES = HERE.parents[1] / "docs/release"
NAME = "vertex-v0.1.0-x86_64-linux"
ASKED = f"""#!/bin/sh
unpacked=packed
[ -d {NAME} ] && unpacked=unpacked
printf '%s ' "${{0##*/}}" "$unpacked" "$@" >>"$WORLD/asked.log"
echo >>"$WORLD/asked.log"
"""


def commands(page, *headings):
    """The commands under these headings of a page, one block after another."""
    parts = re.split(r"^## (.*)\n", (PAGES / page).read_text(encoding="utf-8"), flags=re.M)
    under = dict(zip(parts[1::2], parts[2::2], strict=True))
    return "".join(block for heading in headings for block in re.findall(r"^```sh\n(.*?)^```$", under[heading], re.M | re.S))


class Pages(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        scratch = tempfile.TemporaryDirectory()
        cls.addClassCleanup(scratch.cleanup)
        cls.world = stand_ins.World(scratch.name)
        for name in ("cosign", "gh"):
            cls.world.write(cls.world.top / "bin" / name, ASKED, 0o755)
        done = cls.world.candidate()
        if done.returncode != 0:
            raise AssertionError(done.stderr)
        for name in ("SHA256SUMS.sigstore.json", "provenance.sigstore.json"):
            cls.world.write(cls.world.out / name, "a signature\n")
        cls.commit = cls.world.git("rev-parse", "HEAD")

    def setUp(self):
        scratch = tempfile.TemporaryDirectory()
        self.addCleanup(scratch.cleanup)
        self.here = pathlib.Path(scratch.name).resolve()
        (self.world.top / "asked.log").unlink(missing_ok=True)

    def run_here(self, text, **variables):
        return subprocess.run(["sh", "-c", text], cwd=self.here, env={**self.world.environment, **variables}, stdin=subprocess.DEVNULL,
                              capture_output=True, text=True, timeout=60, check=False)

    def asked(self):
        log = self.world.top / "asked.log"
        return [line.split() for line in log.read_text(encoding="utf-8").splitlines()] if log.exists() else []

    def download(self, *names):
        for name in names:
            (self.here / name).write_bytes((self.world.out / name).read_bytes())

    def named(self, text):
        """The files that a text says to download, but for the archive."""
        return set(re.findall(r"`((?:SHA256SUMS|provenance|manifest)[\w.]*)`", text))

    def verify(self):
        return commands("VERIFY.md", "Who signed the list", "The files are the ones on the list", "Where the executable was built")

    # Review MT-1: the release's text left manifest.json out, and an empty --source-digest is not compared by gh.
    def test_both_texts_name_every_file_that_the_commands_read(self):
        read = set(re.findall(r"(?:SHA256SUMS|provenance|manifest)[\w.]*", self.verify()))
        self.assertEqual(read, {"SHA256SUMS", "SHA256SUMS.sigstore.json", "provenance.sigstore.json", "manifest.json"})
        section = (self.world.out / "release-notes.md").read_text(encoding="utf-8").partition("## Check your download\n")[2].partition("\n## ")[0]
        self.assertEqual(self.named(section), read)
        self.assertEqual(self.named((PAGES / "VERIFY.md").read_text(encoding="utf-8").partition("\n## ")[0]), read)

    def test_the_commands_of_verify(self):
        self.download(f"{NAME}.tar.gz", "SHA256SUMS", "SHA256SUMS.sigstore.json", "provenance.sigstore.json", "manifest.json")
        done = self.run_here(self.verify())
        self.assertEqual((done.returncode, done.stderr), (0, ""))
        self.assertEqual(done.stdout.splitlines(), [
            "manifest.json: OK", f"{NAME}.tar.gz: OK",
            "manifest.json: OK", f"{NAME}.tar.gz: OK", f"{NAME}/vertex: OK", "0"])
        cosign, gh = self.asked()
        # Review MT-7: nothing is unpacked before the signature is looked at
        self.assertEqual(cosign[:3], ["cosign", "packed", "verify-blob"])
        self.assertEqual(cosign[-1], "SHA256SUMS")
        self.assertEqual(gh[:5], ["gh", "unpacked", "attestation", "verify", f"{NAME}/vertex"])
        for option, value in (("--source-digest", self.commit), ("--source-ref", "refs/tags/v0.1.0"), ("--bundle", "provenance.sigstore.json")):
            self.assertEqual(gh[gh.index(option) + 1], value)

    def test_without_the_commit_the_last_command_is_not_run_and_the_last_line_is_not_0(self):
        for case, manifest in (("no file", None), ("no commit in it", "{\n}\n")):
            with self.subTest(case):
                self.download(f"{NAME}.tar.gz", "SHA256SUMS", "SHA256SUMS.sigstore.json", "provenance.sigstore.json")
                if manifest:
                    (self.here / "manifest.json").write_text(manifest, encoding="utf-8")
                done = self.run_here(self.verify())
                self.assertEqual(done.stdout.splitlines()[-1], "1")
                self.assertEqual({line[0] for line in self.asked()}, {"cosign"})

    # Review MT-2: the source archive is no Git repository, and the recipe stops there.
    def test_building_it_again(self):
        self.download("vertex-v0.1.0-source.tar.gz")
        done = self.run_here(commands("VERIFY.md", "Building it again"))
        self.assertEqual(done.returncode, 0, done.stderr)
        self.assertIn(f"sha-256: {stand_ins.digest(stand_ins.EXECUTABLE)}", done.stdout.splitlines())

    def test_the_second_way_of_relink_takes_the_changed_library(self):
        """Up to the build, in whose place cc is asked which libc.a it takes."""
        self.download("vertex-v0.1.0-source.tar.gz")
        library = self.here / "mine/usr/lib/x86_64-linux-gnu/libc.a"
        library.parent.mkdir(parents=True)
        library.write_bytes(b"!<arch>\n")
        text = commands("RELINK.md", "From Vertex's source")
        self.assertEqual(text.count("RUSTUP_TOOLCHAIN=1.100.1 orchestration/release-build.sh\n"), 1)
        done = self.run_here(text.replace("RUSTUP_TOOLCHAIN=1.100.1 orchestration/release-build.sh\n", "cc -print-file-name=libc.a\n"), G=str(self.here / "mine"))
        self.assertEqual((done.returncode, done.stderr), (0, ""))
        self.assertEqual(pathlib.Path(done.stdout.strip()).resolve(), library)

    # Review MT-4: whoever got the archive elsewhere could not find the C library's source from it.
    def test_the_archive_says_where_the_release_is(self):
        for name in ("NOTICE", "RELINK.md"):
            with self.subTest(name):
                self.assertIn("https://github.com/CDierolf/vertex/releases", (PAGES / name).read_text(encoding="utf-8"))


if __name__ == "__main__":
    unittest.main()
