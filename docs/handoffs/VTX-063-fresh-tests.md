# Engineering handoff

Task ID: VTX-063
Primary: Claude (Claude Code; the infrastructure session)
Reviewer: a Claude reviewer agent, a same-vendor agent review
Branch: `fix/VTX-063-fresh-tests`
Base SHA: `31f3ab28dc399f59e3521e855d193ce60196a81d`, the head of pull request #148 (VTX-060), merged since as `21b4cef`
Head SHA: the coordinator is told it; a file cannot name the commit that holds it.
Commits:
- `5684948`: the tests, failing;
- `c7cf0fc`: the two scripts;
- `caff02d`, `ea31b51`: this file, the board entry, and a line in VTX-060's handoff. Approved at `ea31b51` with R063-1 to R063-3;
- `5f801da`, `6ee30f4`, `d40836a`, `b2b9660`: the tests and the scripts for R063-1 and R063-2;
- `5cf5381`: this file and the board entry again. Approved with R063-4 and R063-5;
- `c6a60b0`, `d25d5bc`: `main` merged in by the coordinator, with #148 and #147, and with #155 after this file;
- `9c54fba`: a test of the order of the looks and the removal, and a line in the header of `checks.sh`;
- then this file.
Status: ready for review.

## Scope and acceptance criteria
VTX-063's entry in `orchestration/tasks/board.json`: issue #153, which is R060-19 from the review of pull request #148.

| Part | Shown by |
| --- | --- |
| 1. What is checked is compiled from the files that are there | `a_file_put_back_with_its_old_time_is_compiled_again` in `tools/cli/tests/recipe/fresh.rs`, with the real scripts, Git and Cargo |
| 2. What it costs | "What it costs", below |
| 3. Nothing outside `target/` is removed | `recipe/checkout.rs`, `recipe/identity.rs` and `recipe/scripts.rs`: links, a removal that fails, the file to test, and the files that are left |
| 4. X3 and `candidate.py` | the review notes |
| 5. Which executable the fixtures and the guide use | "Which executable is used where", below |

## Specification and ADR references
ADR-0015, condition 2: the tests of the official command. ADR-0011, X3, for `checks.sh`: see the review notes.

## Implementation and files changed
Cargo goes by the times of the files. One that is put back with its old time it takes for what it compiled last, so the checks could pass on an older build, with the bare revision beside them.

- **`checks.sh`** removes `target/debug/`, and `target/*/debug/`, where Cargo compiles by a `build.target` of the user's. It does so after the first look at the revision and before the first check that compiles. The lint, the tests, the test of the sources, the documentation and the doctests all go by what lies there. Where it cannot be removed, or where it or a directory above it in the checkout is a symbolic link, nothing is checked and the status is 1.
- **`release-build.sh --lint`** removes `target/x86_64-unknown-linux-gnu/debug/` first. What `release-build.sh debug` built lies there too, and goes with it, as with a new debug build.
- **`release-build.sh --test`** compiles the tests into a directory of their own, `target/tested/`. There it first removes `debug/` and `*/debug/`, and nothing else.
- **A file to test that lies in `target/tested/`** is refused before anything is removed, by its real path. So is a link that lies there, wherever it leads. The file is looked at first: where there is none, or one that is not entered at `vertex_entry`, nothing is removed either.
- `--lint` and `--test` use `remove_older`, as the build does, with its refusal of links. `checks.sh` is a script of its own and has the same guard written out.
- **Tests**: `recipe/fresh.rs` is new (163 lines). `recipe/identity.rs` has 509 lines, `recipe/checkout.rs` 155, `recipe/scripts.rs` 323, `recipe/mod.rs` 422, `release_recipe.rs` 494. The two scripts together have 43 lines more than without this change.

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
- **A user's own target is compiled anew too (R063-1)**, and not only named here. It costs nothing where there is none: `checks.sh` removes the two directories that the glob finds in an ordinary checkout later in any case, in the static lint and in `--test`.
- **No lock (R063-3, R063-5).** Without one, two runs at once fail; the reviewer saw none that passed wrongly. A lock that is a file or a directory would outlive a killed run and stop the next. One that the kernel holds (`flock`) would not. But it is one more program that the scripts need, and all it gives is a clearer message: each run needs a checkout of its own in any case.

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

**R063-1**, at `5f801da`, with `CARGO_BUILD_TARGET=x86_64-unknown-linux-gnu` and an older build that passes: only the static lint and the test of the release build failed. At `b2b9660` the same six fail as without it, in the same test.

**R063-2**, at `5f801da`: `--test` had removed the file, and said that it is not a regular file. At `b2b9660` it refuses it and the file is still there. In this repository itself, a file kept in `target/tested/` was also left alone by a test of the official executable.

**At `b2b9660`**: 50 of 50.

**In this repository itself**, at `c7cf0fc`, with a test in `tools/cli/tests/help.rs` that fails, put back with its old time over one that passes: `--test` fails, also with `CARGO_BUILD_TARGET` set. The executable has the recorded SHA-256, `4011832975287717d0622b8466565e200a72170069cce1f1c83e897e6490c622`.

**Planted defects**, `orchestration/mutate.py --tests "-p vertex-cli --test release_recipe"` at `c7cf0fc`, in a process space of their own: 25 defects: the removal left out, put later, too narrow, too wide or of another directory; its failure or a link passed over; and the tests compiled elsewhere. All 25 were caught. They ran in two parts, 4 and 21, since the first run was stopped to leave the machine quiet for another session's timing.

At `b2b9660`, the same way, 31 defects in what is new or changed: the look left out, put after the removal, or by one of the two paths alone; the removal too narrow or too wide; each look for a link, and each failure passed over. All 31 were caught. The reviewer planted one more that no test caught: an earlier build removed before the next directory is looked at for a link. `a_link_is_refused_before_any_earlier_build_is_removed` catches it, at `9c54fba`, where 51 of 51 pass.

**`orchestration/checks.sh`** is run in full once, in a fresh worktree of the commit that holds this file. So its result cannot stand here: the coordinator is told it, for the pull request.

## Second computation
There is none (`GOVERNANCE.md`, "Review and merge"). What this change gives out is which directories are empty before Cargo compiles, and the status of a check. Nothing is computed there that could be computed in another way from the specification. What takes its place: the expected ends of the tests were written down before the change and failed without it, the defects were planted, and two reviewer agents tried the removal with probes of their own.

## Skipped tests and why
- **CI** and **`candidate.py`**: not run by this session.
- **`checks.sh` of this repository with a user's own `build.target`**: run by the reviewer before the change, and by me only in the small workspace of `recipe/fresh.rs`. No such run ends with status 0: no `target/debug/vertex` is built, and the test of what is conformance fails without one.

## Correctness/security review notes
- **ADR-0011's X3**: no check is left out, weakened or moved. `CARGO_TARGET_DIR` and `CARGO_BUILD_BUILD_DIR` of `checks.sh` and of CI are as they were. `--test` sets both for itself, as before, now one directory deeper. That is below `target/`, where `check_before_cargo.sh` refuses whatever Git tracks.
- **`candidate.py` runs as before**, by reading: it starts `--test` through the recipe, and takes the line it prints, which is the same. Since #147 came in, one thing in `orchestration/release/` is out of date by this change (R063-6). Before it starts the recipe, `recipe.py` empties `target/debug/`, as the place where the tests are compiled, and `candidate.py` says so; they are compiled in `target/tested/` now. No older test is run, because `--test` removes earlier builds there itself. What is lost is the second safeguard for the tests. These files are not in this task's paths: VTX-036 corrects them, in a pull request of its own, before the release candidate of v0.1 is made.
- **What is removed**: by the recipe, directories named `debug` or `release` that Cargo compiles into. By `checks.sh`, `target/debug/` and every `target/*/debug/`, also one in which Cargo never compiled. All are below `target/` of this checkout, and none is removed through a symbolic link.

## Known limitations and outstanding questions
- **A file changed and put back during a run** is VTX-060's limitation, and stays: between the two looks at the revision nobody sees it.
- **Python** keeps compiled files too, in `__pycache__`. It is not concerned by what the issue describes: it compares the time, in whole seconds, and the length for equality, and read a file that was put back anew (tried). A file replaced by one of the same length and the same time is taken for the older one (tried). That holds for the scripts that `checks.sh` starts with Python, and is not changed here.
- **`checks.sh` empties `target/debug/` and every `target/*/debug/`** (R063-4). A file that somebody put there goes with the builds, and no line of the output says so; the header of the script does. `--test` is narrower: of `target/` it removes only earlier builds of the tests, below `target/tested/`, and it refuses a FILE that lies there. That `checks.sh` stays as it is was decided by the coordinator: these are directories that Cargo writes to, and a narrower removal could leave the very builds that issue #153 is about.
- **A FILE in `target/tested/debug/` that is named through a mount** of `target/tested/` at another place is not seen to lie there. It is removed, and `--test` ends with status 1 (found by the reviewer).
- **A FILE reached through a linked directory inside `target/tested/debug/`** is not refused before anything is removed. The link is removed, the file that it led to is not, and `--test` ends with status 1 (S158-2).
- **What is mounted below `target/debug/` or `target/*/debug/`** is emptied like the rest, also where it belongs to another checkout, and `checks.sh` then ends with status 1, since the mount itself cannot be removed (S158-3). Nothing in this project makes such a mount.
- **A `target/` or `target/tested/` that can be entered and not read** hides earlier builds from the removal: what its names would have matched stays, without a word (CT-1, found by the reviewer in `release-build.sh` and, for `target/`, by the second reviewer agent in `checks.sh`). Nothing in this project makes such a directory. A refusal is work for after v0.1.
- **Two runs at the same time in one checkout** spoil each other: one removes what the other compiles, and both can end with status 1 (R063-3; the reviewer saw no wrong pass). The recipe's own build did so before. Each run needs a checkout of its own.
- **`cargo test` by hand** goes by the times as before. Only the checks and the recipe are changed.

## Review findings and resolution
| Finding | Resolution |
| --- | --- |
| R060-19 (P2), issue #153: `checks.sh` and `--test` can pass over tests that they never compiled | `c7cf0fc`; `a_file_put_back_with_its_old_time_is_compiled_again` |
| R063-1 (P3): with a `build.target` of the user's, three checks still pass on an older build | `6ee30f4`; the second half of `a_file_put_back_with_its_old_time_is_compiled_again` |
| R063-2 (P4): `--test FILE` deletes FILE where it lies below `target/tested/`, and what else is kept there | `6ee30f4`, `b2b9660`; `the_file_to_test_is_never_removed`, `what_is_no_build_of_the_tests_is_kept_where_they_are_compiled` |
| R063-3 (P4): two runs at once in one checkout spoil each other | said under the limitations |
| R063-4 (P3): `checks.sh` removes what somebody keeps in `target/NAME/debug/`, without a word | it stays so, by the coordinator's decision; said under the limitations and in the header of `checks.sh` |
| R063-5 (P4): a lock that the kernel holds does not outlive a killed run | the reason is corrected, under the decisions |
| R063-6 (P3): since #147 a candidate empties `target/debug/`, where `--test` no longer compiles, and says that this covers the tests | said under the review notes; the code is VTX-036's to correct |
| CT-1 (P4): in a directory that can be entered and not read, earlier builds stay without a word | said under the limitations; after v0.1 |
| S158-1 (P3): this file did not say why there is no second computation. Found by a second Claude reviewer agent, which stood in while ChatGPT was not available | "Second computation" |
| S158-2, S158-3 (P4), by the same: a FILE behind a linked directory; a mount below `target/debug/` | said under the limitations |

## Next ready tasks and blockers
VTX-060 (#148), which it is based on, has merged and is `done` on the board since #155, so this task's entry says `in_progress` until its own pull request has merged. VTX-061 changes `orchestration/mutate.py` and no file of this task.

## Owner approval if applicable
None needed: no change of the language, of an accepted decision or of governance.
