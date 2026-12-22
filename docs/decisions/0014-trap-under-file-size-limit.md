# ADR-0014 — A trap whose write raises a signal: SIGXFSZ under a limit on file size, and the rest of the class
Status: accepted: one answer, Y1, by the first row of `.claude/skills/vertex-rfc/SKILL.md`. It was put forward for acceptance in pull request #111, VTX-028's second step (branch `docs/VTX-028-accept-y1`), and accepted, and in force, when that pull request merged, as `54e2c4c` on 2026-12-21. It was accepted, as that row asks, with a specification guardian's report of exactly what changes for a user (comment 7916116483, on `d5b4a69`), a reviewer agent's approval of its exact head `37ce8ee` (comment 7920534921) and the owner told (comment 7916129068). Its text and the header change were applied to the specification in the same pull request ("Applying the texts"). It merged as Proposed in pull request #110, as `f6abea0`. Y1 is implemented by VTX-028's third step, on the branch `feat/VTX-028-trap-mask` ("Between acceptance and the implementing step"); no conformance fixture relies on it. Only an accepted record binds.

Date: 2026-12-18 (proposed in pull request #110 at `549ef7a`, put forward with the board's commit as `c7a23d9`; revised the same day after the reviewer agent's report on `c7a23d9`, "Review"; revised again on 2026-12-18 for the owner's answer on F4, "Decision authority", and after the reviewer agent's report on `cacdc70`, "Review"; merged as Proposed on 2026-12-21 as `f6abea0`, from the head `dc8835c`; put forward for acceptance on 2026-12-21 in pull request #111, with the guardian agent's seven points on `dc8835c` and ChatGPT's R110-GPT-1 answered, "Review"; revised the same day after the reports on `f955397`, "Review"; merged as `54e2c4c`; brought up to date the same day by VTX-028's third step, which implements Y1, runs R14 for R111-4 ("Review") and states Y1 accepted in the status line; corrected the same day after the reviews on pull request #115: the tests' file in "Validation", and the reviewers line).
Authors: Claude (Claude Code; implementer agent; task VTX-028)
Reviewers: at `c7a23d9`, on pull request #110, a Claude reviewer agent approved merging as Proposed with nonblocking suggestions, F1 to F5, and agreed that the accepted text does not decide the case. At `cacdc70` the same agent approved again, with nonblocking suggestions G1 to G3. At `dc8835c`, the head that merged: the same agent approved with no new findings (comment 7857496592); a Claude specification guardian agent found merging as Proposed ROUTINE, and accepting Y1 later of the first row, with seven points the acceptance owes (comment 7857861867); and ChatGPT approved merging as Proposed only, in a cross-vendor static review, with the nonblocking R110-GPT-1 and a note on the implementing step's tests (review 6440995837). In pull request #111, at `f955397`: a fresh Claude reviewer agent approved with nonblocking suggestions, R111-1 and R111-2 (comment 7915294463), and a Claude specification guardian agent found it of the first row, with points to fix before the merge (comment 7915302775). At `d5b4a69`: the reviewer agent approved with nonblocking suggestions (comment 7916111128), and the guardian agent reported exactly what changes for a user (comment 7916116483). At `37ce8ee`, the head that merged as `54e2c4c`: the reviewer agent approved with nonblocking suggestions (comment 7920534921), and ChatGPT approved Y1's acceptance with nonblocking suggestions, in a cross-vendor review (review 6447250612). The Claude reviews are same-vendor agent reviews, not independent ones. The reviews of VTX-028's third step, which brings this record up to date, are on pull request #115.
Decision authority (owner or delegated agents): the coordinator, under GOVERNANCE.md ("Delegated engineering authority"), by the procedure of `.claude/skills/vertex-rfc/SKILL.md`.
- Y1 changes the text of section 5.2 and ADR-0005 T1: what a trap does and the status it promises. It is the first row: a specification guardian's report of exactly what changes for a user, a reviewer agent's approval of the record, and a report to the owner, who may overrule it ("Which row accepts it").
- Which record that acceptance needs: this ADR, by the first row's procedure. `GOVERNANCE.md` says a foundational change "now needs an RFC", and the skill's first row names "RFC under `docs/`". The owner answered on 2026-12-18, as the coordinator reports in pull request #110 ("the owner's answer on F4"), that an ADR with the first row's procedure is enough for this record and for VTX-034's ADR-0016. The answer covers these two records only, and another record does not inherit it; `GOVERNANCE.md` and the RFC skill are unchanged. The owner's answer for ADR-0012 was of the same kind and covered that record only (ADR-0012, "Decision authority").

Decision evidence (PR and reviewed SHA): this record merged as Proposed in pull request #110 at `dc8835c`, the head the reviews above approved, as `f6abea0`. Y1's acceptance, with its specification text applied, is pull request #111, VTX-028's second step, at the head a reviewer agent approves; code generation changes only after that merges. It merged as `54e2c4c`, and code generation changes in VTX-028's third step.

Supersedes: none. Y1, once accepted, amends ADR-0005 T1 (step 1, the status sentence, the reason for step 1 and its limits) and section 5.2 of the specification, whose list then cites "(T1, Y1)" ("Y1", "Specification text"). ADR-0005 is not edited.

## Question
When a trap's one `write` of its message raises a signal in the process, as SIGXFSZ does when standard error is a regular file and the write starts at or past a limit on file size, what should the trap do, and what should section 5.2 say?

## Context
### Where the case comes from
The implementer agent of VTX-025 found it while writing ADR-0011, and the coordinator reproduced it on 2026-12-10 with the command built from `ef2e40a` (ADR-0011, "A related case, now VTX-028: the generated program's trap"; the board's entry for VTX-028). A program built from `fn main() -> i64 { return 1 / 0 }` exits with status 70 when its standard error is a file and no limit is set, and is ended by SIGXFSZ, 153 from a shell, with nothing written, under `ulimit -f 0` with standard error a regular file and SIGXFSZ at its default. ADR-0011 decided nothing about it. The board's entry asks that whatever this record relies on in the kernel be observed first, with real compiler output or a stand-in named as one.

### How it was observed
- **The revision.** `576d2f4`, `main` on 2026-12-18, in the task's worktree. The command was built with `orchestration/capped cargo build --locked -p vertex-cli` (debug profile), Rust 1.100.1, CI's pinned toolchain.
- **The program.** `vertex build trap.vtx -o trap`, where `trap.vtx` is `fn main() -> i64 { return 1 / 0 }`. The executable is 555 bytes. Its trap routine starts at file offset 0x14a (R, as `compiler/codegen/x86_64/golden.rs` names it) and its signal set at 0x223 (R+217), as the golden listing gives.
- **The stand-ins.** Three copies of that executable with only the 8-byte signal set changed, made by `docs/handoffs/evidence/VTX-028-make-standins.py`, which refuses an input whose set is not SIGPIPE's alone at the end of the file. `cmp -l` confirms the bytes. Each differs from the real output in what one option below changes and in nothing else:

  | Stand-in | Option | Set | Bytes changed |
  | --- | --- | --- | --- |
  | `trap-pipe-xfsz` | 1 | SIGPIPE and SIGXFSZ, `00 10 00 01 00 00 00 00` | one, R+220, `00` to `01` |
  | `trap-pipe-xfsz-ttou` | 4 | SIGPIPE, SIGTTOU and SIGXFSZ, `00 10 20 01 00 00 00 00` | two, R+219 and R+220 |
  | `trap-all` | 3 | every signal, `ff ff ff ff ff ff ff ff` | eight, R+217 to R+224 |

- **The host.** Linux 7.0.0-48-generic, x86-64, an ordinary user (uid 1000). dash 0.5.12-12ubuntu3, bash 5.3.9, Python 3.14.4, strace 6.19, util-linux 2.41.3, Linux man-pages 6.17. Files on btrfs, and again on tmpfs.
- **The runs.** Every run went through `orchestration/capped`, whose processes have SIGXFSZ neither ignored nor blocked and no limit on file size. The drivers set each case up in the child before it becomes the program: Python ignores SIGPIPE and SIGXFSZ in itself, and an ignored disposition survives `execve`, so each child sets both back to the default first, and a `grep` of `/proc/self/status` started the same way shows the state each case starts in. The scripts are `docs/handoffs/evidence/VTX-028-*`, and `docs/handoffs/evidence/VTX-028-observations.md` holds their outputs condensed. The full outputs, the binaries and their SHA-256 are in `vertex-evidence/VTX-028/` beside the repository on the owner's machine, with `RESULTS.md` naming each command (R1 to R10 below) and the runs discarded and why. R8 to R10 were added after the review of pull request #110, and R8's run under CPU load after the second review.

### What a trap does today
"Today" in this record is the routine as it was until VTX-028's third step, which changes only its signal set, to Y1's ("Between acceptance and the implementing step"). Section 5.2 and ADR-0005 T1, and the routine `compiler/codegen/x86_64/generate/runtime.rs` generates, whose bytes `golden.rs` fixes:

1. `rt_sigprocmask(SIG_BLOCK, &set, NULL, 8)`, the set at R+217 holding SIGPIPE (bit 12) alone, the result ignored;
2. `write(2, message, length)`, the result ignored;
3. `exit_group(70)`.

The trace of R3 below shows those three calls, and nothing else, in the program `vertex build` made.

### What was observed
**R1, the matrix.** 69 cases, each run with the real output and the three stand-ins. Standard error was a regular file nine ways, `/dev/null`, `/dev/full`, a pipe, a pseudo-terminal, closed, a pipe whose reader had gone and a socket whose peer had gone. Each ran under no limit or a limit, with SIGXFSZ at its default, ignored by the parent or blocked by the parent. Each cell gives the status a shell reports, then the bytes of the message that reached standard error:

| Standard error | Limit (bytes) | SIGXFSZ in the parent | Real output | Stand-ins of options 1, 4 and 3 |
| --- | --- | --- | --- | --- |
| a regular file, truncated | none | default, ignored or blocked | 70, 31 | 70, 31 |
| the same | 0 | default | **153**, 0; the file 0 bytes | 70, 0 |
| the same | 0 | ignored or blocked | 70, 0 | 70, 0 |
| the same | 10, 30, 31 | any | 70; 10, 30, 31 | the same |
| a regular file of 20 bytes, appended to | 20 | default | **153**, 0; the file still 20 bytes | 70, 0 |
| the same | 20 | ignored or blocked | 70, 0 | 70, 0 |
| the same | 25 | any | 70, 5 | the same |
| a regular file of 40 bytes, appended to | 20 | default | **153**, 0 | 70, 0 |
| a regular file of 100 bytes, written at offset 0 | 20 | any | 70, 20; the file still 100 bytes | the same |
| `/dev/null`, `/dev/full`, closed, a pipe without a reader, a socket without a peer | none or 0 | any | 70, 0 | the same |
| a pipe | none or 0 | any | 70, 31 | the same |
| a pseudo-terminal | none or 0 | any | 70, 32 (the terminal adds a carriage return) | the same |

The real output and the stand-ins differ in exactly three of the 69 cases, the three in bold. In each, standard error is a regular file, the write starts at or past the limit, and SIGXFSZ is at its default. R2 ran the same cases with the files on tmpfs, for the real output and option 1, and gave the same rows.

So:
- **The limit is on where the write starts.** A write that starts below the limit is cut short there and returns, with no signal, and the trap exits 70 having written part of its message (10, 5, 20 or 30 bytes above). A write that starts at or past the limit fails with `EFBIG` and raises SIGXFSZ. That is ADR-0011's finding for the command, seen here for the trap.
- **Only regular files were limited.** `/dev/null`, `/dev/full`, a pipe, a terminal, a socket and a closed descriptor gave the same under a limit of 0 as under none.
- **A parent that ignores or blocks SIGXFSZ gets 70**, with nothing written.

**R3, from a shell, and the trace.** With the program started by `(exec "$0" 2>e)` after `ulimit -f 0`, dash and bash each printed "File size limit exceeded" and `$?` 153 for the real output, and 70 after `trap '' XFSZ`. The option 1 stand-in gave 70 in all four, with `e` empty. strace, with the limit set by `prlimit --fsize=0` just before the program starts:

```text
real output:
    rt_sigprocmask(SIG_BLOCK, [PIPE], NULL, 8) = 0
    write(2, "vertex: trap: division by zero\n", 31) = -1 EFBIG (File too large)
    --- SIGXFSZ {si_signo=SIGXFSZ, si_code=SI_USER, ...} ---
    +++ killed by SIGXFSZ +++
option 1 stand-in:
    rt_sigprocmask(SIG_BLOCK, [PIPE XFSZ], NULL, 8) = 0
    write(2, "vertex: trap: division by zero\n", 31) = -1 EFBIG (File too large)
    exit_group(70)                    = ?
    +++ exited with 70 +++
```

**R5, core dumps.** signal(7) gives SIGXFSZ the default action "Core". With core dumps allowed (`RLIMIT_CORE` raised to its hard limit, `core_pattern` `core` on this host), the real output ended by SIGXFSZ reported a core dump and left `core.<pid>` in its working directory: 20 bytes under a 20-byte limit, an empty file under a limit of 0. The option 1 stand-in exited 70 and left no file. ADR-0005 rejected the hardware fault (its alternative A) in part because it "writes a core file where core dumps are enabled". On a host whose `core_pattern` pipes to a program, core(5) says `RLIMIT_CORE` is not enforced, so such a program would be given the dump; this was not run.

### The whole class: the signals a write to descriptor 2 raises in the writing process
Section 5.2 names SIGPIPE, and this task found SIGXFSZ. What follows lists what this host's manual pages (R6) and the runs (R1, R3, R4, R8) establish for the trap's one `write` on Linux. "Knowledge" marks what was neither read nor run here. It is the class as far as those establish it: the reviewer agent of pull request #110 found the fifth row, which the first revision lacked, and the table claims no more than its rows.

| Signal, default action | How the trap's write raises it | Where it is established | Today | Option 1 | Option 4 | Option 3 |
| --- | --- | --- | --- | --- | --- | --- |
| SIGPIPE (13), end | a pipe, FIFO or stream socket with no reader | write(2), pipe(7), socket(7); run with a pipe and a socket pair (R1) | blocked: `EPIPE`, 70, no message | the same | the same | the same |
| SIGXFSZ (25), end with core | a regular file, the write starting at or past `RLIMIT_FSIZE` | getrlimit(2), write(2); run (R1, R3) | ends the process, 153, no message, a core file where allowed | `EFBIG`, 70, no message | as option 1 | as option 1 |
| SIGTTOU (22), stop | the controlling terminal, written from a background process group with TOSTOP set, SIGTTOU neither ignored nor blocked | termios(3), credentials(7); run (R4) | stops; once in the foreground and continued, the write completes and the status is 70 | as today | no stop: the message is written and the status is 70 | as option 4 |
| any signal, SIGKILL and SIGSTOP included | a process has made the program the recipient of a signal when what the write reaches changes: `O_ASYNC` with `F_SETOWN`, and `F_SETSIG` for a signal other than SIGIO, on the read end of a pipe (run, R4) or on a socket (socket(7)); `F_NOTIFY` on the directory of the file, set before the program starts (knowledge: F_NOTIFY(2const) says only that "the process" is signalled; not run); `O_ASYNC` on an inotify descriptor (knowledge) | F_SETOWN(2const), F_SETSIG(2const): "Any other value (including SIGIO) is the signal to send instead" | the signal's default action, after the message is written: SIGIO 157, SIGUSR1 138, SIGKILL 137; SIGSTOP stops, and the status is 70 after SIGCONT (R4); a signal whose default is to be ignored does nothing (signal(7), not run) | as today | as today | SIGIO and SIGUSR1: 70 (R4); SIGKILL still ends it and SIGSTOP still stops it, which no mask can change |
| SIGINT, SIGQUIT or SIGTSTP (2, 3, 20; end, end with core, stop) | standard error is the master side of a pseudo-terminal whose other side is the program's controlling terminal, with ISIG set, and the message holds that terminal's INTR, QUIT or SUSP character: the write is input to the terminal, whose line discipline signals its foreground process group, the program's | termios(3), ISIG: "When any of the characters INTR, QUIT, SUSP, or DSUSP are received, generate the corresponding signal"; found by the reviewer agent of pull request #110: the real output and stand-ins 1 and 3 exited 70 in all of its 150 runs, and a shell script that sleeps after its write was killed by SIGINT 5 of 5 times. Run here with INTR set to `v`, the message's first byte, on an idle machine and under CPU load (R8, `out/manpages-review.txt` for the page) | depends on timing: 70 when the program exits before the line discipline's signal comes, killed by SIGINT (130) when the signal comes first. Idle: 70 in 50 of 50 runs (R8), and in 400 of 400 of the reviewer agent's. Under load: killed by SIGINT in 111 of 300 (R8, 22 busy loops), and in 182 of 300 of the reviewer agent's (44 busy loops). `sh -c 'printf v >&2; sleep 1'`, which stays, was killed by SIGINT 50 of 50 times (R8). That the line discipline acts after the write returns is knowledge | as today, by timing. Idle: 70 in 50 of 50 (R8), and in 400 of 400 of the reviewer agent's; the reviewer agent also saw it killed by SIGINT once in 50 runs of R8's driver while a build ran. Under load: killed by SIGINT in 103 of 300 (R8), and in 233 of 300 of the reviewer agent's | as today (not run) | blocked: 70 in every run for INTR. Idle 50 of 50 and under load 300 of 300 (R8); idle 400 of 400 and under load 300 of 300 in the reviewer agent's |

A write that fails without a signal gives 70 today, with nothing or part of the message written:
- run: `EBADF` (closed), `ENOSPC` (`/dev/full`), a short write at the limit;
- from the manual pages, not run: `EFBIG` at the largest size a file may have or past the largest offset (write(2)), `EPERM` from a file seal (write(2));
- knowledge, not run: `EAGAIN` where another process set `O_NONBLOCK` on the open file standard error shares; `EIO` from a terminal that was hung up, or written from a background process group that is orphaned;
- cannot arise: `EFAULT`, since the message lies in the program's own segment, and `EINTR`, which needs a handler a program does not have after `execve`.

That SIGXFSZ comes only from `RLIMIT_FSIZE`, and not from a filesystem's own largest file size, is knowledge of the kernel's code; the kernel's source is not on this host and was not read.

### What stays outside any answer
It is said once, here, and in Y1's text:
- **A write that never returns.** On a full pipe whose reader has stalled, on a terminal stopped by flow control, or on a file system that does not answer, the trap waits. Section 5.2 already says so ("a trap waits as long as any write to standard error would").
- **A filter on system calls.** A seccomp filter acts on a call before it runs: it can answer it with an error (`SECCOMP_RET_ERRNO`), end the process (`SECCOMP_RET_KILL_*`) or send it SIGSYS (`SECCOMP_RET_TRAP`; seccomp(2)). R11 ran each on the real output of both traps, with standard error a pipe:
  - an error from `write` is ignored, and the status is 70 with nothing written;
  - an error from `rt_sigprocmask` is ignored too, and the program then behaves as without step 1, as T1 says: with the reader gone it was killed by SIGPIPE, 141;
  - an error from `exit_group` is not something the routine can ignore, because nothing follows the call in the routine. The processor runs on into the bytes after it, which are the first message. The generated bytes, R+121 to R+144 (`golden.rs`, and `objdump` of the program in R11):

    ```text
    R+121  48 b8 e7 00 00 00 00 00 00 00   mov rax, 231
    R+131  48 bf 46 00 00 00 00 00 00 00   mov rdi, 70
    R+141  0f 05                           syscall          exit_group(70), answered -1 (EPERM)
    R+143  76 65                           jbe R+246        "ve", the message's first two bytes
    ```

    Both trap entries are reached by `je` with ZF set and CF clear (`test rcx, rcx`, or `cmp rax, rdx` with the two equal, in `generate/function.rs`), and nothing after them changes the flags, so `jbe` jumps, to R+246. That is past the end of the file, 21 bytes past for `1 / 0`'s 555, inside the page that mmap(2) fills with zeros there; `00 00` is `add [rax], al`, and RAX holds -1. R11 traced it: `exit_group(70) = -1 EPERM`, then SIGSEGV at address `0xffffffffffffffff`, with RIP at R+246, RAX -1, ZF 1 and CF 0 for both traps. The process is killed by SIGSEGV, 139, after its message was written. What runs after a refused `exit_group` depends on the bytes that follow the call and on the flags at the trap's entry, which no text promises;
  - a filter that ends the process at `write`, or sends it SIGSYS there, left it killed by SIGSYS, 159, with nothing written.

  So the routine's outcome under a filter depends on which call the filter acts on and how. A filter that lets the call be executed changes nothing: seccomp(2) says of `SECCOMP_RET_ALLOW` and `SECCOMP_RET_LOG` that the system call is "executed", and a supervisor's `SECCOMP_USER_NOTIF_FLAG_CONTINUE` lets it be. A call answered without being executed can change the outcome even when the answer is success: seccomp_unotify(2) lets a supervisor answer a call with a spoofed success, for which "the kernel does not execute the target's system call", and a spoofed success of `rt_sigprocmask` leaves the program as without step 1 (from the manual page). R14 ran a success answered without execution, by `SECCOMP_RET_ERRNO` with data 0, which seccomp(2) says passes the data "as the errno value without executing the system call", on the output of `vertex build` with Y1's set: `rt_sigprocmask` returned 0 to the program, which was then killed by SIGPIPE, 141, with the reader gone, and by SIGXFSZ, 153, with standard error a file under a limit of 0, as without step 1 (`docs/handoffs/evidence/VTX-028-code-runs.py`; a supervisor's answer through seccomp_unotify(2) was not run). So Y1's text and the limitation statement say "keeps one of the trap's calls from being executed, or ends or signals the process at one of them". The guardian agent of `f955397` found that the earlier words reached `SECCOMP_RET_ALLOW` and `SECCOMP_RET_LOG` too ("Review").
- **A signal that is not blocked when it arrives.** Blocking holds from step 1 on. A SIGPIPE or SIGXFSZ that another process sends before then, in the instructions of the routine before its first call, ends the process as either would today; one sent after step 1 is held until the process exits (what a blocked signal does; not run). The guardian agent of `dc8835c` found that Y1's earlier wording promised 70 against the first, and Y1's text now says "not blocked when it arrives" ("Review", point 3).
- **A signal sent by another process, by the terminal or by the kernel.** For example:
  - another process, through `kill` or as a tracer;
  - the terminal, for its keys (an interrupt typed there), for a hangup, or for input the write itself gives it (the fifth row above), which needs the terminal's INTR, QUIT or SUSP character set to a byte of the message: a new pseudo-terminal's are ^C, ^\ and ^Z, none of them in either message (R12);
  - the kernel, at a limit on processor time (SIGXCPU; getrlimit(2), not run), for a timer set before the program started, which survives `execve` (alarm(2), setitimer(2), extracts in `out/manpages-review.txt`; run for an interval timer, whose SIGALRM ended a trap waiting on a full pipe, R9), or as the out-of-memory killer (knowledge, not run).

  Here too: a signal that the write itself raises only because a process asked the system to signal the program when what it writes to changes, the fourth row above. Whoever set it up chose the recipient and the signal, as a sender chooses them for `kill`. The recipient can be a process group as well as a process (F_SETOWN(2const): "a process group ID is specified as a negative value"), so a reader that names its own group signals every member of it, the program among them when it shares the group, as in a shell's pipeline (knowledge, not run). R4 shows that no mask can keep SIGKILL or SIGSTOP out by that route.
- **A tracer that changes a call.** A process that traces the program (ptrace(2)) can change a call's number or arguments before it runs, or the program's registers and memory (`PTRACE_SETREGS`, "Modify the tracee's general-purpose … registers"), and a filter's `SECCOMP_RET_TRACE` hands it the call to do so ("the tracer can change the system call requested", seccomp(2)). The call is then executed, but not as the routine made it: `rt_sigprocmask` with another set, or `exit_group` with another status. The third text's last sentence does not reach it, since a call executed with other arguments is not kept from being executed, and this record proposes no text for it: a tracer can change anything a program does, not only a trap's calls, so whether the specification should say that a traced program's status is not specified is a question for the specification as a whole, not for Y1 (from the manual pages, not run).

### What other runtimes do
For a signal raised by writing an error report:
- **CPython ignores SIGPIPE and SIGXFSZ when it starts** (R10: `SigIgn` `0000000001001000`, the bits of 13 and 25), so a write past the limit fails with an error and does not end the process. Its uncaught `1/0` exits 1, and under `ulimit -f 0` with standard error a regular file it exits 120 with nothing written (R10). It is not ended, but its status changes with standard error. That 120 is CPython's status for a failed flush at exit is knowledge.
- **The Rust runtime ignores SIGPIPE and leaves SIGXFSZ at its default.** In ADR-0011's trace of the `vertex` command, the runtime's only `rt_sigaction` for SIGPIPE or SIGXFSZ sets SIGPIPE to `SIG_IGN`, and rustc 1.100.1 was itself ended by SIGXFSZ, 153 (ADR-0011, "What happens to the executable and the usage" and "What other compilers do"). That is why the `vertex` command ignores SIGXFSZ itself (ADR-0011 X4).
- **C's start-up leaves both at their defaults** (knowledge), and gcc's cc1 was ended by SIGXFSZ (ADR-0011, "What other compilers do").
- **Knowledge, not checked:** Go's runtime lets a broken pipe end a program only for writes to descriptors 1 and 2, and fails the write with `EPIPE` on any other. WebAssembly under WASI has no signals, so there a write fails with an error.

So the runtimes looked at either let the signal end the process or ignore it at start-up and turn the failed write into an error. None was seen to keep a fixed status for its error report under the limit. Y1 would, for the trap's one write.

### What the accepted text decides and what it does not
Section 5.2, sentence by sentence, against a trap whose write starts at or past a limit on file size with standard error a regular file and SIGXFSZ at its default:
1. **"A trap does three things and nothing else (T1): 1. blocks SIGPIPE with `rt_sigprocmask`, ignoring the result; 2. makes one `write` …; 3. terminates the process with `exit_group(70)`."** The routine does exactly that (R3), and the process is ended in step 2. The sentence prescribes the steps, not their outcome, and "nothing else" forbids blocking SIGXFSZ as well. Today's routine conforms to it.
2. **"The exit status is the guarantee and the message is best effort."** The status is called the guarantee, with no condition in this sentence.
3. **"The status is 70 whether standard error is open, closed, or a pipe whose reader has gone; in the last two cases no message appears."** Standard error is open, so the status is 70. Today's routine departs from it.
4. **"The guarantee holds once the `write` returns: the write is blocking, so a trap waits as long as any write to standard error would."** The write does not return to the program, so the guarantee is not reached, and today's routine conforms. But the reason the sentence gives is blocking, and ADR-0005 gives it as one of two limits, with the example "a full pipe whose reader has stalled". Nothing in either says it was meant for a write that ends the process.
5. **The messages (T2) and "They carry no source location".** Silent on the case.
6. **"A trap is identified by the pair of status 70 and the message."** Here there is neither, so the trap cannot be identified. That describes the case and does not decide it.
7. **"A program whose `main` returns 70 exits with the same status and writes nothing."** Silent on the case.

Three more texts bear on it:
- **Section 6.3, C13**, says of the compiler that "The status does not depend on whether standard error can be written", and ends "This is the rule of section 5.2 for a trap." Accepted text thus gives section 5.2's rule as independence from standard error, which supports the third sentence. ADR-0011 read C13 as deciding against SIGXFSZ for the compiler, and X4 made the command conform. C13's counterpart to the fourth sentence ("a write that blocks makes the compiler wait, as any write would") is worded as a wait, not as a condition on the guarantee.
- **ADR-0005 T1** says "The status is therefore 70 whether standard error is open, closed, or a pipe whose reader has gone". So the third sentence is a consequence that ADR-0005 drew from the mechanism for the cases it named. It gives step 1's reason as "Without step 1 a broken pipe would kill the process with SIGPIPE before it could exit." That reason applies to SIGXFSZ word for word. Its Validation observed only a closed standard error and a broken pipe.
- **ADR-0011** recorded the case and left it to this task ("this record decides nothing about it").

**The text does not decide which sentence governs.**
- If the third sentence governs (with the second and C13), the text contradicts itself: a routine that does "three things and nothing else" is ended under the limit, so no routine can meet the first and third sentences together. The specification must then change one of them.
- If the fourth governs, section 5.2 is consistent and today's routine conforms. But the guarantee is then narrower than the second sentence and C13 say, and the fourth sentence carries a meaning its own reason does not give.
- **No reading keeps all of the accepted text consistent.** Under the fourth sentence, section 6.3's "This is the rule of section 5.2 for a trap." is false. C13 gives the compiler a status that "does not depend on whether standard error can be written", and ADR-0011 read that as reaching SIGXFSZ: "Any answer that lets the process be ended there withdraws a guarantee that C13 gives today" (ADR-0011, "What the accepted text says"). Section 5.2's rule would then not be C13's. Under the third sentence, section 5.2 contradicts itself, as above. Either way the accepted text says something false of this case.
- Nothing in the accepted text ranks the two, and ADR-0005 did not consider the case.

The same holds for the fourth row of the class table. There the write returns and the signal ends the process before step 3. Neither reading excludes that case, and no routine can prevent it for SIGKILL. So every answer below changes the text of section 5.2, and is of the first row.

## Requirements
1. **Each case of the class has a stated outcome, or is stated as outside.** Where the specification leaves a case open, it says so (ADR-0010 requirement 1, as ADR-0011 and ADR-0012 applied it).
2. **ADR-0005's requirements hold.** The trap's behaviour is deterministic and documented for conformance tests. The generated program uses no libc and no external runtime. A source program behaves the same on the later WebAssembly backend where that backend can.
3. **No control a user has today is taken away without the record saying so**: the terminal's TOSTOP setting, and ending or stopping a program whose trap waits on its write.
4. **Weighed by `PILLARS.md`**, in its order: security and correctness, performance, developer experience, reliability and maintainability, independence.

## Options
Each option's claim was seen in R1 to R5 and R8 to R10, on the real output or on its stand-in, except where it says otherwise. "Bytes" are the routine's, at the offsets of `golden.rs`. Every option needs specification text, since the text does not decide (above). Each needs, as well, the sentence on what is outside that Y1 gives ("Specification text", item 3).

### Option 1: block SIGXFSZ together with SIGPIPE, in the one `rt_sigprocmask`
**Strongest case.**
- It makes the second and third sentences true for the case, at the cost of one byte of data.
- A write that starts at or past the limit fails with `EFBIG`, as one to a closed descriptor fails with `EBADF`. The routine ignores the result and exits 70 (R1, R3).
- It is T1's own reasoning for SIGPIPE applied to the one other signal that a write raises by itself and that ends the process.
- It is how the parent already gets 70 today, by blocking SIGXFSZ (R1's "blocked" column), and it is the outcome ADR-0011 X4 chose for the command.
- It leaves no core file (R5), which ADR-0005 counted against alternative A.
- A WebAssembly backend's write cannot raise a signal at all, so both backends would give 70 (knowledge of WASI, not checked).

**Cost.**
- Security and correctness: none found. A trap's status is 70 in every case of the matrix.
- Performance: no instruction and no system call added, and the executable is the same size (555 bytes, R1's stand-in). Not timed: the routine's instructions are unchanged, and it runs once, at the end of a process.
- Developer experience: none. SIGTTOU's stop, and an interrupt or a stop from the keyboard while the trap waits, behave as today (R4).
- Maintainability: one more signal in a constant, its golden byte, and a test that runs a program under a limit.

**Bytes.** R+220, `00` to `01`. No offset moves.

**What a user of v0.1 sees change.**
- A trapping program with standard error a regular file, whose write would start at or past a limit on file size, exits 70 with no message. Today it is ended by SIGXFSZ, 153 from a shell, and leaves a core file where core dumps are allowed. A limit that falls inside the message gave 70 and the part of the message before it in R1, as today; the text promises the status and caps the message there, as R110-GPT-1 asked ("Review").
- A SIGXFSZ sent by another process after step 1, while the trap waits on its write, is held until the process exits, and the status is 70 (what a blocked signal does; not run). One sent before step 1 still ends the process.
- Nothing else changes.

**What it leaves undecided.** Only what is outside: a signal that is not blocked when it arrives, SIGPIPE and SIGXFSZ before step 1 among them, from another process, the terminal or the kernel, or arranged by a process; and a filter on system calls that keeps one of the trap's calls from being executed, or ends or signals the process at one of them. Y1's third text states them once, by example.

**Text.** Y1's, below.

### Option 2: leave the routine as it is, and say so in section 5.2
**Strongest case.**
- No code changes.
- The fourth sentence's words already cover the case, and option 2 writes that reading down.
- It treats a limit on file size as the environment ending the process, as C12 leaves the compiler's limits unspecified.

**Cost.**
- Security and correctness: the trap's status, which section 5.2 calls the guarantee, depends on where standard error points and on the parent's signal state, for a cause the routine could remove for one byte. A test harness or supervisor that sets `RLIMIT_FSIZE` to keep output in bounds (CI runners and sandboxes may) sees a program ended by a signal, not a trap. The generated program also leaves a core file where core dumps are allowed (R5).
- Developer experience: the same program traps with 70 or dies with 153 depending on the shell's `ulimit -f` and whether standard error is a file.
- Maintainability: the trap and the compiler diverge. The compiler meets C13 under the limit (X4), so C13's "This is the rule of section 5.2 for a trap." stops being true and must change too. That puts this task's text into section 6.3, which VTX-034 is changing now.
- The native backend would differ from the WebAssembly one (knowledge, not checked).

**Bytes.** None.

**What a user sees change.** Nothing in what a program does. The specification says it.

**What it leaves undecided.** Nothing beyond what is outside, once the texts below are in.

**Text.**
1. Section 5.2. The old words "The status is 70 whether standard error is open, closed, or a pipe whose reader has gone; in the last two cases no message appears." become:

   > The status is 70 whether standard error is open, closed, or a pipe whose reader has gone, except as the next paragraph says; when it is closed or the reader has gone, no message appears.

   and after the sentence "The guarantee holds once the `write` returns: …" a new paragraph:

   > Under a limit on the size of the files a process may write (`RLIMIT_FSIZE`, which `ulimit -f` sets), when standard error is a file the limit applies to and the trap's write would start at or past the limit, the operating system may end the process instead of letting the write fail, as Linux does with the signal SIGXFSZ unless the process that started the program ignores or blocks it. The process then exits with none of the statuses of this section and no message appears. A limit that falls inside the message cuts the write short, and the status is 70 (ADR-0014).

2. Section 6.3, C13's last sentence. "This is the rule of section 5.2 for a trap." becomes:

   > This is the rule of section 5.2 for a trap, except for what section 5.2 says of a limit on file size.

3. T1, as amended: after "in the last two cases no message appears", add "Under a limit on file size, a write that would start at or past the limit may end the process with SIGXFSZ instead (ADR-0014)."

4. Y1's third text, on what is outside, directly after the same sentence and before the new paragraph, worded for what option 2 blocks, SIGPIPE alone, and citing this record, since Y1 would then be refused:

   > A signal that is not blocked when it arrives can still end the process, SIGPIPE among them when it arrives before step 1, and the status is then not specified.
   > Such a signal can come from another process, from the terminal or from the kernel, for example SIGKILL from the out-of-memory killer, SIGXCPU at a limit on processor time, or a timer set before the program started; or the write can raise it because a process asked the system to signal the program when what it writes to changes, as `O_ASYNC` with `F_SETOWN` does.
   > The status is not specified either when a filter on system calls keeps one of the trap's calls from being executed, or ends or signals the process at one of them (ADR-0014).

### Option 3: block every signal that can be blocked
**Strongest case.**
- It turns into 70 every signal that a mask can hold, besides SIGXFSZ: R4 shows SIGIO and SIGUSR1 by the fourth row; R8 SIGINT by the fifth, where under CPU load option 3 exited 70 in 300 of 300 runs while today's output was killed in 111 and option 1 in 103; and R9 SIGALRM from a timer set before the program started.
- It needs no list of signals to keep up to date.

**Cost.**
- Reliability and developer experience: while the trap waits on its write, only SIGKILL ends it and only SIGSTOP stops it. R4: on a full pipe nobody read, the stand-in survived SIGINT, SIGTERM and SIGTSTP, and exited 70 only when the pipe was drained, where the real output was ended by SIGINT. A user's Ctrl-C and Ctrl-Z no longer reach a program stalled in its trap.
- It overrides TOSTOP (R4), as option 4 does.
- It still does not close the fourth row, since SIGKILL and SIGSTOP pass any mask.

**Bytes.** R+217 to R+224, all eight, to `ff`.

**What a user sees change.**
- Option 1's change.
- A background job writes a trap's message to its terminal despite `stty tostop`.
- A trap waiting on standard error cannot be interrupted or stopped from the keyboard, nor ended by SIGTERM.
- Arranged signals that can be blocked give 70.

**Text.** Y1's, with item 1 and the third text replaced: "If the owner chooses option 3's treatment" under "Withdrawing 70 where option 3 keeps it: a choice" quotes it in full.

### Option 4: block SIGPIPE, SIGXFSZ and SIGTTOU
**Strongest case.**
- It covers every signal a write raises by itself, with nothing arranged by another process, so a trap neither ends nor stops in any of the first three rows (R4).

**Cost.**
- Developer experience: it overrides a setting the user chose. TOSTOP exists to stop background jobs from writing to the terminal, and R4 shows the stand-in writing anyway.
- What it buys is not needed. The stop is a wait: today's routine and option 1, once continued in the foreground, finish the write and exit 70 (R4), which the fourth sentence of section 5.2 already allows ("a trap waits as long as any write to standard error would").

**Bytes.** R+219, `00` to `20`, and R+220, `00` to `01`.

**What a user sees change.** Option 1's change, and a background job writes a trap's message to its terminal despite `stty tostop`.

**Text.** Item 1 becomes "1. blocks SIGPIPE, SIGTTOU and SIGXFSZ with one `rt_sigprocmask`, ignoring the result;". Then option 1's status sentence, and "A trap writes its message to its terminal even from a background job that the terminal's TOSTOP setting would stop."

### Weighed and not put forward
- **Ignoring SIGXFSZ with `rt_sigaction`**, as the command does (ADR-0011 X4). R1's "ignored" column shows that a write with SIGXFSZ ignored gives option 1's outcome. But ignoring needs a 32-byte `sigaction` structure, a second system call and a fourth step in T1, and it does nothing that blocking in the existing call does not. No stand-in was made.
- **Recording a reading with no text**, by the second row. Not available: the text does not decide (above), so a reading would be a choice, which is not the second row's to make.

## The answer
### Y1 — The trap blocks SIGXFSZ with SIGPIPE, and section 5.2 says what remains outside
**Status:** put forward for acceptance on 2026-12-21, in pull request #111, VTX-028's second step, by the first row. It is accepted, and in force, once that pull request merges, and not before. Proposed on 2026-12-18, and merged as Proposed in pull request #110 as `f6abea0`. Revised for acceptance after the guardian agent's seven points on `dc8835c` and ChatGPT's R110-GPT-1 ("Review"): what the routine does is unchanged, one byte of its signal set; the text now cites "(T1, Y1)", caps the message under a limit instead of describing it, says "not blocked when it arrives" of a signal, and of a filter that it "keeps one of the trap's calls from being executed, or ends or signals the process at one of them", after the reports on `f955397`. First row: it changes section 5.2's text and ADR-0005 T1.

**Question.** When a trap's write would raise a signal, which should the trap keep from ending it, and what should section 5.2 say of the rest?

**Answer: option 1.**
- The trap blocks SIGXFSZ in the same call that blocks SIGPIPE. Section 5.2 then says that a limit on file size does not change the status, and that where the limit applies to standard error it caps how much of the message can be written.
- Section 5.2 says once, by example, what its guarantee does not cover: a signal that is not blocked when it arrives, SIGPIPE and SIGXFSZ before step 1 among them, from another process, the terminal or the kernel, or arranged by a process; and a filter on system calls that keeps one of the trap's calls from being executed, or ends or signals the process at one of them.
- SIGTTOU stays unblocked. Its stop is a wait, which section 5.2 already allows, and TOSTOP stays the user's to set.
- The signals a process arranges for the program, SIGIO, SIGUSR1 and SIGINT among them, stay unblocked, although option 3 would keep 70 against them; so do the signals another process, the terminal or the kernel sends, SIGTERM, SIGXCPU and a timer's among them, which option 3 would hold when they come as the write returns (R13). That is a choice, and the owner is told so ("Withdrawing 70 where option 3 keeps it: a choice", below).

**Why.** By `PILLARS.md`'s order:
- Correctness first. The status is the guarantee, and option 1 keeps it in the one case of the class that ends a trap without anyone arranging it, for one byte (R1, R3).
- Option 2 costs correctness, and leaves a core file, to save that byte.
- Option 4 buys nothing more for correctness in the cases a write raises by itself, and it takes away a user's control (requirement 3). Option 3 buys 70 in more cases, each of them a signal that some process arranged or sent, and it takes away a user's controls; the choice below weighs it.
- Option 1 touches only section 5.2, so its acceptance and VTX-034's on section 6.3 share no sentence but the header's.

**What would change it:**
- A use that relies on a trap being ended by SIGXFSZ, such as a supervisor that reads a signal death as "output limit reached". None is known, and the trap writes at most 43 bytes.
- An owner's decision that a trap must not change what a parent's limit does.
- The owner's choosing option 3's treatment of the signals a process arranges (below). That keeps the rest of Y1 and changes item 1 and the third text.
- A reviewer's finding that the third text over-reaches. Y1 stands without it, but the fourth row then stays a literal departure from the status sentence, undecided.
- A later runtime (VTX-013) that installs handlers or uses signals of its own, which would make the mask a decision of that design.

**Specification text.** Three changes to section 5.2, and the header.

1. Section 5.2, the sentence before the list and item 1 of the list. The old words "A trap does three things and nothing else (T1):" become:

   > A trap does three things and nothing else (T1, Y1):

   and the old words "1. blocks SIGPIPE with `rt_sigprocmask`, ignoring the result;" become:

   > 1. blocks SIGPIPE and SIGXFSZ with one `rt_sigprocmask`, ignoring the result;

2. Section 5.2. Directly after the sentence "The status is 70 whether standard error is open, closed, or a pipe whose reader has gone; in the last two cases no message appears.", two new sentences, each on a line of its own as the section has them:

   > It is 70 as well under a limit on the size of the files a process may write (`RLIMIT_FSIZE`, which `ulimit -f` sets).
   > Where the limit applies to standard error, it caps how much of the message can be written: at most the part before the limit, and nothing when the write would start at or past it (Y1).

3. Section 5.2. Directly after the sentence "The guarantee holds once the `write` returns: the write is blocking, so a trap waits as long as any write to standard error would.", three new sentences, each on a line of its own:

   > A signal that is not blocked when it arrives can still end the process, SIGPIPE and SIGXFSZ among them when they arrive before step 1, and the status is then not specified.
   > Such a signal can come from another process, from the terminal or from the kernel, for example SIGKILL from the out-of-memory killer, SIGXCPU at a limit on processor time, or a timer set before the program started; or the write can raise it because a process asked the system to signal the program when what it writes to changes, as `O_ASYNC` with `F_SETOWN` does.
   > The status is not specified either when a filter on system calls keeps one of the trap's calls from being executed, or ends or signals the process at one of them (Y1).

The specification's header changes in the same commit:
- "the Claude coordinator for ADR-0009, ADR-0010 and ADR-0012." becomes "the Claude coordinator for ADR-0009, ADR-0010, ADR-0012 and ADR-0014.";
- "Decision records: ADR-0002 to ADR-0006, ADR-0008 to ADR-0010 and ADR-0012 in `docs/decisions/`." becomes "Decision records: ADR-0002 to ADR-0006, ADR-0008 to ADR-0010, ADR-0012 and ADR-0014 in `docs/decisions/`."

VTX-034's ADR-0016 changes the same two lines of the header. The acceptances merge one at a time, and the second is written against the first.

**Applying the texts.**
- **Applied in the pull request that puts Y1 forward.** The texts above are applied to `docs/specification/language-v0.1.md` in that pull request, so that the specification at its head is the text accepted when it merges. Nothing of it is in force before then. If the pull request does not merge, the specification on `main` stays as it is.
- **Each old text and anchor occurs once** in the specification at `f6abea0`, the base, which is the same file as at `576d2f4` (`git diff --quiet`, exit 0).
- **R7, run again on this revision** (`docs/handoffs/evidence/VTX-028-apply-texts.py`): each new text is this record's quoted line, verbatim; the copy it writes from the specification at `f6abea0` and the specification as this revision changes it are the same, byte for byte (`cmp`); the diff is thirteen lines marked `-` or `+`: the two lines of the header, the sentence before the list and item 1, each replaced, the two status sentences, and the third text's three sentences. Nothing changes outside the header and section 5.2.
- **The checks written before the texts changed** (`docs/handoffs/evidence/VTX-028-accept-checks.py`, one for each point of "Review" that a check can reach): 32 of 41 failed on the texts of `f6abea0`, and all pass on this revision, with one check corrected and one added after the first run on the changed texts (the observations file says which and why). For the reports on `f955397`, the script was extended before the texts changed again (`7077b0a`): 17 of 59 checks failed on the texts of `f955397`.
- **Option 2's texts and option 3's** were applied the same way to a copy, with the same script, and also apply: twelve and thirteen lines. Option 2's copy says SIGPIPE alone is blocked, in item 1 and in its third text (R111-2).

**How the texts are placed.**
- The sentence before the list cites "(T1, Y1)", since the set it introduces is no longer T1's alone, and ADR-0005's T1 names SIGPIPE only.
- Item 1 keeps "three things and nothing else": blocking two signals in one call is still the first thing.
- The two status sentences follow the old one and leave it as it is. The first keeps the guarantee under a limit. The second says what the limit does to the message as a cap, "at most" and "nothing", and not as an amount that appears, so the message stays best effort, as the sentence two lines above says, where another error or a short write comes first. They name the limit and not "a regular file", because the operating system decides which files the limit reaches. Only regular files were seen limited (R1).
- The third text says "the status is then not specified" and does not say what a shell reports. It says "not blocked when it arrives", so it promises nothing against a SIGPIPE or SIGXFSZ that arrives before step 1. Its sources and signals are examples, not a list ("for example", "as … does"): it names another process, the terminal and the kernel, three of the kernel's signals, and `O_ASYNC` with `F_SETOWN` as one route among others, since `F_NOTIFY` reaches the same (knowledge). Its last sentence says that a filter on system calls "keeps one of the trap's calls from being executed, or ends or signals the process at one of them", as the limitation statement does: a filter that refuses `exit_group` ends the trap with SIGSEGV after its message, and one that refuses `rt_sigprocmask` leaves the two signals unblocked (R11). It does not reach a filter that lets the calls be executed, as `SECCOMP_RET_ALLOW` and `SECCOMP_RET_LOG` do, and it matches "What stays outside any answer".
- SIGTTOU needs no text of its own. Its stop ends nothing (R4), so the third text does not reach it, and the fourth sentence's "waits" covers it.
- **Section 6.3 is not touched, and Y1 narrows nothing that C13 promises.** C13's promise is the compiler's, and it is in C13's own sentences: the status does not depend on whether standard error can be written; when standard error is closed or a pipe whose reader has gone, the compiler exits with the status it would otherwise have exited with; a write that blocks makes it wait. Y1 changes no word of section 6.3 (`accept-checks.py`). C13's last sentence, "This is the rule of section 5.2 for a trap.", says that section 5.2 gives a trap the same rule. It does not make section 5.2's text part of section 6.3, so what Y1's third text adds to section 5.2, that a signal not blocked when it arrives or a filter on system calls leaves a trap's status unspecified, is no limit on the compiler's status. There was nothing of that kind for Y1 to take away in any case: C13 speaks of whether standard error can be written, not of signals sent to the compiler, and section 6.1 already expects that "a signal ends the process" of the compiler (O2). The compiler under a limit on file size is ADR-0011 X4's, which Y1 leaves as it is. What Y1 changes about the cross-reference goes the other way: under a limit on file size neither a trap nor the command (X4) is ended any longer, so the sentence is true again of the case this record is about. It is not exact in every case. Section 5.2 then states a limit that section 6.3 does not state for the compiler, which R4 shows ended the same way ("Beyond the question").
- **Section 5.3 is not touched either.** After Y1, section 5.2 alone says that a signal leaves the status unspecified, and section 5.3, on a program that returns from `main`, does not. Section 5.3 does state a status, the result modulo 256, and a signal that ends the process before the entry code's `exit_group` keeps the status from being that, as a signal could keep a trap's from being 70 under section 5.2's old sentences. Y1 leaves section 5.3 as it is, for three reasons. First, Y1 changes no word of it, so it promises after Y1 what it promised before: the case was there before Y1, which neither makes it nor widens it. Second, a normal exit writes nothing, so no signal of the class this record answers reaches it; what can end it there is a signal from another process, the terminal or the kernel, the question section 6.3 leaves open for the compiler's statuses too, in a section Y1 does not change and VTX-034 is changing now, and the two are better answered once, in the same words, than section 5.3 now and section 6.3 later. Third, a reading of section 5.3's silence as a promise that holds against every signal would hold against SIGKILL, which no program can meet, so it cannot be what the text means. Whether the specification should say, of every program and of the compiler, that a signal which ends the process leaves its status unspecified is a question of its own ("Beyond the question"). The guardian agent of `f955397` found the reason first given here, that section 5.3 states no guarantee, wrong ("Review").

**ADR-0005 T1, as Y1 amends it.** ADR-0005 is not edited here; a pointer to this record is Follow-up 5. This is T1 as it reads once Y1 is accepted, with each changed or added part in square brackets:

> **T1 — Mechanism.** The exit status is the guarantee; the message is best effort. A trap (1) blocks SIGPIPE [and SIGXFSZ] with [one] `rt_sigprocmask`, (2) makes one `write` of the message line to file descriptor 2 and ignores its result, including a short write, and (3) terminates the process with `exit_group(70)`. Nothing else is written. The status is therefore 70 whether standard error is open, closed, or a pipe whose reader has gone; in the last two cases no message appears. [It is 70 as well under a limit on file size, which, where it applies to standard error, caps how much of the message can be written: at most the part before the limit, and nothing when the write would start at or past it.] Without step 1 a broken pipe would kill the process with SIGPIPE[, and a write that starts at or past a limit on file size would kill it with SIGXFSZ,] before it could exit. [Three] limits apply. The guarantee holds once the `write` returns: the write is blocking, so a trap waits as long as any write to standard error would, for example on a full pipe whose reader has stalled. v0.1 does not switch the descriptor to non-blocking, because that flag belongs to the open file description and would change behaviour for every other process sharing it. The result of `rt_sigprocmask` is also ignored; with the fixed, valid arguments the routine passes it has no documented failure, and if it did fail the program would behave as without step 1. [A signal that is not blocked when it arrives can still end the process, SIGPIPE and SIGXFSZ among them when they arrive before step 1, and the status is then not specified. Such a signal can come from another process, from the terminal or from the kernel, for example SIGKILL from the out-of-memory killer, SIGXCPU at a limit on processor time, or a timer set before the program started; or the write can raise it because a process asked the system to signal the program when what it writes to changes. The status is not specified either when a filter on system calls keeps one of the trap's calls from being executed, or ends or signals the process at one of them.]

**Between acceptance and the implementing step.** From the merge of the pull request that accepted Y1 (#111, `54e2c4c`) until VTX-028's third step merged, the output of `vertex build` departed from section 5.2's step 1. Its trap blocked SIGPIPE alone, where step 1 says SIGPIPE and SIGXFSZ. So under a limit on file size, with standard error a regular file, SIGXFSZ at its default and the write starting at or past the limit, it was ended by SIGXFSZ, 153 from a shell, with a core file where core dumps are allowed (R1, R3, R5), where section 5.2 says 70. ADR-0012 said the same of the command between W4's acceptance and its fix ("Between acceptance and the fix"), and ADR-0011 named the command's departure from C13 ("today's command departs from it", "What the accepted text says"), which X4's implementation ended. The departure was known, and kept only until the third step; no conformance fixture tested the case in between ("Follow-up"). The guardian agent of `f955397` asked that the record say so ("Review"). The third step ends it: the routine's set holds SIGPIPE and SIGXFSZ (R+220, `00` to `01`, and nothing else in the executable changes), and its tests run the generated program under the limit, the regressions among them failing before the change and passing after ("Validation").

**What the implementing step does, after the acceptance merges, tests first.** In the task's paths:
- `compiler/codegen/x86_64/generate/runtime.rs`: the set's constant and the routine's documentation.
- `compiler/codegen/x86_64/mod.rs`: its sentence "the signal set that holds SIGPIPE".
- `compiler/codegen/x86_64/golden.rs`: the set at R+217, with its comment, and every golden that includes `runtime()`.
- `compiler/codegen/elf/end_to_end/traps.rs`: tests of the generated program, for both trap messages, with standard error a regular file and the limit set without `unsafe` by `/bin/sh` (`ulimit -f …; exec …`), as the tests of the command do. A guard, as in `tools/cli/tests/file_size_limit.rs`, checks that the test process does not itself ignore or block SIGXFSZ. As ChatGPT's review of `dc8835c` asks, regressions are kept apart from controls:
  - **regressions, which fail on today's routine and pass on Y1's**, with SIGXFSZ at its default: the write starting at the limit (a limit of 0 on an empty file, and a file opened for appending at the limit) and past it (appending to a file longer than the limit): status 70 and the file unchanged;
  - **controls, which pass on both**: the limit inside the message, status 70 and the file a prefix of the message no longer than the limit; no limit, status 70 and the whole message; and each regression's conditions with SIGXFSZ ignored or blocked by the parent, status 70;
  - **a control that the conditions are real**: the program of `without_the_mask_the_same_write_is_killed_by_sigpipe`, at the limit with SIGXFSZ at its default, is ended by SIGXFSZ.

  Each regression is shown to fail without the change, and each control to pass with and without it.
- A mutation check with `orchestration/mutate.py` covers the changed lines, and a second computation of the routine's bytes or its behaviour is compared with the first, as the board's entry asks.

VTX-028's third step does each of these; its handoff (`docs/handoffs/VTX-028-trap-file-size-limit.md`) says where, and "Validation" gives the results.

### Withdrawing 70 where option 3 keeps it: a choice
The guardian agent of `dc8835c` found that the old status sentence's promise is withdrawn "only literally" (as "Which row accepts it" said) for SIGKILL and SIGSTOP alone, which no mask holds. For signals a mask can hold, option 3 keeps 70 and Y1 does not:
- **SIGIO and SIGUSR1**, raised by the trap's write because a process set the program, or a process group it belongs to, as owner of the other end with `O_ASYNC` (the fourth row): killed, 157 and 138, today and with Y1; 70 with option 3 (R4).
- **SIGINT**, raised by the write because standard error is the master of the program's own controlling terminal and its INTR character is a byte of the message (the fifth row): killed in 103 of 300 runs under load with option 1, by timing; 70 in 300 of 300 with option 3 (R8).
- **Any other signal a mask can hold that another process, the terminal or the kernel sends as the write returns**: once the write has returned and before `exit_group`, in the two instructions from R+121 to the call at R+141, or pending when the write returns, as a signal that arrives while a write runs without waiting is (knowledge). For example SIGTERM from a supervisor or `kill`; SIGINT, SIGQUIT or SIGHUP from the terminal; SIGXCPU at the soft limit on processor time (getrlimit(2)); and SIGALRM, SIGVTALRM or SIGPROF from an interval timer set before the program started, which survives `execve` (setitimer(2); a POSIX timer does not, timer_create(2)). R13 sent each to both traps at the write's return: today and with Y1 each ended the trap, SIGTERM with 143; with option 3 each gave 70; the middle mask gave 70 for SIGXCPU, the timers' signals, SIGIO, SIGUSR1 and SIGUSR2, and was ended by SIGHUP, SIGINT, SIGQUIT and SIGTERM. The guardian agent of `f955397` counted SIGTERM, SIGXCPU and a timer among what the old status sentence promised literally; this list left them out until the coordinator's request on `0166590` ("Review").
- **Any signal that can be blocked and comes while the trap waits on its write**, which is not a withdrawal: SIGINT, SIGTERM and SIGTSTP (R4), SIGALRM from a timer set before the program started (R9). Today and with Y1 they end or stop the trap; with option 3 it waits and exits 70. The old text already left these out, since "The guarantee holds once the `write` returns", as "Which row accepts it" says of R9. Y1 withdraws nothing here, and option 3 would add a promise; the guardian agent of `f955397` found the bullet counted among the withdrawals ("Review").

So Y1 withdraws, for the first three, a promise that a routine could keep, and option 3 would keep it and add the fourth. That is a choice, and the owner is told it is one.

**Each case under each option.** Today's routine and Y1's give the same outcome in every case below. The runs are on the real output of both traps and on stand-ins that differ from it only in the signal set (R13's `standins`); R13 sends each signal with `kill` at the write's return, the position of a signal raised by the write or sent then.

| Case | Today and Y1 | Option 3 | The middle mask |
| --- | --- | --- | --- |
| SIGKILL, at any time | ended, 137 (R4, R13) | ended, 137 (R13) | ended, 137 (R13) |
| SIGIO or SIGUSR1 raised by the write, the fourth row | ended, 157 or 138 (R4, R13) | 70 (R4, R13) | 70 (R13); ended if `F_SETSIG` names an exempt signal or SIGKILL |
| SIGINT raised by the write, the fifth row | ended or 70, by timing: Y1 ended in 103 of 300 under load (R8) | 70 in 300 of 300 (R8) | as Y1, since SIGINT is exempt (not run) |
| SIGTERM sent as the write returns | ended, 143 (R13) | 70 (R13) | ended, 143 (R13) |
| SIGINT, SIGQUIT or SIGHUP from the terminal as the write returns | ended, 130, 131 or 129 (R13) | 70 (R13) | ended (R13) |
| SIGXCPU at the soft limit on processor time, as the write returns | ended, 152 (R13) | 70 (R13) | 70 (R13) |
| A timer set before the program started, SIGALRM, SIGVTALRM or SIGPROF, as the write returns | ended, 142, 154 or 155 (R13) | 70 (R13) | 70 (R13) |
| A signal whose default action ends the process, before step 1 | ended (signal(7), not run) | ended | ended |
| A signal while the trap waits on its write, not a withdrawal | ended or stopped (R4, R9) | 70: only SIGKILL ends it and only SIGSTOP stops it (R4) | 70 for SIGXCPU and a timer's signals; ended or stopped by those of termination and job control (not run) |
| A filter that refuses `exit_group`, refuses `write`, or answers `write` with KILL_PROCESS or TRAP | 139, 70, 159 or 159 (R11) | the same (R11 on the stand-ins) | the same (R11 on the stand-ins) |

The last row holds because the kernel unblocks a SIGSEGV it raises for a fault, and a SIGSYS it raises for a filter's TRAP, before it delivers them (knowledge; R11 on the stand-ins agrees).

**What each costs, by `PILLARS.md`'s order.**
- **Security and correctness.** Option 3 keeps the status 70 in more cases, and makes the fifth row's status certain where Y1 leaves it to timing. Neither leaves the status unstated: Y1's third text says where it is not specified, and option 3's would too, for SIGKILL, for any signal before step 1, and for filters. Every case option 3 adds needs a process that chose to have the program signalled: the owner of the other end named the program or its process group; or the terminal's INTR, QUIT or SUSP character was set to a byte of the message, which a new terminal's are not (R12: ^C, ^\ and ^Z); or a process sent the signal, or set the timer or the limit on processor time that raised it. A signal sent from outside reaches the window as the write returns only by its timing, since the window is two instructions and the time a write that does not wait takes. Through the fourth row, the same process can end the program with SIGKILL, which no mask holds (R4), so option 3 narrows the exclusion there and cannot remove it. Through the fifth row option 3 does remove it: the terminal sends only SIGINT, SIGQUIT and SIGTSTP, and option 3 exited 70 in 300 of 300 runs under load (R8). Neither option touches a security boundary: blocking signals in a process that is about to exit gives nothing to any process.
- **Performance.** The same: one constant of eight bytes, no instruction added.
- **Developer experience, and requirement 3.** Option 3 takes away a user's controls over a trap that waits on its write: Ctrl-C, Ctrl-Z and SIGTERM do nothing until the write ends (R4), and a background job's trap writes to its terminal despite `stty tostop` (R4). A supervisor that stops a stalled program with SIGTERM, and later SIGKILL, gets 137 from option 3, only later, and not 70. Y1 keeps every control a user has today.
- **Reliability and maintainability.** Option 3 needs no list of signals. Y1's list has two, with one reason that covers both: each is raised by the write without anyone arranging it.
- **Independence.** No difference.

**Also weighed: blocking SIGIO as well.** A set of SIGPIPE, SIGXFSZ and SIGIO would keep 70 for the fourth row's default signal and take no control a user has, since nobody stops a program with SIGIO. It would still withdraw 70 for SIGUSR1 and any other signal `F_SETSIG` names ("Any other value (including SIGIO) is the signal to send instead"), and for SIGINT by the fifth row, so the third text would not change. It would add to the set a signal that comes only by another process's arrangement, which is the line Y1 draws. Not put forward.

**Also weighed: the middle mask, every signal but those of termination and job control.** The guardian agent of `f955397` asked that it be weighed beside option 3 and Y1. Here it is the set of every signal `rt_sigprocmask` can block except SIGHUP, SIGINT, SIGQUIT and SIGTERM, which a user or a supervisor sends to end a program, and SIGTSTP, SIGTTIN, SIGTTOU and SIGCONT, which job control uses: `f8 bf c5 ff ff ff ff ff` at R+217, eight bytes changed, no instruction added. Which signals count as termination is itself a judgement; SIGALRM, for one, is what `alarm` sends to end a program that runs too long. R13 and R11 ran it as a stand-in for the signals sent as the write returns and for filters; the rest is from the runs of the other sets and signal(7).
- **Security and correctness.** It keeps 70 for SIGIO and SIGUSR1 by the fourth row, and for any other signal `F_SETSIG` names outside the exempt eight; a SIGIO sent to a process group the program belongs to, for which no process names the program itself (F_SETOWN(2const), knowledge), is among them. As the write returns, it keeps 70 for SIGXCPU and a timer's signals, and not for SIGTERM, SIGHUP, SIGINT or SIGQUIT (R13). It does not keep it for SIGINT by the fifth row, which it leaves to timing as Y1 does, nor for the fourth row when `F_SETSIG` names an exempt signal or SIGKILL. So the third text keeps both routes, the terminal's and the arranged one, and its examples change: SIGXCPU and a timer set before the program started could no longer end the trap after step 1, only before it.
- **Performance.** As Y1 and option 3.
- **Developer experience, and requirement 3.** It keeps the interrupt, the stop, SIGTERM, a hangup and TOSTOP. It takes away the others while the trap waits on its write: a timer set before the program started (R9's SIGALRM ends a stalled trap today), SIGXCPU, and a user-defined signal a supervisor might send. Requirement 3 names "ending or stopping a program whose trap waits on its write".
- **Reliability and maintainability.** A list of eight exemptions, each a judgement, which section 5.2's item 1 must name, the third step must encode and test, and a later runtime that uses signals (VTX-013) must keep. Y1's two signals share one reason; option 3 has no list.
- **Independence.** No difference.

So the middle mask removes neither route from the third text, keeps the fifth row open, and costs a list and the signals of timers over a stalled trap. Not put forward. If the owner chooses it, item 1 becomes "1. blocks every signal that `rt_sigprocmask` can block except SIGHUP, SIGINT, SIGQUIT, SIGTERM, SIGTSTP, SIGTTIN, SIGTTOU and SIGCONT, ignoring the result;", the third text's examples drop SIGXCPU and the timer for after step 1, and the record would write the texts and run R7 on them before acceptance; they are not written here.

**Recommendation: Y1's treatment.** For SIGIO and SIGUSR1, the fourth row: each comes only because a process made the program, or its process group, the owner of the other end of standard error, and that process can end the program through the same route with SIGKILL, which no mask holds (R4), so option 3 and the middle mask narrow that exclusion without removing it. For SIGINT, the fifth row, that reason does not hold, since the terminal sends only SIGINT, SIGQUIT and SIGTSTP. The case needs the terminal's INTR character set to a byte of the message, which a new terminal's is not (R12), and there option 3 does close it fully (R8: 70 in 300 of 300 under load), at the cost requirement 3 protects: every user's interrupt, stop and SIGTERM over a trap stalled on its write. The middle mask leaves it open. I weigh a case that needs that setting of the terminal below the controls every user has. For SIGTERM, SIGXCPU, a timer's signal and any other signal another process, the terminal or the kernel sends as the write returns, option 3 keeps 70 (R13), and the middle mask keeps it for SIGXCPU and the timers' signals and not for SIGTERM. Such a signal reaches the window only by its timing, and whoever sent SIGTERM, set the timer or set the limit asked for the program to be ended; Y1 ends it, with that signal's status instead of 70. I weigh 70 in that window below the same costs. Against the middle mask, which takes no interrupt, stop or SIGTERM, the weighing is closer: it would keep 70 for SIGIO and SIGUSR1, at the price of a list of eight judgements that section 5.2 must name and later runtimes keep, and of the end a timer or SIGXCPU gives a stalled trap today, while the third text keeps both of its routes. I weigh a narrowing that removes no route below that price. The owner may choose option 3's treatment, or the middle mask, instead.

**If the owner chooses option 3's treatment**, Y1 keeps the citation "(T1, Y1)" of its first text, its second text and the header, and item 1 becomes:

> 1. blocks every signal that `rt_sigprocmask` can block, ignoring the result;

and the third text becomes:

> A signal that is not blocked when it arrives can still end the process, and the status is then not specified: SIGKILL, which no process can block, and any signal that arrives before step 1.
> While the trap waits on its write, only SIGKILL can end the process and only SIGSTOP can stop it, and a trap in a background job writes its message to its terminal even when the terminal's TOSTOP setting would stop the job.
> The status is not specified either when a filter on system calls keeps one of the trap's calls from being executed, or ends or signals the process at one of them (Y1).

The bytes are R+217 to R+224, all eight, `ff`. T1 as amended changes to match, and the limitation statement loses the arranged signals and gains the controls lost. R7 applies these texts too (`apply-texts.py … option3`).

## Which row accepts it, and what the owner is told
Y1 changes the text of section 5.2 and T1: what a trap does (item 1), the status it gives (a new case), and what its guarantee covers (a new limit). That is the first row: a specification guardian's report of exactly what changes for a user, a reviewer agent's approval of the record, and the owner told, who may overrule it. Option 2, if it were taken instead, is of the first row too, since it changes section 5.2 and section 6.3. The record that carries the acceptance is this ADR, as "Decision authority" says since the owner's answer on F4.

The owner is told:
- **the question**, and that the accepted text does not decide it;
- **the observation**: 153, nothing written and a core file where allowed, today; 70 with the one byte changed (R1, R3, R5);
- **the answer and what it costs**: one byte of every executable, no instruction, no system call;
- **what a user sees change**: under a limit on file size with standard error a regular file, a trap gives 70 where today it gives 153; the text promises the status there and caps the message, without promising how much of it appears (R110-GPT-1);
- **that the third text withdraws a promise the old text made literally**: that the status is 70 whatever is arranged on standard error's other end, and whatever signal another process, the terminal or the kernel sends once the write has returned. For SIGKILL and SIGSTOP the promise was only literal: R4 shows that no routine can keep it against SIGKILL, which ends the compiler and the trap after the write returns. R9's timer, which ends a trap while its write waits, shows only that the class reaches the kernel: the fourth sentence already left that case out;
- **that withdrawing 70 for SIGIO, SIGUSR1 and SIGINT raised by the write, and for SIGTERM, SIGXCPU, a timer's signal or any other signal a mask can hold sent as the write returns, is a choice, Y1's**: option 3 keeps 70 against all of them (R4, R8, R13), at the cost of a user's interrupt, stop and SIGTERM over a trap stalled on its write, and it would add 70 for every signal a mask can hold while the trap waits, which the old text did not promise. The middle mask, every signal but those of termination and job control, keeps it for SIGIO, SIGUSR1, SIGXCPU and a timer's signals, and not for SIGINT, SIGTERM, SIGHUP or SIGQUIT (R13). Each case under each option, the recommendation, the reason for each signal, and the texts for option 3 are under "Withdrawing 70 where option 3 keeps it: a choice";
- **that until the third step merges**, the output of `vertex build` departs from section 5.2's step 1, with 153 where the text then says 70 ("Between acceptance and the implementing step");
- **that a filter on system calls that refuses `exit_group`** ends a trap with SIGSEGV, 139, after its message (R11), a case the third text states as outside;
- **what stays as it is**: SIGTTOU's stop, and a user's interrupt or stop from the keyboard while a trap waits;
- **the limitation statement** below that matches what is accepted.

## The limitation for a user of v0.1
VTX-011 carries one of these into the evidence for the release gate, according to what is accepted.

**If Y1 is accepted and implemented:**

> A program built by `vertex` v0.1 that traps exits with status 70 and writes its message to standard error as far as it can. Under a limit on file size (`ulimit -f`, `RLIMIT_FSIZE`) with standard error a regular file, the status is still 70; at most the part of the message before the limit is written, and none of it when the write would start at or past the limit. A trap waits as long as its write to standard error waits: on a full pipe whose reader has stalled, and, written from a background job to its terminal with `stty tostop` set, stopped until the job is brought to the foreground. The status is not guaranteed when a signal ends the program that was not blocked when it came, the trap blocking only SIGPIPE and SIGXFSZ and those only from its first system call on: for example one that another process, the terminal or the kernel sends (an interrupt typed at the terminal, the out-of-memory killer, SIGXCPU at a limit on processor time, a timer set before the program started), or one that its write raises because a process asked the system to signal the program when what it writes to changes (`O_ASYNC` with `F_SETOWN`, for example on the other end of a pipe). Nor is it guaranteed when a filter on system calls keeps one of the trap's calls from being executed, or ends or signals the process at one of them.

**If Y1 is refused and option 2's texts are accepted:**

> A program built by `vertex` v0.1 that traps exits with status 70 and writes its message to standard error as far as it can, except under a limit on file size (`ulimit -f`, `RLIMIT_FSIZE`) with standard error a regular file: when the trap's write would start at or past the limit, Linux ends the program with the signal SIGXFSZ unless the process that started it ignores or blocks that signal (in a shell, `trap '' XFSZ` before running it). The program then has no exit status, which dash and bash report as 153, writes no message, and, where core dumps are allowed, leaves a core file. A limit that falls inside the message cuts it short, and the status is 70. A trap waits as long as its write to standard error waits, as above, and the status is not guaranteed when a signal ends the program that was not blocked when it came, or when a filter on system calls keeps one of the trap's calls from being executed, or ends or signals the process at one of them, as above.

**If neither is accepted**, the routine and the text stay as they are. The statement is option 2's, with one sentence added: "The specification does not decide whether this departs from section 5.2, whose sentences point different ways (ADR-0014)." No conformance fixture tests the case either way.

## Beyond the question
These are things the accepted text does not decide, outside what this task asks, found by the runs and by the guardian agent of `dc8835c`. This record proposes nothing for them.
- **The compiler is ended by a signal its write to standard error raises through an owner arranged on the other end.** `vertex check bad.vtx`, status 1 otherwise, was killed by SIGIO, SIGUSR1 and SIGKILL when its standard error was a pipe whose read end had `O_ASYNC` set and named it as owner (R4). C13 says the status "does not depend on whether standard error can be written". Here the write succeeded, and the status still depends on standard error. ADR-0011 X4 and ADR-0012 do not cover the case, and VTX-034 does not change it. If Y1's third text is accepted, section 5.2 states such a limit and section 6.3 does not; Y1 narrows nothing that C13 promises ("How the texts are placed"). A task of its own could decide whether section 6.3 should say the same.
- **A signal and the status of a program that does not trap.** After Y1, section 5.2 alone says that a signal not blocked when it arrives leaves the status unspecified. Section 5.3, on a program whose `main` returns, says nothing of signals, and neither does section 6.3 for the compiler, though section 6.1 expects that "a signal ends the process" of it (O2). Section 5.3's status, the result modulo 256, is one that a signal can keep from holding, before Y1 as after. This record leaves section 5.3 without a sentence on it, for the reasons under "How the texts are placed". Whether the specification should say, of every program and of the compiler, that a signal which ends the process leaves its status unspecified is a question for a task of its own.
- **The compiler stops under TOSTOP.** Written from a background job to its terminal with TOSTOP set, `vertex check` was stopped by SIGTTOU, and gave 1 once continued in the foreground (R4). C13's "a write that blocks makes the compiler wait, as any write would" plausibly covers it. That is this record's reading, not a decision.
- **Core files.** Neither section 5.2 nor T1 says whether a trap may leave a core file. Today's routine leaves one under a limit on file size where core dumps are allowed (R5). With Y1 the trap's own write no longer does, since SIGXFSZ is blocked from step 1 on. Every other signal whose default action is to dump core can still leave one when it ends a trap while not blocked (signal(7), "Core": SIGABRT, SIGBUS, SIGFPE, SIGILL, SIGQUIT, SIGSEGV, SIGSYS, SIGTRAP, SIGXCPU and SIGXFSZ), where core dumps are allowed: any of them sent by another process, or named by `F_SETSIG` through the fourth row; SIGXFSZ sent before step 1; SIGQUIT from the terminal, typed or by the fifth row; SIGXCPU from the kernel at a limit on processor time; SIGSYS from a filter (`SECCOMP_RET_TRAP`), or a filter's `SECCOMP_RET_KILL_PROCESS`, which seccomp(2) says ends the process "with a core dump"; and SIGSEGV after a filter refuses `exit_group` (R11). R11 ran with `RLIMIT_CORE` 0, and no core file was looked for.

## Follow-up
Under the board's entry for VTX-028:
1. This record merges as Proposed, in its own pull request: done, pull request #110, `f6abea0`.
2. Y1's acceptance, with the three texts of section 5.2 and the header change applied to the specification, merges in a pull request of its own, after a specification guardian's report, a reviewer agent's approval of its exact head and the owner told: done, pull request #111, VTX-028's second step, merged as `54e2c4c`. It does not merge in the same window as VTX-034's acceptance, which changes the same header lines. The owner is told, as well, that withdrawing 70 for SIGIO, SIGUSR1 and SIGINT, and for a signal sent as the write returns, is a choice, and which was made.
3. Then code generation changes, tests first, as "What the implementing step does" says: VTX-028's third step, on the branch `feat/VTX-028-trap-mask` from `54e2c4c`, with its results under "Validation".
4. If Y1 is refused, this record says why, and option 2's texts are put forward in its place, or the case is left open with the third limitation statement. In either case VTX-011 carries the statement that matches.
5. Once Y1 is accepted, a pointer at ADR-0005 T1 to this record, as pull request #104 (`e612d55`) added one to ADR-0011 for ADR-0012's amendment of X3. ADR-0005 is outside VTX-028's paths, so the pointer is a change of its own, which the coordinator schedules; until then T1 reads as it did, with SIGPIPE alone, and only this record says how Y1 amends it. Since pull request #117, merged as `b1644a4`, ADR-0005 has the pointer, directly after T1 ("Amended since acceptance"); T1's own text is not edited.

No VTX-011 fixture assumes either answer before the acceptance merges.

## Consequences and risks
- Every executable changes by one byte under Y1. Nothing in the repository pins a whole executable's digest, and the golden listings that include `runtime()` change with the code, in the same commit of the implementing step.
- A process that sends a Vertex program SIGXFSZ while its trap waits on a write no longer ends it. The window is the trap's last system calls.
- A filter on system calls that refuses `exit_group` makes the routine run on into its data, and the trap ends with SIGSEGV after its message (R11). What happens then depends on the bytes after the call and the flags at the trap's entry. Y1 states the case as outside and does not change the routine for it: making the routine end some other way after a refused `exit_group` would be a fourth thing, against T1's "nothing else", and is not proposed.
- The third text bounds a guarantee in words that give its sources and routes by example. A reviewer may find the bound too wide or too narrow. Y1 stands without it, with the cost given under "What would change it".
- The stand-ins are the real output with bytes of data changed, not code generated with the change. The implementing step's own tests, on generated code, show the change, and the output of `vertex build` at that step is byte for byte the option 1 stand-in (`trap-pipe-xfsz`; "Validation").
- Everything was run on one kernel, 7.0.0-48. That SIGXFSZ comes only from `RLIMIT_FSIZE`, and the WebAssembly comparison, are knowledge and were not checked.

## Validation
- R1 to R5 and R8 to R10, on the output of `vertex build` at `576d2f4` and on the three stand-ins, through `orchestration/capped`: `docs/handoffs/evidence/VTX-028-observations.md`, with the scripts beside it, and the full outputs in `vertex-evidence/VTX-028/`.
- R11 and R12, for the acceptance, on the output of `vertex build` at `576d2f4` (the compiler is the same at `f6abea0`) for both traps, through `orchestration/capped`: `docs/handoffs/evidence/VTX-028-accept-runs.py` and the same observations file.
- R13, for the coordinator's request on `0166590`: stand-ins of both traps for Y1's set, the middle mask and option 3, and each signal of the table under "Withdrawing 70 where option 3 keeps it: a choice" sent at the write's return, and R11 run on the stand-ins, through `orchestration/capped`: `docs/handoffs/evidence/VTX-028-accept-runs.py` (`standins`, `window`, `seccomp`) and the observations file.
- R7 run again, and the checks of `docs/handoffs/evidence/VTX-028-accept-checks.py`, written before the texts changed and extended before they changed again for the reports on `f955397`, on this revision ("Applying the texts").
- After Y1's acceptance, the implementing step, VTX-028's third step (`docs/handoffs/evidence/VTX-028-observations.md`, "For the implementing step"):
  - its tests, in `compiler/codegen/elf/end_to_end/trap_file_size.rs`, for both messages, with standard error a regular file and the limit set by `/bin/sh`. The three regressions (a limit of 0 with the file empty, and a file appended to at the limit and one byte past it) failed before the change, every program ended by SIGXFSZ, and pass after it. The controls (the limit 1 byte past the end of the file, 1 byte before the end of the message and at its end; no limit; each regression's conditions with SIGXFSZ ignored or blocked by the parent; and the same write without the mask, ended by SIGXFSZ under each regression's conditions and exiting 70 under an ignoring or blocking parent) pass before and after it;
  - its mutation check, eleven mutations of the changed lines: all caught by the compiler's unit tests, and nine by the generated program's tests alone, the two left being option 3's and option 4's sets, which give 70 in every case those tests run and which only the golden listing pins;
  - its second computation: the set computed from the host's signal numbers, the routine disassembled and checked against section 5.2's steps, the output traced under a limit of 0 (`[PIPE XFSZ]`, `EFBIG`, `exit_group(70)`), and the output of `vertex build` found byte for byte the option 1 stand-in;
  - R14, for R111-4: `rt_sigprocmask` answered with success and not executed, by `SECCOMP_RET_ERRNO` with data 0, leaves the program as without step 1 ("What stays outside any answer").
- `orchestration/checks.sh` on this record's head. Its output is reported to the coordinator and kept outside the repository, since a file cannot hold the output of a run on the commit that adds it.

## Review
**The reviewer agent's report on `c7a23d9`** (pull request #110): approved to merge as Proposed, with nonblocking suggestions. It reran R1 (on tmpfs), R3, R4, R5 and R7 and found the same results and digests. It agreed that the accepted text does not decide the case, and added that no reading keeps all the accepted text consistent. Each finding, with the coordinator's disposition, and what this revision does:
- **That no reading keeps the text consistent** was made only under option 2's cost. It is now stated where the text's reading is ("What the accepted text decides and what it does not").
- **F1**, confirmed: the lines of `docs/handoffs/evidence/VTX-028-observations.md` meant to show each case's starting state were cut at a tab and held no values, and its heading called the stand-in script's offsets 1-based. The lines now hold the values from `out/matrix.tsv`, and the heading says which offsets count from 0 and which from 1.
- **F2**, confirmed: Y1's third text named only "another process", which leaves out what the terminal and the kernel send: the out-of-memory killer, SIGXCPU at `RLIMIT_CPU`, and timers that survive `execve` (alarm(2), setitimer(2), read here). The text now gives its sources as examples and names the terminal and the kernel. "What stays outside any answer", T1 as amended, the limitation statements and the placement notes say the same. R9 runs the timer case. The note on section 6.3 under "How the texts are placed" now agrees with "Beyond the question", and R7 applies the new text.
- **F3**, confirmed: (a) the class table lacked the case of standard error the master of the writer's own controlling terminal. It now has the case as its fifth row, with the reviewer agent's observation credited and this record's own run, R8. The heading no longer claims every signal. (b) The `F_NOTIFY` route is now marked as knowledge, since F_NOTIFY(2const) says only that "the process" is signalled.
- **F4**, confirmed, and the owner's: whether Y1's acceptance needs an RFC or this ADR with the first row's procedure is a governance question. The coordinator asked the owner, for this record and VTX-034's ADR-0016 together. The owner answered on 2026-12-18, as the coordinator reports in pull request #110, that an ADR with the first row's procedure is enough for these two records only; `GOVERNANCE.md` and the RFC skill are unchanged. "Decision authority" records the answer.
- **F5**, confirmed: the record had nothing on what other languages chose. "What other runtimes do" now gives CPython, run (R10), the Rust runtime and C, from ADR-0011's runs, and Go and WASI as knowledge.

**The reviewer agent's report on `cacdc70`** (pull request #110, the same agent): approved to merge as Proposed, with nonblocking suggestions. It found each earlier finding answered, and the owner's answer on F4 recorded no wider than the coordinator's report. What this revision does:
- **G1**, confirmed: the fifth row of the class table gave "70 in 50 of 50" as the outcome for today's output and option 1. It depends on timing. Under CPU load the reviewer agent saw today's output killed by SIGINT in 182 of 300 runs and option 1 in 233 of 300, and R8 under load saw 111 and 103 of 300; option 3 exited 70 in every run. The row's cells and option 3's strongest case now give these counts. Y1's text does not change: its first sentence and "from the terminal" cover the case.
- **G2**, confirmed: "Which row accepts it" still said the record was not settled, and "Beyond the question" still listed it. The first now says the record is this ADR, as "Decision authority" does; the second is removed, since the runs did not find it.
- **G3**, confirmed: the promise the third text withdraws is now shown by R4's SIGKILL, which comes after the write returns. R9 is cited only for the class, since its timer fires while the write waits, a case the fourth sentence already left out.

**The reports on `dc8835c`, the head that merged as Proposed** (pull request #110): the reviewer agent approved with no new findings (comment 7857496592). A Claude specification guardian agent found the merge as Proposed ROUTINE, found accepting Y1 of the first row, which this ADR meets under the owner's answer on F4, and listed seven points the acceptance owes (comment 7857861867). The coordinator's dispositions there put all seven on this step, and points 2 and 3 before the owner is told. ChatGPT approved the merge as Proposed only, in a cross-vendor static review, with R110-GPT-1 and a note on the implementing step's tests (review 6440995837). The guardian agent's and ChatGPT's reviews ran nothing; the Claude reviews are same-vendor. Each point, checked before acting on it, and what this revision does:
- **Point 1, that Y1 narrows nothing C13 promises**, which the record only implied: confirmed. "How the texts are placed" now says so and why: C13's promise is in its own sentences, which Y1 does not change; its cross-reference says the rules agree and does not make section 5.2's text part of section 6.3; and C13 never spoke of signals sent to the compiler, which O2 expects. The check confirms section 6.3 unchanged.
- **Point 2, that "only literally" is true for SIGKILL and SIGSTOP alone**, since option 3 keeps 70 for SIGIO, SIGUSR1 and SIGINT: confirmed against R4 and R8. "Withdrawing 70 where option 3 keeps it: a choice" sets out the choice with its cost by `PILLARS.md`'s order, weighs blocking SIGIO alone, recommends Y1's treatment, and quotes the texts for option 3's. R12 was run for it: a new terminal's INTR, QUIT and SUSP characters are in neither message. The owner-told list says it is a choice. The choice is the coordinator's and the owner's, not this record's.
- **Point 3, that "a signal the trap does not block" promised 70 against a SIGXFSZ or SIGPIPE sent before step 1**: confirmed. The third text, T1 as amended, option 1's undecided cases, the answer and both limitation statements now say "not blocked when it arrives", and the third text names SIGPIPE and SIGXFSZ before step 1. "What stays outside any answer" has the case.
- **Point 4, that "which the routine ignores" was false of a refused `exit_group`**: confirmed, with the generated bytes and a run, R11. Nothing follows the call in the routine; the next bytes, the first message's "ve", are `jbe` +0x65, which the flags of both trap entries take, to zeros past the end of the file; the program is killed by SIGSEGV at address -1, with RIP at R+246, after its message. "What stays outside any answer" now gives each action of a filter on each call as run. The third text's last sentence then said "acts on the trap's calls", as the limitation statement did; it was narrowed after the reports on `f955397` (below).
- **Point 5, that the list still cites "(T1)" alone, where ADR-0005's T1 names SIGPIPE only**: confirmed. The sentence before the list becomes "(T1, Y1)", part of the first text. It is the only place in the specification that cites T1 (`grep`).
- **Point 6, that "With Y1 the case no longer arises" holds for SIGXFSZ only**: confirmed against signal(7) and seccomp(2). "Beyond the question" now names the signals whose default dumps core and how each can reach a trap.
- **Point 7, that after Y1 section 5.2 alone says a signal leaves the status unspecified, and "Beyond the question" named only section 6.3**: confirmed. "How the texts are placed" decides that section 5.3 needs no such sentence for Y1, and why; "Beyond the question" names sections 5.3 and 6.3 and leaves the general question to a task of its own.
- **R110-GPT-1, that "the part before the limit appears" turned a best-effort message into a promise of its length where another error or a short write comes first**: confirmed. The second text is now two sentences: the status is 70 under a limit, and where the limit applies to standard error it caps how much of the message can be written, "at most the part before the limit". The best-effort sentence stays. T1 as amended, option 1's change and the first limitation statement say the same.
- **ChatGPT's note on the implementing step**: "What the implementing step does" now asks for tests at, below and past the limit for both trap messages, with regressions that fail on today's routine kept apart from controls that pass on both. The handoff carries it as what the third step owes.

**The reports on `f955397`, pull request #111** (`261a313` with the coordinator's board commit): a fresh Claude reviewer agent approved with nonblocking suggestions, R111-1 and R111-2 (comment 7915294463). A Claude specification guardian agent found it of the first row, which this ADR meets under the owner's answer on F4, so that the owner is told, with points to fix before the merge (comment 7915302775). Both are same-vendor agent reports; the guardian agent ran nothing. The coordinator's dispositions sent every point below to this revision. Each, checked before acting on it, and what this revision does:
- **R111-1, that the recommendation gave the SIGKILL reason for SIGINT too**: confirmed. The fifth row's route is the terminal's line discipline, which sends SIGINT, SIGQUIT or SIGTSTP and never SIGKILL, and R8 shows option 3 closing it in 300 of 300 runs. The recommendation now gives the SIGKILL reason for the fourth row only, SIGIO and SIGUSR1, and SIGINT its own: R12's condition, and that option 3 closes the case fully at the cost requirement 3 protects. The cost of option 3 under correctness says the same. The handoff's line on it is corrected.
- **R111-2, that option 2's fourth text replaced a "(Y1)" the first sentence does not have, and kept "SIGPIPE and SIGXFSZ among them when they arrive before step 1", which implies SIGXFSZ is blocked from step 1 on, where option 2 blocks SIGPIPE alone**: confirmed, with `f955397`'s `apply-texts.py` and record (`option2`): the copy's section 5.2 holds both "1. blocks SIGPIPE with `rt_sigprocmask`" and that sentence. Option 2's fourth text is now quoted in full, with SIGPIPE alone and "(ADR-0014)", and R7 applies it.
- **The guardian agent on the third text's last sentence, that "acts on the trap's calls" reaches `SECCOMP_RET_ALLOW` and `SECCOMP_RET_LOG`**, which seccomp(2) lists among a filter's actions, so that read that way the status was unspecified under any filter, a container runtime's default among them: confirmed. The words proposed, a filter that "makes one of the trap's calls fail, or ends or signals the process at one of them", leave out one case: seccomp_unotify(2) lets a supervisor answer a call with a spoofed success that the kernel does not execute, and a spoofed success of `rt_sigprocmask` leaves the program as without step 1. The sentence now says a filter that "keeps one of the trap's calls from being executed, or ends or signals the process at one of them", which reaches an error, a kill, SIGSYS and a spoofed answer, and not ALLOW, LOG or a supervisor's CONTINUE, all of which let the call be executed. Y1's text, T1 as amended, option 2's and option 3's texts, the limitation statements and the specification change together, and R7's copy equals the specification.
- **The guardian agent on section 5.3, that "the result modulo 256" does state a status**: confirmed. The reason given was wrong. "How the texts are placed" now says that section 5.3 states a status a signal can keep from holding, as before Y1, and leaves it without a sentence for three reasons: Y1 changes no word of it; the question is the one section 6.3 leaves open for the compiler, better answered once for both; and a reading that binds the status against SIGKILL cannot be the text's. "Beyond the question" says the same.
- **The guardian agent on point 2: the third bullet, signals during the wait, is not a withdrawal; and the middle mask is not weighed**: both confirmed. The bullet now says the old text already left those signals out, and that option 3 would add a promise there. The middle mask, every signal but SIGHUP, SIGINT, SIGQUIT, SIGTERM and the four of job control, is weighed by `PILLARS.md`'s order: it keeps 70 for SIGIO and SIGUSR1, a group-owned SIGIO among them, leaves SIGINT by the fifth row open, takes away a timer's or SIGXCPU's end of a stalled trap, and brings a list of eight judgements. Not put forward. The recommendation stays Y1's, with the reason now given for each signal.
- **The guardian agent on what lies outside the task's paths**: confirmed, both. "Between acceptance and the implementing step" says that until the third step merges the output of `vertex build` departs from section 5.2's step 1, as ADR-0012 said of the command before its fix and ADR-0011 of the command's departure from C13, and the owner is told. The handoff's sentence that ADR-0011 and ADR-0012 left the records they amended unedited was false: pull request #104 (`e612d55`) added to ADR-0011 a pointer to ADR-0012's amendment of X3. It is corrected, and a pointer at ADR-0005 T1 is Follow-up 5.
- **The guardian agent's section 7, pull request #90**, which awaits the owner and would make the first row need the other vendor's review, so that if it merged first this would need the owner's decision: outside this record's paths and decisions. The header and status name the first row as `GOVERNANCE.md` states it on `main` at this revision; the coordinator's disposition is to read it again before the merge and, if #90 has merged, to put this pull request to the owner.

**The coordinator's request on `0166590`**, after this record's author reported a case it had left out: the list under "Withdrawing 70 where option 3 keeps it: a choice", from which the owner is told the choice, did not have a signal that another process, the terminal or the kernel sends as the write returns. What this revision does:
- **SIGTERM, SIGXCPU and a timer as the write returns**: confirmed, the guardian agent of `f955397` had listed them in its section 1, and the list left them out. The list now has the case, and R13 runs it: each signal sent with `kill` at the write's syscall-exit-stop, on both traps and on stand-ins for Y1's set, the middle mask and option 3. Today and with Y1 each ended the trap; option 3 gave 70 for all but SIGKILL; the middle mask gave 70 for SIGXCPU, the timers' signals, SIGIO, SIGUSR1 and SIGUSR2, and was ended by SIGHUP, SIGINT, SIGQUIT, SIGTERM and SIGKILL, as written before the run.
- **Every other case of the guardian agent's section 1**: SIGKILL, the fourth and fifth rows, and a filter refusing `exit_group`. A table now gives each case under each option. R11 run on the stand-ins shows that a filter's outcome does not depend on the set. The answer, the cost of option 3, the middle mask, the recommendation, what the owner is told and Follow-up 2 now say the same.
- **A tracer that changes a call's arguments**: named once, under "What stays outside any answer". Section 5.2's last sentence is not widened for it.
- `accept-checks.py` has a check for each of these, marked "#0166590", run before the texts changed (14 of 75 failed) and committed with them, as the coordinator asked for one commit.

**R111-4, for the implementing step**, as the coordinator's brief for VTX-028's third step gives it: the argument that a spoofed success of `rt_sigprocmask` leaves the program as without step 1, on which the filter sentence's words "keeps one of the trap's calls from being executed" rest, was from the manual page alone. The third step runs it as R14, with `SECCOMP_RET_ERRNO` and data 0, which answers the call with success without executing it, on the output of `vertex build` with Y1's set: `rt_sigprocmask` returned 0, and the program was killed by SIGPIPE with the reader gone and by SIGXFSZ under a limit of 0 ("What stays outside any answer"; `docs/handoffs/evidence/VTX-028-code-runs.py`). A supervisor's answer through seccomp_unotify(2) is still not run. No text of Y1 changes for it.
