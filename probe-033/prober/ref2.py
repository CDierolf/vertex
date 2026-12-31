"""Second computation of orchestration/fastpath.py, written from orchestration/FASTPATH.md
at 08d84e3 and brought in line with the manual at d56c446 and then ca97527, and from nothing
of the implementation. Plain on purpose. ref2.py.v1 and ref2.py.v2 are the earlier versions.

Where the manual does not decide, the gate names the lines it leaves open. FAULTS are deliberate mistakes used to show that the
comparison can flag them; an empty set is the reference."""
import json
import math
import re

OPEN = ("in_progress", "independent_review", "validation", "awaiting_approval")
STATUSES = ("backlog", "spec_required", "ready", "blocked", "done") + OPEN
NEEDS_DEPS = ("ready", "done") + OPEN
WORKING = ("leased", "testing", "rework", "review", "verification")
KINDS = ("tests_started", "tests_failed", "tests_passed", "review_changes_requested",
         "review_approved_reported", "new_revision", "reconcile_required", "renew")
D_LIVE = "board.json decides what starts; this live lease keeps its paths: reconcile, or let it end"
D_ENDED = "board.json is right: the claim holds no lane and no path"
D_BLOCKED = "board.json is right about the status; the store advises escalation"
R_ROUNDS = "the store records two failed rounds: escalate"
R_BLOCKER = "board.json records a blocker"
R_LANES = "no free lane"
R_OVERLAP = "allowed_paths overlap"
FULL_SHA = re.compile(r"[0-9a-f]{40}")

OK, REFUSED = "ok", "refused"

# ---------------------------------------------------------------- the board

def _pairs(pairs):
    out = {}
    for k, v in pairs:
        if k in out:
            raise ValueError("duplicate key")
        out[k] = v
    return out


def _surrogate(s):
    return any(0xD800 <= ord(c) <= 0xDFFF for c in s)


def _text(s):
    return isinstance(s, str) and s != "" and not _surrogate(s)


def _path_ok(p):
    if not isinstance(p, str) or p == "" or p.startswith("/") or "\\" in p or _surrogate(p):
        return False
    if any(ord(c) < 32 or 127 <= ord(c) <= 159 for c in p):
        return False
    body = p[:-1] if p.endswith("/") else p
    return all(seg not in ("", ".", "..") for seg in body.split("/"))


def load_board(text):
    """The board's tasks, or ValueError."""
    board = json.loads(text, object_pairs_hook=_pairs)
    if not isinstance(board, dict):
        raise ValueError("not an object")
    if type(board.get("schema_version")) is not int or board["schema_version"] != 1:
        raise ValueError("schema_version")
    tasks = board.get("tasks")
    if not isinstance(tasks, list):
        raise ValueError("tasks")
    by_id = {}
    for t in tasks:
        if not isinstance(t, dict) or not _text(t.get("id")) or t["id"] in by_id:
            raise ValueError("id")
        by_id[t["id"]] = t
    for t in tasks:
        deps = t.get("depends_on")
        if not isinstance(deps, list) or any(not isinstance(d, str) or d not in by_id for d in deps):
            raise ValueError("depends_on " + t["id"])
        if t.get("status") not in STATUSES:
            raise ValueError("status " + t["id"])
        paths = t.get("allowed_paths")
        if not isinstance(paths, list) or not paths or not all(_path_ok(p) for p in paths):
            raise ValueError("allowed_paths " + t["id"])
        if "proposed_primary" not in t or "proposed_reviewer" not in t:
            raise ValueError("roles " + t["id"])
        a, b = t["proposed_primary"], t["proposed_reviewer"]
        if not _text(a) or a == b or (isinstance(b, str) and not _text(b)):
            raise ValueError("roles " + t["id"])
        if not _text(t.get("title")):
            raise ValueError("title " + t["id"])
    # longest chain in tasks, without recursion; a cycle is found here too
    depth, state = {}, {}
    for root in by_id:
        stack = [root]
        while stack:
            k = stack[-1]
            if k in depth:
                stack.pop()
                continue
            todo = [d for d in by_id[k]["depends_on"] if d not in depth]
            if not todo:
                depth[k] = 1 + max((depth[d] for d in by_id[k]["depends_on"]), default=0)
                stack.pop()
            else:
                if state.get(k):
                    if any(state.get(d) for d in todo):
                        raise ValueError("cycle")
                state[k] = True
                if any(d == k or state.get(d) for d in todo):
                    raise ValueError("cycle")
                stack.extend(todo)
    if any(v > 256 for v in depth.values()):
        raise ValueError("chain")
    for t in tasks:
        if t["status"] in NEEDS_DEPS and any(by_id[d]["status"] != "done" for d in t["depends_on"]):
            raise ValueError("unmet " + t["id"])
    return tasks


def segments(p):
    return tuple((p[:-1] if p.endswith("/") else p).split("/"))


def overlap(a, b, faults=frozenset()):
    if "overlap_textual" in faults:
        return any(x.startswith(y) or y.startswith(x) for x in a for y in b)
    for x in a:
        for y in b:
            s, t = segments(x), segments(y)
            n = min(len(s), len(t))
            if s[:n] == t[:n]:
                return True
    return False

# ---------------------------------------------------------------- the store

class Claim:
    def __init__(self, task, gen, token, head, paths, until, rounds, ttl, base, worker):
        self.task, self.gen, self.token, self.head = task, gen, token, head
        self.paths, self.until, self.rounds = list(paths), until, rounds
        self.ttl, self.base, self.worker = ttl, base, worker
        self.state = "leased"

    @property
    def active(self):
        return self.state not in ("blocked", "released")


class Model:
    def __init__(self, faults=()):
        self.faults = frozenset(faults)
        self.claims = {}   # task -> the task's latest claim
        self.keys = {}     # key -> (task, gen, kind, head, next_head, state and head after)
        self.failed = {}   # task -> [failed tests, failed reviews] of every epoch
        self.entries = {}  # kind -> entries of the store, its own included

    def ended(self, c, now):
        if "lease_end_strict" in self.faults:
            return math.floor(now) > c.until
        return math.floor(now) >= c.until

    # -- planning -------------------------------------------------
    def holding(self, tasks, now):
        """({task: (group, board paths, stored paths)}, disagreements)"""
        by_id = {t["id"]: t for t in tasks}
        hold = {t["id"]: ["open", list(t["allowed_paths"]), []] for t in tasks if t["status"] in OPEN}
        disagree = set()
        for tid, c in self.claims.items():
            t = by_id.get(tid)
            status = t["status"] if t else None
            board_paths = list(t["allowed_paths"]) if t else []
            stored = None
            if c.state == "released":
                continue
            if c.state == "blocked":
                if status not in ("blocked", "done"):
                    disagree.add((tid, D_BLOCKED))
                continue
            if not self.ended(c, now):
                stored = c.paths
                if "live_board_paths_only" in self.faults and t:
                    stored = []
                if status in (None, "done", "backlog", "spec_required", "blocked") \
                        or set(board_paths) != set(c.paths):
                    disagree.add((tid, D_LIVE))
            elif status == "ready":
                stored = [] if "ended_ready_board_only" in self.faults else c.paths
            elif status in OPEN:
                continue
            elif status == "done":
                continue
            else:
                disagree.add((tid, D_ENDED))
                if "parked_holds_anyway" in self.faults and c.state == "needs_reconcile":
                    stored = c.paths
                else:
                    continue
            if tid in hold:
                hold[tid][2] = list(stored)
            else:
                hold[tid] = ["claim", board_paths, list(stored)]
        return hold, disagree

    def plan(self, tasks, now, slots=3):
        by_id = {t["id"]: t for t in tasks}
        hold, disagree = self.holding(tasks, now)
        planned, queued, awaiting = [], {}, {}
        for t in sorted(tasks, key=lambda t: t["id"]):
            tid = t["id"]
            if t["status"] in ("backlog", "spec_required") and \
                    all(by_id[d]["status"] == "done" for d in t["depends_on"]):
                awaiting[tid] = t.get("blocker")
            if t["status"] != "ready" or tid in hold:
                continue
            c = self.claims.get(tid)
            if t.get("blocker") is not None:
                queued[tid] = R_BLOCKER
            elif c is not None and c.state == "blocked":
                queued[tid] = R_ROUNDS
            elif len(hold) + len(planned) >= slots:
                queued[tid] = R_LANES
            else:
                name = self.overlaps(tid, by_id, hold, planned)
                if name is not None:
                    queued[tid] = (R_OVERLAP, name)
                else:
                    planned.append(tid)
        return {"planned": planned, "queued": queued, "awaiting": awaiting,
                "disagreements": disagree}

    def overlaps(self, tid, by_id, hold, planned):
        """The one task an overlap names: open tasks, then claims, then planned, in id order.
        An open task with a claim is one holder among the open tasks."""
        mine = by_id[tid]["allowed_paths"]
        opens, claims = [], []
        for k in sorted(hold):
            group, bp, sp = hold[k]
            if group == "claim":
                claims.append((k, bp + sp))
            elif "open_by_stored_named_as_claim" in self.faults and sp:
                opens.append((k, bp))
                claims.append((k, sp))
            else:
                opens.append((k, bp + sp))
        later = [(k, by_id[k]["allowed_paths"]) for k in sorted(planned)]
        for k, paths in opens + sorted(claims) + later:
            if overlap(mine, paths, self.faults):
                return k
        return None

    # -- claim ----------------------------------------------------
    def may_claim(self, tasks, tid, now, worker, head, base, ttl):
        by_id = {t["id"]: t for t in tasks}
        t = by_id.get(tid)
        if t is None or t["status"] != "ready" or t.get("blocker") is not None:
            return REFUSED
        if not short_text(worker) or not 1 <= ttl <= 86400:
            return REFUSED
        if not (self.sha(head) and self.sha(base)):
            return REFUSED
        c = self.claims.get(tid)
        if c is not None and c.state != "released":
            return REFUSED
        hold, _ = self.holding(tasks, now)
        if len(hold) >= 3:
            return REFUSED
        if any(overlap(t["allowed_paths"], bp + sp, self.faults) for _, bp, sp in hold.values()):
            return REFUSED
        if "claim_follows_plan_order" in self.faults and tid not in self.plan(tasks, now)["planned"]:
            return REFUSED
        return OK

    def sha(self, s):
        if "short_sha_accepted" in self.faults:
            return re.fullmatch(r"[0-9a-f]{7,40}", s) is not None
        if "uppercase_sha_accepted" in self.faults:
            s = s.lower()
        return FULL_SHA.fullmatch(s) is not None

    def note(self, kind):
        self.entries[kind] = self.entries.get(kind, 0) + 1

    def claim(self, tasks, tid, now, token, head, ttl, base, worker):
        old = self.claims.get(tid)
        rounds = old.rounds if old else 0
        if "parked_release_resets" in self.faults:
            rounds = 0
        paths = next(t["allowed_paths"] for t in tasks if t["id"] == tid)
        c = Claim(tid, (old.gen + 1) if old else 1, token, head, paths,
                  math.floor(now) + ttl, rounds, ttl, base, worker)
        self.claims[tid] = c
        self.note("claimed")
        return c

    # -- events ---------------------------------------------------
    def event(self, tid, token, head, kind, key, next_head, now):
        """(verdict, (state, head) after). "replay" records nothing."""
        c = self.claims.get(tid)
        if c is None or c.token != token or c.state == "released":
            if "replay_after_release" in self.faults and key in self.keys \
                    and self.keys[key][0] == tid:
                return "replay", self.keys[key][5]
            return REFUSED, None
        if not key_ok(key, self.faults):
            return REFUSED, None
        scope = self.scope(tid, c.gen, key)
        if scope in self.keys:
            k = self.keys[scope]
            if k[:5] == (tid, c.gen, kind, head, next_head):
                after = k[5]
                if "replay_gives_current_head" in self.faults:
                    after = (after[0], c.head)
                return "replay", after
            return REFUSED, None
        verdict = self.judge(c, head, kind, next_head, now)
        if verdict == REFUSED:
            if "refused_spends_key" in self.faults:
                self.keys[scope] = (tid, c.gen, None, None, None, None)
            return REFUSED, None
        return OK, self.apply(tid, kind, key, next_head, now)

    def judge(self, c, head, kind, next_head, now):
        if head != c.head or self.ended(c, now):
            return REFUSED
        if kind == "new_revision":
            if next_head is None or not self.sha(next_head):
                return REFUSED
            if next_head == c.head and "next_head_may_be_current" not in self.faults:
                return REFUSED
        elif next_head is not None and "next_head_with_any_event" not in self.faults:
            return REFUSED
        working = WORKING
        if "parked_accepts_events" in self.faults:
            working += ("needs_reconcile",)
        allowed = {"tests_started": ("leased",), "tests_failed": ("leased", "testing"),
                   "tests_passed": ("leased", "testing"),
                   "review_changes_requested": ("review", "verification"),
                   "review_approved_reported": ("review",)}.get(kind, working)
        return OK if c.state in allowed else REFUSED

    def scope(self, tid, gen, key):
        if "key_per_task" in self.faults:
            return (tid, key)
        if "key_per_claim" in self.faults:
            return (tid, gen, key)
        return key

    def apply(self, tid, kind, key, next_head, now):
        c = self.claims[tid]
        head = c.head
        state = c.state
        if kind == "tests_started":
            state = "testing"
        elif kind in ("tests_failed", "review_changes_requested"):
            c.rounds += 1
            count = self.failed.setdefault(tid, [0, 0])
            count[kind != "tests_failed"] += 1
            state = "blocked" if c.rounds >= 2 else "rework"
        elif kind == "tests_passed":
            state = "review"
        elif kind == "review_approved_reported":
            state = "verification"
        elif kind == "new_revision":
            state = "testing"
            c.head = next_head
        elif kind == "reconcile_required":
            state = "needs_reconcile"
        c.state = state
        if "no_renewal" not in self.faults:
            c.until = math.floor(now) + (600 if "renew_by_default_length" in self.faults else c.ttl)
        self.keys[self.scope(tid, c.gen, key)] = (tid, c.gen, kind, head, next_head, (state, c.head))
        self.note(kind)
        return state, c.head

    # -- recovery -------------------------------------------------
    def recover(self, now, mark):
        out = {}
        for tid, c in self.claims.items():
            expired = c.active and self.ended(c, now)
            if mark and expired and c.state in WORKING:
                c.state = "needs_reconcile"
                self.note("recovery_required")
            out[tid] = (c.state, expired)
        return out

    def release(self, tasks, tid, reason):
        c = self.claims.get(tid)
        if not short_text(reason) or c is None:
            return REFUSED
        status = next((t["status"] for t in tasks if t["id"] == tid), None)
        if c.state == "needs_reconcile":
            pass
        elif c.state == "blocked":
            if status not in ("ready", "in_progress") and "release_any_status" not in self.faults:
                return REFUSED
            if "epoch_kept" not in self.faults:
                c.rounds = 0
        else:
            return REFUSED
        c.state = "released"
        self.note("released")
        return OK


def short_text(s):
    return isinstance(s, str) and 1 <= len(s) <= 120 and s.strip() != ""


def key_ok(k, faults=frozenset()):
    def bad(ch):
        o = ord(ch)
        if o == 32:
            return "key_may_hold_space" not in faults
        if 128 <= o <= 159:
            return "key_may_hold_c1" not in faults
        if "key_ascii_only" in faults and o > 127:
            return True
        return o < 32 or o == 127 or 0xD800 <= o <= 0xDFFF
    return (1 <= len(k) <= 160 and not any(bad(c) for c in k)
            and not k.startswith(("claim:", "release:", "recovery:")))

# ---------------------------------------------------------------- the merge gate

VERDICTS = ("APPROVED", "APPROVED WITH NONBLOCKING SUGGESTIONS")
AUTHORS = ("claude", "chatgpt", "owner", "outsider")
CHATGPT, CLAUDE, OWNER = "vertex-chatgpt-bot[bot]", "vertex-claude-bot[bot]", "CDierolf"
BOARD = "orchestration/tasks/board.json"
GOVERNED = ("GOVERNANCE.md", "AGENTS.md", "CODE_REVIEW.md", "PILLARS.md", "LICENSE", "CLAUDE.md",
            ".claude/skills/vertex-merge/SKILL.md", ".claude/skills/vertex-review/SKILL.md",
            ".claude/agents/vertex-reviewer.md")


def _obj(e, name):
    v = e.get(name)
    return v if isinstance(v, dict) else {}


def _bare(login, faults):
    """A login without its case and without [bot]: what the three known ones are known by."""
    if "gate_spelling_ignores_bot_suffix" not in faults:
        low = login.lower()
        if low.endswith("[bot]"):
            login = login[:-5]
    return login.lower()


def spelled(e, faults=frozenset()):
    """The logins that are a known one but for [bot] or case, each once."""
    if "gate_spelling_is_a_stranger" in faults or not isinstance(e, dict):
        return []
    reviews = e.get("formal_reviews")
    if not isinstance(reviews, list):
        return []
    known = (CHATGPT, CLAUDE, OWNER)
    out = []
    for x in reviews:
        login = x.get("login") if isinstance(x, dict) else None
        if not isinstance(login, str) or login in known:
            continue
        if "gate_spelling_only_of_decisive_states" in faults and x.get("state") in ("COMMENTED", "PENDING"):
            continue
        hit = any(_bare(login, faults) == _bare(k, faults) for k in known)
        if "gate_longer_name_is_a_spelling" in faults:
            hit = hit or any(_bare(login, faults).startswith(_bare(k, faults)) for k in known)
        if hit and (login not in out or "gate_one_issue_per_review" in faults):
            out.append(login)
    return out


def gate(e, faults=frozenset()):
    """(must, either): the lines that must be reported, and those the manual leaves open."""
    must, either = set(), set()
    # three things are looked at first, and the first that is wrong is the only issue
    first = None
    head = e.get("head_sha") if isinstance(e, dict) else None
    if not isinstance(e, dict):
        return {0}, set()
    if "gate_uppercase_head" in faults and isinstance(head, str):
        head = head.lower()
    files = e.get("changed_files")
    if not isinstance(head, str) or FULL_SHA.fullmatch(head) is None:
        first = 3
    elif not isinstance(files, list) or not files \
            or not all(_path_ok(f) or ("gate_any_path" in faults and isinstance(f, str)) for f in files):
        first = 0
    if first is not None and "gate_lists_every_issue" not in faults:
        return {first}, set()
    if first is not None:
        must.add(first)
        files = [f for f in files if isinstance(f, str)] if isinstance(files, list) else []
    head = e.get("head_sha")
    authors = e.get("authors")
    good_authors = (isinstance(authors, list) and len(authors) > 0
                    and all(isinstance(a, str) and a in AUTHORS for a in authors)
                    and len(set(authors)) == len(authors))
    r = _obj(e, "review")
    if r.get("agent") != "vertex-reviewer" or r.get("verdict") not in VERDICTS or r.get("posted") is not True:
        must.add(1)
    if r.get("wrote_any_of_change") is not False or r.get("continued_from_author_context") is not False:
        must.add(2)
    # 3
    sha = r.get("sha")
    if not isinstance(sha, str):
        must.add(3)
    elif sha != head:
        a, task = _obj(e, "after_review"), e.get("task")
        later = a.get("changed_files")
        if not isinstance(task, str) or not isinstance(later, list) \
                or not all(isinstance(f, str) for f in later):
            must.add(3)
        else:
            hand = re.compile(r"docs/handoffs/" + re.escape(task) + r"-[^/]*\.md")
            listed = BOARD in later or "gate_objects_read_always" in faults
            if any(f != BOARD and not hand.fullmatch(f) for f in later) \
                    or (not later and "gate_empty_later_holds" not in faults) \
                    or (listed and a.get("board_objects_changed") != [task]) \
                    or a.get("confirmed_by_same_reviewer_for") != head \
                    or a.get("confirmation_posted") is not True:
                must.add(3)
            elif not FULL_SHA.fullmatch(sha) \
                    or any(f == "docs/handoffs/" + task + "-.md" for f in later):
                either.add(3)
    # 4
    c = _obj(e, "checks")
    exp, jobs = c.get("expected"), c.get("jobs")
    if c.get("sha") != head or not isinstance(exp, list) or not isinstance(jobs, list) \
            or not all(isinstance(x, str) for x in exp) or len(set(exp)) != len(exp) \
            or not all(isinstance(j, dict) and isinstance(j.get("name"), str)
                       and isinstance(j.get("bucket"), str) for j in jobs):
        must.add(4)
    else:
        names = [j["name"] for j in jobs]
        passing = ("pass", "skipping") if "gate_skipped_passes" in faults else ("pass",)
        if set(exp) - set(names) or set(names) - set(exp) or any(j["bucket"] not in passing for j in jobs) \
                or (not exp and "gate_empty_inventory_passes" not in faults) \
                or (len(set(names)) != len(names) and "gate_doubled_job_passes" not in faults):
            must.add(4)
    # 5
    f = _obj(e, "findings")
    if any(type(f.get(k)) is not int or f.get(k) != 0
           for k in ("open_p0_p1", "open_blocking_p2", "without_disposition")):
        must.add(5)
    # 6
    d = _obj(e, "decisions")
    if any(x.startswith(("docs/specification/", "docs/decisions/", "docs/architecture/")) for x in files):
        if d.get("rfc_or_adr") is not True or d.get("guardian_report") is not True:
            must.add(6)
    reserved = d.get("owner_reserved")
    governed = lambda x: x in GOVERNED or ("gate_whole_skill_governed" in faults and x.startswith(
        (".claude/skills/vertex-merge/", ".claude/skills/vertex-review/")))
    needs_owner = reserved is True or any(governed(x) for x in files) \
        or (isinstance(authors, list) and "outsider" in authors)
    if type(reserved) is not bool:
        must.add(6)
    if needs_owner and (d.get("owner_approved_sha") != head or d.get("owner_approval_recorded") is not True):
        must.add(6)
    if not good_authors:
        if 6 not in must:
            either.add(6)
    # 7
    b = _obj(e, "base")
    if b.get("merges_into_main_without_conflict") is not True or b.get("ci_ran_on_that_combination") is not True:
        must.add(7)
    # 8
    code = _obj(e, "code")
    is_code = any(not x.startswith("docs/") and not x.endswith(".md") and x not in ("LICENSE", BOARD)
                  for x in files)
    reason = code.get("no_second_computation_reason")
    stated = code.get("is_code")
    if type(stated) is not bool and "gate_any_is_code" not in faults:
        must.add(8)
    if stated is True and "gate_is_code_ignored" not in faults:
        is_code = True
    if is_code:
        second = code.get("second_computation")
        counts = bool(second) if "gate_truthy_second" in faults else second is True
        has_reason = isinstance(reason, str) and (reason.strip() != "" or
                                                  ("gate_blank_reason" in faults and reason != ""))
        if code.get("expected_results_written_first") is not True \
                or code.get("mutation_survivors_argued") is not True \
                or not (counts or has_reason):
            must.add(8)
    # 9
    reviews = e.get("formal_reviews")
    if not good_authors or not isinstance(reviews, list) or not all(
            isinstance(x, dict) and isinstance(x.get("login"), str) and isinstance(x.get("state"), str)
            for x in reviews):
        must.add(9)
    else:
        latest = {}
        for x in reviews:
            if x["state"] in ("COMMENTED", "PENDING"):
                continue
            if "gate_dismissed_ignored" in faults and x["state"] == "DISMISSED":
                continue
            latest[x["login"]] = x
        approved, blocked = False, False
        for login, x in latest.items():
            brought = x.get("brought_in_by_owner") is True
            third = login not in (CHATGPT, CLAUDE, OWNER)
            if x["state"] == "CHANGES_REQUESTED" and (not third or brought):
                blocked = True
            if x["state"] != "APPROVED" or x.get("covers_whole_change") is not True:
                continue
            if x.get("reviewed_sha") != head and "gate_other_head_approves" not in faults:
                continue
            if login == CHATGPT:
                if "chatgpt" not in authors:
                    approved = True
                elif authors != ["chatgpt"] and (e.get("chatgpt_parts_approved") is True
                                                 or "gate_mixed_needs_no_parts" in faults):
                    approved = True
            elif login == OWNER:
                if x.get("confirmed_with_owner") is True and "owner" not in authors:
                    approved = True
            elif third:
                if brought and x.get("confirmed_with_owner") is True and x.get("wrote_any_of_change") is False:
                    approved = True
        if blocked or not approved:
            must.add(9)
    if first is None and spelled(e, faults):
        must.add(9)
    return must, either - must
