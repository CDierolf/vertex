# ADR-0016 — A limit on open files and standard error's state: which sentence of section 6.3 gives the status
Status: Accepted in pull request #116, put forward on 2026-12-21. One answer, V1, by the first row of `.claude/skills/vertex-rfc/SKILL.md`, in the wording the owner chose that day (wording A), with the owner's four answers of that day ("The ruling"). VTX-034's second step (branch `docs/VTX-034-accept-v1`) accepts it and applies its texts and the header to the specification ("The texts"). V1 is in force once that step's pull request merges, and not before; it merges only with a specification guardian's report of exactly what changes for a user, a reviewer agent's approval of its exact head, and the owner told, who may overrule it. The record was put forward as Proposed in pull request #112, which merges first. Nothing is implemented: no code changes under VTX-034.

Date: 2026-12-21 (proposed in pull request #112 at `eaf0094`, put forward with the board's commit as `2bf657f`; revised the same day after the reviewer agent's and the specification guardian agent's reports on `2bf657f`, and for the owner's answer on the wording, "Review"; revised again the same day at `4de717a` for the owner's answer on C2 against C12 and the coordinator's correction on issue #98; again after the reports on `3c34905` and the owner's answer on `ENFILE`; again after the reports on `e5a716b` and the owner's answer that widens C13's clause to the system's table; again after the reports on `b72d6b9`; and again after the reports on `8190b3e`. Put forward for acceptance the same day in VTX-034's second step, from #112's head `558f1e2`, with the points carried from the reports on `c30e624` answered, in pull request #116; revised the same day after the guardian agent's report on `1d29a65`, "Review"; the acceptance's date taken out of both status lines on 2026-12-22 (UTC), because #116's merge falls after 2026-12-21).
Authors: Claude (Claude Code; implementer agent; task VTX-034)
Reviewers: at `2bf657f`, on pull request #112, a fresh Claude reviewer agent requested changes, F1 to F5, and a Claude specification guardian agent found the merge as Proposed routine and the acceptance in need of the owner's decision. At `3c34905`, a Claude specification guardian agent found the merge as Proposed routine and put `ENFILE` to the owner (comment 7920606167), and a Claude reviewer agent approved with nonblocking suggestions, G1 to G4 (comment 7920721845). At `e5a716b`, a Claude specification guardian agent found the merge as Proposed and the acceptance routine (comment 7921022073), and a Claude reviewer agent approved with nonblocking suggestions, H1 and H2 (comment 7921212999). At `b72d6b9`, a Claude reviewer agent approved with nonblocking suggestions, J1 and J2 (comment 7921971957), and a Claude specification guardian agent found the merge as Proposed and the acceptance routine, with two wording fixes and the evidence to store (comment 7922020555). At `8190b3e`, a Claude reviewer agent approved with nonblocking suggestions, K1 and K2 (comment 7922356627). At `c30e624`, a Claude specification guardian agent found the merge as Proposed and the acceptance routine, with three points carried to the acceptance (comment 7922475490), and a Claude reviewer agent approved with no findings (comment 7922517169). At `558f1e2`, which is `c30e624` with `main` at `54e2c4c` merged in, a Claude reviewer agent approved with no findings (comment 7926096212). The reviews of VTX-034's second step are on pull request #116, among them: at `1d29a65`, a Claude specification guardian agent found an ADR NEEDED: one reading to record in this record, with the smallest decision named (comment 7926971943); at `8fdc5ae`, a Claude specification guardian agent found it ROUTINE (comment 7930607710); at `ca2a794`, a Claude specification guardian agent found it ROUTINE (comment 7930960962), and a Claude reviewer agent approved it (comment 7931086567). Those are same-vendor agent reviews, not independent ones. No reviewer and no guardian has reported on this revision.
Decision authority (owner or delegated agents): the owner ruled on the question on 2026-12-17, and on 2026-12-21 chose the wording, answered whether C12 or C2 governs `--help` at a limit, answered that a full system-wide file table (`ENFILE`) is under C12, and widened V1's C13 clause to that table, each in the coordinator's session, as the coordinator reports on issue #102 and on pull request #112 ("The ruling"). This record writes the ruling down with the text it needs. The coordinator accepts it, under GOVERNANCE.md ("Delegated engineering authority"), by the first row: a specification guardian's report of exactly what changes for a user, a reviewer agent's approval of the accepting pull request's exact head, and a report to the owner, who may overrule it.
- Which record that acceptance needs: this ADR, by the first row's procedure. The owner answered on 2026-12-18, as the coordinator reports in pull request #110 (comment 7857197181, "the owner's answer on F4"), that an ADR with the first row's procedure is enough for ADR-0014 and this record. The answer covers these two records only, and another record does not inherit it; `GOVERNANCE.md` and the RFC skill are unchanged.

Decision evidence (PR and reviewed SHA): this record was proposed in pull request #112, whose head `558f1e2` a reviewer agent approved (comment 7926096212), and merges as Proposed there. V1's acceptance, with its specification text applied, is VTX-034's second step, branch `docs/VTX-034-accept-v1`, in a pull request of its own, at the head a reviewer agent approves. No code changes under VTX-034.

Supersedes: none. V1, once accepted, amends ADR-0010 C12 and C13, as section 6.3 states them, and through C12 extends ADR-0010's amendment of ADR-0009 Z4 and of ADR-0006's consequences ("Amendments"). ADR-0010 is not edited.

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

The rows below show the command meeting the limit after its loader, at limits of 3 to 8, and reporting it with status 2.

### Why the status changes with standard error's state
In every row, the two starts differ in how many descriptors are free, not in a write that failed (the coordinator's analysis, issue #102, comment 7808143789):
- **Descriptor 2 open only as a path.** The Rust runtime opens `/dev/null` for it. That open lands on 3 and stays there, so one number fewer is left under the limit, and a later open fails with `EMFILE`. The row gives 2 where the row with descriptor 2 usable gives 0 or 1. Where standard error can show it, E70's rows at a limit say "cannot read the source: Too many open files (os error 24)" (600 rows) or "cannot write the usage: Too many open files (os error 24)".
- **The other direction.** The fixed command (B2R) puts a placeholder of its own in place of a descriptor that is only a path. That leaves one number more than the paired start: 0 or 1 where the row with descriptor 2 usable gives 2.
- **A limit of 3, descriptor 2 closed.** B2R's start puts `/dev/null` on descriptor 2, and nothing is refused. The 2 then comes from the source's open, `openat("ok.vtx") = EMFILE`, which is the general sentence today. For `--help` it comes from the usage's duplicate of standard output, `fcntl(1, F_DUPFD_CLOEXEC, 3) = EINVAL`, which is C2's status. The reviewer agent traced this on B2R's debug binary `fcff7836…` (F2). With descriptor 2 usable, the C library's loader finds no free number and ends the process with 127 before any of the compiler's code runs (issue #94).

`--help` and `-h` read no source and write no output, so the general sentence does not reach them. To write the usage the command duplicates standard output (`tools/cli/src/report.rs` line 106 on `main` at `b828fbe`, line 105 at `f6abea0`, `try_clone_to_owned`, which is `fcntl(1, F_DUPFD_CLOEXEC, 3)`). At a limit that duplicate fails:
- with `EMFILE` where every number from 3 up is taken, as E70's message says;
- with `EINVAL` at a limit of 3, as the trace shows.

The command reports "cannot write the usage" and gives 2, which is C2's status.

### The rows
Every count below was taken from stored rows, but for one pair of rows of #98's second case, measured at `4de717a` (row 10). `docs/handoffs/evidence/VTX-034-rows.py` recounts them from E66's and E70's rows, against counts typed from `docs/handoffs/evidence/VTX-026-matrix-summary.md` and issue #102 before it first ran. Its output is `docs/handoffs/evidence/VTX-034-rows.txt`, and every expected count matched.

**Which revision each row is from.**
- **E66 and E70** ran on two commands (`VTX-026-matrix-summary.md`, "What was built and run"):
  - today's command, built at `63a9aa2`, whose `tools/cli` is `c3c769c`'s: debug `52b4471a…`, release `8767d8d6…`;
  - B2R, the same with `VTX-026-b2r-amendment.patch`: debug `fcff7836…`, release `5e3840e9…`.
- **VTX-026's implementing step** (pull request #105, head `48a93d9`, merged into `main` as `b828fbe` on 2026-12-21) built the command at `215b79d`. The code is the same at its later commits, which add a test and documents (`vertex-evidence/VTX-026/try-094/RESULTS.md`, sections 1 and 4). `tools/` at `b828fbe` is byte for byte `48a93d9`'s (`git diff`), and differs from `215b79d`'s only in two test files.
  - Its release binary is B2R's byte for byte (`5e3840e9…`). Its debug binary (`badb106f…`) differs from B2R's in 22 bytes: the build ID and two line numbers of panic locations.
  - It ran E66's matrix again: 0 of 104,760 debug and 18,360 release rows differ from E66's B2R rows in E66's fields. So the E66 rows below are also the rows of #105's command, as measured.
  - E70 was not run again on it. For #105's command, the E70 rows rest on the release binary being identical and on the debug binary's 22 bytes, which are argued to hold no code; that is not measured.
- **#98's second case** was measured:
  - on #105's head `48a93d9` by a Claude reviewer agent (R105-5);
  - on the build of `215b79d` by the implementer agent (`try-094`, `logs/count-probe.txt`);
  - at `4de717a`, on that build (`badb106f…`) and on today's command (`52b4471a…`): `docs/handoffs/evidence/VTX-034-second-case.sh` and its output `VTX-034-second-case.txt`.

Since #105 merged, "today's command" in this record still means the command built at `63a9aa2` (above), which is no longer what `main` builds: `main` builds #105's command, whose release binary is B2R's (below).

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
| 10 | #98's second case: the second `openat` of `/dev/null` refused (`strace` injection of `EBUSY`), no limit, #105's command | `uuc`: 134 against `uuu`'s 0. `cuc`: 134, and its pair `cuu` 134 as well (`VTX-034-second-case.txt`). Today's command gives 0 in all four | in each state, `--help` as `check ok.vtx` | `uuc`: departure from C13, recorded on issue #98 on 2026-12-21. `cuc`: in the second case, not a departure from C13 (#98, comment 7918712668) |
| 11 | E66, no filter, `dev`, limits 1 and 2, both commands alike: 134 with descriptor 2 closed, 2 with it usable, descriptor 0 or 1 closed in both | 135 a binary (105 debug, 30 release), the same rows in both: limit 1 `cpc`, `cuc`; limit 2 `ccc`, `cpc`, `cuc`, `pcc`, `ucc`; 15 each a build | | see below |
| 12 | E66, B2R, limits 1 and 2: 134 ("row B"), in these states: `dev` at limit 1, descriptor 0 closed with 1 or 2 (`ccc`, `ccp`, `ccu`, `cpc`, `cuc`); `dev` at limit 2, descriptor 2 closed with 0 or 1 (`ccc`, `cpc`, `cuc`, `pcc`, `ucc`); `absent`, every state with descriptor 0 closed at limit 1, or 0 or 1 closed at limit 2 | debug: `dev` 200, `absent` 480; release (limit 1 only): `dev` 100, `absent` 180. In `dev` at limit 1, `cpp`, `cpu`, `cup` and `cuu` give 2; at limit 2, `ccp`, `ccu`, `cpp`, `cpu`, `cup`, `cuu`, `pcp`, `pcu`, `ucp` and `ucu` give 2 | | issues #69 and #79, not fixed (ADR-0012, lines 500, 942 and 1032) |

Rows 1 to 7 are issue #102's rows. Rows 8 to 10 are issue #98's departures from C13. Rows 11 and 12 were found while recounting, and are not in issue #102's list:
- **Row 11.** Under today's text, row 11 departs from C13 by ADR-0012's own reasoning at line 514: with standard error writable, the same start gives a status, so C13 decides. ADR-0012 lists the abort as row B, among the cases where issues #69 and #79 are not fixed (line 500), and does not count it among the departures from C13.
- **Row 12.** It contains row 11, and the rows where both runs abort.

No count for rows 11 and 12's release builds, or for row 11 at all, was written before the script first ran. The script prints them without asserting them, and says so. The states in row 12 that give 2 are read from E66's stored `dev` rows of B2R's debug build, `mx/out/dev-b2r.txt`.

## Requirements
1. Write down the owner's ruling, and neither strengthen nor widen it.
2. Decide every row of issue #102, in both directions, with `--help` and `-h` among them.
3. Do not decide in passing what other records leave open:
   - issue #94, and W2's question of whether an end before the compiler's own code is the compiler's;
   - ADR-0011's question of whether the status sentences reach a compiler ended by a signal.
4. Keep what C13 promises where the compiler does not run out of open files: the defect of issue #69 with standard error alone closed, W2's two references to C13, #98's rows 9 and 10, and ADR-0014's case of a write that succeeds and raises a signal.
   - **The `ENFILE` form of #69's abort conforms under V1.** Where standard error alone is closed and the runtime's open of `/dev/null` is refused because the system's table is full, the compiler has run out of open files in one of the clause's two ways. C13 does not compare that run with its pair, and C12 allows the abort. #69's defect stays where `/dev/null` cannot be opened for another reason.
   - On `main`'s command it is reached by its cause: wherever the start leaves descriptor 2 to the runtime, and the runtime's open of `/dev/null` for it then finds the system's table full. Among the ways that happens, and not shown to be all of them:
     - **the race** that ADR-0012 line 495 lists as argued and not run: the table fills between the start's check and the runtime's open;
     - **row E at a full table**, with no race: a policy that refuses `fcntl` with something other than `EBADF` (ADR-0012's row E, line 485, with `EPERM` and `ENOSYS` measured, line 498) makes the start leave descriptor 2 to the runtime (`tools/cli/xfsz/src/lib.rs` lines 57 to 59 and 268 to 272), whose open of `/dev/null` is then refused. With the table modelled by injection, `docs/handoffs/evidence/VTX-034-enfile-rowe.sh` gives 134 by SIGABRT (`VTX-034-enfile-rowe.txt`, `table+fcntl`; the reviewer agent's K1 on `8190b3e`); Since VTX-049's implementing step the end there is status 2: the start closes the number and, where the placeholder is refused as well, ends with its line (RFC-0006, rows E1 and G);
     - **row B at a full table**, with no race: a policy that makes `poll` fail with `EINVAL` (ADR-0012's row B, lines 482 and 499) makes the start return having made no other call (`tools/cli/xfsz/src/lib.rs` lines 47 to 49 and 234 to 237). The runtime's fallback then asks `fcntl(F_GETFD)` of 0, 1 and 2, finds descriptor 2 closed, and its open of `/dev/null` is refused. With the table modelled by injection, the same probe gives 134 by SIGABRT (`VTX-034-enfile-rowe.txt`, `table+poll`; the guardian agent's argument on `c30e624`, run in VTX-034's second step). `ENOMEM` and `EAGAIN` from `poll` take the same fallback by ADR-0012's model, and were not run. Since VTX-049's implementing step the end there is status 2 (RFC-0006, rows B5 and B6), but 134 as before where a policy also refuses `fcntl` for one or two of the three and not for the closed one (row B3′): that is without a race. VTX-049's implementing step ran it, with the table modelled by injection as here (`docs/handoffs/VTX-049-start-recovers.md`).
   - Otherwise the start finds that `/dev/null` cannot be opened, and ends with W2's 2: the same probe without the refused `fcntl` or `poll` gives 2. ADR-0012 line 951 lists `ENFILE` at the start as not run; the probe injects it and fills no table.
   - At `e5a716b`, whose clause named `RLIMIT_NOFILE` only, it was a departure from C13. Like "the abort at limits 1-2", it bears on W3; the owner is told at acceptance, and whether it still counts under W3, wherever `main`'s command reaches it, is the owner's before release ("Follow-up").
5. Leave C13's line as it is: W2 and ADR-0014 cite it.
6. No code changes.

## Options
**On 2026-12-17** the owner was given three options (issue #102, comment 7808143789). Each is set out below with its strongest case and its cost against `PILLARS.md`'s order.

**On 2026-12-21** the owner was given three ways to write the first option (pull request #112, comment 7918321847):
- wording A, which is V1;
- wording B;
- the owner's words taken literally, here called wording L.

### Option 1: the limit gives the status
**Strongest case.**
- C13 is about a write: "otherwise" compares a run in which the write fails with the same run in which it succeeds.
- Read as a comparison of two starts that hold different descriptors, C13 promises what no start can keep without knowing its limit: the same status at `ulimit -n 4` whichever descriptor arrived closed.
- A limit on open files is a resource limit of exactly C12's kind.

**Correctness.** Status 0 or 1 is never claimed for work not done. None of #102's rows is a departure, in either direction.

**Cost.**
- C13 is narrower at a limit than a reader may have taken it to be. A script that closes standard error under a tight `ulimit -n` can see 2 where it saw 0.
- In the words the owner was shown, it also makes most of #98's departures conform (comment 7809085085, and "Issue #98's departures" below).

**The owner's ruling, and the wording the owner chose:** this option, in wording A ("The ruling").

#### Wording B, not taken
C12 stays as it is. The general sentence names the limit, so the limit gives status 2. The C13 clause also keeps an end by a signal from replacing a status.

Its texts, as they stood when the owner chose wording A, checked by `VTX-034-apply-texts.py` with V1's. The first sentence of the clause, which V1's also was until the owner widened V1's clause to the system's table ("The ruling"):

> At a limit on the files the compiler may have open (`RLIMIT_NOFILE`, which `ulimit -n` sets), the status can depend on whether standard error can be written, because a descriptor that is closed, or open only to name a file, when the compiler starts leaves another number of descriptors free.

then:

> Where the compiler is run twice the same way, except that standard error can be written in one run and not in the other, and that limit keeps it from finishing its work in one of the two runs, or in both, the status of each run is the one sections 6.1 to 6.3 give it, and the two need not agree; but the run in which standard error cannot be written is not ended by a signal where the other exits with a status (V1).

and, for the general sentence of line 413:

> Any other failure to read the source or to write the output that the operating system reports to the compiler, such as a full disk, a quota or a limit on the files it may have open, is status 2 (V1).

**Its case.** It keeps a definite 2 where this command gives one. It keeps #98's 90 rows and rows 11 and 12 as departures.

**Why it was not taken.**
- It departs from the ruling's words for C12, and so strengthens the ruling.
- Its signal clause is a rule nobody ruled on. It would also have made ADR-0014's "C13 speaks … not of signals sent to the compiler" (line 343 at #111's head) untrue.
- The owner chose wording A.

#### Wording L, not taken
The owner's words of 2026-12-17 taken literally: C12 as in V1, and C13 rewritten to be "about a failed write only".

**Why it was not taken.** It would also take out of C13 everything listed under "How the text departs from the words the owner was shown", and the owner chose wording A.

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
### The ruling, 2026-12-17
The coordinator's report, issue #102, comment 7808288739, in its words:

"This is my report of the session. I put the three options of my comment above to the owner, with the first recommended. The owner chose: **"The limit gives the status"**: C12 names open files among the resources whose limits are unspecified (never status 0 or 1 for unfinished work), and C13 is clarified to be about a failed write only."

The analysis the owner was shown did not mention issue #98. The coordinator corrected it in comment 7809085085 (R108-1): "So the ruling, as worded, does more than I told the owner: it also settles most of issue #98's carried departures, by making them conforming. Whether that is wanted is not mine to decide."

The recommendation the owner chose had two parts (comment 7808143789):
1. "C12 names open files with the other resources: what happens at a limit on them is not specified, except that a compiler that cannot finish its work for want of them does not exit with status 0 or 1."
2. "C13 gains one clause saying what it compares: the status does not depend on whether a write to standard error succeeds; it does not promise the same status to two starts that differ in which descriptors are open where a limit on open files is reached."

### The owner's answer on the wording, 2026-12-21
This is the coordinator's report of the session, pull request #112, comment 7918321847, and not the owner's writing.

**The question as put:** "VTX-034 (ADR-0016) needs your choice on how your 12-17 ruling on issue #102 (a limit on open files) goes into the specification. You were shown: 'C12 names open files among the resources whose limits are unspecified (never status 0 or 1 for unfinished work), and C13 is clarified to be about a failed write only.' Read literally, 'C13 about a failed write only' would also take out of C13 the filter case you said today to record as a C13 departure, plus #98's 38 other rows and #69's basis. Which version do you want?"

**The options offered:**
- **"Wording A"** (recommended): "C12 adds how many files the compiler has open (unspecified, never 0 or 1 for unfinished work). C13 is unchanged except where an open-file limit stops one run or both. 90 of #98's 128 departures, and the abort at limits 1-2, become conforming. That bears on release decision W3, and you accept it."
- **"Wording B":** "The status at an open-file limit is 2 and C12 is unchanged. Adds a new rule nobody ruled on: the run without standard error isn't ended by a signal where the other exits normally. All 128 of #98's departures stay."
- **"Your words, literally":** "C13 becomes about a failed write only, as you were shown. This also drops from C13 #98's other 38 rows, today's filter case and #69's basis."

**The owner's answer: "Wording A".**

This record reads the answer no wider than these words:
- **C12** names how many files the compiler has open.
- **C13** is unchanged except where a limit on open files stops one run or both.
- **The owner accepts** that 90 of #98's 128 departures and "the abort at limits 1-2" become conforming, and that this bears on W3.

**Not in those words, and so not taken as accepted:**
- whether C12 outranks C2's status 2, which the owner answered next (below);
- that `EMFILE` on the source or the output goes from "status 2" to "never 0 or 1", which the next answer's option covers (below);
- row 12 in `absent`, where the end has two causes;
- today's command's aborts at limits 3 to 5 in `dev`, which the guardian agent finds within the next answer's "every unfinished command"; the owner is told at acceptance ("Follow-up").

### The owner's answer on C2 against C12, 2026-12-21
This is the coordinator's report of the session, pull request #112, comment 7918713580, and not the owner's writing.

**The question as put:** "ADR-0016 (wording A, which you chose): when an open-file limit stops `vertex --help` from writing its usage, C2 says status 2, while the amended C12 says only 'never 0 or 1'. The accepted text doesn't decide which wins. The command gives 2 either way, so no measured row changes. Which should the record say?"

**The options offered:**
- **"C12 governs"** (recommended): "At an open-file limit, every unfinished command, --help included, is only promised 'not 0 or 1'. This is one rule for all limits; today's command still gives 2."
- **"C2's 2 stands":** "--help keeps its definite status 2 even at an open-file limit; C12's looser rule applies to the rest."

**The owner's answer: "C12 governs".** It is this record's choice (a) at `4de717a`.

This record reads the answer no wider than these words:
- At a limit on open files, `--help` and `-h` that cannot write the usage are under C12, in place of C2's status 2. V1's text says so ("The texts").
- The option's "every unfinished command" covers the source and the output as well. So the owner's answer now names the loosening that the general sentence's "Any other" already gives: `EMFILE` on the source or the output is "not 0 or 1".
- The question was about an open-file limit. "One rule for all limits" is not taken to decide C2 against C12 when memory, time, threads or processes run out, which the question did not ask.

### The owner's answer on `ENFILE`, 2026-12-21
This is the coordinator's report of the session, pull request #112, comment 7920721141, and not the owner's writing. It answers the specification guardian agent's point 1 on `3c34905` (comment 7920606167).

**The question as put:** "ADR-0016 (open files; you chose wording A and 'C12 governs'): the guardian found that C12's amended text also reaches ENFILE, a full system-wide file table, which your answers never named. Under it, ENFILE when opening the source or the output would give only 'never 0 or 1' instead of today's definite 2. The command still gives 2, so no measured row changes. Accept that, or keep 2 for ENFILE?"

**The options offered:**
- **"Accept for ENFILE"** (recommended): "One rule: running out of open files, whether the process's own limit or the system's table, is under C12 ('never 0 or 1'). C12's text stays as written."
- **"Keep 2 for ENFILE":** "Only a limit on the process's open files (RLIMIT_NOFILE) falls under C12. C12's text is narrowed to name that limit, and ENFILE keeps its definite status 2."

**The owner's answer: "Accept for ENFILE".**

This record reads the answer no wider than these words:
- `ENFILE` when the source or the output is opened is under C12: never 0 or 1, no longer status 2. C12's text stays as V1 words it.
- The option's words, "running out of open files, whether the process's own limit or the system's table, is under C12", also cover `--help` and `-h` that cannot write the usage because the system's table is full. V1's sentence on `--help`, "for want of the files it may have open", reaches that case, and its words stay (the reviewer agent's G1 and the guardian agent's point 2 on `3c34905`, as the coordinator disposed of them).
- The answer is about C12. It was not read as widening C13's clause, which then named `RLIMIT_NOFILE` only. The owner widened the clause by the next answer.

### The owner's answer on C13 at a full system file table, 2026-12-21
This is the coordinator's report of the session, pull request #112, comment 7921642668, and not the owner's writing. It answers the reviewer agent's H1 on `e5a716b` (comment 7921212999).

**The question as put:** "ADR-0016, after your 'Accept for ENFILE': the reviewer traced that when the system-wide file table is full, the compiler can give 0 with standard error usable but 2 with it closed. The /dev/null the runtime opens for a closed stderr takes one more slot, the same mechanism as #102. C13 says those must match. V1's C13 clause excuses this only at the process's own limit (RLIMIT_NOFILE), not at a full system table. It's argued from traces; a full table can't safely be measured on this machine. Which should ADR-0016 say?"

**The options offered:**
- **"Widen the clause"** (recommended): "V1's C13 clause covers running out of open files either way: the process's limit or the system's table. That is your 'one rule' carried to C13, and the pair conforms."
- **"Carry as departure":** "V1's C13 clause stays at RLIMIT_NOFILE only. At a full system table the pair is a departure from C13 that v0.1 carries, recorded beside #98's rows."

**The owner's answer: "Widen the clause".**

This record reads the answer no wider than these words:
- V1's C13 clause covers running out of open files either way, the process's limit (`RLIMIT_NOFILE`) or the system's table (`ENFILE`). Its two sentences say so ("The texts").
- The pair the reviewer agent traced conforms: on #105's command (`badb106f…`), `check ok.vtx` with standard error usable (`uuu`) holds no file it opened itself when it opens the source, and with it closed (`uuc`) it still holds the runtime's `/dev/null` then; an `ENFILE` injected at the source's open gives 2 in both states. So a table with room for exactly what the `uuu` run needs gives `uuu` 0 and `uuc` 2. This is argued from the reviewer agent's traces and injection, stored with its text as `docs/handoffs/evidence/VTX-034-enfile.sh` and run again for this record (`VTX-034-enfile.txt`, "Validation"), and not measured: no system table was filled.
- Nothing else is widened. C13 compares as before wherever the compiler does not run out of open files: #69's case of a `/dev/null` that cannot be opened for another reason, #98's rows 9 and 10, W2's references and ADR-0014's case (requirement 4).
- One consequence is within these words but was not shown to the owner: the `ENFILE` form of #69's abort conforms (requirement 4 says how). The owner is told at acceptance ("Follow-up").
- The guardian agent proposed, on `e5a716b`, to tell the owner at acceptance that C13 still compares the two runs at a full table (comment 7921022073). This answer supersedes that item: under V1, C13 no longer compares them there.

The coordinator puts what still needs the owner before acceptance ("Follow-up").

## The answer
### V1 — At a limit on open files, the limit gives the status, and C13 does not compare the two runs
**Status:** Accepted in pull request #116, in the wording the owner chose on 2026-12-21, and in force once VTX-034's second step merges (the record's "Status"). Proposed on 2026-12-21. First row: it changes the text of section 6.3, ADR-0010 C12 and ADR-0010 C13.

**Question.** At a limit on open files, where the status changes with standard error's state, which sentence gives the status?

**Answer.**
- **C12 names how many files the compiler has open.** Where a limit on them keeps the compiler from finishing its work, what it does is not specified, except that it does not exit with status 0 or 1.
- **`--help` and `-h` at that limit are under C12**, in place of C2's status 2, by the owner's answer.
- **A full system-wide file table (`ENFILE`) is under C12 too**, at the source, the output and the usage, by the owner's answer on `ENFILE`.
- **C13 gains a clause.** Where running out of open files, at the process's limit or at a full system table, stops one of two runs that differ only in standard error's state, or both, C13 does not compare them. The system's table is in the clause by the owner's answer on H1.

#### The texts
The C13 clause goes directly after C13's line, as two new lines of the same paragraph. C13's line stays byte for byte as it is.

The first new line:

> Where the compiler runs out of open files, at its limit on them (`RLIMIT_NOFILE`, which `ulimit -n` sets) or because the system's table of open files is full (`ENFILE`), the status can depend on whether standard error can be written, because a descriptor that is closed, or open only to name a file, when the compiler starts leaves room for another number of open files.

The second new line:

> Where the compiler is run twice the same way, except that standard error can be written in one run and not in the other, and running out of open files in either of those ways keeps it from finishing its work in one of the two runs, or in both, what it does in each run is what sections 6.1 to 6.3 allow, C12 among them, and the two need not agree (V1).

Against the clause at `e5a716b`, which named `RLIMIT_NOFILE` only (its first sentence is the one quoted under wording B): the first sentence names both ways of running out of open files, and "leaves another number of descriptors free" becomes "leaves room for another number of open files", which holds for both; in the second, "that limit" becomes "running out of open files in either of those ways". This is the owner's answer on H1 ("The ruling"). "In either of those ways" ties the second sentence to the first sentence's two ways, so that it does not reach a refusal with the same error code that comes from neither, such as one injected by a filter (the guardian agent on `b72d6b9`; `7f32da8` said "running out of open files" alone).

C12's sentence, line 413, becomes the following. The general sentence after it is unchanged, and still follows it directly.

> The memory and the time a compiler needs, the threads and processes it starts, and how many files it has open are not specified, and neither is what happens when it cannot have them or exceeds a limit set on them, except that, if it cannot finish its work for want of them, it does not exit with status 0 or 1 (C12, V1).

Against today's: "and the threads and processes it starts," becomes "the threads and processes it starts, and how many files it has open"; "(C12)" becomes "(C12, V1)". "How many" makes plain that the number is what is unspecified: which files may be on descriptors 0 to 2 stays W2's (F4).

After the general sentence, a new sentence on the same line. It is the owner's answer on C2 against C12 ("The ruling"), and the choice (a) of the revision at `4de717a`, worded to name open files and not memory, time, threads or processes:

> When `vertex --help` or `vertex -h` cannot write the usage for want of the files it may have open, what it does is as C12 says, in place of C2's status 2 (V1).

"For want of the files it may have open" reaches a limit on them and a full system-wide file table (`ENFILE`) alike. The owner's answer "C12 governs" covers the first and the answer on `ENFILE` the second, so the words stay (G1).

It lives in section 6.3, beside C12, and not in C2's line of section 6.1, for two reasons:
- section 6.3 is where the text already says which status gives way to which (W2's "in place of any other");
- the acceptance then changes nothing outside the header and section 6.3.

It comes after the general sentence and not between C12's and the general sentence, so that the general sentence still follows C12's directly and its "Any other" plainly refers back to C12 (G3). The first revision with this sentence, `80027be`, put it between the two.

Line 413 then reads, in full:

> The memory and the time a compiler needs, the threads and processes it starts, and how many files it has open are not specified, and neither is what happens when it cannot have them or exceeds a limit set on them, except that, if it cannot finish its work for want of them, it does not exit with status 0 or 1 (C12, V1). Any other failure to read the source or to write the output that the operating system reports to the compiler, such as a full disk or a quota, is status 2. When `vertex --help` or `vertex -h` cannot write the usage for want of the files it may have open, what it does is as C12 says, in place of C2's status 2 (V1).

C2's line stays as it is, and the table's row 2 keeps saying what a 2 means.

**The header**, in the same commit. On `main` as it is at `f6abea0`:

> the Claude coordinator for ADR-0009, ADR-0010, ADR-0012 and ADR-0016.

> Decision records: ADR-0002 to ADR-0006, ADR-0008 to ADR-0010, ADR-0012 and ADR-0016 in `docs/decisions/`.

If pull request #111 (VTX-028's acceptance of ADR-0014) merges first, its header names ADR-0014, and the two lines become:

> the Claude coordinator for ADR-0009, ADR-0010, ADR-0012, ADR-0014 and ADR-0016.

> Decision records: ADR-0002 to ADR-0006, ADR-0008 to ADR-0010, ADR-0012, ADR-0014 and ADR-0016 in `docs/decisions/`.

Pull request #111 merged first, as `54e2c4c`, so the acceptance applies this second pair.

**Applied to a scratch copy** (`docs/handoffs/evidence/VTX-034-apply-texts.py`, in memory). V1 and wording B were each applied to the specification at `f6abea0` and at #111's head `d5b4a69`. In all four cases:
- each old text and anchor occurs exactly once;
- each new text is this record's quoted line, verbatim, and occurs once after the change;
- C13's line, section 6.2 and every line that begins with "| `" are unchanged;
- the only lines marked `-` or `+` are the two lines of the header, line 413 (418 at #111), and the two new lines after C13. That is eight lines marked in each case: four for the two header lines, two for line 413, and the two new lines (`docs/handoffs/evidence/VTX-034-apply-texts.txt`).
- For V1, line 413 is taken from this record, as quoted in full above, and not assembled by the script. The script fails unless that line is C12's new sentence, the general sentence, unchanged, and the sentence on `--help` and `-h`, each once and in that order (G3; H2). It does not read the prose that describes the order.
- Wording B keeps the clause as it stood when the owner chose wording A.

**Applied at acceptance.** VTX-034's second step ran the same script with `--write` on `main`'s specification at `54e2c4c`, which is #111's head's byte for byte (blob `f94400eb…`). Every check passed for both wordings, and only then was wording A's result written over the specification (`docs/handoffs/evidence/VTX-034-apply-accept.txt`).
- The run's lines are the stored output's #111 half, the file's name aside: eight lines marked, the header's two, the clause at 405 and 406, and C12's line from 418 to 420.
- `git diff 54e2c4c` of the specification shows those eight lines and no other, and lines 405, 406 and 420 are each quoted in full in this record once.

#### Why the texts are placed as they are
- **C13's line is left as it is**, and the clause follows it.
  - W2 cites C13 at lines 404 and 407.
  - ADR-0014 relies on "This is the rule of section 5.2 for a trap.".
  - Changing the line would reopen what both say.
- **The clause applies only where running out of open files keeps the compiler from finishing in one of the two runs, or in both.** C13 keeps comparing in every other case (requirement 4).
- **"In one of the two runs, or in both" says what the clause needs.** "In either run", which the first revision said, can be read as "in neither run", as in "kept from landing at either airport". Under that reading the clause would reach only rows in which both runs are stopped, and rows 1, 2, 4, 5 and 7 would stay departures (F1).
- **"Run twice the same way" names the comparison that C13's "otherwise" makes.** That way the clause covers both directions (rows 1 and 2). It also covers the case where only the run with standard error writable meets the limit: row 2's 0 against 2, and `--help` with `pup` at limit 4, 0 against 2.
- **The clause names both ways of running out of open files**: the process's limit, `RLIMIT_NOFILE`, as ADR-0014 names `RLIMIT_FSIZE`, and a full system-wide table, `ENFILE`.
  - The system's table is in the clause by the owner's answer on H1 ("The ruling"). At `e5a716b` the clause named `RLIMIT_NOFILE` only, so at a full table C13 still compared the two runs, and the pair the reviewer agent traced, `uuu` 0 against `uuc` 2, would have departed from C13.
  - "Leaves room for another number of open files" holds for both. At the limit, a descriptor that is only a path pushes the runtime's `/dev/null` to a higher number; at a full table, the runtime's `/dev/null` for a closed standard error takes one more entry.
  - Neither a full table nor the pair was measured: the owner's answer rests on the reviewer agent's traces and injection (`VTX-034-enfile.sh`), and ADR-0012 line 495 lists `ENFILE` among what is argued and not run.

#### How V1 reads every row
For each row, the condition was read again as written now, "in one of the two runs, or in both":
- **One run stopped by the limit:** rows 1, 2, 4, 5 and 7.
- **Both runs stopped:** rows 3, 6, 8 and 11. One run is ended by the loader or the runtime, and the other run's source, usage or runtime meets the limit.
- **No limit:** rows 9 and 10.

The columns for wording B and wording L are for comparison only.

| # | Rows | Today's text | V1 | Wording B, not taken | Wording L, not taken |
| --- | --- | --- | --- | --- | --- |
| 1 | 2 against 0 or 1, both commands, E66 | open | conform: the run that met the limit gives 2, which C12 allows; the other finished | conform: 2 by the general sentence, or by C2 for `--help` | conform |
| 2 | 0 or 1 against 2, B2R, E66 | open | conform: the run with standard error writable met the limit | conform | conform |
| 3, 6 | 2 against the loader's 127, limit 3 | #94, #102 | C13 does not compare them. B2R's 2 comes from the source's `EMFILE` (C12 under V1) and the usage's `EINVAL` (C12, by V1's sentence on `--help`). Whether the 127 is the compiler's stays #94's | the same, with B2R's 2 from the general sentence and C2 | the same |
| 4, 5 | E70, no filter, both directions | open | conform | conform | conform |
| 7 | 2 against 0 under #98's filters | open | conform | conform | conform |
| 8 | 134 against 2 under #98's filters, at a limit | departure, carried (#98) | **conform**: both runs met the limit, the one with standard error unusable when the runtime opened `/dev/null`, and C12 allows an abort | departure from C13, carried, as today | conform |
| 9 | E69, `close(2)` killed, no limit | departure, carried | departure, as today | departure, as today | **no longer a departure from C13**: no write failed. What it is then turns on ADR-0011's question |
| 10 | second `openat` refused, no limit | `uuc` departure, recorded | as today | as today | **no longer a departure from C13**, as row 9 |
| 11 | 134 against 2, `dev`, limits 1 and 2, no filter | departs from C13 by ADR-0012's reasoning; listed as row B | **conform**: the runtime's open of `/dev/null` met the limit | departure from C13, as today | conform |
| 12 | row B, limits 1 and 2 | #69, #79 not fixed | `dev`: **meets C12**; `absent`: not decided (below) | as today | as V1 |

**`--help` and `-h`, the case that tests the text**, from the rows:
- `uup` at limit 4 gives 2 against `uuu`'s 0 (row 4, both commands), with "cannot write the usage: Too many open files (os error 24)" where standard error can show it. Under V1, C13 does not compare the runs. The 2 is what C12 allows; by V1's sentence on `--help`, C2's 2 is no longer required there.
- `pup` at limit 4 gives 0 against `puu`'s 2 (row 5, B2R). It conforms because the run with standard error writable met the limit.
- `--help` at a limit of 3, with standard input closed and standard output only a path, gives 2: "cannot write the usage: Invalid argument (os error 22)" (`tools/cli/tests/start_limit.rs`, line 87 on `main` at `b828fbe`, from #105). Standard error is usable and nothing is compared. V1 allows the 2. The test's own words, "the command's choice among what W2 allows", stay true.
- The 30 `--help` rows of row 8 conform under V1, with the rest of row 8.

**At a full system table**, outside #102's rows: the pair the reviewer agent traced on #105's command, `check ok.vtx` giving 0 in `uuu` and 2 in `uuc`, conforms under V1, since running out of open files kept the `uuc` run from finishing. Argued from traces and an injected `ENFILE` (`VTX-034-enfile.txt`), not measured on a full table ("The ruling").

#### Does C12 outrank the other sentences that give status 2?
Under V1, C12 reaches a failure for want of a descriptor, and four other sentences give such a failure status 2. Whether the accepted text decides which governs differs from one to the next:
- **The general sentence** (line 413). Decided by its own words: it covers "Any other failure", so it yields to C12. Under V1, `EMFILE` on the source or the output is C12's: never 0 or 1, no longer "status 2". So is `ENFILE`, since C12's "cannot have them" reaches it. This is a reading of the text.
  - It is also a loosening the owner was not shown in these words. Comment 7808143789 said that `EMFILE` on the source's open is status 2. The option the owner chose on 2026-12-21 said "unspecified, never 0 or 1 for unfinished work" and did not name the source or the output.
  - The owner's later answers name it: "every unfinished command" for C2 against C12, and "Accept for ENFILE" for a full system-wide table ("The ruling").
- **W2's second paragraph** (lines 406 and 407). Decided by its own words: its 2 is "in place of any other that sections 6.1 to 6.3 would give the command line". 2 is within C12's bound, so both hold, and where that paragraph applies the status is 2. A reading.
  - The gloss of the option the owner chose for C2 against C12 said that every unfinished command "is only promised 'not 0 or 1'". W2's 2 survives that. The guardian agent finds this needs no decision, and the owner is told at acceptance ("Follow-up").
- **The table's row 2** (line 396). It says what status 2 means, as row 3 says what 3 means. ADR-0010 already read C12 as standing beside the table: a limit may give status 3 after a clean `check`, "and that is not a defect" (Amendments, line 1019). Read the same way, row 2 says what a 2 means and does not require one where C12 governs. A reading, by that precedent.
- **C2** (line 289). **Not decided by the text; decided by the owner on 2026-12-21: C12 governs** ("The ruling").
  - C2 gives `--help` "status 2 if the usage cannot be written" and yields to nothing. C12, as V1 words it, leaves the outcome open, never 0 or 1, when the compiler cannot finish for want of a descriptor, and yields to nothing either.
  - At a limit, the usage's duplicate of standard output fails, and both sentences reach that failure.
  - ADR-0010's review checked that "an `EMFILE` injected into the duplicate of descriptor 1 gives status 2" (line 1275), under C2, when open files were outside C12.
  - The revision at `4de717a` put two choices, and the owner took the first:
    - **(a) C12 governs, taken.** `--help` at a limit may end in any way but 0 or 1, as the source and the output may. Its sentence is now part of V1's text ("The texts"), worded for open files. At `4de717a` the sentence read "for want of them", which would also have reached memory, time, threads and processes. Its words also reach a full system-wide file table, which the owner's answer on `ENFILE` covers (G1).
    - **(b) C2 governs, not taken.** `--help` at a limit would have given 2. Its sentence would have been:

      > A usage of `--help` or `-h` that cannot be written for want of them still gives status 2 (C2, V1).

  - This command gives 2 there, so no row changes.
  - **C2's last sentence**, "If standard output is closed when the compiler starts, the status is 0 or 2 (C2)", is also a status C2 gives `--help` and `-h`. V1's sentence names only "C2's status 2".
    - **The reading:** where `--help` or `-h` cannot write the usage for want of the files it may have open, V1's sentence governs in place of C2's "0 or 2" too. The owner's answer "C12 governs" was given for the option "every unfinished command, --help included, is only promised 'not 0 or 1'", so the reading is within that answer. The guardian agent named it on `1d29a65` (comment 7926971943), and the coordinator took it there.
    - **So these rows meet C12:** in `dev`, with descriptor 1 closed, `--help` and `-h` give 134 in row 11's `ccc`, `pcc` and `ucc` at limit 2, and in row 12's `ccc`, `ccp` and `ccu` at limit 1. Read narrowly, they would depart from C2, against the owner's acceptance of "the abort at limits 1-2". The owner is told ("Follow-up" item 4, point 5).
    - **Checked against E66's stored rows** (`mx/out/dev-base.txt`, `dev-b2r.txt` and `mx/out-release/`). In each of the six states both command lines give 134 by SIGABRT, in today's command and in B2R alike: 12 rows a debug build. The release builds ran limit 1 only, and give 134 in its three states: 6 rows a build.
    - **What the reading leaves.** With descriptor 1 closed at these limits, the other states in `dev` give 2, which C2 allows, or the loader's 127, which stays issue #94's. In `absent`, 12 states with descriptor 1 closed give 134 in each debug build; they are row 12 in `absent`, which V1 does not decide ("What V1 does not decide").

#### Why wording A
By `PILLARS.md`'s order:
- **Correctness.**
  - It decides every row of #102, in both directions, `--help` among them.
  - It does not let the status claim success or a rejected program for work not done.
  - It claims "not 0 or 1" of a compiler at a limit, where wording B claims 2. This command gives 2 at the source, the output and the usage in every row measured.
- **The ruling's own words.** Wording A is the owner's ruling for C12.
- **It decides nothing else in passing** (requirement 3). It needs no answer to ADR-0011's question, since C12 allows an end by a signal at a limit, as ADR-0010 found it allowed an abort under `ulimit -v`.

**What it costs.** The owner accepted all but the last of these on 2026-12-21, in the words of the four options chosen:
- **The 90 rows of #98 at a limit (row 8) stop being departures from C13.**
  - #98's count of departures from C13 falls from 128 to 38, plus the second case.
  - B2R still differs from today's command under those filters, so #98 stays open as a known limitation.
- **Rows 11 and 12 in `dev` meet C12.**
  - ADR-0012 counts row B among the cases where issues #69 and #79 are not fixed (lines 500, 942 and 1032). So of W4's row B. Since VTX-049's implementing step row B3′ of RFC-0006 is left of it, under issue #69.
  - The owner's release decision W3 says that v0.1 is not released with #69's defect.
  - The owner accepted that "the abort at limits 1-2" becomes conforming and that this bears on W3. The option did not tell `dev` from `absent`, and this record does not take the answer as covering row 12 in `absent` ("What V1 does not decide").
- **A loosening for every v0.1 compiler at a limit on open files.** Where today's general sentence requires 2 for `EMFILE` on the source or the output, V1 allows any outcome but 0 or 1.
  - ADR-0006's consequence "Status 3 after a clean `check` is a compiler defect by definition" no longer holds for a limit on open files, as ADR-0010 already says for memory, time, threads and processes.
  - The owner's second answer of 2026-12-21 names it: "every unfinished command, --help included, is only promised 'not 0 or 1'".
  - The third extends it to a full system-wide file table: "running out of open files, whether the process's own limit or the system's table, is under C12".
- **`--help` and `-h` at that limit lose C2's definite 2.** By the owner's answer, they are under C12 too.
- **C13 promises less at a full system table too.** Two runs that differ in standard error's state need not agree where the table's being full stops one of them, or both. The owner's fourth answer names it: "V1's C13 clause covers running out of open files either way: the process's limit or the system's table".
- **Today's command's aborts at limits 3 to 5 in `dev` meet C12.** B2R already replaces them with statuses. Not put to the owner as a question: the guardian agent finds them within "every unfinished command", and the owner is told at acceptance ("Follow-up").

**What would change it:** the owner overruling at acceptance, for wording B or for another option. N108-1 applies to option 2.

#### How the text departs from the words the owner was shown
The words shown on 2026-12-17 were: "C12 names open files among the resources whose limits are unspecified (never status 0 or 1 for unfinished work), and C13 is clarified to be about a failed write only".

**C12.** V1 follows the words. It says "how many files it has open" (F4), the words of the option the owner chose on 2026-12-21.

**C13.** V1 does not rewrite C13 to be about a failed write. It keeps C13's sentence and adds a clause that applies only where running out of open files stops one of the two runs compared, or both. That is the second half of the clause the coordinator recommended ("it does not promise the same status to two starts that differ in which descriptors are open where a limit on open files is reached"), without its first half, and widened to a full system table by the owner's answer on H1.

**Why.** Read literally, "about a failed write only" would take out of C13 every case in which no write fails, beyond the question put to the owner:
- **Rows 9 and 10.** #98's 38 rows where a filter kills `close(2)`, and its second case, stop being departures from C13. The owner decided on 2026-12-11 and 2026-12-21 that they are departures, and the coordinator's comment 7809085085 says that the 38 "are not touched by either wording".
- **Issue #69.** ADR-0012 says (line 297) that today's abort, with standard error alone closed and `/dev/null` not openable, "departs from C13 … (W3)"; no write fails there.
- **W2's two references to C13**, lines 404 and 407. They use C13's "otherwise" for descriptor 2 closed or only a path at the start, where no write is made.
- **ADR-0014's case** ("Beyond the question"): a write that succeeds and raises SIGIO through an owner set on the other end of a pipe. ADR-0014 says that "VTX-034 does not change it".

**The owner was told this difference on 2026-12-21, in the question as put, and chose wording A over "Your words, literally".**

## Issue #98's departures, row by row
Rows 8 and 9 are from `VTX-034-rows.txt`; row 10 is from R105-5 and `VTX-034-second-case.txt`. Every row is B2R's with descriptor 2 unusable, against B2R's own row with descriptor 2 usable.
- "err:N" is a filter that refuses `close(N)` with an error, and "err:all" one that refuses every `close`.
- Each group of row 8 is six rows: `--help`, `build ok.vtx -o out` and `check ok.vtx`, debug and release.

| State | Filter | Limit | Rows | B2R, descriptor 2 unusable / usable | Today's command | Today's text | V1 | Wording B, not taken |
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
| `uuc`, `check ok.vtx` and `--help` | second `openat` of `/dev/null` refused | none | R105-5; `4de717a` | 134 / 0 | 0 | departure | departure | departure |
| `cuc`, `check ok.vtx` and `--help` | the same | none | R105-5; `4de717a` | 134 / 134 (`cuu`) | 0 | in the second case, not a departure from C13 | as today | as today |

**The row with descriptors 0 and 2 closed** is in #98's second case: 134 where today's command gives 0. It is not a departure from C13, as the coordinator's correction on issue #98 says (comment 7918712668, correcting comment 7914470078):
- **C13 compares two runs that differ only in whether standard error can be written.** The pair of this row is `cuu`: descriptor 0 closed, descriptor 2 usable.
- **Measured at `4de717a`** on #105's command (`badb106f…`), `cuu` gives 134 too, for `check ok.vtx` and `--help` alike. The trace shows why: the start's open of `/dev/null` on 0 is closed again, and the runtime's open is the second, which is refused.
- **Both runs end by SIGABRT, so C13 does not set them apart.** This is how ADR-0012 line 514 treats `uup` killed at `close(3)`.
- **The departure from C13 in the second case is the row with standard error alone closed,** 134 against 0. The owner's answer "Yes, record the C13 part" was about that row.

Two corrections stand behind this:
- The first revision of this record called the row "left unclassified, as R105-5 left it", which was wrong (the guardian agent's finding).
- R105-5 and comment 7914470078 had counted it as a departure, comparing its 134 with 0, the status with every descriptor open.

**Totals.**
- **V1:** 38 of #98's 128 depart from C13, and so does the second case with standard error alone closed.
- **Wording B, not taken:** all 128, and the second case.
- **Wording L, not taken:** none.

**Does running out of open files bear on the second case?** No. V1's clause turns on the cause, not on an error code, and neither of its two ways was the cause:
- no limit on open files was set in R105-5's runs, in `count-probe.txt` or in the runs at `4de717a`, so none was reached;
- the system's table was not full: the refusal came from `strace`'s injection, not from the kernel, and this host's `fs.file-max` is 9223372036854775807 (read on 2026-12-21).

So the compiler did not run out of open files, and V1's clause does not reach the second case. Whether a filter that counts opens could also meet a limit was not measured.

## What V1 does not decide
- **Issue #94 (rows 3 and 6).** Whether the loader's 127 at limits 1 to 3 is the compiler's status, which is W2's open question about an end before the compiler's own code. Under V1, C13 does not compare those rows, so neither answer makes them a departure from C13.
- **Row 12 in `absent`.** There, `poll` fails because of the limit, and the runtime's open of `/dev/null` then fails because there is none. Whether C12 reaches an end with two causes is not decided. ADR-0012 keeps it among #69's and #79's cases, and the owner's answer on "the abort at limits 1-2" is not read as covering it. Since VTX-049's implementing step that end is status 2, with the start's line where standard error is usable, and nothing is left to decide. Under a policy that refuses `fcntl` for one or two of the three (RFC-0006, row B3′) the abort stays, and is as undecided as before.
- **C2 against C12 when memory, time, threads or processes run out.** The owner's answers are about open files, and V1's sentence on `--help` names only them.
- **ADR-0011's open question.** It stays open; V1 does not need it at a limit.

## Everything the change touches
Line numbers are those of `main` at `f6abea0`. They hold at `b828fbe`, since #105 changed no line of the specification or of a decision record (`git diff --stat f6abea0 b828fbe`). In the specification they have moved twice since:
- by 5 from line 289, when #111 merged as `54e2c4c` ("#111 first, then V1's acceptance", below);
- by a further 2 from line 405, with V1's texts applied: the clause at 405 and 406, W2 at 408 to 414, O6 at 416, Z4 at 418 and 419, and C12 at 420. C2 stays at 294, section 6.3 at 396, the table's row 2 at 401 and C13 at 404.

ADR-0010's and ADR-0012's lines have not moved: neither #111 nor this acceptance changes either record (`git diff --stat f6abea0 54e2c4c`). Since then #113 has moved ADR-0012's lines and rewritten some of those cited here ("ADR-0012's lines after pull request #113", a note of 2026-12-22 at the end of this record).

### Pull request #111, in either order
**#111 merged first**, as `54e2c4c` on 2026-12-21, so "#111 first, then V1's acceptance" is the order that holds, and the other is kept below as it was written.

Pull request #111 (head `d5b4a69`, VTX-028's acceptance of ADR-0014):
- changes the specification's lines 4 and 5 and section 5.2;
- leaves section 6.3 byte for byte as it is (the diff of section 6.3 to the end of the file between the two is empty);
- rewrites ADR-0014, which moves or rewrites every line of it cited here. The first revision of this record said that no line of a decision record cited here changed with it; that was wrong (the guardian agent's finding).

**#111 first, then V1's acceptance.**
- The specification's lines cited here from line 289 move by 5: C2 294, section 6.3 396, the table's row 2 401, C13 404, W2 406 to 412, O6 414, Z4 416 and 417, C12 418.
- V1's header texts are the second pair above.
- ADR-0014's lines cited here are #111's: 193 becomes 210, 272 becomes 294, 300 becomes 328, 314 becomes 343, 358 becomes 452 (454 on `main` since #115) and 365 becomes 460 (462 on `main` since #115).
- Line 343 is rewritten. It says that "Section 6.3 is not touched, and Y1 narrows nothing that C13 promises", and that "C13 speaks of whether standard error can be written, not of signals sent to the compiler". Both stay true under V1, whose clause is about running out of open files and names no signal; wording B's would have named one.

**V1's acceptance first, then #111.**
- V1's header texts are the first pair.
- #111 is then written against them, as ADR-0014 line 300 (328 at #111) says: its header lines name ADR-0016 as well, and its check that each old text occurs once runs on the specification with V1.
- ADR-0014's lines on `main` stay as cited here until #111 merges, and #111's line 343 is true of section 6.3 with V1, as above.

This record merging as Proposed and #111 share no file.

### The specification

| Line | Sentence | After V1 |
| --- | --- | --- |
| 4, 5 | the header | changed, as above |
| 289 | C2: `--help` gives 2 "if the usage cannot be written", and "0 or 2" if standard output is closed when the compiler starts | stays as written. For want of the files it may have open, V1's sentence on line 413 puts the case under C12, in place of C2's 2, by the owner's answers, and in place of its "0 or 2" too, by a reading within them ("Does C12 outrank …") |
| 396 | the table's row 2, "usage or I/O error" | stays true, read as ADR-0010 read row 3 beside C12 |
| 399 | C13 | unchanged; the clause follows it |
| 404 | W2: "the status the compiler would otherwise have exited with (C13)" for a path that names descriptor 2 | stays true. At a limit, V1's clause and this sentence both apply, and do not conflict |
| 406, 407 | W2: "what it cannot write is lost (C13)"; "the status C13 would keep (W2)"; "in place of any other" | stay true. W2's 2 is within C12's bound, and stands where W2 applies |
| 409, 411, 412 | O6, Z4 | untouched |
| 413 | C12 and the general sentence | C12 changed; the general sentence unchanged, still directly after C12's, and it yields to C12 for open files by its "Any other"; then the new sentence on `--help` and `-h` |

Nothing else in the specification cites C12 or C13 (`grep`).

### Accepted decisions
Records are not edited: a sentence that describes the text as it stood when it was written stays true of that date, and V1's amendments are stated here.
- **"Stale"** means the sentence says something of the specification, or of the departures v0.1 carries, that V1 makes untrue.
- **"History"** means it records what was decided or measured then, and stays true.
- The last column says which pull request brings a stale sentence up to date. For ADR-0012 that is the pull request that owns it, under VTX-026, as the board's entry for VTX-034 says.

| Record and line | What it says | After V1 | Brought up to date by |
| --- | --- | --- | --- |
| ADR-0010, C12, lines 740 to 782; Amendments, line 1019; review, line 1103 | open files kept out of C12's list; C12's amendment of Z4 and of ADR-0006's consequence | amended by V1 | this record ("Amendments") |
| ADR-0010, C13, lines 784 to 808; Amendments, line 1020 | C13's answer and text | amended by V1 | this record |
| ADR-0010, line 252 | what `--help` does when the usage cannot be written; C13's reason does not carry over to C2 | true: C2's reasoning. For want of the files it may have open, V1 puts C2's case under C12, by the owner's answers | this record ("Amendments") |
| ADR-0010, line 1275 | "an `EMFILE` injected into the duplicate of descriptor 1 gives status 2" | history: a check of the command, which still gives 2 | nothing |
| ADR-0011, line 154 | "C13's sentence has no exception, and C12 … names memory, time, threads and processes" | true of its date. Its point, the size of a file, is untouched | nothing |
| ADR-0011, X3, X4, X5 and their lines on C13 | C13 kept under a limit on file size | untouched: V1 is about open files only | nothing |
| ADR-0012, lines 297, 361, 459, 514, 1021, 1031, 1058, 1117 | issue #102's rows open, not carried, assumed by no fixture | stale once V1 is accepted | VTX-026's pull request |
| ADR-0012, line 1025, the limitation statement | "With standard error closed, the status of a command line is what it would otherwise be (C13), except …" | stale: where the compiler runs out of open files, at its limit or at a full system table, it can differ | the same |
| ADR-0012, lines 514, 952, 1030, 1039, 1079 | 128 rows depart from C13; "108 of #98's rows" | stale: 38 and 30 | the same |
| ADR-0012, lines 49 and 461 | the owner's decisions of 2026-12-11, approving the departure from C13 and "the 128 rows" | history; but 90 of those 128 no longer depart, which the owner accepted on 2026-12-21 | the same, if it records the change |
| ADR-0012, lines 319 and 320 | "C12 names memory, time, threads and processes and not descriptors"; "ADR-0010 put a limit on open files under its general sentence" | stale as statements of the specification; line 320 stays true of ADR-0010 | the same |
| ADR-0012, lines 326 and 946 | ADR-0010 dropped a limit on open files as C12's example; whether the loader's 127 is the compiler's is open | history; the open question stays open (#94) | nothing |
| ADR-0012, lines 312 and 1019 | today's runtime aborts at a limit of three open files even where `/dev/null` can be opened (#79) | true as a description. Under V1 that abort, in `dev`, meets C12; not put to the owner as a question, the owner is told at acceptance, and B2R replaces it | the same |
| ADR-0012, lines 500, 942 and 1032, and W3 | row B, at a limit of one or two open files, among #69's and #79's cases, "Issues #69 and #79 stay open for them" | stale for `dev`, where row B meets C12, as the owner accepted for "the abort at limits 1-2"; true for `absent` | the same |
| ADR-0012, lines 7, 63, 1053, 1189, 1227 | the record's history | true of their date | nothing |
| ADR-0014, lines 193, 272, 300, 314 at `f6abea0`, where it was Proposed; 210, 294, 328, 343 on `main` since #111 accepted Y1 and merged | VTX-034 changes section 6.3; shares only the header with Y1; section 6.3 not touched by Y1 | true | nothing; #111 rewrote line 314 as 343 (above) |
| ADR-0014, line 358 at `f6abea0` (452 on `main` since #111, 454 since #115) | "VTX-034 does not change it", the `O_ASYNC` case | true under V1; it would be false under wording L | nothing |

ADR-0005, ADR-0006 and ADR-0009 do not cite C12 or C13.

### Elsewhere
- **The board.** VTX-011's entry says that its evidence names the rows "as decided or as undecided". That stays true, and its wording is the coordinator's. VTX-034's own entry is the coordinator's.
- **Issues.**
  - On issue #98, the "Specification" section's count of 128 falls to 38; the coordinator updates it. The coordinator has already corrected the count of the second case (comment 7918712668).
  - Issue #102 is closed by the coordinator after the acceptance merges.
- **Code and tests.**
  - On `main` at `b828fbe`, these stay true:
    - `tools/cli/src/report.rs` line 12 (C13 for a failed write);
    - `tools/cli/tests/file_size_limit.rs` line 9 (C13 under a limit on file size);
    - from #105, `tools/cli/xfsz/src/lib.rs` line 42 ("neither 0 nor 1 (section 6.3, C12)", for a start that cannot fill), and `tools/cli/tests/start_limit.rs`.

### What a user of v0.1 sees change in what any command does: nothing
- No code changes under VTX-034.
- The specification is not an input of the `vertex` command. In a build of the workspace at `f6abea0` (`orchestration/capped cargo build --locked --workspace --all-targets`), one of the 29 dependency files names `docs/specification/language-v0.1.md`: the test build of `vertex-compiler`. Its `compiler/diagnostics/tests.rs` reads only section 6.2 and its table of escapes, which V1 leaves byte for byte as they are. The dependency files of the `vertex` binary and of the three libraries do not name it.
- What changes is what the specification promises where the compiler runs out of open files, which the guardian reports.

## The limitation for a user of v0.1
VTX-011 carries this statement if V1 is accepted:

> Where `vertex` runs out of open files, at its limit on them (`ulimit -n`, `RLIMIT_NOFILE`) or because the system's table of open files is full (`ENFILE`), its status can depend on whether standard error was usable when it started, since a descriptor that is closed, or open only as a path, leaves room for another number of open files. Where running out of open files keeps it from finishing its work, `--help` and `-h` included, the specification leaves its status open, except that it is never 0 or 1. This command gives 2 with a message where it can write one, and is ended by SIGABRT in some starts: under a filter that refuses a `close` (issues #79 and #98); at limits of 0, 1 and 2, under a policy that refuses `fcntl` for one or two of the three descriptors (issue #69), or a tool that refuses one call of `fcntl` by its count (issue #98); and, where few files may be open, under a policy that makes a call answer falsely, so that `fcntl` calls an open descriptor closed or a closed one open, or `dup` reports a duplicate that it did not make (issue #120). What it does at a full system table was not measured.

(Corrected on 2026-12-23: the statement said "limits of 1 and 2" and "two or three", which is so of the command `cargo build` gives, with `/dev/null` in place. The official command, linked statically since ADR-0015's option A, has no loader that ends the start with 127 before the runtime's abort. In an ordinary start, with 1 or 2 alone closed at a limit of 1, and with 2 alone closed at a limit of 2, it is ended by SIGABRT, measured on `main` at `ab179fa`. At a limit of 0 it is ended so with any one of the three closed, where the other command's loader gives 127 (measured on 2026-12-23, pull request #124). ADR-0015, V5, has the counts for limits of 1 and 2. V1 leaves these ends to C12 as it did.) (Changed on 2027-01-01 with VTX-049's implementing step, as RFC-0006 has it, "What the records then read", row 30. The statement said "where the limit leaves its runtime no descriptor: in some starts at limits of 0, 1 and 2 with one or more standard descriptors closed, and under a filter that refuses a `close` (issue #98)", which is so of a command without that step. With it the ends by SIGABRT that the correction before this one names are status 2.)

**If V1 is overruled for option 2**, the statement names the rows of issue #102 as departures from C13. **If it is left open**, it names them as undecided by the specification.

**Before release, the owner's, and carried by VTX-011** with the rest of what this record leaves open (the guardian agent on `b72d6b9`, comment 7922020555):
1. whether row 12 in `absent` still counts under W3 ("What V1 does not decide"); Since VTX-049's implementing step there is nothing left to ask without a policy, since the end is status 2. Under a policy that refuses `fcntl` for one or two of the three (RFC-0006, row B3′) it is 134 as before, and the question stays;
2. whether the `ENFILE` form of #69's abort on `main`'s command still counts under W3, wherever it is reached: wherever the start leaves descriptor 2 to the runtime and the runtime's open of `/dev/null` then finds the system's table full (requirement 4). Among those ways, and not shown to be all of them: the race, in which the table fills between the start's check and the runtime's open (ADR-0012 line 495, argued, not run); row E at a full table, in which a policy that refuses `fcntl` leaves descriptor 2 to the runtime; and row B at a full table, in which a policy that makes `poll` fail does (`docs/handoffs/evidence/VTX-034-enfile-rowe.sh` and `VTX-034-enfile-rowe.txt`, both by injection). Since VTX-049's implementing step row E is none of these ways any more, and row B only where `fcntl` is refused for one or two of the three (RFC-0006, row B3′). The race stays.

## Amendments
Once V1 is accepted:
- **ADR-0010 C13.** C13 gains the clause: where the compiler runs out of open files, at its limit on them or at a full system-wide table, C13 does not compare two runs that differ only in standard error's state when running out keeps the compiler from finishing in one of them, or in both.
- **ADR-0010 C12.**
  - Its list names how many files the compiler has open.
  - Its answer's "for want of memory, time, threads or processes" extends to open files, and so does its amendment of ADR-0009 Z4 and of ADR-0006's consequence "Status 3 after a clean `check` is a compiler defect by definition".
  - Its "How wide the text is" no longer holds for open files: the general sentence yields to C12 for them, at a limit on them and at a full system-wide table (`ENFILE`) alike, by the owner's answer on `ENFILE`.
- **ADR-0010 C2.** A usage of `--help` or `-h` that cannot be written for want of the files the compiler may have open, at a limit on them or at a full system-wide table, is under C12, in place of C2's status 2, by the owner's answers of 2026-12-21, and in place of its "0 or 2" with standard output closed, by a reading within them ("Does C12 outrank …"). C2's own text, and its answer for every other usage that cannot be written, are unchanged.

## Follow-up
Under the board's entry for VTX-034:
1. This record merges as Proposed in pull request #112, whose head `558f1e2` a reviewer agent approved with no findings (comment 7926096212), before V1's acceptance.
2. **The owner's answers** on the wording, on C2 against C12, on `ENFILE` and on C13 at a full system table were given on 2026-12-21 ("The ruling"). The coordinator corrected #98's count of the second case the same day (comment 7918712668).
3. **What the owner's answers do not cover** stays as "What V1 does not decide" lists it. Nothing there blocks the acceptance.
4. **V1's acceptance** is VTX-034's second step, branch `docs/VTX-034-accept-v1`, in a pull request of its own. #111 merged first, as `54e2c4c`, so it applies the texts, the sentence on `--help` and `-h` among them, and the second pair of header texts, by `VTX-034-apply-texts.py` ("Applied at acceptance").
   - It needs a specification guardian's report, a reviewer agent's approval of its exact head, and the owner told. The guardian agent found the acceptance routine on `c30e624` (comment 7922475490), and the three points it carried to the acceptance are answered ("Review").
   - **What the owner is told, with no decision needed** (the guardian agent's four points on `b72d6b9`, comment 7922020555, the first two also its point 4 on `3c34905`, as it restated them on `c30e624`, comment 7922475490; and a fifth from its report on `1d29a65`, comment 7926971943):
     1. today's command's aborts at limits 3 to 5 in `dev` (#79; ADR-0012 lines 312 and 1019) meet C12 under V1. They fall within "every unfinished command", and the fixed command (B2R) replaces them. "Today's command" is the one before #105;
     2. W2's 2 survives where W2 applies, although the gloss of the option chosen for C2 against C12 promised only "not 0 or 1" for every unfinished command;
     3. the `ENFILE` form of #69's abort, with standard error alone closed and the runtime's `/dev/null` refused because the system's table is full, now conforms (requirement 4). Like "the abort at limits 1-2", this bears on W3. On `main`'s command it is reached wherever the start leaves descriptor 2 to the runtime and the runtime's open of `/dev/null` then finds the system's table full; among those ways, and not shown to be all of them, the race, row E at a full table and row B at a full table (`VTX-034-enfile-rowe.sh` and `.txt`, row E and row B by injection); Since VTX-049's implementing step, of these, the race, and row B's form only where `fcntl` is refused for one or two of the three (RFC-0006, row B3′);
     4. the widening to the system's table rests on traces and an injected `ENFILE`, never on a full table. That evidence is stored as `docs/handoffs/evidence/VTX-034-enfile.sh` and `VTX-034-enfile.txt`, and was run again for this record (the reviewer agent's J1 on `b72d6b9`), with the row E and row B probe as `VTX-034-enfile-rowe.sh` and `.txt`;
     5. C2's "0 or 2" with standard output closed gives way to V1's sentence too, where `--help` or `-h` cannot write the usage for want of the files it may have open. This is a reading within "every unfinished command, --help included" ("Does C12 outrank …"). So in `dev`, `--help` and `-h` giving 134 with descriptor 1 closed meet C12: row 11's `ccc`, `pcc` and `ucc` at limit 2, and row 12's `ccc`, `ccp` and `ccu` at limit 1, in today's command and in B2R alike. Read narrowly, they would depart from C2.
   - **Before release, not before acceptance:** the two points VTX-011 carries ("The limitation for a user of v0.1").
   - **Superseded:** the guardian agent proposed on `e5a716b` a third item to tell, that C13 still compares the two runs at a full system table (comment 7921022073). The owner's answer on H1 widened V1's clause to that table instead, so C13 no longer compares them there and nothing is left to tell. That the full-table pair conforms rests on the reviewer agent's traces, not on a measurement, as the question put to the owner said.
   - VTX-028's acceptance has merged (#111, `54e2c4c`). V1's merges one at a time with any step of VTX-026 that changes the specification, as the board's entry says.
5. **After it merges:**
   - the sentences of ADR-0012 listed above ("Accepted decisions") are brought up to date by the pull request that owns ADR-0012, under VTX-026, and not by VTX-034. VTX-034's handoff lists them with their words for that pull request;
   - #98's count is updated, and #102 is closed, by the coordinator.
6. **If V1 is overruled for option 2**, the question is decided with section 6.3 unchanged, and the rows are departures (N108-1). **If it is overruled for option 3**, the question stays open as ADR-0012 has it.

No fixture or release statement assumes the answer before the acceptance merges.

## Consequences and risks
- **Every reader.** C13 promises less, where the compiler runs out of open files, than its first sentence says on its own; V1's clause, directly after it, says how much less.
- **V1 loosens what a v0.1 compiler must do at that limit**, and makes rows 8, 11 and 12 in `dev` conform. The owner accepted the departures' and W3's part, and the loosening at the source, the output and `--help`, at a limit on open files and at a full system-wide table (`ENFILE`), and C13's clause at a full table, on 2026-12-21.
- **Inherited rows.** The rows are E66's and E70's, on one kernel, 7.0.0-43, and E66's again on 7.0.0-48 (`try-094`); the second-case runs at `4de717a` are on 7.0.0-48. No other kernel, C library or architecture was run.
- **What was measured for this record.** #98's second case, in four states with two command lines on two commands (`VTX-034-second-case.txt`); and the reviewer agent's `ENFILE` probe, run again on #105's command (`VTX-034-enfile.txt`), which traces and injects and fills no table; and its row E probe, run again the same way (`VTX-034-enfile-rowe.txt`), and run once more in VTX-034's second step with row B's mode added.

## Validation
- **`docs/handoffs/evidence/VTX-034-rows.py`**, through `orchestration/capped`, on E66's rows (`try-092/mx-out.tar.gz`) and E70's (`try-093/rows-e69-e70.tar.gz`), extracted from `vertex-evidence/VTX-026/`. Its output is `VTX-034-rows.txt`, "rows: all as expected".
- **`docs/handoffs/evidence/VTX-034-apply-texts.py`**, through `orchestration/capped`, on this record and the specification at `f6abea0` (the same at `b828fbe`) and at `d5b4a69`. Its output is `VTX-034-apply-texts.txt`.
  - Its output shows the first 72 characters of each marked line, so it did not change when V1's second sentence gained "in either of those ways"; the check that the record quotes each new text exactly once did, and it failed on the record before the record was changed.
  - It takes V1's line 413 from this record's full quote of it. On copies of the record it ended with exit 1 where line 413 is not given in full (the reviewer agent's copy `review-112/probe/g3b/adr-order-between.md`, made from `e5a716b`), where the full line puts the sentence on `--help` between C12's and the general sentence, and where one character of V1's widened clause is changed.
  - A copy that changes only the prose describing the order, and not the quoted line, ends with exit 0: the script does not read prose.
  - **At acceptance**, VTX-034's second step gave the script `--write OUT`: with one copy of the specification, and only after every check has passed for both wordings, it writes wording A's result to `OUT`. Run on the record at `558f1e2` with the copies at `f6abea0` and `54e2c4c`, without `--write`, the changed script's output is byte for byte `VTX-034-apply-texts.txt`, as the unchanged script's was. With `--write`, two copies of the specification, or a copy of the record with one character of V1's clause changed, end it with exit 1 and no file written.
  - The run that applied V1 is "Applied at acceptance" above; its output is `VTX-034-apply-accept.txt`.
- **`docs/handoffs/evidence/VTX-034-second-case.sh`**, through `orchestration/capped`, on `vertex-evidence/VTX-026/try-094/bin/vertex-base` (`52b4471a…`) and `vertex-head` (`badb106f…`). Its output is `VTX-034-second-case.txt`.
  - The script's header gives the expected statuses. The implementer agent reports writing them before the first run, but the script and its output arrived in one commit, `4de717a`, so that order rests on the implementer agent's report and is not shown by the history (the reviewer agent's "Not verified" on `3c34905`).
  - The reviewer agent reran it on the stored binaries, and all 16 statuses matched the stored output.
- **`docs/handoffs/evidence/VTX-034-enfile.sh`**, the reviewer agent's probe as its comment 7921971957 gives it, with the injection given beside it, through `orchestration/capped`, on `vertex-evidence/VTX-026/try-094/bin/vertex-head` (`badb106f…`, checked by `sha256sum` before the run). Its output is `VTX-034-enfile.txt`, exit 0.
  - **Expected, in the script's header before the run:** part 1, `uuu` 0 and `uuc` 0, with `uuc` alone holding the runtime's `/dev/null` on 2 when it opens `ok.vtx`; part 2, `ENFILE` injected at that open, 2 in both states, and in `uuu` the line "vertex: cannot read the source: Too many open files in system (os error 23)".
  - **Observed:** every status and the trace as expected. Part 1 is line for line the reviewer agent's stored output, apart from the process IDs and the padding before "=". The line on standard error differs from the one written beforehand: it names the file, "vertex: ok.vtx: cannot read the source: Too many open files in system (os error 23)". The header keeps the line as it was written.
  - The script and its output arrived in one commit, so that the expectation came first rests on the implementer agent's report.
  - It fills no table. It shows the two runs' open files and the status at an `ENFILE` refusal; what a full table does is argued from them.
  - Its header said, until the reviewer agent's K2 on `8190b3e`, that lines of `close` and `fcntl` returning 0 are left out. They are printed, since under `-f` each line starts with a process ID; they are kept on purpose, and the header now says so. The header is comment only, so the output is unchanged and was not rerun.
- **`docs/handoffs/evidence/VTX-034-enfile-rowe.sh`**, the reviewer agent's row E probe as its copy has it (the text of comment 7922356627 with the lines that print the trace), with `ok.vtx` written first, through `orchestration/capped`, on `vertex-head` (`badb106f…`, checked by `sha256sum` before the run). Its output is `VTX-034-enfile-rowe.txt`, exit 0.
  - **Expected, in the script's header before the run:** `table`, status 2, with the start's `/dev/null` refused, `fcntl(2, F_GETFL)` giving `EBADF`, `epoll_create1` refused and `exit_group(2)`, and no second open of `/dev/null`; `table+fcntl`, status 134, with `F_GETFL` refused with `EPERM`, the runtime's `/dev/null` refused, and SIGABRT.
  - **Observed:** exactly that. The output is line for line the reviewer agent's stored output, apart from process IDs and padding.
  - The script and its output arrive in one commit, so that the expectation came first rests on the implementer agent's report.
  - It models a full table by refusing every `openat` from the start's `/dev/null` on, and every `epoll_create1`; it fills no table. Its counts (the seventh `openat`, the fifth `fcntl`) come from a trace without injection, and the output shows the injections landing on the calls named.
  - **Run once more in VTX-034's second step, with row B's mode** (the guardian agent's argument on `c30e624`), on the same binary, its digest checked first; exit 0. `VTX-034-enfile-rowe.txt` is now that run's output.
    - The script gains a third mode, `table+poll`, which refuses every `poll` with `EINVAL`. It also traces `poll`, prints the lines of `poll` and `F_GETFD`, and cuts lines at 140 columns, so that an injected `poll`'s line keeps "(INJECTED)".
    - **Expected, in the script's header, committed before the run** (`4a0fb41`; the output followed in `e5f8960`): `table` and `table+fcntl` as before, with the lines of `poll` added; `table+poll`, status 134, the start's `poll` refused and no other call of the start's, the runtime's `poll` refused, `fcntl(F_GETFD)` succeeding on 0 and 1 and giving `EBADF` on 2, the runtime's open of `/dev/null`, the only one, refused, and SIGABRT.
    - **Observed:** exactly that. Without the lines of `poll`, and with process IDs and padding normalised, the first two modes' lines are the earlier stored output's (`diff`, no output).
- **The dependency files** of a build at `f6abea0`, as above.
- **`orchestration/checks.sh`** on this record's head; the handoff gives its output.

## Review
### The reviewer agent's report on `2bf657f`
A fresh Claude reviewer agent's report on pull request #112, comment 7918301731: changes requested. It reproduced every count of rows 1 to 12 with its own script. Each finding, with what this revision does:
- **F1**, blocking, confirmed. "keeps it from finishing its work in either run" can be read as "neither run", which would leave rows 1, 2, 4, 5 and 7 departures.
  - Both wordings now say "in one of the two runs, or in both", and so do "Amendments" and the script.
  - Rows 1 to 12 were read again against the new condition ("How V1 reads every row").
- **F2**, confirmed by the agent's trace, which this revision read. B2R's 2 at a limit of 3 with descriptor 2 closed comes from the source's `EMFILE` and the usage's `EINVAL`, not from W2.
  - The context and rows 3 and 6 now say so.
  - The usage's call, which the first revision called untraced, is named, with the line of code that makes it.
- **F3**, confirmed. ADR-0012 lines 942 and 1032 are now listed beside line 500.
- **F4**, confirmed. C12 now says "how many files it has open".
- **F5**, confirmed.
  - Row 12's label now gives the states that give 134, and those in `dev` that give 2.
  - The limitation statement says "in some starts at limits of 1 and 2 with two or three standard descriptors closed".
  - `VTX-034-rows.py` now ends with its "rows: FAIL" line, exit 1, when one of today's rows is missing, as a run with one row removed showed.

### The specification guardian agent's report on `2bf657f`
A Claude specification guardian agent's report on pull request #112, comment 7918302637: the merge as Proposed is routine, and the acceptance needs the owner's decision. What this revision does with each point:
- **#111 moves and rewrites lines of ADR-0014.** Confirmed: the record now says so, and gives both merge orders.
- **The row with descriptors 0 and 2 closed.** Confirmed that R105-5 and #98's comment counted it as a departure, and the record no longer says R105-5 left it unclassified. Its pair, measured at `4de717a`, gives 134 as well, so C13 does not set it apart. At `4de717a` the record stated both counts; the coordinator has since corrected #98 (below).
- **The unlisted stale sentences.** All are now listed, each with what V1 does to it: ADR-0012 lines 49, 312, 320, 326, 461, 946 and 1019, and ADR-0010 lines 252 and 1275.
- **Whether C12 outranks C2, the table's row 2 and W2.**
  - Answered: the general sentence, W2 and the table by a reading of the text.
  - C2 is not decided by the text. At `4de717a` it was put to the owner with two sentences to choose from.
- **The decision for the owner.** The owner chose wording A on 2026-12-21, and the record carries that answer ("The ruling"). Wording B and wording L are kept among the options not taken.

### The owner's answer on C2, and the coordinator's correction on #98, after `4de717a`
**C2 against C12.** The owner answered "C12 governs" on 2026-12-21, as the coordinator reports on pull request #112 (comment 7918713580).
- The record carries the answer in "The ruling", "The texts" and "Does C12 outrank …".
- Choice (a)'s sentence is now part of V1's text, worded for open files and not for memory, time, threads or processes.
- Choice (b) is kept among the options not taken.
- `VTX-034-apply-texts.py` now applies the sentence and checks it.

**#98's row with descriptors 0 and 2 closed.** The coordinator corrected comment 7914470078 on issue #98 (comment 7918712668): the row is in the second case but is not a departure from C13. The record now states that count, instead of leaving it open.

### The reports on `3c34905`, and the owner's answer on `ENFILE`
**The specification guardian agent** (comment 7920606167): the merge as Proposed is routine; the acceptance needed the owner on `ENFILE`. What this revision does with each point:
1. **`ENFILE`.** Put to the owner, who answered "Accept for ENFILE" (comment 7920721141). The record carries the answer in "The ruling", and `ENFILE` at the source and the output has left "What V1 does not decide".
2. **The sentence on `--help` goes wider than the question.** Answered by the owner's answer on `ENFILE`, whose option covers the system's table; the record says so, and the sentence's words stay, as the coordinator disposed.
3. **Rows 3 and 6.** The usage's `EINVAL` now reads "(C12, by V1's sentence on `--help`)".
4. **What the owner is told at acceptance.** Listed under "Follow-up", item 4.

**The reviewer agent** (comment 7920721845): approved with nonblocking suggestions.
- **G1**, the sentence on `--help` and `ENFILE`: as the guardian agent's point 2.
- **G2**, rows 3 and 6: as the guardian agent's point 3.
- **G3**, the order on line 413: the sentence on `--help` now follows the general sentence, and `VTX-034-apply-texts.py` fails if the general sentence does not follow C12's directly. Run on the order of `80027be`, the check ended with "apply: FAIL: the general sentence does not follow C12's directly (G3)", exit 1. That check tested only the line the script assembled itself, as the reviewer agent's H2 found on `e5a716b` (below).
- **G4**, `main` since #105 merged: "The rows" gives #105 as merged as `b828fbe`; `report.rs` is cited at line 106 on `main`; `start_limit.rs` and `xfsz/src/lib.rs` are cited on `main`; and `main` (`b828fbe`) is merged into the branch by a merge commit after this revision's.
- **"Not verified":** the order of the second case's expectations and its run rests on the implementer agent's report ("Validation").

### The reports on `e5a716b`, and the owner's answer on C13 at a full system table
**The specification guardian agent** (comment 7921022073): the merge as Proposed and the acceptance are routine. What this revision does with each point:
- **The item it proposed for "Follow-up" item 4**, that C13 still compares the two runs at a full system table, is superseded by the owner's answer on H1, which widened the clause; item 4 says so.
- **Its wording point:** "The rows" now says that "today's command" still means the command built at `63a9aa2`, which `main` no longer builds since #105 merged.

**The reviewer agent** (comment 7921212999): approved with nonblocking suggestions.
- **H1**, the pair at a full system table (`uuu` 0, `uuc` 2), traced and argued, not run. Put to the owner, who answered "Widen the clause" (comment 7921642668).
  - V1's two new sentences now cover running out of open files at the process's limit or at the system's table ("The texts"), and the answer is recorded in "The ruling".
  - "Why the texts are placed as they are", "How V1 reads every row", "What it costs", the limitation statement, "Amendments" and "Follow-up" item 4 say so.
  - Wording B keeps the clause it had.
- **H2**, the order check read nothing from the record. `VTX-034-apply-texts.py` now takes line 413 from this record's full quote of it, and the reviewer agent's copy ends it with exit 1 ("Validation"). The prose that describes the order is not read, and the record says so.

### The reports on `b72d6b9`
**The reviewer agent** (comment 7921971957): approved with nonblocking suggestions.
- **J1**, the evidence for the owner's answer on H1 lay only in a session's scratch space. The probe the comment gives, and the injection beside it, are now `docs/handoffs/evidence/VTX-034-enfile.sh`, run again through `orchestration/capped` on #105's command; its output is `VTX-034-enfile.txt` ("Validation"). "The ruling" and "Follow-up" cite that path.
- **J2**, the pull request's description, which the coordinator fixed.

**The specification guardian agent** (comment 7922020555): the merge as Proposed and the acceptance are routine. It corrects its own report on `e5a716b`: C13 still comparing at a full table needed the owner's decision, which the owner has given. What this revision does with each point:
- **The clause's second sentence** said "running out of open files" with nothing tying it to the first sentence's two ways. It now says "running out of open files in either of those ways" ("The texts"), and `VTX-034-apply-texts.py` checks it.
- **The second case** is decided by its cause, not by its error code ("Issue #98's departures, row by row").
- **The `ENFILE` form of #69's abort** conforms under the widened clause; requirement 4 says so outright, with the ways `main`'s command reaches it (as corrected at the next revision: the race that ADR-0012 line 495 lists, and row E at a full table).
- **What the owner is told at acceptance:** its four points, in "Follow-up" item 4. **Its two points before release** are in the list VTX-011 carries ("The limitation for a user of v0.1").

### The reviewer agent's report on `8190b3e`
A Claude reviewer agent (comment 7922356627): approved with nonblocking suggestions.
- **K1**, the claim that on `main`'s command only the race reaches the `ENFILE` form of #69's abort is false. The claim was the guardian agent's, made on `b72d6b9` without a run (comment 7922020555), and the record took it up at `1ca289e`. Row E reaches it at a full table with no race: a policy that refuses `fcntl` with something other than `EBADF` makes the start leave descriptor 2 to the runtime. Requirement 4, "Follow-up" item 4 and the list VTX-011 carries now name both ways. The reviewer agent's probe is stored as `docs/handoffs/evidence/VTX-034-enfile-rowe.sh`, with the expected statuses in its header, and was run again on #105's command (`VTX-034-enfile-rowe.txt`, "Validation"). That the `ENFILE` form conforms under C12 stands.
- **K2**, `VTX-034-enfile.sh`'s header said that lines of `close` and `fcntl` returning 0 are left out; they are printed, on purpose. The header now says so, and the filter is as the probe gave it.

### The reports on `c30e624` and `558f1e2`, and the acceptance
**The specification guardian agent** (comment 7922475490): the merge as Proposed and the acceptance are routine, provided the ways `main`'s command reaches the `ENFILE` form of #69's abort are worded by cause and the owner is told the four points. The coordinator carried three points to the acceptance. What VTX-034's second step does with each:
- **(a) The ways, worded by cause.** Requirement 4, "Follow-up" item 4 and the list VTX-011 carries now say that the form is reached wherever the start leaves descriptor 2 to the runtime and the runtime's open of `/dev/null` then finds the system's table full, and name the race, row E and row B among those ways, not shown to be all of them.
- **(b) Row B, run.** The guardian agent argued, without a run, that row B reaches the form too: `poll` made to fail, the start returning, and the runtime's fallback opening `/dev/null` at a full table. `VTX-034-enfile-rowe.sh` gained a mode that refuses `poll` with `EINVAL`, with its expected statuses written in the header and committed before the run. It gave 134 by SIGABRT, as expected ("Validation"), so the argument holds, and row B is the third way named.
- **(c) The sentence that named the guardian agent** in requirement 4 is gone from there. K1's entry above now says whose claim it was.
- **Its four points to tell the owner** are "Follow-up" item 4, point 3 worded by cause and point 4 naming `VTX-034-enfile-rowe.*` as the guardian agent's list does. Telling the owner is the coordinator's.

**The reviewer agent** approved `c30e624` with no findings (comment 7922517169), and `558f1e2`, the merge of `main` at `54e2c4c` into the branch, with no findings (comment 7926096212). It confirmed on `558f1e2` that the merged specification is `d5b4a69`'s byte for byte and that the record's text for "#111 first" holds.

**The acceptance.** The texts and the second pair of header texts are applied by `VTX-034-apply-texts.py` ("Applied at acceptance"); the status lines, "Decision evidence", "Everything the change touches" and "Follow-up" say what is now true. No ruling, and no text quoted for the specification, changed. ADR-0012 is not edited here ("Follow-up" item 5).

### The guardian agent's report on `1d29a65`
A Claude specification guardian agent's report on pull request #116, comment 7926971943: ADR NEEDED. What is needed is one reading recorded in this record, not a new record. The texts are the record's quoted lines byte for byte, and (a) to (c) are answered. What this revision does with its points:
- **C2's "0 or 2".** C2's last sentence gives `--help` and `-h` "0 or 2" with standard output closed, and V1's sentence names only "C2's status 2". In `dev`, `--help` and `-h` give 134 with descriptor 1 closed at limits 1 and 2, and the record said those rows meet C12 without saying what happens to "0 or 2". The coordinator took the guardian agent's smallest decision. "Does C12 outrank …" now records the reading: where `--help` or `-h` cannot write the usage for want of the files it may have open, V1's sentence governs in place of C2's "0 or 2" too, within "every unfinished command, --help included".
  - The rows it names, row 11's `ccc`, `pcc` and `ucc` at limit 2 and row 12's `ccc`, `ccp` and `ccu` at limit 1, were checked against E66's stored rows, and match its count.
  - The table's line on C2 and "Amendments" say the same. "Follow-up" item 4 has it as a fifth point the owner is told, with no decision needed.
  - The guardian agent's alternative, the narrow reading, would have made the verdict OWNER DECISION NEEDED. It was not taken.
  - No specification line changed.
- **ADR-0012 line 1058**, "No fixture assumes either answer to issue #102", reads like a rule. Once this acceptance merges, it is governed by this record. If VTX-011 starts before the pull request that owns ADR-0012 updates it, VTX-011's brief says so; that brief is the coordinator's. VTX-034's handoff records it beside the line.
- **What its verdict needs before the merge:** a guardian report and a reviewer agent's approval of the new head, `main` merged in after #112, `VTX-034-apply-texts.py` run again if `main`'s specification has moved, and the owner told.

### The guardian agent's report on `8fdc5ae`
A Claude specification guardian agent's report on pull request #116, comment 7930607710: ROUTINE. It found the reading of C2's "0 or 2" recorded as its report on `1d29a65` asked, the specification's changed lines equal to this record's quoted lines byte for byte, `main`'s specification unchanged since `558f1e2`, and no owner decision needed: the fifth point of "Follow-up" item 4 is told with the four, not asked. Its three slips were in VTX-034's handoff, and were corrected there; this record did not change for them.

## ADR-0012's lines after pull request #113 (a note of 2026-12-22)
Added when VTX-034 was set to done, with one sentence above, at the end of line 505, that points here. The note changes no sentence that stood above, no quoted text and nothing V1 decides, and it decides nothing: it says where the lines of ADR-0012 that this record cites now stand.
- **The revision of the numbers.** This record's line numbers for ADR-0012 are ADR-0012's at `f6abea0`, as "Everything the change touches" says. ADR-0012 is byte for byte the same at `8c2579c`, where V1 was accepted (blob `3132122`), so the numbers under "The rows" and "Requirements", which name no revision, are the same lines.
- **What moved them.** Pull request #113 (VTX-026, merged as `03fdc66`) changed ADR-0012 twice: a first correction after #105's merge, on its branch before `main` at `8c2579c` was merged into it (`93377e9`), and a second after that merge, which brought the sentences V1 made stale in line with V1, as "Follow-up" item 5 asks. #113 is the pull request that the last column of "Accepted decisions" calls VTX-026's. So "ADR-0012's lines have not moved" under "Everything the change touches" was true of #111 and of V1's acceptance, and is not true of ADR-0012 since #113. ADR-0010's lines have not moved: no commit on `main` since `f6abea0` changes it.
- **How the citations were counted.** Every number in this record that names a line of ADR-0012, once each time it is written: 67, on 26 lines of this record (26, 78, 81, 95 to 98, 348, 418, 440, 476, 557 to 565, 596, 615, 674, 685, 734 and 760), naming 35 lines of ADR-0012. Not counted: the lines of `tools/cli/xfsz/src/lib.rs` on lines 96 and 97, ADR-0010's on line 685, and the mentions of ADR-0012 that name no line. Each cited line was found in ADR-0012 on `main` at `358ce3c` by aligning its text at `f6abea0` with that text line by line; a rewritten line, by the closest line in the part that replaced it. The positions agree with those VTX-026's handoff gives ("The second correction, after ADR-0016's V1").

**Moved by #113, text unchanged:** 12 lines, cited 15 times. Each reads on `main` as it read at `f6abea0`.

| ADR-0012 at `f6abea0` | On `main` since #113 | Cited here at |
| --- | --- | --- |
| 63 | 64 | 565 |
| 326 | 327 | 562 and 685 |
| 461 | 462 | 560 and 685 |
| 482 | 483 | 97 |
| 485 | 486 | 96 |
| 498 | 504 | 96 |
| 499 | 505 | 97 |
| 946 | 952 | 562 and 685 |
| 951 | 957 | 98 |
| 1053 | 1062 | 565 |
| 1189 | 1198 | 565 |
| 1227 | 1236 | 565 |

**Rewritten by #113:** 23 lines, cited 52 times. What this record says of each describes the line as it read at `f6abea0`; the line now stands, rewritten, where the table gives. 22 were rewritten by the second correction, which brought ADR-0012 in line with V1, and 8 of those by the first as well. Line 495 was rewritten by the first correction only, after #105's merge, and not for V1. Whether a sentence of this record that cites a rewritten line is still true of it as it now reads is not examined here.

| ADR-0012 at `f6abea0` | On `main` since #113 | Rewritten by | Cited here at |
| --- | --- | --- | --- |
| 7 | 7 | both corrections | 565 |
| 49 | 49 | the second | 560 and 685 |
| 297 | 298 | the second | 440 and 557 |
| 312 | 313 | the second | 563, 615 and 685 |
| 319 | 320 | the second | 561 |
| 320 | 321 | the second | 561 (twice) and 685 |
| 361 | 362 | both corrections | 557 |
| 459 | 460 | both corrections | 26 and 557 |
| 495 | 496 | the first only | 95, 348, 596 and 734 |
| 500 | 506 | the second | 78, 81, 418, 564 and 674 |
| 514 | 520 | both corrections | 26, 81, 476, 557 and 559 |
| 942 | 948 | the second | 78, 418, 564 and 674 |
| 952 | 958 | the second | 559 |
| 1019 | 1025 | the second | 563, 615 and 685 |
| 1021 | 1027 | both corrections | 557 |
| 1025 | 1031 | the second | 558 |
| 1030 | 1036 | the second | 559 |
| 1031 | 1040 | the second | 26 and 557 |
| 1032 | 1041 | the second | 78, 418, 564 and 674 |
| 1039 | 1048 | both corrections | 559 |
| 1058 | 1067 | both corrections | 26, 557 and 760 |
| 1079 | 1088 | both corrections | 559 |
| 1117 | 1126 | the second | 557 |
