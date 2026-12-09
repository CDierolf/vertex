//! Reading the source file.
//!
//! The command reads at most one byte more than
//! [`MAX_SOURCE_BYTES`](vertex_compiler::lexer::MAX_SOURCE_BYTES): that is
//! all the decoding phase looks at to reject a source that is too long
//! (specification section 6.2, ADR-0009 Z3), so the size of what is read is
//! bounded before any stage runs, whatever the file is, and a source that
//! never ends is rejected all the same. The length that counts is that of
//! what was read, not a size the file system reports.

use std::fs::File;
use std::io::{self, Read};
use std::path::Path;
use vertex_compiler::lexer::MAX_SOURCE_BYTES;

/// The most bytes read from a source: one more than a source may have.
const READ_AT_MOST: usize = MAX_SOURCE_BYTES + 1;

/// The first [`READ_AT_MOST`] bytes of the file at `path`, or all of it
/// when it is shorter.
///
/// # Errors
///
/// The error of opening or reading: the file does not exist, may not be
/// read, or is a directory.
pub fn read(path: &Path) -> io::Result<Vec<u8>> {
    read_from(File::open(path)?)
}

/// The first [`READ_AT_MOST`] bytes of `input`.
fn read_from(input: impl Read) -> io::Result<Vec<u8>> {
    let mut bytes = Vec::new();
    let limit = u64::try_from(READ_AT_MOST).map_err(io::Error::other)?;
    input.take(limit).read_to_end(&mut bytes)?;
    Ok(bytes)
}

#[cfg(test)]
mod tests {
    use super::{READ_AT_MOST, read_from};
    use std::io::{self, Read};

    /// An endless input that counts what is taken from it.
    struct Endless {
        taken: usize,
    }

    impl Read for Endless {
        fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
            buffer.fill(b' ');
            self.taken += buffer.len();
            Ok(buffer.len())
        }
    }

    #[test]
    fn at_most_one_byte_more_than_the_limit_is_read() {
        let mut endless = Endless { taken: 0 };

        let bytes = read_from(&mut endless).expect("read");

        assert_eq!(bytes.len(), 16_777_217);
        assert_eq!(bytes.len(), READ_AT_MOST);
        assert!(endless.taken <= READ_AT_MOST, "{}", endless.taken);
    }

    #[test]
    fn a_shorter_input_is_read_whole() {
        let bytes = read_from(&b"fn main() -> i64 { return 0 }"[..]).expect("read");

        assert_eq!(bytes, b"fn main() -> i64 { return 0 }");
    }
}
