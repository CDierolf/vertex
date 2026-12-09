//! The nesting limit: what is exactly deep enough, what is one level too
//! deep, and where that is reported.

use super::super::MAX_NESTING;
use super::measure::depth_of;
use super::{BEFORE_EXPRESSION, attempt, error, first_if, in_main, parsed, syntax_error_at};
use crate::diagnostics::Kind;

/// Column of the first byte of the expression in [`in_main`].
const EXPRESSION_COLUMN: usize = BEFORE_EXPRESSION.len() + 1;

fn parentheses(levels: usize) -> String {
    format!("{}1{}", "(".repeat(levels), ")".repeat(levels))
}

fn negations(levels: usize) -> String {
    format!("{}1", "- ".repeat(levels))
}

fn sum(operators: usize) -> String {
    format!("1{}", " + 1".repeat(operators))
}

fn calls(levels: usize) -> String {
    format!("{}1{}", "f(".repeat(levels), ")".repeat(levels))
}

fn if_blocks(levels: usize) -> String {
    format!(
        "fn main() -> i64 {{ {}{}return 0 }}",
        "if c { ".repeat(levels),
        "} ".repeat(levels)
    )
}

fn else_if_chain(links: usize) -> String {
    format!(
        "fn main() -> i64 {{ if c {{ }}{} return 0 }}",
        " else if c { }".repeat(links)
    )
}

/// The deepest program of each shape that the limit allows.
fn deepest_accepted_sources() -> Vec<String> {
    let most = MAX_NESTING - 1;
    vec![
        in_main(&parentheses(most)),
        in_main(&negations(most)),
        in_main(&sum(most)),
        in_main(&format!("1 || {}", parentheses(most - 1))),
        in_main(&calls(most)),
        if_blocks(most),
        if_blocks(most).replace("if c", "while c"),
    ]
}

#[test]
fn a_function_body_is_at_depth_one() {
    assert_eq!(depth_of(&parsed("fn main() -> i64 { return 1 }")), 1);
    assert_eq!(depth_of(&parsed("fn main() -> i64 { return (1) }")), 2);
    assert_eq!(depth_of(&parsed("fn main() -> i64 { return -1 + 2 }")), 3);
    assert_eq!(depth_of(&parsed("fn main() -> i64 { f(1); return 0 }")), 2);
    assert_eq!(
        depth_of(&parsed("fn main() -> i64 { if c { } return 0 }")),
        2
    );
    assert_eq!(
        depth_of(&parsed(
            "fn main() -> i64 { if c { } else if d { } else { } return 0 }"
        )),
        2
    );
}

#[test]
fn the_deepest_accepted_programs_are_exactly_as_deep_as_the_limit() {
    for source in deepest_accepted_sources() {
        assert_eq!(depth_of(&parsed(&source)), MAX_NESTING, "{}", &source[..60]);
    }
}

#[test]
fn parentheses_one_level_too_deep_are_an_error_at_the_parenthesis() {
    let source = in_main(&parentheses(MAX_NESTING));

    assert_eq!(
        syntax_error_at(&source),
        (1, EXPRESSION_COLUMN + MAX_NESTING - 1)
    );
}

#[test]
fn a_unary_operator_one_level_too_deep_is_an_error_at_the_operator() {
    let source = in_main(&negations(MAX_NESTING));

    assert_eq!(
        syntax_error_at(&source),
        (1, EXPRESSION_COLUMN + 2 * (MAX_NESTING - 1))
    );
}

#[test]
fn a_binary_chain_one_operator_too_long_is_an_error_at_that_operator() {
    let source = in_main(&sum(MAX_NESTING));

    assert_eq!(
        syntax_error_at(&source),
        (1, EXPRESSION_COLUMN + 2 + 4 * (MAX_NESTING - 1))
    );
}

#[test]
fn a_right_operand_one_level_too_deep_is_an_error_at_its_operator() {
    let source = in_main(&format!(
        "{}1 + 1{}",
        "(".repeat(MAX_NESTING - 1),
        ")".repeat(MAX_NESTING - 1)
    ));

    assert_eq!(
        syntax_error_at(&source),
        (1, EXPRESSION_COLUMN + MAX_NESTING + 1)
    );
}

#[test]
fn the_innermost_level_that_is_too_deep_is_the_one_reported() {
    let source = in_main(&format!("1 + {}", parentheses(MAX_NESTING - 1)));

    assert_eq!(
        syntax_error_at(&source),
        (1, EXPRESSION_COLUMN + 4 + MAX_NESTING - 2)
    );
}

#[test]
fn a_left_operand_counts_one_level_deeper_than_its_operator() {
    let most = MAX_NESTING - 1;
    for left in [parentheses(most), negations(most), calls(most), sum(most)] {
        let alone = in_main(&left);
        let as_operand = in_main(&format!("{left} == 2"));

        assert!(attempt(&alone).is_ok());
        assert_eq!(
            syntax_error_at(&as_operand),
            (1, EXPRESSION_COLUMN + left.len() + 1)
        );
    }
}

#[test]
fn call_arguments_one_level_too_deep_are_an_error_at_the_parenthesis_of_the_call() {
    let source = in_main(&calls(MAX_NESTING));

    assert_eq!(
        syntax_error_at(&source),
        (1, EXPRESSION_COLUMN + 1 + 2 * (MAX_NESTING - 1))
    );
}

#[test]
fn a_call_statement_counts_its_arguments_like_a_call_expression() {
    let statement = |levels: usize| format!("fn main() -> i64 {{ {}; return 0 }}", calls(levels));

    assert_eq!(depth_of(&parsed(&statement(MAX_NESTING - 1))), MAX_NESTING);
    assert_eq!(
        syntax_error_at(&statement(MAX_NESTING)),
        (1, 21 + 2 * (MAX_NESTING - 1))
    );
}

#[test]
fn a_block_one_level_too_deep_is_an_error_at_its_brace() {
    assert_eq!(
        syntax_error_at(&if_blocks(MAX_NESTING)),
        (1, 25 + 7 * (MAX_NESTING - 1))
    );
}

#[test]
fn an_else_if_chain_of_any_length_adds_no_depth() {
    let links = 50_000;
    let source = else_if_chain(links);

    assert_eq!(depth_of(&parsed(&source)), 2);
    assert_eq!(first_if(&source).else_ifs.len(), links);
}

#[test]
fn a_left_operand_that_is_too_deep_is_reported_before_an_error_to_its_right() {
    let left = parentheses(MAX_NESTING - 1);
    let source = in_main(&format!("{left} == )"));

    assert_eq!(
        syntax_error_at(&source),
        (1, EXPRESSION_COLUMN + left.len() + 1)
    );
}

#[test]
fn constructs_side_by_side_do_not_add_up() {
    let many = 3 * MAX_NESTING;
    let statements = |statement: &str| {
        format!(
            "fn main() -> i64 {{\n{}return 0\n}}\n",
            statement.repeat(many)
        )
    };
    let arguments = vec!["(-1 + 2)"; many].join(", ");
    let sources = [
        statements("if c { } else if d { } else { }\n"),
        statements("while c { }\n"),
        statements("x = -(1 + f(2)) * 3\n"),
        statements("f(1, (2))\n"),
        "fn f() -> i64 { if c { } return (1) }\n".repeat(many),
        in_main(&format!("f({arguments})")),
    ];
    for source in sources {
        assert!(depth_of(&parsed(&source)) <= 6, "{}", &source[..60]);
    }
}

#[test]
fn nesting_far_beyond_the_limit_is_rejected_without_exhausting_the_stack() {
    let huge = 200_000;
    let sources = [
        in_main(&"(".repeat(huge)),
        in_main(&"-".repeat(huge)),
        in_main(&"!".repeat(huge)),
        in_main(&sum(huge)),
        in_main(&format!("1{}", " || 1 && 1".repeat(huge))),
        in_main(&"f(".repeat(huge)),
        in_main(&"f(1, ".repeat(huge)),
        format!("fn main() -> i64 {{ {}", "if c { ".repeat(huge)),
        format!("fn main() -> i64 {{ {}", "while c { ".repeat(huge)),
    ];
    for source in sources {
        let (kind, _, _) = error(&source);

        assert_eq!(kind, Kind::Syntax);
    }
}

/// The stack that parsing, walking and dropping the deepest accepted trees
/// may use in an unoptimised build: three quarters of the 2 MiB that a test
/// thread has, where about 0.9 MiB is measured (see `MAX_NESTING`).
/// Exceeding it aborts the test run with a stack overflow in the thread
/// named below.
const STACK_BUDGET: usize = 3 * 512 * 1024;

#[test]
fn the_deepest_accepted_programs_fit_in_a_small_stack() {
    let worker = std::thread::Builder::new()
        .name("the deepest accepted programs, on a small stack".to_string())
        .stack_size(STACK_BUDGET)
        .spawn(|| {
            deepest_accepted_sources()
                .iter()
                .map(|source| depth_of(&parsed(source)))
                .collect::<Vec<usize>>()
        })
        .expect("the thread starts");

    let depths = worker.join().expect("parsing does not panic");

    assert!(depths.iter().all(|depth| *depth == MAX_NESTING));
}
