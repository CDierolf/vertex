//! IR that the verifier accepts and lowering never makes, built by hand
//! and run: a block nothing reaches, a branch whose two ways are one block,
//! values named out of order, a jump back to the first block, a store to a
//! parameter's slot, and an entry that is not the first function. Each
//! expected status was written before the generator existed.

use super::{expected_of, image, interpreted, run};
use crate::ir::{
    BinaryOperator, Block, BlockId, Function, FunctionId, Instruction, Operation, Program, SlotId,
    Terminator, Type, ValueId,
};

fn define(result: usize, operation: Operation) -> Instruction {
    Instruction::Define {
        result: ValueId(result),
        operation,
    }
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

fn block(instructions: Vec<Instruction>, terminator: Terminator) -> Block {
    Block {
        instructions,
        terminator,
    }
}

fn main_with(slots: Vec<Type>, blocks: Vec<Block>) -> Function {
    Function {
        name: "main".to_owned(),
        parameter_count: 0,
        return_type: Type::I64,
        slots,
        blocks,
    }
}

/// Runs a hand-built program and requires `status` with nothing on
/// standard error, from the machine and from the interpreter.
fn assert_returns(program: &Program, status: i32) {
    assert_eq!(expected_of(interpreted(program)), Some((status, "")));
    run(&image(program)).assert_exits(status, "", &program.to_string());
}

#[test]
#[cfg_attr(
    not(all(target_os = "linux", target_arch = "x86_64")),
    ignore = "requires Linux x86-64 to execute the emitted ELF"
)]
fn a_block_nothing_reaches_is_emitted_and_never_runs() {
    // Block 1 loads a slot nothing stores to and divides by zero.
    let main = main_with(
        vec![Type::I64],
        vec![
            block(
                vec![define(0, Operation::Integer(5))],
                Terminator::Return(ValueId(0)),
            ),
            block(
                vec![
                    define(1, Operation::Load(SlotId(0))),
                    define(2, Operation::Integer(0)),
                    binary(3, BinaryOperator::Divide, 1, 2),
                ],
                Terminator::Return(ValueId(3)),
            ),
        ],
    );
    let program = Program {
        functions: vec![main],
        entry: FunctionId(0),
    };
    assert_returns(&program, 5);
}

#[test]
#[cfg_attr(
    not(all(target_os = "linux", target_arch = "x86_64")),
    ignore = "requires Linux x86-64 to execute the emitted ELF"
)]
fn a_branch_whose_two_ways_are_one_block() {
    let main = main_with(
        Vec::new(),
        vec![
            block(
                vec![define(0, Operation::Boolean(true))],
                Terminator::Branch {
                    condition: ValueId(0),
                    if_true: BlockId(1),
                    if_false: BlockId(1),
                },
            ),
            block(
                vec![define(1, Operation::Integer(9))],
                Terminator::Return(ValueId(1)),
            ),
        ],
    );
    let program = Program {
        functions: vec![main],
        entry: FunctionId(0),
    };
    assert_returns(&program, 9);
}

#[test]
#[cfg_attr(
    not(all(target_os = "linux", target_arch = "x86_64")),
    ignore = "requires Linux x86-64 to execute the emitted ELF"
)]
fn values_named_in_any_order() {
    let main = main_with(
        Vec::new(),
        vec![block(
            vec![
                define(2, Operation::Integer(40)),
                define(1, Operation::Integer(2)),
                binary(0, BinaryOperator::Subtract, 2, 1),
            ],
            Terminator::Return(ValueId(0)),
        )],
    );
    let program = Program {
        functions: vec![main],
        entry: FunctionId(0),
    };
    assert_returns(&program, 38);
}

/// `count` loops by jumping back to its first block and counts its
/// parameter's slot down to zero. Were the first block's label before the
/// code that saves the parameters, each jump would copy RDI into the slot
/// again and the loop would not end.
#[test]
#[cfg_attr(
    not(all(target_os = "linux", target_arch = "x86_64")),
    ignore = "requires Linux x86-64 to execute the emitted ELF"
)]
fn a_jump_back_to_the_first_block_and_a_store_to_a_parameter() {
    let count = Function {
        name: "count".to_owned(),
        parameter_count: 1,
        return_type: Type::I64,
        slots: vec![Type::I64, Type::I64],
        blocks: vec![
            block(
                vec![
                    define(0, Operation::Load(SlotId(0))),
                    define(1, Operation::Integer(0)),
                    binary(2, BinaryOperator::Equal, 0, 1),
                ],
                Terminator::Branch {
                    condition: ValueId(2),
                    if_true: BlockId(2),
                    if_false: BlockId(1),
                },
            ),
            block(
                vec![
                    define(3, Operation::Load(SlotId(0))),
                    define(4, Operation::Integer(1)),
                    binary(5, BinaryOperator::Subtract, 3, 4),
                    Instruction::Store {
                        slot: SlotId(0),
                        value: ValueId(5),
                    },
                ],
                Terminator::Jump(BlockId(0)),
            ),
            block(
                vec![
                    define(6, Operation::Load(SlotId(0))),
                    define(7, Operation::Integer(42)),
                    binary(8, BinaryOperator::Add, 6, 7),
                ],
                Terminator::Return(ValueId(8)),
            ),
        ],
    };
    // The entry is the second function.
    let main = main_with(
        Vec::new(),
        vec![block(
            vec![
                define(0, Operation::Integer(5)),
                define(
                    1,
                    Operation::Call {
                        function: FunctionId(0),
                        arguments: vec![ValueId(0)],
                    },
                ),
            ],
            Terminator::Return(ValueId(1)),
        )],
    );
    let program = Program {
        functions: vec![count, main],
        entry: FunctionId(1),
    };
    assert_returns(&program, 42);
}
