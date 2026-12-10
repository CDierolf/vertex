//! The files the rules read: every Rust source and every manifest below the
//! repository's root, except under the root's `target/` and `.git/`.
//!
//! Only those two directories, directly at the root, are left out. A
//! `target/` or `.git/` deeper down is read like any other directory, so
//! that a Rust source cannot hide in one (the reviewer of `1c1f464`'s a04).
//!
//! Every symbolic link below the root is a finding, whatever it leads to,
//! and nothing is read through one: rustc and Cargo follow links, and a
//! rule that matches paths by name, such as item 3's on `.cargo/`, would
//! not see what a link named `.cargo` leads to (the reviewer of `6be7420`'s
//! R61-3). The repository tracks none. A source or manifest that is not a
//! regular file, a FIFO for one, is a finding and is not opened, so the walk
//! cannot block. A directory that cannot be read is a finding, and so is a
//! name that is not UTF-8.

use super::Finding;
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;

/// The directories at the root that are not read.
const SKIPPED: [&str; 2] = ["target", ".git"];

/// What the rules read.
#[derive(Debug, Default)]
pub struct Repository {
    /// Every `.rs` file, by its path relative to the root with `/` between
    /// components, read as UTF-8, a byte that is not replaced.
    pub sources: BTreeMap<String, String>,
    /// Every `Cargo.toml`, the same way.
    pub manifests: BTreeMap<String, String>,
    /// Every entry below the root, files, directories and links, but those
    /// below the root's `target/` and `.git/`.
    pub paths: BTreeSet<String>,
    /// What the walk itself refuses.
    pub walk_findings: Vec<Finding>,
}

fn is_source(path: &str) -> bool {
    path.ends_with(".rs")
}

fn is_manifest(path: &str) -> bool {
    path == "Cargo.toml" || path.ends_with("/Cargo.toml")
}

impl Repository {
    /// A repository of `files`, each a path relative to the root and its
    /// text, held in memory.
    pub fn of(files: &[(&str, &str)]) -> Self {
        let mut repository = Self::default();
        for (path, text) in files {
            repository.add((*path).to_owned(), (*text).to_owned());
        }
        repository
    }

    /// The repository these tests are in: two directories above this
    /// package's manifest, where the workspace's `Cargo.toml` is.
    pub fn of_this_repository() -> Self {
        let package = Path::new(env!("CARGO_MANIFEST_DIR"));
        let root = package
            .join("../..")
            .canonicalize()
            .unwrap_or_else(|error| panic!("the root above {}: {error}", package.display()));
        let manifest = fs::read_to_string(root.join("Cargo.toml")).unwrap_or_default();
        assert!(
            Self::is_workspace_root(&manifest),
            "{} is not the workspace's root: its Cargo.toml has no [workspace]",
            root.display()
        );
        Self::load(&root)
    }

    /// Whether `manifest`, a `Cargo.toml`'s text, has a `[workspace]` line,
    /// as the root of this repository's has.
    pub fn is_workspace_root(manifest: &str) -> bool {
        manifest.lines().any(|line| line.trim() == "[workspace]")
    }

    /// Reads the repository at `root`.
    pub fn load(root: &Path) -> Self {
        let mut repository = Self::default();
        let Ok(root) = root.canonicalize() else {
            repository.refuse("", "the root cannot be resolved");
            return repository;
        };
        let mut directories = vec![String::new()];
        while let Some(directory) = directories.pop() {
            for name in repository.entries(&root, &directory) {
                if directory.is_empty() && SKIPPED.contains(&name.as_str()) {
                    continue;
                }
                let path = if directory.is_empty() {
                    name
                } else {
                    format!("{directory}/{name}")
                };
                if repository.visit(&root, &path) {
                    directories.push(path);
                }
            }
        }
        repository
    }

    fn refuse(&mut self, place: &str, what: &str) {
        self.walk_findings
            .push(Finding::new(place, format!("the walk: {what}")));
    }

    fn add(&mut self, path: String, text: String) {
        if is_source(&path) {
            self.sources.insert(path.clone(), text);
        } else if is_manifest(&path) {
            self.manifests.insert(path.clone(), text);
        }
        self.paths.insert(path);
    }

    /// The names in `directory`, in the order the system gives them, or
    /// none and a finding. Their order changes only the order of findings.
    /// A name that is not UTF-8 is a finding, under its lossy form, and is
    /// not visited: read under that form, it could be another file's name
    /// (the implementing step's survey of round four, w05c).
    fn entries(&mut self, root: &Path, directory: &str) -> Vec<String> {
        let read = fs::read_dir(root.join(directory)).and_then(|reader| {
            reader
                .map(|entry| entry.map(|entry| entry.file_name()))
                .collect::<Result<Vec<_>, _>>()
        });
        match read {
            Ok(names) => names
                .into_iter()
                .filter_map(|name| match name.into_string() {
                    Ok(name) => Some(name),
                    Err(name) => {
                        let lossy = name.to_string_lossy();
                        let path = if directory.is_empty() {
                            lossy.into_owned()
                        } else {
                            format!("{directory}/{lossy}")
                        };
                        self.refuse(&path, "a name that is not UTF-8");
                        None
                    }
                })
                .collect(),
            Err(error) => {
                self.refuse(directory, &format!("the directory cannot be read: {error}"));
                Vec::new()
            }
        }
    }

    /// Reads the entry at `path` if it is to be read, and says whether it is
    /// a directory to walk.
    fn visit(&mut self, root: &Path, path: &str) -> bool {
        let full = root.join(path);
        let metadata = match fs::symlink_metadata(&full) {
            Ok(metadata) => metadata,
            Err(error) => {
                self.refuse(path, &format!("cannot be examined: {error}"));
                return false;
            }
        };
        self.paths.insert(path.to_owned());
        if metadata.file_type().is_symlink() {
            self.refuse(path, "a symbolic link, which rustc and Cargo would follow");
            return false;
        }
        if metadata.is_dir() {
            return true;
        }
        if is_source(path) || is_manifest(path) {
            self.read(path, &full);
        }
        false
    }

    /// Reads the source or manifest at `path`, whose file is `file`.
    fn read(&mut self, path: &str, file: &Path) {
        match fs::symlink_metadata(file) {
            Ok(metadata) if metadata.is_file() => {}
            Ok(_) => {
                self.refuse(path, "a source or manifest that is not a regular file");
                return;
            }
            Err(error) => {
                self.refuse(path, &format!("cannot be examined: {error}"));
                return;
            }
        }
        match fs::read(file) {
            Ok(bytes) => {
                let text = String::from_utf8_lossy(&bytes).into_owned();
                self.add(path.to_owned(), text);
            }
            Err(error) => self.refuse(path, &format!("cannot be read: {error}")),
        }
    }
}
