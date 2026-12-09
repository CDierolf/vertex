//! Tests of positions, kinds and header lines.

use super::{Diagnostic, Kind, Position};

/// The kind identifiers of specification section 6.2, in table order.
const SPECIFIED: [&str; 13] = [
    "invalid-token",
    "integer-out-of-range",
    "syntax",
    "unknown-name",
    "not-a-function",
    "not-a-value",
    "wrong-arity",
    "duplicate-declaration",
    "immutable-assignment",
    "type-mismatch",
    "missing-return",
    "main-signature",
    "missing-main",
];

#[test]
fn kinds_have_the_specified_identifiers_in_table_order() {
    let identifiers: Vec<&str> = Kind::ALL.iter().map(|kind| kind.identifier()).collect();

    assert_eq!(identifiers, SPECIFIED);
}

#[test]
fn kinds_match_the_table_in_the_specification_file() {
    let specification = include_str!("../../docs/specification/language-v0.1.md");
    let section = specification
        .split("### 6.2 Diagnostics")
        .nth(1)
        .and_then(|rest| rest.split("### 6.3").next())
        .expect("the specification has sections 6.2 and 6.3");

    let in_table: Vec<&str> = section
        .lines()
        .filter_map(|line| line.strip_prefix("| `"))
        .filter_map(|rest| rest.split('`').next())
        .collect();

    assert_eq!(in_table, SPECIFIED);
}

#[test]
fn a_kind_displays_as_its_identifier() {
    assert_eq!(Kind::TypeMismatch.to_string(), "type-mismatch");
}

#[test]
fn a_position_displays_as_line_then_column() {
    assert_eq!(Position::new(12, 7).to_string(), "12:7");
}

#[test]
fn the_start_of_a_file_is_line_1_column_1() {
    assert_eq!(Position::START, Position::new(1, 1));
}

#[test]
fn positions_order_by_line_and_then_column() {
    assert!(Position::new(1, 90) < Position::new(2, 1));
    assert!(Position::new(2, 1) < Position::new(2, 2));
}

#[test]
fn a_header_has_the_specified_form() {
    let diagnostic = Diagnostic::new(Kind::Syntax, Position::new(3, 1), "expected `}`");

    let header = diagnostic.header("examples/a.vtx");

    assert_eq!(header, "examples/a.vtx:3:1: error[syntax]: expected `}`");
}

#[test]
fn a_header_keeps_printable_text_outside_ascii() {
    let diagnostic = Diagnostic::new(
        Kind::InvalidToken,
        Position::new(1, 4),
        "`é` is not allowed",
    );

    let header = diagnostic.header("café.vtx");

    assert_eq!(
        header,
        "café.vtx:1:4: error[invalid-token]: `é` is not allowed"
    );
}

#[test]
fn a_header_escapes_control_characters_in_the_path() {
    let diagnostic = Diagnostic::new(Kind::MissingMain, Position::START, "no `main`");

    let header = diagnostic.header("a\nb\u{1b}[31m.vtx");

    assert_eq!(
        header,
        "a\\u{a}b\\u{1b}[31m.vtx:1:1: error[missing-main]: no `main`"
    );
}

#[test]
fn a_header_escapes_control_characters_in_the_message() {
    let diagnostic = Diagnostic::new(Kind::Syntax, Position::START, "first\r\nsecond\u{7f}\u{85}");

    let header = diagnostic.header("a.vtx");

    assert_eq!(
        header,
        "a.vtx:1:1: error[syntax]: first\\u{d}\\u{a}second\\u{7f}\\u{85}"
    );
}

#[test]
fn a_header_escapes_separators_and_invisible_or_bidirectional_characters() {
    let diagnostic = Diagnostic::new(Kind::Syntax, Position::START, "a\u{2028}b\u{202e}c\u{feff}");

    let header = diagnostic.header("p\u{2029}q\u{200b}r\u{2066}.vtx");

    assert_eq!(
        header,
        "p\\u{2029}q\\u{200b}r\\u{2066}.vtx:1:1: error[syntax]: a\\u{2028}b\\u{202e}c\\u{feff}"
    );
}

/// Every character a header must never contain: C0, DEL, C1, the line and
/// paragraph separators, and the invisible and bidirectional formatting
/// characters.
fn hostile_characters() -> String {
    let ranges = [
        0x0000..=0x001f,
        0x007f..=0x009f,
        0x061c..=0x061c,
        0x200b..=0x200f,
        0x2028..=0x202e,
        0x2060..=0x2064,
        0x2066..=0x2069,
        0xfeff..=0xfeff,
    ];
    ranges
        .into_iter()
        .flatten()
        .filter_map(char::from_u32)
        .collect()
}

#[test]
fn a_header_is_one_line_and_carries_no_hostile_character() {
    let hostile = hostile_characters();
    let diagnostic = Diagnostic::new(Kind::Syntax, Position::START, hostile.clone());

    let header = diagnostic.header(&hostile);

    assert_eq!(hostile.chars().count(), 32 + 33 + 1 + 5 + 7 + 5 + 4 + 1);
    assert!(header.is_ascii(), "{header:?}");
    assert!(!header.chars().any(char::is_control), "{header:?}");
    assert_eq!(header.lines().count(), 1);
}
