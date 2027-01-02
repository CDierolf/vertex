"""Tests of the command that fetches the C library's sources, against a
server of this test's own, and of the record that it fetches by.
"""

import contextlib
import fnmatch
import functools
import http.server
import json
import pathlib
import re
import shutil
import sys
import tempfile
import threading
import unittest

HERE = pathlib.Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))

import materials  # noqa: E402  (Python runs with -I, which leaves this directory out)
import stand_ins  # noqa: E402

RECORD = HERE.parents[1] / "docs/release/c-library.json"
ORIG = "glibc_2.39.orig.tar.xz"


class Quiet(http.server.SimpleHTTPRequestHandler):
    def log_message(self, *_):
        pass


class Endless(Quiet):
    """Answers with 64 MiB of nothing, for as long as somebody reads them,
    and keeps in `sent` how many of the 64 were taken."""
    sent = 0

    def do_GET(self):
        self.send_response(200)
        self.end_headers()
        with contextlib.suppress(OSError):
            for _ in range(64):
                self.wfile.write(bytes(1 << 20))
                Endless.sent += 1


class BrokenOff(Quiet):
    """Ends in the middle of an answer that it sends in parts."""
    protocol_version = "HTTP/1.1"

    def do_GET(self):
        self.send_response(200)
        self.send_header("Transfer-Encoding", "chunked")
        self.end_headers()
        self.wfile.write(b"ffff\r\nthe source")
        self.close_connection = True


class NoHttp(Quiet):
    """Answers with something that is no HTTP."""

    def do_GET(self):
        self.wfile.write(b"the source\n")


@contextlib.contextmanager
def served(directory, handler=Quiet):
    """The address of a server for the files of a directory."""
    with http.server.ThreadingHTTPServer(("127.0.0.1", 0), functools.partial(handler, directory=directory)) as server:
        threading.Thread(target=server.serve_forever, daemon=True).start()
        yield f"http://127.0.0.1:{server.server_port}"
        server.shutdown()


class Fetched(unittest.TestCase):
    def setUp(self):
        scratch = tempfile.TemporaryDirectory()
        self.addCleanup(scratch.cleanup)
        self.world = stand_ins.World(scratch.name)
        self.files = {**self.world.files, **self.world.gcc_files}
        self.first, self.second = self.world.top / "first", self.world.top / "second"
        for directory in (self.first, self.second):
            directory.mkdir()
            for name, data in self.files.items():
                (directory / name).write_bytes(data)
        self.out = self.world.top / "fetched"
        self.one, self.two = (self.enterContext(served(directory)) for directory in (self.first, self.second))
        self.addresses(f"{self.one}/{{file}}", f"{self.two}/{{file}}?of={{name}}-{{version}}")
        self.before = {path.name for path in self.world.top.iterdir()}

    def addresses(self, *addresses):
        for name in ("c-library.json", "gcc.json"):
            self.world.change_record(lambda record: record.update(addresses=list(addresses)), name)

    def fetch(self, *words):
        return self.world.command("sources.py", *(words or (str(self.out),)))

    def refused(self, words, *arguments):
        done = self.fetch(*arguments)
        self.assertEqual(done.returncode, 1, done.stdout + done.stderr)
        self.assertTrue(done.stderr.startswith("sources: refused: "), done.stderr)
        self.assertNotIn("Traceback", done.stderr)
        self.assertIn(words, done.stderr)
        self.assertEqual({path.name for path in self.world.top.iterdir()}, self.before)

    def test_all_files_and_no_other(self):
        done = self.fetch()
        self.assertEqual((done.returncode, done.stderr), (0, ""))
        self.assertEqual({path.name: path.read_bytes() for path in self.out.iterdir()}, self.files)
        self.assertEqual(done.stdout.splitlines()[-1], f"sources: glibc 2.39-0ubuntu8.14 and gcc-13 {stand_ins.LIBGCC}, 7 files in {self.out}")

    def test_the_candidate_takes_them(self):
        self.assertEqual(self.fetch().returncode, 0)
        self.assertEqual(self.world.candidate(str(self.world.out), str(self.out)).returncode, 0)

    def test_the_second_address_when_the_first_has_it_not_or_wrongly(self):
        (self.first / ORIG).unlink()
        (self.first / f"glibc_{stand_ins.LIBC6}.dsc").write_bytes(b"another\n")
        (self.first / "gcc-13_13.3.0.orig.tar.gz").unlink()
        done = self.fetch()
        self.assertEqual(done.returncode, 0, done.stderr)
        self.assertEqual({path.name: path.read_bytes() for path in self.out.iterdir()}, self.files)
        self.assertRegex(done.stdout, rf"(?m)^sources: {re.escape(ORIG)} not from http://\S+: HTTPError: HTTP Error 404")
        self.assertRegex(done.stdout, r"(?m)^sources: \S+\.dsc not from http://\S+: another file$")
        # Each address is asked for the package and the version that the file is of
        for file, of in ((ORIG, f"glibc-{stand_ins.LIBC6}"), ("gcc-13_13.3.0.orig.tar.gz", f"gcc-13-{stand_ins.LIBGCC}")):
            self.assertRegex(done.stdout, rf"(?m)^sources: {re.escape(file)} from http://\S+/{re.escape(file)}\?of={re.escape(of)}$")

    # Review MT-24: both records had the same addresses here, so either could be asked for the other's files.
    def test_each_record_has_its_own_address(self):
        for name, address, directory, others in (("c-library.json", self.one, self.first, self.world.gcc_files), ("gcc.json", self.two, self.second, self.world.files)):
            self.world.change_record(lambda record: record.update(addresses=[f"{address}/{{file}}"]), name)
            for file in others:
                (directory / file).unlink()
        done = self.fetch()
        self.assertEqual((done.returncode, done.stderr), (0, ""))

    def test_other_bytes_from_every_address(self):
        for data in (b"another\n", b"the source\nand more", b"the sourcE\n", b""):
            for directory in (self.first, self.second):
                (directory / ORIG).write_bytes(data)
            with self.subTest(data):
                self.refused(f"{ORIG}: no address has the file with the SHA-256 on record")

    def test_no_more_is_read_than_the_record_says(self):
        address = self.enterContext(served(self.first, Endless))
        self.addresses(address)
        self.refused("no address has the file with the SHA-256 on record")
        self.assertLess(Endless.sent, 32)

    def test_an_answer_that_breaks_off_or_is_no_http(self):
        for handler, words in ((BrokenOff, "IncompleteRead"), (NoHttp, "BadStatusLine")):
            broken = self.enterContext(served(self.first, handler))
            with self.subTest(words):
                self.addresses(broken)
                self.refused("no address has the file with the SHA-256 on record")
                self.assertIn(words, self.fetch().stderr)
                with served(self.second) as whole:
                    self.addresses(broken, f"{whole}/{{file}}")
                    self.assertEqual(self.fetch().returncode, 0)
                shutil.rmtree(self.out)

    def test_files_that_do_not_belong_together(self):
        """Each is the one on record, and the description names another."""
        name, orig = f"glibc_{stand_ins.LIBC6}.dsc", self.world.files[ORIG]
        data = self.world.files[name].replace(stand_ins.digest(orig).encode(), b"0" * 64)
        self.assertNotEqual(data, self.world.files[name])
        for directory in (self.first, self.second):
            (directory / name).write_bytes(data)
        self.world.change_record(lambda record: [one.update(sha256=stand_ins.digest(data), bytes=len(data))
                                                 for one in record["versions"][0]["files"] if one["file"] == name])
        self.refused(f"{name} does not name {ORIG} with the SHA-256 on record")

    def test_from_no_address(self):
        for directory in (self.first, self.second):
            (directory / ORIG).unlink()
        self.refused("404")

    def test_a_c_library_that_is_not_on_record(self):
        self.world.change_record(lambda record: record["versions"][0].update(version="2.39-0ubuntu8.13"))
        self.refused("docs/release/c-library.json has no record of glibc 2.39-0ubuntu8.14")

    def test_a_libgcc_that_is_not_on_record(self):
        self.world.change_record(lambda record: record["versions"][0]["package"].update(version="13.3.0-6ubuntu2~24.04.1"), "gcc.json")
        self.refused(f"docs/release/gcc.json has no record of libgcc-13-dev {stand_ins.LIBGCC}")

    def test_where_they_may_go(self):
        self.refused("it is there already", str(self.first))
        self.refused("inside the checkout", str(self.world.checkout / "sources"))
        self.refused("is not a directory", str(self.world.top / "no/sources"))

    def test_usage(self):
        for words in (["a", "b"], ["--help"], [""]):
            with self.subTest(words):
                done = self.fetch(*words)
                self.assertEqual((done.returncode, done.stdout), (64, ""))
                self.assertIn("usage: ", done.stderr)


class TheRecord(unittest.TestCase):
    """docs/release/c-library.json as it is in this revision."""

    @classmethod
    def setUpClass(cls):
        cls.record = materials.read(RECORD)

    def test_the_release_and_the_development_host(self):
        self.assertIn("the newest release links stays in this list until a newer release is out", self.record["keep"])
        self.assertEqual([one["version"] for one in self.record["versions"]], ["2.39-0ubuntu8.14", "2.43-2ubuntu2.9"], self.record["keep"])
        self.assertEqual((self.record["package"], self.record["source"]), ("libc6-dev", "glibc"))

    def test_the_source_files_of_each_version(self):
        for one in self.record["versions"]:
            version, upstream = one["version"], one["version"].partition("-")[0]
            with self.subTest(version):
                self.assertEqual([file["file"] for file in one["files"]], [
                    f"glibc_{version}.dsc", f"glibc_{upstream}.orig.tar.xz", f"glibc_{upstream}.orig.tar.xz.asc", f"glibc_{version}.debian.tar.xz"])
                for file in one["files"]:
                    self.assertRegex(file["sha256"], r"\A[0-9a-f]{64}\Z")
                self.assertTrue(all(file["bytes"] > 0 for file in one["files"]))

    def test_every_file_that_may_be_linked_from_a_package_has_its_digest(self):
        """Review R136-8. components.json has the names, and the records the digests, of the same files."""
        listed = {name: one["files"] for one in json.loads((RECORD.parent / "components.json").read_text(encoding="utf-8"))["components"] for name in one.get("packages", ())}
        entries = [one for name in ("c-library.json", "gcc.json") for one in json.loads((RECORD.parent / name).read_text(encoding="utf-8"))["versions"]]
        self.assertEqual([(one["package"]["name"], one["package"]["version"]) for one in entries], [
            ("libc6-dev", "2.39-0ubuntu8.14"), ("libc6-dev", "2.43-2ubuntu2.9"), ("libgcc-13-dev", "13.3.0-6ubuntu2~24.04.2"), ("libgcc-15-dev", "15.2.0-16ubuntu1")])
        self.assertEqual({one["package"]["name"] for one in entries}, set(listed))
        for one in entries:
            package = one["package"]
            with self.subTest(package["name"], version=package["version"]):
                self.assertEqual([[name for name in package["linked"] if fnmatch.fnmatchcase(name, pattern)] for pattern in listed[package["name"]]],
                                 [[pattern.replace("2.*", package["version"].partition("-")[0])] for pattern in listed[package["name"]]])
                self.assertEqual(len(package["linked"]), len(listed[package["name"]]))
                for digest in (package["sha256"], *package["linked"].values()):
                    self.assertRegex(digest, r"\A[0-9a-f]{64}\Z")
                self.assertIn("signed index", one["digests_from"])
                self.assertNotIn("installed", one["digests_from"])
        self.assertEqual([one["version"] for one in self.record["versions"]], [one["package"]["version"] for one in entries[:2]])

    def test_where_gccs_source_is(self):
        """Review MT-14. sources.py fetches these, and a release has them. The package says what source it is built from."""
        gcc = materials.read(RECORD.parent / "gcc.json")
        # Launchpad keeps the files of a version that a newer one has replaced; the archive does not
        self.assertEqual(gcc["addresses"], ["https://launchpad.net/ubuntu/+archive/primary/+sourcefiles/{name}/{version}/{file}"])
        for one in gcc["versions"]:
            source, package = one["source"], one["package"]
            with self.subTest(package["name"]):
                self.assertEqual((source["name"], source["version"]), (package["name"].replace("libgcc-", "gcc-").removesuffix("-dev"), package["version"]))
                upstream = source["version"].rpartition("-")[0]
                self.assertEqual([file["file"] for file in source["files"]], [
                    f"{source['name']}_{upstream}.orig.tar.gz", *(f"{source['name']}_{source['version']}.{end}" for end in ("debian.tar.xz", "dsc"))])
                for file in source["files"]:
                    self.assertEqual(sorted(file), ["bytes", "file", "sha256"])
                    self.assertRegex(file["sha256"], r"\A[0-9a-f]{64}\Z")
                    self.assertGreater(file["bytes"], 0)
                self.assertIn("Sources", one["digests_from"])

    def test_where_to_ask_for_each_version_that_a_release_may_link(self):
        self.assertEqual([(one["ecosystem"], one["open_asked"]) for one in self.record["versions"]], [("Ubuntu:24.04:LTS", "2026-12-31"), (None, None)])
        self.assertIsNone(self.record["versions"][1]["open"])
        self.assertEqual(self.record["osv"], "https://api.osv.dev/v1/query")

    def test_the_open_entries_wait_for_the_owner(self):
        entries = self.record["versions"][0]["open"]
        self.assertEqual([(one["id"], one["accepted"]) for one in entries], [
            ("CVE-2016-20013", None), ("CVE-2026-121757", None), ("CVE-2026-145112", None)])
        # ChatGPT's decision: `not affected` is for the exact candidate to show, and of the converter nobody says it
        shows = {"result": "not yet shown", "a_candidate_shows": "not affected"}
        self.assertEqual([one["assessment"] for one in entries], [shows, {"result": "no reachable path demonstrated; uncertainty remains", "a_candidate_shows": None}, shows])
        self.assertNotIn("not affected", json.dumps([{**one, "assessment": None} for one in entries]))
        for word in ("--trace", "--trace-symbol", "`<internal>: reference to NAME`", "ar t", "never from silence", "`given_for`", "`fixed_by_glibc` and whole `assessment`, `a_candidate_shows` with it", "the entry's own name", "counts for nothing",
                     "When a field is not there", "`day`, such as 2027-01-02", "one line", "Whether the words say yes and whether the day has come is for the reviewer", "not tied to a release",
                     "each one line without `<`", "When the evidence on what is reached gets weaker, the assessment is made again, also when its summary would stay the same"):
            self.assertIn(word, self.record["assessment_and_acceptance"])
        # ChatGPT's review of #147: that it is uncertain stays said in plain words
        self.assertIn("whether the converter can be reached stays uncertain", entries[1]["reached"])
        for one in entries:
            for key in ("ubuntu", "about", "in_the_executable", "reached", "not_linked", "not_referred_to"):
                self.assertTrue(one[key], f"{one['id']}: {key}")
            self.assertTrue(all(re.fullmatch(r"[a-z0-9_-]+\.o", member) for member in one["not_linked"]))
            self.assertTrue(all(re.fullmatch(r"[A-Za-z0-9_]+", symbol) for symbol in one["not_referred_to"]))
        self.assertEqual([(one["fixed_by_glibc"] or "")[:40] for one in entries], [
            "", "291aa680d8d24fe391e49f2c3b08dd8228e769da", "99bab4aa753d28c8fa081ba67063dc9b07b54f0c"])

    def test_no_name_goes_from_an_entry(self):
        """A candidate looks for each of them. None goes because another one
        covers it: in another link one may be there without the others (review
        MT-24). glibc's own members open files by a name that is not for others,
        _IO_new_fopen, and fopen has more names in the same member (reviews MT-5
        and MT-12). An acceptance leaves the names out, so each version's are
        held here (review MT-33); a new entry gets a line of its own."""
        wanted = {"CVE-2016-20013": "sha256-crypt.o sha512-crypt.o crypt crypt_r",
                  "CVE-2026-121757": "iconv_open.o newlocale.o uselocale.o setlocale iconv_open newlocale uselocale "
                                     "fopen fopen64 _IO_fopen _IO_fopen64 __new_fopen __fopen_internal freopen freopen64 setmntent",
                  "CVE-2026-145112": "regex.o rpmatch.o regcomp regexec re_search re_match rpmatch"}
        seen = [(one["version"], entry) for one in self.record["versions"] for entry in one["open"] or ()]
        self.assertTrue(seen)
        for version, entry in seen:
            with self.subTest(entry["id"], version=version):
                self.assertIn(entry["id"], wanted)
                self.assertLessEqual(set(wanted[entry["id"]].split()), {*entry["not_linked"], *entry["not_referred_to"]})


if __name__ == "__main__":
    unittest.main()
