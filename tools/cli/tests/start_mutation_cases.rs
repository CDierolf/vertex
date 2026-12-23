//! Cases of the start (ADR-0012 W4) that W4's regression tests do not hold,
//! each added for mutants of the start that passed every other test in the
//! mutation checks of VTX-026 on 2026-12-18 and in its review, and each with
//! an outcome that section 6.3 or ADR-0012 decides:
//!
//! - where `poll` fails, the start makes no call but its `poll` and returns,
//!   leaving each descriptor to the runtime (W4, row B and its calls);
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

use common::{INVALID_TOKEN, RETURNS_7, Scratch, command_under_test, forking, wait_at_most};
use std::fs::{self, File, OpenOptions};
use std::io::Write;
use std::os::unix::fs::OpenOptionsExt;
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::time::Duration;

/// `O_PATH` on Linux x86-64, as the `libc` crate gives it.
const O_PATH: i32 = 0o1000_0000;

/// `O_CLOEXEC` on Linux x86-64, as `/proc/PID/fdinfo` shows it among a
/// descriptor's flags, in octal.
const O_CLOEXEC: u32 = 0o200_0000;

/// What the shell in the namespace runs first. `$1` is the command and `$2`
/// the directory of the cases; standard input is the root directory open
/// only as a path, which it keeps on descriptor 9, and descriptor 5 is the
/// writing end of a FIFO that no process has open for reading. Before each
/// `run STATE ARGUMENT...` the script sets `outer`, a program put before the
/// innermost shell, `inner`, one put between it and the command, and `pre`,
/// shell commands run after the descriptors are set; `run` runs one case in
/// a directory of its own and prints one line.
const PROLOGUE: &str = r#"set -u
vertex=$1
cd "$2" || exit 3
exec 9<&0 0</dev/null
mkfifo gone && exec 6<>gone && exec 5>gone && exec 6>&- && rm gone || exit 3
n=0
outer= inner= pre=
run() {
    state=$1
    shift
    n=$((n + 1))
    dir=case$n
    mkdir "$dir" && cp ok.vtx bad.vtx "$dir" && : > "$dir/o" && : > "$dir/e" || exit 3
    set_up="exec 0<ok.vtx 1>o 2>e;"
    i=0
    for s in $(printf '%s' "$state" | sed 's/./& /g'); do
        case $s in
            c) set_up="$set_up exec $i<&-;" ;;
            p) set_up="$set_up exec $i<&9;" ;;
            x) set_up="$set_up exec $i>&5;" ;;
        esac
        i=$((i + 1))
    done
    (cd "$dir" && exec $outer sh -c "$set_up $pre exec 9<&- 5>&-; exec $inner \"\$0\" \"\$@\"" "$vertex" "$@")
    status=$?
    out=$(wc -c < "$dir/o" | tr -d ' ')
    bytes=$(wc -c < "$dir/e" | tr -d ' ')
    lines=$(wc -l < "$dir/e" | tr -d ' ')
    first=$(head -n 1 "$dir/e")
    made=$(cd "$dir" && ls -A | grep -v -x -e ok.vtx -e bad.vtx -e o -e e -e st | tr '\n' ' ')
    if [ -f "$dir/st" ]; then
        injected=$(grep -c 'INJECTED' "$dir/st")
        call=$(grep 'INJECTED' "$dir/st" | head -n 1 | sed 's/ = .*//' | tr -d ' ')
    else
        injected=- call=-
    fi
    printf 'case\t%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s\n' "$state" "$*" "$status" "$out" "$bytes" "$lines" "$first" "$made" "$injected" "$call"
}
"#;

/// Refuses to go on, before `/dev` changes, where `setpriv` is missing.
const NEEDS_SETPRIV: &str =
    "command -v setpriv > /dev/null || { echo 'setpriv is not installed' >&2; exit 5; }\n";

/// Refuses to go on, before `/dev` changes, where `strace` is missing.
const NEEDS_STRACE: &str =
    "command -v strace > /dev/null || { echo 'strace is not installed' >&2; exit 5; }\n";

/// What takes `/dev/null` away: an empty `tmpfs` on `/dev`, with the links a
/// system has, as in W4's namespace test.
const WITHOUT_DEV_NULL: &str = r#"mount -t tmpfs -o mode=755 none /dev || { echo 'the mount of a tmpfs on /dev was refused' >&2; exit 4; }
ln -s /proc/self/fd /dev/fd && ln -s /proc/self/fd/0 /dev/stdin && ln -s /proc/self/fd/1 /dev/stdout && ln -s /proc/self/fd/2 /dev/stderr || exit 3
if [ -e /dev/null ]; then echo '/dev/null is still there' >&2; exit 3; fi
"#;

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

/// `strace` making the first `epoll_create1` of the process fail with
/// `EMFILE`, around the innermost shell, which makes none; `%W` is the
/// count of the call to fail. It logs `execve` and `write` too.
const EPOLL_REFUSED: &str = "strace -qq -o st -e trace=execve,epoll_create1,write -e inject=epoll_create1:error=EMFILE:when=%W";

/// `strace` making the command's first `fcntl` answer `EBADF`, between the
/// innermost shell and the command.
const FCNTL_LIES: &str = "strace -qq -o st -e trace=fcntl -e inject=fcntl:error=EBADF:when=1";

/// The usage that cannot be written on the placeholder.
const USAGE_REFUSED: &str = "vertex: cannot write the usage: Invalid argument (os error 22)";

/// A source that names a descriptor that holds the placeholder.
const SOURCE_REFUSED: &str =
    "vertex: /dev/stdin: cannot read the source: Permission denied (os error 13)";

/// What `check /dev/stdin` reports when standard input is `/dev/null`.
const EMPTY_SOURCE: &str = "/dev/stdin:1:1: error[missing-main]: no main function";

/// The start's one line for descriptor `fd` and the error `error`.
fn cannot_start(fd: u8, error: &str) -> String {
    format!(
        "vertex: cannot start: descriptor {fd} is closed or open only as a path, and neither \
         /dev/null nor a placeholder can be put on it: {error}"
    )
}

/// The error `epoll_create1` gives under [`EPOLL_REFUSED`].
const TOO_MANY: &str = "Too many open files (os error 24)";

/// The error of a placeholder that landed on another number.
const LANDED: &str = "the placeholder landed on another number";

/// What a case must leave in the file `e`.
#[derive(Debug, Clone)]
enum Error {
    /// Nothing.
    Nothing,
    /// This first line, and possibly more.
    First(&'static str),
    /// This line and nothing else.
    Only(String),
}

/// One case: the state of descriptors 0, 1 and 2 (a letter each: `u`
/// usable, `c` closed, `p` the root directory open only as a path, `x` the
/// FIFO that no process reads), the programs and commands around it, the
/// command line, and what it must give. Nothing is ever expected on
/// standard output.
#[derive(Debug, Clone)]
struct Case {
    state: &'static str,
    outer: String,
    inner: &'static str,
    pre: &'static str,
    arguments: &'static str,
    status: i32,
    error: Error,
    made: &'static str,
    injected: Option<&'static str>,
    injections: &'static str,
}

impl Case {
    /// A case with no program around the command.
    fn plain(state: &'static str, arguments: &'static str, status: i32, error: Error) -> Self {
        Self {
            state,
            outer: String::new(),
            inner: "",
            pre: "",
            arguments,
            status,
            error,
            made: "",
            injected: None,
            injections: "1",
        }
    }

    /// The lines of the script that run it.
    fn script(&self) -> String {
        format!(
            "outer='{}' inner='{}' pre='{}'\nrun {} {}\n",
            self.outer, self.inner, self.pre, self.state, self.arguments
        )
    }

    /// How the printed `fields` differ from what the case must give, if
    /// they do.
    fn difference(&self, fields: &[&str]) -> Option<String> {
        let [
            state,
            arguments,
            status,
            out,
            bytes,
            lines,
            first,
            made,
            injected,
            call,
        ] = fields
        else {
            return Some(format!("{self:?}: not one line of ten fields: {fields:?}"));
        };
        let error_holds = match &self.error {
            Error::Nothing => *bytes == "0",
            Error::First(line) => first == line && *lines != "0",
            Error::Only(line) => {
                first == line && *lines == "1" && *bytes == (line.len() + 1).to_string()
            }
        };
        let injection_holds = match self.injected {
            None => matches!((*injected, *call), ("-", "-") | ("0", "")),
            Some(expected) => (*injected, *call) == (self.injections, expected),
        };
        let holds = (*state, *arguments) == (self.state, self.arguments)
            && *status == self.status.to_string()
            && *out == "0"
            && error_holds
            && *made == self.made
            && injection_holds;
        (!holds).then(|| {
            format!(
                "{} `{}`: found {fields:?}; expected status {}, nothing on standard output, \
                 {:?} in e, made {:?}, injected {:?}",
                self.state, self.arguments, self.status, self.error, self.made, self.injected
            )
        })
    }
}

/// A scratch directory with the sources the cases use.
fn scratch() -> Scratch {
    let scratch = Scratch::new();
    scratch.directory("cases");
    scratch.write("cases/ok.vtx", RETURNS_7);
    scratch.write("cases/bad.vtx", INVALID_TOKEN);
    scratch
}

/// A file whose text a panic's output is to hold: what the script said
/// before it was killed for its time.
struct ShownInAPanic(PathBuf);

impl Drop for ShownInAPanic {
    fn drop(&mut self) {
        if std::thread::panicking() {
            let text = fs::read(&self.0).unwrap_or_default();
            let text = String::from_utf8_lossy(&text);
            let _ = writeln!(std::io::stderr(), "the script's standard error:\n{text}");
        }
    }
}

/// Runs `script` in `unshare -r -m`, with the root directory open only as a
/// path on its standard input, and gives its standard output, standard
/// error and status.
fn in_a_namespace(scratch: &Scratch, script: &str) -> (String, String, Option<i32>) {
    let root = OpenOptions::new()
        .read(true)
        .custom_flags(O_PATH)
        .open("/")
        .expect("the root directory opens with O_PATH");
    let out = File::create(scratch.join("namespace.out")).expect("a file for its output");
    let err = File::create(scratch.join("namespace.err")).expect("a file for its errors");
    let started = forking(|| {
        Command::new("unshare")
            .args(["-r", "-m", "/bin/sh", "-c", script, "sh"])
            .arg(command_under_test())
            .arg(scratch.join("cases"))
            .stdin(Stdio::from(root))
            .stdout(Stdio::from(out))
            .stderr(Stdio::from(err))
            .spawn()
    });
    let mut child = started.unwrap_or_else(|error| panic!("unshare could not be started: {error}"));
    let _shown = ShownInAPanic(scratch.join("namespace.err"));
    let status = wait_at_most(&mut child, Duration::from_secs(300), "unshare -r -m");
    let read = |name: &str| fs::read_to_string(scratch.join(name)).expect("written by the shell");
    (read("namespace.out"), read("namespace.err"), status)
}

/// Runs `cases` after `environment`, which ends by printing `marker`, and
/// fails the test with every case that differs.
fn check(environment: &str, marker: &str, cases: &[Case]) {
    check_in(&scratch(), environment, marker, cases);
}

/// [`check`] in `scratch`, where case N leaves its files in `cases/caseN`.
fn check_in(scratch: &Scratch, environment: &str, marker: &str, cases: &[Case]) {
    let mut script = PROLOGUE.to_owned();
    script.push_str(environment);
    for case in cases {
        script.push_str(&case.script());
    }

    let (out, err, status) = in_a_namespace(scratch, &script);

    assert!(
        out.lines().any(|line| line == marker),
        "the namespace was not made as the cases need ({marker:?}): unshare -r -m and the shell \
         in it exited with {status:?}; standard error:\n{err}\nstandard output:\n{out}"
    );
    let _ = writeln!(
        std::io::stderr(),
        "start_mutation_cases: unshare -r -m made the namespace: {marker}"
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

/// The lines of the `strace` log `log` after its last `execve`: the
/// command's calls, not the innermost shell's.
fn after_execve(log: &str) -> Vec<&str> {
    let lines: Vec<&str> = log.lines().collect();
    let after = lines
        .iter()
        .rposition(|line| line.starts_with("execve("))
        .map_or(0, |at| at + 1);
    lines[after..].to_vec()
}

/// The calls in the `strace` log `log` after its last `execve` that the
/// start makes as the runtime does: `poll`, `dup`, and `openat` of
/// `/dev/null`.
fn shared_calls(log: &str) -> Vec<&str> {
    after_execve(log)
        .into_iter()
        .filter(|line| {
            line.starts_with("poll(")
                || line.starts_with("dup(")
                || (line.starts_with("openat(") && line.contains("\"/dev/null\""))
        })
        .collect()
}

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

/// How `strace` shows the start's `poll`, and the runtime's, spaces removed.
const POLL: &str = "poll([{fd=0,events=0},{fd=1,events=0},{fd=2,events=0}],3,0)";

#[test]
fn where_poll_fails_the_start_makes_no_call_but_its_poll_and_leaves_each_descriptor_to_the_runtime()
{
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
        // The start's `poll`, the runtime's, then the runtime's fallback: an
        // open of `/dev/null` for the first closed descriptor and a `dup` of
        // it for each further one.
        assert!(
            calls.len() == 2 + closed
                && calls[..2].iter().all(|call| call.starts_with("poll("))
                && calls[2..]
                    .iter()
                    .zip(["openat(", "dup("])
                    .all(|(call, name)| call.starts_with(name)),
            "{} `{}`: the start made a call but its poll: {calls:#?}",
            case.state,
            case.arguments
        );
    }
}
