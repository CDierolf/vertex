//! Whether the recipe and `checks.sh` say that a build is not the revision
//! alone, whatever Git is told not to show of what is changed or added.

use super::scripts::seen;
use super::{Done, copy_while_none_starts, done_by};
use crate::common::{Scratch, permissions_are_enforced, say_skipped};
use std::fs;
use std::path::Path;
use std::process::Command;

/// The checkout `tree` by the real Git, with nothing changed. Its files are
/// older than the index, which Git would not trust otherwise. Then `$2`
/// changes it, in a shell that stands in it; where `$3` is `hidden`, Git must
/// be silent about that, or the case would show nothing. Then `$4`, a script
/// of `orchestration/` and its words, with stand-ins for all that it starts
/// but Git.
const CHECKOUT: &str = r#"
export HOME="$1/home"
(
    unset GIT_DIR GIT_WORK_TREE GIT_INDEX_FILE GIT_LITERAL_PATHSPECS
    PATH=/usr/bin:/bin
    old() { touch -t 202001010000 "$@"; }
    # A file `new` of the length and the time that compiler/lib.rs has.
    as_old() { echo evil >new && old new; }
    # The file with its line break as another system has it, and for Git's index.
    crlf() { printf 'good\r\n' >compiler/lib.rs && git add . 2>.git/said; }
    commit() { git add . 2>.git/said && git -c user.name=nobody -c user.email=nobody commit -q -m "a checkout"; }
    # From here on a Git that does not know this variable, as none before 2.41 does.
    older() { printf '#!/bin/sh\nunset GIT_ATTR_SOURCE\nexec /usr/bin/git "$@"\n' >../bin/git && chmod 755 ../bin/git; }
    socket() { python3 -I -c 'import socket, sys; socket.socket(socket.AF_UNIX).bind(sys.argv[1])' "$1"; }
    inner() { mkdir inner && (cd inner && git init -q . && echo >file && commit) && commit; }
    rm "$1/bin/git" && mkdir -p "$HOME/.config/git" && cd "$1/tree" && printf '/target/\n' >.gitignore || exit 99
    for name in orchestration/capped ../bin/python3; do
        printf '#!/bin/sh\n' >"$name" && chmod 755 "$name" || exit 99
    done
    old .gitignore compiler/* orchestration/* && git init -q . && commit && eval "$2" || exit 99
    [ "$3" != hidden ] || [ -z "$(git status --porcelain 2>.git/said)" ] || exit 98
    git rev-parse HEAD >"$1/head"
) || exit
cd "$1/tree/orchestration" && exec ./$4
"#;

/// What `script` did in a checkout that `change` has changed.
fn done_after(script: &str, change: &str, hidden: bool) -> Done {
    done_by("tree", "", |top| {
        let checks = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../orchestration/checks.sh");
        copy_while_none_starts(&checks, &top.join("tree/orchestration/checks.sh"));
        let mut shell = Command::new("/bin/sh");
        shell.args(["-c", CHECKOUT, "sh"]).arg(top);
        shell.args([change, if hidden { "hidden" } else { "shown" }, script]);
        shell
    })
}

/// The lines that `script` prints of the revision, in a checkout that `change`
/// has changed, with the commit's name as `HEAD`.
fn said_by(script: &str, change: &str, hidden: bool) -> Vec<String> {
    let done = done_after(script, change, hidden);
    let out = String::from_utf8_lossy(&done.run.stdout);
    assert_eq!(done.run.status, Some(0), "{change}: {out}{:?}", done.run);
    let head = fs::read_to_string(done.top.join("head")).expect("the commit");
    out.lines()
        .filter(|line| line.starts_with("revision"))
        .map(|line| line.replace(head.trim_end(), "HEAD"))
        .collect()
}

/// What is said of `count` changes.
fn with(count: usize) -> String {
    if count == 0 {
        return String::new();
    }
    format!(" with {count} uncommitted or untracked file(s): NOT the revision alone")
}

/// Requires that the recipe tells of so many changes after each of these.
fn hold(changes: &[(&str, &str)], hidden: bool, count: usize) {
    let said = |change| said_by("release-build.sh --revision", change, hidden);
    let found: Vec<_> = changes
        .iter()
        .map(|(what, change)| (*what, said(change)))
        .collect();
    let wanted: Vec<_> = changes
        .iter()
        .map(|(what, _)| (*what, vec![format!("revision: HEAD{}", with(count))]))
        .collect();
    assert_eq!(found, wanted);
}

#[test]
fn a_build_and_the_checks_say_what_the_recipe_says_of_the_revision() {
    for (change, count) in [(":", 0), ("echo >compiler/build.rs", 1)] {
        let said = with(count);
        for (script, before) in [
            ("release-build.sh", "revision: "),
            ("release-build.sh --revision", "revision: "),
            ("checks.sh", "revision "),
        ] {
            let found = said_by(script, change, false);
            assert_eq!(found, [format!("{before}HEAD{said}")], "{script}");
        }
    }
}

#[test]
fn a_change_that_is_put_back_while_the_sources_are_read_is_told() {
    // Cargo in the one and a check in the other puts the file back.
    for (script, before, puts_back) in [
        (
            "release-build.sh",
            "revision: ",
            r#"echo "build='echo good >compiler/lib.rs; put good'" >../case"#,
        ),
        (
            "checks.sh",
            "revision ",
            r"printf '#!/bin/sh\necho good >compiler/lib.rs\n' >../bin/python3",
        ),
    ] {
        for (change, count) in [(":", 0), ("echo evil >compiler/lib.rs", 1)] {
            let found = said_by(script, &format!("{change} && {puts_back}"), false);
            let wanted = format!("{before}HEAD{}", with(count));
            assert_eq!(found, [wanted], "{script}, {change}");
        }
    }
}

#[test]
fn a_checkout_as_it_was_committed_is_the_revision_alone() {
    let changes = [
        ("nothing is changed", ":"),
        (
            "only the times are",
            "touch compiler/lib.rs && git config core.trustctime false",
        ),
        (
            "a file that the checkout ignores, of no revision",
            "echo /notes >.git/info/exclude && echo mine >notes",
        ),
        (
            "a directory that the checkout ignores, and that nobody may read",
            "mkdir target/closed && echo >target/closed/file && chmod 000 target/closed",
        ),
        (
            "what Git never names, in a directory that the checkout ignores",
            "mkdir -p target/a/.git && echo >target/a/.git/build.rs && echo >target/debug/.git &&
             mkfifo target/pipe && socket target/socket",
        ),
        (
            "the same beside a file of the revision there",
            "git add -f target/debug/vertex && commit && mkfifo target/debug/pipe && echo >target/.git",
        ),
        (
            "the same, each ignored by its name",
            "printf '/compiler/.git\\n/pipe\\n' >.git/info/exclude && echo /socket >>.gitignore && commit &&
             mkdir compiler/.git && echo >compiler/.git/build.rs && mkfifo pipe && socket socket",
        ),
        (
            "links of the revision to a pipe, and to a directory with one",
            "mkdir target/behind && mkfifo target/behind/pipe && ln -s ../target/behind compiler/link &&
             ln -s ../target/behind/pipe compiler/pipe && commit",
        ),
        (
            "directories without files, which add none",
            "mkdir -p empty/below",
        ),
        (
            "attributes of the revision, and a file whose line ends they leave as they are",
            "echo '* -text' >.gitattributes && printf 'good\\r\\n' >compiler/lib.rs && commit",
        ),
        (
            "the same with a Git that does not know how to leave them out",
            "echo '* -text' >.gitattributes && printf 'good\\r\\n' >compiler/lib.rs && commit && older",
        ),
        (
            "marked files that are not changed",
            "git update-index --skip-worktree compiler/lib.rs &&
             git update-index --assume-unchanged compiler/lib.rs .gitignore",
        ),
        (
            "a name with spaces, a name with a line break, and a file with both line ends",
            "printf 'one\\r\\ntwo\\n' >'a name' && echo >'a\nname' && commit",
        ),
        (
            "a linked worktree, and a file that its repository ignores",
            "git clone -q --bare . ../bare.git && rm -r .git && (cd ../bare.git &&
             git worktree add -q --detach ../linked) && mv ../linked/.git . &&
             (cd ../bare.git && git worktree repair \"$1/tree\" >said 2>&1) &&
             mkdir -p ../bare.git/info && echo /notes >../bare.git/info/exclude && echo mine >notes",
        ),
    ];
    hold(&changes, true, 0);
}

#[test]
fn a_change_that_git_shows_is_told() {
    let changes = [
        ("a changed file", "echo >>compiler/lib.rs"),
        ("a deleted file", "rm compiler/lib.rs"),
        ("an added file with a line break in its name", "echo >'a\nname'"),
        (
            "an added file that is staged",
            "echo >compiler/build.rs && git add .",
        ),
        (
            "a file that the checkout ignores, and that is staged",
            "echo /notes >.git/info/exclude && echo mine >notes && git add -f notes",
        ),
        (
            "a file in conflict, which Git lists three times",
            "git branch other && echo one >compiler/lib.rs && commit && git checkout -q other &&
             echo two >compiler/lib.rs && commit && [ ! -e .git/MERGE_HEAD ] &&
             ! git -c user.name=nobody -c user.email=nobody merge - >.git/said 2>&1 && [ -e .git/MERGE_HEAD ]",
        ),
    ];
    hold(&changes, false, 1);
    let three = "mkdir more && echo >more/one && echo >more/two && rm compiler/lib.rs";
    hold(
        &[("each file of a directory, and one more", three)],
        false,
        3,
    );
}

#[test]
fn a_change_is_told_whatever_git_is_set_to_show() {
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
            "echo build.rs >\"$HOME/.config/git/ignore\" && echo >compiler/build.rs",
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
    ];
    hold(&changes, true, 1);
}

#[test]
fn a_change_is_told_whatever_git_makes_of_the_file() {
    let changes = [
        (
            "line ends that Git takes back when a file is staged",
            "git config --global core.autocrlf input && crlf",
        ),
        (
            "line ends that Git writes into a checkout",
            "echo more >>compiler/lib.rs && commit && git checkout -q HEAD~1 &&
             git config --global core.autocrlf true && git checkout -q -",
        ),
        (
            "line ends, by attributes that the user's settings name",
            "echo '* text=auto' >\"$HOME/list\" &&
             git config --global core.attributesFile '~/list' && crlf",
        ),
        (
            "line ends, by the attributes that Git reads without being told",
            "echo '* text=auto' >\"$HOME/.config/git/attributes\" && crlf",
        ),
        (
            "line ends, by attributes of the checkout that are in no revision",
            "echo '* text=auto' >.git/info/attributes && crlf",
        ),
        (
            "line ends, by attributes that the revision has",
            "echo '* text=auto' >.gitattributes && commit && crlf",
        ),
        (
            "a filter that gives Git what was there",
            "git config --global filter.same.clean 'echo good' &&
             echo '*.rs filter=same' >.git/info/attributes && echo evil >compiler/lib.rs && git add .",
        ),
        (
            "another commit in the place of this one",
            "git tag first && echo evil >compiler/lib.rs && commit && git replace first HEAD &&
             git checkout -q first",
        ),
    ];
    hold(&changes, true, 1);
}

#[test]
fn a_change_is_told_whatever_attributes_lie_in_the_checkout() {
    let crlf = "printf 'good\\r\\n' >compiler/lib.rs";
    let changes = [
        ("text=auto", crlf),
        ("crlf", crlf),
        ("eol=crlf", crlf),
        (
            "filter=same",
            "git config --global filter.same.clean 'echo good' && echo evil >compiler/lib.rs",
        ),
        (
            "ident",
            "echo '$Id$' >compiler/lib.rs && commit && echo '$Id: evil $' >compiler/lib.rs",
        ),
        (
            "working-tree-encoding=UTF-16",
            "printf '\\376\\377\\0g\\0o\\0o\\0d\\0\\n' >compiler/lib.rs",
        ),
    ];
    let mut cases = vec![(
        "a name for two attributes, given at the top and used below".to_owned(),
        format!(
            "{crlf} && echo '[attr]mine text=auto ident' >.gitattributes &&
             echo '* mine' >compiler/.gitattributes"
        ),
    )];
    for (attribute, change) in changes {
        for place in [".", "compiler"] {
            cases.push((
                format!("{attribute} in {place}"),
                format!("{change} && echo '* {attribute}' >{place}/.gitattributes"),
            ));
        }
    }
    // No revision has them, and the checkout ignores them, so that they are
    // not told of themselves.
    let ignored = "echo .gitattributes >.git/info/exclude";
    for git in [":", "older"] {
        for (hidden, staged) in [(false, ":"), (true, "git add . 2>.git/said")] {
            let cases: Vec<_> = cases
                .iter()
                .map(|(what, change)| {
                    (
                        format!("{what}; {git}; {staged}"),
                        format!("{ignored} && {change} && {git} && {staged}"),
                    )
                })
                .collect();
            let cases: Vec<(&str, &str)> = cases
                .iter()
                .map(|(what, change)| (&**what, &**change))
                .collect();
            hold(&cases, hidden, 1);
        }
    }
}

#[test]
fn a_change_that_attributes_hide_is_told_in_a_file_of_any_kind() {
    // By a Git that does not know GIT_ATTR_SOURCE, which would hold this alone.
    let hidden = |file| {
        format!(
            "echo .gitattributes >.git/info/exclude && echo good >{file} && commit &&
             printf 'good\\r\\n' >{file} && echo '* text=auto' >.gitattributes &&
             git add . 2>.git/said && older"
        )
    };
    for file in ["compiler/Cargo.toml", "orchestration/check.sh", "LICENSE"] {
        hold(&[(file, &hidden(file))], true, 1);
    }
}

#[test]
fn a_change_is_told_in_a_file_that_git_is_told_not_to_look_at() {
    let changes = [
        (
            "left out of the working tree, and there with a change",
            "git update-index --skip-worktree compiler/lib.rs && echo >>compiler/lib.rs",
        ),
        (
            "taken for unchanged",
            "git update-index --assume-unchanged compiler/lib.rs && echo >>compiler/lib.rs",
        ),
        (
            "both",
            "git update-index --assume-unchanged compiler/lib.rs &&
             git update-index --skip-worktree compiler/lib.rs && echo >>compiler/lib.rs",
        ),
        (
            "not there, in a sparse checkout",
            "git sparse-checkout set --no-cone '/*' '!/compiler/' && [ ! -e compiler/lib.rs ]",
        ),
    ];
    hold(&changes, true, 1);
}

/// Requires that no revision is named after this change, by any of the three
/// that name one, and that the reason is given, with `word` of Git's or ours.
fn hold_refused(what: &str, change: &str, word: &str) {
    for script in ["release-build.sh", "release-build.sh --revision"] {
        let (status, out, err, _) = seen(&done_after(script, change, true));
        assert_eq!(
            (status, out.as_str()),
            (Some(1), ""),
            "{what}, {script}: {err}"
        );
        assert!(err.contains(word), "{what}, {script}: {err}");
        assert!(err.ends_with(CANNOT_TELL), "{what}, {script}: {err}");
    }
    let (status, out, ..) = seen(&done_after("checks.sh", change, true));
    assert_eq!(status, Some(1), "{what}: {out}");
    let (_, last) = out.split_once("FAIL  revision\n").expect(what);
    assert!(last.contains(word), "{what}: {out}");
    assert!(
        last.ends_with(&format!("      {CANNOT_TELL}")),
        "{what}: {out}"
    );
    assert!(!out.contains("\nrevision "), "{what}: {out}");
}

const CANNOT_TELL: &str = "release build: git cannot tell what is changed here\n";

#[test]
fn a_directory_that_git_may_not_look_into_is_not_taken_for_unchanged() {
    // The same directory where it may look: with a file of no revision, and
    // with none. A directory alone is nothing to Git.
    let open = [("a file", "mkdir hidden && echo >hidden/untracked.txt")];
    hold(&open, false, 1);
    hold(&[("no file", "mkdir hidden")], true, 0);
    if !permissions_are_enforced(&Scratch::new()) {
        return;
    }
    let cases = [
        (
            "it may not be read",
            "mkdir hidden && echo >hidden/untracked.txt && chmod 000 hidden",
            "warning: could not open directory 'hidden/'",
        ),
        (
            "it may be entered, and not read",
            "mkdir hidden && echo >hidden/untracked.txt && chmod 311 hidden",
            "warning: could not open directory 'hidden/'",
        ),
        (
            "it may be read, and not entered",
            "mkdir -p hidden/below && echo >hidden/below/untracked.txt && chmod 644 hidden",
            "warning: could not open directory 'hidden/below/'",
        ),
        (
            "one that holds files of the revision",
            "echo >compiler/build.rs && chmod 311 compiler",
            "warning: could not open directory 'compiler/'",
        ),
        (
            "the checkout itself",
            "echo >untracked.txt && chmod 311 .",
            "warning: could not open directory '.'",
        ),
        (
            "the list of what the checkout ignores",
            "chmod 000 .git/info/exclude",
            "warning: unable to access '",
        ),
    ];
    for (what, change, word) in cases {
        hold_refused(what, change, word);
    }
}

#[test]
fn a_repository_within_this_one_is_not_taken_for_unchanged() {
    // Git asks it what has changed there, by its own settings and marks.
    let within = "a repository within this one";
    let cases = [
        ("nothing is changed", "inner"),
        (
            "nobody is asked, as it is none any more",
            "inner && rm -rf inner/.git && echo more >inner/file",
        ),
        (
            "a changed file, in the user's settings",
            "inner && git config --global diff.ignoreSubmodules all && echo more >inner/file",
        ),
        (
            "a changed file, by what the revision says of it",
            "git config -f .gitmodules submodule.inner.path inner &&
          git config -f .gitmodules submodule.inner.url ./inner &&
          git config -f .gitmodules submodule.inner.ignore all && inner && echo more >inner/file",
        ),
        (
            "a changed file, by a mark that it has there",
            "inner && git -C inner update-index --assume-unchanged file && echo more >inner/file",
        ),
        (
            "an added file, in the list that it has there",
            "inner && echo /added >inner/.git/info/exclude && echo >inner/added",
        ),
        (
            "an added file, in the settings that it has there",
            "inner && git -C inner config status.showUntrackedFiles no && echo >inner/added",
        ),
    ];
    for (what, change) in cases {
        hold_refused(what, change, within);
    }
}

#[test]
fn what_git_never_names_is_not_taken_for_nothing() {
    let cases = [
        (
            "a directory .git below the top",
            "mkdir compiler/.git && echo >compiler/.git/build.rs",
            "./compiler/.git",
        ),
        (
            "a file .git below the top",
            "echo >compiler/.git",
            "./compiler/.git",
        ),
        (
            "a pipe that Cargo would take for a test",
            "mkdir -p tools/cli/tests && mkfifo tools/cli/tests/p.rs",
            "./tools/cli/tests/p.rs",
        ),
        ("a socket", "socket compiler/socket", "./compiler/socket"),
        (
            "the reason itself",
            "mkfifo pipe",
            "git never names a .git below the top, a pipe, a socket or a device:\n",
        ),
        (
            "a name that could pass for a line of ours",
            "mkfifo 'a pipe\nrevision of another'",
            "./a pipe\n",
        ),
        (
            "a name with a blank, and a sign that no terminal is to obey",
            "mkfifo \"$(printf 'a pipe\\033[2J')\"",
            "./a pipe^[[2J",
        ),
        (
            "a pipe that the user's own list ignores, and not the checkout's",
            "echo pipe >\"$HOME/.config/git/ignore\" && mkfifo pipe",
            "./pipe",
        ),
    ];
    for (what, change, word) in cases {
        hold_refused(what, change, word);
    }
}

#[test]
fn a_device_is_not_taken_for_nothing() {
    // The one that no driver has, which a user may make on many file systems.
    let scratch = Scratch::new();
    let made = Command::new("mknod")
        .arg(scratch.path().join("device"))
        .args(["c", "0", "0"])
        .output()
        .is_ok_and(|output| output.status.success());
    if !made {
        say_skipped("no device can be made here by this user");
        return;
    }
    hold_refused(
        "a device",
        "mknod compiler/device c 0 0",
        "./compiler/device",
    );
}

#[test]
fn a_look_for_what_git_never_names_that_fails_is_no_answer() {
    // Without a word, so that the status alone can tell.
    let change = "printf '#!/bin/sh\nexit 1\n' >../bin/find && chmod 755 ../bin/find";
    hold_refused("find fails", change, "");
}
