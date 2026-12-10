# ADR-0011 — A limit on file size: what `vertex` does when a write would pass it
Status: by answer. Each answer has its own status line, so that the two can be accepted one by one.
- X1, what the specification says: Proposed.
- X2, what the command does: Proposed.

Date: 2026-12-10 (proposed; revised the same day, before review, to weigh option (g), which the coordinator asked for, and which became X2)
Authors: Claude (Claude Code; implementer agent; task VTX-025)
Reviewers: to be a Claude specification guardian agent and a Claude reviewer agent. Both are same-vendor agent reviews, not independent ones. None has reported yet.
Decision authority (owner or delegated agents): the coordinator, under GOVERNANCE.md ("Delegated engineering authority"), by the procedure of `.claude/skills/vertex-rfc/SKILL.md`.
- X1 adds specification text and changes what a conforming compiler may do: under the accepted text read literally, the command must exit with a status of section 6.3 in the cases below, and X1 lets it be ended by the operating system instead. It is the first row of that skill's table: a specification guardian's report of what changes for a user, a reviewer agent's approval, and a report to the owner, who may overrule it.
- X2 adds no specification text. It chooses what this command does inside what X1 leaves open, and adds no ground of refusal. It is the second row: a specification guardian's verdict that it leaves the meaning of the language alone, and a reviewer agent's approval. The guardian is asked in particular whether X2's writer mode, which no user can reach, leaves section 6.1's command lines alone (see X2).

Decision evidence (PR and reviewed SHA): none yet. The record is put forward as Proposed in a pull request of its own (the board's acceptance of VTX-025). Its acceptance, with X1's specification text, is a later pull request, and any code a third.

Supersedes: none. Once accepted, and not before, X1 amends ADR-0010 C2 and C13 and ADR-0006 O6 (see "Amendments"), and answers the open question of ADR-0010, "a limit on file size". None of them is edited.

## Question
Under a limit on the size of the files a process may write (`ulimit -f`, `RLIMIT_FSIZE`), with the signal SIGXFSZ at its default, a write past the limit ends the `vertex` command, which then exits with none of the statuses of section 6.3. What should the specification say about it, and what should the command do?

## Context
ADR-0010 left this open ("Open question: a limit on file size") and named a task of its own for it, VTX-025. The guardian of that record found `build` under `ulimit -f 0`, its reviewer under `ulimit -f 1`, and the guardian of pull request #53 found `vertex --help >file` under `ulimit -f 0`.

**How it was observed.** The command was built in the task's worktree at `cc85c8b`, whose code is `main` at `ef2e40a`, with `orchestration/capped cargo build --locked -p vertex-cli` (debug profile). The toolchain is Rust 1.100.1, the one CI pins (`RUST_TOOLCHAIN` in `.github/workflows/ci.yml`; the repository has no `rust-toolchain.toml`). The host is Linux 7.0.0-43, x86-64, and every run was as an ordinary user (uid 1000), on `tmpfs`, with umask 002. Every run of the command, and of every prototype below, went through `orchestration/capped`, from shell scripts in a scratch directory outside the repository; the outputs quoted here are what those runs printed. The handoff of VTX-025 lists the scripts and their outputs. `/bin/sh` is dash; bash is 5.3.9.

**What `capped` does to the case.** It sets `ulimit -v` and, where systemd can make a user scope, a memory limit on a cgroup, under `nice` and `timeout` (uutils 0.10.0). It sets no limit on file size. Inside it the limit is unlimited and SIGXFSZ is at its default: a `grep` run inside reads `SigIgn: 0000000000000000` and `Max file size unlimited unlimited`, and ignored dispositions are inherited across `fork` and `exec`, so no process above it ignores the signal. Each limit below was set by a shell inside `capped`.

**The sizes.** `examples/factorial.vtx` builds to a 739-byte executable, and the usage of `--help` is 70 bytes. dash's `ulimit -f` counts 512-byte blocks and bash's 1,024-byte blocks, so dash's `ulimit -f 1` allows 512 bytes, bash's allows 1,024, and dash's `ulimit -f 2` is the first limit of dash that lets the executable through. `prlimit --fsize=N` sets a limit of N bytes.

### What happens to the executable and the usage
`vertex build factorial.vtx -o keep.out`, with `keep.out` holding 15 bytes of an old output, and `vertex --help >usage.txt`, each started as a child of the shell that set the limit (status as that shell's `$?`):

| Command | Shell, limit | SIGXFSZ default | SIGXFSZ ignored (`trap '' XFSZ`) |
| --- | --- | --- | --- |
| `build` | dash 0, bash 0 | 153; a 0-byte `.vertex-<pid>-<hex>.tmp` left; `keep.out` unchanged | 2, `vertex: keep.out: cannot write the output: File too large (os error 27)`; nothing left; `keep.out` unchanged |
| `build` | dash 1 (512 bytes) | 153; a 512-byte temporary file left; `keep.out` unchanged | 2, the same line; nothing left; `keep.out` unchanged |
| `build` | dash 2 and 3, bash 1 and 2 | 0; `keep.out` is the 739-byte executable, the same bytes as a build without a limit | 0, the same |
| `build` | `prlimit --fsize=738` | 153; a 738-byte temporary file left; `keep.out` unchanged | not run |
| `build` | `prlimit --fsize=739` and `740` | 0 | not run |
| `--help >usage.txt` | dash 0, bash 0 | 153; `usage.txt` empty | 2, `vertex: cannot write the usage: File too large (os error 27)`; `usage.txt` empty |
| `--help >usage.txt` | dash 1 to 3, bash 1 and 2 | 0; the 70 bytes written | 0, the same |
| `--help >usage.txt` | `prlimit --fsize=69` | 153; 69 of the 70 bytes written | not run |
| `--help >usage.txt` | `prlimit --fsize=70` and `71` | 0 | not run |

The line "File size limit exceeded" is the shell's. dash writes it to the descriptor 2 of the command it ran, since it makes the command's redirections in itself; bash writes `bash: line 5: <pid> File size limit exceeded   <command>` to its own. The command writes nothing: it is gone.

**The mechanism**, traced with `strace` under dash's `ulimit -f 1`:

```text
openat(AT_FDCWD, "./.vertex-1272059-1a74290372dc3a0d.tmp", O_WRONLY|O_CREAT|O_EXCL|O_CLOEXEC, 0777) = 3
write(3, "\177ELF\2\1\1\0"..., 739) = 512
write(3, "]\303L\215\5\210\0\0"..., 227) = -1 EFBIG (File too large)
--- SIGXFSZ {si_signo=SIGXFSZ, si_code=SI_USER, si_pid=1272059, si_uid=1000} ---
+++ killed by SIGXFSZ +++
```

A write that starts below the limit and would pass it is cut short at the limit, with no signal. The next write, which starts at the limit, fails with `EFBIG` and raises SIGXFSZ, and SIGXFSZ's default action ends the process. The command's `write_all` makes that second write. With SIGXFSZ ignored the same `write` returns `EFBIG`, the command reports it, removes the temporary file and exits 2, as section 6.3 says. In the same trace the runtime's only `rt_sigaction` for SIGPIPE or SIGXFSZ sets SIGPIPE to `SIG_IGN`.

### Every other write that the limit reaches
The command writes regular files in three places: the temporary file of `build`, standard output for `--help` and `-h`, and standard error. Reading the source is not limited. Under limit 0 unless the row says otherwise, dash and bash alike; with the default, the status is 153 and the process was ended by SIGXFSZ (signal 25):

| Case | SIGXFSZ default | SIGXFSZ ignored |
| --- | --- | --- |
| `check bad.vtx 2>check.err` | 153, `check.err` empty | 1 |
| `build bad.vtx -o out 2>build.err` | 153 | 1 |
| `vertex frob 2>usage.err` (a usage error) | 153 | 2 |
| `check ok.vtx 2>ok.err` (nothing to write) | 0 | 0 |
| `build factorial.vtx -o keep.out 2>build.err` | 153; a 0-byte temporary file left, ended before any line | 2; nothing left; the line lost |
| `--help >usage.txt 2>help.err` | 153 | 2; the line lost |
| `check many.vtx 2>many.err`, 50 diagnostics, 3,092 bytes, dash `ulimit -f 1` | 153; `many.err` holds the first 512 bytes (`write(2, …, 3092) = 512`, then `EFBIG` and the signal, traced) | 1; 512 bytes |
| the same, bash `ulimit -f 1` | 153; 1,024 bytes | 1; 1,024 bytes |
| `check bad.vtx 2>>big.err`, `big.err` already 1,024 bytes, dash `ulimit -f 2` | 153; `big.err` unchanged | 1 |
| `--help >>big.txt`, `big.txt` already 1,024 bytes, dash `ulimit -f 2` | 153 | 2 |
| `--help` after the shell wrote 1,024 bytes to the same standard output, dash `ulimit -f 2` | 153 | 2 |
| `--help 1<>big.txt`, `big.txt` 2,048 bytes, opened at offset 0, dash `ulimit -f 2` | 0; the usage at offset 0, the file still 2,048 bytes | 0 |
| `check bad.vtx` with standard error a FIFO | 1; the diagnostic read from the FIFO | 1 |
| `--help` into a FIFO, into a pipe (bash), into `/dev/null` | 0; 70 bytes read from the FIFO and the pipe | 0 |

So:
- **Standard error** is reached whenever it is a regular file: `check`, `build` and a usage error are ended by SIGXFSZ, where section 6.3 (C13) says "The status does not depend on whether standard error can be written."
- **Pipes, FIFOs and `/dev/null` are not limited.** Only regular files were seen to be.
- **The limit is on the position a write starts at, not on the size of the file.** A file opened for appending, or at an offset, at or past the limit ends the process at its first write, however short; a file larger than the limit written at offset 0 is not stopped.

### The temporary file left behind
After two builds ended by SIGXFSZ and two without a limit, in one directory:

```text
-rwxrwxr-x   512 .vertex-1295767-41d0e6e9dc486a98.tmp
-rwxrwxr-x     0 .vertex-1295771-4fb2a9a6d4bbf255.tmp
-rwxrwxr-x   739 prog
-rwxrwxr-x   739 other
```

- **Its mode is the output's**: 0777 less the umask, since it is the file that would have been renamed.
- **Its size is the limit in bytes**, or 0 under limit 0.
- **`file` describes a cut-off one as it describes a finished one**: for the 512-byte leftover and for `prog` alike, "ELF 64-bit LSB executable, x86-64, version 1 (SYSV), statically linked, no section header". The 0-byte one is "empty".
- **Only its name tells it apart**: `.vertex-<process>-<16 hexadecimal digits>.tmp`, hidden from `ls` by its leading dot. C10 of ADR-0010 makes that name not normative.
- **A later build does nothing with it.** It makes a new name with `O_CREAT|O_EXCL`, neither reusing nor removing a leftover, so each build that is ended leaves one more. Each is at most the limit's size.
- The leftover was not run.

### What the accepted text says
- Section 6.1 (O2): "The output path therefore names either what it named before the build or the complete executable, however the compiler process ends", and "if a signal ends the process, a temporary file may remain". Both hold in every case above.
- Section 6.3, row 2: status 2 for "an output that cannot be written" and for "the usage of `--help` or `-h` when it cannot be written". C12's sentence: "Any other failure to read the source or to write the output that the operating system reports to the compiler, such as a full disk or a quota, is status 2."
- Section 6.1, C2: `--help` and `-h` "exit with status 0, or with status 2 if the usage cannot be written".
- Section 6.3, C13: "The status does not depend on whether standard error can be written."

**What it does not decide.** Whether a process ended by a signal that its own write provoked has departed from these sentences. Two readings are open:
- **It has departed.** Row 2, C2 and C13 say what the compiler exits with, and SIGXFSZ can be prevented by the compiler itself, as the Rust runtime prevents SIGPIPE. ADR-0010 rejected dying by SIGPIPE for standard error, C13's option (c), because "the shell sees 141, which is not one of the four statuses". On this reading the command departs from the accepted text in every "default" cell above that says 153.
- **The case is outside them.** O2 expects that "a signal ends the process", and the statuses say how the compiler exits when it exits. SIGXFSZ ends it before the operating system "reports" anything to it, so C12's sentence does not reach the case either, as ADR-0010 said.

Nothing in the text chooses between them. That is the gap X1 closes. Under either reading, nothing here damages an output, and no status 0 or 1 is given for an output or a usage that was not written.

### What other compilers do
Run here under dash's `ulimit -f`, each over an existing output `prog`, with `TMPDIR` in the case's directory:

| Compiler | Limit | SIGXFSZ default | SIGXFSZ ignored |
| --- | --- | --- | --- |
| gcc 15.2.0 | 0 and 1 | cc1 ended; the driver writes "gcc: internal compiler error: File size limit exceeded signal terminated program cc1" and exits 4; `prog` unchanged; nothing left | cc1 reports "error closing …/cc….s: File too large", exits 1; `prog` unchanged |
| gcc 15.2.0 with GNU ld 2.46 | 8 (4 KiB) | ld ended; "collect2: fatal error: ld terminated with signal 25 [File size limit exceeded]", exit 1; **`prog` replaced by 848 bytes of partial output** | "final link failed: File too large", exit 1; **`prog` gone** |
| rustc 1.100.1 | 0, 1 and 8 | rustc itself ended, 153; `prog` unchanged; its object file `prog.hello.<hash>-cgu.0.rcgu.o` left beside it, cut at the limit | "rustc-LLVM ERROR: IO failure on output stream: File too large", exit 101; the object file left |

gcc's driver survives only because the processes that write are its children, which is option (g) below; neither compiler ignores the signal in the process that writes. GNU ld destroys the previous output under the limit, which O2 forbids `vertex` to do and which it does not do.

### A related case outside this task: the generated program's trap
A program built by `vertex` that traps writes its message to descriptor 2 and exits 70. Section 5.2 (ADR-0005 T1) calls the status "the guarantee". Its trap blocks SIGPIPE, and nothing else. `return 1 / 0` built and run:
- with no limit and `2>file`: 70;
- under `ulimit -f 0` with `2>file`, SIGXFSZ default: **153**, ended by the signal at its `write`;
- the same with SIGXFSZ ignored: 70;
- with standard error a pipe: 70.

That is section 5.2 and code generation, outside VTX-025's paths, and this record does not decide it. "Follow-up" proposes a task for it.

## Requirements
1. **O2 holds in every case.** The output path names what it named before or the complete executable. It already does, and every option must keep it.
2. **No status 0 or 1 for an output or usage not completely written.** For standard error, the status describes the source (C13) wherever the command can keep it so.
3. **The command is built with the standard library alone and without `unsafe`.** The workspace sets `unsafe_code = "forbid"` and has no external crates, and ADR-0010's requirement 6 says the same of its answers. Relaxing either is not this record's to decide. Linux x86-64 is the only target (section 6.2: "On Linux, the only target of this version").
4. **Where the specification leaves a case open, it says so** (ADR-0010, requirement 1), and the record states what that leaves for a user of v0.1, for VTX-011 to carry into the evidence for the release gate.
5. **Nothing the limit allows is refused.** No status 2 is given for a write that would have fitted.
6. **No measurable cost to an ordinary `check` or `build`.**

## Options
Each is weighed against the ordered priorities of `PILLARS.md`: security and correctness, performance, developer experience, reliability and maintainability, independence. Every prototype was built outside the repository, run through `orchestration/capped`, and is listed in the handoff. The statement under "Limitation it leaves" is what a user of v0.1 would be told if that option were the answer; it is given for every option that leaves any part of today's behaviour.

### (a) The command ignores SIGXFSZ
With the signal ignored, every case above takes the "ignored" column: `build` and `--help` give 2 with their lines, standard error loses what it cannot write and keeps the status, and no temporary file is left. That is what sections 6.1 and 6.3 already say, so no specification text would be needed. The question is how.

**The installed standard library has no way to set a signal's disposition.** Neither `rust-docs` nor `rust-src` is installed with the toolchain (`rustup doc --path --std`: "`rust-docs` not installed"). So the toolchain's own `rustdoc` rendered every public item of `std::process`, `std::os::unix`, `std::os::linux`, `std::os::fd`, `std::io`, `std::fs`, `std::env`, `std::panic` and `std::thread` from the installed library's metadata, 286 pages. In them:
- Of `std::os::unix::process::CommandExt`'s methods, only `pre_exec` and the deprecated `before_exec` run code where a disposition could be set, and both are `unsafe fn`.
- `ChildExt::send_signal` sends a signal and is nightly-only.
- Nothing else sets, ignores or blocks a signal: every other mention of a signal reads an exit status or describes one.

So the ways are:
- **(a1) A foreign call in the process**: `signal(SIGXFSZ, SIG_IGN)` through an `extern` declaration of the C library's function, about five lines.
  - It needs `unsafe`. Under `#![forbid(unsafe_code)]`, rustc 1.100.1 refuses even a declaration of it as `safe fn` inside an `unsafe extern "C"` block: "error: usage of an `unsafe extern` block". The `libc` crate would add an external crate and still need `unsafe`.
  - Built without the `forbid`, the prototype writes 739 bytes under `ulimit -f 0` and gets "File too large (os error 27)", status 2.
  - It closes the case on every system, for every write. It is not available while `unsafe` is forbidden.
  - Limitation it leaves: none.
- **(a2) Re-executing through a shell**: when `/proc/self/status` shows SIGXFSZ not ignored, the command replaces itself, with the safe `CommandExt::exec`, by `/bin/sh -c 'trap "" XFSZ; exec "$0" "$@"'` with its own path and arguments. An environment variable stops a second round. The arguments reach the shell as positional parameters, never as script text.
  - The safe prototype gives status 2 with `EFBIG` under limits 0 and 512 bytes.
  - It costs about 1.1 ms on every run: 500 starts took 0.88 to 0.94 s against 0.35 to 0.41 s without it. That is about as long as a whole `vertex check ok.vtx` of the debug build, 0.53 to 0.56 s for 500.
  - Every run then executes a second program, `/bin/sh`, outside the project (independence; security, since the command's behaviour now depends on it). It reads `/proc`.
  - It re-executes whatever file is at the path then. If the compiler was replaced since it started, a different version runs; if it was deleted, the `exec` fails.
  - The program's name in `argv[0]` changes.
  - Where any of these fails (no `/bin/sh` at that path, no `/proc`, a deleted file, a shell that refuses the `trap`), it falls back to today's behaviour, so the specification would still have to leave those cases open.
  - `env --ignore-signal=XFSZ` in place of the shell works on this system (uutils `env` 0.10.0) and has the same costs, plus a dependency on the version of `env`.
  - Limitation it leaves: as (d), for systems where the re-exec cannot be made.

### (b) Look before writing
Before writing, the command reads the soft limit from `/proc/self/limits`, safe and Linux-only, and refuses with status 2 when what it is about to write would pass it. The safe prototype:
- **The executable**: the length is known, and the temporary file is new, so the write starts at 0. Under 512 bytes, "739 bytes at 0 would pass the limit of 512", status 2. Under 1,024 bytes it is written, status 0.
- **The usage**: the position a write to standard output starts at is not the length. It is the file's offset, or its size when it was opened for appending. The prototype reads both from a duplicate of descriptor 1 (`stream_position`, `metadata`) and the append flag from `/proc/self/fdinfo`. `--help >>big.txt` with 1,024 bytes under 1,024: refused, status 2. `1<>big.txt`, 2,048 bytes at offset 0: written, status 0. A pipe: no look, written.
- **Standard error**: what will be written is not known in advance, but the same look can be made before each write, and what would start at or past the limit not written.
- **It costs nothing measurable**: 500 runs with the look and without it each took 0.357 to 0.365 s.

**It narrows the case and does not close it:**
- **The limit can change between the look and the write.** In the prototype, with no limit at the look and `prlimit --pid <pid> --fsize=0:` during a one-second pause before the write, the write was ended by SIGXFSZ, 153.
- **A file opened for appending can grow** by another process's writes between the look and the write, as a log shared by parallel jobs does.
- **Without a readable `/proc`** there is nothing to look at. The command must then either write as today or refuse every write, and refusing would break `build` wherever `/proc` is not mounted. So it writes as today. That case was argued, not run.
- Limitation it leaves: the command can still be ended by SIGXFSZ in those three cases, with what (d) says of the output path and the temporary file.

### (c) A temporary file that the signal cannot leave behind
The executable would be written to an unnamed file, opened with `O_TMPFILE` in the destination directory through `OpenOptionsExt::custom_flags`, which is safe, and named only once it is complete. A process ended while writing would then leave nothing.
- The safe prototype opened the unnamed file on `tmpfs`, and when ended under the limit left nothing in the directory.
- **It cannot name the file.** `std::fs::hard_link("/proc/self/fd/3", "out")` fails with `EXDEV` ("Invalid cross-device link", os error 18). The installed documentation says why: on Unix it is "the `linkat` function with no flags", and the link is not followed but made to the symbolic link itself, which lives on `/proc`. Over an existing output it fails with `EEXIST` (os error 17), so it could not replace an output atomically as O2 needs, and a second, named file and a `rename` would be needed anyway.
- Naming it needs `linkat` with `AT_SYMLINK_FOLLOW` or `AT_EMPTY_PATH`, so `unsafe` or a crate.
- Even then it ends only the leftover file, not the signal or the status. With `unsafe` allowed, (a1) is shorter and does everything (c) does.
- Limitation it leaves: every part of (d) except the leftover file, and it is not available.

### (d) Leave the command as it is, and say so in the specification
No code. The specification says that under a limit on file size the compiler either reports the failure as any other (status 2, or C13 for standard error) or is ended by the operating system with no status, O2 holding either way. It closes the gap of "What the accepted text says" by choosing the second reading, in words. It costs nothing in performance or maintenance, and it is the cheapest honest answer, but it keeps every 153 in the tables above.
- **Limitation it leaves** (for VTX-011): Under a limit on file size (`ulimit -f`, `RLIMIT_FSIZE`), the `vertex` command of v0.1 is ended by the signal SIGXFSZ, which a shell reports as status 153, and gives none of the statuses of section 6.3, in these cases:
  - `build` when the executable is larger than the limit;
  - `vertex --help` or `-h` when its standard output is a regular file that the usage would take past the limit, including one opened for appending at or past it;
  - `check`, `build` or a usage error when standard error is such a file and there is a diagnostic or other line to write.

  The output path is never damaged: it names what it named before. When `build` is ended, a temporary file named `.vertex-<process>-<16 hexadecimal digits>.tmp` remains in the output's directory, with the output's mode and at most the limit's size. It is a cut-off executable that `file` describes as a complete one, it is not removed by later builds, and it may be deleted. A parent that ignores SIGXFSZ (in a shell, `trap '' XFSZ` before running `vertex`) makes each of these cases give its usual status: 2 for the output or the usage, and the source's status when only standard error is limited.

### (e) Never retry a short write
The command treats a write cut short as a failure and does not make the next one.
- The kernel cuts a write that starts below the limit and raises the signal only for one that starts at or past it (the trace above), so this avoids the signal whenever the first write starts below the limit. The prototype, writing 739 bytes under 512, stopped with "short write, 512 of 739 bytes; not retried", status 2.
- It is a small change with no look.
- It does nothing for a write that starts at or past the limit: under limit 0 the prototype was ended at its first write, 153, and so it would be for a file opened for appending past the limit.
- A short write has other causes that a retry gets past, such as a write over the kernel's largest single transfer (about 2 GiB), or a file system that writes in pieces. Not retrying would turn those into failures that are not failures, against requirement 5, unless the rule is kept to the limit, which needs (b)'s look.
- Limitation it leaves: as (d), for writes that start at or past the limit (limit 0 included) and for files opened for appending or at an offset at or past it.

### (f) Look before each write, and make none that starts at or past the limit
This is (b) made complete, and was this record's X2 in its first revision. The command looks before each write to a regular file, as (b) does, and makes no write that starts at or past the limit it sees. That gives what (e) gives without (e)'s false failures: a write that starts below the limit is made, the kernel cuts it, and the next is not made.
- Every case of the tables above that does not involve a second process or a missing `/proc` then takes the "ignored" column, apart from the wording of the line.
- No new status, no `unsafe`, no crate, no second program.
- The cost of the look was not measurable in the prototype.
- It predicts the kernel's answer instead of hearing it. Where another process changes the limit or the file between the look and the write, the prediction can be wrong both ways: the write is ended, or, if the limit is raised or the file shrunk meanwhile, a write that would have fitted is refused, against requirement 5.
- Limitation it leaves: as (d), for the three cases of (b).

### (g) A child process makes every write to a regular file
The process that decides the status never writes a regular file itself. The idea is gcc's: its driver survives the limit because the processes that write are its children (see "What other compilers do"), and the coordinator asked for it to be weighed.

For each write to a regular file, the command starts a child, which is the same executable run again through `/proc/self/exe`, with the file as its standard output and a pipe as its standard input. It writes the bytes into the pipe and reads the child's `ExitStatus`:
- **The child exits 0**: the bytes are written.
- **The child was ended by a signal** (`ExitStatusExt::signal`), SIGXFSZ or any other: the write was not made. `build` removes its temporary file and exits 2; `--help` exits 2; for standard error the lines are lost and the status is the source's (C13).
- **The child exits otherwise**: it failed with an error it reports on its own standard error, a pipe to the parent, such as `EFBIG` when SIGXFSZ is ignored or `ENOSPC`. That is treated as a failed write, as today.

Which writes go through a child:
- `build` always writes its temporary file this way. The parent creates the file (`O_CREAT|O_EXCL`), which no limit on size refuses, and gives it to the child. The parent then flushes it, looks (C8, C9, C18) and renames, as today.
- Standard output and standard error go through a child only when they are regular files: a duplicate of the descriptor is examined with `fstat`. A pipe, a terminal or `/dev/null` is written as today.

**The safe prototype** (`std::process::Command`, `Stdio`, `ExitStatusExt`, `std::os::unix::process::parent_id`; no `unsafe`, no crate), each case under dash with SIGXFSZ at its default:

| Case | Status | What is left |
| --- | --- | --- |
| a 739-byte build, `ulimit -f 0` | 2, "the writer was ended by SIGXFSZ" | the temporary file, 0 bytes, which the command would remove; no output |
| the same, `ulimit -f 1` (512 bytes) | 2 | the temporary file, 512 bytes, which the command would remove |
| the same, `ulimit -f 2` (1,024 bytes) | 0 | the 739-byte output |
| the build, `ulimit -f 0` and `2>err.txt` | 2 | `err.txt` empty: the parent's own line went through a child, which was ended, and the line was lost |
| 50 diagnostics to `2>err.txt`, `ulimit -f 0` and `ulimit -f 1` | 1 and 1 | `err.txt` 0 and 512 bytes |
| the usage to `>usage.txt`, `ulimit -f 0` | 2 | `usage.txt` empty |
| the usage to `>>big.txt` at its limit | 2 | `big.txt` unchanged |
| the usage, `>usage.txt 2>err.txt`, `ulimit -f 0` | 2 | both empty |
| a build with no limit, and `prlimit --fsize=0` on the parent during a one-second pause before the child starts | 2 | the temporary file, 0 bytes, which the command would remove |
| the build, `ulimit -p 1` and `ulimit -f 1` | 153 | no child could start (`EAGAIN`), so the parent wrote itself, as today, and was ended; a 512-byte temporary file left |
| the build with SIGXFSZ ignored, `ulimit -f 0` | 2, "File too large (os error 27)", from the child's `EFBIG` | as above |

The prototype moves its temporary file aside where the command would remove it, since nothing was deleted in these runs. The `prlimit` row is the case that defeated (b) and (f): with no look, there is nothing for a change of the limit to make wrong.

**What it costs:**
- **One more process start for every `build`**, and for `check`, `--help` or a usage error only when they write to a regular file. The prototype took 0.68 to 0.72 s for 500 builds written by a child, against 0.33 to 0.34 s for 500 written by itself: about 0.7 ms more for each. The real command's debug build starts in about 0.86 ms (`vertex --help >/dev/null`, 0.43 to 0.45 s for 500), and a whole `vertex build factorial.vtx` takes about 1.06 ms (0.53 to 0.54 s for 500). So the child would add somewhat less than one start of the command to each build: roughly two-thirds again for the smallest programs, and a constant that larger programs hide.
- **Memory**: the child is a second process. The prototype reads the whole executable before writing it; the command would copy it through a small buffer.
- **Code**: a writer mode, a function that starts the child and reads what became of it, and every writer of a regular file routed through it: the temporary file, the usage and the lines of standard error. That is of the order of (f)'s code. It is deterministic to test, since what is tested is what the kernel did to the child.

**What it depends on:**
- **`/proc`.** The child is `/proc/self/exe`, which names the file that is running even if the path it was started by now names another file, or none. That is how the link works; neither case was tried. `std::env::current_exe` reads the same link and would add nothing. `argv[0]` is the caller's and may name another program, so it is not used. Without `/proc` there is no child, and the parent writes itself, as today.
- **A process to start.** A limit on processes or memory that refuses the child leaves the parent writing itself, as today: the `ulimit -p 1` row. In the command, the worker thread counts against the same limit on processes and starts first. So the child is refused, rather than the thread with status 3 (C12), only when the limit is reached by exactly that one process.
- **A writer mode that section 6.1 does not have.** The child must know that it is a writer. An argument cannot say so, since every command line that is not of the two forms is a usage error (C4). So the mode is chosen by an environment variable holding the parent's process number, and it is taken only when all three of these hold:
  - the command line has no words, `vertex` alone, which is otherwise a usage error;
  - the variable names the parent (`parent_id`);
  - the parent runs the same file as the child, the same device and inode of `/proc/self/exe` and `/proc/<parent>/exe`.

  No user can meet the third except by being the command. In the prototype, the variable set by hand gave the ordinary result in each case tried:
  - with a command line of a form: status 0;
  - with no words and a wrong number: the usage error, status 2;
  - with no words and the number of the real parent, a shell, which fails only the third condition: the usage error, status 2.

  With that guard the mode is not an interface of the command, and no text of section 6.1 changes; the guardian is asked to confirm it (see "Decision authority").
- **The parent's own lines on standard error** go through a child when standard error is a regular file, like every other line. When that child is ended, the line is lost and the status stands (C13), as the rows with `2>err.txt` show.
- **Two writes that would still be the parent's own**:
  - an internal error's line, written from the panic hook, which should not start a process;
  - what the Rust runtime writes to descriptor 2 by itself when it aborts.

  Both are failures whose status is 3 or unspecified (C12), never 0 or 1. Under a standard error at its limit they could end the process, with no status.

**Security**: the child is the command's own file, not another program, unlike (a2). The bytes pass through a pipe that only the two processes hold, and every other descriptor the command opens is closed on `exec`.

Limitation it leaves: as (d), only where no child can be started (no `/proc`, a limit on processes or memory that refuses it) and for the two writes the parent still makes itself.

## The answers
Each is weighed as above. The specification text is quoted exactly, as it would be applied in the commit that accepts X1.

### X1 — What the specification says under a limit on file size
**Status:** Proposed. First row, with a report to the owner, who may overrule it. It adds specification text and amends accepted text: C13's sentence on standard error and C2's bullet on `--help` each gain an exception, and the outcomes it allows are not among the statuses of section 6.3. It is what the command does today, so it changes no behaviour of the command.

**Question.** Under a limit on file size, may a conforming compiler be ended by the operating system instead of exiting with a status of section 6.3?

**Answer: yes, and the specification says so** (option (d)'s text, with or without X2). The two outcomes are named, O2 is restated for both, and which one happens is left open.

**Why not require status 2 always**, which is what (a1) would give:
- A compiler built as requirement 3 requires cannot promise it. Two safe ways come close, and neither closes the case:
  - (a2) falls back to today's behaviour wherever `/bin/sh` or `/proc` is missing;
  - (g), which X2 takes, falls back wherever `/proc` is missing or no process can be started, and leaves two writes that the parent still makes itself.

  Requiring status 2 would make this command depart from the text in exactly those cases.
- Correctness, the first priority, is not at stake in the cases left open. No output is damaged (requirement 1), and no status 0 or 1 is claimed for an output or usage that was not written (requirement 2). What is lost is the meaning of a failing status (153 rather than 1 or 2) and a temporary file.

**Why not leave the text as it is**: then whether the command departs from C2, C13 and row 2 under a file-size limit rests on a reading, and requirement 4 asks for the text to say it.

**What a user would see change:** nothing in the command. The specification says what happens, and that it may happen.

**What would change it:**
- An accepted decision that allows one audited `unsafe` call in the command, or a standard library that gains a safe way to ignore a signal. Then (a1), and the text could require status 2.
- A decision that conformance must test the command under `ulimit -f`, which would need one outcome.

**Specification text.** Three changes.

1. Section 6.3, a new paragraph at the end of the section, directly after the paragraph that ends "Any other failure to read the source or to write the output that the operating system reports to the compiler, such as a full disk or a quota, is status 2.":

   > A limit on the size of the files a process may write, such as the one `ulimit -f` sets (`RLIMIT_FSIZE`), applies to the compiler's writes to regular files: the temporary file of `build`, the usage on standard output and the lines on standard error. When a write would pass that limit and the operating system reports the failure to the compiler, the outcome is the one this section and section 6.1 give for any other write that fails: status 2 for the output and for the usage, and for standard error the status the compiler would otherwise have exited with. The operating system may instead end the process, as Linux does by sending it the signal SIGXFSZ, whose default action ends it. The compiler then exits with none of the four statuses, and a shell reports 128 plus the number of the signal, 153 on Linux x86-64; the output path still names what it named before the build or the complete executable, and a temporary file may remain (O2). Which of the two happens is not specified (X1).

2. Section 6.3, the paragraph of C13. The old words "The status does not depend on whether standard error can be written." become:

   > The status does not depend on whether standard error can be written, except under a limit on file size (X1, below).

3. Section 6.1, the bullet of C2. The old words "If standard output is closed when the compiler starts, the status is 0 or 2 (C2)." become:

   > If standard output is closed when the compiler starts, the status is 0 or 2 (C2); under a limit on file size it may be neither (section 6.3, X1).

The specification's header changes in the same commit:
- "the Claude coordinator for ADR-0009 and ADR-0010." becomes "the Claude coordinator for ADR-0009 to ADR-0011.";
- "Decision records: ADR-0002 to ADR-0006 and ADR-0008 to ADR-0010 in `docs/decisions/`." becomes "Decision records: ADR-0002 to ADR-0006 and ADR-0008 to ADR-0011 in `docs/decisions/`."

Each old text and anchor occurs exactly once in the specification at `cc85c8b`. This was checked by applying the texts to a scratch copy, which also showed that no row of the table of kinds changes (see the handoff).

The paragraph says "regular files" because only regular files were seen to be limited, and the operating system decides which files are. It names SIGXFSZ as Linux's way, not as a requirement. It does not say "unless the signal is ignored", because a signal that is blocked was not tried.

### X2 — What the command does
**Status:** Proposed. Second row: no specification text, and no ground of refusal added. Its status 2 is row 2's, for an output or a usage that cannot be written, and on standard error it keeps C13. It changes the command, so under the board's acceptance it is not implemented before it is accepted, and no conformance fixture relies on it.

**Question.** Within what X1 leaves open, should this command avoid being ended where it can, without `unsafe`, and how?

**Answer: yes, by having a child process make every write to a regular file** (option (g)). The process that decides the status never writes a regular file itself:
- **`build`**: the parent creates the temporary file, and a child writes the executable to it.
  - If the child is ended by a signal or fails: status 2 after the four phases and after code generation (C16), with `vertex: <output>: cannot write the output: <reason>`, and the temporary file removed. The wording is not normative (C5).
  - If it exits 0: the parent flushes the file, looks (C8, C9, C18) and renames, as today.
- **`--help` and `-h`, with standard output a regular file**: a child writes the usage. If it is ended or fails: status 2.
- **Standard error a regular file**: a child writes the lines, the parent's own lines included (a usage error, an unreadable source, an output that cannot be written). If it is ended or fails, what it did not write is lost, and the status is unchanged (C13).
- **Not a regular file** (a pipe, a FIFO, a terminal, `/dev/null`): the parent writes, as today.
- **No child can be started** (no `/proc`, a limit on processes or memory that refuses it): the parent writes itself, as today.
- **The writer mode** is chosen as (g) describes, and no user can reach it.

**Why (g) and not (f)**, by `PILLARS.md`'s order:
- **Security and correctness.** (g) hears what the kernel did to the write instead of predicting it.
  - It covers the two cases (f) leaves that need another process: a limit lowered, and a file appended to by another process, between a look and a write. The `prlimit` row of (g) is that case.
  - It never refuses a write that would have fitted (requirement 5), which (f) can when another process raises the limit or shrinks the file.
  - What (g) leaves is a child that cannot be started, where the command is as today, and two writes of the parent's own whose status is 3 or unspecified, never 0 or 1. Neither option works without `/proc`.
- **Performance.** (f) costs nothing measurable; (g) costs about 0.7 ms for each build, measured. `PILLARS.md` says never to sacrifice security or correctness knowingly for speed, so that cost does not decide between them. It is constant for each build, and larger programs hide it.
- **Developer experience.** The same for both: status 2 and a line.
- **Reliability and maintainability.** The code is of the same order.
  - (g) adds a writer mode that no user can reach and a second process to reason about. Its cases are deterministic to test.
  - (f) adds the parsing of two files of `/proc` and a prediction whose failures can be shown only with a pause put in for the test.
- **Independence.** The same for both: Linux's `/proc`, and no other program, unlike (a2).

What a user would see change:
- `build` under a limit smaller than the executable: status 2 and a line, and no temporary file, where today it is ended (153) and leaves one.
- `--help >file` under a limit the usage would pass, `>>file` past it included: status 2, where today it is ended.
- `check`, `build` and a usage error with standard error a file at its limit: their own status, with what does not fit lost, where today they are ended.
- Every `build` starts one more process, about 0.7 ms with the prototype. `check` and `--help` start one only when they write to a regular file.
- Nothing else changes with no limit.

What it does not catch, and why:
- **No child can be started**: no `/proc`, or a limit on processes or memory that refuses it. The command is then as today.
- **The two writes of the parent's own**: an internal error's line, from the panic hook, and the Rust runtime's message when it aborts.

Those are the cases X1 leaves open that this command can meet, and the limitation statement names them.

**What would change it:**
- **A measurement in the real command showing that the child's cost matters** for the builds the project cares about. Then (f); or (g) only when a limit is in force at a look, which keeps (f)'s free ordinary case at the price of one race (a limit put on the process while it writes) and of the code of both.
- **The guardian finding that the writer mode is an interface of section 6.1.** Then the mode needs specification text of its own, or (f).
- **An accepted decision that allows one `unsafe` call in the command.** Then (a1), and X2 is withdrawn.

**Specification text.** None.

## The limitation for a user of v0.1
VTX-011 carries one of these into the evidence for the release gate, by what is accepted.

**If X1 and X2 are accepted and X2 is implemented:**

> Under a limit on file size (`ulimit -f`, `RLIMIT_FSIZE`), the `vertex` command of v0.1 gives status 2 when an executable or a `--help` usage cannot be written within the limit, removing the temporary file of `build`, and keeps its usual status when only standard error is limited, losing what does not fit. It does so by having a second process make each write to a regular file. It can still be ended by the signal SIGXFSZ, which a shell reports as status 153, with none of the statuses of section 6.3, in two cases: when it cannot start that process (`/proc` not mounted, or a limit on processes or memory that refuses it), and when the line of an internal error, or a message of the Rust runtime as it aborts, is written to a standard error file at its limit. The output path is never damaged. When `build` is ended, a temporary file named `.vertex-<process>-<16 hexadecimal digits>.tmp` may remain in the output's directory, with the output's mode and at most the limit's size. It is a cut-off executable that `file` describes as a complete one, it is not removed by later builds, and it may be deleted. A parent that ignores SIGXFSZ (in a shell, `trap '' XFSZ` before running `vertex`) gives the usual status in every case.

**If X1 is accepted and X2 is not**, or X2 is not implemented: option (d)'s statement above.

**If X2 is replaced by (f)**, the look of the first revision: (d)'s statement, said of the three cases of (b) only.

**If X1 is rejected:** the command is as (d) describes or as X2 makes it. Under the first reading of "What the accepted text says", each 153 in the tables is then a departure of the command from sections 6.1 and 6.3 that conformance does not test. The statement for VTX-011 is (d)'s or the one above, with that sentence added.

## Follow-up
Under the board's acceptance of VTX-025, the record merges as Proposed, then its acceptance merges with X1's text, before any code is written; then the command changes, tests first.

**1. The acceptance** (VTX-025): X1 as the first row and X2 as the second, in one pull request that touches only this record and the specification. The owner is told of X1 and may overrule it. An answer that is not accepted is not implemented.

**2. The command** (VTX-025, `tools/cli/`), only once X2 is accepted. The tests are written first and each is shown to fail without the change. The outcome each fails with at `cc85c8b` is the one observed above. Each runs `vertex` through `/bin/sh` with SIGXFSZ at its default, as the test's own process leaves it; `"$VERTEX"` is the command.
- **The executable**:
  1. `ulimit -f 0; exec "$VERTEX" build a.vtx -o out`, `out` holding an old output: status 2, one line, `out` unchanged, nothing else in the directory. Today 153 and a 0-byte temporary file.
  2. A limit one byte below the executable's length (`prlimit --fsize=N-1` if `prlimit` is available to the tests, or a source whose executable is a whole number of 512-byte blocks under `ulimit -f`): the same. Today 153 and a temporary file of N-1 bytes (738 observed for 739).
  3. A limit of exactly the length, and one byte more: status 0 and the executable. Today the same. These guard against a look that is off by one.
- **The usage**:
  4. `ulimit -f 0; exec "$VERTEX" --help >usage.txt` and `-h`: status 2, `usage.txt` empty. Today 153.
  5. `--help >>big.txt`, `big.txt` already at the limit: status 2, `big.txt` unchanged. Today 153.
  6. Standard output already written up to the limit by the shell (`exec >f; <1,024 bytes>; exec "$VERTEX" --help` under 1,024): status 2. Today 153.
  7. `--help 1<>big.txt`, `big.txt` larger than the limit and opened at offset 0: status 0, the usage at offset 0. Today 0. This guards against a look at the file's size.
  8. `--help` into a pipe and into `/dev/null` under limit 0: status 0. Today 0.
- **Standard error**:
  9. `check bad.vtx 2>err` under limit 0: status 1, `err` empty. Today 153.
  10. `build bad.vtx -o out 2>err` under limit 0: status 1, nothing else written. Today 153.
  11. A usage error, `frob 2>err`, under limit 0: status 2. Today 153.
  12. `check` of 50 diagnostics with `2>err` under a limit of 512 bytes: status 1, `err` the first 512 bytes. Today 153 with the same 512 bytes.
  13. `check bad.vtx 2>>err`, `err` already at the limit: status 1, `err` unchanged. Today 153.
  14. `build a.vtx -o out 2>err` under limit 0: status 2, `out` unchanged, no temporary file, `err` empty. Today 153 and a 0-byte temporary file.
- **Unchanged**: `output.rs::a_write_that_fails_leaves_the_old_output_and_no_temporary_file` and `help.rs::a_usage_that_cannot_be_written_to_a_file_is_status_2`, which ignore SIGXFSZ, keep passing.
- **The writer mode cannot be reached by a user.** These pass today, since there is no such mode, and must keep passing:
  15. the mode's variable set by hand, to the number of the real parent (the shell), with `vertex` and no words: the usage error, status 2;
  16. the same variable with a command line of each form: the ordinary result.
- **A limit on the parent alone.** A build started with no limit, whose limit `prlimit --pid` lowers to 0 before its child starts, gives status 2. It needs a pause the command does not have, so it is a test only if the implementation offers a seam for it, as `Pipeline` is for internal errors; otherwise the handoff says it was shown on the prototype only.
- **Unit tests, written by hand**: what becomes of a child, from a stand-in writer:
  - one that exits 0: written;
  - one ended by SIGXFSZ, and one ended by another signal: the write failed, and the line names the signal;
  - one that exits 2 with a message: the write failed with that message;
  - one that cannot be started: the parent writes itself.
- **What no test covers**: a missing `/proc`, and a limit on processes that refuses the child but not the worker thread. The first needs root or a namespace; the second a limit met by exactly one process.
- **Measured**: the time of `build`, and of `check` with standard error a file, with and without the child, on sources at three sizes a factor of four apart, as `.claude/skills/vertex-task/SKILL.md` asks; and the peak memory of the two processes together.

`ulimit -f` counts 512-byte blocks in dash. From memory and not checked here, bash run as `sh` counts 512-byte blocks too, and bash run as `bash` counts 1,024 (observed). A test that depends on the unit should use limit 0, a size that is a whole number of 512-byte blocks, or `prlimit`. Whether `prlimit` is installed on the CI runners was not checked.

**3. The generated program's trap** (a task for the coordinator to add; paths `compiler/codegen/`, `docs/specification/language-v0.1.md` section 5.2, and a record or an amendment of ADR-0005 T1): under a limit on file size with standard error a regular file, a program that traps is ended by SIGXFSZ (153) instead of exiting 70, against section 5.2's "The exit status is the guarantee". Blocking SIGXFSZ with SIGPIPE in the trap's one `rt_sigprocmask` would be one more bit in the signal set it already blocks. That blocking the signal makes the `write` fail with `EFBIG` and lets the trap exit 70 is expected from how the kernel treats a blocked signal, and was not run. The change alters T1's text, "blocks SIGPIPE", so it is of the first row.

**4. VTX-011** (conformance) waits for this task. No fixture relies on X1 or X2: X1 leaves the outcome open, and X2 adds no specification text. VTX-011 carries the limitation statement that matches what is accepted.

## Amendments
Each amendment is in force once its answer is accepted, and not before. None of these records is edited.

| Answer | Amends | How |
| --- | --- | --- |
| X1 | ADR-0010 C13 | "The status does not depend on whether standard error can be written" gains an exception: under a limit on file size the process may be ended, with no status. |
| X1 | ADR-0010 C2 | `--help` and `-h` may end with neither status 0 nor 2 under a limit on file size. |
| X1 | ADR-0006 O6 | Status 2 for an output that cannot be written, and the statuses in general, are what the compiler exits with when the operating system reports the failure to it; under a limit on file size it may instead be ended. O2 is restated, not changed. |
| X1 | ADR-0010, "Open question: a limit on file size" | answered. |
| X2 | nothing | |

## Consequences and risks
- **The specification admits an outcome outside the four statuses** for one named limit. It already admits one for memory (C12, "not specified"), and for a signal in O2. A user who sets `ulimit -f` must read 153 as "ended by the limit".
- **The leftover temporary file** stays possible under X1, and under X2 only where no child can be started. C10 keeps its name not normative. Its "what would change it" names exactly this: "reports of leftover files that users cannot attribute, including the file a SIGXFSZ leaves behind".
- **X2 starts a second process for every `build`**, about 0.7 ms each in the prototype, and for `check` and `--help` when they write to a regular file. The real command's cost is to be measured by the implementing step. If it matters, "What would change it" under X2 says what follows.
- **X2 gives the command a writer mode** chosen by an environment variable and guarded so that only the command can reach it. It is an internal interface that a later change could widen by mistake, and test 15 and 16 of "Follow-up" 2 keep it closed.
- **X2 runs `/proc/self/exe`**, so the command depends on `/proc` to avoid the signal. On Linux, the only target, that is safe code. Where `/proc` is missing the command is as today, not worse.
- **X2 never refuses a write that would have fitted**, since it predicts nothing: requirement 5 holds in every case.
- **The generated program's trap** has the same exposure (follow-up 3). Until that is decided, a trapping program with standard error a file at its limit is ended by SIGXFSZ.
- **Not established:**
  - Nothing was run as root.
  - Only `tmpfs` was used: no disk file system, NFS, FUSE or overlayfs. `O_TMPFILE` was tried only there.
  - A missing `/proc` was argued, not produced.
  - A blocked SIGXFSZ, as opposed to an ignored one, was not tried.
  - Other shells than dash and bash were not tried.
  - The leftover temporary file was not run.
  - X2's cost was measured on the prototype, not on the command. Running `/proc/self/exe` after the command's file has been replaced or deleted was not tried.

## Validation
For the record as proposed: it changes no code and no specification text, and `orchestration/checks.sh` passes. Its facts are the runs of "Context", whose scripts and outputs the handoff of VTX-025 lists.

For the acceptance of X1: the specification gains exactly the three texts quoted under X1 and the header change, and nothing else. The test of the kinds still passes, since no row of the table of kinds changes.

For X2's implementation: the tests of "Follow-up" 2, each shown to fail without the change, and the measurement it names.

## Review
No agent has reported yet. Each report, with what each revision changed for each finding, goes here.

**Before review, at `1a1ea29`**, the coordinator read the first revision and asked for an option it did not weigh: that the process deciding the status never writes a regular file itself. That revision's X1 said that (a2) was "the only safe way" to approach status 2 always, which was wrong. This revision:
- adds that option as (g), with a safe prototype run under limits 0 and 512 bytes, the `prlimit` race, a limit on processes and an ignored SIGXFSZ, and its cost measured on 500 starts;
- makes it X2, in place of the look, which stays as option (f) with the reason it is not taken;
- corrects X1's reason accordingly, and the limitation statement, the tests of "Follow-up" 2 and "Consequences and risks" to match.
