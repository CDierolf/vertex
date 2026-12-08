# Vertex engineering manifesto

## Product vision
One language and type system spanning native applications, database schemas, business logic and reactive UI. Build the application rather than glueing together disparate languages and frameworks.

- General-purpose native programs, CLIs, services, jobs, data pipelines and full-stack web applications.
- Static typing and inference, explicit errors, defined memory and concurrency models, modules, generics, pattern matching and async operations (features introduced incrementally).
- Linux x86-64 native compilation; own machine-code emitter and ELF writer. Bootstrap compiler in Rust, eventually self-host in Vertex. No mandatory external assembler, linker or LLVM for v0.1 executable output.
- WebAssembly backend from shared typed IR; a minimal browser host bridge for DOM, browser APIs, networking and loading. Browsers do not execute native x86 directly.
- Server-first hybrid components with state, actions, templates, SSR, hydration or DOM patches, optional client actions, typed RPC and real-time synchronization.
- Compile-time aware PostgreSQL-first ORM and migration engine, explicit query loading and reactive database dependencies.
- Integrated auth, durable jobs, caching, observability, testing, package tooling and LSP over later milestones.
- Single native release executable with embedded assets where feasible; external database, operating system, browser and other explicit infrastructure remain dependencies.

## Architecture boundaries
Compiler: lexer, parser, AST, name resolution/types, typed IR, verification, x86-64 and eventually Wasm backends, executable writer.
Runtime: memory, concurrency, platform abstraction, networking.
Standard library: core types and utilities, IO, collections, serialization.
Packages: web/UI/data/migrate/auth/jobs/cache/cluster/observe.
Tools: CLI, formatter, package manager, LSP, debugger, tests.

## Explicit non-goals
No reinvention of PostgreSQL, browser, production TLS or cryptographic primitives. No requirement to make every library native from scratch immediately. No claims of superior performance before benchmarks. No big-bang implementation, frontend framework dependency, or hidden cross-boundary RPC.

All proposed syntax examples are forward-looking unless marked normative in an accepted specification.
