# RFC-0002 — Types for v0.2: aggregates, errors and generics
Status: Proposed
Task: VTX-012
Author: Claude (Claude Code; implementer agent for VTX-012)
Reviewer: none yet. The coordinator names the reviewers; nothing here says a review has happened.
Acceptance: the first row of `.claude/skills/vertex-rfc/SKILL.md`. The owner's matters of VTX-012 are one list, in RFC-0003, "Owner decision".
Number: 0002, provisional; the coordinator assigns numbers at merge (VTX-031's RFC is unnumbered).
Builds on: RFC-0001, whose rules M1 to M12 hold for every type here. Companion: RFC-0003 (v0.2 roadmap, the amendments of accepted text, verification and measurement, the table shared with VTX-031, the owner's list). Syntax is illustrative until specification text fixes it.

## Summary

| Topic | Recommendation | Reason | Strongest argument against |
| --- | --- | --- | --- |
| Aggregates | Nominal `struct` and `enum` (variants with payloads, taken apart by a flat, exhaustive `match`), and a built-in growable `Array[T]` with `i64` lengths and indices; `String` placed among them, its text semantics left to a strings RFC. Layout is not observable; a type contains itself only through an array. Tuples and fixed-length arrays deferred. | The smallest set that expresses records, choices and sequences. As values they are safe (pillar 1), unboxed (pillar 2) and portable across targets (issue #84). | Without tuples, every multiple result needs a declared struct (pillar 3). |
| Errors | Recoverable errors are values: built-in `Option[T]` and `Result[T, E]`, a postfix `?` that returns an `Err` or `None` at once, and a compile-time error for a `Result` left unused. No exceptions, no unwinding. Traps stay what they are: programming errors that end the process. | Every way out of a call is visible (pillar 1); success costs a test of a tag and no target needs unwinding tables (pillars 2, 5); propagation is an ordinary return, so RFC-0001's destruction applies unchanged; a `Result` is a value a message can carry (issue #48). | With no conversion between error types, layered code converts by hand until interfaces exist (pillar 3). |
| Generics | Type parameters on functions and types, checked once at the definition against bounds from a closed built-in set (`Copyable`, `Equatable`), instantiated per type within a budget of code size and compiled as shared code past it, so that no program is refused for its size (Z4 unchanged). User-defined interfaces wait for their own RFC, before v0.3's standard library. | Errors at the definition, not at each use (pillar 3); values stay unboxed and the IR keeps no type parameters (pillars 2, 4); code and frames stay linear in the source. | Two bounds make generics weak until interfaces come; and shared code past the budget is a second path to build and test, with a performance step where the budget is reached. |

**What would change these.** For errors: the first real programs showing `?` without conversion unworkable; conversions would then come with interfaces, explicitly, never as implicit conversions. For generics: measurements under protocol P (RFC-0003) showing that the budget is met by ordinary programs, or that shared code is cheap enough to be the only path.

## Problem and motivation
v0.1 has `i64` and `Bool`, no conversions (S4), traps for division (ADR-0005) and no aggregates. ROADMAP.md puts aggregates, generics and the error model in v0.2; PROJECT.md asks for "static typing and inference, explicit errors, … generics, pattern matching". Three questions: which compound types; how a function reports a failure its caller is expected to handle; how code is written once for many types. Each answer is weighed against PILLARS.md and fitted to RFC-0001's baseline. Strings, modules and I/O are not this RFC's.

## Proposed semantics and examples

### Aggregates
- **A1 Structs.** `struct Point { x: i64; y: i64 }` declares a nominal type: two structs with the same fields are different types. A value names every field once: `Point(x: 1, y: 2)`. `p.x` is a place, read as RFC-0001 M7 says. A place is assignable when its root is a `let mut` variable or an `inout` parameter. Only an assignable place is assigned or passed `inout` (RFC-0001, M6); otherwise `immutable-assignment`.
- **A2 Enums.** `enum Shape { Circle(i64); Rect(i64, i64); Empty }`: a value is one variant with that variant's payload, built as `Shape.Circle(5)` and taken apart only by `match`. `match` is a statement, as `if` is: each arm names one variant and binds every part of its payload to a new name; patterns do not nest; every variant has an arm, or a final `else` arm covers the rest, otherwise `non-exhaustive-match`. A `match` definitely returns (S5) when every arm does. On a place of an owning type, the `match` borrows the place until it ends and the names are read-only: no access in the arms may write an overlapping place (RFC-0001, M6, M7). On a place of a plain type it copies. On any other expression, the `match` owns the value and the arms own their payloads (M5). To take an owning payload out of a place, match on `replace(inout p, v)`.
- **A3 Arrays.** `Array[T]` is a growable sequence of any `T`. `len(a)` is an `i64`. `a[i]` is a place: a plain element is copied where it is read; an owning element is borrowed where it is an argument, an operand of `==` or `!=` or what a `match` takes apart (M7), and is otherwise taken only by `copy(a[i])` or by `replace(inout a[i], v)`, which stores `v` and returns what was there; any other use is `cannot-move` (M3). `a[i] = v` assigns, in M12's order. `push(inout a, v)` takes `v` owned; `pop(inout a)` gives an `Option[T]`. An index outside `0` to `len(a) - 1` traps: `vertex: trap: index out of range`. The bytes an array needs are computed with checked arithmetic, and a size that overflows, or that the target cannot address, is the out-of-memory trap (M9), as is any allocation that fails.
- **A4 Strings.** `String` is an owning value type. Its literals (which change L1: code points above U+007F appear only in comments today), operations and Unicode semantics belong to a strings RFC; nothing here depends on them.
- **A5 Equality.** `==` and `!=` take two values of one *equatable* type: `i64`, `Bool`, `String`; `Array`, `Option` and `Result` of equatable types; and a struct or enum that declares itself equatable and whose parts all are, which the compiler checks. Equality is structural. The orderings stay on `i64`.
- **A6 Layout is not observable.** The compiler chooses field order, tag representation, size and alignment, per target and per instantiation, and which values it holds through an address (G5). No safe code can ask for a size or an address (RFC-0001, M1 and M8). A type's range and meaning are the same on every target.
- **A7 Recursion only through arrays, at the same arguments.** Declared types that mention one another, directly or inside other types' arguments, form a *group*. Within a group, every cycle of mentions passes through the argument of an `Array`, as in `struct Node { children: Array[Node] }`; and every mention of a member inside a member's declaration lists exactly that declaration's own type parameters, in order: `N[X]` inside `struct N[X]`. Otherwise `recursive-type`. So `struct N[X] { v: X; c: Array[N[Wrap[X]]] }` is refused, and `struct Q[T] { x: Option[Q[Wrap[T]]] }` on both counts. The rule is an argument for a bound, not a proof: walking down a value, the type arguments change only where the walk leaves a group for a type that does not lead back to it, which it does at most once per group, so a destruction or a copy needs at most as many layout descriptors at a time as the program has groups (G5), each of a size fixed by a type expression in the source, and going one level deeper inside a group needs none. Without it, each level of `N[Wrap[X]]` would need one more, so destroying a value would need memory growing with its depth, and could run out (RFC-0001, M5). It also refuses some groups that would be finite, such as a type without parameters and a generic one mentioning each other at `i64`; a later RFC may widen it.
- **A8 Classes.** A type is *plain* if all its parts are plain (`i64`, `Bool`), a *resource* if any part is a resource, and *owning* otherwise (RFC-0001, M4). `Array` and `String` are owning.
- **A9 Deferred.** Tuples; fixed-length arrays (they need length parameters, G6); nested patterns; methods (v0.2 has free functions; methods come with interfaces and modules); a boxed single value, until a program needs one.

### Errors
- **E1 Built-in enums.** `Option[T]` is `None` or `Some(T)`; `Result[T, E]` is `Ok(T)` or `Err(E)`. The compiler provides them, so they exist before user generics.
- **E2 Propagation.** In a function returning `Result[U, E]`, `e?` with `e: Result[T, E]` is the `T` of an `Ok`, or returns the `Err` from the function at once; with `Option`, the same for `None`. The error types must be equal; there is no conversion, as there is none anywhere in v0.1 (S4). Mixing `Option` and `Result` is a type error.
- **E3 No silent discard.** A call statement whose result type is a `Result`, or a type parameter, which an instantiation may make a `Result`, is an error, `unused-result`, checked once at the definition (G2); an explicit form discards one, spelled in the specification text. This narrows "the result of a call statement is discarded" (section 5.1) for those types only, so no v0.1 program changes.
- **E4 No exceptions, no unwinding.** Propagation is a `return`: RFC-0001 M5 destroys what it says, and M10 holds.
- **E5 Traps are not errors.** The division traps of v0.1, an index out of range (A3) and running out of memory (M9) trap by ADR-0005 T1, status 70, each with its message. A v0.2 program cannot catch a trap; whether an actor survives one is VTX-013's question.
- **E6 Unchanged.** Arithmetic still wraps (section 5.1); `main` keeps S7's signature.

### Generics
- **G1 Parameters.** Functions, structs and enums take type parameters in square brackets: `fn first[T: Copyable](a: Array[T]) -> Option[T]`, `struct Pair[A, B] { left: A; right: B }`.
- **G2 Checked at the definition.** A generic body is checked once, against its bounds, not at each instantiation. On a value of type `T` it may move, borrow (shared or `inout`) and destroy; `copy` needs `T: Copyable` and `==` needs `T: Equatable`. An unbounded `T` is owning in the body even where it is later `i64`: `let b = a` moves `a` (RFC-0001, M3).
- **G3 Bounds.** `Copyable` (every type that is not a resource) and `Equatable` (A5) are the only bounds in v0.2. `copy` is then an ordinary predeclared function, `copy[T: Copyable](x: T) -> T`. User-defined interfaces come with their own RFC.
- **G4 Inference.** Type arguments come from the arguments' types and from the expected type (an annotation, a parameter's type, a return type), never from later uses. Where neither decides, `cannot-infer`, at the expression. Explicit type arguments are written in types, including a type used as a constructor (`Array[i64]()`); on calls of generic functions they are deferred.
- **G5 Size and instantiation: indirection, not refusal.** No program is refused for the size of its types or the number of its instantiations, and Z4 stands as written. One mechanism keeps code and frames linear in the source: past a budget, the compiler goes through an indirection.
  - *Data.* A slot of a frame holds at most K words. A value of a larger type is reached through an address, and its storage is had when the function is entered: on the stack before a heap exists, on the stack or the heap after, as the step's record chooses. Sizes are computed with checked arithmetic. A size that overflows, or storage that cannot be had, is the out-of-memory trap (M9) or, on the stack, exhaustion (section 5.4), which RFC-0003's step 3 keeps inside the stack.
  - *Code.* A generic function or type is instantiated once for each type it is used at until the code these instantiations add reaches a budget proportional to the size of the source; past it, one shared body serves the rest, taking its type arguments' layouts as descriptors (RFC-0001's baseline has them, for destroying and copying). The budget counts code, not instantiations: an instantiation's code is at most a constant times its body, given K, but a budget on their number would let code grow with the square of the source. A descriptor of a type made from type parameters is built in the frame of the shared code that names it, of a size fixed by the type's expression, so building one allocates nothing on the heap; by A7, destroying and copying a value need no others beyond a number the source fixes. Polymorphic recursion in functions (`f[T]` calling `f[Wrap[T]]`) therefore needs no rule: it runs in shared code, one descriptor in each frame.

  K and the code-size budget belong to the implementation, not to the language. Step 1's and step 6's records set them by measurement, so that ADR-0009's proof of Z4's bound on code and frames is made again. Neither depends on the target in what it accepts, and neither indirection is observable (A6, G2, M8). The one stated limit is ADR-0008's, extended to type expressions written in the source: 128 deep, a `syntax` error as N4 says. Types the checker derives may nest deeper, and the compiler walks them without recursing on their depth.
- **G6 Not in v0.2.** Specialisation, overloading, length parameters, higher-kinded parameters, default type arguments, variadic parameters.

```text
enum ParseError { Empty; NotDigit(i64) }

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
- **Square brackets.** `<` and `>` are v0.1 operators: `f<T>(x)` already parses in v0.1 as two comparisons, so angle brackets would need a rule to tell them apart (Rust's `::<>`, from my knowledge), and a type ending a line in `>` would continue it (section 2.4).
- **Tokens (L8, O5).** `.`, `[`, `]` and `?` become tokens. In v0.1 each begins no token, an `invalid-token` of the lexing phase, and `compiler/lexer/tests.rs` l.660–672 asserts that for all four. In v0.2 a misplaced one is a `syntax` error of the parsing phase, so an invalid v0.1 source holding one can report a different first error (O5). No valid v0.1 program holds one. A token the specification text adds must be made of characters that begin no v0.1 token, or be shown absent from every valid v0.1 program under longest match (L8).
- **Terminators (D1).** `]` and `?` join T's list, and D1's depth counts `[` and `]` as it counts parentheses, so a bracketed expression may span lines. Inside the braces of a struct or enum declaration, each field or variant is ended by a `TERMINATOR`, as a statement is (D2): one per line needs no punctuation, `;` separates them on one line, and none is needed before `}`. The `{` of a declaration is on its name's line, as a block's is.
- **Statements (ADR-0002 D4; section 3.1).** A call statement may end in `?` (`write(x)?`), which D4 does not allow today. An identifier that begins a statement may be followed by `.` or `[` as well as by `=` or `(`, since `p.x = 3` and `a[i] = v` are statements.
- **Constructors in parentheses.** `Point(x: 1, y: 2)` ends in `)`, already in D1, and leaves a `{` after a condition meaning a block, as v0.1's rule that a block's `{` is on its condition's line needs. Braces would make `if p == Point { … } { … }` ambiguous, which Rust settles by forbidding struct literals in conditions (from my knowledge).
- **Reserved words and the prelude.** Illustratively `struct`, `enum`, `match`, `inout`, `owned`. Each makes v0.1 programs that use it as a name invalid (RFC-0003 lists them). `copy`, `replace`, `len`, `push`, `pop`, `Array`, `String`, `Option`, `Result`, `Some`, `None`, `Ok`, `Err`, `Copyable` and `Equatable` are predeclared names in a *prelude scope* that encloses the file scope. A function or type declared in the file with one of those names shadows it in the whole file, amending S1, whose "two functions with the same name are an error" still holds within the file; a block may shadow any of them (S2). So a v0.1 program with `fn len` keeps its meaning. Types share S1's one namespace with functions and variables. Their capitalisation joins open question L9.
- **Nesting (ADR-0008).** Type expressions, constructor arguments, index expressions and `match` arms open levels; v0.1's constructs count as before; the specification text says how.
- **Diagnostics (ADR-0006, O8).** New kinds, illustratively: `unknown-field`, `missing-field`, `duplicate-field`, `non-exhaustive-match`, `unused-result`, `recursive-type`, `cannot-infer`, `missing-bound`, and RFC-0001's `use-after-move`, `overlapping-access` and `cannot-move`. Negative fixtures keep one error each.
- **IR.** Generics are gone before the IR, which keeps no type parameters and first-order rules; shared code takes descriptors as ordinary values (G5). The IR gains aggregates (as values, or as slots per field), enum tags and RFC-0001's heap operations; their form is decided in the step that needs it (RFC-0003), by the first row, since it changes the IR's rules. What runtime code asks of the platform is a platform-call operation, never a system call (VTX-031, B2 and B4).

### ABI: the internal calling convention for aggregates
VTX-012 states it; VTX-031's B3 waits for it. `i64` and `Bool` are passed and returned as today. An aggregate argument, in every mode, is passed as an address:
- `inout`: the address of the caller's place;
- an owning value, shared: the address of the caller's place; `owned`: the address of a place whose value the callee takes, the caller's place being moved-from or the value a fresh copy (M3);
- a plain value, shared or `owned`: the address of a copy made where the argument stands, since RFC-0001's M7 copies a plain value where it is read. The copy is left out, and the caller's place passed, when no other argument of the same call is an `inout` borrow of an overlapping place and no later argument writes one. The compiler decides this from the syntax, by M6's overlap test, and the difference is not observable (M8).

So one program has one answer:
```text
struct P { x: i64 }
fn bump(inout p: P) -> i64 { p.x = p.x + 1; return 0 }
fn first(a: P, b: i64) -> i64 { return a.x }
fn main() -> i64 { let mut p = P(x: 1); return first(p, bump(inout p)) }
```
`first` receives a copy made before `bump` runs, and `main` returns 1, as M12 says. The cost falls only on calls like this one, which the overlap test finds: one copy of the value, and, for a value beyond K, storage of its size had when the function is entered (G5), counted in the frame bound ADR-0009's proof re-makes. Every other plain aggregate argument is passed by the caller's address, at no cost.

An aggregate result is written by the callee to an address the caller passes as a hidden first argument, which the callee also returns, as System V does for a result in memory (from my knowledge, not checked here). After this lowering every argument and result is a scalar or an address, and the platform C convention places them: on x86-64, System V AMD64's integer rules (`compiler.md` l.11, l.19), which the lowering extends without changing. So the internal convention is the platform's applied to the lowered signature, and VTX-031's B3 holds. A Vertex aggregate does not cross an external boundary as it is: only a type declared C-compatible does, with the C layout and the C convention for that C type, which the FFI task defines. Passing by address is one rule for every size and target, needs no classification of fields into registers, and is how a value beyond G5's K is held anyway. Small aggregates in registers would be an optimisation, for a later record with a measurement.

### Target dependence (issue #84)

| What | Target-dependent? | Observable semantics portable? |
| --- | --- | --- |
| Sizes, alignment, field order, tag representation; which values are held through an address (G5) | yes, per target and instantiation | **Taken**: yes, being unobservable (A6) |
| `len` and indices | no: `i64` on every target | **Taken**: yes. On a 32-bit target, `wasm32` at v0.7 among them, an array the target cannot address is the out-of-memory trap (M9) and the type of an index does not change; whether a v0.x native target is 32-bit is the owner's (VTX-031's Owner decision 11) |
| Error propagation | no: no unwinding tables on any target | **Taken**: yes |
| Code size of instantiations; frame size | yes, per backend | **Taken**: G5's budgets refuse nothing, so which programs pass does not depend on the target |
| Aggregates across an FFI or ABI boundary | yes | **Deferred** to the FFI task; inside Vertex, "ABI" above |

## Alternatives

### Aggregates

| Option | Against the pillars | Answer |
| --- | --- | --- |
| Nominal structs and enums, `Array`, flat `match` | safe and portable as values; unboxed; small | **recommended** |
| Structural records and tuples only | no declared names to check against, weaker diagnostics (pillar 3) | declined for v0.2; tuples deferred |
| Classes with reference semantics | contradict RFC-0001, M1 and M2, for value types; a reference type would be a new kind by amendment | declined |
| Untagged unions | reading the wrong member is unsafe (pillar 1) | declined |
| Nested patterns | exhaustiveness checking is NP-complete in general (from my knowledge), so it needs a careful algorithm and a limit | deferred |
| `match` on a place by copy or move only | no borrow beyond parameters, but inspecting an owning field copies it (pillars 2, 3) | declined: A2's borrow, under M6 |
| A plain aggregate argument borrowed shared, as an owning one is, so that `first(p, bump(inout p))` is `overlapping-access` | no hidden copy ever; but a program accepted with `p: i64` would be refused with a one-field struct, so whether a plain type is a scalar would decide acceptance (pillar 3) | declined: M7's copy where read, made only where a write could reach the place ("ABI") |
| Nested types (`N[Wrap[X]]` in `N[X]`), with descriptors built during destruction | more types expressible | declined: destruction would need memory growing with a value's depth (A7) |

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
| Checked at the definition, instantiated within a code-size budget, shared past it (G5) | good diagnostics; unboxed values in most code; first-order IR; code linear in the source; nothing refused | **recommended** |
| As above, with a stated limit on instantiations, a checking error (this RFC's first draft) | simpler; but a code-generation budget becomes a rule of the language, against Z4's intent, and refuses well-typed programs | declined |
| Checked at each instantiation (C++ templates before concepts) | errors appear in instantiations, far from their cause (pillar 3) | declined |
| Erasure with boxing (Java) | boxes every generic value, against unboxed values (issue #83) and RFC-0001 (pillar 2) | declined |
| Shared code only, with type dictionaries (Swift unspecialised, Haskell; from my knowledge) | code size linear; indirect calls and layouts at run time everywhere; what a stable library ABI needs | used past the budget only (G5) |
| Stencilling by shape (Go, from my knowledge) | a middle way, tied to a collector's shapes | deferred |
| User-defined interfaces in v0.2 | needed eventually; brings coherence, dispatch and associated types | deferred to their own RFC, before v0.3 |

## Safety and failure behavior
- No run-time failure from an unhandled variant: `match` is exhaustive (A2).
- The run-time failures that remain are traps (E5), each status 70 with its message.
- Nothing the four phases accept is refused by code generation (Z4): G5 keeps code and frames linear in the source by indirection, and its budgets refuse nothing. The checker represents types shared, not copied, and walks derived types without recursing on their depth, so its memory stays linear in the source and its stack bounded. Flat patterns keep exhaustiveness linear.
- No reflection: nothing observes whether code was instantiated or shared (G2), and no size, layout or indirection (A6).

## Compatibility and migration
Additive, except the reserved words; the complete list of v0.1 programs that change, and of the accepted text each rule amends, is RFC-0003's "Amendments, and the v0.1 programs they affect". Interfaces later extend G3 without changing G2; conversions between error types come with interfaces, explicitly.

## Implementation dependencies

### Interaction with the memory baseline (RFC-0001)

| Topic | Interaction |
| --- | --- |
| Aggregates | Inline values with the class of their parts (A8), held through an address past K (G5). Assigning a field destroys the old field (M5, in M12's order); fields are destroyed in declaration order. A `match` on a place of an owning type borrows, on another expression owns (A2). No partial moves: an owning field or element is copied or replaced (A3), not moved. |
| Errors | `?` is a return (M5, M10); an `Err` payload is an owned value moved to the caller; a `Result` can be sent as a message (M11). |
| Generics | Each instantiation has its own layout and destruction, and shared code reads them from descriptors; a body sees only its bounds (G2), so ownership is checked once; `Copyable` is M4's permission to copy. |

Order of implementation: RFC-0003. What belongs to other tasks: RFC-0003, "What this leaves to other tasks", the table shared with VTX-031's draft, kept there only. Strings, modules and interfaces need RFCs of their own.

## Conformance tests
- **Structs**: construction, field read and assignment, passing and returning by value (through the convention above), declared equality; unknown, missing and duplicate fields; assignment through an immutable root, and an `inout` argument rooted at a `let` variable or an `owned` parameter (`immutable-assignment`); fields one per line and separated by `;`; `first(p, bump(inout p))` returning 1; `two(inout p, inout p)` rejected.
- **Enums**: each variant; exhaustive and non-exhaustive `match`; `else`; definite return through `match`; a `match` on a place (a write to it in an arm rejected, a write to a sibling field accepted) and on a value, with what is left destroyed (RFC-0003, V4).
- **Arrays**: an index at `-1`, `0`, `len(a) - 1` and `len(a)`; `a[i] = v` with `v` changing `a`; `push` and `pop`; nested arrays; `f(inout a[i].x, inout a[j].y)` accepted and `f(inout a[i].x, inout a[j].x)` rejected; recursion through `Array` accepted and directly rejected; `N[Wrap[X]]` in `N[X]` and `Q[Wrap[T]]` in `Q[T]` rejected, and a group whose members mention each other at their own parameters accepted; an owning element used as a value (`cannot-move`); a length whose size overflows, as the out-of-memory trap.
- **Errors**: `?` on `Ok`, `Err`, `Some` and `None`, alone and in mid-statement; error types that differ; `Option` mixed with `Result`; `unused-result` and its explicit discard, also for a call returning a type parameter; destruction on propagation, with RFC-0003's heap model (V1) reporting no leak.
- **Generics**: a missing bound; an unbounded `T` used after a move; a failed inference; polymorphic recursion, accepted and run; a type written 128 deep accepted and 129 rejected; a derived type 1,000 deep checked on a small compiler stack; a chain of n generic functions, each calling the next at one of two types chosen by an argument, n = 8, 16, 32 and 64: 2^n instantiations and n calls, accepted, built and run with each argument, with code size, compile time and compiler memory measured at each n, and code size at most linear in n; a chain of 64 structs each holding two of the one before, accepted and built, its value's construction the out-of-memory trap or exhaustion (G5).
- **Differential**: random programs with aggregates through both reference interpreters and the executable (RFC-0003, V2).

## Open questions
1. How is an explicit discard spelled? `_` is reserved and invalid in v0.1 (L4).
2. K and G5's code-size budget: measured in steps 1 and 6.
3. Should `match` become an expression? That needs blocks as expressions, which v0.1 does not have.
4. Equatable by declaration, as proposed, or automatic for every struct whose fields are equatable? Declaration makes equality part of what a type states, so a later change to a field cannot remove it silently.
5. The capitalisation question L9 now covers `Array`, `String`, `Option` and `Result` beside `i64` and `Bool`.
6. What does a call with nothing to return give, `push` among them? Every v0.1 function returns `i64` or `Bool`, and there is no unit type; the specification text of step 5 must say.

## Owner decision
VTX-012's owner matters are one list, in RFC-0003, "Owner decision"; this RFC's are its items 6 to 8.
