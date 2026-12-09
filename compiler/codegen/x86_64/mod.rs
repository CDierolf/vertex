//! x86-64: the instruction encoder, and code generation from IR.
//!
//! Owners: VTX-005 for the encoder, VTX-009 for code generation.
//! `docs/architecture/compiler.md`: "x86-64 and ELF", and the first and third
//! items of "Bootstrap implementation contract".
//!
//! Encoder: writes instruction bytes into a buffer, binds labels to byte
//! offsets and resolves `rel32` fixups. It rejects a missing label, a label
//! bound twice and a displacement that does not fit.
//!
//! Code generation: takes verified [IR](crate::ir) and produces the machine
//! code of every function, the entry code that calls `main` and exits
//! (specification section 5.3) and the trap routine (section 5.2).
