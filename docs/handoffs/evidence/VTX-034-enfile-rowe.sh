#!/bin/sh
# VTX-034: the ENFILE form of #69's abort on #105's command without the race
# (pull request #112, the reviewer agent's K1 in comment 7922356627). Standard
# error alone closed, `check ok.vtx`, and a full system-wide table of open
# files modelled by injection: every openat from the start's open of
# /dev/null on, and every epoll_create1, refused with ENFILE. No table is
# filled, which would reach the whole host.
#   table:        as is.
#   table+fcntl:  the command's fcntl calls refused with EPERM as well, as a
#                 policy does in ADR-0012's row E; the start then leaves
#                 descriptor 2 to the runtime (tools/cli/xfsz/src/lib.rs,
#                 lines 57 to 59 and 268 to 272).
#   table+poll:   every poll refused with EINVAL instead, as a policy does in
#                 ADR-0012's row B (lines 482 and 499); the start then
#                 returns having made no other call (tools/cli/xfsz/src/lib.rs,
#                 lines 47 to 49 and 234 to 237), and the runtime's fallback
#                 decides (the guardian agent on c30e624, comment 7922475490).
# The counts come from a trace without injection, the reviewer agent's: the
# seventh openat is the start's /dev/null and the fifth fcntl the command's
# first, the ones before them being the shell's and the loader's. In
# table+poll the start opens nothing, so the runtime's open of /dev/null is
# the seventh openat or a later one, and is refused either way.
#
# Usage: sh VTX-034-enfile-rowe.sh WORK BIN
#   WORK an empty directory; BIN #105's command, named by its digest in the
#   handoff. Run through orchestration/capped.
#
# The loop is the reviewer agent's probe as its copy in its scratch directory
# has it (probe/rowe/rowe.sh), which is the text of comment 7922356627 with
# the lines that print the trace; ok.vtx is written first. For table+poll,
# VTX-034's second step added the mode, poll to the calls traced, the lines
# of poll and F_GETFD to those printed, poll to where the printing starts,
# and a cut at 140 columns in place of 110, so that an injected poll's line
# keeps its "(INJECTED)". The shell that runs this script prints "Aborted"
# when strace ends by SIGABRT, before the line of that mode's status.
#
# Expected, written before the first run here, from comment 7922356627:
#   table: status 2. The start's openat of /dev/null gets ENFILE (injected),
#     fcntl(2, F_GETFL) gets EBADF, epoll_create1 gets ENFILE (injected),
#     then exit_group(2): W2's 2, with no second open of /dev/null.
#   table+fcntl: status 134. The start's openat of /dev/null gets ENFILE,
#     fcntl(2, F_GETFL) gets EPERM (injected), the runtime's openat of
#     /dev/null gets ENFILE, then SIGABRT: the ENFILE form of #69's abort.
#
# Expected for the second step, written before its first run, from ADR-0012
# lines 473, 482 and 499, the guardian agent's argument (comment 7922475490)
# and tools/cli/xfsz/src/lib.rs:
#   table and table+fcntl: the statuses and calls above, and the lines the
#     first run printed, with lines of poll added: in table, one poll, the
#     start's, giving 1 with POLLNVAL on descriptor 2 alone; in table+fcntl,
#     that one and then the runtime's, giving the same, before the runtime's
#     openat of /dev/null.
#   table+poll: status 134. The start's poll gets EINVAL (injected), and the
#     start makes no other call: no openat of /dev/null, no fcntl(F_GETFL),
#     no epoll_create1. The runtime's poll gets EINVAL (injected), then
#     fcntl(0, F_GETFD) and fcntl(1, F_GETFD) succeed and fcntl(2, F_GETFD)
#     gets EBADF; the runtime's openat of /dev/null, the only one, gets
#     ENFILE (injected), then SIGABRT: the ENFILE form of #69's abort, by
#     row B, with no race.
cd "$1" || exit 3; b=$2
printf 'fn main() -> i64 {\n    return 7\n}\n' > ok.vtx
for mode in table table+fcntl table+poll; do
  extra=""
  [ "$mode" = table+fcntl ] && extra="-e inject=fcntl:error=EPERM:when=5+"
  [ "$mode" = table+poll ] && extra="-e inject=poll:error=EINVAL"
  rm -f st o
  strace -f -qq -o st -e trace=openat,fcntl,poll,epoll_create1,rt_sigprocmask,tgkill,exit_group \
    -e inject=openat:error=ENFILE:when=7+ -e inject=epoll_create1:error=ENFILE $extra \
    /bin/sh -c 'exec 2>&-; exec "$0" check ok.vtx >o' "$b"
  s=$?
  printf '== %s: status %s\n' "$mode" "$s"
  sed -n '/vertex-head\|\/dev\/null\|poll(/,$p' st | sed -E 's/^[0-9]+ +/   /' | grep -E 'dev/null|poll|F_GETFL|F_GETFD|tgkill|exit_group|SIGABRT|killed' | cut -c1-140
done
