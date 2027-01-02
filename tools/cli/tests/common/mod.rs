//! Helpers shared by the tests that run the built `vertex` command.
//!
//! Each file under `tests/` is a crate of its own and uses some of these
//! helpers, so a helper one crate does not use is allowed to be dead there.
//!
//! Every expected status and limit here is written from
//! `docs/specification/language-v0.1.md` (sections 2.1, 6.1 to 6.3), not
//! taken from the code under test.

#![allow(dead_code)]

use std::ffi::{OsStr, OsString};
use std::fs;
use std::io::{PipeWriter, Write};
use std::os::unix::fs::{FileTypeExt, MetadataExt, PermissionsExt, symlink};
use std::os::unix::net::UnixListener;
use std::os::unix::process::ExitStatusExt;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Output, Stdio};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{OnceLock, PoisonError, RwLock};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

/// Status 1 of section 6.3: the source program was rejected.
pub const REJECTED: i32 = 1;
/// Status 2 of section 6.3: usage or I/O error.
pub const USAGE_OR_IO: i32 = 2;
/// Status 3 of section 6.3: internal compiler error.
pub const INTERNAL: i32 = 3;

/// The limit of section 2.1, written out by hand: 16 MiB.
pub const LIMIT: usize = 16_777_216;

/// A valid program whose executable exits with 7.
pub const RETURNS_7: &str = "fn main() -> i64 {\n    return 7\n}\n";

/// A program with an invalid token, `@`, at 2:14.
pub const INVALID_TOKEN: &str = "fn main() -> i64 {\n    return 0 @ 1\n}\n";

/// The second line of the usage text.
pub const USAGE_BUILD: &str = "vertex build <source> -o <output>";
/// The third line of the usage text.
pub const USAGE_CHECK: &str = "vertex check <source>";

/// The path of `examples/factorial.vtx`.
pub fn factorial_example() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/factorial.vtx")
}

/// What a run of `vertex` did.
#[derive(Debug)]
pub struct Run {
    /// The exit status, if the process exited.
    pub status: Option<i32>,
    /// The signal that ended it, if one did.
    pub signal: Option<i32>,
    pub stdout: Vec<u8>,
    pub stderr: Vec<u8>,
}

impl Run {
    /// What a process that has been waited for did.
    pub fn of(output: Output) -> Self {
        Self {
            status: output.status.code(),
            signal: output.status.signal(),
            stdout: output.stdout,
            stderr: output.stderr,
        }
    }

    /// The lines of standard error. Every line ends in a line feed, and
    /// standard error is always UTF-8: whatever it quotes is escaped.
    pub fn lines(&self) -> Vec<String> {
        let text = String::from_utf8(self.stderr.clone())
            .unwrap_or_else(|_| panic!("standard error is not UTF-8: {:?}", self.stderr));
        assert!(
            text.is_empty() || text.ends_with('\n'),
            "the last line of standard error has no line feed: {text:?}"
        );
        text.lines().map(str::to_owned).collect()
    }

    /// Requires this status and nothing on standard output.
    pub fn assert_status(&self, status: i32, what: &str) {
        assert_eq!(
            (self.status, self.signal),
            (Some(status), None),
            "{what}: {self:?}\nstandard error: {}",
            String::from_utf8_lossy(&self.stderr)
        );
        assert!(self.stdout.is_empty(), "{what}: standard output {self:?}");
    }

    /// Requires status 0 and nothing on either stream.
    pub fn assert_success(&self, what: &str) {
        self.assert_status(0, what);
        assert!(self.stderr.is_empty(), "{what}: {:?}", self.lines());
    }

    /// Requires status 1 and a first header line that starts with
    /// `<path>:<line>:<column>: error[<kind>]: `, `path` being already
    /// escaped. Every other line must be a header too.
    pub fn assert_rejected(&self, path: &str, position: (usize, usize), kind: &str, what: &str) {
        self.assert_status(REJECTED, what);
        let lines = self.lines();
        let expected = format!("{path}:{}:{}: error[{kind}]: ", position.0, position.1);
        assert!(
            lines
                .first()
                .is_some_and(|line| line.starts_with(&expected)),
            "{what}: expected a first line starting {expected:?}, found {lines:?}"
        );
        for line in &lines {
            assert!(line.starts_with(&format!("{path}:")), "{what}: {line:?}");
            assert!(line.contains(": error["), "{what}: {line:?}");
        }
    }

    /// Requires status 2, the one line `vertex: ...` naming `path` as
    /// escaped, and nothing on standard output.
    pub fn assert_io_error(&self, path: &str, what: &str) {
        self.assert_status(USAGE_OR_IO, what);
        let lines = self.lines();
        assert_eq!(lines.len(), 1, "{what}: {lines:?}");
        assert!(lines[0].starts_with("vertex: "), "{what}: {lines:?}");
        assert!(lines[0].contains(path), "{what}: {path:?} in {lines:?}");
    }

    /// [`Run::assert_io_error`] for a source that cannot be read: the line
    /// is `vertex: <path>: cannot read the source: <reason>`. The words are
    /// the present wording, pinned so that the two texts cannot be given to
    /// the wrong path; they are not a requirement of the specification.
    pub fn assert_unreadable(&self, path: &str, what: &str) {
        self.assert_io_error(path, what);
        let prefix = format!("vertex: {path}: cannot read the source: ");
        assert!(
            self.lines()[0].starts_with(&prefix),
            "{what}: {:?}",
            self.lines()
        );
    }

    /// [`Run::assert_io_error`] for an output that cannot be written: the
    /// line is `vertex: <path>: cannot write the output: <reason>`, in the
    /// present wording.
    pub fn assert_unwritable(&self, path: &str, what: &str) {
        self.assert_io_error(path, what);
        let prefix = format!("vertex: {path}: cannot write the output: ");
        assert!(
            self.lines()[0].starts_with(&prefix),
            "{what}: {:?}",
            self.lines()
        );
    }

    /// Requires status 2 and three lines: one that says what is wrong, then
    /// the two forms of section 6.1 in its order. The word `usage:` and the
    /// indentation are the present wording, not a requirement.
    pub fn assert_usage_error(&self, what: &str) {
        self.assert_status(USAGE_OR_IO, what);
        let lines = self.lines();
        assert_eq!(lines.len(), 3, "{what}: {lines:?}");
        assert!(lines[0].starts_with("vertex: "), "{what}: {lines:?}");
        assert_eq!(lines[1], format!("usage: {USAGE_BUILD}"), "{what}");
        assert_eq!(lines[2], format!("       {USAGE_CHECK}"), "{what}");
    }
}

/// Taken shared around every start of a process in these tests
/// ([`forking`]), and exclusively while [`reader_gone`] makes its pipe.
///
/// A child gets a copy of every descriptor of this process when it is
/// forked, close-on-exec or not, and keeps it until its exec. If another
/// test thread forked while a pipe's reading end was still open here, that
/// pipe would have a reader until that child's exec, and a test of a reader
/// that has gone would test nothing (the same race failed VTX-009's harness
/// in CI, run 48373907746).
///
/// Every fork of this process is inside [`forking`], so while this is held
/// exclusively none happens, and a descriptor opened and closed in that time
/// is in no child's copy. That holds even if a child forked earlier has not
/// finished its exec yet: its copy was made before the descriptor existed
/// (the reason VTX-022 gives for the same lock in the compiler's tests).
/// Nothing else is taken while this is held.
static FORKS: RwLock<()> = RwLock::new(());

/// Starts a process with `start` so that it cannot fork while
/// [`reader_gone`] has a reading end open. Every start of a process in
/// these tests goes through here. `start` must not call [`reader_gone`]:
/// the lock is not reentrant, so make the pipe first.
pub fn forking<T>(start: impl FnOnce() -> T) -> T {
    let _shared = FORKS.read().unwrap_or_else(PoisonError::into_inner);
    start()
}

/// The writing end of a pipe whose reading end is closed before anything
/// can be written to it, and of which no child holds a copy.
pub fn reader_gone() -> PipeWriter {
    let _exclusive = FORKS.write().unwrap_or_else(PoisonError::into_inner);
    let (reader, writer) = std::io::pipe().expect("a pipe");
    drop(reader);
    writer
}

/// Copies the file `from` to `to` while no process of these tests is
/// started, so that no child holds `to` open for writing when `to` is run
/// ("text file busy"): a child gets a copy of every descriptor open when it
/// is forked (see [`FORKS`]).
pub fn copy_while_none_starts(from: &Path, to: &Path) {
    let _exclusive = FORKS.write().unwrap_or_else(PoisonError::into_inner);
    fs::copy(from, to).unwrap_or_else(|error| panic!("{} copied: {error}", from.display()));
}

/// `unshare -r -m`, to which the caller adds what runs in the user and mount
/// namespace, where a process that a signal ends starts no crash handler.
///
/// Where `/proc/sys/kernel/core_pattern` is a pipe, the kernel starts its
/// program for each such process, whatever the limit for a core dump, but for
/// one value: 1 byte (`fs/coredump.c`, since Linux 2.6.35; core(5) does not
/// say so). The tests of the start end some 80 commands so, and on GitHub's
/// runner the handlers took more time and memory than the machine had
/// (VTX-049, pull request #150). A hard limit of 0 cannot be raised: the cases
/// then run as they would without this.
pub fn unshare() -> Command {
    let mut command = Command::new("/bin/sh");
    command.args([
        "-c",
        "prlimit --core=1:1 --pid $$ 2>/dev/null; exec unshare -r -m \"$@\"",
        "sh",
    ]);
    command
}

/// Starts `command` with its standard output and error captured, through
/// [`forking`], and waits for it.
pub fn output_of(command: &mut Command) -> Output {
    let child = forking(|| {
        command
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
    });
    child
        .expect("the process starts")
        .wait_with_output()
        .expect("the process is waited for")
}

/// The environment variable that names the executable these tests start, by
/// an absolute path, in place of the one Cargo builds with them.
///
/// `orchestration/release-build.sh --test` sets it to the statically linked
/// command that recipe builds (ADR-0015, condition 2).
pub const COMMAND_VARIABLE: &str = "VERTEX_COMMAND";

/// The `vertex` command that Cargo builds with these tests: linked
/// dynamically, without the entry point of ADR-0017. No other source names
/// it (`tests/command_under_test.rs`), so that a run against another
/// executable starts that one everywhere.
pub fn ordinary_command() -> &'static Path {
    Path::new(env!("CARGO_BIN_EXE_vertex"))
}

/// The executable [`COMMAND_VARIABLE`] names, if it is set. The first call
/// of a process that finds it set says so in one line on standard error,
/// past the harness's capture, so that the log of a run shows which file
/// each test binary started.
pub fn given_command() -> Option<&'static Path> {
    static GIVEN: OnceLock<Option<PathBuf>> = OnceLock::new();
    GIVEN
        .get_or_init(|| {
            let given = PathBuf::from(std::env::var_os(COMMAND_VARIABLE)?);
            assert!(
                given.is_absolute() && given.is_file(),
                "{COMMAND_VARIABLE} must be the absolute path of a file: {}",
                given.display()
            );
            // In one write, so that the line of a test that ends meanwhile, in
            // another thread, does not cut it: `--test` reads it whole.
            let line = format!("command under test: {}\n", given.display());
            let _ = std::io::stderr().write_all(line.as_bytes());
            Some(given)
        })
        .as_deref()
}

/// The executable of the `vertex` command that these tests start: the one
/// [`COMMAND_VARIABLE`] names, or else the ordinary one.
pub fn command_under_test() -> &'static Path {
    given_command().unwrap_or_else(ordinary_command)
}

/// The `vertex` command, not yet started.
pub fn vertex() -> Command {
    Command::new(command_under_test())
}

/// Runs `vertex` with `arguments` in `directory` and waits for it.
pub fn run_in<I, S>(directory: &Path, arguments: I) -> Run
where
    I: IntoIterator<Item = S>,
    S: AsRef<OsStr>,
{
    let output = output_of(
        vertex()
            .args(arguments)
            .current_dir(directory)
            .stdin(Stdio::null()),
    );
    Run::of(output)
}

/// Runs a shell command line in `directory`, with `$VERTEX` naming the
/// command, for what a test cannot set up without `unsafe`: a closed
/// descriptor, a umask, a file size limit.
pub fn shell_in(directory: &Path, script: &str) -> Run {
    let output = output_of(
        Command::new("/bin/sh")
            .arg("-c")
            .arg(script)
            .env("VERTEX", command_under_test())
            .current_dir(directory)
            .stdin(Stdio::null()),
    );
    Run::of(output)
}

/// Waits for `child` at most `limit`, then kills it and fails the test.
pub fn wait_at_most(child: &mut Child, limit: Duration, what: &str) -> Option<i32> {
    let started = Instant::now();
    loop {
        if let Some(status) = child.try_wait().expect("the child can be waited for") {
            return status.code();
        }
        if started.elapsed() > limit {
            let _ = child.kill();
            let _ = child.wait();
            panic!("{what}: still running after {limit:?}, killed");
        }
        std::thread::sleep(Duration::from_millis(10));
    }
}

/// A fresh directory of its own under the system temporary directory,
/// removed with everything in it when dropped.
pub struct Scratch {
    root: PathBuf,
}

impl Scratch {
    /// Creates the directory. Its name holds the process, a counter and the
    /// time, and creating it fails if it exists.
    pub fn new() -> Self {
        static MADE: AtomicUsize = AtomicUsize::new(0);
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |since| since.subsec_nanos());
        let name = format!(
            "vertex-cli-test-{}-{}-{nanos}",
            std::process::id(),
            MADE.fetch_add(1, Ordering::Relaxed)
        );
        let root = std::env::temp_dir().join(name);
        fs::create_dir(&root).expect("a fresh scratch directory");
        Self { root }
    }

    /// The directory.
    pub fn path(&self) -> &Path {
        &self.root
    }

    /// A path inside the directory.
    pub fn join(&self, name: impl AsRef<Path>) -> PathBuf {
        self.root.join(name)
    }

    /// Writes a file inside the directory and gives its path.
    pub fn write(&self, name: impl AsRef<Path>, bytes: impl AsRef<[u8]>) -> PathBuf {
        let path = self.root.join(name);
        fs::write(&path, bytes).expect("the scratch file is written");
        path
    }

    /// Makes a directory inside this one and gives its path.
    pub fn directory(&self, name: impl AsRef<Path>) -> PathBuf {
        let path = self.root.join(name);
        fs::create_dir(&path).expect("the directory is made");
        path
    }

    /// Makes a FIFO inside the directory and gives its path. The standard
    /// library has no stable way to make one, so `mkfifo` makes it, started
    /// through [`shell_in`] like every other process of these tests.
    pub fn fifo(&self, name: &str) -> PathBuf {
        assert!(
            name.bytes()
                .all(|byte| byte.is_ascii_alphanumeric() || b"._/".contains(&byte)),
            "a name the shell takes as it is: {name:?}"
        );
        let run = shell_in(&self.root, &format!("exec mkfifo -m 600 {name}"));
        assert_eq!(run.status, Some(0), "mkfifo {name}: {run:?}");
        self.root.join(name)
    }

    /// Makes a socket inside the directory, bound and closed at once, and
    /// gives its path. Nothing listens on it.
    pub fn socket(&self, name: &str) -> PathBuf {
        let path = self.root.join(name);
        drop(UnixListener::bind(&path).expect("a socket is bound"));
        path
    }

    /// Makes a symbolic link inside the directory to `target`, which is
    /// taken as it is, and gives the link's path.
    pub fn link(&self, name: &str, target: impl AsRef<Path>) -> PathBuf {
        let path = self.root.join(name);
        symlink(target, &path).expect("a symbolic link");
        path
    }

    /// Every entry below the directory, as its path relative to the
    /// directory and a letter for its type, in order: `l` a symbolic link,
    /// `d` a directory, `p` a FIFO, `s` a socket, `c` a device, `f` a
    /// regular file.
    pub fn listing(&self) -> Vec<(OsString, char)> {
        let mut entries = Vec::new();
        list(&self.root, Path::new(""), &mut entries);
        entries.sort();
        entries
    }
}

fn list(root: &Path, relative: &Path, entries: &mut Vec<(OsString, char)>) {
    let Ok(reader) = fs::read_dir(root.join(relative)) else {
        entries.push((relative.as_os_str().to_owned(), '?'));
        return;
    };
    for entry in reader {
        let entry = entry.expect("a directory entry");
        let name = relative.join(entry.file_name());
        let kind = entry.file_type().expect("a file type");
        let letter = if kind.is_symlink() {
            'l'
        } else if kind.is_dir() {
            'd'
        } else if kind.is_fifo() {
            'p'
        } else if kind.is_socket() {
            's'
        } else if kind.is_char_device() || kind.is_block_device() {
            'c'
        } else {
            'f'
        };
        entries.push((name.as_os_str().to_owned(), letter));
        if letter == 'd' {
            list(root, &name, entries);
        }
    }
}

impl Default for Scratch {
    fn default() -> Self {
        Self::new()
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        writable(&self.root);
        if let Err(error) = fs::remove_dir_all(&self.root) {
            eprintln!("could not remove {}: {error}", self.root.display());
        }
    }
}

/// Gives the owner every permission on `path` and on each directory below
/// it, so that tests that took permissions away can be cleaned up.
fn writable(path: &Path) {
    let Ok(metadata) = fs::symlink_metadata(path) else {
        return;
    };
    if !metadata.is_dir() {
        return;
    }
    let _ = fs::set_permissions(path, fs::Permissions::from_mode(0o700));
    if let Ok(reader) = fs::read_dir(path) {
        for entry in reader.flatten() {
            writable(&entry.path());
        }
    }
}

/// Whether permissions are enforced on this process: false for root, for
/// which a test of an unreadable file or a read-only directory says
/// nothing. Then it says so.
pub fn permissions_are_enforced(scratch: &Scratch) -> bool {
    let probe = scratch.write("permission-probe", b"x");
    fs::set_permissions(&probe, fs::Permissions::from_mode(0o000)).expect("chmod");
    let enforced = fs::File::open(&probe).is_err();
    fs::remove_file(&probe).expect("the probe is removed");
    if !enforced {
        say_skipped("permissions are not enforced for this user");
    }
    enforced
}

/// Says that this test, or the rest of it, is skipped, and why. Not by
/// `eprintln!`: that is shown of a test that fails, and this one will pass.
pub fn say_skipped(why: &str) {
    let test = std::thread::current();
    let test = test.name().unwrap_or("a test");
    writeln!(std::io::stderr(), "skipped: {test}: {why}").expect("standard error");
}

/// What a scratch directory held, and what some entries were, so that a
/// test can show afterwards that nothing was replaced, written through or
/// left behind, a temporary file included.
pub struct Kept {
    listing: Vec<(OsString, char)>,
    entries: Vec<(PathBuf, Entry)>,
}

/// One entry, a link not followed: its device and inode, where it points if
/// it is a symbolic link, and its bytes if it is a regular file.
#[derive(Debug, PartialEq, Eq)]
struct Entry {
    identity: (u64, u64),
    link: Option<PathBuf>,
    bytes: Option<Vec<u8>>,
}

impl Entry {
    fn of(path: &Path) -> Self {
        let metadata = fs::symlink_metadata(path)
            .unwrap_or_else(|error| panic!("{}: {error}", path.display()));
        Self {
            identity: (metadata.dev(), metadata.ino()),
            link: metadata
                .file_type()
                .is_symlink()
                .then(|| fs::read_link(path).expect("a link")),
            bytes: metadata
                .is_file()
                .then(|| fs::read(path).expect("a regular file")),
        }
    }
}

impl Kept {
    /// The listing of `scratch`, and the entries `names`, each a path
    /// inside `scratch` or an absolute path.
    pub fn of(scratch: &Scratch, names: &[&str]) -> Self {
        let entries = names
            .iter()
            .map(|name| {
                let path = scratch.join(name);
                let entry = Entry::of(&path);
                (path, entry)
            })
            .collect();
        Self {
            listing: scratch.listing(),
            entries,
        }
    }

    /// Requires the listing and every entry to be as they were.
    pub fn assert_unchanged(&self, scratch: &Scratch, what: &str) {
        assert_eq!(scratch.listing(), self.listing, "{what}: the directory");
        for (path, entry) in &self.entries {
            assert_eq!(&Entry::of(path), entry, "{what}: {}", path.display());
        }
    }
}

/// The source of a valid program padded with a comment to exactly `length`
/// bytes. Its executable exits with 7.
pub fn padded_valid(length: usize) -> Vec<u8> {
    let mut text = b"fn main() -> i64 {\n    return 7\n}\n//".to_vec();
    assert!(text.len() <= length);
    text.resize(length, b'x');
    text
}

/// Runs an executable at most ten seconds and gives its exit status.
pub fn execute(path: &Path) -> Option<i32> {
    let mut attempts = 0;
    let mut child = loop {
        let started = forking(|| {
            Command::new(path)
                .stdin(Stdio::null())
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .spawn()
        });
        match started {
            Ok(child) => break child,
            // Another thread of this test process may hold the file open
            // for writing for a moment after a fork ("text file busy").
            Err(error) if error.raw_os_error() == Some(26) && attempts < 50 => {
                attempts += 1;
                std::thread::sleep(Duration::from_millis(20));
            }
            Err(error) => panic!("{} does not start: {error}", path.display()),
        }
    };
    wait_at_most(&mut child, Duration::from_secs(10), "the built program")
}

/// The mode bits of a file.
pub fn mode_of(path: &Path) -> u32 {
    fs::metadata(path).expect("metadata").permissions().mode() & 0o7777
}
