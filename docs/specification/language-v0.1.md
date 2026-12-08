# Vertex language v0.1 — proposed narrow bootstrap specification

Status: Proposed; owner review required. This document deliberately excludes future web syntax.

## Syntax and semantics
UTF-8 source, ASCII identifiers in v0.1, whitespace and // line comments. Reserved words: fn, let, mut, if, else, while, return, true, false, i64, Bool. Functions have explicit parameter and return types. Entry point exactly fn main() -> i64, with no arguments. Declared functions may be called before their definitions and recursively. No overloads. Block lexical scope, no duplicate declarations within one scope; shadowing in nested scopes permitted. Variables must be initialized; only let mut locals can be reassigned. Parameters immutable. No globals, closures, heap, strings, arrays, external calls or implicit conversions in v0.1.

Types: signed 64-bit integers and Bool. Boolean conditions required. Arithmetic on i64; comparisons on i64; == and != on matching scalar types. Logical operators on Bool, short-circuit left to right. Arguments and binary operands evaluated left to right. Integer +, -, * and unary negation wrap modulo 2^64 (two's complement). Signed division truncates toward zero; remainder has dividend sign. Division by zero and i64 minimum divided by -1 trap with a documented nonzero process status. Integer literals range 0 through i64 max; special-case minimum negative literal or reject it explicitly pending ADR. No floating point. No implicit truthiness.

Every reachable function path must return a value of its declared type. While may execute zero times; conservative control-flow check acceptable. Reject unresolved identifiers, type mismatches, invalid assignment targets and wrong arity with spans. No artifact on failed compile; do not destroy previously existing output unless explicit overwrite is allowed.

Newlines separate statements (semicolon also permitted); grammar and lexer policies must agree. Expressions may span lines inside parentheses, and before a required continuation operand. Blocks use braces; return expression required. Resolve newline/semicolon corner cases in VTX-001 before implementation.

Main return maps to Linux exit status low 8 bits. Runtime traps are distinguishable through a documented diagnostic/status where feasible. Native entry stub is not main itself.

## Future features (non-normative)
Ownership/borrowing or alternative memory management; structured async concurrency; Result and Option; aggregates and generics; entity, component, state, render, server/client action, reactive and sql blocks. Memory model and concurrency remain open decisions.
