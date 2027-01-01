# Engineering handoff

Task ID: VTX-060
Primary: Claude (Claude Code; the infrastructure session)
Reviewer: a Claude reviewer agent, a same-vendor agent review, approved `f26a92bbdbfd170e45791dcdfe4356bcad0bdd56` with five suggestions (R060-1 to R060-5), and the coordinator asked for one more round on them. It requested changes at `dad6748db14f28b86f023957262a444860d710a4` for one finding, R060-6, with three smaller ones (R060-7 to R060-9). Nobody has reviewed what came after that when this is written.
Branch: `fix/VTX-060-clean-means-clean`
Base SHA: `63341a780f8e47df16ed7ac88a6fec2f352561f8`, the head of pull request #143 (VTX-056). `main` at `8f05549`, which is #143 squashed and has the same tree, is merged in
Head SHA: the coordinator is told it; a file cannot name the commit that holds it.
Commits:
- `f664350`: the tests, failing; `7548c09`: a correction of their stand-in for Git, whose note of one question took the place of another's;
- `c0cb1a5`: the two scripts;
- `1cec361`: the tests ask each script in a checkout of its own, and of a file in conflict: two planted defects in `checks.sh` had survived;
- `8eb11b4`, `2693020`: the user's own ignore list and `core.fileMode`, which the coordinator found on reading `1cec361`, the rows first;
- `8d0b066`: the merge of `main`; `f26a92b`: this file and the board entry, as first reviewed;
- `e59ab06`, `0dfd81e`: R060-1, R060-2, R060-3 and R060-5, the tests first; `afe20cf`, `8c36a05`: three more rows; `dad6748`: this file and the board entry, as reviewed the second time;
- `2d629a6`, `348a5f7`, `e6e0ae1`: R060-6, R060-8 and R060-9, the tests first; `592d40e`: this file;
- `bdb9551`, `6e37413`: with a Git before 2.41 the recipe builds, the test first, as the coordinator asked before the third review; `317b9f0`: one more word in a test;
- then this file and the board entry.
Status: ready for review. VTX-056 has merged. The board has this task as blocked until VTX-056 is done there as well, since `check_board.py` takes no task as in progress before what it depends on is done.

## Scope and acceptance criteria
VTX-060's entry in `orchestration/tasks/board.json`: R056-9 and R056-10 from the review of pull request #143.

| Part | Shown by |
| --- | --- |
| 1. R056-9, a change that Git is told not to show, and R060-1 to R060-3 | `tools/cli/tests/recipe/clean.rs`, with the real Git; rows of `release_recipe.rs` and `recipe/identity.rs` for a Git that fails and for a stop |
| 2. R056-10, the four defects | `checks_goes_on_after_any_other_check_has_failed` in `recipe/identity.rs`; the stand-in for Git in `recipe/mod.rs` |

## Specification and ADR references
ADR-0015, condition 2: the official command is what the recipe says it is. ADR-0011, X3, for `checks.sh`: see the review notes.

## Implementation and files changed
- **`release-build.sh`, `changes()`**: asks `git status` in a repository made for the question, in a temporary directory: a `HEAD` with this commit, the objects of this checkout, and an index made of the names that this checkout tracks (`git ls-files -s`), without the times and marks it keeps of them. So Git reads every file. That repository has no settings, no attributes and no replaced commits, and Git is given no `HOME` and told to leave out the machine's settings and attributes. The `.gitattributes` files in the checkout are left out by `--attr-source`, which names the tree without files (R060-6).
- **Of the checkout's own** the question takes over one list, `.git/info/exclude`.
- **With a Git before 2.41**, as Debian 12 (2.39) and Ubuntu 22.04 (2.34) have it, the recipe builds as it does on `main`, and says `<revision>, NOT known to be the revision alone: only git 2.41 or newer can tell what is changed here`. `checks.sh` shows the same and does not fail by it. `candidate.py` takes the bare revision only, so no candidate comes from such a machine.
- **`release-build.sh --revision`** is new: it prints the line of the revision, and builds nothing.
- **`checks.sh`** asks the recipe for that line, and no longer asks Git itself. Its function `git`, its look at the top level and its own count are gone. Where the recipe cannot tell, `checks.sh` prints `FAIL  revision` with the recipe's reason and gives status 1, as before. What Git warns of stands above the revision (R060-8).
- **What they print**: `<revision>` alone, or `<revision> with 2 uncommitted or untracked file(s): NOT the revision alone`, the words that were there before this task. Every file of an added directory is counted (R060-5).
- **Temporary directories**: where none can be made, both scripts refuse and say so. Both remove theirs when they are stopped by HUP, INT or TERM; `checks.sh` left its log there in `dash`.
- **Tests**: `recipe/clean.rs` is new (345 lines). `recipe/mod.rs` has 426 lines, `recipe/identity.rs` 307, `recipe/scripts.rs` 258, `release_recipe.rs` 568. They are one test binary as before. `TMPDIR` is now a directory of the case, and every run of a script has to leave it empty.

Against `main` the two scripts together have 32 lines more.

## Decisions (accepted vs proposed)
Mine, for the review to accept or not:
- **A repository of its own, and not the settings closed one by one.** The coordinator proposed a fresh index in this checkout's repository. That holds for times and marks, but every setting that can hide a change would still have to be named, and `.git/info/attributes` cannot be turned off at all. In a repository of its own none of them is there, those not thought of included.
- **`--attr-source`, and not the variable `GIT_ATTR_SOURCE`.** Git has both since 2.41. An older one passes over a variable in silence, and refuses an option that it does not know with status 129.
- **An older Git is found by asking it for the option**, and not by its version number. Only status 129 counts: whatever else goes wrong is the refusal that it was. Such a Git is not asked for changes at all, since a list that may be short would look like an answer.
- **The files are compared byte for byte**, also where the revision itself has attributes. The two `.gitattributes` of today only turn conversion off, so nothing changes for them. If one with `eol=crlf` or a filter is ever committed, a checkout in which Git has converted a file will be called changed, since what is built is then not what the commit holds. Whoever commits such a file has to change this with it.
- **The names come from this checkout's index, and not from the commit.** With the commit's names, a file that is staged although an ignore rule covers it would no longer be told of, which a plain `git status` does.
- **One place.** `checks.sh` asks the recipe, so there is one way to ask and one to test. By itself the recipe's `--revision` starts nothing but Git.
- **Say it, and do not refuse.** The recipe builds with uncommitted files today and says so. A refusal would also shut out a sparse checkout.
- **A marked file counts where it is changed**, and not for its mark. Git now reads it, so nothing has to be guessed. `candidate.py` still refuses it for the mark alone.
- **A file that a sparse checkout leaves out is counted**, as one deleted by hand is. It is missing from what is built, and a build can succeed without it: Cargo finds build scripts, tests and binaries by their names.
- **The user's own ignore list does not count, the checkout's do.** The user's is for every repository, and may hold a name that Cargo finds here, such as `build.rs`.
- **A changed mode is a change.** On a file system without the executable bit every build will be called not the revision alone, and `candidate.py` will refuse it. Tried with every file made executable and `core.fileMode=false`, which is what Git makes of such a place; not on such a file system. It errs to the safe side, and a release is not made there.

**What can hide a change from a plain `git status`**, each tried with Git 2.53.0 and a real change, and told of now:
- settings: `status.showUntrackedFiles`, `core.excludesFile` and `~/.config/git/ignore`, `core.fileMode`, `core.trustctime`, `core.checkStat`, `core.ignoreCase`, `core.fsmonitor`, `diff.ignoreSubmodules`, `submodule.<name>.ignore` in the settings and in `.gitmodules`;
- what Git makes of a file: `core.autocrlf` as `input` and as `true`, and `* text=auto` or a filter in the attributes of the user or in `.git/info/attributes`; `text=auto`, `ident`, `working-tree-encoding` and a filter in a `.gitattributes`, at the top or below, that the checkout ignores, and `text=auto` in one that the revision has;
- a commit replaced by `git replace`; both marks, alone and together; a file of the same length with its old time.

## Exact test commands and observed results
Run through `orchestration/capped` with two jobs and two test threads.

**Before the fix**, at `f664350`, `cargo test -p vertex-cli --test release_recipe`: 20 passed, 7 failed. In `clean.rs` all eleven hidden changes gave the revision without a word after it, in both scripts. Each of those cases first requires that a plain `git status --porcelain` prints nothing, so that none passes where Git hides nothing. The other five failures are the stand-in for Git, which now wants to be asked for every change and for the marks.

**With it**, at `c0cb1a5` and at `2693020`: 27 of 27.

**R060-1 to R060-3**, the cases of `e59ab06` asked by `--revision` over the way of asking of `f26a92b`:
- line ends by `core.autocrlf` as `input` and as `true`, by `* text=auto` in three places, a filter, and a replaced commit: the revision alone, in all seven;
- a staged, a deleted and a doubly marked file: told of already. Only the tests were missing, as the review says;
- all that `f26a92b` had closed stayed closed.

At `0dfd81e` all 32 tests pass.

**R060-6 to R060-9**, at `2d629a6`, before the fix: 31 passed, 3 failed.
- An ignored `.gitattributes`, sixteen cases: four attributes, at the top and in a directory, before and after `git add`. Twelve gave the revision alone. Only the filter was told of, since the repository made for the question knows none.
- Attributes that the revision itself has (`e6e0ae1`, tried with the script of `dad6748`): the revision alone as well, which goes a little further than the finding.
- The stand-in for an older Git built without a word, and `checks.sh` dropped the warning.
- HUP, INT and TERM in both scripts passed at once: only the tests were missing.

At `e6e0ae1` all 34 pass. By hand on a clone of this repository, with its two `.gitattributes` and its eight files with carriage returns, in the four shells: clean is the revision alone; a source with CRLF under an ignored `* text=auto` is one file, staged or not; clean again afterwards.

**An older Git.** At `bdb9551`, before the change, it was refused: 33 passed, 2 failed. At `6e37413` all 35 pass. They also pass, 35 of 35 each, with three other Gits in the place of this machine's: 2.34.1, 2.39.5 and 2.43.0, the packages of Ubuntu 22.04, Debian 12 and Ubuntu 24.04, compared with the published SHA-256 and unpacked beside the repository. With the first two the option gives status 129, and `--revision` on a clone says the line above, with a change and without one. With 2.43.0 it says the revision alone, and one file after a change. The whole recipe with 2.39.5 gives the official executable, the same SHA-256, and that line; `_taken()` of `candidate.py`, given the line, refuses it. The tests in `recipe/clean.rs` ask the machine's Git whether it knows the option, and where it does not, they require that line in every case.

**By hand**, on a clone of this repository, in `dash`, `bash`, `bash --posix` and `busybox sh`, with the same words in all four: unchanged, changed and added files, the caller's own `GIT_DIR` and the like, a temporary directory with a space, a quote and a dollar in its name, and none at all. The checkout's own index keeps its bytes. HUP, INT and TERM to the whole process group while Git looked, in both scripts: 24 of 24 ended with a failure, named no revision and left nothing behind. Ten times `--revision` took 0.53 s. Also right, unchanged and changed, by the script itself: a linked worktree, a submodule, a Git directory elsewhere, a split index, `feature.manyFiles`, a clone that borrows its objects, a shallow partial clone, and a checkout of another user that is named in `safe.directory` (by Git's own switch for its tests; not named there, it is refused). With a sparse index Git prints a hint on standard error besides, and every file left out is counted.

**What `candidate.py` makes of the line**, tried at `c0cb1a5` with more words than there are now: `recipe.py` reads the line, and `_taken()` takes the revision alone and refuses everything else. Its own tests use the words that are printed now.

**Planted defects**, `orchestration/mutate.py --tests "-p vertex-cli --test release_recipe"` at `afe20cf`, all of them scripts that parse, in a process space of their own:
- 44 in the lines of this round: Git asked with the settings or variables of the user, the caller or the machine; asked in this checkout's repository, with and without a new index; each argument of `git status` taken out; the names of the commit in place of the checkout's; each failure let through; changes counted wrongly or left out by kind; the temporary directory left behind; `--revision` that builds, or takes more words; and the last lines of `checks.sh`;
- the 120 older ones whose lines are still there.

163 of the 164 were caught, and no run hit a limit. The one that survived let a Git pass that fails where it says where its objects are. It fails at the next question too in the test, which was seen in its place. `8c36a05` lets each of the two fail alone: that defect, and the same for the other question, were planted again there, and both were caught.

The lines that came after `dad6748`, at `6e37413`, in the same way:
- 14 for an older Git: another status taken for its answer, or any; every Git taken for an old one, or none; the bare revision, or "0 files", named with it; the changes asked for all the same; the build refused; the question not about the option, its status lost, its answer shown, or the caller's variables with it;
- 14 for the attributes, the stops and the warning: the option left out, given as the variable, with the commit's own attributes, with the id of a tree that is not there, or dropped when Git refuses it; each of the three signals not trapped, in each script; the warning dropped, not set in, or after the revision;
- 25 older ones in the lines around them.

50 of the 53 were caught, and no run hit a limit. The three others:
- the question about the option with the caller's variables: a missing test, one word, in `317b9f0`. Planted again there, it was caught;
- the id of a tree that is not there: no difference. Git then finds no attributes either, as `git check-attr` shows with 2.53.0. The id in the script is that of the tree without files, which Git knows without an object;
- asked again without the option when Git refuses it: no difference since `6e37413`. Only a Git that knows the option is asked for changes, and it fails a second time at the same question.

Before `f26a92b`, 180 of 180 were caught at `8d0b066`. 60 of them changed lines that are gone.

**`orchestration/checks.sh`** is run in full once, in a fresh worktree of the commit that holds this file. So its result cannot stand here: the coordinator is told it, for the pull request.

## Skipped tests and why
- **CI**: not run by this session.
- **Another Git than the four named above**: not tried. Where another version does not hide what a case hides, that case fails in its set-up and not silently.

## Correctness/security review notes
- **ADR-0011's X3**: no check is taken out of `checks.sh` and no step moves, and what failed still fails. Its last lines ask the recipe and no longer Git, and the recipe refuses in every case in which they refused. More changes are told of than before. One thing is told of less than at `f26a92b`, and was never on `main`: a marked file that is not changed. So by my reading it is no weakening and needs no amendment, and the reviewer's verdict on `dad6748` says the same. What came after it only tells of more.
- **No defence against somebody who wants to hide a change**: that was not asked for, and the next section says how it could still be done.

## Known limitations and outstanding questions
- **What the checkout's own rules ignore is not counted**: the repository's `.gitignore`, `.git/info/exclude`, and an added `.gitignore` that names itself. Tools keep their state in a checkout under such rules, and counting it would call every checkout changed in which one has run. It leaves a gap: with a rule for it there, an added `build.rs` steers the recipe and is not named. A user's `init.templateDir` can put such a rule into every clone. In `checks.sh` the test of the sources has a rule against build scripts, and `check_before_cargo.sh` looks for Cargo configurations and toolchain files on the disk, not in Git.
- **R060-7, a `TMPDIR` inside the checkout that no rule ignores**: the recipe then counts its own temporary files, four, and calls a clean checkout changed. It stays: it errs to the safe side, and in `target/` all is well.
- **R060-8, an added file in a directory that may not be listed**: Git warns ("could not open directory") and gives status 0, so the revision is named alone. Both scripts show the warning now. It is no refusal, because Git also prints harmless hints there, as for a sparse index.
- **R060-4, a refusal that comes late and names no file**: no change here. Part 2 of VTX-036 refuses such a file by its name before the build, as the coordinator reports.
- **`candidate.py`, `_commit()`**, still asks Git in this checkout, with its settings and replaced commits. What it misses there the recipe's line tells it, after the build.
- **A recipe killed by SIGKILL** leaves the temporary directory behind: two lists of the tracked names, and no source.

## Review findings and resolution
| Finding | Resolution |
| --- | --- |
| R056-9 (P3): the revision is named alone although Git hides a change | Fixed in `c0cb1a5`; `recipe/clean.rs` |
| The coordinator's two on `1cec361`: the user's own ignore list, and `core.fileMode` | Fixed in `2693020`; four rows in `recipe/clean.rs` |
| R056-10 (P4): four defects that no test notices | `f664350`. One failure amid passes, the whole list of the checks in order, and the arguments of `git status` in the stand-in. The four were among the planted defects of that round |
| R060-1 (P3): line ends and attributes hide a changed file | Fixed in `0dfd81e`; `a_change_is_told_whatever_git_makes_of_the_file` |
| R060-2 (P3): a replaced commit is named alone | Fixed in `0dfd81e`; the last case of the same test |
| R060-3 (P4): no test for a staged, a deleted and a doubly marked file | `e59ab06`, and the clean checkout with a space in a name |
| R060-4 (P4): `candidate.py` refuses late, without the file's name | Part 2 of VTX-036 |
| R060-5 (P4): an added directory counts as one file | Fixed in `0dfd81e`; `a_change_that_git_shows_is_told` |
| R060-6 (P2): a `.gitattributes` in the checkout hides a changed file | Fixed in `348a5f7`; `a_change_is_told_whatever_attributes_lie_in_the_checkout`, and one more case in `e6e0ae1`. With a Git that cannot leave them out: `6e37413`, `an_older_git_hinders_no_build_and_no_check_and_vouches_for_nothing` |
| R060-7 (P4): a clean checkout is called changed when `TMPDIR` lies in it | Not changed; see the limitations |
| R060-8 (P4): `checks.sh` drops what Git warns of | Fixed in `348a5f7`; `checks_shows_what_git_warns_of_beside_the_revision`. That the file itself is not told of: see the limitations |
| R060-9 (P4): the tests stop the scripts with TERM only | `2d629a6`; `a_stop_leaves_nothing_behind_and_names_no_revision` |

R056-11 is VTX-055's.

## Next ready tasks and blockers
When the board has VTX-056 as done, this entry goes from blocked to in progress.

## Owner approval if applicable
None needed: no change of the language, of an accepted decision or of governance.
