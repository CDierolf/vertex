#!/bin/sh
# VTX-034: issue #98's second case, the second openat of /dev/null refused
# (strace's injection, EBUSY), with no limit on open files. Each state of
# descriptors 0 to 2 that ADR-0016 classifies, with its pair whose descriptor
# 2 is usable: uuc against uuu, and cuc against cuu.
#
# Usage: sh VTX-034-second-case.sh WORK BIN...
#   WORK an empty directory; each BIN a vertex command, named by its digest
#   in the handoff. Run through orchestration/capped.
#
# Expected, written before the first run, from R105-5, issue #98's comment
# 7914470078, try-094's logs/count-probe.txt and W4's account of B2R's start
# (its open of /dev/null on a closed 0 to 2 is closed again, and the
# runtime's open is then the second):
#   today's command (vertex-base): 0 in every state, both command lines;
#   #105's command (vertex-head): uuu 0; uuc 134; cuc 134; cuu 134.
# If cuu gives 134, the row with 0 and 2 closed does not differ from its pair.
cd "$1" || exit 3
shift
printf 'fn main() -> i64 {\n    return 7\n}\n' > ok.vtx
for b in "$@"; do
  for state in uuu uuc cuu cuc; do
    case $state in
      uuu) setup='exec 2>e' ;;
      uuc) setup='exec 2>&-' ;;
      cuu) setup='exec 0<&- 2>e' ;;
      cuc) setup='exec 0<&- 2>&-' ;;
    esac
    for a in --help "check ok.vtx"; do
      rm -f e st o
      strace -qq -o st -P /dev/null -e trace=openat,dup,close \
        -e inject=openat:error=EBUSY:when=2 \
        /bin/sh -c "$setup; exec \"\$0\" \$1 \$2 >o" "$b" $a
      s=$?
      line=$(test -f e && head -n 1 e)
      calls=$(sed 's/  */ /g' st | tr '\n' ';')
      printf '%s\t%s\t%s\tstatus %s\te: %s\tcalls: %s\n' "$(basename "$b")" "$state" "$a" "$s" "$line" "$calls"
    done
  done
done
