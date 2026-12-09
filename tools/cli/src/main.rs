//! The `vertex` command.
//!
//! This crate owns what the compiler library must not touch: the command
//! line, the file system and the process exit status
//! (`docs/specification/language-v0.1.md`, section 6).
//!
//! VTX-010 connects the compiler pipeline here. Until then a command line
//! with no arguments is a usage error, and every other one reports that the
//! pipeline is missing.

use std::io::Write;
use std::process::ExitCode;

/// Exit statuses of the compiler, from section 6.3 of the specification.
mod exit_status {
    /// Bad arguments, an unreadable input, or an output that cannot be written.
    pub const USAGE_OR_IO: u8 = 2;
    /// Internal compiler error.
    pub const INTERNAL_ERROR: u8 = 3;
}

const USAGE: &str = "usage: vertex build <source> -o <output>\n       vertex check <source>";

fn main() -> ExitCode {
    if std::env::args_os().len() <= 1 {
        report(USAGE);
        return ExitCode::from(exit_status::USAGE_OR_IO);
    }
    report("vertex: internal error: the compiler pipeline is not connected yet (VTX-010)");
    ExitCode::from(exit_status::INTERNAL_ERROR)
}

/// Writes one line to standard error.
///
/// The result is ignored on purpose. `eprintln!` panics when standard error
/// is closed or its reader has gone, and a panic would replace the exit
/// status the caller is about to return with 101.
fn report(message: &str) {
    let _ = writeln!(std::io::stderr(), "{message}");
}
