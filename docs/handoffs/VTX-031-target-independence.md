# Engineering handoff

Task ID: VTX-031
Primary: Claude (implementer agent)
Reviewer: none yet. The coordinator names the reviewers. This record does not say any review has happened.
Branch: `docs/VTX-031-target-independence`
Base SHA: `5f8702b`
Head SHA: the commit that adds this revision, whose SHA the implementer reports to the coordinator (a file cannot name the commit that holds it). Before it: `00c37f7` (the documents) and `742d70a` (the record of the checks, and what a bare section sign means).
Status: Proposed. A design draft, started in parallel with the remaining v0.1 work by the owner's decision in the coordinator's session of 2026-12-11. This revision answers the specification guardian agent's report and ChatGPT's early finding on pull request #92 at `742d70a`. It is made consistent with VTX-012's draft (pull request #93), which the same writer revised at the same time.

## Scope and acceptance criteria
A design task. No backend, executable writer or runtime for another target is built. The acceptance text of VTX-031 in `orchestration/tasks/board.json` is the definition of done. Each clause is answered in:
- **Measure the compiler as it stands** (specification and decisions, front end, IR, lowering, code generator, ELF writer, command): `docs/architecture/targets.md` §1. Fifty-four entries, each with its file and line or its section.
- **Each of issue #84's points, with its disposition**: RFC, "Issue #84, point by point".
- **Decide the boundaries**: `targets.md` §2 (B0–B7) and §5. **Propose tiers and what each needs**: RFC, "Tiers of targets and their evidence".
- **Which choices bind VTX-012 and VTX-013**: RFC, "Implementation dependencies". What binds VTX-012 is now answered from VTX-012's side too: VTX-012's RFC-0001, "Target dependence", and the table "What this leaves to other tasks", which is the same in both drafts.
- **Weigh the issue's order of work**: RFC, the last row of the issue #84 table.
- **The evidence the issue asks for**, with emulation and skips reported: RFC, the tiers, the evidence record and "Conformance tests".
- **Owner-reserved matters** (tiers that promise support, roadmap, SDK licences, signing, distribution, cost): RFC, "Owner decision", now ten items, the four the guardian found stated in passing among them.
- **Issue #86's three boundary points**: RFC, "Issue #86: what belongs to the boundaries".
- **The first refactoring steps**: RFC, R0–R4, with the gate that compares output.

## Specification and ADR references
The specification, §§4.4, 5.2–5.4 and 6.1–6.3. ADR-0001 (Proposed), ADR-0005, 0006, 0008, 0009, 0010 (C8, C9, C11, C13, C15, C17, C18), 0011 (X3, X4) and 0012. `docs/architecture/compiler.md`, `PROJECT.md`, `ROADMAP.md` and `PILLARS.md`. Issues #84, #86 and #48 were read from the coordinator's copies; they are design input. VTX-012's RFC-0001 to RFC-0003, as revised with this revision.

## Implementation and files changed
- `docs/architecture/targets.md` (new): the recommendation, the measurement, the layers and boundaries, target names, portable observable semantics, what each layer owes, and host versus target. Changed in this revision:
  - S16 is no longer filed among accepted decisions;
  - B2 and B3 refer to VTX-012's platform calls and aggregate convention;
  - §4.3 no longer says "same size";
  - the probes are placed in v0.2's step 3;
  - two sentences point to the new owner matters.
- `docs/rfcs/target-independence.md` (new): the decisions asked for. Its number is left for the coordinator. Changed in this revision:
  - the R0–R4 gate;
  - binding 1 on VTX-012;
  - the scheduler's binding on VTX-013;
  - what VTX-031 needed from VTX-012;
  - the ABI and IR lines;
  - the owner matters 7 to 10;
  - the section "What this leaves to other tasks".
- This handoff.

No source, specification, decision or board file was changed.

## Decisions (accepted vs proposed)
All are proposed. The ones a reviewer should question first:
1. The Vertex internal calling convention is the platform C convention applied to the signature as VTX-012's RFC-0002 lowers it: aggregates by address, an aggregate result through a hidden address (B3). So the two stay equal.
2. Linux keeps direct system calls. Every other OS goes through its supported system library, so "no libc" becomes a Linux property (`targets.md` §5).
3. The default target is a constant, not the host. `--target` waits for the specification change that accepts a second target (spec §6.1 C1).
4. Big-endian targets are declined.
5. The changed order: Linux ARM64, then Windows x86-64, then macOS ARM64.
6. The R0–R4 gate compares the compiler's output: a fixed corpus whose 64 generated programs are written out as files, pinned by length and FNV-1a 64 (whole hex for factorial and the fixtures), and compared in full with `cmp` by the reviewer's script. In R4, `golden.rs` and `layout.rs` are edited only where they read `Code`, and their expected values stay unchanged.
7. Binding 1 now speaks of range and meaning, not size. Size and layout are the compiler's per target (RFC-0002 A6), with C layout only for C-compatible types (binding 3).
8. The scheduler must support a single-thread mode and must not be limited to it (ChatGPT's R92-GPT-1; issue #48).

Hypervisor runs counting as native evidence, which the earlier draft listed here as decision 6, is now Owner decision 10.

## Exact test commands and observed results
- The measurement was made by reading the files and searching them with `grep`. Every line citation in `targets.md` was printed back with `sed` and compared (spot check of 32 citations, all matching), at `00c37f7`. This revision adds two citations, `golden.rs` l.62–64 and `end_to_end/layout.rs` l.83–88, and the seed at `differential.rs` l.135. Each was printed back with `sed` and matched.
- The implementer ran `orchestration/checks.sh` once, on `00c37f7`. Every check passed, and the output was kept in `/tmp/claude-1000/s/949422902579/scratchpad/try-031/checks.log`.
- The coordinator ran `orchestration/checks.sh` at `742d70a` before the push, and all nine checks passed. That is the coordinator's statement in its disposition on pull request #92; this record did not see that run's output.
- For this revision, `orchestration/checks.sh` is run once on its commit after it is made. Its output is kept in `/tmp/claude-1000/s/949422902579/scratchpad/try-031/checks2.log` and reported to the coordinator with the commit's SHA. It is not quoted here, because recording it would take a further commit.

## Skipped tests and why
None was skipped by choice. The task builds nothing, so it has no tests of its own. The expectations "written before the implementation" do not apply: no code was written.

## Correctness/security review notes
- Every statement about a platform, a format or an ABI that comes from the author's knowledge is marked † or "from my knowledge" and was not checked in this repository. Among them:
  - Windows exit codes, stack probes and `.pdata`;
  - Apple's system-call stability and its signing requirement;
  - Android's position-independent-executable rule, seccomp filter and 16 KiB alignment;
  - AArch64 branch ranges and page sizes;
  - x18 reservations;
  - the architecture of GitHub's runners;
  - FNV-1a's constants.
- Found while measuring, and reported, not fixed:
  - the specification never names the CPU or the format `build` writes (S11);
  - ADR-0001 is still Proposed although v0.1 rests on it (S16, now Owner decision 9);
  - frames up to 2 GiB are allocated with no stack probe (C11). This is harmless while the stack is the only writable mapping. It is closed by v0.2's step 3 (VTX-012's RFC-0003), before any heap exists; making exhaustion a trap stays VTX-013's (ADR-0005 l.77).

## Known limitations and outstanding questions
- The RFC's open questions; 2, 3, 8, 9 and 10 now point to the task or owner matter that settles them.
- No measurement of compile time or memory was needed or made.
- Open for the coordinator: whether R2 and R4 come before v0.2's step 4, the heap ("What this leaves to other tasks"). Its decision ordered R2 to R4 against steps 1 and 2 only. Step 3, the probes, is new in this revision, and this draft reads it as unordered against R2 to R4 too.

## Review findings and resolution
Findings reported on pull request #92 at `742d70a`:
- **Specification guardian agent's report**, blocking:
  1. The pair's conflicts. Each pair item now reads the same in both drafts or is given to a named task in both: "What this leaves to other tasks".
  2. The gate. It now compares output, names the corpus, the digest and the comparison, says what a changed corpus means, and says what `golden.rs` and `layout.rs` become in R4.
  3. Binding 1 is reworded as in decision 7, here and in `targets.md` §4.3.
  4. The four owner matters stated in passing are now Owner decisions 7 to 10: `PROJECT.md` l.8, the macOS host, ADR-0001, hypervisor runs.
- **The guardian's non-blocking points.**
  - S16 is no longer among accepted decisions (`targets.md` §1a).
  - The sentence on checks is corrected above.
  - The `PROJECT.md` extension is Owner decision 7, and `targets.md` §5 says so.
- **ChatGPT's early finding R92-GPT-1.** The scheduler's sentence is rewritten as "What binds VTX-013", item 3. The whole RFC, `targets.md` and this handoff were searched for "thread", "single", "parallel" and "multicore", and no other sentence bars multicore actors.

## Next ready tasks and blockers
After acceptance: R0 (waits for VTX-011), R1, then R2 (after VTX-028, which edits the same trap routine) and R3, then R4. R0 and R1 come before v0.2's step 1. R1 needs `compiler/codegen/mod.rs`, which `compiler/lib.rs` l.30–32 reserves to the coordinator. The coordinator's work:
- a board task for the FFI RFC;
- VTX-013's entry amended for stack-overflow detection, the library trap and atomics.

## Owner approval if applicable
Ten questions under the RFC's "Owner decision". None has been asked or answered here.
