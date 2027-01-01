# Engineering handoff

Task ID: VTX-056
Primary: Claude (Claude Code; the infrastructure session)
Reviewer: a Claude reviewer agent, a same-vendor agent review, and ChatGPT. The Claude reviewer agent asked for changes at `669991939695954f5f0b1d360bfccd47fd2083f1` (R056-1 to R056-5, below) and has not seen the changes when this is written; ChatGPT has not reviewed it.
Branch: `fix/VTX-056-own-checkout`
Base SHA: `48f9c8e5c798a33a5c114372dcf17ea50308c7e1`, the head of pull request #138 (VTX-050), with `main` at `76f0a2e` in it
Head SHA: the coordinator is told it; a file cannot name the commit that holds it.
Commits, each part's tests before its fix:
- `8f547de`, `2940494`: `mutate.py`; `f67dde4`: `checks.sh` and CI run its test;
- `515d4dd`, `ae2ce4a`: the recipe's tests in three files, then the richer checkout and the missing cases;
- `1749fd1`, `e7bae34`, `ebadd8e`: the root of the four check scripts, `--test FILE`, `CDPATH`;
- `8dc9ae5`, `806013b`: Git's variables;
- `6699919`: the board entry and this file, as first reviewed;
- `d40877a`, `d193724`, `ebfe98e`, `698bdf6`, `4d4670a`, `b10ff62`: R056-1 to R056-4, the tests first. At `4d4670a` one case of `test_mutate.py` expects a wrong name and fails; `b10ff62` corrects it. `0878482` changes the words of one message;
- then this file again, and the merge of `main` at `02402ec`, which is pull request #138 squashed and has the tree of the base.
Status: ready for the second review.

## Scope and acceptance criteria
VTX-056's entry in `orchestration/tasks/board.json`: what the reviews of pull request #138 left for a change of its own, and what shares the cause of R138-GPT-1. A script that read its root by `$(… && pwd)` lost a line break at the end of the name, and worked in the directory beside it.

| Part | Shown by |
| --- | --- |
| 1. `mutate.py` changes and puts back only the worktree it was started in | `orchestration/test_mutate.py` |
| 2. R138-1, R138-3 | `tools/cli/tests/recipe/checkout.rs`; the planted defects below |
| 3. The four check scripts and `--test FILE` | `tools/cli/tests/recipe/scripts.rs` |
| 4. R138-4, Git's variables | `the_check_before_cargo_asks_git_about_its_own_checkout`, with the real Git; the environment of each call of Git, in two tests |
| 5. R138-2, `CDPATH`, and the three ways | "Corrections to VTX-050's handoff", below; `cdpath_leads_no_script_elsewhere` |

## Specification and ADR references
None changes. ADR-0015, condition 2 (one documented recipe); ADR-0011's X3, whose checks before Cargo `check_before_cargo.sh` makes.

## Implementation and files changed
- **`orchestration/mutate.py`**: `git()` takes off the one line break that Git ends with and nothing else, and reads bytes, since Python's text mode makes a line break of a carriage return. Every call of Git gets `PATH`, `HOME` and `LC_ALL` alone, as in the shell scripts. It refuses to run where the worktree Git names does not hold the directory it was started in, and where `git ls-files -v` shows a file that Git is told not to look at.
- **`orchestration/test_mutate.py`**, new: the real script and the real Git in a scratch directory, with a stand-in for Cargo. It takes about a second. `checks.sh` runs it after "harness", and `.github/workflows/ci.yml` as one more step at the end of the job "Task board".
- **`checks.sh`, `check_before_cargo.sh`, `check_doctests.sh`, `check_sources_test.sh`**: the same lines in each. They go to the root first, by `cd -P`, and look at `$PWD`, so that the root's path does not pass through `$(…)`. A line break in it: status 2, and a line on standard error.
- **`release-build.sh`**: the root by `cd -P` too; `--test FILE` refuses a file whose path has a line break in it, and uses the path as it was given for the check, the digests and the tests; `CDPATH` is unset; `revision()` asks Git through `with_flags`, as the recipe already runs Cargo.
- **Git in `check_before_cargo.sh` and `checks.sh`**: a function `git` of the script, which starts the real one with `PATH`, `HOME` and `LC_ALL` alone.
- **The recipe's tests**: `release_recipe.rs` (459 lines), `recipe/mod.rs` (377, the stand-ins and the runs), `recipe/checkout.rs` (101) and `recipe/scripts.rs` (246). They are one test binary as before, so the recipe's list of silent test files stays as it is.
- The task's entry in `orchestration/tasks/board.json`, its row in `orchestration/tasks/README.md`, and this file.

## Decisions (accepted vs proposed)
Agreed with the coordinator: no shared shell file, since `tests/conformance` copies `release-build.sh` alone into its scratch trees; R138-2's corrections here and not in VTX-050's file; the step in `ci.yml`. This task's own, for the reviewer to question:
- **A few variables let through, and not a list taken out.** `git rev-parse --local-env-vars` gives Git's own list of the variables that name a repository. `GIT_LITERAL_PATHSPECS` is not in it, and hid two of the three things that `check_before_cargo.sh` looks for.
- **No `cd` for FILE, where the review proposes `cd -P`.** `cd -P` follows a link to a directory whose name ends in a line break, and `$(pwd)` then loses it: with `link` leading to `given<LF>`, `link/vertex` became `given/vertex` in `dash`, `bash --posix` and `busybox sh`. FILE's path is absolute at that point and serves as it is. Both are cases of `the_file_tested_is_the_one_checked_whatever_link_leads_to_it`.
- **`checks.sh` too.** R138-4 names the check and `revision()`. The last line of `checks.sh` names a revision by the same two commands, so it got the same function.
- **The check scripts refuse a line break**, though they would now work in such a place: `checks.sh` reads the recipe's output line by line, and the recipe refuses it as well.

## Exact test commands and observed results
Cargo and rustc 1.100.1; `CARGO_BUILD_JOBS=2`, `RUST_TEST_THREADS=2`; everything built ran through `orchestration/capped` or `orchestration/mutate.py`.

**1. `mutate.py`, reproduced.** At `8f547de`, with the script as it was: a repository `copy` with an uncommitted change, and beside it a clean scratch worktree whose name is `copy` and a line break, two of them, a space, a tab or a carriage return. In all five the neighbour's change was gone after the run. With `GIT_DIR` and `GIT_WORK_TREE` naming another worktree, the run worked in that one. At `2940494` both tests pass. Six defects planted by hand in the changed lines (everything at the ends taken off, every line break, none, text mode, the look left out or reversed): each fails.

**2. The recipe's tests.** The split moved lines and changed none but the module headers and imports (sorted lines compared). The checkout now has Cargo's locks, `incremental/`, the executable's `.d` file, `.rustc_info.json`, a source and the scripts, and the files that are there when Cargo starts are compared over the whole checkout. The stand-in for `rm` refuses every path that is not under the case's own directory, and since R056-2 every path with a `..` in it, and notes the call. So an `rm` that the recipe finds by `PATH` removes nothing else, whatever a defect makes of its paths. One called by its own path, as `/bin/rm`, gets past it. These tests pass on the recipe as it was, since nothing was wrong with it; the four defects that R138-1 and R138-3 name are each caught (`4 caught, 0 survived`, at `ae2ce4a`).

**3. The scripts.** At `1749fd1`, before the fix, 3 of 14 tests of `release_recipe.rs` fail. `check_before_cargo.sh` of `tree<LF>` gave status 0 for its neighbour. `--test given<LF>/vertex` checked that file, then tested `given/vertex`, and ended with status 0. With `CDPATH` set, `check_before_cargo.sh` ended with status 2. At `e7bae34` all 14 pass; that commit also gives the `CDPATH` test a temporary directory inside its case, because the stand-in for `rm` refused, rightly, to remove one outside it.

**4. Git's variables.** Measured with the real Git on a checkout that tracks a file under `target/`, a Cargo configuration and a toolchain file, for 14 variables one at a time, and `GIT_DIR` with `GIT_WORK_TREE`. Before: `GIT_DIR`, `GIT_INDEX_FILE` and the pair gave status 0 and three times `: 0`; `GIT_LITERAL_PATHSPECS` hid two of the three findings. These changed nothing: `GIT_WORK_TREE` alone, `GIT_COMMON_DIR`, `GIT_OBJECT_DIRECTORY`, `GIT_ALTERNATE_OBJECT_DIRECTORIES`, `GIT_PREFIX`, `GIT_CONFIG_PARAMETERS` with `core.worktree`, `GIT_GLOB_PATHSPECS`, `GIT_NOGLOB_PATHSPECS`, `GIT_ICASE_PATHSPECS`, `GIT_CEILING_DIRECTORIES` and `GIT_NAMESPACE`. After: status 1 and all three findings under every one. At `8dc9ae5` 3 of 16 tests fail; at `806013b` all pass.

**5. After the first review.** At `d40877a`, before the fixes:
- `mutate.py`, 3 of 5 tests fail. Started in a worktree inside another checkout with `GIT_WORK_TREE` naming that one, it discarded the lines written there during the run. With `GIT_INDEX_FILE` or `GIT_DIR` of a worktree whose index has the file assumed unchanged, with that in its own index, and with `core.ignoreStat` when the worktree was made, it discarded the uncommitted work in its own worktree. Work in a file marked `--skip-worktree` was not discarded, and not noticed either: it is refused too.
- `release_recipe.rs`, 2 of 19 fail: `beside/there/../orchestration/check_before_cargo.sh`, where `there` leads into `tree`, worked in `beside`; and `--test n/there/../vertex` tested `n/vertex`.
- The recipe with `rm -rf "$1" "$root/../../../victim-dots"`: no test of `checkout.rs` failed, and that directory outside the case was gone.

At `b10ff62` all 5 and all 19 pass.

**Planted defects of the first round**, `orchestration/mutate.py --tests "-p vertex-cli --test release_recipe"` at `ebadd8e`, all of them scripts that parse:
- in the lines changed here: `31 caught, 0 survived, 0 not applying or not compiling, of 31`;
- VTX-050's again, since its tests were moved: all 29 of its first list, and all 12 of its second, last time's survivor among them. Two of the 12 had to be anchored anew, because their text now occurs twice.

**Planted defects after the review**, all of them scripts that parse:
- in the five shell scripts at `4d4670a`, the 31 above on the lines as they are now, `cd` for `cd -P` in each of the five, two other ways to take FILE's path, and two removals by way of `..`: `40 caught, 0 survived, 0 not applying or not compiling, of 40`. The directory that the two removals name was still there;
- VTX-050's two lists and the four of R138-1 and R138-3 again, 43 different ones, at `b10ff62`: all caught. One had to be anchored anew;
- in `mutate.py`, 16 by hand against `test_mutate.py` at `b10ff62`: 15 caught. The survivor: Git without `LC_ALL`. It makes no difference, because nothing that `mutate.py` reads from Git is translated.

**`orchestration/checks.sh`** in a fresh scratch worktree of the head: in the report to the coordinator, which names the head.

## Skipped tests and why
- **A second computation from the specification**: none. Nothing here has a meaning that the specification gives. In its place, the official executable must stay the same bytes.
- **CI**: not run by this session. The new step has run here only, by its command.
- **Git older than the one here**: not tried.

## Correctness/security review notes
- `ci.yml` is part of what does the checking. The change is one step with one `run:` line, at the end of a job that holds no credentials by `persist-credentials: false`; no trigger, permission, action, runner or order changes.
- Git no longer gets `XDG_CONFIG_HOME`, `GIT_CONFIG_GLOBAL`, `GIT_CONFIG_COUNT` with its `GIT_CONFIG_KEY_<n>` and `GIT_CONFIG_VALUE_<n>`, or `SUDO_UID` in `check_before_cargo.sh`, `checks.sh`, `release-build.sh` and `mutate.py`. Where a user's settings are found only through these, Git can answer otherwise than in the caller's shell. Where another user's checkout is trusted only through these, it refuses: `GIT_CONFIG_COUNT` with `safe.directory` is a usual way to trust a container's checkout without a file. A refusal stops the check with status 2, and the recipe and `mutate.py` with status 1. Trust in `HOME`'s configuration counts as before.

## Known limitations and outstanding questions
**Corrections to VTX-050's handoff** (R138-2), by the sentences they correct:
- "Somebody who can write in `target/` can put one there in between; they can also write the sources." The second half holds only for a swap of `target` itself, which takes write access to the checkout. To swap the triple's directory or the profile's, write access to `target/` or to the triple's directory is enough.
- To "What the removal does not cover" belongs: a directory that is mounted, and not linked, at the removed one or inside it. Its files are removed, and then `rm` fails on the mount point and the recipe ends with status 1. This is the reviewer's finding; it was not run again here.
- "**`CDPATH` in the environment**": no longer so. It is unset, and the recipe works in its own checkout.
- "**A line break at the end of a path, elsewhere than here**": done by this task.

**The scripts work in the tree that `$0` leads to.** Of the three ways into a neighbour that the review of `48f9c8e` names, two are left: a link one level down in the neighbour to the other checkout's script itself; and the script found by `PATH`, as in `bash release-build.sh`, or read from standard input, from a directory one level down in the neighbour. In each the check, the removal and Cargo all work in that one tree. This is not counted as a defect. Since `cd -P`, a link to the other checkout's `orchestration/` leads to that other checkout, where the script lies, and so does `..` after a link (R056-4): `a_script_reached_through_a_symbolic_link_works_where_it_lies`. The root's line was tried by hand for each of these, in the three shells for the links and in one for the other two.

**Noticed, and left as it is**, since it is outside the five parts and the five findings:
- **`mutate.py` and `core.worktree`.** A worktree's own configuration can name the checkout around it (`extensions.worktreeConfig`, and `git config --worktree core.worktree`). `mutate.py` then works there, as in R056-1: tried, and a line written there during the run was gone. A worktree that lies elsewhere is refused. To compare the root with the nearest directory that holds a `.git` would refuse both.
- **A link whose own name ends in a line break.** `$(dirname "$0")` loses it: `end<LF>/release-build.sh`, with `end<LF>` leading to an `orchestration/`, works where `end` leads, if there is one. Tried in the three shells on the root's line.
- **`orchestration/release/candidate.py`** gives Git the caller's environment, with which it asks for the commit, for changes and for the flags. From reading it; not tried.
- **A comment in `release-build.sh`**, above `enter_root`, says that `check_before_cargo.sh` loses a line break at the end of a path. Since this task it refuses one.

## Review findings and resolution
R138-1, R138-2, R138-3 and R138-4 (the Claude reviewer agent's, pull request #138): resolved above, parts 2, 5, 2 and 4.

The Claude reviewer agent's on this change, at `6699919`, all five accepted by the coordinator:

| Finding | Resolution |
| --- | --- |
| R056-1 (P2): with `GIT_WORK_TREE`, `mutate.py` works in the checkout around its worktree | Fixed in `d193724`, as proposed. `test_no_variable_leads_it_to_the_checkout_around_the_scratch_copy`; the refusal is now tested by `core.worktree` |
| R056-2 (P3): a path with `..` gets past the stand-in for `rm` | Fixed in `698bdf6`, and the sentence limited to an `rm` found by `PATH`, here, in `recipe/mod.rs` and in the board entry |
| R056-3 (P3): work in files that Git is told not to look at | Fixed in `d193724`, for the whole worktree also where it was started below its root. `test_work_that_git_is_told_not_to_look_for_is_refused`, `test_no_variable_hides_work_that_is_not_committed` |
| R056-4 (P3): `..` after a symbolic link | Fixed in `ebfe98e`: `cd -P` in the five root lines, and FILE's path as given ("Decisions") |
| R056-5 (P4): `GIT_CONFIG_COUNT` | In the list above |

`mutate.py` was corrected from the findings and compared with the reviewer's own version afterwards. They differ in one thing that counts: the reviewer's asks `git ls-files -v` from the directory it was started in, which lists only what is below it.

## Next ready tasks and blockers
No blocker. `main` at `02402ec` is merged in. VTX-050 closes with this one's merge.

## Owner approval if applicable
Not needed in the coordinator's reading, which the reviewer may question: GOVERNANCE.md reserves the repository's "workflow settings", and a step that runs a test is not one.
