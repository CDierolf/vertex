#!/bin/sh
# VTX-026, the implementing step (ADR-0012 W4, "The evidence the implementing
# step must bring"): one case of E66's matrix, keeping both streams whole.
#
# try-092's rv-case.sh was try-090's, a copy of the reviewer agent's
# review-75b-tools/mx2/rv-case.sh with the launcher and preloads given by the
# environment; try-092 added the two configurations of the filter on
# O_CLOEXEC. This copy is rebuilt from try-090's (kept in
# vertex-scratch-evidence/try-090/mx-out.tar.gz) with three changes, and
# nothing else:
#   - cloexecerr and cloexeckill preload $CLOEXEC_ERR and $CLOEXEC_KILL, as
#     VTX-026-repro-lib.sh does;
#   - after E66's nine fields it prints four more: O: and E:, all of
#     standard output and of standard error in base64 (base64 -w0); F:, the
#     SHA-256 of every regular file the case directory holds afterwards
#     besides o and e (ok.vtx, bad.vtx, what the command made, a link
#     replaced by a file), sorted by name; N:, all of /dev/null in base64
#     where it is a regular file afterwards, and "-" where it is not;
#   - $RUNS, not $H, holds ok.vtx and bad.vtx.
# E66's nine fields are made exactly as before (status; the first 40 bytes of
# standard output by od -c, cut to 60 characters; the first 300 bytes of
# standard error, newlines as |, cut to 220; files made; links replaced; and
# /dev/null's first 60 bytes where it is a file), so that today's rows here
# can be held against E66's.
#
#   VTX-026-mx-case.sh DIR LABEL CONFIG STATE ARGUMENT...
# STATE: three letters for descriptors 0, 1, 2: u usable (0 ok.vtx, 1 o, 2 e),
#   c closed, p "/" opened O_PATH. CONFIG: free | a policy of the launcher |
#   nN (limit) | excl (a /dev/null that admits one open at a time, preloaded)
#   | cloexecerr | cloexeckill. The literal @D in an argument is replaced by
#   the case directory.
# Environment: VERTEX, LAUNCH, EXCL, CLOEXEC_ERR, CLOEXEC_KILL, RUNS;
#   NOCAPS=1 starts the command without root's capabilities in the namespace;
#   CASE_SECONDS (default 3).
set -u
dir=$1; label=$2; config=$3; state=$4; shift 4
RUNS=${RUNS:?}
mkdir "$dir" || exit 99
cp "$RUNS/ok.vtx" "$RUNS/bad.vtx" "$dir/" || exit 99
cd "$dir" || exit 99
ln -s /proc/self/fd/0 l0; ln -s /proc/self/fd/1 l1; ln -s /proc/self/fd/2 l2
: > o; : > e
flags=""; i=0
for s in $(echo "$state" | sed 's/./& /g'); do
    case $s in c) flags="$flags -c $i" ;; p) flags="$flags -p $i" ;; esac
    i=$((i + 1))
done
pre=""
case $config in
    free) ;;
    n[0-9]) flags="$flags -n ${config#n}:${config#n}" ;;
    excl) pre="LD_PRELOAD=$EXCL" ;;
    cloexecerr) pre="LD_PRELOAD=$CLOEXEC_ERR" ;;
    cloexeckill) pre="LD_PRELOAD=$CLOEXEC_KILL" ;;
    *) flags="$flags -s $config" ;;
esac
set -- $(for a in "$@"; do printf '%s\n' "$a" | sed "s|@D|$dir|g"; done)
nocaps=""
[ "${NOCAPS:-0}" = 1 ] && nocaps="setpriv --securebits=+noroot,+noroot_locked --"
timeout -k 1 "${CASE_SECONDS:-3}" $nocaps sh -c "exec 0<ok.vtx 1>o 2>e; $pre exec $LAUNCH $flags -- \"\$VERTEX\" \"\$@\"" sh "$@"
status=$?
case $status in
    124) shown="124(timeout)" ;;
    129|1[3-5][0-9]) shown="$status(sig$((status - 128)))" ;;
    *) shown=$status ;;
esac
out=$(head -c 40 o | od -An -c | tr -s ' \n' ' ' | cut -c1-60)
err=$(head -c 300 e | tr '\n' '|' | cut -c1-220)
made=$(ls -A | grep -v -x -e o -e e -e ok.vtx -e bad.vtx -e 'l[012]' | tr '\n' ' ')
replaced=""
for l in l0 l1 l2; do if [ -f "$l" ] && [ ! -h "$l" ]; then replaced="$replaced$l "; fi; done
nullnow=""
[ -f /dev/null ] && nullnow=" null[$(head -c 60 /dev/null | tr '\n' '|')]"
whole_out=$(base64 -w0 < o)
whole_err=$(base64 -w0 < e)
digests=""
for f in $(ls -A | LC_ALL=C sort); do
    case $f in o|e) continue ;; esac
    if [ -f "$f" ] && [ ! -h "$f" ]; then
        digests="$digests$f:$(sha256sum < "$f" | cut -c1-64),"
    fi
done
whole_null=-
[ -f /dev/null ] && whole_null=$(base64 -w0 < /dev/null)
printf '%s | %s | %s | %s | %s | out[%s] | err[%s] | made[%s] | replaced[%s]%s | O:%s | E:%s | F:%s | N:%s\n' \
    "$label" "$config" "$state" "$*" "$shown" "$out" "$err" "$made" "$replaced" "$nullnow" \
    "$whole_out" "$whole_err" "$digests" "$whole_null"
