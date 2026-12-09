//! Arbitrary input: the parser returns a well-formed tree or one syntax
//! error, and never panics.

use super::super::parse;
use super::measure::{assert_well_formed, census};
use super::{FACTORIAL, attempt, parsed};
use crate::diagnostics::Kind;
use crate::lexer::lex;

/// A program that uses every production of the grammar, with every token
/// set off by white space so that it can be cut into words.
const EVERYTHING: &str = "\
fn pick ( flag : Bool , a : i64 , b : i64 ) -> i64 {
  let mut total : i64 = a * ( b + 1 ) - - a / 2 % 3
  let ok = ! flag || a <= b && a != b
  if flag { total = total + 1 } else if ok { total = pick ( false , total , 2 ) ; } else { return 0 }
  while total > 10 && total >= b { total = total - step ( total ) }
  step ( 1 )
  return total
}
fn step ( n : i64 ) -> i64 { if n < 0 == true { return 1 } return n ; }
fn main ( ) -> i64 { return pick ( true , 6 , 7 ) }
";

/// Token spellings, and a line break.
const WORDS: [&str; 36] = [
    "fn", "let", "mut", "if", "else", "while", "return", "true", "false", "i64", "Bool", "x",
    "main", "f", "0", "7", "(", ")", "{", "}", ",", ":", ";", "->", "=", "==", "!=", "<", "+", "-",
    "*", "/", "!", "&&", "||", "\n",
];

/// A small deterministic generator, so a failure can be reproduced.
fn next(state: &mut u64) -> usize {
    *state ^= *state << 13;
    *state ^= *state >> 7;
    *state ^= *state << 17;
    usize::try_from(*state % 1_000_003).expect("the remainder fits")
}

/// The words of `source`, with each line break as a word of its own.
fn words(source: &str) -> Vec<&str> {
    source
        .split_inclusive('\n')
        .flat_map(|line| line.split(' ').filter(|word| !word.is_empty()))
        .flat_map(|word| match word.strip_suffix('\n') {
            Some("") => vec!["\n"],
            Some(rest) => vec![rest, "\n"],
            None => vec![word],
        })
        .collect()
}

/// `original` after one random edit: a word removed, repeated, swapped with
/// its neighbour, replaced, or inserted.
fn edited<'a>(original: &[&'a str], state: &mut u64) -> Vec<&'a str> {
    let mut words = original.to_vec();
    let at = next(state) % words.len();
    let neighbour = (at + 1) % words.len();
    let random = WORDS[next(state) % WORDS.len()];
    match next(state) % 5 {
        0 => drop(words.remove(at)),
        1 => words.insert(at, words[at]),
        2 => words.swap(at, neighbour),
        3 => words[at] = random,
        _ => words.insert(at, random),
    }
    words
}

/// What [`check`] saw of one source.
enum Outcome {
    Accepted { statements: usize },
    Rejected,
}

/// Parses `source` and asserts everything that holds for any result.
fn check(source: &str) -> Outcome {
    match attempt(source) {
        Ok(program) => Outcome::Accepted {
            statements: assert_well_formed(&program).statements,
        },
        Err(errors) => {
            assert_eq!(errors.len(), 1, "{source:?}");
            assert_eq!(errors[0].kind, Kind::Syntax, "{source:?}");
            Outcome::Rejected
        }
    }
}

#[test]
fn cutting_a_program_into_words_and_joining_them_keeps_the_program() {
    for seed in [EVERYTHING, FACTORIAL] {
        let original = parsed(seed);

        let rebuilt = parsed(&words(seed).join(" "));

        assert_eq!(rebuilt.node_count, original.node_count);
        assert_eq!(census(&rebuilt).statements, census(&original).statements);
        assert!(census(&original).statements >= 3);
    }
}

#[test]
fn damaged_programs_give_a_well_formed_tree_or_exactly_one_syntax_error() {
    let mut state = 0x9E37_79B9_7F4A_7C15_u64;
    let (mut accepted, mut rejected, mut statements) = (0_usize, 0_usize, 0_usize);
    for round in 0..20_000 {
        let seed = if round % 4 == 0 {
            FACTORIAL
        } else {
            EVERYTHING
        };
        let mut sample = words(seed);
        for _ in 0..next(&mut state) % 4 {
            sample = edited(&sample, &mut state);
        }

        match check(&sample.join(" ")) {
            Outcome::Accepted { statements: count } => {
                accepted += 1;
                statements += count;
            }
            Outcome::Rejected => rejected += 1,
        }
    }

    // Neither arm may be idle: the trees checked must be real programs.
    assert!(accepted >= 4_000, "only {accepted} accepted");
    assert!(rejected >= 4_000, "only {rejected} rejected");
    assert!(statements >= 10 * accepted, "only {statements} statements");
}

#[test]
fn random_words_give_a_tree_or_exactly_one_syntax_error() {
    let mut state = 0x2545_F491_4F6C_DD1D_u64;
    for _ in 0..20_000 {
        let length = next(&mut state) % 30;
        let sample: Vec<&str> = (0..length)
            .map(|_| WORDS[next(&mut state) % WORDS.len()])
            .collect();

        check(&sample.join(" "));
    }
}

#[test]
fn a_token_list_without_an_end_of_file_token_is_handled() {
    assert!(parse(&[]).is_ok_and(|program| program.functions.is_empty()));

    let mut tokens = lex(b"fn main() -> i64 { return 1").expect("lexes");
    tokens.pop();

    let errors = parse(&tokens).expect_err("the brace is missing");
    assert_eq!(errors.len(), 1);
    assert_eq!(errors[0].kind, Kind::Syntax);
}
