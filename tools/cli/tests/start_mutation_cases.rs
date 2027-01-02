//! Cases of the start (ADR-0012 W4) that W4's regression tests do not hold,
//! each added for mutants of the start that passed every other test in the
//! mutation checks of VTX-026 on 2026-12-18 and in its review, and each with
//! an outcome that section 6.3 or ADR-0012 decides:
//!
//! - where `poll` fails as at a limit on open files below three, the start
//!   opens `/dev/null` for each closed descriptor by the runtime's calls and
//!   leaves it open, so that the runtime opens nothing (RFC-0006, rows B3
//!   and B4, which take the place of W4's row B);
//! - where `/dev/null` opens, the start's calls are the runtime's that come
//!   after them, with the same arguments: one `poll` of the three, no
//!   events, timeout 0, then one open of `/dev/null` for reading and
//!   writing, with no other flag, and a `dup` of it for each further
//!   descriptor, or, where a `dup` is refused, another open, whose
//!   descriptor the next `dup` duplicates (W4, steps 1 and 3, row D, and
//!   "What B2R's start adds");
//! - where `/dev/null` opens and `/dev/zero` does not, the start leaves each
//!   closed descriptor to the runtime, which puts `/dev/null` on it (W4,
//!   rows C and D, and "Its property": what the command did before W4);
//! - where `/dev/null` opens for writing and not for reading, the start's
//!   open of it for reading and writing fails, and each descriptor closed or
//!   open only as a path gets a placeholder (row F);
//! - the placeholder is close-on-exec (step 5, `EPOLL_CLOEXEC`);
//! - where no placeholder can be made, the command reads no source, creates
//!   no file, writes nothing to standard output and one line to standard
//!   error if `poll` did not report it, and makes no `write` if it did,
//!   ignores SIGPIPE and SIGXFSZ first, and exits with status 2 (section
//!   6.3, W2's second paragraph; W4, row G and its calls);
//! - a placeholder that lands on another number is read as refused on that
//!   descriptor, and ends the command the same way (W2; W4, R75c-3).
//!
//! Each runs in a user and mount namespace of its own, `unshare -r -m`, and
//! each descriptor is closed, or given the root directory open only as a
//! path, in the innermost shell, which then replaces itself with the command
//! or with the one program a case puts before it (ADR-0012, E11). That
//! program is `setpriv`, which drops the capabilities root has in the
//! namespace, so that a file of mode 222 does not open for reading, or
//! `strace`, whose `-e inject` makes one system call of the command fail
//! with an error the kernel did not give. Row G needs `epoll_create1`
//! refused, or a placeholder that lands on another number. At acceptance
//! W4 said that no test the repository can hold reaches it, since a seccomp
//! filter needs `unsafe` or a program in another language; `strace` is such
//! a program, which the system has and this repository does not hold, and
//! W4, as corrected since, names this file's tests as the ones that reach
//! row G. Each case that injects checks in `strace`'s log that the one call
//! injected is the start's.
//!
//! The statuses and lines are the command's choice among what W2 allows,
//! its present wording included; a conformance test does not copy them.
//! Where the namespace cannot be made, or `setpriv` or `strace` is missing,
//! a test fails with the reason in its message: it does not pass and does
//! not skip, as W4 asks of its namespace test.

mod common;
mod start_cases;

use start_cases::{
    Case, EMPTY_SOURCE, EPOLL_REFUSED, Error, LANDED, NEEDS_STRACE, POLL, PROLOGUE, SOURCE_REFUSED,
    TOO_MANY, USAGE_REFUSED, WITHOUT_DEV_NULL, after_execve, cannot_start, check, check_in,
    in_a_namespace, scratch, shared_calls,
};
use std::fs;
use std::io::Write;

/// `O_CLOEXEC` on Linux x86-64, as `/proc/PID/fdinfo` shows it among a
/// descriptor's flags, in octal.
const O_CLOEXEC: u32 = 0o200_0000;

/// Refuses to go on, before `/dev` changes, where `setpriv` is missing.
const NEEDS_SETPRIV: &str =
    "command -v setpriv > /dev/null || { echo 'setpriv is not installed' >&2; exit 5; }\n";

/// Leaves `/dev` as it is, `/dev/null` the null device, and puts on
/// `/dev/zero` an empty regular file, bind-mounted on it and remounted
/// read-only, so that it does not open for reading and writing.
const ZERO_REFUSED: &str = r#": > zero && mount --bind zero /dev/zero && mount -o remount,bind,ro /dev/zero || { echo 'the read-only bind mount of a file on /dev/zero was refused' >&2; exit 4; }
(exec 3<>/dev/null) || { echo '/dev/null does not open for reading and writing' >&2; exit 3; }
if (exec 3<>/dev/zero) 2>&-; then echo '/dev/zero opens for reading and writing' >&2; exit 3; fi
printf 'namespace\tzero refused\n'
"#;

/// The program that runs the command without root's capabilities in the
/// namespace: none inherited, and none in the bounding set, so none after
/// `execve`.
const WITHOUT_CAPABILITIES: &str = "setpriv --inh-caps=-all --bounding-set=-all --";

/// After [`WITHOUT_DEV_NULL`], an empty regular file of mode 222 at
/// `/dev/null`, which without capabilities opens for writing and not for
/// reading.
const WRITE_ONLY: &str = r#": > /dev/null && chmod 222 /dev/null || exit 3
setpriv --inh-caps=-all --bounding-set=-all -- /bin/sh -c 'if (exec 3</dev/null) 2>&-; then exit 1; fi; (exec 3>/dev/null)' || { echo 'without capabilities /dev/null opens for reading, or not for writing' >&2; exit 3; }
printf 'namespace\twrite-only\n'
"#;

/// Before [`WITHOUT_DEV_NULL`], since the shell opens `/dev/null` for a job
/// it starts in the background: a job that waits for a line on the FIFO
/// `go`, then runs `check /dev/stdin` with standard output closed and
/// standard input the FIFO `f`, whose writer the shell holds. The shell waits
/// for the job's line on `ready`: a job whose `/dev/null` went before it was
/// open would end, and leave the shell waiting for a reader of `go`.
const HELD_START: &str = r#"mkdir held && cp ok.vtx held && : > held/e && mkfifo held/f held/go held/ready || exit 3
exec 4<>held/f
(cd held && exec sh -c 'echo > ready; read line < go; exec 0<f 1>&- 2>e 4>&- 5>&- 9<&-; exec "$0" check /dev/stdin' "$vertex") &
pid=$!
read line < held/ready
"#;

/// After [`WITHOUT_DEV_NULL`]: lets the job of [`HELD_START`] go, waits for
/// the command's descriptor 1 to hold an epoll descriptor, reads its flags
/// in `/proc`, then closes the writer of `f`, so that the command reads an
/// empty source. Prints the flags, the status and the first line of
/// standard error.
///
/// `/dev/stdin` opens `f` again, after the start has made that descriptor,
/// and an open of a FIFO for reading waits for a writer. So the writer stays
/// until the command has `f` twice. Closed before that, as it once was, it
/// left the command waiting for ever on a busy machine. A command that
/// never opens its source is killed, and the test fails and does not hang.
const HELD_RUN: &str = r#"printf 'namespace\tno /dev/null\n'
printf 'go\n' > held/go
i=0
while [ "$(readlink /proc/$pid/fd/1 2>> held/waited)" != 'anon_inode:[eventpoll]' ] && [ $i -lt 1000 ]; do
    i=$((i + 1))
    sleep 0.01
done
flags=$(sed -n 's/^flags:[[:space:]]*//p' /proc/$pid/fdinfo/1)
i=0
while [ -L /proc/$pid/fd/0 ] && [ "$(readlink /proc/$pid/fd/* 2>> held/waited | grep -c '/held/f$')" -lt 2 ]; do
    i=$((i + 1))
    [ $i -lt 6000 ] || { echo 'the command did not open its source in time' >&2; kill -KILL $pid; break; }
    sleep 0.01
done
exec 4>&-
wait $pid
status=$?
printf 'held\t%s\t%s\t%s\n' "$flags" "$status" "$(head -n 1 held/e)"
"#;

/// `strace` making the command's first `fcntl` answer `EBADF`, between the
/// innermost shell and the command.
const FCNTL_LIES: &str = "strace -qq -o st -e trace=fcntl -e inject=fcntl:error=EBADF:when=1";

#[test]
fn where_dev_null_opens_and_dev_zero_does_not_the_runtime_puts_dev_null_on_each_closed_descriptor()
{
    let cases = [
        Case::plain("ucu", "--help", 0, Error::Nothing),
        Case::plain("ccu", "--help", 0, Error::Nothing),
        Case::plain("cuu", "check /dev/stdin", 1, Error::First(EMPTY_SOURCE)),
        Case::plain("ccc", "check /dev/stdin", 1, Error::Nothing),
    ];
    check(ZERO_REFUSED, "namespace\tzero refused", &cases);
}

#[test]
fn where_dev_null_opens_only_for_writing_each_unusable_descriptor_gets_a_placeholder() {
    let without = |state, arguments, status, error| Case {
        inner: WITHOUT_CAPABILITIES,
        ..Case::plain(state, arguments, status, error)
    };
    let cases = [
        without("ucu", "--help", 2, Error::First(USAGE_REFUSED)),
        without("cuu", "check /dev/stdin", 2, Error::First(SOURCE_REFUSED)),
        without("ccu", "check ok.vtx", 0, Error::Nothing),
        without("uuc", "check bad.vtx", 1, Error::Nothing),
        Case {
            made: "out ",
            ..without("puu", "build ok.vtx -o out", 0, Error::Nothing)
        },
    ];
    let environment = format!("{NEEDS_SETPRIV}{WITHOUT_DEV_NULL}{WRITE_ONLY}");
    check(&environment, "namespace\twrite-only", &cases);
}

#[test]
fn the_placeholder_is_close_on_exec() {
    let scratch = scratch();
    let script = format!("{PROLOGUE}{HELD_START}{WITHOUT_DEV_NULL}{HELD_RUN}");

    let (out, err, status) = in_a_namespace(&scratch, &script);

    assert!(
        out.lines().any(|line| line == "namespace\tno /dev/null"),
        "the namespace was not made: unshare -r -m and the shell in it exited with {status:?}; \
         standard error:\n{err}\nstandard output:\n{out}"
    );
    let _ = writeln!(
        std::io::stderr(),
        "start_mutation_cases: unshare -r -m made the namespace, and /dev in it holds no /dev/null"
    );
    assert_eq!(status, Some(0), "standard error:\n{err}");
    let held: Vec<&str> = out
        .lines()
        .find_map(|line| line.strip_prefix("held\t"))
        .unwrap_or_else(|| panic!("no line for the held command:\n{out}\n{err}"))
        .split('\t')
        .collect();
    let [flags, status, first] = held[..] else {
        panic!("not one line of three fields: {held:?}");
    };
    let flags = u32::from_str_radix(flags, 8)
        .unwrap_or_else(|_| panic!("descriptor 1's flags were not read: {held:?}\n{err}"));
    assert!(
        flags & O_CLOEXEC != 0,
        "the placeholder on descriptor 1 is not close-on-exec: flags {flags:o}"
    );
    assert_eq!((status, first), ("1", EMPTY_SOURCE), "{held:?}");
}

#[test]
fn where_no_placeholder_can_be_made_the_command_ends_with_2_and_one_line_where_it_can_write_it() {
    let refused = |state, when: u8, arguments, error| Case {
        outer: EPOLL_REFUSED.replace("%W", &when.to_string()),
        injected: Some("epoll_create1(EPOLL_CLOEXEC)"),
        ..Case::plain(state, arguments, 2, error)
    };
    let cases = [
        refused(
            "cuu",
            1,
            "check ok.vtx",
            Error::Only(cannot_start(0, TOO_MANY)),
        ),
        refused(
            "ucu",
            1,
            "build ok.vtx -o out",
            Error::Only(cannot_start(1, TOO_MANY)),
        ),
        refused(
            "ccu",
            2,
            "build ok.vtx -o out",
            Error::Only(cannot_start(1, TOO_MANY)),
        ),
        refused("puu", 1, "--help", Error::Only(cannot_start(0, TOO_MANY))),
        refused("cuc", 1, "check bad.vtx", Error::Nothing),
        refused("uup", 1, "check ok.vtx", Error::Nothing),
        Case {
            pre: "ulimit -f 0;",
            ..refused("cuu", 1, "check ok.vtx", Error::Nothing)
        },
        refused("cux", 1, "check ok.vtx", Error::Nothing),
    ];
    let scratch = scratch();
    let environment =
        format!("{NEEDS_STRACE}{WITHOUT_DEV_NULL}printf 'namespace\\tno /dev/null\\n'\n");

    check_in(&scratch, &environment, "namespace\tno /dev/null", &cases);

    // Where `poll` reported descriptor 2, the end makes no `write` at all
    // (W4, row G's calls: "`write` if descriptor 2 was not reported").
    for (number, case) in (1..).zip(&cases) {
        if !matches!(case.state.as_bytes()[2], b'c' | b'p') {
            continue;
        }
        let log = fs::read_to_string(scratch.join(format!("cases/case{number}/st")))
            .expect("strace wrote its log");
        let writes: Vec<&str> = after_execve(&log)
            .into_iter()
            .filter(|line| line.starts_with("write("))
            .collect();
        assert!(
            writes.is_empty(),
            "{} `{}`: the end wrote with descriptor 2 reported: {writes:#?}",
            case.state,
            case.arguments
        );
    }
}

#[test]
fn a_placeholder_that_lands_on_another_number_ends_the_command_as_a_refused_one() {
    let lies = |state, arguments, fd, call| Case {
        inner: FCNTL_LIES,
        injected: Some(call),
        ..Case::plain(state, arguments, 2, Error::Only(cannot_start(fd, LANDED)))
    };
    let cases = [
        lies("puu", "check ok.vtx", 0, "fcntl(0,F_GETFL)"),
        lies("upu", "--help", 1, "fcntl(1,F_GETFL)"),
    ];
    let environment =
        format!("{NEEDS_STRACE}{WITHOUT_DEV_NULL}printf 'namespace\\tno /dev/null\\n'\n");
    check(&environment, "namespace\tno /dev/null", &cases);
}

/// `strace` logging, around the innermost shell, the calls the start and
/// the runtime both make; the command's are those after its `execve`.
const CALLS_LOGGED: &str = "strace -qq -o st -e trace=execve,poll,openat,dup";

/// [`CALLS_LOGGED`] with every `dup` failing with `EMFILE`.
const DUPS_REFUSED: &str =
    "strace -qq -o st -e trace=execve,poll,openat,dup -e inject=dup:error=EMFILE";

#[test]
fn where_dev_null_opens_the_start_makes_the_runtimes_calls_with_the_runtimes_arguments() {
    let logged = |state, arguments| Case {
        outer: CALLS_LOGGED.to_owned(),
        ..Case::plain(state, arguments, 0, Error::Nothing)
    };
    let cases = [
        logged("cuu", "check ok.vtx"),
        logged("ccu", "--help"),
        logged("ccc", "check ok.vtx"),
        logged("upp", "check ok.vtx"),
        // Each `dup` refused: the runtime opens `/dev/null` again and
        // duplicates the new descriptor next, two `dup` refused in each half.
        Case {
            outer: DUPS_REFUSED.to_owned(),
            injected: Some("dup(0)"),
            injections: "4",
            ..logged("ccc", "check ok.vtx")
        },
    ];
    let scratch = scratch();
    let environment = format!("{NEEDS_STRACE}printf 'namespace\\t/dev in place\\n'\n");

    check_in(&scratch, &environment, "namespace\t/dev in place", &cases);

    for (number, case) in (1..).zip(&cases) {
        let log = fs::read_to_string(scratch.join(format!("cases/case{number}/st")))
            .expect("strace wrote its log");
        let calls = shared_calls(&log);
        let unusable = case.state.bytes().filter(|state| *state != b'u').count();
        // A `poll`, an open, and for each further descriptor a `dup`, or, where
        // each `dup` is refused, the refused `dup` and an open.
        let half = match case.injected {
            None => 1 + unusable,
            Some(_) => 2 * unusable,
        };
        let (start, runtime) = calls.split_at(calls.len() / 2);
        assert!(
            calls.len() == 2 * half
                && start == runtime
                && runtime[0].starts_with("poll(")
                && runtime[1].starts_with("openat("),
            "{} `{}`, injected {:?}: the start's calls are not the runtime's, {half} calls, \
             twice: {calls:#?}",
            case.state,
            case.arguments,
            case.injected
        );
    }
}

/// [`CALLS_LOGGED`] with every `poll` failing with `EINVAL`, as at a limit
/// on open files below three.
const POLLS_REFUSED: &str =
    "strace -qq -o st -e trace=execve,poll,openat,dup -e inject=poll:error=EINVAL";

#[test]
fn where_poll_fails_the_start_opens_dev_null_for_each_closed_descriptor_and_the_runtime_nothing() {
    let refused = |state| Case {
        outer: POLLS_REFUSED.to_owned(),
        injected: Some(POLL),
        injections: "2",
        ..Case::plain(state, "check ok.vtx", 0, Error::Nothing)
    };
    let cases = [refused("uuu"), refused("cuu"), refused("ccu")];
    let scratch = scratch();
    let environment = format!("{NEEDS_STRACE}printf 'namespace\\t/dev in place\\n'\n");

    check_in(&scratch, &environment, "namespace\t/dev in place", &cases);

    for (number, case) in (1..).zip(&cases) {
        let log = fs::read_to_string(scratch.join(format!("cases/case{number}/st")))
            .expect("strace wrote its log");
        let calls = shared_calls(&log);
        let closed = case.state.bytes().filter(|state| *state == b'c').count();
        // The start's `poll`, an open of `/dev/null` for the first closed
        // descriptor and a `dup` of it for each further one, and the
        // runtime's `poll`, after which it finds none closed.
        assert!(
            calls.len() == 2 + closed
                && calls[0].starts_with("poll(")
                && calls[1..=closed]
                    .iter()
                    .zip(["openat(", "dup("])
                    .all(|(call, name)| call.starts_with(name))
                && calls[1 + closed].starts_with("poll("),
            "{} `{}`: not the start's opens between the two polls: {calls:#?}",
            case.state,
            case.arguments
        );
    }
}
