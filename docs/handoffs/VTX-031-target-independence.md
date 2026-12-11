# Engineering handoff

Task ID: VTX-031
Primary: Claude (implementer agent)
Reviewer: none for this revision yet. The coordinator names the reviewers. This record does not say any review of this revision has happened.
Branch: `docs/VTX-031-target-independence`
Base SHA: `4b95dda`, the board's base for the task. The documents were first written on `5f8702b`.
Head SHA: the commit that adds this revision, whose SHA the implementer reports to the coordinator (a file cannot name the commit that holds it). Before it: `00c37f7` and `742d70a` (the first draft and the record of its checks), `d0068ae` (the first revision), `8983a36` (the second revision), and the coordinator's commits `073079b`, `fb54c5c` and `9be84ff` (a merge of `main` and board changes).
Status: Proposed. A design draft, started in parallel with the remaining v0.1 work by the owner's decision in the coordinator's session of 2026-12-11. This third revision answers, as the coordinator disposed of them on pull request #92: findings R92-12 to R92-20 of a Claude reviewer agent's same-vendor agent review of `9be84ff`; the specification guardian agent's report on `9be84ff`; and findings R92-GPT-2 to R92-GPT-4 of ChatGPT's cross-vendor static review of `9be84ff`, which was posted through the owner's account and attributed there to ChatGPT, and is not the owner's review. It was made together with VTX-012's draft (pull request #93), by the same writer, so that the pair agree.

## Scope and acceptance criteria
A design task. No backend, executable writer or runtime for another target is built. The acceptance text of VTX-031 in `orchestration/tasks/board.json` is the definition of done. Each clause is answered in:
- **Measure the compiler as it stands**: `docs/architecture/targets.md` section 1, fifty-eight entries, each with its file and line or its section.
- **The accepted decisions that assume Linux, each named**: `targets.md` section 1a, S1 to S17, with what is not accepted said in its heading.
- **Each of issue #84's points, with its disposition**: RFC, "Issue #84, point by point".
- **Decide the boundaries**: `targets.md` sections 2 (B0–B7) and 5. **Propose tiers and what each needs**: RFC, "Tiers of targets and their evidence".
- **Which choices bind VTX-012 and VTX-013**: RFC, "Implementation dependencies", and the table "What this leaves to other tasks", byte-identical to VTX-012's RFC-0003.
- **Weigh the issue's order of work**: RFC, the last row of the issue #84 table.
- **The evidence the issue asks for**, with emulation and skips reported: RFC, the tiers, the evidence record and "Conformance tests".
- **Owner-reserved matters** (tiers that promise support, roadmap, SDK licences, signing, distribution, cost): RFC, "Owner decision", now thirteen items, each waiting for the owner's answer.
- **Issue #86's three boundary points**: RFC, "Issue #86: what belongs to the boundaries".
- **The first refactoring steps**: RFC, R0–R4, with the gate that compares output.

## Specification and ADR references
The specification, sections 4.4, 5.2–5.4 (l.276) and 6.1–6.3, O7 and O8. ADR-0001 (Proposed), ADR-0004 (S7), ADR-0005 (l.34, l.35, l.77, T1, T4, T5), 0006, 0008, 0009 (l.52, l.122), 0010, 0011 and 0012. `docs/architecture/compiler.md` (l.3, l.11, l.19, l.21, l.22), `AGENTS.md`, `PROJECT.md`, `ROADMAP.md`, `PILLARS.md` and `GOVERNANCE.md`. Issues #84, #86 and #48, read from the coordinator's copies; they are design input. VTX-012's RFC-0001 to RFC-0003, as revised with this revision.

## Implementation and files changed
Sizes in bytes, before this revision and after it:

| File | Before | After |
| --- | --- | --- |
| `docs/architecture/targets.md` | 30,117 | 33,879 |
| `docs/rfcs/target-independence.md` | 35,863 | 38,224 |

- `targets.md`: S2's citation (R92-14) and H2's (R92-20); "Already portable" and §4.1 name ADR-0005 l.34; B0's stack facts (R92-12); B3 without the process entry, and B4's entry contract and entry adapter (R92-GPT-4); B5's relocation ranges, veneers and the thread-local segment (R92-GPT-3, R92-18); B6 without in-repository signing (the guardian); section 5's rules for every backend, the stack check on the stack pointer less the frame (R92-13), and the native floor for every native target (R92-GPT-2). Cut: the recommendation's paragraph on the pillars, which the RFC states.
- The RFC: Tier 1 (provisional) tied to Owner decision 10 (R92-16); the ABI, IR and later-text items, with ADR-0005 l.34 and `compiler.md` l.3, l.21 and l.22 (the guardian); three safety bullets; R3 before step 4 (R92-15); the refusal path's whole-message test in R0 (R92-19); `compiler.md` in R1's and R4's paths; binding 7 (R92-12, R92-13); the shared table; three conformance lines; Owner decisions 1, 2, 7(b) and 9 changed (R92-17, the guardian) and 12 and 13 added. It grew by 2,361 bytes, of which the shared table, which must match VTX-012's byte for byte, is 1,841. Cut to offset: the counts in "Why", the list of what VTX-031 needed from VTX-012 (now one sentence), bindings 1 and 3 merged into shorter text, five open questions that only pointed to an owner decision or the shared table, and the ABI, IR and issue #86 lines that repeated `targets.md`.
- This handoff.

This revision changes no board file, and no source, specification or decision.

## Decisions (accepted vs proposed)
All are proposed. The ones a reviewer should question first:
1. **One native floor** (R92-GPT-2): no mapping both writable and executable and a non-executable stack, for every native target, Linux x86-64 included; checked in the artifact, at run time and by two deliberate regressions, from VTX-012's step 4 before its allocator is enabled. An exception needs a reviewed decision.
2. **Relocations** (R92-GPT-3): the writer checks every relocation against its kind's range and never truncates; the CPU backend says, per kind, whether a proven bound excludes an overflow, or a veneer or a longer form answers it. On x86-64 the bound is ADR-0009's: code under 1 GiB within the 16 MiB source limit, inside a 32-bit PC-relative field's reach. Layout ends because each relocation needs at most one veneer.
3. **The loader's entry is B4's** (R92-GPT-4): its raw state is not a C call; the entry adapter, today's start code, belongs to the OS layer and is tested apart from the C convention.
4. **The stack rule binds every backend** (R92-13): probes where there is a guard region, at intervals no larger than a lower bound on it; elsewhere a check of the stack pointer less the frame and the outgoing arguments, whose failure ends the program without writing; detection stays VTX-013's.
5. **In-repository signing is the owner's question** (Owner decision 12), recommended no.
6. Kept from earlier revisions: the internal convention is the platform C convention on the lowered signature; Linux keeps direct system calls; the default target is a constant; big-endian declined; the order Linux ARM64, Windows x86-64, macOS ARM64; the R0 gate; ADR-0005 l.35 put to the owner.

## Exact test commands and observed results
- Citations new in this revision were printed back with `sed` at `9be84ff` (whose code and decisions are those of `fb54c5c`) and matched: `orchestration/capped` l.32–33, l.36–37 and l.40; ADR-0005 l.34 and l.75–77; `runtime.rs` l.29–40; `pipeline.rs` l.235–252 (it asserts `starts_with`); `generate_checking_alignment` at `x86_64/generate/mod.rs` l.86; spec l.276; ADR-0009 l.52 and l.122; `compiler/lexer/mod.rs` l.39 (`MAX_SOURCE_BYTES`, 16 MiB). The bound in decision 2 is arithmetic on those: 63.5 × 16,777,216 = 1,065,353,216 bytes, under 2^30, plus the few hundred bytes ADR-0009 l.52 adds.
- The shared table was written once (`/tmp/claude-1000/s/949422902579/scratchpad/try-012/shared-table-r3.md`) and put in VTX-031's RFC and in VTX-012's RFC-0003 from that one text. Its sha256, the same in both, is `3e761f6d50b3b5ee5fe5e2e8b24f19addf94be34417c8779f0f6dfb30f359ee7`, over the 5,356 bytes from its heading to the next heading.
- `orchestration/checks.sh` is run once on this commit after it is made. Its output is kept in `/tmp/claude-1000/s/949422902579/scratchpad/try-031/checks6.log` and reported to the coordinator with the commit's SHA. It is not quoted here, because recording it would take a further commit.

## Skipped tests and why
None was skipped by choice. The task builds nothing, so it has no tests of its own. "Expectations written before the implementation" does not apply: no code was written.

## Correctness/security review notes
- Every statement about a platform, a format or an ABI that comes from the author's knowledge is marked † or "from my knowledge" and was not checked in this repository. This revision adds: `RLIMIT_STACK`; the Linux x86-64 entry state and Windows' and `LC_MAIN`'s; Mach-O and PE protection fields; `/proc/self/maps`; thread-pointer relocations and the thread-local segments of the three formats.
- Found while measuring, and reported, not fixed: the specification never names the CPU or the format `build` writes (S11); ADR-0001 is still Proposed (S16, Owner decision 9); frames up to 2 GiB have no stack probe (C11), which v0.2's step 3 closes.

## Known limitations and outstanding questions
- The RFC's five open questions; the library trap, `Bool` at a C boundary and the RFC's number are in the shared table.
- No measurement of compile time or memory was needed or made.
- The RFC is about 8 KB over the 30 KB guide (above for what grew and what was cut).

## Review findings and resolution
As the coordinator disposed of them on pull request #92:

| Finding | Where it is answered |
| --- | --- |
| R92-12, the stack's size | `targets.md` B0; RFC, binding 7 |
| R92-13, the stack check, and Wasm | `targets.md` section 5, "Every backend, CPU or Wasm"; RFC, binding 7 and "Safety"; the shared table's "Stack probes" row |
| R92-14, "§6.3 l.399" | `targets.md` S2: "spec §6.3 l.399" |
| R92-15, R3 before step 4 | RFC, "Implementation dependencies"; the shared table's order row; VTX-012's RFC-0003 step 4 |
| R92-16, decision 2 and decision 10 | RFC, the Tier 1 paragraph and Owner decision 2 |
| R92-17, 7(b) and the host bridge | RFC, Owner decision 7(b): "the platform's supported system interface", WASI and the Vertex host bridge named |
| R92-18, thread-local relocations and segment | `targets.md` B5 |
| R92-19, the refusal path | RFC, the gate: R0 adds a whole-message test; R0's row |
| R92-20, H2's lines | `targets.md` H2 |
| R92-GPT-2, one W^X and non-executable-stack floor | `targets.md` section 5, "Format writer"; RFC, "Safety" and "Conformance tests"; the shared table's allocation row; VTX-012's RFC-0003 step 4 |
| R92-GPT-3, relocations out of range | `targets.md` B5 and "CPU backend"; RFC, "Safety" and "Conformance tests" |
| R92-GPT-4, raw entry and the C convention | `targets.md` B3, B4 and the OS layer's "start"; RFC, the ABI line and "Conformance tests" |
| Guardian: B6's in-repository signing | Removed from B6; RFC, Owner decision 12 |
| Guardian: ADR-0005 l.34; `compiler.md` l.3, l.21, l.22 | RFC, the list of later text and R1's and R4's paths; `targets.md` §1 and §4.1 |
| Guardian: the other vendor's part | RFC, Owner decision 13 |
| Guardian: the Tier-1 record as a release gate | RFC, Owner decision 1 |
| Guardian: ADR-0001 first | RFC, Owner decision 9 |
| Guardian, the pair | The shared table, in both drafts (R3, probes for run-time-sized frames, the VTX-013 row with capability refusal and P8's gate, the FFI task, long destruction) |

Earlier findings (R92-1 to R92-11, and the reports on `742d70a`) were answered in `d0068ae` and `8983a36`; the reviewer of `9be84ff` found R92-1 to R92-11 fixed.

## Next ready tasks and blockers
After acceptance: R0 (waits for VTX-011), R1, then R2 (after VTX-028, which edits the same trap routine) and R3, then R4; R2, R3 and R4 before v0.2's step 4. R1 needs `compiler/codegen/mod.rs`, which `compiler/lib.rs` l.30–32 reserves to the coordinator, and R1 and R4 edit `docs/architecture/compiler.md`. The coordinator's work: the FFI task, from the shared table's row; VTX-013's entry amended as that table says.

## Owner approval if applicable
Thirteen questions under the RFC's "Owner decision", each waiting for the owner's answer; decision 9 first. None has been asked or answered here.
