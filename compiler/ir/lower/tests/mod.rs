//! Tests of lowering: the IR it gives for each construct, and that the IR
//! means what the source program means.
//!
//! Meaning is checked with two interpreters. One, written for these
//! tests, runs the syntax tree by the rules of the specification and knows
//! nothing of the IR or of the checker's tables. The other is the
//! [`interpreter`](super::interpreter) of the IR. A program and its
//! lowering must end the same way. The two share the arithmetic of
//! division and remainder, so that they can differ only in what they do
//! with it.

mod builder;
mod depth;
mod meaning;
mod random;
mod reference;
mod sources;
mod text;

use super::interpreter::{self, MAX_CALL_DEPTH, Outcome, Stop, divide, remainder};
use super::{Lowered, lower};
use crate::ir::{BlockId, FunctionId, Place, Program, verify};
use crate::{ast, lexer, parser, semantic};

/// Steps allowed to a run that is expected to finish.
const PLENTY: u64 = 1_000_000;

fn parsed(source: &str) -> ast::Program {
    let tokens = lexer::lex(source.as_bytes())
        .unwrap_or_else(|errors| panic!("lexing failed: {errors:?}\n{source}"));
    parser::parse(&tokens).unwrap_or_else(|errors| panic!("parsing failed: {errors:?}\n{source}"))
}

/// Lowers a tree, and requires the verifier to accept the result and the
/// table of source ranges to fit it.
fn lowered_tree(tree: &ast::Program, source: &str) -> Lowered {
    let checked = semantic::check(tree)
        .unwrap_or_else(|errors| panic!("checking failed: {errors:?}\n{source}"));
    let lowered = lower(&checked);
    if let Err(errors) = verify(&lowered.program) {
        let program = &lowered.program;
        panic!("the verifier rejects the lowering: {errors:?}\n{source}\n{program}");
    }
    assert_sources_fit(&lowered, tree, source);
    lowered
}

/// Requires a range for each function, which is that of its definition,
/// and for each of its instructions and terminators, which lies inside
/// that of the function and is not empty; and no range for anything the
/// program does not have.
fn assert_sources_fit(lowered: &Lowered, tree: &ast::Program, source: &str) {
    let (program, sources) = (&lowered.program, &lowered.sources);
    assert_eq!(sources.range(Place::Program), None);
    let beyond = FunctionId(program.functions.len());
    assert_eq!(sources.range(Place::Function(beyond)), None, "{source}");
    for (index, function) in program.functions.iter().enumerate() {
        let id = FunctionId(index);
        let whole = tree.functions[index].span;
        assert_eq!(sources.range(Place::Function(id)), Some(whole), "{source}");
        let inside = |place: Place| {
            let Some(range) = sources.range(place) else {
                panic!("no range for {place:?}\n{source}\n{program}")
            };
            let fits = whole.start <= range.start && range.start < range.end;
            assert!(
                fits && range.end <= whole.end,
                "{range:?} for {place:?} is not in {whole:?}\n{source}\n{program}"
            );
        };
        let instruction = |block: usize, index: usize| Place::Instruction {
            function: id,
            block: BlockId(block),
            index,
        };
        let terminator = |block: usize| Place::Terminator {
            function: id,
            block: BlockId(block),
        };
        for (number, block) in function.blocks.iter().enumerate() {
            let count = block.instructions.len();
            (0..count).for_each(|index| inside(instruction(number, index)));
            assert_eq!(sources.range(instruction(number, count)), None, "{source}");
            inside(terminator(number));
        }
        let beyond = function.blocks.len();
        assert_eq!(sources.range(instruction(beyond, 0)), None, "{source}");
        assert_eq!(sources.range(terminator(beyond)), None, "{source}");
    }
}

fn lowered(source: &str) -> Program {
    lowered_tree(&parsed(source), source).program
}

/// Runs a program the verifier accepts by the interpreter of the IR.
fn run(program: &Program, steps: u64) -> Outcome {
    let verified = verify(program).expect("a program the verifier accepts");
    interpreter::run(verified, steps)
}

/// Runs a source program both ways and requires the same end.
fn outcome(source: &str) -> Outcome {
    let tree = parsed(source);
    let program = lowered_tree(&tree, source).program;
    let expected = reference::run(&tree, PLENTY);
    let found = run(&program, PLENTY);
    assert_eq!(
        found, expected,
        "the IR and the source disagree\n{source}\n{program}"
    );
    assert_ne!(
        found,
        Outcome::Unfinished,
        "the run did not finish\n{source}"
    );
    found
}

/// What `main` returns when its body is these statements.
fn result_of(body: &str) -> Outcome {
    outcome(&format!("fn main() -> i64 {{\n{body}\n}}"))
}

/// A small generator of numbers that gives the same run every time.
struct Random(u64);

impl Random {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }

    /// A number below `bound`.
    fn below(&mut self, bound: usize) -> usize {
        usize::try_from(self.next() % bound as u64).expect("below a usize")
    }

    /// True once in `odds` times.
    fn chance(&mut self, odds: usize) -> bool {
        self.below(odds) == 0
    }
}
