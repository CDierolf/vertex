# Targets: what is shared, what belongs to a CPU, an ABI, a format and an operating system

Status: Accepted, with `docs/rfcs/0004-target-independence.md` (VTX-031), in pull request #128: in force when that pull request merges, and not before. The owner's answers to its Owner decisions 1 to 13, as the coordinator reports them in the RFC, accept no text. Linux x86-64 stays the one supported target, and nothing here changes v0.1. What is cited here of VTX-012's RFC-0001 to RFC-0003 binds only once they are accepted.

## Recommendation

Keep the front end, the IR and lowering target-free, as they already are, and put four layers below the verified IR, each behind an interface: a **CPU backend**, a **platform ABI**, an **operating-system layer** and an **executable-format writer**. Above them, an explicit **target**, chosen by the command and never by the host the compiler runs on. Move today's code behind these layers in five small steps after VTX-011 (the RFC, "Implementation dependencies"), each checked to leave every Linux x86-64 executable the same byte for byte.

The reason is the measurement in section 1. The front end, the IR and lowering assume nothing about the target (the front end's two entries concern the host). The coupling sits in four places: the trap and start routines (`compiler/codegen/x86_64/generate/runtime.rs`, 117 lines), the frame's calling convention (`frame.rs`), the ELF writer (`compiler/codegen/elf/mod.rs`), and `elf::executable`, which calls the x86-64 generator itself. Splitting them now is cheap. Every code-generation feature v0.2 adds (a heap, aggregates, runtime calls) would otherwise be written into the coupled form and split later at a higher price. How this weighs against `PILLARS.md` is the RFC's.

A † marks a statement about a platform, format or ABI from the author's knowledge, not checked in this repository; the task that relies on one checks it. A bare section sign (§4) refers to the document it stands in; the specification's sections are always written with its name (spec §5.2), and so are this document's in the RFC, which has no numbered sections (`targets.md` §4).

## 1. Measurement: where the compiler assumes Linux or x86-64 today

Method: every non-test source under `compiler/` and `tools/cli/src/`, the gates of the tests that execute programs, the specification and the decisions were read, then searched for OS, CPU, format and host words. Revision `5f8702b`. The second revision added S17, C12, K10 and H2, checked at `fb54c5c`, whose code and decisions are those of `5f8702b`. For the RFC's acceptance every line cited here was read again at `50e46b9` and is cited as it stands there. What had changed since `5f8702b` in the specification and in those sources, the texts that ADR-0014 to ADR-0017 put in force, and the release recipe were read for new assumptions; the whole search was not made again. An entry is one matter, with every place that states it: what those records assume joined the entries of their matters (S1, S2, S14, S15), and the recipe is the one new entry (H3).

Axes: **CPU**, the instruction set. **ABI**, calling convention and data layout. **FMT**, the executable format. **OS**, the system interface of the *target*. **HOST**, the operating system the compiler itself runs on; a target never depends on it. **EVID**, where tests run.

### 1a. Specification and decisions

Every record cited here is accepted. ADR-0001 (S16) is accepted for v0.1 as it stands, as its status line says; the owner had answered yes to the RFC's Owner decision 9. ADR-0012, which S14 and S15 cite, is accepted answer by answer: W1 in pull request #71; W2 and W4 in pull request #75, merged as `84e305b`, which applied W2's text to spec §6.3 and by W4 amended ADR-0011 X3; W3 is "not an answer", with no status (ADR-0012 l.3–5). ADR-0014's Y1 (S1) is accepted since pull request #111, ADR-0016's V1 (S2) since #116, ADR-0015's option A (S14) since #118 and ADR-0017's U1 (S14, S15) since #119.

| # | Where | What it assumes | Axis |
| --- | --- | --- | --- |
| S1 | spec §5.2 l.252–256, l.260–265; ADR-0005 T1 (l.51), as ADR-0014 Y1 amends it | A trap is defined by its mechanism: one `rt_sigprocmask` blocking SIGPIPE and SIGXFSZ, `write` to descriptor 2, `exit_group(70)`. Its limits are stated in the system's terms too: `RLIMIT_FSIZE`, a signal that is not blocked, a filter on system calls | OS |
| S2 | spec §5.2 l.259; spec §6.3 l.404 (ADR-0010 C13), l.405–406 (ADR-0016 V1) | "closed, or a pipe whose reader has gone": POSIX descriptors and SIGPIPE. V1: running out of open files, at `RLIMIT_NOFILE` or by `ENFILE` | OS, HOST |
| S3 | spec §5.3 l.274–276; ADR-0005 T4 (l.67) | Exit through `exit_group`, and "the kernel keeps the low 8 bits". Windows keeps 32 bits†, and a browser has no exit status | OS |
| S4 | spec §5.4 l.279–282; ADR-0005 T5 (l.68) | Stack exhaustion described for Linux (undefined, so not binding) | OS |
| S5 | spec §6.1 l.301, l.305–308 (O1, O2); ADR-0010 C11 | Atomic `rename` over the output in its directory, and `sync_all` before it | HOST |
| S6 | spec §6.1 l.302 (O3); ADR-0010 C15 | The output is "created executable, subject to the process umask": POSIX mode bits. A PE file has none† | HOST, FMT |
| S7 | spec §6.1 l.303 (C8); ADR-0010 C17 | File identity is device and inode | HOST |
| S8 | spec §6.1 l.304 (C9); ADR-0010 C18 | FIFOs, sockets, devices, symbolic links, `stat`/`lstat` | HOST |
| S9 | spec §6.2 l.332–335; ADR-0006 amendment l.74 | "On Linux, the only target of this version, a path is a sequence of bytes". The ADR says another target needs its own sentence | HOST |
| S10 | spec §6.1 l.293 (C1) | `-o` is the only option, so a target cannot be named on the command line | (target implicit) |
| S11 | whole specification | It never names the CPU or the format of what `build` writes. It names Linux at l.281 (S4) and l.332 (S9). Elsewhere it points to Linux by names that POSIX does not have†, such as `rt_sigprocmask` (l.254, S1) and `exit_group` (l.256, S1; l.275, S3) for the program, and, in W2's text (S15), `O_PATH` (l.408), `LD_PRELOAD` (l.409) and `/proc/self/fd/2` (l.410) for the compiler. Y1's text also speaks of the out-of-memory killer (l.264) and of a filter on system calls (l.265). V1's `RLIMIT_NOFILE` and `ENFILE` (l.405, S2) are POSIX's†. x86-64 and ELF are fixed by `compiler.md` and by ADR-0001 | gap |
| S12 | spec §6.3 l.418–419 (Z4); ADR-0009 l.15–19, l.117 | Every program that passes the four phases must be encodable. The bound of 63.5 bytes of code per byte of source was proven for x86-64's 32-bit fields only | CPU |
| S13 | ADR-0008 l.18–27 | The nesting limit's stack margin was measured on an x86-64 host with a 2 MiB thread default | HOST |
| S14 | ADR-0011 X3, as ADR-0012 W4 and ADR-0017 U1 amend it; X4 | SIGXFSZ is ignored by the command only on Linux x86-64, and W4's start (S15) is compiled only there; elsewhere the function does nothing and the start does not exist. The official command, linked statically (ADR-0015, option A), also has an entry point of its own (ADR-0017): x86-64 assembly for a static-pie ELF executable on Linux, compiled only there | HOST |
| S15 | ADR-0012 (W1–W4; "Where `/dev/null` cannot be opened", l.176); spec §6.3 l.408–414 (W2); ADR-0017 ("The entry's safety argument", its own S1 to S9, l.308–316) | Descriptors 0–2, `/dev/null`, and the Rust runtime's behaviour before `main` on Unix. W2's text in spec §6.3 also names a descriptor open only to name a file (`O_PATH`), paths such as `/dev/stdin`, `/dev/fd/1` and `/proc/self/fd/2`, a library named by `LD_PRELOAD`, and the C library the compiler's executable is linked with, its dynamic loader included. W4's start runs before the Rust runtime's, called by the C library from `.init_array`, on Linux x86-64 only (S14). The official command's entry point runs before the C library's start and rests on Linux x86-64's kernel, as ADR-0017's own S1 to S9 say: no loader before it; the words the kernel puts on the stack, the auxiliary vector with `AT_SECURE` among them; one thread, no signal handler and nothing relocated; and the registers a system call keeps | HOST |
| S16 | ADR-0001 l.3 | Direct x86-64 and ELF output on Linux, with no external tool | CPU, FMT, OS |
| S17 | ADR-0005 l.35 | "No libc and no external runtime in the generated program." Written for v0.1's one target; every OS layer but Linux's goes through the platform's system library (section 5), so the first target on another OS needs it amended, as the owner chose (the RFC, Owner decision 7(b)) | OS |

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
| F1 | `compiler/diagnostics/mod.rs` l.198–204 | `escape_path` escapes `as_encoded_bytes()`. On Linux these are the path's bytes. On Windows they would be WTF-8†, and spec §6.2's read-back rule would not give back the operating system's path | HOST |
| F2 | `compiler/parser/mod.rs` l.49–55 | The stack cost per nesting level was measured on x86-64 (S13) | HOST |
| I1 | `compiler/ir/mod.rs` l.27–28 | "A value is 64 bits wide", a `Bool` 0 or 1: a portable representation fixed in the shared IR, listed because a Wasm backend may prefer `i32` for `Bool` | none |

The lexer, the AST, the checker, `types`, lowering (`compiler/ir/lower/`), the verifier and the initialisation check have no target assumption. Searched by name for OS, CPU, format and ABI words, and read.

### 1d. Code generator (`compiler/codegen/x86_64/`)

| # | Where | What it assumes | Axis |
| --- | --- | --- | --- |
| C1 | `compiler/lib.rs` l.3–4, l.19–20; `codegen/mod.rs` l.1 | "the bytes of a Linux x86-64 executable": there is no layer between the CPU and the OS | all |
| C2 | `x86_64/mod.rs` l.16–18; `generate/runtime.rs` l.36–47 | The start code (`and rsp, -16`, call of `main`, `exit_group` through `syscall`) is emitted by the CPU backend | OS in CPU |
| C3 | `generate/runtime.rs` l.8–11 | Linux x86-64 system call numbers 1, 14, 231 | OS |
| C4 | `generate/runtime.rs` l.13–25 | `SIG_BLOCK` 0, an 8-byte kernel signal set, SIGPIPE (13) and SIGXFSZ (25) as bits 12 and 24 | OS |
| C5 | `generate/runtime.rs` l.27–32 | Descriptor 2, status 70 and the two messages. These are language constants of spec §5.2, kept in the CPU backend | wrong layer |
| C6 | `generate/runtime.rs` l.60–92; `x86_64/mod.rs` l.265–268 | The Linux x86-64 system-call convention: number in RAX, arguments in RDI, RSI, RDX, R10; RCX and R11 clobbered | OS × CPU |
| C7 | `x86_64/mod.rs` l.24–27; `generate/runtime.rs` l.101–110 | The messages and the signal set are placed among the instructions, in the one read-and-execute segment. The CPU backend decides the section layout | FMT |
| C8 | `x86_64/mod.rs` l.35–47; `frame.rs` l.20–25; `generate/function.rs` l.182–208 | System V AMD64 for calls from Vertex to Vertex: argument registers, stack arguments at RBP+16, which registers are preserved | ABI |
| C9 | `frame.rs` l.16–18; `generate/mod.rs` l.35–50 | Frame and code limits from 32-bit fields. Correctly placed in the CPU backend; listed for S12 | CPU |
| C10 | `generate/mod.rs` l.20–33 | `Code` is one buffer, an entry offset and function offsets: no sections, symbols, relocations or frame descriptions | FMT boundary |
| C11 | `generate/function.rs` l.35–39; `frame.rs` l.16–18 | `sub rsp, <frame>` for frames up to 2,147,483,632 bytes with no stack probe. Windows needs probes past one page†. On any OS, a frame larger than the guard region can step past it (stack clash†) | OS |
| C12 | `x86_64/mod.rs` l.391 | A test compiled only where the host's pointers are 64 bits (`cfg(target_pointer_width = "64")`): a gate on the compiler's tests, not on its output | HOST |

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
| E10 | l.9, l.230–236; `end_to_end/mod.rs` l.14–15, l.33–34 | Execution tests are compiled only on Unix and ignored, with a reason, off Linux x86-64 | EVID |

### 1f. Command (`tools/cli/`)

| # | Where | What it assumes | Axis |
| --- | --- | --- | --- |
| K1 | `src/pipeline.rs` l.10, l.85–90 | `build` calls `codegen::elf::executable` and takes no target | target implicit |
| K2 | `src/main.rs` l.7; `xfsz/src/lib.rs` | SIGXFSZ is 25 and ignored, on Linux x86-64 only; the start is compiled only there, and the entry point only there and in the static build (S14, S15). Where `/dev/null` cannot be opened, the start and the entry point fill a descriptor with one from `epoll_create1`, a call that POSIX does not have† | HOST |
| K3 | `src/arguments.rs` l.19, l.53, l.73, l.83 | `OsStrExt::as_bytes`, which is Unix-only: the command does not compile on a non-Unix host | HOST |
| K4 | `src/source.rs` l.19, l.26–41 | Device and inode through `MetadataExt` (S7) | HOST |
| K5 | `src/output.rs` l.53, l.146–158, l.177–184 | `FileTypeExt`, `mode(0o777)`, FIFO, socket, device (S6, S8) | HOST |
| K6 | `src/output.rs` l.82–84 | `sync_all`, then `rename` over the output (S5) | HOST |
| K7 | `src/report.rs` l.10, l.22, l.106 | `AsFd`, descriptor 1 duplicated, `EBADF` reported as success by the standard library | HOST |
| K8 | `src/lib.rs` l.69–73, l.110–115 | A 16 MiB worker stack. The API is portable; the size comes from x86-64 measurements | HOST |
| K9 | `tests/common/mod.rs` l.15–17, l.299 | Unix sockets, `ExitStatusExt`, `/bin/sh`. All 25 test files of the command compile this module | HOST, EVID |
| K10 | `tests/file_size_limit.rs` l.59, l.555; `tests/same_file.rs` l.109; `tests/not_regular.rs` l.163, l.240; `src/output/tests.rs` l.209 | Linux's `/proc` (`/proc/thread-self/status`, `/proc/<pid>/status`, `/proc/self/fd/<n>`): these tests run on Linux only, not on any Unix as K9 alone would suggest. So do the tests of the start and of the entry point, by `O_PATH` (the four `tests/start_*.rs`), by `unshare -r -m`, which makes a user and mount namespace (`tests/start_namespace.rs`, `tests/start_mutation_cases.rs`, `tests/secure_execution.rs`), and by `setcap` (the last) | HOST, EVID |

### 1g. Continuous integration and the orchestration scripts

| # | Where | What it assumes | Axis |
| --- | --- | --- | --- |
| H1 | `.github/workflows/ci.yml` l.37, l.99 | `ubuntu-24.04` runners only. Their x86-64 architecture is from GitHub's labelling†. The job also lifts Ubuntu's restriction on user namespaces and finds `setcap` (l.55–77), for K10's tests | EVID |
| H2 | `orchestration/capped` l.32–33, l.36–37, l.40 | `timeout --kill-after`, from GNU coreutils (l.36, l.40), and `systemd-run` when present (l.32–33, l.37); macOS ships neither by default† | HOST |
| H3 | `orchestration/release-build.sh` l.53, l.55, l.119, l.168 | The official command is built for `x86_64-unknown-linux-gnu` alone: entered by the linker's `-e`, linked with the static archive of the GNU C Library (`libc.a`), and checked with `readelf` from GNU binutils | HOST |

### Count by component

| Component | Assumptions | Of which HOST only |
| --- | --- | --- |
| Specification and decisions | 17 (S1–S17), one a gap (S11) | 7 (S5, S7–S9, S13–S15); S2 and S6 in part |
| Architecture and project documents | 5 | 0 |
| Front end | 2 | 2 |
| IR and lowering | 0 (one note, I1) | 0 |
| Code generator | 12 | 1 (C12) |
| ELF writer | 10 | 0 |
| Command | 10 | 9 (K2–K10; K1 is the missing target) |
| CI and orchestration scripts | 3 | 2 (H2, H3) |
| Total | 59 | 21 |

### Already portable, and worth keeping

- The IR defines traps as meaning, not mechanism (`ir/mod.rs` l.43–47), and leaves each backend to check its own encoding limits (l.65–67).
- ADR-0005 requires the same behaviour on the later Wasm backend (l.34), and chose `i64 minimum % -1 = 0` to match it (l.74). Section 4's exceptions need l.34 amended, which is owed (the RFC, "Specification text needed later").
- The generated code holds no absolute address. Calls and jumps are rel32, and data is reached by RIP-relative `lea` (`instructions.rs` l.122; `runtime.rs` l.74, l.81, l.96). `Code` can be "placed at any address" (`generate/mod.rs` l.20), so a position-independent executable needs no relocation for v0.1's code.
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

**B0. Target.** A `Target` value is chosen by the command and passed down explicitly. It is never read from the host: no `cfg!(target_os)` or `cfg!(target_arch)` in the compiler library decides anything about output. It holds the CPU and its feature baseline, the ABI, the OS with its minimum version and, where the platform has one, the SDK version, the format, the environment (device, simulator, browser, WASI) and the output kind. From these follow its facts: pointer width, byte order, page and segment alignment, stack alignment, and whether each stack has a guard region, with a lower bound on its size, which is what a probe's interval needs. On Linux the stack's size is not a target fact but a run-time limit (`RLIMIT_STACK`†; spec §5.4 l.281, "a finite stack limit"); where a format records it (PE's stack reserve, Mach-O's `LC_MAIN`†), it is the target's, and the writer records it. The OS layer reads the minimum version to choose what it may import (Android's API level decides which bionic symbols exist†), and the format writer records it where the format has a field (Mach-O's build-version command carries minimum OS and SDK†). The list of targets is closed. An unknown name is refused, never guessed (section 3).

**B1. Front end to IR.** *Crosses:* the checked program. A target fact crosses only when the language has a construct whose meaning depends on one (v0.1 has none), and then as an explicit value, not a global. *Never:* the OS, the CPU or the host. Diagnostics do not depend on the target, except a diagnostic that a capability is missing, which names the target (section 4). So `check` takes the target as `build` does, with the same default, and spec O7 (the same diagnostics and status 1 from both) holds for each target; the kind of that diagnostic joins spec §6.2's closed list (O8). Both are specification text for the change that adds the option (the RFC).

**B2. Verified IR to every backend.** *Crosses:* functions, blocks, slots, typed values and operations with portable meaning, traps as meaning, and, later, named runtime operations with portable meaning (exit, trap, allocation and so on). Runtime routines may themselves be IR; what they ask of the platform is a platform-call operation of B4. *Never:* registers, system calls, signals, descriptors, addresses, sections, calling conventions or page sizes. "Addresses" here means addresses as numbers: a fixed or computed numeric address, a load address, or an integer turned into a pointer or back. Typed pointers, whose type names the target's pointer width, and loads and stores through them are not excluded; VTX-012's step 4 adds them to the IR under its ownership rule. An IR construct whose meaning differs by target is an IR defect, unless its type names the target fact it depends on.

**B3. ABI layer to CPU backend.** *Crosses:* a calling-convention description. It gives where each argument and result goes, by class; stack alignment at a call; the size and alignment of a stack-argument slot; the callee-saved, caller-saved and reserved registers; the red zone; whether a frame pointer is required; shadow space; and, for the foreign-function interface, the size and alignment of C's scalar types. *Never:* encodings, system calls or file-format fields. There are two conventions: the *Vertex internal convention*, between Vertex functions, and the *platform C convention*, at a foreign call and an exported library function. The process's entry is neither: it is B4's. The first is the second applied to the signature as VTX-012's RFC-0002 ("ABI") lowers it: an aggregate argument in every mode, and an `inout` argument of any type, passed by address, an aggregate result through a hidden address. So the two are equal on every target until VTX-012 or VTX-013 accepts a reason to differ (stack maps, tail calls, actor suspension). At a foreign call or an exported function, an aggregate crosses only as a type declared C-compatible, with the C layout; the FFI task defines which types those are.

**B4. OS layer to CPU backend.** *Crosses:* for each runtime operation, a *platform call*. On Linux this is `Syscall { number, arguments }`. On every other OS it is `Import { library, symbol, arguments }`. The CPU backend encodes the mechanism: the `syscall` instruction with its (CPU, OS) register convention, or a call through an import slot. B4 also carries how thread-local storage is reached (an `fs`-relative access on Linux x86-64, the TEB on Windows, Apple's thread-local descriptors†; needed from VTX-013's threads on), the constant data the routines need, and the loader's *entry contract*: the raw state in which the loader starts the program, with what alignment holds there, where the arguments and environment are, and the guard region. That state is not a C call: on Linux x86-64 there is no return address and the stack pointer points at `argc`†, while Windows, and Apple's `LC_MAIN`, call the entry as a C function†. The *entry adapter*, today's start code (`runtime.rs` l.36–47), is the OS layer's: from that state it establishes the internal convention (B3), calls `main` by it and passes the result to exit. For each implemented target it is tested apart from the C-convention tests: the alignment at `main`'s entry (as `generate_checking_alignment` checks today), the initial stack and arguments as the loader gives them once a program reads them, and `main`'s result reaching the exit status. *Never:* instruction bytes, or observable meaning such as status 70, which stays in the specification (C5 moves to a portable runtime description). The OS is not the kernel: Android runs on Linux but is its own OS layer (bionic, the NDK's public libraries†).

**B5. CPU backend to format writer.** *Crosses:* object code. That is sections by kind (text, read-only data, and later data, zero-filled, thread-local and runtime metadata); symbols (local or global, function or data, size); relocations of neutral kinds (PC-relative 32, absolute 64, AArch64 call and branch 26, page 21 and low 12†, import slot, and from VTX-013's threads on, offsets from the thread pointer†), each kind with its range; the entry symbol; the imports wanted; per function, a frame description (canonical frame address rules, saved registers, end of prologue); and line rows from the lowering's `SourceMap`. *Never:* file offsets, virtual addresses, header fields, page size, OS ABI flags or signatures. The CPU backend resolves branches inside one function itself, including relaxing one out of range (AArch64 conditional branches reach ±1 MiB and calls ±128 MiB†, and Z4 requires every valid program to build); every branch or call that leaves its function is a relocation, even within one section: every call, and every jump to code outside the function, such as each division guard's conditional jump to a shared trap entry (`x86_64/generate/function.rs` l.146, l.173). Where a conditional branch reaches less far than an unconditional one, the backend emits a conditional branch that leaves its function as the inverse condition around an unconditional branch, so every relocation that leaves a function has a call's or an unconditional branch's range (AArch64's `B` reaches ±128 MiB, as a call does†). On x86-64 a conditional jump, a jump and a call all have a 32-bit displacement (`x86_64/mod.rs` l.274–292), so the conditional jump is kept, as today's bytes have it. So what the writer inserts after a function moves later functions whole and breaks no branch the backend resolved, while sections stay one per kind, as R4 keeps today's one text section; a section per function would also work, at the cost of a section and its symbols for each function. The writer resolves every other relocation and lays out the thread-local segment (ELF's `PT_TLS`, PE's TLS directory, Mach-O's thread-local sections†). It alone knows the final layout, so it checks each relocation against its kind's range and never truncates one. A relocation that does not fit is answered as the CPU backend states for its kind: by a proven bound that excludes it; by a veneer, a stub whose code the backend supplies, reaching its target by a relocation a bound covers; or by a longer form the backend supplies. On x86-64 the bound is ADR-0009's, which its tests hold to 64 bytes of code per byte of source plus 512 (`bound.rs` l.23, l.31): at the 16 MiB limit, at most 2^30 + 512 bytes, so a PC-relative 32-bit field (±2 GiB) cannot overflow while code and data together stay under 2 GiB, which each step's proof made again must show. That bound takes one file to be the whole program (ADR-0009 l.123); modules, which split a program over files, reopen it (l.133). *Veneers:* one per function and target, placed at the end of the function the call or branch leaves, after those already there, so code a later pass adds never comes between a call or branch and its veneer. Each such relocation then needs at most one, every pass but the last adds at least one, and layout ends; this needs each function with its veneers inside the range of every relocation that leaves it, a call's or an unconditional branch's once conditional branches are inverted as above (AArch64: 128 MiB†), which the AArch64 task proves by a bound or meets by islands inside a longer function, as its branch relaxation must, and until then such a function ends the build with status 3. So Z4 holds wherever those bounds are shown: no program the four phases accept is refused for a relocation, and one that still does not fit is a compiler defect, status 3. Each kind not excluded by a bound is tested at each end of its range and just past it, with the executable differential tests; on AArch64 also, from object code made by hand, a veneer that, placed in one pass, takes a later call of the same function out of range in the next, and a call, and a division guard's branch to a trap entry, across another function's veneers, each landing on its target because the writer resolves it. *Relocations that depend on the load address* (absolute 64 in a position-independent file) are not the writer's: where the platform has a loader (dyld, the Windows loader, bionic's linker†) it applies them, and its read-only-after-relocation protection follows (on ELF, RELRO†); on Linux, whose kernel applies none to a static executable†, the backend emits none: data that names code or data, such as a layout descriptor naming a destructor (VTX-012's step 4), holds its offset from itself, and the IR reaches it only by a typed operation, "the code or data reference this descriptor names", which the CPU backend lowers to a load and an add, so no pointer is made from an integer (B2).

**B6. Format writer to command.** *Crosses:* the artifact's bytes and kind (executable, shared library, static library or object), and what the platform still requires (a signature, a package). The writer touches no file. *Never:* the command edits no bytes, and the writer neither signs nor packages. A required signature or package is made by the platform's tool and never left out. Code in this repository never makes one, as the owner answered (the RFC, Owner decision 12), since `AGENTS.md` forbids custom production cryptography.

**B7. Wasm backend.** It consumes B2 directly, beside the CPU backends, not through B5. *Never:* machine registers, system calls, a platform ABI table (B3) or object code (B5). Its host interface plays the part of B4: WASI imports, or a Vertex host bridge in a browser. Browser, WASI and native are different OS layers with different capability tables. The IR stays a control-flow graph that the Wasm backend restructures. Lowering makes only reducible graphs today (`if`, `while`); whether the verifier should require it is the Wasm task's question.

## 3. Target names and selection

- A target name spells CPU, vendor or OS, and environment in the familiar order (`x86_64-linux`, `aarch64-linux`, `aarch64-apple-ios`, `aarch64-apple-ios-sim`, `x86_64-windows`, `wasm32-wasip1`). The illustrative names in issue #84 are not accepted syntax. The final spelling is decided with the specification change that adds the option (RFC, open question 4).
- A simulator is a separate target. Its Mach-O build-version platform differs from the device's†, and its evidence counts only for itself. An Android emulator is not a target: it runs a system image of one Android ABI (arm64-v8a or x86_64†), and its runs count for the target of that ABI under the execution mode the record names: native when an arm64 image runs on ARM64 hardware under a hypervisor (Owner decision 10), emulated when its instructions are translated (the RFC, "Tiers").
- The default is a constant, `x86_64-linux`, so that `vertex build a.vtx -o a` keeps its v0.1 meaning on every host. The host never chooses.
- The output depends only on the source, the compiler's revision, the target and the options: never on the host, its environment, the clock or the source's path (debug data that records paths will need a remapping rule).

## 4. Portable observable semantics

1. A program behaves the same on every supported target: its results, traps, exit status and the bytes it writes. The exceptions are a closed list of target-dependent behaviours, each named in the specification: the stack depth at which exhaustion happens, memory and resource limits, the capabilities a target lacks, and the C layout of a type declared C-compatible (item 3). ADR-0005 l.34 asks for the same behaviour on the Wasm backend with no exception. Amending it to this list is owed, each part by a reviewed change of its own: for a capability, with the first target that lacks one; for memory and the stack, with v0.2's step 4, as VTX-012's RFC-0002 lists it; for the C layout, with the FFI task's RFC, which defines C-compatible types (the RFC, "Specification text needed later"); until then ADR-0005 stands as it is. How stack exhaustion ends is stated by the table the RFC shares with VTX-012's RFC-0003.
2. A capability a target lacks is refused at compile time when the program uses it, naming the target, or, where that cannot be known, is an explicit runtime error. It is never emulated in silence. Which of the two applies is VTX-013's decision.
3. Language types have the same range and meaning everywhere: `i64` holds 64-bit values on `wasm32` too. Their size, alignment and layout in memory are the compiler's, per target, and not observable (VTX-012's RFC-0002, A6), except for a type declared C-compatible at an FFI or library boundary, which has the target's C layout. A type whose range is a target fact (a pointer, say) would be a distinct named type; v0.2 has none, since lengths and indices are `i64`.
4. Every candidate target is little-endian†. Big-endian targets are declined until there is demand, so a byte-level view the language later offers is little-endian.
5. Mechanism is not semantics. The specification states the observable behaviour. When a second target is proposed, today's text of T1 and T4 (S1, S3) becomes a Linux annex, word for word. Proposed, and left to the RFC's open question 1: an exit status is the result modulo 256 on every target that has process statuses (Windows: the code would mask it before `ExitProcess`†). Until that is decided, item 1 covers the exit status only where a status has 8 bits.

## 5. What each layer owes for a target

**Every backend, CPU or Wasm.** A proven bound on code size per byte of source and on frame size, as ADR-0009 gives for x86-64 (Z4). No frame steps past the stack's end. On a target with a guard region: probes (C11) at intervals no larger than B0's lower bound on it, before the first target that needs them, and on every such target before a heap exists, which is v0.2's step 3, before its heap step (VTX-012's RFC-0003); a frame whose size is known only at run time (shared generic code, VTX-012's RFC-0002 G5) is probed by a loop over that size. On a target without one, such as WebAssembly's stack kept in linear memory†: at each function's entry, before the stack pointer moves, a comparison of the stack pointer less the frame and the outgoing arguments with the stack's limit, whose failure ends the program without writing below it, before a heap exists there too. Making either end a reported trap is stack-overflow detection, VTX-013's (ADR-0005 l.81).

**CPU backend.** Branch relaxation where its ranges are short, and B5's answer for each relocation kind. A CPU feature baseline that is named in the target and never detected on the host. A frame description for each function.

**ABI layer.** One convention table for each of System V AMD64, Win64, AAPCS64 (Linux, and Android with its reserved x18†), Apple ARM64 (stack arguments packed, variadic arguments on the stack, x18 reserved, a frame-pointer chain required†) and Windows ARM64. Thunks that normalise at a C boundary. For example, Vertex reads a `Bool` as all 64 bits (`x86_64/mod.rs` l.31–32), while a C caller defines only the low 8 bits of a `bool` argument†. So an exported function taking a `Bool` needs a thunk.

**OS layer.** The v0.1 runtime needs four operations: start (B4's entry adapter: call `main`, then exit with its result), exit (status), write to standard error (best effort, one attempt) and a trap prelude (what keeps a broken standard error, or a limit on file size that applies to it, from changing the status). The mechanism for each:

| OS layer | Mechanism† | Note |
| --- | --- | --- |
| Linux | system calls, as today | The kernel's system-call interface is stable |
| Android | bionic through the NDK | A seccomp filter limits apps' system calls† |
| macOS, iOS | libSystem imports | System calls are not a stable interface on Apple platforms† |
| Windows | kernel32 imports (`GetStdHandle`, `WriteFile`, `ExitProcess`) | No signals: a broken pipe is an error code† |
| FreeBSD | libc imports | libc is the supported interface† |
| WASI | `fd_write`, `proc_exit` imports | |
| Browser | the Vertex host bridge | No process status. The bridge reports the result |

ADR-0005 l.35 asks for "no libc and no external runtime in the generated program" (S17), and `PROJECT.md` l.8 for no mandatory external assembler, linker or LLVM for v0.1's output. Every layer above but Linux's imports the platform's system library, so the first target on another OS needs ADR-0005 l.35 amended, by the first row, with that target. The owner chose the amendment, and the extension of `PROJECT.md` l.8 to every target of v0.x (the RFC's Owner decision 7); each is made by a reviewed change of its own. A writer that emits import tables for the system library needs no assembler, linker or LLVM.

**Format writer.** One floor for every native target, Linux x86-64 included, which meets it today (E7, E8): no mapping both writable and executable, at load or later, and a non-executable stack. ELF states it by the flags of each `PT_LOAD` (never `PF_W` with `PF_X`) and a `PT_GNU_STACK` without `PF_X`; Mach-O by each segment's initial and maximum protections and a header without `MH_ALLOW_STACK_EXECUTION`†; PE/COFF by section characteristics (never `MEM_WRITE` with `MEM_EXECUTE`) and `NXCOMPAT` among the optional header's DLL characteristics†. The OS layer never asks for executable memory. On every target in a tier it is verified three ways: the artifact inspection reads every segment's and section's flags and the header fields that state the stack; the harness reads a running child's mappings where the OS shows them (`/proc/<pid>/maps` on Linux†, since a Vertex program reads no file) after the child's first allocation; and a writable-and-executable segment and an executable stack, made on purpose, each fail the inspection, as mutants. For Linux x86-64 these tests come with VTX-012's step 4, before its allocator is enabled. Only a decision accepted by the first row of the RFC skill, naming the target and the reason, makes an exception. Each format's further floor, below which output is never made:

| Format | Further floor for a new target | Debug and unwind |
| --- | --- | --- |
| ELF (Linux, Android, FreeBSD) | position-independent (`ET_DYN`), which Android requires†; segment alignment from the target's page size (E4); RELRO for what a loader relocates (B5) | DWARF `.eh_frame` and `.debug_line` |
| Mach-O (macOS, iOS) | position-independent; a code signature on ARM64, which the kernel requires†; the build-version platform (device or simulator) | compact unwind and DWARF† |
| PE/COFF (Windows) | `DYNAMICBASE`, `HIGHENTROPYVA`, `NXCOMPAT`†; stack probes | `.pdata`/`.xdata` for every non-leaf function†; CodeView/PDB |
| Wasm | validation by the engine | names section; DWARF for Wasm† |

Control-flow integrity marks (CET on x86-64, BTI and PAC on ARM64, Control Flow Guard on Windows†) are deferred to their own decision, then adopted for every target that has them. Moving Linux x86-64 itself from `ET_EXEC` to a position-independent executable changes its bytes: a separate ADR after v0.1, cheap because the code is already position-independent.

## 6. Host and target

The host assumptions (S5–S9, S13–S15, F1, F2, C12, K2–K10, H2, H3) limit where the compiler runs, not what it emits. The command builds only on Unix hosts (K3, K9) and its tests run only on Linux (K10); the official command is built only for Linux x86-64 (S14, H3); and `orchestration/capped` needs GNU `timeout` (H2). A macOS host (the RFC's Owner decision 8) or a second build host on another OS therefore needs those tests made portable or skipped by name first. A non-Unix host would need specification text for O3, C8, C9 and spec §6.2's paths, and is not proposed. Cross-compiling from Linux x86-64 needs nothing from the host except, for Apple targets, the platform's signing tool†, which needs a macOS host (the RFC's Owner decision 8).
