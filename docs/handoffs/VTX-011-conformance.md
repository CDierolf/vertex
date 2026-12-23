# Engineering handoff

Task ID: VTX-011
Primary: Claude (a Claude agent, for the coordinator)
Reviewer: none yet
Branch: feat/VTX-011-conformance
Base SHA: b1644a4, with `origin/main` merged in at fdd121e and at ab179fa
Head SHA: the branch's head, which the report to the coordinator names
Status: ready for review. This agent pushed nothing.

## Scope and acceptance criteria
| The board asks | Shown by |
| --- | --- |
| Factorial exits 120 | "Evidence for the owner's release gate", and the fixture `5.1-evaluation/factorial` |
| All required valid and invalid tests | the 440 conformance fixtures; `tests/conformance/FIXTURES.md` maps the README's list to them |
| ELF inspection | of every program the fixtures build, by the runner; of factorial's and of the command, by `readelf` |
| Deterministic rebuild | of every program, by the runner; of the command, by two clean checkouts |
| The official executable and no other, a wrong linkage or entry rejected | `runner/official.py`, by the recipe's own check |
| Evidence for the owner's release gate, with the limitations and their records | the next section |

## Evidence for the owner's release gate
**In one sentence:** the official `vertex` command, built by the one recipe from this branch, passed all 440 conformance fixtures, two of which rest on an open reading of the specification, and v0.1 would ship with the limitations listed below, of which some still need the owner's word.

This is the work of Claude agents and same-vendor agent reviews. No independent party has reviewed it.

### Which executable
| | |
| --- | --- |
| SHA-256 | `4011832975287717d0622b8466565e200a72170069cce1f1c83e897e6490c622`, 1,893,816 bytes |
| Built by | `orchestration/release-build.sh`, in a clean clone of `be069ab` |
| Toolchain | rustc and Cargo 1.100.1; GCC 15.2.0; LLD 23.1.5 |
| C library, linked into it | glibc 2.43 (Ubuntu 2.43-2ubuntu2.8), `libc.a` SHA-256 `bd001ad97ed0c0794e360a40bc080e261ae04ba8a2ffcbce7af30481e56476ea` |
| Where it was built and run | one machine, Linux 7.0.0-48, x86-64, as an ordinary user |

It is byte for byte the file on which VTX-035 made its measurements, and on which issue #78's fix was verified. The commits after `be069ab` change documents and checks, not the command. CI builds its own with another C library (Ubuntu 24.04's), so its file is another one, with another SHA-256.

**This is not yet the file a user would download.** VTX-036 makes the release. If that file has another SHA-256, the run below has to be made on it.

### What ran on it, and what passed
| What | Result |
| --- | --- |
| Conformance fixtures, all of them | 440 ran, 440 passed, 0 failed, 0 skipped. No difference from the specification was found. Two of them, a call without arguments at depth 128, rest on a reading that the text does not settle ("Known limitations", 1): without them it is 438 of 438 |
| The 19 programs that trap, run again with standard error closed, and with a pipe nobody reads | 19 and 19, all with status 70 |
| Fixtures with two errors, a set of its own that is never counted as conformance | 16 ran, 16 passed |
| `examples/factorial.vtx` | builds, and the program exits with 120 |
| The command's own tests, `orchestration/release-build.sh --test` | 374 passed, 0 failed, 2 ignored; the two need much memory and passed when run by name: a build of the densest source at the size limit, in 7 seconds, and the most errors a source can have |
| ELF form of factorial's program | a 64-bit x86-64 executable, linked statically: no interpreter, no dynamic section, one segment that is readable and executable and not writable, a stack that is not executable, entered inside that segment. `objdump` decodes all of its code. The runner checks the same for every program it builds |
| ELF form of the command | static, position-independent, no interpreter, no shared library, no segment that is both writable and executable, entered at `vertex_entry` |

**Deterministic rebuild, and what is not claimed:**
- **Programs.** The specification does not ask for it; the board does. All 134 accepted programs of the fixtures were built twice by the official executable, from different directories and with other names for the source and the output, and once by an ordinary debug build of the same sources: 134 of 134 the same bytes each time.
- **The command.** Two clean clones of `be069ab`, in directories of different depth and length, and a second build in the first of them: the same bytes all three times.
- **Not claimed:** that another machine, user, toolchain, linker or C library gives the same file. The project promises nobody a reproducible build of the command, and none of these was tried but CI's C library, which gives another file.

### What was not run
- Any other machine, kernel or processor.
- A start by a set-user-ID or set-group-ID file, by the real root, or under a security module. The secure-execution tests use a file capability in a user namespace.
- An operating system whose table of open files is really full. What is said of it rests on errors that were injected.
- A file system other than `tmpfs`, for the fixtures' own files. The records' measurements were made on `tmpfs` too.
- Status 3, an internal error of the compiler: no source may cause it.
- What a program does when it exhausts its stack: the specification says that no conformance test depends on it (section 5.4).
- The fixtures against planted defects of the compiler were run before the merge of ab179fa, on ordinary builds ("Exact test commands"). They test the fixtures and not the executable.
- A second computation of the fixtures' expected results by another agent, for all of them ("Second computation").

### What must reach the owner before v0.1 is released
Nothing here is answered, and none of it is waived. "Ship it" means that v0.1 is released with the case named as a limitation. A policy is a filter on system calls, as a sandbox sets one.

**What the command does.** Each is in the tables below.

1. **Issue #98: a policy can end this command where the command before the fixes of issues #69 and #78 ran.** The owner's answer of 2026-12-21 was to have the whole list "At the release gate". Its first case, a policy on `close`, is carried by the owner's decision of 2026-12-11. Four are not: a refused second open of `/dev/null`, a killed second `dup`, a refused second `poll`, and a killed call of the entry point in secure-execution mode. *For each: ship it, or fix it first?*
2. **Issues #69 and #79: the ends that the fix does not reach.** The owner does not release with the defect of issue #69 (ADR-0012, W3). *For each of these: does it count under that decision and block the release, or ship it?*
   - (a) 134 at a limit of 1 or 2 open files, where there is no `/dev/null` and a descriptor below the limit is closed: 0, or at a limit of 2 also 1 (ADR-0016's row 12 in `absent`);
   - (b) 134 where the system's table of open files is full (the `ENFILE` form, ADR-0016);
   - (c) 134 where `/dev/null` cannot be opened and a policy refuses `fcntl`, or makes `poll` fail with `EINVAL` or `ENOMEM`;
   - (d) 159 where `/dev/null` cannot be opened and a policy kills `epoll_create1`, `fcntl` or an `open` with `O_CLOEXEC`.
3. **Issue #95: a policy that refuses `poll` with an error such as `EPERM` ends every start with 134**, with nothing closed too. *Ship it, or fix it first?*
4. **Issue #96: the one line that says why the command cannot start is written in eight pieces**, and another writer can come between them. *Ship it, or fix it first?*
5. **Issue #120: the specification does not say what a compiler may do where the operating system answers falsely about a standard descriptor.** *Ship with that open, or decide the text first?*
6. **A signal that the command's own write raises can end it**, where another process has asked the system to send one when that output changes. ADR-0014 records it as open ("Beyond the question", line 454), and it has no issue. *Ship it, or decide first whether section 6.3 covers it?*

ADR-0012 says of the ends that its fix leaves, issues #95 and #96 among them, that "the owner has decided none of those below" (line 947). Issue #94 is among them too, and is not asked: the official command has no loader and does not end so.

**The release itself.** These belong to VTX-036 or to GOVERNANCE.md. They are listed and not argued here.

| | The question | The options | Record |
| --- | --- | --- | --- |
| 7 | The rule for the C library that is fixed in the file | adopt ChatGPT's answer to question 2, by name; or make another rule | ADR-0015, condition 5 (line 259): "the owner's rule to make, as part of the release decision"; VTX-036 |
| 8 | Licence handling | adopt ChatGPT's answer to the rest of question 5, by name; or another | ADR-0015, "Decision authority"; VTX-036 |
| 9 | Signing | adopt ChatGPT's answer to the rest of question 6, by name; or another | the same; GOVERNANCE.md, line 29 |
| 10 | The contribution policy, which "remain[s] to be chosen before a release" | choose one; or amend that line | GOVERNANCE.md, line 29 |
| 11 | Whether v0.1 promises compatibility | no; or yes, and the spelling of `i64` and `Bool` is settled first | specification, section 4.2, line 160 |
| 12 | The release workflow, with the repository settings it needs, and the release | approve the workflow's pull request, or not; authorise the release, or not | VTX-036; ADR-0015, "What this record does not decide" |

**Answered by the owner on 2026-12-17, and not carried out yet** (RFC-0004, which is Proposed and binds nothing until it is accepted):
- ADR-0001, on which v0.1's x86-64 and ELF output rests, is to be accepted for v0.1 as it stands (Owner decision 9). It still says Proposed.
- A release that calls a target "supported" needs an evidence record for it, and Linux on x86-64 is called "Tier 1 (provisional)" until there are a second build host and the harness's own records (Owner decisions 1 and 2). The evidence here is of one build host.

### Every limitation v0.1 would ship with
"134", "137", "139" and "159" are what a shell reports when SIGABRT, SIGKILL, SIGSEGV or SIGSYS ends the command. "Unusable" is a standard descriptor that is closed, or open only as a path. The tables are the short form. The records' own statements follow them, word for word.

**Issue #69, which the owner does not release with.** Its case is fixed: where `/dev/null` cannot be opened and a standard descriptor is closed, the command gives a status and does not abort. The fix is ADR-0012's W4, merged as `b828fbe` in pull request #105 and verified on `main` (issue #69, comment 7920584141, CI job 156922314048). On the official executable above, the tests that hold it pass: both of `start_namespace.rs`, both of `start_limit.rs`, and all of `start_mutation_cases.rs`. The issue is open for what the fix does not reach: question 2, and the second line of this table.

| Limitation, for a user of the official command | Record | State |
| --- | --- | --- |
| Under a limit on file size (`ulimit -f`), the command ignores SIGXFSZ, one that another process sends included, and a write past the limit fails. `build`, `--help` and `-h` give 2 when the executable or the usage cannot be written, and the output path names what it named before. When only standard error is limited, the status is the usual one and what does not fit is lost. A temporary file `.vertex-….tmp` can remain if its removal fails or a signal ends `build` | ADR-0011, X3 and X4; statement below | decided; its tests pass on the official executable. A SIGXFSZ sent before the command has begun to ignore it was argued and not run |
| Where `/dev/null` cannot be opened, the command still ends with 134: with a standard descriptor unusable, under a policy that refuses `fcntl`; with one closed, under a policy that makes `poll` fail with `EINVAL` or `ENOMEM`, or at a limit of 1 or 2 open files. With one unusable, it ends with 159 under a policy that kills `epoll_create1`, `fcntl` or an `open` with `O_CLOEXEC` | ADR-0012, "What remains"; issues #69, #79 | **open**: question 2. With standard error alone unusable, the ends under a policy depart from C13. With descriptor 0 or 1 unusable, the text does not decide (ADR-0011's open question). The ends at a limit are in the table of ADR-0016's rows |
| Where `/dev/null` is the null device, a source path that names a descriptor closed at the start, such as `/dev/stdin`, is read as an empty source, status 1, and an output path that is a link to one is refused, status 2. Where `/dev/null` names another file, the command reads and writes that file in the same way. Where `/dev/null` cannot be opened, such a path gives 2, and so does `--help` with standard output closed. Where nothing can be put on the descriptor, the command does nothing, gives 2, and writes one line if it can | ADR-0012, W2; statement below | decided: section 6.3 allows it |
| Where a path names a closed descriptor and `/dev/null` is a FIFO, the command waits. At its start it opens and closes the FIFO once more than the command did before the fix, which ended a reader early in 1 of 340 runs. An open of `/dev/null` on a file system that another process serves may wait too; not run | ADR-0012, "What is not fixed" and "Not established"; ADR-0017, "Judgements" | **open**: what a compiler does with a source that blocks is a silence of section 6 |
| A policy that refuses `poll` with an error other than `EINVAL`, `ENOMEM` or `EAGAIN` ends every start with 134 | ADR-0012, "What remains"; issue #95 | **open**: question 3 |
| Where the start can put nothing on a descriptor, its one line is written in eight pieces, which another writer can come between, and a failing write can cut | ADR-0012, "What remains"; issue #96 | **open**, not run: question 4 |
| Where another process has asked the system to signal the command when what it writes to changes (`O_ASYNC` with `F_SETOWN`, for example on the other end of a pipe), the command's own write to standard error can end it. SIGIO, SIGUSR1 and SIGKILL did so in place of status 1 | ADR-0014, "Beyond the question", line 454 | **open**: question 6 |
| Any other signal that ends the command, or a program that does not trap, leaves none of the specified statuses. A command that writes from a background job to a terminal with `stty tostop` set stops until it is brought to the foreground | ADR-0014, "Beyond the question", lines 455 and 456 | **open**: section 5.2 says so of a trap; sections 5.3 and 6.3 do not speak of it. That C13 covers the stop is that record's reading, not a decision |
| A program that traps exits with 70 and writes its message as far as it can: under a limit on file size, only the part before the limit. It waits as long as its write waits. A signal it does not block, or a policy on its system calls, can still end it another way | ADR-0014, Y1; statement below | decided: section 5.2 |
| Where core dumps are allowed, a signal that ends a trap can leave a core file | ADR-0014, "Beyond the question", line 457 | **open**: the text does not say whether it may. No core file was looked for |
| Where the command runs out of open files, its status can depend on whether standard error was usable, and is never 0 or 1 for work not finished. It gives 2 with a message where it can write one, and ends with 134 where the limit leaves its runtime no descriptor | ADR-0016, V1; statement below | decided, but for the rows named below |
| **Issue #78**: in secure-execution mode, without `/dev/null` and with a standard descriptor closed, the command ended with 139 | ADR-0015, option A; ADR-0017 | **fixed in the official command and verified** (issue #78, comment 7997157511; closed). A plain `cargo build` still has the defect, and nothing in that file says so |
| In that mode, with an ordinary file at `/dev/null` and a descriptor closed, the command can read that file as its source, `build` can replace a link that leads to the descriptor, and `build -o /dev/stdin` can replace the link `/dev/stdin` itself, with status 0 | ADR-0017, "What the owner is told", point 5 | recorded; ADR-0017 lists it among what the owner was told |
| In that mode, a symbolic link at `/dev/null` is not followed, and a path that names the closed descriptor gives 2 | ADR-0015, "Where the specification does not decide"; ADR-0017, point 5 | **open**: section 6.3's "the file that the name `/dev/null` leads to" can be read as the file the link names |
| In that mode, a policy that kills a call the entry point adds (`fcntl(F_SETFL)`, an open with `O_NONBLOCK`, `epoll_create1`) ends the command with 159 | ADR-0017, point 6; issue #98 | **open**: question 1 |
| What the compiler may do where the operating system answers falsely about a standard descriptor. This command then gives 2, perhaps with a line that names the wrong descriptor, or with none | ADR-0017, "Where the specification does not decide"; issue #120 | **open**: question 5. No fixture assumes an answer |
| The C library is fixed in the file, so its security fixes reach a user only by a new release. `dlopen` is in the file; that nothing reaches it was not shown | ADR-0015, V5 and condition 5 | a known cost of option A. The rule for it is **the owner's to make**, as part of the release decision: question 7 |
| A library named by `LD_PRELOAD` or `LD_AUDIT` is not loaded | ADR-0015, V5 and "Where the specification does not decide" | a known cost of option A; whether a compiler must allow one, the text does not say |
| Only the policies named in this handoff were measured. One that kills or refuses another call the command makes can end it in another way | ADR-0012, "Not established" | not measured |

**The language's own limits that are decided:**
- Linux is the only target of this version (section 6.2, line 332). That the output is x86-64 and ELF rests on `docs/architecture/compiler.md` and on ADR-0001, which is still Proposed (above).
- Blocks and expressions are at most 128 deep (ADR-0008). A chain of 128 binary operators of one precedence level is too deep.
- A source file has at most 16 MiB (ADR-0009). To compile one at the limit can take 6 to 9 GiB of memory.
- What a program does when it exhausts its stack is not defined (section 5.4).
- A trap's message names no place in the source (section 5.2).
- The promise that the output path names the old file or the complete new one does not cover a system crash or a power failure, nor another process that changes the directory between the compiler's look and its rename (section 6.1).
- The memory, time, threads, processes and open files the compiler needs are not specified, but for this: work it cannot finish for want of them never ends with 0 or 1 (section 6.3, C12). Out of memory, this command aborts.

**What the specification leaves open, and a user of v0.1 can meet:**
- `--help` and `-h` when memory, time, threads or processes run out: whether C2 or C12 governs. It is decided for open files only (ADR-0016, "What V1 does not decide", line 497).
- Whether the statuses of section 6.3 reach a compiler that a signal ends, where neither C12 nor C13 decides it (ADR-0011's open question; ADR-0012, "What is not fixed").
- With what access `/dev/null` is put on a descriptor (ADR-0015, "Where the specification does not decide").
- Whether the `(` of an empty argument list opens a level of nesting ("Known limitations", 1).
- The spelling of the type names, before any release that promises compatibility (question 11).
- The rows above whose state is **open**.

Whether an end before any of the compiler's own code is the compiler's is open too (ADR-0012, W2). It was the question of the loader's 127 and of issue #78's 139. No start of the official command that was measured ends so.

**Issue #98: a system-call policy ends the command where the command before the fixes of #69 and #78 ran.** Measured with `strace` on the official executable, every combination of descriptors 0 to 2 open or closed, `--help` and `check`: 96 starts, all as the records say, the expected statuses written first. Rows with a descriptor open only as a path, a `close` refused at a limit, and the last line are the records' own. Three letters say for descriptors 0, 1 and 2: `u` usable, `c` closed, `p` open only as a path.

| The policy | What happens | Departure from the specification | State |
| --- | --- | --- | --- |
| kills or refuses the `close` that the start adds | 159 if killed, with any descriptor closed; if refused, 2, 1 or 134, at a limit on open files | from C13 in 38 of the 128 rows measured where standard error is unusable; the other 90 conform since ADR-0016 | v0.1 carries it by the owner's decision of 2026-12-11 |
| refuses the second open of `/dev/null` | 134 with any descriptor unusable | from C13 in `uuc` and `uup`, whose pair `uuu` gives 0. In `cuc` its pair `cuu` gives 134 too, so C13 adds nothing, and whether it departs at all is ADR-0011's open question | recorded, not carried: question 1 |
| kills the second `dup` | 137 with two or three unusable; with all three the command before the fix ends so too | from C13 in 16 rows, two unusable and standard error one of them | recorded, not carried: question 1 |
| refuses the second `poll` | 134 on every start, `uuu` included | from section 6.3 in `uuu`; from C13 in `uuc` and `uup`, read as issue #95's; `cuc` as above | recorded, not carried: question 1 |
| kills a call of the entry, in secure-execution mode | 159 (the table above) | not said by any record to be one or not | **open**, not waived: question 1 |

**ADR-0016's rows** (its "How V1 reads every row"), a limit on open files with standard error usable or not:

| Rows | Decided or not |
| --- | --- |
| 1, 2, 4, 5, 7, 8 and 11 | decided: they conform |
| 3 and 6 | decided for C13, which does not compare them. Whether the loader's 127 is the compiler's status is issue #94's, **undecided**; the official command has no loader and gives 2 or 134 there |
| 9 and 10 | no limit on open files: V1 changes nothing. They are issue #98's first and second case |
| 12, with `/dev` in place | decided: it meets C12 |
| 12, without `/dev/null` | **undecided**: question 2 (a). The end has two causes there, the limit and the missing file |
| The rows in which the official command gives 134 for the loader's 127, which row 12 does not list | decided: the limit is the only cause, without `/dev/null` as with it, and they meet C12 (ADR-0015, V5) |
| The abort at a full system table | decided that it conforms; whether it still counts under W3 is **undecided**: question 2 (b) |

**Which starts give 134 at those limits.** In the official command it takes one closed descriptor: at a limit of 1, descriptor 1 or 2 closed, alone or with others; at a limit of 2, descriptor 2 closed. All eight combinations were run at limits 1 to 4 (`20-limits-official.log`), and the coordinator measured limits 1 to 3 again with the same result. ADR-0016's statement said "two or three standard descriptors", which is so of an ordinary build, until its correction of 2026-12-23.

### The records' statements, word for word
Each is under "The limitation for a user of v0.1" in its record, in the variant that was accepted.

**ADR-0011**, "If X3 and X4 are accepted and X4 is implemented":

> Under a limit on file size (`ulimit -f`, `RLIMIT_FSIZE`), the `vertex` command of v0.1 ignores the signal SIGXFSZ, so a write past the limit fails and is reported as any other failed write. `build` and `vertex --help` or `-h` exit with status 2 when the executable or the usage cannot be written within the limit. The output path names what it named before, the temporary file of `build` is removed, and a usage cut off by the limit leaves in the file the bytes that fitted. When only standard error is limited, the command exits with its usual status and what does not fit is lost. A SIGXFSZ sent to the command by another process is ignored as well. As after any failure (O2), a temporary file named `.vertex-<process>-<16 hexadecimal digits>.tmp` can remain in the output's directory if its removal fails, or if a signal ends `build` at any time while the file exists.

**ADR-0012**, "The command once W4 is implemented and verified". Its list "What remains" is in the tables above. The record says that the statement "is not complete" for the cases of issue #98 that are recorded and not carried, until each is fixed or decided by the owner.

> If descriptor 0, 1 or 2 is closed when the `vertex` command starts, or is open only as a path (`O_PATH`), and `/dev/null` can be opened for each such descriptor, the command does what it did before this fix in the configurations measured, with no system-call policy or library that replaces `close` and under the policies W4 lists, and can do otherwise where one acts on a `close` the fix's start makes, or on the count of a call the start repeats, an open of `/dev/null`, a `dup` or a `poll` (below): the Rust runtime opens `/dev/null` on a closed descriptor, unless a file is already open there, and leaves a descriptor open only as a path as it is, so that a path that names it names the file it was opened on. Where `/dev/null` is the null device, a source path that names a closed descriptor, such as `/dev/stdin`, `/dev/fd/0` or `/proc/self/fd/0`, or a link to one, is read as an empty source, so `check` and `build` exit with status 1 and the diagnostic `missing-main` at 1:1; an output path that is a link to it names `/dev/null`, a device, so `build` exits with status 2 and keeps the link; `vertex --help` or `-h` with standard output closed exits with status 0 (C2 allows 0 or 2). Where `/dev/null` names another file, the command reads and writes that file in the same way. Under a policy that refuses the second `poll(2)` with `EPERM`, the command does otherwise on every start, with all three descriptors usable too, and not only where one is closed or open only as a path: it is ended by SIGABRT where before this fix it ran (below).
>
> Where it cannot, as in an environment without `/dev/null`, or under a limit of three open files with standard input closed and standard output open only as a path, the command puts on each such descriptor, before the runtime looks, a placeholder of its own that can be neither read nor written: a source path that names it gives status 2 ("Permission denied"), an output path that is a link to it gives status 2 and is kept ("it is not a regular file"), and `--help` with standard output so gives status 2 ("Invalid argument"). Where the system refuses the placeholder too, the command reads nothing, creates nothing and exits with status 2 after one line on standard error, "vertex: cannot start: …"; what it cannot write of that line is lost. With standard error closed, the status of a command line is what it would otherwise be (C13), except in that last case, where it is 2, and where running out of open files, at the limit on them or because the system's table of open files is full, keeps the command from finishing its work with standard error closed, with it usable, or both: there the two need not agree, and the specification leaves the status of a run so stopped open but for 0 and 1 (V1), as at a limit of three open files, where with standard error usable the loader ends the process with 127 (issue #94); for a path that names standard error, it is the status for what that path names. The specification allows all this (W2). The command does not do this, and is ended by SIGABRT as before, where a policy refuses `fcntl` or makes `poll` fail, or the limit on open files is 1 or 2; those cases follow.
>
> In secure-execution mode, which by the manual pages a set-user-ID or set-group-ID program, a program file that confers capabilities on a process whose user ID is not root, real and effective user or group IDs that differ, or a Linux Security Module can bring about, among other reasons, the official command, linked statically with an entry point of its own (ADR-0015, option A; ADR-0017), first puts `/dev/null` on each of the three that is closed, for writing only on 0 and for reading only on 1 and 2, without waiting for a FIFO there and without following a symbolic link; where it cannot, the placeholder above; and where it cannot put that either, it exits with status 2 after the same kind of line. Given the null device, `check /dev/stdin` with standard input closed reports `missing-main` with status 1, and `--help` with standard output closed exits with status 2; given the placeholder, both exit with status 2. Where `/dev/null` names an ordinary file, the command can read it as its source, or replace a link that leads to the descriptor (ADR-0017, point 5 of "What the owner is told"). All this was run with a file capability only. A command linked dynamically, as a plain `cargo build` gives it, has no such entry: there the C library puts `/dev/full` on a closed 0 and `/dev/null` on a closed 1 or 2 itself first, so that `check /dev/stdin` reports `source-too-large`, and the command is ended where it cannot (issue #78). A file that the C library's loader puts on the descriptor when `LD_DEBUG_OUTPUT` tells it to, or that code the environment adds to the process puts there, such as a library named by `LD_PRELOAD`, is left, and a path that names the descriptor names it. The official command has no loader and loads no preloaded library, so what this statement says of either is of a command linked dynamically. The specification allows these too (W2).

**ADR-0014**, "If Y1 is accepted and implemented":

> A program built by `vertex` v0.1 that traps exits with status 70 and writes its message to standard error as far as it can. Under a limit on file size (`ulimit -f`, `RLIMIT_FSIZE`) with standard error a regular file, the status is still 70; at most the part of the message before the limit is written, and none of it when the write would start at or past the limit. A trap waits as long as its write to standard error waits: on a full pipe whose reader has stalled, and, written from a background job to its terminal with `stty tostop` set, stopped until the job is brought to the foreground. The status is not guaranteed when a signal ends the program that was not blocked when it came, the trap blocking only SIGPIPE and SIGXFSZ and those only from its first system call on: for example one that another process, the terminal or the kernel sends (an interrupt typed at the terminal, the out-of-memory killer, SIGXCPU at a limit on processor time, a timer set before the program started), or one that its write raises because a process asked the system to signal the program when what it writes to changes (`O_ASYNC` with `F_SETOWN`, for example on the other end of a pipe). Nor is it guaranteed when a filter on system calls keeps one of the trap's calls from being executed, or ends or signals the process at one of them.

**ADR-0016**, for V1 accepted, as corrected on 2026-12-23:

> Where `vertex` runs out of open files, at its limit on them (`ulimit -n`, `RLIMIT_NOFILE`) or because the system's table of open files is full (`ENFILE`), its status can depend on whether standard error was usable when it started, since a descriptor that is closed, or open only as a path, leaves room for another number of open files. Where running out of open files keeps it from finishing its work, `--help` and `-h` included, the specification leaves its status open, except that it is never 0 or 1. This command gives 2 with a message where it can write one, and is ended by SIGABRT where the limit leaves its runtime no descriptor: in some starts at limits of 1 and 2 with one or more standard descriptors closed, and under a filter that refuses a `close` (issue #98). What it does at a full system table was not measured.

## Specification and ADR references
- `docs/specification/language-v0.1.md` and `grammar.ebnf`, whole; `tests/conformance/README.md`.
- ADR-0002 to ADR-0006 (of ADR-0005 also "Validation", with two further runs of each trapping fixture), ADR-0008 and ADR-0009, and of ADR-0010 the follow-up, C1 to C3, C7, C9, C14 and C15.
- For the evidence: the limitation statements and open questions of ADR-0011, ADR-0012 and ADR-0014 to ADR-0017.
- What fixtures may not assume: ADR-0011 "Follow-up", ADR-0012 "Follow-up" 6, ADR-0016 "What V1 does not decide", issue #120. No fixture sets a limit on file size or on open files, closes a standard stream of the command, puts a filter on system calls or starts the command in secure-execution mode, so none assumes an answer. The runner closes standard error only for a built program that traps, which section 5.2 decides. ADR-0010 lets no fixture rely on C6, C17 or C18, and none does.

## Implementation and files changed
Under `tests/conformance/`, this file, and the three files of "The checks and CI". `examples/` is unchanged; one fixture compiles `examples/factorial.vtx`.

| File | What it is |
| --- | --- |
| `FIXTURES.md` | the form of a fixture, how to run them, what holds for all of them, the README's list with the fixtures that cover each item, and what is not here |
| `README.md` | the requirements; two sentences brought up to date, on where the results and the fixtures are |
| `fixtures/` | the 440 conformance fixtures: 347 programs (134 accepted, 213 rejected; 44 of the 347 are generated from a rule in the file) and 93 command lines |
| `two-errors/` | 16 rejected programs with two errors each, a set of its own that is never counted as conformance |
| `run.py`, `runner/` | the runner. Python, standard library only, run with `-I`. It needs Python 3.11 (`hashlib.file_digest`) |
| `runner/official.py` | asks the recipe's `--check` what the executable is, and has no check of its own |
| `test_runner.py`, `stand_in.py` | 106 tests of the runner on stand-ins for `vertex` and for the recipe, and of the fixtures as files |
| `test_official.py` | 4 tests of the runner on real executables with the real recipe |
| `.gitattributes` | keeps git from changing line breaks in `.vtx` files |

The conformance fixtures by directory, each named after its section:

| 2.1 | 2.2 | 2.3 | 2.4 | 3 | 3.1 | 3.2 | 4.1 | 4.2 | 4.3 | 4.4 | 4.5 | 5.1 | 5.2 | 5.3 | 6.1 | 6.2 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 26 | 21 | 42 | 25 | 36 | 18 | 34 | 28 | 34 | 13 | 9 | 2 | 36 | 13 | 8 | 78 | 17 |

### The checks and CI
Commits of their own, `6a34823` and `2a0a500`. Their three paths are in the board's `allowed_paths` for VTX-011.

- `orchestration/checks.sh` and the job `rust` of `.github/workflows/ci.yml` each gain three checks after everything that was there: the runner's tests on stand-ins; the runner's tests on real executables, the official one and the ordinary build; and all fixtures on the file that the recipe has just built. No step of either file is moved, changed or removed (ADR-0011, X3, with pull request #66's amendment). One comment of `checks.sh` is corrected.
- When the recipe fails, `checks.sh` has no file to name, and the last two fail as well.
- `.claude/skills/vertex-checks/SKILL.md` gains rows for these three, and for the three that VTX-035 added to `checks.sh` and its table did not have.
- They take about 10 s of `checks.sh`; the conformance run is 2 s of it.
- That comment said that "only the last check" sets `VERTEX_COMMAND`. These lines made it untrue, so it names the test of the release build now. The other comment that says "the last check fails too" is still true, and stays.
- **The CI steps have not run**: nothing was pushed. They need Python 3.11 or newer; Ubuntu 24.04 is documented to have 3.12, and here they ran on 3.14 only.

### The order in which it was written
1. `2015c85`: every fixture with its expected result. No runner existed and no `vertex` had been run.
2. `17b40be`: the runner. Its tests were written before it; without it 56 of the first 60 failed, and the other four, which only asked for status 2, were made stricter.
3. The first run on the command. No expected result was changed after it.
4. `fc249da`: one fixture's source, not its expected result (see "Review findings").
5. `042591e`: the two further runs of each trapping fixture. The 11 tests for them were written first, and all 11 failed on the runner of `0fce040`, which passed the three wrong programs below. No fixture changed.
6. `adc6db2`: three fixtures, two for a call without arguments at depth 128 and one for the values after several long calls. Their expected results were worked out by hand and committed before the first run on them, and all three passed on it.
7. `1cffb12`: the two sets. Its 12 tests came before the change, but for one, added when undoing a rule showed that no test had it (a failed set beside one with skips). The other 11 failed on the old runner made to accept the new option and ignore it. The 16 files moved unchanged.
8. `be069ab`: the official executable. The tests came first: 17 of `test_runner.py` and all 4 of `test_official.py` failed on the old runner, which called an ordinary build, a stripped file and a file entered elsewhere PASSED.

The order of 1 and 3 is this agent's report. The commits show that the fixtures came before the runner, not that nothing was run.

### What was read before the expected results were written
- The first 140 lines of `compiler/codegen/elf/end_to_end/conformance.rs` and the first 80 of `tools/cli/tests/usage.rs`, for their form. Some expressions in `5.1-evaluation/signed-arithmetic`, `comparisons` and `3-syntax/binary-operators-are-left-associative` are the ones that file uses, and some usage errors are the ones the other lists. The values were worked out again by hand, as `why` in each shows.
- The "Today" passages of ADR-0010, which say what the command did. The expected results rest on section 6 and on the answers, not on those passages.
- No source of the compiler was read before the first run. After it, parts were read, to plant defects: files of the lexer, the parser, the checker, code generation and the command's output.

The positions of errors were marked by hand in the drafts and counted by a script. For each one, the bytes at that position were printed and read.

### Second computation
GOVERNANCE.md ("Review and merge", line 17) asks for a second computation, written from the specification by an agent that has not read the implementation, or for the reason why there is none. **There is none for the whole set.** What there is:

- **By this author, before a run:** the expected results of 437 of the 440 conformance fixtures, and of the 16 with two errors. They were worked out by hand from the specification and committed in `2015c85` before any `vertex` was run. One of the sources was corrected after the first run, in `fc249da`, with its expected result unchanged. Of the code, the heads of two test files had been read (above).
- **By this author, not blind:** the other three, in `adc6db2`: the two calls without arguments at depth 128, and the values after several long calls. They too were worked out from the specification and committed before the first run on them. But this author had by then read parts of the compiler, the parser's file for calls among them.
- **By another agent, in part:** the Claude specification guardian agent that read `6a34823` reports about 350 of the 440 compared with the specification and no mismatch. It derived 37 without seeing the expected results, those of sections 4 and 5 from the sources first, and the rest with the results in sight. It ran nothing, did not check about 90, and does not say what it had read of the compiler.
- **Of the compiler, in earlier tasks:** VTX-009's 155 programs and VTX-010's comparisons are in their handoffs. They were not run again here.

**Why there is none for the whole set:** no brief of this task asked for one, and none was made. It is not that it cannot be made: an agent that has read neither the compiler nor the `.expect` files could work out all 440 from the sources and the command lines alone. Whether to have that done is the coordinator's. Until then a mistake that this author and the guardian agent share, both Claude agents, would not show.

## Decisions (accepted vs proposed)
All proposed; a reviewer should question the first four.

1. **What the runner says of another executable.** The fixtures run, failures are reported as usual, and if all pass the conformance line and the last line say `NOT CONFORMANCE`, with what the recipe found, and the status is 4. The word PASSED stands beside conformance only for the official executable. A recipe that cannot be run, or answers in any way but its plain yes, is not a yes.
2. **A part of the fixtures is not conformance either.** `--fixtures` or `--two-errors` with another directory gives `NOT CONFORMANCE` on the official executable too.
3. **Sources with two errors are not conformance fixtures.** Section 6.2 says (line 394) "Each negative conformance fixture contains exactly one error", and (line 383) that the first error of the first failing phase is reported. One error cannot test the second sentence. The 16 fixtures with two are in `two-errors/`, run each time and counted apart, and a conformance claim never rests on them. The specification guardian agent's view on `d5a25b6` is that they can join the suite only by an ADR that amends O5; the coordinator asked for no change of the text now. What that costs: a compiler made to miss the mismatch in `true + missing` passes every conformance fixture and fails one of the 16.
4. **The ELF checks and the two equal builds** are the README's and the board's; the language's specification has neither. The numbers (ET_EXEC, a PT_GNU_STACK that is not executable, 4096-byte alignment) are from `docs/architecture/compiler.md`, so another valid form of executable would fail here.
5. **The whole of standard error is compared between `check` and `build`** for a rejected source. Section 6.1 says "the same diagnostics"; ADR-0006's validation says "the same standard error".
6. A line before the first header that is not a header is allowed. A usage or I/O error need not write anything: the specification fixes no such line.
7. The usage of `--help` must have the words `build`, `check` and `-o`, which is all that "shows the two forms" gives when the wording is not normative.
8. A skipped fixture makes the status 3, not 0. A file among the fixtures that is not one stops the run with 2.
9. A trapping fixture is one whose `program` is 70 and whose `program-stderr` is one of section 5.2's two messages: "A trap is identified by the pair of status 70 and the message." It is read from the fixture and never from what the program did.

## Exact test commands and observed results
All through `orchestration/capped`, on Linux 7.0.0-48 x86-64. The logs are in this step's folder, `imp011/`, which the report names.

On the official executable, in a clean clone of `be069ab`:
- `orchestration/release-build.sh` (`10-build-a.out`, `10-build-b.out`, `10-build-a-again.out`): the SHA-256 above, three times.
- `python3 -I tests/conformance/run.py target/x86_64-unknown-linux-gnu/release/vertex` (`11-conformance-official.log`): status 0 in 2.1 s. Its last three lines:
  - `conformance fixtures: PASSED; 440 of 440 fixtures ran, 440 passed, 0 failed, 0 skipped; traps run again: 19 with standard error closed, 19 with a broken pipe; executable: the official one`
  - `two errors, never counted as conformance: PASSED; 16 of 16 fixtures ran, 16 passed, 0 failed, 0 skipped`
  - `result: PASSED; conformance fixtures PASSED, two errors PASSED; on the official executable, sha-256 4011832975287717d0622b8466565e200a72170069cce1f1c83e897e6490c622`
- The same on `target/debug/vertex`, an ordinary build (`13-conformance-ordinary.log`): status 4, 440 of 440 passed, `result: NOT CONFORMANCE; …`, with `it names a program interpreter (PT_INTERP)`, three shared libraries and no `vertex_entry`.
- Factorial and the ELF forms (`15-acceptance.log`); the repeated builds of programs (`16-determinism.log`); the recipe's `--test` (`17-recipe-test.log`); the two ignored tests (`18-ignored-*.log`); issue #98's filters (`19-filters-98.log`); limits 1 to 4 on open files (`20-limits-*.log`).

The runner's own tests:
- `python3 -I tests/conformance/test_runner.py`: `Ran 106 tests of 106 in 6.5 s, in 4 processes`, `OK`. In one process they take 17 s. The parent fails when a test does, when the processes together ran fewer tests than there are, and when there are none; each was tried (`23-side-by-side.log`). The runner fails, each time naming the fixture and the reason, on: a wrong status, an accepted invalid source, a missing diagnostic, a wrong line, column, kind and path, a right header that is not the first, an output or a temporary file left behind, a PT_INTERP, a PT_DYNAMIC, a segment both writable and executable, an executable stack, an entry outside the code, a segment past the end of the file, another architecture, two builds that differ, a signal, a time-out, and an empty directory of fixtures.
- **What the executable is.** `NOT CONFORMANCE` or worse, never passed, for: a file the recipe refuses; a recipe that is missing, may not be run, fails, is ended by a signal after its yes, says yes and ends with 1, ends with 0 and says nothing, answers for another file, or says yes with a fault beside it; and another directory of fixtures. An executable that changes during the run is refused, status 2. Undoing each of fourteen rules makes a test fail (`06-undo-official.log`).
- `python3 -I tests/conformance/test_official.py OFFICIAL ORDINARY`: `Ran 4 tests`, `OK`: the official file passes; an ordinary build, the official file stripped, and the official file entered at the C library's `_start` all pass their fixtures and read `NOT CONFORMANCE`.
- **The two further runs.** The runner fails a program whose trap does not block SIGPIPE (`ended by SIGPIPE`, on the broken pipe only), one that exits with 71 when `write` gives EBADF (on the closed run only), and one that turns to standard output when its message is lost (both). It passes the right one, which blocks both signals as section 5.2 says. The first is noticed also when the runner itself is started with SIGPIPE ignored or blocked.
- **The two sets.** A stand-in that reports the last error and not the first passes every conformance fixture and fails the run through the other set, and the last line says which set failed. The reverse, an empty set, a skipped fixture in either, and five kinds of misplaced file are tested too. Undoing each of eight rules makes a test fail.
- **Is the state the one named?** With the runner started with SIGPIPE ignored, `strace` of `5.2-traps/division-by-zero` shows SIGPIPE at `SIG_DFL` and an empty mask before each `execve`, `write` giving 31, `EBADF` and `EPIPE` in the three runs, and `exit_group(70)` after each. Taking out the reset of the mask, `restore_signals`, the closing of descriptor 2, the closing of the reading end, the look at the message, or the closed run makes a test fail each time.

The fixtures themselves, on ordinary builds before this step:
- The first run on the command, at `17b40be`: 453 of 453 passed, the 16 with two errors among them then. No run since has shown a difference.
- **Is any expected result idle?** Copies of the fixtures with one thing in each made wrong: the status or position (453 of 453 failed), the line (251 of 251), the kind (251 of 251), the program's standard error (145 of 145), the path (22 of 22). Those are the numbers of the draft's 453. At `1cffb12` the status or position was spoiled again: 440 of 440 failed, and 16 of 16.
- **Do the fixtures notice a wrong compiler?** 28 defects planted one at a time in a scratch copy, at `1cffb12`: the conformance fixtures notice 26, among them a call without arguments that opens a level. One more is noticed by `two-errors/` alone (decision 3). The survivor is under "Known limitations", 2. Before that, at `042591e`, five in the trap: a trap that blocks no signal, or SIGXFSZ alone, that exits with 1 when its message is lost, or that writes it to standard output then. Each of these four fails all 19 trapping fixtures, on a further run and not on the ordinary one. The fifth, a trap that blocks SIGPIPE alone, is not noticed: it shows only under a limit on file size, and VTX-028's tests have it.

## Skipped tests and why
Nothing was skipped by the runner. As root, two fixtures are skipped, since root may read and write what they lock. Not covered by a fixture:

- **Status 3**: no source may cause it.
- **Closed streams and broken pipes of the command, limits, and secure-execution mode**: the command's own tests have them, and ran on the official executable (`--test`, above). The built program's standard error is covered, as ADR-0005 asks.
- **ADR-0009's "Validation"**, a sparse file far beyond the limit and a build of the densest line at the limit: the command's own tests, both run on the official executable.
- **Encoder unit fixtures** (README): the compiler's own tests against known instruction bytes, in `compiler/codegen/x86_64/`, which `cargo test --workspace` runs.

## Correctness/security review notes
- The runner runs the executable it is given and every program that builds. It limits the time of each process (60 s) and what it reads from it (64 MiB), and not its memory: run it through `orchestration/capped`.
- Each fixture has a fresh directory, a fixed environment and `/dev/null` as standard input. One fixture has a symbolic link to `/dev/null`, inside that directory, as an output path; no fixture names a device itself. The recipe's check runs with the same fixed environment, so a `readelf` earlier in the caller's `PATH` is not used.
- The hash is taken before the recipe's check and the first fixture and after the last, and a difference stops the run with status 2. An executable that is changed and changed back in between is not noticed.
- `--check` reads the file and starts nothing. It does not say from which revision the file was built, and passes a file whose entry has the right name and does nothing (VTX-035's handoff). The recipe's `--test` is what catches that. The runner does not know whether a fixture was changed or taken away. So a report names the revision, the recipe's output and both runs.

## Known limitations and outstanding questions
Those of v0.1 are in the evidence. Of the fixtures, what the specification does not decide, or says in two ways:

1. **A call without arguments at depth 128: an open reading, not a defect** (section 3.2).
   - **The fixtures** that accept one are `3.2-nesting/call-without-arguments-at-the-limit` and `3.2-nesting/call-statement-without-arguments-at-the-limit`. The command accepts both.
   - **For them:** line 130 is the sentence that makes a file an error, and it asks for "a block or an expression" deeper than 128. `f()` has neither inside it. Lines 131 and 132 say only where an error is reported. This author reads it so, and so did the guardian agents of `d5a25b6` and of `6a34823`.
   - **Against them:** line 131 names the `(` "of an argument list" among the tokens that open a level, without an exception for an empty one, and line 120 lets a program nest to 128 at most. Read so, `f()` at depth 128 opens level 129. No accepted record chooses, and ADR-0008's N1 to N4 have the same two sentences.
   - **Also open, by the same words:** where the error is reported when something too deep follows such a call. No fixture asserts it.
   - **Do the two belong among the conformance fixtures? Not as the text stands, in this author's view.** The rule of this set is that nothing is asserted where the specification does not decide, and these would call a compiler wrong that takes line 131 at its word.
   - **Recommended:** settle the text by an ADR of the first row, with the four words the guardian agent of `d5a25b6` proposed, "that has an argument", after "argument list" in line 131. The two then stay as they are, and the position is settled as well. Until then, run them and count them apart, as `two-errors/` is. They are still among the 440: moving them is the coordinator's to say.
2. **A call that gives back no stack** (sections 5.1 and 5.4). The planted defect that survived leaves the stack arguments of a call on the stack until the caller returns. Only a long loop of such calls would show it, by exhausting the stack, and "no conformance test depends on it" (line 282). So no fixture has one. `5.1-evaluation/long-calls-in-a-row` asserts the values after five such calls, and does not notice this defect. Two of the compiler's own tests aim at it, and are not conformance evidence: `compiler/codegen/x86_64/golden.rs`, line 366, pins the `add rsp, 16` after a call with one stack argument and its padding, and `compiler/codegen/elf/end_to_end/conformance.rs`, line 393, runs four million calls with a stack argument in one activation. They were read, and not run on this defect.
3. **One error in each negative fixture**: decision 3.
4. **Which execute bits an output has** (section 6.1; ADR-0010, C15): the runner asks for the owner's.

## Review findings and resolution
No reviewer agent has read this. A specification guardian agent (a Claude agent, same vendor) answered the draft's three questions on `d5a25b6`: decision 3, and "Known limitations" 1 and 2 have its answers.

A specification guardian agent read the evidence at `6a34823` and reported OWNER DECISION NEEDED, for the release only, with eight corrections. Each was checked against its record and is made:
- issues #95 and #96, and the ends under a policy, are asked (questions 2 to 4);
- ADR-0011's statement is whole, and ADR-0012's words on another file at `/dev/null` are its own;
- the C library's rule is the owner's (question 7);
- the language's limits are divided into decided and open;
- the end by the command's own write is in the table (question 6);
- "Second computation" says what there is and what there is not.

**A second pass over the records**, from ADR-0011, 0012 and 0014 to 0017 to the tables, found more that no row said: the wait on a FIFO; a signal and a program that does not trap, the stop under `tostop`, and core files; a symbolic link at `/dev/null` and the link `/dev/stdin` itself in secure-execution mode; that the text does not say whether a preloaded library must be allowed; and the rows that ADR-0015 decides and row 12 of ADR-0016 does not list. It also found two mistakes of this file. It gave about 6 GiB as the memory that a source at the limit needs. That is the source that makes the most code; ADR-0009 says 6 to 9 GiB, since another needs more. And it said that a descriptor open only as a path is enough for the 134 at a limit of 1 or 2 open files, where ADR-0012 asks for a closed one.

Found by the author before that:

- `2.2-white-space-and-comments/escape-character` had three errors, not one. Its source was corrected in `fc249da`; its expected position and kind were right and are unchanged. It was found by counting the headers of today's command: every rejected source outside `two-errors/` now gives one.
- The runner ended with a traceback when the system refused to start a built program. Two of its own tests found it before it was committed.
- The first draft left out ADR-0005's two further runs, as its brief said, and reported it. The coordinator corrected the brief, and the runs are in.
- Until `be069ab`, a run on a part of the fixtures would have read as passed. Decision 2 closes it.

## Next ready tasks and blockers
1. The owner's answers to the questions of "What must reach the owner before v0.1 is released".
2. VTX-036, the release. Its file is run here if its SHA-256 is another.
3. The ADR on line 131 of the specification ("Known limitations", 1), or the coordinator's word to count the two fixtures apart.
4. Whether to propose the ADR that amends O5, so that `two-errors/` can join the suite. It does not block v0.1's conformance.
5. ADR-0001's acceptance for v0.1, which the owner has answered and no change has made.

## Owner approval if applicable
None is given or claimed here. The release gate is the owner's.
