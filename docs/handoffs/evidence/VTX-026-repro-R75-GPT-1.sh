#!/bin/sh
# VTX-026, ChatGPT's R75-GPT-1 on 63a9aa2: a filter installed after the
# loader, by a preloaded library's constructor (VTX-026-cloexec-filter.c),
# refuses (cloexecerr, EPERM) or kills (cloexeckill) every open and openat
# whose flags hold O_CLOEXEC, with /dev in place. The runtime opens
# /dev/null with O_RDWR alone, so its opens pass. B2Q checked /dev/null
# with O_RDWR|O_CLOEXEC: its check was refused, it read descriptor 1 as
# closed and put its placeholder there, and --help gave 2 where today's
# command gives 0, or another message where both give 2. B2R checks by the
# runtime's own call, open64 with O_RDWR, and gives today's results. Under
# cloexeckill every binary is killed (159) on every start, at the runtime's
# own open of /proc/self/maps, which holds O_CLOEXEC; and the command's own
# open of a source holds it too, so check ok.vtx gives 2 under cloexecerr.
#
# Revision: today's command is 63a9aa2, whose tools/cli is c3c769c's; B2R
# is 63a9aa2 with the six files of VTX-026-b2r-amendment.patch (lib.rs
# SHA-256 6728e335185db538...); B2Q, optional, is 63a9aa2 with that head's
# W4 text (lib.rs 2772658e47c76e59...). Debug builds, and release builds
# when VERTEX_BASE_RELEASE and VERTEX_B2R_RELEASE are set (measured:
# today's 8767d8d6c5f1a2bc..., B2R's 5e3840e9f9bcc6a0..., B2Q's
# 943cd4849444933a...). Needs: the launcher and the two preloads
# (CLOEXEC_ERR, CLOEXEC_KILL); no namespace. The filter installs itself
# only where the program's file name begins with "vertex", so the binaries
# must be named so. The expected lines are the matrix's rows (environment
# `dev`, configs `cloexecerr` and `cloexeckill`; B2Q's from E65's rows),
# copied before this script was first run.
. "$(dirname "$0")/VTX-026-repro-lib.sh"
need VERTEX_BASE VERTEX_B2R LAUNCH CLOEXEC_ERR CLOEXEC_KILL WORK
each ucu cloexecerr --help
each ccc cloexecerr --help
each upu cloexecerr --help
each ucu cloexecerr check ok.vtx
each ucu cloexeckill --help
if [ -n "${VERTEX_BASE_RELEASE:-}" ]; then
    need VERTEX_B2R_RELEASE
    RELEASE=1 each ucu cloexecerr --help
fi
expect <<'EOF'
base | ucu | cloexecerr | --help | 0 | err[] | out[0] | made[] | replaced[]
b2q | ucu | cloexecerr | --help | 2 | err[vertex: cannot write the usage: Invalid argument (os error 22)] | out[0] | made[] | replaced[]
b2r | ucu | cloexecerr | --help | 0 | err[] | out[0] | made[] | replaced[]
base | ccc | cloexecerr | --help | 0 | err[] | out[0] | made[] | replaced[]
b2q | ccc | cloexecerr | --help | 2 | err[] | out[0] | made[] | replaced[]
b2r | ccc | cloexecerr | --help | 0 | err[] | out[0] | made[] | replaced[]
base | upu | cloexecerr | --help | 2 | err[vertex: cannot write the usage: Bad file descriptor (os error 9)] | out[0] | made[] | replaced[]
b2q | upu | cloexecerr | --help | 2 | err[vertex: cannot write the usage: Invalid argument (os error 22)] | out[0] | made[] | replaced[]
b2r | upu | cloexecerr | --help | 2 | err[vertex: cannot write the usage: Bad file descriptor (os error 9)] | out[0] | made[] | replaced[]
base | ucu | cloexecerr | check ok.vtx | 2 | err[vertex: ok.vtx: cannot read the source: Operation not permitted (os error 1)] | out[0] | made[] | replaced[]
b2q | ucu | cloexecerr | check ok.vtx | 2 | err[vertex: ok.vtx: cannot read the source: Operation not permitted (os error 1)] | out[0] | made[] | replaced[]
b2r | ucu | cloexecerr | check ok.vtx | 2 | err[vertex: ok.vtx: cannot read the source: Operation not permitted (os error 1)] | out[0] | made[] | replaced[]
base | ucu | cloexeckill | --help | 159 | err[] | out[0] | made[] | replaced[]
b2q | ucu | cloexeckill | --help | 159 | err[] | out[0] | made[] | replaced[]
b2r | ucu | cloexeckill | --help | 159 | err[] | out[0] | made[] | replaced[]
base-rel | ucu | cloexecerr | --help | 0 | err[] | out[0] | made[] | replaced[]
b2q-rel | ucu | cloexecerr | --help | 2 | err[vertex: cannot write the usage: Invalid argument (os error 22)] | out[0] | made[] | replaced[]
b2r-rel | ucu | cloexecerr | --help | 0 | err[] | out[0] | made[] | replaced[]
EOF
