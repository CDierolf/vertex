//! The Vertex bootstrap compiler.
//!
//! This library turns the text of one Vertex source file into the bytes of a
//! Linux x86-64 executable. It reads and writes no file, prints nothing and
//! never ends the process; the `vertex` command in `tools/cli` does those.
//!
//! The language is defined by `docs/specification/language-v0.1.md` and
//! `docs/specification/grammar.ebnf`. The back end follows
//! `docs/architecture/compiler.md`.
//!
//! # Pipeline
//!
//! | Stage | Module | Consumes | Produces | Task |
//! | --- | --- | --- | --- | --- |
//! | Decoding and lexing | [`lexer`] | source bytes | tokens | VTX-004 |
//! | Parsing | [`parser`] | tokens | a syntax tree ([`ast`]) | VTX-006 |
//! | Checking | [`semantic`], [`types`] | a syntax tree | a checked program | VTX-007 |
//! | Lowering and verification | [`ir`] | a checked program | verified IR | VTX-008, VTX-018 |
//! | Code generation | [`codegen::x86_64`] | verified IR | machine code | VTX-005, VTX-009 |
//! | Executable writing | [`codegen::elf`] | machine code | the bytes of an ELF64 file | VTX-005, VTX-009 |
//!
//! A stage that rejects a program reports through [`diagnostics`].
//!
//! # Layout
//!
//! - Each module is a directory beside this file. The directories are the
//!   `allowed_paths` of the tasks in `orchestration/tasks/board.json`, so a
//!   task adds its files, unit tests included, inside its own directories and
//!   nowhere else.
//! - This file and `codegen/mod.rs` already declare every module. A task that
//!   needs another top-level module raises it with the coordinator instead of
//!   editing either file.
//! - A module may use [`diagnostics`] and the modules of earlier stages. It
//!   does not use a later stage.
//! - The workspace has no external dependency. Adding one is a reviewed change
//!   to the root `Cargo.toml`, which belongs to no module task.
//!
//! # Checks
//!
//! Continuous integration runs these, and a contributor can run the same:
//!
//! ```text
//! cargo fmt --all --check
//! cargo clippy --workspace --all-targets --locked -- -D warnings
//! cargo test --workspace --locked
//! RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps --locked
//! ```

pub mod ast;
pub mod codegen;
pub mod diagnostics;
pub mod ir;
pub mod lexer;
pub mod parser;
pub mod semantic;
pub mod types;
