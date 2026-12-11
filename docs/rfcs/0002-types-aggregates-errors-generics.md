# RFC-0002 — Types for v0.2: aggregates, errors and generics
Status: Proposed
Task: VTX-012
Author: Claude (Claude Code; implementer agent for VTX-012)
Reviewer: none yet; a Claude reviewer agent (a same-vendor agent review, not an independent one) and ChatGPT are to review it.
Acceptance: the first row of `.claude/skills/vertex-rfc/SKILL.md`; "Owner decision" is the owner's.
Number: provisional (VTX-031 drafts an RFC in parallel).
Builds on: RFC-0001, whose rules M1 to M11 hold for every type here. Companion: RFC-0003 (v0.2 roadmap). Syntax is illustrative until specification text fixes it.

## Summary

| Topic | Recommendation | Reason | Strongest argument against |
| --- | --- | --- | --- |
| Aggregates | Nominal `struct` and `enum` (variants with payloads, taken apart by a flat, exhaustive `match`), and a built-in growable `Array[T]` with `i64` lengths and indices; `String` placed among them, its text semantics left to a strings RFC. Layout is not observable; a type contains itself only through an array. Tuples and fixed-length arrays deferred. | The smallest set that expresses records, choices and sequences. As values they are safe (pillar 1), unboxed (pillar 2) and portable across targets (issue #84). | Without tuples, every multiple result needs a declared struct (pillar 3). |
| Errors | Recoverable errors are values: built-in `Option[T]` and `Result[T, E]`, a postfix `?` that returns an `Err` or `None` at once, and a compile-time error for a `Result` left unused. No exceptions, no unwinding. Traps stay what they are: programming errors that end the process. | Every way out of a call is visible (pillar 1); success costs a test of a tag and no target needs unwinding tables (pillars 2, 5); propagation is an ordinary return, so RFC-0001's destruction applies unchanged; a `Result` is a value a message can carry (issue #48). | With no conversion between error types, layered code converts by hand until interfaces exist (pillar 3). |
| Generics | Type parameters on functions and types, checked once at the definition against bounds from a closed built-in set (`Copyable`, `Equatable`), instantiated by monomorphisation under limits the specification states. User-defined interfaces wait for their own RFC, before v0.3's standard library. | Errors at the definition, not at each use (pillar 3); values stay unboxed and the IR keeps no type parameters (pillars 2, 4); the limits keep Z4 ("no limit of code generation is a limit of the language") and the compiler's memory linear. | Two bounds make generics weak until interfaces come, and a stated limit on instantiation is unusual (pillar 3). |

**What would change these.** For errors: the first real programs showing `?` without conversion unworkable; conversions would then come with interfaces, explicitly, never as implicit conversions. For generics: code size measured under RFC-0001's protocol P large enough to want shared code; dictionary passing stays possible without a change of meaning, since bodies are checked at the definition.

## Problem and motivation
v0.1 has `i64` and `Bool`, no conversions (S4), traps for division (ADR-0005) and no aggregates. ROADMAP.md puts aggregates, generics and the error model in v0.2; PROJECT.md asks for "static typing and inference, explicit errors, … generics, pattern matching". Three questions: which compound types; how a function reports a failure its caller is expected to handle; how code is written once for many types. Each answer is weighed against PILLARS.md and fitted to RFC-0001's baseline. Strings, modules and I/O are not this RFC's.

## Proposed semantics and examples

### Aggregates
- **A1 Structs.** `struct Point { x: i64, y: i64 }` declares a nominal type: two structs with the same fields are different types. A value names every field once: `Point(x: 1, y: 2)`. `p.x` reads a field. A place is assignable when its root is: `p.x = 3` needs `p` to be a `let mut` variable or an `inout` parameter.
- **A2 Enums.** `enum Shape { Circle(i64), Rect(i64, i64), Empty }`: a value is one variant with that variant's payload, built as `Shape.Circle(5)` and taken apart only by `match`. `match` is a statement, as `if` is: each arm names one variant and binds its payload to new names; patterns do not nest; every variant has an arm, or a final `else` arm covers the rest, otherwise `non-exhaustive-match`. A `match` definitely returns (S5) when every arm does. On a place, the arms borrow the payload and the place cannot change within them; on any other expression, the `match` owns the value and the arms own their payloads.
- **A3 Arrays.** `Array[T]` is a growable sequence of any `T`. `len(a)` is an `i64`. `a[i]` reads (copying a plain element, borrowing any other) and `a[i] = v` assigns; `push(inout a, v)` takes `v` owned; `pop(inout a)` gives an `Option[T]`. An index outside `0` to `len(a) - 1` traps: `vertex: trap: index out of range`. Since only a whole variable is moved from (RFC-0001, M3), an owning element or field is taken out by `copy` or by `replace(inout p, v)`, which stores `v` in the place `p` and returns what was there.
- **A4 Strings.** `String` is an owning value type. Its literals (which change L1: code points above U+007F appear only in comments today), operations and Unicode semantics belong to a strings RFC; nothing here depends on them.
- **A5 Equality.** `==` and `!=` take two values of one *equatable* type: `i64`, `Bool`, `String`; `Array`, `Option` and `Result` of equatable types; and a struct or enum that declares itself equatable and whose parts all are, which the compiler checks. Equality is structural. The orderings stay on `i64`.
- **A6 Layout is not observable.** The compiler chooses field order, tag representation, size and alignment, per target and per instantiation. No safe code can ask for a size or an address (RFC-0001, M1 and M8).
- **A7 Recursion only through arrays.** A type may contain itself only through `Array`, as in `struct Node { children: Array[Node] }`; otherwise `recursive-type`.
- **A8 Classes.** A type is *plain* if all its parts are plain (`i64`, `Bool`), a *resource* if any part is a resource, and *owning* otherwise (RFC-0001, M4). `Array` and `String` are owning.
- **A9 Deferred.** Tuples; fixed-length arrays (they need length parameters, G6); nested patterns; methods (v0.2 has free functions; methods come with interfaces and modules); a boxed single value, until a program needs one.

### Errors
- **E1 Built-in enums.** `Option[T]` is `None` or `Some(T)`; `Result[T, E]` is `Ok(T)` or `Err(E)`. The compiler provides them, so they exist before user generics.
- **E2 Propagation.** In a function returning `Result[U, E]`, `e?` with `e: Result[T, E]` is the `T` of an `Ok`, or returns the `Err` from the function at once; with `Option`, the same for `None`. The error types must be equal; there is no conversion, as there is none anywhere in v0.1 (S4). Mixing `Option` and `Result` is a type error.
- **E3 No silent discard.** A call statement whose result is a `Result` is an error, `unused-result`; an explicit form discards one, spelled in the specification text. This narrows "the result of a call statement is discarded" (section 5.1) for the new type only, so no v0.1 program changes.
- **E4 No exceptions, no unwinding.** Propagation is a `return`: RFC-0001 M5 destroys what it says, and M10 holds.
- **E5 Traps are not errors.** The division traps of v0.1, an index out of range (A3) and running out of memory (RFC-0001, M9) trap by ADR-0005 T1, status 70, each with its message. A v0.2 program cannot catch a trap; whether an actor survives one under supervision is VTX-013's question.
- **E6 Unchanged.** Arithmetic still wraps (section 5.1); `main` keeps S7's signature.

### Generics
- **G1 Parameters.** Functions, structs and enums take type parameters in square brackets: `fn first[T: Copyable](a: Array[T]) -> Option[T]`, `struct Pair[A, B] { left: A, right: B }`.
- **G2 Checked at the definition.** A generic body is checked once, against its bounds, not at each instantiation. On a value of type `T` it may move, borrow (shared or `inout`) and destroy; `copy` needs `T: Copyable` and `==` needs `T: Equatable`. An unbounded `T` is owning in the body even where it is later `i64`: `let b = a` moves `a` (RFC-0001, M3).
- **G3 Bounds.** `Copyable` (every type that is not a resource) and `Equatable` (A5) are the only bounds in v0.2. `copy` is then an ordinary predeclared function, `copy[T: Copyable](x: T) -> T`. User-defined interfaces come with their own RFC.
- **G4 Inference.** Type arguments come from the arguments' types and from the expected type (an annotation, a parameter's type, a return type), never from later uses. Where neither decides, `cannot-infer`, at the expression. Explicit type arguments are written in types, including a type used as a constructor (`Array[i64]()`); on calls of generic functions they are deferred.
- **G5 Limits.** An instantiation that needs, directly or through other generic code, an instantiation of itself at a larger type is an error (polymorphic recursion). A type nests at most 128 deep, ADR-0008's number, counting type arguments, wherever the type arises. And all instantiations together, counted in syntax nodes, are at most a fixed multiple of the source's syntax nodes. Without that, a chain of generic functions each calling the next at two types gives exponentially many instantiations from a short source, which ADR-0009's per-byte bound and Z4 cannot survive. The multiple is set in the specification text from a measurement. Each limit is a checking error with status 1, and none depends on the target, since nodes are counted and not bytes.
- **G6 Not in v0.2.** Specialisation, overloading, length parameters, higher-kinded parameters, default type arguments, variadic parameters.

```text
enum ParseError { Empty, NotDigit(i64) }

fn digit(c: i64) -> Result[i64, ParseError] {
    if c < 48 || c > 57 { return Err(ParseError.NotDigit(c)) }
    return Ok(c - 48)
}

fn sum_digits(a: Array[i64]) -> Result[i64, ParseError] {
    if len(a) == 0 { return Err(ParseError.Empty) }
    let mut total = 0
    let mut i = 0
    while i < len(a) {
        total = total + digit(a[i])?
        i = i + 1
    }
    return Ok(total)
}
```

## Grammar/type/ABI/IR impact
- **Square brackets.** `<` and `>` are v0.1 operators: `f<T>(x)` already parses in v0.1 as two comparisons, so angle brackets would need a rule to tell them apart (Rust's `::<>`, from my knowledge), and a type ending a line in `>` would continue it (section 2.4). `]` is not a v0.1 token.
- **Terminators (D1).** `]` and `?` join the tokens after which a line break ends a statement, and the depth of D1's second condition counts `[` and `]` as it counts parentheses, so a bracketed expression may span lines. Neither is a v0.1 token, so no v0.1 program changes; `let x = a[i]` at the end of a line needs `]` in the list.
- **Constructors in parentheses.** `Point(x: 1, y: 2)` ends in `)`, already in D1, and leaves a `{` after a condition meaning a block, as v0.1's rule that a block's `{` is on its condition's line needs. Braces would make `if p == Point { … } { … }` ambiguous, which Rust settles by forbidding struct literals in conditions (from my knowledge).
- **Reserved words.** Illustratively `struct`, `enum`, `match`, `inout`, `owned`. Each makes v0.1 programs that use it as a name invalid: a change the specification guardian reports. `copy`, `replace`, `len`, `push`, `pop`, `Array`, `String`, `Option`, `Result`, `Some`, `None`, `Ok` and `Err` are predeclared names a program may shadow (S2), not reserved words. Their capitalisation joins open question L9.
- **Nesting (ADR-0008).** Type expressions, constructor arguments, index expressions and `match` arms open levels; the specification text says how.
- **Diagnostics (ADR-0006, O8).** New kinds, illustratively: `unknown-field`, `missing-field`, `duplicate-field`, `non-exhaustive-match`, `unused-result`, `recursive-type`, `cannot-infer`, `missing-bound`, `instantiation-limit`, and RFC-0001's `use-after-move` and `overlapping-access`. Negative fixtures keep one error each.
- **IR.** Generics are gone before the IR, which keeps no type parameters and first-order rules. It gains aggregates (as values, or as slots per field), enum tags and RFC-0001's heap operations; their form is decided in the step that needs it (RFC-0003), by the first row, since it changes the IR's rules.
- **ABI.** Only the internal calling convention changes, for aggregates as arguments and results: RFC-0003, step 1. No external ABI in v0.2.

### Target dependence (issue #84)

| What | Target-dependent? | Observable semantics portable? |
| --- | --- | --- |
| Sizes, alignment, field order, tag representation | yes, per target and instantiation | **Taken**: yes, being unobservable (A6) |
| `len` and indices | no: `i64` on every target | **Taken**: yes. On a 32-bit target a large array fails to allocate (RFC-0001, M9); the type of an index does not change |
| Error propagation | no: no unwinding tables on any target | **Taken**: yes |
| Code size of instantiations | yes, per backend | **Taken**: G5 counts syntax nodes, so which programs pass does not depend on the target |
| Aggregates across an FFI or ABI boundary | yes | **Deferred** to the FFI RFC: v0.2 has no external ABI |

## Alternatives

### Aggregates

| Option | Against the pillars | Answer |
| --- | --- | --- |
| Nominal structs and enums, `Array`, flat `match` | safe and portable as values; unboxed; small | **recommended** |
| Structural records and tuples only | no declared names to check against, weaker diagnostics (pillar 3) | declined for v0.2; tuples deferred |
| Classes with reference semantics | contradict RFC-0001, M1 and M2 | declined |
| Untagged unions | reading the wrong member is unsafe (pillar 1) | declined |
| Nested patterns | exhaustiveness checking is NP-complete in general (from my knowledge), so it needs a careful algorithm and a limit | deferred |

### Errors

| Option | Against the pillars | Answer |
| --- | --- | --- |
| `Result` and `Option` with `?` (Rust's model, from my knowledge) | explicit and checked; one tag test on success; no unwinding; values a message can carry | **recommended** |
| A typed `throws` effect with `try` (Swift, from my knowledge) | as explicit and as cheap, and reads well; but a second mechanism beside enums, and a thrown error is not a value until caught | declined: `?` gives the same reading |
| Unchecked exceptions with unwinding (C++, Python, Java's unchecked) | an invisible way out of every call (pillar 1); unwinding tables for each target and executable format (issue #84) | declined |
| Checked exceptions (Java) | visible, but the same unwinding, and poor composition with generics (from my knowledge) | declined |
| Error codes or extra results (Go, C) | ignoring an error is silent (pillar 1) | declined |

### Generics

| Option | Against the pillars | Answer |
| --- | --- | --- |
| Checked at the definition, monomorphised, limited by G5 | good diagnostics; unboxed values; first-order IR; code grows with instantiations, bounded | **recommended** |
| Checked at each instantiation (C++ templates before concepts) | errors appear in instantiations, far from their cause (pillar 3) | declined |
| Erasure with boxing (Java) | boxes every generic value, against unboxed values (issue #83) and RFC-0001 (pillar 2) | declined |
| Shared code with type dictionaries (Swift unspecialised, Haskell; from my knowledge) | code size linear; indirect calls and layouts at run time; what a stable library ABI needs | deferred: possible later with no change of meaning (G2) |
| Stencilling by shape (Go, from my knowledge) | a middle way, tied to a collector's shapes | deferred |
| User-defined interfaces in v0.2 | needed eventually; brings coherence, dispatch and associated types | deferred to their own RFC, before v0.3 |

## Safety and failure behavior
- No run-time failure from an unhandled variant: `match` is exhaustive (A2).
- The run-time failures that remain are traps (E5), each status 70 with its message.
- Every compile-time limit is a diagnostic with status 1, never a crash or status 3: flat patterns keep exhaustiveness linear; the checker must represent types shared, not copied, so that its memory stays linear in the source; G5 bounds what monomorphisation produces, so code generation never meets a checked program it cannot encode (Z4).
- No reflection: nothing observes whether code was instantiated or shared (G2), and no size or layout (A6).

## Compatibility and migration
Additive, except the reserved words above. v0.1 programs otherwise keep their meaning. Interfaces later extend G3 without changing G2; conversions between error types come with interfaces, explicitly.

## Implementation dependencies

### Interaction with the memory baseline (RFC-0001)

| Topic | Interaction |
| --- | --- |
| Aggregates | Inline values with the class of their parts (A8). Assigning a field destroys the old field (M5); fields are destroyed in declaration order. A `match` on a place borrows, on a value moves (A2). No partial moves in v0.2: an owning field or element is copied or replaced (A3), not moved. |
| Errors | `?` is a return (M5, M10); an `Err` payload is an owned value moved to the caller; a `Result` can be sent as a message (M11). |
| Generics | Each instantiation has its own layout and destruction; a body sees only its bounds (G2), so ownership is checked once; `Copyable` is M4's permission to copy. |

Order of implementation: RFC-0003. Strings, modules and interfaces need RFCs of their own.

## Conformance tests
- **Structs**: construction, field read and assignment, passing by value, declared equality; unknown, missing and duplicate fields; assignment through an immutable root.
- **Enums**: each variant; exhaustive and non-exhaustive `match`; `else`; definite return through `match`; payload binding by borrow and by move.
- **Arrays**: an index at `-1`, `0`, `len(a) - 1` and `len(a)`; `push` and `pop`; nested arrays; recursion through `Array` accepted and directly rejected.
- **Errors**: `?` on `Ok`, `Err`, `Some` and `None`; error types that differ; `Option` mixed with `Result`; `unused-result` and its explicit discard; destruction on propagation, with RFC-0001's heap model reporting no leak.
- **Generics**: a missing bound; an unbounded `T` used after a move; a failed inference; polymorphic recursion; type depth 128 accepted and 129 rejected; instantiations at and above the multiple of G5.
- **Differential**: random programs with aggregates through both reference interpreters and the executable (RFC-0001, V2).

## Open questions
1. How is an explicit discard spelled? `_` is reserved and invalid in v0.1 (L4).
2. What multiple for G5, measured on generated programs against ADR-0009's per-byte bound?
3. Should `match` become an expression? That needs blocks as expressions, which v0.1 does not have.
4. Equatable by declaration, as proposed, or automatic for every struct whose fields are equatable? Declaration makes equality part of what a type states, so a later change to a field cannot remove it silently.
5. The capitalisation question L9 now covers `Array`, `String`, `Option` and `Result` beside `i64` and `Bool`.

## Owner decision
1. Aggregates: nominal structs and enums, `Array[T]` with `i64` lengths and indices on every target, a flat exhaustive `match`, tuples and fixed-length arrays deferred: recommended, yes.
2. Errors: values (`Option`, `Result`, `?`, an unused `Result` an error), no exceptions and no unwinding, traps unchanged and not catchable in v0.2: recommended, yes.
3. Generics: checked at the definition with `Copyable` and `Equatable` as the only bounds in v0.2, monomorphised under limits stated in the specification, user-defined interfaces deferred to their own RFC before v0.3: recommended, yes.
