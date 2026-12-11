#!/bin/sh
# VTX-026, the reviewer agent's F1 on dd4baca: a filter makes fcntl(F_GETFL)
# fail with EPERM where /dev/null cannot be opened. With all three
# descriptors usable, today's command runs; B2S, which read any failed
# fcntl as a closed descriptor, ended with 2 and wrote nothing. B2R asks
# poll first, which reports nothing invalid, and returns: today's results.
# The last case is B2R's cost: with descriptor 0 closed, B2R does not read
# the refused fcntl as "closed" (only EBADF is), so it leaves the start to
# the runtime, which aborts as today; B2S gave 2 there.
# fcntlerr, fcntlnosys and getflnosys give the same in the matrix.
#
# Revision: today's command is 63a9aa2, whose tools/cli is c3c769c's; B2R
# is 63a9aa2 with the six files of VTX-026-b2r-amendment.patch, W4's texts
# (lib.rs SHA-256
# 6728e335185db5383fe52f207e2417b932bf3d077a271825b31883ab11f98f34). Debug
# builds (see VTX-026-repro-lib.sh). Needs: an unprivileged user and mount
# namespace, so run it as `unshare -r -m sh VTX-026-repro-F1.sh`.
# The expected lines are the matrix's rows (environment `absent`, config
# `getflerr`), copied before this script was first run (B2R's from
# E66's rows).
. "$(dirname "$0")/VTX-026-repro-lib.sh"
need VERTEX_BASE VERTEX_B2R LAUNCH WORK
nodev
each uuu getflerr check ok.vtx
each uuu getflerr check bad.vtx
each uuu getflerr build ok.vtx -o out
each cuu getflerr check ok.vtx
expect <<'EOF'
base | uuu | getflerr | check ok.vtx | 0 | err[] | out[0] | made[] | replaced[]
b2s | uuu | getflerr | check ok.vtx | 2 | err[] | out[0] | made[] | replaced[]
b2r | uuu | getflerr | check ok.vtx | 0 | err[] | out[0] | made[] | replaced[]
base | uuu | getflerr | check bad.vtx | 1 | err[bad.vtx:2:14: error[invalid-token]: unexpected character `@`] | out[0] | made[] | replaced[]
b2s | uuu | getflerr | check bad.vtx | 2 | err[] | out[0] | made[] | replaced[]
b2r | uuu | getflerr | check bad.vtx | 1 | err[bad.vtx:2:14: error[invalid-token]: unexpected character `@`] | out[0] | made[] | replaced[]
base | uuu | getflerr | build ok.vtx -o out | 0 | err[] | out[0] | made[out ] | replaced[]
b2s | uuu | getflerr | build ok.vtx -o out | 2 | err[] | out[0] | made[] | replaced[]
b2r | uuu | getflerr | build ok.vtx -o out | 0 | err[] | out[0] | made[out ] | replaced[]
base | cuu | getflerr | check ok.vtx | 134 | err[] | out[0] | made[] | replaced[]
b2s | cuu | getflerr | check ok.vtx | 2 | err[] | out[0] | made[] | replaced[]
b2r | cuu | getflerr | check ok.vtx | 134 | err[] | out[0] | made[] | replaced[]
EOF
