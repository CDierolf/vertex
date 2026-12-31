#!/bin/sh
# VTX-026, the implementing step: the nine scripts VTX-026-repro-*.sh on
# today's command and the command as built at the step's head (as
# VERTEX_B2R), debug, and release where a script has release lines; then
# with B2S and B2Q given too, where a script lists their lines; then
# R75-GPT-2's and R75d-1's with today's command given as B2R, which must
# print "NOT as expected" (E71 ran the same three passes on try-092's
# binaries). try-093's repro71/run.sh was lost with its scratch directory;
# this is rebuilt from E63's and E71's accounts (the handoff's table).
#   VTX-026-repro-run.sh
# Environment: BIN (vertex-base, vertex-head and -release), OLD (try-090's
# bin/, for vertex-b2s and vertex-b2q), LIB (launch4, excl-null.so,
# cloexec-err.so, cloexec-kill.so, close-filter.so, close-preexec), OUT (a
# directory for each run's output and work), CAPPED.
#
# Expected, written before the run (2026-12-17): every pass "as expected"
# with status 0, but the last, where both scripts print "NOT as expected"
# and exit 1.
set -u
: "${BIN:?}" "${OLD:?}" "${LIB:?}" "${OUT:?}" "${CAPPED:?}"
here=$(cd "$(dirname "$0")" && pwd)
mkdir -p "$OUT"
LAUNCH=$LIB/launch4 EXCL=$LIB/excl-null.so CLOEXEC_ERR=$LIB/cloexec-err.so CLOEXEC_KILL=$LIB/cloexec-kill.so
CLOSE_FILTER=$LIB/close-filter.so CLOSE_PREEXEC=$LIB/close-preexec
export LAUNCH EXCL CLOEXEC_ERR CLOEXEC_KILL CLOSE_FILTER CLOSE_PREEXEC
one() {
    pass=$1; name=$2; shift 2
    work=$OUT/$pass-$name
    mkdir "$work" || exit 2
    case $name in issue69|issue79|F1|F4) ns="unshare -r -m" ;; *) ns="" ;; esac
    VERTEX_SECONDS=600 "$CAPPED" env WORK="$work" "$@" $ns sh "$here/VTX-026-repro-$name.sh" > "$OUT/$pass-$name.out" 2>&1
    echo "$pass $name: exit $? | $(head -n 1 "$OUT/$pass-$name.out")"
}
base="VERTEX_BASE=$BIN/vertex-base VERTEX_B2R=$BIN/vertex-head"
release="VERTEX_BASE_RELEASE=$BIN/vertex-base-release VERTEX_B2R_RELEASE=$BIN/vertex-head-release"
for name in issue69 issue79 F1 F4 F5; do one alone "$name" $base; done
for name in F2 R75-GPT-1 R75-GPT-2 R75d-1; do one alone "$name" $base $release; done
for name in issue69 issue79 F1 F4 F5; do one with-b2s "$name" $base VERTEX_B2S="$OLD/vertex-b2s"; done
one with-b2s F2 $base $release VERTEX_B2S="$OLD/vertex-b2s" VERTEX_B2S_RELEASE="$OLD/vertex-b2s-release"
one with-b2q R75-GPT-1 $base $release VERTEX_B2Q="$OLD/vertex-b2q" VERTEX_B2Q_RELEASE="$OLD/vertex-b2q-release"
for name in R75-GPT-2 R75d-1; do
    one today-as-b2r "$name" VERTEX_BASE="$BIN/vertex-base" VERTEX_B2R="$BIN/vertex-base" \
        VERTEX_BASE_RELEASE="$BIN/vertex-base-release" VERTEX_B2R_RELEASE="$BIN/vertex-base-release"
done
