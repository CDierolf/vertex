//! The deepest programs the parser accepts (nesting 128, specification
//! section 3.2) through the command, started with a stack limit of 256 KiB:
//! far less than the stages need for them in an unoptimised build, so the
//! command must not do the work on the stack it was started with.

mod common;

use common::{Scratch, execute, shell_in};

/// Sources nested to exactly 128, each with what its executable exits
/// with.
fn deepest() -> Vec<(&'static str, String, i32)> {
    let parentheses = format!(
        "fn main() -> i64 {{\n    return {}1{}\n}}\n",
        "(".repeat(127),
        ")".repeat(127)
    );
    let chain = format!(
        "fn main() -> i64 {{\n    return 1{}\n}}\n",
        " + 1".repeat(127)
    );
    let calls = format!(
        "fn f(a: i64) -> i64 {{\n    return a + 1\n}}\nfn main() -> i64 {{\n    return {}0{}\n}}\n",
        "f(".repeat(127),
        ")".repeat(127)
    );
    let blocks = format!(
        "fn main() -> i64 {{\n{}return 9\n{}    return 0\n}}\n",
        "if true {\n".repeat(127),
        "}\n".repeat(127)
    );
    let unary = format!(
        "fn main() -> i64 {{\n    return {}5\n}}\n",
        "- -".repeat(63) + "-"
    );
    vec![
        ("parentheses", parentheses, 1),
        ("a chain of operators", chain, 128),
        ("calls", calls, 127),
        ("blocks", blocks, 9),
        ("unary operators", unary, 256 - 5),
    ]
}

#[test]
fn the_deepest_programs_are_checked_and_built_on_a_small_stack() {
    let scratch = Scratch::new();
    for (what, source, exits) in deepest() {
        scratch.write("deep.vtx", &source);

        let checked = shell_in(
            scratch.path(),
            "ulimit -s 256; exec \"$VERTEX\" check deep.vtx",
        );
        let built = shell_in(
            scratch.path(),
            "ulimit -s 256; exec \"$VERTEX\" build deep.vtx -o deep",
        );

        checked.assert_success(&format!("check, {what}"));
        built.assert_success(&format!("build, {what}"));
        assert_eq!(execute(&scratch.join("deep")), Some(exits), "{what}");
    }
}
