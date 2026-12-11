# Targets: what is shared, what belongs to a CPU, an ABI, a format and an operating system

Status: Proposed, with `docs/rfcs/target-independence.md` (VTX-031). Nothing here binds until that RFC is accepted. Linux x86-64 stays the one supported target, and nothing here changes v0.1.

## Recommendation

Keep the front end, the IR and lowering target-free, as they already are, and put four layers below the verified IR, each behind an interface: a **CPU backend**, a **platform ABI**, an **operating-system layer** and an **executable-format writer**. Above them, an explicit **target**, chosen by the command and never by the host the compiler runs on. Move today's code behind these layers in five small steps after VTX-011 (the RFC, "Implementation dependencies"), each checked to leave every Linux x86-64 executable the same byte for byte.

The reason is the measurement in section 1. The front end, the IR and lowering assume nothing about the target (the front end's two entries concern the host). The coupling sits in four places: the trap and start routines (`compiler/codegen/x86_64/generate/runtime.rs`, 109 lines), the frame's calling convention (`frame.rs`), the ELF writer (`compiler/codegen/elf/mod.rs`), and `elf::executable`, which calls the x86-64 generator itself. Splitting them now is cheap. Every code-generation feature v0.2 adds (a heap, aggregates, runtime calls) would otherwise be written into the coupled form and split later at a higher price. Against `PILLARS.md`: security and correctness come first, and the layers make each platform's protections and system interface the obligation of one named layer, not a side effect of the code generator; a boundary inside the compiler costs no run time. The explicit target makes cross-compilation the normal case.

A † marks a statement about a platform, format or ABI from the author's knowledge, not checked in this repository; the task that relies on one checks it.

## 1. Measurement: where the compiler assumes Linux or x86-64 today

Method: every non-test source under `compiler/` and `tools/cli/src/`, the gates of the tests that execute programs, the specification and the decisions were read, then searched for OS, CPU, format and host words. Revision `5f8702b`.

Axes: **CPU**, the instruction set. **ABI**, calling convention and data layout. **FMT**, the executable format. **OS**, the system interface of the *target*. **HOST**, the operating system the compiler itself runs on; a target never depends on it. **EVID**, where tests run.

### 1a. Specification and decisions

Every record here is accepted except ADR-0001 (S16), which is still Proposed (the RFC, Owner decision 9).

| # | Where | What it assumes | Axis |
| --- | --- | --- | --- |
| S1 | spec §5.2 l.252–256; ADR-0005 T1 (l.51) | A trap is defined by its mechanism: `rt_sigprocmask` blocking SIGPIPE, `write` to descriptor 2, `exit_group(70)` | OS |
| S2 | spec §5.2 l.259; §6.3 l.399 (ADR-0010 C13) | "closed, or a pipe whose reader has gone": POSIX descriptors and SIGPIPE | OS, HOST |
| S3 | spec §5.3 l.269–271; ADR-0005 T4 (l.63) | Exit through `exit_group`, and "the kernel keeps the low 8 bits". Windows keeps 32 bits†, and a browser has no exit status | OS |
| S4 | spec §5.4 l.274–277; ADR-0005 T5 (l.64) | Stack exhaustion described for Linux (undefined, so not binding) | OS |
| S5 | spec §6.1 l.296, l.300–303 (O1, O2); ADR-0010 C11 | Atomic `rename` over the output in its directory, and `sync_all` before it | HOST |
| S6 | spec §6.1 l.297 (O3); ADR-0010 C15 | The output is "created executable, subject to the process umask": POSIX mode bits. A PE file has none† | HOST, FMT |
| S7 | spec §6.1 l.298 (C8); ADR-0010 C17 | File identity is device and inode | HOST |
| S8 | spec §6.1 l.299 (C9); ADR-0010 C18 | FIFOs, sockets, devices, symbolic links, `stat`/`lstat` | HOST |
| S9 | spec §6.2 l.327–330; ADR-0006 amendment l.74 | "On Linux, the only target of this version, a path is a sequence of bytes". The ADR says another target needs its own sentence | HOST |
| S10 | spec §6.1 l.288 (C1) | `-o` is the only option, so a target cannot be named on the command line | (target implicit) |
| S11 | whole specification | It never names the CPU or the format of what `build` writes. Only l.327 and S1 and S3 imply Linux; x86-64 and ELF are fixed by `compiler.md` and by ADR-0001, which is still Proposed | gap |
| S12 | spec §6.3 l.403–404 (Z4); ADR-0009 l.15–19, l.117 | Every program that passes the four phases must be encodable. The bound of 63.5 bytes of code per byte of source was proven for x86-64's 32-bit fields only | CPU |
| S13 | ADR-0008 l.18–27 | The nesting limit's stack margin was measured on an x86-64 host with a 2 MiB thread default | HOST |
| S14 | ADR-0011 X3 (l.737), X4 | SIGXFSZ is ignored by the command only on Linux x86-64; elsewhere the call does nothing | HOST |
| S15 | ADR-0012 (W1–W3; "Where `/dev/null` cannot be opened", l.157) | Descriptors 0–2, `/dev/null`, and the Rust runtime's behaviour before `main` on Unix | HOST |
| S16 | ADR-0001 l.3 (Proposed, not accepted) | Direct x86-64 and ELF output on Linux, with no external tool | CPU, FMT, OS |

### 1b. Architecture and project documents

| # | Where | What it assumes | Axis |
| --- | --- | --- | --- |
| D1 | `compiler.md` l.3 | The pipeline ends "x86-64 encoding -> ELF emission". Only Wasm is named as another consumer of the IR | CPU, FMT |
| D2 | `compiler.md` l.11, l.19 | System V AMD64 for every call, RBP frames, no red zone | ABI |
| D3 | `compiler.md` l.11, l.22 | `_start` exits through a Linux system call with no libc; `ET_EXEC` at `0x400000`; page 4096; `PT_GNU_STACK` | OS, FMT |
| D4 | `compiler.md` l.13; `tests/conformance/README.md` l.3, l.7 | Generated programs are executed on Linux x86-64, with explicit skip reporting elsewhere | EVID |
| D5 | `PROJECT.md` l.8; `ROADMAP.md` 0.1; `START_HERE.md` l.14 | Linux x86-64 ELF is the v0.1 deliverable (scope; it stays) | all |

### 1c. Front end, IR and lowering

| # | Where | What it assumes | Axis |
| --- | --- | --- | --- |
| F1 | `compiler/diagnostics/mod.rs` l.198–204 | `escape_path` escapes `as_encoded_bytes()`. On Linux these are the path's bytes. On Windows they would be WTF-8†, and §6.2's read-back rule would not give back the operating system's path | HOST |
| F2 | `compiler/parser/mod.rs` l.49–55 | The stack cost per nesting level was measured on x86-64 (S13) | HOST |
| I1 | `compiler/ir/mod.rs` l.27–28 | "A value is 64 bits wide", a `Bool` 0 or 1: a portable representation fixed in the shared IR, listed because a Wasm backend may prefer `i32` for `Bool` | none |

The lexer, the AST, the checker, `types`, lowering (`compiler/ir/lower/`), the verifier and the initialisation check have no target assumption. Searched by name for OS, CPU, format and ABI words, and read.

### 1d. Code generator (`compiler/codegen/x86_64/`)

| # | Where | What it assumes | Axis |
| --- | --- | --- | --- |
| C1 | `compiler/lib.rs` l.3–4, l.19–20; `codegen/mod.rs` l.1 | "the bytes of a Linux x86-64 executable": there is no layer between the CPU and the OS | all |
| C2 | `x86_64/mod.rs` l.16–18; `generate/runtime.rs` l.29–40 | The start code (`and rsp, -16`, call of `main`, `exit_group` through `syscall`) is emitted by the CPU backend | OS in CPU |
| C3 | `generate/runtime.rs` l.8–11 | Linux x86-64 system call numbers 1, 14, 231 | OS |
| C4 | `generate/runtime.rs` l.13–18 | `SIG_BLOCK` 0, an 8-byte kernel signal set, SIGPIPE as bit 12 | OS |
| C5 | `generate/runtime.rs` l.20–25 | Descriptor 2, status 70 and the two messages. These are language constants of §5.2, kept in the CPU backend | wrong layer |
| C6 | `generate/runtime.rs` l.52–84; `x86_64/mod.rs` l.265–268 | The Linux x86-64 system-call convention: number in RAX, arguments in RDI, RSI, RDX, R10; RCX and R11 clobbered | OS × CPU |
| C7 | `x86_64/mod.rs` l.24–27; `generate/runtime.rs` l.93–102 | The messages and the signal set are placed among the instructions, in the one read-and-execute segment. The CPU backend decides the section layout | FMT |
| C8 | `x86_64/mod.rs` l.35–47; `frame.rs` l.20–25; `generate/function.rs` l.182–208 | System V AMD64 for calls from Vertex to Vertex: argument registers, stack arguments at RBP+16, which registers are preserved | ABI |
| C9 | `frame.rs` l.16–18; `generate/mod.rs` l.35–50 | Frame and code limits from 32-bit fields. Correctly placed in the CPU backend; listed for S12 | CPU |
| C10 | `generate/mod.rs` l.20–33 | `Code` is one buffer, an entry offset and function offsets: no sections, symbols, relocations or frame descriptions | FMT boundary |
| C11 | `generate/function.rs` l.35–39; `frame.rs` l.16–18 | `sub rsp, <frame>` for frames up to 2,147,483,632 bytes with no stack probe. Windows needs probes past one page†. On any OS, a frame larger than the guard region can step past it (stack clash†) | OS |

### 1e. ELF writer (`compiler/codegen/elf/mod.rs`)

| # | Where | What it assumes | Axis |
| --- | --- | --- | --- |
| E1 | l.1–7 | "Pure ELF64 executable writer for the Linux x86-64 bootstrap": no section table, symbols, relocations or dynamic linking | FMT |
| E2 | l.12, l.44–54 | `executable()` calls `x86_64::generate` itself, so the writer is the point where the CPU and the format are joined | CPU × FMT |
| E3 | l.56–57, l.102 | `ET_EXEC` at the fixed `BASE_ADDRESS` `0x400000`, with no PIE and no ASLR | FMT, OS |
| E4 | l.60, l.124 | `PAGE_SIZE` 4096 as the segment alignment. ARM64 kernels with 16 KiB and 64 KiB pages exist†, and Android 15 requires 16 KiB alignment for Play† | OS, CPU |
| E5 | l.101 | `e_ident` OS ABI 0 (System V). Accepted by Linux; how FreeBSD brands an ELF file is not checked† | OS |
| E6 | l.103 | `EM_X86_64` | CPU |
| E7 | l.116–124 | One `PT_LOAD`, read and execute, holding the headers, the code and the data | FMT |
| E8 | l.126–132 | `PT_GNU_STACK`, read and write without execute: a GNU and Linux convention | OS |
| E9 | l.5–7 | No symbols, no debug data, no unwind data | FMT |
| E10 | l.9, l.230–236; `end_to_end/mod.rs` l.14–15, l.32–33 | Execution tests are compiled only on Unix and ignored, with a reason, off Linux x86-64 | EVID |

### 1f. Command (`tools/cli/`)

| # | Where | What it assumes | Axis |
| --- | --- | --- | --- |
| K1 | `src/pipeline.rs` l.10, l.85–90 | `build` calls `codegen::elf::executable` and takes no target | target implicit |
| K2 | `src/main.rs` l.7; `xfsz/src/lib.rs` l.4–22 | SIGXFSZ is 25 and ignored, on Linux x86-64 only (S14) | HOST |
| K3 | `src/arguments.rs` l.19, l.53, l.73, l.83 | `OsStrExt::as_bytes`, which is Unix-only: the command does not compile on a non-Unix host | HOST |
| K4 | `src/source.rs` l.19, l.26–41 | Device and inode through `MetadataExt` (S7) | HOST |
| K5 | `src/output.rs` l.53, l.146–158, l.177–184 | `FileTypeExt`, `mode(0o777)`, FIFO, socket, device (S6, S8) | HOST |
| K6 | `src/output.rs` l.82–84 | `sync_all`, then `rename` over the output (S5) | HOST |
| K7 | `src/report.rs` l.10, l.22, l.105 | `AsFd`, descriptor 1 duplicated, `EBADF` reported as success by the standard library | HOST |
| K8 | `src/lib.rs` l.69–73, l.110–115 | A 16 MiB worker stack. The API is portable; the size comes from x86-64 measurements | HOST |
| K9 | `tests/common/mod.rs` l.15–17, l.255 | Unix sockets, `ExitStatusExt`, `/bin/sh`. All 17 test files of the command compile this module | HOST, EVID |

### 1g. Continuous integration

| # | Where | What it assumes | Axis |
| --- | --- | --- | --- |
| H1 | `.github/workflows/ci.yml` l.37, l.68 | `ubuntu-24.04` runners only. Their x86-64 architecture is from GitHub's labelling† | EVID |

### Count by component

| Component | Assumptions | Of which HOST only |
| --- | --- | --- |
| Specification and decisions | 16 (S1–S16), one a gap (S11), one a Proposed record (S16) | 7 (S5, S7–S9, S13–S15); S2 and S6 in part |
| Architecture and project documents | 5 | 0 |
| Front end | 2 | 2 |
| IR and lowering | 0 (one note, I1) | 0 |
| Code generator | 11 | 0 |
| ELF writer | 10 | 0 |
| Command | 9 | 8 (K2–K9; K1 is the missing target) |
| CI | 1 | 0 |
| Total | 54 | 17 |

### Already portable, and worth keeping

- The IR defines traps as meaning, not mechanism (`ir/mod.rs` l.43–47), and leaves each backend to check its own encoding limits (l.65–67).
- ADR-0005 requires the same behaviour on the later Wasm backend (l.34), and chose `i64 minimum % -1 = 0` to match it (l.70).
- The generated code holds no absolute address. Calls and jumps are rel32, and data is reached by RIP-relative `lea` (`instructions.rs` l.122; `runtime.rs` l.66, l.73, l.88). `Code` can be "placed at any address" (`generate/mod.rs` l.20), so a position-independent executable needs no relocation for v0.1's code.
- Every field is written explicitly little-endian (`compiler.md` l.21; `elf/mod.rs` l.140–150), never by host struct layout.
- The IR interpreter (`ir/lower/interpreter.rs`) is a target-free oracle for differential tests (`end_to_end/differential.rs`). The alignment check (`generate/mod.rs` l.81–88) is an executable ABI test other conventions can reuse.

## 2. The layers and their boundaries

```text
source -> front end -> checked program -> lowering -> IR -> verifier -> Verified IR
                                                                          |
            +--------------------------------------------+-----------------+-----------------+
            v                                            v                                   v
  CPU backend (x86-64, AArch64, ...)  <- ABI layer    Wasm backend <- host interface    IR interpreter
            ^ runtime routines from the OS layer          |                              (test oracle)
            v                                            v
  object code: sections, symbols, relocations,          Wasm module
  frame descriptions, line rows
            v
  format writer (ELF, Mach-O, PE/COFF) + link plan + protections
            v
  artifact bytes -> command: the file, a platform signing tool, packaging
```

Each boundary is an interface a later task implements against: what crosses it, and what must never cross it. The names are descriptive, not module names.

**B0. Target.** A `Target` value is chosen by the command and passed down explicitly. It is never read from the host: no `cfg!(target_os)` or `cfg!(target_arch)` in the compiler library decides anything about output. It holds the CPU and its feature baseline, the ABI, the OS, the format, the environment (device, simulator, browser, WASI) and the output kind. From these follow its facts: pointer width, byte order, page and segment alignment, stack alignment. The list of targets is closed. An unknown name is refused, never guessed (section 3).

**B1. Front end to IR.** *Crosses:* the checked program. A target fact crosses only when the language has a construct whose meaning depends on one (v0.1 has none), and then as an explicit value, not a global. *Never:* the OS, the CPU or the host. Diagnostics do not depend on the target, except a diagnostic that a capability is missing, which names the target (section 4).

**B2. Verified IR to every backend.** *Crosses:* functions, blocks, slots, typed values and operations with portable meaning, traps as meaning, and, later, named runtime operations with portable meaning (exit, trap, allocation and so on). Runtime routines may themselves be IR; what they ask of the platform is a platform-call operation of B4. *Never:* registers, system calls, signals, descriptors, addresses, sections, calling conventions or page sizes. An IR construct whose meaning differs by target is an IR defect, unless its type names the target fact it depends on.

**B3. ABI layer to CPU backend.** *Crosses:* a calling-convention description. It gives where each argument and result goes, by class; stack alignment at a call; the size and alignment of a stack-argument slot; the callee-saved, caller-saved and reserved registers; the red zone; whether a frame pointer is required; shadow space; and, for the foreign-function interface, the size and alignment of C's scalar types. *Never:* encodings, system calls or file-format fields. There are two conventions: the *Vertex internal convention*, between Vertex functions, and the *platform C convention*, at a foreign call, an exported library function and the process entry. The first is the second applied to the signature as VTX-012's RFC-0002 ("ABI") lowers it: an aggregate passed by address, an aggregate result through a hidden address. So the two are equal on every target until VTX-012 or VTX-013 accepts a reason to differ (stack maps, tail calls, actor suspension). That keeps today's bytes, debuggers and profilers working. At a foreign call, an exported function or the process entry, an aggregate crosses only as a type declared C-compatible, with the C layout; the FFI task defines which types those are.

**B4. OS layer to CPU backend.** *Crosses:* for each runtime operation, a *platform call*. On Linux this is `Syscall { number, arguments }`. On every other OS it is `Import { library, symbol, arguments }`. It also carries the process-start contract (where the stack and the arguments are, and what alignment holds at entry) and the constant data the routines need. The CPU backend encodes the mechanism: the `syscall` instruction with its (CPU, OS) register convention, or a call through an import slot. *Never:* instruction bytes, or observable meaning such as status 70, which stays in the specification (C5 moves to a portable runtime description). The OS is not the kernel: Android runs on Linux but is its own OS layer (bionic, the NDK's public libraries†).

**B5. CPU backend to format writer.** *Crosses:* object code. That is sections by kind (text, read-only data, and later data, zero-filled, thread-local and runtime metadata); symbols (local or global, function or data, size); relocations of neutral kinds (PC-relative 32, absolute 64, AArch64 call 26, page 21 and low 12†, import slot); the entry symbol; the imports wanted; per function, a frame description (canonical frame address rules, saved registers, end of prologue); and line rows from the lowering's `SourceMap`. *Never:* file offsets, virtual addresses, header fields, page size, OS ABI flags or signatures. The CPU backend resolves branches inside one section itself, including relaxing a branch that is out of range (AArch64 conditional branches reach ±1 MiB and calls ±128 MiB†, and Z4 requires every valid program to build).

**B6. Format writer to command.** *Crosses:* the artifact's bytes and kind (executable, shared library, static library or object), and what the platform still requires (a signature, a package). The writer touches no file. *Never:* the command edits no bytes, and the writer neither signs nor packages. A required signature or package is made by the platform's tool, or an accepted in-repository implementation, and never left out.

**B7. Wasm backend.** It consumes B2 directly, beside the CPU backends, not through B5. Its host interface plays the part of B4: WASI imports, or a Vertex host bridge in a browser. Browser, WASI and native are different OS layers with different capability tables. The IR stays a control-flow graph that the Wasm backend restructures. Lowering makes only reducible graphs today (`if`, `while`); whether the verifier should require it is the Wasm task's question.

## 3. Target names and selection

- A target name spells CPU, vendor or OS, and environment in the familiar order (`x86_64-linux`, `aarch64-linux`, `aarch64-apple-ios`, `aarch64-apple-ios-sim`, `x86_64-windows`, `wasm32-wasip1`). The illustrative names in issue #84 are not accepted syntax. The final spelling is decided with the specification change that adds the option (RFC, open question 6).
- A simulator is a separate target. Its Mach-O build-version platform differs from the device's†, and its evidence counts only for itself. An Android emulator runs the device's ABI. It is the same target, and its evidence is labelled emulated.
- The default is a constant, `x86_64-linux`, so that `vertex build a.vtx -o a` keeps its v0.1 meaning on every host. The host never chooses.
- The output depends only on the source, the compiler's revision, the target and the options: never on the host, its environment, the clock or the source's path (debug data that records paths will need a remapping rule).

## 4. Portable observable semantics

1. A program behaves the same on every supported target: its results, traps, exit status and the bytes it writes. The exceptions are a closed list of target-dependent behaviours, each named in the specification: the stack depth at which exhaustion happens, memory and resource limits, and the capabilities a target lacks.
2. A capability a target lacks is refused at compile time when the program uses it, naming the target, or, where that cannot be known, is an explicit runtime error. It is never emulated in silence. Which of the two applies is VTX-013's decision.
3. Language types have the same range and meaning everywhere: `i64` holds 64-bit values on `wasm32` too. Their size, alignment and layout in memory are the compiler's, per target, and not observable (VTX-012's RFC-0002, A6), except for a type declared C-compatible at an FFI or library boundary, which has the target's C layout. A type whose range is a target fact (a pointer, say) would be a distinct named type; v0.2 has none, since lengths and indices are `i64`.
4. Every candidate target is little-endian†. Big-endian targets are declined until there is demand, so a byte-level view the language later offers is little-endian.
5. Mechanism is not semantics. The specification states the observable behaviour. When a second target is proposed, today's text of T1 and T4 (S1, S3) becomes a Linux annex, word for word. An exit status is the result modulo 256 on every target that has process statuses (Windows: the code masks it before `ExitProcess`†).

## 5. What each layer owes for a target

**CPU backend.** A proven bound on code size per byte of source and on frame size, as ADR-0009 gives for x86-64 (Z4). Branch relaxation where its ranges are short. Stack probes (C11) before the first target that needs them, and on every target before a heap exists: v0.2's step 3, before its heap step (VTX-012's RFC-0003). Stack-overflow detection, which would make exhaustion a trap, stays VTX-013's (ADR-0005 l.77). A CPU feature baseline that is named in the target and never detected on the host. A frame description for each function.

**ABI layer.** One convention table for each of System V AMD64, Win64, AAPCS64 (Linux, and Android with its reserved x18†), Apple ARM64 (stack arguments packed, variadic arguments on the stack, x18 reserved, a frame-pointer chain required†) and Windows ARM64. Thunks that normalise at a C boundary. For example, Vertex reads a `Bool` as all 64 bits (`x86_64/mod.rs` l.31–32), while a C caller defines only the low 8 bits of a `bool` argument†. So an exported function taking a `Bool` needs a thunk.

**OS layer.** The v0.1 runtime needs four operations: start (call `main`, then exit with its result), exit (status), write to standard error (best effort, one attempt) and a trap prelude (what keeps a broken standard error from changing the status). The mechanism for each:

| OS layer | Mechanism† | Note |
| --- | --- | --- |
| Linux | system calls, as today | The kernel's system-call interface is stable |
| Android | bionic through the NDK | A seccomp filter limits apps' system calls† |
| macOS, iOS | libSystem imports | System calls are not a stable interface on Apple platforms† |
| Windows | kernel32 imports (`GetStdHandle`, `WriteFile`, `ExitProcess`) | No signals: a broken pipe is an error code† |
| FreeBSD | libc imports | libc is the supported interface† |
| WASI | `fd_write`, `proc_exit` imports | |
| Browser | the Vertex host bridge | No process status. The bridge reports the result |

"No libc" is a property of the Linux layer, not a project principle. `PROJECT.md` l.8 asks for no mandatory assembler, linker or LLVM for v0.1's output (extending it to v0.x is the RFC's Owner decision 7), and a writer that emits import tables for the platform's system library needs none of them.

**Format writer.** For each format, the floor below which output is never made:

| Format | Floor for any new target | Debug and unwind |
| --- | --- | --- |
| ELF (Linux, Android, FreeBSD) | no segment both writable and executable; a non-executable stack; position-independent (`ET_DYN`), which Android requires†; segment alignment from the target's page size (E4); RELRO once writable data exists | DWARF `.eh_frame` and `.debug_line` |
| Mach-O (macOS, iOS) | position-independent; a code signature on ARM64, which the kernel requires†; the build-version platform (device or simulator) | compact unwind and DWARF† |
| PE/COFF (Windows) | `DYNAMICBASE`, `HIGHENTROPYVA`, `NXCOMPAT`†; stack probes | `.pdata`/`.xdata` for every non-leaf function†; CodeView/PDB |
| Wasm | validation by the engine | names section; DWARF for Wasm† |

Control-flow integrity marks (CET on x86-64, BTI and PAC on ARM64, Control Flow Guard on Windows†) are deferred to their own decision, then adopted for every target that has them. Moving Linux x86-64 itself from `ET_EXEC` to a position-independent executable changes its bytes: a separate ADR after v0.1, cheap because the code is already position-independent.

## 6. Host and target

The host assumptions (S5–S9, S13–S15, F1, K2–K9) limit where the compiler runs, not what it emits. The command builds only on Unix hosts (K3, K9). A non-Unix host would need specification text for O3, C8, C9 and §6.2's paths, and is not proposed. Cross-compiling from Linux x86-64 needs nothing from the host except, for Apple targets, the platform's signing tool†, which needs a macOS host (the RFC's Owner decision 8).
