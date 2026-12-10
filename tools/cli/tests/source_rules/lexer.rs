//! A lexer of Rust sources, as far as the rules need one: it sets comments
//! and literals aside as rustc 1.100.1 does, and gives every other word as
//! a token, with doc comments kept as tokens of their own.
//!
//! It follows rustc's lexer (`rustc_lexer`) on every form that compiles:
//! comments that nest, strings with escapes, raw strings with any number of
//! `#`, byte and C strings and their raw forms, character literals against
//! lifetimes, and raw identifiers. On a form rustc rejects (an unterminated
//! character literal, a quote with nothing after it) it takes the reading
//! that hides nothing: the quote is punctuation and what follows is code.
//! An unterminated string or comment runs to the end of the file, as in
//! rustc, which then refuses the file.

/// What a token is, as far as the rules need to know.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// An identifier or a keyword. Its text is the name, `r#` taken off.
    Ident {
        /// Whether it was written `r#name`.
        raw: bool,
    },
    /// A lifetime or a label. Its text is the name, without the quote.
    Lifetime,
    /// A number, a character or byte, or a string of any kind.
    Literal,
    /// One character that is none of the above.
    Punct,
    /// A `///` comment. Its text is what follows the marker.
    OuterDoc,
    /// A `//!` comment. Its text is what follows the marker.
    InnerDoc,
    /// A `/** */` or `/*! */` comment, all of it.
    BlockDoc,
}

/// One token and the line it starts on, counted from 1.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Token<'s> {
    /// What it is.
    pub kind: Kind,
    /// Its text, as [`Kind`] says.
    pub text: &'s str,
    /// The line it starts on.
    pub line: usize,
}

/// `text` as rustc reads a source file: every CR LF a LF.
pub fn normalize(text: &str) -> String {
    text.replace("\r\n", "\n")
}

/// Whether `c` can start an identifier. rustc's set is Unicode's
/// XID_Start; this one differs only in characters rustc rejects, which
/// cannot stand in a source that compiles.
fn starts_word(c: char) -> bool {
    c.is_alphabetic() || c == '_'
}

/// Whether `c` can continue an identifier (XID_Continue, as above).
fn continues_word(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

/// The tokens of `source`, comments that are not doc comments and
/// whitespace left out.
pub fn lex(source: &str) -> Vec<Token<'_>> {
    let mut lexer = Lexer {
        source,
        at: 0,
        line: 1,
        tokens: Vec::new(),
    };
    while let Some(c) = lexer.peek(0) {
        lexer.next_token(c);
    }
    lexer.tokens
}

struct Lexer<'s> {
    source: &'s str,
    /// The byte offset of the next character.
    at: usize,
    /// The line of the next character.
    line: usize,
    tokens: Vec<Token<'s>>,
}

impl<'s> Lexer<'s> {
    /// The `n`th character from the current one.
    fn peek(&self, n: usize) -> Option<char> {
        self.source[self.at..].chars().nth(n)
    }

    fn rest(&self) -> &'s str {
        &self.source[self.at..]
    }

    /// Moves past `bytes` bytes, counting the lines in them.
    fn advance(&mut self, bytes: usize) {
        let end = (self.at + bytes).min(self.source.len());
        self.line += self.source[self.at..end].matches('\n').count();
        self.at = end;
    }

    /// Moves to the end of the source, as an unterminated literal does.
    fn finish(&mut self) {
        self.advance(self.source.len() - self.at);
    }

    fn push(&mut self, kind: Kind, text: &'s str, line: usize) {
        self.tokens.push(Token { kind, text, line });
    }

    fn next_token(&mut self, c: char) {
        let rest = self.rest();
        if rest.starts_with("//") {
            self.line_comment();
        } else if rest.starts_with("/*") {
            self.block_comment();
        } else if starts_word(c) {
            self.word();
        } else if c.is_ascii_digit() {
            self.number();
        } else if c == '\'' {
            self.quote(0);
        } else if c == '"' {
            let line = self.line;
            let start = self.at;
            self.string(1);
            self.push(Kind::Literal, &self.source[start..self.at], line);
        } else if c.is_whitespace() || is_rust_space(c) {
            self.advance(c.len_utf8());
        } else {
            let line = self.line;
            let start = self.at;
            self.advance(c.len_utf8());
            self.push(Kind::Punct, &self.source[start..self.at], line);
        }
    }

    fn line_comment(&mut self) {
        let rest = self.rest();
        let length = rest.find('\n').unwrap_or(rest.len());
        let comment = &rest[..length];
        let kind = if comment.starts_with("///") && !comment.starts_with("////") {
            Some(Kind::OuterDoc)
        } else if comment.starts_with("//!") {
            Some(Kind::InnerDoc)
        } else {
            None
        };
        if let Some(kind) = kind {
            self.push(kind, &comment[3..], self.line);
        }
        self.advance(length);
    }

    /// A block comment, which nests. Quotes and `//` mean nothing in it.
    fn block_comment(&mut self) {
        let rest = self.rest();
        let bytes = rest.as_bytes();
        let mut depth = 0_usize;
        let mut end = rest.len();
        let mut i = 0;
        while i + 1 < bytes.len() {
            if bytes[i] == b'/' && bytes[i + 1] == b'*' {
                depth += 1;
                i += 2;
            } else if bytes[i] == b'*' && bytes[i + 1] == b'/' {
                depth -= 1;
                i += 2;
                if depth == 0 {
                    end = i;
                    break;
                }
            } else {
                i += 1;
            }
        }
        let comment = &rest[..end];
        let outer = comment.starts_with("/**")
            && !comment.starts_with("/***")
            && !comment.starts_with("/**/");
        if outer || comment.starts_with("/*!") {
            self.push(Kind::BlockDoc, comment, self.line);
        }
        self.advance(end);
    }

    /// An identifier, a keyword, a raw identifier, or the prefix of a
    /// literal: `r`, `br` and `cr` before a raw string, `b` and `c` before
    /// a string, `b` before a byte.
    fn word(&mut self) {
        let line = self.line;
        let rest = self.rest();
        let length = rest
            .char_indices()
            .find(|(_, c)| !continues_word(*c))
            .map_or(rest.len(), |(at, _)| at);
        let word = &rest[..length];
        let after = &rest[length..];
        let hashes = after.len() - after.trim_start_matches('#').len();
        let raw_string = after[hashes..].starts_with('"');
        if matches!(word, "r" | "br" | "cr") && raw_string {
            let start = self.at;
            self.advance(length + hashes + 1);
            self.raw_string(hashes);
            self.push(Kind::Literal, &self.source[start..self.at], line);
        } else if word == "r" && hashes == 1 && after[1..].starts_with(starts_word) {
            self.advance(2);
            let name = self.rest();
            let end = name
                .char_indices()
                .find(|(_, c)| !continues_word(*c))
                .map_or(name.len(), |(at, _)| at);
            self.advance(end);
            self.push(Kind::Ident { raw: true }, &name[..end], line);
        } else if matches!(word, "b" | "c") && after.starts_with('"') {
            let start = self.at;
            self.advance(length);
            self.string(1);
            self.push(Kind::Literal, &self.source[start..self.at], line);
        } else if word == "b" && after.starts_with('\'') {
            self.quote(1);
        } else {
            self.advance(length);
            self.push(Kind::Ident { raw: false }, word, line);
        }
    }

    /// A string from its opening quote, `skip` bytes in, to its closing one,
    /// a backslash escaping the character after it.
    fn string(&mut self, skip: usize) {
        let rest = self.rest();
        let bytes = rest.as_bytes();
        let mut i = skip;
        while i < bytes.len() {
            match bytes[i] {
                b'\\' => i += 2,
                b'"' => {
                    self.advance(i + 1);
                    return;
                }
                _ => i += 1,
            }
        }
        self.finish();
    }

    /// The rest of a raw string, after its opening quote: up to a quote
    /// followed by `hashes` hashes.
    fn raw_string(&mut self, hashes: usize) {
        let closing: String = std::iter::once('"')
            .chain(std::iter::repeat_n('#', hashes))
            .collect();
        match self.rest().find(&closing) {
            Some(at) => self.advance(at + closing.len()),
            None => self.finish(),
        }
    }

    /// A number with its suffix. A `.` belongs to it only when a digit
    /// follows, so that in `1.field` the field is an identifier.
    fn number(&mut self) {
        let line = self.line;
        let rest = self.rest();
        let bytes = rest.as_bytes();
        let mut i = 0;
        while i < bytes.len() {
            let byte = bytes[i];
            let fraction = byte == b'.' && bytes.get(i + 1).is_some_and(u8::is_ascii_digit);
            if byte.is_ascii_alphanumeric() || byte == b'_' || fraction {
                i += 1;
            } else {
                break;
            }
        }
        self.advance(i);
        self.push(Kind::Literal, &rest[..i], line);
    }

    /// A character literal, a byte literal (`prefix` 1, after `b`) or a
    /// lifetime, from the prefix on, as `rustc_lexer` tells them apart.
    fn quote(&mut self, prefix: usize) {
        let line = self.line;
        let start = self.at;
        let first = self.peek(prefix + 1);
        let second = self.peek(prefix + 2);
        let literal_length = match (first, second) {
            (Some('\\'), _) => escape_length(&self.rest()[prefix + 1..]).and_then(|length| {
                self.rest()[prefix + 1 + length..]
                    .starts_with('\'')
                    .then_some(prefix + 1 + length + 1)
            }),
            (Some(c), Some('\'')) => Some(prefix + 1 + c.len_utf8() + 1),
            _ => None,
        };
        if let Some(length) = literal_length {
            self.advance(length);
            self.push(Kind::Literal, &self.source[start..self.at], line);
            return;
        }
        let lifetime = prefix == 0 && first.is_some_and(|c| starts_word(c) || c.is_ascii_digit());
        if !lifetime {
            self.advance(prefix + 1);
            self.push(Kind::Punct, &self.source[start + prefix..self.at], line);
            return;
        }
        self.advance(1);
        let raw = self.rest().starts_with("r#") && self.peek(2).is_some_and(starts_word);
        if raw {
            self.advance(2);
        }
        let name = self.rest();
        let end = name
            .char_indices()
            .find(|(_, c)| !continues_word(*c))
            .map_or(name.len(), |(at, _)| at);
        self.advance(end);
        self.push(Kind::Lifetime, &name[..end], line);
    }
}

/// Whitespace to rustc (Unicode's Pattern_White_Space) that
/// `char::is_whitespace` does not count.
fn is_rust_space(c: char) -> bool {
    matches!(c, '\u{200e}' | '\u{200f}')
}

/// The length in bytes of the escape `text` starts with, a backslash and
/// what it escapes in a character literal, if it is one rustc accepts.
fn escape_length(text: &str) -> Option<usize> {
    let mut chars = text.chars();
    if chars.next() != Some('\\') {
        return None;
    }
    match chars.next()? {
        'n' | 'r' | 't' | '\\' | '0' | '\'' | '"' => Some(2),
        'x' => {
            let digits = text.get(2..4)?;
            digits.chars().all(|c| c.is_ascii_hexdigit()).then_some(4)
        }
        'u' => {
            let body = text.get(2..)?.strip_prefix('{')?;
            let close = body.find('}')?;
            let digits = &body[..close];
            let valid =
                !digits.is_empty() && digits.chars().all(|c| c.is_ascii_hexdigit() || c == '_');
            valid.then_some(2 + 1 + close + 1)
        }
        _ => None,
    }
}
