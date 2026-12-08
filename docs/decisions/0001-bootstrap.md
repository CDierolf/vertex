# ADR-0001 — Bootstrap compiler and native emission
Status: Proposed (user direction reflected; formal approval pending)
Decision: Rust bootstrap, direct x86-64 encoding and ELF output on Linux, no mandatory external assembler/linker/LLVM for initial output. Later Wasm from shared typed IR. Eventual self-hosting.
Alternatives: NASM pipeline (simpler, extra tool dependency), LLVM (mature optimizations, larger dependency), hand-written assembly bootstrap (unnecessary startup cost).
Validation: inspect and execute emitted factorial executable, verify no dynamic interpreter or dependency, check machine-code encodings and run conformance tests.
Consequences: own fixups, ABI and layout correctness; focus on small instruction subset. Use audited libraries for production cryptography and drivers when justified.
