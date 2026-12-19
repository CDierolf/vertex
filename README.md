# Vertex

**Our goal: Secure by design. Fast by nature. Simple by intention.**

Vertex is an open-source, general-purpose programming language and integrated application platform being developed by Christopher Dierolf.

Vertex is being built as a complete, production-capable language and application ecosystem — not a demonstration, transpiler experiment or framework wrapper. One language and type system will span native executables, backend services, database access and reactive web applications, from source code to machine code.

[![CI](https://github.com/CDierolf/vertex/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/CDierolf/vertex/actions/workflows/ci.yml)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)

**Development status:** Active development · v0.1 native compiler bootstrap

## Design goals

- **Security and correctness first.** Explicit semantics, typed interfaces, verified compiler stages, secure defaults and review of every change by someone who did not write it.
- **Native performance.** A direct x86-64 machine-code backend and ELF writer, targeting Linux initially. No mandatory LLVM, external assembler or linker in the bootstrap executable-generation path.
- **Developer experience.** Expressive syntax, useful diagnostics, integrated tooling and less boilerplate without hiding important behavior.
- **One full-stack language.** The long-term platform includes typed database queries and migrations, server-side rendering, reactive components, browser WebAssembly and typed client/server communication.
- **Accessible metaprogramming.** A proposed first-class compile-time syntax model with typed AST access, hygienic macros, structural matching and controlled compile-time execution.
- **Independence.** A Rust bootstrap compiler today, with eventual self-hosting in Vertex.

Every milestone is an implementation milestone. Features become part of Vertex through specified semantics, actual code, conformance tests and review under [GOVERNANCE.md](GOVERNANCE.md). Security, production readiness and performance will be established by evidence as the platform matures.

## What works today?

| Component | Status |
| --- | --- |
| v0.1 language specification and compiler architecture | Accepted |
| Rust workspace and continuous integration | Merged |
| Lexer, token spans and source diagnostics | Merged |
| Initial native instruction encoder and ELF64 writer | [Merged](https://github.com/CDierolf/vertex/pull/16) |
| Abstract syntax tree and parser | [Merged](https://github.com/CDierolf/vertex/pull/19) |
| Name resolution, type checking, the typed IR and its verifier | Merged |
| Source-to-native compilation through the `vertex` command (Linux x86-64) | Merged; the end-to-end conformance review is still to come |
| Web runtime, typed ORM, reactive UI and WebAssembly | Future milestones |
| Public compile-time AST and macro APIs | [Proposed design](docs/decisions/0007-first-class-ast.md) |

The independently reviewed and merged native emitter demonstrated generation and execution of a Linux x86-64 ELF executable returning 120, without an external assembler or linker. Its [CI evidence](https://github.com/CDierolf/vertex/actions/runs/48208669191) covers formatting, lint, tests, documentation and the task board. That was an emitter smoke test; compilation of Vertex source was merged afterwards.

For the live status of individual tasks, see the [task board](orchestration/tasks/board.json).

## A first look at the language

The accepted v0.1 grammar supports functions, signed 64-bit integers, booleans, local bindings, control flow and recursion. The first end-to-end milestone is this program:

```text
fn factorial(n: i64) -> i64 {
    if n <= 1 {
        return 1
    }
    return n * factorial(n - 1)
}

fn main() -> i64 {
    return factorial(5)
}
```

See [examples/factorial.vtx](examples/factorial.vtx).

The command-line interface is:

```sh
vertex check examples/factorial.vtx
vertex build examples/factorial.vtx -o factorial
./factorial
echo $?
# Expected: 120
```

**This is the first v0.1 end-to-end acceptance test.** The pipeline behind it is merged, for Linux x86-64; after the build steps below the command is `target/debug/vertex`. Three tasks are open before the end-to-end conformance review (VTX-011): a standard stream closed when the compiler starts (VTX-026), a start without `/dev/null` in secure-execution mode (VTX-030), and a trapping program under a file-size limit (VTX-028). VTX-011's evidence then goes to the owner's release decision.

## Compiler architecture

```mermaid
flowchart TD
    A[Vertex source] --> B[Lexer and diagnostics]
    B --> C[Parser and AST]
    C --> D[Name resolution and type checking]
    D --> E[Typed IR and verification]
    E --> F[x86-64 encoder]
    F --> G[Linux ELF executable]
    E -. Future .-> H[WebAssembly backend]
    H --> I[Browser host bridge]
```

The bootstrap compiler writes machine-code bytes and executable headers directly. The browser target will use WebAssembly and an explicit host bridge, since browsers do not execute native x86-64 application code directly.

See the [compiler architecture](docs/architecture/compiler.md) and [v0.1 specification](docs/specification/language-v0.1.md) for the normative design.

## Building and testing the bootstrap

Prerequisites: Git and Rustup. CI targets Linux x86-64 and pins Rust 1.100.1.

```sh
git clone https://github.com/CDierolf/vertex.git
cd vertex

rustup toolchain install 1.100.1 --profile minimal --component rustfmt,clippy
cargo +1.100.1 build --workspace --locked
cargo +1.100.1 test --workspace --locked
cargo +1.100.1 fmt --all --check
cargo +1.100.1 clippy --workspace --all-targets --locked -- -D warnings
RUSTDOCFLAGS="-D warnings" cargo +1.100.1 doc --workspace --no-deps --locked
```

Python 3 is needed to validate the engineering task board:

```sh
python3 -I orchestration/check_board.py
```

## Roadmap

| Target | Planned scope |
| --- | --- |
| v0.1 | Native bootstrap compiler and executable conformance |
| v0.2–0.3 | Richer types, memory model, modules, standard library, concurrency |
| v0.4–0.5 | HTTP, server rendering, PostgreSQL-first typed ORM and migrations |
| v0.6–0.7 | Reactive UI, browser WebAssembly and typed client/server communication |
| v0.8–0.9 | Platform services, observability, package tooling, LSP and self-hosting |
| v1.0 | Stable semantics, compatibility, security review and reproducible benchmarks |

Release numbers are targets, not promises. The [release roadmap](ROADMAP.md) defines the full milestone criteria.

## Repository guide

| Path | Purpose |
| --- | --- |
| [compiler/](compiler/) | Rust bootstrap compiler |
| [tools/cli/](tools/cli/) | Vertex command-line tool |
| [examples/](examples/) | Language examples |
| [docs/specification/](docs/specification/) | Language specification and accepted grammar |
| [docs/architecture/](docs/architecture/) | Compiler and platform designs |
| [docs/decisions/](docs/decisions/) | Architecture decision records |
| [orchestration/tasks/board.json](orchestration/tasks/board.json) | Task dependencies, ownership and review status |

## Engineering and contributing

Vertex uses an evidence-driven development process. It is built by AI agents from two vendors, Claude and ChatGPT, under the owner's direction. Claude's agents are an implementer, a reviewer that did not write the change, and agents that test the tests and compute each answer a second way; they are in [.claude/](.claude/README.md). Each vendor reviews the other's changes before they merge, working through GitHub branches, pull requests and engineering handoffs, with passing CI and explicit design decisions. From 2026-12-09 to 2026-12-11 Claude agents built and reviewed the work alone; [GOVERNANCE.md](GOVERNANCE.md) keeps the record.

Start with [PROJECT.md](PROJECT.md), [PILLARS.md](PILLARS.md), [AGENTS.md](AGENTS.md), [CODE_REVIEW.md](CODE_REVIEW.md) and [GOVERNANCE.md](GOVERNANCE.md).

## License

Vertex is released under the [MIT License](LICENSE).
