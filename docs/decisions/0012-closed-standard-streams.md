# ADR-0012 — A standard stream closed when the compiler starts
Status: by answer. Each answer has its own status line, so that they can be accepted one by one.
- W1, what the accepted text already decides: Proposed.
- W2, a path that names a descriptor closed when the compiler starts: Proposed.
- W3, when `/dev/null` cannot be opened there: Proposed.

Date: 2026-12-10 (proposed).
Authors: Claude (Claude Code; implementer agent; task VTX-026)
Reviewers: none has reported yet. The reports on the pull request that proposes this record are listed here once they exist. They are same-vendor agent reviews, not independent ones.
Decision authority (owner or delegated agents): the coordinator, under GOVERNANCE.md ("Delegated engineering authority"), by the procedure of `.claude/skills/vertex-rfc/SKILL.md`.
- W1 adds no specification text. It records how the accepted text decides the cases it already decides, so that the command's behaviour there does not rest on an unrecorded reading. It is the second row: a specification guardian's verdict that it leaves the meaning of the language alone, and a reviewer agent's approval.
- W2 adds specification text for a case the accepted text does not decide, and so says what a conforming compiler may do. It is the first row: a specification guardian's report of what changes for a user, a reviewer agent's approval, and a report to the owner, who may overrule it.
- W3 adds specification text that lets a compiler end with none of the statuses of section 6.3 in one case. It is the first row too, for the same reason and because it qualifies the statuses.
- The case is one the specification does not decide, so by the skill's third row an ADR proposes the answer and each answer is accepted as the row it falls under. The first row's record is an RFC. W2 and W3 stay in this record, as ADR-0010 and ADR-0011 kept their first-row answers, with the first row's procedure. Whether they need an RFC of their own is the coordinator's decision.

Decision evidence (PR and reviewed SHA): the record as proposed, in the pull request that proposes this record. No report exists yet.

Supersedes: none. W1 and W2 amend nothing. W3, once accepted and not before, qualifies ADR-0006 O6 in one case (see "Amendments"). No earlier record is edited.

## Question
When descriptor 0, 1 or 2 is closed when the `vertex` command starts, what does a source or output path that names that descriptor name, such as `/dev/stdin`, `/dev/fd/N`, `/proc/self/fd/N` or a symbolic link to one of them, and what do `check`, `build` and `--help` then do?

## Context
**Where the case comes from.** The reviewer agent of pull request #50 found that `exec 0<&-; vertex check /dev/stdin` exits with status 1, and the coordinator reproduced it. ADR-0010 records it as out of scope there ("Review", the reports at `adce2e3`: "`exec 0<&-; vertex check /dev/stdin` exits 1, where a compiler written in C would report unreadable input with status 2"), and its "Consequences and risks" says that VTX-026 tracks it. The task's acceptance on the board says: "The accepted text does not address the case: row 2 of section 6.3 gives status 2 for input that cannot be read, and nothing says whether a source that names a descriptor closed when the compiler starts is such input or is the empty file the runtime put there."

**How it was observed.**
- **The build.** `orchestration/capped cargo build --locked -p vertex-cli`, debug profile with `CARGO_PROFILE_DEV_DEBUG=0`, in the task's worktree at `7ed51a8`, which is `main`. Rust 1.100.1.
- **The host.** Linux 7.0.0-43, x86-64, an ordinary user (uid 1000), on `tmpfs`. `/bin/sh` is dash, bash is 5.3.9, gcc is 15.2.0, strace is 6.19, `unshare` is util-linux 2.41.3. `cat`, `env`, `nice` and `timeout` are uutils coreutils 0.10.0, which is written in Rust.
- **The runs.** The runs are named E1 to E13 below, and the handoff of VTX-026, `docs/handoffs/VTX-026-closed-streams.md`, names each script and its output, kept in a scratch directory outside the repository.
  - Every run whose output this record uses went through `orchestration/capped`.
  - E12's two probes were commands typed in the task's worktree, not a script. The handoff gives them.
  - Four runs of E1's script for one case, while it was being written, ran the command under `timeout` but not under `capped`. Their output is not used.
- **How a descriptor is closed.** dash closes it (`exec 0<&-`, `exec 1>&-` or `exec 2>&-`) in the innermost shell, and then replaces itself with the program by `exec`. A program started between that shell and the compiler can put `/dev/null` on the descriptor first (E11), so nothing runs in between.

### What the Rust runtime does before `main`
- **It opens `/dev/null` on each closed descriptor.** Traced (E2): with descriptor N closed, once the dynamic loader has loaded the libraries, `poll([{fd=0, events=0}, {fd=1, events=0}, {fd=2, events=0}], 3, 0)` reports `POLLNVAL` for N, and `openat(AT_FDCWD, "/dev/null", O_RDWR) = N` follows. With all three closed, one `openat` returns 0, then `dup(0) = 1` and `dup(0) = 2`, so the three share one open file. With `0</dev/null` instead, the `poll` times out with nothing to report and no `/dev/null` is opened.
- **That happens before `main`.** Traced in this order (E2): the `poll`, the `openat` of `/dev/null`, the runtime's `rt_sigaction(SIGPIPE, … SIG_IGN …)`, then `rt_sigaction(SIGXFSZ, … SIG_IGN …)`, which is the first statement of `main` (`vertex_xfsz::ignore_file_size_signal`, ADR-0011 X3), and only then the source is opened.
- **Any file opened while a descriptor is closed takes it.** With descriptor 0 closed, the dynamic loader opened `/etc/ld.so.cache`, `libgcc_s.so.1` and `libc.so.6` on descriptor 0, one after the other, and closed each again before the runtime's `poll` (E2, E7).
- **When `/dev/null` cannot be opened, the runtime aborts.** In a new user and mount namespace (`unshare -r -m`) with an empty `tmpfs` mounted over `/dev` (E7): with descriptor 0 closed, `vertex check ok.vtx` traced `openat(AT_FDCWD, "/dev/null", O_RDWR) = -1 ENOENT`, then `tgkill(…, SIGABRT)`, and the process was killed by SIGABRT. dash reported status 134, and the captured standard error held "Aborted". With no descriptor closed, in the same namespace, `vertex check ok.vtx` exited 0. Only `check` was run there.
- **The installed documentation does not say so.** The toolchain's `rustdoc` rendered every public item of `std::io`, `std::os::fd`, `std::os::unix`, `std::os::linux`, `std::process`, `std::fs` and `std::env` from the installed library, 242 pages (E10). `/dev/null` appears only in `Stdio::null` ("the equivalent of attaching the stream to /dev/null") and in the nightly-only `StdioExt::take_fd` (`stdio_swap`), which the pages of `Stdin`, `Stdout`, `Stderr` and their locks repeat. No page says that the runtime opens `/dev/null` on a closed descriptor, and no stable item reports that it did. `rust-src` is not installed (E10), so the runtime's source was not read: what it does is what the traces show.

### What the command does today
E1 runs 50 command lines, each with no descriptor closed, with each of 0, 1 and 2 closed, and with all three closed: 250 cases. Standard input is `ok.vtx` (a valid program), standard output the empty file `o` and standard error the empty file `e`, unless closed. `l0`, `l1` and `l2` are symbolic links to `/proc/self/fd/0`, `/1` and `/2`, and `lout` is one to `/dev/stdout`, each in the directory of the run. The tables under "The cases, stream by stream" give the results. In short:
- **A source path that names a closed descriptor** is read as an empty source: `check` and `build` exit with status 1 and write `<path>:1:1: error[missing-main]: no main function`. The command opens the path, gets the character device `/dev/null` and reads nothing (E2: `openat(AT_FDCWD, "/dev/stdin", O_RDONLY|O_CLOEXEC) = 3`, `statx` gives `S_IFCHR`, `read(3, "", 32) = 0`).
- **An output path that is a link to a closed descriptor** names `/dev/null`, a device, and `build` refuses it as C9 says: status 2, `vertex: l1: cannot write the output: it is a device, not a regular file`, the link kept (E1; E2 for descriptor 2, whose line cannot be seen otherwise).
- **`--help` and `-h` with standard output closed** exit 0. The usage, 70 bytes, is written through a duplicate of descriptor 1 into `/dev/null` (E2: `fcntl(1, F_DUPFD_CLOEXEC, 3) = 3`, `write(3, "usage: …", 70) = 70`).
- **Every other case** gives what it gives with nothing closed. With standard error closed, the lines go into the runtime's `/dev/null` (E2: `write(2, "bad.vtx:2:14: error[invalid-token]…", 61) = 61`) and the status is the same.

### What a program without `unsafe` can learn
A program built with the same toolchain, `#![forbid(unsafe_code)]`, standard library only, looked at its descriptors 0, 1 and 2 (E3). It took a duplicate of each and examined it (`fstat`), read the link `/proc/self/fd/N` and its mode, and read `pos` and `flags` from `/proc/self/fdinfo/N`. Each descriptor was set up four ways:

| Descriptor N | What the program saw on N |
| --- | --- |
| closed when it starts | character device 1:3; link `/dev/null`, mode 700; pos 0, flags 0100002 |
| the shell's `N<>/dev/null` | the same |
| Python's `subprocess.DEVNULL` | the same |
| the shell's `0</dev/null`, or `N>/dev/null` for 1 and 2 | character device 1:3; link `/dev/null`, mode 500 or 300; pos 0, flags 0100000 or 0100001 |

The rows were the same for each of 0, 1 and 2. So with the methods tried, a program without `unsafe` cannot tell a descriptor closed when it started from `/dev/null` given to it for reading and writing, which Python's `subprocess.DEVNULL` does. It can tell it from `/dev/null` given in one direction. That is the methods tried, not a proof that no other way exists.

This corrects one reason of ADR-0010 C2, which says that safe code "cannot tell this from `>/dev/null`". The flags tell those two apart. C2's conclusion does not change, since `<>/dev/null` and `subprocess.DEVNULL` still cannot be told apart. ADR-0010 is not edited here.

### What code before the runtime can learn, and what it costs
Three prototypes, built with `rustc` outside the repository and never part of the workspace (E4):
- **A function in `.init_array`**, which runs before the runtime's start-up code, asked `fcntl(fd, F_GETFD)` for each of 0, 1 and 2. With N closed it saw N closed (-1, `EBADF`), and `main` then saw N open. With `N<>/dev/null` it saw N open. The trace shows its three `fcntl` calls before the runtime's `poll` and `openat` of `/dev/null`.
- **`#![no_main]` with a C `main` of its own** skips the runtime's start-up code. There, safe code that duplicates N gets `EBADF` when N is closed. The runtime's other work is skipped too: `SigIgn` reads `0000000000000000`, where with the runtime it reads `0000000000001000`, SIGPIPE ignored. The command relies on that for C13's pipe whose reader has gone.
- **The same with its report opened first:** the report file took the closed descriptor, and every descriptor then looked open.

Each needs `unsafe`. Edition 2024 refuses `#[link_section]` and `#[no_mangle]` written plainly ("error: unsafe attribute used without unsafe", twice; E4), so they are written `#[unsafe(link_section = …)]` and `#[unsafe(no_mangle)]`, and the constructor's `fcntl` is an `unsafe` call. In the workspace, both of the following were run with such a function (E12):
- appended to `tools/cli/src/main.rs`, the lint table refused it: "error: usage of the unsafe `link_section` attribute … requested on the command line with `-F unsafe-code`";
- in a Rust source that no crate compiles, the test of the sources refused it: "item 2: `unsafe`, 1 time(s) here, 0 allowed".

The one place where `unsafe` is allowed is `vertex-xfsz`, whose text the test pins byte for byte. So any of these is an amendment of ADR-0011 X3, an answer of the first row (`.claude/skills/vertex-task/SKILL.md`, "Rules that hold everywhere").

One program on this host does something of the kind (E11): uutils's `timeout` calls `fcntl(0, F_GETFD)`, which fails with `EBADF`, before the runtime's `poll`, and its child calls `close(0)` before `exec`, so the program it starts sees descriptor 0 closed. How it runs code before the runtime was not looked into.

### What a program without that runtime is given
- **The kernel** (E5, a C program with no start-up code of its own):
  - with N closed, `open` of `/dev/stdin`, `/dev/fd/N` and `/proc/self/fd/N` fails with `ENOENT`, and a link to `/proc/self/fd/N` names nothing;
  - the next file the program opens takes descriptor N, and the link then names that file: the source opened on 0 (`open ok.vtx = 0`, then `stat l0` gives the inode of `ok.vtx`), and a new file created on 1 or 2;
  - a `write` to a closed 1 or 2 fails with `EBADF`;
  - with 2 closed, a line written to descriptor 2 after the program created a file of its own went into that file.
- **Safe code can do what the runtime does** (E4, `sanitize`): after a C `main` of its own, safe code that opens `/dev/null` for reading and writing until it gets a descriptor above 2, keeping each that landed on 0, 1 or 2, put `/dev/null` on the closed one. The path that names it, `/dev/stdin`, `/dev/stdout` or `/dev/stderr`, then opened the device 1:3, and the program's next file took descriptor 3.
- **Other programs given `/dev/stdin` with descriptor 0 closed** (E6), with the same given `</dev/null` for comparison:

| Program | Descriptor 0 closed | `</dev/null` |
| --- | --- | --- |
| gcc 15.2.0, `-fsyntax-only -x c` | 1, "cc1: fatal error: /dev/stdin: No such file or directory" | 0 |
| Python 3.14.4 (`/usr/bin/python3.14`) | 2, "can't open file '/dev/stdin': [Errno 2] No such file or directory" | 0 |
| dash, `sh /dev/stdin` | 2, "sh: 0: cannot open /dev/stdin: No such file" | 0 |
| bash 5.3.9 | 127, "/dev/stdin: No such file or directory" | 0 |
| rustc 1.100.1, through rustup's proxy, a Rust program | 1, "error[E0601]: `main` function not found in crate `from_stdin`" | 1, the same |
| uutils `cat` | 0, nothing read | 0 |

  gcc, Python, dash and bash report that the file does not exist. rustc and uutils `cat`, both Rust programs, read an empty file.
- **What is between the shell and the compiler decides** (E11). With descriptor 0 closed, the C program of E5 could not open `/dev/stdin` when started directly or through uutils `timeout`. Through uutils `env` or `nice` it opened it, as descriptor 4: each of them has the runtime's `/dev/null` on descriptor 0 before it starts the next program. `vertex` gave status 1 in all four. The same happened by accident in E6. This host's `python3` is a script that begins `#!/usr/bin/env bash`, so the kernel ran `env` first, whose runtime put `/dev/null` on descriptor 0 (its trace: the `poll`, then the `openat` of `/dev/null` returning 0). Through it, `python3 /dev/stdin` exited 0. The runs of E6 above use Python's own binary.
- **What the system may do, by the Linux manual page.** `execve(2)` here (Linux man-pages 6.17) says (E8): "POSIX.1 says that if file descriptors 0, 1, and 2 would otherwise be closed after a successful execve(), and the process would gain privilege because the set-user-ID or set-group-ID mode bit was set on the executed file, then the system may open an unspecified file for each of these file descriptors. As a general principle, no portable program, whether privileged or not, can assume that these three file descriptors will remain closed across an execve()." That is the manual page's account of POSIX. The POSIX text itself is not installed here and was not read.

### What the accepted text says
- **Section 6.1, C2:** "`vertex --help` and `vertex -h`, each as the only argument, write a usage that shows the two forms to standard output and exit with status 0, or with status 2 if the usage cannot be written. … If standard output is closed when the compiler starts, the status is 0 or 2 (C2)."
- **Section 6.1, C3:** "`-` does not stand for standard input or standard output." The command reads standard input only through a path that names it. ADR-0010 C3 notes that "`check /dev/stdin` reads standard input".
- **Section 6.1, O1:** "On success, `build` writes the executable to a temporary file in the destination directory and renames it over the output path."
- **Section 6.1, C8:** "If, when it looks just before the rename, the output path names the file the source was read from, the same device and inode after symbolic links are followed, it exits with status 2 after the four phases".
- **Section 6.1, C9:** "`build` does not replace an existing output that, when it looks just before the rename, is neither a regular file nor a symbolic link, such as a directory, a FIFO, a socket or a device, or is a symbolic link that, followed, leads to one of those. … A symbolic link that leads to a regular file, to nothing, or to a target that cannot be examined … is replaced unless another bullet of this section refuses it".
- **Section 6.2, C5:** "`check`, `build` and a usage error write nothing to standard output."
- **Section 6.2, the table of kinds:** `missing-main`, "no function named `main`", at 1:1.
- **Section 6.3, row 2:** "usage or I/O error: bad arguments or unreadable input, the usage of `--help` or `-h` when it cannot be written, and, for `build` only, an output that cannot be written or that section 6.1 does not let it replace".
- **Section 6.3, C13:** "The status does not depend on whether standard error can be written. When it is closed, or is a pipe whose reader has gone, the compiler exits with the status it would otherwise have exited with, and what it could not write is lost".
- **Section 6.3, its last sentence:** "Any other failure to read the source or to write the output that the operating system reports to the compiler, such as a full disk or a quota, is status 2."

ADR-0010 C2 gives its reason for leaving the closed standard output open: "A program built on Rust's standard library never sees a closed standard output", and "Deciding 0 would make a C compiler ignore a failed write. Deciding 2 would make this command break requirement 6. Both are worse than saying the case is open."

**What the text does not decide.** No sentence says what a path names when it names a descriptor that was closed when the compiler started, nor whether the compiler may open something on that descriptor first. "Unreadable input" (row 2) and a failure "that the operating system reports" (the last sentence of 6.3) decide the case if the path names nothing when the compiler opens it, as it does for a program without the runtime (E5). They do not decide it when the path names `/dev/null`, as it does for this command (E1). The text does not say which of the two is the source. The same holds for an output path, through C9: a link that leads to nothing is replaced, and one that leads to a device is refused.

## Requirements
1. **Each case has one outcome where conformance can test it. Where the specification leaves a case open, it says so** (ADR-0010, requirement 1).
2. **Status 1 only for a source the compiler read and rejected, and status 0 only for a usage or an executable that was written.** C2 already allows status 0 for `--help` with standard output closed, and this record does not change that.
3. **No `unsafe` outside ADR-0011's exception**, unless an answer amends X3, which is of the first row (ADR-0010 requirement 6, as X3 qualifies it).
4. **C8 and C9 keep guarding** what they guard. No answer lets `build` replace what either refuses today.
5. **Weighed by `PILLARS.md`**, in its order: security and correctness, performance, developer experience, reliability and maintainability, independence.

## The cases, stream by stream
"This command" is E1, unless another run is named. "Without the runtime" is what the kernel gives a program that opens nothing on the descriptor first (E5), and what section 6.3 then gives. No compiler without the runtime was run.

### Descriptor 0 closed
| Case | The accepted text | This command | Without the runtime |
| --- | --- | --- | --- |
| `check ok.vtx`, `check bad.vtx`, `check missing.vtx`, `build ok.vtx -o out`, `build bad.vtx -o out` | standard input is not read: 0, 1, 2, 0, 1 | 0, 1, 2, 0 (`out` written), 1 | the same, by the text |
| `--help`, `-h` | C2: 0 | 0, the usage on standard output | the same, by the text |
| `frob`, a usage error | C4: 2 | 2 | the same, by the text |
| `check` or `build` of `/dev/stdin`, `/dev/fd/0`, `/proc/self/fd/0` or `l0` | **not decided** (W2) | 1, `missing-main` at 1:1; nothing created | `ENOENT` (E5), so 2 by the last sentence of 6.3 |
| `check` or `build` of a path that names 1 or 2, which are open | what the path names: here the empty files `o` and `e` | 1, `missing-main` | the same |
| `build ok.vtx -o /dev/stdin`, `/dev/stdout`, `/dev/stderr` | 2: the temporary file cannot be made in `/dev` (O1 and the last sentence of 6.3) | 2, "Permission denied (os error 13)" | the same |
| `build ok.vtx -o /dev/fd/1`, `/proc/self/fd/1` | 2, the same way | 2, "No such file or directory (os error 2)" | the same |
| `build ok.vtx -o l0` | **not decided** (W2) | 2, "it is a device, not a regular file" (C9); `l0` kept | `l0` names nothing (C9: replaced, 0), or the file the compiler opened on 0: its source (C8: 2) or its temporary file (C9: replaced, 0) |
| `build ok.vtx -o l1`, `-o l2`, `-o lout` (`lout` → `/dev/stdout`) | what they name: the regular files `o` and `e`, so the link is replaced (C9) | 0, the link replaced, `o` and `e` kept | the same |

With nothing closed, `build ok.vtx -o l0` gives 2, "it is the source file", since standard input is the source (C8).

### Descriptor 1 closed
| Case | The accepted text | This command | Without the runtime |
| --- | --- | --- | --- |
| the five `check` and `build` lines above, `frob` | C5: nothing is written to standard output, so its state plays no part: 0, 1, 2, 0, 1, 2 | the same | the same, by the text |
| `--help`, `-h` | C2: "the status is 0 or 2" | 0; the usage written into the runtime's `/dev/null` (E2) | 2: the `write` fails with `EBADF` (E5) and C2 gives 2 |
| `check` or `build` of `/dev/stdin`, `/dev/fd/0`, `/proc/self/fd/0` or `l0`, standard input `ok.vtx` | what the path names: `ok.vtx` | 0 | the same |
| `check` or `build` of `/dev/stdout`, `/dev/fd/1`, `/proc/self/fd/1` or `l1` | **not decided** (W2) | 1, `missing-main` | `ENOENT`, so 2 |
| `build ok.vtx -o /dev/stdout` and the other paths in `/dev` and `/proc/self/fd` | 2, as above | 2 | the same |
| `build ok.vtx -o l1`, `-o lout` (`lout` → `/dev/stdout`) | **not decided** (W2) | 2, "it is a device, not a regular file"; the links kept | names nothing (replaced, 0) or the compiler's own file on 1 (replaced, 0) |
| `build ok.vtx -o l0`, standard input `ok.vtx` | what `l0` names: the source, so C8 refuses it: 2 | 2, "it is the source file" | the same |
| `build ok.vtx -o l2` | what `l2` names: the regular file `e` | 0, `l2` replaced, `e` kept | the same |

### Descriptor 2 closed
| Case | The accepted text | This command | Without the runtime |
| --- | --- | --- | --- |
| the five `check` and `build` lines above, `frob` | C13: the statuses unchanged, the lines lost: 0, 1, 2, 0, 1, 2 | the same; the lines written into the runtime's `/dev/null` (E2) | the same; the `write` fails with `EBADF` (E5) |
| `--help`, `-h` | C2: 0 | 0 | the same |
| `check` or `build` of `/dev/stderr`, `/dev/fd/2`, `/proc/self/fd/2` or `l2` | **not decided** (W2) | 1; the diagnostic lost | `ENOENT`, so 2; the line lost |
| `build ok.vtx -o l2` | **not decided** (W2) | 2; the line, traced (E2): "it is a device, not a regular file"; `l2` kept | names nothing or the compiler's own file on 2 (replaced, 0) |
| `build ok.vtx -o l0`, standard input `ok.vtx` | what `l0` names: the source, so C8 refuses it: 2 | 2; the line lost | the same |
| `build ok.vtx -o l1`, `-o lout` | what they name: the regular file `o` | 0, the link replaced | the same |

### All three closed
This command: `check ok.vtx` 0, `check bad.vtx` 1, `check missing.vtx` 2, `build ok.vtx -o out` 0, `--help` and `-h` 0, `frob` 2. Every source that names one of the three gives 1, and every output that is a link to one of them gives 2 (E1). In E5's run with all three closed, the program's source took descriptor 0 and its new file took 1, and `l0` and `l1` then named those two files.

### What is left
One question, the same for the three descriptors: **what a source or output path names when it names a descriptor closed when the compiler started.** Everything else is decided by C2, C4, C5, C13, O1 and the last sentence of 6.3, and this command does what they say (W1). One more case follows from the runtime: **what happens when `/dev/null` cannot be opened there** (W3).

## The answers
Each is weighed against `PILLARS.md` in its order. The specification text, where there is any, is quoted exactly as it would be applied in the commit that accepts it.

### W1 — What the accepted text already decides
**Status:** Proposed. Second row: no specification text. It records readings of accepted text, as ADR-0010 C17 does, and the command already does what they say.

**Question.** With a descriptor 0, 1 or 2 closed when the compiler starts, which cases does the accepted text already decide, and does the command conform in them?

**Answer.** These, and it does (E1, E2):
- **Standard error closed: C13.** Every line the compiler cannot write is lost, and the status is the one it would otherwise have exited with. That holds for every command line, usage errors included. The runtime's `/dev/null` takes the lines.
- **Standard output closed, for `check`, `build` and a usage error: C5.** They write nothing to standard output, so its state plays no part, and their statuses are those the source and the output give.
- **Standard output closed, for `--help` and `-h`: C2,** "the status is 0 or 2". It decides that the case is open between the two, and this command gives 0.
- **Standard input closed, when no path names it: nothing reads it.** C3 makes `-` stand for nothing, so the compiler reads standard input only through a path that names it.
- **An output path that is `/dev/stdin`, `/dev/stdout`, `/dev/stderr`, `/dev/fd/N` or `/proc/self/fd/N` itself, for an ordinary user: status 2, whatever the descriptor's state.** O1 puts the temporary file in the destination directory, and the operating system refuses to make one in `/dev` (`EACCES`) or in `/proc/self/fd` (`ENOENT`), traced with nothing closed (E2: `openat(AT_FDCWD, "/dev/.vertex-….tmp", O_WRONLY|O_CREAT|O_EXCL|O_CLOEXEC, 0777) = -1 EACCES`). The last sentence of 6.3 then gives 2. As root, a file can be made in `/dev` (ADR-0010 C9, argued there from the permissions of `/dev`, not run). What `build` does then depends on what the path names when it looks, which is W2's question. Nothing was run as root here either.
- **A path that names a descriptor that is open** names the file open on it, as any path names its file. It is outside this record. One consequence is in E1: with standard input `ok.vtx`, `build ok.vtx -o l0` is refused by C8, since `l0` names the source.

**Why the second row.** No text changes, and no case is decided that the text did not decide. Each item quotes the sentence that decides it.

**What would change it:** a guardian's finding that one of these readings is not the text's. That reading would then become a question of its own.

**Specification text.** None.

### W2 — A path that names a descriptor closed when the compiler starts
**Status:** Proposed. First row: it adds specification text that says what a conforming compiler may do in a case the accepted text does not decide, so it needs a specification guardian's report, a reviewer agent's approval, and a report to the owner, who may overrule it. The command already does what the answer allows, and changes only if another option is accepted.

**Question.** If descriptor 0, 1 or 2 is closed when the compiler starts, what does a source or output path that names that descriptor name, and so what do `check` and `build` do with it?

**Options.**
- **(a) It names nothing.** The source cannot be read, and `check` and `build` give status 2 as for unreadable input. An output path that is a link to it leads to nothing, so C9 replaces the link.
  - Correctness and developer experience: the most faithful to what the user did. The line can say that the file does not exist, as gcc, Python, dash and bash say (E6).
  - **What it needs of this command.** By the time `main` runs, the runtime has put `/dev/null` on the descriptor, and safe code cannot tell that from `<>/dev/null` or `subprocess.DEVNULL` (E3). So the command needs code before the runtime: a function in `.init_array`, or a C `main` of its own that also has to do the runtime's other work, such as ignoring SIGPIPE (E4). Either needs `unsafe` outside `vertex-xfsz` or a change to its pinned text, so an amendment of ADR-0011 X3, of the first row, with the owner told (E12). A function in `.init_array` would run before `main`'s first statement, the call that ADR-0011 places first in `main`. In ADR-0011, a function put in `.init_array` through an alias of `global_asm!` was the route around `forbid` that the reviewer of `69c8895` found (its a01). The exception would now hold such a function on purpose.
  - **And knowing is not enough.** The command must also make the path name nothing. Once a descriptor is closed, the next file the command opens takes it (E5; E4, the report opened first), so it cannot simply leave it closed. If it fills it, the kernel then resolves `/dev/stdin` to whatever was put there. What remains:
    - to recognise such paths: follow each link and match `/proc/self/fd/N`, `/dev/fd/N`, `/proc/thread-self/fd/N` and whatever other spelling leads there, a list I did not try to close;
    - or to refuse any source that turns out to be the null device while a descriptor was closed at the start, which then refuses `vertex check /dev/null` too.

    Neither was built.
  - A compiler without the runtime gets (a) from the kernel, as long as none of its own files takes the descriptor first (E5).
  - Testing: a conformance fixture would have to close the descriptor with nothing in between, since a Rust program in between gives the compiler `/dev/null` (E11).
  - For an output, (a) replaces a link to `/proc/self/fd/1` with standard output closed. As root, that would include `/dev/stdout` itself, a case C9 refuses today because the link leads to the runtime's `/dev/null`. That is argued from E1 and from C9's text, not run as root. C9 already accepts replacing a link that leads to nothing.
- **(b) It names `/dev/null`: the compiler opens `/dev/null` on each closed descriptor before anything else.** A source that names it is the empty source: status 1, `missing-main` at 1:1. An output that names it is a device: status 2 (C9).
  - Correctness: one outcome, which conformance can test. Every compiler keeps its own files off descriptors 0 to 2, so no line meant for standard error lands in a file of the compiler's own (E5 shows one that did).
  - Cost to this command: none, while the runtime keeps doing it. It rests on behaviour the installed documentation does not state (E10). If the runtime stopped, safe code could do the same at the start of `main` (E4, `sanitize`).
  - Cost to another compiler: a few lines at the start, as E4's `sanitize` shows in Rust. By the manual page's account of POSIX, the system itself may open an unspecified file on those descriptors for a set-user-ID program (E8).
  - Developer experience: a standard input closed by mistake is reported as a program with no `main`, as rustc reports it (E6).
  - It decides C2's open case in effect: with `/dev/null` on descriptor 1, the usage is always written and the status is 0. C2's text, "0 or 2", would stay true but would no longer describe a choice. To keep the two consistent, C2 would be amended to 0, a change of accepted first-row text.
  - It rules out (a) for every compiler, the more faithful outcome.
- **(c) It names nothing or `/dev/null`, and the specification says so.** When the compiler opens the source and when it looks at the output path, the descriptor is either still closed or has `/dev/null` open on it. A source that names it then gives status 2 or status 1, and an output that names it is replaced as a link to nothing, or refused as a device.
  - Correctness: two outcomes, both named, and both failures for a source. No status 0 for a source that was never given.
  - It rules out the outcomes that come from a compiler's own file on the descriptor. A link to `/proc/self/fd/0` could otherwise name the source, which C8 then refuses, or the temporary file. It does not by itself keep a line meant for standard error out of a file of the compiler's own (E5), since a compiler may write to descriptor 2 after it has looked at the output path. That case is C13's, and outside this question.
  - Cost to this command: none, while the runtime keeps doing it. If the runtime stopped, the command's source would take a closed descriptor 0 (E5), and the text would not allow that. Safe code could then do what the runtime does (E4). A test that pins the command's outcome for each descriptor would notice the change (see "Follow-up").
  - Cost to another compiler: either open `/dev/null` as in (b), or keep its own files off those descriptors until it has looked at the output path.
  - Developer experience: the same as (b) for this command.
  - It leaves C2 as it is, and is worded as C2 is: the outcome depends on whether the compiler put something there, and the text says what each gives.
  - Conformance cannot test which of the two outcomes a compiler gives, as with C2's case. VTX-011 asserts neither.
- **(d) Whatever the compiler has open on the descriptor when it opens or looks at the path, or nothing.** That is true of every compiler, as the kernel does it. It allows the outcomes (c) rules out, such as `-o l0` naming the compiler's own source on descriptor 0, and it tells the reader little.
- **(e) No text; the limitation statement only.** It costs nothing now, and fails requirement 1: the text would stay silent on a case that a user of v0.1 meets, and the board's reading, under which this command departs, would stay open.

**Answer: (c).**
- (a) is the most faithful outcome, but this command can reach it only with code before the runtime, an amendment of X3 for a case met only by a parent that closes a standard stream, and even then only inexactly.
- (b) gains one testable outcome. It costs the faithful outcome for every compiler and amends C2's accepted "0 or 2".
- (c) costs nothing in code. It keeps C2's way of deciding, and it says what a reader of the specification can expect from any compiler. It also rules out the one kind of outcome that would surprise: a compiler's own file named by `/dev/stdin`.
- This is a judgement between (b) and (c), and the reviewers should question it. The first pillar does not separate them: neither gives a false success, and both keep C8 and C9. Requirement 1 favours (b). The text's precedent, C2, favours (c).

**What a user would see change:** nothing in the command. The specification would say that `vertex check /dev/stdin` with standard input closed may exit with 1 or 2, and that this command gives 1.

**What would change it:**
- a wish to test the case in conformance (VTX-011), or a second compiler. Either would argue for (b), with C2 amended to 0;
- a decision to accept code before the runtime for another reason, which would make (a) cheaper, though not exact;
- a change of the runtime that stops it opening `/dev/null`, which would make the command open it itself, in safe code (E4).

**Specification text.** Section 6.3, a new paragraph directly after the paragraph that ends "This is the rule of section 5.2 for a trap." ("Applying the texts"):

> If descriptor 0, 1 or 2 is closed when the compiler starts, then when the compiler opens the source and when it looks at the output path, that descriptor is either still closed or has `/dev/null` open on it, as it has in a compiler built on Rust's standard library, whose runtime opens `/dev/null` there before the compiler's own code runs. A source or output path that names such a descriptor, such as `/dev/stdin`, `/dev/fd/1`, `/proc/self/fd/2` or a symbolic link to one of them, therefore names nothing or `/dev/null`, and what the compiler does follows from that by sections 6.1 to 6.3. So with standard input closed, `vertex check /dev/stdin` exits with status 2, for a source that cannot be read, or with status 1, for an empty source, which has no `main` (W2).

- **"When the compiler opens the source and when it looks at the output path"** is where the text constrains a compiler. The dynamic loader of this command opens libraries on a closed descriptor and closes them again before the runtime looks (E2), and that is outside the sentence. A compiler that leaves the descriptor closed has to keep its own files off it until then. For a C compiler that means opening its files above descriptor 2 or putting `/dev/null` there itself.
- **The clause about Rust explains the second outcome.** It is the one place besides the sentence on panics where the section names Rust, and the reviewers may prefer it out.
- **The paragraph adds no row beginning with `` | ` ``,** so the test that holds the table of kinds equal to the compiler's list is unaffected. It does not touch C2's sentence or C13's paragraph.

### W3 — When `/dev/null` cannot be opened there
**Status:** Proposed. First row: it adds specification text under which, in one case, a compiler may end with none of the statuses of section 6.3, so it qualifies ADR-0006 O6. It needs a specification guardian's report, a reviewer agent's approval, and a report to the owner, who may overrule it. It does not depend on W2: its text stands alone.

**Question.** If a descriptor 0, 1 or 2 is closed when the compiler starts and `/dev/null` cannot be opened, what may the compiler do?

**Today.** The runtime aborts before `main` (E7): SIGABRT, which dash reports as 134. The traced `check` ends with the failed `openat` and the signal, so none of the command's own code runs: it opens no source and creates no file. Only `check` was run so. That `build` creates no file either is argued from the abort coming before `main`, not run.

**Options.**
- **(a) Say that the compiler may end there with none of the statuses, before it reads the source.**
  - Correctness: the text describes the one compiler of v0.1 and bounds the case. Nothing is read and the output path is not touched, so O2 holds, and no status claims anything.
  - It needs no code.
  - Cost: a case where the statuses do not hold. ADR-0011's fallback X5, not taken, would add cases of the same kind for a limit on file size. It is the first row.
- **(b) No text; the limitation statement only.** The command would depart from section 6.3's statuses in an environment without `/dev/null`, and the text would not say so (requirement 1).
- **(c) Prevent it with code before the runtime**: the same function as in W2's option (a), putting a file there before the runtime looks. This is an amendment of X3, of the first row, for an environment without `/dev/null`.
- **(d) Require status 2.** It needs (c) for this command.

**Answer: (a).** It costs no code, and it says plainly what the command does in an environment without `/dev/null`. How common such an environment is was not looked into, nor whether a system without `/dev/null` conforms to POSIX.

**What a user would see change:** nothing in the command. The specification would say that the case can end without a status.

**What would change it:** a report of the case met in practice, such as a container without `/dev/null`, which would argue for (c).

**Specification text.** Section 6.3, a new paragraph directly before the paragraph that begins "The compiler turns a Rust panic into status 3", which states O6 ("Applying the texts"):

> If descriptor 0, 1 or 2 is closed when the compiler starts and the compiler cannot open `/dev/null` on it, as when `/dev/null` does not exist, the compiler may end there, before it reads the source and with no file created, with none of the statuses of this section (W3).

## Applying the texts
- **W2's paragraph** goes in section 6.3 directly after the paragraph that ends "This is the rule of section 5.2 for a trap.", which is C13's. **W3's** goes directly before the paragraph that begins "The compiler turns a Rust panic into status 3", which is O6's. Each has an anchor of its own in accepted text, so with both they stand in the order of their numbers, whichever is accepted first.
- **The header** of the specification changes with the first of W2 and W3 to be accepted, and not again:
  - "the Claude coordinator for ADR-0009 and ADR-0010." becomes "the Claude coordinator for ADR-0009, ADR-0010 and ADR-0012.";
  - "Decision records: ADR-0002 to ADR-0006 and ADR-0008 to ADR-0010 in `docs/decisions/`." becomes "Decision records: ADR-0002 to ADR-0006, ADR-0008 to ADR-0010 and ADR-0012 in `docs/decisions/`."
- **Each old text and anchor occurs once** in the specification at `7ed51a8`. W2's and W3's paragraphs, taken from this file, were applied to scratch copies of it (E13), in the orders W2 then W3, W3 then W2, W2 alone and W3 alone:
  - each old text and anchor was found once at the moment it was applied;
  - both orders gave the same specification;
  - the rows that begin with `` | ` `` were unchanged;
  - nothing changed outside section 6.3 and the header.
- **Two interactions with ADR-0011's fallback X5**, which is not taken while X3 stands:
  - X5 quotes the header's old words "the Claude coordinator for ADR-0009 and ADR-0010." If X5 is ever put forward after W2 or W3 is accepted, its header change has to be reworded to the header as it then stands.
  - X5 extends the sentence "This is the rule of section 5.2 for a trap.", which is W2's anchor. If X5 were applied before W2, W2's paragraph would go directly after C13's paragraph as X5 leaves it.

## The limitation for a user of v0.1
VTX-011 carries one of these into the evidence for the release gate, according to what is accepted. W2's answer leaves the case open, so every statement below has a limitation.

**If W2 and W3 are accepted:**

> If descriptor 0, 1 or 2 is closed when the `vertex` command of v0.1 starts, the Rust runtime opens `/dev/null` on it before the command's own code runs, so whatever the command reads there is empty and whatever it writes there is lost. A source path that names such a descriptor, such as `/dev/stdin`, `/dev/fd/0` or `/proc/self/fd/0`, or a link to one, is read as an empty source: `check` and `build` exit with status 1 and the diagnostic `missing-main` at 1:1, where a compiler that leaves the descriptor closed would exit with status 2 because the source cannot be read. The specification allows both (W2). An output path that is a link to such a descriptor names `/dev/null`, a device, so `build` exits with status 2 and keeps the link. `vertex --help` or `-h` with standard output closed exits with status 0 (C2 allows 0 or 2), and with standard error closed every status is what it would otherwise be (C13). If `/dev/null` cannot be opened, as in an environment without it, the command is ended by the signal SIGABRT before it reads anything, with none of the statuses of section 6.3, which dash reports as status 134, and it creates no file (W3).

**If W2 is accepted and W3 is not:** the same statement, with its last sentence ending "…with none of the statuses of section 6.3, which dash reports as status 134, and it creates no file. The specification does not cover that case."

**If W2 is refused and no other option of W2 is accepted:** the same statement, with "The specification allows both (W2)." replaced by "The specification does not say which of the two is right, so a conformance test may not assume either."

**If W2's option (a) or (b) is accepted instead,** the statement is rewritten for it, in the change that accepts it.

## Follow-up
In the order of the task's acceptance on the board:
1. **This record, as Proposed**, in the pull request that proposes it. No code and no specification text.
2. **The acceptance**, in a pull request of its own: W1, W2 and W3 put forward, each with its own status line, W2's and W3's texts and the header applied to section 6.3 by "Applying the texts". W1 needs the second row. W2 and W3 need the first, each with a guardian's report, a reviewer agent's approval and a report to the owner.
3. **Code only if the accepted answer needs it.** W2 (c) and W3 (a) need none: the command already does what they allow. A step of tests only is still worth having, and it is the coordinator's to brief. Today one test closes a descriptor, standard error, in `streams.rs` (E9). In `tools/cli/tests/`, each new test closes the descriptor in the innermost shell, as `streams.rs` does, since a Rust program in between would put `/dev/null` there itself (E11). The tests would pin:
   - with each of 0, 1 and 2 closed, `check` of `/dev/stdin`, `/dev/stdout` or `/dev/stderr` gives status 1 and `missing-main`;
   - `build ok.vtx -o` a link to `/proc/self/fd/N` gives status 2, with the link kept.

   Those are the command's choice between W2's outcomes, not requirements, and they would fail if the runtime stopped opening `/dev/null`. They would pass from the start: they guard against a change, and do not show one. If W2 (a) or (b) is accepted instead, (a) needs X3 amended first and then code, tests first. (b) needs only these tests, and C2's amendment in the acceptance.
4. **VTX-011** carries the limitation statement that matches what is accepted. No fixture asserts a status for a source or output path that names a descriptor closed when the compiler starts, or for the case of W3. ADR-0010 already says that no fixture asserts a status for `--help` with standard output closed.

## Amendments
An answer amends earlier records once it is accepted, and not before. None of them is edited.

| Answer | Amends | How |
| --- | --- | --- |
| W1 | nothing | It records readings of C2, C3, C4, C5, C13, O1 and the last sentence of 6.3. |
| W2 | nothing | It fills a case no record decides. It leaves C2's sentence and C13's paragraph as they are. |
| W3 | ADR-0006 O6 | In one case, a descriptor closed at the start and `/dev/null` that cannot be opened, the compiler may end with none of O6's statuses, before it reads the source and with no file created. |

## Consequences and risks
- **The case stays open between two outcomes** (W2). A conformance suite cannot test it, and a user of v0.1 is told what this command gives.
- **The command conforms only while the runtime opens `/dev/null`.** Under W2 the command is right because the runtime fills the descriptor before the command's source or temporary file can take it. That is observed (E2) and not documented (E10). The tests proposed under "Follow-up" would notice a change.
- **A program between the shell and the compiler decides what the compiler is given** (E11). Whether a descriptor is "closed when the compiler starts" depends on every program in between, a uutils `env` or `nice` included. W2 allows both outcomes, so that changes nothing for conformance.
- **W3 is a second case beside ADR-0011's fallback X5** where the statuses do not hold, for an environment without `/dev/null`.
- **ADR-0010 C2's reason about `>/dev/null` is not quite right** (E3), and its conclusion stands. ADR-0010 is not edited. The correction is recorded here.

## Not established
- **Nothing was run as root.** As root, `-o /dev/stdout` with standard output closed would make its temporary file in `/dev` and then look at `/dev/stdout`. By E1 and C9 this command would refuse it, since it leads to the runtime's `/dev/null`, and under W2's option (a) it would be replaced. Both are argued, not run.
- **No compiler without the Rust runtime was run on these cases.** What such a compiler does is argued from what the kernel gives a C program (E5), from gcc, Python, dash and bash (E6), and from the text.
- **W3's case was run with `check` only** (E7). That `build` creates no file there is argued from the abort coming before `main`.
- **The runtime's behaviour was observed, not read.** Its source is not installed, and the documentation searched does not state it (E10). Only this toolchain, 1.100.1, was traced.
- **That a program without `unsafe` cannot tell** rests on the methods tried in E3, not on a proof.
- **How uutils `timeout` runs code before the runtime** was not looked into (E11).
- **POSIX's own text** was not read. E8 is the Linux manual page's account of it. Whether a system without `/dev/null` conforms to POSIX was not checked.
- **bash's report of the SIGABRT case** was not run. dash's, 134, was (E7).
- **Only Linux 7.0.0-43 on x86-64, glibc and `tmpfs`** were tried, with one kernel and one C library.

## Validation
For this record, as Proposed: it changes no code and no specification text. Every statement of what the command, the runtime, the kernel or a tool does was run, as E1 to E13, or is marked as argued or not run. `orchestration/checks.sh` passes at the commit that adds it (the handoff gives its output).

For the acceptance: the specification gains exactly W2's and W3's paragraphs, whichever are accepted, and the header change, and nothing else. The command does what each new sentence allows, case by case, as E1 shows today.

## Review
No report yet. The reports on the pull request that proposes this record, and what each revision changes for them, are recorded here.
