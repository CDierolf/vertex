//! Expressions: six levels of left-associative binary operators, then the
//! unary operators (specification section 3).

use super::{Parsed, Parser};
use crate::ast::{BinaryOperator, Call, Expression, ExpressionKind, Span, UnaryOperator};
use crate::lexer::TokenKind;

/// The precedence of `||`, the operator that binds least.
const LOWEST: u8 = 1;

/// A piece of the tree and its height: the number of levels below its own.
/// A literal, a name and a call without arguments have height 0.
pub(super) struct Measured<T> {
    pub(super) node: T,
    height: usize,
}

/// An expression with its height.
///
/// The expression is boxed so that the parsing functions, which call each
/// other once or more for every level of nesting, pass a pointer and keep
/// their stack frames small.
type MeasuredExpression = Measured<Box<Expression>>;

impl Parser<'_> {
    /// `expression = logical_or`
    pub(super) fn expression(&mut self) -> Parsed<Expression> {
        self.binary(LOWEST).map(|measured| *measured.node)
    }

    /// An expression whose binary operators outside parentheses all have
    /// precedence `minimum` or higher.
    fn binary(&mut self, minimum: u8) -> Parsed<MeasuredExpression> {
        let mut left = self.unary()?;
        while let Some((operator, precedence)) = binary_operator(self.peek_kind()) {
            if precedence < minimum {
                break;
            }
            let operator_position = self.advance().start;
            // The left operand was parsed before its operator was seen, and
            // only now moves one level down. Checking it here, before the
            // right operand is read, keeps errors in source order.
            self.check_depth(left.height + 1, operator_position)?;
            // Only tighter operators belong to the right operand, which
            // makes this level left-associative.
            self.enter(operator_position)?;
            let right = self.binary(precedence + 1)?;
            self.leave();
            left = self.join(operator, left, right);
        }
        Ok(left)
    }

    /// Builds `left operator right`.
    fn join(
        &mut self,
        operator: BinaryOperator,
        left: MeasuredExpression,
        right: MeasuredExpression,
    ) -> MeasuredExpression {
        let height = left.height.max(right.height) + 1;
        let span = Span::new(left.node.span.start, right.node.span.end);
        let kind = ExpressionKind::Binary {
            operator,
            left: left.node,
            right: right.node,
        };
        self.measured(span, kind, height)
    }

    /// `unary = ( "-" | "!" ), unary | primary`
    fn unary(&mut self) -> Parsed<MeasuredExpression> {
        let operator = match self.peek_kind() {
            TokenKind::Minus => UnaryOperator::Negate,
            TokenKind::Not => UnaryOperator::Not,
            _ => return self.primary(),
        };
        let operator_position = self.advance().start;
        self.enter(operator_position)?;
        let operand = self.unary()?;
        self.leave();
        let span = Span::new(operator_position, operand.node.span.end);
        let kind = ExpressionKind::Unary {
            operator,
            operand: operand.node,
        };
        Ok(self.measured(span, kind, operand.height + 1))
    }

    /// `primary = integer | "true" | "false" | call | identifier
    ///          | "(", expression, ")"`
    fn primary(&mut self) -> Parsed<MeasuredExpression> {
        let kind = match self.peek_kind() {
            TokenKind::Integer(value) => ExpressionKind::Integer(*value),
            TokenKind::True => ExpressionKind::Boolean(true),
            TokenKind::False => ExpressionKind::Boolean(false),
            TokenKind::Identifier(_) => return self.name_or_call(),
            TokenKind::LeftParen => return self.parenthesized(),
            _ => return Err(self.unexpected("an expression")),
        };
        let span = self.advance();
        Ok(self.measured(span, kind, 0))
    }

    /// A name used as a value, or a call if `(` follows the name.
    fn name_or_call(&mut self) -> Parsed<MeasuredExpression> {
        if *self.second_kind() == TokenKind::LeftParen {
            let call = self.call()?;
            let span = call.node.span;
            return Ok(self.measured(span, ExpressionKind::Call(call.node), call.height));
        }
        let name = self.identifier("a name")?;
        Ok(self.measured(name.span, ExpressionKind::Name(name), 0))
    }

    /// `"(", expression, ")"`
    fn parenthesized(&mut self) -> Parsed<MeasuredExpression> {
        let open = self.advance().start;
        self.enter(open)?;
        let inner = self.binary(LOWEST)?;
        self.leave();
        let close = self.expect(&TokenKind::RightParen, "`)`")?;
        let kind = ExpressionKind::Parenthesized(inner.node);
        Ok(self.measured(Span::new(open, close.end), kind, inner.height + 1))
    }

    /// `call = identifier, "(", [ args ], ")"`
    pub(super) fn call(&mut self) -> Parsed<Measured<Call>> {
        let callee = self.identifier("a function name")?;
        let open = self.expect(&TokenKind::LeftParen, "`(`")?.start;
        let mut arguments = Vec::new();
        let mut height = 0;
        if *self.peek_kind() != TokenKind::RightParen {
            self.enter(open)?;
            loop {
                let argument = self.binary(LOWEST)?;
                height = height.max(argument.height + 1);
                arguments.push(*argument.node);
                if self.eat(&TokenKind::Comma).is_none() {
                    break;
                }
            }
            self.leave();
        }
        let close = self.expect(&TokenKind::RightParen, "`,` or `)`")?;
        let call = Call {
            span: Span::new(callee.span.start, close.end),
            callee,
            arguments,
        };
        Ok(Measured { node: call, height })
    }

    /// A new expression, with the next identity and the given height.
    fn measured(&mut self, span: Span, kind: ExpressionKind, height: usize) -> MeasuredExpression {
        let id = self.fresh_id();
        Measured {
            node: Box::new(Expression { id, span, kind }),
            height,
        }
    }
}

/// The binary operator that `kind` spells, with its precedence: 1 for `||`
/// up to 6 for `* / %`, as in the table of specification section 3.
fn binary_operator(kind: &TokenKind) -> Option<(BinaryOperator, u8)> {
    let found = match kind {
        TokenKind::Or => (BinaryOperator::Or, 1),
        TokenKind::And => (BinaryOperator::And, 2),
        TokenKind::Equal => (BinaryOperator::Equal, 3),
        TokenKind::NotEqual => (BinaryOperator::NotEqual, 3),
        TokenKind::Less => (BinaryOperator::Less, 4),
        TokenKind::LessEqual => (BinaryOperator::LessEqual, 4),
        TokenKind::Greater => (BinaryOperator::Greater, 4),
        TokenKind::GreaterEqual => (BinaryOperator::GreaterEqual, 4),
        TokenKind::Plus => (BinaryOperator::Add, 5),
        TokenKind::Minus => (BinaryOperator::Subtract, 5),
        TokenKind::Star => (BinaryOperator::Multiply, 6),
        TokenKind::Slash => (BinaryOperator::Divide, 6),
        TokenKind::Percent => (BinaryOperator::Remainder, 6),
        _ => return None,
    };
    Some(found)
}
