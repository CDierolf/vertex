//! The tokens of v0.1 (specification section 2.3).

use crate::diagnostics::Position;

/// One token of a source file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Token {
    /// What the token is.
    pub kind: TokenKind,
    /// The first byte of the token.
    ///
    /// For an inserted terminator this is the byte after the token that
    /// caused it, and for the end of the file it is one past the last byte
    /// (specification sections 2.4 and 3.1).
    pub position: Position,
    /// Length in bytes. An inserted terminator and the end of the file have
    /// length 0; a terminator written as `;` has length 1.
    pub len: usize,
}

impl Token {
    /// The position of the byte after the token.
    ///
    /// A token never spans a line break, so this is on the token's own line.
    #[must_use]
    pub fn end(&self) -> Position {
        Position::new(self.position.line, self.position.column + self.len)
    }

    /// Whether this is a terminator inserted at a line break, as opposed to
    /// one written as `;`. Both have the kind [`TokenKind::Terminator`].
    #[must_use]
    pub fn is_inserted_terminator(&self) -> bool {
        self.kind == TokenKind::Terminator && self.len == 0
    }

    /// The token as a message should name it: `` `fn` ``, `` `x` ``,
    /// `end of line` for an inserted terminator, `end of file`.
    #[must_use]
    pub fn describe(&self) -> String {
        match &self.kind {
            TokenKind::Identifier(name) => format!("`{name}`"),
            TokenKind::Integer(value) => format!("`{value}`"),
            TokenKind::Terminator if self.is_inserted_terminator() => "end of line".to_string(),
            TokenKind::EndOfFile => "end of file".to_string(),
            kind => format!("`{}`", kind.spelling()),
        }
    }
}

/// What a token is.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TokenKind {
    /// A name that is not a reserved word.
    Identifier(String),
    /// An integer literal, from 0 to `9223372036854775807`.
    Integer(i64),
    /// `fn`
    Fn,
    /// `let`
    Let,
    /// `mut`
    Mut,
    /// `if`
    If,
    /// `else`
    Else,
    /// `while`
    While,
    /// `return`
    Return,
    /// `true`
    True,
    /// `false`
    False,
    /// `i64`
    I64,
    /// `Bool`
    Bool,
    /// `(`
    LeftParen,
    /// `)`
    RightParen,
    /// `{`
    LeftBrace,
    /// `}`
    RightBrace,
    /// `,`
    Comma,
    /// `:`
    Colon,
    /// `->`
    Arrow,
    /// `=`
    Assign,
    /// `==`
    Equal,
    /// `!=`
    NotEqual,
    /// `<`
    Less,
    /// `<=`
    LessEqual,
    /// `>`
    Greater,
    /// `>=`
    GreaterEqual,
    /// `+`
    Plus,
    /// `-`
    Minus,
    /// `*`
    Star,
    /// `/`
    Slash,
    /// `%`
    Percent,
    /// `!`
    Not,
    /// `&&`
    And,
    /// `||`
    Or,
    /// The end of a statement: a `;`, or a terminator inserted at a line
    /// break by the rule of specification section 2.4.
    /// [`Token::is_inserted_terminator`] tells the two apart.
    Terminator,
    /// The end of the source. Always the last token, and only the last.
    EndOfFile,
}

impl TokenKind {
    /// The reserved word that `word` spells, if it is one.
    pub(super) fn reserved(word: &str) -> Option<TokenKind> {
        let kind = match word {
            "fn" => TokenKind::Fn,
            "let" => TokenKind::Let,
            "mut" => TokenKind::Mut,
            "if" => TokenKind::If,
            "else" => TokenKind::Else,
            "while" => TokenKind::While,
            "return" => TokenKind::Return,
            "true" => TokenKind::True,
            "false" => TokenKind::False,
            "i64" => TokenKind::I64,
            "Bool" => TokenKind::Bool,
            _ => return None,
        };
        Some(kind)
    }

    /// Whether a terminator may be inserted after this token: the first
    /// condition of specification section 2.4.
    pub(super) fn can_end_statement(&self) -> bool {
        matches!(
            self,
            TokenKind::Identifier(_)
                | TokenKind::Integer(_)
                | TokenKind::True
                | TokenKind::False
                | TokenKind::I64
                | TokenKind::Bool
                | TokenKind::RightParen
        )
    }

    /// How a token with fixed text is written in source.
    ///
    /// Identifiers, literals and the end of the file have no fixed text;
    /// [`Token::describe`] handles those.
    fn spelling(&self) -> &'static str {
        match self {
            TokenKind::Fn => "fn",
            TokenKind::Let => "let",
            TokenKind::Mut => "mut",
            TokenKind::If => "if",
            TokenKind::Else => "else",
            TokenKind::While => "while",
            TokenKind::Return => "return",
            TokenKind::True => "true",
            TokenKind::False => "false",
            TokenKind::I64 => "i64",
            TokenKind::Bool => "Bool",
            TokenKind::LeftParen => "(",
            TokenKind::RightParen => ")",
            TokenKind::LeftBrace => "{",
            TokenKind::RightBrace => "}",
            TokenKind::Comma => ",",
            TokenKind::Colon => ":",
            TokenKind::Arrow => "->",
            TokenKind::Assign => "=",
            TokenKind::Equal => "==",
            TokenKind::NotEqual => "!=",
            TokenKind::Less => "<",
            TokenKind::LessEqual => "<=",
            TokenKind::Greater => ">",
            TokenKind::GreaterEqual => ">=",
            TokenKind::Plus => "+",
            TokenKind::Minus => "-",
            TokenKind::Star => "*",
            TokenKind::Slash => "/",
            TokenKind::Percent => "%",
            TokenKind::Not => "!",
            TokenKind::And => "&&",
            TokenKind::Or => "||",
            TokenKind::Terminator => ";",
            TokenKind::Identifier(_) | TokenKind::Integer(_) => "",
            TokenKind::EndOfFile => "",
        }
    }
}
