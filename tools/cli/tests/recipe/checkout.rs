//! In which directory the recipe works, and what it removes there.

use super::{BEFORE, CC, before, done, done_by, done_in};
use std::fs;
use std::process::Command;

/// Each way to have Cargo compile, and the directory that it compiles into.
const COMPILES: [(&str, &str); 4] = [
    ("release", "target/x86_64-unknown-linux-gnu/release"),
    ("debug", "target/x86_64-unknown-linux-gnu/debug"),
    ("--lint", "target/x86_64-unknown-linux-gnu/debug"),
    ("--test vertex", "target/tested"),
];

#[test]
fn cargo_starts_without_what_earlier_builds_left_where_it_compiles() {
    // And with all the rest: the other profile's, the host's, the sources.
    for (arguments, removed) in COMPILES {
        let mut wanted = before();
        wanted.retain(|file| !file.starts_with(&format!("{removed}/")));
        let done = done(arguments, "");
        let left = fs::read_to_string(done.top.join("left")).expect("cargo was started");
        assert_eq!(left.lines().collect::<Vec<_>>(), wanted, "{arguments}");
    }
}

#[test]
fn nothing_is_compiled_where_an_earlier_build_cannot_be_removed() {
    for (arguments, removed) in COMPILES {
        let fails = format!("remove='[ \"$2\" != \"$top/tree/{removed}\" ] && rm \"$@\"'");
        let done = done(arguments, &fails);
        let (top, err) = (done.top.display(), done.run.lines().join("\n"));
        let wanted = format!("\nrelease build: {top}/tree/{removed} cannot be removed");
        assert!(err.ends_with(&wanted), "{arguments}: {err}");
        assert_eq!(done.run.status, Some(1), "{arguments}");
        assert!(!done.top.join("left").exists(), "{arguments}");
    }
}

#[test]
fn nothing_is_removed_through_a_symbolic_link() {
    let links = |(arguments, removed): (&'static str, &'static str)| {
        ["target", "target/x86_64-unknown-linux-gnu", removed].map(|link| (arguments, link))
    };
    for (arguments, link) in COMPILES.into_iter().flat_map(links) {
        let link = format!("tree/{link}");
        let done = done(
            arguments,
            &format!("arrange='cd \"$top\" && mv {link} away && ln -s \"$top/away\" {link}'"),
        );
        let wanted = format!(
            "stand-in: before cargo\nrelease build: {}/{link} is a symbolic link, and nothing is removed through one",
            done.top.display()
        );
        assert_eq!(done.run.lines().join("\n"), wanted);
        assert_eq!(done.run.status, Some(1), "{link}");
        let library = if arguments.starts_with("--") { "" } else { CC };
        assert_eq!(done.calls, format!("{BEFORE}{library}"), "{link}");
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
