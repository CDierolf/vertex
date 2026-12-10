# Engineering handoff — VTX-022, the native smoke test and a busy executable

Task ID: VTX-022
Primary: Claude (vertex-implementer agent)
Reviewer: Claude reviewer agent (a same-vendor agent review, not an independent one)
Branch: `fix/VTX-022-smoke-test-busy`
Base SHA: `cc83e29` (`main`), and `5567b58`, which adds the task
Head SHA: see `orchestration/tasks/board.json`, field `head_sha` of VTX-022 (`d37f4ec`, the reviewed and merged head, which contains a merge of `main`); the fix is `dce66a8`
Status: done, merged as `b4698b4`

## Scope and acceptance criteria
Board: `codegen::elf::tests::native_smoke_returns_120` no longer fails with ETXTBSY (text file busy) when another test thread forks while the test still has its executable open for writing. The failure is reproduced first, with counts, on the unchanged code; the same stress then shows none with the fix. Only test code changes: nothing the compiler does for a user changes.

Allowed paths: `compiler/codegen/elf/` and this file.

## Specification and ADR references
None: this is test code. The lock it uses, `FORKS`, came with VTX-010 (its handoff, "A race in the test harness, inherited from VTX-009").

## The defect and how it was found
The coordinator ran `orchestration/capped cargo test -q --locked -p vertex-compiler` 80 times on `main` while two other agents ran tests on the same machine. 2 of 80 failed, both in `native_smoke_returns_120`, both at the `unwrap` of `Command::new(&path).output()` with `Os { code: 26, kind: ExecutableFileBusy, message: "Text file busy" }`.

## The cause
The coordinator's diagnosis, which the stress below confirms:
- The test opened its executable for writing, wrote it, closed it, and then executed it.
- Other test threads start processes at the same time: the end-to-end harness runs up to four programs at once.
- A child gets a copy of every descriptor of the process when it is forked, close-on-exec or not, and keeps it until its own exec.
- If another thread forked while the file was open, and that child had not reached its exec when the test executed the file, the file was still open for writing in the child, and the kernel refused the exec with ETXTBSY.
- The harness's `spawn` has the same exposure and retries ETXTBSY up to 200 times, 5 ms apart. The smoke test did not retry. Taking `FORKS` shared around its exec (VTX-010) does not help: shared does not exclude the other threads' forks.

The stress shows the other threads' forks are the cause: with none, no failure in 10,000 runs; with one, 450; with three, 2,564.

## Implementation and files changed
- `compiler/codegen/elf/end_to_end/mod.rs`:
  - `without_forks(hold)`: runs `hold` with `FORKS` held exclusively.
  - `reader_gone` now goes through it. The lock, the pipe and the order are the same as before.
  - The comments of `FORKS` and `forking` name both hazards, a pipe's reading end and a file open for writing, and give the reason the lock works for both (below).
- `compiler/codegen/elf/mod.rs`, `native_smoke_returns_120`: the image is made first; the file is opened, written, given its mode and closed inside `without_forks`. The cleanup guard is made right after the open, inside, as before. The exec, still inside `forking`, and the three assertions are unchanged.

Nothing outside `#[cfg(test)]` changes: `end_to_end` is `cfg(all(test, unix))` and the smoke test is in `mod tests`.

### Why the lock is enough
Every fork of the test process is inside `forking`. While `FORKS` is held exclusively no thread is inside `forking`, so no fork happens, and a descriptor opened and closed in that time is in no child's copy. A child forked earlier may not have finished its exec yet, but its copy was made before the descriptor existed. The old comment argued from a stronger claim, that `Command::spawn` returns only after the child's exec, so no child is between fork and exec; the argument above does not need it.

At this revision the only starts of a process under `compiler/` are the smoke test and the harness's `spawn`, both inside `forking` (`grep -rn "Command::" compiler/`).

## Decisions (accepted vs proposed)
Proposed, for the reviewer: **close the window, do not retry.** The coordinator offered two fixes: (a) retry ETXTBSY as `spawn` does, sharing its loop; (b) hold `FORKS` exclusively while the executable is open for writing. I chose (b):
1. It removes the cause. Under the stress, (b) gives no failure in 100,000 runs because none is possible from this process's forks. A retry waits the cause out within a budget (1 s in `spawn`): less likely to fail, not impossible on a loaded machine.
2. Nothing is retried, so nothing can be hidden. The program runs once, as before; every error of the start still fails the test at the same `unwrap`, and the status and both streams are checked as before. The lock changes only when other threads may fork. ETXTBSY is an error of starting the program, before any of it runs, so no output of the program could ever have produced it.
3. It is the mechanism already there for the same hazard, with its lock order already argued.

What (b) costs: it depends on the rule that every start of a process in this test binary goes through `forking`, the same rule `reader_gone` depends on. A future test that starts a process another way can make the smoke test fail like this again; (a) would not have that dependence. Nothing enforces the rule but comments and review.

Deadlock: the smoke test enters `without_forks` holding nothing, and the closure takes nothing and starts nothing. `reader_gone` is called in `spawn` before `forking`, with at most a `Permit` held, as before. The lock is not reentrant; both comments say so.

**The harness is left alone.** Its writes (`Scratch::write_executable`) are not moved under the exclusive lock, and its retry stays. It works as it is. Moving every write under the exclusive lock would serialise each write with every start of a process across the up to four programs running at once, a change of timing across hundreds of tests that would need its own stress evidence, and the acceptance does not ask for it. How often the retry fires was not measured.

## Exact test commands and observed results
**Stress test, temporary and not committed.** `/tmp/claude-1000/s/949422902579/scratchpad/try-022/stress.rs`, mounted for the runs as a child of `codegen::elf::tests` with `#[path]` (`mount-stress.patch` beside it), so that it calls the test function itself. One thread calls `native_smoke_returns_120` N times, catches each panic and sorts it by its message. 0, 1 or 3 other threads meanwhile start a copy of the smoke executable, written and closed before they begin, as `spawn` does: `forking(|| command.spawn())`, standard input null, output and error piped, the wait outside the lock. The same file was used before and after the fix.

```
STRESS_RUNS=<N> STRESS_THREADS=<T> orchestration/capped cargo test -q --locked -p vertex-compiler --lib -- --ignored --exact codegen::elf::tests::stress::stress_the_native_smoke_test --nocapture
```

| Code | Other threads | Runs | Passed | ETXTBSY | Other failures | Processes the other threads started |
| --- | --- | --- | --- | --- | --- | --- |
| unchanged (`5567b58`) | 0 | 10,000 | 10,000 | 0 | 0 | 0 |
| unchanged | 1 | 10,000 | 9,550 | 450 | 0 | 10,220 |
| unchanged | 3 | 2,000 | 1,414 | 586 | 0 | 6,080 |
| unchanged | 3 | 10,000 | 7,436 | 2,564 | 0 | 29,411 |
| unchanged | 3 | 100,000 | 73,949 | 26,051 | 0 | 295,633 |
| fix, but `without_forks` takes the lock shared | 3 | 10,000 | 9,107 | 893 | 0 | 30,868 |
| fix | 1 | 10,000 | 10,000 | 0 | 0 | 14,674 |
| fix | 3 | 10,000 | 10,000 | 0 | 0 | 49,739 |
| fix (`dce66a8`'s code) | 3 | 100,000 | 100,000 | 0 | 0 | 498,379 |

- At the unchanged rate under this stress, 26,051 in 100,000, the chance of no failure in 100,000 runs is below 10^-13000.
- The mutation row keeps everything of the fix except the exclusive lock. The rate falls from 26 % to 9 %, most likely because the image is now made before the file is opened, which shortens the window; the exclusive lock takes it to none.
- The other threads started processes without a single refusal in every row.

**The whole compiler suite in a loop**, at `dce66a8`, with `/tmp/claude-1000/s/949422902579/scratchpad/try-022/hunt-022.sh` (the coordinator's `hunt.sh`, pointed at this worktree), each run `orchestration/capped cargo test -q --locked -p vertex-compiler`: **200 runs, 0 failed**, in 1,184 s. At the coordinator's rate on `main`, 2 in 80, the chance of no failure in 200 runs would be about 0.6 %, if the load were the same; it was not controlled (see the limitations).

**`orchestration/checks.sh`** at `dce66a8`: `pass` for format, lint, test, documentation, task board and harness; the compiler's unit tests 395 passed, 1 ignored. The implementer's last commit, `6e9804a`, differs from `dce66a8` only by this file, and the merged head `d37f4ec` adds a merge of `main` that changes documents and the board only; its run of the checks is in the report to the coordinator, since this file cannot hold the result of the commit that adds it.

## Skipped tests and why
No committed test fails without the fix. The defect is a race between threads, and without `unsafe` nothing can hold a child between its fork and its exec to make it happen every time. The evidence is the stress above, which the coordinator asked not to commit. It was written and run on the unchanged code before the fix existed.

## Correctness/security review notes
- The test still creates its file with `create_new` and mode 0700, removes only the file it created, and removes it when a step panics: the guard is made right after the open, before anything else can panic.
- A panic inside `without_forks` poisons `FORKS`; every user of the lock already takes it with `PoisonError::into_inner`.
- Unverified, and not needed by the argument above: from what I know of Linux's `exec`, not checked against its source here, a parent of a `CLONE_VFORK` child (glibc's `posix_spawn`, which `Command::spawn` uses on Linux when it can) is resumed when the child gives up its old memory, which happens before the child's close-on-exec descriptors are closed. If so, `spawn` can return while the child still holds its copies, and the older wording of the comment overstated what returning from `spawn` guarantees. `tools/cli/tests/common/mod.rs` has the same wording. Its conclusion holds there for the same reason as here; that file is outside this task's paths and is unchanged.

## Known limitations and outstanding questions
- The fix depends on every start of a process in the compiler's test binary going through `forking`; nothing but comments and review enforces it.
- The harness's own executables are still written while other threads fork; its retry handles that, as before.
- The load during these runs was not controlled: one other agent was working in another worktree. The coordinator's 2 in 80 was measured with two.
- The command-line tool's tests were read, not stressed: they execute files that a `vertex build` child wrote and closed before it exited, not files open in the test process, so I found no copy of this pattern there.

## Review findings and resolution
On pull request #43 in full, and in the board's record of this task. A Claude reviewer agent that did not write the change reviewed `d37f4ec`: a same-vendor agent review, not an independent one. It approved with three P4 suggestions.
- **N1: this file and the board named different heads.** Fixed: the head line above.
- **N2: the pull request's description said the stress ran through the harness.** It copies the harness's pattern, as this file says. The description was corrected before the merge.
- **N3: two loose ends.**
  - How often the harness's retry fires, which this file says was not measured. The reviewer measured it: about 123 retries in each plain run of the compiler's unit tests (1,228 in 10 runs), and each of 643 traced retries succeeded at the second attempt, so no start went deeper than 1 of the 200 allowed.
  - The comment in `tools/cli/tests/common/mod.rs` that still gives the stronger reason is now named in VTX-024's acceptance on the board.
- **The reviewer's own stress,** which calls the real harness: 4,654 of 20,000 failed on `main`, 0 of 100,000 with the fix. Four deliberate changes to the fix were each caught.
- **Its trace:** the standard library starts a process with `posix_spawn` (`clone3` with `CLONE_VM` and `CLONE_VFORK`), and the parent's `clone3` returned before the child's `execve` did. That agrees with the point marked "Unverified" under "Correctness/security review notes", which could not be established here; it was not checked against the kernel's source.
- CI passed both jobs on `d37f4ec` (run 48438206543). The coordinator session merged it, squashed, as `b4698b4`.

## Next ready tasks and blockers
None from this task.

## Owner approval if applicable
Not required: test code only.
