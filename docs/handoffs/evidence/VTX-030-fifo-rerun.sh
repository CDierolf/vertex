#!/bin/sh
# VTX-030 (2026-12-21): J1's and J2's runs of VTX-030-variants-run.sh again
# (fifo and fifonofull for base, head, plainstatic and static), which
# orchestration/capped stopped at its default limit of 600 seconds. The same
# driver, environments and CASE_SECONDS as there, and the expectations of
# that script's header, unchanged; one binary a job, four jobs at once, and
# capped's wall-clock limit raised to 1800 seconds by VERTEX_SECONDS, which
# capped reads (orchestration/capped, its header).
set -u
E=${EVIDENCE:?}; S=${SCRATCH:?}; C=${CAPPED:?}
D=$E/drivers; B=$E/bin; O=$E/rows/secure2
export LAUNCH=$S/lib/launch4 CASE_SECONDS=3 VERTEX_SECONDS=1800 ENVS="fifo fifonofull"
echo "start $(date -Is)"
n=2
for l in base head plainstatic static; do
    RUNS=$S/run$n SECURE_CHECK="$B/vertex-head-release" "$C" unshare -r -m sh "$D/VTX-030-secure2.sh" \
        $l="$B/vertex-$l-release" > "$O/fifo-$l.txt" 2> "$O/fifo-$l.err" &
    n=$((n + 1))
done
wait
echo "end $(date -Is)"
for f in "$O"/fifo-*.txt; do echo "$(basename "$f"): $(tail -n 1 "$f")"; done
