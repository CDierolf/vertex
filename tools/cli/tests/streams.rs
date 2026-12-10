//! Standard error that is closed, a pipe whose reader has gone, or a pipe
//! that is full: writing a diagnostic never panics and never changes the
//! exit status (section 6.3).

mod common;

use common::{INVALID_TOKEN, RETURNS_7, Scratch, shell_in, wait_at_most};
use std::io::Read;
use std::process::Stdio;
use std::time::Duration;

#[test]
fn a_closed_standard_error_does_not_change_any_status() {
    let scratch = Scratch::new();
    scratch.write("ok.vtx", RETURNS_7);
    scratch.write("bad.vtx", INVALID_TOKEN);
    let cases = [
        ("check ok.vtx", 0),
        ("check bad.vtx", 1),
        ("build bad.vtx -o out", 1),
        ("check missing.vtx", 2),
        ("check", 2),
        ("build ok.vtx -o missing/out", 2),
        ("build ok.vtx -o out", 0),
    ];
    for (arguments, status) in cases {
        let run = shell_in(
            scratch.path(),
            &format!("exec 2>&-; exec \"$VERTEX\" {arguments}"),
        );

        run.assert_status(status, arguments);
    }
    assert_eq!(common::execute(&scratch.join("out")), Some(7));
}

/// Starts `vertex` with standard error a pipe whose reading end is closed
/// before anything can be written to it, and gives its status.
fn status_with_the_reader_gone(directory: &std::path::Path, arguments: &[&str]) -> Option<i32> {
    let stderr = common::reader_gone();
    let mut child = common::forking(|| {
        common::vertex()
            .args(arguments)
            .current_dir(directory)
            .stdout(Stdio::null())
            .stderr(stderr)
            .spawn()
    })
    .expect("vertex starts");
    wait_at_most(&mut child, Duration::from_secs(60), "the reader gone")
}

#[test]
fn a_reader_of_standard_error_that_has_gone_does_not_change_any_status() {
    let scratch = Scratch::new();
    scratch.write("ok.vtx", RETURNS_7);
    scratch.write("bad.vtx", INVALID_TOKEN);
    scratch.write("many.vtx", "@\n".repeat(50_000));
    let cases: [(&[&str], i32); 5] = [
        (&["check", "bad.vtx"], 1),
        (&["check", "many.vtx"], 1),
        (&["build", "many.vtx", "-o", "out"], 1),
        (&["check", "missing.vtx"], 2),
        (&["build", "ok.vtx", "-o", "out"], 0),
    ];
    for (arguments, status) in cases {
        let found = status_with_the_reader_gone(scratch.path(), arguments);

        assert_eq!(found, Some(status), "{arguments:?}");
    }
}

/// The unknown name of line `n + 2` of [`long_names`]: 1,000 bytes.
fn long_name(n: usize) -> String {
    format!("n{n:03}{}", "x".repeat(996))
}

/// A program of `count` unknown names of 1,000 bytes, each at column 16 of
/// lines 2 and on.
fn long_names(count: usize) -> String {
    let lines: String = (0..count)
        .map(|n| format!("    let v{n:03} = {}\n", long_name(n)))
        .collect();
    format!("fn main() -> i64 {{\n{lines}    return 0\n}}\n")
}

#[test]
fn a_full_pipe_holds_the_command_back_and_loses_nothing() {
    // The command writes at most 100 headers (ADR-0010, C6). Each of these
    // quotes its 1,000-byte name, so the 100 make about 105 KB, more than a
    // pipe holds (64 KiB). The reader starts late, so the command waits on
    // a full pipe first.
    let scratch = Scratch::new();
    scratch.write("names.vtx", long_names(200));
    let mut child = common::forking(|| {
        common::vertex()
            .args(["check", "names.vtx"])
            .current_dir(scratch.path())
            .stdout(Stdio::null())
            .stderr(Stdio::piped())
            .spawn()
    })
    .expect("vertex starts");
    std::thread::sleep(Duration::from_millis(300));
    assert!(
        child.try_wait().expect("try_wait").is_none(),
        "it did not wait for the reader"
    );
    let mut stderr = String::new();
    child
        .stderr
        .take()
        .expect("a pipe")
        .read_to_string(&mut stderr)
        .expect("UTF-8 on standard error");

    let status = wait_at_most(&mut child, Duration::from_secs(60), "a full pipe");

    assert_eq!(status, Some(1));
    let lines: Vec<&str> = stderr.lines().collect();
    assert_eq!(lines.len(), 101);
    assert!(stderr.len() > 100_000, "{} bytes", stderr.len());
    for (index, line) in lines[..100].iter().enumerate() {
        let expected = format!("names.vtx:{}:16: error[unknown-name]: ", index + 2);
        assert!(
            line.starts_with(&expected),
            "{line:?}, expected {expected:?}"
        );
        assert!(line.contains(&long_name(index)), "line {}", index + 2);
    }
    // The present wording of the closing line, not a requirement.
    assert_eq!(lines[100], "vertex: 100 more errors not shown");
}
