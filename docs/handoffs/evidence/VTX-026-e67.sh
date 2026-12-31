#!/bin/sh
# VTX-026, the implementing step: E67's runs that W4 names, the root and the
# preloaded-library runs, and two of its smaller probes, keeping both
# streams whole. try-092's e67/root-and-more.sh and preload-sock.sh were
# lost with the scratch directory; this is rebuilt from try-082's
# x2/regress.sh (kept in vertex-scratch-evidence/
# vtx-026-startup-evidence-2026-12-11.tar.gz), which ran the same two
# probes of the reviewer agent of b8f548b on try-082's binaries, and from
# E67's account (VTX-026-matrix-summary.md; ADR-0012, "Not established").
# Its cases are not E67's exactly: E67's 70 preloaded cases and 12 of
# `poll` refused with EAGAIN were not kept by name.
#
#   root:     as root in the user namespace, `build ok.vtx -o TARGET` with
#             standard output closed or open only as a path, TARGET
#             /dev/stdout, lout (a link to /dev/stdout) or l1 (a link to
#             /proc/self/fd/1); a fresh tmpfs /dev for every case, with the
#             real null device bound at /dev/null (null) or no /dev/null
#             (absent). After it: what /dev/stdout, lout and l1 are, and
#             what o holds.
#   preload:  VTX-026-preload-sock.c's library, a close-on-exec socket
#             (sock) or syslog's socket (log), in dev and absent, with
#             descriptors 0, 1, 2 or all three closed, five command lines,
#             by VTX-026-em-case.sh.
#   pollagain: `poll` refused with EAGAIN by the launcher's filter, in dev,
#             six states, two command lines, by VTX-026-mx-case.sh.
#   end:      cpp at a limit of four under epollerr, in dev.
# Each row is printed whole after its case has run (changed on 2026-12-18,
# after the first run: the label was printed before the case, so dash's
# report "Aborted" of a case ended by SIGABRT, which goes to this script's
# standard error, split the row in two when both went to one file; the
# first run's output is kept beside the second's).
# Every binary runs as $P/vertex and every case in $P/c, made afresh for
# each binary, so that two binaries that behave the same write the same
# bytes. Inside `capped unshare -r -m`.
#   VTX-026-e67.sh LABEL=BINARY...
# Environment: RUNS (ok.vtx, bad.vtx, an empty priv/), LAUNCH, EXCL,
# CLOEXEC_ERR, CLOEXEC_KILL, PRELOAD (preload-sock.so).
#
# Expected, written before the run (2026-12-17), as E44, E67 and try-082
# found: root, null, 2 with the link kept wherever standard output is
# closed or a path and TARGET is a link to it, the built command's rows
# equal today's whole; absent, today's 134 wherever a descriptor is closed
# or a path, the built command 2 ("not a regular file") with the link kept
# for /dev/stdout and l1; preload, the built command equal to today's
# whole wherever today's does not give 134; pollagain, all equal; end,
# today's 134, the built command 2.
set -u
: "${RUNS:?}" "${LAUNCH:?}" "${PRELOAD:?}"
here=$(cd "$(dirname "$0")" && pwd)
P=$RUNS/priv
mount -t tmpfs -o mode=755,size=512m none "$P" || exit 81
: > "$P/realnull"; mount --bind /dev/null "$P/realnull" || exit 82
labels=""
for spec in "$@"; do
    b=${spec%%=*}; labels="$labels $b"
    eval "src_$b=\${spec#*=}"
done
use() { eval "cp -f \"\$src_$1\" \"$P/vertex\"" || exit 83; VERTEX=$P/vertex; export VERTEX; rm -rf "$P/c"; }
fresh_dev() {
    mount -t tmpfs -o mode=755 none /dev || exit 91
    ln -s /proc/self/fd /dev/fd; ln -s /proc/self/fd/0 /dev/stdin
    ln -s /proc/self/fd/1 /dev/stdout; ln -s /proc/self/fd/2 /dev/stderr
    if [ "$1" = null ]; then : > /dev/null; mount --bind "$P/realnull" /dev/null || exit 92; fi
}
drop_dev() {
    if [ "$1" = null ]; then umount /dev/null; fi
    umount /dev
}
what() { if [ -h "$1" ]; then echo "link->$(readlink "$1")"; elif [ -e "$1" ]; then stat -c '%F,%s' "$1"; else echo none; fi; }
echo "######## root: build ok.vtx -o TARGET as root in a user namespace (id: $(id -u))"
for env in null absent; do
    for c in -c_1 -c_0_-c_1 -c_1_-c_2 -c_0_-c_1_-c_2 -p_1 none; do
        opts=$(echo "$c" | tr '_' ' '); [ "$c" = none ] && opts=""
        for target in /dev/stdout lout l1; do
            for b in $labels; do
                use "$b"
                fresh_dev $env
                mkdir "$P/c" && cd "$P/c" || exit 93
                cp "$RUNS/ok.vtx" . && : > o && : > e
                ln -s /dev/stdout lout; ln -s /proc/self/fd/1 l1
                timeout 10 "$LAUNCH" $opts -- "$VERTEX" build ok.vtx -o "$target" < ok.vtx > o 2> e
                s=$?
                echo "$b | root-$env | [launch $opts] | -o $target | $s | /dev/stdout: $(what /dev/stdout) | lout: $(what lout) | l1: $(what l1) | o: $(stat -c %s o) bytes | err[$(head -c 160 e | tr '\n' '|')] | O:$(base64 -w0 < o) | E:$(base64 -w0 < e)"
                cd "$P" || exit 94
                drop_dev $env
            done
        done
    done
done
echo "######## preload: LD_PRELOAD=$PRELOAD $(sha256sum < "$PRELOAD" | cut -c1-64)"
for env in dev absent; do
    [ $env = absent ] && fresh_dev absent
    for mode in sock log; do
        for closed in 0 1 2 012; do
            for args in "check /dev/stdin" "--help" "build ok.vtx -o l1" "check l2" "check ok.vtx"; do
                for b in $labels; do
                    use "$b"
                    if [ $mode = log ]; then
                        row=$(PRELOAD_LOG=1 LD_PRELOAD=$PRELOAD sh "$here/VTX-026-em-case.sh" "$P/c" x "$closed" $args)
                    else
                        row=$(LD_PRELOAD=$PRELOAD sh "$here/VTX-026-em-case.sh" "$P/c" x "$closed" $args)
                    fi
                    printf '%s | preload-%s-%s | %s\n' "$b" "$env" "$mode" "$row"
                done
            done
        done
    done
    [ $env = absent ] && drop_dev absent
done
echo "######## pollagain and the end at cpp n4 epollerr, /dev in place"
NOCAPS=1; export NOCAPS EXCL CLOEXEC_ERR CLOEXEC_KILL LAUNCH
for spec in "pollagain uuu" "pollagain cuu" "pollagain ucu" "pollagain uuc" "pollagain puu" "pollagain ccc" "epollerr cpp n4"; do
    set -- $spec
    for args in "check ok.vtx" "--help"; do
        for b in $labels; do
            use "$b"
            if [ $# -eq 3 ]; then
                # a filter and a limit at once, which VTX-026-mx-case.sh
                # does not combine: the launcher takes both
                cfg="$1"; state="$2"
                mkdir "$P/c" && cp "$RUNS/ok.vtx" "$RUNS/bad.vtx" "$P/c/" && cd "$P/c" || exit 95
                : > o; : > e
                timeout -k 1 3 setpriv --securebits=+noroot,+noroot_locked -- sh -c "exec 0<ok.vtx 1>o 2>e; exec \"\$LAUNCH\" -c 0 -p 1 -p 2 -n 4:4 -s $cfg -- \"\$VERTEX\" \"\$@\"" sh $args
                s=$?
                echo "$b | dev | epollerr+n4 | $state | $args | $s | err[$(head -c 300 e | tr '\n' '|')] | O:$(base64 -w0 < o) | E:$(base64 -w0 < e)"
                cd "$P" || exit 96
            else
                row=$(sh "$here/VTX-026-mx-case.sh" "$P/c" dev "$1" "$2" $args)
                echo "$b | $row"
            fi
        done
    done
done
