"""The reference behind the documented command line, used to prove the harness without the tool."""
import argparse
import json
import os
import pickle
import sqlite3
import sys
import time
from pathlib import Path

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import ref2 as R  # noqa: E402

MAGIC = b"REF2STORE\n"
USES_STORE = ("plan", "claim", "event", "recover", "release", "status")


class Refused(Exception):
    pass


def out(obj, code=0):
    print(json.dumps(obj))
    return code


def row(model, t, c, now):
    return {"task": t, "owner": c.worker, "generation": c.gen, "head_sha": c.head, "base_sha": c.base,
            "status": c.state, "failed_rounds": c.rounds, "lease_until": c.until,
            "allowed_paths": c.paths, "lease_expired": c.active and model.ended(c, now)}


def disagreements(model, tasks, found):
    by_id = {t["id"]: t for t in tasks}
    return [{"task": t, "store": model.claims[t].state,
             "board": by_id[t]["status"] if t in by_id else None, "resolution": m} for t, m in found]


def main(argv, root):
    p = argparse.ArgumentParser()
    p.add_argument("--board")
    p.add_argument("--state")
    sub = p.add_subparsers(dest="cmd", required=True)
    for name in ("validate", "plan", "claim", "event", "recover", "release", "status", "gate"):
        s = sub.add_parser(name, allow_abbrev=False)
        for opt in {"plan": ["slots"], "claim": ["task", "worker", "head", "base", "ttl"],
                    "event": ["task", "token", "head", "kind", "key", "next-head"],
                    "release": ["task", "reason"], "gate": ["evidence"]}.get(name, []):
            s.add_argument("--" + opt, type=int if opt in ("slots", "ttl") else str)
        if name == "recover":
            s.add_argument("--mark", action="store_true")
    a = p.parse_args(argv)
    now = time.time()
    if a.cmd == "gate":
        try:
            evidence = json.loads(Path(a.evidence).read_text())
        except Exception:
            raise Refused("evidence")
        must, _ = R.gate(evidence)
        names = R.spelled(evidence) if 9 in must else []
        issues = []
        for n in sorted(must):
            if n == 9 and names:
                issues += [{"line": 9, "issue": "%s is a known login spelled otherwise" % x} for x in names]
            else:
                issues.append({"line": n, "issue": "not met"})
        return out({"advice": "BLOCKED" if must else "CANDIDATE_ONLY",
                    "issues": issues,
                    "warning": "advice"}, 2 if must else 0)
    tasks, board = [], Path(a.board) if a.board else root / "orchestration/tasks/board.json"
    if a.cmd not in ("event", "recover"):
        try:
            tasks = R.load_board(board.read_text(encoding="utf-8", errors="surrogatepass"))
        except (ValueError, RecursionError, OSError) as e:
            raise Refused("board")
    if a.cmd == "validate":
        depth = {}
        while len(depth) < len(tasks):
            for t in tasks:
                if all(d in depth for d in t["depends_on"]):
                    depth[t["id"]] = 1 + max((depth[d] for d in t["depends_on"]), default=0)
        return out({"board": str(board), "validated": len(tasks), "longest_chain": max(depth.values(), default=0)})
    model, state = R.Model(), None
    if a.state and a.cmd in USES_STORE:
        state = Path(a.state).absolute()
        if not state.parent.is_dir() or state.is_relative_to(root) \
                or any((d / ".git").exists() for d in state.parents):
            raise Refused("state path")
        data = state.read_bytes() if state.exists() else b""
        if data.startswith(MAGIC):
            model.__dict__.update(pickle.loads(data[len(MAGIC):]))
        elif data:
            try:
                db = sqlite3.connect(state.as_uri() + "?mode=ro", uri=True)
                empty = db.execute("pragma user_version").fetchone()[0] == 0 \
                    and not db.execute("select 1 from sqlite_master").fetchall()
                db.close()
            except sqlite3.DatabaseError:
                empty = False
            if not empty:
                raise Refused("not a store")
    elif a.cmd != "plan":
        raise Refused("needs --state")

    def save():
        old = os.umask(0o077)
        state.write_bytes(MAGIC + pickle.dumps(model.__dict__))
        os.umask(old)

    if state and not (state.exists() and state.read_bytes().startswith(MAGIC)):
        save()
    if a.cmd == "plan":
        slots = 3 if a.slots is None else a.slots
        if slots not in (1, 2, 3):
            raise Refused("slots")
        r = model.plan(tasks, now, slots)
        hold, _ = model.holding(tasks, now)
        by_id = {t["id"]: t for t in tasks}
        return out({
            "mode": "advice", "lanes": {"limit": slots, "in_use": len(hold), "free": max(0, slots - len(hold))},
            "held": [{"task": t, "board_status": by_id[t]["status"] if t in by_id else None,
                      "allowed_paths": sorted(set(v[1] + v[2])), "by": "board" if v[0] == "open" else "store"}
                     for t, v in hold.items()],
            "planned": [{"task": t, "title": by_id[t]["title"], "allowed_paths": by_id[t]["allowed_paths"],
                         "primary": by_id[t]["proposed_primary"], "reviewer": by_id[t]["proposed_reviewer"]}
                        for t in r["planned"]],
            "queued": [{"task": t, "reason": w if isinstance(w, str) else "%s %s" % w}
                       for t, w in r["queued"].items()],
            "awaiting_authorization": [{"task": t, "status": by_id[t]["status"], "blocker": b,
                                        "allowed_paths": by_id[t]["allowed_paths"]}
                                       for t, b in r["awaiting"].items()],
            "disagreements": disagreements(model, tasks, r["disagreements"])})
    if a.cmd == "claim":
        ttl = 600 if a.ttl is None else a.ttl
        if model.may_claim(tasks, a.task, now, a.worker, a.head, a.base, ttl) == R.REFUSED:
            raise Refused("claim")
        token = os.urandom(16).hex()
        model.claim(tasks, a.task, now, token, a.head, ttl, a.base, a.worker)
        save()
        return out({"task": a.task, "claimed": True, "token": token, "note": "keep it"})
    if a.cmd == "event":
        if a.kind not in R.KINDS:
            raise Refused("kind")
        verdict, after = model.event(a.task, a.token, a.head, a.kind, a.key, a.next_head, now)
        if verdict == R.REFUSED:
            save()
            raise Refused("event")
        save()
        return out({"task": a.task, "state": after[0], "head": after[1]})
    if a.cmd == "recover":
        model.recover(now, a.mark)
        save()
        return out({"claims": [row(model, t, c, now) for t, c in model.claims.items()], "warning": "look first"})
    if a.cmd == "release":
        if model.release(tasks, a.task, a.reason) == R.REFUSED:
            raise Refused("release")
        save()
        return out({"task": a.task, "state": "released"})
    by_status = {}
    for c in model.claims.values():
        by_status[c.state] = by_status.get(c.state, 0) + 1
    r = model.plan(tasks, now)
    return out({"claims": [row(model, t, c, now) for t, c in model.claims.items()],
                "disagreements": disagreements(model, tasks, r["disagreements"]),
                "not_available": ["tokens"],
                "store": {"claims_by_status": by_status, "events_by_kind": model.entries,
                          "failed_rounds": {t: {"tests": v[0], "review": v[1]} for t, v in model.failed.items()}},
                "board": {"lanes_in_use": len(model.holding(tasks, now)[0]), "ready": 0, "blocked": 0,
                          "planned": 0, "awaiting_authorization": 0}})


if __name__ == "__main__":
    try:
        sys.exit(main(sys.argv[1:], Path(__file__).resolve().parents[1]))
    except Refused as e:
        print("fastpath: refused: %s" % e, file=sys.stderr)
        sys.exit(2)
