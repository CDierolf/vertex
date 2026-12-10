# Engineering handoff — VTX-023, ADR-0010: the answers that describe the command as it is

Task ID: VTX-023
Primary: Claude (implementer agent)
Reviewer: a Claude specification guardian agent and a Claude reviewer agent, on pull request #45. Both are same-vendor agent reviews, not independent ones.
Branch: `docs/adr-0010-accept-as-is`
Base SHA: `7167ab9` (`main`). Earlier commits on the branch:
- `cd83935`: the coordinator's claim;
- `5ba4535`: the specification text and the record;
- `6f7da3d`: this handoff;
- `b7e10ca`: the coordinator's merge of `main` (VTX-022's test fix, no code of the command);
- `147a98d`: the coordinator's board entry, the revision both agents reported on;
- the second revision, which answers those reports (see "Second revision").

Head SHA: recorded in `orchestration/tasks/board.json`, field `head_sha` of VTX-023 (`fa24065`, the reviewed and merged head).
Status: done, merged as `01d1d33`. The implementer's second revision, `76c0894`, followed the guardian's report (no objection to all twelve) and the reviewer's approval at `147a98d`, and left every answer `Proposed`. The coordinator's commit `2879696` then set the twelve answers to Accepted; what this file says below about status lines that read `Proposed` describes the revisions before that commit.

## Scope and acceptance criteria
The board's acceptance, in short: put C1, C3 with C4, C5, C7, C10, C11, C12, C13, C14, C15 and C16 forward for acceptance, each by the row of `.claude/skills/vertex-rfc/SKILL.md` its status line gives; the specification gains exactly the text the record quotes, in the same change; the reviewer's N3 on pull request #41 is made; no behaviour of the command changes.

This change prepares the acceptance and stops short of it:
- the specification gains the quoted texts of C1, C3, C4 (its wording without C2), C5, C12, C13 and C14, and the header change of the record's "Amendments";
- the record's twelve status lines are written so that accepting changes one word and adds the date and the pull request (see "What the coordinator changes to accept");
- no code, no board change, no other file.

## Specification and ADR references
- ADR-0010, all of it, in particular "Applying the texts", each answer's "Specification text", and "Amendments".
- `docs/specification/language-v0.1.md`, the header and sections 6.1, 6.2 and 6.3.
- Pull request #41, the reviewer's third review (N1 to N3) and the coordinator's dispositions.
- `docs/handoffs/VTX-021-command-behaviour.md`, for the earlier checks of the texts.

## Implementation and files changed
### Second revision, after pull request #45
The guardian had no objection to all twelve and the reviewer approved, both at `147a98d`. This revision makes what the coordinator took from their reports, in one commit:
- **C5** (the reviewer's F1, the guardian's first correction): the quotation and the specification read "`check`, `build` and a usage error write nothing to standard output". C5's answer says why, and that it holds with C2.
- **C12** (the guardian's second correction): the quotation and the specification read "…except that, if it cannot finish its work for want of them, it does not exit with status 0 or 1 (C12)." C12's status line, its option (c), its answer and row 13 of the table of questions now agree with it.
- **"Amendments"**, and the header's "Supersedes", give C12's effect on ADR-0006's consequence "Status 3 after a clean `check` is a compiler defect by definition". They also separate the amendments in force once the twelve are accepted from those of C2, C8 and C9, which stay proposed.
- **"Review"** gains the reports at `147a98d`.
- **This handoff:** the head is the board's; this section; the reruns; two literal invisible characters in the table of cases (U+202E and U+200B, which I had written unescaped) replaced by `\u202e` and `\u200b`.

**C2 against the new C5 sentence, checked by reading.** C2's bullet puts the usage of `vertex --help` and `vertex -h` on standard output. C4's wording with C2, which C2's acceptance puts in place (rule 3), says a usage error is a command line "that is neither of the two forms nor `vertex --help` or `vertex -h`". So help is not a usage error, and the new sentence does not cover it. When help's usage cannot be written, row 2 with C2's words calls that an I/O error ("the usage of `--help` or `-h` when it cannot be written"), not bad arguments. Nothing in C2 contradicts the sentence, and nothing in C2 changed. The mechanical check below applies C2's texts on top of the corrected specification in every order.

Every status line still begins `**Status:** Proposed.` C12's status line changed only in the phrase it quotes from C12's text.

### The specification, section by section
- **Header.** "the Claude coordinator for ADR-0009." becomes "… for ADR-0009 and ADR-0010."; "ADR-0002 to ADR-0006, ADR-0008 and ADR-0009" becomes "ADR-0002 to ADR-0006 and ADR-0008 to ADR-0010".
- **6.1 Commands.** Three new bullets, in this order, directly before "- `-o` is required for `build`; …":
  - C1: in each form the words come in the order shown, and `-o` is the only option, where it is shown;
  - C3: an operand that begins with `-` is not a path, and `-` is not standard input or output;
  - C4, without C2: every other command line is a usage error, status 2, read before any source; O7 is said of the two forms.
- **6.2, "Escapes in a diagnostic".** A new paragraph before the table of kinds (C5): `check`, `build` and a usage error write nothing to standard output, and every other line on standard error has wording that is not normative and is escaped as a diagnostic is.
- **6.2, the table of kinds.** One cell of `invalid-token`, column "Position" (C14): "the first byte at which the source stops being valid UTF-8" becomes "the first byte after the longest prefix of the source that is valid UTF-8".
- **6.2, after the table.** A new paragraph (C14): in `C3 28` the position is the `C3`, and the same rule places a cut-off sequence, a surrogate and an overlong encoding at their first byte.
- **6.3, after the table of statuses.** A new paragraph (C13): the status does not depend on whether standard error can be written.
- **6.3, the last sentence.** Z4's sentence on memory and time becomes C12's: memory, time, threads and processes are not specified, nor what happens when the compiler cannot have them or exceeds a limit on them, except that, if it cannot finish its work for want of them, it does not exit 0 or 1; any other failure the operating system reports in reading the source or writing the output is status 2.

The exact diff is `git diff 7167ab9 HEAD -- docs/specification/language-v0.1.md`: 4 lines changed and 9 added, 3 of them blank. Each new paragraph is one line, as the record quotes it, though most of the specification puts one sentence on a line.

### The record
- **Header:** a status line for each group of answers; the third reports at `0560e71`; the evidence of this change.
- **Table of questions:** a last column, "Put forward by", VTX-023 or VTX-024.
- **"Applying the texts":** where C2's bullet goes among those now there (after C1's, before C3's); that C2's acceptance replaces C4's wording; that the header does not change again; this task's check. No quotation changed.
- **N3:** C1's instruction reads "directly before the bullets of C2, C3 and C4 if any of them is there, and directly before "- `-o` is required…" otherwise".
- **C2, C4 and C8:** a sentence each, saying where the texts now in the specification leave their instructions. Their quotations are unchanged.
- **The twelve status lines** and "Validation".
- **"Review":** the third reports at `0560e71`, and a section for this change.

### What the coordinator changes to accept
In `docs/decisions/0010-command-behaviour.md` at this head, replace `Proposed.` by `Accepted on <date> in pull request #<n>.` on 13 lines:
- line 3, the header's group "- C1, C3, C4, C5, C7, C10, C11, C12, C13, C14, C15 and C16: Proposed. …";
- the twelve status lines, each beginning `**Status:** Proposed.` and naming VTX-023: lines 151 (C1), 265 (C3), 313 (C4), 353 (C5), 438 (C7), 648 (C10), 671 (C11), 696 (C12), 740 (C13), 766 (C14), 803 (C15) and 822 (C16), as of the second revision.

`grep -n '^\*\*Status:\*\* Proposed\..*VTX-023'` finds exactly those twelve; the status lines of C2, C6, C8 and C9 do not name VTX-023. Lines 12 and 23, "none yet" and "No reports yet", are where the reports on this change and its pull request go.

If an answer is not accepted, its status line says why, and an answer with text loses it from the specification: `apply.py` (below) takes the list of units from one line and recomputes.

## Decisions (accepted vs proposed)
Every answer is Proposed. The rows, as the task's acceptance gives them:

| Answer | Row | Text in this change | Changes accepted text |
| --- | --- | --- | --- |
| C1 | first | 6.1 | no |
| C3 with C4 | first | 6.1 | C3: yes, 6.1 read literally |
| C5 | first | 6.2 | no |
| C12 | first | 6.3 | yes, ADR-0009 Z4 |
| C13 | first | 6.3 | no |
| C14 | first | 6.2 | no |
| C7, C10, C11, C15, C16 | second | none | no |

**What a user sees change.**
- **In the command: nothing.** No code changes, and every new sentence describes what the command did before (see the cases below).
- **In the specification:** it now says what the command does: the closed set of forms; usage errors before any source is read; the escapes and the empty standard output; the status with an unwritable standard error; the statuses under resource limits; the position of invalid UTF-8.
- **Two things the accepted text allowed are now errors by the text:**
  - an operand that begins with `-`, as a path: read literally, `vertex check -x.vtx` checked the file `-x.vtx`, and `check -` a file named `-`. Both are now usage errors, status 2, which is what the command already did;
  - a compiler that exits with status 1 (or 0) when it cannot finish its work for want of memory: Z4 left that open, and C12 forbids it. A compiler that recovers and finishes is not affected.
- **Cases the text left open that are now closed,** for another implementation rather than for this command: accepting another spelling such as `build -o out a.vtx` (C1); running the phases before judging the command line, or exiting 1 for `vertex build bad.vtx` without `-o` (C4); writing to standard output from `check`, `build` or a usage error, or a raw path in an I/O line (C5); changing the status with the state of standard error (C13); placing invalid UTF-8 at the byte after the lead byte (C14).
- **O7 is said of the two forms** (C4). `build bad.vtx -o -out` exits 2 while `check bad.vtx` exits 1, and that is no longer a departure, since the first is not a line of the two forms.

**Choices a reviewer should question:**
1. The status lines drop "it may be followed before acceptance" and "before acceptance no fixture relies on it". Once accepted, those sentences are moot, and the record's "Follow-up" still states the rule for answers that stay proposed.
2. The record's own status line now reads "by answer", with one line for each group of answers, instead of a single `Proposed`.
3. C16 is put forward although its case exists only once C8 or C9 is accepted. The task's list includes it, and its answer is "as today".
4. The table gained a column instead of a changed "May be followed before acceptance" column, which stays as the record of VTX-021's rule.

## Exact test commands and observed results
**The texts, second revision.** The same script, changed in two ways. It now names the quotations that differ from the record at `7167ab9`, and it counts every anchor both bare and as a line, as the reviewer suggested. On the second revision's commit it printed:

```text
record at HEAD: 36 quoted texts, old texts and anchors extracted
identical to the record at 7167ab9: 34 of 36; changed: ['C5', 'C12']
  C5: ' and `build`' -> ', `build` and a usage error'
  C12: ' it does not then' -> ', if it cannot finish its work for want of them, it does not'
kinds in the specification at 7167ab9: 14
VTX-023 units ['C1', 'C3+C4', 'C5', 'C12', 'C13', 'C14'] in the order of numbers: faults none
  result equals the specification at HEAD: True
  kinds unchanged: True
  all 720 orders of the six units: 0 with a fault or a different result
remaining old texts and anchors in the specification at HEAD:
  ROW0_OLD: 1
  C2ROW2_OLD: 1
  C3: 1
  C4_WITHOUT: 1
  O1_OLD: 1
  O2_OLD: 1
  STEPS_ANCHOR: 1
  ROW2_OLD: 1
  UMASK: 1
remaining C2, C6, C8, C9: 16 subsets, 65 orders; runs with a fault 0; subsets ending differently by order 0
all four on top equals all nine units applied to 7167ab9's specification: True
```

**The texts.** `/usr/bin/python3 -I try-023/apply.py <worktree> 7167ab9 HEAD` (a scratch directory of the session, not in the repository). It extracts every quoted text, old text and anchor from the record by its headings and quotation marks: 36 of them. It then applies them as "Applying the texts" says. At `5ba4535` it printed:

```text
record at HEAD: 36 quoted texts, old texts and anchors extracted
identical to the record at 7167ab9: 36 of 36
kinds in the specification at 7167ab9: 14
VTX-023 units ['C1', 'C3+C4', 'C5', 'C12', 'C13', 'C14'] in the order of numbers: faults none
  result equals the specification at HEAD: True
  kinds unchanged: True
  all 720 orders of the six units: 0 with a fault or a different result
remaining old texts and anchors in the specification at HEAD:
  ROW0_OLD: 1
  C2ROW2_OLD: 1
  C3: 1
  C4_WITHOUT: 1
  O1_OLD: 1
  O2_OLD: 1
  STEPS_ANCHOR: 1
  ROW2_OLD: 1
  UMASK: 1
remaining C2, C6, C8, C9: 16 subsets, 65 orders; runs with a fault 0; subsets ending differently by order 0
all four on top equals all nine units applied to 7167ab9's specification: True
```

The specification was edited by hand first, and the script then reproduced it from `7167ab9`, so the two are separate computations. The 34 extracted texts and anchors that VTX-021's `apply3.py` also has are equal to its constants.

**The command, second revision.** The command was built again at `147a98d` with `orchestration/capped cargo build --locked -p vertex-cli`. Its code differs from `7167ab9`'s only in VTX-022's test code. Two runs followed:
- `orchestration/capped /usr/bin/python3 -I try-023/stdout.py <binary> <scratch dir>` ran 32 usage errors. Each ran twice, with standard output a pipe and then a regular file, and each gave status 2 with 0 bytes on standard output. They were no argument, `''`, `frob`, `frob ok.vtx`, `help`, `--help`, `-h`, `--version`, `CHECK ok.vtx`, `check`, `check ok.vtx extra`, `check ok.vtx -o out`, `check --help`, `check -`, `check -x.vtx`, `check --`, `build`, `build ok.vtx`, `build bad.vtx`, `build missing.vtx`, the five other spellings of C1, `build ok.vtx -o`, `build ok.vtx -o -`, `build bad.vtx -o -out`, `build -x.vtx -o out`, `build ok.vtx -o /dev/stdout x`, `$'fr\nob\e'` and `check $'-\n\xff'`. Seven other outcomes, for contrast, also wrote nothing there: 0, 1, 0, 1, 2, 2 and 3.
- `cases.py` ran again: 81 cases, all as the specification says.

**The command.** `orchestration/capped cargo build --locked -p vertex-cli` in the worktree at `cd83935`, debug profile, Rust 1.100.1; it printed `Finished`. The code is `7167ab9`'s, since the claim changed only the board. Then `orchestration/capped /usr/bin/python3 -I try-023/cases.py <copy of the binary> <scratch dir>`, on Linux 7.0.0-43, x86-64, uid 1000. It printed 81 cases, every one as the specification says. Here `ok.vtx` returns 0, `bad.vtx` has an unknown name, and `-x.vtx` is a copy of `ok.vtx`.

| Sentence | Command lines | Result |
| --- | --- | --- |
| C1 | `build -o out ok.vtx`; `build ok.vtx -oout`; `build ok.vtx --output out`; `build ok.vtx -o out -o out2`; `build ok.vtx -o out extra`; `build ok.vtx out`; `build ok.vtx -o`; `build ok.vtx`; `check ok.vtx extra`; `check ok.vtx -o out`; `check`; `build`; no argument; `''`; `frob ok.vtx`; `CHECK ok.vtx` | each 2, `vertex: <problem>` and the two usage lines, standard output empty, no file created |
| C1, control | `check ok.vtx`; `build ok.vtx -o out` | 0 and 0, nothing on either stream; `out` runs and exits 0 |
| C3 | `check -` with `ok.vtx` on standard input; `check --`; `check -x.vtx`; `build ok.vtx -o -`; `build ok.vtx -o -out`; `build -x.vtx -o out1`; `check -o`; `build ok.vtx -o --` | each 2, ``vertex: `<arg>` is not a path here: …`` and the usage; no file named `-`, `-out` or `out1`; standard output empty |
| C3 | `check ./-x.vtx`; `build ok.vtx -o ./-out`; `build ./-x.vtx -o out1`; and, for contrast, `check /dev/stdin` | 0 each; `-out` and `out1` created |
| C4 | `check bad.vtx` against `build bad.vtx` (no `-o`), `build bad.vtx -o -out` and `build missing.vtx` | 1 against 2, 2 and 2, each with the usage and no read error |
| C4 | `build fifo.vtx` and `check fifo.vtx extra`, with a FIFO that has no writer | 2 in 0.00 s each: the FIFO was not opened |
| C4 | under `strace -f`: `build bad.vtx`; `build bad.vtx -o -out`; `check bad.vtx extra`; `build bad.vtx -o out x` | no system call names `bad.vtx`, and none creates, renames or removes a file; `check bad.vtx`, the control, opens it |
| C4 (O7) | `build bad.vtx -o out` | 1, the same standard error as `check bad.vtx`, no `out` |
| C5 | `check $'a\nb\e[31m\u202ec\xff\\d.vtx'` (no such file) | 2, one line: `vertex: a\u{a}b\u{1b}[31m\u{202e}c\x{ff}\u{5c}d.vtx: cannot read the source: No such file or directory (os error 2)` |
| C5 | `$'fr\nob\e\\'`; `check $'-\n\e\xff.vtx'` | 2 each, three lines; the argument is written `` `fr\u{a}ob\u{1b}\u{5c}` `` and `` `-\u{a}\u{1b}\x{ff}.vtx` `` |
| C5 | `build ok.vtx -o $'no\ndir/\u200bout'` | 2, one line, `no\u{a}dir/\u{200b}out: cannot write the output: …` |
| C5 | `check ok.vtx` under `ulimit -p 1` | 3, one line, `vertex: internal error: cannot start the compiler's thread: Resource temporarily unavailable (os error 11)` |
| C5 | `check bad.vtx`; `build ok.vtx -o out`, and every case above | standard output empty |
| C12 | `check ok.vtx` and `build ok.vtx -o out` under `ulimit -p 1` | 3 and 3; no `out` |
| C12 | `check at4m.vtx` (4 MiB of `@`) under `ulimit -v` 20,000, 60,000 and 150,000 KiB | 3 (the thread cannot start), then 134 twice: `memory allocation of … bytes failed` and SIGABRT |
| C12 | the same under `ulimit -t 1`; without it | killed by SIGKILL after 1.0 s (137 from a shell); without it, 1 in 6.5 s |
| C12 | `check locked.vtx` (mode 000); `check dir.vtx` (a directory); `build ok.vtx -o ro/out` (`ro` mode 555); `build ok.vtx -o big` under `ulimit -f 0` with SIGXFSZ ignored | 2 each: `Permission denied`, `Is a directory`, `Permission denied`, `File too large`; no file left by the last |
| C13 | `check bad.vtx`, `check ok.vtx`, `frob`, `build bad.vtx -o out`, each with standard error closed (`2>&-`), `/dev/full`, and a pipe whose reader has gone | 1, 0, 2 and 1 in each of the three |
| C13 | `build ok.vtx -o out 2>&-`; `check ok.vtx 2>&-` under `ulimit -p 1` | 0 with `out` written; 3 |
| C13 | `check many.vtx` (50,000 `@`) into a pipe not read for 2 s | still running after 2 s, then 1, with all 50,000 lines (3,238,894 bytes) read |
| C14 | `check` and `build -o o` of `// line one\n// a` `C3 28` `\n`; `// x\n// ` `E2 82` (end of file); `// ` `ED A0 80` `\n`; `//x` `F0 80 80 80` `\n`; `C3 28` alone; and `// ` `C3 A9 E2 82 AC FF` `\n` | `u1.vtx:2:5`, `u2.vtx:2:4`, `u3.vtx:1:4`, `u4.vtx:1:4`, `u5.vtx:1:1`, `u6.vtx:1:9`, each `error[invalid-token]` with status 1, the same from both commands. Each is the first byte after the longest valid prefix, computed separately with Python's `UnicodeDecodeError.start` |

A standard error closed with `2>&-` is not a write that fails in this command. Traced: the Rust runtime sees `POLLNVAL` on descriptor 2 at start and opens `/dev/null` there. The writes that fail are the ones into `/dev/full` (`ENOSPC`) and into the pipe whose reader has gone (`EPIPE`). Both give the unchanged status.

**The kinds.** `orchestration/capped cargo test --locked -p vertex-compiler --lib kinds_match_the_table_in_the_specification_file`: `test diagnostics::tests::kinds_match_the_table_in_the_specification_file ... ok`.

**`orchestration/checks.sh` at `5ba4535`**, run as `orchestration/checks.sh > checks.log 2>&1; echo "exit $?"`: exit 0, and `pass` for format, lint, test, documentation, task board and harness. The compiler's unit tests were 395 passed and 1 ignored, and the last line read `revision 5ba453537498511f51dbe7e815a563644000c14f`. The six lines at the head are in the report and on the pull request.

## Skipped tests and why
- **A full disk or a quota** (C12's example) needs root or a small file system, so it was not reproduced. `EFBIG`, under `ulimit -f 0` with SIGXFSZ ignored, stands in as a write failure the operating system reports. With SIGXFSZ at its default the command is killed instead, which is VTX-025's open question, not C12's.
- **A `<message>` with a backslash** (C5, kept unescaped) was not produced: no reason text of the operating system has one. Backslashes in paths and arguments were checked.
- **Nothing was run as root.**
- **No mutation run and no second computation of the command**, since no code changes. The script is the mechanical check of the texts.

## Correctness/security review notes
- C5's escapes were checked on a line feed, ESC, U+202E, U+200B, an invalid byte and a backslash, in a source path, an output path, an unknown command and an operand beginning with `-`.
- C4's "reads no source and creates no file" was checked by trace, by a FIFO that would block a read, and by listing the directory.

## Known limitations and outstanding questions
For the coordinator:
1. The 13 lines above, and lines 12 and 23 for the reports. Line 12 still says "none yet", although there are now reports at `147a98d`. I left it for the acceptance commit, which both agents asked to change only those lines.
2. If C3 and C4 are not accepted, the record's second follow-up applies, and VTX-011 depends on it.

For the guardian and the reviewer, on this revision:
1. Whether the two corrected sentences read as you meant them, in the specification and in the record.
2. Whether "Amendments" now states which amendments are in force clearly enough.

## Review findings and resolution
On pull request #45, at `147a98d`. The reports are there in full, and the record's "Review" summarises them.
- **The guardian:** no objection to accepting all twelve. Both optional corrections are made: C5's standard output and C12's wording. Its point on "Amendments" is made too.
- **The reviewer:** approved. F1 (P3), on standard output for a usage error, is made now by the guardian's wording, at the coordinator's decision, rather than in VTX-024.

On the same pull request, at `fa24065`, the head that says Accepted and the one that merged. Both are same-vendor agent reviews, not independent ones.
- **The guardian:** no objection to merging with the twelve answers Accepted. The acceptance commit changes only the status wording, the date line and the two lines for the reports and the pull request.
- **The reviewer:** approved. It reran its own text script on the corrected quotations (720 orders, byte for byte) and the memory sweep, and ran 65 usage errors that each wrote nothing to standard output.
- **G1 (P4), from both:** the record's "Supersedes" line says O6 stands as written until VTX-024, although the twelve already amend it; "Amendments" states it correctly. Deferred to VTX-024, whose acceptance on the board names it.
- CI passed both jobs on `fa24065` (run 48444643622). The coordinator session merged it, squashed, as `01d1d33`.

From pull request #41: N3 is made, and N1 and N2 are VTX-024's.

## Next ready tasks and blockers
- **VTX-024:** C2, C6, C8 and C9, with N1 and N2. It depends on this task.
- **VTX-011** (conformance) depends on this task and VTX-024. C3 and C4 are accepted, so a fixture may rely on `build bad.vtx -o -out` giving 2, and on an empty standard output for a usage error (C5).

## Owner approval if applicable
None was needed before acceptance. GOVERNANCE.md asks for a report to the owner of each first-row acceptance: C1, C3, C4, C5, C12, C13 and C14. Of these, C3 and C12 change accepted text. The coordinator gave that report in its session on 2026-12-09, after the merge. The owner may overrule any of them.
