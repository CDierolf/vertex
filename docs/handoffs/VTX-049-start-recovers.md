# Engineering handoff

Task ID: VTX-049, its second step: the code. `vertex-xfsz`'s start as RFC-0006 gives it (issues #69, #79 and #96)
Primary: Claude (the session vertex-architecture) for the code, the records and the measurements; two other authors for the tests, see "The tests"
Reviewer: vertex-review (a Claude session that wrote none of this), then ChatGPT
Branch: `feat/VTX-049-start-code`; the tests come from `feat/VTX-049-start-tests`, joined with the code in `ee905b3`
Base SHA: `9e071a0` (`main`, with RFC-0006 accepted); `6790537` merged in since
Head SHA: the branch's head, which the report to the coordinator names
Status: ready for the last readings. The code, the tests, the sentences and the measurements are done. The pull request is #150

## Scope and acceptance criteria
The owner has answered both questions in RFC-0006 with "Yes", as the coordinator reports: v0.1 takes this change, and waits for it. The board entry of VTX-049 and "What the implementing step must bring" in RFC-0006 say what this step owes. This file covers all of it but `orchestration/checks.sh` and CI on the joined head.

| Asked | Where |
| --- | --- |
| 1. The text | `tools/cli/xfsz/src/lib.rs`, SHA-256 `6b203961…` |
| 2. The tests | "The tests", below, written by their second author |
| 3. All of W4's evidence, and RFC-0006's own runs, again | "W4's evidence again", below, but for parts of the second search: "Skipped tests" |
| 4. `VTX-034-enfile-rowe.sh` | the same |
| 5. ADR-0017's starts in secure-execution mode | the same |
| 6. `checks.sh` and CI | not run here; see "Skipped tests" |
| 7. The mutation check | "The tests", under "Defects"; not by the author of the code |
| 8. The sentences | "Where each row went", below |
| 9. A new conformance run and release candidate | their own tasks |

## Specification and ADR references
- RFC-0006, which amends ADR-0012's W4; ADR-0011 X3 and ADR-0017 U1, the exception for `unsafe` and the rule that the text is pinned.
- `docs/specification/language-v0.1.md`, section 6.3. No text of it changes.

## Implementation and files changed
- `0ccfd4b`: `tools/cli/xfsz/src/lib.rs`, by the diff in RFC-0006 and the commands that it gives: 606 lines, 24,710 bytes. With it the pinned copy, `tools/cli/tests/source_rules/pinned.rs`, and the lines of the counts in `rules_start_tests.rs` and `rules_entry_tests.rs`. No rule of the test of the sources changes.
- `8aabab0`: the test of W4's old row B goes, from `tools/cli/tests/start_mutation_cases.rs`. It asked for SIGABRT where `poll` fails and one descriptor is closed. RFC-0006's rows B1 to B6 end that, and the new tests hold them.
- `612d7a5`: three corrections in RFC-0006, each marked there with its day: row 27 and issue #79 (G6-2), the third descriptor in 45 of the 75 starts (R049-24), and what the decision of 2026-12-11 covers (R049-25).
- `f7d0857`: the sentences that the change makes false, and one comment in `tools/cli/src/report.rs`. That comment keeps its number of lines, because the executable carries line numbers.
- `53b5956`: the board's branch, and one row of the first step's handoff.
- `a913d47`: what the first review found in the records (C049-2 to C049-7).
- `6f23194`: a correction in RFC-0006, "What gets worse", 1, on a question from the author of the tests.
- `8494bea`, merged in: the tests for C049-8 and C049-9.
- `e7ae03e`, merged in: the test for C049-15.
- `5b029c3`: `main` at `30ef70c` merged in, by the coordinator.
- `1713271`: the tests' crashes start no crash handler ("The tests' crashes on GitHub's runner").
- `ee905b3`: the tests and the code joined, by the coordinator: `tools/` is the tests' branch file for file, the documents are this one's.

### Where each row went
The lines are those of this branch. What is added to an accepted record begins with "Since VTX-049's implementing step"; in ADR-0015, with "(Note of 2027-01-01, by RFC-0006:". No line of an accepted record moves but for the five new entries at the end of ADR-0012's "What remains", lines 1049 to 1053.

| Record | Row of "What the records then read": line |
| --- | --- |
| ADR-0012 | 1: 302. 2: 331, 332, 333, 338. 3: 339. 4: 48, 960. 5: 496. 6: 498. 7 and 35: 472. 8: 474. 9: 476. 10: 478. 11: 492. 12: 508. 13: 512. 14: 538, 896, 899. 15: 892. 16: 915, 916, 1085. 17: 930, 931, 933, 934, 936, 937, 940 to 943. 18: 948. 19: 949. 20: 952. 21: 953, 1044. 22: 957. 23: 990. 24: 1027, 1029. 25 and 26: 1031. 27: 1041, 1042, 1048 to 1052. 28: 1055. 34: 270. 36: 531. 37: 950. 38: 951, 1043. 41: 1095. 43: 464. 44: 987, 1075. 49: 1102 |
| ADR-0016 | 29: 96, 97, 598. 30: 590, 592. 31: 597. 39: 496. 42: 619. 50: 418 |
| ADR-0017 | 32: 69, 103. 33: 80, 401. 40: 400, 402, 404 |
| ADR-0015, notes only | 45: 219. 46: 258. 47: 269. 48: 152 |
| `tools/cli/src/report.rs` | 51: 93 to 101 |

The pointers that the first step had put into ADR-0011, 0012, 0016 and 0017 now say that the code is there.

**Where the text goes beyond the table, or differs from it.** A reviewer should look at these first:
1. Row 26 says who opens `/dev/null` after a failed `poll`. The limitation for a user (ADR-0012, 1029) now names both, the Rust runtime and the start.
2. Row 49 says "#69 for row B3′ alone". Line 1042, a policy that kills a call, stays under #69 by row 27. So line 1102 says "#69 for RFC-0006's row B3′, beside the policies that kill a call".
3. ADR-0012's Date line names the change. No row asks for it.
4. In row 24, what is said of `fcntl` stands in a sentence of its own. The sentence before it reports the owner's answers of 2026-12-21, and those do not cover `fcntl`.
5. Row 27 gives one sentence each to the cases of "What gets worse". They are three entries of "What remains", under the issue that each goes to: #98 for 1, and for 4 to 7 and 9; #120 for 2 and 8.
6. Row 29 says of row B3′ at a full table that it "was not run". It has been run since, and ADR-0016, line 97, says so.
7. ADR-0012's line 1053, the starts that read the process's own memory list, is asked for by no row. It was added after the third review (C049-11, issue #152).

## Decisions (accepted vs proposed)
No new decision on the design, the text or the sentences: they are RFC-0006's.

**One reading, which is not the owner's words.** The coordinator read on 2027-01-01 what the owner's decision of 2026-12-11 covers (issue #98): the `close` of what the start itself opened in step 3, refused at a limit on open files or killed, and only in starts that the command without W4's fix ran. RFC-0006 has it under "Owner decision" and in point 9, marked as the project's reading. The 75 starts of row E with a refused `close`, and the `close` calls that this change adds, are outside it, and the owner is still asked about them.

## Exact test commands and observed results
Linux 7.0.0-56 on x86-64, rustc 1.100.1. Everything that the repository builds ran through `orchestration/capped`, and in a process space of its own. What was expected was written down before each run. The rows, the scripts and the expectations are in the evidence folder, `VTX-049/built/`, which is not in the repository.

**The programs.** "Today's" is the command of `6e41ce0`, the release candidate's.

| Program | Built by | SHA-256 |
| --- | --- | --- |
| the new release executable | `orchestration/release-build.sh release`, in a clean clone at `9664a36` and before that at `0ccfd4b` and `8aabab0` | `ec26ce2877b0a2dc46dbc8e030998411139f851a687a57afeb07ac12c5ebb500` |
| the new debug executable | `orchestration/release-build.sh debug`, the same clone | `5badfe45bdffeed5cfbfdd9dbcbccb4a505e0285ede60d2db83d496eab65dc58` |
| today's, release and debug | the same script at `6e41ce0` | `40118329…` and `1147f41e…` |

The new release executable is the same file, byte for byte (`cmp`), as the one that RFC-0006 was measured on. So the record's figures are about this executable already. RFC-0006 asks for them again all the same, and they were made again, but for the parts of the second search that "Skipped tests" names.

### The workspace
All before the tests were joined in. The code is that of `8aabab0`; `report.rs` has had one comment since.

| Command | Revision | Result |
| --- | --- | --- |
| The extraction and `git apply` that RFC-0006 gives, then `sha256sum tools/cli/xfsz/src/lib.rs` | `0ccfd4b` | `6b203961…`, 606 lines, 24,710 bytes |
| `cargo test --workspace --locked --no-fail-fast` | `9664a36` | 804 passed, 0 failed, 3 ignored |
| `cargo fmt --all --check`; `cargo clippy --workspace --all-targets --locked -- -D warnings`; `cargo doc --workspace --no-deps --locked` with `RUSTDOCFLAGS="-D warnings"` | `53b5956` | pass |
| `orchestration/check_board.py`, `orchestration/check_harness.py` | `53b5956` | pass |

Since `53b5956` the documents have changed and the tests have joined. `lib.rs` is the same file in `ee905b3`. The workspace's tests have not been run again on the joined head by this author.

### W4's evidence again
"Today's rows" below are made again with today's command beside the new one.

| Asked | What was run | Result |
| --- | --- | --- |
| E66's matrix, release | `dev` and `absent`, 18,360 starts with each program | 14,140 work today, and none of them differs in status, either stream or the files left |
| E66's matrix, debug | ten environments, 104,760 starts with each program | 75,680 work today, and none of them differs |
| The sets beside the matrix, `close`, one fault by count, two at once, `epoll_create1` killed; E1, E25, the end cases, secure-execution mode | RFC-0006's own sets ("Validation") | As in RFC-0006, figure for figure. Beside the matrix 8,640 starts, 5,420 work today, 0 differ. `close` 42,336, 30,792, 0. Two at once 2,592, 1,662, 0. `epoll_create1` killed 1,944, 1,108, 0. E1, E25, the end cases and secure-execution mode 5,612, all work today, 0. One fault by count 6,264, 4,192, and the 484 that the record names, in the same groups |
| E67, as root in a user namespace | `build -o` a path that names standard output, 36 starts; the ordinary and the official build, debug and release | today's rows whole, 0 differ |
| E67, with a preloaded library | 80 starts, the same four builds | today's rows whole, 0 differ. The official executable is linked statically and loads no library, so only the ordinary build's rows say anything of one |
| E67's smaller cases | `poll` refused with `EAGAIN`, and the start's end, 14 starts, the same four builds | today's rows whole, 0 differ |
| The reproduction scripts `VTX-026-repro-*.sh` | the nine, on the command before W4 and on the new one; then with the two older designs given too | seven "as expected". F1 and F4 differ from their expected lines in one line each, which is the one that RFC-0006 names: see below |
| `VTX-034-enfile-rowe.sh` | today's and the new command | today's 2, 134, 134, as stored. The new one 2, 2, 2 |
| ADR-0017's starts in secure-execution mode | `VTX-030-secure-end.sh`, 72 starts at limits of 1 to 3, debug and release; VTX-035's 25 faults and none, 11,648 starts, debug and release | the 72: today's rows whole, 0 differ, every end 2. The faults: today's rows whole, and VTX-035's stored rows whole, debug and release, 0 differ. Its checker calls 24 rows a build "not as expected" with both programs, the 24 waits that VTX-035's handoff explains |
| The harness with a planted difference | `VTX-026-streams-negative.py` on the harness that compared these rows | 21 of 21 as expected, a changed byte of each stream among them. In copies of this run's own rows one byte of standard error, one of standard output and one status were changed: the three checkers that compared them reported each, 5 of 5 |
| The second search and the three ways, with `build` | RFC-0006's sets q, r, x, y and z, with `build` as the command line, its output compared. Set y's starts with today's two programs and with the new release one ran in a folder on the disk, all others in a folder in memory (`/tmp`), since `build` syncs its output. 4,000 rows of set y, made both ways with today's release program, were the same | see "The search with `build`", below |
| The first search, and the second with its first command lines | the first whole, 796,176 starts a build, and of the second the 594,000 with `check` and `--help` and with each way in which `fcntl` can answer | the record's figures, debug and release: see "The two searches", below |
| The timing, release | 1,000 starts of each program, interleaved, from fork to the end of `waitpid`, in four rounds; twice | no difference that these runs can show: see "The timing", below |

**The two searches.** vertex-implementor2, a Claude session that wrote no code of this change, made them on 2027-01-01. The new command it built itself, by `orchestration/release-build.sh` at `f7d6484`, and again at `b75c847` with the same two files: release `ec26ce28…` and debug `88111e0a6d8df46cb40151821e1448370a3b5ff6fa5c3edd06de7581a51aaec8`. Today's are the files above, `40118329…` and `1147f41e…`. What a start loads of that debug file is the same as of the `5badfe45…` above and of the record's `93c0a3e9…`, but for the 20 bytes of the build ID. Each start was made with both commands, 5,560,704 in all. Two tracers, compiled again from the record's sources, first passed a control that shows for each fault that it arrives.
- **First search:** 440,259 starts work today in release and 388,222 in debug. 24,616 and 20,640 of them end otherwise. Every one needs two faults or more, or a false answer, and the smallest sets of faults are the record's, line for line.
- **Second search, without `build`:** 214,639 and 209,474 work today. 6,136 and 5,901 end otherwise, all under a false answer. **Of the 40,521 a build without one, none does.**
- **Against the record's stored rows,** status and both streams whole: no difference in 4,032,946 rows, but for 36 that read the process's own memory list, whose addresses change with every start.
- **One case was new:** 7,290 starts a build that go from 134 to a kill. RFC-0006, "What gets worse", 3, has it now, with its rows B7 and E′, and ADR-0012, lines 949 and 1042. None of these starts works today. The author of this file counted them again from that session's rows, with a reader of its own, and found that in 210 of them the kill meets `--help`'s own call and not the start's.
- **Not run:** see "Skipped tests".

**The search with `build`.** The command lines are `build` to a plain path, `build` with `-o` a link to `/proc/self/fd/1`, and `build /dev/stdin`; in a part of x also `-o /dev/fd/1`. Status, both streams and the files left were compared. Every start that works today was run with the new command.

| Set | Starts a build | Work today, release and debug | Without a false answer | Of these, end otherwise |
| --- | --- | --- | --- | --- |
| y, the three ways' set: each call refused for good, alone and with a failed `poll` | 16,038 | 13,296 and 13,296 | all | 0 |
| z, `fcntl` refused for one or two of the three | 21,384 | 14,139 and 14,139 | all | 0 |
| x, `dup` that lies; one answer of `fcntl` | 31,482 | 25,714 and 25,240 | 3,396 and 3,234 | 0 |
| q, `fcntl` for each of the three apart | 445,500 | 164,919 and 163,008 | 31,824 and 31,824 | 0 |
| r, one `close`, `dup` or `epoll_create1` refused or killed, or `poll` reporting a fixed set; release alone, as in RFC-0006 | 392,040 | 266,562 | 181,269 | 0, but for the next paragraph |

In r 41,070 more have a fixed set from `poll` and no other false answer, and none of them ends otherwise. In 4,470 of these the set was the truth, since all eight sets were run in every state. 19,602 have such a set and a false `fcntl` beside it, and none of them ends otherwise either.

*Corrected on 2027-01-01 (C049-13).* This file said 62,376, and 291,138 in the table. In the 114,048 starts of r with a fixed set from `poll`, the false answer had reached the command only in part, the number that `poll` returns and not the flags that say which descriptor is meant: this author had compiled the tracer without `-fno-strict-aliasing`, and GCC dropped the store of the flags. vertex-verification-engineer, a Claude session, found it, and made these 114,048 starts again with today's release command and the new one. Its rows take the place of the old ones. They are release alone, like all of r. Its tracer, the same source compiled with that option, first passes a control which shows for each kind of fault that it arrives. The tracer used here passes the same control in all but the false `poll`, so the other rows stand. All these figures are counts in a grid made for the purpose, and do not say how often anything happens.

76 starts of r gave another text by chance: `build /dev/stdin` read the process's own memory list, with both commands (C049-10). The script first took 19 of these for a difference, since it knew the list by its first address only. Each of the 19 was looked at, and the script corrected.

With a false answer the ends are of the kinds in RFC-0006, "What gets worse", 2 and 8: x 479 and 416, q 4,827 and 4,733, r 7,328. None of the 7,328 has a false `poll`. Each has three faults: `fcntl` falsely giving `EBADF`, `poll` failing, and one `close`, `dup` or `epoll_create1` refused or killed. This author and vertex-review each counted that in the stored rows. Every changed start in x has a failed `poll` as well, by the fault or at a limit below three. **Six of x's are worth a name.** They need no limit on open files: standard input and output closed, `dup` reporting a copy that it did not make, `poll` failing. `build` with `-o` the link gives 0 today and replaces the link. Then it gives 2 and keeps it, as in the new row of "What gets worse", 1.

**The timing.** Medians in microseconds, today's command and the new one. All 16,000 starts end with 0.

| Round | First run, 20:14, not quiet | Second run, 20:43, quiet |
| --- | --- | --- |
| `check ok.vtx` | 613.5 and 614.7 | 584.5 and 582.2 |
| `check ok.vtx` again | 627.9 and 626.1 | 553.7 and 550.3 |
| `--help` | 608.7 and 606.0 | 533.2 and 531.2 |
| `check ok.vtx`, standard input closed | 643.6 and 640.1 | 600.1 and 596.7 |
| `/proc/loadavg` before | 5.45 9.56 11.06 | 8.06 7.88 8.89 |
| `/proc/loadavg` after | 5.57 9.52 11.04 | 7.58 7.78 8.85 |

- The programs differ by at most 0.6 per cent in either run. That is less than the two rounds of `check ok.vtx` differ from each other, so it says nothing of which is faster.
- **The first run was not on a quiet machine, and this file said before that it was.** Another session's `orchestration/checks.sh` ran beside it. Nobody had looked. Both programs were started in turn and had the same neighbours.
- For the second run a script looked. The rule was fixed before it: the first run that is quiet from start to end counts, and any other is thrown away and stays in the log. Quiet means that no other capped command of any session runs for five seconds before it, during it or at its end. **The first try was quiet, and none was thrown away.** No process used more than 10 per cent of a processor just before it, and one used 11 just after. The load averages still hold earlier work.

**Where F1 and F4 differ.** Both are ends that the change is for.

| Script | The start | Expected, the older command's | Now |
| --- | --- | --- | --- |
| F1 | no `/dev/null`, descriptor 0 closed, `fcntl` refused, `check ok.vtx` | 134 | 0 |
| F4 | no `/dev/null`, descriptor 0 closed, `poll` failing with `EINVAL`, `check ok.vtx` | 134 | 0 |

**Also run for the first time:**
- **Row B3′ at a full table of open files.** RFC-0006 has it by reading. `VTX-034-enfile-rowe.sh`'s way, by injection, with `fcntl` refused for descriptor 0 as well: 134 with today's command and with the new one, as the record says.
- **Rows B6 and G where the placeholder lands on another number**, traced in both builds: the start closes that one before it writes its line (C049-7).
- **`fcntl` refused or killed at one call**, with nine command lines, 18,225 starts with each of the four programs. RFC-0006, "What gets worse", 1, has what came out and what the record had wrong. At limits of 0 to 2 it gives the reviewer's figures again: with the first four command lines 628 of 972 starts a build work today, and 220 of them differ.

## The tests

**Who wrote what, and when.**
- The first 25 tests (`start_recovers.rs`, `start_calls.rs`) were written before the code was in the command: the ends in the first file from ADR-0012's W4, the calls in the second from the record's steps and table, as the files and their commits say. They are another author's.
- A second author (VERTEX-IMPLEMENTER-03) wrote `start_one_fault.rs`, 11 tests, before reading the code: from RFC-0006's steps, table, cases, "What gets worse" and "What stays", without "The pinned text" and without the branch of the code. The expected ends were written down before the tests and before any run. None of them was changed when the tests met the code.
- After reading the code the second author added what follows under "Defects" and "C049-1". Those tests are not a second view. Their ends were written from the record before they were run, too.

**Before the code.** On the command as it was, 26 tests failed: 18 of the first 25, 7 of the 11, and one older test that had been rewritten for row B4. The same 26 failed in the debug and release builds and on the statically linked command. The others hold what must not change, and passed. All 26 passed with the code, as they were.

**The older test.** `start_mutation_cases.rs` had a test of W4's row B: after a failed `poll` the start makes no call. RFC-0006's row B4 makes that false. The branch of the code removed it and the branch of the tests rewrote it. The removal stayed. What the rewritten one held is held by `where_poll_fails_and_dev_null_opens_it_is_opened_once_and_nothing_is_closed`, `after_a_failed_poll_the_start_asks_of_all_three_and_then_opens_for_the_closed_ones` and `after_a_failed_poll_with_nothing_closed_the_start_only_asks`. The last one logs every system call.

**Defects.** 119 single defects were planted in the start: each condition, call, order, error number and flag, and the length and number of the writes. 117 ran through `orchestration/mutate.py`. Two make the start ask `poll` for ever and were run by hand, with a limit on the size of the log.
- The first run, at 68823e9 in a debug build: 106 caught, 10 survived, 1 did not compile.
- Six tests or cases were added for eight of the ten:
  - a refused `dup`: another open in its place, the next `dup` made of that one, and nothing closed (two defects);
  - a placeholder that lands on a lower number;
  - the line with the C library's longest error text, 191 bytes, in one `write` (two defects);
  - no `write` where descriptor 2 is closed;
  - `EFAULT` from `poll`;
  - a second reported descriptor beside one that answers with flags without `O_PATH`.
- The second run, at 2dd5585 in a release build, with the one that had not compiled corrected: 115 caught, 2 survived. Both endless ones are caught, in a debug build.
- **The two survivors make no difference that a test could show:**
  - *Without `if count == 0 { return; }`.* `null_opens(0)` makes no call and gives `true`, and the start returns in the next statement. The calls and the end are the same.
  - *Room for 191 bytes in place of 512.* The longest line has 191 bytes, counted over each of the C library's error texts. A longer one cannot be produced here.

**C049-1.** The first review found three cases of the acceptance without a test, and one more was found beside them:

| Case | Test | Before | Now |
| --- | --- | --- | --- |
| a limit of 0, the official command, one or more closed | `at_a_limit_of_no_open_files_the_official_command_ends_with_2_and_is_not_aborted` | 134 | 2, with the line where 2 is open |
| the same, none closed | the same | 2, the source cannot be read | the same |
| row E′ | `where_dev_null_does_not_open_a_filter_that_kills_fcntl_ends_the_command_by_its_signal` | 159 | 159 |
| row G′ out of E1, `close` killed | `where_fcntl_is_refused_a_filter_that_kills_close_ends_the_command_by_its_signal` | 134 | 159 |
| row G′ out of F, the placeholder's call killed (not in the review) | `a_filter_that_kills_the_placeholders_call_ends_the_command_by_its_signal` | 159 | 159 |

The command that `cargo build` links cannot be started at a limit of 0: its loader ends it with 127. So a plain `cargo test` shows only that the limit is there. The ends are tested where `VERTEX_COMMAND` names the official command, as `orchestration/release-build.sh --test` does.

**C049-8 and C049-9.** The second review approved the tests at ee905b3 and found two gaps with defects of its own. Both are closed at 8494bea. Six defects for them were planted: all six passed the start's test files at ee905b3, and the new tests catch all six.
- *C049-8, which descriptor the line names.* With 0 and 1 closed and the placeholder refused, the line names 0, and nothing is tried for 1. Held after a failed `poll`, and also where `fcntl` is refused, which the review did not ask for.
- *C049-9, "as often as it comes".* `poll` is interrupted 1,100 times in a row and asked 1,102 times in all: 1,101 times by the start and once by the runtime. No number shows that there is no bound. This one is past those that somebody would choose, 1,024 among them, and the test takes a quarter of a second.

**What the tests do not hold.**
- A filter is stood in for by `strace`, which delivers the signal when the call returns and not before it. No seccomp filter is installed by a test.
- The false answers of "What gets worse", 2, at low limits, and its items 4 to 9, have no tests of their own.
- The defects were planted in the start, not in the entry point of secure-execution mode, which this task does not change.

## The tests' crashes on GitHub's runner
CI lost its runner twice on this pull request, in the step after the tests. vertex-implementor3 found the cause and made the change, `1713271`, in the tests alone. What follows is its report and the coordinator's, and was not checked by the author of the code.
- **The cause.** On GitHub's runner a crash goes to `systemd-coredump`, which starts `apport`. The start's tests end 81 cases by SIGABRT or SIGSYS with the debug command and 79 with the release one in the tests before that change, by the counts of vertex-review and of vertex-implementor3, and CI runs both. `strace` repeats the signal on itself, so each case under it counted twice. The handlers did not get done in time. In a diagnostic run before the change (pull request #154, run 53236727603), right after the last test, less than a second after its step had ended, there were 373 processes and a load of 220 on four processors, and the handlers' numbers had reached 404. Some handlers had been running for 255 seconds.
- **The change.** These cases run with a core limit of exactly one byte. It is the one value for which the kernel starts no handler behind a pipe (`fs/coredump.c`, since Linux 2.6.35; `core(5)` does not say so). `strace` lowers its own limit to 0 before it repeats the signal. So it runs as process 1 of a PID namespace, where that signal does not end it, and exits with the same status.
- No expected status changed. Two tests hold the change, and both failed before it. A third, in `e7ae03e`, holds that every test file gets its namespace from the helper that sets the limit (C049-15). Its author reports for that commit: the workspace's tests in debug 850 passed and 3 ignored, and the recipe's `--test` 437 passed and 2 ignored, on `ec26ce28…`.
- **On GitHub's runner** CI passed at `1713271`, every job: run 53238072898, merged into `main` at `30ef70c`, with 491 of 491 conformance fixtures and 17 of 17 with two errors, on CI's own executable. The two steps that start the command's tests, "Test" and "Test of the release build", took 40 and 15 seconds, and 115 and 151 in the diagnostic run before the change. Runners differ in speed, so the times are a sign only. It is one run, after two that lost their runner.
- **What it does not cover.** Where the hard limit is already 0 it cannot be raised, and a handler still starts.

## Skipped tests and why
- **Of RFC-0006's two searches**, which "What the implementing step must bring", 3, asks for on this head, these parts were not made again. Of the second, the sets r, x, y and z with `check` and `--help`: for release, the record measured this same file, byte for byte; for debug, x, y and z stand on the record's `93c0a3e9…`, and r was never run there. All four were made with `build`, in debug too but for r. The first search has no `build`, as in the record. Neither was run in secure-execution mode, or under a real seccomp filter: the faults come from a tracer.
- `orchestration/checks.sh` and CI: they belong to the joined head, and were not run by this author. vertex-review reports that `checks.sh` passes in fresh clones of `ee905b3`, `5b029c3` and `2a70364`, with 491 of 491 conformance fixtures. Only the last has `1713271`. CI has passed there: "The tests' crashes on GitHub's runner". The workspace's tests, the format, the lints and the documentation were run by themselves, as said above.
- The start on another machine, kernel or C library: there is none here.
- Secure-execution mode in a real set-user-ID or set-group-ID start, or under a security module: as in ADR-0017, not run. The starts use a file capability in a user namespace.

## Correctness/security review notes
1. **`lib.rs` is the accepted text.** The SHA-256 shows it. What is left to review there is the argument in RFC-0006, not a transcription.
2. **The sentences.** A missing exception is the likeliest fault: row B3′, where the abort stays, and the refused `close` at a limit of 3 or 4. The seven points above are where the text is mine and not the table's.
3. **ADR-0015** has four notes and no other change. `git diff 9e071a0 -- docs/decisions/0015-secure-execution-start.md` shows it.

The author of the text also made these runs. Neither they nor a review by another Claude session is an independent review.

## Known limitations and outstanding questions
- RFC-0006, "What gets worse", "What stays" and "Not established by this record". None of it is settled by this step. Issues #69, #79, #98, #120, #141 and #152 stay open for what is named there.
- `docs/handoffs/VTX-011-conformance.md` describes the older executable, `40118329…`, and its questions to the owner are about that one. RFC-0006 says how each changes. The file is VTX-011's, and is not touched here.
- `docs/handoffs/evidence/VTX-034-enfile-rowe.sh`, `VTX-026-repro-F1.sh` and `VTX-026-repro-F4.sh` expect the older command's ends. They are evidence of that command and stay as they are. What they give on this one is above.

## Review findings and resolution
The findings that the first step left to this one, G6-2, R049-24 and R049-25, are resolved as said under "Implementation and files changed".

vertex-review's first review, of `53b5956`, a same-vendor agent review by reading, without a verdict yet. It found no defect in the code.

| Finding | Resolution |
| --- | --- |
| C049-1: three tests are missing | Written by the tests' second author, with a fourth beside them: "The tests", under "C049-1" |
| C049-2: the correction in RFC-0006's point 9 took more out of the owner's questions than the decision of 2026-12-11 covers | It names the one `close` that the decision is on, and says that the new ones are still asked about. The coordinator decided for the narrow reading. G7-1, below, added its limit |
| C049-3: ADR-0012's list of what remains left out two cases | The one kill of the start's `openat` or `dup` at a limit below three, and the third `poll` refused after an interrupted one, are in it |
| C049-4: the owner's two answers | In RFC-0006, "Owner decision", as the coordinator reports them. VTX-036's dependency on this task is in another pull request |
| C049-5, C049-6: two sentences of ADR-0012 | Row E's exception is in line 302. Line 7 says which parts of W2 are amended |
| C049-7: rows B6 and G lacked a `close` | Traced in both builds, and in both rows |
| Places outside this task's paths: VTX-026's handoff, lines 213, 214 and 216; VTX-034's, line 415; `docs/architecture/targets.md`, S14 and S15 | The coordinator takes them |

vertex-review's second review, of `ee905b3`, the code and the tests joined, again a same-vendor agent review: **approved with nonblocking suggestions**. It found no defect in the start, and holds C049-1 to C049-7 to be closed. It does not cover the results of the measurements or the board's entry.

| Finding | Resolution |
| --- | --- |
| C049-8: no test holds which descriptor the line names where two are closed | A test, in `8494bea`, by the tests' second author: "The tests" |
| C049-9: `EINTR` is tested up to three times, and the record promises no bound | The same |
| C049-10, not new: with `fcntl` and `close` both refused, `check /dev/stdin` can read the list of the process's own memory as its source | RFC-0006, "What stays", the last item, and among the cases owed to VTX-011's list. Measured again here: 18 of 972 starts, the same with all four programs, and not only at a limit of 2 |

**The reviewer's second computation.** It wrote a model of the start and of the runtime from the record's steps, and ran a grid of its own under real seccomp filters, which no test of the project installs: 63 policies and none, six limits, 27 states, five command lines, with `/dev/null` and without, 103,680 cases with each of the four executables. Of the starts that work today, 44,767 in release and 43,690 in debug, none ends otherwise. The model predicts every release case, and all but 196 of the debug ones, where the standard library's own check aborts under a false `EBADF`, today as well. These are the reviewer's figures, and this author has not run its programs. **The reviewer had read the code before it wrote the model.** So it is a second computation, and not one made without knowledge of the first. It is a Claude agent too.

vertex-review's third review, of `5b029c3`, the whole head, a same-vendor agent review too: **approved with nonblocking suggestions**. It counted the stored rows with readers of its own, and every figure that it compared agrees with this file. `orchestration/checks.sh` passed in its fresh clone of that head, all 19 checks.

| Finding | Resolution |
| --- | --- |
| C049-11: C049-10's condition was given too narrowly, and the case had no issue and no line in ADR-0012's list | Made again with the reviewer's filter, and wider than the finding: `close` refused for the one number is enough as well. RFC-0006 has the condition, ADR-0012 a line, 1053, and the issue is #152 |
| C049-12: two of RFC-0006's own searches were not made again, and this file did not say so | "Skipped tests" named them. They have been made again since (G9-1), but for the parts of the second search that it still names |

vertex-review's fourth review, of `2a70364`, the difference since `5b029c3` and the head, a same-vendor agent review too: **changes requested**, for C049-13 alone. It found nothing wrong in the code or in the new tests.

| Finding | Resolution |
| --- | --- |
| C049-13, blocking: no start in which `poll` answers falsely for good had been run, and both records counted such starts. Found by vertex-verification-engineer | The starts are made again, and the figures corrected, in RFC-0006, "The second search", and here, "The search with `build`". None that works today ends otherwise. The review has 75,969 starts of its own under such an answer that work today, by another tracer, with the same result |
| C049-14: "What gets worse", 8, names a limit of three, and it happens at four and five too | In item 8 and in the safety argument. Run again here, `poll` false for the start alone and `fcntl` refused, with `/dev/null` in place: 20,412 starts a build, debug and release, at limits of 3 to 7 and none. Every start that differs has fewer free numbers than `poll` reports descriptors, and none differs at 6, at 7 or without a limit. All of these had nothing open above 2: G9-3 below |
| C049-15: no test holds the core limit in `start_namespace.rs` and `secure_execution.rs` | A test, in `e7ae03e`, by vertex-implementor3: no test file names `unshare` as a program to start, and the helper that sets the limit is called in exactly three files. Its author saw it fail with a plain `unshare` put back in each of the three. It does not see `unshare` inside a line of a shell, neither in a new file nor in one that also calls the helper (C049-17) |
| C049-16: 81 cases end by a signal with the debug command, and 79 with the release one | Corrected in "The tests' crashes on GitHub's runner" |

vertex-review's fifth review, of `f7d6484`, a same-vendor agent review too. Two small findings, as the coordinator passes them on:

| Finding | Resolution |
| --- | --- |
| C049-17: the new test does not notice `unshare` inside a line of a shell in a file that also calls the helper, and this file named that gap for a new file only | The row of C049-15 names both. The test is as it was |
| C049-18: both records said that the false answer "had never reached the command". The false number did reach it, and the flags did not | Corrected in RFC-0006, "The second search", and here, "The search with `build`" |

vertex-review's sixth review, of `3be057b`, which is `d4faaaa` with `main` at `63d4294` and pull request #158's head merged in, a same-vendor agent review too: **approved with nonblocking suggestions.** It ran `orchestration/checks.sh` in full there, 19 of 19, status 0, and made the new figures of items 1, 3, 5, 7, 8 and 9 of "What gets worse" again with its own tracer, 69,768 starts with each command: they agree.

| Finding | Resolution |
| --- | --- |
| C049-19: the planned merge message said that both searches were made again, without the parts of the second that were not | The message and the pull request's text name them, and ChatGPT is asked to approve RFC-0006, line 711, by name |
| C049-20: the pull request's text gave one time for what the owner was told of item 3 | It gives both, as below |
| C049-21: the merge message named a task that is not on the board yet | The name is out |
| C049-22: the guardian's sixth reading was not listed here | It is, below |

ChatGPT's early review of `f7d6484`, made by reading, with a run of the allocation alone. It covers neither the last head nor the last evidence.

| Finding | Resolution |
| --- | --- |
| R150-GPT-1, P3: "From six on" in item 8, and the limits in the safety argument, hold only where the numbers above 2 are free | The same as G9-3 below, and corrected with it |

The specification guardian's reading of `3e7d838`, also a Claude agent. It read the records. Of the code it checked only that `lib.rs` has the accepted SHA-256, and it reviewed neither the code nor the tests. It asks for no new RFC.

| Finding | Resolution |
| --- | --- |
| G7-1, blocking: by its words, RFC-0006's correction on the decision of 2026-12-11 covered the 75 starts of row E too | Both places now have the decision's limit, starts that the command without the fix ran, and say whose reading it is. See "Decisions" |
| G7-2: ADR-0012, line 1054 (1055 now), did not say what row 28 gives, and shut out issue #95 and the refused second `openat` | It has row 28's words |
| G7-3: the 76 starts were not among the cases owed to VTX-011's list | They are, in RFC-0006 in two places and below |
| G7-4: the record did not say that it was corrected after its acceptance | Its header does, and points 6 and 9 say that the owner was not told of the corrections at acceptance. The owner has been told since: "Owner approval if applicable" |
| G7-5: the board's entry still waited for the owner's word | It has both answers |

The guardian's second reading, of `5b029c3`, finds G7-1 to G7-5 closed and nothing that blocks. It ran nothing and did not review the tests.

| Finding | Resolution |
| --- | --- |
| G8-1: this file said that the guardian had found nothing wrong in the code | Corrected above: it checked the checksum of `lib.rs` alone |
| G8-2: the starts that read the process's own memory list (C049-10) have no issue | Issue #152, which the coordinator opened. RFC-0006 names it in "What stays" and at the fourth case owed to VTX-011's list |
| G8-3: the board's entry named two of the four cases owed to VTX-011's list | It names all four |

The guardian's third reading, of `f7d6484`. It asks for no new record: corrections with their day are right. It ran nothing.

| Finding | Resolution |
| --- | --- |
| G9-1: two of RFC-0006's searches were not made again on this head | Made again by another Claude session, debug and release, with the record's figures: "The two searches". "Skipped tests" names the parts that were not. The case they brought up is in RFC-0006, "What gets worse", 3 |
| G9-2: two corrected lines of RFC-0006 lacked the mark that its header promises | They have it |
| G9-3: the limits in item 8 hold only where nothing above descriptor 2 is open at the start | Run, as ChatGPT asked too: with `/dev/null` in place, `fcntl` refused and `poll` false for the start alone, 504 starts for each, release build. With all three called closed, starts differ at limits of 3 to 5 with nothing more open, 3 to 6 with 3 open, and 3 to 7 with 3 and 4 open. The expectation was written down first, and no start is against it. Item 8 and the safety argument name the free numbers below the limit |
| G9-4: four sentences were too narrow after the corrections: RFC-0006, items 2 and 8; ADR-0012, lines 937 and 1052 | Corrected |
| G9-5: item 7 did not say that `build` keeps a link and gives 2 where it gave 0 | It does. vertex-verification-engineer ran items 4 to 9 with five `build` command lines, by a tracer that shares no code with the one used here. Items 5, 7, 8 and 9 each gained something by it. This author counted its rows again |
| G9-6: item 5 and ADR-0012, line 1051, did not name the two ends after an interrupted `poll`, the refused second `openat` and the killed second `dup` | Both do, and say that the owner's answers of 2026-12-21 do not cover them |

The guardian's fourth reading, of `ad7d5a9`. The decision is unchanged, and it asks for no new record. It did not review the tests or check the stored rows.

| Finding | Resolution |
| --- | --- |
| G10-1: what the owner was told in point 2, that the status stays right where nothing is read or printed, does not hold in the starts that the start itself ends with 2 | Marked at point 2. The owner has been told: "Owner approval if applicable" |
| G10-2: the false answer there is that `poll` leaves out a closed descriptor and names a higher one. The records named only an open one called closed | Named in RFC-0006, requirement 1, item 8 and the table of calls, and in ADR-0012, line 1052. vertex-verification-engineer had found item 8's sentence too wide, and made the 1,890 starts again to see where each ends: the start itself ends 420, as the corrected sentence says |
| G10-3: two places in ADR-0012, lines 1029 and 1102, go beyond RFC-0006's list and were not named as such | They are in the list that ChatGPT reads |
| G10-4: the limits in items 5 and 7 hold with nothing open above 2 | Both say so |
| G10-5: RFC-0006 still said that `build` had not been run in the second search and in "The three ways" | It names the runs of this step |

The guardian's fifth reading, of `702e472`. Nothing in it blocks. By reading only, like the others.

| Finding | Resolution |
| --- | --- |
| G11-1: the list for ChatGPT marked one place alone as needing approval by name | It marks RFC-0006, lines 26, 576 to 587, 623, 625, 628, 630, 677, 688, 772 and 774, as numbered at `b75c847` |
| G11-2: item 8 did not say how many of the 420 starts get a worse status; point 2 of what the owner was told said slightly too much; and the last sentence of item 8 seemed to mean the new case | 303 of the 420, and the other 117 give 2 today as well. Both sentences are corrected |

The guardian's sixth reading, of `531b558`. Nothing in it blocks. By reading only, like the others.

| Finding | Resolution |
| --- | --- |
| G12-1: three places here read as if the whole second search had been made again, and RFC-0006, line 711, says that this file names who made the searches | They point to "Skipped tests", and "The two searches" has the name. ChatGPT is asked to approve the parts that were not made again by name |
| G12-2: the owner had been told that item 3's new case is about one of the three channels, and it is one or two | The coordinator reports that it corrected this to the owner before the merge: "Owner approval if applicable" |
| G12-3: ADR-0012's date line did not name the second day of corrections, and RFC-0006 gave item 3 no issue | Both corrected |

## Next ready tasks and blockers
- On the last head: CI, and ChatGPT's review of the exact head. `orchestration/checks.sh` and the review are done on `3be057b`, from which the last head differs in this file alone, if `main` brings nothing else.
- After the merge: a new conformance run (VTX-011) and a new release candidate, since the official executable is another file; and VTX-011's list for the owner written again, with four cases in it that it lacks: the 75 starts of issue #79, the 76 where `poll` fails the first time only and a descriptor is open only as a path, issue #141, and the starts that read the process's own memory list as their source (C049-10, issue #152).

## Owner approval if applicable
The owner has answered both questions of RFC-0006 with "Yes", as the coordinator reports: v0.1 takes this change, and waits for it. Neither answer is on the crashes that stay or on what gets worse. Those are asked separately, by VTX-011's list.

**The corrections after the acceptance.** The coordinator reports that it told the owner of them in its session on 2027-01-01 at 23:12: of what this step's runs and readings found beyond the record, with the correction to point 2 of what the owner was told at acceptance, and the 420 starts that the start itself ends with status 2. The owner has not answered so far. That report approves nothing, and no answer is not an answer. What was found after it is not in it: that is the addition of 2027-01-02 to "What gets worse", 3, by the two searches under G9-1. The coordinator reports that it told the owner of this case in its session as well: at 23:59 on 2027-01-01, as happening where a sandbox kills `fcntl` on one of the three channels, and at 00:03 on 2027-01-02 that it is one or two. Both times it said that none of these starts works today. It asked for no approval.
