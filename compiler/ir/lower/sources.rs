//! Where in the source text each part of the IR came from.
//!
//! The IR carries no source positions. Lowering fills this table beside
//! it, with one range for each function, each instruction and each
//! terminator, so that whatever is later said about a place in the IR can
//! be said about a place in the source text.

use crate::ast::Span;
use crate::ir::{BlockId, FunctionId, Place};

/// The source ranges of a lowered program.
///
/// - A **function** has the range of its whole definition.
/// - An instruction that computes an **expression** has the range of the
///   expression: a literal, a name, an operator with its operands, a call
///   with its arguments.
/// - The store of a **`let`** or of an **assignment**, and the terminator
///   of a **`return`**, have the range of the statement.
/// - The branch of an **`if`** or a **`while`** has the range of the
///   condition it tests. The jumps the statement adds have the range of
///   the whole statement.
/// - Everything **`&&`** or **`||`** adds (two stores, a branch, a jump and
///   a load) has the range of that expression with both operands.
/// - The store and the load that carry an **operand** from one block to
///   another have the range of the operand.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SourceMap {
    functions: Vec<FunctionSources>,
}

/// The source ranges of one function.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct FunctionSources {
    /// The whole definition.
    pub(super) function: Span,
    /// One for each block, in their order.
    pub(super) blocks: Vec<BlockSources>,
}

/// The source ranges of one block.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct BlockSources {
    /// One for each instruction, in their order.
    pub(super) instructions: Vec<Span>,
    pub(super) terminator: Span,
}

impl SourceMap {
    /// The table of a program whose functions have these, in their order.
    pub(super) const fn new(functions: Vec<FunctionSources>) -> Self {
        Self { functions }
    }

    /// The source range of what is at `place` in the lowered program.
    ///
    /// `None` for the program as a whole, and for a function, a block or
    /// an instruction that the lowered program does not have.
    #[must_use]
    pub fn range(&self, place: Place) -> Option<Span> {
        match place {
            Place::Program => None,
            Place::Function(function) => Some(self.functions.get(function.0)?.function),
            Place::Instruction {
                function,
                block,
                index,
            } => {
                let instructions = &self.block(function, block)?.instructions;
                instructions.get(index).copied()
            }
            Place::Terminator { function, block } => Some(self.block(function, block)?.terminator),
        }
    }

    fn block(&self, function: FunctionId, block: BlockId) -> Option<&BlockSources> {
        self.functions.get(function.0)?.blocks.get(block.0)
    }
}
