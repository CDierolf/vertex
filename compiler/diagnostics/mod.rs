//! Diagnostics: what the compiler reports when it rejects a program.
//!
//! Owner: VTX-004. Used by the lexer, the parser and the checker.
//!
//! Section 6.2 of the specification fixes what this module provides:
//!
//! - a [`Position`] is a 1-based line and a 1-based column, the column
//!   counted in bytes from the start of the line;
//! - a [`Diagnostic`] has a [`Kind`], a position and a message, and the kind
//!   is one of the fourteen identifiers in the table of that section;
//! - its header line is `<path>:<line>:<column>: error[<kind>]: <message>`;
//! - the kind identifiers are normative and the message text is not.
//!
//! The library returns diagnostics as values. Writing them to standard error
//! is the command-line tool's job.
//!
//! A stage that rejects a program returns `Err(Vec<Diagnostic>)`: never
//! empty, in source order, and all from that one stage.

#[cfg(test)]
mod tests;

use std::fmt;
use std::path::Path;

/// A place in a source file.
///
/// Positions compare in source order: by line, then by column.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Position {
    /// Line number, starting at 1. A line ends at `\n`.
    pub line: usize,
    /// Column number, starting at 1 and counted in bytes from the start of
    /// the line.
    pub column: usize,
}

impl Position {
    /// The first byte of a file. `missing-main` is reported here.
    pub const START: Position = Position { line: 1, column: 1 };

    /// The position at `line` and `column`, both counted from 1.
    #[must_use]
    pub const fn new(line: usize, column: usize) -> Self {
        Self { line, column }
    }
}

impl fmt::Display for Position {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{}:{}", self.line, self.column)
    }
}

/// What a diagnostic is about: the identifier in `error[<kind>]`.
///
/// The list is the table in section 6.2 of the specification, in the same
/// order. Adding, removing or renaming a kind is a specification change
/// (ADR-0006 O8; ADR-0009 added the first).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Kind {
    /// A source file longer than the limit of section 2.1 (ADR-0009).
    SourceTooLarge,
    /// Invalid UTF-8, a character that is not allowed where it stands, a
    /// malformed number, or a character that begins no token.
    InvalidToken,
    /// An integer literal greater than `9223372036854775807`.
    IntegerOutOfRange,
    /// Any other violation of the grammar.
    Syntax,
    /// A name that is not in scope.
    UnknownName,
    /// A call whose callee names a variable or a parameter.
    NotAFunction,
    /// A function name used in an expression other than as a callee.
    NotAValue,
    /// A call with the wrong number of arguments.
    WrongArity,
    /// A second function, parameter or `let` of a name in one scope.
    DuplicateDeclaration,
    /// An assignment whose target is in scope but is not a `let mut` variable.
    ImmutableAssignment,
    /// An expression whose type is not the one its place requires.
    TypeMismatch,
    /// A function body that does not definitely return.
    MissingReturn,
    /// A `main` with parameters or a return type other than `i64`.
    MainSignature,
    /// No function named `main`.
    MissingMain,
}

impl Kind {
    /// Every kind, in the order of the specification's table.
    pub const ALL: [Kind; 14] = [
        Kind::SourceTooLarge,
        Kind::InvalidToken,
        Kind::IntegerOutOfRange,
        Kind::Syntax,
        Kind::UnknownName,
        Kind::NotAFunction,
        Kind::NotAValue,
        Kind::WrongArity,
        Kind::DuplicateDeclaration,
        Kind::ImmutableAssignment,
        Kind::TypeMismatch,
        Kind::MissingReturn,
        Kind::MainSignature,
        Kind::MissingMain,
    ];

    /// The identifier written between the brackets of a header line.
    #[must_use]
    pub const fn identifier(self) -> &'static str {
        match self {
            Kind::SourceTooLarge => "source-too-large",
            Kind::InvalidToken => "invalid-token",
            Kind::IntegerOutOfRange => "integer-out-of-range",
            Kind::Syntax => "syntax",
            Kind::UnknownName => "unknown-name",
            Kind::NotAFunction => "not-a-function",
            Kind::NotAValue => "not-a-value",
            Kind::WrongArity => "wrong-arity",
            Kind::DuplicateDeclaration => "duplicate-declaration",
            Kind::ImmutableAssignment => "immutable-assignment",
            Kind::TypeMismatch => "type-mismatch",
            Kind::MissingReturn => "missing-return",
            Kind::MainSignature => "main-signature",
            Kind::MissingMain => "missing-main",
        }
    }
}

impl fmt::Display for Kind {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.identifier())
    }
}

/// One reason the compiler rejected a program.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Diagnostic {
    /// What the diagnostic is about. Tests compare this, never the message.
    pub kind: Kind,
    /// The first byte of the text the diagnostic is about.
    pub position: Position,
    /// Free text for the reader. Its wording is not part of any contract.
    pub message: String,
}

impl Diagnostic {
    /// A diagnostic of `kind` at `position`.
    #[must_use]
    pub fn new(kind: Kind, position: Position, message: impl Into<String>) -> Self {
        Self {
            kind,
            position,
            message: message.into(),
        }
    }

    /// The header line of specification section 6.2, without a line break:
    /// `<path>:<line>:<column>: error[<kind>]: <message>`.
    ///
    /// `path` is the source path as the user gave it. The path and the
    /// message are escaped as section 6.2 lays down, so the result is always
    /// one line, cannot carry a terminal escape sequence or reordered text
    /// taken from a file name or from source text, and still determines the
    /// path exactly:
    ///
    /// - a byte of the path that is not part of well-formed UTF-8 is written
    ///   `\x{hh}`, with two hexadecimal digits;
    /// - a control character, a line or paragraph separator, and an
    ///   invisible or bidirectional formatting character are written
    ///   `\u{h}`, the code point in hexadecimal without leading zeros;
    /// - a backslash of the path is written `\u{5c}`, so that a backslash
    ///   in the written path always begins an escape; a backslash of the
    ///   message is kept, because a message is not read back and should
    ///   show a character of the source as it was typed;
    /// - everything else is written as it is.
    #[must_use]
    pub fn header(&self, path: &Path) -> String {
        format!(
            "{}:{}: error[{}]: {}",
            escape_path(path),
            self.position,
            self.kind,
            escape_message(&self.message),
        )
    }
}

/// The bytes of `path`, escaped as the `<path>` of a header (section 6.2,
/// rules 1 to 3): a byte that is not part of well-formed UTF-8 as
/// `\x{hh}`, a backslash and every character of the section's table as
/// `\u{h}`, everything else as it is.
///
/// On Linux these are the bytes of the path exactly as the operating system
/// has them, whether or not they are UTF-8. The command-line tool writes a
/// path this way wherever it names one, in a header or not.
#[must_use]
pub fn escape_path(path: &Path) -> String {
    let mut escaped = String::new();
    for chunk in path.as_os_str().as_encoded_bytes().utf8_chunks() {
        escaped.push_str(&escape(chunk.valid(), is_escaped_in_a_path));
        for byte in chunk.invalid() {
            escaped.push_str(&format!("\\x{{{byte:02x}}}"));
        }
    }
    escaped
}

/// `text` escaped as the `<message>` of a header (section 6.2, rule 2):
/// every character of the section's table but the backslash as `\u{h}`,
/// and everything else, the backslash included, as it is. The result holds
/// no line break, so it stays on the line it is written on.
#[must_use]
pub fn escape_message(text: &str) -> String {
    escape(text, is_unsafe_on_a_terminal)
}

/// Replaces every character of `text` that `is_escaped` accepts by a
/// `\u{..}` escape.
fn escape(text: &str, is_escaped: fn(char) -> bool) -> String {
    let mut escaped = String::with_capacity(text.len());
    for character in text.chars() {
        if is_escaped(character) {
            escaped.push_str(&format!("\\u{{{:x}}}", u32::from(character)));
        } else {
            escaped.push(character);
        }
    }
    escaped
}

/// Whether `character` is written as an escape in a path: the table of
/// specification section 6.2.
///
/// The backslash is on it so that the written path can be read back without
/// ambiguity.
fn is_escaped_in_a_path(character: char) -> bool {
    character == '\\' || is_unsafe_on_a_terminal(character)
}

/// Whether `character` could split a line of a diagnostic, hide text or
/// reorder it: the control characters (C0, DEL and C1), the line and
/// paragraph separators, the zero-width and invisible formatting
/// characters, the bidirectional marks, embeddings, overrides and isolates,
/// and the deprecated formatting characters next to them.
fn is_unsafe_on_a_terminal(character: char) -> bool {
    character.is_control()
        || matches!(
            character,
            '\u{061c}'
                | '\u{200b}'..='\u{200f}'
                | '\u{2028}'..='\u{202e}'
                | '\u{2060}'..='\u{2064}'
                | '\u{2066}'..='\u{206f}'
                | '\u{feff}'
        )
}
