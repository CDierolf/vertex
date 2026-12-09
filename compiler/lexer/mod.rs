//! Lexer: source bytes to tokens.
//!
//! Owner: VTX-004. Specification section 2; ADR-0003; ADR-0002 D1.
//!
//! Input: the bytes of one source file.
//! Output: the tokens of the file in order, each with its position, or
//! diagnostics.
//!
//! This stage is the first two phases of specification section 6.2: decoding,
//! which reports invalid UTF-8 as `invalid-token`, and lexing, which reports
//! every other `invalid-token` and `integer-out-of-range`. It also inserts
//! the statement terminators of section 2.4, so the parser never sees a line
//! break.
