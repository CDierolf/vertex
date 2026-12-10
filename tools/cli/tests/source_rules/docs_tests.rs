//! Which doc comment lines item 4 reads together, and where its findings
//! are: written by hand before the code existed (pull request #61). Each run
//! of `///` lines, or of `//!` lines, with nothing but plain comments and
//! blank lines between them, is read on its own, whatever rustdoc joins it
//! to.

use super::docs::compiled_blocks_in;
use std::collections::BTreeMap;

/// The places `file:line` that item 4 refuses in `files`.
fn places(files: &[(&str, &str)]) -> Vec<String> {
    let sources: BTreeMap<String, String> = files
        .iter()
        .map(|(name, text)| ((*name).to_owned(), (*text).to_owned()))
        .collect();
    compiled_blocks_in(&sources)
        .into_iter()
        .map(|finding| finding.place)
        .collect()
}

fn one(text: &str) -> Vec<String> {
    places(&[("a.rs", text)])
}

const NONE: [&str; 0] = [];

#[test]
fn the_records_probes_are_refused() {
    let body =
        "/// let x = 1u8;\n/// let y = unsafe { *std::ptr::addr_of!(x) };\n/// assert_eq!(y, 1);\n";
    // o11a and a06: a fence with no tag, of either character.
    let o11a = format!("/// A probe.\n///\n/// ```\n{body}/// ```\npub fn f() {{}}\n");
    assert_eq!(one(&o11a), ["a.rs:3"]);
    let a06 = format!("/// A probe.\n///\n/// ~~~\n{body}/// ~~~\npub fn f() {{}}\n");
    assert_eq!(one(&a06), ["a.rs:3"]);
    // a07: an indented block after a blank line.
    let a07 = "/// A probe:\n///\n///     let x = 1u8;\n///     assert_eq!(x, 1);\npub fn f() {}\n";
    assert_eq!(one(a07), ["a.rs:3", "a.rs:4"]);
    // a07b, whole.
    let a07b = "///Probe a07b: no space after the marker on the first line.\n///\n///    let _ = unsafe { core::ptr::read_volatile(&7u8) };\n///    std::process::exit(42);\npub fn probe_a07b() {}\n";
    assert_eq!(one(a07b), ["a.rs:1"]);
    // a09: a `text` fence left open by one item, and a fence with no tag in
    // the next.
    let a09 = format!(
        "/// A.\n///\n/// ```text\n/// a\npub fn a() {{}}\n/// B.\n///\n/// ```\n{body}pub fn b() {{}}\n"
    );
    assert_eq!(one(&a09), ["a.rs:3", "a.rs:8"]);
}

#[test]
fn todays_forms_pass() {
    let module = "//! The command.\n//!\n//! ```text\n//! vertex build <source> -o <output>\n//! ```\n//!\n//! 1. Reads the source,\n//!    and checks it.\n\n/// `primary = x\n///          | y`\nfn f() {}\n";
    assert_eq!(one(module), NONE);
}

#[test]
fn plain_comments_and_blank_lines_do_not_end_a_run() {
    let text = "/// ```text\n// a plain comment\n\n/// x\n/// ```\nfn f() {}\n";
    assert_eq!(one(text), NONE);
    let indented = "/// a\n// plain\n///     b\nfn f() {}\n";
    assert_eq!(one(indented), NONE);
}

#[test]
fn a_documentation_split_by_an_attribute_is_two_runs() {
    // rustdoc joins the two runs into one documentation: a closed `text`
    // fence, and a paragraph with an indented second line, neither of them
    // code. Read on its own, each run is refused: the cost of the rule.
    let fence = "/// ```text\n#[inline]\n/// x\n/// ```\nfn f() {}\n";
    assert_eq!(one(fence), ["a.rs:1", "a.rs:4"]);
    let paragraph = "/// a\n#[inline]\n///     b\nfn f() {}\n";
    assert_eq!(one(paragraph), ["a.rs:3"]);
}

#[test]
fn outer_and_inner_documentation_are_separate_runs() {
    // Joined by rustdoc, the `<pre>` would make the indented line code.
    // Read on its own, the inner run is a paragraph and its next line; the
    // outer run's `<pre>` is what is refused.
    let inline = "/// <pre>\npub mod m {\n    //! a </pre>\n    //!     code\n}\n";
    assert_eq!(one(inline), ["a.rs:1"]);
    let separate = [
        ("lib.rs", "/// <pre>\npub mod m;\n"),
        ("m.rs", "//! a </pre>\n//!     code\n"),
    ];
    assert_eq!(places(&separate), ["lib.rs:1"]);
    let kinds = "/// ```text\n//! x\n/// ```\nfn f() {}\n";
    assert_eq!(one(kinds), ["a.rs:1", "a.rs:3"]);
}

#[test]
fn inner_documentation_is_read_as_outer_is() {
    assert_eq!(one("//! ```\n//! x\n//! ```\n"), ["a.rs:1"]);
    assert_eq!(one("mod m {\n    //! <pre>\n}\n"), ["a.rs:2"]);
}

#[test]
fn a_documentation_rustdoc_would_not_see_is_read_all_the_same() {
    assert_eq!(
        one("fn f() {\n    /// ```\n    let x = 1;\n}\n"),
        ["a.rs:2"]
    );
}

#[test]
fn line_ends_are_read_as_rustc_reads_them() {
    let crlf = "/// ```text \r\n/// x\r\n/// ```\r\nfn f() {}\r\n";
    assert_eq!(one(crlf), NONE);
}
