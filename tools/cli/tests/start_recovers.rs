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
//!   only as a path stays what it is, and the start leaves all three as soon
//!   as `fcntl` is refused for one of them (RFC-0006, row B3′). It may fill no
//!   other than the runtime would;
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

use common::given_command;
use start_cases::faults::{
    LOGGED, SOFT, Where, builds, calls_of, case, every, from_the_start, logs, logs_of,
    require_injected, with_placeholders,
};
use start_cases::{
    Case, EMPTY_SOURCE, EPOLL_REFUSED, Error, IS_A_DIRECTORY, LANDED, NEEDS_STRACE, NO_NUMBER_LEFT,
    PROLOGUE, REJECTED_SOURCE, SOURCE_REFUSED, TOO_MANY, USAGE_REFUSED, WITHOUT_DEV_NULL,
    cannot_start, check_in, in_a_namespace, scratch, shared_calls,
};
use std::fs;

/// The errors a sandbox refuses `fcntl` with.
const REFUSALS: [&str; 2] = ["EPERM", "ENOSYS"];

/// The usage on a descriptor open only as a path, or closed.
const NO_DESCRIPTOR: &str = "vertex: cannot write the usage: Bad file descriptor (os error 9)";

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
            every("epoll_create1", "EMFILE").at(when),
        ]
    };
    let first = [
        case(
            "cuu",
            "check ok.vtx",
            2,
            Error::Only(cannot_start(0, TOO_MANY)),
        ),
        // Of two the first: nothing is tried for the other, for which the
        // placeholder would not be refused.
        case(
            "ccu",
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
/// the defect of #95 and no requirement. `EFAULT` is one that `poll` itself
/// can give.
#[test]
fn where_poll_fails_with_another_error_the_start_makes_no_other_call() {
    let cases = [
        case("uuu", "check ok.vtx", 134, Error::Nothing),
        case("cuu", "check ok.vtx", 134, Error::Nothing),
    ];
    for error in REFUSALS.into_iter().chain(["EFAULT"]) {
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

/// At a limit of 0 no descriptor can be opened at all, `/dev/null` in place or
/// not. A dynamically linked command does not get so far: its loader finds no
/// number for a library and ends it with 127. So the ends are those of the
/// command that `VERTEX_COMMAND` names, the statically linked one, and a
/// plain `cargo test` only shows that the limit is there.
#[test]
fn at_a_limit_of_no_open_files_the_official_command_ends_with_2_and_is_not_aborted() {
    let at_none = |case| Case {
        inner: r#"sh -c "ulimit -n 0; exec \"\$0\" \"\$@\"""#,
        ..case
    };
    let in_place = "printf 'namespace\\tready\\n'\n";
    if given_command().is_none() {
        let loader = [at_none(case("uuc", "check bad.vtx", 127, Error::Nothing))];
        check_in(&scratch(), in_place, "namespace\tready", &loader);
        return;
    }

    let one_line = |fd| Error::Only(cannot_start(fd, TOO_MANY));
    let filled = [
        case("cuu", "check ok.vtx", 2, one_line(0)),
        case("ucu", "check ok.vtx", 2, one_line(1)),
        case("pcu", "check ok.vtx", 2, one_line(1)),
        case("uuc", "check bad.vtx", 2, Error::Nothing),
        case("ccc", "build ok.vtx -o out", 2, Error::Nothing),
    ]
    .map(at_none);
    // Not new: nothing is closed, and the source has no number.
    let left = ["uuu", "puu"].map(|state| {
        let unread = Error::Only(NO_NUMBER_LEFT.to_owned());
        at_none(case(state, "check ok.vtx", 2, unread))
    });
    let cases = [&filled[..], &left].concat();
    check_in(&scratch(), in_place, "namespace\tready", &cases);
    let without = format!("{WITHOUT_DEV_NULL}{in_place}");
    check_in(&scratch(), &without, "namespace\tready", &cases);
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

/// Without this limit each case that a signal ends starts the system's crash
/// handler, if it has one ([`common::unshare`]).
#[test]
fn where_the_cases_run_a_core_dump_has_a_limit_of_one_byte() {
    let limits = |text: &str| -> Vec<String> {
        text.lines()
            .find_map(|line| line.strip_prefix("Max core file size"))
            .unwrap_or_else(|| panic!("no limit of the core file size in\n{text}"))
            .split_whitespace()
            .take(2)
            .map(str::to_owned)
            .collect()
    };
    let cases = ["", LOGGED].map(|outer| Case {
        outer: outer.to_owned(),
        pre: "cat /proc/self/limits > limits;",
        made: "limits ",
        ..case("uuu", "check ok.vtx", 0, Error::Nothing)
    });
    let scratch = scratch();
    let environment = format!("{NEEDS_STRACE}printf 'namespace\\tready\\n'\n");
    check_in(&scratch, &environment, "namespace\tready", &cases);

    // A hard limit of 0 cannot be raised.
    let own = fs::read_to_string("/proc/self/limits").expect("this process's limits");
    let wanted = if limits(&own)[1] == "0" { "0" } else { "1" };
    for case in ["case1", "case2"] {
        let there = fs::read_to_string(scratch.join(format!("cases/{case}/limits")));
        let there = limits(&there.expect("written by the case"));
        assert_eq!(there, [wanted, wanted], "{case}");
    }
}

/// `strace` would end itself by the signal that ended the command, with a
/// limit for the core dump that it sets to 0: one more crash for the system's
/// handler. The shell around it reports an end by a signal on its standard
/// error, as it does without `strace`.
#[test]
fn strace_gives_the_signal_that_ended_the_command_as_its_status_and_is_not_ended_by_it() {
    for (outer, reports) in [(LOGGED, 0), ("", 2)] {
        let script: String = ["kill -ABRT $$;", "kill -SYS $$;"]
            .map(|pre| {
                Case {
                    outer: outer.to_owned(),
                    pre,
                    ..case("uuu", "check ok.vtx", 0, Error::Nothing)
                }
                .script()
            })
            .concat();

        let (out, err, status) =
            in_a_namespace(&scratch(), &format!("{PROLOGUE}{NEEDS_STRACE}{script}"));

        assert_eq!(status, Some(0), "standard error:\n{err}");
        let ends: Vec<&str> = out.lines().filter_map(|l| l.split('\t').nth(3)).collect();
        assert_eq!(ends, ["134", "159"], "{out}");
        assert_eq!(err.lines().count(), reports, "`{outer}`:\n{err}");
    }
}
