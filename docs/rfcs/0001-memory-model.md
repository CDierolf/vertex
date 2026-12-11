# RFC-0001 — Memory model for v0.2: values, single ownership, deterministic destruction
Status: Proposed
Task: VTX-012
Author: Claude (Claude Code; implementer agent for VTX-012)
Reviewer: none yet; a Claude reviewer agent (a same-vendor agent review, not an independent one) and ChatGPT are to review it.
Acceptance: the first row of `.claude/skills/vertex-rfc/SKILL.md`; "Owner decision" is the owner's.
Number: provisional (VTX-031 drafts an RFC in parallel).
Design input, not accepted decisions: issues #83 (memory), #48 (actors; VTX-013), #84 (targets; VTX-031), #86 (mobile; VTX-032).
Companions: RFC-0002 (types), RFC-0003 (v0.2 roadmap). Syntax is illustrative until specification text fixes it.

## Summary

**Recommendation.** Safe Vertex code has *mutable value semantics*: every variable, parameter, field and element holds a value of its own, and no safe code can observe that two names share storage, obtain an address or identity, or keep a reference past the end of one call. The v0.2 mechanism is *single ownership*: each value has one owner, is moved implicitly and copied only explicitly (values made only of `i64` and `Bool` still copy implicitly), and is destroyed when its owner ends. References exist only as two parameter modes, a shared read and an exclusive `inout`, so there are no lifetimes to write or infer. v0.2 has no reference counting and no tracing collector.

**Reason.** In PILLARS.md's order: it is the one option below that gives memory safety, freedom from data races and deterministic cleanup together, with no collector, no lifetime annotations and nothing that depends on how memory is allocated (pillar 1). Under these semantics no heap structure can contain a cycle, so ownership alone reclaims everything. It has no per-object counts, barriers or pauses (pillar 2; no number is claimed); its runtime is an allocator and its checks are local rules (pillars 4, 5); users pay with explicit copies and move errors (pillar 3). It is issue #83's "statically provable reclamation first", and keeps the issue's other mechanisms open: counted sharing, regions and per-actor heaps as unobservable implementation changes, and an actor-local tracing collector for a reference type with identity, if an RFC ever adds one.

**Strongest argument against.** Value semantics cannot express a shared mutable graph with identity (a UI tree with parent links, an observer list, a cache with several owners) except through indices into a container. If the reactive UI (v0.6) or Vertex Data (v0.5) need such graphs on their common path, Vertex will add a reference type and issue #83's collector after all: the baseline postpones that question, it does not remove it. Also, move errors are a known learning cost of Rust, and as a whole model mutable value semantics is proven mainly in research languages such as Hylo (from my knowledge, not checked here).

**What would change it.** A UI, data or actor workload that needs shared mutable identity on its common path and is unreasonable with indices; or measurements under protocol P showing explicit copies dominate ordinary programs.

## Problem and motivation
v0.1 has `i64`, `Bool` and no heap; section 7 leaves the memory model open; ROADMAP.md puts it in v0.2. This RFC states the semantics (M1 to M11) before any mechanism, chooses the baseline, answers issue #83 item by item and issues #48, #84 and #86 where they touch memory, and defines the measurements and verification a later performance claim needs. It changes nothing v0.1 means. Nothing in it was measured.

## Proposed semantics and examples

### Observable semantics
What a program can observe, and nothing about how memory is managed.

- **M1 Values.** Every variable, parameter, field and element holds a value; an aggregate's value is made of its parts' values. No safe operation yields an address, compares locations, or tells a copy from its original.
- **M2 Independence.** Two names never share storage observably: after `let b = copy(a)`, a change to `b` is not seen through `a`, nor the reverse. A function changes a value it does not own only through an `inout` parameter, which reaches the caller's place for that one call.
- **M3 Ownership.** Each value has one owner at a time: a variable, a temporary or a part of another value (later a message or mailbox, VTX-013). Using a value of an *owning* type where a value is consumed (a `let`, an assignment, an `owned` argument, a return, a part of a new aggregate) moves it; the place it came from cannot be used until assigned again, or it is a compile-time `use-after-move` under the structural rule below. In v0.2 only a whole variable is moved from; a part of a value is copied or replaced (RFC-0002, A3).
- **M4 Copy.** Types made only of `i64`, `Bool` and aggregates of them are *plain* and copy implicitly. Other value types are *owning* and copy only by `copy(e)`, which makes an independent value. *Resource* types (files, sockets, native handles; they come with I/O) never copy.
- **M5 Destruction.** A value is destroyed exactly once: when its owner's scope ends with the owner still holding it, when its place is assigned (after the new value is computed), or when the value containing it is destroyed. A temporary goes at the end of its statement. Locals go in reverse order of declaration, after a `return`'s value is computed; fields in declaration order; array elements first to last. Only destroying a resource is observable: it runs the destructor.
- **M6 Exclusivity.** In one call, a place passed `inout` or moved into an `owned` parameter overlaps no other argument that is a place, except one of a type known to be plain, which is copied before the call. Overlap is structural: `a` overlaps every `a.f` and `a[i]`; `a.f` and `a.g` do not; `a[i]` and `a[j]` do, whatever `i` and `j`. Otherwise a compile-time `overlapping-access`. A shared parameter is read-only and cannot be moved from; storing or returning it needs `copy`.
- **M7 No dangling.** No safe code reaches a value after its destruction: a borrow ends when its call returns, and a moved-from place cannot be read (M2 to M6).
- **M8 Allocation is unobservable.** Registers, stack or heap, shared or copied, when memory is reused: none of it changes what a program does, except through M9 and time.
- **M9 Exhaustion.** When a program needs memory the implementation cannot obtain, it traps: `vertex: trap: out of memory`, status 70, by ADR-0005 T1. Where it runs out depends on the implementation and target. The system may end the process first (Linux overcommit and the OOM killer, from my knowledge): not a trap, not guaranteed against.
- **M10 Errors and traps.** Propagating an error (RFC-0002, E2) is an ordinary return and destroys what M5 says. A trap ends the process at once and destroys nothing; cleanup that must survive a trap cannot rely on a destructor.
- **M11 Isolation.** No value is reachable from two owners. Actors (VTX-013) can share mutable state only through an explicitly synchronised abstraction a later RFC would define; a message is a value moved or copied into the receiver's ownership.

```text
let a = Array[i64]()       // a owns an empty array
let b = a                  // moves: a unusable until assigned again
let mut c = copy(b)        // an independent copy
push(inout c, 4)           // c changes in place for this call; b does not
f(inout c, c)              // error: overlapping-access (M6)
let n = len(b) + len(a)    // error: use-after-move, at a (M3)
```

### No cycle can form
A value is built from values that exist before it, and no operation makes a value contain itself: assignment and `inout` replace part of a value held by one place with a value moved out of its old place or newly copied; `a.next = a` moves `a` before `a.next` is reached, a use after move. So a value's heap blocks form a tree that destroying the owner frees; blocks shared under counts later would form an acyclic graph, which counts reclaim too. An argument, not a proof; V1 and V3 test it.

### The move rule is structural
Which programs pass must not depend on an analysis's precision (ADR-0004, "Requirements"). The rule is one pass over the syntax tree, like definite return (S5). Each point has a set of variables that *may have been moved*. After an `if` it is the union of the sets of the arms that do not definitely return; `&&` and `||` add their right operand's moves. A `while` body must end with no variable in its set that was not in it at the loop's start, so it is checked once; after the loop the set is that after the condition. Using a variable in the set is `use-after-move`; assigning removes it. A place argument is used when the call begins, after all arguments are evaluated, so `f(a, g(a))` with `g` taking `a` owned is a use after move. Whether a value that *may* have been moved is destroyed at scope end is decided at run time: M5 is a rule about each execution. The IR's exact check (V3) accepts at least what this rule accepts.

## Grammar/type/ABI/IR impact

### The baseline mechanism
- **Classes.** Every type is plain, owning or resource, from its parts (RFC-0002, A8).
- **Parameter modes.** Shared, the default: read-only, passed however the implementation likes. `inout`: exclusive, by address. `owned`: the callee takes ownership; the caller moves or copies. Results return by value.
- **Destruction** is inserted at scope ends and before assignments; where a variable may or may not have been moved, a run-time flag decides.
- **Bounded stack.** Destroying, copying and comparing a recursive value use stack independent of its depth, so a long chain of nested arrays cannot overflow when destroyed; how is the implementing step's choice.
- **Allocation.** An allocator inside the executable, without libc as today; a trap on failure (M9). Its writable state changes compiler.md's bootstrap layout ("no writable segment"): RFC-0003, step 3.
- **New traps.** Out of memory (M9), index out of range (RFC-0002, A3): status 70, own messages, amending section 5.2 and ADR-0005 T2, T3.

### The compiler–runtime contract of issue #83

| Item | Answer | Reason |
| --- | --- | --- |
| Precise root and layout metadata: stack maps, register roots, safepoints | **Changed.** Layout descriptors (size, alignment, owning words, how to destroy and copy) from the start; IR types tell owned pointers from integers, never converted in safe IR. Maps, register roots, safepoints **deferred**. | Destruction and copying need layouts; maps serve a tracing collector or a scheduler preempting at safepoints (VTX-013), and typed IR keeps them producible. |
| Relocation and pinning | **Deferred.** No block moves in the baseline: all are pinned. | A later moving collector must pin what native code sees, or copy it out. |
| Read and write barriers | **Deferred** with any collector. | Nothing traces. |
| Promotion and transfer preserve observable semantics | **Accepted** (M8). | Tested by V2. |
| No correctness of safe code depends on allocation strategy | **Accepted** (M8), exhaustion apart (M9). | Nothing observes an address, identity or finalisation time. |
| FFI and unsafe: handles, pinned objects, callbacks, raw pointers | **Deferred** to an FFI RFC with VTX-031 and VTX-032. Fixed now: raw pointers only in unsafe code; a native handle is a resource; no borrow outlives a call into or out of native code. | v0.2 has neither (issue #86's table). |
| One coherent user model, no competing policies by default | **Accepted.** | M1 to M11. |

### Target dependence (issue #84)

| What | Target-dependent? | Observable semantics portable? |
| --- | --- | --- |
| Size, alignment, layout of every type | yes | **Taken**: yes, being unobservable (M1, M8) |
| Lengths and indices | no: `i64` everywhere (RFC-0002, A3) | **Taken**: yes; a 32-bit target runs out sooner, which M9 allows |
| Where memory runs out | yes | **Changed**: the trap is portable, its point is not |
| How the allocator gets memory (`mmap`, `VirtualAlloc`, WebAssembly `memory.grow`) | yes, behind a runtime interface | **Deferred** to VTX-031 and VTX-013; nothing observable depends on it |
| Layout and ownership across an FFI or ABI boundary | yes | **Deferred** to the FFI RFC; not portable by nature |

The baseline scans no stack on any target; a tracing collector on WebAssembly, whose code cannot inspect its own stack, needs a shadow stack or the WebAssembly GC proposal (from my knowledge).

## Alternatives

### Five options against PILLARS.md

| Option | 1 Security, correctness | 2 Performance | 3 Developer experience | 4 Reliability, maintainability | 5 Independence |
| --- | --- | --- | --- | --- | --- |
| **A. Ownership alone, value semantics** (baseline) | safe with no collector; race-free by the semantics; deterministic cleanup; complete, being acyclic | no counts, barriers or pauses; explicit copies | no lifetimes; moves to learn; graphs by indices | an allocator; local structural rules | nothing external |
| A′. First-class references with lifetimes (Rust) | as A, proven at scale (from my knowledge) | as A, fewer copies | annotations; acceptance depends on analysis precision | largest rule set | nothing external |
| B. Counting over shared references (Swift classes, from my knowledge) | cycles leak without weak references or a cycle collector; races need a separate check | a count per copy, atomic across threads | easy | weak references | nothing external |
| C. Conventional tracing collector (Go, Java) | cycles reclaimed; no deterministic cleanup; shared mutable heap allows races | good throughput; pauses, barriers, heap headroom | easiest | largest runtime; hardest to verify | nothing external |
| D. Collector local to each actor (BEAM, from my knowledge) | isolation by heaps; cleanup needs a mechanism | no global pause; copy per message | easy | collector and heap per actor | nothing external |
| E. Hybrid: A now; counted sharing, and D for a later reference type, each on evidence | as A; each addition with its own RFC | as A until measured | as A | grows when measured | nothing external |

Recommended: A as baseline, E as direction. The semantics decide: with M1 to M4, A reclaims everything and B, C, D add runtime without reclaiming more; without them, A is impossible and B leaks cycles.

### The mechanisms of issue #83

| Mechanism | Answer | Reason and evidence |
| --- | --- | --- |
| Unboxed values, escape analysis, scalar replacement | **Accepted** for unboxed values: aggregates are inline unless they hold an array or string. **Deferred**: escape analysis, scalar replacement. | Unboxed is the default under value semantics; optimisation waits for conformance and a measurement (AGENTS.md). |
| Ownership and lifetimes inferred by the compiler | **Changed.** Ownership is the semantics, not an inference over a collected heap; references are second-class, so there are no lifetimes. | The issue's aim, no Rust-style annotations, with no analysis whose precision decides acceptance. |
| Regions or arenas | **Deferred** as an allocator strategy (per request or actor), invisible by M8. **Declined** as a user feature in v0.2. | Region-typed references bring lifetimes back; no reference crosses a region anyway. |
| Actor-local precise generational tracing collector | **Deferred**, not rejected: the mechanism for a reference type with identity, if an RFC adds one; its design is that RFC's. | Under M1 to M4 it has nothing to collect that ownership does not free. So the issue's step 2, "the smallest correct precise tracing baseline", is changed to ownership: mechanics "based on evidence, not novelty". |
| Incremental or concurrent tracing | **Deferred** with the collector. | Depends on one. |
| Shared immutable storage | **Deferred** to VTX-013 and its own RFC. Direction: an explicit type for transitively immutable values under atomic counts, acyclic as immutable from creation, published by send (release) and receive (acquire). | v0.2 has one thread. |
| Zero-copy ownership transfer | **Accepted** as the meaning of a send (M11): the sender's place is moved-from at compile time, so nothing is invalidated at run time. Heap affiliation: none to change with one process allocator; per-actor heaps would re-affiliate or copy (VTX-013). | M3. |
| Adaptive collector policy | **Deferred** with the collector. | None exists. |
| Explicit deterministic resource scopes | **Accepted, changed in form**: the owner's scope is the resource's (M5), plus an explicit consuming close returning a `Result`. Errors: M10. Cancellation, termination: VTX-013. | A destructor cannot report a failure to close; a close can. |

### What each option allows of issue #48 (VTX-013 decides)

| Option | No unguarded mutable sharing | Messages by transfer | Messages by immutable sharing | One actor's collection pauses no other |
| --- | --- | --- | --- | --- |
| A, E | yes, by M11 | yes, checked at compile time | later, by the shared type above | yes: nothing collects |
| B | needs a sendability check (Swift's `Sendable`, from my knowledge) | needs a uniqueness check | yes, atomic counts | yes |
| C | needs a separate check; shared heap | needs a uniqueness check | yes | only if concurrent |
| D | yes, separate heaps | by copy, or uniqueness and a shared area | a counted shared area (BEAM's large binaries, from my knowledge) | yes |

### What the model allows of issue #86 (VTX-032 and the FFI RFC decide)

| Need | Under this model |
| --- | --- |
| Native handle ownership | A resource: moved, never copied, released by destructor or explicit close. |
| Pinning | Nothing moves in the baseline; a later moving collector must pin what native code sees. |
| Roots held by callbacks | None: registering moves the callback's environment into the registration, a resource whose destruction unregisters. No borrow outlives a call. |
| Beside ARC | An Objective-C or Swift object is a resource released by its destructor; an explicit copy retains it. A cycle through both sides leaks: a documented limit. |
| Beside JNI | A local reference lives one native call, like a borrow; a global one is a resource deleted by its destructor. Thread affinity: VTX-013, VTX-032. |

## Safety and failure behavior

### The invariants of issue #83

| Invariant | Answer |
| --- | --- |
| No use-after-free, double free, dangling reference, invalid pointer access or data race in safe code; scope stated; proved or tested; unsafe and FFI apart | **Taken.** Scope: every v0.2 program (no unsafe code or FFI in v0.2), given a correct compiler and runtime; backed by M3 to M7 and V1 to V7, not by a proof. Races: one thread in v0.2; then M11 and VTX-013. |
| Actor state isolated; messages transfer or share immutable values | **Taken** as what the model allows (M11); actors **deferred** to VTX-013. |
| Roots in suspended actors, mailboxes, messages, scheduler queues, tasks, callbacks, shared storage | **Changed** to ownership: every value in those places has one owner, which destroys it. The places are VTX-013's. |
| Publication, transfer and cancellation races; termination frees an actor's heap without invalidating shared or transferred values | **Deferred** to VTX-013. The model gives: a transferred value is the receiver's and holds nothing of the sender's. |
| Memory pressure, allocation failure, heap growth, mailbox retention, fairness, overload; no routine global pause | Allocation failure **taken** (M9). No global pause **taken**: nothing collects; destroying a large value takes time in proportion, where the program chooses. Heap growth unlimited in v0.2. Mailboxes, fairness, overload **deferred** to VTX-013. |
| Cleanup order, exceptional exits, cycles, weak references, finalisation, resurrection | Order and exits **taken** (M5, M10). Cycles cannot form. Weak references and finalisation **declined**: no identity to refer to weakly; destruction is deterministic. Resurrection prevented: a destructor owns its value and nothing else refers to it. |
| Native and WebAssembly semantics compatible; target limits explicit | **Taken**: "Target dependence". |

Stack exhaustion stays undefined (T5); a guaranteed stack check remains VTX-013's.

## Compatibility and migration
v0.1 programs keep their meaning, except those using a word v0.2 reserves (RFC-0002) as a name; v0.1 promises no compatibility (L9; ROADMAP.md). Counted sharing, regions or per-actor heaps later are invisible (M8); a reference type later is an addition with its own RFC, bringing option D.

## Implementation dependencies
RFC-0002; RFC-0003 lists what each step needs decided first. Not this RFC's: actor heaps, safepoints, cancellation, trap scope (VTX-013); runtime interfaces, tiers (VTX-031); FFI (with VTX-031, VTX-032).

## Conformance tests

### Fixtures
Negative, one error each (section 6.2): use after move (straight, after one `if` arm, in a loop body, in `&&`'s right operand, `f(a, g(a))`); a move from a shared parameter; overlapping `inout` or `owned` arguments; `a.next = a`. Positive: reassignment after a move; moves in both arms, then reassignment; a copy changed independently; the out-of-memory trap under `ulimit -v` (a cgroup limit makes the kernel kill the process instead: not a trap).

### Verification
- **V1 Heap model.** The reference interpreters (`compiler/ir/lower/`) gain a heap with an identity and state per block: using or freeing a freed block is a compiler fault, a block live at the end a leak.
- **V2 Differential.** The random program generators gain aggregates and heap values; every finished run agrees across syntax-tree reference, IR interpreter and executable, in outcome and allocation balance.
- **V3 IR ownership rule.** The verifier checks, independently of the checker, that on every path each owned value is moved, returned or destroyed exactly once, reusing the exact initialisation check (VTX-019).
- **V4 Debug runtime.** An allocator mode that counts, poisons freed memory, detects double frees, reports leaks at exit, and can fail the n-th allocation, so the out-of-memory trap is injected at every allocation of a run; conformance runs in both modes. Sanitizers do not apply to code no C compiler built.
- **V5 Mutations** (`orchestration/mutate.py`): dropping or doubling a destruction, or skipping a bounds check, an overlap check or a moved-set update, each fails a test.
- **V6 Second computation.** A prober agent writes the move and overlap rules from the specification and compares on generated programs (GOVERNANCE.md).
- **V7 Depth and size.** Destroying, copying and comparing the deepest and largest values on a small stack; time and peak memory at three sizes a factor of four apart.
- Lifecycle tests with actors, mailboxes and cancellation are VTX-013's.

### Measurement protocol P, before any performance claim
- **P1 Environment** recorded: CPU, kernel, governor, compiler commit, rustc, exact versions and flags of every language compared; runs through `orchestration/capped`.
- **P2 Workloads** in the repository, source in each language, same algorithm and checked output: allocation-heavy trees, array growth, strings built and copied, a large value destroyed; messaging, spawning and overload once VTX-013 brings actors.
- **P3 Metrics**: wall and CPU time, peak resident memory, allocations and bytes, heap overhead over live bytes, growth over long runs, longest single destruction, executable size, compile time and compiler memory.
- **P4 Repetition**: 3 warm-up and 30 measured runs at least; median, 5th and 95th percentiles, minimum, maximum; latency percentiles with their sample count (under 1,000 samples a 99.9th percentile is the maximum).
- **P5 Sizes**: three, a factor of four apart. **P6 Record**: commands verbatim, raw data under `docs/handoffs/evidence/`, a subset rerun by a reviewer.
- **P7 Claims**: only comparisons naming workload, machine and numbers. Rust and C compare with ownership, Swift with counted sharing; Go, Java with ZGC and Elixir/OTP once a collector or actors exist. No claim of zero pauses, real time or superiority.

## Open questions
1. Does a planned design (VTX-013 actors, VTX-015 data, VTX-016 UI) need shared mutable identity on its common path? Those designs answer it.
2. Does VTX-013 choose per-actor heaps or one process allocator, and preemption at safepoints? The latter brings stack maps without a collector.
3. Does a trap end the process or only an actor (VTX-013)? M10 assumes the process, as in v0.1.
4. Which target tiers will VTX-031 propose; is a 32-bit target among them?
5. Writable segment or start-time mapping for the allocator's state: RFC-0003's step 3.
6. Issue #83 asks for review "independent-of-author". The project's rule stands: a reviewer agent that did not write the change, a same-vendor review never called independent; whether the owner meant an outside reviewer is unsaid.

## Owner decision
1. Adopt mutable value semantics (M1 to M11) as Vertex's observable memory model: recommended, yes.
2. Adopt single ownership with implicit moves, explicit copies and second-class references as the v0.2 baseline, with no reference counting and no tracing collector in v0.2: recommended, yes.
3. Defer a reference type with identity, and with it issue #83's actor-local collector, until a later design shows the need with evidence: recommended, yes.
4. Make running out of memory a trap with status 70 and a message of its own: recommended, yes.
