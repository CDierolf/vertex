#!/bin/sh
# Fails when git tracks anything under target/ at the root of the checkout.
#
# Cargo builds into target/, and .gitignore leaves it out. A file added
# there by force is a build output that comes with the checkout: in a fresh
# clone Cargo took such outputs of a crate as fresh, where git wrote them
# after the crate's sources, as it writes target/ after compiler/, and did
# not compile those sources, so every check passed on code that no tracked
# source holds (found by the implementing step of VTX-025, pull request
# #61). The test of the sources that ADR-0011 adds does not read target/,
# and cannot tell a tracked file there from one a build made. Git can.
#
# target/ at the root is where orchestration/checks.sh and CI make Cargo
# build: both set CARGO_TARGET_DIR and CARGO_BUILD_BUILD_DIR, and with both
# set a Cargo configuration's build.target-dir and build.build-dir moved
# nothing (Cargo 1.100.1, run by the coordinator).
#
# It reads the index, so a file that is staged and not yet committed counts.
# It builds and runs nothing, so it needs no limits.
set -u
root=$(cd "$(dirname "$0")/.." && pwd)
cd "$root" || exit 2
if ! tracked=$(git ls-files -- target); then
    echo "git ls-files failed: cannot tell what is tracked under target/"
    exit 2
fi
if [ -n "$tracked" ]; then
    echo "tracked under target/, which must hold only what a build makes:"
    printf '%s\n' "$tracked" | sed 's/^/  /'
    exit 1
fi
echo "tracked under target/: 0"
