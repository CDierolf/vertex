# Engineering handoff

Task ID: VTX-049, its first step: the records. RFC-0006, which amends ADR-0012's W4
Primary: Claude (the session vertex-architecture)
Reviewer: vertex-review (a Claude session that wrote none of this), then ChatGPT. A specification guardian's reports on 4df9d60, 6ca7b71, f3809b0, 7f2ff43, 8ba04a9 and 0e76b26, and the reviewer's on 6ca7b71, f3809b0, 7f2ff43, 8ba04a9 and 0e76b26 (the last four approved with suggestions, each for that head only), are answered here; both are to confirm the next head
Branch: `docs/VTX-049-start-records`
Base SHA: `3daf7f0` (`main`), merged in last; `4362656`, `8f05549` and `e9b0691` before. The branch began at `6e41ce0`, and the record cites lines there. Of the files that it cites, `main` has changed three since: the specification, outside section 6.3; VTX-011's handoff, outside the questions that the record names; and `orchestration/checks.sh`
Head SHA: the branch's head, which the report to the coordinator names
Status: RFC-0006 is marked Accepted in this pull request and is in force when it merges, with both vendors' approval of the exact final head. No code, no test and no specification text changes on this branch. It is pull request #149, which does not merge before the owner has had the report on it.

## Scope and acceptance criteria
The record that has to stand before a line of `tools/cli/xfsz/src/lib.rs` changes, because a test pins that file and W4 says that a byte that differs is an amendment. It answers one question: what the command's start does where a policy refuses `fcntl`, or `poll` fails, and `/dev/null` cannot be put on a closed descriptor. Today the Rust runtime then aborts. Issue #96, the line in eight pieces, goes with it.

The board entry of VTX-049 has the acceptance for both steps.

## Specification and ADR references
- ADR-0012 W4 (the start), W2 (what a compiler may put on such a descriptor, and status 2), W3 (the owner's release decision).
- ADR-0011 X3 and ADR-0017 U1 (the exception for `unsafe`, and the pinned text).
- ADR-0016 V1 (running out of open files).
- `docs/specification/language-v0.1.md`, section 6.3. No text of it changes.
- VTX-011's handoff, questions 1 to 5. Only question 4 falls away; RFC-0006 says what becomes of each.
- ADR-0015, option A and its condition 4.

## Implementation and files changed
- `docs/rfcs/0006-start-without-fcntl-or-poll.md`, new, in the order of `docs/rfcs/TEMPLATE.md`: the decision, the table of the start's paths, the cases that decide the design, what gets worse, what stays, the whole new text of `lib.rs` as a diff, the safety argument where it changes, and each sentence of another record that becomes false.
- One pointer in each of four records. Each says that the command is as before until the implementing step merges:
  - ADR-0011: one new item, line 735, under X3's "Amended since acceptance". Later lines move by one.
  - ADR-0012: the ends of lines 460 and 1027. No line moves.
  - ADR-0016: the end of line 592. No line moves.
  - ADR-0017: the end of line 103. No line moves.
- `orchestration/tasks/board.json` and `orchestration/tasks/README.md`: the entry of VTX-049.
- This handoff.

## Decisions (accepted vs proposed)
All in RFC-0006, in force when this pull request merges:
- **After `poll` has reported a descriptor, a refused `fcntl` no longer stops the start.** It closes the number and fills it. W4 closed one of 0, 1 and 2 only where `fcntl` had shown it open only as a path. That guard is given up where `fcntl` is refused: if `poll` is false there as well, the start closes a file that the caller gave. "The safety argument, where it changes" says what that can do.
- **After `poll` has failed, the start does what the runtime would do next**, by the same calls, and adds only the placeholder where the runtime would abort.
- **After `poll` has failed and `fcntl` is refused too, for all three or for one, it touches nothing.** This is where a start that works today could break.
- **A call refused for good changes no start that works today.** That is so by the design, and RFC-0006 gives the argument ("Rationale"). Under a false answer it gives no promise.
- **`EINTR`: it asks again**, as the runtime does.
- **The line goes out in one `write`**, from a buffer of fixed size.
- **The new pinned text**, whole.

The coordinator decided that the record is an RFC, as `AGENTS.md` asks where a security boundary changes, and that the question on `fcntl` which W4 withdrew is not put again as one that holds the record. The owner is told of it by name.

The coordinator decided the open points of the design after a second Claude session had derived the ends on its own (`VTX-049/second-view.md` in the evidence folder). Not decided here, and the owner's, each asked alone: whether v0.1 takes this change, and whether v0.1 waits for it. The implementing step does not merge before the owner has answered the first. If the owner's answer is that v0.1 does not take this change, the implementing step does not merge before v0.1 is released.

**A reading, not a decision of the owner's:** ADR-0015's condition 4, "W4's start stays as it is", bound VTX-035, which is done, and not a later change. The owner chose the option that has this condition, and is told of the reading.

## Exact test commands and observed results
The programs that were measured are built from the pinned text, `6b203961…`, by the release recipe's flags: release `ec26ce28…`, debug `93c0a3e9…`. A build from an empty target folder, elsewhere, gave the same release file. Its debug file differs by the folder's name that it carries; the sections `.text`, `.rodata`, `.data.rel.ro`, `.eh_frame` and `.init_array` are the same, byte for byte.

The runs were made from 2026-12-31, 22:04, to 2027-01-01, 16:46. **They were cut off twice**, on 2026-12-31 after 23:04 and on 2027-01-01 at 14:49, when all sessions on the machine ended; the cause, as the coordinator found, was a run of another task. What was complete stands. The job `absent` of today's program was also stopped on purpose, at 14:47 on 2027-01-01, because of the load, and was run again whole. Started again on 2027-01-01:
- E66's debug matrix: `dev` with the new program, twice from its beginning, and `absent` with both programs; the other eight environments with the new program, which had not begun;
- what comes after the matrix and had not begun: the sets beside it, `close`, one fault by count, E1, E25, the end cases and secure-execution mode;
- the last set of the second search (`run5.py`) and the build from an empty folder, which had not begun.

**Today's rows in eight of the ten debug environments are from the first run of the same program file**, earlier on 2026-12-31 (`v2/`): `fifo`, `prog`, `regular`, `dir`, `dangling`, `nodevmount`, `mode000` and `ro`, 79,380 rows. Everywhere else today's command was run again with the new one, and each row came out as in the first run. Files that were cut are kept in `v5/cut/` and are in no number.

`v5/check-all.sh` in the evidence folder compares the rows with what had been written down before:

| Script | What it compares | Result |
| --- | --- | --- |
| `expected.py`, four times | E66's matrix, release and debug, and the two sets beside it | exit 0 each time, "points that do not hold: none" |
| `rest.py` | `close`, one fault by count, E1, E25, secure-execution mode | exit 1, as it has to: it names the 484 rows of "What gets worse", 1, and no other |
| `two_check2.py` | two faults at once, `epoll_create1` killed | 52 rows are not as first expected, the same 52 as in the run of the first text: debug, a false `EBADF`, no `/dev/null`. They end with 134 today and stay so |
| `VTX-026-end.py`, debug and release | the end cases | 36 each, none differs |

The numbers are in RFC-0006, "Validation". The same sets had been run on the record's first text (`v2/`). `compare_v2.py` compares each row with the row of that run. Of 381,016 rows, 79,380 of them those taken over, 152 differ. All are the new program's, 76 in each build, and in one kind of start: `poll` fails, `fcntl` is refused at one of its first three calls only, and `/dev/null` is absent. There the first text ended by a status, and this one ends with 134, as today's command does. That was expected before the run (`v5/EXPECTED.md`). What had been expected wrongly is written beside the expectations, in `EXPECTED.txt` and `EXPECTED-text.txt`.

**The second search and the three ways to do step 7** (`v4/one/` in the evidence folder; the expectations in its `EXPECTED.md` were written before each run):

| Script | What it does | Result |
| --- | --- | --- |
| `run4.py`, `third.py`, `item2.py` | every set on the final text, against today's command | under a refusal that lasts, and with no false answer, no start that works today ends otherwise: none of 22,160 a build in set y, none of 285,497 in the release build's sets q, r and x |
| `table_y.py` | the three ways on the same 26,730 starts | 176, 0 and 0 starts that work today end otherwise |
| `scope.py` | what the figures count, from the rows that exist; it starts nothing | 3,645 of the 26,730 and 4,860 of the 35,640 are repeats, at limits of 0 to 2, with the same ends. The command lines are `check` and `--help` only |
| `build_rows.py` (in `v5/`) | the rows of `build` under a filter on `close`; it starts nothing | 6,140 work today, debug and release together, and none differs |
| `hv.py` | the first search's sets again, the first text against the final one | the same ends, but for 7 starts that read their own memory map |
| `run5.py`, `z.py` | `fcntl` refused for one or two of the three, 35,640 starts a build | of 23,565 that work today none ends otherwise; of 12,075 that end with 134, 5,745 then end by a status and 6,330 stay |
| `run4.py`, its last part | each start that differs again, and today's release command on the whole of set r, because `/tmp` had been full during the first run | the same ends, but for the starts that read their own memory map |

**After the guardian's report** (`v4/` in the evidence folder):

| Script | What it does | Result |
| --- | --- | --- |
| `abc/abc.py` | the guardian's three cases, F1 (a) to (c), with `strace` and seccomp filters, 27 states and four command lines | (a) 81 of 81 working starts end with 159, release; (b) 36 of 108 with `close(0)` killed, and 76 of 76 with `close(3)` killed; (c) 9 end with 2 where it was 1. All three are as the guardian said |
| `all/run.sh`, `run-f.sh`, `minimal.py` | the search: faults of six calls, for the start alone, for the runtime alone, always, or at the Nth call; up to three at once | 796,176 starts a build. No single fault changes a working start. Faults that last change one only under a false `EBADF` at a low limit |
| `f2/` | `build` with `-o` a link to the closed descriptor 1, `poll` and `fcntl` failing | both commands put the executable in place of the link, and end with 0 |

- *On the final text.* These were first run on the record's first text, on 2026-12-31. The guardian's cases and the `build` of `f2/` were run again on the final one on 2027-01-01 (`v4/one/again-final/`), with the same counts and the same calls. For the search, `hv.py` above.
- *A first run of the search is not used.* Its tracer followed one thread, and the command works in a second one. It was stopped, and every set was run again with all threads followed.
- *A second correction.* The tracer's false answer of `poll` was lost by the C compiler, because it was written through a pointer of another type. The 69,336 starts a build that use it were run again, and replace the others.
- *Expected first.* `all/EXPECTED.md` was written before the runs. What it lacked is added at its end: the record's items 7 and 9, and the count of `--help`'s own `fcntl` in item 1.

On the text of this branch:

| Command | Result |
| --- | --- |
| The extraction and `git apply` that RFC-0006 gives, then `sha256sum tools/cli/xfsz/src/lib.rs` | `6b203961…`, as the record says; 606 lines, 24,710 bytes |
| The part of `lib.rs` from the entry point's comment to the end, before and after | the same SHA-256 |
| `rustfmt --check --edition 2024` on the new text; in a copy of the workspace with it, `cargo clippy --workspace --all-targets --locked -- -D warnings` and `cargo doc` with `-D warnings` | pass |
| `cargo test --workspace --locked --no-fail-fast` in that copy, with the pinned copy and the counts' lines brought up to date and the tests of `feat/VTX-049-start-recovers` at `e858021` | 812 pass, 3 are ignored, as they are today, and 1 fails: the test of W4's old row B, which the implementing step removes |
| In that copy, debug and release: `cargo test -p vertex-cli --locked --no-fail-fast --test start_calls --test start_recovers --test start_mutation_cases` | 13 of 13, 12 of 12 and 6 of 7 in both builds: the one is the same old test |
| The same in debug on five wrong starts made from the record's first text, not repeated on this one: `fcntl` asked where `poll` reports none, or where `/dev/null` opens; asked before `/dev/null` is opened; `F_GETFL` in place of `F_GETFD` after a failed `poll`, or both | each fails a test of `start_calls.rs`. The second is noticed only by the test that requirement 1 names |
| `quotes.py` (evidence folder, `VTX-049/`): 110 quotations looked for in the lines they cite, at `6e41ce0` | all found |
| `nm -D --undefined-only` on ordinary builds of today's sources and of the new text | the same names, 83 in debug and 82 in release |
| `/usr/bin/python3 -I orchestration/check_board.py`, with `main` merged in | "Validated 46 tasks; dependency graph is acyclic." |
| `/usr/bin/python3 -I orchestration/check_harness.py` | "Validated 5 agents, 9 skills, the settings and the command guard." |

## Skipped tests and why
- `orchestration/checks.sh`: the reviewer reports that it passed whole on f3809b0, and on 0e76b26 with `main` at `3daf7f0` in it. Text alone has changed since. The branch changes no code.
- The timing, E67 (as root, and with a preloaded library), W4's reproduction scripts, ADR-0017's starts on the new executable, and CI: they belong to the implementing step's head, and the board entry asks for them.
- Another machine, kernel or C library: there is none here.

## Correctness/security review notes
Where a reviewer's time is best spent:
1. **Case 1 of the record.** `close` may be called only on a number that `poll` has reported. After a failed `poll` the start must not call it on 0, 1 or 2 at all.
2. **"Why no lasting refusal changes a start that works"**, the argument that requirement 1 rests on, and **"What gets worse"**, the ways in which a start that works today still ends otherwise, with the table of every call after it. Whether that price is right is the question of this record.
   - 4 to 7 and 9: a fault that hits one of two equal calls and spares the other. A start that looks before the runtime does cannot know that the runtime will see something else. A second `poll` was weighed and not taken, for the reasons under 4.
   - 8: false answers. In one case the start closes an open output.
   - 1: a fault by count after a failed `poll`; 484 rows, some with all three descriptors usable. At a limit below three `poll` fails by itself, and the one fault is enough: 220 of 628 starts a build, by the reviewer's count. The author holds the price right, because a seccomp filter cannot count.
   - 2: a false answer that lasts, nearly always under a limit on open files. Nine was the highest limit that was run, and it still happens there: 16,349 starts of the release build, in a grid made for this, which says nothing of how often it happens. Here a success can become a crash. The record gives no promise under it.
   - "What stays" names the price of step 7 as it is: where `fcntl` is refused for one or two of the three, starts that end with 134 today go on doing so. Issue #69 stays open for them.
3. **The safety argument for `close` of a number that may not be open**, and for what is kept by `mem::forget`.
4. **The table "What the records then read"**: whether a sentence is missing, and whether each row has the exception of row B3′ where it needs it.
5. **The specification**: whether section 6.3 needs a word. The record says no. RFC-0005's new sentence in section 6.2, that `check` and `build` write nothing to standard error with status 0, holds for the start: it writes its line only where it ends with status 2.

The author of the text also chose and wrote the runs. The second Claude session's tests are the one check that did not start from the text. Neither is an independent review.

## Known limitations and outstanding questions
- RFC-0006, "What stays" and "Not established by this record".
- A failed `poll` with a refused `fcntl` leaves a closed descriptor closed, today and after. The record reads section 6.3's "still as it was" as allowing it when the source is opened. The guardian found that it does not hold in `build` while the output path is looked at. That is so today as well, and the record names it as a departure. It is issue #141.
- The false `EBADF`: a debug build ends with 134 where the release build gives 2, and where descriptor 2 is open it writes the standard library's line, which is new. Today's row G has the same difference between the builds.

### What became of the starts that end with 134 today
The sets are those of RFC-0006, "Validation". Debug and release are added together.

| Set | 134 today | Then |
| --- | --- | --- |
| E66's matrix, release: `/dev/null` in place and absent | 4,220 | 2,337 end with 2, 357 with 1, 446 with 0; 1,080 stay 134 (issue #95) |
| E66's matrix, debug: all ten environments | 29,080 | 12,676 end with 2, 2,460 with 1, 3,144 with 0; 10,800 stay 134 (issue #95) |
| What the matrix lacks: `poll` failing with `EAGAIN` or `ENOMEM`, limits of 0 and 2 | 3,220 | none stays 134 |
| `close` killed or refused, alone and with `fcntl` refused, `poll` failing or a limit of 2, 3 or 4 | 11,544 | 9,088 end with 0, 1 or 2; 2,000 with 159; 456 stay 134 |
| A call changed by its count, in most rows together with a failing `poll` (`strace`) | 2,072 | 1,172 end with 0 or 2; 324 with 137; 576 stay 134 |
| Two faults at once, and `EINTR` (`strace`) | 930 | 440 end with 0 or 2; 180 with 137; 310 stay 134 |
| `epoll_create1` killed, with `fcntl` refused, `poll` failing or a low limit (seccomp) | 836 | all 159 |

## Review findings and resolution
The specification guardian's report on 4df9d60 (a same-vendor agent report):

| Finding | Resolution |
| --- | --- |
| F1: "What gets worse" lacks three cases | Run, and named as items 4, 5 and 6. The search for more of the kind gave 7 to 9, and a table goes through every call. Requirement 1, row B7 and the owner's list follow |
| F2: section 6.3 is read too widely for `build` | "What stays" names the departure, traced in both commands |
| F3: the authority lines follow the old arrangement | Status, authority and the board entry ask for both vendors' approval of the exact final head |
| F4: the form | The record is an RFC. ADR-0019 is free again |
| F5: sentences missing from "What the records then read" | Rows 1 to 6, 17, 24 to 26, 28 and 30. The report's "row 18" is now 24 to 26 and its "row 21" is 30 |
| F6: the `fcntl` question, and the second pull request | "Owner decision" and "Implementation dependencies" |
| Its advice: rows B6 and G, and the count in `--help` | In the table, and in item 1 |

The second reading, of 6ca7b71, by the specification guardian (G) and by vertex-review (R049), both same-vendor agents:

| Finding | Resolution |
| --- | --- |
| G1 and R049-1, found separately: with `fcntl` refused for one descriptor only, a start that works today ends otherwise, though no answer is false | Confirmed by runs: 176 of 22,160 starts a build. The design of step 7 is changed: where one answer does not tell, the start opens nothing. Then none of them changes. The first design and a third one are under "Alternatives", each with the start that rules it out. Requirement 1 says what it covers, by kind of fault |
| G2: three statements under "Owner decision", and one clause | Corrected; the clause on building v0.1 from an earlier commit is gone |
| G3: sentences that would have stayed false | Rows 34 to 40, and row 27 corrected |
| R049-2: two untrue sentences for the owner | Both rewritten |
| R049-3: ADR-0012, 1090, and ADR-0016, 619 | Rows 41 and 42 |
| R049-4: two faults are enough at a limit of three | In item 8 |
| R049-5: row E1 under a filter that kills `close` | In row G′ |

The third reading, of f3809b0, by the specification guardian, a same-vendor agent. Text only; the pinned text and the runs are as they were:

| Finding | Resolution |
| --- | --- |
| G2-1: the consequences of row B3′ were not carried through | Rows 27, 29, 31, 39 and 42, "What remains" under issue #69, VTX-011's questions, and "The race". The search for more found rows 11, 12, 18, 20, 23, 28 and 36, "Compatibility and migration", and the board entry |
| G2-2: the sentence for a user lacks that `poll` fails as well | Row 26 |
| G2-3: no rule for the case that v0.1 does not take the change, and two questions in one | The rule is in RFC-0006, the board entry and here. The questions stand alone |
| G2-4: ADR-0015's condition 4, and sentences that call the start unchanged | Rows 43 to 50, and the reading under "What the records then read" and in the owner's list |
| G2-5: a guard of W4 is given up, and the safety argument did not say so | "The safety argument, where it changes", and row 17 |
| G2-6: what the figures count | Before the owner's list and in it, and under "Validation", with the repeats taken out and the less favourable set beside them |
| G2-7: `build` was not in the searches | The command lines are named. `build` is under "Not established", and among the implementing step's runs |
| G2-8: "nine open files or fewer" read as a bound | "What gets worse", 2, rows 24 and 30, and the owner's list. Row 30 has all three false answers |
| G2-9: small points | Rows 10, 38 and 51; `tools/cli/src/report.rs` in the board entry; the mutation check; the new conformance run and release candidate |

The reviewer's review of f3809b0 (vertex-review, a same-vendor agent review): approved with suggestions, for that head. All five are taken:

| Finding | Resolution |
| --- | --- |
| R049-6: at a limit below three, one refusal that comes once changes starts that work today | "What gets worse": "One failure that comes once and goes", and item 1 with the four starts and the reviewer's counts; "What the search does not show"; the first start is among the implementing step's tests |
| R049-7: the argument for requirement 1 left out the starts that today's start fills | "Why no lasting refusal changes a start that works" has the three cases |
| R049-8: the owner's sentence on when `fcntl` is called | Written again, with both cases of today and the third one of then, and compared with the code of both starts call by call |
| R049-9: a refused `close` is enough for row E | Row E, case 6, and row 2 of "What the records then read"; "What stays" |
| R049-10: small numbers | `format!`, the lines of the diff, the run of row E1's case, the 108 starts without a fault, `/dev/null` in place at the low limits, and the job that was stopped on purpose |

The readings of 7f2ff43, 8ba04a9 and 0e76b26, by both. Text only, corrected by the coordinator; `main` at `3daf7f0` (#146) is merged in since the second of them:

| Finding | Resolution |
| --- | --- |
| G3-1 to G3-3, on 7f2ff43: requirement 2 without row B3′; "may be released without it"; "nothing is pushed" | Requirement 2 names the row. The two questions say that no answer allows a release with what is left, and that point 7 belongs to the first. The handoff names the pull request |
| R049-11: item 6 at a limit below three changes ends where the call is killed | With the reviewer's runs, as is the sentence in item 1 that was by reading |
| R049-12: the sentence for a user in row 25 lacked the descriptor that stays closed | In row 25 |
| R049-13: row 30 and ADR-0016's pointer lacked `fcntl` refused once by its count | In both |
| R049-14, R049-15: three sentences for the owner | Points 6 and 9. "What stays" names the 60 starts that look like issue #79 and are counted under #98 (corrected on 2027-01-01: this row said that the two points name them, which they have not done since c4bcd6f; R049-25) |
| G4-1 and R049-17, found separately, on 8ba04a9: the owner was told that all crashes that stay would be asked about | Points 6 and 9, "What stays" and VTX-011's list have the two groups: 135 starts that the decision of 2026-12-11 covers, the 60 among them, and 75 that no question names yet |
| R049-16: a false answer that comes once, at a limit below three | "One failure that comes once and goes", and "What the search does not show" |
| R049-18, G5-3 and R049-21: requirement 2 has more exceptions than it named | It refers to "What stays", without a count |
| G5-1, G5-4, R049-20 and R049-22, on 0e76b26: the 75 are issue #79's case, at limits of 3 and 4, and the owner's points did not say so | The reviewer measured both groups on the command before W4. "What stays", rows 18, 30 and 49, "Compatibility and migration" and the owner's points 6 and 9 |
| G5-2: the list of what no answer allows was too short | Beside the two questions and in point 9: everything under "What gets worse" and "What stays" but the 135 |
| R049-19: nobody had the duty to ask about the 75 | "Follow-up", here, and the board entry: the coordinator, with a yes and with a no. Issue #141 with it |
| R049-23: the base and the number of tasks in this file | Above |

ChatGPT's answer on the design, which it gave as conditions and not as an approval of a text:

| Condition | Where |
| --- | --- |
| A `close` only of a number that `poll` has reported, once, and never repeated after `EINTR` | Steps 5 and 7; "The safety argument, where it changes" |
| The placeholder lands on the number it is meant for, or the command ends | Steps 5 and 6, rows B6 and G |
| The assumption about signal handlers and constructors is written down | "What is assumed", and a comment in the text |
| After a failed `poll`, only `EBADF` says closed; any other answer leaves the descriptor alone | Step 7, row B3′ |
| One failure that comes once is run apart from a policy that lasts | "One failure that comes once and goes" under "What gets worse"; the search |
| Tests: mixed states, a refused `close`, a refused or misplaced placeholder, one `write` and a short one | In the 25 tests. What they lack is listed for their author: `fcntl` refused at one question, the start that decided step 7, and `poll` failing once |
| No promise that the line arrives in one piece everywhere | Case 9 |

Corrections made while the record was written:
- The author's page for the owner said that every other error of `poll` makes the runtime crash. After `EINTR` it asks again. The second session found it. The page is corrected, and the start now asks again too.
- The first prototype closed a `/dev/null` that had landed on another number after a failed `poll`, a `close` that today's command does not make. It keeps it now.
- The record did not say that the standard library writes its own line in case 2. The second session's test found it.
- The record, and a comment in the text, said that the start asks `fcntl` "as the runtime" does. The runtime asks of one number and fills it before it asks of the next. vertex-review's notes on the first twelve tests found it (T49-5). Looking at what follows from it led to "What gets worse", 2, which the record had not named.
- From the same notes: that the start asks `fcntl` nothing in an ordinary start stands beside requirement 1 now (T49-1), and the record says that only one old test goes (T49-3).
- The record was ADR-0018, then ADR-0019, before it became an RFC. RFC-0005 leaves 0018 unused; 0019 is free.
- The first prototype put the line together by `format!`, which takes memory from the heap. It takes none now.

## Next ready tasks and blockers
- **This pull request**: the guardian's report, the reviewer agent's approval, ChatGPT's review of the exact head, and the owner's report first.
- **The implementing step**, on `feat/VTX-049-start-recovers`, which merges these records in. In this order:
  1. 25 tests are written, in `start_recovers.rs` and `start_calls.rs`, with the harness that they share with the older file in `start_cases/`. What they lack since step 7 changed is added by their author;
  2. after the acceptance: `lib.rs` by the diff, `pinned.rs`, the counts' lines in `rules_start_tests.rs` and `rules_entry_tests.rs`, and the old test of row B out;
  3. every measurement in RFC-0006's "What the implementing step must bring";
  4. the sentences of RFC-0006's table, and the comment in `tools/cli/src/report.rs`. In ADR-0015 only four dated notes, beside lines 152, 219, 258 and 269: the owner chose from that record, and what records the owner's answers is not touched;
  5. the mutation check, with every survivor argued.
- **If v0.1 takes the change**: the conformance run and the release candidate again, and VTX-011's list for the owner written again. Question 4 falls away, 2 (a), 2 (b), 2 (c) and 2 (e) are narrowed to what row B3′ and the race leave, 2 (d), 1 and 5 gain cases, and 3 stays.
- **If v0.1 does not take it**: the implementing step does not merge before v0.1 is released.
- **In both cases**, before VTX-011's list is put to the owner: the coordinator writes into it the 75 starts with a refused `close` at a limit of 3 or 4, as a letter of question 2, and issue #141 (RFC-0006, "Follow-up").

## Owner approval if applicable
None is claimed. The owner is told of this record and may overrule it. Two questions are the owner's, each alone: whether v0.1 takes the change, and whether v0.1 waits for it.
