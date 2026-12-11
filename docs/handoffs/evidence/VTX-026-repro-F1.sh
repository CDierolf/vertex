#!/bin/sh
# VTX-026, the reviewer agent's F1 on dd4baca: a filter makes fcntl(F_GETFL)
# fail with EPERM where /dev/null cannot be opened. With all three
# descriptors usable, today's command runs; B2S, which read any failed
# fcntl as a closed descriptor, ended with 2 and wrote nothing. B2Q asks
# poll first, which reports nothing invalid, and returns: today's results.
# The last case is B2Q's cost: with descriptor 0 closed, B2Q does not read
# the refused fcntl as "closed" (only EBADF is), so it leaves the start to
# the runtime, which aborts as today; B2S gave 2 there.
# fcntlerr, fcntlnosys and getflnosys give the same in the matrix.
#
# Revision: today's command is c3c769c; B2Q is c3c769c with
# tools/cli/xfsz/src/lib.rs replaced by ADR-0012 W4's text (SHA-256
# 2772658e47c76e5902b58b4113d78d710f60320f2a5edebcd50d6fbcd2a4e528). Debug
# builds (see VTX-026-repro-lib.sh). Needs: an unprivileged user and mount
# namespace, so run it as `unshare -r -m sh VTX-026-repro-F1.sh`.
# The expected lines are the matrix's rows (environment `absent`, config
# `getflerr`), copied before this script was first run.
. "$(dirname "$0")/VTX-026-repro-lib.sh"
need VERTEX_BASE VERTEX_B2Q LAUNCH WORK
nodev
each uuu getflerr check ok.vtx
each uuu getflerr check bad.vtx
each uuu getflerr build ok.vtx -o out
each cuu getflerr check ok.vtx
expect <<'EOF'
base | uuu | getflerr | check ok.vtx | 0 | err[] | out[0] | made[] | replaced[]
b2s | uuu | getflerr | check ok.vtx | 2 | err[] | out[0] | made[] | replaced[]
b2q | uuu | getflerr | check ok.vtx | 0 | err[] | out[0] | made[] | replaced[]
base | uuu | getflerr | check bad.vtx | 1 | err[bad.vtx:2:14: error[invalid-token]: unexpected character `@`] | out[0] | made[] | replaced[]
b2s | uuu | getflerr | check bad.vtx | 2 | err[] | out[0] | made[] | replaced[]
b2q | uuu | getflerr | check bad.vtx | 1 | err[bad.vtx:2:14: error[invalid-token]: unexpected character `@`] | out[0] | made[] | replaced[]
base | uuu | getflerr | build ok.vtx -o out | 0 | err[] | out[0] | made[out ] | replaced[]
b2s | uuu | getflerr | build ok.vtx -o out | 2 | err[] | out[0] | made[] | replaced[]
b2q | uuu | getflerr | build ok.vtx -o out | 0 | err[] | out[0] | made[out ] | replaced[]
base | cuu | getflerr | check ok.vtx | 134 | err[] | out[0] | made[] | replaced[]
b2s | cuu | getflerr | check ok.vtx | 2 | err[] | out[0] | made[] | replaced[]
b2q | cuu | getflerr | check ok.vtx | 134 | err[] | out[0] | made[] | replaced[]
EOF
