# Engineering handoff

Task ID: VTX-060
Primary: Claude (Claude Code; the infrastructure session)
Reviewer: none yet. A Claude reviewer agent is proposed, which is a same-vendor agent review, and ChatGPT.
Branch: `fix/VTX-060-clean-means-clean`
Base SHA: `63341a780f8e47df16ed7ac88a6fec2f352561f8`, the head of pull request #143 (VTX-056). `main` at `8f05549`, which is #143 squashed and has the same tree, is merged in
Head SHA: the coordinator is told it; a file cannot name the commit that holds it.
Commits:
- `f664350`: the tests, failing; `7548c09`: a correction of their stand-in for Git, whose note of one question took the place of another's;
- `c0cb1a5`: the two scripts;
- `1cec361`: the tests ask each script in a checkout of its own, and of a file in conflict: two planted defects in `checks.sh` had survived;
- `8eb11b4`, `2693020`: the user's own ignore list and `core.fileMode`, which the coordinator found on reading `1cec361`, the rows first;
- `8d0b066`: the merge of `main`;
- then this file and the board entry.
Status: ready for review. VTX-056 has merged. The board has this task as blocked until VTX-056 is done there as well, since `check_board.py` takes no task as in progress before what it depends on is done.

## Scope and acceptance criteria
VTX-060's entry in `orchestration/tasks/board.json`: R056-9 and R056-10 from the review of pull request #143.

| Part | Shown by |
| --- | --- |
| 1. R056-9, a change that Git is told not to show | `tools/cli/tests/recipe/clean.rs`, with the real Git; three rows and one environment in `release_recipe.rs`, one row in `recipe/identity.rs` |
| 2. R056-10, the four defects | `checks_goes_on_after_any_other_check_has_failed` in `recipe/identity.rs`; the stand-in for Git in `recipe/mod.rs` |

## Specification and ADR references
ADR-0015, condition 2: the official command is what the recipe says it is. ADR-0011, X3, for `checks.sh`: see the review notes.

## Implementation and files changed
- **`release-build.sh`, `checks.sh`**: a function `changes` in each asks for `git status` with the settings that could hide a change given on the command line, which comes before every configuration file. Then each asks for `git ls-files -v`, and counts the files whose letter is not H, or M for one in conflict.
- **What they print**: `<revision>` alone, or `<revision> with 1 uncommitted or untracked file(s) and 1 file(s) that git is told not to look at: NOT the revision alone`, with the half that applies. The words for uncommitted files are as before.
- **Where Git fails** at the second question, both refuse as at the others.
- **Tests**: `recipe/clean.rs` is new (195 lines). `recipe/mod.rs` has 405 lines, `recipe/identity.rs` 223, `release_recipe.rs` 504. They are one test binary as before.

## Decisions (accepted vs proposed)
Mine, for the review to accept or not:
- **Say it, and do not refuse.** The recipe builds with uncommitted files today and says so, and a marked file is no worse than those. A refusal would also shut out a sparse checkout, where the marks are right.
- **A file that a sparse checkout leaves out is counted**, though nothing in it is changed. It is missing from what is built, and a build can succeed without it: Cargo finds build scripts, tests and binaries by their names. The same file deleted by hand is counted as uncommitted. `candidate.py` refuses it as well.
- **A marked file is counted without looking whether it is changed.** Git does not look, and a comparison of its own would be a second `git status` in shell.
- **The same lines in both scripts.** A shared file would be a new one beside them, outside the task's paths. Each case of `clean.rs` runs both scripts, each in a checkout of its own, and requires the same words.
- **The user's own ignore list does not count, the checkout's do.** What `.gitignore` and `.git/info/exclude` cover is not named. The user's list (`core.excludesFile`, or `~/.config/git/ignore` without a setting) is for every repository, and may hold a name that Cargo finds here, such as `build.rs`.
- **A changed mode is a change.** On a file system without the executable bit, where Git sets `core.fileMode=false` itself, every build will be called not the revision alone, and `candidate.py` will refuse it. That errs to the safe side, and a release is not made there.

**Settings looked at**, each tried with Git 2.53.0 and a real change:

| Setting | What it hides | Here |
| --- | --- | --- |
| `status.showUntrackedFiles=no` | an added file, also in a submodule | closed |
| `core.excludesFile`, and `~/.config/git/ignore` without it | an added file that the user's list names | closed |
| `core.fileMode=false` | an executable bit lost or got | closed |
| `core.trustctime=false` | a file written anew with its old length and time, which is the case of issue #137 | closed |
| `core.checkStat=minimal` | the same, and another file put in its place | closed |
| `core.ignoreCase=true` | an added file whose name differs from a tracked one by a capital | closed |
| `core.fsmonitor` | whatever the monitor does not name | closed |
| `diff.ignoreSubmodules`, `submodule.<name>.ignore` | a change in a submodule; the repository has none | closed |
| `core.ignoreStat=true` | it marks the files at checkout | the marks are counted |
| `core.symlinks=false` | a link that became a file; the repository has no link | left |
| `status.relativePaths`, `.short`, `.branch`, `.submoduleSummary`, `.renames`, `color.status`, `core.quotePath`, `core.untrackedCache`, `core.autocrlf=input`, `core.eol`, `core.safecrlf` | nothing | left |

## Exact test commands and observed results
Run through `orchestration/capped` with two jobs and two test threads.

**Before the fix**, at `f664350`, `cargo test -p vertex-cli --test release_recipe`: 20 passed, 7 failed. In `clean.rs` all eleven hidden changes gave the revision without a word after it, in both scripts. Each of those cases first requires that a plain `git status --porcelain` prints nothing, so that none passes where Git hides nothing. The other five failures are the stand-in for Git, which now wants to be asked for every change and for the marks.

**With it**, at `c0cb1a5`: 27 of 27, six times in a row. The new lines of both scripts were also run by hand in `dash`, `bash`, `bash --posix` and `busybox sh` on a clone of this repository, with the same words in all four.

**The user's list and the mode**: at `8eb11b4` the four new cases gave the revision alone in both scripts, and everything else passed. At `2693020`, 27 of 27.

**What `candidate.py` makes of the line**, tried with the new words: `recipe.py` reads the line as before, and `_taken()` refuses it, since it takes the revision alone and nothing else. Its own tests use the words for uncommitted files, which have not changed.

**Planted defects**, `orchestration/mutate.py --tests "-p vertex-cli --test release_recipe"` at `8d0b066`, all of them scripts that parse:
- 59 in the lines changed here, or for R056-10: each setting taken out of each script, `-uno` added, the files listed without their marks, each kind of mark missed or counted wrongly, a failure of Git let through, the caller's variables let in, each part of the words lost or said of every checkout, a later pass that forgets an earlier failure, and three checks taken out of `checks.sh`, one at a time;
- the 121 of VTX-056 whose lines are still there, since the stand-in for Git changed. Of its four others, three are anchored anew among the 59, and the fourth changed a count that is no longer made that way.

They ran as two lists of 90 in two scratch worktrees: `90 caught, 0 survived, 0 not applying or not compiling, of 90`, twice. No run hit a limit. An earlier run, stopped for that, had two survivors in `checks.sh`: without `core.fsmonitor=false`, since the recipe had asked before it in the same checkout, and a file in conflict counted more than once. `1cec361` closes both.

**`orchestration/checks.sh`** is run in full once, in a fresh worktree of the commit that holds this file. So its result cannot stand here: the coordinator is told it, for the pull request.

## Skipped tests and why
- **CI**: not run by this session.
- **Another Git than 2.53.0**: not tried. Where another version does not hide what a case hides, that case fails in its set-up and not silently.

## Correctness/security review notes
- **ADR-0011's X3**: nothing is taken out of `checks.sh`, no step moves, and what failed still fails. More is said of the checkout, and one more failure of Git is a failure of the script. So by my reading it is no weakening and needs no amendment. The reviewer's verdict has to say which it is.
- **No defence against somebody who wants to hide a change**: that was not asked for, and the next section says how it could still be done.

## Known limitations and outstanding questions
- **What the checkout's own rules ignore is not counted**: the repository's `.gitignore`, `.git/info/exclude`, and an added `.gitignore` that names itself. Tools keep their state in a checkout under such rules, and counting it would call every checkout changed in which one has run. It leaves a gap: with a rule for it there, an added `build.rs` steers the recipe and is not named. In `checks.sh` the test of the sources has a rule against build scripts, and `check_before_cargo.sh` looks for Cargo configurations and toolchain files on the disk, not in Git.
- **A filter of the user's own** (`core.attributesFile` with `filter.<name>.clean`) can make a changed file look unchanged. Tried, and left: it needs a filter written for a file of this repository.
- **A change of the same length, with its old time, in the same second** as the file was checked out is not seen by Git, whatever its settings: tried 12 times here, and seen in none. The recipe removes what an earlier build left, so the file is at least compiled as it is.

## Review findings and resolution
| Finding | Resolution |
| --- | --- |
| R056-9 (P3): the revision is named alone although Git hides a change | Fixed in `c0cb1a5`; `recipe/clean.rs` |
| The coordinator's two on `1cec361`: the user's own ignore list, and `core.fileMode` | Fixed in `2693020`; four rows in `recipe/clean.rs` |
| R056-10 (P4): four defects that no test notices | `f664350`. One failure amid passes, the whole list of the checks in order, and the arguments of `git status` in the stand-in. The four are among the planted defects above |

R056-11 is VTX-055's.

## Next ready tasks and blockers
When the board has VTX-056 as done, this entry goes from blocked to in progress.

## Owner approval if applicable
None needed: no change of the language, of an accepted decision or of governance.
