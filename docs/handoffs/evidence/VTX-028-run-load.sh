#!/bin/sh
# R8 under load, after the second review of pull request #110: class.py
# ptmx=N on the real output and stand-ins 1 and 3 while L busy loops, each
# ended by `timeout` at 120 s at the latest, keep the processors busy. The
# loops are killed as soon as the runs end.
#
# usage: orchestration/capped sh run-load.sh <evidence directory> <L> <N>
set -u
E=$1
loops=$2
runs=$3
pids=
i=0
while [ "$i" -lt "$loops" ]; do
    timeout 120 sh -c 'while :; do :; done' &
    pids="$pids $!"
    i=$((i + 1))
done
sleep 1
/usr/bin/python3 -I "$E/scripts/class.py" "ptmx=$runs" \
    "real=$E/bin/trap" \
    "option1=$E/bin/trap-pipe-xfsz" \
    "option3=$E/bin/trap-all" \
    >"$E/out/class-ptmx-load.tsv" 2>&1
status=$?
kill $pids 2>/dev/null
wait
echo "ptmx under load ($loops loops, $runs runs each): exit $status"
