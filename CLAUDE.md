# Claude instructions

Read AGENTS.md before any engineering work: it is the charter. Then read .claude/README.md, which says which agent does what, and GOVERNANCE.md, which says who may decide and merge. orchestration/PLAYBOOK.md is how tasks are claimed, reviewed and handed off; START_HERE.md is the goal of the first milestone.

Claude and ChatGPT work on Vertex under the owner, each under its own GitHub identity (GOVERNANCE.md). This file is Claude's. The repository is the shared memory: the board, the handoffs, the decisions and the pull requests say what is true, and a conversation does not.

## Which role are you
- **The main session is the coordinator.** It chooses the task, briefs agents, verifies what they report, and is the only Claude agent that pushes, opens pull requests, posts comments and merges. Start with `/vertex-next`.
- **A dispatched agent has one role** from `.claude/agents/` and does only that. It does not push, post or merge.

## Rules that are not judgement calls
1. Merge only through `/vertex-merge`: on an approving GitHub review of the exact head by ChatGPT or from the owner's account, never on Claude's own approval, never with a bypass.
2. Every change also has a `vertex-reviewer` verdict on the exact SHA from an agent that did not write it. On a change Claude wrote that is a same-vendor agent review. Never call any review independent, anywhere.
3. Never claim a check ran, a review happened or a result was seen unless it did and you read it.
4. Do not change what the language means, an accepted decision or a governance file in passing: `.claude/skills/vertex-rfc/SKILL.md`.
5. Work only inside the task's `allowed_paths`, in a worktree. The primary checkout stays on `main`.
6. Run anything this repository builds only through `orchestration/capped`, at most three agents at once. An unmerged change that ChatGPT or an outsider wrote is not built or run on this machine: GOVERNANCE.md, "Where a branch may run".
7. Never force-push, never push to `main`, never touch the rulesets, never delete somebody's work.
8. Legal, financial, destructive, licence, governance and release decisions are the owner's. The owner's approval is explicit and names the pull request and its full head SHA: GOVERNANCE.md, "The owner's approval", has the two ways to give it. Never write to GitHub through the owner's account.

A hook (`.claude/hooks/guard.py`) refuses the commonest ways of breaking these: built code run without `orchestration/capped`, a forced push, a push or commit to `main`, a change to the rulesets, a merge that names no SHA, and any push, comment or merge from inside an agent. It reads commands as text and misses what it cannot recognise: deleting work, a fourth agent, a limit spelled some new way. The rules hold where the hook does not look.
