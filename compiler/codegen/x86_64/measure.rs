//! Generation time and output size at three sizes a factor of four apart,
//! for three shapes of program. Ignored by default; run it with
//!
//! ```text
//! orchestration/capped cargo test --release -p vertex-compiler --lib \
//!     measure_generation -- --ignored --nocapture
//! ```
//!
//! Only [`generate`] is timed: the front end, lowering and verification
//! are done before the clock starts. The best of five runs is printed.

use super::generate;
use crate::ir::lower::lower;
use crate::ir::{Program, verify};
use crate::{lexer, parser, semantic};
use std::time::{Duration, Instant};

fn lowered(source: &str) -> Program {
    let tokens = lexer::lex(source.as_bytes()).expect("lexing");
    let tree = parser::parse(&tokens).expect("parsing");
    let checked = semantic::check(&tree).expect("checking");
    lower(&checked).program
}

/// One function of `n` assignments, each with a multiplication, a
/// division and a remainder.
fn straight(n: usize) -> String {
    let lines = "x = x * 3 + x / 7 - x % 5\n".repeat(n);
    format!("fn main() -> i64 {{\nlet mut x = 1\n{lines}return x\n}}\n")
}

/// `n` functions of eight parameters, each calling the one before.
fn calls(n: usize) -> String {
    let mut text = "fn f0(a: i64, b: i64, c: i64, d: i64, e: i64, f: i64, g: i64, h: i64) -> i64 { return a + h }\n".to_owned();
    for k in 1..n {
        text.push_str(&format!(
            "fn f{k}(a: i64, b: i64, c: i64, d: i64, e: i64, f: i64, g: i64, h: i64) -> i64 {{ return f{}(a, b, c, d, e, f, g, h + 1) }}\n",
            k - 1
        ));
    }
    text.push_str(&format!(
        "fn main() -> i64 {{ return f{}(1, 2, 3, 4, 5, 6, 7, 8) }}\n",
        n - 1
    ));
    text
}

/// One function of `n` statements `if .. { } else { }`, four blocks each.
fn branches(n: usize) -> String {
    let lines = "if x < 5 { x = x + 1 } else { x = x - 1 }\n".repeat(n);
    format!("fn main() -> i64 {{\nlet mut x = 0\n{lines}return x\n}}\n")
}

fn instructions(program: &Program) -> usize {
    let blocks = program
        .functions
        .iter()
        .flat_map(|function| &function.blocks);
    blocks.map(|block| block.instructions.len() + 1).sum()
}

/// The name of a shape and the source of a program of that shape.
type Shape = (&'static str, fn(usize) -> String);

#[test]
#[ignore = "a measurement: run with --ignored --nocapture, preferably with --release"]
fn measure_generation() {
    let shapes: [Shape; 3] = [
        ("straight", straight),
        ("calls", calls),
        ("branches", branches),
    ];
    println!("shape     n       IR instructions  bytes       best of 5    ns per IR instruction");
    for (name, shape) in shapes {
        for n in [5_000, 20_000, 80_000] {
            let program = lowered(&shape(n));
            let verified = verify(&program).expect("verified");
            let mut best = Duration::MAX;
            let mut bytes = 0;
            for _ in 0..5 {
                let started = Instant::now();
                let code = generate(verified).expect("generated");
                best = best.min(started.elapsed());
                bytes = code.bytes.len();
            }
            let count = instructions(&program);
            let per = best.as_nanos() / u128::try_from(count).unwrap();
            println!("{name:9} {n:<7} {count:<16} {bytes:<11} {best:<12.2?} {per}");
        }
    }
}
