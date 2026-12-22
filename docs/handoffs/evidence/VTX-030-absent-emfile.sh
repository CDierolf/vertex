#!/bin/sh
# VTX-030, the review of pull request #114 at d8b37b4 (the reviewer agent's
# N8): with /dev/null absent, does the static command's abort at open-file
# limits 1 and 2 have one cause, the limit, or two? Adapted from the reviewer
# agent's probe (its uuc and cuc at limit 1, debug), with the other pairs and
# the release build added.
#
#   E=<vertex-evidence>/VTX-030 W=<an empty scratch directory> \
#       orchestration/capped unshare -r -m sh VTX-030-absent-emfile.sh
#
# E is the evidence folder: its bin/ and lib/ are read, never written. W is
# where the cases run. Standard output gets the kernel, each binary's
# SHA-256, /dev as the cases see it, and for each case its status and the
# trace lines of the command after its execve, with process IDs taken out.
#
# /dev is an empty tmpfs holding only fd, stdin, stdout and stderr, as E66's
# `absent` has it (VTX-026-mx-matrix.sh). Each case starts with standard
# input ok.vtx, output o and error e. launch4 then closes (c) or opens "/"
# O_PATH (p) on descriptors 0 to 2 as the state says, sets the open-file limit
# L soft and hard, and execs the command with `check ok.vtx`, under strace.
# Nothing here writes to /dev/null, and PATH is the system's.
#
# Expected, written on 2026-12-22 before the first run:
#  - debug 00a3df4d..., release e2a2f0b5...; /dev holds fd, stderr, stdin and
#    stdout, and no null, before the cases and after them.
#  - The 14 pairs of state and limit where static gives 134 and head the
#    loader's 127 (limit 1: pcc pcp pcu ppc puc ucc ucp ucu upc uuc; limit 2:
#    ppc puc upc uuc), debug, and the 10 at limit 1, release. In each, every
#    descriptor below the limit is open, and the lowest closed one, N, is at
#    or above it. Each case: poll of three entries = -1 EINVAL, twice (B2R's
#    start, then the runtime's); fcntl(F_GETFD) = 0 on each descriptor below
#    N, and -1 EBADF on N; openat(AT_FDCWD, "/dev/null", O_RDWR) = -1 EMFILE,
#    since the kernel takes a descriptor number before it looks the path up;
#    then SIGABRT, status 134, nothing on either stream. One cause: the limit.
#  - cuc at limit 1, debug and release, one of ADR-0016's row 12 pairs in
#    `absent`, where head gives 134 too: fcntl(0, F_GETFD) = -1 EBADF;
#    openat("/dev/null") = -1 ENOENT, number 0 being free; then SIGABRT,
#    status 134. Two causes: the limit made poll fail, and /dev/null is not
#    there.
set -u
: "${E:?E must name the evidence folder, vertex-evidence/VTX-030}"
: "${W:?W must name an empty scratch directory}"
PATH=/usr/bin:/bin
export PATH
if [ ! -d "$W" ] || [ -n "$(ls -A "$W")" ]; then
    echo "W is not an empty directory" >&2
    exit 2
fi
cp "$E/bin/vertex-static" "$E/bin/vertex-static-release" "$E/lib/launch4" \
    "$E/lib/ok.vtx" "$W/" || exit 2
mount -t tmpfs -o mode=755 none /dev || { echo "no mount namespace" >&2; exit 2; }
ln -s /proc/self/fd /dev/fd
ln -s /proc/self/fd/0 /dev/stdin
ln -s /proc/self/fd/1 /dev/stdout
ln -s /proc/self/fd/2 /dev/stderr
if [ -e /dev/null ] || [ -h /dev/null ]; then
    echo "/dev/null exists" >&2
    exit 2
fi
cd "$W" || exit 2
echo "# kernel $(uname -r)"
for b in vertex-static vertex-static-release; do
    echo "# $b $(sha256sum < "$b" | cut -c1-64)"
done
echo "# /dev before the cases: $(ls -A /dev | tr '\n' ' ')"

# run BINARY STATE LIMIT
run() {
    b=$1; st=$2; lim=$3
    fl=""; i=0
    for s in $(echo "$st" | sed 's/./& /g'); do
        case $s in c) fl="$fl -c $i" ;; p) fl="$fl -p $i" ;; esac
        i=$((i + 1))
    done
    t="trace-$b-$st-n$lim.txt"
    : > o; : > e
    strace -f -o "$t" -e trace=execve,poll,fcntl,openat,tgkill \
        sh -c "exec 0<ok.vtx 1>o 2>e; exec ./launch4 $fl -n $lim:$lim -- ./$b check ok.vtx"
    status=$?
    echo "== $b, $st, limit $lim: status $status; standard output $(wc -c < o) bytes, standard error $(wc -c < e) bytes"
    awk -v x="execve(\"./$b\"" 'on { print } index($0, x) == 1 || index($0, " " x) { on = 1 }' "$t" |
        sed -e 's/^[0-9][0-9]* *//' \
            -e 's/tgkill([0-9]*, [0-9]*,/tgkill(PID, PID,/' \
            -e 's/si_pid=[0-9]*/si_pid=PID/'
}

for b in vertex-static vertex-static-release; do
    for st in pcc pcp pcu ppc puc ucc ucp ucu upc uuc; do
        run "$b" "$st" 1
    done
    if [ "$b" = vertex-static ]; then
        for st in ppc puc upc uuc; do
            run "$b" "$st" 2
        done
    fi
    run "$b" cuc 1
done
echo "# /dev after the cases: $(ls -A /dev | tr '\n' ' ')"
