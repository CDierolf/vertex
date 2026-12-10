# ADR-0011 — A limit on file size: what `vertex` does when a write would pass it
Status: by answer. Each answer has its own status line, so that they can be accepted one by one. X1 and X2 of the revision reviewed at `1087ea8` are withdrawn (see "Review"). Their letters are not reused, and the answers are now X3 to X6.
- X3, one function, in the `vertex` command's `main.rs`, may use `unsafe`: Proposed.
- X4, the command ignores SIGXFSZ: Proposed, together with X3.
- X5, what the specification says if X3 is refused: Proposed, for that case only.
- X6, what the command does if X3 is refused: Proposed, for that case only.

Date: 2026-12-10. Proposed, and revised four times the same day: before review, to weigh option (g); after the reviews of `1087ea8`; after the reviews of `2b1ce59`, which changed X3's form and what the record says the project can claim about `unsafe`; and at the coordinator's request before those reviewers saw `bbc4cba`, which changed X3's form again, to one inside the task's paths (see "Review").
Authors: Claude (Claude Code; implementer agent; task VTX-025)
Reviewers: a Claude specification guardian agent and a Claude reviewer agent, who reported on `1087ea8` and on `2b1ce59` (see "Review"). Both are same-vendor agent reviews, not independent ones. Neither has reported on this revision.
Decision authority (owner or delegated agents): the coordinator, under GOVERNANCE.md ("Delegated engineering authority"), by the procedure of `.claude/skills/vertex-rfc/SKILL.md`.
- X3 relaxes the project's rule against `unsafe` for one function, in the command's binary crate. It leaves the language's meaning alone. It is the first row: a specification guardian's report, a reviewer agent's approval, and a report to the owner, who may overrule it. The guardian of `2b1ce59` holds that row required, since the ban is a boundary around code that reads untrusted input, and that X3 is the coordinator's to accept with the owner told, not the owner's alone. The rule is also written in two files of the harness, outside this task's paths; that guardian finds changing them is not a change of governance (see "Follow-up" 5).
- X4 adds no specification text. Under either reading of what the accepted text says for `build` and `--help`, the outcome X4 produces is the accepted one, and for standard error it is what C13 requires. It is the second row: a specification guardian's verdict that it leaves the meaning alone, and a reviewer agent's approval. It is accepted only with X3.
- X5 adds specification text, qualifies every status of sections 6.1 and 6.3, and withdraws C13's guarantee under a limit on file size. It is the first row, with a report to the owner, who may overrule it. It is put forward only for the case that X3 is refused.
- X6 adds no specification text beyond X5's. It is the second row, and is put forward only with X5.

Decision evidence (PR and reviewed SHA): none yet. The record merges as Proposed in a pull request of its own (the board's acceptance of VTX-025). Its acceptance is a later pull request, with X5's text only if X5 is accepted, and any code is a third.

Supersedes: none. Once accepted, and not before:
- X3 amends VTX-003's decision 3, under which the workspace forbids `unsafe`, for one crate, the `vertex` command's binary, and qualifies ADR-0010's requirement 6 ("as the compiler must be").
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

**A blocked SIGXFSZ** gives the "ignored" column too. That was run by the reviewer of `2b1ce59`, not by me: with the signal blocked in the parent (`pthread_sigmask`) before the command starts, today's command gave the "ignored" column in all 12 limited cases the reviewer ran (`build` under 0, 512 and 738 bytes, `--help` and `-h`, a usage cut at 69 bytes, append, offset 0, and standard error), and (a1) gave the same.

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
- **It cannot see code that holds no `unsafe` at all**, such as an object file a linker argument (`-C link-arg`) brings in. That is argued, not run.

So "the project has no `unsafe` anywhere, and the compiler checks it" is not wholly true today. What is true today:
- every crate forbids `unsafe_code`, and the compiler enforces it against attributes and `-A` for the code each crate writes itself, doctests apart;
- the workspace's Rust sources hold the word `unsafe` only in three comments, and no `unsafe_code` attribute, `asm!`, `global_asm!` or doctest that compiles (read by the stand-in described under (a1));
- nothing checks the sources as a whole, so the macro route, a doctest, `--cap-lints` and linker arguments are seen by no check.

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

## Requirements
1. **O2 holds in every case.** The output path names what it named before or the complete executable. It already does, and every option must keep it.
2. **No status 0 or 1 for an output or usage not completely written. For standard error, the status describes the source**, as C13 says today.
3. **The command is built with the standard library alone. `unsafe` is forbidden** by the rule set out above.
   - (a1) needs one exception to that rule. Only X3 can grant it, and this record does not treat it as granted. Every other option is weighed without it.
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

and `fn main() -> ExitCode { vertex_xfsz::ignore_file_size_signal(); … }`, before `vertex_cli::run`. In the form X3 now proposes, form (iii), the same two definitions without `pub` follow `main` in `tools/cli/src/main.rs`, and `main` begins `ignore_file_size_signal();`. The comments are shortened here from the scratch copies', whose code is otherwise the same.

**Three forms.** A crate that takes the workspace's lints cannot allow `unsafe` anywhere, since `forbid` cannot be overridden in it. Cargo does not let `[lints] workspace = true` be mixed with a lint of the crate's own. So the exception needs a crate with a lint table of its own, and there are three ways to have one:
- **(i) A crate of its own, `vertex-xfsz`, at `tools/cli/xfsz/`** (X3's form at `bbc4cba`).
  - Its `Cargo.toml` has `[lints.rust]` with `unsafe_code = "deny"` and `missing_docs = "warn"`, and `[lints.clippy]` with the workspace's six clippy lints, each as the workspace sets it. Its `src/lib.rs` is the function above and nothing else.
  - `tools/cli/Cargo.toml` gains `vertex-xfsz = { path = "xfsz" }` and keeps `[lints] workspace = true`. So the command's library and its binary, `main.rs`, keep `forbid`, and so does the compiler.
  - Cargo makes a path dependency inside the workspace's directory a member by itself. On the scratch copy `cargo metadata` listed three members, and the root `Cargo.toml` was unchanged.
  - **`Cargo.lock` changes**: one `[[package]]` entry for `vertex-xfsz` and one line in `vertex-cli`'s dependencies, five lines added. `cargo build --locked` refuses until it is updated ("cannot update the lock file … because --locked was passed"). `Cargo.lock` is a root file, outside VTX-025's `allowed_paths`. Widening a task's paths is the owner's to allow, not the coordinator's. So this form needs the owner's word, or a task of its own for the crate, added by a reviewed change to the board.
- **(ii) The command's own table** (this record's form at `2b1ce59`), inside the task's paths. `tools/cli/Cargo.toml` replaces `[lints] workspace = true` by the same table with `unsafe_code = "deny"`. `tools/cli/src/lib.rs` adds `#![forbid(unsafe_code)]`, which keeps the library at `forbid`. The function lives in `main.rs`. The binary, and the package's tests and examples, are left at `deny`. `Cargo.lock` and the root `Cargo.toml` are unchanged.
- **(iii) The command's own table, and `forbid` at every other crate root of the package** (X3's form), inside the task's paths.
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
- **In every form, the one crate at `deny` can be lowered the same ways.** In form (iii), `main.rs` has the same table as in (ii), and the reviewer's routes were not rerun there. In form (i) that crate holds only the pinned function, and in form (iii) only `main` and the function, so anything added to it changes the text the check compares (below). In form (ii) only the function is pinned.

**Why it is sound.**
- **The declaration matches the C function.** C's `sighandler_t signal(int, sighandler_t)` takes and returns a pointer-sized handler. The `libc` crate, 0.2.191 in the local registry, declares it as `pub fn signal(signum: c_int, handler: sighandler_t) -> sighandler_t` with `pub type sighandler_t = size_t`, and `SIG_IGN` as `1`. `usize` is `size_t` on Linux x86-64.
- **No code of ours runs in a signal context.** The arguments are constants. `SIG_IGN` installs no handler, no memory is passed or returned, and the result is an integer that is discarded.
- **It runs while the process has one thread, and before any write.** POSIX leaves `signal`'s effect in a process with several threads unspecified. The Rust runtime starts no thread before `main`, and `vertex_cli::run` starts the worker thread later. Nothing is written before `main`.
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

**What the project can claim about `unsafe`, and the check that pins it.** The compiler alone cannot pin the exception in any form. In form (i) it enforces `forbid` in every crate but one. In form (iii) it does too, as long as each crate root of the package other than `main.rs` opens with the attribute. In form (ii) it enforces nothing in `main.rs` that an attribute or a flag cannot lower. And, as today, it sees neither macros from another crate, nor doctests, nor build flags. So the claim rests on a test in `tools/cli/tests/` that reads every Rust source and manifest of the workspace, `compiler/` included, and fails unless all of these hold:
1. The exception's text equals the test's copy of it, byte for byte. In form (iii) that is the whole of `tools/cli/src/main.rs`. In form (i) it is the whole of `tools/cli/xfsz/src/lib.rs`. In form (ii) it is both definitions of `ignore_file_size_signal`, from the first doc comment to the end of the second.
2. With comments, string and character literals set aside, every Rust source of the workspace holds no more than the exception holds:
   - the keyword `unsafe` occurs only as often as in the exception, twice: the `unsafe extern` block and the call;
   - the identifier `unsafe_code` occurs only as often as in the exception (once, in its `allow`), plus, in form (ii), once in `lib.rs`'s `#![forbid(unsafe_code)]`, and in form (iii), once in each crate root's. That catches a lint attribute naming it at any level and in any form: `allow`, `expect`, `warn`, `deny`, inner or outer, inside `cfg_attr` or a macro's arguments;
   - `asm!`, `global_asm!` and `naked_asm!` occur nowhere;
   - `include!` and `#[path]` occur nowhere, so that no code comes from a file the test does not read.
3. Every manifest except the exception's takes the workspace's lints (`[lints] workspace = true`). The exception's lint table is the workspace's with `unsafe_code = "deny"`, so the two cannot drift. The root still forbids `unsafe_code`. No manifest declares a proc-macro crate or a build script, no package has a `build.rs` at its root, and the repository has no `.cargo/config.toml` or `.cargo/config`.
4. No doc comment opens a code block that rustdoc would compile: each block opens with `text`. No source has a `#[doc]` attribute or a block doc comment, which the test would not read.
5. In form (iii), every crate root of the package other than `main.rs` opens with `#![forbid(unsafe_code)]`, once comments are set aside. That covers `src/lib.rs`, each file directly in `tests/`, and any `main.rs` in a directory of `tests/`, and so would cover any binary, example or bench. The manifest declares no target but the library and the one binary, and turns off no automatic discovery of targets.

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

**What a test that reads the sources cannot see:**
- **Build flags given outside the repository.** `RUSTFLAGS` with `--cap-lints` lowers even `forbid` (shown above, today too). `--force-warn unsafe_code` lowers an inner `#![forbid(unsafe_code)]`, in form (iii)'s library and test crates, but not the table's. `-A unsafe_code` lowers `deny`. Code written with the `unsafe` keyword is still counted, but a linker argument can bring in code with none. Cargo configuration in the user's home or in a directory above the workspace is applied too, and was not tried.
- **Macro expansions from crates outside the workspace.** Today that means the standard library's, as it does today.
- **What happens when the test is not run.** The compiler's `forbid` is checked on every build. The test is checked when `cargo test` runs it, as `orchestration/checks.sh` and CI do.

**So, with X3 in form (iii) and the check, the project can claim:**
- every crate of the workspace except the command's binary forbids `unsafe_code`, enforced by the compiler. The compiler takes it from the workspace's table, as today. The command's library and its test crates take it from `#![forbid(unsafe_code)]` at their roots, which the test requires;
- the command's binary, `main.rs`, holds `main` and one `unsafe` call, `signal(SIGXFSZ, SIG_IGN)` with constant arguments, and nothing else, which the test pins whole;
- no other `unsafe` keyword, `unsafe_code` attribute, inline assembly, included file, compiled doctest, build script or proc-macro is in the workspace's sources, also pinned by the test. That closes the route through another crate's macro, and through a doctest, which nothing checks today.

**It cannot claim:**
- "no `unsafe` anywhere";
- that a test is as strong as the compiler: it reads text, and its lexing is its own;
- anything about build flags or Cargo configuration outside the repository, which is no worse than today.

**In form (i)**, the same claims hold with the crate `vertex-xfsz` in place of `main.rs`. The compiler, not the test, keeps `forbid` on every crate root of `vertex-cli`, new ones included. No attribute in its sources lowers it there, nor any flag tried but `--cap-lints`. An edit to `tools/cli/Cargo.toml` would lower it, and item 3 of the test catches that edit.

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
| What the project can claim about `unsafe` afterwards | `forbid` in every crate but the command's binary, by the compiler (in the command's library and tests through an attribute the test requires); `main.rs`'s text with its one call, and the absence of any other `unsafe`, asm, allowance, included file, compiled doctest, build script or proc-macro in the sources, by a test; nothing about build flags, as today | as today: `forbid` in every crate, by the compiler; nothing about another crate's macros or build flags (the check of (a1), without an exception, would add the first) | as today | as today | as today |
| Requirement 4, the open case said | nothing open | X5 | X5 | X5, and the mode's sentence | X5 |
| Requirement 5, no false status 2 | yes | yes | **no**, in a race | yes, with the acknowledgement | yes |
| Requirement 6, ordinary cost | yes: not measurable over 500 starts | yes with the variant: one read of about 4.5 µs; 1.1 ms under a limit | yes: not measurable | only with the variant: about 4.5 µs; 0.7 ms per write under a limit | yes |
| Specification text | none | X5 | X5 | X5, and a first-row sentence in 6.1 for the mode | X5 |
| Depends on | the C library's `signal`, already linked; the command's own lint table, an attribute at each other crate root of the command, and a test that pins `main.rs` | `/bin/sh`, `/proc`, the path of its own file | `/proc` | `/proc`, its own file readable, a second process | nothing |

**By `PILLARS.md`'s order:**
- **Security and correctness.**
  - (a1) gives the accepted status in every case found, and needs no text that withdraws a guarantee.
  - Its cost to security is one `unsafe` call, with constant arguments, reachable from no input, outside the code that reads the source. The compiler no longer enforces "no `unsafe`" alone. In form (iii), as in (i), it still enforces `forbid` in every other crate, and a test pins the exception and the rest of the sources. That test sees what no check sees today: the route through another crate's macro, and a doctest. Neither today's lint nor the test sees build flags.
  - In form (iii), the command's library and test crates keep `forbid` through an attribute whose presence rests on the test, and `--force-warn` lowers it where the table's holds. In form (i), the compiler keeps it there by the table.
  - In form (ii), the command's binary rests on the test alone, and `RUSTFLAGS` can lower `deny` there.
  - (a2) reaches the same state through an outside program, and only where that program and `/proc` are present.
  - (f) can refuse a write that fits.
  - (g) repaired needs a mode that a user can reach, and text to excuse it.
  - (d) keeps every departure.
- **Performance.** All are free for an ordinary run: (a1), (f) and (d) as they are, (a2) and (g) with the variant.
- **Developer experience.** (a1) and (f) give status 2 and a line, and nothing else changes. (a2) changes `argv[0]` in the re-executed process. (g) adds processes.
- **Reliability and maintainability.**
  - (a1), in form (iii), is one function in `main.rs`, the command's own lint table, sixteen lines of `#![forbid(unsafe_code)]`, and a test that reads the workspace's sources. The test pins `main.rs` whole, so every change to `main.rs` changes the test's copy too, and every new crate root of the command must carry the attribute. Form (i) puts the function in a crate of one file instead, and changes `Cargo.lock`. Form (ii) costs the compiler's enforcement in the command's tests and examples, and pins only the function.
  - (a2) is about forty lines and the parsing of two files of `/proc`.
  - (f) puts a look in every writer, and its failures can be shown only with a pause put in for the test.
  - (g) adds a mode, an acknowledgement and a sentence of the specification.
- **Independence.** (a1) uses a function the binary already imports, declared here rather than taken from the `libc` crate. (a2) depends on `/bin/sh`.

**Weighed again with the weaker guarantee stated**, X3 still wins on the first pillar:
- What it gives up is the compiler's sole enforcement of "no `unsafe`", which was never complete: another crate's macros and `--cap-lints` get past it today.
- It gives up that enforcement for one pinned call. In forms (i) and (iii) the compiler keeps enforcing `forbid` everywhere else, and the test closes routes nothing checks today.
- What refusing it gives up is a guarantee of the accepted specification (C13), and, under X6, a command that depends on `/bin/sh` and still has residual cases.

**Which form.** Form (iii) is the form to take.
- **Form (ii) is out.** It leaves `main.rs` at `deny` with only the function pinned, and the command's tests and examples at `deny`.
- **In the code that ships, (iii) is as strong as (i) on every route written in the repository.** The `vertex` binary is three crates.
  - The compiler crate is under the workspace's table in both forms.
  - The command's library has `forbid` in both. In (iii) it comes from an inner attribute, which refused every route the table refused.
  - The binary's own crate is at `deny` in both, and the test pins it whole in both. In (i) that crate is `vertex-xfsz`, in (iii) `main.rs`. Anything added to it changes the pinned text.
  - In each form, one edit turns the compiler's guard off, and the test catches it. In (i) that edit is to `tools/cli/Cargo.toml`, in (iii) to the attribute's line.
- **What (iii) gives up against (i):**
  - **A new crate root of the command without the attribute**, a test file, an example, a bench or a second binary, is held at `deny` by the compiler, not `forbid`, until the test is run. The test then fails and names the file. In (i) the table covers it at once. Shared modules such as `tests/common/mod.rs` are covered by the `forbid` of each test crate that includes them.
  - **`RUSTFLAGS="--force-warn unsafe_code"`**, given outside the repository, lowers the library's and the tests' `forbid` to a warning, where the table's holds. It adds no route that `--cap-lints`, which lowers both, does not already give, and it adds no code: any `unsafe` keyword is still counted by the test.
  - **Every change to `main.rs` changes the test's copy of it.** In (i), `main.rs` is free and `vertex-xfsz` is pinned instead.
- **What (i) costs that (iii) does not:** `Cargo.lock`, outside VTX-025's `allowed_paths`. Widening a task's paths is the owner's to allow, not the coordinator's. So (i) would need the owner's word, or a task of its own for the crate added by a reviewed change to the board, and a crate added to the workspace for one function.
- **Doctests are outside every form's `forbid`**, as they are outside today's. The test closes that route in every form (item 4).

(i) is stronger than (iii) in two places. The command's crates that do not ship rely on the compiler rather than the test. In the library, which ships, `forbid` holds against `--force-warn`, a flag set outside the repository. (iii) is inside the task's paths. So X3 takes (iii), and the owner is told that (i) remains open to them.

**The coordinator's reading**, which they gave as a reading and not an instruction, was that (g) has lost its case: it needs a handshake and specification text to do what (f) does without either, and (a1), if permitted, makes X1 unnecessary and closes every case. On the evidence above I agree about (g) and (a1).
- I differ on one point. (f) does not do all that (g) does: it misses the two races, and it can refuse a write that fits.
- So if X3 is refused, I put forward (a2) with the variant, not (f). Once re-executed it is exactly (a1). It never refuses a write that fits. Its residual cases are environmental, or a variable the caller sets, or a limit put on the process after it started.

## The answers
Each is weighed as above. The specification text, where there is any, is quoted exactly as it would be applied in the commit that accepts it.

### X3 — One function, in the `vertex` command's `main.rs`, may use `unsafe`
**Status:** Proposed. First row: a specification guardian's report, a reviewer agent's approval, and a report to the owner, who may overrule it. The coordinator accepts it, with the owner told; it is not reserved to the owner. Its form has been revised twice:
- after the reviews of `2b1ce59`, from the command's own lint table, form (ii), to a crate of its own, form (i);
- at the coordinator's request, before those reviewers saw `bbc4cba`, from form (i) to form (iii), which stays inside the task's paths.

**Question.** May the workspace hold one function that uses `unsafe`, called first in `main` of the `vertex` command, to ignore SIGXFSZ?

**Answer: yes, in form (iii) of (a1), and nothing more.**
- `tools/cli/src/main.rs` holds `main` and `ignore_file_size_signal`, and nothing else. `main` calls the function first.
  - The function alone carries `#[allow(unsafe_code)]`.
  - It is compiled only for Linux x86-64. It holds one `unsafe extern "C"` declaration of the C library's `signal` and one call, `signal(SIGXFSZ, SIG_IGN)`, and elsewhere it does nothing.
- `tools/cli/Cargo.toml` has the workspace's lint table with `unsafe_code = "deny"`, in place of `[lints] workspace = true`.
- Every other crate root of the package opens with `#![forbid(unsafe_code)]`: `src/lib.rs`, each test file, and any later example, bench or binary. `vertex-compiler` keeps the workspace's lints, so `forbid`.
- A test in `tools/cli/tests/` pins `main.rs` whole, requires those attributes, and checks the workspace's sources and manifests as (a1)'s "What the project can claim about `unsafe`" describes.
- The root `Cargo.toml` keeps `unsafe_code = "forbid"` for the workspace. Nothing outside `tools/cli/` changes, and `Cargo.lock` stays as it is.
- Form (i), a crate of its own, is stronger in the two places "Which form" names. It needs `Cargo.lock`, outside VTX-025's `allowed_paths`. Widening a task's paths is the owner's to allow, not the coordinator's. So (i) needs the owner's word, or a task of its own for the crate added by a reviewed change to the board, and this answer revised.

Any other `unsafe` needs a decision of its own.

**Why the first row.** The table's first row names "a security boundary". The guardian of `2b1ce59` found the ban on `unsafe` to be one, around code that reads untrusted input, and held the first row required. X3 reverses an accepted decision, VTX-003's decision 3, which expected "a reviewed change to the root `Cargo.toml`". The root `Cargo.toml` is left saying `forbid`, which stays true of every crate but one.

**What the project can and cannot claim afterwards** is set out under (a1), "What the project can claim about `unsafe`". In short:
- **It can claim** `forbid` in every crate but one, enforced by the compiler. In the command's library and test crates it comes from an attribute the test requires. It can also claim one pinned call, with no other `unsafe`, asm, allowance, included file, compiled doctest, build script or proc-macro in the sources, enforced by a test.
- **It cannot claim** "no `unsafe` anywhere", nor anything about build flags given outside the repository. The second is no worse than today.

**What the owner is told at acceptance.** This is the guardian of `2b1ce59`'s list, corrected for this revision:
1. X3 permits one `unsafe` call, `signal(SIGXFSZ, SIG_IGN)`, in `main.rs` of the `vertex` command, called first in `main`. That one crate is at `deny`, and a test pins its whole text. The compiler keeps `forbid` by the workspace's table. The command's library and test crates keep it by `#![forbid(unsafe_code)]` at their roots, which the test requires. A test, not the compiler, pins the exception, requires those attributes, and checks that the sources hold no other `unsafe`.
2. It reverses VTX-003's decision 3, accepted in pull request #11, for that crate, and qualifies ADR-0010's requirement 6, "as the compiler must be". The root `Cargo.toml` still says `forbid`, and `Cargo.lock` does not change.
3. Only (a1) gives the accepted statuses in every case found. Refusing it means X5 and X6: C13's guarantee is withdrawn under a limit on file size, every status of sections 6.1 and 6.3 is qualified, and the command re-executes itself through `/bin/sh` when a limit is set, with residual cases.
4. It uses a declaration written here rather than the `libc` crate, against the letter of `PILLARS.md` line 17 ("Prefer audited dependencies over unsafe reinvention"). The crate's `signal` is itself `unsafe` to call, so the crate would not remove the exception. It would be the first external crate, and it runs a build script.
5. It is a precedent. ADR-0010 left C2's closed standard output open for the same reason, the absence of `unsafe`, and a later case may ask for the same.
6. What the project can and cannot claim afterwards, as above. "No `unsafe` anywhere, and the compiler checks it" was not wholly true before X3 either: another crate's macros, doctests and `--cap-lints` get past `forbid` today.
7. The form. Form (i), a crate of its own, would keep `forbid` on every crate root of the command by the compiler, new test files included, and against `RUSTFLAGS="--force-warn unsafe_code"`, which lowers an inner attribute. It needs `Cargo.lock` changed, outside the task's paths, and widening them is the owner's to allow. Form (iii) was taken because it stays inside the paths and is as strong in the code that ships on every route written in the repository. The owner may prefer (i).
8. It rests on same-vendor agent reviews only.

**What would change it:**
- the owner's overruling;
- the owner allowing `Cargo.lock` into the task's paths, or a task of its own for the crate, and preferring form (i);
- a route found inside the repository that lowers an inner `#![forbid(unsafe_code)]` and not the table's;
- a standard library that gains a safe way to ignore a signal, which would make X3 unnecessary;
- evidence that the call is unsound on the target.

### X4 — The command ignores SIGXFSZ
**Status:** Proposed, together with X3. Second row: no specification text. The accepted text already says what follows from a write that fails and is reported: row 2 and the last sentence of section 6.3 for the output, C2 for the usage, C13 for standard error. X4 makes the command conform to it. It changes the command, so under the board's acceptance it is not implemented before it is accepted, and no conformance fixture relies on it.

**Question.** Should the command keep SIGXFSZ from ending it, and how?

**Answer: yes, by option (a1), in X3's form.** `main` calls `ignore_file_size_signal`, defined after it in `main.rs`, before anything else, so a write past the limit fails with `EFBIG` and is reported like any other:
- `build`: status 2 after the four phases and after code generation (C16), `vertex: <output>: cannot write the output: <reason>`, and the temporary file removed. The wording is not normative (C5).
- `--help` and `-h`: status 2, with what fitted left in the file.
- Standard error: what does not fit is lost, and the status is unchanged (C13).
- The internal error's line: status 3 (O6, C12).

It ends the command's departure from C13. For `build` and `--help`, it gives the accepted outcome under either reading of "What the accepted text says": nothing then ends the process, so whether being ended would have departed no longer arises for this command. It does not choose a reading. ADR-0010's open question stays open in the text for any other compiler. This record does not decide it, and deciding it would be a question of the first row. For a user of v0.1 nothing is left open (requirement 4).

**What a user would see change:**
- `build` under a limit smaller than the executable: status 2 and a line, and no temporary file, where today it is ended (153) and leaves one.
- `--help >file` under a limit the usage would pass, `>>file` past it included: status 2, where today it is ended.
- `check`, `build` and a usage error with standard error a file at its limit: their own status, with what does not fit lost, where today they are ended.
- A SIGXFSZ sent by another process (`kill -XFSZ`) is ignored, where today it ends the command. No text governs that.
- Nothing else changes, and nothing measurable with no limit. A parent that already ignores or blocks SIGXFSZ sees no change.

**What would change it:** X3 refused; then X5 and X6.

**Specification text.** None.

### X5 — What the specification says if X3 is refused
**Status:** Proposed, only for the case that X3 is refused. First row, with a report to the owner, who may overrule it.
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

**What would change it:** X3 accepted; then X5 is not needed and is withdrawn.

### X6 — What the command does if X3 is refused
**Status:** Proposed, only with X5. Second row: no specification text beyond X5's, and no ground of refusal added. Its status 2 is reported by the operating system, as row 2 needs.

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
Under the board's acceptance of VTX-025, the record merges as Proposed. Then its acceptance merges, before any code is written. Then the command changes, tests first.

**1. The acceptance** (VTX-025): one pull request.
- If X3 is accepted, it has X3 and X4, and touches only this record. There is no specification text. Before X4 is implemented, the coordinator changes the harness ("Follow-up" 5). Form (iii) needs nothing outside `tools/cli/`. Form (i) would need `Cargo.lock`, outside VTX-025's `allowed_paths`. Widening them is the owner's to allow, not the coordinator's, so (i) would need the owner's word, or a task of its own for the crate added by a reviewed change to the board.
- If X3 is refused, it has X5 and X6, and touches this record and the specification, with X5's text applied as the scratch copy shows.
- The owner is told of X3, or of X5, and may overrule it. An answer that is not accepted is not implemented.

**2. The command, under X4** (VTX-025, `tools/cli/` only), only once X3 and X4 are accepted. The tests are written first, and each is shown to fail without the change. The outcome each has at `cc85c8b` is the one observed above. Each runs `vertex` through `/bin/sh`; `"$VERTEX"` is the command.

**The guard.** Neither a shell nor safe Rust can reset a signal that was ignored when it started, or unblock one. So on a runner that ignores or blocks SIGXFSZ, the tests that fail today would pass without the change. Each test that depends on SIGXFSZ being at its default first reads `/proc/self/status`, and fails with a message saying why if bit 24 of `SigIgn` or of `SigBlk` is set. Those tests are 1, 2, 4 to 6, 9 to 14, and the limited half of 15.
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
  16. The check of (a1), "What the project can claim about `unsafe`", items 1 to 5, over every Rust source and manifest of the workspace. Today it fails: there is no exception, and no crate root of the command opens with the attribute. `check_unsafe.py`, its stand-in, gave 21 findings on today's sources with form (iii)'s rules. The stand-in fails on each of the reviewer of `2b1ce59`'s probes 06, 07, 13 and 20. It also fails on a test file without the attribute, and on the attribute moved into a module. The implementing step shows the same of the Rust test, each probe applied to a scratch copy, and says so in its handoff.
- **Unchanged**: `output.rs::a_write_that_fails_leaves_the_old_output_and_no_temporary_file` and `help.rs::a_usage_that_cannot_be_written_to_a_file_is_status_2`, which ignore SIGXFSZ in the shell, keep passing.
- **What no test covers, and why:**
  - **The internal error's line under a limit.** The real binary has no stand-in that panics, and the call is in `main`, not in `vertex_cli::run`. It is shown on the scratch example only, and the handoff of that step must say so.
  - **A limit lowered by another process during the run.** It needs a pause the command does not have.
  - **A PID namespace.** Tests need not depend on `unshare`, which was shown on the scratch copy only.
  - **Build flags and Cargo configuration outside the repository**, which no test of the sources can see. The compiler's own refusals in form (iii), of a stray `unsafe` or a second allowance in `lib.rs` or a test file, are shown on scratch copies and are not tests.
- **Measured**: the time of `build`, and of `check` with standard error a file, with and without the call, on sources at three sizes a factor of four apart, as `.claude/skills/vertex-task/SKILL.md` asks.

`ulimit -f` counts 512-byte blocks in dash. From memory, and not checked here, bash run as `sh` counts 512-byte blocks too; bash run as `bash` counts 1,024 (observed). A test that depends on the unit should use limit 0, a size that is a whole number of 512-byte blocks, or `prlimit`. Whether `prlimit` is installed on the CI runners was not checked.

**2'. The command, under X6** instead, only once X5 and X6 are accepted:
- Tests 1 to 14 as above, each under a limit set before `vertex` starts, with the same guard on `SigIgn` and `SigBlk`.
- With the guard variable set by the test: today's outcome (153), as X5 allows.
- With no limit: no second start. Not observable from outside without a trace, so it is argued in the handoff.
- **Unit tests, written by hand:** the parsing of `/proc/self/limits` (unlimited, a number, a missing line) and of `SigIgn` (bit 24 set and clear).

**3. The generated program's trap** is now VTX-028 on the board (added by the coordinator in `de8b690`). Nothing in X3 to X6 reaches section 5.2 or code generation. The trap's own fix would block SIGXFSZ with SIGPIPE in its one `rt_sigprocmask`. That blocking the signal makes the `write` fail with `EFBIG` was not run here, and is VTX-028's to show.

**4. VTX-011** (conformance) waits for this task. No fixture relies on any answer here. X4 adds no text, and X5 leaves the outcome open. VTX-011 carries the limitation statement that matches what is accepted.

**5. The harness, if X3 is accepted.** `.claude/skills/vertex-task/SKILL.md` ("No external crates, no `unsafe`") and `.claude/agents/vertex-implementer.md` ("`unsafe` forbidden") would then state the rule without its one exception.
- The coordinator changes both in a reviewed pull request of its own, after X3 is accepted and before any implementer is briefed for X4.
- The guardian of `2b1ce59` finds this is not a change of governance. `.claude/README.md` says: "A change to who may review, merge or decide is a change of governance and needs the owner's approval", and this changes none of those.
- The change is outside this task's paths.

**6. The root `Cargo.toml`, if X3 is accepted.** VTX-003's decision 3 expected "a reviewed change to the root `Cargo.toml`". X3 leaves it saying `unsafe_code = "forbid"`, which stays true of every crate but the command's binary. A comment there naming the exception and ADR-0011 is the coordinator's to make, in a pull request of its own, outside this task's paths.

**7. The check, whatever is accepted.** Without an exception, the check of (a1) would close a route that nothing checks today: `unsafe` in a macro of one crate of the workspace, used from another, gets past `forbid`. Under X5 and X6 it could be added with an empty exception. Whether to add it then is the coordinator's; it would be a test in `tools/cli/tests/`, inside this task's paths.

## Amendments
Each amendment is in force once its answer is accepted, and not before. None of these records is edited.

| Answer | Amends | How |
| --- | --- | --- |
| X3 | VTX-003's decision 3 (the workspace forbids `unsafe`; pull request #11) | One crate, the `vertex` command's binary (`tools/cli/src/main.rs`), denies it instead, with one allowed function, and a test pins the file whole. The root `Cargo.toml` keeps `forbid`. Every other crate keeps it: the compiler by the workspace's table, and the command's library and test crates by `#![forbid(unsafe_code)]` at their roots. |
| X3 | ADR-0010's requirement 6, "Each answer can be built with the standard library alone and without `unsafe`, as the compiler must be" | "As the compiler must be" no longer holds without exception: the compiler has one pinned `unsafe` call. The requirement still binds ADR-0010's own answers, which were weighed under it. |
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
- **X3 makes "no `unsafe` anywhere" untrue for one function, in one crate.**
  - Every other crate keeps `forbid`, which the compiler enforces against attributes and `-A`. In the command's library and test crates it is an attribute at the crate's root. The test requires that attribute, and `--force-warn unsafe_code` lowers it where the table's `forbid` holds.
  - The exception and the absence of any other `unsafe` in the sources rest on a test that reads text. A change to the test is visible to its reviewer, but the test is not the compiler.
  - The function is reachable from no input, and its arguments are constants.
- **Build flags stay outside every check**, as today: `--cap-lints` lowers `forbid`, and a linker argument needs no `unsafe`. X3 neither opens nor closes that, beyond `--force-warn` above.
- **The command's lint table repeats the workspace's.** A lint later added to the workspace would not reach the command's library, binary and tests unless the table is changed too. The check compares the two tables, so they cannot drift silently.
- **Every new crate root of the command must open with `#![forbid(unsafe_code)]`**: a test file, an example, a bench or a second binary. Without it the compiler holds that crate at `deny` only, and the test fails and names the file.
- **Every change to `main.rs` changes the test's copy of it**, since the test pins it whole.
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
  - The binaries of forms (i) and (iii) were each run in five limited cases and with no limit, not in every row of (a1)'s table.
  - The inner `#![forbid(unsafe_code)]` was compared with the table's only on the routes named under (a1), and only with `cargo check`. No other flag or attribute was searched for that lowers one and not the other. Why `--force-warn` lowers the attribute and not the command-line `--forbid` was not looked into.
  - That rustdoc compiles only the doctests the stand-in's rule refuses (a block not marked `text`) was taken from rustdoc's behaviour on one probe and today's fences, not from its documentation.
  - The check exists only as a Python stand-in, `check_unsafe.py`, run on source copies. Its lexing of comments and literals is its own, and the Rust test's would need the same care. The stand-in was not run against a built probe, only against sources. That the probes it catches also compile under form (ii) is the reviewer of `2b1ce59`'s finding.
  - `--cap-lints` was shown to lower `forbid`. That a linker argument can bring in code with no `unsafe`, and that Cargo configuration above the workspace or in the user's home applies, are argued, not run.
  - `kill -XFSZ` against (a1) was run once, on a `check` waiting on a FIFO.
  - Under (a1), a limit lowered during the run, and the internal error's line in the real binary, were argued, or shown on a scratch example only.
  - The constants 25 and 1 were checked on this host and in the `libc` crate's source. Other architectures were not checked. glibc's `signal` was seen only through `strace`, as `rt_sigaction` with `SA_RESTART` (the reviewer's observation).
  - (a2): the variant together with the `SigIgn` check was not built as one prototype; its parts were measured apart. Its run at mode 0111 or in a PID namespace, and after its file is replaced or deleted, were not tried.
  - (g)'s acknowledgement, and (f)'s look in the panic hook, were not prototyped.
  - The dynamic loader case of G2 was argued by the guardian, not run.
  - Whether the harness lines are "the charter and review protocol" of GOVERNANCE.md is not decided here.

## Validation
For the record as proposed: it changes no code and no specification text, and `orchestration/checks.sh` passes. Its facts are the runs of "Context" and "Options", whose scripts and outputs the handoff of VTX-025 lists.

For the acceptance:
- With X3 and X4, the specification does not change.
- With X5, the specification gains exactly the three texts quoted under X5 and the header change, and nothing else. The test of the kinds still passes, since no row of the table of kinds changes.

For X4's implementation: the tests of "Follow-up" 2, each shown to fail without the change, and the measurement it names. For X6's: those of 2'.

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
- **Who may widen a task's paths.** `bbc4cba` said in several places that the coordinator would add `Cargo.lock` to VTX-025's `allowed_paths`. The coordinator may not: widening a task's paths is the owner's to allow, not the coordinator's. Every such sentence now says so, here and in the handoff. Form (i) would need the owner's word, or a task of its own for the crate added by a reviewed change to the board.
- **Form (iii), weighed and taken.** It was built on a scratch copy and passed fmt, clippy, rustdoc and `vertex-cli`'s tests, with `Cargo.lock` unchanged. Its binary gave the same statuses as form (i)'s.
  - An inner `#![forbid(unsafe_code)]` in `lib.rs` and in a test file refused every route the table's `forbid` refused. Its one difference, `RUSTFLAGS="--force-warn unsafe_code"`, is recorded.
  - The stand-in, given form (iii)'s rules, still fails on probes 06, 07, 13, 20 and the eleven others. It also fails on eleven new probes: nine of a crate root whose attribute is missing or misplaced, or of an edit to `main.rs`, and two of a doctest.
  - Doctests were found to be outside `forbid` today, and the check now refuses a compiled doctest in every form.
  - "Which form" compares (i), (ii) and (iii) and says what (iii) gives up against (i).
