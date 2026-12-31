# VTX-028: the observations of ADR-0014, condensed

The full outputs, the binaries and their SHA-256 are in the folder `vertex-evidence/VTX-028/` beside the repository on the owner's machine (`RESULTS.md` and `SHA256SUMS` there). Here `<evidence>` stands for that folder. Every run went through `orchestration/capped`; the scripts are the files `VTX-028-*` beside this one. Revision `576d2f407258a93135f40651c3fd1aad8db6d537`; Linux 7.0.0-48-generic, x86-64.

## The binaries (SHA-256)
```text
5ec136d80c97fd7bf7bde8fb8cd535736335f8731f0d3a53918e071c0ca3686f  trap
520d131967166057c21d347926f050e3d364fcce22c3c30c1b566cd446ab3970  trap-all
ad43c21b5097d914844d8010903fc864f286f0d99cc4781d54bdf57a9f1c9879  trap-pipe-xfsz
d4412363fdfc0df0112a9c666cb5361bb7eb2c74b9df82b15a4c4693749e06c1  trap-pipe-xfsz-ttou
7d04c5f491b8ac2af8b149d7994af14694a754f8bb770771350746a17983187b  vertex
```

## The stand-ins (`make-standins.py`, whose file offsets count from 0; then `cmp -l`, whose offsets count from 1 and whose values are octal)
```text
signal set at file offset 547 (0x223): 0010000000000000
trap-pipe-xfsz: set 0010000100000000; bytes changed at file offsets 550 (0x226)
trap-pipe-xfsz-ttou: set 0010200100000000; bytes changed at file offsets 549 (0x225), 550 (0x226)
trap-all: set ffffffffffffffff; bytes changed at file offsets 547 (0x223), 548 (0x224), 549 (0x225), 550 (0x226), 551 (0x227), 552 (0x228), 553 (0x229), 554 (0x22a)
cmp trap-pipe-xfsz:
551   0   1
cmp trap-pipe-xfsz-ttou:
550   0  40
551   0   1
cmp trap-all:
548   0 377
549  20 377
550   0 377
551   0 377
552   0 377
553   0 377
554   0 377
555   0 377
```

## R1: the matrix (`matrix.py`, then `compare.py`); files on btrfs

Each cell is the status a shell would report (128 plus the signal for a process a signal ended) and the bytes of the message that reached standard error. `real` is the output of `vertex build`; `option1`, `option4` and `option3` are the stand-ins. The state each run starts in, shown by `grep` started the same way:

```text
default: SigBlk 0000000000000000, SigIgn 0000000000000000, Max file size 0 (soft) unlimited (hard) bytes
ignored: SigBlk 0000000000000000, SigIgn 0000000001000000, Max file size 0 (soft) unlimited (hard) bytes
blocked: SigBlk 0000000001000000, SigIgn 0000000000000000, Max file size 0 (soft) unlimited (hard) bytes
```

SIGXFSZ is signal 25, bit 24 of each mask: `0000000001000000`. The probe sets a limit of 0 bytes the way the limited cases set theirs, so its last field shows that a limit set this way is in force in the program.

| standard error | limit | SIGXFSZ in the parent | real | option1 | option4 | option3 | differs |
| --- | --- | --- | --- | --- | --- | --- | --- |
| file trunc, 0 bytes before | none | default | 70, 31 B | 70, 31 B | 70, 31 B | 70, 31 B |  |
| file trunc, 0 bytes before | none | ignored | 70, 31 B | 70, 31 B | 70, 31 B | 70, 31 B |  |
| file trunc, 0 bytes before | none | blocked | 70, 31 B | 70, 31 B | 70, 31 B | 70, 31 B |  |
| file trunc, 0 bytes before | 0 bytes | default | 153, 0 B | 70, 0 B | 70, 0 B | 70, 0 B | yes |
| file trunc, 0 bytes before | 0 bytes | ignored | 70, 0 B | 70, 0 B | 70, 0 B | 70, 0 B |  |
| file trunc, 0 bytes before | 0 bytes | blocked | 70, 0 B | 70, 0 B | 70, 0 B | 70, 0 B |  |
| file trunc, 0 bytes before | 10 bytes | default | 70, 10 B | 70, 10 B | 70, 10 B | 70, 10 B |  |
| file trunc, 0 bytes before | 10 bytes | ignored | 70, 10 B | 70, 10 B | 70, 10 B | 70, 10 B |  |
| file trunc, 0 bytes before | 10 bytes | blocked | 70, 10 B | 70, 10 B | 70, 10 B | 70, 10 B |  |
| file trunc, 0 bytes before | 30 bytes | default | 70, 30 B | 70, 30 B | 70, 30 B | 70, 30 B |  |
| file trunc, 0 bytes before | 30 bytes | ignored | 70, 30 B | 70, 30 B | 70, 30 B | 70, 30 B |  |
| file trunc, 0 bytes before | 30 bytes | blocked | 70, 30 B | 70, 30 B | 70, 30 B | 70, 30 B |  |
| file trunc, 0 bytes before | 31 bytes | default | 70, 31 B | 70, 31 B | 70, 31 B | 70, 31 B |  |
| file trunc, 0 bytes before | 31 bytes | ignored | 70, 31 B | 70, 31 B | 70, 31 B | 70, 31 B |  |
| file trunc, 0 bytes before | 31 bytes | blocked | 70, 31 B | 70, 31 B | 70, 31 B | 70, 31 B |  |
| file append, 20 bytes before | 20 bytes | default | 153, 0 B | 70, 0 B | 70, 0 B | 70, 0 B | yes |
| file append, 20 bytes before | 20 bytes | ignored | 70, 0 B | 70, 0 B | 70, 0 B | 70, 0 B |  |
| file append, 20 bytes before | 20 bytes | blocked | 70, 0 B | 70, 0 B | 70, 0 B | 70, 0 B |  |
| file append, 20 bytes before | 25 bytes | default | 70, 5 B | 70, 5 B | 70, 5 B | 70, 5 B |  |
| file append, 20 bytes before | 25 bytes | ignored | 70, 5 B | 70, 5 B | 70, 5 B | 70, 5 B |  |
| file append, 20 bytes before | 25 bytes | blocked | 70, 5 B | 70, 5 B | 70, 5 B | 70, 5 B |  |
| file append, 40 bytes before | 20 bytes | default | 153, 0 B | 70, 0 B | 70, 0 B | 70, 0 B | yes |
| file append, 40 bytes before | 20 bytes | ignored | 70, 0 B | 70, 0 B | 70, 0 B | 70, 0 B |  |
| file append, 40 bytes before | 20 bytes | blocked | 70, 0 B | 70, 0 B | 70, 0 B | 70, 0 B |  |
| file offset0, 100 bytes before | 20 bytes | default | 70, 20 B | 70, 20 B | 70, 20 B | 70, 20 B |  |
| file offset0, 100 bytes before | 20 bytes | ignored | 70, 20 B | 70, 20 B | 70, 20 B | 70, 20 B |  |
| file offset0, 100 bytes before | 20 bytes | blocked | 70, 20 B | 70, 20 B | 70, 20 B | 70, 20 B |  |
| devnull | none | default | 70, 0 B | 70, 0 B | 70, 0 B | 70, 0 B |  |
| devnull | none | ignored | 70, 0 B | 70, 0 B | 70, 0 B | 70, 0 B |  |
| devnull | none | blocked | 70, 0 B | 70, 0 B | 70, 0 B | 70, 0 B |  |
| devnull | 0 bytes | default | 70, 0 B | 70, 0 B | 70, 0 B | 70, 0 B |  |
| devnull | 0 bytes | ignored | 70, 0 B | 70, 0 B | 70, 0 B | 70, 0 B |  |
| devnull | 0 bytes | blocked | 70, 0 B | 70, 0 B | 70, 0 B | 70, 0 B |  |
| devfull | none | default | 70, 0 B | 70, 0 B | 70, 0 B | 70, 0 B |  |
| devfull | none | ignored | 70, 0 B | 70, 0 B | 70, 0 B | 70, 0 B |  |
| devfull | none | blocked | 70, 0 B | 70, 0 B | 70, 0 B | 70, 0 B |  |
| devfull | 0 bytes | default | 70, 0 B | 70, 0 B | 70, 0 B | 70, 0 B |  |
| devfull | 0 bytes | ignored | 70, 0 B | 70, 0 B | 70, 0 B | 70, 0 B |  |
| devfull | 0 bytes | blocked | 70, 0 B | 70, 0 B | 70, 0 B | 70, 0 B |  |
| pipe | none | default | 70, 31 B | 70, 31 B | 70, 31 B | 70, 31 B |  |
| pipe | none | ignored | 70, 31 B | 70, 31 B | 70, 31 B | 70, 31 B |  |
| pipe | none | blocked | 70, 31 B | 70, 31 B | 70, 31 B | 70, 31 B |  |
| pipe | 0 bytes | default | 70, 31 B | 70, 31 B | 70, 31 B | 70, 31 B |  |
| pipe | 0 bytes | ignored | 70, 31 B | 70, 31 B | 70, 31 B | 70, 31 B |  |
| pipe | 0 bytes | blocked | 70, 31 B | 70, 31 B | 70, 31 B | 70, 31 B |  |
| pty | none | default | 70, 32 B | 70, 32 B | 70, 32 B | 70, 32 B |  |
| pty | none | ignored | 70, 32 B | 70, 32 B | 70, 32 B | 70, 32 B |  |
| pty | none | blocked | 70, 32 B | 70, 32 B | 70, 32 B | 70, 32 B |  |
| pty | 0 bytes | default | 70, 32 B | 70, 32 B | 70, 32 B | 70, 32 B |  |
| pty | 0 bytes | ignored | 70, 32 B | 70, 32 B | 70, 32 B | 70, 32 B |  |
| pty | 0 bytes | blocked | 70, 32 B | 70, 32 B | 70, 32 B | 70, 32 B |  |
| closed | none | default | 70, 0 B | 70, 0 B | 70, 0 B | 70, 0 B |  |
| closed | none | ignored | 70, 0 B | 70, 0 B | 70, 0 B | 70, 0 B |  |
| closed | none | blocked | 70, 0 B | 70, 0 B | 70, 0 B | 70, 0 B |  |
| closed | 0 bytes | default | 70, 0 B | 70, 0 B | 70, 0 B | 70, 0 B |  |
| closed | 0 bytes | ignored | 70, 0 B | 70, 0 B | 70, 0 B | 70, 0 B |  |
| closed | 0 bytes | blocked | 70, 0 B | 70, 0 B | 70, 0 B | 70, 0 B |  |
| brokenpipe | none | default | 70, 0 B | 70, 0 B | 70, 0 B | 70, 0 B |  |
| brokenpipe | none | ignored | 70, 0 B | 70, 0 B | 70, 0 B | 70, 0 B |  |
| brokenpipe | none | blocked | 70, 0 B | 70, 0 B | 70, 0 B | 70, 0 B |  |
| brokenpipe | 0 bytes | default | 70, 0 B | 70, 0 B | 70, 0 B | 70, 0 B |  |
| brokenpipe | 0 bytes | ignored | 70, 0 B | 70, 0 B | 70, 0 B | 70, 0 B |  |
| brokenpipe | 0 bytes | blocked | 70, 0 B | 70, 0 B | 70, 0 B | 70, 0 B |  |
| brokensocket | none | default | 70, 0 B | 70, 0 B | 70, 0 B | 70, 0 B |  |
| brokensocket | none | ignored | 70, 0 B | 70, 0 B | 70, 0 B | 70, 0 B |  |
| brokensocket | none | blocked | 70, 0 B | 70, 0 B | 70, 0 B | 70, 0 B |  |
| brokensocket | 0 bytes | default | 70, 0 B | 70, 0 B | 70, 0 B | 70, 0 B |  |
| brokensocket | 0 bytes | ignored | 70, 0 B | 70, 0 B | 70, 0 B | 70, 0 B |  |
| brokensocket | 0 bytes | blocked | 70, 0 B | 70, 0 B | 70, 0 B | 70, 0 B |  |

69 cases, 3 where the programs differ

R2, the same with the files on tmpfs, `real` and `option1` only: the same rows (`diff` of the two programs' rows, empty).

## R3: dash, bash and strace (`shell.sh`)
```text
dash: 0.5.12-12ubuntu3; bash: 5.3.9(1)-release
SIGXFSZ here: SigBlk:	0000000000000000 SigIgn:	0000000000000000 
trap, dash, ulimit -f 0, SIGXFSZ default: e is 0 bytes; the shell printed: File size limit exceeded status 153 
trap, dash, ulimit -f 0, SIGXFSZ ignored: e is 0 bytes; the shell printed: status 70 
trap, bash, ulimit -f 0, SIGXFSZ default: e is 0 bytes; the shell printed: <evidence>/bin/trap: line 1: 84954 File size limit exceeded   ( exec "$0" 2> e ) status 153 
trap, bash, ulimit -f 0, SIGXFSZ ignored: e is 0 bytes; the shell printed: status 70 
trap, dash, no limit: status 70; e holds 0000000 v e r t e x : t r a p : d i 0000020 v i s i o n b y z e r o \n 
trap, strace -f prlimit --fsize=0, status 153:
    rt_sigprocmask(SIG_BLOCK, [PIPE], NULL, 8) = 0
    write(2, "vertex: trap: division by zero\n", 31) = -1 EFBIG (File too large)
    --- SIGXFSZ {si_signo=SIGXFSZ, si_code=SI_USER, si_pid=85092, si_uid=1000} ---
    +++ killed by SIGXFSZ +++
trap-pipe-xfsz, dash, ulimit -f 0, SIGXFSZ default: e is 0 bytes; the shell printed: status 70 
trap-pipe-xfsz, dash, ulimit -f 0, SIGXFSZ ignored: e is 0 bytes; the shell printed: status 70 
trap-pipe-xfsz, bash, ulimit -f 0, SIGXFSZ default: e is 0 bytes; the shell printed: status 70 
trap-pipe-xfsz, bash, ulimit -f 0, SIGXFSZ ignored: e is 0 bytes; the shell printed: status 70 
trap-pipe-xfsz, dash, no limit: status 70; e holds 0000000 v e r t e x : t r a p : d i 0000020 v i s i o n b y z e r o \n 
trap-pipe-xfsz, strace -f prlimit --fsize=0, status 70:
    rt_sigprocmask(SIG_BLOCK, [PIPE XFSZ], NULL, 8) = 0
    write(2, "vertex: trap: division by zero\n", 31) = -1 EFBIG (File too large)
    exit_group(70)                    = ?
    +++ exited with 70 +++
```

## R4: tostop (`class.py tostop`, by `run-class.sh`)
```text
real|tostop clear, background|exited 70|32 b'vertex: trap: division by zero\r\n'
real|tostop set, foreground|exited 70|32 b'vertex: trap: division by zero\r\n'
real|tostop set, background|stopped by SIGTTOU; after tcsetpgrp and SIGCONT: exited 70|32 b'vertex: trap: division by zero\r\n'
option1|tostop clear, background|exited 70|32 b'vertex: trap: division by zero\r\n'
option1|tostop set, foreground|exited 70|32 b'vertex: trap: division by zero\r\n'
option1|tostop set, background|stopped by SIGTTOU; after tcsetpgrp and SIGCONT: exited 70|32 b'vertex: trap: division by zero\r\n'
option4|tostop clear, background|exited 70|32 b'vertex: trap: division by zero\r\n'
option4|tostop set, foreground|exited 70|32 b'vertex: trap: division by zero\r\n'
option4|tostop set, background|exited 70|32 b'vertex: trap: division by zero\r\n'
option3|tostop clear, background|exited 70|32 b'vertex: trap: division by zero\r\n'
option3|tostop set, foreground|exited 70|32 b'vertex: trap: division by zero\r\n'
option3|tostop set, background|exited 70|32 b'vertex: trap: division by zero\r\n'
vertex-check-bad|tostop clear, background|exited 1|51 b'bad.vtx:1:27: error[unknown-name]: unknown name x\r\n'
vertex-check-bad|tostop set, foreground|exited 1|51 b'bad.vtx:1:27: error[unknown-name]: unknown name x\r\n'
vertex-check-bad|tostop set, background|stopped by SIGTTOU; after tcsetpgrp and SIGCONT: exited 1|51 b'bad.vtx:1:27: error[unknown-name]: unknown name x\r\n'
```

## R4: fasync (`class.py fasync`, by `run-class.sh`)
```text
real|O_ASYNC read end, F_SETSIG 0 (SIGIO)|killed by SIGIO (157 from a shell)|31 b'vertex: trap: division by zero\n'
real|O_ASYNC read end, F_SETSIG SIGUSR1|killed by SIGUSR1 (138 from a shell)|31 b'vertex: trap: division by zero\n'
real|O_ASYNC read end, F_SETSIG SIGKILL|killed by SIGKILL (137 from a shell)|31 b'vertex: trap: division by zero\n'
real|O_ASYNC read end, F_SETSIG SIGSTOP|stopped by SIGSTOP; after SIGCONT: exited 70|31 b'vertex: trap: division by zero\n'
option1|O_ASYNC read end, F_SETSIG 0 (SIGIO)|killed by SIGIO (157 from a shell)|31 b'vertex: trap: division by zero\n'
option1|O_ASYNC read end, F_SETSIG SIGUSR1|killed by SIGUSR1 (138 from a shell)|31 b'vertex: trap: division by zero\n'
option1|O_ASYNC read end, F_SETSIG SIGKILL|killed by SIGKILL (137 from a shell)|31 b'vertex: trap: division by zero\n'
option1|O_ASYNC read end, F_SETSIG SIGSTOP|stopped by SIGSTOP; after SIGCONT: exited 70|31 b'vertex: trap: division by zero\n'
option4|O_ASYNC read end, F_SETSIG 0 (SIGIO)|killed by SIGIO (157 from a shell)|31 b'vertex: trap: division by zero\n'
option4|O_ASYNC read end, F_SETSIG SIGUSR1|killed by SIGUSR1 (138 from a shell)|31 b'vertex: trap: division by zero\n'
option4|O_ASYNC read end, F_SETSIG SIGKILL|killed by SIGKILL (137 from a shell)|31 b'vertex: trap: division by zero\n'
option4|O_ASYNC read end, F_SETSIG SIGSTOP|stopped by SIGSTOP; after SIGCONT: exited 70|31 b'vertex: trap: division by zero\n'
option3|O_ASYNC read end, F_SETSIG 0 (SIGIO)|exited 70|31 b'vertex: trap: division by zero\n'
option3|O_ASYNC read end, F_SETSIG SIGUSR1|exited 70|31 b'vertex: trap: division by zero\n'
option3|O_ASYNC read end, F_SETSIG SIGKILL|killed by SIGKILL (137 from a shell)|31 b'vertex: trap: division by zero\n'
option3|O_ASYNC read end, F_SETSIG SIGSTOP|stopped by SIGSTOP; after SIGCONT: exited 70|31 b'vertex: trap: division by zero\n'
vertex-check-bad|O_ASYNC read end, F_SETSIG 0 (SIGIO)|killed by SIGIO (157 from a shell)|50 b'bad.vtx:1:27: error[unknown-name]: unknown name x\n'
vertex-check-bad|O_ASYNC read end, F_SETSIG SIGUSR1|killed by SIGUSR1 (138 from a shell)|50 b'bad.vtx:1:27: error[unknown-name]: unknown name x\n'
vertex-check-bad|O_ASYNC read end, F_SETSIG SIGKILL|killed by SIGKILL (137 from a shell)|50 b'bad.vtx:1:27: error[unknown-name]: unknown name x\n'
vertex-check-bad|O_ASYNC read end, F_SETSIG SIGSTOP|stopped by SIGSTOP; after SIGCONT: exited 1|50 b'bad.vtx:1:27: error[unknown-name]: unknown name x\n'
```

## R4: stalled (`class.py stalled`, by `run-class.sh`)
```text
real|full pipe, nobody reading|pipe filled with 65536 bytes; after 0.5 s: state S, in system call 1; SIGINT sent: killed by SIGINT (130 from a shell)|0 bytes after the filler
option1|full pipe, nobody reading|pipe filled with 65536 bytes; after 0.5 s: state S, in system call 1; SIGINT sent: killed by SIGINT (130 from a shell)|0 bytes after the filler
option4|full pipe, nobody reading|pipe filled with 65536 bytes; after 0.5 s: state S, in system call 1; SIGINT sent: killed by SIGINT (130 from a shell)|0 bytes after the filler
option3|full pipe, nobody reading|pipe filled with 65536 bytes; after 0.5 s: state S, in system call 1; SIGINT sent: still there, state S, in system call 1; SIGTERM sent: still there, state S, in system call 1; SIGTSTP sent: still there, state S, in system call 1; pipe drained: exited 70|31 bytes after the filler
vertex-check-bad|full pipe, nobody reading|pipe filled with 65536 bytes; after 0.5 s: state S, in system call 202; SIGINT sent: killed by SIGINT (130 from a shell)|0 bytes after the filler
```

## R5: core dumps (`core.py`)
```text
core_pattern: core
RLIMIT_CORE here: (0, -1)
real, limit 20 bytes, err opened for appending at 20 bytes: killed by SIGXFSZ, core dumped: True; files named core*: core.634522 (20 bytes)
real, limit 0 bytes, err opened for appending at 20 bytes: killed by SIGXFSZ, core dumped: True; files named core*: core.634527 (0 bytes)
option1, limit 20 bytes, err opened for appending at 20 bytes: exited 70; files named core*: none
option1, limit 0 bytes, err opened for appending at 20 bytes: exited 70; files named core*: none
```

## R1 in full for the real output and option 1: the file's size after each run

From `matrix.py`'s rows (the full table, with options 4 and 3, is `out/matrix.tsv` in `<evidence>`). "bytes written" counts the message's bytes in place: for a file, the longest common prefix of the message and what the file holds where the write went.

| program | standard error | limit | SIGXFSZ in the parent | outcome | shell status | file size after | bytes written |
| --- | --- | --- | --- | --- | --- | --- | --- |
| real | file trunc, 0 bytes before | none | default | exited 70 | 70 | 31 | 31 |
| real | file trunc, 0 bytes before | none | ignored | exited 70 | 70 | 31 | 31 |
| real | file trunc, 0 bytes before | none | blocked | exited 70 | 70 | 31 | 31 |
| real | file trunc, 0 bytes before | 0 bytes | default | killed by SIGXFSZ | 153 | 0 | 0 |
| real | file trunc, 0 bytes before | 0 bytes | ignored | exited 70 | 70 | 0 | 0 |
| real | file trunc, 0 bytes before | 0 bytes | blocked | exited 70 | 70 | 0 | 0 |
| real | file trunc, 0 bytes before | 10 bytes | default | exited 70 | 70 | 10 | 10 |
| real | file trunc, 0 bytes before | 10 bytes | ignored | exited 70 | 70 | 10 | 10 |
| real | file trunc, 0 bytes before | 10 bytes | blocked | exited 70 | 70 | 10 | 10 |
| real | file trunc, 0 bytes before | 30 bytes | default | exited 70 | 70 | 30 | 30 |
| real | file trunc, 0 bytes before | 30 bytes | ignored | exited 70 | 70 | 30 | 30 |
| real | file trunc, 0 bytes before | 30 bytes | blocked | exited 70 | 70 | 30 | 30 |
| real | file trunc, 0 bytes before | 31 bytes | default | exited 70 | 70 | 31 | 31 |
| real | file trunc, 0 bytes before | 31 bytes | ignored | exited 70 | 70 | 31 | 31 |
| real | file trunc, 0 bytes before | 31 bytes | blocked | exited 70 | 70 | 31 | 31 |
| real | file append, 20 bytes before | 20 bytes | default | killed by SIGXFSZ | 153 | 20 | 0 |
| real | file append, 20 bytes before | 20 bytes | ignored | exited 70 | 70 | 20 | 0 |
| real | file append, 20 bytes before | 20 bytes | blocked | exited 70 | 70 | 20 | 0 |
| real | file append, 20 bytes before | 25 bytes | default | exited 70 | 70 | 25 | 5 |
| real | file append, 20 bytes before | 25 bytes | ignored | exited 70 | 70 | 25 | 5 |
| real | file append, 20 bytes before | 25 bytes | blocked | exited 70 | 70 | 25 | 5 |
| real | file append, 40 bytes before | 20 bytes | default | killed by SIGXFSZ | 153 | 40 | 0 |
| real | file append, 40 bytes before | 20 bytes | ignored | exited 70 | 70 | 40 | 0 |
| real | file append, 40 bytes before | 20 bytes | blocked | exited 70 | 70 | 40 | 0 |
| real | file offset0, 100 bytes before | 20 bytes | default | exited 70 | 70 | 100 | 20 |
| real | file offset0, 100 bytes before | 20 bytes | ignored | exited 70 | 70 | 100 | 20 |
| real | file offset0, 100 bytes before | 20 bytes | blocked | exited 70 | 70 | 100 | 20 |
| real | devnull | none | default | exited 70 | 70 | - | 0 |
| real | devnull | none | ignored | exited 70 | 70 | - | 0 |
| real | devnull | none | blocked | exited 70 | 70 | - | 0 |
| real | devnull | 0 bytes | default | exited 70 | 70 | - | 0 |
| real | devnull | 0 bytes | ignored | exited 70 | 70 | - | 0 |
| real | devnull | 0 bytes | blocked | exited 70 | 70 | - | 0 |
| real | devfull | none | default | exited 70 | 70 | - | 0 |
| real | devfull | none | ignored | exited 70 | 70 | - | 0 |
| real | devfull | none | blocked | exited 70 | 70 | - | 0 |
| real | devfull | 0 bytes | default | exited 70 | 70 | - | 0 |
| real | devfull | 0 bytes | ignored | exited 70 | 70 | - | 0 |
| real | devfull | 0 bytes | blocked | exited 70 | 70 | - | 0 |
| real | pipe | none | default | exited 70 | 70 | - | 31 |
| real | pipe | none | ignored | exited 70 | 70 | - | 31 |
| real | pipe | none | blocked | exited 70 | 70 | - | 31 |
| real | pipe | 0 bytes | default | exited 70 | 70 | - | 31 |
| real | pipe | 0 bytes | ignored | exited 70 | 70 | - | 31 |
| real | pipe | 0 bytes | blocked | exited 70 | 70 | - | 31 |
| real | pty | none | default | exited 70 | 70 | - | 32 |
| real | pty | none | ignored | exited 70 | 70 | - | 32 |
| real | pty | none | blocked | exited 70 | 70 | - | 32 |
| real | pty | 0 bytes | default | exited 70 | 70 | - | 32 |
| real | pty | 0 bytes | ignored | exited 70 | 70 | - | 32 |
| real | pty | 0 bytes | blocked | exited 70 | 70 | - | 32 |
| real | closed | none | default | exited 70 | 70 | - | 0 |
| real | closed | none | ignored | exited 70 | 70 | - | 0 |
| real | closed | none | blocked | exited 70 | 70 | - | 0 |
| real | closed | 0 bytes | default | exited 70 | 70 | - | 0 |
| real | closed | 0 bytes | ignored | exited 70 | 70 | - | 0 |
| real | closed | 0 bytes | blocked | exited 70 | 70 | - | 0 |
| real | brokenpipe | none | default | exited 70 | 70 | - | 0 |
| real | brokenpipe | none | ignored | exited 70 | 70 | - | 0 |
| real | brokenpipe | none | blocked | exited 70 | 70 | - | 0 |
| real | brokenpipe | 0 bytes | default | exited 70 | 70 | - | 0 |
| real | brokenpipe | 0 bytes | ignored | exited 70 | 70 | - | 0 |
| real | brokenpipe | 0 bytes | blocked | exited 70 | 70 | - | 0 |
| real | brokensocket | none | default | exited 70 | 70 | - | 0 |
| real | brokensocket | none | ignored | exited 70 | 70 | - | 0 |
| real | brokensocket | none | blocked | exited 70 | 70 | - | 0 |
| real | brokensocket | 0 bytes | default | exited 70 | 70 | - | 0 |
| real | brokensocket | 0 bytes | ignored | exited 70 | 70 | - | 0 |
| real | brokensocket | 0 bytes | blocked | exited 70 | 70 | - | 0 |
| option1 | file trunc, 0 bytes before | none | default | exited 70 | 70 | 31 | 31 |
| option1 | file trunc, 0 bytes before | none | ignored | exited 70 | 70 | 31 | 31 |
| option1 | file trunc, 0 bytes before | none | blocked | exited 70 | 70 | 31 | 31 |
| option1 | file trunc, 0 bytes before | 0 bytes | default | exited 70 | 70 | 0 | 0 |
| option1 | file trunc, 0 bytes before | 0 bytes | ignored | exited 70 | 70 | 0 | 0 |
| option1 | file trunc, 0 bytes before | 0 bytes | blocked | exited 70 | 70 | 0 | 0 |
| option1 | file trunc, 0 bytes before | 10 bytes | default | exited 70 | 70 | 10 | 10 |
| option1 | file trunc, 0 bytes before | 10 bytes | ignored | exited 70 | 70 | 10 | 10 |
| option1 | file trunc, 0 bytes before | 10 bytes | blocked | exited 70 | 70 | 10 | 10 |
| option1 | file trunc, 0 bytes before | 30 bytes | default | exited 70 | 70 | 30 | 30 |
| option1 | file trunc, 0 bytes before | 30 bytes | ignored | exited 70 | 70 | 30 | 30 |
| option1 | file trunc, 0 bytes before | 30 bytes | blocked | exited 70 | 70 | 30 | 30 |
| option1 | file trunc, 0 bytes before | 31 bytes | default | exited 70 | 70 | 31 | 31 |
| option1 | file trunc, 0 bytes before | 31 bytes | ignored | exited 70 | 70 | 31 | 31 |
| option1 | file trunc, 0 bytes before | 31 bytes | blocked | exited 70 | 70 | 31 | 31 |
| option1 | file append, 20 bytes before | 20 bytes | default | exited 70 | 70 | 20 | 0 |
| option1 | file append, 20 bytes before | 20 bytes | ignored | exited 70 | 70 | 20 | 0 |
| option1 | file append, 20 bytes before | 20 bytes | blocked | exited 70 | 70 | 20 | 0 |
| option1 | file append, 20 bytes before | 25 bytes | default | exited 70 | 70 | 25 | 5 |
| option1 | file append, 20 bytes before | 25 bytes | ignored | exited 70 | 70 | 25 | 5 |
| option1 | file append, 20 bytes before | 25 bytes | blocked | exited 70 | 70 | 25 | 5 |
| option1 | file append, 40 bytes before | 20 bytes | default | exited 70 | 70 | 40 | 0 |
| option1 | file append, 40 bytes before | 20 bytes | ignored | exited 70 | 70 | 40 | 0 |
| option1 | file append, 40 bytes before | 20 bytes | blocked | exited 70 | 70 | 40 | 0 |
| option1 | file offset0, 100 bytes before | 20 bytes | default | exited 70 | 70 | 100 | 20 |
| option1 | file offset0, 100 bytes before | 20 bytes | ignored | exited 70 | 70 | 100 | 20 |
| option1 | file offset0, 100 bytes before | 20 bytes | blocked | exited 70 | 70 | 100 | 20 |
| option1 | devnull | none | default | exited 70 | 70 | - | 0 |
| option1 | devnull | none | ignored | exited 70 | 70 | - | 0 |
| option1 | devnull | none | blocked | exited 70 | 70 | - | 0 |
| option1 | devnull | 0 bytes | default | exited 70 | 70 | - | 0 |
| option1 | devnull | 0 bytes | ignored | exited 70 | 70 | - | 0 |
| option1 | devnull | 0 bytes | blocked | exited 70 | 70 | - | 0 |
| option1 | devfull | none | default | exited 70 | 70 | - | 0 |
| option1 | devfull | none | ignored | exited 70 | 70 | - | 0 |
| option1 | devfull | none | blocked | exited 70 | 70 | - | 0 |
| option1 | devfull | 0 bytes | default | exited 70 | 70 | - | 0 |
| option1 | devfull | 0 bytes | ignored | exited 70 | 70 | - | 0 |
| option1 | devfull | 0 bytes | blocked | exited 70 | 70 | - | 0 |
| option1 | pipe | none | default | exited 70 | 70 | - | 31 |
| option1 | pipe | none | ignored | exited 70 | 70 | - | 31 |
| option1 | pipe | none | blocked | exited 70 | 70 | - | 31 |
| option1 | pipe | 0 bytes | default | exited 70 | 70 | - | 31 |
| option1 | pipe | 0 bytes | ignored | exited 70 | 70 | - | 31 |
| option1 | pipe | 0 bytes | blocked | exited 70 | 70 | - | 31 |
| option1 | pty | none | default | exited 70 | 70 | - | 32 |
| option1 | pty | none | ignored | exited 70 | 70 | - | 32 |
| option1 | pty | none | blocked | exited 70 | 70 | - | 32 |
| option1 | pty | 0 bytes | default | exited 70 | 70 | - | 32 |
| option1 | pty | 0 bytes | ignored | exited 70 | 70 | - | 32 |
| option1 | pty | 0 bytes | blocked | exited 70 | 70 | - | 32 |
| option1 | closed | none | default | exited 70 | 70 | - | 0 |
| option1 | closed | none | ignored | exited 70 | 70 | - | 0 |
| option1 | closed | none | blocked | exited 70 | 70 | - | 0 |
| option1 | closed | 0 bytes | default | exited 70 | 70 | - | 0 |
| option1 | closed | 0 bytes | ignored | exited 70 | 70 | - | 0 |
| option1 | closed | 0 bytes | blocked | exited 70 | 70 | - | 0 |
| option1 | brokenpipe | none | default | exited 70 | 70 | - | 0 |
| option1 | brokenpipe | none | ignored | exited 70 | 70 | - | 0 |
| option1 | brokenpipe | none | blocked | exited 70 | 70 | - | 0 |
| option1 | brokenpipe | 0 bytes | default | exited 70 | 70 | - | 0 |
| option1 | brokenpipe | 0 bytes | ignored | exited 70 | 70 | - | 0 |
| option1 | brokenpipe | 0 bytes | blocked | exited 70 | 70 | - | 0 |
| option1 | brokensocket | none | default | exited 70 | 70 | - | 0 |
| option1 | brokensocket | none | ignored | exited 70 | 70 | - | 0 |
| option1 | brokensocket | none | blocked | exited 70 | 70 | - | 0 |
| option1 | brokensocket | 0 bytes | default | exited 70 | 70 | - | 0 |
| option1 | brokensocket | 0 bytes | ignored | exited 70 | 70 | - | 0 |
| option1 | brokensocket | 0 bytes | blocked | exited 70 | 70 | - | 0 |

## R7: the texts applied to a copy of the specification (`apply-texts.py`), with the texts of the revision after the review of pull request #110
```text
== y1
in the record verbatim: True: 1. blocks SIGPIPE and SIGXFSZ with one `rt_sigprocmask`, ignoring the 
in the record verbatim: True: It is 70 as well when a limit on the size of the files a process may w
in the record verbatim: True: A signal the trap does not block can still end the process, and the st
in the record verbatim: True: Such a signal can come from another process, from the terminal or from
in the record verbatim: True: A filter on system calls can end the process too (Y1).
1 occurrence(s) of: 1. blocks SIGPIPE with `rt_sigprocmask`, ignoring the result;
1 occurrence(s) of: The status is 70 whether standard error is open, closed, or a pipe who
1 occurrence(s) of: The guarantee holds once the `write` returns: the write is blocking, s
1 occurrence(s) of: the Claude coordinator for ADR-0009, ADR-0010 and ADR-0012.
1 occurrence(s) of: Decision records: ADR-0002 to ADR-0006, ADR-0008 to ADR-0010 and ADR-0
diff exit 1 (1 means differences)
10
== option2
in the record verbatim: True: The status is 70 whether standard error is open, closed, or a pipe who
in the record verbatim: True: Under a limit on the size of the files a process may write (`RLIMIT_FS
in the record verbatim: True: This is the rule of section 5.2 for a trap, except for what section 5.
in the record verbatim: True: A signal the trap does not block can still end the process, and the st
in the record verbatim: True: Such a signal can come from another process, from the terminal or from
in the record verbatim: True: A filter on system calls can end the process too (Y1).
1 occurrence(s) of: The status is 70 whether standard error is open, closed, or a pipe who
1 occurrence(s) of: The guarantee holds once the `write` returns: the write is blocking, s
1 occurrence(s) of: This is the rule of section 5.2 for a trap.
1 occurrence(s) of: the Claude coordinator for ADR-0009, ADR-0010 and ADR-0012.
1 occurrence(s) of: Decision records: ADR-0002 to ADR-0006, ADR-0008 to ADR-0010 and ADR-0
diff exit 1 (1 means differences)
12
```

Y1's diff (`diff -u` of the specification at the revision above and the copy):
```text
--- docs/specification/language-v0.1.md	2026-12-18 17:33:34.366606785 -0600
+++ spec-y1.md	2026-12-18 18:14:46.923171455 -0600
@@ -1,8 +1,8 @@
 # Vertex language v0.1 — bootstrap specification
 
 Status: Accepted for the v0.1 bootstrap compiler.
-Decision authority: the delegation in GOVERNANCE.md as it stood when each record was accepted: Claude and ChatGPT for ADR-0002 to ADR-0006 and ADR-0008, the Claude coordinator for ADR-0009, ADR-0010 and ADR-0012. Each record names its own.
-Decision records: ADR-0002 to ADR-0006, ADR-0008 to ADR-0010 and ADR-0012 in `docs/decisions/`.
+Decision authority: the delegation in GOVERNANCE.md as it stood when each record was accepted: Claude and ChatGPT for ADR-0002 to ADR-0006 and ADR-0008, the Claude coordinator for ADR-0009, ADR-0010, ADR-0012 and ADR-0014. Each record names its own.
+Decision records: ADR-0002 to ADR-0006, ADR-0008 to ADR-0010, ADR-0012 and ADR-0014 in `docs/decisions/`.
 
 This document and `grammar.ebnf` are normative.
 Each rule names the ADR decision it comes from, for example (D1) or (S5); the ADRs hold the reasoning and the rejected alternatives.
@@ -251,13 +251,17 @@
 
 A trap does three things and nothing else (T1):
 
-1. blocks SIGPIPE with `rt_sigprocmask`, ignoring the result;
+1. blocks SIGPIPE and SIGXFSZ with one `rt_sigprocmask`, ignoring the result;
 2. makes one `write` of the message line to file descriptor 2, ignoring the result, including a short write;
 3. terminates the process with `exit_group(70)`.
 
 The exit status is the guarantee and the message is best effort.
 The status is 70 whether standard error is open, closed, or a pipe whose reader has gone; in the last two cases no message appears.
+It is 70 as well when a limit on the size of the files a process may write (`RLIMIT_FSIZE`, which `ulimit -f` sets) stops the write to standard error short of the whole message: the part before the limit appears, and nothing when the write would start at or past the limit (Y1).
 The guarantee holds once the `write` returns: the write is blocking, so a trap waits as long as any write to standard error would.
+A signal the trap does not block can still end the process, and the status is then not specified.
+Such a signal can come from another process, from the terminal or from the kernel, for example SIGKILL from the out-of-memory killer, SIGXCPU at a limit on processor time, or a timer set before the program started; or the write can raise it because a process asked the system to signal the program when what it writes to changes, as `O_ASYNC` with `F_SETOWN` does.
+A filter on system calls can end the process too (Y1).
 
 The messages are `vertex: trap: division by zero` and `vertex: trap: integer overflow in division`, each followed by a newline (T2).
 They carry no source location in v0.1.
```

## R8: standard error the master of the program's own controlling terminal (`class.py ptmx`, by `run-review.sh`)

ISIG on, INTR set to `v`, the message's first byte. The case was found by the reviewer agent of pull request #110; these runs are the record's own. The outcome depends on timing: 70 when the program exits before the terminal's signal comes, SIGINT when the signal comes first.

On an idle machine, 50 runs each (`run-review.sh`):
```text
real|master of its controlling terminal, ISIG, VINTR v|exited 70: 50 of 50
option1|master of its controlling terminal, ISIG, VINTR v|exited 70: 50 of 50
option3|master of its controlling terminal, ISIG, VINTR v|exited 70: 50 of 50
shell-writes-v-then-sleeps|master of its controlling terminal, ISIG, VINTR v|killed by SIGINT (130 from a shell): 50 of 50
```

Under CPU load, 300 runs each, after the second review of pull request #110 (`capped sh run-load.sh <evidence> 22 300`: 22 busy loops, one for each processor, killed when the runs end; 9 s in all):
```text
real|master of its controlling terminal, ISIG, VINTR v|exited 70: 189 of 300; killed by SIGINT (130 from a shell): 111 of 300
option1|master of its controlling terminal, ISIG, VINTR v|exited 70: 197 of 300; killed by SIGINT (130 from a shell): 103 of 300
option3|master of its controlling terminal, ISIG, VINTR v|exited 70: 300 of 300
```

## R9: an interval timer set before `execve` (`class.py timer`, by `run-review.sh`)
```text
real|inherited interval timer|ITIMER_REAL of 0.5 s set before execve, pipe full (65536 bytes); within 2 s: killed by SIGALRM (142 from a shell)
option1|inherited interval timer|ITIMER_REAL of 0.5 s set before execve, pipe full (65536 bytes); within 2 s: killed by SIGALRM (142 from a shell)
option3|inherited interval timer|ITIMER_REAL of 0.5 s set before execve, pipe full (65536 bytes); within 2 s: still there, state S, in system call 1; pipe drained: exited 70
```

## R10: CPython at start-up, and its uncaught error under a limit on file size (`run-review.sh`)
```text
CPython at start-up: SigBlk: 0000000000000000 SigIgn: 0000000001001000
python3 -c '1/0' 2>e, limit none: status 1 ; e is 126 bytes
python3 -c '1/0' 2>e, limit 0: status 120 ; e is 0 bytes
```

## For the acceptance (VTX-028's second step): R11, R12, R7 again, and the checks

The programs: `trap`, from `fn main() -> i64 { return 1 / 0 }`, and `overflow`, from `fn main() -> i64 { return (-9223372036854775807 - 1) / -1 }`, each made by `capped <evidence>/bin/vertex build`, the command of `576d2f4` (nothing under `compiler/` or `tools/` differs at `f6abea0`). `trap` is the same file as `<evidence>/bin/trap` (`cmp`); `overflow` is 630 bytes. Their last 225 bytes, the routine and its data, are the same (`cmp`). Linux 7.0.0-48-generic; `RLIMIT_CORE` 0 in the shell, and left so.

```text
5ec136d80c97fd7bf7bde8fb8cd535736335f8731f0d3a53918e071c0ca3686f  trap
5a5c8392a36b0647132dd90d8e2a4f7565012b8c07d51bf0075030d13733aa66  overflow
```

### The bytes after `exit_group`'s call

`objdump -D -b binary -m i386:x86-64 --start-address=451 --stop-address=481 trap` (GNU objdump 2.46). Offsets are the file's, in hex; R is 0x14a, so 0x1c3 is R+121 and 0x1d9 is R+143. The LOAD segment is the whole file, 0x22b bytes at 0x400000, `R E` (`readelf -l`).

```text
 1c3:	48 b8 e7 00 00 00 00 	movabs $0xe7,%rax
 1ca:	00 00 00 
 1cd:	48 bf 46 00 00 00 00 	movabs $0x46,%rdi
 1d4:	00 00 00 
 1d7:	0f 05                	syscall
 1d9:	76 65                	jbe    0x240
 1db:	72 74                	jb     0x251
```

0x240 is R+246, 21 bytes past the end of the file.

### R11: a filter on system calls (`accept-runs.py seccomp`, then `fault`)

`capped /usr/bin/python3 -I accept-runs.py seccomp real-by-zero=trap real-overflow=overflow`; standard error a pipe the driver reads, or one whose reader has gone:

```text
real-by-zero	no filter	exited 70	31 b'vertex: trap: division by zero\n'
real-by-zero	exit_group answered EPERM	killed by SIGSEGV (139 from a shell)	31 b'vertex: trap: division by zero\n'
real-by-zero	write answered EPERM	exited 70	0 b''
real-by-zero	rt_sigprocmask answered EPERM, reader gone	killed by SIGPIPE (141 from a shell)	0 b''
real-by-zero	write answered KILL_PROCESS	killed by SIGSYS (159 from a shell)	0 b''
real-by-zero	write answered TRAP	killed by SIGSYS (159 from a shell)	0 b''
real-overflow	no filter	exited 70	43 b'vertex: trap: integer overflow in division\n'
real-overflow	exit_group answered EPERM	killed by SIGSEGV (139 from a shell)	43 b'vertex: trap: integer overflow in division\n'
real-overflow	write answered EPERM	exited 70	0 b''
real-overflow	rt_sigprocmask answered EPERM, reader gone	killed by SIGPIPE (141 from a shell)	0 b''
real-overflow	write answered KILL_PROCESS	killed by SIGSYS (159 from a shell)	0 b''
real-overflow	write answered TRAP	killed by SIGSYS (159 from a shell)	0 b''
```

`capped strace -f -qq -e trace=execve,rt_sigprocmask,write,exit_group,prctl python3 -I accept-runs.py seccomp real-by-zero=trap`, the program's lines in the case of `exit_group` answered with EPERM:

```text
execve(".../trap", [...], ...) = 0
rt_sigprocmask(SIG_BLOCK, [PIPE], NULL, 8) = 0
write(2, "vertex: trap: division by zero\n", 31) = 31
exit_group(70)                  = -1 EPERM (Operation not permitted)
--- SIGSEGV {si_signo=SIGSEGV, si_code=SEGV_MAPERR, si_addr=0xffffffffffffffff} ---
+++ killed by SIGSEGV +++
```

`capped /usr/bin/python3 -I accept-runs.py fault real-by-zero=trap real-overflow=overflow`, the same case traced (PTRACE_TRACEME), the registers at the SIGSEGV stop:

```text
real-by-zero	stopped by SIGSEGV	RIP 0x400240 = R+246 (file offset 576 of 555)	RAX 0xffffffffffffffff	ZF 1 CF 0	31 bytes written
real-overflow	stopped by SIGSEGV	RIP 0x40028b = R+246 (file offset 651 of 630)	RAX 0xffffffffffffffff	ZF 1 CF 0	43 bytes written
```

Each outcome is the one the script's description gives as expected, written before the runs. `fault` was added after the first run, whose fault address alone did not show where the processor was.

### R12: a new terminal's characters (`accept-runs.py ttychars`)

```text
VINTR	3 (0x03)	in a message: no
VQUIT	28 (0x1c)	in a message: no
VSUSP	26 (0x1a)	in a message: no
```

### R7 again, on the texts put forward for acceptance

`apply-texts.py <specification at f6abea0> <record> y1|option3|option2 <copy>`: for each, every new text is a quoted line of the record and every old text and anchor occurs once; the diffs are 13, 13 and 12 lines marked `-` or `+`. The copy for `y1` and the specification as the revision changes it are the same, byte for byte (`cmp`). The `y1` diff, from the specification at `f6abea0`:

```text
@@ -1,8 +1,8 @@
-Decision authority: […] the Claude coordinator for ADR-0009, ADR-0010 and ADR-0012. Each record names its own.
-Decision records: ADR-0002 to ADR-0006, ADR-0008 to ADR-0010 and ADR-0012 in `docs/decisions/`.
+Decision authority: […] the Claude coordinator for ADR-0009, ADR-0010, ADR-0012 and ADR-0014. Each record names its own.
+Decision records: ADR-0002 to ADR-0006, ADR-0008 to ADR-0010, ADR-0012 and ADR-0014 in `docs/decisions/`.
@@ -249,15 +249,20 @@
-A trap does three things and nothing else (T1):
+A trap does three things and nothing else (T1, Y1):
-1. blocks SIGPIPE with `rt_sigprocmask`, ignoring the result;
+1. blocks SIGPIPE and SIGXFSZ with one `rt_sigprocmask`, ignoring the result;
+It is 70 as well under a limit on the size of the files a process may write (`RLIMIT_FSIZE`, which `ulimit -f` sets).
+Where the limit applies to standard error, it caps how much of the message can be written: at most the part before the limit, and nothing when the write would start at or past it (Y1).
+A signal that is not blocked when it arrives can still end the process, SIGPIPE and SIGXFSZ among them when they arrive before step 1, and the status is then not specified.
+Such a signal can come from another process, from the terminal or from the kernel, for example SIGKILL from the out-of-memory killer, SIGXCPU at a limit on processor time, or a timer set before the program started; or the write can raise it because a process asked the system to signal the program when what it writes to changes, as `O_ASYNC` with `F_SETOWN` does.
+The status is not specified either when a filter on system calls acts on the trap's calls (Y1).
```

(Context lines left out, and the header's unchanged words shown as `[…]`.)

### The checks written before the texts changed (`accept-checks.py`)

`python3 -I accept-checks.py <specification at f6abea0> <specification> <record> <handoff>`. Committed first, as `86ce744`, and run then on the texts of `f6abea0`: 41 checks, 32 failed, each one a point's answer not yet written; the 9 that passed are checks that hold before and after: that something stays as it is, or that a phrase is absent from the specification, as the three phrases of Y1's earlier text were, never having been applied. On the revision that puts Y1 forward every check passes; the handoff gives the run. One check was corrected after its first run on the changed texts, as the script says where: it compared the title's section whole, and the header lies in it, so the header's intended change failed "nothing changes outside the header and section 5.2". The title's section is now compared without lines 4 and 5, and a check that only those two lines change there was added.

## For the reports on `f955397` (pull request #111): the checks extended, R111-2 reproduced, R7 again

### The checks, extended before the texts changed again

`accept-checks.py` was extended for R111-1, R111-2 and the guardian agent's points on `f955397`, and committed as `7077b0a` before any text changed. One earlier expectation changed with it: section 5.2's filter sentence is now expected to say "keeps one of the trap's calls from being executed, or ends or signals the process at one of them", and "acts on the trap's calls" to be gone from the specification and from the record outside "Review". Run on the texts of `f955397`: 59 checks, 17 failed, each a fix owed, and 42 passed. On the revision that answers the reports: 59 checks, 0 failed. No check was changed after `7077b0a`; one sentence of the record was worded so that the check written for it reads it ("which is not a withdrawal").

### R111-2, reproduced

`f955397`'s `apply-texts.py`, run with `f955397`'s record on the specification at `f6abea0` (`option2`): the copy's section 5.2 holds both lines below, so option 2's text said SIGXFSZ is blocked from step 1 on, where its item 1 blocks SIGPIPE alone.

```text
1. blocks SIGPIPE with `rt_sigprocmask`, ignoring the result;
A signal that is not blocked when it arrives can still end the process, SIGPIPE and SIGXFSZ among them when they arrive before step 1, and the status is then not specified.
```

### R7 again, on the revision that answers the reports

`apply-texts.py <specification at f6abea0> <record> y1|option3|option2 <copy>`: exit 0 for each; the diffs are 13, 13 and 12 lines marked `-` or `+`, as before. The copy for `y1` and the specification as this revision changes it are the same, byte for byte (`cmp`). The `y1` diff differs from the one above in its last line only:

```text
+The status is not specified either when a filter on system calls keeps one of the trap's calls from being executed, or ends or signals the process at one of them (Y1).
```

Option 2's copy now carries its own third text, with SIGPIPE alone and "(ADR-0014)":

```text
+A signal that is not blocked when it arrives can still end the process, SIGPIPE among them when it arrives before step 1, and the status is then not specified.
+The status is not specified either when a filter on system calls keeps one of the trap's calls from being executed, or ends or signals the process at one of them (ADR-0014).
```

### The manual pages read for the filter sentence (not run)

seccomp(2): `SECCOMP_RET_ALLOW` "results in the system call being executed", and `SECCOMP_RET_LOG` "results in the system call being executed after the filter return action is logged". seccomp_unotify(2): with a spoofed return, "the kernel does not execute the target's system call, instead causing the system call to return a spoofed value", which may be a success; `SECCOMP_USER_NOTIF_FLAG_CONTINUE` lets the call be executed. man-pages 6.17, this host.

### The middle mask's set (computed, not run)

Every signal from 1 to 64 except SIGHUP, SIGINT, SIGQUIT, SIGTERM, SIGCONT, SIGTSTP, SIGTTIN and SIGTTOU (1, 2, 3, 15, 18, 20, 21, 22), as the eight bytes at R+217: `f8 bf c5 ff ff ff ff ff` (bit `n - 1` for signal `n`, computed with Python's `signal` numbers on this host).

## For the coordinator's request on `0166590`: R13, a signal sent as the write returns, and R11 on stand-ins

### The stand-ins (`accept-runs.py standins`)

Each differs from the real output only in the signal set, the file's last eight bytes (R+217 to R+224), and the script writes nothing unless those bytes are today's set, `00 10 00 00 00 00 00 00`:

```text
real-by-zero-y1  set 00 10 00 01 00 00 00 00  SHA-256 ad43c21b5097d914844d8010903fc864f286f0d99cc4781d54bdf57a9f1c9879
real-by-zero-middle  set f8 bf c5 ff ff ff ff ff  SHA-256 c9569d8a7af7cc6570cd0696f4ff7adc54fd8136c6876981bd40f12d7d158d7a
real-by-zero-all  set ff ff ff ff ff ff ff ff  SHA-256 520d131967166057c21d347926f050e3d364fcce22c3c30c1b566cd446ab3970
real-overflow-y1  set 00 10 00 01 00 00 00 00  SHA-256 85ca27e6a0a59cf7dffc8c439be891d3de713cf890e546d13d8f073702fe326d
real-overflow-middle  set f8 bf c5 ff ff ff ff ff  SHA-256 202a13009cfab86a03e33990ec74560b1affbcb277d652a93f4da9bb684c95e6
real-overflow-all  set ff ff ff ff ff ff ff ff  SHA-256 86be80cb2fc9747ffa102925891122658892d461236fa4b4996229336b696dfa
```

(`real-by-zero` is the trap of `1 / 0`, 555 bytes; `real-overflow` the trap of the overflowing division, 630 bytes; the folder is the scratch folder's `r13/`.)

### R13: each signal sent at the write's return (`accept-runs.py window`)

`capped /usr/bin/python3 -I accept-runs.py window real-by-zero=$E/trap by-zero-y1=… by-zero-middle=… by-zero-all=… real-overflow=$E/overflow overflow-y1=… overflow-middle=… overflow-all=…`, exit 0, 104 lines. The program is traced until its write's syscall-exit-stop, the signal is sent with `kill`, and the program is let go. Both traps gave the same outcome in every case, and wrote the whole message in every case (31 and 43 bytes). The outcomes, for both traps:

| Signal sent | Today's output | Y1's set | The middle mask | Every signal (option 3) |
| --- | --- | --- | --- | --- |
| no signal | exited 70 | exited 70 | exited 70 | exited 70 |
| SIGTERM | killed, 143 | killed, 143 | killed, 143 | exited 70 |
| SIGINT | killed, 130 | killed, 130 | killed, 130 | exited 70 |
| SIGQUIT | killed, 131 | killed, 131 | killed, 131 | exited 70 |
| SIGHUP | killed, 129 | killed, 129 | killed, 129 | exited 70 |
| SIGXCPU | killed, 152 | killed, 152 | exited 70 | exited 70 |
| SIGALRM | killed, 142 | killed, 142 | exited 70 | exited 70 |
| SIGVTALRM | killed, 154 | killed, 154 | exited 70 | exited 70 |
| SIGPROF | killed, 155 | killed, 155 | exited 70 | exited 70 |
| SIGIO | killed, 157 | killed, 157 | exited 70 | exited 70 |
| SIGUSR1 | killed, 138 | killed, 138 | exited 70 | exited 70 |
| SIGUSR2 | killed, 140 | killed, 140 | exited 70 | exited 70 |
| SIGKILL | killed, 137 | killed, 137 | killed, 137 | killed, 137 |

As written in the script's description before the run: today's set and Y1's ended by every signal; option 3 70 for all but SIGKILL; the middle mask ended by SIGHUP, SIGINT, SIGQUIT, SIGTERM and SIGKILL, 70 for the rest. `pgrep` afterwards: no program left running.

### R11 on the stand-ins (`accept-runs.py seccomp`)

`capped /usr/bin/python3 -I accept-runs.py seccomp` on the six stand-ins, exit 0: for each set and both traps, the outcomes R11 gave for the real output, so a filter's outcome does not depend on the set:

```text
no filter                                     exited 70
exit_group answered EPERM                     killed by SIGSEGV (139 from a shell)
write answered EPERM                          exited 70
rt_sigprocmask answered EPERM, reader gone    killed by SIGPIPE (141 from a shell)
write answered KILL_PROCESS                   killed by SIGSYS (159 from a shell)
write answered TRAP                           killed by SIGSYS (159 from a shell)
```

### The checks for the request (`accept-checks.py`, "#0166590")

Written and run on the texts of `0166590` before they changed: 75 checks, 14 failed, each a fix owed, and 61 passed, among them the check that the middle mask's bytes in the record are the ones the script computes from the signal numbers, and that the specification does not name a tracer. Committed with the texts, in one commit, as the coordinator asked.

## For the implementing step (VTX-028's third step): the tests before and after, the mutation check, the second computation, and R14

Branch `feat/VTX-028-trap-mask` from `54e2c4c`. `6fa6c0b` adds the tests alone; `0c7b7d2` changes the routine, with the golden listing. Every run went through `orchestration/capped` of the worktree, written `capped`. The full outputs are in `<evidence>/code/`, numbered as below, with what was expected written before each run (`04-mutation-expected.txt`, `06-second-computation-expected.txt`).

### The tests, before and after the change (`01`, `02`, `03`)

`capped cargo test -p vertex-compiler --lib --locked codegen::elf::end_to_end::traps` at `6fa6c0b`, the routine blocking SIGPIPE alone: 15 passed, 3 failed, the three named `regression_…`. Each failed with every program, for both messages; the first, condensed (`err` held 512 bytes of filler before the run; the other two held 0 and 513):

```text
3 of 3 programs did not exit 70 with err as it was:
"fn main() -> i64 {\nreturn 1 / 0\n}" by `ulimit -f 1; exec "$0" 2>>err`, err holding 512 bytes before: Run { status: None, signal: Some(25), timed_out: false, stdout: [], stderr: [] }, err holds 512 bytes: 512 of filler, then ""
"fn main() -> i64 {\nreturn 1 % 0\n}" by […]: Run { status: None, signal: Some(25), […] }, err holds 512 bytes: 512 of filler, then ""
"fn main() -> i64 {\nreturn (-9223372036854775807 - 1) / -1\n}" by […]: Run { status: None, signal: Some(25), […] }, err holds 512 bytes: 512 of filler, then ""
```

Every `control_…` test passed there. The golden listing's set typed as `00 10 00 01 00 00 00 00` before the code changed: `capped cargo test … codegen::x86_64::golden`, 4 failed, the four listings that include the routine. At `0c7b7d2`: `capped cargo test … codegen::`, 89 passed, 1 ignored (`measure_generation`, a measurement), the three regressions and every control among them. `codegen::elf::end_to_end` five times more: 48 passed each time.

### The mutation check (`05`)

`docs/handoffs/evidence/VTX-028-mutations.json`, eleven mutations of the changed lines of `runtime.rs`, run in a scratch worktree detached at `0c7b7d2`: `capped /usr/bin/python3 -I orchestration/mutate.py --list VTX-028-mutations.json`, the compiler's unit tests (run A), and the same with `--filter codegen::elf::end_to_end::traps`, the generated program's tests alone (run B).

```text
mutation                                    A         B
the set lacks SIGXFSZ, as before the change caught    caught
the set lacks SIGPIPE                       caught    caught
SIGXFSZ is 24, SIGXCPU                      caught    caught
SIGXFSZ is 26, SIGVTALRM                    caught    caught
SIGPIPE is 12, SIGUSR2                      caught    caught
SIGPIPE is 14, SIGALRM                      caught    caught
signal n at bit n, not n - 1                caught    caught
the two bits joined with and, an empty set  caught    caught
the set written big-endian                  caught    caught
the set is every signal, option 3           caught    SURVIVED
SIGTTOU added to the set, option 4          caught    SURVIVED
A: 11 caught, 0 survived, 0 not applying or not compiling, of 11 run at 0c7b7d2
B: 9 caught, 2 survived, 0 not applying or not compiling, of 11 run at 0c7b7d2
```

As written before the runs.

### The second computation (`07` to `10`)

The command of `0c7b7d2` built (`capped cargo build --locked -p vertex-cli`), and with it `trap` (555 bytes) and `overflow` (630 bytes) from the sources above; `trap-576d2f4` and `overflow-576d2f4` built the same way by `<evidence>/bin/vertex`, the command of `576d2f4` (nothing under `compiler/` differs at `54e2c4c`, `git diff --stat`). `trap-576d2f4` is `<evidence>/bin/trap` (`cmp`), and `overflow-576d2f4` is the `overflow` of R11 (SHA-256 `5a5c8392…`).

```text
ad43c21b5097d914844d8010903fc864f286f0d99cc4781d54bdf57a9f1c9879  trap
85ca27e6a0a59cf7dffc8c439be891d3de713cf890e546d13d8f073702fe326d  overflow
```

- `cmp trap <evidence>/bin/trap-pipe-xfsz`: identical. The option 1 stand-in, made from the bytes on 2026-12-18 by `VTX-028-make-standins.py`, is byte for byte what the compiler now generates. `cmp -l <evidence>/bin/trap trap`: `551 0 1`, one byte.
- `capped /usr/bin/python3 -I VTX-028-code-runs.py set --old by-zero=trap,old:trap-576d2f4 overflow=overflow,old:overflow-576d2f4`, the set computed from CPython's signal numbers:

  ```text
  signal.SIGPIPE 13, signal.SIGXFSZ 25: the set 00 10 00 01 00 00 00 00
  by-zero	555 bytes, R at file offset 330	R+217: 00 10 00 01 00 00 00 00	as computed
  by-zero	differs from the old output at file offset 550 (R+220): 00 to 01
  overflow	630 bytes, R at file offset 405	R+217: 00 10 00 01 00 00 00 00	as computed
  overflow	differs from the old output at file offset 625 (R+220): 00 to 01
  ```

- `objdump -D -b binary -m i386:x86-64 -M intel --start-address=374 --stop-address=473 trap`, R+44 to R+143, against section 5.2's three steps:

  ```text
  176: movabs rax,0xe        rt_sigprocmask
  180: movabs rdi,0x0        SIG_BLOCK
  18a: lea rsi,[rip+0x92]    # 0x223, R+217, the set
  191: movabs rdx,0x0        no old set
  19b: movabs r10,0x8        eight bytes
  1a5: syscall               step 1
  1a7: movabs rax,0x1        write
  1b1: movabs rdi,0x2        standard error
  1bb: mov rsi,r8            the message
  1be: mov rdx,r9            its length
  1c1: syscall               step 2
  1c3: movabs rax,0xe7       exit_group
  1cd: movabs rdi,0x46       70
  1d7: syscall               step 3
  ```

  `od -A d -t x1 -j 547 -N 8 trap`: `00 10 00 01 00 00 00 00`.

- `capped strace -f -qq -e trace=execve,rt_sigprocmask,write,exit_group prlimit --fsize=0 ./trap 2>e-trap`, the program's lines after its `execve`:

  ```text
  trap:              rt_sigprocmask(SIG_BLOCK, [PIPE XFSZ], NULL, 8) = 0
                     write(2, "vertex: trap: division by zero\n", 31) = -1 EFBIG (File too large)
                     exit_group(70)                  = ?
  trap-576d2f4:      rt_sigprocmask(SIG_BLOCK, [PIPE], NULL, 8) = 0
                     write(2, "vertex: trap: division by zero\n", 31) = -1 EFBIG (File too large)
                     --- SIGXFSZ {si_signo=SIGXFSZ, si_code=SI_USER, ...} ---
                     +++ killed by SIGXFSZ +++
  overflow:          rt_sigprocmask(SIG_BLOCK, [PIPE XFSZ], NULL, 8) = 0
                     write(2, "vertex: trap: integer overflow i"..., 43) = -1 EFBIG (File too large)
                     exit_group(70)                  = ?
  overflow-576d2f4:  [PIPE], EFBIG, killed by SIGXFSZ, as trap-576d2f4
  ```

  From `/bin/sh -c '(ulimit -f 0; exec "./$0" 2>e-$0 </dev/null >/dev/null); echo $?'`: 70 for `trap` and `overflow`, 153 and "File size limit exceeded" for the two outputs of `576d2f4`; every `e-` file 0 bytes. `strace -q` ends `+++ exited with 70 +++` for the first two.

Each as written before the run.

### R14: a spoofed success of `rt_sigprocmask` (`VTX-028-code-runs.py spoofed`, for R111-4) (`11`, `12`)

`capped /usr/bin/python3 -I VTX-028-code-runs.py spoofed <folder> by-zero=trap overflow=overflow`, the programs of `0c7b7d2`; a filter installed in the child just before `execve` answers `rt_sigprocmask` with `SECCOMP_RET_ERRNO`, data 0 or EPERM, and allows every other call:

```text
by-zero   no filter                                              a pipe, reader gone  exited 70
by-zero   no filter                                              a file, limit 0      exited 70, the file 0 bytes
by-zero   rt_sigprocmask answered 0 (SECCOMP_RET_ERRNO, data 0)  a pipe, reader gone  killed by SIGPIPE (141 from a shell)
by-zero   rt_sigprocmask answered 0 (SECCOMP_RET_ERRNO, data 0)  a file, limit 0      killed by SIGXFSZ (153 from a shell), the file 0 bytes
by-zero   rt_sigprocmask answered EPERM                          a pipe, reader gone  killed by SIGPIPE (141 from a shell)
by-zero   rt_sigprocmask answered EPERM                          a file, limit 0      killed by SIGXFSZ (153 from a shell), the file 0 bytes
overflow  the same six outcomes
```

`capped strace -f -qq -e trace=execve,rt_sigprocmask,write,exit_group /usr/bin/python3 -I VTX-028-code-runs.py spoofed <folder> by-zero=trap`, the program's lines in the case of the answer 0 and the file under the limit:

```text
execve(".../trap", [...], ...) = 0
rt_sigprocmask(SIG_BLOCK, [PIPE XFSZ], NULL, 8) = 0
write(2, "vertex: trap: division by zero\n", 31) = -1 EFBIG (File too large)
--- SIGXFSZ {si_signo=SIGXFSZ, si_code=SI_USER, ...} ---
+++ killed by SIGXFSZ +++
```

The call returned success to the program and blocked nothing: a call answered without being executed, as the last sentence of Y1's third text says. With the answer EPERM the same line ends `= -1 EPERM (Operation not permitted)`, and the outcome is the same. As written before the run. `pgrep` afterwards: no program left running.
