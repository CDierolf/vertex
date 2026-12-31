# Engineering handoff: VTX-033, the harness fast path

Task ID: VTX-033
Primary: Claude (vertex-implementer agent; since 2026-12-31 a session in the implementer's role)
Reviewer: a Claude reviewer agent, same-vendor agent review, then ChatGPT's formal GitHub review of the same head (`GOVERNANCE.md`, "Review and merge"). The first has read `4040c4d` and found nothing that blocks; neither has seen this head.
Branch: `feat/VTX-033-fastpath`, pull request #103
Base SHA: `b8ce4aad342f21a6038f2b4a90e5e231c8bffaf4`; `main` at `50e46b99d7c9d94887d6653f38ed7b7ca2fd3f66` is merged in by `bb5036a`, and at `5ad30dd441ea48c29c5a6ba00df998f90cb80065` by `ff867d9`
Head SHA: the commit that adds this revision of the file, named in the report to the coordinator, since this file cannot hold its own SHA. The program is `04dd3ce`'s; the tests and the manual are `bc2b28c`'s.
Status: answers every finding of both reviews at `ba5471d` of the prober's report at `853b3dd`, of the reviewer agent's report at `4040c4d`, and the coordinator's on the order of line 9's checks at `ca97527`. Still to come, in this order: CI and the prober's second run on this head, both reviews ("What is still open")

## Who wrote what
Claude wrote the change, except these parts, which are ChatGPT's. The branch starts from ChatGPT's archive, committed byte for byte in `df81878`, and `git blame -s -w -M -C -C -C` still gives that commit:
- 72 of the 881 lines of `orchestration/fastpath.py`, 49 of them not blank (73 and 50 until `a2908e5`). The largest pieces are in `class Store`: `__init__`, `close`, `__enter__`, `__exit__` and the frame of `_transaction`. The others are single lines: the shebang, seven imports and `from __future__`, `ROOT`, the check of `slots` in `plan`, the signature and last lines of `main`, `return 2 if issues else 0` in `_gate`, and returns, `try`, `raise` and `continue` lines in other functions;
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
| claims, results and recovery in SQLite outside the repository; two failed rounds end in blocked | `test_store` (61 tests, among them three multi-process races), `test_cli StatePath` |
| the vertex-merge gate over handed evidence, as advice only | `test_gate` (19 tests), `test_cli Command.test_gate_command`; nine lines since #90 |
| no model, no code run, no network, no GitHub writes, no merge | `test_cli NoSideEffects` (static: allowed imports, forbidden names, `os` only for `umask`, one `sqlite3.connect`) |
| board.json wins where it and the store disagree | `test_plan TheStoreAndTheBoard` (14 tests); a blocked claim is released only while `board.json` marks its task ready or in progress (`test_store ReleaseFromBlocked`, 7 tests). A live lease keeps its lane and paths all the same (R103-GPT-1) |
| refuses every board `check_board.py` refuses; today's board passes both; every extra refusal listed | `test_board AgreementWithCheckBoard` (97 cases with both verdicts written by hand, 120 seeded random edits of the real board); the corpus's 49 cases beyond `check_board.py` are in FASTPATH.md, "The board", and below. They are examples of each kind, not every such board |
| every claim in FASTPATH.md covered by a test or stated as not covered | FASTPATH.md names the test for each claim. All 84 tests it names exist, and the counts it gives are right, checked by a script against the test files' syntax trees |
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
| `orchestration/fastpath.py` | 881 | the program |
| `orchestration/FASTPATH.md` | 561 | its manual, each claim tied to its test |
| `orchestration/tests/support.py` | 123 | shared fixtures; runs a copy of `check_board.py` beside a case's board |
| `orchestration/tests/test_board.py` | 342 | agreement with `check_board.py`, the real board, limits |
| `orchestration/tests/test_plan.py` | 402 | planning |
| `orchestration/tests/test_store.py` | 974 | claims, races, rounds, idempotency, recovery, schema |
| `orchestration/tests/test_gate.py` | 404 | the gate |
| `orchestration/tests/test_cli.py` | 303 | the command, the state path, no side effects |
| `orchestration/tests/board-b8ce4aa.json` | 685 | the board at the base, frozen; SHA-256 `91aeeaa1…1ecc` |

Two files, `fastpath.py` and `test_store.py`, are longer than the 800 lines the first version was held to. `fastpath.py` had 799 at `c802a32`, 813 after ChatGPT's findings, 861 after the prober's and the gate's ninth line, 867 at `4040c4d`, and has 881 now. The gate (`gate_issues` and what it calls) shares no state with the store and could be a module of its own; how the tool is cut up is left to VTX-027, which decides whether it stays.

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
12. `ea21e8e`: this handoff after review R103.
13. `887d354`: the tests for ChatGPT's review, written before its fixes.
14. `a67fbba`: the fixes for R103-GPT-1 to R103-GPT-4.
15. `853b3dd`: the manual after ChatGPT's review; the head the prober compared.
16. `bb5036a`: `main` at `50e46b9` merged in. One conflict, this task's row in `orchestration/tasks/README.md`.
17. `8b76bec`: the tests for D1, D2, what the prober found undecided, and the gate's ninth line, written before the fixes.
18. `db39a2f`: those fixes.
19. `012a170`: the manual, with a sentence and a test for each undecided point.
20. `e72a52f`: six cases that writing the list of defects showed missing, after the code.
21. `da54ea1`: the manual names two of those tests.
22. `07afede`: a test for each defect that survived in CI at `da54ea1`, and the manual's names for them.
23. `3720d83`: this handoff, part one; the head that CI's second run tested.
24. `08d84e3`: this handoff but for what the merge of `main` and the prober's second run add.
25. `635ebf2`: the manual, on what the second prober found undecided.
26. `a9b516c`: this handoff, on those points.
27. `2ebbf12`: five tests of what the manual says and no test held, after the code.
28. `5f2a353`: the test that a key holds no control character beyond ASCII, before the fix.
29. `d5d1dd7`: that fix, by the function that decides for paths, and the docstring of `Store.claim`.
30. `d56c446`: the manual names those tests and states the key's rule.
31. `18e65d0`: one more case for `--slots`, a plan that reads a store.
32. `1471a02`: this handoff, on 27 to 31.
33. `ff867d9`: `main` at `5ad30dd` merged in, with VTX-011 (#125) and VTX-031 done (#132). No conflict. After it: `fastpath.py`, the tests and FASTPATH.md are byte for byte those of `1471a02`; `check_board.py`, vertex-merge, vertex-review, the vertex-reviewer agent and `GOVERNANCE.md`, from which the board rules and the gate's lines come, are the same on `main` before and after; and blame still gives the lines named under "Who wrote what".
34. `4040c4d`: this handoff, and the task's board object.
35. `6803c84` and `5f89de8`: the tests for R103-5 and R103-6, before the fixes. The message of `6803c84` names both findings; it has the tests for R103-5 alone.
36. `a2908e5`: those two fixes.
37. `55baaf4`: the manual, for R103-5 to R103-8.
38. `3e06ce2`: this handoff, and line breaks in the manual.
39. `ca97527`: the task's board object, which names `3e06ce2`.
40. `80583b4`: the test that a login in another spelling is named before malformed authors, before the fix.
41. `04dd3ce`: that fix.
42. `bc2b28c`: the manual names that test; line breaks in it.
43. This commit: this handoff, on 40 to 42 and on the probe of `4040c4d`, and the task's board object, which names `bc2b28c`.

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
- **The gate:** rewritten to exactly the lines of vertex-merge (P4a to P4c): eight then, nine since #90 (`db39a2f`).
  - Its inventions are dropped: policy digest, `branch_protection`, `admin_bypass`, draft and state, and `required_checks`.
  - Line 3's exception for commits that touch only the board and the handoff is supported, for the task's own object and handoff (R103-GPT-4).
  - Lines 6 and 8 also follow the changed files, not only the caller's flags.
- **Overlap:** one sorted pass instead of every pair (see "Measurements").
- **The store path:** refused inside any git checkout, not only this one.
- **A new store's mode:** 0600.
- **Journal mode:** SQLite's default instead of WAL. WAL leaves `-wal` and `-shm` files beside the store, and three processes gain nothing from it.

Dropped:
- `priority`.
- The PR-stall snapshot summary. It would need GitHub data handed in; I measured stalls read-only instead.
- Token metadata and `usage_observed`. Nothing reports tokens to it, and the 800 lines the task then kept to forced a cut.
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
12. A live lease keeps its lane and the paths it was given, whatever a `board.json` says now (R103-GPT-1). `board.json` still decides what may start. Where a claim holds paths, it holds the stored ones and the board's together.
13. An idempotency key belongs to the whole store, and is spent for every later claim too. The prober's reading, one claim, is as possible; the manual now says which, and that keys carry the claim's generation.
14. A release ends the claim, and its token is refused from then on, for a replay as well (D2).
15. A task that waits for authorization is listed with its blocker, and not left out because it has one (D1).
16. A request for changes is accepted after a reported approval, and counts as a failed round. A change has two reviews since #90, and the store does not tell the two reviewers apart.
17. Line 6 takes the owner's approval only for exactly this head and with its record, and wants it for an outsider's change. The files of decision 6 are found by the program; a rule about review or merging in any other file is the caller's to mark.
18. Line 9 is written for vertex-merge, so for a merge by Claude: Claude's own review never counts there. ChatGPT's counts on a change with parts of its own only when those parts are named and approved by a reviewer agent that wrote none of them.
19. A claim is judged against what is held, and not against what `plan` would start before it. The plan's id order is advice and the coordinator chooses. Until the second prober asked, the manual and the docstring of `Store.claim` said that a claim needs `plan`'s consent, which the program does not ask for. `Claims.test_a_claim_is_judged_by_what_is_held_not_by_the_plan_s_order`.
20. A key holds no space and no control character, and "control character" means what it means in a path (decision 11): one function decides for both. Any other character beyond ASCII is taken.

## Exact test commands and observed results
The runs up to `bb5036a` were made on the owner's machine, with Python 3.13.7 and SQLite 3.46.1, from the worktree, with temporary files under the scratchpad. Every later run is CI's, with Python 3.12.3 and SQLite 3.45.1 ("Where it was run", above). The command is the same but for `TMPDIR`:

```sh
TMPDIR=/tmp/claude-1000/s/949422902579/scratchpad/t33 VERTEX_SECONDS=300 \
  orchestration/capped python3 -I -B -m unittest discover -s orchestration/tests
```

- **Before the rewrite**, at `ddf73ce` with the archive's `fastpath.py`: 54 tests ran, with 33 failures and 89 errors (subtests included). `test_store` stopped at import, on `fastpath.Refused`. No failure was on `check_board.py`'s side: every verdict written for it held.
- **The archive's own tests**, on this repository: 26 tests, OK.
- **Before review R103**, at `79f5eed`: 83 tests, OK, in 6.5 s.
- **Review R103's tests before its fixes**, at `441e97c`: 93 tests, with 34 failures and 16 errors (subtests included). All were in the C1 range and the release from blocked. The tests for R1 to R6 and R10 and the 13 new corpus cases passed: they pin behaviour the code already had.
- **After review R103**, at `c802a32`: 93 tests, OK, in 6.7 s.
- **The tests for ChatGPT's review before its fixes**, at `887d354`: 104 tests, with 40 failures and 9 errors (subtests included), all in R103-GPT-1 to R103-GPT-4.
- **After its fixes**, at `853b3dd`: 104 tests, OK, in 10.4 s; and at `bb5036a`, with `main` merged in: 104 tests, OK, in 10.0 s. These are the two runs of 2026-12-31 that should not have been made here.
- **The tests for the prober's report and line 9 before the fixes**, at `8b76bec`, in CI: 128 tests, of which 15 failed (73 failures and 1 error, subtests included). They are the 15 that were listed from reading, before any run.
- **After those fixes**, at `da54ea1`, in CI: 130 tests, OK, in 16.5 s.
- **At `3720d83`**, whose code and tests are those of `07afede`, in CI: 132 tests, OK, in 15.3 s.
- **At `4040c4d`**, in CI: 138 tests, OK, in 14.5 s. This is the newest run.
- **This head has not been run.** It has 142 tests, four more than that run, and `fastpath.py` changed in `a2908e5` and `04dd3ce`. From reading, all 142 pass. One more probe runs this head.

CI runs these tests only through a probe: draft pull request #129, whose branch adds one job and the folder `probe-033/`, and never merges.

| Run | Probe | Branch under test | Job "Fast path tests (probe)" |
|---|---|---|---|
| 53018314300 | `b9021b4` | `da54ea1` | the suite, the tests first, 135 defects of which 4 survived |
| 53024189974 | `8a63ff7` | `3720d83` | the suite, the comparison for M05e, 142 defects of which that one survived; job 164184526681, success |
| 53038081357 | `c2ce802` | `4040c4d` | the suite, the comparison for M05e, 150 defects of which that one survived; and in a second job the prober's comparison ("Second computation") |

The second and the third run check that the probe differs from the branch in `ci.yml` and `probe-033/` alone. In all three, the jobs "Rust" and "Task board" passed too. The logs are in `vertex-evidence/VTX-033/ci-probe-b9021b4/`, `ci-probe-8a63ff7/` and `ci-probe-final/`.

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
- Written for ChatGPT's review, before its fixes, in `887d354`: 11 new tests. One existing test changed what it expects and its name: while a claim's lease is live, `board.json` marking its task done no longer frees the lane (`Claims.test_three_lanes_then_none_then_one_when_done_and_the_lease_ends`).
- Written for the prober's report and #90, before the fixes, in `8b76bec`: 24 new tests. Most pin what the code already did and the manual did not say; those that failed are the 15 above.
- Written after the code: the cases of `e72a52f`, and `07afede` (`TheGate.test_one_job_that_does_not_count`, `Recovery.test_a_row_read_before_another_change_is_not_written`, one mix of files in `TheGate.test_code_follows_the_changed_files`, and that each case of `TheGate.test_each_line` gives exactly one issue).
- Written after the code, in `2ebbf12` and `18e65d0`, for what the manual says and no test held: `Claims.test_a_claim_is_judged_by_what_is_held_not_by_the_plan_s_order`, `Idempotency.test_a_refused_event_leaves_its_key_free`, `Rounds.test_what_every_working_state_accepts_and_a_parked_claim_does_not`, `Command.test_ttl_and_slots_on_the_command_line` and `Limits.test_the_walk_round_a_cycle_ends`.
- Written before the fix, in `5f2a353`: `Idempotency.test_a_key_holds_no_control_character_beyond_ascii_either`. No run has shown the test failing on that commit. Defect M49 puts the old condition back, and the test noticed it at `4040c4d`.
- Written before the fixes, in `6803c84` and `5f89de8`, for the reviewer agent's report at `4040c4d`: `TheGate.test_a_known_login_in_another_spelling_is_malformed`, `Stats.test_the_counts_are_of_one_moment` and `Stats.test_reading_the_counts_takes_no_write_lock`. No run has shown them failing. From reading, the first two fail without the fixes, and defects M56 and M58 put the old code back; the third passes either way and keeps the fix from taking the write lock (M58b). Two existing tests changed: the login "only like ChatGPT's" that approves nothing is now `vertex-chatgpt-bot-2[bot]`, since the one without `[bot]` is malformed; and four strangers with names like the known ones were added to the case of a stranger's request for changes.

- Written before the fix, in `80583b4`: `TheGate.test_a_login_in_another_spelling_is_named_before_malformed_authors`. No run has shown it failing. From reading, all its seven cases fail without the fix; defect M60 puts the old order back.

### Mutation
There are two lists. The newer one has run at `4040c4d`, and `fastpath.py` and the tests have changed since, so it runs again in the last probe, on the final head. The older one is kept because the reviews refer to its names.

**For the last probe** the newer list has 161 defects, and all of it runs again, not the new ones alone: a fix has weakened cases here once (M17). M05b, M05c and M05d are written for the function that paths and keys now share. Eight are new: M49 is the old condition for keys, and M50 to M55b are what the five tests of `2ebbf12` are there to notice. M56 to M59 are ten more, for R103-5 and R103-6: M56 and M58 are the code before the fixes, and M59 lets a change begin without the write lock, which one word now decides. G3 follows the line that moved. M60 is line 9's order before `04dd3ce`. Each of the nineteen names the test that has to notice it, and M10c does now; the job fails if that test does not. All 161 apply to this head, each exactly once, and compile. M56 to M60 have not run.

**The newest run, in CI, at `4040c4d`** (run 53038081357): 150 defects, one at a time, each with the whole suite. **149 were noticed and 1 survived, M05e, which is equivalent.** The run before it, at `3720d83` (53024189974), had 142, of which the same one survived. `probe-033/mutate_fastpath.py` runs the suite without a defect first and last in each of its three worktrees, and fails the job when a defect survives that the list does not argue. The table with the tests that noticed each defect is in the job's log, and the list is `probe-033/mutations.json` on the probe's branch. It holds every mutant of the older table but M04, whose line is gone.

- **M05e, an absolute path allowed, changes nothing.** The first segment of a path that begins with `/` is empty, and the same condition refuses an empty segment with the same message. The job also compares `path_segments` with and without the defect on 55,995 values: every text of up to six characters from `/`, `.`, `a`, a backslash, a line feed and a space, and eight odd values. 2,735 are accepted. All 9,333 that begin with `/` are refused with the defect too, and no answer differs, messages included.
- **M10c, a cycle is not noticed, is stopped by the memory limit and not by an assertion.** Its row names no test, only `MemoryError`, and so it was in the first run. It is the only such row. Two tests do expect a cycle to be refused (a case of the corpus and `Limits.test_messages_name_the_task`), but with the defect the walk never comes back to them: it goes round the cycle and its stack grows until the limit that the check sets through `orchestration/capped`, 3,000,000 KiB. This is read from the code; the log has only the error. `Limits.test_the_walk_round_a_cycle_ends` states it since `2ebbf12`: `longest_chain` on two tasks that need each other, handed in a `dict` that counts its look-ups and fails after a hundred. With the defect the suite still dies in the corpus before unittest names any test, so for such a row the driver runs the named test alone as well, and the table says so.

**What the first run found, at `da54ea1`** (run 53018314300): 135 defects, 131 noticed, 4 survived: M05e, M15, M17 and M38.

- **M17: from `a67fbba` until `07afede` no test would have noticed a gate that passes a failed CI job.** The program was right all along: line 4 passes a job in bucket `pass` and no other, in every revision since `c802a32`, where M17 was killed. `a67fbba`, the fix for R103-GPT-4, made line 4 also ask for every job that CI defines. The cases for a job that failed, is pending or was skipped, for a job named twice and for one without a name all reported "Rust" and left "Task board" out. From then on they failed line 4 for the missing job, whatever else they said. This handoff went on saying "killed", because the mutation run was not repeated after that fix. CI showed it for the skipped job, which is what M17 plants; for the others it is read from the cases. Now `TheGate.test_one_job_that_does_not_count` reports every defined job, with one thing wrong and the exact issue expected, and each case of `test_each_line` has to give exactly one issue. M42 to M46 plant a gate that takes any bucket, a failed job's too, and one that lets pass a pending job, a job without a bucket, a second job of one name, and a job without a name. That test notices all of them.
- **M38, one document makes a change no code:** a missing test. A change with code and a document, whose evidence says `is_code` is false, reaches it. The program refuses it, and `TheGate.test_code_follows_the_changed_files` has the case now.
- **M15, compare-and-swap with `>=`:** no caller can reach it. Each of the four calls of `_swap` reads its row in the `BEGIN IMMEDIATE` transaction in which it writes, so the version cannot have moved. The check guards against a later caller that does not. `Recovery.test_a_row_read_before_another_change_is_not_written` calls `_swap` with an old row, and notices M15 and two more, M47 and M48.

#### The older table, at `c802a32`
Each mutant is one changed line in `fastpath.py`. The driver applies it, runs the whole suite under `capped`, and restores the file with `git checkout`. The tree was clean before and after. This run was on `c802a32`, with the suite of `441e97c`, on 2026-12-11: 41 mutants, 40 killed, and M15 survived. "Killed" is said of that revision, and M17 shows that it need not hold for a later one. The reviewer's R1 to R11 are in it, adapted to the current lines. R5 is M05c here, R8 is M16, and R7, R9 and R11 were killed before as well.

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
| M15 compare-and-swap with `version>=?` | **survived**; noticed since `07afede` | (above) |
| M16 later commits may touch any document | survived on `bafd3bf`, killed since `d6f042e` | TheGate |
| M17 a skipped CI job passes | killed at `c802a32`; **by no test from `a67fbba` until `07afede`**; noticed since | TheGate; now `TheGate.test_one_job_that_does_not_count` |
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

**Second computation (vertex-merge line 8).** GOVERNANCE asks for one written from the specification by an agent that has not read the implementation. No test here is one. I wrote `test_plan Overlap.test_a_second_computation_agrees` after the code, having read it. It compares overlap with its definition, but it is not a second computation in that sense (review R103-1).

For board validity, `check_board.py` predates the fast path and was written without it, and the agreement tests compare the two in the direction the acceptance names. Whether that counts is the reviewer's call.

For `plan()` and the transition table there is one. A prober agent (a Claude agent, same vendor) wrote it from FASTPATH.md, the acceptance, `check_board.py` and the playbook, before it read `fastpath.py`, its tests or this handoff. It compared the two at `853b3dd`: 12,000 seeded sequences over 18,694 boards, 264,893 operations, the status compared after each and the plan after about half.
- **Two disagreements**, D1 and D2 below. Both are corrected here.
- **No other sequence disagrees**, after the prober changed its reference on two points that the manual then left undecided. On the paths a claim holds it took over what the code does, so it does not confirm that point. On the scope of an idempotency key it kept its own reading, one claim, where the code takes the whole store; its sequences never use a key again in another claim, so the run does not compare that point.
- **Would it notice a defect?** Five planted in the reference were each flagged within 60 sequences; two of them, the epoch rule and overlap by whole segments, in only 1 of the 60.
- **What it cannot see:** invalid boards, two processes at once, a real clock, the gate, damaged stores.
- **What the manual left undecided**, by its report, has a sentence there and a test since `012a170`: decisions 13 and 14, a parked claim on a board that moved on, which paths a claim holds, the lease's last second, id order, replays, the reason of a release and of a queued task.

That run is of `853b3dd`. The program and the manual have changed since, so it does not speak for this head. For a second one a fresh prober agent (same vendor), which has not read `fastpath.py`, the tests or this handoff, wrote a new reference from the manual at `08d84e3`. Before anything was compared it listed 17 points that the manual did not decide. `635ebf2` and `d56c446` decide them, but for one that is left open: a handoff named `<task>-.md`. The author answered from the acceptance, the tests and the program, so on those points, the key's rule among them, the reference will follow the manual, and the manual was written by someone who knew the program. Agreement there shows that manual and program say the same, not that two readers reached it separately. The first prober's report is `vertex-evidence/VTX-033/probe/REPORT.md`.

**The second prober's comparison has run once, at `4040c4d`** (run 53038081357, against the manual of `d56c446`): 540 sequences, 4,600 boards and 12,400 gate cases, **no disagreement**. In 616 of the gate cases the manual leaves a line open, and there either answer passes.
- **Would it notice a defect?** Its self-check planted 42 faults in its own reference, and each was flagged.
- **What that self-check did not do:** the part without a fault, which has to agree, came to 440 sequences and to no board and no gate case, because its time ran out. So that part shows nothing on those two. The comparison itself is what covers them.
- **It does not speak for this head either.** The manual and the program have changed for R103-5 to R103-8 and in line 9's order. The prober has brought its reference in line with the manual at `ca97527`, with 49 planted faults, again without reading the program. The last probe runs it on this head. Since `ca97527` the manual has got the name of one more test and a new count of tests, and no rule has changed.

For the gate there is none: its lines restate vertex-merge's text, and the second check is vertex-merge itself, done against GitHub.

### `orchestration/checks.sh`
- **At `79f5eed`:** run once, logged to `/tmp/claude-1000/s/949422902579/scratchpad/try-033/checks1.log`. It exited 0.
- **After review R103, at `05d6e2c`:** run once, with `TMPDIR=/tmp/claude-1000/s/949422902579/scratchpad/t33`, short because of the Unix socket path limit the reviewer hit. Logged to `/tmp/claude-1000/s/949422902579/scratchpad/try-033/checks2.log`. It exited 0.

Both times every check printed `pass`: before cargo, format, lint, test, test of the sources, documentation, no doctests, task board, harness. The second run noted one uncommitted file, this handoff. It is documentation only, and the code it checked is `05d6e2c`'s. `target/` (536 MB) was removed after each run.

**Not run since**, on the coordinator's word: the branch holds ChatGPT's lines, so its checks are CI's. On the probe `8a63ff7`, which is `3720d83` with the probe's own files, CI's jobs "Rust" and "Task board" passed (run 53024189974). For the final head they run on #103.

`checks.sh` does not run `orchestration/tests/`; wiring it in is the integration PR's.

### Measurements
Each is observed, under `capped`, with `/usr/bin/time`, unless it says otherwise. They are of 2026-12-11 and 12, before ChatGPT's review, and were not taken again on this head, which may not be run on that machine. The prober measured `853b3dd`: a plan over 5,000, 20,000 and 80,000 tasks took 0.08 to 0.15 s, 0.22 to 0.26 s and 1.2 to 1.5 s, and two tasks of 20,000 paths each 0.66 s.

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
- **Test suite:** 93 tests in 6.7 s (83 in 6.5 s before review R103). In CI, 132 tests in 15.3 s at `3720d83` and 138 in 14.5 s at `4040c4d`.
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
- a change between `status`'s two reads, of the claims and of the counts;
- the refused file in WAL mode that SQLite changes;
- `claim`, `recover` and `release` while another process holds the lock (that an event reads the clock under the lock is tested);
- a merge by ChatGPT, which does not go by vertex-merge;
- `GOVERNANCE.md`'s rule that a foundational change needs both vendors' approval even where the owner reviewed it.

The no-side-effects test is static: a call spelled some other way would pass it.

## Correctness/security review notes
- The claim token is the only secret. It lives in the store, which is created 0600, and in the `claim` command's output.
- SQL is parameterised. The one formatted statement, `_swap`, interpolates column names written in the source, never input.
- The program trusts its own source and the board it reads; FASTPATH.md says to run it from `main`.
- Paths are a lexical lock, not a sandbox.
- The races passed on each of the 10 full runs I made of the unmodified code before ChatGPT's review, and on the 14 that CI made of it since, 7 in each run. In the older mutation runs they also passed on every run except those of M01 and M06, the two mutants that change the lane count. Their flakiness was not measured.
- Unchecked: Python other than 3.12.3 and 3.13.7, SQLite other than 3.45.1 and 3.46.1, and operating systems other than Linux.

## Known limitations and outstanding questions
These are the places where the documents did not decide, and the choice made for each:
1. "Two failed rounds of tests or review": together, or two of each kind? I chose together.
2. Who lifts a blocked claim, and how? Nothing is said. Since review R103-4 the store releases one only while `board.json` marks its task ready or in progress, and records the reason. Who changes `board.json` is the playbook's business. Whether the rounds then count afresh is my choice (decision 2).
3. Which board statuses hold one of the playbook's three agent slots? The playbook does not map them. I chose the four statuses in decision 3.
4. Does a skipped CI job count as passed for line 4? "Every job passed" decides no for a job that ran and was skipped. I chose no.
5. Which files are "the harness's rules about review and merging" (GOVERNANCE.md)? The list in decision 6 is my reading.
6. How a task's `base_sha` relates to a claim's base: the board abbreviates it, so nothing is compared.
7. The gate believes its evidence. FASTPATH.md, "The trust boundary", lists what it cannot see. Before the tool is wired in, the evidence has to be read fresh and bound to the task, the diff and the head.
8. A mistyped `--state` makes a new, empty store, and the plan made with it knows of no claim. FASTPATH.md warns of it. For VTX-027: `plan` might refuse a store that is not there.
9. FASTPATH.md says "not covered" in more places since the second prober asked. They are small, for example: evidence that is not JSON, what a BLOCKED gate leaves on standard error, a line break in an id that a refusal repeats, another current directory, an empty file taken as a new store, an event whose head is no full SHA, a lone surrogate in a key.

## Review findings and resolution
**The Claude reviewer agent (same vendor) at `ba5471d`: CHANGES REQUESTED.** The coordinator's dispositions are the last comment on #103.
- **R103-1 (P2, blocking):** no second computation meets GOVERNANCE's definition. There is one now for `plan()` and the transitions, by a prober agent that had not read `fastpath.py` ("Second computation"). `test_a_second_computation_agrees` is no longer called one, and is said to be written after the code. Open until the prober has run on the final head.
- **R103-2 (P3):** the reviewer's cases are in the corpus's BEYOND list (13 new cases, 49 in all, with the probe's other splits) and in FASTPATH.md's table. "Exactly" now covers the corpus only. The message claim now reads: a refusal about one task names it, and a refusal about the whole board names none. Commits `441e97c` and `05d6e2c`.
- **R103-3 (P3):** each of R10, R6 and R5 has a test that kills it. R1 to R4 are tested rather than argued. All seven were killed at `c802a32`, and are noticed in CI at `3720d83`. Testing R5 showed the C1 range let through, against FASTPATH.md's word; it is now refused (`c802a32`, decision 11). Commit `441e97c`.
- **R103-4 (P3):** the store releases a blocked claim, with a recorded reason, only while `board.json` marks its task `ready` or `in_progress`. Its rounds then count afresh. FASTPATH.md ("Rounds", "Recovery") and decision 2 say so. The tests were written first in `441e97c`, and the code is `c802a32`. The reviewer's `BlockedIsForever` reproduction is adapted, not committed: `ReleaseFromBlocked` starts from the same blocked claim and asserts the new behaviour.

**The Claude reviewer agent (same vendor) at `4040c4d`: nothing that blocks.** Five findings, all taken. It ran nothing of the branch, as the rule asks.
- **R103-5 (P3):** GitHub's REST API gives `vertex-chatgpt-bot[bot]` and `gh pr view --json reviews` leaves out `[bot]`. A request for changes by ChatGPT in the second spelling was read as a stranger's, and an approval by the owner then gave `CANDIDATE_ONLY`. A login that is one of the three known ones but for `[bot]` or for upper and lower case is now malformed evidence and blocks line 9, in any state of the review. Any other unknown login decides nothing, as before.
- **R103-6 (P4):** `status` read its counts with nothing around the four SELECTs, and could end in a `KeyError` when another process made a task's first claim and failed a round between two of them. They are in one read transaction now, which takes no write lock. Opening the store and reading the claims do take it, for a moment each, as before; the manual says so.
- **R103-7 (P3):** the manual says that `changed_files` and `after_review.changed_files` hold both names of a renamed file, and gives the command.
- **R103-8 (P4):** the manual names the one refused file that does change: an SQLite file in WAL mode with a log left beside it. Seen with plain SQLite calls and none of the branch's code: the hash changes and the log is gone.
- **R103-9 (P4):** the count of `test_store`'s tests under "Scope and acceptance criteria".

**ChatGPT, the other vendor, at `ba5471d`.** Four findings, all taken. The tests are in `887d354`, written first; the fixes are in `a67fbba` and the manual in `853b3dd`.
- **R103-GPT-1:** a claim lost its lane and paths when another process's `board.json` no longer marked its task ready or open. A claim now stores its `allowed_paths`, and while its lease is live they and its lane stay reserved, whatever any board says. What disagrees is reported (decision 12). `ReservationsAcrossSnapshots`, `Race.test_two_processes_two_snapshots_never_both_claim`.
- **R103-GPT-2:** a version-1 file was accepted without a look at its schema. Now the text of every table, column, constraint and trigger, and the application id, must be exactly the program's own; any other file is refused and left as it was. Four tests in `Schema`.
- **R103-GPT-3:** the time an event is judged by was read before the lock was held, so a worker could wait past the end of its lease and still renew it. It is read once `BEGIN IMMEDIATE` holds. `TheClockIsReadUnderTheLock`.
- **R103-GPT-4:** the gate did not tell the task's own board object and handoff from another's in line 3, and took the reported CI jobs for all of them in line 4. The caller now names the objects that changed and every job CI defines. The fix weakened five test cases, which nobody noticed until CI's mutation run: M17, under "Mutation".

**The coordinator, on `ca97527`:** with malformed `authors` and a login in another spelling together, line 9 named only the authors, while the manual gives such a login its issue "and no other issue of that line". The program follows the manual now: the reviews are read first, then their logins, then the authors. The line was blocked either way. `80583b4`, `04dd3ce`.

**The prober agent (same vendor) at `853b3dd`.** Two disagreements. The tests are in `8b76bec`, written first; the fixes are in `db39a2f`.
- **D1:** `awaiting_authorization` left out every task with a `blocker`, and the manual did not say so. It lists them now, with the blocker (decision 15). `WhatIsNeverPlanned`.
- **D2:** a replay with a released claim's token was answered with the old state. The token is refused now (decision 14). `Recovery.test_a_released_claim_s_token_is_refused_with_an_old_key_too`.

**From `main` since those reviews.** #90 gave vertex-merge a ninth line and a second review. The gate and the rounds follow it (decisions 16 to 18).

## What is still open
1. **CI on the final head:** the jobs of #103, and the suite and the 161 defects in the probe, since #103's own jobs do not run `orchestration/tests/`.
2. **The prober's comparison on that head**, through CI, by its reference for the manual at `ca97527`. Its result goes under "Second computation". Whether that closes R103-1 is the reviewer's to say.
3. **Both reviews of that head:** the Claude reviewer agent's, with the approval of ChatGPT's parts in its posted verdict, and then ChatGPT's formal one. The pull request has to name those parts.
4. **The owner's word**, if the suite is ever to run on the owner's machine before the merge. Nothing here waits for it.

## Next ready tasks and blockers
- The integration PR, for the owner: `checks.sh`, CI and the coordinator's skills.
- VTX-027's decision record, which keeps, changes or rejects this tool.
- ChatGPT's cross-vendor review, which the acceptance names as part of done.
- Small and for later, if VTX-027 keeps the tool: `fastpath.py` in two modules, and `plan` refusing a store that is not there.

## Owner approval if applicable
None for this change: it touches no governance file. Wiring the tool into the harness is the owner's decision, in its own pull request.
