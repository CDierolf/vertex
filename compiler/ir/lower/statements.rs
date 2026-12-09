//! The lowering of statements.

use super::{Lowering, unaccounted};
use crate::ast::{Block, If, Span, Statement, While};
use crate::ir::{BlockId, Terminator};
use crate::semantic::Declaration;

/// What comes after a statement or a block.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Flow {
    /// Control can reach what follows, and the current block is open.
    GoesOn,
    /// The statement definitely returns (specification section 4.3). The
    /// blocks it used are all ended, and what follows it is dead.
    Returns,
}

impl Lowering<'_> {
    /// Lowers the statements of a block up to the first that returns. The
    /// rest are dead and give no code.
    ///
    /// A block needs nothing more than its statements here: the checker
    /// has already decided which declaration each name means.
    pub(super) fn statements(&mut self, block: &Block) -> Flow {
        for statement in &block.statements {
            if self.statement(statement) == Flow::Returns {
                return Flow::Returns;
            }
        }
        Flow::GoesOn
    }

    fn statement(&mut self, statement: &Statement) -> Flow {
        match statement {
            Statement::Let(binding) => {
                let value = self.expression(&binding.value);
                let Some(Declaration::Local { ty, .. }) = self.checked.declaration(binding.name.id)
                else {
                    unaccounted(&binding.name, "a variable")
                };
                let slot = self.declare(&binding.name, ty);
                self.builder.store(slot, value, binding.span);
            }
            Statement::Assign(assignment) => {
                let value = self.expression(&assignment.value);
                let slot = self.variable(&assignment.target);
                self.builder.store(slot, value, assignment.span);
            }
            Statement::Return(statement) => {
                let value = self.expression(&statement.value);
                self.builder
                    .end_with(Terminator::Return(value), statement.span);
                return Flow::Returns;
            }
            Statement::If(statement) => return self.branches(statement),
            Statement::While(statement) => self.repetition(statement),
            Statement::Call(call) => {
                self.call(call);
            }
        }
        Flow::GoesOn
    }

    /// Ends the current block with a jump to the block where the ways of
    /// an `if` meet, which is made when the first way needs it. `source` is
    /// the `if` statement.
    fn jump_to_meeting(&mut self, meeting: &mut Option<BlockId>, source: Span) {
        let target = *meeting.get_or_insert_with(|| self.builder.block());
        self.builder.end_with(Terminator::Jump(target), source);
    }

    fn branches(&mut self, statement: &If) -> Flow {
        let first = (&statement.condition, &statement.then_block);
        let others = statement.else_ifs.iter();
        let arms = std::iter::once(first).chain(others.map(|arm| (&arm.condition, &arm.block)));
        let mut meeting = None;
        let mut remaining = statement.else_ifs.len() + 1;
        for (condition, block) in arms {
            remaining -= 1;
            let tested = condition.span;
            let condition = self.expression(condition);
            let if_true = self.builder.block();
            // With no `else`, a last condition that is false leads straight
            // to where the ways meet.
            let if_false = if remaining == 0 && statement.else_block.is_none() {
                *meeting.get_or_insert_with(|| self.builder.block())
            } else {
                self.builder.block()
            };
            let branch = Terminator::Branch {
                condition,
                if_true,
                if_false,
            };
            self.builder.end_with(branch, tested);
            self.builder.continue_in(if_true);
            if self.statements(block) == Flow::GoesOn {
                self.jump_to_meeting(&mut meeting, statement.span);
            }
            self.builder.continue_in(if_false);
        }
        if let Some(block) = &statement.else_block
            && self.statements(block) == Flow::GoesOn
        {
            self.jump_to_meeting(&mut meeting, statement.span);
        }
        match meeting {
            Some(meeting) => {
                self.builder.continue_in(meeting);
                Flow::GoesOn
            }
            None => Flow::Returns,
        }
    }

    fn repetition(&mut self, statement: &While) {
        let test = self.builder.block();
        self.builder
            .end_with(Terminator::Jump(test), statement.span);
        self.builder.continue_in(test);
        let condition = self.expression(&statement.condition);
        let body = self.builder.block();
        let after = self.builder.block();
        let branch = Terminator::Branch {
            condition,
            if_true: body,
            if_false: after,
        };
        self.builder.end_with(branch, statement.condition.span);
        self.builder.continue_in(body);
        if self.statements(&statement.body) == Flow::GoesOn {
            self.builder
                .end_with(Terminator::Jump(test), statement.span);
        }
        self.builder.continue_in(after);
    }
}
