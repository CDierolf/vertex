#!/bin/sh
"$(dirname "$0")/probe_snapshot.sh" "after the step Test" long
# Fails unless the test of the sources is seen to run, from its own file,
# with every test in it run and passing.
#
# ADR-0011 (docs/decisions/0011-file-size-limit.md) rests its one exception
# to the ban on `unsafe` on that test, tools/cli/tests/unsafe_exception.rs.
# `cargo test --workspace` runs it among the others and says nothing when it
# does not: with `test = false` or `required-features` on its target,
# `autotests = false` in the package, or tools/cli dropped from the
# workspace's members, every check passed with the test not run (the
# reviewer agent of pull request #63). The only trace was fewer result
# lines: 23 for the first two, 7 for the third and 2 for the last, where
# there had been 24.
#
# So it is run here by name, and Cargo's own lines are read: the "Running"
# line must name tests/unsafe_exception.rs, exactly one "running N tests"
# line must follow with N at least 1, and the result line must say N passed
# and nothing failed, ignored or filtered out. Anything else fails,
# including output this script does not recognise. Cargo's colour and quiet
# settings are fixed here, because either changes the lines this script
# reads.
#
# It does not judge what the test's binary holds: a change to
# tools/cli/tests/unsafe_exception.rs, to tools/cli/tests/source_rules/ or
# to tools/cli/tests/common/, which that file compiles in with `mod common;`,
# is a change to the test, which review reads. A test added to any of them
# that writes a result line of its own to standard output and ends the
# process passed this check with a rule's finding never reported (the
# reviewer agent of pull request #64): libtest captures `println!`, not a
# write to `std::io::stdout()`.
#
# It runs what the repository builds, so outside CI run it with limits:
#     orchestration/capped orchestration/check_sources_test.sh
set -u
# The root by its whole path: `$(dirname "$0")` or `$(pwd)` would lose a line
# break at the end of a name and give what lies beside it. A root with a line
# break in it is refused, as orchestration/release-build.sh does. And by -P:
# what is above a symbolic link is above the directory it leads to, for the
# shell as for the system.
unset CDPATH
case $0 in */*) here=${0%/*} ;; *) here=. ;; esac
cd -P "$here/.." || exit 2
case $PWD in *'
'*)
    echo "${0##*/}: the path of this checkout has a line break in it, and no check works in such a place" >&2
    exit 2
    ;;
esac

out=$(CARGO_TERM_COLOR=never CARGO_TERM_QUIET=false cargo test -p vertex-cli --test unsafe_exception --locked 2>&1)
status=$?
printf '%s\n' "$out"
if [ "$status" -ne 0 ]; then
    printf 'test of the sources: cargo test failed with status %s\n' "$status"
    exit 1
fi

named=$(printf '%s\n' "$out" | grep -c '^ *Running tests/unsafe_exception\.rs (')
binaries=$(printf '%s\n' "$out" | grep -c '^ *Running ')
runs=$(printf '%s\n' "$out" | grep -c '^running [0-9][0-9]* tests\{0,1\}$')
count=$(printf '%s\n' "$out" | sed -n 's/^running \([0-9][0-9]*\) tests\{0,1\}$/\1/p' | head -n 1)
count=${count:-0}
passed=$(printf '%s\n' "$out" | grep -c "^test result: ok\. $count passed; 0 failed; 0 ignored; 0 measured; 0 filtered out;")
if [ "$named" -ne 1 ] || [ "$binaries" -ne 1 ] || [ "$runs" -ne 1 ] || [ "$count" -lt 1 ] || [ "$passed" -ne 1 ]; then
    printf 'test of the sources: %s binary(ies) run, %s of them tests/unsafe_exception.rs, %s run(s), %s test(s), %s result line(s) with all of them passed and none ignored or filtered out: the test did not run whole, or the output was not understood\n' "$binaries" "$named" "$runs" "$count" "$passed"
    exit 1
fi
printf 'test of the sources: %s passed, none ignored or filtered out\n' "$count"
