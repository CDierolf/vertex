//! Calls of the command that fail as a test says, by `strace`, in the cases of
//! the start: `start_recovers.rs` has what the command ends in,
//! `start_calls.rs` which calls the start makes, and `start_one_fault.rs` the
//! faults that meet one call and spare the next.

use super::{
    Case, Error, NEEDS_STRACE, SOURCE_REFUSED, USAGE_REFUSED, WITHOUT_DEV_NULL, after_execve,
    outcomes, require_as_expected, scratch,
};
use crate::common;
use std::fs;

/// The calls each log holds: those the start may make, and `execve`, after
/// the last of which the command's calls begin.
pub const LOGGED: &str =
    "strace -qq -o st -e trace=execve,poll,fcntl,openat,dup,close,epoll_create1,write";

/// The same, with every call the command makes.
pub const EVERY_CALL: &str = "strace -qq -o st";

/// The errors of `poll` after which the runtime asks `fcntl` instead.
pub const SOFT: [&str; 3] = ["EINVAL", "ENOMEM", "EAGAIN"];

/// How `strace` shows the start's question about each descriptor after
/// `poll` failed.
pub const IS_IT_CLOSED: [&str; 3] = ["fcntl(0, F_GETFD", "fcntl(1, F_GETFD", "fcntl(2, F_GETFD"];

/// How `strace` shows an open of `/dev/null` as the runtime makes it.
pub const OPEN: &str = "openat(AT_FDCWD, \"/dev/null\", O_RDWR)";
/// The same of the placeholder.
pub const PLACEHOLDER: &str = "epoll_create1(EPOLL_CLOEXEC)";

/// Where a case runs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Where {
    /// `/dev` as the system has it.
    InPlace,
    /// An empty `/dev`, with the usual links and no `/dev/null`.
    Absent,
}

/// What `strace` does with a call.
#[derive(Debug, Clone, Copy)]
pub enum Effect {
    /// It is not made, and gives this error.
    Error(&'static str),
    /// It is not made, and gives this result.
    Returns(u32),
    /// The command gets this signal at it.
    Signal(&'static str),
}

/// One call of the command, or several, that do not do what they are for.
#[derive(Debug, Clone, Copy)]
pub struct Fault {
    /// The call's name.
    pub call: &'static str,
    /// What becomes of it.
    pub effect: Effect,
    /// Which of the command's calls of that name: `2` for the second alone,
    /// `1+` for all, `1..3` for the first three, `1+3` for the first and
    /// every third after it.
    pub when: &'static str,
}

impl Fault {
    /// The same for the calls that `when` names.
    pub const fn at(self, when: &'static str) -> Self {
        Self { when, ..self }
    }
}

/// Every `call` of the command fails with `error`.
pub const fn every(call: &'static str, error: &'static str) -> Fault {
    Fault {
        call,
        effect: Effect::Error(error),
        when: "1+",
    }
}

/// Every `call` of the command gives `result` and is not made.
pub const fn answers(call: &'static str, result: u32) -> Fault {
    Fault {
        call,
        effect: Effect::Returns(result),
        when: "1+",
    }
}

/// Every `call` of the command ends it by SIGSYS, as a filter does that
/// kills.
pub const fn kills(call: &'static str) -> Fault {
    Fault {
        call,
        effect: Effect::Signal("SIGSYS"),
        when: "1+",
    }
}

/// A case whose injected calls the test reads in the log and [`Case`] does
/// not count: how often the start asks is its own choice.
pub fn case(state: &'static str, arguments: &'static str, status: i32, error: Error) -> Case {
    Case {
        counted: false,
        ..Case::plain(state, arguments, status, error)
    }
}

/// `case`, a build that must leave its output.
pub fn builds(state: &'static str) -> Case {
    Case {
        made: "out ",
        ..case(state, "build ok.vtx -o out", 0, Error::Nothing)
    }
}

/// The cases where each descriptor closed or open only as a path holds the
/// placeholder.
pub fn with_placeholders() -> Vec<Case> {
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

/// The logs of `cases`, each case run in `place` with `faults`, each of which
/// must give what it says.
pub fn logs_of(place: Where, faults: &[Fault], cases: &[Case]) -> Vec<String> {
    let (printed, logs) = run(place, faults, cases);
    require_as_expected(cases, &printed);
    logs
}

/// The fields that each of `cases` printed, and its log, run in `place` with
/// `faults`.
pub fn run(place: Where, faults: &[Fault], cases: &[Case]) -> (Vec<Vec<String>>, Vec<String>) {
    run_logging(LOGGED, place, faults, cases)
}

/// [`run`] with the calls that `logged`, [`LOGGED`] or [`EVERY_CALL`], writes
/// to the log.
///
/// The innermost shell makes calls of the same names while it sets the
/// descriptors, and the loader while it opens its libraries, and neither may
/// see the faults. So every case is run once with no fault, to count those
/// calls in its log, and then with each fault beginning after them, at the
/// start's first call. The first run's results are not looked at.
pub fn run_logging(
    logged: &str,
    place: Where,
    faults: &[Fault],
    cases: &[Case],
) -> (Vec<Vec<String>>, Vec<String>) {
    let environment = match place {
        Where::InPlace => format!("{NEEDS_STRACE}printf 'namespace\\tready\\n'\n"),
        Where::Absent => {
            format!("{NEEDS_STRACE}{WITHOUT_DEV_NULL}printf 'namespace\\tready\\n'\n")
        }
    };
    let logged: Vec<Case> = cases
        .iter()
        .map(|case| Case {
            outer: logged.to_owned(),
            ..case.clone()
        })
        .collect();
    let first = scratch();
    let found = outcomes(&first, &environment, "namespace\tready", &logged);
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
    let printed = outcomes(&second, &environment, "namespace\tready", &injected);
    (printed, logs(&second, cases.len()))
}

/// The logs of the `count` cases run in `scratch`.
pub fn logs(scratch: &common::Scratch, count: usize) -> Vec<String> {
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
    let shifted = |number: &str| before + number.parse::<usize>().expect("a number in `when`");
    // After the `+` stands nothing or a step, which is no call's number.
    let when = match (fault.when.split_once('+'), fault.when.split_once("..")) {
        (Some((first, step)), _) => format!("{}+{step}", shifted(first)),
        (None, Some((first, last))) => format!("{}..{}", shifted(first), shifted(last)),
        (None, None) => shifted(fault.when).to_string(),
    };
    let effect = match fault.effect {
        Effect::Error(error) => format!("error={error}"),
        Effect::Returns(result) => format!("retval={result}"),
        Effect::Signal(signal) => format!("signal={signal}"),
    };
    format!("-e inject={}:{effect}:when={when}", fault.call)
}

/// The lines of `log` from the start's first call, its `poll`, on.
pub fn from_the_start(log: &str) -> Vec<&str> {
    let calls = after_execve(log);
    let polled = calls
        .iter()
        .position(|line| line.starts_with("poll("))
        .unwrap_or_else(|| panic!("the start asks poll first:\n{log}"));
    calls[polled..].to_vec()
}

/// The command's calls of `name` in `log`, the innermost shell's left out.
pub fn calls_of<'a>(log: &'a str, name: &str) -> Vec<&'a str> {
    let name = format!("{name}(");
    after_execve(log)
        .into_iter()
        .filter(|line| line.starts_with(&name))
        .collect()
}

/// Requires that `call` failed in the command by the fault, in each log:
/// without that, a case would show nothing about it.
pub fn require_injected(logs: &[String], cases: &[Case], call: &str) {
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

/// The calls in `log` from the start's first `poll` to the next one after
/// `polls` of them, which is the runtime's, or to the end: each without its
/// result, and its result.
pub fn calls_until_poll(log: &str, polls: usize) -> Vec<(&str, &str)> {
    let mut seen = 0;
    from_the_start(log)
        .into_iter()
        .take_while(|line| {
            seen += usize::from(line.starts_with("poll("));
            seen <= polls
        })
        .filter_map(|line| {
            let (call, result) = line.rsplit_once(" = ")?;
            let result = result.split(' ').next().unwrap_or(result);
            Some((call.trim_end(), result))
        })
        .collect()
}

/// Requires that the start made the calls that `expected` begins with, each
/// with its result, and no other.
pub fn require_calls(log: &str, polls: usize, expected: &[(&str, &str)]) {
    let made = calls_until_poll(log, polls);
    let holds = made.len() == expected.len()
        && made
            .iter()
            .zip(expected)
            .all(|(made, expected)| made.0.starts_with(expected.0) && made.1 == expected.1);
    assert!(holds, "made {made:#?}, expected {expected:#?} in\n{log}");
}
