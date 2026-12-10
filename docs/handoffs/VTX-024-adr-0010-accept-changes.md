# Engineering handoff — VTX-024, ADR-0010: the four answers that change the command (first step)

Task ID: VTX-024
Primary: Claude (implementer agent)
Reviewer: a Claude specification guardian agent and a Claude reviewer agent, on the pull request of this step, which is not yet opened. Both are same-vendor agent reviews, not independent ones.
Branch: `docs/adr-0010-accept-changes`
Base SHA: `02f2741` (`main`). Commits on the branch:
- `6c087be`: the coordinator's claim;
- `c0faa7d`: the record and the specification;
- the commit that adds this handoff.

Head SHA: the commit that adds this handoff. The board's `head_sha` of VTX-024 records it.
Status: first step ready for review. Every one of the four answers still says `Proposed`. No code changed, and the second step has not begun.

## Scope and acceptance criteria
The board's acceptance has two steps, as separate pull requests. This is the first:
- C2, C6, C8 and C9 put forward for acceptance, each by the row of `.claude/skills/vertex-rfc/SKILL.md` it falls under: C2, C8 and C9 by the first, C6 by the second;
- the reviewer's N1 and N2 on pull request #41 made in C9's text;
- the record's "Supersedes" line corrected as G1 on pull request #45 asks;
- the specification gains the quoted text of each accepted answer in the same change;
- the pull request touches the record and the specification only, and it merges before any code for the answers is written.

This change prepares the acceptance and stops short of it. The specification gains the texts of C2, C8 and C9. The record's status lines are arranged so that accepting changes one word on named lines (see "What the coordinator changes to accept"). Nothing in `tools/cli/`, the board or the README changed.

## Specification and ADR references
- ADR-0010, in particular "Applying the texts", the "Specification text" of C2, C4, C8 and C9, "Amendments", "Follow-up" and "Review".
- `docs/specification/language-v0.1.md`, sections 6.1, 6.2 (C5's paragraph) and 6.3.
- Pull request #41, the reviewer's third review (N1, N2); pull request #45, the reviewer's G1 and its suggestion on where the standard-output sentence belongs.
- `docs/handoffs/VTX-023-adr-0010-accept-as-is.md`, the model for this step.

## Implementation and files changed
### The specification, section by section
- **6.1, a new bullet after C1's and before C3's** (C2): `vertex --help` and `vertex -h`, each as the only argument, write a usage that shows the two forms to standard output, status 0, or 2 if it cannot be written.
- **6.1, C4's bullet** (rule 3): "Every command line of neither form" becomes "Every command line that is neither of the two forms nor `vertex --help` or `vertex -h`".
- **6.1, the O1 bullet** (shared by C8 and C9): "An existing file is replaced" gains ", except where this section says otherwise below".
- **6.1, two new bullets after the umask bullet:** C8, `build` does not replace the source (same device and inode after links are followed), status 2 after the phases; C9, `build` does not replace an existing output that is neither a regular file nor a symbolic link, or a link that leads to one, status 2 after the phases. C9's last sentence reads "for example because" (N1).
- **6.1, the O2 bullet** (shared): "no operation on the output path other than looking at what it names and that rename".
- **6.1, the paragraph on the guarantee** (shared): a new line, that looking and renaming are two steps and the checks guard against a mistake, not against a process that can write the directory.
- **6.3, row 0** (C2): "; or the command line was `vertex --help` or `vertex -h` and the usage was written".
- **6.3, row 2** (C2, then shared): "the usage of `--help` or `-h` when it cannot be written" and "or that section 6.1 does not let it replace".

The header is unchanged (rule 4: VTX-023 changed it). `git diff 02f2741 c0faa7d -- docs/specification/language-v0.1.md` is 9 lines added and 5 removed, each a whole line.

### The record
- **Header.** C2, C6, C8 and C9 have a line each, "- C2: Proposed." and so on. The date, the authors, a line for the reports on this pull request and a line for its evidence.
- **"Supersedes" (G1).** "C2, C8 and C9, which VTX-024 puts forward, amend ADR-0006: C2 amends O6, and C8 and C9 each amend O1, O2 and O6. Until C8 or C9 is accepted, O1 and O2 stand as written; until C2, C8 or C9 is accepted, O6 stands as the twelve accepted answers amend it." It is true before and after the acceptance, and if any one of them is refused.
- **The table of questions.** C2's "Kind" cell names what C2 changes: rows 0 and 2 of 6.3 and C4's bullet. The note on differences from VTX-010 names this step.
- **"Applying the texts."** VTX-024's check, below, and the one quotation that changed.
- **Status lines of C2, C6, C8 and C9.** Each begins `**Status:** Proposed.` and then says, in words true before and after acceptance: its row; that VTX-024 puts it forward and what its change adds; what accepted text it changes; what the command as VTX-010 merged it does instead; that VTX-024's second pull request implements it once accepted. C2's now names C4's bullet among the accepted text it changes.
- **C4.** One clause: the change of VTX-024 that puts C2 forward replaces the wording without C2.
- **N1.** C9's quotation, C8's option (b), C9's option (b′) and C9's list of what a user would see say "for example". (b′) names `ENOTDIR` (`out -> ok.vtx/x`) beside `ELOOP` and `EACCES`. A paragraph under C9's text says why.
- **N2.** The third reason of (b′) begins "Under ordinary permission checks". It says what is left where something other than the file modes decides access: from memory and not checked, SELinux, AppArmor, NFS root squashing and FUSE, where a link in `/dev` whose target root may not examine is replaced, the same kind of residual as `/dev/stdout`.
- **"Follow-up."** The first proposed task is this task's second step, the third is VTX-025, and the second is not needed. C2's tests gain the pipe whose reader has gone and `--help x`. C8's gain another spelling and `/dev/stdin`. C9's gain links to a socket and to `/dev/null`, and the link through a regular file.
- **"Amendments."** The second table's heading holds before and after acceptance. A paragraph says that C2 also changes C4's wording in the specification, and that C5's sentence does not change.
- **"Validation" and "Review"** have an entry for this step.

### What the coordinator changes to accept
In `docs/decisions/0010-command-behaviour.md` at `c0faa7d`, for each answer accepted, replace `Proposed.` by `Accepted on <date> in pull request #<n>.` on its two lines:

| Answer | Header line | Status line |
| --- | --- | --- |
| C2 | 5 | 207 |
| C6 | 6 | 411 |
| C8 | 7 | 476 |
| C9 | 8 | 534 |

`grep -n -E '^  - C[2689]: Proposed\.$|^\*\*Status:\*\* Proposed\.' docs/decisions/0010-command-behaviour.md` finds exactly those eight lines: the twelve answers of VTX-023 already say Accepted. The other lines to change:
- line 10, the date ("C2, C6, C8 and C9 put forward the same day by VTX-024");
- line 17, "On the pull request of VTX-024, …: no reports yet.";
- line 29, "The acceptance of C2, C6, C8 and C9, put forward by VTX-024: no pull request yet.".

`grep -n -E '^Date: |no reports yet\.$|no pull request yet\.$'` finds those three.

### If an answer is refused
Each answer can be accepted or refused on its own. `apply.py` computes the specification with each one left out while the other three are applied (output below). What would have to be taken out:
- **C2 refused.** In the specification: C2's bullet; C4's bullet back to its wording without C2; row 0 back to its old words; row 2 without "the usage of `--help` or `-h` when it cannot be written," (and "input and," again). In the record: its two lines say why; the clause added to C4 ("and the change of VTX-024 that puts C2 forward replaces it by the first"); the first bullet of the VTX-024 Review entry. The status line of C2 says what its change no longer does. Nothing else in the record depends on C2's acceptance; "Supersedes" and "Amendments" are written conditionally.
- **C6 refused.** Nothing in the specification. In the record: its two lines. The second step leaves `streams.rs` alone.
- **C8 refused (C9 accepted).** In the specification: C8's bullet only. The four shared texts stay with C9 (rule 2). C9's "unless another bullet of this section refuses it" holds without C8, as the record says. In the record: its two lines.
- **C9 refused (C8 accepted).** In the specification: C9's bullet only. In the record: its two lines; N1's paragraph under C9's text then describes a text that is not in force, which is true of every proposed text.
- **C8 and C9 both refused.** Their two bullets, and the four shared texts reverted: O1, O2, the line on looking and renaming, and row 2 without "or that section 6.1 does not let it replace". The subsets check below covers this case.

## Decisions (accepted vs proposed)
Every one of the four answers is Proposed.

| Answer | Row | Text in this change | Changes accepted text |
| --- | --- | --- | --- |
| C2 | first | 6.1, 6.3 | yes: 6.3 rows 0 and 2 (O6), and C4's bullet |
| C6 | second | none | no |
| C8 | first | 6.1, 6.3 (with C9's shared texts) | yes: O1, O2, 6.3 row 2 (O6) |
| C9 | first | 6.1, 6.3 (with C8's shared texts) | yes: O1, O2, 6.3 row 2 (O6) |

**What changes for a user of this command, once each is accepted and implemented.**
- **C2.** `vertex --help` and `vertex -h` exit 0 and print the usage on standard output, where today they exit 2 with `vertex: unknown command` on standard error. If the usage cannot be written, 2. Every other spelling (`--help x`, `help`, `--version`, `check --help`) stays a usage error.
- **C6.** A failing phase with more than 100 errors prints 100 headers and one line with the number left out. The status and the first header do not change.
- **C8.** `vertex build a.vtx -o a.vtx`, in any spelling, through a hard or symbolic link either way, or with the source read through `/dev/stdin` from the output file, exits 2 and keeps the source. Today it exits 0 and the source becomes the executable.
- **C9.** `-o` naming a FIFO, a socket, a device, or a link to any of them or to a directory, exits 2 and leaves them as they were. Today the FIFO, socket or link is replaced by the executable. As root, `-o /dev/null` exits 2 instead of replacing the machine's `/dev/null` (argued, not run). A link to a regular file, a dangling link and a link that cannot be followed are replaced, as today.

**What changes for another compiler.**
- **C2:** it must treat exactly `--help` and `-h`, alone, as above. It may not make them usage errors, may not accept other spellings for help, and may not print a version.
- **C6:** nothing; the number is not normative.
- **C8:** it must refuse an output that is the source by device and inode after links are followed, with status 2, after the phases. So it may not refuse before them as a usage error, and a rejected source still gives 1. It may not compare paths as text alone.
- **C9:** it may not write into a FIFO, socket or device output, as GNU ld and LLVM's lld do, and may not replace it. It may not refuse a link to a regular file or a dangling link.

**Choices a reviewer should question.**
1. **The header gives each of the four its own line**, rather than one line for the group as VTX-023 had. The answers can be accepted separately, and then each changes only its own lines.
2. **The status lines keep "Before acceptance it is not implemented, and no conformance fixture relies on it".** VTX-023 dropped that sentence, but these four change the command, and the sentence stays true after acceptance.
3. **The header says the change "applies the specification text of each of C2, C8 and C9 that is accepted".** This holds at the merge whichever are refused. Before acceptance the texts are all in the specification while the status says `Proposed`, as in VTX-023.
4. **C2's Kind cell and status line name C4's bullet** among the accepted text C2 changes. C4 was accepted after the record was written.
5. **N2 keeps the reason, qualified,** rather than dropping it. The added residual (a link in `/dev` replaced by root where an LSM denies the search) is from memory, not checked.
6. **The Follow-up gained tests** from the cases run here: `--help x`, a reader gone, a socket, `/dev/null` through a link, `ENOTDIR`, `/dev/stdin`, another spelling.
7. **C5's sentence was not moved** into 6.1. See "Known limitations", item 3.

## Exact test commands and observed results
**Written before the implementation.** The specification was edited by hand from the record's quotations before `apply.py` existed. The script then reproduced it from `02f2741`, and from `7167ab9`, so the two are separate computations. The expected values in `cases.py`, "today" and "after", were typed before its first run:
- "today" comes from what the record says the command does;
- "after" comes from the new sentences.

I made two corrections to the harness before that run, and neither concerns the command: the C2 comparison had included the text of standard error, and my classifier calls `bad.vtx` "reg:source" because it begins `fn main`.

**The build.** `orchestration/capped cargo build --locked -p vertex-cli` in the worktree at `6c087be`, debug profile, Rust 1.100.1. It printed `Finished`. The binary was copied to the scratch directory as `vertex`. Its code is `02f2741`'s, since the claim changed only the board.

**The texts.** `orchestration/capped /usr/bin/python3 -I try-024/apply.py <worktree> 7167ab9 02f2741 c0faa7d` (a scratch directory of the session, not in the repository). It extracts every quoted text, old text and anchor from the record by its headings and quotation marks, 36 of them, and applies them by the rules of "Applying the texts". It printed:

```text
record at c0faa7d: 36 quoted texts, old texts and anchors extracted
identical to the record at 02f2741: 35 of 36; changed: ['C9']
  C9: '' -> 'for example'
kinds in the specification at 02f2741: 14
rule 4, header at 02f2741: new words 1 and 1, old words 0 and 0
old texts and anchors in the specification at 02f2741, each when first applied:
  O3_REQ: 1
  C3: 1
  C4_WITHOUT: 1
  ROW0_OLD: 1
  C2ROW2_OLD: 1
  O1_OLD: 1
  O2_OLD: 1
  STEPS_ANCHOR: 1
  ROW2_OLD: 1
  UMASK: 1
['C2', 'C6', 'C8', 'C9'] on 02f2741 in the order of numbers: faults none
  equals the specification at c0faa7d: True
  kinds unchanged: True
  all 24 orders: 0 with a fault or a different result
every subset of the four on 02f2741: 16 subsets, 65 runs; runs with a fault 0; subsets ending differently by order 0
all ten units on 7167ab9 in the order of numbers: faults none; equals c0faa7d: True
  all 362,880 orders of the nine with text: 0 with a fault or a different result (129.1 s)
  2,000 random orders of the ten, C6 included: 0 with a fault or a different result
if one of the four is refused and the other three accepted, the lines that differ from HEAD's specification:
  C2 refused: faults none; 4 lines out, 3 lines in
  C6 refused: faults none; 0 lines out, 0 lines in
  C8 refused: faults none; 1 lines out, 0 lines in
  C9 refused: faults none; 1 lines out, 0 lines in
negative controls (each must be caught):
  C9 as quoted at 02f2741: equals c0faa7d: False
  shared texts applied with C8 and again with C9: faults ['O1 old words: occurs 0 times', 'O2 old words: occurs 0 times']
  C2 without rule 3: faults ['C4 left in its wording without C2', "C4's wording with C2 not there once"]
```

The lines it prints under each refusal are shortened here; "If an answer is refused" above says what they are. Each of the four subsets "the other three" ran without a fault.

**The command, today against after.** `orchestration/capped /usr/bin/python3 -I try-024/cases.py <copy of the binary> <scratch dir>`, on Linux 7.0.0-43, x86-64, uid 1000. Here `ok.vtx` returns 0, `bad.vtx` has an unknown name, and `same.vtx` is a copy of `ok.vtx`. It ran 60 cases. Every "today" agreed with the observation ("60 cases; today as recorded: 60; disagreeing: 0"). In 24 the "after" differs, and in one it is not settled.

| Answer | Case | Today | After |
| --- | --- | --- | --- |
| C2 | `--help`; `-h`; `-h >file` | 2, nothing on standard output, ``vertex: unknown command `--help` `` (or `` `-h` ``) and the usage | 0, the usage on standard output |
| C2 | `--help extra`; `-h extra`; `--help --help`; `--version`; `help`; `-help`; `--HELP`; `'' --help`; `check --help`; `build ok.vtx -o --help` | 2, usage error, nothing on standard output | the same |
| C2 | `--help` and `-h` with standard output a pipe whose reader has gone; `--help` with standard output a file under `ulimit -f 0`, SIGXFSZ ignored (`EFBIG`) | 2 (a usage error) | 2 (the usage cannot be written) |
| C2 | `--help` with standard output closed | 2 | **not settled**; see "Known limitations", item 1 |
| C6 | 99 and 100 lines of `@`; 100 unknown names | that many headers, status 1 | the same |
| C6 | 101 and 200 lines of `@`; 101 unknown names | that many headers | 100 headers and one more line |
| C6 | 1,048,576 bytes of `@` | 1,048,576 lines, 69,143,488 bytes of standard error, 1.06 s | 101 lines |
| C6 | `build` of each `@` source, `-o out` | the same standard error as `check`, status 1, no `out` | the same |
| C8 | `-o same.vtx`; `-o ./same.vtx`; `-o sub/../same.vtx`; `-o <absolute path>`; source `src.vtx -> same.vtx` with `-o same.vtx`; `build /dev/stdin -o same.vtx <same.vtx` | 0, `same.vtx` is now the executable | 2, `same.vtx` kept |
| C8 | `-o hard.out`, a hard link to the source; `-o sym.out`, `sym.out -> same.vtx` | 0, the name replaced by the executable, the source kept | 2, the name kept as it was |
| C8 | `build bad.vtx -o bad.vtx`; `-o other` (control) | 1, kept; 0 | the same |
| C9 | `out` a regular file (control) | 0, replaced | the same |
| C9 | `out` a directory | 2, ``vertex: out: cannot write the output: Is a directory (os error 21)`` | 2 |
| C9 | `out` a FIFO; a socket | 0, replaced by the executable | 2, kept |
| C9 | `out` a link to a directory, a FIFO, a socket, `/dev/null`, `/proc/self/fd/1` with standard output a pipe; `out -> l2 -> FIFO` | 0, the link replaced, its target untouched | 2, the link kept |
| C9 | `out` a link to a regular file, non-empty or empty; dangling; a loop; through a directory of mode 000; through a regular file (`ENOTDIR`); to `/proc/self/fd/1` with standard output a regular file | 0, the link replaced, its target untouched, nothing made where it pointed | the same |
| C9 | `out -> ok.vtx`, the source | 0, replaced | 2 with C8, 0 without |
| C9 | a rejected source with `out` a FIFO, a link to a directory, a socket | 1, each kept | the same |
| C9 | `-o /dev/null` as uid 1000 | 2, `Permission denied (os error 13)`: the temporary file cannot be made in `/dev` | 2 |

The 69,143,488 bytes are the record's figure for the same file at `3d02aeb`, byte for byte.

**Standard output closed.** `orchestration/capped strace -f -e trace=poll,ppoll,openat,write -o closed2.trace /bin/sh -c 'exec 1>&-; exec <vertex> --help'`. The trace shows `poll(...) = 1 ([{fd=1, revents=POLLNVAL}])`, then `openat(AT_FDCWD, "/dev/null", O_RDWR) = 1`, before the command's own code. A first attempt that closed descriptor 1 for `strace` itself is not evidence: `strace` then opened its trace file as descriptor 1, which the poll showed open.

**The kinds.** `orchestration/capped cargo test --locked -p vertex-compiler --lib kinds_match_the_table_in_the_specification_file`: `test diagnostics::tests::kinds_match_the_table_in_the_specification_file ... ok`.

**`orchestration/checks.sh`**, run as `orchestration/checks.sh > checks.log 2>&1; echo "exit $?"` on the commit that adds this handoff. The coordinator's report gives the six lines.

## Skipped tests and why
- **`/dev/full`.** The brief forbids writing through any path under `/dev` other than `/dev/null`. A write that fails stands in: `EFBIG`, under `ulimit -f 0` with SIGXFSZ ignored, and `EPIPE`, from a pipe whose reader has gone. The record's Follow-up still names `>/dev/full` for the second step's test.
- **`/dev/stdout` and `/dev/stderr` themselves.** A link in the scratch directory to `/proc/self/fd/1` stands in, as in the record.
- **A device node other than `/dev/null`.** Making one needs `CAP_MKNOD`.
- **Anything as root.** Nothing was run as root. The root cases of C9 and N2 are argued, not seen.
- **The sticky-directory `EPERM`.** It needs a second user.
- **C16 (status 3 before C8's or C9's 2).** It needs the stand-in pipeline of the CLI's tests, which is code; the record's argument is unchanged.
- **No mutation run and no second computation of the command**, since no code changed. The script is the mechanical check of the texts. The cases record the command before the second step.

## Correctness/security review notes
- No new sentence makes a case reachable from a source program panic or recurse. The specification text concerns the command line and the output path only.
- C8 and C9 state their window in words (the line on looking and renaming). Neither claims to be a security boundary.
- `cases.py` makes FIFOs, sockets and links only in its scratch directory. Its only path under `/dev` is `/dev/null`, as a link target and as an output; as uid 1000 the build cannot make its temporary file there. It restores mode 755 on the directory it locks before removing it.

## Known limitations and outstanding questions
What the specification, with these texts, does not decide:
1. **A closed standard output for `--help`.** C2 says status 2 "if the usage cannot be written". With descriptor 1 closed, the Rust runtime opens `/dev/null` there before the command runs (traced above). A Rust implementation therefore writes the usage into `/dev/null` and would exit 0, and cannot tell this from `>/dev/null` without `unsafe`. A C implementation gets `EBADF` and would exit 2. The text does not say which is meant. C13 settles the same question for standard error ("When it is closed, … the status it would otherwise have exited with"). The guardian may want a sentence, for example "A closed standard output is not a usage that cannot be written", or to leave it open and say so. The second step should not pin either outcome in a test until this is settled.
2. **Section 6.1, "`build` on that source can still exit 2, because the output cannot be written, or 3".** With C8 or C9, 2 can also mean an output that may not be replaced. This does not contradict them, since it says "can", but it names one reason only. A possible wording, not made: "because the output cannot be written or may not be replaced". It is accepted text, so a change needs an acceptance of its own.
3. **One sentence on standard output** (the reviewer's suggestion on pull request #45). C5's sentence, "`check`, `build` and a usage error write nothing to standard output", and C2's bullet do not contradict each other, so I did not reword either. A possible wording, not made: in 6.1, after C2's bullet, "Nothing else the compiler does writes to standard output"; and from C5's paragraph in 6.2, the sentence on standard output dropped. That changes C5's accepted text, so it needs an acceptance of its own.
4. **What `--help` does besides writing the usage.** Nothing says that it reads no source and creates no file (C4 says so of a usage error only), or that it writes nothing to standard error. The Follow-up's "nothing on standard error" is this command's choice, not a conformance requirement.
5. **Looking fails on the output's own name**, not through a link (for example `ENAMETOOLONG` on its last component). C9 does not say what then happens. In every case I could think of, the rename fails as well and the status is 2. Not run.

For the coordinator:
1. The eight lines and three lines of "What the coordinator changes to accept".
2. The acceptance of C2, C8 and C9 is reported to the owner, who may overrule it.

## Review findings and resolution
None yet on this step. From earlier pull requests:
- **N1** (pull request #41, P4): made, in C9's quotation and the specification, and in the record's other statements of the same case.
- **N2** (pull request #41, P4): made, by qualifying the reason, not dropping it.
- **G1** (pull request #45, P4, from the guardian and the reviewer): made, in "Supersedes", and in the heading of "Amendments"' second table.
- **The reviewer's suggestion on pull request #45**, to say the standard-output rule once in 6.1: not made. It is proposed as item 3 above.

## Next ready tasks and blockers
**The second step of VTX-024**, after this pull request merges, implements only the accepted answers, in `tools/cli/`, tests first, each shown to fail without the change. From the record's Follow-up, the tests it owes:
- **C2:**
  - `--help` and `-h`: 0, the usage on standard output, nothing on standard error;
  - `--help >/dev/full`, and `-h` into a pipe whose reader has gone: 2;
  - `--version`, `check --help`, `--help x` and `-h x`: usage errors;
  - `usage.rs::a_command_that_does_not_exist_is_a_usage_error` loses `--help` and `-h`.
- **C6:**
  - 101 errors: 100 headers and one line;
  - 100 errors: 100 headers;
  - the first header unchanged, and `check` and `build` writing the same;
  - `streams.rs::a_full_pipe_holds_the_command_back_and_loses_nothing` rewritten with 200 unknown names of 1,000 bytes, asserting 101 lines;
  - a 16 MiB case, if written, `#[ignore]`d with its cost. `streams.rs::a_reader_of_standard_error_that_has_gone_does_not_change_any_status` also uses 50,000 `@`, but asserts statuses only and needs no change.
- **C8:** `-o` the source by name, `./`, another directory part, a symbolic link either way, a hard link, and `/dev/stdin` from the output file: 2, the source kept. A rejected source: 1.
- **C9:**
  - a FIFO, a socket and a directory: 2, kept;
  - links to a FIFO, a socket and `/dev/null`: 2, the link and the target kept;
  - a link to a directory: 2, both kept;
  - a link to a regular file, empty or not: replaced, the target unchanged. `build.rs::an_output_path_that_is_a_link_is_replaced_and_its_target_is_left_alone` stays;
  - a dangling link: replaced, nothing made;
  - a loop, a link through a mode-000 directory, a link through a regular file: replaced;
  - with C8, a link to the source: 2;
  - a rejected source with each: 1.
- **The FORKS comment** in `tools/cli/tests/common/mod.rs` gets VTX-022's reason (every fork is inside `forking`, so none can copy a descriptor opened and closed under the exclusive lock), in place of the claim that `spawn` returns only after the child's exec.

The table of cases above gives what each of these does today. **VTX-011** depends on VTX-024. **VTX-025** (the file-size limit) depends on VTX-024.

## Owner approval if applicable
None is needed before acceptance. GOVERNANCE.md asks for a report to the owner of each first-row acceptance: C2, C8 and C9, all of which change accepted text. The owner may overrule any of them. C6 is of the second row.
