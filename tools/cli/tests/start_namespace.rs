//! The start of the command where `/dev/null` cannot be opened (ADR-0012
//! W4, "Regression tests"; issues #69 and #79). In a user and mount
//! namespace of the test's own, `unshare -r -m`, an empty `tmpfs` is put on
//! `/dev`, with the links `/dev/fd`, `/dev/stdin`, `/dev/stdout` and
//! `/dev/stderr` that a system has, and no `/dev/null`. Before W4 the
//! command was ended there by SIGABRT before `main` whenever descriptor 0, 1
//! or 2 was closed or open only as a path; with the start, each such
//! descriptor gets a placeholder of the command's own, and the command runs.
//!
//! Each descriptor is closed, or given the root directory opened only as a
//! path, in the innermost shell, which then replaces itself with the
//! command, so that no program in between puts anything on it (ADR-0012,
//! E11). The root directory is opened with `O_PATH` by safe code here and
//! given to the namespace as its standard input.
//!
//! The statuses are the command's choice among what W2 allows (section
//! 6.3), written from the record before the start was in the command; they
//! are not a requirement of the specification, and a conformance test does
//! not copy them.
//!
//! Where the namespace cannot be made, the test fails with the refusal in
//! its message: it does not pass and does not skip (W4). Where it is made,
//! the test says so on standard error past the harness's capture, so that
//! the log of every run shows it.
//!
//! A second test, added after W4's for a mutant its cases let through (the
//! handoff's m10, a start that opens `/dev/null` only for reading), puts at
//! `/dev/null` a file that opens for reading and not for reading and
//! writing. The start's open, the runtime's `O_RDWR`, fails there, and W4's
//! row F gives each descriptor closed or open only as a path a placeholder,
//! with the statuses of the cases without `/dev/null`. A start that opened
//! `/dev/null` only for reading would find it open and return, and the
//! runtime's own open would end the command by SIGABRT. The same rules hold
//! for it: the same shell, and a failure where its namespace cannot be made.

mod common;

use common::{
    INVALID_TOKEN, LIMIT, RETURNS_7, Scratch, USAGE_BUILD, USAGE_CHECK, command_under_test,
    forking, padded_valid, wait_at_most,
};
use std::fs::{self, File, OpenOptions};
use std::io::Write;
use std::os::unix::fs::OpenOptionsExt;
use std::process::{Command, Stdio};
use std::time::Duration;

/// `O_PATH` on Linux x86-64, as the `libc` crate gives it.
const O_PATH: i32 = 0o1000_0000;

/// What the shell in the namespace runs first. `$1` is the command and `$2`
/// the directory of the cases; standard input is the root directory open
/// only as a path, which it keeps on descriptor 9. `run ENVIRONMENT STATE
/// ARGUMENT...` runs one case in a directory of its own and prints one line.
const PROLOGUE: &str = r#"set -u
vertex=$1
cd "$2" || exit 3
exec 9<&0 0</dev/null
n=0
run() {
    environment=$1 state=$2
    shift 2
    n=$((n + 1))
    dir=case$n
    mkdir "$dir" && cp ok.vtx bad.vtx "$dir" && ln -s /proc/self/fd/2 "$dir/l2" || exit 3
    : > "$dir/o" && : > "$dir/e" || exit 3
    set_up="exec 0<ok.vtx 1>o 2>e;"
    i=0
    for s in $(printf '%s' "$state" | sed 's/./& /g'); do
        case $s in
            c) set_up="$set_up exec $i<&-;" ;;
            p) set_up="$set_up exec $i<&9;" ;;
            r) set_up="$set_up exec $i<ok.vtx;" ;;
        esac
        i=$((i + 1))
    done
    (cd "$dir" && exec sh -c "$set_up exec 9<&-; exec \"\$0\" \"\$@\"" "$vertex" "$@")
    status=$?
    out=$(wc -c < "$dir/o" | tr -d ' ')
    err=$(head -n 1 "$dir/e")
    made=$(cd "$dir" && ls -A | grep -v -x -e ok.vtx -e bad.vtx -e l2 -e o -e e | tr '\n' ' ')
    if [ -h "$dir/l2" ]; then link=kept; else link=replaced; fi
    printf 'case\t%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s\n' "$environment" "$state" "$*" "$status" "$out" "$err" "$made" "$link"
}
"#;

/// What takes `/dev/null` away, between the cases with `/dev` in place and
/// those without it.
const WITHOUT_DEV_NULL: &str = r#"mount -t tmpfs -o mode=755 none /dev || { echo 'the mount of a tmpfs on /dev was refused' >&2; exit 4; }
ln -s /proc/self/fd /dev/fd && ln -s /proc/self/fd/0 /dev/stdin && ln -s /proc/self/fd/1 /dev/stdout && ln -s /proc/self/fd/2 /dev/stderr || exit 3
if [ -e /dev/null ]; then echo '/dev/null is still there' >&2; exit 3; fi
printf 'namespace\tmade\n'
"#;

/// The states of descriptors 0, 1 and 2, a letter each: `u` usable (0
/// `ok.vtx` for reading, 1 and 2 the empty files `o` and `e`), `c` closed,
/// `p` the root directory open only as a path, and, for 2 only, `r`
/// `ok.vtx` open for reading. Every set of closed descriptors, and the root
/// directory on each descriptor.
const STATES: [&str; 11] = [
    "uuu", "cuu", "ucu", "uuc", "ccu", "cuc", "ucc", "ccc", "puu", "upu", "uup",
];

/// The command lines run in each of [`STATES`] without `/dev/null`.
const COMMAND_LINES: [&str; 8] = [
    "check ok.vtx",
    "check bad.vtx",
    "check missing.vtx",
    "check ../big.vtx",
    "build ok.vtx -o out",
    "--help",
    "frob",
    "check /dev/stdin",
];

/// E24's two command lines, whose status is settled before the output path
/// matters, with standard error a file, `ok.vtx` and closed: in the
/// namespace without `/dev/null`, and with `/dev` in place.
const SETTLED: [&str; 2] = ["build bad.vtx -o l2", "build missing.vtx -o l2"];

/// The states of standard error that [`SETTLED`] is run in.
const STANDARD_ERRORS: [&str; 3] = ["uuu", "uur", "uuc"];

/// The present wording for a source that names a descriptor that holds the
/// command's placeholder.
const SOURCE_REFUSED: &str =
    "vertex: /dev/stdin: cannot read the source: Permission denied (os error 13)";

/// The present wording for a usage that cannot be written on the
/// placeholder.
const USAGE_REFUSED: &str = "vertex: cannot write the usage: Invalid argument (os error 22)";

/// One case: where it runs, the state of the three descriptors, and the
/// command line.
type Case = (&'static str, &'static str, &'static str);

/// What a case must leave in the file `e`.
#[derive(Debug, Clone, Copy)]
enum Error {
    /// Nothing: standard error was not `e`, or the command succeeded.
    Nothing,
    /// A first line, whatever it says.
    Line,
    /// This first line.
    Exactly(&'static str),
}

/// What a case must give: its status, the bytes on standard output, its
/// standard error, and the files it made, each followed by a space.
#[derive(Debug)]
struct Expected {
    status: i32,
    stdout: usize,
    error: Error,
    made: &'static str,
}

/// Every case, in the order the shell runs them, and where `/dev/null` is
/// taken away: before the case of that index.
fn cases() -> (Vec<Case>, usize) {
    let mut cases = Vec::new();
    for environment in ["dev", "absent"] {
        for state in STANDARD_ERRORS {
            for arguments in SETTLED {
                cases.push((environment, state, arguments));
            }
        }
    }
    for state in STATES {
        for arguments in COMMAND_LINES {
            cases.push(("absent", state, arguments));
        }
    }
    (cases, STANDARD_ERRORS.len() * SETTLED.len())
}

/// The usage `--help` writes, from the two forms of section 6.1.
fn usage() -> String {
    format!("usage: {USAGE_BUILD}\n       {USAGE_CHECK}\n")
}

/// What `arguments` must give with the descriptors in `state`.
fn expected(state: &str, arguments: &str) -> Expected {
    let unusable = |fd: usize| matches!(state.as_bytes()[fd], b'c' | b'p');
    let (status, stdout, made) = match arguments {
        "check ok.vtx" => (0, 0, ""),
        "check bad.vtx" | "check ../big.vtx" | "build bad.vtx -o l2" => (1, 0, ""),
        "check missing.vtx" | "frob" | "build missing.vtx -o l2" => (2, 0, ""),
        "build ok.vtx -o out" => (0, 0, "out "),
        "--help" if unusable(1) => (2, 0, ""),
        "--help" => (0, usage().len(), ""),
        "check /dev/stdin" if unusable(0) => (2, 0, ""),
        "check /dev/stdin" => (0, 0, ""),
        _ => panic!("no expectation for {arguments:?}"),
    };
    let error = if state.as_bytes()[2] != b'u' || status == 0 {
        Error::Nothing
    } else if arguments == "--help" {
        Error::Exactly(USAGE_REFUSED)
    } else if arguments == "check /dev/stdin" {
        Error::Exactly(SOURCE_REFUSED)
    } else {
        Error::Line
    };
    Expected {
        status,
        stdout,
        error,
        made,
    }
}

/// How the printed line `fields` of `case` differs from what it must give,
/// if it does.
fn difference(case: Case, fields: &[&str]) -> Option<String> {
    let (environment, state, arguments) = case;
    let want = expected(state, arguments);
    let [
        found_environment,
        found_state,
        found_arguments,
        status,
        stdout,
        error,
        made,
        link,
    ] = fields
    else {
        return Some(format!(
            "{case:?}: not one line of eight fields: {fields:?}"
        ));
    };
    let error_holds = match want.error {
        Error::Nothing => error.is_empty(),
        Error::Line => !error.is_empty(),
        Error::Exactly(line) => *error == line,
    };
    let holds = (*found_environment, *found_state, *found_arguments) == case
        && *status == want.status.to_string()
        && *stdout == want.stdout.to_string()
        && error_holds
        && *made == want.made
        && *link == "kept";
    (!holds).then(|| {
        format!(
            "{environment} {state} `{arguments}`: found {fields:?}, expected {want:?}, the link `l2` kept"
        )
    })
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
    let status = wait_at_most(&mut child, Duration::from_secs(300), "unshare -r -m");
    let read = |name: &str| fs::read_to_string(scratch.join(name)).expect("written by the shell");
    (read("namespace.out"), read("namespace.err"), status)
}

#[test]
fn where_dev_null_cannot_be_opened_each_unusable_descriptor_gets_a_placeholder() {
    let scratch = Scratch::new();
    scratch.directory("cases");
    scratch.write("cases/ok.vtx", RETURNS_7);
    scratch.write("cases/bad.vtx", INVALID_TOKEN);
    scratch.write("cases/big.vtx", padded_valid(LIMIT + 1));
    let (cases, before) = cases();
    let mut script = PROLOGUE.to_owned();
    for (index, (environment, state, arguments)) in cases.iter().enumerate() {
        if index == before {
            script.push_str(WITHOUT_DEV_NULL);
        }
        script.push_str(&format!("run {environment} {state} {arguments}\n"));
    }

    let (out, err, status) = in_a_namespace(&scratch, &script);

    assert!(
        out.lines().any(|line| line == "namespace\tmade"),
        "the namespace was not made: unshare -r -m and the shell in it exited with {status:?}; \
         standard error:\n{err}\nstandard output:\n{out}"
    );
    let _ = writeln!(
        std::io::stderr(),
        "start_namespace: unshare -r -m made the namespace, and /dev in it holds no /dev/null"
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
        .filter_map(|(case, fields)| difference(*case, fields))
        .collect();
    assert!(
        differences.is_empty(),
        "{} of {} cases differ:\n{}",
        differences.len(),
        cases.len(),
        differences.join("\n")
    );
}

/// What puts at `/dev/null` a file that opens for reading and not for
/// reading and writing: on an empty `tmpfs` on `/dev`, with the same links,
/// an empty regular file, bind-mounted on itself and the bind remounted
/// read-only. An open for writing fails there with `EROFS` for root in the
/// namespace as for anyone, so the command keeps the namespace's
/// capabilities and nothing runs between the shell and it. A file of mode
/// 444 would need those capabilities dropped first, by a program in between
/// or by the shell; and the null device itself would not do, since Linux
/// refuses writing on a read-only mount only to regular files, directories
/// and links, and the device bind-mounted read-only still opens for reading
/// and writing.
const READ_ONLY_DEV_NULL: &str = r#"mount -t tmpfs -o mode=755 none /dev || { echo 'the mount of a tmpfs on /dev was refused' >&2; exit 4; }
ln -s /proc/self/fd /dev/fd && ln -s /proc/self/fd/0 /dev/stdin && ln -s /proc/self/fd/1 /dev/stdout && ln -s /proc/self/fd/2 /dev/stderr || exit 3
: > /dev/null && mount --bind /dev/null /dev/null && mount -o remount,bind,ro /dev/null || { echo 'the read-only bind mount of a file on /dev/null was refused' >&2; exit 4; }
if [ ! -f /dev/null ] || [ -s /dev/null ]; then echo '/dev/null is not an empty regular file' >&2; exit 3; fi
(exec 3</dev/null) || { echo '/dev/null does not open for reading' >&2; exit 3; }
if (exec 3<>/dev/null) 2>&-; then echo '/dev/null opens for reading and writing' >&2; exit 3; fi
printf 'namespace\tread-only\n'
"#;

#[test]
fn where_dev_null_opens_only_for_reading_each_unusable_descriptor_gets_a_placeholder() {
    let scratch = Scratch::new();
    scratch.directory("cases");
    scratch.write("cases/ok.vtx", RETURNS_7);
    scratch.write("cases/bad.vtx", INVALID_TOKEN);
    scratch.write("cases/big.vtx", padded_valid(LIMIT + 1));
    let cases: Vec<Case> = STATES
        .into_iter()
        .filter(|state| state.contains(['c', 'p']))
        .flat_map(|state| COMMAND_LINES.map(|arguments| ("read-only", state, arguments)))
        .collect();
    let mut script = PROLOGUE.to_owned();
    script.push_str(READ_ONLY_DEV_NULL);
    for (environment, state, arguments) in &cases {
        script.push_str(&format!("run {environment} {state} {arguments}\n"));
    }

    let (out, err, status) = in_a_namespace(&scratch, &script);

    assert!(
        out.lines().any(|line| line == "namespace\tread-only"),
        "the namespace with /dev/null read-only was not made: unshare -r -m and the shell in it \
         exited with {status:?}; standard error:\n{err}\nstandard output:\n{out}"
    );
    let _ = writeln!(
        std::io::stderr(),
        "start_namespace: unshare -r -m made the namespace, and /dev/null in it opens for \
         reading and not for writing"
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
        .filter_map(|(case, fields)| difference(*case, fields))
        .collect();
    assert!(
        differences.is_empty(),
        "{} of {} cases differ:\n{}",
        differences.len(),
        cases.len(),
        differences.join("\n")
    );
}
