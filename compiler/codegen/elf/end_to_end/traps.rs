//! The traps of ADR-0005 and specification section 5.2, run: the status,
//! the one line on standard error, and the status again with standard
//! error closed, with standard error a pipe that nobody reads, and with
//! standard error a file under a limit on file size (ADR-0014, Y1).

use super::{
    BY_ZERO, OVERFLOW, Permit, Run, Scratch, Stderr, TIME_LIMIT, TRAP_STATUS, assert_main,
    assert_program, built, finish, forking, run, run_with,
};
use crate::codegen::elf::write_executable;
use crate::codegen::x86_64::{Encoder, Reg};
use std::cmp::Ordering;
use std::fs;
use std::path::Path;
use std::process::{Command, Stdio};
use std::sync::OnceLock;

const MIN: &str = "(-9223372036854775807 - 1)";

/// The fixtures of the ADR's validation section that trap, each with its
/// message.
fn trapping() -> [(String, &'static str); 3] {
    [
        ("return 1 / 0".to_owned(), BY_ZERO),
        ("return 1 % 0".to_owned(), BY_ZERO),
        (format!("return {MIN} / -1"), OVERFLOW),
    ]
}

#[test]
#[cfg_attr(
    not(all(target_os = "linux", target_arch = "x86_64")),
    ignore = "requires Linux x86-64 to execute the emitted ELF"
)]
fn division_and_remainder_by_zero_and_the_overflow_trap() {
    for (body, message) in trapping() {
        assert_main(&body, TRAP_STATUS, message);
    }
    assert_main(&format!("return {MIN} % -1"), 0, "");
    assert_main(&format!("return {MIN} / 1"), 0, "");
}

#[test]
#[cfg_attr(
    not(all(target_os = "linux", target_arch = "x86_64")),
    ignore = "requires Linux x86-64 to execute the emitted ELF"
)]
fn a_trap_with_operands_that_are_not_constants() {
    let divide = |a: &str, b: &str| {
        format!(
            "fn divide(a: i64, b: i64) -> i64 {{ return a / b }}
             fn remainder(a: i64, b: i64) -> i64 {{ return a % b }}
             fn main() -> i64 {{ return divide({a}, {b}) + remainder({a}, {b}) }}"
        )
    };
    assert_program(&divide("7", "0"), TRAP_STATUS, BY_ZERO);
    assert_program(&divide(MIN, "-1"), TRAP_STATUS, OVERFLOW);
    // -7 / 2 + -7 % 2 = -3 + -1.
    assert_program(&divide("-7", "2"), 252, "");
    // Deep in a recursion, with an argument on the stack.
    let deep = "fn down(n: i64, a: i64, b: i64, c: i64, d: i64, e: i64, divisor: i64) -> i64 {
            if n == 0 { return 1 / divisor }
            return down(n - 1, a, b, c, d, e, divisor)
        }
        fn main() -> i64 { return down(30, 1, 2, 3, 4, 5, 0) }";
    assert_program(deep, TRAP_STATUS, BY_ZERO);
    let statement = "fn fail() -> i64 { return 1 % 0 }
        fn main() -> i64 { fail(); return 0 }";
    assert_program(statement, TRAP_STATUS, BY_ZERO);
}

/// Operands run from left to right, so the trap that happens is the one in
/// the first operand that traps.
#[test]
#[cfg_attr(
    not(all(target_os = "linux", target_arch = "x86_64")),
    ignore = "requires Linux x86-64 to execute the emitted ELF"
)]
fn the_first_operand_that_traps_decides_the_message() {
    let overflow = format!("{MIN} / -1");
    assert_main(&format!("return 1 / 0 + {overflow}"), TRAP_STATUS, BY_ZERO);
    assert_main(&format!("return {overflow} + 1 / 0"), TRAP_STATUS, OVERFLOW);
    let call = |arguments: &str| {
        format!(
            "fn second(a: i64, b: i64) -> i64 {{ return b }}
             fn main() -> i64 {{ return second({arguments}) }}"
        )
    };
    assert_program(&call(&format!("1 % 0, {overflow}")), TRAP_STATUS, BY_ZERO);
    assert_program(&call(&format!("{overflow}, 1 % 0")), TRAP_STATUS, OVERFLOW);
}

#[test]
#[cfg_attr(
    not(all(target_os = "linux", target_arch = "x86_64")),
    ignore = "requires Linux x86-64 to execute the emitted ELF"
)]
fn a_trap_exits_70_with_standard_error_closed() {
    for (body, _) in trapping() {
        let source = format!("fn main() -> i64 {{\n{body}\n}}");
        run_with(&built(&source), Stderr::Closed).assert_exits(TRAP_STATUS, "", &source);
    }
}

#[test]
#[cfg_attr(
    not(all(target_os = "linux", target_arch = "x86_64")),
    ignore = "requires Linux x86-64 to execute the emitted ELF"
)]
fn a_trap_exits_70_when_nobody_reads_standard_error() {
    for (body, _) in trapping() {
        let source = format!("fn main() -> i64 {{\n{body}\n}}");
        run_with(&built(&source), Stderr::BrokenPipe).assert_exits(TRAP_STATUS, "", &source);
    }
}

/// A program that writes `bad\n` to descriptor 2 without blocking any
/// signal and then exits 70: a trap's write and exit without its mask.
fn unmasked() -> Vec<u8> {
    let mut e = Encoder::new();
    let message = e.label();
    e.lea_rip(Reg::Rsi, message).unwrap();
    e.mov_imm64(Reg::Rdx, 4);
    e.mov_imm64(Reg::Rdi, 2);
    e.mov_imm64(Reg::Rax, 1);
    e.syscall();
    e.mov_imm64(Reg::Rdi, 70);
    e.mov_imm64(Reg::Rax, 231);
    e.syscall();
    e.bind(message).unwrap();
    e.data(b"bad\n");
    write_executable(&e.finish().unwrap(), 0).unwrap()
}

/// The program of [`unmasked`]. Under the same conditions as the tests
/// above it is killed by SIGPIPE: so the pipe of those tests really has no
/// reader when the trap writes, and SIGPIPE really has its default action
/// there, and only the trap's own mask lets it exit 70.
#[test]
#[cfg_attr(
    not(all(target_os = "linux", target_arch = "x86_64")),
    ignore = "requires Linux x86-64 to execute the emitted ELF"
)]
fn without_the_mask_the_same_write_is_killed_by_sigpipe() {
    let image = unmasked();
    let broken = run_with(&image, Stderr::BrokenPipe);
    assert_eq!(
        (broken.status, broken.signal),
        (None, Some(13)),
        "{broken:?}"
    );
    run_with(&image, Stderr::Closed).assert_exits(70, "", "closed");
    run(&image).assert_exits(70, "bad\n", "captured");
}

// A trap with standard error a regular file under a limit on the size of
// the files a process may write (`ulimit -f`, `RLIMIT_FSIZE`):
// specification section 5.2 (T1, Y1) and ADR-0014, "What the implementing
// step does". A write that starts at or past the limit fails with EFBIG and
// raises SIGXFSZ, which ends the process unless it is blocked or ignored; a
// write that starts below the limit is cut short there and returns. The
// trap blocks SIGXFSZ with SIGPIPE, so it exits 70 either way, having
// written at most the part of its message before the limit.
//
// Regressions, named `regression_…`, fail on a routine that blocks SIGPIPE
// alone and pass on one that blocks SIGXFSZ as well: SIGXFSZ is at its
// default there. Controls, named `control_…`, pass on both. Every program
// is started by `/bin/sh`, which sets the limit and opens standard error as
// the file `err`, without unsafe code, as the command's tests do
// (`tools/cli/tests/file_size_limit.rs`).

/// SIGXFSZ on Linux x86-64.
const SIGXFSZ: i32 = 25;

/// SIGXFSZ's bit in the signal masks of `/proc/<pid>/status`: bit 25 - 1.
const SIGXFSZ_BIT: u64 = 1 << 24;

/// Where this thread reads its own state. `SigIgn` is the process's, the
/// same in every thread; `SigBlk` is this thread's, the one that starts the
/// programs (the command's tests say why not `/proc/self/status`).
const OWN_STATUS: &str = "/proc/thread-self/status";

/// The mask `field` (`SigIgn`, `SigBlk`, ...) of a `/proc/<pid>/status`.
fn mask_of(status: &str, field: &str) -> Option<u64> {
    status
        .lines()
        .find_map(|line| line.strip_prefix(field)?.strip_prefix(':'))
        .and_then(|hex| u64::from_str_radix(hex.trim(), 16).ok())
}

/// Why SIGXFSZ is not at its default in `status`, the text of a
/// `/proc/.../status`, if it is not: its bit set in `SigIgn` or in
/// `SigBlk`, or either line missing.
fn sigxfsz_not_at_its_default(status: &str) -> Option<String> {
    ["SigIgn", "SigBlk"]
        .iter()
        .find_map(|field| match mask_of(status, field) {
            None => Some(format!("no {field} line")),
            Some(mask) if mask & SIGXFSZ_BIT != 0 => {
                Some(format!("SIGXFSZ in {field} ({mask:016x})"))
            }
            Some(_) => None,
        })
}

/// Fails the test, saying why, if this process ignores SIGXFSZ or this
/// thread blocks it, as the command's tests do. A program started from here
/// inherits an ignored signal, and a regression would then pass on the
/// routine it is there to catch.
fn require_sigxfsz_at_its_default() {
    let status = fs::read_to_string(OWN_STATUS)
        .unwrap_or_else(|error| panic!("{OWN_STATUS}, to check SIGXFSZ: {error}"));
    if let Some(why) = sigxfsz_not_at_its_default(&status) {
        panic!(
            "{why} in {OWN_STATUS}; a program started from this test would not be ended by \
             the signal even without the trap's mask, so the test would prove nothing: run it \
             where SIGXFSZ is neither ignored nor blocked"
        );
    }
}

/// Runs `script` with `/bin/sh -c` in `scratch`, `$0` being `zero`, with
/// nothing on standard input and both outputs captured, for at most
/// [`TIME_LIMIT`].
fn shell(scratch: &Scratch, script: &str, zero: &Path) -> Run {
    let mut command = Command::new("/bin/sh");
    command
        .arg("-c")
        .arg(script)
        .arg(zero)
        .current_dir(&scratch.0)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    let _permit = Permit::take();
    finish(
        forking(|| command.spawn()).expect("the shell starts"),
        TIME_LIMIT,
    )
}

/// The bytes in one block of `ulimit -f` in `/bin/sh`: 512, as POSIX
/// counts them, in dash and in bash run as `sh` (bash run as `bash` counts
/// 1,024). [`block`] requires it, so a `/bin/sh` that counts otherwise
/// fails the probe, named, and not some later assertion.
const BLOCK: u64 = 512;

/// [`BLOCK`], found by trying, as the command's tests do: what `/bin/sh`
/// lets a write reach under `ulimit -f 1`.
fn block() -> u64 {
    static PROBED: OnceLock<u64> = OnceLock::new();
    *PROBED.get_or_init(|| {
        let scratch = Scratch::new();
        let run = shell(
            &scratch,
            "trap '' XFSZ; ulimit -f 1; printf '%5000s' '' >probe; exit 0",
            Path::new("probe"),
        );
        assert_eq!(
            (run.status, run.signal),
            (Some(0), None),
            "the probe of ulimit -f: {run:?}"
        );
        let length = fs::metadata(scratch.0.join("probe"))
            .expect("the probe")
            .len();
        assert_eq!(
            length,
            BLOCK,
            "ulimit -f 1 in /bin/sh ({}) allowed {length} bytes",
            fs::canonicalize("/bin/sh").map_or_else(
                |error| error.to_string(),
                |shell| shell.display().to_string()
            )
        );
        length
    })
}

/// What the shell that starts a program does with SIGXFSZ first. An
/// ignored signal and the signal mask are both kept across `execve`, so the
/// program starts with what the shell leaves
/// (`control_each_parent_leaves_sigxfsz_as_its_name_says`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Parent {
    /// Leaves it as this process has it, at its default where a test
    /// requires that.
    Leaves,
    /// Ignores it: `trap '' XFSZ`.
    Ignores,
    /// Blocks it: `env --block-signal=XFSZ` starts the program.
    Blocks,
}

impl Parent {
    /// What the script does before anything else.
    fn first(self) -> &'static str {
        if self == Parent::Ignores {
            "trap '' XFSZ; "
        } else {
            ""
        }
    }

    /// How the script starts the program.
    fn exec(self) -> &'static str {
        if self == Parent::Blocks {
            "exec env --block-signal=XFSZ "
        } else {
            "exec "
        }
    }
}

/// What a program starts with of SIGXFSZ.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Sigxfsz {
    /// Whether SIGXFSZ is ignored.
    ignored: bool,
    /// Whether SIGXFSZ is blocked.
    blocked: bool,
}

/// SIGXFSZ neither ignored nor blocked.
const AT_ITS_DEFAULT: Sigxfsz = Sigxfsz {
    ignored: false,
    blocked: false,
};

/// SIGXFSZ ignored and not blocked.
const IGNORED: Sigxfsz = Sigxfsz {
    ignored: true,
    blocked: false,
};

/// SIGXFSZ blocked and not ignored.
const BLOCKED: Sigxfsz = Sigxfsz {
    ignored: false,
    blocked: true,
};

/// What a program started by `parent` starts with, read by `cat` started
/// in its place. A control requires of its parent what its name says with
/// this, so a control run under another parent fails even where the
/// program's status would not tell them apart.
fn sigxfsz_left_by(parent: Parent) -> Sigxfsz {
    let scratch = Scratch::new();
    let script = format!(
        "{}{}\"$0\" /proc/self/status",
        parent.first(),
        parent.exec()
    );
    let run = shell(&scratch, &script, Path::new("cat"));
    assert_eq!(
        (run.status, run.signal),
        (Some(0), None),
        "{script}: {run:?}"
    );
    let status = String::from_utf8_lossy(&run.stdout);
    let set = |field| {
        mask_of(&status, field)
            .map(|mask| mask & SIGXFSZ_BIT != 0)
            .unwrap_or_else(|| panic!("{script}: no {field} line in {status}"))
    };
    Sigxfsz {
        ignored: set("SigIgn"),
        blocked: set("SigBlk"),
    }
}

/// Where the program's write to `err` starts, against the limit.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Start {
    /// There is no limit.
    Unlimited,
    /// This many bytes below the limit.
    Below(u64),
    /// At the limit.
    At,
    /// This many bytes past the limit.
    Past(u64),
}

/// Standard error of a run: the file `err`, the limit, and what the file
/// holds when the program starts.
#[derive(PartialEq)]
struct Setup {
    /// The limit in blocks of `ulimit -f`, or none.
    limit: Option<u64>,
    /// What `err` holds before the shell opens it.
    before: Vec<u8>,
    /// Whether the shell opens `err` for appending (`2>>err`) or empties
    /// it (`2>err`).
    append: bool,
    /// Where the setup says the write starts, which [`run_into_err`]
    /// requires of the numbers above before the run.
    start: Start,
}

impl Setup {
    /// Where the write starts, from the limit, `block` bytes to each of its
    /// blocks, and the file: at the end of `err` when it is appended to, at
    /// 0 when the shell empties it.
    fn measured(&self, block: u64) -> Start {
        let Some(blocks) = self.limit else {
            return Start::Unlimited;
        };
        let limit = blocks * block;
        let length = u64::try_from(self.before.len()).expect("a few blocks");
        let offset = if self.append { length } else { 0 };
        match offset.cmp(&limit) {
            Ordering::Less => Start::Below(limit - offset),
            Ordering::Equal => Start::At,
            Ordering::Greater => Start::Past(offset - limit),
        }
    }

    /// The script that starts the program, `$0`, as this and `parent` say.
    fn script(&self, parent: Parent) -> String {
        let limit = self
            .limit
            .map(|blocks| format!("ulimit -f {blocks}; "))
            .unwrap_or_default();
        let redirection = if self.append { "2>>err" } else { "2>err" };
        format!(
            "{}{limit}{}\"$0\" {redirection}",
            parent.first(),
            parent.exec()
        )
    }

    /// The setup, for a failure's message.
    fn what(&self, source: &str, parent: Parent) -> String {
        format!(
            "{source:?} by `{}`, err holding {} bytes before",
            self.script(parent),
            self.before.len()
        )
    }
}

/// Requires that no two of `setups`, the conditions of `what`, are the
/// same, so that the list holds as many cases as it names.
fn assert_distinct(setups: &[Setup], what: &str) {
    for (index, setup) in setups.iter().enumerate() {
        assert!(
            !setups[..index].contains(setup),
            "{what}: condition {index} ({:?}, limit {:?}) repeats an earlier one",
            setup.start,
            setup.limit
        );
    }
}

/// `length` bytes of `x`, which begins neither message (both contain it,
/// in "vertex"), so [`shown`] can tell the filler from what follows it.
fn filler(length: u64) -> Vec<u8> {
    vec![b'x'; usize::try_from(length).expect("a few blocks")]
}

/// The write starts at the limit: a limit of 0, and `err` emptied.
fn at_limit_0() -> Setup {
    Setup {
        limit: Some(0),
        before: Vec::new(),
        append: false,
        start: Start::At,
    }
}

/// The write starts at the limit: a limit of one block, and `err`, which
/// holds one block, appended to.
fn appended_at_the_limit() -> Setup {
    Setup {
        limit: Some(1),
        before: filler(block()),
        append: true,
        start: Start::At,
    }
}

/// The write starts past the limit: a limit of one block, and `err`, which
/// holds one block and one byte, appended to.
fn appended_past_the_limit() -> Setup {
    Setup {
        limit: Some(1),
        before: filler(block() + 1),
        append: true,
        start: Start::Past(1),
    }
}

/// The regressions' conditions: the write starts at or past the limit,
/// each once.
fn at_or_past_the_limit() -> [Setup; 3] {
    let setups = [
        at_limit_0(),
        appended_at_the_limit(),
        appended_past_the_limit(),
    ];
    assert_distinct(&setups, "the regressions' conditions");
    setups
}

/// The write starts `room` bytes below the limit: a limit of one block, and
/// `err`, which holds all of it but `room` bytes, appended to.
fn appended_with_room(room: u64) -> Setup {
    Setup {
        limit: Some(1),
        before: filler(block() - room),
        append: true,
        start: Start::Below(room),
    }
}

/// No limit, and `err` emptied.
fn no_limit() -> Setup {
    Setup {
        limit: None,
        before: Vec::new(),
        append: false,
        start: Start::Unlimited,
    }
}

/// A run with standard error the file `err`, and what the file holds after.
struct Written {
    run: Run,
    err: Vec<u8>,
}

impl Written {
    /// Whether the program exited with `status` within the time, nothing
    /// reached the shell's own outputs, and `err` holds what it held before.
    fn exits_leaving_err(&self, status: i32, setup: &Setup) -> bool {
        let run = &self.run;
        !run.timed_out
            && (run.status, run.signal) == (Some(status), None)
            && run.stdout.is_empty()
            && run.stderr.is_empty()
            && self.err == setup.before
    }

    /// The run and `err`, for a failure's message.
    fn shown(&self, what: &str) -> String {
        format!("{what}: {:?}, err holds {}", self.run, shown(&self.err))
    }

    /// Requires what [`Written::exits_leaving_err`] checks.
    fn assert_exits_leaving_err(&self, status: i32, setup: &Setup, what: &str) {
        assert!(
            self.exits_leaving_err(status, setup),
            "{}",
            self.shown(what)
        );
    }

    /// What the run added to `err`, which must still begin with what it
    /// held before.
    fn added(&self, setup: &Setup, what: &str) -> &[u8] {
        self.err
            .strip_prefix(setup.before.as_slice())
            .unwrap_or_else(|| panic!("{what}: err holds {}", shown(&self.err)))
    }
}

/// The length of `err` and what follows its filler, for a failure's message.
fn shown(err: &[u8]) -> String {
    let start = err
        .iter()
        .position(|byte| *byte != b'x')
        .unwrap_or(err.len());
    format!(
        "{} bytes: {start} of filler, then {:?}",
        err.len(),
        String::from_utf8_lossy(&err[start..])
    )
}

/// Runs `image` with standard error the file `err`, as `setup` and
/// `parent` say, having required first that the write starts where the
/// setup says against the limit.
fn run_into_err(image: &[u8], setup: &Setup, parent: Parent) -> Written {
    assert_eq!(
        setup.measured(block()),
        setup.start,
        "where the write starts, by `{}` with err holding {} bytes",
        setup.script(parent),
        setup.before.len()
    );
    let scratch = Scratch::new();
    let path = scratch.write_executable(image);
    let err = scratch.0.join("err");
    fs::write(&err, &setup.before).expect("err is written");
    let run = shell(&scratch, &setup.script(parent), &path);
    let err = fs::read(&err).expect("err is read");
    Written { run, err }
}

/// Each program of [`trapping`], built, with its source and its message.
fn trapping_programs() -> Vec<(String, Vec<u8>, &'static str)> {
    trapping()
        .into_iter()
        .map(|(body, message)| {
            let source = format!("fn main() -> i64 {{\n{body}\n}}");
            let image = built(&source);
            (source, image, message)
        })
        .collect()
}

/// Requires of each program of [`trapping`], run as `setup` and `parent`
/// say, status 70 and `err` holding what it held before. Every program
/// runs before the test fails, so a failure names each one that departs.
fn assert_each_trap_exits_70_and_adds_nothing(setup: &Setup, parent: Parent) {
    let programs = trapping_programs();
    let departures: Vec<String> = programs
        .iter()
        .filter_map(|(source, image, _)| {
            let written = run_into_err(image, setup, parent);
            let what = setup.what(source, parent);
            (!written.exits_leaving_err(TRAP_STATUS, setup)).then(|| written.shown(&what))
        })
        .collect();
    assert!(
        departures.is_empty(),
        "{} of {} programs did not exit 70 with err as it was:\n{}",
        departures.len(),
        programs.len(),
        departures.join("\n")
    );
}

#[test]
#[cfg_attr(
    not(all(target_os = "linux", target_arch = "x86_64")),
    ignore = "requires Linux x86-64 to execute the emitted ELF"
)]
fn regression_under_a_limit_of_0_a_trap_exits_70_and_its_empty_file_stays_empty() {
    require_sigxfsz_at_its_default();
    assert_each_trap_exits_70_and_adds_nothing(&at_limit_0(), Parent::Leaves);
}

#[test]
#[cfg_attr(
    not(all(target_os = "linux", target_arch = "x86_64")),
    ignore = "requires Linux x86-64 to execute the emitted ELF"
)]
fn regression_a_trap_appending_to_a_file_at_the_limit_exits_70_and_leaves_it_unchanged() {
    require_sigxfsz_at_its_default();
    assert_each_trap_exits_70_and_adds_nothing(&appended_at_the_limit(), Parent::Leaves);
}

#[test]
#[cfg_attr(
    not(all(target_os = "linux", target_arch = "x86_64")),
    ignore = "requires Linux x86-64 to execute the emitted ELF"
)]
fn regression_a_trap_appending_to_a_file_past_the_limit_exits_70_and_leaves_it_unchanged() {
    require_sigxfsz_at_its_default();
    assert_each_trap_exits_70_and_adds_nothing(&appended_past_the_limit(), Parent::Leaves);
}

/// Whether `added` is what section 5.2 lets a write that starts `room`
/// bytes below the limit put in the file: the start of `message`, at most
/// `room` bytes of it. How many bytes Linux writes is not required.
fn within_the_cap(message: &[u8], added: &[u8], room: u64) -> bool {
    message.starts_with(added) && u64::try_from(added.len()).expect("a length") <= room
}

/// The limit one byte past the end of the file, one byte before the end of
/// the message, and at its end: the write starts below the limit, is cut
/// short there and returns, with no signal.
#[test]
#[cfg_attr(
    not(all(target_os = "linux", target_arch = "x86_64")),
    ignore = "requires Linux x86-64 to execute the emitted ELF"
)]
fn control_a_limit_inside_the_message_caps_what_is_written_and_the_trap_exits_70() {
    for (source, image, message) in trapping_programs() {
        let length = u64::try_from(message.len()).expect("a short message");
        let setups = [1, length - 1, length].map(appended_with_room);
        assert_distinct(&setups, "the limits inside the message");
        for setup in &setups {
            let what = setup.what(&source, Parent::Leaves);
            let room = match setup.start {
                Start::Below(room) if 0 < room && room <= length => room,
                start => panic!("{what}: the write starts {start:?}, not inside {length} bytes"),
            };
            let written = run_into_err(&image, setup, Parent::Leaves);
            written.run.assert_exits(TRAP_STATUS, "", &what);
            let added = written.added(setup, &what);
            assert!(
                within_the_cap(message.as_bytes(), added, room),
                "{what}: {room} bytes of room, {:?} added",
                String::from_utf8_lossy(added)
            );
        }
    }
}

#[test]
#[cfg_attr(
    not(all(target_os = "linux", target_arch = "x86_64")),
    ignore = "requires Linux x86-64 to execute the emitted ELF"
)]
fn control_with_no_limit_a_trap_writes_its_whole_message_into_the_file_and_exits_70() {
    for (source, image, message) in trapping_programs() {
        let setup = no_limit();
        let what = setup.what(&source, Parent::Leaves);
        let written = run_into_err(&image, &setup, Parent::Leaves);
        written.run.assert_exits(TRAP_STATUS, "", &what);
        assert_eq!(String::from_utf8_lossy(&written.err), message, "{what}");
    }
}

#[test]
#[cfg_attr(
    not(all(target_os = "linux", target_arch = "x86_64")),
    ignore = "requires Linux x86-64 to execute the emitted ELF"
)]
fn control_with_sigxfsz_ignored_by_the_parent_a_trap_at_or_past_the_limit_exits_70() {
    let parent = Parent::Ignores;
    assert_eq!(sigxfsz_left_by(parent), IGNORED, "{parent:?}");
    for setup in at_or_past_the_limit() {
        assert_each_trap_exits_70_and_adds_nothing(&setup, parent);
    }
}

#[test]
#[cfg_attr(
    not(all(target_os = "linux", target_arch = "x86_64")),
    ignore = "requires Linux x86-64 to execute the emitted ELF"
)]
fn control_with_sigxfsz_blocked_by_the_parent_a_trap_at_or_past_the_limit_exits_70() {
    let parent = Parent::Blocks;
    assert_eq!(sigxfsz_left_by(parent), BLOCKED, "{parent:?}");
    for setup in at_or_past_the_limit() {
        assert_each_trap_exits_70_and_adds_nothing(&setup, parent);
    }
}

/// The regressions' conditions are real: the program of [`unmasked`],
/// whose write is the trap's without the mask, is ended by SIGXFSZ under
/// each of them. So the write starts where the limit is said to be, and
/// SIGXFSZ reaches the program at its default.
#[test]
#[cfg_attr(
    not(all(target_os = "linux", target_arch = "x86_64")),
    ignore = "requires Linux x86-64 to execute the emitted ELF"
)]
fn control_without_the_mask_the_same_write_at_or_past_the_limit_is_killed_by_sigxfsz() {
    require_sigxfsz_at_its_default();
    let image = unmasked();
    for setup in at_or_past_the_limit() {
        let what = setup.what("unmasked", Parent::Leaves);
        let written = run_into_err(&image, &setup, Parent::Leaves);
        assert!(
            !written.run.timed_out,
            "{what}: the program ran out of time"
        );
        assert_eq!(
            (written.run.status, written.run.signal),
            (None, Some(SIGXFSZ)),
            "{what}: {:?}",
            written.run
        );
        assert!(
            written.err == setup.before,
            "{what}: err holds {}",
            shown(&written.err)
        );
    }
}

/// The parents of the controls are real: the program of [`unmasked`]
/// exits 70 under the regressions' conditions when the shell ignores or
/// blocks SIGXFSZ.
#[test]
#[cfg_attr(
    not(all(target_os = "linux", target_arch = "x86_64")),
    ignore = "requires Linux x86-64 to execute the emitted ELF"
)]
fn control_without_the_mask_the_same_write_exits_70_when_the_parent_ignores_or_blocks_sigxfsz() {
    let image = unmasked();
    let parents = [Parent::Ignores, Parent::Blocks];
    assert_eq!(
        parents.map(sigxfsz_left_by),
        [IGNORED, BLOCKED],
        "{parents:?}"
    );
    for parent in parents {
        for setup in at_or_past_the_limit() {
            let what = setup.what("unmasked", parent);
            run_into_err(&image, &setup, parent).assert_exits_leaving_err(70, &setup, &what);
        }
    }
}

/// What a program starts with under each parent, read by `cat` started in
/// its place: SIGXFSZ neither ignored nor blocked, ignored and not blocked,
/// or blocked and not ignored.
#[test]
#[cfg_attr(
    not(all(target_os = "linux", target_arch = "x86_64")),
    ignore = "requires Linux x86-64 to execute the emitted ELF"
)]
fn control_each_parent_leaves_sigxfsz_as_its_name_says() {
    require_sigxfsz_at_its_default();
    let parents = [Parent::Leaves, Parent::Ignores, Parent::Blocks];
    assert_eq!(
        parents.map(sigxfsz_left_by),
        [AT_ITS_DEFAULT, IGNORED, BLOCKED],
        "{parents:?}"
    );
}

#[test]
fn each_script_is_the_one_its_setup_and_parent_give() {
    let at_0 = at_limit_0();
    assert_eq!(
        at_0.script(Parent::Leaves),
        "ulimit -f 0; exec \"$0\" 2>err"
    );
    assert_eq!(
        at_0.script(Parent::Ignores),
        "trap '' XFSZ; ulimit -f 0; exec \"$0\" 2>err"
    );
    assert_eq!(
        at_0.script(Parent::Blocks),
        "ulimit -f 0; exec env --block-signal=XFSZ \"$0\" 2>err"
    );
    let appended = Setup {
        limit: Some(1),
        before: filler(3),
        append: true,
        start: Start::Below(BLOCK - 3),
    };
    assert_eq!(
        appended.script(Parent::Leaves),
        "ulimit -f 1; exec \"$0\" 2>>err"
    );
    assert_eq!(no_limit().script(Parent::Leaves), "exec \"$0\" 2>err");
}

/// A status with `SigIgn` and `SigBlk` as given, among other lines.
fn status_with(ignored: &str, blocked: &str) -> String {
    format!(
        "Name:\tprogram\nSigPnd:\t0000000000000000\nSigBlk:\t{blocked}\n\
         SigIgn:\t{ignored}\nSigCgt:\t0000000000000000\n"
    )
}

#[test]
fn the_guard_passes_only_when_sigxfsz_is_neither_ignored_nor_blocked() {
    let clear = "0000000000000000";
    let bit_24 = "0000000001000000";
    let all_but_24 = "fffffffffeffffff";

    assert_eq!(sigxfsz_not_at_its_default(&status_with(clear, clear)), None);
    assert_eq!(
        sigxfsz_not_at_its_default(&status_with(all_but_24, all_but_24)),
        None
    );
    assert_eq!(
        sigxfsz_not_at_its_default(&status_with(bit_24, clear)).as_deref(),
        Some("SIGXFSZ in SigIgn (0000000001000000)")
    );
    assert_eq!(
        sigxfsz_not_at_its_default(&status_with(clear, bit_24)).as_deref(),
        Some("SIGXFSZ in SigBlk (0000000001000000)")
    );
    assert_eq!(
        sigxfsz_not_at_its_default("SigIgn:\t0000000000000000\n").as_deref(),
        Some("no SigBlk line")
    );
    assert_eq!(
        sigxfsz_not_at_its_default("SigIgnored:\t0\nSigBlk:\t0000000000000000\n").as_deref(),
        Some("no SigIgn line")
    );
}

#[test]
fn mask_of_reads_the_line_of_its_field_and_no_other() {
    let status = "SigIgnore:\t0\nSigIgn:\t0000000001000000\nSigBlk:\t0000000000000000\n";
    assert_eq!(mask_of(status, "SigIgn"), Some(SIGXFSZ_BIT));
    assert_eq!(mask_of(status, "SigBlk"), Some(0));
    assert_eq!(mask_of("SigIgnore:\t0\n", "SigIgn"), None);
    assert_eq!(
        sigxfsz_not_at_its_default(status).as_deref(),
        Some("SIGXFSZ in SigIgn (0000000001000000)")
    );
}

#[test]
fn a_setup_starts_where_its_limit_and_file_put_the_write() {
    let setup = |limit, length, append| Setup {
        limit,
        before: filler(length),
        append,
        start: Start::Unlimited,
    };
    for (limit, length, append, start) in [
        (Some(0), 0, false, Start::At),
        (Some(0), 7, false, Start::At),
        (Some(1), 7, false, Start::Below(BLOCK)),
        (Some(1), 7, true, Start::Below(BLOCK - 7)),
        (Some(1), BLOCK, true, Start::At),
        (Some(1), BLOCK + 1, true, Start::Past(1)),
        (Some(2), BLOCK + 1, true, Start::Below(BLOCK - 1)),
        (None, 7, true, Start::Unlimited),
    ] {
        assert_eq!(
            setup(limit, length, append).measured(BLOCK),
            start,
            "limit {limit:?}, {length} bytes, appended {append}"
        );
    }
}

#[test]
fn the_cap_admits_only_a_start_of_the_message_no_longer_than_the_room() {
    let message = BY_ZERO.as_bytes();
    let length = u64::try_from(message.len()).expect("a short message");
    assert!(within_the_cap(message, b"", 1));
    assert!(within_the_cap(message, b"v", 1));
    assert!(within_the_cap(message, b"vertex", 6));
    assert!(within_the_cap(message, b"vertex", 7));
    assert!(within_the_cap(message, message, length));
    assert!(!within_the_cap(message, b"ve", 1));
    assert!(!within_the_cap(message, message, length - 1));
    assert!(!within_the_cap(message, b"e", 1));
    assert!(!within_the_cap(message, b"\n", 1));
    assert!(!within_the_cap(message, b"x", 1));
}
