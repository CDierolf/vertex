# VTX-026: the measurements behind ADR-0012 W4 (B2Q), summarised

This file summarises E62, the runs that measured B2Q against today's command and against B2S, the design of `dd4baca`, and B2P, B2Q with its steps 3 and 4 the other way round.
The rows themselves are not in the repository, and neither is the report of the runs:

| file, on the machine that ran them | SHA-256 | in the repository |
| --- | --- | --- |
| `try-090/RESULTS.md`, 879,222 bytes, the report of every run | `93ffc8f5ca7e03d72be3f7f770cabc8d5ece9e4490e6314e4ba64e5e0e487745` | no |
| `try-090/mx-out.tar.gz`, 2,025,298 bytes, the matrix rows (`mx/out/`, `mx/out-release/`) | `278c4681654ca5a6020ccc5b8bde8a610af1cf6509b80eea9cd32fb725deeb6b` | no |

A reviewer who has neither can rerun the cases that matter by the scripts beside this file (`VTX-026-repro-*.sh`), which take their expected lines from those rows.

## What was built and run

- **Today's command:** `c3c769c`, `cargo build --locked -p vertex-cli`, with `CARGO_PROFILE_DEV_DEBUG=0` for the debug build, and `--release`; rustc 1.100.1.
- **B2Q:** the same, with the six files of `VTX-026-b2q-amendment.patch` applied; its `tools/cli/xfsz/src/lib.rs` has SHA-256 `2772658e47c76e5902b58b4113d78d710f60320f2a5edebcd50d6fbcd2a4e528`, the text W4 puts forward.
- **B2S and B2P:** the same with their own `lib.rs`; B2S's is `dd4baca`'s text, `587dd16781140079ee985626ce2f4b14833ee0cb2ac376384f017767c2900f72`.
- **Binaries (SHA-256):** today's `52b4471a98edde82…` (debug) and `8767d8d6c5f1a2bc…` (release); B2Q's `3dbfdf6c7eeaa04b…` and `943cd4849444933a…`; B2S's `8c84d69564d9089e…` and `a25bce76547152949…`.
- **Host:** Linux 7.0.0-43 on x86-64, glibc 2.43, dash as `/bin/sh`; every run under `orchestration/capped`, the environments without a usable `/dev/null` in an unprivileged user and mount namespace (`unshare -r -m`) with an empty `tmpfs` on `/dev`.
- **The launcher:** `VTX-026-launch4.c`: `-c N` closes a descriptor, `-p N` opens `/` with `O_PATH` on it, `-n S:H` sets the open-file limit, `-s POLICY` installs a seccomp filter.

## The matrix

One row is one run of one command line: `environment | config | state | command | status | out | err | made | replaced`.

- **Command lines (20):** `check ok.vtx`, `check bad.vtx`, `check missing.vtx`, `build ok.vtx -o out`, `--help`, `-h`, `frob`, the empty command line, `check /dev/stdin`, `check /dev/stdout`, `check /dev/stderr`, `check l2`, `build ok.vtx -o l1`, `build ok.vtx -o l2`, `build bad.vtx -o l2`, `build missing.vtx -o l2`, `check /proc/self/fd/0<dir>/ok.vtx`, `build ok.vtx -o /proc/self/fd/1<dir>/x1`, `build ok.vtx -o l0` and `build /dev/stdin -o out`; `l0` to `l2` are links to `/proc/self/fd/0` to `/2`.
- **States (27):** each of descriptors 0, 1 and 2 usable (`u`), closed (`c`) or open only as a path (`p`).
- **Configs:** `free`; filters that refuse with an error: `fcntlerr`, `getflerr` (`EPERM`), `fcntlnosys`, `getflnosys` (`ENOSYS`), `pollinval` (`EINVAL`), `pollnomem` (`ENOMEM`), `pollerr` (`EPERM`), `pollnosys` (`ENOSYS`), `epollerr`, `sockerr`; filters that kill: `fcntlkill`, `getflkill` (only `fcntl(…, F_GETFL)`), `pollkill`, `epollkill`, `sockkill`; open-file limits `n1` to `n5`; `excl`, a preloaded `/dev/null` that admits one open at a time (`VTX-026-excl-null.c`).
- **Environments for `/dev/null`:** `dev` (the real `/dev`, as the plain user); and, under an empty `/dev`: `absent`, `dir`, `dangling` (a link to nothing), `nodevmount` (the device on a `nodev` mount), `mode000`, `ro` (mode 444), `fifo`, `prog` (a regular file holding a program) and `regular` (an empty regular file). Every environment has the 16 filters; `dev` and `absent` the five limits; `dev`, `fifo`, `prog` and `regular` `excl`.

### Where today's command does not abort: rows that differ from today's

"Status" counts rows whose status differs. "Whole row" counts rows that differ in status, standard output, standard error's text, files made or links replaced, with the program's own path set aside: at limits 1 to 3 the loader's message names the program's file (`…/vertex-base: error while loading shared libraries: …` against `…/vertex-b2q: …`), and those rows (560 debug, 400 release, for every variant) differ only there.

Debug builds:

| environment | configs | rows | today not 134 | B2S status | B2S whole row | B2P whole row | **B2Q whole row** |
| --- | --- | --- | --- | --- | --- | --- | --- |
| dev | 22 | 11,880 | 10,200 | 738 | 776 | 641 | **0** |
| absent | 21 | 11,340 | 1,880 | 89 | 149 | 0 | **0** |
| dir | 16 | 8,640 | 1,080 | 89 | 149 | 0 | **0** |
| dangling | 16 | 8,640 | 1,080 | 89 | 149 | 0 | **0** |
| nodevmount | 16 | 8,640 | 1,080 | 89 | 149 | 0 | **0** |
| mode000 | 16 | 8,640 | 1,080 | 89 | 149 | 0 | **0** |
| ro | 16 | 8,640 | 1,080 | 89 | 149 | 0 | **0** |
| fifo | 17 | 9,180 | 8,100 | 783 | 801 | 686 | **0** |
| prog | 17 | 9,180 | 8,100 | 762 | 859 | 641 | **0** |
| regular | 17 | 9,180 | 8,100 | 762 | 859 | 641 | **0** |
| all | | 93,960 | 41,780 | 3,579 | 4,189 | 2,609 | **0** |

Release builds, the 15 configs `free`, `epollerr`, `epollkill`, `fcntlerr`, `fcntlkill`, `fcntlnosys`, `getflerr`, `getflkill`, `getflnosys`, `n1`, `n3`, `n4`, `pollerr`, `pollinval`, `pollkill`:

| environment | rows | today not 134 | B2S status | B2S whole row | B2P whole row | **B2Q whole row** |
| --- | --- | --- | --- | --- | --- | --- |
| dev | 8,100 | 7,080 | 1,026 | 1,046 | 988 | **0** |
| absent | 8,100 | 1,420 | 94 | 140 | 0 | **0** |
| all | 16,200 | 8,500 | 1,120 | 1,186 | 988 | **0** |

By filter, where today's runs and B2S differs: `getflerr`, `fcntlerr`, `getflnosys`, `fcntlnosys` (F1: B2S exits 2 with all three usable where `/dev/null` cannot be opened); `getflkill`, `fcntlkill` (F2: B2S killed, 159); `pollinval`, `pollnomem`, `n1` (F4); `excl` (F5). B2P differs only under `fcntlkill` and `getflkill` where `/dev/null` opens (159).

### Where today's command aborts (134): what each binary gives

| build | environment | today 134 | B2Q: 0 / 1 / 2 / 134 / 159 | B2S: 0 / 1 / 2 / 134 / 159 |
| --- | --- | --- | --- | --- |
| debug | dev | 1,680 | 22 / 19 / 359 / 1,280 / 0 | 22 / 19 / 559 / 1,080 / 0 |
| debug | absent | 9,460 | 500 / 380 / 2,620 / 4,400 / 1,560 | 644 / 494 / 5,682 / 1,080 / 1,560 |
| debug | dir, dangling, nodevmount, mode000, ro (each) | 7,560 | 300 / 228 / 1,552 / 3,920 / 1,560 | 444 / 342 / 4,134 / 1,080 / 1,560 |
| debug | fifo, prog, regular (each) | 1,080 | 0 / 0 / 0 / 1,080 / 0 | 0 / 0 / 0 / 1,080 / 0 |
| debug | all | 52,180 | 2,022 / 1,539 / 10,739 / 28,520 / 9,360 | 2,886 / 2,223 / 26,911 / 10,800 / 9,360 |
| release | dev | 1,020 | 20 / 17 / 343 / 640 / 0 | 20 / 17 / 443 / 540 / 0 |
| release | absent | 6,680 | 200 / 152 / 1,588 / 3,180 / 1,560 | 276 / 213 / 4,091 / 540 / 1,560 |
| release | all | 7,700 | 220 / 169 / 1,931 / 3,820 / 1,560 | 296 / 230 / 4,534 / 1,080 / 1,560 |

Where today's aborts, by config, debug; "unusable" is the six environments where `/dev/null` cannot be opened, 520 rows each per config:

| config | where | today 134 | B2Q gives | B2S gives |
| --- | --- | --- | --- | --- |
| `free`, `sockerr`, `sockkill` | unusable | 3,120 each | 0 ×600, 1 ×456, 2 ×2,064 | the same |
| `epollerr` | unusable | 3,120 | 2 ×3,120 (the start's end) | the same |
| `epollkill`, `fcntlkill`, `getflkill` | unusable | 3,120 each | 159 ×3,120 | the same |
| `fcntlerr`, `getflerr`, `fcntlnosys`, `getflnosys` | unusable | 3,120 each | **134 ×3,120** (row E: the start returns) | filled |
| `pollinval`, `pollnomem` | unusable | 2,280 each | **134 ×2,280** (row B) | filled |
| `n1` | dev, absent | 100, 180 | **134** (row B) | filled |
| `n2` | dev, absent | 100, 300 | **134** (row B) | filled |
| `n3` | dev, absent | 240, 380 | 2 | 2 |
| `n4`, `n5` | dev, absent | 140 + 520, 20 + 520 | 0, 1 or 2 | the same |
| `pollerr`, `pollnosys` | every environment | 5,400 each | 134 (the runtime, whatever the descriptors) | 134 |
| `pollkill` | every environment | — | 159, as today's, in every row | the same |

The rows in bold are B2Q's cost against B2S: 17,720 debug rows where B2S filled and B2Q leaves today's abort (ADR-0012 W4, "Its cost").

### Recounting

`VTX-026-recount.py` is the coordinator's script, copied unchanged. Run for this revision under `orchestration/capped` as `python3 -I verify090.py try-090/mx/out try-090/mx/out-release` on the unpacked rows, `verify090.py` being the coordinator's file, byte-identical to this copy, it printed (E64):

```text
try-090/mx/out rows where base is not 134: {'b2s': 41780, 'b2p': 41780, 'b2q': 41780} | differ (whole row): {'b2s': 4749, 'b2p': 3169, 'b2q': 560} | differ in status: {'b2s': 3579, 'b2p': 2609} | missing: {'b2s-extra': 0, 'b2p-extra': 0, 'b2q-extra': 0} | base 134 rows: 52180 kept 134: {'b2s': 10800, 'b2p': 28520, 'b2q': 28520}
try-090/mx/out-release rows where base is not 134: {'b2s': 8500, 'b2p': 8500, 'b2q': 8500} | differ (whole row): {'b2s': 1586, 'b2p': 1388, 'b2q': 400} | differ in status: {'b2s': 1120, 'b2p': 988} | missing: {'b2s-extra': 0, 'b2p-extra': 0, 'b2q-extra': 0} | base 134 rows: 7700 kept 134: {'b2s': 1080, 'b2p': 3820, 'b2q': 3820}
```

It compares the rows as written, so its "whole row" counts include the 560 and 400 rows that differ only in the program's path; with that path set aside, they are 4,189, 2,609 and 0 (debug) and 1,186, 988 and 0 (release), as the tables above give, and as `RESULTS.md` §0 gives them. A variant missing from its "differ in status" dictionary differs in no row. The per-environment tables were counted for this revision from the same rows, by a script kept outside the repository.

## The other runs of E62

| run | rows where today's does not abort | B2Q differs | B2S differs |
| --- | --- | --- | --- |
| E1's 50 command lines × 5 states, `/dev` in place | 250 | 0 | 0 |
| E25, six environments | 273 | 0 | 0 |
| secure-execution mode, a file capability in a nested namespace | 21 | 0 | 0 |
| end cases, part 1 (`-c 0 -p 1 -n 1:1`, standard error a broken pipe, a reader, a file at limit 0, a file) | 12 | 0 | 6 (its own line; status 2 in all) |
| traced starts (`strace -f`), release and debug | 2 × 35 | 0 | 2 × 5 |

- **Traces** (63 cases, 33 with `/dev` in place, 30 without): with all three usable B2Q adds one `poll`, the runtime's own call; with a descriptor closed or open only as a path and `/dev/null` present, `poll`, `openat("/dev/null", O_RDWR|O_CLOEXEC)`, `dup` and `close`; it calls `fcntl(F_GETFL)` only after its `openat` failed. Where it fills, `[0, 1, 2]` are open at `main` and nothing above 2. Where it ends, the descriptor it could not fill is left closed (`absent: -c 2 -s epollerr` ends with `[0, 1]`), and the line is written in eight `write` calls.
- **End cases, part 2** (`/dev` empty; `-c 0 -p 1 -s epollerr` and `-c 0 -s epollerr`): today's 134 ×12 each, B2Q 2 ×12 each, never 141 or 153; with standard error usable, the start's line, 164 bytes.
- **Costs:** in `lib.rs`, 8 `unsafe` (today's 2, B2S's 6), 1 `unsafe_code`, 1 `link_section`, 6 foreign declarations (today's 1, B2S's 3), 329 lines (today's 22, B2S's 217); imports 83 debug and 82 release (today's 81 and 80), adding `epoll_create1` and `exit`; `.init_array` from 0x10 to 0x18 bytes.
- **Timing:** 1,000 release runs of `check ok.vtx` with all three usable, two rounds: medians 975 and 988 µs today, 974 and 989 µs B2Q. A start that checks `/dev/null` or fills was not timed.
- **The amended tests:** with the six files applied to `c3c769c`, every check of `orchestration/checks.sh` passed, and the test of the sources refused today's pinned text with item 1 and with item 2, "`unsafe`, 8 time(s) here, 2 allowed", at lines 179, 197, 215, 230, 263, 296, 312 and 320 (E62; not rerun for this revision).

## ChatGPT's criterion 3: which cases were measured on B2Q

| case | measured on B2Q | where |
| --- | --- | --- |
| descriptor exhaustion | yes: open-file limits 1 to 5 (debug), 1, 3 and 4 (release); the system-wide table (`ENFILE`) not run | the matrix; `VTX-026-repro-F4.sh`, `-issue79.sh` |
| `/dev/null` missing or replaced | yes: nine environments (debug), `absent` (release) | the matrix |
| `/dev/null` that admits one open at a time | yes, as a preload model | `excl`; `VTX-026-repro-F5.sh` |
| descriptors a preloaded library provides | no: only on try-082's B2, the design before B2S (ADR-0012 E43, E59 §4.7) | — |
| source paths that alias a descriptor | yes: `/dev/stdin`, `/dev/stdout`, `/dev/stderr`, `l2`, `/proc/self/fd/0/…` | the matrix |
| protected output targets | yes: `-o l0`, `l1`, `l2`, `/proc/self/fd/1/…`; links replaced are a column of every row | the matrix |
| root and the system's `/dev/stdout` | no: only on try-082's B2 (E44, E59 §4.7); no root case was run for this revision | — |
| descriptor placement | yes: descriptors open at `main` and at the end, in every traced start | traces |

## Not run

`ENFILE`; `EINTR` from `poll`; a `/dev/null` that changes between the start's check and the runtime's opens; a filter that compares `openat`'s flags; a preloaded library that starts a thread; another kernel or C library; a statically linked build; `LD_AUDIT`; CI's namespaces; release builds outside `dev` and `absent`. std's source was not read: the model of the runtime rests on traces of rustc 1.100.1.
