//! Tests of the parser against `grammar.ebnf` and specification section 3.
//!
//! The helpers here are shared by the files beside this one, which hold the
//! tests: `grammar` for what is accepted and the tree it gives, `spans` for
//! positions and identities, `errors` for what is rejected and where,
//! `nesting` for [`MAX_NESTING`](super::MAX_NESTING), and `robustness` for
//! arbitrary input. `measure` walks trees for the tests that count things.

mod errors;
mod grammar;
mod measure;
mod nesting;
mod robustness;
mod spans;

use super::parse;
use crate::ast::{
    BinaryOperator, Call, Expression, ExpressionKind, Function, If, Program, Span, Statement,
    UnaryOperator,
};
use crate::diagnostics::{Diagnostic, Kind, Position};
use crate::lexer::lex;

/// The example program of the first end-to-end goal.
const FACTORIAL: &str = include_str!("../../../examples/factorial.vtx");

fn attempt(source: &str) -> Result<Program, Vec<Diagnostic>> {
    let tokens = lex(source.as_bytes()).unwrap_or_else(|errors| panic!("lexing: {errors:?}"));
    parse(&tokens)
}

fn parsed(source: &str) -> Program {
    attempt(source).unwrap_or_else(|errors| panic!("{source:?} was rejected: {errors:?}"))
}

/// Kind, line and column of the one diagnostic for `source`.
fn error(source: &str) -> (Kind, usize, usize) {
    match attempt(source) {
        Ok(_) => panic!("{source:?} was accepted"),
        Err(errors) => {
            assert_eq!(errors.len(), 1, "{source:?}: {errors:?}");
            let position = errors[0].position;
            (errors[0].kind, position.line, position.column)
        }
    }
}

fn syntax_error_at(source: &str) -> (usize, usize) {
    let (kind, line, column) = error(source);
    assert_eq!(kind, Kind::Syntax, "{source:?}");
    (line, column)
}

/// The wrapper of ADR-0002's corner-case table: the lines under test start
/// on line 2.
fn body(lines: &[&str]) -> String {
    format!("fn main() -> i64 {{\n{}\nreturn 0\n}}\n", lines.join("\n"))
}

fn only_function(program: &Program) -> &Function {
    assert_eq!(program.functions.len(), 1);
    &program.functions[0]
}

/// The statements of the body of the only function of `source`.
fn statements(source: &str) -> Vec<Statement> {
    only_function(&parsed(source)).body.statements.clone()
}

/// The expression `text`, parsed as the value of a `return`.
fn expression(text: &str) -> Expression {
    let source = format!("fn main() -> i64 {{ return {text} }}");
    match statements(&source).remove(0) {
        Statement::Return(statement) => statement.value,
        other => panic!("expected a return, found {other:?}"),
    }
}

fn operator_text(operator: BinaryOperator) -> &'static str {
    match operator {
        BinaryOperator::Or => "||",
        BinaryOperator::And => "&&",
        BinaryOperator::Equal => "==",
        BinaryOperator::NotEqual => "!=",
        BinaryOperator::Less => "<",
        BinaryOperator::LessEqual => "<=",
        BinaryOperator::Greater => ">",
        BinaryOperator::GreaterEqual => ">=",
        BinaryOperator::Add => "+",
        BinaryOperator::Subtract => "-",
        BinaryOperator::Multiply => "*",
        BinaryOperator::Divide => "/",
        BinaryOperator::Remainder => "%",
    }
}

fn render_call(call: &Call) -> String {
    let arguments: Vec<String> = call.arguments.iter().map(render).collect();
    format!("{}({})", call.callee.name, arguments.join(", "))
}

/// An expression with every operator application in parentheses, and every
/// written pair of parentheses as square brackets.
fn render(expression: &Expression) -> String {
    match &expression.kind {
        ExpressionKind::Integer(value) => value.to_string(),
        ExpressionKind::Boolean(value) => value.to_string(),
        ExpressionKind::Name(name) => name.name.clone(),
        ExpressionKind::Call(call) => render_call(call),
        ExpressionKind::Unary { operator, operand } => {
            let sign = match operator {
                UnaryOperator::Negate => "-",
                UnaryOperator::Not => "!",
            };
            format!("({sign}{})", render(operand))
        }
        ExpressionKind::Binary {
            operator,
            left,
            right,
        } => format!(
            "({} {} {})",
            render(left),
            operator_text(*operator),
            render(right)
        ),
        ExpressionKind::Parenthesized(inner) => format!("[{}]", render(inner)),
    }
}

fn shape(text: &str) -> String {
    render(&expression(text))
}

fn span(start: (usize, usize), end: (usize, usize)) -> Span {
    Span::new(Position::new(start.0, start.1), Position::new(end.0, end.1))
}

fn first_if(source: &str) -> If {
    match statements(source).remove(0) {
        Statement::If(statement) => statement,
        other => panic!("expected an if, found {other:?}"),
    }
}

/// What stands before the expression in [`in_main`].
const BEFORE_EXPRESSION: &str = "fn main() -> i64 { return ";

/// A program whose only statement returns `expression`.
fn in_main(expression: &str) -> String {
    format!("{BEFORE_EXPRESSION}{expression} }}")
}
