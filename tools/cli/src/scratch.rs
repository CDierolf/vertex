//! A directory of its own for a unit test, removed when dropped.

use std::ffi::OsString;
use std::fs;
use std::hash::{BuildHasher, Hasher, RandomState};
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};

/// A fresh directory under the system temporary directory, removed with
/// everything in it when dropped, also when the test that made it fails.
///
/// Its name holds the process, a counter and a hash keyed at random by
/// [`RandomState`]. So a directory left by an earlier run whose process
/// number has come round again is not met, and creating it, which fails if
/// it exists, does not fail for that.
pub(crate) struct Scratch(pub(crate) PathBuf);

impl Scratch {
    /// Creates the directory. `label` says which tests it is for.
    pub(crate) fn new(label: &str) -> Self {
        static MADE: AtomicUsize = AtomicUsize::new(0);
        let random = RandomState::new().build_hasher().finish();
        let name = format!(
            "vertex-cli-unit-{label}-{}-{}-{random:016x}",
            std::process::id(),
            MADE.fetch_add(1, Ordering::Relaxed)
        );
        let path = std::env::temp_dir().join(name);
        fs::create_dir(&path).expect("a fresh directory");
        Self(path)
    }

    /// The names in the directory, sorted.
    pub(crate) fn names(&self) -> Vec<OsString> {
        let mut names: Vec<OsString> = fs::read_dir(&self.0)
            .expect("the directory")
            .map(|entry| entry.expect("an entry").file_name())
            .collect();
        names.sort();
        names
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}
