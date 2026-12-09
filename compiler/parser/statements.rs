//! Functions, blocks and statements.

use super::{Parsed, Parser};
use crate::ast::{
    Assign, Block, Call, ElseIf, Function, If, Let, Parameter, Return, Span, Statement,
    TypeExpression, TypeName, While,
};
use crate::diagnostics::{Diagnostic, Kind};
use crate::lexer::TokenKind;

impl Parser<'_> {
    /// `"fn", identifier, "(", [ params ], ")", "->", type, block`
    pub(super) fn function(&mut self) -> Parsed<Function> {
        let keyword = self.expect(&TokenKind::Fn, "`fn`")?;
        let name = self.identifier("a function name")?;
        self.expect(&TokenKind::LeftParen, "`(`")?;
        let parameters = self.parameters()?;
        self.expect(&TokenKind::Arrow, "`->`")?;
        let return_type = self.type_expression()?;
        let body = self.block()?;
        Ok(Function {
            span: Span::new(keyword.start, body.span.end),
            name,
            parameters,
            return_type,
            body,
        })
    }

    /// `[ param, { ",", param } ], ")"`, after the opening parenthesis.
    fn parameters(&mut self) -> Parsed<Vec<Parameter>> {
        let mut parameters = Vec::new();
        if self.eat(&TokenKind::RightParen).is_some() {
            return Ok(parameters);
        }
        loop {
            parameters.push(self.parameter()?);
            if self.eat(&TokenKind::Comma).is_none() {
                break;
            }
        }
        self.expect(&TokenKind::RightParen, "`,` or `)`")?;
        Ok(parameters)
    }

    /// `identifier, ":", type`
    fn parameter(&mut self) -> Parsed<Parameter> {
        let name = self.identifier("a parameter name")?;
        self.expect(&TokenKind::Colon, "`:`")?;
        let annotation = self.type_expression()?;
        Ok(Parameter {
            span: Span::new(name.span.start, annotation.span.end),
            name,
            annotation,
        })
    }

    /// `"i64" | "Bool"`
    fn type_expression(&mut self) -> Parsed<TypeExpression> {
        let name = match self.peek_kind() {
            TokenKind::I64 => TypeName::I64,
            TokenKind::Bool => TypeName::Bool,
            _ => return Err(self.unexpected("a type")),
        };
        let span = self.advance();
        Ok(TypeExpression { span, name })
    }

    /// `"{", { statement }, "}"`
    pub(super) fn block(&mut self) -> Parsed<Block> {
        let open = self.expect(&TokenKind::LeftBrace, "`{`")?;
        self.enter(open.start)?;
        let mut statements = Vec::new();
        while *self.peek_kind() != TokenKind::RightBrace {
            statements.push(self.statement()?);
        }
        let close = self.advance();
        self.leave();
        Ok(Block {
            span: Span::new(open.start, close.end),
            statements,
        })
    }

    fn statement(&mut self) -> Parsed<Statement> {
        match self.peek_kind() {
            TokenKind::Let => self.let_statement().map(Statement::Let),
            TokenKind::Return => self.return_statement().map(Statement::Return),
            TokenKind::If => self.if_statement().map(Statement::If),
            TokenKind::While => self.while_statement().map(Statement::While),
            TokenKind::Identifier(_) => self.identifier_statement(),
            _ => Err(self.unexpected("a statement or `}`")),
        }
    }

    /// A statement that begins with an identifier: an assignment or a call.
    ///
    /// Anything else is reported at the identifier, not at the token after
    /// it (specification section 3.1).
    fn identifier_statement(&mut self) -> Parsed<Statement> {
        match self.second_kind() {
            TokenKind::Assign => self.assignment().map(Statement::Assign),
            TokenKind::LeftParen => self.call_statement().map(Statement::Call),
            _ => {
                let found = self.peek();
                Err(Diagnostic::new(
                    Kind::Syntax,
                    found.position,
                    format!(
                        "expected `=` or `(` after {}: only an assignment or a call may start with a name",
                        found.describe()
                    ),
                ))
            }
        }
    }

    /// `"let", [ "mut" ], identifier, [ ":", type ], "=", expression, end`
    fn let_statement(&mut self) -> Parsed<Let> {
        let keyword = self.advance();
        let mutable = self.eat(&TokenKind::Mut).is_some();
        let name = self.identifier("a variable name")?;
        let annotation = match self.eat(&TokenKind::Colon) {
            Some(_) => Some(self.type_expression()?),
            None => None,
        };
        self.expect(&TokenKind::Assign, "`=`")?;
        let value = self.expression()?;
        self.end_of_statement()?;
        Ok(Let {
            span: Span::new(keyword.start, value.span.end),
            mutable,
            name,
            annotation,
            value,
        })
    }

    /// `identifier, "=", expression, end`
    fn assignment(&mut self) -> Parsed<Assign> {
        let target = self.identifier("a variable name")?;
        self.expect(&TokenKind::Assign, "`=`")?;
        let value = self.expression()?;
        self.end_of_statement()?;
        Ok(Assign {
            span: Span::new(target.span.start, value.span.end),
            target,
            value,
        })
    }

    /// `"return", expression, end`
    fn return_statement(&mut self) -> Parsed<Return> {
        let keyword = self.advance();
        let value = self.expression()?;
        self.end_of_statement()?;
        Ok(Return {
            span: Span::new(keyword.start, value.span.end),
            value,
        })
    }

    /// `call, end`
    fn call_statement(&mut self) -> Parsed<Call> {
        let call = self.call()?.node;
        self.end_of_statement()?;
        Ok(call)
    }

    /// `"if", expression, block, [ "else", ( block | if_stmt ) ]`
    ///
    /// An `if` that follows `else` becomes a clause of this statement, so
    /// this loop parses a chain of any length and the chain adds no depth.
    fn if_statement(&mut self) -> Parsed<If> {
        let keyword = self.advance();
        let condition = self.expression()?;
        let then_block = self.block()?;
        let mut else_ifs = Vec::new();
        let mut else_block = None;
        while else_block.is_none() && self.eat(&TokenKind::Else).is_some() {
            match self.peek_kind() {
                TokenKind::If => else_ifs.push(self.else_if()?),
                TokenKind::LeftBrace => else_block = Some(self.block()?),
                _ => return Err(self.unexpected("`{` or `if`")),
            }
        }
        let end = match (&else_block, else_ifs.last()) {
            (Some(block), _) => block.span.end,
            (None, Some(clause)) => clause.span.end,
            (None, None) => then_block.span.end,
        };
        Ok(If {
            span: Span::new(keyword.start, end),
            condition,
            then_block,
            else_ifs,
            else_block,
        })
    }

    /// One `else if` clause, from its `if`.
    fn else_if(&mut self) -> Parsed<ElseIf> {
        let keyword = self.advance();
        let condition = self.expression()?;
        let block = self.block()?;
        Ok(ElseIf {
            span: Span::new(keyword.start, block.span.end),
            condition,
            block,
        })
    }

    /// `"while", expression, block`
    fn while_statement(&mut self) -> Parsed<While> {
        let keyword = self.advance();
        let condition = self.expression()?;
        let body = self.block()?;
        Ok(While {
            span: Span::new(keyword.start, body.span.end),
            condition,
            body,
        })
    }

    /// `TERMINATOR`, or nothing when the next token is `}` (ADR-0002 D2).
    fn end_of_statement(&mut self) -> Parsed<()> {
        if self.eat(&TokenKind::Terminator).is_some() || *self.peek_kind() == TokenKind::RightBrace
        {
            return Ok(());
        }
        Err(self.unexpected("the end of the statement"))
    }
}
