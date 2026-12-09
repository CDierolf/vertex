# ADR-0007 — First-class compile-time syntax

Status: Proposed; owner explicitly requested feature, independent design review pending.
Authors: ChatGPT

## Decision
Vertex will expose a public, strongly typed syntax model as a core language capability. Quoting, splicing, structural matching, traversal, construction and source rendering are intended language features. Illustrative syntax (not yet normative): `quote { x + 10 }`, `$expr` splicing, `match tree { quote { $x + 0 } => x, _ => tree }`, `macro`, `comptime`, and `reflect`.

Separate untyped syntax from checked semantic reflection. Syntax nodes carry source spans and expansion provenance; checked reflection exposes types and resolved symbol identities. Typed AST wrappers are validated by the compiler, not unchecked assertions. Public syntax APIs must not freeze the internal Rust representation. Preserve source trivia through a separate lossless syntax layer where needed; distinguish canonical rendering from exact source reproduction.

Macros are hygienic by default, with explicit capture mechanisms subject to later design. Generated code undergoes normal name resolution and type checking. Compile-time execution is deterministic by default, capability-restricted, resource-bounded, and has no ambient filesystem, network, process or secret access. Runtime AST retention is explicit opt-in; compile-time-only syntax incurs no required runtime representation.

## Bootstrap impact
Do not expand v0.1 grammar or delay native factorial. VTX-006 should preserve spans on every syntax node, use explicit structured variants, distinguish identifiers from resolved symbols, and avoid coupling parser nodes to backend IR. Keep traversal and construction feasible without exposing internal Rust types as a stable public API. No macro evaluator or lossless parser is required in v0.1. VTX-007 should retain source provenance through semantic checking. Existing task boundaries remain unchanged.

## Later milestone
After bootstrap, specify public syntax categories, quotation/splice typing, expansion order, hygiene, diagnostics, resource limits, reflection phase boundaries and API compatibility. Add conformance tests for capture avoidance, malformed generated code, deterministic expansion, resource exhaustion and zero required runtime AST retention. Use these facilities for typed RPC, ORM, serialization and reactive components where appropriate.
