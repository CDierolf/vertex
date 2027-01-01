# Engineering handoff

Task ID: VTX-011
Primary: Claude (a Claude agent, for the coordinator)
Reviewer: a Claude reviewer agent (same vendor) approved f4b0370, with five suggestions that are taken here. On ca680eb it requested changes, for the one finding that a Claude specification guardian agent (same vendor) had made too. That finding and three smaller ones were corrected in 15cde5c. On that head the guardian agent asked for one more correction before the merge. On 2db5d02, which has it, the guardian agent found the change routine and the reviewer agent approved with suggestions, and ChatGPT, the other vendor, requested changes in its formal review: R125-GPT-1, corrected in f329355. On f329355, the head that merged, the reviewer agent approved with four suggestions (R125-16 to R125-19), and ChatGPT approved in review 6578544541
Branch: feat/VTX-011-conformance
Base SHA: b1644a4, with `origin/main` merged in at fdd121e, ab179fa, cc4eae2, d5ff0db, 50e46b9 and 3c9bfb5, which the board names as the base
Head SHA: the branch's head, which the report to the coordinator names
Status: done. Merged as `85c8c00f2bc9cadadeb9855c9add774f9e463a58`, pull request #125. The board has the review record. What follows describes the task as it stood at its review, but for the lines that the change that sets it to done touches: this one, the reviewers, question 7 of the questions to the owner, the sentence before the evidence record's table and "Missing" after it, the reviewers' last findings and the next tasks. VTX-037 changed four more since: this one again, decision 12, and "Known limitations" 4 and 7.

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
**In one sentence:** the official `vertex` command, built by the one recipe from this branch, passed all 440 conformance fixtures, and v0.1 would ship with the limitations and departures listed below, of which some still need the owner's word.

Claude agents made this evidence, and the reviews of it by Claude agents are same-vendor agent reviews. Before its pull request merges, it also needs a formal review of the exact head by ChatGPT, the vendor that did not write it, or by the owner (GOVERNANCE.md, "Review and merge"). No review of it is called independent.

### Which executable
| | |
| --- | --- |
| SHA-256 | `4011832975287717d0622b8466565e200a72170069cce1f1c83e897e6490c622`, 1,893,816 bytes |
| Built by | `orchestration/release-build.sh`, in a clean clone of `be069ab` |
| Toolchain | rustc and Cargo 1.100.1; GCC 15.2.0; LLD 23.1.5 |
| C library, linked into it | glibc 2.43 (Ubuntu 2.43-2ubuntu2.8), `libc.a` SHA-256 `bd001ad97ed0c0794e360a40bc080e261ae04ba8a2ffcbce7af30481e56476ea` |
| Where it was built and run | one machine, Linux 7.0.0-48, x86-64, as an ordinary user |

It is byte for byte the file on which VTX-035 made its measurements, and on which issue #78's fix was verified. The commits after `be069ab` change documents, checks, the runner and its tests, not the command: built again from this branch with `main` at 50e46b9 in it, the file is the same (`81-release-build.log`), and so it was for the reviewer agent, in another directory. It is the same again at `5498c53`, with `main` at 3c9bfb5 in it, though this machine's glibc is a newer package since: 2.43-2ubuntu2.9, whose `libc.a` has the SHA-256 `e40497ee886d5e52b0cc95c460563dd69ee869abe6148917847bda79320de271` (`r125-gpt-1/08-release-build.log`). CI builds its own with another C library, Ubuntu 24.04's glibc 2.39, so its file is another one: `644ec33f08150778052729dd00963805a8929cc85caf74eef29c957e8ff841a8`, 1,836,152 bytes, on f4b0370 with cc4eae2 and on ca680eb and 15cde5c with 50e46b9. All fixtures pass on that one too ("The checks and CI").

**This is not yet the file a user would download.** VTX-036 makes the release. If that file has another SHA-256, the run below has to be made on it.

### What ran on it, and what passed
| What | Result |
| --- | --- |
| Conformance fixtures, all of them | 440 ran, 440 passed, 0 failed, 0 skipped. No difference from the specification was found |
| The 19 programs that trap, run again with standard error closed, and with a pipe nobody reads | 19 and 19, all with status 70 |
| Fixtures with two errors, a set of its own that is never counted as conformance | 16 ran, 16 passed |
| `examples/factorial.vtx` | builds, and the program exits with 120 |
| The command's own tests, `orchestration/release-build.sh --test` | 375 passed, 0 failed, 2 ignored; the two need much memory and passed when run by name: a build of the densest source at the size limit, in 7 seconds, and the most errors a source can have |
| ELF form of factorial's program | a 64-bit x86-64 executable, linked statically: no interpreter, no dynamic section, one segment that is readable and executable and not writable, a stack that is not executable, entered inside that segment. `objdump` decodes all of its code. The runner checks the same for every program it builds |
| ELF form of the command | static, position-independent, no interpreter, no shared library, no segment that is both writable and executable, entered at `vertex_entry` |

**Deterministic rebuild, and what is not claimed:**
- **Programs.** The specification does not ask for it; the board does. All 134 accepted programs of the fixtures were built twice by the official executable, from different directories and with other names for the source and the output, and once by an ordinary debug build of the same sources: 134 of 134 the same bytes each time.
- **The command.** Two clean clones of `be069ab`, in directories of different depth and length, and a second build in the first of them: the same bytes all three times.
- **Not claimed:** that another machine, user, toolchain, linker or C library gives the same file. The project promises nobody a reproducible build of the command, and none of these was tried but CI's C library, which gives another file.

### What was not run
- This file on any other machine, kernel or processor. CI runs the fixtures on a hosted machine, on the file it builds there.
- A start by a set-user-ID or set-group-ID file, by the real root, or under a security module. The secure-execution tests use a file capability in a user namespace.
- An operating system whose table of open files is really full. What is said of it rests on errors that were injected.
- A file system other than `tmpfs`, for the fixtures' own files. The records' measurements were made on `tmpfs` too.
- Status 3, an internal error of the compiler: no source may cause it.
- What a program does when it exhausts its stack: the specification says that no conformance test depends on it (section 5.4).
- The fixtures against planted defects of the compiler were run before the merge of ab179fa, on ordinary builds ("Exact test commands"). They test the fixtures and not the executable.
- A computation of the fixtures' expected results by another vendor or by a person. The two there are, are by Claude agents ("Second computation").

### What must reach the owner before v0.1 is released
Nothing here is answered, and none of it is waived. "Ship it" means that the owner accepts releasing with it; where it departs from the specification, as a known departure. A policy is a filter on system calls, as a sandbox sets one. Each question, and each letter of questions 1 and 2, is asked alone, and the owner's answer is recorded word for word: a yes to the whole list, or an answer that somebody passes on, is no approval (GOVERNANCE.md, "The owner's approval").

**What the command does.** Each is in the tables below.

1. **Issue #98: a policy can end this command where the command before the fixes of issues #69 and #78 ran.** The owner's answer of 2026-12-21 was to have the whole list "At the release gate". Its first case, a policy on `close`, is carried by the owner's decision of 2026-12-11. Four are not. *For each of these: ship it, or fix it first?*
   - (a) 134 where a policy refuses the second open of `/dev/null`, with any descriptor unusable;
   - (b) 137 where a policy kills the second `dup`, with two or three descriptors unusable;
   - (c) 134 on every start where a policy refuses the second `poll`;
   - (d) 159 where a policy kills a call of the entry point, in secure-execution mode.
2. **Issues #69 and #79: the ends that the fix does not reach.** The owner does not release with the defect of issue #69 (ADR-0012, W3). *For each of these: does it count under that decision and block the release, or ship it?*
   - (a) 134 at a limit of 1 or 2 open files, where there is no `/dev/null` and a descriptor below the limit is closed: 0, or at a limit of 2 also 1 (ADR-0016's row 12 in `absent`). No text decides whether that conforms;
   - (b) 134 where the system's table of open files is full (the `ENFILE` form, ADR-0016);
   - (c) 134 where `/dev/null` cannot be opened and a policy refuses `fcntl`, or makes `poll` fail with `EINVAL` or `ENOMEM`;
   - (d) 159 where `/dev/null` cannot be opened and a policy kills `epoll_create1`, `fcntl` or an `open` with `O_CLOEXEC`;
   - (e) 134 at a limit of 0 open files, in an ordinary start, with any one of 0, 1 and 2 closed. It conforms: the limit alone refuses the open there, whether `/dev/null` exists or not, as at the other limits where the limit is the only cause (C12 and V1). It is asked because what the owner accepted was "the abort at limits 1-2" (ADR-0016), and 0 was not named then. ADR-0012 and ADR-0016 name it since 2026-12-23.
3. **Issue #95: a policy that refuses `poll` with an error such as `EPERM` ends every start with 134**, with nothing closed too. *Ship it, or fix it first?*
4. **Issue #96: the one line that says why the command cannot start is written in eight pieces**, and another writer can come between them. *Ship it, or fix it first?*
5. **Issue #120: the specification does not say what a compiler may do where the operating system answers falsely about a standard descriptor.** One such answer was measured: an open descriptor that `fcntl` reports closed (`EBADF`). The other case of ADR-0017, a closed descriptor that stays hidden, was measured as a refusal (`EPERM`; its step table, line 332), which is no false answer and resembles question 3. *Release with it open, or not?* Only that is the owner's to answer. The text itself needs the approval of both vendors, and a report to the owner, who may overrule it (GOVERNANCE.md, "Delegated engineering authority").

**Which of them depart from the specification, and from which sentence.** C13 is section 6.3's "The status does not depend on whether standard error can be written."

| Question | Departs from |
| --- | --- |
| 1 (a) and (b) | C13, in the rows that #98's table below names |
| 1 (c) | section 6.3's table of statuses, which gives another status for the same command line, with all three descriptors usable; C13 with standard error alone unusable |
| 2 (c) and (d) | C13, with standard error alone unusable. With 0 or 1 unusable the text does not decide |
| 3 | as 1 (c): section 6.3's table with all three usable, and C13 with standard error alone unusable |
| 1 (d); 2 (a); 5 | the text does not decide, or no record says whether they depart |
| 2 (b) and (e) | nothing: they conform (C12 and V1). What is asked is whether they count under the owner's decision |
| 4 | no record calls it a departure. The text asks for "one line", and no run has shown one cut or mixed |

ADR-0012 says that none of the departures its fix leaves "is a limitation the evidence may carry", but #98's first case ("Follow-up", 6). So the others are listed as departures for the owner to decide, and not carried as limitations.

**Told, and not asked.** That a signal which the command's own write raises can end it was question 6 here. It is issue #122 now, and its row is in the table below. The other rows there whose state is **open**, and that name no question, are told and not asked as well.

ADR-0012 says of the ends that its fix leaves, issues #95 and #96 among them, that "the owner has decided none of those below" (line 947). Issue #94 is among them too, and is not asked: the official command has no loader and does not end so.

**The release itself.** These belong to VTX-036 or to GOVERNANCE.md. They are listed and not argued here.

| | The question | The options | Record |
| --- | --- | --- | --- |
| 7 | The rule for the C library that is fixed in the file | adopt ChatGPT's answer to question 2, or make another rule. In short, the answer: each release names the library's exact version, source and patch digest; its security fixes are watched, and patched files are built, tested, signed and published promptly; a release that is affected waits for the fix, or for the owner's explicit acceptance of the risk. A case is at hand: the C library that the evidence's file was linked with, 2.43-2ubuntu2.8, has had a security update since, 2.43-2ubuntu2.9, whose changelog names three fixes: CVE-2026-146837, CVE-2026-146838 and CVE-2026-148716. The recipe links the newer one and gives the same file, byte for byte (R125-15) | ADR-0015, condition 5 (line 259): "the owner's rule to make, as part of the release decision"; VTX-036 |
| 8 | Licence handling | adopt ChatGPT's answer to the rest of question 5, or another. In short: the release comes with the licence texts and notices, glibc's exact sources and any patches, Vertex's complete source or linkable objects, and instructions to build and link it again with a changed glibc (LGPL 2.1, section 6). It claims no legal clearance | ADR-0015, "The answers" and "Decision authority"; VTX-036 |
| 9 | Signing | adopt ChatGPT's answer to the rest of question 6, or another. In short: a protected GitHub Actions workflow builds the file from reviewed, tagged source. It comes with a SHA-256 manifest, a Sigstore/Cosign keyless signature bundle, a provenance attestation, and published instructions to verify them. Nothing unsigned or untested is published | the same; GOVERNANCE.md, last paragraph |
| 10 | The contribution policy, which "remain[s] to be chosen before a release". `CONTRIBUTING.md` already invites pull requests ("open a PR and attach a handoff"), so (b) is closest to today | (a) reports only for now: no code from outside is taken until the owner says so, and `CONTRIBUTING.md` is changed to say it; (b) pull requests from outside are open, under the repository's MIT licence with nothing to sign, and the owner accepts each one, as GOVERNANCE.md reserves it today; (c) as (b), and each commit carries a sign-off by which its author states the right to give it (a "Developer Certificate of Origin"); (d) as (b), with a contributor licence agreement; (e) no choice now: the sentence is amended, so that a release does not wait for it. On what terms code from outside comes in is a legal matter in (b), (c) and (d) alike | `CONTRIBUTING.md`; GOVERNANCE.md, last paragraph, and "Delegated engineering authority" |
| 11 | Two promises are made already: a later version may raise the limit of 128 on nesting and the limit of 16,777,216 bytes on a source, and does not lower them (ADR-0008, N5; ADR-0009, Z5). Without an answer v0.1 promises no other compatibility: such guarantees "require their own accepted ADR", and there is none. Does the owner want one for v0.1? | no: nothing is to be done; yes: an ADR of its own, and the spelling of `i64` and `Bool` is settled first | `ROADMAP.md`, line 17; specification, section 4.2, line 160 |
| 12 | **Cannot be answered yet.** Three approvals, each asked alone: of the release workflow's pull request, at its full head SHA; of the repository settings it needs, which are an action of their own; and of the release itself, as that exact action | they come with VTX-036, when there is a pull request and a file to name | VTX-036; ADR-0015, "What this record does not decide"; GOVERNANCE.md, "The owner's approval" |
| 13 | Whether the ruleset requires the CI checks, which GOVERNANCE.md says "is open". This does not hold the release: the same sentence ties only the contribution policy and the signing to one | yes: GitHub refuses a merge into `main` until the jobs named in the ruleset have passed (today `Rust (format, lint, test, docs)` and `Task board` are the workflow's); no: it stays a condition that whoever merges has to look up ("Review and merge") | GOVERNANCE.md, last paragraph; the rulesets are the owner's ("Delegated engineering authority") |

**Answered by the owner on 2026-12-17, as the coordinator reports, and not carried out yet.** They bind since RFC-0004 is accepted (pull request #128, merged on 2026-12-31 as `3c9bfb5`):
- A release that calls a target "supported" needs an evidence record for it, and Linux on x86-64 is called "Tier 1 (provisional)" until there are a second build host and the harness's own records (Owner decisions 1 and 2; the clause on those records was answered on 2026-12-18). The evidence on the file above is of one build host. CI is another, and builds another file. RFC-0004 calls the run of this suite the first such record, and lists what one states ("Tiers"). Its content, for the newest run, and what is missing of it, are under "The evidence record of the newest run".

### Every limitation, and every departure, v0.1 would ship with
"134", "137", "139" and "159" are what a shell reports when SIGABRT, SIGKILL, SIGSEGV or SIGSYS ends the command. "Unusable" is a standard descriptor that is closed, or open only as a path. The tables are the short form. The records' own statements follow them, word for word.

**Issue #69, which the owner does not release with.** Its case is fixed: where `/dev/null` cannot be opened and a standard descriptor is closed, the command gives a status and does not abort. The fix is ADR-0012's W4, merged as `b828fbe` in pull request #105 and verified on `main` (issue #69, comment 7920584141, CI job 156922314048). On the official executable above, the tests that hold it pass: both of `start_namespace.rs`, both of `start_limit.rs`, and all of `start_mutation_cases.rs`. The issue is open for what the fix does not reach: question 2, and the second line of this table.

| Limitation, for a user of the official command | Record | State |
| --- | --- | --- |
| Under a limit on file size (`ulimit -f`), the command ignores SIGXFSZ, one that another process sends included, and a write past the limit fails. `build`, `--help` and `-h` give 2 when the executable or the usage cannot be written, and the output path names what it named before. When only standard error is limited, the status is the usual one and what does not fit is lost. A temporary file `.vertex-….tmp` can remain if its removal fails or a signal ends `build` | ADR-0011, X3 and X4; statement below | decided; its tests pass on the official executable. A SIGXFSZ sent before the command has begun to ignore it was argued and not run |
| Where `/dev/null` cannot be opened, the command still ends with 134: with a standard descriptor unusable, under a policy that refuses `fcntl`; with one closed, under a policy that makes `poll` fail with `EINVAL` or `ENOMEM`, at a limit of 1 or 2 open files, or, in an ordinary start, at a limit of 0 (in secure-execution mode the command gives 2 there). With one unusable, it ends with 159 under a policy that kills `epoll_create1`, `fcntl` or an `open` with `O_CLOEXEC` | ADR-0012, "What remains"; issues #69, #79 | **open**: question 2. With standard error alone unusable, the ends under a policy depart from C13. With descriptor 0 or 1 unusable, the text does not decide (ADR-0011's open question). The ends at a limit are in the table of ADR-0016's rows |
| Where `/dev/null` is the null device, a source path that names a descriptor closed at the start, such as `/dev/stdin`, is read as an empty source, status 1, and an output path that is a link to one is refused, status 2. Where `/dev/null` names another file, the command reads and writes that file in the same way. Where `/dev/null` cannot be opened, such a path gives 2, and so does `--help` with standard output closed. Where nothing can be put on the descriptor, the command does nothing, gives 2, and writes one line if it can | ADR-0012, W2; statement below | decided: section 6.3 allows it |
| Where a source path names a closed descriptor and `/dev/null` is a FIFO, the command waits. An output path that is a link to one gives 2 without waiting. At its start it opens and closes the FIFO once more than the command did before the fix, which ended a reader early in 1 of 340 runs. An open of `/dev/null` on a file system that another process serves may wait too; not run | ADR-0012, "What is not fixed" and "Not established"; ADR-0017, "Judgements" | **open**, told and not asked: what a compiler does with a source that blocks is a silence of section 6 |
| A policy that refuses `poll` with an error other than `EINVAL`, `ENOMEM` or `EAGAIN` ends every start with 134 | ADR-0012, "What remains"; issue #95 | **open**: question 3. It departs from section 6.3: from its table of statuses with all three descriptors usable, and from C13 with standard error alone unusable |
| Where the start can put nothing on a descriptor, its one line is written in eight pieces, which another writer can come between, and a failing write can cut | ADR-0012, "What remains"; issue #96 | **open**, not run: question 4 |
| Where another process has asked the system to signal the command when what it writes to changes (`O_ASYNC` with `F_SETOWN`, for example on the other end of a pipe), the command's own write to standard error can end it. SIGIO, SIGUSR1 and SIGKILL did so in place of status 1 | ADR-0014, "Beyond the question", line 454; issue #122 | **open**, told and not asked: whether section 6.3 should say of the compiler what section 5.2 says of a trap |
| Any other signal that ends the command, or a program that does not trap, leaves none of the specified statuses. A command that writes from a background job to a terminal with `stty tostop` set stops until it is brought to the foreground | ADR-0014, "Beyond the question", lines 455 and 456 | **open**, told and not asked: section 5.2 says so of a trap; sections 5.3 and 6.3 do not speak of it. That C13 covers the stop is that record's reading, not a decision |
| A program that traps exits with 70 and writes its message as far as it can: under a limit on file size, only the part before the limit. It waits as long as its write waits. A signal it does not block, or a policy on its system calls, can still end it another way | ADR-0014, Y1; statement below | decided: section 5.2 |
| Where core dumps are allowed, a signal that ends a trap can leave a core file | ADR-0014, "Beyond the question", line 457 | **open**, told and not asked: the text does not say whether it may. Before Y1 a trap left one under a limit on file size (ADR-0014, R5). None was looked for since |
| Where the command runs out of open files, its status can depend on whether standard error was usable, and is never 0 or 1 for work not finished. It gives 2 with a message where it can write one, and ends with 134 where the limit leaves its runtime no descriptor | ADR-0016, V1; statement below | decided, but for the rows named below |
| **Issue #78**: in secure-execution mode, without `/dev/null` and with a standard descriptor closed, the command ended with 139 | ADR-0015, option A; ADR-0017 | **fixed in the official command and verified** (issue #78, comment 7997157511; closed). A plain `cargo build` still has the defect, and nothing in that file says so |
| In that mode, with an ordinary file at `/dev/null` and a descriptor closed, the command can read that file as its source, `build` can replace a link that leads to the descriptor, and `build -o /dev/stdin` can replace the link `/dev/stdin` itself, with status 0 | ADR-0017, "What the owner is told", point 5 | recorded; ADR-0017 lists it among what the owner was told |
| In that mode, a symbolic link at `/dev/null` is not followed, and a path that names the closed descriptor gives 2 | ADR-0015, "Where the specification does not decide"; ADR-0017, point 5 | **open**, told and not asked: section 6.3's "the file that the name `/dev/null` leads to" can be read as the file the link names |
| In that mode, a policy that kills a call the entry point adds (`fcntl(F_SETFL)`, an open with `O_NONBLOCK`, `epoll_create1`) ends the command with 159 | ADR-0017, point 6; issue #98 | **open**: question 1 (d) |
| What the compiler may do where the operating system answers falsely about a standard descriptor. Measured is an open one reported closed (`EBADF`): this command gives 2, with a line that calls it closed, or with none where it is 2. A closed one hidden below another closed one was measured as a refusal (`EPERM`), which resembles question 3: 2 as well, with the line of the higher one, or with none where 2 is closed | ADR-0017, "Where the specification does not decide"; issue #120 | **open**: question 5. No fixture assumes an answer |
| The C library is fixed in the file, so its security fixes reach a user only by a new release. `dlopen` is in the file; that nothing reaches it was not shown | ADR-0015, V5 and condition 5 | a known cost of option A. The rule for it is **the owner's to make**, as part of the release decision: question 7 |
| A library named by `LD_PRELOAD` or `LD_AUDIT` is not loaded | ADR-0015, V5 and "Where the specification does not decide" | a known cost of option A; whether a compiler must allow one, the text does not say |
| Only the policies named in this handoff were measured. One that kills or refuses another call the command makes can end it in another way | ADR-0012, "Not established" | not measured |

**The language's own limits that are decided:**
- Linux is the only target of this version (section 6.2, line 332). That the output is x86-64 and ELF rests on `docs/architecture/compiler.md` and on ADR-0001, accepted for v0.1 as it stands (pull request #126).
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
- Where the error is reported when something too deep follows a call without arguments at depth 128. The call itself is valid ("Known limitations", 1; issue #123).
- The spelling of the type names, before any release that promises compatibility (question 11).
- The rows above whose state is **open**.

Whether an end before any of the compiler's own code is the compiler's is open too (ADR-0012, W2). It was the question of the loader's 127 and of issue #78's 139. No start of the official command that was measured ends so.

**Issue #98: a system-call policy ends the command where the command before the fixes of #69 and #78 ran.** Measured with `strace` on the official executable, every combination of descriptors 0 to 2 open or closed, `--help` and `check`: 96 starts, all as the records say, the expected statuses written first. Rows with a descriptor open only as a path, a `close` refused at a limit, and the last line are the records' own. Three letters say for descriptors 0, 1 and 2: `u` usable, `c` closed, `p` open only as a path.

| The policy | What happens | Departure from the specification | State |
| --- | --- | --- | --- |
| kills or refuses the `close` that the start adds | 159 if killed, with any descriptor closed; if refused, 2, 1 or 134, at a limit on open files | from C13 in 38 of the 128 rows measured where standard error is unusable; the other 90 conform since ADR-0016 | v0.1 carries it by the owner's decision of 2026-12-11 |
| refuses the second open of `/dev/null` | 134 with any descriptor unusable | from C13 in `uuc` and `uup`, whose pair `uuu` gives 0. In `cuc` its pair `cuu` gives 134 too, so C13 adds nothing, and whether it departs at all is ADR-0011's open question | recorded, not carried: question 1 (a) |
| kills the second `dup` | 137 with two or three unusable; with all three the command before the fix ends so too | from C13 in 16 rows, two unusable and standard error one of them | recorded, not carried: question 1 (b) |
| refuses the second `poll` | 134 on every start, `uuu` included | from section 6.3 in `uuu`; from C13 in `uuc` and `uup`, read as issue #95's; `cuc` as above | recorded, not carried: question 1 (c) |
| kills a call of the entry, in secure-execution mode | 159 (the table above) | not said by any record to be one or not | **open**, not waived: question 1 (d) |

**ADR-0016's rows** (its "How V1 reads every row"), a limit on open files with standard error usable or not:

| Rows | Decided or not |
| --- | --- |
| 1, 2, 4, 5, 7, 8 and 11 | decided: they conform |
| 3 and 6 | decided for C13, which does not compare them. Whether the loader's 127 is the compiler's status is issue #94's, **undecided**; the official command has no loader and gives 2 or 134 there |
| 9 and 10 | no limit on open files: V1 changes nothing. They are issue #98's first and second case |
| 12, with `/dev` in place | decided: it meets C12 |
| 12, without `/dev/null` | **undecided**: question 2 (a). The end has two causes there, the limit and the missing file |
| The rows in which the official command gives 134 for the loader's 127, which row 12 does not list; at a limit of 0 too, in an ordinary start, with any descriptor closed | decided: the limit is the only cause, without `/dev/null` as with it, and they meet C12 (ADR-0015, V5, for limits of 1 and 2; ADR-0012's list and ADR-0016's statement for 0). What the owner accepted named limits 1 and 2: question 2 (e) |
| The abort at a full system table | decided that it conforms; whether it still counts under W3 is **undecided**: question 2 (b) |

**Which starts give 134 at those limits.** In an ordinary start of the official command it takes one closed descriptor (in secure-execution mode it gives 2 at a limit of 0, by ADR-0012, line 1048; not run here): at a limit of 0, any of the three; at a limit of 1, descriptor 1 or 2 closed, alone or with others; at a limit of 2, descriptor 2 closed. All eight combinations were run at limits 1 to 4 (`20-limits-official.log`), and the coordinator measured limits 1 to 3 again with the same result. At a limit of 0 all eight were run with `check` and with `--help` (`63-limit-0.log`): with none closed the command gives 2, with any closed 134, and an ordinary build's loader gives 127 each time. A reviewer agent and the coordinator had measured the same on ab179fa, as the coordinator reports. The trace shows the kernel refuse the open of `/dev/null` with `EMFILE`, which it does before it looks the name up. These runs had `/dev/null` in place. ADR-0016's statement said "two or three standard descriptors", which is so of an ordinary build, until its correction of 2026-12-23; with pull request #124 it names the limit of 0 as well.

### The records' statements, word for word
Each is under "The limitation for a user of v0.1" in its record, in the variant that was accepted.

**ADR-0011**, "If X3 and X4 are accepted and X4 is implemented":

> Under a limit on file size (`ulimit -f`, `RLIMIT_FSIZE`), the `vertex` command of v0.1 ignores the signal SIGXFSZ, so a write past the limit fails and is reported as any other failed write. `build` and `vertex --help` or `-h` exit with status 2 when the executable or the usage cannot be written within the limit. The output path names what it named before, the temporary file of `build` is removed, and a usage cut off by the limit leaves in the file the bytes that fitted. When only standard error is limited, the command exits with its usual status and what does not fit is lost. A SIGXFSZ sent to the command by another process is ignored as well. As after any failure (O2), a temporary file named `.vertex-<process>-<16 hexadecimal digits>.tmp` can remain in the output's directory if its removal fails, or if a signal ends `build` at any time while the file exists.

**ADR-0012**, "The command once W4 is implemented and verified". Its list "What remains" is in the tables above. The record says that the statement "is not complete" for the cases of issue #98 that are recorded and not carried, until each is fixed or decided by the owner.

> If descriptor 0, 1 or 2 is closed when the `vertex` command starts, or is open only as a path (`O_PATH`), and `/dev/null` can be opened for each such descriptor, the command does what it did before this fix in the configurations measured, with no system-call policy or library that replaces `close` and under the policies W4 lists, and can do otherwise where one acts on a `close` the fix's start makes, or on the count of a call the start repeats, an open of `/dev/null`, a `dup` or a `poll` (below): the Rust runtime opens `/dev/null` on a closed descriptor, unless a file is already open there, and leaves a descriptor open only as a path as it is, so that a path that names it names the file it was opened on. Where `/dev/null` is the null device, a source path that names a closed descriptor, such as `/dev/stdin`, `/dev/fd/0` or `/proc/self/fd/0`, or a link to one, is read as an empty source, so `check` and `build` exit with status 1 and the diagnostic `missing-main` at 1:1; an output path that is a link to it names `/dev/null`, a device, so `build` exits with status 2 and keeps the link; `vertex --help` or `-h` with standard output closed exits with status 0 (C2 allows 0 or 2). Where `/dev/null` names another file, the command reads and writes that file in the same way. Under a policy that refuses the second `poll(2)` with `EPERM`, the command does otherwise on every start, with all three descriptors usable too, and not only where one is closed or open only as a path: it is ended by SIGABRT where before this fix it ran (below).
>
> Where it cannot, as in an environment without `/dev/null`, or under a limit of three open files with standard input closed and standard output open only as a path, the command puts on each such descriptor, before the runtime looks, a placeholder of its own that can be neither read nor written: a source path that names it gives status 2 ("Permission denied"), an output path that is a link to it gives status 2 and is kept ("it is not a regular file"), and `--help` with standard output so gives status 2 ("Invalid argument"). Where the system refuses the placeholder too, the command reads nothing, creates nothing and exits with status 2 after one line on standard error, "vertex: cannot start: …"; what it cannot write of that line is lost. With standard error closed, the status of a command line is what it would otherwise be (C13), except in that last case, where it is 2, and where running out of open files, at the limit on them or because the system's table of open files is full, keeps the command from finishing its work with standard error closed, with it usable, or both: there the two need not agree, and the specification leaves the status of a run so stopped open but for 0 and 1 (V1), as at a limit of three open files, where with standard error usable the loader ends the process with 127 (issue #94); for a path that names standard error, it is the status for what that path names. The specification allows all this (W2). The command does not do this, and is ended by SIGABRT as before, where a policy refuses `fcntl` or makes `poll` fail, or the limit on open files is 1 or 2, and in an ordinary start at a limit of 0, where its loader ended it with 127 before; those cases follow.
>
> In secure-execution mode, which by the manual pages a set-user-ID or set-group-ID program, a program file that confers capabilities on a process whose user ID is not root, real and effective user or group IDs that differ, or a Linux Security Module can bring about, among other reasons, the official command, linked statically with an entry point of its own (ADR-0015, option A; ADR-0017), first puts `/dev/null` on each of the three that is closed, for writing only on 0 and for reading only on 1 and 2, without waiting for a FIFO there and without following a symbolic link; where it cannot, the placeholder above; and where it cannot put that either, it exits with status 2 after the same kind of line. Given the null device, `check /dev/stdin` with standard input closed reports `missing-main` with status 1, and `--help` with standard output closed exits with status 2; given the placeholder, both exit with status 2. Where `/dev/null` names an ordinary file, the command can read it as its source, or replace a link that leads to the descriptor (ADR-0017, point 5 of "What the owner is told"). All this was run with a file capability only. A command linked dynamically, as a plain `cargo build` gives it, has no such entry: there the C library puts `/dev/full` on a closed 0 and `/dev/null` on a closed 1 or 2 itself first, so that `check /dev/stdin` reports `source-too-large`, and the command is ended where it cannot (issue #78). A file that the C library's loader puts on the descriptor when `LD_DEBUG_OUTPUT` tells it to, or that code the environment adds to the process puts there, such as a library named by `LD_PRELOAD`, is left, and a path that names the descriptor names it. The official command has no loader and loads no preloaded library, so what this statement says of either is of a command linked dynamically. The specification allows these too (W2).

**ADR-0014**, "If Y1 is accepted and implemented":

> A program built by `vertex` v0.1 that traps exits with status 70 and writes its message to standard error as far as it can. Under a limit on file size (`ulimit -f`, `RLIMIT_FSIZE`) with standard error a regular file, the status is still 70; at most the part of the message before the limit is written, and none of it when the write would start at or past the limit. A trap waits as long as its write to standard error waits: on a full pipe whose reader has stalled, and, written from a background job to its terminal with `stty tostop` set, stopped until the job is brought to the foreground. The status is not guaranteed when a signal ends the program that was not blocked when it came, the trap blocking only SIGPIPE and SIGXFSZ and those only from its first system call on: for example one that another process, the terminal or the kernel sends (an interrupt typed at the terminal, the out-of-memory killer, SIGXCPU at a limit on processor time, a timer set before the program started), or one that its write raises because a process asked the system to signal the program when what it writes to changes (`O_ASYNC` with `F_SETOWN`, for example on the other end of a pipe). Nor is it guaranteed when a filter on system calls keeps one of the trap's calls from being executed, or ends or signals the process at one of them.

**ADR-0016**, for V1 accepted, as corrected on 2026-12-23:

> Where `vertex` runs out of open files, at its limit on them (`ulimit -n`, `RLIMIT_NOFILE`) or because the system's table of open files is full (`ENFILE`), its status can depend on whether standard error was usable when it started, since a descriptor that is closed, or open only as a path, leaves room for another number of open files. Where running out of open files keeps it from finishing its work, `--help` and `-h` included, the specification leaves its status open, except that it is never 0 or 1. This command gives 2 with a message where it can write one, and is ended by SIGABRT where the limit leaves its runtime no descriptor: in some starts at limits of 0, 1 and 2 with one or more standard descriptors closed, and under a filter that refuses a `close` (issue #98). What it does at a full system table was not measured.

## Specification and ADR references
- `docs/specification/language-v0.1.md` and `grammar.ebnf`, whole; `tests/conformance/README.md`.
- ADR-0002 to ADR-0006 (of ADR-0005 also "Validation", with two further runs of each trapping fixture), ADR-0008 and ADR-0009, and of ADR-0010 the follow-up, C1 to C3, C7, C9, C14 and C15.
- For the evidence: the limitation statements and open questions of ADR-0011, ADR-0012 and ADR-0014 to ADR-0017.
- What fixtures may not assume: ADR-0011 "Follow-up", ADR-0012 "Follow-up" 6, ADR-0016 "What V1 does not decide", issue #120, and ADR-0010 "Follow-up" (line 1004): "No fixture asserts that `--help` or `-h` writes nothing to standard error, which is this command's choice and not the specification's (C5 allows other lines), or any status with standard output closed". No fixture asserts either; ca680eb did the first. No fixture sets a limit on file size or on open files, closes a standard stream of the command, puts a filter on system calls or starts the command in secure-execution mode, so none assumes an answer. The runner closes standard error only for a built program that traps, which section 5.2 decides. ADR-0010 lets no fixture rely on C6, C17 or C18 (lines 1004 and 1006), and none does: of the 52 command lines that begin with `build`, the look at the output path fails in three for another reason than that nothing is there, and in each at a link, which C9's text decides (`90-c18.log`). What the runner asks beyond the specification, by rules of its own, is in `FIXTURES.md` and in "Known limitations" 7.

## Implementation and files changed
Under `tests/conformance/`, this file, and the three files of "The checks and CI". `examples/` is unchanged; one fixture compiles `examples/factorial.vtx`.

Also **this task's object in `orchestration/tasks/board.json`**, and its row in `orchestration/tasks/README.md`: the status, the base, the branch and the head, and **the wording of the acceptance**. "This last requirement is the coordinator's, of 2026-12-23, and not ADR-0017's; the paths for it joined this task's that day." reads now "Both of these, the checks and the list, are the coordinator's requirements, of 2026-12-23, and not ADR-0017's; the paths for them joined this task's that day." It says whose the requirement of the checks is, and adds and drops none. It is a change of acceptance criteria all the same, so the other vendor's review has to cover it (GOVERNANCE.md, "Review and merge").

| File | What it is |
| --- | --- |
| `FIXTURES.md` | the form of a fixture, how to run them, what holds for all of them, the README's list with the fixtures that cover each item, and what is not here |
| `README.md` | the requirements; two sentences brought up to date, on where the results and the fixtures are |
| `fixtures/` | the 440 conformance fixtures: 347 programs (134 accepted, 213 rejected; 44 of the 347 are generated from a rule in the file) and 93 command lines |
| `two-errors/` | 16 rejected programs with two errors each, a set of its own that is never counted as conformance |
| `run.py`, `runner/` | the runner. Python, standard library only, run with `-I`. It needs Python 3.11 (`hashlib.file_digest`) |
| `runner/official.py` | asks the recipe's `--check` what the executable is, and has no check of its own |
| `counts.txt` | how many fixtures each set has, 440 and 16: the one place that says so |
| `test_runner.py` | runs 181 tests of the runner: its own, on stand-ins for `vertex` and for the recipe, and of the fixtures as files; and those of the next two files |
| `test_wrong_passes.py` | one thing wrong in each, which a runner that does not look there would pass; the last mutator's survivors and the reviewers' findings are here |
| `test_parts.py` | the runner's parts, given their input directly: a table of ELF headers, malformed fixtures, the characters and the kinds of section 6.2, a link's target, what a fixture needs |
| `runner_tree.py`, `stand_in.py` | what the tests share, and the stand-ins |
| `test_official.py` | 4 tests of the runner on real executables with the real recipe |
| `.gitattributes` | keeps git from changing line breaks in `.vtx` files |

The conformance fixtures by directory, each named after its section:

| 2.1 | 2.2 | 2.3 | 2.4 | 3 | 3.1 | 3.2 | 4.1 | 4.2 | 4.3 | 4.4 | 4.5 | 5.1 | 5.2 | 5.3 | 6.1 | 6.2 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 26 | 21 | 42 | 25 | 36 | 18 | 34 | 28 | 34 | 13 | 9 | 2 | 36 | 13 | 8 | 78 | 17 |

### The checks and CI
Commits of their own, `6a34823` and `2a0a500`. Their three paths are in this task's `allowed_paths` on the board since pull request #124.

- `orchestration/checks.sh` and the job `rust` of `.github/workflows/ci.yml` each gain three checks after everything that was there: the runner's tests on stand-ins; the runner's tests on real executables, the official one and the ordinary build; and all fixtures on the file that the recipe has just built. No step of either file is moved, changed or removed (ADR-0011, X3, with pull request #66's amendment). One comment of `checks.sh` is corrected.
- When the recipe fails, `checks.sh` has no file to name, and the last two fail as well.
- `.claude/skills/vertex-checks/SKILL.md` gains rows for these three, and for the three that VTX-035 added to `checks.sh` and its table did not have.
- They take about 16 s of `checks.sh`; the conformance run is 2 s of it.
- That comment said that "only the last check" sets `VERTEX_COMMAND`. These lines made it untrue, so it names the test of the release build now. The other comment that says "the last check fails too" is still true, and stays.
- **The three CI steps ran, and passed, on f4b0370** merged with cc4eae2 (pull request #125, job 158760441112), **and on ca680eb and 15cde5c** merged with 50e46b9 (jobs 158798798343 and 158819591540). This agent read the logs with `gh` (`70-ci-job-158760441112.log`, `97-ci-job-158798798343.log`, `103-ci-job-158819591540.log`). The last: `Ran 166 tests of 166 in 37.7 s, in 4 processes`; `Ran 4 tests in 1.469s`; then 440 of 440 and 16 of 16 passed, "executable: the official one", on CI's own file, `644ec33f…` each time. They say nothing of a later head: when this was written, CI had not run on one. They need Python 3.11 or newer; Ubuntu 24.04 is documented to have 3.12, and the tests of f4b0370 ran here on 3.11 to 3.14 (`66-pythons.log`).

### The order in which it was written
1. `2015c85`: every fixture with its expected result. No runner existed and no `vertex` had been run.
2. `17b40be`: the runner. Its tests were written before it; without it 56 of the first 60 failed, and the other four, which only asked for status 2, were made stricter.
3. The first run on the command. No expected result was changed after it.
4. `fc249da`: one fixture's source, not its expected result (see "Review findings").
5. `042591e`: the two further runs of each trapping fixture. The 11 tests for them were written first, and all 11 failed on the runner of `0fce040`, which passed the three wrong programs below. No fixture changed.
6. `adc6db2`: three fixtures, two for a call without arguments at depth 128 and one for the values after several long calls. Their expected results were worked out by hand and committed before the first run on them, and all three passed on it.
7. `1cffb12`: the two sets. Its 12 tests came before the change, but for one, added when undoing a rule showed that no test had it (a failed set beside one with skips). The other 11 failed on the old runner made to accept the new option and ignore it. The 16 files moved unchanged.
8. `be069ab`: the official executable. The tests came first: 17 of `test_runner.py` and all 4 of `test_official.py` failed on the old runner, which called an ordinary build, a stripped file and a file entered elsewhere PASSED.
9. `6eae6c6` and `64269e9`: the defects the mutator found, and the counts. The tests came first. Those for the 69 defects that survived passed on the runner as it was, and 67 of the defects then each failed one of them; two change nothing ("Exact test commands"). Of the 9 tests for the counts, 8 came before there was a count, and failed; one of them showed a fault of its own, a traceback for a fixture outside a section's directory. The ninth, on the repository's directory under another name, came after.
10. `ca44256`: the reviewer's findings. The 13 tests came first (`71-red.log`). Eight failed on the runner of f4b0370, seven because it passed what they plant and one because the function it calls did not exist. Two hold that a right compiler is not refused, and passed. The three for a trap's message passed too, since the runner compared it whole: two of them fail on each of the two planted faults. After the code came one more row in the test of line feeds, and `\xff` in two of the command lines, whose expected results did not change.
11. `8eed795`: the guardian's finding on ca680eb. The tests came first (`91-red.log`): the one that a line beside the usage is not refused failed on the runner of ca680eb, which refused it, and so did those that ask for the new words. The one that such a line must still be escaped passed, since that code did not change; planted faults make each of them fail. The reviewer agent's report on ca680eb came while this was being written; its other three findings are of texts.
12. `4989adb`: the guardian's finding on 15cde5c, and what this author found when it read every rule again. The tests came first (`99-round9-red.log`): of the 18 in the four classes concerned, eight failed on the runner of 15cde5c. Six did because it refused what the specification leaves free, or gave the old words, and two because what they test did not exist. Afterwards the lines of two stand-ins were made harder to tell from a header, and one row was added to the test of single bytes. `763e74a` adds one more stand-in: planted again, one of the mutator's defects that a test had caught before survived on `4989adb`, since a header there has a kind of the table and no other (`102-full9-a.tsv`).
13. `2df593c`: ChatGPT's finding on 2db5d02 (R125-GPT-1). The tests came first (`r125-gpt-1/01-red-on-2db5d02.log`): of the 12 on the second build, 11 failed on the runner of 2db5d02. Seven did because it passed what they plant, two because it opened a FIFO and waited for ever, and two, on faults it did notice, because they ask for the words that the first build gets. The correction is `46a9c40`. One more test, on a first output that is a link, came with it, and one, on a second output with one byte more, came after the planted defects showed it missing (`3297123`).

The order of 1 and 3 is this agent's report. The commits show that the fixtures came before the runner, not that nothing was run.

### What was read before the expected results were written
- The first 140 lines of `compiler/codegen/elf/end_to_end/conformance.rs` and the first 80 of `tools/cli/tests/usage.rs`, for their form. Some expressions in `5.1-evaluation/signed-arithmetic`, `comparisons` and `3-syntax/binary-operators-are-left-associative` are the ones that file uses, and some usage errors are the ones the other lists. The values were worked out again by hand, as `why` in each shows.
- The "Today" passages of ADR-0010, which say what the command did. The expected results rest on section 6 and on the answers, not on those passages.
- No source of the compiler was read before the first run. After it, parts were read, to plant defects: files of the lexer, the parser, the checker, code generation and the command's output.

The positions of errors were marked by hand in the drafts and counted by a script. For each one, the bytes at that position were printed and read.

### Second computation
GOVERNANCE.md ("Review and merge") asks for a second computation, written from the specification by an agent that has not read the implementation, or for the reason why there is none. **There is one, of all 456 fixtures, and it found no difference.** It is a same-vendor computation: a Claude agent made it, as a Claude agent wrote the fixtures.

**Who did what:**

- **The author, first.** This agent worked out the expected results of 437 of the 440 conformance fixtures, and of the 16 with two errors, by hand from the specification, and committed them in `2015c85` before any `vertex` was run. One of the sources was corrected after the first run, in `fc249da`, with its expected result unchanged. Of the code, the heads of two test files had been read (above). The other three, in `adc6db2`, are the two calls without arguments at depth 128 and the values after several long calls. They too came before the first run on them, but by then this author had read parts of the compiler, the parser's file for calls among them.
- **The reviewer agent, second**, on f4b0370. It wrote a lexer, a parser, a checker and an evaluator from the specification and the grammar (`ref.py`), which give the results of the 363 programs, and worked the 93 command lines out by hand. For the 15 command lines of section 6.2 that is one rule, with an escape function of its own for the path (`compare.py`); the other 78 are listed one by one (`cases_mine.json`). It reports that it did this before it opened an expected result or a source of the compiler, and that by then it had read the fixtures' names, the fixtures' keys that hold no results, the runner's source, `FIXTURES.md` and this handoff. So it was not blind to what those say of a fixture, this handoff's words on depth 128 among them.
- **The result:** 0 differences over the 456. It then ran the same reference against the official executable on 92,606 random programs, 48,453 rejected and 44,153 built and run: 0 differences.
- **This author, after it.** Two of the command lines have one more byte in an argument since then (R125-2). Their expected results are what they were. Its comparison still finds no difference: run again by itself on ca680eb, and by this agent (`78-compare.log`). No fixture has changed since. Its programs were not written or changed here.

Its files are kept in `vertex-evidence/VTX-011/review-f4b0370/`, outside the repository, on the owner's machine: `ref.py`, `compare.py`, `mine.json`, `cases_mine.json` and its logs.

**Before that, in part:** the Claude specification guardian agent that read `6a34823` reports about 350 of the 440 compared with the specification and no mismatch. It derived 37 without seeing the expected results, ran nothing, did not check about 90, and does not say what it had read of the compiler. Of the compiler, VTX-009's 155 programs and VTX-010's comparisons are in their handoffs, and were not run again here.

**What it does not show:** a mistake that two Claude agents make alike in reading the specification.

## Decisions (accepted vs proposed)
All proposed; a reviewer should question the first five and the last four.

1. **What the runner says of another executable.** The fixtures run, failures are reported as usual, and if all pass the conformance line and the last line say `NOT CONFORMANCE`, with what the recipe found, and the status is 4. The word PASSED stands beside conformance only for the official executable. A recipe that cannot be run, or answers in any way but its plain yes, is not a yes.
2. **A part of the fixtures is not conformance either.** `--fixtures` or `--two-errors` with another directory gives `NOT CONFORMANCE` on the official executable too.
3. **Sources with two errors are not conformance fixtures.** Section 6.2 says (line 394) "Each negative conformance fixture contains exactly one error", and (line 383) that the first error of the first failing phase is reported. One error cannot test the second sentence. The 16 fixtures with two are in `two-errors/`, run each time and counted apart, and a conformance claim never rests on them. The specification guardian agent's view on `d5a25b6` is that they can join the suite only by an ADR that amends O5; the coordinator asked for no change of the text now. What that costs: a compiler made to miss the mismatch in `true + missing` passes every conformance fixture and fails one of the 16.
4. **The ELF checks and the two equal builds** are the README's and the board's; the language's specification has neither. The numbers (ET_EXEC, a PT_GNU_STACK that is not executable, 4096-byte alignment) are from `docs/architecture/compiler.md`, so another valid form of executable would fail here.
5. **The whole of standard error is compared between `check` and `build`** for a rejected source. Section 6.1 says "the same diagnostics"; ADR-0006, "Validation", asks for "the same standard error" in one test, and the runner asks it of every rejected source. A guardian agent agrees that line 394 does not bar it: "Known limitations" 7.
6. A line before the first header that is not a header is allowed. A usage or I/O error need not write anything: the specification fixes no such line.
7. The usage of `--help` must have the words `build`, `check` and `-o`, which is all that "shows the two forms" gives when the wording is not normative.
8. A skipped fixture makes the status 3, not 0. A file among the fixtures that is not one stops the run with 2.
9. A trapping fixture is one whose `program` is 70 and whose `program-stderr` is one of section 5.2's two messages: "A trap is identified by the pair of status 70 and the message." It is read from the fixture and never from what the program did.
10. **A lost fixture stops the run.** `counts.txt` states 440 and 16. When one of the repository's own sets has another number, the run is refused, status 2, with a line that gives both, and nothing runs. Whoever adds a fixture changes that file with it. The coordinator asked for the counts, and declined a manifest of the fixtures' digests: git and the review show an edited fixture, and a manifest would be edited with it. So the runner does not notice a fixture that was changed or renamed, or one that was exchanged for another.
11. **`check` and `build` write nothing to standard error with status 0.** This is the runner's own rule. S6 excludes warnings (section 4.5), and the runner cannot tell a warning from another line, so it takes none. Whether another line may be there the specification does not decide: issue #127. The failure message says so. `--help` and `-h` are exempt: ADR-0010, "Follow-up", lets no fixture assert that they write nothing there. What they do write must be escaped by rule 2 of section 6.2, and have no header with a kind of the table. The rule of ca680eb had no such exemption: the coordinator had asked for it with every status 0, and a guardian agent found that it went against ADR-0010. This author had named that very passage under `open:` in both fixtures, and did not see it.
12. **When a line feed is an argument's.** The specification does not say how many lines a message with status 2 has, so the runner does not count them. It fails a line feed that has on both sides what the argument has there, up to the argument's neighbouring line feeds. The characters to be escaped, raw or escaped as rules 1 and 2 say, the backslash and U+FFFD are left out of the comparison. So it misses one in an argument that is quoted in part, one that the argument begins or ends with, one with anything else put into the argument's text on either side of it, as an indentation of the next line, and one beside a character that is spelled wrongly in another way, as `?`.
13. **What the runner no longer asks.** The guardian agent asked on 15cde5c that well-formed UTF-8 be asked only where the fixture has no error of the source. This goes one step further, for the same reason: of a compiler's own words in a line that is no diagnostic, C5 too has "the rule for `<message>`" and not rule 1. So with status 0 or 2 the runner looks for the bytes of the arguments that rule 1 escapes, and for no other byte. And a line in the form of a header is one only with a kind of section 6.2's table: with another word there, as in `error[usage]`, its form is the compiler's own (C5). With such a kind the runner still takes it for a diagnostic, which is its own rule. A test holds the runner's list of kinds equal to the specification's table.

## Exact test commands and observed results
All through `orchestration/capped`, on Linux x86-64: 7.0.0-48, and 7.0.0-56 for the runs of 2026-12-31. The logs are in this step's folder, `imp011/`, which the report names; those of 2026-12-31 are in `r125-gpt-1/`.

On the official executable:
- `orchestration/release-build.sh`: the SHA-256 above, three times in clean clones of `be069ab` (`10-build-a.out`, `10-build-b.out`, `10-build-a-again.out`), again at `4989adb` (`104-release-build.log`), and at `5498c53` (`r125-gpt-1/08-release-build.log`).
- `python3 -I tests/conformance/run.py target/x86_64-unknown-linux-gnu/release/vertex`, **at `5498c53`, with the runner and the fixtures that are this head's**; the commits after it change this file and this task's object on the board alone (`r125-gpt-1/10-conformance-official.log`): status 0. Its last three lines:
  - `conformance fixtures: PASSED; 440 of 440 fixtures ran, 440 passed, 0 failed, 0 skipped; traps run again: 19 with standard error closed, 19 with a broken pipe; executable: the official one`
  - `two errors, never counted as conformance: PASSED; 16 of 16 fixtures ran, 16 passed, 0 failed, 0 skipped`
  - `result: PASSED; conformance fixtures PASSED, two errors PASSED; on the official executable, sha-256 4011832975287717d0622b8466565e200a72170069cce1f1c83e897e6490c622`

- The same on `target/debug/vertex`, an ordinary build of the same sources (`r125-gpt-1/11-conformance-ordinary.log`): status 4, 440 of 440 and 16 of 16 passed, `result: NOT CONFORMANCE; conformance fixtures NOT CONFORMANCE, two errors PASSED`.

With the runner and the fixtures of `be069ab`:
- The same on `target/debug/vertex`, an ordinary build (`13-conformance-ordinary.log`): status 4, 440 of 440 passed, `result: NOT CONFORMANCE; …`, with `it names a program interpreter (PT_INTERP)`, three shared libraries and no `vertex_entry`.
- Factorial and the ELF forms (`15-acceptance.log`); the repeated builds of programs (`16-determinism.log`); the recipe's `--test` (`17-recipe-test.log`); the two ignored tests (`18-ignored-*.log`); issue #98's filters (`19-filters-98.log`); limits 1 to 4 on open files (`20-limits-*.log`).

The runner's own tests:
- `python3 -I tests/conformance/test_runner.py`: `Ran 181 tests of 181 in 14.4 s, in 4 processes`, `OK` (`r125-gpt-1/13-runner-tests.log`). The parent fails when a test does, when the processes together ran fewer tests than there are, and when there are none; each was tried (`23-side-by-side.log`). The runner fails, each time naming the fixture and the reason, on: a wrong status, an accepted invalid source, a missing diagnostic, a wrong line, column, kind and path, a right header that is not the first, an output or a temporary file left behind, a PT_INTERP, a PT_DYNAMIC, a segment both writable and executable, an executable stack, an entry outside the code, a segment past the end of the file, another architecture, two builds that differ, a signal, a time-out, and an empty directory of fixtures.
- **What the executable is.** `NOT CONFORMANCE` or worse, never passed, for: a file the recipe refuses; a recipe that is missing, may not be run, fails, is ended by a signal after its yes, says yes and ends with 1, ends with 0 and says nothing, answers for another file, or says yes with a fault beside it; and another directory of fixtures. An executable that changes during the run is refused, status 2. Undoing each of fourteen rules makes a test fail (`06-undo-official.log`).
- `python3 -I tests/conformance/test_official.py OFFICIAL ORDINARY`: `Ran 4 tests`, `OK`: the official file passes; an ordinary build, the official file stripped, and the official file entered at the C library's `_start` all pass their fixtures and read `NOT CONFORMANCE`.
- **The two further runs.** The runner fails a program whose trap does not block SIGPIPE (`ended by SIGPIPE`, on the broken pipe only), one that exits with 71 when `write` gives EBADF (on the closed run only), and one that turns to standard output when its message is lost (both). It passes the right one, which blocks both signals as section 5.2 says. The first is noticed also when the runner itself is started with SIGPIPE ignored or blocked.
- **The two sets.** A stand-in that reports the last error and not the first passes every conformance fixture and fails the run through the other set, and the last line says which set failed. The reverse, an empty set, a skipped fixture in either, and five kinds of misplaced file are tested too. Undoing each of eight rules makes a test fail.
- **Is the state the one named?** With the runner started with SIGPIPE ignored, `strace` of `5.2-traps/division-by-zero` shows SIGPIPE at `SIG_DFL` and an empty mask before each `execve`, `write` giving 31, `EBADF` and `EPIPE` in the three runs, and `exit_group(70)` after each. Taking out the reset of the mask, `restore_signals`, the closing of descriptor 2, the closing of the reading end, the look at the message, or the closed run makes a test fail each time.
- **Would a test notice a defect of the runner?** A mutator agent (a Claude agent, same vendor) planted 192, one line each, in the runner of `6a34823`: 123 were caught and 69 survived. On `763e74a` the same 192 were planted again with a copy of its driver (`drive6.py`), four of them carried over to lines that have moved: **190 are caught, 188 by the runner's tests and 2 by the conformance run, and 2 survive** (`107-full9-a.tsv`, `107-full9-b.tsv`), as on `64269e9`, `3000de6` and `8eed795` before it. They were not planted a third time on this head, whose runner differs from that one in `check.py` alone, in the lines that the item on R125-GPT-1 below is about. Those 2 change nothing:
  - **Survivor 047** takes the executable's SHA-256 for the last line after the run and not before it. By then the run has been refused if the file is not the one hashed at its start, and between that look and this line the runner only prints. So the two can differ only when the file changes in that moment.
  - **Survivor 170** reads `NAME.vtx` when it exists, and `source:` otherwise. The lines before it refuse a fixture unless it has exactly one of `NAME.vtx`, `source` and `generate`, and `generate` takes the other branch. So where this line runs, one of the two is there and both forms read it. Tests have those refusals, and removing the check is caught (167).
- **The code of `6eae6c6`, `ca44256`, `8eed795` and `4989adb`.** 13 defects planted in the first (the counts, and a fixture outside a section's directory), 25 in the next two (8 in the rule on status 0 with its exemption, 13 in the raw line feed of R125-2, 2 of R125-3, 2 of R125-5) and 19 in the last (13 in the bytes of an argument, 6 in what a header is) are all caught, and five copies with no change pass (`107-full9-c.tsv`).
- **The lines changed for R125-GPT-1.** 22 defects planted in them, one at a time, with all of the runner's tests on each (`r125-gpt-1/03-mutations.tsv`, `05-mutations-again.tsv`): 19 were caught, and 20 are since the test of `3297123`, for a second output that has the first's bytes and one more. Two survive and change nothing that the runner says is wrong with a fixture that has no other fault:
  - **S18** reads the directory again before the first `build`, and not before `check` alone. What `check` left is reported under `check` in either case, and so the fixture fails; with this defect it is not reported a second time under `build`.
  - **S22** reads the directory before the first output is taken away, and not after it. The output's name is the one name that the comparison passes over, and taking a file away changes no other entry.
- **Do the fixtures notice what the reviewer planted in a compiler?** Scripts around the official file, with one fault each (`72-wrong-*.log`): a warning from `check` or `build` with status 0 fails 149 fixtures, and so does another line there (`96-wrong-warns.log`, `96-wrong-speaks.log`); a line beside the usage fails none (`96-wrong-usageline.log`); `\u{a}` written raw, `\x{ff}` written raw, and both, fail the three `6.1-command/control-characters-in-*` cases each; the runner of f4b0370 passed all of these (`80-f4b0370-*.log`). A script with no fault, and one that writes a line more with status 2, pass. With the runner of `4989adb` the raw forms fail the same three cases each again (`101-wrong-*.log`), and a line with status 2 that begins as a header with the kind `syntax` fails 54 (`106-known-kind.log`). Three scripts that write what the specification leaves free pass, as they should (`106-free-*.log`): a raw byte in the message for every rejected source, a raw byte in the words before every line with status 2, and `vertex:1:1: error[usage]: ` before such a line.
- **Is a lost fixture noticed?** Each of the 440 and of the 16 was taken away in turn, and each of the 229 that could stand in the other set was moved there with its mark set right: 685 of 685 refused, with both numbers (`64-lost.log`). Before the counts, the mutator found 418 of the 440 and all 16 unnoticed.

The fixtures themselves, on ordinary builds before this step:
- The first run on the command, at `17b40be`: 453 of 453 passed, the 16 with two errors among them then. No run since has shown a difference.
- **Is any expected result idle?** Copies of the fixtures with one thing in each made wrong: the status or position (453 of 453 failed), the line (251 of 251), the kind (251 of 251), the program's standard error (145 of 145), the path (22 of 22). Those are the numbers of the draft's 453. At `1cffb12` the status or position was spoiled again: 440 of 440 failed, and 16 of 16.
- **Do the fixtures notice a wrong compiler?** 28 defects planted one at a time in a scratch copy, at `1cffb12`: the conformance fixtures notice 26, among them a call without arguments that opens a level. One more is noticed by `two-errors/` alone (decision 3). The survivor is under "Known limitations", 2. Before that, at `042591e`, five in the trap: a trap that blocks no signal, or SIGXFSZ alone, that exits with 1 when its message is lost, or that writes it to standard output then. Each of these four fails all 19 trapping fixtures, on a further run and not on the ordinary one. The fifth, a trap that blocks SIGPIPE alone, is not noticed: it shows only under a limit on file size, and VTX-028's tests have it.

### The evidence record of the newest run
RFC-0004 ("Tiers of targets and their evidence") lists what a record states, for each target and run. This is each item, read on the machine that ran the suite, but for the CPU model and the distribution's name and version, which are withheld ("Missing", below):

| Item | This run |
| --- | --- |
| Target | Linux x86-64 |
| Compiler revision | `5498c53710f378ab9abf8e1eaf03305ee2f4ada4`, a clean tree, built by `orchestration/release-build.sh` |
| Build host | an Ubuntu-based Linux distribution, Linux 7.0.0-56-generic; an x86-64 processor |
| Run host | the same machine: an x86-64 processor; an Ubuntu-based Linux distribution, Linux 7.0.0-56-generic |
| Execution mode | native: x86-64 hardware, bare (`systemd-detect-virt` says `none`) |
| Suite counts | 440 run, 440 passed, 0 failed, 0 skipped, so no skip to name. Apart from them, and no part of the suite, the 16 with two errors: 16 run, 16 passed, 0 failed, 0 skipped |
| The artifacts' digests | the compiler: SHA-256 `4011832975287717d0622b8466565e200a72170069cce1f1c83e897e6490c622`. The 134 programs that it builds from the accepted fixtures: one SHA-256 each in `r125-gpt-1/14-programs-official.txt`, and over that list `e07d1ec93c31dbc41d9f7aaa613364e1de9f7ec10922c62ef8e29ab1e709a1bb`. The ordinary build gives the same 134 |
| Date | 2026-12-31, 19:13 UTC |

**Missing: the CPU model, and the distribution's name and version.** They are recorded on the machine, with the run's logs, and withheld here: this repository is public, and whether they are published is the owner's to decide. RFC-0004 asks for the model and for the operating system with its version, and the table gives only the kernel's, so by it this record is not complete without them. The owner had not decided when VTX-011 was set to done. If the owner agrees, a later change adds them. A release needs a complete record of its own, for the executable that it publishes (VTX-036).

**Missing too:** a comparison across two build hosts. Both hosts here are one machine, and CI, which is another host, does not print the digests of the programs it builds. The record asks for digests or for that comparison, so the item is there; but Tier 1 asks for identical bytes from two build hosts too, and that is why the RFC calls the target "Tier 1 (provisional)". Where records are kept is not decided either: it belongs to the harness work that follows VTX-027. **Left out:** the machine's name and the user's, which the record does not ask for.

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
- `--check` reads the file and starts nothing. It does not say from which revision the file was built, and passes a file whose entry has the right name and does nothing (VTX-035's handoff). The recipe's `--test` is what catches that. The runner knows when a fixture is lost, by `counts.txt`, and not when one is changed. So a report names the revision, the recipe's output and both runs.

## Known limitations and outstanding questions
Those of v0.1 are in the evidence. Of the fixtures, what the specification does not decide, or says in two ways:

1. **A call without arguments at depth 128 is valid; where an error after it is reported is not decided** (section 3.2; issue #123).
   - **The ruling, the coordinator's.** Whether a file is valid is decided by line 130, "A source file in which a block or an expression is deeper than 128 is a syntax error", which is ADR-0008's N3, with the depth that N1 gives to blocks and expressions. An empty argument list holds neither. The sentence after it, and N4, only say where an error is reported once there is one. A guardian agent tested that reason on `57ad8c0` and agrees; so did those of `d5a25b6` and `6a34823`.
   - **So the two fixtures stay in the conformance suite**, among the 440: `3.2-nesting/call-without-arguments-at-the-limit` and `3.2-nesting/call-statement-without-arguments-at-the-limit`. The command accepts both.
   - **This author's dissent, declined.** Line 131 names the `(` "of an argument list" among the tokens that open a level, without an exception for an empty one; line 120 lets a program nest to 128 at most; and line 132 explains the token as the first that "takes the part of the program read so far beyond the limit". A compiler written from those words would reject `f()` at depth 128. This author held that the text leaves its validity open and asked to count the two apart until it is settled. The answer: those words presuppose an error and do not make one. They explain the misreading and do not override line 130.
   - **Still open:** the position. No fixture asserts it. Issue #123 has the proposed wording, "that has an argument" after "argument list". It does not block v0.1.
2. **A call that gives back no stack** (sections 5.1 and 5.4). The planted defect that survived leaves the stack arguments of a call on the stack until the caller returns. Only a long loop of such calls would show it, by exhausting the stack, and "no conformance test depends on it" (line 282). So no fixture has one. `5.1-evaluation/long-calls-in-a-row` asserts the values after five such calls, and does not notice this defect. Two of the compiler's own tests aim at it, and are not conformance evidence: `compiler/codegen/x86_64/golden.rs`, line 366, pins the `add rsp, 16` after a call with one stack argument and its padding, and `compiler/codegen/elf/end_to_end/conformance.rs`, line 393, runs four million calls with a stack argument in one activation. They were read, and not run on this defect.
3. **One error in each negative fixture**: decision 3.
4. **What a pass does not show.** `FIXTURES.md` has the list, under that heading. A compiler may write any line beside the usage of `--help` and `-h` (decision 11). A compiler passes that quotes an argument wrongly in another way than those the runner looks for; that gives its output the mode 0700 under a umask that would let others run it (section 6.1; ADR-0010, C15: the runner asks for the owner's bit); that writes a file outside the fixture's directory, or whose programs do; or that leaves a process running which holds neither standard output nor standard error past the time limit. Four such compilers, each a script around the official file, were run, and every fixture passes on each; they read `NOT CONFORMANCE` only because a script is not that file (`72-wrong-*.log`): U+FFFD for a byte, mode 0700, a file written elsewhere on each start, and a process left behind on each start. The official command does none of them where this agent looked (`79-observe.log`): it writes `\x{ff}` for such a byte; its output has the modes 0777, 0755, 0750 and 0700 under the umasks 000, 022, 027 and 077; and traces of one `check` and one `build` show one thread, no other process, and no name written but its temporary file, renamed to the output.
   Tried since, with stand-ins: a `build` that changes the mode of the directory it runs in is passed, since the runner compares the entries of that directory and not the directory itself. And an output that its owner may execute and not read, mode 0100, ends the runner with a traceback and status 1. That is no pass, but it is no report either. **VTX-037 has changed both since:** the runner compares the directory's own mode too, and either one is a reported fault.
5. **Nothing tests `orchestration/checks.sh` and `ci.yml`.** The mutator changed them in 29 ways and ran them on good and on bad input. On a good revision they stay green when the conformance step is removed, replaced by `true`, told to go on after an error or given `--help`. A runner that is broken gets through when its tests are only echoed or replaced. A dropped `failed=1`, or `exit 0` at the end, loses every failure. Swapped arguments, the wrong executable and a part of the fixtures are noticed. The coordinator declined a test for them in this task: a reviewer reads each change to them under ADR-0011's X3, with pull request #66's amendment.
6. **How a message writes a byte that is not UTF-8** (section 6.2). Rule 1 speaks of paths, and C5 of arguments; rule 2 is all that the text gives for a message, for the further lines and for the rest of the compiler's other lines, and it is about characters. So nothing is asserted there: not of any rejected source, and elsewhere only of the bytes that an argument has (decision 13). A guardian agent names the text to decide if this is to be asked: "Rule 1 also applies to the text of `<message>` and of every further line". The command's messages for the 13 such sources are all well-formed (`79-observe.log`).
7. **Where the runner asks for more than the specification says.** `FIXTURES.md` lists these under "Rules of the runner's own", and a compiler that fails one of them alone has not been shown to break the specification. They were found by reading each rule of the runner, and each `open:` line, against sections 6.1 to 6.3 and ADR-0010, and each rule once more for this head, with ADR-0006 and ADR-0009:
   - `check` and `build` write nothing to standard error with status 0 (decision 11, issue #127);
   - `check` and `build` write the same to all of standard error for a rejected source, and not only the same diagnostics (decision 5);
   - a line in the form of a header, with a kind of section 6.2's table, is a diagnostic, though C5 leaves the form of the other lines free (decision 13);
   - a byte of an argument that is not UTF-8 stands nowhere on standard error with status 0 or 2, in the compiler's own words either; and a line feed with the argument's text on both sides is the argument's, there too (decisions 12 and 13);
   - a `build` with status 0 leaves nothing but the output: the text says so of `check`, of the usage, of usage errors and of builds that fail, and not of one that succeeds;
   - the owner's execute bit, one of the bits that ADR-0010's C15 leaves unsettled. It is the one rule of the runner that still touches what a fixture lists as open, and `umask.case` says so in that line;
   - the 60 seconds and the 64 MiB that a process has.

   **Line 394 does not forbid what the runner asks of a rejected source beyond its first header line.** It says that "tests assert only the path, position and kind of the first header line", as ADR-0006's O5 does. On 15cde5c the runner asked three things more: (a) the second above, (b) that all of standard error be UTF-8, and (c) that no character of section 6.2's table stand there. This author asked whether "only" forbids them, and the guardian agent answered:

   > O5's "only" keeps fixtures off what is left free: "never the message text, so wording can change freely" (ADR-0006:95). It does not bar what the records make normative or have tested. (a) is O7, and "Validation" itself asks for "the same standard error". (c) is the later amendment: "How it is escaped is part of the contract." (b) has no such text: rule 1 covers paths, C5 adds arguments, and only rule 2 reaches a message.

   So (b) is taken out, and (a) and (c) stay. The sentences it quotes stand in ADR-0006 as quoted: line 95, "Validation" and "Amendment: escapes".

## Review findings and resolution
**A reviewer agent (a Claude agent, same vendor) approved f4b0370**, with five suggestions, none blocking. Its approval covers that SHA only. It read the diff, ran `checks.sh`, made the second computation above, planted eight defects of its own and measured parts of the evidence again. All five suggestions are taken, in `ca44256` and this file. **On ca680eb it requested changes**: R125-6 blocks, and R125-7 to R125-9 do not. All four are corrected:

| Finding | What was done |
| --- | --- |
| R125-1 (P2): a compiler that prints a warning passes every fixture | With status 0, anything on standard error fails a fixture of `check` or `build`. In ca680eb it failed `--help` and `-h` too, against ADR-0010; corrected in `8eed795`. Decision 11 |
| R125-2 (P2): a raw line feed and a byte that is not UTF-8, in a quoted path, are not noticed | A line feed of an argument must be escaped, and where the source has no error, a byte of an argument that is not UTF-8. Two of the three cases gained the byte `\xff`, so that each fails for either fault, and does so on this head. `FIXTURES.md` says what the runner cannot tell. Decisions 12 and 13, "Known limitations" 4 and 6 |
| R125-3 (P3): no test of the runner has a program that traps with the other message | A stand-in that traps with the message for the overflow; each message is refused where the other is expected |
| R125-4 (P3): "The CI steps have not run" was no longer true | "The checks and CI", from the log |
| R125-5 (P4): a `.vtx` beside a `.case` of its name is passed over | Refused, status 2, as a source without an expected result |
| R125-6 (P2, blocking): the rule on status 0 asserts of `--help` and `-h` what ADR-0010 lets no fixture assert | `8eed795`: both are exempt, and the runner's test is turned round. For `check` and `build` the rule stays, as the runner's own (issue #127). Decision 11 |
| R125-7 (P3): `FIXTURES.md` is not exact about the raw line feed | It names the third situation in which one is missed, and what the comparison takes and leaves out. Decision 12. No fixture is added |
| R125-8 (P4): rule 1 and C5 do not say that a diagnostic's message is UTF-8 | In 15cde5c it was called the runner's own rule. A guardian agent found that O5 does not leave room for it, and in `4989adb` it is gone. Decision 13, "Known limitations" 6 and 7 |
| R125-9 (P4): at a limit of 0 open files, 134 is of an ordinary start only | Said so in question 2 (e), in the table of limitations, in ADR-0016's rows and after them |

**ChatGPT, the other vendor, requested changes on 2db5d02** in its formal review (pull request #125, review 6577675848), for one finding:

| Finding | What was done |
| --- | --- |
| R125-GPT-1 (P2, blocking): the runner looks at the second build's status, at whether an output is there, and at its bytes, and at nothing else that it asks of the first. A second build that leaves the same bytes with mode 0644, writes to standard output, writes a warning or adds a file is PASSED. ChatGPT reproduced the four with a stand-in, and says that it has no evidence of a compiler that does any of this | Corrected in `46a9c40`, with a test for each of the four. Both builds go through one step now (`Runner._build`), so what is asked of one is asked of the other: the status, both streams, the directory, read again after the first output is taken away, and the output's kind and mode. An output that is no regular file is refused and not opened |

**The reviews' other findings since 2db5d02**, none blocking, with their dispositions on pull request #125 (comments 8262426884 and 8263521347):

| Finding | What is done |
| --- | --- |
| R125-10, R125-11 (P4): two limits of the runner that `FIXTURES.md` does not name, or not as wide as they are | VTX-037, a task of its own, which its pull request adds to the board; in `FIXTURES.md` |
| R125-12 to R125-14 (P3, P3, P4): rules of the specification without a fixture, a source path unescaped in a diagnostic of `build`, and a failed fixture that `checks.sh` can leave unnamed | VTX-037 |
| R125-15: the C library that the evidence's executable is linked with has had a security update in the distribution since | Named in question 7, the C library's rule, which waits for the owner. The recipe still gives the same file ("Which executable", and the reviewer agent's own build) |
| R125-16 to R125-18 (P4): three rules of the runner that no test holds, two cases missing from "What a pass does not show", and an output that its owner may not read, which ends the runner with a traceback | VTX-037 |
| R125-19 (P4): the evidence record did not say that the distribution's version is left out too | Said under "Missing", above |

The finding R125-GPT-1, and the correction that its review describes, are ChatGPT's. The code and the tests were written here from the review's text; ChatGPT also sent the coordinator a patch. This author did not see it or open the file it is in, and wrote the correction from the review's description alone, as the coordinator passed it on.

**Is there the same gap elsewhere?** Every place where the runner does something again, or later, was read against the first time:
- **The first output, too, was opened without a look at what it is**, before the second build. A FIFO there was reported and then kept the runner waiting for ever. Corrected with the finding, and tested.
- **The two further runs of a program that traps** go through the same function as the first run, and ask the same but for the message, which is lost there.
- **`check` and `build`** go through the same function. A rejected source is built once.
- **A command line** (`.case`) runs once, and what it builds is not built again. `FIXTURES.md` claims the second build for sources alone.
- **The set with two errors** has the same runner. **The executable's SHA-256** is taken in the same way before and after; the recipe's check is made once, and an unchanged hash carries it.

Two faults were found that hold for the first build as much as for the second. Neither is this gap, and neither is changed: "Known limitations", 4.

**On the coordinator's two rulings** the reviewer agent says: "I found no evidence against either. Line 130 decides validity, so the two depth-128 fixtures belong in the set." On ca680eb it says which two it meant, and the coordinator confirms them: that the two depth-128 fixtures stay in the set ("Known limitations" 1), and that this task adds neither a manifest of digests (decision 10) nor a test for `checks.sh` and `ci.yml` ("Known limitations" 5).

A specification guardian agent (a Claude agent, same vendor) answered the draft's three questions on `d5a25b6`: decision 3, and "Known limitations" 1 and 2 have its answers.

A specification guardian agent read the evidence at `6a34823` and reported OWNER DECISION NEEDED, for the release only, with eight corrections. Each was checked against its record and is made:
- issues #95 and #96, and the ends under a policy, are asked (questions 2 to 4);
- ADR-0011's statement is whole, and ADR-0012's words on another file at `/dev/null` are its own;
- the C library's rule is the owner's (question 7);
- the language's limits are divided into decided and open;
- the end by the command's own write is in the table (a question then, issue #122 since);
- "Second computation" says what there is and what there is not.

**A second pass over the records**, from ADR-0011, 0012 and 0014 to 0017 to the tables, found more that no row said: the wait on a FIFO; a signal and a program that does not trap, the stop under `tostop`, and core files; a symbolic link at `/dev/null` and the link `/dev/stdin` itself in secure-execution mode; that the text does not say whether a preloaded library must be allowed; and the rows that ADR-0015 decides and row 12 of ADR-0016 does not list. It also found two mistakes of this file. It gave about 6 GiB as the memory that a source at the limit needs. That is the source that makes the most code; ADR-0009 says 6 to 9 GiB, since another needs more. And it said that a descriptor open only as a path is enough for the 134 at a limit of 1 or 2 open files, where ADR-0012 asks for a closed one.

**The guardian agent's report on `57ad8c0`** (OWNER DECISION NEEDED, for the release only) had two blocking corrections and small ones. All are made: what "ship it" means, and which cases depart from which sentence; depth 128, by the ruling in "Known limitations" 1; the rows on the FIFO and on core files; the dates of the owner's answers; what is told and not asked; and ChatGPT's answers in short.

**The mutator agent's report on `6a34823`**: "Exact test commands" has its counts, before and after, and "Known limitations" 5 what it found of the checks. It reports no fault of the runner. It shows that the runner's tests would have missed many.

**The guardian agent's report on ca680eb** (OWNER DECISION NEEDED, for the release; one correction before the merge). The correction and the rest are made:
- the rule on status 0 contradicted ADR-0010, "Follow-up": decision 11, the failure message, the code's comment, `FIXTURES.md`, and the line of ADR-0010 among what fixtures may not assume;
- question 2 (a) is two, (a) and (e), so that (b) to (d) keep their letters; 5, 10, 11 and 12 ask what the owner can answer; 13 is new;
- the change of the board's acceptance is named under "Implementation and files changed";
- the run quoted above is of the newest runner.

**The guardian agent's report on 15cde5c** (OWNER DECISION NEEDED, for the release; one correction before the merge). The correction and the rest are made:
- UTF-8 is not asked of the message for a rejected source: decision 13, "Known limitations" 6 and 7, `FIXTURES.md`, and the test that asked for it, turned round. On ca680eb the guardian agent had passed the rule, and says that "For messages, that was wrong";
- the rule that a line in the form of a header is a diagnostic was missing from the runner's own. It is listed, and it is narrower: only with a kind of the table;
- question 1 has letters, each asked alone; 10 says what `CONTRIBUTING.md` invites today, and that the terms are a legal matter in (b) and (c) too; 11 names the two limits that are never lowered; 12 is three approvals; 13 says that it does not hold the release.

**One point of the coordinator's was changed.** It asked for the limit of 0 open files in question 2 (a), which is (e) now, beside the case that ADR-0016 leaves undecided. At 0 the limit is the only cause, so that end conforms, and the question says so. It is asked because the owner's words named limits 1 and 2 alone.

Found by the author before that:

- `2.2-white-space-and-comments/escape-character` had three errors, not one. Its source was corrected in `fc249da`; its expected position and kind were right and are unchanged. It was found by counting the headers of today's command: every rejected source outside `two-errors/` now gives one.
- The runner ended with a traceback when the system refused to start a built program. Two of its own tests found it before it was committed.
- The first draft left out ADR-0005's two further runs, as its brief said, and reported it. The coordinator corrected the brief, and the runs are in.
- Until `be069ab`, a run on a part of the fixtures would have read as passed. Decision 2 closes it.

## Next ready tasks and blockers
1. The owner's answers to the questions of "What must reach the owner before v0.1 is released".
2. VTX-037, the reviews' findings left open, in `tests/conformance/` and `checks.sh`.
3. VTX-036, the release. Its file is run here if its SHA-256 is another.
4. Whether to propose the ADR that amends O5, so that `two-errors/` can join the suite. It does not block v0.1's conformance.
5. Issue #123, the wording of section 3.2. It does not block v0.1.

## Owner approval if applicable
None is given or claimed here. The release gate is the owner's.
