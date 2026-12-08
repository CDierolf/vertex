# Vertex orchestration starter kit

**Owner:** Null Vertex LLC | **Status:** Design / pre-alpha | **Version:** 0.1-draft

Vertex is a proposed general-purpose native language with a web-native application platform: direct x86-64 executable generation, browser WebAssembly, reactive components, compiler-integrated typed SQL and ORM, and eventually a self-hosted compiler.

This is a planning and coordination repository starter, not an implemented compiler. All syntax beyond the proposed v0.1 subset is illustrative. No performance, safety, or production-readiness claims are established.

## Start here

1. Put this folder at the root of a new Git repository (or carefully merge into an existing repository).
2. Read AGENTS.md, PROJECT.md, ROADMAP.md, and orchestration/PLAYBOOK.md.
3. Give Claude Code START_HERE.md as its initial assignment.
4. Use orchestration/tasks/board.json to track dependencies and roles. Import into GitHub Issues if desired; the local board is sufficient initially.
5. Resolve open design choices and record approved ADRs before implementing dependent features.

ChatGPT and Claude coordinate through the repository, issue records, branches, pull requests and handoffs. Neither is assumed to have access to the other's session. No external services, credentials, or agent APIs are required by this starter kit.

If an existing repository has work in progress, preserve it; reconcile the charter and task registry before starting. Do not overwrite existing work.

## License

MIT. See LICENSE. Provided as is, without warranty of any kind.
