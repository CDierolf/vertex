#!/bin/sh
# VTX-026, the implementing step (try-094, 2026-12-18): E66's timing on the release builds, after every
# matrix had ended: VTX-026-timing.c's tool (lib/timing), 1,000 runs of each
# binary, interleaved, from fork to the end of waitpid. As E66: `check
# ok.vtx` in two rounds and `--help` in one, all three descriptors usable;
# and, not run by E66, `check ok.vtx` with standard input closed before
# exec, where the start opens /dev/null, duplicates nothing, closes it, and
# the runtime opens it again (W4's row D).
#
# Expected, written before the run: medians within a few per cent of each
# other, as E66 found (968.6 and 966.6 us today against 975.2 and 975.3 us
# B2R; --help 928.9 against 926.7 us), and statuses 0 in every run; with
# standard input closed, the built command a few microseconds slower at
# most (one poll, one open, one close more). These runs cannot tell a
# difference of that size from noise.
E=${TRY094:?set TRY094 to the folder of the run}  # the stored run used vertex-evidence/VTX-026/try-094
S=/tmp/claude-1000/s/405684836971/scratchpad
C=$S/wt-026code/orchestration/capped
T=$S/run/lib/timing
B=$E/bin
cd "$S/run" || exit 2
echo "# $(date -Is) load: $(cut -d' ' -f1-3 /proc/loadavg), $(nproc) processors"
for round in 1 2; do
    echo "## check ok.vtx, round $round"
    "$C" "$T" 1000 ok.vtx "$B/vertex-base-release" "$B/vertex-head-release" -- check ok.vtx
done
echo "## --help"
"$C" "$T" 1000 ok.vtx "$B/vertex-base-release" "$B/vertex-head-release" -- --help
echo "## check ok.vtx, standard input closed"
"$C" "$T" -c 1000 ok.vtx "$B/vertex-base-release" "$B/vertex-head-release" -- check ok.vtx
echo "# $(date -Is) load: $(cut -d' ' -f1-3 /proc/loadavg)"
