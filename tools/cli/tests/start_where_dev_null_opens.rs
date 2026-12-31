//! The start where `/dev/null` can be opened (ADR-0012 W4, "Its property"):
//! it leaves each descriptor that is closed or open only as a path to the
//! Rust runtime, which puts `/dev/null` on a closed one and leaves a path as
//! it is, so the command does what it did before W4.
//!
//! These tests pass on the command before W4 too; they are not W4's
//! regression tests, which fail there (`start_limit.rs`,
//! `start_namespace.rs`). They were added after the mutation run of the
//! implementing step, in which a start that put its placeholder where
//! `/dev/null` opens, and one that asked for three opens of `/dev/null`
//! whatever the number of descriptors, passed every test. The descriptors
//! are closed, and the limit set, in the innermost shell, which then
//! replaces itself with the command (ADR-0012, E11).
//!
//! The statuses and lines are the command's choice among what W2 allows
//! (section 6.3), copied from the record's measured rows (E66, `/dev` in
//! place); a conformance test does not copy them. None is at a limit where
//! the status changes with standard error's state (issue #102): at a limit
//! of four, the row with standard error closed gives 1 as well.

mod common;

use common::{Run, Scratch, command_under_test, forking};
use std::fs::{File, OpenOptions};
use std::os::unix::fs::OpenOptionsExt;
use std::path::Path;
use std::process::{Command, Stdio};

/// `O_PATH` on Linux x86-64, as the `libc` crate gives it.
const O_PATH: i32 = 0o1000_0000;

/// What `check /dev/stdin` reports when standard input is `/dev/null`.
const EMPTY_SOURCE: &str = "/dev/stdin:1:1: error[missing-main]: no main function";

/// The root directory, opened only as a path.
fn root_as_a_path() -> File {
    OpenOptions::new()
        .read(true)
        .custom_flags(O_PATH)
        .open("/")
        .expect("the root directory opens with O_PATH")
}

/// Requires that `/dev/null` opens for reading and writing here: without
/// it these tests would test the other branch of the start.
fn require_dev_null() {
    let opened = OpenOptions::new().read(true).write(true).open("/dev/null");
    assert!(
        opened.is_ok(),
        "these tests need /dev/null to open for reading and writing: {opened:?}"
    );
}

/// Runs `script`, then `vertex` with `arguments`, in a shell in
/// `directory`, with these descriptors 0 and 1 and standard error piped.
fn run(directory: &Path, script: &str, input: Stdio, output: Stdio, arguments: &str) -> Run {
    require_dev_null();
    let child = forking(|| {
        Command::new("/bin/sh")
            .arg("-c")
            .arg(format!("{script} exec \"$VERTEX\" {arguments}"))
            .env("VERTEX", command_under_test())
            .current_dir(directory)
            .stdin(input)
            .stdout(output)
            .stderr(Stdio::piped())
            .spawn()
    });
    let output = child
        .expect("the shell starts")
        .wait_with_output()
        .expect("the shell is waited for");
    Run::of(output)
}

#[test]
fn standard_input_closed_is_read_as_an_empty_source() {
    let scratch = Scratch::new();

    let run = run(
        scratch.path(),
        "exec 0<&-;",
        Stdio::null(),
        Stdio::piped(),
        "check /dev/stdin",
    );

    run.assert_status(1, "check /dev/stdin, standard input closed");
    assert_eq!(run.lines(), [EMPTY_SOURCE]);
}

#[test]
fn standard_input_closed_at_a_limit_of_four_is_read_as_an_empty_source() {
    let scratch = Scratch::new();

    let run = run(
        scratch.path(),
        "exec 0<&-; ulimit -n 4;",
        Stdio::null(),
        Stdio::piped(),
        "check /dev/stdin",
    );

    run.assert_status(1, "check /dev/stdin, standard input closed, limit 4");
    assert_eq!(run.lines(), [EMPTY_SOURCE]);
}

#[test]
fn standard_output_closed_takes_the_usage_with_status_0() {
    let scratch = Scratch::new();

    let run = run(
        scratch.path(),
        "exec 1>&-;",
        Stdio::null(),
        Stdio::null(),
        "--help",
    );

    run.assert_success("--help, standard output closed");
}

#[test]
fn standard_input_open_as_a_path_is_read_as_what_it_names() {
    let scratch = Scratch::new();

    let run = run(
        scratch.path(),
        "",
        Stdio::from(root_as_a_path()),
        Stdio::piped(),
        "check /dev/stdin",
    );

    run.assert_status(2, "check /dev/stdin, standard input the root as a path");
    assert_eq!(
        run.lines(),
        ["vertex: /dev/stdin: cannot read the source: Is a directory (os error 21)"]
    );
}

#[test]
fn standard_output_open_as_a_path_refuses_the_usage() {
    let scratch = Scratch::new();

    let run = run(
        scratch.path(),
        "",
        Stdio::null(),
        Stdio::from(root_as_a_path()),
        "--help",
    );

    run.assert_status(2, "--help, standard output the root as a path");
    assert_eq!(
        run.lines(),
        ["vertex: cannot write the usage: Bad file descriptor (os error 9)"]
    );
}
