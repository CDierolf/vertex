//! The temporary file: its name, what it does with a name that exists, and
//! that it goes away on every way out but a successful rename. The look
//! before the rename: what it refuses (C8, C9, C18) and what it lets
//! through.

use super::{Temporary, decide, random_names, write};
use crate::scratch::Scratch;
use crate::source::Identity;
use std::ffi::OsString;
use std::fs::{self, Metadata};
use std::io;
use std::os::fd::{AsRawFd, OwnedFd};
use std::os::unix::fs::{FileTypeExt, PermissionsExt, symlink};
use std::os::unix::net::UnixListener;
use std::path::{Path, PathBuf};

fn named(names: &[&str]) -> impl Iterator<Item = OsString> {
    names
        .iter()
        .map(OsString::from)
        .collect::<Vec<_>>()
        .into_iter()
}

#[test]
fn a_link_planted_under_the_first_name_is_not_followed() {
    let scratch = Scratch::new("output");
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
    let scratch = Scratch::new("output");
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
    let scratch = Scratch::new("output");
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
    let scratch = Scratch::new("output");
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
    let scratch = Scratch::new("output");

    drop(Temporary::create(&scratch.0, named(&["a"])).expect("created"));
    let mut kept = Temporary::create(&scratch.0, named(&["b"])).expect("created");
    kept.keep();
    drop(kept);

    assert_eq!(scratch.names(), ["b"]);
}

#[test]
fn the_temporary_file_is_removed_when_a_panic_unwinds_past_it() {
    let scratch = Scratch::new("output");

    let unwound = std::panic::catch_unwind(|| {
        let _temporary = Temporary::create(&scratch.0, named(&["a"])).expect("created");
        panic!("a deliberate panic while the temporary file exists");
    });

    assert!(unwound.is_err());
    assert!(scratch.names().is_empty(), "{:?}", scratch.names());
}

#[test]
fn the_file_is_created_with_every_permission_the_umask_allows() {
    let scratch = Scratch::new("output");
    let output = scratch.0.join("out");

    write(&output, b"\x7fELF", elsewhere()).expect("written");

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
        let error = write(Path::new(output), b"x", elsewhere()).expect_err(output);

        assert_eq!(error.kind(), std::io::ErrorKind::InvalidInput, "{output:?}");
    }
}

#[test]
fn a_failed_rename_leaves_no_temporary_file() {
    let scratch = Scratch::new("output");
    fs::create_dir(scratch.0.join("out")).expect("a directory as the output");

    write(&scratch.0.join("out"), b"x", elsewhere())
        .expect_err("a file is not renamed over a directory");

    assert_eq!(scratch.names(), ["out"]);
}

#[test]
fn a_rename_that_fails_leaves_no_temporary_file() {
    // Since C9 a directory is refused before the rename, so the case above
    // no longer reaches it. With nothing there, the look lets `out/`
    // through, and the rename of a regular file to it fails (ENOTDIR).
    let scratch = Scratch::new("output");

    let error = write(&scratch.0.join("out/"), b"x", elsewhere()).expect_err("a trailing slash");

    assert_eq!(error.kind(), std::io::ErrorKind::NotADirectory, "{error}");
    assert!(scratch.names().is_empty(), "{:?}", scratch.names());
}

/// The identity of the file `path` names, as the source's is taken: from
/// the open file.
fn read_from(path: &Path) -> Identity {
    let file = fs::File::open(path).expect("the source opens");
    Identity::of(&file.metadata().expect("fstat"))
}

/// The identity of a source that no output of these tests is: the root
/// directory.
fn elsewhere() -> Identity {
    Identity::of(&fs::metadata("/").expect("the root directory"))
}

/// What `write` says when it refuses, or `None` when it writes.
fn refusal(output: &Path, source: Identity) -> Option<String> {
    write(output, b"\x7fELF", source)
        .err()
        .map(|error| error.to_string())
}

/// A FIFO that nothing can block on: the reading end of a pipe of this
/// process, open for as long as the file returned lives, and the path that
/// names it, `/proc/self/fd/<n>`. The standard library cannot make a FIFO
/// with a name, and these tests start no process to make one; a link to
/// this path is a link to a FIFO for every `stat` this process makes.
fn pipe() -> (fs::File, PathBuf) {
    let (reader, writer) = std::io::pipe().expect("a pipe");
    drop(writer);
    let file = fs::File::from(OwnedFd::from(reader));
    let path = PathBuf::from(format!("/proc/self/fd/{}", file.as_raw_fd()));
    assert!(
        fs::metadata(&path).expect("the pipe").file_type().is_fifo(),
        "{}",
        path.display()
    );
    (file, path)
}

#[test]
fn an_output_that_is_the_source_and_a_fifo_is_refused_as_the_source() {
    // C8 is decided before C9: what is both the source and not a regular
    // file is refused because it is the source.
    let scratch = Scratch::new("output");
    let (source, path) = pipe();
    symlink(&path, scratch.0.join("out")).expect("a link");
    let identity = Identity::of(&source.metadata().expect("fstat"));

    let refused = refusal(&scratch.0.join("out"), identity);

    assert_eq!(refused.as_deref(), Some("it is the source file"));
    assert_eq!(scratch.names(), ["out"]);
}

#[test]
fn the_source_is_not_replaced_by_any_name_and_no_temporary_file_is_left() {
    let scratch = Scratch::new("output");
    let source = scratch.0.join("a.vtx");
    fs::write(&source, b"fn main").expect("a source");
    fs::hard_link(&source, scratch.0.join("hard")).expect("a hard link");
    symlink("a.vtx", scratch.0.join("soft")).expect("a link");
    let identity = read_from(&source);

    for name in ["a.vtx", "hard", "soft", "./a.vtx"] {
        let refused = refusal(&scratch.0.join(name), identity);

        assert_eq!(refused.as_deref(), Some("it is the source file"), "{name}");
    }
    assert_eq!(fs::read(&source).expect("a.vtx"), b"fn main");
    assert_eq!(scratch.names(), ["a.vtx", "hard", "soft"]);
    assert!(
        fs::symlink_metadata(scratch.0.join("soft"))
            .expect("soft")
            .is_symlink()
    );
}

#[test]
fn what_is_not_a_regular_file_is_not_replaced_directly_or_through_a_link() {
    let scratch = Scratch::new("output");
    fs::create_dir(scratch.0.join("d")).expect("a directory");
    drop(UnixListener::bind(scratch.0.join("s")).expect("a socket"));
    symlink("d", scratch.0.join("to-d")).expect("a link");
    symlink("s", scratch.0.join("to-s")).expect("a link");
    symlink("/dev/null", scratch.0.join("to-null")).expect("a link");
    symlink("to-null", scratch.0.join("to-to-null")).expect("a link");
    let (_pipe, pipe_path) = pipe();
    symlink(&pipe_path, scratch.0.join("to-fifo")).expect("a link");
    let before = scratch.names();
    let cases = [
        ("d", "it is a directory, not a regular file"),
        ("s", "it is a socket, not a regular file"),
        ("to-d", "it is a directory, not a regular file"),
        ("to-s", "it is a socket, not a regular file"),
        ("to-null", "it is a device, not a regular file"),
        ("to-to-null", "it is a device, not a regular file"),
        ("to-fifo", "it is a FIFO, not a regular file"),
    ];
    for (name, reason) in cases {
        let refused = refusal(&scratch.0.join(name), elsewhere());

        assert_eq!(refused.as_deref(), Some(reason), "{name}");
    }
    assert_eq!(scratch.names(), before);
    for link in ["to-d", "to-s", "to-null", "to-to-null", "to-fifo"] {
        let metadata = fs::symlink_metadata(scratch.0.join(link)).expect("the link");
        assert!(metadata.is_symlink(), "{link}");
    }
}

#[test]
fn a_link_to_a_regular_file_or_to_nothing_is_replaced_itself() {
    let scratch = Scratch::new("output");
    fs::write(scratch.0.join("target"), b"kept").expect("a target");
    let cases = [
        ("to-file", "target"),
        ("dangling", "nowhere"),
        ("loop", "loop"),
        ("through-a-file", "target/x"),
    ];
    for (name, target) in cases {
        symlink(target, scratch.0.join(name)).expect("a link");

        assert_eq!(refusal(&scratch.0.join(name), elsewhere()), None, "{name}");

        let metadata = fs::symlink_metadata(scratch.0.join(name)).expect("the output");
        assert!(metadata.is_file(), "{name}: {metadata:?}");
    }
    assert_eq!(fs::read(scratch.0.join("target")).expect("target"), b"kept");
    let mut expected = vec!["dangling", "loop", "target", "through-a-file", "to-file"];
    expected.sort_unstable();
    assert_eq!(scratch.names(), expected);
}

#[test]
fn a_link_through_a_directory_that_may_not_be_searched_is_replaced_itself() {
    // Following the link fails with EACCES; the entry itself is a link, so
    // it is replaced as C9 says, and the file behind is left alone.
    let scratch = Scratch::new("output");
    let locked = scratch.0.join("locked");
    fs::create_dir(&locked).expect("a directory");
    fs::write(locked.join("t"), b"behind").expect("a file behind it");
    symlink("locked/t", scratch.0.join("out")).expect("a link");
    fs::set_permissions(&locked, fs::Permissions::from_mode(0o000)).expect("chmod");
    let enforced = fs::metadata(locked.join("t")).is_err();

    let written = enforced.then(|| refusal(&scratch.0.join("out"), elsewhere()));

    // The mode goes back before anything is asserted, so that the
    // directory can be removed whatever happens.
    fs::set_permissions(&locked, fs::Permissions::from_mode(0o755)).expect("chmod");
    let Some(written) = written else {
        return; // permissions are not enforced, as for root
    };
    assert_eq!(written, None);
    let out = fs::symlink_metadata(scratch.0.join("out")).expect("out");
    assert!(out.is_file(), "{out:?}");
    assert_eq!(fs::read(locked.join("t")).expect("locked/t"), b"behind");
    assert_eq!(scratch.names(), ["locked", "out"]);
}

#[test]
fn an_output_whose_own_entry_cannot_be_examined_is_refused_before_the_rename() {
    // C18, answer (a): following the output path fails for a reason other
    // than that nothing is there, and the entry itself cannot be examined
    // either, so what the path names cannot be told. It is refused, as C8
    // and C9 would refuse what they cannot rule out. The cases: a regular
    // file and the source, each with a trailing slash (ENOTDIR), and a name
    // longer than the file system allows (ENAMETOOLONG). The rename would
    // fail on each as well; the reason shows that the look refused first.
    let scratch = Scratch::new("output");
    fs::write(scratch.0.join("file"), b"kept").expect("a file");
    fs::write(scratch.0.join("a.vtx"), b"fn main").expect("a source");
    let source = read_from(&scratch.0.join("a.vtx"));
    let long = "o".repeat(300);
    let cases = [
        ("file/", "Not a directory (os error 20)"),
        ("a.vtx/", "Not a directory (os error 20)"),
        (long.as_str(), "File name too long (os error 36)"),
    ];
    for (name, error) in cases {
        let refused = refusal(&scratch.0.join(name), source);

        let expected = format!("it cannot be examined: {error}");
        assert_eq!(refused.as_deref(), Some(expected.as_str()), "{name}");
    }
    assert_eq!(fs::read(scratch.0.join("file")).expect("file"), b"kept");
    assert_eq!(
        fs::read(scratch.0.join("a.vtx")).expect("a.vtx"),
        b"fn main"
    );
    assert_eq!(scratch.names(), ["a.vtx", "file"]);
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

/// `ENOENT`, as Linux numbers it: nothing is there.
const NOTHING_THERE: i32 = 2;

/// Other errors a look can give, as Linux numbers them: `EACCES`,
/// `ENOTDIR`, `ELOOP`, `ENAMETOOLONG`, `EIO` and `ENOMEM`.
const OTHER_FAILURES: [i32; 6] = [13, 20, 40, 36, 5, 12];

/// A look that failed with the error numbered `code`.
fn failed(code: i32) -> io::Result<Metadata> {
    Err(io::Error::from_raw_os_error(code))
}

/// A second look that must not be made.
fn not_asked() -> io::Result<Metadata> {
    panic!("the entry was looked at a second time")
}

/// What `decide` says, as the reason of its refusal or `None`.
fn decided(
    named: io::Result<Metadata>,
    entry: impl FnOnce() -> io::Result<Metadata>,
    source: Identity,
) -> Option<String> {
    decide(named, entry, source)
        .err()
        .map(|error| error.to_string())
}

/// A scratch directory with a regular file `file`, a source `a.vtx`, a
/// directory `d` and a link `link`, and the identity of the source.
fn entries() -> (Scratch, Identity) {
    let scratch = Scratch::new("output");
    fs::write(scratch.0.join("file"), b"kept").expect("a file");
    fs::write(scratch.0.join("a.vtx"), b"fn main").expect("a source");
    fs::create_dir(scratch.0.join("d")).expect("a directory");
    symlink("nowhere", scratch.0.join("link")).expect("a link");
    let source = read_from(&scratch.0.join("a.vtx"));
    (scratch, source)
}

#[test]
fn what_the_first_look_finds_is_judged_without_a_second_look() {
    let (scratch, source) = entries();
    let named = |name: &str| fs::metadata(scratch.0.join(name));

    assert_eq!(decided(named("file"), not_asked, source), None);
    assert_eq!(
        decided(named("a.vtx"), not_asked, source).as_deref(),
        Some("it is the source file")
    );
    assert_eq!(
        decided(named("d"), not_asked, source).as_deref(),
        Some("it is a directory, not a regular file")
    );
}

#[test]
fn a_first_look_that_finds_nothing_lets_the_rename_go_ahead_without_a_second() {
    // Nothing is there, or a link leads nowhere: either is replaced, so the
    // entry is not looked at again.
    let (_scratch, source) = entries();

    assert_eq!(decided(failed(NOTHING_THERE), not_asked, source), None);
}

#[test]
fn after_any_other_failure_the_entry_itself_decides() {
    let (scratch, source) = entries();
    let entry = |name: &str| fs::symlink_metadata(scratch.0.join(name));
    for code in OTHER_FAILURES {
        let first = || failed(code);
        let what = io::Error::from_raw_os_error(code);

        // A link that cannot be followed is replaced (C9), and so is an
        // entry that has gone.
        assert_eq!(decided(first(), || entry("link"), source), None, "{what}");
        assert_eq!(
            decided(first(), || failed(NOTHING_THERE), source),
            None,
            "{what}"
        );
        // An entry that is not a link is judged by the same rules.
        assert_eq!(decided(first(), || entry("file"), source), None, "{what}");
        assert_eq!(
            decided(first(), || entry("a.vtx"), source).as_deref(),
            Some("it is the source file"),
            "{what}"
        );
        assert_eq!(
            decided(first(), || entry("d"), source).as_deref(),
            Some("it is a directory, not a regular file"),
            "{what}"
        );
        // An entry that cannot be examined either is refused (C18).
        for second in OTHER_FAILURES {
            let expected = format!(
                "it cannot be examined: {}",
                io::Error::from_raw_os_error(second)
            );
            assert_eq!(
                decided(first(), || failed(second), source),
                Some(expected),
                "{what}, then {second}"
            );
        }
    }
}
