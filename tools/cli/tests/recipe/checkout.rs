//! In which directory the recipe works, and what it removes there.

use super::{BEFORE, CC, before, done, done_by, done_in};
use std::fs;
use std::process::Command;

#[test]
fn a_build_starts_without_what_earlier_ones_left_for_its_target_and_profile() {
    // And with all the rest: the other profile's, the host's, the sources.
    for profile in ["release", "debug"] {
        let removed = format!("target/x86_64-unknown-linux-gnu/{profile}/");
        let mut wanted = before();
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
        assert_eq!(done.kept("tree"), before(), "{link}");
    }
}

#[test]
fn a_checkout_with_a_line_break_in_its_path_is_refused_and_its_neighbour_left_alone() {
    // `$(pwd)` gives the first one's path as that of its neighbour, `tree`.
    for checkout in ["tree\n", "tr\nee"] {
        for arguments in ["release", "debug", "--lint", "--test vertex"] {
            let done = done_in(checkout, arguments, "");
            let what = format!("{arguments} in {checkout:?}");
            assert_eq!(done.kept("tree"), before(), "the neighbour's, {what}");
            assert_eq!(done.kept(checkout), before(), "its own, {what}");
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

#[test]
fn a_checkout_that_cannot_be_entered_stops_the_recipe() {
    // A shell reads the script and tells it that it lies elsewhere, or that it
    // is elsewhere. Where a `cd` failed and nothing stopped, the recipe would
    // go on in the caller's directory, here a whole checkout, and remove
    // `/target/x86_64-unknown-linux-gnu/release`.
    for (what, first, named) in [
        ("it cannot be read", ":", "missing"),
        ("it is read", "pwd() { echo \"$tree/../missing\"; }", "tree"),
    ] {
        let done = done_by("tree", "", |top| {
            let mut shell = Command::new("/bin/sh");
            let text = format!(
                "tree='{}/tree'; cd \"$tree\" && {first}; . \"$tree/orchestration/release-build.sh\"",
                top.display()
            );
            shell.arg("-c").arg(text);
            shell.arg(top.join(named).join("orchestration/release-build.sh"));
            shell
        });
        let err = done.run.lines().join("\n");
        assert_eq!(
            (done.calls.as_str(), done.run.status),
            ("", Some(1)),
            "{what}: {err}"
        );
        assert!(err.contains("missing"), "{what}: {err}");
        assert_eq!(done.kept("tree"), before(), "{what}");
    }
}
