//! Whether what Git says is about the checkout that a script lies in, and what
//! is not started where it is not, or where the check before Cargo refuses.

use super::scripts::{seen, with_the_real_checks};
use super::{
    BEFORE, CC, Done, VERSIONS, before, built, calls_to_build, copy_while_none_starts, done,
    done_by,
};
use std::fs;
use std::path::Path;
use std::process::Command;

/// What Git can answer, other than that its top level is this checkout's.
const OTHERWISE: [(&str, &str); 4] = [
    ("another", "toplevel=$top/beside"),
    (
        "one whose name ends in a line break more",
        "toplevel=\"$toplevel\n\"",
    ),
    ("none", "toplevel="),
    ("this one, and then it fails", "top_status=128"),
];

/// Three files that the check before Cargo refuses where Git tracks them.
const REFUSED: [&str; 3] = [
    "target/tracked",
    "compiler/.cargo/config.toml",
    "compiler/rust-toolchain",
];

/// Two checkouts by the real Git: `tree`, and below its ignored `worktrees/` a
/// linked worktree, `inner`, which tracks the file `$3` besides and holds an
/// older build. Git's configuration names `tree` as the top level of `inner`,
/// in the one of this worktree alone (`$2` is `worktree`), in the one that the
/// repository's worktrees share (`local`), or not at all (`none`). Then the
/// script `$4` of `inner`. `capped` notes what it is given and starts nothing.
const NESTED: &str = r#"
(
    unset GIT_DIR GIT_WORK_TREE GIT_INDEX_FILE GIT_LITERAL_PATHSPECS
    PATH=/usr/bin:/bin
    rm "$1/bin/git" && cd "$1/tree" && printf '/target/\n/worktrees/\n' >.gitignore &&
        printf '#!/bin/sh\necho "capped $*" >>"%s/calls"\n' "$1" >orchestration/capped &&
        chmod 755 orchestration/capped && git init -q . && git add . &&
        git -c user.name=nobody -c user.email=nobody commit -q -m "a checkout" &&
        git worktree add -q --detach worktrees/inner && git config extensions.worktreeConfig true &&
        cd worktrees/inner && mkdir -p "${3%/*}" target/x86_64-unknown-linux-gnu/release &&
        echo tracked >"$3" && git add -f "$3" && echo older >target/x86_64-unknown-linux-gnu/release/vertex &&
        { [ "$2" = none ] || git config "--$2" core.worktree "$1/tree"; }
) || exit 99
exec "$1/tree/worktrees/inner/orchestration/$4"
"#;

fn nested(configuration: &str, refused: &str, script: &str) -> Done {
    let done = done_by("tree", "", |top| {
        with_the_real_checks(top, &["tree"]);
        let mut shell = Command::new("/bin/sh");
        shell.args(["-c", NESTED, "sh"]).arg(top);
        shell.args([configuration, refused, script]);
        shell
    });
    let older = "tree/worktrees/inner/target/x86_64-unknown-linux-gnu/release/vertex";
    let kept = fs::read_to_string(done.top.join(older)).expect("the older build");
    assert_eq!(kept, "older\n", "{script}");
    done
}

/// What the check before Cargo says where Git names another top level.
fn not_this_checkout(root: &str) -> String {
    format!(
        "check_before_cargo.sh: git does not name {root} as its top level, so what it tracks is not this checkout's\n"
    )
}

#[test]
fn no_configuration_leads_the_check_before_cargo_to_the_checkout_around_it() {
    for refused in REFUSED {
        let found = nested("none", refused, "check_before_cargo.sh");
        let (status, out, err, _) = seen(&found);
        assert_eq!((status, err.as_str()), (Some(1), ""), "{refused}: {out}");
        assert!(out.contains(&format!(":\n  {refused}\n")), "{out}");

        for configuration in ["worktree", "local"] {
            let about = format!("{refused}, {configuration}");
            let said = not_this_checkout("{top}/tree/worktrees/inner");
            let check = nested(configuration, refused, "check_before_cargo.sh");
            let wanted = (Some(2), String::new(), said.clone(), "");
            assert_eq!(seen(&check), wanted, "{about}");

            // No removal, which `nested` sees, no Cargo and no other program.
            let recipe = nested(configuration, refused, "release-build.sh");
            let refusal =
                "release build: orchestration/check_before_cargo.sh refuses this checkout\n";
            let wanted = (Some(1), String::new(), said + refusal, "");
            assert_eq!(seen(&recipe), wanted, "{about}");
        }
    }
}

#[test]
fn the_check_before_cargo_asks_nothing_of_a_git_that_speaks_of_another_checkout() {
    for (what, stand_ins) in OTHERWISE {
        let done = done_by("tree", stand_ins, |top| {
            with_the_real_checks(top, &["tree"]);
            Command::new(top.join("tree/orchestration/check_before_cargo.sh"))
        });
        let wanted = (Some(2), String::new(), not_this_checkout("{top}/tree"), "");
        assert_eq!(seen(&done), wanted, "{what}");
        assert!(!done.top.join("environment-ls-files").exists(), "{what}");
    }
}

#[test]
fn checks_stops_where_the_check_before_cargo_refuses() {
    let stopped = "stopped: nothing is built in a checkout that orchestration/check_before_cargo.sh refuses\n";
    for (configuration, why) in [
        ("none", "      target/tracked\n".to_owned()),
        ("worktree", not_this_checkout("{top}/tree/worktrees/inner")),
        ("local", not_this_checkout("{top}/tree/worktrees/inner")),
    ] {
        let done = nested(configuration, "target/tracked", "checks.sh");
        let (status, out, err, calls) = seen(&done);
        let wanted = (Some(1), "", "");
        assert_eq!(
            (status, err.as_str(), calls),
            wanted,
            "{configuration}: {out}"
        );
        assert!(out.starts_with("FAIL  before cargo\n"), "{out}");
        assert!(out.contains(&why), "{configuration}: {out}");
        assert!(out.ends_with(stopped), "{configuration}: {out}");
    }
}

/// `checks.sh` of `tree` with stand-ins for all that it starts: each notes
/// that it was started, and gives the status `capped_status`, or 0.
fn checks_with(stand_ins: &str) -> Done {
    done_by("tree", stand_ins, |top| {
        let checks = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../orchestration/checks.sh");
        copy_while_none_starts(&checks, &top.join("tree/orchestration/checks.sh"));
        let text = r#"
            for name in tree/orchestration/capped bin/python3; do
                printf '#!/bin/sh\ntop="%s"\n' "$1" >"$1/$name"
                cat >>"$1/$name" <<'END'
. "$top/case"
[ -e "$top/left" ] || (cd "$top/tree" && find * ! -type d | LC_ALL=C sort) >"$top/left"
echo "${0##*/} $*" >>"$top/calls"
exit "${capped_status:-0}"
END
                chmod 755 "$1/$name"
            done
            exec env "$2" "$1/tree/orchestration/checks.sh"
        "#;
        let mut shell = Command::new("/bin/sh");
        shell.args(["-c", text, "sh"]).arg(top).arg(SIGNALS);
        shell
    })
}

/// For `env`: a shell cannot trap a signal that was ignored when it started,
/// as INT is in a job in the background and HUP under `nohup`.
const SIGNALS: &str = "--default-signal=HUP,INT,TERM";

/// The checks, in order: one that is taken out is missed here.
const IN_ORDER: [&str; 19] = [
    "before cargo",
    "format",
    "lint",
    "test",
    "test of the sources",
    "documentation",
    "no doctests",
    "task board",
    "harness",
    "test of the mutation tool",
    "static lint",
    "release build",
    "test of the release build",
    "test of the conformance runner",
    "test of what is conformance",
    "conformance",
    "test of the guide's check",
    "examples of the guide",
    "test of the release package",
];

#[test]
fn checks_goes_on_after_any_other_check_has_failed() {
    // With one failure amid the others, a later pass must not forget it.
    let one = r#"[ "$1" != orchestration/check_doctests.sh ] || capped_status=1"#;
    let every = &IN_ORDER[1..];
    for (stand_ins, status, failed) in [
        ("", 0, &[][..]),
        (one, 1, &["no doctests"][..]),
        ("capped_status=1", 1, every),
    ] {
        let done = checks_with(stand_ins);
        let (found, out, ..) = seen(&done);
        let wanted = IN_ORDER.map(|name| {
            let how = if failed.contains(&name) {
                "FAIL"
            } else {
                "pass"
            };
            format!("{how}  {name}")
        });
        let said = |line: &&str| line.starts_with("pass  ") || line.starts_with("FAIL  ");
        let lines: Vec<&str> = out.lines().filter(said).collect();
        assert_eq!(
            (found, lines),
            (Some(status), wanted.iter().map(String::as_str).collect()),
            "{out}"
        );
        assert!(
            out.ends_with("\nrevision 0123456789abcdef0123456789abcdef01234567\n"),
            "{out}"
        );
    }
}

/// What a stand-in does only before Cargo has built, or the first check after
/// the one before Cargo has run; and what it does only from then on.
const EARLIER: &str = r#"grep -qsE '^(cargo|capped) ' "$top/calls" || "#;
const LATER: &str = r#"! grep -qsE '^(cargo|capped) ' "$top/calls" || "#;

#[test]
fn git_is_asked_before_the_sources_are_read_and_again_after() {
    let changes = "git cannot tell what is changed here";
    let another = "git does not name {top}/tree as its top level, so the revision it tells is not this checkout's";
    let otherwise = OTHERWISE.map(|(what, stand_ins)| (what, stand_ins, another));
    let failures = [
        (
            "a commit it cannot tell",
            "git_status=128",
            "git cannot tell the revision",
        ),
        ("changes it cannot tell", "changes_status=128", changes),
        ("where its objects are", "no_path=objects", changes),
        ("what is ignored", "no_path=info/exclude", changes),
        ("what it tracks", "names_status=128", changes),
        ("a list it cannot take", "index_status=128", changes),
        ("a stop", "during='kill -TERM $PPID'", "stopped"),
    ];
    for (what, stand_ins, why) in otherwise.into_iter().chain(failures) {
        let err = format!("release build: {why}\n");
        let refused = format!("FAIL  revision\n      {err}");

        // Before: nothing is removed, built or checked, to fail in the end.
        let early = format!("{EARLIER}{{ {stand_ins}; }}");
        let recipe = done("", &early);
        let (status, out, said, calls) = seen(&recipe);
        assert_eq!((status, out.as_str()), (Some(1), ""), "{what}: {said}");
        assert!(said.ends_with(&err), "{what}: {said}");
        assert_eq!(calls, format!("{BEFORE}{CC}"), "{what}");
        assert_eq!(recipe.kept("tree"), before(), "{what}");

        let checks = checks_with(&early);
        let (status, out, _, calls) = seen(&checks);
        let wanted = format!("pass  before cargo\n{refused}");
        assert_eq!((status, out), (Some(1), wanted), "{what}");
        assert_eq!(calls, BEFORE, "{what}");
        assert!(
            before()
                .iter()
                .all(|file| checks.kept("tree").contains(file)),
            "{what}"
        );

        // After: no revision is named for what was built and checked.
        let late = format!("{LATER}{{ {stand_ins}; }}");
        let recipe = done("", &late);
        let (status, out, said, calls) = seen(&recipe);
        assert_eq!((status, out.as_str()), (Some(1), ""), "{what}: {said}");
        assert!(said.ends_with(&err), "{what}: {said}");
        assert_eq!(calls, calls_to_build(), "{what}");

        let (status, out, ..) = seen(&checks_with(&late));
        assert_eq!(status, Some(1), "{what}: {out}");
        assert!(out.contains("pass  test of the release package\n"), "{out}");
        assert!(out.ends_with(&refused), "{what}: {out}");
        assert!(!out.contains("\nrevision "), "{what}: {out}");
    }
}

#[test]
fn a_change_is_told_that_was_there_before_or_after() {
    let with =
        |count| format!(" with {count} uncommitted or untracked file(s): NOT the revision alone");
    for (what, stand_ins, changed) in [
        ("neither", String::new(), String::new()),
        (
            "before",
            format!(r"{EARLIER}changes=' M a\n M b\n'"),
            with(2),
        ),
        ("after", format!(r"{LATER}changes=' M a\n'"), with(1)),
        (
            "more before",
            format!(r"changes=' M a\n'; {EARLIER}changes=' M a\n M b\n'"),
            with(1),
        ),
    ] {
        let recipe = done("", &stand_ins);
        let (status, out, _, calls) = seen(&recipe);
        let wanted = (Some(0), built("release", &changed));
        assert_eq!((status, out), wanted, "{what}");
        assert_eq!(calls, calls_to_build() + VERSIONS, "{what}");

        let (status, out, ..) = seen(&checks_with(&stand_ins));
        let wanted = format!("\nrevision {COMMIT}{changed}\n");
        assert_eq!(status, Some(0), "{what}: {out}");
        assert!(out.ends_with(&wanted), "{what}: {out}");
    }
}

const COMMIT: &str = "0123456789abcdef0123456789abcdef01234567";

#[test]
fn no_commit_is_named_where_it_is_another_than_before() {
    let another = "abcdef0123456789abcdef0123456789abcdef01";
    for (changes, changed) in [
        ("", ""),
        (
            r"; changes=' M a\n'",
            " with 1 uncommitted or untracked file(s): NOT the revision alone",
        ),
    ] {
        let stand_ins = format!("{LATER}commit={another}{changes}");
        let err = format!(
            "release build: the commit is not the one it was: 'revision: {COMMIT}{changed}' before, and now 'revision: {another}{changed}'\n"
        );
        let (status, out, said, _) = seen(&done("", &stand_ins));
        assert_eq!((status, out.as_str()), (Some(1), ""), "{said}");
        assert!(said.ends_with(&err), "{said}");

        let (status, out, ..) = seen(&checks_with(&stand_ins));
        assert_eq!(status, Some(1), "{out}");
        assert!(
            out.ends_with(&format!("FAIL  revision\n      {err}")),
            "{out}"
        );
    }

    // And where what it is given is no such line.
    let begun = format!("revision: {}", &COMMIT[..39]);
    for line in ["", "vertex", COMMIT, &begun, " with 1"] {
        let done = done_by("tree", "", |top| {
            let mut script = Command::new(top.join("tree/orchestration/release-build.sh"));
            script.args(["--revision", line]);
            script
        });
        let (status, out, err, _) = seen(&done);
        assert_eq!((status, out.as_str()), (Some(1), ""), "{line:?}: {err}");
        assert!(err.contains("the commit is not the one it was"), "{err}");
    }
}

#[test]
fn the_checks_start_without_what_earlier_builds_left_where_they_compile() {
    // By a `build.target` of the user's, in a directory of that target's name.
    let own =
        r#"arrange='cd "$top/tree" && mkdir -p target/own/debug && echo >target/own/debug/older'"#;
    let done = checks_with(own);
    let left = fs::read_to_string(done.top.join("left")).expect("a check was started");
    let mut wanted = before();
    wanted.retain(|file| !file.starts_with("target/") || !file.contains("/debug/"));
    wanted.extend(["orchestration/capped", "orchestration/checks.sh"].map(str::to_owned));
    wanted.sort();
    assert_eq!(left.lines().collect::<Vec<_>>(), wanted);

    // Where that cannot be, none is started.
    let link = |link| {
        (
            format!(
                "arrange='cd \"$top/tree\" && mv {link} ../away && ln -s \"$top/away\" {link}'"
            ),
            format!("{link} is a symbolic link, and nothing is removed through one"),
        )
    };
    let fails = r#"remove='case $* in */target/*) false ;; *) rm "$@" ;; esac'"#.to_owned();
    for (stand_ins, why) in [
        link("target"),
        link("target/debug"),
        link("target/x86_64-unknown-linux-gnu"),
        link("target/x86_64-unknown-linux-gnu/debug"),
        (
            fails,
            "target holds an earlier build that cannot be removed".to_owned(),
        ),
    ] {
        let done = checks_with(&stand_ins);
        let (status, out, _, calls) = seen(&done);
        let wanted = format!("pass  before cargo\nstopped: {{top}}/tree/{why}\n");
        assert_eq!((status, out), (Some(1), wanted));
        assert_eq!((calls, done.kept("tree")), (BEFORE, before()));
    }
}

#[test]
fn checks_names_no_revision_that_is_not_its_own() {
    let cannot = [
        (
            "a commit it cannot tell",
            "git_status=128",
            "git cannot tell the revision",
        ),
        (
            "changes it cannot tell",
            "changes_status=128",
            "git cannot tell what is changed here",
        ),
    ];
    let another = "git does not name {top}/tree as its top level, so the revision it tells is not this checkout's";
    let otherwise = OTHERWISE.map(|(what, stand_ins)| (what, stand_ins, another));
    for (what, stand_ins, why) in otherwise.into_iter().chain(cannot) {
        let done = checks_with(stand_ins);
        let (status, out, ..) = seen(&done);
        assert_eq!(status, Some(1), "{what}: {out}");
        let wanted = format!("FAIL  revision\n      release build: {why}\n");
        assert!(out.ends_with(&wanted), "{what}: {out}");
        assert!(!out.contains("\nrevision "), "{what}: {out}");
    }
    let done = checks_with(r"changes=' M a\n?? b\n'");
    let changed = "\nrevision 0123456789abcdef0123456789abcdef01234567 with 2 uncommitted or untracked file(s): NOT the revision alone\n";
    assert!(seen(&done).1.ends_with(changed), "{:?}", seen(&done));
}

#[test]
fn a_word_of_git_beside_what_is_changed_is_no_answer() {
    // Git passes over what it cannot look at, says so, and ends with status 0.
    let reason = "release build: git cannot tell what is changed here\n";
    for (warns, times) in [
        ("git-path", 2),
        ("names", 1),
        ("update-index", 1),
        ("status", 1),
        // Of each directory at the top: compiler, orchestration and target.
        ("check-ignore", 3),
    ] {
        for changes in ["", r"changes=' M a\n'"] {
            let stand_ins = format!("warns={warns} {changes}");
            let words = format!("warning: at {warns}\n").repeat(times);
            let wanted = format!("{words}{reason}");

            let (status, out, err, _) = seen(&done("--revision", &stand_ins));
            let refused = (Some(1), String::new(), wanted.clone());
            assert_eq!((status, out, err), refused, "{stand_ins}");

            let (status, out, ..) = seen(&done("", &stand_ins));
            assert_eq!((status, out.as_str()), (Some(1), ""), "{stand_ins}");

            let (status, out, ..) = seen(&checks_with(&stand_ins));
            assert_eq!(status, Some(1), "{stand_ins}: {out}");
            let shown = wanted.lines().map(|line| format!("      {line}\n"));
            let shown = format!("FAIL  revision\n{}", shown.collect::<String>());
            assert!(out.ends_with(&shown), "{stand_ins}: {out}");
            assert!(!out.contains("\nrevision "), "{stand_ins}: {out}");
        }
    }
}

#[test]
fn checks_shows_what_git_warns_of_where_it_names_the_commit() {
    let (status, out, ..) = seen(&checks_with("warns=rev-parse"));
    assert_eq!(status, Some(0), "{out}");
    let wanted =
        "\n      warning: at rev-parse\nrevision 0123456789abcdef0123456789abcdef01234567\n";
    assert!(out.ends_with(wanted), "{out}");
}

#[test]
fn a_stop_leaves_nothing_behind_and_names_no_revision() {
    // `done_by` requires that no temporary file is left.
    for signal in ["HUP", "INT", "TERM"] {
        let in_git = format!("during='kill -{signal} $PPID'");
        let recipe = done_by("tree", &in_git, |top| {
            let mut env = Command::new("env");
            env.arg(SIGNALS)
                .arg(top.join("tree/orchestration/release-build.sh"))
                .arg("--revision");
            env
        });
        let wanted = (
            Some(1),
            String::new(),
            "release build: stopped\n".to_owned(),
            "",
        );
        assert_eq!(seen(&recipe), wanted, "{signal}");

        let in_a_check =
            format!("[ \"$1\" != orchestration/check_doctests.sh ] || kill -{signal} $PPID");
        let checks = checks_with(&in_a_check);
        let (status, out, err, calls) = seen(&checks);
        assert_eq!((status, err.as_str()), (Some(1), ""), "{signal}: {out}");
        assert!(calls.ends_with("check_doctests.sh\n"), "{signal}: {calls}");
    }
}

#[test]
fn checks_without_a_place_for_the_log_starts_none() {
    let done = done_by("tree", "", |top| {
        with_the_real_checks(top, &["tree"]);
        fs::remove_dir(top.join("tmp")).expect("no temporary directory");
        Command::new(top.join("tree/orchestration/checks.sh"))
    });
    let (status, out, err, calls) = seen(&done);
    assert_eq!((status, out.as_str(), calls), (Some(1), "", ""), "{err}");
    assert!(err.contains("{top}/tmp"), "{err}");
}
