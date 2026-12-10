//! Reading the source file.
//!
//! The command reads at most one byte more than
//! [`MAX_SOURCE_BYTES`](vertex_compiler::lexer::MAX_SOURCE_BYTES): that is
//! all the decoding phase looks at to reject a source that is too long
//! (specification section 6.2, ADR-0009 Z3), so the size of what is read is
//! bounded before any stage runs, whatever the file is, and a source that
//! never ends is rejected all the same. The length that counts is that of
//! what was read, not a size the file system reports.
//!
//! It also keeps which file the source was read from: the device and inode
//! of the open file, taken from the handle that is read and not from the
//! path, so that `build` can refuse to replace it (section 6.1, C8 of
//! ADR-0010). Through `/dev/stdin` that is the file standard input is open
//! on, and for a pipe it is the pipe.

use std::fs::{File, Metadata};
use std::io::{self, Read};
use std::os::unix::fs::MetadataExt;
use std::path::Path;
use vertex_compiler::lexer::MAX_SOURCE_BYTES;

/// The most bytes read from a source: one more than a source may have.
const READ_AT_MOST: usize = MAX_SOURCE_BYTES + 1;

/// Which file something is: its device and inode, as `test -ef` compares
/// two files.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Identity {
    device: u64,
    inode: u64,
}

impl Identity {
    /// The identity of the file `metadata` describes.
    pub fn of(metadata: &Metadata) -> Self {
        Self {
            device: metadata.dev(),
            inode: metadata.ino(),
        }
    }
}

/// A source as it was read.
#[derive(Debug)]
pub struct Source {
    /// The first [`READ_AT_MOST`] bytes, or all of them.
    pub bytes: Vec<u8>,
    /// The file they were read from.
    pub identity: Identity,
}

/// The first [`READ_AT_MOST`] bytes of the file at `path`, or all of it
/// when it is shorter, and which file that is.
///
/// # Errors
///
/// The error of opening, examining or reading the open file: the file does
/// not exist, may not be read, or is a directory. Examining an open file
/// (`fstat`) fails only when the system cannot answer, as for want of
/// memory; the source is then unreadable, for `check` and `build` alike.
pub fn read(path: &Path) -> io::Result<Source> {
    let file = File::open(path)?;
    let identity = Identity::of(&file.metadata()?);
    let bytes = read_from(file)?;
    Ok(Source { bytes, identity })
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
    use super::{Identity, READ_AT_MOST, read, read_from};
    use std::fs;
    use std::io::{self, Read};
    use std::os::unix::fs::{MetadataExt, symlink};

    #[test]
    fn an_identity_is_the_device_that_holds_the_file_and_its_inode() {
        // `test -ef` compares `st_dev` and `st_ino`: the device of the file
        // system that holds the file, not the device a device node stands
        // for (`st_rdev`), and the inode. A regular file has an `st_rdev`
        // of 0 and an `st_dev` that is not, so taking either half wrongly
        // gives another identity here.
        let file = concat!(env!("CARGO_MANIFEST_DIR"), "/Cargo.toml");
        let metadata = fs::metadata(file).expect("this package's manifest");
        assert_ne!(metadata.dev(), 0, "a device number to tell apart");
        assert_ne!(metadata.dev(), metadata.rdev(), "{file}");

        assert_eq!(
            Identity::of(&metadata),
            Identity {
                device: metadata.dev(),
                inode: metadata.ino()
            }
        );
        // Both halves count: the same inode on another device, or another
        // inode on the same device, is another file.
        let one = Identity {
            device: 1,
            inode: 7,
        };
        assert_ne!(
            one,
            Identity {
                device: 2,
                inode: 7
            }
        );
        assert_ne!(
            one,
            Identity {
                device: 1,
                inode: 8
            }
        );
    }

    #[test]
    fn the_identity_is_that_of_the_file_read_by_any_name() {
        let directory =
            std::env::temp_dir().join(format!("vertex-cli-unit-source-{}", std::process::id()));
        fs::create_dir(&directory).expect("a fresh directory");
        let path = directory.join("a.vtx");
        fs::write(&path, b"fn main").expect("a source");
        fs::hard_link(&path, directory.join("hard")).expect("a hard link");
        symlink("a.vtx", directory.join("soft")).expect("a link");
        fs::write(directory.join("other"), b"fn main").expect("another file");
        let of = |name: &str| Identity::of(&fs::metadata(directory.join(name)).expect(name));

        let source = read(&path).expect("read");

        assert_eq!(source.bytes, b"fn main");
        assert_eq!(source.identity, of("a.vtx"));
        assert_eq!(
            read(&directory.join("hard")).expect("hard").identity,
            of("a.vtx")
        );
        assert_eq!(
            read(&directory.join("soft")).expect("soft").identity,
            of("a.vtx")
        );
        assert_ne!(source.identity, of("other"));
        fs::remove_dir_all(&directory).expect("removed");
    }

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
