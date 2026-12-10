# Engineering handoff — VTX-021, command behaviour: decision record

Task ID: VTX-021
Primary: Claude (implementer agent)
Reviewer: a Claude specification guardian agent and a Claude reviewer agent. Both reviews are same-vendor agent reviews, not independent ones.
Branch: `docs/adr-0010-command-behaviour`
Base SHA: `cc83e29` (`main`). Earlier commits on the branch:
- `3d02aeb`: the coordinator's claim;
- `9e47f0e`: the first revision of the record and this handoff;
- `3aab317`: the coordinator's change to this task's acceptance;
- `d7ed120`: the second revision.

Head SHA: the commit that adds this revision. The coordinator records it in the board's `head_sha` of VTX-021.
Status: done, merged as `9fa4443` with every answer Proposed. What follows in this line is the state at review: third revision, answering the guardian's second report and the reviewer's second review on `d7ed120`. Both said the record may merge as Proposed. ADR-0010 is `Proposed`, and so is each of its answers.

## Scope and acceptance criteria
The board's acceptance, as the coordinator changed it at `3aab317`:

> ADR-0010 proposes an answer to each of the ten decisions and five gaps of the specification that the handoff of VTX-010 lists, and to the question of an existing output that is not a regular file (finding F2 of the review of pull request #39), saying for each what a user sees. … Specification text is added only for answers that are accepted, in the same change as the acceptance. No behaviour of the command changes in this task … Work that depends on this task may follow a Proposed answer, if its handoff says so, only where the answer fills a case the accepted specification does not decide and is what the command already does. An answer that changes accepted text or the command's behaviour is neither implemented nor relied on by a conformance fixture until it is accepted; the record says which answers those are.

This change writes the record and this handoff, and nothing else:
- no code;
- no specification text, although `docs/specification/language-v0.1.md` is in the task's paths, because no answer is accepted yet;
- no board change;
- no other decision file.

For each answer with specification text, the record quotes the section, the old words and the new words, so that the commit that accepts an answer can apply them mechanically.

## Specification and ADR references
- `docs/specification/language-v0.1.md`, sections 2.1, 5.2, 6.1, 6.2 ("Escapes in a diagnostic" and the table of kinds) and 6.3.
- ADR-0005 T1, the rule for a trap's standard error, which C13 follows.
- ADR-0006 O1 to O8, its rationale and its amendment on escapes.
- ADR-0009 Z4.
- `docs/handoffs/VTX-010-cli.md`:
  - "Decisions (accepted vs proposed)", decisions 1 to 10;
  - "Gaps in the specification", gaps 1 to 5;
  - "Review findings and resolution", F2 and the rulings.
- ROADMAP.md: "Versioning and compatibility guarantees require their own accepted ADR".
- `PILLARS.md`, the ordered priorities. `.claude/skills/vertex-rfc/SKILL.md`, the procedure.
- Pull request #41: the guardian's reports and the reviewer's reviews on `9e47f0e` and `d7ed120`, in full.

## Implementation and files changed
- `docs/decisions/0010-command-behaviour.md`: revised.
- `docs/handoffs/VTX-021-command-behaviour.md`: this file, revised.

### What changed in the third revision, and why
- **GNU ld's behaviour, corrected** (the reviewer's S1).
  - The second revision said ld wrote through a link to standard output into a pipe of collect2's. That was my inference from the 15,768 bytes in the file, not a trace, and it was wrong.
  - Rerun with traces, ld on its own and through gcc: there is no `pipe` or `pipe2` call. ld decides by the size of what the output names, links followed.
    - Not 0: ld unlinks a name that is a regular file or a link, and creates a regular file.
    - Otherwise: it writes through.
  - So a link to an empty file is written through and its target overwritten, and a link to a non-empty file is replaced. A link to standard output is written through when the file is empty (`>file`) and replaced when it is not (`>>file`).
  - C9's evidence, its summary, the Review section and this handoff are corrected.
- **C8 and C9 no longer contradict each other** on a symbolic link to the source (the guardian, the reviewer's S2). C9's last sentence ends "is replaced unless another bullet of this section refuses it".
- **A link whose target cannot be examined** (S2, the guardian).
  - Both cases were run against today's command: a loop of links (`out -> out`) and a link through a directory with mode 000. Each exits 0 and the link is replaced.
  - (b′) keeps that, and C9's text says so. The reasons:
    - the rename touches only the link;
    - a loop names nothing;
    - root never meets `EACCES` on the way;
    - refusing would break a command line that works today.
- **A link to a directory** (the guardian). (b′) refuses it, and today it is replaced (observed). It is now under "what a user would see change" and in the follow-up's tests. Observed: ld replaces such a link, and rustc refuses it.
- **The order of acceptance** (the guardian).
  - Row 2's shared old words are now "for `build` only, an output that cannot be written". The shorter quotation also occurred in C5's paragraph.
  - C2's acceptance after C4 rewords C4.
  - The race line says "the checks above of what the output path names" instead of "C8 and C9".
  - A new subsection, "Applying the texts", gives the rules for any order.
- **C12 changes accepted text** (the guardian). "Not status 0 or 1" narrows Z4's sentence for memory. The status line, the header, the Question, the table of questions, the Follow-up and the VTX-011 line say so. Its first-row acceptance is stated.
- **C6 waits for acceptance** (the guardian, the coordinator). The board governs, and the record says so plainly.
- **`ls` and `cat` are uutils coreutils 0.10.0** (S3), checked with `--version`.

### What changed in the second revision, and why
- **Changes of accepted text are named as such** (guardian point 1 and point 3).
  - **What changed:** the title, the Question, the header and each answer's new status line say which answers change accepted text: C2, C3, C8 and C9. They also say that these need the first row of the skill's table, with a report to the owner.
  - **Today's departures:** the Question says that today's command already departs from the accepted text in C3's case, and that `build bad.vtx -o -out` exits 2 while `check bad.vtx` exits 1, against O7 as written. Only C3 and C4 accepted together resolve this.
- **Nothing that changes text or behaviour is followed before acceptance** (guardian point 3; the board at `3aab317`).
  - The Follow-up no longer lets C2, C8 or C9 be implemented, or any fixture rely on C2, C3, C8 or C9 (or on `build bad.vtx -o -out`), before acceptance.
  - It adds a follow-up for the case that C3 and C4 are rejected.
  - On C6 the record follows the board, which holds it back too, and says that the guardian and the coordinator's brief would allow it. See "Known limitations".
- **Answers can be accepted one by one** (guardian point 4).
  - Every answer has a status line.
  - The record states which must be accepted together (C3 with C4) and which texts depend on which: C4 has a wording with C2 and one without; C1 and C5 now hold either way; C8 and C9 share four texts applied once.
- **C9 recommends (b′)** (reviewer R1; the guardian's residual on C9). A symbolic link to an existing file that is not a regular file is refused too. The statements about GNU ld and rust-lld are corrected from new traces. What (b′) still misses, `/dev/stdout` or `/dev/stderr` while that stream is a regular file, is stated and accepted in words. Option (e), refusing every link, is weighed and set aside.
- **Text corrections:**
  - C1 says what each form contains (R2).
  - C2's row 0 matches its bullet. `--version` is deferred for ROADMAP's versioning ADR. Help exits 2 when the usage cannot be written (R5).
  - C3 reconciles its advice line with its sentence.
  - C4: "on a usage error it reads no source and creates no file", with two wordings (R2, R7).
  - C5's list is an example and speaks of the compiler (R3).
  - C8 defers O1 to the bullets below, says when it looks, and says that a link to the source, like a hard link, is refused though nothing would be lost (R7).
  - C9: "when it looks just before the rename".
  - C12 is narrowed to memory, time, threads and processes, keeps "not status 0 or 1" and keeps other reported failures as status 2 (R6).
  - C13 covers standard error only.
  - The Amendments table adds O6 for C8 and C9, drops O3 with the reason, and names the effect on ADR-0006's rationale. The header agrees.
  - R7's small points: T1 quoted as it reads, 1.77 GiB, the sticky-directory sentence.
- **New questions** (guardian point 6):
  - C16: status 3 from code generation comes before C8's or C9's status 2, as today.
  - The file-size limit (SIGXFSZ) is recorded as an open question with its own follow-up, not decided.
- **The follow-up's tests are corrected** (R4).
  - No test counts 16,777,216 lines, and none builds to a FIFO.
  - `streams.rs::a_full_pipe_holds_the_command_back_and_loses_nothing` must change under a cap, and how is given.
  - The 16 MiB case is to be ignored by default.
  - `usage.rs::a_command_that_does_not_exist_is_a_usage_error` changes with C2.
  - `build.rs::an_output_path_that_is_a_link_is_replaced_and_its_target_is_left_alone` stays under C9.

## Decisions (accepted vs proposed)
All are proposed. "Kind" says what the answer does to the accepted text:
- **gap**: fills a case it does not decide;
- **decided**: the text already decides the case;
- **change**: changes accepted text.

"Before acceptance" says whether work may follow the answer while it is proposed, under the board's acceptance at `3aab317`.

| # | Question | Answer | Kind | Same as VTX-010 | Before acceptance |
| --- | --- | --- | --- | --- | --- |
| 1 | Other spellings and orders (decision 1) | C1: the forms' words in their order only | gap | yes | may be followed |
| 2 | `--help`, `-h`, `--version` (decision 1) | C2: `--help`/`-h` alone give the usage on standard output, status 0, or 2 if it cannot be written; `--version` stays a usage error until a versioning ADR | change | **no** | not implemented, no fixture |
| 3 | Operands beginning with `-` (decision 2) | C3: never a path; `-` is not standard input | change; the command already departs from the text | yes | no fixture |
| 4 | Usage error before rejection (gap 5) | C4: the command line first; no source read on a usage error; O7 said of the two forms | gap; with C3, reconciles O7 | yes | may be followed, except where it rests on C3 |
| 5, 6 | Other lines and their escapes (decision 3, gap 2) | C5: wording not normative; escaped as a diagnostic is | gap | yes | may be followed |
| 7 | Cap on diagnostics (decision 4) | C6: 100 headers and one line with the number left out; no specification text | gap inside O5; changes the command | **no** | waits for acceptance (the board governs) |
| 8 | Output path that names no file (decision 5) | C7: status 2 after the phases | decided (O7) | yes | may be followed |
| 9 | Output equal to the source (decision 6) | C8: refused, status 2 after the phases; device and inode after links | change (O1, O2, O6) | **no** | not implemented, no fixture |
| 10 | Output not a regular file (F2) | C9 (b′): refused when neither a regular file nor a link, or a link that leads to one of those (a directory included); a link to a regular file, to nothing or to a target that cannot be examined is replaced, unless C8 refuses it; status 2 after the phases; the race and the `/dev/stdout` gap stated | change (O1, O2, O6) | **no** | not implemented, no fixture |
| 11 | Temporary file name (decision 7) | C10: not normative; kept | gap | yes | may be followed |
| 12 | `sync_all` (decision 8) | C11: kept | decided (6.3 row 0) | yes | may be followed |
| 13 | Thread cannot start (decision 9) | C12: unspecified with memory, time and processes, but not status 0 or 1; status 3 kept | gap for threads; change for memory (Z4) | yes | no fixture |
| 14, 15 | Standard error unwritable (decision 10, gap 1) | C13: status unchanged | gap | yes | may be followed |
| 16 | Position of invalid UTF-8 (gap 3) | C14: first byte after the longest valid prefix | gap (wording) | yes (VTX-004's lexer) | may be followed |
| — | Umask (gap 4) | C15: decided by O3; no text | decided | yes | may be followed |
| — | Status 3 or C8/C9's status 2 first (guardian) | C16: 3, as today | decided by 6.1's order | yes | may be followed |
| — | File-size limit, SIGXFSZ (guardian, reviewer) | open; its own follow-up | open | — | — |

The four that differ from VTX-010, with the reason for each:
- **C2.** Developer experience; gcc and rustc both give status 0 on standard output.
- **C6.** About 1.1 GB of standard error from a hostile 16 MiB source (scaled), and the first error scrolls away.
- **C8.** A mistyped `-o` destroys a valid source; gcc and rustc both refuse it.
- **C9.** As root, `-o /dev/null` or `-o /dev/stderr` would replace a device or a link in `/dev`; neither GNU ld nor rust-lld replaces a FIFO, a device or a link to either with a regular file.

## Exact test commands and observed results
**The command.** `orchestration/capped cargo build --locked -p vertex-cli` in the worktree at `3d02aeb`, Rust 1.100.1, debug profile. It printed `Finished`. The code is unchanged since then: this task changes no code. The binary was copied to the scratch directory, and every run of it, and of gcc and rustc, went through `orchestration/capped`. The runs were made from shell scripts in `try-021/` of the session's scratch directory, which is not in the repository. The scripts do not call `capped` themselves: each was started as `orchestration/capped <script>`.

**First revision, unchanged here:**

| Script | What it runs | Observed |
| --- | --- | --- |
| `usage-cases.sh` | `--help`, `-h`, `--version`, `help`, `check` alone or with extra words, `build` without `-o`, `-o` first, `-oout`, `--output`, two `-o`, an extra operand, an unknown or empty command | all status 2, `vertex: <problem>` and the two usage lines, nothing on standard output |
| `dash-cases.sh` | `check -`, `--`, `-x.vtx`, `./-x.vtx`; `-o -`, `-o -out`, `-o ./-out`; `check /dev/stdin`; `-o /dev/stdout` | the `-` operands give 2 with the `./` advice; `./` forms give 0; `/dev/stdin` reads standard input; `-o /dev/stdout` gives 2, `Permission denied` |
| `io-cases.sh` | missing, directory, unreadable source; `-o nodir/out`; `-o ''`, `.`, `sub/..`, `sub/.`, `out/`, a directory; `build bad.vtx -o ''` | all 2 with one escaped line; `sub/.` says `Device or resource busy`, `out/` says `Not a directory`; a rejected source gives 1 |
| `f2-cases.sh` | `-o` a FIFO, a symbolic link, the source itself, `/dev/null`, a directory | FIFO, link and source replaced with status 0; `/dev/null` and a directory give 2 |
| `order.sh` | `build bad.vtx -o -out`, `build bad.vtx`, `build missing.vtx`; five files of invalid UTF-8; `umask 0177` and `0022` | 2, 2, 2 against `check bad.vtx`'s 1; positions 2:5, 2:4, 1:4, 1:4, 1:1, each the lead byte; modes 0600 (cannot run, 126) and 0755 |
| `many.sh` | `check` of 1,048,576 bytes of `@` under GNU `time` | status 1, 1,048,576 lines, 69,143,488 bytes, 1.11 s, 117,844 KiB |
| `stderr.sh` | `check bad.vtx` with standard error closed, and as a pipe whose reader has gone | 1 and 1 |
| `nproc.sh` | `check ok.vtx` under `ulimit -p 1` | 3, `vertex: internal error: cannot start the compiler's thread: …` |
| `trace-vertex.sh` | `strace` of `build ok.vtx -o out` | open source; open `./.vertex-<pid>-<hex>.tmp` with `O_CREAT\|O_EXCL`, 0777; `fsync`; `rename` |

The gcc and rustc cases of the first revision are in the record under each answer. They are `cc-help.sh`, `cc-dash.sh`, `cc-out.sh`, `cc-fifo.sh`, `cc-link.sh`, `cc-who.sh`, `same.sh`, `many2.sh`, `stderr.sh`, `stderr2.sh`, `nproc.sh`, `nproc2.sh` and `sync.sh`.

**Rerun or added in the second revision, to check the findings before changing anything:**

| Script | What it runs | Observed |
| --- | --- | --- |
| `r1.sh` | links `lf` to a FIFO, `ln` to `/dev/null`, `lr` to a regular file and `ld` to nothing, each as `-o` to vertex, gcc (traced) and rustc (traced) | vertex: all four links replaced by regular files, the targets kept, nothing made at `ld`'s target; gcc: see the next table; rustc: see the next table |
| `r1b.sh` | a link `so` to `/proc/self/fd/1`, with standard output redirected to a regular file, as `-o` to the three; then `--help >/dev/full` and `--help \| head -1` (with `pipefail`) for gcc, rustc, `ls` and `cat` | see the next table |
| `fsz.sh`, `fsz2.sh` | `build ok.vtx -o keep.out` under `ulimit -f 1`, with SIGXFSZ at its default and ignored, in bash and in dash | under dash, default: 153, "File size limit exceeded", a 512-byte `.vertex-*.tmp` left, `keep.out` unchanged; ignored: 2, `cannot write the output: File too large (os error 27)`, nothing left; under bash (1,024-byte blocks) the 739-byte output fits and the build succeeds |
| `nofile.sh` | `build` under `ulimit -n 3` to `6` | 3: the dynamic loader fails before the command starts (127, `libgcc_s.so.1 … Error 24`); 4 to 6: status 0 |
| (inline) | `check` of 200 `let`s, each with an unknown name of 1,000 bytes | status 1, 200 lines, 210,784 bytes |
| (inline) | `grep` of `tools/cli/tests/` | no test counts 16,777,216 lines (`limit.rs` asserts one line); no test builds to a FIFO; `streams.rs::a_full_pipe_holds_the_command_back_and_loses_nothing` asserts 50,000 lines; `usage.rs::a_command_that_does_not_exist_is_a_usage_error` lists `--help`, `-h`, `--version`; `build.rs::an_output_path_that_is_a_link_is_replaced_and_its_target_is_left_alone` asserts a link to a regular file is replaced |

The gcc and rustc results from `r1.sh` and `r1b.sh`:

| Case | gcc (GNU ld) | rustc (rust-lld) |
| --- | --- | --- |
| How it looks at the output | `newfstatat`, following the link | `statx`, following the link |
| `ln` (a link to `/dev/null`) | writes through it, status 0, the link kept | writes through it, status 0, the link kept |
| `lf` (a link to a FIFO) | writes through it and fails with "Illegal seek", status 1; on that failure path `lstat` and `unlink("gcc/lf")`, so the link is gone and the FIFO kept | writes through it (the reader got 4,486,448 bytes), then rustc blocks reading the FIFO until `timeout` (124); the link kept |
| `lr` (a link to a regular file) | the link replaced by a regular file, the target kept | the link replaced by a regular file, the target kept |
| `ld` (a dangling link) | writes through it, creating its target `nothing`; the link kept | the link replaced by a regular file |
| `so` (a link to standard output, redirected to a regular file) | the second revision said ld wrote into collect2's pipe; that was an inference and wrong. See `r2.sh` below: ld wrote through the link into the empty file itself (15,768 bytes), with no pipe, and kept the link | lld wrote into rustc's pipe, and rustc printed the executable as a "linker stdout" warning; the link kept |

For comparison, `vertex` replaces `so` with a regular file. `stat -L so` from a process whose standard output is a regular file sees "regular empty file".

Help into `/dev/full`: gcc exits 0; rustc exits 1; the system's `ls` and `cat`, uutils coreutils 0.10.0, exit 1 with "No space left on device (os error 28)". With `| head -1`, all four exit 0 even under `pipefail`.

`/dev/stdout`, `/dev/stderr` and `/dev/stdin` are links to `/proc/self/fd/1`, `2` and `0` here (`readlink`).

**Rerun or added in the third revision:**

| Script | What it runs | Observed |
| --- | --- | --- |
| `r2.sh` (with `r2-tool.sh`) | for ld on its own (a two-instruction `_start` object), gcc, rustc and vertex, traced with `strace -f`: `-o out` where `out` is a link to an empty file, a link to a 5-byte file, an empty regular file, a link to `/proc/self/fd/1` with `>file` (empty) and with `>>file` (9 bytes), a link to a directory, a link to itself, and a link through a directory with mode 000 | see the next table |
| `r2-mem.sh` | `check` of 4 MiB of `@` under `ulimit -v` 20,000, 60,000 and 150,000 KiB | 3 (`cannot start the compiler's thread`), 134 and 134 (`memory allocation of … bytes failed`, abort) |
| (inline) | `ls --version`, `cat --version` | `ls (uutils coreutils) 0.10.0`, `cat (uutils coreutils) 0.10.0` |

From `r2.sh`. "Replaced" means the name became a regular file with a new inode. ld on its own and gcc behaved the same in every case.

| `out` is | ld, alone and through gcc | rustc (rust-lld) | vertex today |
| --- | --- | --- | --- |
| a link to an empty file | `newfstatat`: regular, size 0; no unlink; writes through, status 0; the link kept, the target now holds the executable (4,616 bytes alone, 15,768 through gcc) | `statx`, then lld unlinks `out`, writes `out.tmp<hex>` and renames it; replaced, the target kept empty | replaced, the target kept |
| a link to a 5-byte file | size 5; `unlink("out")`; replaced, the target kept | replaced the same way, the target kept | replaced, the target kept |
| an empty regular file | written in place (same inode) | replaced | replaced |
| a link to standard output, `>file` empty | size 0; no `pipe` or `pipe2` call in the trace; writes into the file itself, the link kept | lld writes into rustc's pipe ("linker stdout" warning); the link kept, the file empty | replaced, the file empty |
| a link to standard output, `>>file`, 9 bytes | size 9; `unlink("out")`; replaced, the file keeps its 9 bytes | as above; the link kept | replaced |
| a link to a directory | size 40; `unlink("out")`; replaced, status 0, the directory kept | rustc refuses before linking, status 1, "conflicts with the existing directory"; the link kept | replaced, status 0 |
| a link to itself | `ELOOP`; "cannot open output file out", status 1; the link kept | `ELOOP` on `statx`; temporary file renamed over it; replaced, status 0 | replaced, status 0 |
| a link through a mode-000 directory | `EACCES`; "cannot open output file out", status 1; the link kept | `EACCES` on `statx`; replaced, status 0; the file behind it unchanged | replaced, status 0; the file behind it unchanged |

**The specification text, applied in scratch only (third revision).**
- `try-021/apply3.py` checks that each of the 20 quoted new texts appears verbatim in the record (20 of 20) and that each of the 9 quoted old texts occurs once in the specification.
- It applies the texts as a sequence of acceptance commits, by the rules of the record's "Applying the texts":
  - every one of the 512 subsets of the nine units with text (C1, C2, C3 with C4, C5, C8, C9, C12, C13, C14), in the order of the answers' numbers and in reverse, 1,024 runs;
  - then 5,000 random orders of random subsets (seed 20261209).
- At each step it checks that the old text or anchor occurs exactly once in the whole specification. At the end it checks the 14 kinds, as `kinds_match_the_table_in_the_specification_file` reads them, and that both orders give the same specification.
- **With the second revision's rules:** 320 of 1,024 runs failed. 192 failed on row 2's short old words, which occur twice once C5 is applied. 128 left C4 in its wording without C2. 272 subsets ended differently in the two orders. These are the guardian's counts.
- **With this revision's rules:** 0 of 1,024 runs failed, and 0 of the 5,000 random orders. The kinds were unchanged in all 1,024 runs, and 0 subsets ended differently in the two orders.
- The diff of the full application is `try-021/spec-applied-r3.diff`.

**The specification text, applied in scratch only (second revision).**
- `try-021/apply2.py` takes the 20 quoted new texts, checks that each appears verbatim in the record (20 of 20), and applies them to copies of the specification by the record's placement instructions, in five combinations:
  - every answer;
  - every answer but C2, with C4's other wording;
  - C8 alone;
  - C9 alone;
  - C3 with C4 alone.
- In each combination every old text and anchor occurs exactly once, and the kinds read the way `kinds_match_the_table_in_the_specification_file` reads them are the same 14 as before.
- The diff of the full application is `try-021/spec-applied-r2.diff`. The repository's specification is unchanged.
- Those five combinations missed two faults that appear only in other orders; see the third revision's check above.

**Faults of my own harness, corrected:**
- The first loop over the usage cases (first revision) ran under zsh, which does not split an unquoted variable into words; it was rerun under `/bin/sh`.
- In this revision:
  - one zsh command stopped at a glob that matched nothing (`rm -f .vertex-*`) before writing its script, and was redone with `find -delete`;
  - the first `ulimit -f 1` run was under bash, whose unit is 1,024 bytes, and was redone under dash;
  - the first `ulimit -n` run opened its own redirection under the limit, and was redone with the redirection made first.

`orchestration/checks.sh` at the head: the six lines are in the final report and on the pull request.

## Skipped tests and why
- **Nothing was run as root.** The damage C9 prevents, `/dev/null` or a link in `/dev` replaced by a regular file, is argued from the trace, from `/dev` being a `devtmpfs` owned by root with mode 755, and from what the links there name. It was not seen.
- **The sticky-directory `EPERM`** in C9's race argument needs a second user and was not reproduced. The reviewer did not reproduce it either.
- **GNU ld run directly** was tried in the third revision (`r2.sh`), and it behaves as through gcc.
- **The cost of the `fsync` (C11) was not measured on a disk.** `/tmp` here is a `tmpfs`.
- **Go, Zig, Clang and javac are not installed** (the javac shim has no version set). The record's statements about them are from memory and marked so: Clang's error limit of 20, javac's 100, Go's 10, the POSIX guidelines, LLVM's `FileOutputBuffer`, and the kernel's sticky-directory rule.
- **The 16 MiB standard-error volume** under C6 is scaled from 1 MiB, not measured.
- **GNU coreutils' `ls` and `cat`** are not installed. The record's statement that they also fail on `/dev/full` is from memory and marked so.
- **Whether a signal's disposition can be set without `unsafe`,** which decides the cost of one answer to the open question on SIGXFSZ, was not checked.
- **No mutation run and no second computation.** The change has no code. The scratch application of the specification text is the mechanical check of what the record proposes: 1,024 ordered runs and 5,000 random orders.

## Correctness/security review notes
- **C9 (b′)** refuses a device, a FIFO, a socket, a directory, or a link to one, judged just before the rename, links followed. Both compilers judge by what the output names, links followed, though by different rules. It never writes through a link, which GNU ld does for a link to an empty file, a device or nothing. It does not refuse a link whose target is a regular file at that moment, so as root `-o /dev/stdout` with standard output redirected to a file still replaces the link. The record says so and does not claim more.
- **C8 and C9's check cannot be made atomic** with the standard library and without `unsafe`. The record argues why the window gives a process that can write the destination directory nothing it lacked, and proposes text saying the check is not a security boundary.
- **The SIGXFSZ case** leaves a temporary file with part of an executable in the destination directory today. That is allowed by O2, and is now an open question with its own follow-up.
- **C6** bounds lines, not bytes, and not memory.
- **C5** keeps untrusted text out of every line, as the command already does.

## Known limitations and outstanding questions
For the coordinator:
1. **C6 before acceptance.** Settled: the board at `3aab317` governs, and C6 waits for acceptance. The record says so.
2. **Numbers for the follow-ups.** "Command behaviour of ADR-0010", the task for the case that C3 and C4 are rejected, and "A limit on file size" need numbers if the coordinator adds them.

For the specification guardian:
1. Whether the status lines and the "Kind" column classify each answer as you would. In particular, C4 is classed as filling a gap, though its scope sentence is what reconciles today's command with O7.
2. C12 is now classed as changing accepted text (Z4), as you said. Whether its status line, which notes that nothing is to be implemented and that no fixture can produce the case, is enough.
3. Whether C16 needs text, or whether 6.1's order of steps decides it once C8 and C9 say "just before the rename".
4. C15's base mode (0777 less the umask) is still not stated. No text is proposed.

For the reviewer:
1. **C9.** Is the treatment of a link whose target cannot be examined (replaced, as today and as lld) right, against refusing it as ld effectively does?
2. **C2.** Status 2 for a usage that cannot be written follows rustc and the system's `ls` and `cat`, against gcc.
3. **C6's follow-up.** Is the proposed rewrite of the full-pipe test sound? It uses 200 unknown names of 1,000 bytes, so 100 headers of about 1,054 bytes, about 105 KB, more than a 64 KiB pipe.
4. **S1's evidence.** Rerun with ld on its own and through gcc, it agrees with your second review in every case you named.

## Review findings and resolution
On pull request #41. The full disposition of each point is in the record under "Review".

**At `d7ed120`. The guardian:** no objection to merging as Proposed; first-row acceptance for C2, C3, C8, C9 and C12. Every point is fixed as asked:
- C2's acceptance after C4 rewords C4;
- row 2's old words are quoted long enough to be unique;
- "the checks above" replaces "C8 and C9";
- C9 gives way to C8;
- C9 covers a link to a directory, and a link whose target cannot be examined;
- C12 is relabelled;
- C6 waits for acceptance.

**At `d7ed120`. The reviewer:** approved with suggestions.
- S1 is fixed as asked after a rerun. The second revision's "collect2's pipe" was my error: an inference, not a trace.
- S2 and S3 are fixed as asked.
- No finding of the second reviews was found wrong.

**At `9e47f0e`.**

**The guardian** (no objection to merging as Proposed once point 3 is fixed):
- Points 1 to 6 are fixed as asked.
- Point 3, on C6 only: the record follows the board, which is stricter than the guardian, and says so.
- Every per-answer correction is fixed as asked.
- In C12, "a limit on open files" is dropped as an example of status 2, because a small one stops the dynamic loader before the command starts.

**The reviewer** (changes requested):
- R1 was fixed as asked. The second revision also "corrected" R1's evidence about a link to standard output: through gcc, ld wrote into collect2's pipe and kept the link. That correction was wrong. There is no pipe; ld writes through when the file is empty and replaces the link when it is not (S1). R1's statement holds for a non-empty file.
- Also found and recorded: ld unlinks a link to a FIFO after its write fails, and writes through a dangling link, creating its target.
- R2 to R7 are fixed as asked.

No finding of the first reviews was wrong. R1's statement about GNU ld was imprecise, as its author's second review says: it holds only when standard output is a non-empty file. My correction of it in the second revision was wrong.

## Next ready tasks and blockers
As the coordinator put them on the board after the merge:
- **VTX-023:** the answers that are what the command already does (C1, C3 with C4, C5, C7, C10, C11, C12, C13, C14, C15, C16) are put forward for acceptance, with their specification text. Its prerequisites are done.
- **VTX-024:** C2, C6, C8 and C9, each accepted first, in a pull request of its own, and only then implemented. Depends on VTX-023.
- **VTX-025:** the open question of the file-size limit, in a record of its own. Depends on VTX-024, since both change section 6 of the specification and `tools/cli/`.
- **VTX-011** (conformance) depends on VTX-023 and VTX-024.
- **If C3 and C4 are not accepted:** an operand that begins with `-` has to become a path in the command. No task yet.

Added after the merge: at `0560e71`, before the merge, the reviewer approved with three P4 suggestions, N1 to N3, and the guardian had no objection. The suggestions are deferred to the acceptance of the answers they concern: N3 in VTX-023, N1 and N2 in VTX-024.

## Owner approval if applicable
None is required before acceptance. GOVERNANCE.md asks for a report to the owner of each first-row acceptance, which includes C2, C3, C8, C9 and C12; the owner may overrule it. `--version` waits for the versioning ADR that ROADMAP.md requires.
