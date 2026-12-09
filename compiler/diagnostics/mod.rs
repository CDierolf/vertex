//! Diagnostics: what the compiler reports when it rejects a program.
//!
//! Owner: VTX-004. Used by the lexer, the parser and the checker.
//!
//! Section 6.2 of the specification fixes what this module has to provide:
//!
//! - a position is a 1-based line and a 1-based column, the column counted in
//!   bytes from the start of the line;
//! - a diagnostic has a kind, a position and a message, and the kind is one
//!   of the thirteen identifiers in the table of that section;
//! - its header line is `<path>:<line>:<column>: error[<kind>]: <message>`,
//!   where `<path>` is the source path as given on the command line;
//! - the kind identifiers are normative and the message text is not.
//!
//! The library returns diagnostics as values. Writing them to standard error
//! is the command-line tool's job.
