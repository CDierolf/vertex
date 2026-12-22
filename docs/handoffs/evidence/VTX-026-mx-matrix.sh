#!/bin/sh
# VTX-026, the implementing step: E66's matrix in one environment, for one
# binary, keeping both streams whole (VTX-026-mx-case.sh).
#
# Rebuilt from try-090's rv-matrix.sh (a copy of the reviewer agent's
# review-75b-tools/mx2/rv-matrix.sh; kept in
# vertex-scratch-evidence/try-090/mx-out.tar.gz), which try-092 ran for E66.
# Changes, and nothing else:
#   - the launcher, the preloads and the directory of the sources come from
#     the environment (LAUNCH, EXCL, CLOEXEC_ERR, CLOEXEC_KILL, RUNS);
#   - the binary is copied to $PRIV/vertex, and run from there, so that
#     every binary runs under the same path and in case directories of the
#     same names ($PRIV/cN, N counted in the same order): the loader's
#     message, which names the program, and a message that names a case
#     directory are then the same for two binaries that behave the same,
#     and no normalisation is needed for either. The copy's SHA-256 is
#     checked against the binary's, and both are in the header line.
#
# Run INSIDE `unshare -r -m`; it mounts a private tmpfs over $RUNS/priv for
# the case directories, and for every ENV but dev an empty tmpfs over /dev.
#   VTX-026-mx-matrix.sh ENV BINARY LABEL OUTFILE CONFIG...
set -u
env=$1; bin=$2; label=$3; outfile=$4; shift 4
here=$(cd "$(dirname "$0")" && pwd)
RUNS=${RUNS:?}; export RUNS
: "${LAUNCH:?}" "${EXCL:?}" "${CLOEXEC_ERR:?}" "${CLOEXEC_KILL:?}"
export LAUNCH EXCL CLOEXEC_ERR CLOEXEC_KILL
PRIV=$RUNS/priv
mount -t tmpfs -o mode=755,size=512m none "$PRIV" || exit 81
cp "$bin" "$PRIV/vertex" || exit 82
want=$(sha256sum < "$bin" | cut -c1-64)
have=$(sha256sum < "$PRIV/vertex" | cut -c1-64)
[ "$want" = "$have" ] || exit 83
VERTEX=$PRIV/vertex; export VERTEX
prog='fn main() -> i64 {
    return 5
}'
case $env in
    dev) NOCAPS=1; export NOCAPS ;;
    *)
        : > "$PRIV/realnull"
        mount --bind /dev/null "$PRIV/realnull" || exit 90
        mount -t tmpfs -o mode=755 none /dev || exit 91
        ln -s /proc/self/fd /dev/fd
        ln -s /proc/self/fd/0 /dev/stdin
        ln -s /proc/self/fd/1 /dev/stdout
        ln -s /proc/self/fd/2 /dev/stderr
        case $env in
            absent) ;;
            dir) mkdir /dev/null ;;
            dangling) ln -s /nonexistent-null /dev/null ;;
            nodevmount)
                : > /dev/null
                mount --bind "$PRIV/realnull" /dev/null || exit 92
                mount -o remount,bind,nodev /dev/null || exit 93 ;;
            mode000) : > /dev/null; chmod 000 /dev/null; NOCAPS=1; export NOCAPS ;;
            ro) : > /dev/null; chmod 444 /dev/null; NOCAPS=1; export NOCAPS ;;
            fifo) mkfifo -m 666 /dev/null ;;
            prog) printf '%s\n' "$prog" > /dev/null; chmod 666 /dev/null ;;
            regular) : > /dev/null; chmod 666 /dev/null ;;
            *) exit 94 ;;
        esac ;;
esac
pre=""
[ "${NOCAPS:-0}" = 1 ] && pre="setpriv --securebits=+noroot,+noroot_locked --"
echo "# $env $label $want (run as $VERTEX, $have): ls -ld /dev/null: $(ls -ld /dev/null 2>&1 | sed 's/ [A-Z][a-z][a-z] [ 0-9][0-9] [0-9:]* / DATE /'); probe: $(timeout 2 $pre "$RUNS/openrw" /dev/null 2>&1)" >> "$outfile"
n=0
for config in "$@"; do
    for state in ${STATES:-uuu uuc uup ucu ucc ucp upu upc upp cuu cuc cup ccu ccc ccp cpu cpc cpp puu puc pup pcu pcc pcp ppu ppc ppp}; do
        for cmd in "check ok.vtx" "check bad.vtx" "check missing.vtx" "build ok.vtx -o out" \
                   "--help" "-h" "frob" "" "check /dev/stdin" "check /dev/stdout" \
                   "check /dev/stderr" "check l2" "build ok.vtx -o l1" "build ok.vtx -o l2" \
                   "build bad.vtx -o l2" "build missing.vtx -o l2" \
                   "check /proc/self/fd/0@D/ok.vtx" "build ok.vtx -o /proc/self/fd/1@D/x1" \
                   "build ok.vtx -o l0" "build /dev/stdin -o out"; do
            n=$((n + 1))
            [ "$env" = prog ] && printf '%s\n' "$prog" > /dev/null
            [ "$env" = regular ] && : > /dev/null
            sh "$here/VTX-026-mx-case.sh" "$PRIV/c$n" "$env" "$config" "$state" $cmd >> "$outfile"
        done
    done
done
echo "# done $env $label $n cases" >> "$outfile"
