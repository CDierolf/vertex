#!/usr/bin/env python3
"""The harness fast path: advice for the coordinator, and nothing more. It never writes
board.json, starts no process, opens no connection and merges nothing. See FASTPATH.md."""
from __future__ import annotations

import argparse
import contextlib
import json
import os
import secrets
import sqlite3
import sys
import time
from pathlib import Path
from typing import Any, Iterator

ROOT = Path(__file__).resolve().parent.parent
BOARD = ROOT / "orchestration" / "tasks" / "board.json"
BOARD_PATH = "orchestration/tasks/board.json"

MAX_LANES = 3  # orchestration/PLAYBOOK.md: at most three agents run at once.
MAX_FAILED_ROUNDS = 2  # VTX-033: two failed rounds of tests or review end in blocked.
MAX_CHAIN = 256  # Well below the depth at which check_board.py's recursion fails.
# A lease's seconds by default and at most; the longest label and idempotency key.
DEFAULT_TTL, MAX_TTL, MAX_LABEL, MAX_KEY = 600, 86400, 120, 160

STATUSES = frozenset({"backlog", "spec_required", "ready", "in_progress", "independent_review",
                      "validation", "awaiting_approval", "done", "blocked"})
OPEN = frozenset({"in_progress", "independent_review", "validation", "awaiting_approval"})
NEEDS_DONE = OPEN | {"ready", "done"}
WORKING = frozenset({"leased", "testing", "rework", "review", "verification"})
ACTIVE = WORKING | {"needs_reconcile"}
CLAIM_STATES = ACTIVE | {"blocked", "released"}
FAILURES = frozenset({"tests_failed", "review_changes_requested"})
TRANSITIONS = {  # event: (states that accept it, state after it; None keeps the state)
    "tests_started": (frozenset({"leased"}), "testing"),
    "tests_failed": (frozenset({"leased", "testing"}), "rework"),
    "tests_passed": (frozenset({"leased", "testing"}), "review"),
    # In verification too: a second reviewer may refuse what the first approved.
    "review_changes_requested": (frozenset({"review", "verification"}), "rework"),
    "review_approved_reported": (frozenset({"review"}), "verification"),
    "new_revision": (WORKING, "testing"),
    "reconcile_required": (WORKING, "needs_reconcile"),
    "renew": (WORKING, None),
}
RESERVED_KEYS = ("claim:", "release:", "recovery:")
HEX = frozenset("0123456789abcdef")
HOLDS_NOTHING = "board.json is right: the claim holds no lane and no path"
ESCALATION = "board.json is right about the status; the store advises escalation"
ESCALATE = "the store records two failed rounds: escalate"
LIVE = "board.json decides what starts; this live lease keeps its paths: reconcile, or let it end"


class Refused(ValueError):
    """A well-formed request that the rules refuse: a claim, an event or a release."""

# Reading ------------------------------------------------------------------
def _unique(pairs: list[tuple[str, Any]]) -> dict[str, Any]:
    """object_pairs_hook: a key twice in one object is refused, not overwritten."""
    value: dict[str, Any] = {}
    for key, item in pairs:
        if key in value:
            raise ValueError(f"the key {key!r} occurs twice in one object")
        value[key] = item
    return value

def load_json(path: str | Path) -> Any:
    """Parses a UTF-8 JSON file, refusing duplicate keys and nesting too deep to parse."""
    text = Path(path).read_text(encoding="utf-8")
    try:
        return json.loads(text, object_pairs_hook=_unique)
    except RecursionError as exc:
        raise ValueError(f"{path}: nested too deeply to read") from exc

def _text(value: Any, what: str) -> str:
    """A non-empty string that UTF-8 can encode, so no lone surrogate."""
    if not isinstance(value, str) or not value:
        raise ValueError(f"{what} must be a non-empty string")
    try:
        value.encode("utf-8")
    except UnicodeEncodeError as exc:
        raise ValueError(f"{what} is not valid Unicode text") from exc
    return value

def _label(value: Any, what: str) -> str:
    """A short label: text, not only spaces, at most MAX_LABEL characters."""
    if not isinstance(value, str) or not value.strip() or len(value) > MAX_LABEL:
        raise ValueError(f"{what} must be text of 1 to {MAX_LABEL} characters")
    return _text(value, what)

def _is_sha(value: Any) -> bool:
    return isinstance(value, str) and len(value) == 40 and set(value) <= HEX

def _sha(value: Any, what: str) -> str:
    if not _is_sha(value):
        raise ValueError(f"{what} must be a full 40-character lowercase SHA")
    return value

def _now(now: int | None) -> int:
    if now is not None and type(now) is not int:
        raise ValueError("now must be an integer number of seconds")
    return int(time.time()) if now is None else now

def _controls(text: str) -> bool:
    """Whether text holds a control character, U+0000 to U+001F or U+007F to U+009F."""
    return any(ord(c) < 32 or 127 <= ord(c) < 160 for c in text)

def path_segments(path: Any) -> tuple[str, ...]:
    """A relative path's segments (a trailing / marks a directory); refuses /, \\,
    control characters, ., .. and empty segments. A lexical lock, not a sandbox."""
    _text(path, "an allowed path")
    parts = tuple((path[:-1] if path.endswith("/") else path).split("/"))
    if path.startswith("/") or "\\" in path or any(
            part in ("", ".", "..") or _controls(part) for part in parts):
        raise ValueError(f"invalid allowed path {path!r}")
    return parts

def _paths(value: Any) -> bool:
    """Whether value is a non-empty list of paths path_segments accepts."""
    if not isinstance(value, list) or not value:
        return False
    try:
        for path in value:
            path_segments(path)
    except ValueError:
        return False
    return True

def overlapping(left: list[str], right: list[str]) -> bool:
    """Whether a path of one list is a path of the other or lies under one. Sorted,
    a path follows the paths it lies under, so one pass with a stack finds them."""
    stack, sides = [], [0, 0]  # (path, list) the next path may lie under; how many of each
    for path, side in sorted({("/".join(path_segments(p)) + "/", side)
                              for side, paths in enumerate((left, right)) for p in paths}):
        while stack and not path.startswith(stack[-1][0]):
            sides[stack.pop()[1]] -= 1
        if sides[1 - side]:
            return True
        stack.append((path, side))
        sides[side] += 1
    return False

# The board ----------------------------------------------------------------
def _check_task(item: Any) -> str:
    """One task's fields, each as check_board.py needs it or stricter; returns its id."""
    if not isinstance(item, dict):
        raise ValueError("every task must be a JSON object")
    ident = _text(item.get("id"), "a task's id")
    _text(item.get("title"), f"the title of {ident}")
    status = item.get("status")
    if not isinstance(status, str) or status not in STATUSES:
        raise ValueError(f"{ident} has an invalid status")
    depends = item.get("depends_on")
    if not isinstance(depends, list):
        raise ValueError(f"{ident}: depends_on must be a list")
    for dep in depends:
        _text(dep, f"a dependency of {ident}")
    if not _paths(item.get("allowed_paths")):
        raise ValueError(f"{ident}: allowed_paths must be a non-empty list of relative paths "
                         "without ., .., empty segments, backslashes or control characters")
    primary = _text(item.get("proposed_primary"), f"the proposed_primary of {ident}")
    if primary == _text(item.get("proposed_reviewer"), f"the proposed_reviewer of {ident}"):
        raise ValueError(f"{ident} has the same primary and reviewer")
    return ident

def longest_chain(by_id: dict[str, dict]) -> int:
    """The most tasks on one path through depends_on, found without recursion.
    Refuses an unknown dependency, a cycle and a chain longer than MAX_CHAIN."""
    depth: dict[str, int] = {}
    for root in by_id:
        stack, on_path = [(root, iter(by_id[root]["depends_on"]))], {root}
        while stack and root not in depth:
            node, deps = stack[-1]
            dep = next(deps, None)
            if dep is None:
                stack.pop()
                on_path.discard(node)
                depth[node] = 1 + max((depth[d] for d in by_id[node]["depends_on"]), default=0)
                if depth[node] > MAX_CHAIN:
                    raise ValueError(f"a chain longer than {MAX_CHAIN} tasks ends at {node}")
            elif dep not in by_id:
                raise ValueError(f"{node} needs {dep}, which is not on the board")
            elif dep in on_path:
                raise ValueError(f"a dependency cycle through {dep}")
            elif dep not in depth:
                stack.append((dep, iter(by_id[dep]["depends_on"])))
                on_path.add(dep)
    return max(depth.values(), default=0)

def validate_board(board: Any) -> dict[str, dict]:
    """Every check of check_board.py, and the stricter ones FASTPATH.md lists.
    Returns the board's own task objects by id, unchanged. Raises ValueError."""
    if not isinstance(board, dict):
        raise ValueError("the board must be a JSON object")
    if type(board.get("schema_version")) is not int or board["schema_version"] != 1:
        raise ValueError("the board's schema_version must be 1")
    tasks = board.get("tasks")
    if not isinstance(tasks, list):
        raise ValueError("the board's tasks must be a list")
    by_id: dict[str, dict] = {}
    for item in tasks:
        ident = _check_task(item)
        if ident in by_id:
            raise ValueError(f"two tasks are called {ident}")
        by_id[ident] = item
    longest_chain(by_id)
    for ident, item in by_id.items():
        unfinished = [d for d in item["depends_on"] if by_id[d]["status"] != "done"]
        if item["status"] in NEEDS_DONE and unfinished:
            raise ValueError(f"{ident} is {item['status']} but {unfinished[0]} is not done")
    return by_id

# Planning -----------------------------------------------------------------
def _check_claims(claims: Any) -> list[dict]:
    """Claims as Store.claims() gives them. A claim without lease_until is read as one
    whose lease has ended, and one without allowed_paths as having stored none."""
    checked = list(claims)
    for claim in checked:
        status = claim.get("status") if isinstance(claim, dict) else None
        if not isinstance(status, str) or status not in CLAIM_STATES \
                or not isinstance(claim.get("task"), str) \
                or type(claim.get("lease_until", 0)) is not int \
                or not _paths(claim.get("allowed_paths", ["-"])):
            raise ValueError("a claim must name its task, one of the store's states, and "
                             "if given an integer lease_until and valid allowed_paths")
    return sorted(checked, key=lambda claim: claim["task"])

def _holder(ident: str, item: dict | None, by: str) -> dict:
    return {"task": ident, "board_status": item and item["status"],
            "allowed_paths": list(item["allowed_paths"]) if item else [], "by": by}

def _disagreement(claim: dict, board_status: str | None, resolution: str) -> dict:
    return {"task": claim["task"], "store": claim["status"], "board": board_status,
            "resolution": resolution}

def _held(by_id: dict[str, dict], claims: list[dict],
          now: int) -> tuple[list[dict], list[dict]]:
    """Lanes and paths held, by open tasks, and by active claims with their stored paths while
    their lease is live, else while board.json marks them ready; and the disagreements."""
    held = {i: _holder(i, by_id[i], "board") for i in sorted(by_id) if by_id[i]["status"] in OPEN}
    disagreements = []
    for claim in claims:
        item = by_id.get(claim["task"])
        board_status, stored = item and item["status"], claim.get("allowed_paths", [])
        live = claim["status"] in ACTIVE and claim.get("lease_until", 0) > now
        if claim["status"] == "released" or (board_status == "done" and not live):
            continue
        if claim["status"] == "blocked":
            if board_status != "blocked":
                disagreements.append(_disagreement(claim, board_status, ESCALATION))
        elif live or board_status == "ready":
            holder = held.setdefault(claim["task"], _holder(claim["task"], item, "store"))
            holder["allowed_paths"] += [p for p in stored if p not in holder["allowed_paths"]]
            if live and (board_status not in OPEN | {"ready"}
                         or stored and set(stored) != set(item["allowed_paths"])):
                disagreements.append(_disagreement(claim, board_status, LIVE))
        elif board_status not in OPEN:
            disagreements.append(_disagreement(claim, board_status, HOLDS_NOTHING))
    return list(held.values()), disagreements

def _refusal(item: dict, claim_status: str | None, taken: list, slots: int) -> str | None:
    """Why a task may not start now, or None. taken: (task, paths) holding lanes."""
    if item["status"] != "ready":
        return "board.json does not mark it ready"
    if item.get("blocker") is not None:
        return "board.json records a blocker"
    if claim_status == "blocked":
        return ESCALATE
    if claim_status in ACTIVE:
        return "claimed in the store"
    if len(taken) >= slots:
        return "no free lane"
    for other, paths in taken:
        if overlapping(item["allowed_paths"], paths):
            return f"allowed_paths overlap {other}"
    return None

def _awaiting(by_id: dict[str, dict]) -> list[dict]:
    """Tasks whose dependencies are done but which board.json does not yet mark ready,
    each with its blocker, null when there is none."""
    return [{"task": i, "status": t["status"], "blocker": t.get("blocker"),
             "allowed_paths": list(t["allowed_paths"])} for i, t in sorted(by_id.items())
            if t["status"] in ("backlog", "spec_required")
            and all(by_id[d]["status"] == "done" for d in t["depends_on"])]

def plan(board: Any, claims: Any = (), slots: int = MAX_LANES, now: int | None = None) -> dict:
    """Advice on which ready tasks may start now, first in id order, with
    what holds lanes, what waits and why. See FASTPATH.md, "Planning"."""
    if type(slots) is not int or not 1 <= slots <= MAX_LANES:
        raise ValueError(f"slots must be an integer from 1 to {MAX_LANES}")
    by_id = validate_board(board)
    claims = _check_claims(claims)
    held, disagreements = _held(by_id, claims, _now(now))
    taken = [(h["task"], h["allowed_paths"]) for h in held]
    states = {claim["task"]: claim["status"] for claim in claims}
    planned, queued = [], []
    for ident in sorted(i for i in by_id if by_id[i]["status"] == "ready"):
        if states.get(ident) in ACTIVE:
            continue  # held by its claim, above
        item = by_id[ident]
        reason = _refusal(item, states.get(ident), taken, slots)
        if reason:
            queued.append({"task": ident, "reason": reason})
            continue
        planned.append({"task": ident, "title": item["title"],
                        "allowed_paths": list(item["allowed_paths"]),
                        "primary": item["proposed_primary"], "reviewer": item["proposed_reviewer"]})
        taken.append((ident, item["allowed_paths"]))
    return {"mode": "advice", "held": held, "planned": planned, "queued": queued,
            "lanes": {"limit": slots, "in_use": len(held), "free": max(0, slots - len(held))},
            "awaiting_authorization": _awaiting(by_id), "disagreements": disagreements}

# The store ----------------------------------------------------------------
APPLICATION_ID = 0x56545833  # "VTX3", in the SQLite header of every store
SCHEMA = (
    "CREATE TABLE claims (task_id TEXT PRIMARY KEY, token TEXT UNIQUE NOT NULL, owner TEXT NOT"
    " NULL, generation INTEGER NOT NULL CHECK (generation > 0), version INTEGER NOT NULL CHECK"
    " (version > 0), head_sha TEXT NOT NULL, base_sha TEXT NOT NULL, paths_json TEXT NOT NULL,"
    " status TEXT NOT NULL CHECK (status IN ('leased', 'testing', 'rework', 'review',"
    " 'verification', 'needs_reconcile', 'blocked', 'released')), failed_rounds INTEGER NOT NULL"
    " CHECK (failed_rounds >= 0), ttl INTEGER NOT NULL CHECK (ttl > 0), lease_until INTEGER NOT"
    " NULL, updated_at INTEGER NOT NULL)",
    "CREATE TABLE events (sequence INTEGER PRIMARY KEY AUTOINCREMENT, idempotency_key TEXT UNIQUE"
    " NOT NULL, task_id TEXT NOT NULL REFERENCES claims(task_id), generation INTEGER NOT NULL,"
    " event TEXT NOT NULL, old_head TEXT NOT NULL, new_head TEXT NOT NULL, result_status TEXT NOT"
    " NULL, happened_at INTEGER NOT NULL, metadata_json TEXT NOT NULL)",
    *(f"CREATE TRIGGER events_no_{action.lower()} BEFORE {action} ON events"
      " BEGIN SELECT RAISE(ABORT, 'events are append-only'); END"
      for action in ("UPDATE", "DELETE")),
    f"PRAGMA application_id={APPLICATION_ID}",
    "PRAGMA user_version=1",
)
EXPECTED = {s.split()[2]: s for s in SCHEMA if s.startswith("CREATE")}  # name: its SQL
COLUMNS = ("task", "token", "owner", "generation", "version", "head_sha", "base_sha", "status",
           "failed_rounds", "ttl", "lease_until")
SHOWN = (*(c for c in COLUMNS if c not in ("token", "version", "ttl")), "allowed_paths")

def _check_key(key: Any) -> str:
    """An idempotency key: 1 to MAX_KEY characters, no space, no control character as in
    a path, and no reserved beginning."""
    if not isinstance(key, str) or not 1 <= len(key) <= MAX_KEY \
            or " " in key or _controls(key) or key.startswith(RESERVED_KEYS):
        raise ValueError(f"an idempotency key is 1 to {MAX_KEY} characters, unreserved, "
                         "without spaces or control characters")
    return _text(key, "the idempotency key")

def _event_head(event: Any, head: str, next_head: Any) -> str:
    """The head after the event: next_head for new_revision, else head."""
    if not isinstance(event, str) or event not in TRANSITIONS:
        raise ValueError(f"unknown event {event!r}")
    if event == "new_revision":
        if next_head is None or _sha(next_head, "the next head") == head:
            raise ValueError("new_revision needs a new full SHA as next head")
        return next_head
    if next_head is not None:
        raise ValueError("only new_revision takes a next head")
    return head

def _next_state(row: dict, event: str, head: str, now: int) -> str:
    """The claim's state after the event; two failed rounds make it blocked."""
    if row["head_sha"] != head:
        raise Refused(f"stale head: the claim is at {row['head_sha']}")
    if row["status"] in WORKING and row["lease_until"] <= now:
        raise Refused("lease expired: run recover --mark, reconcile, then release")
    accepted, after = TRANSITIONS[event]
    if row["status"] not in accepted:
        raise Refused(f"{row['status']} does not accept {event}")
    if event in FAILURES and row["failed_rounds"] + 1 >= MAX_FAILED_ROUNDS:
        return "blocked"
    return row["status"] if after is None else after

class Store:
    """The SQLite file of claims, rounds and recovery. Each change is one BEGIN
    IMMEDIATE transaction: other processes see it whole or not at all."""

    def __init__(self, filename: str | Path):
        self.db = sqlite3.connect(str(filename), timeout=10.0, isolation_level=None)
        try:
            self.db.execute("PRAGMA foreign_keys=ON")
            with self._transaction():
                self._prepare()
        except BaseException:
            self.db.close()
            raise

    def close(self) -> None:
        """Closes the file."""
        self.db.close()

    def __enter__(self) -> Store:
        return self

    def __exit__(self, *_: Any) -> None:
        self.close()

    @contextlib.contextmanager
    def _transaction(self, now: int | None = None,
                     begin: str = "BEGIN IMMEDIATE") -> Iterator[int]:
        """BEGIN IMMEDIATE; yields the time to judge by, read once the lock is held.
        With begin="BEGIN" it is for reading: one moment's store, and no write lock."""
        self.db.execute(begin)
        try:
            yield _now(now)
            self.db.execute("COMMIT")
        except BaseException:
            if self.db.in_transaction:
                self.db.execute("ROLLBACK")
            raise

    def _prepare(self) -> None:
        """Creates the schema in an empty file. Any other file must be exactly ours,
        triggers included, or it is refused and left as it is."""
        version = self.db.execute("PRAGMA user_version").fetchone()[0]
        if version not in (0, 1):
            raise ValueError(f"the store has schema version {version}; this program knows 1")
        found = dict(self.db.execute("SELECT name, sql FROM sqlite_master WHERE sql NOT NULL"))
        if version == 0 and found:
            raise ValueError("not a fast-path state file: it holds other tables")
        if version == 1 and (self.db.execute("PRAGMA application_id").fetchone()[0]
                             != APPLICATION_ID or EXPECTED != {
                                 name: sql for name, sql in found.items()
                                 if not name.startswith("sqlite_")}):
            raise ValueError("the store's schema is not this program's version 1")
        for statement in SCHEMA if version == 0 else ():
            self.db.execute(statement)

    def _rows(self, task_id: str | None = None) -> list[dict]:
        query = ("SELECT task_id, token, owner, generation, version, head_sha, base_sha, status, "
                 "failed_rounds, ttl, lease_until, paths_json FROM claims")
        rows = (self.db.execute(query + " ORDER BY task_id") if task_id is None
                else self.db.execute(query + " WHERE task_id=?", (task_id,)))
        return [dict(zip(COLUMNS, row), allowed_paths=json.loads(row[-1])) for row in rows]

    def claims(self) -> list[dict]:
        """Every claim, by task id: owner, generation, heads, status, rounds, lease, paths."""
        return [{key: row[key] for key in SHOWN} for row in self._rows()]

    def _swap(self, row: dict, now: int, **fields: Any) -> None:
        """Compare and swap: changes the claim only if its version is still row's."""
        names = "".join(f"{name}=?, " for name in fields)  # names from this file, never input
        changed = self.db.execute(
            f"UPDATE claims SET {names}version=version+1, updated_at=? "
            "WHERE task_id=? AND version=?",
            (*fields.values(), now, row["task"], row["version"])).rowcount
        if changed != 1:
            raise Refused("the claim changed meanwhile")

    def _event(self, key: str, row: dict, event: str, new_head: str, result: str, now: int,
               metadata: str = "{}") -> None:
        self.db.execute(
            "INSERT INTO events (idempotency_key, task_id, generation, event, old_head, new_head, "
            "result_status, happened_at, metadata_json) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?)",
            (key, row["task"], row["generation"], event, row["head_sha"], new_head, result, now,
             metadata))

    def claim(self, board: Any, task_id: str, owner: str, *, head: str, base: str,
              now: int | None = None, ttl: int = DEFAULT_TTL) -> str:
        """Claims a ready task that may start beside what is held now, whatever plan() would
        start first; returns its token. A released claim returns as its next generation,
        failed rounds kept."""
        by_id = validate_board(board)
        if _text(task_id, "the task") not in by_id:
            raise ValueError(f"unknown task {task_id!r}")
        _label(owner, "the worker")
        _sha(head, "head")
        _sha(base, "base")
        if type(ttl) is not int or not 1 <= ttl <= MAX_TTL:
            raise ValueError(f"the lease must last 1 to {MAX_TTL} seconds")
        token = secrets.token_hex(16)
        with self._transaction(now) as now:
            held, _ = _held(by_id, self.claims(), now)
            row = next(iter(self._rows(task_id)), None)
            reason = _refusal(by_id[task_id], row and row["status"],
                              [(h["task"], h["allowed_paths"]) for h in held], MAX_LANES)
            if reason:
                raise Refused(reason)
            fields = dict(token=token, owner=owner, head_sha=head, base_sha=base, ttl=ttl,
                          lease_until=now + ttl, status="leased",
                          paths_json=json.dumps(by_id[task_id]["allowed_paths"]))
            if row is None:
                row = {"task": task_id, "generation": 1}
                self.db.execute(  # the column names come from this file, never from input
                    "INSERT INTO claims (task_id, generation, version, failed_rounds, updated_at, "
                    f"{', '.join(fields)}) VALUES (?, 1, 1, 0, ?{', ?' * len(fields)})",
                    (task_id, now, *fields.values()))
            else:
                row = dict(row, generation=row["generation"] + 1)
                self._swap(row, now, generation=row["generation"], **fields)
            self._event(f"claim:{task_id}:{row['generation']}", dict(row, head_sha=head),
                        "claimed", head, "leased", now)
        return token

    def transition(self, task_id: str, token: str, head: str, event: str, key: str, *,
                   now: int | None = None, next_head: str | None = None) -> str:
        """Records one event and returns the new state; renews the lease. A key seen
        before for the same event returns the state recorded then, recording nothing.
        A release ends the claim, and its token is refused from then on."""
        _text(task_id, "the task")
        _text(token, "the claim token")
        _sha(head, "head")
        new_head = _event_head(event, head, next_head)
        _check_key(key)
        with self._transaction(now) as now:
            row = next(iter(self._rows(task_id)), None)
            if row is None or row["token"] != token or row["status"] == "released":
                raise Refused("stale claim token")
            old = self.db.execute(
                "SELECT task_id, generation, event, old_head, new_head, result_status "
                "FROM events WHERE idempotency_key=?", (key,)).fetchone()
            if old is not None and old[:5] != (task_id, row["generation"], event, head, new_head):
                raise Refused("idempotency key reused for a different event")
            if old is not None:
                return old[5]
            state = _next_state(row, event, head, now)
            failed = row["failed_rounds"] + (event in FAILURES)
            self._swap(row, now, head_sha=new_head, status=state, failed_rounds=failed,
                       lease_until=now + row["ttl"])
            self._event(key, row, event, new_head, state, now)
        return state

    def recover(self, *, now: int | None = None, mark: bool = False) -> list[dict]:
        """Every claim and whether its lease ran out; with mark, parks each such working
        claim as needs_reconcile. It never resumes, releases or reassigns one."""
        with self._transaction(now) as now:
            for row in self._rows() if mark else ():
                if row["status"] in WORKING and row["lease_until"] <= now:
                    self._swap(row, now, status="needs_reconcile")
                    self._event(f"recovery:{row['task']}:{row['generation']}:{row['version']}",
                                row, "recovery_required", row["head_sha"], "needs_reconcile", now)
            claims = self.claims()
        return [dict(claim, lease_expired=claim["status"] in ACTIVE and claim["lease_until"] <= now)
                for claim in claims]

    def release(self, task_id: str, reason: str, *, board: Any = None,
                now: int | None = None) -> str:
        """Ends a parked claim, failed rounds kept, or a blocked one while board.json marks
        its task ready or in progress, starting a new epoch of rounds; events keep the old."""
        _text(task_id, "the task")
        _label(reason, "the reason")
        on_board = None if board is None else validate_board(board).get(task_id, {}).get("status")
        with self._transaction(now) as now:
            row = next(iter(self._rows(task_id)), None)
            if row is None:
                raise ValueError(f"no claim for {task_id}")
            unblock = row["status"] == "blocked" and on_board in ("ready", "in_progress")
            if row["status"] != "needs_reconcile" and not unblock:
                raise Refused(f"{task_id} is {row['status']}: only needs_reconcile is released, "
                              "or blocked while board.json marks it ready or in progress")
            self._swap(row, now, status="released", **({"failed_rounds": 0} if unblock else {}))
            self._event(f"release:{task_id}:{row['generation']}", row, "released",
                        row["head_sha"], "released", now,
                        json.dumps({"reason": reason, "from": row["status"]}))
        return "released"

    def stats(self) -> dict:
        """Counts for the measurements of issue #100 that the store can see, of one moment."""
        with self._transaction(begin="BEGIN"):
            by_status = dict(self.db.execute(
                "SELECT status, count(*) FROM claims GROUP BY status"))
            by_kind = dict(self.db.execute("SELECT event, count(*) FROM events GROUP BY event"))
            rounds = {row["task"]: {"tests": 0, "review": 0} for row in self._rows()}
            for task_id, event, count in self.db.execute(
                    "SELECT task_id, event, count(*) FROM events WHERE event IN "
                    "('tests_failed', 'review_changes_requested') GROUP BY task_id, event"):
                rounds[task_id]["tests" if event == "tests_failed" else "review"] = count
        return {"claims_by_status": by_status, "events_by_kind": by_kind, "failed_rounds": rounds}

# The merge gate -----------------------------------------------------------
VERDICTS = frozenset({"APPROVED", "APPROVED WITH NONBLOCKING SUGGESTIONS"})
OWNER_FILES = frozenset({"GOVERNANCE.md", "AGENTS.md", "CODE_REVIEW.md", "PILLARS.md", "LICENSE",
                         "CLAUDE.md", ".claude/skills/vertex-merge/SKILL.md",
                         ".claude/skills/vertex-review/SKILL.md",
                         ".claude/agents/vertex-reviewer.md"})
CHATGPT, CLAUDE, OWNER = "vertex-chatgpt-bot[bot]", "vertex-claude-bot[bot]", "CDierolf"
LOGINS = {login.lower().removesuffix("[bot]"): login for login in (CHATGPT, CLAUDE, OWNER)}
AUTHORS = frozenset({"claude", "chatgpt", "owner", "outsider"})
REVIEW_STATES = frozenset({"APPROVED", "CHANGES_REQUESTED", "DISMISSED", "COMMENTED", "PENDING"})
DECISION_DIRS = ("docs/specification/", "docs/decisions/", "docs/architecture/")
FLAGS = (  # (gate line, section, key, the value the line needs, the issue otherwise)
    (1, "review", "posted", True, "the verdict is not posted on the pull request"),
    (2, "review", "wrote_any_of_change", False,
     "the reviewer is not shown to have written none of the change"),
    (2, "review", "continued_from_author_context", False,
     "the reviewer is not shown to start from a context of its own"),
    (7, "base", "merges_into_main_without_conflict", True,
     "the branch is not shown to merge into today's main without conflict"),
    (7, "base", "ci_ran_on_that_combination", True,
     "CI is not shown to have run on that combination"),
)

def _section(evidence: dict, name: str) -> dict:
    value = evidence.get(name)
    return value if isinstance(value, dict) else {}

def _authors(evidence: dict) -> set[str]:
    """Who wrote the change; empty when the evidence does not say it properly."""
    names = evidence.get("authors")
    if not isinstance(names, list) or not all(isinstance(n, str) for n in names) \
            or len(set(names)) < len(names) or not set(names) <= AUTHORS:
        return set()
    return set(names)

def _line1_verdict(evidence: dict, head: str, files: list) -> list[str]:
    review, issues = _section(evidence, "review"), []
    if review.get("agent") != "vertex-reviewer":
        issues.append("the verdict is not a vertex-reviewer agent's")
    verdict = review.get("verdict")
    if not isinstance(verdict, str) or verdict not in VERDICTS:
        issues.append("there is no APPROVED or APPROVED WITH NONBLOCKING SUGGESTIONS verdict")
    return issues

def _line3_revision(evidence: dict, head: str, files: list) -> list[str]:
    reviewed = _section(evidence, "review").get("sha")
    if not _is_sha(reviewed):
        return ["the verdict names no full SHA"]
    if reviewed == head:
        return []
    after, task, issues = _section(evidence, "after_review"), evidence.get("task"), []
    later = after.get("changed_files")  # the task's own handoff: docs/handoffs/<task>-*.md
    if not isinstance(task, str) or not _paths(later) or any(
            p != BOARD_PATH and not (p.startswith(f"docs/handoffs/{task}-") and p.endswith(".md")
                                     and p.count("/") == 2) for p in later) \
            or (BOARD_PATH in later and after.get("board_objects_changed") != [task]):
        issues.append("the commits after the verdict change more than the task's own board "
                      "object and handoff")
    if after.get("confirmed_by_same_reviewer_for") != head \
            or after.get("confirmation_posted") is not True:
        issues.append("the same reviewer has not confirmed the new head in a posted comment")
    return issues

def _line4_ci(evidence: dict, head: str, files: list) -> list[str]:
    checks = _section(evidence, "checks")
    jobs, expected = checks.get("jobs"), checks.get("expected")
    if checks.get("sha") != head:
        return ["the CI results are not for the head"]
    if not isinstance(jobs, list) or not jobs:
        return ["no CI job is reported"]
    if not isinstance(expected, list) or not expected or not all(
            isinstance(n, str) and n for n in expected) or len(set(expected)) < len(expected):
        return ["the evidence does not name every job CI defines, each once"]
    issues, names = [], set()
    for job in jobs:
        name = job.get("name") if isinstance(job, dict) else None
        if not isinstance(name, str) or not name or name in names:
            issues.append("a CI job has no name, or one another job has")
            continue
        names.add(name)
        if job.get("bucket") != "pass":
            issues.append(f"CI job {name} did not pass")
    return issues + [f"CI job {name} is defined but not reported" for name in expected
                     if name not in names] + [f"CI job {name} is not in the inventory given"
                                              for name in sorted(names - set(expected))]

def _line5_findings(evidence: dict, head: str, files: list) -> list[str]:
    findings = _section(evidence, "findings")
    return [f"{key} must be 0" for key in ("open_p0_p1", "open_blocking_p2", "without_disposition")
            if type(findings.get(key)) is not int or findings.get(key) != 0]

def _line6_decisions(evidence: dict, head: str, files: list) -> list[str]:
    decisions, issues = _section(evidence, "decisions"), []
    if any(p.startswith(DECISION_DIRS) for p in files) and not (
            decisions.get("rfc_or_adr") is True and decisions.get("guardian_report") is True):
        issues.append("a change under docs/specification/, docs/decisions/ or docs/architecture/ "
                      "needs its RFC or ADR and a guardian's report")
    reserved = decisions.get("owner_reserved")
    if type(reserved) is not bool:
        issues.append("owner_reserved must be true or false")
    if (reserved is True or "outsider" in _authors(evidence)
            or any(p in OWNER_FILES for p in files)) \
            and (decisions.get("owner_approved_sha") != head
                 or decisions.get("owner_approval_recorded") is not True):
        issues.append("an owner-reserved or outsider's change needs the owner's recorded "
                      "approval of exactly this head")
    return issues

def _line8_evidence(evidence: dict, head: str, files: list) -> list[str]:
    code = _section(evidence, "code")
    if type(code.get("is_code")) is not bool:
        return ["is_code must be true or false"]
    if not code["is_code"] and all(p.startswith("docs/") or p.endswith(".md")
                                   or p in ("LICENSE", BOARD_PATH) for p in files):
        return []
    issues = []
    if code.get("expected_results_written_first") is not True:
        issues.append("the handoff does not say which expected results came before the code")
    if code.get("mutation_survivors_argued") is not True:
        issues.append("the handoff has no mutation check with its survivors argued")
    reason = code.get("no_second_computation_reason")
    if code.get("second_computation") is not True and not (isinstance(reason, str)
                                                           and reason.strip()):
        issues.append("the handoff has neither a second computation nor the reason there is none")
    return issues

def _approves(review: dict, evidence: dict, head: str) -> bool:
    """Whether a reviewer's latest review approves the whole head and is not its author's."""
    login, authors = review["login"], _authors(evidence)
    if review["state"] != "APPROVED" or review.get("reviewed_sha") != head \
            or review.get("covers_whole_change") is not True:
        return False
    if login == CHATGPT:  # the parts it supplied need the reviewer agent's approval as well
        return "chatgpt" not in authors or (
            authors != {"chatgpt"} and evidence.get("chatgpt_parts_approved") is True)
    if login == CLAUDE or review.get("confirmed_with_owner") is not True:
        return False  # Claude merges through this gate, and never on its own approval
    if login == OWNER:
        return "owner" not in authors
    return review.get("brought_in_by_owner") is True and review.get("wrote_any_of_change") is False

def _known_login(login: str) -> str:
    """The known login that this one is but for "[bot]" or for upper and lower case; any
    other login as it is."""
    return LOGINS.get(login.lower().removesuffix("[bot]"), login)

def _line9_approval(evidence: dict, head: str, files: list) -> list[str]:
    reviews = evidence.get("formal_reviews")
    if not isinstance(reviews, list) or not all(
            isinstance(r, dict) and isinstance(r.get("login"), str)
            and isinstance(r.get("state"), str) and r["state"] in REVIEW_STATES for r in reviews):
        return ["formal_reviews must list GitHub's reviews, oldest first, with login and state"]
    respelled = sorted({r["login"] for r in reviews if _known_login(r["login"]) != r["login"]})
    if respelled:  # read as a stranger's, a vendor's request for changes would be passed over
        return [f"formal_reviews has a review by {login!r}: take the login from GitHub's REST API, "
                f"which gives {_known_login(login)!r}" for login in respelled]
    if not _authors(evidence):
        return ["the evidence does not name who wrote the change"]
    latest = {r["login"]: r for r in reviews if r["state"] not in ("COMMENTED", "PENDING")}
    issues = [f"the latest review by {login} requests changes" for login, r in latest.items()
              if r["state"] == "CHANGES_REQUESTED"
              and (login in (CHATGPT, CLAUDE, OWNER) or r.get("brought_in_by_owner") is True)]
    if not any(_approves(r, evidence, head) for r in latest.values()):
        issues.append("no formal review that counts approves the whole change at the head")
    return issues

CHECKS = ((1, _line1_verdict), (3, _line3_revision), (4, _line4_ci), (5, _line5_findings),
          (6, _line6_decisions), (8, _line8_evidence), (9, _line9_approval))

def gate_issues(evidence: Any) -> list[dict]:
    """vertex-merge's nine gate lines over the evidence handed in; each issue names
    its line (0: unreadable). None is advice, not proof of anything on GitHub."""
    if not isinstance(evidence, dict):
        return [{"line": 0, "issue": "the evidence must be a JSON object"}]
    head = evidence.get("head_sha")
    if not _is_sha(head):
        return [{"line": 3, "issue": "head_sha must be the pull request's full head SHA"}]
    files = evidence.get("changed_files")
    if not _paths(files):
        return [{"line": 0, "issue": "changed_files must be a non-empty list of repository paths"}]
    issues = [(line, text) for line, check in CHECKS for text in check(evidence, head, files)]
    issues += [(line, text) for line, section, key, needed, text in FLAGS
               if _section(evidence, section).get(key) is not needed]
    return [{"line": line, "issue": text} for line, text in sorted(issues, key=lambda i: i[0])]

# The command --------------------------------------------------------------
NOT_AVAILABLE = [  # what issue #100 asks to measure that this program cannot see
    "time waiting for an agent: board.json records no time at which a task became ready",
    "throughput: needs a before-and-after window of real use", "tokens: none are recorded",
    "stalled pull requests: needs GitHub, which this program does not read"]

def state_path(value: str) -> Path:
    """The store's path, refused inside this repository or any git checkout."""
    path = Path(value).resolve()
    if not path.parent.is_dir():
        raise ValueError("the directory of --state must exist")
    for directory in path.parents:
        if directory == ROOT or (directory / ".git").exists():
            raise ValueError(f"--state must lie outside every git checkout; {directory} is one")
    return path

def _open_store(args: argparse.Namespace) -> Store:
    if args.state is None:
        raise ValueError(f"{args.action} needs --state, a path outside every git checkout")
    previous = os.umask(0o077)  # a new store is readable by its owner only
    try:
        return Store(state_path(args.state))
    finally:
        os.umask(previous)

def _render(value: Any) -> int:
    print(json.dumps(value, sort_keys=True, indent=2))
    return 0

def _board(args: argparse.Namespace) -> Any:
    board = load_json(args.board)
    validate_board(board)
    return board

def _validate(args: argparse.Namespace) -> int:
    by_id = validate_board(load_json(args.board))
    return _render({"board": str(args.board), "validated": len(by_id),
                    "longest_chain": longest_chain(by_id)})

def _plan(args: argparse.Namespace) -> int:
    board = _board(args)
    if args.state is None:
        return _render(plan(board, slots=args.slots))
    with _open_store(args) as store:
        return _render(plan(board, store.claims(), args.slots))

def _claim(args: argparse.Namespace) -> int:
    board = _board(args)
    with _open_store(args) as store:
        token = store.claim(board, args.task, args.worker, head=args.head, base=args.base,
                            ttl=args.ttl)
    return _render({"task": args.task, "claimed": True, "token": token,
                    "note": "keep the token private; the coordinator still dispatches every agent"})

def _event(args: argparse.Namespace) -> int:
    with _open_store(args) as store:
        state = store.transition(args.task, args.token, args.head, args.kind, args.key,
                                 next_head=args.next_head)
    return _render({"task": args.task, "state": state, "head": args.next_head or args.head})

def _recover(args: argparse.Namespace) -> int:
    with _open_store(args) as store:
        return _render({"claims": store.recover(mark=args.mark),
                        "warning": "look at the worktree and GitHub before releasing anything"})

def _release(args: argparse.Namespace) -> int:
    with _open_store(args) as store:
        state = store.release(args.task, args.reason, board=load_json(args.board))
    return _render({"task": args.task, "state": state})

def _status(args: argparse.Namespace) -> int:
    board = _board(args)
    with _open_store(args) as store:
        claims, stats = store.recover(), store.stats()
    advice = plan(board, claims)
    statuses = [item["status"] for item in board["tasks"]]
    return _render({
        "claims": claims, "disagreements": advice["disagreements"], "store": stats,
        "board": {"ready": statuses.count("ready"), "blocked": statuses.count("blocked"),
                  "planned": len(advice["planned"]), "lanes_in_use": advice["lanes"]["in_use"],
                  "awaiting_authorization": len(advice["awaiting_authorization"])},
        "not_available": NOT_AVAILABLE})

def _gate(args: argparse.Namespace) -> int:
    issues = gate_issues(load_json(args.evidence))
    _render({"advice": "BLOCKED" if issues else "CANDIDATE_ONLY", "issues": issues,
             "warning": "advice only, over the evidence given: vertex-merge decides, "
                        "checked against GitHub"})
    return 2 if issues else 0

ACTIONS = {"validate": _validate, "plan": _plan, "claim": _claim, "event": _event,
           "recover": _recover, "release": _release, "status": _status, "gate": _gate}
OPTIONS = {  # action: (option, type, required)
    "plan": [("--slots", int, False)],
    "claim": [("--task", str, True), ("--worker", str, True), ("--head", str, True),
              ("--base", str, True), ("--ttl", int, False)],
    "event": [("--task", str, True), ("--token", str, True), ("--head", str, True),
              ("--kind", str, True), ("--key", str, True), ("--next-head", str, False)],
    "release": [("--task", str, True), ("--reason", str, True)],
    "gate": [("--evidence", Path, True)],
}

def _parser() -> argparse.ArgumentParser:
    parser = argparse.ArgumentParser(
        prog="fastpath", description="Advice for the coordinator: orchestration/FASTPATH.md.")
    parser.add_argument("--board", type=Path, default=BOARD, help="board.json; never written")
    parser.add_argument("--state", help="the SQLite store, outside every git checkout")
    sub = parser.add_subparsers(dest="action", required=True)
    for action in ACTIONS:
        command = sub.add_parser(action)
        for option, kind, required in OPTIONS.get(action, []):
            command.add_argument(option, type=kind, required=required)
    sub.choices["plan"].set_defaults(slots=MAX_LANES)
    sub.choices["claim"].set_defaults(ttl=DEFAULT_TTL)
    sub.choices["recover"].add_argument("--mark", action="store_true")
    return parser

def main(argv: list[str] | None = None) -> int:
    """Runs one action; 0 when it succeeds, 2 when it is refused or the gate is blocked."""
    args = _parser().parse_args(argv)
    try:
        return ACTIONS[args.action](args)
    except (ValueError, OSError, sqlite3.Error) as exc:
        print(f"fastpath: refused: {exc}", file=sys.stderr)
        return 2


if __name__ == "__main__":
    sys.exit(main())
