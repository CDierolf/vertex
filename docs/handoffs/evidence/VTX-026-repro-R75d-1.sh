#!/bin/sh
# VTX-026, the Claude reviewer agent's R75d-1 on 8b72d9b: a filter that
# refuses close with EPERM (VTX-026-close-filter.c, VTX_CLOSE=err:all, or
# err:3 for descriptor 3 alone), with descriptor 0 open only as a path and
# /dev in place. B2R's check opens /dev/null on 3 and closes it; the close
# is refused and ignored, so B2R holds a descriptor today's command does
# not, and every later descriptor is one higher. A program that reads a
# descriptor by number reads another file (check /dev/fd/5); at an
# open-file limit B2R meets it one descriptor earlier: 2 where today's
# gives 0, and where the limit leaves no room for the runtime's own open of
# /dev/null, SIGABRT (134) before main where today's command reports the
# limit with 2 (the abort of issue #79, brought back by the filter). The
# fourth case is the same limit without the filter: both give 2. This is
# the limitation W4 records ("What B2R's start adds"); it is not fixed.
#
# Revision: today's command is 63a9aa2, whose tools/cli is c3c769c's; B2R
# is 63a9aa2 with the six files of VTX-026-b2r-amendment.patch, W4's texts
# (lib.rs SHA-256 6728e335185db538...); 8b72d9b's tools/cli is the same.
# Debug builds, and release builds when VERTEX_BASE_RELEASE and
# VERTEX_B2R_RELEASE are set (measured: today's 52b4471a98edde82... and
# 8767d8d6c5f1a2bc..., B2R's fcff7836a91bb3ed... and 5e3840e9f9bcc6a0...).
# Needs: the launcher and CLOSE_FILTER (see VTX-026-repro-lib.sh); /dev in
# place, no namespace; no descriptor above 2 open where it is started (the
# first case reads /dev/fd/5). The expected lines are the reviewer agent's
# rows (its repro-close.sh, the first case) and try-093's E70 rows (the
# others), copied before this script was first run.
. "$(dirname "$0")/VTX-026-repro-lib.sh"
need VERTEX_BASE VERTEX_B2R LAUNCH CLOSE_FILTER WORK
each puu close-err-all check /dev/fd/5
each puu close-err-all+n6 --help
each puu close-err-all+n6 check ok.vtx
each puu close-err-all+n4 check ok.vtx
each puu n4 check ok.vtx
each ppp close-err-all+n8 check ok.vtx
each puu close-err-3+n4 check ok.vtx
if [ -n "${VERTEX_BASE_RELEASE:-}" ]; then
    need VERTEX_B2R_RELEASE
    RELEASE=1 each puu close-err-all+n4 check ok.vtx
fi
expect <<'EOF'
base | puu | close-err-all | check /dev/fd/5 | 2 | err[vertex: /dev/fd/5: cannot read the source: No such file or directory (os error 2)] | out[0] | made[] | replaced[]
b2r | puu | close-err-all | check /dev/fd/5 | 1 | err[/dev/fd/5:1:1: error[invalid-token]: `ADDR` is not an integer literal] | out[0] | made[] | replaced[]
base | puu | close-err-all+n6 | --help | 0 | err[] | out[70] | made[] | replaced[]
b2r | puu | close-err-all+n6 | --help | 2 | err[vertex: cannot write the usage: Too many open files (os error 24)] | out[0] | made[] | replaced[]
base | puu | close-err-all+n6 | check ok.vtx | 0 | err[] | out[0] | made[] | replaced[]
b2r | puu | close-err-all+n6 | check ok.vtx | 2 | err[vertex: ok.vtx: cannot read the source: Too many open files (os error 24)] | out[0] | made[] | replaced[]
base | puu | close-err-all+n4 | check ok.vtx | 2 | err[vertex: ok.vtx: cannot read the source: Too many open files (os error 24)] | out[0] | made[] | replaced[]
b2r | puu | close-err-all+n4 | check ok.vtx | 134 | err[] | out[0] | made[] | replaced[]
base | puu | n4 | check ok.vtx | 2 | err[vertex: ok.vtx: cannot read the source: Too many open files (os error 24)] | out[0] | made[] | replaced[]
b2r | puu | n4 | check ok.vtx | 2 | err[vertex: ok.vtx: cannot read the source: Too many open files (os error 24)] | out[0] | made[] | replaced[]
base | ppp | close-err-all+n8 | check ok.vtx | 0 | err[] | out[0] | made[] | replaced[]
b2r | ppp | close-err-all+n8 | check ok.vtx | 134 | err[] | out[0] | made[] | replaced[]
base | puu | close-err-3+n4 | check ok.vtx | 2 | err[vertex: ok.vtx: cannot read the source: Too many open files (os error 24)] | out[0] | made[] | replaced[]
b2r | puu | close-err-3+n4 | check ok.vtx | 134 | err[] | out[0] | made[] | replaced[]
base-rel | puu | close-err-all+n4 | check ok.vtx | 2 | err[vertex: ok.vtx: cannot read the source: Too many open files (os error 24)] | out[0] | made[] | replaced[]
b2r-rel | puu | close-err-all+n4 | check ok.vtx | 134 | err[] | out[0] | made[] | replaced[]
EOF
