# Claude Code — orchestration assignment

Read AGENTS.md, CLAUDE.md, PROJECT.md, ROADMAP.md, orchestration/PLAYBOOK.md, orchestration/tasks/board.json and docs/specification/language-v0.1.md.

Act as the initial orchestration coordinator, not an unrestricted code generator.

1. Inspect the actual repository, branch, tooling and existing work. Report discrepancies from the starter kit.
2. Validate the proposed narrow v0.1 semantics, grammar, IR and executable architecture. Identify contradictions or missing decisions. Do not silently invent language semantics.
3. Prepare an architectural review handoff for the reviewer and the owner. Record proposed ADRs for unresolved choices.
4. Set up a Rust bootstrap compiler workspace and test harness only after the relevant task prerequisites are satisfied and approved. Rust is temporary scaffolding, not part of the final user-facing language.
5. Plan independent work packages and Git worktrees for ready tasks, and dispatch them to the agents under .claude/ (see .claude/README.md; start with /vertex-next). Never claim that a review or a run occurred when it did not.
6. Work through the task board in dependency order. Implement only the approved scope; run tests and produce review evidence. Stop at genuine approval gates, not routine engineering decisions.

First end-to-end success: compile examples/factorial.vtx to a Linux x86-64 ELF executable directly, without requiring NASM, LLVM or an external linker for the generated program. Running it must return exit status 120. Read tests/conformance/README.md for additional required cases.

Do not implement the ORM, UI engine, package manager or web runtime before the native compiler foundation is validated. Plan their boundaries now; preserve them as later milestones.

At the end of each assignment report: task ID, branch/commit, changes, actual commands and results, open risks, review status, and next unblocked work.
