"""Tests of the command that makes a release candidate, on stand-ins: what a
candidate is, and everything that keeps one from coming to exist.
"""

import gzip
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

import stand_ins  # noqa: E402  (Python runs with -I, which leaves this directory out)
from stand_ins import EXECUTABLE, digest  # noqa: E402

NAME = "vertex-v0.1.0-x86_64-linux"
SOURCE, INPUTS, GCC = "vertex-v0.1.0-source.tar.gz", "vertex-v0.1.0-link-inputs.tar.xz", "vertex-v0.1.0-gcc-source.tar"
TEXTS = ["licenses-gcc-COPYING3", "licenses-glibc-COPYING.LIB", "licenses-glibc-LICENSES-2.39"]
RUN = HERE.parents[1] / "tests/conformance"


class Candidate(unittest.TestCase):
    def setUp(self):
        scratch = tempfile.TemporaryDirectory()
        self.addCleanup(scratch.cleanup)
        self.world = stand_ins.World(scratch.name)
        self.out = self.world.out
        self.before = {path.name for path in self.world.top.iterdir()} | {"capped.log", "left.log"}


class Made(Candidate):
    def setUp(self):
        super().setUp()
        done = self.world.candidate()
        self.assertEqual((done.returncode, done.stderr), (0, ""))
        self.said = done.stdout

    def test_its_files(self):
        self.assertEqual(sorted(path.name for path in self.out.iterdir()), [
            "NOTICE", "SHA256SUMS", "conformance.log", *sorted(self.world.files), *TEXTS, "manifest.json", "release-notes.md", GCC, INPUTS, SOURCE, f"{NAME}.tar.gz"])
        # GitHub gives a file whose name has any other character another name, and the sums hold for none of that name
        self.assertEqual([path.name for path in self.out.iterdir() if not re.fullmatch(r"[A-Za-z0-9][A-Za-z0-9._-]*", path.name)], [])
        self.assertEqual({path.stat().st_mode & 0o777 for path in self.out.iterdir()}, {0o644})
        self.assertEqual(self.out.stat().st_mode & 0o777, 0o755)
        self.assertEqual({path.name for path in self.world.top.iterdir()}, self.before | {"out"})

    def test_the_archive(self):
        with tarfile.open(self.out / f"{NAME}.tar.gz") as archive:
            entries = archive.getmembers()
            read = {entry.name.removeprefix(f"{NAME}/"): archive.extractfile(entry).read() for entry in entries}
        self.assertEqual(sorted(read), ["LICENSE", "NOTICE", "RELINK.md", "VERIFY.md", "components.txt", "licenses/gcc/COPYING3", "licenses/glibc/COPYING.LIB",
                                        "licenses/glibc/LICENSES-2.39", "vertex"])
        self.assertEqual((read["vertex"], read["LICENSE"], read["NOTICE"]), (EXECUTABLE, b"the licence\n", b"the notice\n"))
        self.assertEqual({(entry.name == f"{NAME}/vertex", entry.mode) for entry in entries}, {(True, 0o755), (False, 0o644)})
        self.assertEqual({(entry.uid, entry.gid, entry.uname, entry.gname, entry.mtime) for entry in entries}, {(0, 0, "", "", 1798718400)})
        words = read["components.txt"].decode()
        for part in ("Vertex 0.1.0", self.world.git("rev-parse", "HEAD"), "glibc 2.39-0ubuntu8.14", "GCC's runtime files 13.3.0-6ubuntu2~24.04.2",
                     digest((self.world.top / "system/libc.a").read_bytes()), "source package glibc 2.39-0ubuntu8.14",
                     *(name for name in read if name.startswith("licenses/"))):
            self.assertIn(part, words)

    def named(self, name):
        data = (self.out / name).read_bytes()
        return {"file": name, "sha256": digest(data), "bytes": len(data)}

    def test_the_c_librarys_sources_are_unchanged(self):
        self.assertEqual({name: (self.out / name).read_bytes() for name in self.world.files}, self.world.files)

    def test_the_source_of_vertex_is_the_commits(self):
        with tarfile.open(self.out / SOURCE) as archive:
            read = {entry.name: archive.extractfile(entry).read() for entry in archive.getmembers() if entry.isfile()}
        listed = self.world.git("ls-tree", "-r", "--name-only", "HEAD").splitlines()
        self.assertEqual(read, {f"vertex-v0.1.0/{name}": (self.world.checkout / name).read_bytes() for name in listed})

    def test_the_links_inputs_are_a_directory_of_their_own(self):
        with tarfile.open(self.out / INPUTS, "r:xz") as archive:
            read = {entry.name: archive.extractfile(entry).read() for entry in archive.getmembers()}
        system = self.world.top / "system"
        self.assertEqual(read.pop("vertex-v0.1.0-link-inputs/response.txt").decode().split(), [f"{system}/{name}"[1:] for name in ("libc.a", "libgcc.a")])
        for name in ("libc.a", "libgcc.a"):
            self.assertEqual(read.pop(f"vertex-v0.1.0-link-inputs{system / name}"), (system / name).read_bytes())
        # Review MT-14: whoever has this file alone has the terms of what is in it
        with tarfile.open(self.out / f"{NAME}.tar.gz") as archive:
            papers = {entry.name.partition("/")[2]: archive.extractfile(entry).read() for entry in archive.getmembers()}
        del papers["vertex"]
        self.assertEqual(read, {f"vertex-v0.1.0-link-inputs/{name}": data for name, data in papers.items()})

    # Review MT-14: GCC's files lie unlinked in the link's inputs, and nothing said where their source is.
    def test_gccs_source_is_whole_and_unchanged(self):
        with tarfile.open(self.out / GCC, "r:") as archive:
            entries = archive.getmembers()
            read = {entry.name: archive.extractfile(entry).read() for entry in entries}
        self.assertEqual(read, {f"vertex-v0.1.0-gcc-source/{name}": data for name, data in self.world.gcc_files.items()})
        self.assertEqual({(entry.mode, entry.uid, entry.gid, entry.uname, entry.gname, entry.mtime) for entry in entries}, {(0o644, 0, 0, "", "", 1798718400)})

    def test_the_notice_and_the_texts_beside_the_links_inputs(self):
        """Those of each component that is there unlinked from a package, as the archive has them."""
        with tarfile.open(self.out / f"{NAME}.tar.gz") as archive:
            for name in ("NOTICE", *TEXTS):
                inside = name.replace("licenses-", "licenses/", 1).replace("glibc-", "glibc/", 1).replace("gcc-", "gcc/", 1)
                self.assertEqual((self.out / name).read_bytes(), archive.extractfile(f"{NAME}/{inside}").read())

    def test_the_manifest(self):
        archive = (self.out / f"{NAME}.tar.gz").read_bytes()
        libc = digest((self.world.top / "system/libc.a").read_bytes())
        glibc = {"version": "2.39-0ubuntu8.14", "source": "glibc", "source_version": "2.39-0ubuntu8.14"}
        gcc = {"version": "13.3.0-6ubuntu2~24.04.2", "source": "gcc-13", "source_version": "13.3.0-6ubuntu2~24.04.2"}
        manifest = json.loads((self.out / "manifest.json").read_text(encoding="utf-8"))
        self.assertRegex(manifest["conformance"].pop("date"), r"\A20\d\d-\d\d-\d\d, \d\d:\d\d UTC\Z")
        host = manifest.pop("host")
        self.assertEqual((sorted(host), host["execution"], host["kernel"]), (["cpu", "execution", "kernel", "os"], "native, bare", os.uname().release))
        self.assertEqual(manifest, {
            "schema": 1,
            "version": "0.1.0",
            "commit": self.world.git("rev-parse", "HEAD"),
            "executable": {"file": f"{NAME}/vertex", "sha256": digest(EXECUTABLE), "bytes": len(EXECUTABLE),
                           "protection": {"writable_and_executable_segments": 0, "executable_stack": False}},
            "archive": {"file": f"{NAME}.tar.gz", "sha256": digest(archive), "bytes": len(archive)},
            "toolchain": {"rustc": "rustc 1.100.1 (stand-in)", "cargo": "cargo 1.100.1 (stand-in)",
                          "linker": "Linker: LLD 23.1.5 (stand-in)", "flags": "stand-in flags"},
            "c_library": {"package": "libc6-dev", **glibc, "banner": stand_ins.BANNER, "sha256": libc,
                          "source_files": [self.named(name) for name in self.world.files],
                          "open_asked": "2026-12-31", "open": [{"id": "CVE-2026-145112", "about": "regcomp", "fixed_by_glibc": "abc, on a day", "assessment": "not affected",
                                                                   "shown": {"not_linked": ["regex.o"], "not_referred_to": ["regcomp", "regexec"], "not_in_libc_a": []}, "accepted": None}]},
            "gcc": {"package": "libgcc-13-dev", **gcc, "source_files": stand_ins.on_record(self.world.gcc_files)},
            "gcc_source": self.named(GCC),
            "source": self.named(SOURCE),
            "link_inputs": self.named(INPUTS),
            "packages": [{"name": "libc6-dev", **glibc}, {"name": "libgcc-13-dev", **gcc}],
            "components": [{"name": "Vertex", "version": "0.1.0", "licence": "MIT"},
                           {"name": "glibc", "version": "2.39-0ubuntu8.14", "licence": "LGPL-2.1-or-later"},
                           {"name": "GCC's runtime files", "version": "13.3.0-6ubuntu2~24.04.2", "licence": "GPL-3.0-or-later"}],
            "conformance": {"result": "PASSED", "sha256": digest(EXECUTABLE),
                            "fixtures": {"total": 440, "ran": 440, "passed": 440, "failed": 0, "skipped": 0},
                            "two_errors": {"total": 16, "ran": 16, "passed": 16, "failed": 0, "skipped": 0}}})

    def test_the_releases_text(self):
        """The real text, docs/release/release-notes.md, with every field filled."""
        text = (self.out / "release-notes.md").read_text(encoding="utf-8")
        self.assertNotRegex(text, r"\{\{|\}\}")
        for part in ("# Vertex v0.1.0\n", f"cd {NAME} &&\n", f"{digest(EXECUTABLE)}\n", "| 440 run, 440 passed, 0 failed, 0 skipped |",
                     "| native, bare |", "| The executable `vertex` itself is read for the same two properties | Yes |", "libc6-dev 2.39-0ubuntu8.14", "had no fix from Ubuntu on 2026-12-31.", "\n- CVE-2026-145112: regcomp. glibc has fixed it, and Ubuntu has not taken the fix over. Assessment: not affected. Accepted: no\n",
                     f"| `{GCC}` |", f"source package gcc-13 {stand_ins.LIBGCC}", "| `NOTICE`",
                     f"`{INPUTS}`", f"`{SOURCE}`", self.world.git("rev-parse", "HEAD")):
            self.assertIn(part, text)

    def test_a_run_under_a_hypervisor_names_it(self):
        again = self.world.top / "again"
        self.assertEqual(self.world.candidate(str(again), str(self.world.sources), fault="a hypervisor").returncode, 0)
        self.assertIn("| native, under a hypervisor of the same ISA (microsoft) |", (again / "release-notes.md").read_text(encoding="utf-8"))

    def test_the_sums_hold_for_whoever_unpacks_it(self):
        subprocess.run(["tar", "-xzf", f"{NAME}.tar.gz"], cwd=self.out, check=True)
        done = subprocess.run(["sha256sum", "--check", "--strict", "SHA256SUMS"], cwd=self.out, capture_output=True, text=True, check=False)
        self.assertEqual((done.returncode, done.stdout.splitlines()), (0, [
            "NOTICE: OK", "conformance.log: OK", *(f"{name}: OK" for name in (*sorted(self.world.files), *TEXTS)), "manifest.json: OK",
            "release-notes.md: OK", f"{GCC}: OK", f"{INPUTS}: OK", f"{SOURCE}: OK", f"{NAME}.tar.gz: OK", f"{NAME}/vertex: OK"]))

    def test_what_was_built_ran_under_limits_and_in_this_order(self):
        steps = [line.split() for line in self.world.capped_log.read_text(encoding="utf-8").splitlines()]
        self.assertEqual([step[0] if len(step) == 1 else step[1] for step in steps[:6]], [
            "release-build.sh", "release-build.sh", "@response.txt", "@response.txt", "--check", "--test"])
        self.assertEqual([step[2] for step in steps[2:4]], ["--trace", "-o"])
        for step in steps[4:6]:
            self.assertTrue(step[2].endswith(f"/unpacked/{NAME}/vertex"), step)
        self.assertRegex(steps[6][0], "python3")
        self.assertEqual(len(steps), 7)

    def test_conformance_ran_on_the_file_from_the_archive(self):
        log = (self.out / "conformance.log").read_text(encoding="utf-8").splitlines()
        self.assertRegex(log[0], rf"\Asha256: {digest(EXECUTABLE)} /.*/unpacked/{NAME}/vertex \({len(EXECUTABLE)} bytes\)\Z")
        self.assertTrue(log[-1].startswith("result: PASSED; "))

    def test_it_says_what_it_made(self):
        self.assertEqual(self.said.splitlines()[-2:], [f"sha-256: {digest(EXECUTABLE)}", f"candidate: {self.out}"])

    # Review R136-3: a text was checked before the build and read again after it.
    def test_the_texts_in_the_archive_are_the_ones_that_were_checked(self):
        again = self.world.top / "again"
        done = self.world.candidate(str(again), str(self.world.sources), fault="texts change during the build, and back")
        self.assertEqual(done.returncode, 0, done.stderr)
        for name in (f"{NAME}.tar.gz", SOURCE):
            self.assertEqual((again / name).read_bytes(), (self.out / name).read_bytes(), name)

    def test_the_same_commit_gives_the_same_archive(self):
        again = self.world.top / "again"
        self.assertEqual(self.world.candidate(str(again), str(self.world.sources)).returncode, 0)
        for name in (f"{NAME}.tar.gz", SOURCE, INPUTS):
            self.assertEqual((again / name).read_bytes(), (self.out / name).read_bytes(), name)
        self.assertEqual(gzip.open(again / f"{NAME}.tar.gz").read(5), b"verte")

    def test_a_setting_of_git_for_the_modes_in_an_archive(self):
        again = self.world.top / "again"
        self.world.git("config", "tar.umask", "0077")
        self.assertEqual(self.world.candidate(str(again), str(self.world.sources)).returncode, 0)
        self.assertEqual((again / SOURCE).read_bytes(), (self.out / SOURCE).read_bytes())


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
                ("the linker writes no pack", "the linker wrote no pack of its inputs"),
                ("the pack lacks a file", "system/libgcc.a: the pack of the link's inputs does not hold it as the linker opened it"),
                ("the pack holds another C library", "system/libc.a: the pack of the link's inputs does not hold it as the linker opened it"),
                ("the pack does not link", "cannot open an input"),
                ("the linker names no member", "names no member of libc.a"),
                ("the pack gives another file", "linked from the pack of its inputs, the executable is another file"),
                ("the link takes a member with an open entry", "CVE-2026-145112: the record says that regex.o is not linked, and it is"),
                ("a function with an open entry is called",
                 "CVE-2026-145112: the record says that nothing linked refers to regexec, and this does: libgcc.a(one.o), main.o"),
                ("the linker does not say what refers to a symbol", "the linker does not say what refers to __libc_start_main"),
                ("the C library lacks a function on record", "CVE-2026-145112: libc.a has no function regexec, and the record does not say so"),
                ("the C library lacks a member on record", "CVE-2026-145112: libc.a has no member regex.o, and the record does not say so"),
                ("the C library's members cannot be listed", "file format not recognized"),
                ("an emulator", "how this machine runs cannot be said"),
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

    # Review MT-3: the linker says nothing of a name it does not know, so a misspelt one switched its check off.
    def test_a_name_on_record_that_the_c_library_does_not_have(self):
        def names(linked, referred, absent):
            self.world.change_record(lambda record: record["versions"][0]["open"][0].update(
                not_linked=linked, not_referred_to=referred, not_in_libc_a=absent, assessment={"result": "some doubt", "a_candidate_shows": None}))
        for linked, referred, absent, words in (
                (["regex.o"], ["regexecc"], [], "libc.a has no function regexecc, and the record does not say so"),
                (["regexx.o"], ["regexec"], [], "libc.a has no member regexx.o, and the record does not say so"),
                (["regex.o", "regexec"], [], [], "libc.a has no member regexec, and the record does not say so"),
                ([], ["regexec", "regex.o"], [], "libc.a has no function regex.o, and the record does not say so"),
                (["regex.o", "regexec"], [], ["regexec"], "the record says that libc.a has no regexec, and it has"),
                ([], ["regexec", "regex.o"], ["regex.o"], "the record says that libc.a has no regex.o, and it has"),
                (["regex.o"], ["regexec"], ["regexec"], "the record says that libc.a has no regexec, and it has"),
                (["regex.o"], ["regexec"], ["regex.o"], "the record says that libc.a has no regex.o, and it has"),
                (["regex.o"], ["regexec"], ["crypt"], "not_in_libc_a has crypt, and neither of the two lists has it")):
            with self.subTest(words):
                names(linked, referred, absent)
                self.refused(f"CVE-2026-145112: {words}")
        names(["regex.o", "sha256-crypt.o"], ["regexec", "crypt"], ["sha256-crypt.o", "crypt"])
        # An acceptance is handed on in its own words and with its day, and the assessment stays what it was
        # Findings CW-14 and MT-25: and no longer, once a candidate says something else of it than when it was given
        words = "CVE-2026-145112 is accepted, by the owner (2027-01-02)"
        for change, result, words, said in (
                (lambda one: one.update(accepted=stand_ins.accepted(one)), "some doubt", words, words),
                (lambda one: one["assessment"].update(a_candidate_shows="reachable"), "reachable", None, "no")):
            self.world.change_record(lambda record: change(record["versions"][0]["open"][0]))
            out = self.world.top / f"accepted-{result}"
            self.assertEqual(self.world.candidate(str(out), str(self.world.sources)).returncode, 0)
            [entry] = json.loads((out / "manifest.json").read_text(encoding="utf-8"))["c_library"]["open"]
            self.assertEqual((entry["assessment"], entry["accepted"]), (result, words))
            self.assertIn(f" Assessment: {result}. Accepted: {said}\n", (out / "release-notes.md").read_text(encoding="utf-8"))

    def test_what_stands_twice_in_the_record_is_refused(self):
        for _, said in self.world.twice():
            with self.subTest(said):
                self.refused(f"candidate: refused: docs/release/c-library.json: {said}\n")
        self.world.change_record(lambda record: record["versions"].append(record["versions"][0]), "gcc.json")
        self.refused(f"candidate: refused: docs/release/gcc.json: libgcc-13-dev {stand_ins.LIBGCC} stands twice\n")

    def test_an_executable_with_too_few_protections_never_runs(self):
        for fault, words in (("the executable has writable code", "segment 0 can be both written and executed"),
                             ("the executable has an executable stack", "it has no PT_GNU_STACK, or several, or one that makes the stack executable"),
                             ("the executable says nothing of its stack", "it has no PT_GNU_STACK, or several, or one that makes the stack executable"),
                             ("the executable is cut short", "segment 0 goes past the end of the file")):
            with self.subTest(fault):
                self.world.capped_log.unlink(missing_ok=True)
                self.refused(f"the executable from the archive: {words}", fault=fault)
                self.assertNotRegex(self.world.capped_log.read_text(encoding="utf-8"), "--check|--test|run.py")
                self.assertEqual({path.name for path in self.world.top.iterdir()}, self.before)

    def test_an_input_archive_that_is_not_what_it_says_even_if_the_output_is_the_same(self):
        for fault, words in (
                ("the package's file was replaced", "system/libc.a: not as the package libc6-dev installed it"),
                ("libgcc's file was replaced", "system/libgcc.a: not as the package libgcc-13-dev installed it"),
                ("the installed C library is another version", "has no record of glibc 2.39-0ubuntu8.12"),
                ("libc.a is of another package", "system/libc.a is not of the package libc6-dev: Package(name='zlib1g-dev'"),
                ("libc.a is of no package", "system/libc.a is not of the package libc6-dev: None"),
                ("apt has no lists", "no repository that apt knows offers libc6-dev 2.39-0ubuntu8.14"),
                ("the recipe names another C library", "the linker opened another libc.a than the recipe names"),
                ("the C library changes between the links", "the linker opened another libc.a than the recipe names"),
                ("the C library changes after the link", "the linker opened another libc.a than the recipe names"),
                ("apt offers a newer C library", "libc6-dev 2.39-0ubuntu8.14 is installed, and a repository offers 2.39-0ubuntu8.14.1"),
                ("apt offers a newer libgcc", "libgcc-13-dev 13.3.0-6ubuntu2~24.04.2 is installed, and a repository offers"),
                ("apt is told to leave a newer C library", "libc6-dev 2.39-0ubuntu8.14 is installed, and a repository offers 2.39-0ubuntu8.15")):
            with self.subTest(fault):
                self.refused(words, fault=fault)
                self.assertEqual({path.name for path in self.world.top.iterdir()}, self.before)
                self.assertEqual((self.world.checkout / "target/x86_64-unknown-linux-gnu/release/vertex").read_bytes(), EXECUTABLE)
                self.world.write(self.world.top / "system/libc.a", stand_ins.BANNER + "\n")

    def test_an_assessment_that_does_not_hold(self):
        """ChatGPT's decision: none blocks, and only the exact candidate shows `not affected`."""
        for assessment, words in (
                (None, "there is no assessment of it on record"),
                ({"result": "", "a_candidate_shows": "not affected"}, "there is no assessment of it on record"),
                ({"result": "not affected", "a_candidate_shows": None}, "the record calls it not affected, and only a candidate can show that")):
            with self.subTest(words, assessment=assessment):
                self.world.change_record(lambda record: record["versions"][0]["open"][0].update(assessment=assessment))
                self.refused(f"CVE-2026-145112: {words}")
        shows = {"result": "not yet shown", "a_candidate_shows": "not affected"}
        for lists in ({"not_linked": []}, {"not_referred_to": []}):
            with self.subTest(lists):
                self.setUp()
                self.world.change_record(lambda record: record["versions"][0]["open"][0].update(assessment=shows, **lists))
                self.refused("CVE-2026-145112: a candidate is to show that it is not affected, and the record does not name both members and functions")

    def test_an_assessment_that_a_candidate_does_not_change(self):
        words = "no reachable path demonstrated; uncertainty remains"
        self.world.change_record(lambda record: record["versions"][0]["open"][0].update(assessment={"result": words, "a_candidate_shows": None}))
        done = self.world.candidate()
        self.assertEqual(done.returncode, 0, done.stderr)
        self.assertEqual(json.loads((self.out / "manifest.json").read_text(encoding="utf-8"))["c_library"]["open"][0]["assessment"], words)
        text = (self.out / "release-notes.md").read_text(encoding="utf-8")
        self.assertIn(f"Assessment: {words}. Accepted: no\n", text)
        self.assertNotIn("not affected", text)

    def test_a_libgcc_that_is_replaced_by_another_one_on_record(self):
        newer = "13.3.0-6ubuntu2~24.04.3"
        self.world.change_record(lambda record: record["versions"].append(
            {"package": {**record["versions"][0]["package"], "version": newer}, "source": {**record["versions"][0]["source"], "version": newer}}), "gcc.json")
        self.refused(f"GCC's files are of libgcc-13-dev {newer}, and cc named the libgcc.a of libgcc-13-dev {stand_ins.LIBGCC} at the start", fault="the libgcc is another one by the time of the build")

    # Review MT-20: a candidate came to exist, with gcc-15's source beside the files of gcc-13.
    def test_a_libgcc_of_another_package_than_cc_named(self):
        """Both packages are on record, each with its source, and SOURCES is the named one's."""
        name, version = "gcc-15", "15.2.0-16ubuntu1"
        files = stand_ins.described(name, version, {"gcc-15_15.2.0.orig.tar.gz": b"another gcc's source\n", f"gcc-15_{version}.debian.tar.xz": b"its patches\n"})
        for file in self.world.gcc_files:
            (self.world.sources / file).unlink()
        for file, data in files.items():
            (self.world.sources / file).write_bytes(data)
        self.world.write(self.world.top / "system/libgcc-15.a", "another libgcc\n")
        self.world.change_record(lambda record: record["versions"].append(
            {"package": {"name": "libgcc-15-dev", "version": version, "sha256": "0" * 64, "linked": {"libgcc.a": digest(b"another libgcc\n")}},
             "source": {"name": name, "version": version, "files": stand_ins.on_record(files)}}), "gcc.json")
        self.refused(f"GCC's files are of libgcc-13-dev {stand_ins.LIBGCC}, and cc named the libgcc.a of libgcc-15-dev {version} at the start",
                     fault="cc names another GCC's libgcc than it links")

    def test_gccs_sources_that_are_not_those_on_record(self):
        self.refused("gcc-13_13.3.0.orig.tar.gz: its SHA-256 is not the one on record", fault="GCC's sources change during the build")
        self.assertEqual({path.name for path in self.world.top.iterdir()}, self.before)
        (self.world.sources / "gcc-13_13.3.0.orig.tar.gz").unlink()
        self.world.capped_log.unlink()
        self.refused("gcc-13_13.3.0.orig.tar.gz: it is not there")
        self.assertFalse(self.world.capped_log.exists())

    def test_the_links_inputs_have_a_name_of_ours_already(self):
        self.refused("vertex-v0.1.0-link-inputs/NOTICE: it is in the link's inputs already", fault="the pack holds a NOTICE")

    def test_gccs_source_on_record_is_another_packages(self):
        self.world.change_record(lambda record: record["versions"][0]["source"].update(version="13.3.0-6ubuntu2~24.04.1"), "gcc.json")
        self.refused("gcc.json has the source gcc-13 13.3.0-6ubuntu2~24.04.1, and libgcc-13-dev is built from gcc-13 13.3.0-6ubuntu2~24.04.2")

    # Review R136-8: dpkg and apt say the same of a package under these names from anybody's repository.
    def test_a_file_of_a_package_that_is_not_the_one_on_record(self):
        libc, libgcc = "system/libc.a, of the package libc6-dev 2.39-0ubuntu8.14: ", "system/libgcc.a, of the package libgcc-13-dev 13.3.0-6ubuntu2~24.04."
        other, unknown = "its SHA-256 is not the one on record, and is ", "no record has its SHA-256"
        for case, words, fault, change in (
                ("a foreign libgcc under the right name and version", [f"{libgcc}2: {other}{digest(b'foreign')}"], "",
                 lambda: self.world.write(self.world.top / "system/libgcc.a", "foreign")),
                ("another libc.a", [libc + other], "", lambda: self.linked("c-library.json", {"libc.a": "0" * 64})),
                ("an old libgcc, and no list has a newer one", ["docs/release/gcc.json has no record of libgcc-13-dev 13.3.0-6ubuntu2~24.04.1"], "the installed libgcc is an old version", lambda: None),
                ("libgcc.a without a digest", [f"{libgcc}2: {unknown}"], "", lambda: self.linked("gcc.json", {"libgcc_eh.a": "0" * 64})),
                ("another file of the package in its place", [f"{libgcc}2: {other}"], "",
                 lambda: self.linked("gcc.json", {"libgcc.a": "0" * 64, "libgcc_eh.a": digest(b"libgcc\n")})),
                ("the digest is another package's", ["docs/release/gcc.json has no record of libgcc-13-dev 13.3.0-6ubuntu2~24.04.2"], "",
                 lambda: self.world.change_record(lambda record: record["versions"][0]["package"].update(name="libgcc-15-dev"), "gcc.json")),
                ("a file beside libc.a without one", [f"system/crti.o, of the package libc6-dev 2.39-0ubuntu8.14: {unknown}"], "the linker opens a start file too", lambda: None),
                ("each is named", [libc + other, f"{libgcc}2: {unknown}"], "", lambda: [self.linked(name, {"libc.a": "0" * 64}) for name in ("c-library.json", "gcc.json")])):
            with self.subTest(case):
                self.setUp()
                change()
                said = self.refused(words[0], fault=fault).stderr
                self.assertEqual([word for word in words if word not in said], [])

    def linked(self, name, digests):
        """Commits a record with these digests for the first package in it."""
        self.world.change_record(lambda record: record["versions"][0]["package"].update(linked=digests), name)

    def test_versions_that_come_after_others_on_record(self):
        older = {"sha256": "0" * 64, "linked": {"libc.a": "0" * 64, "libgcc.a": "0" * 64}}
        for name, version in (("c-library.json", "2.39-0ubuntu8.12"), ("gcc.json", "13.3.0-6ubuntu2~24.04.1")):
            self.world.change_record(lambda record: record["versions"].insert(
                0, {**record["versions"][0], "version": version, "package": {**record["versions"][0]["package"], **older, "version": version}}), name)
        done = self.world.candidate()
        self.assertEqual(done.returncode, 0, done.stderr)

    def test_a_c_library_that_is_replaced_by_another_one_on_record(self):
        """Its files are on record. The source files and the open entries are the first one's."""
        newer = digest(f"{stand_ins.BANNER}\n".replace("ubuntu8.14", "ubuntu8.15").encode())
        package = {"name": "libc6-dev", "version": "2.39-0ubuntu8.15", "sha256": "0" * 64, "linked": {"libc.a": newer}}
        self.world.change_record(lambda record: record["versions"].append({**record["versions"][0], "version": package["version"], "package": package}))
        self.refused("libc.a is of glibc 2.39-0ubuntu8.15 now, and was of 2.39-0ubuntu8.14", fault="the C library is a newer one by the time of the build")

    def test_lists_of_apt_that_are_old(self):
        self.world.list("noble-security", days=5)
        self.refused("apt's list of noble-security is of ")

    # Review R136-2: Cargo and rustup read files outside the checkout, and the manifest showed nothing of them.
    def test_a_file_outside_the_checkout_that_steers_the_build(self):
        home = self.world.top / "home"
        home.mkdir()
        self.before |= {"home"}
        for path in (home / ".cargo/config.toml", home / ".cargo/config", home / "elsewhere/config.toml", home / "elsewhere/config",
                     self.world.top / ".cargo/config.toml", self.world.top / ".cargo/config",
                     self.world.top / "rust-toolchain.toml", self.world.top / "rust-toolchain"):
            with self.subTest(str(path.relative_to(self.world.top))):
                self.world.write(path, "[profile.release]\nopt-level = 1\n")
                where = {"CARGO_HOME": str(home / "elsewhere")} if "elsewhere" in str(path) else {"CARGO_HOME": ""}
                done = self.world.candidate(HOME=str(home), **where)
                self.assertEqual((done.returncode, done.stderr), (1, f"candidate: refused: {path}: it can steer the build, and is no part of the commit\n"))
                self.assertFalse(self.world.capped_log.exists())
                path.unlink()
        self.assertEqual(self.world.candidate(HOME=str(home), CARGO_HOME=str(home / "elsewhere")).returncode, 0)

    # Review MT-10: Cargo goes by the files' times, so what was built from another state passed for the commit's.
    def test_what_earlier_builds_left_is_gone_when_the_recipe_starts(self):
        """In the directories of the command's build and of its tests. The
        rest of target/ stays: the recipe does not build there."""
        target = self.world.checkout / "target"
        for name in ("x86_64-unknown-linux-gnu/release/deps/old.rlib", "x86_64-unknown-linux-gnu/release/.fingerprint/a/old", "debug/deps/old-test",
                     "x86_64-unknown-linux-gnu/debug/old", "doc/old"):
            self.world.write(target / name, "of another state\n")
        done = self.world.candidate()
        self.assertEqual((done.returncode, done.stderr), (0, ""))
        rest = "target/doc/old target/x86_64-unknown-linux-gnu/debug/old"
        self.assertEqual((self.world.top / "left.log").read_text(encoding="utf-8").splitlines(),
                         [f"build {rest}", f"build {rest}", f"build --check {rest}", f"build --test {rest}"])

    def test_a_build_directory_that_is_a_link(self):
        """What it points to is somebody's own, and stays. So does what is in
        the other directory, since nothing is made."""
        elsewhere = self.world.top / "elsewhere"
        self.world.write(elsewhere / "deps/old.rlib", "of another state\n")
        self.before |= {"elsewhere"}
        self.world.write(elsewhere / "release/deps/old.rlib", "of another state\n")
        target = self.world.checkout / "target"
        for link, place in (("x86_64-unknown-linux-gnu/release", "x86_64-unknown-linux-gnu/release"), ("debug", "debug"),
                            ("x86_64-unknown-linux-gnu", "x86_64-unknown-linux-gnu/release")):
            with self.subTest(link):
                shutil.rmtree(target, ignore_errors=True)
                (target / link).parent.mkdir(parents=True)
                (target / link).symlink_to(elsewhere)
                other = target / ("debug" if place != "debug" else "x86_64-unknown-linux-gnu/release") / "old"
                self.world.write(other, "of another state\n")
                self.refused(f"{target / place}: it is reached by a link, and what earlier builds left there is not removed\n")
                self.assertEqual(len([*elsewhere.rglob("old.rlib")]), 2)
                self.assertTrue(other.is_file())
                self.assertFalse(self.world.capped_log.exists())

    # Review MT-16: what cannot be removed was passed over, and the build went on with it.
    def test_a_build_directory_that_cannot_be_removed(self):
        if os.geteuid() == 0:
            self.skipTest("root removes it all the same")
        for place in ("x86_64-unknown-linux-gnu/release/deps", "debug/deps"):
            with self.subTest(place):
                held = self.world.checkout / "target" / place
                self.world.write(held / "old.rlib", "of another state\n")
                held.chmod(0o555)
                try:
                    self.refused("Permission denied")
                finally:
                    held.chmod(0o755)
                self.assertTrue((held / "old.rlib").is_file())
                self.assertFalse(self.world.capped_log.exists())
                shutil.rmtree(self.world.checkout / "target")

    # Review MT-11: git shows another commit in the place of this one, under its name.
    def test_a_commit_that_git_is_told_to_replace(self):
        commit = self.world.git("rev-parse", "HEAD")
        self.world.write(self.world.checkout / "LICENSE", "another licence\n")
        self.world.git("commit", "-q", "-a", "-m", "another")
        other = self.world.git("rev-parse", "HEAD")
        self.world.git("reset", "-q", "--soft", commit)
        self.world.git("replace", commit, other)
        self.assertEqual((self.world.git("rev-parse", "HEAD"), self.world.git("status", "--porcelain")), (commit, ""))
        self.refused("the checkout is not a clean commit:\nM  LICENSE\n")
        self.assertFalse(self.world.capped_log.exists())

    def test_a_file_that_git_is_told_not_to_look_at(self):
        for flag, back in (("--assume-unchanged", "--no-assume-unchanged"), ("--skip-worktree", "--no-skip-worktree")):
            with self.subTest(flag):
                self.world.git("update-index", flag, "Cargo.toml")
                self.refused("git is told not to look for changes in Cargo.toml")
                self.world.git("update-index", back, "Cargo.toml")
        self.assertFalse(self.world.capped_log.exists())

    # Review R136-9: the program says that no file has changed, and git takes its word.
    def test_a_program_that_tells_git_what_has_changed(self):
        self.world.write(self.world.top / "says-nothing-changed", "#!/bin/sh\nprintf 'token\\0'\n", 0o755)
        self.world.git("config", "core.fsmonitor", str(self.world.top / "says-nothing-changed"))
        self.world.git("status")
        self.world.write(self.world.checkout / "LICENSE", "changed\n")
        self.assertEqual(self.world.git("status", "--porcelain"), "")
        self.refused("the checkout is not a clean commit:\n M LICENSE")
        self.assertFalse(self.world.capped_log.exists())

    # git writes a file with other line ends, and says of it that nothing has changed.
    def test_a_file_that_is_not_as_the_commit_has_it(self):
        self.world.git("config", "core.autocrlf", "true")
        (self.world.checkout / "LICENSE").unlink()
        self.world.git("checkout", "--", "LICENSE")
        self.assertEqual((self.world.checkout / "LICENSE").read_bytes(), b"the licence\r\n")
        self.assertEqual(self.world.git("status", "--porcelain"), "")
        self.refused("other bytes than the commit has, and git status does not say so: LICENSE\n")
        self.assertFalse(self.world.capped_log.exists())

    # With core.fileMode off git says nothing of a file's mode, and its bytes are the commit's.
    def test_a_mode_that_is_not_as_the_commit_has_it(self):
        self.world.git("config", "core.fileMode", "false")
        for name, mode in (("LICENSE", 0o755), ("orchestration/release-build.sh", 0o644)):
            with self.subTest(name):
                path = self.world.checkout / name
                before = path.stat().st_mode
                path.chmod(mode)
                self.assertEqual(self.world.git("status", "--porcelain"), "")
                self.refused(f"the checkout is not a clean commit:\n M {name}\n")
                path.chmod(before)
        self.assertFalse(self.world.capped_log.exists())

    def test_another_repository_in_the_commit(self):
        self.world.git("update-index", "--add", "--cacheinfo", f"160000,{self.world.git('rev-parse', 'HEAD')},part")
        self.world.git("commit", "-q", "-m", "a part from elsewhere")
        (self.world.checkout / "part").mkdir()
        self.assertEqual(self.world.git("status", "--porcelain"), "")
        self.refused("other bytes than the commit has, and git status does not say so: part\n")

    def test_git_does_not_answer(self):
        (self.world.checkout / ".git").rename(self.world.top / "elsewhere")
        self.refused("git rev-parse gives status 128: fatal: ")
        self.assertFalse(self.world.capped_log.exists())

    def test_the_sources_change_while_it_is_made(self):
        self.refused("glibc_2.39.orig.tar.xz: its SHA-256 is not the one on record", fault="the sources change during the build")

    def test_a_c_library_that_nobody_has_asked_about(self):
        self.world.change_record(lambda record: record["versions"][0].update(ecosystem=None, open_asked=None, open=None))
        self.assertEqual(self.world.candidate().returncode, 0)
        library = json.loads((self.out / "manifest.json").read_text(encoding="utf-8"))["c_library"]
        self.assertEqual((library["open_asked"], library["open"]), (None, None))
        self.assertIn("Nobody has asked which entries on its security have no fix from Ubuntu: this version is not for a release.", (self.out / "release-notes.md").read_text(encoding="utf-8"))

    def test_a_member_of_that_name_in_another_archive_does_not_matter(self):
        done = self.world.candidate(fault="another archive has a member with that name")
        self.assertEqual(done.returncode, 0, done.stderr)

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

    # Review MT-15: an added file that the settings in HOME tell git to pass over.
    def test_an_added_file_that_homes_settings_hide(self):
        home = self.world.top / "nobody"
        plain = {name: self.world.environment[name] for name in ("PATH", "HOME")}
        self.world.write(home / "mine", "new.*\n")
        self.world.write(self.world.checkout / "docs/new.txt", "new\n")
        for case, path, text in (("the list that git looks for there", home / ".config/git/ignore", "new.*\n"),
                                 ("a list that the settings name", home / ".gitconfig", f"[core]\nexcludesFile = {home}/mine\n")):
            with self.subTest(case):
                self.world.write(path, text)
                hidden = subprocess.run(["git", "status", "--porcelain"], cwd=self.world.checkout, env=plain, capture_output=True, text=True, check=True)
                self.assertEqual(hidden.stdout, "")
                self.refused("the checkout is not a clean commit:\n?? docs/new.txt\n")
                path.unlink()

    # Review MT-15: with GIT_DIR of a repository whose commit has the same files, the manifest named that commit.
    def test_a_caller_who_names_another_repository(self):
        other, commit = self.world.top / "other", self.world.git("rev-parse", "HEAD")
        self.before |= {"other"}
        subprocess.run(["git", "clone", "-q", self.world.checkout, other], env=self.world.environment, check=True)
        subprocess.run(["git", "commit", "-q", "--allow-empty", "-m", "another"], cwd=other, env=self.world.environment, check=True)
        named = {"GIT_DIR": str(other / ".git"), "GIT_WORK_TREE": str(other)}
        for variables in ({"GIT_DIR": named["GIT_DIR"]}, named):
            with self.subTest(sorted(variables)):
                done = self.world.candidate(**variables)
                self.assertEqual(done.returncode, 0, done.stderr)
                self.assertEqual(json.loads((self.out / "manifest.json").read_text(encoding="utf-8"))["commit"], commit)
                shutil.rmtree(self.out)
        self.world.write(self.world.checkout / "new.txt", "new\n")
        done = self.world.candidate(**named)
        self.assertEqual((done.returncode, done.stderr), (1, "candidate: refused: the checkout is not a clean commit:\n?? new.txt\n"))

    def worktree(self, name):
        """A linked worktree of the small checkout, which runs the commands from now on."""
        around, self.world.checkout = self.world.checkout, self.world.top / name
        subprocess.run(["git", "worktree", "add", "-q", "--detach", self.world.checkout], cwd=around, env=self.world.environment, check=True)
        return around

    # ChatGPT's R143-GPT-3: with core.worktree git speaks of another checkout, here the one around this, and no variable is set.
    def test_a_configuration_that_names_the_checkout_around_this_one(self):
        for whose in ("--worktree", "--local"):
            with self.subTest(whose):
                self.setUp()
                around = self.worktree("checkout/trees/inner")
                self.world.write(around / ".git/info/exclude", "/trees/\n")
                self.world.write(self.world.checkout / "new.txt", "new\n")
                self.world.git("config", "extensions.worktreeConfig", "true")
                self.world.git("config", whose, "core.worktree", str(around))
                self.assertEqual(self.world.git("status", "--porcelain"), "")
                self.refused(f"git speaks of {str(around)!r}, and this checkout is {str(self.world.checkout)!r}\n")
                self.assertFalse(self.world.capped_log.exists())

    def test_a_checkout_whose_name_ends_like_a_line(self):
        for end in (" ", "\n"):
            with self.subTest(end):
                self.setUp()
                self.worktree(f"checkout{end}")
                self.assertNotIn("git speaks of", self.world.candidate().stderr)

    def test_a_licence_text_that_is_not_the_one_on_the_list(self):
        self.world.write(self.world.checkout / "docs/release/licenses/gcc/COPYING3", "another\n")
        self.world.git("commit", "-q", "-a", "-m", "another text")
        self.refused("licenses/gcc/COPYING3: its SHA-256 is not the one on the list")
        self.assertFalse(self.world.capped_log.exists())

    def test_sources_that_are_not_those_of_the_c_library(self):
        orig, sources = "glibc_2.39.orig.tar.xz", self.world.sources
        self.refused("is not a directory", str(self.out), str(self.world.top / "none"))
        for case, words, change in (
                ("one is missing", f"{orig}: it is not there", lambda: (sources / orig).unlink()),
                ("other bytes", f"{orig}: its SHA-256 is not the one on record", lambda: (sources / orig).write_bytes(b"another\n")),
                ("one too many", f"glibc_2.39-0ubuntu8.12.dsc: not a source file of glibc 2.39-0ubuntu8.14 or gcc-13 {stand_ins.LIBGCC}",
                 lambda: (sources / "glibc_2.39-0ubuntu8.12.dsc").write_bytes(b"old\n"))):
            with self.subTest(case):
                change()
                self.refused(words)
                (sources / "glibc_2.39-0ubuntu8.12.dsc").unlink(missing_ok=True)
                (sources / orig).write_bytes(self.world.files[orig])
        self.assertFalse(self.world.capped_log.exists())

    def test_a_record_that_does_not_fit(self):
        for case, words, change in (
                ("the sources of another version", "is not of glibc 2.39-0ubuntu8.14", self.other_dsc(b"Version: 2.39-0ubuntu8.14", b"Version: 2.39-0ubuntu8.12")),
                ("another source", "is not of glibc 2.39-0ubuntu8.14", self.other_dsc(b"Source: glibc", b"Source: musl")),
                ("other patches", "does not name glibc_2.39-0ubuntu8.14.debian.tar.xz with the SHA-256 on record",
                 self.other_dsc(digest(b"the patches\n").encode(), b"0" * 64)),
                ("one more file", "names more.tar.xz, which is not on record", self.other_dsc(b"Files:", b" 00 1 more.tar.xz\nFiles:")),
                ("no list", "does not name glibc_2.39.orig.tar.xz with", self.other_dsc(b"Checksums-Sha256:", b"Checksums-Sha1:")),
                ("a version that is not on record", "docs/release/c-library.json has no record of glibc 2.39-0ubuntu8.14",
                 lambda record: record["versions"][0].update(version="2.39-0ubuntu8.13"))):
            with self.subTest(case):
                self.setUp()
                self.world.change_record(change)
                self.refused(words)

    def other_dsc(self, old, new):
        """A change of the record, for a description that says something else."""
        def change(record):
            [entry] = [one for one in record["versions"][0]["files"] if one["file"].endswith(".dsc")]
            data = self.world.files[entry["file"]].replace(old, new)
            (self.world.sources / entry["file"]).write_bytes(data)
            entry.update(sha256=digest(data), bytes=len(data))
        return change

    def test_a_c_library_that_names_another_version_than_its_package(self):
        for version, fault in (("2.39-0ubuntu8.12", "the installed C library is another version"),
                               ("2.39-0ubuntu8.1", "the installed C library is a version that the banner's begins with")):
            with self.subTest(version):
                self.setUp()
                self.world.change_record(self.other_dsc(b"Version: 2.39-0ubuntu8.14", f"Version: {version}".encode()))
                self.world.change_record(lambda record: record["versions"][0].update(version=version))
                self.refused(f"does not name the package's version, {version}: ", fault=fault)

    def test_a_file_that_the_source_archive_would_leave_out(self):
        self.world.write(self.world.checkout / ".gitattributes", "LICENSE export-ignore\n")
        self.world.git("add", "-A")
        self.world.git("commit", "-q", "-m", "attributes")
        self.refused("git archive gives other files than the commit has: vertex-v0.1.0/LICENSE")

    def test_a_file_that_the_source_archive_has_and_the_commit_has_not(self):
        """Nothing is known that makes git do this; the stand-in does."""
        self.world.write(self.world.top / "bin/git", f"#!/bin/sh\nWORLD='{self.world.top}'" + """
PATH=${PATH#*:}
case " $* " in
*" archive "*)
    mkdir "$WORLD/vertex-v0.1.0" && echo more >"$WORLD/vertex-v0.1.0/more" && git "$@" >"$WORLD/source.tar" &&
        tar -C "$WORLD" -rf "$WORLD/source.tar" vertex-v0.1.0/more && cat "$WORLD/source.tar" ;;
*) exec git "$@" ;;
esac
""", 0o755)
        self.refused("git archive gives other files than the commit has: vertex-v0.1.0/more\n")

    def test_a_source_archive_with_other_bytes_than_the_commit(self):
        self.world.write(self.world.checkout / ".git/info/attributes", "LICENSE text eol=crlf\n")
        self.assertEqual(self.world.git("status", "--porcelain"), "")
        self.refused("git archive gives other bytes than the commit has: vertex-v0.1.0/LICENSE\n")
        self.world.git("config", "core.autocrlf", "true")
        done = self.refused("git archive gives other bytes than the commit has: vertex-v0.1.0/.gitignore, vertex-v0.1.0/Cargo.toml, vertex-v0.1.0/LICENSE and ")
        self.assertRegex(done.stderr, r"LICENSE and [1-9][0-9]* more\n$")

    def test_a_text_with_a_field_that_nothing_fills(self):
        self.world.write(self.world.checkout / "docs/release/release-notes.md", "{{version}} {{executable.size}}\n")
        self.world.git("commit", "-q", "-a", "-m", "the text")
        self.refused("release-notes.md: {{executable.size}}: the manifest has no such value")

    def test_where_it_may_be_made(self):
        self.out.mkdir()
        inside, link = self.world.checkout / "target/out", self.world.top / "link"
        inside.parent.mkdir()
        link.symlink_to(self.world.checkout)
        for case, path, words in (("it is there", self.out, "it is there already"), ("no such parent", self.world.top / "no/out", "is not a directory"),
                                  ("in the checkout", inside, "inside the checkout"), ("in it by a link", link / "out", "inside the checkout")):
            with self.subTest(case):
                self.refused(words, str(path), str(self.world.sources))
        self.assertFalse(self.world.capped_log.exists())
        self.assertEqual(list(self.out.iterdir()), [])

    def test_a_directory_that_appears_meanwhile_is_not_overwritten(self):
        self.refused("", fault="OUT appears during conformance")
        self.assertEqual([path.name for path in self.out.iterdir()], ["mine"])


class Usage(Candidate):
    def test_two_directories_and_nothing_else(self):
        for words in (["a"], ["--help"], ["-h", "b"], ["a", "b", "c"], [""], ["", "b"], ["a", ""]):
            with self.subTest(words):
                done = self.world.candidate(*words)
                self.assertEqual((done.returncode, done.stdout), (64, ""))
                self.assertIn("usage: ", done.stderr)

    def test_a_relative_path_is_of_the_callers_directory(self):
        self.assertEqual(self.world.candidate("here", "sources", cwd=self.world.top).returncode, 0)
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

    # Review R136-6: none of these was noticed when candidate.py took it as passed.
    def test_words_that_do_not_say_that_all_passed(self):
        import candidate
        fixtures = "conformance fixtures: PASSED; {}; traps run again: 1 and 1\n"
        errors = "two errors, never counted as conformance: PASSED; {}\n"
        ends = "result: PASSED; conformance fixtures PASSED, two errors PASSED; on the official executable, sha-256 " + "ab" * 32 + "\n"
        good = "3 of 3 fixtures ran, 3 passed, 0 failed, 0 skipped"
        log = f"sha256: {'ab' * 32} /x/vertex (14 bytes)\n" + fixtures + errors + ends
        self.assertEqual(candidate.conformance(log.replace("{}", good))["result"], "PASSED")
        for bad in ("3 of 3 fixtures ran, 2 passed, 1 failed, 0 skipped", "0 of 0 fixtures ran, 0 passed, 0 failed, 0 skipped",
                    "2 of 3 fixtures ran, 2 passed, 0 failed, 1 skipped"):
            for first, second in ((bad, good), (good, bad)):
                with self.subTest(first=first, second=second), self.assertRaises(candidate.Refused):
                    candidate.conformance(log.replace("{}", first, 1).replace("{}", second))
        with self.subTest("words after the last line"), self.assertRaises(candidate.Refused):
            candidate.conformance(log.replace("{}", good) + "and one more\n")


class TheTextsBeside(unittest.TestCase):
    def test_they_are_those_of_what_comes_from_packages(self):
        """Nothing else lies unlinked in the link's inputs under terms that ask for its source."""
        import candidate
        package = candidate.packages.Package("libgcc-13-dev", "13", "gcc-13", "13")
        found = [candidate.components.Found("one", "1", "", (f"licenses/{name}/TEXT",), (), of, {}) for name, of in (("gcc", package), ("rust", None))]
        papers = [(name, name.encode(), 0o644) for name in ("LICENSE", "NOTICE", "licenses/gcc/TEXT", "licenses/rust/TEXT")]
        with tempfile.TemporaryDirectory() as scratch:
            candidate._texts_beside(pathlib.Path(scratch), found, papers)
            self.assertEqual({path.name: path.read_text(encoding="utf-8") for path in pathlib.Path(scratch).iterdir()},
                             {"NOTICE": "NOTICE", "licenses-gcc-TEXT": "licenses/gcc/TEXT"})


class TheRecipesWords(unittest.TestCase):
    def test_the_c_library(self):
        import recipe
        digest_ = "ab" * 32
        self.assertEqual(recipe.c_library({"C library": f"GNU C Library (X 2.39) stable; /a b/libc.a, sha-256 {digest_}"}),
                         ("GNU C Library (X 2.39) stable", "/a b/libc.a", digest_))
        for line in ("", f"musl; /libc.a, sha-256 {digest_}", f"GNU C Library (X) y; libc.a, sha-256 {digest_}", "GNU C Library (X) y; /libc.a, sha-256 ab"):
            with self.subTest(line), self.assertRaises(recipe.Failed):
                recipe.c_library({"C library": line})


if __name__ == "__main__":
    unittest.main()
