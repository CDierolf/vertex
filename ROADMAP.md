# Release roadmap

| Milestone | Scope | Exit evidence |
| --- | --- | --- |
| 0 | Charter/spec, grammar, ABI and emitter decisions | Owner acceptance; task dependencies reviewed |
| 0.1 | Rust bootstrap, lexer/parser, semantic/IR, direct x86-64 and ELF output | Native factorial + conformance and negative suite |
| 0.2 | Strings, aggregates, modules, generics, memory/error model | Documented semantics, resource cleanup and ownership tests |
| 0.3 | Standard library, concurrency, filesystem and async I/O | Runtime stress, cancellation and resource safety tests |
| 0.4 | HTTP routing, SSR, streaming, deployment | Sample server behind mature TLS termination, integration tests |
| 0.5 | Vertex Data, PostgreSQL, typed queries, migrations | Query validation, transaction and migration integration tests |
| 0.6 | Reactive UI, scoped state, event protocol, DB subscriptions | Multi-client reactive demo and reconnect/isolation tests |
| 0.7 | Wasm backend, browser host bridge, client actions | Browser end-to-end typed client/server app |
| 0.8 | Auth, jobs, cache, cluster and observability | Reliable integration, security and resilience tests |
| 0.9 | Self-hosted compiler, package tools, LSP | Bootstrap and self-rebuild conformance |
| 1.0 | Language/runtime stability | Compatibility policy, security review, reproducible benchmarks |

v0.2 is built in steps, each a board task whose specification text is accepted before its code: (1) plain structs; (2) enums, `Option`, `Result` and `?`; (3) stack probes; (4) heap and ownership inside the compiler; (5) `Array[T]`; then user generics and strings, each after its own RFC, strings building on step 5's arrays. The modules RFC may come at any time, since it needs nothing from the memory model. v0.2's resource-cleanup evidence is the debug allocator's record of frees; I/O and user resources come in v0.3.

**Proposed, not accepted:** pattern matching on struct fields, values, function clauses and actor messages ([issue #156](https://github.com/CDierolf/vertex/issues/156)). (a) In v0.2, beside the flat `match` on enums that [RFC-0002](docs/rfcs/0002-types-aggregates-errors-generics.md) has accepted: named struct fields, integer and Boolean literals, a wildcard, and restricted guards, which may read stored fields, nested ones too; comparing strings there waits for the strings RFC. (b) After v0.2, in a release not yet numbered: several clauses of one function with one signature, guards on them, guard functions that the compiler checks with everything they call, nested patterns, ranges and arrays. (c) In v0.3: typed actor messages, under VTX-013 and [issue #48](https://github.com/CDierolf/vertex/issues/48). None of the three comes without an RFC, and each extension in (b) is decided by itself. Such an RFC would have to amend accepted rules by name, among them what an arm may name, flat patterns (RFC-0002, A2 and A9), when an arm takes its payload ([RFC-0001](docs/rfcs/0001-memory-model.md), M5), that no two functions share a name ([ADR-0004](docs/decisions/0004-static-semantics.md), S1), and the reserved words ([ADR-0003](docs/decisions/0003-lexical-grammar-and-literals.md), L5) if `when` or `guard` becomes one. Until one is accepted, none of this is part of v0.2. The steps above keep [RFC-0003](docs/rfcs/0003-v0.2-roadmap.md)'s order, and nothing in v0.1 waits for it.

Release numbers are targets, not guarantees. Cross-milestone design work is allowed, but don't implement dependent systems prematurely. Versioning and compatibility guarantees require their own accepted ADR.

## Initial sprint
Work in task-board dependency order. First build a small executable correctly, then expand supported language features. Establish CI and negative tests before adding significant complexity.
