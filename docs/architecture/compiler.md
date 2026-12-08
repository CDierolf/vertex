# Compiler architecture (proposed)

Pipeline: source/spans -> token stream -> AST -> name resolution/type checking -> typed IR -> IR verification -> x86-64 encoding -> ELF emission. Future Wasm backend consumes typed IR. Keep diagnostics and source ranges attached through lowering. Rust bootstrap can be a workspace with compiler library and CLI; split crates only when interfaces justify it.

## Initial IR
Typed virtual values (i64, Bool); functions with parameter and return types; basic blocks; explicit local slots for mutable locals; constants, load/store, arithmetic, comparisons, calls; branch, conditional branch and return terminators. Lower short-circuit expressions to control flow. No implicit fallthrough. Start with stack slots instead of register allocation or SSA optimization; define IR format/version only as necessary.

Verifier: valid unique IDs, defined operands with correct types, legal control flow/targets, terminators, consistent signatures, definite initialization and return types. IR verification failures are compiler errors, not user-code diagnostics. Keep deterministic ordering and a textual debug dump. Define a simple interpreter or reference evaluator for differential tests in a later task.

## x86-64 and ELF
Use System V AMD64 integer calling convention, including stack alignment, caller/callee saved registers and stack arguments. Document Bool representation. Generate a separate _start stub invoking main and exiting via Linux syscall; no libc required for small programs. No PIE/ASLR claim for initial fixed-address ET_EXEC. Emit ELF64 little-endian x86-64 with correct loadable segments, permissions, alignment and entry address. Use checked arithmetic for file offsets and displacements; avoid writable+executable mappings. Implement label fixups for branches and relative calls. Validate unsupported encodings and out-of-range displacements.

Initial CLI: vertex build input.vtx -o output; vertex check input.vtx; optional --emit-ir. Compiler should exit nonzero on errors and print diagnostics to stderr. Tests must inspect ELF metadata and execute real generated programs on Linux x86-64; use explicit skip reporting on unsupported hosts.

Rust initially, no required LLVM/NASM/external linker in emitted native program pathway. Later platform targets and linked libraries need formal ABI/linking decisions. Self-host only after language expressiveness and test coverage support it.
