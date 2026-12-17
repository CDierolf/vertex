# Engineering handoff

Task ID: VTX-031
Primary: Claude (implementer agent)
Reviewer: none of this revision. The reviews of earlier heads are listed in the RFC's header and answered in the tables at the end; none is independent.
Branch: `docs/VTX-031-target-independence`
Base SHA: `4b95dda`, the board's base for the task. The documents were first written on `5f8702b`.
Head SHA: the commit that adds this revision, whose SHA the implementer reports to the coordinator (a file cannot name the commit that holds it). Before it: `00c37f7` and `742d70a` (the first draft and the record of its checks), `d0068ae`, `8983a36`, `88938cc`, `fa9923b` and `a2a8ff0` (the first five revisions), and the coordinator's commits `073079b`, `fb54c5c`, `9be84ff`, `ac62cf3`, `9759c21` and `7b7e92e` (a merge of `main` and board changes).
Status: Proposed. A design draft, started in parallel with the remaining v0.1 work by the owner's decision in the coordinator's session of 2026-12-11. This sixth revision carries the owner's answers of 2026-12-17 to Owner decisions 1 to 12, as the coordinator reported them on pull request #92 (comment 7808329230), and answers what was still open: R92-50 and R92-51 of a Claude reviewer agent's same-vendor agent review of `7b7e92e`, and G9293d-1 and G9293d-3's part on R4's row of the Claude specification guardian agent's report on `31ca1c5` and `7b7e92e`. It was made together with VTX-012's revision (pull request #93), by the same writer, so that the shared table stays the same in both. The answers accept no text, and this revision accepts nothing: the RFC and `targets.md` stay Proposed, acceptance is the coordinator's by the first row of the RFC skill after review, and Owner decision 13 still waits.

## Scope and acceptance criteria
A design task. No backend, executable writer or runtime for another target is built. The acceptance text of VTX-031 in `orchestration/tasks/board.json` is the definition of done. Each clause is answered in:
- **Measure the compiler as it stands**: `docs/architecture/targets.md` section 1, fifty-eight entries, each with its file and line or its section.
- **The accepted decisions that assume Linux, each named**: `targets.md` section 1a, S1 to S17, with what is not accepted said in its heading.
- **Each of issue #84's points, with its disposition**: RFC, "Issue #84, point by point".
- **Decide the boundaries**: `targets.md` sections 2 (B0–B7) and 5. **Propose tiers and what each needs**: RFC, "Tiers of targets and their evidence"; Owner decisions 1, 2 and 10, on which it rests, answered yes on 2026-12-17.
- **Which choices bind VTX-012 and VTX-013**: RFC, "Implementation dependencies", and the table "What this leaves to other tasks", byte-identical to VTX-012's RFC-0003.
- **Weigh the issue's order of work**: RFC, the last row of the issue #84 table (Owner decision 3, answered).
- **The evidence the issue asks for**, with emulation and skips reported: RFC, the tiers, the evidence record and "Conformance tests".
- **Owner-reserved matters** (tiers that promise support, roadmap, SDK licences, signing, distribution, cost): RFC, "Owner decision", thirteen items; 1 to 12 answered on 2026-12-17 as recommended, as the coordinator reports the session, and 13 waiting.
- **Issue #86's three boundary points**: RFC, "Issue #86: what belongs to the boundaries".
- **The first refactoring steps**: RFC, R0–R4, with the gate that compares output.

## Specification and ADR references
The specification, sections 4.4, 5.2–5.4 (l.276), 6.1–6.3 (l.327), O7 and O8. ADR-0001 (Proposed), ADR-0004 (S7), ADR-0005 (l.34, l.35, l.77, T1, T4, T5), 0006 (l.74), 0008, 0009 (l.52, l.122, l.123, l.133), 0010, 0011 and 0012. `docs/architecture/compiler.md` (l.3, l.11, l.19, l.21, l.22), `AGENTS.md`, `PROJECT.md` (l.8), `ROADMAP.md`, `PILLARS.md` and `GOVERNANCE.md`. `compiler/codegen/x86_64/bound.rs` l.23 and l.31; new in this revision, `compiler/codegen/x86_64/mod.rs` l.274–292 (CALL, JMP and Jcc, each with a 32-bit displacement) and `compiler/codegen/x86_64/generate/function.rs` l.146 and l.173 (the division guards' jumps to the trap entries), read at this branch's head and the same on `main` at `e612d55`. Pull request #92's comments 7642974341 (the review of `7b7e92e`), 7643044307 (the guardian's report) and 7808329230 (the owner's answers), read with `gh api`. Issues #84, #86 and #48, read from the coordinator's copies in earlier revisions, not again in this one; they are design input. VTX-012's RFC-0001 to RFC-0003, as revised with this revision.

## Implementation and files changed
Sizes in bytes, before this revision (`7b7e92e`) and after it:

| File | Before | After |
| --- | --- | --- |
| `docs/architecture/targets.md` | 35,915 | 37,033 |
| `docs/rfcs/target-independence.md` | 39,193 | 42,388 |

- `targets.md`: the status, S16's heading note, S17, B6 and §5's OS-layer paragraph record the answers to decisions 7, 9 and 12. B3 names `inout` arguments (G9293d-1). B5: every branch or call that leaves its function is a relocation, the division guards' jumps named; a conditional branch that leaves its function is inverted around an unconditional one where its range is shorter, which keeps x86-64's bytes; the veneer premise and the AArch64 test cover such branches; the relocation kind is "AArch64 call and branch 26" (R92-50). §3's reference to the RFC's open question on target names is corrected from 6 to 4, found while revising.
- The RFC: the header lists the review and the guardian's report on `7b7e92e`, records decisions 1 to 12 as answered and names 13 alone as waiting. "Why", "Tiers", the specification-text list, Alternatives 1 and 3, binding 6 and the open-questions note record the answers. R4's row names every branch or call that leaves its function (R92-50). The owner list records each answer, what rests on each (R92-51), and what is owed outside the paths. Three rows of the shared table change, the same in VTX-012's RFC-0003: the convention row names `inout` arguments (G9293d-1); the atomics and 32-bit rows record decisions 4, 5 and 11 as answered.
- This handoff, rewritten for this revision.

Both files stay over the 30 KB guide. This revision changes no board file, and no source, specification or decision; it merges nothing from `main`.

## Decisions (accepted vs proposed)
All are proposed. The ones a reviewer should question first:
1. **A conditional branch leaving its function is inverted around an unconditional branch** where its range is shorter (AArch64), rather than the veneer premise stating a 1 MiB range. The reviewer offered both. A 1 MiB premise would have required every function with its veneers to fit in 1 MiB; inversion keeps the 128 MiB premise at the cost of an instruction on a branch that leaves its function, which on today's code is only a trap path. On x86-64 nothing is inverted, so R4 stays byte-identical.
2. **R92-51 answered in the owner list, not in the header.** Decision 7 is answered, so the header names nothing as waiting on it; the owner list's "What rests on the answers" names every place resting on 7, split by half: (a) Alternatives 1 and 3, the issue #84 table's point 3 where it makes a linker never mandatory, and `targets.md` §5's sentence on import tables; (b) that point's system library, issue #86's first point, Alternative 4, and `targets.md` S17, B4's `Import` and §5's table.
3. **What is owed outside the paths**: ADR-0001's status (9), `PROJECT.md` l.8 (7(a)), ADR-0005 l.35 (7(b), with the first target on another OS), and `ROADMAP.md` for decision 4's Linux ARM64 backend during v0.2 and decision 3's order. Whether `ROADMAP.md` should carry decision 3's order is my reading: the decision says "name the order" without saying where.
4. **"Tier 1 (provisional)"**: with decision 10 answered, the RFC says the CI runs count as native, their runners being x86-64 under a hypervisor of the same ISA, marked †, so what is missing is the second build host and the records.
5. **"No section rests on decision 13"** (the header) is my reading of what decision 13 asks: the other vendor's part in accepting. Whether acceptance waits for its answer is not said here.
6. Kept from earlier revisions: calls between functions as relocations, now every branch or call that leaves its function; veneers at the end of the calling function; no load-address relocations on Linux; the floor; the stack rule.

## Exact test commands and observed results
- R92-50's case, worked by hand against the new rule, not run: E, F and H in one section, T the trap entry after H; E's division guard branches to T, and the writer adds 12 bytes of veneer after F. The branch is a relocation, so the writer resolves it to T's new address. As R4 stood at `7b7e92e`, naming only calls, the backend could have resolved it, and it would land 12 bytes before T. On AArch64 the guard is emitted as the inverse condition around a `B`, whose range is a call's.
- The citations new in this revision were read at this branch's head (`git show HEAD:…`) and compared with `main` at `e612d55`, where `git diff` of the two files is empty.
- The shared table, from its heading to the next heading, is the same in both drafts: 5,522 bytes, sha256 `4dc28ed66ccd64adb4a08772b7c21d64c284068c64af50fac1a51e3dc314dcb8`, compared with Python byte for byte and with `diff`. Before this revision it was 5,356 bytes, sha256 `3e761f6d50b3b5ee5fe5e2e8b24f19addf94be34417c8779f0f6dfb30f359ee7`, in both, measured again by the same method before changing it.
- `orchestration/checks.sh` is run once on this commit after it is made. Its output is kept in `/tmp/claude-1000/s/405684836971/scratchpad/rev-1217/checks-031.log` and reported to the coordinator with the commit's SHA, not quoted here, because recording it would take a further commit.

## Skipped tests and why
None was skipped by choice. The task builds nothing, so it has no tests of its own. "Expectations written before the implementation" does not apply: no code was written.

## Correctness/security review notes
- Every statement about a platform, a format or an ABI that comes from the author's knowledge is marked † and was not checked in this repository. This revision adds two: that AArch64's `B` reaches ±128 MiB as a call does, and that the CI runners are x86-64 under a hypervisor of the same ISA.
- Found while measuring, and reported, not fixed: the specification never names the CPU or the format `build` writes (S11); ADR-0001 is still Proposed (S16), which the owner's answer to decision 9 is to change by its own reviewed change; frames up to 2 GiB have no stack probe (C11), which v0.2's step 3 closes.

## Known limitations and outstanding questions
- The RFC's five open questions; the library trap, `Bool` at a C boundary and the RFC's number are in the shared table.
- Whether an AArch64 function with its veneers can exceed 128 MiB is left to the AArch64 task (`targets.md` B5).
- No measurement of compile time or memory was needed or made.
- Not checked in this revision: the issues' texts and the † claims; whether this branch merges cleanly with `main` (not merged, as the brief asks; `git diff --stat 4b95dda e612d55` over `docs/rfcs/`, `targets.md` and this handoff is empty, so `main` has not touched these files).

## Review findings and resolution
The findings still open at `7b7e92e`, one row each:

| Finding | Where it is answered |
| --- | --- |
| R92-50, branches that leave a function without being calls | `targets.md` B5: every branch or call that leaves its function is a relocation, the inversion of a conditional branch where its range is shorter, the veneer premise and the AArch64 test; RFC, R4's row |
| R92-51, parts resting on decision 7 not named | RFC, "Owner decision", "What rests on the answers", split by 7(a) and 7(b); decision 7 is answered, so the header names nothing as waiting on it |
| G9293d-1, `inout` arguments by address named only for aggregates | `targets.md` B3; RFC, "What binds VTX-012"'s closing paragraph and the shared table's convention row; VTX-012's RFC-0003 Owner decision 15 and RFC-0002's ABI heading |
| G9293d-2, nothing accepted before this revision | Nothing to change in the text: it is the coordinator's commitment. This revision accepts nothing and says nothing of when acceptance comes |
| G9293d-3, its part on R4's row | As R92-50 (its part on RT1 is VTX-012's) |

The owner's answers, as the coordinator reported them on 2026-12-17, and where each is recorded (each item of the RFC's "Owner decision" carries its own):

| Owner decision | Also recorded in |
| --- | --- |
| 1, 2 and 10 | RFC's header; "Tiers" (the evidence record's native mode, *Tier 1 (provisional)*) |
| 3, 4 and 5 | RFC, binding 6 and the shared table's atomics row; "Owed" for `ROADMAP.md` |
| 6 and 8 | Only the owner list |
| 7 | RFC, "Why", the specification-text list, Alternatives 1 and 3, "Owed"; `targets.md` S17 and §5 |
| 9 | RFC, "Owed"; `targets.md` §1a's heading note |
| 11 | The shared table's 32-bit row; VTX-012's RFC-0001 and RFC-0002, "Target dependence" |
| 12 | `targets.md` B6 |
| 13 | Not asked: the RFC's header and owner list say it still waits |

Earlier findings (R92-1 to R92-43, R92-GPT-1 to R92-GPT-5, G9293c-1 to G9293c-7, and the reports on `742d70a` and `9be84ff`) were answered in `d0068ae`, `8983a36`, `88938cc`, `fa9923b` and `a2a8ff0`; the reviewer of `7b7e92e` found R92-40 to R92-43 fixed, R92-50 and R92-51 remaining.

## Next ready tasks and blockers
Merging as Proposed needs no owner answer. Nothing is acted on before acceptance. Owed, each by a reviewed change of its own: ADR-0001's status (9), `PROJECT.md` l.8 (7(a)), `ROADMAP.md` (3, 4), and later ADR-0005 l.35 with the first target on another OS (7(b)); decision 5's figure comes back to the owner before anything is bought. After acceptance: R0 (waits for VTX-011), R1, then R2 (after VTX-028, which edits the same trap routine) and R3, then R4; R2, R3 and R4 before v0.2's step 4. R1 needs `compiler/codegen/mod.rs`, which `compiler/lib.rs` l.30–32 reserves to the coordinator, and R1 and R4 edit `docs/architecture/compiler.md`. The coordinator's work, after acceptance: the FFI task, from the shared table's row; VTX-013's entry amended as that table says.

## Owner approval if applicable
Thirteen questions under the RFC's "Owner decision". The owner answered 1 to 12 on 2026-12-17, each as recommended, as the coordinator reports the session; the answers accept no text. 13 was not asked and waits.
