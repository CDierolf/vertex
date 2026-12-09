//! Intermediate representation, its textual form and the IR verifier.
//!
//! Owner: VTX-008. `docs/architecture/compiler.md`: "Initial IR", and the
//! second item of "Bootstrap implementation contract". Lowering from a
//! checked program is VTX-018 and will live in `lower/` beside this file.
//!
//! The IR is the input of code generation (VTX-009), which has a different
//! owner, so this file is an interface: what each construct means is written
//! here and nowhere else.
//!
//! # Shape
//!
//! A [`Program`] is a list of [`Function`]s and names one of them as the
//! entry. A function has typed [slots](Function::slots), which are its only
//! storage that outlives a block, and a list of [`Block`]s, of which the
//! first is where the function starts. A block is a list of
//! [`Instruction`]s followed by exactly one [`Terminator`]; there is no
//! falling through from one block into the next.
//!
//! Functions, blocks, slots and values are named by their index:
//! [`FunctionId`] in [`Program::functions`], [`BlockId`] in
//! [`Function::blocks`], [`SlotId`] in [`Function::slots`]. A [`ValueId`] is
//! given by the instruction that defines the value.
//!
//! # Meaning
//!
//! - A value is 64 bits wide. A value of type [`Type::Bool`] is 0 for
//!   `false` and 1 for `true`, and never anything else.
//! - A value is defined once, by one instruction, and is used only later in
//!   the same block. Whatever must reach another block is stored in a slot
//!   and loaded there. There are no phi nodes. This is a restriction of the
//!   v0.1 IR and is stricter than the architecture contract, which asks
//!   only that a definition dominate its uses: a value defined in a block
//!   that always runs first is still not usable in a later block.
//! - Calling a function gives it a fresh set of slots. The first
//!   [`Function::parameter_count`] slots hold the arguments, in order; the
//!   others hold nothing until an instruction stores to them. In a block
//!   that can be reached from the first, the verifier rejects a load that
//!   could come before every store to its slot.
//! - The instructions of a block run in order, then its terminator. The
//!   operands of an instruction were therefore computed before it, in the
//!   order in which their instructions stand.
//! - Arithmetic is that of specification section 5.1 and the traps are those
//!   of section 5.2 (ADR-0005); see [`BinaryOperator`]. A trap is part of
//!   what [`BinaryOperator::Divide`] and [`BinaryOperator::Remainder`] mean:
//!   the IR has no instruction that tests for it and no terminator that
//!   raises it. Code generation emits the tests.
//! - `&&` and `||` do not exist here. Lowering turns them into branches and
//!   a slot.
//!
//! # Verified IR
//!
//! [`verify`] checks every rule that this file states, and [`Verified`] can
//! only be made by it. A stage that takes a [`Verified`] may rely on those
//! rules without checking them again. A failure is a defect in the compiler
//! and not in the program being compiled: it is reported as
//! [`VerifyError`]s, never as a diagnostic, and the command-line tool turns
//! it into exit status 3 (specification section 6.3).
//!
//! Verified IR may hold blocks that no way from the first block reaches.
//! Their instructions are checked like any others, except that a load there
//! may be of a slot that holds nothing. A backend may emit such a block or
//! leave it out, and must not count on what its slots hold.
//!
//! No rule here limits how many functions, blocks, slots, values or
//! arguments there are. A backend checks the limits of its own encoding,
//! such as the size of a frame.
//!
//! The verifier does not recurse, so the depth of a program costs it no
//! stack.
//!
//! # Text
//!
//! `Program` implements [`Display`](std::fmt::Display). The text is for
//! people and for tests: it is the same for the same program, and it is
//! printed for IR that fails verification as well. Nothing reads it back.

mod initialization;
pub mod lower;
mod text;
mod verify;

#[cfg(test)]
mod tests;

pub use verify::{Place, Problem, Verified, VerifyError, verify};

/// The type of a value or of a slot.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Type {
    /// A signed 64-bit integer, `i64` in the source language.
    I64,
    /// `Bool` in the source language: 0 or 1.
    Bool,
}

/// The index of a function in [`Program::functions`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct FunctionId(pub usize);

/// The index of a block in [`Function::blocks`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct BlockId(pub usize);

/// The index of a slot in [`Function::slots`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct SlotId(pub usize);

/// The name of a value inside one function.
///
/// In a function with `n` instructions that define a value, the names are
/// the numbers below `n`, each given to exactly one of those instructions.
/// A backend can therefore keep one eight-byte cell for each value, at an
/// offset computed from the number alone.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ValueId(pub usize);

/// A whole program.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Program {
    /// The functions. Their names are all different.
    pub functions: Vec<Function>,
    /// The function the program starts with: `main` of the source program.
    /// It takes no argument and returns [`Type::I64`], and may be called
    /// like any other function.
    pub entry: FunctionId,
}

/// One function.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Function {
    /// The name in the source program. It is unique in the program and is
    /// only for people: calls name a function by its [`FunctionId`].
    pub name: String,
    /// How many arguments the function takes. The arguments arrive in the
    /// first slots, so the types of those slots are the parameter types.
    pub parameter_count: usize,
    /// The type of the value the function returns.
    pub return_type: Type,
    /// The types of the slots: first the parameters, then every other slot.
    pub slots: Vec<Type>,
    /// The blocks. There is at least one, and the function starts at the
    /// first.
    pub blocks: Vec<Block>,
}

impl Function {
    /// The types of the parameters, in order.
    ///
    /// In a function that the verifier rejects for having fewer slots than
    /// parameters, these are the types of the slots there are.
    #[must_use]
    pub fn parameters(&self) -> &[Type] {
        let count = self.parameter_count.min(self.slots.len());
        &self.slots[..count]
    }

    /// How many instructions of the function define a value. In verified IR
    /// the [`ValueId`]s of the function are exactly the numbers below this.
    #[must_use]
    pub fn value_count(&self) -> usize {
        let defining =
            |instruction: &&Instruction| matches!(instruction, Instruction::Define { .. });
        self.blocks
            .iter()
            .map(|block| block.instructions.iter().filter(defining).count())
            .sum()
    }
}

/// A straight run of instructions with one way out.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Block {
    /// The instructions, in the order in which they run.
    pub instructions: Vec<Instruction>,
    /// What happens after the last instruction.
    pub terminator: Terminator,
}

/// One step of a block.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Instruction {
    /// Computes `operation` and names its result `result`.
    Define {
        /// The name of the result.
        result: ValueId,
        /// What is computed.
        operation: Operation,
    },
    /// Puts `value` into `slot`. The value has the type of the slot.
    Store {
        /// The slot written.
        slot: SlotId,
        /// The value written.
        value: ValueId,
    },
}

/// What a defining instruction computes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Operation {
    /// The integer itself, of type [`Type::I64`].
    Integer(i64),
    /// 1 for `true` and 0 for `false`, of type [`Type::Bool`].
    Boolean(bool),
    /// What the slot holds, with the type of the slot.
    Load(SlotId),
    /// A unary operator applied to a value.
    Unary {
        /// The operator.
        operator: UnaryOperator,
        /// Its operand.
        operand: ValueId,
    },
    /// A binary operator applied to two values.
    Binary {
        /// The operator.
        operator: BinaryOperator,
        /// The left operand.
        left: ValueId,
        /// The right operand.
        right: ValueId,
    },
    /// Calls `function` with `arguments`, as many as it has parameters and
    /// of their types, and gives what it returns. Every function returns a
    /// value; a call whose result is not wanted leaves it unused.
    Call {
        /// The function called.
        function: FunctionId,
        /// The arguments, in the order of the parameters.
        arguments: Vec<ValueId>,
    },
}

/// The unary operators.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum UnaryOperator {
    /// `0 - x` on [`Type::I64`], wrapping: the negation of the least integer
    /// is itself.
    Negate,
    /// On [`Type::Bool`]: 1 becomes 0 and 0 becomes 1.
    Not,
}

/// The binary operators. This list is closed.
///
/// The arithmetic operators take two [`Type::I64`] and give one. The
/// ordering comparisons take two [`Type::I64`], compare them as signed
/// integers and give a [`Type::Bool`]. [`Equal`](Self::Equal) and
/// [`NotEqual`](Self::NotEqual) take two values of one type, either type,
/// and give a [`Type::Bool`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum BinaryOperator {
    /// The sum modulo 2^64.
    Add,
    /// The difference modulo 2^64.
    Subtract,
    /// The product modulo 2^64.
    Multiply,
    /// The quotient, truncated toward zero.
    ///
    /// Traps with "division by zero" when the right operand is 0, and with
    /// "integer overflow in division" when the left operand is the least
    /// integer and the right operand is -1.
    Divide,
    /// The remainder, with the sign of the left operand.
    ///
    /// Traps with "division by zero" when the right operand is 0. The
    /// remainder of the least integer by -1 is 0 and does not trap.
    Remainder,
    /// Whether the operands are the same.
    Equal,
    /// Whether the operands differ.
    NotEqual,
    /// Whether the left operand is less than the right.
    Less,
    /// Whether the left operand is less than or equal to the right.
    LessEqual,
    /// Whether the left operand is greater than the right.
    Greater,
    /// Whether the left operand is greater than or equal to the right.
    GreaterEqual,
}

/// How a block ends.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Terminator {
    /// Continues at the start of the block.
    Jump(BlockId),
    /// Continues at `if_true` when `condition`, a [`Type::Bool`], is 1, and
    /// at `if_false` when it is 0. The two may be the same block.
    Branch {
        /// The value tested.
        condition: ValueId,
        /// Where to continue when it is 1.
        if_true: BlockId,
        /// Where to continue when it is 0.
        if_false: BlockId,
    },
    /// Ends the call with this value, which has the function's return type.
    Return(ValueId),
}
