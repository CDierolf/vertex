//! Statement terminator insertion (specification section 2.4, ADR-0002 D1).

use super::token::{Token, TokenKind};
use crate::diagnostics::Position;

/// Adds the inserted terminators and the end-of-file token to `scanned`.
///
/// A terminator is inserted after a token when the token can end a
/// statement, the parenthesis depth immediately after it is zero, and the
/// next token is on a later line or there is no next token. `end` is the
/// position one past the last byte of the source.
pub(super) fn insert(scanned: Vec<Token>, end: Position) -> Vec<Token> {
    let mut tokens = Vec::with_capacity(scanned.len() * 2 + 1);
    let mut depth = 0_usize;
    let mut rest = scanned.into_iter().peekable();
    while let Some(token) = rest.next() {
        depth = depth_after(depth, &token.kind);
        let last_on_line = rest
            .peek()
            .is_none_or(|next| next.position.line > token.position.line);
        let inserted = (token.kind.can_end_statement() && depth == 0 && last_on_line)
            .then(|| terminator_after(&token));
        tokens.push(token);
        tokens.extend(inserted);
    }
    tokens.push(Token {
        kind: TokenKind::EndOfFile,
        position: end,
        len: 0,
    });
    tokens
}

/// Parenthesis depth after a token of `kind`. It does not fall below zero.
fn depth_after(depth: usize, kind: &TokenKind) -> usize {
    match kind {
        TokenKind::LeftParen => depth + 1,
        TokenKind::RightParen => depth.saturating_sub(1),
        _ => depth,
    }
}

/// The inserted terminator for `token`, on the byte after it.
fn terminator_after(token: &Token) -> Token {
    Token {
        kind: TokenKind::Terminator,
        position: token.end(),
        len: 0,
    }
}
