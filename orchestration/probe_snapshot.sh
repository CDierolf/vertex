#!/bin/sh
# A probe, never merged: the state of GitHub's machine between two steps.
# What a command here cannot tell is no failure of the probe.
echo "##### SNAPSHOT $1 $(date -u +%H:%M:%S)"
uptime
grep -E '^(MemTotal|MemFree|MemAvailable|SwapTotal|SwapFree|Shmem|Slab|SUnreclaim|KernelStack|PageTables|Percpu|VmallocUsed|Committed_AS|Dirty|Writeback):' /proc/meminfo | tr -s ' ' | paste -s -d ' '
df -h / /tmp /mnt 2>/dev/null | tr -s ' '; df -i / | tail -1 | tr -s ' '
echo "file-nr $(cat /proc/sys/fs/file-nr) pid_max $(cat /proc/sys/kernel/pid_max) core_pattern $(cat /proc/sys/kernel/core_pattern) processes $(ps -e --no-headers | wc -l) last-pid $(cut -d' ' -f5 /proc/loadavg)"
echo "--- by memory"; ps -eo pid,ppid,user,etimes,pcpu,rss,stat,args --sort=-rss | head -14 | cut -c1-170
echo "--- by processor"; ps -eo pid,ppid,user,etimes,pcpu,rss,stat,args --sort=-pcpu | head -10 | cut -c1-170
echo "--- of ours"; ps -eo pid,ppid,etimes,pcpu,rss,stat,args | grep -E 'vertex|strace|unshare|apport|coredump|/bin/sh' | grep -v -E 'grep|probe_snapshot' | head -20 | cut -c1-170
if [ "${2-}" = long ]; then
    echo "--- namespaces"; sudo lsns -n -o TYPE 2>/dev/null | sort | uniq -c | paste -s -d ' '
    echo "--- crashes"; ls -la /var/crash /var/lib/systemd/coredump 2>/dev/null | tail -8; ulimit -c
    echo "--- slab"; sudo awk 'NR>2 {printf "%d KB %s %d\n", $3*$4/1024, $1, $2}' /proc/slabinfo | sort -rn | head -12
    echo "--- kernel"; sudo dmesg -T | tail -60 | cut -c1-200
    echo "--- journal"; sudo journalctl --no-pager -p warning -n 50 | cut -c1-200
    echo "--- tmp"; sudo du -xsh /tmp /var/log /var/crash 2>/dev/null; ls /tmp | wc -l
fi
exit 0
