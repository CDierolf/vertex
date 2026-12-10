//! `build` does not replace the source (specification section 6.1, C8 of
//! ADR-0010). If, when it looks just before the rename, the output path
//! names the file the source was read from, the same device and inode after
//! symbolic links are followed, the command exits with status 2 after the
//! four phases, and the source is as it was. That includes a hard link and a
//! symbolic link to the source, which C9 alone would replace. A source the
//! phases reject still gives status 1 (O7), and nothing is touched.
//!
//! In every refusal the line is that of an output that cannot be written,
//! and no temporary file is left behind (O2).

mod common;

use common::{INVALID_TOKEN, Kept, RETURNS_7, Scratch, execute, run_in, shell_in};
use std::fs;

/// A directory with the valid source `same.vtx` and a directory `sub`.
fn with_source() -> Scratch {
    let scratch = Scratch::new();
    scratch.write("same.vtx", RETURNS_7);
    scratch.directory("sub");
    scratch
}

/// Builds `same.vtx` to `output` and requires status 2, the line of an
/// output that cannot be written, and the entries `kept` as they were.
fn assert_refused(scratch: &Scratch, output: &str, kept: &[&str]) {
    let before = Kept::of(scratch, kept);

    let run = run_in(scratch.path(), ["build", "same.vtx", "-o", output]);

    run.assert_unwritable(output, output);
    before.assert_unchanged(scratch, output);
}

#[test]
fn an_output_that_names_the_source_in_any_spelling_is_refused() {
    let scratch = with_source();
    let absolute = scratch.join("same.vtx");
    let absolute = absolute.to_str().expect("a scratch path in UTF-8");
    for output in [
        "same.vtx",
        "./same.vtx",
        ".//same.vtx",
        "sub/../same.vtx",
        absolute,
    ] {
        assert_refused(&scratch, output, &["same.vtx"]);
    }
}

#[test]
fn a_hard_link_to_the_source_is_refused() {
    let scratch = with_source();
    fs::hard_link(scratch.join("same.vtx"), scratch.join("hard.out")).expect("a hard link");

    assert_refused(&scratch, "hard.out", &["same.vtx", "hard.out"]);
}

#[test]
fn a_symbolic_link_to_the_source_is_refused_though_c9_would_replace_it() {
    let scratch = with_source();
    scratch.link("sym.out", "same.vtx");
    scratch.link("far.out", scratch.join("same.vtx"));
    scratch.link("sub/up.out", "../same.vtx");
    scratch.link("chain.out", "sym.out");

    for output in ["sym.out", "far.out", "sub/up.out", "chain.out"] {
        assert_refused(&scratch, output, &["same.vtx", output]);
    }
}

#[test]
fn an_output_that_a_source_link_leads_to_is_refused() {
    let scratch = with_source();
    scratch.link("src.vtx", "same.vtx");
    let before = Kept::of(&scratch, &["same.vtx", "src.vtx"]);

    let run = run_in(scratch.path(), ["build", "src.vtx", "-o", "same.vtx"]);

    run.assert_unwritable("same.vtx", "src.vtx -> same.vtx");
    before.assert_unchanged(&scratch, "src.vtx -> same.vtx");
}

#[test]
fn a_source_read_through_dev_stdin_from_the_output_is_refused() {
    // The file the source was read from is the one standard input is open
    // on, whatever name it was read through.
    let scratch = with_source();
    let before = Kept::of(&scratch, &["same.vtx"]);

    let run = shell_in(
        scratch.path(),
        "exec \"$VERTEX\" build /dev/stdin -o same.vtx <same.vtx",
    );

    run.assert_unwritable("same.vtx", "/dev/stdin from same.vtx");
    before.assert_unchanged(&scratch, "/dev/stdin from same.vtx");
}

#[test]
fn a_pipe_that_is_both_source_and_output_is_refused_as_the_source() {
    // The source is read from a pipe through `/dev/stdin`, and the output
    // is a link to that pipe (`/proc/self/fd/0`, which is what `/dev/stdin`
    // is on Linux). It is the source (C8) and not a regular file (C9): the
    // reason given is the source's. The wording is not normative (C5), so
    // only that the reason speaks of the source is checked.
    let scratch = with_source();
    scratch.link("in.link", "/proc/self/fd/0");
    let before = Kept::of(&scratch, &["same.vtx", "in.link"]);

    let run = shell_in(
        scratch.path(),
        "cat same.vtx | exec \"$VERTEX\" build /dev/stdin -o in.link",
    );

    run.assert_unwritable("in.link", "a pipe as source and output");
    let line = &run.lines()[0];
    let reason = line
        .strip_prefix("vertex: in.link: cannot write the output: ")
        .unwrap_or_else(|| panic!("{line:?}"));
    assert!(reason.contains("source"), "{line:?}");
    before.assert_unchanged(&scratch, "a pipe as source and output");
}

#[test]
fn a_source_read_from_a_pipe_still_builds() {
    let scratch = with_source();

    let run = shell_in(
        scratch.path(),
        "\"$VERTEX\" build /dev/stdin -o out <same.vtx && \
         cat same.vtx | \"$VERTEX\" build /dev/stdin -o piped",
    );

    run.assert_success("/dev/stdin from a file, then from a pipe");
    assert_eq!(execute(&scratch.join("out")), Some(7));
    assert_eq!(execute(&scratch.join("piped")), Some(7));
}

#[test]
fn a_rejected_source_is_status_1_whatever_the_output_names() {
    // O7: until the phases pass, nothing is said about the output path.
    let scratch = Scratch::new();
    scratch.write("bad.vtx", INVALID_TOKEN);
    fs::hard_link(scratch.join("bad.vtx"), scratch.join("hard.out")).expect("a hard link");
    scratch.link("sym.out", "bad.vtx");
    for output in ["bad.vtx", "./bad.vtx", "hard.out", "sym.out"] {
        let before = Kept::of(&scratch, &["bad.vtx", "hard.out", "sym.out"]);

        let run = run_in(scratch.path(), ["build", "bad.vtx", "-o", output]);

        run.assert_rejected("bad.vtx", (2, 14), "invalid-token", output);
        before.assert_unchanged(&scratch, output);
    }
}
