# Engineering handoff — VTX-034, a limit on open files and standard error's state: decision record

Task ID: VTX-034
Primary: Claude (implementer agent)
Reviewer: at `2bf657f`, on pull request #112, a fresh Claude reviewer agent requested changes, F1 to F5, and a Claude specification guardian agent found the merge as Proposed routine and the acceptance in need of the owner's decision. At `3c34905`, a Claude specification guardian agent found the merge as Proposed routine and put `ENFILE` to the owner (comment 7920606167), and a Claude reviewer agent approved with nonblocking suggestions, G1 to G4 (comment 7920721845). At `e5a716b`, a Claude specification guardian agent found the merge as Proposed and the acceptance routine (comment 7921022073), and a Claude reviewer agent approved with nonblocking suggestions, H1 and H2 (comment 7921212999). At `b72d6b9`, a Claude reviewer agent approved with nonblocking suggestions, J1 and J2 (comment 7921971957), and a Claude specification guardian agent found the merge as Proposed and the acceptance routine (comment 7922020555). At `8190b3e`, a Claude reviewer agent approved with nonblocking suggestions, K1 and K2 (comment 7922356627). Those are same-vendor agent reviews, not independent ones. No reviewer or guardian has reported on a later head.
Branch: `docs/VTX-034-adr-0016`
Base SHA: `f6abea0` (`main`, after pull requests #108 and #110); `main` at `b828fbe` (after #105) is merged into the branch at `59ed7eb`.
Head SHA: the commit that answers the reviewer agent's K1 and K2 on `8190b3e` and stores the row E probe. Before it on the branch are `1ca289e` (the answer to the reports on `b72d6b9`, with the `ENFILE` probe), `8190b3e` (the coordinator's board commit), `7f32da8` (the answer to the reports on `e5a716b` and the owner's answer that widens C13's clause), `b72d6b9` (the coordinator's board commit), and before them `6b9d0b6` (the record and its evidence), `eaf0094` (this handoff), `2bf657f` (the coordinator's board commit), `4de717a` (the answer to the reports on `2bf657f`), `80027be` (the owner's answer on C2 and the correction on #98), `3c34905` (the coordinator's board commit), `cc587b2` (the answer to the reports on `3c34905` and the owner's answer on `ENFILE`), `59ed7eb` (the merge of `main`) and `e5a716b` (the coordinator's board commit).
Status: first step, for review. ADR-0016 is Proposed, with one answer, V1, in the wording the owner chose on 2026-12-21 (wording A): C12 names how many files the compiler has open; `--help` and `-h` that cannot write the usage for want of them are under C12, by the owner's answer on C2 of the same day; a full system-wide file table (`ENFILE`) is under C12 too, by the owner's answer on it; and C13 gains a clause for running out of open files, at the process's limit or at the system's table, by the owner's answer on H1. Nothing is accepted, and the specification is not edited.

## Scope and acceptance criteria
The coordinator's brief for this step (`vertex-evidence/coordinator/brief-VTX-034-adr-0016.md`) asks for the record as Proposed, through `.claude/skills/vertex-rfc/SKILL.md`. The coordinator's message of 2026-12-21 adds the findings on `2bf657f` and the owner's answer. Each item, and where the record has it:

| Item | Where in ADR-0016 |
| --- | --- |
| 1. The question, and the rows with their counts and sources | "Question"; "The rows", with the revision each row is from |
| 2. The three options, with their strongest case and their cost | "Options". Wordings B and L are among the options not taken. N108-1 is carried under option 2 |
| 3. The ruling, in the coordinator's words, and the owner's answer of 2026-12-21 as the coordinator reports it | "The ruling" |
| 4. The exact text of C12 and C13 against today's, tested on every row, `--help` among them, and the departure from the owner's words | "The texts"; "How V1 reads every row"; "How the text departs from the words the owner was shown" |
| 5. Everything the change touches, by file and line, and what a user sees change | "Everything the change touches" |
| 6. What the ruling does not decide | "What V1 does not decide" |
| 6a. Issue #98, row by row, the second case among them | "Issue #98's departures, row by row" |
| The precedence of C12 over C2, the table's row 2 and W2 | "Does C12 outrank the other sentences that give status 2?" |
| The reports on `2bf657f`, `3c34905`, `e5a716b` and `b72d6b9` | "Review" |
| The `ENFILE` probe, stored and run again (J1) | "Validation"; `docs/handoffs/evidence/VTX-034-enfile.sh` and `.txt` |
| The `ENFILE` form of #69's abort, and the two ways `main`'s command reaches it (K1) | "Requirements", item 4; `docs/handoffs/evidence/VTX-034-enfile-rowe.sh` and `.txt` |
| What VTX-011 carries before release | "The limitation for a user of v0.1" |
| The owner's answers on `ENFILE` and on C13 at a full system table | "The ruling"; "The texts"; "Why the texts are placed as they are"; "How V1 reads every row" |
| What "today's command" means since #105 merged | "The rows" |
| What the owner is told at acceptance, with no decision needed | "Follow-up", item 4 |
| 7. This handoff | this file |

Paths changed: the record, this handoff, and `docs/handoffs/evidence/VTX-034-*`.

## Specification and ADR references
- **Specification**, section 6.3 at `f6abea0`:
  - C13, line 399;
  - W2, lines 401 to 407;
  - C12 and the general sentence, line 413;
  - the table, line 396;
  - C2, line 289;
  - the header, lines 4 and 5.
- **ADR-0010**:
  - C12, lines 740 to 782;
  - C13, lines 784 to 808;
  - Amendments, lines 1019 and 1020;
  - lines 252, 1103 and 1275.
- **ADR-0012**: W1, W2, W4, the limitation statement, Follow-up. The record lists every line it touches.
- **ADR-0014** (Proposed), on `main` and at #111's head `d5b4a69`.
- **ADR-0011**, line 154.
- **Issues and comments**:
  - issue #102, with comments 7808143789, 7808288739 and 7809085085;
  - issue #98, with comments 7913955796 and 7914470078;
  - #105 comments 7913955102 and 7914469361;
  - #110 comment 7857197181;
  - #112 comments 7918301731 (the reviewer agent), 7918302637 (the guardian agent) and 7918321847 (the owner's answer, the coordinator's report);
  - #112 comments 7918713580 and 7920721141 (the owner's answers on C2 and on `ENFILE`, the coordinator's reports), 7920606167 (the guardian agent on `3c34905`) and 7920721845 (the reviewer agent on `3c34905`);
  - #112 comments 7921022073 (the guardian agent on `e5a716b`), 7921212999 (the reviewer agent on `e5a716b`) and 7921642668 (the owner's answer on C13 at a full system table, the coordinator's report);
  - #112 comments 7921971957 (the reviewer agent on `b72d6b9`, with the `ENFILE` probe's text) and 7922020555 (the guardian agent on `b72d6b9`);
  - #112 comment 7922356627 (the reviewer agent on `8190b3e`, with the row E probe's text).
- **ADR-0012**, lines 495 and 951 (`ENFILE` argued, not run), and 485 and 498 (row E).

## Implementation and files changed
- `docs/decisions/0016-open-files-and-standard-error.md`: the record.
- `docs/handoffs/evidence/VTX-034-rows.py` and `VTX-034-rows.txt`: the recount of the stored rows. This revision makes a missing row of today's command end with "rows: FAIL", not a `KeyError`. The output is unchanged.
- `docs/handoffs/evidence/VTX-034-apply-texts.py` and `VTX-034-apply-texts.txt`: V1's texts and wording B's, applied in memory to the specification at `f6abea0` and at `d5b4a69`. This revision's texts are F1's "in one of the two runs, or in both" and F4's "how many files it has open". The sentence on `--help` follows the general sentence (G3). This revision applies V1's widened clause, keeps wording B's clause as it stood, and takes V1's line 413 from the record's full quote of it, failing unless it is C12's sentence, the general sentence and the sentence on `--help`, in that order (H2).
  The latest revision's second sentence says "running out of open files in either of those ways" (the guardian agent on `b72d6b9`).
- `docs/handoffs/evidence/VTX-034-second-case.sh` and `VTX-034-second-case.txt`, new: #98's second case in four states, for the pair of the row with descriptors 0 and 2 closed.
- `docs/handoffs/evidence/VTX-034-enfile.sh` and `VTX-034-enfile.txt`, new: the reviewer agent's `ENFILE` probe as its comment 7921971957 gives it, with `ok.vtx` written first, the injection beside it, and the expected statuses in the header; run on #105's command (J1). Its header now says that lines of `close` and `fcntl` returning 0 are printed, on purpose (K2).
- `docs/handoffs/evidence/VTX-034-enfile-rowe.sh` and `VTX-034-enfile-rowe.txt`, new: the reviewer agent's row E probe, a full table modelled by injection with and without a refused `fcntl`, with the expected statuses in the header; run on #105's command (K1).
- This handoff.

No code, test, specification, board or other record is changed by this task's commits; the board's entry is the coordinator's commits', and the merge of `main` brings #105's files as they are on `main`.

## Decisions (accepted vs proposed)
**Accepted:** none.

**The owner's:**
- the ruling of 2026-12-17;
- wording A, chosen on 2026-12-21. That answer also accepts that 90 of #98's departures and "the abort at limits 1-2" become conforming, and that this bears on W3.
- "C12 governs", answered on 2026-12-21 (pull request #112, comment 7918713580). At a limit on open files, `--help` and `-h` that cannot write the usage are under C12, in place of C2's status 2. Its option's "every unfinished command" also names the loosening at the source and the output.
- "Accept for ENFILE", answered on 2026-12-21 (pull request #112, comment 7920721141). A full system-wide file table is under C12 at the source and the output, and C12's text stays as written. Its option's "running out of open files, whether the process's own limit or the system's table, is under C12" also covers `--help` at a full table, as the coordinator disposed of G1, so the sentence on `--help` keeps its words.
- "Widen the clause", answered on 2026-12-21 (pull request #112, comment 7921642668). V1's C13 clause covers running out of open files either way, the process's limit or the system's table, and the pair the reviewer agent traced at a full table conforms. That pair is argued from the reviewer agent's traces and injection, not measured.

All five are reported by the coordinator, not written by the owner.

**The coordinator's:** the correction on issue #98 (comment 7918712668). The row of the second case with descriptors 0 and 2 closed is not a departure from C13; the record states that count.

**Proposed, mine, for a reviewer to question:**
1. **C13's clause is scoped to running out of open files**, and C13's own line is kept. The owner chose this wording over "Your words, literally", and widened it to the system's table. Its words are mine: "Where the compiler runs out of open files, at its limit on them (…) or because the system's table of open files is full (`ENFILE`)", and "leaves room for another number of open files", in place of "leaves another number of descriptors free", so that the reason holds for both.
2. **The precedence of C12 over the other sentences that give 2:**
   - the general sentence yields to C12, by its "Any other";
   - W2's 2 stands, by its "in place of any other", and is within C12's bound;
   - the table's row 2 is read as ADR-0010 read row 3.
   These are readings of the text. C2 against C12 is not decided by the text; the owner decided it, and its sentence is now in V1's text.
3. **Where the sentence on `--help` lives.** It goes on line 413, after the general sentence, and not in C2's line of section 6.1:
   - section 6.3 already says which status gives way to which (W2);
   - the acceptance then changes nothing outside the header and section 6.3;
   - after the general sentence, and not between it and C12's, the general sentence's "Any other" plainly refers back to C12 (G3).
   It names open files, and not memory, time, threads or processes. Choice (a) at `4de717a` said "for want of them", which would also have reached those.
4. **The owner's answers are read no wider than their words.** They are not taken as covering:
   - row 12 in `absent`;
   - C2 against C12 when memory, time, threads or processes run out, although the option says "one rule for all limits";
   - anything outside running out of open files: C13 still compares where `/dev/null` cannot be opened for another reason (#69), and in #98's rows 9 and 10.
   Today's command's aborts at limits 3 to 5 in `dev`, which the guardian agent finds within "every unfinished command", are listed for the owner to be told at acceptance.

## Exact test commands and observed results
Every run went through `orchestration/capped` of the worktree.

**Inputs.** `S` is a scratch directory with E66's rows extracted from `vertex-evidence/VTX-026/try-092/mx-out.tar.gz` (`S/e66/mx`) and E70's from `try-093/rows-e69-e70.tar.gz` (`S/e6970/e70-l.txt`), read only.

**The recount.** `capped /usr/bin/python3 -I docs/handoffs/evidence/VTX-034-rows.py S/e66/mx S/e6970/e70-l.txt`: exit 0, "rows: all as expected". The output is byte for byte the stored `VTX-034-rows.txt`.
- **Read:** 246,240 E66 rows and 13,056 E70 rows.
- **Every expected count matched:**
  - #102's E66 rows: 95 a binary, row for row the same in both binaries; 39; 120 and 15 a build;
  - its E70 rows: 20 a binary, row for row; 14; 12 and 6;
  - #98's 90 rows at a limit (12 and 78), and the 66 rows of #102 under #98's filters (12 and 54);
  - row B's debug 134s at limits 1 and 2 (680).
- **History of the runs:**
  - The first run, before the first commit, ended with status 1 on "row B … found {}": E66 writes an end by a signal as "134(sig6)".
  - At `4de717a`, the same command was run with one row of today's command removed from E70's file, `base | uup | err:3 | 4 | --help`. It ended with "rows: FAIL: no row of today's command for ('debug', 'b2r', 'err:3', '4', 'uup', '--help')", exit 1. Before this revision it ended with a `KeyError` (F5).
- **The states of row 12 that give 2 in `dev`** were read with `awk` from `S/e66/mx/out/dev-b2r.txt`, B2R's debug rows at limits 1 and 2:
  - limit 1: `cpp`, `cpu`, `cup`, `cuu` give 2, and `ccc`, `ccp`, `ccu`, `cpc`, `cuc` give 134;
  - limit 2: ten states give 2, and `ccc`, `cpc`, `cuc`, `pcc`, `ucc` give 134;
  - every other state gives 127.

**The texts applied.** `capped /usr/bin/python3 -I docs/handoffs/evidence/VTX-034-apply-texts.py docs/decisions/0016-open-files-and-standard-error.md docs/specification/language-v0.1.md <#111's specification>`: exit 0, "apply: all as expected" (`VTX-034-apply-texts.txt`).
- **#111's specification** is `d5b4a69:docs/specification/language-v0.1.md`, fetched read-only through `gh api`, blob `f94400eb…`.
- **Each of the four cases** (two wordings, on two copies of the specification) marks eight lines. C13's line, section 6.2 and the table rows are unchanged.
- `grep` finds no "either run" left in the record's texts or the script.
- **G3, test first, at `cc587b2`.** The check that the general sentence follows C12's directly was added while the script still put the sentence on `--help` between them, and the run ended with "apply: FAIL: the general sentence does not follow C12's directly (G3)", exit 1. That check tested only the line the script assembled (H2).
- **H2, test first.** Before the change, the script on the reviewer agent's copy `/tmp/claude-1000/s/865087455363/scratchpad/review-112/probe/g3b/adr-order-between.md` gave "apply: all as expected", exit 0, which reproduces H2. The script was then changed to take line 413 from the record's full quote, and to apply V1's widened clause, before the record was; on the record as it then stood it ended with "apply: FAIL: the record gives line 413 in full 0 times", exit 1. On the revised record, exit 0. On copies kept in `/tmp/claude-1000/s/865087455363/scratchpad/ctx-034/h2/`:
  - the reviewer agent's copy: "apply: FAIL: the record gives line 413 in full 0 times", exit 1;
  - `order-between.md`, the revised record with the reviewer's two prose edits and its full line 413 reordered to put the sentence on `--help` second: "apply: FAIL: line 413 as the record gives it does not put the general sentence directly after C12's, and the sentence on --help after both (G3)", exit 1;
  - `clause-changed.md`, one character of V1's widened first sentence changed: "apply: FAIL: the record quotes this text 0 times", exit 1;
  - `prose-only.md`, the reviewer's two prose edits alone, the quoted line untouched: "apply: all as expected", exit 0. The script does not read prose, and the record says so.
- **The stored output** changed at `7f32da8` only in V1's first new line, two lines in all (`VTX-034-apply-texts.txt`); it shows the first 72 characters of each marked line.
- **"In either of those ways", test first.** The script's expected second sentence was changed before the record's; on the record as it then stood it ended with "apply: FAIL: the record quotes this text 0 times: Where the compiler is run twice the same way, except that standard err…", exit 1. With the record changed, exit 0, and the output is byte for byte the stored one, whose 72 characters do not reach the changed words.
- The specification at `b828fbe` is the one at `f6abea0`: #105 changed no line of it.

**The `ENFILE` probe (J1).** `capped sh docs/handoffs/evidence/VTX-034-enfile.sh <empty scratch directory> $E/vertex-head`, where `$E` is `vertex-evidence/VTX-026/try-094/bin`. Before the run, `sha256sum` gave `badb106f458c09e3…`, matching `try-094/RESULTS.md`. Exit 0 (`VTX-034-enfile.txt`), with strace 6.19 on Linux 7.0.0-48.
- **Expectation, written in the script's header before the run:** part 1, `uuu` 0 and `uuc` 0; `uuu` opens no `/dev/null`; `uuc` opens it on 2 twice, the second still open at `openat("ok.vtx")`. Part 2, `ENFILE` injected at that open: 2 in both states, and in `uuu` the line "vertex: cannot read the source: Too many open files in system (os error 23)".
- **Observed:** every status and the trace as expected. The standard-error line differs: "vertex: ok.vtx: cannot read the source: Too many open files in system (os error 23)", with the file's name. The header keeps the line as written.
- **Against the reviewer agent's stored output** (`opens.txt`, read from its scratch directory): part 1 is line for line the same once the process IDs and the padding before "=" are removed (`diff`, no output).
- **What it does not show:** a full table. It shows which open files each run holds when it opens the source, and the status at an `ENFILE` refusal there; the pair at a full table is argued from that.
- The script and its output arrive in one commit, so that the expectation came first rests on this agent's report.
- `strace` writes "Requested path "ok.vtx" resolved into …" before each run of part 2; it is in the stored output, with the scratch directory's path.
- **K2.** The header's lines 15 and 16 said that lines of `close` and `fcntl` returning 0 are left out; they are printed, since under `-f` each line starts with a process ID. The header now says so and that they are kept on purpose; the filter is unchanged. The change is to comments only, so the script was not rerun.

**The row E probe (K1).** `capped sh docs/handoffs/evidence/VTX-034-enfile-rowe.sh <empty scratch directory> $E/vertex-head`. Before the run, `sha256sum` gave `badb106f458c09e3…`. Exit 0 (`VTX-034-enfile-rowe.txt`).
- **Expectation, written in the script's header before the run:** `table`, status 2: the start's `/dev/null` refused, `fcntl(2, F_GETFL)` `EBADF`, `epoll_create1` refused, `exit_group(2)`, no second open of `/dev/null`. `table+fcntl`, status 134: `F_GETFL` refused with `EPERM`, the runtime's `/dev/null` refused, SIGABRT.
- **Observed:** exactly that, call for call. Against the reviewer agent's stored `rowe.txt`, the output is the same once process IDs and padding are normalised (`diff`, no output). The loop is the reviewer agent's copy, with one line added that writes `ok.vtx`.
- "Aborted" in the output is the line the shell running the script prints when `strace` ends by SIGABRT.
- The script and its output arrive in one commit, so that the expectation came first rests on this agent's report.

**#98's second case.** `capped sh docs/handoffs/evidence/VTX-034-second-case.sh <scratch> $E/vertex-base $E/vertex-head`, where `$E` is `vertex-evidence/VTX-026/try-094/bin`. Before the run, `sha256sum` gave `52b4471a…` and `badb106f…`, matching `try-094/RESULTS.md`. Exit 0 (`VTX-034-second-case.txt`), with strace 6.19 on Linux 7.0.0-48.
- **Expectation, written in the script's header before the run:**
  - today's command 0 in every state;
  - #105's command: `uuu` 0, `uuc` 134, `cuc` 134, `cuu` 134.
  - The script and its output arrived in one commit, `4de717a`, so that the expectation came first rests on this agent's report; the history does not show it (the reviewer agent's "Not verified" on `3c34905`).
- **Observed:** exactly that, for `--help` and `check ok.vtx` alike.
- **Every 134 is SIGABRT** after the second `openat` of `/dev/null`, which the injection refused. In `cuu` and `cuc`, the start's first open of `/dev/null` lands on 0 and is closed again.

**F2's trace.** Read, not rerun: `/tmp/claude-1000/s/865087455363/scratchpad/review-112/probe/run/trace-f-n3-uuc-check.txt` and `trace-f-n3-uuc---help.txt`, the reviewer agent's traces of B2R's debug build at limit 3 with descriptor 2 closed. They show:
- the start's `openat("/dev/null") = 2`, refused by nothing;
- for `check ok.vtx`, `openat("ok.vtx") = -1 EMFILE`, then exit 2;
- for `--help`, `fcntl(1, F_DUPFD_CLOEXEC, 3) = -1 EINVAL`, then exit 2.

`tools/cli/src/report.rs` makes that duplicate (`try_clone_to_owned`), at line 106 on `main` at `b828fbe` and line 105 at `f6abea0`.

**ADR-0014 at #111.** `gh api` read ADR-0014 at `d5b4a69`. Its lines naming VTX-034, and its rewritten line 343, are at 9, 210, 294, 328, 343, 452 and 460. On `main` they are at 9, 193, 272, 300, 314, 358 and 365.

**PR #111 against `main`.** The diff of section 6.3 to the end of the file between `main` and `d5b4a69` is empty. Both stood so when this revision was written.

**What a user sees change.** From the first revision: `capped cargo build --locked --workspace --all-targets` at `f6abea0`. Of its 29 dependency files, only `vertex-compiler`'s test build names the specification, and it reads section 6.2 only.

**`orchestration/checks.sh`** is run once, on this revision's head, as `PATH=/usr/bin:$PATH orchestration/checks.sh`. The log is kept at `/tmp/claude-1000/s/865087455363/scratchpad/checks-034/`. Its result is in the report to the coordinator, since this file is part of the head it checks.

## Skipped tests and why
- **E70 on #105's command** was not run. The record argues those rows from the binaries: the release binary is byte for byte B2R's, and the debug binary differs in 22 bytes of build ID and line numbers.
- **F2's trace** was not rerun. The reviewer agent's stored traces were read.
- **The second case under a limit on open files** was not run. Nothing in the question needs it, and the record says it was not measured.

## Correctness/security review notes
**Written before the code that produces them:**
- the expected counts of `VTX-034-rows.py` (`EXPECT` to `EXPECT_ROW_B`), from the summary, issue #102 and ADR-0012;
- the checks of `VTX-034-apply-texts.py`, G3's among them, shown failing on the old order before the order was changed; and this revision's widened texts and its reading of line 413 from the record, shown failing on the record before the record was revised;
- the expected statuses in `VTX-034-second-case.sh`'s header. This rests on this agent's report: the script and its output arrived in one commit;
- the expected statuses and trace in `VTX-034-enfile.sh`'s header, on the same terms. One expected line, the message on standard error, was wrong in its wording, and is kept as written;
- the expected statuses and calls in `VTX-034-enfile-rowe.sh`'s header, on the same terms; all held.

**Not written beforehand:**
- row 11's counts, row B's release counts and the `--help` counts, which the script prints as "counted, not asserted";
- the number of lines marked by the texts, which the first revision first said was seven and the run showed is eight.

**The fail paths.** A missing pair, a missing row of today's command, a wrong count, or the two binaries' row sets differing each end the recount with "rows: FAIL", exit 1.
- The missing row of today's command was shown at `4de717a`.
- A wrong count was shown on the first run.
- The reviewer agent injected five faults into the scripts, and each ended with exit 1 (comment 7918301731).

**What the scripts touch.** `VTX-034-rows.py` and `VTX-034-apply-texts.py` run nothing and write nothing but their output. `VTX-034-second-case.sh`, `VTX-034-enfile.sh` and `VTX-034-enfile-rowe.sh` run the named binaries under `strace` in a scratch directory they are given, and write `ok.vtx` there.

## Known limitations and outstanding questions
**For the coordinator, before acceptance:** nothing the record leaves open blocks it. The owner answered C2 against C12, the loosening at the source and the output, `ENFILE`, and C13 at a full system table (H1, "Widen the clause"), on 2026-12-21. The coordinator corrected #98's count the same day. At acceptance the owner is told, with no decision needed, the guardian agent's four points on `b72d6b9` (the record's "Follow-up", item 4): today's aborts at limits 3 to 5 in `dev` meeting C12; W2's 2 surviving; the `ENFILE` form of #69's abort now conforming, which bears on W3; and the widening resting on traces and an injection, now stored as `VTX-034-enfile.sh`. The guardian agent's earlier proposed item on C13 at a full table is superseded by the answer on H1.

**Before release, the owner's, carried by VTX-011:** whether row 12 in `absent`, and the `ENFILE` form of #69's abort on `main`'s command, still count under W3 (the record's "The limitation for a user of v0.1"). `main`'s command reaches that form in two ways: the race between the start's check and the runtime's open (ADR-0012 line 495, argued, not run), and row E at a full table (`docs/handoffs/evidence/VTX-034-enfile-rowe.sh` and `.txt`, by injection). Until `1ca289e` the record named the race only (K1).

**Open after V1:**
- issue #94;
- row 12 in `absent`;
- ADR-0011's question;
- C2 against C12 when memory, time, threads or processes run out.

**Not measured:** a full system-wide file table. The pair the owner's answer on H1 makes conform (`uuu` 0, `uuc` 2) is argued from the reviewer agent's traces and an injected `ENFILE`, stored as `docs/handoffs/evidence/VTX-034-enfile.sh` and run again on #105's command (`VTX-034-enfile.txt`). The `ENFILE` race on `main`'s command is argued and not run (ADR-0012 line 495); row E at a full table and `ENFILE` at the start are shown by injection only (`VTX-034-enfile-rowe.txt`; ADR-0012 line 951).

**Still in a session's scratch space:** the copies behind H2's checks (`ctx-034/h2/`) and F2's traces, which this handoff cites by their scratch paths. Neither is evidence an answer of the owner rests on.

**Not mine to decide:** the acceptance, and each of the above.

## Review findings and resolution
**The reviewer agent on `2bf657f`:**
- **F1**, confirmed: "in one of the two runs, or in both" in both wordings, in "Amendments" and in the script. Rows 1 to 12 were read again.
- **F2**, confirmed: rows 3 and 6 and the context cite the source's `EMFILE` and the usage's `EINVAL`. The call that writes the usage is named.
- **F3**, confirmed: ADR-0012 lines 942 and 1032 are listed.
- **F4**, confirmed: "how many files it has open".
- **F5**, confirmed: the labels of row 12 and of the limitation statement, and the script's fail line.

**The guardian agent on `2bf657f`:**
- **#111's effect on ADR-0014**, confirmed: both merge orders are given.
- **The row with descriptors 0 and 2 closed:** the record's error ("as R105-5 left it") is corrected. Since the coordinator's correction on #98, the row is stated as in the second case and not a departure from C13.
- **The unlisted stale sentences:** listed, each with its state under V1.
- **The precedence of C12:** answered, with C2 put to the owner at `4de717a`.

**After `4de717a`:**
- The owner answered "C12 governs" (comment 7918713580). Choice (a)'s sentence is now in V1's text, worded for open files and not for memory, time, threads or processes, and choice (b) is among the options not taken.
- The coordinator corrected #98 (comment 7918712668), and the record states that count.
- `VTX-034-apply-texts.py` applies the new sentence and checks it. A copy of the record without the sentence ends it with "apply: FAIL: the record quotes this text 0 times", exit 1.

**The guardian agent on `3c34905`** (comment 7920606167), routine as Proposed:
1. `ENFILE`: put to the owner, who answered "Accept for ENFILE"; recorded in "The ruling", and gone from "What V1 does not decide".
2. The sentence on `--help` and `ENFILE`: answered by the same answer; the record says so, and the words stay.
3. Rows 3 and 6: "(C12, by V1's sentence on `--help`)".
4. What the owner is told at acceptance: the record's "Follow-up", item 4.

**The reviewer agent on `3c34905`** (comment 7920721845), approved with nonblocking suggestions:
- G1 and G2: as the guardian agent's points 2 and 3.
- G3: the sentence on `--help` follows the general sentence; the script checks the order.
- G4: #105 merged as `b828fbe`; `report.rs` line 106, `start_limit.rs` and `xfsz/src/lib.rs` cited on `main`; `main` merged into the branch by a merge commit.
- "Not verified": the record's "Validation" and this handoff say that the second case's script and output arrived in one commit.

**The guardian agent on `e5a716b`** (comment 7921022073), routine as Proposed and for acceptance:
- its proposed item for "Follow-up" item 4, C13 still comparing at a full table: superseded by the owner's answer on H1, as item 4 says;
- its wording point: "The rows" says that "today's command" still means the command built at `63a9aa2`.

**The reviewer agent on `e5a716b`** (comment 7921212999), approved with nonblocking suggestions:
- H1: put to the owner, who answered "Widen the clause" (comment 7921642668). V1's two new sentences now cover both ways of running out of open files; the record's lines on the clause, the limitation statement, "Amendments" and "Follow-up" item 4 match.
- H2: the script takes line 413 from the record, and the reviewer agent's copy ends it with exit 1. Prose is not read, and the record says so.

**The reviewer agent on `b72d6b9`** (comment 7921971957), approved with nonblocking suggestions:
- J1: the `ENFILE` probe and its injection are stored as `VTX-034-enfile.sh`, run again through `capped` on `badb106f…`, with the output `VTX-034-enfile.txt`; the record and this handoff cite that path.
- J2: the description, fixed by the coordinator.

**The guardian agent on `b72d6b9`** (comment 7922020555), routine as Proposed and for acceptance:
- the clause's second sentence says "running out of open files in either of those ways";
- the second case is decided by cause, not error code;
- the `ENFILE` form of #69's abort is said outright under requirement 4;
- its four points to tell the owner are in "Follow-up" item 4, and its two before release in the list VTX-011 carries.

**The reviewer agent on `8190b3e`** (comment 7922356627), approved with nonblocking suggestions:
- K1: "only the race" was false; row E reaches the `ENFILE` form at a full table. The record names both ways in requirement 4, "Follow-up" item 4 and the list VTX-011 carries, and the probe is stored and run again as `VTX-034-enfile-rowe.sh`.
- K2: `VTX-034-enfile.sh`'s header corrected; the filter stays.

The record's "Review" gives each finding with what each revision does.

## Next ready tasks and blockers
**For the coordinator:**
- a reviewer agent's verdict on this head, and the merge as Proposed.

**The acceptance** is a later pull request of its own. It merges one at a time with VTX-028's #111 and with any VTX-026 step that changes the specification. If #111 merges first, the acceptance uses the header texts the record gives for it.

## Owner approval if applicable
**The ruling** is the owner's of 2026-12-17 (issue #102, comment 7808288739), and **wording A** the owner's answer of 2026-12-21 (pull request #112, comment 7918321847). Both are the coordinator's reports of the session, not the owner's writing.

**The record's form** follows the owner's answer on F4 (pull request #110, comment 7857197181).

**C12 against C2** is the owner's answer of 2026-12-21, "C12 governs" (pull request #112, comment 7918713580), also the coordinator's report. Its option's words name the loosening at the source and the output.

**`ENFILE`** is the owner's answer of 2026-12-21, "Accept for ENFILE" (pull request #112, comment 7920721141), also the coordinator's report.

**C13 at a full system table** is the owner's answer of 2026-12-21, "Widen the clause" (pull request #112, comment 7921642668), also the coordinator's report. The clause's words are mine, and the next reviewer and guardian read them against the answer.

**Not put to the owner:**
- row 12 in `absent`, which stays the owner's before release, not before acceptance, as the guardian agent says;
- today's command's aborts at limits 3 to 5 in `dev`, and W2's 2 surviving: the owner is told at acceptance, with no decision needed.
