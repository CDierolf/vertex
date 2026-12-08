# The Vertex Engineering Philosophy

**Our goal: Secure by design. Fast by nature. Simple by intention.**

Vertex exists to eliminate unnecessary complexity without sacrificing security, correctness or performance.

## Governing priorities, in order

1. **Security and correctness.** Pursue secure defaults, memory and type safety as established by accepted specifications and evidence, explicit trust boundaries, dependency integrity and correct compilation.
2. **Performance and efficiency.** Native execution, low latency, efficient memory use and reproducible benchmarks.
3. **Developer experience.** Expressive syntax, useful diagnostics, integrated tooling and minimal boilerplate.
4. **Reliability and maintainability.** Predictable behavior, observability, testability and documented semantics.
5. **Independence and control.** Self-hosting, open specifications and minimal unnecessary dependencies.

Security is foundational, not optional. Performance is an engineering discipline, not a marketing claim. Simplicity is the language's responsibility. Reliability requires evidence. Independence must never compromise security or correctness.

Evaluate every feature, RFC, ADR, optimization, runtime abstraction and review against these priorities. Mandatory quality gates in AGENTS.md are floors, not tradeoffs. Accepted specifications and ADRs remain authoritative until formally superseded. Higher-order pillars govern conflicts between compliant alternatives; never knowingly sacrifice security or correctness for speed or convenience. Require measured benefits for complexity introduced in the name of performance. Prefer audited dependencies over unsafe reinvention.

Vertex shall make the secure path the easiest path, and the easiest path an efficient one.
