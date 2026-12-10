//! An output path whose own entry cannot be examined (C18 of ADR-0010,
//! proposed, answer (a)). When following the output path fails for a
//! reason other than that nothing is there, and the entry itself cannot be
//! examined either, `build` does not replace it: status 2 after the four
//! phases, the line of an output that cannot be written, everything as it
//! was and no temporary file left. A source the phases reject still gives
//! status 1 (O7).
//!
//! The rename would fail on each of these outputs as well. That it is the
//! look that refuses shows in the reason, whose present wording, "it cannot
//! be examined", is not normative (C5).
//!
//! What C18 must not catch stays as before: an output path that names
//! nothing is created (`build.rs`), and a link whose target does not exist
//! or cannot be examined is replaced, as C9 says (`not_regular.rs`).

mod common;

use common::{INVALID_TOKEN, Kept, RETURNS_7, Scratch, run_in};

/// Outputs whose own entry cannot be examined, from a directory holding
/// the source `ok.vtx` and a regular file `file`: a regular file and the
/// source with a trailing slash (ENOTDIR), and a name longer than the file
/// system allows (ENAMETOOLONG).
fn unexaminable() -> [String; 3] {
    ["file/".into(), "ok.vtx/".into(), "o".repeat(300)]
}

/// A directory with the source `source` holding `text`, and `file`.
fn with(source: &str, text: &str) -> Scratch {
    let scratch = Scratch::new();
    scratch.write(source, text);
    scratch.write("file", b"kept");
    scratch
}

#[test]
fn an_output_whose_own_entry_cannot_be_examined_is_refused_by_the_look() {
    for output in unexaminable() {
        let what = &output[..output.len().min(12)];
        let scratch = with("ok.vtx", RETURNS_7);
        let before = Kept::of(&scratch, &["ok.vtx", "file"]);

        let run = run_in(scratch.path(), ["build", "ok.vtx", "-o", &output]);

        run.assert_unwritable(&output, what);
        let line = &run.lines()[0];
        assert!(line.contains("cannot be examined"), "{what}: {line:?}");
        before.assert_unchanged(&scratch, what);
    }
}

#[test]
fn a_rejected_source_is_status_1_whatever_such_an_output() {
    for output in unexaminable() {
        let what = &output[..output.len().min(12)];
        let scratch = with("bad.vtx", INVALID_TOKEN);
        let before = Kept::of(&scratch, &["bad.vtx", "file"]);

        let run = run_in(scratch.path(), ["build", "bad.vtx", "-o", &output]);

        run.assert_rejected("bad.vtx", (2, 14), "invalid-token", what);
        before.assert_unchanged(&scratch, what);
    }
}
