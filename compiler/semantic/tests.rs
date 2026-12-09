use super::*;
use crate::{lexer, parser};

fn parse(source: &str) -> Program {
    parser::parse(&lexer::lex(source.as_bytes()).expect("lexing")).expect("parsing")
}

fn accept(source: &str) {
    check(&parse(source)).expect("checking");
}

// The marker is not part of the input. It pins the diagnostic's byte position.
fn reject(marked: &str, expected: Kind) {
    let (prefix, suffix) = marked.split_once('$').expect("position marker");
    let position = Position::new(
        prefix.bytes().filter(|byte| *byte == b'\n').count() + 1,
        prefix.rsplit('\n').next().unwrap().len() + 1,
    );
    let program = parse(&format!("{prefix}{suffix}"));
    let diagnostics = check(&program).expect_err(marked);
    assert_eq!(
        diagnostics
            .iter()
            .map(|d| (d.kind, d.position))
            .collect::<Vec<_>>(),
        vec![(expected, position)],
        "{marked}"
    );
}

#[test]
fn name_resolution_diagnostics() {
    use Kind::*;
    for (source, kind) in [
        ("fn main() -> i64 { return $x }", UnknownName),
        ("fn main() -> i64 { return $f() }", UnknownName),
        ("fn main() -> i64 { $x = 1; return 0 }", UnknownName),
        ("fn main() -> i64 { let x = $x; return 0 }", UnknownName),
        (
            "fn main() -> i64 { if true { let x = 1 } return $x }",
            UnknownName,
        ),
        ("fn main() -> i64 { let x = 1; return $x() }", NotAFunction),
        (
            "fn f(x: i64) -> i64 { return $x() } fn main() -> i64 { return 0 }",
            NotAFunction,
        ),
        ("fn main() -> i64 { return $main }", NotAValue),
        ("fn main() -> i64 { return $main(1) }", WrongArity),
        (
            "fn f(x: i64) -> i64 { return x } fn main() -> i64 { return $f() }",
            WrongArity,
        ),
        (
            "fn main() -> i64 { return 1 } fn $main() -> Bool { return true }",
            DuplicateDeclaration,
        ),
        (
            "fn f(x: i64, $x: Bool) -> i64 { return x } fn main() -> i64 { return 0 }",
            DuplicateDeclaration,
        ),
        (
            "fn f(x: i64) -> i64 { let $x = true; return x } fn main() -> i64 { return 0 }",
            DuplicateDeclaration,
        ),
        (
            "fn main() -> i64 { let x = 1; let $x = true; return x }",
            DuplicateDeclaration,
        ),
        (
            "fn main() -> i64 { let x = 1; $x = 2; return x }",
            ImmutableAssignment,
        ),
        (
            "fn f(x: i64) -> i64 { $x = 2; return x } fn main() -> i64 { return 0 }",
            ImmutableAssignment,
        ),
        (
            "fn main() -> i64 { $main = 2; return 0 }",
            ImmutableAssignment,
        ),
    ] {
        reject(source, kind);
    }
}

#[test]
fn operator_signatures_and_expected_types() {
    accept(
        "fn main() -> i64 { let a = -1 + 2 - 3 * 4 / 5 % 6; let b = 1 < 2 && 1 <= 2 && 3 > 2 && 3 >= 2; let c = b == true || false != !b; let d = a != 0 && a == 1; return a }",
    );
    for operator in ["+", "-", "*", "/", "%", "<", "<=", ">", ">="] {
        reject(
            &format!("fn main() -> i64 {{ let x = $true {operator} false; return 0 }}"),
            Kind::TypeMismatch,
        );
        reject(
            &format!("fn main() -> i64 {{ let x = 1 {operator} $false; return 0 }}"),
            Kind::TypeMismatch,
        );
    }
    for operator in ["&&", "||"] {
        reject(
            &format!("fn main() -> i64 {{ let x = $1 {operator} 2; return 0 }}"),
            Kind::TypeMismatch,
        );
        reject(
            &format!("fn main() -> i64 {{ let x = true {operator} $2; return 0 }}"),
            Kind::TypeMismatch,
        );
    }
    for operator in ["==", "!="] {
        reject(
            &format!("fn main() -> i64 {{ let x = true {operator} $1; return 0 }}"),
            Kind::TypeMismatch,
        );
        reject(
            &format!("fn main() -> i64 {{ let x = 1 {operator} $true; return 0 }}"),
            Kind::TypeMismatch,
        );
    }
    for source in [
        "fn main() -> i64 { return !$5 }",
        "fn main() -> i64 { return -$true }",
        "fn main() -> i64 { return $(true) }",
        "fn main() -> i64 { let x: Bool = $1; return 0 }",
        "fn main() -> i64 { let mut x = 1; x = $false; return 0 }",
        "fn main() -> i64 { if $1 { return 1 } return 0 }",
        "fn main() -> i64 { while $1 { return 1 } return 0 }",
        "fn main() -> i64 { if false { return 0 } else if $1 { return 0 } return 0 }",
        "fn f(x: Bool, y: Bool) -> i64 { return 0 } fn main() -> i64 { return f($1, 2) }",
        "fn f(x: Bool, y: Bool) -> i64 { return 0 } fn main() -> i64 { f(true, $2); return 0 }",
    ] {
        reject(source, Kind::TypeMismatch);
    }
    reject(
        "fn main() -> i64 { let x = $1 < 2 < 3; return 0 }",
        Kind::TypeMismatch,
    );
}

#[test]
fn return_and_main_rules() {
    use Kind::*;
    for (source, kind) in [
        ("$fn f() -> i64 { return 1 }", MissingMain),
        ("$", MissingMain),
        ("fn $main(x: i64) -> i64 { return x }", MainSignature),
        ("fn $main() -> Bool { return true }", MainSignature),
        ("fn main() -> i64 { $}", MissingReturn),
        ("fn main() -> i64 { if true { return 1 } $}", MissingReturn),
        (
            "fn main() -> i64 { while true { return 1 } $}",
            MissingReturn,
        ),
        (
            "fn main() -> i64 { if true { return 1 } else if false { } else { return 2 } $}",
            MissingReturn,
        ),
        ("fn main() -> i64 { return 1; $x = 2 }", UnknownName),
        (
            "fn main() -> i64 { return 1; let x: i64 = $true }",
            TypeMismatch,
        ),
    ] {
        reject(source, kind);
    }
    accept(
        "fn main() -> i64 { if true { return 1 } else if false { return 2 } else { return 3 } }",
    );
    accept("fn main() -> i64 { let mut x = 0; return 1; x = 2 }");
    accept("fn main() -> i64 { while true { return 1 } return 0 }");
    accept(
        "fn main() -> i64 { return helper(2) } fn helper(x: i64) -> i64 { if x == 0 { return main() } else { return helper(x - 1) } }",
    );
}

#[test]
fn side_tables_preserve_shadowing_and_call_statement_identity() {
    let program = parse(
        "fn main() -> i64 { let mut x = 1; if true { let x = x + 1; f(x) } x = f(x); return x } fn f(v: i64) -> i64 { return v }",
    );
    let checked = check(&program).unwrap();
    let main = &program.functions[0];
    let f = &program.functions[1];
    assert_eq!(checked.main(), main.name.id);
    assert_eq!(
        checked.declaration(f.name.id),
        Some(Declaration::Function { index: 1 })
    );
    assert_eq!(
        checked.declaration(f.parameters[0].name.id),
        Some(Declaration::Parameter { ty: Type::I64 })
    );
    let statements = &main.body.statements;
    let Statement::Let(outer) = &statements[0] else {
        panic!("outer let")
    };
    let Statement::If(branch) = &statements[1] else {
        panic!("if")
    };
    let Statement::Let(inner) = &branch.then_block.statements[0] else {
        panic!("inner let")
    };
    let ExpressionKind::Binary { left, right, .. } = &inner.value.kind else {
        panic!("binary")
    };
    let ExpressionKind::Name(name) = &left.kind else {
        panic!("name")
    };
    assert_eq!(checked.resolution(name.id), Some(outer.name.id));
    assert_eq!(checked.expression_type(left.id), Some(Type::I64));
    assert_eq!(checked.expression_type(right.id), Some(Type::I64));
    assert_eq!(checked.expression_type(inner.value.id), Some(Type::I64));
    assert_eq!(
        checked.expression_type(branch.condition.id),
        Some(Type::Bool)
    );
    assert_eq!(
        checked.declaration(outer.name.id),
        Some(Declaration::Local {
            ty: Type::I64,
            mutable: true
        })
    );
    assert_eq!(
        checked.declaration(inner.name.id),
        Some(Declaration::Local {
            ty: Type::I64,
            mutable: false
        })
    );
    let Statement::Call(call) = &branch.then_block.statements[1] else {
        panic!("call")
    };
    let ExpressionKind::Name(arg) = &call.arguments[0].kind else {
        panic!("argument")
    };
    assert_eq!(checked.resolution(call.callee.id), Some(f.name.id));
    assert_eq!(checked.resolution(arg.id), Some(inner.name.id));
    let Statement::Assign(assignment) = &statements[2] else {
        panic!("assignment")
    };
    assert_eq!(
        checked.resolution(assignment.target.id),
        Some(outer.name.id)
    );
    assert_eq!(
        checked.expression_type(assignment.value.id),
        Some(Type::I64)
    );
    let ExpressionKind::Call(call) = &assignment.value.kind else {
        panic!("call expression")
    };
    assert_eq!(checked.resolution(call.callee.id), Some(f.name.id));
    assert_eq!(checked.expression_type(f.name.id), None);
    assert_eq!(checked.resolution(main.name.id), None);
    assert_eq!(checked.declaration(NodeId::new(program.node_count)), None);
}

#[test]
fn shared_namespace_and_scope_lifetime() {
    accept(
        "fn f() -> i64 { return 7 } fn main() -> i64 { let f = f(); if true { let f = f + 1; let mut z = f; z = 2 } return f }",
    );
    accept("fn main() -> i64 { if true { let x = 1 } else { let x = false } return 0 }");
    accept(
        "fn f(x: i64) -> i64 { if true { let x = true; if x { return 3 } } return x } fn main() -> i64 { return f(0) }",
    );
    reject(
        "fn main() -> i64 { let main = 1; return $main() }",
        Kind::NotAFunction,
    );
    reject(
        "fn main() -> i64 { if true { let x = 1 } else { return $x } return 0 }",
        Kind::UnknownName,
    );
}

#[test]
fn errors_are_sorted_and_do_not_cascade() {
    let program = parse("fn f() -> i64 { return missing } fn f() -> Bool { return true }");
    let errors = check(&program).unwrap_err();
    assert_eq!(
        errors.iter().map(|d| d.kind).collect::<Vec<_>>(),
        vec![
            Kind::MissingMain,
            Kind::UnknownName,
            Kind::DuplicateDeclaration
        ]
    );
    reject(
        "fn main() -> i64 { let x = $missing; return x + 1 }",
        Kind::UnknownName,
    );
    reject(
        "fn main() -> i64 { return !(1 + $false) }",
        Kind::TypeMismatch,
    );
    reject(
        "fn main() -> i64 { return ($missing) + 1 }",
        Kind::UnknownName,
    );
    reject(
        "fn f(x: i64) -> Bool { return true } fn main() -> i64 { return f($missing) }",
        Kind::UnknownName,
    );
}

#[test]
fn checker_handles_maximum_parser_depth_on_two_mib_stack() {
    let depth = parser::MAX_NESTING - 1;
    // Parse outside the worker so this checks the checker's own stack budget.
    let sources = [
        format!("fn main() -> i64 {{ return {}1 }}", "-".repeat(depth)),
        format!(
            "fn main() -> i64 {{ return {}1{} }}",
            "(".repeat(depth),
            ")".repeat(depth)
        ),
        format!("fn main() -> i64 {{ return 1{} }}", " + 1".repeat(depth)),
        format!(
            "fn id(x: i64) -> i64 {{ return x }} fn main() -> i64 {{ return {}1{} }}",
            "id(".repeat(depth),
            ")".repeat(depth)
        ),
        format!(
            "fn main() -> i64 {{ {}return 1 {} return 0 }}",
            "if true { ".repeat(depth),
            "}".repeat(depth)
        ),
    ];
    for source in sources {
        let program = parse(&source);
        std::thread::Builder::new()
            .stack_size(2 * 1024 * 1024)
            .spawn(move || {
                check(&program).expect("maximum-depth tree");
                program
            })
            .unwrap()
            .join()
            .unwrap();
    }
}

#[test]
fn flat_else_if_chain_and_locals_are_iterative() {
    let source = format!(
        "fn main() -> i64 {{ if false {{ return 1 }} {} else {{ return 0 }} }}",
        "else if false { return 1 } ".repeat(1024)
    );
    accept(&source);
    let mut source = String::from("fn main() -> i64 {");
    for index in 0..2048 {
        use std::fmt::Write;
        write!(&mut source, "let x{index} = 1;").unwrap();
    }
    source.push_str("return x2047 }");
    accept(&source);
}

#[test]
fn independent_operand_errors_are_not_cascades() {
    use Kind::*;
    for (marked, kinds) in [
        (
            "fn main() -> i64 { return $true + $missing }",
            [TypeMismatch, UnknownName],
        ),
        (
            "fn main() -> i64 { return $missing + $true }",
            [UnknownName, TypeMismatch],
        ),
        (
            "fn main() -> i64 { return $true + (1 + $false) }",
            [TypeMismatch, TypeMismatch],
        ),
        (
            "fn main() -> i64 { if $1 && $missing { return 1 } return 0 }",
            [TypeMismatch, UnknownName],
        ),
        (
            "fn main() -> i64 { if $true < $missing { return 1 } return 0 }",
            [TypeMismatch, UnknownName],
        ),
        (
            "fn f(a: i64, b: i64) -> i64 { return a } fn main() -> i64 { return f($true, $missing) }",
            [TypeMismatch, UnknownName],
        ),
        (
            "fn f(a: i64, b: i64) -> i64 { return a } fn main() -> i64 { return f($missing, $true) }",
            [UnknownName, TypeMismatch],
        ),
        (
            "fn main() -> i64 { let x: Bool = $1; return $x }",
            [TypeMismatch, TypeMismatch],
        ),
        (
            "fn main() -> i64 { return $nope(1, $missing) }",
            [UnknownName, UnknownName],
        ),
    ] {
        let mut source = String::new();
        let mut positions = Vec::new();
        for character in marked.chars() {
            if character == '$' {
                positions.push(Position::new(1, source.len() + 1));
            } else {
                source.push(character);
            }
        }
        let expected: Vec<_> = kinds.into_iter().zip(positions).collect();
        let program = parse(&source);
        let actual: Vec<_> = check(&program)
            .unwrap_err()
            .iter()
            .map(|d| (d.kind, d.position))
            .collect();
        assert_eq!(actual, expected, "{marked}");
    }
    reject(
        "fn main() -> i64 { let x = true == $missing; return 0 }",
        UnknownName,
    );
    reject(
        "fn main() -> i64 { let x = $missing != true; return 0 }",
        UnknownName,
    );
    accept(
        "fn f(b: Bool) -> i64 { if b { return 1 } return 0 } fn main() -> i64 { return f(true) }",
    );
    reject(
        "fn f(x: i64) -> Bool { return true } fn main() -> i64 { return f($true) }",
        TypeMismatch,
    );
}
