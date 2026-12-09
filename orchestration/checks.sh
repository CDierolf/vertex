#!/bin/sh
# The checks every revision must pass, each run with limits.
# Prints one line for each check and the revision they ran on.
# Exits with 1 when any check fails.
set -u
root=$(cd "$(dirname "$0")/.." && pwd)
cd "$root" || exit 2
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

check "format"        orchestration/capped cargo fmt --all --check
check "lint"          orchestration/capped cargo clippy --workspace --all-targets --locked -- -D warnings
check "test"          orchestration/capped cargo test --workspace --locked
grep -E '^test result:' "$log/out" | sed 's/^/      /'
check "documentation" env RUSTDOCFLAGS="-D warnings" orchestration/capped cargo doc --workspace --no-deps --locked
check "task board"    python3 -I orchestration/check_board.py
check "harness"       python3 -I orchestration/check_harness.py

printf 'revision %s%s\n' "$(git rev-parse HEAD)" "$(git diff --quiet HEAD 2>/dev/null || echo ' with uncommitted changes')"
exit "$failed"
