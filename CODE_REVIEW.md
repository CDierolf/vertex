# Vertex — Code Review and Dispute Resolution Protocol

Version 0.2 — applies to every agent, automated reviewer and human. Who reviews, and what that review may be called, is in GOVERNANCE.md.

## 1. Purpose and independence
Prioritize correctness, security, performance, maintainability and specification compliance, not finding volume. Zero findings is acceptable. Inspect the exact revision, relevant specifications, accepted ADRs, acceptance criteria, affected dependencies, tests and CI. Disclose unavailable context and unexecuted tests.

## 2. Severity
| Level | Meaning | Blocking |
|---|---|---|
| P0 | Critical security, corruption, memory safety or fundamental miscompilation | Yes |
| P1 | Significant correctness or specification defect | Yes |
| P2 | Limited defect or meaningful maintainability risk | Conditional |
| P3 | Minor defect or localized improvement | No |
| P4 | Subjective style or nitpick | No |
| RFC | Proposed architectural or semantic change | Separate approval |

P2 blocks only for violated acceptance criteria, established requirements or documented risk thresholds. Severity reflects demonstrated impact and reachability.

## 3. Evidence and confidence
Each actionable finding needs an ID, reviewed SHA, file/line, severity, confidence, requirement, triggering conditions, expected and actual behavior, impact, proposed correction and verification strategy. Provide a minimal reproduction where practical; rigorous static proof is acceptable.
Confidence: Confirmed (reproduced or conclusively proven), High (strong evidence with limited assumptions), Medium (requires investigation), Low (speculative). Confidence is independent of severity. Low confidence is an investigation request, not a confirmed defect. Credible critical concerns may temporarily block pending investigation; speculation alone is not a confirmed defect.

Canonical findings live in PR review comments, one template per finding; handoffs and PR summaries link to those records.

## 4. Finding lifecycle
Reported, Investigating, Confirmed, Disputed, False Positive, Duplicate, Out of Scope, Accepted Risk, Deferred, Fixed, Verified, Overruled. Preserve original findings and disposition history; never silently delete or reclassify to improve statistics.

## 5. False positives
When challenged, reinspect code and specification, evaluate counterevidence, reproduce where possible, correct assumptions, withdraw or revise disproven findings, and explicitly document why the original was wrong. Never change correct code merely to appease a reviewer. False positives are not fixes.
Accepted risks, duplicates, out-of-scope defects, preferences, unresolved concerns and valid defects fixed during review are distinct dispositions. Passing tests alone does not disprove a finding.

## 6. Accountability
Reviewers must not invent requirements, misrepresent execution, assert unreachable defects without evidence, treat intentional decisions as bugs, demand unapproved rewrites, inflate severity, repeat disproven findings without new evidence, or impose personal preferences.
Implementers must not dismiss findings without evidence, weaken tests to conceal failures, suppress warnings without justification, introduce unrelated fixes, claim correctness from compilation alone, misrepresent incomplete work, or close disputes without disposition. Respond to every substantive finding.

## 7. Dispute resolution
Implementer supplies technical rebuttal; reviewer independently reevaluates; both identify exact disagreement; use targeted tests, specification or independent analysis. After two unsuccessful rebuttal cycles escalate to owner. Further cycles require new evidence or owner direction. Record architectural disputes in GRIPES.md, RFCs or ADRs as appropriate. Do not indefinitely block development through repetitive arguments.

## 8. Scope
Review the change and reasonably affected behavior. Track preexisting defects separately unless the change worsens, depends on or newly exposes them. Distinguish required fixes, optional suggestions, debt, proposals and unrelated defects. Avoid unsolicited refactoring.

## 9. Compiler-specific checks
Consider grammar, precedence, associativity, type inference, overflow, signedness, register allocation, stack alignment, ABI, memory layout, instruction encoding, ELF, relocations, control flow, optimization equivalence, undefined behavior, diagnostics and determinism. Verify observable behavior, not merely executable generation. Add regression tests for confirmed miscompilations where practical.

## 10. Automated findings
Scanners, linters and AI reviews are evidence, not authorities. Evaluate reachability, configuration, supported environments, dependency versions, mitigations, semantics and reproducibility. Narrowly scope and document suppressions; do not disable whole analysis categories for individual false positives.

## 11. Fix verification
Inspect corrective commit; verify original defect is addressed, specification compliance, regression coverage, absence of obvious new defects and applicable validation. Distinguish static verification from runtime execution.

## 12. Completion
Disposition: Approved; Approved with nonblocking suggestions; Changes requested; Blocked pending investigation; Blocked pending architectural decision. Approval binds to reviewed SHA. Material subsequent changes require review of affected code. Reopen resolved findings only with new evidence or regression. Approved dispositions remain in review until merge, then done; changes requested returns to in_progress; investigation or architectural blockers remain in review with the blocker recorded, unless the registry supports a blocked state.

## 13. Metrics
Track confirmed findings, false positives, duplicates, overruled findings, escaped defects, verified fixes, turnaround, reopened findings and unresolved disputes. Precision = confirmed / (confirmed + false positives); exclude unresolved findings, report N/A for zero denominator. Count distinct defects ever substantiated (including Fixed, Verified, Deferred or Accepted Risk when substantiated); count only explicitly disproven findings as false positives. Overruled findings are classified by evidence, not the ruling alone. Metrics are diagnostic, not quotas; do not penalize legitimate uncertainty.

## 14. Grievances
Record repeated false positives, severity inflation, ignored specifications, dismissed verified defects, architectural churn, misrepresented validation and repeated unsupported disputes in GRIPES.md. Focus on evidence and engineering behavior. Owner has final authority.

## 15. Merge policy
No unresolved P0/P1 findings may merge. Blocking P2 must be fixed or explicitly accepted by owner. Nonblocking findings may be deferred in the registry of record. Deferred nonblocking findings, authorized Accepted Risk and documented Overruled dispositions count as resolved for the charter's definition of done; this protocol defines review resolution subject to mandatory governance gates. Exceptional overrides must document rationale, risk and approver; they do not turn defects into false positives. Required CI and review must follow governance.

## 16. Principle
Neither reviewer nor implementer is automatically right. Specifications, reproducible evidence and observable behavior determine correctness. When insufficient, the owner decides.
