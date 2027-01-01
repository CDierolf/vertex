#!/bin/sh
# Fails unless rustdoc finds no doctest in any crate of the workspace.
#
# ADR-0011 (docs/decisions/0011-file-size-limit.md) has every code block in
# a doc comment tagged `text`, because a doctest is compiled as a crate of
# its own, outside the lint tables that forbid `unsafe`. The project's own
# reading of doc comments is a test; this is rustdoc's reading of the same
# thing, so that the two can disagree in public.
#
# It counts what rustdoc reports: one "Doc-tests" section for each library
# crate, each followed by "running 0 tests" and a result line that says
# "0 filtered out", since a doctest that a filter skips is still a doctest.
# Anything else fails, including output this script does not recognise.
# Cargo's colour and quiet settings are fixed here, because either changes
# the lines this script reads.
#
# It runs what the repository builds, so outside CI run it with limits:
#     orchestration/capped orchestration/check_doctests.sh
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

out=$(CARGO_TERM_COLOR=never CARGO_TERM_QUIET=false cargo test --doc --workspace --locked 2>&1)
status=$?
printf '%s\n' "$out"
if [ "$status" -ne 0 ]; then
    printf 'doctests: cargo test --doc failed with status %s\n' "$status"
    exit 1
fi

crates=$(printf '%s\n' "$out" | grep -c '^ *Doc-tests ')
runs=$(printf '%s\n' "$out" | grep -c '^running [0-9][0-9]* tests\{0,1\}$')
empty=$(printf '%s\n' "$out" | grep -c '^running 0 tests$')
unfiltered=$(printf '%s\n' "$out" | grep -c '^test result: .*; 0 filtered out;')
if [ "$crates" -eq 0 ] || [ "$runs" -ne "$crates" ] || [ "$empty" -ne "$runs" ] || [ "$unfiltered" -ne "$crates" ]; then
    printf 'doctests: %s crate(s), %s run(s), %s of them empty, %s with nothing filtered out: a doc comment holds a code block that rustdoc compiles, or the output was not understood\n' "$crates" "$runs" "$empty" "$unfiltered"
    exit 1
fi
printf 'doctests: 0 in each of %s crate(s)\n' "$crates"
