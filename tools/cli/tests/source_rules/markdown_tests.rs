//! The markdown reader's cases, written by hand from the CommonMark
//! specification (0.31.2), which pulldown-cmark and so rustdoc follow,
//! before the reader existed. Each gives the lines of one item's
//! documentation, as rustdoc has unindented them, and the lines at which a
//! code block that rustdoc would compile starts.

use super::markdown::compiled_blocks;

/// The lines, counted from 0, at which `lines` open a code block that
/// rustdoc would compile.
fn starts(lines: &[&str]) -> Vec<usize> {
    compiled_blocks(lines)
        .iter()
        .map(|block| block.line)
        .collect()
}

#[test]
fn text_alone_and_text_fences_hold_no_code() {
    assert_eq!(starts(&[]), [0; 0]);
    assert_eq!(starts(&["Plain text, `code` in a span."]), [0; 0]);
    assert_eq!(starts(&["```text", "let x = 1;", "```"]), [0; 0]);
    assert_eq!(starts(&["``` text ", "x", "```"]), [0; 0]);
    assert_eq!(starts(&["~~~text", "x", "~~~"]), [0; 0]);
}

#[test]
fn a_fence_not_tagged_text_is_refused_whatever_its_tag() {
    assert_eq!(starts(&["```", "x", "```"]), [0]);
    // a06: a tilde fence.
    assert_eq!(starts(&["~~~", "x", "~~~"]), [0]);
    assert_eq!(starts(&["```rust", "x", "```"]), [0]);
    // `text,rust` is Rust to rustdoc; `ignore`, `sh` and `toml` are not
    // compiled, and item 4 refuses them all the same (N3).
    for tag in [
        "text,rust",
        "rust,text",
        "TEXT",
        "ignore",
        "sh",
        "toml",
        "text rust",
    ] {
        assert_eq!(starts(&[&format!("```{tag}"), "x", "```"]), [0], "{tag}");
    }
}

#[test]
fn an_indented_block_after_a_blank_line_or_at_the_start_is_code() {
    // a07, as rustdoc has unindented it.
    assert_eq!(starts(&["A probe:", "", "    let x = 1;"]), [2]);
    assert_eq!(starts(&["    let x = 1;"]), [0]);
    // a07b: `///text`, `///`, `///    let …`: nothing to unindent.
    assert_eq!(starts(&["text", "", "    let _ = 1;"]), [2]);
    // A tab is four columns.
    assert_eq!(starts(&["\tcode"]), [0]);
}

#[test]
fn an_indented_line_that_continues_a_paragraph_is_not_code() {
    assert_eq!(starts(&["para", "    continued"]), [0; 0]);
    // parser/expressions.rs, unindented.
    assert_eq!(
        starts(&[
            "`primary = integer | \"true\" | \"false\" | call | identifier",
            "         | \"(\", expression, \")\"`"
        ]),
        [0; 0]
    );
}

#[test]
fn lines_that_continue_a_list_item_are_not_code() {
    // I2: lexer/mod.rs and lib.rs of the command, unindented.
    assert_eq!(
        starts(&[
            "1. decoding, which reports a source longer than [`MAX_SOURCE_BYTES`] as",
            "   `source-too-large` without looking at its contents, and otherwise",
            "   invalid UTF-8 as `invalid-token`;",
            "2. lexing, over the whole file, which reports every other",
            "   `invalid-token` and `integer-out-of-range`.",
        ]),
        [0; 0]
    );
    assert_eq!(starts(&["- item", "", "  more of it"]), [0; 0]);
    assert_eq!(
        starts(&["- item", "", "    not code: two columns inside"]),
        [0; 0]
    );
    assert_eq!(starts(&["1. item", "", "   more", "", "       code"]), [4]);
    assert_eq!(starts(&["- item", "", "      code"]), [2]);
}

#[test]
fn a_fence_inside_a_list_item_or_a_quote_is_read() {
    assert_eq!(starts(&["- item", "", "  ```", "  x", "  ```"]), [2]);
    assert_eq!(
        starts(&["- ```text", "  x", "  ```", "", "      code"]),
        [4]
    );
    assert_eq!(starts(&["> ```", "> x", "> ```"]), [0]);
    assert_eq!(starts(&["> para", ">", ">     code"]), [2]);
    // Lazy continuation of a paragraph in a quote.
    assert_eq!(starts(&["> para", "    lazy"]), [0; 0]);
}

#[test]
fn a_fence_ends_only_at_a_closing_fence_as_long_and_of_the_same_kind() {
    assert_eq!(starts(&["```text", "a", "", "    in the fence"]), [0; 0]);
    assert_eq!(
        starts(&["````text", "```", "    x", "````", "", "    code"]),
        [5]
    );
    assert_eq!(starts(&["~~~text", "```", "x", "~~~", "```"]), [4]);
    // A line with an info string does not close a fence.
    assert_eq!(starts(&["```text", "```rust", "```"]), [0; 0]);
    // Indented four columns, it is content; three, it closes.
    assert_eq!(starts(&["```text", "    ```", "x", "```"]), [0; 0]);
    assert_eq!(starts(&["```text", "   ```", "", "    code"]), [3]);
    // A list item's fence goes on while the item does, blank lines and
    // all, and ends with it.
    assert_eq!(
        starts(&["- ```text", "  x", "", "    in the fence"]),
        [0; 0]
    );
    assert_eq!(starts(&["- ```text", "  x", "y", "", "    code"]), [4]);
}

#[test]
fn a_backtick_fence_cannot_have_a_backtick_in_its_info_string() {
    assert_eq!(starts(&["``` a`b", "    continued"]), [0; 0]);
}

#[test]
fn headings_and_thematic_breaks_end_a_paragraph() {
    assert_eq!(starts(&["***", "    code"]), [1]);
    assert_eq!(starts(&["# Title", "    code"]), [1]);
    assert_eq!(starts(&["Title", "---", "    code"]), [2]);
    assert_eq!(starts(&["Title", "===", "    code"]), [2]);
    // One `-` under a paragraph underlines it.
    assert_eq!(starts(&["Title", "-", "    code"]), [2]);
    assert_eq!(starts(&["- - -", "    code"]), [1]);
}

#[test]
fn list_items_that_begin_with_code_or_a_blank_line() {
    // Five columns after the marker: the item begins with indented code.
    assert_eq!(starts(&["-     code"]), [0]);
    // An item may begin with one blank line; after a second it has ended.
    assert_eq!(starts(&["-", "", "    code"]), [2]);
    assert_eq!(starts(&["-", "  text", "", "    not code"]), [0; 0]);
}

#[test]
fn only_an_ordered_item_numbered_1_interrupts_a_paragraph() {
    assert_eq!(starts(&["para", "2. x", "", "    code"]), [3]);
    assert_eq!(starts(&["para", "1. x", "", "    not code"]), [0; 0]);
    // An empty item cannot interrupt one either (`*`, since a `-` would be
    // a setext underline).
    assert_eq!(starts(&["para", "*", "    lazy"]), [0; 0]);
}

#[test]
fn an_html_block_hides_what_looks_like_a_fence_until_it_ends() {
    // Kind 6 ends at a blank line: the line after it is indented code.
    assert_eq!(starts(&["<div>", "```text", "", "    code"]), [3]);
    // Kind 1 ends at the line that closes it, and not at a blank line.
    assert_eq!(
        starts(&["<pre>", "", "    in it", "</pre>", "", "    code"]),
        [5]
    );
    assert_eq!(starts(&["<!-- a", "", "    x", "-->", "    code"]), [4]);
    assert_eq!(starts(&["<?php", "", "    x", "?>", "    code"]), [4]);
    assert_eq!(starts(&["<!DOCTYPE", "", "    x", ">", "    code"]), [4]);
    assert_eq!(starts(&["<![CDATA[", "", "    x", "]]>", "    code"]), [4]);
}

#[test]
fn a_line_that_may_or_may_not_open_an_html_block_is_read_both_ways() {
    // `<span>` alone on a line opens a block of kind 7. Read as a
    // paragraph instead, the fence below it would be code; both readings
    // are taken, so the fence is refused although rustdoc would not compile
    // it: a refusal that costs a reviewed change, never a miss.
    assert_eq!(starts(&["<span>", "```", "x", "```"]), [1]);
    // Kind 7 cannot interrupt a paragraph.
    assert_eq!(starts(&["para", "<span>", "    x"]), [0; 0]);
}

#[test]
fn blank_lines_inside_indented_code_do_not_end_it() {
    let found = compiled_blocks(&["    a", "", "    b", "c", "", "    d"]);
    let lines: Vec<usize> = found.iter().map(|block| block.line).collect();
    assert_eq!(lines, [0, 5]);
    assert!(found[0].what.contains("indented"), "{}", found[0].what);
}

#[test]
fn a_refused_fence_names_its_info_string() {
    let found = compiled_blocks(&["```rust"]);
    assert_eq!(found.len(), 1);
    assert!(found[0].what.contains("`rust`"), "{}", found[0].what);
}
