# Engineering handoff

Task ID: VTX-031
Primary: Claude (implementer agent)
Reviewer: none for this revision yet. The coordinator names the reviewers. This record does not say any review of this revision has happened.
Branch: `docs/VTX-031-target-independence`
Base SHA: `4b95dda`, the board's base for the task. The documents were first written on `5f8702b`.
Head SHA: the commit that adds this revision, whose SHA the implementer reports to the coordinator (a file cannot name the commit that holds it). Before it: `00c37f7` and `742d70a` (the first draft and the record of its checks), `d0068ae` (the first revision), `073079b` and `fb54c5c` (the coordinator's merge of `main` and board change).
Status: Proposed. A design draft, started in parallel with the remaining v0.1 work by the owner's decision in the coordinator's session of 2026-12-11. This second revision answers findings R92-1 to R92-11 of a Claude reviewer agent's same-vendor agent review of `fb54c5c`, as the coordinator disposed of them on pull request #92. It was made together with VTX-012's draft (pull request #93), by the same writer, so that the pair agree.

## Scope and acceptance criteria
A design task. No backend, executable writer or runtime for another target is built. The acceptance text of VTX-031 in `orchestration/tasks/board.json` is the definition of done. Each clause is answered in:
- **Measure the compiler as it stands** (specification and decisions, front end, IR, lowering, code generator, ELF writer, command): `docs/architecture/targets.md` section 1. Fifty-eight entries, each with its file and line or its section. This revision adds S17 (ADR-0005 l.35), C12, K10 and H2.
- **The accepted decisions that assume Linux, each named**: `targets.md` section 1a, S1 to S17, with what is not accepted said in its heading (ADR-0001, and ADR-0012's W2 and W3).
- **Each of issue #84's points, with its disposition**: RFC, "Issue #84, point by point".
- **Decide the boundaries**: `targets.md` sections 2 (B0–B7) and 5. **Propose tiers and what each needs**: RFC, "Tiers of targets and their evidence".
- **Which choices bind VTX-012 and VTX-013**: RFC, "Implementation dependencies", and the table "What this leaves to other tasks", byte-identical to VTX-012's RFC-0003.
- **Weigh the issue's order of work**: RFC, the last row of the issue #84 table.
- **The evidence the issue asks for**, with emulation and skips reported: RFC, the tiers, the evidence record and "Conformance tests".
- **Owner-reserved matters** (tiers that promise support, roadmap, SDK licences, signing, distribution, cost): RFC, "Owner decision", now eleven items.
- **Issue #86's three boundary points**: RFC, "Issue #86: what belongs to the boundaries".
- **The first refactoring steps**: RFC, R0–R4, with the gate that compares output.

## Specification and ADR references
The specification, sections 4.4, 5.2–5.4 and 6.1–6.3, O7 and O8. ADR-0001 (Proposed), ADR-0004 (S7), ADR-0005 (l.34, l.35, T1, T4, T5), 0006, 0008, 0009, 0010 (C8, C9, C11, C13, C15, C17, C18), 0011 (X3, X4) and 0012 (W1 accepted; W2 Proposed; W3 not an answer). `docs/architecture/compiler.md`, `PROJECT.md`, `ROADMAP.md` and `PILLARS.md`. Issues #84, #86 and #48, read from the coordinator's copies; they are design input. VTX-012's RFC-0001 to RFC-0003, as revised with this revision.

## Implementation and files changed
- `docs/architecture/targets.md` (30,117 bytes). Changed in this revision:
  - section 1a's heading sentence (R92-8) and S17 (R92-1); C12, K10 and H2 (R92-9); the counts, now 58 and 20;
  - B0 holds the minimum OS and SDK version, the stack's size and guard region (R92-5);
  - B1 says `check` takes the target, so spec O7 holds for each target (R92-3);
  - B2 says what its "addresses" exclude (R93-7);
  - B4 owns thread-local access and the stack in the process-start contract (R92-5);
  - B7 has a never-list;
  - section 3's Android emulator sentence (R92-6);
  - section 4.1 says how stack exhaustion ends, in VTX-012's words (R92-4);
  - section 5: a stack check where there is no guard region (R92-5); the paragraph on libc rewritten around ADR-0005 l.35 (R92-1);
  - section 6: the tests that need Linux and the GNU `timeout` (R92-9).
- `docs/rfcs/target-independence.md` (35,863 bytes). Changed in this revision:
  - the section-sign convention (R92-11a) and the policy sentence (R92-11b);
  - the counts and the independence sentence (R92-1);
  - the Android emulator (R92-6);
  - Tier 1 (provisional) (R92-7c);
  - the IR line and the list of later specification text, with O7, O8 and ADR-0005 l.35 (R92-3, R93-7);
  - the gate: one rule for every test that reads the interface, the refusal path, R2's two orders (R92-2);
  - the order of R2 and R4 before v0.2's step 4;
  - bindings 6 and 7 (R92-7b, R92-5);
  - the shared table;
  - Owner decisions 2, 4, 5 and 7 changed, 11 added (R92-1, R92-7).
- This handoff.

The RFC is over the 30 KB guide by about 6 KB. The gate now names every test that reads the interface and the refusal path's own comparison (about 2 KB), the shared table is 3.5 KB and must match VTX-012's byte for byte, and the owner's list grew to eleven items.

The coordinator's commits `073079b` and `fb54c5c` merged `main` and recorded VTX-031 as in progress in `orchestration/tasks/board.json` and `orchestration/tasks/README.md`. This revision changes no board file, and no source, specification or decision.

## Decisions (accepted vs proposed)
All are proposed. The ones a reviewer should question first:
1. **ADR-0005 l.35 is put to the owner, not read around** (R92-1). The first target on another OS needs it scoped to Linux or amended. Owner decision 7(b) recommends the amendment, "the platform's supported system library and no other external runtime", because a scoping would leave other OSes with no rule. The draft no longer calls "no libc" a non-principle.
2. **`check` takes the target, as `build` does** (R92-3), so spec O7 holds for each target. O8's closed list gains a kind for a missing capability. Both are specification text for the change that adds the option.
3. **One rule for every test that reads the interface** (R92-2). The step that changes what a test reads edits it only there and keeps every expected value. The list was found with a stated `grep`. It holds the reviewer's list, plus `bound.rs` and `end_to_end/mod.rs`, which the reviewer's list did not have. The refusal path gets its own comparison. R2 keeps each site's instruction order.
4. **R2 and R4 before v0.2's step 4**, with one reason in both drafts: the heap's platform calls and writable data are then written into the OS layer and the object-code sections from the start, not moved there later.
5. **"No v0.x native target is 32-bit" is now Owner decision 11**, a recommendation, with issue #86's "additional Android ABIs according to demand" named.
6. **Linux x86-64 is "Tier 1 (provisional)"** until a second build host and the harness work's records exist (Owner decision 2).
7. **B2's "addresses" means addresses as numbers.** Typed pointers, with loads and stores through them, are allowed (R93-7). VTX-012's RFCs cite this sentence and do not restate it.
8. Kept from the first revision: the internal convention is the platform C convention on the lowered signature; Linux keeps direct system calls; the default target is a constant; big-endian declined; the order Linux ARM64, Windows x86-64, macOS ARM64; the R0 gate.

## Exact test commands and observed results
- Every new citation was printed back with `sed` at `fb54c5c` and matched:
  - ADR-0005 l.35 and ADR-0012 l.3–5;
  - spec l.205–216 (S5, S6), l.274–278 (section 5.4), l.291–307 (O7);
  - `x86_64/mod.rs` l.391; the six procfs lines of K10; `orchestration/capped` l.36, l.40;
  - `runtime.rs` l.30–40 and l.68–86; `pipeline.rs` l.85–89 and l.235–252.
- The gate's list of tests is the output of `grep -rlE '\bCode\b|code\.(bytes|entry|functions)|write_executable|elf::executable|[^_a-z]executable\(' compiler/codegen tools/cli` at `fb54c5c`: sixteen files, three of them the sources that define the interface.
- The shared table was written once and put in VTX-031's RFC and in VTX-012's RFC-0003 from that one text. Its sha256, the same in both, is `692655d1bde2672fed0035419e8a37f53c6a3471d4b03490d24e08edd375b75f`, over the 3,515 bytes from its heading to the next heading.
- `orchestration/checks.sh` is run once on this commit after it is made. Its output is kept in `/tmp/claude-1000/s/949422902579/scratchpad/try-031/checks4.log` and reported to the coordinator with the commit's SHA. It is not quoted here, because recording it would take a further commit.

## Skipped tests and why
None was skipped by choice. The task builds nothing, so it has no tests of its own. "Expectations written before the implementation" does not apply: no code was written.

## Correctness/security review notes
- Every statement about a platform, a format or an ABI that comes from the author's knowledge is marked † or "from my knowledge" and was not checked in this repository. This revision adds:
  - Android's API level and its system images;
  - Mach-O's build-version fields;
  - thread-local access on Windows and Apple platforms;
  - WebAssembly's stack in linear memory;
  - armeabi-v7a being 32-bit;
  - macOS lacking GNU `timeout` by default.
- Found while measuring, and reported, not fixed:
  - the specification never names the CPU or the format `build` writes (S11);
  - ADR-0001 is still Proposed (S16, Owner decision 9);
  - frames up to 2 GiB have no stack probe (C11), which v0.2's step 3 closes.

## Known limitations and outstanding questions
- The RFC's open questions; 2, 3, 8, 9 and 10 point to the task or owner matter that settles them.
- No measurement of compile time or memory was needed or made.
- The RFC is about 6 KB over the 30 KB guide (above).

## Review findings and resolution
Findings of the Claude reviewer agent on `fb54c5c` (a same-vendor agent review), as the coordinator disposed of them:

| Finding | Where it is answered |
| --- | --- |
| R92-1, ADR-0005 l.35 | `targets.md` S17 and section 5; RFC, the independence sentence, the list of later text, Owner decision 7(b) |
| R92-2, tests that read the interface | RFC, the gate: one rule, the list with its `grep`, the refusal path, R2's two orders; R1, R2 and R4 in the table |
| R92-3, O7 and O8 | `targets.md` B1; RFC, the list of later specification text and issue #84 point 5 |
| R92-4, how exhaustion ends | `targets.md` section 4.1 and the shared table, in VTX-012's words |
| R92-5, minimum OS and SDK, stack and guard, Wasm, thread-local access | `targets.md` B0, B4 and section 5; RFC, binding 7 and "Safety and failure behavior" |
| R92-6, the Android emulator | `targets.md` section 3; RFC, issue #86's second point; marked † |
| R92-7, owner matters settled in passing | (a) Owner decision 11 and the shared table; (b) binding 6 and Owner decisions 4 and 5; (c) Tier 1 (provisional), Owner decision 2 |
| R92-8, "every record here is accepted" | `targets.md` section 1a's heading sentence |
| R92-9, the test harness | `targets.md` C12, K10, H2 and section 6 |
| R92-10, the pull request's description | The coordinator's; a draft is with the implementer's report |
| R92-11, section signs, the policy sentence, this handoff | One convention: a bare section sign refers to its own document, and the RFC names every one. The policy sentence names section 4.5's exception. This handoff names the board change and the base |

The pair: the shared table changed in both drafts. How stack exhaustion ends is said in the same words here and in VTX-012's RFC-0001. B2's "addresses" is defined here once and cited there.

Earlier findings, on `742d70a` (the specification guardian agent's report and ChatGPT's early finding), were answered in the first revision, `d0068ae`. The reviewer above found them answered, except the guardian's procedure point 4, the pull request's description (R92-10).

## Next ready tasks and blockers
After acceptance: R0 (waits for VTX-011), R1, then R2 (after VTX-028, which edits the same trap routine) and R3, then R4; R2 and R4 before v0.2's step 4. R1 needs `compiler/codegen/mod.rs`, which `compiler/lib.rs` l.30–32 reserves to the coordinator. The coordinator's work: a board task for the FFI RFC; VTX-013's entry amended for stack-overflow detection, the library trap and atomics.

## Owner approval if applicable
Eleven questions under the RFC's "Owner decision". None has been asked or answered here.
