# Engineering handoff

Task ID: VTX-012
Primary: Claude (implementer agent)
Reviewer: none of this revision. The reviews of earlier heads are listed in RFC-0001's header and answered in the tables at the end; none is independent.
Branch: `docs/VTX-012-memory-type-rfcs`
Base SHA: `4b95dda`, the board's base for the task.
Head SHA: the commit that holds this revision, whose SHA the implementer reports to the coordinator (a file cannot name the commit that holds it). Before it: `55116ac` (the first draft); `8309ade`, `9eb3a32`, `a65e5e1`, `026fa81`, `b9c6736`, and `1915808` with `d38f1a2` (the first six revisions); and the coordinator's commits `b17ed5a`, `e2f47a0`, `d49e9a8`, `2e2d070`, `76a99da`, `31ca1c5`, `2f74305` and `60a160a` (a merge of `main` and board changes).
Status: Proposed. A design draft. This seventh revision, in one commit, answers R93-50, R93-51 and R93-52 of a Claude reviewer agent's same-vendor agent review of `60a160a` (pull request #93, comment 7809516505), each confirmed by the coordinator there, and records the owner's answer of 2026-12-18 to Owner decision 12, as the coordinator reports it (comment 7856168415). After it no Owner decision of VTX-012 waits. The answer accepts no text, and this revision accepts nothing: the three RFCs stay Proposed, and acceptance is the coordinator's step by the first row of the RFC skill after review. VTX-031's draft (pull request #92) is not touched, and the shared table does not change.

## Scope and acceptance criteria
A design task: three RFCs, no code. The acceptance text of VTX-012 in `orchestration/tasks/board.json`, clause by clause:

| Clause | Where it is answered |
| --- | --- |
| Evaluate ownership, GC and reference counting | RFC-0001, "Five options against PILLARS.md" (A, A′, B to E) |
| Evaluate errors, generics and aggregates | RFC-0002, "Summary" and "Alternatives" |
| An approved roadmap for v0.2 | RFC-0003: the order of steps, put to the owner as a change to `ROADMAP.md` (Owner decision 9, answered yes on 2026-12-17 as the coordinator reports it); the change itself is owed, after acceptance |
| It waited for VTX-027 | No longer: the owner's decision of 2026-12-11; `depends_on` is empty on `main`. RFC-0003 proposes that the implementation steps wait for VTX-011 and VTX-027 |
| Each of issue #83's mechanisms: accepted, changed, deferred or rejected, with reason and evidence | RFC-0001, "The mechanisms of issue #83" (nine rows), marked "from my knowledge" where it relies on other languages; nothing was measured |
| The compiler–runtime contract after the issue's table | RFC-0001, "The compiler–runtime contract of issue #83" (seven rows) |
| Compare ownership alone, counting, tracing, actor-local collection and hybrids against PILLARS.md | RFC-0001, "Five options against PILLARS.md" |
| Observable semantics before any mechanism and any performance claim | RFC-0001, M1 to M12 and "The move rule", before "The baseline mechanism"; no performance claim |
| Each safety and concurrency invariant: taken, changed, declined or deferred | RFC-0001, "The invariants of issue #83" (seven rows) |
| Choose the baseline, record what is deferred | RFC-0001, "Summary" and the mechanisms table; Owner decisions 3 and 4, on which they rest, answered yes on 2026-12-17 (RFC-0001's header) |
| Reproducible measurements and verification | RFC-0001, V1 to V7 and P1 to P8; step 4's RT1 to RT5 in RFC-0003 |
| "Independent-of-author" review | RFC-0003, Owner decision 12, answered on 2026-12-18 in one word, "Governance", which the coordinator reads as the recommended answer (the project's rule as GOVERNANCE.md states it, a reviewer agent that did not write the change, never called independent); the reading is the coordinator's |
| Coordinated with issue #48 in VTX-013 | RFC-0001's #48 table; RFC-0003, "What this leaves to other tasks" |
| Changes neither v0.1's scope nor any dependency | RFC-0001, "Problem and motivation"; RFC-0002, "Amendments" (every change is v0.2's, by a step) |
| Issue #84: what depends on the target, and whether the semantics stay portable | RFC-0001 and RFC-0002, "Target dependence" |
| Issue #86: native handles, pinning, callback roots, ARC and JNI | RFC-0001, "What the model allows of issue #86" |

## Specification and ADR references
`docs/specification/language-v0.1.md` sections 1 to 7 (l.44 L5, the reserved words, with no `break` or `continue`; l.49 L4; l.104; l.145 S1; l.177 S4; l.205–216 S5 and S6; l.288 C1; l.378 O5); `grammar.ebnf` l.9 and l.11 (the six statements); ADR-0002 (D1, D2, D4), ADR-0004 (S1 to S8 and "Requirements"), ADR-0005 (T1 to T5, l.34, l.35, l.77), ADR-0006 (O5, O8), ADR-0008, ADR-0009 (Z1 to Z5); `docs/architecture/compiler.md` (l.6 and l.20: typed virtual values, whose definitions dominate their uses, and explicit slots, read again in this revision for the lowering below); `PROJECT.md`; `ROADMAP.md` l.7; `PILLARS.md`; `GOVERNANCE.md` l.11; `.claude/skills/vertex-rfc/SKILL.md`, the first row. Issues #83, #48, #84 and #86, read from the coordinator's copies in earlier revisions, not again; they are design input. Pull request #93's comments 7809516505 (the review of `60a160a`, with the coordinator's dispositions) and 7856168415 (the owner's answer to decision 12), and, for history, 7808899702 (the coordinator's third note) and 7808288048 (the answers of 2026-12-17), read with `gh api`. VTX-031's `docs/rfcs/target-independence.md` and `docs/architecture/targets.md` at `70c1867` (B2, B4, B5), read, not changed.

## Implementation and files changed
Sizes in bytes, before this revision (`60a160a`) and after it:

| File | Before | After |
| --- | --- | --- |
| `docs/rfcs/0001-memory-model.md` | 41,540 | 42,414 |
| `docs/rfcs/0002-types-aggregates-errors-generics.md` | 41,860 | 41,969 |
| `docs/rfcs/0003-v0.2-roadmap.md` | 31,827 | 34,899 |

- **RFC-0003**: RT1 states the rule for descriptors once, for both kinds of function, in a sub-item *Descriptors*: a descriptor's address has a type of its own, the *descriptor reference*; its four sources (an argument, a static descriptor's address, a descriptor another holds, a descriptor built in a frame from references the function has, earlier-built ones among them); its four uses ((a) read by typed operations, which are listed; (b) a source of a later build in the same frame; (c) an argument of a call; (d) in a runtime function, RT2's *call* of the code it names); no other store and no return; why every descriptor reference then names a descriptor that outlives the call, and how the verifier checks it by the type (R93-50). A second sub-item says what the rule forbids beyond what lifetimes need, and why (R93-51). RT1's list of a program function's operations names references to an enum's tag and payload parts, brought by step 2, and moves between place references, which RT5's example needs. RT3 drops its own list and points to RT1. RT5's example names the reads of `Option[T]`'s descriptor, and its negatives gain a conversion to an integer and "static or built". The paragraph before RT1 says "file descriptor" where it meant one, now that descriptors of layouts are a type in the IR. "Owed outside VTX-012's paths" gains the two board tasks answer 11 leads to (R93-52). The status line, the owner list's second bullet and item 12 record decision 12's answer.
- **RFC-0002**: G5's *Data* says a size in shared code is read by an operation RT1 names, and "IR" points to RT1 instead of restating the rule (R93-50).
- **RFC-0001**: the header lists the review of `60a160a` and records decision 12 as answered. "Bounded stack" says how an entry of a work list or a back-link names its type, by a number, never by a descriptor's address, pointing to RT1 for the rule and its reason (R93-51). V7 adds a deep value of a group of two types, with the runtime's functions passing RT1's check.
- This handoff, rewritten for this revision.

This revision changes no board file, and no source, specification or decision; it merges nothing from `main`.

## Decisions (accepted vs proposed)
All are proposed. The ones a reviewer should question first:
1. **The descriptor reference, stated as a type of its own** (RT1). This settles the caveat of the previous handoff, which read the type as implied: it is now said outright, in program and runtime IR, with no conversion to or from an integer, an owned pointer, a place reference or a runtime pointer. Reading is now among the uses, as G5's *Data* and RT5's example already needed; I list what a read gives (size and alignment, a part's offset, the size a move covers, how an enum place says its variant, the descriptors held). If a step needs another read, that list is what grows.
2. **RT1's place references name an enum's tag and payload parts, and moves between place references.** RT5's example cannot be lowered without them (`Some(x)` writes a payload part and a variant). I read them as what step 2's enums and step 6's shared code need, not as new rules, but they are new words in RT1's list, and "step 2's to tags and payloads" says which record brings them. Whether an enum has a tag part at all is A6's choice per instantiation; the read in (a) is worded as "how a place says which variant it holds" for that reason.
3. **R93-51 by keeping the rule and stating its reason, not by narrowing it.** Static descriptors, and built ones stored in a block only while the call lasts, would be safe; but the type does not tell static from built, and "freed before the call returns" is a property of runs, which the verifier does not compute and V1 cannot see for a descriptor in a frame. A narrower rule would move the check from the verifier to the record's contract. Nothing needs it: an entry names its type by a number. How a number finds its descriptor is left to the implementing step, with the count fixed by the source (A7, G5). If a step's method needs a descriptor's address in a block after all, this rule changes, by the first row.
4. **The code a descriptor names is reached only by RT2's *call*.** RT2 already said *call* "takes the code a descriptor names"; RT3 at `60a160a` let "a reference it reads from a descriptor" be read, called and passed. I read those references as the descriptors a descriptor holds, which remain readable and passable, and the code as reached through its descriptor. If a step needs a code reference as a value of its own, this changes.
5. **"File descriptor"** in the paragraph before RT1, where "no number, register or descriptor in the IR" meant the operating system's file descriptor (VTX-031's B2, and its R2, which moves "the descriptor (C3–C6)" to the OS layer); a reader could otherwise take it to forbid layout descriptors.
6. **Decision 12 recorded as the report says, no more**: the owner's word, "Governance"; the coordinator's reading of it as the recommended answer; that reading being the coordinator's, who undertakes to say so if it is wrong. I did not name the other answers offered or what they concern.
7. **The modules RFC's board task is listed apart from "once the RFCs are accepted"**, since answer 11 says "at any time".

## Exact test commands and observed results
Decided by hand before the text was changed, as checks of the text: the uses of a descriptor's address appear in one list only, RT1's, with RT3, RFC-0002's G5 *Data* and "IR" pointing to it; RT5's example lowers with only the operations RT1 names; the shared table keeps its 5,522 bytes and sha256 `4dc28ed6…dcb8`; no sentence of the three RFCs or this handoff says decision 12 waits. The operations the example needs were listed from G5 and A2 before RT1 was rewritten; the lowering below was then checked against the rewritten text. No v0.2 compiler exists, so nothing was compiled and no model was run.

| Finding | Program or text | As the text stood at `60a160a` | Now |
| --- | --- | --- | --- |
| R93-50 | `fn f[T](owned x: T) -> i64 { let o = Some(x); return 0 }` as shared code at an owning `T` | RT1 gave a program function no read of a descriptor, yet `o`'s storage, the payload's offset, the size moved and the variant all come from `Option[T]`'s or `T`'s descriptor; RT1, RT3 and "IR" gave three different lists | lowered below with RT1's operations only; one list, RT1's |
| R93-50 | the build operation's sources | "from static descriptors and the descriptors the function received", while its address could be "a part of a later such operation" | sources are any descriptor references the function has, earlier-built ones among them |
| R93-51 | destroying, copying and comparing a deep `A`/`B` value (`struct A { bs: Array[B] }`, `struct B { xs: Array[A] }`) | an entry that must say its type had no way to, under RT3; the reason given covered keeping past a call only | an entry names its type by a number (RFC-0001, "Bounded stack"); RT1 gives the reason; V7 tests it |
| R93-52 | answer 11's consequences outside the paths | the modules and strings RFCs' board tasks missing | listed |

The lowering of RT5's example, by hand. `T` is owning, so `x` arrives as the address of a place whose value `f` takes (RFC-0002, "ABI"):

```text
fn f·shared(dT: descriptor reference, x: place reference at T) -> i64    program function
  dO = build Option[·] from dT         built in f's frame (RT1); dT used by (b)
  o  = storage of dO's size at entry   (a): size and alignment; probed by step 3's loop
  p  = reference to o's Some payload   a part of a place; (a): its offset, from dO
  move x to p, at T                    a move between place references; (a): the size, from dT
  mark o as Some                       (a): how dO says the variant; a store through a part
  destroy(o, dO)                       a runtime operation; dO used by (c); M5, before the return
  return 0                             a scalar
```

`dT` and `dO` are never stored but by the build, which writes `dT` into `dO`'s words, and never returned. Inside the runtime's `destroy(o, dO)`: which variant `o` holds, read from `dO` by (a); for `Some`, the descriptor `dO` holds for the payload, read by (a), and its destroy code called by RT2's *call*, (d), with that descriptor as an argument, (c). A shared callee `g[U]` given `dT` builds `Option[U]`'s descriptor in its own frame from it in the same way.

- The shared table, from its heading to the next heading, is the same as in VTX-031's draft at `70c1867`: 5,522 bytes, sha256 `4dc28ed66ccd64adb4a08772b7c21d64c284068c64af50fac1a51e3dc314dcb8`, measured with Python on this revision and on `git show 70c1867:docs/rfcs/target-independence.md`, unchanged by this revision.
- A search of the three RFCs for every statement about a descriptor's address ("stores or returns", "never stored", "descriptor's address", "descriptor reference" and the like) finds the rule's list in RT1 only; RFC-0001's "Bounded stack", RFC-0002's G5 and "IR", and RT3 point to it.
- A search, sentence by sentence, for "12" beside "wait", "asked" or "not yet" in the three RFCs and this handoff finds no sentence that says decision 12 waits or was not asked: only RFC-0001's header, which says no decision waits, a date, and this section's own description of the check.
- `orchestration/checks.sh` is run once on the commit that holds this revision, after it is made, with its log in `/tmp/claude-1000/s/865087455363/scratchpad/rev-1218/`, and reported to the coordinator with the commit's SHA, not quoted here, since that would take a further commit.

## Skipped tests and why
No code was written, so the task has no tests of its own. The table and the lowering above are checks of the text by hand, not tests. "Expectations written before the implementation" applies only as the checks named at the head of the section above.

## Correctness/security review notes
- Every statement about another language, runtime, platform or ABI is marked "from my knowledge, not checked here". This revision adds none.
- The memory-safety claim rests on M3 to M7, M12, the move rule and its two premises (S5; no `break` or `continue`), A7, G5's instantiation rule, the ABI's two address rules, a correct compiler and runtime, step 3's probes and step 4's RT1 to RT5, now with RT1's rule for descriptor references in every function. It is argued and to be tested (V1 to V7, RT5), not proved.

## Known limitations and outstanding questions
- Nothing was measured: K, the code-size budget, P's workloads, RT4's bound.
- A7 and G5's instantiation rule refuse some well-typed programs; a later RFC may widen them.
- Open questions remain in each RFC: how an explicit discard is spelled, what a call with nothing to return gives, whether a form moves a whole variable into a `match` (RFC-0002, 1, 6 and 7), whether `match` becomes an expression, equality by declaration, L9.
- Found while lowering RT5's example, outside the three findings, not changed: **(1)** RT3's pointer sources do not name a place reference a runtime function receives, and it says destroy, copy and compare "touch only live blocks"; if step 6's record keeps shared code's run-time-sized values on the stack, as G5's *Data* allows, `destroy(o, dO)` reaches `o` in `f`'s frame by an address RT3 does not list. If the record puts them on the heap, `o` is a block and the text holds. **(2)** RFC-0002's "ABI" passes `i64` and `Bool` by value and aggregates by address, and says nothing of a `T` argument or result of shared code, which one body serves for both; the lowering above takes `T` owning, as RT5 does. Neither draft decides either; each is a question for the coordinator, not answered here.
- Not checked: the issues' texts; whether a descriptor needs code for comparison as well as for destroying and copying (left open by the reviewer of `31ca1c5`, and by me); whether this branch merges cleanly with `main` (not merged, as the brief asks); whether the owner meant what the coordinator reads in "Governance".

## Review findings and resolution
The findings of the review of `60a160a`, each verified against the text at that head before it was changed:

| Finding | Verified | Where it is answered |
| --- | --- | --- |
| R93-50, the rule for a descriptor's address stated three ways, and RT1 allowing no read that RT5's example needs | True: RT1 listed only a call's argument and a later build; RT3 added "to read that descriptor"; RFC-0002's "IR" said "no function stores", while RT1's build stores the descriptors it is built from; `o`'s size and the payload's offset come from a descriptor (G5, *Data*) | RFC-0003, RT1's *Descriptors* (the one list, the type said outright, the build's sources); RT3 and RFC-0002's G5 *Data* and "IR" point to it; RT5; the lowering above |
| R93-51, RT3 forbidding any store of a descriptor's address, static ones included, while "Bounded stack" allows work lists and names pointer reversal, whose entries must say their type in a group of several types | True: the reason given, "nothing needs to keep one", covered keeping an address past a call, not storing it during one | RFC-0003, RT1's *What the rule forbids, and why* (the rule kept, with its reason); RFC-0001, "Bounded stack" (an entry names its type by a number) and V7 (the `A`/`B` group) |
| R93-52, the list of what is owed outside the paths lacking what answer 11 leads to | True: item 11 says the coordinator proposes a modules RFC's task, at any time, and a strings RFC's, after step 5 | RFC-0003, "Owed outside VTX-012's paths" |

The review's other points: the guardian's report on this head, the reviewer agent's approval of the change that accepts the RFCs and the report to the owner are the coordinator's steps; decision 12 is now answered (below); the pull request's description is the coordinator's.

Earlier findings (R93-1 to R93-32, R93-40 and R93-41, R93-GPT-3 to R93-GPT-5, G9293c-1 to G9293c-7, G9293d-1, G9293d-2 and G9293d-3's part on RT1, R92-41's part on #93, the coordinator's three notes of 2026-12-17, and the reports on `55116ac` and `d49e9a8`) were answered in `8309ade`, `9eb3a32`, `a65e5e1`, `026fa81`, `b9c6736`, `1915808` and `d38f1a2`; the reviewer of `60a160a` found those still open at `31ca1c5` answered.

## Next ready tasks and blockers
Merging as Proposed needs no owner answer, and no Owner decision of VTX-012 waits. Nothing is acted on before acceptance: no `ROADMAP.md` change, no step or FFI task, no edit to VTX-013's row. Owed, each by a reviewed change of its own (RFC-0003, "Owed outside VTX-012's paths"): after acceptance, `ROADMAP.md`'s paragraph (answers 9 to 11) and the board tasks of steps 1 to 5; the modules RFC's board task at any time and the strings RFC's after step 5 (answer 11). Then step 1, once its task exists (proposed after VTX-011 and VTX-027) and VTX-031's R0 and R1 are done.

## Owner approval if applicable
Sixteen matters, in one list: RFC-0003, "Owner decision". The owner answered 3, 4, 9, 10 and 11 on 2026-12-17, yes to each as recommended, and 12 on 2026-12-18 with the word "Governance", which the coordinator reads as the recommended answer; each as the coordinator reports the session, and the reading of 12 is the coordinator's. The answers accept no text. 1, 2, 5 to 8 and 13 to 16 are reported with acceptance and may be overruled. VTX-031's Owner decision 11 (no 32-bit native target in v0.x until demand is shown), which these RFCs cite, was answered as recommended on 2026-12-17.
