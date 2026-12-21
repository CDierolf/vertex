#!/bin/sh
# VTX-034: C13 at a full system-wide table of open files (ENFILE), the pair
# behind the owner's answer "Widen the clause" (pull request #112, the
# reviewer agent's H1 in comment 7921212999 and its probe in comment
# 7921971957). Neither part fills the system's table, which would reach the
# whole host; what a full table does is argued from the two parts.
#
# Usage: sh VTX-034-enfile.sh WORK BIN...
#   WORK an empty directory; each BIN a vertex command, named by its digest
#   in the handoff. Run through orchestration/capped.
#
# Part 1 is the reviewer agent's probe as comment 7921971957 gives it, with
# ok.vtx written first: the opens, duplicates and closes of `check ok.vtx`
# with descriptor 2 usable (uuu) and closed (uuc), with no injection and no
# limit. Lines of F_GETFD and F_SETFD are left out. Lines of close and fcntl
# that return 0 are printed: the filter meant for them, ^(close|fcntl), does
# not match under -f, where each line starts with a process ID. They are kept
# on purpose, since they show the start's /dev/null closed and the runtime's
# kept (the reviewer agent's K2 on 8190b3e; the filter is its probe's, as
# given). Column 1 of each traced line is a process ID, which differs from run
# to run.
# Part 2 is the injection the same comment gives beside it: ENFILE returned
# to the open of ok.vtx, in both states.
#
# Expected, written before the first run here, from comments 7921212999 and
# 7921971957:
#   part 1, #105's command (vertex-head): uuu status 0, uuc status 0.
#     uuu opens no /dev/null. uuc opens /dev/null on 2 twice, the start's,
#     closed again, and the runtime's, which is not closed before
#     openat("ok.vtx"), so uuc holds one more open file there than uuu.
#   part 2, #105's command: uuu status 2, uuc status 2; in uuu, standard
#     error's first line is
#     "vertex: cannot read the source: Too many open files in system (os error 23)".
cd "$1" || exit 3; shift
printf 'fn main() -> i64 {\n    return 7\n}\n' > ok.vtx
for b in "$@"; do
  for state in uuu uuc; do
    case $state in uuu) setup='exec 2>e' ;; uuc) setup='exec 2>&-' ;; esac
    rm -f e st o
    strace -f -qq -o st -e trace=openat,open,close,dup,dup2,dup3,fcntl,epoll_create1,pipe2,socket,eventfd2 \
      /bin/sh -c "$setup; exec \"\$0\" check ok.vtx >o" "$b"
    s=$?
    printf '== %s %s status %s\n' "$(basename "$b")" "$state" "$s"
    grep -v -E '^(close|fcntl)\(.*= 0$' st | grep -v 'F_GETFD\|F_SETFD' | sed 's/^/   /'
  done
done
for b in "$@"; do
  for state in uuu uuc; do
    case $state in uuu) setup='exec 2>e' ;; uuc) setup='exec 2>&-' ;; esac
    rm -f e o
    strace -f -qq -o /dev/null -P ok.vtx -e inject=openat:error=ENFILE \
      /bin/sh -c "$setup; exec \"\$0\" check ok.vtx >o" "$b"
    s=$?
    line=$(test -f e && head -n 1 e)
    printf '== %s %s ENFILE injected at ok.vtx: status %s; e: %s\n' "$(basename "$b")" "$state" "$s" "$line"
  done
done
