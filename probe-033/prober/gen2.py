"""Seeded generators: boards (valid and invalid), steps of a sequence, and gate evidence."""
import copy
import json
import random

import ref2 as R

HEADS = ["a" * 40, "b" * 40, "0123456789abcdef" * 2 + "01234567", "f" * 40]
SHARED = ["docs/", "docs/rfcs/", "docs/rfcs/0001.md", "docs/rfcs-old/", "docs/RFCS/", "docs", "src/",
          "src/lib.rs", "src/a/", "src/a/b.rs", "src/ab/", "a", "a/b", "a/bc", "x/y/"]
MORE_STATUS = ["ready"] * 40 + ["backlog", "spec_required", "blocked", "done"] * 4 + \
              ["in_progress", "independent_review", "validation", "awaiting_approval"]


def sha_label(s):
    if len(s) == 40 and all(c in "0123456789abcdefABCDEF" for c in s):
        return "in lower case" if s == s.lower() else "not in lower case"
    if len(s) == 64:
        return "64 digits"
    return "of %d characters" % len(s) if len(s) != 40 else "40 characters, not hex"


def bad_sha(rng, good):
    """A head that is no full SHA, often the good one spelled otherwise."""
    upper = good.upper() if good.upper() != good else "A" * 40
    return rng.choice([good[:7], good[:39], good + "0", upper, upper, good[:-1] + "A", good[:12],
                       good + good[:24], "g" * 40, good[:39] + " "])


def odd_key(rng, n):
    """(label, key). Some are good keys and some are not; n keeps them apart."""
    label, ch = rng.choice([("U+0080", "\x80"), ("U+0085", "\x85"), ("U+009F", "\x9f"), ("U+00A0", "\xa0"),
                            ("U+00E9", "\xe9"), ("U+4E2D", "\u4e2d"), ("U+1F600", "\U0001f600"),
                            ("U+200B", "\u200b"), ("U+2028", "\u2028"), ("a space", " "), ("DEL", "\x7f"),
                            ("a tab", "\t"), ("a newline", "\n"), ("U+001F", "\x1f"), ("a lone surrogate", "\udc80"),
                            ("160 characters", None), ("161 characters", None), ("a reserved start", None),
                            ("no character", None), ("160 beyond ASCII", None), ("a colon and capitals", None)])
    if ch is not None:
        return label, rng.choice([n + ch + "x", ch + n, n + ch])
    return label, {"160 characters": n.ljust(160, "z"), "161 characters": n.ljust(161, "z"),
                   "a reserved start": rng.choice(["claim:", "release:", "recovery:"]) + n, "no character": "",
                   "160 beyond ASCII": n + "\xe9" * (160 - len(n)), "a colon and capitals": "Claim:" + n}[label]


def task(tid, status, paths, deps=(), blocker="absent"):
    t = {"id": tid, "title": "title " + tid, "depends_on": list(deps), "allowed_paths": list(paths),
         "proposed_primary": "Claude", "proposed_reviewer": "Reviewer", "status": status,
         "base_sha": "abc1234", "branch": None, "head_sha": None, "review": None}
    if blocker != "absent":
        t["blocker"] = blocker
    return t


def fix(tasks):
    by_id = {t["id"]: t for t in tasks}
    again = True
    while again:
        again = False
        for t in tasks:
            t["depends_on"] = [d for d in t["depends_on"] if d in by_id]
            if t["status"] in R.NEEDS_DEPS and any(by_id[d]["status"] != "done" for d in t["depends_on"]):
                t["status"] = "backlog"
                again = True
    return tasks


def board_text(tasks):
    return json.dumps({"schema_version": 1, "tasks": tasks})


def new_tasks(rng):
    """Workers own d<k>/; probes mostly sit under a worker's area, so that overlaps are common."""
    nw = rng.choice([1, 2, 2, 3, 3, 4])
    tasks = []
    for k in range(nw):
        paths = ["d%d/" % k]
        if rng.random() < 0.3:
            paths.append(rng.choice(SHARED))
        status = "ready" if rng.random() < 0.9 else rng.choice(MORE_STATUS)
        tasks.append(task("M%02d" % k, status, paths))
    for i in range(rng.randint(2, 6)):
        r = rng.random()
        if r < 0.6:
            paths = ["d%d/%s" % (rng.randrange(nw), rng.choice(["p.rs", "sub/", "q"]))]
        elif r < 0.75:
            paths = ["e%d/" % rng.randrange(2)]
        else:
            paths = rng.sample(SHARED, rng.randint(1, 2))
        tid = "%s%02d" % (rng.choice(["A", "P", "Z", "T", "T1", "T2"]), i)
        deps = [rng.choice(tasks)["id"]] if rng.random() < 0.15 else []
        blocker = rng.choice(["waiting", "", False, 0, None]) if rng.random() < 0.25 else "absent"
        tasks.append(task(tid, rng.choice(MORE_STATUS), paths, deps, blocker))
    rng.shuffle(tasks)
    return fix(tasks)


def edit_tasks(rng, tasks, claimed):
    """A new board near the last one, aimed at tasks the store holds."""
    tasks = copy.deepcopy(tasks)
    for _ in range(rng.choice([1, 1, 2, 3])):
        known = [t for t in tasks if t["id"] in claimed]
        if not tasks:
            break
        t = rng.choice(known) if known and rng.random() < 0.8 else rng.choice(tasks)
        k = rng.random()
        if k < 0.4:
            t["status"] = rng.choice(["ready"] * 6 + ["in_progress", "independent_review", "validation",
                                        "awaiting_approval", "backlog", "backlog", "spec_required", "done",
                                        "done", "blocked", "blocked"])
        elif k < 0.7:
            what = rng.random()
            if what < 0.5:
                t["allowed_paths"] = ["e%d/" % rng.randrange(3)]
            elif what < 0.7:
                t["allowed_paths"] = t["allowed_paths"] + ["e%d/" % rng.randrange(3)]
            elif what < 0.85 and t["id"].startswith("M"):
                t["allowed_paths"] = ["d%d/" % int(t["id"][1:])]
            else:
                t["allowed_paths"] = rng.sample(SHARED, rng.randint(1, 2))
            t["allowed_paths"] = list(dict.fromkeys(t["allowed_paths"]))
        elif k < 0.78:
            t["blocker"] = rng.choice(["why", "", False, 0, None])
        elif k < 0.86 and len(tasks) > 2:
            tasks.remove(t)
        elif k < 0.9:
            tasks.append(task("N%02d" % rng.randrange(100), "ready", ["e%d/" % rng.randrange(3)]))
            tasks = list({x["id"]: x for x in tasks}.values())
        else:
            t["status"] = "ready"
    return fix(tasks)


# ---------------------------------------------------------------- boards for `validate`

def bad_values(rng, t, field):
    if field == "id":
        return rng.choice([1, 1.5, True, "", None])
    if field == "depends_on":
        return rng.choice(["", {t["id"]: 1}, "M"])
    if field == "allowed_paths":
        return rng.choice([[], "d0/", {}, {"d0/": 1}, [1], [[]], [""], ["/a"], ["/"], ["a/../b"], [".."],
                           ["a/./b"], ["."], ["a//b"], ["a//"], ["a\\b"], ["a\x00"], ["a\x1f"], ["a\x7f"],
                           ["a\x80"], ["a\x9f"], ["a\n"], ["\ud800"], ["ok", "../x"]])
    if field == "proposed_primary":
        return rng.choice([None, 3, "", "\ud800"])
    if field == "proposed_reviewer":
        return rng.choice(["", "\ud800"])
    return rng.choice([3, None, ""])


GOOD_PATHS = [["a"], ["a/"], ["a/b.c"], ["..a"], ["a/.b"], [".github/"], ["a..b/"], [" "], ["\u00a0"],
              ["\u00e9/"], ["~"], ["*"]]


def validate_case(rng):
    """(label, text)"""
    tasks = new_tasks(rng)
    for t in tasks:
        if rng.random() < 0.2:
            t["allowed_paths"] = rng.choice(GOOD_PATHS)
    board = {"schema_version": 1, "tasks": tasks, "note": "n"}
    r = rng.random()
    if r < 0.25:
        return "valid", json.dumps(board)
    t = rng.choice(tasks)
    kind = rng.choice(["field"] * 8 + ["twice", "version", "tasks", "cycle", "unknown", "dup", "status",
                                       "unmet", "same", "chain", "missing"])
    if kind == "field":
        field = rng.choice(["id", "depends_on", "allowed_paths", "proposed_primary", "proposed_reviewer", "title"])
        if field in ("id",):
            for u in tasks:
                u["depends_on"] = [d for d in u["depends_on"] if d != t["id"]]
        t[field] = bad_values(rng, t, field)
        return "bad " + field, json.dumps(board)
    if kind == "twice":
        text = json.dumps(board)
        return "key twice", rng.choice([text.replace('"note": "n"', '"note": "n", "note": "n"'),
                                        text.replace('"status": ', '"status": "done", "status": ', 1)])
    if kind == "version":
        v = rng.choice([None, "2", "true", "1.0", "NaN"])
        text = json.dumps(board)
        return "schema_version", text.replace('"schema_version": 1, ', "" if v is None else '"schema_version": %s, ' % v)
    if kind == "tasks":
        board["tasks"] = rng.choice([{}, ""])
    elif kind == "cycle":
        u = rng.choice(tasks)
        t["depends_on"] = t["depends_on"] + [u["id"]]
        u["depends_on"] = u["depends_on"] + [t["id"]]
        t["status"] = u["status"] = "backlog"
    elif kind == "unknown":
        t["depends_on"] = ["NOPE"]
        t["status"] = "backlog"
    elif kind == "dup":
        tasks.append(copy.deepcopy(t))
    elif kind == "status":
        t["status"] = rng.choice(["Ready", "", "open"])
    elif kind == "unmet":
        u = task("U00", "backlog", ["u/"])
        tasks.append(u)
        t["depends_on"] = ["U00"]
        t["status"] = rng.choice(list(R.NEEDS_DEPS))
    elif kind == "same":
        t["proposed_primary"] = t["proposed_reviewer"]
    elif kind == "missing":
        del t[rng.choice(["id", "depends_on", "allowed_paths", "proposed_primary", "proposed_reviewer",
                          "title", "status"])]
    elif kind == "chain":
        n = rng.choice([255, 256, 257, 258])
        chain = [task("C%04d" % i, "backlog", ["c%d/" % i], ["C%04d" % (i - 1)] if i else []) for i in range(n)]
        if rng.random() < 0.5:
            chain.reverse()
        board["tasks"] = chain
        return "chain %d" % n, json.dumps(board)
    return kind, json.dumps(board)


# ---------------------------------------------------------------- gate evidence

H, H2 = "1" * 40, "2" * 40
CG, CL, OW = R.CHATGPT, R.CLAUDE, R.OWNER
CODE_FILES = ["orchestration/fastpath.py", "crates/a/src/lib.rs", "x.txt", ".claude/hooks/guard.py"]
DOC_FILES = ["docs/a.md", "README.md", "orchestration/FASTPATH.md", "LICENSE", R.BOARD, "docs/x.py",
             "orchestration/PLAYBOOK.md", ".claude/README.md"]
SPEC_FILES = ["docs/specification/s.md", "docs/decisions/d.md", "docs/architecture/a.md"]


def review(login, state="APPROVED", sha=H, whole=True, **more):
    d = {"login": login, "state": state, "reviewed_sha": sha, "covers_whole_change": whole}
    d.update(more)
    return d


def base_evidence(rng):
    files = rng.sample(CODE_FILES + DOC_FILES[:3], rng.randint(1, 3))
    authors = rng.choice([["claude"], ["claude"], ["claude", "chatgpt"], ["chatgpt"], ["owner"],
                          ["claude", "owner"], ["outsider"], ["chatgpt", "owner"]])
    if "chatgpt" not in authors:
        approver = review(CG)
    elif "owner" not in authors:
        approver = review(OW, confirmed_with_owner=True)
    else:
        approver = review("third", brought_in_by_owner=True, confirmed_with_owner=True, wrote_any_of_change=False)
    if authors == ["claude", "chatgpt"] and rng.random() < 0.5:
        approver = review(CG)
    e = {"head_sha": H, "task": "VTX-033", "changed_files": files, "authors": authors,
         "formal_reviews": [approver],
         "review": {"agent": "vertex-reviewer", "verdict": rng.choice(list(R.VERDICTS)), "sha": H,
                    "posted": True, "wrote_any_of_change": False, "continued_from_author_context": False},
         "checks": {"sha": H, "expected": ["checks", "board", "fuzz"][:rng.randint(1, 3)], "jobs": []},
         "findings": {"open_p0_p1": 0, "open_blocking_p2": 0, "without_disposition": 0},
         "decisions": {"owner_reserved": False, "rfc_or_adr": True, "guardian_report": True,
                       "owner_approved_sha": H, "owner_approval_recorded": True},
         "base": {"merges_into_main_without_conflict": True, "ci_ran_on_that_combination": True},
         "code": {"is_code": any(f in CODE_FILES for f in files), "expected_results_written_first": True,
                  "mutation_survivors_argued": True, "second_computation": True}}
    if "chatgpt" in authors and len(authors) > 1:
        e["chatgpt_parts_approved"] = True
    e["checks"]["jobs"] = [{"name": n, "bucket": "pass"} for n in e["checks"]["expected"]]
    rng.shuffle(e["checks"]["jobs"])
    return e


def later_commits(rng, e):
    e["review"]["sha"] = H2
    e["after_review"] = {"changed_files": rng.sample([R.BOARD, "docs/handoffs/VTX-033-fastpath.md"], rng.randint(1, 2)),
                         "board_objects_changed": ["VTX-033"], "confirmed_by_same_reviewer_for": H,
                         "confirmation_posted": True}


KNOWN = (CG, CL, OW)


def spellings(k):
    """The known login but for case, [bot], or both."""
    base = k[:-5] if k.endswith("[bot]") else k
    other = base if k.endswith("[bot]") else k + "[bot]"
    cased = [k.lower(), k.upper(), k.swapcase(), k[0].swapcase() + k[1:], k[:-1] + k[-1].swapcase()]
    out = [x for x in cased + [other, other.upper(), other.lower(), base + "[BOT]", base + "[Bot]"] if x != k]
    return sorted(set(out))


def strangers(k):
    """Names that look like a known one and are not it."""
    base = k[:-5] if k.endswith("[bot]") else k
    tail = "[bot]" if k.endswith("[bot]") else ""
    return [base + "-2" + tail, base + "x" + tail, base + "2", "x" + k, base[:-1] + tail, base[1:] + tail,
            k + " ", " " + k, base.replace("-", "_") + "_" + tail, base + "(bot)", base + "-bot" + tail,
            base + ".bot", k + "-review"]


def similar(login):
    return any(login in strangers(k) for k in KNOWN)


def spelling(rng, e):
    """Put reviews by a misspelled or a similar login into the list, beside or instead of the right one."""
    if not isinstance(e.get("formal_reviews"), list):
        e["formal_reviews"] = []
    rs = e["formal_reviews"]
    head = e.get("head_sha") if isinstance(e.get("head_sha"), str) else H
    present = [x["login"] for x in rs if isinstance(x, dict) and x.get("login") in KNOWN]
    person = rng.choice(present) if present and rng.random() < 0.6 else rng.choice(KNOWN)
    stranger = rng.random() < 0.3

    def one(login):
        state = rng.choice(["APPROVED", "CHANGES_REQUESTED", "COMMENTED", "DISMISSED", "PENDING"])
        x = review(login, state, rng.choice([head, head, H2]), rng.random() < 0.9)
        if person == OW or rng.random() < 0.3:
            x["confirmed_with_owner"] = rng.random() < 0.8
        if rng.random() < (0.6 if stranger else 0.2):
            x["brought_in_by_owner"] = True
            x["wrote_any_of_change"] = rng.random() < 0.15
        return x

    pool = strangers(person) if stranger else spellings(person)
    login = rng.choice(pool)
    new = [one(login)]
    if rng.random() < 0.15:
        new.append(one(login))                       # the same login again
    if rng.random() < 0.2:
        new.append(one(rng.choice(spellings(rng.choice(KNOWN)))))
    how = rng.choice(["alone", "first", "last", "last", "beside", "instead"])
    if how == "alone":
        rs[:] = new
    elif how == "first":
        rs[:0] = new
    elif how == "beside":
        right = one(person)
        right["login"] = person
        rs.extend([right] + new if rng.random() < 0.5 else new + [right])
    elif how == "instead":
        rs[:] = [x for x in rs if not (isinstance(x, dict) and x.get("login") == person)] + new
    else:
        rs.extend(new)
    return ("stranger " if stranger else "spelling ") + how


def mutate(rng, e):
    """Apply one change; return its label."""
    if rng.random() < 0.2:
        return spelling(rng, e)
    jobs = e.get("checks", {}).get("jobs") if isinstance(e.get("checks"), dict) else None
    if rng.random() < 0.16:
        return decided(rng, e)
    m = rng.choice(["job"] * 5 + ["review"] * 8 + ["authors"] * 3 + ["later"] * 4 +
                   ["agent", "findings", "decisions", "files", "base", "code", "section", "type", "head"])
    if m == "job" and jobs:
        how = rng.choice(["fail", "skipping", "pending", "cancel", "missing", "doubled", "doubled-fail",
                          "extra", "othersha", "expected-twice"])
        j = rng.randrange(len(jobs))
        if how in ("fail", "skipping", "pending", "cancel"):
            jobs[j]["bucket"] = how
        elif how == "missing":
            del jobs[j]
        elif how.startswith("doubled"):
            jobs.append(dict(jobs[j], bucket="fail" if how.endswith("fail") else "pass"))
        elif how == "extra":
            jobs.append({"name": "other", "bucket": "pass"})
        elif how == "othersha":
            e["checks"]["sha"] = H2
        else:
            e["checks"]["expected"].append(e["checks"]["expected"][0])
        return "ci " + how
    if m == "review" and isinstance(e.get("formal_reviews"), list):
        rs = e["formal_reviews"]
        who = rng.choice([CG, OW, CL, "third", "other"] + [x["login"] for x in rs if isinstance(x, dict)] * 3)
        state = rng.choice(["APPROVED", "APPROVED", "CHANGES_REQUESTED", "CHANGES_REQUESTED", "DISMISSED",
                            "DISMISSED", "COMMENTED", "PENDING"])
        x = review(who, state, rng.choice([H, H, H2]), rng.random() < 0.85)
        if who in (OW, "third", "other"):
            x["confirmed_with_owner"] = rng.random() < 0.8
        if who == "third":
            x["brought_in_by_owner"] = True
            x["wrote_any_of_change"] = rng.random() < 0.15
        rs.insert(rng.choice([len(rs), len(rs), len(rs), 0]), x)
        if rng.random() < 0.15:
            del rs[0]
        return "review " + state
    if m == "authors":
        e["authors"] = rng.choice([["claude"], ["chatgpt"], ["claude", "chatgpt"], ["claude", "chatgpt", "owner"],
                                   ["outsider"], ["outsider", "chatgpt"], [], ["claude", "claude"], ["x"], "claude"])
        if rng.random() < 0.5:
            e["chatgpt_parts_approved"] = rng.choice([True, False, "true"])
        else:
            e.pop("chatgpt_parts_approved", None)
        if rng.random() < 0.5 and isinstance(e.get("decisions"), dict):
            e["decisions"]["owner_approved_sha"] = rng.choice([None, H2, H])
        return "authors"
    if m == "later" and isinstance(e.get("review"), dict):
        later_commits(rng, e)
        how = rng.choice(["ok", "ok", "otherfile", "otherobject", "twoobjects", "otherhandoff", "prefix",
                          "subdir", "ext", "unconfirmed", "unposted", "noafter", "notask", "empty", "board-unlisted"])
        a = e["after_review"]
        extra = {"otherfile": "src/x.rs", "otherhandoff": "docs/handoffs/VTX-034-x.md",
                 "prefix": "docs/handoffs/VTX-0330-x.md", "subdir": "docs/handoffs/VTX-033-d/x.md",
                 "ext": "docs/handoffs/VTX-033-x.txt"}
        if how in extra:
            a["changed_files"].append(extra[how])
        elif how in ("otherobject", "twoobjects"):
            a["changed_files"] = [R.BOARD]
            a["board_objects_changed"] = ["VTX-034"] if how == "otherobject" else ["VTX-033", "VTX-034"]
        elif how == "unconfirmed":
            a["confirmed_by_same_reviewer_for"] = H2
        elif how == "unposted":
            a["confirmation_posted"] = False
        elif how == "noafter":
            del e["after_review"]
        elif how == "notask":
            e.pop("task", None)
        elif how == "empty":
            a["changed_files"] = []
        elif how == "board-unlisted":
            a["changed_files"] = [R.BOARD]
            a["board_objects_changed"] = []
        return "later " + how
    if m == "agent" and isinstance(e.get("review"), dict):
        k = rng.choice(["agent", "verdict", "posted", "wrote_any_of_change", "continued_from_author_context", "sha"])
        e["review"][k] = rng.choice(["vertex-prober", "CHANGES_REQUESTED", False, True, "false", None, H2, 0])
        return "verdict " + k
    if m == "findings" and isinstance(e.get("findings"), dict):
        k = rng.choice(list(e["findings"]) or ["open_p0_p1"])
        e["findings"][k] = rng.choice([1, 2, -1, "0", False, 0.0, None])
        return "findings"
    if m == "decisions" and isinstance(e.get("decisions"), dict):
        k = rng.choice(["owner_reserved", "rfc_or_adr", "guardian_report", "owner_approved_sha",
                        "owner_approval_recorded"])
        e["decisions"][k] = rng.choice([True, False, False, None, H2, "true"])
        return "decisions " + k
    if m == "files" and isinstance(e.get("changed_files"), list):
        f = rng.choice(SPEC_FILES + list(R.GOVERNED) + DOC_FILES + CODE_FILES)
        if rng.random() < 0.5:
            e["changed_files"] = [f]
        else:
            e["changed_files"].append(f)
        d = e.get("decisions")
        if isinstance(d, dict) and rng.random() < 0.6:
            k = rng.choice(["rfc_or_adr", "guardian_report", "owner_approved_sha", "owner_approval_recorded"])
            d[k] = rng.choice([False, H2, None])
        return "files"
    if m == "base" and isinstance(e.get("base"), dict):
        e["base"][rng.choice(["merges_into_main_without_conflict", "ci_ran_on_that_combination"])] = \
            rng.choice([False, None, "yes", 1])
        return "base"
    if m == "code" and isinstance(e.get("code"), dict):
        c = e["code"]
        k = rng.choice(["is_code", "expected_results_written_first", "mutation_survivors_argued",
                        "second_computation", "reason"])
        if k == "reason":
            c["second_computation"] = False
            c["no_second_computation_reason"] = rng.choice(["no meaning to compute", "", None, 3])
        else:
            c[k] = rng.choice([True, False, False, None, "true"])
        return "code " + k
    if m == "section":
        k = rng.choice(list(e))
        del e[k]
        return "missing " + k
    if m == "type":
        k = rng.choice(list(e))
        e[k] = rng.choice([None, 1, "x", [], {}, True])
        return "wrong type " + k
    if m == "head":
        e["head_sha"] = rng.choice(["1" * 39, "1" * 7, "g" * 40, None, H2])
        return "head"
    return "nothing"


def decided(rng, e):
    """Changes aimed at what the manual decides since d56c446."""
    how = rng.choice(["no jobs", "doubled pass", "empty later", "objects unread", "skill file", "is_code", "second",
                      "blank reason", "upper head", "paths", "first of two"])
    def part(name):
        if not isinstance(e.get(name), dict):
            e[name] = {}
        return e[name]
    if how in ("empty later", "objects unread") and not isinstance(e.get("review"), dict):
        how = "no jobs"
    if how == "no jobs":
        e["checks"] = {"sha": e.get("head_sha"), "expected": [], "jobs": []}
    elif how == "doubled pass":
        jobs = part("checks").get("jobs")
        if isinstance(jobs, list) and jobs:
            jobs.append(dict(jobs[0]))
    elif how in ("empty later", "objects unread"):
        later_commits(rng, e)
        if how == "empty later":
            e["after_review"]["changed_files"] = []
        else:
            e["after_review"]["changed_files"] = ["docs/handoffs/VTX-033-fastpath.md"]
            e["after_review"]["board_objects_changed"] = rng.choice([["VTX-034"], None, "x", ["VTX-033", "a"]])
    elif how == "skill file":
        e["changed_files"] = [rng.choice([".claude/skills/vertex-merge/notes.md",
                                          ".claude/skills/vertex-review/x/SKILL.md",
                                          ".claude/skills/vertex-merge/SKILL.md"])]
        part("decisions").update(owner_approved_sha=None, owner_approval_recorded=False)
    elif how in ("is_code", "second", "blank reason"):
        code = part("code")
        if how == "is_code":
            if rng.random() < 0.7:
                e["changed_files"] = ["docs/a.md"]
            code["is_code"] = rng.choice([True, True, None, "true", 1, 0, False])
            code["expected_results_written_first"] = rng.choice([False, True])
        else:
            if rng.random() < 0.7:
                e["changed_files"] = [rng.choice(CODE_FILES)]
            code["second_computation"] = rng.choice([1, "true", "yes", None, False])
            code["no_second_computation_reason"] = "   " if how == "blank reason" else rng.choice([None, "none", ""])
            if how == "blank reason":
                code["no_second_computation_reason"] = rng.choice([" ", "\t\n", "   "])
    elif how == "upper head":
        e["head_sha"] = rng.choice(["A" * 40, "ABCDEF" + "1" * 34, "1" * 64])
    elif how == "paths":
        bad = rng.choice(["", "/a", "a/../b", "a\\b", "a//b", "./a", "a\x00", "a\x9f", 1, None, "empty", "no list"])
        e["changed_files"] = [] if bad == "empty" else "a" if bad == "no list" else ["docs/a.md", bad]
    else:
        e["head_sha"] = rng.choice(["1" * 7, None])
        e["changed_files"] = rng.choice([[], None, ["/a"]])
    return "decided: " + how


def evidence(rng):
    e = base_evidence(rng)
    labels = []
    if rng.random() < 0.15:
        later_commits(rng, e)
        labels.append("later base")
    for _ in range(rng.choice([0, 1, 1, 1, 1, 2, 2, 3])):
        labels.append(mutate(rng, e))
    if rng.random() < 0.01:
        return ["not an object"], rng.choice([[], 1, "x", None, [e]])
    return labels, e
