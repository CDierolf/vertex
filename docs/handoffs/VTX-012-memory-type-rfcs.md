# Engineering handoff

Task ID: VTX-012
Primary: Claude (implementer agent)
Reviewer: none for this revision yet. The coordinator names the reviewers. This record does not say any review of this revision has happened.
Branch: `docs/VTX-012-memory-type-rfcs`
Base SHA: `4b95dda`, the board's base for the task.
Head SHA: the commit that adds this revision, whose SHA the implementer reports to the coordinator (a file cannot name the commit that holds it). Before it: `55116ac` (the first draft), `8309ade` (the first revision), `b17ed5a` and `e2f47a0` (the coordinator's merge of `main` and board change).
Status: Proposed. A design draft, written before its board dependencies (VTX-011, VTX-027) are done, as the coordinator directed; the board's order is unchanged by it. This second revision answers findings R93-1 to R93-9 of a Claude reviewer agent's same-vendor agent review of `e2f47a0`, as the coordinator disposed of them on pull request #93. It was made together with VTX-031's draft (pull request #92), by the same writer, so that the pair agree.

## Scope and acceptance criteria
A design task: three RFCs, no code. The acceptance text of VTX-012 in `orchestration/tasks/board.json`, clause by clause:

| Clause | Where it is answered |
| --- | --- |
| Evaluate ownership, GC and reference counting | RFC-0001, "Five options against PILLARS.md" (A, A′, B to E) |
| Evaluate errors, generics and aggregates | RFC-0002, "Summary" and "Alternatives" |
| An approved roadmap for v0.2 | RFC-0003, proposed; approving it is the owner's (RFC-0003, Owner decision 9) |
| What each option allows of issue #48 for VTX-013 | RFC-0001, "What each option allows of issue #48" |
| Waits for VTX-027 | Not met: written in parallel, as the coordinator directed; nothing can be accepted before the board's dependencies are done unless the owner decides otherwise |
| Each of issue #83's mechanisms: accepted, changed, deferred or rejected, with reason and evidence | RFC-0001, "The mechanisms of issue #83" (nine rows). The evidence is the semantics and other languages' known behaviour, marked "from my knowledge"; nothing was measured |
| The compiler–runtime contract after the issue's table | RFC-0001, "The compiler–runtime contract of issue #83" (seven rows) |
| Compare ownership alone, counting, tracing, actor-local collection and hybrids against PILLARS.md | RFC-0001, "Five options against PILLARS.md" |
| Observable semantics before any mechanism and any performance claim | RFC-0001, "Observable semantics" (M1 to M12) and "The move rule", before "The baseline mechanism"; no performance claim is made |
| Each safety and concurrency invariant: taken, changed, declined or deferred | RFC-0001, "The invariants of issue #83" (seven rows) |
| Choose the baseline, record what is deferred | RFC-0001, "Summary" and the mechanisms table |
| Reproducible measurements and verification | RFC-0003, "Verification and measurement" (V1 to V7, P1 to P8), moved there from RFC-0001 in this revision |
| "Independent-of-author" review | RFC-0003, Owner decision 12 |
| Coordinated with issue #48 in VTX-013 | RFC-0001's #48 table; RFC-0003, "What this leaves to other tasks" |
| Changes neither v0.1's scope nor any dependency | RFC-0001, "Problem and motivation"; RFC-0003, "Amendments" (every change is v0.2's, by a step) |
| Issue #84: what depends on the target, and whether the semantics stay portable | RFC-0001 and RFC-0002, "Target dependence" |
| Issue #86: native handles, pinning, callback roots, ARC and JNI | RFC-0001, "What the model allows of issue #86" |

## Specification and ADR references
`docs/specification/language-v0.1.md` sections 1 to 7 (S5 and S6 at l.205–216 for the move rule's dead statements); ADR-0002 (D1, D2, D4), ADR-0004 (S1 to S8 and "Requirements"), ADR-0005 (T1 to T5, l.35), ADR-0006 (O5, O8), ADR-0008, ADR-0009 (Z1 to Z5); `docs/architecture/compiler.md`; `PROJECT.md`; `ROADMAP.md`; `PILLARS.md`. Issues #83, #48, #84 and #86, read from the coordinator's copies; they are design input. VTX-031's draft as revised with this revision.

## Implementation and files changed
- `docs/rfcs/0001-memory-model.md` (34,324 bytes, from 36,857). The shared table, V1 to V7 and protocol P moved to RFC-0003 (about 6.4 KB out). About 3.5 KB came in: the move rule as a table per construct (R93-1), M6's overlap, assignability and read rules and M7's `inout` sentence (R93-2, R93-3), and the new fixtures. It stays about 4 KB over the 30 KB guide, which is a guide of the coordinator's and not a repository rule. Moving the fixtures to RFC-0003 as well would save about 1.7 KB; they were kept beside the rules they test.
- `docs/rfcs/0002-types-aggregates-errors-generics.md` (30,038 bytes): A1, A7, G5, the ABI section, the target table, two declined alternatives, the tests; the shared table removed.
- `docs/rfcs/0003-v0.2-roadmap.md` (28,432 bytes): the shared table, kept here only on VTX-012's side; "Verification and measurement"; step 4 waits for VTX-031's R2 and R4; the list of invalid sources whose first error changes; the amendment of S4 for `inout` arguments.
- This handoff.

The coordinator's commits `b17ed5a` and `e2f47a0` merged `main` and recorded VTX-012 as in progress in `orchestration/tasks/board.json` and `orchestration/tasks/README.md`. This revision changes no board file, and no source, specification or decision.

## Decisions (accepted vs proposed)
All are proposed. The ones a reviewer should question first:
1. **A plain argument is copied where it stands, and the copy is left out where nothing can tell** (R93-2; RFC-0001 M7, M12; RFC-0002 "ABI"). `first(p, bump(inout p))` returns 1 in both documents. The cost is one copy of the value, only at a call where another argument of the same call is an `inout` borrow of an overlapping place or a later argument writes one, which the overlap test finds from the syntax; for a value beyond K, storage of its size at function entry. Declined: borrowing plain aggregates shared, which costs nothing at run time but would refuse with a one-field struct what it accepts with `i64`. M7 now says "never borrowed *shared*", and every `inout` argument is a borrow, so `two(inout x, inout x)` is rejected by M6 for `x: i64` too.
2. **A7 refuses nested datatypes** (R93-5). In a group of types that mention one another, every cycle passes through an `Array` and every mention of a member lists the declaring type's own parameters, in order. `N[Wrap[X]]` in `N[X]` is refused, and `Q[Wrap[T]]` in `Q[T]` on both counts. The reason is argued, not proved: a destruction then needs a number of descriptors fixed by the source, not by the value's depth, so it allocates nothing and cannot trap. The rule also refuses some finite groups (a type without parameters mentioning a generic one at `i64`). The other choice, arguing that destroying nested datatypes is bounded, was not taken because I could not make that argument.
3. **G5's budget counts code, not instantiations.** Counted by number, code can grow with the square of the source. The generic family's test is now runnable: each level calls one of its two instantiations, chosen by an argument, so the program has 2^n instantiations and makes n calls.
4. **The `while` check compares the body's end set with the set before the condition** (R93-1). Leaving a block removes what it declared. A `?` and a `return` check the `inout` parameters against everything evaluated before them in the statement. When a `?` returns, the arguments already evaluated for a call that has not begun are destroyed (M5).
5. **Writes need an assignable place, `inout` arguments included** (R93-3). A `let` variable and an `owned` parameter may be moved from, not written. Two places do not overlap once their paths hold two different fields, so `a[i].x` and `a[j].y` are disjoint.
6. **R2 and R4 before step 4**, settled in both drafts with one reason: the heap's platform calls and writable data are then written into the OS layer and into object-code sections from the start.
7. **"No v0.x native target is 32-bit" is withdrawn as a rule.** It is VTX-031's Owner decision 11, a recommendation. RFC-0002's `i64` lengths and indices do not depend on it, since an array a 32-bit target cannot address is the out-of-memory trap.
8. Kept from the first revision: `match` on a place borrows; indirection past a budget rather than a stated limit; aggregates by address with a hidden result address; dead statements checked as if returns fell through; a prelude scope; stack probes as step 3.

## Exact test commands and observed results
The reviewer's programs, decided by hand against this revision's text. The expected outcomes in this table were written from the rules before the model below was run. No v0.2 compiler exists, so nothing here was compiled.

| Program | Rule that decides it | Accepted? | At run time |
| --- | --- | --- | --- |
| R93-1: `while consume(a) { }` | RFC-0001, move rule, `while` row: Mb = {a} is not within the set before the condition, {} | rejected, `use-after-move` | not built. The reviewer's model shows the block taken twice if it were |
| R93-1, the negative asked for: `while c && consume(a) { }` | `&&` row, then `while` row | rejected, `use-after-move` | not built |
| R93-2: `first(p, bump(inout p))`, `P` plain | M7: a plain value passed shared is copied where it stands; M6: a read conflicts with nothing; RFC-0002 "ABI": a copy, since a later argument writes `p` | accepted | exits 1 |
| R93-2: `two(inout x, inout x)`, `x: i64` | M7: every `inout` argument is a borrow; M6: two `inout` spans over one place | rejected, `overlapping-access` | not built |
| R93-3: `while c { let b = Array[i64](); consume(b) }` | block row: leaving the body removes `b` | accepted | each pass makes an array and `consume` destroys it; `b`'s flag says moved, so nothing more is destroyed |
| R93-3: `let a = Array[i64]()` then `push(inout a, 1)` | M6: a write needs an assignable place; RFC-0002 A1 | rejected, `immutable-assignment` | not built |
| R93-3: `f(inout a[i].x, inout a[j].y)` | M6: the paths hold two different fields, `.x` and `.y`, so the places do not overlap | accepted | `i` and `j` are checked where each argument stands; `f` changes two disjoint parts |
| R93-3: `f(a, g()?)`, `a` a local passed `owned` | move rule, `e?` row (no `inout` parameter moved); M5's `return` bullet | accepted | when `g()?` returns an error, the value moved from `a` is destroyed with the statement's temporaries; `a` stays moved-from, so it is destroyed once. If `a` is an `inout` parameter: rejected, `use-after-move` at the `?` |
| R93-4: `a.children = wrap(a)` | M12 and the `P = e` row: `wrap(a)` moves `a`, then the store is to a part of `a` | rejected, `use-after-move` | not built |
| R93-5: `struct N[X] { v: X; c: Array[N[Wrap[X]]] }` and `struct Q[T] { x: Option[Q[Wrap[T]]] }` | RFC-0002 A7 | rejected, `recursive-type` | not built |
| R93-6: `fn main() -> i64 { return len(1) }` | RFC-0003, invalid sources whose first error changes | invalid in both | `unknown-name` in v0.1, a type error in v0.2 |

- `/usr/bin/python3 -I /tmp/claude-1000/s/949422902579/scratchpad/try-012/probes/move_rule_v2.py` is the reviewer's model with this revision's `while` comparison, block rule and `&&`. Observed: `while consume(a) { }` and `while c && consume(a) { }` are rejected; `while consume(a) { a = new() }` and `while c { let b = new(); consume(b) }` are accepted. Run unchecked, `while consume(a) { }` consumes its block twice, and the accepted loop consumes each of its three blocks once. Without the block rule the model rejects the last program, so the block rule is what decides it.
- The shared table was written once and put in RFC-0003 and in VTX-031's RFC from that one text. Its sha256, the same in both, is `692655d1bde2672fed0035419e8a37f53c6a3471d4b03490d24e08edd375b75f`, over the 3,515 bytes from its heading to the next heading.
- `orchestration/checks.sh` is run once on this commit after it is made. Its output is kept in `/tmp/claude-1000/s/949422902579/scratchpad/try-012/checks4.log` and reported to the coordinator with the commit's SHA. It is not quoted here, since recording it would take a further commit.

## Skipped tests and why
No code was written, so the task has no tests of its own. The program table above is a check of the text by hand, not a test.

## Correctness/security review notes
- Every statement about another language, runtime, platform or ABI is marked "from my knowledge, not checked here". This revision adds pointer reversal as a way to destroy with bounded stack and no allocation, Valgrind's Memcheck in V4, and cgroup limits in the fixtures.
- The memory-safety claim rests on M3 to M7, M12, the move rule, A7, a correct compiler and runtime, and step 3's probes. It is argued and to be tested (RFC-0003's V1 to V7), not proved. So are A7's bound on what a destruction needs and "no value can contain itself".

## Known limitations and outstanding questions
- Nothing was measured: K, the code-size budget, P's workloads.
- RFC-0001 is about 4 KB over the 30 KB guide (above).
- A7 refuses some finite groups of types. Whether to widen it is left to a later RFC.
- Open questions remain in each RFC: how an explicit discard is spelled, and what a call with nothing to return gives (RFC-0002, 1 and 6); whether `match` becomes an expression; equality by declaration; L9.

## Review findings and resolution
Findings of the Claude reviewer agent on `e2f47a0` (a same-vendor agent review), as the coordinator disposed of them:

| Finding | Where it is answered |
| --- | --- |
| R93-1, `while` and the set it compares | RFC-0001, "The move rule": a table, one row per construct, saying what set each construct is checked from and compared with; the `while` row compares with the set before the condition. Negative fixtures for a move in a condition and in `&&` inside one |
| R93-2, one answer for `first(p, bump(inout p))`; `two(inout x, inout x)` | RFC-0001 M6, M7, M12 and RFC-0002 "ABI": copy where read, left out where nothing can tell, with its cost; M7 "never borrowed shared"; the declined alternative in RFC-0002 |
| R93-3, four undecided programs | The move rule's block row; M6's assignable places and the overlap of paths; M5's `return` bullet for `?` |
| R93-4, `a.next = a` | `a.children = wrap(a)` in M12, the cycle argument and the fixtures |
| R93-5, budget, nested datatypes, the 2^n test | RFC-0002 G5 (code size), A7 (refusal, with `Q` decided), the runnable test |
| R93-6, prelude names | RFC-0003, the list of invalid sources whose first error changes |
| R93-7, B2's "addresses" | Said once, in VTX-031's `targets.md` B2; cited by RFC-0001's contract table, RFC-0003's step-4 record and the shared table |
| R93-8, this handoff | Base `4b95dda`; the board change named |
| R93-9, size and duplication | The shared table kept once on this side, in RFC-0003, byte-identical to VTX-031's copy; V1 to V7 and P moved to RFC-0003; "Sanitizers do not apply" corrected in V4 |

The pair: the shared table changed in both drafts (stack exhaustion, probes on targets without a guard region, atomics waiting on VTX-031's Owner decisions 4 and 5, 32-bit targets, the order of R2 and R4). How stack exhaustion ends is said in the same words in RFC-0001, the shared table and VTX-031's `targets.md` §4.1.

Earlier findings, on `55116ac` (the specification guardian agent's report and ChatGPT's early findings), were answered in the first revision, `8309ade`. The reviewer above found each answered by a rule or a table, three only by a remark: "with the evidence", since nothing was measured, and the FFI board task and VTX-013's board entry, both the coordinator's to make.

## Next ready tasks and blockers
After acceptance and the owner's decisions: step 1, once VTX-011, VTX-027 and VTX-031's R0 and R1 are done. The coordinator's: a board task for the FFI RFC; VTX-013's entry amended; tasks for the strings and modules RFCs if the owner agrees (Owner decision 11).

## Owner approval if applicable
Twelve matters, in one list: RFC-0003, "Owner decision". VTX-031's Owner decision 11 (32-bit targets) bears on these RFCs too. None has been asked or answered here.
