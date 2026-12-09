//! Programs the verifier accepts.

use super::*;
use BinaryOperator::{
    Add, Divide, Equal, Greater, GreaterEqual, Less, LessEqual, Multiply, NotEqual, Remainder,
    Subtract,
};

#[test]
fn the_smallest_program_is_accepted() {
    accepted(&main_only(&[], vec![block(vec![integer(0, 0)], ret(0))]));
}

#[test]
fn the_factorial_program_is_accepted() {
    accepted(&factorial());
}

#[test]
fn a_verified_program_is_the_program_that_was_checked() {
    let program = factorial();

    let verified = verify(&program).expect("the program is valid");

    assert!(std::ptr::eq(verified.program(), &program));
}

#[test]
fn every_operation_is_accepted_with_operands_of_its_types() {
    let arithmetic = [Add, Subtract, Multiply, Divide, Remainder];
    let ordering = [Less, LessEqual, Greater, GreaterEqual];
    let mut instructions = vec![integer(0, 7), integer(1, -3), boolean(2, true)];
    for operator in arithmetic
        .into_iter()
        .chain(ordering)
        .chain([Equal, NotEqual])
    {
        instructions.push(binary(instructions.len(), operator, 0, 1));
    }
    for operator in [Equal, NotEqual] {
        instructions.push(binary(instructions.len(), operator, 2, 2));
    }
    instructions.push(unary(instructions.len(), UnaryOperator::Negate, 0));
    instructions.push(unary(instructions.len(), UnaryOperator::Not, 2));

    accepted(&main_only(&[], vec![block(instructions, ret(0))]));
}

#[test]
fn a_call_passes_arguments_of_the_parameter_types_and_gives_the_return_type() {
    let main = function(
        "main",
        &[],
        I64,
        &[],
        vec![block(
            vec![
                integer(0, 1),
                boolean(1, false),
                call(2, 1, &[0, 1]),
                unary(3, UnaryOperator::Not, 2),
                call(4, 0, &[]),
            ],
            ret(4),
        )],
    );
    let other = function(
        "other",
        &[I64, BOOL],
        BOOL,
        &[],
        vec![block(vec![load(0, 1)], ret(0))],
    );

    accepted(&program(vec![main, other]));
}

#[test]
fn a_value_may_be_used_several_times_and_a_result_may_be_left_unused() {
    accepted(&main_only(
        &[],
        vec![block(
            vec![integer(0, 2), binary(1, Multiply, 0, 0), call(2, 0, &[])],
            ret(1),
        )],
    ));
}

#[test]
fn the_names_of_values_need_not_follow_the_order_of_the_instructions() {
    accepted(&main_only(
        &[],
        vec![
            block(vec![integer(2, 1)], jump(1)),
            block(
                vec![integer(0, 1), unary(1, UnaryOperator::Negate, 0)],
                ret(1),
            ),
        ],
    ));
}

#[test]
fn a_loop_and_a_branch_with_one_target_are_accepted() {
    // s0 counts down from 3; block 1 is the head of the loop.
    accepted(&main_only(
        &[I64],
        vec![
            block(vec![integer(0, 3), store(0, 0)], jump(1)),
            block(
                vec![load(1, 0), integer(2, 0), binary(3, Greater, 1, 2)],
                branch(3, 2, 3),
            ),
            block(
                vec![
                    load(4, 0),
                    integer(5, 1),
                    binary(6, Subtract, 4, 5),
                    store(0, 6),
                ],
                jump(1),
            ),
            block(vec![boolean(7, true)], branch(7, 4, 4)),
            block(vec![load(8, 0)], ret(8)),
        ],
    ));
}

#[test]
fn the_first_block_may_be_the_target_of_a_jump() {
    accepted(&main_only(
        &[],
        vec![
            block(vec![boolean(0, true)], branch(0, 1, 0)),
            block(vec![integer(1, 1)], ret(1)),
        ],
    ));
}

#[test]
fn a_block_that_cannot_be_reached_is_accepted_when_its_types_are_right() {
    accepted(&main_only(
        &[I64],
        vec![
            block(vec![integer(0, 1)], ret(0)),
            block(vec![load(1, 0)], ret(1)),
        ],
    ));
}

#[test]
fn a_function_that_nothing_calls_is_accepted() {
    let unused = function(
        "unused",
        &[BOOL],
        BOOL,
        &[],
        vec![block(vec![load(0, 0)], ret(0))],
    );

    accepted(&beside_main(unused));
}

#[test]
fn the_entry_need_not_be_the_first_function() {
    let helper = function(
        "helper",
        &[I64],
        I64,
        &[],
        vec![block(vec![load(0, 0)], ret(0))],
    );
    let main = function(
        "main",
        &[],
        I64,
        &[],
        vec![block(vec![integer(0, 4), call(1, 0, &[0])], ret(1))],
    );

    accepted(&Program {
        functions: vec![helper, main],
        entry: FunctionId(1),
    });
}

#[test]
fn the_values_of_a_function_are_counted_by_its_defining_instructions() {
    let program = factorial();
    let stores_only = function(
        "stores",
        &[I64],
        I64,
        &[I64],
        vec![
            block(vec![load(0, 0), store(1, 0), store(1, 0)], jump(1)),
            block(vec![load(1, 1)], ret(1)),
        ],
    );

    assert_eq!(program.functions[0].value_count(), 2);
    assert_eq!(program.functions[1].value_count(), 10);
    assert_eq!(stores_only.value_count(), 2);
    assert_eq!(function("none", &[], I64, &[], vec![]).value_count(), 0);
}

#[test]
fn the_parameters_of_a_function_are_its_first_slots() {
    let both = function("both", &[I64, BOOL], I64, &[BOOL, I64], vec![]);

    assert_eq!(both.parameters(), [I64, BOOL]);
    assert_eq!(both.slots, [I64, BOOL, BOOL, I64]);
}
