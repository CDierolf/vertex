# The Vertex agent harness

Claude's part of Vertex is done by agents under the owner's direction. ChatGPT, the second vendor, works under its own GitHub identity and is not defined here (`GOVERNANCE.md`). This directory is how Claude works: who the agents are, what each may do, the procedures they follow, and the guards around them. It is part of the repository, changed by pull request like code, and validated in CI by `orchestration/check_harness.py`.

## Who does what

| Role | Defined in | Model | Does | Never |
| --- | --- | --- | --- | --- |
| Coordinator | the main session, `CLAUDE.md` | the model the owner runs the session on (Fable when this was written) | chooses tasks, briefs agents, verifies their reports, pushes, opens pull requests, records reviews, merges | merges on Claude's own approval, with a bypass, or without an approving GitHub review of that SHA from ChatGPT or the owner |
| Implementer | `.claude/agents/vertex-implementer.md` | Opus | one board task, test first, in its own worktree, inside the task's allowed paths | pushes, merges, reviews its own work |
| Reviewer | `.claude/agents/vertex-reviewer.md` | Opus, fresh context | attacks one exact revision it did not write, reproduces the checks, returns a verdict the merge needs: the same-vendor agent review of Claude's change, the cross-vendor review of ChatGPT's | fixes, pushes, posts, reviews what it wrote |
| Prober | `.claude/agents/vertex-prober.md` | Sonnet | computes the answer a second way from the specification, before reading the implementation, and compares on generated inputs | changes the code under test |
| Mutation tester | `.claude/agents/vertex-mutator.md` | Sonnet | applies deliberate defects in a scratch worktree and reports the ones no test notices | mutates a checkout anybody works in |
| Specification guardian | `.claude/agents/vertex-spec-guardian.md` | Opus, read-only | says whether a change alters the language's meaning, an accepted decision or governance, and what record it needs | changes anything |

Different models look at every code change: Opus writes it, Sonnet computes its answers a second way and tests its tests, a second Opus with nothing but the repository reviews it, and the coordinator verifies each report before acting on it. Then ChatGPT reviews it. The models of the agents are set in their files; the coordinator's is whatever the session runs on.

## The path of a task

```
board says a task can start
  -> coordinator: worktree and branch, brief            /vertex-next
  -> implementer: tests first, code, handoff            vertex-task
  -> coordinator: reads the diff, runs the checks       vertex-checks
  -> mutation tester + prober (+ guardian), in parallel vertex-mutation, vertex-oracle, vertex-rfc
  -> implementer: confirmed gaps fixed, test first
  -> coordinator: push, pull request, CI
  -> reviewer: verdict on the exact SHA                 vertex-review
  -> ChatGPT: cross-vendor review of the exact SHA, as a GitHub review
  -> coordinator: dispositions; changed code is reviewed again
  -> coordinator: the merge gate, then merge            /vertex-merge
  -> board: done, with the review record
```

## Skills

| Skill | When |
| --- | --- |
| `vertex-next` | continuing the project: the whole path above |
| `vertex-task` | implementing or fixing on a task branch |
| `vertex-checks` | running the checks, or anything built, with limits |
| `vertex-mutation` | finding out whether the tests would notice a defect |
| `vertex-oracle` | checking a stage against a second computation of its answer |
| `vertex-review` | reviewing a revision; briefing and recording a review |
| `vertex-merge` | every merge |
| `vertex-rfc` | anything the accepted specification does not already require |
| `vertex-watch` | checking GitHub for what changed |

## Guards

- `.claude/hooks/guard.py` runs before every shell command, also inside agents, and refuses: a forced push; a push or commit to `main`; a merge without squash and the head SHA, or with `--admin`; a change to the rulesets; code this repository builds run without limits; and, inside an agent, any push, pull request, comment or merge. Its cases are in the file and run in CI, where it is also run once the way Claude Code runs it. If the guard itself fails, it lets the command through and says so. It tells an agent from the coordinator by the `agent_id` that Claude Code puts in a hook's input for agents; the documentation implies, and does not say, that the main session never has one.
- `.claude/hooks/session_start.py` tells every new session where the board stands and which worktrees hold uncommitted changes.
- `orchestration/capped` limits memory (of the whole tree of processes where systemd offers a scope, of each process elsewhere), time, build jobs and test threads for one command. `orchestration/checks.sh` is the checks, capped, in the checkout's own build directory. `orchestration/mutate.py` runs mutations only in a clean scratch worktree with a detached HEAD, only on tracked files inside it, and restores it.
- The hooks are run with `/usr/bin/python3`. Where that does not exist they do not run, and nothing else replaces them.
- Code from outside the project is never checked out, built or run on the owner's machine: `orchestration/capped` limits memory and time, not what code may read. CI runs it, with a read-only token. ChatGPT's branch is the project's own, and CI runs it; it is not built or run here until `GOVERNANCE.md`'s condition on credentials holds.

The guards read commands as text. They stop mistakes, and they are not a security boundary: the rules are `GOVERNANCE.md` and the repository's rulesets.

## What the same-vendor agents are weaker at, and what goes with them

When author and reviewer are both Claude, a fresh context removes the author's assumptions, but not a blind spot the two share. So ChatGPT reviews every change of Claude's outside the light tier (`GOVERNANCE.md`), and nothing here may be described as independent review.

From 2026-12-09 to 2026-12-11 there was no second vendor and the following stood in for one. They stay, as preparation for its review. The first four are conditions of the merge for code (`GOVERNANCE.md`, and line 8 of the gate in `vertex-merge`); the last two are not conditions:
1. expected results written by hand before the implementation exists;
2. a second computation of each answer, written from the specification by an agent that has not read the implementation, wherever the output has a meaning that can be computed another way;
3. a mutation check, so that the tests themselves are tested;
4. CI on the exact revision;
5. different models in the different roles;
6. the owner, who may audit or reopen anything and may bring in a human reviewer or another vendor's at any time.

## Changing the harness

A change here is a pull request like any other, reviewed as `GOVERNANCE.md` says. A change to who may review, merge or decide is a change of governance and needs the owner's approval. Agents and skills are found by their `name` and chosen by their `description`: keep each description to what the thing is for and when to use it.
