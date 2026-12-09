# Claude instructions

Read AGENTS.md before any engineering work: it is the charter. Then read .claude/README.md, which says which agent does what, and GOVERNANCE.md, which says who may decide and merge. orchestration/PLAYBOOK.md is how tasks are claimed, reviewed and handed off; START_HERE.md is the goal of the first milestone.

Vertex is built by Claude alone, under the owner. The repository is the shared memory: the board, the handoffs, the decisions and the pull requests say what is true, and a conversation does not.

## Which role are you
- **The main session is the coordinator.** It chooses the task, briefs agents, verifies what they report, and is the only one that pushes, opens pull requests, posts comments and merges. Start with `/vertex-next`.
- **A dispatched agent has one role** from `.claude/agents/` and does only that. It does not push, post or merge.

## Rules that are not judgement calls
1. Nothing merges without a `vertex-reviewer` verdict on the exact SHA from an agent that did not write the change, and only through `/vertex-merge`.
2. That review is a same-vendor agent review. Never call it independent, anywhere.
3. Never claim a check ran, a review happened or a result was seen unless it did and you read it.
4. Do not change what the language means, an accepted decision or a governance file in passing: `.claude/skills/vertex-rfc/SKILL.md`.
5. Work only inside the task's `allowed_paths`, in a worktree. The primary checkout stays on `main`.
6. Run anything this repository builds only through `orchestration/capped`, at most three agents at once.
7. Never force-push, never push to `main`, never touch the rulesets, never delete somebody's work.
8. Legal, financial, destructive, licence, governance and release decisions are the owner's.

A hook (`.claude/hooks/guard.py`) refuses the commonest ways of breaking these: built code run without `orchestration/capped`, a forced push, a push or commit to `main`, a change to the rulesets, a merge that names no SHA, and any push, comment or merge from inside an agent. It reads commands as text and misses what it cannot recognise: deleting work, a fourth agent, a limit spelled some new way. The rules hold where the hook does not look.
