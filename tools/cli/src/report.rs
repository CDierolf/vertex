//! Everything the command writes: the usage of `--help` and `-h` to
//! standard output, and everything else to standard error.
//!
//! Standard output is written only for `--help` and `-h` (section 6.1, C2
//! of ADR-0010), and there the usage is the whole of what was asked for, so
//! a write that fails is reported and gives status 2. On standard error a
//! failed write is ignored: it may be closed or a pipe whose reader has
//! gone, and neither may panic or change the exit status the command is
//! about to return (section 6.3). So standard error is written through
//! [`io::stderr`], which reports `EBADF` as success: with standard error
//! open only for reading, the lines are lost and the status is the same,
//! which is what section 6.3 (C13) asks. A full pipe makes a write wait, as any
//! write to it would. Every line that quotes a path or other text from
//! outside is escaped as specification section 6.2 escapes a header, so
//! each line stays one line and carries no terminal control sequence.
//!
//! At most [`MAX_HEADERS`] diagnostics of a source are written, then one
//! line that says how many were left out (C6 of ADR-0010).

use std::fs::File;
use std::io::{self, BufWriter, Write};
use std::os::fd::AsFd;
use std::path::Path;
use vertex_compiler::diagnostics::{Diagnostic, escape_message, escape_path};

/// The usage of section 6.1.
const USAGE: [&str; 2] = [
    "usage: vertex build <source> -o <output>",
    "       vertex check <source>",
];

/// The most diagnostic headers written for one source (C6 of ADR-0010).
/// Section 6.2 requires the first; this number is a judgment, not part of
/// the specification.
pub const MAX_HEADERS: usize = 100;

/// Writes `lines` to standard error, each followed by a line feed, and
/// stops at the first write that fails.
fn write_lines(lines: impl IntoIterator<Item = String>) {
    write_lines_to(io::stderr().lock(), lines);
}

/// [`write_lines`] to any `writer`.
fn write_lines_to(writer: impl Write, lines: impl IntoIterator<Item = String>) {
    let mut writer = BufWriter::new(writer);
    for line in lines {
        if writer.write_all(line.as_bytes()).is_err() || writer.write_all(b"\n").is_err() {
            return;
        }
    }
    let _ = writer.flush();
}

/// The header line of each diagnostic, in order (section 6.2), at most
/// [`MAX_HEADERS`] of them, then one line with the number left out.
pub fn diagnostics(source: &Path, diagnostics: &[Diagnostic]) {
    write_lines(capped(source, diagnostics));
}

/// The lines [`diagnostics`] writes. Only the headers written are made.
fn capped<'a>(
    source: &'a Path,
    diagnostics: &'a [Diagnostic],
) -> impl Iterator<Item = String> + 'a {
    let headers = diagnostics
        .iter()
        .take(MAX_HEADERS)
        .map(move |diagnostic| diagnostic.header(source));
    let left_out = diagnostics.len().saturating_sub(MAX_HEADERS);
    headers.chain((left_out > 0).then(|| left_out_line(left_out)))
}

/// The line after the last header written when `count` more were found.
/// It is one of the lines of C5: wording not normative, escaped.
fn left_out_line(count: usize) -> String {
    let noun = if count == 1 { "error" } else { "errors" };
    let text = format!("{count} more {noun} not shown");
    format!("vertex: {}", escape_message(&text))
}

/// What is wrong with the command line, then the usage.
pub fn usage(problem: &str) {
    let first = format!("vertex: {}", escape_message(problem));
    write_lines(std::iter::once(first).chain(USAGE.iter().map(|line| (*line).to_owned())));
}

/// The usage, on standard output, for `--help` and `-h`.
///
/// It is written through a duplicate of descriptor 1 held as a [`File`], not
/// through [`io::stdout`], whose writes report `EBADF` as success. With standard
/// output open only for reading, that would give status 0 for a usage that was
/// not written, where C2 of ADR-0010 requires status 2. Its "0 or 2" is only for
/// a standard output closed when the command starts. There the runtime or the
/// start has put `/dev/null`, or the start a placeholder that refuses writes, in
/// its place; it stays closed where `poll` failed and `fcntl` was refused for it
/// (RFC-0006). Nothing else writes to standard output, so nothing waits in the
/// buffer of `Stdout` to come before or after the usage.
///
/// # Errors
///
/// Descriptor 1 cannot be duplicated, as when the process has as many
/// descriptors open as it may; or the first write or flush that fails:
/// standard output is open only for reading, a pipe whose reader has gone,
/// a full device, or a file that may not grow.
pub fn help() -> io::Result<()> {
    let standard_output = io::stdout().as_fd().try_clone_to_owned()?;
    help_to(File::from(standard_output))
}

/// [`help`] to any `writer`, flushed.
fn help_to(mut writer: impl Write) -> io::Result<()> {
    let text: String = USAGE.iter().map(|line| format!("{line}\n")).collect();
    writer.write_all(text.as_bytes())?;
    writer.flush()
}

/// The usage could not be written to standard output.
pub fn help_unwritten(error: &io::Error) {
    write_lines([help_unwritten_line(error)]);
}

fn help_unwritten_line(error: &io::Error) -> String {
    format!(
        "vertex: cannot write the usage: {}",
        escape_message(&error.to_string())
    )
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
    use super::{
        MAX_HEADERS, capped, help_to, help_unwritten_line, internal_line, io_line, write_lines_to,
    };
    use std::io::{self, Write};
    use std::path::Path;
    use vertex_compiler::diagnostics::{Diagnostic, Kind, Position};

    /// `count` diagnostics, the n-th at line n.
    fn found(count: usize) -> Vec<Diagnostic> {
        (1..=count)
            .map(|line| Diagnostic::new(Kind::InvalidToken, Position { line, column: 1 }, "m"))
            .collect()
    }

    #[test]
    fn at_most_a_hundred_headers_are_written_then_the_number_left_out() {
        // Written by hand from C6: 100 headers, then one line, only when
        // more than 100 were found.
        let cases: [(usize, usize, Option<&str>); 7] = [
            (0, 0, None),
            (1, 1, None),
            (99, 99, None),
            (100, 100, None),
            (101, 100, Some("vertex: 1 more error not shown")),
            (102, 100, Some("vertex: 2 more errors not shown")),
            (250, 100, Some("vertex: 150 more errors not shown")),
        ];
        for (count, headers, closing) in cases {
            let lines: Vec<String> = capped(Path::new("a.vtx"), &found(count)).collect();

            assert_eq!(
                lines.len(),
                headers + usize::from(closing.is_some()),
                "{count}"
            );
            for (index, line) in lines.iter().take(headers).enumerate() {
                let start = format!("a.vtx:{}:1: error[invalid-token]: ", index + 1);
                assert!(line.starts_with(&start), "{count}: {line:?}");
            }
            assert_eq!(lines.get(headers).map(String::as_str), closing, "{count}");
        }
        assert_eq!(MAX_HEADERS, 100);
    }

    #[test]
    fn the_usage_is_the_two_forms_on_two_lines() {
        let mut written = Vec::new();

        help_to(&mut written).expect("written");

        assert_eq!(
            written,
            b"usage: vertex build <source> -o <output>\n       vertex check <source>\n"
        );
    }

    #[test]
    fn a_usage_that_cannot_be_written_is_an_error() {
        let error = help_to(Refusing::default()).expect_err("refused");

        assert_eq!(error.kind(), io::ErrorKind::BrokenPipe);
        assert_eq!(
            help_unwritten_line(&io::Error::other("full\non two lines")),
            "vertex: cannot write the usage: full\\u{a}on two lines"
        );
    }

    #[test]
    fn a_usage_whose_flush_fails_is_an_error() {
        // A writer that keeps what it is given and fails only when flushed,
        // as a buffered standard output on a full device would: the
        // failure is the usage's, not lost when the buffer is dropped.
        struct FailsWhenFlushed;

        impl Write for FailsWhenFlushed {
            fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
                Ok(bytes.len())
            }

            fn flush(&mut self) -> io::Result<()> {
                Err(io::Error::other("no space left when flushed"))
            }
        }

        let error = help_to(FailsWhenFlushed).expect_err("the flush fails");

        assert_eq!(error.to_string(), "no space left when flushed");
    }

    /// A writer that refuses every write, as a closed standard error or a
    /// pipe without a reader does, and counts them.
    #[derive(Default)]
    struct Refusing {
        writes: usize,
    }

    impl Write for Refusing {
        fn write(&mut self, _: &[u8]) -> io::Result<usize> {
            self.writes += 1;
            Err(io::ErrorKind::BrokenPipe.into())
        }

        fn flush(&mut self) -> io::Result<()> {
            Ok(())
        }
    }

    #[test]
    fn every_line_is_written_with_a_line_feed() {
        let mut written = Vec::new();

        write_lines_to(
            &mut written,
            ["one".to_owned(), String::new(), "three".to_owned()],
        );

        assert_eq!(written, b"one\n\nthree\n");
    }

    #[test]
    fn writing_stops_at_the_first_write_that_fails() {
        // 10,000 lines of 100 bytes fill the buffer about 120 times; going
        // on after the first failure would try once for each line after it.
        let mut refusing = Refusing::default();

        write_lines_to(&mut refusing, (0..10_000).map(|n| format!("{n:>99}")));

        assert!(refusing.writes <= 2, "{} writes", refusing.writes);
    }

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
