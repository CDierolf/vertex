//! The command under a limit on the size of the files it may write
//! (`ulimit -f`, `RLIMIT_FSIZE`): ADR-0011, X4, tests 1 to 15 of its
//! "Follow-up" 2, and a SIGXFSZ sent by another process (the reviewer of
//! `1c1f464`'s R3).
//!
//! The command ignores SIGXFSZ, so a write past the limit fails with
//! `EFBIG` and is reported as any other failed write (sections 6.1 and 6.3):
//! status 2 for the executable and the usage, the source's own status when
//! only standard error is limited (C13), and no temporary file left. Without
//! that, the process is ended by the signal at that write.
//!
//! Each case runs `vertex` through `/bin/sh`, which sets the limit, as the
//! record gives it. `ulimit -f` counts blocks of [`block`] bytes. A test
//! whose outcome depends on SIGXFSZ being at its default first checks that
//! this process does not ignore it and the thread that starts the command
//! does not block it ([`require_sigxfsz_at_its_default`]): a child inherits
//! an ignored signal, and the test would then pass without the change it is
//! there for. Tests 3, 7 and 8 and the half of 15 with no limit give today's
//! outcome either way, and are guards.

mod common;

use common::{
    INVALID_TOKEN, REJECTED, RETURNS_7, Run, Scratch, USAGE_OR_IO, copy_while_none_starts, execute,
    forking, run_in, shell_in, vertex, wait_at_most,
};
use std::collections::BTreeMap;
use std::fs;
use std::io::Read;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;
use std::process::Stdio;
use std::sync::OnceLock;
use std::time::{Duration, Instant};

/// SIGXFSZ's bit in the signal masks of `/proc/<pid>/status`: signal 25 on
/// Linux x86-64, so bit 24.
const SIGXFSZ_BIT: u64 = 1 << 24;

/// `EFBIG`, as the present wording of a failed write ends.
const FILE_TOO_LARGE: &str = "(os error 27)";

/// The usage as the command writes it today.
const PRESENT_USAGE: &str =
    "usage: vertex build <source> -o <output>\n       vertex check <source>\n";

/// The mask `field` (`SigIgn`, `SigBlk`, ...) of a `/proc/<pid>/status`.
fn mask_of(status: &str, field: &str) -> Option<u64> {
    status
        .lines()
        .find_map(|line| line.strip_prefix(field)?.strip_prefix(':'))
        .and_then(|hex| u64::from_str_radix(hex.trim(), 16).ok())
}

/// The status this thread reads its own state from. `SigIgn` is the
/// process's, the same in every thread. `SigBlk` is the thread's: the
/// thread that starts the command. `/proc/self/status` would give the main
/// thread's, which glibc's `pthread_create` sets to every signal while the
/// test harness starts a thread; a run read `fffffffffffbfeff` there.
const OWN_STATUS: &str = "/proc/thread-self/status";

/// Why SIGXFSZ is not at its default in `status`, the text of a
/// `/proc/.../status`, if it is not: bit 24 of `SigIgn` or of `SigBlk` set,
/// or either line missing.
fn sigxfsz_not_at_its_default(status: &str) -> Option<String> {
    ["SigIgn", "SigBlk"]
        .iter()
        .find_map(|field| match mask_of(status, field) {
            None => Some(format!("no {field} line")),
            Some(mask) if mask & SIGXFSZ_BIT != 0 => {
                Some(format!("SIGXFSZ in {field} ({mask:016x})"))
            }
            Some(_) => None,
        })
}

/// Fails the test, saying why, if this process ignores SIGXFSZ or this
/// thread blocks it. Which file it reads ([`OWN_STATUS`]), and whether a
/// test calls it, no test can check in place: only a runner that ignores
/// or blocks the signal shows either.
fn require_sigxfsz_at_its_default() {
    let status = fs::read_to_string(OWN_STATUS)
        .unwrap_or_else(|error| panic!("{OWN_STATUS}, to check SIGXFSZ: {error}"));
    require_sigxfsz_at_its_default_in(&status);
}

/// Fails the test, saying why, if `status`, the text of [`OWN_STATUS`],
/// shows SIGXFSZ ignored or blocked, or lacks either mask.
fn require_sigxfsz_at_its_default_in(status: &str) {
    if let Some(why) = sigxfsz_not_at_its_default(status) {
        panic!(
            "{why} in {OWN_STATUS}; the command started from this test would not be ended by \
             the signal even without ADR-0011's change, so the test would prove nothing: run it \
             where SIGXFSZ is neither ignored nor blocked"
        );
    }
}

/// The bytes in one block of `ulimit -f` in `/bin/sh`, found by trying:
/// 512 in dash, and in bash run as `sh`.
fn block() -> u64 {
    static BLOCK: OnceLock<u64> = OnceLock::new();
    *BLOCK.get_or_init(|| {
        let scratch = Scratch::new();
        let run = shell_in(
            scratch.path(),
            "trap '' XFSZ; ulimit -f 1; printf '%5000s' '' >probe; exit 0",
        );
        assert_eq!(run.status, Some(0), "the probe of ulimit -f: {run:?}");
        let length = fs::metadata(scratch.join("probe"))
            .expect("the probe")
            .len();
        assert!(
            length == 512 || length == 1024,
            "ulimit -f 1 allowed {length} bytes"
        );
        length
    })
}

/// A valid program whose executable exits with 7, with `lets` statements
/// before its return.
fn program(lets: usize) -> String {
    let mut text = String::from("fn main() -> i64 {\n");
    for n in 0..lets {
        text.push_str(&format!("    let v{n} = {n}\n"));
    }
    text.push_str("    return 7\n}\n");
    text
}

/// For each of the remainders 0, 1 and `block - 1`, a program whose
/// executable is that many bytes past a whole number of blocks, with the
/// executable, built with no limit. Each statement changes the length, and
/// the programs are tried in order until each remainder is found.
fn sized_programs() -> &'static BTreeMap<u64, (String, Vec<u8>)> {
    static FOUND: OnceLock<BTreeMap<u64, (String, Vec<u8>)>> = OnceLock::new();
    FOUND.get_or_init(|| {
        let block = block();
        let wanted = [0, 1, block - 1];
        let scratch = Scratch::new();
        let mut found = BTreeMap::new();
        for lets in 0..4 * 1024 {
            let source = program(lets);
            scratch.write("p.vtx", &source);
            run_in(scratch.path(), ["build", "p.vtx", "-o", "p"]).assert_success("a sized program");
            let executable = fs::read(scratch.join("p")).expect("the executable");
            let remainder = u64::try_from(executable.len()).expect("a length") % block;
            if wanted.contains(&remainder) {
                found.entry(remainder).or_insert((source, executable));
            }
            if found.len() == wanted.len() {
                return found;
            }
        }
        let remainders: Vec<&u64> = found.keys().collect();
        panic!("programs of the remainders {wanted:?} of {block}: only {remainders:?} found");
    })
}

/// The program and executable of remainder `remainder`, and the number of
/// whole blocks below the executable's length.
fn sized(remainder: u64) -> (&'static str, &'static [u8], u64) {
    let (source, executable) = &sized_programs()[&remainder];
    let length = u64::try_from(executable.len()).expect("a length");
    (source.as_str(), executable.as_slice(), length / block())
}

/// Requires status 2 and the one line of an output that cannot be written
/// past the limit, in the present wording.
fn assert_output_too_large(run: &Run, what: &str) {
    run.assert_unwritable("out", what);
    assert!(
        run.lines()[0].ends_with(FILE_TOO_LARGE),
        "{what}: {:?}",
        run.lines()
    );
}

/// Requires status 2 and the one line of a usage that cannot be written
/// past the limit, in the present wording, and nothing on standard output.
fn assert_usage_too_large(run: &Run, what: &str) {
    run.assert_status(USAGE_OR_IO, what);
    let lines = run.lines();
    assert_eq!(lines.len(), 1, "{what}: {lines:?}");
    assert!(
        lines[0].starts_with("vertex: cannot write the usage: "),
        "{what}: {lines:?}"
    );
    assert!(lines[0].ends_with(FILE_TOO_LARGE), "{what}: {lines:?}");
}

/// Requires `status`, nothing on either stream, and an empty `err`.
fn assert_quiet(run: &Run, status: i32, scratch: &Scratch, what: &str) {
    run.assert_status(status, what);
    assert!(run.stderr.is_empty(), "{what}: {:?}", run.lines());
    assert_eq!(
        fs::read(scratch.join("err")).expect("err"),
        b"",
        "{what}: err"
    );
}

/// A scratch directory with `a.vtx`, a valid program, and `out`, an old
/// output.
fn with_an_old_output() -> Scratch {
    let scratch = Scratch::new();
    scratch.write("a.vtx", RETURNS_7);
    scratch.write("out", b"the old output");
    scratch
}

#[test]
fn test_1_build_under_limit_0_is_status_2_and_leaves_the_old_output_and_nothing_else() {
    require_sigxfsz_at_its_default();
    let scratch = with_an_old_output();
    let before = scratch.listing();

    let run = shell_in(
        scratch.path(),
        "ulimit -f 0; exec \"$VERTEX\" build a.vtx -o out",
    );

    assert_output_too_large(&run, "build under ulimit -f 0");
    assert_eq!(scratch.listing(), before);
    assert_eq!(
        fs::read(scratch.join("out")).expect("out"),
        b"the old output"
    );
}

#[test]
fn test_2_build_under_a_limit_one_byte_below_the_executable_is_status_2_and_leaves_nothing() {
    require_sigxfsz_at_its_default();
    let (source, executable, blocks) = sized(1);
    let scratch = with_an_old_output();
    scratch.write("a.vtx", source);
    let before = scratch.listing();

    let run = shell_in(
        scratch.path(),
        &format!("ulimit -f {blocks}; exec \"$VERTEX\" build a.vtx -o out"),
    );

    let what = format!(
        "build of {} bytes under {} bytes",
        executable.len(),
        blocks * block()
    );
    assert_output_too_large(&run, &what);
    assert_eq!(scratch.listing(), before, "{what}");
    assert_eq!(
        fs::read(scratch.join("out")).expect("out"),
        b"the old output"
    );
}

#[test]
fn test_3_build_under_a_limit_of_the_executable_or_one_byte_more_writes_it() {
    // A guard: today's outcome too.
    for remainder in [0, block() - 1] {
        let (source, executable, blocks) = sized(remainder);
        let limit = if remainder == 0 { blocks } else { blocks + 1 };
        let scratch = with_an_old_output();
        scratch.write("a.vtx", source);

        let run = shell_in(
            scratch.path(),
            &format!("ulimit -f {limit}; exec \"$VERTEX\" build a.vtx -o out"),
        );

        let what = format!(
            "build of {} bytes under {} bytes",
            executable.len(),
            limit * block()
        );
        run.assert_success(&what);
        assert_eq!(
            fs::read(scratch.join("out")).expect("out"),
            executable,
            "{what}"
        );
        assert_eq!(execute(&scratch.join("out")), Some(7), "{what}");
    }
}

#[test]
fn test_4_help_into_a_file_under_limit_0_is_status_2_and_the_file_empty() {
    require_sigxfsz_at_its_default();
    for flag in ["--help", "-h"] {
        let scratch = Scratch::new();

        let run = shell_in(
            scratch.path(),
            &format!("ulimit -f 0; exec \"$VERTEX\" {flag} >usage.txt"),
        );

        assert_usage_too_large(&run, flag);
        assert_eq!(
            fs::read(scratch.join("usage.txt")).expect("usage.txt"),
            b"",
            "{flag}"
        );
        assert_eq!(scratch.listing(), [("usage.txt".into(), 'f')], "{flag}");
    }
}

#[test]
fn test_5_help_appended_to_a_file_at_the_limit_is_status_2_and_the_file_unchanged() {
    require_sigxfsz_at_its_default();
    let full = vec![b'x'; usize::try_from(block()).expect("a block")];
    for flag in ["--help", "-h"] {
        let scratch = Scratch::new();
        scratch.write("big.txt", &full);

        let run = shell_in(
            scratch.path(),
            &format!("ulimit -f 1; exec \"$VERTEX\" {flag} >>big.txt"),
        );

        assert_usage_too_large(&run, &format!("{flag} >>big.txt"));
        assert_eq!(
            fs::read(scratch.join("big.txt")).expect("big.txt"),
            full,
            "{flag}"
        );
    }
}

#[test]
fn test_6_help_after_the_shell_wrote_up_to_the_limit_is_status_2() {
    require_sigxfsz_at_its_default();
    let scratch = Scratch::new();
    let written = 2 * block();

    let run = shell_in(
        scratch.path(),
        &format!("ulimit -f 2; exec >f; printf '%{written}s' ''; exec \"$VERTEX\" --help"),
    );

    assert_usage_too_large(&run, "--help after the shell's own writes");
    let f = fs::read(scratch.join("f")).expect("f");
    assert_eq!(u64::try_from(f.len()).expect("a length"), written);
    assert!(
        f.iter().all(|byte| *byte == b' '),
        "only the shell's spaces in f"
    );
}

#[test]
fn test_7_help_into_a_larger_file_at_offset_0_is_written() {
    // A guard: the limit is on where a write starts, not on a file's size.
    let length = usize::try_from(2 * block()).expect("a length");
    let scratch = Scratch::new();
    scratch.write("big.txt", vec![b'x'; length]);

    let run = shell_in(
        scratch.path(),
        "ulimit -f 1; exec \"$VERTEX\" --help 1<>big.txt",
    );

    run.assert_success("--help 1<>big.txt");
    let big = fs::read(scratch.join("big.txt")).expect("big.txt");
    assert_eq!(big.len(), length);
    assert_eq!(&big[..PRESENT_USAGE.len()], PRESENT_USAGE.as_bytes());
    assert!(big[PRESENT_USAGE.len()..].iter().all(|byte| *byte == b'x'));
}

#[test]
fn test_8_help_into_a_pipe_or_dev_null_under_limit_0_is_status_0() {
    // A guard: only regular files are limited.
    let scratch = Scratch::new();

    let piped = shell_in(scratch.path(), "ulimit -f 0; exec \"$VERTEX\" --help");
    let discarded = shell_in(
        scratch.path(),
        "ulimit -f 0; exec \"$VERTEX\" --help >/dev/null",
    );

    assert_eq!((piped.status, piped.signal), (Some(0), None), "{piped:?}");
    assert_eq!(piped.stdout, PRESENT_USAGE.as_bytes());
    assert!(piped.stderr.is_empty(), "{piped:?}");
    discarded.assert_success("--help >/dev/null");
    assert!(scratch.listing().is_empty());
}

#[test]
fn test_9_check_of_a_rejected_source_with_standard_error_a_file_under_limit_0_is_status_1() {
    require_sigxfsz_at_its_default();
    let scratch = Scratch::new();
    scratch.write("bad.vtx", INVALID_TOKEN);

    let run = shell_in(
        scratch.path(),
        "ulimit -f 0; exec \"$VERTEX\" check bad.vtx 2>err",
    );

    assert_quiet(&run, REJECTED, &scratch, "check bad.vtx 2>err");
}

#[test]
fn test_10_build_of_a_rejected_source_with_standard_error_a_file_under_limit_0_is_status_1() {
    require_sigxfsz_at_its_default();
    let scratch = Scratch::new();
    scratch.write("bad.vtx", INVALID_TOKEN);

    let run = shell_in(
        scratch.path(),
        "ulimit -f 0; exec \"$VERTEX\" build bad.vtx -o out 2>err",
    );

    assert_quiet(&run, REJECTED, &scratch, "build bad.vtx 2>err");
    assert_eq!(
        scratch.listing(),
        [("bad.vtx".into(), 'f'), ("err".into(), 'f')]
    );
}

#[test]
fn test_11_a_usage_error_with_standard_error_a_file_under_limit_0_is_status_2() {
    require_sigxfsz_at_its_default();
    let scratch = Scratch::new();

    let run = shell_in(scratch.path(), "ulimit -f 0; exec \"$VERTEX\" frob 2>err");

    assert_quiet(&run, USAGE_OR_IO, &scratch, "frob 2>err");
}

#[test]
fn no_arguments_with_standard_error_a_file_under_limit_0_is_status_2() {
    // A call made only when there are arguments is caught here by behaviour
    // and not only by the check on the start of `main` (the mutation check
    // of pull request #61).
    require_sigxfsz_at_its_default();
    let scratch = Scratch::new();

    let run = shell_in(scratch.path(), "ulimit -f 0; exec \"$VERTEX\" 2>err");

    assert_quiet(&run, USAGE_OR_IO, &scratch, "no arguments, 2>err");
}

#[test]
fn test_12_fifty_diagnostics_under_a_limit_of_one_block_are_status_1_and_its_first_bytes() {
    require_sigxfsz_at_its_default();
    let scratch = Scratch::new();
    scratch.write("many.vtx", "@\n".repeat(50));
    let unlimited = run_in(scratch.path(), ["check", "many.vtx"]);
    let block = usize::try_from(block()).expect("a block");
    assert!(
        unlimited.stderr.len() > block,
        "{} bytes of diagnostics",
        unlimited.stderr.len()
    );

    let run = shell_in(
        scratch.path(),
        "ulimit -f 1; exec \"$VERTEX\" check many.vtx 2>err",
    );

    run.assert_status(REJECTED, "check many.vtx 2>err");
    assert!(run.stderr.is_empty(), "{:?}", run.lines());
    assert_eq!(
        fs::read(scratch.join("err")).expect("err"),
        &unlimited.stderr[..block]
    );
}

#[test]
fn test_13_a_diagnostic_appended_to_a_file_at_the_limit_is_status_1_and_the_file_unchanged() {
    require_sigxfsz_at_its_default();
    let scratch = Scratch::new();
    scratch.write("bad.vtx", INVALID_TOKEN);
    let full = vec![b'x'; usize::try_from(block()).expect("a block")];
    scratch.write("err", &full);

    let run = shell_in(
        scratch.path(),
        "ulimit -f 1; exec \"$VERTEX\" check bad.vtx 2>>err",
    );

    run.assert_status(REJECTED, "check bad.vtx 2>>err");
    assert!(run.stderr.is_empty(), "{:?}", run.lines());
    assert_eq!(fs::read(scratch.join("err")).expect("err"), full);
}

#[test]
fn test_14_build_with_standard_error_a_file_under_limit_0_is_status_2_and_leaves_nothing() {
    require_sigxfsz_at_its_default();
    let scratch = with_an_old_output();
    scratch.write("err", b"");
    let before = scratch.listing();

    let run = shell_in(
        scratch.path(),
        "ulimit -f 0; exec \"$VERTEX\" build a.vtx -o out 2>err",
    );

    assert_quiet(&run, USAGE_OR_IO, &scratch, "build a.vtx -o out 2>err");
    assert_eq!(scratch.listing(), before);
    assert_eq!(
        fs::read(scratch.join("out")).expect("out"),
        b"the old output"
    );
}

/// A scratch directory with `a.vtx`, `out`, an old output, and `vertex`, a
/// copy of the command at mode 0111: the process cannot read its own file
/// and is not dumpable (F1 of ADR-0011's review).
fn with_an_execute_only_copy() -> Scratch {
    let scratch = with_an_old_output();
    let copy = scratch.join("vertex");
    copy_while_none_starts(Path::new(env!("CARGO_BIN_EXE_vertex")), &copy);
    fs::set_permissions(&copy, fs::Permissions::from_mode(0o111)).expect("chmod 0111");
    scratch
}

#[test]
fn test_15a_an_execute_only_copy_of_the_command_builds_with_no_limit() {
    // A guard: today's outcome too.
    let scratch = with_an_execute_only_copy();

    let run = shell_in(scratch.path(), "exec ./vertex build a.vtx -o out");

    run.assert_success("an execute-only copy, no limit");
    assert_eq!(execute(&scratch.join("out")), Some(7));
}

#[test]
fn test_15b_an_execute_only_copy_of_the_command_under_limit_0_is_status_2() {
    require_sigxfsz_at_its_default();
    let scratch = with_an_execute_only_copy();
    let before = scratch.listing();

    let run = shell_in(
        scratch.path(),
        "ulimit -f 0; exec ./vertex build a.vtx -o out",
    );

    assert_output_too_large(&run, "an execute-only copy under ulimit -f 0");
    assert_eq!(scratch.listing(), before);
    assert_eq!(
        fs::read(scratch.join("out")).expect("out"),
        b"the old output"
    );
}

/// Whether `status` says SIGXFSZ is ignored: bit 24 of `SigIgn`.
fn sigxfsz_ignored(status: &str) -> bool {
    mask_of(status, "SigIgn").is_some_and(|mask| mask & SIGXFSZ_BIT != 0)
}

/// Whether bit 24 of `SigIgn` of process `pid` is set within ten seconds.
fn ignores_sigxfsz_soon(pid: u32) -> bool {
    let started = Instant::now();
    while started.elapsed() < Duration::from_secs(10) {
        let status = fs::read_to_string(format!("/proc/{pid}/status")).unwrap_or_default();
        if sigxfsz_ignored(&status) {
            return true;
        }
        std::thread::sleep(Duration::from_millis(1));
    }
    false
}

#[test]
fn a_sigxfsz_sent_by_another_process_is_ignored() {
    // The command reads its source from a FIFO, so it waits for a writer.
    // Once bit 24 of its SigIgn is set, the call has been made; the signal
    // is sent only then, so nothing here depends on timing. Without the
    // call the bit is never set, and the wait's bound fails the test.
    require_sigxfsz_at_its_default();
    let scratch = Scratch::new();
    scratch.write("a.vtx", RETURNS_7);
    scratch.fifo("src.fifo");
    let mut child = forking(|| {
        vertex()
            .args(["check", "src.fifo"])
            .current_dir(scratch.path())
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
    })
    .expect("vertex starts");
    let pid = child.id();
    if !ignores_sigxfsz_soon(pid) {
        let _ = child.kill();
        let _ = child.wait();
        panic!(
            "vertex check src.fifo did not ignore SIGXFSZ: bit 24 of SigIgn in /proc/{pid}/status was not set within 10 s"
        );
    }

    let sent = shell_in(scratch.path(), &format!("kill -s XFSZ {pid}"));
    let written = shell_in(
        scratch.path(),
        "exec timeout 10 sh -c 'exec cat a.vtx >src.fifo'",
    );
    let status = wait_at_most(&mut child, Duration::from_secs(10), "vertex check src.fifo");

    assert_eq!(sent.status, Some(0), "kill: {sent:?}");
    assert_eq!(
        written.status,
        Some(0),
        "the source written into the FIFO: {written:?}"
    );
    let mut stderr = Vec::new();
    if let Some(mut pipe) = child.stderr.take() {
        pipe.read_to_end(&mut stderr).expect("standard error");
    }
    assert_eq!(status, Some(0), "{}", String::from_utf8_lossy(&stderr));
    assert!(stderr.is_empty(), "{}", String::from_utf8_lossy(&stderr));
}

/// A status with `SigIgn` and `SigBlk` as given, among other lines.
fn status_with(ignored: &str, blocked: &str) -> String {
    format!(
        "Name:\tvertex\nSigQ:\t0/127\nSigPnd:\t0000000000000000\nSigBlk:\t{blocked}\n\
         SigIgn:\t{ignored}\nSigCgt:\t0000000000000000\n"
    )
}

#[test]
fn the_guard_passes_only_when_sigxfsz_is_neither_ignored_nor_blocked() {
    let clear = "0000000000000000";
    let bit_24 = "0000000001000000";
    let bits_23_and_25 = "0000000002800000";
    let all = "ffffffffffffffff";

    assert_eq!(sigxfsz_not_at_its_default(&status_with(clear, clear)), None);
    assert_eq!(
        sigxfsz_not_at_its_default(&status_with(bits_23_and_25, bits_23_and_25)),
        None
    );
    let ignored = sigxfsz_not_at_its_default(&status_with(bit_24, clear));
    assert!(
        ignored.as_deref().is_some_and(|why| why.contains("SigIgn")),
        "{ignored:?}"
    );
    let blocked = sigxfsz_not_at_its_default(&status_with(clear, bit_24));
    assert!(
        blocked.as_deref().is_some_and(|why| why.contains("SigBlk")),
        "{blocked:?}"
    );
    assert!(sigxfsz_not_at_its_default(&status_with(all, all)).is_some());
    assert!(sigxfsz_not_at_its_default(&status_with(bit_24, bit_24)).is_some());
}

#[test]
#[should_panic(expected = "SIGXFSZ in SigBlk (0000000001000000) in ")]
fn the_guard_fails_the_test_when_sigxfsz_is_blocked() {
    require_sigxfsz_at_its_default_in(&status_with("0000000000000000", "0000000001000000"));
}

#[test]
#[should_panic(expected = "SIGXFSZ in SigIgn (0000000001000000) in ")]
fn the_guard_fails_the_test_when_sigxfsz_is_ignored() {
    require_sigxfsz_at_its_default_in(&status_with("0000000001000000", "0000000000000000"));
}

#[test]
#[should_panic(expected = "no SigBlk line in ")]
fn the_guard_fails_the_test_when_a_mask_is_missing() {
    require_sigxfsz_at_its_default_in("Name:\tvertex\nSigIgn:\t0000000000000000\n");
}

#[test]
fn the_guard_lets_the_test_run_when_sigxfsz_is_at_its_default() {
    require_sigxfsz_at_its_default_in(&status_with("0000000002800000", "0000000002800000"));
}

#[test]
fn the_guard_fails_when_a_mask_is_missing() {
    let without_ignored = "Name:\tvertex\nSigBlk:\t0000000000000000\n";
    let without_blocked = "Name:\tvertex\nSigIgn:\t0000000000000000\n";

    let missing = sigxfsz_not_at_its_default(without_ignored);
    assert!(
        missing.as_deref().is_some_and(|why| why.contains("SigIgn")),
        "{missing:?}"
    );
    let missing = sigxfsz_not_at_its_default(without_blocked);
    assert!(
        missing.as_deref().is_some_and(|why| why.contains("SigBlk")),
        "{missing:?}"
    );
    assert!(sigxfsz_not_at_its_default("").is_some());
}

#[test]
fn a_mask_is_found_by_its_whole_name() {
    let status = "SigIgnored:\tffffffffffffffff\nSigIgn:\t0000000001000000\n";

    assert_eq!(mask_of(status, "SigIgn"), Some(SIGXFSZ_BIT));
    assert!(sigxfsz_ignored(status));
    assert!(!sigxfsz_ignored("SigIgn:\t0000000002800000\n"));
    assert!(!sigxfsz_ignored("SigBlk:\t0000000001000000\n"));
}

#[test]
fn the_guard_reads_bit_24_of_each_mask() {
    let status = "Name:\tx\nSigBlk:\t0000000000000000\nSigIgn:\t0000000001001000\n";
    assert_eq!(
        mask_of(status, "SigIgn").map(|mask| mask & SIGXFSZ_BIT),
        Some(SIGXFSZ_BIT)
    );
    assert_eq!(
        mask_of(status, "SigBlk").map(|mask| mask & SIGXFSZ_BIT),
        Some(0)
    );
    assert_eq!(mask_of(status, "SigCgt"), None);
}
