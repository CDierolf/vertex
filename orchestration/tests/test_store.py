"""The store: claims, test and review rounds, and recovery, in a SQLite file
outside the repository. Two failed rounds end in blocked; an expired claim is
parked, never taken over; a stale worker cannot write over a newer claim.
The expected states were written by hand from the transition table in
FASTPATH.md before Store was rewritten."""
from __future__ import annotations

import multiprocessing
import sqlite3
import tempfile
import unittest
from pathlib import Path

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

    def test_three_lanes_then_none_then_one_when_the_board_says_done(self):
        for name in "ABC":
            self.assertRegex(self.claim(name), r"\A[0-9a-f]{32}\Z")
        with self.assertRaisesRegex(Refused, "no free lane"):
            self.claim("D")
        finished = board(task("A", status="done"), task("B"), task("C"), task("D"))
        self.assertTrue(self.claim("D", value=finished))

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

    def test_keys(self):
        token = self.claim()
        for key in ("", "x" * 161, "a b", "a\tb", "claim:A:1", "release:A:1", "recovery:A:1:1", 7):
            with self.subTest(key=key), self.assertRaises(ValueError):
                self.store.transition("A", token, HEAD, "renew", key, now=1001)
        self.assertEqual(self.store.transition("A", token, HEAD, "renew", "x" * 160, now=1001),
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
        for reason in ("", "   ", "x" * 121, None):
            with self.subTest(reason=reason), self.assertRaises(ValueError):
                self.store.release("A", reason, board=self.board, now=1010)
        self.assertEqual(self.status("A"), "blocked")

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

    def test_a_file_that_is_not_sqlite(self):
        junk = Path(self.tmp.name) / "junk.sqlite"
        junk.write_bytes(b"this is not a database" * 100)
        with self.assertRaises(sqlite3.DatabaseError):
            fastpath.Store(junk)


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


if __name__ == "__main__":
    unittest.main()
