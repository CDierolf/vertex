"""Tests of the release gate, gate.py, against a stand-in for GitHub's API.

    python3 -I orchestration/release/test_gate.py

The stand-in is a server on this machine. Its answers have the shape that
GitHub's had on 2026-12-31, cut down to the fields that the gate reads, so
that `test_no_answer_with_a_field_missing_or_wrong_passes` can take each of
them away in turn. No test asks GitHub anything.
"""

import contextlib
import copy
import http.server
import io
import json
import pathlib
import subprocess
import sys
import tempfile
import threading
import unittest

sys.dont_write_bytecode = True
HERE = pathlib.Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))

import gate  # noqa: E402  (Python runs with -I, which leaves this directory out)

OWNER, CLAUDE, CHATGPT = "someone", "vertex-claude-bot[bot]", "vertex-chatgpt-bot[bot]"
REPOSITORY, TOKEN = f"{OWNER}/vertex", "a-token-that-is-never-printed"
HEAD, EARLIER, OTHER = "a" * 40, "b" * 40, "c" * 40
PASSED, REFUSED, UNKNOWN = 0, 1, 2


def review(login, state, commit=HEAD):
    return {"user": login and {"login": login}, "state": state, "commit_id": commit}


def reviewer(login, kind="User"):
    return {"type": kind, "reviewer": {"login": login}}


def environment(name, *reviewers):
    rules = [{"type": "required_reviewers", "reviewers": list(reviewers)}] if reviewers else []
    return {"name": name, "protection_rules": rules}


class GitHub(http.server.BaseHTTPRequestHandler):
    """Gives `answers[path]`: a status, headers and a body for each page."""

    answers, asked = {}, []

    def do_GET(self):
        path, _, query = self.path.partition("?")
        self.asked.append((self.command, self.path, dict(self.headers)))
        page = int(query.rpartition("page=")[2]) if query.startswith("page=") else 1
        pages = self.answers.get(path)
        status, headers, body = pages[page - 1] if pages else (404, {}, b'{"message": "Not Found"}')
        self.send_response(status)
        for name, value in headers.items():
            self.send_header(name, value)
        self.send_header("Content-Length", str(len(body)))
        self.end_headers()
        self.wfile.write(body)

    def log_message(self, *_):
        pass


class Gate(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.server = http.server.ThreadingHTTPServer(("127.0.0.1", 0), GitHub)
        threading.Thread(target=cls.server.serve_forever, daemon=True).start()
        cls.api = f"http://127.0.0.1:{cls.server.server_port}"
        cls.directory = tempfile.TemporaryDirectory()
        cls.root = pathlib.Path(cls.directory.name)
        cls.git("init", "-q")
        (cls.root / "Cargo.toml").write_text('[workspace.package]\nversion = "0.1.0"\n')
        cls.commit = cls.committed()
        (cls.root / "Cargo.toml").write_text("[workspace]\n")
        cls.without_version = cls.committed()
        # What lies in the checkout is not what the commit has.
        (cls.root / "Cargo.toml").write_text('[workspace.package]\nversion = "9.9.9"\n')
        cls.addClassCleanup(cls.directory.cleanup)
        cls.addClassCleanup(cls.server.server_close)
        cls.addClassCleanup(cls.server.shutdown)
        cls.addClassCleanup(setattr, gate, "ROOT", gate.ROOT)
        gate.ROOT = cls.root

    @classmethod
    def git(cls, *arguments):
        identity = ("-c", "user.name=test", "-c", "user.email=test@example.invalid", "-c", "commit.gpgsign=false")
        done = subprocess.run(["git", "-C", str(cls.root), *identity, *arguments], check=True, capture_output=True, text=True)
        return done.stdout.strip()

    @classmethod
    def committed(cls):
        cls.git("add", "Cargo.toml")
        cls.git("commit", "-q", "-m", "test")
        return cls.git("rev-parse", "HEAD")

    def setUp(self):
        """GitHub's answers for a commit that may be released."""
        repository = f"/repos/{REPOSITORY}"
        self.compare = f"{repository}/compare/{self.commit}...main"
        self.pulls = f"{repository}/commits/{self.commit}/pulls"
        self.reviews = f"{repository}/pulls/7/reviews"
        self.runs = f"{repository}/actions/workflows/ci.yml/runs"
        self.environments = f"{repository}/environments"
        self.values = {
            self.compare: {"merge_base_commit": {"sha": self.commit}},
            self.pulls: [{
                "number": 7, "merged_at": "2026-12-31T00:00:00Z", "merge_commit_sha": self.commit,
                "user": {"login": CLAUDE}, "head": {"sha": HEAD},
                "base": {"ref": "main", "repo": {"full_name": REPOSITORY}}}],
            self.reviews: [review(CHATGPT, "APPROVED")],
            self.runs: {"total_count": 1, "workflow_runs": [{
                "path": ".github/workflows/ci.yml", "event": "push", "head_branch": "main",
                "head_sha": self.commit, "status": "completed", "conclusion": "success"}]},
            self.environments: {"total_count": 1, "environments": [environment("release", reviewer(OWNER))]},
        }
        self.raw = {}

    def run_gate(self, tag="v0.1.0", commit=None, **changes):
        GitHub.answers = {path: [(200, {}, json.dumps(value).encode())] for path, value in self.values.items()} | self.raw
        GitHub.asked = []
        variables = {"GH_TOKEN": TOKEN, "GITHUB_REPOSITORY": REPOSITORY, "GITHUB_API_URL": self.api} | changes
        arguments = ["--commit", commit or self.commit] + (["--tag", tag] if tag is not None else [])
        with contextlib.redirect_stdout(io.StringIO()) as out:
            status = gate.main(arguments, {name: value for name, value in variables.items() if value is not None})
        self.said = out.getvalue()
        self.assertNotIn(TOKEN, self.said)
        return status

    def refused(self, *reasons, **options):
        self.assertEqual(self.run_gate(**options), REFUSED, self.said)
        for reason in reasons:
            self.assertRegex(self.said, f"(?m)^refused: .*{reason}")
        self.assertRegex(self.said, r"(?m)^gate: REFUSED\b.*\n\Z")

    def unknown(self, *reasons, **options):
        self.assertEqual(self.run_gate(**options), UNKNOWN, self.said)
        for reason in reasons:
            self.assertRegex(self.said, f"(?m)^unknown: .*{reason}")
        self.assertRegex(self.said, r"(?m)^gate: NOTHING CAN BE SAID\b.*\n\Z")

    # What passes.

    def test_a_release(self):
        self.assertEqual(self.run_gate(), PASSED, self.said)
        self.assertEqual(self.said.count("\nok: ") + self.said.startswith("ok: "), 5, self.said)
        self.assertTrue(self.said.endswith(f"gate: PASSED for v0.1.0 at {self.commit}\n"), self.said)

    def test_a_rehearsal_asks_everything_but_the_tags_name(self):
        self.assertEqual(self.run_gate(tag=None), PASSED, self.said)
        self.assertEqual(self.said.count("\nok: ") + self.said.startswith("ok: "), 4, self.said)
        self.assertTrue(self.said.endswith(f"gate: PASSED for a rehearsal, no tag, at {self.commit}\n"), self.said)

    def test_it_only_reads_and_sends_the_token_and_the_version(self):
        self.run_gate()
        self.assertEqual(len(GitHub.asked), 5)
        for method, _, headers in GitHub.asked:
            self.assertEqual((method, headers["Authorization"], headers["X-Github-Api-Version"]),
                             ("GET", f"Bearer {TOKEN}", "2026-03-10"))

    # The tag and the version.

    def test_a_tag_that_is_not_v_and_the_version(self):
        for tag in ("", "v0.1.1", "0.1.0", "v0.1.0-rc.1", "v0.1", "vv0.1.0", "v9.9.9"):
            with self.subTest(tag):
                self.refused("v0\\.1\\.0", tag=tag)

    def test_a_commit_whose_version_cannot_be_read(self):
        for commit, reason in ((self.without_version, "names no version"), (OTHER, "cannot be read")):
            with self.subTest(reason):
                self.commit = commit
                self.setUp()
                self.unknown(f"Cargo.toml {reason}")

    # The commit on main.

    def test_a_commit_that_is_not_on_main(self):
        self.values[self.compare]["merge_base_commit"]["sha"] = OTHER
        self.refused("not on main")

    # The pull request.

    def test_a_commit_that_no_pull_request_merged(self):
        merged = self.values[self.pulls][0]
        for name, change in {
            "open": {"merged_at": None},
            "merged as another commit": {"merge_commit_sha": OTHER},
            "into another branch": {"base": {"ref": "next", "repo": {"full_name": REPOSITORY}}},
            "in another repository": {"base": {"ref": "main", "repo": {"full_name": "else/vertex"}}},
        }.items():
            with self.subTest(name):
                self.values[self.pulls] = [merged | change]
                self.refused("no pull request")
        self.values[self.pulls] = []
        self.refused("no pull request")

    def test_a_commit_that_two_pull_requests_merged(self):
        self.values[self.pulls] *= 2
        self.refused("2 pull requests")

    # Its approval.

    def test_reviews_that_are_no_approval_of_the_last_head(self):
        for name, reviews in {
            "none": [],
            "a comment": [review(CHATGPT, "COMMENTED")],
            "the author's own": [review(CLAUDE, "APPROVED")],
            "of an earlier head": [review(CHATGPT, "APPROVED", EARLIER)],
            "taken back": [review(CHATGPT, "APPROVED"), review(CHATGPT, "CHANGES_REQUESTED")],
            "dismissed": [review(CHATGPT, "DISMISSED")],
            "beside changes that the owner asks for": [review(OWNER, "CHANGES_REQUESTED", EARLIER), review(CHATGPT, "APPROVED")],
            "followed by a state that is not known": [review(CHATGPT, "APPROVED"), review(CHATGPT, "RETRACTED")],
            "followed by one of an earlier head": [review(CHATGPT, "APPROVED"), review(CHATGPT, "APPROVED", EARLIER)],
            # Anybody may approve in a public repository, and register a name like the bot's.
            "an outsider's": [review("outsider", "APPROVED")],
            "a user's with the bot's name": [review("vertex-chatgpt-bot", "APPROVED")],
            "a deleted account's": [review(None, "APPROVED")],
        }.items():
            with self.subTest(name):
                self.values[self.reviews] = reviews
                self.refused("#7 .*approv")

    def test_reviews_that_are_an_approval_of_the_last_head(self):
        for name, reviews in {
            "the other vendor's": [review(CHATGPT, "APPROVED")],
            "the owner's": [review(OWNER, "APPROVED")],
            "after changes requested": [review(CHATGPT, "CHANGES_REQUESTED", EARLIER), review(CHATGPT, "APPROVED")],
            "with a comment after it": [review(CHATGPT, "APPROVED"), review(CHATGPT, "COMMENTED")],
            "beside others": [review("outsider", "CHANGES_REQUESTED"), review(CHATGPT, "APPROVED"), review(None, "COMMENTED")],
        }.items():
            with self.subTest(name):
                self.values[self.reviews] = reviews
                self.assertEqual(self.run_gate(), PASSED, self.said)

    def test_the_other_vendor_approves_what_chatgpt_wrote(self):
        self.values[self.pulls][0]["user"]["login"] = CHATGPT
        self.refused("#7 .*approv")
        self.values[self.reviews] = [review(CLAUDE, "APPROVED")]
        self.assertEqual(self.run_gate(), PASSED, self.said)

    def test_a_vendor_approves_what_an_outsider_wrote(self):
        self.values[self.pulls][0]["user"]["login"] = "outsider"
        self.assertEqual(self.run_gate(), PASSED, self.said)
        self.values[self.reviews] = [review("outsider", "APPROVED")]
        self.refused("#7 .*approv")

    # CI.

    def test_a_commit_that_ci_did_not_pass(self):
        passed = self.values[self.runs]["workflow_runs"][0]
        for name, change in {
            "failed": {"conclusion": "failure"},
            "cancelled": {"conclusion": "cancelled"},
            "skipped": {"conclusion": "skipped"},
            "still running": {"status": "in_progress", "conclusion": None},
            "another workflow": {"path": ".github/workflows/other.yml"},
            "a pull request's run": {"event": "pull_request"},
            "another branch's run": {"head_branch": "next"},
            "another commit's run": {"head_sha": OTHER},
        }.items():
            with self.subTest(name):
                self.values[self.runs]["workflow_runs"] = [passed | change]
                self.refused("CI")
        self.values[self.runs] = {"total_count": 0, "workflow_runs": []}
        self.refused("CI")

    def test_one_run_of_two_that_failed(self):
        passed = self.values[self.runs]["workflow_runs"][0]
        for runs in ([passed, passed | {"conclusion": "failure"}], [passed | {"conclusion": "failure"}, passed]):
            self.values[self.runs] = {"total_count": 2, "workflow_runs": runs}
            self.refused("CI")

    # The environment.

    def test_an_environment_that_does_not_wait_for_the_owner(self):
        absent, nobody, others = "no environment release", "release has no required reviewer", "release waits for somebody else"
        for name, reason, environments in (
            ("none at all", absent, []),
            ("only others", absent, [environment("production", reviewer(OWNER))]),
            ("two", absent, [environment("release", reviewer(OWNER)), environment("Release")]),
            ("no rule", nobody, [environment("release")]),
            ("another rule", nobody, [{"name": "release", "protection_rules": [{"type": "wait_timer"}]}]),
            ("an empty rule", nobody, [{"name": "release", "protection_rules": [{"type": "required_reviewers", "reviewers": []}]}]),
            ("somebody else", others, [environment("release", reviewer(CHATGPT))]),
            ("the owner or somebody else", others, [environment("release", reviewer(OWNER), reviewer(CHATGPT))]),
            ("a team", others, [environment("release", {"type": "Team", "reviewer": {"slug": OWNER}})]),
            ("a team with a login", others, [environment("release", reviewer(OWNER, "Team"))]),
        ):
            with self.subTest(name):
                self.values[self.environments] = {"total_count": len(environments), "environments": environments}
                self.refused(reason)

    def test_the_environments_name_in_other_letters_is_the_same(self):
        self.values[self.environments]["environments"][0]["name"] = "Release"
        self.assertEqual(self.run_gate(), PASSED, self.said)

    # Answers in pages.

    def in_pages(self, path, *values):
        """Each page names the next, by the repository's number as GitHub does."""
        numbered = path.replace(f"/repos/{REPOSITORY}", "/repositories/12")
        pages = []
        for number, value in enumerate(values, 1):
            link = {"Link": f'<{self.api}{numbered}?page={number + 1}>; rel="next", <{self.api}{numbered}?page=9>; rel="last"'}
            pages.append((200, link if number < len(values) else {}, json.dumps(value).encode()))
        self.raw |= {path: pages, numbered: pages}

    def test_what_a_later_page_says_counts(self):
        self.in_pages(self.reviews, [review(CHATGPT, "APPROVED")], [review(CHATGPT, "CHANGES_REQUESTED")])
        self.refused("#7 .*approv")
        self.in_pages(self.reviews, [review("outsider", "COMMENTED")], [], [review(CHATGPT, "APPROVED")])
        self.assertEqual(self.run_gate(), PASSED, self.said)
        self.in_pages(self.environments, {"total_count": 2, "environments": [environment("a")]},
                      {"total_count": 2, "environments": [environment("release", reviewer(OWNER))]})
        self.assertEqual(self.run_gate(), PASSED, self.said)

    def test_a_later_page_that_cannot_be_read(self):
        self.in_pages(self.reviews, [review(CHATGPT, "APPROVED")], [])
        for page in ((500, {}, b"{}"), (200, {}, b"not json"), (200, {}, b"{}")):
            for pages in self.raw.values():
                pages[1] = page
            self.unknown("reviews")

    def test_a_list_that_is_shorter_than_it_says(self):
        for path in (self.runs, self.environments):
            with self.subTest(path):
                self.setUp()
                self.values[path]["total_count"] = 2
                self.unknown("says 2 and gives 1")

    def test_pages_without_an_end(self):
        again = {"Link": f'<{self.api}{self.reviews}>; rel="next"'}
        self.raw[self.reviews] = [(200, again, json.dumps([review(CHATGPT, "APPROVED")]).encode())]
        self.unknown("reviews")

    def test_the_token_goes_to_no_other_server(self):
        answer = json.dumps([review(CHATGPT, "APPROVED")]).encode()
        other = http.server.ThreadingHTTPServer(("127.0.0.1", 0), GitHub)
        threading.Thread(target=other.serve_forever, daemon=True).start()
        self.addCleanup(other.server_close)
        self.addCleanup(other.shutdown)
        elsewhere = f"http://127.0.0.1:{other.server_port}/elsewhere"
        for name, first in {
            "a next page": (200, {"Link": f'<{elsewhere}>; rel="next"'}, answer),
            "a redirect": (302, {"Location": elsewhere}, b""),
            "a name that begins alike": (200, {"Link": f'<{self.api}.example.invalid/x>; rel="next"'}, answer),
        }.items():
            with self.subTest(name):
                self.raw = {self.reviews: [first], "/elsewhere": [(200, {}, answer)]}
                self.unknown("reviews")
                self.assertNotIn("/elsewhere", [path for _, path, _ in GitHub.asked])

    # Answers that say nothing.

    def test_an_answer_that_is_an_error_or_malformed(self):
        body = {path: json.dumps(value).encode() for path, value in self.values.items()}
        for path in self.values:
            for name, answer in {
                "401": (401, {}, body[path]), "403": (403, {}, body[path]), "404": (404, {}, body[path]),
                "301": (301, {"Location": self.api + path}, body[path]), "500": (500, {}, body[path]),
                "202": (202, {}, body[path]), "empty": (200, {}, b""), "cut short": (200, {}, body[path][:-1]),
                "not UTF-8": (200, {}, b'"\xff"'), "null": (200, {}, b"null"), "a string": (200, {}, b'"x"'),
                "the other kind": (200, {}, b"{}" if body[path][:1] == b"[" else b"[]"),
            }.items():
                with self.subTest(path=path, answer=name):
                    self.raw = {path: [answer]}
                    self.unknown()

    def test_no_answer_with_a_field_missing_or_wrong_passes(self):
        def places(value, at=()):
            for key in value if isinstance(value, dict) else range(len(value)) if isinstance(value, list) else ():
                yield (*at, key)
                yield from places(value[key], (*at, key))

        good, tried = copy.deepcopy(self.values), 0
        for path in good:
            for place in places(good[path]):
                for wrong in ("missing", None, 0, True, [], {}, "", "x", ["x"]):
                    self.values = copy.deepcopy(good)
                    holder = self.values[path]
                    for key in place[:-1]:
                        holder = holder[key]
                    if wrong == "missing":
                        del holder[place[-1]]
                    elif wrong is True and place[-1] == "total_count":
                        holder[place[-1]] = True  # which Python counts as 1
                    else:
                        holder[place[-1]] = wrong
                    # Any text says when it was merged, and anybody may have opened it.
                    if wrong == "x" and place[-2:] in ((0, "merged_at"), ("user", "login")) and path == self.pulls:
                        continue
                    with self.subTest(path=path, place=place, wrong=wrong):
                        # A list without an entry is only a shorter list.
                        no_field = wrong == "missing" and isinstance(place[-1], str)
                        allowed = (UNKNOWN,) if no_field else (REFUSED, UNKNOWN)
                        self.assertIn(self.run_gate(), allowed, self.said)
                    tried += 1
        self.assertGreater(tried, 200)

    def test_no_server(self):
        self.unknown("compare", "pulls", "ci.yml", "environments", GITHUB_API_URL="http://127.0.0.1:1")

    # What the caller gives, and what is said.

    def test_a_missing_or_malformed_setting(self):
        for name, value in (("GH_TOKEN", None), ("GH_TOKEN", ""), ("GH_TOKEN", f"{TOKEN}\n"),
                            ("GITHUB_REPOSITORY", None), ("GITHUB_REPOSITORY", "vertex"),
                            ("GITHUB_REPOSITORY", "a/b/c"), ("GITHUB_REPOSITORY", "a/b?x")):
            with self.subTest(name=name, value=value):
                self.unknown(name, **{name: value})
                self.assertEqual(GitHub.asked, [])

    def test_a_commit_that_is_not_a_full_sha(self):
        for commit in ("main", self.commit[:12], self.commit.upper(), self.commit + "0", self.commit + "\n"):
            with self.subTest(commit):
                self.unknown("commit", commit=commit)
                self.assertEqual(GitHub.asked, [])

    def test_every_reason_is_named_and_a_refusal_outweighs_an_unknown(self):
        self.values[self.compare]["merge_base_commit"]["sha"] = OTHER
        self.values[self.reviews] = []
        self.values[self.runs]["workflow_runs"][0]["conclusion"] = "failure"
        self.raw[self.environments] = [(500, {}, b"")]
        self.refused("v0\\.1\\.0", "not on main", "#7 .*approv", "CI", tag="v2")
        self.assertRegex(self.said, "(?m)^unknown: .*environments")

    def test_as_a_program(self):
        """Its exit status, without a token, and of a wrong command line."""
        for arguments in (["--commit", self.commit], [], ["--commit"], ["--tag", "v0.1.0"]):
            done = subprocess.run([sys.executable, "-I", str(HERE / "gate.py"), *arguments], env={}, capture_output=True, text=True)
            self.assertEqual(done.returncode, UNKNOWN, done.stderr)
            self.assertNotIn("Traceback", done.stderr)


if __name__ == "__main__":
    unittest.main()
