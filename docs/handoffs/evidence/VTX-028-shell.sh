#!/bin/sh
# The board's own cases, from a shell: dash and bash, each starting the
# program as a child and reporting $?, under `ulimit -f 0` with standard
# error a regular file, with SIGXFSZ at its default and ignored by the
# shell (`trap '' XFSZ`); then a trace of the write under each program.
#
# usage: sh shell.sh <work directory> <program>...
# Run through orchestration/capped.
set -u
work=$1
shift
cd "$work" || exit 2
echo "dash: $(dpkg-query -W -f "\${Version}" dash 2>/dev/null); bash: $(bash -c "echo \$BASH_VERSION")"
echo "SIGXFSZ here: $(grep -E '^Sig(Ign|Blk)' /proc/self/status | tr '\n' ' ')"
for program in "$@"; do
    name=$(basename "$program")
    for shell in dash bash; do
        for disposition in default ignored; do
            rm -f e
            if [ "$disposition" = ignored ]; then pre="trap '' XFSZ;"; else pre=; fi
            # The inner shell's own output goes through a pipe, which the
            # limit does not reach; a regular file there would end the
            # inner shell itself at its first write. The program is started
            # by a subshell that `exec`s it with the redirection, because
            # dash writes its notice of a signal to the descriptor 2 of the
            # command it ran: `"$0" 2>e` under the limit ends dash itself
            # when it writes "File size limit exceeded" into e.
            $shell -c "$pre ulimit -f 0; (exec \"\$0\" 2>e); echo \"status \$?\"" "$program" 2>&1 | cat >out.txt
            printf '%s, %s, ulimit -f 0, SIGXFSZ %s: e is %s bytes; the shell printed: %s\n' \
                "$name" "$shell" "$disposition" "$(wc -c <e)" "$(tr '\n' ' ' <out.txt)"
        done
    done
    # The same with no limit, for comparison.
    rm -f e
    dash -c '"$0" 2>e; echo "status $?"' "$program" >out.txt
    printf '%s, dash, no limit: %s; e holds %s\n' "$name" "$(cat out.txt)" "$(od -c e | head -2 | tr -s ' ' | tr '\n' ' ')"
    # The mechanism: strace's own output is not limited, since prlimit puts
    # the limit on itself just before it becomes the program.
    rm -f e trace.txt
    strace -f -o trace.txt prlimit --fsize=0 "$program" 2>e
    echo "$name, strace -f prlimit --fsize=0, status $?:"
    grep -E 'rt_sigprocmask|^[0-9]+ +write|SIGXFSZ|exit_group|\+\+\+' trace.txt | sed 's/^[0-9]* */    /'
done
