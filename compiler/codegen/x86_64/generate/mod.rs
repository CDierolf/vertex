//! Code generation: verified IR in, x86-64 machine code out (VTX-009).
//!
//! The code is straightforward on purpose ("no optimisation before
//! conformance"): every slot and every value of a function lives in its
//! own eight-byte cell below RBP ([`Frame`]), each instruction loads its
//! operands from their cells into RAX and RCX, computes, and stores the
//! result to its own cell. Nothing is kept in a register from one IR
//! instruction to the next, and no register but RAX, RCX, RDX, RSI, RDI and
//! R8 to R10, all caller-saved, is written. See the module documentation of
//! [`crate::codegen::x86_64`] for the layout of the whole program.

mod function;
mod runtime;

use super::frame::Frame;
use super::{EncodeError, Encoder, Label, Reg};
use crate::ir::{FunctionId, Program, Verified};
use std::fmt;

/// Machine code for a whole program, to be placed at any address.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Code {
    /// The bytes: the start code, the functions in the order of the
    /// program, the trap routines and their data.
    pub bytes: Vec<u8>,
    /// The offset in `bytes` of the start code, which is where a process
    /// begins. It calls the program's entry function and exits with what
    /// that returns.
    pub entry: usize,
    /// The offset in `bytes` of the first instruction of each function, by
    /// [`FunctionId`].
    pub functions: Vec<usize>,
}

/// A program that this encoding cannot express. Neither depends on what
/// the program means, only on how large it is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CodegenError {
    /// The function has more slots and values than a frame can hold: the
    /// frame would be larger than the largest multiple of 16 that a signed
    /// 32-bit displacement reaches, 2,147,483,632 bytes, which is
    /// 268,435,454 cells of eight bytes.
    FrameTooLarge {
        /// The function, which a source map can turn into a source range.
        function: FunctionId,
    },
    /// The code is so large that a jump or call does not reach its target
    /// with a signed 32-bit displacement.
    CodeTooLarge,
}

impl fmt::Display for CodegenError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::FrameTooLarge { function } => write!(
                formatter,
                "function {function} needs a stack frame larger than {} bytes",
                super::frame::LARGEST_FRAME
            ),
            Self::CodeTooLarge => {
                write!(formatter, "the code is too large for 32-bit relative jumps")
            }
        }
    }
}

impl std::error::Error for CodegenError {}

/// Generates the machine code of a verified program.
///
/// The result depends on nothing but the program: the same program gives
/// the same bytes. Nothing a verified program can hold makes this panic; a
/// panic names a promise of the verifier that was broken.
///
/// # Errors
/// [`CodegenError`] when the program is too large for the encoding.
pub fn generate(program: Verified<'_>) -> Result<Code, CodegenError> {
    Generator::new(program.program(), false)?.program()
}

/// As [`generate`], with `test rsp, 15` and a jump to a routine that
/// reports "vertex: test: stack misaligned at a call" and exits 70 before
/// every CALL. Nothing else changes: the stack is exactly as without the
/// check. For tests only.
#[cfg(test)]
pub(crate) fn generate_checking_alignment(program: Verified<'_>) -> Result<Code, CodegenError> {
    Generator::new(program.program(), true)?.program()
}

/// The entry points of the trap routines.
struct Traps {
    division_by_zero: Label,
    division_overflow: Label,
    /// Only when generating for the alignment tests.
    misaligned: Option<Label>,
}

/// The generation of one program.
struct Generator<'a> {
    program: &'a Program,
    encoder: Encoder,
    /// The label of each function, by [`FunctionId`].
    functions: Vec<Label>,
    /// The frame of each function, by [`FunctionId`].
    frames: Vec<Frame>,
    traps: Traps,
}

impl<'a> Generator<'a> {
    /// Lays out every frame first, so that the first function too large is
    /// reported before any code is made.
    fn new(program: &'a Program, check_alignment: bool) -> Result<Self, CodegenError> {
        let frames = program
            .functions
            .iter()
            .enumerate()
            .map(|(index, function)| {
                let counts = (function.slots.len(), function.value_count());
                Frame::new(function.parameter_count, counts.0, counts.1).ok_or(
                    CodegenError::FrameTooLarge {
                        function: FunctionId(index),
                    },
                )
            })
            .collect::<Result<Vec<_>, _>>()?;
        let mut encoder = Encoder::new();
        let functions = frames.iter().map(|_| encoder.label()).collect();
        let traps = Traps {
            division_by_zero: encoder.label(),
            division_overflow: encoder.label(),
            misaligned: check_alignment.then(|| encoder.label()),
        };
        Ok(Self {
            program,
            encoder,
            functions,
            frames,
            traps,
        })
    }

    fn program(mut self) -> Result<Code, CodegenError> {
        let entry = self.encoder.position();
        self.start();
        let mut offsets = Vec::with_capacity(self.program.functions.len());
        for (index, function) in self.program.functions.iter().enumerate() {
            offsets.push(self.encoder.position());
            self.function(FunctionId(index), function);
        }
        self.trap_routines();
        let bytes = self.encoder.finish().map_err(|error| match error {
            EncodeError::DisplacementOutOfRange => CodegenError::CodeTooLarge,
            other => own_label(other),
        })?;
        Ok(Code {
            bytes,
            entry,
            functions: offsets,
        })
    }

    /// The label of a function.
    fn function_label(&self, function: FunctionId) -> Label {
        *self
            .functions
            .get(function.0)
            .unwrap_or_else(|| panic!("verified IR calls only functions of the program"))
    }

    /// The frame of a function.
    fn frame(&self, function: FunctionId) -> Frame {
        *self
            .frames
            .get(function.0)
            .unwrap_or_else(|| panic!("verified IR calls only functions of the program"))
    }

    /// CALL, after the alignment check when there is one.
    fn call_label(&mut self, target: Label) {
        if let Some(misaligned) = self.traps.misaligned {
            self.encoder.test_immediate(Reg::Rsp, 15);
            labelled(self.encoder.jump_if(super::Condition::NotEqual, misaligned));
        }
        labelled(self.encoder.call(target));
    }
}

/// The encoder refuses a label only when another encoder made it or when
/// it is bound twice, and leaves one unbound only when it is never bound.
/// The generator makes every label on its own encoder and binds each once.
fn labelled(result: Result<(), EncodeError>) {
    if let Err(error) = result {
        own_label(error);
    }
}

fn own_label(error: EncodeError) -> ! {
    panic!("code generation makes each of its labels on one encoder and binds it once: {error:?}")
}
