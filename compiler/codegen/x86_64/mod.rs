//! x86-64 machine code: an instruction encoder with relative label fixups
//! (VTX-005), and code generation from verified IR (VTX-009).
//!
//! The encoder owns its byte buffer. Labels are local to one encoder;
//! callers must not transfer labels between encoders. No assembler, linker,
//! filesystem access, or unsafe Rust is required.
//!
//! # Generated code
//!
//! [`generate`] turns a [`Verified`](crate::ir::Verified) program into
//! [`Code`], which [`crate::codegen::elf`] wraps in an executable. It
//! follows `docs/architecture/compiler.md` ("x86-64 and ELF" and
//! "Bootstrap implementation contract") and ADR-0005. In order, the code
//! holds:
//!
//! 1. **The start code**, where the process begins: `and rsp, -16`, a call
//!    of the program's entry function, and `exit_group` with what it
//!    returns, of which the kernel keeps the low 8 bits.
//! 2. **Each function**, in the order of the program: `push rbp`,
//!    `mov rbp, rsp`, `sub rsp, <frame>`, each parameter copied to its slot,
//!    then the blocks in their order, each ending in its own jump, branch or
//!    return. Nothing falls through from one block into the next, and blocks
//!    that nothing reaches are emitted like the others.
//! 3. **The trap routines** and, after them, the bytes only they read: the
//!    two messages and the signal set that holds SIGPIPE and SIGXFSZ. They
//!    lie in the one read and execute segment, so nothing in the program is
//!    writable but the stack.
//!
//! **Values.** A cell of eight bytes for each slot and each IR value, below
//! RBP: the slots first, then the values, at offsets computed from their
//! numbers. A `Bool` is 0 or 1 in its cell (IR documentation); a branch
//! takes any value other than 0 as true. The frame is all the cells,
//! rounded up to a multiple of 16, and at most 2,147,483,632 bytes.
//!
//! **Calls** follow the System V AMD64 integer convention: the first six
//! arguments in RDI, RSI, RDX, RCX, R8 and R9; the others pushed from the
//! last to the first, so that the seventh is at the lowest address, after
//! 8 bytes of padding when their number is odd; the result in RAX. The
//! caller takes the pushed bytes back after the call. RSP is a multiple of
//! 16 at every CALL: it is one after `and rsp, -16` and after every
//! prologue, and the pushed area is one too. No red zone is used: nothing
//! is stored below RSP.
//!
//! **Registers.** RBP is the frame pointer of every function and is saved
//! and restored by it. The generated code writes no other register that
//! System V asks a callee to preserve: only RAX, RCX, RDX, RSI, RDI and R8
//! to R10, besides RSP and RBP.
//!
//! **Division and remainder.** Before every `idiv`: a divisor of 0 jumps
//! to the trap of division by zero; a divisor of -1 with the least
//! dividend jumps to the trap of overflow for `/`; and a divisor of -1
//! gives 0 for `%` without dividing. `idiv` therefore never faults.

mod frame;
mod generate;
mod instructions;

#[cfg(test)]
pub(crate) use generate::generate_checking_alignment;
pub use generate::{Code, CodegenError, generate};

#[cfg(test)]
pub(crate) mod bound;
#[cfg(test)]
mod density;
#[cfg(test)]
mod golden;
#[cfg(test)]
mod limits;
#[cfg(test)]
mod measure;

/// A label allocated by an encoder.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Label(usize);

/// Encoding failure.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EncodeError {
    /// Label index is outside the encoder's allocated label table.
    UnknownLabel,
    /// Label already has a position.
    DuplicateLabel,
    /// A referenced label has not been bound.
    UnboundLabel,
    /// A relative displacement does not fit in a signed 32-bit field.
    DisplacementOutOfRange,
}

/// Integer registers, with their architectural encoding numbers.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum Reg {
    /// RAX.
    Rax = 0,
    /// RCX.
    Rcx = 1,
    /// RDX.
    Rdx = 2,
    /// RBX.
    Rbx = 3,
    /// RSP.
    Rsp = 4,
    /// RBP.
    Rbp = 5,
    /// RSI.
    Rsi = 6,
    /// RDI.
    Rdi = 7,
    /// R8.
    R8 = 8,
    /// R9.
    R9 = 9,
    /// R10.
    R10 = 10,
    /// R11.
    R11 = 11,
    /// R12.
    R12 = 12,
    /// R13.
    R13 = 13,
    /// R14.
    R14 = 14,
    /// R15.
    R15 = 15,
}

impl Reg {
    fn low(self) -> u8 {
        (self as u8) & 7
    }

    fn high(self) -> u8 {
        (self as u8) >> 3
    }
}

/// Conditions used by near conditional branches.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum Condition {
    /// Equal / zero.
    Equal = 4,
    /// Not equal / nonzero.
    NotEqual = 5,
    /// Signed less than.
    Less = 12,
    /// Signed greater than or equal.
    GreaterEqual = 13,
    /// Signed less than or equal.
    LessEqual = 14,
    /// Signed greater than.
    Greater = 15,
}

#[derive(Debug)]
struct Fixup {
    field: usize,
    target: Label,
}

/// A byte buffer with one-time label binding and deferred rel32 resolution.
#[derive(Debug, Default)]
pub struct Encoder {
    bytes: Vec<u8>,
    labels: Vec<Option<usize>>,
    fixups: Vec<Fixup>,
}

impl Encoder {
    /// Start with an empty buffer.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Current byte offset.
    #[must_use]
    pub fn position(&self) -> usize {
        self.bytes.len()
    }

    /// Allocate an unbound label.
    pub fn label(&mut self) -> Label {
        let label = Label(self.labels.len());
        self.labels.push(None);
        label
    }

    /// Bind a label to the current byte offset.
    ///
    /// # Errors
    /// Unknown labels and repeated bindings are rejected without mutation.
    pub fn bind(&mut self, label: Label) -> Result<(), EncodeError> {
        let position = self.position();
        let slot = self
            .labels
            .get_mut(label.0)
            .ok_or(EncodeError::UnknownLabel)?;
        if slot.is_some() {
            return Err(EncodeError::DuplicateLabel);
        }
        *slot = Some(position);
        Ok(())
    }

    /// Encode MOV r64, imm64 (no sign-extension or narrowing).
    pub fn mov_imm64(&mut self, dst: Reg, value: i64) {
        self.bytes.extend([0x48 | dst.high(), 0xb8 | dst.low()]);
        self.bytes.extend(value.to_le_bytes());
    }

    /// Encode MOV dst, src.
    pub fn mov(&mut self, dst: Reg, src: Reg) {
        self.reg_reg(0x89, dst, src);
    }

    /// Encode ADD dst, src.
    pub fn add(&mut self, dst: Reg, src: Reg) {
        self.reg_reg(0x01, dst, src);
    }

    /// Encode SUB dst, src.
    pub fn sub(&mut self, dst: Reg, src: Reg) {
        self.reg_reg(0x29, dst, src);
    }

    /// Encode CMP left, right.
    pub fn cmp(&mut self, left: Reg, right: Reg) {
        self.reg_reg(0x39, left, right);
    }

    fn reg_reg(&mut self, opcode: u8, dst: Reg, src: Reg) {
        let rex = 0x48 | (src.high() << 2) | dst.high();
        let modrm = 0xc0 | (src.low() << 3) | dst.low();
        self.bytes.extend([rex, opcode, modrm]);
    }

    /// Encode PUSH r64.
    pub fn push(&mut self, reg: Reg) {
        if reg.high() != 0 {
            self.bytes.push(0x41);
        }
        self.bytes.push(0x50 | reg.low());
    }

    /// Encode POP r64.
    pub fn pop(&mut self, reg: Reg) {
        if reg.high() != 0 {
            self.bytes.push(0x41);
        }
        self.bytes.push(0x58 | reg.low());
    }

    /// Encode AND RSP, -16 for bootstrap entry alignment.
    pub fn align_stack(&mut self) {
        self.bytes.extend([0x48, 0x83, 0xe4, 0xf0]);
    }

    /// Encode RET.
    pub fn ret(&mut self) {
        self.bytes.push(0xc3);
    }

    /// Encode SYSCALL.
    pub fn syscall(&mut self) {
        self.bytes.extend([0x0f, 0x05]);
    }

    /// Encode CALL rel32.
    ///
    /// # Errors
    /// Rejects an unknown target label.
    pub fn call(&mut self, target: Label) -> Result<(), EncodeError> {
        self.relative(&[0xe8], target)
    }

    /// Encode JMP rel32.
    ///
    /// # Errors
    /// Rejects an unknown target label.
    pub fn jump(&mut self, target: Label) -> Result<(), EncodeError> {
        self.relative(&[0xe9], target)
    }

    /// Encode Jcc rel32.
    ///
    /// # Errors
    /// Rejects an unknown target label.
    pub fn jump_if(&mut self, condition: Condition, target: Label) -> Result<(), EncodeError> {
        self.relative(&[0x0f, 0x80 | condition as u8], target)
    }

    fn relative(&mut self, opcode: &[u8], target: Label) -> Result<(), EncodeError> {
        if self.labels.get(target.0).is_none() {
            return Err(EncodeError::UnknownLabel);
        }
        self.bytes.extend_from_slice(opcode);
        let field = self.position();
        self.bytes.extend([0; 4]);
        self.fixups.push(Fixup { field, target });
        Ok(())
    }

    /// Resolve all fixups and return the finished buffer.
    ///
    /// # Errors
    /// Rejects unbound referenced labels or displacements outside i32.
    pub fn finish(mut self) -> Result<Vec<u8>, EncodeError> {
        for fixup in &self.fixups {
            let target = self.labels[fixup.target.0].ok_or(EncodeError::UnboundLabel)?;
            let end = fixup
                .field
                .checked_add(4)
                .ok_or(EncodeError::DisplacementOutOfRange)?;
            let displacement = relative_displacement(target, end)?;
            self.bytes[fixup.field..end].copy_from_slice(&displacement.to_le_bytes());
        }
        Ok(self.bytes)
    }
}

fn relative_displacement(target: usize, end: usize) -> Result<i32, EncodeError> {
    let convert = |n| i128::try_from(n).map_err(|_| EncodeError::DisplacementOutOfRange);
    let delta = convert(target)? - convert(end)?;
    i32::try_from(delta).map_err(|_| EncodeError::DisplacementOutOfRange)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn register_encodings_use_the_correct_rex_bits() {
        let mut e = Encoder::new();
        e.mov_imm64(Reg::R9, -1);
        e.mov(Reg::R8, Reg::R9);
        e.add(Reg::Rax, Reg::R10);
        e.sub(Reg::R11, Reg::Rdx);
        e.cmp(Reg::R9, Reg::R8);
        e.push(Reg::R15);
        e.pop(Reg::R12);
        assert_eq!(
            e.finish().unwrap(),
            [
                0x49, 0xb9, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0x4d, 0x89, 0xc8, 0x4c,
                0x01, 0xd0, 0x49, 0x29, 0xd3, 0x4d, 0x39, 0xc1, 0x41, 0x57, 0x41, 0x5c,
            ]
        );
    }

    #[test]
    fn forward_and_backward_fixups_use_the_end_of_the_field() {
        let mut e = Encoder::new();
        let start = e.label();
        let end = e.label();
        e.bind(start).unwrap();
        e.call(end).unwrap();
        e.jump_if(Condition::Equal, start).unwrap();
        e.bind(end).unwrap();
        e.jump(start).unwrap();
        assert_eq!(
            e.finish().unwrap(),
            [
                0xe8, 6, 0, 0, 0, 0x0f, 0x84, 0xf5, 0xff, 0xff, 0xff, 0xe9, 0xf0, 0xff, 0xff, 0xff,
            ]
        );
    }

    #[test]
    fn duplicate_and_unbound_labels_are_rejected() {
        let mut e = Encoder::new();
        let bound = e.label();
        let missing = e.label();
        e.bind(bound).unwrap();
        e.ret();
        assert_eq!(e.bind(bound), Err(EncodeError::DuplicateLabel));
        e.jump(missing).unwrap();
        assert_eq!(e.finish(), Err(EncodeError::UnboundLabel));
    }

    #[test]
    fn unknown_label_does_not_write_bytes() {
        let mut e = Encoder::new();
        assert_eq!(e.call(Label(1)), Err(EncodeError::UnknownLabel));
        assert_eq!(e.bind(Label(1)), Err(EncodeError::UnknownLabel));
        assert_eq!(e.position(), 0);
    }

    #[test]
    #[cfg(target_pointer_width = "64")]
    fn displacement_limits_are_checked_without_large_allocations() {
        let max = usize::try_from(i32::MAX).unwrap();
        assert_eq!(relative_displacement(max, 0), Ok(i32::MAX));
        assert_eq!(relative_displacement(0, max + 1), Ok(i32::MIN));
        assert_eq!(
            relative_displacement(max + 1, 0),
            Err(EncodeError::DisplacementOutOfRange)
        );
        assert_eq!(
            relative_displacement(0, max + 2),
            Err(EncodeError::DisplacementOutOfRange)
        );
    }
}
