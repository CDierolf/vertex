//! The temporary file: its name, what it does with a name that exists, and
//! that it goes away on every way out but a successful rename.

use super::{Temporary, random_names, write};
use std::ffi::OsString;
use std::fs;
use std::os::unix::fs::{PermissionsExt, symlink};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};

/// A fresh directory under the system temporary directory, removed when
/// dropped.
struct Scratch(PathBuf);

impl Scratch {
    fn new() -> Self {
        static MADE: AtomicUsize = AtomicUsize::new(0);
        let name = format!(
            "vertex-cli-unit-{}-{}",
            std::process::id(),
            MADE.fetch_add(1, Ordering::Relaxed)
        );
        let path = std::env::temp_dir().join(name);
        fs::create_dir(&path).expect("a fresh directory");
        Self(path)
    }

    fn names(&self) -> Vec<OsString> {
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

fn named(names: &[&str]) -> impl Iterator<Item = OsString> {
    names
        .iter()
        .map(OsString::from)
        .collect::<Vec<_>>()
        .into_iter()
}

#[test]
fn a_link_planted_under_the_first_name_is_not_followed() {
    let scratch = Scratch::new();
    let target = scratch.0.join("target");
    fs::write(&target, b"not to be touched").expect("a target");
    symlink(&target, scratch.0.join("first")).expect("a planted link");
    symlink(scratch.0.join("nowhere"), scratch.0.join("second")).expect("a dangling link");

    let temporary = Temporary::create(&scratch.0, named(&["first", "second", "third"]))
        .expect("the third name is free");

    assert_eq!(temporary.path, scratch.0.join("third"));
    assert_eq!(fs::read(&target).expect("target"), b"not to be touched");
    assert!(!scratch.0.join("nowhere").exists());
    drop(temporary);
    assert_eq!(scratch.names(), ["first", "second", "target"]);
}

#[test]
fn when_every_name_exists_nothing_is_created() {
    let scratch = Scratch::new();
    fs::write(scratch.0.join("taken"), b"somebody's").expect("a file");
    let names = std::iter::repeat_with(|| OsString::from("taken"));

    let error = Temporary::create(&scratch.0, names)
        .err()
        .expect("no free name");

    assert_eq!(error.kind(), std::io::ErrorKind::AlreadyExists);
    // The present wording, with the number it names.
    assert_eq!(
        error.to_string(),
        "no free name for a temporary file after 64 attempts"
    );
    assert_eq!(scratch.names(), ["taken"]);
    assert_eq!(
        fs::read(scratch.0.join("taken")).expect("taken"),
        b"somebody's"
    );
}

#[test]
fn a_bounded_number_of_names_is_tried() {
    let scratch = Scratch::new();
    let tried = std::cell::Cell::new(0);
    let names = std::iter::repeat_with(|| {
        tried.set(tried.get() + 1);
        OsString::from("taken")
    });
    fs::write(scratch.0.join("taken"), b"").expect("a file");

    let _ = Temporary::create(&scratch.0, names);

    assert_eq!(tried.get(), 64);
}

#[test]
fn an_error_other_than_a_name_that_exists_ends_the_attempts_at_once() {
    let scratch = Scratch::new();
    let locked = scratch.0.join("locked");
    fs::create_dir(&locked).expect("a directory");
    fs::set_permissions(&locked, fs::Permissions::from_mode(0o555)).expect("chmod");
    if fs::write(locked.join("probe"), b"").is_ok() {
        return; // permissions are not enforced, as for root
    }
    let tried = std::cell::Cell::new(0);
    let names = std::iter::repeat_with(|| {
        tried.set(tried.get() + 1);
        OsString::from(format!("name-{}", tried.get()))
    });

    let error = Temporary::create(&locked, names).err().expect("refused");

    assert_eq!(
        error.kind(),
        std::io::ErrorKind::PermissionDenied,
        "{error}"
    );
    assert_eq!(tried.get(), 1);
    fs::set_permissions(&locked, fs::Permissions::from_mode(0o755)).expect("chmod");
}

#[test]
fn the_temporary_file_is_removed_unless_it_is_kept() {
    let scratch = Scratch::new();

    drop(Temporary::create(&scratch.0, named(&["a"])).expect("created"));
    let mut kept = Temporary::create(&scratch.0, named(&["b"])).expect("created");
    kept.keep();
    drop(kept);

    assert_eq!(scratch.names(), ["b"]);
}

#[test]
fn the_temporary_file_is_removed_when_a_panic_unwinds_past_it() {
    let scratch = Scratch::new();

    let unwound = std::panic::catch_unwind(|| {
        let _temporary = Temporary::create(&scratch.0, named(&["a"])).expect("created");
        panic!("a deliberate panic while the temporary file exists");
    });

    assert!(unwound.is_err());
    assert!(scratch.names().is_empty(), "{:?}", scratch.names());
}

#[test]
fn the_file_is_created_with_every_permission_the_umask_allows() {
    let scratch = Scratch::new();
    let output = scratch.0.join("out");

    write(&output, b"\x7fELF").expect("written");

    let mode = fs::metadata(&output).expect("out").permissions().mode();
    // The umask of the test process is not known here; the executable bit
    // of the owner survives every usual one.
    assert_eq!(mode & 0o100, 0o100, "{mode:o}");
    assert_eq!(fs::read(&output).expect("out"), b"\x7fELF");
    assert_eq!(scratch.names(), ["out"]);
}

#[test]
fn an_output_that_names_no_file_creates_nothing() {
    for output in ["", "/", "a/..", "."] {
        let error = write(Path::new(output), b"x").expect_err(output);

        assert_eq!(error.kind(), std::io::ErrorKind::InvalidInput, "{output:?}");
    }
}

#[test]
fn a_failed_rename_leaves_no_temporary_file() {
    let scratch = Scratch::new();
    fs::create_dir(scratch.0.join("out")).expect("a directory as the output");

    write(&scratch.0.join("out"), b"x").expect_err("a file is not renamed over a directory");

    assert_eq!(scratch.names(), ["out"]);
}

#[test]
fn random_names_are_hidden_and_differ() {
    let names: Vec<OsString> = random_names().take(1_000).collect();
    let mut sorted = names.clone();
    sorted.sort();
    sorted.dedup();

    assert_eq!(sorted.len(), names.len());
    // Every name, not only the first: about one in sixteen has a leading
    // zero digit, which must still be written.
    let prefix = format!(".vertex-{}-", std::process::id());
    for name in &names {
        let name = name.to_str().expect("ASCII");
        let digits = name
            .strip_prefix(&prefix)
            .and_then(|rest| rest.strip_suffix(".tmp"))
            .unwrap_or_else(|| panic!("{name}"));
        assert_eq!(digits.len(), 16, "{name}");
        assert!(
            digits
                .bytes()
                .all(|byte| matches!(byte, b'0'..=b'9' | b'a'..=b'f')),
            "{name}"
        );
    }
}
