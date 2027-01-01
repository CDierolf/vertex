//! The tree, the stand-ins and the runs that the tests of
//! `orchestration/release-build.sh` share. `release_recipe.rs` says what they
//! are for.

mod checkout;
mod clean;
mod identity;
mod scripts;

use crate::common::{Run, Scratch, copy_while_none_starts, output_of};
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::Command;

/// Every stand-in: one script, which acts by the name it is started under.
///
/// It notes the call of each of Cargo's commands, and the environment of
/// Cargo's and Git's, and does what the case says:
/// `$top/case` may set any of the words below. An executable is a file that
/// holds the word `good`, or another for one that is not entered at
/// `vertex_entry`. Only `put` touches it, so that an older one stays where
/// the script leaves it. `hash` is what gives the digest of standard input,
/// and `$n` counts the digests asked for. `arrange` changes the case's
/// directory before the script has looked at it, and `remove` is what `rm`
/// does. `toplevel` is the checkout that Git names, and `during` what
/// happens while it looks for changes, which it must be asked for by arguments
/// that leave none out. An `old` Git does not know how to leave the attributes
/// in the checkout out, and `known` is the status of one that is asked whether
/// it does. `rm` refuses a path outside the case's directory, and one with a `..`
/// in it, which could lead there: so an `rm` that the recipe finds by PATH
/// removes only what is the case's own, whatever a defect makes of its paths.
/// When Cargo starts to build, `$top/left` gets every file of the checkout.
/// What a stand-in says itself begins with `stand-in:`.
pub const STAND_IN: &str = r#"#!/bin/sh
name=${0##*/}
top=$(cd "${0%/*}/.." && pwd)
[ "$name" != check_before_cargo.sh ] || top=${top%/tree}
file() { echo "     Running tests/$1.rs (target/debug/deps/$1-0123456789abcdef)"; }
unit() { echo "     Running unittests src/main.rs (target/debug/deps/vertex-0123456789abcdef)"; }
put() { mkdir -p "${built%/*}" && echo "$1" >"$built"; }
said() { echo "command under test: ${1:-$VERTEX_COMMAND}"; }
refuses=0 arrange=: remove='rm "$@"' build='put good' build_status=0 lint_status=0 version_status=0 git_status=0
toplevel=$(pwd -P) top_status=0 changes='' changes_status=0 during=: no_path='' names_status=0 index_status=0 old=0 known=0 library=$top/libc.a hash=sha256sum comment_status=0
comment='  [     0]  GCC: one\n  [     9]  Linker: two\n'
tests='file internal; file release_recipe; file help; said; file usage; echo "test a ... $(said)"'
. "$top/case"
while :; do
    case "$old $name $1" in
    "1 git --attr-source="*) echo "stand-in: unknown option: $1" >&2 && exit 129 ;;
    *" git --attr-source="*) shift ;;
    *" git -c") shift 2 ;;
    *) break ;;
    esac
done
case $name in
git | readelf | sha256sum | rm) ;;
*) echo "$name $*" >>"$top/calls" ;;
esac
case "$name $1" in
"check_before_cargo.sh "*)
    echo "stand-in: before cargo"
    eval "$arrange"
    exit "$refuses"
    ;;
"cargo --version" | "rustc --version")
    echo "$name 1.2.3 (stand-in)"
    exit "$version_status"
    ;;
"cargo "* | "git "*)
    case "$*" in
    "rev-parse --show-toplevel") note=show-toplevel ;;
    "rev-parse --git-path "*) note=git-path ;;
    "ls-files -s "*) note=names ;;
    *) note=$1 ;;
    esac
    env | grep -v -E '^(PWD|OLDPWD|SHLVL|_)=' | sort >"$top/environment-$note"
    ;;
esac
case "$name $1" in
"rm "*)
    for path; do
        case $path in
        */../* | */..) ;;
        -* | "$top"/*) continue ;;
        esac
        echo "rm $*" >>"$top/calls"
        echo "stand-in: rm of what is not this case's: $path"
        exit 1
    done
    PATH=/usr/bin:/bin && eval "$remove"
    ;;
"cargo build")
    echo "stand-in: builds"
    (cd "$top/tree" && find * ! -type d | LC_ALL=C sort) >"$top/left"
    case " $* " in *" --release "*) profile=release ;; *) profile=debug ;; esac
    built=$top/tree/target/x86_64-unknown-linux-gnu/$profile/vertex
    eval "$build"
    exit "$build_status"
    ;;
"cargo test") eval "$tests" ;;
"cargo clippy")
    echo "stand-in: lints"
    exit "$lint_status"
    ;;
"cc "*) echo "$library" ;;
"git rev-parse")
    case $2 in
    --show-toplevel) echo "$toplevel" && exit "$top_status" ;;
    --git-path)
        echo ".git/$3"
        [ "$3" != "$no_path" ]
        exit
        ;;
    esac
    echo 0123456789abcdef0123456789abcdef01234567 && exit "$git_status"
    ;;
"git status")
    if [ "$*" != "status --porcelain --untracked-files=all --ignore-submodules=none" ]; then
        echo "stand-in: git is not asked for every change: $*" >&2
        exit 97
    fi
    eval "$during"
    printf '%b' "$changes" && exit "$changes_status"
    ;;
"git version") exit "$known" ;;
"git ls-files") [ "$2" != -s ] || exit "$names_status" ;;
"git update-index") cat >"$top/names" && exit "$index_status" ;;
"readelf -p") printf "$comment" && exit "$comment_status" ;;
"readelf -sW") echo '     7: 0000000000001234   311 FUNC    GLOBAL HIDDEN    14 vertex_entry' ;;
"readelf -hW")
    for last; do :; done
    start=0x1000
    [ "$(cat "$last")" != good ] || start=0x1234
    echo '  Class:                             ELF64'
    echo '  Type:                              DYN (Position-Independent Executable file)'
    echo '  Machine:                           Advanced Micro Devices X86-64'
    echo "  Entry point address:               $start"
    ;;
"sha256sum "*)
    echo asked >>"$top/digests"
    n=$(wc -l <"$top/digests")
    PATH=/usr/bin:/bin
    eval "$hash"
    ;;
esac
"#;

/// The SHA-256 of `good` and a line feed, by `sha256sum`.
pub const GOOD: &str = "106675dc1490d5cdd6d1f0410731316ce93fc964c6cf6726e2b0d53e19688feb";
/// The line in the stand-in for `libc.a`, and the SHA-256 of that file.
pub const LIBRARY: &str = "GNU C Library (stand-in) stable release version 1.2";
pub const LIBRARY_SHA: &str = "965bbb6dcc7cb9ea625930f41fdbf933bfe03995f964c43f15584e41483b4687";

/// The flags of the static build, and those that also set the entry.
pub const STATIC: &str = "-C target-feature=+crt-static";
pub const FLAGS: &str = "-C target-feature=+crt-static -C link-arg=-Wl,-e,vertex_entry";

/// The calls of a run, in order, one to a line.
pub const BEFORE: &str = "check_before_cargo.sh \n";
pub const CC: &str = "cc -print-file-name=libc.a\n";
pub const BUILD: &str =
    "cargo build --locked --target x86_64-unknown-linux-gnu -p vertex-cli --bin vertex";
pub const TEST: &str = "cargo test -p vertex-cli --locked --no-fail-fast\n";
pub const LINT: &str = "cargo clippy --target x86_64-unknown-linux-gnu --workspace --all-targets --locked -- -D warnings\n";

/// The directories in which earlier builds left something, for the host and
/// for the target, and what Cargo leaves in each: its locks, a library that it
/// would link again when it takes it for fresh by the times of its sources,
/// and an executable linked with an older C library.
const BUILT: [&str; 4] = [
    "target/debug",
    "target/release",
    "target/x86_64-unknown-linux-gnu/debug",
    "target/x86_64-unknown-linux-gnu/release",
];
const IN_EACH: [&str; 6] = [
    ".cargo-build-lock",
    ".cargo-lock",
    "build/vertex-compiler/0123456789abcdef/out/older.rlib",
    "incremental/older.o",
    "vertex",
    "vertex.d",
];
/// The other files of the checkout.
const BESIDE: [&str; 6] = [
    "compiler/lib.rs",
    "orchestration/check_before_cargo.sh",
    "orchestration/release-build.sh",
    "target/.rustc_info.json",
    "target/CACHEDIR.TAG",
    "target/x86_64-unknown-linux-gnu/CACHEDIR.TAG",
];

/// Every file of a checkout that has built before, in order.
pub fn before() -> Vec<String> {
    let built = BUILT
        .iter()
        .flat_map(|directory| IN_EACH.map(|file| format!("{directory}/{file}")));
    let mut files: Vec<String> = built.chain(BESIDE.map(str::to_owned)).collect();
    files.sort();
    files
}

/// One run of the script. In its texts `{top}` is the case's directory and
/// `{given}` the file in it that the `--test` cases name.
pub struct Case {
    pub what: &'static str,
    pub arguments: &'static str,
    /// What the stand-ins do otherwise than well.
    pub stand_ins: &'static str,
    pub status: i32,
    pub out: String,
    /// Standard error, without what the stand-ins say.
    pub err: &'static str,
    pub calls: String,
}

/// What the script did.
pub struct Done {
    pub run: Run,
    pub top: PathBuf,
    pub calls: String,
    pub _scratch: Scratch,
}

impl Done {
    /// The environment that Cargo's or Git's `command` was given.
    pub fn environment(&self, command: &str) -> Vec<String> {
        fs::read_to_string(self.top.join(format!("environment-{command}")))
            .unwrap_or_else(|error| panic!("{command} was not started: {error}"))
            .lines()
            .map(str::to_owned)
            .collect()
    }

    /// The files of [`before`] that are still in the checkout `tree`.
    pub fn kept(&self, tree: &str) -> Vec<String> {
        let tree = self.top.join(tree);
        let mut kept = before();
        kept.retain(|file| tree.join(file).is_file());
        kept
    }
}

/// Runs the script on `arguments`, from a directory that is not the tree's,
/// with what earlier builds left in place and an environment full of what
/// must not reach the build. Every path has a space in it: the script removes
/// a directory, and a name that the shell split would be another's.
pub fn done(arguments: &str, stand_ins: &str) -> Done {
    done_in("tree", arguments, stand_ins)
}

/// The same in a checkout of another name, beside the one named `tree`.
pub fn done_in(checkout: &str, arguments: &str, stand_ins: &str) -> Done {
    done_by(checkout, stand_ins, |top| {
        let mut script = Command::new(top.join(checkout).join("orchestration/release-build.sh"));
        let fill = |word: &str| word.replace("{top}", &top.display().to_string());
        script.args(arguments.split_whitespace().map(fill));
        script
    })
}

/// What the command did that `command` gives for the case's directory, with
/// the same around it.
pub fn done_by(checkout: &str, stand_ins: &str, command: impl FnOnce(&Path) -> Command) -> Done {
    let scratch = Scratch::new();
    let top = fs::canonicalize(scratch.directory("a case")).expect("the scratch directory");
    let write = |name: &str, text: &str| fs::write(top.join(name), text).expect("a scratch file");
    for directory in ["bin", "elsewhere", "tmp"] {
        fs::create_dir_all(top.join(directory)).expect("a directory");
    }
    write("case", stand_ins);
    write("calls", "");
    write("libc.a", &format!("{LIBRARY}\n"));
    write("unnamed.a", "an archive\n");
    write("elsewhere/vertex", "good\n");
    write("elsewhere/wrong", "wrong\n");
    write("stand-in", STAND_IN);
    let mode = fs::Permissions::from_mode(0o755);
    fs::set_permissions(top.join("stand-in"), mode).expect("an executable file");
    for name in [
        "bin/cargo",
        "bin/rustc",
        "bin/cc",
        "bin/git",
        "bin/readelf",
        "bin/sha256sum",
        "bin/rm",
    ] {
        copy_while_none_starts(&top.join("stand-in"), &top.join(name));
    }
    let script = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../orchestration/release-build.sh");
    for tree in ["tree", checkout] {
        for file in before().iter().map(|file| format!("{tree}/{file}")) {
            let directory = top.join(&file);
            fs::create_dir_all(directory.parent().expect("a parent")).expect("a directory");
            write(&file, "good\n");
        }
        let orchestration = top.join(tree).join("orchestration");
        let check = orchestration.join("check_before_cargo.sh");
        copy_while_none_starts(&top.join("stand-in"), &check);
        copy_while_none_starts(&script, &orchestration.join("release-build.sh"));
    }

    let run = Run::of(output_of(
        command(&top)
            .current_dir(top.join("elsewhere"))
            .env_clear()
            .env("PATH", format!("{}/bin:/usr/bin:/bin", top.display()))
            .env("TMPDIR", top.join("tmp"))
            .envs([
                ("HOME", "/home"),
                ("CARGO_HOME", "/cargo"),
                ("RUSTUP_HOME", "/rustup"),
                ("RUSTUP_TOOLCHAIN", "1.2.3"),
                ("CARGO_BUILD_JOBS", "4"),
                ("LC_ALL", "C.UTF-8"),
                ("RUSTFLAGS", "-C opt-level=0"),
                ("CARGO_ENCODED_RUSTFLAGS", "-Cdebuginfo=2"),
                ("CARGO_BUILD_TARGET", "another"),
                ("CARGO_PROFILE_RELEASE_OPT_LEVEL", "0"),
                ("CARGO_TARGET_DIR", "/another"),
                ("RUSTC_WRAPPER", "/bin/false"),
                ("VERTEX_COMMAND", "/another"),
                ("GIT_DIR", "/another/.git"),
                ("GIT_WORK_TREE", "/another"),
                ("GIT_INDEX_FILE", "/another/.git/index"),
                ("GIT_LITERAL_PATHSPECS", "1"),
            ]),
    ));

    // Whatever became of it, it leaves no temporary file behind.
    let left = fs::read_dir(top.join("tmp")).map_or(0, Iterator::count);
    assert_eq!(left, 0, "left in TMPDIR: {stand_ins}");
    let read = |name: &str| fs::read_to_string(top.join(name)).expect("what a stand-in noted");
    Done {
        run,
        calls: read("calls"),
        top,
        _scratch: scratch,
    }
}

/// Runs each case and requires what it says, whole.
pub fn hold(cases: &[Case]) {
    for case in cases {
        let done = done(case.arguments, case.stand_ins);
        let top = done.top.display().to_string();
        let fill = |text: &str| {
            text.replace("{given}", "{top}/elsewhere/vertex")
                .replace("{top}", &top)
        };
        let err: String = done
            .run
            .lines()
            .iter()
            .filter(|line| !line.starts_with("stand-in: "))
            .map(|line| format!("{line}\n"))
            .collect();
        let found = (
            done.run.status,
            String::from_utf8_lossy(&done.run.stdout).into_owned(),
            err,
            done.calls,
        );
        let wanted = (
            Some(case.status),
            fill(&case.out),
            fill(case.err),
            fill(&case.calls),
        );
        assert_eq!(found, wanted, "{}", case.what);
    }
}

/// What a build of `profile` prints, with `changed` after the revision.
pub fn built(profile: &str, changed: &str) -> String {
    let file = format!("{{top}}/tree/target/x86_64-unknown-linux-gnu/{profile}/vertex");
    let release = if profile == "release" {
        " --release"
    } else {
        ""
    };
    format!(
        "executable: {file}\n\
         sha-256: {GOOD}\n\
         revision: 0123456789abcdef0123456789abcdef01234567{changed}\n\
         profile: {profile}\n\
         toolchain: rustc 1.2.3 (stand-in); cargo 1.2.3 (stand-in)\n\
         linker: GCC: one; Linker: two\n\
         C library: {LIBRARY}; {{top}}/libc.a, sha-256 {LIBRARY_SHA}\n\
         flags: RUSTFLAGS=\"{FLAGS}\" {BUILD}{release}\n\
         check: {file}: linked statically, and entered at vertex_entry, 0x1234\n"
    )
}

/// What stands after the revision where Git cannot tell what is changed.
pub const UNKNOWN: &str =
    ", NOT known to be the revision alone: only git 2.41 or newer can tell what is changed here";

/// The calls of a release build up to Cargo's, and those after it.
pub fn calls_to_build() -> String {
    format!("{BEFORE}{CC}{BUILD} --release\n")
}
pub const VERSIONS: &str = "cargo --version\nrustc --version\n";

/// Requires that Cargo's or Git's `command` was given exactly this
/// environment, with `flags`.
pub fn assert_environment(done: &Done, command: &str, flags: &str) {
    let top = done.top.display();
    let wanted = [
        format!("CARGO_BUILD_BUILD_DIR={top}/tree/target"),
        "CARGO_BUILD_JOBS=4".to_owned(),
        "CARGO_HOME=/cargo".to_owned(),
        format!("CARGO_TARGET_DIR={top}/tree/target"),
        "HOME=/home".to_owned(),
        "LC_ALL=C".to_owned(),
        format!("PATH={top}/bin:/usr/bin:/bin"),
        format!("RUSTFLAGS={flags}"),
        "RUSTUP_HOME=/rustup".to_owned(),
        "RUSTUP_TOOLCHAIN=1.2.3".to_owned(),
        format!("TMPDIR={top}/tmp"),
    ];
    assert_eq!(done.environment(command), wanted, "{command}");
}
