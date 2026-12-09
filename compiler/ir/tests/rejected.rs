//! One program for each rule of the verifier, broken once.

use super::*;
use BinaryOperator::{Add, Divide, Equal, Less, NotEqual};

fn wrong(expected: Type, found: Type) -> Problem {
    Problem::WrongType { expected, found }
}

#[test]
fn a_program_without_functions_has_no_entry() {
    let empty = Program {
        functions: vec![],
        entry: FunctionId(0),
    };

    assert_eq!(
        only_error(&empty),
        error(Place::Program, Problem::UnknownEntry)
    );
}

#[test]
fn an_entry_beyond_the_functions_is_rejected() {
    let mut program = factorial();
    program.entry = FunctionId(2);

    assert_eq!(
        only_error(&program),
        error(Place::Program, Problem::UnknownEntry)
    );
}

#[test]
fn the_entry_takes_no_argument() {
    let mut program = factorial();
    program.entry = FunctionId(1);

    assert_eq!(
        only_error(&program),
        error(Place::Program, Problem::EntrySignature)
    );
}

#[test]
fn the_entry_returns_an_integer() {
    let main = function(
        "main",
        &[],
        BOOL,
        &[],
        vec![block(vec![boolean(0, true)], ret(0))],
    );

    assert_eq!(
        only_error(&program(vec![main])),
        error(Place::Program, Problem::EntrySignature)
    );
}

#[test]
fn two_functions_with_one_name_are_rejected_at_the_later_one() {
    let mut program = factorial();
    program.functions[1].name = "main".to_string();

    assert_eq!(
        only_error(&program),
        error(Place::Function(FunctionId(1)), Problem::DuplicateName)
    );
}

#[test]
fn a_function_needs_a_slot_for_each_parameter() {
    let mut short = function(
        "short",
        &[I64],
        I64,
        &[],
        vec![block(vec![integer(0, 1)], ret(0))],
    );
    short.parameter_count = 2;

    assert_eq!(
        only_error(&beside_main(short)),
        error(
            Place::Function(FunctionId(1)),
            Problem::MissingParameterSlots
        )
    );
}

#[test]
fn a_function_needs_a_block() {
    let empty = function("empty", &[], I64, &[], vec![]);

    assert_eq!(
        only_error(&beside_main(empty)),
        error(Place::Function(FunctionId(1)), Problem::NoBlocks)
    );
}

#[test]
fn a_result_is_named_below_the_number_of_values_of_its_function() {
    let program = main_only(&[], vec![block(vec![integer(0, 1), integer(2, 1)], ret(0))]);

    assert_eq!(
        only_error(&program),
        error(at(0, 0, 1), Problem::ResultOutOfRange(ValueId(2)))
    );
}

#[test]
fn a_result_name_is_given_once_in_a_block() {
    let program = main_only(&[], vec![block(vec![integer(0, 1), integer(0, 2)], ret(0))]);

    assert_eq!(
        only_error(&program),
        error(at(0, 0, 1), Problem::DuplicateResult(ValueId(0)))
    );
}

#[test]
fn a_result_name_is_given_once_in_a_function() {
    let program = main_only(
        &[],
        vec![
            block(vec![integer(0, 1)], jump(1)),
            block(vec![integer(0, 2)], ret(0)),
        ],
    );

    assert_eq!(
        only_error(&program),
        error(at(0, 1, 0), Problem::DuplicateResult(ValueId(0)))
    );
}

#[test]
fn two_functions_may_use_the_same_result_names() {
    accepted(&factorial());
}

#[test]
fn an_operand_that_nothing_defines_is_rejected() {
    let program = main_only(
        &[],
        vec![block(vec![unary(0, UnaryOperator::Negate, 1)], ret(0))],
    );

    assert_eq!(
        only_error(&program),
        error(at(0, 0, 0), Problem::UndefinedValue(ValueId(1)))
    );
}

#[test]
fn an_operand_defined_later_in_the_block_is_rejected() {
    let program = main_only(
        &[],
        vec![block(
            vec![unary(0, UnaryOperator::Negate, 1), integer(1, 1)],
            ret(0),
        )],
    );

    assert_eq!(
        only_error(&program),
        error(at(0, 0, 0), Problem::UndefinedValue(ValueId(1)))
    );
}

#[test]
fn an_instruction_cannot_use_its_own_result() {
    let program = main_only(
        &[],
        vec![block(vec![unary(0, UnaryOperator::Negate, 0)], ret(0))],
    );

    assert_eq!(
        only_error(&program),
        error(at(0, 0, 0), Problem::UndefinedValue(ValueId(0)))
    );
}

#[test]
fn a_value_of_another_block_is_rejected_even_when_that_block_always_runs_first() {
    let program = main_only(
        &[],
        vec![
            block(vec![integer(0, 1)], jump(1)),
            block(vec![unary(1, UnaryOperator::Negate, 0)], ret(1)),
        ],
    );

    assert_eq!(
        only_error(&program),
        error(at(0, 1, 0), Problem::UndefinedValue(ValueId(0)))
    );
}

#[test]
fn every_place_that_uses_a_value_needs_it_defined() {
    let undefined = Problem::UndefinedValue(ValueId(9));
    let cases = [
        (vec![binary(1, Add, 9, 0)], ret(0), at(0, 0, 1)),
        (vec![binary(1, Add, 0, 9)], ret(0), at(0, 0, 1)),
        (vec![call(1, 1, &[9])], ret(0), at(0, 0, 1)),
        (vec![store(0, 9)], ret(0), at(0, 0, 1)),
        (vec![], ret(9), at_end(0, 0)),
        (vec![], branch(9, 0, 0), at_end(0, 0)),
    ];
    for (rest, terminator, place) in cases {
        let mut instructions = vec![integer(0, 1)];
        instructions.extend(rest);
        let main = function(
            "main",
            &[],
            I64,
            &[I64],
            vec![block(instructions, terminator)],
        );
        let identity = function(
            "identity",
            &[I64],
            I64,
            &[],
            vec![block(vec![load(0, 0)], ret(0))],
        );

        assert_eq!(
            only_error(&program(vec![main, identity])),
            error(place, undefined)
        );
    }
}

#[test]
fn a_load_or_a_store_names_a_slot_of_the_function() {
    let loading = main_only(&[I64], vec![block(vec![integer(0, 1), load(1, 1)], ret(0))]);
    let storing = main_only(
        &[I64],
        vec![block(vec![integer(0, 1), store(1, 0)], ret(0))],
    );

    assert_eq!(
        only_error(&loading),
        error(at(0, 0, 1), Problem::UnknownSlot(SlotId(1)))
    );
    assert_eq!(
        only_error(&storing),
        error(at(0, 0, 1), Problem::UnknownSlot(SlotId(1)))
    );
}

#[test]
fn a_terminator_names_blocks_of_the_function() {
    let unknown = Problem::UnknownBlock(BlockId(1));
    for terminator in [jump(1), branch(0, 1, 0), branch(0, 0, 1)] {
        let program = main_only(&[], vec![block(vec![boolean(0, true)], terminator)]);

        assert_eq!(only_error(&program), error(at_end(0, 0), unknown));
    }
}

#[test]
fn a_call_names_a_function_of_the_program() {
    let program = main_only(
        &[],
        vec![block(vec![integer(0, 1), call(1, 1, &[0])], ret(0))],
    );

    assert_eq!(
        only_error(&program),
        error(at(0, 0, 1), Problem::UnknownFunction(FunctionId(1)))
    );
}

#[test]
fn a_call_passes_as_many_arguments_as_there_are_parameters() {
    for (arguments, found) in [(&[][..], 0), (&[0, 0][..], 2)] {
        let mut program = factorial();
        program.functions[0].blocks[0].instructions[1] = call(1, 1, arguments);

        assert_eq!(
            only_error(&program),
            error(
                at(0, 0, 1),
                Problem::WrongArgumentCount { expected: 1, found }
            )
        );
    }
}

#[test]
fn an_argument_has_the_type_of_its_parameter() {
    let mut program = factorial();
    program.functions[0].blocks[0].instructions[0] = boolean(0, true);

    assert_eq!(only_error(&program), error(at(0, 0, 1), wrong(I64, BOOL)));
}

#[test]
fn the_result_of_a_call_has_the_return_type_of_the_function_called() {
    let main = function(
        "main",
        &[],
        I64,
        &[],
        vec![block(vec![call(0, 1, &[])], ret(0))],
    );
    let truth = function(
        "truth",
        &[],
        BOOL,
        &[],
        vec![block(vec![boolean(0, true)], ret(0))],
    );

    assert_eq!(
        only_error(&program(vec![main, truth])),
        error(at_end(0, 0), wrong(I64, BOOL))
    );
}

#[test]
fn an_operator_takes_operands_of_its_types() {
    // v0 is an integer and v1 a Bool; the instruction under test defines v2.
    let cases = [
        (unary(2, UnaryOperator::Negate, 1), wrong(I64, BOOL)),
        (unary(2, UnaryOperator::Not, 0), wrong(BOOL, I64)),
        (binary(2, Add, 1, 0), wrong(I64, BOOL)),
        (binary(2, Divide, 0, 1), wrong(I64, BOOL)),
        (binary(2, Less, 1, 0), wrong(I64, BOOL)),
        (binary(2, Less, 0, 1), wrong(I64, BOOL)),
        (binary(2, Equal, 0, 1), wrong(I64, BOOL)),
        (binary(2, NotEqual, 1, 0), wrong(BOOL, I64)),
    ];
    for (instruction, problem) in cases {
        let program = main_only(
            &[],
            vec![block(
                vec![integer(0, 1), boolean(1, true), instruction],
                ret(0),
            )],
        );

        assert_eq!(only_error(&program), error(at(0, 0, 2), problem));
    }
}

#[test]
fn an_operator_gives_a_result_of_its_type() {
    // The store shows the type of v2: a comparison gives a Bool and the
    // arithmetic an integer, whatever the operands are.
    let cases = [
        (binary(2, Less, 0, 0), 0, wrong(I64, BOOL)),
        (binary(2, Equal, 0, 0), 0, wrong(I64, BOOL)),
        (binary(2, Add, 0, 0), 1, wrong(BOOL, I64)),
        (unary(2, UnaryOperator::Negate, 0), 1, wrong(BOOL, I64)),
        (unary(2, UnaryOperator::Not, 1), 0, wrong(I64, BOOL)),
        (integer(2, 1), 1, wrong(BOOL, I64)),
        (boolean(2, true), 0, wrong(I64, BOOL)),
        (load(2, 1), 0, wrong(I64, BOOL)),
    ];
    for (instruction, slot, problem) in cases {
        let program = main_only(
            &[I64, BOOL],
            vec![block(
                vec![
                    integer(0, 1),
                    boolean(1, true),
                    store(1, 1),
                    instruction,
                    store(slot, 2),
                ],
                ret(0),
            )],
        );

        assert_eq!(only_error(&program), error(at(0, 0, 4), problem));
    }
}

#[test]
fn a_branch_tests_a_bool() {
    let program = main_only(&[], vec![block(vec![integer(0, 1)], branch(0, 0, 0))]);

    assert_eq!(only_error(&program), error(at_end(0, 0), wrong(BOOL, I64)));
}

#[test]
fn a_return_gives_a_value_of_the_return_type() {
    let program = main_only(&[], vec![block(vec![boolean(0, true)], ret(0))]);

    assert_eq!(only_error(&program), error(at_end(0, 0), wrong(I64, BOOL)));
}

#[test]
fn types_are_checked_in_a_block_that_cannot_be_reached() {
    let program = main_only(
        &[],
        vec![
            block(vec![integer(0, 1)], ret(0)),
            block(vec![boolean(1, true)], ret(1)),
        ],
    );

    assert_eq!(only_error(&program), error(at_end(0, 1), wrong(I64, BOOL)));
}

#[test]
fn a_value_whose_definition_is_wrong_causes_no_second_error() {
    let program = main_only(
        &[],
        vec![block(
            vec![integer(0, 1), load(1, 5), unary(2, UnaryOperator::Not, 1)],
            ret(0),
        )],
    );

    assert_eq!(
        only_error(&program),
        error(at(0, 0, 1), Problem::UnknownSlot(SlotId(5)))
    );
}

#[test]
fn every_broken_rule_is_reported_in_the_order_of_the_program() {
    let main = function(
        "main",
        &[],
        I64,
        &[],
        vec![
            block(vec![boolean(0, true)], branch(0, 1, 7)),
            block(vec![integer(1, 1), store(3, 1)], ret(0)),
        ],
    );
    let twin = function("main", &[], I64, &[], vec![]);

    assert_eq!(
        errors(&program(vec![main, twin])),
        [
            error(Place::Function(FunctionId(1)), Problem::DuplicateName),
            error(at_end(0, 0), Problem::UnknownBlock(BlockId(7))),
            error(at(0, 1, 1), Problem::UnknownSlot(SlotId(3))),
            error(at_end(0, 1), Problem::UndefinedValue(ValueId(0))),
            error(Place::Function(FunctionId(1)), Problem::NoBlocks),
        ]
    );
}
