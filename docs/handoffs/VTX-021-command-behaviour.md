# Engineering handoff — VTX-021, command behaviour the specification does not decide: decision record

Task ID: VTX-021
Primary: Claude (implementer agent)
Reviewer: a Claude specification guardian agent and a Claude reviewer agent, not yet assigned. Both reviews are same-vendor agent reviews, not independent ones.
Branch: `docs/adr-0010-command-behaviour`
Base SHA: `cc83e29` (`main`). The first commit on the branch is the coordinator's claim, `3d02aeb`.
Head SHA: the commit that adds this file. The coordinator records it in the board's `head_sha` of VTX-021.
Status: ready for review. ADR-0010 is `Proposed`.

## Scope and acceptance criteria
From the board: "ADR-0010 proposes an answer to each of the ten decisions and five gaps of the specification that the handoff of VTX-010 lists, and to the question of an existing output that is not a regular file (finding F2 of the review of pull request #39), saying for each what a user sees. … Specification text is added only for answers that are accepted, in the same change as the acceptance. No behaviour of the command changes in this task: an answer that differs from what VTX-010 implemented names the task that changes the command."

This change writes the record and this handoff, and nothing else:
- no code;
- no specification text, although `docs/specification/language-v0.1.md` is in the task's paths, because no answer is accepted yet;
- no board change;
- no other decision file.

For every answer that has specification text, the record quotes the section, the old words and the new words, so that the acceptance commit can apply them mechanically.

## Specification and ADR references
- `docs/specification/language-v0.1.md`, sections 2.1, 5.2, 6.1, 6.2 ("Escapes in a diagnostic" and the table of kinds) and 6.3.
- ADR-0005 T1, the rule for a trap's standard error, which C13 follows.
- ADR-0006 O1 to O8 and its amendment on escapes.
- ADR-0009 Z4.
- `docs/handoffs/VTX-010-cli.md`:
  - "Decisions (accepted vs proposed)", decisions 1 to 10;
  - "Gaps in the specification", gaps 1 to 5;
  - "Review findings and resolution", F2 and the rulings.
- The board's record of VTX-010's review, which has the reviewer's remark on `--help`.
- `PILLARS.md`, the ordered priorities. `.claude/skills/vertex-rfc/SKILL.md`, the procedure.

## Implementation and files changed
- `docs/decisions/0010-command-behaviour.md`: new. It has fifteen answers, C1 to C15, to sixteen questions. Gaps 1 and 2 are decisions 10 and 3 again, and the umask (gap 4) is already decided. For each answer the record gives:
  - the question;
  - what a user sees today, with what was run;
  - the options, weighed against `PILLARS.md`;
  - the evidence;
  - the answer, and whether it is what VTX-010 implemented;
  - what would change it;
  - the exact specification text.

  It also has the follow-up task, the earlier records each answer would amend, and the validation.
- `docs/handoffs/VTX-021-command-behaviour.md`: this file.

## Decisions (accepted vs proposed)
All are proposed. None is accepted until the guardian has reported, the reviewer has approved and the coordinator has accepted.

| # | Question | Answer | Same as VTX-010 |
| --- | --- | --- | --- |
| 1 | Other spellings and orders of the command line (decision 1) | C1: exactly the two forms; stated in 6.1 | yes |
| 2 | `--help`, `-h`, `--version` (decision 1; the reviewer's remark) | C2: `--help` and `-h` alone give the usage on standard output and status 0; `--version` stays a usage error until the owner decides how releases are numbered | **no**, for `--help` and `-h` |
| 3 | Operands beginning with `-` (decision 2) | C3: never a path, `-` is not standard input; stated in 6.1 | yes |
| 4 | Usage error or rejection first (gap 5) | C4: the command line first, no source read; O7 is scoped to the two forms | yes |
| 5 | The form of the other lines (decision 3) | C5: not normative | yes |
| 6 | Escapes in the other lines (gap 2) | C5: escaped as a diagnostic is; stated in 6.2 | yes |
| 7 | A cap on diagnostics (decision 4) | C6: 100 headers and one line with the number left out, in the command; no specification text (O5 allows it) | **no** |
| 8 | An output path that names no file (decision 5) | C7: status 2 after the phases; O7 already decides it | yes |
| 9 | Output path equal to the source (decision 6) | C8: refused, status 2 after the phases, compared by device and inode after symbolic links | **no** |
| 10 | An existing output that is not a regular file (F2) | C9: refused unless it is a regular file or a symbolic link; status 2 after the phases; the race is stated | **no** |
| 11 | The temporary file's name (decision 7) | C10: not normative; kept | yes |
| 12 | `sync_all` before the rename (decision 8) | C11: kept; 6.3's "the output was written" needs it | yes |
| 13 | A thread that cannot start (decision 9) | C12: unspecified, as running out of memory is; status 3 kept | yes |
| 14 | Standard error cannot be written (decision 10) | C13: the status is unchanged; stated in 6.3 | yes |
| 15 | The same (gap 1) | C13 | yes |
| 16 | Position of invalid UTF-8 (gap 3) | C14: the first byte after the longest valid prefix; worded exactly in 6.2 | yes (VTX-004's lexer) |
| — | The umask (gap 4) | C15: decided by O3; no text | yes |

The four that differ from VTX-010, with the reason for each:
- **C2.** Developer experience is the only priority that tells the options apart, and gcc and rustc both give status 0 on standard output. `--version` is left out because a version number is a release decision.
- **C6.** A 16 MiB hostile source gives about 1.1 GB of standard error (scaled from 69,143,488 bytes measured for 1 MiB), and the first error, the one O5 requires, scrolls away under the rest.
- **C8.** A mistyped `-o` destroys a valid source. gcc and rustc both refuse it.
- **C9.** As root, `-o /dev/null` would replace the machine's `/dev/null` with a regular file. GNU ld and rust-lld never replace a FIFO or a device.

All four go to one follow-up task for the coordinator to add, "Command behaviour of ADR-0010", with paths `tools/cli/`. The record gives its acceptance.

## Exact test commands and observed results
**The command.** `orchestration/capped cargo build --locked -p vertex-cli` in the worktree at `3d02aeb`, Rust 1.100.1, debug profile. It printed `Finished`. The binary was copied to the scratch directory, and every run of it went through `orchestration/capped`, from shell scripts in `try-021/` of the session's scratch directory, which is not in the repository.

| Script | What it runs | Observed |
| --- | --- | --- |
| `usage-cases.sh` | `--help`, `-h`, `--version`, `help`, `check` alone or with extra words, `build` without `-o`, `-o` first, `-oout`, `--output`, two `-o`, an extra operand, an unknown or empty command | all status 2, `vertex: <problem>` and the two usage lines, nothing on standard output |
| `dash-cases.sh` | `check -`, `--`, `-x.vtx`, `./-x.vtx`; `-o -`, `-o -out`, `-o ./-out`; `check /dev/stdin`; `-o /dev/stdout` | the `-` operands give 2 with the `./` advice; `./` forms give 0; `/dev/stdin` reads standard input; `-o /dev/stdout` gives 2, `Permission denied` |
| `io-cases.sh` | missing, directory, unreadable source; `-o nodir/out`; `-o ''`, `.`, `sub/..`, `sub/.`, `out/`, a directory; `build bad.vtx -o ''` | all 2 with one escaped line; `sub/.` says `Device or resource busy`, `out/` says `Not a directory`; a rejected source gives 1 |
| `f2-cases.sh` | `-o` a FIFO, a symbolic link, the source itself, `/dev/null`, a directory | FIFO, link and source replaced by the executable with status 0 (the FIFO's executable exits 120; the link's target kept); `/dev/null` and a directory give 2 |
| `order.sh` | `build bad.vtx -o -out`, `build bad.vtx`, `build missing.vtx`; five files of invalid UTF-8; `umask 0177` and `0022` | 2, 2, 2 against `check bad.vtx`'s 1; positions 2:5, 2:4, 1:4, 1:4, 1:1, each the lead byte; modes 0600 (cannot run, 126) and 0755 |
| `many.sh` | `check` of 1,048,576 bytes of `@` under GNU `time` | status 1, 1,048,576 lines, 69,143,488 bytes, 1.11 s, 117,844 KiB |
| `stderr.sh` | `check bad.vtx` with standard error closed, and as a pipe whose reader has gone | 1 and 1 |
| `nproc.sh` | `check ok.vtx` under `ulimit -p 1` | 3, `vertex: internal error: cannot start the compiler's thread: Resource temporarily unavailable (os error 11)` |
| `trace-vertex.sh` | `strace` of `build ok.vtx -o out` | open source; open `./.vertex-<pid>-<hex>.tmp` with `O_CREAT\|O_EXCL`, 0777; `fsync`; `rename` |

The same cases on gcc 15.2.0 (GNU ld 2.46) and rustc 1.100.1, also through `orchestration/capped`. The scripts are `cc-help.sh`, `cc-dash.sh`, `cc-out.sh`, `cc-fifo.sh`, `cc-link.sh`, `cc-who.sh`, `same.sh`, `many2.sh`, `stderr.sh`, `stderr2.sh`, `nproc.sh`, `nproc2.sh` and `sync.sh`. The results are in the record under each answer. In short:
- **Help and version:** `--help` and `--version` give 0 on standard output in both.
- **Same file:** both refuse an output that is the input, including through `./` and symbolic links, and allow a hard link.
- **Writing the output:**
  - GNU ld unlinks a regular file or a link and writes in place;
  - for a FIFO, GNU ld writes into it and fails with "Illegal seek";
  - rust-lld uses a temporary file and `rename` for a regular output, and writes into a FIFO directly, after which rustc blocked reading the FIFO until `timeout` ended it at 20 s.
- **Flushing:** neither makes any sync call.
- **Number of errors:** both report all 5,000 errors of 5,000 unknown names.
- **Standard error:** with it closed, both exit 1. With a pipe whose reader has gone, gcc exits 2 and rustc is killed by SIGPIPE (141).
- **Process limit:** under `ulimit -p 1`, gcc exits 1 and rustc panics with 101.

**A fault in my own harness, corrected.** The first loop over the usage cases ran under zsh, which does not split an unquoted variable into words. Each command line therefore reached `vertex` as one argument, and every case showed `unknown command`. The cases were rerun under `/bin/sh` (dash), and the table above is from that run.

**The specification text, applied in scratch only.** `try-021/apply.py` applies every text quoted in the record to a copy of the specification, by the record's placement instructions. It asserts that each old text occurs exactly once, that each of the 18 new texts appears verbatim in the record, and that the kinds read from section 6.2 the way `kinds_match_the_table_in_the_specification_file` reads them are the same 14 before and after. Result: 18 of 18 found, and the 14 kinds equal. The diff is `try-021/spec-applied.diff`. The repository's specification is unchanged.

`orchestration/checks.sh` at the head is given in the final report and on the pull request. It must show six `pass` lines and the revision.

## Skipped tests and why
- **Nothing was run as root.** The damage C9 prevents, `/dev/null` replaced by a regular file, is argued from the trace and from `/dev` being a `devtmpfs` owned by root with mode 755. It was not seen.
- **The cost of the `fsync` (C11) was not measured on a disk.** `/tmp` here is a `tmpfs`, and nothing was written outside the scratch directory.
- **Go, Zig, Clang and javac are not installed** (the javac shim has no version set). The record's statements about them are from memory and marked so: Clang's error limit of 20, javac's 100, Go's 10, the POSIX guidelines, the GNU Coding Standards, libiberty's `unlink_if_ordinary` and LLVM's `FileOutputBuffer`.
- **The 16 MiB standard-error volume** under C6 is scaled from 1 MiB, not measured.
- **No mutation run and no second computation.** The change has no code. The scratch application of the specification text is the mechanical check of what the record proposes.

## Correctness/security review notes
- **C8 and C9 add a check before the rename that cannot be made atomic** with the standard library and without `unsafe`. The record argues why the window gives a process that can write the destination directory nothing it lacked. It proposes text that says the check guards against mistakes and is not a security boundary.
- **C6** bounds standard error, not memory. Memory at the limit stays at what VTX-010 measured, 1.85 GB for `check` of 16 MiB of `@`.
- **C5** keeps untrusted text out of every line, as the command already does.

## Known limitations and outstanding questions
For the specification guardian:
1. **Which row each answer falls under.** I read C1 to C5, C8, C9, C12, C13 and C14 as changes a user of the compiler can observe, so the first row of the skill's table, and C6, C7, C10, C11 and C15 as the second.
2. **The command line becomes closed** (C1, C4). Every future option, `--emit-ir` from `docs/architecture/compiler.md` included, then becomes a change of the specification. Is that wanted in exchange for testable refusals?
3. **C15.** "Created executable" does not say which execute bits are requested; VTX-010, GNU ld and rust-lld all request 0777. I propose no text. Say if you think the base mode needs stating.
4. **C12** makes a case explicitly unspecified rather than giving it status 3. Is "unspecified" acceptable in a section that otherwise closes the statuses?

For the reviewer:
1. **C2.** Is leaving `--version` a usage error, because a version number is the owner's release decision, the right split, or over-cautious?
2. **C6.** The cap of 100 is a judgment. Two of the five compilers named were run, and neither caps.
3. **C8.** It refuses a hard link to the source, which gcc and rustc allow and which loses nothing. I chose the rule `test -ef` states over matching them.
4. **C9.**
   - It keeps replacing a symbolic link (the link, not its target), as every compiler observed does.
   - It places the check just before the rename to keep the window short.
   - Is the stated race argument complete for sticky directories?
5. **C13** covers standard output too, for C2's help. GNU coreutils' convention, from memory, is a non-zero status when standard output cannot be written.
6. **The handoff of VTX-010 lists `x/.` and `out/`** among output paths reported as naming no file. Observed, they give the operating system's reason (`Device or resource busy`, `Not a directory`), with the same status and at the same time. That is recorded under C7 and is not a defect.

## Review findings and resolution
None yet.

## Next ready tasks and blockers
- **The follow-up task** proposed in the record, "Command behaviour of ADR-0010", for C2, C6, C8 and C9. It is for the coordinator to add, after this task or once the answers are accepted. Its implementation may follow the answers while they are only proposed, if its handoff says so.
- **VTX-011** depends on this task. It may follow the proposed answers if its handoff says so, as the board's acceptance for this task allows.

## Owner approval if applicable
None is required before acceptance. GOVERNANCE.md asks for a report to the owner of each accepted answer, and the owner may overrule it. C2 leaves `--version` for the owner's decision on how releases are numbered.
