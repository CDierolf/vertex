//! Everything the command writes, all of it to standard error.
//!
//! Standard output is never written. A failed write is ignored: standard
//! error may be closed or a pipe whose reader has gone, and neither may
//! panic or change the exit status the command is about to return. A full
//! pipe makes a write wait, as any write to it would. Every line that quotes
//! a path or other text from outside is escaped as specification section
//! 6.2 escapes a header, so each line stays one line and carries no
//! terminal control sequence.

use std::io::{self, BufWriter, Write};
use std::path::Path;
use vertex_compiler::diagnostics::{Diagnostic, escape_message, escape_path};

/// The usage of section 6.1.
const USAGE: [&str; 2] = [
    "usage: vertex build <source> -o <output>",
    "       vertex check <source>",
];

/// Writes `lines`, each followed by a line feed, and stops at the first
/// write that fails.
fn write_lines(lines: impl IntoIterator<Item = String>) {
    let stderr = io::stderr();
    let mut writer = BufWriter::new(stderr.lock());
    for line in lines {
        if writer.write_all(line.as_bytes()).is_err() || writer.write_all(b"\n").is_err() {
            return;
        }
    }
    let _ = writer.flush();
}

/// The header line of each diagnostic, in order (section 6.2).
pub fn diagnostics(source: &Path, diagnostics: &[Diagnostic]) {
    write_lines(
        diagnostics
            .iter()
            .map(|diagnostic| diagnostic.header(source)),
    );
}

/// What is wrong with the command line, then the usage.
pub fn usage(problem: &str) {
    let first = format!("vertex: {}", escape_message(problem));
    write_lines(std::iter::once(first).chain(USAGE.iter().map(|line| (*line).to_owned())));
}

/// The source cannot be read.
pub fn unreadable(source: &Path, error: &io::Error) {
    write_lines([io_line(source, "cannot read the source", error)]);
}

/// The output cannot be written.
pub fn unwritable(output: &Path, error: &io::Error) {
    write_lines([io_line(output, "cannot write the output", error)]);
}

fn io_line(path: &Path, what: &str, error: &io::Error) -> String {
    format!(
        "vertex: {}: {what}: {}",
        escape_path(path),
        escape_message(&error.to_string())
    )
}

/// The one line of an internal error.
pub fn internal(text: &str) {
    write_lines([internal_line(text)]);
}

/// `vertex: internal error: <text>`, escaped onto one line.
pub fn internal_line(text: &str) -> String {
    format!("vertex: internal error: {}", escape_message(text))
}

#[cfg(test)]
mod tests {
    use super::{internal_line, io_line};
    use std::io;
    use std::path::Path;

    #[test]
    fn an_internal_error_is_one_line_whatever_its_text() {
        let line = internal_line("one\ntwo\r\u{1b}[2J\u{2028}\u{202e}three\\");

        assert_eq!(
            line,
            "vertex: internal error: one\\u{a}two\\u{d}\\u{1b}[2J\\u{2028}\\u{202e}three\\"
        );
    }

    #[test]
    fn an_io_error_names_the_path_as_a_header_does() {
        let error = io::Error::other("a reason\nwith a line feed");

        let line = io_line(Path::new("a\\b\n.vtx"), "cannot read the source", &error);

        assert_eq!(
            line,
            "vertex: a\\u{5c}b\\u{a}.vtx: cannot read the source: a reason\\u{a}with a line feed"
        );
    }
}
