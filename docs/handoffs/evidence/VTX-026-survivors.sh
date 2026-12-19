#!/bin/sh
# VTX-026, the implementing step: the eleven mutants that survived
# `cargo test` and that a run outside the tests can reach (the handoff,
# "Mutation"), each run on the cases that should tell it from the command as
# built at the step's head. The mutants are debug builds of the step's tree
# with one mutation each (VTX-026-mutations.json), made in a scratch
# worktree by the mutation run's build-mutants step.
#
#   VTX-026-survivors.sh
# Environment: BIN (vertex-base, vertex-head, vertex-head-release and
# mutants/vertex-m1 to -m11), LIB (launch4, excl-null.so, cloexec-err.so,
# cloexec-kill.so), RUNS (ok.vtx, bad.vtx, openrw, an empty priv/), OUT,
# CAPPED, PYTHON (an interpreter by its own path, for VTX-026-end.py).
#
# Expected, written before the run (2026-12-18), from the mutation and the
# rows E66 and this step measured:
#   m1  no dup, a fresh open for each      VTX-026-repro-F5.sh, as B2R:
#   m2  the dup's source never recorded       NOT as expected (status 1): under
#                                            `excl` the second open fails, so
#                                            the start fills ccu with
#                                            placeholders where /dev/null
#                                            opens: --help 2, check /dev/stdin 2
#   m3  fcntl's other errors read closed   VTX-026-repro-F1.sh, as B2R: NOT as
#   m8  every fcntl error read closed         expected: cuu under getflerr
#                                            without /dev/null fills, 0, where
#                                            B2R leaves it to the runtime, 134
#   m4  the line when standard error is    VTX-026-repro-issue69.sh, as B2R:
#       unusable instead                     NOT as expected: cuu under
#   m5  the end's status 3                    epollerr ends with no line (m4,
#   m7  the end writes no line                m7) or with status 3 (m5)
#   m9  /dev/null opened with O_CLOEXEC    VTX-026-repro-R75-GPT-1.sh, as B2R
#                                            (debug; the release lines are the
#                                            head's release build): NOT as
#                                            expected, --help with 1 closed
#                                            under cloexecerr gives 2, not 0
#   m4, m5, m6, m7, m11                    VTX-026-end.py, part 2, against the
#                                            head: m4 and m7 write nothing where
#                                            standard error is a pipe or a file
#                                            (the head's 164 bytes); m5 gives 3
#                                            in all 24; m6 141 where standard
#                                            error is a broken pipe and 153
#                                            where it is a file at its size
#                                            limit 0; m11 141 at the broken
#                                            pipe; part 1 the same for all
#   m10 /dev/null opened read-only         E66's matrix in `ro` (/dev/null
#                                            mode 444, without root's
#                                            capabilities), states cuu, ucu and
#                                            ccu, config free: the head fills
#                                            (0, 1 or 2 by the command line),
#                                            m10's open succeeds read-only, it
#                                            returns, and the runtime's O_RDWR
#                                            open fails: 134 in all 60 rows
set -u
: "${BIN:?}" "${LIB:?}" "${RUNS:?}" "${OUT:?}" "${CAPPED:?}" "${PYTHON:?}"
here=$(cd "$(dirname "$0")" && pwd)
mkdir -p "$OUT"
LAUNCH=$LIB/launch4 EXCL=$LIB/excl-null.so CLOEXEC_ERR=$LIB/cloexec-err.so CLOEXEC_KILL=$LIB/cloexec-kill.so
export LAUNCH EXCL CLOEXEC_ERR CLOEXEC_KILL RUNS
M=$BIN/mutants
repro() {
    m=$1; name=$2; shift 2
    work=$OUT/$m-$name
    mkdir "$work" || exit 2
    case $name in issue69|F1) ns="unshare -r -m" ;; *) ns="" ;; esac
    VERTEX_SECONDS=600 "$CAPPED" env WORK="$work" VERTEX_BASE="$BIN/vertex-base" VERTEX_B2R="$M/vertex-$m" "$@" \
        $ns sh "$here/VTX-026-repro-$name.sh" > "$OUT/$m-$name.out" 2>&1
    echo "$m $name: exit $? | $(head -n 1 "$OUT/$m-$name.out")"
}
for m in m1 m2; do repro $m F5; done
for m in m3 m8; do repro $m F1; done
for m in m4 m5 m7; do repro $m issue69; done
repro m9 R75-GPT-1 VERTEX_BASE_RELEASE="$BIN/vertex-base-release" VERTEX_B2R_RELEASE="$BIN/vertex-head-release"
echo "end cases: head m4 m5 m6 m7 m11"
VERTEX_SECONDS=600 "$CAPPED" unshare -r -m "$PYTHON" -I "$here/VTX-026-end.py" "$LAUNCH" "$RUNS" \
    head="$BIN/vertex-head" m4="$M/vertex-m4" m5="$M/vertex-m5" m6="$M/vertex-m6" m7="$M/vertex-m7" \
    m11="$M/vertex-m11" > "$OUT/end-mutants.out" 2>&1
echo "end-mutants: exit $?"
grep -E '^(m[0-9]+ against|DIFFERS)' "$OUT/end-mutants.out" | cut -c1-200
for b in head m10; do
    if [ $b = head ]; then bin=$BIN/vertex-head; else bin=$M/vertex-m10; fi
    STATES="cuu ucu ccu" VERTEX_SECONDS=600 "$CAPPED" unshare -r -m sh "$here/VTX-026-mx-matrix.sh" \
        ro "$bin" "$b" "$OUT/ro-$b.txt" free > "$OUT/ro-$b.log" 2>&1
    echo "ro $b: exit $? | $(grep -c -v '^#' "$OUT/ro-$b.txt") rows: $(grep -v '^#' "$OUT/ro-$b.txt" | cut -d'|' -f5 | sort | uniq -c | tr -s ' \n' ' ')"
done
