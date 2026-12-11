#!/bin/sh
# VTX-026, issue #79's base case: descriptor 0, 1 or 2 open only as a path
# (here "/" opened O_PATH). Today's command is ended by SIGABRT (134) where
# /dev/null cannot be opened, and also at an open-file limit of three with
# /dev in place; B2R closes the descriptor and puts its placeholder there.
# The first two cases are the limit test W4 asks for, which needs no
# namespace; the rest need /dev without /dev/null.
#
# Revision: today's command is 63a9aa2, whose tools/cli is c3c769c's; B2R
# is 63a9aa2 with the six files of VTX-026-b2r-amendment.patch, W4's texts
# (lib.rs SHA-256
# 6728e335185db5383fe52f207e2417b932bf3d077a271825b31883ab11f98f34). Debug
# builds (see VTX-026-repro-lib.sh). Needs: an unprivileged user and mount
# namespace, so run it as `unshare -r -m sh VTX-026-repro-issue79.sh`.
# The expected lines are the matrix's rows (environment `dev`, config `n3`;
# environment `absent`, config `free`), copied before this script was
# first run (B2R's from E66's rows).
. "$(dirname "$0")/VTX-026-repro-lib.sh"
need VERTEX_BASE VERTEX_B2R LAUNCH WORK
each cpu n3 check ok.vtx
each cpu n3 --help
nodev
each puu free check ok.vtx
each puu free check /dev/stdin
each upu free --help
each uup free check bad.vtx
expect <<'EOF'
base | cpu | n3 | check ok.vtx | 134 | err[] | out[0] | made[] | replaced[]
b2s | cpu | n3 | check ok.vtx | 2 | err[vertex: ok.vtx: cannot read the source: Too many open files (os error 24)] | out[0] | made[] | replaced[]
b2r | cpu | n3 | check ok.vtx | 2 | err[vertex: ok.vtx: cannot read the source: Too many open files (os error 24)] | out[0] | made[] | replaced[]
base | cpu | n3 | --help | 134 | err[] | out[0] | made[] | replaced[]
b2s | cpu | n3 | --help | 2 | err[vertex: cannot write the usage: Invalid argument (os error 22)] | out[0] | made[] | replaced[]
b2r | cpu | n3 | --help | 2 | err[vertex: cannot write the usage: Invalid argument (os error 22)] | out[0] | made[] | replaced[]
base | puu | free | check ok.vtx | 134 | err[] | out[0] | made[] | replaced[]
b2s | puu | free | check ok.vtx | 0 | err[] | out[0] | made[] | replaced[]
b2r | puu | free | check ok.vtx | 0 | err[] | out[0] | made[] | replaced[]
base | puu | free | check /dev/stdin | 134 | err[] | out[0] | made[] | replaced[]
b2s | puu | free | check /dev/stdin | 2 | err[vertex: /dev/stdin: cannot read the source: Permission denied (os error 13)] | out[0] | made[] | replaced[]
b2r | puu | free | check /dev/stdin | 2 | err[vertex: /dev/stdin: cannot read the source: Permission denied (os error 13)] | out[0] | made[] | replaced[]
base | upu | free | --help | 134 | err[] | out[0] | made[] | replaced[]
b2s | upu | free | --help | 2 | err[vertex: cannot write the usage: Invalid argument (os error 22)] | out[0] | made[] | replaced[]
b2r | upu | free | --help | 2 | err[vertex: cannot write the usage: Invalid argument (os error 22)] | out[0] | made[] | replaced[]
base | uup | free | check bad.vtx | 134 | err[] | out[0] | made[] | replaced[]
b2s | uup | free | check bad.vtx | 1 | err[] | out[0] | made[] | replaced[]
b2r | uup | free | check bad.vtx | 1 | err[] | out[0] | made[] | replaced[]
EOF
