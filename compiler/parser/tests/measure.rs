//! A walk over a tree that collects its identities, measures its depth and
//! checks its spans, independently of the parser's own bookkeeping.

use super::super::MAX_NESTING;
use crate::ast::{Block, Call, Expression, ExpressionKind, If, NodeId, Program, Span, Statement};

/// What a walk over a program found. The walk itself asserts that the spans
/// are well formed: a part lies inside its whole, and the items of a list
/// follow each other.
#[derive(Default)]
pub(super) struct Census {
    /// Every identity in the tree, in the order visited.
    pub(super) identities: Vec<NodeId>,
    /// The depth of the deepest block or expression, as `MAX_NESTING`
    /// defines depth.
    pub(super) depth: usize,
    /// The number of statements, in all blocks.
    pub(super) statements: usize,
}

pub(super) fn census(program: &Program) -> Census {
    let mut census = Census::default();
    in_order(program.functions.iter().map(|function| function.span));
    for function in &program.functions {
        census.identities.push(function.name.id);
        inside(function.span, function.name.span);
        in_order(function.parameters.iter().map(|parameter| parameter.span));
        for parameter in &function.parameters {
            census.identities.push(parameter.name.id);
            inside(function.span, parameter.span);
            inside(parameter.span, parameter.name.span);
            inside(parameter.span, parameter.annotation.span);
        }
        inside(function.span, function.return_type.span);
        inside(function.span, function.body.span);
        walk_block(&function.body, 1, &mut census);
    }
    census
}

/// The depth of `program`, measured on the tree.
pub(super) fn depth_of(program: &Program) -> usize {
    census(program).depth
}

pub(super) fn assert_identities_are_dense(program: &Program) {
    let mut indices: Vec<usize> = census(program)
        .identities
        .iter()
        .map(|id| id.index())
        .collect();
    indices.sort_unstable();
    let expected: Vec<usize> = (0..program.node_count).collect();
    assert_eq!(indices, expected);
}

/// Everything that holds for a tree the parser returns, whatever the source.
pub(super) fn assert_well_formed(program: &Program) -> Census {
    assert_identities_are_dense(program);
    let census = census(program);
    assert!(census.depth <= MAX_NESTING);
    census
}

fn inside(whole: Span, part: Span) {
    assert!(part.start <= part.end, "{part:?} ends before it starts");
    assert!(
        whole.start <= part.start && part.end <= whole.end,
        "{part:?} is not inside {whole:?}"
    );
}

fn in_order(spans: impl Iterator<Item = Span>) {
    let spans: Vec<Span> = spans.collect();
    for pair in spans.windows(2) {
        assert!(
            pair[0].end <= pair[1].start,
            "{:?} overlaps {:?}",
            pair[0],
            pair[1]
        );
    }
}

fn walk_block(block: &Block, depth: usize, census: &mut Census) {
    census.depth = census.depth.max(depth);
    census.statements += block.statements.len();
    assert_eq!(block.closing_brace().line, block.span.end.line);
    assert_eq!(block.closing_brace().column + 1, block.span.end.column);
    in_order(block.statements.iter().map(Statement::span));
    for statement in &block.statements {
        inside(block.span, statement.span());
        walk_statement(statement, depth, census);
    }
}

fn walk_statement(statement: &Statement, depth: usize, census: &mut Census) {
    let span = statement.span();
    match statement {
        Statement::Let(statement) => {
            census.identities.push(statement.name.id);
            inside(span, statement.name.span);
            if let Some(annotation) = statement.annotation {
                inside(span, annotation.span);
            }
            walk_expression(&statement.value, span, depth, census);
        }
        Statement::Assign(statement) => {
            census.identities.push(statement.target.id);
            inside(span, statement.target.span);
            walk_expression(&statement.value, span, depth, census);
        }
        Statement::Return(statement) => walk_expression(&statement.value, span, depth, census),
        Statement::If(statement) => walk_if(statement, depth, census),
        Statement::While(statement) => {
            walk_expression(&statement.condition, span, depth, census);
            inside(span, statement.body.span);
            walk_block(&statement.body, depth + 1, census);
        }
        Statement::Call(call) => walk_call(call, depth, census),
    }
}

fn walk_if(statement: &If, depth: usize, census: &mut Census) {
    let clauses = statement.else_ifs.iter().map(|clause| clause.span);
    let last = statement.else_block.iter().map(|block| block.span);
    in_order(
        std::iter::once(statement.then_block.span)
            .chain(clauses)
            .chain(last),
    );
    walk_expression(&statement.condition, statement.span, depth, census);
    inside(statement.span, statement.then_block.span);
    walk_block(&statement.then_block, depth + 1, census);
    for clause in &statement.else_ifs {
        inside(statement.span, clause.span);
        walk_expression(&clause.condition, clause.span, depth, census);
        inside(clause.span, clause.block.span);
        walk_block(&clause.block, depth + 1, census);
    }
    if let Some(block) = &statement.else_block {
        inside(statement.span, block.span);
        walk_block(block, depth + 1, census);
    }
}

fn walk_call(call: &Call, depth: usize, census: &mut Census) {
    census.identities.push(call.callee.id);
    inside(call.span, call.callee.span);
    in_order(call.arguments.iter().map(|argument| argument.span));
    for argument in &call.arguments {
        walk_expression(argument, call.span, depth + 1, census);
    }
}

fn walk_expression(expression: &Expression, whole: Span, depth: usize, census: &mut Census) {
    inside(whole, expression.span);
    census.identities.push(expression.id);
    census.depth = census.depth.max(depth);
    match &expression.kind {
        ExpressionKind::Integer(_) | ExpressionKind::Boolean(_) => {}
        ExpressionKind::Name(name) => {
            assert_eq!(name.span, expression.span);
            census.identities.push(name.id);
        }
        ExpressionKind::Call(call) => {
            assert_eq!(call.span, expression.span);
            walk_call(call, depth, census);
        }
        ExpressionKind::Unary { operand, .. } => {
            walk_expression(operand, expression.span, depth + 1, census);
        }
        ExpressionKind::Binary { left, right, .. } => {
            in_order([left.span, right.span].into_iter());
            walk_expression(left, expression.span, depth + 1, census);
            walk_expression(right, expression.span, depth + 1, census);
        }
        ExpressionKind::Parenthesized(inner) => {
            walk_expression(inner, expression.span, depth + 1, census);
        }
    }
}
