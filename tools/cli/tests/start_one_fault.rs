//! The start of the command where a fault meets one call and spares the next
//! of the same name: `fcntl` refused for one of the three descriptors, or
//! `poll` failing once (VTX-049, RFC-0006, steps 1 and 7). `strace` counts the
//! calls; a seccomp filter cannot, but it can refuse `fcntl` for one
//! descriptor and answer for the others.
//!
//! The expected calls and ends are those of RFC-0006's steps and table, put
//! down before the change was in the command:
//!
//! - after a `poll` that failed with `EINVAL`, `ENOMEM` or `EAGAIN` the start
//!   asks `fcntl(F_GETFD)` of 0, 1 and 2, all three, before it opens
//!   anything;
//! - where one of the three answers is an error other than `EBADF`, it opens
//!   nothing and the runtime has all three (row B3′). To fill the others
//!   would put `/dev/null` on the number of the refused one, if that is
//!   closed, and at a low limit on open files the command would then miss a
//!   number that it has today;
//! - where the three answer, it fills each closed one (rows B4 and B5), and
//!   the runtime finds nothing to fill.
//!
//! Status 134 is the runtime's abort, where it cannot open `/dev/null`
//! either. It is no requirement: these tests hold it so that a change of it
//! is seen. A test whose cases all gave the same before VTX-049 says so.

mod common;
mod start_cases;

use start_cases::faults::{
    EVERY_CALL, Fault, IS_IT_CLOSED, OPEN, SOFT, Where, builds, calls_of, calls_until_poll, case,
    every, logs_of, require_calls, require_injected, run_logging, with_placeholders,
};
use start_cases::{
    Case, EMPTY_SOURCE, Error, IS_A_DIRECTORY, NO_NUMBER_LEFT, REJECTED_SOURCE, shared_calls,
};

/// The states of the three in the cases that refuse one answer: every one
/// of usable and closed descriptors, and some with one open only as a path.
const STATES: [&str; 11] = [
    "uuu", "cuu", "ucu", "uuc", "ccu", "cuc", "ucc", "ccc", "puu", "pcu", "upc",
];

/// Which call of `fcntl` is refused, for each descriptor: the start asks of
/// 0, 1 and 2 in turn.
const CALL_FOR: [&str; 3] = ["1", "2", "3"];

/// A descriptor's number as the result of a call.
const NUMBER: [&str; 3] = ["0", "1", "2"];
/// The `dup` of each, as `strace` shows it.
const DUP_OF: [&str; 3] = ["dup(0)", "dup(1)", "dup(2)"];

/// What sets a limit of one or two open files, between the innermost shell,
/// which needs a number above nine, and the command.
const AT_ONE: &str = r#"sh -c "ulimit -n 1; exec \"\$0\" \"\$@\"""#;
const AT_TWO: &str = r#"sh -c "ulimit -n 2; exec \"\$0\" \"\$@\"""#;

/// The closed descriptors of `state`.
fn closed_in(state: &str) -> Vec<usize> {
    (0..)
        .zip(state.bytes())
        .filter_map(|(fd, state)| (state == b'c').then_some(fd))
        .collect()
}

/// The start's calls after which it knows which descriptors are closed: a
/// `poll` that failed, and its question about each of the three, the one
/// about `refused` refused.
fn asked(state: &str, refused: Option<usize>) -> Vec<(&'static str, &'static str)> {
    let closed = closed_in(state);
    let questions = IS_IT_CLOSED.into_iter().enumerate().map(|(fd, question)| {
        let fails = closed.contains(&fd) || refused == Some(fd);
        (question, if fails { "-1" } else { "0" })
    });
    [("poll(", "-1")].into_iter().chain(questions).collect()
}

/// `poll` failing at every call, and `fcntl` refused at the one call that
/// `when` names.
fn refused_at(when: &'static str) -> [Fault; 2] {
    [every("poll", "EINVAL"), every("fcntl", "EPERM").at(when)]
}

/// `case` at the limit that `inner` sets.
fn at(inner: &'static str, case: Case) -> Case {
    Case { inner, ..case }
}

/// Requires that in each log of `cases` the first `poll` failed by itself,
/// at the limit on open files, and by no injection.
fn require_poll_failed_by_itself(logs: &[String], cases: &[Case]) {
    for (log, case) in logs.iter().zip(cases) {
        let first = calls_of(log, "poll")[0];
        assert!(
            first.contains(" = -1 EINVAL") && !first.ends_with("(INJECTED)"),
            "{} `{}`: {first}",
            case.state,
            case.arguments
        );
    }
}

/// Requires that the runtime's `poll`, the second in `log`, found nothing to
/// fill, and that nothing opened `/dev/null` after it.
fn require_nothing_left_to_fill(log: &str, state: &str) {
    let calls = calls_until_poll(log, 2);
    let polls: Vec<&str> = calls
        .iter()
        .filter(|(call, _)| call.starts_with("poll("))
        .map(|(_, result)| *result)
        .collect();
    let last = shared_calls(log).pop().unwrap_or_default();
    assert!(
        polls == ["-1", "0"] && last.starts_with("poll("),
        "{state}: the runtime still found a descriptor to fill:\n{log}"
    );
}

/// Row B3, in every system call and not only in those the other tests log:
/// where nothing is closed, the start makes no call but `poll` and the three
/// questions. The ends were the same before VTX-049.
#[test]
fn after_a_failed_poll_with_nothing_closed_the_start_only_asks() {
    let cases =
        ["uuu", "puu", "upu", "ppp"].map(|state| case(state, "check ok.vtx", 0, Error::Nothing));
    for place in [Where::InPlace, Where::Absent] {
        for error in SOFT {
            let (printed, logs) = run_logging(EVERY_CALL, place, &[every("poll", error)], &cases);
            start_cases::require_as_expected(&cases, &printed);
            for (log, case) in logs.iter().zip(&cases) {
                require_calls(log, 1, &asked(case.state, None));
            }
        }
    }
}

/// Row B3′, in every system call too.
#[test]
fn where_one_of_the_three_answers_is_refused_the_start_asks_all_three_and_opens_nothing() {
    for place in [Where::InPlace, Where::Absent] {
        for (refused, when) in CALL_FOR.into_iter().enumerate() {
            // The ends are the next tests' and are not looked at here.
            let cases = STATES.map(|state| case(state, "check ok.vtx", 0, Error::Nothing));
            let (_, logs) = run_logging(EVERY_CALL, place, &refused_at(when), &cases);
            for (log, state) in logs.iter().zip(STATES) {
                require_calls(log, 1, &asked(state, Some(refused)));
                let question = calls_of(log, "fcntl")[refused];
                assert!(
                    question.starts_with(IS_IT_CLOSED[refused]) && question.ends_with("(INJECTED)"),
                    "{state}: {question} was to be refused"
                );
            }
        }
    }
}

/// Not new: each ended so before VTX-049, when the refusal met the runtime's
/// question. The runtime puts `/dev/null` on each closed descriptor, and here
/// the refused one is not closed.
#[test]
fn where_the_answer_for_an_open_descriptor_is_refused_the_closed_ones_get_dev_null() {
    for (refused, when) in CALL_FOR.into_iter().enumerate() {
        let passes = STATES.map(|state| case(state, "check ok.vtx", 0, Error::Nothing));
        let on_dev_null = [
            case("uuu", "check bad.vtx", 1, Error::First(REJECTED_SOURCE)),
            case("cuu", "check /dev/stdin", 1, Error::First(EMPTY_SOURCE)),
            case("ucu", "--help", 0, Error::Nothing),
            case("uuc", "check bad.vtx", 1, Error::Nothing),
        ];
        let cases: Vec<Case> = passes
            .into_iter()
            .chain(on_dev_null)
            .filter(|case| !closed_in(case.state).contains(&refused))
            .collect();
        let logs = logs_of(Where::InPlace, &refused_at(when), &cases);
        require_injected(&logs, &cases, "fcntl");
    }
}

/// The refusal meets the start's question and no longer the runtime's, so the
/// runtime is told of that descriptor too, and puts `/dev/null` on it. Before
/// VTX-049 it stayed closed, and the status was 2, but in the second case: what
/// the runtime opened for 1 landed on 0, and 1 stayed closed.
#[test]
fn where_the_answer_for_a_closed_descriptor_is_refused_once_it_gets_dev_null_too() {
    let cases = [
        (
            "1",
            case("cuu", "check /dev/stdin", 1, Error::First(EMPTY_SOURCE)),
        ),
        (
            "1",
            case("ccu", "check /dev/stdin", 1, Error::First(EMPTY_SOURCE)),
        ),
        ("2", case("ucu", "--help", 0, Error::Nothing)),
        ("2", case("ccu", "--help", 0, Error::Nothing)),
    ];
    for (when, case) in cases {
        let cases = [case];
        let logs = logs_of(Where::InPlace, &refused_at(when), &cases);
        require_injected(&logs, &cases, "fcntl");
    }
}

/// Whether the descriptor `refused` is closed in `state` and no other is.
fn is_the_only_closed(refused: usize, state: &str) -> bool {
    closed_in(state) == [refused]
}

/// Not new: without `/dev/null` the runtime cannot fill a closed descriptor
/// and aborts, and runs the command where none is closed ("What stays").
#[test]
fn where_one_answer_is_refused_and_there_is_no_dev_null_the_runtime_decides_as_before() {
    for (refused, when) in CALL_FOR.into_iter().enumerate() {
        let cases: Vec<Case> = STATES
            .into_iter()
            .filter(|state| !is_the_only_closed(refused, state))
            .map(|state| {
                let status = if closed_in(state).is_empty() { 0 } else { 134 };
                case(state, "check ok.vtx", status, Error::Nothing)
            })
            .collect();
        // That the call was refused is in the test of the calls. Before
        // VTX-049 the runtime could abort before it came to that one.
        logs_of(Where::Absent, &refused_at(when), &cases);
    }
}

/// "What gets worse", 1, the first row of its first table: each gave 0 before
/// VTX-049, when the one refusal hid the only closed descriptor from the
/// runtime. A policy that refuses for good still hides it
/// (`where_poll_fails_and_fcntl_is_refused_each_descriptor_stays_what_it_is`).
#[test]
fn where_the_answer_for_the_only_closed_descriptor_is_refused_once_the_runtime_aborts() {
    for (refused, when) in CALL_FOR.into_iter().enumerate() {
        let cases: Vec<Case> = STATES
            .into_iter()
            .filter(|state| is_the_only_closed(refused, state))
            .map(|state| case(state, "check ok.vtx", 134, Error::Nothing))
            .collect();
        let logs = logs_of(Where::Absent, &refused_at(when), &cases);
        require_injected(&logs, &cases, "fcntl");
    }
}

/// Not new, and the start that decided row B3′. `poll` fails by itself at
/// this limit, and `fcntl` is refused for descriptor 0 at the start's
/// question and at the runtime's. What the runtime opens for the other
/// closed descriptor lands on 0, and that one stays closed. With 0 and 1
/// closed the source then gets 1; with 0 and 2 closed no number is left for
/// it. A start that opened for the other one itself would put that on 0, and
/// the runtime would open for it once more: with 0 and 1 closed no number
/// would be left for the source, status 2, and with 0 and 2 closed none for
/// the runtime, status 134.
#[test]
fn at_a_limit_of_two_a_descriptor_refused_for_good_costs_the_command_no_number() {
    let cases = [
        at(AT_TWO, case("ccu", "check ok.vtx", 0, Error::Nothing)),
        at(AT_TWO, case("cuc", "check ok.vtx", 2, Error::Nothing)),
    ];
    let logs = logs_of(Where::InPlace, &[every("fcntl", "EPERM").at("1+3")], &cases);
    require_injected(&logs, &cases, "fcntl");
    require_poll_failed_by_itself(&logs, &cases);
}

/// "What gets worse", 1, its second table: one refusal that comes once, at a
/// limit at which `poll` fails by itself, and no other fault. It meets the
/// start's question and spares the runtime's, which fills both closed
/// descriptors, and one number is missing. Before VTX-049 the ends were 0,
/// 1, 2 and 2.
#[test]
fn at_a_low_limit_one_refusal_that_comes_once_costs_the_command_a_number() {
    let no_number_for_bad = NO_NUMBER_LEFT.replace("ok.vtx", "bad.vtx");
    let cases = [
        at(
            AT_TWO,
            case(
                "ccu",
                "check ok.vtx",
                2,
                Error::Only(NO_NUMBER_LEFT.to_owned()),
            ),
        ),
        at(
            AT_TWO,
            case("ccu", "check bad.vtx", 2, Error::Only(no_number_for_bad)),
        ),
        at(AT_ONE, case("ccu", "check ok.vtx", 134, Error::Nothing)),
        at(AT_TWO, case("cuc", "check ok.vtx", 134, Error::Nothing)),
    ];
    let logs = logs_of(Where::InPlace, &[every("fcntl", "EPERM").at("1")], &cases);
    require_injected(&logs, &cases, "fcntl");
    require_poll_failed_by_itself(&logs, &cases);
}

/// Row B4. The ends were the same before VTX-049; the runtime's `poll`, which
/// answers, then reported each closed descriptor.
#[test]
fn where_poll_fails_once_each_closed_descriptor_has_dev_null_before_the_runtime_asks() {
    let cases = [
        case("cuu", "check /dev/stdin", 1, Error::First(EMPTY_SOURCE)),
        case("ucu", "--help", 0, Error::Nothing),
        case("uuc", "check bad.vtx", 1, Error::Nothing),
        case("ccu", "check ok.vtx", 0, Error::Nothing),
        case("ucc", "--help", 0, Error::Nothing),
        builds("ccc"),
    ];
    let logs = logs_of(Where::InPlace, &[every("poll", "EINVAL").at("1")], &cases);
    for (log, case) in logs.iter().zip(&cases) {
        let closed = closed_in(case.state);
        let (first, others) = closed.split_first().expect("one is closed in each");
        let duplicates = others.iter().map(|fd| (DUP_OF[*first], NUMBER[*fd]));
        let expected: Vec<(&str, &str)> = asked(case.state, None)
            .into_iter()
            .chain([(OPEN, NUMBER[*first])])
            .chain(duplicates)
            .collect();
        require_calls(log, 1, &expected);
        require_nothing_left_to_fill(log, case.state);
    }
}

/// Row B5. Before VTX-049 the runtime aborted in each of these: its `poll`
/// answered, and its open of `/dev/null` failed.
#[test]
fn where_poll_fails_once_and_there_is_no_dev_null_each_closed_descriptor_has_the_placeholder() {
    let cases = with_placeholders();
    for error in SOFT {
        let logs = logs_of(Where::Absent, &[every("poll", error).at("1")], &cases);
        for (log, case) in logs.iter().zip(&cases) {
            require_nothing_left_to_fill(log, case.state);
            assert_eq!(
                calls_of(log, "epoll_create1").len(),
                closed_in(case.state).len(),
                "{}:\n{log}",
                case.state
            );
        }
    }
}

/// Not new ("What stays", issue #98's kind). `fcntl` answers for a descriptor
/// open only as a path, so the start leaves it. The runtime's `poll` answers
/// and reports it: where `/dev/null` opens, that lands on another number and
/// the path stays; where it does not, the runtime aborts.
#[test]
fn where_poll_fails_once_a_descriptor_open_only_as_a_path_is_left_to_the_runtime() {
    let once = [every("poll", "EINVAL").at("1")];
    let in_place = [
        case("puu", "check /dev/stdin", 2, Error::First(IS_A_DIRECTORY)),
        case("pcu", "check /dev/stdin", 2, Error::First(IS_A_DIRECTORY)),
        case("pcu", "--help", 0, Error::Nothing),
        case("cpu", "check /dev/stdin", 1, Error::First(EMPTY_SOURCE)),
    ];
    let logs = logs_of(Where::InPlace, &once, &in_place);
    require_injected(&logs, &in_place, "poll");

    let absent =
        ["puu", "pcu", "cpu"].map(|state| case(state, "check ok.vtx", 134, Error::Nothing));
    let logs = logs_of(Where::Absent, &once, &absent);
    require_injected(&logs, &absent, "poll");
}
