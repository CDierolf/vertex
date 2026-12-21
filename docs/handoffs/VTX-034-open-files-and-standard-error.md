# Engineering handoff — VTX-034, a limit on open files and standard error's state: decision record

Task ID: VTX-034
Primary: Claude (implementer agent)
Reviewer: none yet. No specification guardian and no reviewer agent has reported. Any review from a Claude agent is a same-vendor agent review, not an independent one.
Branch: `docs/VTX-034-adr-0016`
Base SHA: `f6abea0` (`main`, after pull requests #108 and #110).
Head SHA: the commit that adds this handoff. The commit before it on the branch, `6b9d0b6`, adds the record and its evidence.
Status: first step, for review. ADR-0016 is Proposed, with one answer, V1, in two wordings. Wording A is recommended: C12 names open files, and C13 gains a clause scoped to a limit on open files. Nothing is accepted, and the specification is not edited.

## Scope and acceptance criteria
The coordinator's brief for this step (`vertex-evidence/coordinator/brief-VTX-034-adr-0016.md`) asks for the record as Proposed, through `.claude/skills/vertex-rfc/SKILL.md`. Each item it asks for, and where the record has it:

| Item | Where in ADR-0016 |
| --- | --- |
| 1. The question, and the rows with their counts and sources | "Question"; "The rows", with the revision each row is from |
| 2. The three options, with their strongest case and their cost | "Options". N108-1 is carried under option 2 |
| 3. The ruling, in the coordinator's words | "The ruling" |
| 4. The exact text of C12 and C13 against today's, with both wordings weighed and tested on every row, `--help` among them, and the departure from the owner's words | "The texts"; "How each wording reads every row"; "How the text departs from the words the owner was shown" |
| 5. Everything the change touches, by file and line, and what a user sees change | "Everything the change touches" |
| 6. What the ruling does not decide | "What V1 does not decide" |
| 6a. Issue #98, row by row under each wording, the second case among them | "Issue #98's departures, row by row under each wording" |
| 7. This handoff | this file |

Paths changed: the record, this handoff, and `docs/handoffs/evidence/VTX-034-*`.

## Specification and ADR references
- **Specification**, section 6.3 at `f6abea0`:
  - C13, line 399;
  - W2, lines 401 to 407;
  - C12 and the general sentence, line 413;
  - C2, line 289;
  - the header, lines 4 and 5.
- **ADR-0010**:
  - C12, lines 740 to 782, with "How wide the text is" at 768 to 770;
  - C13, lines 784 to 808;
  - Amendments, lines 1019 and 1020;
  - review, line 1103.
- **ADR-0012**: W1, W2, W4's "What B2R's start adds" and "What is not fixed", the limitation statement, Follow-up. The record lists every line it touches.
- **ADR-0014** (Proposed), for the form, and its lines 272, 300, 314 and 358.
- **ADR-0011**, line 154.
- **Issues and comments**:
  - issue #102, with comments 7808143789, 7808288739 and 7809085085;
  - issue #98, with comments 7913955796 and 7914470078;
  - #105 comments 7913955102 and 7914469361;
  - #110 comment 7857197181.

## Implementation and files changed
- `docs/decisions/0016-open-files-and-standard-error.md`: the record.
- `docs/handoffs/evidence/VTX-034-rows.py`: recounts issue #102's rows and #98's rows at a limit from E66's and E70's stored rows. It runs no program.
- `docs/handoffs/evidence/VTX-034-rows.txt`: its output.
- `docs/handoffs/evidence/VTX-034-apply-texts.py`: applies both wordings, in memory, to the specification at `f6abea0` and at #111's head `d5b4a69`, and checks them against the record's quoted lines.
- `docs/handoffs/evidence/VTX-034-apply-texts.txt`: its output.
- This handoff.

No code, test, specification, board or other record is changed.

## Decisions (accepted vs proposed)
**Accepted:** none.

**Proposed: V1.** Five choices in it are mine, and a reviewer should question each:
1. **Wording A over wording B.** A follows the owner's words for C12. B makes the status at a limit 2, which strengthens the ruling.
2. **The C13 clause is scoped to a limit on open files.** It does not rewrite C13 to be "about a failed write only", which is a departure from the words the owner was shown. Read literally, those words would also take out of C13:
   - #98's 38 E69 rows and its second case;
   - the defect of issue #69 with standard error alone closed;
   - W2's two references to C13;
   - ADR-0014's `O_ASYNC` case.
3. **Wording B's clause keeps a signal from replacing a status.** Without it, B would leave #98's 90 rows at a limit to ADR-0011's open question, instead of keeping them as departures, as the brief expects of B.
4. **The tag V1.** No record or specification line uses it.
5. **C13's line is left byte for byte as it is**, and the clause follows it as two new lines.

## Exact test commands and observed results
Every run went through `orchestration/capped` of the worktree.

**Inputs.** `S` is a scratch directory with E66's rows extracted from `vertex-evidence/VTX-026/try-092/mx-out.tar.gz` (`S/e66/mx`) and E70's from `try-093/rows-e69-e70.tar.gz` (`S/e6970/e70-l.txt`), read only.

**The recount.** `capped /usr/bin/python3 -I docs/handoffs/evidence/VTX-034-rows.py S/e66/mx S/e6970/e70-l.txt`: exit 0, "rows: all as expected" (`VTX-034-rows.txt`, 141 lines).
- **Read:** 246,240 E66 rows and 13,056 E70 rows.
- **Every expected count matched:**
  - #102's E66 rows: 95 a binary, row for row the same in both binaries; 39; 120 and 15 a build;
  - its E70 rows: 20 a binary, row for row; 14; 12 and 6;
  - #98's 90 rows at a limit (12 and 78), and the 66 rows of #102 under #98's filters (12 and 54);
  - row B's debug 134s at limits 1 and 2 (680).
- **The first run ended with status 1**, on "row B … found {}": E66 writes an end by a signal as "134(sig6)". The script now reads the number before "(". Every #102 count had already matched.

**The texts applied.** `capped /usr/bin/python3 -I docs/handoffs/evidence/VTX-034-apply-texts.py docs/decisions/0016-open-files-and-standard-error.md docs/specification/language-v0.1.md <#111's specification>`: exit 0, "apply: all as expected" (`VTX-034-apply-texts.txt`).
- **#111's specification** is `git show d5b4a69:docs/specification/language-v0.1.md`, fetched read-only through `gh api`. Its blob is `f94400eb…`, the same as `git hash-object` of the copy.
- **Each of the four cases** (two wordings, on two copies of the specification) marks eight lines. C13's line, section 6.2 and the table rows are unchanged.

**What a user sees change.** `capped cargo build --locked --workspace --all-targets` at `f6abea0`, exit 0, in this worktree's `target/` (since removed).
- Of the 29 dependency files, one names `docs/specification/language-v0.1.md`: the test build of `vertex-compiler`.
- `target/debug/vertex.d`, `libvertex_cli.d`, `libvertex_compiler.d` and `libvertex_xfsz.d` do not name it.
- `compiler/diagnostics/tests.rs` (lines 34 and 154) reads only section 6.2 and its table of escapes.

**PR #111 against `main`.** The diff of section 6.3 to the end of the file between `main` and `d5b4a69` is empty. `gh api` showed #111 open at `d5b4a69` and `main` at `f6abea0` when this was written.

**`orchestration/checks.sh`.** It is run once, on the head that adds this handoff, as `PATH=/usr/bin:$PATH orchestration/checks.sh`. The log is kept at `/tmp/claude-1000/s/865087455363/scratchpad/checks-034/`. Its result is in the report to the coordinator, since this file is part of the head it checks.

## Skipped tests and why
**No row was measured again.** The brief asks for stored evidence, and every row the record needs is stored.

**Two things the record states without a measurement:**
- **E70 on #105's command** was not run. For that command, the record argues the E70 rows from the binaries: the release binary is byte for byte B2R's, and the debug binary differs in 22 bytes of build ID and line numbers.
- **The second case of #98** with descriptor 0 alone closed was not run. The record leaves the row with 0 and 2 closed unclassified.

## Correctness/security review notes
**Tests first.** These expectations were written before the code that produces them:
- `VTX-034-rows.py`: `EXPECT`, `EXPECT_E66_BASE_EQ_B2R`, `EXPECT_E70`, `EXPECT_98_AT_LIMIT`, `EXPECT_102_UNDER_98` and `EXPECT_ROW_B`. They were typed from `VTX-026-matrix-summary.md`, issue #102 and ADR-0012 before the script's first run.
- `VTX-034-apply-texts.py`: its checks, before its first run.

These were not written beforehand:
- Row 11's counts (135 a binary), row B's release counts, and the `--help` counts. The script prints them as "counted, not asserted".
- The number of lines marked by the texts. The record first said seven, and the run gave eight: the two header lines are each a line removed and a line added.

**Where an expectation in the script is an equality**, it fails when it does not hold: any other count, a missing pair, or the two binaries' row sets differing. Each such failure ends the script with status 1 and a line "rows: FAIL: …". That this happens on a wrong count was seen once, on the first run. The other failure paths were not exercised.

**The scripts run nothing and write nothing** but their output. They read the stored rows with `-I`.

## Known limitations and outstanding questions
**Found here, for the coordinator:**
- **Row 11**: 135 rows a binary, the same in today's command and B2R. With no filter, in `dev`, at limits 1 and 2, with descriptor 0 or 1 closed as well, they give 134 with standard error closed and 2 with it usable.
  - By ADR-0012's reasoning at line 514 they depart from C13 under today's text.
  - ADR-0012 lists them only as row B (issues #69 and #79 not fixed), and they are not in issue #102's list.
  - Wording A makes them conform.

**What the specification does not decide, and the record leaves open:**
- issue #94;
- row 12 in `absent`, where the end has two causes;
- whether row 12 in `dev` still counts under #69 for W3, under wording A;
- `ENFILE`;
- ADR-0011's question;
- which call meets the limit while the usage is written.

**Not mine to decide:**
- the ruling;
- the wording;
- whether #98's 90 rows should become conforming;
- the acceptance.

## Review findings and resolution
None yet.

## Next ready tasks and blockers
**For the coordinator:**
- Tell the owner the difference from the words shown, and what wording A does to #98's 90 rows and to rows 11 and 12 (record, "Follow-up" 2).
- Then a guardian's report and a reviewer agent's verdict on this head.
- The acceptance is a later pull request of its own. It merges one at a time with VTX-028's #111 and with any VTX-026 step that changes the specification. If #111 merges first, the acceptance uses the header texts the record gives for it.

**After the acceptance:** ADR-0012's sentences listed in the record (VTX-026's pull request), #98's count, and closing #102.

## Owner approval if applicable
**The ruling** is the owner's of 2026-12-17, as the coordinator reports it (issue #102, comment 7808288739). **The record's form** follows the owner's answer on F4 (pull request #110, comment 7857197181).

The owner has not seen the record's text, its departure from the words shown, or what wording A does to #98. The coordinator tells the owner before the acceptance.
