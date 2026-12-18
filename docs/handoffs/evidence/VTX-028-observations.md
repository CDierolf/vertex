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

## The stand-ins (`make-standins.py`, then `cmp -l`, offsets 1-based, values octal)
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
default: /proc/self/status:SigBlk:
ignored: /proc/self/status:SigBlk:
blocked: /proc/self/status:SigBlk:
```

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
