//! An interpreter of the syntax tree, by specification section 5.
//!
//! It finds a variable by its name in the scopes that are open, as section
//! 4.1 describes them, and never looks at the checker's tables or at the
//! IR. It expects a program that the checker accepts.

use super::{MAX_CALL_DEPTH, Outcome, Stop, divide, remainder};
use crate::ast::{
    BinaryOperator, Block, Call, Expression, ExpressionKind, Function, Program, Statement,
    UnaryOperator,
};
use std::collections::HashMap;

/// Runs `main`, for at most `steps` statements and expressions.
pub(super) fn run(program: &Program, steps: u64) -> Outcome {
    let mut functions = HashMap::new();
    for function in &program.functions {
        functions
            .entry(function.name.name.as_str())
            .or_insert(function);
    }
    let main = functions["main"];
    let mut reference = Reference { functions, steps };
    reference
        .call(main, Vec::new(), 0)
        .map(Value::integer)
        .into()
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Value {
    Integer(i64),
    Boolean(bool),
}

impl Value {
    fn integer(self) -> i64 {
        match self {
            Value::Integer(value) => value,
            Value::Boolean(_) => panic!("a Bool where an i64 is needed"),
        }
    }

    fn boolean(self) -> bool {
        match self {
            Value::Boolean(value) => value,
            Value::Integer(_) => panic!("an i64 where a Bool is needed"),
        }
    }
}

/// The variables of one activation: a scope for each open block, innermost
/// last.
type Scopes<'a> = Vec<HashMap<&'a str, Value>>;

struct Reference<'a> {
    functions: HashMap<&'a str, &'a Function>,
    steps: u64,
}

impl<'a> Reference<'a> {
    fn step(&mut self) -> Result<(), Stop> {
        self.steps = self.steps.checked_sub(1).ok_or(Stop::Unfinished)?;
        Ok(())
    }

    fn call(
        &mut self,
        function: &'a Function,
        arguments: Vec<Value>,
        depth: usize,
    ) -> Result<Value, Stop> {
        if depth > MAX_CALL_DEPTH {
            return Err(Stop::Unfinished);
        }
        // The parameters are in the scope of the body.
        let names = function.parameters.iter().map(|p| p.name.name.as_str());
        let mut scopes = vec![names.zip(arguments).collect()];
        let returned = self.statements(&function.body, &mut scopes, depth)?;
        Ok(returned.expect("a body that returns"))
    }

    fn block(
        &mut self,
        block: &'a Block,
        scopes: &mut Scopes<'a>,
        depth: usize,
    ) -> Result<Option<Value>, Stop> {
        scopes.push(HashMap::new());
        let returned = self.statements(block, scopes, depth);
        scopes.pop();
        returned
    }

    /// The value returned, if a statement of the block returned.
    fn statements(
        &mut self,
        block: &'a Block,
        scopes: &mut Scopes<'a>,
        depth: usize,
    ) -> Result<Option<Value>, Stop> {
        for statement in &block.statements {
            if let Some(value) = self.statement(statement, scopes, depth)? {
                return Ok(Some(value));
            }
        }
        Ok(None)
    }

    fn statement(
        &mut self,
        statement: &'a Statement,
        scopes: &mut Scopes<'a>,
        depth: usize,
    ) -> Result<Option<Value>, Stop> {
        self.step()?;
        match statement {
            Statement::Let(binding) => {
                let value = self.expression(&binding.value, scopes, depth)?;
                let scope = scopes.last_mut().expect("an open scope");
                scope.insert(&binding.name.name, value);
            }
            Statement::Assign(assignment) => {
                let value = self.expression(&assignment.value, scopes, depth)?;
                let name = assignment.target.name.as_str();
                let variable = scopes
                    .iter_mut()
                    .rev()
                    .find_map(|scope| scope.get_mut(name));
                *variable.expect("a variable in scope") = value;
            }
            Statement::Return(statement) => {
                return self.expression(&statement.value, scopes, depth).map(Some);
            }
            Statement::If(statement) => {
                if self
                    .expression(&statement.condition, scopes, depth)?
                    .boolean()
                {
                    return self.block(&statement.then_block, scopes, depth);
                }
                for clause in &statement.else_ifs {
                    if self.expression(&clause.condition, scopes, depth)?.boolean() {
                        return self.block(&clause.block, scopes, depth);
                    }
                }
                if let Some(block) = &statement.else_block {
                    return self.block(block, scopes, depth);
                }
            }
            Statement::While(statement) => {
                while self
                    .expression(&statement.condition, scopes, depth)?
                    .boolean()
                {
                    self.step()?;
                    if let Some(value) = self.block(&statement.body, scopes, depth)? {
                        return Ok(Some(value));
                    }
                }
            }
            Statement::Call(call) => {
                self.call_of(call, scopes, depth)?;
            }
        }
        Ok(None)
    }

    fn call_of(
        &mut self,
        call: &'a Call,
        scopes: &mut Scopes<'a>,
        depth: usize,
    ) -> Result<Value, Stop> {
        let mut arguments = Vec::new();
        for argument in &call.arguments {
            arguments.push(self.expression(argument, scopes, depth)?);
        }
        let function = self.functions[call.callee.name.as_str()];
        self.call(function, arguments, depth + 1)
    }

    fn expression(
        &mut self,
        expression: &'a Expression,
        scopes: &mut Scopes<'a>,
        depth: usize,
    ) -> Result<Value, Stop> {
        self.step()?;
        Ok(match &expression.kind {
            ExpressionKind::Integer(value) => Value::Integer(*value),
            ExpressionKind::Boolean(value) => Value::Boolean(*value),
            ExpressionKind::Name(name) => {
                let found = scopes
                    .iter()
                    .rev()
                    .find_map(|scope| scope.get(name.name.as_str()));
                *found.expect("a variable in scope")
            }
            ExpressionKind::Call(call) => self.call_of(call, scopes, depth)?,
            ExpressionKind::Parenthesized(inner) => self.expression(inner, scopes, depth)?,
            ExpressionKind::Unary { operator, operand } => {
                let operand = self.expression(operand, scopes, depth)?;
                match operator {
                    UnaryOperator::Negate => Value::Integer(operand.integer().wrapping_neg()),
                    UnaryOperator::Not => Value::Boolean(!operand.boolean()),
                }
            }
            ExpressionKind::Binary {
                operator,
                left,
                right,
            } => {
                let left = self.expression(left, scopes, depth)?;
                match operator {
                    BinaryOperator::And if !left.boolean() => return Ok(left),
                    BinaryOperator::Or if left.boolean() => return Ok(left),
                    _ => {}
                }
                let right = self.expression(right, scopes, depth)?;
                binary(*operator, left, right)?
            }
        })
    }
}

fn binary(operator: BinaryOperator, left: Value, right: Value) -> Result<Value, Stop> {
    use BinaryOperator::{
        Add, And, Divide, Equal, Greater, GreaterEqual, Less, LessEqual, Multiply, NotEqual, Or,
        Remainder, Subtract,
    };
    Ok(match operator {
        // The left operand did not decide, so the right one is the result.
        And | Or => right,
        Equal => Value::Boolean(left == right),
        NotEqual => Value::Boolean(left != right),
        Add => Value::Integer(left.integer().wrapping_add(right.integer())),
        Subtract => Value::Integer(left.integer().wrapping_sub(right.integer())),
        Multiply => Value::Integer(left.integer().wrapping_mul(right.integer())),
        Divide => Value::Integer(divide(left.integer(), right.integer())?),
        Remainder => Value::Integer(remainder(left.integer(), right.integer())?),
        Less => Value::Boolean(left.integer() < right.integer()),
        LessEqual => Value::Boolean(left.integer() <= right.integer()),
        Greater => Value::Boolean(left.integer() > right.integer()),
        GreaterEqual => Value::Boolean(left.integer() >= right.integer()),
    })
}
