"""The mutation check of orchestration/fastpath.py for CI: orchestration/mutate.py runs only
cargo test. Usage: mutate_fastpath.py REPOSITORY REVISION LIST TEMPORARY_DIRECTORY [WORKERS]

Each worker has a detached worktree of REVISION. It runs the whole suite there without a defect
first and last, and both runs must pass; between them it applies one defect at a time, runs the
suite, and puts the file back. The table names the tests that noticed each defect. It exits 1
when the list does not apply, when a run without a defect fails, when a defect survives that the
list does not call equivalent, when one that it does is noticed, and when a defect is not noticed
by the test that the list names for it. unittest names the tests that failed at its end. A suite
that dies before that names none, so the named test is then run alone, and the table says so."""
import json
import os
import pathlib
import queue
import re
import subprocess
import sys
import threading
import time

TARGET = "orchestration/fastpath.py"
SUITE = ["orchestration/capped", "python3", "-I", "-B", "-m", "unittest", "discover",
         "-s", "orchestration/tests"]
NOTICED = re.compile(r"^(?:FAIL|ERROR): (\w+) \(([\w.]+)\)", re.M)
LIMITS = {124: "time limit", 137: "stopped", 143: "stopped"}


def suite(tree, tmp, *only):
    """(exit status, the tests that failed, the last line) of one run: of the whole suite, or of
    the tests that -k selects."""
    environment = dict(os.environ, TMPDIR=str(tmp), VERTEX_SECONDS="150",
                       VERTEX_MEMORY_KB="3000000")
    run = subprocess.run([*SUITE, *only], cwd=tree, env=environment, stdout=subprocess.PIPE,
                         stderr=subprocess.STDOUT, text=True, errors="replace", check=False)
    names = []
    for test, where in NOTICED.findall(run.stdout):
        name = where.split(".")[-2] + "." + test if "." in where else test
        if name not in names:
            names.append(name)
    return run.returncode, names, (run.stdout.strip().splitlines() or [""])[-1]


def worker(number, revision, repository, base, work, results, broken):
    tree, tmp = base / f"w{number}", base / f"t{number}"
    tmp.mkdir()
    subprocess.run(["git", "-C", str(repository), "worktree", "add", "-q", "--detach", str(tree),
                    revision], check=True)
    target = tree / TARGET
    original = target.read_text(encoding="utf-8")
    status, names, last = suite(tree, tmp)
    print(f"worker {number}, no defect, first: exit {status}, {last}", flush=True)
    if status != 0:
        broken.append(f"worker {number}: the suite fails without a defect: {names}")
        return
    while True:
        try:
            index, mutation = work.get_nowait()
        except queue.Empty:
            break
        if original.count(mutation["old"]) != 1 or mutation["old"] == mutation["new"]:
            broken.append(f"does not apply: {mutation['name']}")
            continue
        target.write_text(original.replace(mutation["old"], mutation["new"]), encoding="utf-8")
        started = time.monotonic()
        status, names, last = suite(tree, tmp)
        wanted, alone = mutation.get("noticed_by"), False
        if wanted and status != 0 and not names:
            _, names, line = suite(tree, tmp, "-k", wanted)
            last, alone = f"the suite ended with: {last}; the test alone: {line}", True
        results[index] = (status, names, last, alone, time.monotonic() - started)
        target.write_text(original, encoding="utf-8")
    status, names, last = suite(tree, tmp)
    print(f"worker {number}, no defect, last: exit {status}, {last}", flush=True)
    if status != 0:
        broken.append(f"worker {number}: the suite fails without a defect at the end: {names}")


def main():
    repository, revision, listed, base = sys.argv[1:5]
    count = int(sys.argv[5]) if len(sys.argv) > 5 else 3
    mutations = json.loads(pathlib.Path(listed).read_text(encoding="utf-8"))
    base = pathlib.Path(base).resolve()
    work, results, broken = queue.Queue(), {}, []
    for item in enumerate(mutations):
        work.put(item)
    threads = [threading.Thread(target=worker, args=(n, revision, pathlib.Path(repository).resolve(),
                                                     base, work, results, broken))
               for n in range(count)]
    for thread in threads:
        thread.start()
    for thread in threads:
        thread.join()
    survived, checked = [], 0
    print("| Defect | Result | Seconds | Noticed by |\n|---|---|---|---|")
    for index, mutation in enumerate(mutations):
        if index not in results:
            print(f"| {mutation['name']} | NOT RUN | | |")
            continue
        status, names, last, alone, seconds = results[index]
        if status == 0:
            survived.append(mutation["name"])
        result = "**survived**" if status == 0 else LIMITS.get(status, "caught")
        if status == 0 and "equivalent" in mutation:
            result = "survived, equivalent"
            last = mutation["equivalent"]
        elif status == 0:
            broken.append(f"survived: {mutation['name']}")
        elif "equivalent" in mutation:
            broken.append(f"called equivalent, and noticed: {mutation['name']}: {names}")
        wanted = mutation.get("noticed_by")
        if wanted is not None:
            checked += 1
            names = sorted(names, key=lambda name: name != wanted)
            if wanted not in names:
                broken.append(f"not noticed by {wanted}: {mutation['name']}")
        shown = ", ".join(names[:3]) + (f" and {len(names) - 3} more" if len(names) > 3 else "")
        if alone:
            shown = f"{shown or 'no test'} ({last})"
        print(f"| {mutation['name']} | {result} | {seconds:.0f} | {shown or last} |")
    print(f"{len(mutations)} defects, {len(results)} run, {len(results) - len(survived)} noticed, "
          f"{len(survived)} survived: {survived}")
    print(f"{checked} of them name the test that has to notice them; "
          f"{sum('equivalent' in m for m in mutations)} are called equivalent")
    if broken or len(results) != len(mutations):
        sys.exit("\n".join(broken) or "some defects were not run")


if __name__ == "__main__":
    main()
