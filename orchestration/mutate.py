"""Mutation check: applies deliberate defects one at a time and reports the
ones no test notices.

    cd <a scratch worktree of the revision under test>
    python3 -I orchestration/mutate.py --list mutations.json --filter ir::lower

The list is a JSON array of objects:

    {"name": "a store earlier in the block does not count",
     "file": "compiler/ir/initialization/mod.rs",
     "old": "&& stored_in[slot.0] != number + 1\\n",
     "new": ""}

`old` must occur exactly once in the file, and the file must be one git
tracks inside the worktree.

It edits the files it is run on, so it refuses to run anywhere but in a
scratch copy: a linked git worktree with a detached HEAD and no uncommitted
change, none in a file that git is told not to look at either. A run that
is cut off must not leave a defect in a checkout anybody works in, and
nobody works on a detached HEAD. The worktree is put back with git before
every mutation and at the end, also when the run is stopped by a signal.
(Nothing can put it back after SIGKILL or a power cut: remove a scratch copy
whose run ended that way.)

It builds into `target/` of the scratch copy and nowhere else. Cargo reuses
a build made from another worktree when the files it looks at are older, so
a shared target directory can hand a mutant to the next test run of a clean
checkout.

Every test run has limits on memory, time, build jobs and test threads.
The first run, without a mutation, builds everything and may take up to
four times `--seconds`; a whole list takes many minutes. Start it in the
background and read its output when it ends.

What is printed for each mutation:

    caught     a test failed, or the run hit a limit (a defect that hangs or
               exhausts memory is a caught defect; the line says which)
    SURVIVED   every test passed: a missing test, or a change that makes no
               difference, and the handoff must say which and why
    NOCOMPILE  the change does not compile: not a mutation, rewrite it
    NOAPPLY    `old` does not occur exactly once: the list is out of date
"""

import argparse
import json
import os
import pathlib
import re
import resource
import shutil
import signal
import subprocess
import sys
import time


def run_git(*arguments, **options):
    """Runs git with these of the caller's variables and no other.
    GIT_WORK_TREE, GIT_DIR and GIT_INDEX_FILE name another worktree or its
    files, and this run discards what is not committed in the one git finds."""
    kept = {name: os.environ[name] for name in ("PATH", "HOME") if name in os.environ}
    return subprocess.run(["git", *arguments], env={**kept, "LC_ALL": "C"}, **options)


def git(*arguments, **options):
    """What git prints, but for the line break it ends with. Nothing else is
    taken off: a worktree's name may end in a space or a line break, and
    without it the name is that of the directory beside it."""
    printed = run_git(*arguments, capture_output=True, check=True, **options).stdout
    return os.fsdecode(printed).removesuffix("\n")


def refuse_unless_scratch():
    root = pathlib.Path(git("rev-parse", "--show-toplevel"))
    here = pathlib.Path.cwd()
    nearest = next((place for place in (here, *here.parents) if (place / ".git").exists()), None)
    if root.resolve() != nearest:
        # The configuration can name another (core.worktree), and that one may
        # also be the checkout in which this worktree lies.
        sys.exit(f"mutate.py: git speaks of {str(root)!r}, and this was started in {str(here)!r}.")
    own = pathlib.Path(git("rev-parse", "--absolute-git-dir"))
    shared = pathlib.Path(git("rev-parse", "--path-format=absolute", "--git-common-dir"))
    scratch = "Make a scratch copy:\n  git worktree add --detach <scratch directory> <revision>"
    if own == shared:
        sys.exit(f"mutate.py: this is the primary checkout. {scratch}")
    on_a_branch = run_git("symbolic-ref", "-q", "HEAD", capture_output=True, check=False)
    if on_a_branch.returncode == 0:
        sys.exit(f"mutate.py: this worktree is on a branch, so somebody may work in it. {scratch}")
    if git("status", "--porcelain"):
        sys.exit("mutate.py: the worktree has uncommitted changes; commit or discard them first.")
    # A small letter: assumed unchanged. S: left out of the working tree.
    # `git status` is silent about both, and git lists from where it runs.
    if hidden := re.findall(r"^(?:[a-z]|S) (.*)$", git("ls-files", "-v", cwd=root), re.M):
        sys.exit(f"mutate.py: git is told not to look for changes in {hidden[0]!r}, one of {len(hidden)} such "
                 "file(s), so this run cannot tell what it would discard.")
    return root


def restore(root):
    """Puts every tracked file back. A signal that arrives meanwhile is
    held, not lost: it stops the run as soon as the files are back."""
    signal.pthread_sigmask(signal.SIG_BLOCK, STOPPING)
    try:
        run_git("checkout", "-q", "--", ".", cwd=root, check=True)
    finally:
        signal.pthread_sigmask(signal.SIG_UNBLOCK, STOPPING)


def file_to_mutate(root, name):
    """The path of a file a mutation names, which must be a tracked file
    inside the worktree: a list must not be able to reach another checkout."""
    path = (root / name).resolve()
    inside = path.is_relative_to(root.resolve())
    tracked = inside and run_git(
        "ls-files", "--error-unmatch", "--", str(path), cwd=root, capture_output=True, check=False,
    ).returncode == 0
    if not tracked:
        sys.exit(f"mutate.py: {name!r} is not a tracked file inside {root}; nothing was changed by it.")
    return path


def tree_limit(memory):
    """A command prefix that limits the memory of a whole tree of processes,
    where the machine offers one. The limit on each process is set as well."""
    systemd_run = shutil.which("systemd-run")
    scope = [systemd_run, "--user", "--scope", "--quiet", "-p", f"MemoryMax={memory}", "-p", "MemorySwapMax=0", "--"]
    if systemd_run and subprocess.run(scope + ["true"], capture_output=True, check=False).returncode == 0:
        return scope
    return []


def limited(memory):
    def apply():
        os.setsid()
        resource.setrlimit(resource.RLIMIT_AS, (memory, memory))
        os.nice(10)
    return apply


def run_tests(root, command, memory, seconds):
    """`passed`, `failed`, `memory`, `hang` or `nocompile` for one run of
    the tests."""
    environment = dict(os.environ, CARGO_TARGET_DIR=str(root / "target"))
    process = subprocess.Popen(
        command, cwd=root, stdout=subprocess.PIPE, stderr=subprocess.STDOUT,
        text=True, preexec_fn=limited(memory), env=environment,
    )
    try:
        errors, _ = process.communicate(timeout=seconds)
    except subprocess.TimeoutExpired:
        os.killpg(process.pid, signal.SIGKILL)
        process.communicate()
        return "hang"
    finally:
        if process.poll() is None:
            os.killpg(process.pid, signal.SIGKILL)
    if "could not compile" in errors:
        return "nocompile"
    if process.returncode == 0:
        return "passed"
    out_of_memory = "memory allocation of" in errors or "SIGKILL" in errors or process.returncode < 0
    return "memory" if out_of_memory else "failed"


STOPPING = (signal.SIGTERM, signal.SIGHUP, signal.SIGINT)


def listen_for_stops():
    """A signal ends the run through the `finally` that restores the files."""
    def stop(*_):
        raise SystemExit(1)
    for number in STOPPING:
        signal.signal(number, stop)


def main():
    parser = argparse.ArgumentParser(description="Mutation check in a scratch worktree, with limits.")
    parser.add_argument("--list", required=True, help="JSON file of mutations")
    parser.add_argument("--filter", default="", help="test name filter given to cargo test")
    parser.add_argument(
        "--tests", default="-p vertex-compiler --lib",
        help="which tests cargo runs, as cargo test arguments (default: the compiler's unit tests)",
    )
    parser.add_argument("--only", default="", help="run only mutations whose name contains this")
    parser.add_argument("--memory-gib", type=int, default=6)
    parser.add_argument("--seconds", type=int, default=240, help="limit for one run of the tests")
    arguments = parser.parse_args()

    root = refuse_unless_scratch()
    mutations = json.loads(pathlib.Path(arguments.list).read_text(encoding="utf-8"))
    mutations = [mutation for mutation in mutations if arguments.only in mutation["name"]]
    paths = [file_to_mutate(root, mutation["file"]) for mutation in mutations]
    memory = arguments.memory_gib * 1024 ** 3
    command = tree_limit(memory) + ["cargo", "test", "-j", "4", "--locked", *arguments.tests.split(), "--quiet"]
    command += [arguments.filter] if arguments.filter else []
    command += ["--", "--test-threads=4"]

    counts = {"caught": 0, "survived": 0, "broken": 0}
    try:
        listen_for_stops()
        started = time.monotonic()
        if run_tests(root, command, memory, 4 * arguments.seconds) != "passed":
            sys.exit("mutate.py: the tests do not pass before any mutation; nothing was run.")
        # Later runs only rebuild what a mutation changed, so they are quicker than this one.
        if time.monotonic() - started > arguments.seconds:
            sys.exit("mutate.py: the tests alone take longer than --seconds; a slow run would count as caught.")
        for mutation, path in zip(mutations, paths):
            name = mutation["name"]
            restore(root)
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
                limit = {"hang": " (hit the time limit)", "memory": " (hit the memory limit)"}.get(outcome, "")
                print(f"caught    {name}{limit}", flush=True)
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
