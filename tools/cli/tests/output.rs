//! An output that cannot be written: status 2 after the four phases have
//! passed, and never an error about the output before (O7). In every case
//! the output path names what it named before, and no temporary file is
//! left behind (O1, O2).

mod common;

use common::{INVALID_TOKEN, RETURNS_7, Scratch, permissions_are_enforced, run_in, shell_in};
use std::fs;
use std::os::unix::fs::PermissionsExt;

#[test]
fn an_output_in_a_missing_directory_is_an_io_error_for_a_valid_program() {
    let scratch = Scratch::new();
    scratch.write("a.vtx", RETURNS_7);

    let built = run_in(scratch.path(), ["build", "a.vtx", "-o", "missing/out"]);
    let checked = run_in(scratch.path(), ["check", "a.vtx"]);

    built.assert_unwritable("missing/out", "a missing directory");
    checked.assert_success("check of the same source");
    assert_eq!(scratch.listing(), [("a.vtx".into(), 'f')]);
}

#[test]
fn an_output_in_a_missing_directory_is_not_mentioned_for_a_rejected_program() {
    // ADR-0006, "Validation": status 1, and the same standard error as
    // check.
    let scratch = Scratch::new();
    scratch.write("bad.vtx", INVALID_TOKEN);

    let built = run_in(scratch.path(), ["build", "bad.vtx", "-o", "missing/out"]);
    let checked = run_in(scratch.path(), ["check", "bad.vtx"]);

    built.assert_rejected("bad.vtx", (2, 14), "invalid-token", "build");
    checked.assert_rejected("bad.vtx", (2, 14), "invalid-token", "check");
    assert_eq!(built.stderr, checked.stderr);
    assert_eq!(scratch.listing(), [("bad.vtx".into(), 'f')]);
}

#[test]
fn an_output_in_a_read_only_directory_is_an_io_error() {
    let scratch = Scratch::new();
    if !permissions_are_enforced(&scratch) {
        return;
    }
    scratch.write("a.vtx", RETURNS_7);
    let locked = scratch.directory("locked");
    fs::write(locked.join("out"), b"the old output").expect("an old output");
    fs::set_permissions(&locked, fs::Permissions::from_mode(0o555)).expect("chmod");
    let before = scratch.listing();

    let run = run_in(scratch.path(), ["build", "a.vtx", "-o", "locked/out"]);

    run.assert_unwritable("locked/out", "a read-only directory");
    assert_eq!(scratch.listing(), before);
    assert_eq!(
        fs::read(locked.join("out")).expect("out"),
        b"the old output"
    );
}

#[test]
fn an_output_path_that_is_a_directory_is_an_io_error() {
    let scratch = Scratch::new();
    scratch.write("a.vtx", RETURNS_7);
    scratch.directory("out");
    scratch.write("out/inside", b"kept");
    let before = scratch.listing();

    let run = run_in(scratch.path(), ["build", "a.vtx", "-o", "out"]);

    run.assert_unwritable("out", "a directory as the output");
    assert_eq!(scratch.listing(), before);
}

#[test]
fn an_output_path_that_names_no_file_is_an_io_error() {
    let scratch = Scratch::new();
    scratch.write("a.vtx", RETURNS_7);
    scratch.directory("sub");
    let before = scratch.listing();
    for output in ["", "sub/..", "sub/.", "."] {
        let run = run_in(scratch.path(), ["build", "a.vtx", "-o", output]);

        run.assert_status(2, &format!("-o {output:?}"));
        assert_eq!(run.lines().len(), 1, "{output:?}: {:?}", run.lines());
        assert_eq!(scratch.listing(), before, "-o {output:?}");
    }
}

#[test]
fn an_output_path_with_a_trailing_slash_is_not_created() {
    let scratch = Scratch::new();
    scratch.write("a.vtx", RETURNS_7);

    let run = run_in(scratch.path(), ["build", "a.vtx", "-o", "out/"]);

    run.assert_unwritable("out/", "a trailing slash");
    assert_eq!(scratch.listing(), [("a.vtx".into(), 'f')]);
}

#[test]
fn a_write_that_fails_leaves_the_old_output_and_no_temporary_file() {
    // A file size limit of 0 makes the write fail with EFBIG once SIGXFSZ
    // is ignored, which the shell's `trap` passes on to the command.
    let scratch = Scratch::new();
    scratch.write("a.vtx", RETURNS_7);
    scratch.write("out", b"the old output");
    let before = scratch.listing();

    let run = shell_in(
        scratch.path(),
        "trap '' XFSZ; ulimit -f 0; exec \"$VERTEX\" build a.vtx -o out",
    );

    run.assert_unwritable("out", "a write beyond the file size limit");
    assert_eq!(scratch.listing(), before);
    assert_eq!(
        fs::read(scratch.join("out")).expect("out"),
        b"the old output"
    );
}

#[test]
fn an_unwritable_output_is_reported_after_a_missing_source() {
    // Reading the source comes first: a missing source is the error
    // reported, whatever the output path is.
    let scratch = Scratch::new();

    let run = run_in(
        scratch.path(),
        ["build", "missing.vtx", "-o", "missing/out"],
    );

    run.assert_unreadable("missing.vtx", "a missing source and a missing directory");
    assert!(scratch.listing().is_empty());
}

#[test]
fn the_temporary_file_is_made_in_the_directory_of_the_output() {
    // `locked` may not be written; `locked/work` may. An output named
    // without a directory is in the current directory, and one named
    // `work/out` is in `work`: the temporary file must be made there, next
    // to the output, and nowhere else.
    let scratch = Scratch::new();
    if !permissions_are_enforced(&scratch) {
        return;
    }
    let locked = scratch.directory("locked");
    let work = scratch.directory("locked/work");
    fs::write(work.join("a.vtx"), RETURNS_7).expect("the source");
    fs::set_permissions(&locked, fs::Permissions::from_mode(0o555)).expect("chmod");

    let in_work = run_in(&work, ["build", "a.vtx", "-o", "out"]);
    let from_locked = run_in(&locked, ["build", "work/a.vtx", "-o", "work/other"]);

    in_work.assert_success("an output in the current directory");
    from_locked.assert_success("an output in a directory below the current one");
    assert_eq!(
        scratch.listing(),
        [
            ("locked".into(), 'd'),
            ("locked/work".into(), 'd'),
            ("locked/work/a.vtx".into(), 'f'),
            ("locked/work/other".into(), 'f'),
            ("locked/work/out".into(), 'f'),
        ]
    );
}
