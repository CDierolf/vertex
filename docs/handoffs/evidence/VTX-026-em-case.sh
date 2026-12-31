#!/bin/sh
# VTX-026, the implementing step: one case of E1 or E25, keeping both streams
# whole, in the row format of VTX-026-mx-case.sh, so that VTX-026-streams.py
# checks and compares them.
#
# Rebuilt from try-069's e1/e1-case.sh (E1) and m/case.sh (E25), kept in
# vertex-scratch-evidence/try-069_e1.tar.gz and try-069_m.tar.gz, which
# try-090 and try-092 ran for E26 and E66. As there: the case's directory
# holds ok.vtx and bad.vtx, the links l0, l1 and l2 to /proc/self/fd/0 to 2
# and lout to /dev/stdout, and the empty files o and e; standard input is
# ok.vtx, standard output o and standard error e; then dash closes the
# descriptors CLOSED names and replaces itself with the command, timeout
# being outside; with NOCAPS=1 the command starts without root's
# capabilities in the namespace. Changes: the row is the thirteen fields of
# VTX-026-mx-case.sh, its state the three letters of CLOSED (none uuu, 0 cuu,
# 012 ccc, ...) and its configuration "free"; E1's ten-second limit and
# E25's three are CASE_SECONDS (default 3); files made and links replaced
# are found as VTX-026-mx-case.sh finds them, lout counted with the links.
#   VTX-026-em-case.sh DIR LABEL CLOSED ARGUMENT...
# Environment: VERTEX, RUNS (ok.vtx, bad.vtx), NOCAPS, CASE_SECONDS.
set -u
dir=$1; label=$2; closed=$3; shift 3
RUNS=${RUNS:?}
mkdir "$dir" || exit 99
cp "$RUNS/ok.vtx" "$RUNS/bad.vtx" "$dir/" || exit 99
cd "$dir" || exit 99
ln -s /proc/self/fd/0 l0; ln -s /proc/self/fd/1 l1; ln -s /proc/self/fd/2 l2; ln -s /dev/stdout lout
: > o; : > e
close="" state=""
for i in 0 1 2; do
    case $closed in
        *$i*) state="${state}c"
              case $i in 0) close="$close 0<&-" ;; 1) close="$close 1>&-" ;; 2) close="$close 2>&-" ;; esac ;;
        *) state="${state}u" ;;
    esac
done
[ -n "$close" ] && close="exec $close;"
nocaps=""
[ "${NOCAPS:-0}" = 1 ] && nocaps="setpriv --securebits=+noroot,+noroot_locked --"
timeout -k 1 "${CASE_SECONDS:-3}" $nocaps sh -c "exec 0<ok.vtx 1>o 2>e; $close exec \"\$VERTEX\" \"\$@\"" sh "$@"
status=$?
case $status in
    124) shown="124(timeout)" ;;
    129|1[3-5][0-9]) shown="$status(sig$((status - 128)))" ;;
    *) shown=$status ;;
esac
out=$(head -c 40 o | od -An -c | tr -s ' \n' ' ' | cut -c1-60)
err=$(head -c 300 e | tr '\n' '|' | cut -c1-220)
made=$(ls -A | grep -v -x -e o -e e -e ok.vtx -e bad.vtx -e 'l[012]' -e lout | tr '\n' ' ')
replaced=""
for l in l0 l1 l2 lout; do if [ -f "$l" ] && [ ! -h "$l" ]; then replaced="$replaced$l "; fi; done
nullnow=""
[ -f /dev/null ] && nullnow=" null[$(head -c 60 /dev/null | tr '\n' '|')]"
digests=""
for f in $(ls -A | LC_ALL=C sort); do
    case $f in o|e) continue ;; esac
    if [ -f "$f" ] && [ ! -h "$f" ]; then
        digests="$digests$f:$(sha256sum < "$f" | cut -c1-64),"
    fi
done
whole_null=-
[ -f /dev/null ] && whole_null=$(base64 -w0 < /dev/null)
printf '%s | free | %s | %s | %s | out[%s] | err[%s] | made[%s] | replaced[%s]%s | O:%s | E:%s | F:%s | N:%s\n' \
    "$label" "$state" "$*" "$shown" "$out" "$err" "$made" "$replaced" "$nullnow" \
    "$(base64 -w0 < o)" "$(base64 -w0 < e)" "$digests" "$whole_null"
