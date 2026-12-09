//! The worker thread of the command.
//!
//! The deepest programs the parser accepts (nesting 128, specification
//! section 3.2) are checked and built with a process stack limit of
//! 256 KiB and with `RUST_MIN_STACK`, the default size of a new thread's
//! stack, set to 64 KiB. Both are less than the stages need for these
//! programs in an unoptimised build, so the work must run on a thread whose
//! stack the command sets itself. What this pins is "enough for the deepest
//! accepted program, whatever the process limit and the default". Measured
//! by mutation at `7d9aff1`: a worker stack of 64, 256 or 512 KiB fails it;
//! 1 MiB and 3 MiB pass. The 16 MiB of `STACK_BYTES` is a margin above
//! that, not something a test can pin, since the parser accepts no deeper
//! program.
//!
//! A thread that cannot be started is an internal error, status 3.

mod common;

use common::{INTERNAL, RETURNS_7, Scratch, execute, shell_in};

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
            "ulimit -s 256; RUST_MIN_STACK=65536 exec \"$VERTEX\" check deep.vtx",
        );
        let built = shell_in(
            scratch.path(),
            "ulimit -s 256; RUST_MIN_STACK=65536 exec \"$VERTEX\" build deep.vtx -o deep",
        );

        checked.assert_success(&format!("check, {what}"));
        built.assert_success(&format!("build, {what}"));
        assert_eq!(execute(&scratch.join("deep")), Some(exits), "{what}");
    }
}

#[test]
fn a_worker_thread_that_cannot_start_is_an_internal_error() {
    // A limit of one process for the user, who has more already, makes
    // every new thread fail to start (EAGAIN). `ulimit -p` is the spelling
    // of dash, the system's /bin/sh; root is not held to the limit.
    let scratch = Scratch::new();
    scratch.write("a.vtx", RETURNS_7);

    let run = shell_in(
        scratch.path(),
        "ulimit -p 1 2>/dev/null || ulimit -u 1 || exit 99; exec \"$VERTEX\" build a.vtx -o out",
    );

    if run.status == Some(0) {
        return; // the limit is not enforced here, as for root
    }
    run.assert_status(INTERNAL, "a thread that cannot start");
    let lines = run.lines();
    assert_eq!(lines.len(), 1, "{lines:?}");
    assert!(
        lines[0].starts_with("vertex: internal error: cannot start the compiler's thread: "),
        "{lines:?}"
    );
    assert_eq!(scratch.listing(), [("a.vtx".into(), 'f')]);
}
