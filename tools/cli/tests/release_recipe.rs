//! What `orchestration/release-build.sh` does around Cargo (ADR-0015,
//! condition 2): what it starts, with which arguments and environment, when
//! it refuses, and what it prints. The official command is what this script
//! says it is, so a script that skips a step must not pass.
//!
//! Each case runs a copy of the script in a tree of its own. In place of
//! `check_before_cargo.sh`, `cargo`, `rustc`, `cc`, `git`, `readelf`,
//! `sha256sum` and `rm` it finds stand-ins, so nothing is built, nothing is
//! fetched and each of them can fail. The last two do what the system's do
//! otherwise. What `--check` finds in a real file is for `release_check.rs`,
//! and what the real recipe builds is for `orchestration/checks.sh`.
//!
//! The expectations were written by hand, from the script's own header and
//! ADR-0015, before the first run.

mod common;

use common::{Run, Scratch, copy_while_none_starts, output_of};
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::Command;

/// Every stand-in: one script, which acts by the name it is started under.
///
/// It notes the call and the environment of each of Cargo's commands, and
/// does what the case says:
/// `$top/case` may set any of the words below. An executable is a file that
/// holds the word `good`, or another for one that is not entered at
/// `vertex_entry`. Only `put` touches it, so that an older one stays where
/// the script leaves it. `hash` is what gives the digest of standard input,
/// and `$n` counts the digests asked for. `arrange` changes the case's
/// directory before the script has looked at it, and `remove` is what `rm`
/// does. When Cargo starts to build, `$top/left` gets every file under
/// `target/`. What a stand-in says itself begins with `stand-in:`.
const STAND_IN: &str = r#"#!/bin/sh
name=${0##*/}
top=$(cd "${0%/*}/.." && pwd)
[ "$name" != check_before_cargo.sh ] || top=${top%/tree}
file() { echo "     Running tests/$1.rs (target/debug/deps/$1-0123456789abcdef)"; }
unit() { echo "     Running unittests src/main.rs (target/debug/deps/vertex-0123456789abcdef)"; }
put() { mkdir -p "${built%/*}" && echo "$1" >"$built"; }
said() { echo "command under test: ${1:-$VERTEX_COMMAND}"; }
refuses=0 arrange=: remove='rm "$@"' build='put good' build_status=0 lint_status=0 version_status=0 git_status=0
changes='' library=$top/libc.a hash=sha256sum comment_status=0
comment='  [     0]  GCC: one\n  [     9]  Linker: two\n'
tests='file internal; file release_recipe; file help; said; file usage; echo "test a ... $(said)"'
. "$top/case"
case $name in
git | readelf | sha256sum | rm) ;;
*) echo "$name $*" >>"$top/calls" ;;
esac
case "$name $1" in
"check_before_cargo.sh "*)
    echo "stand-in: before cargo"
    eval "$arrange"
    exit "$refuses"
    ;;
"cargo --version" | "rustc --version")
    echo "$name 1.2.3 (stand-in)"
    exit "$version_status"
    ;;
"cargo "*) env | grep -v -E '^(PWD|OLDPWD|SHLVL|_)=' | sort >"$top/environment-$1" ;;
esac
case "$name $1" in
"rm "*) PATH=/usr/bin:/bin && eval "$remove" ;;
"cargo build")
    echo "stand-in: builds"
    (cd "$top/tree/target" 2>/dev/null && find * ! -type d | sort) >"$top/left"
    case " $* " in *" --release "*) profile=release ;; *) profile=debug ;; esac
    built=$top/tree/target/x86_64-unknown-linux-gnu/$profile/vertex
    eval "$build"
    exit "$build_status"
    ;;
"cargo test") eval "$tests" ;;
"cargo clippy")
    echo "stand-in: lints"
    exit "$lint_status"
    ;;
"cc "*) echo "$library" ;;
"git rev-parse") echo 0123456789abcdef0123456789abcdef01234567 && exit "$git_status" ;;
"git status") printf '%b' "$changes" ;;
"readelf -p") printf "$comment" && exit "$comment_status" ;;
"readelf -sW") echo '     7: 0000000000001234   311 FUNC    GLOBAL HIDDEN    14 vertex_entry' ;;
"readelf -hW")
    for last; do :; done
    start=0x1000
    [ "$(cat "$last")" != good ] || start=0x1234
    echo '  Class:                             ELF64'
    echo '  Type:                              DYN (Position-Independent Executable file)'
    echo '  Machine:                           Advanced Micro Devices X86-64'
    echo "  Entry point address:               $start"
    ;;
"sha256sum "*)
    echo asked >>"$top/digests"
    n=$(wc -l <"$top/digests")
    PATH=/usr/bin:/bin
    eval "$hash"
    ;;
esac
"#;

/// The SHA-256 of `good` and a line feed, by `sha256sum`.
const GOOD: &str = "106675dc1490d5cdd6d1f0410731316ce93fc964c6cf6726e2b0d53e19688feb";
/// The line in the stand-in for `libc.a`, and the SHA-256 of that file.
const LIBRARY: &str = "GNU C Library (stand-in) stable release version 1.2";
const LIBRARY_SHA: &str = "965bbb6dcc7cb9ea625930f41fdbf933bfe03995f964c43f15584e41483b4687";

/// The flags of the static build, and those that also set the entry.
const STATIC: &str = "-C target-feature=+crt-static";
const FLAGS: &str = "-C target-feature=+crt-static -C link-arg=-Wl,-e,vertex_entry";

/// The calls of a run, in order, one to a line.
const BEFORE: &str = "check_before_cargo.sh \n";
const CC: &str = "cc -print-file-name=libc.a\n";
const BUILD: &str =
    "cargo build --locked --target x86_64-unknown-linux-gnu -p vertex-cli --bin vertex";
const TEST: &str = "cargo test -p vertex-cli --locked --no-fail-fast\n";
const LINT: &str = "cargo clippy --target x86_64-unknown-linux-gnu --workspace --all-targets --locked -- -D warnings\n";

/// What earlier builds left under `target/`, for the host and for the target:
/// a library that Cargo would link again when it takes it for fresh by the
/// times of its sources, and an executable linked with an older C library.
const LEFT: [&str; 8] = [
    "debug/build/older.rlib",
    "debug/vertex",
    "release/build/older.rlib",
    "release/vertex",
    "x86_64-unknown-linux-gnu/debug/build/older.rlib",
    "x86_64-unknown-linux-gnu/debug/vertex",
    "x86_64-unknown-linux-gnu/release/build/older.rlib",
    "x86_64-unknown-linux-gnu/release/vertex",
];

/// One run of the script. In its texts `{top}` is the case's directory and
/// `{given}` the file in it that the `--test` cases name.
struct Case {
    what: &'static str,
    arguments: &'static str,
    /// What the stand-ins do otherwise than well.
    stand_ins: &'static str,
    status: i32,
    out: String,
    /// Standard error, without what the stand-ins say.
    err: &'static str,
    calls: String,
}

/// What the script did.
struct Done {
    run: Run,
    top: PathBuf,
    calls: String,
    _scratch: Scratch,
}

impl Done {
    /// The environment that `cargo COMMAND` was given.
    fn environment(&self, command: &str) -> Vec<String> {
        fs::read_to_string(self.top.join(format!("environment-{command}")))
            .unwrap_or_else(|error| panic!("cargo {command} was not started: {error}"))
            .lines()
            .map(str::to_owned)
            .collect()
    }

    /// What earlier builds left in the checkout `tree` and is there still.
    fn kept(&self, tree: &str) -> Vec<&'static str> {
        let target = self.top.join(tree).join("target");
        let mut kept = LEFT.to_vec();
        kept.retain(|file| target.join(file).is_file());
        kept
    }
}

/// Runs the script on `arguments`, from a directory that is not the tree's,
/// with what earlier builds left in place and an environment full of what
/// must not reach the build. Every path has a space in it: the script removes
/// a directory, and a name that the shell split would be another's.
fn done(arguments: &str, stand_ins: &str) -> Done {
    done_in("tree", arguments, stand_ins)
}

/// The same in a checkout of another name, beside the one named `tree`.
fn done_in(checkout: &str, arguments: &str, stand_ins: &str) -> Done {
    let scratch = Scratch::new();
    let top = fs::canonicalize(scratch.directory("a case")).expect("the scratch directory");
    let write = |name: &str, text: &str| fs::write(top.join(name), text).expect("a scratch file");
    for directory in ["bin", "elsewhere"] {
        fs::create_dir_all(top.join(directory)).expect("a directory");
    }
    write("case", stand_ins);
    write("calls", "");
    write("libc.a", &format!("{LIBRARY}\n"));
    write("unnamed.a", "an archive\n");
    write("elsewhere/vertex", "good\n");
    write("elsewhere/wrong", "wrong\n");
    write("stand-in", STAND_IN);
    let mode = fs::Permissions::from_mode(0o755);
    fs::set_permissions(top.join("stand-in"), mode).expect("an executable file");
    for name in [
        "bin/cargo",
        "bin/rustc",
        "bin/cc",
        "bin/git",
        "bin/readelf",
        "bin/sha256sum",
        "bin/rm",
    ] {
        copy_while_none_starts(&top.join("stand-in"), &top.join(name));
    }
    let script = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../orchestration/release-build.sh");
    for tree in ["tree", checkout] {
        for file in LEFT.map(|file| format!("{tree}/target/{file}")) {
            let directory = top.join(&file);
            fs::create_dir_all(directory.parent().expect("a parent")).expect("a directory");
            write(&file, "good\n");
        }
        let orchestration = top.join(tree).join("orchestration");
        fs::create_dir_all(&orchestration).expect("a directory");
        let check = orchestration.join("check_before_cargo.sh");
        copy_while_none_starts(&top.join("stand-in"), &check);
        copy_while_none_starts(&script, &orchestration.join("release-build.sh"));
    }

    let run = Run::of(output_of(
        Command::new(top.join(checkout).join("orchestration/release-build.sh"))
            .args(
                arguments
                    .split_whitespace()
                    .map(|word| word.replace("{top}", &top.display().to_string())),
            )
            .current_dir(top.join("elsewhere"))
            .env_clear()
            .env("PATH", format!("{}/bin:/usr/bin:/bin", top.display()))
            .envs([
                ("HOME", "/home"),
                ("TMPDIR", "/tmp"),
                ("CARGO_HOME", "/cargo"),
                ("RUSTUP_HOME", "/rustup"),
                ("RUSTUP_TOOLCHAIN", "1.2.3"),
                ("CARGO_BUILD_JOBS", "4"),
                ("LC_ALL", "C.UTF-8"),
                ("RUSTFLAGS", "-C opt-level=0"),
                ("CARGO_ENCODED_RUSTFLAGS", "-Cdebuginfo=2"),
                ("CARGO_BUILD_TARGET", "another"),
                ("CARGO_PROFILE_RELEASE_OPT_LEVEL", "0"),
                ("CARGO_TARGET_DIR", "/another"),
                ("RUSTC_WRAPPER", "/bin/false"),
                ("VERTEX_COMMAND", "/another"),
            ]),
    ));

    let read = |name: &str| fs::read_to_string(top.join(name)).expect("what a stand-in noted");
    Done {
        run,
        calls: read("calls"),
        top,
        _scratch: scratch,
    }
}

/// Runs each case and requires what it says, whole.
fn hold(cases: &[Case]) {
    for case in cases {
        let done = done(case.arguments, case.stand_ins);
        let top = done.top.display().to_string();
        let fill = |text: &str| {
            text.replace("{given}", "{top}/elsewhere/vertex")
                .replace("{top}", &top)
        };
        let err: String = done
            .run
            .lines()
            .iter()
            .filter(|line| !line.starts_with("stand-in: "))
            .map(|line| format!("{line}\n"))
            .collect();
        let found = (
            done.run.status,
            String::from_utf8_lossy(&done.run.stdout).into_owned(),
            err,
            done.calls,
        );
        let wanted = (
            Some(case.status),
            fill(&case.out),
            fill(case.err),
            fill(&case.calls),
        );
        assert_eq!(found, wanted, "{}", case.what);
    }
}

/// What a build of `profile` prints, with `changed` after the revision.
fn built(profile: &str, changed: &str) -> String {
    let file = format!("{{top}}/tree/target/x86_64-unknown-linux-gnu/{profile}/vertex");
    let release = if profile == "release" {
        " --release"
    } else {
        ""
    };
    format!(
        "executable: {file}\n\
         sha-256: {GOOD}\n\
         revision: 0123456789abcdef0123456789abcdef01234567{changed}\n\
         profile: {profile}\n\
         toolchain: rustc 1.2.3 (stand-in); cargo 1.2.3 (stand-in)\n\
         linker: GCC: one; Linker: two\n\
         C library: {LIBRARY}; {{top}}/libc.a, sha-256 {LIBRARY_SHA}\n\
         flags: RUSTFLAGS=\"{FLAGS}\" {BUILD}{release}\n\
         check: {file}: linked statically, and entered at vertex_entry, 0x1234\n"
    )
}

/// The calls of a release build up to Cargo's, and those after it.
fn calls_to_build() -> String {
    format!("{BEFORE}{CC}{BUILD} --release\n")
}
const VERSIONS: &str = "cargo --version\nrustc --version\n";

#[test]
fn a_build_is_printed_whole_or_refused() {
    let case = |what, stand_ins, err, calls| Case {
        what,
        arguments: "release",
        stand_ins,
        status: 1,
        out: String::new(),
        err,
        calls,
    };
    let good = |what, arguments, stand_ins, out, calls| Case {
        what,
        arguments,
        stand_ins,
        status: 0,
        out,
        err: "",
        calls,
    };
    hold(&[
        good(
            "no word is the release profile",
            "",
            "",
            built("release", ""),
            calls_to_build() + VERSIONS,
        ),
        good(
            "release",
            "release",
            "",
            built("release", ""),
            calls_to_build() + VERSIONS,
        ),
        good(
            "debug",
            "debug",
            "",
            built("debug", ""),
            format!("{BEFORE}{CC}{BUILD}\n{VERSIONS}"),
        ),
        good(
            "a checkout that never built",
            "release",
            r#"arrange='rm -r "$top/tree/target"'"#,
            built("release", ""),
            calls_to_build() + VERSIONS,
        ),
        good(
            "a plain file where the directory to be removed would be",
            "release",
            r#"at=$top/tree/target/x86_64-unknown-linux-gnu/release arrange='rm -r "$at"; echo a file >"$at"'"#,
            built("release", ""),
            calls_to_build() + VERSIONS,
        ),
        good(
            "files that are not committed",
            "",
            r"changes=' M a\n?? b\n'",
            built(
                "release",
                " with 2 uncommitted or untracked file(s): NOT the revision alone",
            ),
            calls_to_build() + VERSIONS,
        ),
        case(
            "a checkout that check_before_cargo.sh refuses",
            "refuses=1",
            "release build: orchestration/check_before_cargo.sh refuses this checkout\n",
            BEFORE.to_owned(),
        ),
        case(
            "no static C library: cc gives back the name alone",
            "library=libc.a",
            "release build: cc finds no libc.a: the C library's static archive is needed (Debian and Ubuntu: libc6-dev)\n",
            format!("{BEFORE}{CC}"),
        ),
        case(
            "a C library that does not name its version",
            "library=$top/unnamed.a",
            "release build: {top}/unnamed.a does not name its version\n",
            format!("{BEFORE}{CC}"),
        ),
        case(
            "a C library whose digest cannot be computed",
            "hash='echo stand-in: cannot read >&2; exit 1'",
            "release build: sha256sum fails on {top}/libc.a\n",
            format!("{BEFORE}{CC}"),
        ),
        case(
            "what an earlier build left cannot be removed, and could be linked again",
            "remove='exit 1'",
            "release build: {top}/tree/target/x86_64-unknown-linux-gnu/release cannot be removed\n",
            format!("{BEFORE}{CC}"),
        ),
        case(
            "a symbolic link that leads nowhere",
            r#"arrange='cd "$top/tree" && rm -r target && ln -s nowhere target'"#,
            "release build: {top}/tree/target is a symbolic link, and nothing is removed through one\n",
            format!("{BEFORE}{CC}"),
        ),
        case(
            "a Cargo that fails, with an executable there",
            "build_status=101",
            "release build: cargo build failed\n",
            calls_to_build(),
        ),
        case(
            "a Cargo that builds nothing, where an older executable was",
            "build=:",
            "check: {top}/tree/target/x86_64-unknown-linux-gnu/release/vertex: not a regular file\n",
            calls_to_build(),
        ),
        case(
            "an executable entered elsewhere",
            "build='put wrong'",
            "check: {top}/tree/target/x86_64-unknown-linux-gnu/release/vertex: its entry address is 0x1000, and vertex_entry is at 0x1234\n",
            calls_to_build(),
        ),
        case(
            "an executable whose digest cannot be computed",
            "hash='[ $n -ne 2 ] && sha256sum'",
            "release build: sha256sum fails on {top}/tree/target/x86_64-unknown-linux-gnu/release/vertex\n",
            calls_to_build(),
        ),
        case(
            "a sha256sum that fails after it gave a digest",
            "hash='sha256sum; [ $n -ne 2 ]'",
            "release build: sha256sum fails on {top}/tree/target/x86_64-unknown-linux-gnu/release/vertex\n",
            calls_to_build(),
        ),
        case(
            "a sha256sum that gives nothing and no failure",
            "hash=:",
            "release build: sha256sum gives no digest of {top}/libc.a\n",
            format!("{BEFORE}{CC}"),
        ),
        case(
            "a digest that is too short",
            "hash='sha256sum | cut -c 2-'",
            "release build: sha256sum gives no digest of {top}/libc.a\n",
            format!("{BEFORE}{CC}"),
        ),
        case(
            "a digest that is not in hexadecimal",
            "hash='sha256sum | tr 0-9 g'",
            "release build: sha256sum gives no digest of {top}/libc.a\n",
            format!("{BEFORE}{CC}"),
        ),
        case(
            "an executable that names no linker",
            "comment='  [     0]  another: one\\n'",
            "release build: {top}/tree/target/x86_64-unknown-linux-gnu/release/vertex does not name its linker\n",
            calls_to_build(),
        ),
        case(
            "a readelf that fails after it named the linker",
            "comment_status=1",
            "release build: readelf fails on {top}/tree/target/x86_64-unknown-linux-gnu/release/vertex\n",
            calls_to_build(),
        ),
        case(
            "a revision that git cannot tell",
            "git_status=128",
            "release build: git cannot tell the revision\n",
            calls_to_build(),
        ),
        case(
            "a Cargo without a version",
            "version_status=1",
            "release build: cargo or rustc does not say its version\n",
            calls_to_build() + "cargo --version\n",
        ),
    ]);
}

#[test]
fn a_build_starts_without_what_earlier_ones_left_for_its_target_and_profile() {
    // And with all the rest: the other profile's, and the host's.
    for profile in ["release", "debug"] {
        let removed = format!("x86_64-unknown-linux-gnu/{profile}/");
        let mut wanted = LEFT.to_vec();
        wanted.retain(|file| !file.starts_with(&removed));
        let done = done(profile, "");
        let left = fs::read_to_string(done.top.join("left")).expect("cargo build was started");
        assert_eq!(left.lines().collect::<Vec<_>>(), wanted, "{profile}");
    }
}

#[test]
fn nothing_is_removed_through_a_symbolic_link() {
    for link in [
        "tree/target",
        "tree/target/x86_64-unknown-linux-gnu",
        "tree/target/x86_64-unknown-linux-gnu/release",
    ] {
        let done = done(
            "release",
            &format!("arrange='cd \"$top\" && mv {link} away && ln -s \"$top/away\" {link}'"),
        );
        let wanted = format!(
            "stand-in: before cargo\nrelease build: {}/{link} is a symbolic link, and nothing is removed through one",
            done.top.display()
        );
        assert_eq!(done.run.lines().join("\n"), wanted);
        assert_eq!(done.run.status, Some(1), "{link}");
        assert_eq!(done.calls, format!("{BEFORE}{CC}"), "{link}");
        // Found through the link, so that the link is still there too.
        assert_eq!(done.kept("tree"), LEFT, "{link}");
    }
}

#[test]
fn a_checkout_with_a_line_break_in_its_path_is_refused_and_its_neighbour_left_alone() {
    // `$(pwd)` gives the first one's path as that of its neighbour, `tree`.
    for checkout in ["tree\n", "tr\nee"] {
        for arguments in ["release", "debug", "--lint", "--test vertex"] {
            let done = done_in(checkout, arguments, "");
            let what = format!("{arguments} in {checkout:?}");
            assert_eq!(done.kept("tree"), LEFT, "the neighbour's, {what}");
            assert_eq!(done.kept(checkout), LEFT, "its own, {what}");
            assert_eq!(done.calls, "", "{what}");
            assert_eq!(
                done.run.lines(),
                [
                    "release build: the path of this checkout has a line break in it, and the recipe works in no such place"
                ],
                "{what}"
            );
            assert_eq!(
                (done.run.status, done.run.stdout),
                (Some(1), vec![]),
                "{what}"
            );
        }
        // It enters no checkout.
        let done = done_in(checkout, "--check vertex", "");
        assert_eq!(done.run.status, Some(0), "--check in {checkout:?}");
    }
}

/// Requires that `cargo COMMAND` was given exactly this environment, with
/// `flags`.
fn assert_environment(done: &Done, command: &str, flags: &str) {
    let top = done.top.display();
    let wanted = [
        format!("CARGO_BUILD_BUILD_DIR={top}/tree/target"),
        "CARGO_BUILD_JOBS=4".to_owned(),
        "CARGO_HOME=/cargo".to_owned(),
        format!("CARGO_TARGET_DIR={top}/tree/target"),
        "HOME=/home".to_owned(),
        "LC_ALL=C".to_owned(),
        format!("PATH={top}/bin:/usr/bin:/bin"),
        format!("RUSTFLAGS={flags}"),
        "RUSTUP_HOME=/rustup".to_owned(),
        "RUSTUP_TOOLCHAIN=1.2.3".to_owned(),
        "TMPDIR=/tmp".to_owned(),
    ];
    assert_eq!(done.environment(command), wanted, "cargo {command}");
}

#[test]
fn a_build_and_the_lint_take_no_flag_and_no_setting_of_the_caller() {
    for profile in ["release", "debug"] {
        assert_environment(&done(profile, ""), "build", FLAGS);
    }
    assert_environment(&done("--lint", ""), "clippy", STATIC);
}

#[test]
fn the_lint_refuses_warnings_and_a_refused_checkout() {
    let case = |what, stand_ins, status, err, calls: String| Case {
        what,
        arguments: "--lint",
        stand_ins,
        status,
        out: String::new(),
        err,
        calls,
    };
    // The script leaves Clippy's output where Clippy puts it: the stand-in's
    // one line, on standard output.
    let mut cases = [
        case("nothing found", "", 0, "", format!("{BEFORE}{LINT}")),
        case(
            "a warning",
            "lint_status=101",
            1,
            "release build: clippy refuses the static build\n",
            format!("{BEFORE}{LINT}"),
        ),
        case(
            "a checkout that check_before_cargo.sh refuses",
            "refuses=1",
            1,
            "release build: orchestration/check_before_cargo.sh refuses this checkout\n",
            BEFORE.to_owned(),
        ),
    ];
    for case in &mut cases[..2] {
        case.out = "stand-in: lints\n".to_owned();
    }
    hold(&cases);
}

/// What `--test` prints first, of a file it takes.
const TAKEN: &str = "check: {given}: linked statically, and entered at vertex_entry, 0x1234\n";

/// The lines Cargo prints of a test file, and of the unit tests.
fn running(name: &str) -> String {
    format!("     Running tests/{name}.rs (target/debug/deps/{name}-0123456789abcdef)\n")
}
const UNIT_TESTS: &str =
    "     Running unittests src/main.rs (target/debug/deps/vertex-0123456789abcdef)\n";
const SAID: &str = "command under test: {given}\n";

/// The transcript of the stand-in's tests, unless the case says another.
fn transcript() -> String {
    [
        &running("internal"),
        &running("release_recipe"),
        &running("help"),
        SAID,
        &running("usage"),
        "test a ... ",
        SAID,
    ]
    .concat()
}

#[test]
fn the_tests_of_a_file_pass_only_when_every_test_file_started_it() {
    let good = |what, arguments| Case {
        what,
        arguments,
        stand_ins: "",
        status: 0,
        out: format!(
            "{TAKEN}{}tested: {{given}}, sha-256 {GOOD}, 2 of 4 test files started it\n",
            transcript()
        ),
        err: "",
        calls: format!("{BEFORE}{TEST}"),
    };
    let case = |what, stand_ins, transcript: String, err| Case {
        what,
        arguments: "--test vertex",
        stand_ins,
        status: 1,
        out: format!("{TAKEN}{transcript}"),
        err,
        calls: format!("{BEFORE}{TEST}"),
    };
    let refused = |what, arguments, stand_ins, err| Case {
        what,
        arguments,
        stand_ins,
        status: 1,
        out: String::new(),
        err,
        calls: BEFORE.to_owned(),
    };
    let (help, usage) = (running("help"), running("usage"));
    hold(&[
        good("an absolute path", "--test {top}/elsewhere/vertex"),
        good("a path from the caller's directory", "--test vertex"),
        refused(
            "a checkout that check_before_cargo.sh refuses",
            "--test vertex",
            "refuses=1",
            "release build: orchestration/check_before_cargo.sh refuses this checkout\n",
        ),
        refused(
            "a file entered elsewhere",
            "--test wrong",
            "",
            "check: {top}/elsewhere/wrong: its entry address is 0x1000, and vertex_entry is at 0x1234\n",
        ),
        refused(
            "no file",
            "--test missing",
            "",
            "check: {top}/elsewhere/missing: not a regular file\n",
        ),
        case(
            "a test that fails",
            r#"tests="$tests; exit 101""#,
            transcript(),
            "release build: the tests fail against {given}\n",
        ),
        case(
            "a file that changes while it is tested",
            r#"tests="$tests; echo >>\"\$VERTEX_COMMAND\"""#,
            transcript(),
            "release build: {given} changed while it was tested\n",
        ),
        Case {
            calls: BEFORE.to_owned(),
            ..case(
                "a file whose digest cannot be computed, before or after",
                "hash='exit 1'",
                String::new(),
                "release build: sha256sum fails on {given}\n",
            )
        },
        case(
            "a file whose digest cannot be computed after the tests",
            "hash='[ $n -ne 2 ] && sha256sum'",
            transcript(),
            "release build: sha256sum fails on {given}\n",
        ),
        case(
            "a test file that does not say what it started",
            "tests='file help; file usage; said'",
            format!("{help}{usage}{SAID}"),
            "release build: against {given}: tests/help.rs does not say that it started it\n",
        ),
        case(
            "a test file that started another command too",
            "tests='file help; said; file usage; said; said /another'",
            format!("{help}{SAID}{usage}{SAID}command under test: /another\n"),
            "release build: against {given}: another command under test: /another\n",
        ),
        case(
            "a file whose name only begins as the given one's",
            r#"tests='file help; said "$VERTEX_COMMAND.old"; said'"#,
            format!("{help}command under test: {{given}}.old\n{SAID}"),
            "release build: against {given}: another command under test: {given}.old\n",
        ),
        case(
            "the unit tests' line does not count for the test file before them",
            "tests='file help; unit; said; file usage; said'",
            format!("{help}{UNIT_TESTS}{SAID}{usage}{SAID}"),
            "release build: against {given}: tests/help.rs does not say that it started it\n",
        ),
        case(
            "nothing but test files that may be silent",
            "tests='file internal'",
            running("internal"),
            "release build: against {given}: no test started it\n",
        ),
    ]);
}

#[test]
fn the_tests_are_told_the_file_and_write_in_the_same_target_directory() {
    let done = done("--test vertex", "");
    let top = done.top.display();
    let environment = done.environment("test");
    for wanted in [
        format!("VERTEX_COMMAND={top}/elsewhere/vertex"),
        format!("CARGO_TARGET_DIR={top}/tree/target"),
        format!("CARGO_BUILD_BUILD_DIR={top}/tree/target"),
        "CARGO_TERM_COLOR=never".to_owned(),
        "CARGO_TERM_QUIET=false".to_owned(),
    ] {
        assert!(environment.contains(&wanted), "{wanted}: {environment:?}");
    }
}

#[test]
fn two_test_files_may_start_no_command_and_no_other() {
    // Every file of this directory, silent: all but the two must be named.
    let tests = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests");
    let mut names: Vec<String> = fs::read_dir(tests)
        .expect("the tests")
        .map(|entry| entry.expect("an entry").path())
        .filter(|path| path.extension().is_some_and(|extension| extension == "rs"))
        .map(|path| {
            path.file_stem()
                .expect("a name")
                .to_string_lossy()
                .into_owned()
        })
        .collect();
    let calls: String = names.iter().map(|name| format!("file {name}; ")).collect();

    let done = done("--test vertex", &format!("tests='{calls}'"));

    names.retain(|name| !["internal", "release_recipe"].contains(&name.as_str()));
    let err = done.run.lines().join("\n");
    assert_eq!(done.run.status, Some(1), "{err}");
    let mut named: Vec<&str> = err
        .split(['\n', ' '])
        .filter_map(|word| word.strip_prefix("tests/")?.strip_suffix(".rs"))
        .collect();
    named.sort_unstable();
    names.sort_unstable();
    assert_eq!(named, names, "{err}");
}

#[test]
fn any_other_word_is_answered_with_the_usage() {
    let case = |arguments| Case {
        what: arguments,
        arguments,
        stand_ins: "",
        status: 64,
        out: String::new(),
        err: "usage: orchestration/release-build.sh [release|debug]\n\
              usage: orchestration/release-build.sh --check FILE\n\
              usage: orchestration/release-build.sh --test FILE\n\
              usage: orchestration/release-build.sh --lint\n",
        calls: String::new(),
    };
    hold(&[
        case("--check"),
        case("--test"),
        case("--check vertex vertex"),
        case("--test vertex vertex"),
        case("--lint vertex"),
        case("release debug"),
        case("--bogus"),
        case("--help"),
        case("-h"),
    ]);
}
