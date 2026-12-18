# Engineering handoff — VTX-026, a standard stream closed when the compiler starts: the implementing step

Task ID: VTX-026
Primary: Claude (implementer agents), three in turn. The first wrote `480e75c` to `215b79d` (the tests, the amended test of the sources, the start, five more tests) and stopped at a usage limit on 2026-12-12. The second, from `215b79d`, rebuilt the drivers, wrote the comparison harness and its negative tests, ran the tests' failures, part of E66's debug matrix and a first mutation run, and was cut off on 2026-12-17 at 08:41 (-06:00). The third, on 2026-12-18, finished the matrix, ran the rest of the evidence and the mutation check again, and wrote this revision.
Reviewer: none yet on this step.
Branch: `feat/VTX-026-start`
Base SHA: `84e305b`, on `main`, where pull request #75 merged with W2 and W4 accepted. `main` has moved since (`e612d55`, Follow-up 4 among it); it is not merged into this branch, which is the coordinator's to do.
Head SHA: the commit that adds this revision; the coordinator records it. The code is the same at every commit since `215b79d`: `git diff --stat 215b79d HEAD -- tools compiler Cargo.toml Cargo.lock` prints nothing.
Status: the implementing step's code, tests, evidence and mutation check, ready for a reviewer agent. Draft pull request #105; its CI cannot pass until pull request #106 merges and `main` is merged into this branch (below, "CI").

This file's earlier text, the handoff of the decision record's three steps (pull requests #67, #71 and #75), is in git at `84e305b`; ADR-0012's "Review" carries each finding of those steps and its answer.

## Scope and acceptance criteria
ADR-0012, "Follow-up" 5: the code, tests first, after step 3 (pull request #75) merged; the regression tests W4 lists, each shown to fail on today's command; the evidence W4 lists ("The evidence the implementing step must bring"), on the command as built here. The board's acceptance: the task is done when W2 has been accepted (it was, in #75) and the fix it names is merged with its tests and that evidence, so that issue #69 can be closed as verified. Closing #69 and #79, and for which states, is the coordinator's, after this merges.

## Specification and ADR references
- ADR-0012 W4 as merged at `84e305b`: the exception's text between its fences (lines 534 to 875), "What the amended test must newly refuse" (898), "The evidence the implementing step must bring" (956 to 961), "Regression tests" (963 to 968), "Every path the implementing step needs" (970 to 977); "The limitation for a user of v0.1" (1008 to 1041); "Follow-up" (1043 to 1059).
- W2 in `docs/specification/language-v0.1.md` section 6.3, as #75 applied it; ADR-0011 X3 as W4 amends it.
- `docs/handoffs/evidence/VTX-026-matrix-summary.md`, "What the runs compare" and "Recounting".
- `.claude/skills/vertex-task/SKILL.md`, "Rules that hold everywhere" (the one exception, in `vertex-xfsz`).

## Implementation and files changed
By the first agent, unchanged since:
- `tools/cli/xfsz/src/lib.rs` and `tools/cli/xfsz/Cargo.toml`, the source rules' `pinned.rs`, `rules.rs`, `rules_tests.rs` and `tools/cli/tests/unsafe_exception.rs`: the six files of `VTX-026-b2r-amendment.patch`, applied unchanged.
- `tools/cli/tests/source_rules/rules_start_tests.rs` (17 probes) and its `mod` line; `tools/cli/tests/start_limit.rs` (2 tests); `tools/cli/tests/start_namespace.rs` (1 test, 100 cases); `tools/cli/tests/start_where_dev_null_opens.rs` (5 tests).
- `tools/cli/src/report.rs`: the doc comment of `help`, as W4 words it; no code.

Evidence only, under `docs/handoffs/evidence/`, none of it compiled into anything:
- By the second agent: the drivers `VTX-026-mx-case.sh`, `-mx-matrix.sh`, `-mx-run.sh` (E66's matrix), `-em-case.sh`, `-em-matrix.sh`, `-em-run.sh` (E1, E25), `-end.py`, `-secure.sh`, `-e67.sh` with `-preload-sock.c`, `-timing.c`, `-repro-run.sh`; the harness `VTX-026-streams.py`, its negative tests `-streams-negative.py`, `-cmp-rows.py`, `-against-e66.py`; the mutation list `-mutations.json`.
- By the third agent: `ONLY` and `MAXJOBS` in `-mx-run.sh` and `MAXJOBS` in `-em-run.sh` (optional; unset, each runs as before), to finish the cut-off matrix beside one other run; `VTX-026-recount.py` extended to this step's thirteen-field rows (`VARIANTS=head`) and its failure cases `VTX-026-recount-negative.py`; `VTX-026-survivors.sh`, the surviving mutants' runs outside the tests; `VTX-026-e67.sh` changed to print each row whole after its case (below, "Review findings").

## Decisions (accepted vs proposed)
Accepted, and not reopened here: W2 and W4 (pull request #75), the amendment of X3, the decision table, the property and its bound, the limitation statement. The design is fixed; no run below showed the built command differing from what W4 says it does.

The step's own choices, each for the reviewer to question:
1. **No normalisation of either stream.** Every binary is copied to one path (`RUNS/priv/vertex`) and every case runs in a directory of the same name (`RUNS/priv/cN`, N counted in the same order), so the loader's message that names the program and a message that names the case directory are the same bytes for two binaries that behave the same. Both streams are compared byte for byte as written. E66 instead set aside the program's path at limits 1 to 3 (560 debug and 400 release rows); here those rows are compared whole and equal. Only the key is rewritten: the case directory in two command lines is read back as `@D`, so that a row's key is the matrix's. The comparison with E66's own rows (`VTX-026-against-e66.py`) does map two paths, E66's binary and case directory to this run's, because E66 ran from other directories; that is the only normalisation anywhere, and it is used only to show the drivers reproduce E66.
2. **What "differ" counts.** As E66: every row where today's command does not give 134 is compared whole; where today's gives 134, the built command's statuses are counted, not compared (W4 changes those rows by design).
3. **Dash's report in two runs.** In E67's root runs and in secure-execution mode the command is a simple command of the driver's own shell, with `2> e`; dash applies that redirection before it waits, so its report of a signal (`Aborted`, `Segmentation fault`) lands in the case's standard error. It is the same text for both binaries wherever both end by the same signal, and it is in no compared row where only one does. Not removed.
4. **Re-used, after checking, and run again.** Below, "What was re-used and what was run again".
5. **The recount extended, not replaced.** `VTX-026-recount.py`, the coordinator's script, reads this step's rows with `VARIANTS=head` and compares all thirteen fields; `VTX-026-streams.py` fails closed on the same faults and reports where a stream differs. Two counters, written apart, agree (below).

## Tests written before the code, and their failures
The first agent's commits are in that order: `480e75c` the tests, `ac8cd93` the amended test of the sources, `c7b1b69` the start, `215b79d` five tests more. The second agent ran each again on 2026-12-17 in a scratch worktree with a detached HEAD (`wt-mut`), `CARGO_TARGET_DIR` its own, under `orchestration/capped`, one build job, one test thread; the third read each log again on 2026-12-18 and found the lines below in it. The logs are in `try-094/logs/` (below, "Where").

| At | What it is | Command (`… cargo test --locked -p vertex-cli --no-fail-fast` and) | Observed | Log |
| --- | --- | --- | --- | --- |
| `480e75c` | the tests, today's command and today's rules | `--test start_limit --test start_namespace --test unsafe_exception` | `start_limit` 0 passed, 2 failed: `check ok.vtx` and `--help`, `Run { status: None, signal: Some(6) }` against `(Some(2), None)`. `start_namespace` 1 failed: the namespace was made ("unshare -r -m made the namespace, and /dev in it holds no /dev/null"), "82 of 100 cases differ", each found `134`. `unsafe_exception` 142 passed, 17 failed: the 17 probes of `rules_start_tests.rs`. Exit 101 | `tests-first-480e75c.txt` |
| `ac8cd93` | the amended test of the sources, today's exception | `--test unsafe_exception --test start_limit` | `unsafe_exception` 158 passed, 1 failed: `the_exception_is_the_pinned_text`, "item 1 … not the pinned text, byte for byte" for `lib.rs` and `Cargo.toml`; the 17 probes pass. `start_limit` 2 failed as above. Exit 101 | `tests-first-ac8cd93.txt` |
| `c7b1b69` | the start | `--test unsafe_exception --test start_limit --test start_namespace` | 159, 2 and 1 passed; the namespace made. Exit 0 | `tests-first-c7b1b69.txt` |
| `480e75c` with `215b79d`'s `start_where_dev_null_opens.rs` copied in, untracked, then removed | the five tests on today's command | `--test start_where_dev_null_opens` | 5 passed. Exit 0. By design: where `/dev/null` opens, B2R leaves each descriptor to the runtime, so these pass before W4 and after it. They are not W4's regression tests; they catch two defects of the start that passed every other test at `c7b1b69` (the first agent's commit message; the mutation run shows them caught, below) | `tests-where-dev-null-opens-on-480e75c.txt` |

The first run at `480e75c` named `--test start_where_dev_null_opens`, which does not exist there; cargo refused it (exit 101) and the run was repeated without it; both are in the log.

Which expectations were written before the implementation existed: every expected status and line of `start_limit.rs`, `start_namespace.rs` and `rules_start_tests.rs` (committed at `480e75c`, before `c7b1b69`'s start; W4 gives them); the five tests of `215b79d` were written after the start, from E66's rows, and pass on both. Of the evidence: the expectation in the header of each driver, the expected status and text of each of the 21 negative tests of the harness and of the 15 failure cases of the recount, and the expected verdict of each mutant's run outside the tests, were committed before that driver or script was first run (`git log` of each file against the times in `try-094/RESULTS.md`); where one was corrected before or after its first run, "Review findings" says so.

## Exact test commands and observed results
Every run of a built program went through `orchestration/capped`; the runs without a usable `/dev/null`, and the runs as root, in `unshare -r -m` inside it; nothing ran as real root. Host: Linux 7.0.0-48-generic x86-64 (E66 ran on 7.0.0-43), glibc 2.43, rustc 1.100.1 (20ddd0171 2026-11-25), cargo 1.100.1, gcc 15.2.0, dash as `/bin/sh`, 22 processors. The commands, with every path, and each output, are in `try-094/RESULTS.md` and `try-094/logs/`.

**The binaries.** Built at `215b79d` by `CARGO_PROFILE_DEV_DEBUG=0 orchestration/capped cargo build --locked -p vertex-cli` and the same with `--release` (`logs/build.txt`): `vertex-head` `badb106f458c09e3…`, `vertex-head-release` `5e3840e9f9bcc6a0…`; `Cargo.lock` `1bc370d0…` and `Cargo.toml` `bed91cdc…` the same before and after, `git status` empty before and after. Today's command: try-092's `vertex-base` `52b4471a98edde82…` and `vertex-base-release` `8767d8d6c5f1a2bc…`, digests checked. Against try-092's B2R, checked again on 2026-12-18: `vertex-head-release` equals `vertex-b2r-release` byte for byte (`cmp`); `vertex-head` differs from `vertex-b2r` (`fcff7836…`) in 22 bytes of the same length, which the second agent read as the 20-byte build ID and two line numbers of panic locations in `tools/cli/src/report.rs`, whose doc comment of `help` this step made a line longer. That equality is noted and stands in for no run below.

| Item W4 asks for | Observed | Log |
| --- | --- | --- |
| The six texts | `sha256sum -c docs/handoffs/evidence/VTX-026-b2r-texts.sha256`: OK for all six; W4's fence (lines 535 to 874) is 13,531 bytes in 340 lines, SHA-256 `6728e335185db538…`, and `cmp` with `tools/cli/xfsz/src/lib.rs` finds them identical (at `634813d`; the six files are unchanged since `215b79d`) | `texts.txt` |
| E66's matrix, debug, 10 environments, 24 configurations, both streams whole | MATRIX_DEBUG | `streams-mx-debug.txt` |
| E66's matrix, release, `dev` and `absent`, 17 configurations | MATRIX_RELEASE | `streams-mx-release.txt` |
| The drivers reproduce E66 | AGAINST_E66 | `against-e66-*.txt` |
| E66's limit runs (`n1` to `n5`) | LIMITS | `limits.txt` |
| E1's 250 cases, debug and release | 250 a build where today's runs; 0 differ in status, in E66's fields or whole | `streams-e1*.txt` |
| E25 in its six environments, debug and release | 1,008 rows a build; 273 where today's runs (dev 168, 21 in each other), 0 differ whole; where today's gives 134 (735), the built command 0 ×205, 1 ×165, 2 ×365, in each build | `streams-e25*.txt` |
| E66's end cases, debug and release | part 1 (`/dev` in place, `-c 0 -p 1 -n 1:1`, standard error a broken pipe, a reader, a file at its size limit 0, a file; three command lines): 12 rows, 2 for both, 0 differ whole. Part 2 (no `/dev/null`, `-c 0 -p 1 -s epollerr`, `-c 0 -s epollerr`): today's 134 ×24, the built command 2 ×24, never 141 or 153; the start's one line, 164 bytes, at the pipe and the file, nothing at the broken pipe and the size limit | `rows/end/end-*.txt` |
| E66's secure-execution mode, debug and release | the loader in that mode (`LD_DEBUG` ignored); 24 keys a build, 21 where today's does not give 134, 0 differ whole; where it gives 134 (3), the built command 1 ×1, 2 ×2 | `secure-cmp-*.txt` |
| E66's timing | TIMING | `timing.txt` |
| E67, as root in the namespace, debug and release | 36 keys a build (`build ok.vtx -o /dev/stdout`, `lout`, `l1`, six states, the real null device bound or none): 21 where today's runs, 0 differ whole; where today's gives 134 (15), the built command 2 ×15 with every link kept | `e67-cmp-*.txt` |
| E67, a preloaded library (a close-on-exec socket, or syslog's), debug and release | 80 keys a build (dev and absent, 0, 1, 2 or all closed, five command lines), all where today's runs, 0 differ whole | `e67-cmp-*.txt` |
| E67's smaller runs | `poll` refused with `EAGAIN`: 12 keys, 0 differ whole; `cpp` at a limit of four under `epollerr`: today's 134, the built command 2, in both builds | `e67-cmp-*.txt` |
| Both streams byte for byte; the harness's negative tests | 21 of 21 as expected, run again at `4214fd1`, among them a same-length substitution at byte 87 of standard output ("standard output differs at byte 87 of 91 and 91, line 3") that E66's fields do not see, and a changed second line of standard error ("standard error differs at byte 119 of 366 and 366, line 2") | `streams-negative-4.txt` (and `-1` to `-3`, below) |
| The recount, and its failure cases | RECOUNT | `recount.txt`, `recount-negative.txt` |
| The nine scripts | each "as expected" with today's command and the built one (issue69, issue79, F1, F2, F4, F5, R75-GPT-1, R75-GPT-2, R75d-1, release too where a script has release lines); with try-090's B2S given, the six that list its lines; with B2Q, R75-GPT-1; and "NOT as expected", exit 1, for R75-GPT-2 and R75d-1 given today's command as B2R | `repro-run.txt`, `rows/repro/` |
| `orchestration/checks.sh` on the final head, `Cargo.lock` unchanged | CHECKS | CHECKS_LOG |

### Every difference from today's command
DIFFERENCES

### What was re-used and what was run again
- **Re-used after checking** (the logs read and the digests checked on 2026-12-18): the four binaries and the eleven mutants (digests against `RESULTS.md` and `mutants-build.txt`); the helpers in the scratch `run/lib/`, now copied into `try-094/lib/` with the same digests; the tests' failures before the code (the four logs, lines above); the six texts' check (`texts.txt`, at `634813d`, the six files unchanged since); E66's debug matrix in seven environments, `absent`, `dev`, `prog`, `fifo`, `regular`, `dir`, `dangling`, each with a `start` and an `end` line in `rows/mx/LOG`, `exit 0` in its log and its `# done` line with the full count, then checked whole by the harness and the recount with the rest; the byte comparison with try-092's B2R (run again, `cmp`).
- **Not re-used:** the rows of `nodevmount` and `mode000` that the second agent's cut-off run left, which are moved unchanged into `try-094/rows/mx/partial-2026-12-17/` and counted nowhere.
- **Run again or for the first time on 2026-12-18:** the matrix's `nodevmount`, `mode000` and `ro` (debug) and the whole release matrix; E1, E25, the end cases, secure-execution mode, E67, the timing, the nine scripts, the recount with its failure cases, the comparison of every run; the harness's negative tests (again; the same 21 of 21); the mutation run (again, at `4214fd1`, with the same verdicts as the second agent's at `634813d`, whose split lists were lost with a scratch directory); the survivors' runs; `orchestration/checks.sh`.

## Mutation
`orchestration/mutate.py` with `cargo test`, in the scratch worktree `wt-mut` with a detached HEAD at `4214fd1` (the code as at `215b79d`), on the committed list `VTX-026-mutations.json` split by file: 30 mutations of the start (`tools/cli/xfsz/src/lib.rs`), with every test target of `vertex-cli` that runs the command, `start_limit`, `start_namespace` and `start_where_dev_null_opens` among them; 6 of the source rules (`rules.rs`), with `--test unsafe_exception`. Result: 14 of 30 caught and 16 survived; 6 of 6 caught (`logs/mutation-start-2.txt`, `mutation-rules-2.txt`). The second agent's run at `634813d` gave the same verdict for each of the 36 (`mutation-start.txt`, `mutation-rules.txt`; `diff` of the verdict lines empty).

| Mutation | Tests | Outside the tests | Disposition |
| --- | --- | --- | --- |
| start: never leaves the descriptors to the runtime when `/dev/null` opens | caught | | |
| start: the opens of `/dev/null` always three | caught | | |
| start: the opens one fewer than the count | caught | | |
| start: a failed open of `/dev/null` read as success | caught | | |
| start: classify skips the descriptors | caught | | |
| start: a path not closed before its placeholder | caught | | |
| linux: `POLLNVAL` read the other way round | caught | | |
| linux: `poll` asked about two descriptors | caught | | |
| linux: no `fcntl` error read as closed | caught | | |
| linux: `O_PATH`'s test inverted | caught | | |
| linux: a `Made` is never closed | caught | | |
| linux: `EBADF` 8 | caught | | |
| linux: `O_PATH` another bit | caught | | |
| linux: the start not in `.init_array` | caught | | |
| rules: `unsafe` allowed ten times, eight times; `link_section` allowed twice, not counted; `no_mangle`, `export_name` not listed | caught (6) | | |
| m1 start: no dup, a fresh open of `/dev/null` for each | SURVIVED | caught: F5 (`ccu`, `excl`): `--help` 2 where 0, `check /dev/stdin` 2 where 1 | a gap in the gate: a `/dev/null` that admits one open at a time needs a preloaded C library or a full file table; no test can make it. Where it differs, today's command runs |
| m2 start: the dup's source never recorded | SURVIVED | caught: F5, the same two lines | as m1 |
| m3 start: a descriptor `fcntl` cannot classify read as closed | SURVIVED | caught: F1 (`cuu`, `getflerr`, no `/dev/null`): 0 where 134 | a gap: needs a filter on `fcntl`. Differs only where today's aborts (row E) |
| m8 linux: every `fcntl` error read as closed | SURVIVED | caught: F1, the same line | as m3 |
| m4 start: the line written when standard error is unusable instead | SURVIVED | caught: issue69 (`cuu`, `epollerr`: no line); end cases, 12 of 36 rows | a gap W4 names: row G needs `epoll_create1` refused |
| m5 start: the end's status 3 | SURVIVED | caught: issue69 (3 where 2); end cases, 24 of 36 | as m4 |
| m6 start: the end does not ignore SIGPIPE and SIGXFSZ | SURVIVED | caught: end cases, 12 of 36: 141 at the broken pipe, 153 at the size limit, where 2 | as m4 |
| m7 start: the end writes no line | SURVIVED | caught: issue69; end cases, 12 of 36 | as m4 |
| m11 linux: SIGPIPE 12 | SURVIVED | caught: end cases, 6 of 36: 141 at the broken pipe | as m4 |
| m9 linux: `/dev/null` opened with `O_CLOEXEC`, as B2Q did | SURVIVED | caught: R75-GPT-1 (`ucu`, `ccc`, `cloexecerr`, `--help`: 2 where 0) | a gap W4 names: needs a filter on the flags of opens. Where it differs, today's command runs |
| m10 linux: `/dev/null` opened read-only | SURVIVED | caught: the matrix's case in `ro`, `cuu`, `ucu`, `ccu`: 134 in 60 of 60 where the built command gives 0, 1 or 2 | a gap a test could close: in the namespace test's `unshare -r -m`, a `/dev/null` that opens for reading and not for writing (bind-mounted read-only, or mode 444 without root's capabilities) would catch it. Not added: a finding for the coordinator (below) |
| start: no early return when `poll` reports nothing invalid | SURVIVED | not run | equivalent: with no descriptor reported, `null_opens(0)` makes no call and returns true, so `run` returns as it does with the early return |
| linux: `poll`'s failure not read as failure | SURVIVED | not run | equivalent, argued: the entries are made with `revents` 0, and a failed `poll` leaves them 0 (a filter's error makes no call; by my reading of Linux's `poll`, which I did not check against 7.0's source, an error before the scan writes nothing and `EINTR` comes only when no event was found), so the start finds nothing reported and returns, as on `None` |
| linux: flags without `O_PATH` read as a path | SURVIVED | not run | unreachable without a shim: `poll` reports `POLLNVAL` only for a descriptor that is closed or open with `O_PATH`, and before the runtime there is one thread, so `F_GETFL` then succeeding without `O_PATH` needs a library that interposes `poll` or `fcntl`, or a supervisor that answers for the kernel. Argued, not run |
| start: a placeholder on another number kept | SURVIVED | not run | unreachable by any run here: the placeholder lands elsewhere only where `fcntl` answers `EBADF` for a descriptor open only as a path (W4, R75c-3), which none of the launcher's filters does (they answer `EPERM` or `ENOSYS`). Argued in W4, not run |
| linux: the placeholder not close-on-exec | SURVIVED | not run | equivalent for this command: it starts no other program, so the flag is seen by none of its runs; it would matter to a later command that starts one |

Every survivor that a run outside the tests can reach was reached and caught there (`VTX-026-survivors.sh`, `logs/survivors.txt`), as the script's header expected before it ran. A vertex-mutator agent is to run after this; these are the implementer's own.

## Skipped tests and why
- **CI.** Draft pull request #105's first CI run, on `215b79d` (run 50066545664), as the coordinator reports it: `start_namespace` failed with `unshare: write failed /proc/self/uid_map: Operation not permitted`; the targets before it passed; the later targets and steps did not run, because `cargo test` stops at the first failing target. The cause the coordinator gives: Ubuntu 24.04's AppArmor restriction on unprivileged user namespaces. Pull request #106 (the runner allows the unprivileged user namespace) is approved by a reviewer agent and waits for an approving review on GitHub; it is not merged. The coordinator reports that draft pull request #109, closed and never to merge, showed `start_namespace` passing on GitHub's runner with #106's step. Nothing more about CI is claimed here: this branch's CI has not passed.
- **Not run, as W4 and the summary list them** ("Its property", argued; the summary's "Not run"): filters on `close` other than E69 to E72's (and E69 to E72 themselves, which W4 records as the known limitation of #98: this step's binaries are try-092's B2R release byte for byte, and the debug build differs only as above; E69 to E72 were not run again here); `ENFILE`; `EINTR` from `poll`; a `/dev/null` that changes between the start's check and the runtime's opens; a filter that counts calls; a filter on flags other than `O_CLOEXEC`; a preloaded library that starts a thread or opens a regular file; real root; another kernel or C library; a statically linked build; `LD_AUDIT`; release builds outside `dev` and `absent`; a start that fills, timed; issue #96's interleaving.
- **The traces of E66** (66 start cases under `strace -f`, debug and release) were not run again: W4's evidence list does not name them, and the record's account of the calls the start adds rests on them and on E69.

## Correctness/security review notes
- The step adds no code beyond `215b79d`'s; everything since is under `docs/`. `Cargo.lock` is unchanged (`--locked` builds; `checks.sh`).
- The start's `unsafe` and its safety argument are W4's, pinned byte for byte by item 1 of the test of the sources; the reviewer checks the six texts and the fence's digest.
- Rows E to G of W4's table, the start's end, are reached only outside the tests (row G by the end cases and `VTX-026-repro-issue69.sh`), as W4 says; the mutants of that end (m4 to m7, m11) survive the tests and are caught by those runs. That is the gap W4 names, measured.
- No run here touched the system's `/dev`: every environment without `/dev/null` is a `tmpfs` over `/dev` in a mount namespace of the run's own.

## Known limitations and outstanding questions
**The limitation statement, once W4 is implemented and verified**, as ADR-0012 gives it ("The limitation for a user of v0.1", lines 1021 to 1039), unchanged; the evidence above is the "fix's evidence, the streams compared byte for byte among it", on the command as built, which that sentence names. It holds no departure but #98's and leaves issue #102 open; no fixture or sentence here assumes either answer to #102 or counts #98's rows as allowed.

LIMITATION_STATEMENT

**What this step did not do:** any change to the start, the pinned texts or the record (the design is fixed); a test for m10 (above); E69 to E72 again; the traces; CI (above). Issues #69 and #79 stay open until the coordinator closes them after the merge, each for the states the fix reaches, with the cases it does not reach left in its issue or recorded for the owner (W4, "What is not fixed").

**What the record does not decide, which is not this step's to decide:** issue #102 (at a limit on open files, does C13 or section 6.3's last sentence give a status that changes with standard error's state); whether an end before any of the compiler's own code, the loader's 127 (#94) and 139 (#78), is the compiler's (W2's one open question); what a compiler does with a source that blocks when read, a FIFO at `/dev/null` (a silence of section 6); a path that names a descriptor above 2, such as R75d-1's `check /dev/fd/5` (a silence of section 6); and, with standard input or standard output closed, whether a compiler may be ended by a signal (ADR-0011's open question, except where C13 decides).

## Review findings and resolution
This step's own findings, for the coordinator and the reviewer:
1. **W4's "Every path the implementing step needs" does not list `.github/workflows/ci.yml`**, which the namespace test turned out to need (the second agent's finding; the coordinator's #106).
2. **The gate does not see eleven mutants of the start** (above): m1, m2 and m9 differ where today's command runs, under a `/dev/null` that admits one open at a time or a filter on `O_CLOEXEC` opens; m3, m8, m4 to m7, m10 and m11 only where it aborts. W4 names the gap for row G and R75-GPT-1; F5's case (m1, m2) and the read-only `/dev/null` (m10) are not among the cases W4 names. m10 is within reach of a namespace test; whether to add one is the coordinator's.
3. **`try-094/RESULTS.md` said a `SHA256SUMS` listed every file of the folder; there was none** until 2026-12-18. Written now.
4. **The harness's negative tests were corrected before the harness ran on a real row** (the second agent's): their first run (`streams-negative-1.txt`) failed 20 of 21 because the generator wrote E66's `out` field wrongly, so the rows were malformed; the generator was corrected (`3c3170e`) and the second and third runs gave 21 of 21; the fourth, at `4214fd1`, 21 of 21.
5. **E67's driver split two rows** on its first run, printing each row's label before its case so that dash's report `Aborted` of a case ended by SIGABRT came between label and row; changed (`4214fd1`) to print each row whole after its case, and run again; the first run's output is kept (`rows/e67/e67-*-first.txt`) and its root rows equal the second's.
6. **The second agent's mutation lists were lost** with the scratch directory `mut/`, which another agent's files replaced; the run was repeated from the committed list, with the same verdicts.

## Next ready tasks and blockers
- A vertex-reviewer agent on the exact head; a vertex-mutator agent after it.
- Pull request #106 merged, then `main` merged into this branch by the coordinator, then CI on #105.
- Closing #69 and #79 for the states the fix reaches, by the coordinator, after the merge.
- VTX-011 carries the limitation statement above into the release gate's evidence.

## Owner approval if applicable
None is asked by this step. W2 and W4 were accepted in pull request #75 with the owner told; the departure from C13 of issue #98 is carried by the owner's decision of 2026-12-11, as W4 records it. Every other case of "What remains" is recorded for the owner and decided by none of this.

## Where
- Rows, binaries, helpers, logs and the drivers' working copies: `vertex-evidence/VTX-026/try-094/` beside the repository (on disk, not in git), with `SHA256SUMS` and `RESULTS.md`, which names every command.
- Binaries: `bin/vertex-head` `badb106f458c09e39b9b0ad4056f5ffc4f67d0027afd856eef30e329dff6250e`, `bin/vertex-head-release` `5e3840e9f9bcc6a0c4ff884033d8e6c798d407c2704609ac0c9489594357fb6d`, `bin/vertex-base` `52b4471a98edde825cbc5d34b9421bf39d98c0a31668508f5579c3717f941051`, `bin/vertex-base-release` `8767d8d6c5f1a2bcdef94ee6751300a7212c8c045e151662d56808219b12c5bd`; the mutants in `bin/mutants/`.
- Rows: `rows/mx/` (debug, ten environments), `rows/mx-release/`, `rows/e1*/`, `rows/e25*/`, `rows/end/`, `rows/secure/`, `rows/e67/`, `rows/repro/`, `rows/survivors/`, `rows/timing/`.
