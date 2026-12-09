//! The source size limit of specification section 2.1 in the decoding
//! phase (ADR-0009, Z1 to Z3): a source of more than 16,777,216 bytes has
//! the one diagnostic `source-too-large` at 1:1, whatever it contains.
//!
//! The numbers and positions are written from the specification.

use super::{MAX_SOURCE_BYTES, lex};
use crate::diagnostics::{Kind, Position};

/// 16 MiB, as section 2.1 writes it.
const LIMIT: usize = 16_777_216;

/// A valid program padded with a comment to `length` bytes.
fn padded(length: usize) -> Vec<u8> {
    let mut source = b"fn main() -> i64 {\n    return 7\n}\n//".to_vec();
    source.resize(length, b'x');
    source
}

/// `start`, then `fill` up to `length` bytes.
fn filled(start: &[u8], fill: u8, length: usize) -> Vec<u8> {
    let mut source = start.to_vec();
    source.resize(length, fill);
    source
}

/// Kind and position of every diagnostic.
fn rejected(source: &[u8]) -> Vec<(Kind, Position)> {
    match lex(source) {
        Ok(tokens) => panic!("accepted, {} tokens", tokens.len()),
        Err(errors) => errors
            .iter()
            .map(|error| (error.kind, error.position))
            .collect(),
    }
}

#[test]
fn the_limit_is_the_number_of_the_specification() {
    assert_eq!(MAX_SOURCE_BYTES, LIMIT);
}

#[test]
fn a_source_of_exactly_the_limit_is_lexed() {
    let tokens = lex(&padded(LIMIT)).expect("a source of the limit is lexed");

    assert!(tokens.len() > 10);
}

#[test]
fn a_source_of_the_limit_is_judged_by_its_contents() {
    let cases = [
        (filled(b"@", b' ', LIMIT), Kind::InvalidToken),
        (filled(b"\xff", b' ', LIMIT), Kind::InvalidToken),
        (filled(b"\xef\xbb\xbf", b' ', LIMIT), Kind::InvalidToken),
    ];
    for (source, kind) in cases {
        assert_eq!(rejected(&source)[0], (kind, Position::START));
    }
}

#[test]
fn one_byte_more_is_too_large_whatever_it_contains() {
    let length = LIMIT + 1;
    let cases = [
        padded(length),
        filled(b"@", b' ', length),
        filled(b"\xff", b'x', length),
        filled(b"\xef\xbb\xbf", b' ', length),
        filled(b"//", b'/', length),
        filled(b"", 0xff, length),
        filled(b"", b'\n', length),
    ];
    for source in cases {
        let found = rejected(&source);

        assert_eq!(
            found,
            [(Kind::SourceTooLarge, Position::START)],
            "{:?}",
            &source[..4]
        );
    }
}

#[test]
fn far_more_than_the_limit_is_too_large_and_the_rest_is_not_examined() {
    // Valid UTF-8 up to the limit and invalid after it: only the size is
    // reported.
    let mut source = padded(LIMIT + 1);
    source.extend(std::iter::repeat_n(0xff, LIMIT));

    assert_eq!(rejected(&source), [(Kind::SourceTooLarge, Position::START)]);
}

#[test]
fn the_message_says_what_the_limit_is() {
    let errors = lex(&padded(LIMIT + 1)).expect_err("too large");

    assert!(
        errors[0].message.contains("16777216"),
        "{}",
        errors[0].message
    );
    assert!(!errors[0].message.contains('\n'));
}
