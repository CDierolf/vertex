#!/bin/bash
# VTX-026, the implementing step: E66's matrices, debug and release, for
# today's command and the command as built at the step's head, keeping both
# streams whole. Rebuilt from try-090's run-mx.sh and run-mx-release.sh
# (vertex-scratch-evidence/try-090/mx-out.tar.gz) with try-092's two
# configurations of the filter on O_CLOEXEC in every environment, which is
# E66's matrix (VTX-026-matrix-summary.md, "The matrix (E66)"): debug, ten
# environments, the 16 launcher filters, cloexecerr and cloexeckill
# everywhere, the five limits in dev and absent, excl in dev, fifo, prog and
# regular (104,760 rows a binary); release, dev and absent, 17 configurations
# (18,360 rows a binary). One capped job per environment and binary, each in
# a user and mount namespace of its own; at most four jobs, so four cases,
# at once. One output file per job.
#
#   VTX-026-mx-run.sh debug|release
# Environment: BIN (the binaries: BIN/vertex-base, BIN/vertex-head, and
# -release), OUT (the directory for the rows), RUNS (a directory with
# ok.vtx, bad.vtx, openrw and an empty priv/), LAUNCH, EXCL, CLOEXEC_ERR,
# CLOEXEC_KILL, CAPPED (orchestration/capped). Optional, added on
# 2026-12-18 to finish a run that was cut off, and changing nothing when
# unset: ONLY, the environments to run (by default all of the build's),
# and MAXJOBS, the jobs at once (by default 4, never more).
#
# Expected, written before the run (2026-12-17):
#   - where today's command does not give 134, the built command's row
#     equals today's in all thirteen fields: status, E66's prefixes, files
#     made and links replaced, both streams whole, the digests of the files
#     left, and /dev/null: 0 rows differ, debug and release. The release
#     binary is try-092's B2R release byte for byte; the debug binary differs
#     from try-092's B2R only in its build ID and in two line numbers of
#     panic locations in tools/cli/src/report.rs (105 and 112 become 106 and
#     113, the doc comment of `help` being a line longer), which a row would
#     show only if the command panicked there, which E66 never saw;
#   - where today's gives 134, the built command gives what E66's B2R gave:
#     debug 58,420 rows, 0 x2,118, 1 x1,539, 2 x13,763, 134 x28,520,
#     159 x12,480; release 8,740 rows, 236 / 169 / 2,435 / 3,820 / 2,080;
#   - today's rows equal E66's rows of today's command in E66's nine fields,
#     once E66's path of the binary and of its case directories is read as
#     this run's. The kernel is 7.0.0-48 where E66's was 7.0.0-43.
set -u
mode=${1:?debug or release}
: "${BIN:?}" "${OUT:?}" "${RUNS:?}" "${LAUNCH:?}" "${EXCL:?}" "${CLOEXEC_ERR:?}" "${CLOEXEC_KILL:?}" "${CAPPED:?}"
export RUNS LAUNCH EXCL CLOEXEC_ERR CLOEXEC_KILL
here=$(cd "$(dirname "$0")" && pwd)
F16="free epollerr epollkill fcntlerr fcntlkill getflerr getflkill fcntlnosys getflnosys pollinval pollerr pollkill pollnomem pollnosys sockerr sockkill"
F18="$F16 cloexecerr cloexeckill"
LIMITS="n1 n2 n3 n4 n5"
R17="free fcntlkill getflkill fcntlerr getflerr fcntlnosys getflnosys pollinval pollerr pollkill epollerr epollkill n1 n3 n4 cloexecerr cloexeckill"
if [ "$mode" = release ]; then
    SUF=-release; out=$OUT/mx-release
    specs=("dev 3 $R17" "absent 3 $R17")
else
    SUF=; out=$OUT/mx
    specs=("dev 3 $F18 $LIMITS excl" "absent 3 $F18 $LIMITS" "fifo 1 $F18 excl"
           "prog 3 $F18 excl" "regular 3 $F18 excl" "dir 3 $F18" "dangling 3 $F18"
           "nodevmount 3 $F18" "mode000 3 $F18" "ro 3 $F18")
fi
mkdir -p "$out"
job() {
    env=$1; b=$2; secs=$3; shift 3
    echo "start $env $b$SUF $(date -Is)" >> "$out/LOG"
    CASE_SECONDS=$secs VERTEX_SECONDS=7200 "$CAPPED" unshare -r -m sh "$here/VTX-026-mx-matrix.sh" \
        "$env" "$BIN/vertex-$b$SUF" "$b" "$out/$env-$b.txt" "$@" > "$out/log-$env-$b.txt" 2>&1
    echo "exit $?" >> "$out/log-$env-$b.txt"
    echo "end $env $b$SUF $(date -Is)" >> "$out/LOG"
}
max=${MAXJOBS:-4}
case $max in [1-4]) ;; *) echo "MAXJOBS must be 1 to 4" >&2; exit 64 ;; esac
running=0
for spec in "${specs[@]}"; do
    set -- $spec
    env=$1; secs=$2; shift 2
    case " ${ONLY:-$env} " in *" $env "*) ;; *) continue ;; esac
    for b in base head; do
        if [ "$running" -ge "$max" ]; then wait -n; running=$((running - 1)); fi
        job "$env" "$b" "$secs" "$@" &
        running=$((running + 1))
    done
done
wait
echo "all done $(date -Is)" >> "$out/LOG"
