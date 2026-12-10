//! How doc comments are put together into one item's documentation, as
//! rustdoc does it, before the markdown is read: written by hand from
//! rustdoc's unindenting (`unindent_doc_fragments`) and from where it takes
//! an item's documentation from, before the code existed.

use super::docs::compiled_blocks_in;
use std::collections::BTreeMap;

/// The places `file:line` at which the documentation in `files` opens a
/// code block that rustdoc would compile.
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

#[test]
fn an_item_documented_as_rustdoc_reads_it() {
    // a07: rustdoc takes off the one space every line has.
    assert_eq!(
        one("/// A probe:\n///\n///     let x = 1;\npub fn f() {}\n"),
        ["a.rs:3"]
    );
    // a07b: the first line has no space, so nothing is taken off.
    assert_eq!(
        one("///text\n///\n///    let _ = 1;\npub fn f() {}\n"),
        ["a.rs:3"]
    );
    // I2: a list item's continuation.
    assert_eq!(one("/// 1. a\n///    b\npub fn f() {}\n"), [""; 0]);
    assert_eq!(one("//! 1. a\n//!    b\n"), [""; 0]);
}

#[test]
fn each_item_is_read_on_its_own() {
    // a09: a `text` fence left open by one item does not cover the next.
    let text = "/// A.\n///\n/// ```text\n/// a\npub fn a() {}\n/// B.\n///\n/// ```\n/// let x = 1;\npub fn b() {}\n";
    assert_eq!(one(text), ["a.rs:8"]);
}

#[test]
fn attributes_and_plain_comments_do_not_end_an_item_documentation() {
    assert_eq!(
        one("/// a\n#[inline]\n///\n///     code\nfn f() {}\n"),
        ["a.rs:4"]
    );
    assert_eq!(
        one("/// a\n// plain\n///\n///     code\nfn f() {}\n"),
        ["a.rs:4"]
    );
    assert_eq!(
        one("/// ```text\n#[inline]\n/// x\n/// ```\nfn f() {}\n"),
        [""; 0]
    );
}

#[test]
fn a_documentation_is_also_read_as_if_less_were_taken_off() {
    // Alone, rustdoc takes three spaces off each line, and `x` is three
    // columns in: no code. A macro can put this item's lines after a line
    // with no space, and rustdoc then takes none off, so the block is read
    // as rustdoc would read it then, too.
    assert_eq!(one("///   para\n///\n///      x\nfn f() {}\n"), ["a.rs:3"]);
}

#[test]
fn outer_and_inner_documentation_of_one_item_are_read_together() {
    // Read alone, the inner lines are a paragraph and its continuation. After
    // the outer `<pre>`, the first inner line ends an HTML block, and the
    // second is indented code.
    let inline = "/// <pre>\npub mod m {\n    //! a </pre>\n    //!     code\n}\n";
    assert_eq!(one(inline), ["a.rs:4"]);
    let body = "/// <pre>\npub fn f() {\n    //! a </pre>\n    //!     code\n}\n";
    assert_eq!(one(body), ["a.rs:4"]);
    let separate = [
        ("lib.rs", "/// <pre>\npub mod m;\n"),
        ("m.rs", "//! a </pre>\n//!     code\n"),
    ];
    assert_eq!(places(&separate), ["m.rs:2"]);
    let nested = [
        ("lib.rs", "/// <pre>\nmod m;\n"),
        ("m/mod.rs", "//! a </pre>\n//!     code\n"),
    ];
    assert_eq!(places(&nested), ["m/mod.rs:2"]);
    let below = [
        ("x/a.rs", "mod b {\n    /// <pre>\n    mod c;\n}\n"),
        ("x/a/b/c.rs", "//! a </pre>\n//!     code\n"),
    ];
    assert_eq!(places(&below), ["x/a/b/c.rs:2"]);
    // Read alone they are no code.
    assert_eq!(one("//! a </pre>\n//!     code\n"), [""; 0]);
}

#[test]
fn inner_attributes_may_come_before_inner_documentation() {
    assert_eq!(
        one(
            "/// <pre>\nmod m {\n    #![allow(dead_code)]\n    //! a </pre>\n    //!     code\n}\n"
        ),
        ["a.rs:5"]
    );
}

#[test]
fn a_documentation_that_rustdoc_would_not_see_is_read_all_the_same() {
    // A doc comment on a statement: rustc warns and rustdoc ignores it; the
    // rule refuses its block anyway, which costs nothing.
    assert_eq!(
        one("fn f() {\n    /// ```\n    let x = 1;\n}\n"),
        ["a.rs:2"]
    );
}
