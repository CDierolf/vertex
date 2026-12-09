//! Programs with a known end, run from the source and from the IR.

use super::Outcome::{DivisionByZero, DivisionOverflow, Returned};
use super::*;

const MIN: &str = "(-9223372036854775807 - 1)";

#[test]
fn the_factorial_example_returns_120() {
    let source = include_str!("../../../../examples/factorial.vtx");
    assert_eq!(outcome(source), Returned(120));
}

#[test]
fn arithmetic_wraps_and_division_truncates_toward_zero() {
    assert_eq!(
        result_of("return 9223372036854775807 + 1"),
        Returned(i64::MIN)
    );
    assert_eq!(result_of(&format!("return {MIN} - 1")), Returned(i64::MAX));
    assert_eq!(result_of(&format!("return -{MIN}")), Returned(i64::MIN));
    assert_eq!(
        result_of("return 4611686018427387904 * 2"),
        Returned(i64::MIN)
    );
    assert_eq!(result_of("return -7 / 2"), Returned(-3));
    assert_eq!(result_of("return -7 % 2"), Returned(-1));
    assert_eq!(result_of("return 7 % -2"), Returned(1));
    assert_eq!(result_of("return 2 + 3 * 4 - 10 / 5"), Returned(12));
}

#[test]
fn the_traps_of_division_and_remainder() {
    assert_eq!(result_of("return 1 / 0"), DivisionByZero);
    assert_eq!(result_of("return 1 % 0"), DivisionByZero);
    assert_eq!(result_of(&format!("return {MIN} / -1")), DivisionOverflow);
    assert_eq!(result_of(&format!("return {MIN} % -1")), Returned(0));
    assert_eq!(result_of(&format!("return {MIN} / 1")), Returned(i64::MIN));
}

#[test]
fn comparisons_and_equality_of_both_types() {
    let count = "let mut n = 0
        if 1 < 2 { n = n + 1 }
        if 2 <= 2 { n = n + 10 }
        if 3 > 2 { n = n + 100 }
        if 2 >= 3 { n = n + 1000 }
        if 2 == 2 { n = n + 10000 }
        if 2 != 2 { n = n + 100000 }
        if true == false { n = n + 1000000 }
        if true != false { n = n + 10000000 }
        if !(1 == 2) { n = n + 100000000 }
        return n";
    assert_eq!(result_of(count), Returned(110_010_111));
}

#[test]
fn the_right_operand_of_and_and_or_runs_only_when_needed() {
    // A division by zero in the right operand shows whether it ran.
    assert_eq!(
        result_of("if false && 1 / 0 == 0 { return 1 } return 2"),
        Returned(2)
    );
    assert_eq!(
        result_of("if true || 1 / 0 == 0 { return 1 } return 2"),
        Returned(1)
    );
    assert_eq!(
        result_of("if true && 1 / 0 == 0 { return 1 } return 2"),
        DivisionByZero
    );
    assert_eq!(
        result_of("if false || 1 / 0 == 0 { return 1 } return 2"),
        DivisionByZero
    );
    assert_eq!(
        result_of("if true && false || true && true { return 1 } return 2"),
        Returned(1)
    );
    assert_eq!(
        result_of("if (true || false) && (false || false) { return 1 } return 2"),
        Returned(2)
    );
}

#[test]
fn operands_and_arguments_run_from_left_to_right() {
    // The two traps differ, so the one that happens names the operand that
    // ran first.
    let overflow = format!("{MIN} / -1");
    assert_eq!(
        result_of(&format!("return 1 / 0 + {overflow}")),
        DivisionByZero
    );
    assert_eq!(
        result_of(&format!("return {overflow} + 1 / 0")),
        DivisionOverflow
    );
    let call = |arguments: &str| {
        outcome(&format!(
            "fn second(a: i64, b: i64) -> i64 {{ return b }}
             fn main() -> i64 {{ return second({arguments}) }}"
        ))
    };
    assert_eq!(call(&format!("1 / 0, {overflow}")), DivisionByZero);
    assert_eq!(call(&format!("{overflow}, 1 / 0")), DivisionOverflow);
    assert_eq!(call("1, 2"), Returned(2));
}

#[test]
fn a_value_survives_a_later_operand_that_changes_block() {
    let source = "fn pick(a: i64, c: Bool, b: i64, d: Bool) -> i64 {
            if c && d { return a * 100 + b }
            if c || d { return a * 10 + b }
            return a - b
        }
        fn main() -> i64 {
            let t = true
            let f = false
            let first = pick(1 + 2, t && f, 4, f || t)
            let second = pick(5, t && t, 6 + 1, f || (t && t))
            return first * 1000 + second + (7 - pick(8, f || f, 9, f && t)) * 1000000
        }";
    // pick(3, false, 4, true) = 34; pick(5, true, 7, true) = 507;
    // pick(8, false, 9, false) = -1.
    assert_eq!(outcome(source), Returned(34_000 + 507 + 8_000_000));
    assert_eq!(
        result_of("if (1 < 2) == (true && true) { return 1 } return 0"),
        Returned(1)
    );
    assert_eq!(
        result_of("if (1 < 2) != (false || true) { return 1 } return 0"),
        Returned(0)
    );
}

#[test]
fn a_while_runs_while_its_condition_holds_and_maybe_never() {
    let sum = "let mut i = 0
        let mut total = 0
        while i < 10 { i = i + 1; total = total + i }
        return total";
    assert_eq!(result_of(sum), Returned(55));
    assert_eq!(result_of("while false { return 1 } return 2"), Returned(2));
    assert_eq!(
        result_of("let mut i = 0; while true { i = i + 1; if i == 7 { return i } } return 0"),
        Returned(7)
    );
    let nested = "let mut i = 0
        let mut count = 0
        while i < 4 {
            let mut j = 0
            while j < i && j < 2 { j = j + 1; count = count + 1 }
            i = i + 1
        }
        return count";
    assert_eq!(result_of(nested), Returned(5));
}

#[test]
fn a_variable_declared_in_a_loop_is_set_again_each_time_round() {
    let source = "let mut i = 0
        let mut total = 0
        while i < 3 {
            let twice = i * 2
            total = total + twice
            i = i + 1
        }
        return total";
    assert_eq!(result_of(source), Returned(6));
}

#[test]
fn a_name_means_the_innermost_declaration_that_is_open() {
    let source = "let x = 1
        let mut seen = 0
        if true {
            let x = x + 10
            seen = x
            if true { let x = x * 2; seen = seen + x }
        }
        return seen * 100 + x";
    assert_eq!(result_of(source), Returned(3_301));
    let shadows = "fn f(f: i64) -> i64 { let main = f + 1; return main }
        fn main() -> i64 { let n = f(4); return n }";
    assert_eq!(outcome(shadows), Returned(5));
}

#[test]
fn every_way_through_an_if_chain() {
    let pick = |n: i64| {
        outcome(&format!(
            "fn pick(n: i64) -> i64 {{
                 if n < 0 {{ return 1 }} else if n == 0 {{ return 2 }} else if n == 1 {{ }} else {{ return 4 }}
                 return 3
             }}
             fn main() -> i64 {{ return pick({n}) }}"
        ))
    };
    assert_eq!(pick(-5), Returned(1));
    assert_eq!(pick(0), Returned(2));
    assert_eq!(pick(1), Returned(3));
    assert_eq!(pick(2), Returned(4));
}

#[test]
fn calls_pass_arguments_by_value_and_recursion_works() {
    let fibonacci = "fn fib(n: i64) -> i64 { if n < 2 { return n } return fib(n - 1) + fib(n - 2) }
        fn main() -> i64 { return fib(15) }";
    assert_eq!(outcome(fibonacci), Returned(610));
    let mutual = "fn even(n: i64) -> Bool { if n == 0 { return true } return odd(n - 1) }
        fn odd(n: i64) -> Bool { if n == 0 { return false } return even(n - 1) }
        fn main() -> i64 { if even(10) && !even(7) { return 1 } return 0 }";
    assert_eq!(outcome(mutual), Returned(1));
    let by_value = "fn bump(n: i64) -> i64 { let mut m = n; m = m + 1; return m }
        fn main() -> i64 { let a = 5; bump(a); let b = bump(a); return a * 10 + b }";
    assert_eq!(outcome(by_value), Returned(56));
    let seven = "fn sum(a: i64, b: i64, c: i64, d: i64, e: i64, f: i64, g: i64, h: Bool) -> i64 {
            if h { return a + b * 2 + c * 3 + d * 4 + e * 5 + f * 6 + g * 7 }
            return 0
        }
        fn main() -> i64 { return sum(1, 2, 3, 4, 5, 6, 7, true) }";
    assert_eq!(outcome(seven), Returned(140));
}

#[test]
fn a_call_statement_runs_the_call() {
    let source = "fn fail() -> i64 { return 1 / 0 }
        fn main() -> i64 { fail(); return 0 }";
    assert_eq!(outcome(source), DivisionByZero);
}

#[test]
fn nothing_after_a_return_runs() {
    assert_eq!(result_of("return 1; return 1 / 0"), Returned(1));
    assert_eq!(
        result_of("if true { return 1; let x = 1 / 0 } else { return 2 } return 1 / 0"),
        Returned(1)
    );
}
