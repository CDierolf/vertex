"""Runs the conformance fixtures against one `vertex` executable.

    orchestration/capped python3 -I tests/conformance/run.py PATH-TO-VERTEX

It takes the executable it is given and never builds one. The first line has
the SHA-256 of that executable, so that a report names the bytes that ran.
What a fixture is and what is compared: `FIXTURES.md`.

Conformance is passed on the official executable and with this repository's
fixtures only. The recipe that builds that executable says whether the one
given is it. On another, such as a `cargo build` during development, the
fixtures run just the same, and the run says NOT CONFORMANCE.

It runs two sets, each with a line of counts of its own before the last line:
the conformance fixtures, and those with two errors, which section 6.2 of the
specification keeps out of the conformance suite.

Exit status:
  0  every fixture of both sets ran and passed, on the official executable
  1  a fixture of either set failed, or none of a set ran
  2  nothing can be said: a wrong command line, a file among the fixtures
     that is not one, more or fewer fixtures of the repository's than
     `counts.txt` states, or an executable that changed during the run
  3  no fixture failed, but some were skipped; each is counted and named
  4  every fixture ran and passed, and that is not conformance: the
     executable is not the official one or could not be checked, or the
     fixtures are not the repository's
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

PASSED, FAILED, REFUSED, INCOMPLETE, NOT_CONFORMANCE = 0, 1, 2, 3, 4
WORDS = {PASSED: "PASSED", FAILED: "FAILED", INCOMPLETE: "INCOMPLETE", NOT_CONFORMANCE: "NOT CONFORMANCE"}
GRAVEST = (PASSED, NOT_CONFORMANCE, INCOMPLETE, FAILED)  # the last one decides
FIXTURES, TWO_ERRORS, COUNTS = HERE / "fixtures", HERE / "two-errors", HERE / "counts.txt"
SECONDS = 60.0
# A file of the kernel that reports the size 0 and contains one line.
NO_SIZE, ITS_CONTENT = "/proc/sys/kernel/ostype", b"Linux\n"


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
    miscounts = _miscounts((FIXTURES, options.fixtures, fixtures), (TWO_ERRORS, options.two_errors, two_errors))
    if miscounts:
        print(f"result: REFUSED; {'; '.join(miscounts)}; none was run")
        return REFUSED
    executable = official.verdict(vertex, options.time_limit)
    runner = Runner(vertex, options.time_limit)
    counts = _run(fixtures, runner)
    counts_apart = _run(two_errors, Runner(vertex, options.time_limit))
    if _digest(vertex) != digest:
        print("result: REFUSED; the executable changed during the run")
        return REFUSED
    ours = options.fixtures.resolve() == FIXTURES and options.two_errors.resolve() == TWO_ERRORS
    notes = [f"traps run again: {runner.trap_runs[Stderr.CLOSED]} with standard error closed, "
             f"{runner.trap_runs[Stderr.BROKEN_PIPE]} with a broken pipe", f"executable: {executable.words}"]
    if not ours:
        notes.append("fixtures: NOT THE REPOSITORY'S")
    _name_again(counts, counts_apart)
    status = _result("conformance fixtures", counts, notes, PASSED if executable.official and ours else NOT_CONFORMANCE)
    status_apart = _result("two errors, never counted as conformance", counts_apart)
    return _end(status, status_apart, digest)


def _options():
    parser = argparse.ArgumentParser(description="Runs the conformance fixtures against one vertex executable.")
    parser.add_argument("vertex", help="the executable to test")
    parser.add_argument("--fixtures", type=pathlib.Path, default=FIXTURES,
                        help="the directory of the conformance fixtures (default: the one beside this file)")
    parser.add_argument("--two-errors", type=pathlib.Path, default=TWO_ERRORS,
                        help="the directory of the fixtures with two errors (default: the one beside this file)")
    parser.add_argument("--time-limit", type=float, default=SECONDS, metavar="SECONDS",
                        help="how long one process may run (default: %(default)g)")
    return parser.parse_args()


def _miscounts(*sets):
    """Each of the repository's own sets that has another number of fixtures
    than `counts.txt` states. A fixture that is lost fails nothing, so only
    its number can tell. Another directory is no conformance in any case."""
    try:
        stated = fixture.stated_counts(COUNTS)
    except (fixture.Malformed, ValueError, OSError) as reason:
        return [f"{COUNTS.name}: {reason}"]
    return [f"{own.name}/ has {len(found)} fixtures, and {COUNTS.name} says {stated[own.name]}"
            for own, given, found in sets if given.resolve() == own and len(found) != stated[own.name]]


def _run(fixtures, runner):
    """Runs every fixture and prints a line for each. Returns the names of
    those that passed, that failed and that were skipped."""
    counts = {"passed": [], "failed": [], "skipped": []}
    for one in fixtures:
        if not _available(one.needs):
            counts["skipped"].append(one.name)
            print(f"skip  {one.name}: needs {one.needs}")
            continue
        faults = runner.problems(one)
        counts["failed" if faults else "passed"].append(one.name)
        print(f"{'FAIL' if faults else 'pass'}  {one.name}")
        for fault in faults:
            print(f"      {fault}")
        if faults:
            print()
        sys.stdout.flush()
    return counts


def _name_again(*sets):
    """One line with the names of all that failed, and one with all that were
    skipped. Theirs may be hundreds of lines further up, and whoever shows
    the end of the output only, as `checks.sh` does, would not have them."""
    for how in ("failed", "skipped"):
        names = [name for counts in sets for name in counts[how]]
        if names:
            print(f"{how}: {', '.join(names)}")


def _available(need):
    if need is None:
        return True
    if need == "an ordinary user":
        return os.geteuid() != 0
    if need == "/dev/full":
        return os.path.exists(need) and stat.S_ISCHR(os.stat(need).st_mode)
    if need == NO_SIZE:
        path = pathlib.Path(need)
        return path.is_file() and path.stat().st_size == 0 and path.read_bytes() == ITS_CONTENT
    return False


def _result(name, counts, notes=(), at_best=PASSED):
    """Prints the line of one set and gives its status, which is `at_best`
    when every fixture ran and passed."""
    passed, failed, skipped = (len(counts[how]) for how in ("passed", "failed", "skipped"))
    ran = passed + failed
    status = FAILED if failed or not ran else INCOMPLETE if skipped else at_best
    print("; ".join([f"{name}: {WORDS[status]}{'' if ran else ', no fixture ran'}",
                     f"{ran} of {ran + skipped} fixtures ran, {passed} passed, {failed} failed, {skipped} skipped", *notes]))
    return status


def _end(conformance, two_errors, digest):
    """Prints the last line, for the run, and gives its status."""
    status = max(conformance, two_errors, key=GRAVEST.index)
    where = f"; on the official executable, sha-256 {digest}" if status == PASSED else ""
    print(f"result: {WORDS[status]}; conformance fixtures {WORDS[conformance]}, two errors {WORDS[two_errors]}{where}")
    return status


def _digest(path):
    with open(path, "rb") as file:
        return hashlib.file_digest(file, "sha256").hexdigest()


if __name__ == "__main__":
    sys.exit(main())
