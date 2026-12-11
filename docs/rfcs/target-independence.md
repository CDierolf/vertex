# RFC-NNNN — Target independence: one front end and IR; separate CPU, ABI, OS and format layers
Status: Proposed
Task: VTX-031
Author: Claude (implementer agent of VTX-031)
Reviewer: none yet. The coordinator names the reviewers. Nothing here says a review has happened.

The number is left for the coordinator to assign at merge, because VTX-012's RFC is drafted at the same time. This RFC decides the boundaries for the ABI and the IR, so it is accepted by the first row of `.claude/skills/vertex-rfc/SKILL.md`: a specification guardian's report, a reviewer agent's approval and a report to the owner, who may overrule it. It changes nothing in v0.1. The questions under "Owner decision" are the owner's, and are not settled by accepting it.

A † marks a statement about a platform, format or ABI from the author's knowledge, not checked in this repository. A section sign (§) without a document name refers to `docs/architecture/targets.md`, unless it follows "spec".

## Problem and motivation

**Question.** Where does the compiler draw the lines between what every target shares and what belongs to a CPU, a platform ABI, an operating system and an executable format, so that targets beyond Linux x86-64 can be added without changing what a program means?

**Recommendation.** Adopt the layers and boundaries of `docs/architecture/targets.md` (B0–B7). Move today's code behind them in five refactoring tasks after VTX-011 (R0–R4 below), each with byte-identical Linux x86-64 output. Make support a claim that only recorded runs on the target can earn (tiers, below). Linux x86-64 stays the one supported target, and no other target is promised anything.

**Why.** The measurement (`targets.md` §1) finds 54 assumptions. None is in the IR or lowering, and the front end's two concern only the compiler's host. Twenty-one are in the code generator and the ELF writer, twenty-one in the specification, the decisions and the architecture documents, nine in the command and one in CI. Seventeen concern only the compiler's own host. So the shared part is already target-free, and the target-specific code is small and in four places. Splitting it now costs a few reviewed refactors of about 1,600 lines of x86-64 code (`x86_64/{mod,frame,instructions}.rs` and `generate/`, tests included). Splitting it after v0.2 also means splitting a heap, aggregates and runtime calls. On `PILLARS.md`: security and correctness first, because each platform's protections and system interface become one layer's named obligation, with a floor (`targets.md` §5). Performance is unaffected, since the boundaries are inside the compiler. Developer experience: cross-compilation with an explicit target is the normal case. Maintainability: one axis changes at a time. Independence: no external backend, linker or libc is made mandatory.

**What would change this.** An owner decision to adopt an external backend such as LLVM or Cranelift (see "Alternatives"). Evidence that a boundary cannot hold, for example a target whose system interface cannot be expressed as platform calls. A memory model (VTX-012) that needs the internal calling convention to differ from the platform's from the start.

## Proposed semantics and examples

No syntax and no meaning of v0.1 changes. What this RFC fixes is the boundaries (`targets.md` §2), the policy on portable meaning (§4), and the answers below.

### Issue #84, point by point

Issue #84 is design input, not an accepted decision. Its syntax is illustrative.

| Point | Answer | Reason |
| --- | --- | --- |
| 1. Shared front end and verified IR, portable observable semantics, no Linux assumption in shared IR | **Taken.** The front end, IR and lowering already hold none (§1c); B1 and B2 keep them so. Portable meaning is defined as the same behaviour everywhere except a closed, specified list (§4). Shared platform-independent optimisations are **deferred**: none exist ("no optimisation before conformance", `compiler.md` l.23) | PILLARS 1: one meaning for one program |
| 2. Machine-code backends apart from the platform ABI and the executable writer | **Taken** as B3, B4 and B5. Register allocation, SIMD, CPU feature selection and architecture-specific optimisation are **deferred**: none exist. The CPU feature baseline is part of the target and is never detected on the host | Correctness before optimisation (AGENTS.md) |
| 3. ELF, PE/COFF, Mach-O; linking; protections; debug and unwind data; native libraries; no bypassing platform security | **Taken** as boundaries and floors (§5), **deferred** in implementation to each target's task. **Changed:** the writer emits import tables for the platform's system library, so no external linker is needed for programs that use only that library. An external linker is allowed, never mandatory, for foreign objects and static libraries (the FFI RFC). Platform signing tools are used where a platform requires a signature. Below the floors, nothing is emitted | PILLARS 1 before 5: independence never at security's expense |
| 4. Interfaces for a portable runtime | **Taken** as the shape of B4: platform calls, plus a capability table per target. The content is **deferred** to VTX-013, whose acceptance gives it that work. Recommended to VTX-013: a completion-shaped asynchronous I/O interface, which can be built over epoll and kqueue readiness and maps directly to IOCP and io_uring† | The board gives VTX-013 the runtime |
| 5. Cross-compilation, explicit and reproducible | **Taken** (§3): the target is always explicit. The command's default is a constant, `x86_64-linux`, not the host. Bytes do not depend on the host. A `--target` option is **deferred** to the change that accepts a second target, because spec §6.1 C1 allows `-o` only | v0.1 unchanged; reproducibility is evidence |
| 6. WebAssembly consumes the shared IR | **Taken** as B7, a sibling of the CPU backends, at v0.7 as the roadmap says. The host bridge, and keeping JavaScript off the developer's path, are VTX-016's to design | Roadmap kept |
| Embedded and bare-metal targets, a smaller runtime profile | **Deferred**: no candidate tier until there is demand | Do not build speculative backends |
| Order: Linux x86-64; Linux ARM64; macOS ARM64 and Windows x86-64; Wasm by the roadmap | **Changed**: Linux ARM64 (the CPU changes; OS, format and runtime are held), then Windows x86-64 (the OS, format and ABI change; the CPU is held), then macOS ARM64 (a combination, plus signing). Wasm stays at v0.7. When each starts is the owner's | One axis at a time, so a failure has one cause |

### Issue #86: what belongs to the boundaries

Issue #86 is design input, and its task is VTX-032. Only these three points are answered here.

- **An ARM64 backend with separate Apple and Android ABI layers: taken.** One AArch64 CPU backend (encoding, branch relaxation, frames). ABI layers: AAPCS64 for Linux, AAPCS64 with Android's platform rules (x18 reserved†), Apple ARM64 (packed stack arguments, variadic arguments on the stack, x18 reserved, a frame-pointer chain†), and later Windows ARM64. Separate OS layers for Android (bionic) and iOS (libSystem). The pointer-authentication ABI (arm64e) is **deferred**†.
- **Device and simulator or emulator told apart: taken.** An iOS simulator is a distinct target, with its own Mach-O platform† and its own evidence. An Android emulator runs the device ABI, so it is the same target, with every result labelled "emulated". Results are never pooled across these.
- **A library with a verified C-compatible ABI, beside an executable: taken as an output kind** (B6: executable, shared library, static library or object). Its pieces are an export list; C-convention entry thunks made from the ABI layer; a generated C header; a type rule that exports only types with a defined C mapping; and round-trip tests in which C code, compiled by the platform's C compiler on the target, calls each export with boundary values. It is proven first as a Linux x86-64 shared library, the one supported target, before any mobile target. It needs four things not decided here: specification text, since §4.4 (S7) requires `main`; what a trap does inside a library (open question 2); `Bool` at a C boundary (open question 3); and the FFI rules of VTX-012. Today's functions already keep System V's preserved registers and alignment (`x86_64/mod.rs` l.35–47), so `i64` exports need no conversion. `Bool` arguments do (`targets.md` §5).

### Tiers of targets and their evidence

| Tier | What may be said | Evidence required | Decided by |
| --- | --- | --- | --- |
| 1 Supported | "supported" | On every merge to `main`: the conformance suite, the differential tests against the IR interpreter and the target's platform suite (artifact inspection, ABI, protections), run natively on the target's CPU and OS, with no conformance test skipped. Identical bytes from two build hosts. An evidence record for each release | the owner |
| 2 Tested | "tested on <hardware, OS version> at <revision>" | On every merge: cross-built and inspected, and conformance may run under emulation, labelled as such. For each release candidate: the full suite run natively and recorded, with every skip named and its reason given | the owner |
| 3 Builds | "the compiler can emit for it; it is not tested there" | On every merge: inspection of the artifacts. Any run is labelled emulated or simulated. No claim that the output works | the owner starts the work (a roadmap matter); the label follows the evidence |

**The evidence record**, one for each target and run: target; compiler revision; build host (OS, CPU); run host (CPU model, OS version); execution mode; suite counts (run, passed, failed, skipped, with each skip's name and reason); the artifacts' digests or a byte comparison across build hosts; date. The execution mode is one of: *native* (hardware of the target's ISA and OS, bare or under a hypervisor of the same ISA, named as such); *emulated* (instruction translation, such as QEMU's TCG or Rosetta 2†); *simulator*. Emulated runs never count toward Tier 1 or toward a Tier 2 release run. Simulator runs count only for the simulator target. A claim of support quotes a record. A target's tier entry also lists the hosts it is built from, its target-dependent behaviour (`targets.md` §4), the SDK and signing it needs, and its maintenance cost (hardware, CI time). Where records are kept, and whether a gate checks them, belongs to the harness work that follows VTX-027.

Linux x86-64 is the supported target today. Its executable tests run on every merge (CI `ubuntu-24.04`, virtualised† x86-64) and on the development host. Under this policy its first Tier-1 record is the run of VTX-011's conformance suite.

## Grammar/type/ABI/IR impact

- **Grammar:** none.
- **Types:** none in v0.1. Rules for later types are in `targets.md` §4 (3, 4), for VTX-012.
- **ABI:** two named conventions (B3). On every target, the Vertex internal convention equals the platform C convention until an accepted record says otherwise. For x86-64 that is System V AMD64, which is today's code.
- **IR:** rule B2. Nothing in the IR may depend on the target except through a type that names the target fact. A runtime operation added later is added with portable meaning, never as a system call.
- **Specification text needed later**, each a first-row change made with the task that needs it, none now: §5.2 T1 and §5.3 T4 restated as observable behaviour, with today's text kept word for word as a Linux annex; §6.1 C1 for the target option; §4.4 S7 for library output; §6.2 for a host whose paths are not bytes, only if such a host is proposed.

## Alternatives

1. **An external backend (LLVM or Cranelift).** It brings many targets, debug data and optimisation. It is declined for v0.x. It contradicts ADR-0001's direction and `PROJECT.md` l.8, and the workspace allows no external crate. `PILLARS.md` l.17 ("prefer audited dependencies over unsafe reinvention") argues for it, and its weight grows with the number of targets. It is the owner's to revisit.
2. **Split when the second target arrives.** Rejected: the cost grows with every v0.2 feature written in the coupled form.
3. **An external system linker for every target.** Declined as mandatory, for the independence of `PROJECT.md` l.8. Allowed where a platform or foreign objects require one.
4. **Direct system calls on every OS.** Declined. On macOS and Windows the system-call interface is not stable†, and Android filters apps' system calls†. The supported library is the platform's security boundary.
5. **The host as the default target.** Declined: output would depend on where it was built.
6. **A separate internal calling convention now.** Deferred: it changes bytes and buys nothing until stack maps or actor suspension need it.
7. **C as an intermediate language.** Declined: it needs a C compiler on every path.

## Safety and failure behavior

- An unknown target name is refused. When the option exists, that is a usage error with status 2 and no file. There is never a guess or a fallback.
- A capability the target lacks is refused at compile time, naming the target, or is an explicit runtime error. It is never emulated in silence (`targets.md` §4.2).
- Z4 holds for every backend. Each proves its own bound on code and frame size, as ADR-0009 did for x86-64. A program that passed the four phases and cannot be encoded is a compiler defect, status 3.
- A format writer never emits below its floor (`targets.md` §5). A target whose floor the writer cannot meet is not in the list of targets.
- A signature or package the platform requires is never left out. When the tool that makes it is missing, `build` fails and says so.
- Stack probes (C11) are required before the first target that needs them, and on every target before a heap exists (VTX-013, ADR-0005 l.77).

## Compatibility and migration

Nothing changes for v0.1, its users or its conformance fixtures. R0–R4 change no output byte. A later ADR may move Linux x86-64 from `ET_EXEC` to a position-independent executable. That changes the bytes, and needs no relocation, because the code is already position-independent.

## Implementation dependencies

**The first refactoring steps**, in order. Each is one board task and one reviewable pull request, after VTX-011. Each keeps Linux x86-64 the one target and its output unchanged byte for byte. `golden.rs`, written by hand before the generator existed, and `end_to_end/layout.rs` must pass unedited in every step. A step that needs either changed has changed the output, and is stopped.

| Step | What | Paths (proposed) | Waits for |
| --- | --- | --- | --- |
| R0 | **Pin the bytes.** A test compares whole executables: `examples/factorial.vtx` and VTX-011's positive fixtures in full, as hexadecimal, and the first 64 programs of the seeded generator (`end_to_end/random.rs`) by length and a 64-bit digest. The pins are a snapshot taken at the task's base, and are stated as one. Beside it, a script the reviewer runs through `orchestration/capped`: it builds the corpus with `vertex` at the base SHA and at the head, and compares every file with `cmp` | `compiler/codegen/elf/end_to_end/`, one script under `orchestration/` | VTX-011 |
| R1 | **The target and the composition point.** A `Target` with one variant and its facts (pointer width, byte order, page size, base address), and `codegen::build(Verified, Target)`, which joins generation and writing where `elf::executable` joins them today (E2). The command passes the constant default. No option is added | `compiler/codegen/mod.rs` (the coordinator's, `compiler/lib.rs` l.30–32), a new `compiler/codegen/target/`, `compiler/codegen/elf/`, `tools/cli/src/pipeline.rs` | R0 |
| R2 | **The OS out of the x86-64 generator.** System call numbers, the signal set and the descriptor (C3–C6) move to a Linux OS layer as platform calls. Status 70 and the messages (C5) move to a portable runtime description that cites §5.2. The x86-64 backend encodes `Syscall` | `compiler/codegen/x86_64/generate/`, new `compiler/codegen/os/` and `compiler/codegen/runtime/` | R1, VTX-028 (same paths) |
| R3 | **The ABI out of the frame.** Argument registers, the stack-argument offset, alignment, preserved registers and the red zone (C8) become a System V AMD64 table. The internal convention is named and set equal to it | `compiler/codegen/x86_64/`, new `compiler/codegen/abi/` | R1 |
| R4 | **Object code between the backend and the writer.** `Code` becomes text and read-only data sections, symbols, `PcRel32` relocations and an entry symbol (C7, C10). The ELF writer places the data right after the text, in the one segment, at today's offsets, and resolves the relocations. New tests of relocation resolution are written before the code | `compiler/codegen/x86_64/generate/`, `compiler/codegen/elf/`, new `compiler/codegen/object/` | R2, R3 |

Frame descriptions and line rows (B5) are added by the first task that needs them: a non-Linux target, or debug data.

**What binds VTX-012** (memory and type system):
1. A language type has the same size, range and meaning on every target. A type whose width is a target fact is a distinct named type.
2. Little-endian targets only. Any byte-level view is little-endian.
3. The layout of an aggregate is not observable, except for a type declared C-compatible at an FFI or library boundary. Such a type has the target's C layout, which is target-dependent and documented as such.
4. Collector metadata (stack maps, safepoints, roots) is Vertex's own data in its own section (B5). It does not rely on a platform's unwind format, which differs between DWARF, SEH and compact unwind†.
5. A native handle differs by OS (a descriptor, a `HANDLE`, a Mach port†). Ownership is over an opaque handle type that the OS layer supplies.
6. Memory ordering is defined on an abstract model, not on x86-64's stronger ordering†, and claims about it need runs on ARM64 hardware.
7. Stack size and guard regions are target facts, and stack probes come before a heap.

**What VTX-031 needs from VTX-012:** whether any type's size depends on the target; what a trap does in library code; the representation of `Bool` at a C boundary; whether the collector needs frame pointers or only its own stack maps; the FFI rules for pinning, callbacks and handles; the atomics model.

**What binds VTX-013** (runtime):
1. The runtime reaches the OS only through B4. No runtime code outside an OS layer names a system call, a signal or a descriptor.
2. Each runtime operation has a portable meaning, a capability state for each target (present, absent or limited) and its limits. An absent capability is explicit (§4.2).
3. The scheduler must run on a single thread. Some targets have no threads: a browser without cross-origin isolation, WASI preview 1†.
4. UI-thread affinity and lifecycle events (suspend, resume, terminate, memory pressure) are OS-layer capabilities (issue #86).
5. Trap and fault handling (Unix signals, Windows structured exceptions, Mach exceptions†) sits behind the trap prelude and a fault-handler operation, and so does stack-overflow detection.

## Conformance tests

For every target in a tier:
- the shared conformance suite (VTX-011's);
- the differential test against the IR interpreter (exists for x86-64: `end_to_end/differential.rs`);
- cross-target agreement: the same program gives the same status and standard error;
- artifact inspection by format: headers, segments, the floors of §5, imports;
- the ABI's alignment check for each convention (as `generate_checking_alignment`), and C round trips for library output;
- each backend's code-size bound, as ADR-0009's density tests;
- relocation, linking and unwinding tests wherever the format has them (B5), and the runtime tests of VTX-013 on each target;
- reproducibility: the same bytes from two build hosts;
- refusals: an unknown target, and a missing capability;
- artifact size and performance measured as AGENTS.md requires (pinned environment, reproducible commands), with no claim of parity or advantage without a measurement.

R0's pin is the test for every refactoring step.

## Open questions

1. **Exit status** where a status is not 8 bits (Windows†) or does not exist (a browser): `targets.md` §4.5 proposes "modulo 256 wherever processes exist". It is decided with the second target's specification change.
2. **A trap inside a library** called from a host application: end the process, as today, or return an error to the caller. This is VTX-012's error model.
3. **`Bool` at a C boundary**: one byte, matching C's `bool`, with normalising thunks; or `int64_t`.
4. **Reducible control flow**: should the verifier require it? This is the Wasm backend's question.
5. **AArch64 ELF alignment**: 4, 16 or 64 KiB, checked against kernels and Android's 16 KiB rule† by the ARM64 task.
6. **The spelling of target names, and the option's form**: the change of §6.1 C1.
7. **The specification never names what `build` writes** (S11). Should the change that adds the option say it for each target?
8. **ADR-0001** is still Proposed although v0.1 rests on it (S16). Accept it, or supersede it with this RFC once accepted?
9. **Mach-O signatures** hash code pages. AGENTS.md forbids custom production cryptography, and the workspace forbids external crates. The recommendation is Apple's own tool on a macOS host for Apple targets (the requirement of a macOS host is accepted, as issue #86 accepts it). The tool's licence is the owner's.
10. **The RFC's number**, given VTX-012's parallel draft.

## Owner decision

1. Adopt Tiers 1 to 3 and the evidence record as the only basis on which the project says a target is supported. Recommended: yes.
2. Keep Linux x86-64 as the only Tier-1 target, and give no other target a tier until work on it is approved. Recommended: yes.
3. Name the order after the refactoring as Linux ARM64, then Windows x86-64, then macOS ARM64, with Wasm kept at v0.7 and no dates attached. Recommended: yes.
4. Build a Linux ARM64 backend for the v0.1 subset during v0.2, at Tier 3, to prove the CPU boundary, accepting that every later code-generation feature is then written for two CPUs. Recommended: yes, after R0–R4 and after VTX-012's memory model is accepted.
5. Pay for an ARM64 Linux machine or CI runner when that backend starts, and nothing else now. Recommended: yes, with no purchase before the owner approves a figure.
6. Decide each platform's SDK licence, signing (Apple, Microsoft), store and distribution terms only when a target that needs them is proposed. Recommended: defer.
