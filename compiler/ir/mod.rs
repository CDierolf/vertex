//! Intermediate representation, lowering and the IR verifier.
//!
//! Owner: VTX-008. `docs/architecture/compiler.md`: "Initial IR", and the
//! second item of "Bootstrap implementation contract".
//!
//! Input: a checked program from [`semantic`](crate::semantic).
//! Output: verified IR, made of functions, basic blocks that each end in one
//! terminator, typed values and typed slots.
//!
//! A verification failure is a defect in the compiler, not in the program
//! being compiled. It is returned as an error of its own and never as a
//! diagnostic; the command-line tool turns it into exit status 3
//! (specification section 6.3).
//!
//! The IR is also the input of code generation (VTX-009), which has a
//! different owner.
