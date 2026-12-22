#!/bin/sh
# VTX-030: secure-execution mode under an open-file limit, to reach the
# entry's end: a descriptor at or above the limit that is closed can be
# given nothing, neither /dev/null nor a placeholder. Same set-up as
# VTX-030-secure.sh (a capable copy in an exec,suid tmpfs, started from a
# nested user namespace as a user other than its root); the launcher sets
# the descriptors, then the limit (soft and hard), then execs.
#
# Row: LABEL | ENV | STATE | nL | ARGS | STATUS | o: N bytes | err[first
#   200 bytes] | E: standard error whole, base64
#
# Inside `capped unshare -r -m`.
#   VTX-030-secure-end.sh LABEL=BINARY...
# Environment: RUNS (ok.vtx, an empty priv/), LAUNCH.
#
# Expected, written before the run (2026-12-21):
#   - static, any environment, limit L, a descriptor >= L closed: status 2;
#     standard error, where it is open, the entry's one line, 103 bytes,
#     "vertex: cannot start: descriptor N is closed, and neither /dev/null
#     nor a placeholder can be put on it", N the lowest such descriptor;
#     nothing where descriptor 2 is the closed one (W2's second paragraph);
#   - static, only descriptors below L closed: what VTX-026's command gives
#     under that limit outside secure-execution mode (2 where the source
#     cannot be opened, "Too many open files");
#   - base, head, plainstatic: 139 wherever the C library's check cannot
#     open on the closed descriptor (all of them at limit 1 and 2 above
#     the limit), else the loader's 127 for the dynamic two where it has
#     no descriptor, else the command line's status.
set -u
PATH=/usr/sbin:/usr/bin:/sbin:/bin; export PATH
: "${RUNS:?}" "${LAUNCH:?}"
P=$RUNS/priv
mount -t tmpfs -o mode=755,size=64m none "$P" || exit 81
m=$P/mnt; mkdir "$m" || exit 82
mount -t tmpfs -o exec,suid none "$m" || exit 83
labels=""
for spec in "$@"; do
    b=${spec%%=*}; labels="$labels $b"
    eval "src_$b=\${spec#*=}"
done
n=0
for dev in dev nodev; do
    if [ $dev = nodev ]; then
        mount -t tmpfs -o mode=755 none /dev || exit 87
        ln -s /proc/self/fd /dev/fd; ln -s /proc/self/fd/0 /dev/stdin
        ln -s /proc/self/fd/1 /dev/stdout; ln -s /proc/self/fd/2 /dev/stderr
    fi
    devnow=$(ls -lA /dev | sed 1d | awk '{print $1, $5, $NF}' | tr '\n' ';')
    echo "# $dev: /dev holds $(ls -A /dev | wc -l) entries; /dev/null: $(stat -c '%F' /dev/null 2>&1)"
    for state in cuu ucu uuc ccu ucc ccc; do
        flags=""; i=0
        for s in $(echo "$state" | sed 's/./& /g'); do
            [ "$s" = c ] && flags="$flags -c $i"
            i=$((i + 1))
        done
        for lim in 1 2 3; do
            for args in "check ok.vtx" "--help"; do
                for b in $labels; do
                    n=$((n + 1)); d=$P/s-$n
                    eval "cp -f \"\$src_$b\" \"$m/vertex\"" && setcap cap_net_bind_service+ep "$m/vertex" || exit 86
                    mkdir "$d" && cd "$d" || exit 89
                    cp "$RUNS/ok.vtx" . && : > o && : > e
                    timeout 10 unshare --user --map-user=1000 --map-group=1000 "$LAUNCH" $flags -n "$lim:$lim" -- "$m/vertex" $args < ok.vtx > o 2> e
                    s=$?
                    case $s in 124) s="124(timeout)" ;; 129|1[3-5][0-9]) s="$s(sig$((s - 128)))" ;; esac
                    echo "$b | $dev | $state | n$lim | $args | $s | o: $(stat -c %s o) bytes | err[$(head -c 200 e | tr '\n' '|')] | E:$(base64 -w0 < e)"
                    cd "$P" || exit 90
                    rm -rf "$d"
                    if [ "$(ls -lA /dev | sed 1d | awk '{print $1, $5, $NF}' | tr '\n' ';')" != "$devnow" ]; then
                        echo "# FAIL: /dev changed after $b | $dev | $state | n$lim | $args"
                        exit 91
                    fi
                done
            done
        done
    done
done
echo "# done $n cases"
