//! The start of the command where a sandbox refuses `fcntl`, or where `poll`
//! fails with `EINVAL`, `ENOMEM` or `EAGAIN`, as it does at a limit of fewer
//! than three open files (VTX-049; issues #69, #79 and #96). Before VTX-049
//! the command was ended there by SIGABRT, status 134, wherever a descriptor
//! 0, 1 or 2 had to be filled and `/dev/null` could not be put on it.
//!
//! What each case must end with was written down before the change was in the
//! command, from ADR-0012 W4 and from what the Rust runtime does after the
//! start:
//!
//! - where `poll` answers, a descriptor it reports is closed or open only as
//!   a path, and the runtime would open `/dev/null` for either. Where that
//!   cannot be opened, each gets the placeholder, whether or not `fcntl`
//!   says which of the two it is;
//! - where `poll` fails with one of the three errors, the runtime asks
//!   `fcntl(F_GETFD)`, and only `EBADF` counts as closed: a descriptor open
//!   only as a path stays what it is, and so does each one where `fcntl` is
//!   refused. The start may fill no other than the runtime would;
//! - where no placeholder can be put either, the command ends with status 2
//!   and one line, written by one `write`.
//!
//! Some cases gave the same before VTX-049 and must not change; their tests
//! say so. They hold what a start could break by filling too much.
//!
//! The faults are `strace`'s, without `-f`, so they reach the main thread
//! only: the start, the runtime's start, and not the work of the command. The
//! statuses and lines are the command's choice among what W2 allows (section
//! 6.3); a conformance test does not copy them. Where the namespace cannot
//! be made or `strace` is missing, a test fails and does not skip.

mod common;
mod start_cases;

use start_cases::{
    Case, EPOLL_REFUSED, Error, LANDED, NEEDS_STRACE, SOURCE_REFUSED, TOO_MANY, USAGE_REFUSED,
    WITHOUT_DEV_NULL, after_execve, cannot_start, check_in, scratch, shared_calls,
};
use std::fs;

/// The calls each log holds: those the start may make, and `execve`, after
/// the last of which the command's calls begin.
const LOGGED: &str =
    "strace -qq -o st -e trace=execve,poll,fcntl,openat,dup,close,epoll_create1,write";

/// The errors of `poll` after which the runtime asks `fcntl` instead.
const SOFT: [&str; 3] = ["EINVAL", "ENOMEM", "EAGAIN"];

/// The errors a sandbox refuses `fcntl` with.
const REFUSALS: [&str; 2] = ["EPERM", "ENOSYS"];

/// A source that names a descriptor with the root directory on it.
const IS_A_DIRECTORY: &str =
    "vertex: /dev/stdin: cannot read the source: Is a directory (os error 21)";

/// The usage on a descriptor open only as a path, or closed.
const NO_DESCRIPTOR: &str = "vertex: cannot write the usage: Bad file descriptor (os error 9)";

/// A source read with every number below the limit taken.
const NO_NUMBER_LEFT: &str =
    "vertex: ok.vtx: cannot read the source: Too many open files (os error 24)";

/// What `check /dev/stdin` reports when standard input is `/dev/null`.
const EMPTY_SOURCE: &str = "/dev/stdin:1:1: error[missing-main]: no main function";

/// What `check bad.vtx` reports, in its present wording.
const REJECTED_SOURCE: &str = "bad.vtx:2:14: error[invalid-token]: unexpected character `@`";

/// Where a case runs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Where {
    /// `/dev` as the system has it.
    InPlace,
    /// An empty `/dev`, with the usual links and no `/dev/null`.
    Absent,
}

/// One call of the command, or several, that fail.
#[derive(Debug, Clone, Copy)]
struct Fault {
    /// The call's name.
    call: &'static str,
    /// The error it gives.
    error: &'static str,
    /// Which of the command's calls of that name fail: `1+` for all.
    when: &'static str,
}

/// Every `call` of the command fails with `error`.
const fn every(call: &'static str, error: &'static str) -> Fault {
    Fault {
        call,
        error,
        when: "1+",
    }
}

/// A case whose injected calls the test reads in the log and [`Case`] does
/// not count: how often the start asks is its own choice.
fn case(state: &'static str, arguments: &'static str, status: i32, error: Error) -> Case {
    Case {
        counted: false,
        ..Case::plain(state, arguments, status, error)
    }
}

/// `case`, a build that must leave its output.
fn builds(state: &'static str) -> Case {
    Case {
        made: "out ",
        ..case(state, "build ok.vtx -o out", 0, Error::Nothing)
    }
}

/// The logs of `cases`, each case run in `place` with `faults`.
///
/// The innermost shell makes calls of the same names while it sets the
/// descriptors, and the loader while it opens its libraries, and neither may
/// see the faults. So every case is run once with no fault, to count those
/// calls in its log, and then with each fault beginning after them, at the
/// start's first call. The first run's results are not looked at.
fn logs_of(place: Where, faults: &[Fault], cases: &[Case]) -> Vec<String> {
    let environment = match place {
        Where::InPlace => format!("{NEEDS_STRACE}printf 'namespace\\tready\\n'\n"),
        Where::Absent => {
            format!("{NEEDS_STRACE}{WITHOUT_DEV_NULL}printf 'namespace\\tready\\n'\n")
        }
    };
    let logged: Vec<Case> = cases
        .iter()
        .map(|case| Case {
            outer: LOGGED.to_owned(),
            ..case.clone()
        })
        .collect();
    let first = scratch();
    let found = start_cases::outcomes(&first, &environment, "namespace\tready", &logged);
    assert_eq!(found.len(), cases.len(), "{found:?}");

    let injected: Vec<Case> = logged
        .iter()
        .zip(logs(&first, cases.len()))
        .map(|(case, log)| Case {
            outer: faults.iter().fold(case.outer.clone(), |outer, fault| {
                format!("{outer} {}", injection(fault, &log))
            }),
            ..case.clone()
        })
        .collect();
    let second = scratch();
    check_in(&second, &environment, "namespace\tready", &injected);
    logs(&second, cases.len())
}

/// The logs of the `count` cases run in `scratch`.
fn logs(scratch: &common::Scratch, count: usize) -> Vec<String> {
    (1..=count)
        .map(|number| {
            fs::read_to_string(scratch.join(format!("cases/case{number}/st")))
                .expect("strace wrote its log")
        })
        .collect()
}

/// `strace`'s option for `fault`, counted from the start's first call, after
/// those the shell and the loader make in `log`.
fn injection(fault: &Fault, log: &str) -> String {
    let name = format!("{}(", fault.call);
    let start = from_the_start(log).len();
    let before = log
        .lines()
        .take(log.lines().count() - start)
        .filter(|line| line.starts_with(&name))
        .count();
    let (first, more) = match fault.when.strip_suffix('+') {
        Some(first) => (first, "+"),
        None => (fault.when, ""),
    };
    let first: usize = first.parse().expect("a number in `when`");
    format!(
        "-e inject={}:error={}:when={}{more}",
        fault.call,
        fault.error,
        before + first
    )
}

/// The lines of `log` from the start's first call, its `poll`, on.
fn from_the_start(log: &str) -> Vec<&str> {
    let calls = after_execve(log);
    let polled = calls
        .iter()
        .position(|line| line.starts_with("poll("))
        .unwrap_or_else(|| panic!("the start asks poll first:\n{log}"));
    calls[polled..].to_vec()
}

/// The calls of the start and of the runtime's look at the three, which ends
/// where the runtime reads its own memory map or the command its source.
fn of_the_start_and_the_runtime(log: &str) -> Vec<&str> {
    from_the_start(log)
        .into_iter()
        .take_while(|line| !line.contains("/proc/self/maps") && !line.contains(".vtx"))
        .collect()
}

/// Whether `call` closes descriptor 0, 1 or 2.
fn closes_one_of_the_three(call: &str) -> bool {
    ["close(0)", "close(1)", "close(2)"]
        .iter()
        .any(|close| call.starts_with(close))
}

/// The command's calls of `name` in `log`, the innermost shell's left out.
fn calls_of<'a>(log: &'a str, name: &str) -> Vec<&'a str> {
    let name = format!("{name}(");
    after_execve(log)
        .into_iter()
        .filter(|line| line.starts_with(&name))
        .collect()
}

/// Requires that `call` failed in the command by the fault, in each log:
/// without that, a case would show nothing about it.
fn require_injected(logs: &[String], cases: &[Case], call: &str) {
    for (log, case) in logs.iter().zip(cases) {
        assert!(
            calls_of(log, call)
                .iter()
                .any(|line| line.ends_with("(INJECTED)")),
            "{} `{}`: no {call} of the command was refused:\n{log}",
            case.state,
            case.arguments
        );
    }
}

/// The cases where each descriptor closed or open only as a path holds the
/// placeholder.
fn with_placeholders() -> Vec<Case> {
    vec![
        case("cuu", "check ok.vtx", 0, Error::Nothing),
        case("cuu", "check /dev/stdin", 2, Error::First(SOURCE_REFUSED)),
        case("ucu", "--help", 2, Error::First(USAGE_REFUSED)),
        builds("ucu"),
        case("uuc", "check ok.vtx", 0, Error::Nothing),
        case("uuc", "check bad.vtx", 1, Error::Nothing),
        case("ccc", "check ok.vtx", 0, Error::Nothing),
        builds("ccc"),
    ]
}

#[test]
fn where_fcntl_is_refused_each_descriptor_poll_reported_gets_a_placeholder() {
    let mut cases = with_placeholders();
    // `poll` reports a path as it does a closed descriptor, so each is
    // replaced, as where `fcntl` answers (W4, row F).
    cases.extend([
        case("puu", "check ok.vtx", 0, Error::Nothing),
        case("puu", "check /dev/stdin", 2, Error::First(SOURCE_REFUSED)),
        case("upu", "--help", 2, Error::First(USAGE_REFUSED)),
        case("uup", "check bad.vtx", 1, Error::Nothing),
        case("pcp", "check ok.vtx", 0, Error::Nothing),
        case("cpc", "--help", 2, Error::Nothing),
        builds("ppp"),
    ]);
    for error in REFUSALS {
        logs_of(Where::Absent, &[every("fcntl", error)], &cases);
    }
}

#[test]
fn where_fcntl_and_the_placeholder_are_refused_the_command_ends_with_2_and_its_line() {
    let refused = |when| {
        [
            every("fcntl", "EPERM"),
            Fault {
                when,
                ..every("epoll_create1", "EMFILE")
            },
        ]
    };
    let first = [
        case(
            "cuu",
            "check ok.vtx",
            2,
            Error::Only(cannot_start(0, TOO_MANY)),
        ),
        case("upu", "--help", 2, Error::Only(cannot_start(1, TOO_MANY))),
        case("uuc", "check ok.vtx", 2, Error::Nothing),
        case("cup", "build ok.vtx -o out", 2, Error::Nothing),
    ];
    let logs = logs_of(Where::Absent, &refused("1"), &first);
    require_injected(&logs, &first, "epoll_create1");

    let second = [case(
        "ccu",
        "build ok.vtx -o out",
        2,
        Error::Only(cannot_start(1, TOO_MANY)),
    )];
    let logs = logs_of(Where::Absent, &refused("2"), &second);
    require_injected(&logs, &second, "epoll_create1");
}

#[test]
fn where_fcntl_and_close_are_refused_a_path_stays_and_the_command_ends_with_2() {
    // The path cannot be closed, so its number is not free, and the
    // placeholder lands on another. A closed one needs no `close`.
    let cases = [
        case(
            "puu",
            "check ok.vtx",
            2,
            Error::Only(cannot_start(0, LANDED)),
        ),
        case("cuu", "check ok.vtx", 0, Error::Nothing),
    ];
    let faults = [every("fcntl", "EPERM"), every("close", "EPERM")];
    let logs = logs_of(Where::Absent, &faults, &cases);
    // Whether the start tries to close a number that is closed is its choice.
    require_injected(&logs[..1], &cases[..1], "close");
}

#[test]
fn where_poll_fails_and_dev_null_cannot_be_opened_each_closed_descriptor_gets_a_placeholder() {
    let mut cases = with_placeholders();
    // The path beside it stays: `F_GETFD` answers for it, so the runtime
    // would leave it, and a path that names it names the root directory.
    cases.extend([
        case("pcu", "check /dev/stdin", 2, Error::First(IS_A_DIRECTORY)),
        case("pcu", "--help", 2, Error::First(USAGE_REFUSED)),
        case("cpu", "check /dev/stdin", 2, Error::First(SOURCE_REFUSED)),
        case("cpu", "--help", 2, Error::First(NO_DESCRIPTOR)),
    ]);
    for error in SOFT {
        let logs = logs_of(Where::Absent, &[every("poll", error)], &cases);
        require_injected(&logs, &cases, "poll");
    }
}

#[test]
fn where_poll_fails_and_the_placeholder_is_refused_the_command_ends_with_2_and_its_line() {
    let faults = [every("poll", "EINVAL"), every("epoll_create1", "EMFILE")];
    let cases = [
        case(
            "cuu",
            "check ok.vtx",
            2,
            Error::Only(cannot_start(0, TOO_MANY)),
        ),
        case(
            "pcu",
            "build ok.vtx -o out",
            2,
            Error::Only(cannot_start(1, TOO_MANY)),
        ),
        case("uuc", "check bad.vtx", 2, Error::Nothing),
        case("ccc", "check ok.vtx", 2, Error::Nothing),
    ];
    let logs = logs_of(Where::Absent, &faults, &cases);
    require_injected(&logs, &cases, "epoll_create1");
}

/// Not new: it was so before VTX-049. After a failed `poll` a descriptor
/// open only as a path is one the runtime leaves, so the start may not put
/// anything there, whether `/dev/null` opens or not (W4, F4).
#[test]
fn where_poll_fails_and_nothing_is_closed_each_descriptor_stays_what_it_is() {
    let cases = [
        case("uuu", "check ok.vtx", 0, Error::Nothing),
        case("puu", "check /dev/stdin", 2, Error::First(IS_A_DIRECTORY)),
        case("upu", "--help", 2, Error::First(NO_DESCRIPTOR)),
        case("ppp", "check ok.vtx", 0, Error::Nothing),
    ];
    for place in [Where::InPlace, Where::Absent] {
        for log in logs_of(place, &[every("poll", "EINVAL")], &cases) {
            assert_nothing_was_put(&log);
        }
    }
}

/// Not new: it was so before VTX-049. With `poll` failing and `fcntl`
/// refused, nothing says that a descriptor is closed, and the runtime
/// leaves all three. A start that took the refusal for "closed" here, as it
/// may where `poll` has reported the descriptor, would close a usable one.
#[test]
fn where_poll_fails_and_fcntl_is_refused_each_descriptor_stays_what_it_is() {
    let cases = [
        case("uuu", "check ok.vtx", 0, Error::Nothing),
        case("uuu", "check /dev/stdin", 0, Error::Nothing),
        case("uuu", "check bad.vtx", 1, Error::First(REJECTED_SOURCE)),
        case("puu", "check /dev/stdin", 2, Error::First(IS_A_DIRECTORY)),
        case("cuu", "check ok.vtx", 0, Error::Nothing),
        case("ucu", "--help", 2, Error::First(NO_DESCRIPTOR)),
        case("uuc", "check bad.vtx", 1, Error::Nothing),
    ];
    for place in [Where::InPlace, Where::Absent] {
        for refusal in REFUSALS {
            let faults = [every("poll", "EINVAL"), every("fcntl", refusal)];
            let logs = logs_of(place, &faults, &cases);
            require_injected(&logs, &cases, "fcntl");
            for log in logs {
                assert_nothing_was_put(&log);
            }
        }
    }
}

/// Requires that neither the start nor the runtime opened `/dev/null`, made
/// a placeholder or closed one of the three in the command whose log is
/// `log`.
fn assert_nothing_was_put(log: &str) {
    let put: Vec<&str> = of_the_start_and_the_runtime(log)
        .into_iter()
        .filter(|line| {
            line.contains("\"/dev/null\"")
                || line.starts_with("epoll_create1(")
                || closes_one_of_the_three(line)
        })
        .collect();
    assert!(put.is_empty(), "{put:#?} in\n{log}");
}

/// Not new: it was so before VTX-049. An `fcntl` that answers `EBADF` for a
/// descriptor that is open makes the runtime open `/dev/null` on a higher
/// number, which it does not look at. The start must not end the command for
/// a number that is not the one it asked about.
#[test]
fn where_poll_fails_and_fcntl_calls_an_open_descriptor_closed_the_command_still_runs() {
    let cases = [
        case("uuu", "check ok.vtx", 0, Error::Nothing),
        case("uuu", "check /dev/stdin", 0, Error::Nothing),
        case("uuu", "check bad.vtx", 1, Error::First(REJECTED_SOURCE)),
    ];
    let faults = [every("poll", "EINVAL"), every("fcntl", "EBADF")];
    let logs = logs_of(Where::InPlace, &faults, &cases);
    require_injected(&logs, &cases, "fcntl");
}

/// The statuses are not new. That the start leaves `/dev/null` where it put
/// it, so that nothing is closed again and one open is made in all, is how a
/// start can fill here and still make no call that a sandbox did not let
/// the command make before (issue #98 is such a call, a `close`).
#[test]
fn where_poll_fails_and_dev_null_opens_it_is_opened_once_and_nothing_is_closed() {
    let cases = [
        case("cuu", "check /dev/stdin", 1, Error::First(EMPTY_SOURCE)),
        case("ucu", "--help", 0, Error::Nothing),
        case("ccc", "check ok.vtx", 0, Error::Nothing),
        case("pcu", "check /dev/stdin", 2, Error::First(IS_A_DIRECTORY)),
    ];
    for error in SOFT {
        let logs = logs_of(Where::InPlace, &[every("poll", error)], &cases);
        for (log, case) in logs.iter().zip(&cases) {
            let closed = case.state.matches('c').count();
            let calls = shared_calls(log);
            let count = |name: &str| calls.iter().filter(|call| call.starts_with(name)).count();
            assert_eq!(
                (count("poll("), count("openat("), count("dup(")),
                (2, 1, closed - 1),
                "{} `{}`: {calls:#?}",
                case.state,
                case.arguments
            );
            let last = calls.last().expect("calls were made");
            assert!(
                last.starts_with("poll("),
                "{} `{}`: the runtime still found a descriptor to fill: {calls:#?}",
                case.state,
                case.arguments
            );
            assert!(
                !of_the_start_and_the_runtime(log)
                    .into_iter()
                    .any(closes_one_of_the_three),
                "a standard descriptor was closed:\n{log}"
            );
        }
    }
}

/// Not new: the runtime aborts on any other error of `poll` whatever the
/// start does (issue #95), so the start does nothing but ask. The status is
/// the defect of #95 and no requirement.
#[test]
fn where_poll_fails_with_another_error_the_start_makes_no_other_call() {
    let cases = [
        case("uuu", "check ok.vtx", 134, Error::Nothing),
        case("cuu", "check ok.vtx", 134, Error::Nothing),
    ];
    for error in REFUSALS {
        for log in logs_of(Where::Absent, &[every("poll", error)], &cases) {
            assert_eq!(shared_calls(&log).len(), 2, "{log}");
            assert_nothing_was_put(&log);
        }
    }
}

/// At a limit of one or two open files `poll` of three fails with `EINVAL`
/// by itself: no `strace` here. The limit is set in a shell of its own that
/// opens nothing, since the innermost one needs a number above nine.
#[test]
fn at_a_limit_of_one_or_two_open_files_the_command_ends_with_2_and_is_not_aborted() {
    let at = |limit: u8, state, error| Case {
        inner: match limit {
            1 => "sh -c \"$AT_ONE\"",
            _ => "sh -c \"$AT_TWO\"",
        },
        ..case(state, "check ok.vtx", 2, error)
    };
    let one_line = |fd| Error::Only(cannot_start(fd, TOO_MANY));
    let limits = "AT_ONE='ulimit -n 1; exec \"$0\" \"$@\"' AT_TWO='ulimit -n 2; exec \"$0\" \"$@\"'\n\
                  export AT_ONE AT_TWO\nprintf 'namespace\\tready\\n'\n";

    // `/dev/null` gets the numbers below the limit; there is none for the
    // first closed descriptor at or above it.
    let in_place = [
        at(1, "ccu", one_line(1)),
        at(1, "cuc", Error::Nothing),
        at(1, "ccc", Error::Nothing),
        at(2, "cuc", Error::Nothing),
        at(2, "ucc", Error::Nothing),
        at(2, "ccc", Error::Nothing),
        // Not new: every closed one is below the limit.
        at(1, "cuu", Error::Only(NO_NUMBER_LEFT.to_owned())),
        at(2, "ccu", Error::Only(NO_NUMBER_LEFT.to_owned())),
    ];
    check_in(&scratch(), limits, "namespace\tready", &in_place);

    let absent = [
        at(1, "cuu", Error::Only(NO_NUMBER_LEFT.to_owned())),
        at(2, "ucu", Error::Only(NO_NUMBER_LEFT.to_owned())),
        at(2, "ccu", Error::Only(NO_NUMBER_LEFT.to_owned())),
        at(1, "ccu", one_line(1)),
        at(2, "ccc", Error::Nothing),
    ];
    let without = format!("{WITHOUT_DEV_NULL}{limits}");
    check_in(&scratch(), &without, "namespace\tready", &absent);
}

/// Issue #96: the line went out in eight `write` calls, which another writer
/// could come between and a failing one could cut.
#[test]
fn the_line_of_a_start_that_fails_goes_out_in_one_write() {
    let cases = [
        ("cuu", "check ok.vtx", cannot_start(0, TOO_MANY)),
        ("puu", "--help", cannot_start(0, TOO_MANY)),
        ("ucu", "check ok.vtx", cannot_start(1, TOO_MANY)),
    ];
    let refused: Vec<Case> = cases
        .iter()
        .map(|(state, arguments, line)| Case {
            outer: EPOLL_REFUSED.replace("%W", "1"),
            ..case(state, arguments, 2, Error::Only(line.clone()))
        })
        .collect();
    let scratch = scratch();
    let environment = format!("{NEEDS_STRACE}{WITHOUT_DEV_NULL}printf 'namespace\\tready\\n'\n");
    check_in(&scratch, &environment, "namespace\tready", &refused);

    for (log, (state, _, line)) in logs(&scratch, cases.len()).iter().zip(&cases) {
        let writes = calls_of(log, "write");
        assert!(
            writes.len() == 1
                && writes[0].starts_with("write(2, ")
                && writes[0].ends_with(&format!(" = {}", line.len() + 1)),
            "{state}: {} calls for a line of {} bytes: {writes:#?}",
            writes.len(),
            line.len() + 1
        );
    }
}
