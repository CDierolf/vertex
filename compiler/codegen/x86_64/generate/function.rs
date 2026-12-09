//! The code of one function: its prologue, each instruction and each
//! terminator.

use super::super::frame::{Frame, Incoming};
use super::super::{Condition, Encoder, Label, Reg};
use super::{Generator, labelled};
use crate::ir::{
    BinaryOperator, BlockId, Function, FunctionId, Instruction, Operation, SlotId, Terminator,
    UnaryOperator, ValueId,
};

impl Generator<'_> {
    /// Emits a function. Its first block follows the prologue, and a jump
    /// to that block goes to its first instruction, not to the prologue.
    pub(super) fn function(&mut self, id: FunctionId, function: &Function) {
        let frame = self.frame(id);
        labelled(self.encoder.bind(self.function_label(id)));
        self.prologue(&frame);
        let blocks: Vec<Label> = function
            .blocks
            .iter()
            .map(|_| self.encoder.label())
            .collect();
        for (block, label) in function.blocks.iter().zip(&blocks) {
            labelled(self.encoder.bind(*label));
            for instruction in &block.instructions {
                self.instruction(&frame, instruction);
            }
            self.terminator(&frame, &blocks, &block.terminator);
        }
    }

    /// `push rbp; mov rbp, rsp; sub rsp, <frame>`, then each parameter
    /// copied from where it arrives to its slot.
    fn prologue(&mut self, frame: &Frame) {
        let e = &mut self.encoder;
        e.push(Reg::Rbp);
        e.mov(Reg::Rbp, Reg::Rsp);
        e.sub_immediate(Reg::Rsp, frame.size());
        for index in 0..frame.parameters() {
            let slot = frame.slot(SlotId(index));
            match frame.incoming(index) {
                Incoming::Register(register) => e.store(slot, register),
                Incoming::Stack(offset) => {
                    e.load(Reg::Rax, offset);
                    e.store(slot, Reg::Rax);
                }
            }
        }
    }

    fn instruction(&mut self, frame: &Frame, instruction: &Instruction) {
        match instruction {
            Instruction::Define { result, operation } => {
                let register = self.operation(frame, operation);
                self.encoder.store(frame.value(*result), register);
            }
            Instruction::Store { slot, value } => {
                self.encoder.load(Reg::Rax, frame.value(*value));
                self.encoder.store(frame.slot(*slot), Reg::Rax);
            }
        }
    }

    /// Emits an operation and gives the register that holds its result.
    fn operation(&mut self, frame: &Frame, operation: &Operation) -> Reg {
        let e = &mut self.encoder;
        match operation {
            Operation::Integer(value) => e.mov_imm64(Reg::Rax, *value),
            Operation::Boolean(value) => e.mov_imm64(Reg::Rax, i64::from(*value)),
            Operation::Load(slot) => e.load(Reg::Rax, frame.slot(*slot)),
            Operation::Unary { operator, operand } => {
                e.load(Reg::Rax, frame.value(*operand));
                match operator {
                    UnaryOperator::Negate => e.neg(Reg::Rax),
                    // RAX is 0 or 1; the result is 1 exactly when it is 0.
                    UnaryOperator::Not => {
                        e.test(Reg::Rax, Reg::Rax);
                        e.set_if(Condition::Equal, Reg::Rax);
                        e.zero_extend_byte(Reg::Rax, Reg::Rax);
                    }
                }
            }
            Operation::Binary {
                operator,
                left,
                right,
            } => return self.binary(frame, *operator, *left, *right),
            Operation::Call {
                function,
                arguments,
            } => self.call(frame, *function, arguments),
        }
        Reg::Rax
    }

    /// The left operand in RAX, the right in RCX; the result in RAX, or in
    /// RDX for a remainder.
    fn binary(
        &mut self,
        frame: &Frame,
        operator: BinaryOperator,
        left: ValueId,
        right: ValueId,
    ) -> Reg {
        self.encoder.load(Reg::Rax, frame.value(left));
        self.encoder.load(Reg::Rcx, frame.value(right));
        let condition = match operator {
            BinaryOperator::Add => return self.arithmetic(Encoder::add),
            BinaryOperator::Subtract => return self.arithmetic(Encoder::sub),
            BinaryOperator::Multiply => return self.arithmetic(Encoder::imul),
            BinaryOperator::Divide => {
                self.divide();
                return Reg::Rax;
            }
            BinaryOperator::Remainder => {
                self.remainder();
                return Reg::Rdx;
            }
            BinaryOperator::Equal => Condition::Equal,
            BinaryOperator::NotEqual => Condition::NotEqual,
            BinaryOperator::Less => Condition::Less,
            BinaryOperator::LessEqual => Condition::LessEqual,
            BinaryOperator::Greater => Condition::Greater,
            BinaryOperator::GreaterEqual => Condition::GreaterEqual,
        };
        let e = &mut self.encoder;
        e.cmp(Reg::Rax, Reg::Rcx);
        e.set_if(condition, Reg::Rax);
        e.zero_extend_byte(Reg::Rax, Reg::Rax);
        Reg::Rax
    }

    fn arithmetic(&mut self, instruction: fn(&mut Encoder, Reg, Reg)) -> Reg {
        instruction(&mut self.encoder, Reg::Rax, Reg::Rcx);
        Reg::Rax
    }

    /// RAX / RCX into RAX, with the two guards of ADR-0005.
    fn divide(&mut self) {
        let divide = self.encoder.label();
        self.guard_zero_and_minus_one(divide);
        let e = &mut self.encoder;
        e.mov_imm64(Reg::Rdx, i64::MIN);
        e.cmp(Reg::Rax, Reg::Rdx);
        labelled(e.jump_if(Condition::Equal, self.traps.division_overflow));
        labelled(e.bind(divide));
        e.cqo();
        e.idiv(Reg::Rcx);
    }

    /// RAX % RCX into RDX. A divisor of -1 gives 0 without dividing, which
    /// is the remainder of every dividend and keeps the least integer from
    /// faulting (ADR-0005, T3).
    fn remainder(&mut self) {
        let divide = self.encoder.label();
        let done = self.encoder.label();
        self.guard_zero_and_minus_one(divide);
        let e = &mut self.encoder;
        e.mov_imm64(Reg::Rdx, 0);
        labelled(e.jump(done));
        labelled(e.bind(divide));
        e.cqo();
        e.idiv(Reg::Rcx);
        labelled(e.bind(done));
    }

    /// Traps when RCX is 0, jumps to `divide` when it is not -1, and goes
    /// on when it is -1.
    fn guard_zero_and_minus_one(&mut self, divide: Label) {
        let e = &mut self.encoder;
        e.test(Reg::Rcx, Reg::Rcx);
        labelled(e.jump_if(Condition::Equal, self.traps.division_by_zero));
        e.mov_imm64(Reg::Rdx, -1);
        e.cmp(Reg::Rcx, Reg::Rdx);
        labelled(e.jump_if(Condition::NotEqual, divide));
    }

    /// The padding, the stack arguments pushed from the last to the first,
    /// the others in their registers, the call, and the area given back.
    /// The result is in RAX.
    fn call(&mut self, frame: &Frame, function: FunctionId, arguments: &[ValueId]) {
        let callee = self.frame(function);
        assert_eq!(
            arguments.len(),
            callee.parameters(),
            "verified IR passes a call as many arguments as the callee has parameters"
        );
        let e = &mut self.encoder;
        if callee.padding() != 0 {
            e.sub_immediate(Reg::Rsp, callee.padding());
        }
        for (index, argument) in arguments.iter().enumerate().rev() {
            if let Incoming::Stack(_) = callee.incoming(index) {
                e.load(Reg::Rax, frame.value(*argument));
                e.push(Reg::Rax);
            }
        }
        for (index, argument) in arguments.iter().enumerate() {
            if let Incoming::Register(register) = callee.incoming(index) {
                e.load(register, frame.value(*argument));
            }
        }
        self.call_label(self.function_label(function));
        if callee.call_area() != 0 {
            self.encoder.add_immediate(Reg::Rsp, callee.call_area());
        }
    }

    fn terminator(&mut self, frame: &Frame, blocks: &[Label], terminator: &Terminator) {
        let e = &mut self.encoder;
        match terminator {
            Terminator::Jump(target) => labelled(e.jump(block(blocks, *target))),
            Terminator::Branch {
                condition,
                if_true,
                if_false,
            } => {
                e.load(Reg::Rax, frame.value(*condition));
                e.test(Reg::Rax, Reg::Rax);
                labelled(e.jump_if(Condition::NotEqual, block(blocks, *if_true)));
                labelled(e.jump(block(blocks, *if_false)));
            }
            Terminator::Return(value) => {
                e.load(Reg::Rax, frame.value(*value));
                e.mov(Reg::Rsp, Reg::Rbp);
                e.pop(Reg::Rbp);
                e.ret();
            }
        }
    }
}

/// The label of a block of the function being emitted.
fn block(blocks: &[Label], target: BlockId) -> Label {
    *blocks
        .get(target.0)
        .unwrap_or_else(|| panic!("verified IR jumps only to blocks of the function"))
}
