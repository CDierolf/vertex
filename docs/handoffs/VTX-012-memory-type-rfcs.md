# Engineering handoff

Task ID: VTX-012
Primary: Claude (implementer agent)
Reviewer: none for this revision yet. The coordinator names the reviewers. This record does not say any review of this revision has happened.
Branch: `docs/VTX-012-memory-type-rfcs`
Base SHA: `4b95dda`, the board's base for the task.
Head SHA: the commit that adds this revision, whose SHA the implementer reports to the coordinator (a file cannot name the commit that holds it). Before it: `55116ac` (the first draft), `8309ade` (the first revision), `9eb3a32` (the second revision), and the coordinator's commits `b17ed5a`, `e2f47a0` and `d49e9a8` (a merge of `main` and board changes).
Status: Proposed. A design draft. The board on `main` gives VTX-012 no dependency: on 2026-12-11 the owner decided that its draft starts at once, beside the remaining work on v0.1 (the board entry records it). This third revision answers, as the coordinator disposed of them on pull request #93: findings R93-10 to R93-12 of a Claude reviewer agent's same-vendor agent review of `d49e9a8`; the specification guardian agent's report on `d49e9a8`; and findings R93-GPT-3 to R93-GPT-5 of ChatGPT's cross-vendor static review of `d49e9a8`, which was posted through the owner's account and attributed there to ChatGPT, and is not the owner's review. It was made together with VTX-031's draft (pull request #92), by the same writer, so that the pair agree.

## Scope and acceptance criteria
A design task: three RFCs, no code. The acceptance text of VTX-012 in `orchestration/tasks/board.json`, clause by clause:

| Clause | Where it is answered |
| --- | --- |
| Evaluate ownership, GC and reference counting | RFC-0001, "Five options against PILLARS.md" (A, A′, B to E) |
| Evaluate errors, generics and aggregates | RFC-0002, "Summary" and "Alternatives" |
| An approved roadmap for v0.2 | RFC-0003: the order of steps, put to the owner as a change to `ROADMAP.md` (Owner decision 9) |
| It waited for VTX-027 | No longer: the owner's decision of 2026-12-11, in the board entry; `depends_on` is empty on `main`. RFC-0003 proposes that the implementation steps wait for VTX-011 and VTX-027 (issue #51's order) |
| Each of issue #83's mechanisms: accepted, changed, deferred or rejected, with reason and evidence | RFC-0001, "The mechanisms of issue #83" (nine rows). The evidence is the semantics and other languages' known behaviour, marked "from my knowledge"; nothing was measured |
| The compiler–runtime contract after the issue's table | RFC-0001, "The compiler–runtime contract of issue #83" (seven rows) |
| Compare ownership alone, counting, tracing, actor-local collection and hybrids against PILLARS.md | RFC-0001, "Five options against PILLARS.md" |
| Observable semantics before any mechanism and any performance claim | RFC-0001, "Observable semantics" (M1 to M12) and "The move rule", before "The baseline mechanism"; no performance claim is made |
| Each safety and concurrency invariant: taken, changed, declined or deferred | RFC-0001, "The invariants of issue #83" (seven rows) |
| Choose the baseline, record what is deferred | RFC-0001, "Summary" and the mechanisms table |
| Reproducible measurements and verification | RFC-0001, "Verification and measurement" (V1 to V7, P1 to P8), moved back there from RFC-0003 in this revision; step 4's RT1 to RT5 in RFC-0003 |
| "Independent-of-author" review | RFC-0003, Owner decision 12 |
| Coordinated with issue #48 in VTX-013 | RFC-0001's #48 table; RFC-0003, "What this leaves to other tasks" |
| Changes neither v0.1's scope nor any dependency | RFC-0001, "Problem and motivation"; RFC-0002, "Amendments" (every change is v0.2's, by a step) |
| Issue #84: what depends on the target, and whether the semantics stay portable | RFC-0001 and RFC-0002, "Target dependence" |
| Issue #86: native handles, pinning, callback roots, ARC and JNI | RFC-0001, "What the model allows of issue #86" |

## Specification and ADR references
`docs/specification/language-v0.1.md` sections 1 to 7 (l.49 L4, l.104, l.145 S1, l.177 S4, l.205–216 S5 and S6, l.288 C1, l.378 O5); `grammar.ebnf` l.9 (`type = "i64" | "Bool"`); ADR-0002 (D1, D2, D4), ADR-0004 (S1 to S8 and "Requirements"), ADR-0005 (T1 to T5, l.34, l.35, l.77), ADR-0006 (O5, O8), ADR-0008, ADR-0009 (Z1 to Z5); `docs/architecture/compiler.md`; `PROJECT.md`; `ROADMAP.md` l.7; `PILLARS.md`; `GOVERNANCE.md` l.11. Issues #83, #48, #84 and #86, read from the coordinator's copies; they are design input. VTX-031's draft as revised with this revision.

## Implementation and files changed
Sizes in bytes, before this revision and after it:

| File | Before | After |
| --- | --- | --- |
| `docs/rfcs/0001-memory-model.md` | 34,324 | 39,580 |
| `docs/rfcs/0002-types-aggregates-errors-generics.md` | 30,038 | 38,969 |
| `docs/rfcs/0003-v0.2-roadmap.md` | 28,432 | 24,456 |
| The three together | 92,794 | 103,005 |

- **RFC-0001**: M6's kinds of access, with "write" narrowed to stores and `inout` borrows (R93-12); M12's one order for every access to an indexed place, and the rule against holding an address across an index expression or a later argument (R93-GPT-3); the move rule's first row; "Bounded stack" claimed for destruction only (R93-11); the fixtures of the indexed programs; V1 to V7 and protocol P, moved here from RFC-0003, with V4's selection under C1, V5's new mutant and V7's overlapping operands. It grew by 5,256 bytes, of which V and P, moved in as the coordinator disposed, are about 3,300. Cut to offset: the workload table under "Value types" (folded into one sentence), the "New traps" bullet (the amendment list has it), the ADR-0004 paragraph merged into the one before, the move rule's examples (the fixtures have them), and words in the summary, "Problem and motivation" and the contract table.
- **RFC-0002**: A7's reading for a cycle through a generic type that holds an array (R93-10); G5's rule against polymorphic recursion, with where descriptors live, who owns them, what building one costs and that it cannot fail (R93-GPT-4); G5's probed stack storage of run-time size (the pair); "write or move" in A2 and the ABI; the declined alternative; the one amendment list, moved here from RFC-0003, with the guardian's eight missing amendments and the new first-error change; the tests. The interaction table became one sentence, and the amendment rows that restated "Tokens", "Terminators", "Nesting" and "the prelude" point to them instead.
- **RFC-0003**: the summary's and the dependencies' false wording about the board; step 3's interval and loop; step 4's RT1 to RT5 (R93-GPT-5), the native floor and R3; the proposed change to `ROADMAP.md`; the amendment list and V and P moved out; the shared table; the owner's list in two kinds.
- This handoff.

The amendment list went whole to RFC-0002 and V and P whole to RFC-0001, rather than split row by row: that moves least text, keeps one list of each, and puts each where most of it belongs (about three quarters of the amendment rows are RFC-0002's; V1, V3, V4, V6, V7 and P test RFC-0001's rules). Both RFCs are accepted by the first row, so the guardian's point, that these belong with the RFCs and not with the roadmap, holds either way.

This revision changes no board file, and no source, specification or decision.

## Decisions (accepted vs proposed)
All are proposed. The ones a reviewer should question first:
1. **One order for every access to an indexed place** (M12): all index expressions in source order, then the place located from the root outward with each index checked against the length at that moment, then the access; an assignment evaluates its value between the first two. No implementation holds an address into a place across an index expression or a later argument unless a borrow M6 enforces covers it. Observable consequence: `a[9][1 / 0]` traps for the division, not for the index.
2. **Polymorphic recursion is refused** (G5, `recursive-instantiation`), not run in shared code. Within a group of functions that call one another, every type argument is one of the caller's own parameters, bare, so every type a running program holds is fixed by the source and destruction keeps M5's claims. The other choice (descriptors in each frame, types of run-time depth) is declined in RFC-0002's alternatives: destroying a value nested inline n deep would need state growing with n. Like A7, the rule refuses some finite groups.
3. **A7 follows a generic type's declaration**: a cycle through `Vec[Tree]` passes "behind an array" when `Vec`'s parameter stands behind an array everywhere in `Vec`'s declaration. So `Tree { kids: Vec[Tree] }` is accepted and `Bad { b: Box[Bad] }` refused.
4. **Copying and comparing may allocate** (a work list; M9) and keep a stack independent of depth; only destruction claims no allocation. Comparing overlapping operands is allowed, which excludes link-rewriting walks for comparison.
5. **Ownership errors, `recursive-type` and `recursive-instantiation` are errors of the checking phase** (O5), so the first in source order among them and the type errors is reported.
6. **V4's debug mode is chosen through the compiler library**, and C1 is unchanged.
7. **Which owner decisions wait**: 3 and 9 to 12 wait for the owner's answer; 1, 2 and 4 to 8 are decided by accepting the RFCs by the first row and reported, and the owner may overrule them (RFC-0003, "Owner decision"). This reading of GOVERNANCE.md l.11 is mine and is the place to question.
8. Kept from earlier revisions: value semantics with single ownership; `match` on a place borrows; a plain argument copied where it stands; indirection past a budget; aggregates by address; dead statements checked; a prelude scope; probes as step 3.

## Exact test commands and observed results
The six indexed programs of R93-GPT-3, decided by hand. The "As the text stood" column was written against `d49e9a8`'s text before any of this revision; the other columns against this revision's rules. No v0.2 compiler exists, so nothing was compiled, and no model was run this time. `a: Array[i64]` where elements are plain, `Array[Array[i64]]` where they are owning; `consume` takes its argument owned; `clear`, `grow`, `pop_all`, `g` and `h` take `inout a` and may empty or reallocate it.

| Program | As the text stood at `d49e9a8` | Rule now | Accepted? | At run time |
| --- | --- | --- | --- | --- |
| `let x = a[consume(a)]` | **Not decided.** M12 said a place's index expressions are evaluated "where its place stands", not whether the root's use comes before them. Read with the root first, the move rule passes the use and the move, M6 sees two points, and the program is **accepted and unsound**: the element is read from a value `consume` destroyed, whatever the implementation does | M12, then the move rule's first row: the root's use comes after the index, which moved `a` | rejected, `use-after-move` | not built |
| `let x = a[0][clear(inout a)]` | **Not decided** for a read: only assignment stated the order. Accepted under either reading; with `a[0]` located first (index checked, then `clear`), the read is of a destroyed inner array: **accepted and unsound** under that reading | M12: `0`, then `clear` (its `inout` span ends with the call), then locate, checking `0` against the length 0 | accepted | traps, index out of range |
| `f(a[i], grow(inout a))`, plain elements | **Decided**: M7 copies a plain element where it stands, `i` checked there; RFC-0002's ABI makes the copy, since a later argument writes `a` | the same, M12 | accepted | `f` gets the old element; an `i` out of range traps before `grow` runs |
| `a[i] = pop_all(inout a)` | **Decided**: M12's assignment order | the same | accepted | `pop_all` runs, then `i` is checked against 0: traps, index out of range |
| `let x = a[g(inout a)][h(inout a)]` | **Not decided** for a read. Accepted under either reading; with `a[g(..)]` located before `h` runs, the element is read from storage `h` may have freed: **accepted and unsound** under that reading | M12: `g`, then `h` (two `inout` spans that do not cross), then locate with both lengths as `h` left them | accepted | reads, or traps out of range against the lengths after `h` |
| `f(a[i], grow(inout a))`, owning elements | **Decided**: A3 borrows an owning element passed as an argument; M6: that shared span covers `grow`'s `inout` borrow of the overlapping `a` | the same | rejected, `overlapping-access` | not built |

Three were decided as the text stood (3, 4, 6) and three were not (1, 2, 5). Each of the three was accepted and unsound under one admissible reading: program 1 whatever the implementation did; programs 2 and 5 where the implementation located the outer place before the later index ran. The fixtures (RFC-0001) add the nested and reassigning variants: `a[0][consume(a)]` rejected; `a[0][reset(inout a)]` reading the new array; `replace(inout a[i], fill(inout a))` rejected; `f(inout a[g(inout a)])` accepted; `a[9][1 / 0]` trapping for the division. V5 adds the mutant that locates a place before one of its index expressions.

The other programs of this revision:

| Program | Rule | Accepted? |
| --- | --- | --- |
| R93-10: `struct Vec[T] { items: Array[T] }`, `struct Tree { kids: Vec[Tree] }` | RFC-0002 A7: the cycle passes behind `Vec`'s array | accepted |
| R93-10's counterpart: `struct Box[T] { v: T }`, `struct Bad { b: Box[Bad] }` | A7: `T` is not behind an array in `Box` | rejected, `recursive-type` |
| R93-GPT-4: `f[T]` calling `f[Wrap[T]]` | RFC-0002 G5 | rejected, `recursive-instantiation` |
| `f[A, B]` calling `f[B, A]`; `f[T]` calling `g[T]` calling `f[T]` | G5: bare parameters of the caller | accepted |
| R93-11: `n == n.children[0]` with `n: Node` equatable; `a == a` | M6: two shared borrows; RFC-0001 "Bounded stack" | accepted; may allocate a work list (M9) |
| R93-12: `let a = Array[i64]()` then `let b = a` | M6: a move needs a whole variable, not an assignable place | accepted |
| The guardian's first-error change: `fn f(x: Foo) -> i64 { return 0 }` | RFC-0002, "Invalid v0.1 sources whose first error changes" | invalid in both: a parsing `syntax` error in v0.1, a checking-phase error in v0.2 |

- The shared table was written once (`/tmp/claude-1000/s/949422902579/scratchpad/try-012/shared-table-r3.md`) and put in RFC-0003 and in VTX-031's RFC from that one text. Its sha256, the same in both, is `3e761f6d50b3b5ee5fe5e2e8b24f19addf94be34417c8779f0f6dfb30f359ee7`, over the 5,356 bytes from its heading to the next heading.
- `orchestration/checks.sh` is run once on this commit after it is made. Its output is kept in `/tmp/claude-1000/s/949422902579/scratchpad/try-012/checks6.log` and reported to the coordinator with the commit's SHA. It is not quoted here, since recording it would take a further commit.

## Skipped tests and why
No code was written, so the task has no tests of its own. The tables above are checks of the text by hand, not tests.

## Correctness/security review notes
- Every statement about another language, runtime, platform or ABI is marked "from my knowledge, not checked here". This revision adds none.
- The memory-safety claim rests on M3 to M7, M12, the move rule, A7, G5's instantiation rule, a correct compiler and runtime, step 3's probes and step 4's RT1 to RT5. It is argued and to be tested (V1 to V7, RT5), not proved.

## Known limitations and outstanding questions
- Nothing was measured: K, the code-size budget, P's workloads, RT4's bound.
- All three RFCs together grew by about 10 KB, and RFC-0001 and RFC-0002 are each about 9 KB over the 30 KB guide (above for what moved and what was cut).
- A7 and G5's instantiation rule refuse some finite groups; a later RFC may widen them.
- Open questions remain in each RFC: how an explicit discard is spelled, and what a call with nothing to return gives (RFC-0002, 1 and 6); whether `match` becomes an expression; equality by declaration; L9.

## Review findings and resolution
As the coordinator disposed of them on pull request #93:

| Finding | Where it is answered |
| --- | --- |
| R93-10, A7 and `Tree { kids: Vec[Tree] }` | RFC-0002 A7 ("behind an array"); both programs in its tests |
| R93-11, copying and comparing | RFC-0001, "Bounded stack": destruction only; V7 with overlapping operands |
| R93-12, "write" in M6 | RFC-0001 M6: a move is its own kind; a write is a store or an `inout` borrow |
| The description's "the other vendor's review" | The coordinator's; the draft description says it rests on the owner's decision (Owner decision 12) |
| R93-GPT-3, indexed places | RFC-0001 M12, the move rule's first row, the fixtures, V5; the table above |
| R93-GPT-4, descriptor depth | RFC-0002 G5 (refused, `recursive-instantiation`; descriptors in frames), the declined alternative, the tests |
| R93-GPT-5, privileged runtime IR | RFC-0003, step 4's record, RT1 to RT5, and step 4's evidence |
| ChatGPT's note on long destruction | The shared table's "Long destruction" row; RFC-0001's invariants table |
| Guardian: S4, S1, section 3 l.104, L4, O5, C1 and V4, ADR-0005 l.34 | RFC-0002, "Amendments", one row each |
| Guardian: an identifier in a type position | RFC-0002, "Invalid v0.1 sources whose first error changes" |
| Guardian: the handoff's sentence about the board | This handoff's status and acceptance table; RFC-0003's summary and dependencies |
| Guardian: the form | Amendments in RFC-0002, V and P in RFC-0001; the order as a proposed change to `ROADMAP.md`; the owner's list in two kinds |
| Guardian, the pair: R3 before step 4; probes for run-time-sized frames; the stack check for a backend that is not a CPU backend; the VTX-013 row (capability refusal, P8's gate); the FFI task | The shared table, in both drafts; RFC-0002 G5; RFC-0003, steps 3, 4 and 6 |

Earlier findings (R93-1 to R93-9, and the reports on `55116ac`) were answered in `8309ade` and `9eb3a32`; the reviewer of `d49e9a8` found R93-1 to R93-9 fixed.

## Next ready tasks and blockers
After acceptance and the owner's decisions: step 1, once its board task exists (proposed after VTX-011 and VTX-027) and VTX-031's R0 and R1 are done. The coordinator's: the FFI task, created from the shared table's row; VTX-013's entry amended as that table says; tasks for the strings and modules RFCs if the owner agrees (Owner decision 11).

## Owner approval if applicable
Twelve matters, in one list: RFC-0003, "Owner decision". Items 3 and 9 to 12 wait for the owner's answer; items 1, 2 and 4 to 8 are reported with acceptance and may be overruled. VTX-031's Owner decision 11 (32-bit targets) bears on these RFCs too. None has been asked or answered here.
