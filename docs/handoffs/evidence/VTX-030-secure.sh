#!/bin/sh
# VTX-030: secure-execution mode, every state of descriptors 0 to 2, five
# /dev environments, for each binary given. Rebuilt from VTX-026-secure.sh
# (try-094; itself from try-082's x2/secure.sh): each binary is copied into
# a tmpfs mounted exec,suid and given a file capability, and started from a
# nested user namespace as a user other than its root, so that it gains the
# capability at execve and the kernel sets AT_SECURE. The launcher, which is
# not capable, sets the descriptors and execs the binary.
#
# Environments: dev (/dev as the host has it); nodev (an empty tmpfs with
# only the links fd, stdin, stdout and stderr); nullonly (that, and the null
# device bound at /dev/null, no /dev/full); fullonly (the full device bound
# at /dev/full, no /dev/null); nullfile (regular files of mode 666 at
# /dev/null and /dev/full). Nothing here redirects to /dev/null: where /dev
# is a tmpfs that would create it.
#
# States as VTX-026-mx-case.sh's: three letters for 0, 1, 2; u usable
# (0 ok.vtx, 1 o, 2 e), c closed, p "/" opened O_PATH.
#
# Row: LABEL | ENV | STATE | ARGS | STATUS | o: N bytes | l1 link|REPLACED,
#   l2 link|REPLACED, made[...] (in nullfile, then dev[null N full M], the
#   sizes the two regular files had after the case; both emptied again) | err[first 150 bytes] | O:base64 | E:base64
#
# Inside `capped unshare -r -m`.
#   VTX-030-secure.sh LABEL=BINARY...
# Environment: RUNS (ok.vtx, bad.vtx, an empty priv/), LAUNCH, REALDEV (a
# directory holding files `null` and `full` on which the host's devices are
# bound, made here).
#
# Expected, written before the run (2026-12-21), for base (today's), head
# (VTX-026's start), plainstatic (head linked statically, no entry of its
# own) and static (head with the entry, static-pie):
#   - dev: all four give the same row whole, but for static's rows with
#     descriptor 0 closed, where the entry has put /dev/null (write-only)
#     where the C library puts /dev/full: `check /dev/stdin` 1 with
#     missing-main where the others give 1 with source-too-large; same
#     status;
#   - nodev, nullfile, and nullonly with 0 closed, fullonly with 1 or 2
#     closed: base, head and plainstatic 139 (SIGSEGV) wherever a descriptor
#     is closed; static never 139: each closed descriptor holds /dev/null
#     where it opens, else a placeholder, and the command line's status is
#     the one W2 allows (0, 1 or 2), as head gives for the same state where
#     /dev/null cannot be opened outside secure mode;
#   - nullfile: static keeps the regular file at /dev/null (W2 allows the
#     file the name leads to), so its rows there are those of nullonly with
#     a regular file read and written in the device's place;
#   - with no descriptor closed (states of u and p only) the four agree
#     wherever base does not give 134; where base gives 134 (a p state
#     without /dev/null), head, plainstatic and static give B2R's statuses.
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
capable "$first"; eval "cp -f \"\$src_$first\" \"$m/plain\"" || exit 86
echo "# is it secure-execution mode? the loader ignores LD_DEBUG=files there ($first, dynamically linked):"
echo "#   capable copy, lines from the loader: $(unshare --user --map-user=1000 --map-group=1000 env LD_DEBUG=files "$m/vertex" --help 2>&1 >"$P/discard" | grep -c 'calling init')"
echo "#   plain copy,   lines from the loader: $(unshare --user --map-user=1000 --map-group=1000 env LD_DEBUG=files "$m/plain" --help 2>&1 >"$P/discard" | grep -c 'calling init')"
n=0
for dev in dev nodev nullonly fullonly nullfile; do
    if [ $dev != dev ]; then
        mount -t tmpfs -o mode=755 none /dev || exit 87
        ln -s /proc/self/fd /dev/fd; ln -s /proc/self/fd/0 /dev/stdin
        ln -s /proc/self/fd/1 /dev/stdout; ln -s /proc/self/fd/2 /dev/stderr
        case $dev in
            nullonly) : > /dev/null; mount --bind "$R/null" /dev/null || exit 88 ;;
            fullonly) : > /dev/full; mount --bind "$R/full" /dev/full || exit 88 ;;
            nullfile) : > /dev/null; : > /dev/full; chmod 666 /dev/null /dev/full ;;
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
                timeout 10 unshare --user --map-user=1000 --map-group=1000 "$LAUNCH" $flags -- "$m/vertex" $args < ok.vtx > o 2> e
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
