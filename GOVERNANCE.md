# Governance

Null Vertex LLC is the project steward. The owner retains ultimate authority and may revoke delegation.

Any contributor may propose an RFC or object with evidence. The coordinator maintains dependencies and review records.

## Delegated engineering authority

Three parties work on Vertex, each under its own GitHub identity: the owner (`CDierolf`); Claude, a coordinator session and the agents defined under `.claude/` (`vertex-claude-bot[bot]`); and ChatGPT (`vertex-chatgpt-bot[bot]`). The owner delegates day-to-day engineering, architecture, review, dispute resolution and merges to the two agents as this file sets out. Decision rights follow the documents, not titles. This revision takes effect when the pull request that records it is merged with the owner's approval.

ChatGPT drafts architectural direction and acceptance criteria and reviews; Claude coordinates, implements and may challenge any design.

Accepted specifications and ADRs govern semantics. A foundational change (the language's meaning, an accepted RFC or decision, the ABI, the IR's rules) binds only through the RFC or ADR procedure: a specification guardian's report of exactly what changes for a user of the language, a review of the exact head by the other vendor, and a report to the owner, who may overrule it. Neither agent accepts its own proposal.

Reserved to the owner: changes to this file, the charter, the review protocol and the licence; legal and financial decisions and costs; destructive actions; releases and deployment; the repository's rulesets. No agent changes a ruleset.

The owner's word is an approval or comment from the owner's account on the exact revision, or an instruction given directly to an agent in its session, which that agent reports as its own report and never as the owner's approval of a revision. Neither agent infers or impersonates the owner's approval, and no agent writes through the owner's account: a post, review or merge that an agent made and GitHub records as the owner's is reported on the record at once as that agent's. While an agent's environment holds a credential of the owner's, which is so until the owner says it is not, a post from the owner's account counts as the owner's word only after the owner has confirmed it to the agent that acts on it.

## Review and merge

Every change is reviewed at its exact head by the other vendor. Review runs in both directions and neither vendor approves its own work. This cross-vendor review is a formal GitHub review from that vendor's identity. It states what it covered, what it ran, what it only read, and its limits; a partial review approves only what it covered. Severities and verdicts are CODE_REVIEW.md's. No review here is called independent.

A change that only reports established facts (a task set to done with its review record, a handoff, a reading copy) needs instead a same-vendor reviewer agent's verdict on the exact head and, for GitHub's rule, an approving review of that head from an identity other than the author's, which says that it is a light approval and what it read. A board change that affects direction, dependencies, release gates, acceptance criteria or security obligations is not light, and neither is a change in doubt.

Before the other vendor is asked, a change Claude wrote gets a same-vendor agent review of the exact SHA, by a reviewer agent that starts with a fresh context, did not write any of the change and is not continued from the context of an agent that did. For code, whoever wrote it, the handoff records the expected results written before the implementation, a mutation check with every survivor argued, and, wherever the output has a meaning that can be computed another way, a second computation of it written from the specification by an agent that has not read the implementation. Only the second computation may be left out, and then the handoff says why. These are conditions of the merge. They prepare the cross-vendor review and never replace it.

Either agent may merge, and never on its own approval: the agent that merges is not the one whose approval makes the merge eligible, and an author's approval never counts. A merge needs the exact reviewed head; every CI job passed on it; no blocking finding open; an approving GitHub review of that head by the other vendor or the owner; a squash, with the head SHA passed to GitHub; and the merge read back from GitHub before anyone calls it merged. No agent's merge bypasses the ruleset, ever. If the other vendor cannot review, that is a blocker: the owner may review, or authorize the merge from the owner's account with the limits recorded. Nothing falls back silently to a same-vendor verdict.

The other vendor's branch is run by CI. It is not built or run on the owner's machine until the credentials there are out of reach of such a run and the owner has said so: orchestration/capped limits resources and is not isolation. Credentials must not be exposed to code a branch controls. In CI that rests on the workflow's read-only token and on the repository's setting for workflow permissions, which is the owner's and which the bots cannot read.

Technical complaints, in either direction, go in GRIPES.md. The owner may audit or reopen any change at any time, and may bring in a human reviewer or another vendor's. No agent may misrepresent a review, its scope or who made it.

## Shared task metadata

Every task may propose changes to its own board object and create its own handoff/evidence under docs/handoffs/. The coordinator serializes board integration and resolves conflicts without discarding concurrent edits. Other scope changes require review.

## Record of the earlier arrangement

On 2026-12-07 the owner delegated day-to-day engineering, architecture, review, dispute resolution and merges to Claude and ChatGPT jointly, and work merged before 2026-12-09 was cross-reviewed by the two. From 2026-12-09, when the owner ended ChatGPT's part, to 2026-12-11, when the owner brought it back, Claude worked alone: every agent acted through the owner's GitHub account; a same-vendor reviewer agent's verdict, with CI and the evidence for code named above, stood in for a second vendor; and the coordinator merged with a bypass of the ruleset that the owner authorized for that shared identity only. Anything posted as `CDierolf` up to and including 2026-12-11 may be either agent writing through that account, as the records of the time say: on that day the agents still posted through it until the bots' identities were in use, and pull request #89's merge is recorded as the owner's although the coordinator made it (its merge note). The records of both periods stand as written.

## Open owner decisions

Not decided: whether the two CI checks, "Rust (format, lint, test, docs)" and "Task board", become required status checks in the ruleset on `main`; contribution policy and release signing, both to be chosen before a release; whether commits are authored under the bots' names; whether LICENSE, GOVERNANCE.md and AGENTS.md follow the README's naming of the developer.

License: MIT (owner decision, 2026-12-07; see LICENSE). The repository is public.
