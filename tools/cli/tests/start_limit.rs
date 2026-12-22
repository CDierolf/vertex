//! The start of the command at a limit of three open files, with standard
//! input closed and standard output the root directory open only as a path
//! (ADR-0012 W4, "Regression tests"; issue #79). The Rust runtime puts
//! `/dev/null` on descriptor 0 and has no number left for descriptor 1, and
//! before W4 the command was ended by SIGABRT before `main`. With the start,
//! each gets a placeholder of the command's own, and the command reports
//! the limit with status 2.
//!
//! Standard input is closed and the limit set in the innermost shell, which
//! then replaces itself with the command, so that nothing in between fills
//! the descriptor (ADR-0012, E11). The root directory is opened with
//! `O_PATH` by safe code here and given as standard output.
//!
//! The statuses and lines are the command's choice among what W2 allows
//! (section 6.3), written from the record's measured rows before the start
//! was in the command; they are not a requirement of the specification, and
//! a conformance test does not copy them. They fail too if the linker drops
//! the start.

mod common;

use common::{RETURNS_7, Run, Scratch, command_under_test, forking};
use std::fs::OpenOptions;
use std::os::unix::fs::OpenOptionsExt;
use std::path::Path;
use std::process::{Command, Stdio};

/// `O_PATH` on Linux x86-64, as the `libc` crate gives it.
const O_PATH: i32 = 0o1000_0000;

/// The root directory, opened only as a path.
fn root_as_a_path() -> std::fs::File {
    OpenOptions::new()
        .read(true)
        .custom_flags(O_PATH)
        .open("/")
        .expect("the root directory opens with O_PATH")
}

/// Runs `vertex` with `arguments` in `directory`: standard output the root
/// directory open only as a path, and, in the shell, standard input closed
/// and then a limit of three open files.
fn at_the_limit(directory: &Path, arguments: &str) -> Run {
    let child = forking(|| {
        Command::new("/bin/sh")
            .arg("-c")
            .arg(format!(
                "exec 0<&-; ulimit -n 3; exec \"$VERTEX\" {arguments}"
            ))
            .env("VERTEX", command_under_test())
            .current_dir(directory)
            .stdin(Stdio::null())
            .stdout(Stdio::from(root_as_a_path()))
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
fn a_source_at_the_limit_is_reported_and_the_command_is_not_aborted() {
    let scratch = Scratch::new();
    scratch.write("ok.vtx", RETURNS_7);

    let run = at_the_limit(scratch.path(), "check ok.vtx");

    run.assert_status(2, "check ok.vtx");
    assert_eq!(
        run.lines(),
        ["vertex: ok.vtx: cannot read the source: Too many open files (os error 24)"]
    );
}

#[test]
fn the_usage_at_the_limit_is_reported_and_the_command_is_not_aborted() {
    let scratch = Scratch::new();

    let run = at_the_limit(scratch.path(), "--help");

    run.assert_status(2, "--help");
    assert_eq!(
        run.lines(),
        ["vertex: cannot write the usage: Invalid argument (os error 22)"]
    );
}
