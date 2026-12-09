//! The textual form of the IR.
//!
//! One line for each instruction, in the order of the program. Functions,
//! blocks, slots and values are written `f0`, `b0`, `s0` and `v0`. Printing
//! never fails on IR that breaks the rules: a number that names nothing is
//! printed as it is.
//!
//! The name of a function is printed as it is, without escapes. The names
//! that lowering gives are identifiers of the source program, which are
//! ASCII letters, digits and underscores. A name written by hand can hold
//! anything, and the text does not make it safe to show.

use super::{
    BinaryOperator, Block, BlockId, Function, FunctionId, Instruction, Operation, Program, SlotId,
    Terminator, Type, UnaryOperator, ValueId,
};
use std::fmt::{self, Display, Formatter};

impl Display for Type {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::I64 => "i64",
            Self::Bool => "Bool",
        })
    }
}

impl Display for FunctionId {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        write!(formatter, "f{}", self.0)
    }
}

impl Display for BlockId {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        write!(formatter, "b{}", self.0)
    }
}

impl Display for SlotId {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        write!(formatter, "s{}", self.0)
    }
}

impl Display for ValueId {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        write!(formatter, "v{}", self.0)
    }
}

impl Display for Program {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        writeln!(formatter, "entry {}", self.entry)?;
        for (index, function) in self.functions.iter().enumerate() {
            writeln!(formatter)?;
            write_function(formatter, FunctionId(index), function)?;
        }
        Ok(())
    }
}

fn write_function(
    formatter: &mut Formatter<'_>,
    id: FunctionId,
    function: &Function,
) -> fmt::Result {
    write!(formatter, "fn {id} {}(", function.name)?;
    let parameters = function.parameters();
    for (index, parameter) in parameters.iter().enumerate() {
        let separator = if index == 0 { "" } else { ", " };
        write!(formatter, "{separator}{}: {parameter}", SlotId(index))?;
    }
    let missing = function.parameter_count - parameters.len();
    if missing > 0 {
        let separator = if parameters.is_empty() { "" } else { ", " };
        write!(formatter, "{separator}{missing} missing")?;
    }
    writeln!(formatter, ") -> {} {{", function.return_type)?;
    for (index, slot) in function.slots.iter().enumerate().skip(parameters.len()) {
        writeln!(formatter, "    slot {}: {slot}", SlotId(index))?;
    }
    for (index, block) in function.blocks.iter().enumerate() {
        writeln!(formatter, "  {}:", BlockId(index))?;
        write_block(formatter, block)?;
    }
    writeln!(formatter, "}}")
}

fn write_block(formatter: &mut Formatter<'_>, block: &Block) -> fmt::Result {
    for instruction in &block.instructions {
        match instruction {
            Instruction::Define { result, operation } => {
                write!(formatter, "    {result} = ")?;
                write_operation(formatter, operation)?;
                writeln!(formatter)?;
            }
            Instruction::Store { slot, value } => writeln!(formatter, "    store {slot}, {value}")?,
        }
    }
    match &block.terminator {
        Terminator::Jump(target) => writeln!(formatter, "    jump {target}"),
        Terminator::Branch {
            condition,
            if_true,
            if_false,
        } => writeln!(formatter, "    branch {condition}, {if_true}, {if_false}"),
        Terminator::Return(value) => writeln!(formatter, "    return {value}"),
    }
}

fn write_operation(formatter: &mut Formatter<'_>, operation: &Operation) -> fmt::Result {
    match operation {
        Operation::Integer(value) => write!(formatter, "integer {value}"),
        Operation::Boolean(value) => write!(formatter, "boolean {value}"),
        Operation::Load(slot) => write!(formatter, "load {slot}"),
        Operation::Unary { operator, operand } => {
            write!(formatter, "{} {operand}", unary_name(*operator))
        }
        Operation::Binary {
            operator,
            left,
            right,
        } => write!(formatter, "{} {left}, {right}", binary_name(*operator)),
        Operation::Call {
            function,
            arguments,
        } => {
            write!(formatter, "call {function}(")?;
            for (index, argument) in arguments.iter().enumerate() {
                let separator = if index == 0 { "" } else { ", " };
                write!(formatter, "{separator}{argument}")?;
            }
            write!(formatter, ")")
        }
    }
}

const fn unary_name(operator: UnaryOperator) -> &'static str {
    match operator {
        UnaryOperator::Negate => "negate",
        UnaryOperator::Not => "not",
    }
}

const fn binary_name(operator: BinaryOperator) -> &'static str {
    match operator {
        BinaryOperator::Add => "add",
        BinaryOperator::Subtract => "subtract",
        BinaryOperator::Multiply => "multiply",
        BinaryOperator::Divide => "divide",
        BinaryOperator::Remainder => "remainder",
        BinaryOperator::Equal => "equal",
        BinaryOperator::NotEqual => "not_equal",
        BinaryOperator::Less => "less",
        BinaryOperator::LessEqual => "less_equal",
        BinaryOperator::Greater => "greater",
        BinaryOperator::GreaterEqual => "greater_equal",
    }
}
