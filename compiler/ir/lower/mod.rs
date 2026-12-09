//! Lowering: from a checked program to IR.
//!
//! Owner: VTX-018. `docs/architecture/compiler.md`: "Initial IR", and the
//! second item of "Bootstrap implementation contract".
//!
//! Input: a checked program from [`semantic`](crate::semantic).
//! Output: a [`Program`](super::Program) that [`verify`](super::verify)
//! accepts.
