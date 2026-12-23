# ADR-0001 — Bootstrap compiler and native emission
Status: Accepted for v0.1 as it stands, by the owner's answer of 2026-12-17 in the coordinator's session, as the coordinator reports it (pull request #92, comment 7808329230; RFC-0004, Owner decision 9). It is in force when the pull request that sets this line merges. No other line of this record changed. Its direction for targets after v0.1 is RFC-0004's to carry, which is Proposed
Decision: Rust bootstrap, direct x86-64 encoding and ELF output on Linux, no mandatory external assembler/linker/LLVM for initial output. Later Wasm from shared typed IR. Eventual self-hosting.
Alternatives: NASM pipeline (simpler, extra tool dependency), LLVM (mature optimizations, larger dependency), hand-written assembly bootstrap (unnecessary startup cost).
Validation: inspect and execute emitted factorial executable, verify no dynamic interpreter or dependency, check machine-code encodings and run conformance tests.
Consequences: own fixups, ABI and layout correctness; focus on small instruction subset. Use audited libraries for production cryptography and drivers when justified.
