# Engineering handoff

Task ID: VTX-031
Primary: Claude (implementer agent)
Reviewer: none yet. The coordinator names the reviewers. This record does not say any review has happened.
Branch: `docs/VTX-031-target-independence`
Base SHA: `5f8702b`
Head SHA: `00c37f7` holds the documents and was checked; the commit after it records the result here (see "Exact test commands").
Status: Proposed. This is a design draft, started in parallel with the remaining v0.1 work by the owner's decision in the coordinator's session of 2026-12-11.

## Scope and acceptance criteria
A design task. No backend, executable writer or runtime for another target is built. The acceptance text of VTX-031 in `orchestration/tasks/board.json` is the definition of done. Each clause is answered in:
- **Measure the compiler as it stands** (specification and decisions, front end, IR, lowering, code generator, ELF writer, command): `docs/architecture/targets.md` §1. Fifty-four entries, each with its file and line or its section.
- **Each of issue #84's points, with its disposition**: RFC, "Issue #84, point by point".
- **Decide the boundaries**: `targets.md` §2 (B0–B7) and §5. **Propose tiers and what each needs**: RFC, "Tiers of targets and their evidence".
- **Which choices bind VTX-012 and VTX-013**: RFC, "Implementation dependencies".
- **Weigh the issue's order of work**: RFC, the last row of the issue #84 table.
- **The evidence the issue asks for**, with emulation and skips reported: RFC, the tiers, the evidence record and "Conformance tests".
- **Owner-reserved matters** (tiers that promise support, roadmap, SDK licences, signing, distribution, cost): RFC, "Owner decision".
- **Issue #86's three boundary points**: RFC, "Issue #86: what belongs to the boundaries".
- **The first refactoring steps**: RFC, R0–R4.

## Specification and ADR references
The specification, §§4.4, 5.2–5.4 and 6.1–6.3. ADR-0001 (Proposed), ADR-0005, 0006, 0008, 0009, 0010 (C8, C9, C11, C13, C15, C17, C18), 0011 (X3, X4) and 0012. `docs/architecture/compiler.md`, `PROJECT.md`, `ROADMAP.md` and `PILLARS.md`. Issues #84 and #86 were read from the coordinator's copies; they are design input.

## Implementation and files changed
- `docs/architecture/targets.md` (new, 24,992 bytes): the recommendation, the measurement, the layers and boundaries, target names, portable observable semantics, what each layer owes, and host versus target.
- `docs/rfcs/target-independence.md` (new): the decisions asked for. Its number is left for the coordinator, because VTX-012's RFC is drafted at the same time.
- This handoff.

No source, specification, decision or board file was changed.

## Decisions (accepted vs proposed)
All are proposed. The ones a reviewer should question first:
1. The Vertex internal calling convention equals the platform C convention until VTX-012 or VTX-013 needs otherwise (B3).
2. Linux keeps direct system calls. Every other OS goes through its supported system library, so "no libc" becomes a Linux property (`targets.md` §5).
3. The default target is a constant, not the host. `--target` waits for the specification change that accepts a second target (spec §6.1 C1).
4. Big-endian targets are declined.
5. The changed order: Linux ARM64, then Windows x86-64, then macOS ARM64.
6. Hypervisor runs on the same ISA count as native evidence. Without that, today's CI evidence, from a virtualised runner (†), would not count.
7. R0 pins the bytes as a snapshot taken at its base, not as values derived by hand. `golden.rs` and `layout.rs` remain the hand-derived checks.

## Exact test commands and observed results
The measurement was made by reading the files and searching them with `grep`. Every line citation in `targets.md` was printed back with `sed` and compared (spot check of 32 citations, all matching).

`orchestration/checks.sh`, run once, on `00c37f7`, the commit that adds this file, its output kept in `/tmp/claude-1000/s/949422902579/scratchpad/try-031/checks.log`. It printed `pass` for each of: before cargo (0 tracked under `target/`, 0 Cargo configurations, 0 toolchain files), format, lint, test, test of the sources (142 passed), documentation, no doctests (0 in each of 3 crates), task board and harness. It printed `revision 00c37f705bc3e1cb6fd30d24963b7d4c3662da43` with no uncommitted file, and exited 0. The test lines report 3 tests ignored, each ignored in its source and none an execution test gated by target: `compiler/codegen/x86_64/measure.rs` l.66 (a measurement), `tools/cli/tests/many.rs` l.195 (about 1.8 GiB) and `tools/cli/tests/limit.rs` l.190 (about 6 GiB). The commit after it changes only this paragraph and one sentence of the RFC, on which section a bare "§" means. No build file is touched, so the checks were not run again.

## Skipped tests and why
None was skipped by choice. The task builds nothing, so it has no tests of its own. The expectations "written before the implementation" do not apply: no code was written.

## Correctness/security review notes
- Every statement about a platform, a format or an ABI that comes from the author's knowledge is marked † and was not checked in this repository. Among them: Windows exit codes, stack probes and `.pdata`; Apple's system-call stability and its signing requirement; Android's position-independent-executable rule, seccomp filter and 16 KiB alignment; AArch64 branch ranges and page sizes; x18 reservations; and the architecture of GitHub's runners.
- Found while measuring, and reported, not fixed:
  - the specification never names the CPU or the format `build` writes (S11);
  - ADR-0001 is still Proposed although v0.1 rests on it (S16);
  - frames up to 2 GiB are allocated with no stack probe (C11). This is harmless while the stack is the only writable mapping. It must be closed before a heap exists, and ADR-0005 l.77 already gives it to VTX-013.

## Known limitations and outstanding questions
The RFC's ten open questions. No measurement of compile time or memory was needed or made. VTX-012's draft was not read: this record states what it needs from VTX-012, not what VTX-012 says.

## Review findings and resolution
None yet.

## Next ready tasks and blockers
After acceptance: R0 (waits for VTX-011), R1, then R2 (after VTX-028, which edits the same trap routine) and R3, then R4. R1 needs `compiler/codegen/mod.rs`, which `compiler/lib.rs` l.30–32 reserves to the coordinator.

## Owner approval if applicable
Six questions under the RFC's "Owner decision". None has been asked or answered here.
