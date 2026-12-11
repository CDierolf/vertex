---
name: vertex-merge
description: The gate a Vertex pull request must pass before it is merged, and the only command that merges it. Use it every time a pull request is about to be merged, with no exceptions for small or urgent changes.
argument-hint: [pull request number]
---
# Merging pull request $ARGUMENTS

A merge cannot be taken back quietly. Every line below is checked now, against GitHub, not remembered from earlier in the session.

## The gate: all nine, or no merge
1. **A verdict exists.** For a change Claude wrote, a `vertex-reviewer` agent returned `APPROVED` or `APPROVED WITH NONBLOCKING SUGGESTIONS`, and that verdict is posted on the pull request.
2. **The reviewer did not write it.** The reviewing agent neither wrote any of the change nor was continued from the context of an agent that did.
3. **It is the same revision.** `gh pr view <n> --json headRefOid` equals the SHA in the verdict and in the review of line 9. If commits were added since, the only ones allowed without a new verdict change nothing but the task's own board object and its handoff, and the same reviewer has confirmed exactly that for the new head, in words posted on the pull request. The review of line 9 is always of the head itself.
4. **CI passed on that revision.** `gh pr checks <n>` shows every job passed for that head.
5. **Nothing blocking is open.** No P0 or P1; no P2 that breaks an acceptance criterion; every finding has a recorded disposition (`CODE_REVIEW.md` section 15).
6. **Decisions were made the right way.** A change to `docs/specification/`, `docs/decisions/` or `docs/architecture/` has its RFC or ADR and a `vertex-spec-guardian` report (`.claude/skills/vertex-rfc/SKILL.md`). A change to governance (`GOVERNANCE.md`, `AGENTS.md`, `CODE_REVIEW.md`, `PILLARS.md`, `LICENSE`, this harness's rules about review and merging) or to anything else reserved to the owner has the owner's approval of exactly this revision, from the owner's account on the pull request, which the owner has confirmed in this session as theirs while `GOVERNANCE.md`'s condition on the owner's credentials is unmet. What the owner said in the session is not, alone, that approval.
7. **The base is current enough.** The branch merges into today's `main` without conflict and CI ran on that combination.
8. **For code, the evidence is in the handoff** (`GOVERNANCE.md`, "Review and merge"): which expected results were written before the implementation; the mutation check with its survivors argued; the second computation where the output has a meaning that can be computed another way, or the reason there is none.
9. **The other vendor approved this head on GitHub.** `gh api repos/CDierolf/vertex/pulls/<n>/reviews` shows a review with state `APPROVED` whose `commit_id` is the head of line 3, from `vertex-chatgpt-bot[bot]` or from the owner, `CDierolf`, the latter confirmed with the owner as line 6 says. Claude's approval never makes eligible a merge that Claude performs: a change ChatGPT wrote and Claude approved is merged by ChatGPT, or by you after the owner approves it. An author's own approval never counts. Outside the light tier (`GOVERNANCE.md`, "Review and merge") the review is a cross-vendor review that says what it covered, ran and only read; what a partial review did not cover is not approved. If ChatGPT cannot review, stop and tell the owner: line 1 never stands in for this one.

## The command
```
gh api -X PUT repos/CDierolf/vertex/pulls/<n>/merge -f merge_method=squash -f sha=<the head SHA from line 3>
```
The SHA is the pull request's head as line 3 established it, the one the review of line 9 approved, written out in full: the guard refuses a short SHA or a variable. That GitHub refuses the call when the head is no longer that commit is its documentation, not something tried here.
No bypass, ever: neither bot has one, and `--admin` is gone. `gh pr merge` is not used because it was seen to refuse where GitHub accepted the call above with no bypass (pull request #87's merge note; not explained). The command guard is a net for mistakes: in the spellings it recognises it refuses a merge by either command that is not a squash at one full SHA, or that uses `--admin` or `--auto`. It does not recognise, among others, an option between `gh`, `pr` and `merge`, a command continued over lines, quoting that hides an option, `eval`, GraphQL, another program, or `gh` under another name, and it cannot know that the SHA is the reviewed head: that is line 3.

## Afterwards
- `gh api repos/CDierolf/vertex/pulls/<n> --jq '[.merged,.merged_by.login,.merge_commit_sha]'`: say "merged" only after reading `true` there, and give the merge commit. If `merged_by` is not `vertex-claude-bot[bot]`, say so on the pull request and to the owner at once.
- Open the small pull request that sets the task to `done` on the board, with the review record in its `review` field: who reviewed (each reviewer called what it is: same-vendor agent review, cross-vendor review), which SHA, the findings and dispositions, the CI run, the merge commit.
- Merge `main` into every open task branch that depends on what just landed (a merge commit, never a rebase of pushed work).
