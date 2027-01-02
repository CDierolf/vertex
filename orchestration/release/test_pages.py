"""Tests of the pages for whoever has a release, VERIFY.md and RELINK.md:
their commands as they stand there, on a candidate of stand-ins, with the
files that the release's text says to download. cosign and gh are stand-ins
too, so nothing here asks the network, or shows that a signature holds.
RELINK.md's first way is in test_materials.py, on the real link of this host.
What the blocks do with a file that is not the one on the list is here for
each of them, in the shells that people paste them into.
"""

import io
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
# Every block of the pages that unpacks a file of the release: the page, its heading, and the file
LIST = "The files are the ones on the list"
UNPACKS = (("VERIFY.md", LIST, f"{NAME}.tar.gz"), ("VERIFY.md", "Building it again", SOURCE),
           ("RELINK.md", "From the inputs of the link", INPUTS), ("RELINK.md", "The same file, with the release's own linker", INPUTS),
           ("RELINK.md", "From Vertex's source", SOURCE), ("RELINK.md", "Building glibc from its source", "glibc_*.dsc"))
DESCRIPTION = f"glibc_{stand_ins.LIBC6}.dsc"
# As somebody has them open, without that person's own settings. zsh ends a script at a name that
# matches no file, and goes on in an open shell
SHELLS = {name: words for name, words in {"sh": ["sh", "-i"], "bash": ["bash", "--norc", "--noprofile", "-i"], "zsh": ["zsh", "-f", "-i"]}.items() if shutil.which(name)}
# What another sha256sum does (findings MT-40 and MT-41). GNU's has its words in the reader's language. BusyBox's and toybox's know no
# long option. By their sources, as the reviewer read them, -c ends with 0 on an empty list in BusyBox 1.20.2 to 1.25.1, and in
# toybox 0.8.6 to 0.8.12 wherever it is given no file: it does not read its input then
SHORT = 'case " $*" in *" --"*) echo "sha256sum: unrecognized option" >&2; exit 1 ;; esac\n'
PROGRAMS = {"in French": """said=$(REAL "$@"); status=$?
[ "${LC_ALL:-}" = C ] || said=$(printf '%s\\n' "$said" | sed 's/: OK$/: Réussi/')
[ -z "$said" ] || printf '%s\\n' "$said"
exit $status
""", "of BusyBox": SHORT + 'exec REAL "$@"\n',
            "of BusyBox 1.25": SHORT + """[ "$*" = -c ] || exec REAL "$@"
said=$(cat)
[ -z "$said" ] || printf '%s\\n' "$said" | REAL -c
""", "of toybox": SHORT + '[ "$*" = -c ] || exec REAL "$@"\n'}
# How the release's text looks at the executable, in each block that starts it
LOOK = """if [ "$(sha256sum < vertex | cut -c1-64)" = %s ]
then echo "vertex: OK"; else echo "vertex: FAILED"; false; fi &&
"""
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


def listed(page):
    """The function that a page's first block after the signature defines."""
    return re.match(r"listed\(\) [({]\n.*?^[)}]\n", commands(page, LIST), re.M | re.S)[0]


class Downloads(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        scratch = tempfile.TemporaryDirectory()
        cls.addClassCleanup(scratch.cleanup)
        cls.world = stand_ins.World(scratch.name)
        for name in ("cosign", "gh", "dpkg-source"):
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

    def paste(self, text, shell="sh", **variables):
        """Gives an open shell these commands as somebody pastes them in, line
        by line. Returns what they print and the status of the last. The shell
        has to be there after them, and to go on after a failure as before. It
        has a session of its own, so it takes no terminal from these tests."""
        environment = {key: value for key, value in {**self.world.environment, **variables}.items() if key != "HISTFILE"}
        done = subprocess.run(SHELLS[shell], input=f'{text}echo "status $?"\nfalse\necho still here\n', cwd=self.here, env=environment,
                              start_new_session=True, capture_output=True, text=True, timeout=60, check=False)
        *said, status, last = done.stdout.splitlines() or ["", ""]
        self.assertEqual(last, "still here", done.stdout + done.stderr)
        return said, int(status.removeprefix("status "))

    def on_disk(self):
        return {str(path.relative_to(self.here)): path.read_bytes() if path.is_file() else None for path in self.here.rglob("*")}


class Pages(Downloads):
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
        self.assertEqual(done.stdout.splitlines(), [f"{NAME}.tar.gz: OK", "manifest.json: OK", f"{NAME}/vertex: OK", "0"])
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
        self.download("provenance.sigstore.json")
        for case, manifest in (("no file", None), ("no commit in it", "{\n}\n")):
            with self.subTest(case):
                if manifest:
                    (self.here / "manifest.json").write_text(manifest, encoding="utf-8")
                done = self.run_here(commands("VERIFY.md", "Where the executable was built"))
                self.assertEqual(done.stdout.splitlines()[-1], "1")
                self.assertEqual(self.asked(), [])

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
        self.assertEqual(names, ["VTX-055", "VTX-060", "VTX-063", "VTX-049"])
        if any(tasks.get(name, {}).get("status") != "done" for name in names):
            [line] = re.findall(r"^- four tasks that the release waits for, until the task board has all of them as done: .*$", (root / "README.md").read_text(encoding="utf-8"), re.M)
            self.assertEqual(re.findall(r"VTX-\d+", line), names)

    # Review MT-2: the source archive is no Git repository, and the recipe stops there.
    def test_building_it_again(self):
        self.download(SOURCE, "SHA256SUMS")
        for again in range(2):  # a second time too, in the same directory
            with self.subTest(again=again):
                done = self.run_here(listed("VERIFY.md") + commands("VERIFY.md", "Building it again"))
                self.assertEqual(done.returncode, 0, done.stderr)
                self.assertEqual(done.stdout.splitlines()[0], f"{SOURCE}: OK")
                self.assertIn(f"sha-256: {stand_ins.digest(stand_ins.EXECUTABLE)}", done.stdout.splitlines())

    def second_way(self, **changes):
        """Its commands up to the build, in whose place cc is asked which
        libc.a it takes."""
        self.download(SOURCE, "SHA256SUMS")
        text = listed("RELINK.md") + commands("RELINK.md", "From Vertex's source")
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
                checked, *libraries, sysroot = done.stdout.splitlines()
                self.assertEqual(checked, f"{SOURCE}: OK")
                self.assertEqual([pathlib.Path(line).resolve() for line in libraries], [library] * 2)
                # Review MT-16: without it the linker takes this system's own files for the paths in libm.a
                self.assertEqual(sysroot, f"--sysroot={self.here / 'mine'}")
                # The next one is a second time in the same directory, after the first
                shutil.rmtree(self.here / "mine")

    # Second computation, SC-1: with the library elsewhere, cc took the host's own, and the result was the released executable.
    def test_the_second_way_of_relink_stops_without_a_library(self):
        library = self.here / "mine/usr/lib/x86_64-linux-gnu/libc.a"
        library.parent.mkdir(parents=True)
        library.write_bytes(b"!<arch>\n")
        for again in range(2):  # a second time too: then there is nothing new for a commit
            with self.subTest(again=again):
                done = self.second_way()
                self.assertNotEqual(done.returncode, 0)
                self.assertEqual(done.stdout, f"{SOURCE}: OK\n")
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


class WhereTheyStop(Downloads):
    """Review R147-GPT-1: VERIFY.md unpacked an archive whose check had failed,
    and a file that was not there was passed over without a word."""

    def texts(self):
        return {**{page: (PAGES / page).read_text(encoding="utf-8") for page in ("VERIFY.md", "RELINK.md")},
                "release-notes.md": (self.world.out / "release-notes.md").read_text(encoding="utf-8")}

    def try_it(self):
        """The release's text, its blocks that start `vertex`."""
        return re.findall(r"^```sh\n(.*?)^```$", self.texts()["release-notes.md"].partition("\n## Try it\n")[2].partition("\n## ")[0], re.M | re.S)

    def test_these_are_all_the_blocks_that_unpack_something(self):
        found = [(page, part.partition("\n")[0], file) for page, text in self.texts().items() for part in re.split(r"^## ", text, flags=re.M)[1:]
                 for block in re.findall(r"^```sh\n(.*?)^```$", part, re.M | re.S) for file in re.findall(r"\b(?:tar -x\w*|dpkg-source -x) (\S+)", block)]
        self.assertEqual(found, list(UNPACKS))
        for page, text in self.texts().items():
            with self.subTest(page):
                self.assertEqual(re.findall(r"^.*`[^`\n]*(?:tar -x|dpkg-source -x)[^`\n]*`.*$", text, re.M), [])

    def test_each_command_hangs_on_the_one_before_it(self):
        """So nothing runs after one that failed, also where the tests here
        have no way to make that one fail."""
        blocks = [(page, heading, commands(page, heading)) for page, heading, _ in UNPACKS] + [("release-notes.md", "Try it", block) for block in self.try_it()]
        for page, heading, block in blocks:
            with self.subTest(page, heading=heading, block=block):
                # The last one prints the status, whatever it is
                block = block.replace(listed("VERIFY.md"), "").replace(LOOK % stand_ins.digest(stand_ins.EXECUTABLE), "look &&\n")
                block = re.sub(r"^END &&\n.*?^END\n", "", block.replace("<<END &&\n", "<<END &&\nEND &&\n"), flags=re.M | re.S)
                *chained, last = re.sub(r"\A(?:[A-Z]=\S+\n)+|^echo \$\?\n\Z", "", block, flags=re.M).splitlines()
                self.assertEqual([line for line in chained if not line.endswith(" &&")], [])
                self.assertNotRegex(" ".join([*chained, last]), r"[;|]|(?<!&)&(?!&)|&&$")

    def test_both_pages_look_in_the_list_in_the_same_way(self):
        self.assertEqual(listed("VERIFY.md"), listed("RELINK.md"))

    def test_the_pages_say_what_is_seen_and_where_to_stop(self):
        """Somebody runs the blocks one after another: no shell stops between two of them."""
        for page, heading, *said in (
                ("VERIFY.md", "Who signed the list", "It must print `Verified OK`. If it does not, go no further"),
                ("VERIFY.md", LIST, "When all is well you see three lines, one for each of the three files, and each ends in `OK`. If you see anything else, go no further."),
                ("VERIFY.md", "Where the executable was built", "The last line must print `0`. If it prints anything else, go no further."),
                ("VERIFY.md", "Building it again", f"The first line that you see must be `{SOURCE}: OK`", "in a new shell, run the commands of \"The files are the ones on the list\" first"),
                ("RELINK.md", LIST, "If one is not named, or its line ends in something else, go no further", "the first line that you see must be that file's, with `OK`", "In a new shell, run the commands above first", "The `sha256sum` of BusyBox does not know `--ignore-missing`, and fails"),
                ("release-notes.md", "Try it", "If one of them fails, go no further", "The first line that you see must be `vertex: OK`. If it is not, go no further", "The first line is `vertex: OK` once more, and the last one is `120`. If the first is another one, go no further")):
            section = self.texts()[page].partition(f"\n## {heading}\n")[2].partition("\n## ")[0]
            for words in said:
                with self.subTest(page, heading=heading, words=words):
                    self.assertIn(words, section)

    def sums(self, change=lambda lines: lines):
        """Writes the list, as `change` leaves its lines."""
        lines = (self.world.out / "SHA256SUMS").read_text(encoding="utf-8").splitlines(keepends=True)
        (self.here / "SHA256SUMS").write_text("".join(change(lines)), encoding="utf-8")

    def of(self, name, lines):
        [line] = [line for line in lines if line[66:] == f"{name}\n"]
        return line

    def packed(self, top, name="another"):
        """A whole tar archive, and no right one."""
        data = io.BytesIO()
        with tarfile.open(fileobj=data, mode="w:gz") as archive:
            entry = tarfile.TarInfo(f"{top}/{name}")
            entry.size = len(b"another\n")
            archive.addfile(entry, io.BytesIO(b"another\n"))
        return data.getvalue()

    def spoilt(self, file):
        """What can be wrong with a file or its line: a name, and what does it."""
        path, top = self.here / file, {SOURCE: "vertex-v0.1.0", INPUTS: "vertex-v0.1.0-link-inputs"}.get(file, NAME)
        other = f"{'0' * 64}  {file}\n"
        return (("another one, whole", lambda: path.write_bytes(self.packed(top))),
                ("not there", path.unlink),
                ("no line", lambda: self.sums(lambda lines: [line for line in lines if line != self.of(file, lines)])),
                ("its line twice", lambda: self.sums(lambda lines: [*lines, self.of(file, lines)])),
                ("a second line before it", lambda: self.sums(lambda lines: [other, *lines])),
                ("a second line after it", lambda: self.sums(lambda lines: [*lines, other])),
                ("a line of a file whose name only looks like it", lambda: self.sums(lambda lines: [line.replace(file, file.replace(".", "x")) for line in lines])),
                ("a line for the name with one blank and a sign before it, and that file is the right one", lambda: self.elsewhere(file, self.packed(top), "  ", " x", "x")),
                # For GNU's sha256sum each of these three is a line for the file itself. The release never writes one
                *((f"its line with {signs!r} before the name", lambda signs=signs: self.sums(lambda lines: [line.replace(f"  {file}", f"{signs}{file}") for line in lines])) for signs in (" *", " ", "\t ")),
                ("a line of a file in a directory", lambda: self.sums(lambda lines: [line.replace(f"  {file}", f"  old/{file}") for line in lines])),
                ("another one, and the right one in a directory that the list names", lambda: self.elsewhere(file, self.packed(top))),
                ("no list", (self.here / "SHA256SUMS").unlink),
                ("an empty list", lambda: self.sums(lambda lines: [])))

    def elsewhere(self, file, data, before="  ", after="  old/", place="old/"):
        """The list has a line for old/FILE alone, or for another name that
        ends in FILE. That one is there and right, and FILE is another."""
        (self.here / "old").mkdir()
        (self.here / file).rename(self.here / f"{place}{file}")
        (self.here / file).write_bytes(data)
        self.sums(lambda lines: [line.replace(f"{before}{file}", f"{after}{file}") for line in lines])

    def each(self, *files):
        """Every block that unpacks one of the files, in every shell."""
        for page, heading, file in UNPACKS:
            file = DESCRIPTION if "*" in file else file
            for shell in SHELLS:
                if file in files:
                    yield page, heading, file, shell, listed(page) + commands(page, heading)

    def fresh(self, *names):
        for path in self.here.iterdir():
            shutil.rmtree(path) if path.is_dir() else path.unlink()
        (self.world.top / "asked.log").unlink(missing_ok=True)
        self.sums()
        self.download(*names)

    def test_nothing_is_unpacked_or_run_when_a_file_is_not_the_one_on_the_list(self):
        for page, heading, file, shell, text in self.each(f"{NAME}.tar.gz", SOURCE, INPUTS, DESCRIPTION):
            needed = [file, "manifest.json"] if file == f"{NAME}.tar.gz" else [file]
            for wrong in needed:
                for number, (case, _) in enumerate(self.spoilt(wrong)):
                    with self.subTest(page, heading=heading, file=wrong, case=case, shell=shell):
                        self.fresh(*needed)
                        self.spoilt(wrong)[number][1]()
                        before = self.on_disk()
                        said, status = self.paste(text, shell)
                        self.assertNotEqual(status, 0)
                        self.assertEqual(self.on_disk(), before)
                        self.assertEqual((self.asked(), [line for line in said if "sha-256" in line]), ([], []))
                        if (self.here / wrong).exists():  # zsh has nothing to look at for `glibc_*.dsc` without it
                            first = needed[0] if case in ("no list", "an empty list") else wrong
                            self.assertEqual(said[-1:], [f"{first}: FAILED"])

    def test_nothing_is_unpacked_by_who_has_not_looked_at_the_list(self):
        for page, heading, file, shell, text in self.each(SOURCE, INPUTS, DESCRIPTION):
            with self.subTest(page, heading=heading, shell=shell):
                self.fresh(file)
                before = self.on_disk()
                self.assertNotEqual(self.paste(text.removeprefix(listed(page)), shell)[1], 0)
                self.assertEqual((self.on_disk(), self.asked()), (before, []))

    def put(self, file, data, *more):
        """Puts this file in the place of one on the list, and its digest into the list."""
        (self.here / file).write_bytes(data)
        self.sums(lambda lines: [f"{stand_ins.digest(data)}  {file}\n" if line == self.of(file, lines) else line for line in lines if line not in more])

    def test_what_comes_after_an_unpacking_that_fails_is_not_run(self):
        """On the list, and no archive; then an archive that is cut short, and one with another directory in it."""
        for page, heading, file, shell, text in self.each(f"{NAME}.tar.gz", SOURCE, INPUTS):
            whole = (self.world.out / file).read_bytes()
            for case, data in (("no archive", b"no archive\n"), ("cut short", whole[:len(whole) // 2]), ("another directory", self.packed("elsewhere"))):
                with self.subTest(page, heading=heading, case=case, shell=shell):
                    self.fresh(file, "manifest.json")
                    self.put(file, data)
                    said, status = self.paste(text, shell)
                    self.assertNotEqual(status, 0)
                    self.assertEqual([line for line in said if not re.search(r": (OK|FAILED)$", line)], [])
                    self.assertNotIn(f"{NAME}/vertex: OK", said)
                    self.assertEqual([name for name in self.on_disk() if re.search(r"(^|/)(\.git|relink|gnu\.txt)$", name)], [])

    def test_the_executable_is_looked_at_as_soon_as_it_is_there(self):
        [(*_, text)] = [one for one in self.each(f"{NAME}.tar.gz") if one[3] == "sh"]
        executable = f"{NAME}/vertex"
        for shell in SHELLS:
            for case, last, change in (
                    ("right", [f"{executable}: OK"], self.sums),
                    ("another one in the archive", [f"{executable}: FAILED"], lambda: self.put(f"{NAME}.tar.gz", self.packed(NAME, "vertex"))),
                    ("no line", [f"{executable}: FAILED"], lambda: self.sums(lambda lines: [line for line in lines if line != self.of(executable, lines)])),
                    ("its line twice", [f"{executable}: FAILED"], lambda: self.sums(lambda lines: [*lines, self.of(executable, lines)]))):
                with self.subTest(case, shell=shell):
                    self.fresh(f"{NAME}.tar.gz", "manifest.json")
                    change()
                    said, status = self.paste(text, shell)
                    self.assertEqual((said, status == 0), ([f"{NAME}.tar.gz: OK", "manifest.json: OK", *last], case == "right"))

    def test_a_build_stops_where_a_command_before_it_fails(self):
        """git makes the commit that the recipe asks for. One of its three
        steps fails, and each other one is done as always."""
        failing = self.here.parent / f"{self.here.name}-failing"
        self.addCleanup(shutil.rmtree, failing)
        started = self.world.top / "left.log"
        for page, heading, file, shell, text in self.each(SOURCE):
            for step in ("init", "add", "commit"):
                with self.subTest(page, heading=heading, step=step, shell=shell):
                    self.world.write(failing / "git", f'#!/bin/sh\ncase " $* " in *" {step} "*) exit 1 ;; esac\nexec {shutil.which("git")} "$@"\n', 0o755)
                    self.fresh(file)
                    self.world.write(self.here / "mine/usr/lib64/libc.a", "!<arch>\n")
                    before = started.read_text(encoding="utf-8")
                    said, status = self.paste(text.replace("/path/to/your/glibc", str(self.here / "mine")), shell, PATH=f"{failing}:{self.world.environment['PATH']}")
                    self.assertEqual((said, status != 0), ([f"{file}: OK"], True))
                    self.assertEqual(started.read_text(encoding="utf-8"), before)

    def test_the_source_of_the_c_library_is_unpacked_once_it_is_looked_at(self):
        for _, _, file, shell, text in self.each(DESCRIPTION):
            with self.subTest(shell=shell):
                self.fresh(*self.world.files)
                self.assertEqual((self.paste(text, shell), self.asked()), (([f"{file}: OK"], 0), [["dpkg-source", "packed", "-x", file]]))

    # Finding MT-38: the first block looked at the executable, and the next one ran it whatever that had said.
    def test_the_releases_text_runs_no_other_executable_than_its_own(self):
        """All its blocks, pasted in a row by somebody who reads nothing
        between them. A program that can run here is in the place of the
        stand-in, and the text is made for that one."""
        program = '#!/bin/sh\necho "{} $*"\n[ "$1" != build ] || {{ printf "#!/bin/sh\\nexit 120\\n" >"$4" && chmod +x "$4"; }}\n'
        ours, other = program.format("ours"), program.format("another")
        text, of_it = "".join(self.try_it()), stand_ins.digest(stand_ins.EXECUTABLE)
        for shell in SHELLS:
            for case, there, expected in (("right", ours, ["vertex: OK", "ours --help", "vertex: OK", "ours build factorial.vtx -o factorial", "120"]),
                                          ("another", other, ["vertex: FAILED", "vertex: FAILED", "1"]), ("nothing unpacked", None, ["vertex: FAILED", "1"])):
                with self.subTest(case, shell=shell):
                    self.fresh()
                    if there:
                        self.world.write(self.here / NAME / "vertex", there, 0o755)
                    self.assertEqual(self.paste(text.replace(of_it, stand_ins.digest(ours.encode())), shell), (expected, 0))

    def with_program(self, script):
        """A PATH with this in the place of sha256sum."""
        bins = self.here.parent / f"{self.here.name}-bins"
        self.world.write(bins / "sha256sum", "#!/bin/sh\n" + script.replace("REAL", shutil.which("sha256sum")), 0o755)
        return f"{bins}:{self.world.environment['PATH']}"

    # Finding MT-41
    def test_no_sha256sum_lets_another_file_pass(self):
        self.addCleanup(shutil.rmtree, self.here.parent / f"{self.here.name}-bins")
        for which, script in PROGRAMS.items():
            path = self.with_program(script)
            for page, heading, file, shell, text in self.each(f"{NAME}.tar.gz", SOURCE, INPUTS, DESCRIPTION):
                for number, (case, _) in enumerate(self.spoilt(file)):
                    if shell == "sh" and case in ("another one, whole", "not there", "no line", "its line twice", "an empty list"):
                        with self.subTest(page, heading=heading, file=file, case=case, sha256sum=which):
                            self.fresh(file, "manifest.json")
                            self.spoilt(file)[number][1]()
                            before = self.on_disk()
                            self.assertNotEqual(self.paste(text, PATH=path)[1], 0)
                            self.assertEqual((self.on_disk(), self.asked()), (before, []))
            with self.subTest("release-notes.md", sha256sum=which):
                self.fresh()
                self.world.write(self.here / NAME / "vertex", "#!/bin/sh\necho another ran\n", 0o755)
                self.assertEqual(self.paste("".join(self.try_it()), PATH=path)[0], ["vertex: FAILED", "vertex: FAILED", "1"])

    def test_a_look_leaves_nothing_in_the_readers_shell(self):
        for shell in SHELLS:
            with self.subTest(shell=shell):
                self.fresh(SOURCE)
                self.assertEqual(self.paste(f'want=mine\n{listed("VERIFY.md")}listed {SOURCE}\necho "$want$have"\n', shell), ([f"{SOURCE}: OK", "mine"], 0))

    def test_the_verdict_is_the_pages_own(self):
        """sha256sum works out a digest and is not asked whether it is right.
        RELINK.md's look at the whole list is no block that others hang on."""
        found = [(page, line.strip()) for page, text in self.texts().items() for block in re.findall(r"^```sh\n(.*?)^```$", text, re.M | re.S) for line in block.splitlines() if "sha256sum" in line]
        self.assertEqual([(page, line) for page, line in found if "$(sha256sum < " not in line], [("RELINK.md", "LC_ALL=C sha256sum --check --strict --ignore-missing SHA256SUMS")])
        self.assertEqual(len(found), 5)

    # Finding MT-40
    def test_the_words_are_the_same_in_every_language_and_with_every_sha256sum(self):
        self.addCleanup(shutil.rmtree, self.here.parent / f"{self.here.name}-bins")
        names = [f"{NAME}.tar.gz", "manifest.json", SOURCE, INPUTS, *self.world.files]
        for which, script in PROGRAMS.items():
            path = self.with_program(script)
            for page, text, seen in (("VERIFY.md", commands("VERIFY.md", LIST), [f"{NAME}.tar.gz: OK", "manifest.json: OK", f"{NAME}/vertex: OK"]),
                                     *((page, listed(page) + f"listed {name}\n", [f"{name}: OK"]) for page in ("VERIFY.md", "RELINK.md") for name in names),
                                     ("release-notes.md", self.try_it()[0].replace("./vertex --help", "true"), ["vertex: OK"])):
                with self.subTest(page, seen=seen, sha256sum=which):
                    self.fresh(*names)
                    self.world.write(self.here / NAME / "vertex", "")
                    (self.here / NAME / "vertex").write_bytes(stand_ins.EXECUTABLE)
                    self.assertEqual(self.paste(text, PATH=path, LC_ALL="", LANG="fr_FR.UTF-8"), (seen, 0))
        self.fresh(*names)
        said, status = self.paste(commands("RELINK.md", LIST), PATH=self.with_program(PROGRAMS["in French"]), LANG="fr_FR.UTF-8")
        self.assertEqual((sorted(said), status), (sorted(f"{name}: OK" for name in names), 0))


if __name__ == "__main__":
    unittest.main()
