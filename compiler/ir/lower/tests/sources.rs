//! The source range that lowering records for each part of the IR.
//!
//! Each test gives the IR of a program as text and, after `//` on the line
//! of a function, an instruction or a terminator, the source text of the
//! range recorded for it. A range of several lines is cut after its first.

use super::*;
use crate::ast::Span;
use crate::diagnostics::Position;
use crate::ir::{BlockId, FunctionId, Place};

/// The byte of the source at a position.
fn offset(source: &str, position: Position) -> usize {
    let lines_before = source.split_inclusive('\n').take(position.line - 1);
    lines_before.map(str::len).sum::<usize>() + position.column - 1
}

fn written(source: &str, range: Span) -> String {
    let text = &source[offset(source, range.start)..offset(source, range.end)];
    match text.split_once('\n') {
        Some((first, _)) => format!("{first} ..."),
        None => text.to_owned(),
    }
}

/// The text of a program's lowering after the line that names the entry,
/// with the source text of each range.
fn annotated(source: &str) -> String {
    let lowered = lowered_tree(&parsed(source), source);
    let text = lowered.program.to_string();
    let (_, functions) = text.split_once("\n\n").expect("an entry line");
    let mut result = String::new();
    // The function, the block and the line of the block that come next.
    let (mut function, mut block, mut index) = (0, 0, 0);
    for line in functions.lines() {
        let place = if line.starts_with("fn ") {
            function += 1;
            Some(Place::Function(FunctionId(function - 1)))
        } else if line.starts_with("  b") {
            let number = line.trim().trim_start_matches('b').trim_end_matches(':');
            block = number.parse().expect("the number of a block");
            index = 0;
            None
        } else if line.starts_with("    ") && !line.starts_with("    slot ") {
            let function = FunctionId(function - 1);
            let instructions = &lowered.program.functions[function.0].blocks[block].instructions;
            index += 1;
            let block = BlockId(block);
            Some(if index <= instructions.len() {
                let index = index - 1;
                Place::Instruction {
                    function,
                    block,
                    index,
                }
            } else {
                Place::Terminator { function, block }
            })
        } else {
            None
        };
        result += line;
        if let Some(place) = place {
            let range = lowered.sources.range(place).expect("a range");
            result += "  // ";
            result += &written(source, range);
        }
        result += "\n";
    }
    result
}

#[track_caller]
fn assert_ranges(source: &str, expected: &str) {
    let found = annotated(source);
    assert_eq!(found, expected, "\n{source}\ngave\n{found}");
}

#[test]
fn an_instruction_has_the_range_of_its_expression_and_a_store_that_of_its_statement() {
    assert_ranges(
        "\
fn main() -> i64 {
    let mut a = -(1 + 2)
    a = a * 3
    let b = !true
    return a
}
",
        "\
fn f0 main() -> i64 {  // fn main() -> i64 { ...
    slot s0: i64
    slot s1: Bool
  b0:
    v0 = integer 1  // 1
    v1 = integer 2  // 2
    v2 = add v0, v1  // 1 + 2
    v3 = negate v2  // -(1 + 2)
    store s0, v3  // let mut a = -(1 + 2)
    v4 = load s0  // a
    v5 = integer 3  // 3
    v6 = multiply v4, v5  // a * 3
    store s0, v6  // a = a * 3
    v7 = boolean true  // true
    v8 = not v7  // !true
    store s1, v8  // let b = !true
    v9 = load s0  // a
    return v9  // return a
}
",
    );
}

#[test]
fn a_call_has_the_range_of_the_call_as_a_statement_and_as_an_expression() {
    assert_ranges(
        "\
fn twice(n: i64) -> i64 { return n + n }
fn main() -> i64 {
    twice(1)
    return twice(twice(2))
}
",
        "\
fn f0 twice(s0: i64) -> i64 {  // fn twice(n: i64) -> i64 { return n + n }
  b0:
    v0 = load s0  // n
    v1 = load s0  // n
    v2 = add v0, v1  // n + n
    return v2  // return n + n
}

fn f1 main() -> i64 {  // fn main() -> i64 { ...
  b0:
    v0 = integer 1  // 1
    v1 = call f0(v0)  // twice(1)
    v2 = integer 2  // 2
    v3 = call f0(v2)  // twice(2)
    v4 = call f0(v3)  // twice(twice(2))
    return v4  // return twice(twice(2))
}
",
    );
}

#[test]
fn the_branch_of_an_if_has_the_range_of_its_condition_and_the_jumps_that_of_the_statement() {
    assert_ranges(
        "\
fn main() -> i64 {
    let mut a = 0
    if a < 1 {
        a = 1
    } else if a < 2 {
        a = 2
    } else {
        a = 3
    }
    return a
}
",
        "\
fn f0 main() -> i64 {  // fn main() -> i64 { ...
    slot s0: i64
  b0:
    v0 = integer 0  // 0
    store s0, v0  // let mut a = 0
    v1 = load s0  // a
    v2 = integer 1  // 1
    v3 = less v1, v2  // a < 1
    branch v3, b1, b2  // a < 1
  b1:
    v4 = integer 1  // 1
    store s0, v4  // a = 1
    jump b3  // if a < 1 { ...
  b2:
    v5 = load s0  // a
    v6 = integer 2  // 2
    v7 = less v5, v6  // a < 2
    branch v7, b4, b5  // a < 2
  b3:
    v10 = load s0  // a
    return v10  // return a
  b4:
    v8 = integer 2  // 2
    store s0, v8  // a = 2
    jump b3  // if a < 1 { ...
  b5:
    v9 = integer 3  // 3
    store s0, v9  // a = 3
    jump b3  // if a < 1 { ...
}
",
    );
}

#[test]
fn the_branch_of_a_while_has_the_range_of_its_condition_and_the_jumps_that_of_the_statement() {
    assert_ranges(
        "\
fn main() -> i64 {
    let mut a = 0
    while a < 3 {
        a = a + 1
    }
    return a
}
",
        "\
fn f0 main() -> i64 {  // fn main() -> i64 { ...
    slot s0: i64
  b0:
    v0 = integer 0  // 0
    store s0, v0  // let mut a = 0
    jump b1  // while a < 3 { ...
  b1:
    v1 = load s0  // a
    v2 = integer 3  // 3
    v3 = less v1, v2  // a < 3
    branch v3, b2, b3  // a < 3
  b2:
    v4 = load s0  // a
    v5 = integer 1  // 1
    v6 = add v4, v5  // a + 1
    store s0, v6  // a = a + 1
    jump b1  // while a < 3 { ...
  b3:
    v7 = load s0  // a
    return v7  // return a
}
",
    );
}

#[test]
fn all_that_a_short_circuit_adds_has_its_range_and_a_carried_operand_keeps_its_own() {
    // `(a && b)` is carried from b2 to b4 in s4: its store and its load
    // have the range of the operand, parentheses and all.
    assert_ranges(
        "\
fn main() -> i64 {
    let a = true
    let b = false
    if (a && b) == (b || a) {
        return 1
    }
    return 0
}
",
        "\
fn f0 main() -> i64 {  // fn main() -> i64 { ...
    slot s0: Bool
    slot s1: Bool
    slot s2: Bool
    slot s3: Bool
    slot s4: Bool
  b0:
    v0 = boolean true  // true
    store s0, v0  // let a = true
    v1 = boolean false  // false
    store s1, v1  // let b = false
    v2 = load s0  // a
    store s2, v2  // a && b
    branch v2, b1, b2  // a && b
  b1:
    v3 = load s1  // b
    store s2, v3  // a && b
    jump b2  // a && b
  b2:
    v4 = load s2  // a && b
    v5 = load s1  // b
    store s3, v5  // b || a
    store s4, v4  // (a && b)
    branch v5, b4, b3  // b || a
  b3:
    v6 = load s0  // a
    store s3, v6  // b || a
    jump b4  // b || a
  b4:
    v7 = load s3  // b || a
    v8 = load s4  // (a && b)
    v9 = equal v8, v7  // (a && b) == (b || a)
    branch v9, b5, b6  // (a && b) == (b || a)
  b5:
    v10 = integer 1  // 1
    return v10  // return 1
  b6:
    v11 = integer 0  // 0
    return v11  // return 0
}
",
    );
}

#[test]
fn each_of_several_carried_operands_keeps_its_own_range() {
    // `10` and `20` are both carried from b0 to b2, in s2 and s3.
    assert_ranges(
        "\
fn pick(x: i64, y: i64, c: Bool) -> i64 { return x }
fn main() -> i64 {
    let a = true
    return pick(10, 20, a && a)
}
",
        "\
fn f0 pick(s0: i64, s1: i64, s2: Bool) -> i64 {  // fn pick(x: i64, y: i64, c: Bool) -> i64 { return x }
  b0:
    v0 = load s0  // x
    return v0  // return x
}

fn f1 main() -> i64 {  // fn main() -> i64 { ...
    slot s0: Bool
    slot s1: Bool
    slot s2: i64
    slot s3: i64
  b0:
    v0 = boolean true  // true
    store s0, v0  // let a = true
    v1 = integer 10  // 10
    v2 = integer 20  // 20
    v3 = load s0  // a
    store s1, v3  // a && a
    store s2, v1  // 10
    store s3, v2  // 20
    branch v3, b1, b2  // a && a
  b1:
    v4 = load s0  // a
    store s1, v4  // a && a
    jump b2  // a && a
  b2:
    v5 = load s1  // a && a
    v6 = load s2  // 10
    v7 = load s3  // 20
    v8 = call f0(v6, v7, v5)  // pick(10, 20, a && a)
    return v8  // return pick(10, 20, a && a)
}
",
    );
}

#[test]
fn there_is_no_range_for_the_program_or_for_a_place_it_does_not_have() {
    let source = include_str!("../../../../examples/factorial.vtx");
    let sources = lowered_tree(&parsed(source), source).sources;
    let (factorial, main, neither) = (FunctionId(0), FunctionId(1), FunctionId(2));
    let instruction = |function, block, index| Place::Instruction {
        function,
        block: BlockId(block),
        index,
    };
    let terminator = |function, block| Place::Terminator {
        function,
        block: BlockId(block),
    };

    // `factorial` has three blocks, the first of three instructions;
    // `main` has one block of two.
    assert_eq!(sources.range(Place::Program), None);
    assert!(sources.range(Place::Function(main)).is_some());
    assert_eq!(sources.range(Place::Function(neither)), None);
    assert!(sources.range(instruction(factorial, 0, 2)).is_some());
    assert_eq!(sources.range(instruction(factorial, 0, 3)), None);
    assert!(sources.range(instruction(factorial, 2, 0)).is_some());
    assert_eq!(sources.range(instruction(factorial, 3, 0)), None);
    assert_eq!(sources.range(instruction(main, 0, 2)), None);
    assert_eq!(sources.range(instruction(main, 1, 0)), None);
    assert_eq!(sources.range(instruction(neither, 0, 0)), None);
    assert!(sources.range(terminator(factorial, 2)).is_some());
    assert_eq!(sources.range(terminator(factorial, 3)), None);
    assert!(sources.range(terminator(main, 0)).is_some());
    assert_eq!(sources.range(terminator(main, 1)), None);
    assert_eq!(sources.range(terminator(neither, 0)), None);
}
