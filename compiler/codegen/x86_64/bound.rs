//! The premises and the bound of ADR-0009 as tests (its "Validation").
//!
//! The record limits a source file to 16 MiB because no source can then
//! reach a limit of code generation: that needs more than 128 bytes of code
//! or more than 16 slots and values for each byte of source, and the
//! record's bound is 63.5 and 2. The bound rests on the largest encoding of
//! each item of the IR, in the table under "How much code a byte of source
//! can make". These tests hold code generation to that table, and hold
//! whole programs to at most [`CODE_PER_BYTE`] bytes of code and
//! [`CELLS_PER_BYTE`] slots and values for each byte of source, so that a
//! change that spends the margin fails here and not in a user's build.

use super::{Code, generate};
use crate::ir::lower::lower;
use crate::ir::{
    BinaryOperator, Block, BlockId, Function, FunctionId, Instruction, Operation, Program, SlotId,
    Terminator, Type, UnaryOperator, ValueId, verify,
};
use crate::{lexer, parser, semantic};

/// Bytes of code a byte of source may make, by the record's bound rounded
/// up: half of the 128 at which code generation could fail at the limit.
pub(crate) const CODE_PER_BYTE: usize = 64;

/// Slots and values a byte of source may make: a quarter of the 16 at which
/// a frame could be too large at the limit.
pub(crate) const CELLS_PER_BYTE: usize = 4;

/// Code that does not depend on the source: the start code, the trap
/// routines and their data.
pub(crate) const CONSTANT: usize = 512;

/// The slots and values of every function of `program`, added up.
pub(crate) fn cells(program: &Program) -> usize {
    program
        .functions
        .iter()
        .map(|function| function.slots.len() + function.value_count())
        .sum()
}

/// Whether a program made from `source_bytes` bytes of source keeps the
/// bound: at most [`CODE_PER_BYTE`] bytes of code for each byte and
/// [`CONSTANT`], and at most [`CELLS_PER_BYTE`] slots and values for each.
pub(crate) fn within_bound(
    source_bytes: usize,
    program: &Program,
    code: &Code,
) -> Result<(), String> {
    let most_code = CODE_PER_BYTE * source_bytes + CONSTANT;
    let most_cells = CELLS_PER_BYTE * source_bytes;
    let (made, cells) = (code.bytes.len(), cells(program));
    if made > most_code || cells > most_cells {
        return Err(format!(
            "{source_bytes} bytes of source made {made} bytes of code (at most {most_code}) \
             and {cells} slots and values (at most {most_cells})"
        ));
    }
    Ok(())
}

/// The IR and the code of a source program the front end accepts.
fn compiled(source: &str) -> (Program, Code) {
    let tokens = lexer::lex(source.as_bytes()).expect("lexed");
    let tree = parser::parse(&tokens).unwrap_or_else(|errors| panic!("{errors:?}"));
    let checked = semantic::check(&tree).unwrap_or_else(|errors| panic!("{errors:?}"));
    let program = lower(&checked).program;
    let code = generate(verify(&program).expect("verified")).expect("generated");
    (program, code)
}

// ---------------------------------------------------------------------
// The premises: the largest encoding of each item, measured by difference.
// ---------------------------------------------------------------------

fn define(result: usize, operation: Operation) -> Instruction {
    Instruction::Define {
        result: ValueId(result),
        operation,
    }
}

fn integer(result: usize) -> Instruction {
    define(result, Operation::Integer(-1))
}

fn boolean(result: usize) -> Instruction {
    define(result, Operation::Boolean(true))
}

fn returning(instructions: Vec<Instruction>, value: usize) -> Block {
    Block {
        instructions,
        terminator: Terminator::Return(ValueId(value)),
    }
}

/// A function returning `i64` with `parameters` parameters of `i64`, which
/// are its first slots, and `extra` more slots.
fn function(name: &str, parameters: usize, extra: usize, blocks: Vec<Block>) -> Function {
    Function {
        name: name.to_owned(),
        parameter_count: parameters,
        return_type: Type::I64,
        slots: vec![Type::I64; parameters + extra],
        blocks,
    }
}

/// The bytes of code of the first of `functions`, in a program where a
/// last function `main` is the entry.
fn size_of_first(mut functions: Vec<Function>) -> usize {
    functions.push(function("main", 0, 0, vec![returning(vec![integer(0)], 0)]));
    let entry = FunctionId(functions.len() - 1);
    let program = Program { functions, entry };
    let verified = verify(&program).unwrap_or_else(|errors| panic!("{errors:?}\n{program}"));
    let code = generate(verified).expect("generated");
    code.functions[1] - code.functions[0]
}

/// The bytes of code of a function with no parameter and these blocks.
fn body(extra_slots: usize, blocks: Vec<Block>) -> usize {
    size_of_first(vec![function("measured", 0, extra_slots, blocks)])
}

/// The bytes of code of a call with `arguments` arguments, all one value.
fn call_with(arguments: usize) -> usize {
    let call = define(
        1,
        Operation::Call {
            function: FunctionId(1),
            arguments: vec![ValueId(0); arguments],
        },
    );
    let caller = function("caller", 0, 0, vec![returning(vec![integer(0), call], 0)]);
    let callee = function("callee", arguments, 0, vec![returning(vec![integer(0)], 0)]);
    size_of_first(vec![caller, callee]) - body(0, vec![returning(vec![integer(0)], 0)])
}

/// The bytes of code of the start of a function with `parameters`
/// parameters, less that of one with one parameter fewer.
fn parameter(parameters: usize) -> usize {
    let with = |count: usize| {
        size_of_first(vec![function(
            "measured",
            count,
            0,
            vec![returning(vec![integer(0)], 0)],
        )])
    };
    with(parameters) - with(parameters - 1)
}

fn binary(operator: BinaryOperator) -> Instruction {
    define(
        2,
        Operation::Binary {
            operator,
            left: ValueId(0),
            right: ValueId(1),
        },
    )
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

fn branch(condition: usize, if_true: usize, if_false: usize) -> Terminator {
    Terminator::Branch {
        condition: ValueId(condition),
        if_true: BlockId(if_true),
        if_false: BlockId(if_false),
    }
}

/// One row: an item of the record's table, the bytes measured, and the
/// most the table allows.
type Row = (String, usize, usize);

/// A function that returns an integer literal: the start of a function, a
/// literal and a return.
fn one() -> usize {
    body(0, vec![returning(vec![integer(0)], 0)])
}

/// Bytes of an integer literal.
fn literal() -> usize {
    body(0, vec![returning(vec![integer(0), integer(1)], 0)]) - one()
}

fn store(value: usize) -> Instruction {
    Instruction::Store {
        slot: SlotId(0),
        value: ValueId(value),
    }
}

/// Literals, slots and unary operators.
fn value_rows() -> Vec<Row> {
    let with_bool = body(0, vec![returning(vec![integer(0), boolean(1)], 0)]);
    let stored = body(1, vec![returning(vec![integer(0), store(0)], 0)]);
    let load = define(1, Operation::Load(SlotId(0)));
    let loaded = body(1, vec![returning(vec![integer(0), store(0), load], 0)]);
    let negated = body(
        0,
        vec![returning(
            vec![integer(0), unary(1, UnaryOperator::Negate, 0)],
            0,
        )],
    );
    let not = unary(2, UnaryOperator::Not, 1);
    let inverted = body(0, vec![returning(vec![integer(0), boolean(1), not], 0)]);
    vec![
        ("integer literal".to_owned(), literal(), 17),
        ("Boolean literal".to_owned(), with_bool - one(), 17),
        ("store to a slot".to_owned(), stored - one(), 14),
        ("load of a slot".to_owned(), loaded - stored, 14),
        (
            "kept operand: a store and a load".to_owned(),
            loaded - one(),
            28,
        ),
        ("unary -".to_owned(), negated - one(), 17),
        ("unary !".to_owned(), inverted - with_bool, 24),
    ]
}

/// Jumps, branches, returns and the start of a function.
fn control_rows() -> Vec<Row> {
    let with_bool = body(0, vec![returning(vec![integer(0), boolean(1)], 0)]);
    let jump = Block {
        instructions: Vec::new(),
        terminator: Terminator::Jump(BlockId(1)),
    };
    let jumped = body(0, vec![jump, returning(vec![integer(0)], 0)]);
    let test = |if_false| Block {
        instructions: vec![boolean(0)],
        terminator: branch(0, 1, if_false),
    };
    let branched = body(0, vec![test(1), returning(vec![integer(1)], 1)]);
    let two_ways = vec![
        test(2),
        returning(vec![integer(1)], 1),
        returning(vec![integer(2)], 2),
    ];
    let returned = body(0, two_ways) - branched - literal();
    vec![
        ("jump".to_owned(), jumped - one(), 5),
        ("branch".to_owned(), branched - with_bool, 21),
        ("return".to_owned(), returned, 12),
        (
            "start of a function".to_owned(),
            one() - literal() - returned,
            11,
        ),
    ]
}

/// Binary operators, calls of 0 to 13 arguments, and parameters 1 to 13.
fn operator_and_call_rows() -> Vec<Row> {
    let operators = [
        (BinaryOperator::Add, 24),
        (BinaryOperator::Subtract, 24),
        (BinaryOperator::Multiply, 25),
        (BinaryOperator::Divide, 73),
        (BinaryOperator::Remainder, 69),
        (BinaryOperator::Equal, 31),
        (BinaryOperator::NotEqual, 31),
        (BinaryOperator::Less, 31),
        (BinaryOperator::LessEqual, 31),
        (BinaryOperator::Greater, 31),
        (BinaryOperator::GreaterEqual, 31),
    ];
    let two = one() + literal();
    let mut rows: Vec<Row> = operators
        .into_iter()
        .map(|(operator, most)| {
            let instructions = vec![integer(0), integer(1), binary(operator)];
            (
                format!("{operator:?}"),
                body(0, vec![returning(instructions, 0)]) - two,
                most,
            )
        })
        .collect();
    for arguments in 0..=13 {
        let name = format!("call with {arguments} arguments");
        rows.push((name, call_with(arguments), 26 + 8 * arguments));
    }
    for count in 1..=13 {
        let most = if count <= 6 { 7 } else { 14 };
        rows.push((format!("parameter {count}"), parameter(count), most));
    }
    rows
}

#[test]
fn no_item_of_the_ir_is_encoded_in_more_bytes_than_the_table_of_adr_0009_allows() {
    let mut rows = value_rows();
    rows.extend(control_rows());
    rows.extend(operator_and_call_rows());
    for (name, measured, most) in &rows {
        println!("{name:36} {measured:>4} (at most {most})");
    }
    let over: Vec<_> = rows
        .iter()
        .filter(|(_, measured, most)| measured > most)
        .collect();

    assert!(
        over.is_empty(),
        "larger than the table of ADR-0009: {over:?}"
    );
    assert_eq!(rows.len(), 7 + 4 + 11 + 14 + 13);
}

#[test]
fn the_code_that_does_not_depend_on_the_source_is_within_the_constant() {
    // `main` alone is the function measured by `one`.
    let source = "fn main()->i64{return 0}";
    let (_, code) = compiled(source);
    let rest = code.bytes.len() - one();

    println!("{rest} bytes of code besides main");
    assert!(rest <= CONSTANT, "{rest} bytes besides main");
}

#[test]
fn a_program_beyond_the_bound_is_reported() {
    let (program, code) = compiled("fn main()->i64{return 0}");
    let source_bytes = 24;
    let largest = Code {
        bytes: vec![0; CODE_PER_BYTE * source_bytes + CONSTANT],
        entry: 0,
        functions: Vec::new(),
    };
    let larger = Code {
        bytes: vec![0; CODE_PER_BYTE * source_bytes + CONSTANT + 1],
        entry: 0,
        functions: Vec::new(),
    };

    assert!(within_bound(source_bytes, &program, &code).is_ok());
    assert!(within_bound(source_bytes, &program, &largest).is_ok());
    assert!(within_bound(source_bytes, &program, &larger).is_err());
    // One value and no slot: none allowed for no source.
    assert_eq!(cells(&program), 1);
    assert!(within_bound(0, &program, &code).is_err());
}
