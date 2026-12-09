//! The builder refuses the misuses that would give IR without a
//! terminator or with instructions after one. Lowering a checked program
//! never does these things, so only these tests reach the refusals.

use crate::ast::Span;
use crate::diagnostics::Position;
use crate::ir::lower::builder::FunctionBuilder;
use crate::ir::{BlockId, Operation, SlotId, Terminator, Type, ValueId};

/// A source range of one byte, at this column of the first line.
const fn at(column: usize) -> Span {
    let end = Position {
        line: 1,
        column: column + 1,
    };
    Span::new(Position { line: 1, column }, end)
}

fn returning_zero(builder: &mut FunctionBuilder) {
    let zero = builder.define(Operation::Integer(0), at(1));
    builder.end_with(Terminator::Return(zero), at(1));
}

#[test]
fn slots_blocks_and_values_are_numbered_from_zero_in_order() {
    let mut builder = FunctionBuilder::new();
    assert_eq!(builder.current(), BlockId(0));
    assert_eq!(builder.slot(Type::I64), SlotId(0));
    assert_eq!(builder.slot(Type::Bool), SlotId(1));
    assert_eq!(builder.block(), BlockId(1));
    assert_eq!(builder.current(), BlockId(0));
    assert_eq!(builder.define(Operation::Integer(7), at(1)), ValueId(0));
    assert_eq!(builder.define(Operation::Boolean(true), at(1)), ValueId(1));
    builder.end_with(Terminator::Jump(BlockId(1)), at(1));
    builder.continue_in(BlockId(1));
    returning_zero(&mut builder);

    let (function, _) = builder.finish("f".to_owned(), 1, Type::I64, at(1));

    assert_eq!(function.name, "f");
    assert_eq!(function.parameter_count, 1);
    assert_eq!(function.slots, [Type::I64, Type::Bool]);
    assert_eq!(function.blocks.len(), 2);
    assert_eq!(function.value_count(), 3);
}

#[test]
#[should_panic(expected = "b1 of `f` was never ended")]
fn a_block_without_a_terminator_stops_the_function_from_being_finished() {
    let mut builder = FunctionBuilder::new();
    builder.block();
    returning_zero(&mut builder);

    let _ = builder.finish("f".to_owned(), 0, Type::I64, at(1));
}

#[test]
#[should_panic(expected = "b0 is ended twice")]
fn a_block_cannot_be_ended_twice() {
    let mut builder = FunctionBuilder::new();
    returning_zero(&mut builder);

    builder.end_with(Terminator::Jump(BlockId(0)), at(1));
}

#[test]
#[should_panic(expected = "b0 has ended")]
fn nothing_can_be_added_to_a_block_that_has_ended() {
    let mut builder = FunctionBuilder::new();
    returning_zero(&mut builder);

    builder.define(Operation::Integer(1), at(1));
}

#[test]
fn each_range_is_kept_beside_what_it_was_given_with() {
    let mut builder = FunctionBuilder::new();
    let slot = builder.slot(Type::I64);
    let value = builder.define(Operation::Integer(7), at(2));
    builder.store(slot, value, at(3));
    let second = builder.block();
    builder.end_with(Terminator::Jump(second), at(4));
    builder.continue_in(second);
    let zero = builder.define(Operation::Integer(0), at(5));
    // A store added to the first block after it has ended, and after the
    // second block has an instruction of its own.
    builder.store_at_the_end_of(BlockId(0), slot, value, at(6));
    builder.end_with(Terminator::Return(zero), at(7));

    let (function, sources) = builder.finish("f".to_owned(), 0, Type::I64, at(8));

    assert_eq!(function.blocks[0].instructions.len(), 3);
    assert_eq!(function.blocks[1].instructions.len(), 1);
    assert_eq!(sources.function, at(8));
    assert_eq!(sources.blocks.len(), 2);
    assert_eq!(sources.blocks[0].instructions, [at(2), at(3), at(6)]);
    assert_eq!(sources.blocks[0].terminator, at(4));
    assert_eq!(sources.blocks[1].instructions, [at(5)]);
    assert_eq!(sources.blocks[1].terminator, at(7));
}
