//! Item 4's reading of one run of doc comment lines, rule by rule, each
//! line given as the text after its `///` or `//!`. Written by hand from
//! the rules in ADR-0011, item 4, before the reader existed (pull request
//! #61): what each rule refuses, what it lets through, and its boundaries.

use super::markdown::refused;

/// The indexes of the lines of `lines` that are refused.
fn at(lines: &[&str]) -> Vec<usize> {
    refused(lines).into_iter().map(|(index, _)| index).collect()
}

/// The reasons given for `lines`, one per refusal.
fn why(lines: &[&str]) -> Vec<String> {
    refused(lines).into_iter().map(|(_, what)| what).collect()
}

const NONE: [usize; 0] = [];

#[test]
fn plain_documentation_and_text_fences_pass() {
    assert_eq!(at(&[" A function.", "", " More, with `code`."]), NONE);
    assert_eq!(
        at(&[" ```text", " let x = 1;", "     indented", "", " ```"]),
        NONE
    );
    assert_eq!(at(&[" ~~~text", " x", " ~~~"]), NONE);
    assert_eq!(at(&[" ````text", " ```", " ````"]), NONE);
    assert_eq!(at(&[" ```text ", " x", " ```  "]), NONE);
    assert_eq!(at(&[" ```   text", " x", " ```"]), NONE);
    // Today's sources: a list item's continuation (I2), a paragraph whose
    // second line is indented, and a table.
    assert_eq!(at(&[" 1. a", "    b", " 2. c", "    d"]), NONE);
    assert_eq!(at(&[" `primary = x", "          | y`"]), NONE);
    // Two backticks are not a fence.
    assert_eq!(at(&[" ``text`` x", "     y"]), NONE);
    assert_eq!(at(&[" | a | b |", " | --- | --- |", " | c | d |"]), NONE);
    assert_eq!(at(&[]), NONE);
    assert_eq!(at(&["", "   ", " \u{3000}"]), NONE);
    // A line of nothing but white space is blank, however long, whether
    // it begins with a space or not, inside a fence too.
    assert_eq!(at(&[" a", "", "          ", "\u{3000}"]), NONE);
    // White space is Unicode's, as `str::trim` has it: a line of no-break
    // spaces, form feeds or other such characters alone is blank.
    assert_eq!(
        at(&["\u{a0}", " \u{a0}\u{a0}", "\u{2003}", "\u{c}", "\u{b}"]),
        NONE
    );
    assert_eq!(at(&["   ```text", "   x", " ", "   ```"]), NONE);
}

#[test]
fn a_tab_anywhere_is_refused() {
    assert_eq!(at(&[" a", "", "\tcode"]), [2]);
    assert_eq!(at(&[" a\tb"]), [0]);
    assert_eq!(at(&[" ```text", " \tx", " ```"]), [1]);
    assert_eq!(at(&["\t"]), [0]);
}

#[test]
fn every_line_with_text_begins_with_a_space() {
    assert_eq!(at(&["text"]), [0]);
    // a07b: what follows the line with no space is not code once one
    // space is taken off, but the line itself is refused.
    assert_eq!(at(&["Probe a07b.", "", "    let x = 1;"]), [0]);
    assert_eq!(at(&[" a", "b"]), [1]);
    assert!(why(&["x"])[0].contains("space"), "{:?}", why(&["x"]));
}

#[test]
fn a_fence_must_be_tagged_text_and_nothing_else() {
    // Each fence is closed, so that what is refused is the tag. rustdoc
    // compiles `text,rust`, `text rust` and `text, rust` (the prober of
    // pull request #61, checked); the others it does not compile are
    // refused all the same: `ignore`, alone or after `text,`, because the
    // tag is not exactly `text`; a tag that only ends with `text` (the
    // mutation check of `190bf2a`) for the same reason.
    for (opener, closer) in [
        (" ```rust text", " ```"),
        (" ```ignoretext", " ```"),
        (" ~~~rust text", " ~~~"),
        (" ```", " ```"),
        (" ~~~", " ~~~"),
        (" ```rust", " ```"),
        (" ```text,rust", " ```"),
        (" ```text rust", " ```"),
        (" ```text, rust", " ```"),
        (" ```text,ignore", " ```"),
        (" ```Text", " ```"),
        (" ```TEXT", " ```"),
        (" ```ignore", " ```"),
        (" ~~~text,no_run", " ~~~"),
        (" ~~~Text", " ~~~"),
        (" ```te`xt", " ```"),
    ] {
        assert_eq!(
            why(&[opener, " x", closer]),
            ["a code fence tagged other than `text`"],
            "{opener}"
        );
    }
}

#[test]
fn a_fence_ends_only_at_its_own_closing_line() {
    // Too short, the other character, or followed by text: still open, so
    // the fence is not closed in its run.
    assert_eq!(at(&[" ````text", " x", " ```"]), [0]);
    assert_eq!(at(&[" ```text", " x", " ~~~"]), [0]);
    assert_eq!(at(&[" ```text", " x", " ``` x"]), [0]);
    assert_eq!(at(&[" ```text", " x", " ``"]), [0]);
    assert_eq!(at(&[" ```text", " x"]), [0]);
    assert!(
        why(&[" ```text"])[0].contains("not closed"),
        "{:?}",
        why(&[" ```text"])
    );
    // A longer closing line closes it.
    assert_eq!(at(&[" ```text", " x", " `````"]), NONE);
    // An opening line refused is not refused again for being left open.
    assert_eq!(at(&[" - ```text", "   x"]), [0]);
    assert_eq!(at(&[" ```", " x"]), [0]);
    // What follows a closed fence is read again.
    assert_eq!(at(&[" ```text", " x", " ```", " ```", " y", " ```"]), [3]);
}

#[test]
fn a_fence_line_is_indented_at_most_three_columns() {
    assert_eq!(at(&["    ```text", "    x", "    ```"]), NONE);
    // At four columns it is no fence to rustdoc either, so none is opened.
    assert_eq!(at(&[" a", "     ```text", " x"]), [1]);
    assert_eq!(at(&[" ```text", "     ```", " ```"]), [1]);
    assert_eq!(at(&[" ```text", "     ~~~", " ```"]), [1]);
}

#[test]
fn a_fence_is_not_opened_on_a_list_marker() {
    assert_eq!(at(&[" - ```text", "   x", "   ```"]), [0]);
    assert_eq!(at(&[" 1. ~~~text", "    x", "    ~~~"]), [0]);
    assert_eq!(at(&[" - a", "", "   ```text", "   x", "   ```"]), NONE);
}

#[test]
fn a_fence_holds_no_line_indented_less_than_its_opening_line() {
    assert_eq!(at(&["   ```text", " x", "   ```"]), [1]);
    assert_eq!(at(&["   ```text", "   x", "", "    y", "   ```"]), NONE);
    assert_eq!(at(&["   ```text", "   x", " ```"]), [2]);
    // One column less is enough: the opening line at one column, the line
    // at none (the mutation check of `190bf2a`).
    assert_eq!(at(&["  ```text", " x", "  ```"]), [1]);
    assert_eq!(at(&["  ```text", "  x", "  ```"]), NONE);
}

#[test]
fn a_fence_is_a_run_of_one_character() {
    // `` `~` `` is no closing line for a fence of backticks, so the fence
    // is left open; nor does `~`~` open one (the mutation check of
    // `190bf2a`).
    assert_eq!(at(&[" ```text", " `~`", " ```"]), NONE);
    assert_eq!(
        why(&[" ```text", " `~`"]),
        ["a code fence not closed in its run of doc comments"]
    );
    assert_eq!(at(&[" ~`~"]), NONE);
    assert_eq!(at(&[" ~~`", " x"]), NONE);
}

#[test]
fn the_rule_on_fence_lines_counts_columns_after_the_one_space() {
    // It holds for a closing line too: at four columns it is refused and
    // closes nothing, so the fence is not closed either (the prober of
    // `190bf2a`'s smallest input).
    assert_eq!(at(&[" ```  text", " let x", "     ```"]), [2, 0]);
    assert_eq!(
        why(&[" ```  text", " let x", "     ```"]),
        [
            "a code fence line indented four columns or more",
            "a code fence not closed in its run of doc comments"
        ]
    );
    assert_eq!(at(&[" ````  text", " let x", "     ````"]), [2, 0]);
    // Four spaces after `///` are three columns once the one is taken off.
    assert_eq!(at(&[" ```  text", " let x", "    ```"]), NONE);
}

#[test]
fn a_line_in_a_text_fence_needs_no_plain_line_before_it() {
    assert_eq!(at(&[" ```text", "     let x = 1;", " ```"]), NONE);
    assert_eq!(at(&[" ```text", "", "     x", "     y", " ```"]), NONE);
    assert_eq!(at(&[" ```text", " }", "     x", " ```"]), NONE);
}

#[test]
fn a_line_that_begins_with_an_angle_bracket_is_refused() {
    assert_eq!(at(&[" <div>"]), [0]);
    assert_eq!(at(&[" <!-- x -->"]), [0]);
    assert_eq!(at(&[" > a quote"]), [0]);
    assert_eq!(at(&[" ->"]), NONE);
    assert_eq!(at(&[" - <b>x</b>"]), [0]);
    assert_eq!(at(&[" 1. > quoted"]), [0]);
    assert_eq!(at(&[" a", "     <pre>"]), [1]);
    assert_eq!(at(&[" a < b > c"]), NONE);
    // Inside a text fence it is the fence's text.
    assert_eq!(at(&[" ```text", " <stdin>", " > prompt", " ```"]), NONE);
}

#[test]
fn a_line_indented_four_columns_follows_a_plain_line() {
    // a07, and at the start of a run.
    assert_eq!(at(&[" A probe:", "", "     let x = 1;"]), [2]);
    assert_eq!(at(&["     let x = 1;"]), [0]);
    // Three columns is not code; four is.
    assert_eq!(at(&[" a", "", "    b"]), NONE);
    // After a plain line, a paragraph's next line.
    assert_eq!(at(&[" a", "     b", "         c"]), NONE);
    // A letter is what `char::is_alphabetic` says, Unicode's Alphabetic.
    assert_eq!(at(&[" é", "     b"]), NONE);
    assert_eq!(at(&[" Ω", "     b"]), NONE);
    assert_eq!(at(&[" 日本", "     b"]), NONE);
    assert_eq!(at(&[" `code`", "     b"]), NONE);
    // A table's row that begins with a letter is plain; one that begins
    // with `|` is not (`| c | d |` is in the list below).
    assert_eq!(at(&[" a | b", " --- | ---", " c | d", "     e"]), NONE);
    // After anything else, refused.
    for before in [
        " # A heading",
        " ***",
        " ---",
        " ===",
        " - item",
        " -",
        " 1. item",
        " 2) item",
        " + item",
        " * item",
        " [a]: https://example.com",
        " [^1]: a note",
        " | a |",
        " _a_",
        " 1 apple",
        " (a)",
        " \u{3000}a",
        " \u{a0}a",
        " 1",
        " ٣ three",
        " \u{a0}\u{a0}",
    ] {
        let lines = [before, "     code"];
        let found = at(&lines);
        assert!(found.contains(&1), "{before:?}: {found:?}");
    }
    assert_eq!(at(&[" ```text", " x", " ```", "     code"]), [3]);
}

#[test]
fn a_list_marker_is_followed_by_at_most_four_spaces_before_its_text() {
    assert_eq!(at(&[" -     code"]), [0]);
    assert_eq!(at(&[" 1.     code"]), [0]);
    assert_eq!(at(&[" - -     code"]), [0]);
    assert_eq!(at(&[" *     code"]), [0]);
    assert_eq!(at(&[" -    four"]), NONE);
    assert_eq!(at(&[" -     "]), NONE);
    assert_eq!(at(&[" - - - - - x"]), NONE);
    // A wide marker is refused even when a narrow one follows it: the
    // second marker is then code in the first item.
    assert_eq!(at(&[" -     - x"]), [0]);
    assert_eq!(at(&[" 123456789. x"]), NONE);
    // Nine digits make a marker, ten do not; `)` as `.`; a marker needs a
    // space after it.
    assert_eq!(at(&[" 123456789.     x"]), [0]);
    assert_eq!(at(&[" 1234567890.     x"]), NONE);
    assert_eq!(at(&[" 1)     x"]), [0]);
    assert_eq!(at(&[" +     x"]), [0]);
    assert_eq!(at(&[" 1:     x"]), NONE);
    assert_eq!(at(&[" -x     y"]), NONE);
    assert_eq!(at(&[" 1.x     y"]), NONE);
}

#[test]
fn reading_is_linear_in_the_length_of_a_run() {
    // The prober's shapes, at a size that took 15 s or more before: one line
    // of 20,000 list markers, and 1,600 list lines each indented two
    // columns more than the last. There is no bound on the depth of lists:
    // the 20,000 markers pass.
    let markers = format!(" {}x", "- ".repeat(20_000));
    assert_eq!(at(&[&markers]), NONE);
    let nested: Vec<String> = (0..1_600)
        .map(|n| format!(" {}- x", " ".repeat(2 * n)))
        .collect();
    let nested: Vec<&str> = nested.iter().map(String::as_str).collect();
    assert_eq!(at(&nested).len(), 1_598);
    let ordered = format!(" {}x", "1. ".repeat(20_000));
    assert_eq!(at(&[&ordered]), NONE);
}
