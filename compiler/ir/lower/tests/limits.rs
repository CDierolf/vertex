//! Where the two interpreters stop a run that the program did not end, and
//! what they call it. Code generation compares machine code with these
//! outcomes, so the two limits have to be told apart from each other and
//! from a trap.

use super::{MAX_CALL_DEPTH, Outcome, PLENTY, lowered_tree, parsed, reference, run};

/// What the source and its IR each do, in that order.
fn both(source: &str, steps: u64) -> (Outcome, Outcome) {
    let tree = parsed(source);
    let program = lowered_tree(&tree, source).program;
    (reference::run(&tree, steps), run(&program, steps))
}

/// `main` and `calls` calls of `down` inside one another, the innermost
/// of which returns `innermost`, where `n` is 0.
fn nest(calls: usize, innermost: &str) -> String {
    format!(
        "fn down(n: i64) -> i64 {{ if n == 0 {{ return {innermost} }} return 1 + down(n - 1) }}\n\
         fn main() -> i64 {{ return down({}) }}",
        calls - 1
    )
}

#[test]
fn the_deepest_chain_of_calls_is_followed_and_one_more_is_not() {
    let deepest = Outcome::Returned(i64::try_from(MAX_CALL_DEPTH).expect("a small depth") - 1);
    assert_eq!(both(&nest(MAX_CALL_DEPTH, "0"), PLENTY), (deepest, deepest));

    let stopped = (Outcome::TooDeep, Outcome::TooDeep);
    assert_eq!(both(&nest(MAX_CALL_DEPTH + 1, "0"), PLENTY), stopped);
}

#[test]
fn a_trap_beyond_the_deepest_call_is_not_seen() {
    let trapped = (Outcome::DivisionByZero, Outcome::DivisionByZero);
    assert_eq!(both(&nest(MAX_CALL_DEPTH, "n / n"), PLENTY), trapped);

    // The machine would trap here; the interpreters stop first and say why.
    let stopped = (Outcome::TooDeep, Outcome::TooDeep);
    assert_eq!(both(&nest(MAX_CALL_DEPTH + 1, "n / n"), PLENTY), stopped);
}

#[test]
fn a_run_that_is_given_too_few_steps_says_so() {
    let source = "fn main() -> i64 {\n let mut i = 0\n while i < 1000 { i = i + 1 }\n return i\n}";
    let ended = Outcome::Returned(1000);
    assert_eq!(both(source, PLENTY), (ended, ended));
    assert_eq!(both(source, 50), (Outcome::OutOfSteps, Outcome::OutOfSteps));
    assert_eq!(both(source, 0), (Outcome::OutOfSteps, Outcome::OutOfSteps));
}

#[test]
fn only_a_return_or_a_trap_is_a_finished_run() {
    assert!(Outcome::Returned(0).is_finished());
    assert!(Outcome::DivisionByZero.is_finished());
    assert!(Outcome::DivisionOverflow.is_finished());
    assert!(!Outcome::OutOfSteps.is_finished());
    assert!(!Outcome::TooDeep.is_finished());
}
