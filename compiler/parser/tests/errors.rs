//! What the parser rejects, and where it reports the error
//! (specification section 3.1).

use super::super::MAX_NESTING;
use super::{attempt, body, error, in_main, syntax_error_at};
use crate::diagnostics::Kind;

// ---- syntax errors: the rejected rows of ADR-0002's table ----

#[test]
fn two_statements_on_one_line_need_a_terminator() {
    assert_eq!(syntax_error_at(&body(&["let a = 1 let b = 2"])), (2, 11));
}

#[test]
fn a_line_that_starts_with_an_operator_is_an_error_at_the_operator() {
    assert_eq!(syntax_error_at(&body(&["x = a", "+ b"])), (3, 1));
    assert_eq!(syntax_error_at(&body(&["x = a", "- b"])), (3, 1));
}

#[test]
fn a_callee_and_its_arguments_on_separate_lines_is_an_error_at_the_callee() {
    assert_eq!(syntax_error_at(&body(&["f", "(a)"])), (2, 1));
}

#[test]
fn an_opening_brace_on_the_next_line_is_an_error_at_the_inserted_terminator() {
    assert_eq!(syntax_error_at(&body(&["if c", "{ return 1 }"])), (2, 5));
    assert_eq!(syntax_error_at("fn main() -> i64\n{ return 1 }\n"), (1, 17));
}

#[test]
fn an_empty_statement_is_an_error_at_its_terminator() {
    assert_eq!(syntax_error_at(&body(&["x = 1;;"])), (2, 7));
    assert_eq!(syntax_error_at(&body(&["x = 1", ";"])), (3, 1));
    assert_eq!(syntax_error_at("fn main() -> i64 { ; }"), (1, 20));
}

#[test]
fn a_semicolon_after_an_if_or_a_while_is_an_empty_statement() {
    assert_eq!(syntax_error_at(&body(&["if c { };"])), (2, 9));
    assert_eq!(syntax_error_at(&body(&["while c { };"])), (2, 12));
    assert_eq!(syntax_error_at(&body(&["if c { } else { };"])), (2, 18));
}

#[test]
fn nothing_follows_the_block_of_an_else() {
    assert_eq!(
        syntax_error_at(&body(&["if c { } else { } else { }"])),
        (2, 19)
    );
    assert_eq!(
        syntax_error_at(&body(&["if c { } else { } else if d { }"])),
        (2, 19)
    );
}

#[test]
fn a_trailing_comma_is_an_error_at_the_closing_parenthesis() {
    assert_eq!(syntax_error_at(&body(&["f(a, b,)"])), (2, 8));
    assert_eq!(
        syntax_error_at("fn f(a: i64,) -> i64 { return a }"),
        (1, 13)
    );
}

#[test]
fn an_expression_other_than_a_call_is_not_a_statement() {
    assert_eq!(syntax_error_at(&body(&["1 + 2"])), (2, 1));
    assert_eq!(syntax_error_at(&body(&["- b"])), (2, 1));
    assert_eq!(syntax_error_at(&body(&["(f(1))"])), (2, 1));
    assert_eq!(syntax_error_at(&body(&["true"])), (2, 1));
}

#[test]
fn an_identifier_that_starts_a_statement_needs_an_assignment_or_a_call() {
    assert_eq!(syntax_error_at(&body(&["x == 1"])), (2, 1));
    assert_eq!(syntax_error_at(&body(&["x"])), (2, 1));
    assert_eq!(syntax_error_at(&body(&["  x + 1"])), (2, 3));
    assert_eq!(syntax_error_at("fn main() -> i64 { x }"), (1, 20));
}

#[test]
fn a_call_statement_must_end_after_its_closing_parenthesis() {
    assert_eq!(syntax_error_at(&body(&["f(1) + 2"])), (2, 6));
}

#[test]
fn a_let_broken_before_its_equals_sign_is_an_error_at_the_inserted_terminator() {
    assert_eq!(syntax_error_at(&body(&["let x: i64", "= 5"])), (2, 11));
}

#[test]
fn a_missing_closing_brace_is_an_error_at_end_of_file() {
    assert_eq!(syntax_error_at("fn main() -> i64 {\nreturn 1\n"), (3, 1));
    assert_eq!(syntax_error_at("fn main() -> i64 {\nreturn 1"), (2, 9));
}

// ---- syntax errors: the rest of the grammar ----

#[test]
fn only_functions_may_stand_at_the_top_level() {
    assert_eq!(syntax_error_at("let x = 1"), (1, 1));
    assert_eq!(syntax_error_at("fn main() -> i64 { return 1 }\nx"), (2, 1));
    assert_eq!(syntax_error_at("fn main() -> i64 { return 1 };"), (1, 30));
    assert_eq!(syntax_error_at("fn main() -> i64 { return 1 } }"), (1, 31));
}

#[test]
fn a_function_header_is_checked_token_by_token() {
    assert_eq!(syntax_error_at("fn"), (1, 3));
    assert_eq!(syntax_error_at("fn 1() -> i64 { return 1 }"), (1, 4));
    assert_eq!(syntax_error_at("fn if() -> i64 { return 1 }"), (1, 4));
    assert_eq!(syntax_error_at("fn f -> i64 { return 1 }"), (1, 6));
    assert_eq!(syntax_error_at("fn f( -> i64 { return 1 }"), (1, 7));
    assert_eq!(syntax_error_at("fn f(a) -> i64 { return 1 }"), (1, 7));
    assert_eq!(syntax_error_at("fn f(a: ) -> i64 { return 1 }"), (1, 9));
    assert_eq!(syntax_error_at("fn f(a: int) -> i64 { return 1 }"), (1, 9));
    assert_eq!(
        syntax_error_at("fn f(a: i64 b: i64) -> i64 { return 1 }"),
        (1, 13)
    );
    assert_eq!(syntax_error_at("fn f() { return 1 }"), (1, 8));
    assert_eq!(syntax_error_at("fn f() -> { return 1 }"), (1, 11));
    assert_eq!(syntax_error_at("fn f() -> i64 return 1"), (1, 15));
}

#[test]
fn a_function_may_not_be_nested() {
    assert_eq!(
        syntax_error_at("fn main() -> i64 { fn g() -> i64 { return 1 } return 1 }"),
        (1, 20)
    );
}

#[test]
fn a_let_is_checked_token_by_token() {
    assert_eq!(syntax_error_at(&body(&["let = 1"])), (2, 5));
    assert_eq!(syntax_error_at(&body(&["let fn = 1"])), (2, 5));
    assert_eq!(syntax_error_at(&body(&["let mut mut x = 1"])), (2, 9));
    assert_eq!(syntax_error_at(&body(&["let x: = 1"])), (2, 8));
    assert_eq!(syntax_error_at(&body(&["let x 1"])), (2, 7));
    assert_eq!(syntax_error_at(&body(&["let x = ;"])), (2, 9));
}

#[test]
fn a_return_needs_an_expression() {
    assert_eq!(syntax_error_at("fn main() -> i64 { return }"), (1, 27));
    assert_eq!(syntax_error_at("fn main() -> i64 { return; }"), (1, 26));
    assert_eq!(syntax_error_at("fn main() -> i64 {\nreturn\n}"), (3, 1));
}

#[test]
fn an_if_and_a_while_need_a_condition_and_a_block() {
    assert_eq!(syntax_error_at(&body(&["if { }"])), (2, 4));
    assert_eq!(syntax_error_at(&body(&["if c return 1"])), (2, 6));
    assert_eq!(syntax_error_at(&body(&["while c x = 1"])), (2, 9));
    assert_eq!(syntax_error_at(&body(&["while { }"])), (2, 7));
}

#[test]
fn an_else_needs_an_if_before_it_and_a_block_or_an_if_after_it() {
    assert_eq!(syntax_error_at(&body(&["else { }"])), (2, 1));
    assert_eq!(syntax_error_at(&body(&["if c { } else return 1"])), (2, 15));
    assert_eq!(
        syntax_error_at(&body(&["if c { } else while c { }"])),
        (2, 15)
    );
}

#[test]
fn an_incomplete_expression_is_an_error_at_the_token_that_cannot_continue_it() {
    assert_eq!(syntax_error_at(&body(&["x = 1 +"])), (3, 1));
    assert_eq!(syntax_error_at(&body(&["x = (1 + 2"])), (3, 1));
    assert_eq!(syntax_error_at(&body(&["x = 1 2"])), (2, 7));
    assert_eq!(syntax_error_at(&body(&["x = = 1"])), (2, 5));
    assert_eq!(syntax_error_at(&body(&["x = f(1 2)"])), (2, 9));
    assert_eq!(syntax_error_at(&body(&["x = ()"])), (2, 6));
    assert_eq!(syntax_error_at(&body(&["x = a b"])), (2, 7));
    assert_eq!(syntax_error_at(&body(&["x = *a"])), (2, 5));
    assert_eq!(syntax_error_at(&body(&["x = i64"])), (2, 5));
}

#[test]
fn a_parser_reports_exactly_one_syntax_error() {
    let (kind, line, column) = error("fn f( { ; ) fn 1 2 3");

    assert_eq!((kind, line, column), (Kind::Syntax, 1, 7));
}

// ---- messages ----

/// The message of the one diagnostic for `source`.
fn message(source: &str) -> String {
    let errors = attempt(source).expect_err("the source is rejected");
    assert_eq!(errors.len(), 1, "{source:?}");
    errors[0].message.clone()
}

#[test]
fn a_message_names_what_was_expected_and_what_was_found() {
    assert_eq!(message("fn 1"), "expected a function name, found `1`");
    assert_eq!(message("let"), "expected `fn`, found `let`");
    assert_eq!(message("fn f"), "expected `(`, found end of line");
    assert_eq!(
        message("fn f("),
        "expected a parameter name, found end of file"
    );
    assert_eq!(message("fn f(a: i64 b"), "expected `,` or `)`, found `b`");
    assert_eq!(message("fn f() -> x"), "expected a type, found `x`");
    assert_eq!(
        message(&body(&["x = +"])),
        "expected an expression, found `+`"
    );
    assert_eq!(message(&body(&["x = (1"])), "expected `)`, found `return`");
    assert_eq!(
        message(&body(&["x = f(1 2)"])),
        "expected `,` or `)`, found `2`"
    );
    assert_eq!(
        message(&body(&["x = 1 2"])),
        "expected the end of the statement, found `2`"
    );
    assert_eq!(
        message(&body(&[";"])),
        "expected a statement or `}`, found `;`"
    );
    assert_eq!(
        message(&body(&["if c { } else x"])),
        "expected `{` or `if`, found `x`"
    );
    assert_eq!(
        message(&body(&["let 1"])),
        "expected a variable name, found `1`"
    );
}

#[test]
fn a_name_that_starts_no_statement_gets_its_own_message() {
    assert_eq!(
        message(&body(&["x + 1"])),
        "expected `=` or `(` after `x`: only an assignment or a call may start with a name"
    );
}

#[test]
fn the_nesting_message_names_the_limit() {
    let source = in_main(&"(".repeat(MAX_NESTING + 1));

    assert_eq!(
        message(&source),
        format!("nesting is deeper than {MAX_NESTING} levels")
    );
}
