#!/bin/sh
# VTX-030, the review of pull request #114 (F1, 2026-12-21): VTX-030-secure.sh
# (the first secure-execution run, V2) with three changes and nothing else:
#   - ENVS, the environments to run, by default the five of V2 and two more:
#     fifo (a FIFO of mode 666 at /dev/null, the host's full device bound at
#     /dev/full) and fifonofull (the FIFO, no /dev/full), the environments the
#     reviewer agent's probe secure-fifo-full.sh and secure-fifo.sh set up;
#   - CASE_SECONDS, the time limit of each case, by default 10 as before;
#   - SECURE_CHECK, a dynamically linked binary for the check that the mode
#     is secure (the loader ignores LD_DEBUG there), by default the first
#     label's, so that a run of statically linked binaries alone still shows
#     that the copies are started in secure-execution mode.
# Corrected once, 2026-12-21, after its first run: the case for nodev was
# missing, so that environment fell to `exit 92` and the runs of all seven
# environments stopped after dev (rows/secure2/stopped-exit92/); the
# expectations, in VTX-030-variants-run.sh, are unchanged.
# The rows are V2's, and VTX-030-cmp-secure.py reads them. The expectations
# of the runs made with it are in VTX-030-variants-run.sh, which runs it.
#
# Row: LABEL | ENV | STATE | ARGS | STATUS | o: N bytes | l1 link|REPLACED,
#   l2 link|REPLACED, made[...] (in nullfile, then dev[null N full M]) |
#   err[first 150 bytes] | O:base64 | E:base64
#
# Inside `capped unshare -r -m`.
#   VTX-030-secure2.sh LABEL=BINARY...
# Environment: RUNS (ok.vtx, bad.vtx, an empty priv/), LAUNCH; ENVS,
# CASE_SECONDS and SECURE_CHECK as above.
set -u
# Only the system's programs. The first run of this driver (2026-12-21) found
# a guarded rm first on the session's PATH, a shell script that redirects
# 2>/dev/null, which made /dev/null a regular file in nodev's empty /dev
# (rows set aside in rows/secure/invalid-rm-guard). Every environment's /dev
# is now listed before its first case and compared after every case, and
# the run stops at the first change.
PATH=/usr/sbin:/usr/bin:/sbin:/bin; export PATH
: "${RUNS:?}" "${LAUNCH:?}"
P=$RUNS/priv
mount -t tmpfs -o mode=755,size=256m none "$P" || exit 81
m=$P/mnt; mkdir "$m" || exit 82
mount -t tmpfs -o exec,suid none "$m" || exit 83
R=$P/realdev; mkdir "$R" || exit 84
: > "$R/null"; : > "$R/full"
mount --bind /dev/null "$R/null" || exit 85
mount --bind /dev/full "$R/full" || exit 85
labels=""
for spec in "$@"; do
    b=${spec%%=*}; labels="$labels $b"
    eval "src_$b=\${spec#*=}"
done
capable() {
    eval "src=\$src_$1"
    cp -f "$src" "$m/vertex" && setcap cap_net_bind_service+ep "$m/vertex" || exit 86
}
first=${labels# }; first=${first%% *}
if [ -n "${SECURE_CHECK:-}" ]; then
    cp -f "$SECURE_CHECK" "$m/vertex" && setcap cap_net_bind_service+ep "$m/vertex" && cp -f "$SECURE_CHECK" "$m/plain" || exit 86
    first="$SECURE_CHECK"
else
    capable "$first"; eval "cp -f \"\$src_$first\" \"$m/plain\"" || exit 86
fi
echo "# is it secure-execution mode? the loader ignores LD_DEBUG=files there ($first, dynamically linked):"
echo "#   capable copy, lines from the loader: $(unshare --user --map-user=1000 --map-group=1000 env LD_DEBUG=files "$m/vertex" --help 2>&1 >"$P/discard" | grep -c 'calling init')"
echo "#   plain copy,   lines from the loader: $(unshare --user --map-user=1000 --map-group=1000 env LD_DEBUG=files "$m/plain" --help 2>&1 >"$P/discard" | grep -c 'calling init')"
n=0
for dev in ${ENVS:-dev nodev nullonly fullonly nullfile fifo fifonofull}; do
    if [ $dev != dev ]; then
        mount -t tmpfs -o mode=755 none /dev || exit 87
        ln -s /proc/self/fd /dev/fd; ln -s /proc/self/fd/0 /dev/stdin
        ln -s /proc/self/fd/1 /dev/stdout; ln -s /proc/self/fd/2 /dev/stderr
        case $dev in
            nullonly) : > /dev/null; mount --bind "$R/null" /dev/null || exit 88 ;;
            fullonly) : > /dev/full; mount --bind "$R/full" /dev/full || exit 88 ;;
            nullfile) : > /dev/null; : > /dev/full; chmod 666 /dev/null /dev/full ;;
            fifo) mkfifo -m 666 /dev/null; : > /dev/full; mount --bind "$R/full" /dev/full || exit 88 ;;
            fifonofull) mkfifo -m 666 /dev/null ;;
            nodev) ;;
            *) exit 92 ;;
        esac
    fi
    echo "# $dev: /dev holds $(ls -A /dev | wc -l) entries: $(ls -A /dev | head -12 | tr '\n' ' ')"
    for f in /dev/null /dev/full; do
        echo "#   $f: $(stat -c '%F, mode %a, rdev %t:%T, %s bytes' $f 2>&1)"
    done
    devnow=$(ls -lA /dev | sed 1d | awk '{print $1, $5, $6, $NF}' | tr '\n' ';')
    for state in uuu uuc uup ucu ucc ucp upu upc upp cuu cuc cup ccu ccc ccp cpu cpc cpp puu puc pup pcu pcc pcp ppu ppc ppp; do
        flags=""; i=0
        for s in $(echo "$state" | sed 's/./& /g'); do
            case $s in c) flags="$flags -c $i" ;; p) flags="$flags -p $i" ;; esac
            i=$((i + 1))
        done
        for args in "check ok.vtx" "check bad.vtx" "check /dev/stdin" "--help" "build ok.vtx -o out" \
                    "build ok.vtx -o l1" "check l2" "build ok.vtx -o l2"; do
            for b in $labels; do
                n=$((n + 1)); d=$P/s-$n
                capable "$b"
                mkdir "$d" && cd "$d" || exit 89
                cp "$RUNS/ok.vtx" "$RUNS/bad.vtx" . && : > o && : > e
                ln -s /proc/self/fd/1 l1; ln -s /proc/self/fd/2 l2
                timeout "${CASE_SECONDS:-10}" unshare --user --map-user=1000 --map-group=1000 "$LAUNCH" $flags -- "$m/vertex" $args < ok.vtx > o 2> e
                s=$?
                case $s in 124) s="124(timeout)" ;; 129|1[3-5][0-9]) s="$s(sig$((s - 128)))" ;; esac
                l1=$( [ -h l1 ] && echo link || echo REPLACED ); l2=$( [ -h l2 ] && echo link || echo REPLACED )
                made=$(ls -A | grep -v -x -e o -e e -e ok.vtx -e bad.vtx -e l1 -e l2 | tr '\n' ' ')
                devnote=""
                if [ $dev = nullfile ]; then
                    devnote=" dev[null $(stat -c %s /dev/null) full $(stat -c %s /dev/full)]"
                    : > /dev/null; : > /dev/full
                fi
                echo "$b | $dev | $state | $args | $s | o: $(stat -c %s o) bytes | l1 $l1, l2 $l2, made[$made]$devnote | err[$(head -c 150 e | tr '\n' '|')] | O:$(base64 -w0 < o) | E:$(base64 -w0 < e)"
                cd "$P" || exit 90
                rm -rf "$d"
                if [ "$(ls -lA /dev | sed 1d | awk '{print $1, $5, $6, $NF}' | tr '\n' ';')" != "$devnow" ]; then
                    echo "# FAIL: /dev changed after $b | $dev | $state | $args: $(ls -lA /dev | tr '\n' ';')"
                    exit 91
                fi
            done
        done
    done
    echo "# $dev after: /dev holds $(ls -A /dev | wc -l) entries: $(ls -A /dev | head -12 | tr '\n' ' ')"
done
echo "# done $n cases"
