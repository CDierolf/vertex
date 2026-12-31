# Engineering handoff

Task ID: VTX-037
Primary: Claude (a Claude agent, for the coordinator)
Reviewer: none yet. It needs a Claude reviewer agent's verdict on its exact head (same vendor, so not an independent review) and the formal review of GOVERNANCE.md
Branch: `feat/VTX-037-conformance-followups`
Base SHA: `5ad30dd441ea48c29c5a6ba00df998f90cb80065`, merged in by `88ad791`. The branch began on `f3293559ce84863bcf66ab5f81425e833e69c05d`, the head of pull request #125, whose squash is `85c8c00`
Head SHA: the commit that adds this file, named in the report to the coordinator. Everything but this file is `940be7a`'s
Status: ready for review, not pushed. On the board it is `backlog`, since `check_board.py` refuses `in_progress` while VTX-011 is not `done` there

## Scope and acceptance criteria
The reviews of VTX-011 (#125) left findings that did not block its merge. This task takes R125-10 to R125-14 and R125-16 to R125-18. R125-15 and R125-19 are about VTX-011's evidence record and are not in it.

| The board asks | Shown by |
| --- | --- |
| A disposition for each finding | "Review findings and resolution" |
| New fixtures from the specification alone, by hand, before any `vertex` ran them | 49 fixtures, committed in `2a6d96c`, `4c959c0` and `f55e12e`; the official command ran them after each commit |
| The planted wrong rules are caught, or the reason why not | 125 of 128 are caught, 82 before; the three others are argued under "Correctness/security review notes" |
| Each defect of R125-16 fails a test | D01 to D03 of `runner_defects.py` |
| An output that its owner may not read is a reported fault | two tests of `ModeTest` and one of `SecondBuildTest` |
| The names of what did not pass stand where `checks.sh` shows them | `run.py`'s lines `failed: ` and `skipped: `; a run with a wrong fixture |
| In VTX-011's handoff only decision 12 and "Known limitations" 7 change | the diff of that file, two lines changed or added |
| No source of the compiler changes | the diff has none |
| No finding about v0.1 | every new fixture passes on the official executable |

## Specification and ADR references
Language specification v0.1, sections 2.1, 2.3, 2.4, 3.2, 4.1, 4.2, 4.4 and 6.1 to 6.3, and the grammar. ADR-0006 (O5, O7), ADR-0008 (N1 to N3), ADR-0010 (C5, C15 and the follow-up). None is changed.

## Implementation and files changed
Commits, oldest first: `9b1e64f` the runner's gaps as tests; `31b6dcd` the runner; `2a6d96c` 47 fixtures; `41a5bf0` a new `needs`; `4c959c0` one fixture; `d4639d4` one row of a test; `dc8d9c0` the texts for R125-10 and R125-11; `f55e12e` and `940be7a` one more fixture (and a second, taken out again because `two-functions-main` has the case); `d894392` the board. `57b40fb` and `88ad791` merge `main`.

**Fixtures**, 440 before and 489 now:

| Section | New | What they are for |
| --- | --- | --- |
| 2.3 | 20 | each reserved word as the name of a function or a variable, where none was |
| 2.4 | 2 | a terminator after `Bool`, and the one at the end of the file |
| 3.2 | 6 | depth reached in a left operand through call arguments, unary operators and a right operand, at the limit and above it |
| 4.1 | 1 | a call above two functions of its name, which means the first |
| 4.2 | 17 | either operand of the operators that had no case, an `i64` assigned to a `Bool` variable, a `Bool` for an `i64` parameter |
| 6.1 | 1 | `-h` when the usage cannot be written |
| 6.2 | 2 | `build` with a path to be escaped, and a source whose reported size is not its length |

**The runner:**
- `runner/check.py`: an output that its owner may not read is a fault with its mode, and is not opened.
- `runner/tree.py`: the directory itself is compared too, as `.`, and is opened again before it is removed. A directory that keeps its owner out, this one or one in it, is opened for the time of the reading and shut again. After each step the directory gets back the mode it had, so the next step finds it as the last one did.
- `run.py`: before its last three lines it prints one line with the names of all that failed and one with all that were skipped, if there are any. `needs` knows `/proc/sys/kernel/ostype`.
- `FIXTURES.md` says all of this. `orchestration/checks.sh` is in the allowed paths and is not changed: it prints the last 40 lines, and the names are among them now.

## Decisions (accepted vs proposed)
All proposed.
1. **A mode of the directory that changed is a fault**, by a rule of the runner's own, listed as such. The specification speaks of files only.
2. **An output needs the owner's read bit**, by another such rule: the runner looks into it and compares it with the second build's.
3. **The set-user-ID, set-group-ID and sticky bits are listed and not checked.** The specification says "executable, subject to the process umask" and the umask takes none of them away, so whether an output may have one is not decided there. For the same reason owner, group, access time and extended attributes are listed and not compared.
4. **The source without a size is a file of the kernel**, `/proc/sys/kernel/ostype`. It is a regular file, reports 0 bytes and holds one line, `Linux`. Where it is another, the fixture is skipped, and the run is then not complete (status 3). A FIFO would need a writer beside the compiler, which the runner does not have.
5. **The names are repeated by the runner** and not by `checks.sh`, so that CI and a run by hand have them too.

## Exact test commands and observed results
All on `940be7a`, on Linux x86-64, unless another commit is named. Logs are in the evidence folder of this task, outside the repository.

- `orchestration/checks.sh`: exit 0, 15 checks passed, none failed (`checks-code-head.log`). Among them:
  - `test of the conformance runner`: 193 tests, OK;
  - `conformance`: `result: PASSED; conformance fixtures PASSED, two errors PASSED; on the official executable, sha-256 4011832975287717d0622b8466565e200a72170069cce1f1c83e897e6490c622`, with 489 of 489 and 16 of 16 fixtures run and passed, none skipped. It is the executable of VTX-011's evidence, bit for bit.
- **Tests first:** on `9b1e64f` with the runner of `f329355`, 192 tests ran, 7 failed, exit 1: two changes of the directory's mode were passed, four tests ended in a traceback (three with an output that its owner may not read, one with a directory shut to its owner), and the names were not repeated. The three tests for R125-16 passed at once, since the runner did all three things already. On `31b6dcd`: 192, OK.
- **The reviewer's 128 wrong rules**, from a copy of the reviewer's own script and reference (`planted/mutants.py`; changed are a path, and a line that compares the unplanted reference with every program fixture, which found no difference): with the fixtures of `f329355` 82 are caught, which is the reviewer's number; now 125 (`mutants-f329355.log`, `mutants-final.log`). Like the reviewer's runs, these leave out the size-limit fixtures.
- **Scripts around the official executable** (`planted/wrappers/`), run on the 487 fixtures of `41a5bf0`. Each fails exactly one fixture: the raw path from `build` fails `path-written-by-build`, status 0 for `-h` that cannot be written fails `short-help-that-cannot-be-written`, and a source taken for empty when its size is 0 fails `source-with-another-size-than-its-length`. The script that changes nothing passes all, with `NOT CONFORMANCE`, since it is not the official file.
- **18 defects planted in the runner**, one at a time, in a copy (`runner_defects.py`): 18 of 18 fail a test (`runner_defects-final.log`). In the first round one survived, a file with any content for the `needs` of decision 4; `d4639d4` closes it.
- **R125-14 again:** with 121 expected of `5.1-evaluation/factorial`, in a copy, the run ends with status 1 and `failed: 5.1-evaluation/factorial` is the fourth line from the end (`r125-14-factorial.log`).

## Skipped tests and why
None was skipped. Not run: CI, since nothing is pushed; and any machine but this one.

## Correctness/security review notes
**The three planted rules that are still not caught.** For each the first header line is the same as a right compiler's on every source with one error, by reading:
- *A terminator also after `,`.* Inside parentheses there is no terminator in either case. Outside them a comma is itself the first syntax error.
- *The parenthesis depth falls below zero.* The `)` that takes it there is itself the first syntax error, and what comes before it is the same.
- *After a duplicate `let` the last one is meant.* A variable is in scope only after its own statement, so every use that would differ stands after the duplicate, which is the first error.

A fourth, *the last of two functions of one name is meant*, was on this list until the arguments were checked against section 4.1: a function is visible before its definition, so a call above both shows it. `duplicate-function-after-a-call` is that fixture.

**Expected results.** All 49 were worked out by the author of the fixtures. A script compared each position with the token that the fixture's `why` names, and the reviewer's reference, written from the specification by another agent of the same vendor, agrees with each of those that are programs. Nobody else has read them yet.

**What the runner opens and runs** is what it did before. An output that is not a regular file is never opened.

## Known limitations and outstanding questions
1. `FIXTURES.md`, "What a pass does not show", has the whole list. New there: an output with one of the three special bits, the attributes that are not compared, and a line feed with something put in beside it.
2. **VTX-011's handoff describes the runner of its own head.** Its "Known limitations" 4 says that a changed mode of the directory is passed and that an unreadable output ends in a traceback. Neither holds any more. It is not changed, since the task allows two places there.
3. No test covers `checks.sh` itself ("Known limitations" 5 of the same handoff). That the names are within its last 40 lines holds while the runner prints four lines or fewer after them; a test holds their place before the last three.
4. No question to the coordinator came up: every expected result is decided by the specification.

## Review findings and resolution
| Finding | Resolution |
| --- | --- |
| R125-10 (P4): a raw line feed with something put in beside it is missed, and no text said so | Said in `FIXTURES.md` and in decision 12 of VTX-011's handoff. What the comparison leaves out, as a backslash or an escape, does not hide it, and the text says that too. Rows of `test_line_feed_of_an_argument` hold it |
| R125-11 (P4): the rule on an argument's byte was not among the runner's own; a byte cut out of a well-formed character is not noticed | Both said in `FIXTURES.md`, and the rule in "Known limitations" 7 of VTX-011's handoff, with the like rule for a line feed, which holds with every status |
| R125-12 (P3): rules without a fixture | 48 fixtures. 125 of the 128 planted rules are caught, and the three others change nothing that a fixture may assert |
| R125-13 (P3): `build` may write the path unescaped | `6.2-diagnostics/path-written-by-build`; the script that does it fails there |
| R125-14 (P4): `checks.sh` can leave out which fixture failed | The runner names them again at its end |
| R125-16 (P4): three rules whose loss no test noticed | A test for each: `test_second_build_that_leaves_the_output_empty`, `test_second_build_of_a_program_that_traps`, `test_trap_that_makes_a_file`. Each planted defect fails its test |
| R125-17 (P4): two cases missing from "What a pass does not show" | The directory's mode is checked. The special bits are listed (decision 3) |
| R125-18 (P4): any output that its owner may not read ends the run in a traceback | A reported fault, in either build, for the modes 0100 and 0000; the run goes on. For the directory see R135-1 |

**A Claude reviewer agent (same vendor) at `cab7023`: approved,** with three findings, all P4 and all taken. The report is `vertex-evidence/coordinator/reviewer-037-cab7023-session.md`. The tests are in `882dec1`, written first; the fix is `368bdcf`.

| Finding | Resolution |
| --- | --- |
| R135-1: a directory left with the mode 0500, 0100, 0600 or 0400 still ends the run in a traceback | Fixed for any mode, after any step, and for a directory in it too. The four are rows of `ModeTest`, with 0755 and 0000. The next step finds the mode as it was |
| R135-2: five defects in the new lines that no test noticed | A test for each: the directory's own mode after `check`, after a command line and after the program; the read bit of the group and not of the owner; the names of skipped fixtures with two errors. Planted again as D19, D21 to D24, each fails its test |
| R135-3: a compiler that reads one byte past the reported size passes `source-with-another-size-than-its-length` for a wrong reason | Said in `FIXTURES.md`, "What a pass does not show" (`84031c5`) |

In the same round: the `why` of `right-operand-in-a-left-operand-at-the-limit` began with "As above", with nothing above it. And 13 more defects were planted, D19 to D31, the five among them (`runner_defects-84031c5.log`). One was not noticed, two shut directories of which the outer one is shut first; `4041e11` closes it.

No mutator or prober agent has worked on this branch. The defects and rules above were planted by its author, but for the reviewer agent's 19.

## Next ready tasks and blockers
1. The board: when `main` has VTX-011 as `done` (pull request #133), merge it in and set this task `in_progress`, here and in `orchestration/tasks/README.md`. #133 also edits VTX-011's handoff, and #134 (VTX-038) adds its board object where this one stands: both objects stay.
2. Push, pull request and CI: the coordinator's.
3. A reviewer agent's verdict on the exact head, then the formal review.
4. After #134 merges: `tests/conformance/` calls issues #123 and #127 open in several places, and VTX-038 settles them. Those words change then, and three negative fixtures at depth 128 are added. `docs/handoffs/VTX-038-spec-questions.md` has the list. Nothing of it is in this revision.

## Owner approval if applicable
None is needed: no language rule, accepted decision or governance file changes.
