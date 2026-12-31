#!/bin/sh
# The runs added after the review of pull request #110 (R8 to R10):
#   R8  class.py ptmx: standard error the master of the program's own
#       controlling terminal, ISIG on, VINTR the first byte of the message,
#       50 runs each, and a shell that writes the same byte and then sleeps;
#   R9  class.py timer: an interval timer set before execve fires while the
#       trap waits on a full pipe;
#   R10 CPython's dispositions at start-up, and its uncaught error under
#       `ulimit -f 0` with standard error a regular file.
#
# usage: orchestration/capped sh run-review.sh <evidence directory>
set -u
E=$1
mkdir -p "$E/work/review"
cd "$E/work/review" || exit 2
/usr/bin/python3 -I "$E/scripts/class.py" ptmx \
    "real=$E/bin/trap" \
    "option1=$E/bin/trap-pipe-xfsz" \
    "option3=$E/bin/trap-all" \
    "shell-writes-v-then-sleeps=/bin/sh,-c,printf v >&2; sleep 1" \
    >"$E/out/class-ptmx.tsv" 2>&1
echo "ptmx: exit $?"
/usr/bin/python3 -I "$E/scripts/class.py" timer \
    "real=$E/bin/trap" \
    "option1=$E/bin/trap-pipe-xfsz" \
    "option3=$E/bin/trap-all" \
    >"$E/out/class-timer.tsv" 2>&1
echo "timer: exit $?"
{
    echo "CPython at start-up: $(/usr/bin/python3 -I -c 'print(" ".join(l.split()[0] + " " + l.split()[1] for l in open("/proc/self/status") if l.startswith(("SigIgn", "SigBlk"))))')"
    for limit in none 0; do
        rm -f e
        if [ "$limit" = none ]; then pre=; else pre="ulimit -f $limit;"; fi
        sh -c "$pre (exec /usr/bin/python3 -I -c '1/0' 2>e); echo \"status \$?\"" 2>&1 | cat >out.txt
        echo "python3 -c '1/0' 2>e, limit $limit: $(tr '\n' ' ' <out.txt); e is $(wc -c <e) bytes"
    done
} >"$E/out/languages.txt" 2>&1
echo "languages: exit $?"
