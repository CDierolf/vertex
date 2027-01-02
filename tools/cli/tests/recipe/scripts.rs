//! In which directory the scripts around the recipe work: the checks, and the
//! recipe where it is given a file or started by a relative path.

use super::{BEFORE, Done, GOOD, TEST, before, copy_while_none_starts, done_by};
use std::fs;
use std::os::unix::fs::symlink;
use std::path::Path;
use std::process::Command;

/// The scripts that read the root of their checkout as the recipe does.
const CHECKS: [&str; 4] = [
    "check_before_cargo.sh",
    "check_doctests.sh",
    "check_sources_test.sh",
    "checks.sh",
];

/// Puts the real checks into the case's checkouts.
pub fn with_the_real_checks(top: &Path, checkouts: &[&str]) {
    let real = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../orchestration");
    for checkout in checkouts {
        let orchestration = top.join(checkout).join("orchestration");
        for check in CHECKS {
            copy_while_none_starts(&real.join(check), &orchestration.join(check));
        }
    }
}

/// What can be seen of a run, whatever the case's directory is called.
pub fn seen(done: &Done) -> (Option<i32>, String, String, &str) {
    let top = done.top.display().to_string();
    let text = |bytes: &[u8]| String::from_utf8_lossy(bytes).replace(&top, "{top}");
    (
        done.run.status,
        text(&done.run.stdout),
        text(&done.run.stderr),
        &done.calls,
    )
}

#[test]
fn a_check_refuses_a_checkout_with_a_line_break_in_its_path() {
    for check in CHECKS {
        for checkout in ["tree\n", "tr\nee"] {
            let done = done_by(checkout, "", |top| {
                with_the_real_checks(top, &["tree", checkout]);
                Command::new(top.join(checkout).join("orchestration").join(check))
            });
            let refusal = format!(
                "{check}: the path of this checkout has a line break in it, and no check works in such a place\n"
            );
            let wanted = (Some(2), String::new(), refusal, "");
            assert_eq!(seen(&done), wanted, "{check} in {checkout:?}");
        }
    }
}

#[test]
fn a_check_that_cannot_enter_its_checkout_looks_at_no_other() {
    for check in CHECKS {
        // Told that it lies elsewhere, from a whole checkout.
        let done = done_by("tree", "", |top| {
            with_the_real_checks(top, &["tree"]);
            let tree = top.join("tree");
            let text = format!("cd '{0}' && . '{0}/orchestration/{check}'", tree.display());
            let mut shell = Command::new("/bin/sh");
            shell.args(["-c", &text]);
            shell.arg(top.join("missing/orchestration").join(check));
            shell
        });
        let (status, out, err, calls) = seen(&done);
        assert_eq!(
            (status, out.as_str(), calls),
            (Some(2), "", ""),
            "{check}: {err}"
        );
        assert!(err.contains("missing"), "{check}: {err}");
    }
}

#[test]
fn a_file_with_a_line_break_in_its_path_is_not_tested_and_neither_is_its_neighbour() {
    for (directory, file) in [("given\n", "vertex"), ("given", "vertex\n")] {
        let done = done_by("tree", "", |top| {
            for directory in ["given", directory] {
                fs::create_dir_all(top.join(directory)).expect("a directory");
                fs::write(top.join(directory).join("vertex"), "good\n").expect("a scratch file");
            }
            fs::write(top.join(directory).join(file), "good\n").expect("a scratch file");
            let mut recipe = Command::new(top.join("tree/orchestration/release-build.sh"));
            recipe.arg("--test").arg(top.join(directory).join(file));
            recipe
        });
        let refusal = "release build: the path of the file to test has a line break in it, and the recipe names it in one line\n";
        let wanted = (Some(1), String::new(), refusal.to_owned(), "");
        assert_eq!(seen(&done), wanted, "{file:?} in {directory:?}");
    }
}

#[test]
fn the_file_tested_is_the_one_checked_whatever_link_leads_to_it() {
    // Beside each there is one that the check refuses: where the shell takes
    // `there/..` off as text, and where a line break at the end is lost.
    for (given, link, to, directory, beside) in [
        ("n/there/../vertex", "n/there", "mine/inner", "mine", "n"),
        ("link/vertex", "link", "given\n", "given\n", "given"),
    ] {
        let done = done_by("tree", "", |top| {
            for (directory, text) in [(directory, "good\n"), (beside, "wrong\n")] {
                fs::create_dir_all(top.join(directory).join("inner")).expect("a directory");
                fs::write(top.join(directory).join("vertex"), text).expect("a scratch file");
            }
            symlink(top.join(to), top.join(link)).expect("a link");
            let mut recipe = Command::new(top.join("tree/orchestration/release-build.sh"));
            recipe.arg("--test").arg(top.join(given));
            recipe
        });
        let (status, out, err, calls) = seen(&done);
        let wanted = (Some(0), format!("{BEFORE}{TEST}"));
        assert_eq!((status, calls.to_owned()), wanted, "{given}: {err}");
        let tested = format!("\ntested: {{top}}/{given}, sha-256 {GOOD}, ");
        assert!(out.contains(&tested), "{given}: {out}");
    }
}

#[test]
fn the_file_to_test_is_never_removed() {
    // Each is there, and the tests would be compiled where it, or the link
    // that it is named by, lies.
    let refusal = "lies in {top}/tree/target/tested, which is removed before the tests are compiled: copy it to another place";
    let below = [
        ("tree/target/tested/debug/vertex", "unused", "elsewhere"),
        (
            "elsewhere/../tree/target/tested/mine",
            "tree/target/tested/mine",
            "elsewhere/vertex",
        ),
        ("link", "link", "tree/target/tested/debug/vertex"),
        ("link/debug/vertex", "link", "tree/target/tested"),
        ("link/target/tested/debug/vertex", "link", "tree"),
    ]
    .map(|(given, link, to)| {
        (
            given,
            link,
            to,
            format!("stand-in: before cargo\nrelease build: {{top}}/{given} {refusal}\n"),
        )
    });
    // These are no files to test. What is there is kept all the same.
    let none = [
        (
            "tree/target/tested/none",
            "unused",
            "elsewhere",
            "not a regular file",
        ),
        (
            "elsewhere/missing",
            "unused",
            "elsewhere",
            "not a regular file",
        ),
        (
            "elsewhere/wrong",
            "unused",
            "elsewhere",
            "its entry address is 0x1000, and vertex_entry is at 0x1234",
        ),
    ]
    .map(|(given, link, to, why)| {
        (
            given,
            link,
            to,
            format!("stand-in: before cargo\ncheck: {{top}}/{given}: {why}\n"),
        )
    });
    for (given, link, to, err) in below.into_iter().chain(none) {
        let done = done_by("tree", "", |top| {
            symlink(top.join(to), top.join(link)).expect("a link");
            let mut recipe = Command::new(top.join("tree/orchestration/release-build.sh"));
            recipe.arg("--test").arg(top.join(given));
            recipe
        });
        assert_eq!(
            seen(&done),
            (Some(1), String::new(), err, BEFORE),
            "{given}"
        );
        assert_eq!(done.kept("tree"), before(), "{given}");
        assert!(fs::symlink_metadata(done.top.join(link)).is_ok(), "{given}");
    }

    // One beside that directory is tested, and is still there.
    for given in ["tree/target/tested too", "tree/target/debug/vertex"] {
        let done = done_by("tree", "", |top| {
            fs::write(top.join("tree/target/tested too"), "good\n").expect("a scratch file");
            let mut recipe = Command::new(top.join("tree/orchestration/release-build.sh"));
            recipe.arg("--test").arg(top.join(given));
            recipe
        });
        let (status, _, err, calls) = seen(&done);
        assert_eq!(
            (status, calls.to_owned()),
            (Some(0), format!("{BEFORE}{TEST}")),
            "{given}: {err}"
        );
        assert!(done.top.join(given).is_file(), "{given}");
    }
}

/// Where somebody is who starts a script of `tree`, and the name it is started
/// by, without its last part. `$1` is the case's directory.
const STARTS: [(&str, &str); 5] = [
    ("$1/elsewhere", "$1/tree/orchestration/"),
    // From the checkout beside it: back from a directory of the script's own,
    // by a link to its orchestration/, and by one whose name ends in a line
    // break. The link without it leads to the other checkout's own.
    ("$1/elsewhere", "$1/beside/there/../orchestration/"),
    ("$1/elsewhere", "$1/beside/linked/"),
    ("$1/elsewhere", "$1/beside/end\n/"),
    // By its name alone.
    ("$1/tree/orchestration", ""),
];

#[test]
fn a_script_works_where_it_lies_however_it_is_reached() {
    for script in CHECKS.into_iter().chain(["release-build.sh"]) {
        let [by_name, others @ ..] = STARTS.map(|(place, name)| {
            let done = done_by("beside", "pwd >>\"$top/where\"", |top| {
                with_the_real_checks(top, &["tree", "beside"]);
                for (link, to) in [
                    ("beside/there", "tree/compiler"),
                    ("beside/linked", "tree/orchestration"),
                    ("beside/end\n", "tree/orchestration"),
                    ("beside/end", "beside/orchestration"),
                ] {
                    symlink(top.join(to), top.join(link)).expect("a link");
                }
                let text = format!("cd \"{place}\" && exec sh \"{name}{script}\"");
                let mut shell = Command::new("/bin/sh");
                shell.args(["-c", &text, "sh"]).arg(top);
                shell
            });
            let places = fs::read_to_string(done.top.join("where")).expect("where they started");
            for place in places.lines() {
                let tree = done.top.join("tree");
                assert_eq!(Path::new(place), tree, "{name:?}{script}");
            }
            assert_eq!(done.kept("beside"), before(), "{name:?}{script}");
            let (status, out, err, calls) = seen(&done);
            // A shell's own messages begin with the name it was given, and
            // checks.sh sets what it passes on six columns in.
            let name = name.replace("$1", "{top}") + script;
            let indented = name.replace('\n', "\n      ");
            let same = |text: &str| text.replace(&name, script).replace(&indented, script);
            (status, same(&out), same(&err), calls.to_owned())
        });
        for (other, (_, name)) in others.iter().zip(&STARTS[1..]) {
            assert_eq!(other, &by_name, "{name:?}{script}");
        }
    }
}

#[test]
fn cdpath_leads_no_script_elsewhere() {
    for script in CHECKS.into_iter().chain(["release-build.sh"]) {
        // By a relative path, which `cd` looks up in CDPATH.
        let [without, with] = ["", "CDPATH=\"$1/beside\"; export CDPATH; "].map(|first| {
            done_by("tree", "", |top| {
                with_the_real_checks(top, &["tree"]);
                fs::create_dir_all(top.join("beside/orchestration")).expect("a directory");
                let text = format!("cd \"$1/tree\" && {first}exec \"orchestration/{script}\"");
                let mut shell = Command::new("/bin/sh");
                shell.args(["-c", &text, "sh"]).arg(top);
                shell
            })
        });
        assert_ne!(
            without.run.status,
            Some(2),
            "{script}: {:?}",
            seen(&without)
        );
        assert_eq!(seen(&with), seen(&without), "{script}");
    }
}

#[test]
fn the_check_before_cargo_gives_git_none_of_the_callers_variables() {
    let done = done_by("tree", "", |top| {
        with_the_real_checks(top, &["tree"]);
        Command::new(top.join("tree/orchestration/check_before_cargo.sh"))
    });
    let wanted = [
        "HOME=/home".to_owned(),
        "LC_ALL=C".to_owned(),
        format!("PATH={}/bin:/usr/bin:/bin", done.top.display()),
    ];
    for command in ["show-toplevel", "ls-files"] {
        assert_eq!(done.environment(command), wanted, "git {command}");
    }
}

/// Two repositories by the real Git: the case's checkout, which tracks the
/// three things that must not be tracked, and `beside`, which tracks none.
/// Then `check_before_cargo.sh` in the first, with the variables given.
const TWO_REPOSITORIES: &str = r#"
unset GIT_DIR GIT_WORK_TREE GIT_INDEX_FILE GIT_LITERAL_PATHSPECS
PATH=/usr/bin:/bin
cd "$1/tree" && mkdir -p compiler/.cargo && echo >compiler/.cargo/config.toml && echo >compiler/rust-toolchain &&
    git init -q . && git add -f target/debug/vertex compiler && git init -q "$1/beside" || exit 99
export $2
exec orchestration/check_before_cargo.sh
"#;

#[test]
fn the_check_before_cargo_asks_git_about_its_own_checkout() {
    for variables in [
        "HOME",
        "GIT_DIR=../beside/.git",
        "GIT_INDEX_FILE=../beside/.git/index",
        "GIT_DIR=../beside/.git GIT_WORK_TREE=../beside",
        "GIT_LITERAL_PATHSPECS=1",
    ] {
        let done = done_by("tree", "", |top| {
            with_the_real_checks(top, &["tree"]);
            let mut shell = Command::new("/bin/sh");
            shell
                .args(["-c", TWO_REPOSITORIES, "sh"])
                .arg(top)
                .arg(variables);
            shell
        });
        let findings = "tracked under target/, which must hold only what a build makes:\n  \
             target/debug/vertex\n\
             a Cargo configuration, which Cargo would read before any test runs:\n  \
             compiler/.cargo/config.toml\n\
             a toolchain file, which rustup would read before Cargo starts:\n  \
             compiler/rust-toolchain\n";
        let wanted = (Some(1), findings.to_owned(), String::new(), "");
        assert_eq!(seen(&done), wanted, "{variables}");
    }
}
