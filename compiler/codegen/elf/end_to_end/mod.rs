//! Tests that build executables from Vertex programs and run them (VTX-009).
//!
//! A program goes through every stage: lexing, parsing, checking,
//! lowering, verification, code generation and [`executable`]. What the
//! process does is compared with what the specification says, written by
//! hand in each test, and with the interpreter of the IR.
//!
//! Every run is a child process with a time limit, killed when the limit
//! passes and always waited for, so that none is left behind; at most
//! [`AT_ONCE`] run at the same time, whichever tests start them. Each
//! executable is written into a fresh directory of its own under the
//! temporary directory, removed when the run is over.
//!
//! The tests that execute are ignored, with a reason, on a host that is not
//! Linux on x86-64.

mod alignment;
mod conformance;
mod differential;
mod layout;
mod random;
mod shapes;
mod traps;

use super::executable;
use crate::ir::lower::interpreter::{self, Outcome};
use crate::ir::lower::lower;
use crate::ir::{Program, verify};
use crate::{lexer, parser, semantic};
use std::fs::{self, DirBuilder, OpenOptions};
use std::io::{ErrorKind, Read, Write};
use std::os::unix::fs::{DirBuilderExt, OpenOptionsExt};
use std::os::unix::process::ExitStatusExt;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Condvar, Mutex, PoisonError, RwLock};
use std::time::{Duration, Instant};

/// The most generated programs that run at the same time.
const AT_ONCE: usize = 4;

/// How long a generated program may run before it is killed.
const TIME_LIMIT: Duration = Duration::from_secs(10);

/// Steps the interpreter is given for a program expected to finish.
const STEPS: u64 = 1_000_000;

/// The status of a trap (specification section 5.2).
const TRAP_STATUS: i32 = 70;

/// The message of a division or remainder by zero.
const BY_ZERO: &str = "vertex: trap: division by zero\n";

/// The message of the least integer divided by -1.
const OVERFLOW: &str = "vertex: trap: integer overflow in division\n";

/// The IR of a program that the front end accepts.
fn lowered(source: &str) -> Program {
    let tokens = lexer::lex(source.as_bytes())
        .unwrap_or_else(|errors| panic!("lexing failed: {errors:?}\n{source}"));
    let tree = parser::parse(&tokens)
        .unwrap_or_else(|errors| panic!("parsing failed: {errors:?}\n{source}"));
    let checked = semantic::check(&tree)
        .unwrap_or_else(|errors| panic!("checking failed: {errors:?}\n{source}"));
    lower(&checked).program
}

/// The executable of an IR program.
fn image(program: &Program) -> Vec<u8> {
    let verified = verify(program)
        .unwrap_or_else(|errors| panic!("the verifier rejects the program: {errors:?}\n{program}"));
    executable(verified).unwrap_or_else(|error| panic!("no executable: {error}\n{program}"))
}

/// The executable of a source program.
fn built(source: &str) -> Vec<u8> {
    image(&lowered(source))
}

/// What the interpreter of the IR says the program does.
fn interpreted(program: &Program) -> Outcome {
    let verified = verify(program).expect("a program the verifier accepts");
    interpreter::run(verified, STEPS)
}

/// The exit status and standard error a finished run of the interpreter
/// stands for, or `None` for a run that was stopped.
fn expected_of(outcome: Outcome) -> Option<(i32, &'static str)> {
    match outcome {
        Outcome::Returned(value) => Some((i32::from(value.to_le_bytes()[0]), "")),
        Outcome::DivisionByZero => Some((TRAP_STATUS, BY_ZERO)),
        Outcome::DivisionOverflow => Some((TRAP_STATUS, OVERFLOW)),
        Outcome::OutOfSteps | Outcome::TooDeep => None,
    }
}

/// Where the standard error of a run goes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Stderr {
    /// A pipe this side reads.
    Captured,
    /// Descriptor 2 is closed (`2>&-`).
    Closed,
    /// A pipe whose reading end was closed before the program started.
    BrokenPipe,
}

/// What a run did.
#[derive(Debug)]
struct Run {
    /// The exit status, if the process exited.
    status: Option<i32>,
    /// The signal that ended it, if one did.
    signal: Option<i32>,
    /// Whether the time limit passed and the process was killed.
    timed_out: bool,
    stdout: Vec<u8>,
    /// Empty unless [`Stderr::Captured`].
    stderr: Vec<u8>,
}

impl Run {
    /// Requires an exit with this status, this standard error and nothing
    /// on standard output.
    fn assert_exits(&self, status: i32, stderr: &str, what: &str) {
        assert!(!self.timed_out, "{what}: the program ran out of time");
        assert_eq!(
            (self.status, self.signal),
            (Some(status), None),
            "{what}: the exit"
        );
        assert_eq!(
            String::from_utf8_lossy(&self.stderr),
            stderr,
            "{what}: standard error"
        );
        assert!(self.stdout.is_empty(), "{what}: standard output");
    }
}

/// Builds a source program, runs it, and requires the status and standard
/// error written in the test, and the same from the interpreter.
fn assert_program(source: &str, status: i32, stderr: &str) {
    let program = lowered(source);
    let outcome = interpreted(&program);
    assert_eq!(
        expected_of(outcome),
        Some((status, stderr)),
        "the interpreter disagrees with the test: {outcome:?}\n{source}"
    );
    run(&image(&program)).assert_exits(status, stderr, source);
}

/// `fn main() -> i64 { <body> }`, built, run and checked.
fn assert_main(body: &str, status: i32, stderr: &str) {
    assert_program(&format!("fn main() -> i64 {{\n{body}\n}}"), status, stderr);
}

/// Runs an executable with its standard error captured.
fn run(image: &[u8]) -> Run {
    run_with(image, Stderr::Captured)
}

/// Runs an executable, waits at most [`TIME_LIMIT`], and kills it then.
fn run_with(image: &[u8], stderr: Stderr) -> Run {
    run_limited(image, stderr, TIME_LIMIT)
}

/// Runs an executable, waits at most `limit`, and kills it then.
fn run_limited(image: &[u8], stderr: Stderr, limit: Duration) -> Run {
    let scratch = Scratch::new();
    let path = scratch.write_executable(image);
    let _permit = Permit::take();
    let mut child = Reaped(Some(spawn(&path, stderr)));
    let (status, timed_out) = child.wait(limit);
    let stdout = child.read(|child| child.stdout.take());
    let stderr = child.read(|child| child.stderr.take());
    Run {
        status: status.and_then(|status| status.code()),
        signal: status.and_then(|status| status.signal()),
        timed_out,
        stdout,
        stderr,
    }
}

fn spawn(path: &Path, stderr: Stderr) -> Child {
    let mut command = if stderr == Stderr::Closed {
        // Only a shell closes a descriptor of a child without unsafe code.
        // `exec` keeps the process: the program has the shell's identity.
        let mut shell = Command::new("/bin/sh");
        shell.arg("-c").arg("exec \"$0\" 2>&-").arg(path);
        shell
    } else {
        Command::new(path)
    };
    command.stdin(Stdio::null()).stdout(Stdio::piped());
    match stderr {
        Stderr::Captured => {
            command.stderr(Stdio::piped());
        }
        Stderr::Closed => {
            command.stderr(Stdio::null());
        }
        Stderr::BrokenPipe => {
            command.stderr(reader_gone());
        }
    }
    // Another test thread may fork while this one still has the file open
    // for writing; the copy closes at that child's exec, until then this
    // exec is refused with ETXTBSY. The lock is not held while waiting.
    for _ in 0..200 {
        match forking(|| command.spawn()) {
            Err(error) if error.kind() == ErrorKind::ExecutableFileBusy => {
                std::thread::sleep(Duration::from_millis(5));
            }
            result => return result.expect("the program starts"),
        }
    }
    panic!("the executable stayed busy");
}

/// Taken shared around every start of a process in the compiler's tests
/// ([`forking`]), and exclusively while a descriptor is open that no child
/// may have a copy of ([`without_forks`]).
///
/// A child gets a copy of every descriptor of this process when it is
/// forked, close-on-exec or not, and keeps it until its exec. Two such
/// copies have failed tests:
/// - The reading end of a pipe. If another test thread forked while it was
///   still open here, the pipe had a reader until that child's exec, and a
///   program that wrote to it in that time was not sent SIGPIPE: the control
///   test `without_the_mask_the_same_write_is_killed_by_sigpipe` failed in
///   CI (run 48373907746), and the tests that expect status 70 could pass
///   without testing anything. [`reader_gone`] makes that pipe.
/// - A file open for writing. Until that child's exec, an exec of the file
///   is refused with ETXTBSY: the native smoke test in `elf/mod.rs` failed
///   so (VTX-022). [`spawn`] retries instead.
///
/// Every fork of this process is inside [`forking`], so while this is held
/// exclusively none happens, and a descriptor opened and closed in that time
/// is in no child's copy. That holds even if a child forked earlier has not
/// finished its exec yet: its copy was made before the descriptor existed.
///
/// Lock order: a [`Permit`] may be held when this is taken, never the other
/// way round, and nothing else is taken while this is held.
static FORKS: RwLock<()> = RwLock::new(());

/// Runs `start`, which starts a process, so that it cannot fork while
/// [`without_forks`] runs. Every start of a process in the compiler's tests
/// goes through here. `start` must not call [`without_forks`] or
/// [`reader_gone`]: the lock is not reentrant, so make the pipe first.
pub(super) fn forking<T>(start: impl FnOnce() -> T) -> T {
    let _shared = FORKS.read().unwrap_or_else(PoisonError::into_inner);
    start()
}

/// Runs `hold` while no thread of this process can fork, so that a
/// descriptor `hold` opens and closes is in no child's copy. `hold` must not
/// start a process or call this again: the lock is not reentrant.
pub(super) fn without_forks<T>(hold: impl FnOnce() -> T) -> T {
    let _exclusive = FORKS.write().unwrap_or_else(PoisonError::into_inner);
    hold()
}

/// The writing end of a pipe whose reading end is closed, made while no
/// child of this process can be holding a copy of the reading end.
fn reader_gone() -> std::io::PipeWriter {
    without_forks(|| {
        let (reader, writer) = std::io::pipe().expect("a pipe");
        drop(reader);
        writer
    })
}

/// A child that is killed and waited for when it is dropped, unless it has
/// been waited for already.
struct Reaped(Option<Child>);

impl Reaped {
    /// Waits for the exit, or kills the process when the time limit
    /// passes. Gives the status, if it exited, and whether it was killed.
    fn wait(&mut self, limit: Duration) -> (Option<std::process::ExitStatus>, bool) {
        let child = self.0.as_mut().expect("a child");
        let started = Instant::now();
        let mut pause = Duration::from_micros(100);
        loop {
            if let Some(status) = child.try_wait().expect("the status of the child") {
                return (Some(status), false);
            }
            if started.elapsed() > limit {
                let _ = child.kill();
                let status = child.wait().expect("the killed child is reaped");
                return (Some(status), true);
            }
            std::thread::sleep(pause);
            pause = (pause * 2).min(Duration::from_millis(5));
        }
    }

    fn read<R: Read>(&mut self, take: impl FnOnce(&mut Child) -> Option<R>) -> Vec<u8> {
        let mut bytes = Vec::new();
        if let Some(mut pipe) = self.0.as_mut().and_then(take) {
            pipe.read_to_end(&mut bytes)
                .expect("the output of the child");
        }
        bytes
    }
}

impl Drop for Reaped {
    fn drop(&mut self) {
        if let Some(child) = self.0.as_mut()
            && child.try_wait().ok().flatten().is_none()
        {
            let _ = child.kill();
            let _ = child.wait();
        }
    }
}

/// One of the [`AT_ONCE`] places to run a program.
struct Permit;

static RUNNING: Mutex<usize> = Mutex::new(0);
static FREED: Condvar = Condvar::new();

impl Permit {
    fn take() -> Self {
        let mut running = RUNNING.lock().unwrap_or_else(PoisonError::into_inner);
        while *running >= AT_ONCE {
            running = FREED.wait(running).unwrap_or_else(PoisonError::into_inner);
        }
        *running += 1;
        Permit
    }
}

impl Drop for Permit {
    fn drop(&mut self) {
        *RUNNING.lock().unwrap_or_else(PoisonError::into_inner) -= 1;
        FREED.notify_one();
    }
}

/// A directory of its own under the temporary directory, removed with
/// everything in it when dropped.
struct Scratch(PathBuf);

static NEXT: AtomicUsize = AtomicUsize::new(0);

impl Scratch {
    fn new() -> Self {
        loop {
            let number = NEXT.fetch_add(1, Ordering::Relaxed);
            let name = format!("vertex-vtx009-{}-{number}", std::process::id());
            let path = std::env::temp_dir().join(name);
            match DirBuilder::new().mode(0o700).create(&path) {
                Ok(()) => return Scratch(path),
                Err(error) if error.kind() == ErrorKind::AlreadyExists => {}
                Err(error) => panic!("no directory at {}: {error}", path.display()),
            }
        }
    }

    /// Writes an executable file, closed before this returns.
    fn write_executable(&self, image: &[u8]) -> PathBuf {
        let path = self.0.join("program");
        let mut file = OpenOptions::new()
            .write(true)
            .create_new(true)
            .mode(0o700)
            .open(&path)
            .expect("a new file");
        file.write_all(image).expect("the image is written");
        path
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

/// The harness itself: a program that never ends is killed at the limit
/// and reaped, and one that recurses without end does not stop the tests.
/// What the second one does is not defined (specification section 5.4):
/// only that the harness comes back is required.
#[test]
#[cfg_attr(
    not(all(target_os = "linux", target_arch = "x86_64")),
    ignore = "requires Linux x86-64 to execute the emitted ELF"
)]
fn a_program_that_does_not_end_is_killed_and_reaped() {
    let forever = built("fn main() -> i64 {\nwhile true { }\nreturn 0\n}");
    let run = run_limited(&forever, Stderr::Captured, Duration::from_millis(200));
    assert!(run.timed_out, "{run:?}");
    assert_eq!((run.status, run.signal), (None, Some(9)), "SIGKILL");
    let endless =
        built("fn down(n: i64) -> i64 { return down(n + 1) }\nfn main() -> i64 { return down(0) }");
    let run = run_limited(&endless, Stderr::Captured, Duration::from_secs(5));
    assert_eq!(run.status, None, "{run:?}");
}
