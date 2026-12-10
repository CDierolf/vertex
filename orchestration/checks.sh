#!/bin/sh
# The checks every revision must pass, each run with limits.
# Prints one line for each check and the revision they ran on.
# Exits with 1 when any check fails.
#
# It builds into target/ of this checkout and nowhere else: cargo reuses a
# build made from another worktree when the files it looks at are older,
# so a shared target directory can report another revision's results.
set -u
root=$(cd "$(dirname "$0")/.." && pwd)
cd "$root" || exit 2
CARGO_TARGET_DIR=$root/target
export CARGO_TARGET_DIR
# A Cargo configuration's build.build-dir moves Cargo's intermediate files
# even when CARGO_TARGET_DIR is set; the environment decides this one too.
CARGO_BUILD_BUILD_DIR=$root/target
export CARGO_BUILD_BUILD_DIR
log=$(mktemp -d)
trap 'rm -rf "$log"' EXIT
failed=0

check() {
    name=$1
    shift
    if "$@" >"$log/out" 2>&1; then
        printf 'pass  %s\n' "$name"
    else
        printf 'FAIL  %s\n' "$name"
        tail -n 40 "$log/out" | sed 's/^/      /'
        failed=1
    fi
}

check "before cargo"  orchestration/check_before_cargo.sh
grep -E '^(tracked under target/|Cargo configurations): 0$' "$log/out" | sed 's/^/      /'
check "format"        orchestration/capped cargo fmt --all --check
check "lint"          orchestration/capped cargo clippy --workspace --all-targets --locked -- -D warnings
check "test"          orchestration/capped cargo test --workspace --locked
grep -E '^test result:' "$log/out" | sed 's/^/      /'
check "documentation" env RUSTDOCFLAGS="-D warnings" orchestration/capped cargo doc --workspace --no-deps --locked
check "no doctests"   orchestration/capped orchestration/check_doctests.sh
grep -E '^doctests:' "$log/out" | sed 's/^/      /'
check "task board"    python3 -I orchestration/check_board.py
check "harness"       python3 -I orchestration/check_harness.py

changes=$(git status --porcelain | wc -l | tr -d ' ')
if [ "$changes" -eq 0 ]; then
    printf 'revision %s\n' "$(git rev-parse HEAD)"
else
    printf 'revision %s with %s uncommitted or untracked file(s): NOT the revision alone\n' "$(git rev-parse HEAD)" "$changes"
fi
exit "$failed"
