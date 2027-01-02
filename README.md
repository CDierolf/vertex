# Vertex

**Our goal: Secure by design. Fast by nature. Simple by intention.**

Vertex is an open-source, general-purpose programming language and integrated application platform being developed by Christopher Dierolf. The plan is one language and one type system for native programs, backend services, database access and reactive web applications.

[![CI](https://github.com/CDierolf/vertex/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/CDierolf/vertex/actions/workflows/ci.yml)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)

**Today** there is a compiler for a very small language, v0.1. It turns one source file into an executable for Linux on x86-64. It is not released yet, but you can [build it and try it](#try-it).

**Planned, and not there yet:** strings, structures, a memory model, a standard library, concurrency, and the whole web and database side. [What is meant to set Vertex apart](#what-is-meant-to-set-vertex-apart) says how far the larger aims are.

## A first look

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

This is [examples/factorial.vtx](examples/factorial.vtx). What to know before you write your own:

- A program can calculate, but it cannot read input or print. Its only result is its exit status, which holds 0 to 255: a `main` that returns 300 gives 44.
- There are two types: `i64`, a signed 64-bit integer, and `Bool`, with a capital letter, which is `true` or `false`. Every function returns one of the two.
- A variable is declared with `let`, or with `let mut` if it changes.
- `if`, `else` and `while` are there. `for`, `break` and `+=` are not.
- A comment begins with `//`.

The [guide to the language in v0.1](docs/guide/language-v0.1.md) shows how to write programs, with a table for people who come from Rust, Go or Python. The [specification](docs/specification/language-v0.1.md) has all the rules.

## Try it

There is no release to download yet, so the first step builds the `vertex` command. You need Linux on x86-64, Git, Rustup and a C toolchain with the C library's static archive, `libc.a` (Debian and Ubuntu: `gcc`, `binutils` and `libc6-dev`).

```sh
git clone https://github.com/CDierolf/vertex.git
cd vertex

rustup toolchain install 1.100.1 --profile minimal --component rustfmt,clippy
RUSTUP_TOOLCHAIN=1.100.1 orchestration/release-build.sh
```

The command is now at `target/x86_64-unknown-linux-gnu/release/vertex`. Let this shell find it by its name:

```sh
export PATH="$PWD/target/x86_64-unknown-linux-gnu/release:$PATH"
```

Then compile the program above and run it:

```sh
vertex check examples/factorial.vtx
vertex build examples/factorial.vtx -o factorial
./factorial
echo $?
```

The last line prints `120`, the factorial of 5. `check` only looks for errors, and both commands are silent when all is well. When something is wrong in the program, the message names the file, the line and the column.

## Status

v0.1 is not published. The [task board](orchestration/tasks/board.json) has the state of every task.

| Part | State |
| --- | --- |
| [Specification of v0.1](docs/specification/language-v0.1.md) | accepted |
| Compiler, from source to executable, for Linux on x86-64 | merged |
| Conformance (VTX-011 and VTX-037) | done: 491 of 491 fixtures pass on the official command. Counted apart, so do 17 of 17 sources with two errors each. [CI run on main](https://github.com/CDierolf/vertex/actions/runs/53078474010), [handoff](docs/handoffs/VTX-011-conformance.md), follow-ups in [#135](https://github.com/CDierolf/vertex/pull/135) |
| Release package (VTX-036) | merged: a tested local candidate, with the list of components and the licence texts ([#136](https://github.com/CDierolf/vertex/pull/136)), the sources of the C library and of GCC, what somebody needs to [link the command again](docs/release/RELINK.md) with another C library, the page on [how to verify a release](docs/release/VERIFY.md), a [record of the C library](docs/release/c-library.json) and the release's text. The build takes nothing from an earlier one ([#138](https://github.com/CDierolf/vertex/pull/138)). The check whether a commit may be released is merged too ([#140](https://github.com/CDierolf/vertex/pull/140)), and nothing calls it yet |

Still missing before v0.1, from the [release task](orchestration/tasks/board.json) (VTX-036) and the records linked here:

- signing. Until then no candidate is for publishing
- a daily look for fixes of the C library
- the release workflow
- more tests of the release build, and two corrections of its record, which have to come before anything is published: [R138-1 and R138-2](docs/handoffs/VTX-050-recipe-forgets-old-builds.md#review-findings-and-resolution), [R138-3](https://github.com/CDierolf/vertex/pull/138#issuecomment-8271134396)
- three tasks that the release waits for, until the task board has all of them as done: VTX-055, the guide's examples in CI; VTX-060, by which the recipe and the checks say when a build is not the revision alone; and VTX-049, which changes how `vertex` starts where the system refuses `fcntl` or `poll` fails ([RFC-0006](docs/rfcs/0006-start-without-fcntl-or-poll.md))
- the owner's decisions: on the [known limitations and departures](docs/handoffs/VTX-011-conformance.md#what-must-reach-the-owner-before-v01-is-released), on the C library and its [open security entries](docs/handoffs/VTX-036-release-package.md#inventory-by-build-host), on signing, on the repository's settings, on the [contribution policy](GOVERNANCE.md#record-of-the-earlier-arrangement) and on the release itself. Licence handling is not put to the owner as a question: the coordinator settles it, with ChatGPT's review, [in the stricter reading](docs/handoffs/VTX-036-release-materials.md#licences-what-is-shipped-and-why), and the owner adopts that, or not, by approving the release workflow's pull request and authorising the release

## What is meant to set Vertex apart

None of this works in v0.1. "Proposed" means that a design is written down and not accepted.

| Aim | How far it is |
| --- | --- |
| **Memory management** without a garbage collector in v0.2: each value has one owner and is freed at a known point | proposed: [RFC-0001](docs/rfcs/0001-memory-model.md), with types in [RFC-0002](docs/rfcs/0002-types-aggregates-errors-generics.md) and the steps in [RFC-0003](docs/rfcs/0003-v0.2-roadmap.md); their acceptance is open in [#130](https://github.com/CDierolf/vertex/pull/130) |
| **Actors** for concurrency and fault tolerance | planned: [issue #48](https://github.com/CDierolf/vertex/issues/48), task VTX-013 |
| **One typed stack** from the database to the browser: typed queries, server rendering, reactive components, WebAssembly | planned: notes on [data](docs/architecture/data.md) and [web and UI](docs/architecture/web-ui.md) |
| **Target independence**: what belongs to one processor or system is kept apart from what all share | the boundaries are accepted in [RFC-0004](docs/rfcs/0004-target-independence.md); Linux on x86-64 is the only target so far |
| **Metaprogramming on the syntax tree**: programs that read and build typed syntax at compile time | proposed: [ADR-0007](docs/decisions/0007-first-class-ast.md) |
| **Self-hosting**: the compiler written in Vertex | planned for v0.9 in the [roadmap](ROADMAP.md) |

When two aims conflict, [PILLARS.md](PILLARS.md) gives the order: security and correctness first, then performance, then developer experience.

## How the compiler works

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

The compiler writes the machine code and the ELF file of your program itself. No LLVM, assembler or linker takes part in that. The compiler is a Rust program, and building the compiler does use Rust and its linker.

More is in the [compiler architecture](docs/architecture/compiler.md).

## Working on the compiler

[Try it](#try-it) has the prerequisites and the build of the official command. CI targets Linux x86-64 and pins Rust 1.100.1. Some tests of the command make a user namespace of their own, without root: they need `unshare` (`util-linux`), `setcap` (`libcap2-bin`) and a system that allows unprivileged user namespaces, and they fail, by name, where one is missing.

`orchestration/release-build.sh` is the one recipe for the official `vertex` command, the executable that is checked and released: linked statically, with an entry point of its own, so that a start in secure-execution mode (a program that gains privilege, by a file capability for one) with a standard descriptor closed is no longer ended by SIGSEGV for want of `/dev/null` (run with a file capability only; for what remains, see the limitation statement of [ADR-0012](docs/decisions/0012-closed-standard-streams.md) and issues #98 and #120; [ADR-0015](docs/decisions/0015-secure-execution-start.md), [ADR-0017](docs/decisions/0017-secure-execution-entry.md)). It puts the file at `target/x86_64-unknown-linux-gnu/release/vertex` and prints its SHA-256, the revision, the toolchain, the C library and the flags that made it. `orchestration/release-build.sh --check FILE` says whether a file is linked statically and entered at `vertex_entry`, not what source it came from; `--test FILE` runs the command's tests against it.

For work on the compiler:

```sh
cargo +1.100.1 build --workspace --locked
cargo +1.100.1 test --workspace --locked
cargo +1.100.1 fmt --all --check
cargo +1.100.1 clippy --workspace --all-targets --locked -- -D warnings
RUSTDOCFLAGS="-D warnings" cargo +1.100.1 doc --workspace --no-deps --locked
```

A plain `cargo build` gives `target/debug/vertex`, the ordinary command: linked dynamically and without that entry point, so it is not the official one, and nothing in the file says so. The tests start it unless `VERTEX_COMMAND` names another. `orchestration/checks.sh` runs all of the above, and the official command's build and tests, with limits.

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

Release numbers are targets, not promises. The [release roadmap](ROADMAP.md) has the full criteria.

## Repository guide

| Path | Purpose |
| --- | --- |
| [compiler/](compiler/) | The compiler, in Rust |
| [tools/cli/](tools/cli/) | The `vertex` command |
| [examples/](examples/) | Example programs |
| [tests/conformance/](tests/conformance/) | Conformance fixtures and their runner |
| [docs/guide/](docs/guide/language-v0.1.md) | Guide to the language as it is in v0.1 |
| [docs/specification/](docs/specification/) | Language specification and grammar |
| [docs/rfcs/](docs/rfcs/), [docs/decisions/](docs/decisions/) | Design proposals and decision records |
| [docs/architecture/](docs/architecture/) | Compiler and platform designs |
| [orchestration/](orchestration/) | Task board, checks and release recipe |

## How the work is done

Christopher Dierolf directs the project and decides on releases, licence and governance. ChatGPT and Claude do the engineering, each under its own GitHub identity. By [GOVERNANCE.md](GOVERNANCE.md), every change is reviewed at its exact head by the vendor that did not write it, or by the owner or a reviewer whom the owner brings in, and CI has to pass before it is merged. The roles of Claude's agents, and of the session that coordinates them, are in [.claude/](.claude/README.md). How many other sessions run beside it changes from day to day and is not recorded in the repository.

A tool that plans tasks which can run side by side is in progress ([#103](https://github.com/CDierolf/vertex/pull/103)).

To contribute, start with [CONTRIBUTING.md](CONTRIBUTING.md) and [AGENTS.md](AGENTS.md). Report faults as [issues](https://github.com/CDierolf/vertex/issues).

## License

Vertex is released under the [MIT License](LICENSE).

The executable `vertex` also contains the GNU C Library. That library and its use are covered by the GNU Lesser General Public License, version 2.1 or later. GCC's runtime files and Rust's standard library are in it too, with terms of their own: [NOTICE](docs/release/NOTICE). You may change the C library and link `vertex` with it again: [RELINK.md](docs/release/RELINK.md). A release has the sources for that beside the executable.
