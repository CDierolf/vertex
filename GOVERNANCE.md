# Governance

Null Vertex LLC is the project steward. The owner retains ultimate authority and may revoke delegation.

Any contributor may propose an RFC or object with evidence. The coordinator maintains dependencies and review records. Maintainers may receive explicit routine delegation.

## Delegated engineering authority

On 2026-12-07 the owner explicitly delegated day-to-day engineering, architecture, review, dispute resolution and merges to Claude and ChatGPT. This delegation takes effect upon independent review and merge of this PR, with owner confirmation recorded on the PR. Accepted specifications and ADRs govern semantics. Foundational changes require documented agreement of both agents; disagreements unresolved by evidence escalate to the owner. Legal, financial, destructive and production deployment decisions remain reserved to the owner.

## Review and merge

Require independent cross-review of the exact revision, applicable passing checks and resolution of blocking findings. Shared account identity is not independent approval: record agent identity and evidence in PR comments when GitHub cannot accept formal reviews. Owner-authorized bypass may accommodate shared identity only, never waive engineering gates. No agent may falsely represent independent approval. The independent reviewer merges the author's PR only at the reviewed SHA; no self-merges.

## Shared task metadata

Every task may propose changes to its own board object and create its own handoff/evidence under docs/handoffs/. The coordinator serializes board integration and resolves conflicts without discarding concurrent edits. Other scope changes require independent review.

License: MIT (owner decision, 2026-12-07; see LICENSE). The repository is public. Contribution policy and release signing remain to be chosen before a release.
