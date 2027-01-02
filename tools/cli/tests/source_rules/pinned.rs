//! The exception's text and where the rules look for it (ADR-0011, X3,
//! item 1 of "What `forbid` and the check are").
//!
//! The text is the one ADR-0012 W4 gives for X3 as it amends it, with the `//!`
//! line the reviewer of `192061e` asked for (I1), so that the crate is
//! documented, with the entry point of the statically linked command, which
//! ADR-0017 U1 adds to it, and with the start as RFC-0006 amends W4's. Any
//! change to `tools/cli/xfsz/src/lib.rs` or to its manifest, a comment or a
//! line feed included, must be made here too, in a reviewed change: that is
//! what pins them. A change to the start's text is an amendment of RFC-0006
//! besides, and one to the entry's text of U1. The manifest is pinned so that
//! it names no other file for Cargo to compile as the exception.

/// The one Rust source of the repository that may hold `unsafe` and, once,
/// `global_asm`.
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
//! amended by ADR-0012, ADR-0017 and RFC-0006): the call that ignores
//! SIGXFSZ, the start of the `vertex` command, which runs before the Rust
//! runtime's, and the entry point of the statically linked command, which
//! runs before the C library's start.
//!
//! Before `main`, the Rust runtime asks `poll` which of descriptors 0, 1 and
//! 2 are closed or opened with `O_PATH`. It opens `/dev/null` once for the
//! first of those and duplicates it for the others, opening it again where a
//! duplicate fails, and it ends the process with SIGABRT when an open fails
//! (issues #69 and #79). The start runs first, from `.init_array`, makes the
//! same `poll`, and does one of six things:
//!
//! - when `poll` reports all three usable, it returns, having made no other
//!   call, and so it does when `poll` fails, unless as in the next case;
//! - when `poll` fails with an error after which the runtime asks `fcntl`
//!   instead, it asks the same first, opens `/dev/null` for each that is
//!   closed, as the runtime would, and leaves it open, and puts an epoll
//!   descriptor where that open fails; but where `fcntl` answers for one
//!   with an error other than `EBADF`, it returns without opening anything
//!   (RFC-0006);
//! - when the runtime's opens of `/dev/null` would succeed, it returns, and
//!   the runtime does what it does without it;
//! - when `fcntl` shows one that `poll` reported to be open without
//!   `O_PATH`, it returns, and the runtime decides;
//! - otherwise it puts an epoll descriptor of its own, close-on-exec, on
//!   each of the three that `poll` reported, lowest first;
//! - when that cannot be done either, it ends the process with status 2,
//!   after one line on standard error if standard error is usable.
//!
//! The entry, `vertex_entry`, is compiled only with `crt-static`, and runs
//! only in an executable linked with `-e vertex_entry`. In secure-execution
//! mode it puts a file on each of descriptors 0, 1 and 2 that is closed,
//! before the C library's start looks at them (issue #78). In any other it
//! makes no system call and goes on to that start.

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

    /// Room for the line of [`end`], which has fewer than 200 bytes with any
    /// error text of the C library.
    const LINE_BYTES: usize = 512;

    /// Called once by the C library, before the Rust runtime's start.
    pub extern "C" fn run() {
        let invalid = match linux::invalid_standard_descriptors() {
            Ok(invalid) => invalid,
            Err(error) if linux::runtime_asks_fcntl(&error) => return fill_as_the_fallback(),
            Err(_) => return,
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

    /// Where `poll` fails as it does under a low limit on open files, the
    /// runtime asks `fcntl(F_GETFD)` of 0, 1 and 2 in turn, opens `/dev/null`
    /// for each that is closed before it asks of the next, and ends the
    /// process where an open fails. This does it first, asks of all three
    /// before it opens, and puts a placeholder where an open fails
    /// (RFC-0006). Where one answer is an error other than `EBADF`, it opens
    /// nothing and the runtime has all three: that one may be closed, and
    /// what is meant for a higher number would land on it. Otherwise, if the
    /// answers are true, each lands on its own number and the runtime finds
    /// none closed. What is opened here stays open. One open only as a path
    /// is left: no `poll` has called it unusable, and the runtime leaves it.
    fn fill_as_the_fallback() {
        let [Some(first), Some(second), Some(third)] = [0, 1, 2].map(linux::is_closed) else {
            return;
        };
        let closed = [first, second, third];
        let mut opened: Option<Made> = None;
        for (fd, closed_here) in (0..).zip(closed) {
            if !closed_here {
                continue;
            }
            if let Some(duplicate) = opened.as_ref().and_then(|made| made.duplicate().ok()) {
                duplicate.keep();
            } else if let Ok(null) = Made::open_null() {
                if let Some(before) = opened.replace(null) {
                    before.keep();
                }
            } else if let Err(error) = put_placeholder(fd) {
                end(fd, &error, !closed[2]);
            }
        }
        if let Some(opened) = opened {
            opened.keep();
        }
    }

    /// What each of the three is; `None` when `fcntl` shows one that `poll`
    /// reported to be open without `O_PATH`.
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
            put_placeholder(fd).map_err(|error| (fd, error))?;
        }
        Ok(())
    }

    /// Puts a placeholder on `fd`, the lowest free number.
    fn put_placeholder(fd: c_int) -> io::Result<()> {
        let placeholder = linux::placeholder()?;
        if placeholder.as_raw_fd() != fd {
            return Err(io::Error::other("the placeholder landed on another number"));
        }
        // Kept open on its number until the process ends.
        let _kept: c_int = placeholder.into_raw_fd();
        Ok(())
    }

    /// Ends the process before the runtime starts. SIGPIPE and SIGXFSZ are
    /// ignored first, as the runtime and `main` would ignore them, so that
    /// the line cannot end the process by either signal.
    fn end(fd: c_int, error: &io::Error, standard_error: bool) -> ! {
        linux::ignore_write_signals();
        if standard_error {
            // Put together first, so that it is one write, and not on the
            // heap, which may be what the system has none of.
            let mut line = [0; LINE_BYTES];
            let mut rest = &mut line[..];
            let _ = writeln!(
                rest,
                "vertex: cannot start: descriptor {fd} is closed or open only as a path, and \
                 neither /dev/null nor a placeholder can be put on it: {error}"
            );
            let unused = rest.len();
            let _ = io::stderr().write_all(&line[..LINE_BYTES - unused]);
        }
        std::process::exit(CANNOT_START)
    }
}

/// The foreign calls and the entry in `.init_array`, each behind a safe
/// function or type, and the entry point of the statically linked command.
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
    /// `fcntl`'s command that reads the descriptor's flags.
    const F_GETFD: c_int = 1;
    /// `fcntl`'s command that reads the status flags.
    const F_GETFL: c_int = 3;
    /// `open`'s flag for reading and writing.
    const O_RDWR: c_int = 2;
    /// The error of a descriptor that is not open.
    const EBADF: i32 = 9;
    /// The error of `poll` after which the runtime asks `poll` again.
    const EINTR: i32 = 4;
    /// The errors of `poll` after which the runtime asks `fcntl`.
    const EAGAIN: i32 = 11;
    const ENOMEM: i32 = 12;
    const EINVAL: i32 = 22;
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
    /// runtime asks next: the three, no events, timeout 0, and again after
    /// `EINTR`.
    pub fn invalid_standard_descriptors() -> io::Result<[bool; 3]> {
        let mut entries = [0, 1, 2].map(|fd| PollEntry {
            fd,
            events: 0,
            revents: 0,
        });
        loop {
            // SAFETY: `entries` is an array of three entries laid out as the
            // C library's, alive across the call; `poll` reads the three and
            // writes only their `revents`, and touches no other memory.
            let result = unsafe { poll(entries.as_mut_ptr(), 3, 0) };
            if result != -1 {
                return Ok(entries.map(|entry| entry.revents & POLLNVAL != 0));
            }
            let error = io::Error::last_os_error();
            if error.raw_os_error() != Some(EINTR) {
                return Err(error);
            }
        }
    }

    /// Whether the runtime, after this error of `poll`, asks `fcntl`.
    pub fn runtime_asks_fcntl(error: &io::Error) -> bool {
        matches!(error.raw_os_error(), Some(EINVAL | ENOMEM | EAGAIN))
    }

    /// The answer of `fcntl` to `command`, `F_GETFD` or `F_GETFL`.
    fn flags(fd: c_int, command: c_int) -> io::Result<c_int> {
        // SAFETY: neither command takes a third argument; the call reads
        // the flags of a descriptor number, any number, and touches no
        // memory.
        let flags = unsafe { fcntl(fd, command) };
        if flags == -1 {
            Err(io::Error::last_os_error())
        } else {
            Ok(flags)
        }
    }

    /// Whether `fd` is closed, asked as the runtime asks after `poll` failed.
    /// `None` is an error that does not tell.
    pub fn is_closed(fd: c_int) -> Option<bool> {
        match flags(fd, F_GETFD) {
            Ok(_) => Some(false),
            Err(error) if error.raw_os_error() == Some(EBADF) => Some(true),
            Err(_) => None,
        }
    }

    /// What one of descriptors 0, 1 and 2 is when the start looks at it.
    pub enum Seen {
        /// Open for reading, writing or both.
        Usable,
        /// Not open.
        Closed,
        /// Open with `O_PATH`, so neither readable nor writable; or, where
        /// `fcntl` is refused, either that or not open.
        Path(Path),
    }

    /// One of descriptors 0, 1 and 2, which `poll` reported invalid and
    /// `fcntl` did not show to be closed, or open without `O_PATH`.
    pub struct Path(c_int);

    impl Path {
        /// Closes it, where it is open.
        pub fn close(self) {
            drop(Made(self.0));
        }
    }

    /// What `fd`, which `poll` reported invalid, is: closed when `fcntl`
    /// gives `EBADF`, a path when its flags hold `O_PATH`, one of the two
    /// when `fcntl` is refused with another error, and `None` for flags
    /// without `O_PATH`, which the start leaves to the runtime.
    pub fn invalid_descriptor(fd: c_int) -> Option<Seen> {
        match flags(fd, F_GETFL) {
            Err(error) if error.raw_os_error() == Some(EBADF) => Some(Seen::Closed),
            Err(_) => Some(Seen::Path(Path(fd))),
            Ok(flags) if flags & O_PATH != 0 => Some(Seen::Path(Path(fd))),
            Ok(_) => None,
        }
    }

    /// A descriptor the start made or found, closed when dropped, unless
    /// [`Made::keep`] leaves it open.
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

        /// Leaves it open on its number until the process ends.
        pub fn keep(self) {
            std::mem::forget(self);
        }
    }

    impl Drop for Made {
        fn drop(&mut self) {
            // SAFETY: a `Made` holds a descriptor `open_null` or `duplicate`
            // made, or one of 0, 1 and 2 that `poll` reported invalid and
            // `fcntl` did not show usable: open with `O_PATH`, or not open,
            // where the call fails and changes nothing. No Rust object owns
            // one of the three before the runtime starts: the standard
            // library's `Stdin`, `Stdout` and `Stderr` do not own theirs.
            // Each `Made` is dropped at most once, and the process has one
            // thread, so no descriptor that another holds is closed. That
            // assumes that nothing else opens or closes descriptors here: no
            // signal handler, and no thread of a library loaded before. The
            // call is not repeated after an error: after `EINTR`, Linux has
            // freed the number.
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

    // The entry point of the statically linked command (ADR-0017; issue
    // #78). The kernel enters the process here, before the C library's
    // start. In secure-execution mode that start opens a file of its own on
    // a closed descriptor 0, 1 or 2, and stops the process at `hlt` when it
    // cannot. So where `AT_SECURE` is set, each of the three that
    // `fcntl(F_GETFD)` finds closed gets `/dev/null` here, or else an epoll
    // descriptor; where neither can be put on it, the process ends with
    // status 2, after one line where standard error was not closed. Then,
    // and at once where `AT_SECURE` is not set, it jumps to the C library's
    // `_start` with the stack pointer and `rdx` as the kernel left them.
    //
    // SAFETY: see "The entry's safety argument" (ADR-0017). Only system
    // calls: no relocation, no thread-local storage and no IFUNC is ready.
    #[cfg(target_feature = "crt-static")]
    std::arch::global_asm!(
        ".pushsection .text.vertex_entry,\"ax\",@progbits",
        ".globl vertex_entry",
        ".hidden vertex_entry",
        ".type vertex_entry,@function",
        "vertex_entry:",
        "    mov r12, rdx",
        "    mov r13, rsp",
        // argc, argv and its null, envp and its null, then the vector.
        "    mov rcx, qword ptr [rsp]",
        "    lea rsi, [rsp + 8*rcx + 16]",
        ".Lvx_env:",
        "    mov rax, qword ptr [rsi]",
        "    add rsi, 8",
        "    test rax, rax",
        "    jnz .Lvx_env",
        ".Lvx_aux:",
        "    mov rax, qword ptr [rsi]",
        "    test rax, rax",
        "    jz .Lvx_go",
        "    cmp rax, 23",
        "    je .Lvx_secure",
        "    add rsi, 16",
        "    jmp .Lvx_aux",
        ".Lvx_secure:",
        "    cmp qword ptr [rsi + 8], 0",
        "    je .Lvx_go",
        // r14: bit N set where fcntl(N, F_GETFD) gives EBADF.
        "    xor ebx, ebx",
        "    xor r14d, r14d",
        ".Lvx_ask:",
        "    mov eax, 72",
        "    mov edi, ebx",
        "    mov esi, 1",
        "    syscall",
        "    cmp rax, -9",
        "    jne .Lvx_asked",
        "    bts r14d, ebx",
        ".Lvx_asked:",
        "    inc ebx",
        "    cmp ebx, 3",
        "    jb .Lvx_ask",
        // Each closed one, lowest first, so that each lands on its number.
        "    xor ebx, ebx",
        ".Lvx_fill:",
        "    bt r14d, ebx",
        "    jnc .Lvx_next",
        // openat(AT_FDCWD, "/dev/null", O_WRONLY|O_NONBLOCK|O_NOFOLLOW) for
        // 0, O_RDONLY|O_NONBLOCK|O_NOFOLLOW for 1 and 2: the C library's
        // modes, and O_NONBLOCK so that a FIFO does not make the open wait.
        // fcntl(N, F_SETFL, 0) clears it once the file is on N. Its result is
        // not read: the command reads nothing through 1 or 2 and writes
        // nothing through 0, so the flag, left set, changes nothing (ADR-0017).
        "    mov eax, 257",
        "    mov rdi, -100",
        "    lea rsi, [rip + .Lvx_null]",
        "    mov edx, 0x20800",
        "    test ebx, ebx",
        "    jnz .Lvx_flags",
        "    mov edx, 0x20801",
        ".Lvx_flags:",
        "    xor r10d, r10d",
        "    syscall",
        "    cmp rax, rbx",
        "    jne .Lvx_other",
        "    mov eax, 72",
        "    mov edi, ebx",
        "    mov esi, 4",
        "    xor edx, edx",
        "    syscall",
        "    jmp .Lvx_next",
        ".Lvx_other:",
        "    test rax, rax",
        "    js .Lvx_place",
        "    mov rdi, rax",
        "    mov eax, 3",
        "    syscall",
        ".Lvx_place:",
        // epoll_create1(EPOLL_CLOEXEC), which must land on that number.
        "    mov eax, 291",
        "    mov edi, 0x80000",
        "    syscall",
        "    cmp rax, rbx",
        "    je .Lvx_next",
        "    test rax, rax",
        "    js .Lvx_end",
        "    mov rdi, rax",
        "    mov eax, 3",
        "    syscall",
        "    jmp .Lvx_end",
        ".Lvx_next:",
        "    inc ebx",
        "    cmp ebx, 3",
        "    jb .Lvx_fill",
        ".Lvx_go:",
        "    mov rsp, r13",
        "    mov rdx, r12",
        "    jmp _start",
        // The end: SIGPIPE and SIGXFSZ blocked, one line where standard
        // error was not closed, status 2.
        ".Lvx_end:",
        "    mov eax, 0x1001000",
        "    push rax",
        "    mov eax, 14",
        "    xor edi, edi",
        "    mov rsi, rsp",
        "    xor edx, edx",
        "    mov r10d, 8",
        "    syscall",
        "    bt r14d, 2",
        "    jc .Lvx_exit",
        "    mov eax, 1",
        "    mov edi, 2",
        "    lea rsi, [rip + .Lvx_line0]",
        "    imul rcx, rbx, 103",
        "    add rsi, rcx",
        "    mov edx, 103",
        "    syscall",
        ".Lvx_exit:",
        "    mov eax, 231",
        "    mov edi, 2",
        "    syscall",
        "    hlt",
        ".size vertex_entry, . - vertex_entry",
        ".popsection",
        ".pushsection .rodata.vertex_entry,\"a\",@progbits",
        ".Lvx_null:",
        "    .asciz \"/dev/null\"",
        ".Lvx_line0:",
        "    .ascii \"vertex: cannot start: descriptor 0 is closed, and neither /dev/null nor a placeholder can be put on it\\n\"",
        ".Lvx_line1:",
        "    .ascii \"vertex: cannot start: descriptor 1 is closed, and neither /dev/null nor a placeholder can be put on it\\n\"",
        "    .ascii \"vertex: cannot start: descriptor 2 is closed, and neither /dev/null nor a placeholder can be put on it\\n\"",
        ".popsection",
    );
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
