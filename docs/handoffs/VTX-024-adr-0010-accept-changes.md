# Engineering handoff — VTX-024, ADR-0010: the four answers that change the command (first step)

Task ID: VTX-024
Primary: Claude (implementer agent)
Reviewer: a Claude specification guardian agent and a Claude reviewer agent, on pull request #50. Both are same-vendor agent reviews, not independent ones.
Branch: `docs/adr-0010-accept-changes`
Base SHA: `02f2741` (`main` when the task was claimed); `main` is now `64035ae`, whose record and specification are the same. Commits on the branch:
- `6c087be`: the coordinator's claim;
- `c0faa7d`: the record and the specification;
- `b396113`: this handoff;
- `013f063`: the coordinator's merge of `main` (`64035ae`, board and README only);
- `adce2e3`: the coordinator's board entry, the revision both agents reported on;
- `70796aa`: the record and the specification corrected after those reports (see "Second revision");
- the commit that adds this revision of the handoff.

Head SHA: recorded in `orchestration/tasks/board.json`, field `head_sha` of VTX-024.
Status: first step, `independent_review`. The implementer's second revision, `d6bf0a2`, left every one of the four answers `Proposed`; the coordinator's commit `26a69b7` then set C2, C6, C8 and C9 to Accepted, and what this file says below about status lines that read `Proposed` describes the revisions before that commit. No code changed, and the second step has not begun.

## Scope and acceptance criteria
The board's acceptance has two steps, as separate pull requests. This is the first:
- C2, C6, C8 and C9 put forward for acceptance, each by the row of `.claude/skills/vertex-rfc/SKILL.md` it falls under: C2, C8 and C9 by the first, C6 by the second;
- the reviewer's N1 and N2 on pull request #41 made in C9's text;
- the record's "Supersedes" line corrected as G1 on pull request #45 asks;
- the specification gains the quoted text of each accepted answer in the same change;
- the pull request touches the record and the specification only, and it merges before any code for the answers is written.

This change prepares the acceptance and stops short of it. The specification gains the texts of C2, C8 and C9. The record's status lines are arranged so that accepting changes one word on named lines (see "What the coordinator changes to accept"). My commits change nothing in `tools/cli/`, the board or the README. The coordinator's `6c087be` and `adce2e3` change VTX-024's own board object and README row, and `013f063` brings in `main`'s board changes for VTX-011 and VTX-025.

## Specification and ADR references
- ADR-0010, in particular "Applying the texts", the "Specification text" of C2, C4, C8 and C9, "Amendments", "Consequences and risks", "Follow-up" and "Review".
- `docs/specification/language-v0.1.md`, sections 6.1, 6.2 (C5's paragraph) and 6.3.
- Pull request #41, the reviewer's third review (N1, N2); pull request #45, the reviewer's G1 and its suggestion on where the standard-output sentence belongs; pull request #50, the guardian's and the reviewer's reports on `adce2e3` and the coordinator's dispositions.
- `docs/handoffs/VTX-023-adr-0010-accept-as-is.md`, the model for this step.

## Implementation and files changed
### Second revision, after pull request #50
The guardian had no objection to C6, and none to C2, C8 and C9 once its corrections were made. The reviewer requested changes: F1 (P2, blocking C2), F2 (P3), F3 (P4). The coordinator took both reports' corrections and two optional wordings. This revision, `70796aa`, makes them:
1. **Standard output closed** (F1, guardian 3.1). C2's quotation and the specification gain, identically, "If standard output is closed when the compiler starts, the status is 0 or 2." C2's answer gains a paragraph on why the case is left open:
   - the Rust runtime opens `/dev/null` on a closed descriptor 1 before `main` (traced);
   - safe code cannot tell that from `>/dev/null`, and requirement 6 forbids `unsafe`;
   - a C compiler gets `EBADF`.

   C2's list of what a user would see gains the case. C13's answer ("status 2 when it cannot be written") now adds "and 0 or 2 when standard output is closed when the compiler starts". The VTX-024 Review entry that called the case "not settled" points to this revision. The Follow-up says the second step tests nothing for it.
2. **O7** (F2, guardian 2 and 3.2). A fifth text shared by C8 and C9: in section 6.1, "because the output cannot be written," becomes "because the output cannot be written or section 6.1 does not let it replace it,". Its old words occur once in the specification at `7167ab9`, at `64035ae` and in every order and subset. Rule 2 of "Applying the texts" now speaks of five shared texts and names the fifth. O7 is named in:
   - "Supersedes";
   - the table of questions (rows 9 and 10);
   - the status lines of C8 and C9;
   - "Amendments", with the guardian's sentence: "O7's status 2 for an output that cannot be written also covers an output that section 6.1 does not let `build` replace."
3. **The interval** (guardian 1). "Consequences and risks" gains the guardian's paragraph, attributed answer by answer, so that it holds for whichever of C2, C8 and C9 are accepted. It also covers a device that root may replace, argued and not run, and says the same of C6 in its own terms: no departure from the specification, but one from the record's answer, pinned by `streams.rs::a_full_pipe_holds_the_command_back_and_loses_nothing`. The Follow-up's line for VTX-011 says that fixtures for C2, C8 and C9 wait for the second pull request. It also says no fixture asserts an empty standard error for `--help`, or any status with standard output closed. The stale statement of a departure under "Question" (C3 and C4) now says they were accepted in pull request #45.
4. **"Acts on"** (guardian 2): "the rename replaces whatever is there then" becomes "the rename acts on whatever is there then", in the quotation and the specification. A note under it says why.
5. **Minor** (F3, guardian 4). The record changes on three lines:
   - line 17 gives the reports at `adce2e3`, and that the head that says Accepted merges only with both agents' confirmation;
   - line 29 names pull request #50;
   - a Review entry, "Reports at `adce2e3`, pull request #50", says what this revision did for each finding.

   This handoff's refusal lists, its sentence on the board and README, and its note on C8's option (b) are corrected below.
6. **Optional wordings.**
   - **C2, "It creates no file"** (guardian 3.3): in C2's bullet as "Neither creates a file.", since the bullet has two subjects, `vertex --help` and `vertex -h`. It contradicts nothing: C4's "creates no file" is said of a usage error, and help is not one.
   - **C9, "If it cannot look at what the output path names, for a reason other than that nothing is there, it exits with status 2 after the four phases"** (guardian 3.4): **not added**. The command meets it in the cases the reviewer and I ran: a 300-byte output name (`ENAMETOOLONG`) and `locked/out` in a directory of mode 000 (`EACCES`) each give 2 with no temporary file left, because making the temporary file or the rename fails. But the two sentences could collide. C8 uses "what the output path names" for what is there after symbolic links are followed. Read that way, the new sentence refuses a link whose target cannot be examined (`ELOOP`, `EACCES`, `ENOTDIR` on the way), and C9's own last sentence replaces that link. A wording limited to the output's own entry would avoid that, but it is not the sentence offered. Row 2 already gives 2 in every case found.

The C2 bullet now reads: "`vertex --help` and `vertex -h`, each as the only argument, write a usage that shows the two forms to standard output and exit with status 0, or with status 2 if the usage cannot be written. Its wording is not normative. Neither creates a file. If standard output is closed when the compiler starts, the status is 0 or 2 (C2)." The new sentences come after "Its wording is not normative", so that "Its" still follows the usage.

Every status line of C2, C6, C8 and C9 still says `Proposed`. The twelve answers of VTX-023 are unchanged apart from C13's answer, which is prose and not its quotation.

### The specification, section by section
- **6.1, a new bullet after C1's and before C3's** (C2): `vertex --help` and `vertex -h`, each as the only argument, write a usage that shows the two forms to standard output, status 0, or 2 if it cannot be written; its wording is not normative; neither creates a file; with standard output closed when the compiler starts, the status is 0 or 2.
- **6.1, C4's bullet** (rule 3): "Every command line of neither form" becomes "Every command line that is neither of the two forms nor `vertex --help` or `vertex -h`".
- **6.1, the O1 bullet** (shared by C8 and C9): "An existing file is replaced" gains ", except where this section says otherwise below".
- **6.1, two new bullets after the umask bullet:**
  - C8: `build` does not replace the source (the same device and inode after links are followed), status 2 after the phases;
  - C9: `build` does not replace an existing output that is neither a regular file nor a symbolic link, or a link that leads to one, status 2 after the phases. Its last sentence reads "for example because" (N1).
- **6.1, the O2 bullet** (shared): "no operation on the output path other than looking at what it names and that rename".
- **6.1, the paragraph on the guarantee** (shared): a new line, that looking and renaming are two steps, the rename acts on whatever is there then, and the checks guard against a mistake, not against a process that can write the directory.
- **6.1, O7's restatement** (shared, the fifth): "`build` on that source can still exit 2, because the output cannot be written or section 6.1 does not let it replace it, or 3, …".
- **6.3, row 0** (C2): "; or the command line was `vertex --help` or `vertex -h` and the usage was written".
- **6.3, row 2** (C2, then shared): "the usage of `--help` or `-h` when it cannot be written" and "or that section 6.1 does not let it replace".

The header is unchanged (rule 4: VTX-023 changed it). `git diff 64035ae 70796aa -- docs/specification/language-v0.1.md` is 10 lines added and 6 removed, each a whole line.

### The record (first revision, `c0faa7d`)
- **Header.** C2, C6, C8 and C9 have a line each, "- C2: Proposed." and so on. The date, the authors, a line for the reports on this pull request and a line for its evidence.
- **"Supersedes" (G1).** It says which of C2, C8 and C9 amend each of O1, O2, O6 (and, since the second revision, O7), and that until one of them is accepted O1 and O2 stand as written and O6 and O7 as the twelve accepted answers amend them. It is true before and after the acceptance, and if any one of them is refused.
- **The table of questions.** C2's "Kind" cell names what C2 changes: rows 0 and 2 of 6.3 and C4's bullet. The note on differences from VTX-010 names this step.
- **"Applying the texts."** VTX-024's check, and the quotations that changed.
- **Status lines of C2, C6, C8 and C9.** Each begins `**Status:** Proposed.` and then says, in words true before and after acceptance:
  - its row;
  - that VTX-024 puts it forward, and what its change adds;
  - what accepted text it changes;
  - what the command as VTX-010 merged it does instead;
  - that VTX-024's second pull request implements it once accepted.

  C2's names C4's bullet among the accepted text it changes.
- **C4.** One clause: the change of VTX-024 that puts C2 forward replaces the wording without C2.
- **N1.** C9's quotation, C8's option (b), C9's option (b′) and C9's list of what a user would see say "for example". (b′) names `ENOTDIR` (`out -> ok.vtx/x`) beside `ELOOP` and `EACCES`. A paragraph under C9's text says why.
- **N2.** The third reason of (b′) begins "Under ordinary permission checks". It says what is left where something other than the file modes decides access (from memory and not checked: SELinux, AppArmor, NFS root squashing and FUSE). There a link in `/dev` whose target root may not examine is replaced, the same kind of residual as `/dev/stdout`.
- **"Follow-up."** The first proposed task is this task's second step, the third is VTX-025, and the second is not needed. New tests:
  - C2: the pipe whose reader has gone, and `--help x`;
  - C8: another spelling, and `/dev/stdin`;
  - C9: links to a socket and to `/dev/null`, and the link through a regular file.
- **"Amendments."** The second table's heading holds before and after acceptance. A paragraph says that C2 also changes C4's wording in the specification, and that C5's sentence does not change.
- **"Validation" and "Review"** have an entry for this step.

### What the coordinator changes to accept
In `docs/decisions/0010-command-behaviour.md` at `70796aa`, for each answer accepted, replace `Proposed.` by `Accepted on <date> in pull request #50.` on its two lines:

| Answer | Header line | Status line |
| --- | --- | --- |
| C2 | 5 | 207 |
| C6 | 6 | 419 |
| C8 | 7 | 484 |
| C9 | 8 | 549 |

`grep -n -E '^  - C[2689]: Proposed\.$|^\*\*Status:\*\* Proposed\.' docs/decisions/0010-command-behaviour.md` finds exactly those eight lines: the twelve answers of VTX-023 already say Accepted. The other lines to change:
- line 10, the date ("C2, C6, C8 and C9 put forward the same day by VTX-024");
- line 17, the reports on pull request #50 ("- At `adce2e3`, on pull request #50 (VTX-024), …"), which gains the reports on the corrected head and on the head that says Accepted;
- line 29, the evidence ("- The acceptance of C2, C6, C8 and C9, put forward by VTX-024: pull request #50, with reports on `adce2e3`.").

`grep -n -E '^Date: |^- At .adce2e3.|by VTX-024: pull request #50'` finds those three.

### If an answer is refused
Each answer can be accepted or refused on its own. `apply.py` computes the specification with each one left out while the other three are applied, and with C8 and C9 both left out (output below). Line numbers are those of the record at `70796aa`. What would have to be taken out:
- **C2 refused.**
  - In the specification (4 lines out, 3 in): C2's bullet; C4's bullet back to its wording without C2; row 0 back to its old words; row 2 without "the usage of `--help` or `-h` when it cannot be written," (and "input and," again).
  - In the record:
    - its lines 5 and 207 say why;
    - line 372, the clause added to C4 ("and the change of VTX-024 that puts C2 forward replaces it by the first");
    - line 788, C13's answer, which states C2's rule for standard output;
    - line 1113, the first bullet of the first VTX-024 Review entry ("and C4's wording with C2 in place of its wording without C2").

    "Supersedes", "Amendments" and the interval in "Consequences and risks" (lines 969 to 974) are written conditionally and hold.
- **C6 refused.**
  - Nothing in the specification.
  - In the record, its lines 6 and 419. The interval paragraph's sentence on C6 begins "if C6 is accepted" and holds.
  - The second step leaves `streams.rs` alone.
- **C8 refused (C9 accepted).**
  - In the specification (1 line out): C8's bullet only. The five shared texts stay with C9 (rule 2). C9's "unless another bullet of this section refuses it" holds without C8, as the record says.
  - In the record:
    - its lines 7 and 484;
    - line 1113, "The specification gains the texts quoted under C2, C8 and C9".
- **C9 refused (C8 accepted).**
  - In the specification (1 line out): C9's bullet only.
  - In the record:
    - its lines 8 and 549;
    - line 1113, as for C8;
    - line 1115, N1's "C9's quotation, and with it the specification, reads …";
    - line 497, C8's option (b), whose "C9 says what happens: the link is replaced" then points at a refused answer. The outcome is the same under O1, which replaces the link. N1's paragraph under C9's text (line 676) then describes a text that is not in force, which is true of every proposed text.
- **C8 and C9 both refused.**
  - In the specification (7 lines out, 4 in): their two bullets, and the five shared texts reverted: O1, O2, the line on looking and renaming, O7's restatement, and row 2 without "or that section 6.1 does not let it replace".
  - In the record: lines 7, 8, 484, 549, 1113 and 1115, and line 497 as above.

## Decisions (accepted vs proposed)
Accepted in `26a69b7`, merged as `108f541` (pull request #50): C2, C8 and C9 by the first row, C6 by the second.

| Answer | Row | Text in this change | Changes accepted text |
| --- | --- | --- | --- |
| C2 | first | 6.1, 6.3 | yes: 6.3 rows 0 and 2 (O6), and C4's bullet |
| C6 | second | none | no |
| C8 | first | 6.1, 6.3 (with C9's shared texts) | yes: O1, O2, 6.3 row 2 (O6), 6.1's restatement of O7 |
| C9 | first | 6.1, 6.3 (with C8's shared texts) | yes: O1, O2, 6.3 row 2 (O6), 6.1's restatement of O7 |

**What changes for a user of this command, once each is accepted and implemented.**
- **C2.** `vertex --help` and `vertex -h` exit 0 and print the usage on standard output, where today they exit 2 with `vertex: unknown command` on standard error. If the usage cannot be written, 2. With standard output closed, this command will give 0 (the runtime's `/dev/null`); the text allows 0 or 2. Every other spelling (`--help x`, `help`, `--version`, `check --help`) stays a usage error.
- **C6.** A failing phase with more than 100 errors prints 100 headers and one line with the number left out. The status and the first header do not change.
- **C8.** `vertex build a.vtx -o a.vtx`, in any spelling, through a hard or symbolic link either way, or with the source read through `/dev/stdin` from the output file, exits 2 and keeps the source. Today it exits 0 and the source becomes the executable.
- **C9.** `-o` naming a FIFO, a socket, a device, or a link to any of them or to a directory, exits 2 and leaves them as they were. Today the FIFO, socket or link is replaced by the executable. As root, `-o /dev/null` exits 2 instead of replacing the machine's `/dev/null` (argued, not run). A link to a regular file, a dangling link and a link that cannot be followed are replaced, as today.
- **The interval.** Between an acceptance and the merge of the second pull request, the command departs from each accepted text as "Consequences and risks" lists. That is a defect of the command, by AGENTS.md's rule that accepted text is authoritative.

**What changes for another compiler.**
- **C2:**
  - it must treat exactly `--help` and `-h`, alone, as above;
  - it may not make them usage errors, accept other spellings for help, print a version, write the usage to standard error, or create a file;
  - with standard output closed at the start, it may give 0 or 2.
- **C6:** nothing; the number is not normative.
- **C8:**
  - it must refuse an output that is the source by device and inode after links are followed, with status 2, after the phases;
  - so it may not refuse before them as a usage error, and a rejected source still gives 1;
  - it may not compare paths as text alone.
- **C9:**
  - it may not write into a FIFO, socket or device output, as GNU ld and LLVM's lld do, and may not replace it;
  - it may not refuse a link to a regular file or a dangling link.

**Choices a reviewer should question.**
1. **The header gives each of the four its own line**, rather than one line for the group as VTX-023 had. The answers can be accepted separately, and then each changes only its own lines.
2. **The status lines keep "Before acceptance it is not implemented, and no conformance fixture relies on it".** VTX-023 dropped that sentence, but these four change the command, and the sentence stays true after acceptance.
3. **The header says the change "applies the specification text of each of C2, C8 and C9 that is accepted".** This holds at the merge whichever are refused. Before acceptance the texts are all in the specification while the status says `Proposed`, as in VTX-023.
4. **C2's Kind cell and status line name C4's bullet** among the accepted text C2 changes. C4 was accepted after the record was written.
5. **N2 keeps the reason, qualified,** rather than dropping it. The added residual (a link in `/dev` replaced by root where an LSM denies the search) is from memory, not checked.
6. **The Follow-up gained tests** from the cases run here: `--help x`, a reader gone, a socket, `/dev/null` through a link, `ENOTDIR`, `/dev/stdin`, another spelling, and that neither help form creates a file.
7. **C5's sentence was not moved** into 6.1. See "Known limitations", item 1.
8. **"Neither creates a file"** in place of the guardian's "It creates no file", and placed after "Its wording is not normative" so that "Its" still follows the usage.
9. **The fifth shared text says "section 6.1" inside section 6.1**, as the coordinator's wording has it; the O1 text says "this section". Either reads correctly.
10. **The interval paragraph adds a device that root may replace** to the guardian's list for C9, argued from the permissions of `/dev` and not run.
11. **The guardian's optional sentence for C9 is left out**, for the reason in "Second revision", item 6.

## Exact test commands and observed results
**Written before the implementation.** The specification was edited by hand from the record's quotations before `apply.py` existed, and again by hand for the second revision before the script was changed. The script then reproduced it from `main`'s specification, and from `7167ab9`'s, so the two are separate computations. The expected values in `cases.py`, "today" and "after", were typed before its first run:
- "today" comes from what the record says the command does;
- "after" comes from the new sentences.

The same holds for the five cases added for the second revision. Before the first run I made two corrections to the harness, and neither concerns the command: the C2 comparison had included the text of standard error, and my classifier calls `bad.vtx` "reg:source" because it begins `fn main`.

**The build.** `orchestration/capped cargo build --locked -p vertex-cli` in the worktree, debug profile, Rust 1.100.1, at `6c087be` and again at `70796aa`. It printed `Finished` both times. The binary is byte-identical between the two builds (`cmp`), and `git diff 6c087be 70796aa -- tools compiler Cargo.toml Cargo.lock` is empty.

**The texts, second revision.** `orchestration/capped /usr/bin/python3 -I try-024/apply.py <worktree> 7167ab9 64035ae 70796aa` (a scratch directory of the session, not in the repository). It extracts every quoted text, old text and anchor from the record by its headings and quotation marks, now 38 of them, and applies them by the rules of "Applying the texts". It now also checks two things in every subset: that nothing of an answer that is not applied is there (`` `--help` ``, `` `-h` ``, `(C2)`, `(C8)`, `(C9)`, the new rows), and that the five shared texts are there once exactly when C8 or C9 is. It printed:

```text
record at 70796aa: 38 quoted texts, old texts and anchors extracted
identical to the record at 64035ae: 33 of 38; changed: ['C2', 'STEPS', 'C9']; new: ['O7_NEW', 'O7_OLD']
  O7_NEW: 'because the output cannot be written or section 6.1 does not let it replace it,'
  O7_OLD: 'because the output cannot be written,'
  C2: '' -> '. Neither creates a file. If standard output is closed when the compiler starts, the status is 0 or 2'
  STEPS: 'replaces' -> 'acts on'
  C9: '' -> 'for example'
kinds in the specification at 64035ae: 14
rule 4, header at 64035ae: new words 1 and 1, old words 0 and 0
old texts and anchors in the specification at 64035ae, each when first applied:
  O3_REQ: 1
  C3: 1
  C4_WITHOUT: 1
  ROW0_OLD: 1
  C2ROW2_OLD: 1
  O1_OLD: 1
  O2_OLD: 1
  STEPS_ANCHOR: 1
  O7_OLD: 1
  ROW2_OLD: 1
  UMASK: 1
['C2', 'C6', 'C8', 'C9'] on 64035ae in the order of numbers: faults none
  equals the specification at 70796aa: True
  kinds unchanged: True
  all 24 orders: 0 with a fault or a different result
every subset of the four on 64035ae: 16 subsets, 65 runs; runs with a fault 0; subsets ending differently by order 0
all ten units on 7167ab9 in the order of numbers: faults none; equals 70796aa: True
  all 362,880 orders of the nine with text: 0 with a fault or a different result (145.9 s)
  2,000 random orders of the ten, C6 included: 0 with a fault or a different result
if one of the four is refused and the other three accepted, or C8 and C9 both, the lines that differ from HEAD's specification:
  C2 refused: faults none; 4 lines out, 3 lines in
  C6 refused: faults none; 0 lines out, 0 lines in
  C8 refused: faults none; 1 lines out, 0 lines in
  C9 refused: faults none; 1 lines out, 0 lines in
  C8+C9 refused: faults none; 7 lines out, 4 lines in
negative controls (each must be caught):
  C9 as quoted at 64035ae: equals 70796aa: False
  shared texts applied with C8 and again with C9: faults ['O1 old words: occurs 0 times', 'O2 old words: occurs 0 times', 'O7 restatement old words: occurs 0 times']
  C2 without rule 3: faults ['C4 left in its wording without C2', "C4's wording with C2 not there once"]
  all four applied, checked as if C2 and C9 were refused: 6 traces found
  only C2 applied, checked as if C8 were applied: 5 traces found
```

The lines it prints under each refusal are left out here; "If an answer is refused" above says what they are.

**The texts, first revision**, `apply.py <worktree> 7167ab9 02f2741 c0faa7d`: 36 extracted, only C9 changed from `02f2741`. The four answers gave `c0faa7d`'s specification in all 24 orders, and the 65 subset runs had no fault. All 362,880 orders of the nine gave it from `7167ab9`. The three negative controls of that run were caught.

**The command, today against after.** `orchestration/capped /usr/bin/python3 -I try-024/cases.py <copy of the binary> <scratch dir>`, on Linux 7.0.0-43, x86-64, uid 1000. Here `ok.vtx` returns 0, `bad.vtx` has an unknown name, and `same.vtx` is a copy of `ok.vtx`. The second revision ran 65 cases, the first 60. Every "today" agreed with the observation ("65 cases; today as recorded: 65; disagreeing: 0"). In 26 the "after" differs. Two of those are the new "no file created" cases, which differ only in status, as `--help` and `-h` do. In 2 more, standard output closed, today's 2 is one of the outcomes the text allows.

| Answer | Case | Today | After |
| --- | --- | --- | --- |
| C2 | `--help`; `-h`; `-h >file` | 2, nothing on standard output, ``vertex: unknown command `--help` `` (or `` `-h` ``) and the usage | 0, the usage on standard output |
| C2 | `--help` and `-h`: the directory afterwards | 2, no file created | 0, no file created |
| C2 | `--help extra`; `-h extra`; `--help --help`; `--version`; `help`; `-help`; `--HELP`; `'' --help`; `check --help`; `build ok.vtx -o --help` | 2, usage error, nothing on standard output | the same |
| C2 | `--help` and `-h` with standard output a pipe whose reader has gone; `--help` with standard output a file under `ulimit -f 0`, SIGXFSZ ignored (`EFBIG`) | 2 (a usage error) | 2 (the usage cannot be written) |
| C2 | `--help` and `-h` with standard output closed | 2 | 0 or 2 by the text; this command will give 0 |
| C6 | 99 and 100 lines of `@`; 100 unknown names | that many headers, status 1 | the same |
| C6 | 101 and 200 lines of `@`; 101 unknown names | that many headers | 100 headers and one more line |
| C6 | 1,048,576 bytes of `@` | 1,048,576 lines, 69,143,488 bytes of standard error, about 1 s | 101 lines |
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
| C9, the optional sentence | `-o` a 300-byte name (`ENAMETOOLONG`); `-o locked/out`, `locked` of mode 000 (`EACCES`) | 2, no temporary file left | 2 |

The 69,143,488 bytes are the record's figure for the same file at `3d02aeb`, byte for byte.

**Standard output closed.** `orchestration/capped strace -f -e trace=poll,ppoll,openat,write -o closed2.trace /bin/sh -c 'exec 1>&-; exec <vertex> --help'`. The trace shows `poll(...) = 1 ([{fd=1, revents=POLLNVAL}])`, then `openat(AT_FDCWD, "/dev/null", O_RDWR) = 1`, before the command's own code. A first attempt that closed descriptor 1 for `strace` itself is not evidence: `strace` then opened its trace file as descriptor 1, which the poll showed open. `sh -c 'exec >&-; ls --help'`, with the system's `ls` (uutils coreutils 0.10.0, written in Rust), printed status 0, as the reviewer found.

**The kinds.** `orchestration/capped cargo test --locked -p vertex-compiler --lib kinds_match_the_table_in_the_specification_file`, at `c0faa7d` and again before `70796aa`: `test diagnostics::tests::kinds_match_the_table_in_the_specification_file ... ok`.

**`orchestration/checks.sh`**, run as `orchestration/checks.sh > checks.log 2>&1; echo "exit $?"`:
- at `b396113`: exit 0, `pass` for format, lint, test, documentation, task board and harness;
- at `70796aa`, with no uncommitted files: exit 0, the same six, then `revision 70796aa00168fdcf116f2e96ff19ae1dc507642d`. The compiler's unit tests were 395 passed and 1 ignored.

The run on the commit that adds this handoff is in the report to the coordinator.

## Skipped tests and why
- **`/dev/full`.** The brief forbids writing through any path under `/dev` other than `/dev/null`. A write that fails stands in: `EFBIG`, under `ulimit -f 0` with SIGXFSZ ignored, and `EPIPE`, from a pipe whose reader has gone. The record's Follow-up still names `>/dev/full` for the second step's test.
- **`/dev/stdout` and `/dev/stderr` themselves.** A link in the scratch directory to `/proc/self/fd/1` stands in, as in the record.
- **A device node other than `/dev/null`.** Making one needs `CAP_MKNOD`.
- **Anything as root.** Nothing was run as root. The root cases of C9, of the interval paragraph and of N2 are argued, not seen.
- **The sticky-directory `EPERM`**, and the race that "acts on" describes. The first needs a second user. The second needs a process that changes the output between the look and the rename, and the look is not implemented yet.
- **C16 (status 3 before C8's or C9's 2).** It needs the stand-in pipeline of the CLI's tests, which is code; the record's argument is unchanged.
- **No mutation run and no second computation of the command**, since no code changed. The script is the mechanical check of the texts. The cases record the command before the second step.

## Correctness/security review notes
- No new sentence makes a case reachable from a source program panic or recurse. The specification text concerns the command line and the output path only.
- C8 and C9 state their window in words (the line on looking and renaming). Neither claims to be a security boundary.
- During the interval, an accepted C8 does not protect the source, since the command still replaces it until the second pull request merges. "Consequences and risks" says so.
- `cases.py` makes FIFOs, sockets and links only in its scratch directory. Its only path under `/dev` is `/dev/null`, as a link target and as an output; as uid 1000 the build cannot make its temporary file there. It restores mode 755 on the directories it locks before removing them.

## Known limitations and outstanding questions
What the specification, with these texts, still leaves or proposes:
1. **One sentence on standard output** (the reviewer's suggestion on pull request #45). C5's sentence, "`check`, `build` and a usage error write nothing to standard output", and C2's bullet do not contradict each other, so I did not reword either. A possible wording, not made: in 6.1, after C2's bullet, "Nothing else the compiler does writes to standard output"; and from C5's paragraph in 6.2, the sentence on standard output dropped. That changes C5's accepted text, so it needs an acceptance of its own.
2. **`--help` and standard error.** The specification requires an empty standard error for no outcome, and C5 allows other lines. The Follow-up's "nothing on standard error" is this command's choice. The line for VTX-011 says no fixture asserts it.
3. **Looking fails on the output's own name**, not through a link. C9 does not say what then happens, and the guardian's sentence for it is left out (see "Second revision", item 6). In every case found, the temporary file or the rename fails as well, and row 2 gives 2.
4. **The same cause as the closed standard output, in accepted text** (the reviewer's out-of-scope case on pull request #50): `exec 0<&-; vertex check /dev/stdin` exits 1, where a C compiler would report unreadable input. The coordinator tracks it as a task of its own.

Settled in the second revision, and no longer open: a closed standard output for `--help` (C2 says 0 or 2), and section 6.1's "because the output cannot be written" (the fifth shared text).

For the coordinator:
1. The eight lines and three lines of "What the coordinator changes to accept".
2. After acceptance, the report to the owner of C2, C8 and C9, who may overrule them. The guardian asks that it carry its section 1, answer by answer, and name the interval.

## Review findings and resolution
On pull request #50, at `adce2e3`. Both are same-vendor agent reviews, not independent ones. The record's "Review" summarises them. Each was made in `70796aa`:
- **The guardian:** no objection to C6; no objection to C2, C8 and C9 once its corrections are made. Its points:
  - the interval: made in "Consequences and risks" and in the Follow-up's line for VTX-011, and the stale departure under "Question" corrected;
  - O7: made with the fifth shared text, and named in "Supersedes" and "Amendments";
  - "acts on": made;
  - points 3.1 and 3.3: made in C2's bullet;
  - point 3.4: its sentence left out, with the reason;
  - section 4: the handoff corrected below.
- **The reviewer:** changes requested.
  - **F1** (P2, blocks C2): made, by the guardian's sentence, which leaves the case open.
  - **F2** (P3): made as proposed.
  - **F3** (P4): made. The record's lines 17 and 29 now name the pull request and its reports. This handoff's refusal lists name record lines 1113 and 1115 (the reviewer's 1090 and 1092 at `adce2e3`), and its sentence on the board and the README is true of my commits only.
- **The guardian's section 4**, on the handoff: if C9 is refused, C8's option (b) at line 497 points at a refused answer; it is now in the refusal list. The board's `head_sha` and `base_sha` are the coordinator's to update.

From earlier pull requests:
- **N1** (pull request #41, P4): made, in C9's quotation and the specification, and in the record's other statements of the same case.
- **N2** (pull request #41, P4): made, by qualifying the reason, not dropping it.
- **G1** (pull request #45, P4, from the guardian and the reviewer): made, in "Supersedes", and in the heading of "Amendments"' second table.
- **The reviewer's suggestion on pull request #45**, to say the standard-output rule once in 6.1: not made. It is proposed as item 1 above.

## Next ready tasks and blockers
**The second step of VTX-024**, after this pull request merges, implements only the accepted answers, in `tools/cli/`, tests first, each shown to fail without the change. From the record's Follow-up, the tests it owes:
- **C2:**
  - `--help` and `-h`: 0, the usage on standard output, nothing on standard error, no file created;
  - `--help >/dev/full`, and `-h` into a pipe whose reader has gone: 2;
  - `--version`, `check --help`, `--help x` and `-h x`: usage errors;
  - standard output closed: no test, since the text allows 0 or 2;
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

The table of cases above gives what each of these does today. **VTX-011** depends on VTX-024; its fixtures for C2, C8 and C9 wait for the second pull request. **VTX-025** (the file-size limit) depends on VTX-024.

## Owner approval if applicable
None is needed before acceptance. GOVERNANCE.md asks for a report to the owner of each first-row acceptance: C2, C8 and C9, all of which change accepted text. The owner may overrule any of them. C6 is of the second row.
