"""The merge gate of .claude/skills/vertex-merge/SKILL.md over evidence the
caller hands in. The result is advice: CANDIDATE_ONLY when all eight lines
hold on that evidence, BLOCKED otherwise, and it merges nothing. Each case
below names the gate line it breaks; they were written from the skill's text
before gate_issues() was rewritten."""
from __future__ import annotations

import copy
import unittest

from support import BASE, HEAD, NEXT, fastpath


def evidence():
    """A pull request that passes every line: a code change to the fast path."""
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


def lines(record):
    return sorted({issue["line"] for issue in fastpath.gate_issues(record)})


class TheGate(unittest.TestCase):
    def test_all_eight_lines_hold(self):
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
            (3, ("review", "sha"), NEXT),
            (3, ("review", "sha"), HEAD[:7]),
            (4, ("checks", "sha"), BASE),
            (4, ("checks", "jobs"), []),
            (4, ("checks", "jobs"), [{"name": "Rust", "bucket": "fail"}]),
            (4, ("checks", "jobs"), [{"name": "Rust", "bucket": "pending"}]),
            (4, ("checks", "jobs"), [{"name": "Rust", "bucket": "skipping"}]),
            (4, ("checks", "jobs"), [{"name": "Rust", "bucket": "pass"},
                                     {"name": "Rust", "bucket": "pass"}]),
            (4, ("checks", "jobs"), [{"bucket": "pass"}]),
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
        for line, path, value in cases:
            with self.subTest(line=line, path=path, value=value):
                self.assertEqual(lines(changed(path, value)), [line])

    def test_whole_sections_missing(self):
        for section, line in (("review", 1), ("checks", 4), ("findings", 5), ("decisions", 6),
                              ("base", 7), ("code", 8)):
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
                record["decisions"]["owner_approved_this_change"] = True
                self.assertEqual(lines(record), [])
        record = changed(("decisions", "owner_reserved"), True)
        record["decisions"]["owner_approved_this_change"] = True
        self.assertEqual(lines(record), [])

    def test_code_follows_the_changed_files(self):
        record = changed(("changed_files",), ["README.md", "docs/handoffs/x.md",
                                              "orchestration/tasks/board.json", "LICENSE"])
        record["code"] = {"is_code": False}
        record["decisions"]["owner_approved_this_change"] = True
        self.assertEqual(lines(record), [])
        # docsx/ and docs.py: review R103-3 (mutant R4), a prefix is not the docs/ directory.
        for path in ("orchestration/fastpath.py", ".github/workflows/ci.yml", "Cargo.lock",
                     "compiler/lexer/src/lib.rs", "docsx/run.py", "docs.py"):
            code_change = changed(("changed_files",), [path])
            code_change["code"] = {"is_code": False}
            with self.subTest(path=path):
                self.assertEqual(lines(code_change), [8])
        flagged = changed(("changed_files",), ["README.md"])
        flagged["code"] = {"is_code": True}
        self.assertEqual(lines(flagged), [8])
        second = changed(("code", "second_computation"), True)
        del second["code"]["no_second_computation_reason"]
        self.assertEqual(lines(second), [])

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
