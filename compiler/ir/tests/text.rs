//! The textual form of a program and of an error.

use super::*;

const FACTORIAL_TEXT: &str = "\
entry f0

fn f0 main() -> i64 {
  b0:
    v0 = integer 5
    v1 = call f1(v0)
    return v1
}

fn f1 factorial(s0: i64) -> i64 {
  b0:
    v0 = load s0
    v1 = integer 1
    v2 = less_equal v0, v1
    branch v2, b1, b2
  b1:
    v3 = integer 1
    return v3
  b2:
    v4 = load s0
    v5 = load s0
    v6 = integer 1
    v7 = subtract v5, v6
    v8 = call f1(v7)
    v9 = multiply v4, v8
    return v9
}
";

#[test]
fn the_factorial_program_is_printed_like_this() {
    assert_eq!(factorial().to_string(), FACTORIAL_TEXT);
}

#[test]
fn every_construct_has_its_own_spelling() {
    use BinaryOperator::{
        Add, Divide, Equal, Greater, GreaterEqual, Less, LessEqual, Multiply, NotEqual, Remainder,
        Subtract,
    };
    let mut instructions = vec![
        integer(0, -9_223_372_036_854_775_808),
        boolean(1, true),
        boolean(2, false),
        store(2, 0),
        load(3, 2),
        unary(4, UnaryOperator::Negate, 0),
        unary(5, UnaryOperator::Not, 1),
        call(6, 0, &[1, 0]),
        call(7, 1, &[]),
    ];
    let operators = [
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
    for operator in operators {
        instructions.push(binary(instructions.len() - 1, operator, 0, 3));
    }
    let all = function(
        "all",
        &[BOOL, I64],
        BOOL,
        &[I64, BOOL],
        vec![block(instructions, jump(1)), block(vec![], ret(1))],
    );

    let text = program(vec![all]).to_string();

    assert_eq!(
        text,
        "\
entry f0

fn f0 all(s0: Bool, s1: i64) -> Bool {
    slot s2: i64
    slot s3: Bool
  b0:
    v0 = integer -9223372036854775808
    v1 = boolean true
    v2 = boolean false
    store s2, v0
    v3 = load s2
    v4 = negate v0
    v5 = not v1
    v6 = call f0(v1, v0)
    v7 = call f1()
    v8 = add v0, v3
    v9 = subtract v0, v3
    v10 = multiply v0, v3
    v11 = divide v0, v3
    v12 = remainder v0, v3
    v13 = equal v0, v3
    v14 = not_equal v0, v3
    v15 = less v0, v3
    v16 = less_equal v0, v3
    v17 = greater v0, v3
    v18 = greater_equal v0, v3
    jump b1
  b1:
    return v1
}
"
    );
}

#[test]
fn a_program_without_functions_is_printed_as_its_entry_alone() {
    let empty = Program {
        functions: vec![],
        entry: FunctionId(3),
    };

    assert_eq!(empty.to_string(), "entry f3\n");
}

#[test]
fn a_function_with_fewer_slots_than_parameters_says_how_many_are_missing() {
    let mut short = function("short", &[I64], I64, &[], vec![]);
    short.parameter_count = usize::MAX;

    assert_eq!(
        program(vec![short]).to_string(),
        format!(
            "entry f0\n\nfn f0 short(s0: i64, {} missing) -> i64 {{\n}}\n",
            usize::MAX - 1
        )
    );
}

#[test]
fn an_error_says_where_and_what() {
    let function = FunctionId(1);
    let block = BlockId(2);
    let cases = [
        (
            error(Place::Program, Problem::UnknownEntry),
            "program: the entry names no function",
        ),
        (
            error(Place::Program, Problem::EntrySignature),
            "program: the entry function must take no argument and return i64",
        ),
        (
            error(Place::Function(function), Problem::DuplicateName),
            "function f1: an earlier function has the same name",
        ),
        (
            error(Place::Function(function), Problem::MissingParameterSlots),
            "function f1: the function has fewer slots than parameters",
        ),
        (
            error(Place::Function(function), Problem::NoBlocks),
            "function f1: the function has no block",
        ),
        (
            error(at(1, 2, 3), Problem::ResultOutOfRange(ValueId(9))),
            "function f1, block b2, instruction 3: \
             the result name v9 is not below the number of values the function defines",
        ),
        (
            error(at(1, 2, 3), Problem::DuplicateResult(ValueId(4))),
            "function f1, block b2, instruction 3: \
             the result name v4 is already given earlier in the function",
        ),
        (
            error(at(1, 2, 3), Problem::UndefinedValue(ValueId(4))),
            "function f1, block b2, instruction 3: v4 is not defined earlier in this block",
        ),
        (
            error(at(1, 2, 3), Problem::UnknownSlot(SlotId(5))),
            "function f1, block b2, instruction 3: the function has no slot s5",
        ),
        (
            error(
                Place::Terminator { function, block },
                Problem::UnknownBlock(BlockId(6)),
            ),
            "function f1, block b2, terminator: the function has no block b6",
        ),
        (
            error(at(1, 2, 3), Problem::UnknownFunction(FunctionId(7))),
            "function f1, block b2, instruction 3: the program has no function f7",
        ),
        (
            error(
                at(1, 2, 3),
                Problem::WrongType {
                    expected: I64,
                    found: BOOL,
                },
            ),
            "function f1, block b2, instruction 3: \
             a value of type Bool is used where i64 is required",
        ),
        (
            error(
                at(1, 2, 3),
                Problem::WrongArgumentCount {
                    expected: 1,
                    found: 2,
                },
            ),
            "function f1, block b2, instruction 3: \
             the call passes 2 arguments and the function takes 1",
        ),
        (
            error(at(1, 2, 3), Problem::UninitializedSlot(SlotId(8))),
            "function f1, block b2, instruction 3: \
             slot s8 may be loaded before anything is stored in it",
        ),
    ];
    for (error, text) in cases {
        assert_eq!(error.to_string(), text);
    }
}
