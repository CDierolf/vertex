//! The source size limit of section 2.1 through the command (ADR-0009,
//! "Validation", the items for VTX-010).
//!
//! A source of 16,777,216 bytes is a program; one byte more is rejected by
//! both commands with the one diagnostic `source-too-large` at 1:1 and
//! status 1, whatever it contains, and the command decides on the first
//! 16,777,217 bytes without reading the rest. The sources are generated
//! here; none is committed.

mod common;

use common::{LIMIT, Scratch, execute, padded_valid, run_in, wait_at_most};
use std::fs::File;
use std::io::Write;
use std::process::Stdio;
use std::time::{Duration, Instant};

/// What a file of more than [`LIMIT`] bytes may begin with.
fn over_the_limit() -> Vec<(&'static str, Vec<u8>)> {
    let length = LIMIT + 1;
    let filled = |start: &[u8], fill: u8| {
        let mut bytes = start.to_vec();
        bytes.resize(length, fill);
        bytes
    };
    vec![
        ("a valid program", padded_valid(length)),
        (
            "an invalid token first",
            filled(b"@fn main() -> i64 { return 0 }\n//", b'x'),
        ),
        ("invalid UTF-8 at the first byte", filled(b"\xff", b'x')),
        ("a byte-order mark", filled(b"\xef\xbb\xbf", b' ')),
        ("comments only", filled(b"//", b'/')),
    ]
}

/// Requires the one diagnostic `source-too-large` at 1:1.
fn assert_too_large(run: &common::Run, path: &str, what: &str) {
    run.assert_rejected(path, (1, 1), "source-too-large", what);
    assert_eq!(run.lines().len(), 1, "{what}: {:?}", run.lines());
}

#[test]
fn a_valid_source_of_exactly_the_limit_is_checked_and_built() {
    let scratch = Scratch::new();
    scratch.write("a.vtx", padded_valid(LIMIT));

    run_in(scratch.path(), ["check", "a.vtx"]).assert_success("check at the limit");
    run_in(scratch.path(), ["build", "a.vtx", "-o", "out"]).assert_success("build at the limit");

    assert_eq!(execute(&scratch.join("out")), Some(7));
}

#[test]
fn a_source_of_exactly_the_limit_is_judged_by_what_it_contains() {
    let scratch = Scratch::new();
    let mut invalid = b"@".to_vec();
    invalid.resize(LIMIT, b' ');
    scratch.write("a.vtx", invalid);

    for arguments in [&["check", "a.vtx"][..], &["build", "a.vtx", "-o", "out"]] {
        let run = run_in(scratch.path(), arguments);

        run.assert_rejected("a.vtx", (1, 1), "invalid-token", &format!("{arguments:?}"));
    }
    assert_eq!(scratch.listing(), [("a.vtx".into(), 'f')]);
}

#[test]
fn one_byte_more_than_the_limit_is_rejected_by_both_commands_whatever_it_contains() {
    for (what, source) in over_the_limit() {
        let scratch = Scratch::new();
        scratch.write("a.vtx", &source);
        drop(source);

        let checked = run_in(scratch.path(), ["check", "a.vtx"]);
        let built = run_in(scratch.path(), ["build", "a.vtx", "-o", "out"]);

        assert_too_large(&checked, "a.vtx", &format!("check, {what}"));
        assert_too_large(&built, "a.vtx", &format!("build, {what}"));
        assert_eq!(checked.stderr, built.stderr, "{what}");
        assert_eq!(scratch.listing(), [("a.vtx".into(), 'f')], "{what}");
    }
}

#[test]
fn a_sparse_file_far_beyond_the_limit_is_rejected_without_being_read_whole() {
    // One tebibyte of holes: no disk, and more than the memory limit of
    // the test run, so reading it whole could not succeed.
    let scratch = Scratch::new();
    let file = File::create(scratch.join("huge.vtx")).expect("a file");
    file.set_len(1 << 40).expect("a sparse file of 1 TiB");
    drop(file);
    let started = Instant::now();

    let checked = run_in(scratch.path(), ["check", "huge.vtx"]);
    let built = run_in(scratch.path(), ["build", "huge.vtx", "-o", "out"]);

    assert_too_large(&checked, "huge.vtx", "check");
    assert_too_large(&built, "huge.vtx", "build");
    assert!(
        started.elapsed() < Duration::from_secs(120),
        "{:?}",
        started.elapsed()
    );
    assert_eq!(scratch.listing(), [("huge.vtx".into(), 'f')]);
}

#[test]
fn a_source_that_never_ends_is_rejected_after_one_byte_more_than_the_limit() {
    // Standard input is a pipe that this side fills for as long as anybody
    // reads it. The command must stop reading after LIMIT + 1 bytes: if it
    // waited for the end of the file it would never finish.
    let scratch = Scratch::new();
    let mut child = common::forking(|| {
        common::vertex()
            .args(["check", "/dev/stdin"])
            .current_dir(scratch.path())
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
    })
    .expect("vertex starts");
    let mut input = child.stdin.take().expect("a pipe");
    let writer = std::thread::spawn(move || {
        let chunk = vec![b' '; 1 << 16];
        let mut written = 0_usize;
        while input.write_all(&chunk).is_ok() {
            written += chunk.len();
        }
        written
    });

    let status = wait_at_most(&mut child, Duration::from_secs(120), "an endless source");

    let written = writer
        .join()
        .expect("the writer ends when the reader has gone");
    let output = child.wait_with_output().expect("the output");
    assert_eq!(
        status,
        Some(1),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let stderr = String::from_utf8(output.stderr).expect("UTF-8");
    assert!(
        stderr.starts_with("/dev/stdin:1:1: error[source-too-large]: "),
        "{stderr}"
    );
    assert_eq!(stderr.lines().count(), 1, "{stderr}");
    assert!(written > LIMIT, "only {written} bytes were written");
}

#[test]
fn a_source_over_the_limit_with_an_unwritable_output_is_rejected_with_status_1() {
    let scratch = Scratch::new();
    scratch.write("a.vtx", padded_valid(LIMIT + 1));

    let built = run_in(scratch.path(), ["build", "a.vtx", "-o", "missing/out"]);
    let checked = run_in(scratch.path(), ["check", "a.vtx"]);

    assert_too_large(&built, "a.vtx", "build with an unwritable output");
    assert_eq!(built.stderr, checked.stderr);
    assert_eq!(scratch.listing(), [("a.vtx".into(), 'f')]);
}

/// The densest line of ADR-0009's table: `x=x/1/1…` with 126 divisions.
fn densest_source_at_the_limit() -> Vec<u8> {
    let line = format!("x=x{}\n", "/1".repeat(126));
    let start = "fn main()->i64{let mut x=1\n";
    let end = "return x}\n//";
    let lines = (LIMIT - start.len() - end.len()) / line.len();
    let mut text = format!("{start}{}{end}", line.repeat(lines)).into_bytes();
    text.resize(LIMIT, b'x');
    text
}

/// ADR-0009: "A build at the limit of the line `x=x/1/1…`, which needs
/// about 6 GiB: ignored by default, with its measured cost recorded. It
/// builds and does not run the program." Run it optimised and with room:
///
/// ```text
/// VERTEX_MEMORY_KB=9000000 orchestration/capped cargo test --release \
///     -p vertex-cli --test limit -- --ignored --nocapture
/// ```
#[test]
#[ignore = "needs about 6 GiB and an optimised build; see the handoff of VTX-010"]
fn the_densest_line_builds_at_the_limit() {
    let scratch = Scratch::new();
    let source = densest_source_at_the_limit();
    assert_eq!(source.len(), LIMIT);
    scratch.write("dense.vtx", &source);
    drop(source);
    let started = Instant::now();

    let run = run_in(scratch.path(), ["build", "dense.vtx", "-o", "dense"]);

    let elapsed = started.elapsed();
    run.assert_success("the densest line at the limit");
    let size = std::fs::metadata(scratch.join("dense"))
        .expect("the output")
        .len();
    println!(
        "densest line at the limit: {LIMIT} source bytes, {size} bytes of executable, {elapsed:.2?}"
    );
}
