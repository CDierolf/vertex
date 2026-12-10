//! The `vertex` command. Everything it does is in the library of this
//! package, `vertex_cli`; see its documentation.

use std::process::ExitCode;

fn main() -> ExitCode {
    vertex_xfsz::ignore_file_size_signal();
    let arguments = std::env::args_os().skip(1).collect();
    let status = vertex_cli::run(arguments, vertex_cli::Pipeline::VERTEX);
    ExitCode::from(status.code())
}
