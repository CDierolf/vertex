"""Mutation check: applies deliberate defects one at a time and reports the
ones no test notices.

    cd <a scratch worktree of the revision under test>
    python3 -I orchestration/mutate.py --list mutations.json --filter ir::lower

The list is a JSON array of objects:

    {"name": "a store earlier in the block does not count",
     "file": "compiler/ir/initialization/mod.rs",
     "old": "&& stored_in[slot.0] != number + 1\\n",
     "new": ""}

`old` must occur exactly once in the file.

It refuses to run anywhere but in a clean, linked git worktree, because it
edits the files it is run on: a run that is cut off must not leave a defect
in a checkout anybody works in. The worktree is put back with git before
every mutation and at the end, also when the run is stopped by a signal.
Every test run has limits on memory, time, build jobs and test threads.

What is printed for each mutation:

    caught     a test failed, or the run hit a limit (a defect that hangs or
               exhausts memory is a caught defect)
    SURVIVED   every test passed: a missing test, or a change that makes no
               difference, and the handoff must say which and why
    NOCOMPILE  the change does not compile: not a mutation, rewrite it
    NOAPPLY    `old` does not occur exactly once: the list is out of date
"""

import argparse
import json
import os
import pathlib
import resource
import signal
import subprocess
import sys


def git(*arguments):
    return subprocess.run(["git", *arguments], capture_output=True, text=True, check=True).stdout.strip()


def refuse_unless_scratch():
    root = pathlib.Path(git("rev-parse", "--show-toplevel"))
    own = pathlib.Path(git("rev-parse", "--absolute-git-dir"))
    shared = pathlib.Path(git("rev-parse", "--path-format=absolute", "--git-common-dir"))
    if own == shared:
        sys.exit(
            "mutate.py: this is the primary checkout. Make a scratch copy:\n"
            "  git worktree add --detach <scratch directory> <revision>"
        )
    if git("status", "--porcelain"):
        sys.exit("mutate.py: the worktree has uncommitted changes; commit or discard them first.")
    return root


def restore(root):
    subprocess.run(["git", "checkout", "-q", "--", "."], cwd=root, check=True)


def limited(memory):
    def apply():
        os.setsid()
        resource.setrlimit(resource.RLIMIT_AS, (memory, memory))
        os.nice(10)
    return apply


def run_tests(root, command, memory, seconds):
    """`passed`, `failed`, `hang` or `nocompile` for one run of the tests."""
    process = subprocess.Popen(
        command, cwd=root, stdout=subprocess.DEVNULL, stderr=subprocess.PIPE,
        text=True, preexec_fn=limited(memory),
    )
    try:
        _, errors = process.communicate(timeout=seconds)
    except subprocess.TimeoutExpired:
        os.killpg(process.pid, signal.SIGKILL)
        process.communicate()
        return "hang"
    finally:
        if process.poll() is None:
            os.killpg(process.pid, signal.SIGKILL)
    if "could not compile" in errors:
        return "nocompile"
    return "passed" if process.returncode == 0 else "failed"


def main():
    parser = argparse.ArgumentParser(description="Mutation check in a scratch worktree, with limits.")
    parser.add_argument("--list", required=True, help="JSON file of mutations")
    parser.add_argument("--filter", default="", help="test name filter given to cargo test")
    parser.add_argument("--package", default="vertex-compiler")
    parser.add_argument("--only", default="", help="run only mutations whose name contains this")
    parser.add_argument("--memory-gib", type=int, default=6)
    parser.add_argument("--seconds", type=int, default=240, help="limit for one run of the tests")
    arguments = parser.parse_args()

    root = refuse_unless_scratch()
    mutations = json.loads(pathlib.Path(arguments.list).read_text(encoding="utf-8"))
    command = ["cargo", "test", "-j", "4", "--locked", "-p", arguments.package, "--lib", "--quiet"]
    command += [arguments.filter] if arguments.filter else []
    command += ["--", "--test-threads=4"]
    memory = arguments.memory_gib * 1024 ** 3

    def stop(*_):
        raise SystemExit(1)
    for number in (signal.SIGTERM, signal.SIGHUP, signal.SIGINT):
        signal.signal(number, stop)

    counts = {"caught": 0, "survived": 0, "broken": 0}
    try:
        if run_tests(root, command, memory, arguments.seconds) != "passed":
            sys.exit("mutate.py: the tests do not pass before any mutation; nothing was run.")
        for mutation in mutations:
            name = mutation["name"]
            if arguments.only not in name:
                continue
            restore(root)
            path = root / mutation["file"]
            original = path.read_text(encoding="utf-8")
            if original.count(mutation["old"]) != 1 or mutation["old"] == mutation["new"]:
                print(f"NOAPPLY   {name}", flush=True)
                counts["broken"] += 1
                continue
            path.write_text(original.replace(mutation["old"], mutation["new"]), encoding="utf-8")
            outcome = run_tests(root, command, memory, arguments.seconds)
            if outcome == "nocompile":
                print(f"NOCOMPILE {name}", flush=True)
                counts["broken"] += 1
            elif outcome == "passed":
                print(f"SURVIVED  {name}", flush=True)
                counts["survived"] += 1
            else:
                print(f"caught    {name}" + (" (hit the time limit)" if outcome == "hang" else ""), flush=True)
                counts["caught"] += 1
    finally:
        restore(root)
    total = sum(counts.values())
    print(
        f"{counts['caught']} caught, {counts['survived']} survived, "
        f"{counts['broken']} not applying or not compiling, of {total} run at {git('rev-parse', '--short', 'HEAD')}",
        flush=True,
    )
    return 1 if counts["broken"] else 0


if __name__ == "__main__":
    sys.exit(main())
