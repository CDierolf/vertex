# Engineering handoff

Task ID: VTX-012
Primary: Claude (implementer agent)
Reviewer: none of this revision. The reviews of earlier heads are listed in RFC-0001's header and answered in the tables at the end; none is independent.
Branch: `docs/VTX-012-memory-type-rfcs`
Base SHA: `4b95dda`, the board's base for the task.
Head SHA: the commit that adds this revision's second part, whose SHA the implementer reports to the coordinator (a file cannot name the commit that holds it). Before it: `55116ac` (the first draft), `8309ade`, `9eb3a32`, `a65e5e1`, `026fa81` and `b9c6736` (the first five revisions), `1915808` (this revision's first part), and the coordinator's commits `b17ed5a`, `e2f47a0`, `d49e9a8`, `2e2d070`, `76a99da`, `31ca1c5` and `2f74305` (a merge of `main` and board changes).
Status: Proposed. A design draft. This sixth revision, in two commits, carries the owner's answers of 2026-12-17 to Owner decisions 3, 4, 9, 10 and 11, as the coordinator reported them on pull request #93 (comment 7808288048), and answers what was still open: R93-40 and R93-41 of a Claude reviewer agent's same-vendor agent review of `31ca1c5`, G9293d-1 and G9293d-3's part on RT1 of the Claude specification guardian agent's report on `31ca1c5` and `7b7e92e`, the coordinator's two notes of 2026-12-17 (comment 7808028853) and, in the second commit, the coordinator's third note, on text the first commit added (comment 7808899702). It was made together with VTX-031's revision (pull request #92), by the same writer, so that the shared table stays the same in both. The answers accept no text, and this revision accepts nothing: the three RFCs stay Proposed, acceptance is the coordinator's by the first row of the RFC skill after review, and Owner decision 12 still waits.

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
| "Independent-of-author" review | RFC-0003, Owner decision 12, still waiting |
| Coordinated with issue #48 in VTX-013 | RFC-0001's #48 table; RFC-0003, "What this leaves to other tasks" |
| Changes neither v0.1's scope nor any dependency | RFC-0001, "Problem and motivation"; RFC-0002, "Amendments" (every change is v0.2's, by a step) |
| Issue #84: what depends on the target, and whether the semantics stay portable | RFC-0001 and RFC-0002, "Target dependence" |
| Issue #86: native handles, pinning, callback roots, ARC and JNI | RFC-0001, "What the model allows of issue #86" |

## Specification and ADR references
`docs/specification/language-v0.1.md` sections 1 to 7 (l.44 L5, the reserved words, with no `break` or `continue`; l.49 L4; l.104; l.145 S1; l.177 S4; l.205–216 S5 and S6; l.288 C1; l.378 O5); `grammar.ebnf` l.9 and l.11 (the six statements); ADR-0002 (D1, D2, D4), ADR-0004 (S1 to S8 and "Requirements"), ADR-0005 (T1 to T5, l.34, l.35, l.77), ADR-0006 (O5, O8), ADR-0008, ADR-0009 (Z1 to Z5); `docs/architecture/compiler.md`; `PROJECT.md`; `ROADMAP.md` l.7; `PILLARS.md`; `GOVERNANCE.md` l.11; `.claude/skills/vertex-rfc/SKILL.md`, the first row. Issues #83, #48, #84 and #86, read from the coordinator's copies in earlier revisions, not again in this one; they are design input. Pull request #93's comments 7642935489 (the review of `31ca1c5`), 7643043928 (the guardian's report), 7808028853 (the coordinator's notes), 7808288048 (the owner's answers) and 7808899702 (the coordinator's third note), read with `gh api`. VTX-031's draft as revised with this revision.

## Implementation and files changed
Sizes in bytes, before this revision (`31ca1c5`) and after it:

| File | Before | After |
| --- | --- | --- |
| `docs/rfcs/0001-memory-model.md` | 40,391 | 41,540 |
| `docs/rfcs/0002-types-aggregates-errors-generics.md` | 39,939 | 41,860 |
| `docs/rfcs/0003-v0.2-roadmap.md` | 27,210 | 31,827 |

- **RFC-0001**: the header lists the review and the guardian's report on `31ca1c5`, records that the parts resting on Owner decisions 3 and 4 no longer wait, and names decision 12 as what still waits. The Summary's "Reason" and "Compatibility and migration" point to "Value types, and a reference type later" instead of restating it (R93-40). The move rule states that it relies on S5 and on there being no `break` or `continue` (note 1). The "Lengths and indices" row records Owner decision 11 of VTX-031 as answered.
- **RFC-0002**: the header records decision 4 as answered. A2 says how an owning payload of a `let` variable is taken, by the three ways the rules already give, and that a `match` on the variable borrows it (note 2), with a negative and three positive fixtures under "Enums". G5 points to RT1's operation, and "IR" says no function stores or returns a descriptor (note 3). The ABI section's heading names `inout` arguments (G9293d-1). The 32-bit row records Owner decision 11 of VTX-031 as answered. Open question 6 carries the move rule's row for a body that ends without `return` (note 1); open question 7 records, undecided, a form that would move a whole variable into a `match` (note 2).
- **RFC-0003**: the status line, the Summary, step 8, "Proposed change to `ROADMAP.md`", "Conformance tests" and the owner list record the answers of 2026-12-17; the list names 12 alone as waiting and what is owed outside the paths. RT1, RT3 and RT5 gain the descriptors G5 builds in a frame (R93-41, G9293d-3); in the second commit, RT3 holds runtime functions to RT1's rule for a descriptor's address, with the verifier's check by type, and RT5 gains its negatives and mutant (note 3). Owner decision 15 names `inout` arguments (G9293d-1). Three rows of the shared table change, the same in VTX-031's RFC: the convention row names `inout` arguments (G9293d-1); the atomics and 32-bit rows record VTX-031's answered decisions 4, 5 and 11.
- This handoff, rewritten for this revision.

This revision changes no board file, and no source, specification or decision; it merges nothing from `main`.

## Decisions (accepted vs proposed)
All are proposed. The ones a reviewer should question first:
1. **The use of a descriptor built in a frame** (RT1): its address, like any descriptor address a function receives, is used only as an argument of a call the function makes and as a part of a later descriptor construction in its frame, and is never returned or stored by any other operation. I read this from G5's "owned by that frame and gone with it" and from RFC-0002's test that a value of a type named in shared code is destroyed by its caller "from the caller's own descriptor". If a later step wants a value to carry its descriptor, this rule is what changes. Note 3 extends the rule to runtime functions (RT3), which never store or return a descriptor's address either; the verifier checks it by the type that RT1's rule already needs to tell a descriptor's address apart in a program function. I read that type as implied by RT1 and RT3's "typed operation", not as new; if the record chose to leave descriptor addresses untyped in runtime IR, the check would fall to RT2's contract and V1 would need a frame-level identity, which would be a change of the criteria.
2. **Note 2 answered by what the rules already give, not by a new form.** A2 now names the three ways (match the call, `?`, a function taking the variable `owned`) and the `cannot-move` of `return v` after `match r`. A form that moves a whole variable into a `match` would add to M3's consuming uses, a change of meaning, so it is open question 7, not decided.
3. **Note 1 as a stated premise**: the move rule says it relies on S5 and on the absence of `break` and `continue`, and open question 6's answer brings the row for a body's end. No rule changes.
4. **R93-40 by pointers**: decision 4 is answered, so nothing need join a list of what waits; the two sentences now point to the section instead of restating it, so the matter is stated once.
5. **The shared table's convention row is renamed** "The calling convention for aggregates and `inout` arguments" (G9293d-1), and its atomics row now says the multicore claims wait for the backend and machine decisions 4 and 5 provide, not for the decisions. Both rows change in both drafts.
6. **"No section's text rests on decision 12"** (RFC-0003's owner list) is my reading of what decision 12 asks: who reviews for acceptance. Whether acceptance waits for its answer is not said here; it is the coordinator's and the owner's.
7. **The board tasks of steps 1 to 5** are listed as owed beside `ROADMAP.md`; the brief named only `ROADMAP.md` for this draft.

## Exact test commands and observed results
The programs of this revision's findings, decided by hand before the text was changed. No v0.2 compiler exists, so nothing was compiled and no model was run.

| Finding | Program or text | As the text stood at `31ca1c5` | Now |
| --- | --- | --- | --- |
| R93-41 | `fn f[T](owned x: T) -> i64 { let o = Some(x); return 0 }` as shared code at an owning `T` | no RT1 operation builds `Option[T]`'s descriptor in `f`'s frame, and RT3 gives no source for its address | RT1's operation builds it; RT3 lists its address; RT5 tests it and a callee building `Option[U]` from it, with V1 reporting no leak, and the negatives of the address returned and stored in a slot |
| Note 2 | `let r = compute()`, `r: Result[Array[i64], E]`, then `match r { Ok(v) { return v } else { return Array[i64]() } }` | `cannot-move` at `return v` by M3 and A2, said nowhere for a `let` variable | the same, stated in A2 with its fixture; accepted, by the rules as they stood: `match compute() { … }`, `match take(r) { … }`, `let v = r?` |
| Note 1 | a function whose body ends with an `inout` parameter moved and no `return` | not expressible: S5 refuses it | the same; the move rule states that it relies on S5, and open question 6 carries the row |
| Note 3 | a runtime `destroy` that stores the descriptor address it received in the block it frees, or in the allocator's state, or returns it, called from `f[T]`'s frame | allowed by RT1 to RT3 as `1915808` stood: RT1's check covers program functions only, RT2 lets runtime IR store a pointer in a live block, and V1 sees blocks, not frames | refused by the verifier in every function (RT3), with RT5's three negatives and the mutant that drops the check |
| G9293d-1 | `fn bump(inout x: i64)` called as `bump(inout n)` | RFC-0002 passed `x` by address; Owner decision 15, the ABI heading and the shared row named aggregates only | all three name `inout` arguments of any type |

- The shared table, from its heading to the next heading, is the same in both drafts: 5,522 bytes, sha256 `4dc28ed66ccd64adb4a08772b7c21d64c284068c64af50fac1a51e3dc314dcb8`, compared with Python byte for byte and with `diff`. Before this revision it was 5,356 bytes, sha256 `3e761f6d50b3b5ee5fe5e2e8b24f19addf94be34417c8779f0f6dfb30f359ee7`, in both, which I measured again by the same method before changing it.
- The shared table is unchanged by the second commit: the same 5,522 bytes and sha256, compared again with VTX-031's draft.
- `orchestration/checks.sh` is run once on each commit of this revision after it is made, on the first in `/tmp/claude-1000/s/405684836971/scratchpad/rev-1217/checks-012.log` (all nine checks passed on `1915808`, exit 0) and on the second in `/tmp/claude-1000/s/405684836971/scratchpad/rev-1217/checks-012b.log`, reported to the coordinator with the commit's SHA, not quoted here, since that would take a further commit.

## Skipped tests and why
No code was written, so the task has no tests of its own. The table above is a check of the text by hand, not a test. "Expectations written before the implementation" does not apply.

## Correctness/security review notes
- Every statement about another language, runtime, platform or ABI is marked "from my knowledge, not checked here". This revision adds none.
- The memory-safety claim rests on M3 to M7, M12, the move rule and its two premises (S5; no `break` or `continue`), A7, G5's instantiation rule, the ABI's two address rules, a correct compiler and runtime, step 3's probes and step 4's RT1 to RT5, now with step 6's descriptors built in a frame. It is argued and to be tested (V1 to V7, RT5), not proved.

## Known limitations and outstanding questions
- Nothing was measured: K, the code-size budget, P's workloads, RT4's bound.
- RFC-0001 and RFC-0002 are each 11 to 12 KB over the 30 KB guide, and RFC-0003 now about 2 KB over it.
- A7 and G5's instantiation rule refuse some well-typed programs; a later RFC may widen them.
- Open questions remain in each RFC: how an explicit discard is spelled, what a call with nothing to return gives, whether a form moves a whole variable into a `match` (RFC-0002, 1, 6 and 7), whether `match` becomes an expression, equality by declaration, L9.
- Not checked in this revision: the issues' texts; whether a descriptor needs code for comparison as well as for destroying and copying (the reviewer of `31ca1c5` left it open, and so do I); whether this branch merges cleanly with `main` (not merged, as the brief asks; `git diff --stat 4b95dda e612d55` over `docs/rfcs/` and this handoff is empty, so `main` has not touched these files).

## Review findings and resolution
The findings still open at `31ca1c5`, one row each:

| Finding | Where it is answered |
| --- | --- |
| R93-40, two restatements of Owner decision 4 outside the header's list | RFC-0001, the Summary's "Reason" and "Compatibility and migration": each points to "Value types, and a reference type later". With decision 4 answered, the header no longer lists anything as waiting |
| R93-41, descriptors G5 builds in a frame | RFC-0003, RT1 (the operation and the use of its address), RT3 (its address as a source), RT5 (positive and negative tests); RFC-0002, G5 (pointer to RT1) |
| G9293d-1, `inout` arguments by address named only for aggregates | RFC-0003, Owner decision 15 and the shared table's convention row; RFC-0002, the ABI heading; VTX-031's `targets.md` B3 and RFC, the same row |
| G9293d-2, nothing accepted before this revision | Nothing to change in the text: it is the coordinator's commitment. This revision accepts nothing and says nothing of when acceptance comes |
| G9293d-3, its part on RT1 | As R93-41 (its part on R4's row is VTX-031's) |
| Coordinator's note 1, the move rule relies on every function returning (open question 6) and on v0.2 having no `break` or `continue` | RFC-0001, "The move rule", the paragraph after the table; RFC-0002, open question 6 |
| Coordinator's note 2, how a `let` variable holding an enum is consumed | RFC-0002, A2 and the "Enums" fixtures; open question 7 for a new form, not decided |
| Coordinator's note 3, RT3's claim covered program functions only, and runtime functions could keep a frame-built descriptor's address | Verified against `1915808`: true. RFC-0003, RT3 (a runtime function never stores or returns a descriptor's address; the verifier checks it by type in every function), RT1 (points to RT3), RT5 (three negatives and a mutant); RFC-0002, "IR" |

The owner's answers, as the coordinator reported them on 2026-12-17, and where each is recorded:

| Owner decision | Recorded in |
| --- | --- |
| 3 and 4 | RFC-0003's owner list (preamble and items 3, 4); RFC-0001's header; RFC-0002's header (4) |
| 9 | RFC-0003's status, "Proposed change to `ROADMAP.md`", the owner list (item 9 and "Owed") |
| 10 | RFC-0003's status, Summary, step 8, "Conformance tests", the owner list (item 10) |
| 11 | RFC-0003's status, Summary, the modules paragraph, the owner list (item 11) |
| 12 | Not asked: RFC-0003's status and owner list say it still waits |

Earlier findings (R93-1 to R93-32, R93-GPT-3 to R93-GPT-5, G9293c-1 to G9293c-7, R92-41's part on #93, and the reports on `55116ac` and `d49e9a8`) were answered in `8309ade`, `9eb3a32`, `a65e5e1`, `026fa81` and `b9c6736`; the reviewer of `31ca1c5` found R93-30 to R93-32 and R92-41's part fixed.

## Next ready tasks and blockers
Merging as Proposed needs no owner answer. Nothing is acted on before acceptance: no `ROADMAP.md` change, no step or FFI task, no edit to VTX-013's row. Owed after acceptance, each by a reviewed change of its own: `ROADMAP.md`'s paragraph (answers 9 to 11) and the board tasks of steps 1 to 5. Then step 1, once its task exists (proposed after VTX-011 and VTX-027) and VTX-031's R0 and R1 are done.

## Owner approval if applicable
Sixteen matters, in one list: RFC-0003, "Owner decision". The owner answered 3, 4, 9, 10 and 11 on 2026-12-17, yes to each as recommended, as the coordinator reports the session; the answers accept no text. 12 was not asked and waits. 1, 2, 5 to 8 and 13 to 16 are reported with acceptance and may be overruled. VTX-031's Owner decision 11 (no 32-bit native target in v0.x until demand is shown), which these RFCs cite, was answered as recommended the same day.
