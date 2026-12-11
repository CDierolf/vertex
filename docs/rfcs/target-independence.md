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

**Why.** The measurement (`targets.md` §1) finds 58 assumptions. None is in the IR or lowering, and the front end's two concern only the compiler's host. Twenty-two are in the code generator and the ELF writer, twenty-two in the specification, the decisions and the architecture documents, ten in the command and two in CI and the orchestration scripts. Twenty concern only the compiler's own host. So the shared part is already target-free, and the target-specific code is small and in four places. Splitting it now costs a few reviewed refactors of about 1,600 lines of x86-64 code (`x86_64/{mod,frame,instructions}.rs` and `generate/`, tests included). Splitting it after v0.2 also means splitting a heap, aggregates and runtime calls. On `PILLARS.md`: security and correctness first, because each platform's protections and system interface become one layer's named obligation, with a floor (`targets.md` §5). Performance is unaffected, since the boundaries are inside the compiler. Developer experience: cross-compilation with an explicit target is the normal case. Maintainability: one axis changes at a time. Independence: no external backend or linker is made mandatory, and a platform's system library is used only where it is the platform's supported interface, which needs ADR-0005 l.35 amended or scoped (Owner decision 7).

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

- **An ARM64 backend with separate Apple and Android ABI layers: taken.** One AArch64 CPU backend (encoding, branch relaxation, frames). ABI layers: AAPCS64 for Linux, AAPCS64 with Android's platform rules (x18 reserved†), Apple ARM64 (packed stack arguments, variadic arguments on the stack, x18 reserved, a frame-pointer chain†), and later Windows ARM64. Separate OS layers for Android (bionic) and iOS (libSystem). The pointer-authentication ABI (arm64e) is **deferred**†.
- **Device and simulator or emulator told apart: taken.** An iOS simulator is a distinct target, with its own Mach-O platform† and its own evidence. An Android emulator is not a target: it runs a system image of one Android ABI†, and its runs count for that ABI's target under the execution mode the record names, native for an arm64 image under a hypervisor on ARM64 hardware (Owner decision 10), emulated where instructions are translated (`targets.md` §3). Results are never pooled across modes or targets.
- **A library with a verified C-compatible ABI, beside an executable: taken as an output kind** (B6: executable, shared library, static library or object). Its pieces are an export list; C-convention entry thunks made from the ABI layer; a generated C header; a type rule that exports only types with a defined C mapping; and round-trip tests in which C code, compiled by the platform's C compiler on the target, calls each export with boundary values. It is proven first as a Linux x86-64 shared library, the one supported target, before any mobile target. It needs three things not decided here: specification text, since spec §4.4 (ADR-0004 S7) requires `main`; what a trap does inside a library (VTX-013, open question 2); and `Bool` at a C boundary with the other FFI rules (the FFI task, a board task of its own, open question 3). Today's functions already keep System V's preserved registers and alignment (`x86_64/mod.rs` l.35–47), so `i64` exports need no conversion. `Bool` arguments do (`targets.md` §5).

### Tiers of targets and their evidence

| Tier | What may be said | Evidence required | Decided by |
| --- | --- | --- | --- |
| 1 Supported | "supported" | On every merge to `main`: the conformance suite, the differential tests against the IR interpreter and the target's platform suite (artifact inspection, ABI, protections), run natively on the target's CPU and OS, with no conformance test skipped. Identical bytes from two build hosts. An evidence record for each release | the owner |
| 2 Tested | "tested on <hardware, OS version> at <revision>" | On every merge: cross-built and inspected, and conformance may run under emulation, labelled as such. For each release candidate: the full suite run natively and recorded, with every skip named and its reason given | the owner |
| 3 Builds | "the compiler can emit for it; it is not tested there" | On every merge: inspection of the artifacts. Any run is labelled emulated or simulated. No claim that the output works | the owner starts the work (a roadmap matter); the label follows the evidence |

**The evidence record**, one for each target and run: target; compiler revision; build host (OS, CPU); run host (CPU model, OS version); execution mode; suite counts (run, passed, failed, skipped, with each skip's name and reason); the artifacts' digests or a byte comparison across build hosts; date. The execution mode is one of: *native* (hardware of the target's ISA and OS, bare or under a hypervisor of the same ISA, named as such; that a hypervisor run counts as native is Owner decision 10); *emulated* (instruction translation, such as QEMU's TCG or Rosetta 2†); *simulator*. Emulated runs never count toward Tier 1 or toward a Tier 2 release run. Simulator runs count only for the simulator target. A claim of support quotes a record. A target's tier entry also lists the hosts it is built from, its target-dependent behaviour (`targets.md` §4), the SDK and signing it needs, and its maintenance cost (hardware, CI time). Where records are kept, and whether a gate checks them, belongs to the harness work that follows VTX-027.

Linux x86-64 is the supported target today. Its executable tests run on every merge (CI `ubuntu-24.04`, virtualised† x86-64) and on the development host. Under this policy its first Tier-1 record is the run of VTX-011's conformance suite; the CI runs count toward it only if the owner accepts Owner decision 10. Tier 1 also asks for identical bytes from two build hosts on every merge, and nothing produces the second today. Until the harness work that follows VTX-027 provides it and keeps the records, Linux x86-64 is called *Tier 1 (provisional)*: supported, with evidence from one build host (Owner decision 2).

## Grammar/type/ABI/IR impact

- **Grammar:** none.
- **Types:** none in v0.1. Rules for later types are in `targets.md` §4 (3, 4), for VTX-012.
- **ABI:** two named conventions (B3). On every target, the Vertex internal convention is the platform C convention applied to the signature as VTX-012's RFC-0002 ("ABI") lowers it: an aggregate passed by address, an aggregate result through a hidden address, every scalar and address then placed by the platform's rules. That is the reason B3 waited for, and it keeps the two conventions equal until an accepted record says otherwise. For x86-64 that is System V AMD64, which is today's code. A Vertex aggregate crosses an external boundary only as a type declared C-compatible, which the FFI task defines.
- **IR:** rule B2. Nothing in the IR may depend on the target except through a type that names the target fact. B2 forbids addresses as numbers and allows typed pointers, with loads and stores through them; `targets.md` B2 says so once, and VTX-012's RFC-0001 and RFC-0003 cite it. A runtime operation added later is added with portable meaning, never as a system call: runtime routines may themselves be written as IR, and what they ask of the platform is a platform-call operation the OS layer provides (B4).
- **Specification text needed later**, each a first-row change made with the task that needs it, none now: spec §5.2 T1 and spec §5.3 T4 restated as observable behaviour, with today's text kept word for word as a Linux annex; spec §6.1 C1 for the target option, taken by `check` and `build` alike, so that spec O7 (the same diagnostics and status 1 from both) holds for each target; spec O8's closed list of kinds, for a missing capability (`targets.md` B1); spec §4.4 (ADR-0004 S7) for library output; spec §6.2 for a host whose paths are not bytes, only if such a host is proposed. Outside the specification, ADR-0005 l.35, with the first target on another OS (Owner decision 7).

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
- A format writer never emits below its floor (`targets.md` §5). A target whose floor the writer cannot meet is not in the list of targets.
- A signature or package the platform requires is never left out. When the tool that makes it is missing, `build` fails and says so.
- Stack probes (C11) are required before the first target that needs them, and on every target with a guard region before a heap exists: v0.2's step 3 (VTX-012's RFC-0003), before its heap step. A target without a guard region checks the stack pointer against a limit instead (`targets.md` §5). How stack exhaustion ends: "What this leaves to other tasks".

## Compatibility and migration

Nothing changes for v0.1, its users or its conformance fixtures. R0–R4 change no output byte. A later ADR may move Linux x86-64 from `ET_EXEC` to a position-independent executable. That changes the bytes, and needs no relocation, because the code is already position-independent.

## Implementation dependencies

**The first refactoring steps**, in order. Each is one board task and one reviewable pull request, after VTX-011. R0 and R1 come before v0.2's step 1, R2 and R4 before its step 4, and all five before any second target ("What this leaves to other tasks", which gives the reason). Each keeps Linux x86-64 the one target and changes no byte of its output.

**The gate: the compiler's output, compared.** Interfaces may change; output may not.
- *The corpus.* It holds `examples/factorial.vtx`, every positive conformance fixture of VTX-011, and the first 64 programs of the random generator (`compiler/codegen/elf/end_to_end/random.rs`) seeded as the differential test seeds it (`differential.rs` l.135, `0x0009_C0DE_5EED_0042`). R0 writes the 64 programs out as source files in the corpus, so that a later change to the generator does not change the corpus.
- *The pins.* For each program the test pins the length of its executable and its FNV-1a 64-bit digest (offset basis `0xcbf29ce484222325`, prime `0x100000001b3`, from my knowledge). The test checks its digest function against values worked out by hand for three short inputs. For `examples/factorial.vtx` and the fixtures it also pins the whole executable in hexadecimal. The digest catches accidental change and nothing more: it is no security property, and the full comparison is the script's.
- *The script.* The reviewer of each step runs it through `orchestration/capped`. It builds the corpus with `vertex` at the step's base and at its head and compares every pair of files with `cmp`. Any difference stops the step.
- *A changed corpus.* Within an R step neither the corpus nor a pin changes. A task that changes the output on purpose (VTX-011 adding fixtures; a step of v0.2 changing code generation) re-takes the pins in a commit of its own that says why. Each R step is compared against the pins of its own base.
- *Tests that read the interface.* One rule for every test that reads `Code` (its `bytes`, `entry` or `functions`), `write_executable` or `elf::executable`: the step that changes what it reads edits it only where it reads it, and leaves every expected value (bytes, offsets, header fields, statuses, messages) as it is. The reviewer checks the diff of those files for exactly that, and finds them as the author did, with `grep -rlE '\bCode\b|code\.(bytes|entry|functions)|write_executable|elf::executable|[^_a-z]executable\(' compiler/codegen tools/cli`, which also lists the three sources that define them. At `fb54c5c` the tests are `golden.rs` (written by hand before the generator existed), `bound.rs`, `density.rs`, `limits.rs` and `measure.rs` in `compiler/codegen/x86_64/`; the ELF writer's own tests (`elf/mod.rs` l.172–222) and `mod.rs`, `alignment.rs`, `differential.rs`, `traps.rs` and `layout.rs` in `compiler/codegen/elf/end_to_end/`; and `src/pipeline.rs`, `tests/build.rs` and `tests/agreement.rs` in `tools/cli/`.
- *The refusal path.* R1 also moves the path by which `build` exits with status 3 when a verified program cannot be encoded (`tools/cli/src/pipeline.rs` l.85–89). No program of the corpus reaches it, and no source within the size limit can (ADR-0009), so R1 compares it on its own: the test at `pipeline.rs` l.235–252 and `limits.rs` l.62–80 keep their expected text and error unedited except for the call they make, and the message `build` prints, "code generation failed: " followed by the generator's text, is the same at R1's base and head.
- *R2's two instruction orders.* The start code moves the argument before the system call number, because the argument is in RAX (`runtime.rs` l.37–38); the trap routine sets the number first (`runtime.rs` l.71–83). R2 keeps each site's order: its `Syscall` encoder places the number after the arguments where an argument comes from RAX and first otherwise, or R2 keeps the two sequences as they are. A single fixed order changes one site's bytes, and the pins stop the step.

| Step | What | Paths (proposed) | Waits for |
| --- | --- | --- | --- |
| R0 | **Pin the bytes.** The corpus, the test of its pins and the script, as the gate above says. The pins are a snapshot taken at the task's base, and are stated as one | `compiler/codegen/elf/end_to_end/` (the test and the corpus), one script under `orchestration/` | VTX-011 |
| R1 | **The target and the composition point.** A `Target` with one variant and its facts (pointer width, byte order, page size, base address), and `codegen::build(Verified, Target)`, which joins generation and writing where `elf::executable` joins them today (E2), the status-3 refusal path with it (the gate). The command passes the constant default. No option is added | `compiler/codegen/mod.rs` (the coordinator's, `compiler/lib.rs` l.30–32), a new `compiler/codegen/target/`, `compiler/codegen/elf/`, `tools/cli/src/pipeline.rs`, and the tests the gate names where they call `elf::executable` | R0 |
| R2 | **The OS out of the x86-64 generator.** System call numbers, the signal set and the descriptor (C3–C6) move to a Linux OS layer as platform calls. Status 70 and the messages (C5) move to a portable runtime description that cites spec §5.2. The x86-64 backend encodes `Syscall`, keeping each site's order of instructions (the gate) | `compiler/codegen/x86_64/generate/`, new `compiler/codegen/os/` and `compiler/codegen/runtime/` | R1, VTX-028 (same paths) |
| R3 | **The ABI out of the frame.** Argument registers, the stack-argument offset, alignment, preserved registers and the red zone (C8) become a System V AMD64 table. The internal convention is named and set equal to it | `compiler/codegen/x86_64/`, new `compiler/codegen/abi/` | R1 |
| R4 | **Object code between the backend and the writer.** `Code` becomes text and read-only data sections, symbols, `PcRel32` relocations and an entry symbol (C7, C10). The ELF writer places the data right after the text, in the one segment, at today's offsets, and resolves the relocations. New tests of relocation resolution are written before the code. Every test that reads `Code` or `write_executable` changes only where it reads them (the gate) | `compiler/codegen/x86_64/generate/`, `compiler/codegen/elf/`, new `compiler/codegen/object/`, and the tests the gate names | R2, R3 |

Frame descriptions and line rows (B5) are added by the first task that needs them: a non-Linux target, or debug data.

**What binds VTX-012** (memory and type system). VTX-012's RFCs meet each item (RFC-0001, "Target dependence").
1. A language type has the same range and meaning on every target: `i64` holds 64-bit values on `wasm32` too. Its size, alignment and layout are the compiler's, chosen per target and not observable (VTX-012's RFC-0002, A6), except as item 3 says. A type whose range is a target fact would be a distinct named type; v0.2 has none, since lengths and indices are `i64`.
2. Little-endian targets only. Any byte-level view is little-endian.
3. The layout of an aggregate is not observable, except for a type declared C-compatible at an FFI or library boundary. Such a type has the target's C layout, which is target-dependent and documented as such.
4. Collector metadata (stack maps, safepoints, roots) is Vertex's own data in its own section (B5). It does not rely on a platform's unwind format, which differs between DWARF, SEH and compact unwind†.
5. A native handle differs by OS (a descriptor, a `HANDLE`, a Mach port†). Ownership is over an opaque handle type that the OS layer supplies.
6. Memory ordering is defined on an abstract model, not on x86-64's stronger ordering†, and claims about it need runs on ARM64 hardware. So VTX-013's claims about multicore behaviour wait on Owner decisions 4 and 5.
7. Stack size and guard regions are target facts (B0), and stack probes come before a heap: v0.2's step 3 (RFC-0003). A target with no guard region checks the stack pointer against a limit instead (`targets.md` §5).

**What VTX-031 needed from VTX-012, and where each now stands.**
- Whether any type's size depends on the target: sizes and layout do, and are not observable; no type's range does (item 1; RFC-0002, A6).
- The internal convention for aggregates: RFC-0002, "ABI" (see "Grammar/type/ABI/IR impact").
- Whether a collector needs frame pointers or only its own stack maps: v0.2 has no collector (RFC-0001); a later one keeps its own maps (item 4).
- What a trap does in library code, and the atomics model: VTX-013's.
- The representation of `Bool` at a C boundary, and the FFI rules for pinning, callbacks and handles: the FFI task's.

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
| Stack probes | Same in both: before a heap exists, as v0.2's step 3, before the heap's step 4 (RFC-0003), on every target with a guard region. A target without one checks the stack pointer against a limit instead (VTX-031, `targets.md` §5). |
| How stack exhaustion ends | Undefined in v0.1 (ADR-0005 T5). From v0.2's step 3 it stays undefined but never writes outside the stack. Detecting it, and making it a trap, is VTX-013's. |
| The calling convention for aggregates | Stated by RFC-0002 ("ABI"): by address, a result through a hidden address, with the platform C convention placing every scalar and address, so that VTX-031's B3 (internal convention equal to the platform's) holds. Aggregates at an external boundary: the FFI task. |
| Allocation and running out of memory | RFC-0003's step 4 defines two platform calls, obtain and release memory, for the Linux OS layer (B4); VTX-013's platform interface takes them over and keeps their meaning. Running out is RFC-0001's M9 trap on every target. |
| A trap inside a library, or inside one actor | VTX-013: end the process, as in v0.1, or less. If less, no place a trapped activation may have left moved-from stays reachable. |
| Atomics and the memory-ordering model | VTX-013, on an abstract model. Claims about it need runs on ARM64 hardware (VTX-031's binding 6 on VTX-012), so VTX-013's multicore claims wait on VTX-031's Owner decisions 4 and 5. |
| Threads | v0.2 programs have one thread. VTX-013's scheduler has a single-thread mode for targets without threads and is not limited to it (issue #48). |
| FFI: C-compatible types, `Bool` at a C boundary, pinning, callbacks, handles, raw pointers, unsafe code | A board task of its own for an FFI RFC, which the coordinator creates. Neither draft decides it. |
| 32-bit targets | Lengths and indices are `i64` on every target (RFC-0002, A3), and an array a 32-bit target cannot address is the out-of-memory trap. Whether any v0.x native target is 32-bit is the owner's: VTX-031's Owner decision 11, recommending none until demand is shown, as issue #86 leaves "additional Android ABIs according to demand". `wasm32` comes at v0.7. |
| Order of VTX-031's R0 to R4 and v0.2's steps | R0 and R1 before step 1. R2 and R4 before step 4, so that the heap's platform calls and writable data are written into the OS layer and into object-code sections from the start, not into today's coupled form to be moved later. R3 before any second target. R2 to R4 are not otherwise ordered against steps 1 to 3. |
| RFC numbers | 0001 to 0003 for VTX-012; VTX-031's is unnumbered. The coordinator assigns numbers at merge. |
| VTX-013's board entry | Gains stack-overflow detection, the library trap and atomics, by a board change of the coordinator's. |

## Conformance tests

For every target in a tier:
- the shared conformance suite (VTX-011's);
- the differential test against the IR interpreter (exists for x86-64: `end_to_end/differential.rs`);
- cross-target agreement: the same program gives the same status and standard error;
- artifact inspection by format: headers, segments, the floors of `targets.md` §5, imports;
- the ABI's alignment check for each convention (as `generate_checking_alignment`), and C round trips for library output;
- each backend's code-size bound, as ADR-0009's density tests;
- relocation, linking and unwinding tests wherever the format has them (B5), and the runtime tests of VTX-013 on each target;
- reproducibility: the same bytes from two build hosts;
- refusals: an unknown target, and a missing capability;
- artifact size and performance measured as AGENTS.md requires (pinned environment, reproducible commands), with no claim of parity or advantage without a measurement.

R0's pin is the test for every refactoring step.

## Open questions

1. **Exit status** where a status is not 8 bits (Windows†) or does not exist (a browser): `targets.md` §4.5 proposes "modulo 256 wherever processes exist". It is decided with the second target's specification change.
2. **A trap inside a library** called from a host application: end the process, as today, or return an error to the caller. VTX-013's ("What this leaves to other tasks").
3. **`Bool` at a C boundary**: one byte, matching C's `bool`, with normalising thunks; or `int64_t`. The FFI task's.
4. **Reducible control flow**: should the verifier require it? This is the Wasm backend's question.
5. **AArch64 ELF alignment**: 4, 16 or 64 KiB, checked against kernels and Android's 16 KiB rule† by the ARM64 task.
6. **The spelling of target names, and the option's form**: the change of spec §6.1 C1.
7. **The specification never names what `build` writes** (S11). Should the change that adds the option say it for each target?
8. **ADR-0001** is still Proposed although v0.1 rests on it (S16): Owner decision 9.
9. **Mach-O signatures** hash code pages. AGENTS.md forbids custom production cryptography, and the workspace forbids external crates. The recommendation is Apple's own tool, which needs a macOS host: Owner decision 8. The tool's licence is the owner's when an Apple target is proposed (Owner decision 6).
10. **The RFC's number**: "What this leaves to other tasks".

## Owner decision

1. Adopt Tiers 1 to 3 and the evidence record as the only basis on which the project says a target is supported. Recommended: yes.
2. Keep Linux x86-64 as the only Tier-1 target, called *Tier 1 (provisional)* until a second build host and the harness work's records exist, and give no other target a tier until work on it is approved. Recommended: yes.
3. Name the order after the refactoring as Linux ARM64, then Windows x86-64, then macOS ARM64, with Wasm kept at v0.7 and no dates attached. Recommended: yes.
4. Build a Linux ARM64 backend for the v0.1 subset during v0.2, at Tier 3, to prove the CPU boundary, accepting that every later code-generation feature is then written for two CPUs. Recommended: yes, after R0–R4 and after VTX-012's memory model is accepted. With decision 5 it is also what VTX-013's claims about multicore behaviour wait for (binding 6).
5. Pay for an ARM64 Linux machine or CI runner when that backend starts, and nothing else now. Recommended: yes, with no purchase before the owner approves a figure. Without it no memory-ordering claim can be made (binding 6).
6. Decide each platform's SDK licence, signing (Apple, Microsoft), store and distribution terms only when a target that needs them is proposed. Recommended: defer.
7. Two independence sentences written for v0.1's one target. (a) Extend `PROJECT.md` l.8's "No mandatory external assembler, linker or LLVM" from v0.1's executable output to every target of v0.x, with an external linker allowed where a platform or foreign objects require one. (b) ADR-0005 l.35's "No libc and no external runtime in the generated program" (`targets.md` S17): scope it to Linux, or amend it so that a program on another OS uses the platform's supported system library and no other external runtime, by the first row, with the first target on another OS. Recommended: yes to (a); for (b), the amendment, because "no external runtime" keeps its meaning on every OS, where a scoping would leave other OSes with no rule.
8. Accept that Apple targets are built and signed on a macOS host with Apple's own signing tool, as issue #86 accepts, with that host's cost and the tool's licence decided when an Apple target is proposed. Such a host first needs the command's Linux-only tests (`targets.md` K10) and `orchestration/capped` (H2) made to run there or skipped by name. Recommended: yes.
9. ADR-0001 is still Proposed although v0.1 rests on it: accept it for v0.1 as it stands, and let this RFC, once accepted, carry its direction to later targets. Recommended: yes.
10. Count a run on hardware of the target's ISA, under a hypervisor of the same ISA and named as such in the record, as native evidence; without that, today's CI runs on virtualised† runners would not count. Recommended: yes.
11. Add no 32-bit native target in v0.x until demand is shown, as issue #86 leaves "additional Android ABIs according to demand" (armeabi-v7a would be one†), and decide such a target then, with VTX-012's `i64` lengths and indices unchanged on it. This was stated as a rule in the earlier draft and is the owner's. Recommended: yes.
