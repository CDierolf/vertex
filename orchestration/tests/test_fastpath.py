"""Deterministic fail-closed tests for the small existing-harness extension."""
from __future__ import annotations

import copy
from datetime import datetime, timezone
import json
import multiprocessing
from pathlib import Path
import tempfile
import unittest
import sys

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
from fastpath import (BOARD, Store, gate_issues, load_json, overlapping, plan,
                      summarize_pr_stalls, validate_board)

HEAD = "a" * 40
BASE = "b" * 40
NEXT = "c" * 40
POLICY = "d" * 40


def task(name: str, paths: list[str] | None = None, *, status: str = "ready",
         deps: list[str] | None = None, blocked: bool = False):
    return {"id": name, "title": name, "status": status,
            "depends_on": deps if deps is not None else [],
            "allowed_paths": paths if paths is not None else [f"compiler/{name}/"],
            "proposed_primary": "Claude", "proposed_reviewer": "ChatGPT",
            "blocker": "needs owner" if blocked else None}


def board(*tasks):
    return {"schema_version": 1, "tasks": list(tasks)}


def attempt_claim(path: str, b, name: str, q):
    with Store(path) as st:
        q.put(st.claim(b, name, "worker", head=HEAD, base=BASE, now=1000))


def gate():
    return {
        "head_sha": HEAD, "base_sha": BASE, "policy_digest": POLICY,
        "observed_head_sha": HEAD, "observed_base_sha": BASE,
        "observed_policy_digest": POLICY, "policy_origin": "trusted_protected_base",
        "state": "open", "draft": False, "author": "claude",
        "review": {"head_sha": HEAD, "verdict": "APPROVED", "posted": True,
                   "reviewer": "chatgpt", "reviewer_wrote_change": False},
        "checks": [
            {"name": "Rust", "status": "completed", "conclusion": "success", "head_sha": HEAD},
            {"name": "Task board", "status": "completed", "conclusion": "success", "head_sha": HEAD},
        ],
        "required_checks": ["Rust", "Task board"],
        "unresolved_blockers": 0, "all_findings_disposed": True,
        "decisions": {"guardian_required": True, "guardian_passed": True,
                      "owner_reserved": False, "owner_approved": False},
        "integration": {"base_is_current": True, "mergeable_without_conflict": True,
                        "ci_on_combination": True, "branch_protection_verified": True,
                        "admin_bypass": False},
        "code_evidence": {"is_code": True, "handoff": True,
                          "expected_results_precede_code": True,
                          "mutation_passed_or_survivors_argued": True,
                          "oracle_passed": True},
    }


class TaskGraphTests(unittest.TestCase):
    def test_disjoint_parallel_order_and_cap(self):
        b = board(task("T3"), task("T1"), task("T4"), task("T2"))
        answer = plan(b)
        self.assertEqual([t["task"] for t in answer["parallel_dispatch_briefs"]],
                         ["T1", "T2", "T3"])
        self.assertEqual(answer["queued"], [{"task": "T4", "reason": "parallel lane limit"}])
        self.assertEqual(plan(copy.deepcopy(b)), answer)

    def test_explicit_priority_then_id_stability(self):
        a, b, c = task("A"), task("B"), task("C")
        a["priority"] = 20
        b["priority"] = 10
        c["priority"] = 10
        self.assertEqual([x["task"] for x in plan(board(a, c, b))["parallel_dispatch_briefs"]],
                         ["B", "C", "A"])

    def test_blocked_and_spec_backlog_never_dispatch(self):
        b = board(task("ready"), task("backlog", status="backlog"),
                  task("spec", status="spec_required"), task("blocked", blocked=True))
        answer = plan(b)
        self.assertEqual([t["task"] for t in answer["parallel_dispatch_briefs"]], ["ready"])
        self.assertEqual({t["task"] for t in answer["needs_coordinator_authorization"]},
                         {"backlog", "spec"})

    def test_path_component_overlap(self):
        self.assertTrue(overlapping(["compiler/ir/"], ["compiler/ir/mod.rs"]))
        self.assertTrue(overlapping(["docs/rfcs/"], ["docs/rfcs/a.md"]))
        self.assertFalse(overlapping(["compiler/ir/"], ["compiler/irc/"]))
        self.assertFalse(overlapping(["docs/rfcs2/"], ["docs/rfcs/"]))

    def test_actual_board_conflicting_paths(self):
        tw = task("VTX-012", ["docs/rfcs/", "docs/specification/"], status="backlog")
        th = task("VTX-031", ["docs/architecture/targets.md", "docs/rfcs/"], status="backlog")
        result = plan(board(th, tw))
        self.assertEqual(result["parallel_dispatch_briefs"], [])
        self.assertEqual(len(result["needs_coordinator_authorization"]), 2)
        tw["status"] = th["status"] = "ready"
        result = plan(board(th, tw))
        self.assertEqual([t["task"] for t in result["parallel_dispatch_briefs"]], ["VTX-012"])
        self.assertEqual(result["queued"][0]["reason"], "allowed_path overlap")

    def test_existing_main_board_if_present(self):
        if not BOARD.exists():
            self.skipTest("real repository board absent in standalone reference")
        b = load_json(BOARD)
        self.assertEqual(len(validate_board(b)), len(b["tasks"]))
        before = BOARD.read_bytes()
        result = plan(b)
        by = {t["id"]: t for t in b["tasks"]}
        selected = result["parallel_dispatch_briefs"]
        self.assertLessEqual(len(selected), 3)
        for i, entry in enumerate(selected):
            task_ = by[entry["task"]]
            self.assertEqual(task_["status"], "ready")
            self.assertTrue(all(by[d]["status"] == "done" for d in task_["depends_on"]))
            for earlier in selected[:i]:
                self.assertFalse(overlapping(earlier["allowed_paths"], entry["allowed_paths"]))
        self.assertEqual(BOARD.read_bytes(), before)

    def test_invalid_dependency_cycle_duplicate_and_self_review(self):
        with self.assertRaisesRegex(ValueError, "unknown task dependency"):
            validate_board(board(task("A", deps=["Z"])))
        with self.assertRaisesRegex(ValueError, "cycle"):
            validate_board(board(task("A", deps=["B"], status="backlog"),
                                 task("B", deps=["A"], status="backlog")))
        with self.assertRaisesRegex(ValueError, "duplicate task"):
            validate_board(board(task("A"), task("A")))
        t = task("A")
        t["proposed_reviewer"] = t["proposed_primary"]
        with self.assertRaisesRegex(ValueError, "coincide"):
            validate_board(board(t))

    def test_unmet_dependency_and_invalid_task_state(self):
        with self.assertRaisesRegex(ValueError, "unmet dependency"):
            validate_board(board(task("A", status="backlog"), task("B", deps=["A"])))
        with self.assertRaisesRegex(ValueError, "invalid task status"):
            validate_board(board(task("A", status="approved")))
        with self.assertRaisesRegex(ValueError, "invalid priority"):
            t = task("A")
            t["priority"] = "first"
            validate_board(board(t))

    def test_path_escape_and_invalid_slot(self):
        for path in ["/root/.ssh/", "../a", "a/../b", "a//b", "a/./b", "a\\b", "a/\x00b"]:
            with self.subTest(path=path), self.assertRaises(ValueError):
                validate_board(board(task("A", paths=[path])))
        for n in [0, 4, -1, True, "3"]:
            with self.subTest(slots=n), self.assertRaises(ValueError):
                plan(board(task("A")), slots=n)

    def test_duplicate_json_keys_rejected(self):
        with tempfile.TemporaryDirectory() as tmp:
            p = Path(tmp) / "b.json"
            p.write_text('{"tasks":[],"tasks":[]}', encoding="utf-8")
            with self.assertRaisesRegex(ValueError, "duplicate JSON"):
                load_json(p)


class JournalTests(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.addCleanup(self.tmp.cleanup)
        self.path = str(Path(self.tmp.name) / "harness.db")
        self.board = board(task("A"), task("B"))

    def test_claim_rejects_backlog_and_unmet(self):
        with Store(self.path) as st:
            self.assertIsNone(st.claim(board(task("A", status="backlog")), "A", "w",
                                       head=HEAD, base=BASE, now=1000))
            self.assertIsNone(st.claim(board(task("A", blocked=True)), "A", "w",
                                       head=HEAD, base=BASE, now=1000))
            self.assertEqual(st.recover(now=1000), [])

    def test_cross_process_claim_race(self):
        ctx = multiprocessing.get_context("spawn")
        with Store(self.path):
            pass
        for _ in range(12):
            # Each iteration uses separate task/store so the test exercises
            # actual cross-process locking, not the old claimed state.
            with tempfile.TemporaryDirectory() as tmp:
                p = str(Path(tmp) / "claims.db")
                with Store(p):
                    pass  # Race should exercise claim(), not first-time schema creation.
                q = ctx.Queue()
                tasks = board(task("A"))
                jobs = [ctx.Process(target=attempt_claim, args=(p, tasks, "A", q)) for _ in range(2)]
                for proc in jobs:
                    proc.start()
                for proc in jobs:
                    proc.join(timeout=12)
                    self.assertEqual(proc.exitcode, 0)
                answers = [q.get(timeout=5) for _ in jobs]
                self.assertEqual(sum(v is not None for v in answers), 1)

    def test_parallel_claims_lock_overlapping_paths_and_cap(self):
        b = board(*(task(str(i)) for i in range(4)))
        with Store(self.path) as st:
            for i in range(3):
                self.assertIsNotNone(st.claim(b, str(i), f"worker-{i}", head=HEAD, base=BASE, now=1000))
            self.assertIsNone(st.claim(b, "3", "fourth", head=HEAD, base=BASE, now=1000))
        with tempfile.TemporaryDirectory() as tmp:
            with Store(Path(tmp)/"lock.db") as st:
                b = board(task("A", ["docs/rfcs/"]), task("B", ["docs/rfcs/a.md"]))
                self.assertIsNotNone(st.claim(b, "A", "w", head=HEAD, base=BASE, now=1000))
                self.assertIsNone(st.claim(b, "B", "w", head=HEAD, base=BASE, now=1000))

    def test_changed_head_retries_and_idempotency(self):
        with Store(self.path) as st:
            token = st.claim(self.board, "A", "implementer", head=HEAD, base=BASE, now=1000)
            self.assertEqual(st.transition("A", token, HEAD, "tests_failed", "f1", now=1001), "rework")
            self.assertEqual(st.transition("A", token, HEAD, "tests_failed", "f1", now=1002), "rework")
            with self.assertRaisesRegex(ValueError, "stale claim token"):
                st.transition("A", "forged", HEAD, "tests_failed", "f1", now=1002)
            with self.assertRaisesRegex(ValueError, "idempotency"):
                st.transition("A", token, HEAD, "review_changes_requested", "f1", now=1003)
            self.assertEqual(st.transition("A", token, HEAD, "new_revision", "rev1", now=1004,
                                           next_head=NEXT), "testing")
            with self.assertRaisesRegex(ValueError, "stale"):
                st.transition("A", token, HEAD, "tests_passed", "old", now=1004)
            self.assertEqual(st.transition("A", token, NEXT, "tests_passed", "pass1", now=1005), "review")
            self.assertEqual(st.transition("A", token, NEXT, "review_changes_requested", "reject1", now=1006), "blocked")
            self.assertEqual(st.recover(now=1007)[0]["failures"], 2)

    def test_review_report_not_approval_or_merge(self):
        with Store(self.path) as st:
            token = st.claim(self.board, "A", "worker", head=HEAD, base=BASE, now=1000)
            st.transition("A", token, HEAD, "tests_passed", "pass", now=1001)
            self.assertEqual(st.transition("A", token, HEAD, "review_approved_reported", "review1",
                                           now=1002), "verification")
            self.assertEqual(st.recover(now=1003)[0]["status"], "verification")
            self.assertNotIn("merged", json.dumps(st.stats()))

    def test_recovery_parks_expired_claim_without_stealing(self):
        with Store(self.path) as st:
            conflicts = board(task("A", ["docs/rfcs/"]), task("B", ["docs/rfcs/b.md"]))
            token = st.claim(conflicts, "A", "w", head=HEAD, base=BASE, now=1000, ttl=5)
            self.assertTrue(st.recover(now=1006)[0]["requires_external_reconciliation"])
            with self.assertRaisesRegex(ValueError, "expired"):
                st.transition("A", token, HEAD, "tests_failed", "lost", now=1006)
            self.assertEqual(st.recover(now=1006, mark=True)[0]["status"], "needs_reconcile")
            self.assertEqual(st.recover(now=1006, mark=True)[0]["status"], "needs_reconcile")
            self.assertIsNone(st.claim(self.board, "A", "new", head=HEAD, base=BASE, now=1006))
            self.assertIsNone(st.claim(conflicts, "B", "new", head=HEAD, base=BASE, now=1006))
            # The expired A claim locks its original paths until reconciled,
            # but unrelated B can still be assigned through a disjoint plan.
            disjoint = board(task("A", ["docs/rfcs/"]), task("C", ["compiler/C/"]))
            self.assertIsNotNone(st.claim(disjoint, "C", "new", head=HEAD, base=BASE, now=1006))

    def test_restart_persistence_and_event_log(self):
        with Store(self.path) as st:
            token = st.claim(self.board, "A", "w", head=HEAD, base=BASE, now=1000)
            st.transition("A", token, HEAD, "tests_failed", "f1", now=1001)
        with Store(self.path) as st:
            self.assertEqual(st.recover(now=1002)[0]["status"], "rework")
            self.assertEqual(st.stats()["event_counts"], {"claimed": 1, "tests_failed": 1})
            self.assertEqual(st.transition("A", token, HEAD, "new_revision", "rev1",
                                           next_head=NEXT, now=1003), "testing")
        with Store(self.path) as st:
            self.assertEqual(st.recover(now=1004)[0]["head_sha"], NEXT)
            self.assertEqual(st.stats()["event_counts"]["new_revision"], 1)

    def test_schema_version_and_append_only_triggers(self):
        with Store(self.path) as st:
            t = st.claim(self.board, "A", "w", head=HEAD, base=BASE, now=1000)
            self.assertTrue(t)
            self.assertEqual(st.db.execute("PRAGMA user_version").fetchone()[0], 1)
            with self.assertRaisesRegex(Exception, "append-only"):
                st.db.execute("DELETE FROM events WHERE task_id='A'")
            with self.assertRaisesRegex(Exception, "append-only"):
                st.db.execute("UPDATE events SET event='forged' WHERE task_id='A'")
            self.assertEqual(st.stats()["event_counts"]["claimed"], 1)
        with Store(self.path):
            pass

    def test_start_latency_and_review_cycle_metrics(self):
        with Store(self.path) as st:
            token = st.claim(self.board, "A", "w", head=HEAD, base=BASE, now=1000)
            st.transition("A", token, HEAD, "tests_started", "start1", now=1011)
            st.transition("A", token, HEAD, "tests_passed", "pass1", now=1012)
            st.transition("A", token, HEAD, "review_changes_requested", "review1", now=1013)
            data = st.stats()
            self.assertEqual(data["claim_to_test_start_seconds"], [11])
            self.assertEqual(data["review_rework_cycles_observed"], 1)
            self.assertIsNone(data["throughput_tasks_per_hour"])
            self.assertIsNone(data["stalled_prs"])

    def test_redacted_usage_and_gate_snapshot_separation(self):
        with Store(self.path) as st:
            token = st.claim(self.board, "A", "w", head=HEAD, base=BASE, now=1000)
            st.transition("A", token, HEAD, "usage_observed", "usage1", now=1002,
                          metadata={"tokens_in": 180, "tokens_out": 65, "source": "codex-report"})
            self.assertEqual(st.stats()["observed_tokens_in"], 180)
            with self.assertRaisesRegex(ValueError, "redacted"):
                st.transition("A", token, HEAD, "usage_observed", "bad", now=1003,
                              metadata={"prompt": "private context"})


class StallMetricsTests(unittest.TestCase):
    def test_stalled_prs_and_recent_review_blocked(self):
        now = datetime(2026, 12, 12, 1, 0, tzinfo=timezone.utc)
        snapshot = {"items": [
            {"number": 75, "state": "open", "updated_at": "2026-12-11T22:53:00Z"},
            {"number": 90, "state": "open", "updated_at": "2026-12-10T00:30:00Z"},
            {"number": 97, "state": "closed", "updated_at": "2026-12-09T20:00:00Z"},
        ]}
        result = summarize_pr_stalls(snapshot, now=now)
        self.assertEqual(result["open_prs_in_snapshot"], 2)
        self.assertEqual(result["stalled_pr_numbers"], [90])
        with self.assertRaisesRegex(ValueError, "future"):
            summarize_pr_stalls({"items": [{"number": 9, "state": "open",
                                           "updated_at": "2027-01-01T00:00:00Z"}]}, now=now)


class MergeGateTests(unittest.TestCase):
    def test_candidate_is_never_authorization(self):
        self.assertEqual(gate_issues(gate()), [])

    def test_wrong_revision_policy_branch_and_bypass(self):
        for target, field, value in [
            (None, "observed_head_sha", NEXT), (None, "observed_base_sha", NEXT),
            (None, "observed_policy_digest", NEXT), (None, "policy_origin", "pr_branch"),
            (None, "draft", True), (None, "state", "merged"),
            ("integration", "admin_bypass", True), ("integration", "branch_protection_verified", False),
            ("integration", "ci_on_combination", False), ("integration", "base_is_current", False),
            ("decisions", "owner_reserved", True), (None, "unresolved_blockers", 1),
            (None, "all_findings_disposed", False),
        ]:
            v = gate()
            if target is None:
                v[field] = value
            else:
                v[target][field] = value
            with self.subTest(target=target, field=field):
                self.assertTrue(gate_issues(v))

    def test_stale_or_missing_check_and_review(self):
        for change in ("stale", "failed", "missing", "duplicate", "invalid"):
            v = gate()
            if change == "stale":
                v["checks"][0]["head_sha"] = BASE
            elif change == "failed":
                v["checks"][0]["conclusion"] = "failure"
            elif change == "missing":
                v["checks"].pop()
            elif change == "duplicate":
                v["checks"].append(copy.deepcopy(v["checks"][0]))
            else:
                v["required_checks"] = [[]]
            with self.subTest(change=change):
                self.assertTrue(gate_issues(v))
        for field, value in [("head_sha", BASE), ("reviewer", "claude"),
                             ("reviewer_wrote_change", True), ("posted", False),
                             ("verdict", "CHANGES_REQUESTED")]:
            v = gate()
            v["review"][field] = value
            self.assertTrue(gate_issues(v), field)

    def test_mutation_oracle_handoff_required(self):
        for field, value in [("handoff", False), ("expected_results_precede_code", False),
                             ("mutation_passed_or_survivors_argued", False), ("oracle_passed", False)]:
            v = gate()
            v["code_evidence"][field] = value
            self.assertTrue(gate_issues(v), field)
        v = gate()
        v["code_evidence"]["oracle_passed"] = False
        v["code_evidence"]["oracle_not_applicable_reason"] = "No external numeric oracle for documentation"
        self.assertFalse(gate_issues(v))

    def test_malformed_evidence_fails_closed(self):
        for data in [None, {}, {"head_sha": "a1"}, [], "fake"]:
            with self.subTest(data=data):
                self.assertTrue(gate_issues(data))
        for deleted in ("guardian_required", "owner_reserved"):
            v = gate()
            del v["decisions"][deleted]
            self.assertTrue(gate_issues(v), deleted)
        v = gate()
        v["decisions"].update(guardian_required=False, guardian_passed=False)
        self.assertFalse(gate_issues(v))


if __name__ == "__main__":
    unittest.main()
