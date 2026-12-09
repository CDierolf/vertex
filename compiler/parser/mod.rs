//! Parser: tokens to a syntax tree.
//!
//! Owner: VTX-006. Specification section 3; ADR-0002.
//!
//! Input: the lexer's tokens.
//! Output: the [syntax tree](crate::ast) of the file, or diagnostics.
//!
//! This stage is the parsing phase of specification section 6.2. It reports
//! only the kind `syntax`, at the positions fixed in section 3.1.
