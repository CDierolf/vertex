#!/bin/sh
# VTX-030, the review of pull request #114 (F1, 2026-12-21): the runs that
# answer it, four capped jobs at once, release builds.
#   J1: VTX-030-secure2.sh, ENVS="fifo fifonofull", base and head;
#   J2: the same for plainstatic and static (the prototype);
#   J3: VTX-030-secure2.sh, all seven environments, staticrw (the entry
#       with O_RDWR|O_NOFOLLOW on every closed descriptor,
#       VTX-030-entry-rw.patch); then V3 (VTX-030-secure-end.sh) for head,
#       static, staticrw and staticnb;
#   J4: VTX-030-secure2.sh, all seven environments, staticnb (the C
#       library's modes with O_NONBLOCK, cleared by fcntl(F_SETFL, 0) once
#       the file is on its number, VTX-030-entry-nb.patch).
# CASE_SECONDS=3 everywhere (V2 had 10; no case of V2 came near it).
#   EVIDENCE=... SCRATCH=... CAPPED=... VTX-030-variants-run.sh
#
# Expected, written before any of these runs and committed before them
# (2026-12-21). A "wait" is status 124 at the time limit. "In the start"
# means before any code of the command but the entry: the C library's check
# or the entry's own open. A wait in `check /dev/stdin` or `check l2` where
# the descriptor read holds the FIFO is the command reading it, which
# ADR-0012 already records outside secure-execution mode ("with a FIFO
# there it waits").
#   1. base, head and plainstatic, fifo: a wait in the start in every state
#      with descriptor 1 or 2 closed (15 states, 120 rows each), the C
#      library's O_RDONLY open of the FIFO; no signal anywhere.
#      fifonofull: 139 in every state with descriptor 0 closed (9 states, 72
#      rows); a wait in the start in every other state with 1 or 2 closed (10
#      states, 80 rows). Where nothing is closed, fifo and fifonofull give
#      the same rows whole. The reviewer agent's probe found the same for
#      head and plainstatic.
#   2. static, the prototype: a wait in the start in every state with any
#      descriptor closed (19 states, 152 rows), in both environments: the
#      entry's O_WRONLY or O_RDONLY open of the FIFO. Where nothing is
#      closed, its rows equal head's whole.
#   3. staticrw: no signal and no wait in the start in any of the seven
#      environments. In fifo and fifonofull its rows are the same whole (it
#      never opens /dev/full), and every closed descriptor holds the FIFO
#      for reading and writing, as the runtime gives it outside
#      secure-execution mode; it waits only where the command reads the FIFO
#      (`check /dev/stdin` with 0 closed or a path, `check l2` with 2 closed
#      or a path). Against head in fifo, where head does not wait in the
#      start: equal whole but for `check /dev/stdin` with only 0 closed
#      (head 1, source-too-large, from /dev/full; staticrw a wait).
#      In the five environments of V2 its rows equal the prototype's whole
#      but where the command writes to a closed descriptor 1 or 2: there the
#      write succeeds (`--help` with 1 closed: 0 where the prototype gives
#      2), in dev, nullonly and nullfile, and in nullfile the bytes land in
#      the regular file at /dev/null (the row's dev[null N] note); in nodev
#      and fullonly, where /dev/null cannot be opened, every row is the
#      prototype's.
#   4. staticnb: no signal and no wait in the start in any of the seven
#      environments. In fifo and fifonofull its rows are the same whole: a
#      closed 0 gets the placeholder (an open for writing of a FIFO without
#      a reader fails with ENXIO), a closed 1 or 2 the FIFO's reading end;
#      `check /dev/stdin` with 0 closed gives 2 ("Permission denied"), as in
#      fullonly; it waits only where the command reads the FIFO (`check l2`
#      with 2 closed or a path, `check /dev/stdin` with 0 a path). In the
#      five environments of V2 every row equals the prototype's whole.
#   5. V3, under limits 1 to 3: staticrw and staticnb equal static's rows
#      whole, all 72; head and static as in V3 before.
set -u
# EVIDENCE: vertex-evidence/VTX-030 (bin/, drivers/, rows/); SCRATCH: the
# directory holding lib/launch4 and run2/ to run5/ (ok.vtx, bad.vtx, priv/);
# CAPPED: orchestration/capped.
E=${EVIDENCE:?}; S=${SCRATCH:?}; C=${CAPPED:?}
D=$E/drivers
B=$E/bin
O=$E/rows/secure2
mkdir -p "$O" || exit 2
export LAUNCH=$S/lib/launch4 CASE_SECONDS=3
echo "start $(date -Is)"
RUNS=$S/run2 ENVS="fifo fifonofull" "$C" unshare -r -m sh "$D/VTX-030-secure2.sh" \
    base="$B/vertex-base-release" head="$B/vertex-head-release" > "$O/fifo-base-head.txt" 2> "$O/fifo-base-head.err" &
RUNS=$S/run3 ENVS="fifo fifonofull" SECURE_CHECK="$B/vertex-head-release" "$C" unshare -r -m sh "$D/VTX-030-secure2.sh" \
    plainstatic="$B/vertex-plainstatic-release" static="$B/vertex-static-release" > "$O/fifo-plainstatic-static.txt" 2> "$O/fifo-plainstatic-static.err" &
(RUNS=$S/run4 SECURE_CHECK="$B/vertex-head-release" "$C" unshare -r -m sh "$D/VTX-030-secure2.sh" \
    staticrw="$B/vertex-staticrw-release" > "$O/all-staticrw.txt" 2> "$O/all-staticrw.err"
 RUNS=$S/run4 "$C" unshare -r -m sh "$D/VTX-030-secure-end.sh" \
    head="$B/vertex-head-release" static="$B/vertex-static-release" staticrw="$B/vertex-staticrw-release" \
    staticnb="$B/vertex-staticnb-release" > "$O/end-variants.txt" 2> "$O/end-variants.err") &
RUNS=$S/run5 SECURE_CHECK="$B/vertex-head-release" "$C" unshare -r -m sh "$D/VTX-030-secure2.sh" \
    staticnb="$B/vertex-staticnb-release" > "$O/all-staticnb.txt" 2> "$O/all-staticnb.err" &
wait
echo "end $(date -Is)"
for f in "$O"/*.txt; do echo "$(basename "$f"): $(tail -n 1 "$f")"; done
