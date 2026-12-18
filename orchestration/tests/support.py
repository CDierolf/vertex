"""What the fast path's tests share: the live board, a frozen copy of the
board as it was at b8ce4aa, small boards built by hand, and check_board.py
run on a board of a test's choosing exactly as checks.sh runs it.

Run every test of this directory through orchestration/capped, with TMPDIR
outside the repository; several tests start processes:

    TMPDIR=/some/scratch orchestration/capped \
        python3 -I -B -m unittest discover -s orchestration/tests
"""
from __future__ import annotations

import copy
import json
import shutil
import subprocess
import sys
import tempfile
from pathlib import Path

ORCHESTRATION = Path(__file__).resolve().parents[1]
REPO = ORCHESTRATION.parent
BOARD = ORCHESTRATION / "tasks" / "board.json"
CHECK_BOARD = ORCHESTRATION / "check_board.py"
FROZEN = Path(__file__).resolve().parent / "board-b8ce4aa.json"
# sha256sum of orchestration/tasks/board.json at b8ce4aa, the base of VTX-033.
FROZEN_SHA256 = "91aeeaa1d1682d7c2a6712fe731c02d95790d0c4d84140b1effe99ce061e1ecc"

if str(ORCHESTRATION) not in sys.path:
    sys.path.insert(0, str(ORCHESTRATION))

import fastpath  # noqa: E402  (the module under test, found through the line above)

HEAD = "a" * 40
BASE = "b" * 40
NEXT = "c" * 40
LATER = "e" * 40


def live_board() -> dict:
    """The board on this checkout, whatever it says today."""
    return json.loads(BOARD.read_text(encoding="utf-8"))


def frozen_board() -> dict:
    """The board at b8ce4aa, which the hand-written expectations describe."""
    return json.loads(FROZEN.read_text(encoding="utf-8"))


def task(ident, paths=None, *, status="ready", deps=(), blocker=None, title=None):
    """One board task with every field check_board.py and the fast path read."""
    return {
        "id": ident,
        "title": f"task {ident}" if title is None else title,
        "status": status,
        "depends_on": list(deps),
        "allowed_paths": [f"area/{ident}/"] if paths is None else list(paths),
        "proposed_primary": "Claude",
        "proposed_reviewer": "Claude reviewer agent",
        "blocker": blocker,
    }


def board(*tasks) -> dict:
    """A board of schema version 1 holding the given tasks, in that order."""
    return {"schema_version": 1, "tasks": [copy.deepcopy(t) for t in tasks]}


def with_status(source: dict, **statuses) -> dict:
    """A copy of a board with some tasks' statuses changed (VTX_012="ready")."""
    changed = copy.deepcopy(source)
    wanted = {name.replace("_", "-"): value for name, value in statuses.items()}
    for item in changed["tasks"]:
        if item["id"] in wanted:
            item["status"] = wanted.pop(item["id"])
    if wanted:
        raise KeyError(f"no such tasks: {sorted(wanted)}")
    return changed


def ids(entries) -> list:
    """The task ids of a list of plan entries, in order."""
    return [entry["task"] for entry in entries]


class CheckBoard:
    """check_board.py, copied byte for byte beside a board.json of our own,
    and run as checks.sh runs it: python3 -I, its exit status the verdict."""

    def __init__(self):
        self._dir = tempfile.TemporaryDirectory(prefix="vtx033-cb-")
        root = Path(self._dir.name)
        shutil.copyfile(CHECK_BOARD, root / "check_board.py")
        (root / "tasks").mkdir()
        self.script = root / "check_board.py"
        self.board = root / "tasks" / "board.json"
        self.mine = root / "fastpath-board.json"

    def refuses(self, data: bytes) -> bool:
        """Whether check_board.py exits with a status other than 0."""
        self.board.write_bytes(data)
        run = subprocess.run([sys.executable, "-I", str(self.script)],
                             capture_output=True, timeout=60, check=False)
        return run.returncode != 0

    def fastpath_refuses(self, data: bytes) -> bool:
        """Whether the fast path refuses the same bytes. Anything it raises
        other than ValueError is a defect and reaches the test as an error."""
        self.mine.write_bytes(data)
        try:
            fastpath.validate_board(fastpath.load_json(self.mine))
        except ValueError:
            return True
        return False

    def close(self):
        """Removes the directory and everything in it."""
        self._dir.cleanup()


def encode(value) -> bytes:
    """JSON text of a value; lone surrogates come out as \\ud800 escapes."""
    return json.dumps(value).encode("ascii")
