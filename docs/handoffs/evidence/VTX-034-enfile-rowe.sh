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
# The counts come from a trace without injection, the reviewer agent's: the
# seventh openat is the start's /dev/null and the fifth fcntl the command's
# first, the ones before them being the shell's and the loader's.
#
# Usage: sh VTX-034-enfile-rowe.sh WORK BIN
#   WORK an empty directory; BIN #105's command, named by its digest in the
#   handoff. Run through orchestration/capped.
#
# The loop is the reviewer agent's probe as its copy in its scratch directory
# has it (probe/rowe/rowe.sh), which is the text of comment 7922356627 with
# the lines that print the trace; ok.vtx is written first. The shell that
# runs this script prints "Aborted" when strace ends by SIGABRT.
#
# Expected, written before the first run here, from comment 7922356627:
#   table: status 2. The start's openat of /dev/null gets ENFILE (injected),
#     fcntl(2, F_GETFL) gets EBADF, epoll_create1 gets ENFILE (injected),
#     then exit_group(2): W2's 2, with no second open of /dev/null.
#   table+fcntl: status 134. The start's openat of /dev/null gets ENFILE,
#     fcntl(2, F_GETFL) gets EPERM (injected), the runtime's openat of
#     /dev/null gets ENFILE, then SIGABRT: the ENFILE form of #69's abort.
cd "$1" || exit 3; b=$2
printf 'fn main() -> i64 {\n    return 7\n}\n' > ok.vtx
for mode in table table+fcntl; do
  extra=""; [ "$mode" = table+fcntl ] && extra="-e inject=fcntl:error=EPERM:when=5+"
  rm -f st o
  strace -f -qq -o st -e trace=openat,fcntl,epoll_create1,rt_sigprocmask,tgkill,exit_group \
    -e inject=openat:error=ENFILE:when=7+ -e inject=epoll_create1:error=ENFILE $extra \
    /bin/sh -c 'exec 2>&-; exec "$0" check ok.vtx >o' "$b"
  s=$?
  printf '== %s: status %s\n' "$mode" "$s"
  sed -n '/vertex-head\|\/dev\/null/,$p' st | sed -E 's/^[0-9]+ +/   /' | grep -E 'dev/null|epoll|F_GETFL|tgkill|exit_group|SIGABRT|killed' | cut -c1-110
done
