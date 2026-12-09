//! An interpreter of the IR, by the rules in the documentation of
//! [`crate::ir`], for tests that compare what a program does in two forms:
//! the source and its IR here, the IR and its machine code in code
//! generation. It is compiled only for tests.
//!
//! An `i64` and a `Bool` are both kept as an `i64`, a `Bool` as 0 or 1.
//! Calls are followed on the stack of the thread, so their depth is
//! bounded ([`MAX_CALL_DEPTH`]).

use crate::ir::{
    BinaryOperator, FunctionId, Instruction, Operation, Program, Terminator, UnaryOperator,
    Verified,
};

/// How a run of a program ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Outcome {
    /// The entry function returned this.
    Returned(i64),
    /// The trap of a division or a remainder by zero.
    DivisionByZero,
    /// The trap of the least integer divided by `-1`.
    DivisionOverflow,
    /// The run was stopped: too many steps, or calls too deep.
    Unfinished,
}

/// Why a run stops before the entry function returns.
#[derive(Debug, Clone, Copy)]
pub(super) enum Stop {
    DivisionByZero,
    DivisionOverflow,
    Unfinished,
}

impl From<Result<i64, Stop>> for Outcome {
    fn from(result: Result<i64, Stop>) -> Self {
        match result {
            Ok(value) => Outcome::Returned(value),
            Err(Stop::DivisionByZero) => Outcome::DivisionByZero,
            Err(Stop::DivisionOverflow) => Outcome::DivisionOverflow,
            Err(Stop::Unfinished) => Outcome::Unfinished,
        }
    }
}

/// The deepest chain of calls that is followed. A run that calls deeper
/// is [`Outcome::Unfinished`].
pub(crate) const MAX_CALL_DEPTH: usize = 48;

/// Division by the rules of specification sections 5.1 and 5.2.
pub(super) fn divide(dividend: i64, divisor: i64) -> Result<i64, Stop> {
    match (dividend, divisor) {
        (_, 0) => Err(Stop::DivisionByZero),
        (i64::MIN, -1) => Err(Stop::DivisionOverflow),
        _ => Ok(dividend / divisor),
    }
}

/// The remainder by the rules of specification sections 5.1 and 5.2.
pub(super) fn remainder(dividend: i64, divisor: i64) -> Result<i64, Stop> {
    match (dividend, divisor) {
        (_, 0) => Err(Stop::DivisionByZero),
        (_, -1) => Ok(0),
        _ => Ok(dividend % divisor),
    }
}

/// Runs a verified program from its entry, for at most `steps` instructions
/// and terminators.
pub(crate) fn run(program: Verified<'_>, steps: u64) -> Outcome {
    let program = program.program();
    let mut machine = Machine { program, steps };
    machine.call(program.entry, &[], 0).into()
}

struct Machine<'a> {
    program: &'a Program,
    steps: u64,
}

impl Machine<'_> {
    fn step(&mut self) -> Result<(), Stop> {
        self.steps = self.steps.checked_sub(1).ok_or(Stop::Unfinished)?;
        Ok(())
    }

    fn call(&mut self, function: FunctionId, arguments: &[i64], depth: usize) -> Result<i64, Stop> {
        if depth > MAX_CALL_DEPTH {
            return Err(Stop::Unfinished);
        }
        let function = &self.program.functions[function.0];
        let mut slots = vec![0; function.slots.len()];
        slots[..arguments.len()].copy_from_slice(arguments);
        let mut values = vec![0; function.value_count()];
        let mut block = &function.blocks[0];
        loop {
            for instruction in &block.instructions {
                self.step()?;
                match instruction {
                    Instruction::Store { slot, value } => slots[slot.0] = values[value.0],
                    Instruction::Define { result, operation } => {
                        values[result.0] = match operation {
                            Operation::Integer(value) => *value,
                            Operation::Boolean(value) => i64::from(*value),
                            Operation::Load(slot) => slots[slot.0],
                            Operation::Unary { operator, operand } => match operator {
                                UnaryOperator::Negate => values[operand.0].wrapping_neg(),
                                UnaryOperator::Not => i64::from(values[operand.0] == 0),
                            },
                            Operation::Binary {
                                operator,
                                left,
                                right,
                            } => binary(*operator, values[left.0], values[right.0])?,
                            Operation::Call {
                                function,
                                arguments,
                            } => {
                                let arguments: Vec<i64> =
                                    arguments.iter().map(|value| values[value.0]).collect();
                                self.call(*function, &arguments, depth + 1)?
                            }
                        };
                    }
                }
            }
            self.step()?;
            let next = match &block.terminator {
                Terminator::Return(value) => return Ok(values[value.0]),
                Terminator::Jump(target) => target,
                Terminator::Branch {
                    condition,
                    if_true,
                    if_false,
                } => {
                    if values[condition.0] == 0 {
                        if_false
                    } else {
                        if_true
                    }
                }
            };
            block = &function.blocks[next.0];
        }
    }
}

fn binary(operator: BinaryOperator, left: i64, right: i64) -> Result<i64, Stop> {
    Ok(match operator {
        BinaryOperator::Add => left.wrapping_add(right),
        BinaryOperator::Subtract => left.wrapping_sub(right),
        BinaryOperator::Multiply => left.wrapping_mul(right),
        BinaryOperator::Divide => divide(left, right)?,
        BinaryOperator::Remainder => remainder(left, right)?,
        BinaryOperator::Equal => i64::from(left == right),
        BinaryOperator::NotEqual => i64::from(left != right),
        BinaryOperator::Less => i64::from(left < right),
        BinaryOperator::LessEqual => i64::from(left <= right),
        BinaryOperator::Greater => i64::from(left > right),
        BinaryOperator::GreaterEqual => i64::from(left >= right),
    })
}
