//! Writing the executable (specification section 6.1, ADR-0006 O1 to O3,
//! C8 and C9 of ADR-0010).
//!
//! The bytes go to a new temporary file in the destination directory,
//! created executable subject to the umask, and are flushed to it. Just
//! before the rename, the command looks at what the output path names, and
//! refuses to replace it if it is the source (C8) or is not a regular file
//! (C9); otherwise the file is renamed over the output path. Looking and
//! that rename are the only operations on the output path, so the path
//! names either what it named before or the complete executable, however
//! the process ends. When anything fails or is refused the temporary file
//! is removed, on the error path and on the unwinding of a panic alike;
//! that removal is best effort.
//!
//! Looking is one `stat`, which follows symbolic links. What it finds
//! decides, whether the output path is a link or not:
//! - the file the source was read from, the same device and inode: refused;
//! - anything but a regular file (a directory, a FIFO, a socket, a device):
//!   refused;
//! - a regular file: replaced; a link to one is replaced itself, and the
//!   file it names is left alone;
//! - nothing, because nothing is there or a link leads nowhere: replaced,
//!   the link itself.
//!
//! Only when the `stat` fails for another reason is there a second look, an
//! `lstat` of the output path's own entry (C18 of ADR-0010, proposed):
//! - a link, which cannot be followed (a loop, a directory that may not be
//!   searched, a regular file on the way): replaced, the link itself (C9);
//! - nothing: replaced, as above;
//! - an entry that is not a link: judged as the `stat` would have judged
//!   it;
//! - an entry that cannot be examined either: refused, since what it is
//!   cannot be told.
//!
//! Looking and renaming are two steps, and nothing makes them one: what
//! another process puts at the output path in between is what the rename
//! acts on. The look guards against a mistake on the command line, not
//! against a process that can write the destination directory (section
//! 6.1).
//!
//! The temporary file is created with `O_CREAT | O_EXCL`, which fails on
//! any name that exists, a symbolic link included, so it never follows a
//! link planted under its name and never takes over a file of somebody
//! else's. Its name is drawn at random, and a name that exists is replaced
//! by another, a bounded number of times.

use crate::source::Identity;
use std::collections::hash_map::RandomState;
use std::ffi::OsString;
use std::fs::{self, File, FileType, Metadata, OpenOptions};
use std::hash::{BuildHasher, Hasher};
use std::io::{self, ErrorKind, Write};
use std::os::unix::fs::{FileTypeExt, OpenOptionsExt};
use std::path::{Path, PathBuf};

/// How many names are tried before giving up.
const ATTEMPTS: usize = 64;

/// Writes `bytes` to `output`, unless `output` names the file `source`
/// or something that is not a regular file.
///
/// # Errors
///
/// The first failure: the output path names no file; the temporary file
/// cannot be created, written or flushed; what the output path names may
/// not be replaced, or its own entry cannot be examined; or the rename
/// fails. The output path is then as it was,
/// and no temporary file is left unless removing it failed.
pub fn write(output: &Path, bytes: &[u8], source: Identity) -> io::Result<()> {
    if output.file_name().is_none() {
        return Err(io::Error::new(
            ErrorKind::InvalidInput,
            "the output path names no file",
        ));
    }
    let directory = match output.parent() {
        Some(parent) if !parent.as_os_str().is_empty() => parent,
        _ => Path::new("."),
    };
    let mut temporary = Temporary::create(directory, random_names())?;
    temporary.file.write_all(bytes)?;
    temporary.file.sync_all()?;
    look(output, source)?;
    fs::rename(&temporary.path, output)?;
    temporary.keep();
    Ok(())
}

/// Looks at what `output` names, links followed, and refuses what may not
/// be replaced: the file `source` (C8), anything but a regular file (C9),
/// and an entry that cannot be examined (C18, proposed). See [`decide`].
fn look(output: &Path, source: Identity) -> io::Result<()> {
    decide(
        fs::metadata(output),
        || fs::symlink_metadata(output),
        source,
    )
}

/// What the look decides, from what `stat` found (`named`, links
/// followed) and, only when that failed for a reason other than that
/// nothing is there, from what `lstat` finds (`entry`, the output path's
/// own entry):
/// - `stat` found something: [`judge`] it;
/// - `stat` found nothing (`NotFound`): nothing is there, or a link leads
///   nowhere; either is replaced, so there is no second look;
/// - `stat` failed otherwise, and the entry is a link: following it failed
///   (a loop, a directory that may not be searched, a regular file on the
///   way), and the link is replaced (C9);
/// - the entry is gone (`NotFound`): nothing is there to replace;
/// - the entry is there and is not a link: something changed between the
///   two looks, or the first failed for a moment; it is judged by what the
///   second look shows, by the same rules;
/// - the entry cannot be examined either: what the output path names cannot
///   be told, so it is refused (C18).
fn decide(
    named: io::Result<Metadata>,
    entry: impl FnOnce() -> io::Result<Metadata>,
    source: Identity,
) -> io::Result<()> {
    match named {
        Ok(named) => judge(&named, source),
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(()),
        Err(_) => match entry() {
            Ok(entry) if entry.file_type().is_symlink() => Ok(()),
            Ok(entry) => judge(&entry, source),
            Err(error) if error.kind() == ErrorKind::NotFound => Ok(()),
            Err(error) => Err(refused(format!("it cannot be examined: {error}"))),
        },
    }
}

/// Refuses what `metadata` describes if it is the file `source` (C8) or
/// anything but a regular file (C9).
fn judge(metadata: &Metadata, source: Identity) -> io::Result<()> {
    if Identity::of(metadata) == source {
        return Err(refused("it is the source file"));
    }
    if !metadata.is_file() {
        return Err(refused(not_regular(metadata.file_type())));
    }
    Ok(())
}

/// Why something that is not a regular file is not replaced.
fn not_regular(kind: FileType) -> &'static str {
    if kind.is_dir() {
        "it is a directory, not a regular file"
    } else if kind.is_fifo() {
        "it is a FIFO, not a regular file"
    } else if kind.is_socket() {
        "it is a socket, not a regular file"
    } else if kind.is_char_device() || kind.is_block_device() {
        "it is a device, not a regular file"
    } else {
        "it is not a regular file"
    }
}

/// The error of an output that `build` does not replace: section 6.1 does
/// not let it (C8, C9), or its own entry cannot be examined, which is a
/// failure to write the output under section 6.3 (C18).
fn refused(reason: impl Into<String>) -> io::Error {
    io::Error::new(ErrorKind::AlreadyExists, reason.into())
}

/// A temporary file that is removed when it is dropped, unless it is kept.
struct Temporary {
    path: PathBuf,
    file: File,
    is_kept: bool,
}

impl Temporary {
    /// Creates a new file in `directory` under the first of `names` that
    /// does not exist, with mode 0777 less the umask.
    fn create(directory: &Path, names: impl Iterator<Item = OsString>) -> io::Result<Self> {
        for name in names.take(ATTEMPTS) {
            let path = directory.join(name);
            let created = OpenOptions::new()
                .write(true)
                .create_new(true)
                .mode(0o777)
                .open(&path);
            match created {
                Ok(file) => {
                    return Ok(Self {
                        path,
                        file,
                        is_kept: false,
                    });
                }
                Err(error) if error.kind() == ErrorKind::AlreadyExists => {}
                Err(error) => return Err(error),
            }
        }
        Err(io::Error::new(
            ErrorKind::AlreadyExists,
            format!("no free name for a temporary file after {ATTEMPTS} attempts"),
        ))
    }

    /// Stops the file from being removed: it has been renamed, and its
    /// name may now be somebody else's.
    fn keep(&mut self) {
        self.is_kept = true;
    }
}

impl Drop for Temporary {
    fn drop(&mut self) {
        if !self.is_kept {
            let _ = fs::remove_file(&self.path);
        }
    }
}

/// Names of the form `.vertex-<process>-<16 hexadecimal digits>.tmp`, the
/// digits a hash keyed by a new [`RandomState`] each time: the standard
/// library takes its keys from the operating system once for each thread
/// and changes them for every new one.
fn random_names() -> impl Iterator<Item = OsString> {
    let process = std::process::id();
    std::iter::repeat_with(move || {
        let mut hasher = RandomState::new().build_hasher();
        hasher.write_u32(process);
        OsString::from(format!(".vertex-{process}-{:016x}.tmp", hasher.finish()))
    })
}

#[cfg(test)]
mod tests;
