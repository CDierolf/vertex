//! The bound of ADR-0009 on whole programs: the lines of the record's
//! table, lines with operands kept across a change of block and with
//! arguments on the stack, `else if` chains, and the programs of the
//! random generator of the lowering tests. (The generator of the
//! end-to-end tests is held to the bound in `elf/end_to_end/differential.rs`,
//! which already generates code for each of its programs.)
//!
//! The lines are those the record's author and its reviewer measured, each
//! repeated in `main` until the source is some tens of kilobytes, so that
//! [`CONSTANT`] weighs nothing.

use super::bound::{CELLS_PER_BYTE, CODE_PER_BYTE, CONSTANT, cells, within_bound};
use super::{Code, generate};
use crate::ir::lower::lower;
use crate::ir::{Program, verify};
use crate::{lexer, parser, semantic};

// The bound these tests hold programs to may not be loosened past the
// record's margin without this line changing too.
const _: () = assert!(CODE_PER_BYTE <= 64 && CELLS_PER_BYTE <= 4 && CONSTANT <= 512);

/// About how many bytes of source each shape is given.
const SIZE: usize = 48 * 1024;

fn compiled(source: &str) -> (Program, Code) {
    let tokens = lexer::lex(source.as_bytes()).expect("lexed");
    let tree = parser::parse(&tokens).unwrap_or_else(|errors| panic!("{errors:?}"));
    let checked = semantic::check(&tree).unwrap_or_else(|errors| panic!("{errors:?}"));
    let program = lower(&checked).program;
    let code = generate(verify(&program).expect("verified")).expect("generated");
    (program, code)
}

/// `prefix`, then `main` with `x` and `b` declared and `line` repeated
/// until the source is about [`SIZE`] bytes.
fn main_of(prefix: &str, line: &str) -> String {
    let lines = (SIZE / line.len()).max(1);
    format!(
        "{prefix}fn main()->i64{{let mut x=1\nlet mut b=true\n{}return x}}",
        line.repeat(lines)
    )
}

fn chain(first: &str, link: &str, links: usize) -> String {
    format!("{first}{}\n", link.repeat(links))
}

fn parameters(count: usize, last: &str) -> String {
    let mut text: String = (0..count).map(|index| format!("a{index}:i64,")).collect();
    text.push_str(last);
    text
}

fn list(item: &str, count: usize) -> String {
    vec![item; count].join(",")
}

/// The shapes, by name.
fn shapes() -> Vec<(&'static str, String)> {
    let divisions = format!("1{}", "/1".repeat(126));
    let f_bool = "fn f(a:Bool)->i64{return 1}\n";
    let g_many = format!("fn g({})->i64{{return 1}}\n", parameters(200, "z:Bool"));
    let h_many = format!("fn h({})->i64{{return 1}}\n", parameters(127, "z:i64"));
    let k_bools = format!(
        "fn k({})->i64{{return 1}}\n",
        (0..100)
            .map(|index| format!("c{index}:Bool"))
            .collect::<Vec<_>>()
            .join(",")
    );
    let twelve = "fn t(a:i64,b:i64,c:i64,d:i64,e:i64,f:i64,g:i64,h:i64,i:i64,j:i64,k:i64,l:i64)->i64{return a}\n";
    let seven = "fn s(a:i64,b:i64,c:i64,d:i64,e:i64,f:i64,g:i64)->i64{return 1}\n";
    let one_function = "fn o()->i64{return 1}\n";
    let mut tiny_functions: String = (0..2_000)
        .map(|index| format!("fn f{index}()->i64{{return 0}}\n"))
        .collect();
    tiny_functions.push_str("fn main()->i64{return 0}");
    vec![
        (
            "call of 128 arguments of 126 divisions",
            main_of(&h_many, &format!("h({})\n", list(&divisions, 128))),
        ),
        ("x=x/1/1...", main_of("", &chain("x=x", "/1", 126))),
        (
            "x=x/1/1... with ;",
            main_of("", &format!("x=x{};", "/1".repeat(126))),
        ),
        ("x=x/x/x...", main_of("", &chain("x=x", "/x", 126))),
        ("x=1%1%1...", main_of("", &chain("x=1", "%1", 126))),
        ("x=x/-x/-x...", main_of("", &chain("x=x", "/-x", 126))),
        ("x=x/-1...", main_of("", &chain("x=x", "/-1", 126))),
        ("x=x%1/1...", main_of("", &chain("x=x", "%1/1", 63))),
        ("x=x*x*x...", main_of("", &chain("x=x", "*x", 126))),
        ("b=b&&b&&b...", main_of("", &chain("b=b", "&&b", 126))),
        ("b=b||b||b...", main_of("", &chain("b=b", "||b", 126))),
        ("b=b&&!b...", main_of("", &chain("b=b", "&&!b", 126))),
        ("b=b||1<x...", main_of("", &chain("b=b", "||1<x", 126))),
        (
            "call of 200 literals and b&&b",
            main_of(&g_many, &format!("g({},b&&b)\n", list("1", 200))),
        ),
        (
            "x=x/f(b&&b)...",
            main_of(f_bool, &chain("x=x", "/f(b&&b)", 120)),
        ),
        (
            "call of 100 times b&&b",
            main_of(&k_bools, &format!("k({})\n", list("b&&b", 100))),
        ),
        (
            "b==(b==(...b&&b))",
            main_of(
                "",
                &format!("b={}b&&b{}\n", "b==(".repeat(60), ")".repeat(60)),
            ),
        ),
        (
            "b=!!!...b",
            main_of("", &format!("b={}b\n", "!".repeat(126))),
        ),
        (
            "x=---...x",
            main_of("", &format!("x={}x\n", "-".repeat(126))),
        ),
        ("x=x+1+1...", main_of("", &chain("x=x", "+1", 126))),
        (
            "x=x+o()...",
            main_of(one_function, &chain("x=x", "+o()", 126)),
        ),
        ("b=x<x", main_of("", "b=x<x\n")),
        ("x=1", main_of("", "x=1\n")),
        (
            "call of twelve literals",
            main_of(twelve, &format!("t({})\n", list("1", 12))),
        ),
        (
            "call of twelve variables",
            main_of(twelve, &format!("t({})\n", list("x", 12))),
        ),
        (
            "call of seven literals",
            main_of(seven, &format!("s({})\n", list("1", 7))),
        ),
        ("if b{}", main_of("", "if b{}\n")),
        ("if b{}else{}", main_of("", "if b{}else{}\n")),
        ("while b{}", main_of("", "while b{}\n")),
        ("if b{let a=1}", main_of("", "if b{let a=1}\n")),
        (
            "if b{}else if b{}... (100)",
            main_of("", &format!("if b{{}}{}\n", "else if b{}".repeat(100))),
        ),
        (
            "if b{}else if b{x=x/1}... (100)",
            main_of("", &format!("if b{{}}{}\n", "else if b{x=x/1}".repeat(100))),
        ),
        (
            "one chain of 4,000 else if",
            main_of(
                "",
                &format!("if b{{}}{}else{{}}\n", "else if x<1{x=1}".repeat(4_000)),
            ),
        ),
        (
            "return then dead code",
            main_of(
                "",
                &format!("if b{{return 1\n{}}}\n", chain("x=x", "/1", 126)),
            ),
        ),
        (
            "let y=1/1/1... in if",
            main_of("", &format!("if b{{let y=1{}}}\n", "/1".repeat(125))),
        ),
        ("2,000 functions of return 0", tiny_functions),
    ]
}

#[test]
fn the_densest_lines_known_keep_the_bound() {
    let mut densest: (f64, &str) = (0.0, "");
    for (name, source) in shapes() {
        let (program, code) = compiled(&source);
        let bytes = source.len();
        let (per_byte, cells_per_byte) = (
            code.bytes.len() as f64 / bytes as f64,
            cells(&program) as f64 / bytes as f64,
        );
        println!(
            "{name:40} {bytes:>7} {:>9} {per_byte:>6.2} {cells_per_byte:>5.2}",
            code.bytes.len()
        );

        within_bound(bytes, &program, &code).unwrap_or_else(|problem| panic!("{name}: {problem}"));

        if per_byte > densest.0 {
            densest = (per_byte, name);
        }
    }
    // The bound is 63.5 by the record's argument; what was measured is
    // 44.65. A line far below what was measured means the shapes no
    // longer test what they were written for.
    assert!(densest.0 > 40.0, "the densest line makes only {densest:?}");
}

#[test]
fn the_programs_of_the_lowering_generator_keep_the_bound() {
    let programs = crate::ir::lower::tests::random::programs(0x0010_B0B0_5EED_0001, 4_000);
    let mut largest = 0;
    for source in &programs {
        let (program, code) = compiled(source);

        within_bound(source.len(), &program, &code)
            .unwrap_or_else(|problem| panic!("{problem}\n{source}"));

        largest = largest.max(source.len());
    }
    assert!(
        largest > 2_000,
        "the largest program has only {largest} bytes"
    );
}
