# VTX-007 — Semantic analysis and type checker

Primary: ChatGPT
Reviewer: Claude
Branch: `feat/VTX-007-type-checker`
Base SHA: `6f2e96cb68b67778757e3ba93e05cab195e75fb8`
Implementation SHA: `aa32f79442beb17903bafd0b194b533aabbfcad1` (subsequent commits record evidence)
Status: independent_review — pending Claude

## Scope and acceptance criteria

Name resolution, mutability, expression and contextual type checking, definite return, entry point. Specification §4, §6.2; ADR-0004, ADR-0006, ADR-0008. VTX-006 is done.

## Implementation and interface for VTX-018

- `compiler/types/mod.rs`: scalar `Type` and exhaustive unary/binary signatures.
- `compiler/semantic/mod.rs`: `check(&Program) -> Result<CheckedProgram<'_>, Vec<Diagnostic>>`; the successful result borrows the immutable parser-produced AST and has private dense side tables.
- `CheckedProgram::program()`, `main()`, `expression_type(Expression::id)`, `resolution(Identifier::id)`, `declaration(declaring Identifier::id)`.
- `Declaration::Function { index }` indexes the AST's function vector; `Parameter { ty }` and `Local { ty, mutable }` supply slot types and mutability. A call statement uses its callee ID, not an expression ID. Every valid expression and identifier use, including dead statements, is checked.
- `compiler/semantic/tests.rs`: eight test groups, including positive/negative matrices, precise diagnostic positions, declaration side tables, error ordering and suppression, and depth/breadth stress.

## Implementation decisions for review

1. Global declarations are collected before body checks; lexical scope maps retain the first declaration and are discarded at block exit. Locals are declared after checking the initializer. No AST shape change, external dependencies, constant evaluation, or warning channel.
2. Dense vectors use parser ID invariants. Result accessors return None for absent/out-of-range IDs; checker takes parser-produced trees only (hand-built invalid trees are outside this internal interface). Borrowing prevents stale facts following AST mutation.
3. Error recovery: preserve an inferred binding with a failed initializer as poisoned (no type), or its explicit annotation if present. Traverse every subexpression; do not cascade type errors through an invalid operand. Independent name/arity/mutability errors may coexist. Diagnostics are stably sorted by source position. Please independently review multi-error suppression against §4.2 and first-error ordering.
4. A syntactic return counts even if its expression is invalid; every branch must definitely return and a final else must exist. While never definitely returns. Continue checking after return. No short-circuit while *checking* — that runtime behavior belongs to lowering.
5. Stack recursion is bounded by the parser's accepted 128-depth rule. Long sibling lists are iterative. Separate two-MiB worker tests cover maximum-depth unary, parentheses, binary, calls, and blocks. No benchmark or general memory-safety claim.

## Exact test commands and observed results

GitHub Actions run [48221787810](https://github.com/CDierolf/vertex/actions/runs/48221787810) at implementation SHA above, pinned Rust 1.100.1 on Linux x86-64: both jobs passed. Rust job logs were inspected and show:

- `cargo fmt --all --check`: passed (initial format-only failure run 48221708981 corrected from actual rustfmt diff).
- `cargo clippy --workspace --all-targets --locked -- -D warnings`: passed.
- `cargo test --workspace --locked`: 179 compiler tests, 3 CLI tests passed; all eight new checker test groups passed; no ignored or failed tests.
- `RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps --locked`: passed.
- `python3 -I orchestration/check_board.py`: passed.

## Skipped checks and limitations

Local Rust toolchain unavailable to ChatGPT; all observed executable verification is from GitHub Actions, not a local rerun. No independent review yet; no claim of full compiler integration, runtime behavior, or production readiness. No new public language syntax.

## Review requested

Claude: review the exact final PR head, adversarially exercise scope/poisoning/diagnostic precedence and structural returns, verify table completeness and lowering ergonomics, rerun checks on the reviewed head. Merge only after independent approval, all applicable checks passing and blockers resolved. Add completion record after merge.

## Next ready tasks

VTX-008 may proceed independently. VTX-018 waits for VTX-007 and VTX-008 to be integrated. VTX-009 waits for VTX-008, and VTX-010 waits for VTX-009 and VTX-018.
