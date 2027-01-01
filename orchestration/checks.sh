#!/bin/sh
# The checks every revision must pass, each run with limits.
# Prints one line for each check and the revision they ran on.
# Exits with 1 when any check fails. The others still run, unless it is the
# first: nothing is built in a checkout that the check before Cargo refuses.
#
# It builds into target/ of this checkout and nowhere else: cargo reuses a
# build made from another worktree when the files it looks at are older,
# so a shared target directory can report another revision's results.
set -u
# The root by its whole path: `$(dirname "$0")` or `$(pwd)` would lose a line
# break at the end of a name and give what lies beside it. A root with a line
# break in it is refused, as orchestration/release-build.sh does. And by -P:
# what is above a symbolic link is above the directory it leads to, for the
# shell as for the system.
unset CDPATH
case $0 in */*) here=${0%/*} ;; *) here=. ;; esac
cd -P "$here/.." || exit 2
root=$PWD
case $root in *'
'*)
    echo "${0##*/}: the path of this checkout has a line break in it, and no check works in such a place" >&2
    exit 2
    ;;
esac
CARGO_TARGET_DIR=$root/target
export CARGO_TARGET_DIR
# A Cargo configuration's build.build-dir moves Cargo's intermediate files
# even when CARGO_TARGET_DIR is set; the environment decides this one too.
CARGO_BUILD_BUILD_DIR=$root/target
export CARGO_BUILD_BUILD_DIR
# The tests start the command that Cargo builds with them, unless this names
# another: only the test of the release build gives it one, the file it says.
unset VERTEX_COMMAND
log=$(mktemp -d)
trap 'rm -rf "$log"' EXIT
failed=0

# Git with these of the caller's variables and no other. GIT_DIR,
# GIT_INDEX_FILE and GIT_WORK_TREE would give the revision and the changes of
# another repository.
git() {
    env -i PATH="$PATH" LC_ALL=C ${HOME:+HOME="$HOME"} git "$@"
}

# What is changed or added here, by git's own list, whatever its configuration
# says: each of these settings can keep a change out of it, and some are set
# for other reasons. What the checkout's own rules ignore, in .gitignore and
# .git/info/exclude, is not in it. The user's list is the one exception: what it
# holds is for every repository, and it may name a file that Cargo finds here.
changes() {
    git -c status.showUntrackedFiles=normal -c core.excludesFile=/dev/null \
        -c core.trustctime=true -c core.checkStat=default -c core.fileMode=true \
        -c core.ignoreCase=false -c core.fsmonitor=false \
        status --porcelain --ignore-submodules=none
}

check() {
    name=$1
    shift
    if "$@" >"$log/out" 2>&1; then
        printf 'pass  %s\n' "$name"
        passed=1
    else
        printf 'FAIL  %s\n' "$name"
        tail -n 40 "$log/out" | sed 's/^/      /'
        failed=1
        passed=0
    fi
}

# Prints the lines of the last check's output that match, when it passed.
# When it failed, the lines are in what was printed already.
counts() {
    if [ "$passed" -eq 1 ]; then
        grep -E "$1" "$log/out" | sed 's/^/      /'
    fi
}

check "before cargo"  orchestration/check_before_cargo.sh
counts '^(tracked under target/|Cargo configurations|toolchain files): 0$'
if [ "$passed" -eq 0 ]; then
    echo "stopped: nothing is built in a checkout that orchestration/check_before_cargo.sh refuses"
    exit 1
fi
check "format"        orchestration/capped cargo fmt --all --check
check "lint"          orchestration/capped cargo clippy --workspace --all-targets --locked -- -D warnings
check "test"          orchestration/capped cargo test --workspace --locked
grep -E '^test result:' "$log/out" | sed 's/^/      /'
check "test of the sources" orchestration/capped orchestration/check_sources_test.sh
counts '^test of the sources:'
check "documentation" env RUSTDOCFLAGS="-D warnings" orchestration/capped cargo doc --workspace --no-deps --locked
check "no doctests"   orchestration/capped orchestration/check_doctests.sh
counts '^doctests:'
check "task board"    python3 -I orchestration/check_board.py
check "harness"       python3 -I orchestration/check_harness.py
check "test of the mutation tool" python3 -I orchestration/test_mutate.py
counts '^Ran '

# The official command (ADR-0015, option A): linked statically and entered at
# vertex_entry. The recipe checks the file it built, and the tests of the
# command, a start in secure-execution mode among them, run again on it. When
# the recipe fails it names no file, and the last check fails too.
check "static lint"   orchestration/capped orchestration/release-build.sh --lint
check "release build" orchestration/capped orchestration/release-build.sh
counts '^(executable|sha-256|revision|profile|toolchain|linker|C library|flags|check): '
built=$(sed -n 's/^executable: //p' "$log/out")
check "test of the release build" orchestration/capped orchestration/release-build.sh --test "$built"
counts '^tested: '

# Conformance (VTX-011), on the file the recipe built and on no other: the
# runner asks the recipe what it is, and says NOT CONFORMANCE, status 4, of an
# ordinary build. Its own tests come first, on stand-ins, and then on that
# file and on the ordinary build, which the check "test" left there. When the
# recipe failed there is no file to name, and the last two fail too.
check "test of the conformance runner" orchestration/capped python3 -I tests/conformance/test_runner.py
counts '^Ran '
check "test of what is conformance" orchestration/capped python3 -I tests/conformance/test_official.py "$built" target/debug/vertex
counts '^Ran '
check "conformance"   orchestration/capped python3 -I tests/conformance/run.py "$built"
counts '^(conformance fixtures|two errors, never counted as conformance|result): '

# The release package (VTX-036): its tests, on stand-ins, and the release
# build linked once more, for the linker's own list of the files it opened:
# each must belong to a component of docs/release/components.json. It comes
# last, since it puts the file it links in the place of the one tested above.
check "test of the release package" orchestration/capped python3 -I -B -m unittest discover -s orchestration/release
counts '^(Ran |package: |linked: )'

# The revision of this checkout, or none: git's configuration can name another
# top level. Asked as orchestration/check_before_cargo.sh asks it.
#
# git does not look at a file marked as unchanged or as left out of the working
# tree, and its list is silent about it: `ls-files -v` gives those another
# letter than H, or M for one in conflict. They are counted, and not refused. In
# a sparse checkout the mark is right, but what it leaves out is missing from
# the build, which can succeed without it.
toplevel=$(git rev-parse --show-toplevel && printf .)
if [ "$toplevel" != "$root
." ] || ! head=$(git rev-parse HEAD) || ! changes=$(changes) || ! marks=$(git ls-files -v); then
    echo "FAIL  revision"
    echo "      git does not name $root as its top level, or cannot tell its commit or its changes"
    exit 1
fi
changed=$(printf '%s\n' "$changes" | grep -c .)
unseen=$(printf '%s\n' "$marks" | grep -c '^[^HM] ')
but=
[ "$changed" -eq 0 ] || but="$changed uncommitted or untracked file(s)"
[ "$unseen" -eq 0 ] || but="${but:+$but and }$unseen file(s) that git is told not to look at"
printf 'revision %s%s\n' "$head" "${but:+ with $but: NOT the revision alone}"
exit "$failed"
