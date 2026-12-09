//! Types and operator signatures of Vertex v0.1 (specification §4.2).

use crate::ast::{BinaryOperator, TypeName, UnaryOperator};
use std::fmt;

/// A checked scalar type. No implicit conversions exist in v0.1.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Type {
    /// Signed 64-bit integer.
    I64,
    /// Boolean.
    Bool,
}

impl From<TypeName> for Type {
    fn from(name: TypeName) -> Self {
        match name {
            TypeName::I64 => Self::I64,
            TypeName::Bool => Self::Bool,
        }
    }
}

impl fmt::Display for Type {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::I64 => "i64",
            Self::Bool => "Bool",
        })
    }
}

/// The required operand type and result type of a unary operator.
#[must_use]
pub const fn unary_signature(operator: UnaryOperator) -> (Type, Type) {
    match operator {
        UnaryOperator::Negate => (Type::I64, Type::I64),
        UnaryOperator::Not => (Type::Bool, Type::Bool),
    }
}

/// The common operand type and result type of a binary operator.
///
/// Equality requires the right operand to have the already checked left
/// operand's type. Every other operator fixes both operand types.
#[must_use]
pub const fn binary_signature(operator: BinaryOperator, left: Type) -> (Type, Type) {
    use BinaryOperator::*;
    match operator {
        Add | Subtract | Multiply | Divide | Remainder => (Type::I64, Type::I64),
        Less | LessEqual | Greater | GreaterEqual => (Type::I64, Type::Bool),
        Equal | NotEqual => (left, Type::Bool),
        And | Or => (Type::Bool, Type::Bool),
    }
}
