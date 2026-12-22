#!/bin/bash
# VTX-026, the implementing step: E1 (250 cases, /dev in place) and E25 (168
# cases in each of six environments) for today's command and the command as
# built at the step's head, debug and release, keeping both streams whole.
# One capped job per matrix, environment and binary, in a user and mount
# namespace of its own; at most four at once. Rebuilt from try-069's
# run-e1.sh and m/run-*.sh.
#   VTX-026-em-run.sh
# Environment: BIN, OUT, RUNS, CAPPED, as VTX-026-mx-run.sh; optional,
# added on 2026-12-18 and changing nothing when unset, MAXJOBS, the jobs at
# once (by default 4, never more).
#
# Expected, written before the run (2026-12-17), as E66 found for B2R and
# E62 for B2Q, in each build:
#   - E1: the built command's row equals today's in all 250, both streams
#     whole included;
#   - E25: in dev, all 168 equal; in absent, dir, dangling, nodevmount and
#     mode000, today's gives 134 in 147 rows each and the built command
#     0 x41, 1 x33, 2 x73 there, and the other 21 rows equal today's whole.
set -u
: "${BIN:?}" "${OUT:?}" "${RUNS:?}" "${CAPPED:?}"
export RUNS
here=$(cd "$(dirname "$0")" && pwd)
mkdir -p "$OUT/e1" "$OUT/e25" "$OUT/e1-release" "$OUT/e25-release"
job() {
    kind=$1; env=$2; b=$3; suf=$4; out=$OUT/$kind$suf
    echo "start $kind $env $b$suf $(date -Is)" >> "$out/LOG"
    VERTEX_SECONDS=3600 "$CAPPED" unshare -r -m sh "$here/VTX-026-em-matrix.sh" \
        "$kind" "$env" "$BIN/vertex-$b$suf" "$b" "$out/$env-$b.txt" > "$out/log-$env-$b.txt" 2>&1
    echo "exit $?" >> "$out/log-$env-$b.txt"
    echo "end $kind $env $b$suf $(date -Is)" >> "$out/LOG"
}
max=${MAXJOBS:-4}
case $max in [1-4]) ;; *) echo "MAXJOBS must be 1 to 4" >&2; exit 64 ;; esac
running=0
for suf in "" -release; do
    for spec in "e1 dev" "e25 dev" "e25 absent" "e25 dir" "e25 dangling" "e25 nodevmount" "e25 mode000"; do
        set -- $spec
        for b in base head; do
            if [ "$running" -ge "$max" ]; then wait -n; running=$((running - 1)); fi
            job "$1" "$2" "$b" "$suf" &
            running=$((running + 1))
        done
    done
done
wait
echo "all done $(date -Is)" >> "$OUT/e1/LOG"
