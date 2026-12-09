//! `vertex check <source>`: the four phases of section 6.2 and nothing
//! else. It never writes a file (O7).
//!
//! The positions are worked out by hand from sections 2, 3.1 and 6.2.

mod common;

use common::{INVALID_TOKEN, RETURNS_7, Scratch, permissions_are_enforced, run_in};
use std::ffi::OsStr;
use std::fs;
use std::os::unix::ffi::OsStrExt;
use std::os::unix::fs::{PermissionsExt, symlink};

/// Checks `source` as `a.vtx` in a fresh directory and requires that the
/// directory holds nothing new afterwards.
fn checked(source: &[u8]) -> common::Run {
    let scratch = Scratch::new();
    scratch.write("a.vtx", source);
    let before = scratch.listing();

    let run = run_in(scratch.path(), ["check", "a.vtx"]);

    assert_eq!(scratch.listing(), before, "check changed the directory");
    run
}

#[test]
fn a_valid_program_is_accepted_silently() {
    checked(RETURNS_7.as_bytes()).assert_success("a valid program");
}

#[test]
fn the_factorial_example_is_accepted() {
    let scratch = Scratch::new();
    let example = common::factorial_example();

    run_in(scratch.path(), [OsStr::new("check"), example.as_os_str()])
        .assert_success("examples/factorial.vtx");

    assert!(scratch.listing().is_empty());
}

#[test]
fn each_phase_reports_its_kind_at_its_position() {
    let cases: [(&[u8], (usize, usize), &str); 9] = [
        // Decoding: the first byte where the source stops being UTF-8.
        (
            b"fn main() -> i64 {\n    return 0\xff\n}\n",
            (2, 13),
            "invalid-token",
        ),
        // Lexing.
        (INVALID_TOKEN.as_bytes(), (2, 14), "invalid-token"),
        (
            b"fn main() -> i64 {\n    return 9223372036854775808\n}\n",
            (2, 12),
            "integer-out-of-range",
        ),
        // Parsing: a line that ends in `return` goes on, and `}` is where
        // an expression was required.
        (b"fn main() -> i64 {\n    return\n}\n", (3, 1), "syntax"),
        // Checking.
        (
            b"fn main() -> i64 {\n    return x\n}\n",
            (2, 12),
            "unknown-name",
        ),
        (
            b"fn main() -> i64 {\n    return true\n}\n",
            (2, 12),
            "type-mismatch",
        ),
        (
            b"fn f() -> i64 {\n    return 0\n}\n",
            (1, 1),
            "missing-main",
        ),
        (
            b"fn main(a: i64) -> i64 {\n    return a\n}\n",
            (1, 4),
            "main-signature",
        ),
        // An empty file has no `main`.
        (b"", (1, 1), "missing-main"),
    ];
    for (source, position, kind) in cases {
        let what = String::from_utf8_lossy(source).into_owned();

        checked(source).assert_rejected("a.vtx", position, kind, &what);
    }
}

#[test]
fn an_earlier_phase_is_reported_before_a_later_one() {
    // A syntax error on the first line and a stray `@` on the last: lexing
    // comes before parsing, so the `@` is reported, and nothing else.
    let run = checked(b"fn main( -> i64 {\n    return 0\n}\n@\n");

    run.assert_rejected("a.vtx", (4, 1), "invalid-token", "two phases");
    assert_eq!(run.lines().len(), 1, "{:?}", run.lines());
}

#[test]
fn several_errors_of_one_phase_are_reported_in_source_order() {
    let run = checked(b"fn main() -> i64 {\n    return 0 @ 1 @ 2\n}\n");

    run.assert_rejected("a.vtx", (2, 14), "invalid-token", "two invalid tokens");
    let lines = run.lines();
    assert!(lines.len() <= 2, "{lines:?}");
    if let Some(second) = lines.get(1) {
        assert!(
            second.starts_with("a.vtx:2:18: error[invalid-token]: "),
            "{lines:?}"
        );
    }
}

#[test]
fn a_header_is_one_line_however_the_source_is_written() {
    // An escape character outside a comment is an invalid token; whatever
    // the message quotes of it is escaped, so no raw control byte reaches
    // the terminal.
    let run = checked(b"fn main() -> i64 {\n    return 0 \x1b[2J\r1\n}\n");

    run.assert_rejected("a.vtx", (2, 14), "invalid-token", "an escape character");
    for byte in &run.stderr {
        assert!(
            *byte == b'\n' || (0x20..0x7f).contains(byte) || *byte >= 0x80,
            "{byte:#x}"
        );
    }
}

#[test]
fn a_missing_source_is_an_io_error() {
    let scratch = Scratch::new();

    let run = run_in(scratch.path(), ["check", "missing.vtx"]);

    run.assert_unreadable("missing.vtx", "a missing source");
    assert!(scratch.listing().is_empty());
}

#[test]
fn a_source_that_has_disappeared_behind_a_link_is_an_io_error() {
    let scratch = Scratch::new();
    symlink("gone.vtx", scratch.join("a.vtx")).expect("a dangling link");

    run_in(scratch.path(), ["check", "a.vtx"]).assert_unreadable("a.vtx", "a dangling link");
}

#[test]
fn a_directory_as_the_source_is_an_io_error() {
    let scratch = Scratch::new();
    scratch.directory("a.vtx");

    run_in(scratch.path(), ["check", "a.vtx"]).assert_unreadable("a.vtx", "a directory");
}

#[test]
fn an_unreadable_source_is_an_io_error() {
    let scratch = Scratch::new();
    if !permissions_are_enforced(&scratch) {
        return;
    }
    let source = scratch.write("a.vtx", RETURNS_7);
    fs::set_permissions(&source, fs::Permissions::from_mode(0o000)).expect("chmod");

    run_in(scratch.path(), ["check", "a.vtx"]).assert_unreadable("a.vtx", "mode 000");
}

#[test]
fn a_source_path_that_is_not_utf8_is_escaped_byte_by_byte() {
    let scratch = Scratch::new();
    let name = OsStr::from_bytes(b"caf\xe9-\xe2\x82.vtx");
    scratch.write(name, INVALID_TOKEN);

    let run = run_in(scratch.path(), [OsStr::new("check"), name]);

    run.assert_rejected(
        "caf\\x{e9}-\\x{e2}\\x{82}.vtx",
        (2, 14),
        "invalid-token",
        "bytes",
    );
}

#[test]
fn a_missing_source_path_that_is_not_utf8_is_escaped_in_the_io_error() {
    let scratch = Scratch::new();
    let name = OsStr::from_bytes(b"\xff\n\x1b.vtx");

    let run = run_in(scratch.path(), [OsStr::new("check"), name]);

    run.assert_unreadable("\\x{ff}\\u{a}\\u{1b}.vtx", "a missing path of odd bytes");
}

#[test]
fn a_source_path_with_a_line_feed_and_a_backslash_stays_on_one_line() {
    let scratch = Scratch::new();
    let name = "new\nline\\u{1b}\u{202e}.vtx";
    scratch.write(name, INVALID_TOKEN);

    let run = run_in(scratch.path(), ["check", name]);

    let written = "new\\u{a}line\\u{5c}u{1b}\\u{202e}.vtx";
    run.assert_rejected(written, (2, 14), "invalid-token", "odd characters");
    assert_eq!(run.lines().len(), 1);
}

#[test]
fn a_path_through_directories_is_written_as_given() {
    let scratch = Scratch::new();
    scratch.directory("sub");
    scratch.write("sub/a.vtx", INVALID_TOKEN);

    let run = run_in(scratch.path(), ["check", "./sub//a.vtx"]);

    run.assert_rejected("./sub//a.vtx", (2, 14), "invalid-token", "a relative path");
}
