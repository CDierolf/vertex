#!/bin/sh
# VTX-026, the implementing step: E66's secure-execution mode, keeping both
# streams whole. Rebuilt from try-082's x2/secure.sh (kept in
# vertex-scratch-evidence/vtx-026-startup-evidence-2026-12-11.tar.gz), which
# try-090 and try-092 ran as sec/secure.sh with release binaries; the
# launcher is VTX-026-launch4.c's, and the row keeps standard output and
# standard error whole (base64) besides try-082's fields.
#
# Each release binary is copied into a tmpfs mounted exec,suid and given a
# file capability; started from a nested user namespace as a user other
# than its root, it gains that capability at execve, which puts the loader
# in secure-execution mode (AT_SECURE). The launcher, which is not capable,
# sets the descriptors and execs the binary. /dev in place (dev), or an
# empty tmpfs with only the links fd, stdin, stdout and stderr (nodev).
# Inside `capped unshare -r -m`.
#   VTX-026-secure.sh LABEL=BINARY...
# Environment: RUNS (ok.vtx, bad.vtx, an empty priv/), LAUNCH.
#
# Expected, written before the run (2026-12-17), as E66 found: dev, 12 rows
# a binary, today's 0 x3, 1 x4, 2 x5, the built command the same rows whole;
# nodev, today's 0 x1, 134 x3, 139 x8, the built command 0 x1, 1 x1, 2 x2,
# 139 x8, equal to today's whole wherever today's is not 134.
set -u
: "${RUNS:?}" "${LAUNCH:?}"
P=$RUNS/priv
mount -t tmpfs -o mode=755,size=256m none "$P" || exit 81
m=$P/mnt; mkdir "$m" || exit 82
mount -t tmpfs -o exec,suid none "$m" || exit 83
# Every binary runs as $m/vertex, copied there and given the capability
# before each of its cases, so that a message naming the program names the
# same path for each.
labels=""
for spec in "$@"; do
    b=${spec%%=*}; labels="$labels $b"
    eval "src_$b=\${spec#*=}"
done
capable() {
    eval "src=\$src_$1"
    cp -f "$src" "$m/vertex" && setcap cap_net_bind_service+ep "$m/vertex" || exit 84
}
first=${labels# }; first=${first%% *}
capable "$first"
eval "cp \"\$src_$first\" \"$m/plain\"" || exit 85
getcap "$m/vertex"
nested() { unshare --user --map-user=1000 --map-group=1000 "$@"; }
echo "# is it secure-execution mode? LD_DEBUG=files is ignored there:"
echo "#   capable copy, lines from the loader: $(nested env LD_DEBUG=files "$m/vertex" --help 2>&1 >/dev/null | grep -c 'calling init')"
echo "#   plain copy,   lines from the loader: $(nested env LD_DEBUG=files "$m/plain" --help 2>&1 >/dev/null | grep -c 'calling init')"
n=0
for dev in dev nodev; do
    if [ $dev = nodev ]; then
        mount -t tmpfs -o mode=755 none /dev || exit 86
        ln -s /proc/self/fd /dev/fd; ln -s /proc/self/fd/0 /dev/stdin
        ln -s /proc/self/fd/1 /dev/stdout; ln -s /proc/self/fd/2 /dev/stderr
    fi
    for case in "|check ok.vtx" "-c 0|check ok.vtx" "-c 0|check /dev/stdin" "-c 1|--help" "-c 1|build ok.vtx -o l1" \
                "-c 2|check bad.vtx" "-c 2|check l2" "-c 2|build ok.vtx -o l2" "-c 0 -c 1 -c 2|check ok.vtx" \
                "-p 0|check /dev/stdin" "-p 1|--help" "-p 2|check bad.vtx"; do
        opts=${case%%|*}; args=${case#*|}
        for b in $labels; do
            n=$((n + 1)); d=$P/s-$n
            capable "$b"
            mkdir "$d" && cd "$d" || exit 87
            cp "$RUNS/ok.vtx" "$RUNS/bad.vtx" . && : > o && : > e
            ln -s /proc/self/fd/1 l1; ln -s /proc/self/fd/2 l2
            timeout 10 unshare --user --map-user=1000 --map-group=1000 "$LAUNCH" $opts -- "$m/vertex" $args < ok.vtx > o 2> e
            s=$?
            case $s in 124) s="124(timeout)" ;; 1[3-5][0-9]) s="$s(sig$((s - 128)))" ;; esac
            l1=$( [ -h l1 ] && echo link || echo REPLACED ); l2=$( [ -h l2 ] && echo link || echo REPLACED )
            echo "$b | $dev | [launch $opts] $args | $s | o: $(stat -c %s o) bytes | l1 $l1, l2 $l2 | err[$(head -c 150 e | tr '\n' '|')] | O:$(base64 -w0 < o) | E:$(base64 -w0 < e)"
            cd "$P" || exit 88
        done
    done
done
