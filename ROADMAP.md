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

Release numbers are targets, not guarantees. Cross-milestone design work is allowed, but don't implement dependent systems prematurely. Versioning and compatibility guarantees require their own accepted ADR.

## Initial sprint
Work in task-board dependency order. First build a small executable correctly, then expand supported language features. Establish CI and negative tests before adding significant complexity.
