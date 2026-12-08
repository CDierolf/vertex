# ADR-0004 — Static semantics: names, scopes, types and return checking
Status: Accepted
Date: 2026-12-07 (proposed), 2026-12-08 (accepted)
Authors: Claude (Claude Code; coordinator, VTX-001 primary)
Reviewers: ChatGPT (scoped static review of pull request #3; final disposition at `c4dc513`, no remaining blocking finding)
Decision authority (owner or delegated agents): delegated agents, Claude and ChatGPT (GOVERNANCE.md, "Delegated engineering authority")
Decision evidence (PR and reviewed SHA): proposed in pull request #3, reviewed at `c4dc513`; acceptance is the independent review and merge of pull request #8, at the SHA recorded in that review
Supersedes: none

## Context
`docs/specification/language-v0.1.md` states the static rules in a few sentences:

- "Declared functions may be called before their definitions and recursively. No overloads. Block lexical scope, no duplicate declarations within one scope; shadowing in nested scopes permitted. Variables must be initialized; only let mut locals can be reassigned. Parameters immutable."
- "Arithmetic on i64; comparisons on i64; == and != on matching scalar types. Logical operators on Bool…"
- "Every reachable function path must return a value of its declared type. While may execute zero times; conservative control-flow check acceptable."
- "Entry point exactly fn main() -> i64, with no arguments."

These leave the following programs undecided. Each is small, and each would be accepted by one reasonable type checker and rejected by another.

| # | Program fragment | Question |
| --- | --- | --- |
| 1 | `fn f(n: i64) -> i64 { let n = 1` ⏎ `return n }` | Is a parameter in the same scope as the body's top-level `let`s (duplicate) or an outer one (shadowing)? |
| 2 | `fn f() -> i64 { let f = 1` ⏎ `return f }` | Do functions and variables share one namespace? May a local shadow a function? |
| 3 | `let x = 1` ⏎ `if c { let x = x + 1 … }` | Does the inner initialiser see the outer `x` or the `x` being declared? |
| 4 | `fn f() -> i64 { while true { return 1 } }` | "Conservative check acceptable" lets one compiler accept this and another reject it. |
| 5 | `if true { return 1 }` with no `else`, then end of function | Same question; does the checker evaluate constant conditions? |
| 6 | `let mut x = 0` ⏎ `return 1` ⏎ `x = 2` | Is code after a `return` an error, a warning, or accepted? Is it type-checked? |
| 7 | `fn g() -> i64 { return main() }` | May `main` be called? |
| 8 | `fn f(a: i64, a: i64) -> i64`, or two functions named `f` | Duplicate parameters and duplicate functions are not mentioned. |
| 9 | `let b: Bool = 1 < 2 < 3` | Parses under the grammar; the specification does not say it is a type error. |

"Conservative control-flow check acceptable" is the most serious: it makes the set of valid programs implementation-defined.

## Requirements
- The set of accepted programs is defined by this document, not by how clever an implementation is.
- Rules are checkable in one pass over the syntax tree, without constant evaluation or data-flow analysis.

## Alternatives
- **Parameters:** same scope as the body (C) or an enclosing scope that the body may shadow (Rust).
- **Namespaces:** one shared namespace, or separate namespaces for functions and variables.
- **Return checking:** a structural rule over the syntax tree, or control-flow analysis with constant conditions.
- **Unreachable statements:** accept and check, reject, or warn.

## Decision
- **S1 — One namespace.** Functions and variables share a single namespace. Every function is declared in the file scope and is visible in the whole file regardless of order. Two functions with the same name are an error. A function name may appear only as the callee of a call; a variable may not be called.
- **S2 — Scopes.** Each block opens a scope nested in the enclosing one. The grammar has no bare block statement, so nested scopes arise only from `if`, `else` and `while` bodies. A function's parameters are declared in the scope of its body block, so a top-level `let` with a parameter's name is a duplicate declaration. Two parameters with the same name are an error. A name declared in a block may shadow a name from any enclosing scope, including a function name.
- **S3 — Visibility of `let`.** A `let` binding is in scope from the end of its own statement to the end of its block. Its initialiser therefore sees the enclosing binding of the same name, if one exists. A use before the declaration resolves to an enclosing binding or is an unresolved identifier.
- **S4 — Types.** An integer literal has type `i64`; `true` and `false` have type `Bool`. `let x = e` gives `x` the type of `e`; with an annotation the types must be equal. There are no conversions. Operators:

  | Operators | Operands | Result |
  | --- | --- | --- |
  | `+ - * / %` | `i64`, `i64` | `i64` |
  | unary `-` | `i64` | `i64` |
  | `< <= > >=` | `i64`, `i64` | `Bool` |
  | `== !=` | both `i64` or both `Bool` | `Bool` |
  | `&& \|\|` | `Bool`, `Bool` | `Bool` |
  | `!` | `Bool` | `Bool` |

  The conditions of `if` and `while` have type `Bool`. An assignment's target must be a `let mut` variable in scope and the value must have the variable's type. A call must supply exactly the declared number of arguments with exactly the declared types. A `return` expression must have the function's return type. `1 < 2 < 3` is a type error by these rules; the grammar is not changed.
- **S5 — Definite return.** A function body must *definitely return*, defined structurally:
  - `return e` definitely returns.
  - `if c B1 else B2` definitely returns if both `B1` and `B2` do, where `B2` may itself be an `if` statement (ADR-0002 D5).
  - A block definitely returns if any statement directly inside it does.
  - Nothing else definitely returns: not an `if` without `else`, not a `while`, whatever their conditions.

  A body that does not definitely return is an error reported at the function's closing brace. Conditions are never evaluated at compile time.
- **S6 — Statements after a return.** Statements that follow a definitely-returning statement in the same block are accepted, are fully name- and type-checked, and generate no code. A dead statement that fails those checks is still an error: `return 1` followed by `x = 2` with no `x` in scope reports an unknown name, and with an immutable `x` reports an assignment to an immutable name. v0.1 has no warnings.
- **S7 — Entry point.** The file must contain a function `main` with no parameters and return type `i64`. Its absence, or a `main` with any other signature, is an error. `main` is otherwise an ordinary function and may be called.
- **S8 — No other diagnostics.** Unused functions, parameters and variables are not reported.

Under these rules the table above resolves as: 1 duplicate declaration; 2 valid, returns 1; 3 the outer `x`; 4 rejected; 5 rejected; 6 accepted, `x = 2` checked and dropped (and rejected as an unknown name if the `let mut x` line is removed); 7 valid; 8 both errors; 9 type error.

## Rationale
- A structural return rule is a dozen lines, needs no IR, and gives every implementation the same answer. Rejecting `while true { return 1 }` is the price; such a function gains a trailing `return`.
- Putting parameters in the body scope prevents a `let` from silently discarding an argument. Rust permits the shadowing; either choice is defensible.
- One namespace keeps name resolution to a single lookup and leaves room for first-class functions later without a migration.
- Accepting statements after a return avoids inventing a warning channel and keeps negative fixtures to one error each (ADR-0006 O5).

## Consequences and risks
- Some programs that always return are rejected (rows 4 and 5). This is deliberate and documented.
- Shadowing a function with a local makes the function uncallable in that scope; the resulting "not a function" error must name the shadowing declaration.
- Dead statements are compiled out silently. A later lint can report them.

## Validation
One positive or negative fixture per row of the Context table, plus the conformance README's existing cases: unknown name, duplicate declaration, immutable assignment, mismatched types, wrong arity, absent `main`, wrong `main` signature, missing reachable return, local shadowing.
