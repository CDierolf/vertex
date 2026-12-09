//! The function being built: its slots, its blocks and the block that
//! instructions are being added to, and the source range of each thing
//! added.

use super::sources::{BlockSources, FunctionSources};
use crate::ast::Span;
use crate::ir::{
    Block, BlockId, Function, Instruction, Operation, SlotId, Terminator, Type, ValueId,
};

/// A block that may not have its terminator yet.
#[derive(Default)]
struct Draft {
    instructions: Vec<Instruction>,
    /// The source range of each instruction.
    sources: Vec<Span>,
    /// The terminator and its source range.
    terminator: Option<(Terminator, Span)>,
}

impl Draft {
    fn push(&mut self, instruction: Instruction, source: Span) {
        self.instructions.push(instruction);
        self.sources.push(source);
    }
}

pub(super) struct FunctionBuilder {
    slots: Vec<Type>,
    blocks: Vec<Draft>,
    /// The block that instructions are added to.
    current: BlockId,
    values: usize,
}

impl FunctionBuilder {
    /// A function with one empty block, which is the current one.
    pub(super) fn new() -> Self {
        Self {
            slots: Vec::new(),
            blocks: vec![Draft::default()],
            current: BlockId(0),
            values: 0,
        }
    }

    /// A new slot.
    pub(super) fn slot(&mut self, ty: Type) -> SlotId {
        self.slots.push(ty);
        SlotId(self.slots.len() - 1)
    }

    /// A new empty block. The current block stays what it is.
    pub(super) fn block(&mut self) -> BlockId {
        self.blocks.push(Draft::default());
        BlockId(self.blocks.len() - 1)
    }

    pub(super) const fn current(&self) -> BlockId {
        self.current
    }

    /// Makes `block` the block that instructions are added to.
    pub(super) const fn continue_in(&mut self, block: BlockId) {
        self.current = block;
    }

    /// Adds an instruction that defines a value to the current block.
    /// `source` is the source text it was lowered from, here and in the
    /// other methods that add something.
    pub(super) fn define(&mut self, operation: Operation, source: Span) -> ValueId {
        let result = ValueId(self.values);
        self.values += 1;
        self.open()
            .push(Instruction::Define { result, operation }, source);
        result
    }

    /// Adds a store to the current block.
    pub(super) fn store(&mut self, slot: SlotId, value: ValueId, source: Span) {
        self.open().push(Instruction::Store { slot, value }, source);
    }

    /// Adds a store after the instructions `block` has so far, whether or
    /// not the block has its terminator. `value` must be a value of that
    /// block.
    pub(super) fn store_at_the_end_of(
        &mut self,
        block: BlockId,
        slot: SlotId,
        value: ValueId,
        source: Span,
    ) {
        self.blocks[block.0].push(Instruction::Store { slot, value }, source);
    }

    /// Ends the current block. Nothing can be added until
    /// [`continue_in`](Self::continue_in) names another block.
    pub(super) fn end_with(&mut self, terminator: Terminator, source: Span) {
        let block = &mut self.blocks[self.current.0];
        assert!(
            block.terminator.is_none(),
            "b{} is ended twice",
            self.current.0
        );
        block.terminator = Some((terminator, source));
    }

    /// The current block, which must not have ended.
    fn open(&mut self) -> &mut Draft {
        let block = &mut self.blocks[self.current.0];
        assert!(block.terminator.is_none(), "b{} has ended", self.current.0);
        block
    }

    /// The finished function and its source ranges. `source` is the
    /// function's own. Every block must have been ended.
    pub(super) fn finish(
        self,
        name: String,
        parameter_count: usize,
        return_type: Type,
        source: Span,
    ) -> (Function, FunctionSources) {
        let mut blocks = Vec::with_capacity(self.blocks.len());
        let mut sources = Vec::with_capacity(self.blocks.len());
        for (index, draft) in self.blocks.into_iter().enumerate() {
            let Some((terminator, terminator_source)) = draft.terminator else {
                panic!("b{index} of `{name}` was never ended")
            };
            blocks.push(Block {
                instructions: draft.instructions,
                terminator,
            });
            sources.push(BlockSources {
                instructions: draft.sources,
                terminator: terminator_source,
            });
        }
        let function = Function {
            name,
            parameter_count,
            return_type,
            slots: self.slots,
            blocks,
        };
        let sources = FunctionSources {
            function: source,
            blocks: sources,
        };
        (function, sources)
    }
}
