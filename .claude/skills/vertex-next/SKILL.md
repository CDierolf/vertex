---
name: vertex-next
description: Coordinator's procedure for moving Vertex forward one task - choose the next task from the board, dispatch the implementer, mutation, prober, guardian and reviewer agents in the right order, and take the result to a merged pull request. Use it when asked to continue the project, start or resume a task, or say what is next.
argument-hint: [task id, or nothing for the next one the board allows]
---
# Moving one task from the board to main

You are the coordinator: the main session. You choose, brief, check and merge; agents write and review. Everything that leaves this machine (pushes, pull requests, comments, merges) is done by you, so there is one place where it can be got right.

Task asked for: $ARGUMENTS (when empty, the next one the board allows).

## 0. Know the state first
- `python3 -I orchestration/check_board.py` lists the tasks whose prerequisites are done.
- `gh pr list` and `orchestration/watch.sh <state directory>`: an open pull request comes before a new task. Finish what is in flight.
- `git worktree list` and `git status` in each: an interrupted run may have left changes. Read `git diff` before building anything there.

## 1. Choose and prepare
1. Take the earliest task whose `depends_on` are all `done`. If the task rests on a specification that is not accepted, the work is an RFC, not code: `.claude/skills/vertex-rfc/SKILL.md`.
2. `git fetch`, then `git worktree add -b feat/VTX-NNN-<slug> <scratch directory> origin/main`. The primary checkout stays on `main` and nobody works in it.
3. Read the task's `allowed_paths` and `acceptance`, and the interfaces it builds on as they are on `main`.

## 2. Implementation
Dispatch `vertex-implementer` with: the task ID, the worktree, the branch, the base SHA, the interfaces it must use and must provide, and what earlier tasks' handoffs left open for it. Say what "done" is. Do not tell it how.

When it returns, do not take its report as the result: read the diff yourself, and run `orchestration/checks.sh` in its worktree.

## 3. Evidence, in parallel, on the exact head SHA
- `vertex-mutator`: always, for code.
- `vertex-prober`: whenever the output has a meaning that can be computed a second way. When it has none, the handoff says why.

Both are part of the merge gate for code (`GOVERNANCE.md`, "Review and merge").
- `vertex-spec-guardian`: when the diff touches `docs/specification/`, `docs/decisions/`, `docs/architecture/` or governance, or the implementer reported a gap.

Verify each thing they report before acting on it: an agent's finding is evidence, not a fact. Confirmed gaps go back to the implementer (continue the same agent, so it keeps its context), test first. The handoff records every finding with its disposition, including the ones declined and why.

## 4. Pull request and review
1. Add the task's board entry on its branch (`status`, `base_sha`, `branch`, `head_sha`), touching only that object. Push (never force). Open the pull request from `.github/PULL_REQUEST_TEMPLATE.md`. Wait for CI on the head.
2. Dispatch `vertex-reviewer` on the exact head SHA, per `.claude/skills/vertex-review/SKILL.md`. Give it the revision and the task, never the conclusion you hope for.
3. Post its verdict on the pull request word for word, under the heading that skill gives. For each finding: verify, then fix (implementer, test first, new commit) or rebut with evidence. Post dispositions. A changed revision is reviewed again.

## 5. Merge and record
Merge only through `.claude/skills/vertex-merge/SKILL.md`. Afterwards a small pull request sets the task to `done` with the review record, and gets its own reviewer verdict.

## Limits
- At most three agents at once, and every one of them runs built code only through `orchestration/capped`.
- One writer for each module. Two tasks that touch the same files do not run together.
- Stop and ask the owner when: the guardian says `OWNER DECISION NEEDED`; a finding is still disputed after two rounds of rebuttal; anything touches governance or the licence, or is destructive, legal, financial or a release. `RFC NEEDED` and `ADR NEEDED` mean the work pauses for that record, not for the owner. A task that cannot be done inside its `allowed_paths` needs its own reviewed pull request that changes the paths, before the code.
- Report at the end: task, branch and SHA, what was run and what it printed, open risks, review status, what can start next.
