//! Parser: tokens to a syntax tree.
//!
//! Owner: VTX-006. Specification section 3; ADR-0002;
//! `docs/specification/grammar.ebnf`.
//!
//! [`parse`] is the whole interface. It takes the lexer's tokens and returns
//! the [syntax tree](crate::ast) of the file, or the diagnostic that rejects
//! it.
//!
//! This stage is the parsing phase of specification section 6.2. It reports
//! only the kind `syntax`, at the positions fixed in section 3.1, and it
//! stops at the first error: there is no recovery.
//!
//! The parser also enforces [`MAX_NESTING`].

mod expressions;
mod statements;

#[cfg(test)]
mod tests;

use crate::ast::{Identifier, NodeId, Program, Span};
use crate::diagnostics::{Diagnostic, Kind, Position};
use crate::lexer::{Token, TokenKind};

/// The greatest depth of a syntax tree.
///
/// The body of a function is at depth 1. Four things add a level, each
/// being one level deeper than the statement or expression it is part of:
///
/// - a block;
/// - the operand of a unary operator, and each operand of a binary one;
/// - the expression inside parentheses;
/// - an argument of a call.
///
/// Nothing else does. The condition or value of a statement is at the depth
/// of the block that holds the statement, and so is every clause of an
/// `else if` chain, however long the chain is.
///
/// A file with anything deeper than this is rejected with a `syntax`
/// diagnostic at the token that opens the level that is too deep: `{`, the
/// operator, or `(`. The bound lets every later pass walk and drop the tree
/// recursively without exhausting its stack, whatever the input.
///
/// The operands of `a + b + c` nest to the left, so a chain of this many
/// binary operators of one precedence level is too deep; parentheses around
/// part of such a chain make it shallower.
///
/// The value is small enough to leave room on a small stack. In an
/// unoptimised build one level costs the parser up to about 7 KiB (measured
/// with Rust 1.100.1 on x86-64: a block 6.9 KiB, an argument of a call
/// 6.2 KiB, parentheses 3.6 KiB, a unary operator 1.0 KiB), so the deepest
/// accepted file needs about 0.9 MiB, and a thread other than the main one
/// has 2 MiB by default. Raising the limit later breaks no program;
/// lowering it would.
pub const MAX_NESTING: usize = 128;

/// Turns the tokens of a source file into its syntax tree.
///
/// `tokens` is the output of [`lex`](crate::lexer::lex). Reading stops at
/// the first [`TokenKind::EndOfFile`], and a list without one is read as if
/// it ended in one.
///
/// # Errors
///
/// Returns exactly one diagnostic, of kind `syntax`, for the first token
/// that the grammar does not allow.
pub fn parse(tokens: &[Token]) -> Result<Program, Vec<Diagnostic>> {
    let mut parser = Parser::new(tokens);
    parser.program().map_err(|error| vec![error])
}

/// The result of a parsing step: a piece of the tree, or the first error.
type Parsed<T> = Result<T, Diagnostic>;

struct Parser<'tokens> {
    tokens: &'tokens [Token],
    /// Index of the next unread token.
    index: usize,
    /// What [`Parser::peek`] returns once the tokens are used up.
    end_of_file: Token,
    /// The next unused [`NodeId`].
    next_id: usize,
    /// Depth of the construct being parsed; see [`MAX_NESTING`].
    depth: usize,
}

impl<'tokens> Parser<'tokens> {
    fn new(tokens: &'tokens [Token]) -> Self {
        let end = tokens.last().map_or(Position::START, Token::end);
        Self {
            tokens,
            index: 0,
            end_of_file: Token {
                kind: TokenKind::EndOfFile,
                position: end,
                len: 0,
            },
            next_id: 0,
            depth: 0,
        }
    }

    fn program(&mut self) -> Parsed<Program> {
        let mut functions = Vec::new();
        while *self.peek_kind() != TokenKind::EndOfFile {
            functions.push(self.function()?);
        }
        Ok(Program {
            functions,
            node_count: self.next_id,
        })
    }

    /// The next unread token. At the end of the tokens this is end of file,
    /// however often it is asked for.
    fn peek(&self) -> &Token {
        self.tokens.get(self.index).unwrap_or(&self.end_of_file)
    }

    fn peek_kind(&self) -> &TokenKind {
        &self.peek().kind
    }

    /// The kind of the token after the next one.
    fn second_kind(&self) -> &TokenKind {
        let second = self.tokens.get(self.index + 1);
        &second.unwrap_or(&self.end_of_file).kind
    }

    /// Consumes the next token and returns where it is written.
    fn advance(&mut self) -> Span {
        let token = self.peek();
        let span = Span::new(token.position, token.end());
        self.index += 1;
        span
    }

    /// Consumes the next token if it is `kind`.
    fn eat(&mut self, kind: &TokenKind) -> Option<Span> {
        (self.peek_kind() == kind).then(|| self.advance())
    }

    /// Consumes the next token, which must be `kind`; `expected` names it in
    /// the message otherwise.
    fn expect(&mut self, kind: &TokenKind, expected: &str) -> Parsed<Span> {
        self.eat(kind).ok_or_else(|| self.unexpected(expected))
    }

    /// The diagnostic for the next token standing where `expected` is
    /// required: the general rule of specification section 3.1.
    fn unexpected(&self, expected: &str) -> Diagnostic {
        let found = self.peek();
        Diagnostic::new(
            Kind::Syntax,
            found.position,
            format!("expected {expected}, found {}", found.describe()),
        )
    }

    /// Consumes an identifier; `expected` names it in the message otherwise.
    fn identifier(&mut self, expected: &str) -> Parsed<Identifier> {
        let TokenKind::Identifier(name) = self.peek_kind() else {
            return Err(self.unexpected(expected));
        };
        let name = name.clone();
        let span = self.advance();
        Ok(Identifier {
            id: self.fresh_id(),
            span,
            name,
        })
    }

    fn fresh_id(&mut self) -> NodeId {
        let id = NodeId::new(self.next_id);
        self.next_id += 1;
        id
    }

    /// Fails if something `levels` levels below the construct being parsed
    /// would be deeper than [`MAX_NESTING`]. The error is reported at
    /// `opener`, the position of the token that opens the first of those
    /// levels.
    fn check_depth(&self, levels: usize, opener: Position) -> Parsed<()> {
        if self.depth + levels > MAX_NESTING {
            return Err(too_deep(opener));
        }
        Ok(())
    }

    /// Goes one level deeper, which the token at `opener` opens.
    fn enter(&mut self, opener: Position) -> Parsed<()> {
        self.check_depth(1, opener)?;
        self.depth += 1;
        Ok(())
    }

    /// Leaves a level. An error skips this, which is harmless because the
    /// parser stops at its first error.
    fn leave(&mut self) {
        self.depth -= 1;
    }
}

/// The diagnostic for a level that the token at `position` opens and that
/// is deeper than [`MAX_NESTING`].
fn too_deep(position: Position) -> Diagnostic {
    Diagnostic::new(
        Kind::Syntax,
        position,
        format!("nesting is deeper than {MAX_NESTING} levels"),
    )
}
