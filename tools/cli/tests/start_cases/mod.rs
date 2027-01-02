//! How the tests of the start run its cases (ADR-0012 W4): in a user and
//! mount namespace of their own, each case with its descriptors set in the
//! innermost shell, and with `strace` where a call of the command is to
//! fail. Shared by `start_mutation_cases.rs`, which it was written for, and
//! `start_recovers.rs`.

#![allow(dead_code)]

pub mod faults;

use crate::common::{
    INVALID_TOKEN, RETURNS_7, Scratch, command_under_test, forking, unshare, wait_at_most,
};
use std::fs::{self, File, OpenOptions};
use std::io::Write;
use std::os::unix::fs::OpenOptionsExt;
use std::path::PathBuf;
use std::process::Stdio;
use std::time::Duration;

/// `O_PATH` on Linux x86-64, as the `libc` crate gives it.
pub const O_PATH: i32 = 0o1000_0000;

/// What the shell in the namespace runs first. `$1` is the command and `$2`
/// the directory of the cases; standard input is the root directory open
/// only as a path, which it keeps on descriptor 9, and descriptor 5 is the
/// writing end of a FIFO that no process has open for reading. Before each
/// `run STATE ARGUMENT...` the script sets `outer`, a program put before the
/// innermost shell, `inner`, one put between it and the command, and `pre`,
/// shell commands run after the descriptors are set; `run` runs one case in
/// a directory of its own and prints one line.
///
/// `strace` runs as process 1 of a PID namespace. When a signal ends the
/// command, `strace` sets its own limit for a core dump to 0 and raises that
/// signal, which would start the crash handler that [`crate::common::unshare`]
/// is there to avoid. Process 1 is not ended by a signal it raises, and then
/// `strace` exits with 128 and the signal's number, the same status.
pub const PROLOGUE: &str = r#"set -u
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
    case $outer in
        strace\ *) alone='unshare --pid --fork' ;;
        *) alone= ;;
    esac
    (cd "$dir" && exec $alone $outer sh -c "$set_up $pre exec 9<&- 5>&-; exec $inner \"\$0\" \"\$@\"" "$vertex" "$@")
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

/// Refuses to go on, before `/dev` changes, where `strace` is missing.
pub const NEEDS_STRACE: &str =
    "command -v strace > /dev/null || { echo 'strace is not installed' >&2; exit 5; }\n";

/// What takes `/dev/null` away: an empty `tmpfs` on `/dev`, with the links a
/// system has, as in W4's namespace test.
pub const WITHOUT_DEV_NULL: &str = r#"mount -t tmpfs -o mode=755 none /dev || { echo 'the mount of a tmpfs on /dev was refused' >&2; exit 4; }
ln -s /proc/self/fd /dev/fd && ln -s /proc/self/fd/0 /dev/stdin && ln -s /proc/self/fd/1 /dev/stdout && ln -s /proc/self/fd/2 /dev/stderr || exit 3
if [ -e /dev/null ]; then echo '/dev/null is still there' >&2; exit 3; fi
"#;

/// `strace` making the first `epoll_create1` of the process fail with
/// `EMFILE`, around the innermost shell, which makes none; `%W` is the
/// count of the call to fail. It logs `execve` and `write` too.
pub const EPOLL_REFUSED: &str = "strace -qq -o st -e trace=execve,epoll_create1,write -e inject=epoll_create1:error=EMFILE:when=%W";

/// The usage that cannot be written on the placeholder.
pub const USAGE_REFUSED: &str = "vertex: cannot write the usage: Invalid argument (os error 22)";

/// A source that names a descriptor that holds the placeholder.
pub const SOURCE_REFUSED: &str =
    "vertex: /dev/stdin: cannot read the source: Permission denied (os error 13)";

/// What `check /dev/stdin` reports when standard input is `/dev/null`.
pub const EMPTY_SOURCE: &str = "/dev/stdin:1:1: error[missing-main]: no main function";

/// A source that names a descriptor with the root directory on it.
pub const IS_A_DIRECTORY: &str =
    "vertex: /dev/stdin: cannot read the source: Is a directory (os error 21)";

/// A source read with every number below the limit taken.
pub const NO_NUMBER_LEFT: &str =
    "vertex: ok.vtx: cannot read the source: Too many open files (os error 24)";

/// What `check bad.vtx` reports, in its present wording.
pub const REJECTED_SOURCE: &str = "bad.vtx:2:14: error[invalid-token]: unexpected character `@`";

/// The start's one line for descriptor `fd` and the error `error`.
pub fn cannot_start(fd: u8, error: &str) -> String {
    format!(
        "vertex: cannot start: descriptor {fd} is closed or open only as a path, and neither \
         /dev/null nor a placeholder can be put on it: {error}"
    )
}

/// The error `epoll_create1` gives under [`EPOLL_REFUSED`].
pub const TOO_MANY: &str = "Too many open files (os error 24)";

/// The error of a placeholder that landed on another number.
pub const LANDED: &str = "the placeholder landed on another number";

/// What a case must leave in the file `e`.
#[derive(Debug, Clone)]
pub enum Error {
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
pub struct Case {
    pub state: &'static str,
    pub outer: String,
    pub inner: &'static str,
    pub pre: &'static str,
    pub arguments: &'static str,
    pub status: i32,
    pub error: Error,
    pub made: &'static str,
    pub injected: Option<&'static str>,
    pub injections: &'static str,
    /// Whether `injected` and `injections` are compared. A test that reads
    /// the injected calls in the log itself says `false`.
    pub counted: bool,
}

impl Case {
    /// A case with no program around the command.
    pub fn plain(state: &'static str, arguments: &'static str, status: i32, error: Error) -> Self {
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
            counted: true,
        }
    }

    /// The lines of the script that run it.
    pub fn script(&self) -> String {
        format!(
            "outer='{}' inner='{}' pre='{}'\nrun {} {}\n",
            self.outer, self.inner, self.pre, self.state, self.arguments
        )
    }

    /// How the printed `fields` differ from what the case must give, if
    /// they do.
    pub fn difference(&self, fields: &[&str]) -> Option<String> {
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
            && (injection_holds || !self.counted);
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
pub fn scratch() -> Scratch {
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
pub fn in_a_namespace(scratch: &Scratch, script: &str) -> (String, String, Option<i32>) {
    let root = OpenOptions::new()
        .read(true)
        .custom_flags(O_PATH)
        .open("/")
        .expect("the root directory opens with O_PATH");
    let out = File::create(scratch.join("namespace.out")).expect("a file for its output");
    let err = File::create(scratch.join("namespace.err")).expect("a file for its errors");
    let started = forking(|| {
        unshare()
            .args(["/bin/sh", "-c", script, "sh"])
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
pub fn check(environment: &str, marker: &str, cases: &[Case]) {
    check_in(&scratch(), environment, marker, cases);
}

/// [`check`] in `scratch`, where case N leaves its files in `cases/caseN`.
pub fn check_in(scratch: &Scratch, environment: &str, marker: &str, cases: &[Case]) {
    require_as_expected(cases, &outcomes(scratch, environment, marker, cases));
}

/// Fails the test with every one of `cases` that differs from what it
/// `printed`.
pub fn require_as_expected(cases: &[Case], printed: &[Vec<String>]) {
    let differences: Vec<String> = cases
        .iter()
        .zip(printed)
        .filter_map(|(case, fields)| {
            let fields: Vec<&str> = fields.iter().map(String::as_str).collect();
            case.difference(&fields)
        })
        .collect();
    assert!(
        differences.is_empty(),
        "{} of {} cases differ:\n{}",
        differences.len(),
        cases.len(),
        differences.join("\n")
    );
}

/// Runs `cases` in `scratch` after `environment`, which ends by printing
/// `marker`, and gives the fields each case printed.
pub fn outcomes(
    scratch: &Scratch,
    environment: &str,
    marker: &str,
    cases: &[Case],
) -> Vec<Vec<String>> {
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
        "{}: unshare -r -m made the namespace: {marker}",
        env!("CARGO_CRATE_NAME")
    );
    assert_eq!(status, Some(0), "standard error:\n{err}");
    let printed: Vec<Vec<String>> = out
        .lines()
        .filter_map(|line| line.strip_prefix("case\t"))
        .map(|line| line.split('\t').map(str::to_owned).collect())
        .collect();
    assert_eq!(printed.len(), cases.len(), "{out}");
    printed
}

/// The lines of the `strace` log `log` after its last `execve`: the
/// command's calls, not the innermost shell's.
pub fn after_execve(log: &str) -> Vec<&str> {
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
pub fn shared_calls(log: &str) -> Vec<&str> {
    after_execve(log)
        .into_iter()
        .filter(|line| {
            line.starts_with("poll(")
                || line.starts_with("dup(")
                || (line.starts_with("openat(") && line.contains("\"/dev/null\""))
        })
        .collect()
}
