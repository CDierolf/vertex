# Engineering handoff: VTX-033, the harness fast path

Task ID: VTX-033
Primary: Claude (vertex-implementer agent; since 2026-12-31 a session in the implementer's role)
Reviewer: a Claude reviewer agent, same-vendor agent review, then ChatGPT's formal GitHub review of the same head (`GOVERNANCE.md`, "Review and merge"). Neither has seen this head.
Branch: `feat/VTX-033-fastpath`, pull request #103
Base SHA: `b8ce4aad342f21a6038f2b4a90e5e231c8bffaf4`; `main` at `50e46b99d7c9d94887d6653f38ed7b7ca2fd3f66` is merged in by `bb5036a`
Head SHA: the commit that adds this revision of the file, named in the report to the coordinator, since this file cannot hold its own SHA. The code, tests and manual are @@CODEHEAD@@.
Status: answers every finding of the reviews at `ba5471d` and the prober's report at `853b3dd`. Waits for the prober's second run, then for both reviews.

## Who wrote what
Claude wrote the change, except these parts, which are ChatGPT's. The branch starts from ChatGPT's archive, committed byte for byte in `df81878`, and `git blame -s -w -M -C -C -C` still gives that commit:
- 73 of the @@LINES@@ lines of `orchestration/fastpath.py`, 50 of them not blank. The largest pieces are in `class Store`: `__init__`, `close`, `__enter__`, `__exit__` and the frame of `_transaction`. The others are single lines: the shebang, seven imports and `from __future__`, `ROOT`, the check of `slots` in `plan`, the signature and last lines of `main`, `return 2 if issues else 0` in `_gate`, and returns, `try`, `raise` and `continue` lines in other functions;
- 12 of the lines of `orchestration/FASTPATH.md`: blank lines, code fences and `mkdir -p "$HOME/.local/state/vertex-fastpath"`;
- one line of `orchestration/tests/test_cli.py`, `with self.subTest(path=path), self.assertRaises(ValueError):`.

Blame finds text, not ideas: the shape of the program is the archive's too ("What was read, kept, changed and dropped"). ChatGPT's reviews also changed the program, as findings and not as code. `GOVERNANCE.md` therefore asks that the pull request name these parts and that a Claude reviewer that wrote none of them approve them in a posted verdict; then ChatGPT's formal review of the whole counts.

**Where it was run.** Since #90 (`cc4eae2`, 2026-12-23) no agent runs an unmerged change with the other vendor's code on the owner's machine (`GOVERNANCE.md`, "Where a branch may run"). The suite was nevertheless run twice there on 2026-12-31, at `853b3dd` and at `bb5036a`, 104 tests, OK, under `orchestration/capped`, before the implementer checked that rule against this branch. It has not been run there since. The later results below are from CI.

## Scope and acceptance criteria
The board object holds the full acceptance (issue #100). Each criterion, and where it is shown:

| Criterion | Shown by |
|---|---|
| reads `board.json` and never writes it | `test_cli Command.test_the_live_board_is_never_written` (bytes, mtime and inode unchanged after every action), `test_board TheRealBoard.test_live_board_validates_and_is_not_written` |
| plans at most three tasks, never two with overlapping `allowed_paths`, never one the board does not mark ready | `test_plan` (32 tests), hand-written plans for the frozen real board |
| claims, results and recovery in SQLite outside the repository; two failed rounds end in blocked | `test_store` (@@STORE@@ tests, among them three multi-process races), `test_cli StatePath` |
| the vertex-merge gate over handed evidence, as advice only | `test_gate` (16 tests), `test_cli Command.test_gate_command`; nine lines since #90 |
| no model, no code run, no network, no GitHub writes, no merge | `test_cli NoSideEffects` (static: allowed imports, forbidden names, `os` only for `umask`, one `sqlite3.connect`) |
| board.json wins where it and the store disagree | `test_plan TheStoreAndTheBoard` (14 tests); a blocked claim is released only while `board.json` marks its task ready or in progress (`test_store ReleaseFromBlocked`, 7 tests). A live lease keeps its lane and paths all the same (R103-GPT-1) |
| refuses every board `check_board.py` refuses; today's board passes both; every extra refusal listed | `test_board AgreementWithCheckBoard` (97 cases with both verdicts written by hand, 120 seeded random edits of the real board); the corpus's 49 cases beyond `check_board.py` are in FASTPATH.md, "The board", and below. They are examples of each kind, not every such board |
| every claim in FASTPATH.md covered by a test or stated as not covered | FASTPATH.md names the test for each claim. All @@NAMED@@ tests it names exist, and the counts it gives are right, checked by a script against the test files' syntax trees |
| test first, against the real board | `ddf73ce`, `441e97c`, `887d354`, `8b76bec`; see "Exact test commands" |
| the measurements #100 asks for, observed or not yet available | "Measurements" below |

The following are not in this task: wiring into `checks.sh`, CI or the skills (`integration.patch` from the archive is not applied); VTX-027's decision; ChatGPT's review.

## Specification and ADR references
No language specification or ADR is involved. The task rests on:
- `orchestration/PLAYBOOK.md`: at most three agents, and the task states.
- `orchestration/check_board.py`: the board's rules.
- `.claude/skills/vertex-merge/SKILL.md`: the nine gate lines, as they stand on `main` since #90.
- `GOVERNANCE.md`: which files are the owner's, what the owner's approval is, whose review counts, and where a branch may run.
- `CODE_REVIEW.md`.
- Issues #100 and #99, read with `gh issue view`, read-only.

## Implementation and files changed
| File | Lines | What |
|---|---|---|
| `orchestration/fastpath.py` | 799 | the program |
| `orchestration/FASTPATH.md` | 261 | its manual, each claim tied to its test |
| `orchestration/tests/support.py` | 123 | shared fixtures; runs a copy of `check_board.py` beside a case's board |
| `orchestration/tests/test_board.py` | 286 | agreement with `check_board.py`, the real board, limits |
| `orchestration/tests/test_plan.py` | 275 | planning |
| `orchestration/tests/test_store.py` | 384 | claims, races, rounds, idempotency, recovery, schema |
| `orchestration/tests/test_gate.py` | 192 | the gate |
| `orchestration/tests/test_cli.py` | 212 | the command, the state path, no side effects |
| `orchestration/tests/board-b8ce4aa.json` | 685 | the board at the base, frozen; SHA-256 `91aeeaa1…1ecc` |

Commits:
1. `df81878`: the archive's three files, byte for byte.
2. `ddf73ce`: the tests, written before the rewrite; the archive's `test_fastpath.py` is deleted.
3. `bafd3bf`: the rewrite.
4. `77c5e9b`: the manual.
5. `d6f042e`: two tests the mutation run showed missing.
6. `79f5eed`: overlap in one sorted pass.
7. `c79177f`: this handoff.
8. `ba5471d`: the coordinator's board commit; the reviewed head.
9. `441e97c`: review R103's tests, written before its fixes.
10. `c802a32`: the release from blocked, and control characters of the C1 range refused in paths.
11. `05d6e2c`: the manual after the review.

### What was read, kept, changed and dropped
I read all of the archive before running any of it: `fastpath.py` (641 lines), `tests/test_fastpath.py` (391 lines, 26 tests), `FASTPATH.md`, `QA.md`, `tests-log.txt` and `integration.patch`. The checksums matched `SHA256SUMS.txt`. Its 26 tests pass on this repository. Then a probe of mine, run under `capped`, confirmed ten defects:
- **P1:** a board without `proposed_reviewer` is accepted, though `check_board.py` refuses it.
- **P6:** a candidate without a title is accepted, though `check_board.py` refuses it.
- **P5a:** a status that is a list raises TypeError.
- **P5b:** a chain of 1500 raises RecursionError.
- **P2:** `plan` ignores tasks in progress. It planned X beside RUN, whose paths X overlaps.
- **P3a:** a claim never ends. Once A, B and C are done on the board, D still cannot be claimed.
- **P3b:** `needs_reconcile` cannot be left.
- **P4a:** the gate passes with a failing job outside `required_checks`.
- **P4b:** the gate refuses `admin_bypass`, which vertex-merge's own `--admin` merge reports.
- **P4c:** the gate accepts the number 1 as a reason.

Kept:
- The shape: `validate`, `plan`, a SQLite `Store`, and `gate_issues` as advice (`CANDIDATE_ONLY` or `BLOCKED`).
- `BEGIN IMMEDIATE` transactions.
- Duplicate JSON keys refused.
- A random claim token, versioned compare-and-swap, idempotency keys and append-only event triggers.
- Leases parked as `needs_reconcile` and never taken over.
- `new_revision` voiding the old head.
- `review_approved_reported` as a report, not an approval.
- The state file outside the repository.
- The CLI's `validate`, `plan`, `claim`, `event`, `recover` and `gate`.

Changed:
- **Board validation:** everything `check_board.py` checks, and stricter (fixes P1, P6, P5a).
- **Dependency walk:** iterative, with a chain limit of 256 (P5b).
- **Planning:**
  - Open board tasks hold lanes and paths (P2).
  - Store claims are read next to the board, and the board wins (P3a).
  - Ready tasks are ordered by id, since the board has no `priority`.
- **Rounds:** a release from `needs_reconcile` (P3b), and a re-claim under a new token as the next generation, with failed rounds kept.
- **Leases:** renewed by every accepted event.
- **The gate:** rewritten to exactly the eight lines of vertex-merge (P4a to P4c).
  - Its inventions are dropped: policy digest, `branch_protection`, `admin_bypass`, draft and state, and `required_checks`.
  - Line 3's exception for commits that touch only the board and the handoff is supported.
  - Lines 6 and 8 also follow the changed files, not only the caller's flags.
- **Overlap:** one sorted pass instead of every pair (see "Measurements").
- **The store path:** refused inside any git checkout, not only this one.
- **A new store's mode:** 0600.
- **Journal mode:** SQLite's default instead of WAL. WAL leaves `-wal` and `-shm` files beside the store, and three processes gain nothing from it.

Dropped:
- `priority`.
- The PR-stall snapshot summary. It would need GitHub data handed in; I measured stalls read-only instead.
- Token metadata and `usage_observed`. Nothing reports tokens to it, and the 800-line limit forced a cut.
- The claim-to-test-start latency. It is not the waiting time #100 names, and the line limit applied here too.
- `metrics`, folded into `status`.
- `QA.md` and `tests-log.txt`, which are outside the allowed paths.

### The archive's tests and their successors
| Archive test | Successor |
|---|---|
| disjoint_parallel_order_and_cap | `test_plan Lanes.test_three_at_most_in_id_order_whatever_the_board_order` |
| explicit_priority_then_id_stability | dropped with `priority`; id order in the same test |
| blocked_and_spec_backlog_never_dispatch | `WhatIsNeverPlanned`, `TheBoardAtTheBase` |
| path_component_overlap | `Overlap.test_by_whole_segments`, `Overlap.test_a_second_computation_agrees` |
| actual_board_conflicting_paths, existing_main_board_if_present | `TheBoardAtTheBase` (frozen board), `AnyBoard` (live board) |
| invalid_dependency_cycle_duplicate_and_self_review, unmet_dependency_and_invalid_task_state, path_escape_and_invalid_slot, duplicate_json_keys_rejected | the `test_board` corpus, `Lanes.test_fewer_slots` |
| claim_rejects_backlog_and_unmet, parallel_claims_lock_overlapping_paths_and_cap | `test_store Claims` |
| cross_process_claim_race | `Race`, both tests (the archive's raced one task once) |
| changed_head_retries_and_idempotency, review_report_not_approval_or_merge | `Rounds`, `Idempotency` |
| recovery_parks_expired_claim_without_stealing, restart_persistence_and_event_log | `Recovery` |
| schema_version_and_append_only_triggers | `Schema` |
| start_latency_and_review_cycle_metrics | `Stats.test_rounds_per_task` (the latency is dropped) |
| redacted_usage_and_gate_snapshot_separation | dropped with token metadata |
| stalled_prs_and_recent_review_blocked | dropped with the stall summary |
| the five MergeGateTests | `test_gate TheGate` |

## Decisions (accepted vs proposed)
All of these are proposed. No decision record was written; VTX-027 is where the harness decides about this tool. These are the ones a reviewer should question:
1. Two failed rounds count tests and review together, in any mix. The acceptance's "two failed rounds of tests or review" also reads as two of each kind (see the gaps).
2. A blocked claim accepts no event, and its task cannot be claimed while it is blocked; the plan says "escalate". Since review R103-4, `board.json` decides what comes next. The store releases a blocked claim, with a recorded reason, only while `board.json` marks its task `ready` or `in_progress`; any other status, or no such task, refuses it. After that release the task's failed rounds count afresh, so a new claim has two rounds again; the events keep the old rounds, and `status` counts them. A release from `needs_reconcile` keeps the failed rounds, because a lease running out says nothing about the work. Question: whether the rounds should count afresh, and whether `in_progress` belongs beside `ready`. That pair is the coordinator's instruction.
3. `in_progress`, `independent_review`, `validation` and `awaiting_approval` hold a lane; `blocked` does not.
4. Ready tasks are chosen greedily in id order, not as the largest set that could run together.
5. Line 4 treats a skipped CI job as not passed.
6. The owner's files for line 6: `GOVERNANCE.md`, `AGENTS.md`, `CODE_REVIEW.md`, `PILLARS.md`, `LICENSE`, `CLAUDE.md`, the vertex-merge and vertex-review skills, and the vertex-reviewer agent. This is my reading of GOVERNANCE.md's "the harness's rules about review and merging".
7. Line 8 counts a change as code when any file lies outside `docs/`, is not Markdown, and is neither `LICENSE` nor `board.json`.
8. Head and base SHAs are not compared with the board, which records them abbreviated.
9. The refusals beyond `check_board.py` (FASTPATH.md, "The board"; 49 cases in the corpus, 36 before review R103-2). They are examples of each kind, not every such board. In short:
   - a duplicate key;
   - `schema_version` other than the integer 1, `NaN` included;
   - non-list `tasks`, `depends_on` or `allowed_paths`;
   - ids that are not text, `true` and fractions included, and any id with a lone surrogate, a finished task's included;
   - missing or empty `allowed_paths`, and paths that are not text;
   - paths that are absolute, climb, or contain `.`, empty segments, backslashes, control characters (C0, DEL and C1) or lone surrogates;
   - a primary or reviewer that is not text, is empty, or holds a lone surrogate;
   - any title missing, empty or not text, on any task;
   - chains longer than 256.
10. A `blocker` of any value but null blocks, `""`, `false` and `0` included. This is not new; review R103-3 asked for a test.
11. Paths also refuse the C1 control characters, U+0080 to U+009F. FASTPATH.md already said control characters were refused, and these were let through. Review R103-3 found DEL untested; this goes slightly further than it asked.

## Exact test commands and observed results
All runs used Python 3.13.7 and SQLite 3.46.1, from the worktree, with temporary files under the scratchpad:

```sh
TMPDIR=/tmp/claude-1000/s/949422902579/scratchpad/t33 VERTEX_SECONDS=300 \
  orchestration/capped python3 -I -B -m unittest discover -s orchestration/tests
```

- **Before the rewrite**, at `ddf73ce` with the archive's `fastpath.py`: 54 tests ran, with 33 failures and 89 errors (subtests included). `test_store` stopped at import, on `fastpath.Refused`. No failure was on `check_board.py`'s side: every verdict written for it held.
- **The archive's own tests**, on this repository: 26 tests, OK.
- **Before review R103**, at `79f5eed`: 83 tests, OK, in 6.5 s.
- **Review R103's tests before its fixes**, at `441e97c`: 93 tests, with 34 failures and 16 errors (subtests included). All were in the C1 range and the release from blocked. The tests for R1 to R6 and R10 and the 13 new corpus cases passed: they pin behaviour the code already had.
- **Final**, at `c802a32`: **93 tests, OK, in 6.7 s**.

Expected results written before the code, in `ddf73ce`:
- every verdict pair of the board corpus;
- every plan of the frozen board;
- the store's states and refusal reasons;
- every gate line;
- the CLI's outputs.

Tests changed after `ddf73ce`, each said here:
- `test_cli`: the action `metrics` became `status`, with the same expected values. The duplicate entry this left in one list was removed.
- `test_store`: `Metadata` was removed with token metadata, `usage_observed` left one list of events, and `tokens_reported` left one assertion.
- Written after the code:
  - `test_cli Command.test_a_new_store_is_its_owners_alone_and_the_umask_comes_back`. It fails when the umask is weakened; checked once by hand.
  - Two cases the mutation run showed missing: a key reused at a new head, and later commits to documents other than the handoff.
  - `test_plan Overlap.test_a_second_computation_agrees`, which compares overlap with its definition on 3000 seeded pairs.
- Written for review R103, before its fixes, in `441e97c`. No existing assertion changed.
  - 13 corpus cases in BEYOND, and `test_board Limits.test_every_control_character_is_refused_in_a_path`.
  - `test_plan WhatIsNeverPlanned.test_a_blocker_is_any_value_but_null` (R6), `TheStoreAndTheBoard.test_a_claim_blocked_in_both_is_no_disagreement` (R1), and one assertion added to `TheStoreAndTheBoard.test_a_claim_on_a_ready_task_holds_it` (R2).
  - In `test_store`: the reviewer's R10 case in `Idempotency.test_a_key_reused_for_something_else`, one assertion in `Recovery.test_expired_claims_are_parked_and_never_taken_over` (R3), and the class `ReleaseFromBlocked` (6 tests, R103-4).
  - Two paths in `test_gate TheGate.test_code_follows_the_changed_files` (R4), and `test_cli Command.test_release_from_blocked_follows_the_board` (R103-4).

### Hand mutation
Each mutant is one changed line in `fastpath.py`. The driver applies it, runs the whole suite under `capped`, and restores the file with `git checkout`. The tree was clean before and after. The final run was on `c802a32`, with the suite of `441e97c`: 41 mutants, 40 killed, and M15 survived, equivalent (below). The reviewer's R1 to R11 are in it, adapted to the current lines. R5 is M05c here, R8 is M16, and R7, R9 and R11 were killed before as well.

| Mutant | Result | Killed by |
|---|---|---|
| M01 `MAX_LANES = 4` | killed | 10 tests, Lanes, Race |
| M02 blocked only after a third failure | killed | 9 tests, Rounds |
| M03 `awaiting_approval` holds no lane | killed | Lanes (2) |
| M04 overlap one way only (on `bafd3bf`; the line is gone since `79f5eed`) | killed | 14 tests |
| M04a overlap stack never forgets | killed | 25 |
| M04b overlap within one list | killed | 23 |
| M04c overlap without the closing slash | killed | Overlap (2) |
| M04d overlap pops once | killed | `test_a_second_computation_agrees` only |
| M05 `.` segment allowed | killed | the corpus |
| M05b the C1 range let through | killed | corpus, `Limits.test_every_control_character_is_refused_in_a_path` |
| M05c DEL let through (the reviewer's R5) | killed | the same two |
| M06 `>` for `>=` in "no free lane" | killed | 8 tests |
| M07 a claim on a done task still holds | killed | TheStoreAndTheBoard |
| M08 a claim on a backlog task holds | killed | TheStoreAndTheBoard |
| M09 chain limit off by one | killed | Limits, corpus |
| M10 a ready task may wait on unfinished dependencies | killed | corpus, random edits |
| M11 a lease is good at its last second | killed | Recovery |
| M12 idempotency ignores heads | survived on `bafd3bf`, killed since `d6f042e` | Idempotency |
| M13 recover re-parks parked claims | killed | Recovery |
| M14 a blocked claim released whatever the board says | killed | `Rounds.test_blocked_accepts_nothing`, `ReleaseFromBlocked`, the CLI |
| M14b release from blocked keeps the failed rounds | killed | `ReleaseFromBlocked` (2) |
| M14c release from parked resets the failed rounds | killed | `ReleaseFromBlocked.test_a_parked_claim_keeps_its_failed_round`, Recovery |
| M14d release from blocked while the board says in review | killed | `ReleaseFromBlocked.test_refused_while_the_board_says_otherwise` |
| M14e the reason not recorded | killed | `ReleaseFromBlocked.test_released_while_the_board_marks_it_ready_or_in_progress` |
| M14f no reason needed | killed | `ReleaseFromBlocked.test_a_reason_is_required`, Recovery |
| M15 compare-and-swap with `version>=?` | **survived** | (equivalent, below) |
| M16 later commits may touch any document | survived on `bafd3bf`, killed since `d6f042e` | TheGate |
| M17 a skipped CI job passes | killed | TheGate |
| M18 owner files ignored without the flag | killed | TheGate (9) |
| M19 a sibling checkout accepted as state path | killed | StatePath |
| M20 duplicate keys overwrite | killed | corpus |
| M21 a lone surrogate passes | killed | corpus |
| M22 only failed tests count as rounds | killed | Rounds (3) |
| R1 blocked in both reported as a disagreement | killed | `TheStoreAndTheBoard.test_a_claim_blocked_in_both_is_no_disagreement` |
| R2 the plan does not skip a claimed ready task | killed | `TheStoreAndTheBoard.test_a_claim_on_a_ready_task_holds_it` |
| R3 a parked claim never reports its lease run out | killed | `Recovery.test_expired_claims_are_parked_and_never_taken_over` |
| R4 line 8: `docsx/` counts as documents | killed | `TheGate.test_code_follows_the_changed_files` |
| R6 an empty or false blocker does not block | killed | `WhatIsNeverPlanned.test_a_blocker_is_any_value_but_null` |
| R7 `owner_reserved` may be any non-null value | killed | `TheGate.test_each_line` |
| R9 overlap counts a side once | killed | `Overlap.test_a_second_computation_agrees` |
| R10 idempotency ignores the next head | killed | `Idempotency.test_a_key_reused_for_something_else` |
| R11 the state directory need not exist | killed | `StatePath.test_outside_every_checkout` |

M15 is equivalent. Every `_swap` reads its row inside the same `BEGIN IMMEDIATE` transaction in which it writes, so the version cannot have moved, and `=` and `>=` select the same row. The check guards against a future caller that reads outside the transaction; no test can reach it today.

**Second computation (vertex-merge line 8).** GOVERNANCE asks for one written from the specification by an agent that has not read the implementation. No test here is one. I wrote `test_plan Overlap.test_a_second_computation_agrees` after the code, having read it. It compares overlap with its definition, but it is not a second computation in that sense (review R103-1).

For board validity, `check_board.py` predates the fast path and was written without it, and the agreement tests compare the two in the direction the acceptance names. Whether that counts is the reviewer's call.

For `plan()` and the transition table, a prober agent that has not read `fastpath.py` writes a second computation from FASTPATH.md, at the coordinator's request:

> PROBER RESULT: to be filled in by the coordinator.

For the gate there is none: its lines restate vertex-merge's text, and the second check is vertex-merge itself, done against GitHub.

### `orchestration/checks.sh`
- **At `79f5eed`:** run once, logged to `/tmp/claude-1000/s/949422902579/scratchpad/try-033/checks1.log`. It exited 0.
- **After review R103, at `05d6e2c`:** run once, with `TMPDIR=/tmp/claude-1000/s/949422902579/scratchpad/t33`, short because of the Unix socket path limit the reviewer hit. Logged to `/tmp/claude-1000/s/949422902579/scratchpad/try-033/checks2.log`. It exited 0.

Both times every check printed `pass`: before cargo, format, lint, test, test of the sources, documentation, no doctests, task board, harness. The second run noted one uncommitted file, this handoff. It is documentation only, and the code it checked is `05d6e2c`'s. `target/` (536 MB) was removed after each run.

`checks.sh` does not run `orchestration/tests/`; wiring it in is the integration PR's.

### Measurements
Each is observed, under `capped`, with `/usr/bin/time`, unless it says otherwise.

| Board | validate | plan | peak RSS |
|---|---|---|---|
| the real board (33 tasks) | 0.04 s | 0.04 s | 23 MB |
| synthetic, 1000 tasks | 0.04 s | 0.05 s | 24 MB |
| synthetic, 4000 tasks | 0.07 s | 0.09 s | 27 MB |
| synthetic, 16000 tasks (3.4 MB) | 0.16 s | 0.22 s | 41 MB |

- **The synthetic boards** have chains of 200, every task done except 60 ready ones, and 3 planned and 57 queued in each. An earlier run of mine linked the chains, so those boards were refused on the chain limit; those numbers are discarded.
- **Two tasks of 1000, 2000 and 4000 paths each:** planning took 1.5, 6.0 and 24.5 s with the pairwise overlap, and takes 0.05 s (1000) and 0.08 s (4000) with the sorted pass. It takes 0.20 s at 16000 paths each.
- **Planning is still not linear in one case:** every ready task that waits for a lane while one is free is compared with the tasks holding lanes. A board where thousands of ready tasks each conflict with a task declaring thousands of paths costs ready × paths × log(paths). Not measured. Real tasks declare at most 5 paths.
- **Today's board**, on `main` at `84e305b`, planned at 2026-12-12T03:36Z: VTX-026 (`independent_review`) holds one lane of three, nothing is ready, nothing is planned, and VTX-012, VTX-031 and VTX-033 await authorization.
- **Test suite:** 93 tests in 6.7 s (83 in 6.5 s before review R103).
- **Open pull requests**, read with `gh pr list`, read-only, at 03:36Z: #90 idle 6.6 h, #92 idle 0.5 h, #93 idle 0.5 h. None was idle over 24 h.
- **Not yet available:**
  - time a task waits for an agent (the board records no time at which a task became ready);
  - throughput (no window of real use);
  - tokens and context (not recorded);
  - review cycles from the store's history (the store has not yet been used for real work);
  - worker idle time.

## Skipped tests and why
None are skipped. These are not covered by a test, as FASTPATH.md says:
- other locales;
- lock waits over 10 seconds;
- network file systems;
- clock jumps;
- symlinks in allowed paths;
- a blocked claim against board statuses other than `ready` and `blocked`, in the plan;
- a board the fast path refuses, given to `release` of a parked claim.

The no-side-effects test is static: a call spelled some other way would pass it.

## Correctness/security review notes
- The claim token is the only secret. It lives in the store, which is created 0600, and in the `claim` command's output.
- SQL is parameterised. The one formatted statement, `_swap`, interpolates column names written in the source, never input.
- The program trusts its own source and the board it reads; FASTPATH.md says to run it from `main`.
- Paths are a lexical lock, not a sandbox.
- The races passed on each of the 10 full runs I made of the unmodified code. They also passed on every run of the three mutation runs except those of M01 and M06, the two mutants that change the lane count. Their flakiness was not measured.
- Unchecked: Python other than 3.13.7, SQLite other than 3.46.1, and operating systems other than this Linux.

## Known limitations and outstanding questions
These are the places where the documents did not decide, and the choice made for each:
1. "Two failed rounds of tests or review": together, or two of each kind? I chose together.
2. Who lifts a blocked claim, and how? Nothing is said. Since review R103-4 the store releases one only while `board.json` marks its task ready or in progress, and records the reason. Who changes `board.json` is the playbook's business. Whether the rounds then count afresh is my choice (decision 2).
3. Which board statuses hold one of the playbook's three agent slots? The playbook does not map them. I chose the four statuses in decision 3.
4. Does a skipped CI job count as passed for line 4? "Every job passed" decides no for a job that ran and was skipped. I chose no.
5. Which files are "the harness's rules about review and merging" (GOVERNANCE.md)? The list in decision 6 is my reading.
6. How a task's `base_sha` relates to a claim's base: the board abbreviates it, so nothing is compared.

## Review findings and resolution
Claude reviewer agent at `ba5471d`: CHANGES REQUESTED. The coordinator's dispositions are the last comment on #103.
- **R103-1 (P2, blocking):** no second computation meets GOVERNANCE's definition. The coordinator dispatches a separate prober agent, one that has not read `fastpath.py`, for `plan()` and the transitions. My part is the line-8 paragraph under "Hand mutation". It no longer calls `test_a_second_computation_agrees` a second computation, says it was written after the code, and leaves a placeholder for the prober's result. Open until the coordinator fills it in.
- **R103-2 (P3):** the reviewer's cases are in the corpus's BEYOND list (13 new cases, 49 in all, with the probe's other splits) and in FASTPATH.md's table. "Exactly" now covers the corpus only. The message claim now reads: a refusal about one task names it, and a refusal about the whole board names none. Commits `441e97c` and `05d6e2c`.
- **R103-3 (P3):** each of R10, R6 and R5 has a test that kills it. R1 to R4 are tested rather than argued. All seven are killed in the final mutation run (table above). Testing R5 showed the C1 range let through, against FASTPATH.md's word; it is now refused (`c802a32`, decision 11). Commit `441e97c`.
- **R103-4 (P3):** the store releases a blocked claim, with a recorded reason, only while `board.json` marks its task `ready` or `in_progress`. Its rounds then count afresh. FASTPATH.md ("Rounds", "Recovery") and decision 2 say so. The tests were written first in `441e97c`, and the code is `c802a32`. The reviewer's `BlockedIsForever` reproduction is adapted, not committed: `ReleaseFromBlocked` starts from the same blocked claim and asserts the new behaviour.

## Next ready tasks and blockers
- The integration PR, for the owner: `checks.sh`, CI and the coordinator's skills.
- VTX-027's decision record, which keeps, changes or rejects this tool.
- ChatGPT's cross-vendor review, which the acceptance names as part of done.

## Owner approval if applicable
None for this change: it touches no governance file. Wiring the tool into the harness is the owner's decision, in its own pull request.
