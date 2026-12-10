//! The `vertex` command: the command line, the files and the exit status
//! around the compiler library (`docs/specification/language-v0.1.md`,
//! section 6; ADR-0006; ADR-0009).
//!
//! ```text
//! vertex build <source> -o <output>
//! vertex check <source>
//! ```
//!
//! The binary is [`run`] with [`Pipeline::VERTEX`]. The library is here so
//! that tests can run the same entry point with a stand-in compiler that
//! panics or fails after checking, which no source can make the real one
//! do.
//!
//! # Order of work
//!
//! 1. The command line (`arguments`): status 2 if it is not one of the
//!    two forms. `vertex --help` and `vertex -h` write the usage to
//!    standard output and end here, with status 0, or 2 if the usage
//!    cannot be written (C2 of ADR-0010).
//! 2. The source: at most one byte more than the limit of section 2.1 is
//!    read (`source`), with the device and inode of the file it is read
//!    from; status 2 if it cannot be read.
//! 3. The four phases of section 6.2, the same function for both commands:
//!    status 1 with the diagnostics if they reject the source, at most 100
//!    of them (C6). The size limit is the first of them, in the compiler's
//!    lexer.
//! 4. `check` ends here with status 0. `build` lowers, verifies and
//!    generates the executable in memory: status 3 if any of that fails.
//! 5. `build` writes the executable (`output`): status 2 if it cannot, or
//!    if, looked at just before the rename, the output path names the
//!    source (C8) or something that is not a regular file (C9).
//!
//! Nothing touches the output path before step 5, so a rejected program
//! gets status 1 whatever `-o` names (O7), and a failure in step 4 gets
//! status 3 before anything looks at the output (C16).
//!
//! # Internal errors
//!
//! Everything from step 1 on runs on one thread with a stack of
//! [`STACK_BYTES`], whatever the stack limit of the process. A panic there
//! writes one line, `vertex: internal error: ...`, through the panic hook,
//! unwinds the thread, which removes a temporary output file on the way,
//! and gives status 3 (O6). This rests on panics unwinding, so building the
//! command with `panic = "abort"` is refused at compile time.

#[cfg(panic = "abort")]
compile_error!(
    "the vertex command turns a panic into exit status 3 by unwinding \
     (specification section 6.3); it cannot be built with panic = \"abort\""
);

mod arguments;
mod output;
mod pipeline;
mod report;
#[cfg(test)]
mod scratch;
mod source;

pub use pipeline::{Failure, Pipeline};

use arguments::Command;
use source::Source;
use std::ffi::OsString;
use std::panic::PanicHookInfo;
use std::path::Path;

/// The stack of the thread that does the work: many times what the deepest
/// program the parser accepts needs in an unoptimised build (about 1 MiB,
/// `vertex_compiler::parser::MAX_NESTING`), and independent of the stack
/// limit the command was started with.
pub const STACK_BYTES: usize = 16 * 1024 * 1024;

/// The exit statuses of specification section 6.3.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Status {
    /// The source passed the four phases and, for `build`, the output was
    /// written; or the usage of `--help` or `-h` was written.
    Success,
    /// The source program was rejected.
    Rejected,
    /// Bad arguments, an unreadable source, the usage of `--help` or `-h`
    /// when it cannot be written, or for `build` an output that cannot be
    /// written or may not be replaced.
    UsageOrIo,
    /// An internal compiler error.
    Internal,
}

impl Status {
    /// The number the process exits with.
    #[must_use]
    pub const fn code(self) -> u8 {
        match self {
            Status::Success => 0,
            Status::Rejected => 1,
            Status::UsageOrIo => 2,
            Status::Internal => 3,
        }
    }
}

/// Runs the command `arguments`, the words after the program's name, with
/// `pipeline` as the compiler, and gives the status to exit with.
///
/// It installs the panic hook of the process, which writes the one line of
/// an internal error and nothing else, and does the work on a thread of its
/// own (see the crate documentation).
pub fn run(arguments: Vec<OsString>, pipeline: Pipeline) -> Status {
    std::panic::set_hook(Box::new(report_panic));
    let worker = std::thread::Builder::new()
        .name("vertex".to_owned())
        .stack_size(STACK_BYTES)
        .spawn(move || command(&arguments, pipeline));
    match worker {
        // The hook has written the line; the unwinding has cleaned up.
        Ok(handle) => handle.join().unwrap_or(Status::Internal),
        Err(error) => {
            report::internal(&format!("cannot start the compiler's thread: {error}"));
            Status::Internal
        }
    }
}

/// The panic hook: one line naming the panic and where it happened.
fn report_panic(info: &PanicHookInfo<'_>) {
    let payload = info.payload();
    let message = payload
        .downcast_ref::<&str>()
        .copied()
        .or_else(|| payload.downcast_ref::<String>().map(String::as_str))
        .unwrap_or("a panic without a message");
    let place = info
        .location()
        .map(|location| format!(" ({}:{})", location.file(), location.line()))
        .unwrap_or_default();
    report::internal(&format!("{message}{place}"));
}

/// Steps 1 to 5 of the crate documentation.
fn command(arguments: &[OsString], pipeline: Pipeline) -> Status {
    match arguments::parse(arguments) {
        Ok(Command::Help) => help(),
        Ok(Command::Check { source }) => check(&source, pipeline),
        Ok(Command::Build { source, output }) => build(&source, &output, pipeline),
        Err(problem) => {
            report::usage(&problem);
            Status::UsageOrIo
        }
    }
}

/// `vertex --help` and `vertex -h`: the usage on standard output.
fn help() -> Status {
    match report::help() {
        Ok(()) => Status::Success,
        Err(error) => {
            report::help_unwritten(&error);
            Status::UsageOrIo
        }
    }
}

/// The source as read, or status 2 after saying why there is none.
fn read(path: &Path) -> Result<Source, Status> {
    source::read(path).map_err(|error| {
        report::unreadable(path, &error);
        Status::UsageOrIo
    })
}

fn check(path: &Path, pipeline: Pipeline) -> Status {
    let text = match read(path) {
        Ok(source) => source.bytes,
        Err(status) => return status,
    };
    match (pipeline.check)(&text) {
        Ok(()) => Status::Success,
        Err(diagnostics) => {
            report::diagnostics(path, &diagnostics);
            Status::Rejected
        }
    }
}

fn build(path: &Path, output: &Path, pipeline: Pipeline) -> Status {
    let Source {
        bytes: text,
        identity,
    } = match read(path) {
        Ok(source) => source,
        Err(status) => return status,
    };
    let image = match (pipeline.build)(&text) {
        Ok(image) => image,
        Err(Failure::Rejected(diagnostics)) => {
            report::diagnostics(path, &diagnostics);
            return Status::Rejected;
        }
        Err(Failure::Internal(text)) => {
            report::internal(&text);
            return Status::Internal;
        }
    };
    match output::write(output, &image, identity) {
        Ok(()) => Status::Success,
        Err(error) => {
            report::unwritable(output, &error);
            Status::UsageOrIo
        }
    }
}
