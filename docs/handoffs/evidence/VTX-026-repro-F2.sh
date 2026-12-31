#!/bin/sh
# VTX-026, the reviewer agent's F2 on dd4baca: a filter that kills the
# process for fcntl(F_GETFL), or for any fcntl, with /dev in place. Today's
# command runs; B2S, which called fcntl on every start, was killed by
# SIGSYS (159). B2R makes no fcntl call where today's start succeeds: with
# nothing invalid it makes one poll, and with a descriptor closed it opens
# /dev/null as the runtime does, which succeeds, closes what it opened, and
# returns. Under the filter that kills every fcntl, today's release build
# is itself killed on --help (its F_DUPFD_CLOEXEC), and so is B2R's: the
# same 159.
#
# Revision: today's command is 63a9aa2, whose tools/cli is c3c769c's; B2R
# is 63a9aa2 with the six files of VTX-026-b2r-amendment.patch, W4's texts
# (lib.rs SHA-256
# 6728e335185db5383fe52f207e2417b932bf3d077a271825b31883ab11f98f34). Debug
# builds, and release builds when VERTEX_BASE_RELEASE and
# VERTEX_B2R_RELEASE are set (`cargo build --locked --release -p
# vertex-cli`; measured: today's 8767d8d6c5f1a2bc..., B2R's
# 5e3840e9f9bcc6a0...; B2S's, a25bce76547152949..., when
# VERTEX_B2S_RELEASE is set too). Needs: nothing but the
# launcher; no namespace. The expected lines are the matrix's rows
# (environment `dev`, configs `getflkill`, and `fcntlkill` in release),
# copied before this script was first run (B2R's from E66's rows).
. "$(dirname "$0")/VTX-026-repro-lib.sh"
need VERTEX_BASE VERTEX_B2R LAUNCH WORK
each uuu getflkill check ok.vtx
each uuu getflkill --help
each cuu getflkill check /dev/stdin
if [ -n "${VERTEX_BASE_RELEASE:-}" ]; then
    need VERTEX_B2R_RELEASE
    RELEASE=1 each uuu fcntlkill check ok.vtx
    RELEASE=1 each uuu fcntlkill --help
fi
expect <<'EOF'
base | uuu | getflkill | check ok.vtx | 0 | err[] | out[0] | made[] | replaced[]
b2s | uuu | getflkill | check ok.vtx | 159 | err[] | out[0] | made[] | replaced[]
b2r | uuu | getflkill | check ok.vtx | 0 | err[] | out[0] | made[] | replaced[]
base | uuu | getflkill | --help | 0 | err[] | out[70] | made[] | replaced[]
b2s | uuu | getflkill | --help | 159 | err[] | out[0] | made[] | replaced[]
b2r | uuu | getflkill | --help | 0 | err[] | out[70] | made[] | replaced[]
base | cuu | getflkill | check /dev/stdin | 1 | err[/dev/stdin:1:1: error[missing-main]: no main function] | out[0] | made[] | replaced[]
b2s | cuu | getflkill | check /dev/stdin | 159 | err[] | out[0] | made[] | replaced[]
b2r | cuu | getflkill | check /dev/stdin | 1 | err[/dev/stdin:1:1: error[missing-main]: no main function] | out[0] | made[] | replaced[]
base-rel | uuu | fcntlkill | check ok.vtx | 0 | err[] | out[0] | made[] | replaced[]
b2s-rel | uuu | fcntlkill | check ok.vtx | 159 | err[] | out[0] | made[] | replaced[]
b2r-rel | uuu | fcntlkill | check ok.vtx | 0 | err[] | out[0] | made[] | replaced[]
base-rel | uuu | fcntlkill | --help | 159 | err[] | out[0] | made[] | replaced[]
b2s-rel | uuu | fcntlkill | --help | 159 | err[] | out[0] | made[] | replaced[]
b2r-rel | uuu | fcntlkill | --help | 159 | err[] | out[0] | made[] | replaced[]
EOF
