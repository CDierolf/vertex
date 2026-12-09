# Engineering handoff — VTX-003, Rust workspace and CI

Task ID: VTX-003
Primary: Claude (Claude Code)
Reviewer: ChatGPT
Branch: `feat/VTX-003-workspace-ci`
Base SHA: `2939768` (`main` after pull requests #9 and #10)
Head SHA: see `orchestration/tasks/board.json`, field `head_sha` of VTX-003 (the commit that holds the workspace; this file is committed after it)
Status: `done`. Pull request #11 was merged as `6284d79`; see "Review findings and resolution".

## Scope and acceptance criteria
Board: "Workspace builds; formatter, lint and test commands run in Linux CI; module interfaces documented."

In scope: the Cargo workspace, an empty documented module for every later task, a stub `vertex` command with tests, and the CI workflow.
Out of scope: any compiler logic, the real command-line parser (VTX-010) and the conformance runner (VTX-010 and VTX-011).

## Specification and ADR references
- `docs/specification/language-v0.1.md` section 6.3: exit statuses 2 and 3, used by the stub.
- `docs/architecture/compiler.md`: the pipeline, and "CLI owns filesystem operations".
- `orchestration/PLAYBOOK.md`, "Continuous integration": the commands CI runs.
- `orchestration/tasks/board.json`: the `allowed_paths` that the directory layout follows.

## Implementation and files changed
| Path | What it is |
| --- | --- |
| `Cargo.toml`, `Cargo.lock` | Workspace of two packages, shared package fields and lints. No external dependency |
| `compiler/Cargo.toml`, `compiler/lib.rs` | Library `vertex-compiler`. The crate root is `compiler/lib.rs`, and it declares every module |
| `compiler/<module>/mod.rs` | Nine modules, documentation only: `diagnostics`, `lexer`, `ast`, `parser`, `types`, `semantic`, `ir`, `codegen/x86_64`, `codegen/elf` |
| `compiler/codegen/mod.rs` | Declares the two code generation modules |
| `tools/cli/` | Package `vertex-cli`, binary `vertex`: a stub and three tests that run the built binary |
| `.github/workflows/ci.yml` | Two jobs: Rust checks, and board validation |

### Why the modules are directories beside `lib.rs`
The board gives each task paths such as `compiler/lexer/` and `compiler/codegen/elf/`.
With the usual `compiler/src/` layout those paths would not exist, and every task would need its paths widened.
`[lib] path = "lib.rs"` makes the board's paths the real ones.

`compiler/lib.rs` and `compiler/codegen/mod.rs` already declare all nine modules, so no later task edits a file that another task also edits.
A task adds files and unit tests inside its own directory; `mod.rs` there is its to change.
This closes discrepancy 13 of the VTX-001 handoff.

### The stub command
- No arguments: usage text on standard error, status 2.
- Anything else: `vertex: internal error: the compiler pipeline is not connected yet (VTX-010)`, status 3.
- It writes with an ignored `writeln!`, not `eprintln!`. `eprintln!` panics when standard error is closed or its reader has gone, and the panic would turn the status into 101.

The stub does not parse `build` or `check`. That parser belongs to VTX-010, together with the two follow-ups from the review of pull request #8 (special-file output, and control characters in diagnostics).

### Continuous integration
Triggers: every pull request, and pushes to `main`. No secret is used and the token is read-only.

| Job | Steps |
| --- | --- |
| Rust | pinned toolchain 1.100.1, `cargo fmt --all --check`, `cargo clippy --workspace --all-targets --locked -- -D warnings`, `cargo test --workspace --locked`, `cargo doc --workspace --no-deps --locked` with `RUSTDOCFLAGS=-D warnings` |
| Task board | `python3 -I orchestration/check_board.py` |

The runner is `ubuntu-24.04`, which is x86-64 Linux, so later tasks can execute the programs they build.
`actions/checkout` is pinned to the commit of v7.0.1. The toolchain comes from the runner's own `rustup`, so no other third-party action runs.

## Decisions (accepted vs proposed)
All of these are proposed by this pull request. Merging it accepts them.

| # | Decision | Reason | Cost |
| --- | --- | --- | --- |
| 1 | One library crate with modules, not one crate per module | `compiler.md`: "split crates only when interfaces justify it" | A module cannot hide items from its siblings with crate privacy; `pub(crate)` and review do that |
| 2 | Modules are directories beside `compiler/lib.rs` | Board paths stay literal | The layout is unusual for a Rust crate |
| 3 | `unsafe_code = "forbid"` for the workspace | Nothing in v0.1 needs `unsafe`; tests run generated programs as child processes | A later need for `unsafe` is a reviewed change to the root `Cargo.toml` |
| 4 | `missing_docs = "warn"`, an error in CI | The acceptance criterion asks for documented interfaces | Every public item needs a doc comment |
| 5 | Clippy `cast_possible_truncation`, `cast_possible_wrap`, `cast_sign_loss` as errors in CI | `compiler.md` requires offsets and displacements to be checked before narrowing | Narrowing uses `try_from`, or a local `#[allow]` with a reason |
| 6 | Clippy `dbg_macro`, `todo`, `unimplemented` as errors in CI | They should not reach `main` | None expected |
| 7 | Toolchain pinned to 1.100.1 in CI, `rust-version = "1.100"` | One tested toolchain; it is the one on the primary's machine | Contributors need 1.100 or newer |
| 8 | Edition 2024 | Current edition | None |
| 9 | The CLI crate does not depend on the library yet | Cargo 1.100 warns about an unused dependency | VTX-010 adds the dependency when it calls the pipeline |
| 10 | Conformance fixtures stay data under `tests/conformance/`; their runner will be a Cargo integration test of the CLI crate in `tools/cli/tests/` | `cargo test --workspace` does not run a root `tests/` directory in a virtual workspace (discrepancy 14 of the VTX-001 handoff) | Not built here; recorded so VTX-010 and VTX-011 start from the same plan |

## Exact test commands and observed results
Host: Linux 7.0.0-43, x86-64, `cargo 1.100.1`, `rustc 1.100.1`.

```text
$ cargo fmt --all --check
(no output, exit 0)

$ cargo clippy --workspace --all-targets --locked -- -D warnings
    Finished `dev` profile [unoptimized + debuginfo] target(s)
(exit 0)

$ cargo test --workspace --locked
test a_command_reports_the_missing_pipeline_with_status_3 ... ok
test a_reader_that_has_gone_does_not_change_the_status ... ok
test no_arguments_is_a_usage_error_with_status_2 ... ok
test result: ok. 3 passed; 0 failed; 0 ignored
(exit 0; the library has no test yet)

$ RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps --locked
(exit 0)

$ /usr/bin/python3 -I orchestration/check_board.py
Validated 17 tasks; dependency graph is acyclic.
```

Checks of the checks:

- The three tests were written first and failed against an empty `main` (status 0 where 2 and 3 were expected).
- With `report` changed to `eprintln!`, `a_reader_that_has_gone_does_not_change_the_status` failed three runs out of three with status 101. With the ignored `writeln!` it passes.
- A probe function `pub fn probe(x: u64) -> u32 { x as u32 }` added to `compiler/types/mod.rs` made clippy fail with "casting `u64` to `u32` may truncate the value" and "missing documentation for a function". The probe was removed.
- With a stale `Cargo.lock`, `--locked` stopped the build.

### First CI run
Pull request #11, run 48202479460, at `c0b5944`: both jobs passed.
The runner installed `rustc 1.100.1 (20ddd0171 2026-11-25)`, the same toolchain as the local runs above, and reported the same three tests passing.

## Skipped tests and why
- No conformance or native end-to-end test exists yet; there is no compiler to run.

## Correctness/security review notes
- The workflow requests `contents: read` only, uses no secret, and checks out without persisting credentials. A pull request from a fork runs the same steps with the same read-only token.
- `actions/checkout` is referenced by commit, not by tag.
- The workspace has no external crate, so there is no supply chain beyond the toolchain.

## Known limitations and outstanding questions
- The repository's ruleset does not yet require the two CI jobs. Requiring them is a ruleset change, which is the owner's.
- `rust-toolchain.toml` would pin local builds too, but the repository root is outside this task's allowed paths. CI is the reference.
- The module documentation states each module's input, output and owner. It defines no Rust type; the interfaces between two owners (syntax tree, checked program, IR) are fixed by the tasks that write them, each reviewed by the other agent.

## Review findings and resolution
ChatGPT reviewed pull request #11 at `c0b5944` and approved it, accepting the ten decisions above.
It inspected the whole diff and verified CI run 48202479460; it did not run Rust locally.
It merged the pull request as `6284d79`.

One non-blocking note: the broken-pipe test lets the child win the race, so later command-line tests must force the write failure deterministically. That is carried to VTX-010.

The merge happened before the two corrections below were pushed, so they reach `main` through a follow-up pull request together with the board change to `done`.

A Claude subagent with fresh context read the change before the pull request was opened.
It is a same-vendor cross-check, **not** an independent review.
It reported no defect in the manifests, the workflow or the tests, and two inaccuracies in the module notes, both fixed in `b1d0d37`:

- `compiler/lexer/mod.rs` said decoding "rejects invalid UTF-8" without saying that the kind is `invalid-token`.
- `compiler/codegen/elf/mod.rs` and the table in `compiler/lib.rs` named VTX-005 as the only owner of `elf`; the board gives that directory to VTX-009 as well.

It also noted that `a_reader_that_has_gone_does_not_change_the_status` can pass without exercising the failure when the child writes before the parent closes the pipe. It cannot fail spuriously.

## Next ready tasks and blockers
When this is merged, VTX-004 (lexer and diagnostics, Claude) and VTX-005 (ELF writer and encoder, ChatGPT) are both startable and touch no common file.

## Owner approval if applicable
Not required. Engineering decisions are delegated (GOVERNANCE.md).
