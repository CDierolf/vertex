# Engineering handoff

Task ID: VTX-050 (issue #137)
Primary: Claude (Claude Code; the infrastructure session)
Reviewer: a Claude reviewer agent, a same-vendor agent review, and ChatGPT. Both reviewed `850bc201c968b7f1e554bd5a899f04d98e1a5dfa`; neither has reviewed what came after it when this is written.
Branch: `fix/VTX-050-recipe-forgets-old-builds`
Base SHA: `5d0b809404036f17f02027c7f182733c9cb7a455` (`main`)
Head SHA: the coordinator is told it; a file cannot name the commit that holds it.
Commits: `4b4744550e2b7734359699fcbdd116e0a859b88f`, the tests, failing; `e15969162b8a511c295ae1c44aa59bcb45d8b512`, the fix; `838bf04a86c44304b9765c950bf50f2421a3c9c8`, two more things the tests hold; `f7301ab95b91d0a9c79186f6cd2da07b8a9fadd7`, the board entry and this file; `850bc201c968b7f1e554bd5a899f04d98e1a5dfa`, the coordinator's merge of `main` at `e9b0691`. After the reviews, for R138-GPT-1: `664b44c4960a5c98ca9d01b506ba4ca21aace938`, the test, failing; `428365e150875c1752299559be2c40418f4dfc65`, the fix; then this file again.
Status: changes requested at `850bc20` (R138-GPT-1); ready for review again.

## Scope and acceptance criteria
`orchestration/release-build.sh` had Cargo forget `vertex-cli` alone before it built. Cargo takes the other crates for fresh by the times of their sources, so a source that was changed, built and put back with its old time left its changed code in the released executable, and the recipe printed `revision: <commit>` as if nothing were wrong. The acceptance text is VTX-050's in `orchestration/tasks/board.json`.

| Asked | Shown by |
| --- | --- |
| Nothing that an earlier build left for that target and profile is linked | `a_build_starts_without_what_earlier_ones_left_for_its_target_and_profile`; the issue's steps, below |
| A changed `libc.a` still reaches the executable | "The C library", below |
| The environment as it was | `a_build_and_the_lint_take_no_flag_and_no_setting_of_the_caller` |
| Nothing removed through a link; a failed removal stops the recipe | `nothing_is_removed_through_a_symbolic_link`; two rows of `a_build_is_printed_whole_or_refused` |
| The same executable from a fresh checkout | SHA-256 `4011832975287717d0622b8466565e200a72170069cce1f1c83e897e6490c622`, before and after |

## Specification and ADR references
ADR-0015, condition 2 (one documented recipe); ADR-0011's X3, item 3 (no build script, no Cargo configuration); review finding R121-1 (pull request #121; `docs/handoffs/VTX-035-secure-execution-entry.md`). Nothing in the specification or in a decision changes.

## Implementation and files changed
- `orchestration/release-build.sh`: `remove_older`, called before Cargo builds, removes `target/x86_64-unknown-linux-gnu/<profile>` whole. It takes the place of `rm -f` on the executable and of `cargo clean -p vertex-cli`. The header says so.
- `tools/cli/tests/release_recipe.rs`: `rm` has a stand-in; the tree holds what earlier builds left, for the host and the target, in both profiles; the stand-in for Cargo notes what is still there when it starts to build. Every path in these tests now has a space in it. The case "a Cargo that cannot clean", and the check of the clean's environment, went with the clean.
- For R138-GPT-1, in the same two files: the recipe reads the path of its checkout whole, and `enter_root` refuses one with a line break in it before anything is looked at, started or removed. The tests lay out a second checkout beside the first. `release_recipe.rs` has 839 lines with this, over the project's 800; its split comes with R138-1.
- The task's entry in `orchestration/tasks/board.json`, its row in `orchestration/tasks/README.md`, and this file.

What the recipe does with that directory:

| `target/x86_64-unknown-linux-gnu/<profile>` | The recipe |
| --- | --- |
| is not there | builds |
| is a directory | removes it and builds |
| is a plain file | removes it and builds |
| cannot be removed | status 1, `… cannot be removed`; Cargo is not started |
| is a symbolic link, or `target` or `target/x86_64-unknown-linux-gnu` is one, whether or not it leads anywhere | status 1, `… is a symbolic link, and nothing is removed through one`; Cargo is not started |

In a checkout with a line break anywhere in its path, a build, `--test` and `--lint` end with status 1 and `the path of this checkout has a line break in it, …`, and neither `check_before_cargo.sh` nor Cargo is started. `--check FILE` enters no checkout and works there.

Where `target` or the triple's directory is a plain file, `rm` finds nothing to remove, Cargo fails, and the recipe ends with status 1 and `cargo build failed` (tried by hand; no test).

## Decisions (accepted vs proposed)
This task's own choices, for the reviewer to question:
- **The directory, and not every crate of the workspace.** A list of crates has to follow the workspace, and it still leaves to Cargo which files belong to a crate. Without the directory there is nothing to take for fresh.
- **`rm`, and not `cargo clean`.** With no crate named, `cargo clean --release --target x86_64-unknown-linux-gnu` of Cargo 1.100.1 names `target/release` for removal and not the target's directory (a dry run).
- **A link is refused, not followed and not replaced.** Somebody who keeps `target` elsewhere by a link can no longer run the recipe there. The coordinator asked for this; VTX-036 does the same on its side.

- **A line break in the checkout's path is refused, and not worked with** (the coordinator's decision on R138-GPT-1). Reading the path whole would be enough for the removal, but `check_before_cargo.sh` would still look at the directory beside this one, and the recipe prints one value to a line.

## Exact test commands and observed results
Cargo and rustc 1.100.1; `CARGO_BUILD_JOBS=2` and `RUST_TEST_THREADS=2`; everything built was run through `orchestration/capped`, or by `orchestration/mutate.py`, which sets limits of its own.

**Tests first.** At `4b47445`, with the recipe as it was, 3 of the 9 tests of `release_recipe.rs` fail: the calls hold a `cargo clean`; `x86_64-unknown-linux-gnu/release/build/older.rlib` is still there when Cargo starts; and a build goes through a link. At `e159691` all 9 pass. Two things were added after the fix, in `838bf04`, when the list of defects to plant showed that nothing held them: the space in every path, and the link that leads nowhere. They passed at once; the planted defects show that they bite.

**The issue's four steps, on the real recipe**, each time in a fresh clone in a scratch directory, with "is not an integer literal" in `compiler/lexer/scanner.rs` changed to capitals:

| Step | Before, `5d0b809` | After, `e159691` |
| --- | --- | --- |
| A fresh clone | `4011832975287717d0622b8466565e200a72170069cce1f1c83e897e6490c622` | the same |
| The words changed | `14ccd908709245bda9d2ed20b12121c6e9fbd94ab3ad883787d269b3a3de4341`, "NOT the revision alone" | the same, with the same words |
| The file put back with its old time; `git status` prints nothing | **`14ccd908709245bda9d2ed20b12121c6e9fbd94ab3ad883787d269b3a3de4341`**, the changed words in it, the revision printed alone; Cargo compiled `vertex-cli` only | `4011832975287717d0622b8466565e200a72170069cce1f1c83e897e6490c622`, no changed word; Cargo compiled all three crates |

**The C library.** A copy of `libc.a` with one message changed was mounted over the system's in a mount namespace of its own, over what the recipe had built with the system's. The executable had the changed message and SHA-256 `564ed689c63c0ced6edaad69403352d8441e6c7cb97e70fa08fd1ed94b3505a7`, and the recipe printed the changed library's digest. Without the mount again: `40118329…`.

**By hand on the real recipe**, as the tests have it on stand-ins: a plain file in the directory's place, a directory that cannot be emptied, `target` as a link to a directory (which kept all it held) and to nowhere, the debug profile, and a checkout whose path has a space, twice, with `40118329…` both times.

**Cost.** A run in a checkout that has built before, wall clock, other work on the machine (load 14 to 17): 1.18 to 1.29 seconds before (8 runs, one crate compiled), 4.51 to 4.89 after (5 runs, three crates). So `orchestration/checks.sh` takes about 3.4 seconds longer there. CI starts from a fresh checkout and compiled all three before.

**Planted defects.** `orchestration/mutate.py --tests "-p vertex-cli --test release_recipe"` in a scratch worktree, held to two processors since the tool sets four jobs itself: `29 caught, 0 survived, 0 not applying or not compiling, of 29 run at 838bf04`. Each of the 29 is a shell script that parses (`sh -n`), so none was caught for its syntax. They are in the new lines only: the removal left out, cut down, widened to the other profile, the triple or `target/`, moved before the checks or after the build, aimed at the host's directory, done by a pattern or with the name split at spaces; its failure, or a link, let through; each of the three names not looked at; and the old `cargo clean` put back. No survivor to argue.

**R138-GPT-1, the test first.** Two checkouts side by side, `tree` and another with a line break at the end of that name, or in the middle of it, each with what earlier builds left. At `664b44c`, with the recipe of `850bc20`, 1 of the 10 tests of `release_recipe.rs` fails, and on the sibling: `x86_64-unknown-linux-gnu/release/build/older.rlib` of `tree` is gone after a release build in the other. At `428365e` all 10 pass: for a release and a debug build, `--lint` and `--test`, status 1, the message, nothing started, and both checkouts whole.

**Planted defects in those lines**, the same way: `11 caught, 1 survived, 0 not applying or not compiling, of 12 run at 428365e`; all 12 parse. Caught: the path read as before, or with the line break left on it; the refusal left out, made for a line break at the end only or inside only, or said without stopping; each of `--test`, a build and `--lint` going to the root without looking; `--check` refused too; the root not entered. The survivor:

| Survivor | Why it stays |
| --- | --- |
| `\|\| exit 1` taken off the reading of the root, so that a root that cannot be read does not stop the recipe | A missing test, and a real difference. It needs a checkout whose script can be started and whose root cannot be entered, which the cases of `release_recipe.rs` do not lay out. Tried by hand: the script read by a shell whose `$0` names a directory that is not there ends with status 1 in `dash`, `bash --posix` and `busybox sh`. A test can come with the split |

**`orchestration/checks.sh` at `838bf04`**, a clean tree: exit 0, 15 of 15 pass. Workspace tests: 790 passed, 0 failed, 3 ignored; by the count of `#[test]`, `release_recipe.rs` has 9 where it had 7, and no other file of tests changed. Test of the release build: 23 of 25 test files started it. Conformance: 440 of 440 fixtures and the two errors' 16 of 16, on the executable `40118329…`. The run on the head is in the report to the coordinator.

## Skipped tests and why
- **A second computation from the specification**: none. Nothing here has a meaning that the specification gives. What stands in its place is the build of a checkout that never built: the recipe must give its bytes, and does.
- **CI**: not run by this session.
- **Two builds at once in one directory**: not tried (see below).

## Correctness/security review notes
- The recipe now runs `rm -rf`. The name is the checkout's own path and two fixed words, quoted, and the tests have a space in it. A link inside the directory is removed as a link, which is `rm`'s own rule and not tested here.
- The links are looked for just before the removal. Somebody who can write in `target/` can put one there in between; they can also write the sources.

## Known limitations and outstanding questions
What the removal does not cover:
- **`target/<profile>/`, the host's side.** With `--target`, Cargo builds build scripts and procedural macros there and could take an old one for fresh. Today nothing comes from there: by `cargo metadata` the three packages have only library, binary and test targets, and no package comes from outside. The test of the sources refuses a build script and a procedural macro in this repository. A dependency from outside that has either would need the removal to cover that directory too.
- **What lies outside the checkout.** A Cargo configuration in `CARGO_HOME` or above the checkout is still read, as the script's comment on its environment says: one that names a compiler cache as rustc's wrapper could bring old code back.
- **A line break at the end of a path, elsewhere than here.** `checks.sh`, `check_before_cargo.sh`, `check_doctests.sh` and `check_sources_test.sh` read their root as this recipe did, and lose it; so does `--test FILE` with the directory of FILE. They remove nothing themselves, but can look at, or build in, the wrong directory. `mutate.py` strips the root that git names to it, and then puts files back there with `git checkout -- .`, which in the wrong directory would discard a neighbour's uncommitted changes; this is from reading it, and was not run. All of it is for VTX-056.
- **`CDPATH` in the environment.** Where it sends the recipe's `cd` to another directory, `cd` also prints that directory, so the path read has a line break and the recipe refuses it. Tried by hand: nothing was removed in either tree, but the message names the wrong reason.
- **A build that runs there at the same time.** `rm` does not ask for Cargo's lock. The repository's rule is one build directory for each worktree and one heavy command at a time.

## Review findings and resolution
The Claude reviewer agent on `850bc20` (pull request #138, comment 8270681859): approved, with two suggestions, both accepted by the coordinator for a change of their own before anything is published.
- **R138-1 (P4): deferred.** The tests' tree is poorer than the one Cargo leaves: a defect that removes the directory only when `.cargo-lock` is not in it passes, and so does one that removes something outside `target/`. The recipe is right. The richer tree, a case for each and the split of the file come together.
- **R138-2 (P4): deferred.** Two corrections of this file, on who can swap a directory for a link, and on a directory that is mounted there.

ChatGPT on `850bc20` (review 6580566310): changes requested.
- **R138-GPT-1 (P2): accepted, fixed here.** `$(… && pwd)` loses a line break at the end of the checkout's name, so the recipe of `checkout<LF>` worked in `checkout` beside it. That was so before this task, and the removal of the whole directory made it destroy the neighbour's builds. ChatGPT gave the form that reads the path whole; the refusal is the coordinator's decision (above).

## Next ready tasks and blockers
No blocker. The coordinator pushes and opens the pull request. VTX-036 clears the same directory from its side, in `orchestration/release/`; with this merged that is a second safeguard, and whether it stays is that task's to say. VTX-037, VTX-049 and others add their board entries in the same place, so the two board files will conflict there.

## Owner approval if applicable
Not needed: nothing here is reserved to the owner.
