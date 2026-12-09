//! The verifier and the text hold up on IR that breaks the rules in any
//! way at all: they finish, they do not panic, and they say the same thing
//! each time.

use super::*;
use BinaryOperator::{
    Add, Divide, Equal, Greater, GreaterEqual, Less, LessEqual, Multiply, NotEqual, Remainder,
    Subtract,
};

const OPERATORS: [BinaryOperator; 11] = [
    Add,
    Subtract,
    Multiply,
    Divide,
    Remainder,
    Equal,
    NotEqual,
    Less,
    LessEqual,
    Greater,
    GreaterEqual,
];

/// A number that is usually a valid index below `bound` and sometimes not.
fn index(random: &mut Random, bound: usize) -> usize {
    if random.chance(12) {
        bound + random.below(3)
    } else {
        random.below(bound.max(1))
    }
}

fn random_type(random: &mut Random) -> Type {
    if random.chance(3) { BOOL } else { I64 }
}

fn random_instruction(random: &mut Random, values: usize, slots: usize) -> Instruction {
    let result = index(random, values);
    let value = |random: &mut Random| index(random, values);
    match random.below(8) {
        0 => integer(result, -4),
        1 => boolean(result, true),
        2 => load(result, index(random, slots)),
        3 => store(index(random, slots), value(random)),
        4 => unary(result, UnaryOperator::Negate, value(random)),
        5 => unary(result, UnaryOperator::Not, value(random)),
        6 => {
            let operator = OPERATORS[random.below(OPERATORS.len())];
            binary(result, operator, value(random), value(random))
        }
        _ => {
            let arguments: Vec<usize> = (0..random.below(3)).map(|_| value(random)).collect();
            call(result, index(random, 3), &arguments)
        }
    }
}

fn random_function(random: &mut Random, name: usize) -> Function {
    let slots: Vec<Type> = (0..random.below(4)).map(|_| random_type(random)).collect();
    let blocks = random.below(5);
    let values = 6;
    let made = (0..blocks)
        .map(|_| {
            let instructions = (0..random.below(6))
                .map(|_| random_instruction(random, values, slots.len()))
                .collect();
            let terminator = match random.below(3) {
                0 => ret(index(random, values)),
                1 => jump(index(random, blocks)),
                _ => branch(
                    index(random, values),
                    index(random, blocks),
                    index(random, blocks),
                ),
            };
            block(instructions, terminator)
        })
        .collect();
    Function {
        name: format!("f{}", name % 3),
        parameter_count: index(random, slots.len()),
        return_type: random_type(random),
        slots,
        blocks: made,
    }
}

fn random_program(random: &mut Random) -> Program {
    let functions: Vec<Function> = (0..random.below(4))
        .map(|name| random_function(random, name))
        .collect();
    let entry = FunctionId(index(random, functions.len()));
    Program { functions, entry }
}

#[test]
fn any_program_is_checked_and_printed_without_a_panic_and_the_same_way_twice() {
    let mut random = Random(0xD1B5_4A32_D192_ED03);
    let (mut accepted, mut rejected) = (0, 0);
    for _ in 0..20_000 {
        let program = random_program(&mut random);

        let first = verify(&program).map(|_| ());
        let second = verify(&program).map(|_| ());
        let text = program.to_string();

        assert_eq!(first, second);
        assert_eq!(text, program.clone().to_string());
        assert!(text.starts_with("entry f"), "{text}");
        match first {
            Ok(()) => accepted += 1,
            Err(errors) => {
                rejected += 1;
                assert!(!errors.is_empty());
                for error in errors {
                    assert!(!error.to_string().is_empty());
                }
            }
        }
    }
    assert!(accepted >= 20, "only {accepted} programs were accepted");
    assert!(rejected >= 10_000, "only {rejected} programs were rejected");
}

#[test]
fn a_long_chain_of_blocks_costs_no_stack() {
    // 200,000 blocks, each jumping to the next, on a thread with a small
    // stack: a verifier that walked the blocks by recursion would overflow.
    let count = 200_000;
    let mut blocks: Vec<Block> = (1..count).map(|next| block(vec![], jump(next))).collect();
    blocks.push(block(vec![load(0, 0)], ret(0)));
    let program = main_only(&[I64], blocks);

    let found = std::thread::Builder::new()
        .name("small stack".to_string())
        .stack_size(256 * 1024)
        .spawn(move || errors(&program))
        .expect("the thread starts")
        .join()
        .expect("the verifier does not overflow the stack");

    assert_eq!(
        found,
        [error(
            at(0, count - 1, 0),
            Problem::UninitializedSlot(SlotId(0))
        )]
    );
}
