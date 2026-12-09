//! The lowering of expressions.

use super::{Lowering, lowered_type, unaccounted};
use crate::ast::{self, Call, Expression, ExpressionKind, Identifier, Span};
use crate::ir::{
    BinaryOperator, FunctionId, Operation, SlotId, Terminator, Type, UnaryOperator, ValueId,
};
use crate::semantic::Declaration;

/// An operand that has been evaluated and is waiting for the others, with
/// the source range of the operand.
enum Operand {
    /// A value of the block that was current when it was evaluated.
    Value {
        value: ValueId,
        ty: Type,
        source: Span,
    },
    /// A value that was stored to this slot when its block was left.
    Stored { slot: SlotId, source: Span },
}

impl Lowering<'_> {
    /// Adds what evaluates the expression, and returns its value, which is
    /// a value of the block that is current afterwards.
    pub(super) fn expression(&mut self, expression: &Expression) -> ValueId {
        let source = expression.span;
        match &expression.kind {
            ExpressionKind::Integer(value) => {
                self.builder.define(Operation::Integer(*value), source)
            }
            ExpressionKind::Boolean(value) => {
                self.builder.define(Operation::Boolean(*value), source)
            }
            ExpressionKind::Name(name) => {
                let slot = self.variable(name);
                self.builder.define(Operation::Load(slot), source)
            }
            ExpressionKind::Call(call) => self.call(call),
            ExpressionKind::Parenthesized(inner) => self.expression(inner),
            ExpressionKind::Unary { operator, operand } => {
                let operand = self.expression(operand);
                let operator = match operator {
                    ast::UnaryOperator::Negate => UnaryOperator::Negate,
                    ast::UnaryOperator::Not => UnaryOperator::Not,
                };
                let operation = Operation::Unary { operator, operand };
                self.builder.define(operation, source)
            }
            ExpressionKind::Binary {
                operator,
                left,
                right,
            } => match strict(*operator) {
                Some(operator) => {
                    let operands = self.operands([left.as_ref(), right.as_ref()]);
                    let operation = Operation::Binary {
                        operator,
                        left: operands[0],
                        right: operands[1],
                    };
                    self.builder.define(operation, source)
                }
                None => {
                    let is_and = *operator == ast::BinaryOperator::And;
                    self.short_circuit(is_and, left, right, source)
                }
            },
        }
    }

    /// Lowers a call, as an expression or as a statement.
    pub(super) fn call(&mut self, call: &Call) -> ValueId {
        let resolved = self.checked.resolution(call.callee.id);
        let Some(Declaration::Function { index }) =
            resolved.and_then(|name| self.checked.declaration(name))
        else {
            unaccounted(&call.callee, "a function")
        };
        let arguments = self.operands(&call.arguments);
        let operation = Operation::Call {
            function: FunctionId(index),
            arguments,
        };
        self.builder.define(operation, call.span)
    }

    /// The slot of the variable that a use of a name means.
    pub(super) fn variable(&self, name: &Identifier) -> SlotId {
        let declared = self.checked.resolution(name.id);
        match declared.and_then(|declared| self.slots.get(&declared)) {
            Some(slot) => *slot,
            None => unaccounted(name, "a variable"),
        }
    }

    /// Evaluates the operands of one operation from left to right, and
    /// returns their values as values of the block that is current
    /// afterwards.
    ///
    /// When evaluating an operand leaves the block of the earlier ones,
    /// their values are stored at the end of the block they belong to, and
    /// loaded again at the end. Every way to the later blocks goes through
    /// that block, so the slots always hold the values by then.
    fn operands<'e>(
        &mut self,
        expressions: impl IntoIterator<Item = &'e Expression>,
    ) -> Vec<ValueId> {
        let mut waiting: Vec<Operand> = Vec::new();
        // The operands from `values_from` on are values of `block`; the
        // ones before have been stored.
        let mut values_from = 0;
        let mut block = self.builder.current();
        for expression in expressions {
            let value = self.expression(expression);
            let current = self.builder.current();
            if current != block {
                for operand in &mut waiting[values_from..] {
                    if let Operand::Value { value, ty, source } = *operand {
                        let slot = self.builder.slot(ty);
                        self.builder.store_at_the_end_of(block, slot, value, source);
                        *operand = Operand::Stored { slot, source };
                    }
                }
                values_from = waiting.len();
                block = current;
            }
            let Some(ty) = self.checked.expression_type(expression.id) else {
                let at = expression.span.start;
                panic!(
                    "the checker recorded no type for the expression at {}:{}",
                    at.line, at.column
                )
            };
            let ty = lowered_type(ty);
            let source = expression.span;
            waiting.push(Operand::Value { value, ty, source });
        }
        let ready = waiting.into_iter().map(|operand| match operand {
            Operand::Value { value, .. } => value,
            Operand::Stored { slot, source } => self.builder.define(Operation::Load(slot), source),
        });
        ready.collect()
    }

    /// Lowers `left && right` or `left || right`, which is the expression
    /// at `source`.
    fn short_circuit(
        &mut self,
        is_and: bool,
        left: &Expression,
        right: &Expression,
        source: Span,
    ) -> ValueId {
        let result = self.builder.slot(Type::Bool);
        let left = self.expression(left);
        // Where the left operand decides, it is also the result.
        self.builder.store(result, left, source);
        let undecided = self.builder.block();
        let decided = self.builder.block();
        let (if_true, if_false) = if is_and {
            (undecided, decided)
        } else {
            (decided, undecided)
        };
        let branch = Terminator::Branch {
            condition: left,
            if_true,
            if_false,
        };
        self.builder.end_with(branch, source);
        self.builder.continue_in(undecided);
        let right = self.expression(right);
        self.builder.store(result, right, source);
        self.builder.end_with(Terminator::Jump(decided), source);
        self.builder.continue_in(decided);
        self.builder.define(Operation::Load(result), source)
    }
}

/// The operation of an operator that always evaluates both operands, or
/// `None` for `&&` and `||`.
const fn strict(operator: ast::BinaryOperator) -> Option<BinaryOperator> {
    Some(match operator {
        ast::BinaryOperator::And | ast::BinaryOperator::Or => return None,
        ast::BinaryOperator::Add => BinaryOperator::Add,
        ast::BinaryOperator::Subtract => BinaryOperator::Subtract,
        ast::BinaryOperator::Multiply => BinaryOperator::Multiply,
        ast::BinaryOperator::Divide => BinaryOperator::Divide,
        ast::BinaryOperator::Remainder => BinaryOperator::Remainder,
        ast::BinaryOperator::Equal => BinaryOperator::Equal,
        ast::BinaryOperator::NotEqual => BinaryOperator::NotEqual,
        ast::BinaryOperator::Less => BinaryOperator::Less,
        ast::BinaryOperator::LessEqual => BinaryOperator::LessEqual,
        ast::BinaryOperator::Greater => BinaryOperator::Greater,
        ast::BinaryOperator::GreaterEqual => BinaryOperator::GreaterEqual,
    })
}
