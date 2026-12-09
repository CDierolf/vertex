//! The positive list of `tests/conformance/README.md`, each built and run.
//! Every expected status was worked out by hand from the specification and
//! written before the generator existed; the interpreter of the IR must
//! agree with it as well.

use super::{assert_main, assert_program, built, run};

/// The least `i64`, which has no literal (specification section 2.3).
const MIN: &str = "(-9223372036854775807 - 1)";

/// The status of `main` returning `value`: its low 8 bits (section 5.3).
fn status(value: i64) -> i32 {
    i32::from(value.to_le_bytes()[0])
}

#[test]
#[cfg_attr(
    not(all(target_os = "linux", target_arch = "x86_64")),
    ignore = "requires Linux x86-64 to execute the emitted ELF"
)]
fn the_factorial_example_exits_with_120() {
    let source = include_str!("../../../../examples/factorial.vtx");
    let run = run(&built(source));
    run.assert_exits(120, "", "examples/factorial.vtx");
    assert_program(source, 120, "");
}

#[test]
#[cfg_attr(
    not(all(target_os = "linux", target_arch = "x86_64")),
    ignore = "requires Linux x86-64 to execute the emitted ELF"
)]
fn precedence() {
    assert_main("return 2 + 3 * 4", 14, "");
    assert_main("return (2 + 3) * 4", 20, "");
    assert_main("return 20 - 6 - 4", 10, "");
    assert_main("return 100 / 10 / 5", 2, "");
    assert_main("return 2 * 3 % 4", 2, "");
}

#[test]
#[cfg_attr(
    not(all(target_os = "linux", target_arch = "x86_64")),
    ignore = "requires Linux x86-64 to execute the emitted ELF"
)]
fn signed_arithmetic() {
    assert_main("return 5 - 12", status(-7), "");
    assert_main("return -3 * 4", status(-12), "");
    assert_main("return 7 - 3 * -2", 13, "");
    assert_main("return -(-5)", 5, "");
    assert_main("let a = -40\nlet b = 2\nreturn a * b + 100", 20, "");
    // Comparisons are signed: -1 is less than 1, whatever its bits are.
    assert_main("if -1 < 1 { return 1 } return 0", 1, "");
    assert_main(
        &format!("if {MIN} < 9223372036854775807 {{ return 1 }} return 0"),
        1,
        "",
    );
    assert_main("if -2 >= -1 { return 1 } return 0", 0, "");
}

#[test]
#[cfg_attr(
    not(all(target_os = "linux", target_arch = "x86_64")),
    ignore = "requires Linux x86-64 to execute the emitted ELF"
)]
fn every_comparison_and_equality_of_both_types() {
    let count = "let mut n = 0
        if 1 < 2 { n = n + 1 }
        if 2 < 2 { n = n + 2 }
        if 2 <= 2 { n = n + 4 }
        if 3 <= 2 { n = n + 8 }
        if 3 > 2 { n = n + 16 }
        if 2 > 2 { n = n + 32 }
        if 2 >= 2 { n = n + 64 }
        if 1 >= 2 { n = n + 128 }
        return n";
    assert_main(count, 1 + 4 + 16 + 64, "");
    let equality = "let mut n = 0
        if 2 == 2 { n = n + 1 }
        if 2 == 3 { n = n + 2 }
        if 2 != 3 { n = n + 4 }
        if 2 != 2 { n = n + 8 }
        if true == true { n = n + 16 }
        if true == false { n = n + 32 }
        if false != true { n = n + 64 }
        if !(false != false) { n = n + 128 }
        return n";
    assert_main(equality, 1 + 4 + 16 + 64 + 128, "");
}

#[test]
#[cfg_attr(
    not(all(target_os = "linux", target_arch = "x86_64")),
    ignore = "requires Linux x86-64 to execute the emitted ELF"
)]
fn loops_with_mutable_locals() {
    let sum = "let mut i = 0
        let mut total = 0
        while i < 10 { i = i + 1; total = total + i }
        return total";
    assert_main(sum, 55, "");
    assert_main("while false { return 1 } return 2", 2, "");
    let nested = "let mut i = 0
        let mut count = 0
        while i < 4 {
            let mut j = 0
            while j < i && j < 2 { j = j + 1; count = count + 1 }
            i = i + 1
        }
        return count";
    assert_main(nested, 5, "");
    let early = "let mut i = 0
        while true { i = i + 1; if i == 7 { return i } }
        return 0";
    assert_main(early, 7, "");
}

#[test]
#[cfg_attr(
    not(all(target_os = "linux", target_arch = "x86_64")),
    ignore = "requires Linux x86-64 to execute the emitted ELF"
)]
fn every_way_through_an_if_chain() {
    let pick = |n: i64, expected: i32| {
        assert_program(
            &format!(
                "fn pick(n: i64) -> i64 {{
                     if n < 0 {{ return 1 }} else if n == 0 {{ return 2 }} else if n == 1 {{ }} else {{ return 4 }}
                     return 3
                 }}
                 fn main() -> i64 {{ return pick({n}) }}"
            ),
            expected,
            "",
        );
    };
    pick(-5, 1);
    pick(0, 2);
    pick(1, 3);
    pick(2, 4);
}

#[test]
#[cfg_attr(
    not(all(target_os = "linux", target_arch = "x86_64")),
    ignore = "requires Linux x86-64 to execute the emitted ELF"
)]
fn nested_function_calls() {
    let source = "fn add(a: i64, b: i64) -> i64 { return a + b }
        fn twice(x: i64) -> i64 { return add(x, x) }
        fn main() -> i64 { return add(twice(3), add(1, twice(add(2, 2)))) }";
    // twice(3) = 6; add(2, 2) = 4; twice(4) = 8; add(1, 8) = 9; 6 + 9.
    assert_program(source, 15, "");
    let statement = "fn bump(n: i64) -> i64 { let mut m = n; m = m + 1; return m }
        fn main() -> i64 { let a = 5; bump(a); let b = bump(a); return a * 10 + b }";
    assert_program(statement, 56, "");
}

#[test]
#[cfg_attr(
    not(all(target_os = "linux", target_arch = "x86_64")),
    ignore = "requires Linux x86-64 to execute the emitted ELF"
)]
fn recursive_calls() {
    let fibonacci = "fn fib(n: i64) -> i64 { if n < 2 { return n } return fib(n - 1) + fib(n - 2) }
        fn main() -> i64 { return fib(12) }";
    assert_program(fibonacci, 144, "");
    let mutual = "fn even(n: i64) -> Bool { if n == 0 { return true } return odd(n - 1) }
        fn odd(n: i64) -> Bool { if n == 0 { return false } return even(n - 1) }
        fn main() -> i64 { if even(10) && !even(7) { return 1 } return 0 }";
    assert_program(mutual, 1, "");
    // 47 calls deep: within what the interpreter follows (48).
    let deep = "fn down(n: i64) -> i64 { if n == 0 { return 0 } return 1 + down(n - 1) }
        fn main() -> i64 { return down(47) }";
    assert_program(deep, 47, "");
}

#[test]
#[cfg_attr(
    not(all(target_os = "linux", target_arch = "x86_64")),
    ignore = "requires Linux x86-64 to execute the emitted ELF"
)]
fn deep_recursion_beyond_what_the_interpreter_follows() {
    // 10,000 activations, about 1.1 MiB of stack: well beyond the 48 calls
    // the interpreter follows, well within the usual 8 MiB limit.
    let source = "fn down(n: i64) -> i64 { if n == 0 { return 0 } return 1 + down(n - 1) }
        fn main() -> i64 { return down(10000) % 256 }";
    // 10000 = 39 * 256 + 16.
    run(&built(source)).assert_exits(16, "", source);
}

/// Seven, eight and nine parameters: one, two and three on the stack. Each
/// checks every argument it receives, so a wrong order or a lost argument
/// gives the number of the first wrong one.
#[test]
#[cfg_attr(
    not(all(target_os = "linux", target_arch = "x86_64")),
    ignore = "requires Linux x86-64 to execute the emitted ELF"
)]
fn more_than_six_parameters() {
    let names = ["a", "b", "c", "d", "e", "f", "g", "h", "i"];
    for count in 6..=9 {
        let parameters: Vec<String> = names[..count]
            .iter()
            .map(|name| format!("{name}: i64"))
            .collect();
        let checks: String = names[..count]
            .iter()
            .enumerate()
            .map(|(index, name)| {
                let value = 11 * (index + 1);
                format!("if {name} != {value} {{ return {} }}\n", index + 1)
            })
            .collect();
        let arguments: Vec<String> = (1..=count).map(|n| (11 * n).to_string()).collect();
        let source = format!(
            "fn check({}) -> i64 {{\n{checks}return 100\n}}
             fn main() -> i64 {{ return check({}) }}",
            parameters.join(", "),
            arguments.join(", ")
        );
        assert_program(&source, 100, "");
    }
}

#[test]
#[cfg_attr(
    not(all(target_os = "linux", target_arch = "x86_64")),
    ignore = "requires Linux x86-64 to execute the emitted ELF"
)]
fn booleans_and_calls_on_the_stack_and_in_expressions() {
    let source = "fn mix(a: i64, b: Bool, c: i64, d: Bool, e: i64, f: Bool, g: i64, h: Bool, i: i64) -> i64 {
            let mut n = 0
            if b { n = n + 1 }
            if d { n = n + 2 }
            if f { n = n + 4 }
            if h { n = n + 8 }
            return n + 16 * (a + c + e + g + i)
        }
        fn main() -> i64 {
            let x = mix(1, false, 2, true, 3, false, 4, true, -9)
            return x
        }";
    // b and f false, d and h true: 2 + 8; a + c + e + g + i = 1.
    assert_program(source, 10 + 16, "");
    let nested = "fn seven(a: i64, b: i64, c: i64, d: i64, e: i64, f: i64, g: i64) -> i64 {
            return a + 2 * b + 3 * c + 4 * d + 5 * e + 6 * f + 7 * g
        }
        fn main() -> i64 {
            return seven(1, 0, 0, 0, 0, 0, seven(0, 0, 0, 0, 0, 0, 1)) - seven(0, 0, 0, 0, 0, 1, 0)
        }";
    // Inner seven(.., 1) = 7; outer = 1 + 7 * 7 = 50; minus 6.
    assert_program(nested, 44, "");
}

#[test]
#[cfg_attr(
    not(all(target_os = "linux", target_arch = "x86_64")),
    ignore = "requires Linux x86-64 to execute the emitted ELF"
)]
fn short_circuit_avoids_a_trap() {
    assert_main("if false && (1 / 0 == 0) { return 1 } return 2", 2, "");
    assert_main("if true || (1 / 0 == 0) { return 1 } return 2", 1, "");
    assert_main(
        "if (true || false) && (false || false) { return 1 } return 2",
        2,
        "",
    );
    assert_main(
        "let b = false && 1 % 0 == 0\nif b { return 1 } return 3",
        3,
        "",
    );
}

/// Section 5.1: `/` truncates toward zero and `%` has the sign of the
/// dividend; section 5.2: the least integer `% -1` is 0.
#[test]
#[cfg_attr(
    not(all(target_os = "linux", target_arch = "x86_64")),
    ignore = "requires Linux x86-64 to execute the emitted ELF"
)]
fn signed_division_and_remainder_at_their_edges() {
    let cases: &[(&str, i64)] = &[
        ("-7 / 2", -3),
        ("-7 % 2", -1),
        ("7 / -2", -3),
        ("7 % -2", 1),
        ("-7 / -2", 3),
        ("-7 % -2", -1),
        ("7 / 2", 3),
        ("7 % 2", 1),
        ("0 / -5", 0),
        ("5 / -1", -5),
        ("5 % -1", 0),
        ("-5 % -1", 0),
        ("9223372036854775807 / -1", -9_223_372_036_854_775_807),
        ("9223372036854775807 % -1", 0),
        (&format!("{MIN} % -1"), 0),
        (&format!("{MIN} / 1"), i64::MIN),
        (&format!("{MIN} / 2"), -4_611_686_018_427_387_904),
        (&format!("{MIN} % 3"), -2),
        (&format!("{MIN} / 9223372036854775807"), -1),
        (&format!("{MIN} % 9223372036854775807"), -1),
    ];
    for (expression, value) in cases {
        assert_main(&format!("return {expression}"), status(*value), "");
        // All 64 bits, compared inside the program.
        assert_main(
            &format!(
                "if {expression} == {} {{ return 1 }} return 0",
                literal(*value)
            ),
            1,
            "",
        );
    }
}

/// An `i64` value as an expression the language accepts.
fn literal(value: i64) -> String {
    if value == i64::MIN {
        MIN.to_owned()
    } else if value < 0 {
        format!("(-{})", value.unsigned_abs())
    } else {
        value.to_string()
    }
}

#[test]
#[cfg_attr(
    not(all(target_os = "linux", target_arch = "x86_64")),
    ignore = "requires Linux x86-64 to execute the emitted ELF"
)]
fn i64_overflow_wraps() {
    assert_main("return 9223372036854775807 + 1", 0, "");
    assert_main("return 9223372036854775807 + 2", 1, "");
    // 3 * (2^63 - 1) = 2^64 + 2^63 - 3, which wraps to 2^63 - 3.
    assert_main("return 9223372036854775807 * 3", 253, "");
    let wraps = [
        format!("9223372036854775807 + 1 == {MIN}"),
        format!("{MIN} - 1 == 9223372036854775807"),
        format!("-{MIN} == {MIN}"),
        format!("4611686018427387904 * 2 == {MIN}"),
        "9223372036854775807 * 3 == 9223372036854775805".to_owned(),
        format!("{MIN} * -1 == {MIN}"),
    ];
    for condition in wraps {
        assert_main(&format!("if {condition} {{ return 1 }} return 0"), 1, "");
    }
}

#[test]
#[cfg_attr(
    not(all(target_os = "linux", target_arch = "x86_64")),
    ignore = "requires Linux x86-64 to execute the emitted ELF"
)]
fn a_negative_result_keeps_its_low_byte() {
    assert_main("return -1", 255, "");
    assert_main("return -255", 1, "");
    assert_main("return -256", 0, "");
    assert_main("return 256 + 7", 7, "");
    assert_main(&format!("return {MIN}"), 0, "");
    assert_main("return 9223372036854775807", 255, "");
    // A result of 70 is the trap's status with nothing on standard error.
    assert_main("return 70", 70, "");
}

#[test]
#[cfg_attr(
    not(all(target_os = "linux", target_arch = "x86_64")),
    ignore = "requires Linux x86-64 to execute the emitted ELF"
)]
fn local_shadowing() {
    let body = "let x = 1
        let mut seen = 0
        if true {
            let x = x + 10
            seen = x
            if true { let x = x * 2; seen = seen + x }
        }
        return seen + x";
    // 11 + 22 + 1.
    assert_main(body, 34, "");
    let shadows = "fn f(f: i64) -> i64 { let main = f + 1; return main }
        fn main() -> i64 { let n = f(4); return n }";
    assert_program(shadows, 5, "");
}

/// A caller takes back what it pushed for a call. Four million calls with
/// a stack argument in one activation would otherwise hold 64 MiB of
/// stack, far beyond the usual limit of 8 MiB.
#[test]
#[cfg_attr(
    not(all(target_os = "linux", target_arch = "x86_64")),
    ignore = "requires Linux x86-64 to execute the emitted ELF"
)]
fn calls_with_stack_arguments_in_a_loop_do_not_grow_the_stack() {
    let source =
        "fn seventh(a: i64, b: i64, c: i64, d: i64, e: i64, f: i64, g: i64) -> i64 { return g }
        fn main() -> i64 {
            let mut i = 0
            let mut total = 0
            while i < 4000000 { total = total + seventh(0, 0, 0, 0, 0, 0, 1); i = i + 1 }
            return total - 3999900
        }";
    run(&built(source)).assert_exits(100, "", source);
}
