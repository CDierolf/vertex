//! The IR that lowering gives for each construct, as text.

use super::*;

/// The text of a program's lowering, after the line that names the entry.
fn text(source: &str) -> String {
    let text = lowered(source).to_string();
    let (_, functions) = text.split_once("\n\n").expect("an entry line");
    functions.to_owned()
}

#[track_caller]
fn assert_text(source: &str, expected: &str) {
    let found = text(source);
    assert_eq!(found, expected, "\n{source}\ngave\n{found}");
}

#[test]
fn the_factorial_example_lowers_to_this() {
    let source = include_str!("../../../../examples/factorial.vtx");
    let expected = "\
entry f1

fn f0 factorial(s0: i64) -> i64 {
  b0:
    v0 = load s0
    v1 = integer 1
    v2 = less_equal v0, v1
    branch v2, b1, b2
  b1:
    v3 = integer 1
    return v3
  b2:
    v4 = load s0
    v5 = load s0
    v6 = integer 1
    v7 = subtract v5, v6
    v8 = call f0(v7)
    v9 = multiply v4, v8
    return v9
}

fn f1 main() -> i64 {
  b0:
    v0 = integer 5
    v1 = call f0(v0)
    return v1
}
";
    assert_eq!(lowered(source).to_string(), expected);
}

#[test]
fn a_let_and_an_assignment_store_to_the_slot_of_the_variable() {
    assert_text(
        "fn main() -> i64 { let mut x = 1; let y: i64 = x + 2; x = y; return x }",
        "\
fn f0 main() -> i64 {
    slot s0: i64
    slot s1: i64
  b0:
    v0 = integer 1
    store s0, v0
    v1 = load s0
    v2 = integer 2
    v3 = add v1, v2
    store s1, v3
    v4 = load s1
    store s0, v4
    v5 = load s0
    return v5
}
",
    );
}

#[test]
fn parameters_are_the_first_slots_and_locals_follow_with_their_types() {
    assert_text(
        "fn pick(flag: Bool, n: i64) -> i64 { let seen = flag; let m = n; return m }
         fn main() -> i64 { return pick(true, 2) }",
        "\
fn f0 pick(s0: Bool, s1: i64) -> i64 {
    slot s2: Bool
    slot s3: i64
  b0:
    v0 = load s0
    store s2, v0
    v1 = load s1
    store s3, v1
    v2 = load s3
    return v2
}

fn f1 main() -> i64 {
  b0:
    v0 = boolean true
    v1 = integer 2
    v2 = call f0(v0, v1)
    return v2
}
",
    );
}

#[test]
fn each_declaration_has_its_own_slot_even_under_one_name() {
    // The inner x is another variable: its initialiser reads the outer one,
    // and the outer one is read again after the block.
    assert_text(
        "fn main() -> i64 { let x = 1; if true { let x = x + 1; return x } return x }",
        "\
fn f0 main() -> i64 {
    slot s0: i64
    slot s1: i64
  b0:
    v0 = integer 1
    store s0, v0
    v1 = boolean true
    branch v1, b1, b2
  b1:
    v2 = load s0
    v3 = integer 1
    v4 = add v2, v3
    store s1, v4
    v5 = load s1
    return v5
  b2:
    v6 = load s0
    return v6
}
",
    );
}

#[test]
fn an_if_whose_every_way_returns_has_no_block_after_it() {
    assert_text(
        "fn main() -> i64 { if true { return 1 } else { return 2 } }",
        "\
fn f0 main() -> i64 {
  b0:
    v0 = boolean true
    branch v0, b1, b2
  b1:
    v1 = integer 1
    return v1
  b2:
    v2 = integer 2
    return v2
}
",
    );
}

#[test]
fn the_ways_of_an_if_that_go_on_meet_in_one_block() {
    assert_text(
        "fn pick(n: i64) -> i64 {
             let mut r = 0
             if n < 0 { r = 1 } else if n == 0 { r = 2 } else { r = 3 }
             return r
         }
         fn main() -> i64 { return pick(0) }",
        "\
fn f0 pick(s0: i64) -> i64 {
    slot s1: i64
  b0:
    v0 = integer 0
    store s1, v0
    v1 = load s0
    v2 = integer 0
    v3 = less v1, v2
    branch v3, b1, b2
  b1:
    v4 = integer 1
    store s1, v4
    jump b3
  b2:
    v5 = load s0
    v6 = integer 0
    v7 = equal v5, v6
    branch v7, b4, b5
  b3:
    v10 = load s1
    return v10
  b4:
    v8 = integer 2
    store s1, v8
    jump b3
  b5:
    v9 = integer 3
    store s1, v9
    jump b3
}

fn f1 main() -> i64 {
  b0:
    v0 = integer 0
    v1 = call f0(v0)
    return v1
}
",
    );
}

#[test]
fn an_else_if_without_an_else_falls_into_the_block_after_the_if() {
    assert_text(
        "fn main() -> i64 { if false { return 1 } else if true { return 2 } return 3 }",
        "\
fn f0 main() -> i64 {
  b0:
    v0 = boolean false
    branch v0, b1, b2
  b1:
    v1 = integer 1
    return v1
  b2:
    v2 = boolean true
    branch v2, b3, b4
  b3:
    v3 = integer 2
    return v3
  b4:
    v4 = integer 3
    return v4
}
",
    );
}

#[test]
fn a_while_tests_its_condition_in_a_block_of_its_own() {
    assert_text(
        "fn main() -> i64 { let mut i = 0; while i < 3 { i = i + 1 } return i }",
        "\
fn f0 main() -> i64 {
    slot s0: i64
  b0:
    v0 = integer 0
    store s0, v0
    jump b1
  b1:
    v1 = load s0
    v2 = integer 3
    v3 = less v1, v2
    branch v3, b2, b3
  b2:
    v4 = load s0
    v5 = integer 1
    v6 = add v4, v5
    store s0, v6
    jump b1
  b3:
    v7 = load s0
    return v7
}
",
    );
}

#[test]
fn a_while_whose_body_returns_does_not_jump_back() {
    assert_text(
        "fn main() -> i64 { while true { return 1 } return 0 }",
        "\
fn f0 main() -> i64 {
  b0:
    jump b1
  b1:
    v0 = boolean true
    branch v0, b2, b3
  b2:
    v1 = integer 1
    return v1
  b3:
    v2 = integer 0
    return v2
}
",
    );
}

#[test]
fn and_evaluates_its_right_operand_only_when_the_left_is_true() {
    assert_text(
        "fn both(a: Bool, b: Bool) -> Bool { return a && b }
         fn main() -> i64 { return 0 }",
        "\
fn f0 both(s0: Bool, s1: Bool) -> Bool {
    slot s2: Bool
  b0:
    v0 = load s0
    store s2, v0
    branch v0, b1, b2
  b1:
    v1 = load s1
    store s2, v1
    jump b2
  b2:
    v2 = load s2
    return v2
}

fn f1 main() -> i64 {
  b0:
    v0 = integer 0
    return v0
}
",
    );
}

#[test]
fn a_variable_takes_its_slot_after_the_slots_its_initialiser_needs() {
    // The `&&` has s1 and `b`, which it initialises, s2.
    assert_text(
        "fn main() -> i64 { let a = true; let b = a && a; return 0 }",
        "\
fn f0 main() -> i64 {
    slot s0: Bool
    slot s1: Bool
    slot s2: Bool
  b0:
    v0 = boolean true
    store s0, v0
    v1 = load s0
    store s1, v1
    branch v1, b1, b2
  b1:
    v2 = load s0
    store s1, v2
    jump b2
  b2:
    v3 = load s1
    store s2, v3
    v4 = integer 0
    return v4
}
",
    );
}

#[test]
fn a_short_circuit_takes_its_slot_before_its_left_operand_takes_one() {
    // The outer `&&` has s3 and the inner one, its left operand, s4.
    assert_text(
        "fn all(a: Bool, b: Bool, c: Bool) -> Bool { return (a && b) && c }
         fn main() -> i64 { return 0 }",
        "\
fn f0 all(s0: Bool, s1: Bool, s2: Bool) -> Bool {
    slot s3: Bool
    slot s4: Bool
  b0:
    v0 = load s0
    store s4, v0
    branch v0, b1, b2
  b1:
    v1 = load s1
    store s4, v1
    jump b2
  b2:
    v2 = load s4
    store s3, v2
    branch v2, b3, b4
  b3:
    v3 = load s2
    store s3, v3
    jump b4
  b4:
    v4 = load s3
    return v4
}

fn f1 main() -> i64 {
  b0:
    v0 = integer 0
    return v0
}
",
    );
}

#[test]
fn or_evaluates_its_right_operand_only_when_the_left_is_false() {
    assert_text(
        "fn either(a: Bool, b: Bool) -> Bool { return a || b }
         fn main() -> i64 { return 0 }",
        "\
fn f0 either(s0: Bool, s1: Bool) -> Bool {
    slot s2: Bool
  b0:
    v0 = load s0
    store s2, v0
    branch v0, b2, b1
  b1:
    v1 = load s1
    store s2, v1
    jump b2
  b2:
    v2 = load s2
    return v2
}

fn f1 main() -> i64 {
  b0:
    v0 = integer 0
    return v0
}
",
    );
}

#[test]
fn a_value_needed_after_a_later_operand_changed_block_goes_through_a_slot() {
    // 7 is evaluated first, in b0. The second argument ends in b2, where a
    // value of b0 cannot be used, so 7 is stored at the end of b0 and
    // loaded again where the call is.
    assert_text(
        "fn pair(x: i64, c: Bool) -> i64 { return x }
         fn main() -> i64 { return pair(7, true && false) }",
        "\
fn f0 pair(s0: i64, s1: Bool) -> i64 {
  b0:
    v0 = load s0
    return v0
}

fn f1 main() -> i64 {
    slot s0: Bool
    slot s1: i64
  b0:
    v0 = integer 7
    v1 = boolean true
    store s0, v1
    store s1, v0
    branch v1, b1, b2
  b1:
    v2 = boolean false
    store s0, v2
    jump b2
  b2:
    v3 = load s0
    v4 = load s1
    v5 = call f0(v4, v3)
    return v5
}
",
    );
}

#[test]
fn an_operand_that_stays_in_its_block_is_used_as_it_is() {
    // The first argument changes block and the second does not, so nothing
    // goes through a slot but the result of the `||`.
    assert_text(
        "fn pair(c: Bool, x: i64) -> i64 { return x }
         fn main() -> i64 { return pair(false || true, 7) }",
        "\
fn f0 pair(s0: Bool, s1: i64) -> i64 {
  b0:
    v0 = load s1
    return v0
}

fn f1 main() -> i64 {
    slot s0: Bool
  b0:
    v0 = boolean false
    store s0, v0
    branch v0, b2, b1
  b1:
    v1 = boolean true
    store s0, v1
    jump b2
  b2:
    v2 = load s0
    v3 = integer 7
    v4 = call f0(v2, v3)
    return v4
}
",
    );
}

#[test]
fn statements_after_a_return_give_no_code_and_no_slot() {
    let alone = text("fn main() -> i64 { return 1 }");
    assert_eq!(
        text("fn main() -> i64 { return 1; let mut x = 2; while x < 3 { x = x + 1 } return x }"),
        alone
    );
    assert_text(
        "fn main() -> i64 { if true { return 1; let y = 2 } else { return 3 } let z = 4 }",
        "\
fn f0 main() -> i64 {
  b0:
    v0 = boolean true
    branch v0, b1, b2
  b1:
    v1 = integer 1
    return v1
  b2:
    v2 = integer 3
    return v2
}
",
    );
}

#[test]
fn a_call_statement_calls_and_drops_the_result() {
    assert_text(
        "fn noop() -> Bool { return !true }
         fn main() -> i64 { noop(); return -(1 + 2) }",
        "\
fn f0 noop() -> Bool {
  b0:
    v0 = boolean true
    v1 = not v0
    return v1
}

fn f1 main() -> i64 {
  b0:
    v0 = call f0()
    v1 = integer 1
    v2 = integer 2
    v3 = add v1, v2
    v4 = negate v3
    return v4
}
",
    );
}

#[test]
fn every_operator_lowers_to_the_operation_of_its_name() {
    for (operator, name) in [
        ("+", "add"),
        ("-", "subtract"),
        ("*", "multiply"),
        ("/", "divide"),
        ("%", "remainder"),
    ] {
        let source = format!("fn main() -> i64 {{ return 6 {operator} 3 }}");
        assert!(
            text(&source).contains(&format!("v2 = {name} v0, v1\n")),
            "{operator}"
        );
    }
    for (operator, name) in [
        ("==", "equal"),
        ("!=", "not_equal"),
        ("<", "less"),
        ("<=", "less_equal"),
        (">", "greater"),
        (">=", "greater_equal"),
    ] {
        let source = format!("fn main() -> i64 {{ if 6 {operator} 3 {{ return 1 }} return 0 }}");
        assert!(
            text(&source).contains(&format!("v2 = {name} v0, v1\n")),
            "{operator}"
        );
    }
}

#[test]
fn the_entry_is_main_wherever_it_stands_and_calls_name_functions_by_position() {
    let program = lowered(
        "fn a() -> i64 { return c() }
         fn main() -> i64 { return a() }
         fn c() -> i64 { return main() }",
    );
    let text = program.to_string();
    assert!(text.starts_with("entry f1\n"), "{text}");
    assert!(
        text.contains("fn f0 a() -> i64 {\n  b0:\n    v0 = call f2()\n"),
        "{text}"
    );
    assert!(
        text.contains("fn f1 main() -> i64 {\n  b0:\n    v0 = call f0()\n"),
        "{text}"
    );
    assert!(
        text.contains("fn f2 c() -> i64 {\n  b0:\n    v0 = call f1()\n"),
        "{text}"
    );
}

#[test]
fn lowering_the_same_program_twice_gives_the_same_ir() {
    let source = include_str!("../../../../examples/factorial.vtx");
    assert_eq!(lowered(source), lowered(source));
}
