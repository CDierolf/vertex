#!/bin/sh
# VTX-026, the reviewer agent's F5 on dd4baca: the runtime opens /dev/null
# once and duplicates that descriptor for the others (a fresh open where a
# duplicate fails); B2S checked /dev/null by opening it once for each
# descriptor. Where /dev/null admits one open at a time (modelled by a
# preloaded library, VTX-026-excl-null.c), B2S's check failed where the
# runtime's opens succeed, and it put its placeholder where today's command
# has /dev/null. B2Q checks with the runtime's sequence and gives today's
# results. The real trigger, a full system-wide file table (ENFILE), was
# not run.
#
# Revision: today's command is c3c769c; B2Q is c3c769c with
# tools/cli/xfsz/src/lib.rs replaced by ADR-0012 W4's text (SHA-256
# 2772658e47c76e5902b58b4113d78d710f60320f2a5edebcd50d6fbcd2a4e528). Debug
# builds (see VTX-026-repro-lib.sh). Needs: the launcher and the preload
# (EXCL); no namespace. The expected lines are the matrix's rows
# (environment `dev`, config `excl`), copied before this script was first
# run.
. "$(dirname "$0")/VTX-026-repro-lib.sh"
need VERTEX_BASE VERTEX_B2Q LAUNCH EXCL WORK
each ccu excl --help
each ccu excl check /dev/stdin
expect <<'EOF'
base | ccu | excl | --help | 0 | err[] | out[0] | made[] | replaced[]
b2s | ccu | excl | --help | 2 | err[vertex: cannot write the usage: Invalid argument (os error 22)] | out[0] | made[] | replaced[]
b2q | ccu | excl | --help | 0 | err[] | out[0] | made[] | replaced[]
base | ccu | excl | check /dev/stdin | 1 | err[/dev/stdin:1:1: error[missing-main]: no main function] | out[0] | made[] | replaced[]
b2s | ccu | excl | check /dev/stdin | 2 | err[vertex: /dev/stdin: cannot read the source: Permission denied (os error 13)] | out[0] | made[] | replaced[]
b2q | ccu | excl | check /dev/stdin | 1 | err[/dev/stdin:1:1: error[missing-main]: no main function] | out[0] | made[] | replaced[]
EOF
