//! A start in secure-execution mode with descriptor 0, 1 or 2 closed (issue
//! #78; ADR-0015, "Validation"; ADR-0017).
//!
//! In that mode the C library, before any code of the program, opens a file
//! of its own on each of the three that is closed, `/dev/full` on 0 and
//! `/dev/null` on 1 and 2, and ends the process by SIGSEGV, status 139 from
//! a shell, where it cannot. The entry point of the statically linked command
//! fills them first, with `/dev/null` or a placeholder, so that the command
//! runs and gives a status of section 6.3.
//!
//! The mode is made without root: a copy of the command on a `tmpfs` of a
//! user and mount namespace, `unshare -r -m`, is given a file capability,
//! and started from a user namespace inside it as a user who is not root
//! there. It gains the capability at `execve`, so the kernel sets
//! `AT_SECURE`. No file is set-user-ID or set-group-ID.
//!
//! Three starts are run:
//!
//! - `ordinary`: the command Cargo builds, in secure-execution mode. It has
//!   no entry of its own, so the C library ends it: these cases show that the
//!   start is in that mode and reaches issue #78. They are the control, in
//!   every run;
//! - `plain`: the same file without the capability, for what tells the mode
//!   from an ordinary start;
//! - `given`: the command `VERTEX_COMMAND` names, in secure-execution mode,
//!   which must have the entry. `orchestration/release-build.sh --test` gives
//!   it. A plain `cargo test` has none, and the test says so on standard
//!   error.
//!
//! Where the entry can put nothing on a closed descriptor, as at a limit on
//! open files, it ends the command itself, with status 2 and one line. The
//! `ordinary` starts end by SIGSEGV there too. The `plain` ones are ended by
//! the loader, which finds no descriptor for a library: by status 127, or by
//! the signal of its own message, which shows that a write there raises one.
//!
//! The statuses were written from the records before the entry was in the
//! sources. They are the command's choice among what W2 allows (section
//! 6.3), not a requirement of the specification, and a conformance test does
//! not copy them.
//!
//! Where the start cannot be made, because a namespace, a mount or `setcap`
//! is refused or missing, the test fails with that in its message: it does
//! not pass and does not skip.

mod common;

use common::{
    INVALID_TOKEN, RETURNS_7, Scratch, USAGE_BUILD, USAGE_CHECK, forking, given_command,
    ordinary_command, wait_at_most,
};
use std::fs::{self, File};
use std::io::Write;
use std::process::{Command, Stdio};
use std::time::Duration;

/// What the shell in the namespace runs first. `$1` is the directory of the
/// cases, `$2` the command Cargo builds and `$3` the one given, or nothing.
/// `run START ENVIRONMENT STATE LAST SECONDS ARGUMENT...` runs one case in a
/// directory of its own and prints one line. The innermost shell closes the
/// descriptors, does what `LAST` says and replaces itself with the command,
/// so that no program in between puts anything on them. `stat` and not `wc`
/// gives the size: the `wc` of uutils opens `/dev/null`, which waits where
/// that is a FIFO.
///
/// `flags ENVIRONMENT STATE` prints the flags of descriptors 0, 1 and 2 of
/// the given command, as the kernel tells them, once its start is over. The
/// source is a FIFO: opening it for writing returns when the command has
/// opened it for reading, and the command then waits for what is written. It
/// is written only after the flags are read, so the reading races with
/// nothing. A pipeline runs the two side by side, since a shell's `&` opens
/// `/dev/null`.
const PROLOGUE: &str = r#"set -u
PATH=/usr/sbin:/usr/bin:/sbin:/bin
export PATH
refused() {
    echo "$1" >&2
    exit 4
}
cd "$1" || exit 3
mkdir commands dev || exit 3
mount -t tmpfs -o exec,suid,mode=755 none commands || refused 'the mount of a tmpfs for the commands was refused'
cp "$2" commands/plain && cp "$2" commands/ordinary || exit 3
command -v setcap >&2 || refused 'there is no setcap, which gives a file a capability (on Ubuntu, the package libcap2-bin)'
setcap cap_net_bind_service+ep commands/ordinary || refused 'setcap was refused'
if [ -n "$3" ]; then
    cp "$3" commands/given || exit 3
    setcap cap_net_bind_service+ep commands/given || refused 'setcap was refused'
fi
: > dev/null && mount --bind /dev/null dev/null || refused 'the bind mount of the null device was refused'
root=$PWD
n=0
empty_dev() {
    mount -t tmpfs -o mode=755 none /dev || refused 'the mount of a tmpfs on /dev was refused'
    ln -s /proc/self/fd /dev/fd && ln -s /proc/self/fd/0 /dev/stdin && ln -s /proc/self/fd/1 /dev/stdout && ln -s /proc/self/fd/2 /dev/stderr || exit 3
    if [ -e /dev/null ] || [ -e /dev/full ]; then refused '/dev is not empty'; fi
}
prepare() {
    n=$((n + 1))
    dir=$root/case$n
    mkdir "$dir" && cp ok.vtx bad.vtx "$dir" && : > "$dir/o" && : > "$dir/e" || exit 3
    set_up="exec 0<ok.vtx 1>o 2>e;"
    i=0
    for s in $(printf '%s' "$1" | sed 's/./& /g'); do
        if [ "$s" = c ]; then set_up="$set_up exec $i<&-;"; fi
        i=$((i + 1))
    done
}
flags() {
    environment=$1 state=$2
    prepare "$state"
    mkfifo "$dir/source" || exit 3
    (cd "$dir" && {
        timeout 5 unshare --user --map-user=1000 --map-group=1000 sh -c "echo \$\$ >pid; $set_up exec \"\$0\" check source" "$root/commands/given"
        echo $? >status
    } | timeout 5 sh -c 'exec 3>source && read -r pid <pid && for i in 0 1 2; do awk "/^flags:/ { print \$2 }" "/proc/$pid/fdinfo/$i"; done && cat ok.vtx >&3' >flags)
    printf 'flags\t%s\t%s\t%s\t%s\n' "$environment" "$state" "$(cat "$dir/status")" "$(tr '\n' ' ' <"$dir/flags")"
}
run() {
    start=$1 environment=$2 state=$3 last=$4 seconds=$5
    shift 5
    prepare "$state"
    (cd "$dir" && exec timeout "$seconds" unshare --user --map-user=1000 --map-group=1000 sh -c "$set_up $last exec \"\$0\" \"\$@\"" "$root/commands/$start" "$@")
    status=$?
    out=$(stat -c %s "$dir/o")
    size=$(stat -c %s "$dir/e")
    err=$(head -n 1 "$dir/e")
    made=$(cd "$dir" && ls -A | grep -v -x -e ok.vtx -e bad.vtx -e o -e e | tr '\n' ' ')
    printf 'case\t%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s\n' "$start" "$environment" "$state" "$last" "$*" "$status" "$out" "$size" "$err" "$made"
}
printf 'namespace\tmade\n'
"#;

/// What makes each environment. `absent`: `/dev` holds nothing but the links
/// a system has. `null`: the null device too, and no `/dev/full`, so that
/// the C library cannot fill descriptor 0. `fifo`: a FIFO at `/dev/null`,
/// whose other end nothing opens. `link`: a link there, to `bad.vtx`.
const ENVIRONMENTS: [(&str, &str); 4] = [
    ("absent", "empty_dev\n"),
    (
        "null",
        "empty_dev\n: > /dev/null && mount --bind \"$root/dev/null\" /dev/null || refused 'the null device was refused'\n",
    ),
    (
        "fifo",
        "empty_dev\nmkfifo -m 666 /dev/null || refused 'mkfifo was refused'\n",
    ),
    (
        "link",
        "empty_dev\nln -s \"$root/bad.vtx\" /dev/null || exit 3\n",
    ),
];

/// The states of descriptors 0, 1 and 2, a letter each: `u` usable (0
/// `ok.vtx` for reading, 1 and 2 the empty files `o` and `e`), `c` closed.
const STATES: [&str; 8] = ["uuu", "cuu", "ucu", "uuc", "ccu", "cuc", "ucc", "ccc"];

/// The command lines, one for each phase a start can reach.
const COMMAND_LINES: [&str; 5] = [
    "check ok.vtx",
    "check bad.vtx",
    "build ok.vtx -o out",
    "--help",
    "check /dev/stdin",
];

/// What a shell reports of a process that SIGSEGV ended.
const SIGSEGV: i32 = 139;
/// The same of SIGPIPE and SIGXFSZ, which a write to standard error raises.
const SIGPIPE: i32 = 141;
const SIGXFSZ: i32 = 153;
/// The loader's status where it cannot open a shared library.
const LOADER: i32 = 127;
/// What `timeout` gives when the time ran out.
const TIMED_OUT: i32 = 124;

/// The seconds a case may take. A start that waits is ended then.
const SECONDS: u32 = 5;
/// The same where the case must wait.
const SECONDS_OF_A_WAIT: u32 = 2;

/// The entry's line where it can put nothing on descriptor 0 or 1. It has
/// one for 2 too, which is closed then, so that nobody ever reads it.
const CANNOT_START: [&str; 2] = [
    "vertex: cannot start: descriptor 0 is closed, and neither /dev/null nor a placeholder can be put on it",
    "vertex: cannot start: descriptor 1 is closed, and neither /dev/null nor a placeholder can be put on it",
];
/// The words of the loader's line, which holds the path and the library too.
const NO_LIBRARY: Error = Error::Holds("error while loading shared libraries");

/// The starts at which the entry can fill nothing: the state, what the shell
/// does last, the entry's standard error, and the status and standard error
/// of a `plain` start. The limit is on the numbers of descriptors, so
/// that `N` stands for "none from N on". In the last two, standard error is
/// a pipe whose reader is gone, and a file that may not grow.
const ENDS: [(&str, &str, Error, i32, Error); 5] = [
    (
        "cuu",
        "ulimit -n 0;",
        Error::Line(CANNOT_START[0]),
        LOADER,
        NO_LIBRARY,
    ),
    (
        "ucu",
        "ulimit -n 1;",
        Error::Line(CANNOT_START[1]),
        LOADER,
        NO_LIBRARY,
    ),
    (
        "uuc",
        "ulimit -n 2;",
        Error::Nothing,
        LOADER,
        Error::Nothing,
    ),
    (
        "ucu",
        "mkfifo p; exec 3<>p 2>p; exec 3<&-; rm p; ulimit -n 1;",
        Error::Nothing,
        SIGPIPE,
        Error::Nothing,
    ),
    (
        "ucu",
        "ulimit -f 0; ulimit -n 1;",
        Error::Nothing,
        SIGXFSZ,
        Error::Nothing,
    ),
];

/// One start of one command line. `last` is what the shell does last before
/// it: nothing, or one of [`ENDS`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Case {
    start: &'static str,
    environment: &'static str,
    state: &'static str,
    last: &'static str,
    arguments: &'static str,
}

/// What standard error must hold.
#[derive(Debug, Clone, Copy)]
enum Error {
    Nothing,
    /// This one line and nothing else.
    Line(&'static str),
    /// A first line that begins with this, or holds it.
    Begins(&'static str),
    Holds(&'static str),
}

impl Error {
    /// Whether it is what `size` bytes with this first line are.
    fn takes(self, size: &str, first: &str) -> bool {
        match self {
            Self::Nothing => size == "0",
            Self::Line(line) => first == line && size == (line.len() + 1).to_string(),
            Self::Begins(words) => first.starts_with(words),
            Self::Holds(words) => first.contains(words),
        }
    }
}

/// What a case must give: its status, the bytes on standard output, standard
/// error, and the files it made, each followed by a space.
#[derive(Debug)]
struct Expected {
    status: i32,
    stdout: usize,
    error: Error,
    made: &'static str,
}

impl Case {
    fn closed(self, descriptor: usize) -> bool {
        self.state.as_bytes()[descriptor] == b'c'
    }

    /// The status of a start that ends, or waits, in the C library.
    fn before_the_command(self) -> Option<i32> {
        if self.start != "ordinary" {
            return None;
        }
        match self.environment {
            "absent" | "link" if self.state.contains('c') => Some(SIGSEGV),
            "null" | "fifo" if self.closed(0) => Some(SIGSEGV),
            "fifo" if self.state.contains('c') => Some(TIMED_OUT),
            _ => None,
        }
    }

    /// What the command itself gives, and the words of its first line of
    /// standard error.
    fn of_the_command(self) -> (i32, &'static str) {
        match self.arguments {
            "check ok.vtx" | "build ok.vtx -o out" => (0, ""),
            "check bad.vtx" => (1, "bad.vtx:2:14: error["),
            // Outside the mode the runtime opens `/dev/null` for reading and
            // writing, and takes the usage. In it the entry and the C
            // library both open it for reading: the usage cannot be written.
            "--help" if !self.closed(1) || self.start == "plain" => (0, ""),
            "--help" if self.environment != "null" && self.environment != "fifo" => (
                2,
                "vertex: cannot write the usage: Invalid argument (os error 22)",
            ),
            "--help" => (
                2,
                "vertex: cannot write the usage: Bad file descriptor (os error 9)",
            ),
            "check /dev/stdin" if !self.closed(0) => (0, ""),
            // The null device is an empty source.
            "check /dev/stdin" if self.environment == "null" => {
                (1, "/dev/stdin:1:1: error[missing-main]")
            }
            "check /dev/stdin" => (
                2,
                "vertex: /dev/stdin: cannot read the source: Permission denied (os error 13)",
            ),
            other => panic!("no expectation for {other:?}"),
        }
    }

    fn expected(self) -> Expected {
        let nothing_but = |status, error| Expected {
            status,
            stdout: 0,
            error,
            made: "",
        };
        if let Some((_, _, line, status, loaders)) = ENDS
            .into_iter()
            .find(|end| (end.0, end.1) == (self.state, self.last))
        {
            return match self.start {
                "plain" => nothing_but(status, loaders),
                "ordinary" => nothing_but(SIGSEGV, Error::Nothing),
                _ => nothing_but(2, line),
            };
        }
        if let Some(status) = self.before_the_command() {
            return nothing_but(status, Error::Nothing);
        }
        let (status, error) = self.of_the_command();
        let usage = format!("usage: {USAGE_BUILD}\n       {USAGE_CHECK}\n");
        let help = self.arguments == "--help" && !self.closed(1);
        Expected {
            status,
            stdout: if help { usage.len() } else { 0 },
            error: if self.closed(2) || error.is_empty() {
                Error::Nothing
            } else {
                Error::Begins(error)
            },
            made: if self.arguments.starts_with("build") {
                "out "
            } else {
                ""
            },
        }
    }

    /// The line of the script that runs this case.
    fn line(self) -> String {
        let seconds = if self.expected().status == TIMED_OUT {
            SECONDS_OF_A_WAIT
        } else {
            SECONDS
        };
        format!(
            "run {} {} {} '{}' {seconds} {}\n",
            self.start, self.environment, self.state, self.last, self.arguments
        )
    }

    /// How the printed `fields` differ from what this case must give, if
    /// they do.
    fn difference(self, fields: &[&str]) -> Option<String> {
        let want = self.expected();
        let holds = match fields {
            [
                start,
                environment,
                state,
                last,
                arguments,
                status,
                stdout,
                size,
                error,
                made,
            ] => {
                (*start, *environment, *state) == (self.start, self.environment, self.state)
                    && (*last, *arguments) == (self.last, self.arguments)
                    && *status == want.status.to_string()
                    && *stdout == want.stdout.to_string()
                    && want.error.takes(size, error)
                    && *made == want.made
            }
            _ => false,
        };
        (!holds).then(|| format!("{self:?}: found {fields:?}, expected {want:?}"))
    }
}

/// How many of the cases start the given command.
fn given_among(cases: &[Case]) -> usize {
    cases.iter().filter(|case| case.start == "given").count()
}

/// Every case of `start` in `environment` whose state `wanted` takes.
fn cases_of(
    start: &'static str,
    environment: &'static str,
    wanted: impl Fn(&str, &str) -> bool,
) -> Vec<Case> {
    STATES
        .into_iter()
        .flat_map(|state| COMMAND_LINES.map(|arguments| (state, arguments)))
        .filter(|(state, arguments)| wanted(state, arguments))
        .map(|(state, arguments)| Case {
            start,
            environment,
            state,
            last: "",
            arguments,
        })
        .collect()
}

/// Runs the cases, which must be in the order of [`ENVIRONMENTS`], and
/// requires of each what it must give.
fn run(cases: &[Case]) {
    let lines: Vec<(&str, String)> = cases
        .iter()
        .map(|case| (case.environment, case.line()))
        .collect();

    let out = in_a_namespace(&lines);

    let printed: Vec<Vec<&str>> = out
        .lines()
        .filter_map(|line| line.strip_prefix("case\t"))
        .map(|line| line.split('\t').collect())
        .collect();
    assert_eq!(printed.len(), cases.len(), "{out}");
    let differences: Vec<String> = cases
        .iter()
        .zip(&printed)
        .filter_map(|(case, fields)| case.difference(fields))
        .collect();
    assert!(
        differences.is_empty(),
        "{} of {} cases differ:\n{}",
        differences.len(),
        cases.len(),
        differences.join("\n")
    );
}

/// Runs these lines after [`PROLOGUE`], each in its environment, in
/// `unshare -r -m`, and gives the standard output.
fn in_a_namespace(lines: &[(&str, String)]) -> String {
    let scratch = Scratch::new();
    scratch.directory("cases");
    scratch.write("cases/ok.vtx", RETURNS_7);
    scratch.write("cases/bad.vtx", INVALID_TOKEN);
    let mut script = PROLOGUE.to_owned();
    for (environment, made_by) in ENVIRONMENTS {
        let here: Vec<&str> = lines
            .iter()
            .filter(|(wanted, _)| *wanted == environment)
            .map(|(_, line)| line.as_str())
            .collect();
        if !here.is_empty() {
            script.push_str(made_by);
            script.push_str(&here.concat());
        }
    }
    let out = File::create(scratch.join("namespace.out")).expect("a file for its output");
    let err = File::create(scratch.join("namespace.err")).expect("a file for its errors");
    let given = given_command().map_or_else(String::new, |path| {
        path.to_str().expect("a path in UTF-8").to_owned()
    });
    let started = forking(|| {
        Command::new("unshare")
            .args(["-r", "-m", "/bin/sh", "-c", &script, "sh"])
            .arg(scratch.join("cases"))
            .arg(ordinary_command())
            .arg(given)
            .stdin(Stdio::null())
            .stdout(Stdio::from(out))
            .stderr(Stdio::from(err))
            .spawn()
    });
    let mut child = started.unwrap_or_else(|error| panic!("unshare could not be started: {error}"));
    let status = wait_at_most(&mut child, Duration::from_secs(300), "unshare -r -m");
    let read = |name: &str| fs::read_to_string(scratch.join(name)).expect("written by the shell");
    let (out, err) = (read("namespace.out"), read("namespace.err"));
    assert!(
        out.lines().any(|line| line == "namespace\tmade"),
        "no start in secure-execution mode could be made: unshare -r -m and the shell in it \
         exited with {status:?}; standard error:\n{err}\nstandard output:\n{out}"
    );
    assert_eq!(status, Some(0), "standard error:\n{err}");
    out
}

/// Says on standard error, past the harness's capture, what was run, and
/// requires that `wanted` starts were of the given command, if one is given:
/// cases that are not made would pass and show nothing.
fn say(what: &str, given: usize, wanted: usize) {
    assert_eq!(given, given_command().map_or(0, |_| wanted));
    let of_the_given = match given_command() {
        Some(path) => format!("{given} of {}", path.display()),
        None => "none of the statically linked command, since VERTEX_COMMAND names none".to_owned(),
    };
    let _ = writeln!(
        std::io::stderr(),
        "secure_execution: {what}; {of_the_given}"
    );
}

/// The cases of the given command, if one is given.
fn given_cases(
    environments: &[&'static str],
    wanted: impl Fn(&str, &str) -> bool + Copy,
) -> Vec<Case> {
    let environments = given_command().map_or(&[][..], |_| environments);
    environments
        .iter()
        .flat_map(|environment| cases_of("given", environment, wanted))
        .collect()
}

#[test]
fn a_start_in_secure_execution_mode_gives_a_status_with_a_descriptor_closed() {
    let mut cases = Vec::new();
    for environment in ["absent", "null"] {
        cases.extend(cases_of("ordinary", environment, |_, _| true));
        cases.extend(given_cases(&[environment], |_, _| true));
    }
    cases.extend(cases_of("plain", "null", |state, arguments| {
        state.as_bytes()[1] == b'c' && arguments == "--help"
    }));
    let ended = cases
        .iter()
        .filter(|case| case.expected().status == SIGSEGV)
        .count();
    assert_eq!(
        ended, 55,
        "seven states without /dev/null, and four with it"
    );

    run(&cases);

    say(
        &format!("SIGSEGV ended {ended} starts of the ordinary command, as it must"),
        given_among(&cases),
        80,
    );
}

#[test]
fn a_fifo_at_dev_null_does_not_make_a_start_in_secure_execution_mode_wait() {
    let mut cases = cases_of("ordinary", "fifo", |state, arguments| {
        state == "ucu" && arguments == "check ok.vtx"
    });
    cases.extend(given_cases(&["fifo"], |state, arguments| {
        state.contains('c') && ["check ok.vtx", "--help"].contains(&arguments)
    }));

    run(&cases);

    say(
        "the ordinary command waited in its start, as it must",
        given_among(&cases),
        14,
    );
}

#[test]
fn a_start_that_can_put_nothing_on_a_closed_descriptor_ends_with_status_2_and_its_line() {
    let starts = ["plain", "ordinary", "given"];
    let cases: Vec<Case> = starts[..2 + usize::from(given_command().is_some())]
        .iter()
        .flat_map(|start| {
            ENDS.map(|(state, last, ..)| Case {
                start,
                environment: "null",
                state,
                last,
                arguments: "check ok.vtx",
            })
        })
        .collect();

    run(&cases);

    say(
        "SIGSEGV ended 5 starts of the ordinary command, and the loader 5 outside the mode, \
         as they must",
        given_among(&cases),
        5,
    );
}

#[test]
fn a_link_at_dev_null_is_not_followed() {
    // Followed, it would put `bad.vtx` on the descriptor: the source is
    // then what it holds, and the usage meets a file open for reading.
    let wanted = |state: &str, arguments: &str| {
        [("cuu", "check /dev/stdin"), ("ucu", "--help")].contains(&(state, arguments))
    };
    let mut cases = cases_of("ordinary", "link", wanted);
    cases.extend(given_cases(&["link"], wanted));

    run(&cases);

    say(
        "SIGSEGV ended 2 starts of the ordinary command, as it must",
        given_among(&cases),
        2,
    );
}

#[test]
fn what_the_entry_puts_on_a_closed_descriptor_has_the_flags_of_the_record() {
    // The null device, or a FIFO: write-only on 0 and read-only on 1 and 2,
    // opened with O_NOFOLLOW, which the kernel keeps, and O_NONBLOCK, which
    // the entry clears. A placeholder: read-write and close-on-exec. The
    // first row is of what the shell opened: it shows that these are read.
    const NONBLOCK: u32 = 0o4_000;
    const NOFOLLOW: u32 = 0o400_000;
    const CLOSE_ON_EXEC: u32 = 0o2_000_000;
    const PLACEHOLDER: u32 = CLOSE_ON_EXEC | 2;
    let rows = [
        ("absent", "ccc", [PLACEHOLDER; 3]),
        ("null", "uuu", [0, 1, 1]),
        ("null", "ccc", [NOFOLLOW | 1, NOFOLLOW, NOFOLLOW]),
        ("fifo", "ccc", [PLACEHOLDER, NOFOLLOW, NOFOLLOW]),
    ];
    let lines: Vec<(&str, String)> = rows
        .iter()
        .filter(|_| given_command().is_some())
        .map(|(environment, state, _)| (*environment, format!("flags {environment} {state}\n")))
        .collect();

    let out = in_a_namespace(&lines);

    let found: Vec<&str> = out
        .lines()
        .filter_map(|line| line.strip_prefix("flags\t"))
        .collect();
    for (line, (environment, state, flags)) in found.iter().zip(rows) {
        let (start, printed) = line.rsplit_once('\t').expect("the flags are last");
        assert_eq!(start, format!("{environment}\t{state}\t0"), "{out}");
        let read: Vec<u32> = printed
            .split_whitespace()
            .map(|octal| u32::from_str_radix(octal, 8).expect("flags in octal"))
            .map(|flags| flags & (3 | NONBLOCK | NOFOLLOW | CLOSE_ON_EXEC))
            .collect();
        assert_eq!(read, flags, "{line}");
    }
    say(
        "the flags of 0, 1 and 2 are read of the given command alone",
        found.len(),
        rows.len(),
    );
}

#[test]
fn a_case_that_gives_anything_else_differs() {
    // The control of every test here: a comparison that takes anything
    // passes, whatever the command does.
    let case = Case {
        start: "given",
        environment: "null",
        state: "ucu",
        last: ENDS[1].1,
        arguments: "check ok.vtx",
    };
    let line = CANNOT_START[1];
    let right = [
        "given",
        "null",
        "ucu",
        ENDS[1].1,
        "check ok.vtx",
        "2",
        "0",
        "103",
        line,
        "",
    ];
    assert_eq!(case.difference(&right), None);
    let wrong = [
        "ordinary", "absent", "uuu", "", "--help", "1", "1", "102", "vertex:", "out ",
    ];
    for (field, other) in wrong.into_iter().enumerate() {
        let mut fields = right;
        fields[field] = other;
        assert!(case.difference(&fields).is_some(), "field {field}: {other}");
    }
    assert!(case.difference(&right[..9]).is_some(), "a field is missing");
    for (error, size, first, taken) in [
        (Error::Nothing, "0", "", true),
        (Error::Nothing, "1", "", false),
        (Error::Begins("bad.vtx:"), "9", "bad.vtx:2", true),
        (Error::Begins("bad.vtx:"), "9", "a bad.vtx:", false),
        (Error::Holds("shared"), "9", "a shared b", true),
        (Error::Holds("shared"), "0", "", false),
    ] {
        assert_eq!(error.takes(size, first), taken, "{error:?}: {first}");
    }
}
