//! Semantic analysis of parser-produced syntax trees (specification §4).
//!
//! VTX-007 provides the checked-program interface to VTX-018 (lowering).
//! The syntax tree remains immutable and semantic facts live in side tables.

use crate::ast::{
    Block, Call, Expression, ExpressionKind, Function, Identifier, NodeId, Program, Statement,
    TypeName,
};
use crate::diagnostics::{Diagnostic, Kind, Position};
use crate::types::{Type, binary_signature, unary_signature};
use std::collections::HashMap;

#[cfg(test)]
mod tests;

/// The semantic identity and kind of a declaration.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Declaration {
    /// A function in the file's function vector.
    Function {
        /// Index into the checked program's function vector.
        index: usize,
    },
    /// An immutable function parameter.
    Parameter {
        /// Declared parameter type.
        ty: Type,
    },
    /// A local variable.
    Local {
        /// Inferred or annotated type.
        ty: Type,
        /// Whether assignment is permitted.
        mutable: bool,
    },
}

/// The successfully checked tree and its semantic facts.
///
/// Borrowing the tree prevents mutation while the facts are in use. Node IDs
/// are meaningful only for this tree; they are not portable across parses.
#[derive(Debug)]
pub struct CheckedProgram<'a> {
    program: &'a Program,
    expression_types: Vec<Option<Type>>,
    resolutions: Vec<Option<NodeId>>,
    declarations: Vec<Option<Declaration>>,
    main: NodeId,
}

impl<'a> CheckedProgram<'a> {
    /// The immutable original syntax tree.
    #[must_use]
    pub const fn program(&self) -> &'a Program {
        self.program
    }

    /// The type of an expression ID, or None for any other ID.
    #[must_use]
    pub fn expression_type(&self, id: NodeId) -> Option<Type> {
        self.expression_types.get(id.index()).copied().flatten()
    }

    /// The declaration ID for a name use (including a call statement).
    #[must_use]
    pub fn resolution(&self, id: NodeId) -> Option<NodeId> {
        self.resolutions.get(id.index()).copied().flatten()
    }

    /// Declaration information keyed by the declaring identifier's ID.
    #[must_use]
    pub fn declaration(&self, id: NodeId) -> Option<Declaration> {
        self.declarations.get(id.index()).copied().flatten()
    }

    /// The declaring identifier of the validated entry function.
    #[must_use]
    pub const fn main(&self) -> NodeId {
        self.main
    }
}

/// Resolves names, checks types and validates definite return and main.
///
/// Use only a tree returned by the parser: dense unique IDs and bounded depth
/// are internal stage preconditions, not properties checked here.
///
/// # Errors
/// Returns nonempty diagnostics in source order if the program is rejected.
///
/// # Panics
/// A hand-constructed tree violating the parser's ID invariants may panic.
pub fn check(program: &Program) -> Result<CheckedProgram<'_>, Vec<Diagnostic>> {
    let mut checker = Checker {
        functions: &program.functions,
        scopes: vec![HashMap::new()],
        expression_types: vec![None; program.node_count],
        resolutions: vec![None; program.node_count],
        declarations: vec![None; program.node_count],
        diagnostics: Vec::new(),
    };
    // Collect the whole file namespace before checking any function body.
    for (index, function) in program.functions.iter().enumerate() {
        checker.declare(&function.name, Some(Declaration::Function { index }));
    }
    let main = checker.scopes[0].get("main").copied();
    if let Some(Declaration::Function { index }) =
        main.and_then(|id| checker.declarations[id.index()])
    {
        let function = &program.functions[index];
        if !function.parameters.is_empty() || function.return_type.name != TypeName::I64 {
            checker.error(
                Kind::MainSignature,
                function.name.span.start,
                "main must take no parameters and return i64",
            );
        }
    } else {
        checker.error(Kind::MissingMain, Position::START, "no main function");
    }
    for function in &program.functions {
        checker.function(function);
    }

    if !checker.diagnostics.is_empty() {
        checker
            .diagnostics
            .sort_by_key(|diagnostic| diagnostic.position);
        return Err(checker.diagnostics);
    }

    Ok(CheckedProgram {
        program,
        expression_types: checker.expression_types,
        resolutions: checker.resolutions,
        declarations: checker.declarations,
        main: main.expect("successful checking requires main"),
    })
}

struct Checker<'a> {
    functions: &'a [Function],
    scopes: Vec<HashMap<&'a str, NodeId>>,
    expression_types: Vec<Option<Type>>,
    resolutions: Vec<Option<NodeId>>,
    declarations: Vec<Option<Declaration>>,
    diagnostics: Vec<Diagnostic>,
}

impl<'a> Checker<'a> {
    fn error(&mut self, kind: Kind, position: Position, message: impl Into<String>) {
        self.diagnostics
            .push(Diagnostic::new(kind, position, message));
    }

    fn declare(&mut self, name: &'a Identifier, declaration: Option<Declaration>) {
        use std::collections::hash_map::Entry;
        let scope = self.scopes.last_mut().expect("file scope exists");
        match scope.entry(name.name.as_str()) {
            Entry::Occupied(_) => self.error(
                Kind::DuplicateDeclaration,
                name.span.start,
                format!("duplicate declaration of {}", name.name),
            ),
            Entry::Vacant(entry) => {
                entry.insert(name.id);
                // None is a poisoned local whose initializer failed. Keep its
                // name in scope without inventing a type or another error.
                self.declarations[name.id.index()] = declaration;
            }
        }
    }

    fn resolve(&mut self, name: &Identifier) -> Option<Declaration> {
        let id = self
            .scopes
            .iter()
            .rev()
            .find_map(|scope| scope.get(name.name.as_str()).copied());
        if let Some(id) = id {
            self.resolutions[name.id.index()] = Some(id);
            self.declarations[id.index()]
        } else {
            self.error(
                Kind::UnknownName,
                name.span.start,
                format!("unknown name {}", name.name),
            );
            None
        }
    }

    fn function(&mut self, function: &'a Function) {
        self.scopes.push(HashMap::new());
        for parameter in &function.parameters {
            self.declare(
                &parameter.name,
                Some(Declaration::Parameter {
                    ty: parameter.annotation.name.into(),
                }),
            );
        }
        if !self.statements(&function.body, function.return_type.name.into()) {
            self.error(
                Kind::MissingReturn,
                function.body.closing_brace(),
                "function body does not definitely return",
            );
        }
        self.scopes.pop();
    }

    fn block(&mut self, block: &'a Block, return_type: Type) -> bool {
        self.scopes.push(HashMap::new());
        let returns = self.statements(block, return_type);
        self.scopes.pop();
        returns
    }

    fn statements(&mut self, block: &'a Block, return_type: Type) -> bool {
        let mut returns = false;
        for statement in &block.statements {
            // Even after a definite return, every statement must be checked.
            returns |= self.statement(statement, return_type);
        }
        returns
    }

    fn statement(&mut self, statement: &'a Statement, return_type: Type) -> bool {
        match statement {
            Statement::Let(binding) => {
                let actual = self.expression(&binding.value);
                let ty = if let Some(annotation) = binding.annotation {
                    let expected = annotation.name.into();
                    self.require_type(&binding.value, actual, expected);
                    Some(expected)
                } else {
                    actual
                };
                self.declare(
                    &binding.name,
                    ty.map(|ty| Declaration::Local {
                        ty,
                        mutable: binding.mutable,
                    }),
                );
                false
            }
            Statement::Assign(assignment) => {
                let target = self.resolve(&assignment.target);
                let actual = self.expression(&assignment.value);
                match target {
                    Some(Declaration::Local { ty, mutable: true }) => {
                        self.require_type(&assignment.value, actual, ty);
                    }
                    Some(_) => self.error(
                        Kind::ImmutableAssignment,
                        assignment.target.span.start,
                        format!("cannot assign to {}", assignment.target.name),
                    ),
                    None => {}
                }
                false
            }
            Statement::Return(statement) => {
                let actual = self.expression(&statement.value);
                self.require_type(&statement.value, actual, return_type);
                true
            }
            Statement::If(statement) => {
                self.condition(&statement.condition);
                let mut returns = self.block(&statement.then_block, return_type);
                for clause in &statement.else_ifs {
                    self.condition(&clause.condition);
                    returns &= self.block(&clause.block, return_type);
                }
                if let Some(block) = &statement.else_block {
                    returns & self.block(block, return_type)
                } else {
                    false
                }
            }
            Statement::While(statement) => {
                self.condition(&statement.condition);
                self.block(&statement.body, return_type);
                false
            }
            Statement::Call(call) => {
                self.call(call);
                false
            }
        }
    }

    fn condition(&mut self, expression: &'a Expression) {
        let actual = self.expression(expression);
        self.require_type(expression, actual, Type::Bool);
    }

    fn require_type(
        &mut self,
        expression: &Expression,
        actual: Option<Type>,
        expected: Type,
    ) -> bool {
        match actual {
            Some(ty) if ty == expected => true,
            Some(ty) => {
                self.error(
                    Kind::TypeMismatch,
                    expression.span.start,
                    format!("expected {expected}, found {ty}"),
                );
                false
            }
            None => false,
        }
    }

    fn expression(&mut self, expression: &'a Expression) -> Option<Type> {
        let ty = match &expression.kind {
            ExpressionKind::Integer(_) => Some(Type::I64),
            ExpressionKind::Boolean(_) => Some(Type::Bool),
            ExpressionKind::Name(name) => match self.resolve(name) {
                Some(Declaration::Parameter { ty } | Declaration::Local { ty, .. }) => Some(ty),
                Some(Declaration::Function { .. }) => {
                    self.error(
                        Kind::NotAValue,
                        name.span.start,
                        format!("{} is a function, not a value", name.name),
                    );
                    None
                }
                None => None,
            },
            ExpressionKind::Call(call) => self.call(call),
            ExpressionKind::Parenthesized(inner) => self.expression(inner),
            ExpressionKind::Unary { operator, operand } => {
                let actual = self.expression(operand);
                let (expected, result) = unary_signature(*operator);
                self.require_type(operand, actual, expected)
                    .then_some(result)
            }
            ExpressionKind::Binary {
                operator,
                left,
                right,
            } => {
                let lhs = self.expression(left);
                let rhs = self.expression(right);
                // Equality needs both operand types; other signatures are
                // independent of the type of either operand.
                if matches!(
                    operator,
                    crate::ast::BinaryOperator::Equal | crate::ast::BinaryOperator::NotEqual
                ) && (lhs.is_none() || rhs.is_none())
                {
                    None
                } else {
                    let (expected, result) = binary_signature(*operator, lhs.unwrap_or(Type::I64));
                    let left_ok = self.require_type(left, lhs, expected);
                    // Diagnose the leftmost known mismatch even when its
                    // sibling has failed. Do not diagnose two mismatches.
                    let right_ok =
                        (lhs.is_none() || left_ok) && self.require_type(right, rhs, expected);
                    (left_ok && right_ok).then_some(result)
                }
            }
        };
        self.expression_types[expression.id.index()] = ty;
        ty
    }

    fn call(&mut self, call: &'a Call) -> Option<Type> {
        let function = match self.resolve(&call.callee) {
            Some(Declaration::Function { index }) => Some(&self.functions[index]),
            Some(_) => {
                self.error(
                    Kind::NotAFunction,
                    call.callee.span.start,
                    format!("{} is not a function", call.callee.name),
                );
                None
            }
            None => None,
        };
        let mut valid = true;
        let mut mismatch = None;
        // Walk all arguments even if the callee is invalid or arity differs.
        for (index, argument) in call.arguments.iter().enumerate() {
            if let Some(actual) = self.expression(argument) {
                if let Some(parameter) = function.and_then(|f| f.parameters.get(index)) {
                    let expected = parameter.annotation.name.into();
                    if actual != expected && mismatch.is_none() {
                        mismatch = Some((argument, actual, expected));
                    }
                }
            } else {
                valid = false;
            }
        }
        let function = function?;
        if call.arguments.len() != function.parameters.len() {
            self.error(
                Kind::WrongArity,
                call.callee.span.start,
                format!(
                    "expected {} arguments, found {}",
                    function.parameters.len(),
                    call.arguments.len()
                ),
            );
            return None;
        }
        if let Some((argument, actual, expected)) = mismatch {
            self.require_type(argument, Some(actual), expected);
            return None;
        }
        valid.then(|| function.return_type.name.into())
    }
}
