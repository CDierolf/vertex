//! Lowering: from a checked program to IR.
//!
//! Owner: VTX-018. `docs/architecture/compiler.md`: "Initial IR", and the
//! second item of "Bootstrap implementation contract".
//!
//! Input: a checked program from [`semantic`](crate::semantic).
//! Output: a [`Program`] that [`verify`](super::verify) accepts, and beside
//! it a [`SourceMap`] that gives the source range of each part of it.
//!
//! # What becomes what
//!
//! - **Functions** keep their order: the function at a position in the
//!   file is the function with that number in the IR, and the entry is
//!   `main`.
//! - **Variables.** Every declaration has a slot of its own, which a `let`
//!   and an assignment store to and a use loads from. The parameters have
//!   the first slots, in their order. Each of the others takes the next
//!   free slot when its `let` has been lowered as far as the store, so
//!   after any slots its initialiser needed. Two declarations of one name
//!   are two slots.
//! - **Operators** other than `&&` and `||` become the operation of the
//!   same name, with the operands evaluated from left to right. So do the
//!   arguments of a call.
//! - **`&&` and `||`** become a branch and a slot: the left operand is
//!   stored to the slot, and only the way on which it does not decide
//!   evaluates the right operand and stores that. The result is loaded
//!   where the two ways meet.
//! - **`if`** branches on each condition in turn. The ways that go on meet
//!   in one block; if every way returns there is no such block.
//! - **`while`** tests its condition in a block of its own, which the end
//!   of the body jumps back to.
//! - **A statement after one that definitely returns** (specification
//!   section 4.3) gives no code and no slot.
//!
//! Nothing is evaluated here and nothing is simplified: `1 + 2` is two
//! integers and an addition.
//!
//! # Values and blocks
//!
//! A value of the IR cannot be used outside its block. Where an operand
//! was evaluated in one block and a later operand of the same operation
//! ends in another, which only `&&` and `||` cause, the earlier value is
//! stored to a slot of its own at the end of its block and loaded again
//! where it is used.
//!
//! # Source ranges
//!
//! The IR has no positions of its own. Every function, instruction and
//! terminator that lowering makes has a source range in the [`SourceMap`]
//! of the result, found by the [`Place`](super::Place) the verifier uses
//! to say where something is. [`SourceMap`] says which range each has.
//!
//! # Depth
//!
//! Lowering walks the tree recursively. The parser bounds the depth of
//! the tree ([`MAX_NESTING`](crate::parser::MAX_NESTING)).

mod builder;
mod expressions;
#[cfg(test)]
pub(crate) mod interpreter;
mod sources;
mod statements;
#[cfg(test)]
pub(crate) mod tests;

pub use sources::SourceMap;

use super::{Function, FunctionId, Program, SlotId, Type};
use crate::ast::{self, Identifier, NodeId};
use crate::semantic::{CheckedProgram, Declaration};
use crate::types;
use builder::FunctionBuilder;
use sources::FunctionSources;
use std::collections::HashMap;

/// What lowering gives: the IR of a program, and where in the source text
/// each part of it came from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Lowered {
    /// The IR.
    pub program: Program,
    /// The source range of each function, instruction and terminator of
    /// `program`.
    pub sources: SourceMap,
}

/// Lowers a checked program to IR.
///
/// # Panics
/// If the checker's tables do not describe the tree, or a function body
/// can end without returning, which leaves a block without its terminator.
/// A checked program has neither defect, so a panic here is a defect in
/// the compiler (specification section 6.3, status 3).
#[must_use]
pub fn lower(checked: &CheckedProgram<'_>) -> Lowered {
    let functions = checked.program().functions.iter();
    let lowered = functions.map(|function| Lowering::new(checked).function(function));
    let (functions, sources) = lowered.unzip();
    let entry = match checked.declaration(checked.main()) {
        Some(Declaration::Function { index }) => FunctionId(index),
        _ => panic!("the checker did not record `main` as a function"),
    };
    Lowered {
        program: Program { functions, entry },
        sources: SourceMap::new(sources),
    }
}

/// The type of the IR for a type of the checker.
const fn lowered_type(ty: types::Type) -> Type {
    match ty {
        types::Type::I64 => Type::I64,
        types::Type::Bool => Type::Bool,
    }
}

/// The lowering of one function.
struct Lowering<'a> {
    checked: &'a CheckedProgram<'a>,
    builder: FunctionBuilder,
    /// The slot of each variable declared so far, by the identity of the
    /// name in its declaration.
    slots: HashMap<NodeId, SlotId>,
}

impl<'a> Lowering<'a> {
    fn new(checked: &'a CheckedProgram<'a>) -> Self {
        Self {
            checked,
            builder: FunctionBuilder::new(),
            slots: HashMap::new(),
        }
    }

    fn function(mut self, function: &ast::Function) -> (Function, FunctionSources) {
        for parameter in &function.parameters {
            self.declare(&parameter.name, parameter.annotation.name.into());
        }
        // A checked body definitely returns, so every block has been ended.
        // If one has not, `finish` says which.
        self.statements(&function.body);
        self.builder.finish(
            function.name.name.clone(),
            function.parameters.len(),
            lowered_type(function.return_type.name.into()),
            function.span,
        )
    }

    /// Gives the variable that `name` declares a slot, and returns it.
    fn declare(&mut self, name: &Identifier, ty: types::Type) -> SlotId {
        let slot = self.builder.slot(lowered_type(ty));
        self.slots.insert(name.id, slot);
        slot
    }
}

/// Stops lowering at a name the checker's tables do not account for.
fn unaccounted(name: &Identifier, expected: &str) -> ! {
    let at = name.span.start;
    panic!(
        "the checker did not record `{}` at {}:{} as {expected}",
        name.name, at.line, at.column
    )
}
