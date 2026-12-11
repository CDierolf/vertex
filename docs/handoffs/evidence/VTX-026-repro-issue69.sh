#!/bin/sh
# VTX-026, issue #69's base case: descriptor 0, 1 or 2 closed where
# /dev/null cannot be opened. Today's command is ended by SIGABRT (134)
# before main; B2Q puts its placeholder on the descriptor and runs, or,
# where the placeholder is refused too, ends with status 2 (W2's second
# paragraph), with its line where standard error is usable.
#
# Revision: today's command is c3c769c; B2Q is c3c769c with
# tools/cli/xfsz/src/lib.rs replaced by ADR-0012 W4's text (SHA-256
# 2772658e47c76e5902b58b4113d78d710f60320f2a5edebcd50d6fbcd2a4e528). Debug
# builds (see VTX-026-repro-lib.sh). Needs: an unprivileged user and mount
# namespace, so run it as `unshare -r -m sh VTX-026-repro-issue69.sh`.
# The expected lines are the matrix's rows (environment `absent`, configs
# `free` and `epollerr`), copied before this script was first run.
. "$(dirname "$0")/VTX-026-repro-lib.sh"
need VERTEX_BASE VERTEX_B2Q LAUNCH WORK
nodev
each cuu free check ok.vtx
each cuu free check /dev/stdin
each cuu free build ok.vtx -o out
each ucu free --help
each uuc free check bad.vtx
each cuu epollerr check ok.vtx
each uuc epollerr check ok.vtx
expect <<'EOF'
base | cuu | free | check ok.vtx | 134 | err[] | out[0] | made[] | replaced[]
b2s | cuu | free | check ok.vtx | 0 | err[] | out[0] | made[] | replaced[]
b2q | cuu | free | check ok.vtx | 0 | err[] | out[0] | made[] | replaced[]
base | cuu | free | check /dev/stdin | 134 | err[] | out[0] | made[] | replaced[]
b2s | cuu | free | check /dev/stdin | 2 | err[vertex: /dev/stdin: cannot read the source: Permission denied (os error 13)] | out[0] | made[] | replaced[]
b2q | cuu | free | check /dev/stdin | 2 | err[vertex: /dev/stdin: cannot read the source: Permission denied (os error 13)] | out[0] | made[] | replaced[]
base | cuu | free | build ok.vtx -o out | 134 | err[] | out[0] | made[] | replaced[]
b2s | cuu | free | build ok.vtx -o out | 0 | err[] | out[0] | made[out ] | replaced[]
b2q | cuu | free | build ok.vtx -o out | 0 | err[] | out[0] | made[out ] | replaced[]
base | ucu | free | --help | 134 | err[] | out[0] | made[] | replaced[]
b2s | ucu | free | --help | 2 | err[vertex: cannot write the usage: Invalid argument (os error 22)] | out[0] | made[] | replaced[]
b2q | ucu | free | --help | 2 | err[vertex: cannot write the usage: Invalid argument (os error 22)] | out[0] | made[] | replaced[]
base | uuc | free | check bad.vtx | 134 | err[] | out[0] | made[] | replaced[]
b2s | uuc | free | check bad.vtx | 1 | err[] | out[0] | made[] | replaced[]
b2q | uuc | free | check bad.vtx | 1 | err[] | out[0] | made[] | replaced[]
base | cuu | epollerr | check ok.vtx | 134 | err[] | out[0] | made[] | replaced[]
b2s | cuu | epollerr | check ok.vtx | 2 | err[vertex: cannot start: descriptor 0 is closed or open only as a path, and neither /dev/null nor a placeholder can be put on it: Operation not permitted (os error 1)] | out[0] | made[] | replaced[]
b2q | cuu | epollerr | check ok.vtx | 2 | err[vertex: cannot start: descriptor 0 is closed or open only as a path, and neither /dev/null nor a placeholder can be put on it: Operation not permitted (os error 1)] | out[0] | made[] | replaced[]
base | uuc | epollerr | check ok.vtx | 134 | err[] | out[0] | made[] | replaced[]
b2s | uuc | epollerr | check ok.vtx | 2 | err[] | out[0] | made[] | replaced[]
b2q | uuc | epollerr | check ok.vtx | 2 | err[] | out[0] | made[] | replaced[]
EOF
