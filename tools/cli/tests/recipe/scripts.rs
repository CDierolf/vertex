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
