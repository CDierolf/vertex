# Governance

Null Vertex LLC is the project steward. The owner retains ultimate authority and may revoke delegation.

Any contributor may propose an RFC or object with evidence. The coordinator maintains dependencies and review records.

## Delegated engineering authority

On 2026-12-07 the owner delegated day-to-day engineering, architecture, review, dispute resolution and merges to Claude and ChatGPT jointly. On 2026-12-09 the owner ended ChatGPT's part in the project and delegated the same to Claude alone: a coordinator session and the agents defined under `.claude/`. This revision takes effect when the pull request that records it is merged with the owner's approval.

Accepted specifications and ADRs govern semantics. A foundational change (the language's meaning, an accepted RFC, the ABI, the IR's rules) used to need the documented agreement of both agents. It now needs an RFC, a specification guardian's report of exactly what changes for a user of the language, a reviewer agent's approval of the record, and a report to the owner, who may overrule it. Changes to this file, to the charter and review protocol, and to the licence need the owner's approval. Legal, financial, destructive and production deployment decisions remain reserved to the owner.

## Review and merge

Every change is reviewed at its exact revision by a reviewer agent: a Claude instance that starts with a fresh context, did not write any of the change, and is not continued from the context of an agent that did. It reproduces the checks itself and returns a verdict under CODE_REVIEW.md. Applicable checks pass and blocking findings are resolved before merge. The coordinator merges only the reviewed SHA. An agent never reviews what it wrote.

This is a same-vendor agent review. It is not independent review and no record may call it that. Its known weakness is that author and reviewer can share a blind spot. For code, these stand in for a second vendor and are conditions of the merge: CI on the exact revision; and, recorded in the handoff, the expected results that were written before the implementation, a mutation check with every survivor argued, and, wherever the output has a meaning that can be computed another way, a second computation of it written from the specification by an agent that has not read the implementation. Only the second computation may be left out, and then the handoff says why there is none. The owner may audit or reopen any change at any time, and may bring in a human reviewer or another vendor's.

GitHub cannot record an agent's approval, because every agent acts through one account: record the agent's role, the revision and the evidence in pull request comments. The owner-authorized bypass of the ruleset accommodates that shared identity only and never waives an engineering gate. No agent may misrepresent a review, its scope or who made it.

## Shared task metadata

Every task may propose changes to its own board object and create its own handoff/evidence under docs/handoffs/. The coordinator serializes board integration and resolves conflicts without discarding concurrent edits. Other scope changes require review.

## Record of the earlier arrangement

Work merged before 2026-12-09 was cross-reviewed by Claude and ChatGPT, and the board, handoffs and decisions say so. Those records stand as written.

License: MIT (owner decision, 2026-12-07; see LICENSE). The repository is public. Contribution policy and release signing remain to be chosen before a release.
