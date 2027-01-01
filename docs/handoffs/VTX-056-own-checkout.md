# Engineering handoff

Task ID: VTX-056
Primary: Claude (Claude Code; the infrastructure session)
Reviewer: a Claude reviewer agent, a same-vendor agent review, and ChatGPT. Neither has reviewed it when this is written.
Branch: `fix/VTX-056-own-checkout`
Base SHA: `48f9c8e5c798a33a5c114372dcf17ea50308c7e1`, the head of pull request #138 (VTX-050), with `main` at `76f0a2e` in it
Head SHA: the coordinator is told it; a file cannot name the commit that holds it.
Commits, each part's tests before its fix:
- `8f547de`, `2940494`: `mutate.py`; `f67dde4`: `checks.sh` and CI run its test;
- `515d4dd`, `ae2ce4a`: the recipe's tests in three files, then the richer checkout and the missing cases;
- `1749fd1`, `e7bae34`, `ebadd8e`: the root of the four check scripts, `--test FILE`, `CDPATH`;
- `8dc9ae5`, `806013b`: Git's variables;
- then the board entry and this file.
Status: ready for review.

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
- **`orchestration/mutate.py`**: `git()` takes off the one line break that Git ends with and nothing else, and reads bytes, since Python's text mode makes a line break of a carriage return. It refuses to run where the worktree Git names does not hold the directory it was started in.
- **`orchestration/test_mutate.py`**, new: the real script and the real Git in a scratch directory, with a stand-in for Cargo. It takes under a second. `checks.sh` runs it after "harness", and `.github/workflows/ci.yml` as one more step at the end of the job "Task board".
- **`checks.sh`, `check_before_cargo.sh`, `check_doctests.sh`, `check_sources_test.sh`**: the same lines in each. They go to the root first and look at `$PWD`, so that no path passes through `$(…)`. A line break in it: status 2, and a line on standard error.
- **`release-build.sh`**: `--test FILE` refuses a file whose path has a line break in it; `CDPATH` is unset; `revision()` asks Git through `with_flags`, as the recipe already runs Cargo.
- **Git in `check_before_cargo.sh` and `checks.sh`**: a function `git` of the script, which starts the real one with `PATH`, `HOME` and `LC_ALL` alone.
- **The recipe's tests**: `release_recipe.rs` (459 lines), `recipe/mod.rs` (373, the stand-ins and the runs), `recipe/checkout.rs` (101) and `recipe/scripts.rs` (184). They are one test binary as before, so the recipe's list of silent test files stays as it is.
- The task's entry in `orchestration/tasks/board.json`, its row in `orchestration/tasks/README.md`, and this file.

## Decisions (accepted vs proposed)
Agreed with the coordinator: no shared shell file, since `tests/conformance` copies `release-build.sh` alone into its scratch trees; R138-2's corrections here and not in VTX-050's file; the step in `ci.yml`. This task's own, for the reviewer to question:
- **A few variables let through, and not a list taken out.** `git rev-parse --local-env-vars` gives Git's own list of the variables that name a repository. `GIT_LITERAL_PATHSPECS` is not in it, and hid two of the three things that `check_before_cargo.sh` looks for.
- **`checks.sh` too.** R138-4 names the check and `revision()`. The last line of `checks.sh` names a revision by the same two commands, so it got the same function.
- **The check scripts refuse a line break**, though they would now work in such a place: `checks.sh` reads the recipe's output line by line, and the recipe refuses it as well.

## Exact test commands and observed results
Cargo and rustc 1.100.1; `CARGO_BUILD_JOBS=2`, `RUST_TEST_THREADS=2`; everything built ran through `orchestration/capped` or `orchestration/mutate.py`.

**1. `mutate.py`, reproduced.** At `8f547de`, with the script as it was: a repository `copy` with an uncommitted change, and beside it a clean scratch worktree whose name is `copy` and a line break, two of them, a space, a tab or a carriage return. In all five the neighbour's change was gone after the run. With `GIT_DIR` and `GIT_WORK_TREE` naming another worktree, the run worked in that one. At `2940494` both tests pass. Six defects planted by hand in the changed lines (everything at the ends taken off, every line break, none, text mode, the look left out or reversed): each fails.

**2. The recipe's tests.** The split moved lines and changed none but the module headers and imports (sorted lines compared). The checkout now has Cargo's locks, `incremental/`, the executable's `.d` file, `.rustc_info.json`, a source and the scripts, and the files that are there when Cargo starts are compared over the whole checkout. The stand-in for `rm` refuses every path that is not under the case's own directory and notes the call, so that no defect can have a test remove anything else. These tests pass on the recipe as it was, since nothing was wrong with it; the four defects that R138-1 and R138-3 name are each caught (`4 caught, 0 survived`, at `ae2ce4a`).

**3. The scripts.** At `1749fd1`, before the fix, 3 of 14 tests of `release_recipe.rs` fail. `check_before_cargo.sh` of `tree<LF>` gave status 0 for its neighbour. `--test given<LF>/vertex` checked that file, then tested `given/vertex`, and ended with status 0. With `CDPATH` set, `check_before_cargo.sh` ended with status 2. At `e7bae34` all 14 pass; that commit also gives the `CDPATH` test a temporary directory inside its case, because the stand-in for `rm` refused, rightly, to remove one outside it.

**4. Git's variables.** Measured with the real Git on a checkout that tracks a file under `target/`, a Cargo configuration and a toolchain file, for 14 variables one at a time, and `GIT_DIR` with `GIT_WORK_TREE`. Before: `GIT_DIR`, `GIT_INDEX_FILE` and the pair gave status 0 and three times `: 0`; `GIT_LITERAL_PATHSPECS` hid two of the three findings. These changed nothing: `GIT_WORK_TREE` alone, `GIT_COMMON_DIR`, `GIT_OBJECT_DIRECTORY`, `GIT_ALTERNATE_OBJECT_DIRECTORIES`, `GIT_PREFIX`, `GIT_CONFIG_PARAMETERS` with `core.worktree`, `GIT_GLOB_PATHSPECS`, `GIT_NOGLOB_PATHSPECS`, `GIT_ICASE_PATHSPECS`, `GIT_CEILING_DIRECTORIES` and `GIT_NAMESPACE`. After: status 1 and all three findings under every one. At `8dc9ae5` 3 of 16 tests fail; at `806013b` all pass.

**Planted defects**, `orchestration/mutate.py --tests "-p vertex-cli --test release_recipe"` at `ebadd8e`, all of them scripts that parse:
- in the lines changed here: `31 caught, 0 survived, 0 not applying or not compiling, of 31`;
- VTX-050's again, since its tests were moved: all 29 of its first list, and all 12 of its second, last time's survivor among them. Two of the 12 had to be anchored anew, because their text now occurs twice.

No survivor to argue.

**`orchestration/checks.sh`** in a fresh scratch worktree of the head: in the report to the coordinator, which names the head.

## Skipped tests and why
- **A second computation from the specification**: none. Nothing here has a meaning that the specification gives. In its place, the official executable must stay the same bytes.
- **CI**: not run by this session. The new step has run here only, by its command.
- **Git older than the one here**: not tried.

## Correctness/security review notes
- `ci.yml` is part of what does the checking. The change is one step with one `run:` line, at the end of a job that holds no credentials by `persist-credentials: false`; no trigger, permission, action, runner or order changes.
- Git no longer gets `XDG_CONFIG_HOME`, `GIT_CONFIG_GLOBAL` or `SUDO_UID` in these three scripts. Where a user's settings are found only through the first two, or a checkout is another user's and trusted through the last, Git can answer otherwise than in the caller's shell, or refuse; a refusal stops the check with status 2 and the recipe with status 1.

## Known limitations and outstanding questions
**Corrections to VTX-050's handoff** (R138-2), by the sentences they correct:
- "Somebody who can write in `target/` can put one there in between; they can also write the sources." The second half holds only for a swap of `target` itself, which takes write access to the checkout. To swap the triple's directory or the profile's, write access to `target/` or to the triple's directory is enough.
- To "What the removal does not cover" belongs: a directory that is mounted, and not linked, at the removed one or inside it. Its files are removed, and then `rm` fails on the mount point and the recipe ends with status 1. This is the reviewer's finding; it was not run again here.
- "**`CDPATH` in the environment**": no longer so. It is unset, and the recipe works in its own checkout.
- "**A line break at the end of a path, elsewhere than here**": done by this task.

**The recipe works in the tree that `$0` leads to.** Three ways of starting it lead into a neighbour, as they did before VTX-050 (the reviewer's review of `48f9c8e`): a link one level down in the neighbour to the other checkout's script or its `orchestration/`; `bash release-build.sh`, found by `PATH`, from a directory one level down in the neighbour; and the script read from standard input there. In each the check, the removal and Cargo all work in that one tree. This is not counted as a defect.

Left as they are, outside the five parts: `mutate.py` gives its own calls of Git the caller's environment, and only refuses when Git names a worktree that it was not started in. `GIT_DIR` or `GIT_INDEX_FILE` alone, set to another repository's, is not noticed by that; this is from reading it.

## Review findings and resolution
R138-1, R138-2, R138-3 and R138-4 (the Claude reviewer agent's, pull request #138): resolved above, parts 2, 5, 2 and 4. None yet on this change.

## Next ready tasks and blockers
No blocker. `main` is merged in when the coordinator names its commit, after #138. VTX-050 closes with this one's merge.

## Owner approval if applicable
Not needed in the coordinator's reading, which the reviewer may question: GOVERNANCE.md reserves the repository's "workflow settings", and a step that runs a test is not one.
