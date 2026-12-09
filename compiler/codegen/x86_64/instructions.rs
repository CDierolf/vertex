//! The instructions code generation needs beyond those of VTX-005: memory
//! operands relative to RBP, multiplication, division, negation, tests,
//! flags to bytes, stack adjustment by an immediate, addresses relative to
//! RIP and raw data.
//!
//! Every encoding here is fixed-length: a frame displacement is always a
//! 32-bit field, never the short 8-bit form, so the size of an instruction
//! does not depend on its operands. The tests compare each one with bytes
//! derived by hand from the encoding rules of the Intel 64 and IA-32
//! Architectures Software Developer's Manual, volume 2 (REX prefix, ModRM
//! byte, opcode tables), written before the encoder code.

use super::{Condition, EncodeError, Encoder, Label, Reg};

/// REX with W set: a 64-bit operand.
const REX_W: u8 = 0x48;
/// ModRM mod 10 with r/m 101: `[RBP + disp32]`.
const RBP_DISP32: u8 = 0x85;
/// ModRM mod 00 with r/m 101: `[RIP + disp32]`.
const RIP_DISP32: u8 = 0x05;
/// ModRM mod 11: a register operand.
const DIRECT: u8 = 0xc0;

impl Encoder {
    /// Encode MOV dst, [RBP + displacement].
    pub fn load(&mut self, dst: Reg, displacement: i32) {
        self.frame_operand(0x8b, dst, displacement);
    }

    /// Encode MOV [RBP + displacement], src.
    pub fn store(&mut self, displacement: i32, src: Reg) {
        self.frame_operand(0x89, src, displacement);
    }

    fn frame_operand(&mut self, opcode: u8, reg: Reg, displacement: i32) {
        let modrm = RBP_DISP32 | (reg.low() << 3);
        self.bytes
            .extend([REX_W | (reg.high() << 2), opcode, modrm]);
        self.bytes.extend(displacement.to_le_bytes());
    }

    /// Encode IMUL dst, src: the low 64 bits of the signed product.
    pub fn imul(&mut self, dst: Reg, src: Reg) {
        let rex = REX_W | (dst.high() << 2) | src.high();
        let modrm = DIRECT | (dst.low() << 3) | src.low();
        self.bytes.extend([rex, 0x0f, 0xaf, modrm]);
    }

    /// Encode CQO: RDX becomes the sign of RAX.
    pub fn cqo(&mut self) {
        self.bytes.extend([REX_W, 0x99]);
    }

    /// Encode IDIV divisor: RDX:RAX divided, quotient in RAX, remainder in
    /// RDX.
    pub fn idiv(&mut self, divisor: Reg) {
        self.group_f7(7, divisor);
    }

    /// Encode NEG reg.
    pub fn neg(&mut self, reg: Reg) {
        self.group_f7(3, reg);
    }

    /// Encode TEST left, right.
    pub fn test(&mut self, left: Reg, right: Reg) {
        self.reg_reg(0x85, left, right);
    }

    /// Encode TEST reg, imm32 (sign-extended).
    pub fn test_immediate(&mut self, reg: Reg, immediate: i32) {
        self.group_f7(0, reg);
        self.bytes.extend(immediate.to_le_bytes());
    }

    /// REX.W F7 /digit with a register operand.
    fn group_f7(&mut self, digit: u8, reg: Reg) {
        let modrm = DIRECT | (digit << 3) | reg.low();
        self.bytes.extend([REX_W | reg.high(), 0xf7, modrm]);
    }

    /// Encode SETcc on the low byte of `reg`.
    pub fn set_if(&mut self, condition: Condition, reg: Reg) {
        if reg.high() != 0 {
            self.bytes.push(0x41);
        } else if reg as u8 >= 4 {
            // Without a REX prefix, numbers 4 to 7 mean AH, CH, DH and BH.
            self.bytes.push(0x40);
        }
        self.bytes
            .extend([0x0f, 0x90 | condition as u8, DIRECT | reg.low()]);
    }

    /// Encode MOVZX dst, the low byte of src.
    pub fn zero_extend_byte(&mut self, dst: Reg, src: Reg) {
        let rex = REX_W | (dst.high() << 2) | src.high();
        let modrm = DIRECT | (dst.low() << 3) | src.low();
        self.bytes.extend([rex, 0x0f, 0xb6, modrm]);
    }

    /// Encode ADD reg, imm32 (sign-extended).
    pub fn add_immediate(&mut self, reg: Reg, immediate: i32) {
        self.group_81(0, reg, immediate);
    }

    /// Encode SUB reg, imm32 (sign-extended).
    pub fn sub_immediate(&mut self, reg: Reg, immediate: i32) {
        self.group_81(5, reg, immediate);
    }

    /// REX.W 81 /digit id with a register operand.
    fn group_81(&mut self, digit: u8, reg: Reg, immediate: i32) {
        let modrm = DIRECT | (digit << 3) | reg.low();
        self.bytes.extend([REX_W | reg.high(), 0x81, modrm]);
        self.bytes.extend(immediate.to_le_bytes());
    }

    /// Encode LEA dst, [RIP + rel32] for the address of `target`.
    ///
    /// # Errors
    /// Rejects an unknown target label, writing nothing.
    pub fn lea_rip(&mut self, dst: Reg, target: Label) -> Result<(), EncodeError> {
        let modrm = RIP_DISP32 | (dst.low() << 3);
        self.relative(&[REX_W | (dst.high() << 2), 0x8d, modrm], target)
    }

    /// Append bytes that are not instructions, such as a message.
    pub fn data(&mut self, bytes: &[u8]) {
        self.bytes.extend_from_slice(bytes);
    }
}

#[cfg(test)]
mod tests {
    use super::super::{Condition, EncodeError, Encoder, Reg};

    fn bytes(build: impl FnOnce(&mut Encoder)) -> Vec<u8> {
        let mut encoder = Encoder::new();
        build(&mut encoder);
        encoder.finish().expect("no label is left unbound")
    }

    // MOV r64, r/m64 is REX.W 8B /r. [RBP + disp32] is ModRM mod 10, r/m 101.
    #[test]
    fn a_load_from_the_frame_uses_a_32_bit_displacement_from_rbp() {
        assert_eq!(
            bytes(|e| e.load(Reg::Rax, -8)),
            [0x48, 0x8b, 0x85, 0xf8, 0xff, 0xff, 0xff]
        );
        assert_eq!(
            bytes(|e| e.load(Reg::Rcx, 16)),
            [0x48, 0x8b, 0x8d, 0x10, 0x00, 0x00, 0x00]
        );
        assert_eq!(
            bytes(|e| e.load(Reg::Rdx, i32::MAX)),
            [0x48, 0x8b, 0x95, 0xff, 0xff, 0xff, 0x7f]
        );
        // R9 needs REX.R: 0100 1100.
        assert_eq!(
            bytes(|e| e.load(Reg::R9, i32::MIN)),
            [0x4c, 0x8b, 0x8d, 0x00, 0x00, 0x00, 0x80]
        );
        // A displacement that fits in a byte still takes four.
        assert_eq!(
            bytes(|e| e.load(Reg::Rsi, 0)),
            [0x48, 0x8b, 0xb5, 0x00, 0x00, 0x00, 0x00]
        );
    }

    // MOV r/m64, r64 is REX.W 89 /r.
    #[test]
    fn a_store_to_the_frame_uses_a_32_bit_displacement_from_rbp() {
        assert_eq!(
            bytes(|e| e.store(-8, Reg::Rax)),
            [0x48, 0x89, 0x85, 0xf8, 0xff, 0xff, 0xff]
        );
        assert_eq!(
            bytes(|e| e.store(-24, Reg::Rdi)),
            [0x48, 0x89, 0xbd, 0xe8, 0xff, 0xff, 0xff]
        );
        assert_eq!(
            bytes(|e| e.store(-32, Reg::R8)),
            [0x4c, 0x89, 0x85, 0xe0, 0xff, 0xff, 0xff]
        );
        assert_eq!(
            bytes(|e| e.store(-40, Reg::R9)),
            [0x4c, 0x89, 0x8d, 0xd8, 0xff, 0xff, 0xff]
        );
    }

    // IMUL r64, r/m64 is REX.W 0F AF /r, the destination in ModRM.reg.
    #[test]
    fn signed_multiplication_keeps_the_low_64_bits_in_the_destination() {
        assert_eq!(
            bytes(|e| e.imul(Reg::Rax, Reg::Rcx)),
            [0x48, 0x0f, 0xaf, 0xc1]
        );
        // REX.R for R8 and REX.B for R9: 0100 1101.
        assert_eq!(
            bytes(|e| e.imul(Reg::R8, Reg::R9)),
            [0x4d, 0x0f, 0xaf, 0xc1]
        );
        assert_eq!(
            bytes(|e| e.imul(Reg::Rdx, Reg::R10)),
            [0x49, 0x0f, 0xaf, 0xd2]
        );
    }

    // CQO is REX.W 99. IDIV r/m64 is REX.W F7 /7. NEG r/m64 is REX.W F7 /3.
    #[test]
    fn sign_extension_division_and_negation() {
        assert_eq!(bytes(Encoder::cqo), [0x48, 0x99]);
        assert_eq!(bytes(|e| e.idiv(Reg::Rcx)), [0x48, 0xf7, 0xf9]);
        assert_eq!(bytes(|e| e.idiv(Reg::R10)), [0x49, 0xf7, 0xfa]);
        assert_eq!(bytes(|e| e.neg(Reg::Rax)), [0x48, 0xf7, 0xd8]);
        assert_eq!(bytes(|e| e.neg(Reg::R11)), [0x49, 0xf7, 0xdb]);
    }

    // TEST r/m64, r64 is REX.W 85 /r. TEST r/m64, imm32 is REX.W F7 /0 id.
    #[test]
    fn tests_of_a_register_against_a_register_and_an_immediate() {
        assert_eq!(bytes(|e| e.test(Reg::Rcx, Reg::Rcx)), [0x48, 0x85, 0xc9]);
        assert_eq!(bytes(|e| e.test(Reg::Rax, Reg::Rax)), [0x48, 0x85, 0xc0]);
        assert_eq!(bytes(|e| e.test(Reg::R8, Reg::Rdx)), [0x49, 0x85, 0xd0]);
        assert_eq!(
            bytes(|e| e.test_immediate(Reg::Rsp, 15)),
            [0x48, 0xf7, 0xc4, 0x0f, 0x00, 0x00, 0x00]
        );
    }

    // SETcc r/m8 is 0F 90+cc /0. Byte registers 4 to 7 need a REX prefix to
    // mean SPL, BPL, SIL and DIL rather than AH, CH, DH and BH.
    #[test]
    fn a_condition_becomes_a_byte() {
        assert_eq!(
            bytes(|e| e.set_if(Condition::Equal, Reg::Rax)),
            [0x0f, 0x94, 0xc0]
        );
        assert_eq!(
            bytes(|e| e.set_if(Condition::Less, Reg::Rcx)),
            [0x0f, 0x9c, 0xc1]
        );
        assert_eq!(
            bytes(|e| e.set_if(Condition::Greater, Reg::Rdx)),
            [0x0f, 0x9f, 0xc2]
        );
        assert_eq!(
            bytes(|e| e.set_if(Condition::LessEqual, Reg::Rbx)),
            [0x0f, 0x9e, 0xc3]
        );
        // Each of the four that need the prefix, the first above all: a
        // boundary one register too high would leave SPL as AH.
        assert_eq!(
            bytes(|e| e.set_if(Condition::Equal, Reg::Rsp)),
            [0x40, 0x0f, 0x94, 0xc4]
        );
        assert_eq!(
            bytes(|e| e.set_if(Condition::Equal, Reg::Rbp)),
            [0x40, 0x0f, 0x94, 0xc5]
        );
        assert_eq!(
            bytes(|e| e.set_if(Condition::Equal, Reg::Rsi)),
            [0x40, 0x0f, 0x94, 0xc6]
        );
        assert_eq!(
            bytes(|e| e.set_if(Condition::NotEqual, Reg::Rdi)),
            [0x40, 0x0f, 0x95, 0xc7]
        );
        assert_eq!(
            bytes(|e| e.set_if(Condition::GreaterEqual, Reg::R9)),
            [0x41, 0x0f, 0x9d, 0xc1]
        );
    }

    // MOVZX r64, r/m8 is REX.W 0F B6 /r. With a REX prefix present, source
    // numbers 4 to 7 are SPL to DIL.
    #[test]
    fn a_byte_is_widened_with_zeros() {
        assert_eq!(
            bytes(|e| e.zero_extend_byte(Reg::Rax, Reg::Rax)),
            [0x48, 0x0f, 0xb6, 0xc0]
        );
        assert_eq!(
            bytes(|e| e.zero_extend_byte(Reg::Rcx, Reg::Rdi)),
            [0x48, 0x0f, 0xb6, 0xcf]
        );
        assert_eq!(
            bytes(|e| e.zero_extend_byte(Reg::R10, Reg::R11)),
            [0x4d, 0x0f, 0xb6, 0xd3]
        );
    }

    // SUB r/m64, imm32 is REX.W 81 /5 id. ADD r/m64, imm32 is REX.W 81 /0 id.
    #[test]
    fn the_stack_pointer_moves_by_a_32_bit_immediate() {
        assert_eq!(
            bytes(|e| e.sub_immediate(Reg::Rsp, 32)),
            [0x48, 0x81, 0xec, 0x20, 0x00, 0x00, 0x00]
        );
        assert_eq!(
            bytes(|e| e.add_immediate(Reg::Rsp, 16)),
            [0x48, 0x81, 0xc4, 0x10, 0x00, 0x00, 0x00]
        );
        assert_eq!(
            bytes(|e| e.sub_immediate(Reg::Rsp, 0x7fff_fff0)),
            [0x48, 0x81, 0xec, 0xf0, 0xff, 0xff, 0x7f]
        );
        assert_eq!(
            bytes(|e| e.add_immediate(Reg::R12, 8)),
            [0x49, 0x81, 0xc4, 0x08, 0x00, 0x00, 0x00]
        );
    }

    // LEA r64, m is REX.W 8D /r. [RIP + disp32] is ModRM mod 00, r/m 101,
    // and the displacement counts from the end of the instruction, which is
    // the end of the field because no immediate follows it.
    #[test]
    fn an_address_relative_to_the_next_instruction() {
        let forward = bytes(|e| {
            let data = e.label();
            e.lea_rip(Reg::Rsi, data).unwrap();
            e.data(&[0xaa]);
            e.bind(data).unwrap();
            e.data(&[0xbb, 0xcc]);
        });
        assert_eq!(
            forward,
            [0x48, 0x8d, 0x35, 0x01, 0x00, 0x00, 0x00, 0xaa, 0xbb, 0xcc]
        );
        let backward = bytes(|e| {
            let data = e.label();
            e.bind(data).unwrap();
            e.data(&[0xaa]);
            e.lea_rip(Reg::R8, data).unwrap();
        });
        assert_eq!(backward, [0xaa, 0x4c, 0x8d, 0x05, 0xf8, 0xff, 0xff, 0xff]);
    }

    #[test]
    fn an_address_of_an_unknown_label_writes_nothing() {
        let mut other = Encoder::new();
        let foreign = other.label();
        let mut encoder = Encoder::new();
        assert_eq!(
            encoder.lea_rip(Reg::Rsi, foreign),
            Err(EncodeError::UnknownLabel)
        );
        assert_eq!(encoder.position(), 0);
    }

    #[test]
    fn data_is_copied_unchanged() {
        assert_eq!(bytes(|e| e.data(b"vertex\n")), b"vertex\n");
        assert_eq!(bytes(|e| e.data(&[])), []);
    }
}
