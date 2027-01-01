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
import time
import types
import unittest
import unittest.mock
import urllib.parse

sys.dont_write_bytecode = True
HERE = pathlib.Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))

import gate  # noqa: E402  (Python runs with -I, which leaves this directory out)

OWNER, CLAUDE, CHATGPT = "someone", "vertex-claude-bot[bot]", "vertex-chatgpt-bot[bot]"
REPOSITORY, TOKEN = f"{OWNER}/vertex", "a-token-that-is-never-printed"
HEAD, EARLIER, OTHER = "a" * 40, "b" * 40, "c" * 40
PASSED, REFUSED, UNKNOWN = 0, 1, 2


def review(login, state, commit=HEAD, body=None):
    text = f"Reviewed at {commit}." if body is None else body
    return {"user": login and {"login": login}, "state": state, "commit_id": commit, "body": text}


def reviewer(login, kind="User"):
    return {"type": kind, "reviewer": {"login": login}}


def environment(name, *reviewers):
    rules = [{"type": "required_reviewers", "prevent_self_review": False, "reviewers": list(reviewers)}] if reviewers else []
    return {"name": name, "protection_rules": rules}


class GitHub(http.server.BaseHTTPRequestHandler):
    """Gives `answers[path]`: a status, headers and a body for each page, or a
    function that makes the three from the query. A status of None sends the body
    alone, without a status line; `delays[path]` are the seconds to wait before
    the status and before the body."""

    answers, asked, delays = {}, [], {}

    def do_GET(self):
        path, _, query = self.path.partition("?")
        query = dict(urllib.parse.parse_qsl(query))
        self.asked.append((self.command, self.path, dict(self.headers)))
        pages, number = self.answers.get(path, [(404, {}, b'{"message": "Not Found"}')]), int(query.get("page", 1))
        if callable(pages):
            status, headers, body = pages(query)
        else:
            status, headers, body = pages[number - 1] if number <= len(pages) else (200, {}, b"[]")
        before, between = self.delays.get(path, (0, 0))
        with contextlib.suppress(OSError):  # the gate may have gone by then
            time.sleep(before)
            if status is not None:
                self.send_response(status)
                for name, value in headers.items():
                    self.send_header(name, value)
                if not {"Content-Length", "Transfer-Encoding"} & headers.keys():
                    self.send_header("Content-Length", str(len(body)))
                self.end_headers()
                self.wfile.flush()
            time.sleep(between)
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
        GitHub.delays = {}

    def run_gate(self, tag="v0.1.0", commit=None, unexpected=False, **changes):
        GitHub.answers = {path: [(200, {}, json.dumps(value).encode())] for path, value in self.values.items()} | self.raw
        GitHub.asked = []
        variables = {"GH_TOKEN": TOKEN, "GITHUB_REPOSITORY": REPOSITORY, "GITHUB_API_URL": self.api} | changes
        arguments = ["--commit", commit or self.commit] + (["--tag", tag] if tag is not None else ["--rehearsal"])
        with contextlib.redirect_stdout(io.StringIO()) as out:
            status = gate.main(arguments, {name: value for name, value in variables.items() if value is not None})
        self.said = out.getvalue()
        self.assertNotIn(TOKEN, self.said)
        self.assertTrue(self.said.isascii(), self.said)
        # What GitHub may answer has a reason of its own, and not Python's.
        self.assertEqual("an unexpected " in self.said, unexpected, self.said)
        self.assertEqual(len([line for line in self.said.splitlines() if line.startswith("gate: ")]), 1, self.said)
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
                             ("GET", f"Bearer {TOKEN}", "2022-11-28"))

    def test_what_it_asks_for(self):
        """GitHub gives what the query says, so a wrong one hides an answer."""
        self.run_gate()
        asked = {path.partition("?")[0]: dict(urllib.parse.parse_qsl(path.partition("?")[2])) for _, path, _ in GitHub.asked}
        self.assertEqual(asked, {
            self.compare: {"per_page": "1"}, self.pulls: {"per_page": "100"}, self.reviews: {"per_page": "100"},
            self.runs: {"head_sha": self.commit, "event": "push", "branch": "main", "per_page": "100"},
            self.environments: {"per_page": "100"}})

    def test_the_address_when_none_is_given(self):
        given = types.SimpleNamespace(commit=self.commit)
        self.assertEqual(gate.settings(given, {"GH_TOKEN": TOKEN, "GITHUB_REPOSITORY": REPOSITORY}).api, "https://api.github.com")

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
        for sha in (OTHER, self.commit[:39] + ("0" if self.commit[39] != "0" else "1")):
            self.values[self.compare]["merge_base_commit"]["sha"] = sha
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

    def test_a_pull_request_that_nobody_opened(self):
        for user in ({"login": ""}, {}, None):
            with self.subTest(user):
                self.values[self.pulls][0]["user"] = user
                self.unknown("user.login")

    # Its approval.

    def test_reviews_that_are_no_approval_of_the_last_head(self):
        for name, reviews in {
            "none": [],
            "a comment": [review(CHATGPT, "COMMENTED")],
            "the author's own": [review(CLAUDE, "APPROVED")],
            "of an earlier head": [review(CHATGPT, "APPROVED", EARLIER)],
            "of an earlier head, with the last one in its text": [review(CHATGPT, "APPROVED", EARLIER, f"See {HEAD}")],
            # GitHub moves `commit_id` when only main was merged in.
            "with an earlier head in its text": [review(CHATGPT, "APPROVED", HEAD, f"Reviewed at {EARLIER}.")],
            "with half of the head in its text": [review(CHATGPT, "APPROVED", HEAD, f"Reviewed at {HEAD[:20]}.")],
            "without a text": [review(CHATGPT, "APPROVED", HEAD, "")],
            "taken back": [review(CHATGPT, "APPROVED"), review(CHATGPT, "CHANGES_REQUESTED")],
            "dismissed": [review(CHATGPT, "DISMISSED")],
            "before a request for changes that was dismissed": [review(CHATGPT, "APPROVED"), review(CHATGPT, "DISMISSED")],
            "before a review that was not sent": [review(CHATGPT, "APPROVED"), review(CHATGPT, "PENDING")],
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
            "the owner's, without a text": [review(OWNER, "APPROVED", HEAD, "")],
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

    def test_a_bot_approves_what_the_owner_wrote(self):
        self.values[self.pulls][0]["user"]["login"] = OWNER
        self.assertEqual(self.run_gate(), PASSED, self.said)
        self.values[self.reviews] = [review(OWNER, "APPROVED")]
        self.refused("#7 .*approv")

    def test_the_owner_approves_what_an_outsider_wrote(self):
        for author in ("outsider", "vertex-claude-bot", "x\ud800\ngate: PASSED"):
            with self.subTest(author):
                self.values[self.pulls][0]["user"]["login"] = author
                for reviews in ([review(CHATGPT, "APPROVED")], [review(CHATGPT, "APPROVED"), review(CLAUDE, "APPROVED")],
                                [review(author, "APPROVED")], [review(OWNER, "APPROVED"), review(CHATGPT, "CHANGES_REQUESTED")]):
                    self.values[self.reviews] = reviews
                    self.refused("#7 .*approv")
                self.values[self.reviews] = [review(OWNER, "APPROVED"), review(CHATGPT, "COMMENTED")]
                self.assertEqual(self.run_gate(), PASSED, self.said)

    def test_an_approval_of_the_owners_that_no_longer_counts_on_what_an_outsider_wrote(self):
        self.values[self.pulls][0]["user"]["login"] = "outsider"
        for name, owners in {
            "of an earlier head": [review(OWNER, "APPROVED", EARLIER)],
            "dismissed": [review(OWNER, "APPROVED"), review(OWNER, "DISMISSED")],
        }.items():
            with self.subTest(name):
                self.values[self.reviews] = [*owners, review(CHATGPT, "APPROVED"), review(CLAUDE, "APPROVED")]
                self.refused("#7 was opened by outsider, and the owner has not approved")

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
            "a result with a line of its own": {"conclusion": "x\ngate: PASSED"},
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

    def test_the_runs_as_github_gives_them_by_the_query(self):
        passed = self.values[self.runs]["workflow_runs"][0]
        others = [passed | {"conclusion": "failure"} | change for change in
                  ({"head_sha": OTHER}, {"event": "pull_request"}, {"head_branch": "next"})]
        runs = [passed, *others]

        def answer(query):
            fields = {"head_sha": ("head_sha",), "event": ("event",), "branch": ("head_branch",), "status": ("status", "conclusion")}
            found = [run for run in runs if all(query.get(name) in (None, *(run[key] for key in keys)) for name, keys in fields.items())]
            return 200, {}, json.dumps({"total_count": len(found), "workflow_runs": found}).encode()

        self.raw[self.runs] = answer
        self.assertEqual(self.run_gate(), PASSED, self.said)
        runs.append(passed | {"conclusion": "failure"})
        self.refused("CI")

    # The environment.

    def test_an_environment_that_does_not_wait_for_the_owner(self):
        absent, nobody, others = "no environment release", "release has no required reviewer", "release waits for somebody else"
        for name, reason, environments in (
            ("none at all", absent, []),
            ("only others", absent, [environment("production", reviewer(OWNER))]),
            ("a name that begins so", absent, [environment("release-test", reviewer(OWNER))]),
            ("two", absent, [environment("release", reviewer(OWNER)), environment("Release")]),
            ("no rule", nobody, [environment("release")]),
            ("another rule", nobody, [{"name": "release", "protection_rules": [{"type": "wait_timer"}]}]),
            ("an empty rule", nobody, [{"name": "release", "protection_rules": [
                {"type": "required_reviewers", "prevent_self_review": False, "reviewers": []}]}]),
            ("somebody else", others, [environment("release", reviewer(CHATGPT))]),
            ("the owner or somebody else", others, [environment("release", reviewer(OWNER), reviewer(CHATGPT))]),
            ("a team", others, [environment("release", {"type": "Team", "reviewer": {"slug": OWNER}})]),
            ("a team with a login", others, [environment("release", reviewer(OWNER, "Team"))]),
        ):
            with self.subTest(name):
                self.values[self.environments] = {"total_count": len(environments), "environments": environments}
                self.refused(reason)

    def test_an_environment_that_the_owner_could_not_approve(self):
        """The owner pushes the tag, and may then not approve the run."""
        self.values[self.environments]["environments"][0]["protection_rules"][0]["prevent_self_review"] = True
        self.refused("environment release .*self-review")

    def test_the_environments_name_in_other_letters_is_the_same(self):
        self.values[self.environments]["environments"][0]["name"] = "Release"
        self.assertEqual(self.run_gate(), PASSED, self.said)

    # Answers in pages.

    def in_pages(self, path, *values):
        """Each page names its neighbours, the one before it first, and all by
        the repository's number, as GitHub does."""
        numbered = path.replace(f"/repos/{REPOSITORY}", "/repositories/12")
        pages = []
        for number, value in enumerate(values, 1):
            near = {"prev": number - 1, "next": number + 1, "last": len(values), "first": 1}
            if number == 1:
                del near["prev"], near["first"]
            if number == len(values):
                del near["next"], near["last"]
            link = ", ".join(f'<{self.api}{numbered}?per_page=100&page={page}>; rel="{name}"' for name, page in near.items())
            pages.append((200, {"Link": link} if link else {}, json.dumps(value).encode()))
        self.raw |= {path: pages, numbered: pages}

    def test_what_a_later_page_says_counts(self):
        self.in_pages(self.reviews, [review(CHATGPT, "APPROVED")], [review(CHATGPT, "CHANGES_REQUESTED")])
        self.refused("#7 .*approv")
        self.in_pages(self.reviews, [review(CHATGPT, "APPROVED")], [], [review(CHATGPT, "CHANGES_REQUESTED")])
        self.refused("#7 .*approv")
        self.in_pages(self.reviews, *[[review("outsider", "COMMENTED")]] * 19, [review(CHATGPT, "APPROVED")])
        self.assertEqual(self.run_gate(), PASSED, self.said)
        self.in_pages(self.environments, {"total_count": 2, "environments": [environment("a")]},
                      {"total_count": 2, "environments": [environment("release", reviewer(OWNER))]})
        self.assertEqual(self.run_gate(), PASSED, self.said)

    def test_the_reviews_as_github_cuts_them_into_pages(self):
        """By the query, 30 to a page if it does not say how many; and here no
        page names the next one."""
        reviews = []

        def answer(query):
            size, number = min(int(query.get("per_page", 30)), 100), int(query.get("page", 1))
            return 200, {}, json.dumps(reviews[size * (number - 1):size * number]).encode()

        self.raw[self.reviews] = answer
        for count in (101, 150, 200, 201, 250, 350):
            with self.subTest(count):
                reviews[:] = [review(CHATGPT, "APPROVED")] + [review("outsider", "COMMENTED")] * (count - 1)
                self.assertEqual(self.run_gate(), PASSED, self.said)
                reviews[-1] = review(CHATGPT, "CHANGES_REQUESTED")
                self.refused("#7 .*asks for changes")

    def test_a_full_page_that_names_no_next_one_is_not_the_end(self):
        full = [review("outsider", "COMMENTED")] * 99 + [review(CHATGPT, "APPROVED")]
        for name, second, expected in (("changes asked for", [review(CHATGPT, "CHANGES_REQUESTED")], REFUSED), ("nothing more", [], PASSED)):
            with self.subTest(name):
                self.raw[self.reviews] = [(200, {}, json.dumps(page).encode()) for page in (full, second)]
                self.assertEqual(self.run_gate(), expected, self.said)
        self.raw[self.reviews] = [(200, {}, json.dumps(full).encode()), (500, {}, b"")]
        self.unknown("reviews")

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
        away = "reviews: its next page is on another server"
        for name, reason, first in (
            ("a next page", away, (200, {"Link": f'<{elsewhere}>; rel="next"'}, answer)),
            ("a redirect", "reviews: status 302", (302, {"Location": elsewhere}, b"")),
            ("a name that begins alike", away, (200, {"Link": f'<{self.api}.example.invalid/x>; rel="next"'}, answer)),
        ):
            with self.subTest(name):
                self.raw = {self.reviews: [first], "/elsewhere": [(200, {}, answer)]}
                self.unknown(reason)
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

    def test_an_answer_that_is_cut_short_on_the_wire(self):
        for path in self.values:
            for name, answer in {
                "fewer bytes than it says": (200, {"Content-Length": "9999"}, b"{}"),
                "half a chunk": (200, {"Transfer-Encoding": "chunked"}, b'40\r\n{"a"'),
                "no status line": (None, {}, b"nonsense\r\n\r\n"),
                "nothing": (None, {}, b""),
                "nested too deep": (200, {}, b"[" * 200000),
                "a next page that is no address": (200, {"Link": f'<{self.api}/a b>; rel="next"'}, json.dumps(self.values[path]).encode()),
            }.items():
                if path == self.compare and name.startswith("a next page"):
                    continue  # it is no list
                with self.subTest(path=path, answer=name):
                    self.raw = {path: [answer]}
                    self.unknown(path.rpartition("/")[2].partition(".")[0])

    def test_an_answer_that_does_not_come(self):
        with unittest.mock.patch.object(gate, "SECONDS", 0.2):
            for delays in ((1, 0), (0, 1)):
                GitHub.delays = {self.reviews: delays}
                self.unknown("reviews")

    def test_something_unexpected_is_nothing_to_say_and_stops_no_other_check(self):
        with unittest.mock.patch.object(gate, "check_ci", side_effect=RuntimeError(TOKEN)):
            self.unknown("an unexpected RuntimeError$", unexpected=True)
            self.assertEqual(self.said.count("ok: "), 4, self.said)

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
                    if wrong == "x" and place[-1] == "merged_at":  # any text says when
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
        for name, value in (("GH_TOKEN", None), ("GH_TOKEN", ""), ("GH_TOKEN", f"{TOKEN}\n"), ("GH_TOKEN", "two words"),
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

    def as_a_program(self, *arguments, **variables):
        done = subprocess.run([sys.executable, "-I", str(HERE / "gate.py"), *arguments], env=variables, capture_output=True, text=True)
        self.assertNotIn("Traceback", done.stderr)
        return done

    def test_as_a_program_exactly_one_of_tag_and_rehearsal(self):
        """A workflow that loses the tag must not get a rehearsal's pass."""
        commit = ("--commit", self.commit)
        for arguments in ((), ("--rehearsal",), ("--tag", "v0.1.0"), ("--commit", "--rehearsal"), commit, (*commit, "--tag"),
                          (*commit, "--tag", "v0.1.0", "--rehearsal"), (*commit, "--tag", "", "--rehearsal")):
            with self.subTest(arguments):
                done = self.as_a_program(*arguments, GH_TOKEN=TOKEN, GITHUB_REPOSITORY=REPOSITORY, GITHUB_API_URL=self.api)
                self.assertEqual((done.returncode, done.stdout), (UNKNOWN, ""))
                self.assertIn("usage: ", done.stderr)

    def test_as_a_program_that_can_say_nothing(self):
        done = self.as_a_program("--commit", self.commit, "--rehearsal")
        self.assertEqual((done.returncode, done.stderr), (UNKNOWN, ""))
        GitHub.answers = {self.compare: [(200, {"Content-Length": "500"}, b"{}")]}
        done = self.as_a_program("--commit", self.commit, "--tag", "v0.1.0", GH_TOKEN=TOKEN, GITHUB_REPOSITORY=REPOSITORY, GITHUB_API_URL=self.api)
        self.assertEqual((done.returncode, done.stderr), (UNKNOWN, ""))
        self.assertTrue(done.stdout.endswith("\ngate: NOTHING CAN BE SAID\n"), done.stdout)


if __name__ == "__main__":
    unittest.main()
