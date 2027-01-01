---
name: vertex-checks
description: The checks every Vertex revision must pass and how to run them with limits on memory, time and threads. Use it before every commit that is called finished, when reproducing a revision for review, and whenever tests, benchmarks or built binaries are run.
---
# Running the checks

```
orchestration/checks.sh
```
runs, each with limits, and prints one line for each plus the revision:

| Check | Command |
| --- | --- |
| before cargo | `orchestration/check_before_cargo.sh`, which asks git and builds nothing: first, git names the root of the script's own checkout as its top level, since it would otherwise say what another checkout tracks; nothing is tracked under the root's `target/`, since Cargo takes a build output that comes with the checkout as fresh when git writes it after the sources, as it writes `target/` after `compiler/`, and then does not compile the sources it stands for; there is no Cargo configuration, tracked at any depth or present at the root, since Cargo reads one before it runs the test of the sources that refuses it; and there is no toolchain file, `rust-toolchain.toml` or `rust-toolchain`, tracked at any depth or present at the root, since rustup reads one before it starts Cargo |
| format | `cargo fmt --all --check` |
| lint | `cargo clippy --workspace --all-targets --locked -- -D warnings` |
| test | `cargo test --workspace --locked` |
| test of the sources | `orchestration/capped orchestration/check_sources_test.sh`: `cargo test -p vertex-cli --test unsafe_exception --locked` must run `tools/cli/tests/unsafe_exception.rs` and report every test in it passed, none ignored or filtered out (ADR-0011's exception rests on that test, and `cargo test --workspace` says nothing when a manifest stops running it) |
| documentation | `cargo doc --workspace --no-deps --locked` with `RUSTDOCFLAGS="-D warnings"` |
| no doctests | `orchestration/capped orchestration/check_doctests.sh`: `cargo test --doc --workspace --locked` must report 0 doctests in every crate, none filtered out (ADR-0011: every code block in a doc comment is tagged `text`) |
| task board | `python3 -I orchestration/check_board.py` |
| harness | `python3 -I orchestration/check_harness.py` |
| test of the mutation tool | `python3 -I orchestration/test_mutate.py`: `orchestration/mutate.py` changes and puts back its own worktree and no other, tried in scratch repositories with a stand-in for Cargo |
| static lint | `orchestration/release-build.sh --lint`: clippy on the static build, since the ordinary build leaves the entry point out |
| release build | `orchestration/release-build.sh`, the one recipe for the official command (ADR-0015, option A): it builds the file, checks that it is linked statically and entered at `vertex_entry`, and prints its path, its SHA-256 and what built it |
| test of the release build | `orchestration/release-build.sh --test FILE`: the command's own tests, started on that file |
| test of the conformance runner | `python3 -I tests/conformance/test_runner.py`: the runner's tests, on stand-ins for `vertex` and for the recipe |
| test of what is conformance | `python3 -I tests/conformance/test_official.py FILE target/debug/vertex`: the runner takes the official file, and not an ordinary build, a stripped file or one entered elsewhere |
| conformance | `python3 -I tests/conformance/run.py FILE`: every fixture of `tests/conformance/` on the official file. Status 4 and `NOT CONFORMANCE` mean that all passed on something else, which is no conformance result |
| test of the guide's check | `python3 -I docs/guide/test_check_examples.py`: the tests of the script that the next check runs, on a stand-in for `vertex` |
| examples of the guide | `python3 -I docs/guide/check_examples.py FILE docs/guide/language-v0.1.md COUNT`: each of the guide's examples, on the official file, prints what the guide shows |
| test of the release package | `python3 -I -B -m unittest discover -s orchestration/release`: the tests of the release package, on stand-ins, and the release build linked once more, each file that the linker opened being a part of a component of `docs/release/components.json`. It comes last, since it puts the file it links in the place of the one tested before |

When "before cargo" fails, `checks.sh` stops there with status 1, since nothing is built in a checkout that this check refuses. After any other check fails, the ones after it still run, and the status at the end is 1.

CI runs the same commands (`.github/workflows/ci.yml`). A revision is reported with what this printed, including the test counts and the SHA, never with "the tests pass".

## Limits are not optional
Everything that runs code this repository builds goes through `orchestration/capped`: tests, a single test, a benchmark, a measurement, the compiler on a large input, any binary under `target/`.

```
orchestration/capped cargo test -p vertex-compiler --lib ir::lower
VERTEX_SECONDS=120 VERTEX_MEMORY_KB=4000000 orchestration/capped ./target/release/vertex big.vtx
```

Defaults: about 8 GiB of memory, 600 seconds, 4 build jobs, 4 test threads, low priority. Where systemd can make a scope for the user, the memory limit is on the command and everything it starts, together; elsewhere it is on each process. The reason is an event, not a principle: a test run over a checkout that still had a deliberate defect in it looped, allocated on every thread and took the owner's workstation down. The command guard (`.claude/hooks/guard.py`) refuses an uncapped `cargo test`, `cargo run`, `cargo bench` and the like, and a binary run from a build directory. It decides for each command of a line on its own: `orchestration/capped cargo build && ./target/release/vertex` is refused for its second half.

- One heavy command at a time in a session; at most three agents running at once.
- One build directory for each worktree, always, and never one shared between worktrees, even at different times. Cargo reuses a build made from another worktree when the files it looks at are older, so a shared directory can run another revision's code and report its results as this one's. The default (`target/` inside the worktree) is right; `orchestration/checks.sh` and `orchestration/mutate.py` insist on it.
- Measuring memory: `/usr/bin/time -v` inside the cap, and report "maximum resident set size".
- A run that hits a limit is a result. Report it as one; do not raise the limit to get past it without saying so.
