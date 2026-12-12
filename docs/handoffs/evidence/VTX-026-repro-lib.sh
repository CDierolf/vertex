# VTX-026 (ADR-0012 W4): what the VTX-026-repro-*.sh scripts share. POSIX sh.
#
# Each script runs a few command lines of the reviewer agent's matrix on
# today's command and on B2R, and on B2S (dd4baca's design) and B2Q
# (63a9aa2's) when they are given, and compares what they print with the
# lines it expects, which were copied from the matrix rows before the
# script was run (W4's evidence, VTX-026-matrix-summary.md). Only
# VTX-026-repro-R75-GPT-1.sh expects B2Q's lines, and it expects no B2S
# lines: give each script only the binaries whose lines it lists.
#
# What a script needs in its environment:
#   VERTEX_BASE  today's command: c3c769c, `cargo build --locked -p vertex-cli`,
#                debug profile with CARGO_PROFILE_DEV_DEBUG=0, rustc 1.100.1
#                (measured binary: SHA-256 52b4471a98edde82...; 63a9aa2
#                gives the same bytes)
#   VERTEX_B2R   the same with the six files of VTX-026-b2r-amendment.patch,
#                W4's texts (lib.rs SHA-256 6728e335185db538...); measured
#                binary: SHA-256 fcff7836a91bb3ed... (63a9aa2 with the patch)
#   VERTEX_B2S   optional: the same with dd4baca's text, SHA-256
#                587dd16781140079... (measured binary: 8c84d69564d9089e...)
#   VERTEX_B2Q   optional: the same with 63a9aa2's text, SHA-256
#                2772658e47c76e59... (measured binary: 3dbfdf6c7eeaa04b...)
#   LAUNCH       gcc -O2 -o launch4 VTX-026-launch4.c
#   EXCL         for the F5 script only:
#                gcc -shared -fPIC -O2 -o excl-null.so VTX-026-excl-null.c -ldl
#   CLOEXEC_ERR  for the R75-GPT-1 script only: gcc -O2 -shared -fPIC
#                -o cloexec-err.so VTX-026-cloexec-filter.c
#   CLOEXEC_KILL the same with -DKILL, giving cloexec-kill.so
#   CLOSE_FILTER for the R75-GPT-2 and R75d-1 scripts: gcc -O2 -shared
#                -fPIC -o close-filter.so VTX-026-close-filter.c
#   CLOSE_PREEXEC for the R75-GPT-2 script: gcc -O2 -DPREEXEC
#                -o close-preexec VTX-026-close-filter.c
#   WORK         an empty directory for the case directories
# The scripts that need /dev without /dev/null say so and are run as
#   unshare -r -m sh VTX-026-repro-NAME.sh
# Measured on Linux 7.0.0-43 (x86-64), glibc 2.43, dash as /bin/sh.

set -u

need() {
    for v in "$@"; do
        eval "val=\${$v:-}"
        [ -n "$val" ] || { echo "set $v" >&2; exit 2; }
    done
}

# /dev becomes an empty tmpfs with the links a system has, and no
# /dev/null. Only inside `unshare -r -m`.
nodev() {
    mount -t tmpfs -o mode=755 none /dev || { echo "no namespace" >&2; exit 2; }
    ln -s /proc/self/fd /dev/fd
    ln -s /proc/self/fd/0 /dev/stdin
    ln -s /proc/self/fd/1 /dev/stdout
    ln -s /proc/self/fd/2 /dev/stderr
}

n=0
# run LABEL BINARY STATE CONFIG ARGUMENT...
#   STATE: three letters for descriptors 0, 1 and 2: u usable (0 is ok.vtx,
#   1 the empty file o, 2 the empty file e), c closed, p "/" opened O_PATH.
#   CONFIG: free; a policy of the launcher (getflerr, getflkill, fcntlkill,
#   pollinval, epollerr, ...); nN, an open-file limit of N; excl, the
#   preloaded /dev/null that admits one open at a time; cloexecerr and
#   cloexeckill, the preloaded filter on opens that carry O_CLOEXEC;
#   close-kill-N, close-err-N and close-err-all, the preloaded filter on
#   close(N) or on every close (VTX_CLOSE=kill:N, err:N, err:all); or
#   pre-close-kill-N, the same filter installed before exec by
#   close-preexec, which the launcher runs after setting the descriptors.
#   Several joined by "+", as close-err-all+n4.
#   @D in an argument stands for the case's directory.
# Prints: LABEL | STATE | CONFIG | ARGUMENTS | status | the first line of
# standard error, with a hexadecimal address in backquotes shown as ADDR |
# bytes on standard output | files made | links replaced.
run() {
    label=$1 bin=$2 state=$3 config=$4
    shift 4
    shown="$*"
    n=$((n + 1))
    dir=$WORK/c$n
    mkdir "$dir" || exit 2
    printf 'fn main() -> i64 {\n    return 7\n}\n' > "$dir/ok.vtx"
    printf 'fn main() -> i64 {\n    return 0 @ 1\n}\n' > "$dir/bad.vtx"
    ln -s /proc/self/fd/0 "$dir/l0"
    ln -s /proc/self/fd/1 "$dir/l1"
    ln -s /proc/self/fd/2 "$dir/l2"
    : > "$dir/o"
    : > "$dir/e"
    flags=""
    i=0
    for s in $(echo "$state" | sed 's/./& /g'); do
        case $s in c) flags="$flags -c $i" ;; p) flags="$flags -p $i" ;; esac
        i=$((i + 1))
    done
    pre="" wrap=""
    for c in $(echo "$config" | tr + ' '); do
        case $c in
            free) ;;
            n[0-9]) flags="$flags -n ${c#n}:${c#n}" ;;
            excl) pre="LD_PRELOAD=$EXCL" ;;
            cloexecerr) pre="LD_PRELOAD=$CLOEXEC_ERR" ;;
            cloexeckill) pre="LD_PRELOAD=$CLOEXEC_KILL" ;;
            close-*)
                a=${c#close-}
                pre="VTX_CLOSE=${a%%-*}:${a#*-} LD_PRELOAD=$CLOSE_FILTER" ;;
            pre-close-*)
                a=${c#pre-close-}
                wrap="\"\$CLOSE_PREEXEC\" ${a%%-*}:${a#*-}" ;;
            *) flags="$flags -s $c" ;;
        esac
    done
    set -- $(for a in "$@"; do printf '%s\n' "$a" | sed "s|@D|$dir|g"; done)
    VERTEX=$bin CLOSE_PREEXEC=${CLOSE_PREEXEC:-}
    export VERTEX LAUNCH CLOSE_PREEXEC
    (cd "$dir" && timeout -k 1 5 sh -c \
        "exec 0<ok.vtx 1>o 2>e; $pre exec \"\$LAUNCH\" $flags -- $wrap \"\$VERTEX\" \"\$@\"" sh "$@")
    status=$?
    err=$(head -n 1 "$dir/e" | sed -e "s|$dir|@D|g" -e 's/`[0-9a-f]\{6,16\}`/`ADDR`/g')
    out=$(wc -c < "$dir/o" | tr -d ' ')
    made=$(cd "$dir" && ls -A | grep -v -x -e o -e e -e ok.vtx -e bad.vtx -e 'l[012]' | tr '\n' ' ')
    replaced=""
    for l in l0 l1 l2; do
        if [ -f "$dir/$l" ] && [ ! -h "$dir/$l" ]; then replaced="$replaced$l "; fi
    done
    printf '%s | %s | %s | %s | %s | err[%s] | out[%s] | made[%s] | replaced[%s]\n' \
        "$label" "$state" "$config" "$shown" "$status" "$err" "$out" "$made" "$replaced" \
        | tee -a "$WORK/actual"
}

# each STATE CONFIG ARGUMENT...: the case on today's command, on B2S when
# VERTEX_B2S is set, on B2Q when VERTEX_B2Q is set, and on B2R, in that
# order. With RELEASE=1, on the release builds named by
# VERTEX_BASE_RELEASE, VERTEX_B2S_RELEASE, VERTEX_B2Q_RELEASE and
# VERTEX_B2R_RELEASE instead, labelled base-rel, b2s-rel, b2q-rel, b2r-rel.
each() {
    if [ "${RELEASE:-0}" = 1 ]; then
        run base-rel "$VERTEX_BASE_RELEASE" "$@"
        [ -n "${VERTEX_B2S_RELEASE:-}" ] && run b2s-rel "$VERTEX_B2S_RELEASE" "$@"
        [ -n "${VERTEX_B2Q_RELEASE:-}" ] && run b2q-rel "$VERTEX_B2Q_RELEASE" "$@"
        run b2r-rel "$VERTEX_B2R_RELEASE" "$@"
    else
        run base "$VERTEX_BASE" "$@"
        [ -n "${VERTEX_B2S:-}" ] && run b2s "$VERTEX_B2S" "$@"
        [ -n "${VERTEX_B2Q:-}" ] && run b2q "$VERTEX_B2Q" "$@"
        run b2r "$VERTEX_B2R" "$@"
    fi
    return 0
}

# expect: reads the expected lines on standard input, keeps those of the
# binaries that were run, and compares them with what was printed.
expect() {
    if [ -n "${VERTEX_B2S:-}" ]; then cat; else grep -v '^b2s '; fi |
        if [ -n "${VERTEX_B2S_RELEASE:-}" ]; then cat; else grep -v '^b2s-rel '; fi |
        if [ -n "${VERTEX_B2Q:-}" ]; then cat; else grep -v '^b2q '; fi |
        if [ -n "${VERTEX_B2Q_RELEASE:-}" ]; then cat; else grep -v '^b2q-rel '; fi |
        if [ -n "${VERTEX_BASE_RELEASE:-}" ]; then cat; else grep -v -e '^base-rel ' -e '^b2r-rel '; fi \
        > "$WORK/expected"
    if diff "$WORK/expected" "$WORK/actual" > "$WORK/diff"; then
        echo "as expected: $(wc -l < "$WORK/actual" | tr -d ' ') lines"
    else
        echo "NOT as expected:"
        cat "$WORK/diff"
        exit 1
    fi
}
