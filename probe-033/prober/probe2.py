"""The second computation of VTX-033: compare fastpath.py, through its command line, with ref2.py.

  python3 -I probe2.py FASTPATH_PY CHECK_BOARD_PY OUTDIR [--seconds N] [--self-check]

Exit 0: no disagreement (--self-check: every planted fault flagged). 1: a disagreement.
2: it could not run. Writes only under OUTDIR; no network; standard library only."""
import argparse
import collections
import contextlib  # noqa: F401  (preloaded for the forked tool)
import hashlib
import io
import json
import multiprocessing
import os
import pathlib
import random
import re
import secrets  # noqa: F401
import shutil
import sqlite3
import subprocess
import sys
import time
import traceback

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
sys.dont_write_bytecode = True
import gen2 as G  # noqa: E402
import ref2 as R  # noqa: E402

T0 = 1_000_000
BASE = "c" * 40
FAULTS = ["lease_end_strict", "live_board_paths_only", "ended_ready_board_only", "key_per_task",
          "key_per_claim", "epoch_kept", "release_any_status", "overlap_textual", "parked_release_resets",
          "parked_holds_anyway", "replay_after_release", "no_renewal",
          # rules the manual decides since d56c446
          "claim_follows_plan_order", "parked_accepts_events", "refused_spends_key", "renew_by_default_length",
          "next_head_may_be_current", "next_head_with_any_event", "short_sha_accepted", "uppercase_sha_accepted",
          "key_may_hold_space", "key_may_hold_c1", "key_ascii_only", "replay_gives_current_head",
          "open_by_stored_named_as_claim", "options_accepted_anywhere", "empty_file_refused",
          "gate_skipped_passes", "gate_dismissed_ignored", "gate_other_head_approves", "gate_mixed_needs_no_parts",
          "gate_lists_every_issue", "gate_uppercase_head", "gate_any_path", "gate_empty_inventory_passes",
          "gate_doubled_job_passes", "gate_empty_later_holds", "gate_objects_read_always",
          "gate_whole_skill_governed", "gate_is_code_ignored", "gate_any_is_code", "gate_truthy_second",
          "gate_blank_reason",
          # a known login spelled otherwise (ca97527)
          "gate_spelling_is_a_stranger", "gate_spelling_ignores_bot_suffix",
          "gate_spelling_only_of_decisive_states", "gate_longer_name_is_a_spelling",
          "gate_one_issue_per_review", "gate_spelling_keeps_other_issues"]
CLAIM_FIELDS = "task owner generation head_sha base_sha status failed_rounds lease_until allowed_paths lease_expired"
_CODE = {}


class Box:
    """A sandbox checkout with its own copy of the tool, its board and its store."""

    def __init__(self, root, tool, check):
        self.root = pathlib.Path(root)
        shutil.rmtree(self.root, ignore_errors=True)
        orch = self.root / "repo/orchestration"
        (orch / "tasks").mkdir(parents=True)
        (self.root / "state").mkdir()
        # the board is found beside the program, not in the current directory: a decoy lies there
        (self.root / "elsewhere/orchestration/tasks").mkdir(parents=True)
        (self.root / "elsewhere/orchestration/tasks/board.json").write_text("{")
        self.alt = self.root / "alt-board.json"
        self.bad = self.root / "bad-board.json"
        self.bad.write_text("{")
        self.tool = orch / "fastpath.py"
        shutil.copyfile(tool, self.tool)
        shutil.copyfile(check, orch / "check_board.py")
        for name in ("ref2.py",):
            if pathlib.Path(tool).name == "refcli.py":
                shutil.copyfile(os.path.join(HERE, name), orch / name)
        self.board = orch / "tasks/board.json"
        self.state = self.root / "state/s.sqlite"
        self.n = 0

    def put_board(self, text, flag=False):
        """The board in force: beside the program, or a file for --board with rubbish beside it."""
        self.text, self.flag = text, flag
        self.board.write_text("{" if flag else text, encoding="utf-8", errors="surrogatepass")
        self.alt.write_text(text if flag else "{", encoding="utf-8", errors="surrogatepass")

    def clear(self):
        for p in (self.root / "state").iterdir():
            p.unlink()

    def run(self, args, now, script=None):
        """Fork and run the script as __main__ with the wall clock fixed at `now`."""
        script = str(script or self.tool)
        if script not in _CODE:
            _CODE[script] = compile(pathlib.Path(script).read_bytes(), script, "exec")
        self.n += 1
        out, err = self.root / "out", self.root / "err"
        sys.stdout.flush()
        pid = os.fork()
        if pid == 0:
            rc = 70
            try:
                for fd, path in ((1, out), (2, err)):
                    f = os.open(path, os.O_WRONLY | os.O_CREAT | os.O_TRUNC, 0o600)
                    os.dup2(f, fd)
                sys.stdout = io.TextIOWrapper(io.FileIO(1, "w", closefd=False), encoding="utf-8")
                sys.stderr = io.TextIOWrapper(io.FileIO(2, "w", closefd=False), encoding="utf-8",
                                              errors="backslashreplace")
                if now is not None:
                    time.time = lambda: now
                    time.time_ns = lambda: int(now * 1e9)
                os.chdir(self.root / "elsewhere")
                sys.argv = [script] + args
                sys.path[0] = os.path.dirname(script)
                try:
                    exec(_CODE[script], {"__name__": "__main__", "__file__": script, "__builtins__": __builtins__})
                    rc = 0
                except SystemExit as e:
                    rc = e.code if isinstance(e.code, int) else (0 if e.code is None else 1)
                except BaseException:
                    traceback.print_exc()
                    rc = 1
                sys.stdout.flush()
                sys.stderr.flush()
            finally:
                os._exit(rc)
        deadline = time.monotonic() + 60
        while True:
            done, status = os.waitpid(pid, os.WNOHANG)
            if done:
                break
            if time.monotonic() > deadline:
                os.kill(pid, 9)
                _, status = os.waitpid(pid, 0)
                break
            time.sleep(0.0003)
        rc = os.waitstatus_to_exitcode(status)
        return rc, out.read_text(errors="replace"), err.read_text(errors="replace")


def js(text):
    try:
        return json.loads(text)
    except Exception:
        return None


class Diff(Exception):
    pass


def expect_form(rc, out, err):
    """0 with one JSON object, or 2 with nothing on stdout and one refusal line on stderr."""
    if "Traceback" in out + err or rc not in (0, 2):
        raise Diff("crash: exit %d %s" % (rc, (err or out).strip()[-300:]))
    if rc == 0:
        if not isinstance(js(out), dict):
            raise Diff("success does not print one JSON object: %r" % out[:200])
        return
    if out.strip():
        raise Diff("a refusal prints on standard output: %r" % out[:200])
    lines = err.splitlines()
    if len(lines) != 1 or not lines[0].startswith("fastpath: refused:"):
        raise Diff("refusal is not one 'fastpath: refused:' line: %r" % err[:200])


def expect_usage(rc, out, err):
    if rc != 2 or out.strip() or "Traceback" in err or len(err.splitlines()) < 2:
        raise Diff("an option of another command: not exit 2 with a usage message of several lines: %d %r"
                   % (rc, (out + err)[:200]))


def fields(obj, names, where):
    if not isinstance(obj, dict) or set(obj) != set(names.split()):
        raise Diff("%s: fields %s, the manual names %s" % (
            where, sorted(obj) if isinstance(obj, dict) else type(obj).__name__, sorted(names.split())))
    return obj


def longest_chain(tasks):
    by_id, depth = {t["id"]: t for t in tasks}, {}
    for root in by_id:
        stack = [root]
        while stack:
            todo = [d for d in by_id[stack[-1]]["depends_on"] if d not in depth]
            if todo:
                stack += todo
            else:
                k = stack.pop()
                depth[k] = 1 + max((depth[d] for d in by_id[k]["depends_on"]), default=0)
    return max(depth.values(), default=0)


def tid_of(x):
    return x["task"] if isinstance(x, dict) else x


# ---------------------------------------------------------------- one sequence

class Run:
    def __init__(self, box, faults, count):
        self.box, self.count, self.faults = box, count, frozenset(faults)
        self.m = R.Model(faults)
        box.clear()
        self.tokens = {}     # (task, gen) -> token
        self.history = []    # accepted events
        self.refused = []    # events that were refused: their keys stay free
        self.epoch = collections.Counter()
        self.marks = 0       # recover --mark runs that parked something

    def invoke(self, args, now, state=True, board=None):
        pre = []
        if board is None and self.box.flag:
            board = self.box.alt
        if board is not None:
            pre += ["--board", str(board)]
        if state:
            pre += ["--state", str(self.box.state)]
        rc, out, err = self.box.run(pre + args, now)
        self.count["commands"] += 1
        return rc, out, err

    def cli(self, args, now, state=True, board=None):
        rc, out, err = self.invoke(args, now, state, board)
        expect_form(rc, out, err)
        if args[0] != "claim" and any(t in out + err for t in self.tokens.values()):
            raise Diff("a claim token is printed by " + args[0])
        self.boards_unwritten(args[0])
        return rc, js(out) if rc == 0 else None, err.strip()

    def boards_unwritten(self, command):
        here, there = (self.box.alt, self.box.board) if self.box.flag else (self.box.board, self.box.alt)
        read = lambda p: p.read_text(encoding="utf-8", errors="surrogatepass")
        if read(here) != self.box.text or read(there) != "{":
            raise Diff("a board file was written by " + command)

    def agree(self, what, verdict, rc, msg):
        if (rc == 0) != (verdict != R.REFUSED):
            raise Diff("%s: the tool %s, the manual %s [%s]" % (
                what, "accepts" if rc == 0 else "refuses", "refuses" if verdict == R.REFUSED else "accepts",
                msg[:160] if rc else ""))
        return rc == 0

    def step(self, op):
        self.box.put_board(op["board"], op.get("flag", False))
        tasks = R.load_board(op["board"])
        now, kind = op["now"], op["op"]
        if kind == "claim":
            self.claim(op, tasks, now)
        elif kind == "event":
            self.event(op, tasks, now)
        elif kind == "recover":
            self.recover(op, tasks, now)
        elif kind == "release":
            tid = op["task"]
            c = self.m.claims.get(tid)
            before = c.state if c else "no claim"
            status = next((t["status"] for t in tasks if t["id"] == tid), "missing")
            verdict = self.m.release(tasks, tid, op["reason"])
            rc, d, msg = self.cli(["release", "--task", tid, "--reason=" + op["reason"]], now)
            ok = self.agree("release from %s with board %s" % (before, status), verdict, rc, msg)
            self.count["release from %s, board %s: %s" % (before, status, "accepted" if ok else "refused")] += 1
            if ok:
                if d != {"task": tid, "state": "released"}:
                    raise Diff("release prints %r" % d)
                if before == "blocked":
                    self.epoch[tid] += 1
        elif kind == "plan":
            self.plan(tasks, now, op["slots"], op.get("stateless"))
            return
        elif kind == "usage":
            self.usage(op, now)
        elif kind == "badboard":
            args = {"plan": ["plan"], "status": ["status"], "validate": ["validate"],
                    "release": ["release", "--task", op["task"], "--reason", "checked"],
                    "claim": ["claim", "--task", op["task"], "--worker", "w", "--head", G.HEADS[0],
                              "--base", BASE]}[op["command"]]
            rc, d, msg = self.cli(args, now, board=self.box.bad)
            self.agree(op["command"] + " with a board that is refused", R.REFUSED, rc, msg)
            self.count["new| refused board: %s" % op["command"]] += 1
        self.status(tasks, now)
        self.plan(tasks, now, None, False)

    def claim(self, op, tasks, now):
        tid = op["task"]
        ttl = op["ttl"] if op["ttl"] is not None else 600
        in_order = tid in self.m.plan(tasks, now)["planned"]
        ready = any(t["id"] == tid and t["status"] == "ready" for t in tasks)
        verdict = self.m.may_claim(tasks, tid, now, op["worker"], op["head"], op["base"], ttl)
        args = ["claim", "--task", tid, "--worker", op["worker"], "--head", op["head"], "--base", op["base"]]
        if op["ttl"] is not None:
            args += ["--ttl=%d" % op["ttl"]]
        rc, d, msg = self.cli(args, now)
        what = "claim"
        for label, sha in (("head", op["head"]), ("base", op["base"])):
            if sha not in G.HEADS and sha != BASE:
                what += " with %s %s" % (label, G.sha_label(sha))
                self.count["new| claim with a %s that is %s" % (label, G.sha_label(sha))] += 1
        ok = self.agree(what + ("" if in_order else " (not in the plan's list)"), verdict, rc, msg)
        self.count["claim " + ("accepted" if ok else "refused")] += 1
        if ready and not in_order:
            self.count["new| claim of a ready task out of the plan's order: %s" % ("accepted" if ok else "refused")] += 1
        if not ok:
            return
        fields(d, "task claimed token note", "claim")
        if d["task"] != tid or d["claimed"] is not True or not isinstance(d["token"], str):
            raise Diff("claim prints %r" % d)
        c = self.m.claim(tasks, tid, now, d["token"], op["head"], ttl, op["base"], op["worker"])
        self.tokens[(tid, c.gen)] = d["token"]
        self.count["claim of generation %s" % min(c.gen, 3)] += 1

    def event(self, op, tasks, now):
        tid = op["task"]
        token = self.tokens.get(tuple(op["tok"]), "0" * 32) if op["tok"] else "f" * 32
        c = self.m.claims.get(tid)
        args = ["event", "--task", tid, "--token", token, "--head", op["head"], "--kind", op["kind"],
                "--key=" + op["key"]]
        if op["next"] is not None:
            args.append("--next-head=" + op["next"])
        labels = self.reuse_labels(op, c, token, now)
        current = c is not None and c.token == token and c.state != "released"
        before = c.state if c else "no claim"
        ended = c is not None and self.m.ended(c, now)
        again = next((r for r in self.refused if r["key"] == op["key"]), None)
        fresh = not any(h["key"] == op["key"] for h in self.history)
        verdict, after = self.m.event(tid, token, op["head"], op["kind"], op["key"], op["next"], now)
        unread = self.box.bad if op.get("unread") else None
        rc, d, msg = self.cli(args, now, board=unread)
        what = "event %s in %s%s" % (op["kind"], before, ", lease ended" if ended else "")
        if labels:
            what += " (key used before: %s)" % labels
        if again:
            what += " (key of a refused event)"
        if op.get("note"):
            what += " (%s)" % op["note"]
        ok = self.agree(what, verdict, rc, msg)
        outcome = "refused" if not ok else "replay" if verdict == "replay" else "accepted"
        self.count["event %s: %s" % (op["kind"], outcome)] += 1
        self.count["event in %s%s: %s" % (before, ", lease ended" if ended else "", outcome)] += 1
        if labels:
            self.count["key again | %s | %s" % (labels, outcome)] += 1
        if op.get("note"):
            self.count["new| %s: %s" % (op["note"], outcome)] += 1
        if current and not ended and fresh and op["kind"] in ("new_revision", "reconcile_required", "renew"):
            self.count["new| %s on a claim in %s: %s" % (op["kind"], before, outcome)] += 1
        if again:
            same = all(op[k] == again[k] for k in ("task", "kind", "head", "next"))
            self.count["new| key of a refused event sent again with %s event: %s"
                       % ("the same" if same else "another", outcome)] += 1
        if not ok:
            if fresh and current and op["key"]:
                self.refused.append({k: op[k] for k in ("key", "task", "kind", "head", "next")})
            return
        fields(d, "task state head", "event")
        if (d["task"], d["state"], d["head"]) != (tid, after[0], after[1]):
            raise Diff("%s: prints state %r head %r, the manual %r" % (what, d["state"], d["head"], after))
        if verdict != "replay":
            c = self.m.claims[tid]
            self.count["new| lease renewed by the claim's %s length %d" % (
                "default" if c.ttl == 600 else "own", c.ttl)] += 1
            self.history.append({"task": tid, "gen": c.gen, "kind": op["kind"], "head": op["head"],
                                 "next": op["next"], "key": op["key"], "epoch": self.epoch[tid]})

    def recover(self, op, tasks, now):
        args = ["recover"] + (["--mark"] if op["mark"] else [])
        rc, d, msg = self.cli(args, now, board=self.box.bad if op.get("unread") else None)
        self.agree("recover", R.OK, rc, msg)
        parked = self.m.entries.get("recovery_required", 0)
        self.m.recover(now, op["mark"])
        self.marks += self.m.entries.get("recovery_required", 0) > parked
        self.count["recover" + (" --mark" if op["mark"] else "")] += 1
        fields(d, "claims warning", "recover")
        self.claim_rows("recover", d["claims"], now)

    def usage(self, op, now):
        tid = op["task"]
        c = self.m.claims.get(tid)
        token = c.token if c else "0" * 32
        head = c.head if c else G.HEADS[0]
        base = {"validate": [], "plan": [], "status": [], "recover": ["--mark"],
                "claim": ["--task", tid, "--worker", "w", "--head", head, "--base", BASE],
                "event": ["--task", tid, "--token", token, "--head", head, "--kind", "renew", "--key", "usage"],
                "release": ["--task", tid, "--reason", "checked"]}[op["command"]]
        rc, out, err = self.invoke([op["command"]] + base + [op["option"], op["value"]], now)
        self.count["new| %s given to %s" % (op["option"], op["command"])] += 1
        if "options_accepted_anywhere" in self.faults:
            if rc != 0:
                raise Diff("%s %s is refused (fault)" % (op["command"], op["option"]))
        else:
            expect_usage(rc, out, err)
        self.boards_unwritten(op["command"])

    def reuse_labels(self, op, c, token, now):
        h = next((h for h in self.history if h["key"] == op["key"]), None)
        if h is None:
            return ""
        tid = op["task"]
        if tid != h["task"]:
            who = "another task"
        elif c is None or c.token != token:
            old = token == self.tokens.get((tid, h["gen"]))
            who = "same task, the old claim's token" if old else "same task, a wrong token"
        elif c.gen == h["gen"]:
            who = "same claim"
        else:
            who = "later claim, " + ("same epoch" if self.epoch[tid] == h["epoch"] else "new epoch")
        same = [n for n, k in (("kind", "kind"), ("head", "head"), ("next head", "next")) if op[k] != h[k]]
        what = "same event" if not same else "other " + "+".join(same)
        now_is = ""
        if who == "same claim":
            now_is = ", " + ("released" if c.state == "released" else "blocked" if c.state == "blocked" else
                             "parked" if c.state == "needs_reconcile" else
                             "lease ended" if self.m.ended(c, now) else
                             "after a new head" if c.head != h["head"] else "live")
        return "%s, %s%s" % (who, what, now_is)

    def plan(self, tasks, now, slots, stateless):
        args = ["plan"] + (["--slots=%d" % slots] if slots is not None else [])
        rc, d, msg = self.cli(args, now, state=not stateless)
        if slots not in (None, 1, 2, 3):
            self.agree("plan --slots %s" % slots, R.REFUSED, rc, msg)
            self.count["plan refused for its slots"] += 1
            return
        self.agree("plan", R.OK, rc, msg)
        m = R.Model(self.m.faults) if stateless else self.m
        limit = slots if slots is not None else 3
        ref = m.plan(tasks, now, limit)
        hold, _ = m.holding(tasks, now)
        by_id = {t["id"]: t for t in tasks}
        self.count["plan"] += 1
        self.cover(m, tasks, now, hold, ref)
        fields(d, "mode lanes held planned queued awaiting_authorization disagreements", "plan")
        if d["mode"] != "advice":
            raise Diff("plan: mode %r" % d["mode"])
        lanes = fields(d["lanes"], "limit in_use free", "plan lanes")
        # what in_use counts is not said: the lanes held, with or without those just planned
        if lanes["limit"] != limit or lanes["in_use"] not in (len(hold), len(hold) + len(ref["planned"])) \
                or lanes["free"] not in (limit - lanes["in_use"], max(0, limit - lanes["in_use"])):
            raise Diff("plan: lanes %s with %d held, %d planned, limit %d" % (lanes, len(hold),
                                                                           len(ref["planned"]), limit))
        planned = [fields(x, "task title allowed_paths primary reviewer", "planned entry") for x in d["planned"]]
        if [x["task"] for x in planned] != ref["planned"]:
            raise Diff("plan: planned %s, the manual %s" % ([x["task"] for x in planned], ref["planned"]))
        for x in planned:
            t = by_id[x["task"]]
            want = {"task": t["id"], "title": t["title"], "allowed_paths": t["allowed_paths"],
                    "primary": t["proposed_primary"], "reviewer": t["proposed_reviewer"]}
            if x != want:
                raise Diff("plan: planned entry %s, the board %s" % (x, want))
        queued = {x["task"]: x for x in (fields(x, "task reason", "queued entry") for x in d["queued"])}
        if sorted(x["task"] for x in d["queued"]) != sorted(ref["queued"]):
            raise Diff("plan: queued %s, the manual %s" % (sorted(queued), sorted(ref["queued"])))
        ids = {t["id"] for t in tasks} | set(self.m.claims)
        for tid, entry in queued.items():
            want, got = ref["queued"][tid], entry["reason"]
            if isinstance(want, str):
                if got != want:
                    raise Diff("plan: reason of a queued task is %r, the manual says %r" % (got, want))
                self.count["queued: " + want] += 1
            else:
                prefix, name = want
                named = {i for i in ids if re.search(r"(?<![\w/])%s(?![\w/])" % re.escape(i), str(got)[len(prefix):])}
                if not str(got).startswith(prefix) or named != {name}:
                    raise Diff("plan: reason of a queued task is %r, the manual says overlap with %s" % (got, name))
                self.count["queued: " + prefix] += 1
                if hold.get(name, [None])[0] == "open" and hold[name][2] \
                        and not R.overlap(by_id[tid]["allowed_paths"], hold[name][1]):
                    self.count["new| overlap names an open task met through its claim's stored paths only"] += 1
        awaiting = [fields(x, "task status blocker allowed_paths", "awaiting entry")
                    for x in d["awaiting_authorization"]]
        want = [{"task": k, "status": by_id[k]["status"], "blocker": v, "allowed_paths": by_id[k]["allowed_paths"]}
                for k, v in ref["awaiting"].items()]
        key = lambda x: x["task"]
        if json.dumps(sorted(awaiting, key=key), sort_keys=True) != json.dumps(sorted(want, key=key), sort_keys=True):
            raise Diff("plan: awaiting_authorization %s, the manual %s" % (awaiting, want))
        self.compare_disagreements("plan", d["disagreements"], m, tasks, ref["disagreements"])
        held = [fields(x, "task board_status allowed_paths by", "held entry") for x in d["held"]]
        if sorted(x["task"] for x in held) != sorted(hold):
            raise Diff("plan: held %s, the manual %s" % (sorted(x["task"] for x in held), sorted(hold)))
        for x in held:
            group, bp, sp = hold[x["task"]]
            self.count["plan: held entries compared"] += 1
            want = (by_id[x["task"]]["status"] if x["task"] in by_id else None,
                    "board" if group == "open" else "store")
            if (x["board_status"], x["by"]) != want:
                raise Diff("plan: held entry board_status, by are %s, the manual %s" % (
                    (x["board_status"], x["by"]), want))
            if set(x["allowed_paths"]) != set(bp) | set(sp):
                raise Diff("plan: held paths %s, the manual %s" % (sorted(x["allowed_paths"]),
                                                                  sorted(set(bp) | set(sp))))

    def cover(self, m, tasks, now, hold, ref):
        """Count the cases of 'which paths a claim holds', and the candidates that decide them."""
        by_id = {t["id"]: t for t in tasks}
        for tid, c in m.claims.items():
            t = by_id.get(tid)
            status = "missing" if not t else "open" if t["status"] in R.OPEN else t["status"]
            life = c.state if c.state in ("blocked", "released") else \
                ("lease ended" if m.ended(c, now) else "live") + (", parked" if c.state == "needs_reconcile" else "")
            changed = bool(t) and set(t["allowed_paths"]) != set(c.paths)
            self.count["paths | %s | board %s | paths %s" % (life, status, "changed" if changed else "same")] += 1
            if t and changed and c.state != "released":
                for u in tasks:
                    if u["status"] != "ready" or u["id"] in hold or u["id"] == tid or u.get("blocker") is not None:
                        continue
                    a = R.overlap(u["allowed_paths"], c.paths)
                    b = R.overlap(u["allowed_paths"], t["allowed_paths"])
                    if a != b and u["id"] in (set(ref["planned"]) | set(ref["queued"])):
                        self.count["paths probe | a ready task meets the %s paths only | %s, board %s"
                                   % ("stored" if a else "board's", life, status)] += 1

    def compare_disagreements(self, where, got, m, tasks, want):
        status = {t["id"]: t["status"] for t in tasks}
        rows = [fields(x, "task store board resolution", where + " disagreement") for x in got]
        seen = sorted((x["task"], x["store"], str(x["board"]), x["resolution"]) for x in rows)
        mine = sorted((t, m.claims[t].state, str(status.get(t)), msg) for t, msg in want)
        if seen != mine:
            raise Diff("%s: disagreements %s, the manual %s" % (where, seen, mine))
        for x in mine:
            self.count["disagreement: " + x[3][:40]] += 1

    def claim_rows(self, where, rows, now):
        rows = [fields(x, CLAIM_FIELDS, where + " claim") for x in rows]
        # whether released claims are listed is not said
        got = {x["task"]: x for x in rows if x["status"] != "released"}
        if len(got) != sum(x["status"] != "released" for x in rows):
            raise Diff(where + ": a task has two claims that are not released")
        mine = {t: c for t, c in self.m.claims.items() if c.state != "released"}
        if set(got) != set(mine):
            raise Diff("%s: claims of %s, the manual %s" % (where, sorted(got), sorted(mine)))
        for tid, c in mine.items():
            want = {"status": c.state, "head_sha": c.head, "base_sha": c.base, "failed_rounds": c.rounds,
                    "generation": c.gen, "lease_expired": c.active and self.m.ended(c, now),
                    "lease_until": c.until, "allowed_paths": c.paths}
            for k, v in want.items():
                a = got[tid][k]
                if k == "lease_until" and c.state == "blocked":
                    continue
                if (sorted(a) != sorted(v)) if k == "allowed_paths" else a != v:
                    raise Diff("%s: %s is %r, the manual %r (state %s)" % (where, k, a, v, c.state))

    def status(self, tasks, now):
        rc, d, msg = self.cli(["status"], now)
        self.agree("status", R.OK, rc, msg)
        fields(d, "claims disagreements not_available store board", "status")
        self.claim_rows("status", d["claims"], now)
        store = fields(d["store"], "claims_by_status events_by_kind failed_rounds", "status store")
        fields(d["board"], "lanes_in_use ready blocked planned awaiting_authorization", "status board")
        if not all(type(v) is int for v in d["board"].values()) or not isinstance(d["not_available"], (list, dict)):
            raise Diff("status: board or not_available has another shape: %s" % json.dumps(d["board"]))
        states = collections.Counter(c.state for c in self.m.claims.values() if c.state != "released")
        got = {k: v for k, v in store["claims_by_status"].items() if v and k != "released"}
        if got != dict(states):
            raise Diff("status: claims_by_status %s, the manual %s" % (got, dict(states)))
        by_kind = store["events_by_kind"]
        for k in set(by_kind) | set(self.m.entries):
            a, b = by_kind.get(k, 0), self.m.entries.get(k, 0)
            # how many entries a marking recover writes is not said: one a claim, or one a run
            if a != b and not (k == "recovery_required" and a == self.marks):
                raise Diff("status: %s entries of kind %s, the manual %s" % (a, k, b))
        got = {t: fields(v, "tests review", "status failed_rounds") for t, v in store["failed_rounds"].items()}
        got = {t: [v["tests"], v["review"]] for t, v in got.items() if v["tests"] or v["review"]}
        if got != self.m.failed:
            raise Diff("status: failed rounds per task %s, the manual %s" % (got, self.m.failed))
        self.compare_disagreements("status", d["disagreements"], self.m, tasks,
                                   self.m.plan(tasks, now)["disagreements"])


def generate(rng, run, nops):
    """Yield ops one by one, steered by the reference's state."""
    m = run.m
    tasks = G.new_tasks(rng)
    now = float(T0)
    keyn = [0]

    def fresh():
        keyn[0] += 1
        return "k%d" % keyn[0]

    def op(name, **more):
        return dict(more, op=name, now=now, board=G.board_text(tasks), flag=rng.random() < 0.15,
                    unread=rng.random() < 0.1)

    def ev(tid, kind, key=None, head=None, nxt="auto", tok="cur", note=None):
        c = m.claims.get(tid)
        if tok == "cur":
            tok = [tid, c.gen] if c else None
        head = head or (c.head if c else G.HEADS[0])
        if nxt == "auto":
            nxt = rng.choice([h for h in G.HEADS if h != head]) if kind == "new_revision" else None
        return op("event", task=tid, kind=kind, key=key if key is not None else fresh(), head=head,
                  next=nxt, tok=tok, note=note)

    def claim(tid, head=None):
        return op("claim", task=tid, head=head or rng.choice(G.HEADS), base=BASE, worker="w",
                  ttl=rng.choice([None, None, None, 1, 2, 10, 60, 600, 3600, 86400]))

    def ready_tasks():
        return [t["id"] for t in tasks if t["status"] == "ready" and t.get("blocker") is None
                and (t["id"] not in m.claims or m.claims[t["id"]].state == "released")]

    def script():
        """Claim, two failed rounds or a parking, old keys, release, claim again."""
        ready = ready_tasks()
        if not ready:
            return
        tid = rng.choice(ready)
        head = rng.choice(G.HEADS)
        yield claim(tid, head)
        if tid not in m.claims or m.claims[tid].state == "released":
            return
        other = rng.choice([h for h in G.HEADS if h != head])
        r = rng.random()
        if r < 0.6:
            yield ev(tid, rng.choice(["tests_failed", "tests_started"]))
            yield ev(tid, "tests_failed")
            yield ev(tid, "new_revision", nxt=other)
            if rng.random() < 0.5:
                yield ev(tid, "tests_passed")
                yield ev(tid, "review_changes_requested")
            else:
                yield ev(tid, "tests_failed")
        else:
            if rng.random() < 0.6:
                yield ev(tid, "tests_failed")
            # a refused event, then its key again once it would be taken
            key = fresh()
            yield ev(tid, "review_approved_reported", key)
            yield ev(tid, rng.choice(["renew", "review_approved_reported", "tests_passed"]), key)
            yield ev(tid, "reconcile_required")
            for kind in rng.sample(["new_revision", "reconcile_required", "renew", "tests_started"], 2):
                yield ev(tid, kind)
        mine = [h for h in run.history if h["task"] == tid]
        for h in rng.sample(mine, min(2, len(mine))):
            yield ev(tid, h["kind"], h["key"], h["head"], h["next"])
        if rng.random() < 0.4:
            return        # the claim stays blocked or parked
        old = m.claims[tid].gen
        yield op("release", task=tid, reason="checked")
        for h in rng.sample(mine, min(1, len(mine))):
            yield ev(tid, h["kind"], h["key"], h["head"], h["next"], tok=[tid, old])
        yield claim(tid, head)
        for h in rng.sample(mine, min(2, len(mine))):
            yield ev(tid, h["kind"], h["key"], h["head"], h["next"])
            yield ev(tid, h["kind"], h["key"], h["head"], h["next"], tok=[tid, old])
        yield ev(tid, "tests_failed")
        yield ev(tid, "new_revision")
        yield ev(tid, "tests_failed")

    def walk():
        """A fresh claim taken to a chosen working state; the three kinds there and once parked."""
        nonlocal now
        ready = ready_tasks()
        if not ready:
            return
        tid = rng.choice(ready)
        head = rng.choice(G.HEADS)
        o = claim(tid, head)
        o["ttl"] = rng.choice([None, 60, 3600])
        yield o
        if tid not in m.claims or m.claims[tid].state != "leased":
            return
        for _ in range(3):                    # good and bad keys on a claim that takes events
            label, key = G.odd_key(rng, fresh())
            yield ev(tid, "renew", key, note="key with " + label)
        later = fresh()
        yield ev(tid, "review_approved_reported", later)          # refused here: the key stays free
        state = rng.choice(["leased", "testing", "rework", "review", "verification"])
        path = {"leased": [], "testing": ["tests_started"], "rework": ["tests_failed"],
                "review": ["tests_passed"], "verification": ["tests_passed", "review_approved_reported"]}[state]
        for kind in path:
            if kind == "review_approved_reported":
                now += rng.choice([0, 1, 30])
                yield ev(tid, kind, later, note="a refused event sent again once it can be taken")
            else:
                yield ev(tid, kind)
        now += rng.choice([0, 1, 7, 30])
        yield ev(tid, "renew")
        x = rng.random()
        if x < 0.4:
            yield ev(tid, "new_revision")
        elif x < 0.6:
            c = m.claims[tid]
            yield ev(tid, "new_revision", nxt=c.head, note="new_revision with --next-head equal to the head")
        else:
            yield ev(tid, "reconcile_required")
            for kind in rng.sample(["new_revision", "reconcile_required", "renew"], 3):
                yield ev(tid, kind)
        if rng.random() < 0.5:
            yield op("release", task=tid, reason="checked")

    def naming():
        """A candidate that meets a claim (lower id) and an open task only through its stored paths."""
        nonlocal tasks
        tasks = [G.task("H01", "ready", ["e9/"]), G.task("H02", "ready", ["d9/"])]
        for tid in ("H01", "H02"):
            o = claim(tid)
            o["ttl"] = 3600
            yield o
        tasks = [G.task("H01", "ready", ["e9/"]),
                 G.task("H02", rng.choice(["in_progress", "validation"]), ["x9/"]),
                 G.task("Q01", "ready", rng.choice([["d9/", "e9/"], ["e9/f", "d9/g"]]))]
        yield op("plan", slots=None, stateless=False)

    def event_edge(tid):
        """One event aimed at a rule about heads, keys or states."""
        c = m.claims[tid]
        x = rng.random()
        if x < 0.2:
            return ev(tid, rng.choice(["new_revision", "reconcile_required", "renew"]))
        if x < 0.35:
            bad = G.bad_sha(rng, c.head)
            return ev(tid, rng.choice(["renew", "reconcile_required", "tests_passed"]), head=bad,
                      note="--head " + G.sha_label(bad))
        if x < 0.55:
            how = rng.choice(["missing", "equal", "bad", "bad"])
            nxt = None if how == "missing" else c.head if how == "equal" else G.bad_sha(rng, rng.choice(G.HEADS))
            note = "new_revision with --next-head " + (
                "missing" if nxt is None else "equal to the head" if how == "equal" else G.sha_label(nxt))
            return ev(tid, "new_revision", nxt=nxt, note=note)
        if x < 0.65:
            kind = rng.choice([k for k in R.KINDS if k != "new_revision"])
            return ev(tid, kind, nxt=rng.choice(G.HEADS), note="--next-head with another event")
        label, key = G.odd_key(rng, fresh())
        kind = {"leased": "tests_started", "testing": "tests_passed", "review": "review_approved_reported"}.get(
            c.state, "renew")
        return ev(tid, rng.choice([kind, "renew"]), key, note="key with " + label)

    x = rng.random()
    if x > 0.93:
        yield from naming()
        tasks = G.new_tasks(rng)
    elif x < 0.4:
        yield from script()
    elif x < 0.7:
        yield from walk()
    for _ in range(nops):
        r = rng.random()
        live = [c for c in m.claims.values() if c.active and c.until > now - 1]
        if r < 0.2 and live:
            target = rng.choice(live).until + rng.choice([-1, -1, 0, 0, 1]) + rng.choice([0, 0.5, 0.999])
            now = max(now, target)
        elif r < 0.4:
            now += rng.choice([0.25, 1, 2, 5, 9, 60, 599, 600, 601, 100000][:rng.choice([6, 9, 10])])
        if rng.random() < 0.22:
            tasks = G.edit_tasks(rng, tasks, set(m.claims))
        ids = [t["id"] for t in tasks] or ["NONE"]
        r = rng.random()
        claimed = sorted(m.claims)
        if r < 0.22 or not claimed:
            ready = ready_tasks()
            later = [t for t in ready if t not in m.plan(tasks, now)["planned"]]
            tid = rng.choice(later) if later and rng.random() < 0.4 else \
                rng.choice(ready) if ready and rng.random() < 0.85 else rng.choice(ids + ["NONE"])
            prev = m.claims.get(tid)
            o = claim(tid, prev.head if prev and rng.random() < 0.6 else None)
            x = rng.random()
            if x < 0.02:
                o["ttl"] = rng.choice([0, 86401, -1])
            elif x < 0.04:
                o["worker"] = rng.choice(["", "   ", "w" * 121, "\t"])
            elif x < 0.06:
                o["worker"] = rng.choice(["w" * 120, "\u00e9" * 120])
            elif x < 0.14:
                o["head"] = G.bad_sha(rng, o["head"])
            elif x < 0.2:
                o["base"] = G.bad_sha(rng, o["base"])
            yield o
        elif r < 0.53:
            tid = rng.choice(claimed) if rng.random() < 0.93 else rng.choice(ids)
            c = m.claims.get(tid)
            st = c.state if c else "leased"
            progress = {"leased": ["tests_started", "tests_failed", "tests_failed", "tests_passed"],
                        "testing": ["tests_failed", "tests_failed", "tests_passed"],
                        "review": ["review_changes_requested", "review_approved_reported", "renew"],
                        "verification": ["review_changes_requested", "new_revision", "renew", "reconcile_required"],
                        "rework": ["new_revision", "new_revision", "renew", "reconcile_required"]}
            kind = rng.choice(progress[st]) if st in progress and rng.random() < 0.75 else rng.choice(R.KINDS)
            o = ev(tid, kind)
            x = rng.random()
            if x < 0.04:
                o["head"] = rng.choice(G.HEADS)
            elif x < 0.07:
                o["tok"] = rng.choice([None, [tid, c.gen - 1] if c else None])
            yield o
        elif r < 0.62:
            alive = [t for t, c in m.claims.items() if c.state != "released"]
            working = [t for t in alive if m.claims[t].state in R.WORKING and not m.ended(m.claims[t], now)]
            alive = working if working and rng.random() < 0.8 else alive
            if alive:
                yield event_edge(rng.choice(alive))
        elif r < 0.66 and run.refused:
            again = rng.choice(run.refused[-5:])
            tid = again["task"]
            kind, head, nxt = again["kind"], again["head"], again["next"]
            if rng.random() < 0.5:
                c = m.claims[tid]
                kind = rng.choice(["renew", "tests_started", "tests_failed", "reconcile_required"])
                head, nxt = c.head, None
            yield ev(tid, kind, again["key"], head, nxt)
        elif r < 0.78 and run.history:
            h = rng.choice(run.history[-6:]) if rng.random() < 0.6 else rng.choice(run.history)
            tid, c = h["task"], m.claims[h["task"]]
            mode = rng.choice(["exact", "exact", "exact", "kind", "head", "next", "task", "later", "later", "oldtok"])
            o = ev(tid, h["kind"], h["key"], h["head"], h["next"])
            if mode == "kind":
                o["kind"] = rng.choice([k for k in R.KINDS if k not in (h["kind"], "new_revision")])
                o["next"] = None
            elif mode == "head":
                o["head"] = rng.choice([x for x in G.HEADS if x != h["head"]])
            elif mode == "next" and h["next"]:
                o["next"] = rng.choice([x for x in G.HEADS if x != h["next"]])
            elif mode == "task":
                others = [t for t, cc in m.claims.items() if t != tid and cc.state != "released"]
                if others:
                    o = ev(rng.choice(others), h["kind"], h["key"], None, h["next"])
            elif mode == "later":
                o["head"] = c.head if rng.random() < 0.3 else h["head"]
            elif mode == "oldtok":
                o["tok"] = [tid, h["gen"]]
            yield o
        elif r < 0.81:
            yield op("recover", mark=rng.random() < 0.75)
        elif r < 0.89:
            parked = [t for t, c in m.claims.items() if c.state in ("blocked", "needs_reconcile")]
            tid = rng.choice(parked) if parked and rng.random() < 0.8 else rng.choice(claimed + ids[:2])
            reason = "checked" if rng.random() < 0.85 else rng.choice(
                ["", "  ", " \t\n", "x" * 121, "x" * 120, "\u00e9" * 120, " a ", "y"])
            yield op("release", task=tid, reason=reason)
        elif r < 0.92:
            yield from script()
        elif r < 0.95:
            yield from walk()
        elif r < 0.97:
            yield op("plan", slots=rng.choice([None, 1, 2, 3, 0, 4]), stateless=rng.random() < 0.3)
        elif r < 0.99:
            option, command = rng.choice([("--ttl", c) for c in ("event", "plan", "release", "recover", "status",
                                                                  "validate")] +
                                         [("--slots", c) for c in ("claim", "status", "event", "release", "recover",
                                                                   "validate")])
            yield op("usage", command=command, option=option, value="600" if option == "--ttl" else "1",
                     task=rng.choice(claimed + ids[:2]))
        else:
            yield op("badboard", command=rng.choice(["plan", "status", "validate", "release", "claim"]),
                     task=rng.choice(claimed + ids))


def one_sequence(box, seed, faults, count):
    rng = random.Random(seed)
    run = Run(box, faults, count)
    ops = []
    try:
        for o in generate(rng, run, rng.randint(5, 30)):
            ops.append(o)
            run.step(o)
    except Diff as e:
        return str(e), ops
    except Exception:
        return "harness error: " + traceback.format_exc()[-600:], ops
    for c in run.m.claims.values():
        count["sequences ending with a claim in " + c.state] += 1
    return None, ops


def replay(box, ops, faults):
    run = Run(box, faults, collections.Counter())
    for i, o in enumerate(ops):
        try:
            run.step(o)
        except Diff as e:
            return str(e), i
        except Exception:
            return "harness error: " + traceback.format_exc()[-600:], i
    return None, None


def signature(text):
    text = re.sub(r"\[[^\]]*\]|\{[^}]*\}", "#", text.split(" [fastpath")[0])
    return re.sub(r"[0-9a-f]{7,}|\d+|\b[MAPZTN]\d\d\b", "#", text)[:150]


def shrink(box, ops, sig, faults, deadline):
    def same(cand):
        what, i = replay(box, cand, faults)
        return what is not None and signature(what) == sig, what, i

    ok, what, i = same(ops)
    if not ok:
        return ops, None
    ops = ops[:i + 1]
    changed = True
    while changed and time.monotonic() < deadline:
        changed = False
        for j in range(len(ops) - 2, -1, -1):
            if time.monotonic() > deadline or j >= len(ops) - 1:
                continue
            cand = ops[:j] + ops[j + 1:]
            ok, w, _ = same(cand)
            if ok:
                ops, what, changed = cand, w, True
        for tid in sorted({t["id"] for o in ops for t in json.loads(o["board"])["tasks"]}):
            if time.monotonic() > deadline:
                break
            cand = []
            for o in ops:
                tasks = [t for t in json.loads(o["board"])["tasks"] if t["id"] != tid]
                for t in tasks:
                    t["depends_on"] = [d for d in t["depends_on"] if d != tid]
                cand.append(dict(o, board=G.board_text(tasks)))
            ok, w, _ = same(cand)
            if ok:
                ops, what, changed = cand, w, True
    return ops, what


def show_ops(ops):
    lines, last = [], None
    for o in ops:
        if o["board"] != last:
            last = o["board"]
            rows = ["%s %s %s%s" % (t["id"], t["status"], ",".join(t["allowed_paths"]),
                                    " deps=%s" % t["depends_on"] if t["depends_on"] else "") +
                    (" blocker=%r" % t["blocker"] if t.get("blocker") is not None else "")
                    for t in json.loads(last)["tasks"]]
            lines.append("  board: " + "; ".join(rows))
        d = {k: v for k, v in o.items() if k not in ("board", "op", "now") and v not in (None, False) and v != BASE}
        d = {k: (v[:8] + "..." if k in ("head", "next") and len(v) == 40 else v) for k, v in d.items()}
        lines.append("  t=+%.3f %s %s" % (o["now"] - T0, o["op"], d))
    return "\n".join(lines)


# ---------------------------------------------------------------- batches, run in workers

W = {}


def init(cfg):
    W.update(cfg)
    W["box"] = Box(pathlib.Path(cfg["out"]) / ("w%d" % os.getpid()), cfg["tool"], cfg["check"])


def put(found, what, size, seed, detail):
    sig = signature(what)
    if sig not in found or size < found[sig]["size"]:
        found[sig] = {"what": what, "size": size, "seed": seed, "detail": detail,
                      "times": found.get(sig, {}).get("times", 0)}
    found[sig]["times"] += 1


def batch_sequences(arg):
    seeds, faults = arg
    count, found = collections.Counter(), {}
    started = time.monotonic()
    for seed in seeds:
        what, ops = one_sequence(W["box"], seed, faults, count)
        count["sequences"] += 1
        count["steps"] += len(ops)
        if what:
            count["sequences that disagree"] += 1
            put(found, what, len(ops), seed, ops)
    count["worker milliseconds"] += int(1000 * (time.monotonic() - started))
    return count, found


def gate_lines(rc, out, err):
    """(advice, lines, issues) in the documented shape; anything else is a disagreement."""
    if "Traceback" in out + err or rc not in (0, 2):
        raise Diff("gate: crash, exit %d %s" % (rc, (err or out)[-300:]))
    d = js(out)
    if d is None:
        raise Diff("gate: standard output is not one JSON object, exit %d: %r / %r" % (rc, out[:200], err[:200]))
    if "fastpath: refused" in err:
        raise Diff("gate: a refusal line beside its advice")
    fields(d, "advice issues warning", "gate")
    if d["advice"] not in ("CANDIDATE_ONLY", "BLOCKED") or not isinstance(d["issues"], list):
        raise Diff("gate: advice %r" % d["advice"])
    for x in d["issues"]:
        fields(x, "line issue", "gate issue")
        if type(x["line"]) is not int:
            raise Diff("gate: line %r is no number" % x["line"])
    lines = {x["line"] for x in d["issues"]}
    if (d["advice"] == "BLOCKED") != (rc == 2) or (d["advice"] == "BLOCKED") != bool(lines):
        raise Diff("gate: %s with exit %d and lines %s" % (d["advice"], rc, sorted(lines)))
    return d["advice"], lines, d["issues"]


def check_spelled(e, issues, faults):
    """Line 9 with a known login spelled otherwise: one issue for each, naming it, and no other."""
    names = R.spelled(e, faults)
    texts = [str(x["issue"]) for x in issues if x["line"] == 9]
    want = len(names)
    if "gate_spelling_keeps_other_issues" in faults and R.gate(e, faults | {"gate_spelling_is_a_stranger"})[0] >= {9}:
        want += 1
    owner = {}          # issue -> the login it is matched to; one login may name part of another

    def match(name, seen):
        for i, text in enumerate(texts):
            if name in text and i not in seen:
                seen.add(i)
                if i not in owner or match(owner[i], seen):
                    owner[i] = name
                    return True
        return False

    if len(texts) != want or not all(match(n, set()) for n in names):
        raise Diff("gate: line 9 with logins spelled otherwise %s: the issues are %s" % (names, texts))


def count_logins(e, count):
    reviews = e.get("formal_reviews") if isinstance(e, dict) else None
    if not isinstance(reviews, list):
        return
    names = R.spelled(e)
    known = (R.CHATGPT, R.CLAUDE, R.OWNER)
    logins = [x.get("login") for x in reviews if isinstance(x, dict)]
    if names:
        count["login| cases with a known login spelled otherwise"] += 1
        count["login| cases with %s distinct such logins" % min(len(names), 3)] += 1
        if any(logins.count(n) > 1 for n in names):
            count["login| cases where one such login reviews twice or more"] += 1
    for i, x in enumerate(reviews):
        if not isinstance(x, dict) or not isinstance(x.get("login"), str) or x["login"] in known:
            continue
        login, state = x["login"], x.get("state")
        if login not in names:
            if G.similar(login):
                count["login| stranger with a similar name, state %s" % state] += 1
            continue
        person = next(k for k in known if R._bare(k, ()) == R._bare(login, ()))
        kind = ("case" if login.lower() == person.lower() else
                "[bot]" if login.replace("[bot]", "") == person.replace("[bot]", "") or
                person + "[bot]" == login else "case and [bot]")
        count["login| %s spelled otherwise in %s, state %s" % (person, kind, state)] += 1
        if len(reviews) == 1:
            count["login| place: the only review"] += 1
        elif i in (0, len(reviews) - 1):
            count["login| place: %s" % ("first" if i == 0 else "last")] += 1
        count["login| %s the right login of that person" % ("beside" if person in logins else "without")] += 1


def batch_gate(arg):
    seeds, faults = arg
    box, count, found = W["box"], collections.Counter(), {}
    box.put_board(G.board_text([G.task("M00", "ready", ["a/"])]))
    for seed in seeds:
        rng = random.Random(seed)
        labels, e = G.evidence(rng)
        path = box.root / "evidence.json"
        path.write_text(json.dumps(e))
        unread = rng.random() < 0.05          # gate reads no board and passes over --state
        pre = ["--board", str(box.bad), "--state", str(box.root / "state/never")] if unread else []
        rc, out, err = box.run(pre + ["gate", "--evidence", str(path)], T0)
        count["gate cases"] += 1
        for label in labels or ["unchanged"]:
            count["gate change: " + label] += 1
        must, either = R.gate(e, frozenset(faults))
        try:
            advice, lines, issues = gate_lines(rc, out, err)
            count_logins(e, count)
            if (box.root / "state/never").exists():
                raise Diff("gate: it made a store")
            for n in sorted(must - lines):
                raise Diff("gate: line %d is not reported (the manual: it does not hold); the tool: %s %s"
                           % (n, advice, sorted(lines)))
            for n in sorted(lines - must - either):
                raise Diff("gate: line %d is reported, the manual says it holds; the tool: %s" % (n, sorted(lines)))
            if 9 in must and R.spelled(e, frozenset(faults)):
                check_spelled(e, issues, frozenset(faults))
                count["login| line 9 issues matched to their logins"] += 1
            count["gate verdict " + advice] += 1
            for n in must:
                count["gate line %d expected to fail" % n] += 1
            if either:
                count["gate cases with a line the manual leaves open"] += 1
        except Diff as x:
            count["gate cases that disagree"] += 1
            put(found, str(x), len(json.dumps(e)), seed, {"evidence": e, "changes": labels})
    return count, found


def check_board_refuses(box, check):
    rc, _, _ = box.run([], None, script=box.root / "repo/orchestration/check_board.py")
    return rc != 0


def batch_validate(arg):
    seeds, faults = arg
    box, count, found = W["box"], collections.Counter(), {}
    for seed in seeds:
        rng = random.Random(seed)
        label, text = G.validate_case(rng)
        box.put_board(text)
        try:
            R.load_board(text)
            want = True
        except (ValueError, RecursionError):
            want = False
        cb = check_board_refuses(box, W["check"])
        rc, out, err = box.run(["validate"], T0)
        count["board cases"] += 1
        count["board change %s: %s" % (label.split()[0] if label.startswith("chain") else label,
                                        "accepted by the manual" if want else "refused by the manual")] += 1
        count["check_board refuses" if cb else "check_board accepts"] += 1
        try:
            expect_form(rc, out, err)
            if cb and rc == 0:
                raise Diff("validate accepts a board check_board.py refuses (%s)" % label)
            if cb and want:
                raise Diff("reference error: it accepts a board check_board.py refuses (%s)" % label)
            if rc == 0 and want:
                d = fields(js(out), "board validated longest_chain", "validate")
                tasks = R.load_board(text)
                if (d["validated"], d["longest_chain"]) != (len(tasks), longest_chain(tasks)) \
                        or pathlib.Path(d["board"]).resolve() != box.board.resolve():
                    raise Diff("validate prints %s for %d tasks, chain %d" % (d, len(tasks), longest_chain(tasks)))
            if (rc == 0) != want:
                raise Diff("validate %s a board the manual says is %s (%s) [%s]"
                           % ("accepts" if rc == 0 else "refuses", "good" if want else "bad", label,
                              err.strip()[:150]))
        except Diff as x:
            count["board cases that disagree"] += 1
            put(found, str(x), len(text), seed, {"board": text})
    return count, found


# ---------------------------------------------------------------- fixed cases, real clock, size

def fixed_cases(box, count, found, faults=()):
    """--state placement, foreign and empty store files; then a few steps under the real clock."""
    box.put_board(G.board_text([G.task("M00", "ready", ["a/"]), G.task("M01", "ready", ["b/"])]))
    box.clear()
    claim = ["claim", "--task", "M00", "--worker", "w", "--head", G.HEADS[0], "--base", BASE]

    def note(text):
        put(found, text, 1, 0, {})

    def one(label, pre, args, want):
        """want: True accepted, False refused; the refusal's form is checked."""
        state = pathlib.Path(pre[pre.index("--state") + 1]) if "--state" in pre else None
        data = state.read_bytes() if state and state.is_file() else None
        rc, out, err = box.run(pre + args, T0)
        count["fixed cases"] += 1
        try:
            expect_form(rc, out, err)
            if (rc == 0) != want:
                raise Diff("%s: %s" % (label, "accepted" if rc == 0 else "refused " + err.strip()[:120]))
            if not want and data is not None and state.read_bytes() != data:
                raise Diff("a refused file was changed: " + label)
        except Diff as x:
            note(str(x))

    def on(state):
        return ["--state", str(state)]

    inside = box.root / "checkout"
    (inside / ".git").mkdir(parents=True, exist_ok=True)
    (inside / "sub").mkdir(exist_ok=True)
    one("a store inside a directory with .git", on(inside / "sub/s.sqlite"), claim, False)
    one("a store inside this repository", on(box.root / "repo/s.sqlite"), claim, False)
    one("a store in a directory that does not exist", on(box.root / "nowhere/s.sqlite"), claim, False)
    foreign = box.root / "state/foreign"
    foreign.write_bytes(b"not a database at all, only text\n" * 40)
    one("a file that is not SQLite", on(foreign), claim, False)
    app = "pragma application_id=%d" % 0x56545833
    for label, sql, want in (("other tables", ["create table x(y)"], False),
                             ("version 1 and no tables", [app, "pragma user_version=1"], False),
                             ("a later version", [app, "pragma user_version=2", "create table x(y)"], False),
                             ("version 0 and nothing in it", ["create table x(y)", "drop table x"], True),
                             ("0 bytes", [], True)):
        box.clear()
        p = box.root / "state" / label.replace(" ", "_")
        if sql:
            db = sqlite3.connect(p)
            for x in sql:
                db.execute(x)
            db.commit()
            db.close()
        else:
            p.write_bytes(b"")
        p.chmod(0o644)
        if want and "empty_file_refused" in faults:
            want = False
        one("a file of " + label, on(p), claim, want)
        if want and p.stat().st_mode & 0o777 != 0o644:
            note("a file that was there before does not keep its mode: " + label)
    box.clear()
    for label, args in (("validate", ["validate"]),):
        one(label + " passes --state over", on(box.root / "state/never"), args, True)
        if (box.root / "state/never").exists():
            note(label + " made a store")
    one("plan makes the store that is not there", on(box.root / "state/made"), ["plan"], True)
    if not (box.root / "state/made").exists():
        note("plan with a store that is not there does not make it")
    for command in (claim, ["event", "--task", "M00", "--token", "t", "--head", G.HEADS[0], "--kind", "renew",
                            "--key", "k"], ["recover"], ["release", "--task", "M00", "--reason", "r"], ["status"]):
        rc, out, err = box.run(command, T0)
        count["fixed cases"] += 1
        if rc != 2 or out.strip() or "Traceback" in err:          # refusal or usage: not said which
            note("%s without --state: exit %d %r" % (command[0], rc, (out + err)[:160]))
    for label, text in (("evidence that is not JSON", "{"), ("evidence file that is empty", "")):
        (box.root / "evidence.json").write_text(text)
        one(label, [], ["gate", "--evidence", str(box.root / "evidence.json")], False)

    # the real clock, as separate processes, the way the manual runs it
    box.clear()

    def real(args, ok):
        r = subprocess.run([sys.executable, "-I", str(box.tool), "--state", str(box.state)] + args,
                           capture_output=True, text=True, timeout=60, cwd=box.root / "repo")
        count["real-clock commands"] += 1
        if (r.returncode == 0) != ok:
            raise Diff("real clock: %s %s: exit %d %s" % (args[0], "expected to work" if ok else
                                                          "expected refused", r.returncode, r.stderr[-200:]))
        return js(r.stdout)

    try:
        head = G.HEADS[0]
        mk = lambda t, ttl: ["claim", "--task", t, "--worker", "w", "--head", head, "--base", BASE, "--ttl", ttl]
        short = real(mk("M00", "1"), True)["token"]
        long = real(mk("M01", "86400"), True)["token"]
        time.sleep(2.2)
        ev = ["event", "--head", head, "--kind", "tests_started"]
        real(ev + ["--task", "M00", "--token", short, "--key", "r1"], False)
        real(ev + ["--task", "M01", "--token", long, "--key", "r2"], True)
        real(["recover", "--mark"], True)
        real(["release", "--task", "M00", "--reason", "checked"], True)
    except (Diff, KeyError, TypeError) as x:
        put(found, str(x) if isinstance(x, Diff) else "real clock: %r" % x, 1, 0, {})


def store_cases(box, count, found):
    """A store the tool made itself: its mode, its append-only events, and altered copies."""
    box.put_board(G.board_text([G.task("M00", "ready", ["a/"])]))
    box.clear()
    head = G.HEADS[0]
    st = ["--state", str(box.state)]
    rc, out, err = box.run(st + ["claim", "--task", "M00", "--worker", "w", "--head", head, "--base", BASE], T0)
    if rc != 0:
        put(found, "store cases: the first claim is refused: " + (err or out)[-200:], 1, 0, {})
        return
    token = js(out)["token"]
    box.run(st + ["event", "--task", "M00", "--token", token, "--head", head, "--kind", "renew", "--key", "s1"], T0)
    if not box.state.read_bytes().startswith(b"SQLite format 3"):
        count["store cases skipped: the store is not SQLite"] += 1
        return

    def note(text):
        put(found, text, 1, 0, {})

    count["store cases"] += 1
    if box.state.stat().st_mode & 0o077:
        note("a new store is readable by others: mode %o" % (box.state.stat().st_mode & 0o777))
    good = box.state.read_bytes()
    db = sqlite3.connect(box.state)
    app = db.execute("pragma application_id").fetchone()[0]
    version = db.execute("pragma user_version").fetchone()[0]
    rows = db.execute("select type, name, tbl_name from sqlite_master").fetchall()
    db.close()
    count["store cases"] += 1
    if app != 0x56545833:
        note("the store's application id is %#x, the manual says 0x56545833" % app)
    if version != 1:
        count["store: user_version is not 1 (the manual's version may be kept elsewhere)"] += 1
    triggers = [(n, t) for kind, n, t in rows if kind == "trigger"]
    for table in sorted({t for _, t in triggers}):
        for verb in ("delete from", "update"):
            db = sqlite3.connect(box.state)
            column = db.execute('pragma table_info("%s")' % table).fetchall()[0][1]
            sql = '%s "%s"' % (verb, table) + (' set "%s" = "%s"' % (column, column) if verb == "update" else "")
            has_rows = db.execute('select count(*) from "%s"' % table).fetchone()[0]
            count["store cases"] += 1
            try:
                db.execute(sql)
                if has_rows:
                    note("%s on the table with triggers is not refused" % verb.split()[0].upper())
            except sqlite3.DatabaseError:
                pass
            db.rollback()
            db.close()
    if not triggers:
        note("the store has no trigger")
    changes = [("another application id", "pragma application_id = 1"),
               ("a later version", "pragma user_version = %d" % (version + 1)),
               ("an extra table", "create table zz_extra(x)")]
    tables = [n for kind, n, _ in rows if kind == "table" and not n.startswith("sqlite_")]
    if tables:
        db = sqlite3.connect(box.state)
        column = db.execute('pragma table_info("%s")' % tables[0]).fetchall()[0][1]
        db.close()
        changes.append(("an extra index", 'create index zz_idx on "%s"("%s")' % (tables[0], column)))
        changes.append(("an extra column", 'alter table "%s" add column zz_col' % tables[0]))
    if triggers:
        changes.append(("a missing trigger", 'drop trigger "%s"' % triggers[0][0]))
    for label, sql in changes:
        box.clear()
        box.state.write_bytes(good)
        db = sqlite3.connect(box.state)
        db.execute(sql)
        db.commit()
        db.close()
        altered = box.state.read_bytes()
        rc, out, err = box.run(st + ["status"], T0)
        count["store cases"] += 1
        try:
            expect_form(rc, out, err)
            if rc == 0:
                raise Diff("a store with %s is accepted" % label)
            if box.state.read_bytes() != altered:
                raise Diff("a refused store (%s) was changed" % label)
        except Diff as x:
            note(str(x))
    box.clear()


def size_check(box, deadline):
    print("\n== size (seconds per command, real process) ==")

    def timed(label, args):
        t = time.monotonic()
        try:
            r = subprocess.run([sys.executable, "-I", str(box.tool)] + args, capture_output=True,
                               timeout=max(5, min(45, deadline - time.monotonic())), cwd=box.root / "repo")
            rc = r.returncode
        except subprocess.TimeoutExpired:
            rc = "timeout"
        print("  %-48s %7.3f s  exit %s" % (label, time.monotonic() - t, rc), flush=True)

    for n in (5000, 20000, 80000):
        if time.monotonic() > deadline:
            print("  size stopped at the time budget before", n)
            return
        shapes = {
            "independent": [G.task("T%06d" % i, "ready", ["p%d/" % i]) for i in range(n)],
            "chains of 256": [G.task("T%06d" % i, "backlog", ["p%d/" % i], ["T%06d" % (i - 1)] if i % 256 else [])
                              for i in range(n)],
            "all overlapping": [G.task("T%06d" % i, "ready", ["p/"]) for i in range(n)],
            "one task, many paths": [G.task("A", "ready", ["p/%d" % i for i in range(n)]),
                                     G.task("B", "ready", ["q/%d" % i for i in range(n)])],
        }
        for name, tasks in shapes.items():
            box.put_board(G.board_text(tasks))
            timed("validate, %s, n=%d" % (name, n), ["validate"])
            timed("plan, %s, n=%d" % (name, n), ["plan"])
        e = G.base_evidence(random.Random(1))
        e["formal_reviews"] = e["formal_reviews"] * n
        e["changed_files"] = ["docs/%d.md" % i for i in range(n)]
        e["checks"]["expected"] = ["j%d" % i for i in range(n)]
        e["checks"]["jobs"] = [{"name": "j%d" % i, "bucket": "pass"} for i in range(n)]
        (box.root / "evidence.json").write_text(json.dumps(e))
        timed("gate, n=%d jobs, reviews and files" % n, ["gate", "--evidence", str(box.root / "evidence.json")])


# ---------------------------------------------------------------- main

def pooled(pool, fn, first, size, faults, deadline, count, found, stop_at_first=False, limit=None):
    """Batches of consecutive seeds until the deadline (or the first disagreement)."""
    nxt, pending = first, []
    while True:
        while len(pending) < 8 and time.monotonic() < deadline and (limit is None or nxt < first + limit) \
                and not (stop_at_first and found):
            pending.append(pool.apply_async(fn, ((range(nxt, nxt + size), faults),)))
            nxt += size
        if not pending:
            return nxt
        c, f = pending.pop(0).get(timeout=600)
        count.update(c)
        for sig, v in f.items():
            if sig not in found or v["size"] < found[sig]["size"]:
                times = found.get(sig, {}).get("times", 0)
                found[sig] = dict(v, times=v["times"] + times)
            else:
                found[sig]["times"] += v["times"]


def setup(out, tool, check):
    """The pool's configuration, after showing that the clock can be fixed."""
    box = Box(out / "cal", tool, check)
    box.put_board(G.board_text([G.task("M00", "ready", ["a/"])]))
    st = ["--state", str(box.state)]
    rc, o, e = box.run(st + ["claim", "--task", "M00", "--worker", "w", "--head", G.HEADS[0], "--base", BASE,
                             "--ttl", "10"], T0)
    if rc != 0:
        raise RuntimeError("calibration: a plain claim fails, exit %d: %s" % (rc, (e or o)[-600:]))
    for at, want in ((T0 + 5, False), (T0 + 1000, True)):  # the exact boundary is compared later
        rc, o, e = box.run(st + ["status"], at)
        d = js(o)
        if rc != 0 or d is None or d["claims"][0]["lease_expired"] is not want:
            raise RuntimeError("calibration: the fixed clock does not decide the lease: %d %s" % (rc, (o or e)[:600]))
    print("clock: time.time and time.time_ns fixed by running the tool in a forked process; calibrated")
    return box, {"out": str(out), "tool": str(tool), "check": str(check)}


def report(found, box, cfg, faults, deadline):
    print("\n== disagreements, %d kinds; the 30 commonest are shown in full ==" % len(found))
    for n, (sig, v) in enumerate(sorted(found.items(), key=lambda kv: -kv[1]["times"])):
        if n >= 30:
            print("kind %d, %d times, seed %d: %s" % (n + 1, v["times"], v["seed"], v["what"][:200]))
            continue
        print("\n-- disagreement kind %d: %d times; smallest seed %d\n%s" % (n + 1, v["times"], v["seed"], v["what"]))
        d = v["detail"]
        if isinstance(d, list):
            ops, what = shrink(box, d, sig, faults, min(deadline, time.monotonic() + 30))
            if what is None:
                print("  (did not reproduce on replay; the sequence as generated)")
            else:
                print("  reduced to %d steps: %s" % (len(ops), what))
            print(show_ops(ops)[-6000:])
        elif "board" in d:
            print("  board:", d["board"][:1500])
        elif "evidence" in d:
            print("  changes:", d["changes"])
            print("  evidence:", json.dumps(d["evidence"])[:2500])


def self_check(args, out, check):
    """The reference behind the command line as the tool; every planted fault must be flagged."""
    box, cfg = setup(out, os.path.join(HERE, "refcli.py"), check)
    ok, seen_errors = True, []
    with multiprocessing.get_context("fork").Pool(args.jobs, init, (cfg,)) as pool:
        for fault in [None] + FAULTS:
            faults = [fault] if fault else []
            gate = fault is not None and fault.startswith("gate_")
            fixed = fault == "empty_file_refused"
            count, found = collections.Counter(), {}
            started = time.monotonic()
            deadline = started + args.seconds          # for each fault by itself
            if fault is None:
                # each part has its own time limit, so that none starves the others
                for fn, size, limit in ((batch_gate, 100, args.clean * 20), (batch_validate, 50, args.clean * 2),
                                        (batch_sequences, 10, args.clean)):
                    pooled(pool, fn, 0, size, faults, time.monotonic() + args.seconds, count, found, limit=limit)
                if not (count["sequences"] and count["gate cases"] and count["board cases"]):
                    ok = False
                    print("a part of the run without a fault checked nothing")
                fixed_cases(box, count, found)
                print("\n== no fault: %d sequences, %d gate cases, %d boards: %d kinds of disagreement =="
                      % (count["sequences"], count["gate cases"], count["board cases"], len(found)))
                for k in sorted(count):
                    print("  %7d  %s" % (count[k], k))
                seen_errors += [v["what"] for v in found.values()]
                if found:
                    ok = False
                    report(found, box, cfg, faults, deadline)
            elif fixed:
                fixed_cases(box, count, found, faults)
                ok &= bool(found)
                print("fault %-28s %s by the fixed cases: %s" % (fault, "FLAGGED" if found else "NOT FLAGGED",
                      min(found.values(), key=lambda v: v["size"])["what"][:120] if found else ""), flush=True)
            else:
                fn, size = (batch_gate, 100) if gate else (batch_sequences, 5)
                pooled(pool, fn, 0, size, faults, deadline, count, found, stop_at_first=True, limit=20000)
                tried = count["gate cases" if gate else "sequences"]
                broken = [v for v in found.values() if v["what"].startswith("harness error")]
                if broken:
                    print(broken[0]["what"])
                    raise RuntimeError("the harness failed under fault " + fault)
                flagged = bool(found)
                ok &= flagged
                print("fault %-28s %s after %d %s (%.0f s)%s" % (
                    fault, "FLAGGED" if flagged else "NOT FLAGGED", tried, "cases" if gate else "sequences",
                    time.monotonic() - started,
                    ": " + min(found.values(), key=lambda v: v["size"])["what"][:120] if flagged else ""),
                    flush=True)
    if any(v.startswith("harness error") for v in seen_errors):
        raise RuntimeError("the harness failed")
    print("\nself-check:", "every fault flagged and the clean run agrees" if ok else "FAILED")
    return 0 if ok else 1


def main():
    p = argparse.ArgumentParser()
    p.add_argument("fastpath")
    p.add_argument("check_board")
    p.add_argument("outdir")
    p.add_argument("--seconds", type=int, default=330)
    p.add_argument("--self-check", action="store_true")
    p.add_argument("--jobs", type=int, default=4)
    p.add_argument("--clean", type=int, default=600, help="sequences of the self-check's run without a fault")
    args = p.parse_args()
    started = time.monotonic()
    out = pathlib.Path(args.outdir).resolve()
    check = pathlib.Path(args.check_board).resolve()
    tool = pathlib.Path(args.fastpath).resolve()
    out.mkdir(parents=True, exist_ok=True)
    if any((d / ".git").exists() for d in [out, *out.parents]):
        raise RuntimeError("OUTDIR lies inside a git checkout; the tool would refuse every store")
    if not check.is_file() or not (args.self_check or tool.is_file()):
        raise RuntimeError("FASTPATH_PY or CHECK_BOARD_PY is not a file")
    print("python", sys.version.split()[0], "SQLite", sqlite3.sqlite_version)
    for f in [check, *([] if args.self_check else [tool])] + [pathlib.Path(HERE) / n for n in
                                                             ("ref2.py", "gen2.py", "probe2.py", "refcli.py")]:
        print("sha256", hashlib.sha256(f.read_bytes()).hexdigest(), f.name)
    if args.self_check:
        return self_check(args, out, check)

    box, cfg = setup(out, tool, check)
    total = args.seconds
    count, found = collections.Counter(), {}
    with multiprocessing.get_context("fork").Pool(args.jobs, init, (cfg,)) as pool:
        t = time.monotonic()
        nv = pooled(pool, batch_validate, 0, 50, [], t + 0.08 * total, count, found, limit=6000)
        ng = pooled(pool, batch_gate, 0, 100, [], time.monotonic() + 0.15 * total, count, found, limit=40000)
        t = time.monotonic()
        ns = pooled(pool, batch_sequences, 0, 10, [], t + 0.60 * total, count, found, limit=200000)
        spent = time.monotonic() - t
    fixed_cases(box, count, found)
    try:
        store_cases(box, count, found)
    except Exception:
        put(found, "harness error in the store cases: " + traceback.format_exc()[-600:], 1, 0, {})
    print("\n== seeds ==\n  boards 0..%d, gate 0..%d, sequences 0..%d" % (nv - 1, ng - 1, ns - 1))
    print("== counts ==")
    groups = (("logins spelled otherwise, and similar strangers", "login|"),
              ("rules decided since d56c446, how often each was reached", "new|"),
              ("keys used again: scope | event | claim now | outcome", "key again |"),
              ("which paths a claim holds (per plan)", "paths |"), ("ready tasks that decide between the paths", "paths probe |"))
    for title, prefix in groups:
        total_n = sum(v for k, v in count.items() if k.startswith(prefix))
        print("\n%s: %d" % (title, total_n))
        for k in sorted(count):
            if k.startswith(prefix):
                print("  %7d  %s" % (count[k], k[len(prefix):].strip(" |")))
    reuse = {w: sum(v for k, v in count.items() if k.startswith("key again | " + w))
             for w in ("same claim", "later claim, same epoch", "later claim, new epoch", "another task",
                       "same task, the old")}
    print("\nkeys used again, totals:", reuse)
    print("\nother counts:")
    for k in sorted(count):
        if not k.startswith(("login|", "new|", "key again |", "paths |", "paths probe |", "worker ")):
            print("  %7d  %s" % (count[k], k))
    if count["sequences"]:
        print("\ntime per 1,000 sequences: %.0f s wall on %d workers (%.0f s of worker time)"
              % (1000 * spent / count["sequences"], args.jobs, count["worker milliseconds"] / count["sequences"]))
    for w in ("same claim", "later claim, same epoch", "later claim, new epoch", "another task"):
        if not reuse[w]:
            print("WARNING: no key was used again in the case:", w)
    report(found, box, cfg, [], started + total + 60)
    size_check(box, started + total + 150)
    if any(v["what"].startswith("harness error") for v in found.values()):
        print("\nthe harness itself failed; see the kinds above")
        return 2
    print("\n%d kinds of disagreement; %.0f s in all" % (len(found), time.monotonic() - started))
    return 1 if found else 0


if __name__ == "__main__":
    try:
        sys.exit(main())
    except SystemExit:
        raise
    except BaseException:
        traceback.print_exc()
        print("could not run")
        sys.exit(2)
