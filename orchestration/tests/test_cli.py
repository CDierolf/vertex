"""The command: what it prints and returns, that board.json is never written,
that the store must lie outside every git checkout, and that the module has no
way to start a process, open a connection or write a file other than its
SQLite store."""
from __future__ import annotations

import ast
import contextlib
import io
import json
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path
from unittest import mock

from support import (BASE, BOARD, HEAD, NEXT, ORCHESTRATION, REPO, board,
                     fastpath, frozen_board, task)
from test_gate import evidence

SOURCE = ORCHESTRATION / "fastpath.py"


def run(*argv):
    """main(argv) in this process: (exit status, parsed stdout or None, stderr)."""
    out, err = io.StringIO(), io.StringIO()
    with contextlib.redirect_stdout(out), contextlib.redirect_stderr(err):
        try:
            status = fastpath.main([str(a) for a in argv])
        except SystemExit as stop:
            status = stop.code
    text = out.getvalue()
    return status, json.loads(text) if text else None, err.getvalue()


class Command(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory(prefix="vtx033-cli-")
        self.addCleanup(self.tmp.cleanup)
        self.dir = Path(self.tmp.name)
        self.state = self.dir / "state.sqlite"
        self.board = self.dir / "board.json"
        self.board.write_text(json.dumps(board(task("A"), task("B"))), encoding="utf-8")

    def test_validate_and_plan_on_the_frozen_board(self):
        frozen = self.dir / "frozen.json"
        frozen.write_text(json.dumps(frozen_board()), encoding="utf-8")
        status, out, _ = run("--board", frozen, "validate")
        self.assertEqual((status, out["validated"], out["longest_chain"]), (0, 33, 21))
        status, out, _ = run("--board", frozen, "plan")
        self.assertEqual(status, 0)
        self.assertEqual(out, json.loads(json.dumps(fastpath.plan(frozen_board()))))

    def test_a_new_store_is_its_owners_alone_and_the_umask_comes_back(self):
        # Written after the code (VTX-033 handoff): the claim tokens live in this file.
        import os
        before = os.umask(0o022)
        try:
            self.assertEqual(run("--state", self.state, "plan")[0], 0)
            self.assertEqual(os.umask(0o022), 0o022)
        finally:
            os.umask(before)
        self.assertEqual(self.state.stat().st_mode & 0o077, 0)

    def test_the_live_board_is_never_written(self):
        before, stat = BOARD.read_bytes(), BOARD.stat()
        for argv in (["validate"], ["plan"], ["--state", self.state, "plan"],
                     ["--state", self.state, "status"], ["--state", self.state, "recover", "--mark"]):
            with self.subTest(argv=argv):
                self.assertEqual(run(*argv)[0], 0)
        self.assertEqual(BOARD.read_bytes(), before)
        self.assertEqual((BOARD.stat().st_mtime_ns, BOARD.stat().st_ino),
                         (stat.st_mtime_ns, stat.st_ino))

    def test_a_whole_round_through_the_command(self):
        common = ["--board", self.board, "--state", self.state]
        status, out, _ = run(*common, "claim", "--task", "A", "--worker", "implementer",
                             "--head", HEAD, "--base", BASE)
        self.assertEqual((status, out["claimed"]), (0, True))
        token = out["token"]
        status, out, err = run(*common, "claim", "--task", "A", "--worker", "second",
                               "--head", HEAD, "--base", BASE)
        self.assertEqual((status, out), (2, None))
        self.assertIn("claimed in the store", err)
        event = [*common, "event", "--task", "A", "--token", token, "--head", HEAD]
        self.assertEqual(run(*event, "--kind", "tests_failed", "--key", "k1")[1]["state"], "rework")
        out = run(*event, "--kind", "new_revision", "--key", "k2", "--next-head", NEXT)[1]
        self.assertEqual((out["state"], out["head"]), ("testing", NEXT))
        status, out, _ = run(*common, "status")
        self.assertEqual(out["claims"][0]["status"], "testing")
        self.assertEqual(out["disagreements"], [])
        status, out, _ = run(*common, "plan")
        self.assertEqual([h["task"] for h in out["held"]], ["A"])
        status, out, _ = run(*common, "status")
        self.assertEqual(out["board"]["lanes_in_use"], 1)
        self.assertEqual(out["store"]["failed_rounds"], {"A": {"tests": 1, "review": 0}})
        self.assertIn("not_available", out)

    def test_recover_and_release_through_the_command(self):
        common = ["--board", self.board, "--state", self.state]
        token = run(*common, "claim", "--task", "A", "--worker", "w", "--head", HEAD,
                    "--base", BASE)[1]["token"]
        status, out, _ = run(*common, "recover")
        self.assertEqual(status, 0)
        self.assertEqual([(c["task"], c["status"], c["lease_expired"]) for c in out["claims"]],
                         [("A", "leased", False)])
        status, out, err = run(*common, "release", "--task", "A", "--reason", "lost")
        self.assertEqual((status, out), (2, None))
        self.assertIn("needs_reconcile", err)
        run(*common, "event", "--task", "A", "--token", token, "--head", HEAD,
            "--kind", "reconcile_required", "--key", "park")
        status, out, _ = run(*common, "release", "--task", "A", "--reason", "lost")
        self.assertEqual((status, out["state"]), (0, "released"))

    def test_release_from_blocked_follows_the_board(self):
        # Review R103-4, written before the release from blocked existed.
        common = ["--board", self.board, "--state", self.state]
        token = run(*common, "claim", "--task", "A", "--worker", "w", "--head", HEAD,
                    "--base", BASE)[1]["token"]
        for key, kind, head, extra in (("f1", "tests_failed", HEAD, []),
                                       ("r1", "new_revision", HEAD, ["--next-head", NEXT]),
                                       ("f2", "tests_failed", NEXT, [])):
            status, out, _ = run(*common, "event", "--task", "A", "--token", token, "--head",
                                 head, "--kind", kind, "--key", key, *extra)
        self.assertEqual((status, out["state"]), (0, "blocked"))
        marked = self.dir / "marked.json"
        marked.write_text(json.dumps(board(task("A", status="blocked"), task("B"))),
                          encoding="utf-8")
        status, out, err = run("--board", marked, "--state", self.state, "release",
                               "--task", "A", "--reason", "owner: one more try")
        self.assertEqual((status, out), (2, None))
        self.assertIn("ready or in progress", err)
        status, out, _ = run(*common, "release", "--task", "A", "--reason", "owner: one more try")
        self.assertEqual((status, out["state"]), (0, "released"))
        status, out, _ = run(*common, "plan")
        self.assertEqual([p["task"] for p in out["planned"]], ["A", "B"])

    def test_only_claim_prints_the_token(self):
        # Written after the code, with the list of defects: no test noticed a token shown.
        common = ["--board", self.board, "--state", self.state]
        token = run(*common, "claim", "--task", "A", "--worker", "w", "--head", HEAD,
                    "--base", BASE)[1]["token"]
        for argv in (["status"], ["plan"], ["recover"], ["recover", "--mark"]):
            with self.subTest(argv=argv):
                status, out, _ = run(*common, *argv)
                self.assertEqual(status, 0)
                self.assertNotIn(token, json.dumps(out))

    def test_ttl_and_slots_on_the_command_line(self):
        # Written after the code: the other tests give both values to the functions alone.
        common = ["--board", self.board, "--state", self.state]
        claim = ["claim", "--task", "A", "--worker", "w", "--head", HEAD, "--base", BASE]
        clock = mock.Mock(time=lambda: 1000.0)
        with mock.patch.object(fastpath, "time", clock):
            status, out, err = run(*common, *claim, "--ttl", "0")
            self.assertEqual((status, out), (2, None))
            self.assertRegex(err, r"\Afastpath: refused: the lease must last .+\n\Z")
            token = run(*common, *claim, "--ttl", "100")[1]["token"]
            self.assertEqual(run(*common, "status")[1]["claims"][0]["lease_until"], 1100)
            clock.time = lambda: 1050.0
            renew = ["event", "--task", "A", "--token", token, "--head", HEAD, "--kind", "renew",
                     "--key", "r1"]
            status, out, err = run(*common, *renew, "--ttl", "5")
            self.assertEqual((status, out), (2, None))
            self.assertIn("unrecognized arguments: --ttl 5", err)
            self.assertEqual(run(*common, *renew)[0], 0)
            self.assertEqual(run(*common, "status")[1]["claims"][0]["lease_until"], 1150)
        status, out, _ = run("--board", self.board, "plan", "--slots", "1")
        self.assertEqual((status, out["lanes"]["limit"]), (0, 1))
        self.assertEqual([p["task"] for p in out["planned"]], ["A"])
        self.assertEqual(out["queued"], [{"task": "B", "reason": "no free lane"}])
        out = run(*common, "plan", "--slots", "1")[1]  # with the claim on A in the store
        self.assertEqual(out["lanes"], {"limit": 1, "in_use": 1, "free": 0})
        self.assertEqual(out["queued"], [{"task": "B", "reason": "no free lane"}])
        status, out, err = run("--board", self.board, "plan", "--slots", "4")
        self.assertEqual((status, out), (2, None))
        self.assertRegex(err, r"\Afastpath: refused: slots must be .+\n\Z")
        status, out, err = run(*common, *claim, "--slots", "1")
        self.assertEqual((status, out), (2, None))
        self.assertIn("unrecognized arguments: --slots 1", err)

    def test_an_event_reads_no_board(self):
        # The prober's P11: the claim's own lease and head decide, not a board.json.
        token = run("--board", self.board, "--state", self.state, "claim", "--task", "A",
                    "--worker", "w", "--head", HEAD, "--base", BASE)[1]["token"]
        status, out, _ = run("--board", self.dir / "absent.json", "--state", self.state, "event",
                             "--task", "A", "--token", token, "--head", HEAD, "--kind", "renew",
                             "--key", "r1")
        self.assertEqual((status, out["state"]), (0, "leased"))

    def test_a_board_the_fast_path_refuses_refuses_a_release(self):
        common = ["--board", self.board, "--state", self.state]
        token = run(*common, "claim", "--task", "A", "--worker", "w", "--head", HEAD,
                    "--base", BASE)[1]["token"]
        run(*common, "event", "--task", "A", "--token", token, "--head", HEAD,
            "--kind", "reconcile_required", "--key", "park")
        broken = self.dir / "broken.json"
        broken.write_text('{"schema_version": 1, "tasks": [{"id": "A"}]}', encoding="utf-8")
        status, out, err = run("--board", broken, "--state", self.state, "release",
                               "--task", "A", "--reason", "checked")
        self.assertEqual((status, out), (2, None))
        self.assertIn("title", err)
        self.assertEqual(run(*common, "status")[1]["claims"][0]["status"], "needs_reconcile")

    def test_gate_command(self):
        good = self.dir / "good.json"
        good.write_text(json.dumps(evidence()), encoding="utf-8")
        status, out, _ = run("gate", "--evidence", good)
        self.assertEqual((status, out["advice"], out["issues"]), (0, "CANDIDATE_ONLY", []))
        bad = self.dir / "bad.json"
        record = evidence()
        record["review"]["posted"] = False
        bad.write_text(json.dumps(record), encoding="utf-8")
        status, out, _ = run("gate", "--evidence", bad)
        self.assertEqual((status, out["advice"]), (2, "BLOCKED"))
        self.assertEqual([i["line"] for i in out["issues"]], [1])
        self.assertIn("advice", out["warning"])

    def test_refusals_print_one_line_and_no_traceback(self):
        broken = self.dir / "broken.json"
        broken.write_text('{"schema_version": 1, "tasks": [{"id": "A"}]}', encoding="utf-8")
        for argv in (["--board", broken, "validate"], ["--board", broken, "plan"],
                     ["--board", self.dir / "missing.json", "validate"],
                     ["--state", REPO / "state.sqlite", "status"],
                     ["status"]):
            with self.subTest(argv=argv):
                status, out, err = run(*argv)
                self.assertEqual((status, out), (2, None))
                self.assertRegex(err, r"\Afastpath: refused: .+\n\Z")
        self.assertFalse((REPO / "state.sqlite").exists())


class StatePath(unittest.TestCase):
    def test_outside_every_checkout(self):
        with tempfile.TemporaryDirectory(prefix="vtx033-state-") as tmp:
            outside = Path(tmp) / "s.sqlite"
            self.assertEqual(fastpath.state_path(str(outside)), outside.resolve())
            checkout = Path(tmp) / "other"
            (checkout / ".git").mkdir(parents=True)
            (checkout / "deep").mkdir()
            for path in (REPO / "x.sqlite", ORCHESTRATION / "tests" / "x.sqlite",
                         REPO / ".." / REPO.name / "x.sqlite", checkout / "deep" / "x.sqlite",
                         checkout / "x.sqlite", Path(tmp) / "absent" / "x.sqlite"):
                with self.subTest(path=path), self.assertRaises(ValueError):
                    fastpath.state_path(str(path))


class AsAProgram(unittest.TestCase):
    def test_python_runs_it_on_the_live_board(self):
        done = subprocess.run([sys.executable, "-I", "-B", str(SOURCE), "validate"],
                              capture_output=True, text=True, timeout=60, check=False)
        self.assertEqual(done.returncode, 0, done.stderr)
        self.assertEqual(json.loads(done.stdout)["validated"],
                         len(json.loads(BOARD.read_text(encoding="utf-8"))["tasks"]))


ALLOWED_IMPORTS = {"__future__", "argparse", "json", "os", "pathlib", "re", "secrets",
                   "sqlite3", "sys", "time", "typing", "contextlib"}
FORBIDDEN_NAMES = {
    "open", "eval", "exec", "compile", "__import__", "breakpoint", "input",
    "system", "popen", "fork", "forkpty", "kill", "killpg", "posix_spawn", "posix_spawnp",
    "spawnl", "spawnle", "spawnlp", "spawnlpe", "spawnv", "spawnve", "spawnvp", "spawnvpe",
    "execl", "execle", "execlp", "execlpe", "execv", "execve", "execvp", "execvpe",
    "unlink", "remove", "rmdir", "removedirs", "rename", "renames", "truncate",
    "write_text", "write_bytes", "mkdir", "makedirs", "touch", "chmod", "chown",
    "symlink_to", "hardlink_to", "link", "symlink", "subprocess", "socket", "urllib",
    "http", "urlopen", "request", "ctypes", "importlib", "multiprocessing", "threading",
}


class NoSideEffects(unittest.TestCase):
    """Read from the source: what the module could do, on every path."""

    @classmethod
    def setUpClass(cls):
        cls.tree = ast.parse(SOURCE.read_text(encoding="utf-8"))

    def test_imports(self):
        found = set()
        for node in ast.walk(self.tree):
            if isinstance(node, ast.Import):
                found |= {alias.name.split(".")[0] for alias in node.names}
            elif isinstance(node, ast.ImportFrom):
                found.add((node.module or "").split(".")[0])
        self.assertLessEqual(found, ALLOWED_IMPORTS)

    def test_no_name_that_runs_writes_or_connects(self):
        names = {node.id for node in ast.walk(self.tree) if isinstance(node, ast.Name)}
        names |= {node.attr for node in ast.walk(self.tree) if isinstance(node, ast.Attribute)}
        self.assertEqual(names & FORBIDDEN_NAMES, set())

    def test_os_only_for_umask_and_sqlite_connected_once(self):
        uses = [node.attr for node in ast.walk(self.tree) if isinstance(node, ast.Attribute)
                and isinstance(node.value, ast.Name) and node.value.id == "os"]
        self.assertEqual(set(uses), {"umask"})
        connects = [node for node in ast.walk(self.tree) if isinstance(node, ast.Attribute)
                    and node.attr == "connect"]
        self.assertEqual(len(connects), 1)


if __name__ == "__main__":
    unittest.main()
