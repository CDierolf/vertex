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
/// `run START ENVIRONMENT STATE SECONDS ARGUMENT...` runs one case in a
/// directory of its own and prints one line. The innermost shell closes the
/// descriptors and replaces itself with the command, so that no program in
/// between puts anything on them. `stat` and not `wc` gives the size: the
/// `wc` of uutils opens `/dev/null`, which waits where that is a FIFO.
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
run() {
    start=$1 environment=$2 state=$3 seconds=$4
    shift 4
    n=$((n + 1))
    dir=$root/case$n
    mkdir "$dir" && cp ok.vtx bad.vtx "$dir" && : > "$dir/o" && : > "$dir/e" || exit 3
    set_up="exec 0<ok.vtx 1>o 2>e;"
    i=0
    for s in $(printf '%s' "$state" | sed 's/./& /g'); do
        if [ "$s" = c ]; then set_up="$set_up exec $i<&-;"; fi
        i=$((i + 1))
    done
    (cd "$dir" && exec timeout "$seconds" unshare --user --map-user=1000 --map-group=1000 sh -c "$set_up exec \"\$0\" \"\$@\"" "$root/commands/$start" "$@")
    status=$?
    out=$(stat -c %s "$dir/o")
    err=$(head -n 1 "$dir/e")
    made=$(cd "$dir" && ls -A | grep -v -x -e ok.vtx -e bad.vtx -e o -e e | tr '\n' ' ')
    printf 'case\t%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s\n' "$start" "$environment" "$state" "$*" "$status" "$out" "$err" "$made"
}
printf 'namespace\tmade\n'
"#;

/// What makes each environment. `absent`: `/dev` holds nothing but the links
/// a system has. `null`: the null device too, and no `/dev/full`, so that
/// the C library cannot fill descriptor 0. `fifo`: a FIFO at `/dev/null`,
/// whose other end nothing opens.
const ENVIRONMENTS: [(&str, &str); 3] = [
    ("absent", "empty_dev\n"),
    (
        "null",
        "empty_dev\n: > /dev/null && mount --bind \"$root/dev/null\" /dev/null || refused 'the null device was refused'\n",
    ),
    (
        "fifo",
        "empty_dev\nmkfifo -m 666 /dev/null || refused 'mkfifo was refused'\n",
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
/// What `timeout` gives when the time ran out.
const TIMED_OUT: i32 = 124;

/// The seconds a case may take. A start that waits is ended then.
const SECONDS: u32 = 5;
/// The same where the case must wait.
const SECONDS_OF_A_WAIT: u32 = 2;

/// One start of one command line.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Case {
    start: &'static str,
    environment: &'static str,
    state: &'static str,
    arguments: &'static str,
}

/// What a case must give: its status, the bytes on standard output, what the
/// first line of standard error holds (nothing at all where this is empty),
/// and the files it made, each followed by a space.
#[derive(Debug)]
struct Expected {
    status: i32,
    stdout: usize,
    error: &'static str,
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
            "absent" if self.state.contains('c') => Some(SIGSEGV),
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
            "--help" if self.environment == "absent" => (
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
        if let Some(status) = self.before_the_command() {
            return Expected {
                status,
                stdout: 0,
                error: "",
                made: "",
            };
        }
        let (status, error) = self.of_the_command();
        let usage = format!("usage: {USAGE_BUILD}\n       {USAGE_CHECK}\n");
        let help = self.arguments == "--help" && !self.closed(1);
        Expected {
            status,
            stdout: if help { usage.len() } else { 0 },
            error: if self.closed(2) { "" } else { error },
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
            "run {} {} {} {seconds} {}\n",
            self.start, self.environment, self.state, self.arguments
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
                arguments,
                status,
                stdout,
                error,
                made,
            ] => {
                (*start, *environment, *state, *arguments)
                    == (self.start, self.environment, self.state, self.arguments)
                    && *status == want.status.to_string()
                    && *stdout == want.stdout.to_string()
                    && error.starts_with(want.error)
                    && error.is_empty() == want.error.is_empty()
                    && *made == want.made
            }
            _ => false,
        };
        (!holds).then(|| format!("{self:?}: found {fields:?}, expected {want:?}"))
    }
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
            arguments,
        })
        .collect()
}

/// Runs the cases, which must be in the order of [`ENVIRONMENTS`], and
/// requires of each what it must give.
fn run(cases: &[Case]) {
    let scratch = Scratch::new();
    scratch.directory("cases");
    scratch.write("cases/ok.vtx", RETURNS_7);
    scratch.write("cases/bad.vtx", INVALID_TOKEN);
    let mut script = PROLOGUE.to_owned();
    for (environment, made_by) in ENVIRONMENTS {
        let here: Vec<&Case> = cases
            .iter()
            .filter(|case| case.environment == environment)
            .collect();
        if !here.is_empty() {
            script.push_str(made_by);
        }
        script.extend(here.into_iter().map(|case| case.line()));
    }

    let (out, err, status) = in_a_namespace(&scratch, &script);

    assert!(
        out.lines().any(|line| line == "namespace\tmade"),
        "no start in secure-execution mode could be made: unshare -r -m and the shell in it \
         exited with {status:?}; standard error:\n{err}\nstandard output:\n{out}"
    );
    assert_eq!(status, Some(0), "standard error:\n{err}");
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

/// Runs `script` in `unshare -r -m` and gives its standard output, standard
/// error and status.
fn in_a_namespace(scratch: &Scratch, script: &str) -> (String, String, Option<i32>) {
    let out = File::create(scratch.join("namespace.out")).expect("a file for its output");
    let err = File::create(scratch.join("namespace.err")).expect("a file for its errors");
    let given = given_command().map_or_else(String::new, |path| {
        path.to_str().expect("a path in UTF-8").to_owned()
    });
    let started = forking(|| {
        Command::new("unshare")
            .args(["-r", "-m", "/bin/sh", "-c", script, "sh"])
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
    (read("namespace.out"), read("namespace.err"), status)
}

/// Says on standard error, past the harness's capture, what was run.
fn say(what: &str, given: usize) {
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

    let given = cases.iter().filter(|case| case.start == "given").count();
    say(
        &format!("SIGSEGV ended {ended} starts of the ordinary command, as it must"),
        given,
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

    let given = cases.iter().filter(|case| case.start == "given").count();
    say(
        "the ordinary command waited in its start, as it must",
        given,
    );
}
