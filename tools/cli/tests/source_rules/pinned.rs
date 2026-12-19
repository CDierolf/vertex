//! The exception's text and where the rules look for it (ADR-0011, X3,
//! item 1 of "What `forbid` and the check are").
//!
//! The text is the one ADR-0012 W4 gives for X3 as it amends it, with the `//!`
//! line the reviewer of `192061e` asked for (I1), so that the crate is
//! documented. Any change to `tools/cli/xfsz/src/lib.rs` or to its
//! manifest, a comment or a line feed included, must be made here too, in a
//! reviewed change: that is what pins them. The manifest is pinned so that
//! it names no other file for Cargo to compile as the exception.

/// The one Rust source of the repository that may hold `unsafe`.
pub const EXCEPTION: &str = "tools/cli/xfsz/src/lib.rs";

/// Its manifest, the one whose lint table is not `[lints] workspace = true`.
pub const EXCEPTION_MANIFEST: &str = "tools/cli/xfsz/Cargo.toml";

/// The source of `main` of the `vertex` command.
pub const MAIN: &str = "tools/cli/src/main.rs";

/// The manifest that says which file is the `vertex` binary.
pub const COMMAND_MANIFEST: &str = "tools/cli/Cargo.toml";

/// The name of the binary whose `main` must begin with the call.
pub const BINARY: &str = "vertex";

/// The path of [`MAIN`] in [`COMMAND_MANIFEST`].
pub const BINARY_PATH: &str = "src/main.rs";

/// The statement `main` begins with, as tokens.
pub const CALL: [&str; 7] = [
    "vertex_xfsz",
    ":",
    ":",
    "ignore_file_size_signal",
    "(",
    ")",
    ";",
];

/// [`EXCEPTION`], byte for byte.
pub const PINNED: &str = r##"//! The one crate of the workspace that may use `unsafe` (ADR-0011 X3, as
//! amended by ADR-0012): the call that ignores SIGXFSZ, and the start of the
//! `vertex` command, which runs before the Rust runtime's.
//!
//! Before `main`, the Rust runtime asks `poll` which of descriptors 0, 1 and
//! 2 are closed or opened with `O_PATH`. It opens `/dev/null` once for the
//! first of those and duplicates it for the others, opening it again where a
//! duplicate fails, and it ends the process with SIGABRT when an open fails
//! (issues #69 and #79). The start runs first, from `.init_array`, makes the
//! same `poll`, and does one of five things:
//!
//! - when `poll` fails, or reports all three usable, it returns, having made
//!   no other call;
//! - when the runtime's opens of `/dev/null` would succeed, it returns, and
//!   the runtime does what it does without it;
//! - when `fcntl` does not show each descriptor `poll` reported to be closed
//!   or opened with `O_PATH`, it returns, and the runtime decides;
//! - otherwise it puts an epoll descriptor of its own, close-on-exec, on
//!   each of the three that is closed or opened with `O_PATH`, lowest first;
//! - when that cannot be done either, it ends the process with status 2,
//!   after one line on standard error if standard error is usable.

/// Ignores SIGXFSZ, as the Rust runtime ignores SIGPIPE before `main` (ADR-0011).
#[cfg(all(target_os = "linux", target_arch = "x86_64"))]
pub fn ignore_file_size_signal() {
    linux::ignore_file_size_signal();
}

/// Elsewhere it does nothing: the constants it uses are Linux x86-64's.
#[cfg(not(all(target_os = "linux", target_arch = "x86_64")))]
pub fn ignore_file_size_signal() {}

/// The start, in safe code. The foreign calls are in [`linux`].
#[cfg(all(target_os = "linux", target_arch = "x86_64"))]
mod start {
    use super::linux::{self, Made, Seen};
    use std::ffi::c_int;
    use std::io::{self, Write};
    use std::os::fd::{AsRawFd, IntoRawFd};

    /// The status when a standard descriptor can be neither left to the
    /// runtime nor filled: neither 0 nor 1 (section 6.3, C12).
    const CANNOT_START: i32 = 2;

    /// Called once by the C library, before the Rust runtime's start.
    pub extern "C" fn run() {
        let Some(invalid) = linux::invalid_standard_descriptors() else {
            return;
        };
        let count = invalid.iter().filter(|invalid| **invalid).count();
        if count == 0 {
            return;
        }
        if null_opens(count) {
            return;
        }
        let Some(seen) = classify(invalid) else {
            return;
        };
        if let Err((fd, error)) = fill(seen) {
            end(fd, &error, !invalid[2]);
        }
    }

    /// What each of the three is, when `fcntl` shows each that `poll`
    /// reported to be closed or opened with `O_PATH`; `None` otherwise.
    fn classify(invalid: [bool; 3]) -> Option<[Seen; 3]> {
        let mut seen = [Seen::Usable, Seen::Usable, Seen::Usable];
        for (fd, (slot, invalid)) in (0..).zip(seen.iter_mut().zip(invalid)) {
            if invalid {
                *slot = linux::invalid_descriptor(fd)?;
            }
        }
        Some(seen)
    }

    /// Whether the runtime's opens of `/dev/null` for `count` descriptors
    /// would succeed. It opens the file once and duplicates that descriptor
    /// for each of the others, and opens the file again where a duplicate
    /// fails; the same calls, with the same flags, are made here, all held
    /// at once, so each lands on the number the runtime's would. Each is
    /// closed again on return.
    fn null_opens(count: usize) -> bool {
        let mut made: [Option<Made>; 3] = [None, None, None];
        let mut source: Option<usize> = None;
        for index in 0..count.min(made.len()) {
            let duplicate = source
                .and_then(|source| made[source].as_ref())
                .and_then(|made| made.duplicate().ok());
            made[index] = match duplicate {
                Some(duplicate) => Some(duplicate),
                None => match Made::open_null() {
                    Ok(opened) => {
                        source = Some(index);
                        Some(opened)
                    }
                    Err(_) => return false,
                },
            };
        }
        true
    }

    /// Puts a placeholder on each of the three that is not usable, lowest
    /// first. The kernel gives a new descriptor the lowest free number, and
    /// each lower one is open by then, so each lands where it is wanted.
    fn fill(seen: [Seen; 3]) -> Result<(), (c_int, io::Error)> {
        for (fd, seen) in (0..).zip(seen) {
            match seen {
                Seen::Usable => continue,
                Seen::Closed => {}
                Seen::Path(path) => path.close(),
            }
            let placeholder = linux::placeholder().map_err(|error| (fd, error))?;
            if placeholder.as_raw_fd() != fd {
                let error = io::Error::other("the placeholder landed on another number");
                return Err((fd, error));
            }
            // Kept open on its number until the process ends.
            let _kept: c_int = placeholder.into_raw_fd();
        }
        Ok(())
    }

    /// Ends the process before the runtime starts. SIGPIPE and SIGXFSZ are
    /// ignored first, as the runtime and `main` would ignore them, so that
    /// the line cannot end the process by either signal.
    fn end(fd: c_int, error: &io::Error, standard_error: bool) -> ! {
        linux::ignore_write_signals();
        if standard_error {
            let _ = writeln!(
                io::stderr(),
                "vertex: cannot start: descriptor {fd} is closed or open only as a path, and \
                 neither /dev/null nor a placeholder can be put on it: {error}"
            );
        }
        std::process::exit(CANNOT_START)
    }
}

/// The foreign calls and the entry in `.init_array`, each behind a safe
/// function or type.
#[cfg(all(target_os = "linux", target_arch = "x86_64"))]
#[allow(unsafe_code)]
mod linux {
    use std::ffi::{c_char, c_int, c_short, c_ulong};
    use std::io;
    use std::os::fd::{FromRawFd, OwnedFd};

    /// SIGPIPE on Linux x86-64.
    const SIGPIPE: c_int = 13;
    /// SIGXFSZ on Linux x86-64.
    const SIGXFSZ: c_int = 25;
    /// `SIG_IGN`: the handler 1.
    const SIG_IGN: usize = 1;
    /// `poll`'s report of a descriptor that is not open (or opened with
    /// `O_PATH`, which `poll` does not see).
    const POLLNVAL: c_short = 0x20;
    /// `fcntl`'s command that reads the status flags.
    const F_GETFL: c_int = 3;
    /// `open`'s flag for reading and writing.
    const O_RDWR: c_int = 2;
    /// The error of a descriptor that is not open.
    const EBADF: i32 = 9;
    /// The status flag of a descriptor opened with `O_PATH`.
    const O_PATH: c_int = 0o1000_0000;
    /// `epoll_create1`'s flag for close-on-exec.
    const EPOLL_CLOEXEC: c_int = 0o200_0000;

    /// One entry of `poll`'s array, as the C library lays it out.
    #[repr(C)]
    struct PollEntry {
        /// The descriptor asked about.
        fd: c_int,
        /// The events asked for: none.
        events: c_short,
        /// The events reported.
        revents: c_short,
    }

    unsafe extern "C" {
        /// The C library's `signal`, which the standard library already links.
        fn signal(signum: c_int, handler: usize) -> usize;
        /// The C library's `poll`, which the standard library already links.
        fn poll(entries: *mut PollEntry, count: c_ulong, timeout: c_int) -> c_int;
        /// The C library's `fcntl`, which the standard library already links.
        fn fcntl(fd: c_int, cmd: c_int, ...) -> c_int;
        /// The C library's `open64`, which the standard library already links.
        fn open64(path: *const c_char, flags: c_int, ...) -> c_int;
        /// The C library's `dup`, which the standard library already links.
        fn dup(fd: c_int) -> c_int;
        /// The C library's `close`, which the standard library already links.
        fn close(fd: c_int) -> c_int;
        /// The C library's `epoll_create1`.
        fn epoll_create1(flags: c_int) -> c_int;
    }

    /// The start: the C library calls each entry of `.init_array` once,
    /// before it calls the Rust runtime's start.
    #[used]
    #[unsafe(link_section = ".init_array")]
    static START: extern "C" fn() = super::start::run;

    /// See [`super::ignore_file_size_signal`].
    pub fn ignore_file_size_signal() {
        ignore(SIGXFSZ);
    }

    /// Ignores SIGPIPE and SIGXFSZ, so that the start's one line ends the
    /// process by neither.
    pub fn ignore_write_signals() {
        ignore(SIGPIPE);
        ignore(SIGXFSZ);
    }

    /// Ignores `signum`, which is SIGPIPE or SIGXFSZ.
    fn ignore(signum: c_int) {
        // SAFETY: see "Why it is sound" (ADR-0011, ADR-0012 W4).
        let _ = unsafe { signal(signum, SIG_IGN) };
    }

    /// Which of descriptors 0, 1 and 2 `poll` reports invalid, asked as the
    /// runtime asks next: the three, no events, timeout 0. `None` when
    /// `poll` fails, whatever the error.
    pub fn invalid_standard_descriptors() -> Option<[bool; 3]> {
        let mut entries = [0, 1, 2].map(|fd| PollEntry {
            fd,
            events: 0,
            revents: 0,
        });
        // SAFETY: `entries` is an array of three entries laid out as the C
        // library's, alive across the call; `poll` reads the three and
        // writes only their `revents`, and touches no other memory.
        let result = unsafe { poll(entries.as_mut_ptr(), 3, 0) };
        if result == -1 {
            return None;
        }
        Some(entries.map(|entry| entry.revents & POLLNVAL != 0))
    }

    /// What one of descriptors 0, 1 and 2 is when the start looks at it.
    pub enum Seen {
        /// Open for reading, writing or both.
        Usable,
        /// Not open.
        Closed,
        /// Open with `O_PATH`, so neither readable nor writable.
        Path(Path),
    }

    /// One of descriptors 0, 1 and 2, found open with `O_PATH`.
    pub struct Path(c_int);

    impl Path {
        /// Closes it.
        pub fn close(self) {
            drop(Made(self.0));
        }
    }

    /// What `fd`, which `poll` reported invalid, is: closed when `fcntl`
    /// gives `EBADF`, a path when its flags hold `O_PATH`, and `None` for
    /// anything else, which the start leaves to the runtime.
    pub fn invalid_descriptor(fd: c_int) -> Option<Seen> {
        // SAFETY: `F_GETFL` takes no third argument; the call reads the
        // flags of a descriptor number, any number, and touches no memory.
        let flags = unsafe { fcntl(fd, F_GETFL) };
        if flags == -1 {
            return match io::Error::last_os_error().raw_os_error() {
                Some(EBADF) => Some(Seen::Closed),
                _ => None,
            };
        }
        if flags & O_PATH != 0 {
            Some(Seen::Path(Path(fd)))
        } else {
            None
        }
    }

    /// A descriptor the start made or found, closed when dropped.
    pub struct Made(c_int);

    impl Made {
        /// `/dev/null`, opened for reading and writing as the runtime opens
        /// it, by the same call with the same flags, `O_RDWR` alone, on the
        /// lowest free number.
        pub fn open_null() -> io::Result<Made> {
            // SAFETY: the path is a C string literal, the bytes `/dev/null`
            // and a terminating zero, alive for the whole program; `open64`
            // reads them up to the zero and touches no other memory, and
            // without `O_CREAT` it takes no mode. A descriptor it returns is
            // new, and nothing else holds it.
            let fd = unsafe { open64(c"/dev/null".as_ptr(), O_RDWR) };
            if fd == -1 {
                Err(io::Error::last_os_error())
            } else {
                Ok(Made(fd))
            }
        }

        /// A duplicate of it, on the lowest free number, as the runtime's
        /// `dup` makes it.
        pub fn duplicate(&self) -> io::Result<Made> {
            // SAFETY: `dup` takes a number and touches no memory. A
            // descriptor it returns is new, and nothing else holds it.
            let fd = unsafe { dup(self.0) };
            if fd == -1 {
                Err(io::Error::last_os_error())
            } else {
                Ok(Made(fd))
            }
        }
    }

    impl Drop for Made {
        fn drop(&mut self) {
            // SAFETY: a `Made` holds a descriptor `open_null` or `duplicate`
            // made, or one of 0, 1 and 2 found open with `O_PATH`, which no
            // Rust object owns before the runtime starts: the standard
            // library's `Stdin`, `Stdout` and `Stderr` do not own theirs.
            // Each `Made` is dropped once, so each is closed once.
            let _ = unsafe { close(self.0) };
        }
    }

    /// A new epoll descriptor, close-on-exec, on the lowest free number.
    pub fn placeholder() -> io::Result<OwnedFd> {
        // SAFETY: `epoll_create1` takes a number and touches no memory. A
        // descriptor it returns is new, and nothing else holds it.
        unsafe {
            let fd = epoll_create1(EPOLL_CLOEXEC);
            if fd == -1 {
                Err(io::Error::last_os_error())
            } else {
                Ok(OwnedFd::from_raw_fd(fd))
            }
        }
    }
}
"##;

/// [`EXCEPTION_MANIFEST`], byte for byte, so that it names no other source
/// than [`EXCEPTION`] for Cargo to compile (the reviewer of `6be7420`'s
/// R61-1). Any change to `tools/cli/xfsz/Cargo.toml` must be made here too.
pub const PINNED_MANIFEST: &str = r##"[package]
name = "vertex-xfsz"
description = "The `vertex` command's start, before the Rust runtime's, and its call that ignores SIGXFSZ (ADR-0011, ADR-0012 W4)."
version.workspace = true
edition.workspace = true
rust-version.workspace = true
license.workspace = true
publish.workspace = true

# The workspace's lints, except `unsafe_code`: the workspace forbids it, and
# this crate denies it so that its module `linux` may allow it (ADR-0011,
# ADR-0012 W4). A table of the crate's own replaces the workspace's
# entirely, so the workspace's other lints are repeated here; a test
# compares the two.
[lints.rust]
unsafe_code = "deny"
missing_docs = "warn"

[lints.clippy]
cast_possible_truncation = "warn"
cast_possible_wrap = "warn"
cast_sign_loss = "warn"
dbg_macro = "warn"
todo = "warn"
unimplemented = "warn"
"##;
