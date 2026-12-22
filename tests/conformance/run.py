"""Runs the conformance fixtures against one `vertex` executable.

    orchestration/capped python3 -I tests/conformance/run.py PATH-TO-VERTEX

It takes the executable it is given and never builds one. The first line has
the SHA-256 of that executable, so that a report names the bytes that ran.
What a fixture is and what is compared: `FIXTURES.md`.

Exit status:
  0  every fixture ran and passed
  1  a fixture failed, or none ran
  2  nothing can be said: a wrong command line, a file among the fixtures
     that is not one, or an executable that changed during the run
  3  no fixture failed, but some were skipped; each is counted and named
"""

import argparse
import hashlib
import os
import pathlib
import stat
import sys

sys.dont_write_bytecode = True
HERE = pathlib.Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))

from runner import fixture, official  # noqa: E402  (Python runs with -I, which leaves this directory out)
from runner.check import Runner  # noqa: E402
from runner.process import Stderr  # noqa: E402

PASSED, FAILED, REFUSED, INCOMPLETE = 0, 1, 2, 3
SECONDS = 60.0


def main():
    options = _options()
    vertex = pathlib.Path(options.vertex).resolve()
    if not (vertex.is_file() and os.access(vertex, os.X_OK)):
        print(f"{options.vertex}: not an executable file", file=sys.stderr)
        return REFUSED
    if not options.fixtures.is_dir():
        print(f"{options.fixtures}: not a directory of fixtures", file=sys.stderr)
        return REFUSED
    digest = _digest(vertex)
    print(f"sha256: {digest} {vertex} ({vertex.stat().st_size} bytes)")
    fixtures, problems = fixture.read_all(options.fixtures)
    if problems:
        print("\n".join(problems), file=sys.stderr)
        print("result: REFUSED; these files are not fixtures, so none was run")
        return REFUSED
    runner = Runner(vertex, options.time_limit)
    counts = _run(fixtures, runner)
    if _digest(vertex) != digest:
        print("result: REFUSED; the executable changed during the run")
        return REFUSED
    return _result(counts, len(fixtures), runner.trap_runs, official.verdict(vertex))


def _options():
    parser = argparse.ArgumentParser(description="Runs the conformance fixtures against one vertex executable.")
    parser.add_argument("vertex", help="the executable to test")
    parser.add_argument("--fixtures", type=pathlib.Path, default=HERE / "fixtures",
                        help="the directory of the fixtures (default: the one beside this file)")
    parser.add_argument("--time-limit", type=float, default=SECONDS, metavar="SECONDS",
                        help="how long one process may run (default: %(default)g)")
    return parser.parse_args()


def _run(fixtures, runner):
    """Runs every fixture, prints a line for each, and counts them."""
    counts = {"passed": 0, "failed": 0, "skipped": 0}
    for one in fixtures:
        if not _available(one.needs):
            counts["skipped"] += 1
            print(f"skip  {one.name}: needs {one.needs}")
            continue
        faults = runner.problems(one)
        counts["failed" if faults else "passed"] += 1
        print(f"{'FAIL' if faults else 'pass'}  {one.name}")
        for fault in faults:
            print(f"      {fault}")
        if faults:
            print()
        sys.stdout.flush()
    return counts


def _available(need):
    if need is None:
        return True
    if need == "an ordinary user":
        return os.geteuid() != 0
    if need == "/dev/full":
        return os.path.exists(need) and stat.S_ISCHR(os.stat(need).st_mode)
    return False


def _result(counts, total, trap_runs, executable):
    """Prints the last line and gives the exit status."""
    ran = counts["passed"] + counts["failed"]
    if ran == 0:
        status, word = FAILED, "FAILED; no fixture ran"
    elif counts["failed"]:
        status, word = FAILED, "FAILED"
    elif counts["skipped"]:
        status, word = INCOMPLETE, "INCOMPLETE"
    else:
        status, word = PASSED, "PASSED"
    print(f"result: {word}; {ran} of {total} fixtures ran, {counts['passed']} passed, "
          f"{counts['failed']} failed, {counts['skipped']} skipped; "
          f"traps run again: {trap_runs[Stderr.CLOSED]} with standard error closed, "
          f"{trap_runs[Stderr.BROKEN_PIPE]} with a broken pipe; official executable: {executable}")
    return status


def _digest(path):
    with open(path, "rb") as file:
        return hashlib.file_digest(file, "sha256").hexdigest()


if __name__ == "__main__":
    sys.exit(main())
