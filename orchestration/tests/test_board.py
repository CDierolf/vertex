"""Reading board.json: the fast path refuses every board check_board.py
refuses, today's board passes both, and every board it refuses beyond
check_board.py is named in BEYOND. Every expected verdict below was written
by hand, from reading check_board.py, before the fast path's loader existed."""
from __future__ import annotations

import copy
import hashlib
import random
import unittest

from support import (BOARD, FROZEN, FROZEN_SHA256, CheckBoard, board, encode,
                     fastpath, frozen_board, live_board, task)


def small():
    """Done A, ready B after A, backlog C after B: check_board.py prints B."""
    return board(task("A", ["a/"], status="done"),
                 task("B", ["b/"], deps=["A"]),
                 task("C", ["c/"], status="backlog", deps=["B"]))


def edit(change):
    """JSON of small() after change(tasks_by_id, board) has edited it."""
    value = small()
    change({t["id"]: t for t in value["tasks"]}, value)
    return encode(value)


def chain(length, deepest_first=True):
    """T0 needs T1 needs ... needs T<length-1>, all backlog. Listed T0 first,
    check_board.py recurses `length` deep; listed the other way, two deep."""
    tasks = [task(f"T{i}", [f"t{i}/"], status="backlog",
                  deps=[f"T{i + 1}"] if i + 1 < length else [])
             for i in range(length)]
    return encode(board(*(tasks if deepest_first else reversed(tasks))))


def setter(name, field, value):
    return lambda by_id, _: by_id[name].__setitem__(field, value)


def dropper(name, field):
    return lambda by_id, _: by_id[name].pop(field)


# (case, bytes, check_board.py refuses, the fast path refuses)
BOTH_ACCEPT = [
    ("the small board", encode(small()), False, False),
    ("an empty task list", encode(board()), False, False),
    ("a ready task with a blocker", edit(setter("B", "blocker", "waits")), False, False),
    # check_board.py never reads a blocker; the fast path accepts any value and lets every
    # one but null block (the prober's D1; test_plan, WhatIsNeverPlanned).
    ("a blocker that is an empty string", edit(setter("B", "blocker", "")), False, False),
    ("a blocker that is false", edit(setter("B", "blocker", False)), False, False),
    ("a blocker that is a list", edit(setter("C", "blocker", ["waits"])), False, False),
    ("a task without a blocker field", edit(dropper("B", "blocker")), False, False),
    ("reviewer differs from primary only in case",
     edit(setter("B", "proposed_reviewer", "claude")), False, False),
    ("an unknown extra field", edit(setter("B", "priority", "first")), False, False),
    ("a chain of 256 tasks", chain(256), False, False),
]
BOTH_REFUSE = [
    ("text that is not JSON", b'{"tasks": [', True, True),
    ("a UTF-8 byte-order mark", b"\xef\xbb\xbf" + encode(small()), True, True),
    ("bytes that are not UTF-8", b'{"tasks": ["\xff"]}', True, True),
    ("a list at the top", b"[]", True, True),
    ("a string at the top", b'"tasks"', True, True),
    ("no tasks key", b'{"schema_version": 1}', True, True),
    ("tasks null", b'{"schema_version": 1, "tasks": null}', True, True),
    ("tasks a number", b'{"schema_version": 1, "tasks": 3}', True, True),
    ("tasks a non-empty object", b'{"schema_version": 1, "tasks": {"A": 1}}', True, True),
    ("tasks a non-empty string", b'{"schema_version": 1, "tasks": "AB"}', True, True),
    ("a task that is a list", b'{"schema_version": 1, "tasks": [["id", "A"]]}', True, True),
    ("a task that is a string", b'{"schema_version": 1, "tasks": ["A"]}', True, True),
    ("a task without id", edit(dropper("C", "id")), True, True),
    ("an id that is a list", edit(setter("C", "id", ["C"])), True, True),
    ("two tasks with one id", edit(lambda b, v: v["tasks"].append(copy.deepcopy(b["A"]))),
     True, True),
    ("ids 1 and true, equal in Python", encode(board(
        dict(task("x", status="backlog"), id=1),
        dict(task("y", status="backlog"), id=True))), True, True),
    ("an unknown dependency", edit(setter("C", "depends_on", ["Z"])), True, True),
    ("a task that needs itself", edit(setter("C", "depends_on", ["C"])), True, True),
    ("a cycle of two", edit(setter("B", "depends_on", ["C"])), True, True),
    ("depends_on missing", edit(dropper("C", "depends_on")), True, True),
    ("depends_on null", edit(setter("C", "depends_on", None)), True, True),
    ("depends_on a number", edit(setter("C", "depends_on", 7)), True, True),
    ("depends_on holding a list", edit(setter("C", "depends_on", [["B"]])), True, True),
    ("depends_on a string of unknown ids", edit(setter("C", "depends_on", "XY")), True, True),
    ("status missing", edit(dropper("C", "status")), True, True),
    ("status a list", edit(setter("C", "status", ["ready"])), True, True),
    ("status not one of the nine", edit(setter("C", "status", "approved")), True, True),
    ("ready before its dependency is done", edit(setter("C", "status", "ready")), True, True),
    ("done before its dependency is done", edit(setter("C", "status", "done")), True, True),
    ("in review before its dependency is done",
     edit(setter("C", "status", "independent_review")), True, True),
    ("proposed_primary missing", edit(dropper("A", "proposed_primary")), True, True),
    ("proposed_reviewer missing", edit(dropper("A", "proposed_reviewer")), True, True),
    ("primary and reviewer the same", edit(setter("A", "proposed_reviewer", "Claude")), True, True),
    ("primary 1 and reviewer true, equal in Python",
     edit(lambda b, _: b["A"].update(proposed_primary=1, proposed_reviewer=True)), True, True),
    ("a startable task without title", edit(dropper("B", "title")), True, True),
    ("a startable task whose title has a lone surrogate",
     edit(setter("B", "title", "\ud800")), True, True),
    ("a startable task whose id has a lone surrogate",
     encode(board(task("\ud800", ["s/"], status="backlog"))), True, True),
    ("a chain of 1100 tasks, deepest first", chain(1100), True, True),
]
# Every board the fast path refuses and check_board.py accepts. The handoff
# lists these; FASTPATH.md says why each is refused.
BEYOND = [
    ("a key twice in one object",
     encode(small()).replace(b'"status": "ready"', b'"status": "approved", "status": "ready"'),
     False, True),
    ("schema_version missing", encode({"tasks": small()["tasks"]}), False, True),
    ("schema_version 2", encode(dict(small(), schema_version=2)), False, True),
    ("schema_version true", encode(dict(small(), schema_version=True)), False, True),
    ("schema_version 1.0", encode(dict(small(), schema_version=1.0)), False, True),
    ("tasks an empty object", b'{"schema_version": 1, "tasks": {}}', False, True),
    ("tasks an empty string", b'{"schema_version": 1, "tasks": ""}', False, True),
    ("an id that is a number", encode(board(dict(task("x", status="backlog"), id=5))), False, True),
    ("an id that is empty", encode(board(task("", ["e/"], status="backlog"))), False, True),
    ("an id that is null", encode(board(dict(task("x", status="backlog"), id=None))), False, True),
    ("depends_on an empty string", edit(setter("C", "depends_on", "")), False, True),
    ("depends_on an object keyed by an id", edit(setter("B", "depends_on", {"A": 1})), False, True),
    ("depends_on a string whose letters are ids", edit(setter("B", "depends_on", "A")), False, True),
    ("allowed_paths missing", edit(dropper("C", "allowed_paths")), False, True),
    ("allowed_paths empty", edit(setter("C", "allowed_paths", [])), False, True),
    ("allowed_paths a string", edit(setter("C", "allowed_paths", "c/")), False, True),
    ("an allowed path that is a number", edit(setter("C", "allowed_paths", [5])), False, True),
    ("an allowed path that is empty", edit(setter("C", "allowed_paths", [""])), False, True),
    ("an absolute allowed path", edit(setter("C", "allowed_paths", ["/etc/"])), False, True),
    ("the root as allowed path", edit(setter("C", "allowed_paths", ["/"])), False, True),
    ("an allowed path that climbs", edit(setter("C", "allowed_paths", ["../c/"])), False, True),
    ("an allowed path that climbs inside", edit(setter("C", "allowed_paths", ["c/../d"])), False, True),
    ("an allowed path with .", edit(setter("C", "allowed_paths", ["c/./d"])), False, True),
    ("an allowed path with an empty segment", edit(setter("C", "allowed_paths", ["c//d"])), False, True),
    ("an allowed path ending in two slashes", edit(setter("C", "allowed_paths", ["c//"])), False, True),
    ("an allowed path with a backslash", edit(setter("C", "allowed_paths", ["c\\d"])), False, True),
    ("an allowed path with a control character",
     edit(setter("C", "allowed_paths", ["c\u0007d"])), False, True),
    ("an allowed path with a lone surrogate", edit(setter("C", "allowed_paths", ["\ud800/"])),
     False, True),
    ("primary null and reviewer a name", edit(setter("A", "proposed_primary", None)), False, True),
    ("primary a number", edit(setter("A", "proposed_primary", 3)), False, True),
    ("reviewer empty", edit(setter("A", "proposed_reviewer", "")), False, True),
    ("a finished task without title", edit(dropper("A", "title")), False, True),
    ("a title that is a number", edit(setter("B", "title", 12)), False, True),
    ("a finished task whose title has a lone surrogate",
     edit(setter("A", "title", "\ud800")), False, True),
    ("a chain of 257 tasks", chain(257), False, True),
    ("a chain of 1100 tasks, root first", chain(1100, deepest_first=False), False, True),
    # Added for review R103-2; the first six are the reviewer's, the rest from its probe.
    # check_board.py prints a startable task's title whatever it is, never reads a
    # finished task's id or anyone's primary or reviewer as text, and keeps NaN.
    ("an empty title on a ready task", edit(setter("B", "title", "")), False, True),
    ("an empty primary", edit(setter("A", "proposed_primary", "")), False, True),
    ("a done task whose id has a lone surrogate", encode(board(
        task("\ud800", ["s/"], status="done"), task("B", ["b/"], deps=["\ud800"]))), False, True),
    ("a primary with a lone surrogate", edit(setter("A", "proposed_primary", "\udc00")),
     False, True),
    ("a reviewer with a lone surrogate", edit(setter("A", "proposed_reviewer", "\udc00")),
     False, True),
    ("an id true", encode(board(dict(task("x", status="backlog"), id=True))), False, True),
    ("an id that is a fraction", encode(board(dict(task("x", status="backlog"), id=1.5))),
     False, True),
    ("a null title on a ready task", edit(setter("B", "title", None)), False, True),
    ("an allowed path with DEL", edit(setter("C", "allowed_paths", ["c\u007fd"])), False, True),
    ("an allowed path with a C1 control character",
     edit(setter("C", "allowed_paths", ["c\u0085d"])), False, True),
    ("an allowed path that is a list", edit(setter("C", "allowed_paths", [["c/"]])), False, True),
    ("allowed_paths an object", edit(setter("C", "allowed_paths", {"c/": 1})), False, True),
    ("schema_version NaN",
     encode(small()).replace(b'"schema_version": 1', b'"schema_version": NaN'), False, True),
]
CORPUS = BOTH_ACCEPT + BOTH_REFUSE + BEYOND


class AgreementWithCheckBoard(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.check = CheckBoard()

    @classmethod
    def tearDownClass(cls):
        cls.check.close()

    def test_every_case_gets_the_verdicts_written_for_it(self):
        for name, data, board_refuses, fast_refuses in CORPUS:
            with self.subTest(case=name):
                self.assertEqual(self.check.refuses(data), board_refuses, "check_board.py")
                self.assertEqual(self.check.fastpath_refuses(data), fast_refuses, "fastpath")

    def test_beyond_is_exactly_what_only_the_fast_path_refuses(self):
        only_fast = [name for name, _, board_refuses, fast_refuses in CORPUS
                     if fast_refuses and not board_refuses]
        self.assertEqual(only_fast, [name for name, *_ in BEYOND])
        self.assertFalse([name for name, _, b, f in CORPUS if b and not f])

    def test_live_and_frozen_boards_pass_both(self):
        for path in (BOARD, FROZEN):
            with self.subTest(board=path.name):
                data = path.read_bytes()
                self.assertFalse(self.check.refuses(data))
                self.assertFalse(self.check.fastpath_refuses(data))

    def test_random_edits_of_the_real_board_never_split_the_wrong_way(self):
        """Seeded edits of the frozen board: whenever check_board.py refuses,
        the fast path refuses too, and it never raises anything but ValueError."""
        rng = random.Random(33)
        seen = {(True, True): 0, (False, False): 0, (False, True): 0}
        for number in range(120):
            mutant = encode(mutate(rng, frozen_board()))
            verdicts = (self.check.refuses(mutant), self.check.fastpath_refuses(mutant))
            with self.subTest(mutant=number):
                self.assertIn(verdicts, seen)
            seen[verdicts] = seen.get(verdicts, 0) + 1
        self.assertTrue(all(seen.values()), seen)


FIELDS = ["id", "title", "status", "depends_on", "allowed_paths",
          "proposed_primary", "proposed_reviewer", "blocker"]
POOL = [None, "", "x", 0, 1, True, 1.5, [], {}, ["VTX-001"], ["VTX-999"], "VTX-001",
        ["../a"], ["docs/"], "ready", "done", "backlog", "\ud800", [["VTX-001"]]]
STATUSES = ["backlog", "spec_required", "ready", "in_progress", "independent_review",
            "validation", "awaiting_approval", "done", "blocked"]


def mutate(rng, value):
    """One or two random edits of a board: a field removed or replaced, a
    status changed, a dependency added, a task duplicated or removed."""
    tasks = value["tasks"]
    for _ in range(rng.randint(1, 2)):
        target = rng.choice(tasks)
        kind = rng.randrange(6)
        if kind == 0:
            target.pop(rng.choice(FIELDS), None)
        elif kind == 1:
            target[rng.choice(FIELDS)] = copy.deepcopy(rng.choice(POOL))
        elif kind == 2:
            target["status"] = rng.choice(STATUSES)
        elif kind == 3 and isinstance(target.get("depends_on"), list):
            target["depends_on"].append(rng.choice(tasks).get("id"))
        elif kind == 4:
            tasks.append(copy.deepcopy(target))
        else:
            tasks.remove(target)
    return value


class TheRealBoard(unittest.TestCase):
    def test_frozen_copy_is_the_board_at_the_base(self):
        self.assertEqual(hashlib.sha256(FROZEN.read_bytes()).hexdigest(), FROZEN_SHA256)

    def test_frozen_board_by_hand(self):
        by_id = fastpath.validate_board(frozen_board())
        self.assertEqual(len(by_id), 33)
        # VTX-001, 002, 003, 004, 006, 007, 018, 010, 021, 023, 024, 025,
        # 026, 028, 011, 027, 013, 014, 015, 016, 017: counted by hand.
        self.assertEqual(fastpath.longest_chain(by_id), 21)

    def test_live_board_validates_and_is_not_written(self):
        before = BOARD.read_bytes()
        stat = BOARD.stat()
        by_id = fastpath.validate_board(fastpath.load_json(BOARD))
        self.assertEqual(len(by_id), len(live_board()["tasks"]))
        self.assertEqual(BOARD.read_bytes(), before)
        self.assertEqual(BOARD.stat().st_mtime_ns, stat.st_mtime_ns)

    def test_returned_tasks_are_the_boards_own_and_unchanged(self):
        value = frozen_board()
        snapshot = copy.deepcopy(value)
        by_id = fastpath.validate_board(value)
        self.assertEqual(value, snapshot)
        self.assertEqual(by_id["VTX-026"], snapshot["tasks"][18])


class Limits(unittest.TestCase):
    def test_chain_limit_at_below_and_above(self):
        self.assertEqual(fastpath.MAX_CHAIN, 256)
        for length, refused in ((255, False), (256, False), (257, True)):
            tasks = [task(f"T{i}", status="backlog", deps=[f"T{i + 1}"] if i + 1 < length else [])
                     for i in range(length)]
            with self.subTest(length=length):
                if refused:
                    with self.assertRaisesRegex(ValueError, "longer than 256"):
                        fastpath.validate_board(board(*tasks))
                else:
                    by_id = fastpath.validate_board(board(*tasks))
                    self.assertEqual(fastpath.longest_chain(by_id), length)

    def test_the_walk_round_a_cycle_ends(self):
        # Written after the code, when mutant M10c was stopped by the memory limit alone: a
        # walk that misses a cycle never comes back to a test that expects the refusal.
        class Counted(dict):
            looked_up = 0

            def __getitem__(self, key):
                self.looked_up += 1
                if self.looked_up > 100:
                    raise AssertionError("the walk goes round the cycle")
                return super().__getitem__(key)

        by_id = Counted(A=task("A", deps=["B"]), B=task("B", deps=["A"]))
        with self.assertRaisesRegex(ValueError, "a dependency cycle through"):
            fastpath.longest_chain(by_id)

    def test_deep_json_is_refused_with_a_value_error(self):
        check = CheckBoard()
        self.addCleanup(check.close)
        self.assertTrue(check.fastpath_refuses(b"[" * 100000 + b"]" * 100000))

    def test_every_control_character_is_refused_in_a_path(self):
        # Review R103-3 (mutant R5): DEL was refused, but no test said so. The C1
        # range, U+0080 to U+009F, was let through although FASTPATH.md says control
        # characters are refused; this test came first, then the fix.
        controls = [chr(n) for n in (*range(32), *range(127, 160))]
        for char in controls:
            with self.subTest(char=hex(ord(char))), self.assertRaises(ValueError):
                fastpath.path_segments(f"c{char}d/")
        for char in ("\u00a0", "\u00e9", " ", "~"):
            with self.subTest(char=hex(ord(char))):
                self.assertEqual(fastpath.path_segments(f"c{char}d/"), (f"c{char}d",))

    def test_messages_name_the_task(self):
        cases = [
            (setter("C", "depends_on", ["Z"]), "C.*Z|Z.*C"),
            (setter("B", "depends_on", ["C"]), "cycle"),
            (setter("C", "status", "approved"), "C"),
            (setter("A", "proposed_reviewer", "Claude"), "A"),
            (setter("C", "allowed_paths", ["../c/"]), "C"),
        ]
        for change, pattern in cases:
            value = small()
            change({t["id"]: t for t in value["tasks"]}, value)
            with self.subTest(pattern=pattern), self.assertRaisesRegex(ValueError, pattern):
                fastpath.validate_board(value)


if __name__ == "__main__":
    unittest.main()
