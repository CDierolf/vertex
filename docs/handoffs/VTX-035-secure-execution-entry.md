# Engineering handoff

Task ID: VTX-035, its second step: the entry point of the statically linked command, the release recipe and the checks (issue #78)
Primary: Claude (implementer agent)
Reviewer: Claude reviewer agents (same-vendor agent reviews, not independent) and ChatGPT (cross-vendor); the board's `review` field for VTX-035 has the record
Branch: `feat/VTX-035-secure-execution-entry`
Base SHA: `fdd121e` (`main`, with ADR-0017 accepted)
Head SHA: the branch's head, which the report to the coordinator names
Status: merged in pull request #121 as `ab179fa` at head `e57f35f`; issue #78 verified on `main` (its comment 7997157511). The follow-up below came after.

## Scope and acceptance criteria
What the board's acceptance asks after the amendment of X3 (the first step: `docs/handoffs/VTX-035-x3-amendment.md`), and what shows each:

| Asked | Shown by |
| --- | --- |
| The entry, the accepted text byte for byte, W4's start unchanged | `tools/cli/xfsz/src/lib.rs`, SHA-256 `172a5e8f23d06d857c05a922b351d7b14d83f5ac39702c920f1b22ab37025f82`, compared with the pinned copy by the test of the sources |
| Items 1 and 2 of the test of the sources changed only as U1 says, with probes seen to fail | "Exact test commands", 1 and 2 |
| A start in secure-execution mode with `/dev` empty and a descriptor closed: 139 without the entry, W2's status with it | `tools/cli/tests/secure_execution.rs` |
| One documented recipe that `orchestration/checks.sh` and CI invoke, with no Cargo configuration and no build script | `orchestration/release-build.sh` |
| The checks build the command by it, check that it is the fixed one, test it and start it in secure-execution mode | `orchestration/checks.sh`'s last three checks and CI's last three steps |
| V2 to V8 on the recipe's executable, debug and release; `fcntl(F_SETFL)` made to fail | "Exact test commands", 5 and 6 |
| The records ADR-0015 lists | "Implementation and files changed" |

## Specification and ADR references
Specification section 6.3 (W2's two paragraphs, C12, C13, V1); ADR-0015 (option A, conditions 1 to 4, "The answers"); ADR-0017 (U1, the pinned text, "Validation"); ADR-0011 X3 with the amendments of pull requests #61, #66, #75 and #119; ADR-0012 W4; ADR-0016 V1. No specification text changes.

## Implementation and files changed
- **The entry**: `tools/cli/xfsz/src/lib.rs`, ADR-0017's text. An ordinary build leaves it out: the ordinary release executable is byte for byte the same with it in the source as without. The ordinary debug build differs in its build ID and in four line numbers of panic locations, eight higher.
- **The test of the sources**: `tools/cli/tests/source_rules/pinned.rs` (the copy), `rules.rs` (`global_asm` leaves the list of names that occur nowhere, and is counted once in the exception), `rules_entry_tests.rs` (new; ADR-0017's probes), `rules_start_tests.rs`, `rules_tests.rs`, and `tools/cli/tests/unsafe_exception.rs` (the header, and one test renamed to `no_source_holds_a_name_that_item_2_allows_nowhere`; ADR-0017 and VTX-025's handoff cite the old name, `no_source_names_inline_assembly_include_or_an_exported_macro`).
- **Which command the tests start**: `tools/cli/tests/common/mod.rs`. They start Cargo's, or the file `VERTEX_COMMAND` names, and print it. `command_under_test.rs` (new) checks that no other source names Cargo's, that only three ask the helper for it, and that a `VERTEX_COMMAND` that is relative or names no file is refused. `common/` is compiled into the binary of the test of the sources too, so this is a change to that binary, and to none of its rules.
- **The regression test**: `tools/cli/tests/secure_execution.rs`. It makes a user namespace, gives a copy of the command a file capability there and starts it from a nested namespace: no root, and no set-user-ID or set-group-ID file. In every run it starts Cargo's own command, which has no entry, and expects the 139 where ADR-0015 gives it: 55 starts, the control that the mode and the crash are reached. The command `VERTEX_COMMAND` names must have the entry and give a status in every case; without that variable, a plain `cargo test`, only the control runs, and the test says so. With one given, it requires the number of its starts. It also holds the entry's end path (nothing can be put on a closed descriptor: status 2 and the one line, whole, or nothing where the line cannot be written), that a link at `/dev/null` is not followed, and the flags of what the entry puts on 0, 1 and 2, read from `/proc` while the command waits for its source.
- **The recipe**: `orchestration/release-build.sh`. It builds (`release`, or `debug`), checks what it built and prints what identifies it; `--check FILE`, `--test FILE` and `--lint` do one thing each. Exit 0, 1, or 64 for usage. It runs `orchestration/check_before_cargo.sh` before Cargo, takes no flag from the environment, removes the old file and has Cargo forget the command (`cargo clean -p vertex-cli`) before it builds, so that the command is linked with the C library it names, and leaves `CARGO_TARGET_DIR` as it is. The executable is `target/x86_64-unknown-linux-gnu/release/vertex`. `tools/cli/tests/release_check.rs` holds what `--check` takes and refuses, by ELF files made by hand. `tools/cli/tests/release_recipe.rs` holds the rest of the script, by a table of cases in a tree of its own with stand-ins for `check_before_cargo.sh`, `cargo`, `rustc`, `cc`, `git`, `readelf` and `sha256sum`: what it starts, with which arguments and environment, its exit status and every line it prints.
- **`orchestration/checks.sh` and `.github/workflows/ci.yml`**: "static lint", "release build" and "test of the release build" are added after what was there, and CI gains a step that finds or installs `setcap`. `checks.sh` also unsets `VERTEX_COMMAND`, so that its ordinary test run starts Cargo's command. No step that was there is changed, moved or removed.
- **The records**: ADR-0012 (W4's answer and its passages on the loader; "What is not fixed", #78 and #94; "What would change it"; the limitation statement; follow-up 7; a pointer for the five sentences on the exception's text), ADR-0011 (the item on #119), ADR-0015 (status, "What follows"), ADR-0017 (status; point 5 of "What the owner is told", which answers R119-10; the issues of point 6; "Validation"), `README.md` (the build steps, and what the tests need), `.claude/skills/vertex-task/SKILL.md` (two sentences), and the task's board object (branch and base). `.claude/agents/vertex-implementer.md`, `.claude/skills/vertex-review/SKILL.md` and the root `Cargo.toml` read right since #119 and are not changed.

**For VTX-011.** Take the path from the recipe's `executable:` line, and call `orchestration/release-build.sh --check FILE` on whatever file is under test: exit 0 says that it is linked statically and entered at `vertex_entry`. It does not say that the file came from this revision; the `sha-256:` and `revision:` lines of the build do.

## Decisions (accepted vs proposed)
Accepted, and followed as written: ADR-0015's option A and conditions, ADR-0017's U1. This step's own choices, for the reviewer to question:
- **`--check` reads the file and starts nothing**, so an entry that has the right name and does nothing passes it. The start in secure-execution mode, in `--test`, is what catches that; it was tried with a dead entry.
- **A stripped file is refused**, since its symbol table is what names the entry. If v0.1's executable is to be stripped, the check goes before the stripping (VTX-036).
- **`--test` fails unless 23 of the command's 25 test files say that they started FILE.** The two named exceptions: `internal` starts itself, and `release_recipe` starts the script with stand-ins. That test file holds that there is no third.
- **A missing `setcap`, `unshare` or user namespace fails the test**, by name, and does not skip it.
- **The recipe builds with `+crt-static` on the host's own C library**, and prints that library's `libc.a` with its SHA-256. CI's is another (Ubuntu 24.04's), so CI's executable is not this machine's.

## Exact test commands and observed results
Host: rustc and Cargo 1.100.1, glibc 2.43-2ubuntu2.8 (`/usr/lib/x86_64-linux-gnu/libc.a`, SHA-256 `bd001ad97ed0c0794e360a40bc080e261ae04ba8a2ffcbce7af30481e56476ea`; the linker's own trace names this file, `logs/link-trace.txt`), GCC 15.2.0, binutils 2.46, Linux 7.0.0-48, 22 processors. Everything built was started through `orchestration/capped`. Logs and rows are in this step's folder, `imp035/` below, which the report names and the coordinator stores.

**Written before the code.** The regression test, the probes, the files of `release_check.rs` and the expected rows of 5 and 6 (`imp035/EXPECTED.txt`, `EXPECTED-filters.txt`) were each written before what they test existed or ran. Three things were corrected afterwards, in the tests and not in what they test: two expected messages of `release_check.rs` ("readelf cannot read its tables"), and two fields of its hand-made ELF files that `readelf` warned about.

1. **Red, then green.** `secure_execution.rs` with today's command given, and with a static one without the entry: both tests fail, with 139 (`logs/red-secure-*.txt`). The probes under today's rules: 9 fail. The accepted source under today's rules: items 1 and 2 find it, 11 fail; with the new pin and today's list, 46 fail, by one finding, `lib.rs:363 global_asm`. With the change: 166 passed.
2. **Each rule taken out** (`logs/rules-taken-out.txt`): item 1's comparison, 6 tests fail, the probe of another template among them; `asm` out of the list, 3; `naked_asm`, 2; `global_asm`'s count, 6; a count of 2, 1. **ADR-0011's probes, built again and run against the changed test** (`gate/gate-1.md`): 84, of which 77 must fail and 7 must pass, and all 84 did as they must. VTX-025's driver for them was lost, so this one is new. rustdoc's second count of doctests was not repeated on each probe.
3. **The recipe refuses what it must** (`logs/recipe-negatives.txt`): 45 cases, all as expected; among them a build without `-e`, without `crt-static` or from a source without the entry, a stripped file, a Cargo configuration or toolchain file in the tree, flags in the environment, a missing `libc.a` or `readelf`, a failing build with an older file in place, a dead entry, and a file changed while it is tested. `checks.sh` with a recipe that leaves out `-e` prints FAIL for "release build" and "test of the release build" and exits 1 (`logs/checks-negative.txt`).
4. **`orchestration/checks.sh`**: on the tree of round 2's last commit, before it was made (`round2/logs/checks-tree.txt`): exit 0, 12 of 12 pass. The `test` check: 787 passed, 0 failed, and the same 3 ignored as before this task; 13 of them are round 2's. Test of the sources: 166 passed, none ignored or filtered out. Doctests: 0 in each of 3 crates. Test of the release build: 23 of 25 test files started the recipe's executable. The report gives the run on the commit itself.
5. **ADR-0015's measurements on the recipe's executables**, release `4011832975287717d0622b8466565e200a72170069cce1f1c83e897e6490c622` and debug `0b8a9ca3b960caffeea3a4cc4f55301951b9b50f8b8bf6230742d98021346831`:
   - V1: 92 instructions, 9 of them `syscall`, 311 bytes, the same in both builds, read against the text (`logs/dis.txt`, `logs/dis-release.txt`).
   - V2 and V2a: 1,512 starts in secure-execution mode a build, in seven arrangements of `/dev`: 0 differ from ADR-0015's rows for the same entry, no end by a signal, and 18 waits, all `check l2` with descriptor 2 closed and a FIFO at `/dev/null`, where the command reads the FIFO as its source. V3: 72 starts a build at low limits, all status 2, 0 differ. The control, the ordinary command: 1,080 rows as ADR-0015's, 496 of them SIGSEGV (`logs/secure-compared.txt`).
   - V4, the matrix, static against the ordinary command of the same source: 104,760 debug rows and 18,360 release rows a command. Nothing in class `other`. What differs between the two is what ADR-0015 records, count for count: 8,130 and 1,608 rows that act by `LD_PRELOAD`, and 1,520 and 1,040 where the loader gave 127, now 2 in 960 and 640 and 134 in 560 and 400 (`logs/classify-*.txt`). Each of the 246,240 rows, both commands, equals ADR-0015's stored row (`logs/mx-*-compared.txt`).
   - V4, the rest: E67, the ending cases, the count probe, E1 and E25: 0 rows differ but for the digest of the file the command built (`logs/rest-compared.txt`). The nine reproduction scripts give ADR-0015's results; three of them act by `LD_PRELOAD`, which no static command loads.
   - V5: outside secure-execution mode the entry makes no system call; inside, the entry's calls are those of ADR-0015's list, with no `poll` and no wait (`logs/trace-secure.txt`). V5b's 26 cases as recorded (`logs/absent-emfile.txt`).
   - V6: release, 1,893,816 bytes as built and 1,612,624 stripped, against the ordinary command's 774,880 and 592,616; medians of 1,000 starts, 613 to 645 microseconds against 884 to 936, so again about 30 per cent sooner (`logs/timing.txt`). **The recipe's debug build is 10,453,096 bytes, where ADR-0015's was 2,757,784**: that record built it with `CARGO_PROFILE_DEV_DEBUG=0`, and the recipe leaves the profile's debug information in. Built with that setting, the recipe's has the record's size to the byte.
   - V7: the test of the sources finds nothing. V8: a plain build, and static flags without `-e`, are each told apart by `--check`.
   - R119-10's 120 rows a build, and 160 with an odd file at `/dev/null`: as the reviewer agent's (`logs/odd-modes2.txt`).
6. **`fcntl(F_SETFL)` made to fail, and the entry's other failing steps, in secure-execution mode** (`filters/`): a system-call filter without `no_new_privs`, installed after the nested namespace is made, so that it reaches the start; 25 faults and none, seven arrangements of `/dev`, eight states and eight command lines, 11,648 starts a build, debug and release the same in every row.
   - **`F_SETFL` refused with `EPERM`, `EINVAL` or `ENOSYS`: every row, 448 for each, equals the row where it succeeds**, status, streams, links and files.
   - The other steps were each made to fail: a refused `close`, open or `epoll_create1`, both of these with `ENFILE`, `F_GETFD` with an error other than `EBADF`, a file that lands on another number, a refused `rt_sigprocmask`, a `write` that fails or is cut short (by a limit on the file's size, and by a pipe nobody reads), a refused `exit_group`. The entry ends as ADR-0017's step table says: status 2 and its line, or as much of it as could be written; with the mask refused, 153 or 141, the signal of the write; with `exit_group` refused, 139, its `hlt`.
   - A filter that kills `F_SETFL`, an open with `O_NONBLOCK` or `epoll_create1` ends the command by SIGSYS in the 264, 392 and 176 rows where the entry makes that call, and in no other. It is recorded on issue #98.
   - **24 rows a build were not as I had written them**, and the expectation was wrong, not the command (`filters/waits/`). All 24 wait. In 14, descriptor 2 is the pipe the driver put there, nothing is closed, and `check l2` reads it as its source. In 10, the filter calls the closed descriptor 0 open, a FIFO is at `/dev/null` and ends up on 0, and `check /dev/stdin` opens or reads it. Each process was looked at while it waited: its start is over, and it is blocked on its source in every one. The ordinary command, given the same descriptors with no filter, waits in the same call. The check's first output is kept as it was, with the 24 in it (`logs/filters-check-*-first.txt`).
7. **Lints of the static build**: `orchestration/release-build.sh --lint`, clippy with `-D warnings` and `+crt-static`: no finding.

**Rows that differ from ADR-0015's: none**, once two things are set aside that are not the start's: the SHA-256 of the two programs the runs build, which pull request #115's code generation changed (`2acfb50a…` to `cde57d52…`, and `6d6615df…` to `b656fa4c…`; the ordinary command before and since gives the same pairs), and the directory a run was made in. The debug build's size, above, differs too. `base`, the command before W4, was not run again: it is the same file.

## Skipped tests and why
- **A second computation from the specification**: none. This step changes nothing in what a program means, and how a start ends is seen by running it. What stands in: rows that other agents measured before this step, ADR-0015's and those of R119-10, compared with the recipe's executables (5, above), and expectations written before each run.
- **Starts by a set-user-ID or set-group-ID file, as real root, or under a security module**: not run. ADR-0015's question 8 allows no privileged set-group-ID file on this machine. The mode is untested there; the entry reads only `AT_SECURE`, which the kernel sets for all of them.
- **CI**: not run by the implementer agent. Its first run, on `42cae13` (run 51148048175, glibc 2.39), failed in its last step: the starts all passed, 94 of the recipe's executable among them, and `--test` then missed one test file's line "command under test", which `common/mod.rs` wrote in more than one write and another test's line had cut in two. It is one write since. Measured on this machine by the coordinator, two test threads or more and a pipe: 25 lines cut in 4,000 runs before, 0 in 4,000 after.
- **Another machine, kernel or C library**: not run.
- **Starts under a limit on address space**: `imp035/EXPECTED.txt` (E7) names such rows of ADR-0015's V6, by mistake. That record has none, and none were run.

## Correctness/security review notes
- No check reads what the assembly does. The pin compares it with the accepted text, and the runs of 5 and 6 are what shows its behaviour.
- `orchestration/check_before_cargo.sh`, `check_sources_test.sh` and `check_doctests.sh` are unchanged, and so are the steps that run them. The recipe calls the first one before its own Cargo.
- The recipe and the static command link the host's C library. Its fixes reach the command only by a new build.

## Known limitations and outstanding questions
- **A plain `cargo build` still gives a command that crashes** in issue #78's case, and nothing in that file says so.
- The end by SIGSYS where a sandbox kills a call the entry adds is on issue #98, and what the compiler may do where the system answers falsely is issue #120. Neither is waived.
- At open-file limits 1 and 2 the static command can end with 134 where the loader gave 127, as question 1 of ADR-0015 listed.
- **`docs/architecture/targets.md`**: its lines 38 (S14) and 100 (K2) described the start without the entry, and S14 cited a line of ADR-0011 that had moved. The follow-up after the merge corrects both. Line 39 (S15) still describes the start of W4 only, and is left for that file's next task.
- **Two more texts**, found by the guardian agent of `f54ad5a`. ADR-0016, line 590, which VTX-011 carries, said the abort at a limit on open files comes "with two or three standard descriptors closed", and the official command also gives it with one closed (ADR-0015, line 152): the follow-up corrects it, with the date. `.claude/skills/vertex-checks/SKILL.md`, lines 10 to 22, lists nine checks where there are twelve: VTX-011, which adds more, brings that list up to date.

## Review findings and resolution
R119-10 (comment 7961056916) is answered in ADR-0017, point 5 of "What the owner is told", with the wording the guardian agent suggested for `/dev/full` (comment 7961005511). The specification guardian agent's report on `f54ad5a` (pull request #121): routine, no decision needed, four corrections of text (B1 to B4) and two suggestions, all taken in the commit after it. ADR-0017's sentences that still say "Proposed", and ADR-0012's that say the owner decided none of those cases or that VTX-030 is measuring, are left as dated records; their status lines and the notes beside them say what came after.

The reviewer agent's report on `e6a6512` (comment 7967851662): changes requested.
- **R121-1 (P2): accepted, fixed.** Cargo does not see that `libc.a` has changed. In a checkout that had built before, the recipe put back the executable linked with the old library and named the new one. Reproduced by the coordinator with a copy of the host's `libc.a` that has one message and its version altered, mounted over it: the same digest, the old message in the file, the new version printed. With `cargo clean -p vertex-cli` before the build, the file holds the new message and another digest, and with the host's library again the digest is the earlier one, `40118329…` in release and `0b8a9ca3…` in debug. The cases of `release_recipe.rs` were changed first and seen to fail; a clean that fails is one of them.
- **R121-2 (P4): accepted**: the line says what is read of the given command alone.

The same agent's report on `b98df01` (comment 7968013155): approved, with one suggestion.
- **R121-3 (P3): accepted, fixed here** and not later, since the head changed anyway: the stand-in keeps the environment of each of Cargo's commands, and the test holds the clean's as it holds the build's.

ChatGPT's review of `b98df01` (review 6468865750): changes requested.
- **R121-GPT-1 (P2): accepted, fixed.** `sha256sum | cut` gives the status of `cut`, so a digest that could not be computed was a blank: printed as the file's in a build, and equal to another blank in `--test`, which then passed. Reproduced by the coordinator with the stand-ins: exit 0 and `sha-256 ,` in the line that says the file was tested. Now a `sha256sum` that fails, or gives anything but 64 hexadecimal digits, ends the run with status 1 before anything is printed of the build.
- The `linker:` line had the same fault, found by reading the script's other pipelines: a `readelf` that failed left it blank. It is refused too.
- Ten cases were added first, and each was seen to differ on the old script.

The reviewer agent's report on `e57f35f` (comment 7968844671): approved, with one suggestion.
- **R121-4 (P3): accepted, fixed after the merge.** In `--check`, a `grep` that failed read as "no program interpreter", and a `sed` that failed as "no shared library", so a wrong file could be taken when exactly that call failed. The shell looks now. `release_check.rs` holds it: three files, each one property away from the command, with each call of `grep`, `sed`, `awk` and `readelf` made to fail in turn, before and after its work. It was seen to fail on the old script (the fourth `grep`). Seven defects planted in the new lines are each caught. The count of changed files needs no tool any more.

**Two races in a test, after CI's failure on the follow-up** (pull request #124 at `14a3b4c`, run 51371549423): `the_placeholder_is_close_on_exec` of `start_mutation_cases.rs`, of VTX-026, hung for its 300 seconds. Either race hangs it so, CI's log cannot say which it was, and the test now prints what its script said when its time runs out.

The first: the test closed the writer of a FIFO once the command's start had made the placeholder; the command opens that FIFO again after it, as `/dev/stdin`, and an open for reading waits for a writer. With the command starved of the processor, the old script hung in 5 of 84 runs. The writer now stays until the command has the FIFO open twice. The second (R124-4, found by the reviewer agent on `76115f0`): the shell opens `/dev/null` for its background job, and nothing waited for that before `/dev` was replaced; if the mount came first the job died, and the script waited for a reader of `go`. With that open delayed it hung in every run. The job now says that it is ready first. The command was right in both: nothing in it changed.

The reviewer agent's report on `14a3b4c` (pull request #124): approved, with three suggestions, all three taken.
- **R124-1 (P3): fixed.** The race above, which it found and reproduced by delaying the command's open of its source.
- **R124-2 (P3): fixed.** At a limit of 0 open files the official command is ended by SIGABRT with any one of the three standard descriptors closed. ADR-0016's corrected statement says so now. Measured again: 134 in all seven such starts, and 2 with nothing closed; the ordinary command gives 127 in all eight.
- **R124-3 (P3): fixed.** In a shell that keeps a here-document in a file, where no file could be made, `--check` took a file that needs a shared library, and `revision` counted 0 changed files. The recipe has no here-document any more. On a read-only file system, with `dash`, `bash --posix`, `busybox sh` and `bash --posix` in its 5.0 mode: every wrong file refused and the official one taken; the old script took both files that need a library, in the last of the four.

**The mutation check of `42cae13`** (`mutator-VTX-035-42cae13.md`, in the coordinator's evidence): 124 mutants, 53 caught, 71 not. Every point was right. The tests above were added for it, with the expected results written by hand first (`imp035/round2/EXPECTED.txt`). One of those was wrong, in a control: in secure-execution mode the ordinary command ends by SIGSEGV at a low limit too, since the loader looks at 0 to 2 before it opens a library. The loader's 127, and its SIGPIPE and SIGXFSZ, are what the same file gives outside the mode, and both are controls now. The same mutants were run again, all 116 of the recipe, the entry and the tests (`round2/recipe-run.txt`, `entry-run.txt`, `tests-run.txt`; those of `rules.rs` were caught before, and its tests are unchanged): 103 caught, 13 argued below, none open. Of the 71 that had survived, 58 are caught now: 34 of the recipe's 35, 19 of the entry's 31, and all 5 of the tests'. With `rules.rs`'s, 111 of 124.

| Survivor (line of `xfsz/src/lib.rs`, or of the recipe) | Why it stays |
| --- | --- |
| 382, the end of the auxiliary vector not looked for | No difference: Linux always gives `AT_SECURE`, so the walk ends there |
| 398, any error of `F_GETFD` read as closed | Needs a refused `fcntl`: a system-call filter, which a test here cannot install without `unsafe`. 307 rows differ (†) |
| 427 and 437, a file on another number kept, or not closed | Cannot happen while the system answers truly: every lower number is open, so the file lands on its own. 32 and 27 rows differ where the filter makes it happen (†) |
| 445 and 449, the same for a placeholder | The same. 172 rows differ for the first (†); none for the second, which only leaves the exit to close it |
| 452, going on after a placeholder on another number | The same. 184 rows differ (†) |
| 473, the line written also where 2 was closed | No difference: the write to a closed descriptor fails, and its result is not read. 64 rows differ where the filter calls an open 2 closed (†) |
| 482, `exit` for `exit_group` | No difference: the process has one thread there, and `exit` ends it with the same status |
| 485, no `hlt` after it | Needs a refused `exit_group`: a filter again. Even then no row differs: the process runs on into what follows, and SIGSEGV ends it there too (†) |
| 458, the stack pointer not restored | No difference: nothing moved it on the way there |
| 459, `rdx` set to 0 and not to what the kernel gave | No difference: the kernel gives 0 |
| Recipe, 248: `--check` alone not named in the usage arm | No difference: it falls to the last arm, which is the usage too |

(†) The filter driver of 6, above, run on each survivor's executable beside the recipe's: eight modes, two arrangements of `/dev`, 1,024 starts each (`round2/argued/summary.txt`). With `exit_group` refused, 482's differs too, in 112 rows, which I had not expected. No row differs for 382, 449, 458, 459 and 485, nor between two runs of the recipe's own. This is evidence from one machine, and no check of the repository repeats it.

**The added tests' time, and their steadiness**: ten runs in a row of the changed files, on Cargo's command and again on the recipe's executable, with 40 busy shells beside them on 22 processors (load 43): 20 runs, none failed (`round2/steady.txt`). `orchestration/checks.sh` takes 29.0 seconds where it took 27.5 at `ebbafc6`, both with everything built.

## Next ready tasks and blockers
VTX-011, on the official executable; VTX-036, the release. No blocker known to this agent.

## Owner approval if applicable
None is asked by this step. ADR-0015's answers to question 2, and to the rest of questions 5 and 6, stay the owner's to adopt with the release.
