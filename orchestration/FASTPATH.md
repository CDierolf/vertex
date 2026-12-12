# Vertex harness fast path (proposed, issue #100)

**State:** Implemented as a reviewable, non-networked companion; NOT a new merge
permission, security boundary or autonomous agent runner. Existing `AGENTS.md`,
`GOVERNANCE.md`, `CODE_REVIEW.md`, `.claude/skills/vertex-merge/SKILL.md`,
GitHub branch rules and CI govern all real actions. This document does not
replace the active governance; draft PR #90 is not effective until merged.

## What this adds

- Reads and validates the existing task board **without rewriting it**.
- Prints deterministic briefs for up to **three** *authorized `ready`* tasks
  with satisfied dependencies and disjoint declared `allowed_paths`. `backlog`
  and `spec_required` are displayed separately as coordinator decisions.
- Makes SQLite task claims atomic across multiple processes. Other agents
  cannot steal an expired lease without reconciliation. Writes only to the
  configured external state directory; the board remains source of truth.
- Records bounded test failure and reviewer-requested-change loops tied to
  the full head SHA. After two failed iterations, persists `blocked`. New
  revision events invalidate the old head; tests/reviews are not inferred.
- Recovers state after restart, **parking** expired work as
  `needs_reconcile`. Inspect actual worktrees and GitHub before manually
  reassigning anything; no worker or merge is automatically relaunched.
- Prints a **read-only, advisory** evaluation of the existing eight merge
  gates from a JSON snapshot. The caller must still personally verify
  GitHub's current exact head, reviews, checks, ruleset, and owner decisions.
  Supplying self-attested JSON does **not** grant merge eligibility.
- Captures event counts, review rework and test rework counts, time from
  claim to test-start when observed, and structured token usage when reported.
  Unknown throughput, actual idle time and PR stall metrics remain `null`.

No external package is needed: Python standard library (`sqlite3` included).
No LangChain, LangGraph, Tokio, Petgraph, new agent roles, network daemon,
code execution, or separate writable task board. The project-level graph is
still a DAG; bounded rework is recorded as workflow *state*, not as task
`depends_on` cycles.

## First check and dry run

From a trusted, unmodified checkout of `main`:

```sh
python3 -I orchestration/check_board.py
python3 -I orchestration/fastpath.py validate
python3 -I orchestration/fastpath.py plan
python3 -I -m unittest discover -s orchestration/tests -p 'test_fastpath.py'
```

Example of persistent claims once the coordinator has set a board task to
`ready` through the normal reviewed procedure, created a safe worktree and
verified a full head/base SHA:

```sh
mkdir -p "$HOME/.local/state/vertex-fastpath"
python3 -I orchestration/fastpath.py \
  --state "$HOME/.local/state/vertex-fastpath/state.sqlite" plan
# Coordinator only; supply actual full SHAs, authorized worker ID:
python3 -I orchestration/fastpath.py \
  --state "$HOME/.local/state/vertex-fastpath/state.sqlite" \
  claim --task VTX-NNN --worker claude-implementer \
  --head FULL_40_HEX_HEAD --base FULL_40_HEX_BASE
# Copy the returned token to a private local variable. Never post the token.
python3 -I orchestration/fastpath.py \
  --state "$HOME/.local/state/vertex-fastpath/state.sqlite" \
  event --task VTX-NNN --token "$TOKEN" --head "$HEAD" \
  --kind tests_failed --key "VTX-NNN:attempt-1:test-failed"
python3 -I orchestration/fastpath.py \
  --state "$HOME/.local/state/vertex-fastpath/state.sqlite" \
  event --task VTX-NNN --token "$TOKEN" --head "$HEAD" \
  --kind new_revision --next-head "$NEW_HEAD" --key "VTX-NNN:attempt-2:revision"
python3 -I orchestration/fastpath.py \
  --state "$HOME/.local/state/vertex-fastpath/state.sqlite" recover --mark
python3 -I orchestration/fastpath.py \
  --state "$HOME/.local/state/vertex-fastpath/state.sqlite" metrics
```

The CLI intentionally cannot mark tasks done, merge, resume an expired lease,
create worktrees, launch models, execute tests or contact GitHub. The
coordinator consumes the `parallel_dispatch_briefs` using the *existing*
Claude Code agent dispatcher, with no more than three agents and one writer
per path. Agents must use `orchestration/capped` for code the repo builds.
`review_approved_reported` records an observation but changes the state only
to `verification`; it is **not** a GitHub approval or accepted merge gate.

For a deliberately fabricated gate test:

```sh
python3 -I orchestration/fastpath.py gate --evidence sample.json
```

Even a positive result is **`CANDIDATE_ONLY`**, never authorization. Do not
connect this snapshot input directly to a live merge API. A future trusted
adapter must read head/base/CI/reviews and active protected-base policy using
a dedicated bot identity, compare freshly and enforce GitHub protections.
No action may use the `CDierolf` owner identity through agent tools.

## Failure modes and limits

1. A task is **not dispatchable** until its board state is `ready`; two
   otherwise dependency-ready tasks VTX-012 and VTX-031 both declare
   `docs/rfcs/` and therefore conflict as concurrent writers. Split file
   ownership through a reviewed change before parallelizing them.
2. Path locks are lexical guards, not a secure filesystem sandbox; use an
   isolated worker with credential/FS/network containment for untrusted code.
   Existing `orchestration/capped` and Claude hooks are not that isolation.
3. SQLite uses WAL and transactional `BEGIN IMMEDIATE` claims. An expired
   claim is *not stolen*; dirty worktrees and in-flight external operations
   must be reconciled. The executor makes no exactly-once GitHub guarantees.
4. The repo's `board.json` is authoritative; this local DB records workflow
   claims, not task completion. If board or protected policy changed, stop and
   re-verify before any claim or merge. This program trusts its executable
   and input files: do **not** run it as policy from an unreviewed PR branch.
5. Retries stop at two failed test/review iterations. An authorized new
   revision must use a different full SHA; old approvals and outputs are
   not transferred. The entire command is safe to restart, but the state
   may require a coordinator decision before running work again.
6. Append-only triggers protect the event log against accidental mutation,
   not against a privileged database owner. Backups and retention decisions
   need their own approved design.
7. Time-to-claim, context cost and PR-stall metrics are only valid where real
   event times/provider usage/GitHub snapshots are recorded. Never report a
   throughput increase from synthetic tests. Keep prompts and secrets out
   of the DB and its handoffs.

## Acceptance and measurement plan

Use a fixed comparable window before and after reviewed activation. Record
completed tasks per unit time, assignment wait time, model worker idle time
(when provider telemetry exists), review failure/redo cycles per PR, actual
input/output tokens and cost (when available), and PRs idle for over 24 hours.
Report unavailable measures as **N/A**, not zero. Track CI duration and
number of stalled-but-recently-updated PRs separately from age alone. The
harness's correctness tests, mutation evidence and cross-vendor exact-head
review still apply to this code.

Baseline taken on 2026-12-12 01:34 UTC: 32 board tasks (19 done, 1 active,
12 backlog); two ready-eligibility candidates VTX-012 and VTX-031 but both
`backlog` with conflicting `docs/rfcs/` paths. Four open PRs (#75, #90,
#92, #93), three drafts. Idle-time and token metrics were not available.
See issue #100 for the exact measurement and scope acceptance.
