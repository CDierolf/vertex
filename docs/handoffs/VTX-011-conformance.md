# Engineering handoff (draft)

Task ID: VTX-011
Primary: Claude (a Claude agent, for the coordinator)
Reviewer: none yet
Branch: feat/VTX-011-conformance, local, not pushed
Base SHA: b1644a4, with `origin/main` merged in at fdd121e
Head SHA: the commit that last changes this file
Status: draft, ahead of the board. VTX-011 is in the backlog and waits for VTX-035.

**Nothing here is conformance evidence.** The runs below are on a debug build of the branch, made with `cargo build`. The board asks for a run on the official executable that VTX-035's recipe builds, named by its SHA-256.

## Scope and acceptance criteria
What does not depend on the released executable: the fixtures, their expected results from the specification, and the program that runs them on an executable it is given.

Of the board's acceptance this drafts "Factorial exit 120, all required valid/invalid tests, ELF inspection, deterministic rebuild". It does not touch the evidence for the owner's release gate, the limitation statements, or the check that rejects a wrong linkage or entry.

## Specification and ADR references
- `docs/specification/language-v0.1.md` and `grammar.ebnf`, whole; `tests/conformance/README.md`.
- ADR-0002 to ADR-0006 (of ADR-0005 also "Validation", with two further runs of each trapping fixture), ADR-0008 and ADR-0009, and of ADR-0010 the follow-up, C1 to C3, C7, C9, C14 and C15.
- VTX-011's object on the board as pull request #118 words it at `065698d`.
- What fixtures may not assume: ADR-0011 "Follow-up", ADR-0012 "Follow-up" 6, ADR-0016 "What V1 does not decide". No fixture sets a limit on file size or on open files, closes a standard stream of the command or starts it in secure-execution mode, so none assumes an answer. None assumes one to issue #120 (ADR-0017, "Where the specification does not decide"), what the compiler may do where the operating system answers falsely about a standard descriptor: the runner puts no filter on system calls, and the command always starts with its three standard descriptors open. The runner closes standard error only for a built program that traps, which section 5.2 decides. ADR-0010 lets no fixture rely on C6, C17 or C18, and none does.

## Implementation and files changed
All under `tests/conformance/`, and this file. `examples/` is unchanged; one fixture compiles `examples/factorial.vtx`.

| File | What it is |
| --- | --- |
| `FIXTURES.md` | the form of a fixture, what holds for all of them, the README's list with the fixtures that cover each item, and what is not here |
| `fixtures/` | the 440 conformance fixtures: 347 programs (134 accepted, 213 rejected; 44 of the 347 are generated from a rule in the file) and 93 command lines |
| `two-errors/` | 16 rejected programs with two errors each, a set of its own that is never counted as conformance |
| `run.py`, `runner/` | the runner. Python, standard library only, run with `-I`. It needs Python 3.11 (`hashlib.file_digest`) |
| `runner/official.py` | the one place for the check of linkage and entry, which says that it is not done |
| `test_runner.py`, `stand_in.py` | 90 tests of the runner on stand-ins for `vertex`, and of the fixtures as files |
| `.gitattributes` | keeps git from changing line breaks in `.vtx` files |

The conformance fixtures by directory, each named after its section:

| 2.1 | 2.2 | 2.3 | 2.4 | 3 | 3.1 | 3.2 | 4.1 | 4.2 | 4.3 | 4.4 | 4.5 | 5.1 | 5.2 | 5.3 | 6.1 | 6.2 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 26 | 21 | 42 | 25 | 36 | 18 | 34 | 28 | 34 | 13 | 9 | 2 | 36 | 13 | 8 | 78 | 17 |

### The order in which it was written
1. `2015c85`: every fixture with its expected result. No runner existed and no `vertex` had been run.
2. `17b40be`: the runner. Its tests were written before it; without it 56 of the first 60 failed, and the other four, which only asked for status 2, were made stricter.
3. The first run on the command. No expected result was changed after it.
4. `fc249da`: one fixture's source, not its expected result (see "Review findings").
5. `042591e`: the two further runs of each trapping fixture. The 11 tests for them were written first, and all 11 failed on the runner of `0fce040`, which passed the three wrong programs below. No fixture changed.
6. `adc6db2`: three fixtures, two for a call without arguments at depth 128 and one for the values after several long calls. Their expected results were worked out by hand and committed before the first run on them, and all three passed on it.
7. `1cffb12`: the two sets. Its 12 tests came before the change, but for one, added when undoing a rule showed that no test had it (a failed set beside one with skips). The other 11 failed on the old runner made to accept the new option and ignore it. The 16 files moved unchanged.

The order of 1 and 3 is this agent's report. The commits show that the fixtures came before the runner, not that nothing was run.

### What was read before the expected results were written
- The first 140 lines of `compiler/codegen/elf/end_to_end/conformance.rs` and the first 80 of `tools/cli/tests/usage.rs`, for their form. Some expressions in `5.1-evaluation/signed-arithmetic`, `comparisons` and `3-syntax/binary-operators-are-left-associative` are the ones that file uses, and some usage errors are the ones the other lists. The values were worked out again by hand, as `why` in each shows.
- The "Today" passages of ADR-0010, which say what the command did. The expected results rest on section 6 and on the answers, not on those passages.
- No source of the compiler was read before the first run.

The positions of errors were marked by hand in the drafts and counted by a script. For each one, the bytes at that position were printed and read.

## Decisions (accepted vs proposed)
All proposed; a reviewer should question the first three.

1. **Sources with two errors are not conformance fixtures.** Section 6.2 says (line 394) "Each negative conformance fixture contains exactly one error", and (line 383) that the first error of the first failing phase is reported. One error cannot test the second sentence. The 16 fixtures with two are in `two-errors/`, run each time and counted apart, and a conformance claim never rests on them. The runner refuses `errors: 2` under `fixtures/` and its absence under `two-errors/`. The specification guardian agent's view on `d5a25b6` is that they can join the suite only by an ADR that amends O5; the coordinator asked for no change of the text now. What that costs: a compiler made to miss the mismatch in `true + missing` passes every conformance fixture and fails one of the 16.
2. **The ELF checks and the two equal builds** are the README's and the board's; the language's specification has neither. The numbers (ET_EXEC, a PT_GNU_STACK that is not executable, 4096-byte alignment) are from `docs/architecture/compiler.md`, so another valid form of executable would fail here.
3. **The whole of standard error is compared between `check` and `build`** for a rejected source. Section 6.1 says "the same diagnostics"; ADR-0006's validation says "the same standard error".
4. A line before the first header that is not a header is allowed. A usage or I/O error need not write anything: the specification fixes no such line.
5. The usage of `--help` must have the words `build`, `check` and `-o`, which is all that "shows the two forms" gives when the wording is not normative.
6. A skipped fixture makes the status 3, not 0. A file among the fixtures that is not one stops the run with 2.
7. A trapping fixture is one whose `program` is 70 and whose `program-stderr` is one of section 5.2's two messages: "A trap is identified by the pair of status 70 and the message." It is read from the fixture and never from what the program did.

## Exact test commands and observed results
All through `orchestration/capped`, in the worktree, on Linux 7.0.0-48 x86-64.

- `orchestration/capped cargo build --locked -p vertex-cli`: `target/debug/vertex`, 9345256 bytes, SHA-256 `ed8e57ce5fee118c3ddb585ff1dbe6ca82fa95cfe5fff93e2fa750a950214e11`.
- `orchestration/capped python3 -I tests/conformance/run.py target/debug/vertex`, the first run, at `17b40be`: status 0 in 3.8 s, `result: PASSED; 453 of 453 fixtures ran, 453 passed, 0 failed, 0 skipped; official executable: NOT CHECKED (its linkage and entry are VTX-035's to define)`. The same at `fc249da`.
- The same command on the same executable at `042591e`: status 0 in 4.0 s, `453 of 453 fixtures ran, 453 passed, 0 failed, 0 skipped; traps run again: 19 with standard error closed, 19 with a broken pipe`. The fixtures' text has 19 programs that trap, and one that returns 70 without a trap and is not run again.
- The same at `1cffb12`, on a build with `origin/main` merged in, which has the same bytes since no code changed: status 0 in 4.1 s. `conformance fixtures: PASSED; 440 of 440 fixtures ran, 440 passed, 0 failed, 0 skipped`, with 19 and 19 further runs of traps, and `two errors, never counted as conformance: PASSED; 16 of 16 fixtures ran, 16 passed, 0 failed, 0 skipped`. The totals above, of 453, are from before the two sets were separated.
- `orchestration/capped python3 -I tests/conformance/test_runner.py`: `Ran 90 tests`, `OK`. The runner fails, each time naming the fixture and the reason, on: a wrong status, an accepted invalid source, a missing diagnostic, a wrong line, column, kind and path, a right header that is not the first, an output or a temporary file left behind, a PT_INTERP, a PT_DYNAMIC, a segment both writable and executable, an executable stack, an entry outside the code, a segment past the end of the file, another architecture, two builds that differ, a signal, a time-out, and an empty directory of fixtures.
- **The two further runs.** The runner fails a program whose trap does not block SIGPIPE (`ended by SIGPIPE`, on the broken pipe only), one that exits with 71 when `write` gives EBADF (on the closed run only), and one that turns to standard output when its message is lost (both). It passes the right one, which blocks both signals as section 5.2 says. The first is noticed also when the runner itself is started with SIGPIPE ignored or blocked.
- **The two sets.** A stand-in that reports the last error and not the first passes every conformance fixture and fails the run through the other set, and the last line says which set failed. The reverse, an empty set, a skipped fixture in either, and five kinds of misplaced file are tested too. Undoing each of eight rules makes a test fail.
- **Is the state the one named?** With the runner started with SIGPIPE ignored, `strace` of `5.2-traps/division-by-zero` shows SIGPIPE at `SIG_DFL` and an empty mask before each `execve`, `write` giving 31, `EBADF` and `EPIPE` in the three runs, and `exit_group(70)` after each. Taking out the reset of the mask, `restore_signals`, the closing of descriptor 2, the closing of the reading end, the look at the message, or the closed run makes a test fail each time.
- **Is any expected result idle?** Copies of the fixtures with one thing in each made wrong: the status or position (453 of 453 failed), the line (251 of 251), the kind (251 of 251), the program's standard error (145 of 145), the path (22 of 22). Those are the numbers of the draft's 453. At `1cffb12` the status or position was spoiled again: 440 of 440 failed, and 16 of 16.
- **Do the fixtures notice a wrong compiler?** 28 defects planted one at a time in a scratch copy, at `1cffb12`: the conformance fixtures notice 26, among them a call without arguments that opens a level. One more is noticed by `two-errors/` alone (decision 1). The survivor is under "Known limitations", 2. Before that, at `042591e`, five in the trap: a trap that blocks no signal, or SIGXFSZ alone, that exits with 1 when its message is lost, or that writes it to standard output then. Each of these four fails all 19 trapping fixtures, on a further run and not on the ordinary one. The fifth, a trap that blocks SIGPIPE alone, is not noticed: it shows only under a limit on file size, and VTX-028's tests have it.
- `orchestration/checks.sh` runs on the commit that adds this file, so its result is in the agent's report and not here. It does not run these fixtures, and neither does CI.

## Skipped tests and why
Nothing was skipped by the runner. As root, two fixtures are skipped, since root may read and write what they lock. Not covered at all:

- **Status 3**: no source may cause it.
- **Closed streams and broken pipes of the command, and limits**: the brief leaves them to VTX-026, VTX-028 and VTX-035. The built program's standard error is covered, as ADR-0005 asks.
- **ADR-0009's "Validation"** also lists a sparse file far beyond the limit, and a build of the densest line at the limit, which needs about 6 GiB. Neither is here.
- **Encoder unit fixtures** (README): they need the compiler's library.

## Correctness/security review notes
- The runner runs the executable it is given and every program that builds. It limits the time of each process (60 s) and what it reads from it (64 MiB), and not its memory: run it through `orchestration/capped`.
- Each fixture has a fresh directory, a fixed environment and `/dev/null` as standard input. One fixture has a symbolic link to `/dev/null`, inside that directory, as an output path; no fixture names a device itself.
- The hash is taken before the first fixture and after the last, and a difference stops the run with status 2. An executable that is changed and changed back in between is not noticed.

## Known limitations and outstanding questions
What the specification does not decide, or says in two ways:

1. **Where the error is reported when something too deep follows a call without arguments at depth 128** (section 3.2, line 131). That such a call is valid was this draft's question, and line 130 answers it: only "a block or an expression" deeper than 128 is an error, and `f()` has none. The guardian agent and this author read it so, and two fixtures of `3.2-nesting` test it. Not decided is whether the `(` of an empty argument list opens a level, and with it which token takes the program beyond the limit when a deeper one follows. No fixture asserts it, and `open` says so. To settle it would take an ADR.
2. **A call that gives back no stack** (sections 5.1 and 5.4). The planted defect that survived leaves the stack arguments of a call on the stack until the caller returns. Only a long loop of such calls would show it, by exhausting the stack, and "no conformance test depends on it" (line 282). So no fixture has one. `5.1-evaluation/long-calls-in-a-row` asserts the values after five such calls, and does not notice this defect. Two of the compiler's own tests aim at it, and are not conformance evidence: `compiler/codegen/x86_64/golden.rs`, line 366, pins the `add rsp, 16` after a call with one stack argument and its padding, and `compiler/codegen/elf/end_to_end/conformance.rs`, line 393, runs four million calls with a stack argument in one activation. They were read, and not run on this defect.
3. **One error in each negative fixture**: decision 1.
4. **Which execute bits an output has** (section 6.1; ADR-0010, C15): the runner asks for the owner's.

## Review findings and resolution
No reviewer has read this. A specification guardian agent (a Claude agent, same vendor) answered the draft's three questions on `d5a25b6`: decision 1, and "Known limitations" 1 and 2 have its answers. Found by the author:

- `2.2-white-space-and-comments/escape-character` had three errors, not one. Its source was corrected in `fc249da`; its expected position and kind were right and are unchanged. It was found by counting the headers of today's command: every rejected source outside `two-errors/` now gives one.
- The runner ended with a traceback when the system refused to start a built program. Two of its own tests found it before it was committed.
- The first draft left out ADR-0005's two further runs, as its brief said, and reported it. The coordinator corrected the brief, and the runs are in.

**Differences on today's command: none**, in any run.

## Next ready tasks and blockers
VTX-011 itself, once VTX-035 has merged:

1. `runner/official.py`: the check of linkage and entry, from VTX-035's recipe, and what the runner's status is when it fails.
2. The run on the official executable, with its SHA-256, kept as evidence.
3. Whether to propose the ADR that amends O5, so that `two-errors/` can join the suite, and one for the position of "Known limitations" 1. Neither blocks VTX-011.
4. The limitation statements and the list of issue #98's cases that ADR-0011, ADR-0012 and ADR-0016 give VTX-011 to carry, with the rows named as decided or as undecided; and from ADR-0017, issue #120 and the end by SIGSYS under a filter, as open.
5. Whether CI runs the fixtures. That needs paths outside this task's.

## Owner approval if applicable
None asked here. The release gate is the owner's.
