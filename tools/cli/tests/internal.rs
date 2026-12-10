//! Internal errors: status 3, one line on standard error, and the output
//! path as it was (section 6.3, O2, O6).
//!
//! No source makes the real compiler panic or fail after checking, so
//! these tests replace the compiler with stand-ins that do. Each case runs
//! in a child process: this test binary started again with the variable
//! [`MODE`] set, in which the test `child` runs the command's own entry
//! point, `vertex_cli::run`, panic hook and all, with a stand-in, and exits
//! with its status. The parent sees what a user of the command would.

mod common;

use common::{RETURNS_7, Scratch};
use std::ffi::OsString;
use std::fs;
use std::process::{Command, Stdio};
use vertex_cli::{Failure, Pipeline};
use vertex_compiler::diagnostics::Diagnostic;

/// Set in the child: which stand-in to use.
const MODE: &str = "VERTEX_CLI_TEST_MODE";
/// Set in the child: the command's arguments, one per line.
const ARGUMENTS: &str = "VERTEX_CLI_TEST_ARGUMENTS";

fn build_panics(_: &[u8]) -> Result<Vec<u8>, Failure> {
    panic!("a deliberate panic\non two lines, with \u{1b}[2J in it");
}

fn build_fails(_: &[u8]) -> Result<Vec<u8>, Failure> {
    Err(Failure::Internal(
        "a deliberate failure after checking".to_owned(),
    ))
}

fn check_panics(_: &[u8]) -> Result<(), Vec<Diagnostic>> {
    panic!("a deliberate panic in checking");
}

fn build_panics_with_a_string(_: &[u8]) -> Result<Vec<u8>, Failure> {
    std::panic::panic_any(format!("a deliberate panic with a {} payload", "String"));
}

fn build_panics_with_no_message(_: &[u8]) -> Result<Vec<u8>, Failure> {
    std::panic::panic_any(17_u32);
}

/// Not a test of its own: the body of the child process.
#[test]
fn child() {
    let Some(mode) = std::env::var_os(MODE) else {
        return;
    };
    let real = Pipeline::VERTEX;
    let pipeline = match mode.to_str() {
        Some("build panics") => Pipeline {
            build: build_panics,
            ..real
        },
        Some("build fails") => Pipeline {
            build: build_fails,
            ..real
        },
        Some("check panics") => Pipeline {
            check: check_panics,
            ..real
        },
        Some("string payload") => Pipeline {
            build: build_panics_with_a_string,
            ..real
        },
        Some("no message") => Pipeline {
            build: build_panics_with_no_message,
            ..real
        },
        _ => panic!("unknown mode {mode:?}"),
    };
    let arguments = std::env::var(ARGUMENTS).expect("the arguments");
    let arguments: Vec<OsString> = arguments.lines().map(OsString::from).collect();
    let status = vertex_cli::run(arguments, pipeline);
    std::process::exit(i32::from(status.code()));
}

/// Runs the child in `directory` and gives its status and standard error.
fn in_child(directory: &std::path::Path, mode: &str, arguments: &[&str]) -> (Option<i32>, String) {
    let output = common::output_of(
        Command::new(std::env::current_exe().expect("this test binary"))
            .args([
                "--exact",
                "child",
                "--nocapture",
                "--test-threads=1",
                "--quiet",
            ])
            .env(MODE, mode)
            .env(ARGUMENTS, arguments.join("\n"))
            .current_dir(directory)
            .stdin(Stdio::null()),
    );
    let stderr = String::from_utf8(output.stderr).expect("standard error is UTF-8");
    (output.status.code(), stderr)
}

/// Requires status 3 and exactly one line, `vertex: internal error: ...`.
fn assert_internal(found: &(Option<i32>, String), what: &str) {
    assert_eq!(found.0, Some(3), "{what}: {}", found.1);
    let lines: Vec<&str> = found.1.lines().collect();
    assert_eq!(lines.len(), 1, "{what}: {lines:?}");
    assert!(found.1.ends_with('\n'), "{what}: {:?}", found.1);
    assert!(
        lines[0].starts_with("vertex: internal error: "),
        "{what}: {lines:?}"
    );
    assert!(!found.1.contains('\u{1b}'), "{what}: {lines:?}");
}

/// Requires the one line of a panic: `vertex: internal error: <message>
/// (<file>:<line>)`, the place being in this file. The words of the line
/// are the present wording, not a requirement of the specification.
fn assert_panic_line(found: &(Option<i32>, String), message: &str) {
    assert_internal(found, message);
    let line = found.1.trim_end_matches('\n');
    let place = line
        .strip_prefix(&format!("vertex: internal error: {message} ("))
        .and_then(|rest| rest.strip_suffix(')'))
        .unwrap_or_else(|| panic!("not the line of a panic with {message:?}: {line:?}"));
    let (file, number) = place
        .rsplit_once(':')
        .unwrap_or_else(|| panic!("no line number: {line:?}"));
    assert!(file.ends_with("tests/internal.rs"), "{line:?}");
    assert!(number.parse::<u32>().is_ok_and(|n| n > 0), "{line:?}");
}

#[test]
fn a_panic_in_build_is_status_3_with_one_line_and_no_file() {
    let scratch = Scratch::new();
    scratch.write("a.vtx", RETURNS_7);

    let found = in_child(
        scratch.path(),
        "build panics",
        &["build", "a.vtx", "-o", "out"],
    );

    assert_internal(&found, "a panic in build");
    assert!(
        found.1.contains("a deliberate panic\\u{a}on two lines"),
        "{}",
        found.1
    );
    assert_eq!(scratch.listing(), [("a.vtx".into(), 'f')]);
}

#[test]
fn a_panic_in_check_is_status_3_with_one_line() {
    let scratch = Scratch::new();
    scratch.write("a.vtx", RETURNS_7);

    let found = in_child(scratch.path(), "check panics", &["check", "a.vtx"]);

    assert_panic_line(&found, "a deliberate panic in checking");
}

#[test]
fn panics_with_other_payloads_are_status_3_with_one_line() {
    let scratch = Scratch::new();
    scratch.write("a.vtx", RETURNS_7);

    let string = in_child(
        scratch.path(),
        "string payload",
        &["build", "a.vtx", "-o", "out"],
    );
    let other = in_child(
        scratch.path(),
        "no message",
        &["build", "a.vtx", "-o", "out"],
    );

    assert_panic_line(&string, "a deliberate panic with a String payload");
    assert_panic_line(&other, "a panic without a message");
    assert_eq!(scratch.listing(), [("a.vtx".into(), 'f')]);
}

#[test]
fn a_failure_after_checking_is_status_3_and_leaves_the_old_output() {
    let scratch = Scratch::new();
    scratch.write("a.vtx", RETURNS_7);
    scratch.write("out", b"the old output");
    let before = scratch.listing();

    let found = in_child(
        scratch.path(),
        "build fails",
        &["build", "a.vtx", "-o", "out"],
    );

    assert_internal(&found, "a failure after checking");
    assert!(
        found.1.contains("a deliberate failure after checking"),
        "{}",
        found.1
    );
    assert_eq!(scratch.listing(), before);
    assert_eq!(
        fs::read(scratch.join("out")).expect("out"),
        b"the old output"
    );
}

#[test]
fn a_failure_after_checking_comes_before_an_output_that_may_not_be_replaced() {
    // C16 of ADR-0010: the look of C8 and C9 is just before the rename, in
    // the last step, so status 3 from an earlier step comes first. The
    // output is the source (C8), then a directory (C9).
    let scratch = Scratch::new();
    scratch.write("a.vtx", RETURNS_7);
    scratch.directory("d");
    let before = scratch.listing();
    for output in ["a.vtx", "d"] {
        let found = in_child(
            scratch.path(),
            "build fails",
            &["build", "a.vtx", "-o", output],
        );

        assert_internal(&found, output);
        assert_eq!(scratch.listing(), before, "{output}");
        let source = fs::read(scratch.join("a.vtx")).expect("a.vtx");
        assert_eq!(source, RETURNS_7.as_bytes(), "{output}");
    }
}

#[test]
fn a_panic_in_build_leaves_the_old_output() {
    let scratch = Scratch::new();
    scratch.write("a.vtx", RETURNS_7);
    scratch.write("out", b"the old output");
    let before = scratch.listing();

    let found = in_child(
        scratch.path(),
        "build panics",
        &["build", "a.vtx", "-o", "out"],
    );

    assert_internal(&found, "a panic over an old output");
    assert_eq!(scratch.listing(), before);
    assert_eq!(
        fs::read(scratch.join("out")).expect("out"),
        b"the old output"
    );
}

#[test]
fn a_stand_in_that_panics_does_not_disturb_a_rejected_check() {
    // The child's harness works: with the real pipeline the statuses are
    // those of the real command.
    let scratch = Scratch::new();
    scratch.write("bad.vtx", "@");

    let found = in_child(scratch.path(), "build panics", &["check", "bad.vtx"]);

    assert_eq!(found.0, Some(1), "{}", found.1);
    assert!(
        found.1.starts_with("bad.vtx:1:1: error[invalid-token]: "),
        "{}",
        found.1
    );
}
