#!/bin/sh
# VTX-026, the implementing step: E1's 250 cases, or E25's 168 in one of its
# six environments, for one binary, keeping both streams whole
# (VTX-026-em-case.sh).
#
# Rebuilt from try-069's e1/e1-matrix.sh and m/ns-matrix.sh. Changes: the
# binary is copied to $PRIV/vertex and the case directories are $PRIV/cN,
# as in VTX-026-mx-matrix.sh, so that two binaries run under the same paths;
# E25's source over the limit of section 2.1 is `../big.vtx`, a file of
# 16,777,217 bytes in $PRIV, where try-069 named it by an absolute path in
# its own directory; the dev environment starts the command without root's
# capabilities in the namespace (NOCAPS), as the matrix does, so that it
# runs as the plain user did in try-069; and the probe of /dev/null is the
# matrix's one line.
#
# Run INSIDE `unshare -r -m`.
#   VTX-026-em-matrix.sh e1|e25 ENV BINARY LABEL OUTFILE
set -u
kind=$1; env=$2; bin=$3; label=$4; outfile=$5
here=$(cd "$(dirname "$0")" && pwd)
RUNS=${RUNS:?}; export RUNS
PRIV=$RUNS/priv
mount -t tmpfs -o mode=755,size=512m none "$PRIV" || exit 81
cp "$bin" "$PRIV/vertex" || exit 82
want=$(sha256sum < "$bin" | cut -c1-64)
have=$(sha256sum < "$PRIV/vertex" | cut -c1-64)
[ "$want" = "$have" ] || exit 83
VERTEX=$PRIV/vertex; export VERTEX
{ printf 'fn main() -> i64 {\n    return 7\n}\n//'; head -c 16777181 /dev/zero | tr '\0' x; } > "$PRIV/big.vtx"
[ "$(wc -c < "$PRIV/big.vtx")" -eq 16777217 ] || exit 84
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
            *) exit 94 ;;
        esac ;;
esac
pre=""
[ "${NOCAPS:-0}" = 1 ] && pre="setpriv --securebits=+noroot,+noroot_locked --"
echo "# $env $label $want (run as $VERTEX, $have): ls -ld /dev/null: $(ls -ld /dev/null 2>&1 | sed 's/ [A-Z][a-z][a-z] [ 0-9][0-9] [0-9:]* / DATE /'); probe: $(timeout 2 $pre "$RUNS/openrw" /dev/null 2>&1)" >> "$outfile"
n=0
one() {
    n=$((n + 1))
    sh "$here/VTX-026-em-case.sh" "$PRIV/c$n" "$env" "$closed" "$@" >> "$outfile"
}
if [ "$kind" = e1 ]; then
    for closed in none 0 1 2 012; do
        one check ok.vtx; one check bad.vtx; one check missing.vtx; one build ok.vtx -o out
        one build bad.vtx -o out; one --help; one -h; one frob
        for source in /dev/stdin /dev/fd/0 /proc/self/fd/0 /dev/stdout /dev/fd/1 /proc/self/fd/1 \
            /dev/stderr /dev/fd/2 /proc/self/fd/2 l0 l1 l2; do
            one check "$source"; one build "$source" -o out
        done
        for output in /dev/stdin /dev/stdout /dev/stderr /dev/fd/1 /proc/self/fd/1 l0 l1 l2 lout; do
            one build ok.vtx -o "$output"; one build bad.vtx -o "$output"
        done
    done
else
    for closed in none 0 1 2 01 02 12 012; do
        one check ok.vtx; one check bad.vtx; one check missing.vtx; one check ../big.vtx
        one build ok.vtx -o out; one build bad.vtx -o out; one --help; one frob
        one check /dev/stdin; one check /dev/fd/0; one check /proc/self/fd/0; one check l0
        one build /dev/stdin -o out; one check /dev/stdout; one check l1; one check /dev/stderr
        one check l2; one build ok.vtx -o l0; one build ok.vtx -o l1; one build ok.vtx -o l2
        one build ok.vtx -o lout
    done
fi
echo "# done $env $label $n cases" >> "$outfile"
