# Engineering handoff

Task ID: VTX-031
Primary: Claude (implementer agent)
Reviewer: none of this revision. The reviews of earlier heads are listed in the RFC's header and answered in the table at the end; none is independent.
Branch: `docs/VTX-031-target-independence`
Base SHA: `4b95dda`, the board's base for the task. The documents were first written on `5f8702b`.
Head SHA: the commit that adds this revision, whose SHA the implementer reports to the coordinator (a file cannot name the commit that holds it). Before it: `00c37f7` and `742d70a` (the first draft and the record of its checks), `d0068ae`, `8983a36`, `88938cc` and `fa9923b` (the first four revisions), and the coordinator's commits `073079b`, `fb54c5c`, `9be84ff`, `ac62cf3` and `9759c21` (a merge of `main` and board changes).
Status: Proposed. A design draft, started in parallel with the remaining v0.1 work by the owner's decision in the coordinator's session of 2026-12-11. This fifth revision answers, as the coordinator disposed of them on pull request #92, findings R92-40 to R92-43 of a Claude reviewer agent's same-vendor agent review of `9759c21`. It was made together with VTX-012's draft (pull request #93), by the same writer, so that the pair agree. It is to merge as Proposed, which needs no owner answer. Acceptance is by the first row of the RFC skill, as the RFC's header says: what rests on the owner's decisions waits for the owner's answer, and the rest is reported to the owner, who may overrule it.

## Scope and acceptance criteria
A design task. No backend, executable writer or runtime for another target is built. The acceptance text of VTX-031 in `orchestration/tasks/board.json` is the definition of done. Each clause is answered in:
- **Measure the compiler as it stands**: `docs/architecture/targets.md` section 1, fifty-eight entries, each with its file and line or its section.
- **The accepted decisions that assume Linux, each named**: `targets.md` section 1a, S1 to S17, with what is not accepted said in its heading.
- **Each of issue #84's points, with its disposition**: RFC, "Issue #84, point by point".
- **Decide the boundaries**: `targets.md` sections 2 (B0–B7) and 5. **Propose tiers and what each needs**: RFC, "Tiers of targets and their evidence", which stays Proposed until the owner answers Owner decisions 1, 2 and 10 (the RFC's header).
- **Which choices bind VTX-012 and VTX-013**: RFC, "Implementation dependencies", and the table "What this leaves to other tasks", byte-identical to VTX-012's RFC-0003.
- **Weigh the issue's order of work**: RFC, the last row of the issue #84 table (Owner decision 3).
- **The evidence the issue asks for**, with emulation and skips reported: RFC, the tiers, the evidence record and "Conformance tests".
- **Owner-reserved matters** (tiers that promise support, roadmap, SDK licences, signing, distribution, cost): RFC, "Owner decision", thirteen items, each waiting for the owner's answer.
- **Issue #86's three boundary points**: RFC, "Issue #86: what belongs to the boundaries".
- **The first refactoring steps**: RFC, R0–R4, with the gate that compares output.

## Specification and ADR references
The specification, sections 4.4, 5.2–5.4 (l.276), 6.1–6.3 (l.327), O7 and O8. ADR-0001 (Proposed), ADR-0004 (S7), ADR-0005 (l.34, l.35, l.77, T1, T4, T5), 0006 (l.74), 0008, 0009 (l.52, l.122, l.123, l.133), 0010, 0011 and 0012. `docs/architecture/compiler.md` (l.3, l.11, l.19, l.21, l.22), `AGENTS.md`, `PROJECT.md`, `ROADMAP.md`, `PILLARS.md` and `GOVERNANCE.md`. `compiler/codegen/x86_64/bound.rs` l.23 and l.31. Issues #84, #86 and #48, read from the coordinator's copies; they are design input. VTX-012's RFC-0001 to RFC-0003, as revised with this revision.

## Implementation and files changed
Sizes in bytes, before this revision (`fa9923b`) and after it:

| File | Before | After |
| --- | --- | --- |
| `docs/architecture/targets.md` | 35,286 | 35,915 |
| `docs/rfcs/target-independence.md` | 39,105 | 39,193 |

- `targets.md`: B5's rule that the CPU backend resolves branches only inside one function and every call between functions is a relocation, with the reason and the AArch64 test of a call across another function's veneers (R92-40); B5's typed operation that the backend lowers to a load and an add (R92-41).
- The RFC: the header adds the review of `9759c21`, and B4's `Import` and Alternative 4 to what waits for Owner decision 7 (R92-43); R4's relocations include calls between functions (R92-40).
- This handoff: the status and next tasks say who accepts what as the RFC does (R92-42).

Nothing was cut: the additions are four clauses, and both files stay over the 30 KB guide. This revision changes no board file, and no source, specification or decision. The table shared with VTX-012 is unchanged.

## Decisions (accepted vs proposed)
All are proposed. The ones a reviewer should question first:
1. **Calls between functions are relocations** (R92-40), resolved by the writer even within one section, and the backend resolves only branches inside a function. Chosen over a section per function because it keeps R4's one text section and today's bytes, and puts everything that crosses a function with the one component that knows the layout.
2. **The descriptor's reference** (R92-41) is one typed IR operation, lowered by the CPU backend to a load and an add; VTX-012's RFC-0003 lists it in RT3.
3. Kept from earlier revisions: veneers at the end of the calling function; no load-address relocations on Linux; the floor; the stack rule; what waits for the owner, now with B4's `Import` and Alternative 4.

## Exact test commands and observed results
- R92-40's case was worked by hand against the new rule, not run: with E, F and H in one section and E calling H, E's call is a relocation, so the 12 bytes the writer adds after F move H and the writer resolves E's call to H's new address.
- No citation is new in this revision.
- The shared table is unchanged in both drafts: 5,356 bytes from its heading to the next heading, sha256 `3e761f6d50b3b5ee5fe5e2e8b24f19addf94be34417c8779f0f6dfb30f359ee7`, compared with Python against `/tmp/claude-1000/s/949422902579/scratchpad/try-012/shared-table-r3.md`.
- `orchestration/checks.sh` is run once on this commit after it is made. Its output is kept in `/tmp/claude-1000/s/949422902579/scratchpad/try-031/checks8.log` and reported to the coordinator with the commit's SHA, not quoted here, because recording it would take a further commit.

## Skipped tests and why
None was skipped by choice. The task builds nothing, so it has no tests of its own. "Expectations written before the implementation" does not apply: no code was written.

## Correctness/security review notes
- Every statement about a platform, a format or an ABI that comes from the author's knowledge is marked † and was not checked in this repository. This revision adds none.
- Found while measuring, and reported, not fixed: the specification never names the CPU or the format `build` writes (S11); ADR-0001 is still Proposed (S16, Owner decision 9); frames up to 2 GiB have no stack probe (C11), which v0.2's step 3 closes.

## Known limitations and outstanding questions
- The RFC's five open questions; the library trap, `Bool` at a C boundary and the RFC's number are in the shared table.
- Whether an AArch64 function with its veneers can exceed 128 MiB is left to the AArch64 task (`targets.md` B5).
- No measurement of compile time or memory was needed or made.

## Review findings and resolution
As the coordinator disposed of them on pull request #92, one row per finding:

| Finding | Where it is answered |
| --- | --- |
| R92-40, branches the backend resolved across a veneer | `targets.md` B5: calls between functions are relocations, with the reason and the AArch64 test; RFC, R4's row |
| R92-41, who adds the offset | `targets.md` B5: the typed operation the backend lowers; VTX-012's RFC-0003 RT3 and RT2 |
| R92-42, who accepts what | This handoff's status and next tasks, as the RFC's header |
| R92-43, B4's `Import` and Alternative 4 | RFC's header, with Owner decision 7 |

Earlier findings (R92-1 to R92-37, R92-GPT-1 to R92-GPT-4, G9293c-1 to G9293c-7, and the reports on `742d70a` and `9be84ff`) were answered in `d0068ae`, `8983a36`, `88938cc` and `fa9923b`; the reviewer of `9759c21` found R92-32 to R92-37 fixed, and R92-30 and R92-31 answered but for R92-40 and R92-41.

## Next ready tasks and blockers
Merging as Proposed needs no owner answer. Nothing is acted on before acceptance. After acceptance: R0 (waits for VTX-011), R1, then R2 (after VTX-028, which edits the same trap routine) and R3, then R4; R2, R3 and R4 before v0.2's step 4. R1 needs `compiler/codegen/mod.rs`, which `compiler/lib.rs` l.30–32 reserves to the coordinator, and R1 and R4 edit `docs/architecture/compiler.md`. The coordinator's work, after acceptance: the FFI task, from the shared table's row; VTX-013's entry amended as that table says.

## Owner approval if applicable
Thirteen questions under the RFC's "Owner decision", each waiting for the owner's answer; decision 9 first. None has been asked or answered here.
