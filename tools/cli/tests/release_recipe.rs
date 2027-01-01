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
mod recipe;

use recipe::*;
use std::fs;
use std::path::Path;

/// What the recipe says where Git names another top level than its root.
const NOT_THIS_CHECKOUT: &str = "release build: git does not name {top}/tree as its top level, so the revision it tells is not this checkout's\n";

/// What it says where Git fails to tell what is changed.
const NO_CHANGES_TOLD: &str = "release build: git cannot tell what is changed here\n";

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
        good(
            "the revision alone, for which nothing is built",
            "--revision",
            "refuses=1",
            "revision: 0123456789abcdef0123456789abcdef01234567\n".to_owned(),
            String::new(),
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
            r#"arrange='rm -r "$top/tree/target" && ln -s nowhere "$top/tree/target"'"#,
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
            "changes that git cannot tell",
            "changes_status=128",
            NO_CHANGES_TOLD,
            calls_to_build(),
        ),
        case(
            "a git that fails where it says where its objects are",
            "no_path=objects",
            NO_CHANGES_TOLD,
            calls_to_build(),
        ),
        case(
            "a git that fails where it says what the checkout ignores",
            "no_path=info/exclude",
            NO_CHANGES_TOLD,
            calls_to_build(),
        ),
        case(
            "a git that cannot list what it tracks",
            "names_status=128",
            NO_CHANGES_TOLD,
            calls_to_build(),
        ),
        case(
            "a git that cannot take that list",
            "index_status=128",
            NO_CHANGES_TOLD,
            calls_to_build(),
        ),
        case(
            "no place for the repository in which git is asked",
            r#"arrange='rmdir "$top/tmp"'"#,
            "release build: no temporary directory can be made in {top}/tmp, to ask git there what is changed here\n",
            calls_to_build(),
        ),
        case(
            "an older git that cannot tell the revision either",
            "old=1 git_status=128",
            "release build: git cannot tell the revision\n",
            calls_to_build(),
        ),
        case(
            "a git that fails at whatever it is asked about changes",
            "known=128 index_status=128",
            NO_CHANGES_TOLD,
            calls_to_build(),
        ),
        case(
            "a stop while git looks for changes",
            "during='kill -TERM $PPID'",
            "release build: stopped\n",
            calls_to_build(),
        ),
        case(
            "a git that speaks of another checkout",
            "toplevel=$top/elsewhere",
            NOT_THIS_CHECKOUT,
            calls_to_build(),
        ),
        case(
            "a git that speaks of one whose name ends in a line break more",
            "toplevel=\"$toplevel\n\"",
            NOT_THIS_CHECKOUT,
            calls_to_build(),
        ),
        case(
            "a git that fails after it named this checkout",
            "top_status=128",
            NOT_THIS_CHECKOUT,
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
fn a_build_and_the_lint_take_no_flag_and_no_setting_of_the_caller() {
    for profile in ["release", "debug"] {
        let done = done(profile, "");
        assert_environment(&done, "build", FLAGS);
        // Git's too: its variables would name another revision.
        for question in ["show-toplevel", "rev-parse", "version", "git-path", "names"] {
            assert_environment(&done, question, "");
        }
        // And what is changed is asked in a repository that is neither the
        // user's nor the checkout's to set.
        let top = done.top.display();
        let wanted = [
            "GIT_ATTR_NOSYSTEM=1".to_owned(),
            "GIT_CONFIG_NOSYSTEM=1".to_owned(),
            format!("GIT_DIR={top}/tmp/"),
            "GIT_OBJECT_DIRECTORY=.git/objects".to_owned(),
            format!("GIT_WORK_TREE={top}/tree"),
            "LC_ALL=C".to_owned(),
            format!("PATH={top}/bin:/usr/bin:/bin"),
        ];
        for question in ["update-index", "status"] {
            let mut given = done.environment(question);
            for line in &mut given {
                if line.starts_with(&wanted[2]) {
                    line.truncate(wanted[2].len());
                }
            }
            assert_eq!(given, wanted, "{question}");
        }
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
              usage: orchestration/release-build.sh --lint\n\
              usage: orchestration/release-build.sh --revision\n",
        calls: String::new(),
    };
    hold(&[
        case("--check"),
        case("--test"),
        case("--check vertex vertex"),
        case("--test vertex vertex"),
        case("--lint vertex"),
        case("--revision vertex"),
        case("release debug"),
        case("--bogus"),
        case("--help"),
        case("-h"),
    ]);
}
