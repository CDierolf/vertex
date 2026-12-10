//! A source whose failing phase finds many errors (C6 of ADR-0010): at most
//! 100 header lines, then one more line saying how many were left out. The
//! status and the first header are those of every other rejected source;
//! `check` and `build` write the same lines (O7).
//!
//! Section 6.2 requires only the first header (O5, "it may report more"),
//! so the number 100 and the closing line are this command's, not the
//! specification's. The closing line is one of the lines of C5: wording
//! not normative, escaped. Its present wording is pinned here so that the
//! number it gives is checked.

mod common;

use common::{LIMIT, REJECTED, Run, Scratch, run_in};
use std::time::Instant;

/// The most headers written for one source, written out by hand from C6.
const CAP: usize = 100;

/// `count` lines of one `@` each: `count` invalid tokens, `name:<n>:1`.
fn at_signs(count: usize) -> String {
    "@\n".repeat(count)
}

/// A program with `count` unknown names, one on each of lines 2 and on,
/// each at column 16: errors of the checking phase.
fn unknown_names(count: usize) -> String {
    let lines: String = (0..count)
        .map(|n| format!("    let v{n:03} = u{n:03}\n"))
        .collect();
    format!("fn main() -> i64 {{\n{lines}    return 0\n}}\n")
}

/// Requires status 1, then the headers `<path>:<line>:<column>: error[<kind>]: `
/// of `positions` in order, then, when `left_out` is not 0, exactly one
/// line saying so, and nothing else.
fn assert_capped(
    run: &Run,
    path: &str,
    kind: &str,
    positions: impl Iterator<Item = (usize, usize)>,
    left_out: usize,
    what: &str,
) {
    run.assert_status(REJECTED, what);
    let lines = run.lines();
    let headers: Vec<String> = positions
        .map(|(line, column)| format!("{path}:{line}:{column}: error[{kind}]: "))
        .collect();
    let closing = usize::from(left_out > 0);
    assert_eq!(lines.len(), headers.len() + closing, "{what}: line count");
    for (line, header) in lines.iter().zip(&headers) {
        assert!(
            line.starts_with(header),
            "{what}: {line:?}, expected {header:?}"
        );
    }
    if left_out > 0 {
        let last = &lines[headers.len()];
        assert!(!last.contains(": error["), "{what}: {last:?} is a header");
        let noun = if left_out == 1 { "error" } else { "errors" };
        assert_eq!(
            *last,
            format!("vertex: {left_out} more {noun} not shown"),
            "{what}: the present wording"
        );
    }
}

/// Lines 1 to `count` at column 1.
fn first_columns(count: usize) -> impl Iterator<Item = (usize, usize)> {
    (1..=count).map(|line| (line, 1))
}

#[test]
fn a_hundred_and_one_errors_give_a_hundred_headers_and_one_line_more() {
    let scratch = Scratch::new();
    scratch.write("many.vtx", at_signs(CAP + 1));

    let run = run_in(scratch.path(), ["check", "many.vtx"]);

    let what = "101 invalid tokens";
    assert_capped(
        &run,
        "many.vtx",
        "invalid-token",
        first_columns(CAP),
        1,
        what,
    );
}

#[test]
fn a_hundred_errors_or_fewer_are_all_written() {
    for count in [1, CAP - 1, CAP] {
        let scratch = Scratch::new();
        scratch.write("many.vtx", at_signs(count));

        let run = run_in(scratch.path(), ["check", "many.vtx"]);

        let what = format!("{count} invalid tokens");
        assert_capped(
            &run,
            "many.vtx",
            "invalid-token",
            first_columns(count),
            0,
            &what,
        );
    }
}

#[test]
fn errors_of_the_checking_phase_are_capped_the_same_way() {
    let scratch = Scratch::new();
    scratch.write("names.vtx", unknown_names(CAP + 1));

    let run = run_in(scratch.path(), ["check", "names.vtx"]);

    let positions = (2..2 + CAP).map(|line| (line, 16));
    assert_capped(
        &run,
        "names.vtx",
        "unknown-name",
        positions,
        1,
        "101 unknown names",
    );
}

#[test]
fn check_and_build_write_the_same_lines_under_the_cap() {
    let scratch = Scratch::new();
    scratch.write("many.vtx", at_signs(2 * CAP));

    let checked = run_in(scratch.path(), ["check", "many.vtx"]);
    let built = run_in(scratch.path(), ["build", "many.vtx", "-o", "out"]);

    assert_capped(
        &checked,
        "many.vtx",
        "invalid-token",
        first_columns(CAP),
        CAP,
        "check",
    );
    assert_capped(
        &built,
        "many.vtx",
        "invalid-token",
        first_columns(CAP),
        CAP,
        "build",
    );
    assert_eq!(checked.stderr, built.stderr);
    assert_eq!(scratch.listing(), [("many.vtx".into(), 'f')]);
}

#[test]
fn a_mebibyte_of_errors_gives_a_hundred_and_one_lines() {
    // 1,048,576 invalid tokens on one line, at columns 1 and on. Without
    // the cap this wrote 1,048,576 lines, 69,143,488 bytes with the path
    // `at1m.vtx` (ADR-0010, C6).
    let scratch = Scratch::new();
    let count = 1 << 20;
    scratch.write("many.vtx", "@".repeat(count));

    let run = run_in(scratch.path(), ["check", "many.vtx"]);

    let positions = (1..=CAP).map(|column| (1, column));
    let left_out = count - CAP;
    assert_capped(
        &run,
        "many.vtx",
        "invalid-token",
        positions,
        left_out,
        "1 MiB of @",
    );
    assert_eq!(left_out, 1_048_476);
}

/// The most errors a source can have: [`LIMIT`] bytes of `@`. The phases
/// still collect every diagnostic, so this needs about 1.8 GiB and is
/// ignored by default. Measured for VTX-024 in a debug build: 2.4 s, and
/// 1,853,680 KiB at most resident for the command (GNU `time`); without
/// the cap the same source took 17.1 s and wrote 1,146,516,801 bytes of
/// standard error. Run it:
///
/// ```text
/// orchestration/capped cargo test --locked -p vertex-cli --test many \
///     -- --ignored --nocapture
/// ```
#[test]
#[ignore = "about 1.8 GiB; see the handoff of VTX-024 (C6)"]
fn the_most_errors_a_source_can_have_give_a_hundred_and_one_lines() {
    let scratch = Scratch::new();
    scratch.write("many.vtx", "@".repeat(LIMIT));
    let started = Instant::now();

    let run = run_in(scratch.path(), ["check", "many.vtx"]);

    let elapsed = started.elapsed();
    let positions = (1..=CAP).map(|column| (1, column));
    assert_capped(
        &run,
        "many.vtx",
        "invalid-token",
        positions,
        LIMIT - CAP,
        "16 MiB of @",
    );
    println!(
        "{LIMIT} invalid tokens: {} bytes of standard error in {elapsed:.2?}",
        run.stderr.len()
    );
}
