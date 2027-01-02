# ADR-0011 — A limit on file size: what `vertex` does when a write would pass it
Status: by answer. Each answer has its own status line, so that they can be accepted one by one. X1 and X2 of the revision reviewed at `1087ea8` are withdrawn (see "Review"). Their letters are not reused, and the answers are now X3 to X6.
- X3 and X4 were proposed in pull request #56, which merged with every answer Proposed. VTX-025 puts them forward for acceptance in a pull request of their own, #57, after #56 (see "Decision evidence"). X4 is accepted only with X3. Each has its own line:
  - X3, one function, in a crate of its own, may use `unsafe`: Accepted on 2026-12-10 in pull request #57.
  - X4, the command ignores SIGXFSZ: Accepted on 2026-12-10 in pull request #57, together with X3.
- X5 and X6 are not taken, since X3 is accepted. They stay in this record, unchanged, as the fallback if the owner overrules X3, and are put forward for acceptance only then:
  - X5, what the specification says if X3 is refused: Proposed, for that case only.
  - X6, what the command does if X3 is refused: Proposed, for that case only.

Date: 2026-12-10. Proposed, and revised five times the same day: before review, to weigh option (g); after the reviews of `1087ea8`; after the reviews of `2b1ce59`, which changed X3's form and what the record says the project can claim about `unsafe`; at the coordinator's request before those reviewers saw `bbc4cba`, which changed X3's form to (iii); and after the reviews of `69c8895`, which narrowed what the record claims about `unsafe` to what a tripwire gives, and took X3 back to form (i) on the merits (see "Review"). Merged as Proposed the same day, in pull request #56, as `53d7d6b`. X3 and X4 put forward for acceptance the same day by VTX-025, in pull request #57, and revised the same day after the reports on `e85f2f1`, their lines above saying whether and when they were accepted. Implemented the same day by VTX-025's third step, "Follow-up" (c), whose change to this record also makes the corrections that the reports on `1c1f464` and on pull request #59 asked of it, and those the coordinator asked for (see "Review").
Authors: Claude (Claude Code; implementer agent; task VTX-025)
Reviewers: a Claude specification guardian agent and a Claude reviewer agent. Both are same-vendor agent reviews, not independent ones.
- At `1087ea8`, `2b1ce59` and `69c8895`: what each found, and what each revision changed for it, is under "Review".
- At `192061e`, on pull request #56, which merged as `53d7d6b` with every answer Proposed: the guardian found the change routine and had no objection to merging as Proposed, with M2 to M5 and three requirements on L4 as conditions on X3's acceptance; the reviewer approved with nonblocking suggestions, M1 to M3 on the record and I1 to I3 for the implementing step. The revision that puts X3 and X4 forward makes each of them (see "Review").
- At `e85f2f1`, on pull request #57, which puts X3 and X4 forward: the guardian found that X3 may be accepted at a head that fixes C1 to C3, text only, with no change of substance, and X4 right as written, with conditions on the later steps; the reviewer approved with nonblocking suggestions, N1 to N6. The revision after it makes each of them (see "Review").
- The revision that says X3 and X4 are accepted merges only with the guardian's report and the reviewer agent's approval of its exact head, on that pull request.
Decision authority (owner or delegated agents): the coordinator, under GOVERNANCE.md ("Delegated engineering authority"), by the procedure of `.claude/skills/vertex-rfc/SKILL.md`.
- X3 relaxes the project's rule against `unsafe` for one function, in a crate of its own, and adds rules for the workspace's sources that bind other tasks' modules (see "Amendments"). It leaves the language's meaning alone. It is the first row: a specification guardian's report, a reviewer agent's approval, and a report to the owner, who may overrule it. The guardian of `2b1ce59` holds that row required, since the ban is a boundary around code that reads untrusted input, and that X3 is the coordinator's to accept with the owner told, not the owner's alone. The rule is also written in two files of the harness, outside this task's paths; that guardian finds changing them is not a change of governance (see "Follow-up" 5). The guardian of `192061e` finds the check's rules for the whole workspace a first-row decision with the owner told, with no RFC of their own needed (its M3).
- X4 adds no specification text. Under either reading of what the accepted text says for `build` and `--help`, the outcome X4 produces is the accepted one, and for standard error it is what C13 requires. It is the second row: a specification guardian's verdict that it leaves the meaning alone, and a reviewer agent's approval. It is accepted only with X3.
- X5 adds specification text, qualifies every status of sections 6.1 and 6.3, and withdraws C13's guarantee under a limit on file size. It is the first row, with a report to the owner, who may overrule it. It is put forward only for the case that X3 is refused, which, with X3 accepted, means overruled by the owner.
- X6 adds no specification text beyond X5's. It is the second row, and is put forward only with X5.
- The first-row answers, X3 and X5, stay in this record by the coordinator's decision. The procedure is the same as for a separate RFC.
- The guardian of `e85f2f1` finds that the two harness lines that state the rule are not governance. They are not the charter, which is `AGENTS.md` (`CLAUDE.md` line 3), nor the review protocol, which is `CODE_REVIEW.md`. Under `.claude/README.md` line 72 ("A change here is a pull request like any other, with a reviewer's verdict"), changing them is the coordinator's, by a reviewed pull request ("Follow-up" 5).

Decision evidence (PR and reviewed SHA):
- The record as proposed: pull request #56, with both agents' reports on `1087ea8`, `2b1ce59`, `69c8895` and `192061e`. It merged as `53d7d6b`, the squash of `192061e`.
- The acceptance of X3 and X4, put forward by VTX-025 after pull request #56 merged: pull request #57, with both agents' reports on `e85f2f1` and on the head that merges. X3's and X4's lines in the header and their status lines say whether each was accepted.
- The implementation of X3 and X4, VTX-025's third step ("Follow-up" (c)): pull request #61, merged as `82946d1` (squash of `6f3fe21`), with the agents' reports on `f994de2`, `190bf2a`, `6be7420`, `a156f5c`, `786abad` and `6f3fe21`.

Supersedes: none. Once accepted, and not before:
- X3 amends VTX-003's decision 3, under which the workspace forbids `unsafe`, for one new crate, and qualifies ADR-0010's requirement 6 ("as the compiler must be"). It also adds a third package, for its lint table and not for an interface, which `docs/architecture/compiler.md` does not foresee ("split crates only when interfaces justify it"; see "Amendments").
- X4 makes this command give the accepted statuses under either reading of ADR-0010's open question "a limit on file size". It does not choose a reading for any other compiler.
- X5 would amend ADR-0010 C2, C4, C8, C9, C13, C17 and C18, ADR-0006 O6 and O7, and ADR-0009 Z4 (see "Amendments").

None of these records is edited.

## Question
Under a limit on the size of the files a process may write (`ulimit -f`, `RLIMIT_FSIZE`), a write past the limit ends the `vertex` command when the signal SIGXFSZ is at its default. The command then exits with none of the statuses of section 6.3. What should the command do about it, and what, if anything, should the specification say?

## Context
ADR-0010 left this open ("Open question: a limit on file size") and named a task of its own for it, VTX-025. The cases were found by:
- the guardian of ADR-0010: `build` under `ulimit -f 0`;
- its reviewer: `build` under `ulimit -f 1`;
- the guardian of pull request #53: `vertex --help >file` under `ulimit -f 0`.

**How it was observed.**
- **The build.** The command was built in the task's worktree at `cc85c8b`, whose code is `main` at `ef2e40a`, with `orchestration/capped cargo build --locked -p vertex-cli` (debug profile).
- **The toolchain.** Rust 1.100.1, the one CI pins (`RUST_TOOLCHAIN` in `.github/workflows/ci.yml`; the repository has no `rust-toolchain.toml`).
- **The host.** Linux 7.0.0-43, x86-64. Every run was as an ordinary user (uid 1000), on `tmpfs`, with umask 002. `/bin/sh` is dash; bash is 5.3.9.
- **The runs.** Every run of the command, and of every prototype below, went through `orchestration/capped`, from shell scripts in a scratch directory outside the repository. The outputs quoted here are what those runs printed, and the handoff of VTX-025 lists the scripts and their outputs.

**What `capped` does to the case.** It sets `ulimit -v` and, where systemd can make a user scope, a memory limit on a cgroup, and it runs the command under `nice` and `timeout` (uutils 0.10.0). It sets no limit on file size.
- Inside it the limit is unlimited and SIGXFSZ is at its default. A `grep` run inside reads `SigIgn: 0000000000000000` and `Max file size unlimited unlimited`.
- Ignored dispositions are inherited across `fork` and `exec`, so no process above it ignores the signal.
- Each limit below was set by a shell inside `capped`.

**The sizes.** `examples/factorial.vtx` builds to a 739-byte executable, and the usage of `--help` is 70 bytes.
- dash's `ulimit -f` counts 512-byte blocks, so `ulimit -f 1` allows 512 bytes, and `ulimit -f 2` is the first limit of dash that lets the executable through.
- bash's counts 1,024-byte blocks, so its `ulimit -f 1` allows 1,024 bytes.
- `prlimit --fsize=N` sets a limit of N bytes.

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

The line "File size limit exceeded" is the shell's, and the command writes nothing: it is gone.
- dash writes the line to the descriptor 2 of the command it ran, since it makes the command's redirections in itself.
- bash writes `bash: line 5: <pid> File size limit exceeded   <command>` to its own descriptor 2.
- dash and bash report the status as 153, which is 128 plus 25, the number of SIGXFSZ on this host. The reviewer of `1087ea8` saw zsh do the same, and recalls, without checking, that ksh93 reports 256 plus the number. POSIX asks only for a status above 128 (the reviewer's reading, not checked here).

**The mechanism**, traced with `strace` under dash's `ulimit -f 1`:

```text
openat(AT_FDCWD, "./.vertex-1272059-1a74290372dc3a0d.tmp", O_WRONLY|O_CREAT|O_EXCL|O_CLOEXEC, 0777) = 3
write(3, "\177ELF\2\1\1\0"..., 739) = 512
write(3, "]\303L\215\5\210\0\0"..., 227) = -1 EFBIG (File too large)
--- SIGXFSZ {si_signo=SIGXFSZ, si_code=SI_USER, si_pid=1272059, si_uid=1000} ---
+++ killed by SIGXFSZ +++
```

- A write that starts below the limit and would pass it is cut short at the limit, with no signal.
- The next write starts at the limit. It fails with `EFBIG` and raises SIGXFSZ, and SIGXFSZ's default action ends the process. The command's `write_all` makes that second write.
- With SIGXFSZ ignored, the same `write` returns `EFBIG`. The command reports it, removes the temporary file and exits 2, as section 6.3 says.
- In the same trace, the runtime's only `rt_sigaction` for SIGPIPE or SIGXFSZ sets SIGPIPE to `SIG_IGN`.

**A blocked SIGXFSZ** gives the "ignored" column too. That was run by the reviewer of `2b1ce59`, not by me: with the signal blocked in the parent (`pthread_sigmask`) before the command starts, today's command gave the "ignored" column in all 14 limited cases the reviewer ran (`build` under 0, 512 and 738 bytes, `--help` and `-h`, a usage cut at 69 bytes, append, offset 0, and standard error), and (a1) gave the same.

### Every other write that the limit reaches
The command writes regular files in three places: the temporary file of `build`, standard output for `--help` and `-h`, and standard error. Reading the source is not limited.

The table is under limit 0 unless the row says otherwise, with dash and bash alike. With the default, the status is 153 and the process was ended by SIGXFSZ (signal 25):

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
- **Standard error** is reached whenever it is a regular file. `check`, `build` and a usage error are then ended by SIGXFSZ, and section 6.3 (C13) says "The status does not depend on whether standard error can be written."
- **Pipes, FIFOs and `/dev/null` are not limited.** Only regular files were seen to be. The reviewer of `1087ea8` found that `exec vertex --help >&-` under `ulimit -f 0` gives 0, because the runtime puts `/dev/null` on a closed descriptor 1. So C2's case of a closed standard output does not meet the limit.
- **The limit is on the position a write starts at, not on the size of the file.**
  - A file opened for appending, or at an offset, at or past the limit ends the process at its first write, however short.
  - A file larger than the limit, written at offset 0, is not stopped.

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
- **What it holds depends on the limit.**
  - Under limit 0 it is empty, and `file` says "empty".
  - Otherwise it holds the first bytes of the executable. `file` describes the 512-byte one as it describes `prog`: "ELF 64-bit LSB executable, x86-64, version 1 (SYSV), statically linked, no section header".
- **Only its name tells it apart**: `.vertex-<process>-<16 hexadecimal digits>.tmp`, hidden from `ls` by its leading dot. C10 of ADR-0010 makes that name not normative.
- **A later build does nothing with it.** It makes a new name with `O_CREAT|O_EXCL`, neither reusing nor removing a leftover, so each build that is ended leaves one more. Each is at most the limit's size.
- The leftover was not run.

### What the accepted text says
- **Section 6.1 (O2):** "The output path therefore names either what it named before the build or the complete executable, however the compiler process ends", and "if a signal ends the process, a temporary file may remain". Both hold in every case above.
- **Section 6.3, row 2:** status 2 for "an output that cannot be written" and for "the usage of `--help` or `-h` when it cannot be written". The last sentence of section 6.3: "Any other failure to read the source or to write the output that the operating system reports to the compiler, such as a full disk or a quota, is status 2."
- **Section 6.1, C2:** `--help` and `-h` "exit with status 0, or with status 2 if the usage cannot be written".
- **Section 6.3, C13:** "The status does not depend on whether standard error can be written."

**For standard error, the text decides, and today's command departs from it.**
- C13's sentence has no exception, and C12, the only sentence on limits, names memory, time, threads and processes, not the size of a file.
- ADR-0010 weighed letting a process die by a signal when it writes to standard error, as C13's option (c) for SIGPIPE, and rejected it because "the shell sees 141, which is not one of the four statuses".
- So each 153 in the second table for `check`, `build` or a usage error with standard error a file departs from accepted text. Any answer that lets the process be ended there withdraws a guarantee that C13 gives today. It does not fill a gap.

**For the output of `build` and the usage, two readings remain open**, as ADR-0010's open question says:
- **It has departed.** Row 2 and C2 say what the compiler exits with. SIGXFSZ can be prevented by the compiler itself, as the Rust runtime prevents SIGPIPE.
- **The case is outside them.** O2 expects that "a signal ends the process", and the statuses say how the compiler exits when it exits. SIGXFSZ ends it before the operating system "reports" anything to it, so the last sentence of section 6.3 does not reach the case either.

Nothing in the text chooses between those two. Under either reading, nothing here damages an output, and no status 0 or 1 is given for an output or a usage that was not written.

### Where the rule against `unsafe` comes from
Searched for in `AGENTS.md`, `GOVERNANCE.md`, `PILLARS.md`, `START_HERE.md`, `PROJECT.md`, `ROADMAP.md`, `CODE_REVIEW.md`, `docs/architecture/`, `docs/decisions/`, `docs/handoffs/`, `.claude/` and the root `Cargo.toml`:
- **The root `Cargo.toml`** sets `unsafe_code = "forbid"` in `[workspace.lints.rust]`, and every crate takes the workspace's lints (`[lints] workspace = true`).
- **VTX-003's handoff, decision 3**, made it: "`unsafe_code = "forbid"` for the workspace | Nothing in v0.1 needs `unsafe`; tests run generated programs as child processes | A later need for `unsafe` is a reviewed change to the root `Cargo.toml`". That handoff says "Merging it accepts them", and it merged in pull request #11. So the rule is an accepted decision of that task. It is not an ADR or a rule of the charter.
- **ADR-0010, requirement 6**, says "Each answer can be built with the standard library alone and without `unsafe`, as the compiler must be." That is a requirement of ADR-0010's answers, and it restates the rule rather than making it. ADR-0008 calls `unsafe` "excluded so far".
- **The harness** briefs agents with it: `.claude/skills/vertex-task/SKILL.md` ("No external crates, no `unsafe`") and `.claude/agents/vertex-implementer.md` ("`unsafe` forbidden").
- **The charter does not have the rule, but bears on how `unsafe` is used.** `AGENTS.md` says "Document unsafe assumptions" and "Avoid unnecessary external dependencies, but prefer mature audited components where warranted". `PILLARS.md` line 17 ends: "Prefer audited dependencies over unsafe reinvention." `GOVERNANCE.md` and `START_HERE.md` do not mention `unsafe`. `docs/architecture/platform.md` lists "FFI and unsafe rules" as future scope of the runtime.
- **"No external crates"** is written in the harness (`.claude/skills/vertex-task/SKILL.md`), and the workspace has none.

### What `forbid` checks today, and what it does not
Each crate takes the workspace's `unsafe_code = "forbid"`. Probed on scratch copies of today's workspace:
- **It refuses `unsafe` written in a crate's own code**, and no attribute in the crate can lower it: `allow`, `expect` and `cfg_attr` each give "error[E0453]: … incompatible with previous forbid". `RUSTFLAGS="-A unsafe_code"` does not lower it either: a stray `unsafe` block in `tools/cli/src/lib.rs` was refused.
- **`RUSTFLAGS="--cap-lints=allow"` or `"--cap-lints=warn"` does lower it.** The same stray block then compiled (exit 0), with no message or with a warning. `RUSTFLAGS="--force-warn unsafe_code"` does not: a stray block in `compiler/lib.rs` was refused. Cargo passes the table's level as `--forbid=unsafe_code`, before `RUSTFLAGS` on rustc's command line (`cargo check -v`).
- **It does not reach doctests.** Each code block of a doc comment that rustdoc compiles is a crate of its own, outside the package's lint table. A doctest holding an `unsafe` block, added to `tools/cli/src/lib.rs` on a scratch copy, passed `cargo test --doc`. Today the workspace has no doctest that compiles: every code block in its doc comments is marked `text`.
- **It does not fire on the expansion of a macro defined in another crate.** The reviewer of `2b1ce59` added to `compiler/lib.rs` a `macro_rules!` whose expansion is an `unsafe` block, used it from `tools/cli/src/lib.rs` with `forbid` everywhere, and it compiled and ran. Inside one crate, the lint does fire on a local macro's expansion (that reviewer's probe 17).
- **It does not see `global_asm!` reached through a re-export and another crate's macro.** This is the reviewer of `69c8895`'s probe a01:
  - `compiler/lib.rs` re-exports `core::arch::global_asm` under another name, and exports a macro that uses it to put a function in `.init_array`;
  - `tools/cli/src/lib.rs` invokes that macro.

  I ran it on today's sources, with today's lint tables, through `capped`. `cargo fmt --check`, `cargo clippy --workspace --all-targets -- -D warnings` and `RUSTDOCFLAGS="-D warnings" cargo doc` each exit 0. The command builds, and `vertex --help` exits 42 before `main`.
- **It cannot see code that holds no `unsafe` at all**, such as an object file a linker argument (`-C link-arg`) brings in. This record argued it without running it. The reviewer agent of pull request #60, at `ff91a0c`, ran it: a crate under `forbid` with no `unsafe` keyword, built with `-C link-arg=evil.o` (an object whose C constructor calls `_exit(42)`), exits 42 before `main`, and 0 without the flag. The run is that agent's, not this record's author's.

So "the project has no `unsafe` anywhere, and the compiler checks it" is not true today. `forbid` is a tripwire against `unsafe` that nobody meant or nobody read, in a crate's own code. It is not a proof that the program holds no other `unsafe`. What stands against a deliberate route today is review. What is true today:
- every crate forbids `unsafe_code`, and the compiler applies it against attributes and `-A` to the code each crate writes itself, doctests apart;
- the workspace's Rust sources hold the word `unsafe` only in three comments, and no `unsafe_code` attribute, `asm!` or `global_asm!` (read by the stand-in described under (a1));
- rustdoc compiles no doctest of the workspace. That is the reviewer of `192061e`'s count, 0 doctests compiled, not the stand-in's: the stand-in does not look for the kinds of block a06 to a09 use;
- nothing checks the sources as a whole, so the macro route, an alias, a doctest, `--cap-lints` and linker arguments are seen by no check.

### What other compilers do
Run here under dash's `ulimit -f`, each over an existing output `prog`, with `TMPDIR` in the case's directory:

| Compiler | Limit | SIGXFSZ default | SIGXFSZ ignored |
| --- | --- | --- | --- |
| gcc 15.2.0 | 0 and 1 | cc1 ended; the driver writes "gcc: internal compiler error: File size limit exceeded signal terminated program cc1" and exits 4; `prog` unchanged; nothing left | cc1 reports "error closing …/cc….s: File too large", exits 1; `prog` unchanged |
| gcc 15.2.0 with GNU ld 2.46 | 8 (4 KiB) | ld ended; "collect2: fatal error: ld terminated with signal 25 [File size limit exceeded]", exit 1; **`prog` replaced by 848 bytes of partial output** | "final link failed: File too large", exit 1; **`prog` gone** |
| rustc 1.100.1 | 0, 1 and 8 | rustc itself ended, 153; `prog` unchanged; its object file `prog.hello.<hash>-cgu.0.rcgu.o` left beside it, cut at the limit | "rustc-LLVM ERROR: IO failure on output stream: File too large", exit 101; the object file left |

- gcc's driver survives only because the processes that write are its children, which is the idea of option (g) below.
- Neither compiler ignores the signal in the process that writes.
- GNU ld destroys the previous output under the limit. O2 forbids `vertex` to do that, and it does not.

### A related case, now VTX-028: the generated program's trap
A program built by `vertex` that traps writes its message to descriptor 2 and exits 70. Section 5.2 (ADR-0005 T1) calls the status "the guarantee". Its trap blocks SIGPIPE, and nothing else. `return 1 / 0`, built and run:
- with no limit and `2>file`: 70;
- under `ulimit -f 0` with `2>file`, SIGXFSZ default: **153**, ended by the signal at its `write`;
- the same with SIGXFSZ ignored: 70;
- with standard error a pipe: 70.

That is section 5.2 and code generation, outside VTX-025's paths. The coordinator has added it to the board as VTX-028, and this record decides nothing about it. No text proposed here reaches section 5.2.

Since this record was written, ADR-0014's Y1, accepted in pull request #111 (`54e2c4c`), amends section 5.2 and ADR-0005 T1: a trap blocks SIGPIPE and SIGXFSZ with one `rt_sigprocmask`, and its status is 70 under a limit on file size as well. The generated trap does so since pull request #115 (`fad7ad5`), VTX-028's third step. Section 5.2's wording changed at #111 (`54e2c4c`) and the generated trap at #115 (`fad7ad5`); the paragraph and the list above describe both as they were before.

## Requirements
1. **O2 holds in every case.** The output path names what it named before or the complete executable. It already does, and every option must keep it.
2. **No status 0 or 1 for an output or usage not completely written. For standard error, the status describes the source**, as C13 says today.
3. **The command is built with the standard library alone. `unsafe` is forbidden** by the rule set out above.
   - (a1) needs one exception to that rule, and only X3 can grant it. The options below were weighed without assuming the exception: (a1) as needing it, and every other option as not needing it. X3 grants it, accepted in pull request #57.
   - Whatever form the exception takes, the record says what the project can and cannot claim about `unsafe` afterwards, and compares it with what is true today.
   - No external crate is used by any option.
   - Linux x86-64 is the only target (section 6.2: "On Linux, the only target of this version").
4. **Where the specification leaves a case open, it says so** (ADR-0010, requirement 1). The record states what that leaves for a user of v0.1, for VTX-011 to carry into the evidence for the release gate.
5. **Nothing the limit allows is refused.** No status 2 is given for a write that would have fitted, and no status 2 that the operating system did not report: C18 shows that a second-row answer may not add one.
6. **No measurable cost to an ordinary `check` or `build`.** "Ordinary" means with no limit on file size. "Measurable" means a difference larger than the spread of 500 starts of the debug build, repeated, which in these runs was about ±13 ms over 500, or ±0.03 ms for each start.

## Options
Each is weighed against the ordered priorities of `PILLARS.md`: security and correctness, performance, developer experience, reliability and maintainability, independence. Every prototype was built outside the repository, run through `orchestration/capped`, and is listed in the handoff. The statement under "Limitation it leaves" is what a user of v0.1 would be told if that option were the answer.

### (a) The command ignores SIGXFSZ
With the signal ignored, every case above takes the "ignored" column:
- `build` and `--help` give 2 with their lines;
- standard error loses what it cannot write and keeps the status;
- no temporary file is left.

That is what sections 6.1 and 6.3 already say, so no specification text is needed. The question is how.

**The installed standard library has no way to set a signal's disposition.** Neither `rust-docs` nor `rust-src` is installed with the toolchain (`rustup doc --path --std`: "`rust-docs` not installed"). So the toolchain's own `rustdoc` rendered every public item of `std::process`, `std::os::unix`, `std::os::linux`, `std::os::fd`, `std::io`, `std::fs`, `std::env`, `std::panic` and `std::thread` from the installed library's metadata, 286 pages. In them:
- Of `std::os::unix::process::CommandExt`'s methods, only `pre_exec` and the deprecated `before_exec` run code where a disposition could be set, and both are `unsafe fn`.
- `ChildExt::send_signal` sends a signal and is nightly-only.
- Nothing else sets, ignores or blocks a signal: every other mention of a signal reads an exit status or describes one.

#### (a1) One call to the C library's `signal`, first in `main`
**What it is.** One function, called first in `main` of the `vertex` binary. As the public function of a crate of its own, form (i) below, it reads:

```rust
/// Ignores SIGXFSZ, as the Rust runtime ignores SIGPIPE before `main` (ADR-0011).
#[cfg(all(target_os = "linux", target_arch = "x86_64"))]
#[allow(unsafe_code)]
pub fn ignore_file_size_signal() {
    use std::ffi::c_int;
    /// SIGXFSZ on Linux x86-64.
    const SIGXFSZ: c_int = 25;
    /// `SIG_IGN`: the handler 1.
    const SIG_IGN: usize = 1;
    unsafe extern "C" {
        /// The C library's `signal`, which the standard library already links.
        fn signal(signum: c_int, handler: usize) -> usize;
    }
    // SAFETY: see "Why it is sound".
    let _ = unsafe { signal(SIGXFSZ, SIG_IGN) };
}

/// Elsewhere it does nothing: the constants above are Linux x86-64's.
#[cfg(not(all(target_os = "linux", target_arch = "x86_64")))]
pub fn ignore_file_size_signal() {}
```

and `fn main() -> ExitCode { vertex_xfsz::ignore_file_size_signal(); … }`, before `vertex_cli::run`. That is form (i), the form X3 takes. In form (iii), the same two definitions without `pub` follow `main` in `tools/cli/src/main.rs`, and `main` begins `ignore_file_size_signal();`. The comments are shortened here from the scratch copies', whose code is otherwise the same.

**Three forms.** A crate that takes the workspace's lints cannot allow `unsafe` anywhere, since `forbid` cannot be overridden in it. Cargo does not let `[lints] workspace = true` be mixed with a lint of the crate's own. So the exception needs a crate with a lint table of its own, and there are three ways to have one:
- **(i) A crate of its own, `vertex-xfsz`, at `tools/cli/xfsz/`** (X3's form, as at `bbc4cba`).
  - Its `Cargo.toml` has `[lints.rust]` with `unsafe_code = "deny"` and `missing_docs = "warn"`, and `[lints.clippy]` with the workspace's six clippy lints, each as the workspace sets it. Its `src/lib.rs` is the function above and nothing else.
  - `tools/cli/Cargo.toml` gains `vertex-xfsz = { path = "xfsz" }` and keeps `[lints] workspace = true`. So the command's library and its binary, `main.rs`, keep `forbid`, and so does the compiler.
  - Cargo makes a path dependency inside the workspace's directory a member by itself. On the scratch copy `cargo metadata` listed three members, and the root `Cargo.toml` was unchanged.
  - **`Cargo.lock` changes**: one `[[package]]` entry for `vertex-xfsz` and one line in `vertex-cli`'s dependencies, five lines added. `cargo build --locked` refuses until it is updated ("cannot update the lock file … because --locked was passed"). `Cargo.lock` is a root file, outside VTX-025's `allowed_paths`.
  - **The repository's rule for that.** `.claude/skills/vertex-next/SKILL.md` says "A task that cannot be done inside its `allowed_paths` needs its own reviewed pull request that changes the paths, before the code". `GOVERNANCE.md` says "Other scope changes require review".
  - So this form needs a reviewed pull request of its own that adds `Cargo.lock` to VTX-025's `allowed_paths`, before the code. The coordinator has said it will make no change to this task's paths without telling the owner first.
- **(ii) The command's own table** (this record's form at `2b1ce59`), inside the task's paths. `tools/cli/Cargo.toml` replaces `[lints] workspace = true` by the same table with `unsafe_code = "deny"`. `tools/cli/src/lib.rs` adds `#![forbid(unsafe_code)]`, which keeps the library at `forbid`. The function lives in `main.rs`. The binary, and the package's tests and examples, are left at `deny`. `Cargo.lock` and the root `Cargo.toml` are unchanged.
- **(iii) The command's own table, and `forbid` at every other crate root of the package** (X3's form at `48ab4e0`), inside the task's paths.
  - As in (ii), `tools/cli/Cargo.toml` has the workspace's table with `unsafe_code = "deny"`, and the function is in `main.rs`.
  - Every other crate root of the package opens with `#![forbid(unsafe_code)]`, after its inner doc comments: `src/lib.rs` and each of the fifteen files directly in `tools/cli/tests/`. The package has no example, bench or other binary. `tests/common/mod.rs` is a module that the test files include, not a crate root.
  - So `main.rs` is the one crate of the workspace at `deny`, and the test pins it whole: `main` and the function, 44 lines on the scratch copy. `Cargo.lock` and the root `Cargo.toml` are unchanged.

**Checked on scratch copies of the workspace**, outside the repository, through `capped`:
- **All three forms build and pass.** `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets --locked -- -D warnings`, `RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps --locked` and `cargo test --locked -p vertex-cli` each exit 0, with every existing test of the command passing. Form (ii) was checked with and without `#![forbid(unsafe_code)]` in `lib.rs`. For form (iii), the eighteen test targets of `vertex-cli` passed (the library, the binary, the fifteen test files and the doctests), and `Cargo.lock` was unchanged. The reviewer of `2b1ce59` also ran the whole workspace's tests on form (ii) with the `cfg` guard.
- **Every form's binary has today's 81 undefined dynamic symbols.** Forms (i) and (iii) each gave 2, 2, 2, 1 and 2 for `build` under `ulimit -f 0` and `1`, `--help >usage.txt`, `check bad.vtx 2>err` and `frob 2>err` under limit 0. Each left no temporary file, and built the 739-byte executable with no limit.
- **In form (i), `main.rs` refuses every route the reviewer of `2b1ce59` found open in form (ii).** Each was refused by `cargo check`:
  - a stray `unsafe` block;
  - a second `#[allow(unsafe_code)]` ("error[E0453]: allow(unsafe_code) incompatible with previous forbid");
  - `#[expect(unsafe_code)]` on a function, and on a module holding `global_asm!` ("error[E0453]: expect(unsafe_code) incompatible with previous forbid");
  - an inner `#![allow(unsafe_code)]` with a stray block, and `#[cfg_attr(all(), allow(unsafe_code))]` (E0453 each);
  - a stray block under `RUSTFLAGS="-A unsafe_code"`.
- **In form (ii), `main.rs` is at `deny`, and the reviewer of `2b1ce59` showed what that gives up.** Each of these compiled there:
  - a second `#[allow(unsafe_code)]`, an `#[expect(unsafe_code)]`, an inner `#![allow(unsafe_code)]`, and `#[cfg_attr(all(), allow(unsafe_code))]`;
  - `#[expect(unsafe_code)]` on a module holding `global_asm!` that puts a function in `.init_array`. That binary exited 42 before `main`, with no `unsafe` keyword added to the sources;
  - a stray `unsafe` block under `RUSTFLAGS="-A unsafe_code"`, which Cargo configuration could set as well (expected, not run).

  In `lib.rs`, `#![forbid(unsafe_code)]` still refused a second allowance (E0453).
- **In form (iii), an inner `#![forbid(unsafe_code)]` was as strong as the table's `forbid` against every route written in the sources.** Each was tried with `cargo check --all-targets`, in `lib.rs` and in `tests/help.rs` alike, and each was refused:
  - a stray `unsafe` block;
  - a second `#[allow(unsafe_code)]`, `#[expect(unsafe_code)]` on a module holding `global_asm!`, an inner `#![allow(unsafe_code)]` after the `forbid`, and `#[cfg_attr(all(), allow(unsafe_code))]` (E0453 each);
  - an inner `allow`, or an inner `cfg_attr` allowance, placed before the `forbid`, with a stray block: the `forbid` then overrides it, and the block was refused;
  - a stray block under `RUSTFLAGS="-A unsafe_code"`.

  A stray block in `tests/common/mod.rs` was refused too: that module is compiled inside each test crate that includes it, under that crate's `forbid`.
- **One build flag lowers the inner attribute and not the table.** Under `RUSTFLAGS="--force-warn unsafe_code"`, a stray block in `lib.rs` compiled with a warning (exit 0), while the same block in `compiler/lib.rs`, under the table, was refused (exit 101). `--cap-lints=allow` and `--cap-lints=warn` lowered both. Why a command-line `--forbid` holds against `--force-warn` and an inner attribute does not was observed, not looked into.
  - **A `.cargo/config.toml` written in the repository can carry that flag.** The reviewer of `69c8895` showed it: a stray block in `lib.rs` compiled with a warning (a12), and the same block in `compiler/lib.rs` was refused (a12b).
  - The check's item 3 refuses such a file, so in form (iii) that route is closed by the test, not by the compiler.
- **In every form, the one crate at `deny` can be lowered the same ways.** In form (iii), `main.rs` has the same table as in (ii). I did not rerun the reviewer's routes there; the reviewer of `69c8895` did, probes 06, 07, 13, 20 and `-A`, and each compiled and the pin caught each. In form (i) the reviewer of `192061e` lowered `vertex-xfsz` by an allowance and by `-A`, and the pin caught each (its e12 to e14). In form (i) that crate holds only the pinned function, and in form (iii) only `main` and the function, so anything added to it changes the text the check compares (below). In form (ii) only the function is pinned.

**Why it is sound.**
- **The declaration matches the C function.** C's `sighandler_t signal(int, sighandler_t)` takes and returns a pointer-sized handler. The `libc` crate, 0.2.191 in the local registry, declares it as `pub fn signal(signum: c_int, handler: sighandler_t) -> sighandler_t` with `pub type sighandler_t = size_t`, and `SIG_IGN` as `1`. `usize` is `size_t` on Linux x86-64.
- **No code of ours runs in a signal context.** The arguments are constants. `SIG_IGN` installs no handler, no memory is passed or returned, and the result is an integer that is discarded.
- **It runs while the process has one thread, and before any write.** POSIX leaves `signal`'s effect in a process with several threads unspecified. The Rust runtime starts no thread before `main`, and `vertex_cli::run` starts the worker thread later. Nothing is written before `main`. This holds only while the call is the first thing `main` does. In form (iii) the pin of all of `main.rs` kept it there. In form (i) nothing in the crate pins it, so test 16 checks it ("Follow-up" 2; the reviewer of `e85f2f1`'s N4).
- **It cannot fail.** For a valid signal number other than SIGKILL and SIGSTOP, `signal` does not return `SIG_ERR`. If it did, the command would be as it is today.
- **It links nothing new.** Today's binary already imports `signal@GLIBC_2.2.5` and `sigaction@GLIBC_2.2.5` (`nm -D`): the standard library calls `signal` for SIGPIPE. The binary with (a1) has the same 81 undefined dynamic symbols as today's.
- **What it changes besides the writes.**
  - An ignored disposition is inherited by any process the command starts. The command starts none: the only uses of `std::process::Command` are in the compiler's tests, under `#[cfg(all(test, unix))]` and `#[cfg(test)]`.
  - A SIGXFSZ sent by another process is ignored too. A `check` of a FIFO, which waits for a writer, was sent `kill -XFSZ`: today's command was ended (153), and (a1)'s ignored it and finished with status 0 once the source was written. No text governs a signal sent from outside.
- **The constants are Linux x86-64's.** On this host SIGXFSZ is 25: `strace` names it, and 153 is 128 plus 25. The function is compiled only for `target_os = "linux"` and `target_arch = "x86_64"`, and does nothing elsewhere. The scratch copies of forms (i) and (iii), and the reviewer's build of form (ii), had that guard; the first prototype did not.

**A declaration written here, or the `libc` crate.** `PILLARS.md` asks to "Prefer audited dependencies over unsafe reinvention", and the `extern` declaration and the two constants are a small reinvention of what the `libc` crate provides. Weighed:
- **What the crate would buy**: the declaration and the constants maintained upstream for every target. Version 0.2.191's are the ones written here: `signal(signum: c_int, handler: sighandler_t) -> sighandler_t` with `sighandler_t = size_t`, and `SIG_IGN` equal to 1.
- **What it would not buy**: the call stays `unsafe`. Its `signal` is declared in a plain `extern "C"` block, so calling it needs an `unsafe` block, and the exception of X3 is needed all the same.
- **What it would cost**:
  - it would be the workspace's first external crate, against the harness's "No external crates" and `PILLARS.md`'s fifth pillar ("minimal unnecessary dependencies");
  - it adds a crate from a registry to `Cargo.lock`, with what that means for offline builds and for "dependency integrity" (first pillar);
  - it runs a build script of its own at build time (`build = "build.rs"` in its manifest).
- **The choice here**: the declaration is written here, for three items that are checked against `libc`'s own source and that the check below pins byte for byte. The owner is told that this goes against the letter of `PILLARS.md` line 17 (X3, "What the owner is told").

**What `forbid` and the check are, and what the project can claim about `unsafe`.**

Both are tripwires against an addition that nobody meant or nobody read.
- **`forbid`** is what the compiler looks at in one crate's own code.
- **The check** is a list of spellings.

Neither proves that the sources hold no other `unsafe`. Rust has more ways to reach code than either names, and each round of review has found another: another crate's macro (H1), a doctest (found by this record), and an alias of `global_asm!`, an alias of `include!` and `path` inside `cfg_attr` (the reviewer of `69c8895`'s a01 to a03). a01 gets past today's `forbid` and every check the project runs (Context). Pull request #61, which wrote the test, found more: an attribute that a macro assembles from its arguments and a `[workspace]` below the root (the guardian of `190bf2a`); then four inputs that one reviewer agent found in one review, each passing the test and every other check, after two mutation checks and a second computation of the test's verdicts had passed it (the reviewer of `6be7420`'s R61-1 to R61-4); then two more of that kind in the implementing step's own survey; then one more of the same kind, found by the reviewer after the survey, which had therefore not exhausted its kind, and a toolchain file, which nobody ran end to end (the reviewer of `a156f5c`'s R61-7 and R61-8); and, from the implementing step, a dependency on a registry or a git repository (the survey's m20) and a build output tracked under the root's `target/` (round five). The four, the two, the one and the toolchain file are now refused; the first two and the last two are named below as not stopped. After it merged, a reviewer agent found that a Cargo configuration could switch off the test's refusal of that configuration, that a toolchain file could put another program in Cargo's place, and that a manifest could stop the test being run ("What happens when the test is not run", below); the harness now checks for each. Adding spellings will not end the list. What stands against a deliberate route is review, today and after X3.

The compiler alone cannot pin the exception in any form:
- in form (i), it applies `forbid` in every crate but one;
- in form (iii), it does too, as long as each crate root of the package other than `main.rs` opens with the attribute;
- in form (ii), it applies nothing in `main.rs` that an attribute or a flag cannot lower.

So the exception is pinned by a test in `tools/cli/tests/`. It reads every `.rs` file and every manifest in the repository, `compiler/` included, except under the root's `target/` and `.git/`, whose names it compares exactly, letter case included, as Linux does, which is where the checks and CI run. It fails unless all of these hold:
1. The exception's text equals the test's copy of it, byte for byte. In form (i) that is the whole of `tools/cli/xfsz/src/lib.rs`. In form (iii) it is the whole of `tools/cli/src/main.rs`. In form (ii) it is both definitions of `ignore_file_size_signal`, from the first doc comment to the end of the second.
   - The exception's manifest, `tools/cli/xfsz/Cargo.toml`, equals the test's copy of it byte for byte, as its source does, so that it can name no other file for Cargo to compile (the reviewer of `6be7420`'s R61-1, probe S4b). It costs any change to that manifest, a comment included, without the same change to the test's copy in `tools/cli/tests/source_rules/pinned.rs`; and since item 3 makes the exception's lint tables follow the workspace's, a change to the root's `[workspace.lints]` now needs the exception's manifest and that copy changed with it.
2. With comments and every literal set aside, every Rust source of the workspace holds no more than the exception holds. "Every literal" means strings, raw strings, byte and C strings and their raw forms, characters and bytes. A raw identifier is read as its name, as rustc reads it: `r#include!("x.txt")` compiles, and `#[allow(r#unsafe_code)]` is refused under `forbid` with E0453 (rustc 1.100.1, checked by the implementing step). `r#unsafe` is counted as the keyword `unsafe` too, although rustc reads it as an ordinary name: `let r#unsafe = 3u8;` compiles, and a macro that writes `$k { 1u8 }`, called as `m!(r#unsafe)`, is parsed as a struct and not as an `unsafe` block. Counting it refuses a name nobody needs, so that the count does not rest on that reading. It costs `r#unsafe` as a name.
   - The keyword `unsafe` occurs only as often as in the exception: twice, for the `unsafe extern` block and the call.
   - The identifier `unsafe_code` occurs only as often as in the exception (once, in its `allow`). Form (ii) adds one for `lib.rs`'s `#![forbid(unsafe_code)]`, and form (iii) one for each crate root's. That catches a lint attribute naming it at any level and in any form: `allow`, `expect`, `warn` or `deny`, inner or outer, inside `cfg_attr` or a macro's arguments.
   - The identifiers `asm`, `global_asm`, `naked_asm`, `include` and `macro_export` occur nowhere, in any position: not as a macro's name, an alias, a re-export or a path segment. This is the reviewer of `69c8895`'s rule (J1).
   - `path` occurs in no attribute, inside `cfg_attr` included.
   - A lifetime or a label named `asm` or `include`, such as `'asm`, is not an identifier in item 2's sense, and passes. It costs nothing, and opens nothing: neither names a macro or a path.
   - No attribute holds a macro's metavariable (`$`), inside `cfg_attr` included, since once the macro is expanded it may stand for `path` or `doc`. The implementing step added this spelling for its probes v1, `#[$a = "probe_mod.txt"] mod probe;` in a macro called as `m!(path)`, which rustc 1.100.1 compiled, loading as a module a `.txt` file that the test does not read; and v2, `#[$a = "…"]` in a macro called as `d!(doc)`, whose code fence rustdoc ran as a doctest. In neither does the word stand in an attribute in the source.
   - A Rust source that begins with a byte-order mark, or whose first line rustc 1.100.1 takes as a shebang and leaves out, is refused: one that begins with `#!` not followed by `[`, once white space and comments other than doc comments are set aside as rustc sets them aside. `#!` followed by `[`, on its line or a later one, is read as an inner attribute, as rustc reads it (the reviewer of `6be7420`'s R61-2, probe S1 with and without a byte-order mark). It costs a shebang line and a byte-order mark in a Rust source, of which the repository has none.
3. Every manifest except the exception's takes the workspace's lints (`[lints] workspace = true`). The exception's lint table is the workspace's with `unsafe_code = "deny"`, so the two cannot drift. The root still forbids `unsafe_code`. No manifest declares a proc-macro crate (`proc-macro = true` or a `crate-type` naming it) or a build script, and no package has a `build.rs` at its root. There is no `.cargo/config.toml` or `.cargo/config` anywhere in the repository, at the root or below it.
   - The root's `unsafe_code` is `"forbid"` or `{ level = "forbid" }`, and `unsafe-code` beside it is refused. It costs nothing: Cargo reads `unsafe-code` as the same lint.
   - `build = false` declares no build script, as Cargo reads it, and any other value of `build` declares one; a `build.rs` at a package's root is refused whatever `build` says. It costs a `build.rs` kept beside `build = false`, which Cargo 1.100.1 did not compile.
   - In every other manifest, a target's `path`, in `[lib]`, `[[bin]]`, `[[example]]`, `[[test]]` or `[[bench]]`, is a string that ends in `.rs`, does not begin with `/`, and has no segment `..`, `target` or `.git`, so that it names a Rust source below the manifest that the test reads (the reviewer of `6be7420`'s R61-1, probe S4). In the root's manifest it names no file directly in the root, in any spelling (`lib.rs`, `./lib.rs`), since no Rust source may lie there (the reviewer of `a156f5c`'s R61-7). It costs a target whose file is named otherwise, `lib.RS` included, or lies below a directory named `target` or `.git`, or, in the root's manifest, directly in the root, of which the repository has none.
   - A manifest with a `[project]` table, which Cargo 1.100.1 still reads as `[package]`, is refused (the reviewer of `6be7420`'s R61-4, probe S3). It costs that old spelling, of which the repository has none.
   - No Rust source lies directly in the repository's root, a crate root or not: from a crate root there, `mod target;`, or `mod x;` inside an inline `mod target { … }`, is read from the root's `target/`, which the test does not read, and rustc 1.100.1 read it there while the test passed (the reviewer of `a156f5c`'s R61-7, probe ROOTPKG and its inline form). From any other directory no `mod` declaration reaches the root's `target/` or `.git/` without `#[path]`, which item 2 refuses: rustc 1.100.1 looked for a module of `foo.rs` in `foo/`, and for one of `compiler/lib.rs` in `compiler/`, inside an inline `mod target` too, and `.git` is no module's name. It costs a crate root or any other Rust source kept at the repository's root, of which there is none.
   - No file named `rust-toolchain` or `rust-toolchain.toml` lies anywhere below the root: rustup reads one in the directory Cargo is run from or in any above it, before its default, so one at the root could choose a nightly toolchain, on which a `#![feature]` that the stable channel refuses compiles (the reviewer of `a156f5c`'s R61-8, probe TOOLCHAIN). Nobody ran that end to end: no nightly toolchain is installed, and none is to be; the implementing step saw rustup 1.29.3 report such a file, at the root and in `compiler/`, as overriding its default. It costs pinning the toolchain by such a file, which the repository does not do.
   - Every path by which a manifest names a package's directory for Cargo to load, that is a dependency's `path` in every table of dependencies, `[target]`'s and `[workspace.dependencies]` included, a `[patch]` or `[replace]` entry's `path`, a workspace member or default member, and `package.workspace`, leads to a manifest the test reads, read from the manifest's directory as Cargo reads it: it does not begin with `/`, holds no `*`, `?` or `[`, does not climb out of the repository with `..`, and does not lead under the root's `target/` or `.git/`, which the test does not read (the implementing step's survey of round four: a dependency or member under the root's `target/` or outside the repository, m16 to m18, m21 to m23 and m38, passed the test while Cargo 1.100.1 compiled its `unsafe` block under its own lint table). It costs a package outside the repository or under `target/` or `.git/`, an absolute path, and a glob in `members`, of which the repository has none.
   - Not closed: a `[workspace]` in a manifest below the root is not refused. Such a package takes its own workspace's lints, and item 3 sees only its `[lints] workspace = true`. Cargo run at the root refused two workspace roots; run inside the package, it built an `unsafe` block under that package's own `unsafe_code = "allow"`. Its Rust sources are read by items 1, 2 and 4 like any other, so the keyword `unsafe` in them is still refused.
   - Not closed: a dependency on a registry or a git repository names no path, and passes the test, which reads nothing of it (the survey's m20). `--locked`, which `checks.sh` and CI pass to Cargo, refuses it unless the same change adds it to `Cargo.lock`, and review stands against that; the harness allows no external crate (`.claude/skills/vertex-task/SKILL.md`).
   - Not stopped by the test: a build output kept as a tracked file under the root's `target/`, which the test does not read. In a fresh clone, as CI makes one, Cargo 1.100.1 took the compiler's tracked outputs as fresh, since git writes `compiler/` before `target/`, and the five checks of `orchestration/checks.sh` that run Cargo passed on a command library that calls a function no tracked source holds (the implementing step's run in round five). Such files are added by force, since `.gitignore` leaves `target/` out; review stands against them. The test still does not read `target/`; since pull request #63 (`ce14dbb`) a check of the harness, `orchestration/check_before_cargo.sh`, which `orchestration/checks.sh` and CI run before Cargo, fails when git tracks anything under the root's `target/`.
4. No doc comment holds a code block that rustdoc would compile.
   - Item 4 reads each run of `///` lines, or of `//!` lines, with nothing between them but other comments and white space, on its own, whatever rustdoc joins it to, with one space taken off after each marker: every line with text begins with that space, a line of white space alone being blank, white space as Rust's `str::trim` reads it (Unicode's White_Space, so no-break spaces and form feeds too); no line holds a tab; a code fence, three or more backticks or tildes, is tagged exactly `text` once spaces are trimmed, so that `ignore`, alone or after `text,`, is refused although rustdoc compiles neither, is not opened on a list marker's line, holds no line indented less than its opening line, and is closed in its run by a line of the same character, at least as long, with nothing after it but spaces; no line that begins with a fence's marks, a closing line included, once its spaces and, outside a fence, its list markers are set aside, is indented four columns or more, counted after the one space is taken off; and, outside a fence, no line begins with `<` or `>` once its spaces and list markers are set aside, no list marker is followed by five spaces or more and then text, a list marker being `-`, `+`, `*`, or one to nine digits and `.` or `)`, followed by a space; and a line indented four columns or more comes straight after a plain line of its run, one that begins, after its spaces, with a letter, as Rust's `char::is_alphabetic` reads it (Unicode's Alphabetic, not only ASCII), or with a backtick that does not begin a fence; inside a `text` fence, a line indented four columns or more needs no plain line before it. There is no bound on the depth of lists. It costs a fence or a paragraph that rustdoc joins across an attribute, or between an item's outer and inner documentation, and reads as no code, when one run alone breaks a rule; a tab anywhere in a doc comment; a tag such as `text,ignore` or `Text`; an HTML block, a block quote, and any line that begins with `<` or `>`; a fence opened on a list item's first line; and a line indented four columns or more after a list item's first line, a link definition, a table's row that begins with `|`, or a paragraph's line that begins with a digit or a mark, such as `1 apple` or `(a)`, where rustdoc reads no code: CommonMark reads it as that line's continuation, and pulldown-cmark as another row of the table. A table's row that begins with a letter is plain, so the line after it passes. After a heading or a thematic break such a line is code to rustdoc 1.100.1, and is refused as it must be. Today's sources pass. Of 6,000 comments shaped like today's, generated by the implementing step, 336 were refused with no doctest, all by the rule on lines indented four columns or more. The prober of `190bf2a`, with its own generator, found 711 of 5,171 comments without a doctest refused (13.7%), nearly all from two of its own edits (a line's leading space removed; an indented continuation after a line that is not plain, or at the first line), and none of 1,098 unedited runs taken from the repository.
   - Why one space, and why each run alone. rustdoc joins an item's runs, takes the same number of leading spaces off every line with text (`unindent_doc_fragments`), at least one when every such line begins with a space, and reads the result as CommonMark. Taking off more moves every line left by the same amount, and a run that keeps these rules holds no code block however it is joined to others. That is argued, rule by rule, in the test's reader, `tools/cli/tests/source_rules/markdown.rs`, and in VTX-025's handoff, and checked against rustdoc on generated inputs; it is not proved. a07b's first line has no space, and is refused. A tab is refused because rustdoc takes characters off and CommonMark counts a tab to the next multiple of four columns: after `/// p` and a blank `///`, a line of `///`, three spaces, a tab and `assert!(true);` is a doctest to rustdoc 1.100.1, since one space is taken off and the tab then reaches column four.
   - `doc` occurs in no attribute, inside `cfg_attr` included, read as item 2 reads `path`: with comments and every literal set aside, so an attribute whose string holds the word, such as `#[expect(dead_code, reason = "see the doc")]`, passes (the reviewer of pull request #59's R59-8). No source has a block doc comment.
5. In form (iii), every crate root of the package other than `main.rs` opens with `#![forbid(unsafe_code)]`, once comments are set aside. That covers `src/lib.rs`, each file directly in `tests/`, and any `main.rs` in a directory of `tests/`, and so would cover any binary, example or bench. The manifest declares no target but the library and the one binary, and turns off no automatic discovery of targets.
6. Added by the implementing step, for the start of `main` ("Follow-up" 2, test 16): The identifiers `vertex_xfsz` and `ignore_file_size_signal` occur once each in `tools/cli/src/main.rs` and in no other Rust source but the exception, and `main` occurs once in `main.rs`, comments and literals set aside. It costs either name anywhere else, for anything, and a second `main` in `main.rs`, under `cfg` or made by a macro.
7. Added by the implementing step, for what the test reads:
   - Every symbolic link below the root is refused, whatever it leads to, and nothing is read through one, since rustc and Cargo follow links and a rule that matches a path by its name, such as item 3's on `.cargo/`, would not see where one leads (the reviewer of `6be7420`'s R61-3, probe S2). It costs a symbolic link anywhere in the repository, of which it has none.
   - A directory below the root that the test cannot read, an entry it cannot examine, a name that is not UTF-8, a Rust source or manifest that it cannot read or that is not a regular file, such as a FIFO, and a manifest that its reader of TOML 1.0 does not read, which includes one holding a value more than 128 deep, each key of a table header or a dotted key counting as one level and each array as one, are refused (keys are counted since the reviewer of `6be7420`'s R61-5, and a name that is not UTF-8 is refused since the implementing step's survey of round four, w05c). It costs a manifest that Cargo reads but TOML 1.0 does not allow, or nested that deep, and a name that is not UTF-8, of which the repository has none.

**The check, tried as a stand-in.** A Python script, `check_unsafe.py`, stands in for that test; it is not the test. It was run on scratch copies:
- It passes on all three forms.
- On today's sources it fails, since there is no exception yet. The three comments that mention `unsafe` are not counted.
- It fails on each of the reviewer of `2b1ce59`'s probes 06 (`#![allow(unsafe_code)]` with a stray block in `main.rs`), 07 (`cfg_attr` allowance), 13 (a macro of `compiler/` whose expansion is `unsafe`, used in `main.rs`) and 20 (`expect` with `global_asm!` in `.init_array`), in every form.
- It also fails on these, each in every form:
  - a second `allow` or an `expect` in `main.rs`;
  - `global_asm!` alone;
  - the macro used from `lib.rs` (probe 12);
  - `#[unsafe(no_mangle)]`;
  - `include!` of a `.txt` file holding an allowance and an `unsafe` block;
  - a `#[path]` module;
  - the constant 25 changed to 24 in the exception;
  - `compiler/Cargo.toml` with a lint table of its own;
  - a `build.rs`;
  - a `.cargo/config.toml` in the repository;
  - a doctest holding an `unsafe` block, and a `#[doc = include_str!(…)]`.
- With form (iii)'s item 5 it also fails on each of these, which pass the compiler with the command's `deny`:
  - a new test file, a second binary or an example without the attribute;
  - the attribute removed from `lib.rs`, put inside `cfg_attr`, or left only inside a block comment;
  - the attribute moved from the top of `lib.rs` into a module;
  - in a test file, the attribute left only inside a raw string;
  - any edit to `main.rs`, a comment included.

  Its first version tested only that the attribute's line was present somewhere in each crate root. That version passed the attribute moved into a module, so item 5 says "opens with".
- In form (i), the probes on the attribute and on `main.rs` do not apply, or pass as they should. Form (ii)'s stand-in passes a comment added to `main.rs` outside the function, as it should, and four more: a new test file, a second binary or an example, each left at `deny`, and `lib.rs`'s attribute moved into a module, since (ii)'s rule asks only that the line be present.
- **The reviewer of `69c8895`'s J1 rule, in the stand-in.** I changed it for item 2's identifiers and `path` (`check-standin-d`).
  - It still passes on all three forms. On today's sources it finds none of those identifiers, and no `path` in an attribute, so the rule costs nothing today.
  - It fails on a01, a02 and a03, in forms (i) and (iii). It also fails on the same aliases used directly in one crate (a01c, a01d, a02c), which the compiler refuses too.
  - The stand-in before the change passed all six.
- **Probes the Rust test must fail on** (the reviewer of `69c8895`'s J2). The words of items 2 to 4 now cover each. The stand-in passes each one, or fails it only for another reason, because its reading is its own:
  - a04, `mod target;` with `compiler/target/mod.rs` holding the macro, a directory git does not ignore. The stand-in skips every directory named `target`.
  - a05, a raw byte string `br"\"`, after which the stand-in's lexer reads code as string text.
  - Doctests holding an `unsafe` block, each of which `cargo test --doc` compiled and passed:
    - a06, a `~~~` fence;
    - a07, an indented code block;
    - a07b, the reviewer of `e85f2f1`'s: an indented code block in a `///` comment whose first line has no space after the marker. Whole, it is five lines: `///Probe a07b: no space after the marker on the first line.`, a blank `///`, `///    let _ = unsafe { core::ptr::read_volatile(&7u8) };`, `///    std::process::exit(42);` and `pub fn probe_a07b() {}`. Its code lines have four spaces after `///`. fmt, clippy and rustdoc with `-D warnings` pass it, and `cargo test --doc` runs it. A reading that strips one space from each line catches a07 and not a07b;
    - a08, `#[cfg_attr(all(), doc = "…")]` holding a fence;
    - a09, a plain fence in one item's documentation, after another item left a `text` fence unclosed.
  - a10 and a11, `tools/cli/.cargo/config.toml` with `--cap-lints=allow` or `--force-warn unsafe_code`, which Cargo applies when it runs from `tools/cli/`. The stand-in looks only at the root, and fails these only through the stray block's `unsafe` keyword.
- **What the rule does not cover**, named plainly:
  - of a04 to a11, nothing: the words cover each;
  - any spelling that is not on the list. That is why the claim below is narrowed, and why review, not the list, is what stands against a deliberate route;
  - the route `#$g`: a macro whose body writes `#` apart from a metavariable that stands for the bracketed rest of an attribute. No `#` stands before a `[` in the source, so there is no attribute there to read. The coordinator's run on pull request #61: `macro_rules! m { ($g:tt) => { #$g mod x; }; }` called as `m!([path = "x.txt"]);` compiled under `#![forbid(unsafe_code)]`, loading `x.txt` as a module, and with `[doc = "…"]` holding a fence instead, rustdoc ran one doctest. The implementing step's run: `($g:tt $h:tt) => { $h $g mod x; }` called as `m!([path = "x.txt"] #)` compiled the same way, and its `doc` form gave one doctest (rustc and rustdoc 1.100.1). The test passes all four, as the gate's probes g1 and g2 show, and no spelling is added for it. rustdoc's count of doctests, a check on every revision since pull request #62 (`orchestration/check_doctests.sh`, in `checks.sh` and CI), refuses any doctest the `doc` forms make, so the `path` forms are what is left to review, as any route not on the list is. The coordinator's run and the implementing step's each listed one doctest for the `doc` form, with the macro alone in a crate; the prober of `190bf2a`'s batched form listed none;
  - `crate-type = ["proc-macro"]` and a raw C string (`cr"…"`). Item 3's and item 2's words cover them, but the stand-in does not read them (the reviewer of `69c8895`, from its code; not run).
- **What the rules for the whole workspace cost** (the guardian of `192061e`'s M3). They refuse spellings, so they also refuse what is harmless:
  - `asm` and `include` are refused in any position, as ordinary names too. A module, function, variable or field with either name fails the test. Names that only contain them, such as `asm_text` or `include_paths`, are other identifiers and pass. `asm` is a natural module name inside VTX-028's paths (`compiler/codegen/x86_64/`).
  - `doc` is refused in every attribute, so `#[doc(hidden)]` and `#[doc(alias = "…")]` are refused along with the forms that carry text.
  - A `macro_rules!` that passes an attribute, or part of one, through a metavariable, such as `$(#[$m])*`, is refused. Today's sources have none.
  - `macro_export` refuses every exported macro, and `path` every `#[path]` module.
  - Item 4 refuses every code fence in a doc comment not tagged `text`, not only those rustdoc compiles. rustdoc compiles none of ```` ```sh ````, ```` ```toml ```` or ```` ```ignore ```` (the reviewer of `e85f2f1`, checked), and the test refuses all three (its N3).
  - Item 2 counts the identifier `unsafe_code`, so a redundant `#![forbid(unsafe_code)]` anywhere in the workspace, which would only repeat the table, is refused (the guardian of `e85f2f1`'s C3).
  - Item 3 refuses a manifest with a lint table of its own, so no package but `vertex-xfsz` can set a lint the workspace does not, except one below a `[workspace]` in a manifest below the root, which item 3 names as not closed.
  - The rules added by the implementing step carry their costs with them, in the same words as in point 8, the Amendments row, "Follow-up" 5 and "Consequences and risks": items 1, 2, 3 and 4, and items 6 and 7, above.
  - A later task that needs any of these must change the test, which is in `tools/cli/tests/`. So that task's `allowed_paths` must include the test file. The test's binary also holds `tools/cli/tests/common/`, the helpers every test of the command compiles in: a task whose paths include that directory changes the test's binary when it changes a helper, and its review reads the change as one to the test ("What happens when the test is not run"). Narrowing a rule is an amendment of X3, a first-row answer, with a guardian's report, a reviewer agent's approval and the owner told, and the probes run again; adding a spelling is an ordinary reviewed change to the test. VTX-028's paths do not include the test file.
  - Implementers must be told of these rules before they write code, not only of the exception ("Follow-up" 5).
- **Whether to narrow a rule now.** I narrow none. Weighed:
  - **`include` refused only as a macro invocation or in a `use` declaration, not as a bare name.** I tried this on a variant of the stand-in, in a scratch copy. It still fails a01, a02, a03, a01c and a02c, and passes form (i). It misses a probe written for this, a13, which the bare name catches:
    - `compiler/lib.rs` defines a local macro that takes a macro's name as an identifier and invokes `$m!("probe.txt")`, and calls it with `include`;
    - `compiler/probe.txt` is not a `.rs` file, so the test does not read it. It exports a macro whose expansion is an `unsafe` block;
    - `tools/cli/src/lib.rs` uses that macro.

    a13 passes `cargo check --all-targets --locked` on today's sources, with today's `forbid` everywhere (exit 0). The stand-in as it stands fails it on "the identifier `include`"; the narrowed variant finds nothing. So narrowing `include` gives up a route past the compiler for the sake of a name.
  - **`asm` narrowed the same way.** `asm!` itself is refused outside an `unsafe` block ("error[E0133]: use of inline assembly is unsafe and requires unsafe block", rustc 1.100.1, checked). So wherever `asm!` is written in the workspace's sources, item 2's count of the keyword refuses it, whatever the identifier rule says. No probe found reaches `asm!` past both. But the narrowing would make the test read `use` trees, and whatever can stand between a name and its `!`, which the bare name does not need. And the cost it removes is a name: VTX-028 can call its module something else. A later task that needs the name can ask for the narrowing, which is an amendment of X3, a first-row answer, with a guardian's report, a reviewer agent's approval and the owner told, and the probes run again.
  - **`doc` refused only in its forms with `=`**, which would let `#[doc(hidden)]` through. Not tried on the stand-in, so not proposed. No source needs it today. A task that needs it asks for the narrowing, an amendment of X3 as above, and a06 to a09 are run again with the other probes.

  The trade is a false refusal, which is loud and, when it needs a rule narrowed, costs an amendment of X3 through the first row, against a missed route, which is silent. By `PILLARS.md`'s order, security and correctness come before developer experience.

**What a test that reads the sources cannot see:**
- **Build flags given outside the repository.**
  - `RUSTFLAGS` with `--cap-lints` lowers even `forbid` (shown above, today too).
  - `--force-warn unsafe_code` lowers an inner `#![forbid(unsafe_code)]`, which only form (iii) has, but not the table's.
  - `-A unsafe_code` lowers `deny`.
  - Code written with the `unsafe` keyword is still counted, but a linker argument can bring in code with none.
  - Cargo configuration in the user's home or in a directory above the repository is applied too, and was not tried. Configuration inside the repository is item 3's.
  - `orchestration/checks.sh` and `.github/` say how Cargo and rustup are run, with which environment and flags, and lie outside what the test reads: a change there is review's to stop, not the test's. Inside the repository, what sets the toolchain, or flags of rustc that lower lints or open feature gates, for a plain `cargo` run at the root is a toolchain file, a Cargo configuration, or a manifest's `[lints]`. Item 3 holds every manifest's `[lints]` to the workspace's, the exception's with `unsafe_code` at `deny`, and a `[workspace]` below the root aside, which is named above as not closed; it refuses a toolchain file and a Cargo configuration whatever they hold: `[env]`, which can set `RUSTC_BOOTSTRAP` (the implementing step ran it), `[unstable]`, `build.rustflags`, `build.rustc` and `build.rustc-wrapper` included. `clippy.toml` and `rustfmt.toml` configure those tools, set no flag of rustc, and are not refused. A manifest's `[profile]` sets `-C` flags of rustc too, and on the stable channel nothing known in a profile lowers a lint or opens a feature gate (the reviewer of `786abad`'s R61-10; the guardian of `6f3fe21`).
- **Macro expansions from crates outside the workspace.** Today that means the standard library's, as it does today.
- **Any spelling not on its list.**
- **What happens when the test is not run.** The compiler's `forbid` is checked on every build. The test is checked when `cargo test` runs it, as `orchestration/checks.sh` and CI do.
  - After pull request #61 merged, the reviewer agent of pull request #63 found three ways by which a tracked file kept the test from running, or from refusing, while every check passed:
    - a Cargo configuration whose `runner` passed `--skip` to every test binary, so that item 3's refusal of that very file was left out. It ran this on `main`; the only trace was `141 passed; … 1 filtered out`;
    - a toolchain file whose `[toolchain] path` is absolute, which made rustup 1.29.3 run a program of the file's choosing in Cargo's place. It ran this on a scratch package, not on this tree. CI's checkout path is known, so there a tracked program could stand in for every Cargo step;
    - a manifest that stops the test's target being run: `test = false` or `required-features` on it, `autotests = false` in the package, or `tools/cli` dropped from the workspace's members. The only trace was fewer result lines from `cargo test --workspace`: 23 for the first two, 7 for the third and 2 for the last, where there had been 24.
  - So item 3's refusals of a Cargo configuration and of a toolchain file do not rest on the test alone: Cargo and rustup read those files before the test runs, and the file can answer for itself.
  - The harness now checks what the test cannot. `orchestration/check_before_cargo.sh` asks git, before Cargo is run, that nothing is tracked under the root's `target/` and that no Cargo configuration and no toolchain file is tracked at any depth or present at the root (pull request #63, and for toolchain files pull request #64). `orchestration/check_sources_test.sh` runs the test by name and fails unless Cargo reports `tests/unsafe_exception.rs` run with every test passed and none ignored or filtered out (pull request #64). `orchestration/checks.sh` and CI run both, and set Cargo's build directories in the environment.
  - Those checks live in `orchestration/` and `.github/`, which the test does not read: a change to them, or to the steps CI runs, is review's to stop. Nothing checks what they hold but review.
  - The second check reads Cargo's lines, and the test's own binary can forge them. That binary is `tools/cli/tests/unsafe_exception.rs` with `tools/cli/tests/source_rules/` and `tools/cli/tests/common/`, which every test of the command compiles in. A test added to `common/mod.rs` that wrote a passing result line to `std::io::stdout()`, which libtest does not capture, and ended the process, passed that check and `cargo test --workspace` with a file holding `unsafe` planted and never reported (the reviewer agent of pull request #64's R64-1). A change to any of those three is a change to the test, and review's to read as one.
  - **An amendment of X3, put forward for acceptance in pull request #66:** a change that removes or weakens a check of `orchestration/check_before_cargo.sh`, `orchestration/check_sources_test.sh` or `orchestration/check_doctests.sh`, or the steps, and the settings, of `orchestration/checks.sh` and CI that run them, is an amendment of X3, as narrowing a rule of the test is. It is accepted, and in force, once that pull request merges, and not before. The revision that says so merges only with a guardian's report and a reviewer agent's approval of its exact head, on that pull request, and the owner is told there.
    - Before it, the record made narrowing a rule of the test an amendment with three steps and said nothing of the two scripts that make sure the test runs, so weakening them was an ordinary reviewed change (the guardian of `8685dc6`, who named those two); the same was true of the check of doctests, which that guardian did not name. It was written into this record as proposed and not accepted in pull request #65, in the guardian's of `ed8abc7` wording, except that the guardian wrote "or the CI steps that run them": the coordinator added the steps of `orchestration/checks.sh` in that pull request. Two more things are the coordinator's, added as it is put forward: "and the settings", which the guardian of `7597be6` suggested because the review skill names CI's environment too, and `orchestration/check_doctests.sh`, because rustdoc's count of doctests is this record's second computation for item 4 (N2, under "Follow-up") and guards the route of a doctest as the other two scripts guard theirs.
    - Why the first row: it concerns a check that guards the exception, a security boundary, which `.claude/skills/vertex-rfc/SKILL.md` gives to the coordinator to accept after a guardian's report and a reviewer agent's approval, with the owner told. The coordinator first wrote it, on pull request #64 and to the owner, as a decision that was the owner's to make. That was wrong by the table (the guardian of `ed8abc7`): the owner's row is governance, licence, legal, financial, destructive, a release or deployment, and the rulesets. The owner may overrule the answer either way.
    - What it covers. Weakening includes: a check, a refusal or a step taken out; an input that failed made to pass; a step that runs rustup, rustc or Cargo put before the check before Cargo, or that check moved after one; `CARGO_TARGET_DIR` or `CARGO_BUILD_BUILD_DIR` taken out of the environment of `checks.sh` or of CI, or changed; `RUSTC_BOOTSTRAP` set there, which opens on a stable toolchain what a nightly one opens; a step, wherever it stands, that writes something Cargo or rustup reads later, other than what a Cargo step itself writes under `target/` as its build output, among them: a Cargo configuration in the tree or in `CARGO_HOME`, a toolchain file, a file under `target/` written by anything but Cargo, `Cargo.lock`, or in CI the files a step writes to set the environment and the path of later steps; `--locked` taken off a Cargo step of `checks.sh` or of CI that passes it, since that step may then rewrite `Cargo.lock`; a failure of any of the three scripts made not to fail the run; a change to `orchestration/capped`, through which `checks.sh` runs two of them, that keeps a script from running or hides its failure. The list is not closed: the sentence above decides, and CI's triggers, a job's or a step's condition and `continue-on-error` are in `.github/workflows/ci.yml` with the rest. Not weakening, unless it does one of the things above: a check or a step added after the check before Cargo, an input refused that passed before, a message or a comment that no other check reads. A step added after that check that writes a Cargo configuration or a toolchain file, or changes one of those two variables, does one of the things above (the guardian of `3396978`): with the check before Cargo passed and then an untracked `.cargo/config.toml` written whose `runner` printed a passing result, `orchestration/check_sources_test.sh` passed over a planted `unsafe` (the reviewer agent of `3396978`'s R66-5, on a scratch worktree). A check added before it is weakening when it runs rustup, rustc or Cargo: with a toolchain file tracked, a stand-in for Cargo took the file out of the index and the directory before the check looked, and the check passed (the reviewer agent of `e947aa4`'s R66-1, run on a scratch worktree). The reviewer agent of a change to any of those six files (the three scripts, `orchestration/checks.sh`, `orchestration/capped` and `.github/workflows/ci.yml`) says in its verdict which it is; where it cannot say, the change is treated as an amendment.
    - What it does not cover: which checks the repository's rulesets require before a merge, which is the owner's row; anything outside the repository, such as the image CI runs on; the other checks of the harness (format, lint, the workspace's tests, documentation, the board, the harness's own); and a change to the test's own binary, such as a test that writes a result line of its own and ends the process, which stops `orchestration/check_sources_test.sh` guarding without touching any of the six files. That last is a change to the test, which this section leaves to review above (the reviewer agent of `c210e93`'s R66-14). `--locked`, which the record names as refusing a dependency that `Cargo.lock` does not hold, is covered on every Cargo step of `checks.sh` and CI that passes it: the lint, test and documentation steps, and the two of the three scripts that run Cargo (`orchestration/check_before_cargo.sh` runs none). At `e947aa4` and `3396978` this paragraph left the steps outside the scripts an ordinary reviewed change. The reviewer agent of `3396978` then showed what that left (R66-6, on a scratch workspace): a dependency added to the manifest alone was refused by `cargo check --locked`, then `cargo check` without it rewrote `Cargo.lock`, and `cargo check --locked` passed. So a Cargo step that drops `--locked` before the scripts leaves the scripts' own refusing nothing, which weakens a check of theirs by the amendment's own sentence, and the decision is changed to match it. The format step passes no `--locked` and takes none: on a scratch workspace with such a dependency, `cargo fmt --all --check` (Cargo 1.100.1) left `Cargo.lock` as it was and `cargo check --locked` still refused it (the coordinator's run). `--locked` still refuses nothing when the same change adds the dependency to `Cargo.lock`; that route stays named as not closed, and review's.
    - The toolchain. A change of the toolchain CI pins, or of the one `checks.sh` finds, is not by itself a weakening: the two scripts that read Cargo's lines fail on output they do not recognise. A pin to anything but one numbered stable release is another matter and is weakening, the channel `stable` included, which would change the toolchain with no pull request: item 3 refuses a toolchain file because one "could choose a nightly toolchain, on which a `#![feature]` that the stable channel refuses compiles" (R61-8). The test's rules and those scripts were checked against rustc and Cargo 1.100.1 only, and what is said of rustup against 1.29.3 on the machine the agents ran on; no record gives the version of rustup in CI, and what a change of toolchain needs is not decided here; under the doubt rule above, its reviewer agent says whether any of the three checks reads differently on it. That is less than the question: a new rustc or Cargo may also read something the test's rules, checked on 1.100.1, do not list (the guardian of `3396978`). What a change from one numbered stable release to another needs is a first-row question about X3, owed by the coordinator and not answered by this amendment.
    - What a weakening change shows, as narrowing a rule shows the probes run again: the inputs the check was made for, tried against the changed check with the output kept. For the two scripts that make sure the test runs they are the ones this section lists (a tracked file under the root's `target/`, a Cargo configuration whose `runner` skips a test, a toolchain file, the four manifest changes, and a test of the file marked `#[ignore]`, which none of the others makes Cargo report as ignored); for the count of doctests, a06 to a09 and a07b, which item 4 of the test refuses as well, and the route `#$g`'s two forms with `doc`, the gate's probes g1 and g2 in their `doc` forms ("What the rule does not cover", under (a1)), which the test passes and only the count refuses: they are the inputs that check alone guards (the guardian of `3396978`). The probes of the test's own rules need not be run again for it, since no rule of the test changes.
    - The options. (a) Leave it an ordinary reviewed change: the cheapest, and it leaves a safeguard of a first-row answer removable with less than the answer took to accept. (b) An amendment of X3, the answer put forward: a guardian's report and the owner told, on top of the reviewer agent's verdict that every change already needs; it costs a slower change to six files of the harness whenever a check is weakened, and a judgement of what weakening is. (c) The owner's own decision each time: more than the table asks for a security boundary, and it spends the owner's time on a case the owner can overrule anyway.
    - What it does not change: nothing checks what those files hold but review. No test reads them, and no hook refuses a change to them. `orchestration/check_harness.py` notices only a file under `orchestration/`, or under the other directories its pattern takes, that a skill, an agent's definition, `.claude/README.md` or `CLAUDE.md` names and that is gone, which leaves out `.github/workflows/ci.yml` (with that file moved away it passed: the reviewer agent of `c210e93`'s R66-10), and `checks.sh` or `capped` without its executable bit (the reviewer agent of `e947aa4`'s R66-3 and of `3396978`'s R66-8). With `orchestration/capped` replaced by a program that ran nothing and printed the lines `checks.sh` looks for, `checks.sh` gave nine pass lines over a planted `unsafe` (its R66-2); CI does not use `capped`. The amendment says what a weakening change needs before it merges, and the review skill tells the reviewer to look.

**So, with X3 in form (i) and the check, the project can claim, and no more:**
- every crate of the workspace except `vertex-xfsz` takes the workspace's `forbid`, which the compiler applies on every build to `unsafe` written in that crate's own code, as today;
- `vertex-xfsz` holds one `unsafe` call, `signal(SIGXFSZ, SIG_IGN)` with constant arguments, and nothing else, and any change to its text or to its manifest fails the test;
- any of the spellings the check lists, added to a file the test reads, fails the test. Until pull request #61 this read "added anywhere in the workspace's sources", which the record's own `path` form of `#$g` shows to be false: an `unsafe` in a file that only a macro-assembled `path` attribute names is in no file the test reads, and passes. The claim is narrowed to what is true, as an amendment of this first-row answer: the guardian of `a156f5c` reported it, a reviewer agent must approve the revision that carries it before it merges, and the owner is told by the coordinator's note on that pull request. X4's code does not merge while the Rust test passes a probe that this record lists ("Follow-up" 2, test 16; the guardian of `192061e`'s M2). Narrowing this claim, or items 1 to 4, would be an amendment of a first-row answer, with all three steps of the first row: a guardian's report, a reviewer agent's approval and the owner told (the reviewer of `e85f2f1`'s N1; the guardian of `1c1f464`'s P4-2).

Each is a tripwire against an addition that nobody meant or nobody read.

**It cannot claim:**
- that the sources hold no other `unsafe`;
- that `forbid` or the test stands against a deliberate route: that is review's to stop, today and after X3;
- that a test is as strong as the compiler: it reads text, and its lexing is its own;
- that the files the test reads are all that rustc and Cargo compile: item 3's rules on paths and the refusal of links stand against the ways found so far, and the routes named above as not stopped are ways that remain;
- anything about build flags or Cargo configuration outside the repository. In form (i) that is no worse than today.

**In form (iii)**, the same claims hold with `main.rs` in place of `vertex-xfsz`. The command's library and test crates take `forbid` from attributes at their roots, which the test requires. `--force-warn unsafe_code` lowers those attributes where the table holds. In a `.cargo/config.toml` in the repository, item 3 refuses it. In `RUSTFLAGS`, nothing sees it. So for build flags, (iii) is worse than today by that one flag, which does what `--cap-lints` already does.

**In form (ii)**, the same claims hold for every crate but the command's binary, where everything rests on the test, and `RUSTFLAGS` can lower `deny` in `main.rs`.

**What it gives.** It was run on the debug build of form (ii)'s first scratch copy, under dash, with SIGXFSZ at its default in the shell. The binaries of forms (i) and (iii) gave the same in the cases they were run in (above), and the reviewer of `2b1ce59` reproduced every row:

| Case | (a1) | Today |
| --- | --- | --- |
| `build -o keep.out`, `ulimit -f 0`, `ulimit -f 1`, `prlimit` 738 | 2, "File too large (os error 27)"; nothing left; `keep.out` unchanged | 153 and a temporary file |
| `build -o keep.out`, `prlimit` 739 | 0, the 739-byte executable | 0 |
| `--help >usage.txt`, `ulimit -f 0` | 2, `usage.txt` empty | 153 |
| `--help >usage.txt`, `prlimit` 69 | 2, 69 bytes in `usage.txt` | 153, the same 69 bytes |
| `--help >>big.txt`, `big.txt` 1,024 bytes, `ulimit -f 2` | 2, `big.txt` unchanged | 153 |
| `check bad.vtx 2>err`, `ulimit -f 0` | 1, `err` empty | 153 |
| `check many.vtx 2>err`, `ulimit -f 1` | 1, the first 512 bytes | 153, the same bytes |
| `check bad.vtx 2>>big.err`, `big.err` 1,024 bytes, `ulimit -f 2` | 1, unchanged | 153 |
| `vertex frob 2>err`, `ulimit -f 0` | 2 | 153 |
| `build -o keep.out 2>err`, `ulimit -f 0` | 2; nothing left; `keep.out` unchanged; `err` empty | 153 and a temporary file |
| an internal error's line, `2>err`, `ulimit -f 0` | 3, `err` empty | 153 |
| a copy of the command at mode 0111, `build`, no limit and `ulimit -f 0` | 0, and 2 with nothing left | 0, and 153 with a 0-byte temporary file |
| in a PID namespace without its own `/proc` (`unshare --user --map-root-user --pid --fork dash -c …`), the command a child of the namespace's first process, no limit and `ulimit -f 0` | 0, and 2 with nothing left | 0, and 153 with a 0-byte temporary file |
| `build`, no limit | 0, the same bytes as today's | 0 |

- **The internal error's line** was produced by a scratch example that runs `vertex_cli::run` with a stand-in `check` that panics, after the same call. The "today" cell is the same example without the call. With standard error a pipe, the example wrote `vertex: internal error: a stand-in that panics (…)`. The real command has no such stand-in, so this case can be shown only on a scratch build.
- **The last two environments are F1's cases** (see "Review"), in which (g) as written gave 2 with no limit.
- **Started as the namespace's first process** (`unshare … --fork vertex build …`), today's command too gave 2 under `ulimit -f 0`, and left nothing. That fits the kernel's rule that a PID namespace's first process gets no signal whose action is the default, but the rule itself was not checked here. The rows above therefore start the command from a shell inside the namespace.
- **A limit lowered by another process after the start** is not a case for (a1), since the disposition holds for the whole life of the process. That is argued, not run.

**What it costs.** 500 starts each, in three rounds, today's binary and the (a1) copy taking turns:
- `check ok.vtx`: today 370, 396 and 383 ms; (a1) 381, 386 and 390 ms;
- `build factorial.vtx`: today 471, 471 and 464 ms; (a1) 475, 484 and 462 ms.

The differences run from −10 to +13 ms in both directions: nothing measurable (requirement 6). These were form (ii)'s binary. The binaries of forms (i) and (iii) make the same single call, and were not timed. The code is the function and its one call, and the check. Form (i) adds a crate of one file, form (ii) the command's own lint table, and form (iii) that table and sixteen lines of `#![forbid(unsafe_code)]`.

**Limitation it leaves:** none from the limit. As O2 says for any failure, a temporary file may remain if its removal fails, or if a signal ends the process at any time while the file exists.

#### (a2) Re-executing through a shell
When `/proc/self/status` shows SIGXFSZ neither ignored nor blocked, the command replaces itself, with the safe `CommandExt::exec`, by `/bin/sh -c 'trap "" XFSZ; exec "$0" "$@"'` with its own path and arguments. An environment variable stops a second round, which bounds it to one. The arguments reach the shell as positional parameters, never as script text. Once re-executed, the process is in the state that (a1) puts it in: SIGXFSZ ignored before `main` does anything else. So in every case where the re-execution happens, it gives what (a1) gives, the internal error's line included.
- **It works.** The safe prototype gives status 2 with `EFBIG` under limits 0 and 512 bytes.
- **Done on every run, it costs about 1.1 ms.** 500 starts took 0.88 to 0.94 s, against 0.35 to 0.41 s without it.
- **The variant: only when a finite limit is in force at the start** and the signal is not already ignored. The command first reads `/proc/self/limits`. With no limit, or if the file cannot be read, it goes on as today.
  - A release build read `/proc/self/limits` and parsed its "Max file size" line in 4.0 to 4.6 µs, and `/proc/self/status`'s `SigIgn` in 4.7 to 5.0 µs (10,000 reads, five runs).
  - So an ordinary run pays one read, about 4.5 µs, or about 2.3 ms over 500 starts, below the spread of requirement 6. That is computed from the measurement in one process, not measured as 500 starts.
  - Under a limit it pays the 1.1 ms of the re-execution.
  - It gives up one case: a limit put on the process after it started, by `prlimit --pid`.
- **Every re-execution runs a second program, `/bin/sh`, outside the project.** That is a cost to independence. It is also a cost to security, since the command's behaviour then depends on that program; the script text is fixed and the user's arguments are not part of it.
- **It reads `/proc`.**
- **It re-executes whatever file is at the path then**: `current_exe` reads the path from `/proc/self/exe`. If the compiler was replaced since it started, a different version runs; if it was deleted, the `exec` fails.
- **The program's name in `argv[0]` changes.**
- **It falls back to today's behaviour wherever any of these fails**: no `/bin/sh` at that path, no `/proc`, a deleted file, a shell that refuses the `trap`, or an `exec` that fails for another reason, such as an argument list too long. It also falls back where the caller has set the guard variable. With that variable set the command line still decides everything, and only the signal stays at its default.
- `env --ignore-signal=XFSZ` in place of the shell works on this system (uutils `env` 0.10.0). It has the same costs, plus a dependency on the version of `env`.
- **It was not run** at mode 0111 or in a PID namespace.
- **Limitation it leaves:** as (d), where the re-execution does not happen.

### (b) Look before writing
Before writing, the command reads the soft limit from `/proc/self/limits`, which is safe and Linux-only. It refuses with status 2 when what it is about to write would pass the limit. The safe prototype:
- **The executable**: the length is known, and the temporary file is new, so the write starts at 0. Under 512 bytes: "739 bytes at 0 would pass the limit of 512", status 2. Under 1,024 bytes it is written, status 0.
- **The usage**: the position a write to standard output starts at is not the length of the usage. It is the file's offset, or its size when it was opened for appending.
  - The prototype reads both from a duplicate of descriptor 1 (`stream_position`, `metadata`), and the append flag from `/proc/self/fdinfo`.
  - `--help >>big.txt` with 1,024 bytes under 1,024: refused, status 2.
  - `1<>big.txt`, 2,048 bytes at offset 0: written, status 0.
  - A pipe: no look, written.
- **Standard error**: what will be written is not known in advance. The same look can be made before each write, and what would start at or past the limit not written.
- **It costs nothing measurable**: 500 runs with the look and without it each took 0.357 to 0.365 s.

**It narrows the case and does not close it:**
- **The limit can change between the look and the write.** In the prototype the look saw no limit, and `prlimit --pid <pid> --fsize=0:` was run during a one-second pause before the write. The write was ended by SIGXFSZ, 153.
- **A file opened for appending can grow** by another process's writes between the look and the write, as a log shared by parallel jobs does.
- **Without a readable `/proc`** there is nothing to look at. The command must then either write as today or refuse every write. Refusing would break `build` wherever `/proc` is not mounted, so it writes as today. That case was argued, not run.
- **Limitation it leaves:** the command can still be ended by SIGXFSZ in those three cases, with what (d) says of the output path and the temporary file.

### (c) A temporary file that the signal cannot leave behind
The executable would be written to an unnamed file, opened with `O_TMPFILE` in the destination directory through `OpenOptionsExt::custom_flags`, which is safe, and named only once it is complete. A process ended while writing would then leave nothing.
- The safe prototype opened the unnamed file on `tmpfs`, and when ended under the limit it left nothing in the directory.
- **It cannot name the file.**
  - `std::fs::hard_link("/proc/self/fd/3", "out")` fails with `EXDEV` ("Invalid cross-device link", os error 18). The installed documentation says why: on Unix it is "the `linkat` function with no flags". The link is not followed, but made to the symbolic link itself, which lives on `/proc`.
  - Over an existing output it fails with `EEXIST` (os error 17). So it could not replace an output atomically as O2 needs, and a second, named file and a `rename` would be needed anyway.
- **Naming it needs `linkat` with `AT_SYMLINK_FOLLOW` or `AT_EMPTY_PATH`**, so `unsafe` or a crate.
- Even then it ends only the leftover file, not the signal or the status. (a1) needs one `unsafe` call too, and does everything (c) does.
- **Limitation it leaves:** every part of (d) except the leftover file. It is not available.

### (d) Leave the command as it is, and say so in the specification
There is no code. The specification says that under a limit on file size the compiler either reports the failure as it reports any other, or is ended by the operating system with no status, O2 holding either way.
- For `build` and `--help` it chooses, in words, between the two readings of "What the accepted text says".
- For standard error it withdraws C13's guarantee.
- It costs nothing in performance or maintenance, and keeps every 153 in the tables above.

**Limitation it leaves** (for VTX-011):

> Under a limit on file size (`ulimit -f`, `RLIMIT_FSIZE`), the `vertex` command of v0.1 can be ended by the signal SIGXFSZ, which dash and bash report as status 153, and then gives none of the statuses of section 6.3. That happens in these cases:
> - `build`, when the executable is larger than the limit;
> - `vertex --help` or `-h`, when its standard output is a regular file that the usage would take past the limit, including one opened for appending at or past it;
> - `check`, `build` or a usage error, when standard error is such a file and there is a diagnostic or another line to write, the line of an internal error included.
>
> The output path is never damaged: it names what it named before. When `build` is ended, a temporary file named `.vertex-<process>-<16 hexadecimal digits>.tmp` remains in the output's directory, with the output's mode and at most the limit's size. Under a limit of 0 it is empty. Otherwise it holds the first bytes of the executable, and `file` describes it as it describes a complete executable. Later builds do not remove it, and it may be deleted. A parent that ignores or blocks SIGXFSZ (in a shell, `trap '' XFSZ` before running `vertex` ignores it) makes each of these cases give its usual status: 2 for the output or the usage, and the source's status when only standard error is limited.

### (e) Never retry a short write
The command treats a write cut short as a failure, and does not make the next one.
- The kernel cuts a write that starts below the limit, and raises the signal only for one that starts at or past it (the trace above). So this avoids the signal whenever the first write starts below the limit. The prototype, writing 739 bytes under 512, stopped with "short write, 512 of 739 bytes; not retried", status 2.
- It is a small change, with no look.
- It does nothing for a write that starts at or past the limit. Under limit 0 the prototype was ended at its first write, 153, and so it would be for a file opened for appending past the limit.
- A short write has other causes that a retry gets past, such as a write over the kernel's largest single transfer (about 2 GiB), or a file system that writes in pieces. Not retrying would turn those into failures that are not failures, against requirement 5, unless the rule is kept to the limit, which needs (b)'s look.
- **Limitation it leaves:** as (d), for writes that start at or past the limit (limit 0 included), and for files opened for appending or at an offset at or past it.

### (f) Look before each write, and make none that starts at or past the limit
This is (b) made complete. It was this record's X2 in its first revision. The command looks before each write to a regular file, as (b) does, and makes no write that starts at or past the limit it sees. That gives what (e) gives without (e)'s false failures: a write that starts below the limit is made, the kernel cuts it, and the next is not made.
- Every case of the tables above that does not involve a second process or a missing `/proc` then takes the "ignored" column, apart from the wording of the line.
- The internal error's line is covered if the panic hook looks too, which means reading `/proc` in the hook. That was not prototyped.
- The runtime's own message, as it aborts, is not covered.
- No new status, no `unsafe`, no crate, no second program.
- The cost of the look was not measurable in the prototype. So (f) meets requirement 6 as it is, and the variant of (a2) and (g) has nothing to save for it.
- **It predicts the kernel's answer instead of hearing it.** Another process can change the limit or the file between the look and the write, and the prediction can then be wrong in either direction:
  - the write is ended;
  - or, if the limit is raised or the file shrunk meanwhile, a write that would have fitted is refused. That is a status 2 that the operating system did not report, against requirement 5.
- **Limitation it leaves:** as (d), for the three cases of (b).

### (g) A child process makes every write to a regular file
The process that decides the status never writes a regular file itself. The idea is gcc's (see "What other compilers do"), and the coordinator asked for it to be weighed. It was X2 of the revision reviewed at `1087ea8`, and the findings below withdrew it.

**As written.**
- **The child.** For each write to a regular file, the command starts a child, which is the same file run again through `/proc/self/exe`. The child has the file as its standard output and a pipe as its standard input. The parent writes the bytes into the pipe and reads the child's `ExitStatus`.
  - The child exits 0: the bytes are written.
  - The child is ended by a signal: the write was not made.
  - The child exits otherwise: the write failed.
- **The writer mode.** The child is chosen by an environment variable holding the parent's process number, and takes the mode only when the command line has no words, the variable names the parent, and `/proc/self/exe` and `/proc/<parent>/exe` are the same device and inode.
- **The prototype.** The safe prototype (`std::process::Command`, `Stdio`, `ExitStatusExt`, `parent_id`) gave:
  - status 2 under limits 0 and 512 bytes, and status 0 under 1,024;
  - the source's status with standard error limited;
  - status 2 when `prlimit --pid` lowered the parent's limit to 0 before the child started;
  - 153 when `ulimit -p 1` refused the child.
- **The cost.** About 0.7 ms more for each build: 500 builds written by a child took 0.68 to 0.72 s, against 0.33 to 0.34 s written directly.

**What the reviews of `1087ea8` showed** (findings G1, G2, F1 and F2 under "Review"):
- **A user can reach the writer mode.** The reviewer's route: a process forked before its shell `exec`s the command has the command as its parent. With the variable set to that number, it meets all three conditions, copies its standard input to its standard output, and exits 0. C4 says a command line with no words is a usage error, with status 2. So the claim that no user can reach the mode was false, and the mode is not covered by any text of section 6.1.
- **The command's own child can fail the guard.** In each of these cases the child cannot read `/proc/<parent>/exe`:
  - the command's file is execute-only (mode 0111), which makes the process non-dumpable;
  - the command runs in a PID namespace without its own `/proc` ("/proc/1/exe: Permission denied");
  - the command is run through the dynamic loader. This is the guardian's case, argued, not run.

  The child then took the usage path and exited 2. Every `build` and `--help >file` gave 2 with no limit at all, where today's command gives 0. That broke requirement 5 and the claim that the command is "as today, not worse" without `/proc`.

**Repaired**, it would need two things:
- **An acknowledgement.** Once its guard holds, and before reading anything, the writer would send a fixed byte on its pipe to the parent. A child that exits without it would count as no child, and the parent would write itself, as today. That turns F1's cases into today's behaviour rather than a false status 2. It was not prototyped.
- **Specification text of the first row for the mode.** Nothing a user can arrange should select the mode, and the reviewer's route shows that any guard built on the process tree can be arranged. So section 6.1 would need a sentence that leaves unspecified what `vertex` with no words does when the variable names its parent and the parent runs the same file. That is G1's "smallest decision".

**What it would still leave:**
- the case where no child can be started or can acknowledge: no `/proc`, an execute-only file, a PID namespace without its own `/proc`, the loader, a limit on processes or memory;
- the internal error's line, written from the panic hook, which should not start a process;
- the runtime's own message as it aborts.

In each of these, a parent that is writing while a temporary file exists can be ended and leave that file.

**What it costs:**
- The 0.7 ms, which breaks requirement 6, or the variant, which avoids it.
- Under the variant, the command looks at `/proc/self/limits` first, about 4.5 µs. That gives up the case of a limit put on the process after it started, which was (g)'s one advantage over (f) in the `prlimit` row.

**Limitation it leaves:** as (d), in those cases.

## The live candidates side by side
(b), (c) and (e) are out: (b) is (f) without its cover of standard error, (c) needs `unsafe` and does less than (a1), and (e) fails requirement 5 or becomes (f). The rest:

| | (a1), X4 | (a2) with the variant, X6 | (f) | (g) repaired | (d) alone |
| --- | --- | --- | --- | --- | --- |
| Writes that get the accepted status under a limit | all: the executable, the usage, standard error, the internal error's line, the runtime's own messages | all, once re-executed | the executable, the usage, standard error; the internal error's line if the hook looks | the executable, the usage, standard error | none |
| Where it is still ended (153) | nowhere found | no `/bin/sh`; no readable `/proc`; the guard variable already set; a limit put on the process after it started; the command's file deleted since it started; a shell that refuses the `trap`; an `exec` that fails for another reason | a limit lowered, or the file appended to by another process, between a look and a write; no readable `/proc`; the runtime's own message | no child that acknowledges (no `/proc`, an execute-only file, a PID namespace without its own `/proc`, the loader, a limit on processes); the internal error's line; the runtime's own message | everywhere |
| A temporary file left by the limit | never | in those cases | in those cases | in those cases | yes |
| Requirement 1, O2 | yes | yes | yes | yes | yes |
| Requirement 2, C13 | yes | except in those cases | except in those cases | except in those cases | no |
| Requirement 3, no `unsafe` | **no: needs X3** | yes | yes | yes | yes |
| What the project can claim about `unsafe` afterwards | tripwires, not a proof: `forbid` in every crate but `vertex-xfsz`, by the compiler; that crate's pinned text and manifest, and a list of spellings refused in every file the test reads, by a test; review against a deliberate route; nothing about build flags, as today | as today: `forbid` in every crate, by the compiler, a tripwire that another crate's macro and an alias get past; nothing about build flags (the check of (a1), without an exception, would add its list) | as today | as today | as today |
| Requirement 4, the open case said | nothing open for v0.1; ADR-0010's question stays open, unsaid, for any other compiler (X4) | X5 | X5 | X5, and the mode's sentence | X5 |
| Requirement 5, no false status 2 | yes | yes | **no**, in a race | yes, with the acknowledgement | yes |
| Requirement 6, ordinary cost | yes: not measurable over 500 starts | yes with the variant: one read of about 4.5 µs; 1.1 ms under a limit | yes: not measurable | only with the variant: about 4.5 µs; 0.7 ms per write under a limit | yes |
| Specification text | none | X5 | X5 | X5, and a first-row sentence in 6.1 for the mode | X5 |
| Depends on | the C library's `signal`, already linked; a crate of one function, and a test that pins it | `/bin/sh`, `/proc`, the path of its own file | `/proc` | `/proc`, its own file readable, a second process | nothing |

**By `PILLARS.md`'s order:**
- **Security and correctness.**
  - (a1) gives the accepted status in every case found, and needs no text that withdraws a guarantee.
  - Its cost to security is one `unsafe` call, with constant arguments, reachable from no input, outside the code that reads the source. One crate leaves the compiler's tripwire, and the test's pin of its text takes its place there. In form (i) the compiler keeps `forbid` in every other crate. The test adds a tripwire for spellings no check looks for today: aliases and exported macros of inline assembly and `include!`, `path` attributes, doctests, build scripts. That tripwire could be had without X3 ("Follow-up" 7). Neither today's lint nor the test sees build flags, and neither stands against a deliberate route; review does.
  - In form (iii), the command's library and test crates keep `forbid` through an attribute whose presence rests on the test, and `--force-warn` lowers it where the table's holds.
  - In form (ii), the command's binary rests on the test alone, and `RUSTFLAGS` can lower `deny` there.
  - (a2) reaches the same state through an outside program, and only where that program and `/proc` are present.
  - (f) can refuse a write that fits.
  - (g) repaired needs a mode that a user can reach, and text to excuse it.
  - (d) keeps every departure.
- **Performance.** All are free for an ordinary run: (a1), (f) and (d) as they are, (a2) and (g) with the variant.
- **Developer experience.** (a1) and (f) give status 2 and a line, and nothing else changes. (a2) changes `argv[0]` in the re-executed process. (g) adds processes.
- **Reliability and maintainability.**
  - (a1), in form (i), is one function in a crate of one file with its own lint table, five lines of `Cargo.lock`, and a test that reads the workspace's sources. Form (iii) saves the crate and the lock's lines, and adds sixteen lines of `#![forbid(unsafe_code)]`, a rule that every new crate root of the command carries one, and a pin of all of `main.rs`. Form (ii) costs the compiler's tripwire in the command's tests and examples, and pins only the function.
  - The test adds rules for every module of the workspace, other tasks' included (see "Amendments").
  - (a2) is about forty lines and the parsing of two files of `/proc`.
  - (f) puts a look in every writer, and its failures can be shown only with a pause put in for the test.
  - (g) adds a mode, an acknowledgement and a sentence of the specification.
- **Independence.** (a1) uses a function the binary already imports, declared here rather than taken from the `libc` crate. (a2) depends on `/bin/sh`.

**Weighed again with the claim as small as it is.** In my judgement X3 is still worth it on the first pillar:
- **The claim was never larger.** `forbid` today is a tripwire that another crate's macro, an alias of `global_asm!` (a01, run on today's sources) and `--cap-lints` get past. "No `unsafe` anywhere, and the compiler checks it" was not true before X3. Review was what stood against a deliberate route, and still is.
- **What X3 changes in that, like for like.** The check's list of spellings is not X3's to credit: it could be added without X3, with an empty exception ("Follow-up" 7, and the table's column for (a2)). Compared with today plus that check, X3 makes the honest statement about `unsafe` smaller by one crate leaving `forbid`, `vertex-xfsz`, whose text the test pins instead, and by one `unsafe` call. That puts the keyword in the code twice, for the `unsafe extern` block and the call, where today it appears only in three comments.
- **What it buys**: a guarantee of the accepted specification (C13) kept, and the accepted status in every case found.
- **What refusing it gives up**: that guarantee, and, under X6, a command that depends on `/bin/sh` and still has residual cases.

So X3 makes the honest statement smaller by one crate and one call, which the test pins, in exchange for keeping C13. That is a judgement of the first pillar against itself, not a fact: I hold that keeping a guarantee of the accepted specification, and the accepted status in every case found, outweighs one call with constant arguments, reachable from no input, outside the code that reads the source.

**Which form.** Form (i), weighed on its merits by `PILLARS.md`'s order. The paths are not a merit: either form is a reviewed change, and (i)'s includes a pull request that adds `Cargo.lock` to the task's paths.
- **Form (ii) is out.** It leaves `main.rs` at `deny` with only the function pinned, and the command's tests and examples at `deny`.
- **Where (i) and (iii) are the same.** The `vertex` binary is three crates.
  - The compiler crate is under the workspace's table in both.
  - The command's library has `forbid` in both. In (iii) it comes from an inner attribute, which refused every route written in the sources that the table refused.
  - The binary's own crate is at `deny` in both, and the test pins it whole in both. In (i) that crate is `vertex-xfsz`, in (iii) `main.rs`.
  - In each, one edit turns the compiler's tripwire off, and the test catches it: in (i) an edit to `tools/cli/Cargo.toml`, in (iii) one to an attribute's line.
- **Security and correctness: (i) is stronger in two places.**
  - **A new crate root of the command without the attribute**, a test file, an example, a bench or a second binary, is held at `deny` by the compiler in (iii), not `forbid`, until the test is run. The test then fails and names the file. In (i) the table covers it at once. Shared modules such as `tests/common/mod.rs` are covered in both.
  - **`--force-warn unsafe_code` lowers (iii)'s attributes**, the library's included, where (i)'s table holds.
    - Given in `RUSTFLAGS`, it does what `--cap-lints` already does in both forms.
    - Given in a `.cargo/config.toml` written in the repository (the reviewer of `69c8895`'s a12), it is refused by the test, not by the compiler.

    So "as strong as (i) on every route written in the repository" was true of (iii)'s test, not of its compiler.

  Both differences are small: each is caught before merging, by the test that `orchestration/checks.sh` and CI run. But in each, (i) has the compiler where (iii) has the test.
- **Performance: no difference.**
- **Developer experience: (i) is better.** In (iii), every new test file must open with the attribute, and every edit to `main.rs` changes the test's copy of it. In (i), neither is needed: `main.rs` is free, and `vertex-xfsz` is pinned instead.
  - That freedom has one cost, which (iii) did not have. Nothing then pins the call as the first thing in `main`, and the soundness of the call depends on that position ("Why it is sound": one thread, no write before it). (iii)'s pin of all of `main.rs` kept it there. In (i), test 16 must check that `main` begins with the call (the reviewer of `e85f2f1`'s N4). With that check, (i) is no weaker there.
- **Reliability and maintainability: (i) costs a package**, two files and five lines of `Cargo.lock`. (iii) costs sixteen attribute lines, and an item of the check (item 5) whose first version had a hole, the attribute moved into a module. Neither is clearly smaller.
- **Independence: no difference.** Neither adds an outside dependency: `vertex-xfsz` is a path dependency inside the workspace.
- **Doctests are outside every form's `forbid`**, as they are outside today's. The test refuses the spellings of item 4 in every form.

(i) is stronger on the first pillar and no weaker on any other, given test 16's check on the start of `main`. Its cost is a package, five lines of `Cargo.lock` and a reviewed pull request that changes the task's paths. The package is a split that `docs/architecture/compiler.md` does not foresee ("Amendments"). A cost of process or size does not outweigh a difference in the first pillar ("never knowingly sacrifice security or correctness for speed or convenience"). So X3 takes (i).

**The coordinator's reading**, which they gave as a reading and not an instruction, was that (g) has lost its case: it needs a handshake and specification text to do what (f) does without either, and (a1), if permitted, makes X1 unnecessary and closes every case. On the evidence above I agree about (g) and (a1).
- I differ on one point. (f) does not do all that (g) does: it misses the two races, and it can refuse a write that fits.
- So if X3 is refused, I put forward (a2) with the variant, not (f). Once re-executed it is exactly (a1). It never refuses a write that fits. Its residual cases are environmental, or a variable the caller sets, or a limit put on the process after it started.

## The answers
Each is weighed as above. The specification text, where there is any, is quoted exactly as it would be applied in the commit that accepts it.

### X3 — One function, in a crate of its own, may use `unsafe`
**Status:** Accepted on 2026-12-10 in pull request #57, by the coordinator, on the guardian's report and the reviewer agent's approval of that pull request's head. First row: a specification guardian's report, a reviewer agent's approval, and a report to the owner, who may overrule it. The coordinator accepts it, and tells the owner after the merge ("What the owner is told at acceptance", below); it is not reserved to the owner. If the owner overrules it, X5 and X6 are put forward instead, and what that costs depends on when (the guardian of `e85f2f1`'s C1). Before the pull request of step (a) of "Follow-up" merges, nothing written is undone. After (a), a reviewed pull request takes `Cargo.lock` out of VTX-025's `allowed_paths` again. After (b), the harness's two lines and the root `Cargo.toml`'s comment are put back as well. After (c), the crate `vertex-xfsz`, the call in `main`, the test and the five lines of `Cargo.lock` are removed as well, and the root `Cargo.toml`'s header goes back to "Two packages" (the guardian of `1c1f464`'s P4-1). Each is done in a reviewed change before X5 and X6 are put forward. Proposed by VTX-025 in pull request #56, and put forward for acceptance by VTX-025 after that merged. It is implemented by VTX-025's third step, "Follow-up" (c) (see "Review"). Its form has been revised three times:
- after the reviews of `2b1ce59`, from the command's own lint table, form (ii), to a crate of its own, form (i);
- at the coordinator's request, before those reviewers saw `bbc4cba`, from (i) to form (iii);
- after the reviews of `69c8895`, back to (i), weighed on the merits alone ("Which form").

**Amended since acceptance**, each time as a first-row answer, with a guardian's report, a reviewer agent's approval and the owner told:
- in pull request #61, one claim is narrowed: a listed spelling fails the test when it is "added to a file the test reads", not "anywhere in the workspace's sources" ("What `forbid` and the check are");
- in pull request #66, put forward there and in force only once it merges: a change that removes or weakens the harness's checks that guard the exception, the two that make sure the test runs and rustdoc's count of doctests, is itself an amendment of X3 ("What happens when the test is not run");
- in pull request #75, merged as `84e305b`: ADR-0012's W4 amends X3, so that the crate `vertex-xfsz` also holds the command's start before the Rust runtime's, in a module `start` in safe code, with every `unsafe` of the crate in a module `linux`: nine `unsafe` and seven foreign functions. The whole amendment, sentence by sentence, is ADR-0012's "The complete amendment of ADR-0011 X3". Besides X3's answer, it changes the sentences on one function and one call in the status line, the summary, form (i) of (a1), "Why it is sound", "A declaration written here, or the `libc` crate", item 2 of "What `forbid` and the check are", the second claim under "So, with X3 in form (i) and the check", points 1 and 4 of "What the owner is told at acceptance", two rows of "Amendments" and "Consequences and risks". Items 3, 4, 5 and 7 of the check, and "Any other `unsafe` needs a decision of its own", stay as they are. Until VTX-026's implementing step merges, the code is as X3 was accepted, and the test of the sources checks that.
- in pull request #119, merged as `fdd121e`: ADR-0017's U1 amends X3, so that the crate `vertex-xfsz` also holds the entry point of the statically linked command (ADR-0015, option A): one `global_asm!`, in the module `linux`, behind `cfg(target_feature = "crt-static")`, counted by its name as an unsafe item. It narrows item 2 of the check, where `global_asm` occurred nowhere. The whole amendment, sentence by sentence, is ADR-0017's "What X3 then reads". VTX-035's implementing step put the entry in the code and changed the test of the sources as U1 says; before it merged, the code was as ADR-0012's W4 has it.
- in the pull request that adds RFC-0006, and in force only once it merges: RFC-0006 amends ADR-0012's W4, and so the start that X3 allows. Where a policy refuses `fcntl`, or `poll` fails with `EINVAL`, `ENOMEM` or `EAGAIN`, as at a limit of fewer than three open files, the start fills the descriptor or ends with status 2, where it left the runtime to abort. Where `poll` fails and `fcntl` is refused for one of the three, it still leaves them to the runtime. The counts of X3 do not change: nine `unsafe`, seven foreign functions, one structure and one `global_asm!`. The pinned text, the constants written by hand and the arguments of `fcntl` and `close` do. The whole amendment is RFC-0006's "What the records then read". Until VTX-049's implementing step merges, the code is as ADR-0017 has it, and the test of the sources checks that.

**Question.** May the workspace hold one function that uses `unsafe`, called first in `main` of the `vertex` command, to ignore SIGXFSZ?

**Answer: yes, in form (i) of (a1), and nothing more.**
- A crate `vertex-xfsz` at `tools/cli/xfsz/` holds `ignore_file_size_signal` and nothing else.
  - Its lint table is the workspace's with `unsafe_code = "deny"`, and the function alone carries `#[allow(unsafe_code)]`.
  - The function is compiled only for Linux x86-64. It holds one `unsafe extern "C"` declaration of the C library's `signal` and one call, `signal(SIGXFSZ, SIG_IGN)`, and elsewhere it does nothing.
- `vertex-cli` depends on it by path and calls it first in `main`. `vertex-cli` and `vertex-compiler` keep the workspace's lints, so `forbid`.
- A test in `tools/cli/tests/` pins the crate's text, and checks the workspace's sources and manifests for the spellings that (a1)'s "What `forbid` and the check are" lists.
- The root `Cargo.toml` keeps `unsafe_code = "forbid"` for the workspace.
- `Cargo.lock` gains the crate's entry, five lines. `Cargo.lock` is outside VTX-025's `allowed_paths`. Under `.claude/skills/vertex-next/SKILL.md` ("A task that cannot be done inside its `allowed_paths` needs its own reviewed pull request that changes the paths, before the code"), a reviewed pull request of its own adds it to them before the code. The coordinator has said it will make no change to this task's paths without telling the owner first.

Any other `unsafe` needs a decision of its own.

**Why the first row.** The table's first row names "a security boundary". The guardian of `2b1ce59` found the ban on `unsafe` to be one, around code that reads untrusted input, and held the first row required. X3 reverses an accepted decision, VTX-003's decision 3, which expected "a reviewed change to the root `Cargo.toml`". The root `Cargo.toml` is left saying `forbid`, which stays true of every crate but one.

**What the project can and cannot claim afterwards** is set out under (a1), "What `forbid` and the check are". In short:
- **It can claim tripwires against an addition that nobody meant or nobody read:**
  - `forbid` in every crate but `vertex-xfsz`, applied by the compiler to each crate's own code, as today;
  - that crate's text and its manifest, pinned by a test;
  - a list of spellings that the test refuses in every file it reads.
- **It cannot claim** that the sources hold no other `unsafe`, nor that `forbid` or the test stands against a deliberate route, which is review's to stop. It cannot claim that the files the test reads are all that rustc and Cargo compile. It cannot claim anything about build flags given outside the repository, which in form (i) is no worse than today.

**What the owner is told at acceptance.** This is the guardian of `69c8895`'s eleven points, corrected for form (i) and for the narrowed claim, with the guardian of `192061e`'s changes to points 8 to 10 and its points 12 and 13, and the guardian of `e85f2f1`'s additions to points 3 and 7 and its points 14 and 15. Points 3, 9 and 14 were corrected in pull request #61, after acceptance, as the guardian and the reviewer of `1c1f464` asked (P4-1, P4-2, P4-3 and R1, R4). The coordinator's report to the owner on pull request #57, posted at the merge, already gave each of the three as corrected, so the owner was told them in that form. Point 7 was corrected in pull request #61 too, after acceptance (the reviewer of `1c1f464`'s R5: only form (i) needs a package of its own). The coordinator's report on pull request #57 did not give that correction, so the owner is told of it by the coordinator's note on pull request #61. What pull request #61 adds beyond that is marked under point 8:
1. **The call.** X3 permits one `unsafe` call, `signal(SIGXFSZ, SIG_IGN)`, in a crate of its own, `vertex-xfsz`, called first in `main` of the `vertex` command.
   - That crate is at `deny`, and a test pins its whole text.
   - The compiler crate, the command's library and its binary keep `forbid` through the workspace's table.
2. **What it reverses.** It reverses VTX-003's decision 3, accepted in pull request #11, for that crate, and qualifies ADR-0010's requirement 6, "as the compiler must be". The root `Cargo.toml` still says `forbid`. It gets a comment naming the exception and ADR-0011, in the coordinator's reviewed pull request of "Follow-up" (b), before any implementer is briefed for X4 ("Follow-up" 6).
3. **Overruling it** means X5 and X6, which stay in this record as the fallback:
   - C13's guarantee is withdrawn under a limit on file size;
   - every status of sections 6.1 and 6.3 is qualified;
   - the command re-executes itself through `/bin/sh` when a limit is set, with residual cases.

   What else overruling costs depends on when:
   - before the pull request of step (a) of "Follow-up" merges, nothing written is undone;
   - after (a), a reviewed pull request takes `Cargo.lock` out of VTX-025's `allowed_paths` again;
   - after (b), the harness's two lines and the root `Cargo.toml`'s comment are put back as well;
   - after (c), the crate `vertex-xfsz`, the call in `main`, the test and the five lines of `Cargo.lock` are removed as well, and the root `Cargo.toml`'s header goes back to "Two packages" (the guardian of `1c1f464`'s P4-1).

   Each is done in a reviewed change before X5 and X6 are put forward.
4. **The declaration is written in the repository** rather than taken from the `libc` crate, against the letter of `PILLARS.md` line 17 ("Prefer audited dependencies over unsafe reinvention"). The crate's `signal` is itself `unsafe` to call, so the crate would not remove the exception. It would be the first external crate, and it runs a build script.
5. **It is a precedent.** ADR-0010 left C2's closed standard output open for the same reason, the absence of `unsafe`, and a later case may ask for the same.
6. **The claims, narrowed.** `forbid` and the test are tripwires against an addition that nobody meant or nobody read, not a proof that the sources hold no other `unsafe`. What stands against a deliberate route is review.
   - `forbid` was no more than that before X3. Another crate's macro, an alias of `global_asm!` (a01, which passes fmt, clippy and rustdoc on today's lint tables), doctests and `--cap-lints` all get past it today.
7. **The form.** (i) was taken over (iii) on the first pillar. In (iii), new crate roots of the command and `--force-warn` rest on the test rather than the compiler. (i) needs a reviewed pull request that adds `Cargo.lock` to the task's paths, and test 16 must check that `main` begins with the call, which (iii)'s pin of `main.rs` gave.
   - (i) adds a third package to the workspace. `docs/architecture/compiler.md` line 3 says: "Rust bootstrap can be a workspace with compiler library and CLI; split crates only when interfaces justify it." The split here is not for an interface, which is one function. It is for the lint table, which Cargo sets for a whole package, so in form (i), the form X3 takes, the exception needs a package of its own, while forms (ii) and (iii) give `vertex-cli` a lint table of its own instead ("Three forms"; "Amendments").
8. **New rules for the whole workspace**, other tasks' modules included. These are items 2 to 4 of the check under (a1), as the Amendments row states them. In every Rust source and manifest of the repository:
   - in Rust sources, outside comments and literals, the keyword `unsafe` and the identifier `unsafe_code` occur only in the exception;
   - the identifiers `asm`, `global_asm`, `naked_asm`, `include` and `macro_export` occur nowhere in Rust sources, as ordinary names too;
   - `path` and `doc` occur in no attribute, `cfg_attr` included;
   - every manifest except the exception's takes `[lints] workspace = true`, the exception's lint table is the workspace's with `unsafe_code = "deny"`, and the root keeps `unsafe_code = "forbid"`;
   - no manifest declares a build script or a proc-macro crate, no package has a `build.rs` at its root, and there is no `.cargo/config.toml` or `.cargo/config` anywhere in the repository;
   - every code fence in a doc comment is tagged `text`, there is no indented code block as CommonMark reads one, and there is no block doc comment.

   What they cost:
   - `asm` and `include` are refused even as ordinary names. `asm` is a natural module name inside VTX-028's paths (`compiler/codegen/x86_64/`).
   - `doc` in any attribute refuses `#[doc(hidden)]`.
   - A code fence tagged `sh`, `toml` or `ignore`, which rustdoc does not compile, is refused.
   - A redundant `#![forbid(unsafe_code)]` anywhere in the workspace is refused.
   - No package but `vertex-xfsz` can have a lint table of its own.
   - A later task that needs any of them must change the test, so it needs the test file in its `allowed_paths`, and a reviewed change. VTX-028's paths do not include it.
   - A decision that takes ADR-0010 C2's option (c), a `--version` line, and prints the git revision in it would need a build script, which the test refuses.

   No rule is narrowed. Narrowing `include` to its invocations and `use` declarations misses a route that passes today's compiler (a13, under (a1)).

   Added by pull request #61, after acceptance, so not among what the owner was told then. The owner is told of them by the coordinator's note on that pull request:
   - In every Rust source, no attribute holds a macro's metavariable (`$`), `cfg_attr` included, since once the macro is expanded it may stand for `path` or `doc`. It costs a `macro_rules!` that passes an attribute, or part of one, through a metavariable, such as `$(#[$m])*`, of which today's sources have none.
   - Narrowing a rule is an amendment of X3, a first-row answer, with a guardian's report, a reviewer agent's approval and the owner told, and the probes run again; adding a spelling is an ordinary reviewed change to the test. This replaces "and a reviewed change" above.
   - Every symbolic link below the root is refused, whatever it leads to, and nothing is read through one, since rustc and Cargo follow links and a rule that matches a path by its name, such as item 3's on `.cargo/`, would not see where one leads (the reviewer of `6be7420`'s R61-3, probe S2). It costs a symbolic link anywhere in the repository, of which it has none.
   - A directory below the root that the test cannot read, an entry it cannot examine, a name that is not UTF-8, a Rust source or manifest that it cannot read or that is not a regular file, such as a FIFO, and a manifest that its reader of TOML 1.0 does not read, which includes one holding a value more than 128 deep, each key of a table header or a dotted key counting as one level and each array as one, are refused (keys are counted since the reviewer of `6be7420`'s R61-5, and a name that is not UTF-8 is refused since the implementing step's survey of round four, w05c). It costs a manifest that Cargo reads but TOML 1.0 does not allow, or nested that deep, and a name that is not UTF-8, of which the repository has none.
   - The exception's manifest, `tools/cli/xfsz/Cargo.toml`, equals the test's copy of it byte for byte, as its source does, so that it can name no other file for Cargo to compile (the reviewer of `6be7420`'s R61-1, probe S4b). It costs any change to that manifest, a comment included, without the same change to the test's copy in `tools/cli/tests/source_rules/pinned.rs`; and since item 3 makes the exception's lint tables follow the workspace's, a change to the root's `[workspace.lints]` now needs the exception's manifest and that copy changed with it.
   - In every other manifest, a target's `path`, in `[lib]`, `[[bin]]`, `[[example]]`, `[[test]]` or `[[bench]]`, is a string that ends in `.rs`, does not begin with `/`, and has no segment `..`, `target` or `.git`, so that it names a Rust source below the manifest that the test reads (the reviewer of `6be7420`'s R61-1, probe S4). In the root's manifest it names no file directly in the root, in any spelling (`lib.rs`, `./lib.rs`), since no Rust source may lie there (the reviewer of `a156f5c`'s R61-7). It costs a target whose file is named otherwise, `lib.RS` included, or lies below a directory named `target` or `.git`, or, in the root's manifest, directly in the root, of which the repository has none.
   - A Rust source that begins with a byte-order mark, or whose first line rustc 1.100.1 takes as a shebang and leaves out, is refused: one that begins with `#!` not followed by `[`, once white space and comments other than doc comments are set aside as rustc sets them aside. `#!` followed by `[`, on its line or a later one, is read as an inner attribute, as rustc reads it (the reviewer of `6be7420`'s R61-2, probe S1 with and without a byte-order mark). It costs a shebang line and a byte-order mark in a Rust source, of which the repository has none.
   - A manifest with a `[project]` table, which Cargo 1.100.1 still reads as `[package]`, is refused (the reviewer of `6be7420`'s R61-4, probe S3). It costs that old spelling, of which the repository has none.
   - No Rust source lies directly in the repository's root, a crate root or not: from a crate root there, `mod target;`, or `mod x;` inside an inline `mod target { … }`, is read from the root's `target/`, which the test does not read, and rustc 1.100.1 read it there while the test passed (the reviewer of `a156f5c`'s R61-7, probe ROOTPKG and its inline form). From any other directory no `mod` declaration reaches the root's `target/` or `.git/` without `#[path]`, which item 2 refuses: rustc 1.100.1 looked for a module of `foo.rs` in `foo/`, and for one of `compiler/lib.rs` in `compiler/`, inside an inline `mod target` too, and `.git` is no module's name. It costs a crate root or any other Rust source kept at the repository's root, of which there is none.
   - No file named `rust-toolchain` or `rust-toolchain.toml` lies anywhere below the root: rustup reads one in the directory Cargo is run from or in any above it, before its default, so one at the root could choose a nightly toolchain, on which a `#![feature]` that the stable channel refuses compiles (the reviewer of `a156f5c`'s R61-8, probe TOOLCHAIN). Nobody ran that end to end: no nightly toolchain is installed, and none is to be; the implementing step saw rustup 1.29.3 report such a file, at the root and in `compiler/`, as overriding its default. It costs pinning the toolchain by such a file, which the repository does not do.
   - Every path by which a manifest names a package's directory for Cargo to load, that is a dependency's `path` in every table of dependencies, `[target]`'s and `[workspace.dependencies]` included, a `[patch]` or `[replace]` entry's `path`, a workspace member or default member, and `package.workspace`, leads to a manifest the test reads, read from the manifest's directory as Cargo reads it: it does not begin with `/`, holds no `*`, `?` or `[`, does not climb out of the repository with `..`, and does not lead under the root's `target/` or `.git/`, which the test does not read (the implementing step's survey of round four: a dependency or member under the root's `target/` or outside the repository, m16 to m18, m21 to m23 and m38, passed the test while Cargo 1.100.1 compiled its `unsafe` block under its own lint table). It costs a package outside the repository or under `target/` or `.git/`, an absolute path, and a glob in `members`, of which the repository has none.
   - The identifiers `vertex_xfsz` and `ignore_file_size_signal` occur once each in `tools/cli/src/main.rs` and in no other Rust source but the exception, and `main` occurs once in `main.rs`, comments and literals set aside. It costs either name anywhere else, for anything, and a second `main` in `main.rs`, under `cfg` or made by a macro.
   - The root's `unsafe_code` is `"forbid"` or `{ level = "forbid" }`, and `unsafe-code` beside it is refused. It costs nothing: Cargo reads `unsafe-code` as the same lint.
   - `build = false` declares no build script, as Cargo reads it, and any other value of `build` declares one; a `build.rs` at a package's root is refused whatever `build` says. It costs a `build.rs` kept beside `build = false`, which Cargo 1.100.1 did not compile.
   - A lifetime or a label named `asm` or `include`, such as `'asm`, is not an identifier in item 2's sense, and passes. It costs nothing, and opens nothing: neither names a macro or a path.
   - A raw identifier is read as its name, as rustc reads it, and `r#unsafe` is counted as the keyword `unsafe` too, although rustc reads it as an ordinary name: `let r#unsafe = 3u8;` compiles, and a macro that writes `$k { 1u8 }`, called as `m!(r#unsafe)`, is parsed as a struct and not as an `unsafe` block. Counting it refuses a name nobody needs, so that the count does not rest on that reading. It costs `r#unsafe` as a name.
   - Item 4 reads each run of `///` lines, or of `//!` lines, with nothing between them but other comments and white space, on its own, whatever rustdoc joins it to, with one space taken off after each marker: every line with text begins with that space, a line of white space alone being blank, white space as Rust's `str::trim` reads it (Unicode's White_Space, so no-break spaces and form feeds too); no line holds a tab; a code fence, three or more backticks or tildes, is tagged exactly `text` once spaces are trimmed, so that `ignore`, alone or after `text,`, is refused although rustdoc compiles neither, is not opened on a list marker's line, holds no line indented less than its opening line, and is closed in its run by a line of the same character, at least as long, with nothing after it but spaces; no line that begins with a fence's marks, a closing line included, once its spaces and, outside a fence, its list markers are set aside, is indented four columns or more, counted after the one space is taken off; and, outside a fence, no line begins with `<` or `>` once its spaces and list markers are set aside, no list marker is followed by five spaces or more and then text, a list marker being `-`, `+`, `*`, or one to nine digits and `.` or `)`, followed by a space; and a line indented four columns or more comes straight after a plain line of its run, one that begins, after its spaces, with a letter, as Rust's `char::is_alphabetic` reads it (Unicode's Alphabetic, not only ASCII), or with a backtick that does not begin a fence; inside a `text` fence, a line indented four columns or more needs no plain line before it. There is no bound on the depth of lists. It costs a fence or a paragraph that rustdoc joins across an attribute, or between an item's outer and inner documentation, and reads as no code, when one run alone breaks a rule; a tab anywhere in a doc comment; a tag such as `text,ignore` or `Text`; an HTML block, a block quote, and any line that begins with `<` or `>`; a fence opened on a list item's first line; and a line indented four columns or more after a list item's first line, a link definition, a table's row that begins with `|`, or a paragraph's line that begins with a digit or a mark, such as `1 apple` or `(a)`, where rustdoc reads no code: CommonMark reads it as that line's continuation, and pulldown-cmark as another row of the table. A table's row that begins with a letter is plain, so the line after it passes. After a heading or a thematic break such a line is code to rustdoc 1.100.1, and is refused as it must be. Today's sources pass. Of 6,000 comments shaped like today's, generated by the implementing step, 336 were refused with no doctest, all by the rule on lines indented four columns or more. The prober of `190bf2a`, with its own generator, found 711 of 5,171 comments without a doctest refused (13.7%), nearly all from two of its own edits (a line's leading space removed; an indented continuation after a line that is not plain, or at the first line), and none of 1,098 unedited runs taken from the repository.
   - Not closed: a `[workspace]` in a manifest below the root is not refused. Such a package takes its own workspace's lints, and item 3 sees only its `[lints] workspace = true`. Cargo run at the root refused two workspace roots; run inside the package, it built an `unsafe` block under that package's own `unsafe_code = "allow"`. Its Rust sources are read by items 1, 2 and 4 like any other, so the keyword `unsafe` in them is still refused. This qualifies "No package but `vertex-xfsz` can have a lint table of its own" above: it holds for every package of this workspace, and not for a package that declares a workspace of its own below the root.
   - Not closed: a dependency on a registry or a git repository names no path, and passes the test, which reads nothing of it (the survey's m20). `--locked`, which `checks.sh` and CI pass to Cargo, refuses it unless the same change adds it to `Cargo.lock`, and review stands against that; the harness allows no external crate (`.claude/skills/vertex-task/SKILL.md`).
   - Not stopped by the test: a build output kept as a tracked file under the root's `target/`, which the test does not read. In a fresh clone, as CI makes one, Cargo 1.100.1 took the compiler's tracked outputs as fresh, since git writes `compiler/` before `target/`, and the five checks of `orchestration/checks.sh` that run Cargo passed on a command library that calls a function no tracked source holds (the implementing step's run in round five). Such files are added by force, since `.gitignore` leaves `target/` out; review stands against them. The test still does not read `target/`; since pull request #63 (`ce14dbb`) a check of the harness, `orchestration/check_before_cargo.sh`, which `orchestration/checks.sh` and CI run before Cargo, fails when git tracks anything under the root's `target/`.
9. **The safeguard is so far a stand-in.** The Rust test comes with the implementation, and must fail on the probes "Follow-up" 2 lists. X4's code does not merge while the Rust test passes any of them (the guardian of `192061e`'s M2). Narrowing what X3 promises instead would be an amendment of this first-row answer, with all three steps of the first row: a guardian's report, a reviewer agent's approval and the owner told (the reviewer of `e85f2f1`'s N1; the guardian of `1c1f464`'s P4-2).
10. **The coordinator's follow-up pull requests**, in this order ("Follow-up"):
    - (a) after the owner is told, by a report posted on pull request #57, the one that adds `Cargo.lock` to the task's paths, which cites that report ("Follow-up" 1);
    - (b) the harness's two statements of the rule, which also brief implementers on the rules of point 8, not only on the exception, and the root `Cargo.toml`'s comment, which is made ("Follow-up" 5 and 6). It merges before any implementer is briefed for X4.
11. **The reviews.** It rests on same-vendor agent reviews only.
12. **Requirement 4 is knowingly not met in the specification's text** (X4). With X4, the text leaves ADR-0010's open question open for every compiler other than this one, and does not say so. Nothing is open for a user of v0.1, and no VTX-011 fixture may assume either reading for compilers in general ("Follow-up" 4).
13. **X4 applies to the whole process.** A `kill -XFSZ` from another process is ignored, and any child the command later starts would inherit the ignored signal. The command starts none today. No text governs either.
14. **What can be refused on its own**, without refusing X3:
    - **the form.** X3 then falls back to form (iii), which the coordinator weighs again, with what it gives up stated in "Which form";
    - **some of the check's rules for the whole workspace** (point 8): those on identifiers, attributes, code fences, build scripts and Cargo configuration. The pin of `vertex-xfsz`'s text would remain, and the claim on spellings under (a1) would be narrowed to match, as an amendment of X3. The counts of `unsafe` and `unsafe_code` and the rule that every other manifest takes the workspace's lints go only with X3: they are what makes "every crate but `vertex-xfsz` keeps `forbid`" a tested statement, and refusing them would narrow all three claims under (a1), not only the one on spellings (the guardian of `1c1f464`'s P4-3; the reviewer of `1c1f464`'s R1);
    - **the hand-written declaration.** The `libc` crate's declaration of `signal` would replace it. The call stays `unsafe`, and the workspace gains its first external crate, with a build script (point 4).
15. **What X3 and X4 buy.** C13's guarantee is kept under a limit on file size, every case found gets the accepted status, and `build` leaves no temporary file behind when a write passes the limit.

**What would change it:**
- the owner's overruling;
- the pull request that adds `Cargo.lock` to the task's paths not being approved, which would leave form (iii) for the coordinator to weigh again, with what it gives up stated in "Which form";
- a standard library that gains a safe way to ignore a signal, which would make X3 unnecessary;
- evidence that the call is unsound on the target.

### X4 — The command ignores SIGXFSZ
**Status:** Accepted on 2026-12-10 in pull request #57, together with X3, by the coordinator, on the guardian's verdict and the reviewer agent's approval of that pull request's head. Second row: no specification text. The accepted text already says what follows from a write that fails and is reported: row 2 and the last sentence of section 6.3 for the output, C2 for the usage, C13 for standard error. X4 makes the command conform to it. Proposed by VTX-025 in pull request #56, and put forward for acceptance by VTX-025 after that merged. It is accepted knowing that requirement 4 stays unmet in the specification's text for every compiler other than this one (below). It changes the command, so under the board's acceptance it is not implemented before it is accepted, and no conformance fixture relies on it. It is implemented by VTX-025's third step, "Follow-up" (c), tests first (see "Review"). If the owner overrules X3, X4 falls with it.

**Question.** Should the command keep SIGXFSZ from ending it, and how?

**Answer: yes, by option (a1), in X3's form.** `main` calls `vertex_xfsz::ignore_file_size_signal` before anything else, so a write past the limit fails with `EFBIG` and is reported like any other:
- `build`: status 2 after the four phases and after code generation (C16), `vertex: <output>: cannot write the output: <reason>`, and the temporary file removed. The wording is not normative (C5).
- `--help` and `-h`: status 2, with what fitted left in the file.
- Standard error: what does not fit is lost, and the status is unchanged (C13).
- The internal error's line: status 3 (O6, C12).

It ends the command's departure from C13. For `build` and `--help`, it gives the accepted outcome under either reading of "What the accepted text says": nothing then ends the process, so whether being ended would have departed no longer arises for this command. It does not choose a reading. ADR-0010's open question stays open in the text for any other compiler. This record does not decide it, and deciding it would be a question of the first row.

**Requirement 4 is met for a user of v0.1, and knowingly not met in the text.**
- With X4, the specification's text leaves ADR-0010's question open for any compiler other than this one, and does not say so. Requirement 4 asks that it say so.
- I do not propose a sentence for it:
  - v0.1 has one compiler. For its users nothing is left open: X4 gives the accepted outcome under both readings, and the limitation statement says what the command does.
  - A sentence saying the case is open would bound what conforming means for every compiler under a limit on file size. That is first-row text, for a reader v0.1 does not have.
  - The question stays recorded where a later compiler's author, or VTX-011, would look for it: ADR-0010's "Open question: a limit on file size" and this record.
- **What would change this:** a second compiler, or a conformance test that runs one other than this command. Either would need the sentence, at the first row.
- **What the acceptance of X4 carries** (the guardian of `192061e`'s three requirements on L4):
  - X4 is accepted knowing that requirement 4 stays unmet in the specification's text for every compiler other than this one;
  - the owner is told (point 12 of the list under X3);
  - no VTX-011 fixture assumes either reading of ADR-0010's open question for compilers in general ("Follow-up" 4).

**What a user would see change:**
- `build` under a limit smaller than the executable: status 2 and a line, and no temporary file, where today it is ended (153) and leaves one.
- `--help >file` under a limit the usage would pass, `>>file` past it included: status 2, where today it is ended.
- `check`, `build` and a usage error with standard error a file at its limit: their own status, with what does not fit lost, where today they are ended.
- A SIGXFSZ sent by another process (`kill -XFSZ`) is ignored, where today it ends the command. Any child the command later starts would inherit the ignored signal; it starts none today. No text governs either.
- Nothing else changes, and nothing measurable with no limit. A parent that already ignores or blocks SIGXFSZ sees no change.

**What would change it:** X3 overruled by the owner; then X5 and X6.

**Specification text.** None.

### X5 — What the specification says if X3 is refused
**Status:** Proposed, only for the case that X3 is refused. X3 is accepted, so X5 is not taken. It stays in this record, unchanged, as the fallback if the owner overrules X3, and is then put forward for acceptance in a pull request of its own, with its text applied. First row, with a report to the owner, who may overrule it.
- It **withdraws a guarantee**: C13's "The status does not depend on whether standard error can be written" stops holding under a limit on file size.
- It **qualifies every status that sections 6.1 and 6.3 give**, and O7's "exactly when".
- For `build` and `--help` it settles, in words, what the accepted text leaves open.

**Question.** If the command cannot keep SIGXFSZ from ending it in every case, may a conforming compiler be ended by the operating system instead of exiting with a status of section 6.3?

**Answer: yes, and the specification says so.** The two outcomes are named, O2 is restated for both, and which one happens is left open.
- **Why not require status 2 always.** Without X3, no option closes every case. (a2), (f) and (g) each leave the cases the table above names, and requiring status 2 would make the command depart from the text in exactly those cases.
- **Why not leave the text as it is.** For standard error, today's command departs from C13, and under X6 it still would in X6's residual cases. A departure that is known and kept belongs in the text (requirement 4).

**What a user would see change:**
- **The specification** no longer promises, under a limit on file size:
  - the status of section 6.3 when standard error cannot be written (C13);
  - status 0 or 2 for `--help` (C2);
  - status 2 whatever the source contains for a usage error (C4);
  - the status 2 of C8, C9, C17 and C18;
  - the status 3 of O6 for a panic and of Z4 for a limit of code generation;
  - O7's rule that `check` and `build` give status 1 for the same sources.
- **The command**, with X6: what X6 says; without X6: nothing.

**Specification text.** Three changes, and the header.

1. Section 6.3, a new paragraph at the end of the section, directly after the paragraph that ends "Any other failure to read the source or to write the output that the operating system reports to the compiler, such as a full disk or a quota, is status 2.":

   > A limit on the size of the files a process may write, such as the one `ulimit -f` sets (`RLIMIT_FSIZE`), applies to the compiler's writes to regular files: the temporary file of `build`, and standard output and standard error when either is a regular file. When a write would pass that limit and the operating system reports the failure to the compiler, the outcome is the one sections 6.1 and 6.3 give for any other write that fails. The operating system may instead end the compiler, as Linux does by sending it the signal SIGXFSZ, whose default action ends the process. Which of the two happens is not specified. A compiler ended in this way exits with none of the statuses of this section, so each status that sections 6.1 and 6.3 give, and O7's rule that `check` and `build` exit with status 1 for the same sources, holds only for a compiler that is not ended in this way. The output path still names what it named before the build or the complete executable, and a temporary file may remain, as O2 allows (X5).

2. Section 6.1, the bullet of C2. The old words "exit with status 0, or with status 2 if the usage cannot be written." become:

   > exit with status 0, or with status 2 if the usage cannot be written, unless a limit on file size ends the compiler with neither (section 6.3, X5).

3. Section 6.3, the paragraph of C13. The old words "This is the rule of section 5.2 for a trap." become:

   > This is the rule of section 5.2 for a trap. What a limit on file size does to the compiler is given at the end of this section (X5).

The specification's header changes in the same commit:
- "the Claude coordinator for ADR-0009 and ADR-0010." becomes "the Claude coordinator for ADR-0009 to ADR-0011.";
- "Decision records: ADR-0002 to ADR-0006 and ADR-0008 to ADR-0010 in `docs/decisions/`." becomes "Decision records: ADR-0002 to ADR-0006 and ADR-0008 to ADR-0011 in `docs/decisions/`."

**How the texts are placed:**
- **The exception for `--help`** sits on the clause it qualifies, "or with status 2 if the usage cannot be written". The sentence on a closed standard output is left alone, since a closed descriptor 1 is `/dev/null` to the runtime and is not limited.
- **C13's sentence and "This is the rule of section 5.2 for a trap." are left as they are.** The cross-reference follows them and says only where the text gives what a limit on file size does to the compiler. It neither carries an exception into section 5.2 nor implies, by contrast, that a trap has none: section 5.2 under a limit is VTX-028's to decide.
- **The other statuses are not edited one by one.** The new paragraph says that it qualifies each of them. "Amendments" lists them.
- **No fact about a shell is normative.** The text names SIGXFSZ as Linux's way, not as a requirement, and does not say what a shell reports.
- **It says "regular files"**, because only regular files were seen to be limited, and the operating system decides which files are. It names standard output and standard error only "when either is a regular file", since they are often a terminal or a pipe.
- **It does not say "unless the signal is ignored or blocked".** Both give the reported failure: ignored in these runs, blocked in the runs of the reviewer of `2b1ce59`. But ignoring or blocking it is the parent's doing, and the text says what the compiler's outcomes are.

**Applied to a scratch copy** of the specification at `2b1ce59`, unchanged since `b9ec42b`, with this revision's first and third texts:
- each of the five old texts and anchors occurs exactly once;
- section 6.3 ends with the new paragraph;
- "X5" appears nowhere in section 5;
- the diff is the five changed or added lines;
- the 27 rows that begin with `` | ` `` are identical, so no row of the table of kinds changes.

**What would change it:** X3 accepted, which makes X5 unneeded. That has happened, so X5 is not taken. It is kept rather than withdrawn, as the fallback if the owner overrules X3.

### X6 — What the command does if X3 is refused
**Status:** Proposed, only with X5. X3 is accepted, so X6 is not taken. It stays in this record, unchanged, as the fallback with X5 if the owner overrules X3. Second row: no specification text beyond X5's, and no ground of refusal added. Its status 2 is reported by the operating system, as row 2 needs.

**Question.** Without `unsafe`, how should the command keep SIGXFSZ from ending it where it can?

**Answer: option (a2) with the variant.** First in `main`, before the worker thread starts and before any write:
1. Read `/proc/self/limits`. If the soft limit on file size is unlimited, or the file cannot be read, go on.
2. Read `/proc/self/status`. If `SigIgn` or `SigBlk` has SIGXFSZ's bit (bit 24), go on. A blocked signal gave the "ignored" column in the reviewer of `2b1ce59`'s runs.
3. If the guard variable is set, go on. That bounds the re-execution to one round.
4. Otherwise, set the guard variable and replace the process, with `CommandExt::exec`, by `/bin/sh -c 'trap "" XFSZ; exec "$0" "$@"'` followed by the path `current_exe` gives and the command's arguments. If the `exec` fails, go on.

Where the re-execution happens, the command then does what X4 describes, in every case.

**Why (a2) and not (f) or (g)**: see "The live candidates side by side". (a2) gives (a1)'s state wherever it runs. It never refuses a write that fits. It adds no mode and no text beyond X5's. It costs nothing measurable when no limit is set.

**What a user would see change:**
- Under a limit in force as the command starts: what X4 lists, if `/bin/sh` and `/proc` are there.
- The command runs a second time, through `/bin/sh`, about 1.1 ms more, and `argv[0]` is the path of its file.
- With no limit: one read of `/proc/self/limits`, nothing measurable.

**What it does not catch**, where X5's text applies:
- no `/bin/sh`;
- no readable `/proc`;
- the guard variable already set by the caller;
- a limit put on the process after it started;
- the command's file deleted since it started;
- a shell that refuses the `trap`;
- an `exec` that fails for another reason, such as an argument list too long.

**What it does instead of what was asked**: if the command's file was replaced since it started, the re-execution runs the file now at that path, which may be another version of the command.

**What would change it:**
- A judgement that an outside program in the command's path costs more, by security or independence, than the statuses it restores. Then (d) alone: X5 without X6.
- (f) if a race that refuses a write that fits is judged rarer than the residual cases of (a2).

**Specification text.** X5's.

## The limitation for a user of v0.1
VTX-011 carries one of these into the evidence for the release gate, according to what is accepted.

**If X3 and X4 are accepted and X4 is implemented:**

> Under a limit on file size (`ulimit -f`, `RLIMIT_FSIZE`), the `vertex` command of v0.1 ignores the signal SIGXFSZ, so a write past the limit fails and is reported as any other failed write. `build` and `vertex --help` or `-h` exit with status 2 when the executable or the usage cannot be written within the limit. The output path names what it named before, the temporary file of `build` is removed, and a usage cut off by the limit leaves in the file the bytes that fitted. When only standard error is limited, the command exits with its usual status and what does not fit is lost. A SIGXFSZ sent to the command by another process is ignored as well. As after any failure (O2), a temporary file named `.vertex-<process>-<16 hexadecimal digits>.tmp` can remain in the output's directory if its removal fails, or if a signal ends `build` at any time while the file exists.

**If X3 is refused, and X5 and X6 are accepted and X6 is implemented:**

> Under a limit on file size (`ulimit -f`, `RLIMIT_FSIZE`) that is in force when it starts, the `vertex` command of v0.1 starts itself again through `/bin/sh` with the signal SIGXFSZ ignored, and then reports a write past the limit as any other failed write. `build` and `vertex --help` or `-h` exit with status 2 when the executable or the usage cannot be written, removing the temporary file of `build`, and the usual status is kept when only standard error is limited. If the command's file was replaced after it started, the file then at its path is the one that runs again, which may be another version.
>
> Where the re-execution cannot be done, the command can be ended by SIGXFSZ, which dash and bash report as status 153, with none of the statuses of section 6.3, in the cases (d) lists. That is so when:
> - there is no `/bin/sh` or no readable `/proc`;
> - the variable `<the guard variable's name>` is already set;
> - the limit was put on the process after it started;
> - the command's file was deleted since it started;
> - the shell refuses the `trap`;
> - the `exec` fails for another reason, such as an argument list too long.
>
> When `build` is ended, a temporary file named `.vertex-<process>-<16 hexadecimal digits>.tmp` remains in the output's directory, with the output's mode and at most the limit's size. Under a limit of 0 it is empty. Otherwise it holds the first bytes of the executable, which `file` describes as a complete executable. Later builds do not remove it, and it may be deleted. As after any failure (O2), such a file can also remain if its removal fails, or if another signal ends `build` while the file exists. The output path is never damaged. A parent that ignores or blocks SIGXFSZ (in a shell, `trap '' XFSZ` before running `vertex` ignores it) gives the usual status in every case.

**If X3 is refused and X5 is accepted without X6, or X6 is not implemented:** option (d)'s statement.

**If neither X3 nor X5 is accepted**, the command stays as it is, and the text as it is:
- (d)'s statement holds;
- for standard error, each 153 is a departure from section 6.3 (C13) that conformance does not test;
- for `build` and `--help`, whether it departs from section 6.1 and row 2 of 6.3 stays open.

The statement for VTX-011 is (d)'s, with those two sentences added.

## Follow-up
Under the board's acceptance of VTX-025, the record merged as Proposed, in pull request #56. Then its acceptance merges, before any code is written: the pull request that puts X3 and X4 forward ("Decision evidence"). Then the command changes, tests first.

**After the acceptance of X3 and X4, in this order.** No implementer is briefed for X4 until (b) has merged, and no code for X4 is written until (a) and (b) have merged.
- **(a) The owner, then the paths.** The coordinator tells the owner of X3 and X4 (the list under X3), in a report posted in the repository, on pull request #57, before the next pull request opens. Then it opens a reviewed pull request of its own that adds `Cargo.lock` to VTX-025's `allowed_paths`, and that pull request cites the report (item 1 below; the guardian of `e85f2f1`). `.claude/skills/vertex-next/SKILL.md` asks for that before the code, and the coordinator has said it will make no change to this task's paths without telling the owner first.
- **(b) The harness and the root `Cargo.toml`.** The coordinator's reviewed pull request changes the harness's two statements of the rule, so that they state the exception and brief implementers on every one of the check's rules for the whole workspace, the rule on manifests included, as the Amendments row states them. It also adds the root `Cargo.toml`'s comment (items 5 and 6). The header of the root `Cargo.toml` says "Two packages" (its line 3). That stops being true when `vertex-xfsz` lands in step (c), and the coordinator makes it true then, since the root `Cargo.toml` is outside VTX-025's paths (the guardian of `e85f2f1`). This pull request merges before any implementer is briefed for X4.
- **(c) The implementing step**, VTX-025, in `tools/cli/` and `Cargo.lock`, tests first (item 2). Its tests are written first, and each is shown to fail without the change, except the guards item 2 names. X4's code does not merge while the Rust test passes a probe that test 16 lists. Narrowing what X3 promises instead would be an amendment of a first-row answer, with all three steps of the first row: a guardian's report, a reviewer agent's approval and the owner told (the reviewer of `e85f2f1`'s N1; the guardian of `1c1f464`'s P4-2).

If the owner overrules X3, X3 and X4 are not implemented, and X5 and X6 are put forward instead (item 1). What that costs depends on when (the guardian of `e85f2f1`'s C1):
- before the pull request of (a) merges, nothing written is undone;
- after (a), a reviewed pull request takes `Cargo.lock` out of VTX-025's `allowed_paths` again;
- after (b), the harness's two lines and the root `Cargo.toml`'s comment are put back as well;
- after (c), the crate `vertex-xfsz`, the call in `main`, the test and the five lines of `Cargo.lock` are removed as well, and the root `Cargo.toml`'s header goes back to "Two packages" (the guardian of `1c1f464`'s P4-1).

Each is done in a reviewed change before X5 and X6 are put forward.

**1. The acceptance** (VTX-025): one pull request.
- With X3 accepted, it has X3 and X4, and touches only this record and the task's handoff. There is no specification text. Before X4 is implemented, steps (a) and (b) above merge.
- If the owner overrules X3, X5 and X6 are put forward in a pull request of their own, which touches this record and the specification, with X5's text applied as the scratch copy shows. What has merged of (a) to (c) is undone first, as above.
- The owner is told of X3, or of X5, and may overrule it. An answer that is not accepted is not implemented.

**2. The command, under X4** (VTX-025, `tools/cli/` and, once the paths are changed, `Cargo.lock`), only once X3 and X4 are accepted and steps (a) and (b) have merged. The tests are written first, and each is shown to fail without the change, except tests 3, 7, 8 and the half of 15 with no limit. Their outcome today is already the expected one, so they are guards against a change that breaks what works today, and cannot fail first (the reviewer of `e85f2f1`'s N5). The outcome each has at `cc85c8b` is the one observed above. Each runs `vertex` through `/bin/sh`; `"$VERTEX"` is the command.

**The guard.** Neither a shell nor safe Rust can reset a signal that was ignored when it started, and safe Rust cannot unblock one. dash keeps a blocked signal blocked across an `exec` when no child ran before it, which is how the tests start `vertex`: with SIGXFSZ blocked by the parent, `dash -c 'ulimit -f 0; exec grep SigBlk /proc/self/status' | cat` printed `SigBlk: 0000000001000000` (the reviewer of `1c1f464`'s run, its R2). dash clears the block only for a command it forks itself, or after it has waited on a child: `dash -c 'grep SigBlk /proc/self/status'` printed `SigBlk: 0000000000000000` (the reviewer of `e85f2f1`'s run). bash keeps the block. So on a runner that ignores SIGXFSZ, or blocks it, the tests that fail today could pass without the change. The guard reads the test's own state, so it does not depend on what the shell does. Each test that depends on SIGXFSZ being at its default first reads `/proc/thread-self/status`, and fails with a message saying why if bit 24 of `SigIgn` or of `SigBlk` is set. `SigIgn` there is the process's, and `SigBlk` that of the thread that starts the command: a child inherits that thread's mask and its process's ignored signals. The reviewer of `6be7420` reported the opposite, that Rust's `Command` clears the mask in every child (its R61-6): with SIGXFSZ blocked in the test thread, `grep` run by `/bin/sh -c` from a test showed `SigBlk: 0000000000000000`. That is dash clearing the block for a command it forks, as above, not `Command`. The reviewer withdrew it in its review of `a156f5c`. With SIGXFSZ blocked in the parent thread, a program built by rustc 1.100.1 gave `SigBlk: 0000000001000000` to `grep` started by `Command` with no shell, `0000000000000000` to one that dash forked, and `0000000001000000` to one that dash started with `ulimit -f 0; exec`, as the tests start `vertex`; a trace showed the child setting its mask to the parent's before `execve` (the implementing step's runs, round four). So the `SigBlk` half of the guard is needed, not stricter than needed, and it is left as it is. `/proc/self/status` gives the main thread's `SigBlk` instead, which glibc's `pthread_create` sets to every signal while the test harness starts a thread. At the implementing step a run that read it (`red-3`, in its handoff) failed test 13 in the guard on `SigBlk: fffffffffffbfeff`, every signal blocked but SIGKILL and SIGSTOP, while in the same run eleven other tests passed the guard and saw the command ended by signal 25. Those tests are 1, 2, 4 to 6, 9 to 14, and the limited half of 15.
- **The executable**:
  1. `ulimit -f 0; exec "$VERTEX" build a.vtx -o out`, with `out` holding an old output: status 2, one line, `out` unchanged, nothing else in the directory. Today: 153 and a 0-byte temporary file.
  2. A limit one byte below the executable's length: the same. Use `prlimit --fsize=N-1` if `prlimit` is available to the tests, or a source whose executable is a whole number of 512-byte blocks under `ulimit -f`. Today: 153 and a temporary file of N-1 bytes (738 observed for 739).
  3. A limit of exactly the length, and one byte more: status 0 and the executable. Today the same.
- **The usage**:
  4. `ulimit -f 0; exec "$VERTEX" --help >usage.txt`, and the same with `-h`: status 2, `usage.txt` empty. Today 153.
  5. `--help >>big.txt`, with `big.txt` already at the limit: status 2, `big.txt` unchanged. Today 153.
  6. Standard output already written up to the limit by the shell (`exec >f`; 1,024 bytes; `exec "$VERTEX" --help` under 1,024): status 2. Today 153.
  7. `--help 1<>big.txt`, with `big.txt` larger than the limit and opened at offset 0: status 0, the usage at offset 0. Today 0.
  8. `--help` into a pipe and into `/dev/null` under limit 0: status 0. Today 0.
- **Standard error**:
  9. `check bad.vtx 2>err` under limit 0: status 1, `err` empty. Today 153.
  10. `build bad.vtx -o out 2>err` under limit 0: status 1, nothing else written. Today 153.
  11. A usage error, `frob 2>err`, under limit 0: status 2. Today 153.
  12. `check` of 50 diagnostics with `2>err` under a limit of 512 bytes: status 1, `err` the first 512 bytes. Today 153, with the same 512 bytes.
  13. `check bad.vtx 2>>err`, with `err` already at the limit: status 1, `err` unchanged. Today 153.
  14. `build a.vtx -o out 2>err` under limit 0: status 2, `out` unchanged, no temporary file, `err` empty. Today 153 and a 0-byte temporary file.
- **F1's case**:
  15. A copy of the command at mode 0111: `build` with no limit gives status 0 and the executable, and under limit 0 status 2 with nothing left. Today: 0, and 153 with a 0-byte temporary file.
- **The rule's exception**:
  16. The check of (a1), "What `forbid` and the check are", items 1 to 4, over every Rust source and manifest of the repository. Today it fails, since there is no exception (`check_unsafe.py`, its stand-in, gave four findings on today's sources for form (i)).
      - **The start of `main`.** In form (i) the test also checks that `main` in `tools/cli/src/main.rs` begins with the call to `vertex_xfsz::ignore_file_size_signal`, with comments set aside. The soundness of the call depends on that position ("Why it is sound"), and nothing else pins it in form (i) (the reviewer of `e85f2f1`'s N4). A probe with a statement before the call must fail it. The implementing step's test also requires that `main`, `vertex_xfsz` and `ignore_file_size_signal` each occur once in `main.rs`, comments and literals set aside, and the last two in no other source but the exception. It also requires that, of the `[[bin]]` entries `tools/cli/Cargo.toml` declares, exactly one is named `vertex`, and that its path is `src/main.rs`, so that the `main` it reads is the command's (added in pull request #61); renaming or moving that binary needs the test changed. It does not count other binaries: a second `[[bin]]` under another name, or a file under `src/bin/`, passes this check. Such a binary is not the command, makes no call, and is compiled under the package's `forbid` like the rest (the guardian of `6be7420`). Its probes m4 (a module `vertex_xfsz` in `main.rs`), m6 (one reached through `use vertex_cli::*;` from the command's library) and m5 (the real `main` under `#[cfg(any())]`, and a second made by a macro called as `m!(main)`) each passed the check on the start of `main` as first written. Built, m4 and m6 exited 153 under `ulimit -f 0`, the call taken by the decoy, and m5 exited 0 without making the call.
      - **The probes it must fail on**, each applied to a scratch copy:
        - the reviewer of `2b1ce59`'s 06, 07, 13 and 20;
        - the eleven others listed under (a1);
        - the reviewer of `69c8895`'s a01, a02 and a03, which the stand-in fails since its change;
        - a04 to a11, which it does not. The Rust test must fail on those too (the reviewer of `192061e`'s I3);
        - a07b, under (a1), quoted whole there: a first line `///text` with no space after the marker, a blank `///`, and code lines with four spaces after `///` (the reviewer of `e85f2f1`'s N2);
        - a13, under (a1), which the bare identifier `include` catches;
        - the statement before the call in `main`, above;
        - the implementing step's m4 to m6, above, and v1 and v2, under (a1);
        - the reviewer of `6be7420`'s S1 (a first line `#! /*` that hides an exported macro holding `unsafe`), S1 after a byte-order mark, S2 (a link `.cargo` to a directory of the repository holding a `config.toml`), S3 (a `[project]` package with a build script), S4 (a crate whose `[lib]` `path` is a `.txt` file), S4b (the exception's manifest naming `src/lib.txt`) and its manifest of 20,000 dotted key segments (its R61-1 to R61-5), and the forms of R61-1 the coordinator named beside S4: a target `path` with `..`, an absolute one, and one ending in `.RS`;
        - the implementing step's survey of round four, under item 3 and item 7: a dependency outside the repository (m16), a dependency, a member, a member by glob, a workspace dependency and a `package.workspace` under the root's `target/` (m21 to m23, m38 and m37b), and a file whose name is not UTF-8 beside the name it reads as (w05c).
        - the reviewer of `a156f5c`'s ROOTPKG (a package at the root whose `lib.rs` declares `mod target;`, and an exported macro holding `unsafe` in the root's `target/mod.rs`), its inline form (`mod target { mod x; }`, with `target/x.rs`) and TOOLCHAIN (a `rust-toolchain.toml` that chooses nightly), under item 3 (its R61-7 and R61-8).
      - **A second computation for item 4** (N2). The implementing step runs `cargo test --doc --workspace` at its head and shows that rustdoc's own count of doctests is 0. With each of a06 to a09 and a07b applied, the count is not 0. So the test's reading of item 4 is checked against rustdoc's own. Its handoff gives both counts. Since pull request #62 the count runs on every revision (`orchestration/check_doctests.sh`, in `checks.sh` and CI); it reads only what is compiled for the host.
      - **The gate** (the guardian of `192061e`'s M2). The implementing step shows each probe failing against the Rust test, and says so in its handoff. X4's code does not merge while the Rust test passes a probe that this record lists. Narrowing what X3 promises instead, in the claim under (a1) or in items 1 to 4, would be an amendment of a first-row answer, with all three steps of the first row: a guardian's report, a reviewer agent's approval and the owner told (the reviewer of `e85f2f1`'s N1; the guardian of `1c1f464`'s P4-2).
      - **Probes it passes by design:** the route `#$g`, under (a1), "What the rule does not cover", as g1 and g2, each with `path` and with `doc`. Since pull request #62, rustdoc's count refuses any doctest the `doc` forms make.
      - **Passing them is still a tripwire, not a proof** (see (a1)).
      - **From the reviewer of `192061e`, for this step:**
        - **I1.** The pinned text of `vertex-xfsz` carries a `//!` line. The code block under (a1) has none, since its comments are shortened. Built literally, as "the function above and nothing else", it fails clippy and rustdoc with `-D warnings` ("missing documentation for the crate"). The test pins the text with that line.
        - **I2.** Item 4's "no indented code block" follows CommonMark: a line indented four or more spaces that continues a list item or a paragraph is not a code block. Today 28 doc-comment lines in 8 files are indented that far, all list continuations or similar, and rustdoc compiles none of them. The test must not refuse them, as a rule that reads line by line would. Met for the lines today's sources hold, which pass; departed from otherwise. Item 4's reader does not follow CommonMark: it refuses a line indented four columns or more that does not come straight after a plain line, such as one after a list item's first line, and whatever else its rules name (item 4, under (a1)).
        - **I3.** a04 to a11 fail against the Rust test, under the gate above.
- **A SIGXFSZ from another process** (the reviewer of `1c1f464`'s R3), added by the implementing step. `check` reads its source from a FIFO. The test waits until bit 24 of the command's `SigIgn` is set, which the call sets, sends the signal, and then writes the source: status 0 and nothing on standard error. Today the bit is never set and the wait's bound, 10 seconds, fails the test. Since the signal is sent only after the call, nothing depends on timing. A signal sent before the call still ends the command: that is argued, not run.
- **Unchanged**: `output.rs::a_write_that_fails_leaves_the_old_output_and_no_temporary_file` and `help.rs::a_usage_that_cannot_be_written_to_a_file_is_status_2`, which ignore SIGXFSZ in the shell, keep passing.
- **What no test covers, and why:**
  - **The internal error's line under a limit.** The real binary has no stand-in that panics, and the call is in `main`, not in `vertex_cli::run`. It is shown on the scratch example only, and the handoff of that step must say so.
  - **A limit lowered by another process during the run.** It needs a pause the command does not have.
  - **A PID namespace.** Tests need not depend on `unshare`, which was shown on the scratch copy only.
  - **Build flags and Cargo configuration outside the repository**, which no test of the sources can see. The compiler's own refusals in form (i), of a stray `unsafe` or a second allowance in `main.rs`, are shown on scratch copies and are not tests.
- **Measured**: the time of `build`, and of `check` with standard error a file, with and without the call, on sources at three sizes a factor of four apart, as `.claude/skills/vertex-task/SKILL.md` asks.

`ulimit -f` counts 512-byte blocks in dash. From memory, and not checked here, bash run as `sh` counts 512-byte blocks too; bash run as `bash` counts 1,024 (observed). A test that depends on the unit should use limit 0, a size that is a whole number of 512-byte blocks, or `prlimit`. Whether `prlimit` is installed on the CI runners was not checked.

**2'. The command, under X6** instead, only once X5 and X6 are accepted:
- Tests 1 to 14 as above, each under a limit set before `vertex` starts, with the same guard on `SigIgn` and `SigBlk`.
- With the guard variable set by the test: today's outcome (153), as X5 allows.
- With no limit: no second start. Not observable from outside without a trace, so it is argued in the handoff.
- **Unit tests, written by hand:** the parsing of `/proc/self/limits` (unlimited, a number, a missing line), and of `SigIgn` and `SigBlk` (bit 24 set and clear in each, and set in one only).

**3. The generated program's trap** is now VTX-028 on the board (added by the coordinator in `de8b690`). Nothing in X3 to X6 reaches section 5.2 or code generation. The trap's own fix would block SIGXFSZ with SIGPIPE in its one `rt_sigprocmask`. That blocking the signal makes the `write` fail with `EFBIG` was not run here, and is VTX-028's to show. Since pull request #115, merged as `fad7ad5` (VTX-028's third step), the trap blocks SIGXFSZ with SIGPIPE in that call, as ADR-0014's Y1 decides; ADR-0014 shows the `write` failing with `EFBIG` (R3, on a stand-in, and the third step's trace of the output of `vertex build`, under "Validation").

**4. VTX-011** (conformance) waits for this task. No fixture relies on any answer here. X4 adds no text, and X5 leaves the outcome open. VTX-011 carries the limitation statement that matches what is accepted.
- With X4 accepted, no VTX-011 fixture assumes either reading of ADR-0010's open question for compilers in general: none asserts that a conforming compiler must exit with status 2 under a limit on file size, or that it may be ended instead (the guardian of `192061e`, on L4).
- VTX-011's board entry carries this condition, copied there by the coordinator in pull request #58, as the guardian of `e85f2f1` asked before VTX-011 is briefed.

**5. The harness, now that X3 is accepted.** `.claude/skills/vertex-task/SKILL.md` ("No external crates, no `unsafe`") and `.claude/agents/vertex-implementer.md` ("`unsafe` forbidden") state the rule without its one exception, and say nothing of the check's rules for the whole workspace.
- The coordinator changes both in a reviewed pull request of its own, step (b), after X3 is accepted and before any implementer is briefed for X4, together with the root `Cargo.toml`'s comment (item 6).
- They then state the exception, and brief implementers on every one of the check's rules, as the Amendments row states them (the guardian of `192061e`'s M3; the guardian of `e85f2f1`'s C3 and the reviewer's N3):
  - in Rust sources, outside comments and literals, the keyword `unsafe` and the identifier `unsafe_code` occur only in the exception;
  - the identifiers `asm`, `global_asm`, `naked_asm`, `include` and `macro_export` occur nowhere in Rust sources, as ordinary names too;
  - `path` and `doc` occur in no attribute, `cfg_attr` included;
  - no attribute holds a macro's metavariable (`$`), `cfg_attr` included, since once the macro is expanded it may stand for `path` or `doc`;
  - every manifest except the exception's takes `[lints] workspace = true`, the exception's lint table is the workspace's with `unsafe_code = "deny"`, and the root keeps `unsafe_code = "forbid"`;
  - no manifest declares a build script or a proc-macro crate, no package has a `build.rs` at its root, and there is no `.cargo/config.toml` or `.cargo/config` anywhere in the repository;
  - there is no block doc comment;
  - The rules added by the implementing step, in pull request #61, each with its cost:
    - Every symbolic link below the root is refused, whatever it leads to, and nothing is read through one, since rustc and Cargo follow links and a rule that matches a path by its name, such as item 3's on `.cargo/`, would not see where one leads (the reviewer of `6be7420`'s R61-3, probe S2). It costs a symbolic link anywhere in the repository, of which it has none.
    - A directory below the root that the test cannot read, an entry it cannot examine, a name that is not UTF-8, a Rust source or manifest that it cannot read or that is not a regular file, such as a FIFO, and a manifest that its reader of TOML 1.0 does not read, which includes one holding a value more than 128 deep, each key of a table header or a dotted key counting as one level and each array as one, are refused (keys are counted since the reviewer of `6be7420`'s R61-5, and a name that is not UTF-8 is refused since the implementing step's survey of round four, w05c). It costs a manifest that Cargo reads but TOML 1.0 does not allow, or nested that deep, and a name that is not UTF-8, of which the repository has none.
    - The exception's manifest, `tools/cli/xfsz/Cargo.toml`, equals the test's copy of it byte for byte, as its source does, so that it can name no other file for Cargo to compile (the reviewer of `6be7420`'s R61-1, probe S4b). It costs any change to that manifest, a comment included, without the same change to the test's copy in `tools/cli/tests/source_rules/pinned.rs`; and since item 3 makes the exception's lint tables follow the workspace's, a change to the root's `[workspace.lints]` now needs the exception's manifest and that copy changed with it.
    - In every other manifest, a target's `path`, in `[lib]`, `[[bin]]`, `[[example]]`, `[[test]]` or `[[bench]]`, is a string that ends in `.rs`, does not begin with `/`, and has no segment `..`, `target` or `.git`, so that it names a Rust source below the manifest that the test reads (the reviewer of `6be7420`'s R61-1, probe S4). In the root's manifest it names no file directly in the root, in any spelling (`lib.rs`, `./lib.rs`), since no Rust source may lie there (the reviewer of `a156f5c`'s R61-7). It costs a target whose file is named otherwise, `lib.RS` included, or lies below a directory named `target` or `.git`, or, in the root's manifest, directly in the root, of which the repository has none.
    - A Rust source that begins with a byte-order mark, or whose first line rustc 1.100.1 takes as a shebang and leaves out, is refused: one that begins with `#!` not followed by `[`, once white space and comments other than doc comments are set aside as rustc sets them aside. `#!` followed by `[`, on its line or a later one, is read as an inner attribute, as rustc reads it (the reviewer of `6be7420`'s R61-2, probe S1 with and without a byte-order mark). It costs a shebang line and a byte-order mark in a Rust source, of which the repository has none.
    - A manifest with a `[project]` table, which Cargo 1.100.1 still reads as `[package]`, is refused (the reviewer of `6be7420`'s R61-4, probe S3). It costs that old spelling, of which the repository has none.
    - No Rust source lies directly in the repository's root, a crate root or not: from a crate root there, `mod target;`, or `mod x;` inside an inline `mod target { … }`, is read from the root's `target/`, which the test does not read, and rustc 1.100.1 read it there while the test passed (the reviewer of `a156f5c`'s R61-7, probe ROOTPKG and its inline form). From any other directory no `mod` declaration reaches the root's `target/` or `.git/` without `#[path]`, which item 2 refuses: rustc 1.100.1 looked for a module of `foo.rs` in `foo/`, and for one of `compiler/lib.rs` in `compiler/`, inside an inline `mod target` too, and `.git` is no module's name. It costs a crate root or any other Rust source kept at the repository's root, of which there is none.
    - No file named `rust-toolchain` or `rust-toolchain.toml` lies anywhere below the root: rustup reads one in the directory Cargo is run from or in any above it, before its default, so one at the root could choose a nightly toolchain, on which a `#![feature]` that the stable channel refuses compiles (the reviewer of `a156f5c`'s R61-8, probe TOOLCHAIN). Nobody ran that end to end: no nightly toolchain is installed, and none is to be; the implementing step saw rustup 1.29.3 report such a file, at the root and in `compiler/`, as overriding its default. It costs pinning the toolchain by such a file, which the repository does not do.
    - Every path by which a manifest names a package's directory for Cargo to load, that is a dependency's `path` in every table of dependencies, `[target]`'s and `[workspace.dependencies]` included, a `[patch]` or `[replace]` entry's `path`, a workspace member or default member, and `package.workspace`, leads to a manifest the test reads, read from the manifest's directory as Cargo reads it: it does not begin with `/`, holds no `*`, `?` or `[`, does not climb out of the repository with `..`, and does not lead under the root's `target/` or `.git/`, which the test does not read (the implementing step's survey of round four: a dependency or member under the root's `target/` or outside the repository, m16 to m18, m21 to m23 and m38, passed the test while Cargo 1.100.1 compiled its `unsafe` block under its own lint table). It costs a package outside the repository or under `target/` or `.git/`, an absolute path, and a glob in `members`, of which the repository has none.
    - The identifiers `vertex_xfsz` and `ignore_file_size_signal` occur once each in `tools/cli/src/main.rs` and in no other Rust source but the exception, and `main` occurs once in `main.rs`, comments and literals set aside. It costs either name anywhere else, for anything, and a second `main` in `main.rs`, under `cfg` or made by a macro.
    - The root's `unsafe_code` is `"forbid"` or `{ level = "forbid" }`, and `unsafe-code` beside it is refused. It costs nothing: Cargo reads `unsafe-code` as the same lint.
    - `build = false` declares no build script, as Cargo reads it, and any other value of `build` declares one; a `build.rs` at a package's root is refused whatever `build` says. It costs a `build.rs` kept beside `build = false`, which Cargo 1.100.1 did not compile.
    - A lifetime or a label named `asm` or `include`, such as `'asm`, is not an identifier in item 2's sense, and passes. It costs nothing, and opens nothing: neither names a macro or a path.
    - A raw identifier is read as its name, as rustc reads it, and `r#unsafe` is counted as the keyword `unsafe` too, although rustc reads it as an ordinary name: `let r#unsafe = 3u8;` compiles, and a macro that writes `$k { 1u8 }`, called as `m!(r#unsafe)`, is parsed as a struct and not as an `unsafe` block. Counting it refuses a name nobody needs, so that the count does not rest on that reading. It costs `r#unsafe` as a name.
    - Item 4 reads each run of `///` lines, or of `//!` lines, with nothing between them but other comments and white space, on its own, whatever rustdoc joins it to, with one space taken off after each marker: every line with text begins with that space, a line of white space alone being blank, white space as Rust's `str::trim` reads it (Unicode's White_Space, so no-break spaces and form feeds too); no line holds a tab; a code fence, three or more backticks or tildes, is tagged exactly `text` once spaces are trimmed, so that `ignore`, alone or after `text,`, is refused although rustdoc compiles neither, is not opened on a list marker's line, holds no line indented less than its opening line, and is closed in its run by a line of the same character, at least as long, with nothing after it but spaces; no line that begins with a fence's marks, a closing line included, once its spaces and, outside a fence, its list markers are set aside, is indented four columns or more, counted after the one space is taken off; and, outside a fence, no line begins with `<` or `>` once its spaces and list markers are set aside, no list marker is followed by five spaces or more and then text, a list marker being `-`, `+`, `*`, or one to nine digits and `.` or `)`, followed by a space; and a line indented four columns or more comes straight after a plain line of its run, one that begins, after its spaces, with a letter, as Rust's `char::is_alphabetic` reads it (Unicode's Alphabetic, not only ASCII), or with a backtick that does not begin a fence; inside a `text` fence, a line indented four columns or more needs no plain line before it. There is no bound on the depth of lists. It costs a fence or a paragraph that rustdoc joins across an attribute, or between an item's outer and inner documentation, and reads as no code, when one run alone breaks a rule; a tab anywhere in a doc comment; a tag such as `text,ignore` or `Text`; an HTML block, a block quote, and any line that begins with `<` or `>`; a fence opened on a list item's first line; and a line indented four columns or more after a list item's first line, a link definition, a table's row that begins with `|`, or a paragraph's line that begins with a digit or a mark, such as `1 apple` or `(a)`, where rustdoc reads no code: CommonMark reads it as that line's continuation, and pulldown-cmark as another row of the table. A table's row that begins with a letter is plain, so the line after it passes. After a heading or a thematic break such a line is code to rustdoc 1.100.1, and is refused as it must be. Today's sources pass. Of 6,000 comments shaped like today's, generated by the implementing step, 336 were refused with no doctest, all by the rule on lines indented four columns or more. The prober of `190bf2a`, with its own generator, found 711 of 5,171 comments without a doctest refused (13.7%), nearly all from two of its own edits (a line's leading space removed; an indented continuation after a line that is not plain, or at the first line), and none of 1,098 unedited runs taken from the repository.
    - Not closed: a `[workspace]` in a manifest below the root is not refused. Such a package takes its own workspace's lints, and item 3 sees only its `[lints] workspace = true`. Cargo run at the root refused two workspace roots; run inside the package, it built an `unsafe` block under that package's own `unsafe_code = "allow"`. Its Rust sources are read by items 1, 2 and 4 like any other, so the keyword `unsafe` in them is still refused.
    - Not closed: a dependency on a registry or a git repository names no path, and passes the test, which reads nothing of it (the survey's m20). `--locked`, which `checks.sh` and CI pass to Cargo, refuses it unless the same change adds it to `Cargo.lock`, and review stands against that; the harness allows no external crate (`.claude/skills/vertex-task/SKILL.md`).
    - Not stopped by the test: a build output kept as a tracked file under the root's `target/`, which the test does not read. In a fresh clone, as CI makes one, Cargo 1.100.1 took the compiler's tracked outputs as fresh, since git writes `compiler/` before `target/`, and the five checks of `orchestration/checks.sh` that run Cargo passed on a command library that calls a function no tracked source holds (the implementing step's run in round five). Such files are added by force, since `.gitignore` leaves `target/` out; review stands against them. The test still does not read `target/`; since pull request #63 (`ce14dbb`) a check of the harness, `orchestration/check_before_cargo.sh`, which `orchestration/checks.sh` and CI run before Cargo, fails when git tracks anything under the root's `target/`.
  - a task that needs any of them must have the test file in its `allowed_paths`. Narrowing a rule is an amendment of X3, a first-row answer, with a guardian's report, a reviewer agent's approval and the owner told, and the probes run again; adding a spelling is an ordinary reviewed change to the test.
- The guardian of `2b1ce59` finds this is not a change of governance. `.claude/README.md` says: "A change to who may review, merge or decide is a change of governance and needs the owner's approval", and this changes none of those.
- The guardian of `e85f2f1` finds the two lines themselves are not governance either: they are not the charter, which is `AGENTS.md` (`CLAUDE.md` line 3), nor the review protocol, which is `CODE_REVIEW.md`. Under `.claude/README.md` line 72, changing them is a pull request like any other, with a reviewer's verdict, which the coordinator opens.
- The change is outside this task's paths.

**6. The root `Cargo.toml`, now that X3 is accepted.** VTX-003's decision 3 expected "a reviewed change to the root `Cargo.toml`". X3 leaves it saying `unsafe_code = "forbid"`, which stays true of every crate but `vertex-xfsz`. A comment there naming the exception and ADR-0011 is made by the coordinator, in its reviewed pull request of step (b), outside this task's paths, before any implementer is briefed for X4. The header's "Two packages" (line 3) is made true by the coordinator once `vertex-xfsz` lands in step (c).

**7. The check, whatever is accepted.** Without an exception, the check of (a1) would add a tripwire that nothing gives today. Under today's `forbid`, `unsafe` in a macro of one crate of the workspace, used from another, gets past, and so does an alias of `global_asm!` (a01). Under X5 and X6 the check could be added with an empty exception, and with the rules of "Amendments". Whether to add it then is the coordinator's; it would be a test in `tools/cli/tests/`, inside this task's paths.

## Amendments
Each amendment is in force once its answer is accepted, and not before. None of these records is edited.

| Answer | Amends | How |
| --- | --- | --- |
| X3 | VTX-003's decision 3 (the workspace forbids `unsafe`; pull request #11) | One crate, `vertex-xfsz`, denies it instead, with one allowed function that a test pins. The root `Cargo.toml` keeps `forbid`, and every other crate takes it. |
| X3 | Every module of the workspace, other tasks' included (`compiler/` and `tools/cli/`), which no record binds this way today | New rules, items 2 to 4 of the check under (a1), which the test enforces over every Rust source and manifest of the repository: in Rust sources, outside comments and literals, the keyword `unsafe` and the identifier `unsafe_code` occur only in the exception; the identifiers `asm`, `global_asm`, `naked_asm`, `include` and `macro_export` occur nowhere in Rust sources, as ordinary names too; `path` and `doc` occur in no attribute, `cfg_attr` included; no attribute holds a macro's metavariable (`$`), `cfg_attr` included, since once the macro is expanded it may stand for `path` or `doc`; every manifest except the exception's takes `[lints] workspace = true`, the exception's lint table is the workspace's with `unsafe_code = "deny"`, and the root keeps `unsafe_code = "forbid"`; no manifest declares a build script or a proc-macro crate, no package has a `build.rs` at its root, and there is no `.cargo/config.toml` or `.cargo/config` anywhere in the repository; there is no block doc comment. The rules added by the implementing step, in pull request #61, each with its cost: Every symbolic link below the root is refused, whatever it leads to, and nothing is read through one, since rustc and Cargo follow links and a rule that matches a path by its name, such as item 3's on `.cargo/`, would not see where one leads (the reviewer of `6be7420`'s R61-3, probe S2). It costs a symbolic link anywhere in the repository, of which it has none. A directory below the root that the test cannot read, an entry it cannot examine, a name that is not UTF-8, a Rust source or manifest that it cannot read or that is not a regular file, such as a FIFO, and a manifest that its reader of TOML 1.0 does not read, which includes one holding a value more than 128 deep, each key of a table header or a dotted key counting as one level and each array as one, are refused (keys are counted since the reviewer of `6be7420`'s R61-5, and a name that is not UTF-8 is refused since the implementing step's survey of round four, w05c). It costs a manifest that Cargo reads but TOML 1.0 does not allow, or nested that deep, and a name that is not UTF-8, of which the repository has none. The exception's manifest, `tools/cli/xfsz/Cargo.toml`, equals the test's copy of it byte for byte, as its source does, so that it can name no other file for Cargo to compile (the reviewer of `6be7420`'s R61-1, probe S4b). It costs any change to that manifest, a comment included, without the same change to the test's copy in `tools/cli/tests/source_rules/pinned.rs`; and since item 3 makes the exception's lint tables follow the workspace's, a change to the root's `[workspace.lints]` now needs the exception's manifest and that copy changed with it. In every other manifest, a target's `path`, in `[lib]`, `[[bin]]`, `[[example]]`, `[[test]]` or `[[bench]]`, is a string that ends in `.rs`, does not begin with `/`, and has no segment `..`, `target` or `.git`, so that it names a Rust source below the manifest that the test reads (the reviewer of `6be7420`'s R61-1, probe S4). In the root's manifest it names no file directly in the root, in any spelling (`lib.rs`, `./lib.rs`), since no Rust source may lie there (the reviewer of `a156f5c`'s R61-7). It costs a target whose file is named otherwise, `lib.RS` included, or lies below a directory named `target` or `.git`, or, in the root's manifest, directly in the root, of which the repository has none. A Rust source that begins with a byte-order mark, or whose first line rustc 1.100.1 takes as a shebang and leaves out, is refused: one that begins with `#!` not followed by `[`, once white space and comments other than doc comments are set aside as rustc sets them aside. `#!` followed by `[`, on its line or a later one, is read as an inner attribute, as rustc reads it (the reviewer of `6be7420`'s R61-2, probe S1 with and without a byte-order mark). It costs a shebang line and a byte-order mark in a Rust source, of which the repository has none. A manifest with a `[project]` table, which Cargo 1.100.1 still reads as `[package]`, is refused (the reviewer of `6be7420`'s R61-4, probe S3). It costs that old spelling, of which the repository has none. No Rust source lies directly in the repository's root, a crate root or not: from a crate root there, `mod target;`, or `mod x;` inside an inline `mod target { … }`, is read from the root's `target/`, which the test does not read, and rustc 1.100.1 read it there while the test passed (the reviewer of `a156f5c`'s R61-7, probe ROOTPKG and its inline form). From any other directory no `mod` declaration reaches the root's `target/` or `.git/` without `#[path]`, which item 2 refuses: rustc 1.100.1 looked for a module of `foo.rs` in `foo/`, and for one of `compiler/lib.rs` in `compiler/`, inside an inline `mod target` too, and `.git` is no module's name. It costs a crate root or any other Rust source kept at the repository's root, of which there is none. No file named `rust-toolchain` or `rust-toolchain.toml` lies anywhere below the root: rustup reads one in the directory Cargo is run from or in any above it, before its default, so one at the root could choose a nightly toolchain, on which a `#![feature]` that the stable channel refuses compiles (the reviewer of `a156f5c`'s R61-8, probe TOOLCHAIN). Nobody ran that end to end: no nightly toolchain is installed, and none is to be; the implementing step saw rustup 1.29.3 report such a file, at the root and in `compiler/`, as overriding its default. It costs pinning the toolchain by such a file, which the repository does not do. Every path by which a manifest names a package's directory for Cargo to load, that is a dependency's `path` in every table of dependencies, `[target]`'s and `[workspace.dependencies]` included, a `[patch]` or `[replace]` entry's `path`, a workspace member or default member, and `package.workspace`, leads to a manifest the test reads, read from the manifest's directory as Cargo reads it: it does not begin with `/`, holds no `*`, `?` or `[`, does not climb out of the repository with `..`, and does not lead under the root's `target/` or `.git/`, which the test does not read (the implementing step's survey of round four: a dependency or member under the root's `target/` or outside the repository, m16 to m18, m21 to m23 and m38, passed the test while Cargo 1.100.1 compiled its `unsafe` block under its own lint table). It costs a package outside the repository or under `target/` or `.git/`, an absolute path, and a glob in `members`, of which the repository has none. The identifiers `vertex_xfsz` and `ignore_file_size_signal` occur once each in `tools/cli/src/main.rs` and in no other Rust source but the exception, and `main` occurs once in `main.rs`, comments and literals set aside. It costs either name anywhere else, for anything, and a second `main` in `main.rs`, under `cfg` or made by a macro. The root's `unsafe_code` is `"forbid"` or `{ level = "forbid" }`, and `unsafe-code` beside it is refused. It costs nothing: Cargo reads `unsafe-code` as the same lint. `build = false` declares no build script, as Cargo reads it, and any other value of `build` declares one; a `build.rs` at a package's root is refused whatever `build` says. It costs a `build.rs` kept beside `build = false`, which Cargo 1.100.1 did not compile. A lifetime or a label named `asm` or `include`, such as `'asm`, is not an identifier in item 2's sense, and passes. It costs nothing, and opens nothing: neither names a macro or a path. A raw identifier is read as its name, as rustc reads it, and `r#unsafe` is counted as the keyword `unsafe` too, although rustc reads it as an ordinary name: `let r#unsafe = 3u8;` compiles, and a macro that writes `$k { 1u8 }`, called as `m!(r#unsafe)`, is parsed as a struct and not as an `unsafe` block. Counting it refuses a name nobody needs, so that the count does not rest on that reading. It costs `r#unsafe` as a name. Item 4 reads each run of `///` lines, or of `//!` lines, with nothing between them but other comments and white space, on its own, whatever rustdoc joins it to, with one space taken off after each marker: every line with text begins with that space, a line of white space alone being blank, white space as Rust's `str::trim` reads it (Unicode's White_Space, so no-break spaces and form feeds too); no line holds a tab; a code fence, three or more backticks or tildes, is tagged exactly `text` once spaces are trimmed, so that `ignore`, alone or after `text,`, is refused although rustdoc compiles neither, is not opened on a list marker's line, holds no line indented less than its opening line, and is closed in its run by a line of the same character, at least as long, with nothing after it but spaces; no line that begins with a fence's marks, a closing line included, once its spaces and, outside a fence, its list markers are set aside, is indented four columns or more, counted after the one space is taken off; and, outside a fence, no line begins with `<` or `>` once its spaces and list markers are set aside, no list marker is followed by five spaces or more and then text, a list marker being `-`, `+`, `*`, or one to nine digits and `.` or `)`, followed by a space; and a line indented four columns or more comes straight after a plain line of its run, one that begins, after its spaces, with a letter, as Rust's `char::is_alphabetic` reads it (Unicode's Alphabetic, not only ASCII), or with a backtick that does not begin a fence; inside a `text` fence, a line indented four columns or more needs no plain line before it. There is no bound on the depth of lists. It costs a fence or a paragraph that rustdoc joins across an attribute, or between an item's outer and inner documentation, and reads as no code, when one run alone breaks a rule; a tab anywhere in a doc comment; a tag such as `text,ignore` or `Text`; an HTML block, a block quote, and any line that begins with `<` or `>`; a fence opened on a list item's first line; and a line indented four columns or more after a list item's first line, a link definition, a table's row that begins with `|`, or a paragraph's line that begins with a digit or a mark, such as `1 apple` or `(a)`, where rustdoc reads no code: CommonMark reads it as that line's continuation, and pulldown-cmark as another row of the table. A table's row that begins with a letter is plain, so the line after it passes. After a heading or a thematic break such a line is code to rustdoc 1.100.1, and is refused as it must be. Today's sources pass. Of 6,000 comments shaped like today's, generated by the implementing step, 336 were refused with no doctest, all by the rule on lines indented four columns or more. The prober of `190bf2a`, with its own generator, found 711 of 5,171 comments without a doctest refused (13.7%), nearly all from two of its own edits (a line's leading space removed; an indented continuation after a line that is not plain, or at the first line), and none of 1,098 unedited runs taken from the repository. Not closed: a `[workspace]` in a manifest below the root is not refused. Such a package takes its own workspace's lints, and item 3 sees only its `[lints] workspace = true`. Cargo run at the root refused two workspace roots; run inside the package, it built an `unsafe` block under that package's own `unsafe_code = "allow"`. Its Rust sources are read by items 1, 2 and 4 like any other, so the keyword `unsafe` in them is still refused. Not closed: a dependency on a registry or a git repository names no path, and passes the test, which reads nothing of it (the survey's m20). `--locked`, which `checks.sh` and CI pass to Cargo, refuses it unless the same change adds it to `Cargo.lock`, and review stands against that; the harness allows no external crate (`.claude/skills/vertex-task/SKILL.md`). Not stopped by the test: a build output kept as a tracked file under the root's `target/`, which the test does not read. In a fresh clone, as CI makes one, Cargo 1.100.1 took the compiler's tracked outputs as fresh, since git writes `compiler/` before `target/`, and the five checks of `orchestration/checks.sh` that run Cargo passed on a command library that calls a function no tracked source holds (the implementing step's run in round five). Such files are added by force, since `.gitignore` leaves `target/` out; review stands against them. The test still does not read `target/`; since pull request #63 (`ce14dbb`) a check of the harness, `orchestration/check_before_cargo.sh`, which `orchestration/checks.sh` and CI run before Cargo, fails when git tracks anything under the root's `target/`. None of these occurs today. Their costs, and why none is narrowed, are under (a1): `asm` is a natural module name in VTX-028's paths; `#[doc(hidden)]` is refused; a fence tagged `sh`, `toml` or `ignore`, which rustdoc does not compile, is refused; a redundant `#![forbid(unsafe_code)]` is refused; a `macro_rules!` that passes an attribute, or part of one, through a metavariable, such as `$(#[$m])*`, is refused, of which today's sources have none; no other package can have a lint table of its own, except one below a `[workspace]` in a manifest below the root, which is named above as not closed; and a task that needs any of them needs the test file in its `allowed_paths`, narrowing a rule being an amendment of X3 through the first row with the probes run again, and adding a spelling an ordinary reviewed change. ADR-0010 C2's option (c), not chosen, is a `--version` line; that record notes that printing the git revision would need a build script, which this test refuses, so a later decision that prints it would need the test changed. |
| X3 | `docs/architecture/compiler.md` line 3 (VTX-002's implementation contract): "Rust bootstrap can be a workspace with compiler library and CLI; split crates only when interfaces justify it" | A third package, `vertex-xfsz`, split from the command for its lint table and not for an interface, which is one function. Cargo sets lint levels for a whole package, and a package that takes the workspace's lints cannot add one of its own ("Three forms"), so in form (i), the form X3 takes, the exception needs a package of its own, while forms (ii) and (iii) give `vertex-cli` a lint table of its own instead. The document is not edited; this row is the reason a reader of it will not find there (the guardian of `e85f2f1`'s C2). |
| X3 | ADR-0010's requirement 6, "Each answer can be built with the standard library alone and without `unsafe`, as the compiler must be" | "As the compiler must be" no longer holds without exception: the compiler has one pinned `unsafe` call. The requirement still binds ADR-0010's own answers, which were weighed under it. |
| X3, as amended in pull request #66 | The harness's checks that guard the exception (`orchestration/check_before_cargo.sh`, `orchestration/check_sources_test.sh`, `orchestration/check_doctests.sh`) and the steps and settings of `orchestration/checks.sh` and CI that run them, which no record bound before | Removing or weakening one is an amendment of X3, with a guardian's report, a reviewer agent's approval and the owner told ("What happens when the test is not run"). In force once pull request #66 merges. |
| X4 | nothing | It makes this command give the accepted statuses under either reading of ADR-0010's open question "a limit on file size". The question stays open in the text for any other compiler. |
| X5 | ADR-0010 C13 | "The status does not depend on whether standard error can be written" holds for the compiler only when a limit on file size does not end it. |
| X5 | ADR-0010 C2 | `--help` and `-h` may end with neither status 0 nor 2 under a limit on file size. |
| X5 | ADR-0010 C4 | A usage error "exits with status 2 whatever `bad.vtx` contains" only when it is not ended. |
| X5 | ADR-0010 C8, C9, C17 and C18 | Their status 2 is the status only when the compiler is not ended. |
| X5 | ADR-0006 O6, and row 2 of section 6.3 | Status 2 for an output that cannot be written, and the statuses in general, are what the compiler exits with when the operating system reports the failure to it. Under a limit on file size it may instead be ended. O2 is restated, not changed. |
| X5 | ADR-0006 O7, as section 6.1 restates it | "One exits with status 1 exactly when the other does" holds only when neither is ended. |
| X5 | ADR-0009 Z4, as section 6.3 states it | A compiler that meets a limit of code generation "has a defect and exits with status 3" only when it is not ended. |
| X5 | ADR-0010, "Open question: a limit on file size" | Answered: the outcome is left open. |
| X6 | nothing | |

## Consequences and risks
- **X3 puts one `unsafe` call, in one crate, into the program.**
  - Every other crate keeps `forbid`, which the compiler applies against attributes and `-A` to each crate's own code.
  - `forbid` and the test are tripwires against an addition that nobody meant or nobody read. Neither proves that the sources hold no other `unsafe`; review stands against a deliberate route, as it does today.
  - The test reads text, and is a list of spellings. A change to the test is visible to its reviewer, but the test is not the compiler.
  - The function is reachable from no input, and its arguments are constants.
- **Build flags stay outside every check**, as today: `--cap-lints` lowers `forbid`, and a linker argument needs no `unsafe`. In form (i), X3 neither opens nor closes that.
- **The crate's lint table repeats the workspace's.** A lint later added to the workspace would not reach `vertex-xfsz` unless the table is changed too. The check compares the two tables, so they cannot drift silently.
- **A crate is added to the workspace** for one function, with its entry in `Cargo.lock`, through a reviewed pull request that adds `Cargo.lock` to the task's paths. It is a third package, split for its lint table and not for an interface, which `docs/architecture/compiler.md` does not foresee ("Amendments").
- **The test binds other tasks' modules.** Its rules ("Amendments") apply to `compiler/` as much as to `tools/cli/`. A later task that wants any of these must change the test: a build script; a code fence in a doc comment not tagged `text`, even one rustdoc does not compile (`sh`, `toml`, `ignore`); an `include!`; a `#[path]` module; an exported macro; Cargo configuration in the repository; a manifest with a lint table of its own rather than `[lints] workspace = true`; a redundant `#![forbid(unsafe_code)]`; `#[doc(hidden)]`; a `macro_rules!` that passes an attribute, or part of one, through a metavariable, such as `$(#[$m])*`, of which today's sources have none; or a module, function or variable named `asm` or `include`. It does so with the test file in its `allowed_paths`. Narrowing a rule is an amendment of X3, a first-row answer, with a guardian's report, a reviewer agent's approval and the owner told, and the probes run again; adding a spelling is an ordinary reviewed change to the test. VTX-028, whose paths include `compiler/codegen/x86_64/` and not the test, is the nearest: it cannot name a module `asm`. A decision that takes ADR-0010 C2's option (c), a `--version` line, and prints the git revision in it, would need a build script, and so the test changed.
  - The test's binary also holds `tools/cli/tests/common/`, the helpers every test of the command compiles in. A later task whose paths include that directory changes the test's binary when it changes a helper, and its review reads the change as one to the test ("What happens when the test is not run"; the reviewer agent of `8685dc6`'s R64-1).
  - The rules added by the implementing step, in pull request #61, each with its cost:
    - Every symbolic link below the root is refused, whatever it leads to, and nothing is read through one, since rustc and Cargo follow links and a rule that matches a path by its name, such as item 3's on `.cargo/`, would not see where one leads (the reviewer of `6be7420`'s R61-3, probe S2). It costs a symbolic link anywhere in the repository, of which it has none.
    - A directory below the root that the test cannot read, an entry it cannot examine, a name that is not UTF-8, a Rust source or manifest that it cannot read or that is not a regular file, such as a FIFO, and a manifest that its reader of TOML 1.0 does not read, which includes one holding a value more than 128 deep, each key of a table header or a dotted key counting as one level and each array as one, are refused (keys are counted since the reviewer of `6be7420`'s R61-5, and a name that is not UTF-8 is refused since the implementing step's survey of round four, w05c). It costs a manifest that Cargo reads but TOML 1.0 does not allow, or nested that deep, and a name that is not UTF-8, of which the repository has none.
    - The exception's manifest, `tools/cli/xfsz/Cargo.toml`, equals the test's copy of it byte for byte, as its source does, so that it can name no other file for Cargo to compile (the reviewer of `6be7420`'s R61-1, probe S4b). It costs any change to that manifest, a comment included, without the same change to the test's copy in `tools/cli/tests/source_rules/pinned.rs`; and since item 3 makes the exception's lint tables follow the workspace's, a change to the root's `[workspace.lints]` now needs the exception's manifest and that copy changed with it.
    - In every other manifest, a target's `path`, in `[lib]`, `[[bin]]`, `[[example]]`, `[[test]]` or `[[bench]]`, is a string that ends in `.rs`, does not begin with `/`, and has no segment `..`, `target` or `.git`, so that it names a Rust source below the manifest that the test reads (the reviewer of `6be7420`'s R61-1, probe S4). In the root's manifest it names no file directly in the root, in any spelling (`lib.rs`, `./lib.rs`), since no Rust source may lie there (the reviewer of `a156f5c`'s R61-7). It costs a target whose file is named otherwise, `lib.RS` included, or lies below a directory named `target` or `.git`, or, in the root's manifest, directly in the root, of which the repository has none.
    - A Rust source that begins with a byte-order mark, or whose first line rustc 1.100.1 takes as a shebang and leaves out, is refused: one that begins with `#!` not followed by `[`, once white space and comments other than doc comments are set aside as rustc sets them aside. `#!` followed by `[`, on its line or a later one, is read as an inner attribute, as rustc reads it (the reviewer of `6be7420`'s R61-2, probe S1 with and without a byte-order mark). It costs a shebang line and a byte-order mark in a Rust source, of which the repository has none.
    - A manifest with a `[project]` table, which Cargo 1.100.1 still reads as `[package]`, is refused (the reviewer of `6be7420`'s R61-4, probe S3). It costs that old spelling, of which the repository has none.
    - No Rust source lies directly in the repository's root, a crate root or not: from a crate root there, `mod target;`, or `mod x;` inside an inline `mod target { … }`, is read from the root's `target/`, which the test does not read, and rustc 1.100.1 read it there while the test passed (the reviewer of `a156f5c`'s R61-7, probe ROOTPKG and its inline form). From any other directory no `mod` declaration reaches the root's `target/` or `.git/` without `#[path]`, which item 2 refuses: rustc 1.100.1 looked for a module of `foo.rs` in `foo/`, and for one of `compiler/lib.rs` in `compiler/`, inside an inline `mod target` too, and `.git` is no module's name. It costs a crate root or any other Rust source kept at the repository's root, of which there is none.
    - No file named `rust-toolchain` or `rust-toolchain.toml` lies anywhere below the root: rustup reads one in the directory Cargo is run from or in any above it, before its default, so one at the root could choose a nightly toolchain, on which a `#![feature]` that the stable channel refuses compiles (the reviewer of `a156f5c`'s R61-8, probe TOOLCHAIN). Nobody ran that end to end: no nightly toolchain is installed, and none is to be; the implementing step saw rustup 1.29.3 report such a file, at the root and in `compiler/`, as overriding its default. It costs pinning the toolchain by such a file, which the repository does not do.
    - Every path by which a manifest names a package's directory for Cargo to load, that is a dependency's `path` in every table of dependencies, `[target]`'s and `[workspace.dependencies]` included, a `[patch]` or `[replace]` entry's `path`, a workspace member or default member, and `package.workspace`, leads to a manifest the test reads, read from the manifest's directory as Cargo reads it: it does not begin with `/`, holds no `*`, `?` or `[`, does not climb out of the repository with `..`, and does not lead under the root's `target/` or `.git/`, which the test does not read (the implementing step's survey of round four: a dependency or member under the root's `target/` or outside the repository, m16 to m18, m21 to m23 and m38, passed the test while Cargo 1.100.1 compiled its `unsafe` block under its own lint table). It costs a package outside the repository or under `target/` or `.git/`, an absolute path, and a glob in `members`, of which the repository has none.
    - The identifiers `vertex_xfsz` and `ignore_file_size_signal` occur once each in `tools/cli/src/main.rs` and in no other Rust source but the exception, and `main` occurs once in `main.rs`, comments and literals set aside. It costs either name anywhere else, for anything, and a second `main` in `main.rs`, under `cfg` or made by a macro.
    - The root's `unsafe_code` is `"forbid"` or `{ level = "forbid" }`, and `unsafe-code` beside it is refused. It costs nothing: Cargo reads `unsafe-code` as the same lint.
    - `build = false` declares no build script, as Cargo reads it, and any other value of `build` declares one; a `build.rs` at a package's root is refused whatever `build` says. It costs a `build.rs` kept beside `build = false`, which Cargo 1.100.1 did not compile.
    - A lifetime or a label named `asm` or `include`, such as `'asm`, is not an identifier in item 2's sense, and passes. It costs nothing, and opens nothing: neither names a macro or a path.
    - A raw identifier is read as its name, as rustc reads it, and `r#unsafe` is counted as the keyword `unsafe` too, although rustc reads it as an ordinary name: `let r#unsafe = 3u8;` compiles, and a macro that writes `$k { 1u8 }`, called as `m!(r#unsafe)`, is parsed as a struct and not as an `unsafe` block. Counting it refuses a name nobody needs, so that the count does not rest on that reading. It costs `r#unsafe` as a name.
    - Item 4 reads each run of `///` lines, or of `//!` lines, with nothing between them but other comments and white space, on its own, whatever rustdoc joins it to, with one space taken off after each marker: every line with text begins with that space, a line of white space alone being blank, white space as Rust's `str::trim` reads it (Unicode's White_Space, so no-break spaces and form feeds too); no line holds a tab; a code fence, three or more backticks or tildes, is tagged exactly `text` once spaces are trimmed, so that `ignore`, alone or after `text,`, is refused although rustdoc compiles neither, is not opened on a list marker's line, holds no line indented less than its opening line, and is closed in its run by a line of the same character, at least as long, with nothing after it but spaces; no line that begins with a fence's marks, a closing line included, once its spaces and, outside a fence, its list markers are set aside, is indented four columns or more, counted after the one space is taken off; and, outside a fence, no line begins with `<` or `>` once its spaces and list markers are set aside, no list marker is followed by five spaces or more and then text, a list marker being `-`, `+`, `*`, or one to nine digits and `.` or `)`, followed by a space; and a line indented four columns or more comes straight after a plain line of its run, one that begins, after its spaces, with a letter, as Rust's `char::is_alphabetic` reads it (Unicode's Alphabetic, not only ASCII), or with a backtick that does not begin a fence; inside a `text` fence, a line indented four columns or more needs no plain line before it. There is no bound on the depth of lists. It costs a fence or a paragraph that rustdoc joins across an attribute, or between an item's outer and inner documentation, and reads as no code, when one run alone breaks a rule; a tab anywhere in a doc comment; a tag such as `text,ignore` or `Text`; an HTML block, a block quote, and any line that begins with `<` or `>`; a fence opened on a list item's first line; and a line indented four columns or more after a list item's first line, a link definition, a table's row that begins with `|`, or a paragraph's line that begins with a digit or a mark, such as `1 apple` or `(a)`, where rustdoc reads no code: CommonMark reads it as that line's continuation, and pulldown-cmark as another row of the table. A table's row that begins with a letter is plain, so the line after it passes. After a heading or a thematic break such a line is code to rustdoc 1.100.1, and is refused as it must be. Today's sources pass. Of 6,000 comments shaped like today's, generated by the implementing step, 336 were refused with no doctest, all by the rule on lines indented four columns or more. The prober of `190bf2a`, with its own generator, found 711 of 5,171 comments without a doctest refused (13.7%), nearly all from two of its own edits (a line's leading space removed; an indented continuation after a line that is not plain, or at the first line), and none of 1,098 unedited runs taken from the repository.
    - Not closed: a `[workspace]` in a manifest below the root is not refused. Such a package takes its own workspace's lints, and item 3 sees only its `[lints] workspace = true`. Cargo run at the root refused two workspace roots; run inside the package, it built an `unsafe` block under that package's own `unsafe_code = "allow"`. Its Rust sources are read by items 1, 2 and 4 like any other, so the keyword `unsafe` in them is still refused.
    - Not closed: a dependency on a registry or a git repository names no path, and passes the test, which reads nothing of it (the survey's m20). `--locked`, which `checks.sh` and CI pass to Cargo, refuses it unless the same change adds it to `Cargo.lock`, and review stands against that; the harness allows no external crate (`.claude/skills/vertex-task/SKILL.md`).
    - Not stopped by the test: a build output kept as a tracked file under the root's `target/`, which the test does not read. In a fresh clone, as CI makes one, Cargo 1.100.1 took the compiler's tracked outputs as fresh, since git writes `compiler/` before `target/`, and the five checks of `orchestration/checks.sh` that run Cargo passed on a command library that calls a function no tracked source holds (the implementing step's run in round five). Such files are added by force, since `.gitignore` leaves `target/` out; review stands against them. The test still does not read `target/`; since pull request #63 (`ce14dbb`) a check of the harness, `orchestration/check_before_cargo.sh`, which `orchestration/checks.sh` and CI run before Cargo, fails when git tracks anything under the root's `target/`.
- **X4 changes a disposition that any child would inherit.** The command starts none. A later change that starts one, a linker for example, inherits SIGXFSZ ignored. For a writer such as GNU ld, that is the "ignored" column of "What other compilers do": it fails with "File too large" instead of being ended.
- **Under X5, the specification admits an outcome outside the four statuses** for one named limit, and withdraws C13's guarantee there. It already admits one for memory (C12, "not specified"), and for a signal in O2. A user who sets `ulimit -f` must read 153 as "ended by the limit".
- **The leftover temporary file** stays possible under X5 in X6's residual cases, and under (d) wherever the limit ends `build`. C10 keeps its name not normative. Its "what would change it" names exactly this: "reports of leftover files that users cannot attribute, including the file a SIGXFSZ leaves behind".
- **X6 runs `/bin/sh` under a limit**, so the command's behaviour there depends on that program. The script text is fixed, and the arguments are positional parameters.
- **Not established:**
  - Nothing was run as root.
  - Only `tmpfs` was used: no disk file system, NFS, FUSE or overlayfs. `O_TMPFILE` was tried only there.
  - A missing `/proc` was argued, not produced. The reviewer produced a PID namespace without its own `/proc`, and (a1) was run there. That the first process of a PID namespace is not ended by a default-action signal is the reading of one observation, not checked against the kernel's source.
  - A blocked SIGXFSZ was not run by me. The reviewer of `2b1ce59` ran it against today's command and (a1), and this record relies on those runs. X6's reading of `SigBlk` was not prototyped.
  - Shells: only dash and bash were tried here, and zsh by the reviewer. ksh93's 256 plus the number, and what POSIX requires, are the reviewer's, not checked.
  - The leftover temporary file was not run.
  - (a1) was built only as debug builds of scratch copies, and run only on this host. In every form `cargo test` was run for `vertex-cli` alone, and clippy and rustdoc for the whole workspace. The reviewer of `2b1ce59` ran the whole workspace's tests on form (ii). A release build was not tried.
  - I ran the binaries of forms (i) and (iii) in five limited cases and with no limit, not in every row of (a1)'s table. The reviewers ran more. The reviewer of `69c8895` ran form (iii)'s binary through all 23 cases of its harness. The reviewer of `192061e` ran form (i)'s through the same harness: every (a1) row of it, no temporary file left, and today's outcome when the signal is blocked. Neither ran form (i)'s timing, nor its rows at mode 0111, in a PID namespace or for the internal error's line (that reviewer's "Not verified").
  - **The narrowing of the identifier rule** (under (a1)) was tried on the stand-in only, for `asm` and `include` together, against a01, a02, a03, a01c, a02c, a13 and form (i)'s copy. a13 was compiled on today's sources with `cargo check`, not built into a binary or run. That no route reaches `asm!` past the count of the keyword is the reading of E0133 and of the probes found, not a search. The narrowing of `doc` was not tried.
  - The inner `#![forbid(unsafe_code)]` was compared with the table's only on the routes named under (a1), and only with `cargo check`. No other flag or attribute was searched for that lowers one and not the other. Why `--force-warn` lowers the attribute and not the command-line `--forbid` was not looked into.
  - **Which code blocks rustdoc compiles.** The earlier revision took this from one probe and today's fences, and was wrong. The reviewer of `69c8895` showed that rustdoc compiles more kinds of block than the stand-in's rule refused: a `~~~` fence, an indented block, a `cfg_attr` doc attribute, and a fence after an unclosed one in another item (a06 to a09). Item 4 now names those kinds. Whether rustdoc compiles any other kind was not looked up in its documentation. The implementing step's second reader of item 4, in pull request #61, was compared with rustdoc 1.100.1's own list of doctests (`--test-args --list`) on 45,000 generated items in seeded sets, each written into one scratch crate rewritten in place: no item the reader passed held a doctest. That its rules hold for every input is argued, not proved.
  - **The check exists only as a Python stand-in**, `check_unsafe.py`, run on source copies.
    - Its lexing of comments and literals is its own, and the reviewer of `69c8895`'s a05 shows it is wrong for a raw byte string. The Rust test's would need the care item 2 states.
    - It does not implement item 4's newer kinds of block, nor the walk of item 3 below the root (a04, a06 to a11).
    - It was not run against a built probe, only against sources. That the probes it catches also compile is the reviewers' finding: of `2b1ce59` for form (ii), and of `69c8895` for form (iii).
  - **The identifier rule's reach.** That none of the listed identifiers, and no `path` in an attribute, occurs in today's workspace rests on the stand-in, run on a copy at `69c8895`, on the reviewer of `69c8895`'s grep, and on the reviewer of `192061e`'s scan of 99 `.rs` files and 3 manifests. That no `doc` occurs inside a `cfg_attr` rests on a grep of today's `cfg_attr` attributes, in seven files, each of which sets `ignore` on a test.
  - `--cap-lints` was shown to lower `forbid`, by `RUSTFLAGS` here and by a `.cargo/config.toml` in the repository by the reviewer of `69c8895` (a10). That a linker argument can bring in code with no `unsafe` was run by the reviewer agent of pull request #60 ("What `forbid` checks today"), not by me. That Cargo configuration above the repository or in the user's home applies is argued, not run.
  - `kill -XFSZ` against (a1) was run once by hand, on a `check` waiting on a FIFO, and is now a test of the implementing step, `a_sigxfsz_sent_by_another_process_is_ignored` ("Follow-up" 2). A signal sent before the call is argued, not run.
  - Under (a1), a limit lowered during the run, and the internal error's line in the real binary, were argued, or shown on a scratch example only.
  - The constants 25 and 1 were checked on this host and in the `libc` crate's source. Other architectures were not checked. glibc's `signal` was seen only through `strace`, as `rt_sigaction` with `SA_RESTART` (the reviewer's observation).
  - (a2): the variant together with the `SigIgn` check was not built as one prototype; its parts were measured apart. Its run at mode 0111 or in a PID namespace, and after its file is replaced or deleted, were not tried.
  - (g)'s acknowledgement, and (f)'s look in the panic hook, were not prototyped.
  - The dynamic loader case of G2 was argued by the guardian, not run.
  - Whether the harness lines are "the charter and review protocol" of GOVERNANCE.md: this was left open until the guardian of `e85f2f1` found that they are not (Decision authority; "Follow-up" 5). Nothing is left open here.

## Validation
For the record as proposed: it changes no code and no specification text, and `orchestration/checks.sh` passes. Its facts are the runs of "Context" and "Options", whose scripts and outputs the handoff of VTX-025 lists.

For the acceptance:
- With X3 and X4, the specification does not change. The pull request that puts them forward changes this record and the task's handoffs only, and `orchestration/checks.sh` passes on it.
- With X5, the specification gains exactly the three texts quoted under X5 and the header change, and nothing else. The test of the kinds still passes, since no row of the table of kinds changes.

For X4's implementation: the tests of "Follow-up" 2, each shown to fail without the change, and the measurement it names. VTX-025's handoff of its third step, `docs/handoffs/VTX-025-xfsz.md`, gives them, with the gate's probes and both counts of doctests. For X6's: those of 2'.

## Review
**Before review, at `1a1ea29`**, the coordinator read the first revision and asked for an option it did not weigh: that the process deciding the status never writes a regular file itself. That revision's X1 said that (a2) was "the only safe way" to approach status 2 always, which was wrong. The revision at `df074b8`:
- added that option as (g), with a safe prototype, and made it X2 in place of the look, which stayed as option (f);
- corrected X1's reason, the limitation statement, the tests and "Consequences and risks" to match.

**The reviews of `1087ea8`.** A Claude specification guardian agent (verdict: may merge as Proposed on the condition that G1's and G2's false claims are corrected; X2 not second row) and a Claude reviewer agent (CHANGES REQUESTED, F1 to F6). Both are same-vendor agent reviews, not independent ones. This revision withdraws X1 and X2, puts forward X3 to X6, and changes this for each finding:
- **G1 (the writer mode can be reached; X2's row).** X2 is withdrawn. (g) now records the reviewer's route and its outcome against C4. It says that (g), repaired, would need a first-row sentence in section 6.1 for the mode, and it is not recommended. "No user can reach it" is gone.
- **G2 (the guard can fail for the command's own child).** (g) records the execute-only and PID-namespace runs and the loader case, and the repair: an acknowledgement before the parent trusts the child. "Requirement 5 holds in every case" and "as today, not worse" are gone. Requirement 5 now also names C18's rule. X4's (a1) was run in both environments: 0 with no limit, 2 under limit 0.
- **G3 (X5's paragraph also qualifies C4, O7, C8, C9, C17 and C18).**
  - X5's paragraph now says that it qualifies each status of sections 6.1 and 6.3 and O7's rule.
  - C13 gets its cross-reference.
  - "Amendments" and X5's "What a user would see change" list C2, C4, C8, C9, C13, C17, C18, O6 and O7.
- **G4 (C13 is unconditional).**
  - "What the accepted text says" now says that the text decides standard error, so today's 153 there is a departure that ADR-0010 rejected under C13's option (c). The two readings stand only for `build` and `--help`.
  - X5 says that it withdraws a guarantee.
  - The old lines 110 and 379 are replaced by that paragraph and by the last limitation statement.
  - The record also says where the rule against `unsafe` comes from. I disagree in part with "comes from the harness, not from an accepted record": it is VTX-003's decision 3, accepted by merging pull request #11, and the harness restates it.
- **G5 (the exception for `--help` was on the wrong sentence).** X5 puts it on "or with status 2 if the usage cannot be written", and was applied to a scratch copy.
- **G6 (the exception could reach section 5.2).** C13's sentence and "This is the rule of section 5.2 for a trap." are left as they are. The exception follows them as "For the compiler, …". The scratch copy shows nothing added to section 5. "Follow-up" 3 says that VTX-028 exists.
- **G7 (shells; the handoff).** X5's text says nothing about shells, and the record says "dash and bash report 153". The handoff now says that the coordinator's commits `cc85c8b` and `1087ea8` change the task's board entry and README row.
- **The guardian's point on "a cut-off executable".** Every statement now says the leftover is empty under a limit of 0, and otherwise holds the first bytes of the executable, which `file` describes as a complete executable.
- **The guardian's point on the limitation statements.** There is a statement for X3 with X4, for X5 with X6, for X5 alone (d), and for nothing accepted. Each says where a temporary file can still be left. (g)'s statement includes G2's cases and the temporary file its parent can still leave.
- **F1 (execute-only file; PID namespace).** As G2. "Follow-up" 2 has test 15, an execute-only copy that builds with status 0, and "Not established" says what was not run.
- **F2 (the fork-then-exec route).** As G1. The route is set out under (g) with its outcome.
- **F3 (requirement 6).** Requirement 6 now says what "measurable" means. "The live candidates side by side" says which options meet it: (a1), (f) and (d) as they are, and (a2) and (g) only with the variant. (a1) was measured over 500 starts.
- **F4 (the closed-standard-output sentence).** As G5. The record notes the reviewer's finding that `exec vertex --help >&-` under `ulimit -f 0` gives 0. I did not rerun it.
- **F5 ((a2) against (g), and the variant).** The table compares (a1), (a2) with the variant, (f), (g) repaired and (d) by `PILLARS.md` and by each requirement. The variant is costed for (a2) and (g), from a measured read of `/proc`, and (f) does not need it. (a2) is now X6, the fallback.
- **F6 (shells; a temporary file under the old X2).** "dash and bash report 153" replaces "a shell reports 128 plus the number of the signal". ksh93 is recorded as the reviewer's recollection. (g)'s limitation now names the temporary file its parent's own writes can leave.

**The reviews of `2b1ce59`** (`27f7697` with the coordinator's board commit):
- **The guardian:** may merge as Proposed. X3 is first row, required, and the coordinator's to accept with the owner told. K1 to K6, four P4 points, and a list of what the owner must be told.
- **The reviewer:** CHANGES REQUESTED on H1, plus H2 to H4.

Both are same-vendor agent reviews, not independent ones. This revision changes this for each:
- **H1 (the counting test would not pin the exception; "the compiler checks it" was false).**
  - A new section, "What `forbid` checks today, and what it does not", says what is true today. `forbid` refuses `unsafe` in a crate's own code and cannot be lowered by attributes or `-A`. It does not see another crate's macros (the reviewer's probe 12). `RUSTFLAGS="--cap-lints=allow"` lowers it: I ran this, and the stray block compiled. Linker arguments are argued.
  - The two false sentences are gone. (a1)'s section now says what form (ii)'s `deny` gives up, with the reviewer's probes: lint attributes in any form, `expect` with `global_asm!`, and `RUSTFLAGS`.
  - The check is specified: the exact text of the exception; every `unsafe` keyword, `unsafe_code` identifier and asm macro over the whole workspace, `compiler/` included; no `include!`, `#[path]`, build script, proc-macro, foreign lint table or Cargo configuration in the repository. The record says what it cannot see.
  - A Python stand-in, said to be one, passes on both forms and fails on today's sources. It fails on the reviewer's probes 06, 07, 13 and 20 in both forms, and on eleven other routes.
  - X3's form changed to a crate of its own, form (i). On scratch copies it keeps `forbid` in `main.rs`, which refused each of a stray block, a second allowance, `expect` on a function and with `global_asm!`, an inner allowance, a `cfg_attr` allowance, and `-A unsafe_code`. It needs `Cargo.lock` (five lines) in the task's paths, and no change to the root `Cargo.toml`.
  - X3 was weighed again in the table and by `PILLARS.md`, and still wins. The record and X3 say exactly what the project can and cannot claim afterwards.
- **H2 (a blocked SIGXFSZ).** The reviewer's runs are recorded in "Context", attributed. "Not established", X5's reason, every "a parent that ignores" ("ignores or blocks"), X6's step 2 (`SigBlk`) and the tests' guard are adjusted.
- **H3 (X6's residual cases).** A shell that refuses the `trap`, and an `exec` that fails for another reason, are added to (a2), the table, X6 and X6's limitation statement.
- **H4 (the tests on a runner that ignores the signal).** "Follow-up" 2 and 2' guard each test that depends on SIGXFSZ at its default: it reads bit 24 of `SigIgn` and of `SigBlk`, and fails if either is set.
- **K1 (`PILLARS.md` line 17).** The false sentence is replaced by the quotation, with `AGENTS.md`'s. (a1) weighs the declaration written here against the `libc` crate: same declaration, still `unsafe` to call, the first external crate, a build script of its own. The owner is told it goes against the letter of line 17.
- **K2 (X4 and the first reading).** X4 now says that it gives the accepted outcome under either reading and does not choose one. ADR-0010's open question stays open in the text for any other compiler. "Supersedes" and the Amendments row agree.
- **K3 (the third text implied that a trap has no exception).** It now reads "What a limit on file size does to the compiler is given at the end of this section (X5)". It was re-applied to a fresh scratch copy, with the same results as before.
- **K4 (when a temporary file can remain).** (a1)'s limitation and X4's statement now say: if its removal fails, or if a signal ends the process at any time while the file exists (O2). X6's statement says the same.
- **K5 (requirement 6; the root `Cargo.toml`).** ADR-0010's requirement 6, "as the compiler must be", is in "Supersedes" and the Amendments as qualified by X3. "Follow-up" 6 says that decision 3 expected a change to the root `Cargo.toml`, that X3 leaves it saying `forbid`, and that a comment there is the coordinator's, in a pull request of its own.
- **K6 (the harness before X4).** "Follow-up" 5 says the coordinator changes the harness's two statements of the rule in a reviewed pull request, after X3 is accepted and before any implementer is briefed for X4. It records the guardian's finding that this is not a change of governance, quoting `.claude/README.md`.
- **The guardian's P4 points.**
  - ADR-0009 Z4's status 3 is in X5's Amendments and its list of what a user would see change.
  - X5's first text now names standard output and standard error "when either is a regular file".
  - X4 says that a `kill -XFSZ` from another process is ignored: run once, on a `check` waiting on a FIFO, giving 153 today and 0 under (a1).
  - X6's statement says that a replaced binary may run instead.
- **The guardian's list of what the owner must be told about X3.** It is under X3 as "What the owner is told at acceptance", corrected: the crate's form, `Cargo.lock`, the `libc` weighing, and what the project can and cannot claim, including that today's `forbid` was not complete either.

**At the coordinator's request, before the reviewers saw `bbc4cba`.** This request came from the coordinator, not from a review. Two changes:
- **Who may change a task's paths.** `bbc4cba` said that the coordinator would add `Cargo.lock` to VTX-025's `allowed_paths`. `48ab4e0` replaced that by a claim about who may decide, which the guardian of `69c8895` found false (L1, below). It is withdrawn, and the repository's rule is stated in its place.
- **Form (iii), weighed and taken** at `48ab4e0`, and given up after the reviews of `69c8895` (below). It was built on a scratch copy and passed fmt, clippy, rustdoc and `vertex-cli`'s tests, with `Cargo.lock` unchanged. Its binary gave the same statuses as form (i)'s.
  - An inner `#![forbid(unsafe_code)]` in `lib.rs` and in a test file refused every route the table's `forbid` refused. Its one difference, `RUSTFLAGS="--force-warn unsafe_code"`, is recorded.
  - The stand-in, given form (iii)'s rules, still fails on probes 06, 07, 13, 20 and the eleven others. It also fails on eleven new probes: nine of a crate root whose attribute is missing or misplaced, or of an edit to `main.rs`, and two of a doctest.
  - Doctests were found to be outside `forbid` today, and the check now refuses a compiled doctest in every form.
  - "Which form" compares (i), (ii) and (iii) and says what (iii) gives up against (i).

**The reviews of `69c8895`** (`48ab4e0` with the coordinator's board commit):
- **The guardian:** may merge as Proposed once L1 is corrected; L2 to L6.
- **The reviewer:** CHANGES REQUESTED on J1; J2 to J4.

Both are same-vendor agent reviews, not independent ones. The coordinator asked for a change of stance on L1 and J1, not another patch. This revision changes this for each:
- **L1 (who may change a task's paths).** The claim about who decides a change of a task's paths is gone from the record and the handoff.
  - The repository's rule is stated with its sources: `.claude/skills/vertex-next/SKILL.md` ("A task that cannot be done inside its `allowed_paths` needs its own reviewed pull request that changes the paths, before the code") and `GOVERNANCE.md` ("Other scope changes require review"). The coordinator has said it will make no change to this task's paths without telling the owner first.
  - Forms (i) and (iii) were weighed again on their merits alone, by `PILLARS.md`'s order ("Which form"). (i) is stronger on the first pillar, where (iii) has the test instead of the compiler, and no weaker on any other. X3 takes (i).
- **J1 (the check's spellings; the claims).**
  - Item 2 takes the reviewer's rule: the identifiers `asm`, `global_asm`, `naked_asm`, `include` and `macro_export` nowhere, and `path` in no attribute, `cfg_attr` included.
  - On a copy of today's sources, the changed stand-in finds none of them. It fails a01, a02 and a03 in forms (i) and (iii).
  - Every claim is narrowed to what the check is: a tripwire against an addition that nobody meant or nobody read, written as a list of spellings, and not a proof that the sources hold no other `unsafe`. The same is said of `forbid`, today and after X3. I ran a01 on today's sources: it passes fmt, clippy `-D warnings` and rustdoc `-D warnings`, and `vertex --help` exits 42 before `main`. What stands against a deliberate route is review.
  - The narrowing is applied in "What `forbid` checks today", (a1)'s claims, the table, the bullets by pillar, X3's claims, the owner's list and the Consequences. "Weighed again" says why X3 is still worth it: the claim was never larger before X3, and C13 is kept.
- **J2 (a04 to a11).**
  - The words of items 2 to 4 now cover each of them:
    - every `.rs` file except under the root's `target/` and `.git/`;
    - every form of literal;
    - every kind of code block, read item by item, and `doc` in no attribute;
    - Cargo configuration anywhere in the repository.
  - "Follow-up" 16 lists them as probes the Rust test must fail on. The stand-in still passes most of them, which (a1) says plainly. Old line 877, on which blocks rustdoc compiles, is corrected.
- **J3 and L6 (`--force-warn`).** A `.cargo/config.toml` written in the repository can carry `--force-warn` (a12, a12b). So in form (iii), that route is closed by the test, not by the compiler, and "as strong as (i) on every route written in the repository" was true of the test only. "No worse than today" for build flags now holds for form (i) and is qualified for (iii).
- **J4.** "All 14 limited cases", not 12.
- **L2 (rules for other tasks' modules).** The check's workspace-wide rules are listed as rules in the Amendments, the Consequences and the owner's list. ADR-0010 C2's option (c), a build script for a version line, is named as something they would touch.
- **L3 (the owner's list).** It is now the guardian of `69c8895`'s eleven points, corrected for form (i) and for the narrowed claim.
- **L4 (requirement 4 against X4).** X4 now says that requirement 4 is met for a user of v0.1, and knowingly not met in the text, which leaves ADR-0010's question open for any other compiler without saying so. It says why no sentence is proposed, and what would call for one. The table's row says the same.
- **L5.** X6's unit tests parse `SigBlk` as well as `SigIgn`.

**The reviews of `192061e`**, on pull request #56, which merged as `53d7d6b` with every answer Proposed:
- **The guardian:** routine; may merge as Proposed. M1 for the pull request's text, and M2 to M5 and three requirements on L4 as conditions on X3's acceptance, with a list of what the owner must be told.
- **The reviewer:** approved with nonblocking suggestions, M1 to M3 on the record, and I1 to I3 for the implementing step.

Both are same-vendor agent reviews, not independent ones. The revision that puts X3 and X4 forward for acceptance changes this for each:
- **Status.** X3's and X4's lines in the header and their status lines say they are accepted on 2026-12-10, in the pull request that "Decision evidence" names, by the coordinator, on both agents' reports on its head. X5 and X6 are not taken, and are kept, unchanged, as the fallback if the owner overrules X3. X5's "What would change it" no longer says it is withdrawn. The date, the reviewers and the evidence say how the record was proposed and how it is accepted.
- **The guardian's M1** (the text of pull request #56) was the coordinator's to fix there, and is not in this record.
- **The guardian's M2 (the gate).** X4's code does not merge while the Rust test passes a probe that "Follow-up" 2 lists. Said under (a1)'s claims, in test 16 and in point 9 of the owner's list. This revision also offered one alternative, narrowing the claim in the same change. It was dropped after the reports on `e85f2f1` (N1, below).
- **The guardian's M3 (the rules' costs).** (a1) names them: `asm` and `include` refused as ordinary names, `asm` being a natural module name in VTX-028's paths; `#[doc(hidden)]` refused; a task that needs any of them needs the test file in its `allowed_paths`. "Amendments", "Consequences and risks" and point 8 say the same. "Follow-up" 5 has the harness brief implementers on the rules, not only on the exception.
  - **Whether to narrow.** None is narrowed. Narrowing `include` to its invocations and `use` declarations was tried on the stand-in: it misses a13, a macro that takes `include` as an argument, which passes today's compiler and which the bare name catches. `asm!` needs `unsafe`, so the count of the keyword refuses it however the identifier rule reads, but narrowing `asm` would complicate the test for the sake of a name. Narrowing `doc` to its forms with `=` was not tried, so it is not proposed. a13 is added to the probes of test 16.
- **The guardian's M4, with the reviewer's M1 ("Weighed again").** It now compares like for like: the check could be had without X3 ("Follow-up" 7), so X3 makes the honest statement smaller by one crate leaving `forbid` and one `unsafe` call, the keyword twice in code where today it appears only in comments, in exchange for keeping C13. The conclusion is stated as my judgement, not as a fact. The bullet by pillar says the check could be had without X3. "Closes" is now "refuses". "What `forbid` checks today" credits the absence of compiled doctests to the reviewer of `192061e`'s count of 0, not to the stand-in.
- **The guardian's M5.** The root `Cargo.toml`'s comment is definite, in point 2 of the owner's list, in "Follow-up" 6 and in the handoff.
- **The guardian on L4.** X4's status line and its section on requirement 4 say it is accepted knowing that requirement 4 stays unmet in the text for every compiler other than this one. The owner is told (point 12). "Follow-up" 4 says no VTX-011 fixture assumes either reading for compilers in general.
- **The guardian's list for the owner.** Points 8 to 10 are changed as it asked: point 8 lists the rules and their costs, point 9 has M2's gate, and point 10 has the harness brief the rules and the root comment made, in the order of "Follow-up". Point 12 (requirement 4) and point 13 (X4 applies to the whole process: `kill -XFSZ`, and a child that would inherit the ignored signal; no text governs either) are added. X4's "What a user would see change" says the same of a child.
- **The reviewer's M2.** "In every form, the one crate at `deny`" now says that the reviewer of `69c8895` reran probes 06, 07, 13, 20 and `-A` on form (iii)'s `main.rs`, and the pin caught each, and that the reviewer of `192061e` lowered `vertex-xfsz` and the pin caught it. "Not established" says that the reviewers ran form (iii)'s binary through all 23 cases of their harness, and form (i)'s through the same, and what neither ran. The handoff of the first step is corrected the same way.
- **The reviewer's M3.** The Amendments row says that ADR-0010 C2's option (c) is a `--version` line, and that the record only notes that printing the git revision would need a build script. "Consequences and risks" and point 8 say the same.
- **The reviewer's I1 to I3** are in "Follow-up" 2, for the implementing step: the pinned text carries a `//!` line; item 4's rule on indented code blocks follows CommonMark and does not refuse today's 28 indented doc-comment lines in 8 files; a04 to a11 fail against the Rust test.
- **The order after acceptance** is at the top of "Follow-up": (a) the owner told, then the pull request that adds `Cargo.lock` to the task's paths; (b) the coordinator's pull request for the harness and the root `Cargo.toml`'s comment, before any implementer is briefed; (c) the implementing step, tests first, behind M2's gate.

**The reports on `e85f2f1`**, on pull request #57. That head is `718100b`, with the coordinator's `5562416`, which named #57 in "Decision evidence" and moved the board to review, and its `e85f2f1`, one line of the handoff.
- **The guardian:** an ADR is needed, and this record is it. X3 may be accepted at a head that fixes C1 to C3, text only, with no change of substance. X4 is right as written. It also gave conditions on the later steps, additions to the owner's list, and P4 points.
- **The reviewer:** approved with nonblocking suggestions, N1 to N6.

Both are same-vendor agent reviews, not independent ones. The revision after `e85f2f1` changes text only, and neither X3's nor X4's substance. For each finding:
- **C1 (what overruling costs, by when).** X3's status line, point 3 of the owner's list and the order in "Follow-up" now say it. Before (b) merges, nothing written is undone. After (b), the harness's two lines and the root `Cargo.toml`'s comment are put back. After (c), the crate, the call, the test and the five lines of `Cargo.lock` are removed as well. Each is done before X5 and X6 are put forward. The guardian named the costs of an overrule after (c). An overrule between (b) and (c) also puts back what (b) changed, so the record says "before (b)" where the brief said "before (c)". "Follow-up" 1 says that what has merged is undone first.
- **C2 (the architecture's rule on crates).** A new Amendments row cites `docs/architecture/compiler.md` line 3, "split crates only when interfaces justify it", with the reason for the third package: Cargo sets lint levels for a whole package ("Three forms"). Point 7, "Supersedes", the conclusion of "Which form" and "Consequences and risks" name it.
- **C3 (the manifest rule; a redundant `forbid`).** The rule that every other manifest takes `[lints] workspace = true` is now in the Amendments row, "Consequences and risks" and "Follow-up" 5, as it was in point 8. The cost of counting `unsafe_code`, that a redundant `#![forbid(unsafe_code)]` anywhere is refused, is under (a1), in point 8, the Amendments row and "Consequences and risks".
- **The conditions on later steps** are in "Follow-up":
  - step (a): the report to the owner is posted on pull request #57 before the `Cargo.lock` pull request opens, and that pull request cites it;
  - step (b): every rule is briefed, the rule on manifests included, and the root `Cargo.toml`'s "Two packages" is made true once `vertex-xfsz` lands (also item 6);
  - VTX-011: the coordinator copies item 4 into VTX-011's board entry before it is briefed;
  - step (c): the gate and I1 to I3, as before.
- **The owner's list.** Point 3 gains C1, point 7 gains C2 and N4. Point 14, what can be refused on its own (the form, which falls back to (iii); the rules for the whole workspace; the hand-written declaration, for the `libc` crate), and point 15, what X3 and X4 buy, are added.
- **The guardian's P4 points.**
  - Requirement 3's "does not treat it as granted" now says that X3 grants it, in pull request #57.
  - X3's and X4's status lines name #57 directly, as ADR-0010's do.
  - Decision authority gains ADR-0010's sentence, that the first-row answers stay in the record by the coordinator's decision, by the same procedure as a separate RFC.
  - The line in "Not established" on the harness lines records the guardian's finding that they are not governance, which Decision authority and "Follow-up" 5 also state.
  - The board and the pull request's text are the coordinator's.
- **N1 (the gate's alternative).** Dropped from (a1)'s claim, point 9, step (c) and test 16, and the earlier Review line on M2 says so. The gate has one form: X4's code does not merge while the Rust test passes a probe that the record lists. Narrowing what X3 promises would be an amendment of a first-row answer, with a guardian's report.
- **N2 (a07b).** Added to (a1)'s probes and to test 16's, with the reviewer's run. Test 16 adds a second computation: rustdoc's own count of doctests is 0 at the implementing step's head, and not 0 with each of a06 to a09 and a07b applied.
- **N3 (the rules, said four ways).** The Amendments row, point 8 and "Follow-up" 5 now restate items 2 to 4 in the same words. That adds the rule that only the exception may name `unsafe_code`, the rule on manifests, and block doc comments. "A doctest that compiles" becomes "every code fence in a doc comment is tagged `text`". The cost, that a fence tagged `sh`, `toml` or `ignore` is refused although rustdoc compiles none of them, is named under (a1), in point 8, the Amendments row and "Consequences and risks".
- **N4 (the call's position in `main`).** Test 16 checks that `main` begins with the call, with a probe that puts a statement before it. "Why it is sound", "Which form" and point 7 name it as what (iii)'s pin gave and (i) must test.
- **N5 (wording in "Follow-up" 2).**
  - Tests 3, 7, 8 and the half of 15 with no limit are named as guards that cannot fail first.
  - "The guard" says that dash unblocks a blocked signal and bash does not, with the reviewer's run, and that the guard reads the test process's own state.
  - `kill -XFSZ` is under "What no test covers", with the reason.
- **N6 (the handoff).** It lists the commits of this step, names the reviewed head, and its stale lines on the board and on the placeholder are corrected.

**The implementing step**, VTX-025's third, "Follow-up" (c), in `tools/cli/` and `Cargo.lock`. Its reviews are on its pull request.
- **What it adds.** The crate `vertex-xfsz` at `tools/cli/xfsz/`: its `src/lib.rs` is (a1)'s function with I1's `//!` line, and its lint table is the workspace's with `unsafe_code = "deny"`. A path dependency on it in `tools/cli/Cargo.toml`, the call as the first statement of `main`, and the five lines of `Cargo.lock`. Tests 1 to 15 and the SIGXFSZ from another process are in `tools/cli/tests/file_size_limit.rs`. Test 16 is `tools/cli/tests/unsafe_exception.rs`, with its reader in `tools/cli/tests/source_rules/`. Each test was written first and seen failing, except the guards 3, 7, 8 and the half of 15 with no limit. Its handoff, `docs/handoffs/VTX-025-xfsz.md`, gives the runs.
- **The gate.** Every probe test 16 lists fails the Rust test on a scratch copy of the step's head, and the probes that must pass pass: today's sources, attributes whose strings hold `doc` or `path`, and the words in comments and literals. rustdoc's count of doctests is 0 at the head, and 1 with each of a06 to a09 and a07b.
- **What the test refuses beyond the words of items 1 to 4.** Each is an added spelling, an ordinary reviewed change, and each is said where the record describes the test, with the probe that motivated it:
  - a macro's metavariable in an attribute (v1 and v2, under (a1)). It is a new rule for the whole workspace, so it is also in point 8, the Amendments row, "Follow-up" 5 and "Consequences and risks", with its cost;
  - the names of the call once each in `main.rs`, and the call's two names in no other source but the exception (m4 to m6, test 16);
  - `r#unsafe` counted as the keyword (item 2);
  - each documentation read with up to four columns fewer taken off (item 4). After the reviews of `f994de2` this reading was replaced; see below.
- **The corrections asked of this step**, made:
  - the guardian of `1c1f464`'s P4-1 and its reviewer's R4: X3's status line, point 3 and "Follow-up" say what is undone after (a) and after (c);
  - P4-2: (a1)'s claim, point 9, step (c) and the gate say that a narrowing takes all three steps of the first row;
  - P4-3 and R1: point 14's second bullet;
  - P4-4: requirement 3's line on the exception;
  - R2: "The guard" says exactly what dash and bash were seen to do;
  - R3: the test is added, and its line under "What no test covers" is gone;
  - R5: a07b is quoted whole, and "a package of its own" is said of form (i) only, in the Amendments row and, at the coordinator's request, in point 7;
  - the reviewer of pull request #59's R59-8: item 4's rule on `doc` in attributes is read with comments and literals set aside.
- **At the coordinator's request, for the guardian to judge:**
  - "The guard" says the test reads `/proc/thread-self/status`, and why, with the run that showed it;
  - where (a1) weighed narrowing `asm` and `doc` and listed the rules' costs, a narrowing read as needing only a reviewed change with the probes run again, against (a1)'s claim and the gate. Those lines, point 8, the Amendments row, "Follow-up" 5 and "Consequences and risks" now say what `.claude/skills/vertex-task/SKILL.md` says ("Rules that hold everywhere"): narrowing a rule is an amendment of X3, a first-row answer, with a guardian's report, a reviewer agent's approval and the owner told, and the probes run again; adding a spelling is an ordinary reviewed change to the test;
  - the run of a linker argument by the reviewer agent of pull request #60 is recorded where this record said the route was argued.
- **After the reviews of `f994de2`** (pull request #61: a mutation check, a prober and the guardian; the coordinator's dispositions are on that pull request):
  - item 4's reader is replaced by a smaller one that reads each run of doc comments alone and is linear in its length, item 4 above; the prober found quadratic and cubic times in the earlier one;
  - every rule the test enforces is stated where the record lists the rules, with its cost: items 2, 3 and 4 and items 6 and 7 under (a1), point 8, the Amendments row, "Follow-up" 5 and "Consequences and risks" (the guardian's F1);
  - point 8 is what the owner was told at acceptance, with pull request #61's additions marked (F2);
  - a false refusal that needs a rule narrowed costs an amendment of X3 through the first row (F3);
  - the route `#$g` is under (a1), "What the rule does not cover";
  - the Amendments row's list, the line on `kill -XFSZ` and "Follow-up" 4 on VTX-011's board entry are corrected (the guardian's P4 points).
- **After the reports on `190bf2a`** (pull request #61: the guardian, a mutation check and a prober; the coordinator's dispositions are on that pull request):
  - refusing tabs, and reading a doc comment split by an attribute as two runs, depart from the coordinator's dispositions on the prober's report on `f994de2` (a tab counted to the next multiple of four columns; a documentation read as rustdoc joins it). Both refuse more, and the coordinator accepted both;
  - `r#unsafe` counted as the keyword is in point 8, the Amendments row, "Follow-up" 5 and "Consequences and risks", in item 2's words; I2 says where it is met; the two sentences on lint tables name the nested `[workspace]`; point 7's correction is named with points 3, 9 and 14 (the guardian's four points and its Q3);
  - item 4's cost says what the reader does after a table's row, and no longer counts a heading, after which rustdoc 1.100.1 compiles an indented line; it gives the prober's measurement beside the implementing step's;
  - the wordings the prober found open are decided as the test has them, each pinned by a test: the rule on fence lines holds for a closing line and counts columns after the one space; a line in a `text` fence needs no plain line before it; `ignore` is refused; a letter and white space are Unicode's; lists have no bound on depth;
  - the route `#$g` and "Follow-up" 2 say what rustdoc's count, a check since pull request #62, refuses.
- **After the review of `6be7420`** (pull request #61: a reviewer agent found that the test passed four inputs that items 1 to 3 say it refuses; the coordinator's dispositions are on that pull request):
  - each of R61-1 to R61-4 has its probe as a test, written first and shown passing the check before the rule that refuses it, and its probe in the gate: the exception's manifest is pinned; a target's `path` is a relative `.rs` file below its manifest; a first line that rustc takes as a shebang, and a byte-order mark, are refused; every symbolic link is refused, which replaces the three cases the walk told apart; a `[project]` table is refused;
  - R61-5: keys count toward the reader's bound of 128, so a manifest of 20,000 dotted segments is a finding and not an abort, and item 7 says so;
  - R61-6 is not taken as stated: the runs under "The guard" show that `Command` keeps the parent thread's mask and that dash clears it for a command it forks, so the sentence it asked to correct stays, with those runs, and the guard is left as it is;
  - a survey of inputs of the same kind, in VTX-025's handoff, found a package named by a path under the root's `target/` or outside the repository, which passed the test while Cargo compiled its `unsafe` block, and a file whose name is not UTF-8 beside the name it reads as, which the test passed without reading it. Each is refused by a rule written test first. A dependency on a registry or a git repository is named as not closed;
  - each rule is in items 1, 2, 3 and 7 under (a1), point 8, the Amendments row, "Follow-up" 5 and "Consequences and risks", in the same words and with its cost, and each probe is in "Follow-up" 2.
- **After the guardian's report on `a156f5c`** (pull request #61; by the coordinator):
  - one claim of X3 is narrowed, as an amendment of a first-row answer: "any of the spellings the check lists, added anywhere in the workspace's sources, fails the test" becomes "added to a file the test reads", and "It cannot claim" gains "that the files the test reads are all that rustc and Cargo compile", here and in X3's summary. The record's own `path` form of `#$g` showed the old sentence false; the guardian of `190bf2a` and of `6be7420`, the same agent, had passed it. Nothing the test does changes with it;
  - "any change to its text fails the test" becomes "to its text or to its manifest", since R61-1 showed that the text alone did not pin what the crate compiles;
  - the pinned manifest's cost to a change of `[workspace.lints]` is stated in all five places;
  - the history of what review has found gains what pull request #61 found;
  - the list of items that carry added rules names item 1, and the pointer to this step's reports names `6be7420` and `a156f5c`.
- **After the review of `a156f5c`** (pull request #61: a reviewer agent found one more input of the kind, R61-7, and suggested R61-8; it found R61-1 to R61-5 fixed and withdrew R61-6; the mutation agent reported on the same head; the coordinator's dispositions are on that pull request):
  - R61-7: no Rust source lies directly in the root, and the root's manifest names no target there. ROOTPKG and its inline form are tests, written first and shown passing the check, and probes in the gate;
  - R61-8: no toolchain file lies anywhere below the root. TOOLCHAIN is a test, written first, and a probe; nobody ran it end to end, and "What a test that reads the sources cannot see" names `checks.sh` and `.github/` as review's;
  - R61-6, which this record had not taken as stated, was withdrawn by the reviewer;
  - each mutant the mutation agent sorted as a missing test has its test, which fails against it; the shebang reader's loop takes one character a pass, so that a comment left unskipped is a wrong answer and not a loop that does not end;
  - both rules are in item 3 under (a1), point 8, the Amendments row, "Follow-up" 5 and "Consequences and risks", in the same words and with their costs, and the rule on target paths says what it asks of the root's manifest; the paragraph before item 1 says that the two directories' names are compared exactly;
  - a build output kept as a tracked file under the root's `target/`, found by the implementing step while listing what can make rustc or Cargo read there, is named as not closed in the same five places.
- **After the reports on `786abad`** (pull request #61; by the coordinator, in `cec128b` and `1d93a67`, and by the implementing step for the tests):
  - the options table makes the narrowed claim too, and the amendment's sentence no longer told the reviewer agent's approval before it happened (the guardian of `786abad`);
  - the line on a tracked build output names the check proposed for it, and the sentence on what sets rustc's flags is narrowed (the reviewer of `786abad`'s R61-9 and R61-10);
  - nine tests for cases the mutation check of `786abad` found without one; no code of the test changed.
- **At the merge.** The reviewer agent approved `6f3fe21`, the amendment of X3 included, and the guardian found that the record's changes may merge at that head; pull request #61 merged as `82946d1`. The amendment's three steps were then complete: the guardian's report on `a156f5c`, the reviewer agent's approval, and the owner told in the coordinator's notes on that pull request.
- **After the merge** (by the coordinator, in pull request #64, which records VTX-025 as done, merged as `7ed51a8`): the sentence on what sets rustc's flags names a manifest's `[lints]` (the guardian of `6f3fe21`), and the pointer to the implementing step's reports names the merge. The line on a tracked build output says what pull request #63 merged, and "What happens when the test is not run" tells what its reviewer agent found and the two checks of the harness that answer it. No rule of the test changes, and no claim of X3: the record already said the test is checked only when it is run.
- **After the reports on `8685dc6`** (pull request #64; by the coordinator, in pull request #65): the counts of result lines in place of "one result line fewer" and the test's binary named with `tools/cli/tests/common/` and the forged line (the reviewer agent of `8685dc6`'s R64-2 and R64-1); pull request #64 named by its number, and the open question on the harness's two scripts written down (the guardian of `8685dc6`).
- **After the guardian's report on `ed8abc7`** (pull request #65, by the coordinator): the question on the harness's two scripts is put as a proposed answer, of the first row and not the owner's row, with the coordinator's wrong statement of whose it was told; what naming `tools/cli/tests/common/` costs a later task is said in the list of what the rules cost, under (a1), and, after the guardian's report on `7597be6` found it missing there, under "Consequences and risks" ("The test binds other tasks' modules"); pull request #65 is named by its number.
- **In pull request #66** (by the coordinator): the proposed amendment on the harness's checks is put forward for acceptance, with what it covers and does not, the three options and their costs, and a pointer from X3's status (the guardian of `7597be6` and of `1262b62`). The review skill says what a weakening change needs. After the reports on `e947aa4`: the guardian refused that head for "either script" where there are three, for the probes, which the record implied and the skill did not ask for, and for `--locked`, which the record does name as standing against a route; the reviewer agent approved it with suggestions, the first that "a check added" is not always harmless and that the list read as closed (R66-1), the second that `orchestration/capped` was not named (R66-2). Each is answered in the paragraphs under "What happens when the test is not run". The row in "Amendments" is the guardian's of `e947aa4` suggestion, with the scripts' names, "which no record bound before", the three steps and "In force once …" added by the coordinator. After the reports on `3396978`: the guardian refused that head for two sentences, "Not weakening: a check or a step added after the check before Cargo", which exempted a step that does what the same paragraph calls weakening, and the inputs for the count of doctests, which left out the ones that check alone guards; both are corrected, with `--locked` said of the two scripts that run Cargo and the toolchain question named as owed. The reviewer agent approved `3396978` with suggestions: a step after the check before Cargo that writes what Cargo reads later (R66-5, the guardian's first point, with a run); the scripts' `--locked` void once an earlier Cargo step drops it (R66-6); `#[ignore]` and the probes g1 and g2 among the inputs (R66-7); what `check_harness.py` notices (R66-8); a pin that is not a stable release (R66-9). Each is answered in the same paragraphs. After the guardian's report on `c210e93`, which refused that head for two sentences: "writes something Cargo or rustup reads later" covered every Cargo step, whose build output later steps read, and so contradicted the list of what is not weakening and the paragraph on `--locked`; and the toolchain paragraph said nothing of it was answered after answering part. The list now excepts a Cargo step's own build output, and `--locked` is covered on every Cargo step that passes it, the coordinator's earlier decision reversed. The reviewer agent approved `c210e93` with no findings it asked changes for, and five optional points, each taken: what `check_harness.py` does not notice (R66-10), the list read as examples (R66-11), item 3's reason in the record's own words and `RUSTC_BOOTSTRAP` (R66-12), whose words the row is (R66-13), and the forged result line named among what is not covered (R66-14).
- **Unchanged:** what X3 and X4 decide, but for the claim narrowed in pull request #61 and, once pull request #66 merges, what a change to the harness's checks needs, and the status lines at the head of the record. X3's and X4's own status paragraphs now say that this step implements them, and X3's what overruling it would undo after (a) and after (c).
