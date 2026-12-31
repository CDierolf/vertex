"""The store: claims, test and review rounds, and recovery, in a SQLite file
outside the repository. Two failed rounds end in blocked; an expired claim is
parked, never taken over; a stale worker cannot write over a newer claim.
The expected states were written by hand from the transition table in
FASTPATH.md before Store was rewritten."""
from __future__ import annotations

import hashlib
import json
import multiprocessing
import sqlite3
import tempfile
import threading
import time
import unittest
from pathlib import Path
from unittest import mock

from support import BASE, HEAD, LATER, NEXT, board, fastpath, task

Refused = fastpath.Refused


def race(path, value, task_id, barrier, answers):
    """One competitor: opens the store, waits for the others, then claims."""
    with fastpath.Store(path) as store:
        barrier.wait(timeout=30)
        try:
            answers.put(store.claim(value, task_id, f"racer-{task_id}",
                                    head=HEAD, base=BASE, now=1000))
        except Refused:
            answers.put(None)


class StoreTest(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory(prefix="vtx033-store-")
        self.addCleanup(self.tmp.cleanup)
        self.path = Path(self.tmp.name) / "fastpath.sqlite"
        self.store = fastpath.Store(self.path)
        self.addCleanup(lambda: self.store.close())
        self.board = board(task("A"), task("B"), task("C"), task("D"))

    def claim(self, name="A", now=1000, ttl=600, value=None):
        return self.store.claim(value or self.board, name, "implementer",
                                head=HEAD, base=BASE, now=now, ttl=ttl)

    def status(self, name="A"):
        return {c["task"]: c for c in self.store.claims()}[name]["status"]


class Claims(StoreTest):
    def test_only_a_task_the_board_marks_ready(self):
        value = board(task("A", status="backlog"), task("B", blocker="owner"),
                      task("C", status="in_progress"), task("D", status="done"))
        for name, reason in (("A", "does not mark it ready"), ("B", "blocker"),
                             ("C", "does not mark it ready"), ("D", "does not mark it ready")):
            with self.subTest(task=name), self.assertRaisesRegex(Refused, reason):
                self.claim(name, value=value)
        self.assertEqual(self.store.claims(), [])
        with self.assertRaisesRegex(ValueError, "unknown task"):
            self.claim("Z")

    def test_three_lanes_then_none_then_one_when_done_and_the_lease_ends(self):
        for name in "ABC":
            self.assertRegex(self.claim(name), r"\A[0-9a-f]{32}\Z")
        with self.assertRaisesRegex(Refused, "no free lane"):
            self.claim("D")
        finished = board(task("A", status="done"), task("B"), task("C"), task("D"))
        # Changed for review R103-GPT-1: while A's lease is live, board.json marking A
        # done is not taken as proof that its worker stopped; the lease's end is.
        with self.assertRaisesRegex(Refused, "no free lane"):
            self.claim("D", value=finished, now=1599)
        self.assertTrue(self.claim("D", value=finished, now=1600))

    def test_lanes_and_paths_held_by_the_board(self):
        value = board(task("RUN", ["docs/specification/x.md"], status="in_progress"),
                      task("A", ["docs/specification/"]), task("B"))
        with self.assertRaisesRegex(Refused, "allowed_paths overlap RUN"):
            self.claim("A", value=value)
        self.assertTrue(self.claim("B", value=value))

    def test_overlapping_claims(self):
        value = board(task("A", ["docs/rfcs/"]), task("B", ["docs/rfcs/b.md"]))
        self.claim("A", value=value)
        with self.assertRaisesRegex(Refused, "allowed_paths overlap A"):
            self.claim("B", value=value)

    def test_one_claim_per_task(self):
        self.claim("A")
        with self.assertRaisesRegex(Refused, "claimed in the store"):
            self.claim("A")
        self.assertEqual(len(self.store.claims()), 1)

    def test_a_claim_is_judged_by_what_is_held_not_by_the_plan_s_order(self):
        # Written after the code: the plan's id order is advice, and the coordinator may
        # claim what the plan queues behind a task that nobody has claimed yet.
        value = board(task("A", ["docs/rfcs/"]), task("B", ["docs/rfcs/b.md"]), task("C"),
                      task("D"), task("E"))
        result = fastpath.plan(value)
        self.assertEqual(ids_of(result["planned"]), ["A", "C", "D"])
        self.assertEqual(result["queued"], [{"task": "B", "reason": "allowed_paths overlap A"},
                                            {"task": "E", "reason": "no free lane"}])
        self.assertTrue(self.claim("E", value=value))
        self.assertTrue(self.claim("B", value=value))
        with self.assertRaisesRegex(Refused, "allowed_paths overlap B"):
            self.claim("A", value=value)
        self.assertTrue(self.claim("C", value=value))
        with self.assertRaisesRegex(Refused, "no free lane"):
            self.claim("D", value=value)

    def test_arguments(self):
        bad = [dict(head="a" * 39), dict(head="A" * 40), dict(base="g" * 40),
               dict(ttl=0), dict(ttl=86401), dict(ttl=True), dict(owner=""),
               dict(owner="x" * 121), dict(owner=" ")]
        for change in bad:
            values = dict(head=HEAD, base=BASE, ttl=600, owner="implementer")
            values.update(change)
            owner = values.pop("owner")
            with self.subTest(change=change), self.assertRaises(ValueError):
                self.store.claim(self.board, "A", owner, now=1000, **values)
        self.assertTrue(self.store.claim(self.board, "A", "x" * 120, head=HEAD, base=BASE,
                                         now=1000, ttl=86400))
        self.assertTrue(self.store.claim(self.board, "B", "w", head=HEAD, base=BASE,
                                         now=1000, ttl=1))


class ReservationsAcrossSnapshots(StoreTest):
    """Review R103-GPT-1, written before the fix: a claim keeps the paths it was given
    while its lease is live, whatever another process's board.json says, and its lane
    with them. Board.json still decides what may start."""

    FIRST = board(task("A", ["docs/rfcs/"]), task("B", ["docs/rfcs/b.md"]), task("C"))
    SECONDS = {
        "A missing": board(task("B", ["docs/rfcs/b.md"]), task("C")),
        "A done": board(task("A", ["docs/rfcs/"], status="done"), task("B", ["docs/rfcs/b.md"]),
                        task("C")),
        "A backlog": board(task("A", ["docs/rfcs/"], status="backlog"),
                           task("B", ["docs/rfcs/b.md"]), task("C")),
        "A blocked on the board": board(task("A", ["docs/rfcs/"], status="blocked"),
                                        task("B", ["docs/rfcs/b.md"]), task("C")),
        "A ready elsewhere": board(task("A", ["elsewhere/"]), task("B", ["docs/rfcs/b.md"]),
                                   task("C")),
    }

    def test_a_live_claim_keeps_its_paths_whatever_the_snapshot(self):
        self.claim("A", value=self.FIRST, now=1000)
        for name, second in self.SECONDS.items():
            with self.subTest(second=name):
                with self.assertRaisesRegex(Refused, "allowed_paths overlap A"):
                    self.claim("B", value=second, now=1599)
                result = fastpath.plan(second, self.store.claims(), now=1599)
                self.assertEqual(result["queued"],
                                 [{"task": "B", "reason": "allowed_paths overlap A"}])
                self.assertEqual([(h["task"], h["by"]) for h in result["held"]], [("A", "store")])
                self.assertIn("docs/rfcs/", result["held"][0]["allowed_paths"])
                self.assertEqual([d["task"] for d in result["disagreements"]], ["A"])
                self.assertRegex(result["disagreements"][0]["resolution"], "reconcile")
        self.assertEqual(self.store.claims()[0]["allowed_paths"], ["docs/rfcs/"])

    def test_the_lease_s_end_frees_the_paths_unless_the_board_still_says_ready(self):
        self.claim("A", value=self.FIRST, now=1000)
        for name in ("A missing", "A done", "A backlog", "A blocked on the board"):
            with self.subTest(second=name):
                result = fastpath.plan(self.SECONDS[name], self.store.claims(), now=1600)
                self.assertEqual([p["task"] for p in result["planned"]], ["B", "C"])
        with self.assertRaisesRegex(Refused, "allowed_paths overlap A"):
            self.claim("B", value=self.SECONDS["A ready elsewhere"], now=1600)
        self.assertTrue(self.claim("B", value=self.SECONDS["A missing"], now=1600))

    def test_a_reconciled_claim_frees_its_paths_before_the_lease_ends(self):
        token = self.claim("A", value=self.FIRST, now=1000)
        self.store.transition("A", token, HEAD, "reconcile_required", "p", now=1001)
        with self.assertRaisesRegex(Refused, "allowed_paths overlap A"):
            self.claim("B", value=self.SECONDS["A missing"], now=1002)
        self.store.release("A", "worktree checked", now=1003)
        self.assertTrue(self.claim("B", value=self.SECONDS["A missing"], now=1004))

    def test_lanes_hold_across_snapshots(self):
        for name in "ABC":
            self.claim(name, value=board(task("A", ["a/"]), task("B", ["b/"]), task("C", ["c/"])))
        with self.assertRaisesRegex(Refused, "no free lane"):
            self.claim("D", value=board(task("D", ["d/"])), now=1599)
        self.assertTrue(self.claim("D", value=board(task("D", ["d/"])), now=1600))


class Race(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory(prefix="vtx033-race-")
        self.addCleanup(self.tmp.cleanup)
        self.ctx = multiprocessing.get_context("spawn")

    def run_race(self, path, value, task_ids):
        barrier = self.ctx.Barrier(len(task_ids))
        answers = self.ctx.Queue()
        racers = [self.ctx.Process(target=race, args=(str(path), value, name, barrier, answers))
                  for name in task_ids]
        for racer in racers:
            racer.start()
        results = [answers.get(timeout=60) for _ in racers]
        for racer in racers:
            racer.join(timeout=30)
            self.assertEqual(racer.exitcode, 0)
        return results

    def test_two_processes_one_task_one_winner(self):
        for round_number in range(12):
            path = Path(self.tmp.name) / f"one-{round_number}.sqlite"
            fastpath.Store(path).close()
            results = self.run_race(path, board(task("A")), ["A", "A"])
            self.assertEqual(sum(r is not None for r in results), 1, results)

    def test_two_processes_two_snapshots_never_both_claim(self):
        # Review R103-GPT-1: each process sees only its own task, and each snapshot
        # alone allows its claim; the two overlap, so exactly one wins.
        first = board(task("A", ["docs/rfcs/"]))
        second = board(task("B", ["docs/rfcs/b.md"]))
        for round_number in range(8):
            path = Path(self.tmp.name) / f"snap-{round_number}.sqlite"
            fastpath.Store(path).close()
            barrier = self.ctx.Barrier(2)
            answers = self.ctx.Queue()
            racers = [self.ctx.Process(target=race, args=(str(path), value, name, barrier,
                                                          answers))
                      for value, name in ((first, "A"), (second, "B"))]
            for racer in racers:
                racer.start()
            results = [answers.get(timeout=60) for _ in racers]
            for racer in racers:
                racer.join(timeout=30)
                self.assertEqual(racer.exitcode, 0)
            self.assertEqual(sum(r is not None for r in results), 1, results)
            with fastpath.Store(path) as store:
                self.assertEqual(len(store.claims()), 1)

    def test_four_processes_four_tasks_three_lanes(self):
        value = board(task("A"), task("B"), task("C"), task("D"))
        for round_number in range(4):
            # No store yet: the four also race to create it.
            path = Path(self.tmp.name) / f"four-{round_number}.sqlite"
            results = self.run_race(path, value, ["A", "B", "C", "D"])
            self.assertEqual(sum(r is not None for r in results), 3, results)
            with fastpath.Store(path) as store:
                self.assertEqual(len(store.claims()), 3)


class Rounds(StoreTest):
    def test_a_failed_test_then_a_failed_review_is_blocked(self):
        token = self.claim()
        self.assertEqual(self.store.transition("A", token, HEAD, "tests_started", "k1", now=1001),
                         "testing")
        self.assertEqual(self.store.transition("A", token, HEAD, "tests_failed", "k2", now=1002),
                         "rework")
        self.assertEqual(self.store.transition("A", token, HEAD, "new_revision", "k3", now=1003,
                                               next_head=NEXT), "testing")
        self.assertEqual(self.store.transition("A", token, NEXT, "tests_passed", "k4", now=1004),
                         "review")
        self.assertEqual(self.store.transition("A", token, NEXT, "review_changes_requested", "k5",
                                               now=1005), "blocked")
        claim = self.store.claims()[0]
        self.assertEqual((claim["status"], claim["failed_rounds"]), ("blocked", 2))

    def test_two_failed_test_rounds_are_blocked(self):
        token = self.claim()
        self.store.transition("A", token, HEAD, "tests_failed", "k1", now=1001)
        self.store.transition("A", token, HEAD, "new_revision", "k2", now=1002, next_head=NEXT)
        self.assertEqual(self.store.transition("A", token, NEXT, "tests_failed", "k3", now=1003),
                         "blocked")

    def test_two_failed_reviews_are_blocked(self):
        token = self.claim()
        self.store.transition("A", token, HEAD, "tests_passed", "k1", now=1001)
        self.store.transition("A", token, HEAD, "review_changes_requested", "k2", now=1002)
        self.store.transition("A", token, HEAD, "new_revision", "k3", now=1003, next_head=NEXT)
        self.store.transition("A", token, NEXT, "tests_passed", "k4", now=1004)
        self.assertEqual(self.store.transition("A", token, NEXT, "review_changes_requested",
                                               "k5", now=1005), "blocked")

    def test_one_failed_round_is_rework(self):
        token = self.claim()
        self.store.transition("A", token, HEAD, "tests_passed", "k1", now=1001)
        self.assertEqual(self.store.transition("A", token, HEAD, "review_changes_requested", "k2",
                                               now=1002), "rework")
        self.assertEqual(self.store.claims()[0]["failed_rounds"], 1)

    def test_blocked_accepts_nothing(self):
        token = self.claim()
        self.store.transition("A", token, HEAD, "tests_failed", "k1", now=1001)
        self.store.transition("A", token, HEAD, "new_revision", "k2", now=1002, next_head=NEXT)
        self.store.transition("A", token, NEXT, "tests_failed", "k3", now=1003)
        for kind in ("tests_started", "tests_passed", "new_revision", "renew",
                     "reconcile_required", "review_approved_reported"):
            with self.subTest(kind=kind), self.assertRaisesRegex(Refused, "does not accept"):
                self.store.transition("A", token, NEXT, kind, f"x-{kind}", now=1004,
                                      next_head=LATER if kind == "new_revision" else None)
        with self.assertRaisesRegex(Refused, "needs_reconcile"):
            self.store.release("A", "giving up", now=1005)
        with self.assertRaisesRegex(Refused, "two failed rounds"):
            self.claim("A", now=1006)

    def test_approval_reported_is_not_a_merge_and_a_new_head_voids_it(self):
        token = self.claim()
        self.store.transition("A", token, HEAD, "tests_passed", "k1", now=1001)
        self.assertEqual(self.store.transition("A", token, HEAD, "review_approved_reported", "k2",
                                               now=1002), "verification")
        self.assertEqual(self.store.transition("A", token, HEAD, "new_revision", "k3", now=1003,
                                               next_head=NEXT), "testing")
        with self.assertRaisesRegex(Refused, "stale head"):
            self.store.transition("A", token, HEAD, "tests_passed", "k4", now=1004)
        self.assertEqual(self.store.claims()[0]["failed_rounds"], 0)

    def test_a_second_review_may_request_changes_after_the_first_approved(self):
        # GOVERNANCE.md since #90: the reviewer agent reviews Claude's change first, then
        # the other vendor does. Its request for changes is a failed round like any other.
        token = self.claim()
        for number, (head, state) in enumerate(((HEAD, "rework"), (NEXT, "blocked"))):
            at = 1001 + 10 * number
            self.store.transition("A", token, head, "tests_passed", f"t{number}", now=at)
            self.assertEqual(self.store.transition(
                "A", token, head, "review_approved_reported", f"a{number}", now=at + 1),
                "verification")
            self.assertEqual(self.store.transition(
                "A", token, head, "review_changes_requested", f"c{number}", now=at + 2), state)
            self.assertEqual(self.store.claims()[0]["failed_rounds"], number + 1)
            if state == "rework":
                self.store.transition("A", token, HEAD, "new_revision", "n", now=at + 3,
                                      next_head=NEXT)
        self.assertEqual(self.store.stats()["failed_rounds"]["A"], {"tests": 0, "review": 2})

    def test_order_of_events(self):
        token = self.claim()
        with self.assertRaisesRegex(Refused, "does not accept"):
            self.store.transition("A", token, HEAD, "review_changes_requested", "k1", now=1001)
        with self.assertRaisesRegex(Refused, "does not accept"):
            self.store.transition("A", token, HEAD, "review_approved_reported", "k2", now=1001)
        self.store.transition("A", token, HEAD, "tests_started", "k3", now=1002)
        with self.assertRaisesRegex(Refused, "does not accept"):
            self.store.transition("A", token, HEAD, "tests_started", "k4", now=1003)
        with self.assertRaisesRegex(ValueError, "new full SHA"):
            self.store.transition("A", token, HEAD, "new_revision", "k5", now=1003, next_head=HEAD)
        with self.assertRaisesRegex(ValueError, "only new_revision"):
            self.store.transition("A", token, HEAD, "tests_passed", "k6", now=1003, next_head=NEXT)
        with self.assertRaisesRegex(ValueError, "unknown event"):
            self.store.transition("A", token, HEAD, "merged", "k7", now=1003)

    def reached(self, state):
        """A new store whose claim on A is in the state; the store and the claim's token."""
        store = fastpath.Store(":memory:")
        self.addCleanup(store.close)
        token = store.claim(self.board, "A", "w", head=HEAD, base=BASE, now=1000)
        for number, event in enumerate(self.WAYS[state]):
            store.transition("A", token, HEAD, event, f"way{number}", now=1001)
        self.assertEqual(store.claims()[0]["status"], state)
        return store, token

    WAYS = {"leased": [], "testing": ["tests_started"], "rework": ["tests_failed"],
            "review": ["tests_passed"],
            "verification": ["tests_passed", "review_approved_reported"],
            "needs_reconcile": ["reconcile_required"]}

    def test_what_every_working_state_accepts_and_a_parked_claim_does_not(self):
        # Written after the code: FASTPATH.md's table says "any working state" three times.
        working = ("leased", "testing", "rework", "review", "verification")
        for state in working:
            for event, after in (("new_revision", "testing"), ("renew", state),
                                 ("reconcile_required", "needs_reconcile")):
                with self.subTest(state=state, event=event):
                    store, token = self.reached(state)
                    self.assertEqual(store.transition(
                        "A", token, HEAD, event, "k", now=1002,
                        next_head=NEXT if event == "new_revision" else None), after)
        store, token = self.reached("needs_reconcile")
        for event in ("tests_started", "tests_failed", "tests_passed", "review_changes_requested",
                      "review_approved_reported", "new_revision", "reconcile_required", "renew"):
            with self.subTest(state="needs_reconcile", event=event), \
                    self.assertRaisesRegex(Refused, "needs_reconcile does not accept"):
                store.transition("A", token, HEAD, event, f"k-{event}", now=1002,
                                 next_head=NEXT if event == "new_revision" else None)


class Idempotency(StoreTest):
    def test_the_same_key_twice_records_once(self):
        token = self.claim()
        self.assertEqual(self.store.transition("A", token, HEAD, "tests_failed", "f1", now=1001),
                         "rework")
        self.assertEqual(self.store.transition("A", token, HEAD, "tests_failed", "f1", now=1002),
                         "rework")
        self.assertEqual(self.store.claims()[0]["failed_rounds"], 1)
        self.assertEqual(self.store.stats()["events_by_kind"], {"claimed": 1, "tests_failed": 1})

    def test_a_key_reused_for_something_else(self):
        token = self.claim()
        self.store.transition("A", token, HEAD, "tests_failed", "f1", now=1001)
        with self.assertRaisesRegex(Refused, "idempotency key"):
            self.store.transition("A", token, HEAD, "review_changes_requested", "f1", now=1002)
        other = self.claim("B")
        with self.assertRaisesRegex(Refused, "idempotency key"):
            self.store.transition("B", other, HEAD, "tests_failed", "f1", now=1003)
        # Written after the code, when mutant M12 survived: the same key and event at a
        # new head would otherwise return the old state and lose a failed round.
        self.store.transition("A", token, HEAD, "new_revision", "r1", now=1004, next_head=NEXT)
        with self.assertRaisesRegex(Refused, "idempotency key"):
            self.store.transition("A", token, NEXT, "tests_failed", "f1", now=1005)
        # Review R103-3 (mutant R10), the reviewer's case: the same new_revision key
        # with another next head is refused, not answered with the old state.
        with self.assertRaisesRegex(Refused, "idempotency key"):
            self.store.transition("A", token, HEAD, "new_revision", "r1", now=1006,
                                  next_head=LATER)

    def test_a_refused_event_leaves_its_key_free(self):
        # Written after the code: a refusal records nothing, its key included, so the same
        # key is judged anew, with the same event or another.
        token = self.claim()
        before = (self.store.claims(), self.store.stats())
        with self.assertRaisesRegex(Refused, "does not accept"):
            self.store.transition("A", token, HEAD, "review_approved_reported", "k1", now=1001)
        with self.assertRaisesRegex(Refused, "stale head"):
            self.store.transition("A", token, NEXT, "tests_passed", "k2", now=1002)
        self.assertEqual((self.store.claims(), self.store.stats()), before)
        self.assertEqual(self.store.transition("A", token, HEAD, "tests_started", "k2", now=1003),
                         "testing")
        self.store.transition("A", token, HEAD, "tests_passed", "k3", now=1004)
        self.assertEqual(self.store.transition("A", token, HEAD, "review_approved_reported", "k1",
                                               now=1005), "verification")

    def test_a_replay_is_answered_with_the_state_recorded_then(self):
        # The prober's P9, P9b and P16: also after a new head, once the lease has ended,
        # while the claim is parked and once it is blocked. It changes and renews nothing.
        token = self.claim(ttl=100)
        passed = ("A", token, HEAD, "tests_passed", "k1")
        self.store.transition(*passed, now=1010)
        self.store.transition("A", token, HEAD, "new_revision", "k2", now=1020, next_head=NEXT)
        before = self.store.claims()
        self.assertEqual(self.store.transition(*passed, now=1030), "review")
        self.assertEqual(self.store.transition("A", token, HEAD, "new_revision", "k2", now=1030,
                                               next_head=NEXT), "testing")
        self.assertEqual(self.store.transition(*passed, now=1120), "review")
        self.assertEqual(self.store.claims(), before)
        self.assertEqual(before[0]["lease_until"], 1120)
        with self.assertRaisesRegex(Refused, "lease expired"):
            self.store.transition("A", token, NEXT, "renew", "k3", now=1120)
        self.store.recover(now=1120, mark=True)
        self.assertEqual(self.store.transition(*passed, now=1121), "review")
        self.assertEqual(self.status(), "needs_reconcile")

    def test_a_replay_of_the_event_that_blocked_the_claim(self):
        token = self.claim()
        self.store.transition("A", token, HEAD, "tests_failed", "k1", now=1001)
        self.store.transition("A", token, HEAD, "new_revision", "k2", now=1002, next_head=NEXT)
        for now in (1003, 1004):
            self.assertEqual(self.store.transition("A", token, NEXT, "tests_failed", "k3",
                                                   now=now), "blocked")
        self.assertEqual(self.store.claims()[0]["failed_rounds"], 2)

    def test_a_key_is_spent_for_every_later_claim_too(self):
        # The prober's P17: a key belongs to the whole store. A later claim of the same
        # task may not use an earlier one's again, whichever way that one was released.
        for name, blocked in (("A", False), ("B", True)):
            with self.subTest(released_from="blocked" if blocked else "needs_reconcile"):
                old = self.claim(name)
                self.store.transition(name, old, HEAD, "tests_failed", f"{name}:g1:r1", now=1001)
                if blocked:
                    self.store.transition(name, old, HEAD, "new_revision", f"{name}:g1:n",
                                          now=1002, next_head=NEXT)
                    self.store.transition(name, old, NEXT, "tests_failed", f"{name}:g1:r2",
                                          now=1003)
                else:
                    self.store.transition(name, old, HEAD, "reconcile_required", f"{name}:g1:p",
                                          now=1002)
                self.store.release(name, "one more try", board=self.board, now=1004)
                new = self.claim(name, now=1005)
                before = self.store.claims()
                with self.assertRaisesRegex(Refused, "idempotency key"):
                    self.store.transition(name, new, HEAD, "tests_failed", f"{name}:g1:r1",
                                          now=1006)
                self.assertEqual(self.store.claims(), before)
                self.assertEqual(self.store.transition(name, new, HEAD, "tests_started",
                                                       f"{name}:g2:r1", now=1007), "testing")

    def test_keys(self):
        token = self.claim()
        for key in ("", "x" * 161, "a b", "a\tb", "claim:A:1", "release:A:1", "recovery:A:1:1", 7):
            with self.subTest(key=key), self.assertRaises(ValueError):
                self.store.transition("A", token, HEAD, "renew", key, now=1001)
        self.assertEqual(self.store.transition("A", token, HEAD, "renew", "x" * 160, now=1001),
                         "leased")

    def test_a_key_holds_no_control_character_beyond_ascii_either(self):
        # Written before the fix: the manual called keys printable, and U+0080 to U+009F were
        # let through. Review R103-3 found the same in paths, and it is one rule for both now.
        token = self.claim()
        for number in (*range(32), *range(127, 160)):
            with self.subTest(char=hex(number)), self.assertRaises(ValueError):
                self.store.transition("A", token, HEAD, "renew", f"k{chr(number)}1", now=1001)
        for key in ("caf\u00e9:g1", "\u5de5\u4f5c:g1", "a\u00a0b"):
            with self.subTest(key=key):
                self.assertEqual(self.store.transition("A", token, HEAD, "renew", key, now=1001),
                                 "leased")


class Recovery(StoreTest):
    def test_expired_claims_are_parked_and_never_taken_over(self):
        value = board(task("A", ["docs/rfcs/"]), task("B", ["docs/rfcs/b.md"]), task("C"))
        token = self.claim("A", value=value, ttl=5)
        report = self.store.recover(now=1004)
        self.assertEqual((report[0]["status"], report[0]["lease_expired"]), ("leased", False))
        report = self.store.recover(now=1005)
        self.assertEqual((report[0]["status"], report[0]["lease_expired"]), ("leased", True))
        with self.assertRaisesRegex(Refused, "lease expired"):
            self.store.transition("A", token, HEAD, "tests_failed", "late", now=1005)
        self.assertEqual(self.store.recover(now=1005, mark=True)[0]["status"], "needs_reconcile")
        # Review R103-3 (mutant R3): a parked claim still reports its lease as run out.
        self.assertEqual([(c["status"], c["lease_expired"]) for c in self.store.recover(now=1006)],
                         [("needs_reconcile", True)])
        self.assertEqual(self.store.recover(now=1006, mark=True)[0]["status"], "needs_reconcile")
        self.assertEqual(self.store.stats()["events_by_kind"],
                         {"claimed": 1, "recovery_required": 1})
        with self.assertRaisesRegex(Refused, "claimed in the store"):
            self.claim("A", value=value, now=1007)
        with self.assertRaisesRegex(Refused, "allowed_paths overlap A"):
            self.claim("B", value=value, now=1007)
        self.assertTrue(self.claim("C", value=value, now=1007))
        with self.assertRaisesRegex(Refused, "does not accept"):
            self.store.transition("A", token, HEAD, "renew", "r", now=1007)

    def test_a_parked_claim_holds_what_the_board_lets_it_once_its_lease_has_ended(self):
        # The prober's P10: FASTPATH.md's table and its Recovery text disagreed. The table
        # is right: with the lease over, board.json decides. Parked by hand with the lease
        # still live, the claim holds its lane and paths whatever board.json says.
        token = self.claim("A", ttl=10)
        self.store.transition("A", token, HEAD, "reconcile_required", "p", now=1005)
        waiting = board(task("A", status="backlog"), task("B"))
        for value, now, held, disagreements in ((self.board, 1015, ["A"], []),
                                                (waiting, 1014, ["A"], ["A"]),
                                                (waiting, 1015, [], ["A"])):
            with self.subTest(now=now, board=value["tasks"][0]["status"]):
                result = fastpath.plan(value, self.store.claims(), now=now)
                self.assertEqual(ids_of(result["held"]), held)
                self.assertEqual(ids_of(result["disagreements"]), disagreements)

    def test_a_lease_is_counted_in_whole_seconds_and_has_ended_at_its_end(self):
        # The prober's P3: the clock is read rounded down, and now == lease_until is over.
        clock = Clock(1000.9)
        with mock.patch.object(fastpath, "time", clock):
            token = self.store.claim(self.board, "A", "w", head=HEAD, base=BASE, ttl=10)
            self.assertEqual(self.store.claims()[0]["lease_until"], 1010)
            clock.now = 1009.99
            self.assertFalse(self.store.recover()[0]["lease_expired"])
            self.assertEqual(ids_of(fastpath.plan(board(task("B")), self.store.claims())["held"]),
                             ["A"])
            clock.now = 1010.0
            self.assertTrue(self.store.recover()[0]["lease_expired"])
            self.assertEqual(fastpath.plan(board(task("B")), self.store.claims())["held"], [])
            with self.assertRaisesRegex(Refused, "lease expired"):
                self.store.transition("A", token, HEAD, "renew", "r", now=None)

    def test_only_an_active_claim_reports_its_lease_run_out(self):
        for name, blocked in (("A", True), ("B", False)):
            token = self.claim(name)
            if blocked:
                self.store.transition(name, token, HEAD, "tests_failed", "a1", now=1001)
                self.store.transition(name, token, HEAD, "new_revision", "a2", now=1002,
                                      next_head=NEXT)
                self.store.transition(name, token, NEXT, "tests_failed", "a3", now=1003)
            else:
                self.store.transition(name, token, HEAD, "reconcile_required", "b1", now=1001)
                self.store.release(name, "checked", now=1002)
        self.assertEqual([(c["status"], c["lease_expired"]) for c in self.store.recover(now=9999)],
                         [("blocked", False), ("released", False)])

    def test_a_lease_is_renewed_by_every_event(self):
        token = self.claim(ttl=10)
        self.store.transition("A", token, HEAD, "renew", "r1", now=1009)
        self.store.transition("A", token, HEAD, "tests_started", "r2", now=1018)
        self.assertFalse(self.store.recover(now=1027)[0]["lease_expired"])
        self.assertTrue(self.store.recover(now=1028)[0]["lease_expired"])

    def test_release_then_a_new_claim_and_the_stale_worker_is_refused(self):
        old = self.claim(ttl=5)
        self.store.transition("A", old, HEAD, "tests_failed", "f1", now=1001)
        with self.assertRaisesRegex(Refused, "needs_reconcile"):
            self.store.release("A", "worker lost", now=1002)
        self.store.recover(now=1010, mark=True)
        self.assertEqual(self.store.release("A", "worker lost", now=1011), "released")
        new = self.claim(now=1012)
        self.assertNotEqual(new, old)
        claim = self.store.claims()[0]
        self.assertEqual((claim["generation"], claim["status"], claim["failed_rounds"]),
                         (2, "leased", 1))
        with self.assertRaisesRegex(Refused, "stale claim token"):
            self.store.transition("A", old, HEAD, "tests_passed", "late", now=1013)
        self.assertEqual(self.store.transition("A", new, HEAD, "tests_failed", "f2", now=1014),
                         "blocked")

    def test_a_released_claim_s_token_is_refused_with_an_old_key_too(self):
        # The prober's D2: a replay was answered with the old state after the release. The
        # release ended the claim, so its worker is told so, whatever key it sends.
        token = self.claim()
        self.store.transition("A", token, HEAD, "tests_started", "k1", now=1001)
        self.store.transition("A", token, HEAD, "reconcile_required", "k2", now=1002)
        self.assertEqual(self.store.transition("A", token, HEAD, "tests_started", "k1", now=1003),
                         "testing")
        self.store.release("A", "worktree checked", now=1004)
        before = (self.store.claims(), self.store.stats())
        for kind, key in (("tests_started", "k1"), ("reconcile_required", "k2"), ("renew", "k3")):
            with self.subTest(kind=kind), self.assertRaisesRegex(Refused, "stale claim token"):
                self.store.transition("A", token, HEAD, kind, key, now=1005)
        self.assertEqual((self.store.claims(), self.store.stats()), before)

    def test_parking_by_hand(self):
        token = self.claim()
        self.assertEqual(self.store.transition("A", token, HEAD, "reconcile_required", "p",
                                               now=1001), "needs_reconcile")
        self.assertEqual(self.store.release("A", "abandoned", now=1002), "released")
        with self.assertRaisesRegex(Refused, "needs_reconcile"):
            self.store.release("A", "again", now=1003)
        with self.assertRaisesRegex(ValueError, "no claim"):
            self.store.release("Z", "none", now=1003)
        for reason in ("", "x" * 121, 5):
            with self.subTest(reason=reason), self.assertRaisesRegex(ValueError, "reason"):
                self.store.release("A", reason, now=1004)

    def test_a_row_read_before_another_change_is_not_written(self):
        # Written after the code, when mutant M15 survived in CI. Every method reads the row
        # it changes in the transaction it writes in, so only a direct call reaches this.
        token = self.claim()
        old = self.store._rows("A")[0]
        self.store.transition("A", token, HEAD, "tests_started", "s1", now=1001)
        before = self.store.claims()
        with self.assertRaisesRegex(Refused, "changed meanwhile"):
            self.store._swap(old, 1002, status="released")
        self.assertEqual(self.store.claims(), before)

    def test_a_change_that_fails_half_way_is_not_kept(self):
        # Written after the code, with the list of defects (M40): the claim's row is
        # changed before the event is recorded, so a failure between them undoes both.
        token = self.claim()
        before = (self.store.claims(), self.store.stats())
        with mock.patch.object(self.store, "_event", side_effect=sqlite3.OperationalError("full")):
            with self.assertRaisesRegex(sqlite3.OperationalError, "full"):
                self.store.transition("A", token, HEAD, "tests_failed", "f1", now=1001)
        self.assertEqual((self.store.claims(), self.store.stats()), before)
        self.assertEqual(self.store.transition("A", token, HEAD, "tests_failed", "f1", now=1002),
                         "rework")

    def test_restart_keeps_everything(self):
        token = self.claim()
        self.store.transition("A", token, HEAD, "tests_failed", "f1", now=1001)
        self.store.close()
        with fastpath.Store(self.path) as again:
            self.assertEqual(again.claims()[0]["status"], "rework")
            self.assertEqual(again.transition("A", token, HEAD, "tests_failed", "f1", now=1002),
                             "rework")
            with self.assertRaisesRegex(Refused, "claimed in the store"):
                again.claim(self.board, "A", "second", head=HEAD, base=BASE, now=1003)
            result = fastpath.plan(self.board, again.claims())
            self.assertEqual([h["task"] for h in result["held"]], ["A"])
            self.assertEqual(again.transition("A", token, HEAD, "new_revision", "r1", now=1004,
                                              next_head=NEXT), "testing")
        with fastpath.Store(self.path) as third:
            claim = third.claims()[0]
            self.assertEqual((claim["head_sha"], claim["base_sha"], claim["failed_rounds"]),
                             (NEXT, BASE, 1))
        self.store = fastpath.Store(self.path)


class ReleaseFromBlocked(StoreTest):
    """Review R103-4: board.json, not the store, decides whether a blocked task runs
    again. A blocked claim is released, with a reason, only while board.json marks
    its task ready or in progress; its rounds then count afresh, and the events keep
    the old ones. Written before the release from blocked existed."""

    def blocked(self, name="A"):
        token = self.claim(name)
        self.store.transition(name, token, HEAD, "tests_failed", f"{name}1", now=1001)
        self.store.transition(name, token, HEAD, "new_revision", f"{name}2", now=1002,
                              next_head=NEXT)
        self.assertEqual(self.store.transition(name, token, NEXT, "tests_failed", f"{name}3",
                                               now=1003), "blocked")
        return token

    def test_released_while_the_board_marks_it_ready_or_in_progress(self):
        self.blocked("A")
        self.blocked("B")
        value = board(task("A"), task("B", status="in_progress"), task("C"), task("D"))
        self.assertEqual(self.store.release("A", "owner: one more try", board=value,
                                            now=1010), "released")
        self.assertEqual(self.store.release("B", "owner: carry on", board=value, now=1011),
                         "released")
        shown = {c["task"]: (c["status"], c["failed_rounds"]) for c in self.store.claims()}
        self.assertEqual(shown, {"A": ("released", 0), "B": ("released", 0)})
        self.assertEqual(self.store.stats()["failed_rounds"]["A"], {"tests": 2, "review": 0})
        reasons = self.store.db.execute(
            "SELECT task_id, metadata_json FROM events WHERE event='released' "
            "ORDER BY sequence").fetchall()
        self.assertEqual(reasons, [
            ("A", '{"reason": "owner: one more try", "from": "blocked"}'),
            ("B", '{"reason": "owner: carry on", "from": "blocked"}')])
        result = fastpath.plan(self.board, self.store.claims())
        self.assertEqual((ids_of(result["planned"]), result["disagreements"]), (["A", "B", "C"], []))

    def test_a_new_claim_after_it_has_two_rounds_again(self):
        old = self.blocked("A")
        self.store.release("A", "owner: one more try", board=self.board, now=1010)
        token = self.claim("A", now=1011)
        self.assertNotEqual(token, old)
        with self.assertRaisesRegex(Refused, "stale claim token"):
            self.store.transition("A", old, NEXT, "renew", "old", now=1012)
        self.assertEqual(self.store.claims()[0]["generation"], 2)
        self.assertEqual(self.store.transition("A", token, HEAD, "tests_failed", "g1", now=1012),
                         "rework")
        self.store.transition("A", token, HEAD, "new_revision", "g2", now=1013, next_head=LATER)
        self.assertEqual(self.store.transition("A", token, LATER, "tests_failed", "g3", now=1014),
                         "blocked")

    def test_refused_while_the_board_says_otherwise(self):
        self.blocked("A")
        for status in ("backlog", "spec_required", "blocked", "done", "independent_review",
                       "validation", "awaiting_approval"):
            value = board(task("A", status=status), task("B"))
            with self.subTest(status=status), self.assertRaisesRegex(Refused,
                                                                     "ready or in progress"):
                self.store.release("A", "owner: one more try", board=value, now=1010)
        with self.assertRaisesRegex(Refused, "ready or in progress"):
            self.store.release("A", "owner: one more try", board=board(task("B")), now=1010)
        with self.assertRaisesRegex(Refused, "needs_reconcile"):
            self.store.release("A", "owner: one more try", now=1010)
        self.assertEqual(self.status("A"), "blocked")
        self.assertEqual(self.store.stats()["events_by_kind"].get("released"), None)

    def test_a_reason_is_required(self):
        self.blocked("A")
        for reason in ("", "   ", "\t", "\n", "\u00a0", "x" * 121, "x" * 120 + " ", None):
            with self.subTest(reason=reason), self.assertRaises(ValueError):
                self.store.release("A", reason, board=self.board, now=1010)
        self.assertEqual(self.status("A"), "blocked")

    def test_a_reason_is_counted_in_characters_and_kept_as_given(self):
        # The prober's P7: 120 characters of two bytes each are 120, and nothing is trimmed.
        for number, reason in enumerate((" x ", "a\nb", "\u00e9" * 120)):
            token = self.claim("A", now=1000 + 10 * number)
            self.store.transition("A", token, HEAD, "reconcile_required", f"p{number}",
                                  now=1001 + 10 * number)
            self.store.release("A", reason, now=1002 + 10 * number)
            kept = self.store.db.execute("SELECT metadata_json FROM events WHERE event='released' "
                                         "ORDER BY sequence DESC LIMIT 1").fetchone()[0]
            self.assertEqual(json.loads(kept)["reason"], reason)

    def test_only_blocked_or_parked_claims_are_released(self):
        token = self.claim("A")
        with self.assertRaisesRegex(Refused, "needs_reconcile"):
            self.store.release("A", "owner: stop", board=self.board, now=1001)
        self.store.transition("A", token, HEAD, "reconcile_required", "p", now=1002)
        self.assertEqual(self.store.release("A", "reconciled", board=self.board, now=1003),
                         "released")
        with self.assertRaisesRegex(Refused, "needs_reconcile"):
            self.store.release("A", "again", board=self.board, now=1004)
        self.assertEqual(self.store.claims()[0]["failed_rounds"], 0)

    def test_a_parked_claim_keeps_its_failed_round(self):
        token = self.claim("A")
        self.store.transition("A", token, HEAD, "tests_failed", "f", now=1001)
        self.store.transition("A", token, HEAD, "reconcile_required", "p", now=1002)
        self.store.release("A", "reconciled", board=self.board, now=1003)
        self.assertEqual(self.store.claims()[0]["failed_rounds"], 1)


def ids_of(entries):
    return [entry["task"] for entry in entries]


class Schema(StoreTest):
    def test_version_and_append_only_events(self):
        self.claim()
        self.assertEqual(self.store.db.execute("PRAGMA user_version").fetchone()[0], 1)
        with self.assertRaisesRegex(sqlite3.Error, "append-only"):
            self.store.db.execute("DELETE FROM events")
        with self.assertRaisesRegex(sqlite3.Error, "append-only"):
            self.store.db.execute("UPDATE events SET event='forged'")

    def test_a_file_that_is_not_ours_is_left_alone(self):
        foreign = Path(self.tmp.name) / "foreign.sqlite"
        db = sqlite3.connect(foreign)
        db.execute("CREATE TABLE notes (x)")
        db.commit()
        db.close()
        with self.assertRaisesRegex(ValueError, "not a fast-path state file"):
            fastpath.Store(foreign)
        db = sqlite3.connect(foreign)
        self.assertEqual([r[0] for r in db.execute("SELECT name FROM sqlite_master")], ["notes"])
        db.close()

    def test_a_later_schema_is_refused(self):
        later = Path(self.tmp.name) / "later.sqlite"
        db = sqlite3.connect(later)
        db.execute("PRAGMA user_version=2")
        db.close()
        with self.assertRaisesRegex(ValueError, "schema version 2"):
            fastpath.Store(later)

    # Review R103-GPT-2, written before the fix: a version-1 file is ours only if its
    # schema is exactly ours, triggers included; any other is refused and left as it is.
    def refused_unchanged(self, path):
        before = hashlib.sha256(path.read_bytes()).hexdigest()
        with self.assertRaisesRegex(ValueError, "schema"):
            fastpath.Store(path)
        self.assertEqual(hashlib.sha256(path.read_bytes()).hexdigest(), before)

    def altered(self, statement):
        """Our store, closed, then changed by one statement."""
        path = Path(self.tmp.name) / "altered.sqlite"
        fastpath.Store(path).close()
        db = sqlite3.connect(path, isolation_level=None)
        db.execute(statement)
        db.close()
        return path

    def test_a_version_1_file_missing_a_trigger_is_refused(self):
        for trigger in ("events_no_delete", "events_no_update"):
            with self.subTest(trigger=trigger):
                self.refused_unchanged(self.altered(f"DROP TRIGGER {trigger}"))
                (Path(self.tmp.name) / "altered.sqlite").unlink()

    def test_a_version_1_file_with_more_or_other_objects_is_refused(self):
        for statement in ("CREATE TABLE extra (x)", "CREATE INDEX by_owner ON claims (owner)",
                          "PRAGMA application_id=7"):
            with self.subTest(statement=statement):
                self.refused_unchanged(self.altered(statement))
                (Path(self.tmp.name) / "altered.sqlite").unlink()

    def test_a_version_1_file_with_an_altered_constraint_is_refused(self):
        self.assertTrue(any("CHECK (ttl > 0)" in st for st in fastpath.SCHEMA))
        path = Path(self.tmp.name) / "loose.sqlite"
        db = sqlite3.connect(path, isolation_level=None)
        for statement in fastpath.SCHEMA:
            db.execute(statement.replace("CHECK (ttl > 0)", "CHECK (ttl >= 0)"))
        db.close()
        self.refused_unchanged(path)

    def test_a_version_1_file_without_tables_is_refused(self):
        path = Path(self.tmp.name) / "bare.sqlite"
        db = sqlite3.connect(path, isolation_level=None)
        db.execute("PRAGMA user_version=1")
        db.close()
        self.refused_unchanged(path)

    def test_a_file_that_is_not_sqlite(self):
        junk = Path(self.tmp.name) / "junk.sqlite"
        junk.write_bytes(b"this is not a database" * 100)
        with self.assertRaises(sqlite3.DatabaseError):
            fastpath.Store(junk)


class Clock:
    def __init__(self, now):
        self.now = now

    def time(self):
        return self.now


class TheClockIsReadUnderTheLock(StoreTest):
    """Review R103-GPT-3, written before the fix: without an injected time, the time
    an event is judged by is read after BEGIN IMMEDIATE, not before it."""

    def test_a_lease_that_ends_while_the_worker_waits_is_not_renewed(self):
        token = self.claim("A", now=1000, ttl=10)
        clock = Clock(1005.0)
        opened, go, outcome = threading.Event(), threading.Event(), {}

        def worker():
            with fastpath.Store(self.path) as store:
                opened.set()
                go.wait(30)
                try:
                    outcome["state"] = store.transition("A", token, HEAD, "renew", "late")
                except Refused as refused:
                    outcome["refused"] = str(refused)

        blocker = sqlite3.connect(self.path, isolation_level=None)
        self.addCleanup(blocker.close)
        with mock.patch.object(fastpath, "time", clock):
            thread = threading.Thread(target=worker)
            thread.start()
            self.assertTrue(opened.wait(30))
            blocker.execute("BEGIN IMMEDIATE")
            go.set()
            time.sleep(0.5)  # the worker is now waiting for the lock
            clock.now = 1020.0
            blocker.execute("COMMIT")
            thread.join(30)
        self.assertRegex(outcome.get("refused", ""), "lease expired", outcome)
        self.assertEqual(self.store.claims()[0]["lease_until"], 1010)


class Watched:
    """A store's connection, with an action just before its SELECT of a given number."""

    def __init__(self, db, number, action):
        self.db, self.left, self.action = db, number, action

    def execute(self, sql, *parameters):
        if sql.startswith("SELECT"):
            self.left -= 1
            if self.left == 0:
                self.action()
        return self.db.execute(sql, *parameters)

    @property
    def in_transaction(self):
        return self.db.in_transaction

    def close(self):
        self.db.close()


class Stats(StoreTest):
    def test_rounds_per_task(self):
        a = self.claim("A")
        b = self.claim("B")
        self.store.transition("A", a, HEAD, "tests_failed", "a1", now=1001)
        self.store.transition("B", b, HEAD, "tests_passed", "b1", now=1001)
        self.store.transition("B", b, HEAD, "review_changes_requested", "b2", now=1002)
        stats = self.store.stats()
        self.assertEqual(stats["claims_by_status"], {"rework": 2})
        self.assertEqual(stats["failed_rounds"], {"A": {"tests": 1, "review": 0},
                                                  "B": {"tests": 0, "review": 1}})

    # Review R103-6, written before the fix: nothing held the four SELECTs together. A first
    # claim that failed a round just before the last of them was a KeyError.
    def test_the_counts_are_of_one_moment(self):
        nothing = {"claims_by_status": {}, "events_by_kind": {}, "failed_rounds": {}}
        one_round = {"claims_by_status": {"rework": 1},
                     "events_by_kind": {"claimed": 1, "tests_failed": 1},
                     "failed_rounds": {"A": {"tests": 1, "review": 0}}}
        for number in (1, 2, 3, 4):
            path = Path(self.tmp.name) / f"{number}.sqlite"
            with self.subTest(before_select=number), \
                    fastpath.Store(path) as reader, fastpath.Store(path) as writer:
                writer.db.execute("PRAGMA busy_timeout=0")
                tried = []

                def write():
                    tried.append(number)
                    try:
                        token = writer.claim(self.board, "A", "implementer", head=HEAD, base=BASE,
                                             now=1000)
                        writer.transition("A", token, HEAD, "tests_failed", "a1", now=1001)
                    except sqlite3.OperationalError:
                        pass  # the reads have begun, and its commit would have to wait for them

                reader.db = Watched(reader.db, number, write)
                self.assertIn(reader.stats(), (nothing, one_round))
                self.assertEqual(tried, [number])

    def test_reading_the_counts_takes_no_write_lock(self):
        self.claim()
        other = sqlite3.connect(self.path, timeout=0, isolation_level=None)
        self.addCleanup(other.close)
        taken = []

        def take_the_write_lock():
            other.execute("BEGIN IMMEDIATE")  # an error, at once, if the reader had it
            other.execute("ROLLBACK")
            taken.append(True)

        self.store.db = Watched(self.store.db, 2, take_the_write_lock)
        self.store.stats()
        self.assertEqual(taken, [True])
        self.assertFalse(self.store.db.in_transaction)


if __name__ == "__main__":
    unittest.main()
