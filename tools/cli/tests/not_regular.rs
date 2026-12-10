//! An existing output that is not a regular file (specification section
//! 6.1, C9 of ADR-0010). `build` does not replace an output that, when it
//! looks just before the rename, is neither a regular file nor a symbolic
//! link (a directory, a FIFO, a socket, a device), or is a symbolic link
//! that, followed, leads to one of those: status 2 after the four phases,
//! and the output path names what it named before. A symbolic link that
//! leads to a regular file, to nothing, or to a target that cannot be
//! examined is replaced: the link itself, not what it names. A source the
//! phases reject still gives status 1 (O7).
//!
//! In every refusal the line is that of an output that cannot be written,
//! and no temporary file is left behind (O2). The only path under `/dev`
//! these tests name is `/dev/null`, and only as the target of a link in
//! their own directory: the command replaces at most that link.

mod common;

use common::{
    INVALID_TOKEN, Kept, RETURNS_7, Run, Scratch, execute, permissions_are_enforced, shell_in,
    wait_at_most,
};
use std::fs;
use std::os::unix::fs::{MetadataExt, PermissionsExt};
use std::path::Path;
use std::process::Stdio;
use std::time::Duration;

/// How long one build here may take. A command that opened a FIFO with no
/// reader would wait for one for ever; under this limit it is killed and
/// the test fails, and its scratch directory is still removed.
const LIMIT: Duration = Duration::from_secs(10);

/// A directory with the valid source `ok.vtx`.
fn with_source() -> Scratch {
    let scratch = Scratch::new();
    scratch.write("ok.vtx", RETURNS_7);
    scratch
}

/// `vertex build <source> -o out` in `scratch`, with nothing on standard
/// input and both standard streams kept, killed and failed after [`LIMIT`].
fn build_to_out(scratch: &Scratch, source: &str, what: &str) -> Run {
    let mut child = common::forking(|| {
        common::vertex()
            .args(["build", source, "-o", "out"])
            .current_dir(scratch.path())
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
    })
    .expect("vertex starts");
    wait_at_most(&mut child, LIMIT, what);
    Run::of(child.wait_with_output().expect("vertex is waited for"))
}

/// Builds `ok.vtx` to `out` and requires status 2, the line of an output
/// that cannot be written, and the entries `kept` as they were.
fn assert_refused(scratch: &Scratch, kept: &[&str], what: &str) {
    let before = Kept::of(scratch, kept);

    let run = build_to_out(scratch, "ok.vtx", what);

    run.assert_unwritable("out", what);
    before.assert_unchanged(scratch, what);
}

/// Builds `ok.vtx` to `out` and requires success, `out` now a regular file
/// holding the executable, and the directory as `expected`.
fn assert_replaced(scratch: &Scratch, expected: &[(&str, char)], what: &str) {
    let run = build_to_out(scratch, "ok.vtx", what);

    run.assert_success(what);
    let out = fs::symlink_metadata(scratch.join("out")).expect("out");
    assert!(out.file_type().is_file(), "{what}: {out:?}");
    assert_eq!(execute(&scratch.join("out")), Some(7), "{what}");
    let expected: Vec<_> = expected
        .iter()
        .map(|(name, letter)| ((*name).into(), *letter))
        .collect();
    assert_eq!(scratch.listing(), expected, "{what}");
}

/// The device and inode of `path`, a link not followed.
fn identity(path: &Path) -> (u64, u64) {
    let metadata = fs::symlink_metadata(path).expect("the entry");
    (metadata.dev(), metadata.ino())
}

#[test]
fn a_fifo_is_not_replaced() {
    let scratch = with_source();
    scratch.fifo("out");

    assert_refused(&scratch, &["out"], "a FIFO");
}

#[test]
fn a_socket_is_not_replaced() {
    let scratch = with_source();
    scratch.socket("out");

    assert_refused(&scratch, &["out"], "a socket");
}

#[test]
fn a_directory_is_not_replaced() {
    let scratch = with_source();
    scratch.directory("out");
    scratch.write("out/inside", b"kept");

    assert_refused(&scratch, &["out", "out/inside"], "a directory");
}

#[test]
fn a_link_to_a_fifo_a_socket_or_a_device_is_not_replaced() {
    type Setup = fn(&Scratch);
    let cases: [(&str, Setup, &[&str]); 4] = [
        (
            "out -> f, a FIFO",
            |s| drop((s.fifo("f"), s.link("out", "f"))),
            &["out", "f"],
        ),
        (
            "out -> s, a socket",
            |s| drop((s.socket("s"), s.link("out", "s"))),
            &["out", "s"],
        ),
        (
            "out -> /dev/null",
            |s| drop(s.link("out", "/dev/null")),
            &["out", "/dev/null"],
        ),
        (
            "out -> l2 -> f, a FIFO",
            |s| drop((s.fifo("f"), s.link("l2", "f"), s.link("out", "l2"))),
            &["out", "l2", "f"],
        ),
    ];
    for (what, setup, kept) in cases {
        let scratch = with_source();
        setup(&scratch);

        assert_refused(&scratch, kept, what);
    }
}

#[test]
fn a_link_to_a_directory_is_not_replaced() {
    let scratch = with_source();
    scratch.directory("d");
    scratch.write("d/inside", b"kept");
    scratch.link("out", "d");

    assert_refused(&scratch, &["out", "d", "d/inside"], "out -> d, a directory");
}

#[test]
fn a_link_to_standard_output_that_is_a_pipe_is_not_replaced() {
    // `/proc/self/fd/1` is what `/dev/stdout` is on Linux. Followed by the
    // command, it leads to the pipe `run_in` gives it as standard output.
    let scratch = with_source();
    scratch.link("out", "/proc/self/fd/1");

    assert_refused(&scratch, &["out"], "out -> /proc/self/fd/1, a pipe");
}

#[test]
fn a_link_to_a_regular_file_is_replaced_and_its_target_left_alone() {
    for (what, bytes) in [("a file", &b"the target"[..]), ("an empty file", b"")] {
        let scratch = with_source();
        let target = scratch.write("target", bytes);
        scratch.link("out", "target");
        let inode = identity(&target);

        let expected = [("ok.vtx", 'f'), ("out", 'f'), ("target", 'f')];
        assert_replaced(&scratch, &expected, what);

        assert_eq!(fs::read(&target).expect("target"), bytes, "{what}");
        assert_eq!(identity(&target), inode, "{what}");
    }
}

#[test]
fn a_dangling_link_is_replaced_and_nothing_is_made_where_it_pointed() {
    let scratch = with_source();
    scratch.link("out", "nowhere");

    assert_replaced(&scratch, &[("ok.vtx", 'f'), ("out", 'f')], "out -> nowhere");
}

#[test]
fn a_link_whose_target_cannot_be_examined_is_replaced() {
    // A loop (ELOOP) and a regular file on the way (ENOTDIR).
    let looped = with_source();
    looped.link("out", "out");
    assert_replaced(&looped, &[("ok.vtx", 'f'), ("out", 'f')], "out -> out");

    let through_a_file = with_source();
    through_a_file.link("out", "ok.vtx/x");
    assert_replaced(
        &through_a_file,
        &[("ok.vtx", 'f'), ("out", 'f')],
        "out -> ok.vtx/x",
    );
    let source = fs::read(through_a_file.join("ok.vtx")).expect("ok.vtx");
    assert_eq!(source, RETURNS_7.as_bytes());
}

#[test]
fn a_link_through_a_directory_that_may_not_be_searched_is_replaced() {
    // EACCES on the way to the target.
    let scratch = with_source();
    if !permissions_are_enforced(&scratch) {
        return;
    }
    let locked = scratch.directory("locked");
    let behind = scratch.write("locked/t", b"behind");
    scratch.link("out", "locked/t");
    fs::set_permissions(&locked, fs::Permissions::from_mode(0o000)).expect("chmod");

    // `locked` cannot be listed while its mode is 000: `?` says so.
    let expected = [
        ("locked", '?'),
        ("locked", 'd'),
        ("ok.vtx", 'f'),
        ("out", 'f'),
    ];
    assert_replaced(&scratch, &expected, "out -> locked/t");

    fs::set_permissions(&locked, fs::Permissions::from_mode(0o755)).expect("chmod");
    assert_eq!(fs::read(&behind).expect("locked/t"), b"behind");
}

#[test]
fn a_link_to_standard_output_that_is_a_regular_file_is_replaced() {
    // The case C9 leaves open in words: followed, the link leads to a
    // regular file, so it is replaced, and the file is not written.
    let scratch = with_source();
    scratch.link("out", "/proc/self/fd/1");

    let run = shell_in(
        scratch.path(),
        "exec \"$VERTEX\" build ok.vtx -o out >stdout.txt",
    );

    run.assert_success("out -> /proc/self/fd/1, a regular file");
    let out = fs::symlink_metadata(scratch.join("out")).expect("out");
    assert!(out.file_type().is_file(), "{out:?}");
    assert_eq!(
        fs::read(scratch.join("stdout.txt")).expect("stdout.txt"),
        b""
    );
}

#[test]
fn a_rejected_source_leaves_each_such_output_as_it_was() {
    type Setup = fn(&Scratch);
    let cases: [(&str, Setup); 6] = [
        ("a FIFO", |s| drop(s.fifo("out"))),
        ("a socket", |s| drop(s.socket("out"))),
        ("a directory", |s| drop(s.directory("out"))),
        ("a link to a directory", |s| {
            drop((s.directory("d"), s.link("out", "d")))
        }),
        ("a link to a FIFO", |s| {
            drop((s.fifo("f"), s.link("out", "f")))
        }),
        ("a link to /dev/null", |s| drop(s.link("out", "/dev/null"))),
    ];
    for (what, setup) in cases {
        let scratch = Scratch::new();
        scratch.write("bad.vtx", INVALID_TOKEN);
        setup(&scratch);
        let before = Kept::of(&scratch, &["out"]);

        let run = build_to_out(&scratch, "bad.vtx", what);

        run.assert_rejected("bad.vtx", (2, 14), "invalid-token", what);
        before.assert_unchanged(&scratch, what);
    }
}
