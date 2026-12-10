//! The command line of specification section 6.1:
//!
//! ```text
//! vertex build <source> -o <output>
//! vertex check <source>
//! ```
//!
//! Read strictly: the words in that order and no others, `-o` the only
//! option and only in its place, and no operand that begins with `-`, so
//! that nothing that looks like an option is taken for a file. A file whose
//! name begins with `-` is named `./-name`. Arguments are bytes: a path
//! need not be UTF-8.
//!
//! Besides the two forms, `vertex --help` and `vertex -h`, each as the only
//! argument, ask for the usage (C2 of ADR-0010). Anywhere else, or with
//! anything after them, they are a usage error like any other word.

use std::ffi::{OsStr, OsString};
use std::os::unix::ffi::OsStrExt;
use std::path::{Path, PathBuf};
use vertex_compiler::diagnostics::escape_path;

/// What the command line asks for.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Command {
    /// `vertex --help` or `vertex -h`, and nothing else.
    Help,
    /// `vertex check <source>`.
    Check {
        /// The source path as given.
        source: PathBuf,
    },
    /// `vertex build <source> -o <output>`.
    Build {
        /// The source path as given.
        source: PathBuf,
        /// The output path as given.
        output: PathBuf,
    },
}

/// Reads the arguments that follow the name of the program.
///
/// # Errors
///
/// What is wrong with the command line, as one line of text for the
/// reader, with every argument it quotes escaped.
pub fn parse(arguments: &[OsString]) -> Result<Command, String> {
    let Some(command) = arguments.first() else {
        return Err("no command given".to_owned());
    };
    let operands = &arguments[1..];
    match command.as_bytes() {
        b"check" => check(operands),
        b"build" => build(operands),
        b"--help" | b"-h" if operands.is_empty() => Ok(Command::Help),
        b"--help" | b"-h" => Err(format!("`{}` takes nothing after it", quoted(command))),
        _ => Err(format!("unknown command `{}`", quoted(command))),
    }
}

fn check(operands: &[OsString]) -> Result<Command, String> {
    match operands {
        [source] => Ok(Command::Check {
            source: operand(source)?,
        }),
        _ => Err("`check` takes one source path".to_owned()),
    }
}

fn build(operands: &[OsString]) -> Result<Command, String> {
    match operands {
        [source, option, output] if option.as_bytes() == b"-o" => Ok(Command::Build {
            source: operand(source)?,
            output: operand(output)?,
        }),
        _ => Err("`build` takes a source path, then `-o` and an output path".to_owned()),
    }
}

/// A path operand, which may not look like an option.
fn operand(argument: &OsStr) -> Result<PathBuf, String> {
    if argument.as_bytes().starts_with(b"-") {
        return Err(format!(
            "`{}` is not a path here: write `./{}` for a file whose name begins with `-`",
            quoted(argument),
            quoted(argument)
        ));
    }
    Ok(PathBuf::from(argument))
}

/// An argument as it may be shown: escaped as a path is in a header.
fn quoted(argument: &OsStr) -> String {
    escape_path(Path::new(argument))
}

#[cfg(test)]
mod tests {
    use super::{Command, parse};
    use std::ffi::OsString;
    use std::os::unix::ffi::OsStringExt;
    use std::path::PathBuf;

    fn arguments(words: &[&str]) -> Vec<OsString> {
        words.iter().map(OsString::from).collect()
    }

    #[test]
    fn the_two_forms_are_read() {
        assert_eq!(
            parse(&arguments(&["check", "a.vtx"])),
            Ok(Command::Check {
                source: PathBuf::from("a.vtx")
            })
        );
        assert_eq!(
            parse(&arguments(&["build", "a.vtx", "-o", "out"])),
            Ok(Command::Build {
                source: PathBuf::from("a.vtx"),
                output: PathBuf::from("out")
            })
        );
    }

    #[test]
    fn help_and_h_alone_ask_for_the_usage() {
        assert_eq!(parse(&arguments(&["--help"])), Ok(Command::Help));
        assert_eq!(parse(&arguments(&["-h"])), Ok(Command::Help));
    }

    #[test]
    fn help_with_anything_after_it_or_after_a_command_is_refused() {
        let refused: [&[&str]; 6] = [
            &["--help", "x"],
            &["-h", "-h"],
            &["--help", ""],
            &["check", "--help"],
            &["build", "-h"],
            &["", "--help"],
        ];
        for line in refused {
            assert!(parse(&arguments(line)).is_err(), "{line:?}");
        }
    }

    #[test]
    fn a_path_of_any_bytes_is_kept_as_given() {
        let source = OsString::from_vec(b"\xff\n.vtx".to_vec());
        let line = vec![OsString::from("check"), source.clone()];

        assert_eq!(
            parse(&line),
            Ok(Command::Check {
                source: PathBuf::from(source)
            })
        );
    }

    #[test]
    fn every_other_line_is_refused_with_one_line_of_text() {
        let refused: [&[&str]; 8] = [
            &[],
            &["check"],
            &["check", "-a"],
            &["build", "a", "-o"],
            &["build", "-a", "-o", "b"],
            &["build", "a", "-o", "-b"],
            &["build", "a", "-x", "b"],
            &["\u{1b}\n"],
        ];
        for line in refused {
            let problem = parse(&arguments(line)).expect_err("refused");

            assert!(
                !problem.contains('\n') && !problem.contains('\u{1b}'),
                "{problem:?}"
            );
        }
    }
}
