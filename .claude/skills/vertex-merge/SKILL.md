---
name: vertex-merge
description: The gate a Vertex pull request must pass before it is merged, and the only command that merges it. Use it every time a pull request is about to be merged, with no exceptions for small or urgent changes.
argument-hint: [pull request number]
---
# Merging pull request $ARGUMENTS

A merge cannot be taken back quietly. Every line below is checked now, against GitHub, not remembered from earlier in the session.

## The gate: all eight, or no merge
1. **A verdict exists.** A `vertex-reviewer` agent returned `APPROVED` or `APPROVED WITH NONBLOCKING SUGGESTIONS`, and that verdict is posted on the pull request.
2. **The reviewer did not write it.** The reviewing agent neither wrote any of the change nor was continued from the context of an agent that did.
3. **It is the same revision.** `gh pr view <n> --json headRefOid` equals the SHA in the verdict. If commits were added since, the only ones allowed without a new verdict change nothing but the task's own board object and its handoff, and the same reviewer has confirmed exactly that for the new head, in words posted on the pull request.
4. **CI passed on that revision.** `gh pr checks <n>` shows every job passed for that head.
5. **Nothing blocking is open.** No P0 or P1; no P2 that breaks an acceptance criterion; every finding has a recorded disposition (`CODE_REVIEW.md` section 15).
6. **Decisions were made the right way.** A change to `docs/specification/`, `docs/decisions/` or `docs/architecture/` has its RFC or ADR and a `vertex-spec-guardian` report (`.claude/skills/vertex-rfc/SKILL.md`). A change to governance (`GOVERNANCE.md`, `AGENTS.md`, `CODE_REVIEW.md`, `PILLARS.md`, `LICENSE`, this harness's rules about review and merging) or to anything else reserved to the owner has the owner's approval of exactly this change, given in the session or recorded on the pull request.
7. **The base is current enough.** The branch merges into today's `main` without conflict and CI ran on that combination.
8. **For code, the evidence is in the handoff** (`GOVERNANCE.md`, "Review and merge"): which expected results were written before the implementation; the mutation check with its survivors argued; the second computation where the output has a meaning that can be computed another way, or the reason there is none.

## The command
```
gh pr merge <n> --squash --admin --match-head-commit <the head SHA from line 3>
```
The SHA is the pull request's head as line 3 established it: the reviewed SHA, or the head the reviewer confirmed adds only board and handoff changes to it. If the head has moved again, the command fails, and that is the gate working.
`--admin` uses the owner's bypass of the ruleset. The owner allows it for one purpose: the account that opens pull requests is also the account that approves them, so GitHub cannot record the reviewer agent's approval. It never stands in for any line of the gate. The command guard refuses a merge without `--squash` and `--match-head-commit`.

## Afterwards
- `gh pr view <n> --json state,mergeCommit`: say "merged" only after reading `MERGED` there, and give the merge commit.
- Open the small pull request that sets the task to `done` on the board, with the review record in its `review` field: who reviewed (the reviewer agent, called what it is), which SHA, the findings and dispositions, the CI run, the merge commit.
- Merge `main` into every open task branch that depends on what just landed (a merge commit, never a rebase of pushed work).
