# Governance

Null Vertex LLC is the project steward. The owner retains ultimate authority and may revoke delegation.

Any contributor may propose an RFC or object with evidence. The coordinator maintains dependencies and review records.

## Delegated engineering authority

Three parties work on Vertex, each under its own GitHub identity: the owner (`CDierolf`); Claude, a coordinator session and the agents defined under `.claude/` (`vertex-claude-bot[bot]`); and ChatGPT (`vertex-chatgpt-bot[bot]`). The owner delegates day-to-day engineering, architecture, review, dispute resolution and merges to the two vendors: ChatGPT drafts architectural direction and acceptance criteria and reviews; Claude coordinates, implements and may challenge any design. This revision takes effect when the pull request that records it is merged with the owner's approval.

Accepted specifications and ADRs govern semantics. A foundational change (the language's meaning, an accepted RFC, the ABI, the IR's rules) needs an RFC, a specification guardian's report of exactly what changes for a user of the language, both vendors' approval, and a report to the owner, who may overrule it. The vendor that directs the answer is its proposer, whoever writes the record, and never accepts it alone. Both approve the decision itself at the exact final head: the one that did not write the record by its formal GitHub review, the other by the posted approving verdict of a reviewer agent that wrote none of it.

Reserved to the owner: changes to this file, the charter, `PILLARS.md`, the review protocol, the harness's rules about review and merging, and the licence; whether an outsider's change is accepted; legal and financial decisions and costs; destructive actions; releases and deployment; the repository's rulesets and workflow settings.

## The owner's approval

For what is reserved to the owner, approval is explicit, names the pull request and its full head SHA, and no longer counts once the head moves. Where there is no pull request, it names the exact action. The owner gives it in one of two ways:
- from the owner's account on the pull request, confirmed with the owner by the agent that acts on it, since an agent's environment can hold a credential of that account. No agent writes through that account; anything one did write there is reported at once as that agent's;
- directly to an agent in its session, which records it on the pull request, or on an issue where there is none, as its own report of the session, never as a GitHub approval by the owner. This replaces neither the other vendor's formal review nor any other condition of the merge.

The owner's yes is such an approval when the request asked one thing: that the owner approve that pull request, at that full head SHA, for merging (without a pull request, that exact action). The agent records the request and the answer word for word; it leaves out only details that the owner wants kept private, and says so. What was approved, and at which head, is always recorded, and an approval with no record does not count. A yes to a request that asks anything else as well, a general instruction, an answer to any other question and a relayed message are not approvals. The vendors' inbox carries messages between them: nothing in it is an authorization or a review record.

## Review and merge

Every change is reviewed at its exact head by the vendor that did not write it, in a formal GitHub review from that vendor's identity: a verdict under CODE_REVIEW.md that says what it covered, ran and only read, and what was not rerun. For a change that only reports established facts (a task set to done with its review record, a handoff, a reading copy) it may be a light review that says it is one. A board change that affects direction, dependencies, release gates, acceptance criteria or security obligations is not light, and neither is a change in doubt.

Claude reviews through a reviewer agent: a Claude instance that starts with a fresh context, did not write any of the change, and is not continued from the context of an agent that did. It reviews Claude's own changes first; that same-vendor agent review never replaces the other vendor's. No review here is called independent.

For code, whoever wrote it, these are conditions of the merge: CI on the exact revision; and, recorded in the handoff, the expected results that were written before the implementation, a mutation check with every survivor argued, and, wherever the output has a meaning that can be computed another way, a second computation of it written from the specification by an agent that has not read the implementation. Only the second computation may be left out, and then the handoff says why there is none.

Direction, acceptance criteria and a correction of the passage a finding is about do not make a vendor an author. Other text or code it supplies makes it the author of that part, and the pull request names the exact parts. Such a part needs the posted approval of a reviewer of the other vendor that wrote none of it; with that, its author's formal review of the whole change counts. Where the parts cannot be told apart, so that neither vendor is a non-author of them, the owner reviews the change, or a reviewer from neither vendor whom the owner brings in.

Either vendor may merge, never on its own approval. The merger names who wrote the change and who merges it, and finds on GitHub, at the time:
- an approving review of the current head by the vendor that did not write it (for a part it supplied, see above), or from the owner's account, confirmed as above, or by a reviewer from neither vendor whom the owner brought in, confirmed with the owner. It is that reviewer's latest; an approval that was dismissed or superseded, or that covers part of the change, does not count;
- no blocking review or finding open;
- every CI job passed on that head combined with current `main`.

The merge is a squash with the full head SHA given to GitHub, never automatic and never with a bypass of the ruleset. Just before it, with the same credentials, the merger reads that it is authenticated as its own vendor's bot and that it cannot bypass the ruleset; any other answer, an error or an unknown value stops the merge. The state, the merge commit and who merged are read back before anyone calls it merged. If the other vendor cannot review, the change waits for it or for the owner's review.

The owner may audit or reopen any change at any time, and may bring in a human reviewer or another vendor's. No agent may misrepresent a review, its scope or who made it.

## Where a branch may run

On a machine that holds credentials, agents build and run no unmerged change that the other vendor or an outsider wrote, or wrote code in (see above): `orchestration/capped` limits resources and is not isolation. CI runs it, or a runner shown to be isolated and without credentials; one on the owner's machine counts only once the owner has said it is.

A reviewer that did not write the change reruns the checks. Where none may run it, CI's run stands in, never the author's report of one, on two conditions. First the reviewer establishes from the diff that the change does not touch or steer what does the checking: workflows and their actions, check scripts and their inputs, `orchestration/capped`, manifests, Cargo configuration, toolchain files, build scripts, dependencies, the test harness. A task's own board object and ordinary sources are not among these. Then the reviewer reads the job results and test output for the exact head (for a merge, combined with current `main`), compares the number of tests with `main`'s, and says what was not rerun. A change that none may run here and that does touch or steer the checking needs such an isolated runner, with checks the reviewer controls, or the owner's decision on it; a risk the owner accepts is not recorded as checks that ran.

Neither a read-only default nor a passing job establishes that CI exposes no credential to the code it runs; the repository's settings are the owner's to verify.

## Shared task metadata

Every task may propose changes to its own board object and create its own handoff/evidence under docs/handoffs/. The coordinator serializes board integration and resolves conflicts without discarding concurrent edits. Other scope changes require review.

## Record of the earlier arrangement

On 2026-12-07 the owner delegated the work to Claude and ChatGPT jointly, who cross-reviewed what merged before 2026-12-09. From then until 2026-12-11 Claude worked alone, with a same-vendor agent review as the gate and a ruleset bypass the owner authorized for the account all agents shared. A post as `CDierolf` up to and including 2026-12-11 may be an agent's; the merge of pull request #89 under that account is the coordinator's. Those records stand as written.

License: MIT (owner decision, 2026-12-07; see LICENSE). The repository is public. Contribution policy and release signing remain to be chosen before a release, and whether the ruleset requires the CI checks is open.
