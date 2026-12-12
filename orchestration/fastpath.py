#!/usr/bin/env python3
"""Small, fail-closed scheduling/feedback companion to Vertex's existing harness.

No model launch, code execution, GitHub writes or merges. Existing agents,
reviewers, rulesets and orchestration/vertex-merge remain authoritative.
The gate evaluates *provided* evidence for coordinator triage; it never
confers permission to merge and must not be used as a security boundary.
"""
from __future__ import annotations

import argparse
from datetime import datetime, timezone
import json
import os
from pathlib import Path
import re
import sqlite3
import sys
import time
import uuid
from typing import Any

ROOT = Path(__file__).resolve().parent.parent
BOARD = ROOT / "orchestration/tasks/board.json"
STATUSES = frozenset({
    "backlog", "spec_required", "ready", "in_progress",
    "independent_review", "validation", "awaiting_approval", "done", "blocked",
})
ACTIVE = frozenset({"leased", "testing", "rework", "review", "verification", "needs_reconcile"})
MAX_LANES = 3  # Existing orchestration/PLAYBOOK.md; not a new policy.
MAX_FAILURES = 2  # Existing CODE_REVIEW.md rebuttal budget.
FULL_SHA = re.compile(r"[0-9a-f]{40}\Z")
EVENTS = frozenset({
    "tests_started", "tests_failed", "tests_passed", "review_changes_requested",
    "review_approved_reported", "new_revision", "reconcile_required",
    "usage_observed",
})


def json_unique(pairs: list[tuple[str, Any]]) -> dict[str, Any]:
    """Reject ambiguous duplicate JSON keys rather than accepting the last one."""
    obj = {}
    for k, v in pairs:
        if k in obj:
            raise ValueError(f"duplicate JSON key: {k}")
        obj[k] = v
    return obj


def load_json(path: Path) -> dict[str, Any]:
    data = json.loads(path.read_text(encoding="utf-8"), object_pairs_hook=json_unique)
    if not isinstance(data, dict):
        raise ValueError("expected a JSON object")
    return data


def sha(value: str) -> str:
    if not isinstance(value, str) or FULL_SHA.fullmatch(value) is None:
        raise ValueError("full lowercase 40-character Git commit SHA required")
    return value


def segments(path: str) -> tuple[str, ...]:
    """Lexical locks only; worktrees still require OS isolation for writes."""
    if not isinstance(path, str) or not path or path.startswith("/") or "\\" in path:
        raise ValueError(f"invalid allowed_path: {path!r}")
    parts = tuple(path.rstrip("/").split("/"))
    if any(p in ("", ".", "..") or any(ord(c) < 32 or ord(c) == 127 for c in p)
           for p in parts):
        raise ValueError(f"invalid allowed_path: {path!r}")
    return parts


def overlapping(a: list[str], b: list[str]) -> bool:
    for left in a:
        x = segments(left)
        for right in b:
            y = segments(right)
            if x[:len(y)] == y or y[:len(x)] == x:
                return True
    return False


def validate_board(board: dict[str, Any]) -> dict[str, dict[str, Any]]:
    """At least as strict as current check_board.py, without changing board."""
    if board.get("schema_version") != 1:
        raise ValueError("unsupported task board schema version")
    tasks = board.get("tasks")
    if not isinstance(tasks, list):
        raise ValueError("board.tasks must be a list")
    by_id = {}
    for t in tasks:
        if not isinstance(t, dict) or not isinstance(t.get("id"), str) or not t["id"]:
            raise ValueError("each task requires an id")
        ident = t["id"]
        if ident in by_id:
            raise ValueError(f"duplicate task id: {ident}")
        if t.get("status") not in STATUSES:
            raise ValueError(f"invalid task status: {ident}")
        if not isinstance(t.get("depends_on"), list) or not all(
            isinstance(x, str) for x in t["depends_on"]
        ):
            raise ValueError(f"invalid task dependencies: {ident}")
        if not isinstance(t.get("allowed_paths"), list) or not t["allowed_paths"]:
            raise ValueError(f"missing allowed_paths: {ident}")
        for path in t["allowed_paths"]:
            segments(path)
        if t.get("proposed_primary") == t.get("proposed_reviewer"):
            raise ValueError(f"author and reviewer coincide: {ident}")
        priority = t.get("priority", 1000)
        if type(priority) is not int or priority < 0 or priority > 100000:
            raise ValueError(f"invalid priority: {ident}")
        by_id[ident] = t
    visited, active = set(), set()

    def visit(ident: str) -> None:
        if ident in active:
            raise ValueError(f"task dependency cycle at {ident}")
        if ident not in by_id:
            raise ValueError(f"unknown task dependency {ident}")
        if ident in visited:
            return
        active.add(ident)
        for dep in by_id[ident]["depends_on"]:
            visit(dep)
        active.remove(ident)
        visited.add(ident)

    for ident in sorted(by_id):
        visit(ident)
    for ident, t in by_id.items():
        if t["status"] in {"ready", "in_progress", "independent_review", "validation",
                           "awaiting_approval", "done"}:
            if any(by_id[d]["status"] != "done" for d in t["depends_on"]):
                raise ValueError(f"unmet dependency for {ident}")
    return by_id


def plan(board: dict[str, Any], locked: list[list[str]] | None = None,
         slots: int = MAX_LANES) -> dict[str, Any]:
    """Plan *candidates*, not authority to start backlog/spec_required tasks."""
    if type(slots) is not int or not 1 <= slots <= MAX_LANES:
        raise ValueError("slots must be 1..3")
    by_id = validate_board(board)
    locks = list(locked or [])
    # Conservatively reserve capacity for running lanes even if there is no
    # path collision. Callers supply all active claims, including reconciles.
    available = max(0, slots - len(locks))
    for paths in locks:
        if not isinstance(paths, list) or not paths:
            raise ValueError("invalid active lock")
        for path in paths:
            segments(path)
    selected, waiting, rejected = [], [], []
    for t in sorted(by_id.values(), key=lambda item: (item.get("priority", 1000), item["id"])):
        if t["status"] not in {"ready", "backlog", "spec_required"} or t.get("blocker"):
            continue
        if any(by_id[dep]["status"] != "done" for dep in t["depends_on"]):
            continue
        info = {"task": t["id"], "status": t["status"],
                "allowed_paths": t["allowed_paths"], "primary": t.get("proposed_primary"),
                "reviewer": t.get("proposed_reviewer")}
        if t["status"] != "ready":
            waiting.append({**info, "reason": "coordinator must authorize task as ready"})
        elif len(selected) >= available:
            rejected.append({"task": t["id"], "reason": "parallel lane limit"})
        elif any(overlapping(t["allowed_paths"], paths) for paths in locks):
            rejected.append({"task": t["id"], "reason": "allowed_path overlap"})
        else:
            selected.append(info)
            locks.append(t["allowed_paths"])
    return {"parallel_dispatch_briefs": selected, "needs_coordinator_authorization": waiting,
            "queued": rejected, "max_parallel": slots, "mode": "plan_only"}


class Store:
    """Transactional reservations and events; no subprocess or network access."""

    def __init__(self, filename: str | Path):
        name = str(filename)
        self.db = sqlite3.connect(name, timeout=10.0, isolation_level=None)
        self.db.execute("PRAGMA busy_timeout=10000")
        self.db.execute("PRAGMA foreign_keys=ON")
        # Two new worker processes can both initialize the first SQLite file.
        # The WAL-mode PRAGMA can return SQLITE_BUSY before the busy timeout;
        # retry only transient locks, not schema/disk/permission errors.
        for attempt in range(10):
            try:
                self.db.execute("PRAGMA journal_mode=WAL")
                break
            except sqlite3.OperationalError as exc:
                if "locked" not in str(exc).lower() or attempt == 9:
                    self.db.close()
                    raise
                time.sleep(0.03 * (attempt + 1))
        self.db.executescript("""
        CREATE TABLE IF NOT EXISTS claims (
            task_id TEXT PRIMARY KEY,
            token TEXT UNIQUE NOT NULL,
            owner TEXT NOT NULL,
            generation INTEGER NOT NULL CHECK (generation > 0),
            version INTEGER NOT NULL CHECK (version > 0),
            head_sha TEXT NOT NULL,
            base_sha TEXT NOT NULL,
            status TEXT NOT NULL,
            failures INTEGER NOT NULL CHECK (failures >= 0),
            lease_until INTEGER NOT NULL,
            paths_json TEXT NOT NULL,
            updated_at INTEGER NOT NULL
        );
        CREATE TABLE IF NOT EXISTS events (
            sequence INTEGER PRIMARY KEY AUTOINCREMENT,
            idempotency_key TEXT UNIQUE NOT NULL,
            task_id TEXT NOT NULL REFERENCES claims(task_id),
            generation INTEGER NOT NULL,
            event TEXT NOT NULL,
            old_head TEXT NOT NULL,
            new_head TEXT NOT NULL,
            result_status TEXT NOT NULL,
            happened_at INTEGER NOT NULL,
            metadata_json TEXT NOT NULL
        );
        CREATE TRIGGER IF NOT EXISTS events_no_update BEFORE UPDATE ON events
            BEGIN SELECT RAISE(ABORT,'events are append-only'); END;
        CREATE TRIGGER IF NOT EXISTS events_no_delete BEFORE DELETE ON events
            BEGIN SELECT RAISE(ABORT,'events are append-only'); END;
        """)
        schema = self.db.execute("PRAGMA user_version").fetchone()[0]
        if schema not in (0, 1):
            self.db.close()
            raise ValueError("unsupported workflow state schema version")
        if schema == 0:
            self.db.execute("PRAGMA user_version=1")

    def close(self) -> None:
        self.db.close()

    def __enter__(self) -> Store:
        return self

    def __exit__(self, *_: Any) -> None:
        self.close()

    def _begin(self) -> None:
        self.db.execute("BEGIN IMMEDIATE")

    def active_locks(self) -> list[list[str]]:
        rows = self.db.execute(
            "SELECT paths_json FROM claims WHERE status IN "
            "('leased','testing','rework','review','verification','needs_reconcile') "
            "ORDER BY task_id"
        ).fetchall()
        return [json.loads(row[0]) for row in rows]

    def claim(self, board: dict[str, Any], task_id: str, owner: str, *,
              head: str, base: str, now: int | None = None, ttl: int = 600) -> str | None:
        """Claim only a board-authorized ready task. No expired-lease stealing."""
        by_id = validate_board(board)
        if task_id not in by_id:
            raise ValueError("unknown task")
        task = by_id[task_id]
        if task["status"] != "ready" or task.get("blocker") or not all(
            by_id[d]["status"] == "done" for d in task["depends_on"]
        ):
            return None
        if not isinstance(owner, str) or not owner.strip() or len(owner) > 120:
            raise ValueError("owner identity required")
        sha(head)
        sha(base)
        if type(ttl) is not int or not 1 <= ttl <= 86400:
            raise ValueError("invalid lease duration")
        now = int(time.time()) if now is None else now
        token = uuid.uuid4().hex
        self._begin()
        try:
            if self.db.execute("SELECT 1 FROM claims WHERE task_id=?", (task_id,)).fetchone():
                self.db.execute("ROLLBACK")
                return None
            locks = self.active_locks()
            if len(locks) >= MAX_LANES or any(overlapping(task["allowed_paths"], x) for x in locks):
                self.db.execute("ROLLBACK")
                return None
            self.db.execute("INSERT INTO claims VALUES (?,?,?,?,?,?,?,?,?,?,?,?)",
                            (task_id, token, owner, 1, 1, head, base, "leased", 0,
                             now + ttl, json.dumps(task["allowed_paths"]), now))
            self.db.execute("INSERT INTO events(idempotency_key,task_id,generation,event,old_head,new_head,result_status,happened_at,metadata_json) VALUES (?,?,?,?,?,?,?,?,?)",
                            (f"claim:{task_id}:1", task_id, 1, "claimed", head, head,
                             "leased", now, "{}"))
            self.db.execute("COMMIT")
            return token
        except Exception:
            self.db.execute("ROLLBACK")
            raise

    def transition(self, task_id: str, token: str, head: str, event: str,
                   key: str, *, now: int | None = None, next_head: str | None = None,
                   metadata: dict[str, Any] | None = None) -> str:
        """Record feedback and requeue; never treat reported review as approval."""
        sha(head)
        if next_head is not None:
            sha(next_head)
        if event not in EVENTS:
            raise ValueError("unknown event")
        if not isinstance(key, str) or not 1 <= len(key) <= 160 or any(ord(c) < 33 for c in key):
            raise ValueError("invalid idempotency key")
        if not isinstance(token, str) or not token:
            raise ValueError("claim token required")
        now = int(time.time()) if now is None else now
        metadata = metadata or {}
        if not isinstance(metadata, dict) or set(metadata) - {"source", "result", "tokens_in", "tokens_out"}:
            raise ValueError("only redacted, structured event metadata is permitted")
        if any(not isinstance(v, (str, int)) or len(str(v)) > 120 for v in metadata.values()):
            raise ValueError("invalid event metadata")
        for k in ("tokens_in", "tokens_out"):
            if k in metadata and (type(metadata[k]) is not int or metadata[k] < 0):
                raise ValueError("token usage must be a measured nonnegative count")
        if event != "usage_observed" and any(k in metadata for k in ("tokens_in", "tokens_out")):
            raise ValueError("token metrics require usage_observed")
        next_rev = next_head if event == "new_revision" else head
        if event == "new_revision" and (next_head is None or next_head == head):
            raise ValueError("new_revision requires a new full SHA")
        if event != "new_revision" and next_head is not None:
            raise ValueError("only new_revision accepts next_head")
        payload = json.dumps(metadata, sort_keys=True, separators=(",", ":"))
        self._begin()
        try:
            row = self.db.execute(
                "SELECT token,generation,version,head_sha,status,failures,lease_until FROM claims WHERE task_id=?",
                (task_id,)
            ).fetchone()
            if not row or row[0] != token:
                raise ValueError("stale claim token")
            old = self.db.execute(
                "SELECT task_id,generation,event,old_head,new_head,result_status,metadata_json FROM events WHERE idempotency_key=?",
                (key,)
            ).fetchone()
            if old is not None:
                if (old[0] != task_id or old[1] != row[1] or old[2] != event
                        or old[3] != head or old[4] != next_rev or old[6] != payload):
                    raise ValueError("idempotency key reuse with different operation")
                self.db.execute("COMMIT")
                return old[5]
            if row[3] != head:
                raise ValueError("stale claim / head revision")
            if row[6] <= now and row[4] in ACTIVE:
                raise ValueError("lease expired; reconcile before resuming")
            state, failures = row[4], row[5]
            transitions = {
                "tests_started": ({"leased"}, "testing"),
                "tests_failed": ({"leased", "testing"}, "rework"),
                "tests_passed": ({"leased", "testing"}, "review"),
                "review_changes_requested": ({"review"}, "rework"),
                "review_approved_reported": ({"review"}, "verification"),
                "new_revision": ({"rework"}, "testing"),
                "reconcile_required": (ACTIVE - {"needs_reconcile"}, "needs_reconcile"),
                "usage_observed": (ACTIVE, state),
            }
            allowed, new_state = transitions[event]
            if state not in allowed:
                raise ValueError(f"invalid transition: {state} -> {event}")
            if event in {"tests_failed", "review_changes_requested"}:
                failures += 1
                if failures >= MAX_FAILURES:
                    new_state = "blocked"
            self.db.execute(
                "UPDATE claims SET version=version+1,head_sha=?,status=?,failures=?,updated_at=? "
                "WHERE task_id=? AND token=? AND version=? AND head_sha=?",
                (next_rev, new_state, failures, now, task_id, token, row[2], head)
            )
            if self.db.execute("SELECT changes()").fetchone()[0] != 1:
                raise ValueError("stale state version")
            self.db.execute(
                "INSERT INTO events(idempotency_key,task_id,generation,event,old_head,new_head,result_status,happened_at,metadata_json) "
                "VALUES (?,?,?,?,?,?,?,?,?)",
                (key, task_id, row[1], event, head, next_rev, new_state, now, payload)
            )
            self.db.execute("COMMIT")
            return new_state
        except Exception:
            self.db.execute("ROLLBACK")
            raise

    def recover(self, *, now: int | None = None, mark: bool = False) -> list[dict[str, Any]]:
        """Conservatively park expired claims. NEVER dispatch/steal automatically."""
        now = int(time.time()) if now is None else now
        self._begin()
        try:
            rows = self.db.execute(
                "SELECT task_id,head_sha,status,failures,lease_until,generation,version FROM claims ORDER BY task_id"
            ).fetchall()
            result = []
            for task, head, status, failures, until, generation, version in rows:
                expired = until <= now and status in ACTIVE
                if expired and mark and status != "needs_reconcile":
                    self.db.execute(
                        "UPDATE claims SET status='needs_reconcile',version=version+1,updated_at=? "
                        "WHERE task_id=? AND version=?", (now, task, version)
                    )
                    key = f"recovery:{task}:{generation}:{version}"
                    self.db.execute(
                        "INSERT OR IGNORE INTO events(idempotency_key,task_id,generation,event,old_head,new_head,result_status,happened_at,metadata_json) "
                        "VALUES (?,?,?,?,?,?,?,?,?)",
                        (key, task, generation, "recovery_required", head, head, "needs_reconcile", now, "{}")
                    )
                    status = "needs_reconcile"
                result.append({"task": task, "head_sha": head, "status": status,
                               "failures": failures, "lease_expired": expired,
                               "requires_external_reconciliation": expired or status == "needs_reconcile"})
            self.db.execute("COMMIT")
            return result
        except Exception:
            self.db.execute("ROLLBACK")
            raise

    def stats(self) -> dict[str, Any]:
        states = dict(self.db.execute("SELECT status, COUNT(*) FROM claims GROUP BY status"))
        kind = dict(self.db.execute("SELECT event, COUNT(*) FROM events GROUP BY event"))
        usage = self.db.execute(
            "SELECT COALESCE(SUM(CAST(json_extract(metadata_json,'$.tokens_in') AS INTEGER)),0), "
            "COALESCE(SUM(CAST(json_extract(metadata_json,'$.tokens_out') AS INTEGER)),0) "
            "FROM events WHERE event='usage_observed'"
        ).fetchone()
        starts = self.db.execute("""
            SELECT a.task_id, a.happened_at, MIN(b.happened_at)
            FROM events a JOIN events b ON b.task_id=a.task_id
              AND b.generation=a.generation
              AND b.event='tests_started' AND b.happened_at>=a.happened_at
            WHERE a.event='claimed'
            GROUP BY a.task_id, a.happened_at
        """).fetchall()
        lags = [later - claimed for _, claimed, later in starts]
        return {"claim_states": states, "event_counts": kind,
                "review_rework_cycles_observed": kind.get("review_changes_requested", 0),
                "test_rework_cycles_observed": kind.get("tests_failed", 0),
                "claim_to_test_start_seconds": lags,
                "observed_tokens_in": usage[0], "observed_tokens_out": usage[1],
                "throughput_tasks_per_hour": None, "agent_idle_seconds": None,
                "stalled_prs": None,
                "note": "Nulls are unavailable measurements, not zero. Compare against a real observation window."}


def gate_issues(record: dict[str, Any]) -> list[str]:
    """READ-ONLY SIMULATION: caller JSON cannot prove remote GitHub state.

    Mirrors *at least* the existing eight documented .claude/vertex-merge
    gates; it can only propose 'candidate' status, never authorize a merge.
    """
    if not isinstance(record, dict):
        return ["invalid input"]
    errors = []
    head = record.get("head_sha")
    base = record.get("base_sha")
    policy = record.get("policy_digest")
    if not all(isinstance(x, str) and FULL_SHA.fullmatch(x) for x in (head, base, policy)):
        return ["head/base/policy must be full 40-character SHA/digest"]
    if (record.get("observed_head_sha"), record.get("observed_base_sha")) != (head, base):
        errors.append("observed PR head/base changed")
    if (record.get("policy_origin") != "trusted_protected_base"
            or record.get("observed_policy_digest") != policy):
        errors.append("untrusted or changed merge policy")
    if record.get("state") != "open" or record.get("draft") is not False:
        errors.append("PR is not open and ready")
    checks = record.get("checks")
    required = record.get("required_checks")
    if (not isinstance(checks, list) or not isinstance(required, list) or not required
            or not all(isinstance(x, str) and x for x in required)):
        errors.append("missing or malformed required CI/check evidence")
    elif len(set(required)) != len(required):
        errors.append("duplicate required check")
    else:
        by_name = {}
        for row in checks:
            if not isinstance(row, dict) or not isinstance(row.get("name"), str):
                errors.append("malformed check")
                continue
            if row["name"] in by_name:
                errors.append("duplicate check: " + row["name"])
            by_name[row["name"]] = row
        for name in required:
            check = by_name.get(name)
            if (check is None or check.get("conclusion") != "success"
                    or check.get("status") != "completed" or check.get("head_sha") != head):
                errors.append("missing/failing/stale check: " + name)
    review = record.get("review")
    if (not isinstance(review, dict) or review.get("head_sha") != head
            or review.get("verdict") not in {"APPROVED", "APPROVED WITH NONBLOCKING SUGGESTIONS"}
            or review.get("posted") is not True or review.get("reviewer_wrote_change") is not False
            or not isinstance(review.get("reviewer"), str) or not review.get("reviewer")
            or review.get("reviewer") == record.get("author")):
        errors.append("missing eligible, posted exact-head reviewer verdict")
    if record.get("unresolved_blockers") != 0 or record.get("all_findings_disposed") is not True:
        errors.append("unresolved/unknown review findings")
    decision = record.get("decisions")
    if (not isinstance(decision, dict)
            or type(decision.get("guardian_required")) is not bool
            or type(decision.get("owner_reserved")) is not bool
            or (decision.get("guardian_required") is True and decision.get("guardian_passed") is not True)
            or (decision.get("owner_reserved") is True and decision.get("owner_approved") is not True)):
        errors.append("missing specification guardian or owner-reserved decision")
    integrate = record.get("integration")
    if (not isinstance(integrate, dict) or integrate.get("base_is_current") is not True
            or integrate.get("mergeable_without_conflict") is not True
            or integrate.get("ci_on_combination") is not True
            or integrate.get("branch_protection_verified") is not True
            or integrate.get("admin_bypass") is not False):
        errors.append("unverified merge base/branch protection or bypass")
    code = record.get("code_evidence")
    if not isinstance(code, dict):
        errors.append("missing handoff and code evidence")
    elif code.get("is_code") is True and (
        code.get("handoff") is not True or code.get("expected_results_precede_code") is not True
        or code.get("mutation_passed_or_survivors_argued") is not True
        or not (code.get("oracle_passed") is True or code.get("oracle_not_applicable_reason"))
    ):
        errors.append("incomplete code change evidence")
    elif code.get("is_code") is not True and code.get("is_code") is not False:
        errors.append("unknown code-evidence applicability")
    return errors



def summarize_pr_stalls(snapshot: dict[str, Any], *, now: datetime | None = None,
                        stall_hours: int = 24) -> dict[str, Any]:
    """Metrics only: a saved GH snapshot is NOT merge/approval evidence."""
    now = now or datetime.now(timezone.utc)
    items = snapshot.get("items")
    if not isinstance(items, list) or type(stall_hours) is not int or stall_hours < 1:
        raise ValueError("expected PR snapshot items list and positive stall window")
    current, stalled = [], []
    for item in items:
        if not isinstance(item, dict) or not isinstance(item.get("number"), int):
            raise ValueError("invalid PR snapshot item")
        if item.get("state") != "open":
            continue
        timestamp = item.get("updated_at")
        if not isinstance(timestamp, str):
            raise ValueError("PR updated_at required")
        try:
            updated = datetime.fromisoformat(timestamp.replace("Z", "+00:00"))
        except ValueError as exc:
            raise ValueError("malformed PR updated_at") from exc
        if updated.tzinfo is None or updated > now:
            raise ValueError("PR updated_at must be aware and not in the future")
        current.append(item["number"])
        if (now - updated).total_seconds() >= stall_hours * 3600:
            stalled.append(item["number"])
    return {"open_prs_in_snapshot": len(current), "stalled_over_hours": stall_hours,
            "stalled_pr_numbers": sorted(stalled), "stalled_pr_count": len(stalled),
            "warning": "Snapshot metrics, not a live GitHub query; review-blocked PRs may have recent updates."}

def state_path(path: str) -> Path:
    """Prevent tracked DB files or accidental workspace writes; not a sandbox."""
    p = Path(path).resolve()
    if not p.is_absolute() or p.is_relative_to(ROOT):
        raise ValueError("--state must name an external path outside the repository")
    if not p.parent.is_dir():
        raise ValueError("state directory must exist")
    return p


def render(obj: Any) -> None:
    print(json.dumps(obj, sort_keys=True, indent=2))


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--board", type=Path, default=BOARD, help="current authoritative board; never modified")
    parser.add_argument("--state", help="SQLite path OUTSIDE the repository")
    subs = parser.add_subparsers(dest="action", required=True)
    subs.add_parser("validate")
    sp = subs.add_parser("plan")
    sp.add_argument("--slots", type=int, default=MAX_LANES)
    sp = subs.add_parser("claim")
    sp.add_argument("--task", required=True)
    sp.add_argument("--worker", required=True)
    sp.add_argument("--head", required=True)
    sp.add_argument("--base", required=True)
    sp.add_argument("--ttl", type=int, default=600)
    sp = subs.add_parser("event")
    sp.add_argument("--task", required=True)
    sp.add_argument("--token", required=True)
    sp.add_argument("--head", required=True)
    sp.add_argument("--kind", choices=sorted(EVENTS), required=True)
    sp.add_argument("--key", required=True)
    sp.add_argument("--next-head")
    sp = subs.add_parser("recover")
    sp.add_argument("--mark", action="store_true", help="persist needs_reconcile; never auto-resume")
    subs.add_parser("status")
    sp = subs.add_parser("metrics")
    sp.add_argument("--prs", type=Path, help="optional read-only GitHub PR snapshot JSON")
    sp = subs.add_parser("gate")
    sp.add_argument("--evidence", type=Path, required=True, help="snapshot data, NOT authoritative GitHub verification")
    args = parser.parse_args(argv)
    try:
        if args.action == "gate":
            issues = gate_issues(load_json(args.evidence))
            render({"verdict": "BLOCKED" if issues else "CANDIDATE_ONLY",
                    "issues": issues,
                    "warning": "Snapshot cannot prove live GitHub state; existing merge skill and protected rules are mandatory."})
            return 2 if issues else 0
        if args.action == "validate":
            by = validate_board(load_json(args.board))
            render({"validated": len(by), "task_dependencies": "acyclic", "board": str(args.board)})
            return 0
        if args.action == "plan" and args.state is None:
            render(plan(load_json(args.board), slots=args.slots))
            return 0
        if not args.state:
            raise ValueError("this action needs --state outside the repository")
        os.umask(0o077)
        with Store(state_path(args.state)) as db:
            if args.action == "plan":
                render(plan(load_json(args.board), locked=db.active_locks(), slots=args.slots))
            elif args.action == "claim":
                token = db.claim(load_json(args.board), args.task, args.worker,
                                 head=args.head, base=args.base, ttl=args.ttl)
                render({"task": args.task, "claimed": token is not None,
                        "token": token, "note": "Only coordinator dispatches existing agents; token is sensitive."})
                return 0 if token else 2
            elif args.action == "event":
                state = db.transition(args.task, args.token, args.head, args.kind, args.key,
                                      next_head=args.next_head)
                render({"task": args.task, "state": state, "head": args.next_head or args.head})
            elif args.action == "recover":
                render({"claims": db.recover(mark=args.mark),
                        "warning": "Inspect actual GitHub/worktrees before manual reconciliation; no automatic resumption."})
            elif args.action == "status":
                render({"claims": db.recover(mark=False)})
            else:
                metrics = db.stats()
                if args.prs:
                    metrics["pr_stalls"] = summarize_pr_stalls(load_json(args.prs))
                render(metrics)
        return 0
    except (ValueError, OSError, sqlite3.Error, json.JSONDecodeError) as exc:
        print(f"fastpath: BLOCKED: {exc}", file=sys.stderr)
        return 2


if __name__ == "__main__":
    sys.exit(main())
