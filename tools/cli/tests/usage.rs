//! Command lines that section 6.1 does not allow: status 2, the usage text,
//! and no file read or written.
//!
//! The usage is exactly
//!
//! ```text
//! vertex build <source> -o <output>
//! vertex check <source>
//! ```
//!
//! and these tests read it strictly: the words in that order, `-o` the only
//! option, and no operand that begins with `-` (proposed in the handoff;
//! a file whose name begins with `-` is named `./-name`).

mod common;

use common::{INVALID_TOKEN, RETURNS_7, Scratch, run_in};
use std::ffi::OsStr;
use std::os::unix::ffi::OsStrExt;

/// Runs each command line in a directory that holds a valid `ok.vtx`, an
/// invalid `bad.vtx` and a valid `-x.vtx`, and requires a usage error that
/// leaves the directory as it was.
fn assert_usage_errors(lines: &[&[&str]]) {
    let scratch = Scratch::new();
    scratch.write("ok.vtx", RETURNS_7);
    scratch.write("bad.vtx", INVALID_TOKEN);
    scratch.write("-x.vtx", RETURNS_7);
    let before = scratch.listing();
    for arguments in lines {
        let run = run_in(scratch.path(), *arguments);

        run.assert_usage_error(&format!("{arguments:?}"));
        assert_eq!(
            scratch.listing(),
            before,
            "{arguments:?} changed the directory"
        );
    }
}

#[test]
fn no_arguments_is_a_usage_error() {
    assert_usage_errors(&[&[]]);
}

#[test]
fn a_command_that_does_not_exist_is_a_usage_error() {
    // `--help` and `-h` alone are not usage errors (section 6.1, C2 of
    // ADR-0010): `help.rs`.
    assert_usage_errors(&[
        &["ok.vtx"],
        &["help"],
        &["--version"],
        &["Check", "ok.vtx"],
        &["checks", "ok.vtx"],
        &["run", "ok.vtx"],
        &["", "ok.vtx"],
        &["check ok.vtx"],
    ]);
}

#[test]
fn help_with_anything_else_or_spelt_otherwise_is_a_usage_error() {
    // Section 6.1: only `vertex --help` and `vertex -h`, each as the only
    // argument, write the usage; every other command line of neither form
    // is a usage error (C2 and C4 of ADR-0010).
    assert_usage_errors(&[
        &["--help", "extra"],
        &["-h", "extra"],
        &["--help", "--help"],
        &["-h", "-h"],
        &["--help", "-h"],
        &["--help", "ok.vtx"],
        &["-help"],
        &["--HELP"],
        &["-H"],
        &["--h"],
        &["--help "],
        &["", "--help"],
        &["check", "--help"],
        &["check", "-h"],
        &["build", "--help"],
        &["build", "ok.vtx", "-o", "--help"],
        &["build", "ok.vtx", "-o", "-h"],
    ]);
}

#[test]
fn check_takes_exactly_one_source() {
    assert_usage_errors(&[
        &["check"],
        &["check", "ok.vtx", "ok.vtx"],
        &["check", "ok.vtx", "-o", "out"],
        &["check", "-o", "out", "ok.vtx"],
    ]);
}

#[test]
fn build_takes_a_source_then_dash_o_then_an_output() {
    assert_usage_errors(&[
        &["build"],
        &["build", "ok.vtx"],
        &["build", "ok.vtx", "-o"],
        &["build", "ok.vtx", "out"],
        &["build", "ok.vtx", "out", "-o"],
        &["build", "-o", "out", "ok.vtx"],
        &["build", "ok.vtx", "-O", "out"],
        &["build", "ok.vtx", "--output", "out"],
        &["build", "ok.vtx", "-oout"],
        &["build", "ok.vtx", "-o", "out", "extra"],
        &["build", "ok.vtx", "-o", "out", "-o", "other"],
    ]);
}

#[test]
fn an_operand_that_begins_with_a_dash_is_a_usage_error() {
    assert_usage_errors(&[
        &["check", "-x.vtx"],
        &["check", "-"],
        &["check", "--", "ok.vtx"],
        &["check", "-o"],
        &["build", "-x.vtx", "-o", "out"],
        &["build", "ok.vtx", "-o", "-out"],
        &["build", "ok.vtx", "-o", "-"],
    ]);
}

#[test]
fn a_file_whose_name_begins_with_a_dash_is_named_with_dot_slash() {
    let scratch = Scratch::new();
    scratch.write("-x.vtx", RETURNS_7);

    run_in(scratch.path(), ["check", "./-x.vtx"]).assert_success("check ./-x.vtx");
}

#[test]
fn a_usage_error_comes_before_reading_the_source() {
    // An invalid source and a missing one give status 2, not 1, when the
    // command line is wrong: nothing is read before the line is accepted.
    assert_usage_errors(&[
        &["check", "bad.vtx", "extra"],
        &["build", "bad.vtx", "-o"],
        &["build", "bad.vtx", "-o", "out", "extra"],
        &["check", "missing.vtx", "extra"],
    ]);
}

#[test]
fn each_usage_error_says_what_is_wrong() {
    // The present wording, pinned so that a message cannot be given to the
    // wrong mistake; the words are not a requirement of the specification.
    let scratch = Scratch::new();
    let dash_ff = OsStr::from_bytes(b"-\xff");
    let cases: [(Vec<&OsStr>, &str); 8] = [
        (vec![], "vertex: no command given"),
        (vec![OsStr::new("run")], "vertex: unknown command `run`"),
        (
            vec![OsStr::new("--help"), OsStr::new("x")],
            "vertex: `--help` takes nothing after it",
        ),
        (
            vec![OsStr::new("-h"), OsStr::new("x")],
            "vertex: `-h` takes nothing after it",
        ),
        (
            vec![OsStr::new("check")],
            "vertex: `check` takes one source path",
        ),
        (
            vec![OsStr::new("build"), OsStr::new("ok.vtx")],
            "vertex: `build` takes a source path, then `-o` and an output path",
        ),
        (
            vec![OsStr::new("check"), OsStr::new("-x.vtx")],
            "vertex: `-x.vtx` is not a path here: write `./-x.vtx` for a file whose name begins with `-`",
        ),
        (
            vec![OsStr::new("check"), dash_ff],
            "vertex: `-\\x{ff}` is not a path here: write `./-\\x{ff}` for a file whose name begins with `-`",
        ),
    ];
    for (arguments, first) in cases {
        let run = run_in(scratch.path(), &arguments);

        run.assert_usage_error(first);
        assert_eq!(run.lines()[0], first);
    }
}

#[test]
fn an_argument_that_is_not_utf8_is_escaped_in_the_usage_error() {
    let scratch = Scratch::new();
    let command = OsStr::from_bytes(b"ch\xffeck");

    let run = run_in(scratch.path(), [command, OsStr::new("ok.vtx")]);

    run.assert_usage_error("a command that is not UTF-8");
    assert!(run.lines()[0].contains("ch\\x{ff}eck"), "{:?}", run.lines());
}

#[test]
fn a_control_character_in_an_argument_is_escaped_in_the_usage_error() {
    let scratch = Scratch::new();

    let run = run_in(scratch.path(), ["\u{1b}[2J\nforged line", "ok.vtx"]);

    run.assert_usage_error("a command with an escape sequence and a line feed");
    let first = &run.lines()[0];
    assert!(first.contains("\\u{1b}[2J\\u{a}forged line"), "{first:?}");
    assert!(!run.stderr.contains(&0x1b), "{:?}", run.lines());
}

#[test]
fn a_reader_of_standard_error_that_has_gone_does_not_change_the_status() {
    // The reading end is closed before the child can write its usage text.
    let stderr = common::reader_gone();
    let mut child = common::forking(|| common::vertex().stderr(stderr).spawn())
        .expect("the vertex binary starts");

    let status = child.wait().expect("the child exits");

    assert_eq!(status.code(), Some(2));
}
