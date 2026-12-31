# Engineering handoff — VTX-028, a trap under a limit on file size: decision record, Y1's acceptance, and Y1 implemented

Task ID: VTX-028
Primary: Claude (implementer agent)
Reviewer: Claude agents' reviews, same-vendor and not independent ones, and ChatGPT's at `dc8835c`.
- First step, pull request #110, merged as `f6abea0` from the head `dc8835c`, with ADR-0014 Proposed. A Claude reviewer agent approved `c7a23d9` (nonblocking F1 to F5), `cacdc70` (nonblocking G1 to G3) and `dc8835c` (no new findings, comment 7857496592). At `dc8835c` a Claude specification guardian agent found the merge as Proposed ROUTINE and listed seven points the acceptance owes (comment 7857861867), and ChatGPT approved the merge as Proposed only, with the nonblocking R110-GPT-1 and a note on the implementing step's tests (review 6440995837).
- Second step, pull request #111, merged as `54e2c4c`: Y1 accepted. At `f955397` (`261a313` with the coordinator's board commit) a fresh Claude reviewer agent approved with nonblocking suggestions, R111-1 and R111-2 (comment 7915294463), and a Claude specification guardian agent found it of the first row, with points to fix before the merge (comment 7915302775). `0166590` answered both, and a later revision the coordinator's request on `0166590`. The reports after that are on pull request #111, not in this file; R111-4 comes to this step through the coordinator's brief.
- Third step, this one, pull request #115: a Claude mutation agent checked `833aea6` (comment 7927175948, a same-vendor agent check), and `6b7efff` adds the tests it found missing ("Mutation check of `833aea6`", below); at the coordinator's request, `21f5a58` moves the file-size-limit tests into a module of their own and `fd552b6` adds T67's test. At `1b9de0d` (with the coordinator's board commit) a Claude reviewer agent approved with nonblocking suggestions, F1 and F2 (comment 7928070456), and the mutation agent reran its survivors (comment 7927975838); `6eda1e9` and the commit that records it answer both ("The round on `1b9de0d`", below).

Branch: `feat/VTX-028-trap-mask` (the second step's was `docs/VTX-028-accept-y1`, the first step's `docs/VTX-028-adr-0014`).
Base SHA: `54e2c4c` (`main`, after pull request #111).
Head SHA: the commit that records the round on `1b9de0d` in this section and corrects ADR-0014. Before it on the branch: `6fa6c0b`, the tests alone, committed before the routine changed, on which the three regressions fail; `0c7b7d2`, the change, with the golden listing in the same commit; `86679b1`, `9340708` and `eeeb2ec`, this section, ADR-0014 and their corrections; `833aea6`, the coordinator's board commit; `6b7efff`, tests only, for the mutation check; `da82f20`, this section's record of that check; `21f5a58`, the move, and `fd552b6`, T67's test; `12aab52`, this section's record of those; `1b9de0d`, the coordinator's board commit; `6eda1e9`, the tests of the round on `1b9de0d`. The coordinator records the head in the board.
Status: done ("Closing", below). At review: third step, for review. Y1 is accepted (pull request #111) and implemented here: the trap blocks SIGPIPE and SIGXFSZ in its one `rt_sigprocmask`, as section 5.2's step 1 says. Done when the acceptance's code criteria are demonstrated, as below, and the change is reviewed and merged.

## Closing
VTX-028 is done: the answer, Y1, is accepted in pull request #111 and implemented by pull request #115, as the board's acceptance asks ("done when the answer has been accepted and, where it changes code generation, implemented"). Read with `gh`, read-only, on 2026-12-22. The header above and the sections below describe each step as it stood at its review.
- **First step**, ADR-0014 as Proposed: pull request #110, merged as `f6abea0` at head `dc8835c`.
- **Second step**, Y1 accepted with section 5.2's text: pull request #111, merged as `54e2c4c` at head `37ce8ee`.
- **Third step**, Y1 implemented: pull request #115, merged as `fad7ad5` at head `a65277f`. On it, after this file's last revision (`b28a7a5`): a Claude specification guardian agent found `0318077` routine (comment 7928351516); the reviewer agent of `1b9de0d` approved `0318077` with G1 and G2, both P4 (comment 7928478185), and `ac55170`, `main` at `5660778` merged in, with no findings (comment 7930560339); a fresh Claude reviewer agent approved `a65277f`, `main` at `8c2579c` merged in, with R115-1, P4 (comment 7953157953); and vertex-chatgpt-bot (ChatGPT, cross-vendor) approved `0318077` (review 6450308869) and `a65277f` (review 6462278271). CI on `a65277f` passed (run 51071202087, on its merge into `8c2579c`), and on `main` at `fad7ad5` (run 51087129677).
- **What is left, and where it goes:**
  - ADR-0005's pointer to Y1 (ADR-0014's Follow-up 5), with ADR-0011's passage on the trap and R115-1 (ADR-0016's citation of ADR-0014's `O_ASYNC` bullet at line 452, which #115 moves to 454): done by pull request #117, merged as `b1644a4`.
  - G1, a test that makes two calls under one `should_panic`: declined for #115, and recorded for the next change to `trap_file_size.rs` (the coordinator's disposition in comment 7928478185). G2, the pull request's description, was fixed there.
  - The limitation for a user of v0.1 is ADR-0014's "If Y1 is accepted and implemented", which VTX-011 carries.
- **The board**: VTX-028 is done, with its review record.

## Third step: Y1 implemented

### Scope and acceptance criteria
The board's acceptance, its code part: "code generation changes, tests first, only if the accepted answer needs it: each new test is shown to fail without the change, the golden bytes of the trap routine and every test that fixes them are brought up to date in the same change, a mutation check with orchestration/mutate.py covers the changed lines, and a second computation of the routine's bytes or of its behaviour is compared with the first". ADR-0014, "What the implementing step does, after the acceptance merges, tests first", gives the tests; the coordinator's brief (`vertex-evidence/coordinator/brief-VTX-028-code.md`) adds R111-4 and the record's update.

| Item | Where |
| --- | --- |
| Tests first, both messages, standard error a regular file, the limit set by `/bin/sh` | `compiler/codegen/elf/end_to_end/traps.rs`, committed alone as `6fa6c0b`; in `trap_file_size.rs` since `21f5a58` |
| A guard that this process neither ignores nor blocks SIGXFSZ | `require_sigxfsz_at_its_default`, as `tools/cli/tests/file_size_limit.rs` has it, called by the regressions and by the controls that need SIGXFSZ at its default |
| Regressions apart from controls | names beginning `regression_` and `control_`; results below |
| The change: the set's constant and the routine's documentation; the sentence in `mod.rs`; the golden set and every golden that includes it, in one commit | `0c7b7d2` |
| Mutation check of the changed lines | `docs/handoffs/evidence/VTX-028-mutations.json`; results below |
| Second computation | `docs/handoffs/evidence/VTX-028-code-runs.py` (`set`), `objdump`, `strace`, `cmp`; results below |
| R111-4, the spoofed success run | R14, `VTX-028-code-runs.py` (`spoofed`); ADR-0014, "What stays outside any answer" and "Review" |
| ADR-0014 true once this merges | its status, date and evidence lines; a note on "today" under "What a trap does today"; "Between acceptance and the implementing step"; the implementing step; Follow-up 2 and 3; Consequences; Validation; "Review" (R111-4). No text Y1 accepted changes: no quoted line differs (`git diff … \| grep -cE '^[-+] *>'`, 0), and `accept-checks.py` passes 74 of 75. The one failure is "status: put forward for acceptance, not 'Status: Proposed.'", which pins the second step's status wording; it fails by design now that the status says Y1 is accepted |

The interface does not change: the generated program does what section 5.2's step 1 says, with one byte of its data changed (R+220, `00` to `01`). Nothing under `docs/specification/` changes.

### Implementation and files changed
- `compiler/codegen/x86_64/generate/runtime.rs`: `SIGPIPE_SET` (`1 << 12`) becomes `BLOCKED_SIGNALS`, `(1 << (SIGPIPE - 1)) | (1 << (SIGXFSZ - 1))`, with `SIGPIPE` 13 and `SIGXFSZ` 25 as named constants; the routine's documentation says step 1 blocks both with one `rt_sigprocmask`.
- `compiler/codegen/x86_64/mod.rs`: "the signal set that holds SIGPIPE and SIGXFSZ".
- `compiler/codegen/x86_64/golden.rs`: the set at R+217, `00 10 00 01 00 00 00 00`, with its comment. All four listings that include the routine take it through `runtime()`; no length or offset changes.
- `compiler/codegen/elf/end_to_end/traps.rs`: the program of `without_the_mask_the_same_write_is_killed_by_sigpipe` moved into `unmasked()`, which that test and two new controls use; `trapping()` and `unmasked()` are `pub(super)`, for `trap_file_size`. 148 lines. The new tests were in it until `21f5a58`: 746 lines at `0c7b7d2`, 935 at `6b7efff`.
- `compiler/codegen/elf/end_to_end/trap_file_size.rs`, new in `21f5a58`: the new tests and their helpers, moved from `traps.rs`, T67's assertion (`fd552b6`), and the regressions tied to their setups (`6eda1e9`). 700 lines (798 at `fd552b6`).
- `compiler/codegen/elf/end_to_end/trap_file_size/harness.rs`, new in `6eda1e9`: the tests of `trap_file_size`'s own harness, which run no program, moved out of it, with N13's and N7's tests. 159 lines.
- `compiler/codegen/elf/end_to_end/mod.rs`: `finish`, the waiting, reaping and reading of `run_limited`, taken out of it unchanged so that a run started by the shell is handled the same way; `mod trap_file_size;` beside `mod traps;`.
- `docs/decisions/0014-trap-under-file-size-limit.md`: as in the table above; after the review of `1b9de0d`, the tests' file in "Validation" (F1), the Reviewers line, and the Date line's entry for this step.
- `docs/handoffs/evidence/`: `VTX-028-mutations.json` and `VTX-028-code-runs.py` (new); `VTX-028-observations.md`, a section "For the implementing step".

### Decisions (accepted vs proposed)
Implemented, as accepted: Y1's item 1, by the first row in pull request #111. Nothing is proposed. Choices of mine a reviewer should question:
- **ADR-0014's status line** now states Y1 accepted, at the coordinator's request: by the first row, in pull request #111, merged as `54e2c4c` on 2026-12-21, with the guardian agent's report (comment 7916116483), the reviewer agent's approval of `37ce8ee` (comment 7920534921) and the owner told (comment 7916129068), each read with `gh api`; and implemented by this step. The rest of the line's history, the merge as Proposed in pull request #110 among it, is kept, and the Date line's entry for this step says the status changed.
- **"Today" in the record** keeps meaning the routine before this step, with one sentence saying so, instead of a rewrite of every "today" in the observations and tables.
- **The limit inside the message** is checked as a cap only, as section 5.2 and the brief say: what is added to the file is a prefix of the message no longer than the room below the limit. Linux writes exactly that room (R1), and a run that wrote less would pass.
- **"Blocked by the parent"** is `env --block-signal=XFSZ`, from coreutils (GNU since 8.31, and uutils here; knowledge for CI's GNU 9.4, not checked there). `control_each_parent_leaves_sigxfsz_as_its_name_says` reads `/proc/self/status` from `cat` started in the program's place, so a missing or different `env` fails there and does not pass unnoticed.
- **The guard** checks this thread's `SigBlk` as well as `SigIgn`, as the command's guard does, although `std::process::Command` empties the child's mask. Checking `SigBlk` can only fail a run, never let one pass; what shows that SIGXFSZ reaches the program at its default is the control without the mask, ended by it.
- **More controls than the brief lists**: the program without the mask exiting 70 under an ignoring and a blocking parent (so each control's parent is shown to reach the program), the `/proc` check of each parent, a test of the scripts' text, and a test of the guard's parsing.
- **All three trapping programs of `trapping()`**, two of them with the same message, rather than one for each message; a regression runs all three before it fails, so its failure names each.
- **Past the limit** is one byte past (a file of a block and a byte under a limit of one block); a limit of 0 with a non-empty file appended to is not a separate case.

### Exact test commands and observed results
`capped` is `orchestration/capped` of the worktree; `E` is `vertex-evidence/VTX-028/code/`, where each full output is kept under the number given. Condensed outputs are in `docs/handoffs/evidence/VTX-028-observations.md`, "For the implementing step".

| Test | Kind | `6fa6c0b`, before the change | `0c7b7d2`, after it |
| --- | --- | --- | --- |
| `regression_under_a_limit_of_0_a_trap_exits_70_and_its_empty_file_stays_empty` | regression | FAILED: 3 of 3 programs ended by signal 25, `err` 0 bytes | ok |
| `regression_a_trap_appending_to_a_file_at_the_limit_exits_70_and_leaves_it_unchanged` | regression | FAILED: 3 of 3 ended by signal 25, `err` 512 bytes as before | ok |
| `regression_a_trap_appending_to_a_file_past_the_limit_exits_70_and_leaves_it_unchanged` | regression | FAILED: 3 of 3 ended by signal 25, `err` 513 bytes as before | ok |
| `control_a_limit_inside_the_message_caps_what_is_written_and_the_trap_exits_70` (room 1, length - 1, length) | control | ok | ok |
| `control_with_no_limit_a_trap_writes_its_whole_message_into_the_file_and_exits_70` | control | ok | ok |
| `control_with_sigxfsz_ignored_by_the_parent_a_trap_at_or_past_the_limit_exits_70` | control | ok | ok |
| `control_with_sigxfsz_blocked_by_the_parent_a_trap_at_or_past_the_limit_exits_70` | control | ok | ok |
| `control_without_the_mask_the_same_write_at_or_past_the_limit_is_killed_by_sigxfsz` (the conditions are real) | control | ok | ok |
| `control_without_the_mask_the_same_write_exits_70_when_the_parent_ignores_or_blocks_sigxfsz` | control | ok | ok |
| `control_each_parent_leaves_sigxfsz_as_its_name_says` | control | ok | ok |
| `each_script_is_the_one_its_setup_and_parent_give`, `the_guard_passes_only_when_sigxfsz_is_neither_ignored_nor_blocked` | the harness's own | ok | ok |
| the six tests of `traps.rs` before this step | as before | ok | ok |
| the four golden listings with the set typed as Y1's (`codegen::x86_64::golden`) | golden | FAILED, 4 of 4 (the set typed, `runtime.rs` not yet changed) | ok |

- `capped cargo test -p vertex-compiler --lib --locked codegen::elf::end_to_end::traps` at `6fa6c0b`: 15 passed, 3 failed (`E/01-tests-before-change.log`). Each regression failed for the right reason, with every program: `Run { status: None, signal: Some(25), … }`, `err` as it was.
- The golden set typed before `runtime.rs` changed: `capped cargo test … codegen::x86_64::golden`, 4 failed (`E/02-golden-before-change.log`).
- At `0c7b7d2`: `capped cargo test -p vertex-compiler --lib --locked codegen::`: 89 passed, 1 ignored, the measurement `measure_generation` (`E/03-codegen-tests-after-change.log`). `codegen::elf::end_to_end` five times more: 48 passed each time, about 4.4 s.
- `capped cargo clippy -p vertex-compiler --all-targets --locked -- -D warnings`: no warning.
- **Mutation check** (`E/04-mutation-expected.txt`, written before the runs; `E/05-mutation-run-a.log`, `E/05-mutation-run-b.log`), in a scratch worktree detached at `0c7b7d2`: `capped /usr/bin/python3 -I orchestration/mutate.py --list VTX-028-mutations.json`, the compiler's unit tests: **11 caught, 0 survived** of 11. The same with `--filter codegen::elf::end_to_end::traps`, the generated program's tests alone: **9 caught, 2 survived**, as expected. The survivors, argued:
  - *the set is every signal, option 3*, and *SIGTTOU added to the set, option 4*. Both sets hold SIGPIPE and SIGXFSZ, so in every case the end-to-end tests run they give what Y1's set gives: 70, and the same bytes in the file. They differ from Y1 only where a signal other than these two arrives, from a terminal, another process or the kernel (ADR-0014, R4, R8, R13), which these tests do not run. What forbids them is item 1's "blocks SIGPIPE and SIGXFSZ" and "three things and nothing else", and the golden listing, which pins the eight bytes, catches both (run A). A test that runs such a signal into the generated program would need a terminal or a tracer, as R4 and R13 did outside the tests; it was not written.
  - Not run, as equivalent: `|` replaced by `^` or `+`, which give the same value since the two bits differ.
- **Second computation** (`E/06-second-computation-expected.txt`, written before the runs; `E/07` to `E/10`): the command of `0c7b7d2` built (`capped cargo build --locked -p vertex-cli`), and `trap` and `overflow` built with it; the same two built with `vertex-evidence/VTX-028/bin/vertex`, the command of `576d2f4`, whose compiler is the one of `54e2c4c`.
  - `cmp trap vertex-evidence/VTX-028/bin/trap-pipe-xfsz`: identical, SHA-256 `ad43c21b…`. The option 1 stand-in, made on 2026-12-18 by `VTX-028-make-standins.py` from the old output by changing one byte, is byte for byte what the compiler now generates. `cmp -l` with the old output: one byte, `551 0 1`.
  - `capped /usr/bin/python3 -I VTX-028-code-runs.py set --old …`: the set from CPython's `signal.SIGPIPE` (13) and `signal.SIGXFSZ` (25), bit n - 1, is `00 10 00 01 00 00 00 00`, equal to R+217 to R+224 of both programs; each differs from its old output in one byte, R+220, `00` to `01` (file offsets 550 and 625).
  - `objdump -D -b binary -m i386:x86-64 -M intel --start-address=374 --stop-address=473 trap`: R+44 to R+143 are `rt_sigprocmask(0, R+217, 0, 8)`, `write(2, r8, r9)` and `exit_group(70)`, section 5.2's steps in order, `lea rsi` pointing at 0x223, R+217.
  - `capped strace -f -qq -e trace=execve,rt_sigprocmask,write,exit_group prlimit --fsize=0 ./trap 2>e-trap`: `rt_sigprocmask(SIG_BLOCK, [PIPE XFSZ], NULL, 8) = 0`, `write(…, 31) = -1 EFBIG`, `exit_group(70)`; the old output: `[PIPE]`, `EFBIG`, `+++ killed by SIGXFSZ +++`. The same for `overflow`. From `/bin/sh` with `(ulimit -f 0; exec ./trap 2>e-trap)`: `$?` 70 for both new programs, 153 for both old ones, every file empty.
  - Every result as written before the run.
- **R14, for R111-4** (`E/11-spoofed.txt`, `E/12-spoofed-strace.txt`; expected in the script's description before the run): `capped /usr/bin/python3 -I VTX-028-code-runs.py spoofed <folder> by-zero=trap overflow=overflow`. `rt_sigprocmask` answered by a filter with `SECCOMP_RET_ERRNO` and data 0, success without execution: killed by SIGPIPE (141) with the reader gone, and by SIGXFSZ (153) with standard error a file under a limit of 0, nothing written; the trace shows `rt_sigprocmask(SIG_BLOCK, [PIPE XFSZ], NULL, 8) = 0` before the kill. Answered EPERM: the same outcomes. No filter: 70 both ways. Both programs alike; no program left running.
- **`orchestration/checks.sh`** is run once on this step's head, with `PATH=/usr/bin:$PATH`. Its log is kept outside the repository and its lines are reported to the coordinator, since a handoff cannot hold the output of a run on the commit that adds it. Every `target/` made here is removed afterwards by its absolute path.

Expectations written before the code or the run they test:
- every expected value of the new tests (status 70 and `err` as it was in the regressions; the cap, the whole message, 70 under an ignoring or blocking parent, signal 25 without the mask, and each parent's masks, in the controls), committed in `6fa6c0b` before `runtime.rs` changed;
- the golden set `00 10 00 01 00 00 00 00`, typed before `runtime.rs` changed and seen failing;
- the outcome of each mutation in both runs (`E/04`);
- the second computation's and R14's results (`E/06`, and `VTX-028-code-runs.py`'s description).

### Mutation check of `833aea6` (pull request #115), and the tests added for it
**The mutation agent's check** (comment 7927175948, a same-vendor agent check, read with `gh api`), at `833aea6`, of 122 mutations through `capped`, each against the filtered tests:
- `main.json`, production, `golden.rs` and the new tests, with `--filter codegen::elf::end_to_end::traps`: 66 caught, 49 survived, 0 broken, of 115. `prod.json`, R1 to R11 and G1 to G3 again, with `codegen::`: 14 caught, 0 survived. `finish.json`, with `end_to_end`: 5 caught, 2 survived, of 7.
- **Every production mutant caught**: the constant, both signal numbers, the bit positions, `|` to `&`, the byte order, a zero set, the golden bytes. G1 to G3 survived the traps filter only, the golden test being outside it, and `codegen::` caught them.
- **Caught only by its old-routine check** (the routine put back to SIGPIPE alone, a mutant caught if a regression that fails there passes): T66, T71, T72.
- **Survivors it sorted as a missing test**: T2 (`mask_of` without the colon); T23 (the probe at `ulimit -f 2`, which the old `512 || 1024` accepted); T43, T44 (the past setup at the limit or two bytes past); T46, T47 (a setup twice in the controls' list); T48 (`block() + room`), with T75 to T81, the same hole; T84, T85 (the ignoring and blocking controls run under `Leaves`); T87, T89 (implied by the signal check); T90, T91 (one parent twice); T12, T68 to T70, T88, T94 (guard calls removed; its hostile-parent run fails the suite anyway).
- **Survivors it sorted as making no difference**: T36, T51, T60 (failure messages); T52, T53 (implied by the status); T54, T55 (output the trap never writes); T56, T58, T87 (covered by the unmasked control); T59 (unreachable); T15; T17; T13; T26 (dash only); T18, T19, F7 (concurrency only); F1 (time only).
- Its run lists T67, T74 and T100 as survived as well, which the report does not sort. T74 is argued below. T67 (one program instead of three) leaves the regressions failing on the old routine (its `old-run.txt`, 3 of 3); at the coordinator's request `fd552b6` adds a test that catches it (below). T100 (`cat` reading `/proc/thread-self/status`) reads the same masks from a `cat` of one thread, by my reading, with which the coordinator agrees: no difference.
- **The coordinator's dispositions**: production, all caught; the missing tests T43, T44, T46, T47, T48, T75 to T81, T2, T23, T84, T85, T90 and T91 added in one test-only commit by the implementer agent, and the survivors rerun by the mutation agent on the new head; the guard removals argued by the hostile-parent run; the rest, no difference to any answer, recorded as argued; the `filler` comment corrected.

**`6b7efff`, tests only** (`traps.rs`, in `trap_file_size.rs` since `21f5a58`; production code unchanged):
- Every run first requires the write to start where its setup says: each setup states `Start::At`, `Past(1)`, `Below(room)` or `Unlimited`, and `run_into_err` compares it with what the limit, the file and the redirection give before it starts the shell.
- The controls' lists of setups hold no case twice (`assert_distinct`, in `at_or_past_the_limit()` and on the rooms of the control inside the message), and the rooms lie in 1 to the message's length.
- The cap stays a cap, as section 5.2 says ("at most the part before the limit"): `within_the_cap`, a prefix of the message no longer than the room, now a predicate with a test of its own; how many bytes Linux writes is not required.
- Each control requires of its parents what its name says, read by `cat` started in the program's place (`sigxfsz_left_by`): the ignoring control `IGNORED`, the blocking one `BLOCKED`, the unmasked control's list `[IGNORED, BLOCKED]`, and `control_each_parent_leaves_sigxfsz_as_its_name_says` all three. Each of these controls names its parents once.
- The `filler` comment says `x` begins neither message; both contain it, in "vertex", and `shown` needs only that neither begins with it.
- Three new pure tests: `mask_of_reads_the_line_of_its_field_and_no_other` (a `SigIgnore:` decoy before `SigIgn:`), `a_setup_starts_where_its_limit_and_file_put_the_write` (eight setups, `Start` by hand), `the_cap_admits_only_a_start_of_the_message_no_longer_than_the_room` (five admitted, five refused).

**T23, the block**: the probe now requires 512 bytes to a block, whatever `/bin/sh` is, and names the shell when it fails: POSIX counts `ulimit -f` in 512-byte blocks. Measured by hand on this host: dash 512, bash run as `sh` (`exec -a sh bash`) 512, bash run as `bash` 1,024. Another `/bin/sh` is unchecked. A reviewer may prefer a value per shell.

**The hostile parent** (by reading the code; not run): since the controls require their parents' effect, the blocking control and the unmasked control's list now fail where this test process itself ignores SIGXFSZ (`Blocks` then leaves it ignored and blocked), where before they passed; the ignoring control still passes there. The regressions fail there through the guard, as before.

**The 18 named mutants**, each applied by `mutate.py` in a scratch worktree detached at `833aea6` with `traps.rs` as `6b7efff` has it (SHA-256 `4d1d7d95…`), committed there as a scratch commit and removed afterwards, with `--filter codegen::elf::end_to_end::traps` through `capped`: 18 caught (`E/mut-115/run.txt`). Then each again by hand, through `capped`, to keep each log and the tests that failed (`E/mut-115/by-hand.py`, `by-hand.txt`, `logs/T*.log`). T2 to T48 are applied as the agent listed them; the others are adapted, the same change on the new text, since the text they named is gone (T84, for one, changes `let parent = Parent::Ignores;`).

| Mutant | Applied | What fails |
| --- | --- | --- |
| T2 | as listed | `mask_of_reads_the_line_of_its_field_and_no_other` (`None`, not SIGXFSZ's bit) |
| T23 | as listed | the probe, in 9 tests: "ulimit -f 1 in /bin/sh (/usr/bin/dash) allowed 1024 bytes" |
| T43, T44 | as listed | the check before the run, in the past regression and 4 controls: `At`, `Past(2)`, not `Past(1)` |
| T48 | as listed | the check before the run: `Past(1)`, not `Below(1)` |
| T46, T47 | as listed | "the regressions' conditions: condition … repeats an earlier one", in 4 controls |
| T75, T76 | adapted | the control inside the message: the write starts `Below(0)`, `Below(32)`, not inside 31 bytes |
| T77 | adapted | "the limits inside the message: condition 2 … repeats an earlier one" |
| T78, T79 | adapted | the control inside the message, and the cap's test |
| T80, T81 | adapted | the cap's test (`"e"`, a byte not at the start; `"ve"`, longer than the room) |
| T84, T85 | adapted | the parent check of each control: `Leaves` gives neither ignored nor blocked |
| T90, T91 | adapted | the parent check of the unmasked control: `[IGNORED, IGNORED]`, `[BLOCKED, BLOCKED]` |

**T74, argued** (the past-the-limit regression run on the at-the-limit setup; survived again, run for information): as the mutation agent argued T43 and T44, the kernel treats a write that starts at the limit and one past it alike (`pos >= limit`: EFBIG, and SIGXFSZ), so no routine can pass one and fail the other. The distinction is untested, not a hole in the routine. The past setup is still run, by the four controls over `at_or_past_the_limit()`, which now require it one byte past. Since `6eda1e9` T74 is caught as well, at the coordinator's request ("The round on `1b9de0d`", below).

**Counts**: `capped cargo test -p vertex-compiler --lib --locked codegen::elf::end_to_end::traps`, 21 passed (`E/16-traps-after-tests.log`; 18 before `6b7efff`). `checks.sh` on `833aea6` with `traps.rs` as `6b7efff` commits it: every step passed, the compiler's tests 411 passed and 1 ignored (`E/17-checks-tests-115.log`). Clippy with `-D warnings`: no warning.

The new assertions were written before any mutant was run against them; no file of expected outcomes was written for this run beyond the list, every entry of which was to be caught, as the coordinator asked.

**The move, `21f5a58`, and T67, `fd552b6`** (at the coordinator's request, `traps.rs` being 935 lines, over the project's 800):
- `21f5a58` moves the file-size-limit tests and their helpers into `compiler/codegen/elf/end_to_end/trap_file_size.rs`, declared beside `traps` in `mod.rs`. A pure move: the old file set against the two new ones differs only in the module documentation (the section comment becomes `trap_file_size`'s, and `traps.rs` gets back its documentation of before this step, with a pointer), the imports, and `pub(super)` on `trapping()` and `unmasked()`, which both files use and which stay in `traps.rs`. No test's body changes.
- The same tests run, by count and by name: `capped cargo test … codegen::elf::end_to_end::traps -- --list` before, 21 (`E/19-list-before-move.txt`); `… codegen::elf::end_to_end::trap -- --list` after, 21, the same names, 6 in `traps` (the six of before this step) and 15 in `trap_file_size` (`E/20-list-after-move.txt`). Run: 21 passed after the move (`E/21-tests-after-move.log`) and after T67's test (`E/22-tests-after-t67.log`).
- `fd552b6`: `trapping_programs()` requires its messages to be `[BY_ZERO, BY_ZERO, OVERFLOW]`, the three programs of `trapping()` with both messages. T67 by hand through `capped`: survived at `21f5a58`, 21 passed (`E/mut-115/by-hand-t67-at-21f5a58.txt`); caught at `fd552b6`, 7 tests failed, each on "the trapping programs", one message instead of three (`E/mut-115/by-hand-after-move.txt`, `logs-after-move/T67.log`).
- The 18 named mutants and T74 again on the moved tests, at `fd552b6`, with `--filter codegen::elf::end_to_end::trap`: `mutate.py`, 19 caught, 1 survived, of 20 with T67 (`E/mut-115/run-after-move.txt`, `list-after-move.json`); by hand, the same (`by-hand-after-move.txt`). T74 survives there, as argued above; it is caught since `6eda1e9`.

### The round on `1b9de0d` (pull request #115)
**The reports**, read with `gh api`, same-vendor agent checks:
- The reviewer agent (comment 7928070456): APPROVED WITH NONBLOCKING SUGGESTIONS. F1 (P3): ADR-0014's Validation bullet named `traps.rs`, where the new tests no longer are. F2 (P4): `traps.rs` was 746 lines at `0c7b7d2`, not 719. Not a finding of this change: ADR-0014's Reviewers line, "No reviewer and no guardian has reported on this revision", stale since pull request #111.
- The mutation agent's rerun (comment 7927975838): its survivors of `833aea6`, some split in two by its adaptation to the new text, and 26 new mutants of the new assertions, 76 in all: 36 caught, 40 survived. Every mutant of the coordinator's dispositions on `833aea6` caught. Survivors it calls a missing test: T74 (nothing ties a regression to its setup), N7 (`assert_distinct` compares nothing), N13 (a missing `SigIgn` or `SigBlk` line counts as clear); the guard removals, caught only under a hostile parent. T13 was caught once and not in five reruns.
- The coordinator's dispositions: F1, F2 and the Reviewers line accepted; T74, N7 and N13 added in the same round, production code unchanged; T13 a flaky catch under the mutant, not a flaky test (the correct code passed every run); the rest argued as the mutation agent sorts them.

**What changes** (`6eda1e9`, tests only; this commit, documents):
- F1: ADR-0014's Validation bullet names `compiler/codegen/elf/end_to_end/trap_file_size.rs`. l.356, the accepted list of what the implementing step does, is left as it is: `grep -n traps.rs` finds only it.
- F2: 746, from `git show 0c7b7d2:compiler/codegen/elf/end_to_end/traps.rs | wc -l`.
- ADR-0014's Reviewers line names pull request #111's reviews after `f955397`: at `d5b4a69` the reviewer agent's approval (comment 7916111128) and the guardian agent's report (comment 7916116483); at `37ce8ee`, the head that merged, the reviewer agent's approval (comment 7920534921) and ChatGPT's cross-vendor approval of Y1's acceptance (review 6447250612). The Status line already cites 7916116483 and 7920534921. The Reviewers line says that this step's reviews are on pull request #115. The Date line's entry for this step says so too. No quoted line changes (`git diff … | grep -cE '^[-+] *>'`, 0).
- T74: each regression binds its setup and requires, before it runs, what its name says of it (`Setup::shape`, the limit, whether `err` is appended to, and the start): `(Some(0), false, At)`, `(Some(1), true, At)`, `(Some(1), true, Past(1))`.
- N7: `assert_distinct_fails_on_a_setup_given_twice`, which gives `assert_distinct` two different setups and then the same one twice, and expects the second call to panic with its message.
- N13, checked first: the code did not treat a missing line as clear. `sigxfsz_left_by` panicked ("no … line"), and the guard's parser returns "no … line", which its test already covered. The parse moves into `sigxfsz_in`, which returns which line is missing, and `sigxfsz_left_by` panics on it as before; `a_status_without_the_sigign_or_sigblk_line_is_not_clear` gives it a status without `SigIgn`, one without `SigBlk`, one with a `SigIgnore:` decoy only, and three complete ones, and the guard's parser one without `SigIgn`.
- The line count: with these, `trap_file_size.rs` would have passed 800 lines, so its five tests that run no program, and `status_with`, move into a child module, `trap_file_size/harness.rs`, with the two new tests, rather than a sibling: a child sees its parent's private items, so nothing is made more visible. A reviewer may prefer a sibling. `trap_file_size.rs` is 700 lines, `harness.rs` 159, `traps.rs` 148.

**Results**:
- The tests by name: 23, the 21 of `fd552b6` and the two new (`E/24-tests-round-115b.log`, against `E/20-list-after-move.txt`); 23 passed. The compiler's unit tests at `6eda1e9`: 413 passed, 1 ignored (`E/25-compiler-lib-6eda1e9.log`). Clippy with `-D warnings`: no warning.
- 24 mutants at `6eda1e9`, `--filter codegen::elf::end_to_end::trap`, through `capped`, by `mutate.py` and again by hand: **24 caught, 0 survived** (`E/mut-115/list-round-b.json`, `run-round-b.txt`, `by-hand-round-b.txt`, `logs-round-b/`). T67, the 18 named mutants as before, and:

| Mutant | Applied | What fails |
| --- | --- | --- |
| T74, the past regression on the at-the-limit setup | adapted: `let setup = appended_past_the_limit();` | that regression: `(Some(1), true, At)`, not `(Some(1), true, Past(1))` |
| T74b, the at regression on the limit-0 setup | new | that regression: `(Some(0), false, At)`, not `(Some(1), true, At)` |
| T74c, the limit-0 regression on the at-the-limit setup | new | that regression: `(Some(1), true, At)`, not `(Some(0), false, At)` |
| N7, `assert_distinct` compares nothing | as listed | `assert_distinct_fails_on_a_setup_given_twice`: did not panic |
| N13, a missing line counts as clear | adapted: `None => Ok(false)` in `sigxfsz_in` | `a_status_without_the_sigign_or_sigblk_line_is_not_clear`: `Ok(…)`, not `Err("no SigIgn line")` |

T74, N7 and N13 survived at `1b9de0d` in the mutation agent's rerun (its `second-run.txt`); they were not run again there.

### Skipped tests and why
- **Size and time at three sizes**: nothing in the change depends on the input; the change is one constant, and the generated code is the same length. Not measured beyond the test times above.
- **Not run**: the new tests on CI, whose `/bin/sh` is dash and whose `env` is GNU coreutils (knowledge); the tests with `/bin/sh` as bash (by hand, bash run as `sh` counts 512 bytes to a block, which the probe now requires, below); a supervisor's spoofed success through seccomp_unotify(2) (R14 used `SECCOMP_RET_ERRNO` with data 0); a core file, since no test or run here allowed one.
- **Not written**: a test that sends the generated program a signal other than SIGPIPE or SIGXFSZ, the only kind that would catch options 3 and 4 without the golden listing (above).
- One kernel, 7.0.0-48-generic, as in the earlier steps.

### Correctness/security review notes
- No `unsafe`, no new dependency. The tests start `/bin/sh`, `env` and `cat`, each through the harness's `forking`, with a `Permit`, a time limit and the child reaped (`finish`). Each run has its own directory, mode 0700, removed afterwards; the executable is written while no thread can fork, as before.
- The regressions and the conditions-real control call the guard first: a test process that ignores SIGXFSZ would otherwise let a regression pass on the old routine.
- The evidence names the evidence folder as `<evidence>` or `vertex-evidence/…`, not by its absolute path. `code-runs.py` installs its filter only in a forked child, after `PR_SET_NO_NEW_PRIVS`, just before `execve`.

### Known limitations and outstanding questions
- The limitation for a user of v0.1 is ADR-0014's "If Y1 is accepted and implemented", which VTX-011 carries.
- ADR-0005 T1 still names SIGPIPE alone; the pointer to ADR-0014 is Follow-up 5, outside this task's paths, the coordinator's to schedule. Since pull request #117 (`b1644a4`) the pointer is there, after T1, whose text is not edited.
- What a signal other than SIGPIPE and SIGXFSZ does to a trap is unchanged and stated as outside by section 5.2 (Y1's third text).
- The specification decided every case these tests run; I found no gap.

### Review findings and resolution
- R111-4 (from the brief): run as R14; ADR-0014, "What stays outside any answer", "Validation" and "Review".
- The mutation agent's check of `833aea6` (pull request #115, comment 7927175948): every production mutant caught; the survivors that are a missing test answered by `6b7efff`, and T67 by `fd552b6`; the rest argued, as the coordinator disposed; T74 argued here; T100, no difference, as the coordinator agrees.
- The coordinator: `traps.rs` over 800 lines; the file-size-limit tests moved into `trap_file_size.rs` (`21f5a58`). "Mutation check of `833aea6`", above.
- The reviewer agent on `1b9de0d` (comment 7928070456): approved with nonblocking suggestions. F1 and F2 corrected, and ADR-0014's Reviewers line made true, by this commit. The mutation agent's rerun (comment 7927975838): T74, N7 and N13 answered by `6eda1e9`, the rest argued as the coordinator disposed. "The round on `1b9de0d`", above.

### Next ready tasks and blockers
- **This step**: the same reviewer agent's confirmation of the change since `1b9de0d`, and a specification guardian agent's report on the head, since ADR-0014's record changes, as the coordinator disposed; then the merge. Once merged, ADR-0014's "Between acceptance and the implementing step" is in the past tense it now uses.
- **A pointer at ADR-0005 T1** to ADR-0014 (ADR-0014, Follow-up 5), outside these paths. Added since by pull request #117 (`b1644a4`).
- VTX-011 waits for this task.

### Owner approval if applicable
Not needed for this step: it implements what was accepted by the first row in pull request #111, of which the owner was told.

## Second step: Y1 put forward for acceptance (pull request #111, merged as `54e2c4c`)

The sections below are the second step's, as they stood when it merged. Its header said: branch `docs/VTX-028-accept-y1`, base `f6abea0`, head the commit that added its last revision, after `86ce744`, `9ec5d58`, `261a313`, the coordinator's board commit (`f955397`), `7077b0a` and `0166590`.

## Scope and acceptance criteria
The board's acceptance of VTX-028 (quoted in part):

> The acceptance, with any specification text, merges in its own pull request before any code is written; an answer that changes section 5.2's text or T1 is of the first row of that skill's table, so the owner is told and may overrule it. Then code generation changes, tests first, only if the accepted answer needs it […]

This change is the second step, as the coordinator's brief (`vertex-evidence/coordinator/brief-VTX-028-accept.md`) asks: Y1 put forward for acceptance, its text applied to the specification as accepted text requires, each of the guardian agent's seven points and R110-GPT-1 answered in the record or the text with its evidence, and what the third step owes. `0166590` added what the coordinator's dispositions on pull request #111 ask: R111-1, R111-2 and the guardian agent's points on `f955397`. This revision adds the coordinator's request on `0166590`: the choice's list made complete for every signal of the guardian agent's section 1, run as R13, and a tracer that changes a call named once.
- **What it writes.** `docs/decisions/0014-trap-under-file-size-limit.md`; `docs/specification/language-v0.1.md` (the header's two lines and section 5.2); this handoff; `docs/handoffs/evidence/VTX-028-accept-checks.py` and `VTX-028-accept-runs.py` (new), `VTX-028-apply-texts.py` (brought up to the final texts) and `VTX-028-observations.md` (R11, R12, R13, R7 again and the checks, appended).
- **What it does not write.** No code, no file under `compiler/`, nothing on the board, and not ADR-0005, whose T1 Y1 amends by this record ("ADR-0005 T1, as Y1 amends it"); a pointer there is a follow-up outside these paths.
- **The brief's items, and where each is answered** (record lines of this revision):

| Item | Answered in |
| --- | --- |
| Point 1, Y1 narrows nothing C13 promises, and why | ADR-0014 l.343; "Review" l.498 |
| Point 2, SIGIO, SIGUSR1 and SIGINT: the choice, its cost, a recommendation | ADR-0014 l.364–420 (l.368 a signal sent as the write returns; l.369 the wait, not a withdrawal; l.373–388 each case under each option; l.399–406 the middle mask; l.408 the recommendation; l.410–420 option 3's texts), l.288 (the answer), l.431 (the owner told); "Review" l.499, l.509, l.513, l.517–521 |
| Point 3, "not blocked when it arrives" | specification l.263; ADR-0014 l.125, l.197, l.286, l.320, l.348, l.442, l.446; "Review" l.500 |
| Point 4, a refused `exit_group`, shown with the bytes | ADR-0014 l.109–124 (the bytes at l.114–119, R11; l.124 the filter's actions); specification l.265; "Review" l.501, l.511; observations, "R11" |
| Point 5, "(T1, Y1)" | specification l.252; ADR-0014 l.13, l.307, l.338; "Review" l.502 |
| Point 6, core files beyond SIGXFSZ | ADR-0014 l.455; "Review" l.503 |
| Point 7, section 5.3 and "Beyond the question" | ADR-0014 l.344 (the decision and its reasons), l.453; "Review" l.504, l.512 |
| R110-GPT-1, the message capped, not promised | specification l.260–261; ADR-0014 l.315–316, l.340, l.348, l.193, l.429, l.442; "Review" l.505 |
| The text applied, every applied sentence quoted, R7 run | specification l.4–5, 252, 254, 260–261, 263–265; ADR-0014 l.303–328 and "Applying the texts" l.330–335 |
| The third step's tests | ADR-0014 l.352–362; below, "Next ready tasks" |
| The coordinator's request on `0166590`: a signal sent as the write returns; each case under each option; a tracer that changes a call | ADR-0014 l.368, l.371, l.373–388 (the table), l.391, l.400, l.408, l.288, l.430–431, l.460, l.132 (the tracer); "Review" l.517–521; observations, "R13" |

## Specification and ADR references
- `docs/specification/language-v0.1.md`: section 5.2 (every sentence), section 5.3, section 6.1 (O2's "if a signal ends the process"), section 6.3 (C13), the header.
- ADR-0005 T1, T4 and Validation; ADR-0010 C13; ADR-0011 "What the accepted text says" (C13's reading, and "today's command departs from it") and X4, and the pointer pull request #104 (`e612d55`) added to it; ADR-0012 "Between acceptance and the fix" and "Applying the texts" (the form followed for applying text).
- `compiler/codegen/x86_64/generate/runtime.rs` l.54–103 (the routine; the guardian agent cites l.82–101), `generate/function.rs` l.139–180 (the entries' `je`), `generate/mod.rs` l.81–96 (the alignment check is `#[cfg(test)]` only), `golden.rs` l.24–60. Read, not changed.
- Manual pages of this host (man-pages 6.17): seccomp(2), seccomp_unotify(2), mmap(2), signal(7), F_SETOWN(2const).
- Pull request #110: comment 7857861867 (the guardian agent's seven points, with the coordinator's dispositions), review 6440995837 (ChatGPT's, R110-GPT-1 and the note), comment 7857197181 (the owner's answer on F4), comment 7857496592 (the reviewer agent on `dc8835c`), read with `gh api`.
- Pull request #111: comment 7915294463 (the reviewer agent on `f955397`, R111-1 and R111-2, with the coordinator's dispositions) and comment 7915302775 (the guardian agent on `f955397`, with the coordinator's dispositions), read with `gh api`.
- `PILLARS.md`; `GOVERNANCE.md` ("Delegated engineering authority"); `.claude/skills/vertex-rfc/SKILL.md`; `.claude/skills/vertex-task/SKILL.md`.

## Implementation and files changed
Second step:
- `docs/decisions/0014-trap-under-file-size-limit.md`: the status, date, reviewers, evidence and supersedes lines; "What stays outside any answer" (a filter, by call and action, with the bytes and R11, and which actions leave the calls executed; a signal not blocked when it arrives; the terminal's characters, R12; a process group as owner; a tracer that changes a call); option 1's change and undecided cases; option 2's fourth text, quoted in full; option 3's text; Y1's status, answer, reasons, what would change it, its three texts as amended, "Applying the texts", "How the texts are placed" (points 1, 3, 4, 5, 7 and R110-GPT-1), T1 as amended, "Between acceptance and the implementing step", the implementing step's tests; a new section, "Withdrawing 70 where option 3 keeps it: a choice", with a signal sent as the write returns, a table of each case under each option, and the middle mask weighed; what the owner is told; both limitation statements; "Beyond the question"; Follow-up, with a pointer at ADR-0005 T1 as item 5; Consequences; Validation; "Review".
- `docs/specification/language-v0.1.md`: the header's two lines, the citation before section 5.2's list, item 1, two status sentences and three sentences on what is outside. Nothing else (`accept-checks.py`, and `cmp` against R7's copy).
- `docs/handoffs/evidence/VTX-028-accept-checks.py` (new, committed first as `86ce744`, extended as `7077b0a` and again in this revision), `VTX-028-accept-runs.py` (new: R11, R12, and R13 with its stand-ins), `VTX-028-apply-texts.py` (the final texts, option 3's texts, and option 2's own third text), `VTX-028-observations.md` (appended).

First step (pull request #110): the record as Proposed, the drivers of R1 to R5 and R7 to R10, and their outputs condensed; this file's earlier revision describes them, and `git show f6abea0` has it.

## Decisions (accepted vs proposed)
Nothing is accepted by this change. Put forward for acceptance, by the first row:
- **Y1**: the trap blocks SIGPIPE and SIGXFSZ in its one `rt_sigprocmask` (R+220, `00` to `01`); section 5.2 cites "(T1, Y1)", says the status is 70 under a limit on file size and that the limit caps how much of the message can be written, and says what the guarantee does not cover: a signal not blocked when it arrives, SIGPIPE and SIGXFSZ before step 1 among them, and a filter on system calls that keeps one of the trap's calls from being executed, or ends or signals the process at one of them. T1 is amended to match, by this record.

Choices of mine a reviewer should question:
- **Point 2, the recommendation to keep Y1's treatment**, now given per signal (R111-1). For SIGIO and SIGUSR1, the fourth row, the process that arranged the signal can end the program through the same route with SIGKILL, so option 3 and the middle mask narrow that case without removing it. For SIGINT, the fifth row, that reason does not hold: the case needs the terminal's INTR character set to a byte of the message (R12), option 3 closes it fully (R8, 300 of 300), and I weigh it below every user's interrupt, stop and SIGTERM over a stalled trap. For SIGTERM, SIGXCPU, a timer's signal and any other signal sent as the write returns, option 3 keeps 70 (R13) and the middle mask keeps it for SIGXCPU and the timers' signals only; I weigh 70 in a window of two instructions, which a sender reaches only by timing and in which the sender had asked for the program to end, below the same costs. A reviewer could hold that the first pillar wins outright. The choice is not mine: the coordinator tells the owner which was made and that it is one. The record quotes option 3's texts, and R7 applies them.
- **The middle mask, weighed and not put forward.** It keeps 70 for SIGIO and SIGUSR1 at no cost to the interrupt, stop, SIGTERM or TOSTOP, so it is closer than option 3. I left it out because it removes neither route from the third text, leaves SIGINT by the fifth row open, takes away the end a timer or SIGXCPU gives a stalled trap today, and brings a list of eight exemptions, each a judgement, that section 5.2 must name and later runtimes keep. Its texts are described, not written. It was run only as a stand-in, in R13 (each signal sent as the write returns) and R11 (filters). The recommendation held after weighing it; it is a judgement on the same facts the owner is told.
- **Blocking SIGIO alone, weighed and not put forward.** It costs no user control and keeps 70 for the fourth row's default signal; I left it out because it does not change the third text and draws the set's line through arranged signals.
- **The filter sentence's words differ from those the guardian agent proposed.** The guardian agent and the coordinator's disposition proposed "makes one of the trap's calls fail, or ends or signals the process at one of them". I wrote "keeps one of the trap's calls from being executed, or ends or signals the process at one of them", because seccomp_unotify(2) lets a supervisor answer a call with a spoofed success that the kernel does not execute: a spoofed success of `rt_sigprocmask` leaves SIGXFSZ unblocked, and the proposed words would then promise 70 where the program is ended by SIGXFSZ. Read from the manual page, not run. Both wordings leave out ALLOW, LOG and a supervisor's CONTINUE. The coordinator may prefer the proposed words; then the spoofed success is a case the text promises and no routine keeps.
- **The filter sentence still over-covers**: a filter that refuses only `write` keeps a call from being executed and still gives 70 (R11). The words leave that case unspecified, as the limitation statement does, rather than list filter actions by call.
- **Point 7, section 5.3 left without a sentence on signals.** The first reason I gave, that section 5.3 states no guarantee, was wrong: it states the result modulo 256. The conclusion now rests on three reasons: Y1 changes no word of section 5.3, so the case predates Y1 and Y1 does not widen it; the same question is open for section 6.3, which VTX-034 is changing now, and is better answered once for both; and a reading that binds the status against SIGKILL cannot be the text's. A reviewer may prefer the sentence now; it would be text outside section 5.2, beyond what Y1 was proposed to change.
- **Point 1 answered in the record, not the specification.** C13's cross-reference could be clarified in section 6.3, but section 6.3 is VTX-034's to change now, and Y1 was put forward as touching only section 5.2.
- **The status sentence as two sentences.** R110-GPT-1 asked to keep the status, cap the prefix and keep best effort. One sentence could not do that and say where the limit applies without becoming hard to read.
- **"Not blocked when it arrives"** rather than the guardian agent's "has not blocked": it says when, and covers a signal the parent left blocked.

## Exact test commands and observed results
Every run of a program went through `orchestration/capped` of the worktree, written `capped`; `E` is a scratch folder; `B` is `vertex-evidence/VTX-028/bin`. Each driver is in `docs/handoffs/evidence/` under its `VTX-028-` name.
- **The expected results, before any text changed**: `accept-checks.py` written and run on `f6abea0`'s texts (`python3 -I accept-checks.py <spec at f6abea0> <spec> <record> <handoff>`): 41 checks, 32 failed, 9 passed (checks that hold before and after). Committed as `86ce744` before any text changed.
- **The expected results for the reports on `f955397`, before the texts changed again**: `accept-checks.py` extended and run on `f955397`'s texts: 59 checks, 17 failed, each a check of a fix owed (R111-1, R111-2, the filter sentence, section 5.3's reason, the wait not a withdrawal, the middle mask, the departure until the third step, the handoff's sentence on ADR-0011). Committed as `7077b0a` before the texts changed.
- **R111-2 reproduced**: `f955397`'s `apply-texts.py` and record, `option2`: the copy's section 5.2 holds both "1. blocks SIGPIPE with `rt_sigprocmask`" and "SIGPIPE and SIGXFSZ among them when they arrive before step 1".
- **The programs**: `capped $B/vertex build trap.vtx -o $E/trap` and `… overflow.vtx -o $E/overflow`, exit 0. `trap` equals `$B/trap` (`cmp`; SHA-256 `5ec136d8…`), `overflow` is 630 bytes (`5a5c8392…`), and their last 225 bytes are the same. The compiler is the same at `576d2f4` and `f6abea0` (`git diff --stat 576d2f4 f6abea0 -- compiler/ tools/`, empty).
- **The bytes**: `objdump -D -b binary -m i386:x86-64 --start-address=451 --stop-address=481 $E/trap`: `0f 05` syscall at R+141, then `76 65` `jbe 0x240` (R+246), past the 555-byte file.
- **R11**: `capped /usr/bin/python3 -I accept-runs.py seccomp real-by-zero=$E/trap real-overflow=$E/overflow`: no filter, 70 and the message; `exit_group` answered EPERM, killed by SIGSEGV (139) after the whole message; `write` answered EPERM, 70 and nothing; `rt_sigprocmask` answered EPERM with the reader gone, killed by SIGPIPE (141); `write` answered KILL_PROCESS or TRAP, killed by SIGSYS (159). The same for both traps. `capped strace -f -qq -e trace=execve,rt_sigprocmask,write,exit_group,prctl python3 -I accept-runs.py seccomp real-by-zero=$E/trap`: `exit_group(70) = -1 EPERM`, then `SIGSEGV {si_code=SEGV_MAPERR, si_addr=0xffffffffffffffff}`. `capped /usr/bin/python3 -I accept-runs.py fault …`: RIP at R+246 (file offsets 576 of 555 and 651 of 630), RAX `0xffffffffffffffff`, ZF 1, CF 0, for both. `ps` afterwards: no program left running.
- **R12**: `capped /usr/bin/python3 -I accept-runs.py ttychars`: INTR 3, QUIT 28, SUSP 26; none in either message.
- **R13, for the coordinator's request on `0166590`**: `capped /usr/bin/python3 -I accept-runs.py standins <folder> real-by-zero=$E/trap real-overflow=$E/overflow`: six stand-ins, each the real output with only its last eight bytes, the signal set, changed (Y1's `00 10 00 01 …`, the middle mask's `f8 bf c5 ff ff ff ff ff`, option 3's `ff` eight times); digests in the observations. `capped /usr/bin/python3 -I accept-runs.py window <the two programs and six stand-ins>`: each program traced to its write's syscall-exit-stop, a signal sent with `kill`, the program let go. Both traps alike: today's output and Y1's set ended by each of SIGTERM (143), SIGINT, SIGQUIT, SIGHUP, SIGXCPU (152), SIGALRM, SIGVTALRM, SIGPROF, SIGIO, SIGUSR1, SIGUSR2 and SIGKILL; option 3 exited 70 for all but SIGKILL; the middle mask exited 70 for SIGXCPU, the timers' signals, SIGIO, SIGUSR1 and SIGUSR2, and was ended by SIGHUP, SIGINT, SIGQUIT, SIGTERM and SIGKILL; with no signal, 70; the whole message every time. `capped … accept-runs.py seccomp <the six stand-ins>`: R11's outcomes for every set. `pgrep` afterwards: no program left running.
- **R7 again, on this revision**: `python3 -I apply-texts.py <spec at f6abea0> <record> y1|option3|option2 <copy>`: each new text the record's quoted line, each old text and anchor once; diffs of 13, 13 and 12 lines. `cmp <y1 copy> docs/specification/language-v0.1.md`: identical. Option 2's copy says SIGPIPE alone in item 1 and in its third text.
- **The checks for the coordinator's request on `0166590`**, written and run on `0166590`'s texts before they changed: 75 checks, 14 failed, each a fix owed. Committed with the texts, in one commit, as the coordinator asked.
- **The checks after the texts changed**: `accept-checks.py` on this revision: 75 checks, 0 failed. In the first revision one check was corrected after its first run on the changed texts, and one added: it compared the specification's title section whole, which holds the header, so the header's intended change failed "nothing changes outside the header and section 5.2". The correction and its reason are in the script. No check was changed after `7077b0a`. On its first run on this revision one check failed: it looks for "not a withdrawal", and the bullet then opened "Not a withdrawal". The bullet was reworded ("which is not a withdrawal"), not the check.
- **`orchestration/checks.sh`** is run once, on this revision's head, with `PATH=/usr/bin:$PATH` because this host's `python3` is an asdf shim that fails. Its log is kept outside the repository, and its lines are reported to the coordinator; a handoff cannot hold the output of a run on the commit that adds it. Its `target/` is removed afterwards by its absolute path.

Expectations written before the code or the run they test:
- every check of `accept-checks.py`, before any text changed (`86ce744`), the checks for the reports on `f955397`, before the texts changed again (`7077b0a`), and the checks for the coordinator's request on `0166590`, before its texts changed (committed with them);
- R13's outcomes for each set and signal, and R11's on the stand-ins, in `accept-runs.py`'s description, before either ran: all as expected;
- R11's outcomes for each filter and call, and R12's characters, in `accept-runs.py`'s description, before either ran: all as expected, SIGSEGV included, from the bytes and the entries' `je`;
- the `fault` experiment's RIP, RAX and flags, written after the first R11 run showed SIGSEGV at address -1 and before `fault` ran: as expected.

## Skipped tests and why
- **No code**, so no unit, mutation or second computation of code: they belong to the third step, after Y1's acceptance.
- **Not run for R11**: the filter actions `SECCOMP_RET_KILL_THREAD`, `SECCOMP_RET_TRACE`, `SECCOMP_RET_USER_NOTIF` and `SECCOMP_RET_LOG`; a spoofed success from a supervisor, which the filter sentence's words rest on (seccomp_unotify(2), read only); a refused `exit_group` in a program built with the alignment check, which is `#[cfg(test)]` only and puts the alignment entry after the call; any core file, since `RLIMIT_CORE` was 0 and none was looked for.
- **Not run**: the middle mask beyond R13 and R11 on its stand-in; SIGINT, SIGQUIT and SIGHUP from a real terminal, SIGXCPU from a real limit on processor time, and a timer's signal from a real timer, as the write returns: R13 sends each with `kill` at the same point, which is where such a signal is pending as the write returns, and a window of two instructions cannot be hit by timing on purpose; a reader that names its own process group as owner (F_SETOWN(2const), knowledge); a SIGPIPE or SIGXFSZ sent in the instructions before step 1, a window of a few instructions; signals of the "Core" action other than SIGSEGV, SIGSYS and SIGXFSZ ending a trap.
- **Not done**: the third step's tests, which ChatGPT's note asks for; they are written as what that step owes.
- Everything else as in the first step: one kernel, 7.0.0-48-generic; the kernel's source not read.

## Correctness/security review notes
- R11's filter is installed in the forked child after `PR_SET_NO_NEW_PRIVS`, just before `execve`, and affects only that child and the program it becomes. It kills on any architecture but x86-64 and allows every call but the one named.
- `fault` traces its own child (PTRACE_TRACEME) and kills it after reading the registers.
- The evidence in the repository names the evidence folder as `<evidence>`, not by its absolute path; the scripts take every path as an argument.

## Known limitations and outstanding questions
- **Point 2 is a choice**, recommended and not made: the coordinator tells the owner which was made and that it is one, that the middle mask was weighed, and, from the table under "Withdrawing 70 where option 3 keeps it: a choice", each case under each option, SIGTERM, SIGXCPU and a timer as the write returns among them.
- **Until the third step merges**, the output of `vertex build` departs from section 5.2's step 1 once Y1 is accepted: 153 under a limit on file size where the text then says 70. The record says so ("Between acceptance and the implementing step"), as ADR-0012 did of the command before its fix ("Between acceptance and the fix") and ADR-0011 of the command's departure from C13.
- **Findings outside this task's paths, reported and not changed**:
  - ADR-0005's T1 still names SIGPIPE alone. Y1 amends T1 by this record, and ADR-0005 is not edited in this task. The record's amended T1 is the only place that says so until a pointer is added. The first revision of this file said ADR-0011 and ADR-0012 left the records they amended unedited; that was false: pull request #104 (`e612d55`) added to ADR-0011 a pointer to ADR-0012's W4, which amends X3. **Follow-up for the coordinator**: a pointer at ADR-0005 T1 to ADR-0014, once Y1 is accepted, in a change whose paths include ADR-0005 (ADR-0014, Follow-up 5).
  - `compiler/codegen/x86_64/generate/runtime.rs` (its documentation l.47, "blocks SIGPIPE") and `compiler/codegen/x86_64/mod.rs` say SIGPIPE alone. They change in the third step, which has them in its paths.
- **Pull request #90**, which awaits the owner, would make the first row need the other vendor's review. If it merges before this one, the record's header and status no longer state the procedure that accepts Y1, and the guardian agent's verdict becomes the owner's decision. The coordinator's disposition covers it; nothing here changes for it.
- **The header lines**: Y1's acceptance and VTX-034's both change the specification's header, so they merge one at a time.
- **Beyond the question** (ADR-0014): the compiler ended by a signal raised through an owner on the other end; a signal and the status of a program that does not trap, and of the compiler; the compiler stopped under TOSTOP; core files.

## Review findings and resolution
Each finding was a claim I checked before acting on it. ADR-0014's lines are of this revision.

| Finding | Checked | Answered in |
| --- | --- | --- |
| Point 1 (guardian agent, `dc8835c`): say that Y1 narrows nothing C13 promises | Confirmed: the record only implied it | ADR-0014 l.343; l.452; "Review" l.498; `accept-checks.py` (section 6.3 unchanged) |
| Point 2: "only literally" holds for SIGKILL and SIGSTOP; for SIGIO, SIGUSR1 and SIGINT option 3 keeps 70, and withdrawing it is a choice the owner is told | Confirmed against R4 and R8; R12 run | ADR-0014 l.364–420; l.288; l.430–431; Follow-up l.460; "Review" l.499 |
| Point 3: "a signal the trap does not block" promises 70 against a signal before step 1 | Confirmed | specification l.263; ADR-0014 l.125, l.197, l.286, l.320, l.348, l.442, l.446; "Review" l.500 |
| Point 4: "which the routine ignores" is false of a refused `exit_group` | Confirmed with the generated bytes and R11 (SIGSEGV at R+246) | ADR-0014 l.109–124; specification l.265; ADR-0014 l.322, l.433, l.470; "Review" l.501 |
| Point 5: the list still cites "(T1)" alone | Confirmed; the only citation of T1 in the specification (`grep`) | specification l.252; ADR-0014 l.307, l.338; "Review" l.502 |
| Point 6: "With Y1 the case no longer arises" holds for SIGXFSZ only | Confirmed against signal(7) and seccomp(2) | ADR-0014 l.455; "Review" l.503 |
| Point 7: section 5.2 alone says a signal leaves the status unspecified; "Beyond the question" names only section 6.3 | Confirmed | ADR-0014 l.344, l.453; "Review" l.504 |
| R110-GPT-1 (ChatGPT, `dc8835c`): "the part before the limit appears" promises the message's length | Confirmed | specification l.260–261; ADR-0014 l.315–316, l.340, l.348, l.193, l.429, l.442; "Review" l.505 |
| ChatGPT's note: the third step's tests at, below and past the limit, both messages, regressions apart from controls | Taken as the third step's | ADR-0014 l.352–362; "Next ready tasks" below |
| R111-1 (reviewer agent, `f955397`): the recommendation gives the SIGKILL reason for SIGINT, which the fifth row's terminal cannot send | Confirmed against l.367 (the fifth row), R8 and termios(3) | ADR-0014 l.408 (the reason per signal), l.391; this file, "Decisions"; "Review" l.509 |
| R111-2: option 2's fourth text replaces a "(Y1)" its first sentence lacks, and keeps SIGXFSZ in a sentence that implies it is blocked | Reproduced with `f955397`'s driver and record (`option2`) | ADR-0014 l.234–238; `apply-texts.py` (`OUTSIDE_OPTION2`); R7's option 2 copy; "Review" l.510 |
| Guardian agent, `f955397`, l.265: "acts on the trap's calls" reaches ALLOW and LOG | Confirmed against seccomp(2); seccomp_unotify(2) read for a spoofed success | specification l.265; ADR-0014 l.124, l.197, l.238, l.286, l.322, l.341, l.348, l.418, l.442, l.446; "Review" l.511 |
| Guardian agent, l.339: section 5.3 does state a status, the result modulo 256 | Confirmed | ADR-0014 l.344, l.453; "Review" l.512 |
| Guardian agent, point 2: the wait is not a withdrawal; the middle mask is not weighed | Both confirmed; the mask's bytes computed, and run as a stand-in in R13 | ADR-0014 l.369, l.371, l.399–406, l.408, l.431; "Review" l.513 |
| Guardian agent, section 6: the departure until the third step is not recorded; this file's sentence on ADR-0011 is false | Both confirmed; `git show e612d55` changes ADR-0011 by a pointer | ADR-0014 l.350, l.432, l.463; this file, "Known limitations"; "Review" l.514 |
| Guardian agent, section 7: pull request #90 | Outside this task's paths | this file, "Known limitations"; "Review" l.515 |
| The coordinator, on `0166590`: the choice's list leaves out a signal sent as the write returns (SIGTERM, SIGXCPU, a timer), which the guardian agent's section 1 lists; each case under each option; a tracer that changes a call | Confirmed against the guardian agent's section 1; R13 and R11 on stand-ins run | ADR-0014 l.368, l.371, l.373–388, l.391, l.400, l.408, l.288, l.430–431, l.460, l.132; this file, "Decisions"; "Review" l.517–521 |

The first step's findings, F1 to F5 and G1 to G3, and their resolutions, are in ADR-0014's "Review" and in this file at `f6abea0`.

## Next ready tasks and blockers
- **This pull request**: a specification guardian's report of exactly what changes for a user, a reviewer agent's approval of its exact head, and the owner told, who may overrule it, with point 2's choice named as a choice. It does not merge in the same window as VTX-034's acceptance.
- **What the third step owes**, after the acceptance merges, tests first (ADR-0014, "What the implementing step does"): tests of the generated program, for both trap messages, with standard error a regular file at, below and past the limit, and a guard that the test process does not ignore or block SIGXFSZ. Regressions, which fail on today's routine and pass on Y1's, kept apart from controls, which pass on both:
  - regressions, SIGXFSZ at its default: the write starting at the limit (a limit of 0 on an empty file, and appending at the limit) and past it (appending to a file longer than the limit): status 70, the file unchanged;
  - controls: the limit inside the message, status 70 and the file a prefix of the message no longer than the limit; no limit, the whole message; each regression's conditions with SIGXFSZ ignored or blocked by the parent, status 70; and the program without the mask, at the limit, ended by SIGXFSZ, which shows the conditions are real.

  Each regression shown to fail without the change, each control to pass with and without it; the golden bytes and every test that fixes them changed in the same commit; a mutation check with `orchestration/mutate.py`; a second computation of the routine's bytes or behaviour.
- **A pointer at ADR-0005 T1** to ADR-0014, once Y1 is accepted, outside this task's paths (ADR-0014, Follow-up 5).
- **Blocker for the code**: Y1's acceptance. The smallest decision that unblocks it: accept Y1 by the first row, with Y1's, option 3's or the middle mask's treatment of the arranged signals, or refuse it with the reason.
- VTX-011 waits for this task.

## Owner approval if applicable
Not given and not needed for this change to be reviewed. Y1 is of the first row: the owner is told when it is accepted, and may overrule it. The owner is told, too, that withdrawing 70 for SIGIO, SIGUSR1 and SIGINT, and for SIGTERM, SIGXCPU, a timer's signal or any other signal sent as the write returns, is a choice, Y1's, which treatment was chosen, that the middle mask was weighed, and that the output of `vertex build` departs from section 5.2 until the third step merges.
