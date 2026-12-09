---
name: vertex-rfc
description: What to do when a Vertex change would alter or extend the language's meaning, an accepted decision, the ABI, the IR's rules or governance, or when the specification does not decide a case - how to write the RFC or ADR and who accepts it. Use it before implementing anything the accepted specification does not already require.
---
# Deciding, as opposed to implementing

Agents build what is decided. They do not decide what Vertex is while building it.

## Which record
| The change | Record | Accepted by |
| --- | --- | --- |
| New or changed syntax or meaning; memory or concurrency model; ABI; the IR's rules; a security boundary; anything breaking | RFC under `docs/` as `AGENTS.md` describes | the coordinator, after a `vertex-spec-guardian` report of exactly what changes for a user of the language and a `vertex-reviewer` approval of the record; the owner is told of every one accepted and may overrule it |
| A significant choice of implementation or architecture that leaves the language's meaning alone | ADR in `docs/decisions/`, numbered after the last | the coordinator, after a `vertex-spec-guardian` verdict that it leaves the meaning alone and a `vertex-reviewer` approval |
| A case the specification does not decide, met while implementing | an ADR proposing the answer; the implementation may follow it only as "proposed" and says so in its handoff | as the row it falls under |
| Governance, licence, anything legal or financial, anything destructive, a release or deployment, the repository's rulesets | none of the above: ask the owner | the owner |

A foundational change used to need the agreement of two agents from different vendors. It now needs the three things in the first row, each done by a different agent, and a report to the owner. That is a weaker safeguard than the one it replaces, so use it sparingly: the cheapest foundational change is the one the accepted specification already answers.

## Writing one
State the question in one sentence. Give the options with what each costs against the ordered priorities in `PILLARS.md`: security and correctness, then performance, then developer experience, then maintainability, then independence. Give the evidence: the specification's text, a measurement, what other languages chose and why. Recommend one option and say what would change your mind. Mark it `Proposed`. Only `Accepted` records bind.

## While waiting
Record the blocker on the task (`blocker` in its board object) with the smallest decision that would unblock it, and continue with work that does not depend on the answer. Do not implement the option you expect to win.
