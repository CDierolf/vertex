# Engineering handoff — VTX-034, a limit on open files and standard error's state: decision record, and V1's acceptance

Task ID: VTX-034
Primary: Claude (implementer agent)
Reviewer: second step, pull request #116: at `1d29a65` (`2f24629` with the coordinator's board commit), a Claude specification guardian agent found an ADR NEEDED, one reading to record, with the smallest decision named (comment 7926971943); at `8fdc5ae`, a Claude specification guardian agent found the step routine, with three slips in this handoff, which `88b5915` corrects (comment 7930607710); at `11f4387`, a Claude reviewer agent approved with nonblocking suggestions, R116-1 and R116-2, which `62a6705` answers, and R116-3, on the pull request's description, which is the coordinator's (comment 7930856288); at `ca2a794`, a Claude specification guardian agent found it routine (comment 7930960962), and the reviewer agent of `11f4387` approved it with no findings (comment 7931086567); at `71b0b70`, the head merged as `8c2579c`, a Claude specification guardian agent found it routine (comment 7938773049), and a fresh Claude reviewer agent approved it with R116-4, nonblocking, which "After merge", at the end, answers (comment 7938863083). First step: at `2bf657f`, on pull request #112, a fresh Claude reviewer agent requested changes, F1 to F5, and a Claude specification guardian agent found the merge as Proposed routine and the acceptance in need of the owner's decision. At `3c34905`, a Claude specification guardian agent found the merge as Proposed routine and put `ENFILE` to the owner (comment 7920606167), and a Claude reviewer agent approved with nonblocking suggestions, G1 to G4 (comment 7920721845). At `e5a716b`, a Claude specification guardian agent found the merge as Proposed and the acceptance routine (comment 7921022073), and a Claude reviewer agent approved with nonblocking suggestions, H1 and H2 (comment 7921212999). At `b72d6b9`, a Claude reviewer agent approved with nonblocking suggestions, J1 and J2 (comment 7921971957), and a Claude specification guardian agent found the merge as Proposed and the acceptance routine (comment 7922020555). At `8190b3e`, a Claude reviewer agent approved with nonblocking suggestions, K1 and K2 (comment 7922356627). At `c30e624`, a Claude specification guardian agent found the merge as Proposed and the acceptance routine, with three points carried to the acceptance (comment 7922475490), and a Claude reviewer agent approved with no findings (comment 7922517169). At `558f1e2`, a Claude reviewer agent approved with no findings (comment 7926096212), and at `f9a5180`, the head merged as `5660778`, a Claude reviewer agent approved with no findings (comment 7927163277). Those are same-vendor agent reviews, not independent ones. vertex-chatgpt-bot (ChatGPT, cross-vendor) approved `558f1e2` and `f9a5180` on #112 (reviews 6448733044 and 6450282028), and `71b0b70` on #116 (review 6460678316).
Branch: second step, `docs/VTX-034-accept-v1`, made from `558f1e2`; first step, `docs/VTX-034-adr-0016` (pull request #112).
Base SHA: second step, `558f1e2`, #112's head: `c30e624` with `main` at `54e2c4c` (#111) merged in. First step, `f6abea0` (`main`, after pull requests #108 and #110); `main` at `b828fbe` (after #105) is merged into the branch at `59ed7eb`.
Head SHA: second step, `71b0b70`, the coordinator's board commit naming `65f35bf`, approved and merged as `8c2579c`; before it, `65f35bf` (ADR-0016's two status lines name pull request #116 in place of the acceptance's date), `ca2a794` (the coordinator's board commit), `62a6705` (the commit that answers the reviewer agent's R116-1 and R116-2 on `11f4387`), `11f4387` (the coordinator's board commit), `88b5915` (the correction of this handoff after the guardian agent's report on `8fdc5ae`), `8fdc5ae` (the coordinator's board commit), `229fa63` (the coordinator's merge of `main` at `5660778`, #112), `dda4455` (the answer to the guardian agent's report on `1d29a65`), `4a0fb41`, `e5f8960`, `4f6763e`, `c886245`, `2f24629` and the coordinator's board commit `1d29a65` ("Second step", below). First step: `f9a5180`, merged as `5660778`, the merge of `main` at `1061dad` (#93); before it `558f1e2`, the merge of `main` at `54e2c4c` (#111), `c30e624` (the coordinator's board commit), and `65fcf0a`, the commit that answers the reviewer agent's K1 and K2 on `8190b3e` and stores the row E probe. Before `65fcf0a` on the branch are `1ca289e` (the answer to the reports on `b72d6b9`, with the `ENFILE` probe), `8190b3e` (the coordinator's board commit), `7f32da8` (the answer to the reports on `e5a716b` and the owner's answer that widens C13's clause), `b72d6b9` (the coordinator's board commit), and before them `6b9d0b6` (the record and its evidence), `eaf0094` (this handoff), `2bf657f` (the coordinator's board commit), `4de717a` (the answer to the reports on `2bf657f`), `80027be` (the owner's answer on C2 and the correction on #98), `3c34905` (the coordinator's board commit), `cc587b2` (the answer to the reports on `3c34905` and the owner's answer on `ENFILE`), `59ed7eb` (the merge of `main`) and `e5a716b` (the coordinator's board commit).
Status: done; the second step merged as `8c2579c` ("After merge", at the end). At review: second step, for review. ADR-0016 reads Accepted: V1, in wording A, with the owner's four answers of 2026-12-21. Its texts and the second pair of header texts are applied to the specification by `VTX-034-apply-texts.py`. V1 is in force once this step's pull request merges, after #112; no code changes. The first step's status, as it was: ADR-0016 is Proposed, with one answer, V1, in the wording the owner chose on 2026-12-21 (wording A): C12 names how many files the compiler has open; `--help` and `-h` that cannot write the usage for want of them are under C12, by the owner's answer on C2 of the same day; a full system-wide file table (`ENFILE`) is under C12 too, by the owner's answer on it; and C13 gains a clause for running out of open files, at the process's limit or at the system's table, by the owner's answer on H1. Nothing is accepted, and the specification is not edited.

## Second step: V1's acceptance (pull request #116, put forward on 2026-12-21)
### Scope and acceptance criteria
The coordinator's brief (`vertex-evidence/coordinator/brief-VTX-034-accept.md`) asks for ADR-0016's V1, wording A, accepted with the owner's four answers of 2026-12-21, as the record's "Follow-up" item 4 says, for the order "#111 first". Each item, and where it is answered (ADR-0016's lines at this step's head):

| Item | Where |
| --- | --- |
| 1. The texts applied with `VTX-034-apply-texts.py`: the clause after C13, the sentence on `--help` and `-h`, C12's line, and the header's second pair | specification lines 4, 5, 405, 406 and 420; `docs/handoffs/evidence/VTX-034-apply-accept.txt`; ADR-0016 l.323 and l.333–335 ("Applied at acceptance"), l.642–643 |
| 2. The record: Accepted with the date; what is now true of the order with #111 and of "Follow-up"; no ruling or quoted text changed | ADR-0016 l.2, 4, 6, 10, 264; l.501–508 (line numbers, and "#111 merged first"); l.566–567 (ADR-0014's lines); l.609–625 ("Follow-up" items 1, 4 and 5) |
| 3(a). The ways to the `ENFILE` form of #69's abort worded by cause, "among them the race and row E" | ADR-0016 l.94–99 (requirement 4), l.596 (the list VTX-011 carries), l.617 ("Follow-up" item 4, point 3) |
| 3(b). `VTX-034-enfile-rowe.sh` run with `poll` failing with `EINVAL` (row B), the expected statuses written in its header first, the output stored | `docs/handoffs/evidence/VTX-034-enfile-rowe.sh` and `.txt`; ADR-0016 l.97, l.658–661 |
| 3(c). The sentence that names the guardian agent moved into "Review" | ADR-0016 l.739 (K1's entry); gone from requirement 4 |
| 4. ADR-0012 unchanged, its sentences listed for the pull request that owns it | "ADR-0012's sentences for later", below; ADR-0016 l.623–624 |
| 5. This section | this file |

**What it writes:** `docs/specification/language-v0.1.md` (eight lines: the header's two, two new, and C12's line), `docs/decisions/0016-open-files-and-standard-error.md`, this handoff, and under `docs/handoffs/evidence/`: `VTX-034-apply-texts.py` (gains `--write`), `VTX-034-apply-accept.txt` (new), `VTX-034-enfile-rowe.sh` (gains row B's mode) and `VTX-034-enfile-rowe.txt` (that run's output).

**What it does not write:** no code, ADR-0012, ADR-0010, ADR-0014, the board (the coordinator's), or any other file.

### Commits
- `4a0fb41` test: the row E probe gains row B's mode, with the expected statuses written in its header. Committed before the probe was run.
- `e5f8960` test: that run's output.
- `4f6763e` docs: V1's texts and the header applied to the specification by the script's `--write`, with the run's output and the script's change.
- `c886245` docs: ADR-0016 Accepted, (a) to (c) answered.
- `2f24629` docs: this section.
- `1d29a65`, the coordinator's board commit, put forward as pull request #116.
- `dda4455` docs: the answer to the guardian agent's report on `1d29a65`: the reading of C2's "0 or 2" in ADR-0016, and this handoff.
- `229fa63`, the coordinator's merge of `main` at `5660778` (#112) into this branch.
- `8fdc5ae`, the coordinator's board commit, naming `dda4455`.
- `88b5915` docs: the correction of this handoff after the guardian agent's report on `8fdc5ae`: the run of `VTX-034-apply-texts.py` on the record at `8fdc5ae`, recorded below; "five points"; #112's merge stated. It changes this handoff only.
- `11f4387`, the coordinator's board commit, naming `88b5915`.
- `62a6705` docs: the answer to the reviewer agent's R116-1 and R116-2 on `11f4387`: ADR-0016's line 6 and a "Review" entry for the guardian agent's report on `8fdc5ae`, with no quoted line changed; the line numbers in "Scope and acceptance criteria" retaken; this handoff's entries. After it: `ca2a794`, the coordinator's board commit, naming `62a6705`; `65f35bf` docs: ADR-0016's two status lines name pull request #116 in place of the acceptance's date ("The acceptance's date", below); and `71b0b70`, the coordinator's board commit, naming `65f35bf`, the head approved and merged as `8c2579c`.

### Decisions a reviewer should question
1. **"Status: Accepted on 2026-12-21"**, as the brief asks, with "in force once that step's pull request merges, and not before". ADR-0014 used "put forward for acceptance" in its accepting pull request; ADR-0011 used "Accepted on <date> in pull request #57". The pull request's number was not known on this branch when that was written, so the record named the branch. The merge falls after 2026-12-21, so the date was taken out, as the coordinator's brief asked (`vertex-evidence/coordinator/brief-VTX-034-accept-date.md`): both of the record's status lines now name pull request #116 in place of a day, and hold whatever day it merges ("The acceptance's date", below).
2. **"Between"** in the brief: ADR-0016 has no section of that name (ADR-0012's "Between acceptance and the fix" has no counterpart, since no code changes). I read it as "Pull request #111, in either order", which now says that #111 merged first, and the line numbers' preamble.
3. **Row B named as a third way.** The brief quotes "among them the race and row E", written before (b) was run. Since (b) showed row B reaching the form, requirement 4, the list VTX-011 carries and "Follow-up" item 4, point 3 name the race, row E and row B, worded by cause and "not shown to be all of them". The coordinator, who tells the owner, should confirm that.
4. **`--write` added to the apply script**, so the script applies the texts rather than a hand edit checked afterwards. It writes only after every check of both wordings passed, and only with one copy of the specification.
5. **The probe's filter changed for all three modes.** `poll` is traced and printed, and the cut is 140 columns. So the stored `table` and `table+fcntl` lines gain their `poll` lines; without them they are the earlier output's, as checked below.
6. **"Follow-up" item 4, point 4 now names `VTX-034-enfile-rowe.*`** beside `VTX-034-enfile.*`, as the guardian agent's restated list on `c30e624` does.
7. **ADR-0014's two rows in "Accepted decisions"** now give both line sets, `f6abea0`'s and `main`'s since #111. They were the record's citations "on `main`", which #111's merge made stale.
8. **The reading of C2's "0 or 2"** (the guardian agent on `1d29a65`) is recorded where the coordinator asked: in "Does C12 outrank …" and as point 5 of "Follow-up" item 4. I also added it, marked as a reading, to the table's line on C2 under "Everything the change touches" and to "Amendments", ADR-0010 C2. Without that, those two would still say that only C2's 2 gives way.

### Expected results written before the runs
- **Row B's probe.** The header's expectations for all three modes were committed in `4a0fb41` before the first run, and the output in `e5f8960`, so the history shows the order this time.
  - `table`: 2, with one `poll`, the start's, giving 1 with `POLLNVAL` on 2 alone.
  - `table+fcntl`: 134, with that `poll` and the runtime's.
  - `table+poll`: 134. The start's `poll` is refused and the start makes no other call. Then the runtime's `poll` is refused, `fcntl(F_GETFD)` succeeds on 0 and 1 and gives `EBADF` on 2, and the runtime's open of `/dev/null`, the only one, is refused. SIGABRT follows.
- **The texts.** What the `--write` run had to print, and what the specification had to come out as, was fixed before the run by the stored `VTX-034-apply-texts.txt`, written in the first step: its #111 half, eight lines, with the clause at 405 and 406 and C12 at 420. The reviewer agent confirmed that half on `558f1e2` (comment 7926096212).
- **The run on `8fdc5ae`.** Its expected results were fixed before it by files it does not write: `VTX-034-apply-texts.txt` (unchanged since `7f32da8`), `VTX-034-apply-accept.txt` and the committed specification (both unchanged since `4f6763e`). No new expectation was written for it.
- **Not written beforehand:** the comparison of the first two modes with the earlier output. My first cut of the new output kept the line "Aborted" that the shell prints before `table+poll`'s status line, and `diff` showed it; cut without it, `diff` shows nothing.

### Exact commands and observed results
`W` is the worktree, `R` the scratch directory `/tmp/claude-1000/s/865087455363/scratchpad/ctx-034acc`, and `E` is `vertex-evidence/VTX-026/try-094/bin`. Every run went through `orchestration/capped` with `VERTEX_MEMORY_KB=2000000` and `VERTEX_SECONDS` of 60 or 120.

**Row B (b).**
- `sha256sum $E/vertex-head` gave `badb106f458c09e39b9b0ad4056f5ffc4f67d0027afd856eef30e329dff6250e`.
- Then `capped sh docs/handoffs/evidence/VTX-034-enfile-rowe.sh $R/rowb-work $E/vertex-head`, in an empty directory: exit 0, with strace 6.19 on Linux 7.0.0-48. The output is `VTX-034-enfile-rowe.txt`.
- **`table`: status 2.** Its lines: `poll(…) = 1 ([{fd=2, revents=POLLNVAL}])`; the start's `openat("/dev/null")` `ENFILE` (INJECTED); `fcntl(2, F_GETFL)` `EBADF`; `epoll_create1` `ENFILE` (INJECTED); `exit_group(2)`.
- **`table+fcntl`: status 134.** The start's `poll`, as above; `openat` `ENFILE`; `F_GETFL` `EPERM` (INJECTED); the runtime's `poll`, the same; its `openat` `ENFILE`; then `tgkill` SIGABRT, killed by SIGABRT.
- **`table+poll`: status 134.**
  - `poll(…) = -1 EINVAL (Invalid argument) (INJECTED)`, twice: the start's and the runtime's.
  - `fcntl(0, F_GETFD) = 0`, `fcntl(1, F_GETFD) = 0` and `fcntl(2, F_GETFD) = -1 EBADF`.
  - One `openat(AT_FDCWD, "/dev/null", O_RDWR) = -1 ENFILE … (INJECTED)`, then `tgkill` SIGABRT, killed by SIGABRT.
  - No `F_GETFL` and no `epoll_create1`.
- **Every expectation in the header held.**
- **Against the earlier output.** I removed the `poll` lines from the first two modes, and normalised process IDs and the padding before "=" in both outputs. `diff` against `558f1e2:docs/handoffs/evidence/VTX-034-enfile-rowe.txt` then printed nothing.

**The texts (item 1).**
- **Inputs.** `$R/f6abea0/language-v0.1.md` is `git show f6abea0:…`. `$R/pr111/spec-pr111.md` and `$R/main54/language-v0.1.md` are `git show 54e2c4c:…`, blob `f94400eb…`, the same as `d5b4a69`'s and the branch's before the change. The record was at `558f1e2` for the first four runs.
- **Baseline, the script unchanged.** `capped /usr/bin/python3 -I docs/handoffs/evidence/VTX-034-apply-texts.py docs/decisions/0016-open-files-and-standard-error.md $R/f6abea0/language-v0.1.md $R/pr111/spec-pr111.md`: exit 0. `cmp` with `VTX-034-apply-texts.txt`: identical.
- **The same, after `--write` was added:** exit 0, identical again.
- **Usage errors.** `--write` with two copies of the specification, or with none, ends with "apply: FAIL: usage: …", exit 1, and writes nothing.
- **A fault.** A copy of the record with one character of V1's first new sentence changed, given with `--write $R/fault/out.md`, ends with "apply: FAIL: the record quotes this text 0 times: …", exit 1. `out.md` was not created.
- **The application.**
  - `cmp $R/main54/language-v0.1.md docs/specification/language-v0.1.md` showed them identical.
  - Then `capped /usr/bin/python3 -I docs/handoffs/evidence/VTX-034-apply-texts.py --write $W/docs/specification/language-v0.1.md docs/decisions/0016-open-files-and-standard-error.md $R/main54/language-v0.1.md`: exit 0. It ends "apply: wording A written to language-v0.1.md" and "apply: all as expected". The output is `VTX-034-apply-accept.txt`.
  - Its wording A and B blocks are the stored output's #111 half, the file name aside (`diff`, no output).
  - `git diff 54e2c4c -- docs/specification/` gives 5 insertions and 3 deletions: lines 4 and 5, new lines 405 and 406, and line 418 becoming 420.
  - `grep -cxF "> <line>"` finds lines 405, 406 and 420 each quoted in full in ADR-0016 once, and each of the header's two new texts occurs in the specification once.
- **On the record as accepted (`c886245`).**
  - The plain run on the copies at `f6abea0` and `54e2c4c`: exit 0, byte for byte `VTX-034-apply-texts.txt`.
  - The `--write` run on the copy at `54e2c4c`, to `$R/final-write/language-v0.1.md`: exit 0, byte for byte `VTX-034-apply-accept.txt`. The file it wrote is byte for byte the committed specification.
- **On the record at `8fdc5ae`**, after `dda4455` changed its prose and `229fa63` merged `main` at `5660778`. The worktree was clean at `8fdc5ae`; the record there is blob `b08efab…`, the same as at `dda4455`. `Q` is `$R/rerun-8fdc5ae`.
  - **Inputs.** `$Q/f6abea0/language-v0.1.md` is `git show f6abea0:…`. `$Q/pr111/spec-pr111.md` and `$Q/main/language-v0.1.md` are `git show 5660778:…`, blob `f94400eb…`, `54e2c4c`'s: #112 did not move `main`'s specification.
  - `capped /usr/bin/python3 -I docs/handoffs/evidence/VTX-034-apply-texts.py docs/decisions/0016-open-files-and-standard-error.md $Q/f6abea0/language-v0.1.md $Q/pr111/spec-pr111.md`: exit 0, ending "apply: all as expected". `cmp` with `VTX-034-apply-texts.txt`: identical.
  - `capped /usr/bin/python3 -I docs/handoffs/evidence/VTX-034-apply-texts.py --write $Q/write/language-v0.1.md docs/decisions/0016-open-files-and-standard-error.md $Q/main/language-v0.1.md`: exit 0, ending "apply: wording A written to language-v0.1.md" and "apply: all as expected". `cmp` with `VTX-034-apply-accept.txt`: identical. The file it wrote, blob `479d9fee…`, is byte for byte the committed specification.
  - `/usr/bin/python3` is 3.14.4. The `--write` run wrote to the scratch directory only; no file in the repository changed, and no stored output was rewritten.
- **On the record as changed for R116-2** (blob `7f95f3e…`), in the worktree at `11f4387` before this revision's commit. `git diff` of the record shows no added or removed line beginning with "> ".
  - `capped /usr/bin/python3 -I docs/handoffs/evidence/VTX-034-apply-texts.py docs/decisions/0016-open-files-and-standard-error.md $Q/f6abea0/language-v0.1.md $Q/pr111/spec-pr111.md`, on the same inputs: exit 0, ending "apply: all as expected". `cmp` with `VTX-034-apply-texts.txt`: identical. The quoted lines still match.
- **ADR-0016's line numbers** in "Scope and acceptance criteria" were taken on the record as changed for R116-2. Each old range was printed at `2f24629` with `sed -n` and compared, as a string, with the new range at this revision: 496–503 is now 501–508, 561–562 is 566–567, 591 is 596, 612 is 617, 617–618 is 623–624, 636–637 is 642–643, 652–655 is 658–661, and 733 is 739, each equal. 604–619 is 609–625: at `dda4455` "Follow-up" item 4 gained point 5, now 619, its lead-in (now 614) names it, and point 4 (now 618) ends in ";" where it ended in "."; the other lines are equal. Lines 2, 4, 6, 10, 94–99, 97, 264, 323 and 333–335 have not moved; 4 and 6 changed in content, not in place.

**Line numbers.** On the specification as changed, `grep -n` puts C2 at 294, section 6.3 at 396, the table's row 2 at 401, C13 at 404, the clause at 405 and 406, W2 at 408 to 414, O6 at 416, Z4 at 418 and 419, and C12 at 420. On `main`, `sed -n` of ADR-0014's lines 210, 294, 328, 343 and 452 shows what ADR-0016 cites there. `git diff --stat f6abea0 54e2c4c -- docs/decisions/` lists ADR-0014 alone, so ADR-0010's and ADR-0012's lines have not moved.

**`orchestration/checks.sh`** is run once, on this step's head, as `PATH=/usr/bin:$PATH orchestration/checks.sh > log 2>&1`. Its result is in the report to the coordinator, since this file is part of the head it checks.

### ADR-0012's sentences for later
These are for the pull request that owns ADR-0012, under VTX-026, after this acceptance merges (ADR-0016, "Follow-up" item 5). This step does not change them. Line numbers are those of `main` at `54e2c4c`, the same as at `f6abea0`. Each is listed with its words and with what ADR-0016's "Accepted decisions" table says V1 makes of it.

**Stale: issue #102's rows said to be open.**
- **l.297**, "Between acceptance and the fix": "except issue #102's rows, which are open".
- **l.361**, W4's list: "a departure from C13 in 128 rows where standard error is unusable, and in 66 that give 2 against 0 an open question, issue #102". The 66 are decided, and the 128 is stale too (see the list on #98's count).
- **l.459**, W4's status: "Whether the rows of issue #102 depart is open; they are not carried."
- **l.514**, "Which rows depart from accepted text": "One question is open, issue #102: … does C13 give their status, or section 6.3's last sentence".
- **l.1021**: "leaves issue #102 open".
- **l.1031**, in the limitation statement's list: "at a limit on open files, the rows whose status changes with standard error's state … whether C13 or section 6.3's last sentence gives it is open, issue #102 …; none is carried".
- **l.1058**, "Follow-up" 6: "No fixture assumes either answer to issue #102." It reads like a rule. Once this acceptance merges, it is governed by ADR-0016, which answers issue #102. If VTX-011 starts before VTX-026's pull request updates ADR-0012, VTX-011's brief must say so; the brief is the coordinator's, who has said it will (the guardian agent on `1d29a65`, comment 7926971943, and the coordinator's disposition there).
- **l.1117**, "Validation": "except issue #102's rows".
- Under V1 the question is decided: the limit gives the status, and C13 does not compare the two runs where running out of open files stops one or both.

**Stale: the limitation statement.**
- **l.1025**: "With standard error closed, the status of a command line is what it would otherwise be (C13), except in that last case, where it is 2, and at a limit of three open files, …".
- Under V1 it can differ where the compiler runs out of open files, at its limit or at a full system table.

**Stale: #98's count of departures from C13.**
- **l.514**: "So 128 rows depart from C13".
- **l.1030**: "a departure from C13 in the 128 rows measured where standard error is unusable".
- **l.1079**: "a departure from C13 in 128 rows measured".
- **l.952** and **l.1039**: "as in 108 of #98's rows".
- Under V1, 38 of the 128 depart, and the second case with standard error alone closed. For "108" the record's table gives 30.

**History, to be updated only if the record records the change.**
- **l.49** and **l.461**: the owner's decisions of 2026-12-11, approving the departure from C13 and "the 128 rows".
- 90 of those 128 no longer depart, which the owner accepted on 2026-12-21.

**Stale as statements of the specification.**
- **l.319**: "The text gives that end no status: C12 names memory, time, threads and processes and not descriptors".
- **l.320**: "ADR-0010 put a limit on open files under its general sentence", which stays true of ADR-0010.

**True as descriptions, with a change in what they mean.**
- **l.312** and **l.1019**: today's runtime aborts "under a limit of three open files" even where `/dev/null` can be opened (#79).
- Under V1 that abort, in `dev`, meets C12. It was not put to the owner as a question; the owner is told at acceptance, and B2R replaces it.

**Row B among #69's and #79's cases.**
- **l.500**, **l.942**, **l.1032** and W3: row B at a limit of one or two open files.
- These are stale for `dev`, where row B meets C12, as the owner accepted for "the abort at limits 1-2". They stay true for `absent`.
- The `ENFILE` form of #69's abort, reached through row E or row B at a full table, conforms under V1 (ADR-0016, requirement 4). Whether it still counts under W3 is the owner's before release.

ADR-0012's lines 7, 63, 326, 946, 1053, 1189 and 1227 are history and stay as they are.

### Skipped tests and why
- **`ENOMEM` and `EAGAIN` from `poll`** were not run. ADR-0012's model gives them the same fallback as `EINVAL`, and the record says they were not run.
- **`VTX-034-rows.py`, `VTX-034-enfile.sh` and `VTX-034-second-case.sh`** were not rerun. Nothing they read or check changed, and the reviewer agent reran the first on `c30e624`.
- **No full system table** was filled, here or before. Row B, like row E, is shown by injection only.

### Known limitations and outstanding questions
- **Telling the owner** the five points of "Follow-up" item 4 is the coordinator's. Point 3 now names row B beside the race and row E, and point 5, the reading of C2's "0 or 2", came with `dda4455`.
- **The guardian agent reported on `1d29a65`**, ADR NEEDED. `dda4455` records the reading it named. A guardian agent found `8fdc5ae` routine, with three slips in this handoff, which `88b5915` corrects (comment 7930607710). A reviewer agent approved `11f4387` with R116-1 and R116-2 (comment 7930856288), which this revision answers. By the coordinator's dispositions there, the same reviewer agent confirms this revision's diff, and the guardian agent confirms that the record's change is only its account of its reviews.
- **The status's date.** See decision 1 above.
- **#112 merged** into `main` as `5660778`, and the coordinator merged `main` into this branch at `229fa63`. `main`'s specification did not move with it (blob `f94400eb…` at `5660778`, as at `54e2c4c`).
- **Everything the first step left open stays open:** issue #94, row 12 in `absent`, ADR-0011's question, and C2 against C12 for memory, time, threads and processes.

### Review findings and resolution
- The guardian agent's three points on `c30e624` are (a) to (c) above. ADR-0016's "Review", "The reports on `c30e624` and `558f1e2`, and the acceptance", gives each.
- The reviewer agent had no findings on `c30e624` or on `558f1e2`.
- **The guardian agent on `1d29a65`** (pull request #116, comment 7926971943): ADR NEEDED. The coordinator took the smallest decision it named, and `dda4455` records it.
  - **C2's "0 or 2".** C2 gives `--help` and `-h` "0 or 2" with standard output closed, and V1's sentence names only "C2's status 2". ADR-0016's "Does C12 outrank …" now records the reading that V1's sentence governs in place of "0 or 2" too, where the usage cannot be written for want of the files the command may have open. That is within the owner's "every unfinished command, --help included".
  - The rows it names are checked against E66's stored rows ("The rows of C2's '0 or 2'", below).
  - The table's line on C2 and "Amendments" say the same, and "Follow-up" item 4 has it as point 5, which the owner is told.
  - **ADR-0012 l.1058:** noted in the list above.
  - No specification line changed. A rerun of `VTX-034-apply-texts.py` was owed if `main`'s specification had moved when `main` was merged in; it had not. `dda4455` said it ran the script on the record as changed, and recorded no run. The script was run on the record at `8fdc5ae`, after `main` was merged in ("On the record at `8fdc5ae`", under "The texts (item 1)").
- **The guardian agent on `8fdc5ae`** (comment 7930607710): routine, with three slips in this handoff. `88b5915` corrects each, and changes this handoff only:
  - the claimed run of `VTX-034-apply-texts.py`, not recorded: made and recorded, as above;
  - "the four points of "Follow-up" item 4": five, since `dda4455`;
  - "#112 has not merged": it merged as `5660778`, with `main` merged into this branch at `229fa63`.
- **The reviewer agent on `11f4387`** (comment 7930856288): approved with nonblocking suggestions. The coordinator accepted R116-1 and R116-2, and the commit after `11f4387` answers both:
  - **R116-1**, the table under "Scope and acceptance criteria" gave ADR-0016's lines at `2f24629`, 5 or 6 off from line 496 on, and line 5 named no comment for the guardian agent's report on `8fdc5ae`. The numbers are retaken on the record as changed for R116-2, each checked with `sed -n` ("ADR-0016's line numbers", under "The texts (item 1)"); line 5 cites comment 7930607710.
  - **R116-2**, ADR-0016's line 6 ended "No reviewer has reported on the second step's commits, and no guardian on a later head", false since the guardian agent's report on `8fdc5ae`. It now says that the second step's reviews are on pull request #116, names that report among them (comment 7930607710), and ends "No reviewer and no guardian has reported on this revision", as ADR-0014's line 6 does. "Review" gains "The guardian agent's report on `8fdc5ae`", after the entry for `1d29a65`. No quoted line and nothing else in the record changed, and `VTX-034-apply-texts.py` still gives the stored output.
  - **R116-3**, on the pull request's description, is the coordinator's.

### The rows of C2's "0 or 2"
These were read from E66's stored rows before the record was changed. Each archive member was extracted from `vertex-evidence/VTX-026/try-092/mx-out.tar.gz` into `/tmp/claude-1000/s/865087455363/scratchpad/ctx-034acc/e66/` and read with `awk`: fields 2, 3, 4 and 5 are the configuration (`n1` and `n2` are limits 1 and 2), the state, the command line and the status.
- **`dev`, debug** (`mx/out/dev-base.txt` and `dev-b2r.txt`, today's command and B2R). `--help` and `-h` with descriptor 1 closed give 134 by SIGABRT at limit 1 in `ccc`, `ccp` and `ccu`, and at limit 2 in `ccc`, `pcc` and `ucc`: 12 rows a build, the same in both.
  - In the other states with descriptor 1 closed at these limits, they give 2 (12 rows a build) or the loader's 127 (12 rows a build).
  - Those six states are the guardian agent's: row 11's three at limit 2, and row 12's three at limit 1.
- **`dev`, release** (`mx/out-release/`). Release ran limit 1 only (configurations `n1`, `n3` and `n4`). It gives 134 in the same three states, 6 rows a build.
- **`absent`, debug** (`mx/out/absent-*.txt`). 12 states with descriptor 1 closed give 134 in each build: `ccc`, `ccp` and `ccu` at limit 1, and all nine at limit 2. They are row 12 in `absent`, which V1 does not decide, and the record says so.

### The acceptance's date
The coordinator's brief (`vertex-evidence/coordinator/brief-VTX-034-accept-date.md`): #116 cannot merge on 2026-12-21, so the record's two status lines must say something true whatever day it merges. One commit on top of `ca2a794`, changing ADR-0016 and this handoff only: no quoted line, nothing V1 decides and no line of the specification. The lines expected to change were listed before the first edit, and they are the ones changed. Lines 5 and 8 of this handoff and its list of commits are left as they were, since the brief asks for no other change. `VTX-034-apply-texts.py`, run on the record as changed through `orchestration/capped`, with copies of the specification at `f6abea0` and `54e2c4c` in the scratch directory, ended with exit 0 plain and with `--write`; its outputs are byte for byte `VTX-034-apply-texts.txt` and `VTX-034-apply-accept.txt`, and the file it wrote is byte for byte the committed specification.

**Changed** (line numbers at this revision):
- **ADR-0016 l.2.** "Accepted on 2026-12-21." became "Accepted in pull request #116, put forward on 2026-12-21." The rest is as it was, and its "that day" still means 2026-12-21.
- **ADR-0016 l.4.** The Date line ends "; the acceptance's date taken out of both status lines on 2026-12-22 (UTC), because #116's merge falls after 2026-12-21". UTC, as the brief dates itself: 05:45Z on 2026-12-22, which is 23:45 on 2026-12-21 at −0600.
- **ADR-0016 l.6.** Before "Those are same-vendor agent reviews", it names the reviews of `ca2a794`: a guardian agent found it ROUTINE (comment 7930960962), and a reviewer agent approved it (comment 7931086567), both read on #116. It still ends "No reviewer and no guardian has reported on this revision."
- **ADR-0016 l.264.** "Accepted on 2026-12-21, in the wording the owner chose that day, … Proposed the same day." became "Accepted in pull request #116, in the wording the owner chose on 2026-12-21, … Proposed on 2026-12-21."
- **This handoff, l.11.** The heading's "(2026-12-21)", which dated V1's acceptance, became "(pull request #116, put forward on 2026-12-21)".
- **This handoff, l.44.** Decision 1's last two sentences say what was done.

**Every "2026-12-21" read and left**, outside this entry. None dates the acceptance or the merge:
- **The owner's answers, choices and acceptances of that day:** ADR-0016 l.7, 106, 187, 210, 226, 242, 382, 387, 413, 423, 434, 439, 444, 560, 605, 610, 632, 689 and 692; this handoff l.9, 13, 133, 215, 227, 289 to 292, 413, 491, 495, 497 and 499.
- **The record's date, and its revisions that day:** ADR-0016 l.4, "Date: 2026-12-21".
- **Other events of that day:** #105's merge (ADR-0016 l.52), #111's (l.508), the departure recorded on #98 (l.76), `fs.file-max` read (l.490), and the coordinator's message to the first step (this handoff l.221).
- **The old status, quoted as the decision it was:** this handoff l.44, "Status: Accepted on 2026-12-21".

### Next ready tasks and blockers
**For the coordinator:**
- a guardian's report and a reviewer agent's verdict on this step's head;
- the board's entry;
- telling the owner;
- after the merge, issue #98's count and closing #102.

**For the pull request that owns ADR-0012:** the list above.

### Owner approval if applicable
No new answer of the owner's is used. The ruling and the four answers of 2026-12-21 are as the first step records them, in the coordinator's reports. No text quoted for the specification and no ruling changed, and the specification's new lines are the record's quoted lines, verbatim.

## First step: the record as Proposed
The sections below are the first step's, as they stood at `558f1e2`. The second step changed none of them.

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

## After merge
VTX-034 is done: the acceptance merged with section 6.3's text, as its board entry asks. Read with `gh`, read-only, on 2026-12-22.
- **Pull request #116** merged as `8c2579c` on 2026-12-22, at head `71b0b70`, which a fresh Claude reviewer agent approved with R116-4, nonblocking (comment 7938863083), a Claude specification guardian agent found routine (comment 7938773049), and vertex-chatgpt-bot approved (review 6460678316). CI on `71b0b70` passed (run 50983573283), and on `main` at `8c2579c` (run 51070955063). V1 is in force from that merge.
- **Issue #102** is closed, by the coordinator (comment 7953082046).
- **Issue #98's description** is brought up to date by the coordinator, as ADR-0016's "Follow-up" item 5 asks: of its 128 rows, 38 still depart from C13 (comment 7953081314).
- **ADR-0012** is brought in line with V1 by pull request #113 (VTX-026, merged as `03fdc66`), the pull request that owns it, working from "ADR-0012's sentences for later", above (VTX-026's handoff, "The second correction, after ADR-0016's V1").
- **R116-4**, the reviewer agent's finding on `71b0b70`, is answered by the pull request that sets VTX-034 to done: lines 5 and 8 and "Commits" name the second step's last commits and reviews, and line 9 says the task is done. "The acceptance's date", above, says that lines 5 and 8 and the list of commits were left as they were; that was true of `65f35bf`.
- **ADR-0016** gains, in the same pull request, a dated note at its end, "ADR-0012's lines after pull request #113": its numbers for ADR-0012's lines are those at `f6abea0`, and #113 has since moved 12 of the 35 lines it cites and rewritten 23. Line 505 points to the note. Nothing else in ADR-0016 changes, and the note decides nothing.
- **The board**: VTX-034 is done, with its review record, and VTX-011's sentence on issue #102 says that its evidence names the rows as decided, where V1 decides them, or as undecided, where V1 leaves them open.
