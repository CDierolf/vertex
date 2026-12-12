# Engineering handoff

Task ID: VTX-012
Primary: Claude (implementer agent)
Reviewer: none of this revision. The reviews of earlier heads are listed in RFC-0001's header and answered in the table at the end; none is independent.
Branch: `docs/VTX-012-memory-type-rfcs`
Base SHA: `4b95dda`, the board's base for the task.
Head SHA: the commit that adds this revision, whose SHA the implementer reports to the coordinator (a file cannot name the commit that holds it). Before it: `55116ac` (the first draft), `8309ade`, `9eb3a32` and `a65e5e1` (the first three revisions), and the coordinator's commits `b17ed5a`, `e2f47a0`, `d49e9a8` and `2e2d070` (a merge of `main` and board changes).
Status: Proposed. A design draft. The board on `main` gives VTX-012 no dependency: on 2026-12-11 the owner decided that its draft starts at once, beside the remaining work on v0.1. This fourth revision answers, as the coordinator disposed of them on pull request #93: findings R93-20 to R93-26 of a Claude reviewer agent's same-vendor agent review of `2e2d070`, and findings G9293c-1 to G9293c-7 of the Claude specification guardian agent's report on `2e2d070` and VTX-031's `ac62cf3`. It was made together with VTX-031's draft (pull request #92), by the same writer, so that the pair agree. The coordinator's disposition is that both drafts merge as Proposed, with acceptance left to the owner on each draft's list.

## Scope and acceptance criteria
A design task: three RFCs, no code. The acceptance text of VTX-012 in `orchestration/tasks/board.json`, clause by clause:

| Clause | Where it is answered |
| --- | --- |
| Evaluate ownership, GC and reference counting | RFC-0001, "Five options against PILLARS.md" (A, A′, B to E) |
| Evaluate errors, generics and aggregates | RFC-0002, "Summary" and "Alternatives" |
| An approved roadmap for v0.2 | RFC-0003: the order of steps, put to the owner as a change to `ROADMAP.md` (Owner decision 9) |
| It waited for VTX-027 | No longer: the owner's decision of 2026-12-11; `depends_on` is empty on `main`. RFC-0003 proposes that the implementation steps wait for VTX-011 and VTX-027 |
| Each of issue #83's mechanisms: accepted, changed, deferred or rejected, with reason and evidence | RFC-0001, "The mechanisms of issue #83" (nine rows), marked "from my knowledge" where it relies on other languages; nothing was measured |
| The compiler–runtime contract after the issue's table | RFC-0001, "The compiler–runtime contract of issue #83" (seven rows) |
| Compare ownership alone, counting, tracing, actor-local collection and hybrids against PILLARS.md | RFC-0001, "Five options against PILLARS.md" |
| Observable semantics before any mechanism and any performance claim | RFC-0001, M1 to M12 and "The move rule", before "The baseline mechanism"; no performance claim |
| Each safety and concurrency invariant: taken, changed, declined or deferred | RFC-0001, "The invariants of issue #83" (seven rows) |
| Choose the baseline, record what is deferred | RFC-0001, "Summary" and the mechanisms table, Proposed until the owner answers Owner decisions 3 and 4 (RFC-0001's header) |
| Reproducible measurements and verification | RFC-0001, V1 to V7 and P1 to P8; step 4's RT1 to RT5 in RFC-0003 |
| "Independent-of-author" review | RFC-0003, Owner decision 12 |
| Coordinated with issue #48 in VTX-013 | RFC-0001's #48 table; RFC-0003, "What this leaves to other tasks" |
| Changes neither v0.1's scope nor any dependency | RFC-0001, "Problem and motivation"; RFC-0002, "Amendments" (every change is v0.2's, by a step) |
| Issue #84: what depends on the target, and whether the semantics stay portable | RFC-0001 and RFC-0002, "Target dependence" |
| Issue #86: native handles, pinning, callback roots, ARC and JNI | RFC-0001, "What the model allows of issue #86" |

## Specification and ADR references
`docs/specification/language-v0.1.md` sections 1 to 7 (l.49 L4, l.104, l.145 S1, l.177 S4, l.205–216 S5 and S6, l.288 C1, l.378 O5); `grammar.ebnf` l.9; ADR-0002 (D1, D2, D4), ADR-0004 (S1 to S8 and "Requirements"), ADR-0005 (T1 to T5, l.34, l.35, l.77), ADR-0006 (O5, O8), ADR-0008, ADR-0009 (Z1 to Z5); `docs/architecture/compiler.md`; `PROJECT.md`; `ROADMAP.md` l.7; `PILLARS.md`; `GOVERNANCE.md` l.11; `.claude/skills/vertex-rfc/SKILL.md`, the first row ("anything breaking" among its changes). Issues #83, #48, #84 and #86, read from the coordinator's copies; they are design input. VTX-031's draft as revised with this revision.

## Implementation and files changed
Sizes in bytes, before this revision (`a65e5e1`) and after it:

| File | Before | After |
| --- | --- | --- |
| `docs/rfcs/0001-memory-model.md` | 39,580 | 40,273 |
| `docs/rfcs/0002-types-aggregates-errors-generics.md` | 38,969 | 39,827 |
| `docs/rfcs/0003-v0.2-roadmap.md` | 24,456 | 26,839 |

- **RFC-0001**: the header names the reviews made and the sections that stay Proposed until Owner decisions 3 and 4 are answered (G9293c-4); M6's "share a moment" (R93-24); M9's overflow on the stack as on the heap (R93-23); M12's root that is an expression, evaluated first (R93-25); the target row scoped to Linux (R92-34, G9293c-7); V1 at two levels (R93-21); V5's mutant of the size's overflow check (R93-23); three fixtures. Cut to offset: the "Reviewer" line; M12's sentence listing every kind of access (now one parenthesis); the `x + bump(inout x)` example; open question 3 (RFC-0003's step 4 has it); the invariants' paragraph on stack exhaustion and the long-destruction clause (both now point to the shared table); V4's sentence on sanitizers, shortened; "it does not conform to that sentence as written"; a parenthesis on shared immutable values.
- **RFC-0002**: the header (reviews; no part waits); "nothing refused for its size; polymorphic recursion refused (G5)" in the summary, G5 and the alternatives, and the declined first draft's reason made "for their size" (R93-22, G9293c-1); G5's *Data*: an overflowing size is the trap on the stack as on the heap (R93-23, G9293c-2); the ABI: `inout` scalars by address (R93-20), and the hidden result address never one an argument reaches (R93-26); the trap's amendment row now from step 1; the tests of `p = swap(p)` and of the 64-level and 40-level chains. Cut to offset: the ABI's cost paragraph and its external-boundary sentence, shortened; the declined alternative's reason, shortened; the section 5.1 row's `overlapping-access` example; "Implementation dependencies", to one sentence.
- **RFC-0003**: the status names what waits for Owner decisions 9 to 11 (G9293c-4); the header; the decisions each step needs first; step 1's trap and evidence; RT1's typed operations (R93-20); RT3's provenances and two levels (R93-21); RT5's positive tests and the use after free inside a live region, with its mutant (R93-20, R93-21); the owner's list: 2 split from 3, 4 waiting with 3 (G9293c-4), 6 and 8 naming their refusals (R93-22, G9293c-1), and 13 to 16 added (G9293c-5). Cut to offset: the RT introduction, shortened; "Grammar/type/ABI/IR impact" and "Implementation dependencies", each to one sentence; the inventory of today's compiler under "Problem and motivation".

RFC-0003 grew most, by the four owner items and RT1, RT3 and RT5, which the findings add. RFC-0001 and RFC-0002 are over the 30 KB guide.

This revision changes no board file, and no source, specification or decision. The table shared with VTX-031 is unchanged.

## Decisions (accepted vs proposed)
All are proposed. The ones a reviewer should question first:
1. **A root that is an expression is evaluated first** (M12), before the place's index expressions, into a temporary nothing else reaches. It follows section 5.1's left-to-right order, and no index expression can change a temporary. The other choice, indices first, would also be sound; forbidding the indexing of a call result was the third.
2. **The hidden result address** is the destination itself only when it is a variable or a field of one (no index to check before the call), no argument overlaps it, and it holds nothing to destroy; otherwise a temporary. The "no index" clause is mine, beyond R93-26: passing `a[i]`'s address would locate it before the call's arguments run, against M12.
3. **An `inout` argument of any type is passed by address**, `i64` and `Bool` included. RFC-0002 had said only aggregates; `bump(inout x: i64)` had no stated convention.
4. **An overflowing size is the out-of-memory trap wherever its storage would be**, checked before any storage is had, and the trap's text comes in step 1, since plain structs can already overflow. Exhaustion is only for a size that fits.
5. **Place references** (RT1): typed addresses of slots, fields and bounds-checked elements, never stored, offset or converted, and returned only as a hidden result address. They come with steps 1 and 5; RT1 names them as allowed in program functions.
6. **Two lifetime levels** (RT3): regions from *obtain* to *release*, blocks from *allocate* to *free*; only allocate and free touch the free parts of a live region.
7. **The owner's list**: item 2 keeps ownership's semantics and gives "no counting, no collector" to item 3; item 4 waits with 3; items 13 to 16 are reported, each as a first-row change (breaking, an accepted decision's rule, the ABI, meaning). This reading of GOVERNANCE.md l.11 and the RFC skill is mine.
8. **What stays Proposed in RFC-0001** until items 3 and 4 are answered: the Summary's sentence on counting and collection, "Value types, and a reference type later", the contract table and "Alternatives". M1 to M12, the move rule, the invariants, the tests and V and P do not wait.

## Exact test commands and observed results
The programs of this revision's findings, decided by hand before the text was changed. No v0.2 compiler exists, so nothing was compiled and no model was run.

| Finding | Program | As the text stood at `2e2d070` | Now |
| --- | --- | --- | --- |
| R93-20 | `fn bump(inout x: i64) -> i64 { x = x + 1; return 0 }`; `main`: `let mut a = Array[i64](); push(inout a, 1); bump(inout a[0]); return a[0]` | no lowering RT1 allowed | accepted; a reference to `a[0]` checked against `len(a)`; exits 2 |
| R93-22 | `struct Wrap[T] { v: T }`; `fn f[T](owned x: T, n: i64) -> i64 { if n == 0 { return 0 } return f(Wrap(v: x), n - 1) }` | `recursive-instantiation`, while the summary, the alternatives and Owner decision 8 said nothing is refused | the same error, and all three say so |
| R93-23 | a chain of structs each holding two of the one before, a value of the last made in `main`, 64 levels | the trap or exhaustion, so a compiler skipping the check passed | the out-of-memory trap, status 70; V5's mutant fails it |
| R93-23 | the same at 40 levels (8 TiB) | the trap or exhaustion | exhaustion inside the stack (from step 3) where the value is on the stack; the trap where it is on the heap |
| R93-24 | `f(inout b, inout b[1])`, `f` growing `b` | accepted under the strict reading of "cross" (the spans end together) | `overlapping-access` |
| R93-25 | `get(inout a)[cnt(inout a)]` on an empty `a`; each pushes, `get` returns a copy, `cnt` returns `len(a) - 1` | not decided: root first traps, indices first exits 2 | root first: traps, index out of range |
| R93-26 | `struct Q { x: i64; y: i64 }`; `fn swap(q: Q) -> Q { return Q(x: q.y, y: q.x) }`; `main`: `let mut p = Q(x: 1, y: 2); p = swap(p); return p.x * 10 + p.y` | 21 by M12, or 22 with `p`'s address as the result address | 21 |
| R93-26 | the same with two `Array[i64]` fields and `q` taken `owned` | the callee could overwrite a field before moving it | fields exchanged; V1 reports no leak or double free |

- The shared table is unchanged in both drafts: 5,356 bytes from its heading to the next heading, sha256 `3e761f6d50b3b5ee5fe5e2e8b24f19addf94be34417c8779f0f6dfb30f359ee7`, compared with Python against `/tmp/claude-1000/s/949422902579/scratchpad/try-012/shared-table-r3.md`.
- `orchestration/checks.sh` is run once on this commit after it is made. Its output is kept in `/tmp/claude-1000/s/949422902579/scratchpad/try-012/checks7.log` and reported to the coordinator with the commit's SHA, not quoted here, since that would take a further commit.

## Skipped tests and why
No code was written, so the task has no tests of its own. The table above is a check of the text by hand, not a test.

## Correctness/security review notes
- Every statement about another language, runtime, platform or ABI is marked "from my knowledge, not checked here". This revision adds none.
- The memory-safety claim rests on M3 to M7, M12, the move rule, A7, G5's instantiation rule, the ABI's two address rules, a correct compiler and runtime, step 3's probes and step 4's RT1 to RT5. It is argued and to be tested (V1 to V7, RT5), not proved. RFC-0001's argument that no value contains itself is an obligation on later RFCs, not a rule (the guardian's note).

## Known limitations and outstanding questions
- Nothing was measured: K, the code-size budget, P's workloads, RT4's bound.
- RFC-0001 and RFC-0002 are each about 10 KB over the 30 KB guide.
- A7 and G5's instantiation rule refuse some well-typed programs; a later RFC may widen them.
- Open questions remain in each RFC: how an explicit discard is spelled, what a call with nothing to return gives (RFC-0002, 1 and 6), whether `match` becomes an expression, equality by declaration, L9.

## Review findings and resolution
As the coordinator disposed of them on pull request #93, one row per finding:

| Finding | Where it is answered |
| --- | --- |
| R93-20, RT1 and `bump(inout a[0])` | RFC-0003 RT1 (place references, `len`, growth) and RT5's positive tests; RFC-0002 "ABI": `inout` scalars by address |
| R93-21, RT3's provenances; V1 at two levels | RFC-0003 RT3; RFC-0001 V1; RT5's use after free inside a live region and its mutant |
| R93-22, "nothing refused" | RFC-0002 summary, G5's heading and the alternatives (both rows); RFC-0003 Owner decisions 6 and 8 |
| R93-23, the overflowing size on the stack | RFC-0002 G5 *Data*; RFC-0001 M9 and V5; RFC-0002's test at 64 and 40 levels; RFC-0003 step 1; the trap's amendment row |
| R93-24, "cross" | RFC-0001 M6: "share a moment"; the fixture `f(inout b, inout b[1])` |
| R93-25, a call as root | RFC-0001 M12: evaluated first; the fixture; RFC-0002's section 5.1 row |
| R93-26, the hidden result address | RFC-0002 "ABI"; the tests of `p = swap(p)`, plain and owning |
| G9293c-1, refusals (R93-22) | as R93-22; Owner decision 6 names A7's refusal |
| G9293c-2, status 70 or undefined (R93-23) | as R93-23 |
| G9293c-3, three silences (R93-24 to R93-26) | as those three rows |
| G9293c-4, what waits for the owner | RFC-0001's header (decisions 3 and 4); RFC-0003's status (9 to 11); RFC-0002's header (nothing waits); Owner decisions 2 to 4 |
| G9293c-5, four items GOVERNANCE.md requires | RFC-0003 Owner decisions 13 to 16, each reported with its reason; "all of them" replaced |
| G9293c-6, spec l.327 and ADR-0006 l.74 | VTX-031's draft only |
| G9293c-7, the stack's size (R92-34) | RFC-0001's target row, scoped to Linux; the floor's binding is VTX-031's |
| The coordinator: headers | Each RFC names the reviews made; this handoff's "Reviewer" line |
| The coordinator: merging as Proposed | This handoff's status; the description draft |

Earlier findings (R93-1 to R93-12, R93-GPT-3 to R93-GPT-5, and the reports on `55116ac` and `d49e9a8`) were answered in `8309ade`, `9eb3a32` and `a65e5e1`; the reviewer of `2e2d070` found no contradiction left among them.

## Next ready tasks and blockers
Merging as Proposed needs no owner answer. Nothing is acted on until the owner accepts: no `ROADMAP.md` change, no step or FFI task, no edit to VTX-013's row. After acceptance and the owner's answers: step 1, once its board task exists (proposed after VTX-011 and VTX-027) and VTX-031's R0 and R1 are done.

## Owner approval if applicable
Sixteen matters, in one list: RFC-0003, "Owner decision". Items 3, 4 and 9 to 12 wait for the owner's answer; items 1, 2, 5 to 8 and 13 to 16 are reported with acceptance and may be overruled. VTX-031's Owner decision 11 (32-bit targets) bears on these RFCs too. None has been asked or answered here.
