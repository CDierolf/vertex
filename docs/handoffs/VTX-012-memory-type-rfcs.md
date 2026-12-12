# Engineering handoff

Task ID: VTX-012
Primary: Claude (implementer agent)
Reviewer: none of this revision. The reviews of earlier heads are listed in RFC-0001's header and answered in the table at the end; none is independent.
Branch: `docs/VTX-012-memory-type-rfcs`
Base SHA: `4b95dda`, the board's base for the task.
Head SHA: the commit that adds this revision, whose SHA the implementer reports to the coordinator (a file cannot name the commit that holds it). Before it: `55116ac` (the first draft), `8309ade`, `9eb3a32`, `a65e5e1` and `026fa81` (the first four revisions), and the coordinator's commits `b17ed5a`, `e2f47a0`, `d49e9a8`, `2e2d070` and `76a99da` (a merge of `main` and board changes).
Status: Proposed. A design draft. The board on `main` gives VTX-012 no dependency: on 2026-12-11 the owner decided that its draft starts at once, beside the remaining work on v0.1. This fifth revision answers, as the coordinator disposed of them on pull request #93, findings R93-30 to R93-32 of a Claude reviewer agent's same-vendor agent review of `76a99da`, and the part of R92-41 (the review of VTX-031's `9759c21`) that falls on RFC-0003. It was made together with VTX-031's draft (pull request #92), by the same writer, so that the pair agree. It is to merge as Proposed, which needs no owner answer. Acceptance is by the first row of the RFC skill: what rests on the owner's waiting decisions waits for the owner's answer, as the RFC headers and RFC-0003's status name it, and the rest is reported to the owner, who may overrule it.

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
Sizes in bytes, before this revision (`026fa81`) and after it:

| File | Before | After |
| --- | --- | --- |
| `docs/rfcs/0001-memory-model.md` | 40,273 | 40,391 |
| `docs/rfcs/0002-types-aggregates-errors-generics.md` | 39,827 | 39,939 |
| `docs/rfcs/0003-v0.2-roadmap.md` | 26,839 | 27,210 |

- **RFC-0001**: the header adds the review of `76a99da` and the two invariant rows that wait for Owner decisions 3 and 4 (R93-30); M12's root is one that is not a variable or parameter, and a parenthesised place is that place (R93-31), with a fixture. Cut to offset: M12's example of a call root (the fixtures have it).
- **RFC-0002**: the header names the "Classes with reference semantics" row as waiting for Owner decision 4 (R93-30); the section 5.1 row follows M12's new words.
- **RFC-0003**: RT1's shrink and RT5's `pop` with its mutant (R93-32); RT2's indirect *call* and RT3's static descriptors (R92-41); the owner list's preamble and item 16 follow. Cut to offset: the status line's sentence on what does not wait.
- This handoff, rewritten for this revision.

This revision changes no board file, and no source, specification or decision. The table shared with VTX-031 is unchanged.

## Decisions (accepted vs proposed)
All are proposed. The ones a reviewer should question first:
1. **Shrink** (RT1) lowers a length once the elements past it are moved out or destroyed; `pop` is a move out of the last element's place, then a shrink by one. A set-length operation that also destroyed would have been the other choice; a shrink that does not destroy keeps destruction in one place (destroy).
2. **The indirect call is a trusted primitive** (RT2), runtime-only, whose target is the code a descriptor names and whose signature the descriptor's kind fixes; program functions reach it only through destroy and copy.
3. **A static descriptor's references** are got only by a typed operation that VTX-031's B5 has the CPU backend lower to a load and an add (RT3), so on Linux no load-address relocation exists and no pointer is made from an integer.
4. Kept from earlier revisions: M12's order, the ABI's address rules, place references, two lifetime levels, the owner's list of sixteen in two kinds.

## Exact test commands and observed results
The programs of this revision's findings, decided by hand before the text was changed. No v0.2 compiler exists, so nothing was compiled and no model was run.

| Finding | Program or text | As the text stood at `76a99da` | Now |
| --- | --- | --- | --- |
| R93-31 | `let mut a = Array[i64](); push(inout a, 1); let n = (a)[0]; return len(a)` | accepted, or `use-after-move` if `(a)` is moved into a temporary | accepted, `(a)` being the place `a`; exits 1 |
| R93-32 | `let mut a = Array[i64](); push(inout a, 7); let x = pop(inout a); return len(a)` | no lowering RT1 allowed | accepted; the element moved out, then a shrink; exits 0, and the mutant of a shrink that keeps the length exits 1 |
| R93-30 | accepting RFC-0001 and RFC-0002 without Owner decisions 3 and 4 | would accept "No global pause", "Weak references and finalisation declined" and the declined reference classes | those three stay Proposed (the headers) |
| R92-41 | a destructor named by a static descriptor, on Linux | no stated source for that pointer | RT3's typed operation; destroy calls it by RT2's *call* |

- The shared table is unchanged in both drafts: 5,356 bytes from its heading to the next heading, sha256 `3e761f6d50b3b5ee5fe5e2e8b24f19addf94be34417c8779f0f6dfb30f359ee7`, compared with Python against `/tmp/claude-1000/s/949422902579/scratchpad/try-012/shared-table-r3.md`.
- `orchestration/checks.sh` is run once on this commit after it is made. Its output is kept in `/tmp/claude-1000/s/949422902579/scratchpad/try-012/checks8.log` and reported to the coordinator with the commit's SHA, not quoted here, since that would take a further commit.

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
As the coordinator disposed of them on pull requests #93 and #92, one row per finding:

| Finding | Where it is answered |
| --- | --- |
| R93-30, the invariants and RFC-0002 l.122 waiting for Owner decisions 3 and 4 | RFC-0001's header; RFC-0002's header (it no longer says nothing waits); RFC-0003's owner preamble |
| R93-31, a parenthesised root | RFC-0001 M12 and its fixture; RFC-0002's section 5.1 row; RFC-0003 Owner decision 16 |
| R93-32, `pop` | RFC-0003 RT1 (shrink) and RT5 (`pop`, and its mutant) |
| R92-41 on #93, static descriptors and an indirect call | RFC-0003 RT3 (the typed operation of VTX-031's B5) and RT2 (*call*) |

Earlier findings (R93-1 to R93-26, R93-GPT-3 to R93-GPT-5, G9293c-1 to G9293c-7, and the reports on `55116ac` and `d49e9a8`) were answered in `8309ade`, `9eb3a32`, `a65e5e1` and `026fa81`; the reviewer of `76a99da` found R93-20 to R93-26 fixed and G9293c-1, 2, 3 and 5 answered, G9293c-4 in part (R93-30).

## Next ready tasks and blockers
Merging as Proposed needs no owner answer. Nothing is acted on before acceptance: no `ROADMAP.md` change, no step or FFI task, no edit to VTX-013's row. After acceptance and the owner's answers: step 1, once its board task exists (proposed after VTX-011 and VTX-027) and VTX-031's R0 and R1 are done.

## Owner approval if applicable
Sixteen matters, in one list: RFC-0003, "Owner decision". Items 3, 4 and 9 to 12 wait for the owner's answer; items 1, 2, 5 to 8 and 13 to 16 are reported with acceptance and may be overruled. VTX-031's Owner decision 11 (32-bit targets) bears on these RFCs too. None has been asked or answered here.
