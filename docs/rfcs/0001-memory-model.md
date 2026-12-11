# RFC-0001 — Memory model for v0.2: values, single ownership, deterministic destruction
Status: Proposed
Task: VTX-012
Author: Claude (Claude Code; implementer agent for VTX-012)
Reviewer: none yet. The coordinator names the reviewers; nothing here says a review has happened.
Acceptance: the first row of `.claude/skills/vertex-rfc/SKILL.md`. The owner's matters of VTX-012 are one list, in RFC-0003, "Owner decision".
Number: 0001, provisional; the coordinator assigns numbers at merge (VTX-031's RFC is unnumbered).
Design input, not accepted decisions: issues #83 (memory), #48 (actors; VTX-013), #84 (targets; VTX-031), #86 (mobile; VTX-032).
Companions: RFC-0002 (types); RFC-0003 (v0.2 roadmap, the amendments of accepted text, verification V1 to V7 and measurement protocol P, the table shared with VTX-031, the owner's list). Syntax is illustrative until specification text fixes it.

## Summary

**Recommendation.** Every type of v0.2 is a *value type*, and safe code has *mutable value semantics*: every variable, parameter, field and element holds a value of its own, and no safe code can observe that two names share storage, obtain an address or identity, or keep a reference past the statement that made it. The mechanism is *single ownership*: each value has one owner, is moved implicitly and copied only explicitly (values made only of `i64` and `Bool` copy implicitly), and is destroyed when its owner ends. References exist only as borrows whose end the syntax fixes: an argument passed shared or `inout`, for one call, and a `match` on a place, for that statement. So there are no lifetimes to write or infer. v0.2 has no reference counting and no tracing collector.

**Reason.** In PILLARS.md's order: it is the one option below that gives memory safety, freedom from data races and deterministic cleanup together, with no collector, no lifetime annotations and nothing that depends on how memory is allocated (pillar 1). Under these semantics no value can contain itself, so ownership alone reclaims everything. It has no per-object counts, barriers or pauses (pillar 2; no number is claimed); its runtime is an allocator and its checks are local rules (pillars 4, 5); users pay with explicit copies and move errors (pillar 3). It is issue #83's "statically provable reclamation first". It keeps the issue's other mechanisms possible later: counted sharing, regions and per-actor heaps, unobservably; a reference type with identity, and for it an actor-local tracing collector, by an amendment adding a kind of type.

**Strongest argument against.** Value semantics cannot express a shared mutable graph with identity (a UI tree with parent links, an observer list, a cache with several owners) except through indices into a container. If the reactive UI (v0.6) or Vertex Data (v0.5) need such graphs on their common path, Vertex will add a reference type and issue #83's collector after all: the baseline postpones that question, it does not remove it. Also, move errors are a known learning cost of Rust, and as a whole model mutable value semantics is proven mainly in research languages such as Hylo (from my knowledge, not checked here).

**What would change it.** A UI, data or actor workload that needs shared mutable identity on its common path and is unreasonable with indices; or measurements under protocol P (RFC-0003) showing explicit copies dominate ordinary programs.

## Problem and motivation
v0.1 has `i64`, `Bool` and no heap; section 7 leaves the memory model open; ROADMAP.md puts it in v0.2. This RFC states the semantics (M1 to M12) before any mechanism, chooses the baseline, and answers issue #83 item by item and issues #48, #84 and #86 where they touch memory; the verification and the measurements a later performance claim needs are RFC-0003's. It changes nothing v0.1 means. Nothing in it was measured.

## Proposed semantics and examples

### Observable semantics
What a program can observe, and nothing about how memory is managed. M1, M2 and M11 are rules about value types (next section).

- **M1 Values.** Every variable, parameter, field and element holds a value; an aggregate's value is made of its parts' values. No safe operation on a value type yields an address, compares locations, or tells a copy from its original.
- **M2 Independence.** Two names never share storage observably: after `let b = copy(a)`, a change to `b` is not seen through `a`, nor the reverse. A function changes a value it does not own only through an `inout` parameter, which reaches the caller's place for that one call.
- **M3 Ownership.** Each value has one owner at a time: a variable, a temporary or a part of another value (later a message or mailbox, VTX-013). Using a value of an *owning* type where a value is consumed (a `let`, an assignment's value, an `owned` argument, a `return`, a part of a new aggregate, the operand of `?`) moves it; the place it came from cannot be used until assigned again, or it is a compile-time `use-after-move` under the move rule below. Only a whole variable, an `owned` parameter or an `inout` parameter is moved from. Consuming a part of a value, a shared parameter or a name a `match` on a place bound is `cannot-move`: copy it, or take it with `replace` (RFC-0002, A3).
- **M4 Copy.** Types made only of `i64`, `Bool` and aggregates of them are *plain* and copy implicitly. Other value types are *owning* and copy only by `copy(e)`, which makes an independent value. *Resource* types (files, sockets, native handles; they come with I/O) never copy.
- **M5 Destruction.** A value is destroyed exactly once: when its owner's scope ends with the owner still holding it, when its place is assigned (M12), or when the value containing it is destroyed. Among the values of one statement, scope or function, the order is the reverse of their creation:
  - *a statement's temporaries*, the values its expressions make and do not move into a place (a result passed shared, a discarded call result), go at its end, last made first. The condition of an `if` or a `while` is a statement of its own here, so its temporaries go before the block runs;
  - *a scope's variables* go at its end, in reverse order of declaration. A function's `owned` parameters are declared first in its body's scope (S2), so they go last, the last parameter first. Shared and `inout` parameters are not the callee's to destroy;
  - *`return e`, and a `?` that returns*: the returned value is computed and moved out first; then what the statement has made and still holds, last made first, arguments already evaluated for a call that has not begun among them: when `g()?` in `f(a, g()?)` returns, the value moved from `a` is destroyed there, neither passed nor leaked, and `a` stays moved-from; then each scope being left, innermost first;
  - *a `match` on a value that is not a place* holds it as a hidden variable declared before its arms. An arm that binds a payload moves every part of it into the arm's names. What is left, which is nothing owning after such an arm and the whole value after an `else` arm or a variant without payload, is destroyed when the arm ends, after the arm's own variables.

  Within a value, fields go in declaration order and array elements first to last. Only destroying a resource is observable: it runs the destructor. A destructor that traps ends the process there (M10): the rest of that destruction, and every later one, does not happen. v0.2 runs no user code when it destroys (resources come later: RFC-0003, step 8), and no destruction allocates: every layout it follows exists once its value does (RFC-0002, A7 and G5). So no v0.2 destruction can trap.
- **M6 Exclusivity.** Each access to a place is a *read* (a copy of a plain value, at one point, M7), a *shared* borrow (over a span) or a *write*: an `inout` borrow (over a span), a move or an assignment's store (at one point). Two accesses to overlapping places conflict when they happen at once, that is a point inside the other's span or two spans that cross, unless both are shared or one is a read: a compile-time `overlapping-access`. An argument's span runs from where the argument is evaluated to the end of its call, so it covers every later argument of that call and what is nested in them; a `match`'s covers its arms. Overlap is structural. Two places overlap when they have the same root and no position along their common path holds two different fields; the names a `match` on `p` binds are places below `p`. So `a` overlaps every place rooted at `a`; `a[i]` and `a[j]` overlap whatever `i` and `j`; `a.f` and `a.g` do not, nor anything below them: `f(inout a[i].x, inout a[j].y)` is accepted and `f(inout a[i].x, inout a[j].x)` is not. A write needs an *assignable* place, whose root is a `let mut` variable or an `inout` parameter (RFC-0002, A1); otherwise `immutable-assignment`, for `push(inout a, 1)` after `let a = …` as for an assignment. A `let` variable and an `owned` parameter may be moved from but not written; a shared parameter, and a name a `match` on a place binds, may be neither.
- **M7 Borrows, and no dangling.** A borrow is made only by an argument passed shared or `inout`, ending when its call returns (`==` and `!=` on owning values are calls with two shared arguments), and by a `match` on a place of an owning type, ending when the `match` does. A place of a plain type is never borrowed shared: read, or passed shared or `owned`, its value is copied where it stands (M12). Passed `inout`, every place is borrowed, plain or owning, so `two(inout x, inout x)` is `overlapping-access` with `x: i64` too. No borrow can be stored, returned or outlive its statement, and a moved-from place cannot be read (M3), so no safe code reaches a value after its destruction.
- **M8 Allocation is unobservable.** Registers, stack or heap, inline or through an address (RFC-0002, G5), shared or copied, when memory is reused: none of it changes what a program does, except through M9, stack exhaustion (section 5.4) and time.
- **M9 Exhaustion.** When a program needs memory the implementation cannot obtain, it traps: `vertex: trap: out of memory`, status 70, by ADR-0005 T1. So does a size that overflows when it is computed (an array's length times its element's size, RFC-0002 A3; a value's storage, G5). Where it runs out depends on the implementation and target. The system may end the process first (Linux overcommit and the OOM killer, from my knowledge): not a trap, not guaranteed against.
- **M10 Errors and traps.** Propagating an error (RFC-0002, E2) is an ordinary return and destroys what M5 says. A trap ends the process at once and destroys nothing; cleanup that must survive a trap cannot rely on a destructor. Nothing therefore observes a place a trapped activation left moved-from.
- **M11 Isolation.** No value of a value type is reachable from two owners. Actors (VTX-013) can share mutable state only through an explicitly synchronised abstraction a later RFC would define; a message is a value moved or copied into the receiver's ownership.
- **M12 Order of evaluation.** Section 5.1's left-to-right order holds, and each access happens where its place stands in it: a read copies the value there, a move moves it there, a borrow begins there, and a place's index expressions are evaluated and its indices checked there. So `f(x, bump(inout x))` passes the old `x` whenever `x` is plain, a scalar or an aggregate (`first(p, bump(inout p))` returns 1: RFC-0002, "ABI"), as `x + bump(inout x)` adds the old `x`; with `x` owning, the shared borrow covers `bump`'s call and the program is `overlapping-access` (M6). An assignment `P = e` is the exception: it evaluates P's index expressions in source order, then `e`, then checks P's indices against the lengths at that moment, from the root outward, then destroys the old value and stores the new one. A store to a part of a variable that `e` moved is `use-after-move`: `a.children = wrap(a)`, with `a: Node` of RFC-0002's A7 and `wrap` taking a `Node` owned and returning a one-element `Array[Node]`. A store to the whole variable makes it usable again (`a = f(a)`).

```text
let a = Array[i64]()       // a owns an empty array
let b = a                  // moves: a unusable until assigned again
let mut c = copy(b)        // an independent copy
push(inout c, 4)           // c changes in place for this call; b does not
f(inout c, c)              // error: overlapping-access (M6)
let n = len(b) + len(a)    // error: use-after-move, at a (M3)
```

### Value types, and a reference type later
M1, M2 and M11 are rules about value types, and every type v0.2 has is one. They do not promise that Vertex never has a type with identity. A reference type, if a later RFC adds one, is a new kind of type with rules of its own: identity and equality, sharing, cycles, the heap and collector that own it (issue #83's actor-local collector would be its mechanism), sending between actors, generic bounds. That RFC adds the kind and does not weaken M1, M2 or M11 for value types; the claims resting on them (no cycles, nothing to trace, cleanup by ownership alone) then hold for value types only. Sharing immutable storage invisibly, under counts, is an implementation change under M8 and needs no identity.

| Workload | In v0.2 | What a later RFC would add |
| --- | --- | --- |
| A UI tree with parent links; an observer list | Elements of an `Array[Node]`, links as `i64` indices; removing a node is the program's bookkeeping | A reference type: links held directly |
| One large immutable configuration sent to many actors | A copy per receiver; a move to one receiver costs no copy (M11) | The shared immutable type, deferred to VTX-013: one value, shared |

### The move rule
Which programs pass must not depend on how clever an analysis is (ADR-0004, first requirement). The rule follows the syntax tree. At each point of a function there is a set M of the variables that *may have been moved*: locals, and `owned` and `inout` parameters. M holds declarations, not names, so a `let` that shadows adds a declaration that is not in M. Within an expression M only grows, in M12's order. Each construct passes M on as the table says; failing a check is `use-after-move` at the construct.

| Construct | Checked from | M after it | Check |
| --- | --- | --- | --- |
| A use of `v` or of a place rooted at it: a read, a borrow, a move, a store to a part | M | M, with `v` added if moved | `v` is not in M |
| `let v = e`; `v = e` | `e` from M, giving Me | Me without `v` | — |
| `P = e`, P a part of `v` | P's indices, then `e` (M12), giving Me | Me | `v` is not in Me |
| `a && b`, `a \|\| b` | `a` from M, giving Ma; `b` from Ma | what `b` ends with, which includes Ma | — |
| `if c A else B` | `c` from M, giving Mc; each arm from Mc | the union of the arms' end sets, a missing `else` giving Mc; an arm that definitely returns (S5) gives nothing, unless every arm does | — |
| `match s { … }` | `s` from M, giving Ms (a place `s` is borrowed, M7); each arm from Ms | as for `if`, over every arm | — |
| `while c B` | `c` from M, giving Mc; `B` from Mc, giving Mb | Mc | Mb is within M, the set *before the condition*; not made when `B` definitely returns |
| A block | its statements in order | its last statement's set, without the variables the block declares | — |
| `return e` | `e` from M, giving Me | — | no `inout` parameter is in Me |
| `e?` | `e` from M, giving Me, which holds the moves of everything before it in the statement | Me | no `inout` parameter is in Me |

Only a `while` runs code twice, so only it compares two sets; every other construct checks each use against the set where the use stands. The check against the set before the condition makes every later evaluation of it, and every later pass through the body, start from no larger a set than the first: `while consume(a) { }` and `while c && consume(a) { }` are `use-after-move`; `while consume(a) { a = new() }` is accepted, and `a` is moved after the loop. Leaving a block removes what it declared: a variable declared and moved inside a loop body does not reach the comparison, and M5 destroys at the block's end each one that still holds a value. Every `return` and `?` uses every `inout` parameter, so one that may have been moved is assigned again before it; a trap is not an exit (M10). Statements after one that definitely returns are dead (S6) and checked too, from the union of what every arm of that statement ends with, each `return` read as falling through.

Whether a value that *may* have been moved is destroyed at a scope's end is decided at run time, by a flag (M5 is a rule about each execution). The IR's exact check (V3, RFC-0003) accepts at least what this rule accepts.

This rule is a forward analysis over the tree, so it is a data-flow analysis in the ordinary sense, though it uses no constant evaluation and no iteration to a fixed point. ADR-0004 requires rules checkable "without constant evaluation or data-flow analysis"; this RFC asks for that requirement to be amended (RFC-0003, "Amendments") and does not claim the rule conforms to it.

### Why no value can contain itself
This is an argument, not a proof; V1 and V3 (RFC-0003) test it. Every heap block (an array's elements, a value held through an address under RFC-0002 G5, later a string's text) belongs to one value, and every value belongs to one place. So ownership is a forest whose roots are variables, parameters and temporaries. Each operation of RFC-0002 keeps it one:
- construction, `push`, `replace` and an `owned` argument take values that exist: one moved from a whole variable, which is then unusable (M3), or a copy, which is new;
- `P = e` computes `e` first, and if `e` moved P's root, a store to a part of it is `use-after-move` (`a.children = wrap(a)`, M12);
- `push(inout n.children, n)` moves `n` while `n.children` is borrowed `inout`: `overlapping-access` (M6);
- inside a `match` on a place nothing writes an overlapping place, and the names it binds are read-only and can be stored elsewhere only through `copy` (M6, M7);
- a type contains itself only through `Array`, and at its own type arguments (RFC-0002, A7), and a generic body has only these operations on a `T` (G2).

Destroying a root therefore frees its tree, and nothing else needs reclaiming. The argument must be made again for anything that adds a way to hold a value other than one owning place: callbacks with environments (issue #86; an environment could hold the registration that holds it), a reference type (above), globals, a message that names an actor (VTX-013), and unsafe code or FFI.

## Grammar/type/ABI/IR impact

### The baseline mechanism
- **Classes.** Every type is plain, owning or resource, from its parts (RFC-0002, A8).
- **Parameter modes.** Shared, the default: read-only. `inout`: exclusive. `owned`: the callee takes ownership; the caller moves or copies. Results return by value. How each is passed is RFC-0002's "ABI".
- **Destruction** is inserted at scope ends and before assignments; where a variable may or may not have been moved, a run-time flag decides.
- **Bounded stack.** Destroying, copying and comparing a recursive value use stack independent of its depth and allocate nothing, so a long chain of nested arrays cannot overflow or trap when destroyed. Pointer reversal does this (from my knowledge, not checked here); the implementing step chooses its method, and V7 tests it. RFC-0002's A7 keeps the layouts such a walk needs fixed by the value's type.
- **Allocation.** An allocator inside the executable, with no libc or external runtime, as ADR-0005 asks of the generated program; a trap on failure (M9). Its writable state changes `compiler.md`'s bootstrap layout ("no writable segment"): RFC-0003, step 4.
- **New traps.** Out of memory (M9), index out of range (RFC-0002, A3): status 70, own messages, amending section 5.2 and ADR-0005 T2, T3.

### The compiler–runtime contract of issue #83

| Item | Answer | Reason |
| --- | --- | --- |
| Precise root and layout metadata: stack maps, register roots, safepoints | **Changed.** Layout descriptors (size, alignment, owning words, how to destroy and copy) from the start; IR types tell owned pointers from integers, never converted in safe IR: typed pointers, which VTX-031's B2 allows where it forbids addresses as numbers. Maps, register roots, safepoints **deferred**. | Destruction, copying and shared generic code (RFC-0002, G5) need layouts; maps serve a tracing collector or a scheduler preempting at safepoints (VTX-013), and typed IR keeps them producible. |
| Relocation and pinning | **Deferred.** No block moves in the baseline: all are pinned. | A later moving collector must pin what native code sees, or copy it out. |
| Read and write barriers | **Deferred** with any collector. | Nothing traces. |
| Promotion and transfer preserve observable semantics | **Accepted** (M8). | Tested by V2 (RFC-0003). |
| No correctness of safe code depends on allocation strategy | **Accepted** (M8), exhaustion apart (M9). | Nothing observes an address, identity or finalisation time. |
| FFI and unsafe: handles, pinned objects, callbacks, raw pointers | **Deferred** to the FFI RFC, a board task of its own. What this model requires of it: raw pointers only in unsafe code; a native handle is a resource; no borrow outlives a call into or out of native code (M7). | v0.2 has neither (issue #86's table). |
| One coherent user model, no competing policies by default | **Accepted.** | M1 to M12. |

### Target dependence (issue #84)

| What | Target-dependent? | Observable semantics portable? |
| --- | --- | --- |
| Size, alignment, layout of every type | yes | **Taken**: yes, being unobservable (M1, M8) |
| Lengths and indices | no: `i64` everywhere (RFC-0002, A3) | **Taken**: yes. An array a 32-bit target cannot address is the out-of-memory trap (M9); whether a v0.x native target is 32-bit is the owner's (VTX-031's Owner decision 11) |
| Where memory runs out | yes | **Changed**: the trap is portable, its point is not |
| How the allocator gets memory | yes | **Changed**: two platform calls of VTX-031's OS layer, obtain and release memory, defined for Linux by RFC-0003's step 4, taken over by VTX-013; nothing observable depends on them |
| Stack size and frame size | yes: the stack's size and guard are target facts (VTX-031's B0); frames are the compiler's | **Changed**: how exhaustion ends, below |
| Layout and ownership across an FFI or ABI boundary | yes | **Deferred** to the FFI task; not portable by nature |

VTX-031's seven bindings on VTX-012 (its RFC, "What binds VTX-012") hold here, each as that RFC states it. The baseline scans no stack; a tracing collector on WebAssembly would need a shadow stack or the WebAssembly GC proposal (from my knowledge).

## Alternatives

### Five options against PILLARS.md

| Option | 1 Security, correctness | 2 Performance | 3 Developer experience | 4 Reliability, maintainability | 5 Independence |
| --- | --- | --- | --- | --- | --- |
| **A. Ownership alone, value semantics** (baseline) | safe with no collector; race-free by the semantics; deterministic cleanup; complete, no value containing itself | no counts, barriers or pauses; explicit copies | no lifetimes; moves to learn; graphs by indices | an allocator; local structural rules | nothing external |
| A′. First-class references with lifetimes (Rust) | as A, proven at scale (from my knowledge) | as A, fewer copies | annotations; acceptance depends on analysis precision | largest rule set | nothing external |
| B. Counting over shared references (Swift classes, from my knowledge) | cycles leak without weak references or a cycle collector; races need a separate check | a count per copy, atomic across threads | easy | weak references | nothing external |
| C. Conventional tracing collector (Go, Java) | cycles reclaimed; no deterministic cleanup; shared mutable heap allows races | good throughput; pauses, barriers, heap headroom | easiest | largest runtime; hardest to verify | nothing external |
| D. Collector local to each actor (BEAM, from my knowledge) | isolation by heaps; cleanup needs a mechanism | no global pause; copy per message | easy | collector and heap per actor | nothing external |
| E. Hybrid: A now; counted sharing, and D for a later reference type, each on evidence | as A; each addition with its own RFC | as A until measured | as A | grows when measured | nothing external |

Recommended: A as baseline, E as direction. The semantics decide: with M1 to M4, A reclaims everything and B, C, D add runtime without reclaiming more; without them, A is impossible and B leaks cycles.

### The mechanisms of issue #83

| Mechanism | Answer | Reason and evidence |
| --- | --- | --- |
| Unboxed values, escape analysis, scalar replacement | **Accepted** for unboxed values: aggregates are inline unless they hold an array or string, or are larger than RFC-0002 G5's budget. **Deferred**: escape analysis, scalar replacement. | Unboxed is the default under value semantics; optimisation waits for conformance and a measurement (AGENTS.md). |
| Ownership and lifetimes inferred by the compiler | **Changed.** Ownership is the semantics, not an inference over a collected heap; borrows end where the syntax says (M7), so there are no lifetimes. | The issue's aim, no Rust-style annotations, with no analysis whose precision decides acceptance. |
| Regions or arenas | **Deferred** as an allocator strategy (per request or actor), invisible by M8. **Declined** as a user feature in v0.2. | Region-typed references bring lifetimes back; no reference crosses a region anyway. |
| Actor-local precise generational tracing collector | **Deferred**, not rejected: the mechanism for a reference type with identity, which a later RFC would add as a new kind of type. | Under M1 to M4 it has nothing to collect that ownership does not free, so the issue's step 2, "the smallest correct precise tracing baseline", becomes ownership (RFC-0003, Owner decision 3). |
| Incremental or concurrent tracing | **Deferred** with the collector. | Depends on one. |
| Shared immutable storage | **Deferred** to VTX-013 and its own RFC. Direction: an explicit type for transitively immutable values under atomic counts, acyclic as immutable from creation, published by send (release) and receive (acquire). | v0.2 has one thread. |
| Zero-copy ownership transfer | **Accepted** as the meaning of a send (M11): the sender's place is moved-from at compile time, so nothing is invalidated at run time. Heap affiliation: none to change with one process allocator; per-actor heaps would re-affiliate or copy (VTX-013). | M3. |
| Adaptive collector policy | **Deferred** with the collector. | None exists. |
| Explicit deterministic resource scopes | **Accepted, changed in form**: the owner's scope is the resource's (M5), plus an explicit consuming close returning a `Result`. Errors: M10. Cancellation, termination: VTX-013. | A destructor cannot report a failure to close; a close can. |

### What each option allows of issue #48 (VTX-013 decides)

| Option | No unguarded mutable sharing | Messages by transfer | Messages by immutable sharing | One actor's collection pauses no other |
| --- | --- | --- | --- | --- |
| A, E | yes, by M11 | yes, checked at compile time | later, by the shared type above | yes: nothing collects |
| A′ | yes, by exclusive references and a sendability check (Rust's `Send`, from my knowledge) | yes, by moves | yes, atomically counted immutable values (Rust's `Arc`, from my knowledge) | yes: nothing collects |
| B | needs a sendability check (Swift's `Sendable`, from my knowledge) | needs a uniqueness check | yes, atomic counts | yes |
| C | needs a separate check; shared heap | needs a uniqueness check | yes | only if concurrent |
| D | yes, separate heaps | by copy, or uniqueness and a shared area | a counted shared area (BEAM's large binaries, from my knowledge) | yes |

### What the model allows of issue #86 (VTX-032 and the FFI task decide)

| Need | Under this model |
| --- | --- |
| Native handle ownership | A resource: moved, never copied, released by destructor or explicit close. |
| Pinning | Nothing moves in the baseline; a later moving collector must pin what native code sees. |
| Roots held by callbacks | None: registering moves the callback's environment into the registration, a resource whose destruction unregisters; no borrow outlives a call. Environments reopen the cycle argument above. |
| Beside ARC | An Objective-C or Swift object is a resource released by its destructor; an explicit copy retains it. A cycle through both sides leaks: a documented limit. |
| Beside JNI | A local reference lives one native call, like a borrow; a global one is a resource deleted by its destructor. Thread affinity: VTX-013, VTX-032. |

## Safety and failure behavior

### The invariants of issue #83

| Invariant | Answer |
| --- | --- |
| No use-after-free, double free, dangling reference, invalid pointer access or data race in safe code; scope stated; proved or tested; unsafe and FFI apart | **Taken.** Scope: every v0.2 program (no unsafe code or FFI in v0.2), given a correct compiler and runtime, and given RFC-0003's step 3, without whose probes a large frame could step past the stack's guard into the heap. Backed by M3 to M7, M12 and RFC-0003's V1 to V7, not by a proof. Races: one thread in v0.2; then M11 and VTX-013. |
| Actor state isolated; messages transfer or share immutable values | **Taken** as what the model allows (M11); actors **deferred** to VTX-013. |
| Roots in suspended actors, mailboxes, messages, scheduler queues, tasks, callbacks, shared storage | **Changed** to ownership: every value in those places has one owner, which destroys it. The places are VTX-013's. |
| Publication, transfer and cancellation races; termination frees an actor's heap without invalidating shared or transferred values | **Deferred** to VTX-013. The model gives: a transferred value is the receiver's and holds nothing of the sender's. |
| Memory pressure, allocation failure, heap growth, mailbox retention, fairness, overload; no routine global pause | Allocation failure **taken** (M9). No global pause **taken**: nothing collects; destroying a large value takes time in proportion, where the program chooses. Heap growth unlimited in v0.2. Mailboxes, fairness, overload **deferred** to VTX-013. |
| Cleanup order, exceptional exits, cycles, weak references, finalisation, resurrection | Order and exits **taken** (M5, M10). No value contains itself (argued above). Weak references and finalisation **declined**: no identity to refer to weakly; destruction is deterministic. Resurrection prevented: a destructor owns its value and nothing else refers to it. |
| Native and WebAssembly semantics compatible; target limits explicit | **Taken**: "Target dependence". |

How stack exhaustion ends is undefined in v0.1 (ADR-0005 T5); from v0.2's step 3 it stays undefined but never writes outside the stack; detecting it, and making it a trap, is VTX-013's. VTX-031's draft says the same (RFC-0003's shared table).

## Compatibility and migration
v0.1 programs keep their meaning. The ones that become invalid, the invalid ones whose first error changes, and every amendment of accepted text are listed once, in RFC-0003, "Amendments, and the v0.1 programs they affect". v0.1 promises no compatibility (L9; ROADMAP.md). Counted sharing, regions or per-actor heaps later are invisible (M8); a reference type later is an amendment adding a kind of type (above).

## Implementation dependencies
RFC-0002; RFC-0003 lists what each step needs decided first. What belongs to other tasks is RFC-0003's "What this leaves to other tasks", the table shared with VTX-031's draft, kept there only.

## Conformance tests

### Fixtures
Negative, one error each (section 6.2):
- `use-after-move`: straight; after one `if` arm; in a loop body; in a `while` condition (`while consume(a) { }`); in `&&`'s right operand inside a `while` condition (`while c && consume(a) { }`); in `&&`'s right operand elsewhere; in a dead statement; a `return` and a `?` reached with an `inout` parameter moved, also by an argument evaluated before the `?`; `a.children = wrap(a)`;
- `f(a, g(a))`: `overlapping-access` when `f` borrows `a`, `use-after-move` when it takes `a` owned;
- `cannot-move`: from a shared parameter, from a part, from a name a `match` on a place bound;
- `overlapping-access`: `two(inout x, inout x)` with `x: i64`; `f(inout a[i].x, inout a[j].x)`; other overlapping `inout` or `owned` arguments; a write to the matched place inside an arm;
- `immutable-assignment`: `push(inout a, 1)` after `let a`; an `owned` parameter passed `inout`.

Positive: reassignment after a move; moves in both arms, then reassignment; `while consume(a) { a = new() }`, with `a` moved after the loop; a variable declared and moved in a loop body; an `inout` parameter moved and assigned again before every exit; a copy changed independently; `f(x, bump(inout x))` with `x: i64`, and `first(p, bump(inout p))` with a plain struct, each passing the old value; `f(inout a[i].x, inout a[j].y)`; `a[i] = g(inout a)` where `g` empties `a`, trapping as out of range; destruction order (temporaries, a `?` in mid-statement destroying an argument already moved, `owned` parameters after locals, what is left of a matched value) read from V4's record of frees; the out-of-memory trap under `ulimit -v` (a cgroup limit makes the kernel kill the process instead, from my knowledge: not a trap).

### Verification and measurement
V1 to V7, which test this RFC's rules and RFC-0002's, and the measurement protocol P with its gate P8, are stated once, in RFC-0003, "Verification and measurement".

## Open questions
1. Does a planned design (VTX-013 actors, VTX-015 data, VTX-016 UI) need shared mutable identity on its common path? Those designs answer it; a yes brings the reference-type RFC.
2. Does VTX-013 choose per-actor heaps or one process allocator, and preemption at safepoints? The latter brings stack maps without a collector.
3. Writable segment or start-time mapping for the allocator's state: RFC-0003's step 4.

## Owner decision
VTX-012's owner matters are one list, in RFC-0003, "Owner decision"; this RFC's are its items 1 to 5.
