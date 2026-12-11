# RFC-NNNN — Target independence: one front end and IR; separate CPU, ABI, OS and format layers
Status: Proposed
Task: VTX-031
Author: Claude (implementer agent of VTX-031)
Reviewer: none yet. The coordinator names the reviewers. Nothing here says a review has happened.

The number is left for the coordinator to assign at merge, because VTX-012's RFC is drafted at the same time. This RFC decides the boundaries for the ABI and the IR, so it is accepted by the first row of `.claude/skills/vertex-rfc/SKILL.md`: a specification guardian's report, a reviewer agent's approval and a report to the owner, who may overrule it. It changes nothing in v0.1. The questions under "Owner decision" are the owner's, and are not settled by accepting it.

A † marks a statement about a platform, format or ABI from the author's knowledge, not checked in this repository. A bare section sign refers to the document it stands in. This RFC has no numbered sections, so every section sign in it names its document: `targets.md` §4 is `docs/architecture/targets.md`, spec §6.1 the specification's.

## Problem and motivation

**Question.** Where does the compiler draw the lines between what every target shares and what belongs to a CPU, a platform ABI, an operating system and an executable format, so that targets beyond Linux x86-64 can be added without changing what a program means?

**Recommendation.** Adopt the layers and boundaries of `docs/architecture/targets.md` (B0–B7). Move today's code behind them in five refactoring tasks after VTX-011 (R0–R4 below), each with byte-identical Linux x86-64 output. Make support a claim that only recorded runs on the target can earn (tiers, below). Linux x86-64 stays the one supported target, and no other target is promised anything.

**Why.** The measurement (`targets.md` §1) finds 58 assumptions, none in the IR or lowering, twenty about the compiler's own host only. So the shared part is already target-free, and the target-specific code is small and in four places. Splitting it now costs a few reviewed refactors of about 1,600 lines of x86-64 code (`x86_64/{mod,frame,instructions}.rs` and `generate/`, tests included). Splitting it after v0.2 also means splitting a heap, aggregates and runtime calls. On `PILLARS.md`: security and correctness first, because each platform's protections and system interface become one layer's named obligation, with a floor (`targets.md` §5). Performance is unaffected, since the boundaries are inside the compiler. Developer experience: cross-compilation with an explicit target is the normal case. Maintainability: one axis changes at a time. Independence: no external backend or linker is made mandatory, and a platform's system library is used only where it is the platform's supported interface, which needs ADR-0005 l.35 amended or scoped (Owner decision 7).

**What would change this.** An owner decision to adopt an external backend such as LLVM or Cranelift (see "Alternatives"). Evidence that a boundary cannot hold, for example a target whose system interface cannot be expressed as platform calls. A calling convention for aggregates that cannot be the platform's applied to a lowered signature (VTX-012's RFC-0002 states one that can).

## Proposed semantics and examples

No syntax and no meaning of v0.1 changes. What this RFC fixes is the boundaries (`targets.md` §2), the policy on portable meaning (`targets.md` §4) except the exit status where a status is not 8 bits (`targets.md` §4.5), which open question 1 leaves to the second target's specification change, and the answers below.

### Issue #84, point by point

Issue #84 is design input, not an accepted decision. Its syntax is illustrative.

| Point | Answer | Reason |
| --- | --- | --- |
| 1. Shared front end and verified IR, portable observable semantics, no Linux assumption in shared IR | **Taken.** The front end, IR and lowering already hold none (`targets.md` §1c); B1 and B2 keep them so. Portable meaning is defined as the same behaviour everywhere except a closed, specified list (`targets.md` §4). Shared platform-independent optimisations are **deferred**: none exist ("no optimisation before conformance", `compiler.md` l.23) | PILLARS 1: one meaning for one program |
| 2. Machine-code backends apart from the platform ABI and the executable writer | **Taken** as B3, B4 and B5. Register allocation, SIMD, CPU feature selection and architecture-specific optimisation are **deferred**: none exist. The CPU feature baseline is part of the target and is never detected on the host | Correctness before optimisation (AGENTS.md) |
| 3. ELF, PE/COFF, Mach-O; linking; protections; debug and unwind data; native libraries; no bypassing platform security | **Taken** as boundaries and floors (`targets.md` §5), **deferred** in implementation to each target's task. **Changed:** the writer emits import tables for the platform's system library, so no external linker is needed for programs that use only that library. An external linker is allowed, never mandatory, for foreign objects and static libraries (the FFI RFC). Platform signing tools are used where a platform requires a signature. Below the floors, nothing is emitted | PILLARS 1 before 5: independence never at security's expense |
| 4. Interfaces for a portable runtime | **Taken** as the shape of B4: platform calls, plus a capability table per target. The content is **deferred** to VTX-013, whose acceptance gives it that work, except the two platform calls v0.2's heap needs, which VTX-012's RFC-0003 (step 4) defines for Linux and VTX-013 takes over. Recommended to VTX-013: a completion-shaped asynchronous I/O interface, which can be built over epoll and kqueue readiness and maps directly to IOCP and io_uring† | The board gives VTX-013 the runtime |
| 5. Cross-compilation, explicit and reproducible | **Taken** (`targets.md` §3): the target is always explicit, for `check` as for `build` (B1). The command's default is a constant, `x86_64-linux`, not the host. Bytes do not depend on the host. A `--target` option is **deferred** to the change that accepts a second target, because spec §6.1 C1 allows `-o` only | v0.1 unchanged; reproducibility is evidence |
| 6. WebAssembly consumes the shared IR | **Taken** as B7, a sibling of the CPU backends, at v0.7 as the roadmap says. The host bridge, and keeping JavaScript off the developer's path, are VTX-016's to design | Roadmap kept |
| Embedded and bare-metal targets, a smaller runtime profile | **Deferred**: no candidate tier until there is demand | Do not build speculative backends |
| Order: Linux x86-64; Linux ARM64; macOS ARM64 and Windows x86-64; Wasm by the roadmap | **Changed**: Linux ARM64 (the CPU changes; OS, format and runtime are held), then Windows x86-64 (the OS, format and ABI change; the CPU is held), then macOS ARM64 (a combination, plus signing). Wasm stays at v0.7. When each starts is the owner's | One axis at a time, so a failure has one cause |

### Issue #86: what belongs to the boundaries

Issue #86 is design input, and its task is VTX-032. Only these three points are answered here.

- **An ARM64 backend with separate Apple and Android ABI layers: taken.** One AArch64 CPU backend (encoding, branch relaxation, frames). ABI layers: AAPCS64 for Linux, AAPCS64 with Android's platform rules, Apple ARM64, and later Windows ARM64, as `targets.md` §5 describes them†. Separate OS layers for Android (bionic) and iOS (libSystem). The pointer-authentication ABI (arm64e) is **deferred**†.
- **Device and simulator or emulator told apart: taken.** An iOS simulator is a distinct target, with its own Mach-O platform† and its own evidence. An Android emulator is not a target: its runs count for its system image's ABI under the execution mode the record names (`targets.md` §3; Owner decision 10). Results are never pooled across modes or targets.
- **A library with a verified C-compatible ABI, beside an executable: taken as an output kind** (B6: executable, shared library, static library or object). Its pieces are an export list; C-convention entry thunks made from the ABI layer; a generated C header; a type rule that exports only types with a defined C mapping; and round-trip tests in which C code, compiled by the platform's C compiler on the target, calls each export with boundary values. It is proven first as a Linux x86-64 shared library, the one supported target, before any mobile target. It needs three things not decided here: specification text, since spec §4.4 (ADR-0004 S7) requires `main`; what a trap does inside a library (VTX-013); and `Bool` at a C boundary with the other FFI rules (the FFI task); both are in "What this leaves to other tasks". Today's functions already keep System V's preserved registers and alignment (`x86_64/mod.rs` l.35–47), so `i64` exports need no conversion. `Bool` arguments do (`targets.md` §5).

### Tiers of targets and their evidence

| Tier | What may be said | Evidence required | Decided by |
| --- | --- | --- | --- |
| 1 Supported | "supported" | On every merge to `main`: the conformance suite, the differential tests against the IR interpreter and the target's platform suite (artifact inspection, ABI, protections), run natively on the target's CPU and OS, with no conformance test skipped. Identical bytes from two build hosts. An evidence record for each release | the owner |
| 2 Tested | "tested on <hardware, OS version> at <revision>" | On every merge: cross-built and inspected, and conformance may run under emulation, labelled as such. For each release candidate: the full suite run natively and recorded, with every skip named and its reason given | the owner |
| 3 Builds | "the compiler can emit for it; it is not tested there" | On every merge: inspection of the artifacts. Any run is labelled emulated or simulated. No claim that the output works | the owner starts the work (a roadmap matter); the label follows the evidence |

**The evidence record**, one for each target and run: target; compiler revision; build host (OS, CPU); run host (CPU model, OS version); execution mode; suite counts (run, passed, failed, skipped, with each skip's name and reason); the artifacts' digests or a byte comparison across build hosts; date. The execution mode is one of: *native* (hardware of the target's ISA and OS, bare or under a hypervisor of the same ISA, named as such; that a hypervisor run counts as native is Owner decision 10); *emulated* (instruction translation, such as QEMU's TCG or Rosetta 2†); *simulator*. Emulated runs never count toward Tier 1 or toward a Tier 2 release run. Simulator runs count only for the simulator target. A claim of support quotes a record. A target's tier entry also lists the hosts it is built from, its target-dependent behaviour (`targets.md` §4), the SDK and signing it needs, and its maintenance cost (hardware, CI time). Where records are kept, and whether a gate checks them, belongs to the harness work that follows VTX-027.

Linux x86-64 is the supported target today. Its executable tests run on every merge (CI `ubuntu-24.04`, virtualised† x86-64) and on the development host. Under this policy its first Tier-1 record is the run of VTX-011's conformance suite. Tier 1 also asks for identical bytes from two build hosts on every merge, and nothing produces the second today. Until the harness work that follows VTX-027 provides it and keeps the records, Linux x86-64 is called *Tier 1 (provisional)* (Owner decision 2), and what that covers depends on Owner decision 10: if the CI runs count as native, only the second build host is missing; if not, nothing run on every merge counts, and the development host's run of each release is its only native record until a native runner exists.

## Grammar/type/ABI/IR impact

- **Grammar:** none.
- **Types:** none in v0.1. Rules for later types are in `targets.md` §4 (3, 4), for VTX-012.
- **ABI:** two named conventions (B3), and the loader's entry, which is neither (B4), reached through an entry adapter tested apart. On every target the internal convention is the platform C convention applied to the signature as VTX-012's RFC-0002 ("ABI") lowers it, which keeps the two equal until an accepted record says otherwise; for x86-64 that is System V AMD64, today's code. A Vertex aggregate crosses an external boundary only as a type declared C-compatible, which the FFI task defines.
- **IR:** rule B2. Nothing in the IR may depend on the target except through a type that names the target fact. B2 forbids addresses as numbers and allows typed pointers, with loads and stores through them; VTX-012's RFC-0001 and RFC-0003 cite it. A runtime operation added later has portable meaning, and what runtime IR asks of the platform is a platform-call operation (B4).
- **Specification text needed later**, each a first-row change made with the task that needs it, none now: spec §5.2 T1 and spec §5.3 T4 restated as observable behaviour, with today's text kept word for word as a Linux annex; spec §6.1 C1 for the target option, taken by `check` and `build` alike, so that spec O7 (the same diagnostics and status 1 from both) holds for each target; spec O8's closed list of kinds, for a missing capability (`targets.md` B1); spec §4.4 (ADR-0004 S7) for library output; spec §6.2 for a host whose paths are not bytes, only if such a host is proposed. Outside the specification: ADR-0005 l.35, with the first target on another OS (Owner decision 7); ADR-0005 l.34 ("the same source program must behave the same on the later WebAssembly backend"), amended to `targets.md` §4.1's closed list and §4.2's refusal of a missing capability, with the first target that has one (VTX-012's RFC-0002 amends it for where memory runs out); and `compiler.md` l.3 (the pipeline), l.21 (the encoder's fixups) and l.22 (the ELF layout), which R1 and R4 make untrue and update in the same pull request.

## Alternatives

1. **An external backend (LLVM or Cranelift).** It brings many targets, debug data and optimisation. It is declined for v0.x. It goes against ADR-0001's direction and against `PROJECT.md` l.8, whose sentence covers v0.1's output; declining it for all of v0.x extends that sentence, which is the owner's (Owner decision 7). The workspace allows no external crate. `PILLARS.md` l.17 ("prefer audited dependencies over unsafe reinvention") argues for it, and its weight grows with the number of targets. It is the owner's to revisit.
2. **Split when the second target arrives.** Rejected: the cost grows with every v0.2 feature written in the coupled form.
3. **An external system linker for every target.** Declined as mandatory, for the independence of `PROJECT.md` l.8, as Owner decision 7 would extend it to v0.x. Allowed where a platform or foreign objects require one.
4. **Direct system calls on every OS.** Declined. On macOS and Windows the system-call interface is not stable†, and Android filters apps' system calls†. The supported library is the platform's security boundary.
5. **The host as the default target.** Declined: output would depend on where it was built.
6. **A separate internal calling convention now.** Deferred: it changes bytes and buys nothing until stack maps or actor suspension need it.
7. **C as an intermediate language.** Declined: it needs a C compiler on every path.

## Safety and failure behavior

- An unknown target name is refused. When the option exists, that is a usage error with status 2 and no file. There is never a guess or a fallback.
- A capability the target lacks is refused at compile time, naming the target, by `check` as by `build`, or is an explicit runtime error. It is never emulated in silence (`targets.md` §4.2).
- Z4 holds for every backend. Each proves its own bound on code and frame size, as ADR-0009 did for x86-64. A program that passed the four phases and cannot be encoded is a compiler defect, status 3.
- A format writer never emits below its floor (`targets.md` §5). A target whose floor the writer cannot meet is not in the list of targets. No native target maps memory both writable and executable or runs on an executable stack, Linux x86-64 included once it has writable state, except by a reviewed decision.
- No relocation is truncated: the writer checks each against its range, and one that does not fit is answered by a proven bound, a veneer or a longer form (B5), so Z4 holds.
- A signature or package the platform requires is never left out. When the tool that makes it is missing, `build` fails and says so.
- No frame steps past the stack's end, on every backend: probes where there is a guard region, from v0.2's step 3 (VTX-012's RFC-0003), before its heap step; a check of the stack pointer less the frame where there is none (`targets.md` §5). How stack exhaustion ends: "What this leaves to other tasks".

## Compatibility and migration

Nothing changes for v0.1, its users or its conformance fixtures. R0–R4 change no output byte. A later ADR may move Linux x86-64 from `ET_EXEC` to a position-independent executable. That changes the bytes, and needs no relocation, because the code is already position-independent.

## Implementation dependencies

**The first refactoring steps**, in order. Each is one board task and one reviewable pull request, after VTX-011. R0 and R1 come before v0.2's step 1, R2, R3 and R4 before its step 4, and all five before any second target ("What this leaves to other tasks", which gives the reason). Each keeps Linux x86-64 the one target and changes no byte of its output.

**The gate: the compiler's output, compared.** Interfaces may change; output may not.
- *The corpus.* It holds `examples/factorial.vtx`, every positive conformance fixture of VTX-011, and the first 64 programs of the random generator (`compiler/codegen/elf/end_to_end/random.rs`) seeded as the differential test seeds it (`differential.rs` l.135, `0x0009_C0DE_5EED_0042`). R0 writes the 64 programs out as source files in the corpus, so that a later change to the generator does not change the corpus.
- *The pins.* For each program the test pins the length of its executable and its FNV-1a 64-bit digest (offset basis `0xcbf29ce484222325`, prime `0x100000001b3`, from my knowledge). The test checks its digest function against values worked out by hand for three short inputs. For `examples/factorial.vtx` and the fixtures it also pins the whole executable in hexadecimal. The digest catches accidental change and nothing more: it is no security property, and the full comparison is the script's.
- *The script.* The reviewer of each step runs it through `orchestration/capped`. It builds the corpus with `vertex` at the step's base and at its head and compares every pair of files with `cmp`. Any difference stops the step.
- *A changed corpus.* Within an R step neither the corpus nor a pin changes. A task that changes the output on purpose (VTX-011 adding fixtures; a step of v0.2 changing code generation) re-takes the pins in a commit of its own that says why. Each R step is compared against the pins of its own base.
- *Tests that read the interface.* One rule for every test that reads `Code` (its `bytes`, `entry` or `functions`), `write_executable` or `elf::executable`: the step that changes what it reads edits it only where it reads it, and leaves every expected value (bytes, offsets, header fields, statuses, messages) as it is. The reviewer checks the diff of those files for exactly that, and finds them as the author did, with `grep -rlE '\bCode\b|code\.(bytes|entry|functions)|write_executable|elf::executable|[^_a-z]executable\(' compiler/codegen tools/cli`, which also lists the three sources that define them. At `fb54c5c` the tests are `golden.rs` (written by hand before the generator existed), `bound.rs`, `density.rs`, `limits.rs` and `measure.rs` in `compiler/codegen/x86_64/`; the ELF writer's own tests (`elf/mod.rs` l.172–222) and `mod.rs`, `alignment.rs`, `differential.rs`, `traps.rs` and `layout.rs` in `compiler/codegen/elf/end_to_end/`; and `src/pipeline.rs`, `tests/build.rs` and `tests/agreement.rs` in `tools/cli/`.
- *The refusal path.* R1 also moves the path by which `build` exits with status 3 when a verified program cannot be encoded (`tools/cli/src/pipeline.rs` l.85–89). No program of the corpus reaches it, and no source within the size limit can (ADR-0009), so it is compared by a test of its own. The test at `pipeline.rs` l.235–252 checks only the start of the message, so a suffix added at l.89 would pass it; R0 therefore adds a test that the whole message equals "code generation failed: " followed by the generator's text that `limits.rs` l.62–80 pins. R1 leaves both tests unedited except for the call they make.
- *R2's two instruction orders.* The start code moves the argument before the system call number, because the argument is in RAX (`runtime.rs` l.37–38); the trap routine sets the number first (`runtime.rs` l.71–83). R2 keeps each site's order: its `Syscall` encoder places the number after the arguments where an argument comes from RAX and first otherwise, or R2 keeps the two sequences as they are. A single fixed order changes one site's bytes, and the pins stop the step.

| Step | What | Paths (proposed) | Waits for |
| --- | --- | --- | --- |
| R0 | **Pin the bytes.** The corpus, the test of its pins and the script, and the refusal path's whole-message test, as the gate above says. The pins are a snapshot taken at the task's base, and are stated as one | `compiler/codegen/elf/end_to_end/` (the test and the corpus), one script under `orchestration/` | VTX-011 |
| R1 | **The target and the composition point.** A `Target` with one variant and its facts (pointer width, byte order, page size, base address), and `codegen::build(Verified, Target)`, which joins generation and writing where `elf::executable` joins them today (E2), the status-3 refusal path with it (the gate). The command passes the constant default. No option is added | `compiler/codegen/mod.rs` (the coordinator's, `compiler/lib.rs` l.30–32), a new `compiler/codegen/target/`, `compiler/codegen/elf/`, `tools/cli/src/pipeline.rs`, the tests the gate names where they call `elf::executable`, and `docs/architecture/compiler.md` l.3 | R0 |
| R2 | **The OS out of the x86-64 generator.** System call numbers, the signal set and the descriptor (C3–C6) move to a Linux OS layer as platform calls. Status 70 and the messages (C5) move to a portable runtime description that cites spec §5.2. The x86-64 backend encodes `Syscall`, keeping each site's order of instructions (the gate) | `compiler/codegen/x86_64/generate/`, new `compiler/codegen/os/` and `compiler/codegen/runtime/` | R1, VTX-028 (same paths) |
| R3 | **The ABI out of the frame.** Argument registers, the stack-argument offset, alignment, preserved registers and the red zone (C8) become a System V AMD64 table. The internal convention is named and set equal to it | `compiler/codegen/x86_64/`, new `compiler/codegen/abi/` | R1 |
| R4 | **Object code between the backend and the writer.** `Code` becomes text and read-only data sections, symbols, `PcRel32` relocations and an entry symbol (C7, C10). The ELF writer places the data right after the text, in the one segment, at today's offsets, and resolves the relocations. New tests of relocation resolution are written before the code. Every test that reads `Code` or `write_executable` changes only where it reads them (the gate) | `compiler/codegen/x86_64/generate/`, `compiler/codegen/elf/`, new `compiler/codegen/object/`, the tests the gate names, and `docs/architecture/compiler.md` l.21–22 | R2, R3 |

Frame descriptions and line rows (B5) are added by the first task that needs them: a non-Linux target, or debug data.

**What binds VTX-012** (memory and type system). VTX-012's RFCs meet each item (RFC-0001, "Target dependence").
1. A language type has the same range and meaning on every target (`i64` is 64 bits on `wasm32` too); size, alignment and layout are the compiler's, per target, and not observable (RFC-0002, A6), except as item 3 says. A type whose range is a target fact would be a distinct named type; v0.2 has none.
2. Little-endian targets only. Any byte-level view is little-endian.
3. A type declared C-compatible at an FFI or library boundary has the target's C layout, target-dependent and documented as such (`targets.md` §4.3).
4. Collector metadata (stack maps, safepoints, roots) is Vertex's own data in its own section (B5). It does not rely on a platform's unwind format, which differs between DWARF, SEH and compact unwind†.
5. A native handle differs by OS (a descriptor, a `HANDLE`, a Mach port†). Ownership is over an opaque handle type that the OS layer supplies.
6. Memory ordering is defined on an abstract model, not on x86-64's stronger ordering†, and claims about it need runs on ARM64 hardware. So VTX-013's claims about multicore behaviour wait on Owner decisions 4 and 5.
7. A lower bound on each target's guard region is a target fact (B0); the stack's size is a run-time limit. Stack probes come before a heap, v0.2's step 3 (RFC-0003), and frames of run-time size are probed by a loop. A target with no guard region checks the stack pointer less the frame against the limit, on every backend (`targets.md` §5).

What VTX-031 needed from VTX-012 is answered: sizes and layout depend on the target and are not observable, no type's range does (item 1); the internal convention for aggregates is RFC-0002's "ABI"; v0.2 has no collector, and a later one keeps its own maps (item 4); the library trap and atomics are VTX-013's, `Bool` at a C boundary the FFI task's.

**What binds VTX-013** (runtime):
1. The runtime reaches the OS only through B4. No runtime code outside an OS layer names a system call, a signal or a descriptor.
2. Each runtime operation has a portable meaning, a capability state for each target (present, absent or limited) and its limits. An absent capability is explicit (`targets.md` §4.2).
3. The scheduler must support a single-thread mode, used where a target has no threads (a browser without cross-origin isolation, WASI preview 1†), and must not be limited to it. On a target with threads it may run actors on several worker threads, which is issue #48's native multicore scheduling. The scheduling model, its fairness and its latency guarantees are VTX-013's. Each target's capability table (item 2) says which modes it has, and nothing claims parallel execution on a target that lacks the capability.
4. UI-thread affinity and lifecycle events (suspend, resume, terminate, memory pressure) are OS-layer capabilities (issue #86).
5. Trap and fault handling (Unix signals, Windows structured exceptions, Mach exceptions†) sits behind the trap prelude and a fault-handler operation, and so does stack-overflow detection.

## What this leaves to other tasks
The same table stands in VTX-012's RFC-0003 and in VTX-031's target-independence RFC, and nowhere else; RFC-0001 and RFC-0002 point to it. Every item the two drafts share is either said the same way in both or given to a named task in both. All of it is proposed.

| Matter | Where it stands |
| --- | --- |
| What runtime code asks of the platform | Same in both: the IR carries no system call and no address as a number (VTX-031, B2, which says what its "addresses" exclude and that typed pointers, with loads and stores through them, stay allowed). Runtime routines may be written as IR; what they ask of the platform is a platform-call operation the OS layer provides (B4): a system call on Linux, an import elsewhere. |
| Stack probes | Same in both: before a heap exists, as v0.2's step 3, before the heap's step 4 (RFC-0003), on every target with a guard region, at an interval no larger than a lower bound on that region (VTX-031, B0). A frame whose size is known only at run time, as RFC-0002's G5 gives shared generic code, is probed by a loop over that size, from the step that brings it. A target without a guard region checks, at each function's entry, the stack pointer less the frame and the outgoing arguments against the stack's limit; the rule binds every backend, the Wasm backend included (VTX-031, `targets.md` §5). |
| How stack exhaustion ends | Undefined in v0.1 (ADR-0005 T5). From v0.2's step 3 it stays undefined but never writes outside the stack. Detecting it, and making it a trap, is VTX-013's. |
| The calling convention for aggregates | Stated by RFC-0002 ("ABI"): by address, a result through a hidden address, with the platform C convention placing every scalar and address, so that VTX-031's B3 (internal convention equal to the platform's) holds. Aggregates at an external boundary: the FFI task. |
| Allocation and running out of memory | RFC-0003's step 4 defines two platform calls, obtain and release memory, for the Linux OS layer (B4); VTX-013's platform interface takes them over and keeps their meaning. Running out is RFC-0001's M9 trap on every target. The allocator's writable state meets the native floor (VTX-031, `targets.md` §5: no mapping both writable and executable, a non-executable stack), checked in the artifact and at run time before step 4 enables the allocator. |
| A trap inside a library, or inside one actor | VTX-013: end the process, as in v0.1, or less. If less, no place a trapped activation may have left moved-from stays reachable. |
| Long destruction | Destroying a value takes time in proportion to what it owns, at the point RFC-0001's M5 fixes, with no bound on one destruction. How that meets scheduler latency, cancellation and an actor's recovery after a failure is VTX-013's; protocol P measures the longest single destruction (RFC-0001, P3). |
| Atomics and the memory-ordering model | VTX-013, on an abstract model. Claims about it need runs on ARM64 hardware (VTX-031's binding 6 on VTX-012), so VTX-013's multicore claims wait on VTX-031's Owner decisions 4 and 5. |
| Threads | v0.2 programs have one thread. VTX-013's scheduler has a single-thread mode for targets without threads and is not limited to it (issue #48). |
| FFI | A board task of its own for an FFI RFC, which the coordinator creates from this row. Scope: C-compatible types and their layout; `Bool` at a C boundary; calls into C and exported functions under B3's C convention; callbacks and their environments, which reopen RFC-0001's argument that no value contains itself; native handles as resources; pinning; raw pointers and the unsafe code they need; when an external linker may be used. Depends on: RFC-0001, RFC-0002 and VTX-031's RFC accepted. Paths: `docs/rfcs/`. It decides the language's side; VTX-013's "FFI" interface is the runtime's side (a foreign call that blocks, a callback on another thread), and whichever of the two is accepted second agrees with the first. VTX-032 waits for it. Neither draft decides it. |
| 32-bit targets | Lengths and indices are `i64` on every target (RFC-0002, A3), and an array a 32-bit target cannot address is the out-of-memory trap. Whether any v0.x native target is 32-bit is the owner's: VTX-031's Owner decision 11, recommending none until demand is shown, as issue #86 leaves "additional Android ABIs according to demand". `wasm32` comes at v0.7. |
| Order of VTX-031's R0 to R4 and v0.2's steps | R0 and R1 before step 1. R2, R3 and R4 before step 4 (R4 waits for R3), so that the heap's platform calls and writable data are written into the OS layer and into object-code sections from the start, not into today's coupled form to be moved later. R2 to R4 are not otherwise ordered against steps 1 to 3. |
| RFC numbers | 0001 to 0003 for VTX-012; VTX-031's is unnumbered. The coordinator assigns numbers at merge. |
| VTX-013's board entry | Gains, by a board change of the coordinator's: stack-overflow detection; the library trap; atomics; long destruction (above); which of `targets.md` §4.2's two answers a missing capability gets, a refusal at compile time or an explicit runtime error; and P8's gate (RFC-0001), under which VTX-013 claims nothing for multicore or actor performance, and decides nothing for or against counted sharing, a collector or shared immutable storage, before P8's measurements. |

## Conformance tests

For every target in a tier:
- the shared conformance suite (VTX-011's);
- the differential test against the IR interpreter (exists for x86-64: `end_to_end/differential.rs`);
- cross-target agreement: the same program gives the same status and standard error;
- artifact inspection by format: headers, segments, the floors of `targets.md` §5, imports; the native floor also at run time, with its two regressions;
- the ABI's alignment check for each convention (as `generate_checking_alignment`), and C round trips for library output; the entry adapter tested apart (B4);
- each backend's code-size bound, as ADR-0009's density tests;
- relocation tests at each end of every range no bound excludes, and linking and unwinding tests, wherever the format has them (B5); the runtime tests of VTX-013 on each target;
- reproducibility: the same bytes from two build hosts;
- refusals: an unknown target, and a missing capability;
- artifact size and performance measured as AGENTS.md requires (pinned environment, reproducible commands), with no claim of parity or advantage without a measurement.

R0's pin is the test for every refactoring step.

## Open questions

1. **Exit status** where a status is not 8 bits (Windows†) or does not exist (a browser): `targets.md` §4.5 proposes "modulo 256 wherever processes exist". It is decided with the second target's specification change.
2. **Reducible control flow**: should the verifier require it? This is the Wasm backend's question.
3. **AArch64 ELF alignment**: 4, 16 or 64 KiB, checked against kernels and Android's 16 KiB rule† by the ARM64 task.
4. **The spelling of target names, and the option's form**: the change of spec §6.1 C1.
5. **The specification never names what `build` writes** (S11). Should the change that adds the option say it for each target?

The library trap, `Bool` at a C boundary and the RFC's number are given to other tasks in the shared table; ADR-0001 and signing are Owner decisions 9, 8 and 12.

## Owner decision

1. Adopt Tiers 1 to 3 and the evidence record as the only basis on which the project says a target is supported, and make a Tier-1 record a condition of any release that calls a target supported (a release gate). Recommended: yes.
2. Keep Linux x86-64 as the only Tier-1 target, called *Tier 1 (provisional)* until a second build host and the harness work's records exist, and give no other target a tier until work on it is approved. What "provisional" covers depends on decision 10 ("Tiers"). Recommended: yes.
3. Name the order after the refactoring as Linux ARM64, then Windows x86-64, then macOS ARM64, with Wasm kept at v0.7 and no dates attached. Recommended: yes.
4. Build a Linux ARM64 backend for the v0.1 subset during v0.2, at Tier 3, to prove the CPU boundary, accepting that every later code-generation feature is then written for two CPUs. Recommended: yes, after R0–R4 and after VTX-012's memory model is accepted. With decision 5 it is also what VTX-013's claims about multicore behaviour wait for (binding 6).
5. Pay for an ARM64 Linux machine or CI runner when that backend starts, and nothing else now. Recommended: yes, with no purchase before the owner approves a figure. Without it no memory-ordering claim can be made (binding 6).
6. Decide each platform's SDK licence, signing (Apple, Microsoft), store and distribution terms only when a target that needs them is proposed. Recommended: defer.
7. Two independence sentences written for v0.1's one target. (a) Extend `PROJECT.md` l.8's "No mandatory external assembler, linker or LLVM" from v0.1's executable output to every target of v0.x, with an external linker allowed where a platform or foreign objects require one. (b) ADR-0005 l.35's "No libc and no external runtime in the generated program" (`targets.md` S17): scope it to Linux, or amend it so that a program uses the platform's supported system interface (its system library on a native OS; on WebAssembly, WASI's imports or the Vertex host bridge, B7) and no other external runtime, by the first row, with the first target on another OS. Recommended: yes to (a); for (b), the amendment, because "no external runtime" keeps its meaning on every target, where a scoping would leave the others with no rule.
8. Accept that Apple targets are built and signed on a macOS host with Apple's own signing tool, as issue #86 accepts, with that host's cost and the tool's licence decided when an Apple target is proposed. Such a host first needs the command's Linux-only tests (`targets.md` K10) and `orchestration/capped` (H2) made to run there or skipped by name. Recommended: yes.
9. ADR-0001 is still Proposed although v0.1 rests on it: accept it for v0.1 as it stands, and let this RFC, once accepted, carry its direction to later targets. Recommended: yes, and first of these, since this RFC carries ADR-0001's direction forward.
10. Count a run on hardware of the target's ISA, under a hypervisor of the same ISA and named as such in the record, as native evidence; without that, today's CI runs on virtualised† runners would not count. Recommended: yes.
11. Add no 32-bit native target in v0.x until demand is shown, as issue #86 leaves "additional Android ABIs according to demand" (armeabi-v7a would be one†), and decide such a target then, with VTX-012's `i64` lengths and indices unchanged on it. This was stated as a rule in the earlier draft and is the owner's. Recommended: yes.
12. Whether a platform signature (Apple's code signature, Authenticode) may ever be made by code in this repository rather than by the platform's own tool. `AGENTS.md` forbids custom production cryptography, so the draft no longer offers it. Recommended: no; the platform's tool only.
13. Say what part the other vendor has in accepting this RFC while the record of its return (pull request #90) is not merged. Recommended: the project's rule as GOVERNANCE.md states it when the RFC comes to be accepted, a reviewer agent that did not write the change, never called independent.
