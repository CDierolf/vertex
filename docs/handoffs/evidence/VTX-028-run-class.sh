#!/bin/sh
# Runs class.py's three experiments on the real output, the three
# stand-ins, and `vertex check` of a source with one error.
#
# usage: orchestration/capped sh run-class.sh <evidence directory>
set -u
E=$1
mkdir -p "$E/work/class"
cd "$E/work/class" || exit 2
printf 'fn main() -> i64 { return x }\n' >bad.vtx
for experiment in tostop fasync stalled; do
    /usr/bin/python3 -I "$E/scripts/class.py" "$experiment" \
        "real=$E/bin/trap" \
        "option1=$E/bin/trap-pipe-xfsz" \
        "option4=$E/bin/trap-pipe-xfsz-ttou" \
        "option3=$E/bin/trap-all" \
        "vertex-check-bad=$E/bin/vertex,check,bad.vtx" \
        >"$E/out/class-$experiment.tsv" 2>&1
    echo "$experiment: exit $?"
done
