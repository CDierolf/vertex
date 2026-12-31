#!/bin/sh
# VTX-030 (2026-12-21): does the session's `rm` make /dev/null a regular file
# where /dev is an empty tmpfs, as VTX-026-e67.sh's `use` (rm -rf "$P/c")
# does after `fresh_dev absent`? Run inside `capped unshare -r -m`, twice:
# with PATH as the session gives it (the guarded rm first), and with PATH set
# to the system's directories. Each in a /dev of its own.
#
# Expected, written before the run: with the session's PATH, "/dev/null:
# regular empty file" after the rm; with the system's PATH, "/dev/null: none".
# Before the rm, "none" both times.
P=$(mktemp -d)
for which in session system; do
    if [ $which = system ]; then PATH=/usr/sbin:/usr/bin:/sbin:/bin; export PATH; fi
    mount -t tmpfs -o mode=755 none /dev || exit 91
    before=$(if [ -e /dev/null ]; then stat -c '%F' /dev/null; else echo none; fi)
    mkdir "$P/c"
    rm -rf "$P/c"
    after=$(if [ -e /dev/null ]; then stat -c '%F' /dev/null; else echo none; fi)
    echo "$which: rm is $(command -v rm); /dev/null before: $before; after rm -rf: $after"
    /usr/bin/umount /dev
done
/usr/bin/rmdir "$P"
