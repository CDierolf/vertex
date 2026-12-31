"""The merge gate of .claude/skills/vertex-merge/SKILL.md over evidence the
caller hands in. The result is advice: CANDIDATE_ONLY when all nine lines
hold on that evidence, BLOCKED otherwise, and it merges nothing. Each case
below names the gate line it breaks; they were written from the skill's text
before gate_issues() was rewritten. Line 9 and the owner's approval of the
exact head came with pull request #90; their cases were written from the
skill and GOVERNANCE.md, "Review and merge", before the code for them."""
from __future__ import annotations

import copy
import unittest

from support import BASE, HEAD, NEXT, fastpath


CHATGPT, CLAUDE, OWNER = "vertex-chatgpt-bot[bot]", "vertex-claude-bot[bot]", "CDierolf"


def formal(login=CHATGPT, state="APPROVED", **more):
    """One formal GitHub review: by default ChatGPT's approval of the whole head."""
    return {"login": login, "state": state, "reviewed_sha": HEAD, "covers_whole_change": True,
            **more}


def evidence():
    """A pull request that passes every line: Claude's code change to the fast path."""
    return {
        "head_sha": HEAD,
        "task": "VTX-033",
        "changed_files": ["orchestration/fastpath.py", "orchestration/tests/test_gate.py",
                          "docs/handoffs/VTX-033-fastpath.md"],
        "review": {"agent": "vertex-reviewer", "verdict": "APPROVED", "sha": HEAD,
                   "posted": True, "wrote_any_of_change": False,
                   "continued_from_author_context": False},
        "checks": {"sha": HEAD, "expected": ["Rust", "Task board"],
                   "jobs": [{"name": "Rust", "bucket": "pass"},
                            {"name": "Task board", "bucket": "pass"}]},
        "findings": {"open_p0_p1": 0, "open_blocking_p2": 0, "without_disposition": 0},
        "decisions": {"owner_reserved": False},
        "authors": ["claude"],
        "formal_reviews": [formal()],
        "base": {"merges_into_main_without_conflict": True, "ci_ran_on_that_combination": True},
        "code": {"is_code": True, "expected_results_written_first": True,
                 "mutation_survivors_argued": True, "second_computation": False,
                 "no_second_computation_reason": "the output has no second meaning"},
    }


def changed(path, value):
    """evidence() with one value replaced, or removed when value is DELETE."""
    record = evidence()
    *parents, last = path
    target = record
    for key in parents:
        target = target[key]
    if value is DELETE:
        del target[last]
    else:
        target[last] = value
    return record


DELETE = object()
OWNER_SAID_YES = {"owner_approved_sha": HEAD, "owner_approval_recorded": True}


def lines(record):
    return sorted({issue["line"] for issue in fastpath.gate_issues(record)})


class TheGate(unittest.TestCase):
    def test_all_nine_lines_hold(self):
        self.assertEqual(fastpath.gate_issues(evidence()), [])

    def test_each_line(self):
        cases = [
            (1, ("review", "verdict"), "CHANGES_REQUESTED"),
            (1, ("review", "verdict"), "approved"),
            (1, ("review", "verdict"), ["APPROVED"]),
            (1, ("review", "agent"), "vertex-implementer"),
            (1, ("review", "posted"), False),
            (1, ("review", "posted"), "yes"),
            (2, ("review", "wrote_any_of_change"), True),
            (2, ("review", "wrote_any_of_change"), DELETE),
            (2, ("review", "continued_from_author_context"), True),
            (2, ("review", "continued_from_author_context"), 0),
            (3, ("review", "sha"), HEAD[:7]),
            (4, ("checks", "sha"), BASE),
            (4, ("checks", "jobs"), []),
            # Review R103-GPT-4, written before the fix: the caller hands the full
            # inventory of jobs CI defines; a job of it not reported is not a pass, and
            # a job reported outside it shows the inventory incomplete.
            (4, ("checks", "expected"), DELETE),
            (4, ("checks", "expected"), []),
            (4, ("checks", "expected"), "Rust"),
            (4, ("checks", "expected"), ["Rust", "Task board", "Docs"]),
            (4, ("checks", "expected"), ["Rust"]),
            (4, ("checks", "expected"), ["Rust", "Rust", "Task board"]),
            (4, ("checks", "expected"), ["Rust", "Task board", 3]),
            (5, ("findings", "open_p0_p1"), 1),
            (5, ("findings", "open_blocking_p2"), 1),
            (5, ("findings", "without_disposition"), 2),
            (5, ("findings", "open_p0_p1"), False),
            (5, ("findings", "open_p0_p1"), -1),
            (5, ("findings", "without_disposition"), DELETE),
            (6, ("decisions", "owner_reserved"), True),
            (6, ("decisions", "owner_reserved"), DELETE),
            (6, ("decisions", "owner_reserved"), "no"),
            (7, ("base", "merges_into_main_without_conflict"), False),
            (7, ("base", "ci_ran_on_that_combination"), DELETE),
            (8, ("code", "expected_results_written_first"), False),
            (8, ("code", "mutation_survivors_argued"), DELETE),
            (8, ("code", "no_second_computation_reason"), ""),
            (8, ("code", "no_second_computation_reason"), "   "),
            (8, ("code", "no_second_computation_reason"), 1),
            (8, ("code", "is_code"), "yes"),
        ]
        # One issue and no more: a case that breaks its line twice would still pass with
        # one of the two checks gone (test_one_job_that_does_not_count says where it did).
        for line, path, value in cases:
            with self.subTest(line=line, path=path, value=value):
                issues = fastpath.gate_issues(changed(path, value))
                self.assertEqual([issue["line"] for issue in issues], [line], issues)
        self.assertEqual(lines(changed(("review", "sha"), NEXT)), [3])

    def test_one_job_that_does_not_count(self):
        # Moved here from test_each_line and completed, when mutant M17 survived in CI:
        # since R103-GPT-4 those cases, which left "Task board" out, broke line 4 by the
        # missing job alone, whatever the bucket was. Here every defined job is reported
        # and one thing is wrong, and the issue is the one for that thing.
        rust, board_job = {"name": "Rust", "bucket": "pass"}, {"name": "Task board"}
        for bucket in ("fail", "pending", "skipping", "cancel", "PASS", "", True, None, ["pass"]):
            record = changed(("checks", "jobs"), [rust, {**board_job, "bucket": bucket}])
            with self.subTest(bucket=bucket):
                self.assertEqual(fastpath.gate_issues(record), [
                    {"line": 4, "issue": "CI job Task board did not pass"}])
        self.assertEqual(fastpath.gate_issues(changed(("checks", "jobs"), [rust, board_job])),
                         [{"line": 4, "issue": "CI job Task board did not pass"}])
        whole = [rust, {**board_job, "bucket": "pass"}]
        self.assertEqual(fastpath.gate_issues(changed(("checks", "jobs"), whole)), [])
        for extra in (rust, {"name": "Rust", "bucket": "fail"}, {"bucket": "pass"},
                      {"name": "", "bucket": "pass"}, {"name": 3, "bucket": "pass"}, "Rust"):
            record = changed(("checks", "jobs"), [*whole, extra])
            with self.subTest(extra=extra):
                self.assertEqual(fastpath.gate_issues(record), [
                    {"line": 4, "issue": "a CI job has no name, or one another job has"}])

    def test_whole_sections_missing(self):
        for section, line in (("review", 1), ("checks", 4), ("findings", 5), ("decisions", 6),
                              ("base", 7), ("code", 8), ("authors", 9), ("formal_reviews", 9)):
            with self.subTest(section=section):
                self.assertIn(line, lines(changed((section,), DELETE)))

    def test_a_reviewer_sha_and_a_head_that_differ_by_board_and_handoff_only(self):
        record = changed(("review", "sha"), NEXT)
        record["after_review"] = {
            "changed_files": ["orchestration/tasks/board.json",
                              "docs/handoffs/VTX-033-fastpath.md"],
            "board_objects_changed": ["VTX-033"],
            "confirmed_by_same_reviewer_for": HEAD, "confirmation_posted": True}
        self.assertEqual(fastpath.gate_issues(record), [])
        handoff_only = copy.deepcopy(record)
        handoff_only["after_review"].update(changed_files=["docs/handoffs/VTX-033-fastpath.md"],
                                            board_objects_changed=[])
        self.assertEqual(fastpath.gate_issues(handoff_only), [])
        for key, value in (("changed_files", ["orchestration/fastpath.py"]),
                           # Review R103-GPT-4, written before the fix: only the task's
                           # own board object and its own handoff.
                           ("board_objects_changed", ["VTX-026"]),
                           ("board_objects_changed", ["VTX-033", "VTX-026"]),
                           ("board_objects_changed", []),
                           ("board_objects_changed", "VTX-033"),
                           ("changed_files", ["docs/handoffs/VTX-026-closed-streams.md"]),
                           ("changed_files", ["docs/handoffs/VTX-0330-x.md"]),
                           ("changed_files", ["docs/handoffs/evidence/VTX-033-x.md"]),
                           ("changed_files", ["docs/handoffs/VTX-033-more/x.md"]),
                           ("changed_files", ["docs/handoffs/VTX-033-x.txt"]),
                           ("changed_files", []),
                           ("changed_files", ["docs/handoffs/../../x.py"]),
                           # Written after the code, when mutant M16 survived:
                           ("changed_files", ["docs/decisions/0013-x.md"]),
                           ("changed_files", ["docs/handoffs-old/x.md"]),
                           ("confirmed_by_same_reviewer_for", NEXT),
                           ("confirmation_posted", False)):
            broken = copy.deepcopy(record)
            broken["after_review"][key] = value
            with self.subTest(key=key, value=value):
                self.assertEqual(lines(broken), [3])
        no_board_list = copy.deepcopy(record)
        del no_board_list["after_review"]["board_objects_changed"]
        for broken in (no_board_list, changed(("task",), DELETE), changed(("task",), "VTX-026")):
            if "after_review" not in broken:
                broken["review"]["sha"] = NEXT
                broken["after_review"] = copy.deepcopy(record["after_review"])
            with self.subTest(task=broken.get("task")):
                self.assertEqual(lines(broken), [3])

    def test_decisions_follow_the_changed_files(self):
        for path in ("docs/specification/language-v0.1.md", "docs/decisions/0013-x.md",
                     "docs/architecture/targets.md"):
            record = changed(("changed_files",), [path])
            with self.subTest(path=path):
                self.assertEqual(lines(record), [6])
                record["decisions"].update(rfc_or_adr=True, guardian_report=True)
                self.assertEqual(lines(record), [])
                record["decisions"]["guardian_report"] = False
                self.assertEqual(lines(record), [6])

    def test_owner_reserved_files(self):
        for path in ("GOVERNANCE.md", "AGENTS.md", "CODE_REVIEW.md", "PILLARS.md", "LICENSE",
                     "CLAUDE.md", ".claude/skills/vertex-merge/SKILL.md",
                     ".claude/skills/vertex-review/SKILL.md", ".claude/agents/vertex-reviewer.md"):
            record = changed(("changed_files",), [path])
            with self.subTest(path=path):
                self.assertEqual(lines(record), [6])
                record["decisions"].update(OWNER_SAID_YES)
                self.assertEqual(lines(record), [])
        record = changed(("decisions", "owner_reserved"), True)
        record["decisions"].update(OWNER_SAID_YES)
        self.assertEqual(lines(record), [])

    def test_the_owners_approval_is_of_this_head_and_recorded(self):
        # GOVERNANCE.md, "The owner's approval": it names the full head SHA, no longer
        # counts once the head moves, and does not count without a record.
        for change in ({"owner_approved_sha": NEXT}, {"owner_approved_sha": HEAD[:7]},
                       {"owner_approved_sha": True}, {"owner_approved_sha": None},
                       {"owner_approval_recorded": False}, {"owner_approval_recorded": "yes"}):
            record = changed(("decisions", "owner_reserved"), True)
            record["decisions"].update({**OWNER_SAID_YES, **change})
            with self.subTest(change=change):
                self.assertEqual(lines(record), [6])
        old = changed(("decisions", "owner_reserved"), True)
        old["decisions"]["owner_approved_this_change"] = True  # the field before #90
        self.assertEqual(lines(old), [6])

    def test_an_outsiders_change_is_the_owners_to_accept(self):
        for authors in (["outsider"], ["claude", "outsider"]):
            record = changed(("authors",), authors)
            with self.subTest(authors=authors):
                self.assertEqual(lines(record), [6])
                record["decisions"].update(OWNER_SAID_YES)
                self.assertEqual(lines(record), [])

    def test_code_follows_the_changed_files(self):
        record = changed(("changed_files",), ["README.md", "docs/handoffs/x.md",
                                              "orchestration/tasks/board.json", "LICENSE"])
        record["code"] = {"is_code": False}
        record["decisions"].update(OWNER_SAID_YES)
        self.assertEqual(lines(record), [])
        # docsx/ and docs.py: review R103-3 (mutant R4), a prefix is not the docs/ directory.
        for path in ("orchestration/fastpath.py", ".github/workflows/ci.yml", "Cargo.lock",
                     "compiler/lexer/src/lib.rs", "docsx/run.py", "docs.py"):
            code_change = changed(("changed_files",), [path])
            code_change["code"] = {"is_code": False}
            with self.subTest(path=path):
                self.assertEqual(lines(code_change), [8])
            # Written after the code, when mutant M38 survived in CI: documents beside the
            # code do not make the change a change of documents.
            code_change["changed_files"] = ["docs/handoffs/x.md", path, "README.md"]
            with self.subTest(path=path, beside="documents"):
                self.assertEqual(lines(code_change), [8])
        flagged = changed(("changed_files",), ["README.md"])
        flagged["code"] = {"is_code": True}
        self.assertEqual(lines(flagged), [8])
        second = changed(("code", "second_computation"), True)
        del second["code"]["no_second_computation_reason"]
        self.assertEqual(lines(second), [])

    def line_9(self, authors, *reviews, **more):
        """The lines that fail with these authors and formal reviews, oldest first."""
        return lines({**evidence(), "authors": authors, "formal_reviews": list(reviews), **more})

    def test_an_approval_that_counts(self):
        confirmed = {"confirmed_with_owner": True}
        guest = {"brought_in_by_owner": True, "wrote_any_of_change": False, **confirmed}
        for name, authors, reviews in (
                ("ChatGPT on Claude's change", ["claude"], [formal()]),
                ("its latest, after it had asked for changes", ["claude"],
                 [formal(state="CHANGES_REQUESTED", reviewed_sha=NEXT), formal()]),
                ("a comment after it takes nothing away", ["claude"],
                 [formal(), formal(state="COMMENTED")]),
                ("nor does one not yet submitted", ["claude"], [formal(), formal(state="PENDING")]),
                ("the owner's account, confirmed", ["claude"], [formal(OWNER, **confirmed)]),
                ("the owner on ChatGPT's change", ["chatgpt"], [formal(OWNER, **confirmed)]),
                ("the owner where the parts cannot be told apart", ["claude", "chatgpt"],
                 [formal(OWNER, **confirmed)]),
                ("ChatGPT on the owner's change", ["owner"], [formal()]),
                ("a reviewer the owner brought in", ["claude", "chatgpt"],
                 [formal("guest", **guest)]),
                ("a stranger's request for changes decides nothing", ["claude"],
                 [formal(), formal("stranger", "CHANGES_REQUESTED")]),
                ("nor do those of strangers with a name like a known one", ["claude"],
                 [formal(), *(formal(login, "CHANGES_REQUESTED") for login in (
                     "vertex-chatgpt", "vertex-chatgpt-bot-2[bot]", "my-CDierolf", "[bot]"))])):
            with self.subTest(case=name):
                self.assertEqual(self.line_9(authors, *reviews), [])

    def test_an_approval_that_does_not_count(self):
        confirmed = {"confirmed_with_owner": True}
        guest = {"brought_in_by_owner": True, "wrote_any_of_change": False, **confirmed}
        for name, authors, reviews in (
                ("none", ["claude"], []),
                ("only a comment", ["claude"], [formal(state="COMMENTED")]),
                ("Claude's own", ["claude"], [formal(CLAUDE)]),
                ("Claude's own, called a guest's", ["claude"], [formal(CLAUDE, **guest)]),
                ("Claude's on ChatGPT's change, merged by Claude", ["chatgpt"], [formal(CLAUDE)]),
                ("at another head", ["claude"], [formal(reviewed_sha=NEXT)]),
                ("at an abbreviated head", ["claude"], [formal(reviewed_sha=HEAD[:7])]),
                ("naming no head", ["claude"], [formal(reviewed_sha=None)]),
                ("of a part", ["claude"], [formal(covers_whole_change=False)]),
                ("not said to cover the whole", ["claude"], [formal(covers_whole_change="yes")]),
                ("dismissed", ["claude"], [formal(state="DISMISSED")]),
                ("superseded by a dismissed one", ["claude"],
                 [formal(), formal(state="DISMISSED")]),
                ("superseded by a request for changes", ["claude"],
                 [formal(), formal(state="CHANGES_REQUESTED")]),
                ("ChatGPT's on its own change", ["chatgpt"], [formal()]),
                ("the owner's account, not confirmed", ["claude"], [formal(OWNER)]),
                ("the owner's on the owner's change", ["owner"], [formal(OWNER, **confirmed)]),
                ("a stranger's", ["claude"], [formal(
                    "stranger", **{**guest, "brought_in_by_owner": False})]),
                ("a guest's, not confirmed", ["claude"],
                 [formal("guest", **{**guest, "confirmed_with_owner": False})]),
                ("a guest's who wrote some of it", ["claude"],
                 [formal("guest", **{**guest, "wrote_any_of_change": True})]),
                ("a login that is only like ChatGPT's", ["claude"],
                 [formal("vertex-chatgpt-bot-2[bot]")])):
            with self.subTest(case=name):
                self.assertEqual(self.line_9(authors, *reviews), [9])

    def test_a_standing_request_for_changes_blocks_beside_an_approval(self):
        # "neither vendor's last one, nor the owner's, is CHANGES_REQUESTED"
        guest = {"brought_in_by_owner": True}
        for review in (formal(CLAUDE, "CHANGES_REQUESTED"), formal(OWNER, "CHANGES_REQUESTED"),
                       formal("guest", "CHANGES_REQUESTED", **guest)):
            for reviews in ([formal(), review], [review, formal()]):
                with self.subTest(login=review["login"], first=reviews[0]["login"]):
                    self.assertEqual(self.line_9(["claude"], *reviews), [9])
            with self.subTest(login=review["login"], lifted=True):
                self.assertEqual(self.line_9(["claude"], formal(), review,
                                             formal(review["login"], "DISMISSED", **guest)), [])

    def test_a_change_with_parts_by_both_vendors(self):
        # GOVERNANCE.md: a part ChatGPT supplied needs the posted approval of a Claude
        # reviewer that wrote none of it; with that, ChatGPT's review of the whole counts.
        # Pull request #103, this tool's own, is such a change.
        both = ["claude", "chatgpt"]
        self.assertEqual(self.line_9(both, formal(), chatgpt_parts_approved=True), [])
        for value in (False, None, "yes"):
            with self.subTest(value=value):
                self.assertEqual(self.line_9(both, formal(), chatgpt_parts_approved=value), [9])
        self.assertEqual(self.line_9(both, formal()), [9])
        # A change that is ChatGPT's alone is not made another's by that approval.
        self.assertEqual(self.line_9(["chatgpt"], formal(), chatgpt_parts_approved=True), [9])

    def test_line_9_malformed(self):
        for authors in (None, [], "claude", ["gpt"], ["claude", "claude"], [["claude"]], [1]):
            with self.subTest(authors=authors):
                self.assertEqual(self.line_9(authors, formal()), [9])
        for reviews in (None, {}, "APPROVED", ["APPROVED"], [{}], [formal(login=None)],
                        [formal(state="approved")], [formal(state=["APPROVED"])],
                        [formal(), formal("stranger", "approved")],
                        [formal(), {"login": CHATGPT}]):
            with self.subTest(reviews=reviews):
                self.assertEqual(lines(changed(("formal_reviews",), reviews)), [9])

    # Review R103-5, written before the fix. For ChatGPT's review GitHub's REST API gives
    # "vertex-chatgpt-bot[bot]", and `gh pr view --json reviews` leaves out "[bot]". A request
    # for changes under that name was a stranger's, and the owner's approval was enough.
    def test_a_known_login_in_another_spelling_is_malformed(self):
        owner = formal(OWNER, confirmed_with_owner=True)
        self.assertEqual(self.line_9(["claude"], owner), [])
        for login in ("vertex-chatgpt-bot", "Vertex-ChatGPT-Bot[bot]", "vertex-chatgpt-bot[BOT]",
                      "VERTEX-CHATGPT-BOT", "vertex-claude-bot", "cdierolf", "CDierolf[bot]"):
            for state in ("CHANGES_REQUESTED", "APPROVED", "DISMISSED", "COMMENTED", "PENDING"):
                other = formal(login, state, confirmed_with_owner=True)
                for reviews in ([other], [other, owner], [owner, other]):
                    with self.subTest(login=login, state=state, reviews=len(reviews)):
                        issues = fastpath.gate_issues({**evidence(), "formal_reviews": reviews})
                        self.assertEqual([issue["line"] for issue in issues], [9])
                        self.assertIn(f"'{login}'", issues[0]["issue"])
                        self.assertIn("REST", issues[0]["issue"])

    # The manual gives such a login its issue "and no other issue of that line". With malformed
    # authors too, the line named the authors alone. Reviews that cannot be read come first.
    def test_a_login_in_another_spelling_is_named_before_malformed_authors(self):
        for authors in (None, [], "claude", ["gpt"], ["claude", "claude"], [["claude"]], [1]):
            with self.subTest(authors=authors):
                reviews = [formal(), formal("vertex-chatgpt-bot", "CHANGES_REQUESTED"),
                           formal("cdierolf", "COMMENTED")]
                record = {**evidence(), "authors": authors, "formal_reviews": reviews}
                issues = fastpath.gate_issues(record)
                self.assertEqual([issue["line"] for issue in issues], [9, 9])
                for issue, login in zip(issues, ("cdierolf", "vertex-chatgpt-bot")):
                    self.assertIn(f"'{login}'", issue["issue"])
                    self.assertIn("REST", issue["issue"])
                for reviews in (None, "APPROVED", [formal("vertex-chatgpt-bot"), {"login": "cdierolf"}]):
                    issues = fastpath.gate_issues({**record, "formal_reviews": reviews})
                    self.assertEqual([issue["line"] for issue in issues], [9])
                    self.assertTrue(issues[0]["issue"].startswith("formal_reviews must list "))

    def test_malformed_evidence_is_blocked(self):
        for record in (None, [], "fake", 3, {}, {"head_sha": "a1"},
                       {"head_sha": HEAD.upper()}, changed(("head_sha",), DELETE),
                       changed(("changed_files",), []), changed(("changed_files",), "x.py"),
                       changed(("changed_files",), ["/etc/passwd"]),
                       changed(("changed_files",), ["../x"])):
            with self.subTest(record=record):
                self.assertTrue(fastpath.gate_issues(record))

    def test_issues_are_numbered_by_line(self):
        record = evidence()
        record["review"]["verdict"] = "CHANGES_REQUESTED"
        record["findings"]["open_p0_p1"] = 2
        record["base"]["ci_ran_on_that_combination"] = False
        issues = fastpath.gate_issues(record)
        self.assertEqual([i["line"] for i in issues], [1, 5, 7])
        self.assertTrue(all(isinstance(i["issue"], str) and i["issue"] for i in issues))


if __name__ == "__main__":
    unittest.main()
