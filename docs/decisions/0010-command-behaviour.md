# ADR-0010 — Command behaviour: what the specification does not decide, and five changes to what it does
Status: by answer. Each answer has its own status line, so that answers can be accepted one by one.
- C1, C3, C4, C5, C7, C10, C11, C12, C13, C14, C15 and C16: Accepted on 2026-12-09 in pull request #45. Put forward for acceptance by VTX-023, whose change also applies the specification text of C1, C3, C4, C5, C12, C13 and C14.
- C2, C6, C8 and C9 change the command. VTX-024 puts them forward in a pull request of its own, before any code for them is written, and that change also applies the specification text of each of C2, C8 and C9 that is accepted. Its second pull request implements the answers that are accepted. Each has its own line:
  - C2: Accepted on 2026-12-09 in pull request #50.
  - C6: Accepted on 2026-12-09 in pull request #50.
  - C8: Accepted on 2026-12-09 in pull request #50.
  - C9: Accepted on 2026-12-09 in pull request #50.
- C17 records a reading of section 6.3 for a case its words do not name; C18 fills a gap. VTX-024 met them while implementing C8 and C9 and proposed them in its second pull request, #53, which merged with both Proposed. It puts them forward for acceptance in a pull request of their own, after #53 (see "Decision evidence"). For C17's case the command follows section 6.3, which C17 reads; until C18 is accepted, the command follows it as proposed. Each has its own line:
  - C17: Accepted on 2026-12-10 in pull request #54.
  - C18: Accepted on 2026-12-10 in pull request #54.

Date: 2026-12-09 (proposed; revised the same day after the first and the second reviews; twelve answers accepted the same day, in pull request #45, by VTX-023; C2, C6, C8 and C9 put forward the same day by VTX-024 and accepted on 2026-12-09, in pull request #50; C17 and C18 proposed the same day by VTX-024, in pull request #53, which merged on 2026-12-09, and then put forward for acceptance, their lines above saying whether and when they were accepted)
Authors: Claude (Claude Code; implementer agent; tasks VTX-021, VTX-023 and VTX-024)
Reviewers: a Claude specification guardian agent and a Claude reviewer agent. Both are same-vendor agent reviews, not independent ones.
- At `9e47f0e`: the guardian had no objection to merging as Proposed once corrections were made, with first-row acceptance for C2, C3, C8 and C9; the reviewer requested changes, R1 to R7.
- At `d7ed120`: the guardian had no objection to merging as Proposed, with first-row acceptance for C2, C3, C8, C9 and C12; the reviewer approved with suggestions, S1 to S3.
- At `0560e71`, which merged as `9fa4443` with every answer Proposed: the guardian had no objection, with first-row acceptance for C2, C3, C8, C9 and C12; the reviewer approved with suggestions, N1 to N3.
- At `147a98d`, on pull request #45 (VTX-023): the guardian had no objection to accepting the twelve answers and offered two corrections, to C5 and to C12, both taken; the reviewer approved with one suggestion, F1, the same point as the first correction. The head that says Accepted merges only with both agents' confirmation of it, on that pull request.
- At `adce2e3`, on pull request #50 (VTX-024), which puts forward C2, C6, C8 and C9: the guardian had no objection to C6, and none to C2, C8 and C9 once corrections were made; the reviewer requested changes, F1 (blocking C2), F2 and F3. The corrections are in the next revision (see "Review"), and the coordinator then set the four answers to Accepted. The head that says Accepted merges only with both agents' confirmation of it, on that pull request.
- At `a454fab`, on pull request #53 (VTX-024's second step, which implements C2, C6, C8 and C9): the guardian found two cases the specification leaves open and asked for a Proposed second-row answer to each, which became C17 and C18, and had no objection once its corrections were made; the reviewer requested changes, F1 (blocking, the departure from C2 that the guardian also found), F2, F3 and F4. Both are same-vendor agent reviews.
- At `fa8fb9b`, on pull request #53: the guardian had no objection to merging with C17 and C18 Proposed once a clause was added to the interval sentence, and found C18, then answered "the rename decides", not yet acceptable as written, since that answer gave up C8's and C9's guard where the look fails; the coordinator took the guardian's answer (a). The reviewer approved with one suggestion, F5. That approval was not used to merge, since the head moved. Both are same-vendor agent reviews.
- At `7e5b45e`, on pull request #53, which merged as `f9cb929` with C17 and C18 Proposed: the guardian had no objection to merging, and found that C17 leaves the meaning of the language alone as written and that C18 does once one sentence is added; the reviewer approved with one suggestion, F6, and would approve both answers for acceptance once F6 is fixed. Both are same-vendor agent reviews. The sentence, F6 and the guardian's optional fix to C17's status line are made in the change that puts C17 and C18 forward for acceptance (see "Review").

"Review" at the end says what each revision changed for each finding.
Decision authority (owner or delegated agents): the coordinator, under GOVERNANCE.md ("Delegated engineering authority"), by the procedure of `.claude/skills/vertex-rfc/SKILL.md`.
- C2, C3, C8, C9 and C12 change accepted text. They need the first row of that skill's table: a specification guardian's report of what changes for a user, a reviewer agent's approval, and a report to the owner, who may overrule them.
- Every other answer that adds specification text (C1, C4, C5, C13, C14) is accepted the same way.
- The answers that add none (C6, C7, C10, C11, C15, C16, C17, C18) are implementation choices, the second row: a specification guardian's verdict that the answer leaves the meaning of the language alone, and a reviewer agent's approval. C18 is of the second row with the sentence its answer carries, that its status 2 is section 6.3's and that it adds no ground of refusal to section 6.1. Without that sentence the guardian read it as specification text, of the first row (its report on `7e5b45e`).
- The five that change accepted text stay in this record by the coordinator's decision. The procedure is the same as for a separate RFC.

Decision evidence (PR and reviewed SHA):
- The record as proposed: pull request #41, with reports on `9e47f0e`, `d7ed120` and `0560e71`.
- The acceptance of the twelve answers of VTX-023: pull request #45, with reports on `147a98d` and on the head that says Accepted.
- The acceptance of C2, C6, C8 and C9, put forward by VTX-024: pull request #50, with reports on `adce2e3` and on the head that says Accepted.
- C17 and C18 as proposed by VTX-024: pull request #53, with the guardian's reports on `a454fab`, which asked for them, on `fa8fb9b`, which led to C18's answer (a), and on `7e5b45e`, which found C17 acceptable as written and C18 once one sentence is added, and the reviewer's reports on the same three commits, the last of which would approve both for acceptance once its F6 is fixed.
- The acceptance of C17 and C18, put forward by VTX-024 after pull request #53 merged: pull request #54, with both agents' reports on that pull request. The answers' lines in the header and their status lines say whether each was accepted.

Supersedes: none. Each answer amends earlier records, without editing them, once it is accepted and not before:
- the twelve answers that VTX-023 puts forward amend ADR-0006 O6, O7, its rationale ("status 1 whatever `-o` names"), its amendment on escapes and its consequence on status 3, one cell of the table in section 6.2 that ADR-0006 O8 refers to, and the last sentence of ADR-0009 Z4;
- C2, C8 and C9, which VTX-024 puts forward, amend ADR-0006: C2 amends O6, and C8 and C9 each amend O1, O2, O6 and O7. Until C8 or C9 is accepted, O1 and O2 stand as written, and O7 as the twelve accepted answers amend it; until C2, C8 or C9 is accepted, O6 stands as the twelve accepted answers amend it;
- C17 and C18, which VTX-024 proposed in pull request #53 and puts forward for acceptance after it, amend nothing, accepted or not. C18's status 2 is section 6.3's, for a failure to write the output that the operating system reports, and C18 adds no ground of refusal to section 6.1. Its second look is looking under O2 as C8 and C9 amend it.

"Amendments" at the end says which answer amends what, and which amendments are in force.

## Question
What should the `vertex` command do in the cases that VTX-010 and the review of pull request #39 found? The question has two halves:
- Eleven of the sixteen questions are cases that the accepted specification does not decide, or decides already.
- Five are cases where this record proposes to change the accepted text:
  - C2 (`--help`);
  - C3 (operands beginning with `-`);
  - C8 (an output that is the source);
  - C9 (an output that is not a regular file);
  - C12 (a thread that cannot start). It fills a gap for threads, but it also narrows what ADR-0009 Z4 leaves open when the compiler runs out of memory.

When this record was proposed, the command departed from the accepted text in two cases. The first was C3's case: it refuses an operand that begins with `-`, which section 6.1 read literally allowed. The second was the case that C4 is about: `vertex build bad.vtx -o -out` exits 2 while `vertex check bad.vtx` exits 1, against O7 as written ("one exits with status 1 exactly when the other does"). Only C3 and C4 accepted together could make the command conform, and they were accepted together in pull request #45, so it conforms in both. The four answers that change the command open departures of their own, from their acceptance until they are implemented (see "Consequences and risks").

Two more cases, C17 and C18, came up when VTX-024 implemented C8 and C9. C17 records a reading of section 6.3 for a case its words do not name; C18 fills a gap. The second pull request of VTX-024, #53, proposed both, and VTX-024 puts them forward for acceptance after it merged.

## Context
VTX-010 merged `vertex check` and `vertex build` as `c683e7d`. Its handoff, `docs/handoffs/VTX-010-cli.md`, lists where it found the specification silent:
- ten proposed decisions under "Decisions (accepted vs proposed)". This record calls them decision 1 to decision 10, in the handoff's order;
- five gaps under "Gaps in the specification". This record calls them gap 1 to gap 5:
  - gap 1: a standard error that cannot be written;
  - gap 2: escapes in the command's other lines;
  - gap 3: the position of an invalid encoding;
  - gap 4: the umask;
  - gap 5: `build` without `-o` on a rejected source.

The reviewer of that change added finding F2: `build -o` replaces an existing output that is not a regular file. The coordinator's brief for this task added that `--help` exiting with status 2 should be looked at again.

That reviewer ruled each proposed decision acceptable as an implementation choice. Read against the accepted text, decisions 2 and 6 and F2 are not choices in a silence: they are what the text says or a departure from it. The guardian of this record said so, and this revision says so under each answer.

**How it was observed.** The command was built in the task's worktree at `3d02aeb`, whose code is the code merged in `c683e7d`. The build was `orchestration/capped cargo build --locked -p vertex-cli` (debug profile, Rust 1.100.1), on Linux 7.0.0-43, x86-64, running as an ordinary user (uid 1000). Every case was run through `orchestration/capped`, from shell scripts in a scratch directory. The output quoted below is what those runs printed.

The same cases were run on two other compilers on the same host:
- gcc 15.2.0, which links with GNU ld 2.46;
- rustc 1.100.1, the toolchain's binary. A trace shows that it links through `cc -fuse-ld=lld` with its own `rust-lld`.

Go, Zig, Clang and javac are not installed here. What this record says about them comes from memory, is marked so, and is not evidence of the same weight.

### The questions and the answers
The "Kind" column says what an answer does to the accepted text:
- **fills a gap**: the text does not decide the case;
- **decided**: the text already decides it;
- **changes the text**: the answer changes accepted text.

The column "May be followed before acceptance" applies the board's acceptance for VTX-021 at `3aab317`. A proposed answer may be followed before it is accepted only where it fills a case the accepted text does not decide and is what the command already does.

The last column names the task that puts the answer forward for acceptance. VTX-023 puts forward the twelve answers that are what the command already does. VTX-024 puts forward the four that change it.

| # | Question | From | Answer | Kind | Same as VTX-010 | Specification text | May be followed before acceptance | Put forward by |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 1 | Other spellings and orders of the command line | decision 1 | C1: none; the forms' words in their order | fills a gap | yes | yes | yes | VTX-023 |
| 2 | `--help`, `-h`, `--version` | decision 1, the brief | C2: `--help` and `-h` alone give the usage on standard output, status 0, or 2 if it cannot be written; `--version` stays a usage error | changes the text (6.3 rows 0 and 2, O6; C4's bullet in 6.1) | no | yes | **no** | VTX-024 |
| 3 | An operand that begins with `-` | decision 2 | C3: never a path; `-` is not standard input | changes the text (6.1 read literally) | yes | yes | **no** | VTX-023 |
| 4 | A usage error and a rejection: which comes first | gap 5 | C4: the command line is judged first; on a usage error no source is read; O7 is said of the two forms | fills a gap; with C3, reconciles O7 | yes | yes | yes, except where it rests on C3 | VTX-023 |
| 5 | The lines that are not diagnostics | decision 3 | C5: their wording is not normative | fills a gap | yes | yes, with 6 | yes | VTX-023 |
| 6 | Escapes in those lines | gap 2 | C5: escaped as a diagnostic is | fills a gap | yes | yes | yes | VTX-023 |
| 7 | A cap on the number of diagnostics | decision 4 | C6: 100 headers, then one line with the number left out | fills a gap (inside O5); changes the command | no | none | **no** | VTX-024 |
| 8 | An output path that names no file | decision 5 | C7: status 2 after the phases | decided (O7) | yes | none | yes | VTX-023 |
| 9 | An output path that is the source | decision 6 | C8: refused, status 2 after the phases | changes the text (O1, O2, O6, O7) | no | yes | **no** | VTX-024 |
| 10 | An existing output that is not a regular file | F2 | C9: refused when it is neither a regular file nor a symbolic link, or is a symbolic link that leads to one of those (a directory included); a link to a regular file, to nothing or to a target that cannot be examined is replaced | changes the text (O1, O2, O6, O7) | no | yes | **no** | VTX-024 |
| 11 | The temporary file's name | decision 7 | C10: not normative; kept | fills a gap | yes | none | yes | VTX-023 |
| 12 | `sync_all` before the rename | decision 8 | C11: kept | decided (6.3 row 0) | yes | none | yes | VTX-023 |
| 13 | A thread that cannot start | decision 9 | C12: unspecified with memory, time and processes, but never status 0 or 1 when the work cannot be finished; status 3 kept | fills a gap for threads; changes the text for memory (Z4) | yes | yes | **no** fixture | VTX-023 |
| 14 | A standard error that cannot be written | decision 10 | C13: the status is unchanged | fills a gap | yes | yes, with 15 | yes | VTX-023 |
| 15 | The same, as a gap | gap 1 | C13 | fills a gap | yes | yes | yes | VTX-023 |
| 16 | The position of invalid UTF-8 | gap 3 | C14: the first byte after the longest valid prefix | fills a gap (wording) | yes (the lexer, VTX-004) | yes | yes | VTX-023 |
| — | The umask | gap 4 | C15: decided by O3; no new text | decided | yes | none | yes | VTX-023 |
| — | Status 3 from code generation and C8's or C9's status 2: which comes first | the guardian | C16: 3, as today | decided by 6.1's order of steps | yes | none | yes | VTX-023 |
| — | A limit on file size (SIGXFSZ) | the guardian and the reviewer | open; not decided here | open | — | — | — | — (VTX-025, a record of its own) |
| — | The device and inode of the open source cannot be read | VTX-024; the guardian of pull request #53 | C17: the source is unreadable, status 2, before the phases, for both commands | decided by 6.3 on a fair reading; recorded so that it does not rest on one | — (VTX-010 does not read them) | none | yes: the command follows 6.3, as C17 reads it | VTX-024 |
| — | The output path's own entry cannot be examined | the guardians of pull requests #50 and #53 | C18: after a second look at the entry, status 2 after the phases, which is 6.3's for a failure to write the output that the operating system reports, with no new ground of refusal in 6.1; a link whose target cannot be examined is still replaced (C9), and a path that names nothing is created | fills a gap (C9 decides only a target behind a link) | no (VTX-010 does not look; the rename decides) | none | yes, as proposed | VTX-024 |

Notes on the table:
- **Rows 1 to 16 are the task's sixteen questions.** Gaps 1 and 2 are the same questions as decisions 10 and 3, as the handoff of VTX-010 says, so C13 and C5 each answer two rows.
- **The three rows after row 16 came later.** Gap 4 was ruled decided by VTX-010's reviewer. The order of statuses was asked by the guardian of this record. The file-size limit was found by the guardian and the reviewer of this record. It is recorded under "Open question" with its own follow-up.
- **The last two rows came later still**, when VTX-024 implemented C8 and C9. The guardian of pull request #53 asked for a Proposed answer to each, and #53 merged with both Proposed. C18's "yes, as proposed" is the third row of the table in `.claude/skills/vertex-rfc/SKILL.md`: the command may follow a proposed answer to a case met while implementing, and its handoff says so. C17's case is decided by section 6.3 on the reading C17 records, so the command follows section 6.3 itself, as it does for C7, C15 and C16, and not a proposed answer under that third row. As in every row, the column says what was allowed before acceptance.
- **Differences from VTX-010.** C2, C6, C8 and C9 differ from what VTX-010 implemented. None of them changes the command in VTX-021, in VTX-023 or in the first pull request of VTX-024, which puts them forward. VTX-024's second pull request implements those that are accepted.
- **Accepted together, or worded for each case.** Answers may be accepted one by one, with these dependencies:
  - **C3 and C4** must be accepted together. C3 alone leaves `build bad.vtx -o -out` against O7 as written, and C4's sentence on O7 has nothing to reconcile without C3.
  - **C4's text** comes in two wordings, one if C2 is accepted and one if it is not. VTX-023 puts the wording without C2 in the specification, and C2's acceptance replaces it (rule 3 below).
  - **C1's text** holds with or without C2.
  - **C5's list** is an example, so it holds whichever of C6, C8 and C9 are accepted.
  - **C8 and C9** share five pieces of text, applied once if either is accepted.
  - **C2 and C8/C9** each change row 2 of section 6.3, in different words that do not overlap.

### Applying the texts
An answer's specification text is applied in the commit that accepts it, to the specification as it stands then. Answers may be accepted in any order, so these rules hold whatever the order:
1. **The order of new bullets.** New bullets at the same place stand in the order of the answers' numbers.
   - C1, C2, C3 and C4 go directly before "- `-o` is required for `build`; there is no default output name (O3)." With the bullets of C1, C3 and C4 in the specification, C2's goes directly after C1's and directly before C3's.
   - C8 and C9 go directly after "- The output file is created executable, subject to the process umask (O3)."
2. **The texts shared by C8 and C9.** The five shared texts are applied with the first of the two that is accepted, and not again. The fifth, on O7's restatement in section 6.1 ("because the output cannot be written,"), was added by VTX-024 after the reports on pull request #50; it follows the same rule as the other four.
3. **C4's two wordings.** If C2 and C4 are both accepted, C4 ends in its wording with C2, whichever is accepted first. If C2 is accepted after C4, C2's acceptance commit also replaces C4's bullet, worded without C2, by its wording with C2. VTX-023 puts C4's wording without C2 in the specification, so C2's acceptance makes that replacement.
4. **The header.** The specification's header changes once, with the first acceptance that adds text (see "Amendments"). VTX-023 changes it; the acceptance of C2, C8 or C9 does not change it again.
5. **Each old text occurs once.** Every quoted old text and every anchor occurs exactly once in the whole specification at the moment it is applied, in every order of acceptance. Each answer's quotation is long enough for that.

These rules were checked mechanically, by applying the texts to scratch copies of the specification. The checks were:
- every allowed combination of the answers with text, in the order of their numbers and in reverse;
- each old text and anchor found once at the moment it is applied;
- the 14 kinds of section 6.2 unchanged;
- the same specification at the end in both orders.

VTX-023 checked them again, with every text, old text and anchor taken from this record:
- its six units (C1, C3 with C4, C5, C12, C13 and C14), applied to the specification at `7167ab9` in each of their 720 orders, give the specification of its change;
- on that specification, every subset of C2, C6, C8 and C9 applies in each of its orders, 65 in all, with each old text and anchor found once, the 14 kinds unchanged, and one result for each subset whatever the order;
- C2, C8 and C9 applied on top give the same specification as all nine units applied to the specification at `7167ab9`.

VTX-023 changed no quotation of C2, C8 or C9.

VTX-024 changed C9's, by the reviewer's N1 ("for example because"). After the reports on pull request #50 it changed two more and added a fifth shared text: C2's bullet gains two sentences, the line on looking and renaming says "acts on", and O7's restatement in section 6.1 becomes the fifth text that C8 and C9 share. It checked the rules again, with every text, old text and anchor taken from this record:
- of the 38 it extracts, the quotations of C2 and C9 and the line on looking and renaming differ from the record at `64035ae`, and the fifth shared text and its old words are new;
- C2, C6, C8 and C9 applied to the specification at `64035ae`, the same as at `02f2741`, give the specification of its change, in each of their 24 orders, with each old text and anchor found once, the fifth's old words included, and the 14 kinds unchanged;
- every subset of the four applies in each of its orders, 65 runs, with no fault and one result for each subset. In each, C4 is in its wording with C2 exactly when C2 is applied, nothing of an answer that is not applied is there, and the five shared texts are there once exactly when C8 or C9 is;
- all nine units with text, applied to the specification at `7167ab9` in each of their 362,880 orders, give that same specification.

The handoffs of VTX-021, VTX-023 and VTX-024 give the counts.

## Requirements
1. Each case has one outcome where conformance can test it. Where the specification leaves a case open, it says so.
2. The statuses stay the four of section 6.3 for every case the specification decides. Status 1 depends on the source alone.
3. Text from outside the compiler never reaches the terminal unescaped. Section 6.2 already requires this of diagnostics.
4. `build` replaces only what it was asked to replace. That is ADR-0006's requirement that "a failed build never damages a previous good executable", carried to the source file and to files that are not executables at all.
5. A rule can be relaxed later without breaking a command line that works today. This is the direction Z5 takes for the size limit.
6. Each answer can be built with the standard library alone and without `unsafe`, as the compiler must be.

## The answers
Each answer is weighed against the ordered priorities of `PILLARS.md`:
1. security and correctness;
2. performance;
3. developer experience;
4. reliability and maintainability;
5. independence.

The specification text of each answer is quoted exactly, as it would be applied in the commit that accepts the answer. Where a text is placed after the text of another answer that is not accepted, it goes where that other text would have gone.

### C1 — The forms of the command line (question 1)
**Status:** Accepted on 2026-12-09 in pull request #45. First row, since it adds text: a specification guardian's report, a reviewer agent's approval, and a report to the owner, who may overrule it. Put forward by VTX-023, whose change adds its text to section 6.1. Fills a case the accepted text does not decide, and is what the command does.

**Question.** May a v0.1 compiler accept other spellings or orders of the two command lines of section 6.1?

**Today.** These all exit 2. Each writes `vertex: <problem>` and then the two usage lines of 6.1:
- `build -o out ok.vtx`
- `build ok.vtx -oout`
- `build ok.vtx --output out`
- `build ok.vtx -o out -o out2`
- `build ok.vtx -o out extra`
- `check ok.vtx extra`
- `check` alone
- no command, an empty command, or an unknown one (`frob`)

For example, `vertex build -o out ok.vtx` writes ``vertex: `build` takes a source path, then `-o` and an output path``. None of them creates a file.

**Options.**
- **(a) Exactly the two forms; every other spelling is status 2.** This is implemented.
  - Security: no word can be taken for something it is not.
  - Developer experience: someone who types `-o` first sees the usage and retries.
  - Maintainability: one sentence of specification, and conformance can test the refusals.
- **(b) Accept GNU-style options**: `-o` anywhere, `-oFILE`, `--output`, the last `-o` winning.
  - Developer experience: familiar from cc and rustc.
  - Maintainability: every new spelling needs text and tests.
  - A second implementation would have to choose the same set.
- **(c) Leave it open.** No conformance test could say what `vertex build -o out a.vtx` does.

**Evidence.** Section 6.1 shows the two forms and does not say whether another spelling is an error. gcc and rustc accept `-o` before the input; that is what option (b) would copy. `docs/architecture/compiler.md` mentions an "optional `--emit-ir`". It is not normative, but it is a sign that options will come.

**Answer: (a).** Accepting a spelling later breaks nothing that works, but refusing one later would. That is requirement 5. The cost is one retry, with the usage in front of the user.

Same as implemented.

**What would change it:** a decision to add options such as `--emit-ir`. That decision would also have to say how options and operands are told apart (see C3).

**Specification text.** Section 6.1, a new bullet directly before the bullets of C2, C3 and C4 if any of them is there, and directly before "- `-o` is required for `build`; there is no default output name (O3)." otherwise ("Applying the texts", rule 1):

> - In each form the words come in the order shown, and `-o` is the only option and appears only where it is shown: `-o` before the source, `-o` joined to its path as in `-oout`, `--output`, a second `-o` and an extra operand are not of either form (C1).

The bullet says what each form contains and does not call the two forms the whole command line, so it holds with or without C2.

### C2 — `--help`, `-h` and `--version` (question 2)
**Status:** Accepted on 2026-12-09 in pull request #50. First row, with a report to the owner, who may overrule it. Put forward by VTX-024, whose change adds its text to sections 6.1 and 6.3 and puts C4's bullet in its wording with C2 (rule 3). **Changes accepted text**: rows 0 and 2 of 6.3, which restate ADR-0006 O6, and C4's bullet in 6.1. Under the accepted text `vertex --help` is of neither form, so C4's wording without C2 makes it a usage error, and status 0 means "the source passed the four phases", so status 2 is the only reading. It also changes the command, which as VTX-010 merged it gives status 2. Before acceptance it is not implemented, and no conformance fixture relies on it; VTX-024's second pull request implements it once it is accepted.

**Question.** Should `--help`, `-h` and `--version` stay usage errors with status 2 in v0.1?

**Today.** `vertex --help`, `vertex -h`, `vertex --version` and `vertex help` each exit 2. Standard output is empty, and standard error has three lines:

```text
vertex: unknown command `--help`
usage: vertex build <source> -o <output>
       vertex check <source>
```

`vertex check --help` exits 2 with ``vertex: `--help` is not a path here: write `./--help` for a file whose name begins with `-` ``.

**Options.**
- **(a) All three stay usage errors.** This is implemented.
  - Nothing to specify.
  - The command never writes standard output.
  - Developer experience: a request for help is answered with a failure status, on standard error, so `vertex --help | less` shows nothing.
- **(b) `--help` and `-h` as the only argument: the usage on standard output, status 0. `--version` stays a usage error.**
  - Developer experience: the convention every user brings.
  - Maintainability: one more form, and standard output is used for the first time.
  - Security and correctness: no effect.
  - Performance: no effect.
- **(c) As (b), and `--version` writes a version line, status 0.**
  - ROADMAP.md says "Versioning and compatibility guarantees require their own accepted ADR", and there is none.
  - A version line states a version, and what a version of Vertex is has not been decided. The workspace's `0.1.0` in `Cargo.toml` was never decided as one.
  - Printing the language version, "v0.1", identifies no build.
  - Printing the git revision needs a build script that runs `git`, which affects reproducible builds.
- **(d) Also `vertex help` and `--help` after a command word.** More forms for no need that has been shown.

**What help does when the usage cannot be written** (the reviewer's R5). The usage is the whole product of `vertex --help`: there is no source and no executable for the status to report on. So C13's reason, that the status describes the source and not the terminal, does not carry over. There are two choices:
- status 0 whatever happens to the text;
- status 2, as an I/O error, when it cannot be written.

Observed here, with `>/dev/full`:
- `gcc --help` exits 0;
- rustc's `--help` exits 1;
- `ls --help` and `cat --help` exit 1 with "No space left on device (os error 28)". These are the system's `ls` and `cat`, which here are uutils coreutils 0.10.0, the Rust rewrite (`ls --version`, `cat --version`), not GNU's. From memory, not checked here: GNU's `ls` and `cat` also exit with a failure status when they cannot write their help.

With `| head -1` all of them exit 0 even under `pipefail`, because two lines fit in a pipe's buffer before the reader goes. So a reader that leaves early is no reason to ignore the failure: in practice it does not cause one.

**Answer: (b), with status 2 when the usage cannot be written.**
- Developer experience is the only priority that tells (a) and (b) apart, and it favours (b). The cost is three sentences and a few tests.
- The status for a failed write follows the majority observed here and puts the failure under row 2's meaning, an I/O error.
- `--version` waits for the versioning ADR that ROADMAP.md requires.
- `-h` is accepted because nothing else in the command could claim it (C3 reserves every word that begins with `-`).
- `--help` and `-h` create no file. Nothing in them would, and saying so closes the case for another compiler (the guardian, pull request #50).

**Standard output closed when the compiler starts** (the reviewer's F1 and the guardian, pull request #50). Here the text leaves the status open, 0 or 2, and says so, for these reasons:
- A program built on Rust's standard library never sees a closed standard output. Before `main`, the runtime finds descriptor 1 closed and opens `/dev/null` there. Traced for this command: `poll` reports `POLLNVAL` on descriptor 1, and `openat("/dev/null", O_RDWR)` returns 1. The usage is then written into `/dev/null`, and the status is 0.
- Safe code cannot tell this from `>/dev/null`, or from a parent that gives it `/dev/null` opened for reading and writing, as Python's `subprocess.DEVNULL` does. Telling them apart would need `unsafe` or a crate, which requirement 6 forbids.
- A compiler written in C gets `EBADF` from its write and, by this answer, gives 2. The system's `ls`, uutils coreutils 0.10.0, which is written in Rust, exits 0 (`sh -c 'exec >&-; ls --help'`, the reviewer's run, repeated here).
- Deciding 0 would make a C compiler ignore a failed write. Deciding 2 would make this command break requirement 6. Both are worse than saying the case is open.

Different from VTX-010. **What a user would see change:**
- `vertex --help` and `vertex -h` would exit 0 and write the usage to standard output, with no `vertex: unknown command` line.
- `vertex --help >/dev/full` would exit 2.
- With standard output closed, this command would exit 0, since the usage goes to the runtime's `/dev/null`. Today it exits 2, as a usage error.
- `--version` and `vertex check --help` would stay as they are today.

Follow-up: see "Follow-up", once accepted.

**What would change it:**
- An accepted ADR on versioning. `--version` then joins `--help`, with one line on standard output.
- A decision that the command writes nothing to standard output, ever. Then the question is reopened.

**Specification text.**
- Section 6.1, a new bullet after C1's if it is there, before the bullets of C3 and C4 if they are there, and directly before "- `-o` is required for `build`; …" otherwise (rule 1). With the bullets of C1, C3 and C4 in the specification, that is directly after C1's and directly before C3's:

  > - `vertex --help` and `vertex -h`, each as the only argument, write a usage that shows the two forms to standard output and exit with status 0, or with status 2 if the usage cannot be written. Its wording is not normative. Neither creates a file. If standard output is closed when the compiler starts, the status is 0 or 2 (C2).
- Section 6.3, row 0. The old words "success: the source passed the four phases and, for `build`, the output was written" become:

  > success: the source passed the four phases and, for `build`, the output was written; or the command line was `vertex --help` or `vertex -h` and the usage was written
- Section 6.3, row 2. The old words "bad arguments or unreadable input and," become:

  > bad arguments or unreadable input, the usage of `--help` or `-h` when it cannot be written, and,
- If C4 was accepted before C2, section 6.1: C4's bullet in its wording without C2 is replaced by its wording with C2, both quoted under C4 (rule 3). VTX-023 puts C4's bullet in the specification in its wording without C2, so C2's acceptance makes this replacement.

### C3 — Operands that begin with `-` (question 3)
**Status:** Accepted on 2026-12-09 in pull request #45. First row, with a report to the owner, who may overrule it, and **together with C4**. Put forward by VTX-023, whose change adds its text to section 6.1. **Changes accepted text**: section 6.1 read literally, under which `check -x.vtx` is an instance of `check <source>` and `check -` checks a file named `-`. The command already refuses them, as this answer says, so nothing is to be implemented.

**Question.** Should an operand that begins with `-` be a usage error, a path, or, for `-`, standard input or standard output?

**Today.** These all exit 2 with ``vertex: `<arg>` is not a path here: write `./<arg>` for a file whose name begins with `-` `` and the usage:
- `check -`
- `check --`
- `check -x.vtx`
- `build ok.vtx -o -`
- `build ok.vtx -o -out`
- `build -x.vtx -o out1`

`check ./-x.vtx` exits 0, and `build ok.vtx -o ./-out` exits 0 and writes `-out`. `check /dev/stdin` reads standard input: with `ok.vtx` on standard input it exits 0.

**Options.**
- **(a) Never a path; `-` has no meaning. This is implemented.**
  - Security: a file named `-o` or `--help`, planted where someone runs `vertex check *`, is an error and never an option.
  - Requirement 5: every word that begins with `-` stays free for options, `--help` included (C2).
  - Developer experience: `./-x.vtx` for the rare file that needs it.
- **(b) `-` means standard input as the source, and standard output as the output.**
  - On Linux, the only target, `/dev/stdin` already gives the first.
  - Standard output as the output cannot follow O1 and O2: a stream cannot be renamed over, so the atomic replacement and the guarantee about the output path would not hold.
  - A diagnostic's `<path>` would need a name for standard input.
- **(c) Any operand is a path, as the accepted text says.**
  - Correct today.
  - When the first option arrives, `vertex check -x.vtx` changes meaning, which breaks requirement 5.
- **(d) Accept `--` to end the options.** It needs (b) or (c) to have something to end, and it adds a form.

**Evidence.** Observed here:
- `gcc -weird.c` is an "unrecognized command-line option" and exits 1. gcc does not accept `--` either (`gcc -- -weird.c` reports `--` itself as unrecognized). `gcc ./-weird.c` works.
- `gcc -x c -` and `rustc -` read standard input.
- `gcc ok.c -o -` creates a file named `-`, so in gcc `-` means standard output only for some outputs.

From memory, not checked here: the POSIX utility syntax guidelines let `-` mean standard input, or standard output when the context makes it clear (guideline 13), and make `--` end the options (guideline 10). Both are "should", not "shall".

**Answer: (a)**, made part of the specification. Same as implemented.

The text's last sentence, on naming such a file with a directory part, states a consequence for the reader. The command's own advice line ("write `./<arg>` …") is wording and is not specified.

If C3 is not accepted, the command departs from the accepted text and must change to (c). That would be a follow-up of its own (see "Follow-up").

**What would change it:** a need to compile from a pipe on a system without `/dev/stdin`, which v0.1 does not target. That would give `-` the meaning of standard input as the source only.

**Specification text.** Section 6.1, a new bullet after those of C1 and C2 that are there, before C4's if it is there, and directly before "- `-o` is required for `build`; …" otherwise (rule 1):

> - An operand that begins with `-` is not a path, so a command line with one is of neither form, and `-` does not stand for standard input or standard output. A file whose name begins with `-` is named with a directory part, as in `./-x.vtx` (C3).

### C4 — A usage error comes before everything else (question 4)
**Status:** Accepted on 2026-12-09 in pull request #45. First row, since it adds text, and **together with C3**. Put forward by VTX-023, whose change adds its text to section 6.1 in its wording without C2. Fills a case the accepted text does not decide (gap 5), and is what the command does. With C3, it reconciles the command with O7: `build bad.vtx -o -out` exits 2 while `check bad.vtx` exits 1, and it is not a command line of the two forms.

**Question.** When a command line is of neither form and names a source that would be rejected, is the status 2 or 1? Should the order "usage error before reading the source" be stated?

**Today.** No source is read, and `vertex check bad.vtx` exits 1. The command line is judged first:
- `vertex build bad.vtx`, without `-o`, exits 2 with the usage.
- `vertex build missing.vtx` also exits 2 with the usage, not with an error about the missing file.
- `vertex build bad.vtx -o -out` exits 2 with C3's line.

**Options.**
- **(a) The command line first: status 2, no source read.** This is implemented.
- **(b) Run the phases when the source can be found, and report the usage error only after they pass.**
  - Correctness: the status of a malformed command line would depend on a file's contents.
  - There is no `build` to compare with `check` when the line is not a `build` line.
  - It needs rules for which malformed lines still name a source.
- **(c) Leave the order open.** Two conforming compilers could then give 1 and 2 for `vertex build bad.vtx`.

**Evidence.** Section 6.1 says "Both commands first run the four phases", which presupposes a command.

O7 says that "one exits with status 1 exactly when the other does", and ADR-0006's rationale says "a rejected program gives status 1 whatever `-o` names". `build bad.vtx -o -out` against `check bad.vtx`, 2 against 1, breaks both as written. Only the scope sentence below, with C3, makes that pair conform.

Observed here: `gcc --bogus missing.c` reports only the unrecognized option, and `rustc --bogus missing.rs` reports only "Unrecognized option". Neither looks at the input.

**Should it be stated?** Yes. The order decides a status that conformance can test (`vertex build bad.vtx` gives 2), and the scope sentence is needed anyway to reconcile C3 with O7.

**Answer: (a)**, stated. Same as implemented.

**What would change it:** an option whose value can only be judged with the source in hand. No such option exists.

**Specification text.** Section 6.1, a new bullet after those of C1, C2 and C3 that are there, directly before "- `-o` is required for `build`; …" (rule 1). If C2 is accepted before C4 or with it:

> - Every command line that is neither of the two forms nor `vertex --help` or `vertex -h` is a usage error, with status 2 of section 6.3. On a usage error the compiler reads no source and creates no file, so `vertex build bad.vtx`, without `-o`, exits with status 2 whatever `bad.vtx` contains. What this section and section 6.3 say of `check` and `build`, O7 included, is said of command lines of the two forms (C4).

If C2 is not accepted, or not yet:

> - Every command line of neither form is a usage error, with status 2 of section 6.3. On a usage error the compiler reads no source and creates no file, so `vertex build bad.vtx`, without `-o`, exits with status 2 whatever `bad.vtx` contains. What this section and section 6.3 say of `check` and `build`, O7 included, is said of command lines of the two forms (C4).

If C2 is accepted after C4, C2's acceptance commit replaces the second wording by the first (rule 3). Left as it is, the second wording would make `vertex --help` a usage error, against C2. VTX-023 puts the second wording in the specification, and the change of VTX-024 that puts C2 forward replaces it by the first.

### C5 — The lines that are not diagnostics (questions 5 and 6)
**Status:** Accepted on 2026-12-09 in pull request #45. First row, since it adds text. Put forward by VTX-023, whose change adds its text to section 6.2. Fills a case the accepted text does not decide, and is what the command does. **Amended since acceptance** by RFC-0005, Q2: with status 0, `check` and `build` write nothing to standard error. C5's text below is as it was accepted, and is not edited.

**Question.** Is the form of the command's other lines normative? Should the escapes of section 6.2 be specified for them? The other lines are those for a usage error, an unreadable source, an unwritable output and an internal error.

**Today.** Every line goes to standard error, in these forms:
- a usage error: `vertex: <problem>` and the two usage lines;
- an unreadable source: `vertex: <path>: cannot read the source: <reason>`;
- an unwritable output: `vertex: <path>: cannot write the output: <reason>`;
- an internal error: `vertex: internal error: <text>`.

Paths and quoted arguments are escaped as a header's `<path>`. Reasons and texts are escaped as a `<message>`, so a backslash is kept. Observed:
- `vertex: missing.vtx: cannot read the source: No such file or directory (os error 2)`;
- `vertex: : cannot write the output: the output path names no file`.

The tests of VTX-010 cover line feeds, ESC, U+202E and invalid UTF-8 in paths, and 400 random names.

**Options.**
- **(a) The escapes are normative for every line; the wording and the form are not.**
  - Security: a path in an I/O line is the same untrusted text as a path in a header. Without the escapes, a path that contains a line feed could forge a diagnostic header on the next line, and a path could carry a terminal escape sequence.
  - Maintainability: one paragraph, and the existing rules apply.
- **(b) Also make the forms normative** (`vertex: ` and the phrases).
  - Tests and tools would gain little: the status already tells a usage or I/O error (2) from an internal error (3).
  - It freezes wording, which O4 deliberately left free for diagnostics.
- **(c) Leave it open.** A conforming compiler could write a raw path in an I/O line. That undoes what the amendment to O4 achieved.

**Evidence.**
- The specification's own reason for escaping, in 6.2: "A source path and a source file are untrusted text, and a diagnostic is read on a terminal." This holds for every line that quotes a path, an argument or an operating system's message.
- ADR-0006's amendment on escapes: "Diagnostics for programs to read would be a separate, structured output." The other lines are no more for programs to parse than headers are.

**Answer: (a).** The list in the text is an example, not a closed list, so it also covers C6's closing line and the lines of C8 and C9, whichever of those are accepted. Usage-error lines come from a command line of neither form, which is neither `check` nor `build`, so the text speaks of "the compiler", not of the two commands.

For the same reason, the sentence on standard output names a usage error beside `check` and `build`. Without it, nothing would say whether a usage error may write there (the reviewer's F1 and the guardian, pull request #45). It holds with C2: `vertex --help` and `vertex -h` are a command line of their own and not a usage error, by C4's wording with C2, so C2's usage on standard output is not covered by this sentence.

Same as implemented, since every line is already escaped this way, and no line goes to standard output.

**What would change it:** a structured output for tools, which would have its own rules.

**Specification text.** Section 6.2, "Escapes in a diagnostic". A new paragraph goes after "Text in a right-to-left script is still laid out by the terminal's own bidirectional rules." and before the table of kinds:

> The compiler's other lines are escaped the same way (C5). `check`, `build` and a usage error write nothing to standard output. Every line the compiler writes to standard error that is not part of a diagnostic, such as one that reports a usage error, a source that cannot be read, an output that cannot be written or an internal error, has wording that is not normative, and is escaped: a path or other command-line argument that it quotes by the three rules for `<path>`, and the rest of its text by the rule for `<message>`, so that each is one line.

The paragraph adds no table row beginning with `` | ` ``. The test that holds the table of kinds equal to the compiler's list (`compiler/diagnostics/tests.rs`, `kinds_match_the_table_in_the_specification_file`) reads exactly those rows, so it is unaffected. No kind is added.

### C6 — The number of diagnostics (question 7)
**Status:** Accepted on 2026-12-09 in pull request #50. Second row: no specification text. Put forward by VTX-024. Fills a case inside O5 ("it may report more"), and changes the command, which as VTX-010 merged it writes every diagnostic of the failing phase. VTX-024's second pull request implements it once it is accepted.

C6 changes the command's behaviour, so it **waits for acceptance**: it is not implemented, and no conformance fixture relies on it, until it is accepted. That is the board's acceptance for this task at `3aab317`: "An answer that changes accepted text or the command's behaviour is neither implemented nor relied on by a conformance fixture until it is accepted". The board is the coordinator's own, later rule, and it governs.

**Question.** Should the number of diagnostics the command writes be capped?

**Today.** Every diagnostic of the failing phase is written.
- `vertex check` on 1,048,576 bytes of `@`, at `3d02aeb`, debug build: status 1, 1,048,576 header lines, 69,143,488 bytes of standard error, 1.11 s, 117,844 KiB peak (GNU `time`). That is 65.9 bytes of standard error for each byte of source, with the 8-byte path `at1m.vtx`. Each header also repeats the path, so a longer path gives more.
- At the 16 MiB limit, the handoff of VTX-010 measured 16,777,216 lines, 5.29 s and 1,852,844 KiB (1.77 GiB) peak with the release build. By scaling the bytes above, that is about 1.1 GB of standard error. That figure is not measured.

**Options.**
- **(a) No cap.** This is implemented.
  - Security: a hostile source of 16 MiB makes about 1.1 GB of log, bounded only by Z1 and the length of the path.
  - Developer experience: on a terminal the first error, the one O5 requires and the one to fix first, scrolls away under the rest.
- **(b) A cap in the command:** at most 100 header lines, then one line saying how many more the phase found, for example `vertex: 1048476 more errors not shown`.
  - Security: the number of lines is bounded whatever the source.
  - The bytes are not bounded the same way. A message quotes an unknown name whole: 200 headers of a 1,000-byte name made 210,784 bytes, measured. So 100 headers carry about the length of the names they quote plus a constant for each.
  - Correctness: O5 requires only the first error, so a cap is within "it may report more". O7 still holds, since both commands write through the same function.
  - Performance: less writing. Memory is unchanged, since the phases still collect every diagnostic: 1.77 GiB at the limit, below what ADR-0009 accepts for a build.
  - Developer experience: a user who wants every error cannot have them. A later option could give them.
- **(c) A cap in the specification.** Every implementation would write the same number of headers. Nothing needs that, since tests read only the first header.
- **(d) Report only the first error.** O5's minimum. It throws away the help a second error gives, for example in a file with two misspelt names.

**Evidence.**
- Observed here: gcc 15.2.0 and rustc 1.100.1 have no cap. Both reported all 5,000 errors of a function with 5,000 distinct unknown names, and rustc ended with "aborting due to 5000 previous errors".
- From memory, not checked here: Clang stops after 20 errors by default (`-ferror-limit`), javac after 100 (`-Xmaxerrs`), and Go's compiler after 10 unless given `-e`.
- So compilers disagree, and the evidence from practice is thin. The case for a cap rests on the measured output volume and on the first error being the one that matters.

**Answer: (b), with 100 as the cap.**
- The number is a judgment between Clang's and Go's small caps and no cap at all. It is not normative, and nothing in the specification changes.
- The closing line is a line of C5: escaped, with wording that is not normative.

Different from VTX-010. **What a user would see change:** a source whose failing phase finds more than 100 errors would give 100 header lines and one more line with the number left out. The first header and the status would be the same, and so would every source with 100 errors or fewer.

**What would change it:**
- Users who need every error, which would argue for an option rather than no cap.
- A measurement showing that the volume is not a problem where logs are kept.

**Specification text.** None. O5 already allows any number from one to all.

### C7 — An output path that names no file (question 8)
**Status:** Accepted on 2026-12-09 in pull request #45. Second row: no specification text. Put forward by VTX-023. The accepted text already decides the case (O7), and the command does what it says.

**Question.** Is an output path that names no file a usage error ("bad arguments") or "an output that cannot be written"? Such paths are `""`, `.`, `x/..`, `x/.` and `out/`. The status is 2 either way; only the time of the report differs.

**Today.** Status 2, after the phases, and nothing is created. Observed:
- `build ok.vtx -o ''` → `vertex: : cannot write the output: the output path names no file`.
- `-o .` and `-o sub/..` give the same reason.
- `-o sub/.` gives `Device or resource busy (os error 16)`, from `rename`.
- `-o out/` gives `Not a directory (os error 20)`, also from `rename`.
- With a rejected source, `build bad.vtx -o ''` exits 1 with the diagnostic.

The handoff of VTX-010 lists `x/.` and `out/` among the paths reported as naming no file. They have the same status and the same timing, but the operating system's reason, not that sentence.

**Answer.** The specification already decides it. O7 says that until the phases pass, `build` "reports no error about the output path". An output path that names no file is an error about the output path, so it is reported after the phases, as an output that cannot be written. That is how VTX-010 implemented it.

C3 is not an exception to this. C3 judges the shape of a word on the command line, the same way for both operands, before anything else (C4). Everything about what an operand names, the empty path included, is a matter for the file system, and for the output only after the phases.

Same as implemented.

**What would change it:** an option that makes the output path optional, such as a default output name. That would undo O3.

**Specification text.** None.

### C8 — An output path that is the source (question 9)
**Status:** Accepted on 2026-12-09 in pull request #50. First row, with a report to the owner, who may overrule it. Put forward by VTX-024, whose change adds its text to section 6.1, and the five texts it shares with C9 to sections 6.1 and 6.3. **Changes accepted text**: O1, "An existing file is replaced", and with it O2, row 2 of 6.3, which restates O6, and the sentence of 6.1 that restates O7. It also changes the command, which as VTX-010 merged it replaces the source. Before acceptance it is not implemented, and no conformance fixture relies on it; VTX-024's second pull request implements it once it is accepted.

**Question.** Should `build` refuse an output path that names the source file?

**Today.** O1 allows it. Observed:
- `vertex build same.vtx -o same.vtx` exits 0, and the source has been replaced by the executable (`file same.vtx`: "ELF 64-bit LSB executable"). The source was read first, and the rename then replaced it.
- With a rejected source, the exit is 1 and nothing is touched (O7).

**Options.**
- **(a) Allow it.** This is implemented, and it is what O1 says. A typing mistake destroys the user's source whenever the source is valid. That is a loss of data the user did not ask for, and requirement 4 forbids it.
- **(b) Refuse it, with status 2 after the phases**, when the output path names the file the source was read from: the same device and inode, after symbolic links are followed, as `test -ef` compares two files.
  - This covers `a.vtx` and `./a.vtx`, a symbolic link in either direction, and `/dev/stdin` when standard input is the source file.
  - It also refuses a hard link to the source and an output that is a symbolic link to the source. Replacing either would not lose the source: the rename replaces only that name or that link, and the source keeps its own name. Refusing them is the conservative side, and it keeps the rule the one that `test -ef` states.
  - When what the output path names cannot be examined, for example because of a loop of links or a directory on the way that may not be searched, the `stat` fails, and the output is not known to be the source. C8 then does not refuse, and C9 says what happens: the link is replaced. Nothing is lost, since the rename replaces only the link.
- **(c) Compare the paths as text.** This misses `./a.vtx` and symbolic links.
- **(d) Refuse it before the phases, as a usage error.** It is an error about the output path, which O7 places after the phases.

**Evidence.**
- Observed here: gcc exits 1 with "input file 'same.c' is the same as output file". rustc exits 1 with 'the input file "same.rs" would be overwritten by the generated executable'.
- Both refuse `./a.c` against `a.c`, and a symbolic link in either direction.
- Both allow a hard link. They replaced its name and kept the source.
- Both check before compiling. Vertex cannot, by O7, and nothing is lost by checking after.

**Cost of the check.**
- One `fstat` of the open source, through `File::metadata`, kept from when it is read, and one `stat` of the output path, through `fs::metadata`, just before the rename. Both are in the standard library. The device and inode come from `std::os::unix::fs::MetadataExt`, without `unsafe` (requirement 6).
- The `stat` and the rename are two steps. Between them another process can change what the output path names. C9 discusses that window; the same reasoning holds here.
- The same `stat` gives C9 what (b′) needs.

**Answer: (b).** Different from VTX-010. **What a user would see change:**
- `vertex build a.vtx -o a.vtx`, the same through `./`, a hard link or a symbolic link either way, would exit 2 with a line such as `vertex: a.vtx: cannot write the output: it is the source file` (wording not normative).
- The source would be kept.
- A rejected source would still exit 1.

Follow-up: see "Follow-up", once accepted.

**What would change it:** a use for compiling a file over itself. None is known.

**Specification text.** The changes in the following list are shared with C9. Apply each **once if C8 or C9 is accepted**:
- Section 6.1, the O1 bullet. The old words "An existing file is replaced (O1)." become:

  > An existing file is replaced, except where this section says otherwise below (O1).
- Section 6.1, the O2 bullet. The old words "`build` performs no operation on the output path other than that rename." become:

  > `build` performs no operation on the output path other than looking at what it names and that rename.
- Section 6.1, a new line directly after "It does not cover a system crash or a power failure.", which ends the paragraph on the guarantee about the output path:

  > Looking and renaming are two steps, and nothing makes them one: if another process changes what the output path names between them, the rename acts on whatever is there then. So the checks above of what the output path names guard against a mistake on the command line, not against a process that can write the destination directory, which could replace or remove the output path itself.

  "Acts on" is the guardian's, on pull request #50. The rename does not always replace what appears in the window: a directory, or another user's entry in a sticky directory, makes it fail with status 2 (see C9's race).
- Section 6.1, the sentence that restates O7 on `build` after a clean `check`. The old words "because the output cannot be written," become:

  > because the output cannot be written or section 6.1 does not let it replace it,

  O7 lists "status 2 for an output that cannot be written", and section 6.1 restates it. Without this text, row 2 would give an output that `build` may not replace as a case of its own while 6.1 named only the first (the reviewer's F2 and the guardian, pull request #50).
- Section 6.3, row 2. The old words "for `build` only, an output that cannot be written" become:

  > for `build` only, an output that cannot be written or that section 6.1 does not let it replace

  The shorter "an output that cannot be written" would not do: it also occurs in C5's paragraph, which VTX-023 puts in section 6.2.

C8's own text goes in section 6.1, as a new bullet directly after "- The output file is created executable, subject to the process umask (O3)." and before C9's if it is there (rule 1):

> - `build` does not replace the source. If, when it looks just before the rename, the output path names the file the source was read from, the same device and inode after symbolic links are followed, it exits with status 2 after the four phases, and the source is as it was. This includes a hard link or a symbolic link to the source (C8).

### C9 — An existing output that is not a regular file (question 10)
**Status:** Accepted on 2026-12-09 in pull request #50. First row, with a report to the owner, who may overrule it. Put forward by VTX-024, whose change adds its text to section 6.1, and the five texts it shares with C8 to sections 6.1 and 6.3. **Changes accepted text**: O1, "An existing file is replaced", which the reviewer of VTX-010 read as covering a FIFO ("It is what O1 and O2 say"), and with it O2, row 2 of 6.3 (O6), and the sentence of 6.1 that restates O7. It also changes the command, which as VTX-010 merged it replaces whatever the output path names except a directory. Before acceptance it is not implemented, and no conformance fixture relies on it; VTX-024's second pull request implements it once it is accepted.

**Question.** Should `build` refuse to replace an existing output that is not a regular file, such as a FIFO, a socket, a device node, or a symbolic link to one? What does that cost in a race between the check and the rename?

**Today.** O1 says "An existing file is replaced". Observed:
- **A FIFO:** `build ok.vtx -o out.fifo` exits 0, and `out.fifo` is now a regular executable that exits 120.
- **Links:** with symbolic links `lf` to a FIFO, `ln` to `/dev/null`, `lr` to a regular file and `ld` to nothing, each `build -o <link>` exits 0. Each link is replaced by a regular executable, the FIFO and the regular file are kept, and nothing is created where `ld` pointed.
- **A link to standard output:** a link to `/proc/self/fd/1` (which is what `/dev/stdout` is here) with standard output redirected to a regular file is also replaced by a regular file.
- **More links, rerun for the second reviews:** a link to a directory, a link to an empty regular file, a loop of links (`out -> out`), and a link through a directory with mode 000. Each `build -o <link>` exits 0, and the link is replaced by a regular file. The directory, the empty file and the file behind the unsearchable directory are kept.
- **A directory:** `-o d` exits 2 with `Is a directory (os error 21)`, from `rename`.
- **`/dev/null` itself:** as an ordinary user, `-o /dev/null` exits 2 with `Permission denied (os error 13)`, because the temporary file cannot be made in `/dev`.

As root the temporary file can be made: `/dev` here is a `devtmpfs` owned by root with mode 755. The rename would then replace the device node `/dev/null` with a regular file, for every process on the machine, until `/dev` is repopulated. The same holds for a link in `/dev` such as `/dev/stdout` or `/dev/stderr`.

**Not run**: nothing here runs as root. This follows from the trace of a build, which makes the temporary file with `O_CREAT|O_EXCL` in the destination directory, `fsync`s it and calls `rename`, and from the permissions of `/dev`.

**Options.**
- **(a) Replace whatever is there except a directory.** This is implemented, and it is what O1 says.
  - Simple, and O2's guarantee is exactly as written.
  - Security and correctness: as root, `-o /dev/null`, a common way to throw output away, breaks the machine's `/dev/null`, and `-o /dev/stdout` breaks that link. A FIFO or socket someone made on purpose disappears.
- **(b) Refuse, with status 2 after the phases, an existing output that is neither a regular file nor a symbolic link.**
  - The check is an `lstat` (`fs::symlink_metadata`) just before the rename.
  - Every symbolic link is still replaced, the link and not its target.
  - This was the first revision's answer. It judges a link by the link, while both compilers judge it by what it names (below). It still lets root replace `/dev/stdout`, `/dev/stderr` or any other link in `/dev`.
- **(b′) As (b), and also refuse a symbolic link that, followed, leads to something other than a regular file, a directory included.**
  - The `stat` that C8 already makes, which follows links, answers this with no other system call. Without C8 it is one `stat`.
  - A symbolic link to a regular file is replaced, the link itself and not its target, and so is a link to nothing.
  - **A link whose target cannot be examined.** Following it fails, for example with `ELOOP` (a loop), `EACCES` (a directory on the way that may not be searched) or `ENOTDIR` (a regular file on the way, as in `out -> ok.vtx/x`), so it is neither known to lead to a regular file nor known to lead to nothing. (b′) treats it as it treats a link to nothing: it is replaced, as today, whatever the reason the `stat` fails. Three reasons:
    - The rename replaces the link and never touches what it names.
    - A loop names nothing.
    - Under ordinary permission checks, `EACCES` on the way does not arise for root, who may search any directory. So it cannot hide a device in `/dev` from the one user who could damage one. Where something other than the file modes decides, root can meet `EACCES` (from memory, not checked here: SELinux or AppArmor, an NFS export that squashes root, another user's FUSE mount). There only the first reason holds: the device is not touched, but a link in `/dev` whose target root may not examine is replaced, the same kind of residual as the one (b′) accepts below for `/dev/stdout`.

    Refusing it instead would agree with GNU ld, which fails on both (below). It would protect nothing, and it would break a command line that works today (requirement 5).
  - Security and correctness: a device, a FIFO or a socket, directly or through a link, is never replaced or written by mistake.
  - Developer experience: `-o /dev/null` gives status 2 for everyone. It gives 2 today for every user but root, so only root sees a change.
  - **What (b′) still misses:** a link whose target is a regular file at that moment. The case that matters is `/dev/stdout`, a link to `/proc/self/fd/1`, when the command's standard output is redirected to a regular file, and `/dev/stderr` in the same way. Observed with such a link in the scratch directory: `stat -L` then sees a regular file, so (b′) would replace the link, as the command does today. As root, `vertex build a.vtx -o /dev/stdout >file` would replace the machine's `/dev/stdout` link with a regular file. GNU ld does the same when that file is not empty, and writes into it when it is empty (below).
- **(c) Write into a non-regular output instead of replacing it**, as GNU ld and LLVM's lld do (below).
  - `-o /dev/null` would work as a way to throw output away.
  - It gives up O1 and O2 for those outputs.
  - Opening a FIFO for writing blocks until a reader comes. rustc hung that way here (below).
  - As root, `-o /dev/sda` would write an executable over a disk. This is worse than (a) for priority 1.
- **(d) Make it atomic with `renameat2`.**
  - `RENAME_NOREPLACE` refuses every existing file, regular ones too, which O1 must replace. `rename` has no flag for "only if regular".
  - `RENAME_EXCHANGE` followed by a swap back if what came out was not regular leaves the old node under the temporary name for a moment. If the process dies then, or the cleanup of O2 runs, it is lost.
  - The standard library offers neither flag, and calling one needs `unsafe` or a crate (requirement 6).
- **(e) Refuse every symbolic link.**
  - It closes the `/dev/stdout` case that (b′) misses.
  - It also refuses a link to a regular file, a common way to point a stable name at a build's output. Neither compiler refuses that, and VTX-010's test `build.rs::an_output_path_that_is_a_link_is_replaced_and_its_target_is_left_alone` pins today's behaviour for it.

**Evidence.** Observed here, with traces. The cases with links were run again for the second reviews, with ld on its own as well as through gcc.
- **GNU ld 2.46**, on its own and through gcc 15.2.0. It decides by the size of what the output names.
  - It calls `newfstatat` on the output, following links.
  - **If that succeeds with a size other than 0**, it looks at the name itself (`lstat`). If the name is a regular file or a symbolic link, ld unlinks it and creates a regular file in its place.
  - **In every other case** it opens the path with `O_RDWR|O_CREAT|O_TRUNC`, following links, and writes into whatever is there.
  - It writes in place, not through a temporary file, so a killed link leaves a partial output, which is what O2 prevents.

  Observed, the same on its own and through gcc:
  - **A link to a non-empty file** (5 bytes), **or to a directory** (size 40 here): ld unlinks the link and creates a regular file there, status 0. The target is kept.
  - **A link to an empty file:** ld writes through it, status 0. The link stays, and its target now holds the executable. An empty regular file is written in place, keeping its inode.
  - **A device, directly or through a link** (`/dev/null`, size 0): ld writes into it, status 0. The device and the link are kept.
  - **A FIFO, directly or through a link:** ld opens it the same way and fails with "final link failed: Illegal seek", status 1. The FIFO is kept. For a link, and only on that failure path, ld then calls `lstat` and `unlink`, so the link is gone afterwards.
  - **A dangling link:** ld writes through it and creates its target as a regular file. The link stays.
  - **A loop of links, or a link through a directory that may not be searched:** `newfstatat` fails (`ELOOP`, `EACCES`), and so does the open. ld says "cannot open output file out", status 1, and the link stays.
- **rust-lld**, the linker of rustc 1.100.1 here. It calls `statx` on the output, following links.
  - **A device or a FIFO, directly or through a link:** it opens the path with `O_WRONLY|O_CREAT|O_TRUNC` and writes into it, and the link is kept. Through a link to a FIFO, a reader of the FIFO got 4,486,448 bytes. rustc then opened the output for reading and blocked until `timeout` ended it at 20 s (124), leaving its intermediate files.
  - **A regular file, or a link to one, empty or not:** it unlinks the name, writes `<output>.tmp<hex>` with `O_EXCL`, and renames that to the output's name. So the link is replaced and the target kept.
  - **A dangling link, a loop, or a link through a directory that may not be searched:** the same without the `unlink`. The link is replaced, status 0.
  - **A link to a directory:** rustc itself refuses it before linking, with status 1: "the generated executable for the input file "ok.rs" conflicts with the existing directory". The link is kept.
  - `rustc ok.rs -o /dev/null` as an ordinary user exits 1, "couldn't create a temp dir ... at path /dev/rmeta…".
- **The link to standard output** (`out -> /proc/self/fd/1`), with standard output redirected to a regular file.
  - **ld, on its own and through gcc,** has the file as its own standard output: the trace has no `pipe` or `pipe2` call at all. So it follows its size rule.
    - With `>file`, the file is empty. ld writes through the link into the file and keeps the link: 4,616 bytes on its own, 15,768 through gcc.
    - With `>>file` on a non-empty file, ld unlinks the link and creates a regular file there. The file keeps its 9 bytes.
  - **rust-lld's** standard output is rustc's pipe, since rustc captures its linker's output. Through the link, lld found a pipe, not a regular file, and wrote the executable into it. rustc printed the executable as a "linker stdout" warning, and the link was kept.
  - The revision of this record at `d7ed120` said ld wrote into a pipe of collect2's. That was an inference from the 15,768 bytes in the file, not a trace, and it was wrong. The reviewer's second report found the error, and this revision's trace confirms it.
- **From memory**, consistent with these traces but not checked: LLVM's `FileOutputBuffer` writes a non-regular output in place on purpose, with a comment that it does not want to replace `/dev/null` with a regular file.

So both compilers judge an existing output by what it names, links followed, but by different rules.
- Neither replaces a FIFO or a device, or a link to either, with a regular file.
- ld goes by size: a link to a non-empty file, or to a directory, is replaced; a link to an empty file is written through, and its target overwritten.
- lld replaces a link to a regular file whatever its size, and rustc refuses a link to a directory.
- On a dangling link, a loop, or a link that cannot be followed, lld replaces the link, and ld writes through it or fails.

Vertex today replaces all of these. (b′) agrees:
- with both compilers on a FIFO, a device and a link to either;
- with lld on a link to a regular file, a dangling link, a loop and a link that cannot be followed;
- with rustc on a link to a directory.

Unlike ld, it never writes through a link, and it never creates a file at a place the user did not name.

**The race, which is the cost of (b) and (b′).**
- The `lstat` and `stat` and the `rename` are separate system calls. If something replaces the output's directory entry, or what a link names, between them, the rename replaces what is there then.
- To replace the entry, a process must be able to write the destination directory. Such a process can already unlink or rename the output itself, so the window gives it nothing it lacked.
- In a sticky directory such as `/tmp`, another user can make an entry under the output's name only while none exists. If that user makes a FIFO there in the window, an ordinary user's rename over it fails with `EPERM`, since the entry belongs to someone else: the build exits 2 and the FIFO stays. Only root or the directory's owner would replace it, which is what happens today with no check. That `EPERM` is the kernel's rule for sticky directories, from memory. It was not reproduced, because it needs a second user.
- Making a device node needs `CAP_MKNOD`.
- So the window cannot be used to damage anything the attacker could not damage anyway. What it costs is the strength of the statement: the check protects against a mistake on the command line, such as root typing `-o /dev/null`, and is not a security boundary. The specification text says so in those words.
- The window can be made short by looking just before the rename, after the executable has been written and flushed. It cannot be closed (option (d)).

**Answer: (b′).** The evidence supports it:
- neither compiler replaces a FIFO, a device, or a link to either, with a regular file;
- it closes the cases that (b) leaves open in `/dev` (`/dev/stderr`, a link to a socket, `/dev/stdout` to a terminal or a pipe), at no extra cost when C8 is accepted.

A link whose target cannot be examined is replaced, as today and as lld does.

The `/dev/stdout`-to-a-regular-file case stays open, and this record accepts it in words. (e) would close it at the cost of a common, harmless case that both compilers allow.

Different from VTX-010. **What a user would see change:**
- `build -o <fifo>`, `<socket>` or `<device>`, or `-o <link>` where the link names one of those, would exit 2 with a line such as `vertex: out.fifo: cannot write the output: it is not a regular file` (wording not normative). The FIFO, socket, device and link would all stay.
- `-o <link>` where the link names a directory would exit 2, and the link and the directory would stay. Today it exits 0 and the link becomes a regular file.
- As root, `-o /dev/null`, `-o /dev/stderr` and `-o /dev/stdout` would exit 2, except `/dev/stdout` or `/dev/stderr` while that stream is a regular file. Today they replace the node or the link.
- A link to a regular file, a dangling link, and a link whose target cannot be examined (for example a loop, or a directory on the way that may not be searched) are replaced as today.
- A directory gives 2 as today, perhaps with this reason instead of the operating system's.
- A rejected source still gives 1 whatever the output is (O7).

Follow-up: see "Follow-up", once accepted.

**What would change it:**
- A need to build into a pipe or a device. That would argue for (c) for FIFOs only, with a separate decision about blocking, and never for block devices.
- A standard-library way to make the rename conditional, which would close the window.
- Root builds that write into `/dev` by way of `/dev/stdout` turning out to matter. That would argue for (e), or for refusing a link that lies in a directory the user cannot write as an ordinary user.

**Specification text.** First the five changes shared with C8, listed under C8, applied once (rule 2). Then C9's own bullet, new in section 6.1, after C8's if it is there, and directly after "- The output file is created executable, subject to the process umask (O3)." otherwise (rule 1):

> - `build` does not replace an existing output that, when it looks just before the rename, is neither a regular file nor a symbolic link, such as a directory, a FIFO, a socket or a device, or is a symbolic link that, followed, leads to one of those. It exits with status 2 after the four phases, and the output path names what it named before. A symbolic link that leads to a regular file, to nothing, or to a target that cannot be examined, for example because the links form a loop or a directory on the way may not be searched, is replaced unless another bullet of this section refuses it: the link itself, not the file it names (C9).

"Unless another bullet of this section refuses it" gives way to C8 for a symbolic link to the source, which is a regular file. It holds whether or not C8 is accepted.

"For example because" is the reviewer's N1 on pull request #41, made by VTX-024. Without it, the clause could be read to name the only two ways a target cannot be examined, and a link that fails another way, such as `out -> ok.vtx/x` (`ENOTDIR`), would be decided only by reading "to nothing" widely. With it, every failure to follow the link gives the same outcome: the link is replaced.

### C10 — The temporary file's name (question 11)
**Status:** Accepted on 2026-12-09 in pull request #45. Second row: no specification text. Put forward by VTX-023. Fills a case the accepted text does not decide, and is what the command does.

**Question.** Should the temporary file's name be specified?

**Today.** The name is `.vertex-<pid>-<16 hex digits>.tmp`, made with `O_CREAT|O_EXCL` in the destination directory. Observed: `./.vertex-3098179-7d7b7c9772c32882.tmp`. The digits are a SipHash keyed by the standard library's OS-seeded `RandomState`. At most 64 names are tried; then the status is 2.

**Options.**
- **(a) Leave the name to the implementation, as today.**
  - The fixed length cannot fail with `ENAMETOOLONG` where the output's own name is near the 255-byte limit.
  - The leading dot keeps it out of `ls`.
  - `O_EXCL` never follows a planted link, and the name cannot be predicted.
- **(b) Specify a pattern**, so that someone can find a file a killed build left behind (O2 allows one). That would fix a detail for every implementation without any test that needs it.
- **(c) Derive the name from the output's**, as rust-lld does (`r.reg.tmp<hex>`, observed). A leftover can then be traced to its output, but this fails on long names.

**Evidence.** Section 6.1 asks only that the file be in the destination directory. The handoff of VTX-010 lists the tests: `O_EXCL` against a planted link, the 64 attempts, 1,000 names of 16 digits.

**Answer: (a)**, with no specification text. Same as implemented.

**What would change it:** reports of leftover files that users cannot attribute, including the file a SIGXFSZ leaves behind (see "Open question"). That would be an argument for (c), with a fallback for long names.

**Specification text.** None.

### C11 — Flushing before the rename (question 12)
**Status:** Accepted on 2026-12-09 in pull request #45. Second row: no specification text. Put forward by VTX-023. The accepted text needs what this does (6.3 row 0, "the output was written"), and the command does it.

**Question.** Is the cost of `sync_all` before the rename wanted?

**Today.** The trace of a build shows `fsync` on the temporary file, then `rename`. Neither gcc 15.2.0 nor rustc 1.100.1 makes any `fsync`, `fdatasync`, `sync_file_range`, `syncfs`, `sync` or `msync` call when building to a regular file (traced here: none).

**Options.**
- **(a) Keep it.** This is implemented.
  - A write error that a file system reports late, at flush and not at `write`, fails the build before the rename. Over NFS or under some quotas that is where it appears.
  - Correctness: without it, such an error would let the rename replace a good executable with a short one, and `build` would exit 0. The file is renamed while still open, and Rust ignores the result of the final `close`, so nothing else would notice.
  - Performance: one flush per build, proportional to the size of the executable.
- **(b) Drop it**, as gcc and rustc do. Faster, at the price above.
- **(c) Also flush the directory after the rename**, so that the rename survives a crash. O2 does not cover a system crash, so this buys nothing the specification promises.

**Evidence.** Section 6.3 says status 0 means "the output was written". A short output with status 0 contradicts it, so the specification already needs the late error to be caught. `sync_all` is how this implementation catches it. ADR-0006's requirement that "a failed build never damages a previous good executable" says the same.

The cost was not measured on a disk. `/tmp` here is a `tmpfs`, where `fsync` does nothing measurable, and nothing was written outside the scratch directory. The handoff of VTX-010 did not measure it either.

**Answer: (a)**, with no specification text. Correctness comes before performance. Same as implemented.

**What would change it:** a measurement on a disk showing that the flush dominates the time of ordinary builds. Even then, correctness would keep it unless a cheaper way to see a late error is found.

**Specification text.** None.

### C12 — A thread that cannot start (question 13)
**Status:** Accepted on 2026-12-09 in pull request #45. First row, with a report to the owner, who may overrule it, like C2, C3, C8 and C9. Put forward by VTX-023, whose change puts its text in section 6.3. It fills a case the accepted text does not decide, a thread that cannot start. **It also changes accepted text**, the last sentence of ADR-0009 Z4, which section 6.3 stated: "The memory and the time a compiler needs are not specified, and neither is what happens when it runs out of memory." Under that sentence a compiler that exited 1 on running out of memory conformed. Under C12's "if it cannot finish its work for want of them, it does not exit with status 0 or 1", it would not.

The command already meets it: observed under `ulimit -v`, `check` of 4 MiB of `@` exits 3 at 20,000 KiB (the thread cannot start) and 134 (an abort) at 60,000 and 150,000 KiB. So nothing is to be implemented. No conformance fixture could produce "not status 0 or 1".

**Question.** When the thread that does the work cannot be started, is that an internal error (3) or an I/O error (2)?

**Today.** VTX-010 runs the work on a thread with a 16 MiB stack. Observed under `ulimit -p 1` (dash): `vertex check ok.vtx` exits 3 with `vertex: internal error: cannot start the compiler's thread: Resource temporarily unavailable (os error 11)`.

**Options.**
- **(a) Status 3.** This is implemented.
  - Neither 0 nor 1, so continuous integration blames neither the program nor success.
  - The line names the cause.
  - But nothing is defective, and ADR-0009 objected to calling something that is not a defect an internal error.
- **(b) Status 2.** Status 2 means bad arguments or unreadable or unwritable files. Calling a refusal by the operating system "bad arguments" would mislead.
- **(c) Unspecified, as running out of memory already is, but never status 0 or 1 when the work cannot be finished; the implementation keeps (a).**
  - The thread fails for the same reasons as an allocation: memory for its stack, or a limit on processes.
  - Section 6.3 already leaves "what happens when it runs out of memory" open, and in this implementation that is an abort, outside the four statuses.
  - Specifying 3 for the thread while memory stays open would be uneven.
  - Forbidding 0 and 1 keeps requirement 2: neither success nor a rejected program is claimed when the compiler could not do its work.

**Evidence.** Observed here under the same limit:
- gcc exits 1 with "cannot execute '.../cc1': posix_spawn: Resource temporarily unavailable". That is its status for any error.
- rustc 1.100.1, the toolchain binary called directly, panics with "Unable to install ctrlc handler … Resource temporarily unavailable" and exits 101.
- Through the rustup proxy, it is the proxy that panics, in tokio, and also exits 101.

No compiler gives this a status of its own.

**How wide the text is** (the reviewer's R6, the guardian on C12). The first revision said "the other resources of the operating system". That also covered a full disk, a quota, the size of a file and open files, which row 2 makes status 2 and which C11's argument rests on. This revision names only memory, time, threads and processes. Every other failure that the operating system reports when the source is read or the output written stays status 2.

A limit on open files could not be shown giving status 2 here. With 3 descriptors the dynamic loader fails before the command starts (exit 127, "libgcc_s.so.1 … Error 24"), and with 4 the build succeeds. The general sentence covers it when the command meets it.

A limit on file size kills the command with SIGXFSZ rather than reporting an error, so it is outside this sentence. It is recorded as an open question below and not decided here.

**Answer: (c).** The specification says plainly that it does not decide the case, except that the status is neither 0 nor 1 when the compiler cannot finish its work for want of memory, time, threads or processes, and the command keeps status 3 and its line. Same as implemented.

The sentence does not forbid status 0 or 1 to a compiler that meets a limit, recovers and finishes its work. The words "if it cannot finish its work for want of them" are the guardian's, on pull request #45. The earlier "it does not then exit with status 0 or 1" could be read to forbid that.

**What would change it:** a decision to give resource exhaustion its own status, which would then cover memory too.

**Specification text.** Section 6.3, the last sentence. The old words "The memory and the time a compiler needs are not specified, and neither is what happens when it runs out of memory." become:

> The memory and the time a compiler needs, and the threads and processes it starts, are not specified, and neither is what happens when it cannot have them or exceeds a limit set on them, except that, if it cannot finish its work for want of them, it does not exit with status 0 or 1 (C12). Any other failure to read the source or to write the output that the operating system reports to the compiler, such as a full disk or a quota, is status 2.

### C13 — A standard error that cannot be written (questions 14 and 15)
**Status:** Accepted on 2026-12-09 in pull request #45. First row, since it adds text. Put forward by VTX-023, whose change adds its text to section 6.3. Fills a case the accepted text does not decide, and is what the command does.

**Question.** What status do `check` and `build` give when standard error cannot be written?

**Today.** A failed write is ignored, writing stops at the first failure, and the status is the one the command was about to return. Rust ignores SIGPIPE, so a reader that has gone gives `EPIPE`, not a signal. A full pipe blocks like any write. Observed: `vertex check bad.vtx` exits 1 with standard error closed (`2>&-`) and also with standard error a pipe whose reader exited before the command started.

**Options.**
- **(a) The status is unchanged, and what could not be written is lost.** This is implemented.
  - Correctness: status 1 keeps meaning "the source was rejected", which is about the source and not the terminal.
  - Requirement 2 holds.
- **(b) Status 2 when a diagnostic could not be written.** The status of a rejected program would then depend on where its errors were going.
- **(c) Die by SIGPIPE, as C programs do by default.** The shell sees 141, which is not one of the four statuses.

**Evidence.**
- ADR-0005 T1, for the generated program's traps: "The exit status is the guarantee; the message is best effort", with status 70 whether standard error is open, closed or a pipe whose reader has gone. The compiler has the same reasons.
- Observed here: with standard error closed, gcc and rustc both exit 1. With a pipe whose reader has gone, gcc exits 2 instead of its usual 1, and rustc is killed by SIGPIPE (bash reports 141). Both change their status with the state of standard error; Vertex does not.

**Answer: (a)**, for standard error only. Standard output carries only C2's usage, whose product is the text itself, so C2 gives it its own rule: status 2 when it cannot be written, and 0 or 2 when standard output is closed when the compiler starts, a case that C2 leaves open and says so. Same as implemented.

**What would change it:** a structured output for tools (C5), where losing the output might deserve a status of its own.

**Specification text.** Section 6.3, a new paragraph directly after the table of statuses, before "The compiler turns a Rust panic into status 3":

> The status does not depend on whether standard error can be written. When it is closed, or is a pipe whose reader has gone, the compiler exits with the status it would otherwise have exited with, and what it could not write is lost; a write that blocks makes the compiler wait, as any write would (C13). This is the rule of section 5.2 for a trap.

### C14 — The position of invalid UTF-8 (question 16)
**Status:** Accepted on 2026-12-09 in pull request #45. First row, since it adds text. Put forward by VTX-023, whose change adds its text to section 6.2. Fills a case the accepted text does not decide (its wording allowed two readings), and is what the lexer does.

**Question.** When a sequence begins with a valid lead byte and a later byte is wrong, is the position "the first byte at which the source stops being valid UTF-8" the lead byte or the wrong byte?

**Today.** The lexer of VTX-004 reports the lead byte. It is `std::str::from_utf8(...).valid_up_to()`, the first byte after the longest valid prefix (`compiler/lexer/mod.rs`, `decode`). Observed:
- `// a` then `C3 28` on line 2 → `u1.vtx:2:5`, the `C3`;
- `// ` then `E2 82` at the end of the file → `2:4`;
- `// ` then `ED A0 80` → `1:4`;
- `//x` then `F0 80 80 80` → `1:4`;
- a file that is just `C3 28` → `1:1`.

All are `error[invalid-token]: the source is not valid UTF-8`.

**Options.**
- **(a) The first byte after the longest prefix of the source that is valid UTF-8.**
  - Correctness: one definition, computable by any decoder, with no choice left.
  - Rust's `valid_up_to` computes it. Python's `UnicodeDecodeError.start` is 0 for each of the four sequences above (checked here).
  - It matches Unicode's practice of treating the lead byte as the start of the ill-formed subsequence (from memory: the "maximal subpart" of section 3.9).
- **(b) The first byte that cannot continue the sequence** (`28` in `C3 28`). For a cut-off sequence at the end of the file there is no such byte, so this needs a second rule.

**Evidence.** The rule 1 of section 6.2 for paths already treats each byte of a cut-off sequence on its own (`\x{e2}\x{82}`). That is consistent with (a): the bytes of a sequence that cannot be completed are not part of any character.

**Answer: (a)**, with the words made exact. Same as implemented, by the lexer of VTX-004.

**What would change it:** nothing foreseen. A reporting position inside the bad sequence would also need (b)'s second rule.

**Specification text.** Section 6.2, the table of kinds, row `invalid-token`, column "Position". The old words "for invalid UTF-8, the first byte at which the source stops being valid UTF-8" become:

> for invalid UTF-8, the first byte after the longest prefix of the source that is valid UTF-8

Section 6.2, a new sentence directly after the table, before "The compiler must report the first error in source order":

> In the bytes `C3 28` that is the `C3`: the sequence it begins cannot be completed, and `28` is the character `(`. The same rule places a sequence cut off by the end of the file, an encoded surrogate and an overlong encoding at their first byte (C14).

The table keeps its rows. Only the third cell of an existing row changes, and the test of the kinds reads the first. No kind is added.

### C15 — The umask (gap 4)
**Status:** Accepted on 2026-12-09 in pull request #45. Second row: no specification text. Put forward by VTX-023. The accepted text already decides the case (O3), and the command does what it says.

**Question.** Is it acceptable that a umask masking the execute bits, such as 0177, gives an output that cannot be run?

**Today.** The temporary file is created with mode 0777 and the umask applied. Observed:
- under `umask 0177`, `build` exits 0 and the output is `-rw-------`, and the shell cannot run it (126);
- under `umask 0022`, the output is `-rwxr-xr-x`.

gcc 15.2.0 gives the same two modes (`-rw-------` and `-rwxr-xr-x`, observed).

**Answer.** I agree with the reviewer of VTX-010 that the specification decides this. Section 6.1 (O3) says "The output file is created executable, subject to the process umask". "Subject to the umask" means the umask may take bits away, the execute bits included. That is what every Unix tool that creates a file does, gcc included. No new text.

One point is not settled by those words: whether "executable" means all three execute bits requested (0777) or only some. VTX-010, GNU ld and rust-lld all end with 0777 less the umask here. I record this for the guardian and propose no text.

Same as implemented.

**Specification text.** None.

### C16 — Status 3 from code generation before the output's status 2 (asked by the guardian)
**Status:** Accepted on 2026-12-09 in pull request #45. Second row: no specification text. Put forward by VTX-023. The accepted text decides the order, once C8's and C9's texts say when `build` looks. The command does this.

**Question.** When a valid program makes code generation or IR verification fail (status 3), and the output is also one that C8 or C9 refuses (status 2), which status does `build` give?

**Today.** The order of work in `tools/cli/src/lib.rs` is:
1. parse the command line;
2. read the source;
3. run the phases;
4. lower, verify and generate the executable in memory;
5. write it.

A failure in step 4 returns status 3 before anything looks at the output, so 3 comes first. By ADR-0009 Z4, no program that passes the phases should make step 4 fail. VTX-010's tests reach that path with a stand-in pipeline (`Pipeline` in `tools/cli/src/pipeline.rs`).

**Answer.** Section 6.1 lists the steps of `build` in order: "lower the program, verify the IR, generate code and write the output". C8's and C9's texts place the look "just before the rename", in the last step. So status 3 comes first, as today, and no further text is needed.

Same as implemented.

**Specification text.** None.

### C17 — The device and inode of the open source cannot be read (asked by the guardian of pull request #53)
**Status:** Accepted on 2026-12-10 in pull request #54. Second row: no specification text. Proposed by VTX-024 in pull request #53, and put forward for acceptance by VTX-024 after that merged. VTX-024 met the case while implementing C8. The answer records a reading of section 6.3, so the command follows section 6.3 itself, before acceptance and after, and not a proposed answer under the third row of the table in `.claude/skills/vertex-rfc/SKILL.md`. Its handoff says so.

**Question.** C8 compares the output path with "the file the source was read from, the same device and inode". If the source opens but its device and inode cannot be read, what do `check` and `build` do?

**Today**, in VTX-024's second pull request: `tools/cli/src/source.rs` opens the source, then asks the open file for its device and inode (`fstat`), then reads it. If `fstat` fails, nothing is read. The command writes `vertex: <source>: cannot read the source: <reason>` and exits with status 2, before the phases, for `check` and `build` alike. `fstat` on an open file fails only when the system cannot answer, as for want of memory. No such case has been produced without fault injection, and no test makes one. With a failure of `fstat` injected (`EIO`), the reviewer of pull request #53 found on `fa8fb9b` that `check` and `build` give status 2 with "cannot read the source", and that nothing is read after the failure.

**Options.**
- **(a) The source is unreadable: status 2, before the phases, for both commands.** This is what the command does.
  - Correctness: section 6.3 says that "any other failure to read the source or to write the output that the operating system reports to the compiler, such as a full disk or a quota, is status 2", and row 2 gives status 2 for "unreadable input". In this command, taking the device and inode is part of reading the source, so on a fair reading the case is already decided. This answer records that reading, so that it does not rest on a reading alone.
  - O7 holds: both commands give 2 for the same source, so neither gives 1 without the other.
  - Cost: `check`, which does not need the device and inode, gives 2 for a source it could have checked.
- **(b) `check` goes on without them, and `build` gives status 2 before the phases.** It breaks O7: for a rejected source `check` gives 1 and `build` 2.
- **(c) `check` goes on, and `build` gives status 2 after the phases**, as for an output that C8 refuses. O7 holds. Cost: the phases run for an output that will be refused, and the two commands read the same failure differently.
- **(d) `build` goes on as if the output were not the source.** It gives up C8's guard exactly when it cannot be checked, so an output that is the source could be replaced. That fails requirement 4.

**Answer: (a).** It is the reading of section 6.3 that needs no new words, it keeps O7 without a second rule, and it treats a failure of the system as a failure to read, which it is. Same as implemented in VTX-024's second pull request.

**What would change it:** a system on which `fstat` fails, often enough to matter, for files that can be read. Then (c) would give up less.

**Specification text.** None.

### C18 — The output path's own entry cannot be examined (asked by the guardians of pull requests #50 and #53)
**Status:** Accepted on 2026-12-10 in pull request #54. Second row: no specification text, and no ground of refusal added to section 6.1 (see the answer). Proposed by VTX-024 in pull request #53, and put forward for acceptance by VTX-024 after that merged. VTX-024 met the case while implementing C8 and C9. Until this answer is accepted, the command follows it as proposed (the third row of the table in `.claude/skills/vertex-rfc/SKILL.md`), as its handoff says.

**Question.** When `build` looks at the output path just before the rename, and cannot examine the path's own entry for a reason other than that nothing is there, does it refuse with status 2, or rename?

**Beside C9.** C9's text decides the case of a symbolic link whose target cannot be examined, "for example because the links form a loop or a directory on the way may not be searched": the link is replaced. It does not decide the case where the entry that the output path itself names cannot be examined, for example because the name is too long, or because the path ends in `/` after a regular file. The guardian of pull request #50 offered a sentence for that case, with the substance of answer (a) below (see "Review", the reports at `adce2e3`). Its wording was declined, not its substance. Read with C8's "what the output path names", the wording would also have refused the link that C9 replaces.

**What the command did before this answer** (VTX-024's second pull request up to `fa8fb9b`): one `stat` of the output path, links followed. When it failed, for any reason, nothing was refused, and the rename decided. In every case VTX-024 found, creating the temporary file or the rename also failed, giving status 2 with everything as it was:
- a 300-byte output name (`ENAMETOOLONG`);
- `locked/out` in a directory of mode 000 (`EACCES`), where creating the temporary file fails before any look;
- `file/`, where `file` is a regular file (`ENOTDIR`);
- `ok.vtx/`, the source with a trailing slash (`ENOTDIR`). The source was kept only because the rename failed.

**Options.**
- **(a) Refuse with status 2 after the phases**, at the point where C8 and C9 refuse, after a second look tells the path's own entry from a target behind a link.
  - Correctness: C8's "`build` does not replace the source" and C9's matching sentence hold in every case, including one in which the entry cannot be examined but the rename over it would succeed.
  - Cost: one more system call, an `lstat` of the output path, and only after the first `stat` has failed for a reason other than that nothing is there. An ordinary build makes the calls it made before: traced, building to a new name and over a regular file each make one `stat` and the `rename`, before and after.
  - The second look is one more step in the window between looking and renaming that section 6.1 admits, but only on the path where the first look failed.
- **(b) Let the rename decide.**
  - It saves the second look.
  - Cost: when the look fails and the rename succeeds, the rename replaces whatever is there, the source or something that is not a regular file included. That gives up C8's and C9's guard exactly when it cannot be checked. C17 rejects its option (d) for the same reason, and `PILLARS.md` says never to knowingly sacrifice security or correctness for speed or convenience. No such case was found, and whether a file system gives one was not checked. But (b) is safe only if C8 and C9 bind only when the look succeeds, and that reading would narrow a first-row guarantee (the guardian of pull request #53).

**Answer: (a).** When the `stat` of the output path, links followed, fails for a reason other than that nothing is there, `build` looks once more, at the entry itself (`lstat`):
- a symbolic link: following it failed, and it is replaced, as C9 says;
- nothing there: the rename goes ahead, and creates the output;
- an entry that is not a link: something changed between the two looks, or the first failed for a moment. It is judged by what the second look shows, by the same rules: the source by device and inode (C8), and anything but a regular file (C9);
- an entry that cannot be examined either: refused, with status 2 after the four phases (and after code generation, C16), a line on standard error, and the temporary file removed. Its status 2 is section 6.3's, for a failure to write the output that the operating system reports, the sentence C17 reads for the source; C18 adds no ground of refusal to section 6.1. The command's line says the same, `vertex: <path>: cannot write the output: it cannot be examined: <reason>` (wording not normative, C5).

What it does not catch: an output path that names nothing is created, and a link whose target does not exist or cannot be examined is replaced, as C9 says. When the first `stat` finds nothing (`ENOENT`), there is no second look, since nothing there and a link that leads nowhere are both replaced. A second look could differ only if the entry changed between the two looks, the window section 6.1 already admits. A symbolic link to the source is refused by C8 when the look can follow it. When following it fails at that moment, the look cannot tell where it leads, and the link itself is replaced, as C9 says; the source is not touched. Like C8's and C9's checks, the second look reads metadata only and opens nothing, so it is looking under O2.

Different from what VTX-024's second pull request did up to `fa8fb9b`. **What a user would see change:** in three of the four cases found, the 300-byte name, `file/` and `ok.vtx/`, the same status, 2, with a reason that says the output cannot be examined in place of the rename's error, and no rename tried. In the fourth, `locked/out`, nothing changes: creating the temporary file fails first, before any look, so the status is 2 and the reason `Permission denied`, as before (the reviewer's F6 on pull request #53).

**What would change it:** a measurement showing that the second look costs something that matters. It is made only when the first look has failed.

**Specification text.** None.

## Open question: a limit on file size
**Not decided here.** Found by the guardian (`ulimit -f 0`) and the reviewer (`ulimit -f 1`) of this record. It exists in the command as VTX-010 merged it, and this change does not cause it.

**What happens.** Observed here under dash, whose `ulimit -f` counts 512-byte blocks:
- `(ulimit -f 1; exec vertex build ok.vtx -o keep.out)` with SIGXFSZ at its default: the kernel stops the command with SIGXFSZ when the write passes 512 bytes. The shell reports 153 and "File size limit exceeded".
  - A 512-byte `.vertex-<pid>-<hex>.tmp` is left in the directory.
  - `keep.out` is unchanged, so O2 holds and the temporary file is the one O2 allows a signal to leave.
- With SIGXFSZ ignored (`trap '' XFSZ` before `exec`): the write fails with `EFBIG`, the command exits 2 with `vertex: keep.out: cannot write the output: File too large (os error 27)`, and no temporary file is left.
  - VTX-010's test `output.rs::a_write_that_fails_leaves_the_old_output_and_no_temporary_file` runs exactly that, with `ulimit -f 0`.
- Under bash, whose `ulimit -f` counts 1,024-byte blocks, `ulimit -f 1` lets the 739-byte executable through and the build succeeds.
- Since C2 is implemented (VTX-024's second pull request), `vertex --help >file` meets the same limit, as the guardian of pull request #53 found: under dash, `ulimit -f 0; exec vertex --help >usage.txt` with SIGXFSZ at its default ends with 153 and an empty `usage.txt`, and with SIGXFSZ ignored it gives 2, as C2 says. Before C2 the usage went to standard error. This case is new with that change.

**The question.** Should the command ignore SIGXFSZ, as the Rust runtime already ignores SIGPIPE, so that a write beyond the limit is an output that cannot be written (status 2, temporary file removed)? Or should the specification say that a file-size limit is among the limits whose outcome it leaves open, as C12 does for memory?

The first matches row 2 and VTX-010's own test. It needs a way to set a signal's disposition without `unsafe`, and the standard library has none that I know of. That cost needs checking before it is chosen.

**Follow-up.** A task of its own (see "Follow-up"). C12's text does not decide it: SIGXFSZ ends the process, so the operating system reports nothing to the compiler.

## Follow-up
**Under the board's acceptance at `3aab317`**, an answer that changes accepted text or the command's behaviour is neither implemented nor relied on by a conformance fixture until it is accepted. So:
- **C2, C6, C8 and C9 change the command.** None of them is implemented before it is accepted, C6 included.
- **C3 and C12 change accepted text** but not the command. No conformance fixture relies on them before they are accepted, nor on C4's cases that rest on C3 (`build bad.vtx -o -out`).
- **Every other answer** fills a case the accepted text leaves open, or is decided by it, and is what the command does. Work may follow it while it is proposed, if its handoff says so.

VTX-021 proposed these tasks for the coordinator to add, with numbers the coordinator would give. The first is the second pull request of VTX-024, and the third is VTX-025. The second is not needed, since C3 and C4 were accepted in pull request #45. The handoff of VTX-024 gives the cases of each test below as the command answered them before any of the four was implemented.

**1. "Command behaviour of ADR-0010"**, the second pull request of VTX-024: C2, C6, C8 and C9, each only once accepted.
- Allowed paths: `tools/cli/`.
- Depends on: VTX-021 and the acceptance of the answers it implements.
- Tests are written first, and each is shown by a test that fails without the change:
  - **C2:**
    - `vertex --help` and `vertex -h`: status 0, the usage on standard output, nothing on standard error.
    - `vertex --help >/dev/full`, and `vertex -h` with standard output a pipe whose reader has gone: status 2.
    - `vertex --help` and `vertex -h` create no file.
    - Standard output closed when the command starts: no test. C2's text allows 0 or 2, and this command, built on Rust's standard library, will give 0.
    - `--version`, `check --help`, and `--help` or `-h` with another argument after it: unchanged, usage errors with nothing on standard output.
    - This changes `usage.rs::a_command_that_does_not_exist_is_a_usage_error`, which lists `--help`, `-h` and `--version` as usage errors.
  - **C6:**
    - a source whose failing phase finds 101 errors: 100 headers, then one closing line;
    - 100 errors: 100 headers and no closing line;
    - the first header unchanged, and `check` and `build` writing the same.
    - **`streams.rs::a_full_pipe_holds_the_command_back_and_loses_nothing` must change.** It writes 50,000 diagnostics and asserts 50,000 lines, and it is the only test that the command waits on a full pipe, the clause of C13. Under a cap of 100 headers of about 60 bytes it would no longer fill a 64 KiB pipe. Rewritten, it should use a source of 200 unknown names of 1,000 bytes each. Measured today, 200 such headers are 210,784 bytes, so the first 100 are about 105 KB, more than the pipe holds, and the command still waits. Then it asserts 101 lines.
    - A case of 16 MiB of `@` would cost about 1.8 GB and roughly 17 s in a debug build, by the reviewer's scaling. If written, it is `#[ignore]`d, like `limit.rs::the_densest_line_builds_at_the_limit`, with its cost recorded.
    - No existing test counts 16,777,216 lines. That count is a measurement in VTX-010's handoff, not a test.
  - **C8:** the output under the source's own name, through `./` or another directory part that names the same directory, as a symbolic link to the source, as the target of a source that is a symbolic link, and as a hard link, and the source read through `/dev/stdin` from the output file: status 2, the source kept. A rejected source: status 1.
  - **C9:** these tests are new, since no test builds to a FIFO today:
    - a FIFO, a socket and a directory: status 2, each kept;
    - a symbolic link to a FIFO, to a socket and to `/dev/null`: status 2, the link and what it names kept;
    - a symbolic link to a directory: status 2, the link and the directory kept. Today it is replaced;
    - a symbolic link to a regular file, empty or not: replaced, its target kept and unchanged. The non-empty case is what `build.rs::an_output_path_that_is_a_link_is_replaced_and_its_target_is_left_alone` already asserts, and it stays;
    - a dangling link: replaced, and nothing made where it pointed;
    - a loop of links, a link through a directory that may not be searched, and a link through a regular file (`out -> ok.vtx/x`): replaced, as today, with what lies behind the directory and the regular file unchanged;
    - with C8 accepted, a symbolic link to the source: status 2 (C8 prevails over C9's last sentence);
    - a rejected source with each of these outputs: status 1.
- If C2 is accepted and C6, C8 and C9 are not, the task is only C2, and so on.

**2. If C3 and C4 are not accepted:** the command departs from the accepted text, and a task must make an operand that begins with `-` a path (C3's option (c)). Then `vertex check -x.vtx` checks the file `-x.vtx` and `build bad.vtx -o -out` exits 1.

**3. "A limit on file size"**: the open question above, decided by a record of its own and then implemented. Paths `tools/cli/`, and a record under `docs/decisions/` if the specification needs words.

**VTX-011** (conformance) depends on this task. While the answers were proposed, it could add fixtures for C1, C5, C7, C13, C14 and C15, and for C4 where it does not rest on C3 (`build bad.vtx` without `-o` gives 2). Fixtures for C3 and C12, and for `build bad.vtx -o -out`, waited for their acceptance, in pull request #45. Fixtures for C2, C8 and C9 wait for their acceptance and then for VTX-024's second pull request: until it merges the command does not do what they say (see "Consequences and risks"). No fixture asserts that `--help` or `-h` writes nothing to standard error, which is this command's choice and not the specification's (C5 allows other lines), or any status with standard output closed, which C2 leaves open. C6 is not normative, so no fixture relies on it at all. Its paths are `tests/conformance/` and `examples/`.

**C17 and C18.** The second pull request of VTX-024, #53, met both cases and merged with both Proposed. For C17's case its command follows section 6.3, as C17 reads it; until C18 is accepted, its command follows C18 as proposed. Neither adds specification text, and no conformance fixture relies on either. C18's status 2 is section 6.3's, for a failure to write the output that the operating system reports, and C18 adds no ground of refusal to section 6.1. VTX-024 puts both forward for acceptance after #53 merged (see "Decision evidence"). If either is refused, a task changes the command:
- for C17, the option the coordinator chooses instead;
- for C18, the option the coordinator chooses instead. Option (b) would take out the second look, and the rename would decide again when the first look fails.

## Amendments
An answer amends these earlier records once it is accepted, and not before. None of them is edited.

**The twelve answers that VTX-023 puts forward.** Once they are accepted, these amendments are in force:

| Answer | Amends | How |
| --- | --- | --- |
| C1, C3, C4 | ADR-0006 O6, O7 and its rationale | O6's "bad arguments" gets a definition: a command line of neither form, or one with an operand that begins with `-`. O7's guarantee, and the rationale's "a rejected program gives status 1 whatever `-o` names", are said of command lines of the two forms. `build bad.vtx -o -out` is not one, and exits 2. |
| C5 | ADR-0006, its amendment on escapes | The escapes extend from diagnostics to every line the compiler writes to standard error. It also says that `check`, `build` and a usage error write nothing to standard output, on which ADR-0006 is silent. |
| C12 | ADR-0009 Z4; ADR-0006's consequences | Z4's last sentence, "what happens when it runs out of memory is not specified", extends to time, threads and processes, and gains "if it cannot finish its work for want of them, it does not exit with status 0 or 1". That last part narrows it: a compiler that exited 1 because it ran out of memory conformed under Z4 and would not under C12. ADR-0006's consequence "Status 3 after a clean `check` is a compiler defect by definition" no longer holds in every case: a limit on memory, time, threads or processes may also give status 3 after a clean `check`, as a thread that cannot start does in this command, and that is not a defect. C12's option (a) weighs the same point against row 3 of section 6.3, "internal compiler error". |
| C13 | ADR-0006 O6 | The status does not depend on whether standard error can be written. |
| C14 | ADR-0006 O8 | A cell of the table O8 refers to is worded exactly. No record states the position in other words. |
| C7, C10, C11, C15, C16 | nothing | |

**The four answers that VTX-024 puts forward.** Each amendment below is in force once its answer is accepted, and not before; the answer's status line says whether it is. Until C2 is accepted, O6 gives status 0 no second meaning; until C8 or C9 is accepted, O1's "An existing file is replaced" and O2's "no operation on the output path other than that rename" stand as written, and O7's status 2 names only an output that cannot be written.

| Answer | Amends | How |
| --- | --- | --- |
| C2 | ADR-0006 O6 | Status 0 gains a second meaning, `vertex --help` or `vertex -h` with the usage written, and status 2 covers a usage that cannot be written. The command writes standard output for that alone. |
| C8, C9 | ADR-0006 O1, O2, O6, O7 | O1's "An existing file is replaced" gains exceptions: the source, and an output that is not a regular file or a link to one. O2's "no operation on the output path except the rename" gains a look at what the path names. O6's status 2 covers an output `build` may not replace (row 2 of 6.3 restates O6). O7's status 2 for an output that cannot be written also covers an output that section 6.1 does not let `build` replace. |
| C6 | nothing | |

**C17 and C18**, which VTX-024 proposed in pull request #53 and puts forward for acceptance after it, amend nothing, accepted or not. C17 reads section 6.3 and ADR-0006 O6 as they stand. C18 decides a case that no record decides, in the way that keeps C8's and C9's guarantees where the look cannot examine the entry. Its status 2 is section 6.3's, for a failure to write the output that the operating system reports, and it adds no ground of refusal to section 6.1. Its second look reads metadata only, so it is looking under O2 as C8 and C9 amend it, and no further amendment.

C2 also changes text accepted from this record: its acceptance puts C4's bullet in the specification in its wording with C2, in place of the wording without C2 that VTX-023 put there (rule 3 of "Applying the texts"). C4's answer does not change, since it quotes both wordings, and C5's sentence on standard output does not change either (see C5's answer).

ADR-0006 O3 is not amended. The first revision listed it, but no answer changes what it says (`-o` required, no default name, executable subject to the umask).

The first acceptance that adds specification text also changes the specification's header, in the same commit, and later ones do not (rule 4 of "Applying the texts"):
- "the Claude coordinator for ADR-0009." becomes "the Claude coordinator for ADR-0009 and ADR-0010.";
- "Decision records: ADR-0002 to ADR-0006, ADR-0008 and ADR-0009 in `docs/decisions/`." becomes "Decision records: ADR-0002 to ADR-0006 and ADR-0008 to ADR-0010 in `docs/decisions/`."

This range does not take in ADR-0007, which is only proposed.

## Consequences and risks
- **The command line becomes closed** if C1, C3 and C4 are accepted. Every new option, `--emit-ir` included, becomes a change of the specification. That is the price of conformance being able to test the command line.
- **C3 and C4 move together.** Until both are accepted, today's command departs from the accepted text in two cases: `check -x.vtx` is refused, and `build bad.vtx -o -out` exits 2. If they are rejected, the command changes (follow-up 2).
- **C2** makes standard output part of the interface for the first time, for the usage alone.
- **The interval before the implementation** (the guardian, pull request #50). Until VTX-024's second pull request merges, the command departs from the text of each of C2, C8 and C9 that is accepted:
  - against C2, `vertex --help` and `vertex -h` exit 2;
  - against C8, `-o` naming the source replaces it, and `-o` naming a hard link or a symbolic link to the source exits 0 and replaces the link, where C8 requires status 2 with the link kept (the source itself is kept);
  - against C9, `-o` naming a FIFO, a socket, or a link to a directory, FIFO, socket or device replaces it, and so does `-o` naming a device where the user may write the directory that holds it, as root may `/dev` (argued from the permissions of `/dev`, not run).

  That is a defect of the command, not a reading of the text. If C2 is accepted, `usage.rs::a_command_that_does_not_exist_is_a_usage_error` pins its departure until then. C6 adds no specification text, so the command does not depart from the specification for it. But if C6 is accepted, the command still writes every diagnostic of the failing phase until then, against the record's answer, and `streams.rs::a_full_pipe_holds_the_command_back_and_loses_nothing` pins that. For C8, the path that destroys the source stays open throughout.

  The interval ends with the merge of pull request #53, which ends each departure listed above and C6's difference from the record's answer. For the device that root could replace, it ends by the code, which refuses any device; that case was not run as root. Pull request #53 does not change `exec 0<&-; vertex check /dev/stdin`, which still exits 1 (see "Review", the reports at `adce2e3`). That case is not a departure from C2, C8 or C9, and VTX-026 tracks it. Pull request #53 merged on 2026-12-09, as `f9cb929`, so the interval is over.
- **C8 and C9 add a check** whose window cannot be closed with the standard library. The specification says so, rather than promising more than a `rename` can give. C9 (b′) still lets root replace `/dev/stdout` while standard output is a regular file. This is accepted in words above.
- **Nothing was run as root**, by VTX-010 or by this task. The damage to `/dev/null` and to `/dev` links under (a) is argued from traces and the permissions of `/dev`, not seen.
- **C6's number, 100, is a judgment**, not a measurement. Two of the five compilers named here were run and have no cap. The three that cap are named from memory.
- **The file-size limit** (SIGXFSZ) leaves a temporary file today and is not decided here.
- **Several answers rest on what gcc and rustc do.** Those are two compilers on one host at one version each. Their behaviour is evidence of practice, not a requirement.

## Validation
For VTX-021: the record has an answer to each of the sixteen questions, and it changes no code and no specification text. `orchestration/checks.sh` passes, which includes the test that holds the table of kinds equal to the compiler's list.

For VTX-023: the specification gains exactly the texts quoted under C1, C3, C4 (without C2), C5, C12, C13 and C14, and the header change of "Amendments", and nothing else. No code changes. The command does what each new sentence says, case by case. `orchestration/checks.sh` passes.

For VTX-024's first pull request: the specification gains exactly the texts quoted under C2, C8 and C9 (C9's with N1), the five texts that C8 and C9 share once, and C4's wording with C2 in place of its wording without C2, and nothing else. An answer that is not accepted has its text taken out again before the merge. No code changes. The command does none of what the new sentences change, and each case of them was run against it to record what it does before the second pull request. `orchestration/checks.sh` passes.

For the acceptance commit of any answer with specification text: the specification gains exactly the text quoted under that answer. After it, the test of the kinds still passes, since no row beginning with `` | ` `` is added and no first cell changes.

For the follow-up tasks: the tests listed under "Follow-up", written first.

## Review
The reports are on pull request #41 in full. Under each review is what the next revision did about each point.

### First reports, at `9e47f0e`

**The specification guardian**: no objection to merging as Proposed once point 3 is fixed; first-row acceptance for C2, C3, C8 and C9.
1. **Which row each answer belongs to.** Fixed as asked: the header, the Question and each answer's status line.
2. **The Amendments table.**
   - O6 is added for C8 and C9.
   - O3 is dropped, and the reason is said.
   - The effect of C3 and C4 on ADR-0006's rationale is named.
   - The header's list agrees with the table.
3. **Nothing implemented or relied on before acceptance.** Fixed. The Follow-up says that C2, C8 and C9 are not implemented, and that no fixture relies on C2, C3, C8 or C9, until accepted. On C6 this record follows the board at `3aab317`, which holds C6 back too, and says so; the guardian would allow it.
4. **Dependencies and a status for each answer.** Fixed: the notes under the table of questions, and a status line on every answer.
5. **The owner** is told of each first-row acceptance. This is now said in the header and in each status line.
6. **Questions not asked.**
   - SIGXFSZ: now the open question, with a follow-up of its own.
   - Links in system directories as root: in C9.
   - The order of status 3 and status 2: C16.
7. **The old words** were confirmed by the guardian. The revision at `d7ed120` said that it reran the check on its own texts, in five combinations, with each old text found once. That was true of those five combinations only. In other orders of acceptance, two of its texts failed: row 2's old words occurred twice once C5 was applied, and C4 kept its wording without C2. The second reports found both, and they are fixed below.
8. **Merging as Proposed** once point 3 is fixed. Nothing to change.

The guardian's points on single answers:
- **C1:** reworded so that it holds with C2.
- **C2:** row 0's wording now matches the bullet. The reason for deferring `--version` is now ROADMAP's requirement of a versioning ADR.
- **C3:** the advice line and the specification's sentence are reconciled in the answer.
- **C4:** "on a usage error it reads no source and creates no file", with a wording for each case of C2.
- **C5:** the list is an example, speaks of the compiler rather than the two commands, and no longer presumes C8 or C9.
- **C8:** O1's new sentence defers to the bullets below. A link to the source, like a hard link, is said to be refused though nothing would be lost.
- **C9:** "when it looks just before the rename", and the residual on links answered by (b′).
- **C12:** narrowed as suggested, with "not status 0 or 1" kept and other reported failures kept as status 2. A limit on open files is dropped as an example, because a small one stops the loader before the command starts (127).

**The reviewer**: changes requested.
- **R1:** fixed as asked, with one correction to its evidence.
  - (b′) is added and recommended.
  - What (b′) misses is named.
  - The statements about the two compilers are corrected from new traces.
  - C9's text, "what a user would see change" and the follow-up's tests are corrected.
  - The revision at `d7ed120` "corrected" R1's evidence, and that correction was itself wrong. It said that through gcc, ld did not replace a link to standard output because ld's standard output was collect2's pipe. There is no such pipe, and ld's rule is the size of what the output names (S1 below). R1's statement holds when standard output is a non-empty file.
  - Also recorded then, and confirmed since: ld removes a link to a FIFO after its write fails, and writes through a dangling link, creating its target.
- **R2:** fixed. C1 says what each form contains, and C4 has a wording with C2 and one without.
- **R3:** fixed. C5's list is an example.
- **R4:** fixed. The follow-up's tests are corrected, the full-pipe test is named and its rewrite under the cap given (measured: 200 headers of 1,000-byte names make 210,784 bytes), and the 16 MiB case is to be ignored by default.
- **R5:** fixed. C2 gives `--help` status 2 when the usage cannot be written, from the majority of tools observed with `/dev/full`. C13 is for standard error only.
- **R6:** fixed. C12 is narrowed, and SIGXFSZ is the open question, reproduced under dash: status 153, a 512-byte temporary file left, the output unchanged.
- **R7:** fixed.
  - The amended rules in the header and in the table now agree.
  - T1 is quoted as it reads.
  - 1,852,844 KiB is given as 1.77 GiB.
  - The sentence on sticky directories is corrected; it is from memory, since it needs a second user.
  - A link to the source is said to be refused though nothing would be lost.
  - C4's sentence is limited to a usage error.

### Second reports, at `d7ed120`
**The specification guardian**: no objection to merging as Proposed; first-row acceptance for C2, C3, C8, C9 and C12.
- **C4 with C2 accepted later:** fixed as asked. C2's specification text now includes replacing C4's wording without C2 by its wording with C2, and "Applying the texts" states the rule.
- **Row 2's shared old words:** fixed as asked. They are now "for `build` only, an output that cannot be written", which occurs once in every order. Item 7 above is corrected.
- **"C8 and C9" in the race line:** fixed as asked. It now says "the checks above of what the output path names", which holds whichever of the two is accepted.
- **C8 and C9 on a link to the source:** fixed as asked. C9's last sentence now ends "is replaced unless another bullet of this section refuses it".
- **C9, a link to a directory:** fixed as asked. (b′) refuses it, which "what a user would see change" now says, with a test in the follow-up. Today it is replaced, observed. ld also replaces it, and rustc refuses it.
- **C9, a link whose target cannot be examined:** fixed as asked. Both cases, a loop and a link through a directory with mode 000, were run against today's command, which replaces the link (status 0). (b′) recommends the same, and C9's text says so. C8 says that such a link is not known to be the source.
- **C12:** fixed as asked.
  - It is relabelled as changing accepted text: the status line, the header, the Question, the table of questions, the Follow-up and the handoff's line for VTX-011.
  - Its first-row acceptance is said.
  - The command's 3 and 134 under `ulimit -v` were rerun here.
- **C6:** fixed as asked. The status line says that C6 waits for acceptance, under the board, which governs.
- **C1, C2, C3, C13, C16, the open question:** no objection; nothing to change.

**The reviewer**: approved with suggestions.
- **S1:** fixed as asked, after rerunning the cases, with ld on its own and through gcc, on empty and non-empty files.
  - The trace has no `pipe` or `pipe2` call. ld's `newfstatat` through the link sees the redirected file.
  - On its own, ld writes 4,616 bytes into an empty file and keeps the link. Through gcc it writes 15,768 bytes.
  - With `>>` on a non-empty file, ld unlinks the link and creates a regular file there.
  - A link to an empty regular file is written through, its target overwritten. A link to a non-empty one is replaced.
  - C9's evidence and summary are rewritten, and so is the R1 entry above. The handoff is corrected.
  - Also found in the rerun:
    - ld replaces a link to a directory, since a directory's size is not 0 here.
    - ld fails (status 1) on a loop of links and on a link through an unsearchable directory.
    - rust-lld unlinks an existing regular output before it renames its temporary file over it.
    - rustc refuses a link to a directory.
- **S2:** fixed as asked, the same as the guardian's point on C8 and C9, and the case of a target that cannot be examined.
- **S3:** fixed as asked.
  - The race line now says "the checks above".
  - C2 says that `ls` and `cat` here are uutils coreutils 0.10.0 (`ls --version`). That GNU coreutils would also fail is marked as from memory.

**The application of the texts**, rechecked as both reports did, with a script that applies each acceptance as a commit:
- **What it covers:** the 512 subsets of the nine units with text (C3 and C4 as one), each in the order of the answers' numbers and in reverse, 1,024 runs. Then 5,000 random orders.
- **The rules of `d7ed120`:** 320 of the 1,024 runs failed. 192 found row 2's old words twice, and 128 left C4 without C2's wording. 272 subsets ended differently in the two orders. That is what the guardian found.
- **The rules of this revision:** no run failed, in either set of orders. Every old text and anchor occurred once in the whole specification when applied, the 14 kinds were unchanged in all 1,024 runs, and the two orders of every subset ended in the same specification.

### Third reports, at `0560e71`
The record merged at this head, as `9fa4443`, with every answer Proposed.

**The specification guardian**: no objection to merging as Proposed; first-row acceptance for C2, C3, C8, C9 and C12. Its script applied the texts in all 512 subsets, in both orders, and found no fault.

**The reviewer**: approved with three suggestions, all P4 and all on wording. The coordinator deferred each to the acceptance of the answer it concerns.
- **N1:** C9's "because the links form a loop or a directory on the way may not be searched" reads as naming the only two ways a target cannot be examined. For VTX-024.
- **N2:** the reason that `EACCES` "does not arise for root" holds only under ordinary permissions. For VTX-024.
- **N3:** C1's placement instruction said both "directly before" the bullet on `-o` and "before the bullets of C2, C3 and C4 if they are there", which cannot both hold once one of those is there. The instructions of C2 and C3 end with "otherwise", and C1's did not. Made by VTX-023, below.

### VTX-023: twelve answers put forward for acceptance
This change puts forward the answers that are what the command already does: C1, C3 with C4, C5, C7, C10, C11, C12, C13, C14, C15 and C16. It does not accept them. The coordinator does, after a specification guardian's report and a reviewer agent's approval of exactly this change, with a report to the owner of those of the first row.
- **The specification** gains the texts quoted under C1, C3, C4 (its wording without C2), C5, C12, C13 and C14, and the change to its header that "Amendments" prescribes, by the rules of "Applying the texts". Nothing else in it changes.
- **The status lines** of the twelve answers say which row each needs and that VTX-023 puts it forward. They no longer say what may be done before acceptance. Each begins "**Status:** Proposed.", and the acceptance changes that word to "Accepted" and adds the date and the pull request. The header and the table of questions say which task puts each answer forward.
- **N3:** C1's instruction now reads "directly before the bullets of C2, C3 and C4 if any of them is there, and directly before "- `-o` is required…" otherwise", like those of C2 and C3.
- **The texts that remain**, of C2, C8 and C9, are unchanged. "Applying the texts" now says where C2's bullet goes among those that are there, that C2's acceptance replaces C4's wording, and that the header does not change again. The check of the rules is under that heading.
- **The command** was run against each sentence the specification gains: 81 cases, none in disagreement. The handoff of VTX-023 lists them.

### Reports at `147a98d`, pull request #45
**The specification guardian**: no objection to accepting all twelve, by the first row for C1, C3 with C4, C5, C12, C13 and C14 and by the second for C7, C10, C11, C15 and C16. Two optional corrections, both taken:
- **C5:** "`check` and `build` write nothing to standard output" left a usage error uncovered, since a usage error is neither command. The quotation and the specification now read "`check`, `build` and a usage error write nothing to standard output". This holds with C2, whose `--help` and `-h` are not a usage error by C4's wording with C2.
- **C12:** "it does not then exit with status 0 or 1" could be read to forbid a compiler that recovers from a shortage and finishes. The quotation and the specification now read "if it cannot finish its work for want of them, it does not exit with status 0 or 1". C12's status line, its option (c), its answer and the table of questions say the same.
- **On the record:** "Amendments" now gives C12's effect on ADR-0006's consequence "Status 3 after a clean `check` is a compiler defect by definition". It also separates the amendments in force once the twelve are accepted from those of C2, C8 and C9, which stay proposed, and the header's "Supersedes" says the same.

**The reviewer**: approved with one suggestion.
- **F1 (P3):** the same gap as the guardian's first correction. The reviewer proposed to close it in VTX-024; the coordinator took the guardian's wording now instead, so that the accepted text does not leave the case open in the meantime.

The command was run again for the new sentence on standard output: 32 usage errors, each with standard output a pipe and then a regular file, all status 2 with nothing written. The texts were applied again with the corrected quotations. The handoff of VTX-023 gives both.

### VTX-024: four answers put forward for acceptance
This change puts forward C2, C6, C8 and C9, the answers that change the command. It does not accept them, and it changes no code. The coordinator accepts each, after a specification guardian's report and a reviewer agent's approval of exactly this change, with a report to the owner of C2, C8 and C9, which are of the first row. Each can be accepted or refused on its own.
- **The specification** gains the texts quoted under C2, C8 and C9, the four texts that C8 and C9 share, once, and C4's wording with C2 in place of its wording without C2, by the rules of "Applying the texts". Nothing else in it changes. The header stays as VTX-023 left it (rule 4).
- **The status lines.** Each of the four begins "**Status:** Proposed." and says its row, that VTX-024 puts it forward and what its change adds, and what the command as VTX-010 merged it does instead. The header has a line for each of the four. The acceptance of an answer changes "Proposed." on its two lines, and the lines for the date, the reports and the pull request.
- **N1**, from pull request #41: C9's quotation, and with it the specification, reads "for example because". C8's option (b), C9's option (b′) and C9's list of what a user would see say the same, (b′) names `ENOTDIR`, and the Follow-up tests a link through a regular file.
- **N2**, from pull request #41: the third reason of (b′) now holds "under ordinary permission checks". It also says what is left where something other than the file modes decides access (from memory, not checked): a link in `/dev` whose target root may not examine is replaced.
- **G1**, from pull request #45: "Supersedes" says which of C2, C8 and C9 amend each of O1, O2 and O6, and that until one of them is accepted O1 and O2 stand as written and O6 as the twelve accepted answers amend it. It reads true before and after their acceptance. "Amendments" says the same of its second table, and that C2 also changes C4's wording in the specification.
- **C2 against C5's sentence on standard output.** Read together in the specification, they do not contradict each other. C4's wording with C2 takes `vertex --help` and `vertex -h` out of the usage errors, so C5's sentence does not cover them. With C2, every command line is one of the two forms, `--help` or `-h`, or a usage error, so standard output is stated for every outcome. The reviewer of pull request #45 suggested saying it once, of the whole compiler, in section 6.1. That rewording is proposed in VTX-024's handoff and not made.
- **The command** was built and run against each new sentence: 60 cases, every one as this record's account of the command before the four are implemented led me to expect. In 24 of them the specification asks for something else once they are accepted. In one more it is not settled: `vertex --help` with standard output closed, where the Rust runtime puts `/dev/null` on descriptor 1 before the command starts (traced). The handoff of VTX-024 lists the cases. The next revision, after the reports on pull request #50, makes C2's text say that this case is open: the status is 0 or 2.

### Reports at `adce2e3`, pull request #50
The reports are on pull request #50 in full. Under each is what the next revision did. Every status line of C2, C6, C8 and C9 still says Proposed after it.

**The specification guardian**: no objection to C6; no objection to C2, C8 and C9 once its corrections are made. First row for C2, C8 and C9, second for C6.
- **The interval** (its section 1). Made as asked:
  - "Consequences and risks" says how the command departs from the text of each of C2, C8 and C9 that is accepted, until VTX-024's second pull request merges, that this is a defect of the command, and which test pins C2's departure. It says the same of C6 in its own terms: no departure from the specification, but one from the record's answer.
  - The Follow-up's line for VTX-011 says that fixtures for C2, C8 and C9 wait for that pull request.
  - The statement of a departure under "Question", about C3 and C4, now says they were accepted together.
- **O7** (its section 2 and point 3.2). Made: a fifth text shared by C8 and C9 changes section 6.1's restatement of O7. O7 is named in "Supersedes", in the table of questions, in the status lines of C8 and C9, and in "Amendments", with the guardian's sentence.
- **"Acts on whatever is there then"** in the line on looking and renaming: taken, in the quotation and the specification.
- **Standard output closed** (point 3.1). Its sentence is in C2's quotation and the specification: "If standard output is closed when the compiler starts, the status is 0 or 2." C2's answer says why the case is left open, and C13's answer agrees.
- **What `--help` does besides the usage** (point 3.3). "It creates no file" is in C2's bullet as "Neither creates a file", since the bullet has two subjects. The line for VTX-011 says that no fixture asserts an empty standard error for `--help` or `-h`.
- **Looking fails on the output's own name** (point 3.4). Its optional sentence for C9, "If it cannot look at what the output path names, for a reason other than that nothing is there, it exits with status 2 after the four phases", is not taken.
  - The command meets it in the cases found: a 300-byte output name (`ENAMETOOLONG`) and `locked/out` in a directory of mode 000 (`EACCES`) each give 2 and leave no temporary file, because making the temporary file or the rename fails.
  - But C8 uses "what the output path names" for what is there after links are followed. Read that way, the sentence would refuse a link whose target cannot be examined, and C9's last sentence replaces that link. Row 2 already gives 2 in the cases found.
- **The record and the handoff** (its section 4). The handoff's points are made there.

**The reviewer**: changes requested.
- **F1 (P2, blocks C2)**, standard output closed: made with the guardian's sentence, the one of the reviewer's two that leaves the case open. The second step tests nothing for that case (Follow-up).
- **F2 (P3)**, O7: made as the reviewer proposed, with the fifth shared text. Its old words, "because the output cannot be written,", occur once in every order and subset.
- **F3 (P4)**: the line for the evidence names pull request #50 and the reports, and so does the line for the reviewers. The handoff's lists of what comes out on a refusal, and its sentence on the board and the README, are corrected.
- **Out of scope**, the same cause as F1: `exec 0<&-; vertex check /dev/stdin` exits 1, where a compiler written in C would report unreadable input with status 2. That is in text already accepted, and the coordinator tracks it separately. Nothing here changes it.

The texts were applied again, with the counts under "Applying the texts". The command was run again on the cases the new sentences touch: 65 cases, every one as expected. With standard output closed, `--help` and `-h` give 2 today and may give 0 or 2. Neither creates a file today. The two probes above give 2.

### VTX-024: the four answers implemented
This change implements C2, C6, C8 and C9 in `tools/cli/`, tests first, and changes no quotation, no answer and no status line. It puts forward C17 and C18, which the guardian of pull request #53 asked for, and its command follows them as proposed. In this record it adds:
- to the interval paragraph of "Consequences and risks", the case its account of C8 left out (a hard link or a symbolic link to the source), and the sentence on the end of the interval;
- C17 and C18, with their lines in the header, their rows in the table of questions, and their paragraphs in "Follow-up" and "Amendments". C18 was first written with answer (b), the rename decides, and rewritten with answer (a) after the guardian's report on `fa8fb9b`;
- this entry.

What it implements:
- **C2.** `vertex --help` and `vertex -h`, each alone, write the usage to standard output with status 0, and status 2 with a line on standard error when the write fails; with anything after them they are a usage error. The usage is written through a duplicate of descriptor 1, because Rust's `Stdout` reports a write that fails with `EBADF` as written. Without that, a standard output open only for reading gave status 0, which the guardian and the reviewer (F1) of pull request #53 found. Tests: `help.rs` (5), including that case; `usage.rs::help_with_anything_else_or_spelt_otherwise_is_a_usage_error`; two cases added to `usage.rs::each_usage_error_says_what_is_wrong`; unit tests in `arguments.rs` and `report.rs`. `usage.rs::a_command_that_does_not_exist_is_a_usage_error` no longer lists `--help` and `-h`. Standard output closed at the start is not tested, as the Follow-up says; probed, this command gives 0, since the runtime has put `/dev/null`, open for reading and writing, on descriptor 1.
- **C6.** At most 100 headers, then `vertex: <n> more error(s) not shown`, escaped as C5 says. Tests: `many.rs` (5, and the 16 MiB case ignored with its cost); `streams.rs::a_full_pipe_holds_the_command_back_and_loses_nothing`, rewritten as the Follow-up says (200 names of 1,000 bytes, 101 lines); a unit test in `report.rs`.
- **C8.** The device and inode are taken from the open source when it is read, and compared with one `stat` of the output path, links followed, just before the rename. Tests: `same_file.rs` (8), including the hard link, the symbolic link to the source, and a pipe that is both the source and the output; unit tests in `output/tests.rs` and `source.rs`.
- **C9.** The same `stat`: anything but a regular file is refused. Tests: `not_regular.rs` (12); unit tests in `output/tests.rs`.
- **C18**, proposed, answer (a). When the `stat` fails for a reason other than that nothing is there, an `lstat` of the entry: a link is replaced (C9), nothing there goes on to the rename, an entry that is not a link is judged by the same rules, and one that cannot be examined either is refused. Tests: `unexaminable.rs` (2); unit tests in `output/tests.rs` of the function that decides, for every branch. Until `fa8fb9b` the command let the rename decide; the guardian of pull request #53 found that this gave up C8's and C9's guard when the look fails, and the coordinator took (a).
- **C16.** `internal.rs::a_failure_after_checking_comes_before_an_output_that_may_not_be_replaced`.

What was run:
- Every integration test of this change, as at `4d2a911`, was run on the command built from `108f541`, the command before the change. The 22 that test a case these answers change failed there. The 75 that test cases they leave alone passed, and 2 are ignored, as at the head. All of them pass at the head.
- The unit tests were not run on the command before the change, since they call functions it does not have.
- `help.rs::a_usage_that_cannot_be_written_to_a_standard_output_open_only_for_reading_is_status_2` was also run on the change before its fix, at `d1cc4c7`, where it failed with status 0.
- The tests of C18's answer (a) were run on the command of `fa8fb9b`, before it changed, and committed failing as `bb0ae76`. The refusals of `unexaminable.rs` and of the unit test failed there with the rename's reason. The rejected source and the link through a directory that may not be searched passed, as they do after.
- The first step's 65 cases, rerun on the new command, each give what that step's handoff says they must.

The handoff of this step, `docs/handoffs/VTX-024-command-changes.md`, gives the failures, the rerun and the measurements.

### Reports at `a454fab`, `fa8fb9b` and `7e5b45e`, pull request #53
The reports are on pull request #53 in full, with the coordinator's dispositions. Each is a same-vendor agent review, not an independent one. Under each is what the next revision did. The pull request merged at `7e5b45e`, as `f9cb929`, with C17 and C18 Proposed.

**The specification guardian, at `a454fab`**: an ADR is needed, second row, Proposed being enough, for two cases the specification leaves open; no objection once the named corrections are made. It built and ran nothing.
- **C2 with standard output open only for reading** (its point 3): a probable departure, since Rust's `Stdout` reports `EBADF` as a write that succeeded. The coordinator ran it (`vertex --help 1</dev/null` exited 0), and it was fixed as the guardian's first option, tests first: `d1cc4c7` adds the failing test, and `4d2a911` writes the usage through a duplicate of descriptor 1.
- **Two cases where the text is silent** (its point 4): recorded as C17 and C18, Proposed, second row, in `19f2302`.
- **The Review entry** (its point 1): `same_file.rs` has 8 tests, not 7, and "Each test of a case these answers change failed on the command before the change" was said of a test never run there. Both corrected in `19f2302`, after every integration test was run on the command of `108f541`: 22 failed, 75 passed and 2 were ignored.
- **The end of the interval** (its point 1): the sentence that the interval ends with the merge of pull request #53, added in `19f2302`.
- **No record needed** for checking C8 before C9, or for the wording of `--help x`: nothing changed.

**The reviewer, at `a454fab`**: changes requested.
- **F1 (P2, blocking)**: the guardian's case of C2, reproduced (`write(1, …) = -1 EBADF`, then status 0). Fixed by `d1cc4c7` and `4d2a911`; `268fbc5` makes the test also run the reviewer's probe, the shell's `1<` on a file that holds a line.
- **F2 (P3)**: the count of `same_file.rs`. Fixed in `19f2302`.
- **F3 (P3)**: a unit test's directory had no guard. `2ffc1fe` adds a test-only `Scratch`, removed on drop and named at random.
- **F4 (P3)**: the FIFO cases of `not_regular.rs` waited with no limit. `a8da0ba` runs them under a limit of 10 s.
- Also: 210 cases of its own, on the new binary and on that of `108f541`; the mutation list, 56 of 62 caught, and 13 of its own 15; the prober's oracle at seed 7, 0 failures on the new binary and 1,029 of 3,600 on the base.

**The guardian, at `fa8fb9b`**: its conditions of `a454fab` met; an ADR needed for C17 and C18, second row, recorded as Proposed; no objection to merging once a clause is added to the interval sentence; not yet a verdict that C18 may be accepted as written.
- **C2 after the fix**: no objection. `--help >file` under a file-size limit is killed by SIGXFSZ at its default, which is new with C2. The record's open question on file size says so, from `83073f0`; VTX-025's board entry is the coordinator's.
- **The wording of C17 and C18**: the header and the paragraph after "Question" said that the specification decides neither. Reworded in `83073f0`: C17 records a reading of section 6.3 for a case its words do not name, and C18 fills a gap. The header says both were met implementing C8 and C9.
- **C18 weighed unfairly**: answer (b), the rename decides, gave up C8's and C9's guard where the look fails, to save one system call. The coordinator took (a): tests first, committed failing as `bb0ae76`; the second look in `3f32bd8`; C18 rewritten in `83073f0`.
- **The clause for the interval sentence**, for the case answer (b) left to the rename: not needed with (a). The sentence has no exception.
- C17 may be accepted under the second row once its wording is fixed.

**The reviewer, at `fa8fb9b`**: approved with one suggestion. The approval was not used to merge, since the head moved.
- **F1 to F4**: resolved, each checked again; among the checks, an `EMFILE` injected into the duplicate of descriptor 1 gives status 2.
- **F5 (P3)**: the header and the paragraph after "Question" disagreed with C17's row, its option (a) and "Amendments" about whether the specification decides C17. The same point as the guardian's on wording, fixed in `83073f0`.
- **N2**, a mutation that takes a failed duplicate for a usage written, survives: no test reaches it without fault injection, and the injected `EMFILE` shows the code right. It is among the survivors below.
- Also: C17 matches the code under an injected failure of `fstat` (`EIO`), C18's four cases match the code, and 74 of 83 mutations were caught.

**The guardian, at `7e5b45e`**: an ADR needed, second row, with C17 and C18 Proposed and the command following them; no objection to merging. For acceptance, C17 leaves the meaning of the language alone as written, and C18 does once one sentence is added.
- **The sentence for C18**: "Its status 2 is section 6.3's, for a failure to write the output that the operating system reports, the sentence C17 reads for the source; C18 adds no ground of refusal to section 6.1." Without it, C18's "refused" reads as a new ground of refusal in section 6.1, which would be specification text, of the first row. The coordinator deferred it to the change that puts C17 and C18 forward for acceptance, which makes it (the next entry).
- **C17's status line**, optional: it cited the third row of the skill's table, which is for undecided cases, while C17 is a reading of section 6.3. Deferred and made the same way.
- The interval sentence is true without the clause, and the sentence on `--help` under a file-size limit is in the right place.

**The reviewer, at `7e5b45e`**: approved with one suggestion.
- **F6 (P4)**: C18's "What a user would see change" was untrue of `locked/out`, whose reason does not change, because creating the temporary file fails before any look. Deferred to the change that puts C17 and C18 forward for acceptance, which makes it.
- It would approve C17 and C18 for acceptance once F6 is fixed, and asked that the acceptance add the guardian's report on `fa8fb9b` to "Decision evidence". Made the same way.
- Also: 28 outputs, each with an accepted and a rejected source, on the binaries of `7e5b45e` and `fa8fb9b`, with the same status in every case; every branch of C18 by an `EIO` injected into `statx`; C16's order with three outputs that C18 refuses; 89 of 98 mutations caught.

**The mutation survivors at `7e5b45e`**, 9 of 98 in the reviewer's run, every one argued before the merge:
- the six of VTX-024's handoff: the identity taken from the path and not from the open file; the temporary file's `keep` removed after the rename; a failed `sync_all` ignored; a block device given the generic reason; a refusal of another kind of error; C6's closing line not escaped;
- the reviewer's three: R3 and R15, which its reports describe as the look made before the temporary file is created (it differs only in timing) and a failed `fstat` ignored (it cannot fail on an open descriptor), without saying which number is which; and N2, above.

**Not checked**, by either agent: nothing was run as root; no file system but tmpfs was tried, so no FUSE, NFS or overlayfs; the transient and two-failure branches of C18 were produced only by fault injection; the race between the look and the rename was not tested. The guardian built and ran nothing.

### VTX-024: C17 and C18 put forward for acceptance
This change puts forward C17 and C18, which pull request #53 merged as Proposed. It does not accept them. The coordinator does, by the second row of `.claude/skills/vertex-rfc/SKILL.md`, after a specification guardian's verdict that each leaves the meaning of the language alone and a reviewer agent's approval of exactly this change. Each can be accepted or refused on its own. This change touches the record and VTX-024's handoff only: no code, no specification text, no quotation, no accepted answer, and no status line but those of C17 and C18, which this change leaves Proposed.
- **C18's sentence** (the guardian, at `7e5b45e`): in its words, where the answer says that an entry that cannot be examined either is refused, with the command's line, which says the same. Its table row, its status line, its option (a), "Supersedes", "Follow-up" and "Amendments" now say what the sentence says, where they called the case a refusal in a way that read as a ground of section 6.1. "Decision authority" says that C18 is of the second row with that sentence.
- **F6** (the reviewer, at `7e5b45e`): "What a user would see change" names the three cases whose reason changes and says that `locked/out` does not change. Checked on the command built from `f9cb929`, as uid 1000, through `orchestration/capped`: the 300-byte name, `file/` and `ok.vtx/` each give status 2 with `cannot write the output: it cannot be examined: …`, and `strace` shows the two looks and no `rename`; `locked/out` gives 2 with `Permission denied (os error 13)`, and `strace` shows the creation of the temporary file failing with `EACCES` and no look. In each case the directory, the source and `file` are unchanged and no temporary file is left, and with a rejected source each gives 1. At `fa8fb9b`, too, the temporary file is created before the look, so `locked/out` gave the same there; that is read from the code, not run.
- **C17's status line** (the guardian's optional fix, at `7e5b45e`): the command follows section 6.3, which C17 reads, before acceptance and after, and not a proposed answer under the third row. The table's row and the note under the table say the same. C17's "Today" said that no failure of `fstat` had been produced; it now says that none has been without fault injection, and gives the reviewer's injection on `fa8fb9b`.
- **Worded for acceptance**: the header's line for C17 and C18, the Date, "Reviewers" (three entries for pull request #53), "Decision authority", "Decision evidence" (the reports on `a454fab`, `fa8fb9b` and `7e5b45e`, and a line for the acceptance), the two rows of the table and the note under it, "Follow-up", "Amendments" and "Supersedes" are each true before and after the four words below change.
- **The interval**: "Consequences and risks" says that pull request #53 merged on 2026-12-09, as `f9cb929`, so the interval is over. What the paragraph says the departures were is unchanged.
- **This entry and the one above.**

**What the coordinator changes to accept.** For each answer accepted, `Proposed.` becomes `Accepted on <date> in pull request #<n>.` on its two lines:
- C17: its line in the header, `- C17: Proposed.`, and its status line, which begins `**Status:** Proposed. Second row: no specification text. Proposed by VTX-024`;
- C18: its line in the header, `- C18: Proposed.`, and its status line, which begins `**Status:** Proposed. Second row: no specification text, and no ground`.

Until the acceptance, `grep -n -E '^  - C1[78]: Proposed\.$|^\*\*Status:\*\* Proposed\.' docs/decisions/0010-command-behaviour.md` finds exactly those four lines, since every other answer says Accepted. The number of the pull request goes in one other place, the last line of "Decision evidence", in place of a placeholder of three capital letters N after `#`; until it is filled in, `grep -n '#N[N]N' docs/decisions/0010-command-behaviour.md` finds that one line, and this sentence does not match it. Nothing else in the record changes for the acceptance.

**What was run for this change.** The quotations of specification text are those of `f9cb929`: the script of VTX-024's first step that applies them, run on this change, extracts the same 38 texts, old texts and anchors as from the record at `f9cb929`, and gives the same result, the specification on `main`. `git diff f9cb929 -- docs/specification/` is empty. VTX-024's handoff gives the commands.
