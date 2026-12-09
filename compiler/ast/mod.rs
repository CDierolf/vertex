//! Syntax tree: the shape of a parsed program.
//!
//! Owner: VTX-006. Grammar: `docs/specification/grammar.ebnf`.
//!
//! The tree records what was written: functions, parameters, statements and
//! expressions, each with the source position that a diagnostic about it has
//! to report (specification sections 3.1, 4.2 and 6.2).
//!
//! The parser builds the tree and the checker (VTX-007) reads it. The two
//! have different owners, so a change to the tree's shape needs both.
