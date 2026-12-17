# Engineering handoff — VTX-026, a standard stream closed when the compiler starts: the implementing step

Task ID: VTX-026
Primary: Claude (implementer agents), two in turn. The first wrote `480e75c` to `215b79d` (the tests, the amended test of the sources, the start, five more tests) and stopped at a usage limit on 2026-12-12. The second, from `215b79d`, rebuilt the drivers, wrote the comparison harness and its negative tests, ran the evidence and the mutation check, and wrote this file.
Reviewer: none yet on this step.
Branch: `feat/VTX-026-start`
Base SHA: `84e305b`, on `main`, where pull request #75 merged with W2 and W4 accepted. `main` has moved since (`e612d55`, Follow-up 4 among it); it is not merged into this branch, which is the coordinator's to do.
Head SHA: the commit that adds this revision; the coordinator records it.
Status: INTERIM, written while the evidence runs; each item below says whether it was run. Draft pull request #105; its CI cannot pass until pull request #106 merges and `main` is merged into this branch (below, "CI").

This file's earlier text, the handoff of the decision record's three steps (pull requests #67, #71 and #75), is in git at `84e305b`; ADR-0012's "Review" carries each finding of those steps and its answer.

## Scope and acceptance criteria
ADR-0012, "Follow-up" 5: the code, tests first, after step 3 (pull request #75) merged; the regression tests W4 lists, each shown to fail on today's command; the evidence W4 lists ("The evidence the implementing step must bring"), on the command as built here. The board's acceptance: the task is done when W2 has been accepted (it was, in #75) and the fix it names is merged with its tests and that evidence, so that issue #69 can be closed as verified. Closing #69 and #79, and for which states, is the coordinator's, after this merges.

## Specification and ADR references
- ADR-0012 W4 as merged at `84e305b`: the exception's text between its fences (lines 534 to 875), "What the amended test must newly refuse" (898), "The evidence the implementing step must bring" (956 to 961), "Regression tests" (963 to 968), "Every path the implementing step needs" (970 to 977); "The limitation for a user of v0.1" (1008 to 1041); "Follow-up" (1043 to 1059).
- W2 in `docs/specification/language-v0.1.md` section 6.3, as #75 applied it; ADR-0011 X3 as W4 amends it.
- `.claude/skills/vertex-task/SKILL.md`, "Rules that hold everywhere" (the one exception, in `vertex-xfsz`).

## Implementation and files changed
By the first agent, unchanged since:
- `tools/cli/xfsz/src/lib.rs` and `tools/cli/xfsz/Cargo.toml`, the source rules' `pinned.rs`, `rules.rs`, `rules_tests.rs` and `tools/cli/tests/unsafe_exception.rs`: the six files of `VTX-026-b2r-amendment.patch`, applied unchanged.
- `tools/cli/tests/source_rules/rules_start_tests.rs` (17 probes) and its `mod` line; `tools/cli/tests/start_limit.rs` (2 tests); `tools/cli/tests/start_namespace.rs` (1 test, 100 cases); `tools/cli/tests/start_where_dev_null_opens.rs` (5 tests).
- `tools/cli/src/report.rs`: the doc comment of `help`, as W4 words it; no code.

By the second agent, evidence only, under `docs/handoffs/evidence/`: the drivers `VTX-026-mx-case.sh`, `-mx-matrix.sh`, `-mx-run.sh` (E66's matrix), `-em-case.sh`, `-em-matrix.sh`, `-em-run.sh` (E1, E25), `-end.py`, `-secure.sh`, `-e67.sh` with `-preload-sock.c`, `-timing.c`, `-repro-run.sh`; the harness `VTX-026-streams.py`, its negative tests `-streams-negative.py`, `-cmp-rows.py`, `-against-e66.py`; the mutation list `-mutations.json`.

`git diff --stat 215b79d HEAD -- tools compiler Cargo.toml Cargo.lock`: pending (expected empty).

## Tests written before the code, and their failures
The first agent's commits are in that order: `480e75c` the tests, `ac8cd93` the amended test of the sources, `c7b1b69` the start, `215b79d` five tests more. I ran each again on 2026-12-17 in a scratch worktree with a detached HEAD (`wt-mut`), `CARGO_TARGET_DIR` its own, under `orchestration/capped`, one build job, one test thread; the logs are in `try-094/logs/` (below, "Where").

| At | What it is | Command (`… cargo test --locked -p vertex-cli --no-fail-fast` and) | Observed | Log |
| --- | --- | --- | --- | --- |
| `480e75c` | the tests, today's command and today's rules | `--test start_limit --test start_namespace --test unsafe_exception` | `start_limit` 0 passed, 2 failed: `check ok.vtx` and `--help`, `Run { status: None, signal: Some(6) }` against `(Some(2), None)`. `start_namespace` 1 failed: the namespace was made ("unshare -r -m made the namespace, and /dev in it holds no /dev/null"), "82 of 100 cases differ", each found `134`. `unsafe_exception` 142 passed, 17 failed: the 17 probes of `rules_start_tests.rs`. Exit 101 | `tests-first-480e75c.txt` |
| `ac8cd93` | the amended test of the sources, today's exception | `--test unsafe_exception --test start_limit` | `unsafe_exception` 158 passed, 1 failed: `the_exception_is_the_pinned_text`, "item 1 … not the pinned text, byte for byte" for `lib.rs` and `Cargo.toml`; the 17 probes pass. `start_limit` 2 failed as above. Exit 101 | `tests-first-ac8cd93.txt` |
| `c7b1b69` | the start | `--test unsafe_exception --test start_limit --test start_namespace` | 159, 2 and 1 passed; the namespace made. Exit 0 | `tests-first-c7b1b69.txt` |
| `480e75c` with `215b79d`'s `start_where_dev_null_opens.rs` copied in, untracked, then removed | the five tests on today's command | `--test start_where_dev_null_opens` | 5 passed. Exit 0. By design: where `/dev/null` opens, B2R leaves each descriptor to the runtime, so these pass before W4 and after it. They are not W4's regression tests; they catch two defects of the start that passed every other test at `c7b1b69` (the first agent's commit message; my mutation run shows them caught, below) | `tests-where-dev-null-opens-on-480e75c.txt` |

The first run at `480e75c` named `--test start_where_dev_null_opens`, which does not exist there; cargo refused it (exit 101) and the run was repeated without it; both are in the log.

Which expectations were written before the implementation existed: every expected status and line of `start_limit.rs`, `start_namespace.rs` and `rules_start_tests.rs` (committed at `480e75c`, before `c7b1b69`'s start; W4 gives them); the five tests of `215b79d` were written after the start, from E66's rows, and pass on both. Of the second agent's work, the expectation in the header of each driver, and the expected status and text of each of the 21 negative tests, were written before that driver or the harness was first run; where one was corrected before the first run, "Review findings" says so.

## Exact test commands and observed results
Pending: the evidence table, the mutation table and `orchestration/checks.sh`.

## CI
- Draft pull request #105's first CI run, on `215b79d` (run 50066545664), as the coordinator reports it: `start_namespace` failed with `unshare: write failed /proc/self/uid_map: Operation not permitted`; the test targets before it passed, `limit` and `start_limit` among them; the targets after it, the other crates and the later steps did not run, because `cargo test` stops at the first failing target. Nothing more about CI is claimed here: not that every other test passed in CI.
- The cause the coordinator gives: Ubuntu 24.04's AppArmor restriction on unprivileged user namespaces. Pull request #106 (`19664b1`) adds a CI step that sets `kernel.apparmor_restrict_unprivileged_userns=0` and runs `unshare -r -m true`; its own run passed that step (run 50067250295). Until it merges and `main` is merged into this branch, CI cannot pass here. Whether `start_namespace` itself passes in CI, the `tmpfs` on `/dev` included, is not shown yet. I did not touch `.github/`.
- Two findings of this step, as W4 is written. W4's "Every path the implementing step needs" does not list `.github/workflows/ci.yml`, which the namespace test turned out to need. W4 asked that the runners be probed before the implementing step; the probe was this step's own first CI run, which W4's next clause covers: the step reads the test's line in its first CI run's log and stops and reports to the coordinator if the namespace was refused. It was refused, and the coordinator has the report.

## Known limitations and outstanding questions
Pending: the limitation statement once fixed, and what is not done.
