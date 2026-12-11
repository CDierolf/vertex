# Vertex shared engineering charter

Applies to all human and AI contributors; project owner (Null Vertex LLC) retains final policy, scope and architectural authority.

## Mission and authority
Build a genuine native, eventually self-hosting language and integrated application platform, not a JS transpiler or framework wrapper. Prefer correctness, security, predictable performance, transparent abstractions and measurable developer experience. Read PROJECT.md for scope and ROADMAP.md for milestones.

Repository state, accepted specifications and ADRs are authoritative; chat history and agent claims are not. The proposed v0.1 specification is a draft until accepted. Report ambiguity instead of guessing. Approved specifications override examples. If specifications conflict, record the conflict and seek resolution. Agents may propose changes but may not silently redefine semantics.

## Workflow
- Before work: inspect status, branch, relevant source and task dependencies; preserve user changes. Read the applicable specs and decisions.
- Claim one task in the task registry or GitHub issue; record primary, reviewer, base commit, branch, allowed paths, criteria and dependency status.
- Use a dedicated branch/worktree. Do not modify another contributor's active work or shared interfaces without coordination.
- Implement only the task scope. Add positive, negative and regression tests. Run actual checks; disclose skipped or unavailable checks.
- Create an engineering handoff with commit SHA, commands/results, limitations and review requests. A reviewer that did not write the change inspects the diff and reruns the checks, or, for a branch that GOVERNANCE.md does not allow to be run on the owner's machine, takes them from CI's run of the exact head and says so; do not manufacture approvals or results, and do not call a review independent when it is not.
- Resolve findings and pass CI. Foundational changes and merges follow delegated authority and review under GOVERNANCE.md; owner-reserved decisions require owner approval. No self-approval. No force-pushing. Never delete work or overwrite secrets.
- If blocked, document exact blocker and the smallest decision needed. Continue unrelated authorized ready tasks where possible.

## Architecture governance
Use RFCs for new syntax, semantics, memory/concurrency, ABI/IR changes, security boundaries, reactivity or SQL semantics, and breaking changes. Use ADRs for significant implementation/architecture decisions. Mark records Proposed, Accepted, Rejected, Superseded or Deprecated, including reviewer and delegated decision or owner decision as applicable. Only accepted decisions are binding. Routine bug fixes may use the abbreviated issue/PR workflow.

## Quality gates
- Defined semantics and useful source diagnostics; no silent grammar changes.
- Unit, conformance, negative, integration, regression and end-to-end tests; fuzz input parsers/emitters when appropriate.
- Correctness before optimization. Use actual benchmark measurements, pinned environments and reproducible commands.
- No unsupported claims of memory safety, security or performance. Do not implement custom production cryptography/TLS.
- Keep compiler, standard library, runtime and packages independently testable. Avoid unnecessary external dependencies, but prefer mature audited components where warranted.
- No credentials in commits, logs, tests or handoffs; use test fixtures and least privilege.
- Document unsafe assumptions, untrusted inputs, boundaries, compatibility and failure modes.
- Do not run destructive database operations, external deployments, or irreversible Git operations without owner authorization.

Definition of done: accepted criteria demonstrated, tests pass, relevant docs updated, review findings resolved, required approvals recorded, integrated after review. Code generation alone is not completion.

See orchestration/PLAYBOOK.md for operational coordination and docs/handoffs/TEMPLATE.md for evidence format.

## Agent harness
Claude's agents, skills and hooks that carry out this charter are checked in under .claude/ and described in .claude/README.md. They are part of the repository: changed by pull request, reviewed, and validated in CI by orchestration/check_harness.py. Run anything this repository builds only through orchestration/capped.

## Mandatory engineering priorities

Read PILLARS.md before every engineering assignment and review. Apply its ordered priorities to design, implementation, RFCs, ADRs and disputes. Read and follow CODE_REVIEW.md when present; do not treat unmerged proposals as binding policy.
