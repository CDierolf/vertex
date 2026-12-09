//! Tests of the IR: what the verifier accepts and rejects, and the text.
//!
//! The helpers here build IR by hand, one line for each instruction, so
//! that a test can also build IR that breaks a rule.

mod accepted;
mod bounded;
mod dense;
mod initialization;
mod rejected;
mod robustness;
mod text;

use super::{
    BinaryOperator, Block, BlockId, Function, FunctionId, Instruction, Operation, Place, Problem,
    Program, SlotId, Terminator, Type, UnaryOperator, ValueId, VerifyError, verify,
};

const I64: Type = Type::I64;
const BOOL: Type = Type::Bool;

fn define(result: usize, operation: Operation) -> Instruction {
    Instruction::Define {
        result: ValueId(result),
        operation,
    }
}

fn integer(result: usize, value: i64) -> Instruction {
    define(result, Operation::Integer(value))
}

fn boolean(result: usize, value: bool) -> Instruction {
    define(result, Operation::Boolean(value))
}

fn load(result: usize, slot: usize) -> Instruction {
    define(result, Operation::Load(SlotId(slot)))
}

fn unary(result: usize, operator: UnaryOperator, operand: usize) -> Instruction {
    define(
        result,
        Operation::Unary {
            operator,
            operand: ValueId(operand),
        },
    )
}

fn binary(result: usize, operator: BinaryOperator, left: usize, right: usize) -> Instruction {
    define(
        result,
        Operation::Binary {
            operator,
            left: ValueId(left),
            right: ValueId(right),
        },
    )
}

fn call(result: usize, function: usize, arguments: &[usize]) -> Instruction {
    define(
        result,
        Operation::Call {
            function: FunctionId(function),
            arguments: arguments.iter().copied().map(ValueId).collect(),
        },
    )
}

fn store(slot: usize, value: usize) -> Instruction {
    Instruction::Store {
        slot: SlotId(slot),
        value: ValueId(value),
    }
}

fn jump(block: usize) -> Terminator {
    Terminator::Jump(BlockId(block))
}

fn branch(condition: usize, if_true: usize, if_false: usize) -> Terminator {
    Terminator::Branch {
        condition: ValueId(condition),
        if_true: BlockId(if_true),
        if_false: BlockId(if_false),
    }
}

fn ret(value: usize) -> Terminator {
    Terminator::Return(ValueId(value))
}

fn block(instructions: Vec<Instruction>, terminator: Terminator) -> Block {
    Block {
        instructions,
        terminator,
    }
}

/// A function whose slots are its parameters followed by `locals`.
fn function(
    name: &str,
    parameters: &[Type],
    return_type: Type,
    locals: &[Type],
    blocks: Vec<Block>,
) -> Function {
    Function {
        name: name.to_string(),
        parameter_count: parameters.len(),
        return_type,
        slots: [parameters, locals].concat(),
        blocks,
    }
}

/// A program that starts with its first function.
fn program(functions: Vec<Function>) -> Program {
    Program {
        functions,
        entry: FunctionId(0),
    }
}

/// A program of one function, `main`, with these local slots and blocks.
fn main_only(locals: &[Type], blocks: Vec<Block>) -> Program {
    program(vec![function("main", &[], I64, locals, blocks)])
}

/// A `main` that returns 0, beside the function under test, which is
/// function 1. `main` does not call it, so this is for tests of what is
/// inside that function.
fn beside_main(other: Function) -> Program {
    let main = function(
        "main",
        &[],
        I64,
        &[],
        vec![block(vec![integer(0, 0)], ret(0))],
    );
    program(vec![main, other])
}

/// The factorial program of `examples/factorial.vtx`, lowered by hand.
fn factorial() -> Program {
    let main = function(
        "main",
        &[],
        I64,
        &[],
        vec![block(vec![integer(0, 5), call(1, 1, &[0])], ret(1))],
    );
    let entry = block(
        vec![
            load(0, 0),
            integer(1, 1),
            binary(2, BinaryOperator::LessEqual, 0, 1),
        ],
        branch(2, 1, 2),
    );
    let base = block(vec![integer(3, 1)], ret(3));
    let step = block(
        vec![
            load(4, 0),
            load(5, 0),
            integer(6, 1),
            binary(7, BinaryOperator::Subtract, 5, 6),
            call(8, 1, &[7]),
            binary(9, BinaryOperator::Multiply, 4, 8),
        ],
        ret(9),
    );
    let factorial = function("factorial", &[I64], I64, &[], vec![entry, base, step]);
    program(vec![main, factorial])
}

fn accepted(program: &Program) {
    if let Err(errors) = verify(program) {
        panic!("rejected: {errors:?}\n{program}");
    }
}

fn errors(program: &Program) -> Vec<VerifyError> {
    match verify(program) {
        Ok(_) => panic!("accepted:\n{program}"),
        Err(errors) => errors,
    }
}

/// The one error of a program that breaks one rule once.
fn only_error(program: &Program) -> VerifyError {
    let errors = errors(program);
    assert_eq!(errors.len(), 1, "{errors:?}\n{program}");
    errors[0]
}

fn at(function: usize, block: usize, index: usize) -> Place {
    Place::Instruction {
        function: FunctionId(function),
        block: BlockId(block),
        index,
    }
}

fn at_end(function: usize, block: usize) -> Place {
    Place::Terminator {
        function: FunctionId(function),
        block: BlockId(block),
    }
}

fn error(place: Place, problem: Problem) -> VerifyError {
    VerifyError { place, problem }
}

/// A small deterministic generator, so that a failure can be reproduced.
struct Random(u64);

impl Random {
    fn below(&mut self, bound: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        usize::try_from(self.0 % 1_000_003).expect("the remainder fits") % bound
    }

    fn chance(&mut self, one_in: usize) -> bool {
        self.below(one_in) == 0
    }
}
