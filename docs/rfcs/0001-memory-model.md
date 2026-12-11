# RFC-0001 — Memory model for v0.2: values, single ownership, deterministic destruction
Status: Proposed
Task: VTX-012
Author: Claude (Claude Code; implementer agent for VTX-012)
Reviewer: none yet. The coordinator names the reviewers; nothing here says a review has happened.
Acceptance: the first row of `.claude/skills/vertex-rfc/SKILL.md`. The owner's matters of VTX-012 are one list, in RFC-0003, "Owner decision".
Number: 0001, provisional; the coordinator assigns numbers at merge (VTX-031's RFC is unnumbered).
Design input, not accepted decisions: issues #83 (memory), #48 (actors; VTX-013), #84 (targets; VTX-031), #86 (mobile; VTX-032).
Companions: RFC-0002 (types), RFC-0003 (v0.2 roadmap, the amendments of accepted text, the owner's list). Syntax is illustrative until specification text fixes it.

## Summary

**Recommendation.** Every type of v0.2 is a *value type*, and safe code has *mutable value semantics*: every variable, parameter, field and element holds a value of its own, and no safe code can observe that two names share storage, obtain an address or identity, or keep a reference past the statement that made it. The mechanism is *single ownership*: each value has one owner, is moved implicitly and copied only explicitly (values made only of `i64` and `Bool` copy implicitly), and is destroyed when its owner ends. References exist only as borrows whose end the syntax fixes: an argument passed shared or `inout`, for one call, and a `match` on a place, for that statement. So there are no lifetimes to write or infer. v0.2 has no reference counting and no tracing collector.

**Reason.** In PILLARS.md's order: it is the one option below that gives memory safety, freedom from data races and deterministic cleanup together, with no collector, no lifetime annotations and nothing that depends on how memory is allocated (pillar 1). Under these semantics no value can contain itself, so ownership alone reclaims everything. It has no per-object counts, barriers or pauses (pillar 2; no number is claimed); its runtime is an allocator and its checks are local rules (pillars 4, 5); users pay with explicit copies and move errors (pillar 3). It is issue #83's "statically provable reclamation first". It keeps the issue's other mechanisms possible later: counted sharing, regions and per-actor heaps as unobservable implementation changes; and, by an amendment that adds a new kind of type with rules of its own, a reference type with identity and, for it, an actor-local tracing collector.

**Strongest argument against.** Value semantics cannot express a shared mutable graph with identity (a UI tree with parent links, an observer list, a cache with several owners) except through indices into a container. If the reactive UI (v0.6) or Vertex Data (v0.5) need such graphs on their common path, Vertex will add a reference type and issue #83's collector after all: the baseline postpones that question, it does not remove it. Also, move errors are a known learning cost of Rust, and as a whole model mutable value semantics is proven mainly in research languages such as Hylo (from my knowledge, not checked here).

**What would change it.** A UI, data or actor workload that needs shared mutable identity on its common path and is unreasonable with indices; or measurements under protocol P showing explicit copies dominate ordinary programs.

## Problem and motivation
v0.1 has `i64`, `Bool` and no heap; section 7 leaves the memory model open; ROADMAP.md puts it in v0.2. This RFC states the semantics (M1 to M12) before any mechanism, chooses the baseline, answers issue #83 item by item and issues #48, #84 and #86 where they touch memory, and defines the measurements and verification a later performance claim needs. It changes nothing v0.1 means. Nothing in it was measured.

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
  - *`return e`, and a `?` that returns*: the returned value is computed and moved out first; then what the statement has made and still holds, last made first; then each scope being left, innermost first;
  - *a `match` on a value that is not a place* holds it as a hidden variable declared before its arms. An arm that binds a payload moves every part of it into the arm's names. What is left, which is nothing owning after such an arm and the whole value after an `else` arm or a variant without payload, is destroyed when the arm ends, after the arm's own variables.

  Within a value, fields go in declaration order and array elements first to last. Only destroying a resource is observable: it runs the destructor. A destructor that traps ends the process there (M10): the rest of that destruction, and every later one, does not happen. v0.2 runs no user code when it destroys (resources come later: RFC-0003, step 8), so no v0.2 destruction can trap.
- **M6 Exclusivity.** Each access to a place is a *read* (a copy of a plain value, at one point), a *shared* borrow (over a span, M7) or a *write*: an `inout` borrow (over a span), a move or an assignment's store (at one point). Two accesses to overlapping places conflict when they happen at once, that is a point inside the other's span or two spans that cross, unless both are shared or one is a read: a compile-time `overlapping-access`. An argument's span runs from where the argument is evaluated to the end of its call, so it covers every later argument of that call and what is nested in them; a `match`'s covers its arms. Overlap is structural: `a` overlaps every `a.f`, every `a[i]` and the names a `match` on `a` binds; `a.f` and `a.g` do not overlap; `a[i]` and `a[j]` do, whatever `i` and `j`. A shared parameter, and a name a `match` on a place binds, is read-only: not assigned, not passed `inout`, not moved from.
- **M7 Borrows, and no dangling.** A borrow is made only by an argument passed shared or `inout`, ending when its call returns (`==` and `!=` on owning values are calls with two shared arguments), and by a `match` on a place of an owning type, ending when the `match` does. A place of a plain type is never borrowed: it is copied where it is read. No borrow can be stored, returned or outlive its statement, and a moved-from place cannot be read (M3), so no safe code reaches a value after its destruction.
- **M8 Allocation is unobservable.** Registers, stack or heap, inline or through an address (RFC-0002, G5), shared or copied, when memory is reused: none of it changes what a program does, except through M9, stack exhaustion (section 5.4) and time.
- **M9 Exhaustion.** When a program needs memory the implementation cannot obtain, it traps: `vertex: trap: out of memory`, status 70, by ADR-0005 T1. So does a size that overflows when it is computed (an array's length times its element's size, RFC-0002 A3; a value's storage, G5). Where it runs out depends on the implementation and target. The system may end the process first (Linux overcommit and the OOM killer, from my knowledge): not a trap, not guaranteed against.
- **M10 Errors and traps.** Propagating an error (RFC-0002, E2) is an ordinary return and destroys what M5 says. A trap ends the process at once and destroys nothing; cleanup that must survive a trap cannot rely on a destructor. Nothing therefore observes a place a trapped activation left moved-from.
- **M11 Isolation.** No value of a value type is reachable from two owners. Actors (VTX-013) can share mutable state only through an explicitly synchronised abstraction a later RFC would define; a message is a value moved or copied into the receiver's ownership.
- **M12 Order of evaluation.** Section 5.1's left-to-right order holds, and each access happens where its place stands in it: a read copies the value there, a move moves it there, a borrow begins there, and a place's index expressions are evaluated and its indices checked there. So `f(x, bump(inout x))` with `x: i64` passes the old `x`, as `x + bump(inout x)` adds the old `x`; with `x` of an owning type passed shared, the borrow covers `bump`'s call and the program is `overlapping-access` (M6). An assignment `P = e` is the exception: it evaluates P's index expressions in source order, then `e`, then checks P's indices against the lengths at that moment, from the root outward, then destroys the old value and stores the new one. A store to a part of a variable that `e` moved is `use-after-move` (`a.next = a`); a store to the whole variable makes it usable again (`a = f(a)`).

```text
let a = Array[i64]()       // a owns an empty array
let b = a                  // moves: a unusable until assigned again
let mut c = copy(b)        // an independent copy
push(inout c, 4)           // c changes in place for this call; b does not
f(inout c, c)              // error: overlapping-access (M6)
let n = len(b) + len(a)    // error: use-after-move, at a (M3)
```

### Value types, and a reference type later
M1, M2 and M11 are rules about value types, and every type v0.2 has is one: `i64`, `Bool`, structs, enums, `Array`, `String`, `Option`, `Result` and their instantiations. They do not promise that Vertex never has a type with identity. A reference type, if a later RFC adds one, is a new kind of type with rules of its own: its identity and equality, how it is shared, whether its values may form cycles, which heap and collector own it (issue #83's actor-local collector would be its mechanism), whether it can be sent between actors, and how it meets RFC-0002's bounds in generic code. That RFC amends this one by adding the kind, not by weakening M1, M2 or M11 for value types. Every claim here that rests on them (no cycles, nothing to trace, cleanup by ownership alone) then holds for value types only, and the amendment says what changes for programs that mix the two. Sharing immutable storage invisibly, under counts, is an implementation change under M8 and needs no identity.

| Workload | In v0.2 | What a later RFC would add |
| --- | --- | --- |
| A UI tree with parent links; an observer list | Elements of an `Array[Node]`, links as `i64` indices; removing a node is the program's bookkeeping | A reference type: links held directly |
| One large immutable configuration sent to many actors | A copy per receiver; a move to one receiver costs no copy (M11) | The shared immutable type, deferred to VTX-013: one value, shared |

### The move rule
Which programs pass must not depend on how clever an analysis is (ADR-0004, first requirement). The rule follows the shape of the syntax tree. Each point has a set of variables that *may have been moved*: locals, and `owned` and `inout` parameters.
- A move adds its variable; an assignment of the whole variable removes it.
- After an `if` or a `match`, the set is the union over the arms that do not definitely return. `&&` and `||` add their right operand's moves.
- A `while` body must end with no variable in its set that was not there at its start, so it is checked once; after the loop the set is that after the condition.
- Using a variable in the set or a part of it, or storing to a part of it, is `use-after-move`.
- Every `return` and every `?` uses every `inout` parameter: one that may have been moved must be assigned again before it, or the program is `use-after-move` at that `return` or `?`. A trap is not an exit (M10).
- Dead statements (S6) are checked too, reading each statement that definitely returns as if it fell through: its moves count, and every arm of an `if` or `match` contributes.

Whether a value that *may* have been moved is destroyed at a scope's end is decided at run time, by a flag: M5 is a rule about each execution. The IR's exact check (V3) accepts at least what this rule accepts.

This rule is a forward analysis over the tree, so it is a data-flow analysis in the ordinary sense, though it uses no constant evaluation and no iteration to a fixed point. ADR-0004 requires rules checkable "without constant evaluation or data-flow analysis"; this RFC asks for that requirement to be amended (RFC-0003, "Amendments") and does not claim the rule conforms to it.

### Why no value can contain itself
This is an argument, not a proof; V1 and V3 test it. Every heap block (an array's elements, a value held through an address under RFC-0002 G5, later a string's text) belongs to one value, and every value belongs to one place. So ownership is a forest whose roots are variables, parameters and temporaries. Each operation of RFC-0002 keeps it one:
- construction, `push`, `replace` and an `owned` argument take values that exist: one moved from a whole variable, which is then unusable (M3), or a copy, which is new;
- `P = e` computes `e` first, and if `e` moved P's root, a store to a part of it is `use-after-move` (`a.next = a`, M12);
- `push(inout n.children, n)` moves `n` while `n.children` is borrowed `inout`: `overlapping-access` (M6);
- inside a `match` on a place nothing writes an overlapping place, and the names it binds are read-only and can be stored elsewhere only through `copy` (M6, M7);
- a type contains itself only through `Array` (RFC-0002, A7), and a generic body has only these operations on a `T` (G2).

Destroying a root therefore frees its tree, and nothing else needs reclaiming. The argument must be made again for anything that adds a way to hold a value other than one owning place: callbacks with environments (issue #86; an environment could hold the registration that holds it), a reference type (above), globals, a message that names an actor (VTX-013), and unsafe code or FFI.

## Grammar/type/ABI/IR impact

### The baseline mechanism
- **Classes.** Every type is plain, owning or resource, from its parts (RFC-0002, A8).
- **Parameter modes.** Shared, the default: read-only. `inout`: exclusive. `owned`: the callee takes ownership; the caller moves or copies. Results return by value. How each is passed is RFC-0002's "ABI".
- **Destruction** is inserted at scope ends and before assignments; where a variable may or may not have been moved, a run-time flag decides.
- **Bounded stack.** Destroying, copying and comparing a recursive value use stack independent of its depth, so a long chain of nested arrays cannot overflow when destroyed; how is the implementing step's choice.
- **Allocation.** An allocator inside the executable, without libc as today; a trap on failure (M9). Its writable state changes `compiler.md`'s bootstrap layout ("no writable segment"): RFC-0003, step 4.
- **New traps.** Out of memory (M9), index out of range (RFC-0002, A3): status 70, own messages, amending section 5.2 and ADR-0005 T2, T3.

### The compiler–runtime contract of issue #83

| Item | Answer | Reason |
| --- | --- | --- |
| Precise root and layout metadata: stack maps, register roots, safepoints | **Changed.** Layout descriptors (size, alignment, owning words, how to destroy and copy) from the start; IR types tell owned pointers from integers, never converted in safe IR. Maps, register roots, safepoints **deferred**. | Destruction, copying and shared generic code (RFC-0002, G5) need layouts; maps serve a tracing collector or a scheduler preempting at safepoints (VTX-013), and typed IR keeps them producible. |
| Relocation and pinning | **Deferred.** No block moves in the baseline: all are pinned. | A later moving collector must pin what native code sees, or copy it out. |
| Read and write barriers | **Deferred** with any collector. | Nothing traces. |
| Promotion and transfer preserve observable semantics | **Accepted** (M8). | Tested by V2. |
| No correctness of safe code depends on allocation strategy | **Accepted** (M8), exhaustion apart (M9). | Nothing observes an address, identity or finalisation time. |
| FFI and unsafe: handles, pinned objects, callbacks, raw pointers | **Deferred** to the FFI RFC, a board task of its own. What this model requires of it: raw pointers only in unsafe code; a native handle is a resource; no borrow outlives a call into or out of native code (M7). | v0.2 has neither (issue #86's table). |
| One coherent user model, no competing policies by default | **Accepted.** | M1 to M12. |

### Target dependence (issue #84)

| What | Target-dependent? | Observable semantics portable? |
| --- | --- | --- |
| Size, alignment, layout of every type | yes | **Taken**: yes, being unobservable (M1, M8) |
| Lengths and indices | no: `i64` everywhere (RFC-0002, A3) | **Taken**: yes. No v0.x native target is 32-bit; `wasm32` decides for itself at v0.7, and M9 allows a target that runs out sooner |
| Where memory runs out | yes | **Changed**: the trap is portable, its point is not |
| How the allocator gets memory (`mmap`, `VirtualAlloc`, WebAssembly `memory.grow`, from my knowledge) | yes | **Changed**: two platform calls of VTX-031's OS layer, obtain and release memory, defined for Linux by RFC-0003's step 4 and taken over by VTX-013; nothing observable depends on them |
| Stack size and frame size | yes: the stack's size and guard are target facts; frames are the compiler's | **Changed**: how exhaustion ends stays undefined (T5), but by RFC-0003's step 3 it never writes outside the stack; making it a trap is VTX-013's |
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
| Actor-local precise generational tracing collector | **Deferred**, not rejected: the mechanism for a reference type with identity, which a later RFC would add as a new kind of type. | Under M1 to M4 it has nothing to collect that ownership does not free. So the issue's step 2, "the smallest correct precise tracing baseline", is changed to ownership, a departure the owner decides (RFC-0003, Owner decision 3). |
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
| Roots held by callbacks | None: registering moves the callback's environment into the registration, a resource whose destruction unregisters. No borrow outlives a call. Callbacks with environments reopen the cycle argument above. |
| Beside ARC | An Objective-C or Swift object is a resource released by its destructor; an explicit copy retains it. A cycle through both sides leaks: a documented limit. |
| Beside JNI | A local reference lives one native call, like a borrow; a global one is a resource deleted by its destructor. Thread affinity: VTX-013, VTX-032. |

## Safety and failure behavior

### The invariants of issue #83

| Invariant | Answer |
| --- | --- |
| No use-after-free, double free, dangling reference, invalid pointer access or data race in safe code; scope stated; proved or tested; unsafe and FFI apart | **Taken.** Scope: every v0.2 program (no unsafe code or FFI in v0.2), given a correct compiler and runtime, and given RFC-0003's step 3, without whose probes a large frame could step past the stack's guard into the heap. Backed by M3 to M7, M12 and V1 to V7, not by a proof. Races: one thread in v0.2; then M11 and VTX-013. |
| Actor state isolated; messages transfer or share immutable values | **Taken** as what the model allows (M11); actors **deferred** to VTX-013. |
| Roots in suspended actors, mailboxes, messages, scheduler queues, tasks, callbacks, shared storage | **Changed** to ownership: every value in those places has one owner, which destroys it. The places are VTX-013's. |
| Publication, transfer and cancellation races; termination frees an actor's heap without invalidating shared or transferred values | **Deferred** to VTX-013. The model gives: a transferred value is the receiver's and holds nothing of the sender's. |
| Memory pressure, allocation failure, heap growth, mailbox retention, fairness, overload; no routine global pause | Allocation failure **taken** (M9). No global pause **taken**: nothing collects; destroying a large value takes time in proportion, where the program chooses. Heap growth unlimited in v0.2. Mailboxes, fairness, overload **deferred** to VTX-013. |
| Cleanup order, exceptional exits, cycles, weak references, finalisation, resurrection | Order and exits **taken** (M5, M10). No value contains itself (argued above). Weak references and finalisation **declined**: no identity to refer to weakly; destruction is deterministic. Resurrection prevented: a destructor owns its value and nothing else refers to it. |
| Native and WebAssembly semantics compatible; target limits explicit | **Taken**: "Target dependence". |

How stack exhaustion ends stays undefined (T5); RFC-0003's step 3 keeps it inside the stack; making it a trap is VTX-013's.

## Compatibility and migration
v0.1 programs keep their meaning. The ones that become invalid, the invalid ones whose first error changes, and every amendment of accepted text are listed once, in RFC-0003, "Amendments, and the v0.1 programs they affect". v0.1 promises no compatibility (L9; ROADMAP.md). Counted sharing, regions or per-actor heaps later are invisible (M8); a reference type later is an amendment adding a kind of type (above).

## Implementation dependencies
RFC-0002; RFC-0003 lists what each step needs decided first. What belongs to other tasks is the next section.

## What this leaves to other tasks
The same table stands in VTX-012's RFC-0001 to RFC-0003 and in VTX-031's target-independence RFC. Every item the two drafts share is either said the same way in both or given to a named task in both. All of it is proposed.

| Matter | Where it stands |
| --- | --- |
| What runtime code asks of the platform | Same in both: the IR carries no system call (VTX-031, B2). Runtime routines may be written as IR; what they ask of the platform is a platform-call operation the OS layer provides (B4): a system call on Linux, an import elsewhere. |
| Stack probes | Same in both: on every target before a heap exists, as v0.2's step 3, before the heap's step 4 (RFC-0003). |
| Stack-overflow detection, and the check that makes exhaustion a trap | VTX-013 (ADR-0005 T5). |
| The calling convention for aggregates | Stated by RFC-0002 ("ABI"): by address, a result through a hidden address, with the platform C convention placing every scalar and address, so that VTX-031's B3 (internal convention equal to the platform's) holds. Aggregates at an external boundary: the FFI task. |
| Allocation and running out of memory | RFC-0003's step 4 defines two platform calls, obtain and release memory, for the Linux OS layer (B4); VTX-013's platform interface takes them over and keeps their meaning. Running out is RFC-0001's M9 trap on every target. |
| A trap inside a library, or inside one actor | VTX-013: end the process, as in v0.1, or less. If less, no place a trapped activation may have left moved-from stays reachable. |
| Atomics and the memory-ordering model | VTX-013, on an abstract model (VTX-031's binding 6 on VTX-012). |
| Threads | v0.2 programs have one thread. VTX-013's scheduler has a single-thread mode for targets without threads and is not limited to it (issue #48). |
| FFI: C-compatible types, `Bool` at a C boundary, pinning, callbacks, handles, raw pointers, unsafe code | A board task of its own for an FFI RFC, which the coordinator creates. Neither draft decides it. |
| 32-bit targets | No v0.x native target is 32-bit. `wasm32` decides for itself at v0.7; lengths and indices are `i64` there too (RFC-0002). |
| Order of VTX-031's R0 to R4 and v0.2's steps | R0 and R1 before step 1. R2 to R4 are not ordered against steps 1 to 3, and come before any second target. Open, the coordinator's: whether R2 and R4 also come before step 4, so that the heap's platform calls and writable data are written into the OS layer and the sections they create rather than moved there later (recommended: yes). |
| RFC numbers | 0001 to 0003 for VTX-012; VTX-031's is unnumbered. The coordinator assigns numbers at merge. |
| VTX-013's board entry | Gains stack-overflow detection, the library trap and atomics, by a board change of the coordinator's. |

## Conformance tests

### Fixtures
Negative, one error each (section 6.2): use after move (straight, after one `if` arm, in a loop body, in `&&`'s right operand, in a dead statement); a `return` and a `?` reached with an `inout` parameter moved; `f(a, g(a))` (`overlapping-access` when `f` borrows `a`, `use-after-move` when it takes `a` owned); a move from a shared parameter, from a part and from a name a `match` on a place bound (`cannot-move`); overlapping `inout` or `owned` arguments; a write to the matched place inside an arm; `a.next = a`. Positive: reassignment after a move; moves in both arms, then reassignment; an `inout` parameter moved and assigned again before every exit; a copy changed independently; `f(x, bump(inout x))` with `x: i64` passing the old `x`; `a[i] = g(inout a)` where `g` empties `a`, trapping as out of range; destruction order (temporaries, a `?` in mid-statement, `owned` parameters after locals, what is left of a matched value) read from V4's record of frees; the out-of-memory trap under `ulimit -v` (a cgroup limit makes the kernel kill the process instead: not a trap).

### Verification
- **V1 Heap model.** The reference interpreters (`compiler/ir/lower/`) gain a heap with an identity and state per block: using or freeing a freed block is a compiler fault, a block live at the end a leak.
- **V2 Differential.** The random program generators gain aggregates and heap values; every finished run agrees across syntax-tree reference, IR interpreter and executable, in outcome and allocation balance.
- **V3 IR ownership rule.** The verifier checks, independently of the checker, that on every path each owned value is moved, returned or destroyed exactly once, reusing the exact initialisation check (VTX-019).
- **V4 Debug runtime.** An allocator mode that counts, poisons freed memory, detects double frees, records the order of frees, reports leaks at exit, and can fail the n-th allocation, so the out-of-memory trap is injected at every allocation of a run; conformance runs in both modes. Sanitizers do not apply to code no C compiler built.
- **V5 Mutations** (`orchestration/mutate.py`): dropping or doubling a destruction, or skipping a bounds check, an overlap check, a moved-set update or the `inout` exit check, each fails a test.
- **V6 Second computation.** A prober agent writes the move and overlap rules from the specification and compares on generated programs (GOVERNANCE.md).
- **V7 Depth and size.** Destroying, copying and comparing the deepest and largest values on a small stack; time and peak memory at three sizes a factor of four apart.
- Lifecycle tests with actors, mailboxes and cancellation are VTX-013's.

### Measurement protocol P, before any performance claim
- **P1 Environment** recorded: CPU, kernel, governor, compiler commit, rustc, exact versions and flags of every language compared; runs through `orchestration/capped`.
- **P2 Workloads** in the repository, source in each language, same algorithm and checked output: allocation-heavy trees, array growth, strings built and copied, a large value destroyed, graphs with cycles and high survival expressed by indices, large buffers, memory pressure under `ulimit -v`.
- **P3 Metrics**: wall and CPU time, peak resident memory, live-set size, allocations and bytes, allocation throughput, heap overhead over live bytes, fragmentation, growth over long runs, longest single destruction, executable size, compile time and compiler memory.
- **P4 Repetition**: 3 warm-up and 30 measured runs at least; median, 5th and 95th percentiles, minimum, maximum; latency percentiles with their sample count (under 1,000 samples a 99.9th percentile is the maximum).
- **P5 Sizes**: three, a factor of four apart. **P6 Record**: commands verbatim, raw data under `docs/handoffs/evidence/`, a subset rerun by a reviewer.
- **P7 Claims**: only comparisons naming workload, machine and numbers. Rust and C compare with ownership, Swift with counted sharing; Go, Java with ZGC and Elixir/OTP once a collector or actors exist. No claim of zero pauses, real time or superiority.
- **P8 Gate.** No claim for multicore or actor performance, and no decision for or against counted sharing, a collector or shared immutable storage, before these are measured under P1 to P7: one large immutable payload sent to many actors, by deep copy, unique transfer and shared immutable storage, with p50, p95 and p99 latency and each transfer's cost; one graph with parent links, by indices and by a prototype of any proposed reference type. Issue #83's other actor measurements (idle footprint, spawn and termination, cancellation, mailboxes, multicore scaling, other actors' latency while one collects) are VTX-013's, under the same gate.

## Open questions
1. Does a planned design (VTX-013 actors, VTX-015 data, VTX-016 UI) need shared mutable identity on its common path? Those designs answer it; a yes brings the reference-type RFC.
2. Does VTX-013 choose per-actor heaps or one process allocator, and preemption at safepoints? The latter brings stack maps without a collector.
3. Writable segment or start-time mapping for the allocator's state: RFC-0003's step 4.

## Owner decision
VTX-012's owner matters are one list, in RFC-0003, "Owner decision"; this RFC's are its items 1 to 5.
