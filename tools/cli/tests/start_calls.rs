//! Which calls the start of the command makes where a sandbox refuses
//! `fcntl` or `poll` fails, and what it does with an answer that comes only
//! from a tool: an interrupted `poll`, a false `fcntl`, a short `write`, a
//! filter that kills (VTX-049; issues #69, #79 and #96). What the command
//! ends in otherwise is in `start_recovers.rs`.
//!
//! The expected calls and ends are those of RFC-0006's steps and table, put
//! down before the change was in the command. The rows B1 to G′ named below are
//! rows of that table. Some tests hold for the command as it was, and they
//! say so.

mod common;
mod start_cases;

use start_cases::faults::{
    Fault, IS_IT_CLOSED, OPEN, PLACEHOLDER, Where, answers, builds, calls_of, calls_until_poll,
    case, every, kills, logs_of, require_calls, run,
};
use start_cases::{
    Case, EMPTY_SOURCE, Error, LANDED, NEEDS_STRACE, SOURCE_REFUSED, TOO_MANY, USAGE_REFUSED,
    WITHOUT_DEV_NULL, cannot_start,
};

/// What the standard library of a debug build says before it aborts for a
/// descriptor that it is to close and that `fcntl` calls closed.
const CLOSED_ALREADY: &str =
    "fatal runtime error: IO Safety violation: owned file descriptor already closed, aborting";

/// How `strace` shows the start's question about a descriptor that `poll`
/// reported.
const IS_0_A_PATH: &str = "fcntl(0, F_GETFL";

/// The log of the one `case` in `place` with `faults`.
fn log_of(place: Where, faults: &[Fault], case: Case) -> String {
    logs_of(place, faults, &[case]).remove(0)
}

/// Not new, and review T49-1: the start asks `fcntl` nothing where `poll`
/// reports none of the three, and nothing where `/dev/null` opens. Under a
/// filter that kills `fcntl`, a start that asked there would end a command
/// that works. The standard library of a debug build asks it later, so what
/// counts is what comes before the runtime's own `poll`.
#[test]
fn where_poll_reports_nothing_or_dev_null_opens_the_start_asks_fcntl_nothing() {
    let passes = |state| case(state, "check ok.vtx", 0, Error::Nothing);
    for place in [Where::InPlace, Where::Absent] {
        let log = log_of(place, &[], passes("uuu"));
        require_calls(&log, 1, &[("poll(", "0")]);
    }

    let reported = [
        ("cuu", "1"),
        ("ccu", "2"),
        ("ccc", "3"),
        ("puu", "1"),
        ("pcp", "3"),
    ];
    let cases = reported.map(|(state, _)| passes(state));
    for (log, (state, count)) in logs_of(Where::InPlace, &[], &cases).iter().zip(reported) {
        let calls = calls_until_poll(log, 1);
        let opened = calls
            .iter()
            .any(|(call, result)| *call == OPEN && *result != "-1");
        let asked = calls.iter().any(|(call, _)| call.starts_with("fcntl("));
        assert!(
            calls[0].1 == count && opened && !asked,
            "{state}: {calls:#?} in\n{log}"
        );
    }
}

/// Rows B3 to B6.
#[test]
fn after_a_failed_poll_the_start_asks_of_all_three_and_then_opens_for_the_closed_ones() {
    let failed = every("poll", "EINVAL");
    let [first, second, third] = IS_IT_CLOSED;

    let log = log_of(
        Where::Absent,
        &[failed],
        case("puu", "check ok.vtx", 0, Error::Nothing),
    );
    require_calls(
        &log,
        1,
        &[("poll(", "-1"), (first, "0"), (second, "0"), (third, "0")],
    );

    let log = log_of(
        Where::InPlace,
        &[failed],
        case("ccu", "check /dev/stdin", 1, Error::First(EMPTY_SOURCE)),
    );
    let asked = [("poll(", "-1"), (first, "-1"), (second, "-1"), (third, "0")];
    require_calls(
        &log,
        1,
        &[&asked[..], &[(OPEN, "0"), ("dup(0)", "1")]].concat(),
    );

    let log = log_of(
        Where::Absent,
        &[failed],
        case("cuu", "check ok.vtx", 0, Error::Nothing),
    );
    let asked = [("poll(", "-1"), (first, "-1"), (second, "0"), (third, "0")];
    require_calls(
        &log,
        1,
        &[&asked[..], &[(OPEN, "-1"), (PLACEHOLDER, "0")]].concat(),
    );

    let line = cannot_start(0, TOO_MANY);
    let length = (line.len() + 1).to_string();
    let log = log_of(
        Where::Absent,
        &[failed, every("epoll_create1", "EMFILE")],
        case("cuu", "check ok.vtx", 2, Error::Only(line)),
    );
    let ended = [
        (OPEN, "-1"),
        (PLACEHOLDER, "-1"),
        ("write(2, ", length.as_str()),
    ];
    require_calls(&log, 1, &[&asked[..], &ended].concat());

    // With two closed the first ends it: the line names that one, and nothing
    // is tried for the other.
    let log = log_of(
        Where::Absent,
        &[failed, every("epoll_create1", "EMFILE")],
        case(
            "ccu",
            "check ok.vtx",
            2,
            Error::Only(cannot_start(0, TOO_MANY)),
        ),
    );
    let asked = [("poll(", "-1"), (first, "-1"), (second, "-1"), (third, "0")];
    require_calls(&log, 1, &[&asked[..], &ended].concat());

    // With descriptor 2 closed the same, and no write.
    let log = log_of(
        Where::Absent,
        &[failed, every("epoll_create1", "EMFILE")],
        case("uuc", "check ok.vtx", 2, Error::Nothing),
    );
    let asked = [("poll(", "-1"), (first, "0"), (second, "0"), (third, "-1")];
    require_calls(&log, 1, &[&asked[..], &ended[..2]].concat());
}

/// Row E1: what `fcntl` does not tell apart is closed, where that gives an
/// error too.
#[test]
fn where_fcntl_is_refused_the_start_closes_what_poll_reported_and_puts_the_placeholder() {
    for (state, closed) in [("puu", "0"), ("cuu", "-1")] {
        let log = log_of(
            Where::Absent,
            &[every("fcntl", "EPERM")],
            case(state, "check ok.vtx", 0, Error::Nothing),
        );
        require_calls(
            &log,
            1,
            &[
                ("poll(", "1"),
                (OPEN, "-1"),
                (IS_0_A_PATH, "-1"),
                ("close(0)", closed),
                (PLACEHOLDER, "0"),
            ],
        );
    }
}

/// Row E1 where `fcntl` is refused for one descriptor and answers for the
/// other.
#[test]
fn where_fcntl_is_refused_once_both_descriptors_get_a_placeholder() {
    let cases = [
        case("cpu", "check /dev/stdin", 2, Error::First(SOURCE_REFUSED)),
        case("cpu", "--help", 2, Error::First(USAGE_REFUSED)),
        case("pcu", "check /dev/stdin", 2, Error::First(SOURCE_REFUSED)),
        case("pcu", "--help", 2, Error::First(USAGE_REFUSED)),
        builds("ppu"),
    ];
    for when in ["1", "2"] {
        logs_of(Where::Absent, &[every("fcntl", "EPERM").at(when)], &cases);
    }
}

/// Row B1. The runtime asks again after `EINTR`, so the start does: it then
/// ends as where nothing interrupted it.
#[test]
fn an_interrupted_poll_is_asked_again_until_it_answers() {
    let cases = [
        case("cuu", "check ok.vtx", 0, Error::Nothing),
        case("uuu", "check ok.vtx", 0, Error::Nothing),
        case("cuu", "check /dev/stdin", 2, Error::First(SOURCE_REFUSED)),
        case("upu", "--help", 2, Error::First(USAGE_REFUSED)),
        case("uup", "check bad.vtx", 1, Error::Nothing),
        builds("ccc"),
    ];
    for (when, interrupted) in [("1", 1), ("1..3", 3)] {
        let logs = logs_of(Where::Absent, &[every("poll", "EINTR").at(when)], &cases);
        let again = vec![("poll(", "-1"); interrupted];
        let then = [
            ("poll(", "1"),
            (OPEN, "-1"),
            (IS_0_A_PATH, "-1"),
            (PLACEHOLDER, "0"),
        ];
        require_calls(&logs[0], interrupted + 1, &[&again[..], &then].concat());
        require_calls(
            &logs[1],
            interrupted + 1,
            &[&again[..], &[("poll(", "0")]].concat(),
        );
    }
}

/// Row B1, "as often as it comes" (case 8). No number shows that there is no
/// bound; this one is past those that somebody would choose, 1,024 among
/// them. A start that gave up would leave the rest to the runtime, which asks
/// as often: then one `poll` fewer is made in all.
#[test]
fn a_poll_interrupted_more_than_a_thousand_times_is_still_asked_again() {
    const TIMES: usize = 1_100;
    let cases = ["cuu", "uuu"].map(|state| case(state, "check ok.vtx", 0, Error::Nothing));
    let filled = [
        ("poll(", "1"),
        (OPEN, "-1"),
        (IS_0_A_PATH, "-1"),
        (PLACEHOLDER, "0"),
    ];
    let ends = [&filled[..], &[("poll(", "0")]];

    let interrupted = every("poll", "EINTR").at("1..1100");
    for (log, end) in logs_of(Where::Absent, &[interrupted], &cases)
        .iter()
        .zip(ends)
    {
        require_calls(
            log,
            TIMES + 1,
            &[&vec![("poll(", "-1"); TIMES][..], end].concat(),
        );
        assert_eq!(calls_of(log, "poll").len(), TIMES + 2);
    }
}

/// Rows B4 and B5 in one start: what was opened stays, and a later number
/// is a `dup` of `/dev/null` and never of a placeholder.
#[test]
fn after_a_failed_poll_one_descriptor_may_get_dev_null_and_another_the_placeholder() {
    let [first, second, third] = IS_IT_CLOSED;
    let failed = every("poll", "EINVAL");
    let open = every("openat", "EMFILE");
    let dup = every("dup", "EMFILE");

    // The second of two: 0 is `/dev/null` and 1 the placeholder.
    let cases = [
        case("ccu", "check /dev/stdin", 1, Error::First(EMPTY_SOURCE)),
        case("ccu", "--help", 2, Error::First(USAGE_REFUSED)),
    ];
    logs_of(Where::InPlace, &[failed, dup, open.at("2")], &cases);

    // The second of three, and the third is made from the first.
    let log = log_of(
        Where::InPlace,
        &[failed, dup.at("1"), open.at("2")],
        case("ccc", "check /dev/stdin", 1, Error::Nothing),
    );
    let asked = [
        ("poll(", "-1"),
        (first, "-1"),
        (second, "-1"),
        (third, "-1"),
    ];
    let filled = [
        (OPEN, "0"),
        ("dup(0)", "-1"),
        (OPEN, "-1"),
        (PLACEHOLDER, "1"),
        ("dup(0)", "2"),
    ];
    require_calls(&log, 1, &[&asked[..], &filled].concat());

    // The first of two: there is no `/dev/null` yet to make the next from.
    let cases = [
        case("ccu", "check /dev/stdin", 2, Error::First(SOURCE_REFUSED)),
        case("ccu", "--help", 0, Error::Nothing),
    ];
    let asked = [("poll(", "-1"), (first, "-1"), (second, "-1"), (third, "0")];
    let filled = [(OPEN, "-1"), (PLACEHOLDER, "0"), (OPEN, "1")];
    for log in logs_of(Where::InPlace, &[failed, open.at("1")], &cases) {
        require_calls(&log, 1, &[&asked[..], &filled].concat());
    }
}

/// Row B4 where a `dup` fails: another open in its place, of which the next
/// `dup` is made, and what was opened before stays open.
#[test]
fn after_a_failed_poll_a_refused_dup_gives_another_open_and_closes_nothing() {
    let [first, second, third] = IS_IT_CLOSED;
    let asked = [
        ("poll(", "-1"),
        (first, "-1"),
        (second, "-1"),
        (third, "-1"),
    ];
    let until_the_second = [(OPEN, "0"), ("dup(0)", "-1"), (OPEN, "1")];
    let ends: [(&str, &[(&str, &str)]); 2] = [
        ("1+", &[("dup(1)", "-1"), (OPEN, "2")]),
        ("1", &[("dup(1)", "2")]),
    ];
    for (when, third_filled) in ends {
        let log = log_of(
            Where::InPlace,
            &[every("poll", "EINVAL"), every("dup", "EMFILE").at(when)],
            case("ccc", "check ok.vtx", 0, Error::Nothing),
        );
        let expected = [&asked[..], &until_the_second, third_filled].concat();
        require_calls(&log, 1, &expected);
    }
}

/// Row B6 where the placeholder lands on another number, lower or higher than
/// the one that is wanted. It takes one false answer of `fcntl`: that the
/// closed 0 is open, or that the open 0 is closed. The answer for descriptor 2
/// is true, so the line is written.
#[test]
fn after_a_failed_poll_a_placeholder_on_another_number_ends_the_command_with_its_line() {
    let ends = [
        (answers("fcntl", 0), "ccu", 1),
        (every("fcntl", "EBADF"), "uuu", 0),
    ];
    for (false_answer, state, fd) in ends {
        let line = cannot_start(fd, LANDED);
        logs_of(
            Where::Absent,
            &[every("poll", "EINVAL"), false_answer.at("1")],
            &[case(state, "check ok.vtx", 2, Error::Only(line))],
        );
    }
}

/// Row E, and not new. A descriptor that `poll` reported and that answers
/// with its flags is not closed and gets nothing. It takes a false answer;
/// the status is the runtime's abort, and no requirement.
#[test]
fn a_descriptor_that_answers_with_its_flags_is_left_to_the_runtime() {
    let log = log_of(
        Where::Absent,
        &[answers("fcntl", 2)],
        case("cuu", "check ok.vtx", 134, Error::Nothing),
    );
    require_calls(
        &log,
        1,
        &[("poll(", "1"), (OPEN, "-1"), (IS_0_A_PATH, "0x2")],
    );

    // Nor does another one that was reported, and is closed.
    let log = log_of(
        Where::Absent,
        &[answers("fcntl", 2).at("2")],
        case("ccu", "check ok.vtx", 134, Error::Nothing),
    );
    require_calls(
        &log,
        1,
        &[
            ("poll(", "2"),
            (OPEN, "-1"),
            (IS_0_A_PATH, "-1"),
            ("fcntl(1, F_GETFL", "0x2"),
        ],
    );
}

/// `fcntl` calls each descriptor closed that is open, and there is no
/// `/dev/null`: the placeholder lands on another number. Descriptor 2 counts
/// as closed, so the start writes nothing. A release build ends with 2. In a
/// debug build the standard library looks at a descriptor before it closes
/// it, meets the same false answer and aborts with a line of its own. The
/// test does not know which build it was given, and lets both pass.
#[test]
fn where_fcntl_calls_open_descriptors_closed_and_there_is_no_dev_null_the_start_writes_nothing() {
    let cases = [
        case("uuu", "check ok.vtx", 2, Error::Nothing),
        case("uuu", "check bad.vtx", 2, Error::Nothing),
    ];
    let faults = [every("poll", "EINVAL"), every("fcntl", "EBADF")];
    let (printed, logs) = run(Where::Absent, &faults, &cases);
    for (fields, log) in printed.iter().zip(&logs) {
        let [_, _, status, out, _, lines, first, ..] = fields.as_slice() else {
            panic!("{fields:?}");
        };
        let writes = calls_of(log, "write").len();
        let silent = match status.as_str() {
            "2" => writes == 0,
            "134" => writes == 0 || (lines == "1" && first == CLOSED_ALREADY),
            _ => false,
        };
        assert!(silent && out == "0", "{fields:?}\n{log}");
        assert_eq!(calls_of(log, "epoll_create1").len(), 1, "{log}");
    }
}

/// Row G′: a filter that kills the placeholder's call ends the command by
/// SIGSYS, 159, where the runtime's abort ended it before. The start cannot
/// know that before it asks. Where `poll` and `fcntl` both answer (from row
/// F) it was so before VTX-049.
#[test]
fn a_filter_that_kills_the_placeholders_call_ends_the_command_by_its_signal() {
    let killed = |state| [case(state, "check ok.vtx", 159, Error::Nothing)];
    let no_placeholder = kills("epoll_create1");
    for state in ["puu", "cuu"] {
        let faults = [every("fcntl", "EPERM"), no_placeholder];
        logs_of(Where::Absent, &faults, &killed(state));
    }
    let faults = [every("poll", "EINVAL"), no_placeholder];
    logs_of(Where::Absent, &faults, &killed("cuu"));
    for state in ["puu", "cuu"] {
        logs_of(Where::Absent, &[no_placeholder], &killed(state));
    }
}

/// Requires that the start made the calls that `expected` begins with and no
/// other: the last one ended the command.
fn require_last_call(log: &str, expected: &[&str]) {
    let made = calls_until_poll(log, 1);
    let holds = made.len() == expected.len()
        && made
            .iter()
            .zip(expected)
            .all(|((call, _), expected)| call.starts_with(expected));
    assert!(holds, "made {made:#?}, expected {expected:#?} in\n{log}");
}

/// Row G′ out of row E1: with `fcntl` refused the start closes what `poll`
/// reported, whether it is open or not, and a filter that kills `close` ends
/// the command there. Before VTX-049 no `close` was made and the runtime
/// aborted.
#[test]
fn where_fcntl_is_refused_a_filter_that_kills_close_ends_the_command_by_its_signal() {
    let faults = [every("fcntl", "EPERM"), kills("close")];
    let cases = ["puu", "cuu"].map(|state| case(state, "check ok.vtx", 159, Error::Nothing));
    for log in logs_of(Where::Absent, &faults, &cases) {
        require_last_call(&log, &["poll(", OPEN, IS_0_A_PATH, "close(0)"]);
    }
}

/// Row E′, and not new: `poll` answers, `/dev/null` does not open, and the
/// first question about what `poll` reported ends the command.
#[test]
fn where_dev_null_does_not_open_a_filter_that_kills_fcntl_ends_the_command_by_its_signal() {
    let cases = ["cuu", "puu"].map(|state| case(state, "check ok.vtx", 159, Error::Nothing));
    for log in logs_of(Where::Absent, &[kills("fcntl")], &cases) {
        require_last_call(&log, &["poll(", OPEN, IS_0_A_PATH]);
    }
}

/// Row B7, and not new: the runtime asks `fcntl` there too.
#[test]
fn where_poll_fails_a_filter_that_kills_fcntl_ends_the_command_by_its_signal() {
    let faults = [every("poll", "EINVAL"), kills("fcntl")];
    let cases = ["uuu", "cuu"].map(|state| case(state, "check ok.vtx", 159, Error::Nothing));
    for log in logs_of(Where::Absent, &faults, &cases) {
        assert_eq!(calls_of(&log, "fcntl").len(), 1, "{log}");
    }
}

/// Issue #96. What a short `write` leaves goes out in another one, an
/// interrupted one is made again, and one that fails is the last.
#[test]
fn the_line_is_written_again_only_from_where_a_write_stopped() {
    let line = cannot_start(0, TOO_MANY);
    let refused = every("epoll_create1", "EMFILE");
    let end = |error| case("cuu", "check ok.vtx", 2, error);
    let results = |fault: Fault, case: Case| {
        let log = log_of(Where::Absent, &[refused, fault], case);
        let results: Vec<String> = calls_until_poll(&log, 1)
            .into_iter()
            .filter(|(call, _)| call.starts_with("write("))
            .map(|(_, result)| result.to_owned())
            .collect();
        results
    };

    // `strace` says that ten bytes were written and writes none.
    let rest = Error::Only(line[10..].to_owned());
    let short = results(answers("write", 10).at("1"), end(rest));
    assert_eq!(short, ["10".to_owned(), (line.len() - 9).to_string()]);

    let interrupted = results(
        every("write", "EINTR").at("1"),
        end(Error::Only(line.clone())),
    );
    assert_eq!(interrupted, ["-1".to_owned(), (line.len() + 1).to_string()]);

    let failed = results(every("write", "EIO"), end(Error::Nothing));
    assert_eq!(failed, ["-1"]);
}

/// The line has room for the longest error text that the C library has, and
/// still goes out in one `write`.
#[test]
fn the_line_with_the_longest_error_text_goes_out_whole_in_one_write() {
    let longest = "Invalid or incomplete multibyte or wide character (os error 84)";
    let line = cannot_start(0, longest);
    let length = (line.len() + 1).to_string();
    let log = log_of(
        Where::Absent,
        &[every("poll", "EINVAL"), every("epoll_create1", "EILSEQ")],
        case("cuu", "check ok.vtx", 2, Error::Only(line)),
    );
    let writes: Vec<(&str, &str)> = calls_until_poll(&log, 1)
        .into_iter()
        .filter(|(call, _)| call.starts_with("write("))
        .collect();
    assert!(
        matches!(writes[..], [(_, result)] if result == length),
        "{writes:#?}"
    );
}

/// Step 6 after a failed `poll` and after a refused `fcntl`: a line that
/// cannot be written, to a pipe that nobody reads or past the limit on a
/// file's size, ends the command with 2 and by no signal.
#[test]
fn a_line_that_cannot_be_written_ends_the_command_with_2_and_by_no_signal() {
    let cases = [
        case("cux", "check ok.vtx", 2, Error::Nothing),
        Case {
            pre: "ulimit -f 0;",
            ..case("cuu", "check ok.vtx", 2, Error::Nothing)
        },
    ];
    for fault in [every("poll", "EINVAL"), every("fcntl", "EPERM")] {
        let faults = [fault, every("epoll_create1", "EMFILE")];
        for log in logs_of(Where::Absent, &faults, &cases) {
            assert_eq!(calls_of(&log, "write").len(), 1, "{log}");
        }
    }
}

/// Row G′ at a limit of one open file, where `poll` fails by itself.
#[test]
fn at_a_limit_of_one_open_file_a_filter_that_kills_the_placeholder_ends_the_command() {
    let killed = Case {
        inner: "sh -c \"$AT_ONE\"",
        outer: "strace -qq -o st -e trace=execve,epoll_create1 \
                -e inject=epoll_create1:signal=SIGSYS"
            .to_owned(),
        ..case("ccu", "check ok.vtx", 159, Error::Nothing)
    };
    let environment = format!(
        "{NEEDS_STRACE}{WITHOUT_DEV_NULL}AT_ONE='ulimit -n 1; exec \"$0\" \"$@\"'\n\
         export AT_ONE\nprintf 'namespace\\tready\\n'\n"
    );
    start_cases::check(&environment, "namespace\tready", &[killed]);
}
