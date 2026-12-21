# ADR-0016 — A limit on open files and standard error's state: which sentence of section 6.3 gives the status
Status: Proposed. One answer, V1, put forward by the first row of `.claude/skills/vertex-rfc/SKILL.md`, in two wordings, A (recommended) and B. It is not accepted, nothing is implemented, and no conformance fixture or release statement relies on it. Only an accepted record binds.

Date: 2026-12-21 (proposed on branch `docs/VTX-034-adr-0016`, from `main` at `f6abea0`).
Authors: Claude (Claude Code; implementer agent; task VTX-034)
Reviewers: none yet. No specification guardian and no reviewer agent has reported on this record. Any review it gets from a Claude agent is a same-vendor agent review, not an independent one.
Decision authority (owner or delegated agents): the owner ruled on the question on 2026-12-17, in the coordinator's session, as the coordinator reports on issue #102 ("The ruling"). This record writes the ruling down with the text it needs. The coordinator accepts it, under GOVERNANCE.md ("Delegated engineering authority"), by the first row: a specification guardian's report of exactly what changes for a user, a reviewer agent's approval of the accepting pull request's exact head, and a report to the owner, who may overrule it.
- Which record that acceptance needs: this ADR, by the first row's procedure. The owner answered on 2026-12-18, as the coordinator reports in pull request #110 (comment 7857197181, "the owner's answer on F4"), that an ADR with the first row's procedure is enough for ADR-0014 and this record. The answer covers these two records only, and another record does not inherit it; `GOVERNANCE.md` and the RFC skill are unchanged.

Decision evidence (PR and reviewed SHA): this record, proposed in a pull request of its own, merges as Proposed at the head a reviewer agent approves. V1's acceptance, with its specification text applied, is a later pull request of its own. No code changes under VTX-034.

Supersedes: none. V1, once accepted, amends ADR-0010 C13 in either wording, and ADR-0010 C12 in wording A, as section 6.3 states them; through C12, wording A also extends ADR-0010's amendment of ADR-0009 Z4 and of ADR-0006's consequences ("Amendments"). ADR-0010 is not edited.

## Question
At a limit on open files, where the `vertex` command's status changes with whether standard error can be written when it starts, does C13 make that a departure, or does the limit give the status, and by which sentence of section 6.3?

## Context
### The two sentences
Section 6.3 of the specification at `f6abea0`:
- **C13**, line 399: "The status does not depend on whether standard error can be written. When it is closed, or is a pipe whose reader has gone, the compiler exits with the status it would otherwise have exited with, and what it could not write is lost; a write that blocks makes the compiler wait, as any write would (C13). This is the rule of section 5.2 for a trap."
- **C12 and the general sentence**, line 413: "The memory and the time a compiler needs, and the threads and processes it starts, are not specified, and neither is what happens when it cannot have them or exceeds a limit set on them, except that, if it cannot finish its work for want of them, it does not exit with status 0 or 1 (C12). Any other failure to read the source or to write the output that the operating system reports to the compiler, such as a full disk or a quota, is status 2."

C2, line 289, gives `vertex --help` and `vertex -h` "status 2 if the usage cannot be written".

### Where the question comes from
A Claude specification guardian agent (G75g-1) and a Claude reviewer agent (R75e-1) raised it on pull request #75, and the coordinator opened issue #102. ADR-0012 left it open and forbade any fixture or release statement to assume an answer (W4's status, line 459; "Which rows depart from accepted text", line 514; the limitation statement, line 1031; "Follow-up" 6, line 1058).

### What ADR-0010 decided about open files
ADR-0010 kept open files out of C12's list on purpose. Its first draft said "the other resources of the operating system", which also covered "a full disk, a quota, the size of a file and open files, which row 2 makes status 2" ("How wide the text is", line 768). It then said: "A limit on open files could not be shown giving status 2 here. With 3 descriptors the dynamic loader fails before the command starts (exit 127 …), and with 4 the build succeeds. The general sentence covers it when the command meets it." (line 770). Its review notes: "A limit on open files is dropped as an example, because a small one stops the loader before the command starts (127)" (line 1103).

The rows below show the command meeting the limit after its loader, at limits of 4 to 8, and reporting it with status 2.

### Why the status changes with standard error's state
In every row, the two starts differ in how many descriptors are free, not in a write that failed (the coordinator's analysis, issue #102, comment 7808143789):
- With descriptor 2 open only as a path, the Rust runtime opens `/dev/null` for it. That open lands on 3 and stays there, so one number fewer is left under the limit, and a later open fails with `EMFILE`. The row gives 2 where the row with descriptor 2 usable gives 0 or 1. Where standard error can show it, E70's rows at a limit say "cannot read the source: Too many open files (os error 24)" (600 rows) or "cannot write the usage: Too many open files (os error 24)".
- The fixed command (B2R) puts a placeholder of its own in place of a descriptor that is only a path. That leaves one number more than the paired start, which is the other direction: 0 or 1 where the row with descriptor 2 usable gives 2.
- At a limit of 3, with descriptor 2 closed, B2R gives 2, as W2's second paragraph says. With descriptor 2 usable, the C library's loader finds no free number and ends the process with 127 before any of the compiler's code runs (issue #94).

`--help` and `-h` read no source and write no output, so the general sentence does not reach them. At a limit, the command reports "cannot write the usage: Too many open files (os error 24)" and gives 2, which is C2's status. Which call met the limit while the usage was written was not traced for this record.

### The rows
Every count below was taken from stored rows. Nothing was measured again for this record. `docs/handoffs/evidence/VTX-034-rows.py` recounts them from E66's and E70's rows, against counts typed from `docs/handoffs/evidence/VTX-026-matrix-summary.md` and issue #102 before it first ran. Its output is `docs/handoffs/evidence/VTX-034-rows.txt`, and every expected count matched.

**Which revision each row is from.**
- **E66 and E70** ran on two commands (`VTX-026-matrix-summary.md`, "What was built and run"):
  - today's command, built at `63a9aa2`, whose `tools/cli` is `c3c769c`'s: debug `52b4471a…`, release `8767d8d6…`;
  - B2R, the same with `VTX-026-b2r-amendment.patch`: debug `fcff7836…`, release `5e3840e9…`.
- **VTX-026's implementing step** (pull request #105, head `48a93d9`, unmerged) built the command at `215b79d`. The code is the same at its later commits, which add a test and documents (`vertex-evidence/VTX-026/try-094/RESULTS.md`, sections 1 and 4).
  - Its release binary is B2R's byte for byte (`5e3840e9…`). Its debug binary differs from B2R's in 22 bytes: the build ID and two line numbers of panic locations.
  - It ran E66's matrix again: 0 of 104,760 debug and 18,360 release rows differ from E66's B2R rows in E66's fields. So the E66 rows below are also the rows of #105's command, as measured.
  - E70 was not run again on it. For #105's command, the E70 rows rest on the release binary being identical and on the debug binary's 22 bytes, which are argued to hold no code; that is not measured.
- **#98's second case** was measured on #105's head `48a93d9` by a Claude reviewer agent (R105-5), and on the build of `215b79d` by the implementer agent (`try-094`, `logs/count-probe.txt`).

**Each row is paired** with the same binary's row in which descriptor 2 is usable and everything else is the same: environment, configuration or filter, limit, command line and build. The five command lines that name descriptor 2 are left out, as issue #102 leaves them out. Counts are per binary and over both builds unless they say otherwise.

| # | Rows | Count | `--help` and `-h` among them | Under today's text |
| --- | --- | --- | --- | --- |
| 1 | E66, no filter, both commands alike: 2 with descriptor 2 unusable, 0 or 1 with it usable | 95 a binary (61 debug, 34 release), the same rows in both. At limit 4: `uup` 9 a build, `ucp` 8, `cup` 9, `ccp` 8. At limit 5, debug only: `cpp` 6, `pcp` 7, `pup` 8, `upp` 6 | 12 debug, 8 release a binary | issue #102, open |
| 2 | E66, no filter, B2R only: 0 or 1 with descriptor 2 unusable, 2 with it usable | 39 (21 debug, 18 release): `cpp`, `pcp`, `pup` and `upp` at limit 4, 18 a build; `ppp` at limit 5, 3 | 2 a build | issue #102, open |
| 3 | E66, limit 3: 2 with descriptor 2 closed, the loader's 127 with it usable | B2R 120 a build, `dev` and `absent` 60 each; today's command 15 a build, `dev` `uuc` | B2R 16 a build; today's 2 | issues #94 and #102 |
| 4 | E70, no filter, both commands alike: 2 against 0 | 20 a binary: `uup` limit 4 (6), `pup` limit 5 (6), `upp` limit 5 (4), `ppp` limit 6 (4) | 2 a build | issue #102, open |
| 5 | E70, no filter, B2R only: 0 against 2 | 14: `pup` limit 4 (6), `upp` limit 4 (4), `ppp` limit 5 (4) | 1 a build | issue #102, open |
| 6 | E70, limit 3: 2 against the loader's 127 | B2R 12 (`uuc` 6, `puc` 6); today's 6 (`uuc`) | B2R 2 a build; today's 1 | issues #94 and #102 |
| 7 | E70, B2R under #98's filters: 2 against 0 | 66: 12 with standard error alone unusable, 54 with descriptor 0 or 1 as well | 6 a build | issue #102, open |
| 8 | E70, B2R under #98's filters, at a limit: 134 against 2 | 90: `uup` at limit 4 (12), and `ppp`, `pup` and `upp` at limits 5 to 8 (78); listed in "Issue #98's departures" | 30 | departures from C13 that v0.1 carries, issue #98 |
| 9 | E69, B2R, `close(2)` killed by a filter, no limit: 159 against 0 | 38: `uuc` 8; `ccc`, `cuc` and `ucc` 30 | | departures from C13 that v0.1 carries, issue #98 |
| 10 | #98's second case: the second `openat` of `/dev/null` refused (`strace` injection), no limit, `check ok.vtx` | standard error alone closed: 134 against 0; descriptors 0 and 2 closed: 134 (R105-5) | `--help` with 0 and 1 closed: 134 where today's gives 0 (no row with descriptor 2 unusable) | departure from C13 where standard error alone is closed, recorded on issue #98 on 2026-12-21 |
| 11 | E66, no filter, `dev`, limits 1 and 2, both commands alike: 134 with descriptor 2 closed, 2 with it usable, descriptor 0 or 1 closed in both | 135 a binary (105 debug, 30 release), the same rows in both: limit 1 `cpc`, `cuc`; limit 2 `ccc`, `cpc`, `cuc`, `pcc`, `ucc`; 15 each a build | | see below |
| 12 | E66, B2R, limits 1 and 2: 134 in every state with a descriptor closed ("row B") | debug: `dev` 200, `absent` 480; release (limit 1 only): `dev` 100, `absent` 180 | | issues #69 and #79, not fixed (ADR-0012, line 500) |

Rows 1 to 7 are issue #102's rows. Rows 8 to 10 are issue #98's departures from C13. Rows 11 and 12 were found while recounting, and are not in issue #102's list:
- **Row 11.** Under today's text, row 11 departs from C13 by ADR-0012's own reasoning at line 514: with standard error writable, the same start gives a status, so C13 decides. ADR-0012 lists the abort as row B, among the cases where issues #69 and #79 are not fixed (line 500), and does not count it among the departures from C13.
- **Row 12.** It contains row 11, and the rows where both runs abort.

No count for rows 11 and 12's release builds, or for row 11 at all, was written before the script first ran. The script prints them without asserting them, and says so.

## Requirements
1. Write down the owner's ruling, and neither strengthen nor widen it.
2. Decide every row of issue #102, in both directions, with `--help` and `-h` among them.
3. Do not decide in passing what other records leave open:
   - issue #94, and W2's question of whether an end before the compiler's own code is the compiler's;
   - ADR-0011's question of whether the status sentences reach a compiler ended by a signal.
4. Keep what C13 promises where no limit on open files is reached: the defect of issue #69 with standard error alone closed, W2's two references to C13, #98's rows 9 and 10, and ADR-0014's case of a write that succeeds and raises a signal.
5. Leave C13's line as it is: W2 and ADR-0014 cite it.
6. No code changes.

## Options
These are the three options the owner was given (issue #102, comment 7808143789), each with its strongest case and its cost against `PILLARS.md`'s order.

### Option 1: the limit gives the status
**Strongest case.**
- C13 is about a write: "otherwise" compares a run in which the write fails with the same run in which it succeeds.
- Read as a comparison of two starts that hold different descriptors, C13 promises what no start can keep without knowing its limit: the same status at `ulimit -n 4` whichever descriptor arrived closed.
- A limit on open files is a resource limit of exactly C12's kind.

**Correctness.** Status 0 or 1 is never claimed for work not done. None of #102's rows is a departure, in either direction.

**Cost.**
- C13 is narrower at a limit than a reader may have taken it to be. A script that closes standard error under a tight `ulimit -n` can see 2 where it saw 0.
- In the words the owner was shown, it also makes most of #98's departures conform (comment 7809085085, and "Issue #98's departures" below).

### Option 2: C13 governs
**Strongest case.** C13 is kept as a reader takes it today: the status never depends on standard error's state.

**What it needs, one of two:**
- **(a)** Make the command use descriptors the same way in every state of 0 to 2. That means closing or moving what the runtime opened above 2, before `main`, in `vertex-xfsz`, the one crate that may use `unsafe`. It needs a new amendment of ADR-0011 X3 and the matrices again: more code before the runtime, for starts at limits of four to six open files.
- **(b)** Carry the rows as a named departure, as v0.1 carries #98's.

**Cost.**
- Correctness: today's command already departs (rows 1 and 4), and so does the fixed one.
- Under (a), maintainability and security: more `unsafe` before the runtime.

**If the owner overrules this record for option 2 (N108-1, pull request #108).** The board says that an overruled record leaves the question open. This case does not fit that:
- the question is decided, with section 6.3's text unchanged;
- the rows of issue #102 are departures from C13, as it reads;
- the owner then decides whether v0.1 carries them, as it carries #98's, or whether the start is changed.

### Option 3: leave it open past v0.1
**Strongest case.** Nothing breaks: ADR-0012 already forbids any fixture to assume an answer.

**Cost.**
- Documented semantics (the fourth pillar): the release statement must say that the specification does not decide these rows.
- VTX-011's evidence names them as undecided.

## The ruling
The coordinator's report, issue #102, comment 7808288739, 2026-12-17, in its words:

"This is my report of the session. I put the three options of my comment above to the owner, with the first recommended. The owner chose: **"The limit gives the status"**: C12 names open files among the resources whose limits are unspecified (never status 0 or 1 for unfinished work), and C13 is clarified to be about a failed write only."

The analysis the owner was shown did not mention issue #98. The coordinator corrected it in comment 7809085085 (R108-1): "So the ruling, as worded, does more than I told the owner: it also settles most of issue #98's carried departures, by making them conforming. Whether that is wanted is not mine to decide."

The recommendation the owner chose had two parts (comment 7808143789):
1. "C12 names open files with the other resources: what happens at a limit on them is not specified, except that a compiler that cannot finish its work for want of them does not exit with status 0 or 1."
2. "C13 gains one clause saying what it compares: the status does not depend on whether a write to standard error succeeds; it does not promise the same status to two starts that differ in which descriptors are open where a limit on open files is reached."

## The answer
### V1 — At a limit on open files, the limit gives the status, and C13 does not compare the two starts
**Status:** Proposed on 2026-12-21. First row: it changes the text of section 6.3, ADR-0010 C13, and in wording A ADR-0010 C12.

**Question.** At a limit on open files, where the status changes with standard error's state, which sentence gives the status?

**Answer: the limit gives it (option 1, the owner's ruling).** Both wordings add the same first sentence to C13. They differ in where the status at a limit comes from:
- **Wording A**, recommended: C12 names open files. At a limit, what the compiler does is unspecified, except that it never exits with status 0 or 1 for work it could not finish.
- **Wording B**: C12 stays as it is, and the general sentence names the limit, so the limit gives status 2. C13's clause keeps a signal from replacing a status.

#### The texts
The C13 clause goes directly after C13's line, as two new lines of the same paragraph. C13's line stays byte for byte as it is.

The first sentence, the same in both wordings:

> At a limit on the files the compiler may have open (`RLIMIT_NOFILE`, which `ulimit -n` sets), the status can depend on whether standard error can be written, because a descriptor that is closed, or open only to name a file, when the compiler starts leaves another number of descriptors free.

**Wording A.** The second sentence of the clause:

> Where the compiler is run twice the same way, except that standard error can be written in one run and not in the other, and that limit keeps it from finishing its work in either run, what it does in each run is what sections 6.1 to 6.3 allow, C12 among them, and the two need not agree (V1).

C12's sentence, line 413, becomes the following. The general sentence after it is unchanged.

> The memory and the time a compiler needs, the threads and processes it starts, and the files it has open are not specified, and neither is what happens when it cannot have them or exceeds a limit set on them, except that, if it cannot finish its work for want of them, it does not exit with status 0 or 1 (C12, V1).

Against today's: "and the threads and processes it starts," becomes "the threads and processes it starts, and the files it has open"; "(C12)" becomes "(C12, V1)".

**Wording B.** The second sentence of the clause:

> Where the compiler is run twice the same way, except that standard error can be written in one run and not in the other, and that limit keeps it from finishing its work in either run, the status of each run is the one sections 6.1 to 6.3 give it, and the two need not agree; but the run in which standard error cannot be written is not ended by a signal where the other exits with a status (V1).

C12's sentence is unchanged. The general sentence, line 413, becomes:

> Any other failure to read the source or to write the output that the operating system reports to the compiler, such as a full disk, a quota or a limit on the files it may have open, is status 2 (V1).

Against today's: "such as a full disk or a quota" becomes "such as a full disk, a quota or a limit on the files it may have open"; "(V1)" is added.

**The header**, in the same commit. On `main` as it is at `f6abea0`:

> the Claude coordinator for ADR-0009, ADR-0010, ADR-0012 and ADR-0016.

> Decision records: ADR-0002 to ADR-0006, ADR-0008 to ADR-0010, ADR-0012 and ADR-0016 in `docs/decisions/`.

If pull request #111 (VTX-028's acceptance of ADR-0014) merges first, its header names ADR-0014, and the two lines become:

> the Claude coordinator for ADR-0009, ADR-0010, ADR-0012, ADR-0014 and ADR-0016.

> Decision records: ADR-0002 to ADR-0006, ADR-0008 to ADR-0010, ADR-0012, ADR-0014 and ADR-0016 in `docs/decisions/`.

**Applied to a scratch copy** (`docs/handoffs/evidence/VTX-034-apply-texts.py`, in memory). Each wording was applied to the specification at `f6abea0` and at #111's head `d5b4a69`. In all four cases:
- each old text and anchor occurs exactly once;
- each new text is this record's quoted line, verbatim, and occurs once after the change;
- C13's line, section 6.2 and every line that begins with "| `" are unchanged;
- the only lines marked `-` or `+` are the two lines of the header, line 413 (418 at #111), and the two new lines after C13. That is eight lines marked in each case: four for the two header lines, two for line 413, and the two new lines (`docs/handoffs/evidence/VTX-034-apply-texts.txt`).

#### Why the texts are placed as they are
- **C13's line is left as it is**, and the clause follows it.
  - W2 cites C13 at lines 404 and 407.
  - ADR-0014 relies on "This is the rule of section 5.2 for a trap.".
  - Changing the line would reopen what both say.
- **The clause applies only where a limit on open files keeps the compiler from finishing in one of the two runs.** C13 keeps comparing in every other case (requirement 4).
- **"Run twice the same way" names the comparison that C13's "otherwise" makes.** That way the clause covers both directions (rows 1 and 2). It also covers the case where only the run with standard error writable meets the limit: row 2's 0 against 2, and `--help` with `pup` at limit 4, 0 against 2.
- **Both wordings name `RLIMIT_NOFILE`, as ADR-0014 names `RLIMIT_FSIZE`.** A system-wide file table that is full (`ENFILE`) is not a limit on the compiler, and the clause does not reach it ("What V1 does not decide").

#### How each wording reads every row
Wording L is the owner's words taken literally: C12 as in wording A, and C13 "about a failed write only". It is shown for comparison and not put forward ("How the text departs from the words the owner was shown").

| # | Rows | Today's text | Wording A | Wording B | Wording L |
| --- | --- | --- | --- | --- | --- |
| 1 | 2 against 0 or 1, both commands, E66 | open | conform: the run that met the limit gives 2, which C12 allows; the other finished | conform: 2 by the general sentence, or by C2 for `--help` | conform |
| 2 | 0 or 1 against 2, B2R, E66 | open | conform: the run with standard error writable met the limit | conform | conform |
| 3, 6 | 2 against the loader's 127, limit 3 | #94, #102 | C13 does not compare them. B2R's 2 meets W2 and C12. Whether the 127 is the compiler's stays #94's | the same, with B2R's 2 from W2 | the same |
| 4, 5 | E70, no filter, both directions | open | conform | conform | conform |
| 7 | 2 against 0 under #98's filters | open | conform | conform | conform |
| 8 | 134 against 2 under #98's filters, at a limit | departure, carried (#98) | **conform**: the run with standard error unusable met the limit when the runtime opened `/dev/null`, and C12 allows an abort | departure from C13, carried, as today | conform |
| 9 | E69, `close(2)` killed, no limit | departure, carried | departure, as today | departure, as today | **no longer a departure from C13**: no write failed. What it is then turns on ADR-0011's question |
| 10 | second `openat` refused, no limit | departure, recorded | departure, as today | departure, as today | **no longer a departure from C13**, as row 9 |
| 11 | 134 against 2, `dev`, limits 1 and 2, no filter | departs from C13 by ADR-0012's reasoning; listed as row B | **conform**: the runtime's open of `/dev/null` met the limit | departure from C13, as today | conform |
| 12 | row B, 134 in every state with a descriptor closed, limits 1 and 2 | #69, #79 not fixed | `dev`: **meets C12**; `absent`: not decided (below) | as today | as A |

**`--help` and `-h`, the case that tests each wording**, from the rows:
- `uup` at limit 4 gives 2 against `uuu`'s 0 (row 4, both commands), with "cannot write the usage: Too many open files (os error 24)" where standard error can show it.
  - Wording A: the 2 is what C12 allows, and C13 does not compare the runs.
  - Wording B: the 2 is C2's, "status 2 if the usage cannot be written". The general sentence does not reach `--help`, and B's clause relies on C2 for it ("the one sections 6.1 to 6.3 give it").
- `pup` at limit 4 gives 0 against `puu`'s 2 (row 5, B2R). Both wordings make it conform, because the run with standard error writable met the limit.
- `--help` at a limit of 3, with standard input closed and standard output only a path, gives 2: "cannot write the usage: Invalid argument (os error 22)" (`tools/cli/tests/start_limit.rs` at #105's head `48a93d9`). Standard error is usable and nothing is compared. Both wordings allow the 2. The test's own words, "the command's choice among what W2 allows", stay true.
- The 30 `--help` rows of row 8 conform under wording A and stay departures under wording B, with the rest of row 8.

#### Why wording A
By `PILLARS.md`'s order:
- **Correctness.**
  - Both wordings decide every row of #102, in both directions, `--help` among them.
  - Neither lets the status claim success or a rejected program for work not done.
  - Wording A claims less of a compiler at a limit: it guarantees "not 0 or 1" where wording B guarantees 2. This command gives 2 at the source, the output and the usage in every row measured.
- **The ruling's own words.** Wording A is the owner's ruling for C12. Wording B departs from it: it keeps C12 as it is and makes the status at a limit 2, not unspecified, which strengthens the ruling (requirement 1).
- **It decides nothing else in passing** (requirement 3).
  - Wording A needs no answer to ADR-0011's question: C12 allows an end by a signal at a limit, as ADR-0010 found it allowed an abort under `ulimit -v`.
  - Wording B has to say whether a signal may replace a status at a limit. It says so only where C13 already decides, but that is a sentence of its own.

**What wording A costs, which the owner is told before acceptance:**
- **The 90 rows of #98 at a limit (row 8) stop being departures from C13.**
  - #98's count of departures from C13 falls from 128 to 38, plus the second case.
  - B2R still differs from today's command under those filters, so #98 stays open as a known limitation either way.
- **Rows 11 and 12 in `dev` meet C12.**
  - ADR-0012 counts row B among the cases where issues #69 and #79 are not fixed, and the owner's release decision W3 says that v0.1 is not released with #69's defect.
  - Under wording A, an abort for want of a descriptor at a limit on open files is allowed. Whether such an abort still counts under #69 for W3 is the owner's, and ADR-0012's to update. This record does not decide it.
  - The same holds for today's command's aborts at limits 3 to 5 in `dev`, which B2R already replaces with statuses.
- **A loosening for every v0.1 compiler at a limit on open files.** Where today's general sentence requires 2 for `EMFILE` on the source or the output, wording A allows any outcome but 0 or 1.
  - ADR-0006's consequence "Status 3 after a clean `check` is a compiler defect by definition" no longer holds for a limit on open files, as ADR-0010 already says for memory, time, threads and processes.

**What would change it:**
- The owner wanting a definite status 2 at a limit, or #98's 90 rows kept as departures. Then wording B.
- The owner wanting C13 read literally as "about a failed write only". Then wording L, with what it decides beyond the question ("How the text departs").

#### How the text departs from the words the owner was shown
The words shown were: "C12 names open files among the resources whose limits are unspecified (never status 0 or 1 for unfinished work), and C13 is clarified to be about a failed write only".

**C12, wording A.** It follows the words.

**C12, wording B.** It departs. It leaves C12 as it is and names the limit in the general sentence, status 2.

**C13, both wordings.** Both depart in the same way. Neither rewrites C13 to be about a failed write. Both keep C13's sentence and add a clause that applies only where a limit on open files keeps the compiler from finishing in one of the two runs compared. That is the second half of the clause the coordinator recommended ("it does not promise the same status to two starts that differ in which descriptors are open where a limit on open files is reached"), without its first half.

**Why.** Read literally, "about a failed write only" would take out of C13 every case in which no write fails, beyond the question put to the owner:
- **Rows 9 and 10.** #98's 38 rows where a filter kills `close(2)`, and its second case, stop being departures from C13. The owner decided on 2026-12-11 and 2026-12-21 that they are departures, and the coordinator's comment 7809085085 says that the 38 "are not touched by either wording".
- **Issue #69.** ADR-0012 says (line 297) that today's abort, with standard error alone closed and `/dev/null` not openable, "departs from C13 … (W3)"; no write fails there.
- **W2's two references to C13**, lines 404 and 407. They use C13's "otherwise" for descriptor 2 closed or only a path at the start, where no write is made.
- **ADR-0014's case** ("Beyond the question"): a write that succeeds and raises SIGIO through an owner set on the other end of a pipe. ADR-0014 says that "VTX-034 does not change it".

The scoped clause leaves all of these as they are and decides every row of #102. The coordinator tells the owner the difference before acceptance.

## Issue #98's departures, row by row under each wording
From `VTX-034-rows.txt`. Every row is B2R's with descriptor 2 unusable, against B2R's own row with descriptor 2 usable. "err:N" is a filter that refuses `close(N)` with an error, and "err:all" one that refuses every `close`. Each group is six rows: `--help`, `build ok.vtx -o out` and `check ok.vtx`, debug and release.

| State | Filter | Limit | Rows | B2R, descriptor 2 unusable / usable | Today's command | Today's text | A | B |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| `uup` | err:3 | 4 | 6 | 134 / 2 | 2 | departure | conform | departure |
| `uup` | err:all | 4 | 6 | 134 / 2 | 2 | departure | conform | departure |
| `pup` | err:3 | 5 | 6 | 134 / 2 | 2 | departure | conform | departure |
| `pup` | err:4 | 5 | 6 | 134 / 2 | 2 | departure | conform | departure |
| `pup` | err:all | 5 | 6 | 134 / 2 | 2 | departure | conform | departure |
| `pup` | err:all | 6 | 6 | 134 / 2 | 2 | departure | conform | departure |
| `upp` | err:3 | 5 | 6 | 134 / 2 | 2 | departure | conform | departure |
| `upp` | err:4 | 5 | 6 | 134 / 2 | 2 | departure | conform | departure |
| `upp` | err:all | 5 | 6 | 134 / 2 | 2 | departure | conform | departure |
| `upp` | err:all | 6 | 6 | 134 / 2 | 2 | departure | conform | departure |
| `ppp` | err:3 | 6 | 6 | 134 / 2 | 2 | departure | conform | departure |
| `ppp` | err:4 | 6 | 6 | 134 / 2 | 2 | departure | conform | departure |
| `ppp` | err:5 | 6 | 6 | 134 / 2 | 2 | departure | conform | departure |
| `ppp` | err:all | 7 | 6 | 134 / 2 | 2 | departure | conform | departure |
| `ppp` | err:all | 8 | 6 | 134 / 2 | 2, but 0 for `check ok.vtx` | departure | conform | departure |
| `uuc` | E69: `close(2)` killed | none | 8 | 159 / 0 | 0 | departure | departure | departure |
| `ccc`, `cuc`, `ucc` | E69: `close(2)` killed, 24 after the loader and 6 before exec | none | 30 | 159 / 0 | 0 | departure | departure | departure |
| `uuc`, `check ok.vtx` | second `openat` of `/dev/null` refused | none | R105-5 | 134 / 0 | 0 | departure | departure | departure |
| `cuc`, `check ok.vtx` | the same | none | R105-5 | 134 / not recorded | not recorded | not classified | not classified | not classified |

**Totals.**
- Wording A: 38 of #98's 128 depart from C13, and the second case with standard error alone closed.
- Wording B: all 128 depart, and the second case.
- Wording L: none departs from C13.

**Does a limit on open files bear on the second case?** No, under either wording. No limit was set in R105-5's runs or in `count-probe.txt`. The refusal is an injected `EBUSY`, not `EMFILE`, so V1's clause does not reach it.
- **With descriptors 0 and 2 closed**, C13 decides only if the row with 0 alone closed gives a status. That row is not in the record, so it is left unclassified, as R105-5 left it.
- **Whether a filter that counts opens could also meet a limit** was not measured.

**Recommended:** wording A, which makes the 90 rows of row 8 conform. This record does not decide whether that is wanted. The coordinator puts it to the owner before acceptance (brief, item 6a).

## What V1 does not decide
- **Issue #94 (rows 3 and 6).** Whether the loader's 127 at limits 1 to 3 is the compiler's status, which is W2's open question about an end before the compiler's own code. Under V1, C13 does not compare those rows, so neither answer makes them a departure from C13.
- **Row 12 in `absent`.** There, `poll` fails because of the limit, and the runtime's open of `/dev/null` then fails because there is none. Whether wording A's C12 reaches an end with two causes is not decided. ADR-0012 keeps it among #69's and #79's cases.
- **Whether row 12 in `dev` still counts under issue #69 for the owner's release decision W3**, under wording A. That is the owner's.
- **`ENFILE`**, a full system-wide file table. Under wording A, C12 covers what the compiler does ("cannot have them"). Under wording B, the general sentence covers it where it is reported at the source or the output. V1's clause names `RLIMIT_NOFILE` only, so C13 still compares the two runs there. It was not measured, and ADR-0012 line 495 calls it argued and not run.
- **ADR-0011's open question.** It stays open under either wording. Wording A does not need it at a limit; wording B says only what C13 already decides.
- **Which call meets the limit while the usage is written.** Not traced.

## Everything the change touches
Line numbers are those of `main` at `f6abea0`. **Pull request #111** (head `d5b4a69`) changes the specification's lines 4 and 5 and section 5.2, and leaves section 6.3 byte for byte as it is: the diff of section 6.3 to the end of the file between the two is empty. If it merges first:
- every line of the specification cited here from line 289 onwards moves by 5: C2 294, section 6.3 396, C13 404, W2 406 to 412, O6 414, C12 418;
- the header lines are its own, given above.

No line of a decision record cited here changes with it.

**The specification.**

| Line | Sentence | After V1 |
| --- | --- | --- |
| 4, 5 | the header | changed, as above |
| 289 | C2: `--help` gives 2 "if the usage cannot be written" | stays true. Wording B relies on it for `--help` at a limit |
| 396 | the table's row 2, "usage or I/O error" | stays true |
| 399 | C13 | unchanged; the clause follows it |
| 404 | W2: "the status the compiler would otherwise have exited with (C13)" for a path that names descriptor 2 | stays true. At a limit, V1's clause and this sentence both apply, and do not conflict |
| 406, 407 | W2: "what it cannot write is lost (C13)"; "the status C13 would keep (W2)" | stay true. W2's 2 is within C12 under wording A, and is "the one sections 6.1 to 6.3 give" under wording B |
| 409, 411, 412 | O6, Z4 | untouched |
| 413 | C12 and the general sentence | changed: C12 in wording A, the general sentence in wording B |

Nothing else in the specification cites C12 or C13 (`grep`).

**Accepted decisions.** Records are not edited: a sentence that describes the text as it stood when it was written stays true of that date, and V1's amendments are stated here.

| Record and line | What it says | After V1 | Brought up to date by |
| --- | --- | --- | --- |
| ADR-0010, C12, lines 740 to 782; Amendments, line 1019; review, line 1103 | open files kept out of C12's list; C12's amendment of Z4 and of ADR-0006's consequence | amended by wording A; wording B puts the example back that line 1103 dropped | this record ("Amendments") |
| ADR-0010, C13, lines 784 to 808; Amendments, line 1020 | C13's answer and text | amended by both wordings | this record |
| ADR-0011, line 154 | "C13's sentence has no exception, and C12 … names memory, time, threads and processes" | true of its date. Its point, the size of a file, is untouched | nothing |
| ADR-0011, X3, X4, X5 and their lines on C13 | C13 kept under a limit on file size | untouched: V1 is about open files only | nothing |
| ADR-0012, lines 297, 361, 459, 514, 1021, 1031, 1058, 1117 | issue #102's rows open, not carried, assumed by no fixture | stale once V1 is accepted | the pull request that owns ADR-0012, under VTX-026 (the board's entry for VTX-034) |
| ADR-0012, line 1025, the limitation statement | "With standard error closed, the status of a command line is what it would otherwise be (C13), except …" | stale in both wordings: at a limit on open files, it can differ | the same |
| ADR-0012, lines 514, 952, 1030, 1039, 1079 | 128 rows depart from C13; "108 of #98's rows" | under wording A, 38 and 30; under wording B, true | the same |
| ADR-0012, line 319 | "C12 names memory, time, threads and processes and not descriptors" | stale under wording A; true under wording B | the same |
| ADR-0012, line 500, and W3 | row B among #69's and #79's cases | under wording A, row B in `dev` meets C12; whether it still counts for W3 is the owner's | the owner; then the same |
| ADR-0012, lines 7, 63, 1053, 1189, 1227 | the record's history | true of their date | nothing |
| ADR-0014 (Proposed), lines 272, 300, 314 | VTX-034 shares only the header with Y1 | true | nothing |
| ADR-0014, line 358 | "VTX-034 does not change it", the `O_ASYNC` case | true under A and B; it would be false under wording L | nothing |

ADR-0005, ADR-0006 and ADR-0009 do not cite C12 or C13.

**Elsewhere.**
- **The board.** VTX-011's entry says that its evidence names the rows "as decided or as undecided". That stays true, and its wording is the coordinator's. VTX-034's own entry is not touched by this step.
- **Issues.** On issue #98, the "Specification" section's count of 128 falls to 38 under wording A; the coordinator updates it. Issue #102 is closed by the coordinator after the acceptance merges.
- **Code and tests.**
  - On `main`, these stay true: `tools/cli/src/report.rs` line 12 (C13 for a failed write) and `tools/cli/tests/file_size_limit.rs` line 9 (C13 under a limit on file size).
  - At #105's head, these stay true under both wordings: `tools/cli/xfsz/src/lib.rs` line 42 ("neither 0 nor 1 (section 6.3, C12)", for a start that cannot fill), and `tools/cli/tests/start_limit.rs`.

**What a user of v0.1 sees change in what any command does: nothing.**
- No code changes under VTX-034.
- The specification is not an input of the `vertex` command. In a build of the workspace at `f6abea0` (`orchestration/capped cargo build --locked --workspace --all-targets`), one of the 29 dependency files names `docs/specification/language-v0.1.md`: the test build of `vertex-compiler`. Its `compiler/diagnostics/tests.rs` reads only section 6.2 and its table of escapes, which V1 leaves byte for byte as they are. The dependency files of the `vertex` binary and of the three libraries do not name it.
- What changes is what the specification promises at a limit on open files, which the guardian reports.

## The limitation for a user of v0.1
VTX-011 carries the one that matches what is accepted.

**Under wording A:**

> At a limit on open files (`ulimit -n`, `RLIMIT_NOFILE`), the status of `vertex` can depend on whether standard error was usable when it started, since a descriptor that is closed, or open only as a path, leaves another number of descriptors free. Where the limit keeps it from finishing its work, the specification leaves its status open, except that it is never 0 or 1. This command gives 2 with a message where it can write one, and is ended by SIGABRT where the limit leaves its runtime no descriptor (limits of 1 and 2 with a standard descriptor closed, and under a filter that refuses a `close`, issue #98).

**Under wording B:**

> At a limit on open files (`ulimit -n`, `RLIMIT_NOFILE`), the status of `vertex` can depend on whether standard error was usable when it started, since a descriptor that is closed, or open only as a path, leaves another number of descriptors free. Where the limit keeps it from reading the source or writing the output or the usage, the status is 2.

Under wording B, the aborts of rows 8, 11 and 12 then follow, as departures, each with its issue.

**If V1 is overruled for option 2**, the statement names the rows of issue #102 as departures from C13. **If it is left open**, it names them as undecided by the specification.

## Amendments
Once V1 is accepted:
- **ADR-0010 C13.** C13 gains the clause, in either wording: at a limit on open files, it does not compare two runs that differ only in standard error's state when the limit keeps the compiler from finishing in either. In wording B the clause also keeps an end by a signal from replacing a status.
- **ADR-0010 C12, wording A.** Its list names the files the compiler has open. Its answer's "for want of memory, time, threads or processes" extends to open files, and so does its amendment of ADR-0009 Z4 and of ADR-0006's consequence "Status 3 after a clean `check` is a compiler defect by definition".
- **ADR-0010 C12's "How wide the text is", wording B.** The example ADR-0010 dropped is put back, in the general sentence, now that rows 1 and 4 show the command meeting the limit after its loader.

## Follow-up
Under the board's entry for VTX-034:
1. This record merges as Proposed, in its own pull request.
2. **The coordinator tells the owner, before acceptance:**
   - the difference from the words shown ("How the text departs");
   - wording A against wording B;
   - what wording A does to #98's 90 rows and to rows 11 and 12;
   - the owner chooses.
3. **V1's acceptance** applies the chosen wording's texts and the header, on `main` or after #111, in a pull request of its own. It needs a specification guardian's report, a reviewer agent's approval of its exact head, and the owner told. It merges one at a time with VTX-028's acceptance and with any step of VTX-026 that changes the specification, as the board's entry says.
4. **After it merges:**
   - the sentences of ADR-0012 listed above are brought up to date by the pull request that owns ADR-0012;
   - #98's count is updated, and #102 is closed, by the coordinator.
5. **If V1 is overruled for option 2**, the question is decided with section 6.3 unchanged, and the rows are departures (N108-1). **If it is overruled for option 3**, the question stays open as ADR-0012 has it.

No fixture or release statement assumes either answer before the acceptance merges.

## Consequences and risks
- **Every reader.** C13 promises less at a limit on open files than its first sentence says on its own; V1's clause, directly after it, says how much less.
- **Wording A.** It loosens what a v0.1 compiler must do at that limit, and it makes rows 8, 11 and 12 in `dev` conform. The owner may not want either.
- **Wording B.** It keeps 2 and the departures, and it departs from the ruling's words for C12.
- **Inherited rows.** The rows are E66's and E70's, on one kernel, 7.0.0-43, and E66's again on 7.0.0-48 (`try-094`). No other kernel, C library or architecture was run.
- **What was not run for this record.** No row was measured again, and nothing that was not in the stored rows was added.

## Validation
- `docs/handoffs/evidence/VTX-034-rows.py`, through `orchestration/capped`, on E66's rows (`try-092/mx-out.tar.gz`) and E70's (`try-093/rows-e69-e70.tar.gz`), extracted from `vertex-evidence/VTX-026/`. Output: `VTX-034-rows.txt`, "rows: all as expected".
- `docs/handoffs/evidence/VTX-034-apply-texts.py`, through `orchestration/capped`, on this record and the specification at `f6abea0` and at `d5b4a69`. Output in the handoff.
- The dependency files of a build at `f6abea0`, as above.
- `orchestration/checks.sh` on this record's head; the handoff gives its output.

## Review
None yet.
