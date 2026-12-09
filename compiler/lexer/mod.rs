//! Lexer: source bytes to tokens.
//!
//! Owner: VTX-004. Specification section 2; ADR-0003; ADR-0002 D1.
//!
//! [`lex`] is the whole interface. It takes the bytes of one source file and
//! returns its [`Token`]s, or the diagnostics that reject it.
//!
//! The lexer runs the first two phases of specification section 6.2:
//!
//! 1. decoding, which reports a source longer than [`MAX_SOURCE_BYTES`] as
//!    `source-too-large` without looking at its contents, and otherwise
//!    invalid UTF-8 as `invalid-token`;
//! 2. lexing, over the whole file, which reports every other
//!    `invalid-token` and `integer-out-of-range`.
//!
//! It then inserts the statement terminators of section 2.4, so the parser
//! never sees a line break or a comment.

mod scanner;
mod terminators;
mod token;

#[cfg(test)]
mod limit_tests;
#[cfg(test)]
mod tests;

pub use token::{Token, TokenKind};

use crate::diagnostics::{Diagnostic, Kind, Position};

/// The most bytes a source file may have: 16 MiB (specification section
/// 2.1, ADR-0009 Z1). Every byte counts, a byte-order mark, comments, white
/// space and line breaks included.
///
/// A caller that reads a file need read no more than one byte beyond this
/// to give [`lex`] all it looks at: a longer source is rejected on its
/// length alone (Z3).
pub const MAX_SOURCE_BYTES: usize = 16 * 1024 * 1024;

/// Turns the bytes of a source file into tokens.
///
/// On success the tokens are in source order, inserted terminators
/// included, and the last one, and only the last, is
/// [`TokenKind::EndOfFile`].
///
/// # Errors
///
/// Returns the diagnostics of the first phase that fails. A source longer
/// than [`MAX_SOURCE_BYTES`] gives exactly one diagnostic,
/// `source-too-large` at 1:1, whatever it contains. Invalid UTF-8 gives
/// exactly one diagnostic, at the first byte where the source stops being
/// valid. Otherwise every lexical error in the file is returned, in source
/// order. The list is never empty.
pub fn lex(source: &[u8]) -> Result<Vec<Token>, Vec<Diagnostic>> {
    let text = decode(source)?;
    let scanned = scanner::scan(text)?;
    Ok(terminators::insert(scanned.tokens, scanned.end))
}

/// The decoding phase: the source as text; or that it is too long, decided
/// on its length alone; or where it stops being UTF-8.
fn decode(source: &[u8]) -> Result<&str, Vec<Diagnostic>> {
    if source.len() > MAX_SOURCE_BYTES {
        return Err(vec![Diagnostic::new(
            Kind::SourceTooLarge,
            Position::START,
            format!(
                "the source is longer than {MAX_SOURCE_BYTES} bytes, the limit of a source file"
            ),
        )]);
    }
    std::str::from_utf8(source).map_err(|error| {
        let valid = &source[..error.valid_up_to()];
        vec![Diagnostic::new(
            Kind::InvalidToken,
            position_after(valid),
            "the source is not valid UTF-8",
        )]
    })
}

/// The position of the byte that follows `prefix` in a file.
fn position_after(prefix: &[u8]) -> Position {
    let line_breaks = prefix.iter().filter(|&&byte| byte == b'\n').count();
    let line_start = prefix
        .iter()
        .rposition(|&byte| byte == b'\n')
        .map_or(0, |line_feed| line_feed + 1);
    Position::new(line_breaks + 1, prefix.len() - line_start + 1)
}
