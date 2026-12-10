//! `vertex --help` and `vertex -h` (specification section 6.1, C2 of
//! ADR-0010): each as the only argument, a usage that shows the two forms
//! on standard output and status 0, or status 2 if the usage cannot be
//! written. Neither creates a file. Every other spelling and place of them
//! stays a usage error (`usage.rs`).
//!
//! With standard output closed when the command starts, section 6.1 allows
//! status 0 or 2, so nothing here tests that case. Nothing on standard error
//! when the usage is written is this command's choice, not the
//! specification's; it is pinned here as the present behaviour.

mod common;

use common::{RETURNS_7, Run, Scratch, USAGE_BUILD, USAGE_CHECK, USAGE_OR_IO, run_in, shell_in};
use std::fs;
use std::process::Stdio;

/// The two spellings of section 6.1.
const FLAGS: [&str; 2] = ["--help", "-h"];

/// The usage as this command writes it today. Its wording is not
/// normative; what section 6.1 requires is that it shows the two forms.
const PRESENT_USAGE: &str =
    "usage: vertex build <source> -o <output>\n       vertex check <source>\n";

/// Requires that `text` shows each form of section 6.1 on a line of its
/// own, in the present wording.
fn assert_usage_text(text: &[u8], what: &str) {
    let text = String::from_utf8(text.to_vec()).expect("the usage is UTF-8");
    let lines: Vec<&str> = text.lines().collect();
    for form in [USAGE_BUILD, USAGE_CHECK] {
        assert!(
            lines.iter().any(|line| line.trim_start().ends_with(form)),
            "{what}: no line shows {form:?} in {text:?}"
        );
    }
    assert_eq!(text, PRESENT_USAGE, "{what}: the present wording");
}

/// Requires status 0, the usage on standard output and nothing on
/// standard error.
fn assert_help(run: &Run, what: &str) {
    assert_eq!(
        (run.status, run.signal),
        (Some(0), None),
        "{what}: {run:?}\nstandard error: {}",
        String::from_utf8_lossy(&run.stderr)
    );
    assert!(run.stderr.is_empty(), "{what}: {:?}", run.lines());
    assert_usage_text(&run.stdout, what);
}

/// Requires status 2, nothing on standard output, and one line on standard
/// error that says the usage could not be written. It is not a usage error:
/// the command line was right. The words are the present wording.
fn assert_unwritten(run: &Run, what: &str) {
    run.assert_status(USAGE_OR_IO, what);
    let lines = run.lines();
    assert_eq!(lines.len(), 1, "{what}: {lines:?}");
    assert!(
        lines[0].starts_with("vertex: cannot write the usage: "),
        "{what}: {lines:?}"
    );
}

#[test]
fn help_and_h_alone_write_the_usage_to_standard_output_with_status_0() {
    let scratch = Scratch::new();
    scratch.write("ok.vtx", RETURNS_7);
    let before = scratch.listing();
    for flag in FLAGS {
        let run = run_in(scratch.path(), [flag]);

        assert_help(&run, flag);
        // Neither creates a file (section 6.1).
        assert_eq!(scratch.listing(), before, "{flag} changed the directory");
    }
}

#[test]
fn the_usage_goes_to_a_regular_file_that_is_standard_output() {
    for flag in FLAGS {
        let scratch = Scratch::new();

        let run = shell_in(
            scratch.path(),
            &format!("exec \"$VERTEX\" {flag} >usage.txt"),
        );

        run.assert_success(flag);
        assert_usage_text(
            &fs::read(scratch.join("usage.txt")).expect("usage.txt"),
            flag,
        );
        assert_eq!(scratch.listing(), [("usage.txt".into(), 'f')], "{flag}");
    }
}

/// `vertex <flag>` with `stdout` as its standard output, nothing on
/// standard input, and standard error kept.
fn help_writing_to(flag: &str, stdout: Stdio) -> Run {
    let output = common::forking(|| {
        common::vertex()
            .arg(flag)
            .stdin(Stdio::null())
            .stdout(stdout)
            .stderr(Stdio::piped())
            .spawn()
    })
    .expect("vertex starts")
    .wait_with_output()
    .expect("vertex is waited for");
    Run::of(output)
}

#[test]
fn a_usage_that_cannot_be_written_to_a_pipe_whose_reader_has_gone_is_status_2() {
    // The reading end is closed before the child can write the usage, so
    // the write fails with EPIPE (the command ignores SIGPIPE).
    for flag in FLAGS {
        let run = help_writing_to(flag, common::reader_gone().into());

        assert_unwritten(&run, &format!("{flag}, the reader gone"));
    }
}

#[test]
fn a_usage_that_cannot_be_written_to_a_standard_output_open_only_for_reading_is_status_2() {
    // Standard output is open, so it is not "closed when the compiler
    // starts", the one case where section 6.1 allows 0 or 2. But it is open
    // for reading only, so every write to it fails with EBADF and the usage
    // cannot be written: status 2. First a regular file of the scratch
    // directory, opened for reading by this test and then by the shell
    // (`1<`, as the reviewer of pull request #53 probed it), then the
    // reading end of a pipe. The file is left as it was.
    for flag in FLAGS {
        let scratch = Scratch::new();
        let path = scratch.write("read-only.txt", "x\n");
        let file = fs::File::open(&path).expect("opened for reading");

        let run = help_writing_to(flag, file.into());

        assert_unwritten(&run, &format!("{flag}, a file open for reading"));
        assert_eq!(fs::read(&path).expect("read-only.txt"), b"x\n", "{flag}");
        assert_eq!(scratch.listing(), [("read-only.txt".into(), 'f')], "{flag}");

        let run = shell_in(
            scratch.path(),
            &format!("exec \"$VERTEX\" {flag} 1<read-only.txt"),
        );

        assert_unwritten(&run, &format!("{flag} 1<read-only.txt"));
        assert_eq!(fs::read(&path).expect("read-only.txt"), b"x\n", "{flag}");
        assert_eq!(scratch.listing(), [("read-only.txt".into(), 'f')], "{flag}");

        let (reader, writer) = std::io::pipe().expect("a pipe");
        let run = help_writing_to(flag, reader.into());
        drop(writer);

        assert_unwritten(&run, &format!("{flag}, the reading end of a pipe"));
    }
}

#[test]
fn a_usage_that_cannot_be_written_to_a_file_is_status_2() {
    // In place of `>/dev/full`, which these tests do not name: a file size
    // limit of 0 makes the write fail with EFBIG once SIGXFSZ is ignored,
    // as `output.rs` does for the executable.
    for flag in FLAGS {
        let scratch = Scratch::new();

        let run = shell_in(
            scratch.path(),
            &format!("trap '' XFSZ; ulimit -f 0; exec \"$VERTEX\" {flag} >usage.txt"),
        );

        assert_unwritten(&run, &format!("{flag}, a file that cannot grow"));
        assert_eq!(fs::read(scratch.join("usage.txt")).expect("usage.txt"), b"");
        assert_eq!(scratch.listing(), [("usage.txt".into(), 'f')], "{flag}");
    }
}
