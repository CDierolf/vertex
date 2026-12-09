//! The lexing phase: valid UTF-8 text to tokens, before terminator insertion.

use super::token::{Token, TokenKind};
use crate::diagnostics::{Diagnostic, Kind, Position};

/// The tokens written in a source file, and where the file ends.
pub(super) struct Scanned {
    /// The tokens in source order. A `;` is already a terminator.
    pub tokens: Vec<Token>,
    /// One past the last byte of the source.
    pub end: Position,
}

/// Scans `text`. Every lexical error in the file is reported, in order.
pub(super) fn scan(text: &str) -> Result<Scanned, Vec<Diagnostic>> {
    let mut scanner = Scanner::new(text);
    scanner.run();
    if scanner.errors.is_empty() {
        Ok(Scanned {
            end: scanner.position(),
            tokens: scanner.tokens,
        })
    } else {
        Err(scanner.errors)
    }
}

struct Scanner<'source> {
    text: &'source str,
    /// Byte offset of the next unread byte. Always on a character boundary.
    offset: usize,
    line: usize,
    /// Byte offset of the first byte of the current line.
    line_start: usize,
    tokens: Vec<Token>,
    errors: Vec<Diagnostic>,
}

impl<'source> Scanner<'source> {
    fn new(text: &'source str) -> Self {
        Self {
            text,
            offset: 0,
            line: 1,
            line_start: 0,
            tokens: Vec::new(),
            errors: Vec::new(),
        }
    }

    fn position(&self) -> Position {
        Position::new(self.line, self.offset - self.line_start + 1)
    }

    fn peek(&self, ahead: usize) -> Option<u8> {
        self.text.as_bytes().get(self.offset + ahead).copied()
    }

    fn run(&mut self) {
        while let Some(byte) = self.peek(0) {
            match byte {
                b' ' | b'\t' => self.offset += 1,
                b'\n' => self.line_break(1),
                b'\r' if self.peek(1) == Some(b'\n') => self.line_break(2),
                b'/' if self.peek(1) == Some(b'/') => self.comment(),
                byte if is_word_byte(byte) => self.word(),
                byte => self.punctuation(byte),
            }
        }
    }

    fn line_break(&mut self, len: usize) {
        self.offset += len;
        self.line += 1;
        self.line_start = self.offset;
    }

    /// Skips a comment, up to but not including the line break that ends it.
    fn comment(&mut self) {
        while let Some(byte) = self.peek(0) {
            let at_line_break = byte == b'\n' || (byte == b'\r' && self.peek(1) == Some(b'\n'));
            if at_line_break {
                return;
            }
            self.offset += 1;
        }
    }

    /// Scans a maximal run of letters, digits and `_`.
    fn word(&mut self) {
        let position = self.position();
        let start = self.offset;
        while self.peek(0).is_some_and(is_word_byte) {
            self.offset += 1;
        }
        let word = &self.text[start..self.offset];
        match classify_word(word) {
            Ok(kind) => self.tokens.push(Token {
                kind,
                position,
                len: word.len(),
            }),
            Err((kind, message)) => self.errors.push(Diagnostic::new(kind, position, message)),
        }
    }

    fn punctuation(&mut self, first: u8) {
        let position = self.position();
        match punctuation(first, self.peek(1)) {
            Some((kind, len)) => {
                self.tokens.push(Token {
                    kind,
                    position,
                    len,
                });
                self.offset += len;
            }
            None => self.invalid_character(position),
        }
    }

    /// Reports the character at the current offset as an invalid token one
    /// code point long.
    fn invalid_character(&mut self, position: Position) {
        let Some(character) = self.text[self.offset..].chars().next() else {
            return;
        };
        self.errors.push(Diagnostic::new(
            Kind::InvalidToken,
            position,
            describe_invalid(character),
        ));
        self.offset += character.len_utf8();
    }
}

fn is_word_byte(byte: u8) -> bool {
    byte.is_ascii_alphanumeric() || byte == b'_'
}

/// The token a run of letters, digits and `_` stands for, or why it is none.
fn classify_word(word: &str) -> Result<TokenKind, (Kind, String)> {
    if word.starts_with(|first: char| first.is_ascii_digit()) {
        return classify_number(word);
    }
    if word == "_" {
        let message = "`_` alone is reserved and is not a name".to_string();
        return Err((Kind::InvalidToken, message));
    }
    Ok(TokenKind::reserved(word).unwrap_or_else(|| TokenKind::Identifier(word.to_string())))
}

/// A run that starts with a digit: an integer literal if it is `0`, or a
/// nonzero digit followed only by digits.
fn classify_number(word: &str) -> Result<TokenKind, (Kind, String)> {
    let all_digits = word.bytes().all(|byte| byte.is_ascii_digit());
    let well_formed = all_digits && (word == "0" || !word.starts_with('0'));
    if !well_formed {
        let message = format!("`{word}` is not an integer literal");
        return Err((Kind::InvalidToken, message));
    }
    // The run is one or more decimal digits, so the only way parsing can
    // fail is a value above the maximum.
    word.parse::<i64>().map(TokenKind::Integer).map_err(|_| {
        let message = format!("integer literal is greater than {}", i64::MAX);
        (Kind::IntegerOutOfRange, message)
    })
}

/// The punctuation or operator token that starts with `first`, by longest
/// match, with its length in bytes.
fn punctuation(first: u8, second: Option<u8>) -> Option<(TokenKind, usize)> {
    let two = match (first, second) {
        (b'-', Some(b'>')) => Some(TokenKind::Arrow),
        (b'=', Some(b'=')) => Some(TokenKind::Equal),
        (b'!', Some(b'=')) => Some(TokenKind::NotEqual),
        (b'<', Some(b'=')) => Some(TokenKind::LessEqual),
        (b'>', Some(b'=')) => Some(TokenKind::GreaterEqual),
        (b'&', Some(b'&')) => Some(TokenKind::And),
        (b'|', Some(b'|')) => Some(TokenKind::Or),
        _ => None,
    };
    if let Some(kind) = two {
        return Some((kind, 2));
    }
    let one = match first {
        b'(' => TokenKind::LeftParen,
        b')' => TokenKind::RightParen,
        b'{' => TokenKind::LeftBrace,
        b'}' => TokenKind::RightBrace,
        b',' => TokenKind::Comma,
        b':' => TokenKind::Colon,
        b';' => TokenKind::Terminator,
        b'=' => TokenKind::Assign,
        b'<' => TokenKind::Less,
        b'>' => TokenKind::Greater,
        b'+' => TokenKind::Plus,
        b'-' => TokenKind::Minus,
        b'*' => TokenKind::Star,
        b'/' => TokenKind::Slash,
        b'%' => TokenKind::Percent,
        b'!' => TokenKind::Not,
        _ => return None,
    };
    Some((one, 1))
}

/// The message for a character that begins no token.
fn describe_invalid(character: char) -> String {
    let code = u32::from(character);
    match character {
        '&' => "`&` is not an operator; logical and is `&&`".to_string(),
        '|' => "`|` is not an operator; logical or is `||`".to_string(),
        _ if character.is_control() => {
            format!("control character U+{code:04X} is not allowed outside a comment")
        }
        _ if !character.is_ascii() => {
            format!("character U+{code:04X} is not allowed outside a comment")
        }
        _ => format!("unexpected character `{character}`"),
    }
}
