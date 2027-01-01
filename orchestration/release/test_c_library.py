"""Tests of the command that asks OSV about the C library, against a server
of this test's own. The answers have the shape that OSV gave on 2026-12-31.
"""

import http.server
import json
import pathlib
import sys
import tempfile
import threading
import unittest

HERE = pathlib.Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))

import stand_ins  # noqa: E402  (Python runs with -I, which leaves this directory out)

VERSION, PACKAGE = stand_ins.LIBC6, {"name": "glibc", "ecosystem": "Ubuntu:24.04:LTS"}
REGEX = {"id": "UBUNTU-CVE-2026-145112", "upstream": ["CVE-2026-145112"], "affected": [
    {"package": PACKAGE, "ranges": [{"type": "ECOSYSTEM", "events": [{"introduced": "0"}]}]}]}
OTHER = {"id": "UBUNTU-CVE-2026-146837", "upstream": ["CVE-2026-146837"], "related": ["USN-9923-1"]}
NOTICE = {"id": "USN-9923-1", "upstream": ["CVE-2026-146837", "UBUNTU-CVE-2026-146837"], "related": ["UBUNTU-CVE-2026-146837"]}


class Osv(http.server.ThreadingHTTPServer):
    """Answers by the version it is asked about, and keeps the questions."""

    def __init__(self):
        super().__init__(("127.0.0.1", 0), Answering)
        self.answers, self.questions = {"0": {"vulns": [OTHER]}}, []
        threading.Thread(target=self.serve_forever, daemon=True).start()


class Answering(http.server.BaseHTTPRequestHandler):
    def do_POST(self):
        question = json.loads(self.rfile.read(int(self.headers["Content-Length"])))
        self.server.questions.append(question)
        answer = self.server.answers.get(question["version"], {})
        if isinstance(answer, list):
            answer = answer[int(question.get("page_token", "0"))]
        self.send_response(503 if answer is None else 200)
        self.end_headers()
        self.wfile.write(answer if isinstance(answer, bytes) else json.dumps(answer).encode())

    def log_message(self, *_):
        pass


class Asked(unittest.TestCase):
    def setUp(self):
        scratch = tempfile.TemporaryDirectory()
        self.addCleanup(scratch.cleanup)
        self.world, self.osv = stand_ins.World(scratch.name), Osv()
        self.addCleanup(self.osv.server_close)
        self.addCleanup(self.osv.shutdown)
        self.world.change_record(lambda record: record.update(osv=f"http://127.0.0.1:{self.osv.server_port}/v1/query"))

    def ask(self, status, *words, fault=""):
        done = self.world.command("c_library.py", *words, fault=fault)
        self.assertEqual(done.returncode, status, done.stdout + done.stderr)
        self.assertNotIn("Traceback", done.stderr)
        return done.stdout if status == 0 else done.stderr

    def accept(self, words="by the owner on 2027-01-02"):
        """Puts an acceptance of each entry on record, given for the entry as it is."""
        self.world.change_record(lambda record: [one.update(accepted=words and {"words": words, "given_for": {"about": one["about"], "result": one["assessment"]["result"]}})
                                                 for one in record["versions"][0]["open"]])

    def test_no_entry_and_none_on_record(self):
        self.world.change_record(lambda record: record["versions"][0].update(open=[]))
        self.assertEqual(self.ask(0), f"c-library: glibc {VERSION}: OSV has no entry but those accepted on record\n")
        self.assertEqual(self.osv.questions, [{"version": "0", "package": PACKAGE}, {"version": VERSION, "package": PACKAGE}])

    # Finding CW-1: each of these answers gave status 0, also when nobody had accepted anything.
    def test_an_entry_on_record_that_osv_does_not_return(self):
        crypt = {"id": "CVE-2016-20013", "about": "crypt", "assessment": {"result": "no way", "a_candidate_shows": None}, "accepted": None}
        gone = "{}: on record, and OSV does not return it for glibc " + VERSION
        both = [gone.format("CVE-2026-145112"), gone.format("CVE-2016-20013")]
        self.world.change_record(lambda record: record["versions"][0]["open"].append(crypt))
        for accepted in ("by the owner on 2027-01-02", None):
            self.accept(accepted)
            for case, answer, lines in (
                    ("an empty answer", {}, both),
                    ("an empty list", {"vulns": []}, both),
                    ("a part of it", {"vulns": [REGEX]}, both[1:]),
                    ("a last page that is empty", [{"vulns": [REGEX], "next_page_token": "1"}, {}], both[1:]),
                    ("a last page that is not named", [{"vulns": [REGEX]}, {"vulns": [{"id": "UBUNTU-CVE-2016-20013"}]}], both[1:])):
                self.osv.answers[VERSION] = answer
                for words in ([], ["--rehearsal"]):
                    with self.subTest(case, accepted=accepted, words=words):
                        said = self.ask(1, *words).splitlines()
                        waiting = [] if accepted or words or len(lines) == 2 else ["CVE-2026-145112: not accepted: regcomp. Assessment: not yet shown"]
                        self.assertEqual(said, ["c-library: refused:", *lines, *waiting])
            self.osv.answers[VERSION] = [{"vulns": [REGEX], "next_page_token": "1"}, {"vulns": [{"id": "UBUNTU-CVE-2016-20013"}]}]
            self.assertEqual(len(self.ask(0, "--rehearsal").splitlines()), 3)

    def test_an_entry_that_is_accepted(self):
        self.osv.answers[VERSION] = {"vulns": [REGEX]}
        self.accept()
        self.assertEqual(self.ask(0).splitlines()[0], "c-library: CVE-2026-145112: accepted: by the owner on 2027-01-02. Assessment: not yet shown")

    def test_an_entry_that_is_not_accepted(self):
        self.osv.answers[VERSION] = {"vulns": [REGEX]}
        for words in ("", None):
            with self.subTest(words):
                self.accept(words)
                self.assertEqual(self.ask(1), "c-library: refused:\nCVE-2026-145112: not accepted: regcomp. Assessment: not yet shown\n")

    def test_an_acceptance_without_an_assessment_counts_for_nothing(self):
        """ChatGPT's decision: the two stand apart, and an entry without the
        first blocks a release, whatever the second says."""
        self.osv.answers[VERSION] = {"vulns": [REGEX]}
        for accepted in ("by the owner on 2027-01-02", None):
            self.world.change_record(lambda record: record["versions"][0]["open"][0].update(assessment={"result": "not yet shown", "a_candidate_shows": None}))
            self.accept(accepted)
            for assessment in (None, {"result": "", "a_candidate_shows": None}):
                self.world.change_record(lambda record: record["versions"][0]["open"][0].update(assessment=assessment))
                for words in ([], ["--rehearsal"]):
                    with self.subTest(accepted=accepted, assessment=assessment, words=words):
                        self.assertEqual(self.ask(1, *words).splitlines()[:2], ["c-library: refused:", "CVE-2026-145112: not accepted: there is no assessment of it on record"])

    # Finding CW-14: once accepted, an entry could be called reachable, and a release went on.
    def test_an_acceptance_counts_for_the_assessment_that_the_owner_was_shown(self):
        self.osv.answers[VERSION] = {"vulns": [REGEX]}
        then, words = {"about": "regcomp", "result": "not yet shown"}, "by the owner on 2027-01-02"
        given = {"words": words, "given_for": then}
        other, unsaid = ("the acceptance was given for another assessment. Today: ", "the acceptance on record does not say what it was given for. Today: ")
        for case, now, accepted, reason in (
                ("both as they were", then, given, None),
                ("another result", {**then, "result": "reachable"}, given, other),
                ("another about", {**then, "about": "regcomp, and in the executable"}, given, other),
                ("no such field", then, {"words": words}, unsaid),
                ("words alone, as the record had them before", then, words, unsaid),
                ("half of it", then, {"words": words, "given_for": {"about": "regcomp"}}, unsaid),
                ("the other half", then, {"words": words, "given_for": {"result": "not yet shown"}}, unsaid),
                ("no text", then, {"words": words, "given_for": "regcomp. Assessment: not yet shown"}, unsaid),
                ("a list of texts", then, {"words": words, "given_for": {"about": ["regcomp"], "result": ["not yet shown"]}}, unsaid),
                ("true", then, {"words": words, "given_for": True}, unsaid),
                ("no words", then, {"given_for": then}, unsaid)):
            self.world.change_record(lambda record: record["versions"][0]["open"][0].update(
                about=now["about"], assessment={"result": now["result"], "a_candidate_shows": None}, accepted=accepted))
            today = f"CVE-2026-145112: not accepted: {reason}{now['about']}. Assessment: {now['result']}"
            with self.subTest(case):
                if reason is None:
                    for asked in ([], ["--rehearsal"]):
                        self.assertEqual(self.ask(0, *asked).splitlines()[0], f"c-library: CVE-2026-145112: accepted: {words}. Assessment: not yet shown")
                else:
                    self.assertEqual(self.ask(1), f"c-library: refused:\n{today}\n")
                    self.assertEqual(self.ask(0, "--rehearsal").splitlines(), [
                        f"c-library: {today}", f"c-library: glibc {VERSION}: OSV has no entry but those on record. Not accepted: 1. A release stops here, and a rehearsal goes on"])

    def test_a_rehearsal_goes_on_with_an_entry_that_is_not_accepted(self):
        self.osv.answers[VERSION] = {"vulns": [REGEX]}
        for words in (["--rehearsal"], ["--rehearsal", VERSION]):
            self.assertEqual(self.ask(0, *words).splitlines(), [
                "c-library: CVE-2026-145112: not accepted: regcomp. Assessment: not yet shown",
                f"c-library: glibc {VERSION}: OSV has no entry but those on record. Not accepted: 1. A release stops here, and a rehearsal goes on"])
        self.accept()
        self.assertEqual(self.ask(0, "--rehearsal"), self.ask(0))

    def test_an_entry_on_record_that_has_a_fix_by_now(self):
        """By the entry itself, or by a notice of Ubuntu's that names it."""
        fixed = {"package": PACKAGE, "ranges": [{"type": "ECOSYSTEM", "events": [{"introduced": "0"}, {"fixed": "2.39-0ubuntu8.15"}]}]}
        notice = {"id": "USN-1-1", "upstream": ["CVE-2026-145112", "UBUNTU-CVE-2026-145112"], "affected": [fixed]}
        for accepted in ("by the owner on 2027-01-02", None):
            self.accept(accepted)
            second = {**fixed, "ranges": [*REGEX["affected"][0]["ranges"], *fixed["ranges"]]}
            for answer in ([{**REGEX, "affected": [fixed]}], [{**REGEX, "affected": [second]}], [REGEX, notice], [notice, REGEX]):
                self.osv.answers[VERSION] = {"vulns": answer}
                for words in ([], ["--rehearsal"]):
                    with self.subTest(accepted=accepted, words=words, first=answer[0]["id"]):
                        self.assertIn("CVE-2026-145112: there is a fix for it in 2.39-0ubuntu8.15\n", self.ask(1, *words))

    def test_a_fix_for_another_release_or_package_is_none(self):
        self.accept()
        for package in ({**PACKAGE, "ecosystem": "Ubuntu:26.04:LTS"}, {**PACKAGE, "ecosystem": "Ubuntu:Pro:24.04:LTS"}, {**PACKAGE, "name": "eglibc"}):
            other = {"package": package, "ranges": [{"type": "ECOSYSTEM", "events": [{"introduced": "0"}, {"fixed": "2.43-2ubuntu2.9"}]}]}
            self.osv.answers[VERSION] = {"vulns": [{**REGEX, "affected": [other, *REGEX["affected"]]}]}
            with self.subTest(package):
                self.assertIn("accepted: by the owner", self.ask(0))

    def test_what_stops_a_rehearsal_too(self):
        self.osv.answers[VERSION] = {"vulns": [REGEX, OTHER]}
        self.assertEqual(self.ask(1, "--rehearsal"), f"c-library: refused:\nCVE-2026-146837: OSV has it for glibc {VERSION}, and it is not on record\n")
        self.assertIn("no record of glibc", self.ask(1, "--rehearsal", "2.39-0ubuntu8.12"))
        self.osv.answers[VERSION] = b"<html>"
        self.assertIn("nothing can be said", self.ask(2, "--rehearsal"))
        self.osv.answers["0"] = {}
        self.assertIn("does not know the package", self.ask(2, "--rehearsal"))

    def test_an_entry_that_is_not_on_record(self):
        self.accept()
        for name, entry in (("CVE-2026-146837", OTHER), ("CVE-2026-146837", NOTICE), ("USN-1-1", {"id": "USN-1-1"}),
                            ("CVE-2026-1", {"id": "GHSA-x", "aliases": ["CVE-2026-1"]})):
            with self.subTest(entry["id"]):
                self.osv.answers[VERSION] = {"vulns": [REGEX, entry]}
                self.assertEqual(self.ask(1), f"c-library: refused:\n{name}: OSV has it for glibc {VERSION}, and it is not on record\n")

    # Finding CW-7: the line of the first two days was the same, so nobody was told of the fix.
    def test_the_line_changes_on_the_day_that_what_it_says_does(self):
        """An entry, then its fix, a second fix, and both withdrawn: by the
        entry itself and by a notice of Ubuntu's, on record or not."""
        def day(entry, *fixes):
            events = [{"introduced": "0"}, *({"fixed": version} for version in fixes)]
            return {**entry, "affected": [{"package": PACKAGE, "ranges": [{"type": "ECOSYSTEM", "events": events}]}]}
        new, old = "CVE-2026-146837: ", "CVE-2026-145112: "
        unknown = f"{new}OSV has it for glibc {VERSION}, and it is not on record"
        fix, second = "there is a fix for it in 2.39-0ubuntu8.15", "there is a fix for it in 2.39-0ubuntu8.15, 2.39-0ubuntu8.16"
        for case, first, entry, lines in (
                ("not on record", [], OTHER, [unknown, f"{unknown}; {fix}", f"{unknown}; {second}", unknown]),
                ("not on record, by a notice", [OTHER], NOTICE, [unknown, f"{unknown}; {fix}", f"{unknown}; {second}", unknown]),
                ("on record", [], REGEX, ["", old + fix, old + second, ""])):
            for words in ([], ["--rehearsal"]):
                for fixes, line in zip(([], ["2.39-0ubuntu8.15"], ["2.39-0ubuntu8.16", "2.39-0ubuntu8.15"], []), lines, strict=True):
                    with self.subTest(case, words=words, fixes=fixes):
                        self.osv.answers[VERSION] = {"vulns": [*([] if entry is REGEX else [REGEX]), *first, day(entry, *fixes)]}
                        waiting = [] if words else ["CVE-2026-145112: not accepted: regcomp. Assessment: not yet shown"]
                        if line or waiting:
                            self.assertEqual(self.ask(1, *words).splitlines(), ["c-library: refused:", *([line] if line else []), *waiting])
                        else:
                            self.ask(0, *words)

    def test_an_entry_on_a_later_page(self):
        self.osv.answers[VERSION] = [{"vulns": [], "next_page_token": "1"}, {"next_page_token": "2"}, {"vulns": [OTHER]}]
        self.assertIn("CVE-2026-146837", self.ask(1))
        self.assertEqual([question.get("page_token") for question in self.osv.questions], [None, None, "1", "2"])

    def test_pages_without_an_end(self):
        self.osv.answers[VERSION] = [{"next_page_token": "0"}]
        self.assertIn("more than 20 pages", self.ask(2))

    def test_a_package_that_osv_does_not_know(self):
        self.osv.answers["0"] = {}
        self.assertIn("OSV has no entry on version 0 of glibc in Ubuntu:24.04:LTS, so it does not know the package", self.ask(2))

    def test_no_answer_that_can_be_read(self):
        for answer in (b'{"code": 3, "message": "no"}', b'{"vulnerabilities": []}', b'{"vulns": [], "error": "a part"}', None, b"", b"<html>", b"[]", b"null", b'{"vulns": 1}', b'{"vulns": [1]}', b'{"vulns": [{}]}', b"\xff"):
            for version in ("0", VERSION):
                with self.subTest(answer=answer, version=version):
                    self.osv.answers = {"0": {"vulns": [OTHER]}, version: answer}
                    self.assertTrue(self.ask(2).startswith("c-library: nothing can be said: http://127.0.0.1:"))

    def test_a_name_or_a_version_that_is_more_than_a_word(self):
        """A line of the answer's own making could pass for one of ours."""
        fixed = {"package": PACKAGE, "ranges": [{"type": "ECOSYSTEM", "events": [{"fixed": "1\nCVE-1: accepted"}]}]}
        for entry in ({"id": "CVE-2027-1: not accepted"}, {"id": "X\nCVE-2027-1"}, {"id": ""}, {**OTHER, "affected": [fixed]}):
            with self.subTest(entry["id"]):
                self.osv.answers[VERSION] = {"vulns": [REGEX, entry]}
                self.assertRegex(self.ask(2), r"^c-library: nothing can be said: \S+: ValueError: not one word: '[^\n]*'\n$")

    def test_nobody_answers(self):
        self.world.change_record(lambda record: record.update(osv="http://127.0.0.1:1/"))
        self.assertIn("nothing can be said", self.ask(2))

    def test_another_version_than_the_installed_one(self):
        self.world.change_record(lambda record: record["versions"].append({**record["versions"][0], "version": "2.39-0ubuntu8.15"}))
        self.osv.answers["2.39-0ubuntu8.15"] = {"vulns": [OTHER]}
        self.assertIn("CVE-2026-146837", self.ask(1, "2.39-0ubuntu8.15"))
        self.osv.answers[VERSION] = {"vulns": [REGEX]}
        self.accept()
        self.ask(0)

    def test_a_version_that_is_not_on_record(self):
        self.assertIn("no record of glibc 2.39-0ubuntu8.12", self.ask(1, "2.39-0ubuntu8.12"))
        self.assertIn("no record of glibc 2.39-0ubuntu8.12", self.ask(1, fault="the installed C library is another version"))
        self.assertEqual(self.osv.questions, [])

    def test_a_version_that_is_not_for_a_release(self):
        self.world.change_record(lambda record: record["versions"][0].update(ecosystem=None, open=None))
        self.assertIn("it is not for a release", self.ask(2))
        self.assertEqual(self.osv.questions, [])

    def test_usage(self):
        for words in (["a", "b"], ["--help"], [""], ["--rehearsal", "a", "b"], ["--rehearsal", ""], ["a", "--rehearsal"], ["--rehearsal"] * 2):
            with self.subTest(words):
                self.assertIn("usage: ", self.ask(64, *words))


if __name__ == "__main__":
    unittest.main()
