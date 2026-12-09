//! Spans and identities of the nodes of a tree.

use super::measure::assert_identities_are_dense;
use super::{FACTORIAL, expression, first_if, only_function, parsed, span, statements};
use crate::ast::{ExpressionKind, Span, Statement};
use crate::diagnostics::Position;

#[test]
fn every_node_has_the_span_of_its_source_text() {
    let program = parsed("fn main() -> i64 {\n  let x = (a + 1) * f(2)\n  return x\n}\n");

    let function = only_function(&program);
    assert_eq!(function.span, span((1, 1), (4, 2)));
    assert_eq!(function.name.span, span((1, 4), (1, 8)));
    assert_eq!(function.return_type.span, span((1, 14), (1, 17)));
    assert_eq!(function.body.span, span((1, 18), (4, 2)));
    assert_eq!(function.body.closing_brace(), Position::new(4, 1));
    let Statement::Let(statement) = &function.body.statements[0] else {
        panic!("expected a let");
    };
    assert_eq!(statement.span, span((2, 3), (2, 25)));
    assert_eq!(statement.name.span, span((2, 7), (2, 8)));
    assert_eq!(statement.value.span, span((2, 11), (2, 25)));
    let ExpressionKind::Binary { left, right, .. } = &statement.value.kind else {
        panic!("expected a product");
    };
    assert_eq!(left.span, span((2, 11), (2, 18)));
    assert_eq!(right.span, span((2, 21), (2, 25)));
    let ExpressionKind::Parenthesized(sum) = &left.kind else {
        panic!("expected parentheses");
    };
    assert_eq!(sum.span, span((2, 12), (2, 17)));
    assert_eq!(function.body.statements[1].span(), span((3, 3), (3, 11)));
}

#[test]
fn every_kind_of_statement_has_the_span_of_its_source_text() {
    let all = statements(
        "fn main() -> i64 {\n  let mut x: i64 = 1;\n  x = x + 1\n  f(x, 2)\n  while x < 3 { x = 4 }\n  if x == 5 { }\n  return x * 6;\n}\n",
    );

    let spans: Vec<Span> = all.iter().map(Statement::span).collect();
    assert_eq!(
        spans,
        [
            span((2, 3), (2, 21)),
            span((3, 3), (3, 12)),
            span((4, 3), (4, 10)),
            span((5, 3), (5, 24)),
            span((6, 3), (6, 16)),
            span((7, 3), (7, 15)),
        ]
    );
}

#[test]
fn a_parameter_and_an_annotation_have_spans() {
    let program = parsed("fn f(count: i64) -> i64 { let b: Bool = true; return count }");

    let function = only_function(&program);
    assert_eq!(function.parameters[0].span, span((1, 6), (1, 16)));
    assert_eq!(
        function.parameters[0].annotation.span,
        span((1, 13), (1, 16))
    );
    let Statement::Let(statement) = &function.body.statements[0] else {
        panic!("expected a let");
    };
    assert_eq!(
        statement.annotation.map(|annotation| annotation.span),
        Some(span((1, 34), (1, 38)))
    );
}

#[test]
fn a_unary_expression_starts_at_its_operator_and_a_call_ends_at_its_parenthesis() {
    let negation = expression("-f(1, 2)");

    assert_eq!(negation.span, span((1, 27), (1, 35)));
    let ExpressionKind::Unary { operand, .. } = &negation.kind else {
        panic!("expected a negation");
    };
    assert_eq!(operand.span, span((1, 28), (1, 35)));
}

#[test]
fn an_if_statement_spans_to_the_end_of_its_last_block() {
    let source = "fn main() -> i64 {\nif a { } else if b { } else {\n}\nreturn 0 }";
    let chain = "fn main() -> i64 {\nif a { } else if b { }\nreturn 0 }";

    let statement = first_if(source);

    assert_eq!(statement.span, span((2, 1), (3, 2)));
    assert_eq!(statement.then_block.span, span((2, 6), (2, 9)));
    assert_eq!(statement.else_ifs[0].span, span((2, 15), (2, 23)));
    assert_eq!(statement.else_ifs[0].block.span, span((2, 20), (2, 23)));
    assert_eq!(
        statement.else_block.map(|block| block.span),
        Some(span((2, 29), (3, 2)))
    );
    assert_eq!(first_if(chain).span, span((2, 1), (2, 23)));
}

#[test]
fn a_call_has_the_span_of_its_expression_and_a_callee_the_span_of_its_name() {
    let call = expression("pick(1, x)");

    let ExpressionKind::Call(inner) = &call.kind else {
        panic!("expected a call");
    };
    assert_eq!(call.span, span((1, 27), (1, 37)));
    assert_eq!(inner.span, call.span);
    assert_eq!(inner.callee.span, span((1, 27), (1, 31)));
    assert_eq!(inner.arguments[1].span, span((1, 35), (1, 36)));
}

#[test]
fn an_expression_over_several_lines_spans_them() {
    let all = statements("fn main() -> i64 {\n  x = a +\n    b\n  return (\n1)\n}\n");

    assert_eq!(all[0].span(), span((2, 3), (3, 6)));
    assert_eq!(all[1].span(), span((4, 3), (5, 3)));
}

#[test]
fn identities_are_unique_and_dense() {
    let source = "fn f(a: i64, b: Bool) -> i64 {\n  let mut x = a + g(1, -a)\n  x = (x)\n  if b { g(x, 2) } else if !b { return 1 } else { }\n  while b { x = x - 1 }\n  return x\n}\nfn g(p: i64, q: i64) -> i64 { return p }\n";

    let program = parsed(source);

    assert!(program.node_count > 30);
    assert_identities_are_dense(&program);
}

#[test]
fn the_example_program_has_dense_identities() {
    assert_identities_are_dense(&parsed(FACTORIAL));
}
