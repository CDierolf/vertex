# Engineering handoff

Task ID: VTX-063
Primary: Claude (Claude Code; the infrastructure session)
Reviewer: a Claude reviewer agent, a same-vendor agent review
Branch: `fix/VTX-063-fresh-tests`
Base SHA: `31f3ab28dc399f59e3521e855d193ce60196a81d`, the head of pull request #148 (VTX-060), which has not merged yet
Head SHA: the coordinator is told it; a file cannot name the commit that holds it.
Commits:
- `5684948`: the tests, failing;
- `c7cf0fc`: the two scripts;
- then this file, the board entry, and a line in VTX-060's handoff.
Status: ready for review.

## Scope and acceptance criteria
VTX-063's entry in `orchestration/tasks/board.json`: issue #153, which is R060-19 from the review of pull request #148.

| Part | Shown by |
| --- | --- |
| 1. What is checked is compiled from the files that are there | `a_file_put_back_with_its_old_time_is_compiled_again` in `tools/cli/tests/recipe/fresh.rs`, with the real scripts, Git and Cargo |
| 2. What it costs | "What it costs", below |
| 3. Nothing outside `target/` is removed | `recipe/checkout.rs` and `recipe/identity.rs`: links, a removal that fails, and the files that are left |
| 4. X3 and `candidate.py` | the review notes |
| 5. Which executable the fixtures and the guide use | "Which executable is used where", below |

## Specification and ADR references
ADR-0015, condition 2: the tests of the official command. ADR-0011, X3, for `checks.sh`: see the review notes.

## Implementation and files changed
Cargo goes by the times of the files. One that is put back with its old time it takes for what it compiled last, so the checks could pass on an older build, with the bare revision beside them.

- **`checks.sh`** removes `target/debug/` after the first look at the revision and before the first check that compiles. The lint, the tests, the test of the sources, the documentation and the doctests all go by what lies there. Where it cannot be removed, or where it or `target/` is a symbolic link, nothing is checked and the status is 1.
- **`release-build.sh --lint`** removes `target/x86_64-unknown-linux-gnu/debug/` first. What `release-build.sh debug` built lies there too, and goes with it, as with a new debug build.
- **`release-build.sh --test`** compiles the tests into a directory of their own, `target/tested/`, which it removes first.
- `--lint` and `--test` use `remove_older`, as the build does, with its refusal of links. `checks.sh` is a script of its own and has the same guard written out.
- **Tests**: `recipe/fresh.rs` is new (135 lines). `recipe/identity.rs` has 501 lines, `recipe/checkout.rs` 122, `release_recipe.rs` 494. The two scripts together have 21 lines more than at the base.

### Which executable is used where
| Check | Executable | Fresh |
| --- | --- | --- |
| Conformance, the examples of the guide, the test of the release build | the one that the recipe has just built, by its path | yes: the recipe removes the older one and compiles every crate |
| The test of what is conformance | the same, and `target/debug/vertex` as the ordinary one | yes: the tests of this run built it, since `target/debug/` was removed before them |
| The test of the release package | that of the recipe run once more, for the linker's own list | yes: it is the whole recipe again |
| The tests themselves | `target/debug/vertex`, or the file that `--test` is given | yes, as above; of the file it is given, `--test` says the SHA-256 |

## Decisions (accepted vs proposed)
Mine, for the review to accept or not; the coordinator was told them before the scripts were written:
- **Remove, and compile again.** There is no dependency to spare: `Cargo.lock` holds three packages, all of this workspace. So "our own packages" is all of the directory. `cargo clean --workspace` was no faster, and needs a guard against links as well.
- **Not Cargo's own check of contents.** `-Z checksum-freshness` is unstable in the pinned Cargo 1.100.1.
- **`--test` has a directory of its own**, for two reasons. The file to test may lie in any other directory that Cargo compiles into, and would be removed with it. And with a `build.target` of the user's, Cargo compiles into `target/<target>/debug/`, so that removing `target/debug/` let the old test pass (tried). Everything that `--test` compiles is below `target/tested/`, whatever is set.
- **No switch that tells `--test` to trust the build of `checks.sh`.** It would save 11 seconds and be a new way to test an older build.
- **After the first look at the revision, and not before it.** An editor may build in the same directory. Removed before the look, a build of files that no look has seen could lie there again.

## What it costs
Measured with two jobs, in seconds:

| | Lint | Tests | Documentation | Static lint | `--test` |
| --- | ---: | ---: | ---: | ---: | ---: |
| Nothing removed, nothing changed | 0 | 0 | 0 | 0 | 0 |
| The directories removed | 2.7 | 13 | 0.5 | 2.7 | 11 |
| `cargo clean --workspace` | 2.8 to 4.0 | 14 to 15 | 0.7 | 3.7 | 12 |

So `checks.sh` takes about 30 seconds more in a checkout where nothing has changed since the last run. In a fresh worktree, and in CI, it is the 11 seconds of `--test`. `target/tested/` takes about 500 MB.

## Exact test commands and observed results
Run through `orchestration/capped` with two jobs and two test threads.

**Which checks are concerned**, tried one by one with the real Cargo: a failing file built, replaced by a good one and built, and put back with its old time.
- The tests, the lint and the static lint passed.
- The documentation passed where another file of the package is the newest. Where the changed file was the newest, Cargo noticed.
- The doctests failed as they should in the one case tried.

**Before the fix**, at `5684948`, `cargo test -p vertex-cli --test release_recipe`: 42 passed, 6 failed. In the small workspace of `recipe/fresh.rs` the commit holds a library that both lints and the documentation refuse, and two test files that fail. The whole of `checks.sh` gave status 0 and the revision alone.

**With it**, at `c7cf0fc`: 48 of 48. The same run gives status 1, and exactly the lint, the tests, the test of the sources, the documentation, the static lint and the test of the release build fail.

**In this repository itself**, at `c7cf0fc`, with a test in `tools/cli/tests/help.rs` that fails, put back with its old time over one that passes: `--test` fails, also with `CARGO_BUILD_TARGET` set. The executable has the recorded SHA-256, `4011832975287717d0622b8466565e200a72170069cce1f1c83e897e6490c622`.

**Planted defects**, `orchestration/mutate.py --tests "-p vertex-cli --test release_recipe"` at `c7cf0fc`, in a process space of their own: 25 defects: the removal left out, put later, too narrow, too wide or of another directory; its failure or a link passed over; and the tests compiled elsewhere. All 25 were caught. They ran in two parts, 4 and 21, since the first run was stopped to leave the machine quiet for another session's timing.

**`orchestration/checks.sh`** is run in full once, in a fresh worktree of the commit that holds this file. So its result cannot stand here: the coordinator is told it, for the pull request.

## Skipped tests and why
- **CI** and **`candidate.py`**: not run by this session.
- **`checks.sh` with a user's own `build.target`**: by reading only. It removes `target/debug/` and nothing of another target's. But then no `target/debug/vertex` is built, and the test of what is conformance fails without one.

## Correctness/security review notes
- **ADR-0011's X3**: no check is left out, weakened or moved. `CARGO_TARGET_DIR` and `CARGO_BUILD_BUILD_DIR` of `checks.sh` and of CI are as they were. `--test` sets both for itself, as before, now one directory deeper. That is below `target/`, where `check_before_cargo.sh` refuses whatever Git tracks.
- **`candidate.py` needs no change**, by reading: it starts `--test` through the recipe, and takes the line it prints, which is the same.
- **What is removed**: three directories, named whole, below `target/` of this checkout, and none through a symbolic link.

## Known limitations and outstanding questions
- **A file changed and put back during a run** is VTX-060's limitation, and stays: between the two looks at the revision nobody sees it.
- **Python** keeps compiled files too, in `__pycache__`. It is not concerned by what the issue describes: it compares the time and the length for equality, and read a file that was put back anew (tried). A file replaced by one of the same length and the same time is taken for the older one (tried). That holds for the scripts that `checks.sh` starts with Python, and is not changed here.
- **A file given to `--test` that lies below `target/tested/`** is removed with the directory, and `--test` then fails, since there is no such file (by reading). Nothing but `--test` itself writes there.
- **`cargo test` by hand** goes by the times as before. Only the checks and the recipe are changed.

## Review findings and resolution
| Finding | Resolution |
| --- | --- |
| R060-19 (P2), issue #153: `checks.sh` and `--test` can pass over tests that they never compiled | `c7cf0fc`; `a_file_put_back_with_its_old_time_is_compiled_again` |

## Next ready tasks and blockers
It waits for VTX-060 (#148), which it is based on. So the board says `blocked`: `orchestration/check_board.py` takes no task as `in_progress` before those it depends on are done. When #148 has merged, the entry changes to `in_progress`. VTX-061 changes `orchestration/mutate.py` and no file of this task.

## Owner approval if applicable
None needed: no change of the language, of an accepted decision or of governance.
