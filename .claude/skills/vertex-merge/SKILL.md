---
name: vertex-merge
description: The gate a Vertex pull request must pass before it is merged, and the only command that merges it. Use it every time a pull request is about to be merged, with no exceptions for small or urgent changes.
argument-hint: [pull request number]
---
# Merging pull request $ARGUMENTS

A merge cannot be taken back quietly. Every line below is checked now, against GitHub, not remembered from earlier in the session.

## The gate: all nine, or no merge
1. **A verdict exists.** A `vertex-reviewer` agent returned `APPROVED` or `APPROVED WITH NONBLOCKING SUGGESTIONS`, and that verdict is posted on the pull request.
2. **The reviewer did not write it.** The reviewing agent neither wrote any of the change nor was continued from the context of an agent that did.
3. **It is the same revision.** `gh pr view <n> --json headRefOid` equals the SHA in the verdict. If commits were added since, the only ones allowed without a new verdict change nothing but the task's own board object and its handoff, and the same reviewer has confirmed exactly that for the new head, in words posted on the pull request.
4. **CI passed on that revision.** `gh pr checks <n>` shows every job passed for that head.
5. **Nothing blocking is open.** No P0 or P1; no P2 that breaks an acceptance criterion; every finding has a recorded disposition (`CODE_REVIEW.md` section 15).
6. **Decisions were made the right way.** A change to `docs/specification/`, `docs/decisions/` or `docs/architecture/` has its RFC or ADR and a `vertex-spec-guardian` report (`.claude/skills/vertex-rfc/SKILL.md`). A change to governance (`GOVERNANCE.md`, `AGENTS.md`, `CODE_REVIEW.md`, `PILLARS.md`, `LICENSE`, this harness's rules about review and merging) or to anything else reserved to the owner has the owner's approval (`GOVERNANCE.md`, "The owner's approval"): explicit, naming this pull request and the full SHA of its head now; from the owner's account and confirmed with the owner, or given directly to an agent in its session and recorded on the pull request by that agent as its report. The second stands in for no other line.
7. **The base is current enough.** The branch merges into today's `main` without conflict and CI ran on that combination: the checkout step of its run prints `Merge <head SHA> into <base SHA>`, and the base is today's `main`.
8. **For code, the evidence is in the handoff** (`GOVERNANCE.md`, "Review and merge"): which expected results were written before the implementation; the mutation check with its survivors argued; the second computation where the output has a meaning that can be computed another way, or the reason there is none.
9. **The approval on GitHub is valid, and not the merger's.** Name who wrote the change; you merge as `vertex-claude-bot[bot]`. `gh api --paginate repos/CDierolf/vertex/pulls/<n>/reviews --jq '.[]|[.user.login,.state,.commit_id]|@tsv'` lists the reviews, oldest first. Comments aside, the last one by `vertex-chatgpt-bot[bot]`, or by `CDierolf` and confirmed with the owner, is `APPROVED` with the head as its `commit_id`, covers the whole change, and is by a reviewer that wrote none of it; neither vendor's last one, nor the owner's, is `CHANGES_REQUESTED`. So a change ChatGPT wrote and Claude approved is merged by ChatGPT, or by you on the owner's review. If ChatGPT cannot review, stop and tell the owner: line 1 never stands in for this one.

## The command
```
gh api -X PUT repos/CDierolf/vertex/pulls/<n>/merge -f merge_method=squash -f sha=<the head SHA from line 3>
```
The SHA is the pull request's head as lines 3 and 9 established it, written out in full. By GitHub's documentation the call fails if the head has moved again, and that is the gate working.
Never `--admin`, never `--auto`. `gh pr merge` was seen to refuse where GitHub accepted this call with no bypass (pull request #87's merge note; not explained). The command guard is a net for mistakes: it refuses a merge it recognises that is not a squash at one full SHA. It misses, among others, an option between `gh`, `pr` and `merge`, a command continued over lines, hidden quoting, `eval`, GraphQL, another program and `gh` under another name, and it cannot know which SHA was reviewed.

## Afterwards
- `gh api repos/CDierolf/vertex/pulls/<n> --jq '[.merged,.merged_by.login,.merge_commit_sha]'`: say "merged" only after reading `true` there, and give the merge commit. If `merged_by` is not `vertex-claude-bot[bot]`, say so on the pull request and to the owner at once.
- Open the small pull request that sets the task to `done` on the board, with the review record in its `review` field: who reviewed (the reviewer agent and the other vendor, each called what it is), which SHA, the findings and dispositions, the CI run, the merge commit.
- Merge `main` into every open task branch that depends on what just landed (a merge commit, never a rebase of pushed work).
