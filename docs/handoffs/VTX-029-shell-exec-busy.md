# Engineering handoff — VTX-029, a run with standard error closed reads the shell's 126

Task ID: VTX-029
Primary: Claude (vertex-implementer agent)
Reviewer: Claude reviewer agent (a same-vendor agent review, not an independent one); changes requested at `62b2b98`, to this file only
Branch: `fix/VTX-029-shell-exec-busy`
Base SHA: `a3da935` (`main`), and `5732190`, which puts the task on the board
Head SHA: the fix and its test are `01a0fbe`; the reviewed head was `62b2b98` (`79a1568`, which added this file, and the coordinator's board commit); the head after the review is the commit that amends this file, named in the report to the coordinator, since this file cannot hold its own SHA
Status: in review; this file amended for R74-1 and R74-2

## Scope and acceptance criteria
Board, in short (issue #72): `codegen::elf::end_to_end::traps::a_trap_exits_70_with_standard_error_closed` read status 126 where it expects 70 in CI run 48712244989. The failure is reproduced first, with counts, on the unchanged code, by a stress that goes through the real helper; the helper is changed so that the failure cannot arise on either path; the same stress then shows none; a deliberate reversal of the fix is caught by the stress. No assertion weakened, no test removed or ignored, 126 never accepted in place of the expected status. The handoff says whether any other test of the repository starts a freshly written executable through a shell, `tools/cli/tests/` included, without changing files outside this task's paths. Only tests change.

Allowed paths: `compiler/codegen/elf/end_to_end/` and this file.

## Specification and ADR references
None: this is test code. The expected status 70 of a trap is section 5.2 of the specification, as the harness's `TRAP_STATUS` already says. The lock `FORKS` came with VTX-010 and was extended by VTX-022 (`docs/handoffs/VTX-022-smoke-test-busy.md`).

## The defect
CI run 48712244989, first attempt (`gh run view 48712244989 --repo CDierolf/vertex --attempt 1 --log-failed`): `a_trap_exits_70_with_standard_error_closed` panicked at `compiler/codegen/elf/end_to_end/mod.rs:128`, the exit assertion of `Run::assert_exits`, with `left: (Some(126), None)`; 394 others passed.

The cause, as the issue read it and as the stress below confirms:
- `Scratch::write_executable` opened, wrote and closed the program outside the lock. A child that another test thread forked in that time (inside `forking`, shared) held a copy of the descriptor until its exec, and until then an exec of the file was refused with ETXTBSY.
- `spawn` retried ETXTBSY only when `command.spawn()` itself returned it, which is the direct path. With `Stderr::Closed` the process started is `/bin/sh -c 'exec "$0" 2>&-'`: the shell starts, its own exec of the program is refused, and the shell exits 126, which the test reads as the program's status.

## Implementation and files changed
`compiler/codegen/elf/end_to_end/mod.rs` only (`git diff --stat 5732190 01a0fbe`: 1 file, 67 insertions, 24 deletions, of which 38 lines are the new test):
- `Scratch::write_executable`: the file is opened, written and dropped inside `without_forks`; the closure returns nothing, so the file cannot outlive it.
- `spawn`: the loop that retried ETXTBSY up to 200 times, 5 ms apart, is gone; `forking(|| command.spawn()).expect("the program starts")`. A comment at the shell says what a refused exec there would look like.
- The comments of `FORKS`, `forking` and `write_executable` say what is now true: both writers of executables in the compiler's tests (the smoke test and the harness) write inside `without_forks`, nothing retries, and `forking`'s closure must not call `write_executable` either.
- New test `no_executable_is_written_while_a_process_starts`: one thread enters `forking` and stays there until the test lets it go; another calls `write_executable`; the write must not finish within 100 ms, and must finish, with the bytes written, once the first thread leaves.

Nothing outside `#[cfg(test)]` changes: `end_to_end` is `cfg(all(test, unix))`.

### Why the failure cannot arise on either path now
Every fork of the compiler's test binary is inside `forking` (at `01a0fbe`, `grep -rn "Command::\|\.spawn()\|\.output()\|\.status()\|process::" compiler/` finds only the smoke test's `Command::new(&path).output()` and `spawn`'s `command.spawn()` as starts, both inside it). While `write_executable` holds `FORKS` exclusively, no thread is inside `forking`, so no child is created while the file is open, and the file is closed before the lock is released. A child forked earlier was copied before the descriptor existed. So when the program is executed, directly or by the shell, no process holds it open for writing: the directory is fresh, mode 0700, and only this process ever opens the file. The shell itself is forked after the close.

Deadlock: `write_executable` is called in `run_limited` before `Permit::take`, holding nothing; the closure takes nothing else and starts nothing, so the lock order on `FORKS` is unchanged. In the new test the first thread holds `FORKS` shared and waits on a channel whose sender the test thread drops after at most 100 ms; the writer waits for `FORKS`; nothing waits in a cycle. A panic in the closure poisons `FORKS`, which every user already takes with `PoisonError::into_inner`.

## Decisions (accepted vs proposed)
All proposed, for the reviewer.

1. **Close the window; do not retry**, as VTX-022 did for the smoke test, with the same lock. The issue's first suggestion.
2. **The retry in `spawn` goes.** (a) It can no longer fire, by the argument above, and no direct start was refused in 200,000 under the stress, nor in 60 runs of the whole suite, with the retry absent. (b) It never covered the shell's exec, so it made the two paths disagree: a regression of the write was hidden on the direct path and showed only as a rare 126 on the closed one. Under the stress the reversed write (R1 below) was refused at 23,931 of 100,000 direct starts, every one of which the old retry would have waited out in silence. Without the retry the same regression fails loudly on the direct path with `ExecutableFileBusy` in the message. (c) It is VTX-022's rule: nothing is retried, so nothing is hidden. The cost: if a future test of this binary forks outside `forking`, direct starts can fail with ETXTBSY instead of being retried. I consider that the right outcome, since the same break would already make the closed path read 126, the smoke test fail and the SIGPIPE control untrustworthy. A reviewer may prefer to keep it as a second guard.
3. **What stays in the repository: the deterministic test, not the stress.** The test is fast (0.1 s) and cannot fail with the fix: a write lock is not granted while a read lock is held. Without the fix the write takes microseconds, so 100 ms leaves a wide margin; on a machine slow enough to exceed it, the test would pass when it should fail, never the other way round. It catches the reversal R1 and the near-misses R2 and R4, each 3 of 3 runs. It does not catch R3 (the file closed after the lock is released), which only the stress catches. The stress is left out: it needs 16 extra forking threads and about a minute to be decisive on the closed path, and a shorter in-tree version would carry a power to detect regressions that I have not measured on CI's machines. Committing it would need no `#[path]`: that mount is only how a file kept outside the worktree was run here. The reviewer agent's probe, a plain module file in `end_to_end/`, built and ran (R74-2); it did not run `checks.sh` with the file in place, and neither did I. It is described below with its command, as VTX-022 did.

## Exact test commands and observed results
### The stress (temporary, not committed)
`/tmp/claude-1000/s/949422902579/scratchpad/try-029/stress.rs`, mounted for the runs as a child of `codegen::elf::end_to_end` with `#[path]` (`mount-stress.patch` beside it; the mount line was taken out by editing before every commit). It calls the harness's own `run_with` on V victim threads, R runs each, every run the program `return 1 / 0`, built once. A run is passed when it exits 70 with no signal, nothing on standard output and, when captured, `vertex: trap: division by zero` on standard error; it is counted as 126 when the status is 126; anything else, and any panic of the harness, is counted as other and its message tallied. F other threads meanwhile start a copy of the same program, written and closed before any thread starts, as `spawn` does: `forking(|| command.spawn())`, the wait outside the lock. The same file served before and after the fix; after the first R1 run it was changed only to tally every distinct message instead of printing the first 20.

```text
CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0 \
STRESS_RUNS=<R> STRESS_VICTIMS=<V> STRESS_FORKERS=<F> STRESS_STDERR=<closed|captured> \
VERTEX_SECONDS=500 orchestration/capped cargo test -q --locked -p vertex-compiler --lib -- \
  --ignored --exact codegen::elf::end_to_end::stress::stress_run_with --nocapture
```

Expected before any of it ran: some runs read 126 on the unchanged code with stderr closed; none with the fix, on either path. The stress was written and first run on `5732190`, before the fix existed.

| Code | Stderr | V x R | F | Passed | Status 126 | Other | Starts by the F threads |
| --- | --- | --- | --- | --- | --- | --- | --- |
| unchanged (`5732190`) | closed | 4 x 500 | 4 | 2,000 | 0 | 0 | 8,571 |
| unchanged | closed | 4 x 10,000 | 16 | 39,961 | 39 | 0 | 453,249 |
| unchanged | closed | 4 x 50,000 | 16 | 199,743 | 257 | 0 | 2,239,646 |
| unchanged | closed | 1 x 40,000 | 0 | 40,000 | 0 | 0 | 0 |
| unchanged | closed | 4 x 25,000 | 0 | 99,997 | 3 | 0 | 0 |
| unchanged | captured | 4 x 50,000 | 16 | 200,000 | 0 | 0 | 4,312,840 |
| fix (`01a0fbe`) | closed | 4 x 50,000 | 16 | 200,000 | 0 | 0 | 2,470,274 |
| fix | closed | 4 x 125,000 | 16 | 500,000 | 0 | 0 | 5,984,481 |
| fix | captured | 4 x 50,000 | 16 | 200,000 | 0 | 0 | 1,392,181 |
| fix | closed | 4 x 25,000 | 0 | 100,000 | 0 | 0 | 0 |

- With one thread and no other forks, nothing fails: the other threads' forks are the cause.
- The row with four victims and no other forkers is the shape of the real suite (four test threads, all through the harness): 3 in 100,000.
- On the unchanged code the captured path shows nothing, because the retry hid it; R1 below shows how much it hid.
- At the unchanged rate under 16 forkers, 257 in 200,000, the chance of no failure in 500,000 runs is about e^-640. At the four-thread rate, 3 in 100,000, no failure in 100,000 would still happen about 5 % of the time: that row alone is weak evidence, and the argument above carries it.
- The F threads were never refused a start, in any row.

### Reversals and near-misses
Each made by editing the committed fix in this worktree after `01a0fbe` was committed (no one else works in it), recorded as a diff under `try-029/` (`reversal-R*.diff`), and undone by editing; `git status` was clean afterwards. The committed test was run 3 times against each (once for R1).

| Change | Committed test | Stress, closed, 4 x 50,000, F 16 | Stress, captured, F 16 |
| --- | --- | --- | --- |
| R1: the write outside `without_forks` again (the retry stays gone) | failed | 253 read 126 | 23,931 of 100,000 panicked with ETXTBSY (a first run: 24,367) |
| R2: the write inside `forking`, the lock shared | failed 3 of 3 | 257 read 126 | 23,854 of 100,000 ETXTBSY |
| R3: the file returned from the closure and dropped after the lock is released | passed 3 of 3: not caught | 15 read 126 | 2,812 of 200,000 ETXTBSY |
| R4: `without_forks` takes `FORKS` shared | failed 3 of 3 | 241 read 126 | 24,478 of 100,000 ETXTBSY |

Every "other" in these rows is the one message `the program starts: Os { code: 26, kind: ExecutableFileBusy, message: "Text file busy" }`; no other kind of failure appeared in any run.

### The committed test
`orchestration/capped cargo test -q --locked -p vertex-compiler --lib -- --exact codegen::elf::end_to_end::no_executable_is_written_while_a_process_starts`: on the unchanged helper, written before the fix, failed 3 of 3 with `the file was written while a process was being started`; with the fix, passed 3 of 3 in 0.10 s each.

### The whole compiler suite
`try-029/hunt-029.sh`, each run `orchestration/capped cargo test -q --locked -p vertex-compiler --lib`:

| Code | Runs | Failed | Tests | Time the test binary reports: median (from, to) |
| --- | --- | --- | --- | --- |
| `01a0fbe`, first batch | 40 | 0 | 396 passed, 1 ignored | 4.96 s (4.86 s, 6.24 s) |
| unchanged helper: `5732190`'s file put back, then restored from `01a0fbe` | 20 | 0 | 395 passed, 1 ignored | 4.89 s (4.79 s, 5.17 s) |
| `01a0fbe`, second batch, right after | 20 | 0 | 396 passed, 1 ignored | 4.93 s (4.89 s, 5.02 s) |

- 60 runs of the fix with no retry present and no failure: no start was refused with ETXTBSY in the plain suite.
- Writing every executable under the exclusive lock costs nothing measurable here: 4.93 s against 4.89 s is within the spread, and the new test alone holds one test thread for 0.1 s. VTX-022 left the harness's writes alone partly for want of this measurement.
- At the unchanged code's rate in the shape of the suite (3 in 100,000 closed runs), the suite's four closed runs would fail about once in 8,000 suite runs, so these 20 runs of the unchanged helper were not expected to fail, and did not; they are a measurement of time only.

The load was not controlled: other agents worked on the machine, and the load average was between 4 and 10 during these runs.

### `orchestration/checks.sh`
At the head commit; its result is in the report to the coordinator, since this file cannot hold the result of the commit that adds it.

## Skipped tests and why
No committed test reproduces the race itself: without `unsafe` nothing can hold a child between its fork and its exec. The committed test checks the property the fix rests on instead (no write while a start is in progress). The stress is the evidence for the race, kept out of the repository for the reasons in decision 3.

## Second computation
There is none for this change, and none is owed (`GOVERNANCE.md`, "Review and merge"):
- **No output of the compiler.** The change computes no result of the compiler and changes none: the bytes `write_executable` writes, the processes `spawn` starts and every assertion are as before. What changes is when the file is written relative to other threads' forks, and that a refused start is no longer retried. Whether a child holds a descriptor at the moment of an exec is a property of the test process, not an output with a meaning in the specification, so there is nothing to compute a second way from the specification. The property itself is checked directly by `no_executable_is_written_while_a_process_starts`, and its effect by the stress.
- **The status the change guards already has two computations.** What the change protects is that a run's status is the program's and not the shell's. A run's status is compared with a status written by hand in the test (`Run::assert_exits`; 70 for a trap, section 5.2), with the IR's interpreter (`interpreted`, mapped by `expected_of`, in `differential.rs`), or with both (`assert_program`).
- **A wrong status fails an existing comparison.** The two tests that run with standard error closed, `a_trap_exits_70_with_standard_error_closed` and `without_the_mask_the_same_write_is_killed_by_sigpipe` in `traps.rs`, compare only with the hand-written 70. The same three sources also run with standard error captured through `assert_main`, which compares with the interpreter as well. A shell's 126 fails `assert_exits` against 70, which is how CI run 48712244989 caught it. No test that runs through the shell expects 126, so the defect could cause a false failure, never a false pass.

## Correctness/security review notes
- `write_executable` still creates its file with `create_new` and mode 0700 in a fresh 0700 directory, and the directory is still removed when `Scratch` is dropped, a panic included.
- `forking` and `without_forks` are unchanged; `reader_gone` and the smoke test are unchanged.
- No assertion changed. 126 is never accepted: a refused exec on the closed path would still fail the test with the status in the message.

## Known limitations and outstanding questions
- The fix rests on every fork of the compiler's test binary being inside `forking`, as `reader_gone` and the smoke test already do. Nothing but comments and review enforces it. With the retry gone, a violation now shows on the direct path too.
- The committed test does not catch R3; only the stress does.
- Measured on one machine (22 CPUs, Linux, `/bin/sh` is dash) under uncontrolled load; not on CI's runners, which CI itself will exercise.
- Unverified, and not needed by the argument: on Linux a `CLONE_VFORK` parent resumes before the child's close-on-exec descriptors are closed (VTX-022's note, its reviewer's trace agreed). The argument above does not depend on when `spawn` returns.
- On the closed path, every refusal of the shell's exec reads as status 126, whatever the reason. Checked here with dash, outside the worktree: a file that begins with the ELF magic and that the kernel refuses (ENOEXEC) also makes `/bin/sh -c 'exec "$0" 2>&-'` exit 126. So a malformed image would fail those tests (126 is not 70) and could not pass them; the same images also run on the direct path in other tests, where a refusal panics with its error. Not changed: the fix removes the only cause of a refusal the tests do not want to see.

## Other tests that start a freshly written executable through a shell
Read, not changed (outside this task's paths):
- **`compiler/`**: the only other start of a process is the native smoke test in `compiler/codegen/elf/mod.rs`. It writes its file inside `without_forks` (VTX-022) and executes it directly through `forking`, with no shell. Not exposed.
- **`tools/cli/tests/`**:
  - `shell_in` (`common/mod.rs`) runs `$VERTEX` through `/bin/sh`. That binary is built by Cargo before the tests run and is never open for writing in the test process, so the test's forks cannot make it busy.
  - In `file_size_limit.rs`, `test_15a_an_execute_only_copy_of_the_command_builds_with_no_limit` and `test_15b_an_execute_only_copy_of_the_command_under_limit_0_is_status_2` run `exec ./vertex` through `/bin/sh`, where `./vertex` is a copy the test process writes. That is this task's pattern, and it is already guarded the same way: `copy_while_none_starts` copies the file while `FORKS` of `common/mod.rs` is held exclusively, and `fs::copy` closes both files before it returns. Were the shell's exec refused there, the tests would read 126 where they expect 0 and 2: a false failure, not a false pass.
  - Programs built by `vertex build` are written by the `vertex` child, into a temporary file renamed over the output (as `tools/cli/src/output.rs`'s documentation says; I read it, I did not trace it), and that child has exited before `common::execute` runs them, directly and not through a shell. The test process never holds them open for writing, so its forks cannot make them busy. `execute` still retries ETXTBSY (50 times, 20 ms apart), and its comment gives a reason that does not apply to these files; the retry looks like it guards nothing. An observation for whoever next changes that file, not a defect found by a failure.
  - No test there runs a built program through a shell. The other intermediaries start nothing the tests wrote: `internal.rs` starts the test binary itself again, and `file_size_limit.rs` runs `timeout` and `cat` from a shell.

## Review findings and resolution
At `62b2b98` (`79a1568` and the coordinator's board commit), a Claude reviewer agent that wrote none of the change reviewed pull request #74. Its verdict: changes requested, no defect found in the code. This is a same-vendor agent review, not an independent one. Its full record is on pull request #74.
- **R74-1 (P2, blocking): this file did not say whether there is a second computation**, which `GOVERNANCE.md` ("Review and merge") requires. Resolved: the section "Second computation" above, written from the code of `end_to_end/`.
- **R74-2 (P4): decision 3 gave the stress's `#[path]` mount as a reason to leave it out.** A committed stress needs no `#[path]`; the reviewer agent's probe, a plain module file in `end_to_end/`, built and ran. Resolved: decision 3 no longer gives that reason.
- **Its own stress agrees.** It calls the real `run_with` from 4 threads, with extra threads that start `/bin/true` through `forking`. With 8 extra threads, 101 of 100,000 closed runs read 126 on the base and 0 of 200,000 at the head. Of its reversals, only the file dropped after the lock is released (R3 here) gets past the committed test and the plain suite, and its stress catches it, as here.
- **An observation, not a finding:** on the closed path a refused exec shows only as 126, with no reason, since the shell's standard error is closed before its exec; see "Known limitations".

## Next ready tasks and blockers
None from this task.

## Owner approval if applicable
Not required: test code only.
