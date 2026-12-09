//! `check` against `build` over generated sources, most of them invalid
//! (section 6.1, O7): for the same source the two write the same
//! diagnostics, and one exits with status 1 exactly when the other does.
//! A rejected build leaves no file; a build that succeeds writes exactly
//! the bytes the compiler library makes of the source in this process.

mod common;

use common::{Scratch, run_in};
use std::collections::BTreeMap;
use std::fs;
use vertex_compiler::codegen::elf::executable;
use vertex_compiler::ir::lower::lower;
use vertex_compiler::ir::verify;
use vertex_compiler::{lexer, parser, semantic};

/// Programs to start from, covering every statement and most operators.
const SEEDS: [&str; 4] = [
    "fn factorial(n: i64) -> i64 {\n    if n <= 1 {\n        return 1\n    }\n    return n * factorial(n - 1)\n}\nfn main() -> i64 {\n    return factorial(5)\n}\n",
    "fn main() -> i64 {\n    let mut x = 0\n    let mut i = 0\n    while i < 10 {\n        x = x + i % 3\n        i = i + 1\n    }\n    return x\n}\n",
    "fn f(a: i64, b: Bool) -> i64 {\n    if b && a > 2 || !b {\n        return a / 2\n    } else if a == 0 {\n        return -1\n    } else {\n        return a\n    }\n}\nfn main() -> i64 { return f(7, true) }\n",
    "fn g(a: i64, b: i64, c: i64, d: i64, e: i64, f: i64, h: i64) -> i64 { return a - h }\nfn main() -> i64 {\n    let y: i64 = g(1, 2, 3, 4, 5, 6, 7)\n    return y\n}\n",
];

/// What an edit may insert.
const INSERTIONS: [&[u8]; 24] = [
    b"@",
    b"\xff",
    b"_",
    b"&",
    b"|",
    b"{",
    b"}",
    b"(",
    b")",
    b";",
    b"\n",
    b"x",
    b"1",
    b"9223372036854775808",
    b"true",
    b"return ",
    b"let ",
    b" ",
    "é".as_bytes(),
    b"\r",
    b"\t",
    b"fn ",
    b"==",
    b"-",
];

struct Random(u64);

impl Random {
    fn below(&mut self, bound: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        usize::try_from(self.0 % u64::try_from(bound).expect("fits")).expect("fits")
    }
}

/// Whole lines that are wrong only to the checker, put at the start of a
/// line: a second declaration, an assignment to a parameter or a function,
/// a function used as a value, a call of a variable or with the wrong
/// arguments, a second `main`, a `main` with a parameter, a function that
/// does not return.
const LINES: [&[u8]; 9] = [
    b"    let q = 1\n    let q = 2\n",
    b"    n = 0\n",
    b"    main = 1\n",
    b"    let v = main\n",
    b"    let w = 1\n    let u = w(1)\n",
    b"    let t = main(1)\n",
    b"fn main() -> i64 {\n    return 0\n}\n",
    b"fn main(a: i64) -> i64 {\n    return a\n}\n",
    b"fn e() -> i64 {\n    let k = 1\n}\n",
];

/// Puts one of [`LINES`] at the start of a random line of `source`.
fn insert_line(random: &mut Random, source: &mut Vec<u8>) {
    let starts: Vec<usize> = std::iter::once(0)
        .chain(
            source
                .iter()
                .enumerate()
                .filter(|(_, byte)| **byte == b'\n')
                .map(|(at, _)| at + 1),
        )
        .collect();
    let at = starts[random.below(starts.len())];
    let line = LINES[random.below(LINES.len())];
    drop(source.splice(at..at, line.iter().copied()));
}

/// A seed with a line of [`LINES`] put in, or with one to three random
/// edits: an insertion, a deletion of one to three bytes, or a byte
/// replaced by an insertion.
fn mutated(random: &mut Random) -> Vec<u8> {
    let mut source = SEEDS[random.below(SEEDS.len())].as_bytes().to_vec();
    if random.below(3) == 0 {
        insert_line(random, &mut source);
        return source;
    }
    for _ in 0..1 + random.below(3) {
        let at = random.below(source.len());
        let piece = INSERTIONS[random.below(INSERTIONS.len())];
        match random.below(3) {
            0 => drop(source.splice(at..at, piece.iter().copied())),
            1 => drop(source.drain(at..(at + 1 + random.below(3)).min(source.len()))),
            _ => drop(source.splice(at..=at, piece.iter().copied())),
        }
    }
    source
}

/// The kind and position of the first diagnostic the library reports, or
/// the executable it makes of a program it accepts.
fn library_outcome(source: &[u8]) -> Result<Vec<u8>, (&'static str, (usize, usize))> {
    let first = |errors: Vec<vertex_compiler::diagnostics::Diagnostic>| {
        let position = errors[0].position;
        (
            errors[0].kind.identifier(),
            (position.line, position.column),
        )
    };
    let tokens = lexer::lex(source).map_err(first)?;
    let tree = parser::parse(&tokens).map_err(first)?;
    let checked = semantic::check(&tree).map_err(first)?;
    let lowered = lower(&checked);
    Ok(executable(verify(&lowered.program).expect("verified")).expect("an executable"))
}

#[test]
fn check_and_build_agree_on_generated_sources() {
    let scratch = Scratch::new();
    let mut random = Random(0x0010_A6EE_5EED_0001);
    let mut kinds: BTreeMap<&str, usize> = BTreeMap::new();
    let mut sources: Vec<Vec<u8>> = SEEDS.iter().map(|seed| seed.as_bytes().to_vec()).collect();
    sources.extend((SEEDS.len()..600).map(|_| mutated(&mut random)));
    for source in sources {
        scratch.write("a.vtx", &source);
        let what = String::from_utf8_lossy(&source).into_owned();

        let checked = run_in(scratch.path(), ["check", "a.vtx"]);
        let built = run_in(scratch.path(), ["build", "a.vtx", "-o", "out"]);

        assert_eq!(checked.stderr, built.stderr, "{what}");
        assert!(
            checked.stdout.is_empty() && built.stdout.is_empty(),
            "{what}"
        );
        match library_outcome(&source) {
            Ok(image) => {
                checked.assert_success(&what);
                built.assert_success(&what);
                assert_eq!(fs::read(scratch.join("out")).expect("out"), image, "{what}");
                fs::remove_file(scratch.join("out")).expect("out is removed");
                *kinds.entry("accepted").or_default() += 1;
            }
            Err((kind, position)) => {
                checked.assert_rejected("a.vtx", position, kind, &what);
                built.assert_status(1, &what);
                *kinds.entry(kind).or_default() += 1;
            }
        }
        assert_eq!(scratch.listing(), [("a.vtx".into(), 'f')], "{what}");
    }
    println!("check and build: {kinds:?}");
    // This seed gives 30 accepted and 13 kinds of diagnostic; the floors
    // are below, so that a change that empties the test is noticed.
    assert!(kinds.len() >= 12, "{kinds:?}");
    assert!(
        kinds.get("accepted").copied().unwrap_or(0) >= 20,
        "{kinds:?}"
    );
}
