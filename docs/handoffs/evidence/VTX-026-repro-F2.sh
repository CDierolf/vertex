#!/bin/sh
# VTX-026, the reviewer agent's F2 on dd4baca: a filter that kills the
# process for fcntl(F_GETFL), or for any fcntl, with /dev in place. Today's
# command runs; B2S, which called fcntl on every start, was killed by
# SIGSYS (159). B2Q makes no fcntl call where today's start succeeds: with
# nothing invalid it makes one poll, and with a descriptor closed it checks
# /dev/null, which opens, and returns. Under the filter that kills every
# fcntl, today's release build is itself killed on --help (its
# F_DUPFD_CLOEXEC), and so is B2Q's: the same 159.
#
# Revision: today's command is c3c769c; B2Q is c3c769c with
# tools/cli/xfsz/src/lib.rs replaced by ADR-0012 W4's text (SHA-256
# 2772658e47c76e5902b58b4113d78d710f60320f2a5edebcd50d6fbcd2a4e528). Debug
# builds, and release builds when VERTEX_BASE_RELEASE and
# VERTEX_B2Q_RELEASE are set (`cargo build --locked --release -p
# vertex-cli`; measured: today's 8767d8d6c5f1a2bc..., B2Q's
# 943cd4849444933a..., B2S's a25bce76547152949...). Needs: nothing but the
# launcher; no namespace. The expected lines are the matrix's rows
# (environment `dev`, configs `getflkill`, and `fcntlkill` in release),
# copied before this script was first run.
. "$(dirname "$0")/VTX-026-repro-lib.sh"
need VERTEX_BASE VERTEX_B2Q LAUNCH WORK
each uuu getflkill check ok.vtx
each uuu getflkill --help
each cuu getflkill check /dev/stdin
if [ -n "${VERTEX_BASE_RELEASE:-}" ]; then
    need VERTEX_B2Q_RELEASE
    RELEASE=1 each uuu fcntlkill check ok.vtx
    RELEASE=1 each uuu fcntlkill --help
fi
expect <<'EOF'
base | uuu | getflkill | check ok.vtx | 0 | err[] | out[0] | made[] | replaced[]
b2s | uuu | getflkill | check ok.vtx | 159 | err[] | out[0] | made[] | replaced[]
b2q | uuu | getflkill | check ok.vtx | 0 | err[] | out[0] | made[] | replaced[]
base | uuu | getflkill | --help | 0 | err[] | out[70] | made[] | replaced[]
b2s | uuu | getflkill | --help | 159 | err[] | out[0] | made[] | replaced[]
b2q | uuu | getflkill | --help | 0 | err[] | out[70] | made[] | replaced[]
base | cuu | getflkill | check /dev/stdin | 1 | err[/dev/stdin:1:1: error[missing-main]: no main function] | out[0] | made[] | replaced[]
b2s | cuu | getflkill | check /dev/stdin | 159 | err[] | out[0] | made[] | replaced[]
b2q | cuu | getflkill | check /dev/stdin | 1 | err[/dev/stdin:1:1: error[missing-main]: no main function] | out[0] | made[] | replaced[]
base-rel | uuu | fcntlkill | check ok.vtx | 0 | err[] | out[0] | made[] | replaced[]
b2s-rel | uuu | fcntlkill | check ok.vtx | 159 | err[] | out[0] | made[] | replaced[]
b2q-rel | uuu | fcntlkill | check ok.vtx | 0 | err[] | out[0] | made[] | replaced[]
base-rel | uuu | fcntlkill | --help | 159 | err[] | out[0] | made[] | replaced[]
b2s-rel | uuu | fcntlkill | --help | 159 | err[] | out[0] | made[] | replaced[]
b2q-rel | uuu | fcntlkill | --help | 159 | err[] | out[0] | made[] | replaced[]
EOF
