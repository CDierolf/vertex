# ADR-0012 — A standard stream closed when the compiler starts
Status: by answer. Each answer has its own status line, so that they can be accepted one by one.
- W1, what the accepted text already decides: Proposed.
- W2, a path that names a descriptor closed when the compiler starts: Proposed.
- W3, when `/dev/null` cannot be opened there: not an answer, and so without a status to accept. It records a defect of the command, reported as issue #69, the options for dealing with it, a recommendation, and the limitation for a user of v0.1.

Date: 2026-12-10 (proposed; revised the same day after the reviewer agent's report on `6ce9f6a`, and again after the specification guardian agent's and the reviewer agent's reports on `43b98dc`, in pull request #67).
Authors: Claude (Claude Code; implementer agent; task VTX-026)
Reviewers: in pull request #67, all same-vendor agent reviews, not independent ones (see "Review"):
- at `6ce9f6a`, a Claude reviewer agent: changes requested, F1 to F3;
- at `43b98dc`, a Claude specification guardian agent: not at that head. W1's fourth item goes beyond its sentences, W3 is not an answer under the RFC skill's table, and the sentence on an RFC was not accurate;
- at `43b98dc`, the same reviewer agent as at `6ce9f6a`: approved with nonblocking suggestions, R2-1 to R2-4. It returned before the guardian agent's report was posted;
- this revision: no agent has reviewed it.

Decision authority (owner or delegated agents): the coordinator, under GOVERNANCE.md ("Delegated engineering authority"), by the procedure of `.claude/skills/vertex-rfc/SKILL.md`, except where the owner is named below.
- W1 adds no specification text. It records how the accepted text decides the cases it already decides, so that the command's behaviour there does not rest on an unrecorded reading. It is the second row: a specification guardian's verdict that it leaves the meaning of the language alone, and a reviewer agent's approval.
- W2 adds specification text for a case the accepted text does not decide, and so says what a conforming compiler may do. It is the first row: a specification guardian's report of what changes for a user, a reviewer agent's approval, and a report to the owner, who may overrule it.
- Which record W2's acceptance needs is open. Three things bear on it:
  - the skill's third row has an ADR propose the answer to a case the specification does not decide, met while implementing, and has it accepted "as the row it falls under";
  - `GOVERNANCE.md` says that a foundational change "now needs an RFC", with a guardian's report, a reviewer agent's approval and a report to the owner;
  - ADR-0010 and ADR-0011 kept first-row answers in ADRs, with the first row's procedure. That is a precedent, not the rule.

  Which of these governs W2's acceptance is a reading of the owner's file. The coordinator reports that it has put the question to the owner, who had not answered when this revision was written. It does not bear on merging this record as Proposed.
- W3 is not an answer. The command departs from accepted text in its case, and no row of the skill's table accepts a nonconformance. Who decides what:
  - whether VTX-026 leaves the defect unfixed: the coordinator, with a reviewer agent's approval;
  - whether v0.1 is released with it: the owner (`CLAUDE.md`, rule 8; the skill's fourth row, "a release"). VTX-011 carries it into the evidence for the release gate;
  - options (a), (c) and (d): each would be a first-row answer, put forward on its own and accepted by that row's procedure. Option (e) is the second row as far as accepted text goes, and the first row as well if W2 has been accepted by then (W3).

Decision evidence (PR and reviewed SHA): pull request #67, which proposes this record.
- At `0a70c80` the record was first proposed. A reviewer agent reviewed it at `6ce9f6a`, which adds only the merge of `main` and the board's entry, and requested changes, F1 to F3.
- At `5172345` the second revision answered that report. `43b98dc` adds only the board's head. A specification guardian agent did not pass it, and the reviewer agent approved it with suggestions. The coordinator did not merge it.
- This revision answers both reports on `43b98dc`.

Supersedes: none. W1 and W2 as proposed amend nothing, and W3, which is not an answer, amends nothing. Of W3's options, each of which would be put forward on its own: (a) and (d) would amend ADR-0010 C13 and the statuses it keeps (ADR-0006 O6; ADR-0010 C2, C4, C7, C8, C9, C17, C18 and C16's order; ADR-0009 Z2 and Z4), and (a) ADR-0006 O5 as well under one reading of the case with only descriptor 0 or 1 closed; (c) would amend ADR-0011 X3; (c) and (e) would amend W2 if it had been accepted ("Amendments"). No earlier record is edited.

## Question
When descriptor 0, 1 or 2 is closed when the `vertex` command starts, what does a source or output path that names that descriptor name, such as `/dev/stdin`, `/dev/fd/N`, `/proc/self/fd/N` or a symbolic link to one of them, and what do `check`, `build` and `--help` then do?

## Context
**Where the case comes from.** The reviewer agent of pull request #50 found that `exec 0<&-; vertex check /dev/stdin` exits with status 1, and the coordinator reproduced it. ADR-0010 records it as out of scope there ("Review", the reports at `adce2e3`: "`exec 0<&-; vertex check /dev/stdin` exits 1, where a compiler written in C would report unreadable input with status 2"), and its "Consequences and risks" says that VTX-026 tracks it. The task's acceptance on the board says: "The accepted text does not address the case: row 2 of section 6.3 gives status 2 for input that cannot be read, and nothing says whether a source that names a descriptor closed when the compiler starts is such input or is the empty file the runtime put there."

**How it was observed.**
- **The build.** `orchestration/capped cargo build --locked -p vertex-cli`, debug profile with `CARGO_PROFILE_DEV_DEBUG=0`, in the task's worktree at `7ed51a8`, which was `main` when it was built, on 2026-12-10. Rust 1.100.1. The branch has since merged `main` at `f33f780` and at `7463dd4`. Neither changes anything under `tools/` or `compiler/`, `Cargo.toml` or `Cargo.lock` (`git diff --stat 7ed51a8`, E19, run at `c0a70bf` and again at `43b98dc`, on which this revision is made), so the command at this revision has the same sources.
- **The host.** Linux 7.0.0-43, x86-64, an ordinary user (uid 1000), on `tmpfs`. `/bin/sh` is dash, bash is 5.3.9, gcc is 15.2.0, strace is 6.19, `unshare` is util-linux 2.41.3. `cat`, `env`, `nice` and `timeout` are uutils coreutils 0.10.0, which is written in Rust.
- **The runs.** The runs are named E1 to E22 below, and the handoff of VTX-026, `docs/handoffs/VTX-026-closed-streams.md`, names each script and its output, kept in a scratch directory outside the repository. E14 to E19 were run for the second revision, after the review of `6ce9f6a`, and E20 to E22, with E13 again, for this one, after the reviews of `43b98dc`.
  - Every run of the command, of a prototype or of another program whose output this record uses went through `orchestration/capped`. E9 and E19 are reads of the repository with `grep` and `git`.
  - E12's two probes were commands typed in the task's worktree, not a script. The handoff gives them.
  - Four runs of E1's script for one case, while it was being written, ran the command under `timeout` but not under `capped`. Their output is not used.
- **How a descriptor is closed.** dash closes it (`exec 0<&-`, `exec 1>&-` or `exec 2>&-`) in the innermost shell, and then replaces itself with the program by `exec`. A program started between that shell and the compiler can put `/dev/null` on the descriptor first (E11), so nothing runs in between.

### What the Rust runtime does before `main`
- **It opens `/dev/null` on each closed descriptor.** Traced (E2): with descriptor N closed, once the dynamic loader has loaded the libraries, `poll([{fd=0, events=0}, {fd=1, events=0}, {fd=2, events=0}], 3, 0)` reports `POLLNVAL` for N, and `openat(AT_FDCWD, "/dev/null", O_RDWR) = N` follows. With all three closed, one `openat` returns 0, then `dup(0) = 1` and `dup(0) = 2`, so the three share one open file. With `0</dev/null` instead, the `poll` times out with nothing to report and no `/dev/null` is opened.
- **That happens before `main`.** Traced in this order (E2): the `poll`, the `openat` of `/dev/null`, the runtime's `rt_sigaction(SIGPIPE, … SIG_IGN …)`, then `rt_sigaction(SIGXFSZ, … SIG_IGN …)`, which is the first statement of `main` (`vertex_xfsz::ignore_file_size_signal`, ADR-0011 X3), and only then the source is opened.
- **Any file opened while a descriptor is closed takes it.** With descriptor 0 closed, the dynamic loader opened `/etc/ld.so.cache`, `libgcc_s.so.1` and `libc.so.6` on descriptor 0, one after the other, and closed each again before the runtime's `poll` (E2, E7).
- **When `/dev/null` cannot be opened, the runtime aborts.** In a new user and mount namespace (`unshare -r -m`) with an empty `tmpfs` mounted over `/dev` (E7): with descriptor 0 closed, `vertex check ok.vtx` traced `openat(AT_FDCWD, "/dev/null", O_RDWR) = -1 ENOENT`, then `tgkill(…, SIGABRT)`, and the process was killed by SIGABRT. dash reported status 134, and the captured standard error held "Aborted". With no descriptor closed, in the same namespace, `vertex check ok.vtx` exited 0.
- **That holds for every command line tried** (E14, the same namespace and `tmpfs`). Ten command lines were run with each of 0, 1 and 2 closed and with all three closed: `check` of `ok.vtx`, `bad.vtx`, `missing.vtx` and `/dev/stdin`, `build` of `ok.vtx` and `bad.vtx` to `out`, `build ok.vtx -o l1`, `--help`, `-h` and `frob`. All 40 were ended by SIGABRT, status 134 from dash, with nothing on standard output or standard error and no file created. With nothing closed, each gave what it gives with `/dev` in place (0, 1 and 2 for the three sources, 0 and 1 for the two builds to `out`, 0 for `--help` and `-h`, 2 for `frob`, and 0 for `-o l1`, which replaced the link), except `check /dev/stdin`, which gave 2 because `/dev/stdin` itself is missing there. E20 adds two things in the same kind of namespace. A source one byte over the limit of section 2.1 (16,777,217 bytes): with nothing closed, `check big.vtx` gave 1 with `source-too-large`; with 0, 1 or 2 closed, or all three, it was ended by SIGABRT (134) with nothing written. And the three pairs E14 did not run, 0 and 1, 0 and 2, 1 and 2 closed, each with `check bad.vtx`, `check ok.vtx`, `--help` and `build ok.vtx -o out`: all twelve were ended by SIGABRT, with nothing written and no file created.
- **What `/dev/null` names is the environment's** (E15, the same kind of namespace, with something else bound over `/dev/null` by `mount --bind`, one namespace per case). The runtime opens whatever the name leads to:
  - a regular file holding a program that returns 5: with 0 closed, `check /dev/stdin` and `build /dev/stdin -o out` gave status 0, and the second wrote `out`. With 1 closed, `build ok.vtx -o l1` gave 0 and replaced the link, and `--help` gave 0 and wrote the usage into that file, over the program. With 2 closed, `check bad.vtx` gave 1 and its diagnostic went into that file, and `build ok.vtx -o l2` gave 0 and replaced the link;
  - a FIFO: with 0 closed, `check /dev/stdin` and `build /dev/stdin -o out` waited until `timeout` ended them (124), and so did `check /dev/stdout` with 1 closed. `--help` with 1 closed gave 0. `-o l1` with 1 closed gave 2, "it is a FIFO, not a regular file";
  - `/dev/zero`: with 0 closed, `check /dev/stdin` gave 1 with `source-too-large`, and `-o l1` with 1 closed gave 2, "it is a device".
- **A set-user-ID start is argued, not run.** For a process that gains privilege at `execve`, glibc's loader is argued to fill closed descriptors itself, before the Rust runtime looks: `/dev/full` for writing on 0, `/dev/null` for reading on 1 and 2. This host's loader, from glibc 2.43, holds both names (E16), and E8's account of POSIX allows the system to open such files. Nothing set-user-ID was run. E16 gives the command those descriptors by dash instead: `check /dev/stdin` gave 1 with `source-too-large`, `--help` gave 2 ("cannot write the usage: Bad file descriptor"), `build ok.vtx -o l1` gave 2 ("it is a device"), and `check bad.vtx` with descriptor 2 read-only gave 1.
- **The installed documentation does not say so.** The toolchain's `rustdoc` rendered every public item of `std::io`, `std::os::fd`, `std::os::unix`, `std::os::linux`, `std::process`, `std::fs` and `std::env` from the installed library, 242 pages (E10). `/dev/null` appears only in `Stdio::null` ("the equivalent of attaching the stream to /dev/null") and in the nightly-only `StdioExt::take_fd` (`stdio_swap`), which the pages of `Stdin`, `Stdout`, `Stderr` and their locks repeat. No page says that the runtime opens `/dev/null` on a closed descriptor, and no stable item reports that it did. `rust-src` is not installed (E10), so the runtime's source was not read: what it does is what the traces show.

### What the command does today
E1 runs 50 command lines, each with no descriptor closed, with each of 0, 1 and 2 closed, and with all three closed: 250 cases. Standard input is `ok.vtx` (a valid program), standard output the empty file `o` and standard error the empty file `e`, unless closed. `l0`, `l1` and `l2` are symbolic links to `/proc/self/fd/0`, `/1` and `/2`, and `lout` is one to `/dev/stdout`, each in the directory of the run. `/dev/null` is the null device there, and nothing is set-user-ID. The tables under "The cases, stream by stream" give the results. In short:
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
- **Section 6.1, C4:** "Every command line that is neither of the two forms nor `vertex --help` or `vertex -h` is a usage error, with status 2 of section 6.3."
- **Section 6.1, O1:** "On success, `build` writes the executable to a temporary file in the destination directory and renames it over the output path."
- **Section 6.1, C8:** "If, when it looks just before the rename, the output path names the file the source was read from, the same device and inode after symbolic links are followed, it exits with status 2 after the four phases".
- **Section 6.1, C9:** "`build` does not replace an existing output that, when it looks just before the rename, is neither a regular file nor a symbolic link, such as a directory, a FIFO, a socket or a device, or is a symbolic link that, followed, leads to one of those. … A symbolic link that leads to a regular file, to nothing, or to a target that cannot be examined … is replaced unless another bullet of this section refuses it".
- **Section 6.2, C5:** "`check`, `build` and a usage error write nothing to standard output."
- **Section 6.2, O5:** "The compiler must report the first error in source order within the first phase that fails; it may report more (O5)."
- **Section 2.1, Z2:** "A longer file is not a v0.1 program, whatever it contains (Z2); section 6.2 says how it is reported." ADR-0009 Z2: "Both `check` and `build` reject it with status 1".
- **Section 6.2, the table of kinds:** `missing-main`, "no function named `main`", at 1:1.
- **Section 6.3, the table of statuses (O6):** 0 is "success", 1 "the source program was rejected", 2 a "usage or I/O error", 3 an "internal compiler error". It names no other outcome, and no sentence of the section makes an exception for a closed descriptor.
- **Section 6.3, row 2:** "usage or I/O error: bad arguments or unreadable input, the usage of `--help` or `-h` when it cannot be written, and, for `build` only, an output that cannot be written or that section 6.1 does not let it replace".
- **Section 6.3, C13:** "The status does not depend on whether standard error can be written. When it is closed, or is a pipe whose reader has gone, the compiler exits with the status it would otherwise have exited with, and what it could not write is lost".
- **Section 6.3, its last sentence:** "Any other failure to read the source or to write the output that the operating system reports to the compiler, such as a full disk or a quota, is status 2."

ADR-0010 C2 gives its reason for leaving the closed standard output open: "A program built on Rust's standard library never sees a closed standard output", and "Deciding 0 would make a C compiler ignore a failed write. Deciding 2 would make this command break requirement 6. Both are worse than saying the case is open."

**What the text does not decide.** No sentence says what a path names when it names a descriptor that was closed when the compiler started, nor whether the compiler may open something on that descriptor first. "Unreadable input" (row 2) and a failure "that the operating system reports" (the last sentence of 6.3) decide the case if the path names nothing when the compiler opens it, as it does for a program without the runtime (E5). They do not decide it when the path names `/dev/null`, as it does for this command (E1). The text does not say which of the two is the source. The same holds for an output path, through C9: a link that leads to nothing is replaced, and one that leads to a device is refused.

### Where `/dev/null` cannot be opened: what the text decides and what it leaves open
The first revision of this record called the whole case undecided, and the reviewer agent of `6ce9f6a` found that the text decides it (F1). The second revision then said the text decides every command line there. The specification guardian agent of `43b98dc` found that this goes beyond the sentences for descriptors 0 and 1. This revision claims only what C13 decides.

**With standard error closed, alone or with others, C13 decides.** "The status does not depend on whether standard error can be written", and the sentence has no exception. ADR-0010 rejected letting a process die by a signal there, C13's option (c) for SIGPIPE, because "the shell sees 141, which is not one of the four statuses", and ADR-0011 reads C13 the same way for SIGXFSZ. So each such command line has the status it would have with standard error open, the one that O6's table and the sentences that give statuses give it: C2, C4, C7, C8, C9, C17 and C18 of ADR-0010, and Z2 and Z4 of ADR-0009. The command is ended by SIGABRT instead (E14; E20 for a source over the limit), so it departs from C13. That is the defect W3 records.

**With descriptor 0 or 1 closed, or both, and standard error open, the text does not decide.** C2, C4, O5, Z2 and O6's table say what the compiler writes and what status it exits with. The command is ended before its own code runs, so it writes nothing and exits with no status: `check bad.vtx` reports no error (E14), and `check big.vtx` gives no status 1 (E20). Whether those sentences reach a compiler that a signal ends is the question that ADR-0011, accepted, records as open for SIGXFSZ:
- "**It has departed.** Row 2 and C2 say what the compiler exits with. SIGXFSZ can be prevented by the compiler itself, as the Rust runtime prevents SIGPIPE."
- "**The case is outside them.** O2 expects that 'a signal ends the process', and the statuses say how the compiler exits when it exits."

and "Nothing in the text chooses between those two." ADR-0011 took up ADR-0010's "Open question: a limit on file size", which asked whether the command should ignore SIGXFSZ or the specification should leave the outcome open. It made this command ignore SIGXFSZ (X3, X4) and left the reading open for compilers in general.

**This record does not answer that question here, and restricts its claim instead.** The alternative was to argue, as an answer of its own (the skill's third row), that an abort raised by the compiler's own runtime is not ADR-0011's case of a signal from outside. The leads, both ways:
- **For "departed":**
  - O6's sentence, "The compiler turns a Rust panic into status 3; left alone a panic exits 101 (O6)", already asks a compiler to turn its runtime's own way of ending into a status.
  - ADR-0008's context counts an abort of the compiler's own making, a stack overflow, as "none of the exit statuses of section 6.3", and its requirement 1 is that no source makes the compiler crash.
  - SIGABRT here is raised by the process itself, and a compiler could prevent it (W3's options (c) and (e)), which is the reason ADR-0011 gives for its "departed" reading.
  - Under that reading the command would also depart from O5, as the reviewer agent of `43b98dc` found (R2-3), and from Z2.
- **For "outside":**
  - ADR-0011's sentence above, and O2's "if a signal ends the process", which assumes that a signal may end a conforming compiler.
  - What sets the case off is the environment, a missing `/dev/null` with a closed descriptor, as a limit on file size is, and not the source.
  - O6's sentence is about a panic, which the compiler's code can turn into a status. This abort comes before any of that code runs (E7), and a panic hook cannot reach it, since it is not a panic (the reviewer agent of `43b98dc`).
  - The guardian agent of `43b98dc`, checking option (a)'s list, found that O5 "stays true only because nothing is read": no phase runs, so none fails.

Both sides have weight, and the text has neither. I restrict the claim, for three reasons:
- An answer of its own would decide whether the statuses reach a compiler ended by a signal. That is ADR-0011's open question in another case, and any line the answer drew, by who raises the signal or whether the compiler could prevent it, would bear on that question too. It belongs in a first-row answer that takes both cases together, not in this record.
- Nothing this record proposes needs it. The defect exists through C13's cases alone. Every fix weighed under W3 removes the abort for the three descriptors at once. The limitation can say what the command does with each descriptor without either reading.
- VTX-011's acceptance already keeps its fixtures from assuming either reading of ADR-0010's open question on a limit on file size. Restricted, this record asks the same of this case ("Follow-up").

## Requirements
1. **Each case has one outcome where conformance can test it. Where the specification leaves a case open, it says so** (ADR-0010, requirement 1).
2. **Status 1 only for a source the compiler read and rejected, and status 0 only for a usage or an executable that was written.** C2 already allows status 0 for `--help` with standard output closed, and this record does not change that.
3. **No `unsafe` outside ADR-0011's exception**, unless an answer amends X3, which is of the first row (ADR-0010 requirement 6, as X3 qualifies it).
4. **C8 and C9 keep guarding** what they guard. No answer lets `build` replace what either refuses today.
5. **Weighed by `PILLARS.md`**, in its order: security and correctness, performance, developer experience, reliability and maintainability, independence.

## The cases, stream by stream
"This command" is E1, unless another run is named, with `/dev/null` the null device. Where `/dev/null` cannot be opened, every case below with a descriptor closed ends by SIGABRT instead (E14, W3). Where another file is there, the cases follow from that file (E15). "Without the runtime" is what the kernel gives a program that does not fill the descriptor first (E5, E17), and what sections 6.1 and 6.3 then give. Such a program's own files take the descriptor: its source first, then its temporary file. No compiler without the runtime was run.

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
| `build ok.vtx -o l0` | **not decided** (W2) | 2, "it is a device, not a regular file" (C9); `l0` kept | `l0` names nothing (C9: replaced, 0), or the file the compiler opened on 0: its source (C8: 2; E5, E17) or its temporary file (C9: replaced, 0) |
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
| `build ok.vtx -o l1`, `-o lout` (`lout` → `/dev/stdout`) | **not decided** (W2) | 2, "it is a device, not a regular file"; the links kept | names nothing (C9: replaced, 0), or the file the compiler opened on 1: its source (C8: 2; E17) or its temporary file (C9: replaced, 0) |
| `build ok.vtx -o l0`, standard input `ok.vtx` | what `l0` names: the source, so C8 refuses it: 2 | 2, "it is the source file" | the same |
| `build ok.vtx -o l2` | what `l2` names: the regular file `e` | 0, `l2` replaced, `e` kept | the same |

### Descriptor 2 closed
| Case | The accepted text | This command | Without the runtime |
| --- | --- | --- | --- |
| the five `check` and `build` lines above, `frob` | C13: the statuses unchanged, the lines lost: 0, 1, 2, 0, 1, 2 | the same; the lines written into the runtime's `/dev/null` (E2) | the same; the `write` fails with `EBADF` (E5) |
| `--help`, `-h` | C2: 0 | 0 | the same |
| `check` or `build` of `/dev/stderr`, `/dev/fd/2`, `/proc/self/fd/2` or `l2` | **not decided** (W2) | 1; the diagnostic lost | `ENOENT`, so 2; the line lost |
| `build ok.vtx -o l2` | **not decided** (W2) | 2; the line, traced (E2): "it is a device, not a regular file"; `l2` kept | names nothing (C9: replaced, 0), or the file the compiler opened on 2: its source (C8: 2; E17) or its temporary file (C9: replaced, 0) |
| `build ok.vtx -o l0`, standard input `ok.vtx` | what `l0` names: the source, so C8 refuses it: 2 | 2; the line lost | the same |
| `build ok.vtx -o l1`, `-o lout` | what they name: the regular file `o` | 0, the link replaced | the same |

### All three closed
This command: `check ok.vtx` 0, `check bad.vtx` 1, `check missing.vtx` 2, `build ok.vtx -o out` 0, `--help` and `-h` 0, `frob` 2. Every source that names one of the three gives 1, and every output that is a link to one of them gives 2 (E1). In E5's run with all three closed, the program's source took descriptor 0 and its new file took 1, and `l0` and `l1` then named those two files.

### What is left
One question, the same for the three descriptors: **what a source or output path names when it names a descriptor closed when the compiler started.** Everything else is decided by C2, C4, C5, C13, O1, O6's table and the last sentence of 6.3. Where `/dev/null` can be opened, this command does what they say (W1). Where it cannot, C13 still decides the cases with standard error closed, and the command departs from it (E14): that is not a question for the text but a defect of the command (W3). With only descriptor 0 or 1 closed there, whether a compiler ended by a signal departs from the statuses is ADR-0011's open question, which this record does not answer (see above).

**A case outside the question.** A link to `/proc/self/fd/3`, with nothing closed, names whatever the command has open on descriptor 3 when it looks. E18 traced `build ok.vtx -o l3`: the command had closed its source, made its temporary file on descriptor 3, and then looked at `l3`, which led to that temporary file, a regular file. C9 lets a link to a regular file be replaced, so the rename replaced `l3` and the status was 0. The reviewer agent of pull request #67 found the same. It is outside W2, which is about descriptors 0, 1 and 2, and C9 already decides it.

## The answers, and the defect
W1 and W2 are answers. W3 is not: it records a defect of the command and the options for it. Each is weighed against `PILLARS.md` in its order. The specification text, where there is any, is quoted exactly as it would be applied in the commit that accepts it.

### W1 — What the accepted text already decides
**Status:** Proposed. Second row: no specification text. It records readings of accepted text, as ADR-0010 C17 does. The command already does what they say where `/dev/null` can be opened. Where it cannot, it departs from C13 with standard error closed (W3).

**Question.** With a descriptor 0, 1 or 2 closed when the compiler starts, which cases does the accepted text already decide, and does the command conform in them?

**Answer.** These. The command does what they say where the runtime can open `/dev/null` (E1, E2). Where it cannot, the command departs from C13 whenever standard error is closed (E14, E20), and W3 records that. With only descriptor 0 or 1 closed there, W1 reads nothing either way.
- **Standard error closed: C13.** Every line the compiler cannot write is lost, and the status is the one it would otherwise have exited with. That holds for every command line, usage errors included, and C13 makes no exception for an environment without `/dev/null`. Where `/dev/null` can be opened, the runtime's `/dev/null` takes the lines.
- **Standard output closed, for `check`, `build` and a usage error: C5.** They write nothing to standard output, so its state plays no part, and their statuses are those the source and the output give.
- **Standard output closed, for `--help` and `-h`: C2,** "the status is 0 or 2". It decides that the case is open between the two, and this command gives 0 where `/dev/null` is the null device. Given `/dev/null` read-only, as a set-user-ID start is argued to give it, it gives 2 (E16), which C2 also allows.
- **Where `/dev/null` cannot be opened, C13 still decides the cases with standard error closed.** No sentence of section 6 makes C13 depend on `/dev/null`, and ADR-0010 rejected a death by signal under C13 because it gives none of the four statuses. With only descriptor 0 or 1 closed, whether C2, C4, O5, Z2 and O6's table reach a compiler that a signal ends is ADR-0011's open question, and this item does not read it either way ("Where `/dev/null` cannot be opened").
- **Standard input closed, when no path names it: nothing reads it.** C3 makes `-` stand for nothing, so the compiler reads standard input only through a path that names it.
- **An output path that is `/dev/stdin`, `/dev/stdout`, `/dev/stderr`, `/dev/fd/N` or `/proc/self/fd/N` itself, for an ordinary user: status 2, whatever the descriptor's state.** O1 puts the temporary file in the destination directory, and the operating system refuses to make one in `/dev` (`EACCES`) or in `/proc/self/fd` (`ENOENT`), traced with nothing closed (E2: `openat(AT_FDCWD, "/dev/.vertex-….tmp", O_WRONLY|O_CREAT|O_EXCL|O_CLOEXEC, 0777) = -1 EACCES`). The last sentence of 6.3 then gives 2. As root, a file can be made in `/dev` (ADR-0010 C9, argued there from the permissions of `/dev`, not run). What `build` does then depends on what the path names when it looks, which is W2's question. Nothing was run as root here either.
- **A path that names a descriptor that is open** names the file open on it, as any path names its file. It is outside this record. One consequence is in E1: with standard input `ok.vtx`, `build ok.vtx -o l0` is refused by C8, since `l0` names the source.

**Why the second row.** No text changes, and no case is decided that the text did not decide. Each item quotes the sentence that decides it. The first revision of this answer said the command conforms "for every command line" with standard error closed. That was true only where `/dev/null` can be opened (F1 of the review). The second revision said that, where `/dev/null` cannot be opened, the statuses still hold for every descriptor. The guardian agent of `43b98dc` found that this goes beyond the sentences for descriptors 0 and 1, and the item now claims only C13's cases.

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
  - The one outcome is one only where `/dev/null` is the null device and the compiler gained no privilege when it was started. With another file bound over `/dev/null`, this command gives status 0, waits, or reports `source-too-large` (E15). Given the descriptors a set-user-ID start is argued to give, it reports `source-too-large` for `/dev/stdin` and gives 2 for `--help` (E16). So (b) as worded would not hold of this command everywhere either, and naming "the null device" would make the command depart wherever something else is there.
- **(c) It names nothing, the file at `/dev/null`, or, for a compiler that gained privilege, a file the operating system or its C library put there, and the specification says so.** When the compiler opens the source and when it looks at the output path, the descriptor is either still closed, or has open on it the file that the name `/dev/null` leads to, or, if the compiler gained privilege when it was started, has open on it a file that the operating system or its C library opened there. Where `/dev/null` is the null device and the compiler gained no privilege, a source that names the descriptor gives status 2 or status 1, and an output that names it is replaced as a link to nothing, or refused as a device.
  - Correctness: in the usual environment, two outcomes, both named, and both failures for a source. Status 0 for such a source needs a file holding a program at `/dev/null`, which the environment put there (E15). The path then names a program, and 0 is that program's status, not a success for a source never given.
  - Why not "the null device": E15 and E16 show this command meeting other files there, so that wording would make it depart in those environments. Why "the file that the name `/dev/null` leads to" and not "`/dev/null`": the runtime opens the name, and what it leads to is the environment's (E15). Why "if the compiler gained privilege when it was started … the operating system or its C library": the account of POSIX in E8 lets the system open "an unspecified file" on those descriptors for a process that "would gain privilege", and glibc's loader is argued to (E16). The clause is tied to that case, so that it cannot cover a file that a language runtime of the compiler's own opens at start-up, such as a log file left on a closed descriptor 2 (the reviewer agent of `43b98dc`, R2-2); that would be the compiler's own file, which the next bullet rules out. "The operating system" is the term of the last sentence of section 6.3.
  - It rules out the outcomes that come from a compiler's own file on the descriptor. A link to `/proc/self/fd/0` could otherwise name the source, which C8 then refuses, or the temporary file. It does not by itself keep a line meant for standard error out of a file of the compiler's own (E5), since a compiler may write to descriptor 2 after it has looked at the output path. That case is C13's, and outside this question.
  - Cost to this command: none, while the runtime keeps doing it. If the runtime stopped, the command's source would take a closed descriptor 0 (E5), and the text would not allow that. Safe code could then do what the runtime does (E4). A test that pins the command's outcome for each descriptor would notice the change (see "Follow-up").
  - Cost to another compiler: either open `/dev/null` as in (b), or keep its own files off those descriptors until it has looked at the output path.
  - Developer experience: the same as (b) for this command.
  - It leaves C2 as it is, and is worded as C2 is: the outcome depends on whether the compiler put something there, and the text says what each gives.
  - Conformance cannot test which of the two outcomes a compiler gives, as with C2's case. It can test the limits, as the reviewer agent of pull request #67 pointed out: with the descriptor closed with nothing in between (E11) and `/dev/null` the null device, a source that names it gives status 1 or 2 and creates no file, and an output link to it gives status 0 with the link replaced, or 2 with the link kept. The first revision of this record said VTX-011 asserts neither outcome. It may assert those limits instead; that is VTX-011's to decide ("Follow-up").
- **(d) Whatever the compiler has open on the descriptor when it opens or looks at the path, or nothing.** That is true of every compiler, as the kernel does it. It allows the outcomes (c) rules out, such as `-o l0` naming the compiler's own source on descriptor 0, and it tells the reader little.
- **(e) No text; the limitation statement only.** It costs nothing now, and fails requirement 1: the text would stay silent on a case that a user of v0.1 meets, and the board's reading, under which this command departs, would stay open.

**Answer: (c).**
- (a) is the most faithful outcome, but this command can reach it only with code before the runtime, an amendment of X3 for a case met only by a parent that closes a standard stream, and even then only inexactly.
- (b) gains one testable outcome, and only where `/dev/null` is the null device (E15, E16). It costs the faithful outcome for every compiler and amends C2's accepted "0 or 2".
- (c) costs nothing in code. It keeps C2's way of deciding, and it says what a reader of the specification can expect from any compiler. It also rules out the one kind of outcome that would surprise: a compiler's own file named by `/dev/stdin`. Its limits can be tested, so conformance loses less than the first revision said.
- This is a judgement between (b) and (c), and the reviewers should question it. The first pillar does not separate them: neither gives a false success, and both keep C8 and C9. Requirement 1 favours (b). The text's precedent, C2, favours (c), and so does E15: (b) would not give its one outcome where something else is at `/dev/null`. The reviewer agent of pull request #67 would also choose (c).

**What a user would see change:** nothing in the command. The specification would say that `vertex check /dev/stdin` with standard input closed may exit with 1 or 2 where `/dev/null` is the null device and the compiler gained no privilege, and this record says that this command gives 1 there.

**What would change it:**
- a wish for one outcome in conformance (VTX-011), beyond the limits that (c) lets it test, or a second compiler. Either would argue for (b), with C2 amended to 0, and with (b)'s outcome bounded to environments where `/dev/null` is the null device;
- a decision to accept code before the runtime for another reason, which would make (a) cheaper, though not exact;
- a change of the runtime that stops it opening `/dev/null`, which would make the command open it itself, in safe code (E4).

**Specification text.** Section 6.3, a new paragraph directly after the paragraph that ends "This is the rule of section 5.2 for a trap." ("Applying the texts"):

> If descriptor 0, 1 or 2 is closed when the compiler starts, then when the compiler opens the source and when it looks at the output path, that descriptor is either still closed, or has open on it the file that the name `/dev/null` leads to, or, if the compiler gained privilege when it was started, has open on it a file that the operating system or its C library opened there. A source or output path that names such a descriptor, such as `/dev/stdin`, `/dev/fd/1`, `/proc/self/fd/2` or a symbolic link to one of them, therefore names nothing or that file, and what the compiler does follows from that by sections 6.1 to 6.3. So, where `/dev/null` is the null device and the compiler gained no privilege when it was started, `vertex check /dev/stdin` with standard input closed exits with status 2, for a source that cannot be read, or with status 1, for an empty source, which has no `main` (W2).

- **The example's condition comes first**, so that it governs both outcomes. The second revision put it inside the status-1 branch, so that the sentence still named status 2 where another file at `/dev/null` gives 0, a wait or `source-too-large` (the reviewer agent of `43b98dc`, R2-1, and the guardian agent).
- **"When the compiler opens the source and when it looks at the output path"** is where the text constrains a compiler. The dynamic loader of this command opens libraries on a closed descriptor and closes them again before the runtime looks (E2), and that is outside the sentence. A compiler that leaves the descriptor closed has to keep its own files off it until then. For a C compiler that means opening its files above descriptor 2 or putting `/dev/null` there itself.
- **The sentence no longer names Rust.** The first revision said "as it has in a compiler built on Rust's standard library, whose runtime opens `/dev/null` there before the compiler's own code runs". The reviewer agent of pull request #67 would take that clause out of normative text, and I agree, for two reasons of my own. The behaviour is not documented (E10). And it is not always so even for this command: where the descriptor is already open when the runtime looks, the runtime opens nothing (E2, the run with `0</dev/null`), which is what a set-user-ID start is argued to lead to, and where `/dev/null` is another file, what it opens is that file (E15). The explanation stays in this record.
- **What the sentence allows in an unusual environment.** A file holding a program at `/dev/null` makes `check /dev/stdin` give 0, and a FIFO there makes the compiler wait for input that never comes (E15). Both follow from what the path then names. What a compiler does with a source that blocks when read is not said anywhere in section 6, which is a silence beyond this question ("Not established").
- **The paragraph adds no row beginning with `` | ` ``,** so the test that holds the table of kinds equal to the compiler's list is unaffected. It does not touch C2's sentence or C13's paragraph.

### W3 — When `/dev/null` cannot be opened there: a defect of the command
**Status:** not an answer. The command departs from accepted text in this case, and no row of the RFC skill's table accepts a nonconformance: an answer can change the text or decide what it leaves open, but it cannot let a command differ from what the text says. So W3 has nothing to accept. It records the defect, reported as issue #69, the options for dealing with it and what each costs, a recommendation, and the limitation for a user of v0.1. Who decides what is under "Decision authority" at the head of this record. The second revision proposed option (b) as a second-row answer; the guardian agent of `43b98dc` found that no row of the table accepts it, and the coordinator took that form. W3 does not depend on W2, except that options (c) and (e) would put a file of the compiler's own on the descriptor, which W2's text does not allow.

**The defect** (issue #69, opened by the coordinator). Where `/dev/null` cannot be opened, for example in an environment that has none, and descriptor 0, 1 or 2 is closed when `vertex` starts, the Rust runtime aborts the process before `main` runs (E7). It is ended by SIGABRT, which dash reports as status 134 with "Aborted". It reads nothing, writes nothing and creates no file. E14 ran ten command lines with each of 0, 1 and 2 closed and with all three closed, `build`, `--help` and a usage error included: all 40 were ended so. E20 adds a source over the limit of section 2.1. With no descriptor closed, the command runs normally in the same environment. None of the command's own code runs, since the abort comes before `main` (E7's trace).

**Against the accepted text** ("Where `/dev/null` cannot be opened").
- With standard error closed, alone or with others, C13 gives each command line the status it would otherwise have had, and the command gives none. That departs from accepted text, and it is the defect.
- With only descriptor 0 or 1 closed, whether the command departs is ADR-0011's open question, which this record does not answer. Under the reading that the statuses reach a compiler ended by a signal, it departs there too, from C2, C4, O5, Z2 and O6's table. Under the other reading it does not. Issue #69, opened while pull request #67 was still settling this, says the same of the case with standard error closed; this record leaves the other case open.

**The options, and what each costs.**
- **(a) Change the text: the compiler may end there, before it reads the source, with nothing written, no file created and none of the statuses.**
  - A change of accepted text, of the first row, put forward on its own.
  - What it amends: C13, whose sentence would gain an exception, and with it, for standard error closed, the statuses C13 keeps:
    - ADR-0006 O6, the table of section 6.3;
    - ADR-0010 C2 (`--help` and `-h`), C4 (a usage error), C7 (an output path that names no file), C8 and C9 (an output that is the source, or is not a regular file), C17 and C18 (status 2 when the source's identity or the output's entry cannot be read), and the order C16 reads from section 6.1;
    - ADR-0009 Z2 (status 1 for a source over the limit) and Z4 (status 3 for a limit of code generation).

    For descriptor 0 or 1 alone, it would amend the same statuses and O5 under the reading that they reach a compiler ended by a signal. Under the other reading it would only settle the case.
  - It leaves true O2 (the output path is not touched), O7's "one exits with status 1 exactly when the other does" (neither exits 1), C5 (nothing is written to standard output) and C12 (neither 0 nor 1). This list is my reading of the accepted records named, in the manner of ADR-0011 X5's list. The guardian agent of `43b98dc` checked the second revision's list against ADR-0010 C1 to C18, the O decisions and Z4. Z2, and O5 under the one reading, are added here, as the reviewer agent of `43b98dc` asked (R2-3).
  - Its text is not drafted here. The second revision's draft is withdrawn: its words "none of the statuses of this section" would not have reached O5, in section 6.2 (R2-3), nor C2's and C4's bullets, in section 6.1. A proposal of (a) would draft words that reach each sentence it amends, as X5's text does for its case.
  - Correctness: the text would then describe this command, and would bound the case: nothing read, nothing written, no status claimed.
  - Cost: every compiler loses those guarantees in that environment, to describe one runtime's abort. ADR-0011 kept its own answer of this kind, X5, only as a fallback in case the owner refused the code that keeps the statuses.
  - It needs no code.
- **(b) Leave the defect unfixed in v0.1, reported and stated for the user.**
  - Correctness: the text stays as accepted, and this record and issue #69 say plainly that the command does not meet C13 there. The command does not give a false success: it is killed by a signal, which a shell reports as a failure (134 from dash, with "Aborted"), it reads nothing, and it creates nothing (E14).
  - Cost: v0.1 knowingly departs from accepted text in an environment without `/dev/null`, whenever standard error is also closed. A conformance suite that runs with `/dev/null` in place does not meet the case.
  - It needs no code and no record of its own. The coordinator decides it for VTX-026, with a reviewer agent's approval, and the owner for the release.
- **(c) Fix the command with code before the runtime.**
  - A function in `.init_array` finds each closed descriptor and fills it before the runtime looks, with something that needs no file system, so that the runtime does not abort.
  - **A prototype works.** The reviewer agent of `43b98dc` built one outside the repository, with a pipe end on each closed descriptor: the read end on 0 and the write end on 1 and 2, the other end closed. I ran it again, unchanged, in a fresh directory and a namespace without `/dev/null` (E21). With 0, 1 or 2 closed, or all three, it was not aborted and exited 0. With 0 closed, opening and reading `/proc/self/fd/0` gave 0 bytes at once, so a source that names it would be empty. With 1 closed, a write to standard output failed with `EPIPE`, "Broken pipe", so the usage could not be written. That is the prototype, not the command: the command with such a function was not built.
  - It needs `unsafe` beyond `vertex-xfsz`, so an amendment of ADR-0011 X3, of the first row, with the owner told (E12). It would also run before the call that X3 puts first in `main`.
  - A path that names the descriptor would then name a pipe, which W2's text does not allow. `check /dev/stdin` would give 1 for an empty source, where W2 gives 2 for a source that names nothing, and `-o l1` would be refused, where W2 has the link replaced. With W2 accepted, (c) would amend it too.
  - Tests would need a namespace without `/dev/null`, as E14 uses, in `tools/cli/tests/`.
  - The reviewer agent of `43b98dc` also reports, from runs of its own, that no route without `unsafe` gets ahead of the runtime's check: code in `main` comes too late; a parent that ignores SIGABRT still sees 134; the abort is not a panic, so a panic hook does not apply; and a linker argument is foreign code that needs a build script or Cargo configuration, which the checks refuse. I did not run those.
- **(d) Require status 2 there.** A change of accepted text, of the first row: it would amend C13 and the statuses it keeps, as (a) does, and it needs the code of (c) or (e) for this command.
- **(e) A launcher.** A shell script installed as `vertex` fills each closed descriptor and then replaces itself with the compiled command. The reviewer agent of `43b98dc` named it as an option that needs no `unsafe`, and did not run it. I built a prototype outside the repository and ran it (E22). It is a dash script. For each of 0, 1 and 2 that is closed, it opens `/dev/null` for reading and writing where `/dev/null` exists, and the root directory for reading where it does not. Then it `exec`s the command.
  - **Without `/dev/null`**, in the same kind of namespace as E14, none of the 28 command lines with a descriptor closed was ended by a signal.
    - With standard error closed, each status was the one it has with standard error open: `check ok.vtx` 0, `check bad.vtx` 1, `build ok.vtx -o out` 0 with `out` written, `--help` 0 and `frob` 2. C13 is met.
    - With 1 closed, `--help` gave 2, "Bad file descriptor", which C2 allows.
    - A path that names a filled descriptor names the root directory: `check /proc/self/fd/0` with 0 closed gave 2, "Is a directory", and `build ok.vtx -o l1` with 1 closed gave 2, "it is a directory".
  - **With `/dev` in place**, each of the 35 command lines gave the status and the standard error that E1 records for it, such as 1 with `missing-main` for `check /proc/self/fd/0` with 0 closed, and 2, "it is a device", for `-o l1` with 1 closed.
  - **Time:** 200 runs of `--help` took 0.74 ms a run directly and 1.60 ms a run through the launcher, about 0.86 ms more, on this host and under `capped`. That is one measurement, not a benchmark.
  - **Costs:**
    - It needs no `unsafe` and no change to the Rust sources. As far as accepted text goes it is a choice of implementation, an ADR of the second row.
    - Where `/dev/null` cannot be opened, it puts a file of the compiler's own on the descriptor, as (c) does, which W2's text does not allow. Under W2, `-o l1` with 1 closed names nothing and is replaced, with status 0, and the launcher gives 2. With W2 accepted, (e) would amend it too, of the first row.
    - It fixes the defect only for whoever runs the launcher. The compiled command still aborts, and whatever runs it directly meets the defect: `cargo run`, and the tests in `tools/cli/tests/`, which run `CARGO_BIN_EXE_vertex` (`tests/common/mod.rs`). A test of the fix would have to run the launcher.
    - It makes the `vertex` command two files, one of them in another language. It needs a POSIX shell at a fixed path, which an environment without `/dev` may lack as well; that is argued, not checked. I found no installation step in `README.md`, `START_HERE.md`, `ROADMAP.md` or `docs/architecture/` that would put the two in place together.
    - Each run starts one process more.
    - The prototype leaves open how a launcher finds the command: it takes the path from an environment variable, which a real one must not. Nor did I try a `/dev/null` that exists but cannot be opened, where dash exits if the redirection of `exec` fails.

**Recommendation.**
- **Within VTX-026: leave the defect unfixed, (b).** That is the coordinator's choice, with a reviewer agent's approval.
- **For v0.1: release with it as a known limitation**, stated as below. That is the owner's decision at the release gate.
- **If it is to be fixed: (c)**, put forward on its own as a first-row amendment of X3, and of W2 if W2 has been accepted by then. It is the only option that fixes the command wherever it is run, and its prototype works (E21).
  - Not (a): it withdraws C13's guarantee from every compiler, to describe one runtime's abort. The number of records it amends measures that.
  - Not (e): it fixes the case only for whoever runs the launcher, leaves the compiled command as it is, and adds a second program in another language. The reviewer agent of `43b98dc` did not think it beats (b). Having run it, I agree.
  - Not (d): it changes the text and still needs the code.
- **Why (b) now.** (c) costs the first row twice, X3 and W2, and more `unsafe`, for an environment where the command today fails loudly, reads nothing and creates nothing. ADR-0011 paid for `unsafe` to keep C13 under a limit on file size, a case met by an ordinary `ulimit -f`. This one needs both a closed standard descriptor and a missing `/dev/null`. (b) keeps the text right, costs nothing now, and tells the user. If the case is met in practice, (c) remains open, and the text would not have to change back.
- On `PILLARS.md`'s first pillar, (a) makes the text weaker so that the command looks right, and (b) keeps the text right and says the command is not. The reviewers should question the recommendation.

**What a user would see change:** nothing in the command or in the specification. The limitation for v0.1 and issue #69 would say that, where `/dev/null` cannot be opened, the command is ended by SIGABRT whenever a standard descriptor is closed, and that with standard error closed the specification does not allow it.

**What would change the recommendation:** a report of the case met in practice, such as a container or a sandbox without `/dev/null` that also closes a standard descriptor, would argue for (c). An owner's refusal to release with the defect would leave (a), (c) or (e).

**Specification text.** None.

## Applying the texts
- **W2's paragraph** goes in section 6.3 directly after the paragraph that ends "This is the rule of section 5.2 for a trap.", which is C13's. It is the only text this record proposes. W3 has none, and its option (a), if it were ever put forward, would draft its own text and anchor.
- **The header** of the specification changes with W2's text, if it is accepted:
  - "the Claude coordinator for ADR-0009 and ADR-0010." becomes "the Claude coordinator for ADR-0009, ADR-0010 and ADR-0012.";
  - "Decision records: ADR-0002 to ADR-0006 and ADR-0008 to ADR-0010 in `docs/decisions/`." becomes "Decision records: ADR-0002 to ADR-0006, ADR-0008 to ADR-0010 and ADR-0012 in `docs/decisions/`."

  If W2 is accepted through an RFC ("Decision authority"), the header names that RFC too, as the guardian agent of `43b98dc` noted, and these words are redrafted in that change.
- **Each old text and the anchor occur once** in the specification at `7ed51a8`, and at this revision, which has not changed it. W2's paragraph, taken from this file as revised, and the header change were applied to a scratch copy of the specification at `7ed51a8` (E13, run again for this revision). With W3's text gone there is one order left, W2 alone, and that is what was run:
  - the record holds one quoted paragraph of specification text, W2's, and none for W3;
  - each old text and the anchor was found once at the moment it was applied;
  - the rows that begin with `` | ` `` were unchanged;
  - nothing changed outside section 6.3 and the header.
- **Two interactions with ADR-0011's fallback X5**, which is not taken while X3 stands:
  - X5 quotes the header's old words "the Claude coordinator for ADR-0009 and ADR-0010." If X5 is ever put forward after W2 is accepted, its header change has to be reworded to the header as it then stands.
  - X5 extends the sentence "This is the rule of section 5.2 for a trap.", which is W2's anchor. If X5 were applied before W2, W2's paragraph would go directly after C13's paragraph as X5 leaves it.

## The limitation for a user of v0.1
VTX-011 carries one of these into the evidence for the release gate, according to what is accepted and whether the defect of W3 is fixed. W2's answer leaves a case open and W3 records a defect, so every statement below has a limitation.

**If W2 is accepted as proposed and the defect of W3 is not fixed:**

> If descriptor 0, 1 or 2 is closed when the `vertex` command of v0.1 starts, the Rust runtime opens `/dev/null` on it before the command's own code runs, unless a file is already open there. Where `/dev/null` is the null device, whatever the command reads there is empty and whatever it writes there is lost. A source path that names such a descriptor, such as `/dev/stdin`, `/dev/fd/0` or `/proc/self/fd/0`, or a link to one, is then read as an empty source: `check` and `build` exit with status 1 and the diagnostic `missing-main` at 1:1, where a compiler that leaves the descriptor closed would exit with status 2 because the source cannot be read. The specification allows both (W2). An output path that is a link to such a descriptor names `/dev/null`, a device, so `build` exits with status 2 and keeps the link. `vertex --help` or `-h` with standard output closed exits with status 0 (C2 allows 0 or 2), and with standard error closed every status is what it would otherwise be (C13).
>
> Where `/dev/null` names another file, the command reads and writes that file in the same way: a program there is read as the source and can give status 0, an output path that is a link to such a descriptor is replaced if that file is a regular file, a FIFO there makes the command wait, and lines meant for a closed standard error are written into it. The specification allows that too (W2). If the command gains privilege when it is started, the C library is argued to fill closed descriptors itself first, with `/dev/full` on 0 and `/dev/null` for reading on 1 and 2; given those, `check /dev/stdin` reports `source-too-large` and `--help` exits with status 2. No command that gains privilege was run.
>
> Where `/dev/null` cannot be opened, as in an environment without it, the command is ended by the signal SIGABRT before it reads anything whenever descriptor 0, 1 or 2 is closed, which dash reports as status 134; it writes nothing and creates no file. With standard error closed, the specification gives the command line the status it would have with standard error open, so there this is a defect of the v0.1 command, which v0.1 does not fix (W3; issue #69). With only standard input or standard output closed, the specification does not say whether a compiler may be ended by a signal, so a conformance test may not assume either.

**If the defect is fixed, or W3's option (a) is accepted:** the last paragraph is rewritten in the change that does it.

**If W2 is refused and no other option of W2 is accepted:** the same statement, with "The specification allows both (W2)." replaced by "The specification does not say which of the two is right, so a conformance test may not assume either.", and "The specification allows that too (W2)." left out.

**If W2's option (a) or (b) is accepted instead,** the statement is rewritten for it, in the change that accepts it.

## Follow-up
In the order of the task's acceptance on the board:
1. **This record, as Proposed**, in pull request #67. No code and no specification text.
2. **The acceptance**, in a pull request of its own: W1 and W2 put forward, each with its own status line, and W2's text and the header applied to section 6.3 by "Applying the texts". W1 needs the second row. W2 needs the first, with a guardian's report, a reviewer agent's approval and a report to the owner, in the record that the owner's answer on an RFC settles ("Decision authority"). At acceptance the owner hears, as the guardian agent of `43b98dc` listed:
   - W2's new obligation on every compiler: to keep its own files off descriptors 0 to 2 until it has looked at the paths, or to put `/dev/null` there;
   - that `check /dev/stdin` may then exit 1 or 2;
   - the defect of W3, with the release decision the owner's.

   W3 has nothing to accept. Whether VTX-026 leaves its defect unfixed is the coordinator's choice, with a reviewer agent's approval, and this record recommends it. The release decision reaches the owner with VTX-011's evidence for the release gate. Issue #69 says it will be brought up to date with what this record says when it merges, which is the coordinator's.
3. **Code only if the accepted answer needs it.** W2 (c) needs none, and leaving W3's defect unfixed needs none: the command already does what W2 allows. A step of tests only is still worth having, and it is the coordinator's to brief. Today one test closes a descriptor, standard error, in `streams.rs` (E9). In `tools/cli/tests/`, each new test closes the descriptor in the innermost shell, as `streams.rs` does, since a Rust program in between would put `/dev/null` there itself (E11). The tests would pin:
   - with each of 0, 1 and 2 closed, `check` of `/dev/stdin`, `/dev/stdout` or `/dev/stderr` gives status 1 and `missing-main`;
   - `build ok.vtx -o` a link to `/proc/self/fd/N` gives status 2, with the link kept.

   Those are the command's choice between W2's outcomes, not requirements, and they would fail if the runtime stopped opening `/dev/null`. They would pass from the start: they guard against a change, and do not show one. If W2 (a) or (b) is accepted instead, (a) needs X3 amended first and then code, tests first. (b) needs only these tests, and C2's amendment in the acceptance. If W3's option (c) is chosen later, it needs X3 amended, W2's text widened if W2 has been accepted, and then code, tests first, in a namespace without `/dev/null` as E14 runs. Option (e) needs W2 widened in the same case, and tests that run the launcher.
4. **VTX-011** carries the limitation statement that matches what is accepted. Under W2 (c) it may assert the limits that (c) leaves, as the reviewer agent of pull request #67 suggested: with the descriptor closed in the innermost shell and `/dev/null` the null device, a source that names it gives status 1 or 2 and creates no file, and an output link to it gives 0 with the link replaced or 2 with the link kept. Whether to add those fixtures is VTX-011's and the coordinator's. No fixture can assert W3's case without a namespace that removes `/dev/null`, and none should assert the command's status there. With standard error closed the command departs from the text. With only descriptor 0 or 1 closed the text does not decide whether a compiler may be ended by a signal, so no fixture should assume either reading, as VTX-011's acceptance already asks for ADR-0010's open question on a limit on file size. ADR-0010 already says that no fixture asserts a status for `--help` with standard output closed.

## Amendments
An answer amends earlier records once it is accepted, and not before. None of them is edited.

| Answer | Amends | How |
| --- | --- | --- |
| W1 | nothing | It records readings of C2, C3, C4, C5, C13, O1, O6's table and the last sentence of 6.3. |
| W2 | nothing | It fills a case no record decides. It leaves C2's sentence and C13's paragraph as they are. |
| W3 | nothing | It is not an answer. It records a defect of the command, issue #69, and leaves the text as it is. |
| W3's option (a), not proposed | ADR-0010 C13, and the statuses it keeps: ADR-0006 O6 (the table of section 6.3); ADR-0010 C2, C4, C7, C8, C9, C17 and C18, and C16's order; ADR-0009 Z2 and Z4. With only descriptor 0 or 1 closed, the same and ADR-0006 O5, under the reading that the statuses reach a compiler ended by a signal | Where a descriptor 0, 1 or 2 is closed at the start and `/dev/null` cannot be opened, the compiler may end before it reads the source, with nothing written, no file created and none of their statuses. |
| W3's option (c), not proposed | ADR-0011 X3; W2, if it has been accepted | `unsafe` outside `vertex-xfsz`, run before `main`; a pipe on a closed descriptor, which a path that names it then names. |
| W3's option (d), not proposed | as (a) | Status 2 required where (a) allows none. |
| W3's option (e), not proposed | W2, if it has been accepted | The launcher's own file on a closed descriptor where `/dev/null` cannot be opened, which a path that names it then names. |

## Consequences and risks
- **The case stays open between two outcomes** (W2). A conformance suite cannot test which, but it can test the limits ("Follow-up"), and a user of v0.1 is told what this command gives.
- **The command conforms to W2 because the runtime fills the descriptor** before the command's source or temporary file can take it. That is observed (E2) and not documented (E10). The tests proposed under "Follow-up" would notice a change.
- **What `/dev/null` names decides what the command reads and writes** there (E15). Where an environment puts a regular file at `/dev/null`, the command writes the usage or diagnostics meant for a closed stream into that file. W2's text allows this, since the file is the one the name leads to. It is the environment's doing, and it is the same for any program built on the runtime.
- **A program between the shell and the compiler decides what the compiler is given** (E11). Whether a descriptor is "closed when the compiler starts" depends on every program in between, a uutils `env` or `nice` included. W2 allows both outcomes, so that changes nothing for conformance.
- **W2 adds an obligation on every compiler**, though it amends no text: to keep its own files off descriptors 0 to 2 until it has looked at the paths, or to put `/dev/null` there (the guardian agent of `43b98dc`). The owner is told at acceptance ("Follow-up").
- **v0.1 departs from accepted text where `/dev/null` cannot be opened and standard error is closed** (W3, E14, E20), knowingly, if the defect is left unfixed. The owner decides at the release gate whether that is acceptable. With only descriptor 0 or 1 closed there, whether it departs is ADR-0011's open question.
- **ADR-0010 C2's reason about `>/dev/null` is not quite right** (E3), and its conclusion stands. ADR-0010 is not edited. The correction is recorded here.

## Not established
- **Nothing was run as root.** As root, `-o /dev/stdout` with standard output closed would make its temporary file in `/dev` and then look at `/dev/stdout`. By E1 and C9 this command would refuse it, since it leads to the runtime's `/dev/null`, and under W2's option (a) it would be replaced. Both are argued, not run.
- **Nothing set-user-ID, set-group-ID or with file capabilities was run.** That glibc's loader fills closed descriptors for such a process is argued: from E8's account of POSIX, and from the two names in this host's loader (E16). glibc's source was not read. E16 gives the command those descriptors by dash, which shows what it does with them, not that glibc gives them.
- **No compiler without the Rust runtime was run on these cases.** What such a compiler does is argued from what the kernel gives a C program (E5, E17), from gcc, Python, dash and bash (E6), and from the text.
- **W3's option (c) was built only as the reviewer agent's prototype** (E21), not in the command. Whether Rust offers a stable way to turn the runtime's check off was not looked into.
- **W3's option (e) was run only as a prototype** (E22). How a real launcher finds the command, a `/dev/null` that exists but cannot be opened, and an environment without a shell were not tried.
- **Whether the statuses reach a compiler ended by a signal**, with only descriptor 0 or 1 closed and `/dev/null` unopenable, is not decided by the text and is not answered here, by choice ("Where `/dev/null` cannot be opened").
- **Where the command blocks with a FIFO at `/dev/null`** was not traced (E15): it waited until `timeout` ended it. What a compiler does with a source that blocks when read is not said in section 6, and was not looked into beyond this.
- **Other files at `/dev/null`** than those of E15 were not tried: a directory, a socket, a terminal.
- **The runtime's behaviour was observed, not read.** Its source is not installed, and the documentation searched does not state it (E10). Only this toolchain, 1.100.1, was traced.
- **That a program without `unsafe` cannot tell** rests on the methods tried in E3, not on a proof. The reviewer agent of pull request #67 tried more methods and reports the same.
- **How uutils `timeout` runs code before the runtime** was not looked into (E11).
- **POSIX's own text** was not read. E8 is the Linux manual page's account of it. Whether a system without `/dev/null` conforms to POSIX, and how often the command meets one, were not checked.
- **bash's report of the SIGABRT case** was not run. dash's, 134, was (E7, E14).
- **Only Linux 7.0.0-43 on x86-64, glibc 2.43 and `tmpfs`** were tried, with one kernel and one C library.

## Validation
For this record, as Proposed: it changes no code and no specification text. Every statement of what the command, the runtime, the kernel or a tool does was run, as E1 to E22, or is marked as argued or not run. `orchestration/checks.sh` passes at the commit that adds this revision (the handoff says where its output is).

For the acceptance: the specification gains exactly W2's paragraph and the header change, if W2 is accepted, and nothing else. The command does what the new sentence allows, case by case, as E1 and E15 show today.

## Review
**At `6ce9f6a`, pull request #67: a Claude reviewer agent requested changes**, F1 to F3. The coordinator reproduced F1 and accepted all three. Same-vendor agent review, not an independent one. The report and the coordinator's dispositions are a comment on the pull request. What the second revision, `5172345`, changed for each:
- **F1 (blocks): where `/dev/null` cannot be opened, the accepted text decides every case and the command departs from it.** Reproduced by E14: 40 command lines with a descriptor closed, `build`, `--help` and `frob` included, all ended by SIGABRT, no file created. The record then said that the text decides the case, and W1 was qualified. W3 was weighed again knowing that it is a departure, and proposed (b): no change of text, the departure recorded as a defect of the command that v0.1 does not fix, for the owner's release decision. Its option (a), the first revision's answer, listed every record it would amend. The limitation's variants and the handoff were corrected. This revision restricts the claim to C13's cases and recasts W3 as a defect, after the reports on `43b98dc` below.
- **F2: W2's text, option (c)'s claim and the limitation assumed that `/dev/null` is the null device.** Reproduced by E15 (a regular file, a FIFO and `/dev/zero` bound over `/dev/null`) and, for the set-user-ID case, by E16, which gives the command the argued descriptors by dash. W2's text then named "the file that the name `/dev/null` leads to" or "a file that the system opened there", which this revision ties to a compiler that gained privilege (R2-2 below), and it no longer names Rust's runtime. Its example and the limitation are qualified, and the set-user-ID case is marked as argued.
- **F3: the "Without the runtime" cells for `-o l1`, `-o lout` and `-o l2` lacked the source.** Reproduced by E17: a C program opened its source on the closed descriptor, and the link then named the source. The cells now give C8's status 2 as one of the outcomes.
- **The reviewer agent's questions on W2:** that the harness can test (c)'s limits is taken into option (c) and "Follow-up". The clause naming Rust's runtime is taken out of the normative sentence, for reasons given under W2's text. `-o l3` naming the command's own temporary file, which E18 traced, is recorded under "What is left" as outside W2 and decided by C9.

**At `43b98dc`, pull request #67: a Claude specification guardian agent did not pass that head.** `43b98dc` is the second revision, `5172345`, with the board's head added. Same-vendor agent review, not an independent one. It found W2's first row right, the correction of C2's reason acceptable and "Applying the texts" sound, and asked for three fixes before merging, and two wordings of W2 before acceptance. The coordinator accepted them. The report and the dispositions are a comment on the pull request. What this revision changes:
- **W1's fourth item, "What the text does decide", W3's "What the text requires" and the limitation's last paragraph went beyond their sentences** for descriptors 0 and 1. The claim is restricted to C13's cases wherever it was made, and the case with only 0 or 1 closed is recorded as ADR-0011's open question, with the leads both ways and the reasons for not answering it here ("Where `/dev/null` cannot be opened"). Run: E20, a source over the limit with each descriptor closed.
- **W3 was not an answer under the table.** It is recast as a defect, issue #69, with the options, their costs, a recommendation, who decides what, and the limitation. The status lines, "Decision authority", "Supersedes", "Amendments", "Follow-up", "Consequences" and the handoff follow.
- **"Whether it needs an RFC of its own is the coordinator's decision" was not accurate.** "Decision authority" now states the skill's third row, `GOVERNANCE.md`'s sentence and the precedent of ADR-0010 and ADR-0011, and that the question is open with the owner.
- **W2's wordings:** "the operating system", and the example's condition at the head of its sentence. Both made now. "Applying the texts" notes that an RFC, if W2 goes through one, is named in the header too. E13 was run again on W2's text alone.
- **What the owner hears at acceptance** is listed under "Follow-up".

**At `43b98dc`, pull request #67: the Claude reviewer agent of `6ce9f6a` approved with nonblocking suggestions**, R2-1 to R2-4. Same-vendor agent review, not an independent one. It returned before the guardian agent's report was posted, and found W3's option (b) rightly second row, which the coordinator did not take, for the guardian agent's form. The report and the dispositions are a comment on the pull request. What this revision changes:
- **R2-1:** the condition "where `/dev/null` is the null device …" now heads the example's sentence and governs both outcomes.
- **R2-2:** "a file that the system opened there when it started the compiler" is tied to its case: "if the compiler gained privilege when it was started, … a file that the operating system or its C library opened there". The limitation says "gains privilege". Option (c)'s reasons say why a runtime's own start-up file is not covered.
- **R2-3:** Z2 joins the statuses that C13 keeps, in the lists of what the command departs from and what option (a) would amend. O5 joins the weighing of the case with only descriptor 0 or 1 closed, and option (a)'s list under the reading that the statuses reach it. The draft of option (a)'s text, which would not have reached O5, is withdrawn.
- **R2-4** is about the description of the pull request, which is the coordinator's, and nothing here changes it.
- **Its remark on a launcher:** weighed as option (e), and run as a prototype (E22). Its prototype of option (c) was run again (E21).

No agent has reviewed this revision.
