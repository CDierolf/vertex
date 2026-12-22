#!/bin/sh
# VTX-030 (2026-12-21): J3's and J4's runs of VTX-030-secure2.sh again, after
# its nodev case was added (they had stopped after dev with `exit 92`). The
# same command lines as VTX-030-variants-run.sh's, whose expectations they
# keep; V3 (end-variants.txt) is not run again, since its driver was not
# affected.
set -u
E=${EVIDENCE:?}; S=${SCRATCH:?}; C=${CAPPED:?}
D=$E/drivers; B=$E/bin; O=$E/rows/secure2
export LAUNCH=$S/lib/launch4 CASE_SECONDS=3
echo "start $(date -Is)"
RUNS=$S/run4 SECURE_CHECK="$B/vertex-head-release" "$C" unshare -r -m sh "$D/VTX-030-secure2.sh" \
    staticrw="$B/vertex-staticrw-release" > "$O/all-staticrw.txt" 2> "$O/all-staticrw.err" &
RUNS=$S/run5 SECURE_CHECK="$B/vertex-head-release" "$C" unshare -r -m sh "$D/VTX-030-secure2.sh" \
    staticnb="$B/vertex-staticnb-release" > "$O/all-staticnb.txt" 2> "$O/all-staticnb.err" &
wait
echo "end $(date -Is)"
