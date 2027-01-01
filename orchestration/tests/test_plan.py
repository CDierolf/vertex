"""Planning: at most three tasks at once, never two whose allowed_paths
overlap, never a task board.json does not mark ready, and board.json right
wherever the store says otherwise. The expectations on the board at b8ce4aa
were worked out by hand from that board before plan() was rewritten."""
from __future__ import annotations

import copy
import itertools
import random
import unittest

from support import (BOARD, board, fastpath, frozen_board, ids, live_board,
                     task, with_status)

VTX_026_PATHS = ["docs/decisions/0012-closed-standard-streams.md",
                 "docs/specification/language-v0.1.md", "tools/cli/"]


class TheBoardAtTheBase(unittest.TestCase):
    def test_today_nothing_is_ready_and_vtx026_holds_a_lane(self):
        result = fastpath.plan(frozen_board())
        self.assertEqual(result["planned"], [])
        self.assertEqual(result["queued"], [])
        self.assertEqual(result["held"], [{"task": "VTX-026", "board_status": "in_progress",
                                           "allowed_paths": VTX_026_PATHS, "by": "board"}])
        self.assertEqual(result["lanes"], {"limit": 3, "in_use": 1, "free": 2})
        self.assertEqual(result["awaiting_authorization"], [
            {"task": "VTX-012", "status": "backlog", "blocker": None,
             "allowed_paths": ["docs/rfcs/", "docs/specification/"]},
            {"task": "VTX-031", "status": "backlog", "blocker": None,
             "allowed_paths": ["docs/architecture/targets.md", "docs/rfcs/"]},
            {"task": "VTX-033", "status": "backlog", "blocker": None,
             "allowed_paths": ["orchestration/fastpath.py", "orchestration/tests/",
                               "orchestration/FASTPATH.md"]},
        ])
        self.assertEqual(result["disagreements"], [])

    def test_if_the_three_candidates_were_ready(self):
        result = fastpath.plan(with_status(frozen_board(), VTX_012="ready",
                                           VTX_031="ready", VTX_033="ready"))
        self.assertEqual(ids(result["planned"]), ["VTX-031", "VTX-033"])
        self.assertEqual(result["queued"],
                         [{"task": "VTX-012", "reason": "allowed_paths overlap VTX-026"}])
        self.assertEqual(result["awaiting_authorization"], [])
        self.assertEqual(result["planned"][1], {
            "task": "VTX-033",
            "title": frozen_board()["tasks"][32]["title"],
            "allowed_paths": ["orchestration/fastpath.py", "orchestration/tests/",
                              "orchestration/FASTPATH.md"],
            "primary": "Claude", "reviewer": "Claude reviewer agent"})

    def test_vtx012_and_vtx031_share_docs_rfcs(self):
        result = fastpath.plan(with_status(frozen_board(), VTX_026="done",
                                           VTX_012="ready", VTX_031="ready"))
        self.assertEqual(result["held"], [])
        self.assertEqual(ids(result["planned"]), ["VTX-012"])
        self.assertEqual(result["queued"],
                         [{"task": "VTX-031", "reason": "allowed_paths overlap VTX-012"}])
        self.assertEqual(ids(result["awaiting_authorization"]), ["VTX-028", "VTX-030", "VTX-033"])

    def test_overlaps_among_real_tasks(self):
        by_id = {t["id"]: t["allowed_paths"] for t in frozen_board()["tasks"]}
        expected = {("VTX-012", "VTX-026"): True, ("VTX-031", "VTX-026"): False,
                    ("VTX-012", "VTX-031"): True, ("VTX-033", "VTX-027"): False,
                    ("VTX-019", "VTX-008"): True, ("VTX-005", "VTX-009"): True,
                    ("VTX-029", "VTX-022"): True, ("VTX-004", "VTX-006"): False,
                    ("VTX-003", "VTX-004"): True, ("VTX-020", "VTX-021"): True,
                    ("VTX-030", "VTX-028"): False, ("VTX-014", "VTX-016"): True}
        for (left, right), overlap in expected.items():
            with self.subTest(pair=(left, right)):
                self.assertEqual(fastpath.overlapping(by_id[left], by_id[right]), overlap)
                self.assertEqual(fastpath.overlapping(by_id[right], by_id[left]), overlap)


class AnyBoard(unittest.TestCase):
    def assert_plan_obeys_the_board(self, value, result):
        by_id = {t["id"]: t for t in value["tasks"]}
        taken = [h["allowed_paths"] for h in result["held"]]
        self.assertLessEqual(len(result["planned"]), result["lanes"]["free"])
        # The board itself may hold more than three lanes; then nothing is planned.
        if result["planned"]:
            self.assertLessEqual(result["lanes"]["in_use"] + len(result["planned"]), 3)
        for entry in result["planned"]:
            source = by_id[entry["task"]]
            self.assertEqual(source["status"], "ready")
            self.assertIsNone(source.get("blocker"))
            self.assertTrue(all(by_id[d]["status"] == "done" for d in source["depends_on"]))
            for paths in taken:
                self.assertFalse(fastpath.overlapping(paths, entry["allowed_paths"]))
            taken.append(entry["allowed_paths"])
        open_ids = {t["id"] for t in value["tasks"] if t["status"] in OPEN}
        self.assertTrue(open_ids <= set(ids(result["held"])))

    def test_live_board(self):
        before = BOARD.read_bytes()
        value = live_board()
        self.assert_plan_obeys_the_board(value, fastpath.plan(value))
        self.assertEqual(BOARD.read_bytes(), before)

    def test_every_candidate_of_the_live_board_made_ready(self):
        value = copy.deepcopy(live_board())
        done = {t["id"] for t in value["tasks"] if t["status"] == "done"}
        for item in value["tasks"]:
            if item["status"] in ("backlog", "spec_required") and set(item["depends_on"]) <= done:
                item["status"] = "ready"
        self.assert_plan_obeys_the_board(value, fastpath.plan(value))


OPEN = ("in_progress", "independent_review", "validation", "awaiting_approval")


class Lanes(unittest.TestCase):
    def test_three_at_most_in_id_order_whatever_the_board_order(self):
        tasks = [task(name) for name in ("T5", "T1", "T4", "T2", "T3")]
        expected = None
        for order in itertools.permutations(tasks):
            result = fastpath.plan(board(*order))
            if expected is None:
                expected = result
            self.assertEqual(result, expected)
        self.assertEqual(ids(expected["planned"]), ["T1", "T2", "T3"])
        self.assertEqual(expected["queued"], [{"task": "T4", "reason": "no free lane"},
                                              {"task": "T5", "reason": "no free lane"}])

    def test_open_tasks_hold_lanes_and_paths(self):
        for status in OPEN:
            value = board(task("RUN", ["docs/specification/language-v0.1.md"], status=status),
                          task("A", ["docs/specification/"]), task("B"), task("C"), task("D"))
            with self.subTest(status=status):
                result = fastpath.plan(value)
                self.assertEqual(result["lanes"], {"limit": 3, "in_use": 1, "free": 2})
                self.assertEqual(ids(result["planned"]), ["B", "C"])
                self.assertEqual(result["queued"], [
                    {"task": "A", "reason": "allowed_paths overlap RUN"},
                    {"task": "D", "reason": "no free lane"}])

    def test_three_open_tasks_leave_no_lane(self):
        value = board(task("R1", status="in_progress"), task("R2", status="validation"),
                      task("R3", status="awaiting_approval"), task("R4", status="in_progress"),
                      task("A"))
        result = fastpath.plan(value)
        self.assertEqual(result["lanes"], {"limit": 3, "in_use": 4, "free": 0})
        self.assertEqual(result["queued"], [{"task": "A", "reason": "no free lane"}])

    def test_ids_are_ordered_as_text(self):
        # The prober's P6: character by character, so T10 comes before T2.
        result = fastpath.plan(board(*(task(name) for name in ("T2", "T9", "T10", "T11"))),
                               slots=2)
        self.assertEqual(ids(result["planned"]), ["T10", "T11"])
        self.assertEqual(result["queued"], [{"task": "T2", "reason": "no free lane"},
                                            {"task": "T9", "reason": "no free lane"}])

    def test_one_reason_is_given_the_first_that_applies(self):
        # The prober's report: the text when several reasons apply. In order: a blocker,
        # two failed rounds, no lane, an overlap.
        def reason(blocker=None, claims=(), running=3):
            runs = [task(f"R{i}", ["shared/"], status="in_progress") for i in range(running)]
            result = fastpath.plan(board(task("A", ["shared/a"], blocker=blocker), *runs), claims)
            self.assertEqual(ids(result["queued"]), ["A"])
            return result["queued"][0]["reason"]
        blocked = [{"task": "A", "status": "blocked"}]
        self.assertEqual(reason("x", blocked), "board.json records a blocker")
        self.assertEqual(reason(None, blocked), "the store records two failed rounds: escalate")
        self.assertEqual(reason(), "no free lane")
        self.assertEqual(reason(running=2), "allowed_paths overlap R0")

    def test_an_overlap_names_one_task_open_then_claimed_then_planned(self):
        # N overlaps two holders each time; the ids are chosen so that id order over all
        # of them would name the other one.
        claim = [{"task": "M", "status": "leased"}]
        claimed, waiting = task("M", ["m/"]), task("N", ["a/", "m/", "z/"])
        for holder, expected in ((task("Z", ["z/"], status="in_progress"), "Z"),
                                 (task("A", ["a/"]), "M")):
            with self.subTest(expected=expected):
                result = fastpath.plan(board(holder, claimed, waiting), claim)
                self.assertEqual(result["queued"], [
                    {"task": "N", "reason": f"allowed_paths overlap {expected}"}])

    def test_fewer_slots(self):
        result = fastpath.plan(board(task("A"), task("B")), slots=1)
        self.assertEqual(ids(result["planned"]), ["A"])
        self.assertEqual(result["lanes"], {"limit": 1, "in_use": 0, "free": 1})
        for slots in (0, 4, -1, True, "3", 2.0):
            with self.subTest(slots=slots), self.assertRaises(ValueError):
                fastpath.plan(board(task("A")), slots=slots)


class WhatIsNeverPlanned(unittest.TestCase):
    def test_only_ready_tasks_are_planned(self):
        statuses = ["backlog", "spec_required", "done", "blocked"] + list(OPEN)
        value = board(*(task(f"S{i}", status=s) for i, s in enumerate(statuses)))
        result = fastpath.plan(value)
        self.assertEqual(result["planned"], [])
        self.assertEqual(result["awaiting_authorization"], [
            {"task": "S0", "status": "backlog", "blocker": None, "allowed_paths": ["area/S0/"]},
            {"task": "S1", "status": "spec_required", "blocker": None,
             "allowed_paths": ["area/S1/"]}])

    def test_unfinished_dependencies_and_blockers(self):
        value = board(task("A", status="in_progress"),
                      task("B", status="backlog", deps=["A"]),
                      task("C", status="backlog", blocker="owner decides"),
                      task("D", blocker="owner decides"))
        result = fastpath.plan(value)
        self.assertEqual(result["planned"], [])
        # The prober's D1: C was left out without a word. It waits for the coordinator
        # like any other, and its entry says what else it waits for. B's prerequisite
        # is not done, so B is not listed.
        self.assertEqual(result["awaiting_authorization"], [
            {"task": "C", "status": "backlog", "blocker": "owner decides",
             "allowed_paths": ["area/C/"]}])
        self.assertEqual(result["queued"],
                         [{"task": "D", "reason": "board.json records a blocker"}])

    def test_a_blocker_is_any_value_but_null(self):
        # Review R103-3 (mutant R6): an empty, false or zero blocker still blocks.
        for blocker in ("", False, 0, [], {}):
            with self.subTest(blocker=blocker):
                result = fastpath.plan(board(task("A", blocker=blocker),
                                             task("B", status="backlog", blocker=blocker)))
                self.assertEqual(result["planned"], [])
                self.assertEqual(result["queued"],
                                 [{"task": "A", "reason": "board.json records a blocker"}])
                # The prober's D1: listed, with the blocker as board.json has it.
                self.assertEqual(result["awaiting_authorization"], [
                    {"task": "B", "status": "backlog", "blocker": blocker,
                     "allowed_paths": ["area/B/"]}])


class Overlap(unittest.TestCase):
    def test_by_whole_segments(self):
        cases = [(["compiler/ir/"], ["compiler/ir/mod.rs"], True),
                 (["docs/rfcs/"], ["docs/rfcs/a.md"], True),
                 (["a/b"], ["a/b/"], True),
                 (["Cargo.toml"], ["Cargo.toml"], True),
                 (["x/"], ["y/", "x/z/w"], True),
                 (["compiler/ir/"], ["compiler/irc/"], False),
                 (["docs/rfcs2/"], ["docs/rfcs/"], False),
                 (["Cargo.toml"], ["Cargo.lock"], False),
                 (["docs/"], ["Docs/"], False)]
        for left, right, expected in cases:
            with self.subTest(left=left, right=right):
                self.assertEqual(fastpath.overlapping(left, right), expected)

    def test_a_second_computation_agrees(self):
        # Written after the code: the definition, pair by pair, against overlapping()
        # on seeded random lists drawn from few names, so that nesting is common.
        def by_definition(left, right):
            def segments(path):
                return path[:-1].split("/") if path.endswith("/") else path.split("/")
            return any(a[:len(b)] == b or b[:len(a)] == a
                       for a in map(segments, left) for b in map(segments, right))
        rng = random.Random(33)
        names = ["a", "b", "ab", "a.b", "é", "a-"]
        def paths():
            return ["/".join(rng.choice(names) for _ in range(rng.randint(1, 4)))
                    + rng.choice(["", "/"]) for _ in range(rng.randint(1, 6))]
        outcomes = set()
        for _ in range(3000):
            left, right = paths(), paths()
            expected = by_definition(left, right)
            outcomes.add(expected)
            self.assertEqual(fastpath.overlapping(left, right), expected, (left, right))
        self.assertEqual(outcomes, {True, False})


class TheStoreAndTheBoard(unittest.TestCase):
    """Claims as Store.claims() reports them; only task and status are read."""

    def plan(self, *claims, tasks=None):
        value = board(*(tasks or (task("A"), task("B"), task("C", status="backlog"),
                                  task("D", status="done"), task("E", status="in_progress"))))
        return fastpath.plan(value, [{"task": t, "status": s} for t, s in claims])

    def test_a_claim_on_a_ready_task_holds_it(self):
        result = self.plan(("A", "testing"))
        self.assertEqual(ids(result["held"]), ["E", "A"])
        self.assertEqual(result["held"][1]["by"], "store")
        self.assertEqual(ids(result["planned"]), ["B"])
        self.assertEqual(result["lanes"]["in_use"], 2)
        # Review R103-3 (mutant R2): what holds a lane is not also queued.
        self.assertEqual(result["queued"], [])

    def test_a_parked_claim_still_holds(self):
        self.assertEqual(ids(self.plan(("A", "needs_reconcile"))["held"]), ["E", "A"])

    def test_a_claim_on_a_done_task_holds_nothing(self):
        result = self.plan(("D", "verification"))
        self.assertEqual(ids(result["held"]), ["E"])
        self.assertEqual(result["disagreements"], [])

    def test_a_claim_on_an_open_task_counts_once(self):
        result = self.plan(("E", "review"))
        self.assertEqual(result["held"], [{"task": "E", "board_status": "in_progress",
                                           "allowed_paths": ["area/E/"], "by": "board"}])

    def test_board_wins_over_a_claim_on_a_task_it_does_not_mark_ready(self):
        result = self.plan(("C", "leased"))
        self.assertEqual(ids(result["held"]), ["E"])
        self.assertEqual(result["disagreements"], [{
            "task": "C", "store": "leased", "board": "backlog",
            "resolution": "board.json is right: the claim holds no lane and no path"}])

    def test_board_wins_over_a_claim_on_a_task_it_does_not_have(self):
        result = self.plan(("Z", "testing"))
        self.assertEqual(ids(result["held"]), ["E"])
        self.assertEqual(result["disagreements"], [{
            "task": "Z", "store": "testing", "board": None,
            "resolution": "board.json is right: the claim holds no lane and no path"}])

    def test_a_task_the_store_blocked_is_not_planned_and_the_board_keeps_its_status(self):
        result = self.plan(("A", "blocked"))
        self.assertEqual(ids(result["planned"]), ["B"])
        self.assertEqual(result["queued"], [
            {"task": "A", "reason": "the store records two failed rounds: escalate"}])
        self.assertEqual(result["disagreements"], [{
            "task": "A", "store": "blocked", "board": "ready",
            "resolution": "board.json is right about the status; the store advises escalation"}])

    def test_a_claim_blocked_in_both_is_no_disagreement(self):
        # Review R103-3 (mutant R1): the store and board.json agree.
        result = self.plan(("A", "blocked"), tasks=(task("A", status="blocked"), task("B")))
        self.assertEqual((ids(result["held"]), ids(result["planned"])), ([], ["B"]))
        self.assertEqual((result["queued"], result["disagreements"]), ([], []))

    def test_a_blocked_claim_against_every_board_status(self):
        # Rows of FASTPATH.md's table that no test covered: a blocked claim holds nothing
        # of its own, and is a disagreement unless board.json says blocked or done.
        escalation = "board.json is right about the status; the store advises escalation"
        for status in ("ready", "backlog", "spec_required", *OPEN, "blocked", "done", None):
            tasks = [task("B")] + ([task("A", status=status)] if status else [])
            with self.subTest(board=status):
                result = self.plan(("A", "blocked"), tasks=tasks)
                self.assertEqual(ids(result["held"]), ["A"] if status in OPEN else [])
                self.assertEqual(ids(result["planned"]), ["B"])
                self.assertEqual(result["disagreements"], [] if status in ("blocked", "done") else [
                    {"task": "A", "store": "blocked", "board": status, "resolution": escalation}])

    def test_which_paths_a_claim_holds(self):
        # The prober's report: stored, the board's, or both. Both, while the lease is live
        # and while board.json marks the task ready; else, for an open task, the board's.
        claim = {"task": "A", "status": "testing", "lease_until": 2000, "allowed_paths": ["old/"]}
        both = ["area/A/", "old/"]
        for status, now, by, paths, disagreements in (
                ("ready", 1999, "store", both, ["A"]), ("ready", 2000, "store", both, []),
                ("in_progress", 1999, "board", both, ["A"]),
                ("in_progress", 2000, "board", ["area/A/"], []),
                ("done", 1999, "store", both, ["A"])):
            with self.subTest(board=status, now=now):
                result = fastpath.plan(board(task("A", status=status)), [claim], now=now)
                self.assertEqual(result["held"], [{"task": "A", "board_status": status,
                                                   "allowed_paths": paths, "by": by}])
                self.assertEqual(ids(result["disagreements"]), disagreements)

    def test_a_live_claim_on_an_open_task_with_the_same_paths_agrees(self):
        claim = {"task": "A", "status": "testing", "lease_until": 2000,
                 "allowed_paths": ["area/A/"]}
        result = fastpath.plan(board(task("A", status="in_progress")), [claim], now=1999)
        self.assertEqual((len(result["held"]), result["lanes"]["in_use"]), (1, 1))
        self.assertEqual(result["held"][0]["allowed_paths"], ["area/A/"])
        self.assertEqual(result["disagreements"], [])

    def test_a_released_claim_holds_nothing(self):
        result = self.plan(("A", "released"))
        self.assertEqual(ids(result["planned"]), ["A", "B"])
        self.assertEqual(result["disagreements"], [])

    def test_malformed_claims_are_refused(self):
        for claims in ([{"task": "A"}], [{"status": "leased"}], [{"task": "A", "status": "won"}],
                       ["A"], [{"task": 1, "status": "leased"}],
                       # Review R103-GPT-1: a lease's end and the stored paths, when given.
                       [{"task": "A", "status": "leased", "lease_until": "2000"}],
                       [{"task": "A", "status": "leased", "lease_until": True}],
                       [{"task": "A", "status": "leased", "allowed_paths": "a/"}],
                       [{"task": "A", "status": "leased", "allowed_paths": ["../a/"]}]):
            with self.subTest(claims=claims), self.assertRaises(ValueError):
                fastpath.plan(board(task("A")), claims)
        for now in ("1000", True, 1000.5):
            with self.subTest(now=now), self.assertRaises(ValueError):
                fastpath.plan(board(task("A")), now=now)

    def test_a_live_claim_holds_its_lane_and_paths_whatever_the_board_says(self):
        # Review R103-GPT-1, written before the fix: a claim given its lease's end and
        # its stored paths holds both while the lease is live, here on a task the board
        # marks done; once the lease has ended, board.json alone decides.
        live = {"task": "D", "status": "testing", "lease_until": 2000,
                "allowed_paths": ["area/A/"]}
        value = board(task("A"), task("B"), task("D", status="done"))
        result = fastpath.plan(value, [live], now=1999)
        self.assertEqual([(h["task"], h["by"]) for h in result["held"]], [("D", "store")])
        self.assertIn("area/A/", result["held"][0]["allowed_paths"])
        self.assertEqual(result["queued"], [{"task": "A", "reason": "allowed_paths overlap D"}])
        self.assertEqual((ids(result["planned"]), result["lanes"]["in_use"]), (["B"], 1))
        self.assertEqual([(d["task"], d["board"]) for d in result["disagreements"]],
                         [("D", "done")])
        result = fastpath.plan(value, [live], now=2000)
        self.assertEqual((result["held"], ids(result["planned"]), result["disagreements"]),
                         ([], ["A", "B"], []))


if __name__ == "__main__":
    unittest.main()
