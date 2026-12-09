---
name: vertex-review
description: How a Vertex pull request is reviewed by a reviewer agent and how that review is recorded - briefing without leading, what to attack in compiler code, the verdict format, dispositions and re-review. Use it when reviewing a revision or when dispatching and recording a review.
---
# Reviewing a revision

The standard is `CODE_REVIEW.md`: severities P0 to P4, the evidence a finding needs, the life of a finding, and what counts as a false positive. This page is how that standard is applied here.

## What this review is, and is called
The reviewer is a Claude agent with a fresh context that did not write the change. That removes the author's assumptions; it does not remove the blind spots the model shares with the author. Every record of it says **"Claude reviewer agent: same-vendor agent review"**. It is never called independent. `GOVERNANCE.md` names what stands in for a second vendor: expectations written before the code, a second computation of the answer, the mutation check, CI, and the owner's right to audit anything.

## For the coordinator: the brief
Give the reviewer: the pull request number, the exact SHA, the base, the task ID, and where the specification and handoff are. List what other agents already covered so that it spends its effort elsewhere. Do not give it your opinion of the change, the author's reasoning beyond what the handoff says, or the verdict you expect: a reviewer handed a conclusion returns it.

The reviewer is never the agent that wrote the change, and never an agent continued from the author's context.

## For the reviewer: where defects are in a compiler
- **Meaning**: for each construct, the specification's sentence against what the code does. Wrapping, overflow, division and remainder at the extremes, evaluation order, short circuits, the scope of names, what traps and with which status.
- **Boundaries between stages**: what does this stage assume that the stage before does not actually promise? What does it promise that the next stage will rely on?
- **Malformed input** at this stage's own boundary: it must be rejected with a diagnostic at the right position, never panic, never be accepted.
- **Limits**: at, below and above every one; and whether anything is limited that the specification does not limit.
- **Size and depth**: growth faster than the input; recursion on input; allocation on malformed input.
- **Determinism**: the same input gives the same output and the same diagnostics in the same order.
- **Native code, when present**: encodings against the manual and not against the encoder's own tests, stack alignment at every call, registers that live across calls, branch distances, the ELF header fields against the specification of the format. Run what is built and compare what it does, never only that it runs.
- **Tests**: would each one fail if the code were wrong? A test that restates the implementation proves nothing.
- **The handoff**: every number and count in it.

## The verdict
The form in `.claude/agents/vertex-reviewer.md`. The approval is of one SHA. Any later commit that changes code is reviewed again; a commit that changes only the task's board object or its handoff needs the reviewer to confirm exactly that from the diff.

## For the coordinator: the record
1. Post the verdict on the pull request unedited, headed: `**Claude reviewer agent: same-vendor agent review of <SHA>**`.
2. Verify every finding yourself before acting. Then one of: fixed in `<commit>` with a test that fails without the fix; disputed, with evidence; false positive, with the reason the finding was wrong; deferred or accepted, only where `CODE_REVIEW.md` section 15 allows. Never change correct code to satisfy a reviewer, and never weaken a test to pass.
3. Two rounds of rebuttal without agreement go to the owner.
4. The findings and their dispositions go into the handoff and, at merge, into the task's `review` field on the board.
