//! Writing the executable (specification section 6.1, ADR-0006 O1 to O3).
//!
//! The bytes go to a new temporary file in the destination directory,
//! created executable subject to the umask, and are flushed to it; the file
//! is then renamed over the output path. That rename is the only operation
//! on the output path, so the path names either what it named before or the
//! complete executable, however the process ends. When anything fails the
//! temporary file is removed, on the error path and on the unwinding of a
//! panic alike; that removal is best effort.
//!
//! The temporary file is created with `O_CREAT | O_EXCL`, which fails on
//! any name that exists, a symbolic link included, so it never follows a
//! link planted under its name and never takes over a file of somebody
//! else's. Its name is drawn at random, and a name that exists is replaced
//! by another, a bounded number of times.

use std::collections::hash_map::RandomState;
use std::ffi::OsString;
use std::fs::{self, File, OpenOptions};
use std::hash::{BuildHasher, Hasher};
use std::io::{self, ErrorKind, Write};
use std::os::unix::fs::OpenOptionsExt;
use std::path::{Path, PathBuf};

/// How many names are tried before giving up.
const ATTEMPTS: usize = 64;

/// Writes `bytes` to `output`.
///
/// # Errors
///
/// The first failure: the output path names no file, or the temporary file
/// cannot be created, written, flushed or renamed. The output path is then
/// as it was, and no temporary file is left unless removing it failed.
pub fn write(output: &Path, bytes: &[u8]) -> io::Result<()> {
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
    fs::rename(&temporary.path, output)?;
    temporary.keep();
    Ok(())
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
