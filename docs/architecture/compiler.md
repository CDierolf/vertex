# Compiler architecture (VTX-002 implementation contract)

Pipeline: source/spans -> token stream -> AST -> name resolution/type checking -> typed IR -> IR verification -> x86-64 encoding -> ELF emission. Future Wasm backend consumes typed IR. Keep diagnostics and source ranges attached through lowering. Rust bootstrap can be a workspace with compiler library and CLI; split crates only when interfaces justify it.

## Initial IR
Typed virtual values (i64, Bool); functions with parameter and return types; basic blocks; explicit local slots for mutable locals; constants, load/store, arithmetic, comparisons, calls; branch, conditional branch and return terminators. Lower short-circuit expressions to control flow. No implicit fallthrough. Start with stack slots instead of register allocation or SSA optimization; define IR format/version only as necessary.

Verifier: valid unique IDs, defined operands with correct types, legal control flow/targets, terminators, consistent signatures, definite initialization and return types. IR verification failures are compiler errors, not user-code diagnostics. Keep deterministic ordering and a textual debug dump. Define a simple interpreter or reference evaluator for differential tests in a later task.

## x86-64 and ELF
Use System V AMD64 integer calling convention, including stack alignment, caller/callee saved registers and stack arguments. Document Bool representation. Generate a separate _start stub invoking main and exiting via Linux syscall; no libc required for small programs. No PIE/ASLR claim for initial fixed-address ET_EXEC. Emit ELF64 little-endian x86-64 with correct loadable segments, permissions, alignment and entry address. Use checked arithmetic for file offsets and displacements; avoid writable+executable mappings. Implement label fixups for branches and relative calls. Validate unsupported encodings and out-of-range displacements.

Initial CLI: vertex build input.vtx -o output; vertex check input.vtx; optional --emit-ir. Compiler should exit nonzero on errors and print diagnostics to stderr. Tests must inspect ELF metadata and execute real generated programs on Linux x86-64; use explicit skip reporting on unsupported hosts.

Rust initially, no required LLVM/NASM/external linker in emitted native program pathway. Later platform targets and linked libraries need formal ABI/linking decisions. Self-host only after language expressiveness and test coverage support it.

## Bootstrap implementation contract

- Values occupy eight-byte slots; Bool is canonical 0 or 1. Use RBP-relative negative offsets, checked signed 32-bit displacements, and a frame rounded to 16 bytes. Preserve RBP; use caller-saved scratch registers only. Arguments 1–6 use RDI, RSI, RDX, RCX, R8, R9; remaining arguments occupy eight-byte stack slots in order, with padding above the final argument. RSP is 16-byte aligned immediately before CALL. Return in RAX. Callee copies incoming parameters to local slots. No red zone.
- IR values have function-local unique IDs and definitions dominating uses; block IDs are unique; each block ends in exactly one terminator. Use explicit typed slots for joins and mutable bindings; no phi nodes initially. Verify definite slot initialization by intersection of reachable predecessor states; verify types and signatures even in unreachable blocks. Conditional branches consume Bool. Short circuit lowers to branches and a join slot. Arithmetic follows accepted ADR-0005, including guarded signed division and remainder.
- Encoder emits bytes into a Vec<u8>; labels bind once to byte offsets. rel32 fixups use target minus end of displacement field, checked before narrowing. Reject missing/duplicate labels and overflow. Use explicit little-endian writes, not host struct serialization.
- ELF64 ET_EXEC, EM_X86_64, base 0x400000, page alignment 4096. One read/execute PT_LOAD containing headers and code, no writable segment needed for bootstrap. PT_GNU_STACK is read/write and non-executable. Entry points at _start inside executable segment. No section table required. Check all offset/address arithmetic and entry bounds. _start aligns RSP, calls main, moves RAX to RDI, sets RAX=231 and invokes syscall. No external linker.
- Implement ELF writer and encoder as pure Rust byte-producing modules; CLI owns filesystem operations. First executable smoke test returns 120 from a minimal main, then replace constant with compiled factorial. Test rel32 forward/backward, overflow, ELF header fields and native exit status. No optimization before conformance.
