"""Tests of the pages for whoever has a release, VERIFY.md and RELINK.md:
their commands as they stand there, on a candidate of stand-ins, with the
files that the release's text says to download. cosign and gh are stand-ins
too, so nothing here asks the network, or shows that a signature holds.
RELINK.md's first way is in test_materials.py, on the real link of this host.
"""

import json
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

import stand_ins  # noqa: E402  (Python runs with -I, which leaves this directory out)

PAGES = HERE.parents[1] / "docs/release"
NAME = "vertex-v0.1.0-x86_64-linux"
SOURCE, INPUTS, GCC = "vertex-v0.1.0-source.tar.gz", "vertex-v0.1.0-link-inputs.tar.xz", "vertex-v0.1.0-gcc-source.tar"
RECIPE = "RUSTUP_TOOLCHAIN=1.100.1 orchestration/release-build.sh\n"
ASKS_CC = ": >none.o && cc -print-file-name=libc.a && cc '-###' none.o 2>&1 | grep -o -e '--sysroot=[^ \"]*'\n"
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

    # Second computation, SC-2: VERIFY.md's list left out the source archive, and RELINK.md did not say to check what it uses.
    def test_each_page_names_the_files_that_its_commands_read(self):
        for page, listed in (("VERIFY.md", r"\A(.*?)\n## "), ("RELINK.md", r"\A(.*?)\n## ")):
            with self.subTest(page):
                text = (PAGES / page).read_text(encoding="utf-8")
                blocks = "".join(re.findall(r"^```sh\n(.*?)^```$", text, re.M | re.S))
                read = set(re.findall(r"[\w.-]+\.(?:tar\.[gx]z|json)|SHA256SUMS(?![\w.])", blocks))
                self.assertIn("SHA256SUMS", read)
                self.assertLessEqual(read, set(re.findall(r"`([\w.-]+)`", re.search(listed, text, re.S)[1])))

    def test_relink_checks_what_it_uses(self):
        names = [GCC, INPUTS, SOURCE, "SHA256SUMS", *sorted(self.world.files)]
        self.download(*names)
        done = self.run_here(commands("RELINK.md", "The files are the ones on the list"))
        self.assertEqual((done.returncode, done.stderr), (0, ""))
        self.assertEqual(sorted(done.stdout.splitlines()), sorted(f"{name}: OK" for name in names if name != "SHA256SUMS"))
        (self.here / INPUTS).write_bytes(b"another\n")
        self.assertNotEqual(self.run_here(commands("RELINK.md", "The files are the ones on the list")).returncode, 0)

    def test_the_commands_of_verify(self):
        self.download(f"{NAME}.tar.gz", "SHA256SUMS", "SHA256SUMS.sigstore.json", "provenance.sigstore.json", "manifest.json")
        done = self.run_here(self.verify())
        self.assertEqual((done.returncode, done.stderr), (0, ""))
        self.assertEqual(done.stdout.splitlines(), [
            "manifest.json: OK", f"{NAME}.tar.gz: OK",
            "manifest.json: OK", f"{NAME}.tar.gz: OK", f"{NAME}/vertex: OK", "0"])
        # Review MT-7: nothing is unpacked before the signature is looked at. MT-13: every word, so that
        # nobody else's repository, workflow or tag passes, and no machine but GitHub's own
        self.assertEqual([" ".join(words) for words in self.asked()], [
            "cosign packed verify-blob --bundle SHA256SUMS.sigstore.json "
            "--certificate-identity https://github.com/CDierolf/vertex/.github/workflows/release.yml@refs/tags/v0.1.0 "
            "--certificate-oidc-issuer https://token.actions.githubusercontent.com SHA256SUMS",
            f"gh unpacked attestation verify {NAME}/vertex --bundle provenance.sigstore.json --repo CDierolf/vertex "
            "--signer-workflow CDierolf/vertex/.github/workflows/release.yml --source-ref refs/tags/v0.1.0 "
            f"--source-digest {self.commit} --deny-self-hosted-runners"])

    def test_without_the_commit_the_last_command_is_not_run_and_the_last_line_is_not_0(self):
        for case, manifest in (("no file", None), ("no commit in it", "{\n}\n")):
            with self.subTest(case):
                self.download(f"{NAME}.tar.gz", "SHA256SUMS", "SHA256SUMS.sigstore.json", "provenance.sigstore.json")
                if manifest:
                    (self.here / "manifest.json").write_text(manifest, encoding="utf-8")
                done = self.run_here(self.verify())
                self.assertEqual(done.stdout.splitlines()[-1], "1")
                self.assertEqual({line[0] for line in self.asked()}, {"cosign"})

    def test_verify_says_what_an_acceptance_counts_for(self):
        """Findings MT-28 to MT-30: it was said to be for the release, which
        nothing ties it to, and then for all that the record says."""
        text = " ".join((PAGES / "VERIFY.md").read_text(encoding="utf-8").split())
        for said in ("An acceptance is tied to three things: what the entry is about, its assessment, and what is said of a fix by glibc", "When one of them changes, it counts no longer", "may have been given for an earlier release"):
            self.assertIn(said, text)

    def test_the_readme_names_the_tasks_that_the_release_waits_for(self):
        """By the release task's own words, for as long as one of them is not done."""
        root = PAGES.parents[1]
        tasks = {one["id"]: one for one in json.loads((root / "orchestration/tasks/board.json").read_text(encoding="utf-8"))["tasks"]}
        names = re.findall(r"VTX-\d+", re.search(r"No release before .*? are done", tasks["VTX-036"]["acceptance"])[0])
        self.assertEqual(len(names), 2)
        if any(tasks.get(name, {}).get("status") != "done" for name in names):
            [line] = re.findall(r"^- two tasks that the release waits for, until the task board has both as done: .*$", (root / "README.md").read_text(encoding="utf-8"), re.M)
            self.assertEqual(re.findall(r"VTX-\d+", line), names)

    # Review MT-2: the source archive is no Git repository, and the recipe stops there.
    def test_building_it_again(self):
        self.download("vertex-v0.1.0-source.tar.gz")
        done = self.run_here(commands("VERIFY.md", "Building it again"))
        self.assertEqual(done.returncode, 0, done.stderr)
        self.assertIn(f"sha-256: {stand_ins.digest(stand_ins.EXECUTABLE)}", done.stdout.splitlines())

    def second_way(self, **changes):
        """Its commands up to the build, in whose place cc is asked which
        libc.a it takes."""
        self.download(SOURCE)
        text = commands("RELINK.md", "From Vertex's source")
        for a, b in {RECIPE: ASKS_CC, "/path/to/your/glibc": str(self.here / "mine"), **changes}.items():
            self.assertEqual(text.count(a), 1, a)
            text = text.replace(a, b)
        return self.run_here(text)

    def test_the_second_way_of_relink_takes_the_changed_library(self):
        """Where `make install` puts it, and where Ubuntu has it."""
        for place, changes in (("usr/lib64", {}), ("usr/lib/x86_64-linux-gnu", {"$G/usr/lib64": "$G/usr/lib/x86_64-linux-gnu"})):
            with self.subTest(place):
                library = self.here / "mine" / place / "libc.a"
                library.parent.mkdir(parents=True)
                library.write_bytes(b"!<arch>\n")
                done = self.second_way(**changes)
                self.assertEqual((done.returncode, done.stderr), (0, ""))
                *libraries, sysroot = done.stdout.splitlines()
                self.assertEqual([pathlib.Path(line).resolve() for line in libraries], [library] * 2)
                # Review MT-16: without it the linker takes this system's own files for the paths in libm.a
                self.assertEqual(sysroot, f"--sysroot={self.here / 'mine'}")
                shutil.rmtree(self.here / "mine")
                shutil.rmtree(self.here / "vertex-v0.1.0")
                shutil.rmtree(self.here / "relink")

    # Second computation, SC-1: with the library elsewhere, cc took the host's own, and the result was the released executable.
    def test_the_second_way_of_relink_stops_without_a_library(self):
        library = self.here / "mine/usr/lib/x86_64-linux-gnu/libc.a"
        library.parent.mkdir(parents=True)
        library.write_bytes(b"!<arch>\n")
        done = self.second_way()
        self.assertNotEqual(done.returncode, 0)
        self.assertEqual(done.stdout, "")
        self.assertIn(f"{self.here}/mine/usr/lib64/libc.a", done.stderr)

    # Review MT-14, and the coordinator's decision to ship what the stricter reading of a licence asks for.
    def test_the_pages_name_gccs_source(self):
        for name in ("RELINK.md", "NOTICE"):
            with self.subTest(name):
                self.assertIn("vertex-v0.1.0-gcc-source.tar" if name == "RELINK.md" else "GCC's complete source", (PAGES / name).read_text(encoding="utf-8"))

    def test_that_it_holds_the_library_is_said_where_people_look_first(self):
        said = "GNU C Library"
        notes = (PAGES / "release-notes.md").read_text(encoding="utf-8")
        for name, text in (("NOTICE", (PAGES / "NOTICE").read_text(encoding="utf-8").partition("\nThe GNU C Library (glibc)\n")[2].partition("\n\n")[0]),
                           ("release-notes.md", notes.partition("\n## ")[0]),
                           ("README.md", (PAGES.parents[1] / "README.md").read_text(encoding="utf-8").partition("\n## License\n")[2])):
            with self.subTest(name):
                self.assertIn(said, text)
                self.assertRegex(" ".join(text.split()), "library and its use are covered by the GNU Lesser General Public License, version 2.1 or")

    def test_the_terms_of_the_parser_that_bison_adds(self):
        """plural.o of glibc. The sentence is Bison's own, from the package bison 3.8.2 of Ubuntu 24.04."""
        notice = " ".join((PAGES / "NOTICE").read_text(encoding="utf-8").split())
        self.assertIn("As a special exception, you may create a larger work that contains part or all of the Bison parser skeleton and distribute that work under "
                      "terms of your choice, so long as that work isn't itself a parser generator using the skeleton or a modified version thereof as a parser skeleton.", notice)

    def test_the_rust_that_the_second_way_needs_is_fixed(self):
        [version] = {json.loads((PAGES / "components.json").read_text(encoding="utf-8"))["toolchain"]}
        page = (PAGES / "RELINK.md").read_text(encoding="utf-8")
        self.assertRegex(page, rf"<https://static\.rust-lang\.org/dist/20\d\d-\d\d-\d\d/rust-{re.escape(version)}-x86_64-unknown-linux-gnu\.tar\.xz> \| `[0-9a-f]{{64}}` \|")

    # Review MT-4: whoever got the archive elsewhere could not find the C library's source from it.
    def test_the_archive_says_where_the_release_is(self):
        for name in ("NOTICE", "RELINK.md"):
            with self.subTest(name):
                self.assertIn("https://github.com/CDierolf/vertex/releases", (PAGES / name).read_text(encoding="utf-8"))


if __name__ == "__main__":
    unittest.main()
