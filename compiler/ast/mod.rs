//! Syntax tree: the shape of a parsed program.
//!
//! Owner: VTX-006. Grammar: `docs/specification/grammar.ebnf`.
//!
//! The tree records what was written and nothing else. It holds no types and
//! no resolved names: the checker (VTX-007) keeps those beside the tree,
//! keyed by [`NodeId`]. The two have different owners, so a change to the
//! tree's shape needs both.
//!
//! Three rules hold for every tree the parser returns (ADR-0007, "Bootstrap
//! impact"):
//!
//! - every node below [`Program`] has a [`Span`] with a start and an end,
//!   and the span of a node contains the spans of its parts;
//! - every syntactic form has its own variant or struct, and none is shared
//!   with the IR;
//! - every [`Identifier`] and every [`Expression`] has a [`NodeId`] that is
//!   unique in its [`Program`]. An identifier holds the name as written and
//!   never what the name refers to.
//!
//! # Where a later pass attaches what it learns
//!
//! - The type of an expression belongs to [`Expression::id`].
//! - What a name refers to belongs to the [`Identifier::id`] of that
//!   occurrence: the name in [`ExpressionKind::Name`], [`Assign::target`]
//!   and [`Call::callee`].
//! - A declaration is identified by the [`Identifier::id`] of the name it
//!   declares: [`Function::name`], [`Parameter::name`] and [`Let::name`].
//!
//! A name used as a value therefore has two identities, one for the
//! expression and one for the identifier inside it, and they are different
//! numbers.
//!
//! # Depth
//!
//! The parser bounds the depth of the tree, so that a pass may walk it
//! recursively: see [`MAX_NESTING`](crate::parser::MAX_NESTING). Lists do
//! not add depth: the statements of a block, the arguments of a call and
//! the `else if` clauses of an `if` are vectors, however long.

use crate::diagnostics::Position;

/// The source text of a node: from its first byte to the byte after its last.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Span {
    /// The first byte of the node. Diagnostics about the node report this.
    pub start: Position,
    /// The byte after the last byte of the node.
    pub end: Position,
}

impl Span {
    /// The span from `start` up to, but not including, `end`.
    #[must_use]
    pub const fn new(start: Position, end: Position) -> Self {
        Self { start, end }
    }
}

/// The identity of an [`Identifier`] or an [`Expression`] within one
/// [`Program`].
///
/// Identities are the integers from 0 to [`Program::node_count`] minus one,
/// each used once, so a pass can keep what it learns about a node in a
/// vector indexed by [`NodeId::index`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct NodeId(usize);

impl NodeId {
    /// The identity with the given index. Only the parser creates identities
    /// for a tree; this exists for the passes that build tables and for tests.
    #[must_use]
    pub const fn new(index: usize) -> Self {
        Self(index)
    }

    /// The identity as an index into a table of [`Program::node_count`]
    /// entries.
    #[must_use]
    pub const fn index(self) -> usize {
        self.0
    }
}

/// A whole source file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Program {
    /// The functions of the file, in source order.
    pub functions: Vec<Function>,
    /// How many [`NodeId`]s the tree uses.
    pub node_count: usize,
}

/// A name as written in the source.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Identifier {
    /// The identity of this occurrence of the name.
    pub id: NodeId,
    /// Where the name is written.
    pub span: Span,
    /// The name.
    pub name: String,
}

/// A type as written in the source.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TypeExpression {
    /// Where the type is written.
    pub span: Span,
    /// Which type is named.
    pub name: TypeName,
}

/// The type names of v0.1.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TypeName {
    /// `i64`
    I64,
    /// `Bool`
    Bool,
}

/// A function definition.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Function {
    /// From `fn` to the closing brace of the body.
    pub span: Span,
    /// The name of the function.
    pub name: Identifier,
    /// The parameters, in source order.
    pub parameters: Vec<Parameter>,
    /// The declared return type.
    pub return_type: TypeExpression,
    /// The body.
    pub body: Block,
}

/// A parameter of a function.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Parameter {
    /// From the name to the end of the type.
    pub span: Span,
    /// The name of the parameter.
    pub name: Identifier,
    /// The declared type.
    pub annotation: TypeExpression,
}

/// A brace-delimited sequence of statements.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Block {
    /// From `{` to the byte after `}`.
    pub span: Span,
    /// The statements, in source order.
    pub statements: Vec<Statement>,
}

impl Block {
    /// The position of the closing `}`: the last byte of the span.
    /// `missing-return` is reported here (specification section 4.3).
    #[must_use]
    pub const fn closing_brace(&self) -> Position {
        let end = self.span.end;
        Position::new(end.line, end.column.saturating_sub(1))
    }
}

/// A statement.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Statement {
    /// `let x = e`
    Let(Let),
    /// `x = e`
    Assign(Assign),
    /// `return e`
    Return(Return),
    /// `if c { } else { }`
    If(If),
    /// `while c { }`
    While(While),
    /// `f(a)`, with its result discarded.
    Call(Call),
}

impl Statement {
    /// The span of the statement. A terminator is not part of it.
    #[must_use]
    pub fn span(&self) -> Span {
        match self {
            Statement::Let(statement) => statement.span,
            Statement::Assign(statement) => statement.span,
            Statement::Return(statement) => statement.span,
            Statement::If(statement) => statement.span,
            Statement::While(statement) => statement.span,
            Statement::Call(call) => call.span,
        }
    }
}

/// `let [mut] name [: type] = value`
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Let {
    /// From `let` to the end of the value.
    pub span: Span,
    /// Whether `mut` is written.
    pub mutable: bool,
    /// The declared name.
    pub name: Identifier,
    /// The type annotation, if one is written.
    pub annotation: Option<TypeExpression>,
    /// The initialiser.
    pub value: Expression,
}

/// `target = value`
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Assign {
    /// From the target to the end of the value.
    pub span: Span,
    /// The name assigned to.
    pub target: Identifier,
    /// The value assigned.
    pub value: Expression,
}

/// `return value`
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Return {
    /// From `return` to the end of the value.
    pub span: Span,
    /// The value returned.
    pub value: Expression,
}

/// `if condition { } { else if condition { } } [ else { } ]`
///
/// The grammar lets `else` be followed by another `if` statement (ADR-0002
/// D5). The tree holds such a chain as a list of clauses and not as `if`
/// statements inside each other, so a long chain is no deeper than a short
/// one. The conditions are tried in order; the first that is true selects
/// its block, and the final `else` block runs if none is.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct If {
    /// From `if` to the end of the last block.
    pub span: Span,
    /// The first condition.
    pub condition: Expression,
    /// The block run when the first condition is true.
    pub then_block: Block,
    /// The `else if` clauses, in source order.
    pub else_ifs: Vec<ElseIf>,
    /// The block of the final `else`, if it is written.
    pub else_block: Option<Block>,
}

/// One `else if condition { }` clause of an [`If`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ElseIf {
    /// From the `if` of the clause to the end of its block. The `else`
    /// before it is not included.
    pub span: Span,
    /// The condition of the clause.
    pub condition: Expression,
    /// The block run when this is the first condition that is true.
    pub block: Block,
}

/// `while condition { }`
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct While {
    /// From `while` to the end of the body.
    pub span: Span,
    /// The condition.
    pub condition: Expression,
    /// The body.
    pub body: Block,
}

/// `callee(arguments)`, as an expression or as a statement.
///
/// As an expression it is the content of [`ExpressionKind::Call`], and the
/// expression has the same span.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Call {
    /// From the callee to the byte after the closing parenthesis.
    pub span: Span,
    /// The name called.
    pub callee: Identifier,
    /// The arguments, in source order.
    pub arguments: Vec<Expression>,
}

/// An expression.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Expression {
    /// The identity of the expression. The checker attaches its type here.
    pub id: NodeId,
    /// From the first byte of the first token to the byte after the last.
    /// A parenthesised expression starts at its `(`.
    pub span: Span,
    /// Which form the expression has.
    pub kind: ExpressionKind,
}

/// The forms of an expression.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ExpressionKind {
    /// An integer literal.
    Integer(i64),
    /// `true` or `false`.
    Boolean(bool),
    /// A name used as a value.
    Name(Identifier),
    /// A call.
    Call(Call),
    /// A unary operator and its operand.
    Unary {
        /// The operator.
        operator: UnaryOperator,
        /// The operand.
        operand: Box<Expression>,
    },
    /// A binary operator and its operands.
    Binary {
        /// The operator.
        operator: BinaryOperator,
        /// The left operand.
        left: Box<Expression>,
        /// The right operand.
        right: Box<Expression>,
    },
    /// An expression written in parentheses.
    Parenthesized(Box<Expression>),
}

/// The unary operators.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum UnaryOperator {
    /// `-`
    Negate,
    /// `!`
    Not,
}

/// The binary operators.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum BinaryOperator {
    /// `||`
    Or,
    /// `&&`
    And,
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
    Add,
    /// `-`
    Subtract,
    /// `*`
    Multiply,
    /// `/`
    Divide,
    /// `%`
    Remainder,
}
