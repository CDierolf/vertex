//! Whether the recipe and `checks.sh` say that a build is not the revision
//! alone, where Git is told not to show what is changed or added.

use super::{copy_while_none_starts, done_by};
use std::fs;
use std::path::Path;
use std::process::Command;

/// The checkout `tree` by the real Git, with nothing changed. Its files are
/// older than the index, which Git would not trust otherwise. Then `$2`
/// changes it, in a shell that stands in it; where `$3` is `hidden`, Git must
/// be silent about that, or the case would show nothing. Then the script `$4`,
/// with stand-ins for all that it starts but Git.
const CHECKOUT: &str = r#"
export HOME="$1/home"
(
    unset GIT_DIR GIT_WORK_TREE GIT_INDEX_FILE GIT_LITERAL_PATHSPECS
    PATH=/usr/bin:/bin
    old() { touch -t 202001010000 "$@"; }
    # A file `new` of the length and the time that compiler/lib.rs has.
    as_old() { echo evil >new && old new; }
    commit() { git add . && git -c user.name=nobody -c user.email=nobody commit -q -m "a checkout"; }
    rm "$1/bin/git" && mkdir "$HOME" && cd "$1/tree" && printf '/target/\n' >.gitignore || exit 99
    for name in orchestration/capped ../bin/python3; do
        printf '#!/bin/sh\n' >"$name" && chmod 755 "$name" || exit 99
    done
    old .gitignore compiler/* orchestration/* && git init -q . && commit && eval "$2" || exit 99
    [ "$3" != hidden ] || [ -z "$(git status --porcelain)" ] || exit 98
    git rev-parse HEAD >"$1/head"
) || exit
TMPDIR=$1 exec "$1/tree/orchestration/$4"
"#;

/// What the recipe says after the revision in a checkout that `change` has
/// changed. `checks.sh` must say the same, in another: what one of them asks
/// of Git can change what Git would have hidden from the other.
fn said_after(change: &str, hidden: bool) -> String {
    let [recipe, checks] = [
        ("release-build.sh", "revision: "),
        ("checks.sh", "revision "),
    ]
    .map(|(script, before)| said_by(script, before, change, hidden));
    assert_eq!(recipe, checks, "{change}");
    recipe
}

/// What `script` says after the revision, which it must name once, after
/// `before`.
fn said_by(script: &str, before: &str, change: &str, hidden: bool) -> String {
    let done = done_by("tree", "", |top| {
        let checks = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../orchestration/checks.sh");
        copy_while_none_starts(&checks, &top.join("tree/orchestration/checks.sh"));
        let mut shell = Command::new("/bin/sh");
        shell.args(["-c", CHECKOUT, "sh"]).arg(top);
        shell.args([change, if hidden { "hidden" } else { "shown" }, script]);
        shell
    });
    let out = String::from_utf8_lossy(&done.run.stdout);
    assert_eq!(done.run.status, Some(0), "{change}: {out}{:?}", done.run);
    let head = fs::read_to_string(done.top.join("head")).expect("the commit");
    let wanted = format!("{before}{}", head.trim_end());
    let said: Vec<&str> = out
        .lines()
        .filter_map(|line| line.strip_prefix(&wanted))
        .collect();
    assert_eq!(said.len(), 1, "{script}, {change}: {out}");
    said[0].to_owned()
}

/// Requires that the same is said after each of these changes, all of which
/// Git hides.
fn hold_hidden(changes: &[(&str, &str)], wanted: &str) {
    let found: Vec<_> = changes
        .iter()
        .map(|(what, change)| (*what, said_after(change, true)))
        .collect();
    let wanted: Vec<_> = changes
        .iter()
        .map(|(what, _)| (*what, wanted.to_owned()))
        .collect();
    assert_eq!(found, wanted);
}

const ONE_CHANGED: &str = " with 1 uncommitted or untracked file(s): NOT the revision alone";
const ONE_MARKED: &str = " with 1 file(s) that git is told not to look at: NOT the revision alone";

#[test]
fn a_checkout_as_it_was_committed_is_the_revision_alone() {
    let changes = [
        ("nothing is changed", ":"),
        (
            "only the times are",
            "touch compiler/lib.rs && git config core.trustctime false",
        ),
        (
            "a file that the user has Git ignore, of no revision",
            "echo /notes >.git/info/exclude && echo mine >notes",
        ),
    ];
    hold_hidden(&changes, "");
}

#[test]
fn a_change_is_told_whatever_git_is_set_to_show() {
    assert_eq!(said_after("echo >>compiler/lib.rs", false), ONE_CHANGED);
    // Git lists a file in conflict three times, and it is one.
    let conflict = "git branch other && echo one >compiler/lib.rs && commit && git checkout -q other &&
        echo two >compiler/lib.rs && commit &&
        ! git -c user.name=nobody -c user.email=nobody merge - >.git/said 2>&1 && [ -e .git/MERGE_HEAD ]";
    assert_eq!(said_after(conflict, false), ONE_CHANGED);
    let changes = [
        (
            "an added file, in the user's settings",
            "git config --global status.showUntrackedFiles no && echo >compiler/build.rs",
        ),
        (
            "an added file, in the checkout's",
            "git config status.showUntrackedFiles no && echo >compiler/build.rs",
        ),
        (
            "an added file, in a list that the user's settings name",
            "echo build.rs >\"$HOME/list\" && git config --global core.excludesFile '~/list' &&
             echo >compiler/build.rs",
        ),
        (
            "an added file, in the list that Git reads without being told",
            "mkdir -p \"$HOME/.config/git\" && echo build.rs >\"$HOME/.config/git/ignore\" &&
             echo >compiler/build.rs",
        ),
        (
            "a file that is no longer executable",
            "chmod 755 compiler/lib.rs && commit && git config core.fileMode false &&
             chmod 644 compiler/lib.rs",
        ),
        (
            "a file that has become executable",
            "git config core.fileMode false && chmod 755 compiler/lib.rs",
        ),
        (
            "an added file whose name differs by a capital",
            "git config --global core.ignoreCase true && echo >compiler/Lib.rs",
        ),
        (
            "another file with the time of the old one",
            "git config --global core.checkStat minimal && as_old && mv new compiler/lib.rs",
        ),
        (
            // Git compares the times by the second.
            "the same file, written anew and given its old time",
            "git config --global core.trustctime false && sleep 1 && as_old &&
             cat new >compiler/lib.rs && rm new && old compiler/lib.rs",
        ),
        (
            "a monitor of files that names none",
            "printf '#!/bin/sh\\nprintf \"now\\\\0\"\\n' >.git/monitor && chmod 755 .git/monitor &&
             git config core.fsmonitorHookVersion 2 && git config core.fsmonitor .git/monitor &&
             git status >.git/said && git status >.git/said && echo >>compiler/lib.rs",
        ),
        (
            "a change in a repository within",
            "mkdir inner && (cd inner && git init -q . && echo >file && commit) && commit 2>.git/said &&
             git config --global diff.ignoreSubmodules all && echo more >inner/file",
        ),
        (
            "an added file in a repository within",
            "mkdir inner && (cd inner && git init -q . && echo >file && commit) && commit 2>.git/said &&
             git config --global status.showUntrackedFiles no && echo >inner/added",
        ),
    ];
    hold_hidden(&changes, ONE_CHANGED);
}

#[test]
fn a_file_that_git_is_told_not_to_look_at_is_told_of() {
    let changes = [
        (
            "left out of the working tree, and there with a change",
            "git update-index --skip-worktree compiler/lib.rs && echo >>compiler/lib.rs",
        ),
        (
            "taken for unchanged, with a change",
            "git update-index --assume-unchanged compiler/lib.rs && echo >>compiler/lib.rs",
        ),
        (
            "not there, in a sparse checkout",
            "git sparse-checkout set --no-cone '/*' '!/compiler/' && [ ! -e compiler/lib.rs ]",
        ),
    ];
    hold_hidden(&changes, ONE_MARKED);
    let both = "git update-index --skip-worktree compiler/lib.rs && echo >added";
    assert_eq!(
        said_after(both, false),
        " with 1 uncommitted or untracked file(s) and 1 file(s) that git is told not to look at: NOT the revision alone"
    );
}
