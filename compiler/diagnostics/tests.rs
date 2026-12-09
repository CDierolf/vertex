//! Tests of positions, kinds and header lines.

use super::{Diagnostic, Kind, Position, is_escaped_in_a_path, is_unsafe_on_a_terminal};
use std::ops::RangeInclusive;
use std::path::Path;

/// The kind identifiers of specification section 6.2, in table order.
const SPECIFIED: [&str; 14] = [
    "source-too-large",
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

    let header = diagnostic.header(Path::new("examples/a.vtx"));

    assert_eq!(header, "examples/a.vtx:3:1: error[syntax]: expected `}`");
}

#[test]
fn a_header_keeps_printable_text_outside_ascii() {
    let diagnostic = Diagnostic::new(
        Kind::InvalidToken,
        Position::new(1, 4),
        "`é` is not allowed",
    );

    let header = diagnostic.header(Path::new("café.vtx"));

    assert_eq!(
        header,
        "café.vtx:1:4: error[invalid-token]: `é` is not allowed"
    );
}

#[test]
fn a_header_escapes_control_characters_in_the_path() {
    let diagnostic = Diagnostic::new(Kind::MissingMain, Position::START, "no `main`");

    let header = diagnostic.header(Path::new("a\nb\u{1b}[31m.vtx"));

    assert_eq!(
        header,
        "a\\u{a}b\\u{1b}[31m.vtx:1:1: error[missing-main]: no `main`"
    );
}

#[test]
fn a_header_escapes_control_characters_in_the_message() {
    let diagnostic = Diagnostic::new(Kind::Syntax, Position::START, "first\r\nsecond\u{7f}\u{85}");

    let header = diagnostic.header(Path::new("a.vtx"));

    assert_eq!(
        header,
        "a.vtx:1:1: error[syntax]: first\\u{d}\\u{a}second\\u{7f}\\u{85}"
    );
}

#[test]
fn a_header_escapes_separators_and_invisible_or_bidirectional_characters() {
    let diagnostic = Diagnostic::new(Kind::Syntax, Position::START, "a\u{2028}b\u{202e}c\u{feff}");

    let header = diagnostic.header(Path::new("p\u{2029}q\u{200b}r\u{2066}.vtx"));

    assert_eq!(
        header,
        "p\\u{2029}q\\u{200b}r\\u{2066}.vtx:1:1: error[syntax]: a\\u{2028}b\\u{202e}c\\u{feff}"
    );
}

/// One entry of the table: `U+005C`, or `U+0000 to U+001F`. Anything else
/// is refused, so that a row cannot be misread or passed over.
fn specified_range(entry: &str) -> RangeInclusive<u32> {
    let point = |text: &str| {
        let digits = text.strip_prefix("U+").unwrap_or_default();
        assert!(
            digits.len() >= 4
                && digits
                    .bytes()
                    .all(|b| matches!(b, b'0'..=b'9' | b'A'..=b'F')),
            "cannot read {entry:?}"
        );
        u32::from_str_radix(digits, 16).expect("hexadecimal digits")
    };
    let (first, last) = entry.split_once(" to ").unwrap_or((entry, entry));
    assert!(point(first) <= point(last), "cannot read {entry:?}");
    point(first)..=point(last)
}

/// The characters that the table of "Escapes in a diagnostic" in the
/// specification lists, as ranges of code points.
fn specified_escapes() -> Vec<RangeInclusive<u32>> {
    let specification = include_str!("../../docs/specification/language-v0.1.md");
    let section = specification
        .split("#### Escapes in a diagnostic")
        .nth(1)
        .expect("the section exists");
    section
        .lines()
        .skip_while(|line| !line.starts_with("| Characters"))
        .skip(2)
        .take_while(|line| line.starts_with('|'))
        .flat_map(|row| row.split('|').nth(1).expect("a first cell").split(','))
        .map(|entry| specified_range(entry.trim()))
        .collect()
}

/// Every character that section 6.2 has written as an escape.
fn hostile_characters() -> String {
    specified_escapes()
        .into_iter()
        .flatten()
        .filter_map(char::from_u32)
        .collect()
}

#[test]
fn the_escaped_characters_are_exactly_those_the_specification_lists() {
    let specified = specified_escapes();

    for code in 0..=u32::from(char::MAX) {
        let Some(character) = char::from_u32(code) else {
            continue;
        };
        let listed = specified.iter().any(|range| range.contains(&code));

        assert_eq!(is_escaped_in_a_path(character), listed, "U+{code:04X}");
        assert_eq!(
            is_unsafe_on_a_terminal(character),
            listed && character != '\\',
            "U+{code:04X}"
        );
    }
}

#[test]
fn a_header_is_one_line_and_carries_no_hostile_character() {
    let hostile = hostile_characters();
    let diagnostic = Diagnostic::new(Kind::Syntax, Position::START, hostile.clone());

    let header = diagnostic.header(Path::new(&hostile));

    assert_eq!(
        hostile.chars().count(),
        1 + 32 + 33 + 2 + (1 + 2 + 5 + 10) + (3 + 5 + 1)
    );
    assert!(header.is_ascii(), "{header:?}");
    assert!(!header.chars().any(char::is_control), "{header:?}");
    assert_eq!(header.lines().count(), 1);
}

/// The header of a diagnostic at 1:1 with the message `m`, cut down to its
/// escaped path.
fn escaped_path(path: &Path) -> String {
    let diagnostic = Diagnostic::new(Kind::Syntax, Position::START, "m");
    let header = diagnostic.header(path);
    header
        .strip_suffix(":1:1: error[syntax]: m")
        .unwrap_or_else(|| panic!("unexpected header {header:?}"))
        .to_string()
}

#[test]
fn a_backslash_of_the_path_is_written_as_an_escape() {
    assert_eq!(
        escaped_path(Path::new(r"dir\file.vtx")),
        r"dir\u{5c}file.vtx"
    );
}

#[test]
fn a_backslash_of_the_message_is_kept() {
    let diagnostic = Diagnostic::new(
        Kind::InvalidToken,
        Position::START,
        r"unexpected character `\`",
    );

    let header = diagnostic.header(Path::new("a.vtx"));

    assert_eq!(
        header,
        r"a.vtx:1:1: error[invalid-token]: unexpected character `\`"
    );
}

#[test]
fn a_name_that_looks_like_an_escape_differs_from_the_character_it_names() {
    let literal = escaped_path(Path::new(r"a\u{1b}.vtx"));
    let character = escaped_path(Path::new("a\u{1b}.vtx"));

    assert_eq!(literal, r"a\u{5c}u{1b}.vtx");
    assert_eq!(character, r"a\u{1b}.vtx");
}

#[test]
fn escapes_are_lowercase_and_have_no_leading_zeros() {
    assert_eq!(
        escaped_path(Path::new("\u{0}\u{9}\u{1f}")),
        r"\u{0}\u{9}\u{1f}"
    );
    assert_eq!(
        escaped_path(Path::new("\u{9f}\u{61c}\u{feff}")),
        r"\u{9f}\u{61c}\u{feff}"
    );
}

#[test]
fn the_deprecated_formatting_characters_are_escaped() {
    assert_eq!(
        escaped_path(Path::new("a\u{206a}b\u{206f}c")),
        r"a\u{206a}b\u{206f}c"
    );
}

#[test]
fn ordinary_punctuation_and_spaces_in_a_path_are_kept() {
    let path = "my dir/a:b{c}'d\"e`f~é.vtx";

    assert_eq!(escaped_path(Path::new(path)), path);
}

#[cfg(unix)]
mod raw_paths {
    //! Paths that are not UTF-8, which only a Unix `OsStr` can hold.

    use super::{escaped_path, specified_escapes};
    use std::ffi::OsStr;
    use std::ops::RangeInclusive;
    use std::os::unix::ffi::OsStrExt;
    use std::path::Path;

    fn escaped(bytes: &[u8]) -> String {
        escaped_path(Path::new(OsStr::from_bytes(bytes)))
    }

    #[test]
    fn a_byte_that_is_not_utf8_is_written_with_two_digits() {
        assert_eq!(escaped(b"a\xffb.vtx"), r"a\x{ff}b.vtx");
        assert_eq!(escaped(b"\x80"), r"\x{80}");
        assert_eq!(escaped(b"\xc0\xaf"), r"\x{c0}\x{af}");
    }

    #[test]
    fn every_byte_of_a_broken_sequence_is_written_and_what_follows_is_kept() {
        assert_eq!(escaped(b"\xe2\x82.vtx"), r"\x{e2}\x{82}.vtx");
        assert_eq!(escaped(b"\xf0\x9f\x98"), r"\x{f0}\x{9f}\x{98}");
        assert_eq!(escaped("é\u{20ac}".as_bytes()), "é\u{20ac}");
        assert_eq!(escaped(b"\xed\xa0\x80"), r"\x{ed}\x{a0}\x{80}");
    }

    /// Reads an escaped path back, by the rules of section 6.2, and refuses
    /// these forms, which those rules never produce: digits that are not
    /// lowercase hexadecimal, a byte escape that is not two digits of a byte
    /// from 0x80, a character escape with leading zeros or for a character
    /// that `listed` does not hold. It does not refuse everything the rules
    /// never produce: byte escapes side by side that together make a
    /// well-formed sequence are read.
    fn unescaped(escaped: &str, listed: &[RangeInclusive<u32>]) -> Vec<u8> {
        let mut bytes = Vec::new();
        let mut rest = escaped;
        while let Some(at) = rest.find('\\') {
            bytes.extend_from_slice(&rest.as_bytes()[..at]);
            let form = rest.as_bytes()[at + 1];
            let digits_and_more = rest[at + 2..].strip_prefix('{').expect("an opening brace");
            let close = digits_and_more.find('}').expect("a closing brace");
            let digits = &digits_and_more[..close];
            assert!(
                digits
                    .bytes()
                    .all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f')),
                "{escaped:?}"
            );
            let value = u32::from_str_radix(digits, 16).expect("digits");
            match form {
                b'x' => {
                    assert!(digits.len() == 2 && value >= 0x80, "{escaped:?}");
                    bytes.push(u8::try_from(value).expect("one byte"));
                }
                b'u' => {
                    assert!(digits == "0" || !digits.starts_with('0'), "{escaped:?}");
                    assert!(
                        listed.iter().any(|range| range.contains(&value)),
                        "{escaped:?}"
                    );
                    let character = char::from_u32(value).expect("a code point");
                    bytes.extend_from_slice(character.encode_utf8(&mut [0; 4]).as_bytes());
                }
                other => panic!("unknown escape form {other} in {escaped:?}"),
            }
            rest = &digits_and_more[close + 1..];
        }
        bytes.extend_from_slice(rest.as_bytes());
        bytes
    }

    #[test]
    fn the_reader_refuses_forms_that_the_rules_do_not_produce() {
        let listed = specified_escapes();
        for wrong in [
            r"\u{1B}",
            r"\u{001b}",
            r"\u{61}",
            r"\x{41}",
            r"\x{0ff}",
            r"\x{FF}",
            r"\n",
        ] {
            let refused = std::panic::catch_unwind(|| unescaped(wrong, &listed)).is_err();

            assert!(refused, "{wrong:?}");
        }
        assert_eq!(unescaped(r"a\u{1b}\x{ff}\u{5c}", &listed), b"a\x1b\xff\\");
    }

    /// Pieces that reach every rule: text that looks like escapes, complete
    /// and broken UTF-8, bytes that are never valid, and characters on the
    /// list of section 6.2.
    const PIECES: [&[u8]; 31] = [
        b"\xc0\xaf",
        b"\xed\xa0\x80",
        b"\xf4\x90\x80\x80",
        b"\xf5",
        b"\xfe",
        b"\xc2",
        b"\xe2\x81\xaa",
        b"a",
        b":",
        b" ",
        b"\\",
        b"u",
        b"x",
        b"{",
        b"}",
        b"1b",
        b"5c",
        b"\n",
        b"\x1b",
        b"\x7f",
        b"\xff",
        b"\x80",
        b"\xc3",
        b"\xc3\xa9",
        b"\xe2\x80",
        b"\xe2\x80\xae",
        b"\xe2\x81\xa6",
        b"\xef\xbb\xbf",
        b"\xf0\x9f",
        b"\xf0\x9f\x98\x80",
        b"\xc2\x85",
    ];

    /// A small deterministic generator, so a failure can be reproduced.
    fn next(state: &mut u64) -> usize {
        *state ^= *state << 13;
        *state ^= *state >> 7;
        *state ^= *state << 17;
        usize::try_from(*state % 1_000_003).expect("the remainder fits")
    }

    #[test]
    fn an_escaped_path_is_one_safe_line_that_reads_back_to_the_same_bytes() {
        let listed = specified_escapes();
        let mut state = 0x2545_F491_4F6C_DD1D_u64;
        for _ in 0..20_000 {
            let pieces = next(&mut state) % 9;
            let bytes: Vec<u8> = (0..pieces)
                .flat_map(|_| PIECES[next(&mut state) % PIECES.len()].iter().copied())
                .collect();

            let written = escaped(&bytes);

            assert_eq!(unescaped(&written, &listed), bytes, "{written:?}");
            assert!(
                written.chars().all(|c| {
                    c == '\\' || !listed.iter().any(|range| range.contains(&u32::from(c)))
                }),
                "{written:?}"
            );
        }
    }
}
