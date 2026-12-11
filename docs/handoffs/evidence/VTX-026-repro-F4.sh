#!/bin/sh
# VTX-026, the reviewer agent's F4 on dd4baca: where poll fails, today's
# runtime takes its own fallback, and B2S did not. At an open-file limit
# of one (state cpu, /dev in place) poll of three entries fails, and B2S
# wrote its own line where today's command writes the compiler's (status
# 2 in both). Where a filter makes poll fail with EINVAL and /dev/null
# cannot be opened, today's fallback keeps "/" opened O_PATH on
# descriptor 0, so a path through /proc/self/fd/0/ reaches the source,
# and B2S put its placeholder there instead. B2Q returns when its poll
# fails and so gives today's results. The last case is the cost of that:
# with descriptor 0 closed, the runtime aborts, as today; B2S gave 0.
#
# Revision: today's command is 63a9aa2, whose tools/cli is c3c769c's; B2R
# is 63a9aa2 with the six files of VTX-026-b2r-amendment.patch, W4's texts
# (lib.rs SHA-256
# 6728e335185db5383fe52f207e2417b932bf3d077a271825b31883ab11f98f34). Debug
# builds (see VTX-026-repro-lib.sh). Needs: an unprivileged user and mount
# namespace, so run it as `unshare -r -m sh VTX-026-repro-F4.sh`; the
# first two cases run before /dev is replaced. The expected lines are the
# matrix's rows (environment `dev`, config `n1`; environment `absent`,
# config `pollinval`), copied before this script was first run (B2R's
# from E66's rows).
. "$(dirname "$0")/VTX-026-repro-lib.sh"
need VERTEX_BASE VERTEX_B2R LAUNCH WORK
each cpu n1 check ok.vtx
each cpu n1 --help
nodev
each puu pollinval check /proc/self/fd/0@D/ok.vtx
each puu pollinval check /dev/stdin
each cuu pollinval check ok.vtx
expect <<'EOF'
base | cpu | n1 | check ok.vtx | 2 | err[vertex: ok.vtx: cannot read the source: Too many open files (os error 24)] | out[0] | made[] | replaced[]
b2s | cpu | n1 | check ok.vtx | 2 | err[vertex: cannot start: descriptor 1 is closed or open only as a path, and neither /dev/null nor a placeholder can be put on it: Too many open files (os error 24)] | out[0] | made[] | replaced[]
b2r | cpu | n1 | check ok.vtx | 2 | err[vertex: ok.vtx: cannot read the source: Too many open files (os error 24)] | out[0] | made[] | replaced[]
base | cpu | n1 | --help | 2 | err[vertex: cannot write the usage: Invalid argument (os error 22)] | out[0] | made[] | replaced[]
b2s | cpu | n1 | --help | 2 | err[vertex: cannot start: descriptor 1 is closed or open only as a path, and neither /dev/null nor a placeholder can be put on it: Too many open files (os error 24)] | out[0] | made[] | replaced[]
b2r | cpu | n1 | --help | 2 | err[vertex: cannot write the usage: Invalid argument (os error 22)] | out[0] | made[] | replaced[]
base | puu | pollinval | check /proc/self/fd/0@D/ok.vtx | 0 | err[] | out[0] | made[] | replaced[]
b2s | puu | pollinval | check /proc/self/fd/0@D/ok.vtx | 2 | err[vertex: /proc/self/fd/0@D/ok.vtx: cannot read the source: Not a directory (os error 20)] | out[0] | made[] | replaced[]
b2r | puu | pollinval | check /proc/self/fd/0@D/ok.vtx | 0 | err[] | out[0] | made[] | replaced[]
base | puu | pollinval | check /dev/stdin | 2 | err[vertex: /dev/stdin: cannot read the source: Is a directory (os error 21)] | out[0] | made[] | replaced[]
b2s | puu | pollinval | check /dev/stdin | 2 | err[vertex: /dev/stdin: cannot read the source: Permission denied (os error 13)] | out[0] | made[] | replaced[]
b2r | puu | pollinval | check /dev/stdin | 2 | err[vertex: /dev/stdin: cannot read the source: Is a directory (os error 21)] | out[0] | made[] | replaced[]
base | cuu | pollinval | check ok.vtx | 134 | err[] | out[0] | made[] | replaced[]
b2s | cuu | pollinval | check ok.vtx | 0 | err[] | out[0] | made[] | replaced[]
b2r | cuu | pollinval | check ok.vtx | 134 | err[] | out[0] | made[] | replaced[]
EOF
