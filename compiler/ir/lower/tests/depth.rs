//! Lowering walks the tree recursively. The parser bounds the depth of the
//! tree, and these tests hold lowering to a stack budget at that bound.

use super::*;
use crate::parser::MAX_NESTING;

/// The stack lowering is given here. The thread of a test has 2 MiB.
const STACK: usize = 512 * 1024;

/// Checks and lowers on a thread with [`STACK`] bytes of stack, and gives
/// back the number of blocks.
fn blocks_on_a_small_stack(source: String) -> usize {
    let tree = parsed(&source);
    let lowering = move || {
        let program = lowered_tree(&tree, &source).program;
        program
            .functions
            .iter()
            .map(|function| function.blocks.len())
            .sum()
    };
    let thread = std::thread::Builder::new()
        .stack_size(STACK)
        .spawn(lowering);
    thread.expect("a thread").join().expect("lowering")
}

#[test]
fn the_deepest_expressions_the_parser_accepts_are_lowered() {
    let depth = MAX_NESTING - 1;
    let wrapped = |open: &str, close: &str| {
        format!(
            "fn id(x: i64) -> i64 {{ return x }}
             fn main() -> i64 {{ return {}1{} }}",
            open.repeat(depth),
            close.repeat(depth)
        )
    };
    assert_eq!(blocks_on_a_small_stack(wrapped("-", "")), 2);
    assert_eq!(blocks_on_a_small_stack(wrapped("(", ")")), 2);
    assert_eq!(blocks_on_a_small_stack(wrapped("id(", ")")), 2);
    let chain = format!("fn main() -> i64 {{ return 1{} }}", " + 1".repeat(depth));
    assert_eq!(blocks_on_a_small_stack(chain), 1);
}

#[test]
fn the_deepest_short_circuits_the_parser_accepts_are_lowered() {
    // Each `(true && ` is two levels for the parser: the parentheses and
    // the operator.
    let depth = MAX_NESTING / 2 - 2;
    let nested = format!(
        "fn main() -> i64 {{ if {}true{} {{ return 1 }} return 0 }}",
        "(true && ".repeat(depth),
        ")".repeat(depth)
    );
    // Two blocks for each `&&`, and the three of the `if`.
    assert_eq!(blocks_on_a_small_stack(nested), 2 * depth + 3);
    // Without parentheses the operators nest to the left.
    let links = MAX_NESTING - 3;
    let chain = format!(
        "fn main() -> i64 {{ if true{} {{ return 1 }} return 0 }}",
        " || false".repeat(links)
    );
    assert_eq!(blocks_on_a_small_stack(chain), 2 * links + 3);
}

#[test]
fn the_deepest_blocks_the_parser_accepts_are_lowered() {
    let depth = MAX_NESTING - 1;
    let ifs = format!(
        "fn main() -> i64 {{ {}return 1 {} return 0 }}",
        "if true { ".repeat(depth),
        "}".repeat(depth)
    );
    assert_eq!(blocks_on_a_small_stack(ifs), 2 * depth + 1);
    let whiles = format!(
        "fn main() -> i64 {{ {}return 1 {} return 0 }}",
        "while true { ".repeat(depth),
        "}".repeat(depth)
    );
    assert_eq!(blocks_on_a_small_stack(whiles), 3 * depth + 1);
}

#[test]
fn long_lists_are_lowered_without_depth() {
    let mut source = String::from("fn main() -> i64 {\nlet mut total = 0\n");
    for index in 0..5_000 {
        source.push_str(&format!(
            "let x{index} = {index}\ntotal = total + x{index}\n"
        ));
    }
    source.push_str("if total < 0 { return 1 }");
    source.push_str(&" else if total < 0 { return 1 }".repeat(2_000));
    source.push_str("\nreturn total\n}");
    let tree = parsed(&source);
    let program = lowered_tree(&tree, &source).program;
    assert_eq!(program.functions[0].slots.len(), 5_001);
    assert_eq!(run(&program, PLENTY), Outcome::Returned(12_497_500));
}
