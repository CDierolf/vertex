# Engineering handoff

Task ID: VTX-012
Primary: Claude (implementer agent)
Reviewer: none yet. The coordinator names the reviewers. This record does not say any review has happened.
Branch: `docs/VTX-012-memory-type-rfcs`
Base SHA: `5f8702b`
Head SHA: the commit that adds this file, whose SHA the implementer reports to the coordinator (a file cannot name the commit that holds it). The draft before it is `55116ac`.
Status: Proposed. A design draft, written before its board dependencies (VTX-011, VTX-027) are done, as the coordinator directed; the board's order is unchanged by it. This revision answers the specification guardian agent's report on `55116ac` and ChatGPT's early findings on pull request #93, and is made consistent with VTX-031's draft (pull request #92), revised by the same writer at the same time.

## Scope and acceptance criteria
A design task: three RFCs, no code. The acceptance text of VTX-012 in `orchestration/tasks/board.json`, clause by clause:

| Clause | Where it is answered |
| --- | --- |
| Evaluate ownership, GC and reference counting | RFC-0001, "Five options against PILLARS.md" (A, A′, B to E) |
| Evaluate errors, generics and aggregates | RFC-0002, "Summary" and "Alternatives" |
| An approved roadmap for v0.2 | RFC-0003, proposed; approving it is the owner's (RFC-0003, Owner decision 9) |
| What each option allows of issue #48 for VTX-013 | RFC-0001, "What each option allows of issue #48", A′ included |
| Waits for VTX-027 | Not met: written in parallel, as the coordinator directed; nothing can be accepted before the board's dependencies are done unless the owner decides otherwise |
| Each of issue #83's mechanisms: accepted, changed, deferred or rejected, with reason and evidence | RFC-0001, "The mechanisms of issue #83" (nine rows). The evidence is the semantics and other languages' known behaviour, marked "from my knowledge"; nothing was measured |
| The compiler–runtime contract after the issue's table | RFC-0001, "The compiler–runtime contract of issue #83" (seven rows) |
| Compare ownership alone, counting, tracing, actor-local collection and hybrids against PILLARS.md | RFC-0001, "Five options against PILLARS.md" |
| Observable semantics before any mechanism and any performance claim | RFC-0001, "Observable semantics" (M1 to M12), before "The baseline mechanism"; no performance claim is made |
| Each safety and concurrency invariant: taken, changed, declined or deferred | RFC-0001, "The invariants of issue #83" (seven rows, one per bullet of the issue) |
| Choose the baseline, record what is deferred | RFC-0001, "Summary" and the mechanisms table |
| Reproducible measurements and verification | RFC-0001, V1 to V7 and P1 to P8. P2, P3 and P8 now carry every measurement the issue lists, the actor ones given to VTX-013 under P8's gate |
| "Independent-of-author" review | RFC-0003, Owner decision 12 |
| Coordinated with issue #48 in VTX-013 | RFC-0001's #48 table; "What this leaves to other tasks" in each RFC |
| Changes neither v0.1's scope nor any dependency | RFC-0001, "Problem and motivation"; RFC-0003, "Amendments" (every change is v0.2's, by a step) |
| Issue #84: what depends on the target, and whether the semantics stay portable | RFC-0001 and RFC-0002, "Target dependence", now with stack and frame size |
| Issue #86: native handles, pinning, callback roots, ARC and JNI | RFC-0001, "What the model allows of issue #86" |

## Specification and ADR references
`docs/specification/language-v0.1.md` sections 1 to 7; ADR-0002 (D1, D4), ADR-0004 (S1 to S8 and "Requirements"), ADR-0005 (T1 to T5), ADR-0006 (O5, O8), ADR-0008 (N1 to N5), ADR-0009 (Z1 to Z5); `docs/architecture/compiler.md`; `PROJECT.md`; `ROADMAP.md`; `PILLARS.md`. Issues #83, #48, #84 and #86, read from the coordinator's copies; they are design input. VTX-031's draft at `742d70a` and its revision made with this one.

## Implementation and files changed
- `docs/rfcs/0001-memory-model.md` (36,857 bytes): the memory model. It is over the 30 KB guide because it now carries the rules the guardian's blocking points asked for, each as a rule: destruction order (M5), the conflict rule and borrows (M6, M7), the order of evaluation (M12), the move rule's exits and dead statements, the argument that no value contains itself, the scope of M1, M2 and M11, and the table shared with VTX-031. Text was cut where it could be; the tables that answer the acceptance clause by clause were kept.
- `docs/rfcs/0002-types-aggregates-errors-generics.md` (28,564 bytes): aggregates, errors, generics, G5's indirection, the aggregate calling convention.
- `docs/rfcs/0003-v0.2-roadmap.md` (23,227 bytes): five steps, the one list of amendments and of the v0.1 programs they affect, the one list of owner matters.
- This handoff.

No source, specification, decision or board file was changed.

## Decisions (accepted vs proposed)
All are proposed. The ones a reviewer should question first:
1. **`match` on a place borrows; it is not copy-or-move** (RFC-0001 M6, M7; RFC-0002 A2). Copy-or-move would make inspecting an owning field a deep copy. The borrow is brought under M6's conflict rule, which is structural, and the summary's sentence and M7 are rewritten to name it ("borrows whose end the syntax fixes"), so both are true as written. The draft's sentence "references exist only as two parameter modes" is replaced, since a `match` on a place is a borrow too.
2. **Indirection past a budget, not a stated limit** (RFC-0002 G5). Values beyond K words are held through an address, and generic code past an instantiation budget is shared and uses descriptors. Nothing is refused, so Z4 stands as written, and the first draft's instantiation limit and depth limit on derived types are gone. The cost is a second code-generation path (shared code with descriptors built at run time) from step 6 on. Polymorphic recursion is allowed as a consequence. The other choice was a stated limit, amended by the first row and decided by the owner, as ChatGPT's finding allowed; it is declined in RFC-0002's alternatives.
3. **Aggregates by address** in the internal convention, with a hidden result address (RFC-0002, "ABI"). This keeps VTX-031's B3 (internal convention equal to the platform's) true on the lowered signature. Small aggregates in registers are left to a later measured record.
4. **Order of evaluation** (M12): plain places are copied where they stand, and owning ones are borrowed from there. `a[i] = v` evaluates the indices, then `v`, then checks the bounds. A store to a part of a variable the value moved is `use-after-move`.
5. **Dead statements** are checked by the move rule as if each returning statement fell through.
6. **Fields and variants end with a `TERMINATOR`**, not commas, so the RFC-0002 examples now use `;`.
7. **A prelude scope** lets a file's declaration shadow a predeclared name. E3 extends to call statements whose result type is a type parameter.
8. **M1, M2 and M11 are rules about value types**, and a reference type would come later, by an amendment that adds a kind of type (ChatGPT's first point; RFC-0001, "Value types, and a reference type later").
9. **Stack probes become step 3**, and the steps are renumbered: heap 4, arrays 5, generics 6, strings 7, resources 8. Step 3 amends section 5.4 and T5: exhaustion never writes outside the stack.
10. **Order against VTX-031's R steps.** R0 and R1 come before step 1. R2 to R4 are not ordered against steps 1 to 3; the coordinator's decision named steps 1 and 2, and step 3 is new. Whether R2 and R4 also come before step 4 is left open, as the coordinator's question, with a recommendation.

## Exact test commands and observed results
- `grep` over `compiler/lexer/tests.rs`: l.660–672 asserts `invalid-token` for `?`, `[`, `]` and `.` among other characters (the guardian could not establish this); RFC-0003's amendments name it.
- `orchestration/checks.sh` is run once on this commit after it is made; its output is kept in `/tmp/claude-1000/s/949422902579/scratchpad/try-012/checks2.log` and reported to the coordinator with the commit's SHA. It is not quoted here, since recording it would take a further commit.

## Skipped tests and why
No code was written, so there are no tests of the task's own, and "expectations written before the implementation" does not apply.

## Correctness/security review notes
- Every statement about another language, runtime or ABI is marked "from my knowledge, not checked here": Hylo, Rust's `Send`/`Arc`/`::<>`, Swift's classes, `Sendable` and `throws`, BEAM's binaries, Go's stencilling, Linux overcommit, System V's result in memory, the cost of exhaustiveness checking.
- The memory-safety claim rests on M3 to M7 and M12, on a correct compiler and runtime, and on step 3's probes. It is argued and to be tested (V1 to V7), not proved.
- "No value can contain itself" is an argument, re-made against RFC-0002's constructs, with the additions that would reopen it named.

## Known limitations and outstanding questions
- Nothing was measured: K, the instantiation budget, P's workloads.
- Gaps the specification and these RFCs leave, now listed as open questions: how an explicit discard is spelled, and what a call with nothing to return gives, since v0.1 has no unit type (RFC-0002, open questions 1 and 6); whether `match` becomes an expression; equality by declaration; L9.
- Open for the coordinator: whether R2 and R4 come before step 4.

## Review findings and resolution
Findings reported on pull request #93 at `55116ac`:
- **Specification guardian agent's report**, blocking:
  1. Moving out of an `inout` parameter: closed by the move rule. Every `return` and `?` uses every `inout` parameter; a trap is not an exit.
  2. Uncovered borrows: closed by RFC-0001 M6, M7, M3 (`cannot-move`) and M12, and by RFC-0002 A2 and A3.
  3. No size limit: closed by RFC-0002 G5 and RFC-0003 steps 1 and 3.
  4. Runtime system calls: closed by RFC-0003, "Recommended form of step 4's runtime record", and by RFC-0002's "IR".
- **The guardian's other points.** The missed amendments are all named in RFC-0003's "Amendments". The cycle argument is re-made in RFC-0001. Destruction order is in M5. The non-blocking points are closed as follows: `a[i] = v` by M12; length times element size by A3 and M9; E3 in generics by E3; A′ by the #48 table; terminators by RFC-0002's "Terminators"; the handoff is this file. The partly answered acceptance points are in the table above.
- **ChatGPT's early findings.**
  - The scope of M1, M2 and M11: answered by RFC-0001's "Value types, and a reference type later", with the summary and Owner decision 4.
  - G5 against Z4: answered by G5's indirection, the declined alternative and the generic family in RFC-0002's conformance tests.
  - The benchmark gate: answered by RFC-0001, P8.

## Next ready tasks and blockers
After acceptance and the owner's decisions: step 1, once VTX-011, VTX-027 and VTX-031's R0 and R1 are done. The coordinator's: a board task for the FFI RFC; VTX-013's entry amended; tasks for the strings and modules RFCs if the owner agrees (Owner decision 11).

## Owner approval if applicable
Twelve matters, in one list: RFC-0003, "Owner decision". None has been asked or answered here.
