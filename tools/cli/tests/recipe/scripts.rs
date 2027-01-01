//! In which directory the scripts around the recipe work: the checks, and the
//! recipe where it is given a file or started by a relative path.

use super::{Done, copy_while_none_starts, done_by};
use std::fs;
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
fn with_the_real_checks(top: &Path, checkouts: &[&str]) {
    let real = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../orchestration");
    for checkout in checkouts {
        let orchestration = top.join(checkout).join("orchestration");
        for check in CHECKS {
            copy_while_none_starts(&real.join(check), &orchestration.join(check));
        }
    }
}

/// What can be seen of a run, whatever the case's directory is called.
fn seen(done: &Done) -> (Option<i32>, String, String, &str) {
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
fn cdpath_leads_no_script_elsewhere() {
    for script in CHECKS.into_iter().chain(["release-build.sh"]) {
        // By a relative path, which `cd` looks up in CDPATH.
        let [without, with] = ["", "CDPATH=\"$1/beside\"; export CDPATH; "].map(|first| {
            done_by("tree", "", |top| {
                with_the_real_checks(top, &["tree"]);
                fs::create_dir_all(top.join("beside/orchestration")).expect("a directory");
                // Temporary files in the case too, where its `rm` removes them.
                let text = format!(
                    "TMPDIR=\"$1\"; cd \"$1/tree\" && {first}exec \"orchestration/{script}\""
                );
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
fn the_revision_that_the_checks_name_is_that_of_their_own_checkout() {
    let done = done_by("tree", "", |top| {
        with_the_real_checks(top, &["tree"]);
        let mut shell = Command::new("/bin/sh");
        let text = "TMPDIR=\"$1\" exec \"$1/tree/orchestration/checks.sh\"";
        shell.args(["-c", text, "sh"]).arg(top);
        shell
    });
    let wanted = [
        "HOME=/home".to_owned(),
        "LC_ALL=C".to_owned(),
        format!("PATH={}/bin:/usr/bin:/bin", done.top.display()),
    ];
    for command in ["ls-files", "status", "rev-parse"] {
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
