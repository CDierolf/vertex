"""Runs the conformance fixtures against one `vertex` executable.

    orchestration/capped python3 -I tests/conformance/run.py PATH-TO-VERTEX

It takes the executable it is given and never builds one. The first line has
the SHA-256 of that executable, so that a report names the bytes that ran.
What a fixture is and what is compared: `FIXTURES.md`.

It runs two sets, each with a line of counts of its own before the last line:
the conformance fixtures, and those with two errors, which section 6.2 of the
specification keeps out of the conformance suite.

Exit status:
  0  every fixture of both sets ran and passed
  1  a fixture of either set failed, or none of a set ran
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
WORDS = {PASSED: "PASSED", FAILED: "FAILED", INCOMPLETE: "INCOMPLETE"}
GRAVEST = (PASSED, INCOMPLETE, FAILED)  # the last one decides
SECONDS = 60.0


def main():
    options = _options()
    vertex = pathlib.Path(options.vertex).resolve()
    if not (vertex.is_file() and os.access(vertex, os.X_OK)):
        print(f"{options.vertex}: not an executable file", file=sys.stderr)
        return REFUSED
    for directory in (options.fixtures, options.two_errors):
        if not directory.is_dir():
            print(f"{directory}: not a directory of fixtures", file=sys.stderr)
            return REFUSED
    digest = _digest(vertex)
    print(f"sha256: {digest} {vertex} ({vertex.stat().st_size} bytes)")
    fixtures, problems = fixture.read_all(options.fixtures)
    two_errors, more_problems = fixture.read_all(options.two_errors, two_errors=True)
    problems += more_problems
    if problems:
        print("\n".join(problems), file=sys.stderr)
        print("result: REFUSED; these files are not fixtures, so none was run")
        return REFUSED
    runner = Runner(vertex, options.time_limit)
    counts = _run(fixtures, runner)
    counts_apart = _run(two_errors, Runner(vertex, options.time_limit))
    if _digest(vertex) != digest:
        print("result: REFUSED; the executable changed during the run")
        return REFUSED
    status = _result("conformance fixtures", counts,
                     f"; traps run again: {runner.trap_runs[Stderr.CLOSED]} with standard error closed, "
                     f"{runner.trap_runs[Stderr.BROKEN_PIPE]} with a broken pipe; "
                     f"official executable: {official.verdict(vertex)}")
    status_apart = _result("two errors, never counted as conformance", counts_apart)
    both = max(status, status_apart, key=GRAVEST.index)
    print(f"result: {WORDS[both]}; conformance fixtures {WORDS[status]}, two errors {WORDS[status_apart]}")
    return both


def _options():
    parser = argparse.ArgumentParser(description="Runs the conformance fixtures against one vertex executable.")
    parser.add_argument("vertex", help="the executable to test")
    parser.add_argument("--fixtures", type=pathlib.Path, default=HERE / "fixtures",
                        help="the directory of the conformance fixtures (default: the one beside this file)")
    parser.add_argument("--two-errors", type=pathlib.Path, default=HERE / "two-errors",
                        help="the directory of the fixtures with two errors (default: the one beside this file)")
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


def _result(name, counts, more=""):
    """Prints the line of one set and gives its status."""
    ran = counts["passed"] + counts["failed"]
    status = FAILED if counts["failed"] or not ran else INCOMPLETE if counts["skipped"] else PASSED
    print(f"{name}: {WORDS[status]}{'' if ran else ', no fixture ran'}; {ran} of {sum(counts.values())} fixtures ran, "
          f"{counts['passed']} passed, {counts['failed']} failed, {counts['skipped']} skipped{more}")
    return status


def _digest(path):
    with open(path, "rb") as file:
        return hashlib.file_digest(file, "sha256").hexdigest()


if __name__ == "__main__":
    sys.exit(main())
