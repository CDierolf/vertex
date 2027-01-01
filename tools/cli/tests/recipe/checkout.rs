//! In which directory the recipe works, and what it removes there.

use super::{BEFORE, CC, LEFT, done, done_in};
use std::fs;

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
