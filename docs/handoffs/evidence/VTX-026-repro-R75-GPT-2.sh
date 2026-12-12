#!/bin/sh
# VTX-026, ChatGPT's R75-GPT-2 on 8b72d9b: a filter that kills close(N) for
# one N, and lets every other call through (VTX-026-close-filter.c). Where
# descriptor N is closed at the start, today's runtime puts /dev/null on it
# and never closes it; B2R's check opens /dev/null there and closes it, so
# the filter kills B2R (159, SIGSYS) where today's command runs. In the
# path states the check's /dev/null lands on 3 (its duplicates on 4 and 5)
# and is closed, where today's runtime keeps its own there: kill-3 (kill-4,
# kill-5) ends B2R. A filter that refuses the same close with EPERM changes
# nothing here, without an open-file limit (with one, see
# VTX-026-repro-R75d-1.sh). Installed before exec (pre-close-kill-N), the
# filter also sees the loader, which opens and closes its libraries on the
# lowest free descriptor: where that is N, today's command is killed too.
# This is the limitation W4 records ("What B2R's start adds"); it is not
# fixed.
#
# Revision: today's command is 63a9aa2, whose tools/cli is c3c769c's; B2R
# is 63a9aa2 with the six files of VTX-026-b2r-amendment.patch, W4's texts
# (lib.rs SHA-256 6728e335185db538...); 8b72d9b's tools/cli is the same.
# Debug builds, and release builds when VERTEX_BASE_RELEASE and
# VERTEX_B2R_RELEASE are set (measured: today's 52b4471a98edde82... and
# 8767d8d6c5f1a2bc..., B2R's fcff7836a91bb3ed... and 5e3840e9f9bcc6a0...).
# Needs: the launcher, CLOSE_FILTER and CLOSE_PREEXEC (see
# VTX-026-repro-lib.sh); /dev in place, no namespace. The filter installs
# itself only where the program's file name begins with "vertex", so the
# binaries must be named so. The expected lines are try-093's rows (E70,
# which gave try-093's first runs again with this source), copied before
# this script was first run.
. "$(dirname "$0")/VTX-026-repro-lib.sh"
need VERTEX_BASE VERTEX_B2R LAUNCH CLOSE_FILTER CLOSE_PREEXEC WORK
each ucu close-kill-1 --help
each cuu close-kill-0 build ok.vtx -o out
each ccc close-kill-2 check ok.vtx
each puu close-kill-3 --help
each ppp close-kill-5 --help
each ucu close-err-1 --help
each ccc pre-close-kill-1 --help
each cuu pre-close-kill-0 --help
if [ -n "${VERTEX_BASE_RELEASE:-}" ]; then
    need VERTEX_B2R_RELEASE
    RELEASE=1 each ucu close-kill-1 --help
    RELEASE=1 each puu close-kill-3 --help
fi
expect <<'EOF'
base | ucu | close-kill-1 | --help | 0 | err[] | out[0] | made[] | replaced[]
b2r | ucu | close-kill-1 | --help | 159 | err[] | out[0] | made[] | replaced[]
base | cuu | close-kill-0 | build ok.vtx -o out | 0 | err[] | out[0] | made[out ] | replaced[]
b2r | cuu | close-kill-0 | build ok.vtx -o out | 159 | err[] | out[0] | made[] | replaced[]
base | ccc | close-kill-2 | check ok.vtx | 0 | err[] | out[0] | made[] | replaced[]
b2r | ccc | close-kill-2 | check ok.vtx | 159 | err[] | out[0] | made[] | replaced[]
base | puu | close-kill-3 | --help | 0 | err[] | out[70] | made[] | replaced[]
b2r | puu | close-kill-3 | --help | 159 | err[] | out[0] | made[] | replaced[]
base | ppp | close-kill-5 | --help | 2 | err[] | out[0] | made[] | replaced[]
b2r | ppp | close-kill-5 | --help | 159 | err[] | out[0] | made[] | replaced[]
base | ucu | close-err-1 | --help | 0 | err[] | out[0] | made[] | replaced[]
b2r | ucu | close-err-1 | --help | 0 | err[] | out[0] | made[] | replaced[]
base | ccc | pre-close-kill-1 | --help | 0 | err[] | out[0] | made[] | replaced[]
b2r | ccc | pre-close-kill-1 | --help | 159 | err[] | out[0] | made[] | replaced[]
base | cuu | pre-close-kill-0 | --help | 159 | err[] | out[0] | made[] | replaced[]
b2r | cuu | pre-close-kill-0 | --help | 159 | err[] | out[0] | made[] | replaced[]
base-rel | ucu | close-kill-1 | --help | 0 | err[] | out[0] | made[] | replaced[]
b2r-rel | ucu | close-kill-1 | --help | 159 | err[] | out[0] | made[] | replaced[]
base-rel | puu | close-kill-3 | --help | 0 | err[] | out[70] | made[] | replaced[]
b2r-rel | puu | close-kill-3 | --help | 159 | err[] | out[0] | made[] | replaced[]
EOF
