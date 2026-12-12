# Engineering handoff

Task ID: VTX-031
Primary: Claude (implementer agent)
Reviewer: none of this revision. The reviews of earlier heads are listed in the RFC's header and answered in the table at the end; none is independent.
Branch: `docs/VTX-031-target-independence`
Base SHA: `4b95dda`, the board's base for the task. The documents were first written on `5f8702b`.
Head SHA: the commit that adds this revision, whose SHA the implementer reports to the coordinator (a file cannot name the commit that holds it). Before it: `00c37f7` and `742d70a` (the first draft and the record of its checks), `d0068ae`, `8983a36` and `88938cc` (the first three revisions), and the coordinator's commits `073079b`, `fb54c5c`, `9be84ff` and `ac62cf3` (a merge of `main` and board changes).
Status: Proposed. A design draft, started in parallel with the remaining v0.1 work by the owner's decision in the coordinator's session of 2026-12-11. This fourth revision answers, as the coordinator disposed of them on pull request #92: findings R92-30 to R92-37 of a Claude reviewer agent's same-vendor agent review of `ac62cf3`, and findings G9293c-1 to G9293c-7 of the Claude specification guardian agent's report on `ac62cf3` and VTX-012's `2e2d070`. It was made together with VTX-012's draft (pull request #93), by the same writer, so that the pair agree. The coordinator's disposition is that both drafts merge as Proposed, with acceptance left to the owner on each draft's list.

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
Sizes in bytes, before this revision (`88938cc`) and after it:

| File | Before | After |
| --- | --- | --- |
| `docs/architecture/targets.md` | 33,879 | 35,286 |
| `docs/rfcs/target-independence.md` | 38,224 | 39,105 |

- `targets.md`: the status points to the RFC's list of what waits (G9293c-4); B0's stack size scoped to Linux (R92-34); B5's x86-64 bound stated against 2 GiB from the tests' 64 bytes per byte plus 512, with its one-file premise (R92-36), the veneer placement rule and its AArch64 test (R92-30), and relocations that depend on the load address (R92-31); section 5's floor binding Linux x86-64 now, with its tests from VTX-012's step 4 (R92-33), Mach-O's stack flag and the header fields read by the inspection (R92-32), and `/proc/<pid>/maps` of the child read by the harness (R92-35); the ELF row's RELRO for what a loader relocates. Cut to offset: §4.1's three sentences on how stack exhaustion ends (it points to the shared table), and B3's sentence on keeping today's bytes and debuggers.
- The RFC: the header names the reviews made and what stays Proposed until the owner answers Owner decisions 1, 2, 3, 7 and 10 (G9293c-4); spec l.327 and ADR-0006 l.74 in the list of later text (R92-37, G9293c-6); the floor's and the relocations' safety bullets (R92-33, R92-31); binding 7 scoped to Linux (R92-34). Cut to offset: the sentence on why the number is left open, the sentence on bare section signs, and Owner decision 11's note on the earlier draft.
- This handoff.

The growth is B5's, which three findings ask to say more. Both files are over the 30 KB guide.

This revision changes no board file, and no source, specification or decision. The table shared with VTX-012 is unchanged.

## Decisions (accepted vs proposed)
All are proposed. The ones a reviewer should question first:
1. **Veneers by placement, not by a pass limit** (R92-30): one per function and target, at the end of the calling function after those already there. Code a later pass adds never comes between a call and its veneer, so each call needs at most one, every pass but the last adds at least one, and layout ends. The premise is that each function with its veneers fits in its calls' range (AArch64: 128 MiB†); the AArch64 task proves it by a bound or places islands inside a longer function, and until then such a function ends the build with status 3.
2. **On Linux no relocation depends on the load address** (R92-31): data that names code or data holds its offset from itself. The other choice, an entry adapter that relocates before `main` and then applies RELRO, puts a loader into every executable; platforms with a loader keep theirs.
3. **The x86-64 bound is stated from what the tests enforce** (R92-36): 64 bytes per byte of source plus 512 (`bound.rs`), so at most 2^30 + 512 bytes at 16 MiB, against the ±2 GiB of a 32-bit PC-relative field, while code and data together stay under 2 GiB. The one-file premise is ADR-0009's own (l.123), and modules reopen it (l.133).
4. **The floor binds Linux x86-64 now**, which meets it (E7, E8); its tests come with VTX-012's step 4 (R92-33).
5. **What waits for the owner** (G9293c-4): the tiers and the execution modes (1, 2, 10), the order (3), and every use of a platform's system library (7). The choice of the last two beyond the guardian's tiers is mine.
6. Kept from earlier revisions: the layers B0–B7; one native floor; the entry adapter in the OS layer; the stack rule for every backend; no in-repository signing (Owner decision 12).

## Exact test commands and observed results
- Citations new in this revision were printed back with `sed` in the worktree at `ac62cf3` and matched: `bound.rs` l.23 (`CODE_PER_BYTE: usize = 64`) and l.31 (`CONSTANT: usize = 512`); spec l.327 ("On Linux, the only target of this version, …"); ADR-0006 l.74 ("… Another target needs its own sentence when it is added"); ADR-0009 l.123 ("a program must be one file in v0.1") and l.133 ("A decision to split programs over several files …"). The bound in decision 3 is arithmetic on them: 64 × 16,777,216 + 512 = 1,073,742,336 bytes.
- The AArch64 veneer case of R92-30 was worked by hand against the placement rule, not run: with A's veneer at the end of A's function, a veneer added in a later pass for a call C goes after it, or at the end of C's own function, so it never lies between A and A's veneer.
- The shared table is unchanged in both drafts: 5,356 bytes from its heading to the next heading, sha256 `3e761f6d50b3b5ee5fe5e2e8b24f19addf94be34417c8779f0f6dfb30f359ee7`, compared with Python against `/tmp/claude-1000/s/949422902579/scratchpad/try-012/shared-table-r3.md`.
- `orchestration/checks.sh` is run once on this commit after it is made. Its output is kept in `/tmp/claude-1000/s/949422902579/scratchpad/try-031/checks7.log` and reported to the coordinator with the commit's SHA, not quoted here, because recording it would take a further commit.

## Skipped tests and why
None was skipped by choice. The task builds nothing, so it has no tests of its own. "Expectations written before the implementation" does not apply: no code was written.

## Correctness/security review notes
- Every statement about a platform, a format or an ABI that comes from the author's knowledge is marked † and was not checked in this repository. This revision adds: PE's stack reserve and Mach-O's `LC_MAIN` stack size; `MH_ALLOW_STACK_EXECUTION`; `NXCOMPAT` among PE's DLL characteristics; `/proc/<pid>/maps`; that dyld, the Windows loader and bionic's linker apply load-address relocations and that Linux's kernel applies none to a static executable; RELRO; AArch64's ±128 MiB call range.
- Found while measuring, and reported, not fixed: the specification never names the CPU or the format `build` writes (S11); ADR-0001 is still Proposed (S16, Owner decision 9); frames up to 2 GiB have no stack probe (C11), which v0.2's step 3 closes.

## Known limitations and outstanding questions
- The RFC's five open questions; the library trap, `Bool` at a C boundary and the RFC's number are in the shared table.
- Whether an AArch64 function with its veneers can exceed 128 MiB is left to the AArch64 task (decision 1).
- No measurement of compile time or memory was needed or made.

## Review findings and resolution
As the coordinator disposed of them on pull request #92, one row per finding:

| Finding | Where it is answered |
| --- | --- |
| R92-30, veneers out of range | `targets.md` B5: the placement rule, its premise and status 3 if it fails, and the AArch64 test |
| R92-31, relocations that depend on the load address | `targets.md` B5 and the ELF row; RFC, "Safety" |
| R92-32, Mach-O's stack flag; header fields | `targets.md` section 5, "Format writer" |
| R92-33, when the floor binds Linux x86-64 | `targets.md` section 5 and RFC, "Safety": now, with its tests from VTX-012's step 4 |
| R92-34, the stack's size | `targets.md` B0 and RFC binding 7, scoped to Linux; VTX-012's RFC-0001, the target row |
| R92-35, `/proc/<pid>/maps` | `targets.md` section 5, "Format writer" |
| R92-36, the bound against 2 GiB, one file | `targets.md` B5 |
| R92-37, spec l.327 and ADR-0006 l.74 | RFC, the list of later text |
| G9293c-1 to G9293c-3 | VTX-012's draft only |
| G9293c-4, what waits for the owner | RFC's header; `targets.md`'s status |
| G9293c-5 | VTX-012's draft only |
| G9293c-6 (R92-37) | as R92-37 |
| G9293c-7 (R92-33, R92-34) | as those two rows |
| The coordinator: headers | The RFC names the reviews made; this handoff's "Reviewer" line |
| The coordinator: merging as Proposed | This handoff's status; the description draft |

Earlier findings (R92-1 to R92-20, R92-GPT-1 to R92-GPT-4, and the reports on `742d70a` and `9be84ff`) were answered in `d0068ae`, `8983a36` and `88938cc`; the reviewer of `ac62cf3` found R92-12 and R92-13 fixed and R92-34 what remained of R92-12.

## Next ready tasks and blockers
Merging as Proposed needs no owner answer. Nothing is acted on until the owner accepts. After acceptance: R0 (waits for VTX-011), R1, then R2 (after VTX-028, which edits the same trap routine) and R3, then R4; R2, R3 and R4 before v0.2's step 4. R1 needs `compiler/codegen/mod.rs`, which `compiler/lib.rs` l.30–32 reserves to the coordinator, and R1 and R4 edit `docs/architecture/compiler.md`. The coordinator's work, after acceptance: the FFI task, from the shared table's row; VTX-013's entry amended as that table says.

## Owner approval if applicable
Thirteen questions under the RFC's "Owner decision", each waiting for the owner's answer; decision 9 first. None has been asked or answered here.
