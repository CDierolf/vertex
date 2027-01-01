# Engineering handoff

Task ID: VTX-055
Primary: Claude (Claude Code; the developer experience session)
Reviewer: a Claude reviewer agent, a same-vendor agent review: approved `4192d9a9cf5444a927c2e810272a6858c68a98ba` and `45b174148a55c943d5775224b9f1bdc4c89c4451`, both with suggestions. Three tests are that agent's own text (R055-1, below), so another reviewer agent looks at the final head. That review and ChatGPT's formal one are still to come when this is written
Branch: `test/VTX-055-guide-in-ci`
Base SHA: `26d8c17fc6a0c37a86873a94085ce26e0de4dcc5`, the head of #142; `main` at `3e12c7a` (#142) has the same tree and is merged in, and so is `main` at `8f05549` (#143)
Head SHA: the coordinator is told it; a file cannot name the commit that holds it.
Status: all suggestions are taken and `main` with #143 is merged in. Ready for the review of the final head.

## Scope and acceptance criteria
`docs/guide/language-v0.1.md` shows seven programs with what they print. `orchestration/checks.sh` and CI now run them with the official command, so a message that changes fails the check until the guide is changed too. Before CI may run the script, the reviews of #142 asked for this:

| Asked | Done | Shown by, in `docs/guide/test_check_examples.py` |
| --- | --- | --- |
| R051-11: a program that was stopped or not built fails, whatever the page shows | The reason is no longer a part of the output that is compared. It fails the example by itself | `test_a_program_that_was_not_built_…`, `…_that_does_not_end_…`, `…_that_prints_too_much_fails_whatever_the_page_shows` |
| R051-12: text of the page is printed as escapes only, and begins no line | Every line of the page or of a program is printed as Python writes a string: in quotation marks, in ASCII | `test_text_of_the_page_stays_text`: 18 texts in 8 places |
| R051-13: the number of examples is given | A third argument, 7 for the guide. Another number is refused before anything runs | `test_the_page_has_the_number_of_examples_it_should_have` |
| R051-14: tests for the rule on names, standard error, the status after a signal, and `echo $?` | 17 more refused commands, and two tests | `test_no_other_command_runs`, `test_standard_error_is_read`, `test_the_status_of_a_program` |
| R051-17: output is read up to a fixed size | 65,536 bytes for each command; then the program is stopped and the example fails | `test_a_program_that_prints_too_much_…` |
| R051-19, R051-20 | Corrected in `docs/handoffs/VTX-051-first-hour.md` | |

**R051-12 goes further than the finding.** GitHub's runner does not only take a line that begins with `::`. By its source (`src/Runner.Common/ActionCommand.cs`, read on 2026-12-31), it leaves out blanks at the start first, so the lines of a printed difference that begin with a space would have been commands. It also takes `##[` anywhere in a line. So each line begins with a quotation mark after its sign, and `##[` is printed as `#\x23[`. This was read and not tried in CI.

## Specification and ADR references
Section 6.2 of the specification: the wording of messages is not normative. The guide's check does not make it so. It holds the guide to what the compiler says, and not the other way round.

## Implementation and files changed
- `docs/guide/check_examples.py`, and its tests in `docs/guide/test_check_examples.py`. The stand-in for `vertex` in the tests now makes a shell script of the program on the page, so each test shows what its program does.
- `orchestration/checks.sh`: two checks after the conformance, which take the file that the recipe built.
- `.github/workflows/ci.yml`: one step, "Examples of the guide", after "Conformance", in a commit of its own.
- `.claude/skills/vertex-checks/SKILL.md`: its table has a row for each of the 19 checks of `orchestration/checks.sh` now, in the same order. New are these two checks, the test of the release package (VTX-036) and the test of the mutation tool (VTX-056). It also says that "before cargo" asks for Git's top level, and where `checks.sh` stops.
- `docs/handoffs/VTX-051-first-hour.md`, the board entry with its row, and this file.

Three things that nobody had asked for came out of the tests:
- A session that compiles two programs is refused. The script wrote the program under the first name and ran on.
- Bytes that are not UTF-8 no longer become U+FFFD, which a page could show.
- A program has nothing to read on standard input. That was so, and is now tested.

## Decisions (accepted vs proposed)
None.

## Exact test commands and observed results
Everything that was built ran through `orchestration/capped`, with two build jobs and two test threads.

**`orchestration/checks.sh` on `c1abd3574c48b3d255a13b9fb1244a9c8988f3dc`**, a clean tree with `main` at `8f05549` merged in: 19 of 19 checks pass. The reviewer ran it on `45b1741`, which differs from that in this file only, with the same result. It has not run since; what came after is in the next paragraph. Before the merge, 18 of 18 passed on `67cb172`, and for the reviewer on `4192d9a`.

- Conformance: 491 of 491 fixtures, and apart from them 17 of 17 sources with two errors.
- The official command: SHA-256 `4011832975287717d0622b8466565e200a72170069cce1f1c83e897e6490c622`, as on `main`.
- "test of the guide's check": 22 tests then, in 7 seconds. "examples of the guide": `7 of 7 examples print what language-v0.1.md shows`.

**On `4dcdf16a7aa77335e18f2aae5fcad012601b59ff`**, which changes the script's tests and one row of the skill's table, and not the script: its 24 tests pass, the guide's examples are 7 of 7 with the same official command, and `check_harness.py` passes. The commit after it changes this file only.

**The step in CI**, its two lines taken out of `ci.yml` and run by `bash -e`: the same results.

**Tests first.**

- R051-13: the tests of `ef84ae9` on the script of `26d8c17`: 6 of 10 fail.
- The others: the tests of `4192d9a` on the script of `ef84ae9`, which has the number and nothing else: 6 of 17 fail, in 94 places. The tests for R051-14 pass there, as they should: the script was right and only unguarded.
- R055-2: its two tests on the script of `4192d9a`: both fail, in 4 places. The three tests for R055-1 pass there, for the same reason.

**With the official command**, on copies of the guide:

- one word of a message changed: that example fails, `6 of 7`, status 1, and the two lines that differ are printed;
- a program with `while true { }` whose page shows `(stopped after 20 seconds)`, as in R051-11: it fails, status 1;
- 6 or 8 in the place of 7: refused, status 2;
- a recursion without an end, as in R055-2: it fails, `./a: ended by signal 11`, and passes when the page shows `echo $?` and 139 after it.

**Planted defects**, in the script of `659cf7c`, which is the final one, with the tests of `4dcdf16`: 64 single changes, each in a copy. 61 were noticed. They hold the ones that the review of `811ad66` describes, the seven of R055-1 and the five of R055-4. The three others:

- without the test whether `VERTEX` may be executed, starting it fails, with status 2 as well;
- a time limit of 10 seconds instead of 20, and a limit of 4,096 bytes instead of 65,536. Both values are choices, and the tests set their own.

Before that, on `d07928d`, 37 of 45 were noticed. Three of the eight others came from the number of examples, which now catches an open last block and a page without examples as well. So the tests for fences give the number that would let a dropped example pass, and a condition that had become superfluous is gone. Two showed what was missing: a test of standard input, and the rule of one program in a session. On `e79e5f6` it was 42 of 45, without a wrong example among right ones in the list; the reviewer found that gap.

## Skipped tests and why
- **No second computation.** For the guide's seven sessions the script works out no answer of its own: it compares what the official command and its programs print with the page. The compiler is as it was.
- **The step in CI has not run yet** when this is written. Its two commands were run here as they stand in the file, by `bash -e`.
- **Python 3.12**, which the runner has by default, was not tried by the author. The reviewer ran both commands of the step with 3.12.14, on `4192d9a`: they pass. Here it was 3.13.7, and 3.14.4 for the 17 tests of that time.

## Correctness/security review notes
- **A change to a Markdown page cannot run a command in CI.** No shell runs, four forms of a command are accepted, and the whole page is read and accepted before the first one starts. What remains trusted is the compiler, and the programs that it builds: a v0.1 program can only calculate.
- **This guards against the page, and not against a change of the script, its tests or the workflow.** Such a change runs in CI as any other code of a pull request does, with a token that can only read.

## Known limitations and outstanding questions
- An eighth example that is not in a fence, such as one indented by four spaces or in `<pre>`, is still not seen. The seven cannot become that unnoticed, since their number would change.
- Whoever adds an example to the guide changes the number in `orchestration/checks.sh` and in `.github/workflows/ci.yml`.
- VTX-052 changes the message in line 3:5 of `broken.vtx`. From now on, its change has to bring the guide's line with it, or this check fails.

## Review findings and resolution
The review of `4192d9a`: approved, nothing blocks. The coordinator asked for all three suggestions before the merge. The review of `45b1741`: approved, with R055-4 and R055-5, which are in as well.

| Finding | Resolution |
| --- | --- |
| R055-1: no test had a wrong example among right ones, so a script that runs only the first one passed them all; an inexact comparison and a shared directory went unnoticed as well | Three tests. Each of the seven defects fails at least one. **They are the reviewer's text, word for word:** `test_one_wrong_example_among_right_ones_fails`, `test_what_is_printed_has_to_be_shown_exactly` and `test_an_example_does_not_see_the_files_of_another` |
| R055-2: a program that crashes passed when the page did not ask for its status | A command that a signal ended fails its example, unless the next command is `echo $?`. The script goes by how the program ended, and not by the number: a program may return 143 by itself, and passes. The same holds for the compiler |
| R055-3: three checks were missing in the table of `.claude/skills/vertex-checks/SKILL.md` | The three rows are in, and the path is in the task's entry on the board |
| R055-4 (on `45b1741`): no test held the order of lines, signal 11, or a signal after output | Two tests, in the author's words. One tries signals 9, 11 and 15, each with and without output before it; the other every order of three lines. Each of the five defects fails one |
| R055-5 (on `45b1741`): the number of examples stood in a third place, the skill's table | The row says `COUNT` |
| R056-11, from the review of #143, which the coordinator gave to this task: the same table had no row for the test of the mutation tool, and did not say that "before cargo" asks for Git's top level, or that `checks.sh` stops when it fails | All three are in, as the scripts do it. No rule about review or merging has changed |

The findings of #142 that this change takes are in the first table.

## Next ready tasks and blockers
- `main` at `8f05549` (#143) is merged in. Only the two board files conflicted, and every entry of both sides is kept.
- On the board the task is `blocked` at this head: `check_board.py` lets no task be in progress while one that it depends on is not done, and on `main` at `8f05549` VTX-051 is not. #145 marks it done. With that merged, the entry becomes `in_progress` and its blocker goes.

## Owner approval if applicable
`GOVERNANCE.md` reserves "the repository's rulesets and workflow settings" to the owner. The coordinator, who gave this task, reads that as the settings on GitHub, and not as a step that runs a test. The step is a commit of its own, so that it can be looked at, or left out, by itself.
