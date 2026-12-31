# VTX-026: the measurements behind ADR-0012 W4 (B2R), summarised

> **Note, 2026-12-22.** Since ADR-0016's V1 was accepted in pull request #116, merged as `8c2579c` on 2026-12-22, 90 of the 128 rows that "Which rows depart from C13" below counts, E70's, at a limit on open files, no longer depart from C13, and issue #102, which "Issue #102, open" below leaves open, is answered (ADR-0016, "Issue #98's departures, row by row" and "How V1 reads every row"). The rest of this file is the evidence as it was stored, its counts and text unchanged; ADR-0012 gives the current count ("What B2R's start adds", "Which rows depart from accepted text").

This file summarises E66, the runs that measured B2R against today's command, E65, which reproduced ChatGPT's R75-GPT-1 on B2Q, the design of `63a9aa2`, and E69 to E72, the filters on `close` of ChatGPT's R75-GPT-2 and the reviewer agent's R75d-1 on `8b72d9b`, the known limitation of issue #98 and the departure from C13 that v0.1 carries by the owner's decision. B2R is B2Q with step 3's open of `/dev/null` made by the runtime's own call, `open64("/dev/null", O_RDWR)`, in place of `OpenOptions`, which added `O_CLOEXEC`. E62 measured B2Q, B2S (the design of `dd4baca`) and B2P against today's command; its figures that this revision keeps are at the end.
The rows themselves are not in the repository, and neither is the report of the runs. They are on the owner's machine: in the scratch directory that ran them, and, copied by the coordinator with the measured binaries and a `SHA256SUMS`, in the folder `vertex-evidence/VTX-026/` beside the repository ("the folder" below). Each digest was checked for this revision (`sha256sum -c` of the folder's list, 21 of 21, and of each copy named):

| file | SHA-256 | where |
| --- | --- | --- |
| `try-092/RESULTS.md`, 11,066 bytes, the report of E65 to E68 | `306b113cbfbe242548771807446b883de1640a645c167ecb9d172d1879c0f1e2` | scratch; the folder |
| `try-092/mx-out.tar.gz`, 1,124,192 bytes, E66's matrix rows (`mx/out/`, `mx/out-release/`) | `2999b6963109c65efee4d6d2716cc388ab6964f33491ba83ee9766e3e8a573cf` | scratch; the folder |
| `try-090/RESULTS.md`, 879,222 bytes, the report of E62 | `93ffc8f5ca7e03d72be3f7f770cabc8d5ece9e4490e6314e4ba64e5e0e487745` | scratch; the folder |
| `mx-out.tar.gz`, 2,025,298 bytes, E62's matrix rows and the matrix's 11 scripts, made by the coordinator from `try-090/` | `278c4681654ca5a6020ccc5b8bde8a610af1cf6509b80eea9cd32fb725deeb6b` | not in the folder: in the folder `vertex-scratch-evidence/try-090/` beside the repository, where it was written; `tar -d` against `try-090/` exits 0 |
| `try-090/mx-out-rearchived-2026-12-11.tar.gz`, 2,015,153 bytes, E62's rows alone, archived again by the coordinator | `e722bf4d99041d03831c4ecb5fda00aeb024c139f70bc933eddbb0bb9bc5550e` | the folder; the same 101 row files as the archive above, and `tar -d` against `try-090/` exits 0 |
| `try-093/rows-e69-e70.tar.gz`, 323,033 bytes, E69's and E70's rows, traces and counts | `2dbef2577cf742a55c17fb503abfbc2007a8e3f6bac5c6efcd5d4d0b184447d6` | scratch; the folder; the residue list is in the repository, `VTX-026-start-residue.txt` |
| `try-093/e72-k.txt`, 6,828 bytes, E72's rows | `2840924ac66de50bb6dec441ea4bc68327aa3db111232ae927ac34f3c22e7ce3` | scratch |
| the binaries measured, today's command, B2S, B2P, B2Q and B2R, debug and release | as the folder's `SHA256SUMS` gives, and as below | the folder |

A reviewer who has none of them can rerun the cases that matter by the scripts beside this file (`VTX-026-repro-*.sh`), which take their expected lines from those rows.

## What the runs compare

No run compared either stream whole. Each kept, per run:

- **The matrices** (E62, E66; `mx/rv-case.sh`): the status; the first 40 bytes of standard output as `od -An -c` prints them, spaces squeezed, cut to 60 characters, so 20 to 30 bytes; the first 300 bytes of standard error with each newline as `|`, cut to 220 characters; the names of the files left in the case's directory; the links `l0` to `l2` replaced by files; and `/dev/null`'s first 60 bytes where it is a file. The analysis sets aside the program's path, the case's directory and `/proc/<pid>/`.
- **E1** (`e1/e1-case.sh`): the status; all of standard output as `od -An -c` prints it, cut to 120 characters; standard error with newlines as `|`, cut to 200; the files made or replaced.
- **E25** (`m/case.sh`): as the matrices, but standard error cut to 170 characters and nothing of `/dev/null`.
- **Secure-execution mode** (`sec/secure.sh`): the status; standard output's size in bytes; the two links; standard error's first 150 bytes.
- **End cases** (`end/end.py`): the status; up to 400 bytes of standard error, their count and first 200 characters; nothing of standard output.
- **Traces** (`tr/start.sh`): the status; standard error's first 240 bytes; the calls before `main` and the descriptors open at `main` and at the end; nothing of standard output.
- **E69, E70, E72** (`e70.py`, `e72.py`) and the scripts beside this file (`VTX-026-repro-lib.sh`): the status; standard output's size in bytes; standard error's first line; the files made (and, in the scripts, the links replaced).

So "the same" in this file means the same in those fields. Two outputs that differ only past those prefixes, or by a substitution of the same length in standard output where only its size is kept, would count as the same. A comparison of both streams byte for byte, with each normalisation named and justified, and tests showing the harness reports a same-length substitution in standard output and a changed later line of standard error, is owed before the implementing step is accepted (ADR-0012 W4, "The evidence the implementing step must bring"; R75-GPT-5).

## What was built and run

- **Today's command:** `63a9aa2`, whose `tools/cli` is `c3c769c`'s, `cargo build --locked -p vertex-cli`, with `CARGO_PROFILE_DEV_DEBUG=0` for the debug build, and `--release`; rustc 1.100.1. The binaries are byte for byte E62's: `52b4471a98edde82…` (debug), `8767d8d6c5f1a2bc…` (release).
- **B2R:** the same, with the six files of `VTX-026-b2r-amendment.patch` applied; its `tools/cli/xfsz/src/lib.rs` has SHA-256 `6728e335185db5383fe52f207e2417b932bf3d077a271825b31883ab11f98f34`, the text W4 puts forward. Binaries `fcff7836a91bb3ed…` (debug) and `5e3840e9f9bcc6a0…` (release).
- **B2Q, for E65 and the comparisons:** E62's binaries, `3dbfdf6c7eeaa04b…` and `943cd4849444933a…`, built from `c3c769c` with `63a9aa2`'s text (`2772658e…`).
- **Host:** Linux 7.0.0-43 on x86-64, glibc 2.43, dash as `/bin/sh`; every run under `orchestration/capped`, the environments without a usable `/dev/null` in an unprivileged user and mount namespace (`unshare -r -m`) with an empty `tmpfs` on `/dev`.
- **The launcher:** `VTX-026-launch4.c`: `-c N` closes a descriptor, `-p N` opens `/` with `O_PATH` on it, `-n S:H` sets the open-file limit, `-s POLICY` installs a seccomp filter. **The filter on `O_CLOEXEC`:** `VTX-026-cloexec-filter.c`, preloaded; its constructor installs, only in a program whose file name begins with `vertex`, a filter that refuses with `EPERM` (`cloexecerr`) or kills (`cloexeckill`, built with `-DKILL`) every `open` and `openat` whose flags hold `O_CLOEXEC`. It acts after the loader, whose own opens hold that flag.

## E65: R75-GPT-1 reproduced

Traced, `-c 1 --help` with `/dev` in place: today's runtime opens `/dev/null` as `openat(AT_FDCWD, "/dev/null", O_RDWR)`, raw flags `0x2`, mode 0; B2Q's check opened it with `O_RDWR|O_CLOEXEC`, `0x80002`; B2R's open is today's, `0x2`, mode 0, in debug and release. Under `cloexecerr`, today's and B2R give 0, B2Q 2 ("cannot write the usage: Invalid argument"); under `cloexeckill` all three give 159, at the runtime's open of `/proc/self/maps`, which holds `O_CLOEXEC`.

On the 540 rows of `dev` under `cloexecerr` (27 states × 20 command lines), B2Q differs from today's in 24, debug and release alike: 18 in status (`--help` and `-h` with descriptor 1 closed: today's 0, B2Q 2) and 6 in the message only (states `upu`, `cpu`, `ppu`: "Bad file descriptor" against "Invalid argument"). Under `cloexeckill`, 0. B2R differs in none of them (E66).

## The matrix (E66)

One row is one run of one command line: `environment | config | state | command | status | out | err | made | replaced`.

- **Command lines (20):** `check ok.vtx`, `check bad.vtx`, `check missing.vtx`, `build ok.vtx -o out`, `--help`, `-h`, `frob`, the empty command line, `check /dev/stdin`, `check /dev/stdout`, `check /dev/stderr`, `check l2`, `build ok.vtx -o l1`, `build ok.vtx -o l2`, `build bad.vtx -o l2`, `build missing.vtx -o l2`, `check /proc/self/fd/0<dir>/ok.vtx`, `build ok.vtx -o /proc/self/fd/1<dir>/x1`, `build ok.vtx -o l0` and `build /dev/stdin -o out`; `l0` to `l2` are links to `/proc/self/fd/0` to `/2`.
- **States (27):** each of descriptors 0, 1 and 2 usable (`u`), closed (`c`) or open only as a path (`p`).
- **Configs:** `free`; filters that refuse with an error: `fcntlerr`, `getflerr` (`EPERM`), `fcntlnosys`, `getflnosys` (`ENOSYS`), `pollinval` (`EINVAL`), `pollnomem` (`ENOMEM`), `pollerr` (`EPERM`), `pollnosys` (`ENOSYS`), `epollerr`, `sockerr`, `cloexecerr`; filters that kill: `fcntlkill`, `getflkill` (only `fcntl(…, F_GETFL)`), `pollkill`, `epollkill`, `sockkill`, `cloexeckill`; open-file limits `n1` to `n5`; `excl`, a preloaded `/dev/null` that admits one open at a time (`VTX-026-excl-null.c`).
- **Environments for `/dev/null`:** `dev` (the real `/dev`, as the plain user); and, under an empty `/dev`: `absent`, `dir`, `dangling` (a link to nothing), `nodevmount` (the device on a `nodev` mount), `mode000`, `ro` (mode 444), `fifo`, `prog` (a regular file holding a program) and `regular` (an empty regular file). Every environment has the 18 filters; `dev` and `absent` the five limits; `dev`, `fifo`, `prog` and `regular` `excl`.
- **Release builds:** `dev` and `absent`, the 17 configs `free`, `epollerr`, `epollkill`, `fcntlerr`, `fcntlkill`, `fcntlnosys`, `getflerr`, `getflkill`, `getflnosys`, `n1`, `n3`, `n4`, `pollerr`, `pollinval`, `pollkill`, `cloexecerr`, `cloexeckill`.

### Where today's command does not abort: rows where B2R differs

"Whole row" counts rows that differ in any field the runner keeps ("What the runs compare"), with the program's own path set aside: at limits 1 to 3 the loader's message names the program's file (`…/vertex-base: error while loading shared libraries: …` against `…/vertex-b2r: …`), and those rows (560 debug, 400 release) differ only there.

| build | environment | configs | rows | today not 134 | **B2R: status** | **B2R: whole row** |
| --- | --- | --- | --- | --- | --- | --- |
| debug | dev | 24 | 12,960 | 11,280 | **0** | **0** |
| debug | absent | 23 | 12,420 | 1,920 | **0** | **0** |
| debug | dir, dangling, nodevmount, mode000, ro (each) | 18 | 9,720 | 1,120 | **0** | **0** |
| debug | fifo, prog, regular (each) | 19 | 10,260 | 9,180 | **0** | **0** |
| debug | all | | 104,760 | 46,340 | **0** | **0** |
| release | dev | 17 | 9,180 | 8,160 | **0** | **0** |
| release | absent | 17 | 9,180 | 1,460 | **0** | **0** |
| release | all | | 18,360 | 9,620 | **0** | **0** |

In every row of E62's configurations (93,960 debug, 16,200 release), B2R's row is B2Q's.

**What these 0 rows cover.** The configurations above: no filter; the launcher's filters, installed before exec, on `poll`, `fcntl`, `fcntl(F_GETFL)`, `epoll_create1` and `socket`; the preloaded filter on opens holding `O_CLOEXEC`; limits 1 to 5; `excl`. Filters on `close`, and a preloaded library that interposes `close`, are outside them: under those B2R can differ where today's runs (below, and W4, "What B2R's start adds").

## E69 to E72: filters on `close` (issue #98)

Today's command and B2R, the binaries above, debug and release alike; `/dev` in place, the plain user. The filter acts on `close(2)` alone: E69 with try-093's two sources (`lib/close-filter.c`, SHA-256 `b74c323d…`, preloaded, so installed after the loader; `lib/preexec.c`, `f75c683c…`, installed before exec), E70 to E72 with `VTX-026-close-filter.c`, which builds the same nine instructions and gave E69's 1,680 and 408 rows again, row for row.

| run | filter | states, command lines | rows where today's does not give 134, per build | B2R differs, per build |
| --- | --- | --- | --- | --- |
| E69 | kills `close(N)`, N 0 to 2, after the loader | 8 with 0 to 2 closed or usable; `--help`, `-h`, `check ok.vtx`, `build ok.vtx -o out` | 96 | 48: 159 where today's gives 0, wherever N was closed |
| E69 | kills `close(N)`, N 3 to 5, after the loader | 7 with 1 to 3 open only as a path; the same | 84 | 48: 159 where today's gives 0 (32) or 2 (16); in 24 more both are killed |
| E69 | refuses `close(N)` with `EPERM`, N 0 to 5, no limit | the 15 states; the same | 180 | 0 |
| E69 | kills `close(N)`, N 0 to 5, before exec | 17; `--help` | 102 | 12 |
| E70 | refuses `close(N)`, N 0, 1 or 2, no limit and limits 3 to 9 | 17; `--help`, `check ok.vtx`, `build ok.vtx -o out` | 387 each | 0 each |
| E70 | refuses `close(3)`, `close(4)`, `close(5)`, the same | the same | 387 each | 52, 22, 5 |
| E70 | refuses every `close`, the same | the same | 387 | 79 |

Of E70's differing rows, on its three command lines, none is without a limit, though R75d-1's `check /dev/fd/5`, below, differs without one: status 2 (`EMFILE`) where today's gives 0, another message with the same 2, or 134 where today's gives 2 (the runtime's own open of `/dev/null` meets the limit, issue #79's abort), and once 134 where today's gives 0 (`ppp`, limit 8, every close refused). The Claude reviewer agent's runs on B2R (R75d-1), every close refused with `EPERM` or `ENOSYS`, descriptor 0 open only as a path: `check /dev/fd/5` 2 → 1, and at limits `-n 6:6 --help` 0 → 2, `-n 6:6 check ok.vtx` 0 → 2, `-n 4:4 check ok.vtx` 2 → 134; over 27 states and 5 command lines without a limit, 4 of 135 debug rows, which read `/dev/fd/4` and differ in the message. The Claude reviewer agent's runs on B2R with a preloaded library that makes `close(3)` fail with `EPERM` and no filter (`review-75d/probe/closeshim.c`), descriptor 0 open only as a path, debug and release: `check /dev/fd/4` 2 → 1, `-n 5:5 --help` and `-n 5:5 check ok.vtx` 0 → 2. The calls the start adds, by state: `VTX-026-start-residue.txt` (E69's traces).

**Which rows depart from C13** (ADR-0012 W4, "What B2R's start adds"). C13 is read as the record reads it: a command line with standard error unusable has the status it has with standard error writable, the rest as it was. B2R's rows, where today's command runs and B2R differs from it, compared with B2R's own row with descriptor 2 usable, the same filter, limit, command line and build (`try-093/c13-pairs.py`, on E69's, E70's and E72's rows, no run; every row below has its paired row, and every pair differs). All four lines depart from C13, 128 rows, 20 with standard error alone unusable and 108 with 0 or 1 unusable as well; v0.1 carries them under issue #98, by the owner's decision, whose clause "where standard error is unusable" covers them:

| standard error | run | rows, both builds | B2R | today's, and B2R with 2 writable |
| --- | --- | --- | --- | --- |
| alone unusable | E69, `uuc`, `close(2)` killed after the loader | 8 | 159 | 0 |
| alone unusable | E70, `uup`, limit 4, `close(3)` or every close refused | 12 | 134 | 2 |
| with 0 or 1 unusable | E69, `ccc`, `cuc`, `ucc`, `close(2)` killed after the loader / before exec | 24 / 6 | 159 | 0 |
| with 0 or 1 unusable | E70, `ppp`, `pup`, `upp`, limits 5 to 8, a close refused | 78 | 134 | 2 (today's: 2, and 0 in 2 rows) |

The 78, six rows each (three command lines, debug and release), paired with `ppu`, `puu` and `upu`: `ppp` with `close(3)`, `close(4)` or `close(5)` refused at limit 6 and every close refused at limits 7 and 8 (30); `pup` and `upp` with `close(3)` or `close(4)` refused at limit 5 and every close refused at limits 5 and 6 (24 each). Where B2R's paired row ends by the same signal, C13 does not set B2R apart: `uup` killed at `close(3)` (below), and with 0 or 1 unusable as well 118 rows, E69's 88 after the loader and 12 before exec and E70's 18, which stay the known limitation and are not counted above.

`uup` killed at `close(3)` after the loader gives 159 where today's gives 0 (8 rows), but E72 ran its counterpart, `uuu` under the same filters (96 rows): under `kill:3` both commands are killed, 159, since with 0 to 2 usable today's runtime opens and closes `/proc/self/maps` and the source on 3; under `kill:4`, `kill:5` and `err:3` to `err:5`, 0 for both, as expected before the run. So C13 does not set B2R apart there. E71 ran the nine scripts beside this file: each printed "as expected", and `-R75-GPT-2.sh` and `-R75d-1.sh` printed "NOT as expected" when given today's command as B2R.

**Issue #102, open** (ADR-0012 W4, "What B2R's start adds"). At a limit on open files, the compiler's status can change with standard error's state, in either direction, `--help` among the command lines: does C13 give the status, or section 6.3's last sentence? The record does not decide it. The rows below are neither counted among #98's departures nor excused, and none is said to depart or not to. Each is a binary's row against the same binary's row with descriptor 2 usable, the rest the same. Those with no filter are E66's, counted by `try-093/e66-c13.py` from `try-092/mx/out` and `out-release` (output `try-093/e66-c13.txt`; the five command lines that name descriptor 2 left out), and E70's, counted by `try-093/e70-c13-nofilter.py` from `e70-l.txt` (output `e70-c13-nofilter.txt`), which gives the reviewer agent's count of R75f-2; no run, and every row has its pair:

| rows | where | status, against descriptor 2 usable | binaries |
| --- | --- | --- | --- |
| 66: 12 with standard error alone unusable, 54 with 0 or 1 as well | E69, E70, under #98's filters | 2 against 0 | B2R |
| 20 a binary | E70, no filter: `uup` limit 4 (6), `pup` limit 5 (6), `upp` limit 5 (4), `ppp` limit 6 (4) | 2 against 0 | today's and B2R, row for row |
| 14 | E70, no filter: `pup` limit 4 (6), `upp` limit 4 (4), `ppp` limit 5 (4) | 0 against 2 | B2R; today's aborts there (134) |
| 9 a build, so 18 a binary | E66, `dev`, `n4`, `uup` against `uuu` | 2 against 0 on 7 command lines, against 1 on 2 | today's and B2R, row for row |
| 25 a build, so 50 a binary | E66, `dev`, `n4`, `ucp`, `cup`, `ccp` against `ucu`, `cuu`, `ccu` | 2 against 0 or 1 | today's and B2R, row for row |
| 27, debug only | E66, `dev`, `n5`, `cpp`, `pcp`, `pup`, `upp` | 2 against 0 or 1 | today's and B2R, row for row |
| 18 a build, and 3 more in debug: 39 | E66, `dev`, `n4`, `cpp`, `pcp`, `pup`, `upp`; `n5`, `ppp` | 0 or 1 against 2 | B2R; today's aborts there (134) |
| B2R 120 a build, so 240 a binary; today's 15 a build, so 30 a binary | E66, `dev` and `absent`, `n3`, `uuc`, `puc`, `upc`, `ppc` | 2 against the loader's 127 (issue #94) | B2R; today's in `dev`, `uuc` only, and aborts elsewhere |
| B2R 12, today's 6 | E70, limit 3, no filter: `uuc`, and for B2R `puc` | 2 against the loader's 127 (issue #94) | B2R; today's in `uuc` only |

With no filter, today's command and B2R give 2 against 0 or 1 in the same 95 rows each of E66, 61 debug and 34 release (release ran no `n5`), and in the same 20 each of E70, which re-measure E66's cases but for `ppp` at limit 6 and the release rows at limit 5; `check bad.vtx`, a program the checker rejects, and `--help` are among them. Elsewhere with no filter the status changes with standard error's state only where a command aborts, 134: today's where `/dev/null` cannot be opened or at a limit, and B2R at limits 1 and 2 (issues #69 and #79).

### Where today's command aborts (134): what B2R gives

| build | environment | today 134 | B2R: 0 / 1 / 2 / 134 / 159 |
| --- | --- | --- | --- |
| debug | dev | 1,680 | 22 / 19 / 359 / 1,280 / 0 |
| debug | absent | 10,500 | 516 / 380 / 3,124 / 4,400 / 2,080 |
| debug | dir, dangling, nodevmount, mode000, ro (each) | 8,600 | 316 / 228 / 2,056 / 3,920 / 2,080 |
| debug | fifo, prog, regular (each) | 1,080 | 0 / 0 / 0 / 1,080 / 0 |
| debug | all | 58,420 | 2,118 / 1,539 / 13,763 / 28,520 / 12,480 |
| release | dev | 1,020 | 20 / 17 / 343 / 640 / 0 |
| release | absent | 7,720 | 216 / 152 / 2,092 / 3,180 / 2,080 |
| release | all | 8,740 | 236 / 169 / 2,435 / 3,820 / 2,080 |

By config, debug; "unusable" is the six environments where `/dev/null` cannot be opened, 520 rows each per config; B2S's column is E62's:

| config | where | today 134 | B2R gives | B2S gave (E62) |
| --- | --- | --- | --- | --- |
| `free`, `sockerr`, `sockkill` | unusable | 3,120 each | 0 ×600, 1 ×456, 2 ×2,064 | the same |
| `epollerr` | unusable | 3,120 | 2 ×3,120 (the start's end) | the same |
| `epollkill`, `fcntlkill`, `getflkill` | unusable | 3,120 each | 159 ×3,120 | the same |
| `cloexecerr` | unusable | 3,120 | 0 ×96, 2 ×3,024 (filled; the command's own opens hold `O_CLOEXEC` and are refused) | not run |
| `cloexeckill` | unusable | 3,120 | 159 ×3,120, at the runtime's open of `/proc/self/maps`; today's is 159 in its other 2,280 rows | not run |
| `fcntlerr`, `getflerr`, `fcntlnosys`, `getflnosys` | unusable | 3,120 each | **134 ×3,120** (row E: the start returns) | filled |
| `pollinval`, `pollnomem` | unusable | 2,280 each | **134 ×2,280** (row B) | filled |
| `n1` | dev, absent | 100, 180 | **134** (row B) | filled |
| `n2` | dev, absent | 100, 300 | **134** (row B) | filled |
| `n3` | dev, absent | 240, 380 | 2 | 2 |
| `n4`, `n5` | dev, absent | 140 + 520, 20 + 520 | 0, 1 or 2 | the same |
| `pollerr`, `pollnosys` | every environment | 5,400 each | 134 (the runtime, whatever the descriptors) | 134 |
| `pollkill` | every environment | — | 159, as today's, in every row | the same |

The rows in bold are B2R's cost against B2S: 17,720 debug rows where B2S filled and B2R leaves today's abort (ADR-0012 W4, "Its cost"). The loader's 127, at limits 1 to 3 (issue #94), is in 1,520 debug and 1,040 release rows, today's and B2R's alike.

### Recounting

`VTX-026-recount.py` is the coordinator's script with two changes: the variants it counts come from `VARIANTS` in the environment, by default the three it named; and it fails closed (R75-GPT-6, R75e-2). A malformed row, a duplicate key, a row present for one binary and missing for another, a file of a variant not counted, a configuration not in the matrix's 24, a binary's set of keys other than the run's matrix (environments × configurations × 27 states × 20 command lines, as the runners define them, the case directory in two command lines read as `@D`), or a count of rows or configurations other than E66's (104,760 debug and 18,360 release rows a binary, over 24 and 17 configurations) or E62's (93,960 and 16,200, over 22 and 15) ends it with status 1 and a line `recount: FAIL: …`. Each of those faults, made in a copy of E66's release rows, gave that end, and the rows as measured gave the line below (`try-093/recount-negative.sh` and its output). Among them are the reviewer agent's two inputs of R75e-2, a row renamed to `check gone.vtx` in both binaries' rows and the environment `absent` renamed to `bogus`, and both binaries' rows of `absent` removed; before the matrix was checked, the first two gave status 0 and the line (`try-093/recount-negative-before.txt`). With its default it prints E64's two lines on E62's rows, unchanged: run on `try-090/mx/`, whose rows both archives above hold, it printed them byte for byte as the script before either change did, and so did it on E66's rows (`cmp`) (41,780 and 8,500 rows where today's does not abort; differing in status, B2S 3,579 and 1,120, B2P 2,609 and 988, B2Q none). Run as `VARIANTS=b2r orchestration/capped python3 -I VTX-026-recount.py mx/out` and the same for `mx/out-release`, on E66's rows, it printed:

```text
mx/out rows where base is not 134: {'b2r': 46340} | differ (whole row): {'b2r': 560} | differ in status: {} | missing: {'b2r-extra': 0} | base 134 rows: 58420 kept 134: {'b2r': 28520}
mx/out-release rows where base is not 134: {'b2r': 9620} | differ (whole row): {'b2r': 400} | differ in status: {} | missing: {'b2r-extra': 0} | base 134 rows: 8740 kept 134: {'b2r': 3820}
```

It compares the rows as written, so its "whole row" counts are the 560 and 400 rows that differ only in the program's path; with that path set aside they are 0, as the tables above give. A variant missing from its "differ in status" dictionary differs in no row. The tables were counted from the same rows by a script kept outside the repository.

## The other runs of E66, and E67

| run | rows where today's does not abort | B2R differs |
| --- | --- | --- |
| E1's 50 command lines × 5 states, `/dev` in place | 250 | 0 |
| E25, six environments | 273 | 0 |
| secure-execution mode, a file capability in a nested namespace | 21 | 0 |
| end cases, part 1 (`-c 0 -p 1 -n 1:1`, standard error a broken pipe, a reader, a file at limit 0, a file) | 12 | 0 |
| traced starts (`strace -f`), debug and release | 38 of 66 in each | 0 |
| E67: a preloaded library that makes a close-on-exec socket (the reviewer agent of `63a9aa2`'s probe) | 56 of 70 | 0 |
| E67: `poll` refused with `EAGAIN` | 12 | 0 |
| E67: as root in the namespace, the real null device bound, `build ok.vtx -o /dev/stdout` with 1 closed or open only as a path | 2 | 0 (2, the link kept, in all) |

In E1, E25, secure-execution mode, the end cases and E67, B2R's rows are B2Q's.

- **Traces** (66 cases, 36 with `/dev` in place, three of them under `cloexecerr`, 30 without): with all three usable B2R adds one `poll`, the runtime's own call; with a descriptor closed or open only as a path and `/dev/null` present, `poll`, `openat(AT_FDCWD, "/dev/null", O_RDWR)`, `dup` and `close`: in the 38 cases, 34 `poll`, 23 `openat`, 14 `dup` and 37 `close` more than today's, and no call of today's missing. It calls `fcntl(F_GETFL)` only after its `openat` failed. Where it fills, `[0, 1, 2]` are open at `main` and nothing above 2. Where it ends, the descriptor it could not fill is left closed, and the line is written in eight `write` calls (issue #96).
- **The end of the start, traced** (E67; `-c 0 -p 1 -n 3:3 -s epollerr`): `/dev/null` opens on 0, the `dup` for 1 and the fresh open fail (`EMFILE`); today's is ended by SIGABRT; B2R closes 0, finds 0 closed and 1 open only as a path, is refused `epoll_create1` for 0, and its line names descriptor 0, status 2.
- **End cases, part 2** (`/dev` empty; `-c 0 -p 1 -s epollerr` and `-c 0 -s epollerr`): today's 134 ×12 each, B2R 2 ×12 each, never 141 or 153; with standard error usable, the start's line, 164 bytes.
- **Costs:** in `lib.rs`, 9 `unsafe` (today's 2, B2Q's 8), 1 `unsafe_code`, 1 `link_section`, 7 foreign declarations (today's 1, B2Q's 6), 340 lines (today's 22, B2Q's 329); imports 83 debug and 82 release (today's 81 and 80), B2Q's lists, adding `epoll_create1` and `exit`; `.init_array` from 0x10 to 0x18 bytes.
- **Timing:** 1,000 release runs of each, all three usable, at a load average of 9 on 22 processors: `check ok.vtx`, medians 968.6 and 966.6 µs today, 975.2 and 975.3 µs B2R, in two rounds; `--help`, 928.9 and 926.7 µs. These runs do not tell the difference from noise. A start that checks `/dev/null` or fills was not timed.
- **The amended tests (E68):** with the six files applied to `63a9aa2`, every check of `orchestration/checks.sh` passed ("test of the sources: 142 passed"); with B2R's `lib.rs` alone, today's test of the sources failed with item 1 and with item 2, "`unsafe`, 9 time(s) here, 2 allowed", at lines 181, 201, 219, 234, 267, 294, 307, 323 and 331.

## E62's figures kept

On E62's rows, where today's command does not abort (41,780 debug, 8,500 release), B2S differed from today's in 4,189 debug and 1,186 release rows (3,579 and 1,120 in status), B2P in 2,609 and 988, B2Q in 0 and 0. By filter, B2S differed under `getflerr`, `fcntlerr`, `getflnosys`, `fcntlnosys` (F1), `getflkill`, `fcntlkill` (F2), `pollinval`, `pollnomem`, `n1` (F4) and `excl` (F5); B2P only under `fcntlkill` and `getflkill` where `/dev/null` opens. Where today's aborts, B2S gave 134 in 10,800 of 52,180 debug rows and 1,080 of 7,700 release rows. E64 recounted those rows with the coordinator's script.

## ChatGPT's criterion 3: which cases were measured on B2R

| case | measured on B2R | where |
| --- | --- | --- |
| descriptor exhaustion | yes: open-file limits 1 to 5 (debug), 1, 3 and 4 (release); the system-wide table (`ENFILE`) not run | the matrix; `VTX-026-repro-F4.sh`, `-issue79.sh` |
| `/dev/null` missing or replaced | yes: nine environments (debug), `absent` (release) | the matrix |
| `/dev/null` that admits one open at a time | yes, as a preload model | `excl`; `VTX-026-repro-F5.sh` |
| a filter on the flags of opens | yes: `O_CLOEXEC` refused or killed, installed after the loader; other flags not run | `cloexecerr`, `cloexeckill`; `VTX-026-repro-R75-GPT-1.sh` |
| descriptors a preloaded library provides | yes: the reviewer agent of `63a9aa2`'s library, a close-on-exec socket (E67); one that opens a regular file not run | E67 |
| source paths that alias a descriptor | yes: `/dev/stdin`, `/dev/stdout`, `/dev/stderr`, `l2`, `/proc/self/fd/0/…` | the matrix |
| protected output targets | yes: `-o l0`, `l1`, `l2`, `/proc/self/fd/1/…`; links replaced are a column of every row | the matrix |
| root and the system's `/dev/stdout` | as root in a user namespace only (E67); real root not run | E67 |
| descriptor placement | yes: descriptors open at `main` and at the end, in every traced start | traces |

## Not run

A comparison of either stream whole ("What the runs compare"). Filters on `close` other than those above: other actions (trap, trace, notify, log, other errors), a refusal before exec, a kill at a limit; filters on `close_range` or `dup2`; one that matches a pointer's value; a real service manager's or container runtime's filter. `ENFILE`; `EINTR` from `poll`; a `/dev/null` that changes between the start's check and the runtime's opens; a filter that counts opens or `dup` calls; a filter on flags other than `O_CLOEXEC`; a preloaded library that starts a thread, or opens a regular file; real root; another kernel or C library; a statically linked build; `LD_AUDIT`; CI's namespaces; release builds outside `dev` and `absent`; a timed start that fills. std's source was not read: the model of the runtime rests on traces of rustc 1.100.1.
