# Engineering handoff

Task ID: VTX-011
Primary: Claude (a Claude agent, for the coordinator)
Reviewer: none yet
Branch: feat/VTX-011-conformance
Base SHA: b1644a4, with `origin/main` merged in at fdd121e and at ab179fa
Head SHA: the branch's head, which the report to the coordinator names
Status: ready for review. This agent pushed nothing.

## Scope and acceptance criteria
| The board asks | Shown by |
| --- | --- |
| Factorial exits 120 | "Evidence for the owner's release gate", and the fixture `5.1-evaluation/factorial` |
| All required valid and invalid tests | the 440 conformance fixtures; `tests/conformance/FIXTURES.md` maps the README's list to them |
| ELF inspection | of every program the fixtures build, by the runner; of factorial's and of the command, by `readelf` |
| Deterministic rebuild | of every program, by the runner; of the command, by two clean checkouts |
| The official executable and no other, a wrong linkage or entry rejected | `runner/official.py`, by the recipe's own check |
| Evidence for the owner's release gate, with the limitations and their records | the next section |

## Evidence for the owner's release gate
**In one sentence:** the official `vertex` command, built by the one recipe from this branch, did what the specification says in all 440 conformance fixtures, and v0.1 would ship with the limitations listed below, of which some still need the owner's word.

This is the work of Claude agents and same-vendor agent reviews. No independent party has reviewed it.

### Which executable
| | |
| --- | --- |
| SHA-256 | `4011832975287717d0622b8466565e200a72170069cce1f1c83e897e6490c622`, 1,893,816 bytes |
| Built by | `orchestration/release-build.sh`, in a clean clone of `be069ab` |
| Toolchain | rustc and Cargo 1.100.1; GCC 15.2.0; LLD 23.1.5 |
| C library, linked into it | glibc 2.43 (Ubuntu 2.43-2ubuntu2.8), `libc.a` SHA-256 `bd001ad97ed0c0794e360a40bc080e261ae04ba8a2ffcbce7af30481e56476ea` |
| Where it was built and run | one machine, Linux 7.0.0-48, x86-64, as an ordinary user |

It is byte for byte the file on which VTX-035 made its measurements, and on which issue #78's fix was verified. The commits after `be069ab` change documents and checks, not the command. CI builds its own with another C library (Ubuntu 24.04's), so its file is another one, with another SHA-256.

**This is not yet the file a user would download.** VTX-036 makes the release. If that file has another SHA-256, the run below has to be made on it.

### What ran on it, and what passed
| What | Result |
| --- | --- |
| Conformance fixtures, all of them | 440 ran, 440 passed, 0 failed, 0 skipped. No difference from the specification was found |
| The 19 programs that trap, run again with standard error closed, and with a pipe nobody reads | 19 and 19, all with status 70 |
| Fixtures with two errors, a set of its own that is never counted as conformance | 16 ran, 16 passed |
| `examples/factorial.vtx` | builds, and the program exits with 120 |
| The command's own tests, `orchestration/release-build.sh --test` | 374 passed, 0 failed, 2 ignored; the two need much memory and passed when run by name: a build of the densest source at the size limit, in 7 seconds, and the most errors a source can have |
| ELF form of factorial's program | a 64-bit x86-64 executable, linked statically: no interpreter, no dynamic section, one segment that is readable and executable and not writable, a stack that is not executable, entered inside that segment. `objdump` decodes all of its code. The runner checks the same for every program it builds |
| ELF form of the command | static, position-independent, no interpreter, no shared library, no segment that is both writable and executable, entered at `vertex_entry` |

**Deterministic rebuild, and what is not claimed:**
- **Programs.** The specification does not ask for it; the board does. All 134 accepted programs of the fixtures were built twice by the official executable, from different directories and with other names for the source and the output, and once by an ordinary debug build of the same sources: 134 of 134 the same bytes each time.
- **The command.** Two clean clones of `be069ab`, in directories of different depth and length, and a second build in the first of them: the same bytes all three times.
- **Not claimed:** that another machine, user, toolchain, linker or C library gives the same file. The project promises nobody a reproducible build of the command, and none of these was tried but CI's C library, which gives another file.

### What was not run
- Any other machine, kernel or processor.
- A start by a set-user-ID or set-group-ID file, by the real root, or under a security module. The secure-execution tests use a file capability in a user namespace.
- An operating system whose table of open files is really full. What is said of it rests on errors that were injected.
- Status 3, an internal error of the compiler: no source may cause it.
- What a program does when it exhausts its stack: the specification says that no conformance test depends on it (section 5.4).
- The fixtures against planted defects of the compiler were run before the merge of ab179fa, on ordinary builds ("Exact test commands"). They test the fixtures and not the executable.

### What the owner is asked before v0.1 is released
None of this is decided or waived here.
1. **Issue #98's whole list**, in the table below: the owner's own answer of 2026-12-21 was "At the release gate". The decision of 2026-12-11 covers its first case only.
2. **What is left of issues #69 and #79**, below, and with it ADR-0016's two points: whether these ends still count under the owner's decision not to release with issue #69's defect (ADR-0012, W3): (a) the abort at a limit of 1 or 2 open files where `/dev/null` cannot be opened; (b) the abort where the system's table of open files is full.
3. **Issue #120** and the end by SIGSYS, both open.

### Every limitation v0.1 would ship with
"134", "137", "139" and "159" are what a shell reports when SIGABRT, SIGKILL, SIGSEGV or SIGSYS ends the command. "Unusable" is a standard descriptor that is closed, or open only as a path. The table is the short form. The statements themselves, as the records word them for this command, are under "The limitation for a user of v0.1": in ADR-0011 "If X3 and X4 are accepted and X4 is implemented", in ADR-0012 "The command once W4 is implemented and verified" with "What remains", in ADR-0014 "If Y1 is accepted and implemented", and in ADR-0016 the one for V1 accepted. ADR-0012 says of its own that it "is not complete" until each of its open cases is fixed or decided by the owner.

**Issue #69, which the owner does not release with.** Its case is fixed: where `/dev/null` cannot be opened and a standard descriptor is closed, the command gives a status and does not abort. The fix is ADR-0012's W4, merged as `b828fbe` in pull request #105 and verified on `main` (issue #69, comment 7920584141, CI job 156922314048). On the official executable above, the tests that hold it pass: both of `start_namespace.rs`, both of `start_limit.rs`, and all of `start_mutation_cases.rs`. The issue is open for what the fix does not reach, the second line of this table.

| Limitation, for a user of the official command | Record | State |
| --- | --- | --- |
| Under a limit on file size (`ulimit -f`), the command ignores SIGXFSZ: a write past the limit is reported as a failed write, status 2, and the old output stays. A temporary file `.vertex-….tmp` can remain if its removal fails or a signal ends `build` | ADR-0011, X3 and X4, "The limitation for a user of v0.1" | decided; its tests pass on the official executable |
| Where `/dev/null` cannot be opened and a standard descriptor is unusable, the command still ends with 134 under a system-call policy that refuses `fcntl` or makes `poll` fail with `EINVAL` or `ENOMEM`, and at a limit of 1 or 2 open files; and with 159 under a policy that kills `epoll_create1`, `fcntl` or an `open` with `O_CLOEXEC` | ADR-0012, "What remains"; issues #69, #79 | **open**, for the owner (2, above) |
| A path such as `/dev/stdin` that names a descriptor closed at the start reads as an empty source, or as whatever file `/dev/null` is there | ADR-0012, W2 | decided: section 6.3 allows it |
| A policy that refuses `poll` with an error such as `EPERM` ends every start with 134 | ADR-0012, "What remains"; issue #95 | **open** |
| Where the start can put nothing on a descriptor, its one line on standard error is written in eight pieces, which another writer can come between | ADR-0012, "What remains"; issue #96 | **open**, not run |
| A program that traps exits with 70 and writes its message as far as it can: under a limit on file size, only the part before the limit. It waits as long as its write waits. A signal it does not block, or a policy on its system calls, can still end it another way | ADR-0014, Y1, "The limitation for a user of v0.1" | decided: section 5.2 |
| Where the command runs out of open files, its status can depend on whether standard error was usable, and is never 0 or 1 for work not finished. It gives 2 with a message where it can write one, and ends with 134 where the limit leaves its runtime no descriptor | ADR-0016, V1 | decided, row by row below |
| **Issue #78**: in secure-execution mode, without `/dev/null` and with a standard descriptor closed, the command ended with 139 | ADR-0015, option A; ADR-0017 | **fixed in the official command and verified** (issue #78, comment 7997157511; closed). A plain `cargo build` still has the defect, and nothing in that file says so |
| In that mode, where `/dev/null` is an ordinary file, the command can read it as its source, or `build` can replace a link that leads to the descriptor | ADR-0017, "What the owner is told", point 5 | recorded; ADR-0017 lists it among what the owner was told |
| In that mode, a policy that kills a call the entry adds (`fcntl(F_SETFL)`, an open with `O_NONBLOCK`, `epoll_create1`) ends the command with 159 | ADR-0017, point 6; issue #98 | **open** |
| What the compiler may do where the operating system answers falsely about a standard descriptor. This command then gives 2, perhaps with a line that names the wrong descriptor, or with none | ADR-0017, "Where the specification does not decide"; **issue #120** | **open**: the specification does not say. No fixture assumes an answer |
| The C library is fixed in the file: its security fixes reach a user only by a new release. A library named by `LD_PRELOAD` is not loaded | ADR-0015, V5 and the answer to question 2 | known cost of option A; how it is tracked is VTX-036's |

The language's own limits, all decided: Linux on x86-64 only; blocks and expressions at most 128 deep (ADR-0008); a source file of at most 16 MiB (ADR-0009), whose densest form needs about 6 GiB of memory to build; a program that exhausts its stack is not defined (section 5.4); a trap's message names no place in the source (section 5.2); the memory, time, threads and files the compiler needs are not specified, but for "not status 0 or 1" when they run out (section 6.3, C12).

**Issue #98: a system-call policy ends the command where the command before the fix of #69 ran.** Measured with `strace` on the official executable, every combination of descriptors 0 to 2 open or closed, `--help` and `check`: 96 starts, all as the records say, the expected statuses written first. Rows with a descriptor open only as a path are the records' own. Three letters say for descriptors 0, 1 and 2: `u` usable, `c` closed, `p` open only as a path.

| The policy | What happens | Departure from the specification | State |
| --- | --- | --- | --- |
| kills or refuses the `close` that the start adds | 159 if killed, with any descriptor closed; if refused, 2, 1 or 134, at a limit on open files | from C13 in 38 of the 128 rows measured where standard error is unusable; the other 90 conform since ADR-0016 | v0.1 carries it by the owner's decision of 2026-12-11 |
| refuses the second open of `/dev/null` | 134 with any descriptor unusable | from C13 in `uuc` and `uup`, whose pair `uuu` gives 0. In `cuc` its pair `cuu` gives 134 too, so C13 adds nothing, and whether it departs at all is ADR-0011's open question | recorded, not carried: **for the owner** |
| kills the second `dup` | 137 with two or three unusable; with all three the command before the fix ends so too | from C13 in 16 rows, two unusable and standard error one of them | recorded, not carried: **for the owner** |
| refuses the second `poll` | 134 on every start, `uuu` included | from section 6.3 in `uuu`; from C13 in `uuc` and `uup`, read as issue #95's; `cuc` as above | recorded, not carried: **for the owner** |
| kills a call of the entry, in secure-execution mode | 159 (the table above) | not said by any record to be one or not | **open**, not waived |

**ADR-0016's rows** (its "How V1 reads every row"), a limit on open files with standard error usable or not:

| Rows | Decided or not |
| --- | --- |
| 1, 2, 4, 5, 7, 8 and 11 | decided: they conform |
| 3 and 6 | decided for C13, which does not compare them. Whether the loader's 127 is the compiler's status is issue #94's, **undecided**; the official command has no loader and gives 2 or 134 there |
| 9 and 10 | no limit on open files: V1 changes nothing. They are issue #98's first and second case |
| 12, with `/dev` in place | decided: it meets C12 |
| 12, without `/dev/null` | **undecided**: the owner's, point (a) above |
| The abort at a full system table | decided that it conforms; whether it still counts under W3 is **undecided**: the owner's, point (b) above |

**One sentence of ADR-0016's statement is not true of the official command.** It says the abort at limits of 1 and 2 comes "with two or three standard descriptors closed". The official command also gives 134 with one closed: at limit 1, descriptor 1 or 2; at limit 2, descriptor 2. The ordinary command gives the loader's 127 there. ADR-0012's "What remains" and ADR-0015 (V5) have it right, and VTX-035's handoff named the sentence. The record is not in this task's paths.

## Specification and ADR references
- `docs/specification/language-v0.1.md` and `grammar.ebnf`, whole; `tests/conformance/README.md`.
- ADR-0002 to ADR-0006 (of ADR-0005 also "Validation", with two further runs of each trapping fixture), ADR-0008 and ADR-0009, and of ADR-0010 the follow-up, C1 to C3, C7, C9, C14 and C15.
- For the evidence: the limitation statements and open questions of ADR-0011, ADR-0012 and ADR-0014 to ADR-0017.
- What fixtures may not assume: ADR-0011 "Follow-up", ADR-0012 "Follow-up" 6, ADR-0016 "What V1 does not decide", issue #120. No fixture sets a limit on file size or on open files, closes a standard stream of the command, puts a filter on system calls or starts the command in secure-execution mode, so none assumes an answer. The runner closes standard error only for a built program that traps, which section 5.2 decides. ADR-0010 lets no fixture rely on C6, C17 or C18, and none does.

## Implementation and files changed
Under `tests/conformance/`, this file, and in the last commit the three files of "The checks and CI". `examples/` is unchanged; one fixture compiles `examples/factorial.vtx`.

| File | What it is |
| --- | --- |
| `FIXTURES.md` | the form of a fixture, how to run them, what holds for all of them, the README's list with the fixtures that cover each item, and what is not here |
| `README.md` | the requirements; two sentences brought up to date, on where the results and the fixtures are |
| `fixtures/` | the 440 conformance fixtures: 347 programs (134 accepted, 213 rejected; 44 of the 347 are generated from a rule in the file) and 93 command lines |
| `two-errors/` | 16 rejected programs with two errors each, a set of its own that is never counted as conformance |
| `run.py`, `runner/` | the runner. Python, standard library only, run with `-I`. It needs Python 3.11 (`hashlib.file_digest`) |
| `runner/official.py` | asks the recipe's `--check` what the executable is, and has no check of its own |
| `test_runner.py`, `stand_in.py` | 106 tests of the runner on stand-ins for `vertex` and for the recipe, and of the fixtures as files |
| `test_official.py` | 4 tests of the runner on real executables with the real recipe |
| `.gitattributes` | keeps git from changing line breaks in `.vtx` files |

The conformance fixtures by directory, each named after its section:

| 2.1 | 2.2 | 2.3 | 2.4 | 3 | 3.1 | 3.2 | 4.1 | 4.2 | 4.3 | 4.4 | 4.5 | 5.1 | 5.2 | 5.3 | 6.1 | 6.2 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 26 | 21 | 42 | 25 | 36 | 18 | 34 | 28 | 34 | 13 | 9 | 2 | 36 | 13 | 8 | 78 | 17 |

### The checks and CI
The last commit, on its own, since its paths are not yet in the board's `allowed_paths` for VTX-011. The coordinator's brief says that they join it in the board's next change, and that this commit waits for that.

- `orchestration/checks.sh` and the job `rust` of `.github/workflows/ci.yml` each gain three checks after everything that was there: the runner's tests on stand-ins; the runner's tests on real executables, the official one and the ordinary build; and all fixtures on the file that the recipe has just built. No line of either file is moved, changed or removed (ADR-0011, X3, with pull request #66's amendment).
- When the recipe fails, `checks.sh` has no file to name, and the last two fail as well.
- `.claude/skills/vertex-checks/SKILL.md` gains rows for these three, and for the three that VTX-035 added to `checks.sh` and its table did not have.
- They take about 10 s of `checks.sh`; the conformance run is 2 s of it.
- Two comments of `checks.sh` say "the last check" of the test of the release build, which is no longer the last. They were left, since nothing there was to be changed, and the new comment says which check they mean.
- **The CI steps have not run**: nothing was pushed. They need Python 3.11 or newer; Ubuntu 24.04 is documented to have 3.12, and here they ran on 3.14 only.

### The order in which it was written
1. `2015c85`: every fixture with its expected result. No runner existed and no `vertex` had been run.
2. `17b40be`: the runner. Its tests were written before it; without it 56 of the first 60 failed, and the other four, which only asked for status 2, were made stricter.
3. The first run on the command. No expected result was changed after it.
4. `fc249da`: one fixture's source, not its expected result (see "Review findings").
5. `042591e`: the two further runs of each trapping fixture. The 11 tests for them were written first, and all 11 failed on the runner of `0fce040`, which passed the three wrong programs below. No fixture changed.
6. `adc6db2`: three fixtures, two for a call without arguments at depth 128 and one for the values after several long calls. Their expected results were worked out by hand and committed before the first run on them, and all three passed on it.
7. `1cffb12`: the two sets. Its 12 tests came before the change, but for one, added when undoing a rule showed that no test had it (a failed set beside one with skips). The other 11 failed on the old runner made to accept the new option and ignore it. The 16 files moved unchanged.
8. `be069ab`: the official executable. The tests came first: 17 of `test_runner.py` and all 4 of `test_official.py` failed on the old runner, which called an ordinary build, a stripped file and a file entered elsewhere PASSED.

The order of 1 and 3 is this agent's report. The commits show that the fixtures came before the runner, not that nothing was run.

### What was read before the expected results were written
- The first 140 lines of `compiler/codegen/elf/end_to_end/conformance.rs` and the first 80 of `tools/cli/tests/usage.rs`, for their form. Some expressions in `5.1-evaluation/signed-arithmetic`, `comparisons` and `3-syntax/binary-operators-are-left-associative` are the ones that file uses, and some usage errors are the ones the other lists. The values were worked out again by hand, as `why` in each shows.
- The "Today" passages of ADR-0010, which say what the command did. The expected results rest on section 6 and on the answers, not on those passages.
- No source of the compiler was read before the first run.

The positions of errors were marked by hand in the drafts and counted by a script. For each one, the bytes at that position were printed and read.

## Decisions (accepted vs proposed)
All proposed; a reviewer should question the first four.

1. **What the runner says of another executable.** The fixtures run, failures are reported as usual, and if all pass the conformance line and the last line say `NOT CONFORMANCE`, with what the recipe found, and the status is 4. The word PASSED stands beside conformance only for the official executable. A recipe that cannot be run, or answers in any way but its plain yes, is not a yes.
2. **A part of the fixtures is not conformance either.** `--fixtures` or `--two-errors` with another directory gives `NOT CONFORMANCE` on the official executable too.
3. **Sources with two errors are not conformance fixtures.** Section 6.2 says (line 394) "Each negative conformance fixture contains exactly one error", and (line 383) that the first error of the first failing phase is reported. One error cannot test the second sentence. The 16 fixtures with two are in `two-errors/`, run each time and counted apart, and a conformance claim never rests on them. The specification guardian agent's view on `d5a25b6` is that they can join the suite only by an ADR that amends O5; the coordinator asked for no change of the text now. What that costs: a compiler made to miss the mismatch in `true + missing` passes every conformance fixture and fails one of the 16.
4. **The ELF checks and the two equal builds** are the README's and the board's; the language's specification has neither. The numbers (ET_EXEC, a PT_GNU_STACK that is not executable, 4096-byte alignment) are from `docs/architecture/compiler.md`, so another valid form of executable would fail here.
5. **The whole of standard error is compared between `check` and `build`** for a rejected source. Section 6.1 says "the same diagnostics"; ADR-0006's validation says "the same standard error".
6. A line before the first header that is not a header is allowed. A usage or I/O error need not write anything: the specification fixes no such line.
7. The usage of `--help` must have the words `build`, `check` and `-o`, which is all that "shows the two forms" gives when the wording is not normative.
8. A skipped fixture makes the status 3, not 0. A file among the fixtures that is not one stops the run with 2.
9. A trapping fixture is one whose `program` is 70 and whose `program-stderr` is one of section 5.2's two messages: "A trap is identified by the pair of status 70 and the message." It is read from the fixture and never from what the program did.

## Exact test commands and observed results
All through `orchestration/capped`, on Linux 7.0.0-48 x86-64. The logs are in this step's folder, `imp011/`, which the report names.

On the official executable, in a clean clone of `be069ab`:
- `orchestration/release-build.sh` (`10-build-a.out`, `10-build-b.out`, `10-build-a-again.out`): the SHA-256 above, three times.
- `python3 -I tests/conformance/run.py target/x86_64-unknown-linux-gnu/release/vertex` (`11-conformance-official.log`): status 0 in 2.1 s. Its last three lines:
  - `conformance fixtures: PASSED; 440 of 440 fixtures ran, 440 passed, 0 failed, 0 skipped; traps run again: 19 with standard error closed, 19 with a broken pipe; executable: the official one`
  - `two errors, never counted as conformance: PASSED; 16 of 16 fixtures ran, 16 passed, 0 failed, 0 skipped`
  - `result: PASSED; conformance fixtures PASSED, two errors PASSED; on the official executable, sha-256 4011832975287717d0622b8466565e200a72170069cce1f1c83e897e6490c622`
- The same on `target/debug/vertex`, an ordinary build (`13-conformance-ordinary.log`): status 4, 440 of 440 passed, `result: NOT CONFORMANCE; …`, with `it names a program interpreter (PT_INTERP)`, three shared libraries and no `vertex_entry`.
- Factorial and the ELF forms (`15-acceptance.log`); the repeated builds of programs (`16-determinism.log`); the recipe's `--test` (`17-recipe-test.log`); the two ignored tests (`18-ignored-*.log`); issue #98's filters (`19-filters-98.log`); limits 1 to 4 on open files (`20-limits-*.log`).

The runner's own tests:
- `python3 -I tests/conformance/test_runner.py`: `Ran 106 tests of 106 in 6.5 s, in 4 processes`, `OK`. In one process they take 17 s. The parent fails when a test does, when the processes together ran fewer tests than there are, and when there are none; each was tried (`23-side-by-side.log`). The runner fails, each time naming the fixture and the reason, on: a wrong status, an accepted invalid source, a missing diagnostic, a wrong line, column, kind and path, a right header that is not the first, an output or a temporary file left behind, a PT_INTERP, a PT_DYNAMIC, a segment both writable and executable, an executable stack, an entry outside the code, a segment past the end of the file, another architecture, two builds that differ, a signal, a time-out, and an empty directory of fixtures.
- **What the executable is.** `NOT CONFORMANCE` or worse, never passed, for: a file the recipe refuses; a recipe that is missing, may not be run, fails, is ended by a signal after its yes, says yes and ends with 1, ends with 0 and says nothing, answers for another file, or says yes with a fault beside it; and another directory of fixtures. An executable that changes during the run is refused, status 2. Undoing each of fourteen rules makes a test fail (`06-undo-official.log`).
- `python3 -I tests/conformance/test_official.py OFFICIAL ORDINARY`: `Ran 4 tests`, `OK`: the official file passes; an ordinary build, the official file stripped, and the official file entered at the C library's `_start` all pass their fixtures and read `NOT CONFORMANCE`.
- **The two further runs.** The runner fails a program whose trap does not block SIGPIPE (`ended by SIGPIPE`, on the broken pipe only), one that exits with 71 when `write` gives EBADF (on the closed run only), and one that turns to standard output when its message is lost (both). It passes the right one, which blocks both signals as section 5.2 says. The first is noticed also when the runner itself is started with SIGPIPE ignored or blocked.
- **The two sets.** A stand-in that reports the last error and not the first passes every conformance fixture and fails the run through the other set, and the last line says which set failed. The reverse, an empty set, a skipped fixture in either, and five kinds of misplaced file are tested too. Undoing each of eight rules makes a test fail.
- **Is the state the one named?** With the runner started with SIGPIPE ignored, `strace` of `5.2-traps/division-by-zero` shows SIGPIPE at `SIG_DFL` and an empty mask before each `execve`, `write` giving 31, `EBADF` and `EPIPE` in the three runs, and `exit_group(70)` after each. Taking out the reset of the mask, `restore_signals`, the closing of descriptor 2, the closing of the reading end, the look at the message, or the closed run makes a test fail each time.

The fixtures themselves, on ordinary builds before this step:
- The first run on the command, at `17b40be`: 453 of 453 passed, the 16 with two errors among them then. No run since has shown a difference.
- **Is any expected result idle?** Copies of the fixtures with one thing in each made wrong: the status or position (453 of 453 failed), the line (251 of 251), the kind (251 of 251), the program's standard error (145 of 145), the path (22 of 22). Those are the numbers of the draft's 453. At `1cffb12` the status or position was spoiled again: 440 of 440 failed, and 16 of 16.
- **Do the fixtures notice a wrong compiler?** 28 defects planted one at a time in a scratch copy, at `1cffb12`: the conformance fixtures notice 26, among them a call without arguments that opens a level. One more is noticed by `two-errors/` alone (decision 3). The survivor is under "Known limitations", 2. Before that, at `042591e`, five in the trap: a trap that blocks no signal, or SIGXFSZ alone, that exits with 1 when its message is lost, or that writes it to standard output then. Each of these four fails all 19 trapping fixtures, on a further run and not on the ordinary one. The fifth, a trap that blocks SIGPIPE alone, is not noticed: it shows only under a limit on file size, and VTX-028's tests have it.

## Skipped tests and why
Nothing was skipped by the runner. As root, two fixtures are skipped, since root may read and write what they lock. Not covered by a fixture:

- **Status 3**: no source may cause it.
- **Closed streams and broken pipes of the command, limits, and secure-execution mode**: the command's own tests have them, and ran on the official executable (`--test`, above). The built program's standard error is covered, as ADR-0005 asks.
- **ADR-0009's "Validation"**, a sparse file far beyond the limit and a build of the densest line at the limit: the command's own tests, both run on the official executable.
- **Encoder unit fixtures** (README): the compiler's own tests against known instruction bytes, in `compiler/codegen/x86_64/`, which `cargo test --workspace` runs.

## Correctness/security review notes
- The runner runs the executable it is given and every program that builds. It limits the time of each process (60 s) and what it reads from it (64 MiB), and not its memory: run it through `orchestration/capped`.
- Each fixture has a fresh directory, a fixed environment and `/dev/null` as standard input. One fixture has a symbolic link to `/dev/null`, inside that directory, as an output path; no fixture names a device itself. The recipe's check runs with the same fixed environment, so a `readelf` earlier in the caller's `PATH` is not used.
- The hash is taken before the recipe's check and the first fixture and after the last, and a difference stops the run with status 2. An executable that is changed and changed back in between is not noticed.
- `--check` reads the file and starts nothing. It does not say from which revision the file was built, and passes a file whose entry has the right name and does nothing (VTX-035's handoff). The recipe's `--test` is what catches that. The runner does not know whether a fixture was changed or taken away. So a report names the revision, the recipe's output and both runs.

## Known limitations and outstanding questions
Those of v0.1 are in the evidence. Of the fixtures, what the specification does not decide, or says in two ways:

1. **Where the error is reported when something too deep follows a call without arguments at depth 128** (section 3.2, line 131). That such a call is valid was this draft's question, and line 130 answers it: only "a block or an expression" deeper than 128 is an error, and `f()` has none. The guardian agent and this author read it so, and two fixtures of `3.2-nesting` test it. Not decided is whether the `(` of an empty argument list opens a level, and with it which token takes the program beyond the limit when a deeper one follows. No fixture asserts it, and `open` says so. To settle it would take an ADR.
2. **A call that gives back no stack** (sections 5.1 and 5.4). The planted defect that survived leaves the stack arguments of a call on the stack until the caller returns. Only a long loop of such calls would show it, by exhausting the stack, and "no conformance test depends on it" (line 282). So no fixture has one. `5.1-evaluation/long-calls-in-a-row` asserts the values after five such calls, and does not notice this defect. Two of the compiler's own tests aim at it, and are not conformance evidence: `compiler/codegen/x86_64/golden.rs`, line 366, pins the `add rsp, 16` after a call with one stack argument and its padding, and `compiler/codegen/elf/end_to_end/conformance.rs`, line 393, runs four million calls with a stack argument in one activation. They were read, and not run on this defect.
3. **One error in each negative fixture**: decision 3.
4. **Which execute bits an output has** (section 6.1; ADR-0010, C15): the runner asks for the owner's.

## Review findings and resolution
No reviewer has read this. A specification guardian agent (a Claude agent, same vendor) answered the draft's three questions on `d5a25b6`: decision 3, and "Known limitations" 1 and 2 have its answers. Found by the author:

- `2.2-white-space-and-comments/escape-character` had three errors, not one. Its source was corrected in `fc249da`; its expected position and kind were right and are unchanged. It was found by counting the headers of today's command: every rejected source outside `two-errors/` now gives one.
- The runner ended with a traceback when the system refused to start a built program. Two of its own tests found it before it was committed.
- The first draft left out ADR-0005's two further runs, as its brief said, and reported it. The coordinator corrected the brief, and the runs are in.
- Until `be069ab`, a run on a part of the fixtures would have read as passed. Decision 2 closes it.

## Next ready tasks and blockers
1. The owner's answers to the three points of "What the owner is asked before v0.1 is released".
2. VTX-036, the release. Its file is run here if its SHA-256 is another.
3. ADR-0016's sentence on "two or three standard descriptors closed" needs a correction, in a task that may change that record.
4. Whether to propose the ADR that amends O5, so that `two-errors/` can join the suite, and one for the position of "Known limitations" 1. Neither blocks v0.1's conformance.

## Owner approval if applicable
None is given or claimed here. The release gate is the owner's.
