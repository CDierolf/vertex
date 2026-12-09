//! What the parser accepts, and the tree it builds.

use super::{
    FACTORIAL, body, first_if, only_function, parsed, render, render_call, shape, statements,
};
use crate::ast::{Statement, TypeName};

// ---- programs and functions ----

#[test]
fn an_empty_file_is_a_program_without_functions() {
    let program = parsed("");

    assert!(program.functions.is_empty());
    assert_eq!(program.node_count, 0);
}

#[test]
fn the_example_program_parses() {
    let program = parsed(FACTORIAL);

    let names: Vec<&str> = program
        .functions
        .iter()
        .map(|function| function.name.name.as_str())
        .collect();
    assert_eq!(names, ["factorial", "main"]);
    assert_eq!(program.functions[0].parameters.len(), 1);
    assert_eq!(program.functions[0].parameters[0].name.name, "n");
    assert_eq!(program.functions[0].return_type.name, TypeName::I64);
    assert!(program.functions[1].parameters.is_empty());
}

#[test]
fn a_function_has_a_name_parameters_a_return_type_and_a_body() {
    let program = parsed("fn pick(flag: Bool, a: i64, b: i64) -> Bool { return flag }");

    let function = only_function(&program);
    let parameters: Vec<(&str, TypeName)> = function
        .parameters
        .iter()
        .map(|parameter| (parameter.name.name.as_str(), parameter.annotation.name))
        .collect();
    assert_eq!(function.name.name, "pick");
    assert_eq!(
        parameters,
        [
            ("flag", TypeName::Bool),
            ("a", TypeName::I64),
            ("b", TypeName::I64)
        ]
    );
    assert_eq!(function.return_type.name, TypeName::Bool);
    assert_eq!(function.body.statements.len(), 1);
}

#[test]
fn a_parameter_list_may_span_lines() {
    let program = parsed("fn f(\na: i64,\nb: i64\n) -> i64 { return a }\n");

    assert_eq!(only_function(&program).parameters.len(), 2);
}

#[test]
fn functions_follow_each_other_without_separators() {
    let program =
        parsed("fn a() -> i64 { return 1 }\nfn b() -> i64 { return 2 } fn c() -> i64 { return 3 }");

    assert_eq!(program.functions.len(), 3);
}

// ---- statements ----

#[test]
fn a_let_records_mutability_name_annotation_and_value() {
    let all = statements(&body(&[
        "let a = 1",
        "let mut b: i64 = 2",
        "let c: Bool = true",
    ]));

    let facts: Vec<(bool, &str, Option<TypeName>, String)> = all
        .iter()
        .filter_map(|statement| match statement {
            Statement::Let(statement) => Some((
                statement.mutable,
                statement.name.name.as_str(),
                statement.annotation.map(|annotation| annotation.name),
                render(&statement.value),
            )),
            _ => None,
        })
        .collect();
    assert_eq!(
        facts,
        [
            (false, "a", None, "1".to_string()),
            (true, "b", Some(TypeName::I64), "2".to_string()),
            (false, "c", Some(TypeName::Bool), "true".to_string()),
        ]
    );
}

#[test]
fn an_assignment_has_a_target_and_a_value() {
    let all = statements(&body(&["x = y + 1"]));

    match &all[0] {
        Statement::Assign(statement) => {
            assert_eq!(statement.target.name, "x");
            assert_eq!(render(&statement.value), "(y + 1)");
        }
        other => panic!("expected an assignment, found {other:?}"),
    }
}

#[test]
fn a_call_may_be_a_statement() {
    let all = statements(&body(&["f(1, x)"]));

    match &all[0] {
        Statement::Call(call) => assert_eq!(render_call(call), "f(1, x)"),
        other => panic!("expected a call statement, found {other:?}"),
    }
}

#[test]
fn a_while_has_a_condition_and_a_body() {
    let all = statements(&body(&["while i < 10 { i = i + 1 }"]));

    match &all[0] {
        Statement::While(statement) => {
            assert_eq!(render(&statement.condition), "(i < 10)");
            assert_eq!(statement.body.statements.len(), 1);
        }
        other => panic!("expected a while, found {other:?}"),
    }
}

#[test]
fn an_if_may_stand_without_else() {
    let statement = first_if(&body(&["if c { return 1 }"]));

    assert_eq!(render(&statement.condition), "c");
    assert!(statement.else_ifs.is_empty());
    assert!(statement.else_block.is_none());
}

#[test]
fn an_else_takes_a_block() {
    let statement = first_if(&body(&["if c { return 1 } else { return 2 }"]));

    assert!(statement.else_ifs.is_empty());
    assert_eq!(
        statement.else_block.map(|block| block.statements.len()),
        Some(1)
    );
}

#[test]
fn an_else_takes_another_if() {
    let statement = first_if(&body(&[
        "if a { return 1 } else if b { return 2 } else { return 3 }",
    ]));

    assert_eq!(render(&statement.condition), "a");
    assert_eq!(statement.else_ifs.len(), 1);
    assert_eq!(render(&statement.else_ifs[0].condition), "b");
    assert_eq!(statement.else_ifs[0].block.statements.len(), 1);
    assert!(statement.else_block.is_some());
}

#[test]
fn an_else_if_chain_is_a_list_of_clauses_in_source_order() {
    let statement = first_if(&body(&[
        "if a { } else if b { } else if c { f(1) } else if d { }",
    ]));

    let conditions: Vec<String> = statement
        .else_ifs
        .iter()
        .map(|clause| render(&clause.condition))
        .collect();
    assert_eq!(conditions, ["b", "c", "d"]);
    assert_eq!(statement.else_ifs[1].block.statements.len(), 1);
    assert!(statement.else_block.is_none());
}

#[test]
fn a_terminator_may_be_omitted_before_a_closing_brace() {
    assert_eq!(statements("fn main() -> i64 { return 1 }").len(), 1);
    assert_eq!(
        statements("fn main() -> i64 { let a = 1; return a }").len(),
        2
    );
    assert_eq!(statements("fn main() -> i64 { f(); return 1; }").len(), 2);
}

#[test]
fn if_and_while_take_no_terminator() {
    assert_eq!(
        statements("fn main() -> i64 { if c { } return 2 }").len(),
        2
    );
    assert_eq!(
        statements("fn main() -> i64 { while c { } return 2 }").len(),
        2
    );
}

#[test]
fn the_accepted_rows_of_the_corner_case_table_parse_as_the_table_says() {
    let rows = [
        (body(&["x = a +", "b"]), 2),
        ("fn main() -> i64 {\nreturn\nx\n}\n".to_string(), 1),
        (body(&["let x =", "5"]), 2),
        (body(&["f(a,", "b)"]), 2),
        (body(&["if c { return 1 }", "else { return 2 }"]), 2),
        (body(&["if c { return 1 } else", "{ return 2 }"]), 2),
        (body(&["x = 1;"]), 2),
        (body(&["x = 1 // note"]), 2),
        (body(&["f(1)"]), 2),
    ];
    for (source, count) in rows {
        assert_eq!(statements(&source).len(), count, "{source:?}");
    }
}

#[test]
fn a_statement_continued_on_the_next_line_is_one_statement() {
    let Statement::Assign(sum) = statements(&body(&["x = a +", "b"])).remove(0) else {
        panic!("expected an assignment");
    };
    let Statement::Return(value) = statements("fn main() -> i64 {\nreturn\nx\n}\n").remove(0)
    else {
        panic!("expected a return");
    };
    let Statement::Call(call) = statements(&body(&["f(a,", "b)"])).remove(0) else {
        panic!("expected a call");
    };
    let split = first_if(&body(&["if c { return 1 }", "else { return 2 }"]));

    assert_eq!(render(&sum.value), "(a + b)");
    assert_eq!(render(&value.value), "x");
    assert_eq!(render_call(&call), "f(a, b)");
    assert!(split.else_block.is_some());
}

// ---- expressions ----

#[test]
fn literals_and_names_are_primary_expressions() {
    assert_eq!(shape("0"), "0");
    assert_eq!(shape("9223372036854775807"), "9223372036854775807");
    assert_eq!(shape("true"), "true");
    assert_eq!(shape("false"), "false");
    assert_eq!(shape("x"), "x");
}

#[test]
fn every_binary_operator_is_parsed() {
    for text in [
        "||", "&&", "==", "!=", "<", "<=", ">", ">=", "+", "-", "*", "/", "%",
    ] {
        assert_eq!(shape(&format!("a {text} b")), format!("(a {text} b)"));
    }
}

#[test]
fn precedence_rises_from_or_to_multiplication() {
    assert_eq!(shape("a || b && c"), "(a || (b && c))");
    assert_eq!(shape("a && b == c"), "(a && (b == c))");
    assert_eq!(shape("a == b < c"), "(a == (b < c))");
    assert_eq!(shape("a < b + c"), "(a < (b + c))");
    assert_eq!(shape("a + b * c"), "(a + (b * c))");
    assert_eq!(shape("a * b + c"), "((a * b) + c)");
    assert_eq!(
        shape("a || b && c == d < e + f * g"),
        "(a || (b && (c == (d < (e + (f * g))))))"
    );
}

#[test]
fn operators_of_one_level_share_precedence() {
    assert_eq!(shape("a == b != c"), "((a == b) != c)");
    assert_eq!(shape("a < b >= c"), "((a < b) >= c)");
    assert_eq!(shape("a - b + c"), "((a - b) + c)");
    assert_eq!(shape("a / b % c * d"), "(((a / b) % c) * d)");
}

#[test]
fn binary_operators_are_left_associative() {
    assert_eq!(shape("a - b - c"), "((a - b) - c)");
    assert_eq!(shape("a || b || c"), "((a || b) || c)");
    assert_eq!(shape("1 < 2 < 3"), "((1 < 2) < 3)");
}

#[test]
fn unary_operators_bind_tighter_than_binary_ones() {
    assert_eq!(shape("-a * b"), "((-a) * b)");
    assert_eq!(shape("a - -b"), "(a - (-b))");
    assert_eq!(shape("!a == b"), "((!a) == b)");
    assert_eq!(shape("!a && !b"), "((!a) && (!b))");
}

#[test]
fn unary_operators_nest() {
    assert_eq!(shape("- -a"), "(-(-a))");
    assert_eq!(shape("!!a"), "(!(!a))");
    assert_eq!(shape("-!a"), "(-(!a))");
}

#[test]
fn parentheses_are_kept_in_the_tree() {
    assert_eq!(shape("(a + b) * c"), "([(a + b)] * c)");
    assert_eq!(shape("((a))"), "[[a]]");
    assert_eq!(shape("!(a && b)"), "(![(a && b)])");
}

#[test]
fn calls_take_any_number_of_arguments() {
    assert_eq!(shape("f()"), "f()");
    assert_eq!(shape("f(1)"), "f(1)");
    assert_eq!(shape("f(1, g(2), x + 1)"), "f(1, g(2), (x + 1))");
    assert_eq!(shape("-f(1) * 2"), "((-f(1)) * 2)");
}

#[test]
fn an_expression_may_span_lines_after_an_operator_or_inside_parentheses() {
    assert_eq!(shape("a +\nb"), "(a + b)");
    assert_eq!(shape("(a\n+ b)"), "[(a + b)]");
    assert_eq!(shape("f(a,\nb)"), "f(a, b)");
}
