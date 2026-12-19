# Multi-agent orchestration playbook

## Roles
Owner: ultimate authority and reserved decisions; delegated engineering authority follows GOVERNANCE.md.
Coordinator: maintains task dependency graph, claims and interface contracts; dispatches agents; is the only Claude agent that pushes, opens pull requests, posts and merges. The main Claude Code session.
ChatGPT: the second vendor, under its own GitHub identity; its part and the cross-vendor review are in GOVERNANCE.md.
Primary: implementation and evidence (the vertex-implementer agent, or the coordinator itself). Reviewer: adversarial verification of the exact revision by a vertex-reviewer agent that did not write it. Supporting agents: vertex-mutator tests the tests, vertex-prober computes the answer a second way from the specification, vertex-spec-guardian watches for changes of meaning. Definitions and models: .claude/README.md. A review by an agent of the same vendor is recorded as that and never as independent.

## Task state machine
backlog -> spec_required -> ready -> in_progress -> independent_review -> validation -> awaiting_approval -> done
Any blocked task records blocker and prerequisite; review rejection returns to in_progress. A task is ready only when prerequisites are done, relevant specifications accepted and allowed paths/interfaces defined. Tasks may propose changes to their own board object; coordinator serializes integration and resolves conflicts. GitHub issue/board may replace registry if documented, not duplicate independently.

## Dispatch
1. Read registry, git status and accepted ADRs. Select earliest unblocked task (priority and dependencies).
2. Reserve task, primary, reviewer, allowed paths, base SHA and acceptance tests. Use feat/VTX-NNN-slug or fix/... or rfc/... branch.
3. Create isolated worktree from accepted base (example commands below). Don't reset a dirty branch. The primary checkout stays on main and nobody works in it.
4. Primary commits focused changes and creates a handoff from template.
5. Reviewer checks out exact commit, inspects specs/diff, reproduces checks (or takes them from CI's run of that commit where GOVERNANCE.md does not allow the branch to be run locally), reports findings with severity and file/line references.
6. Resolve findings, run CI again on updated SHA; review evidence must match final SHA. The other vendor's approving GitHub review of the final SHA, or the owner's, authorizes the merge under GOVERNANCE.md; the coordinator merges only through the gate in .claude/skills/vertex-merge/SKILL.md; update task status only after integration.
7. Sync ready dependencies with new main; resolve conflicts normally; never discard someone else's changes.

Example (replace task number/base with actual assignment):
```bash
git status --short
git worktree add -b feat/VTX-003-lexer ../vertex-vtx-003 main
# work in ../vertex-vtx-003; review exact commit in a separate worktree
```

## Parallelism boundaries
One writer per module/interface. Lexer and ELF encoding can proceed concurrently after shared contracts; parser waits for tokens, semantic waits for AST, lowerer waits for typed AST and IR contract, native lowering waits for verified IR and encoding. Parallel review/test development is encouraged. Do not put two agents onto the same files. At most three agents run at once.

## Review checklist
Specification compliance, diagnostic quality, malformed inputs, overflow, ABI alignment, register lifetime, branch fixups, integer semantics, security, tests that actually exercise behavior, backwards compatibility, unnecessary dependencies and scope. Block merge on correctness/security or failed acceptance tests. Suggestions distinguished from blockers.

## Continuous integration
Initially cargo fmt --check, cargo clippy --workspace --all-targets -- -D warnings, cargo test --workspace, native end-to-end conformance on Linux x86-64. Adapt actual commands to repo structure and document them. CI should pin supported toolchain, fail on regression, retain diagnostics and test failures, and never execute untrusted changes with privileged secrets.

## Live coordination
Use a GitHub issue per task, PR references, and handoffs. Coordinator posts a concise status at each completed assignment: completed, next ready, blocked (with owner), and approval request. Do not merge outside the merge gate. Background agents are bounded: each has one task, runs built code only through orchestration/capped, and reports to the coordinator. No external messages or service provisioning without owner authorization.
