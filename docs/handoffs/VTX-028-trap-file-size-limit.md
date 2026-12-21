# Engineering handoff — VTX-028, a trap under a limit on file size: decision record, and Y1 put forward for acceptance

Task ID: VTX-028
Primary: Claude (implementer agent)
Reviewer: Claude agents' reviews, same-vendor and not independent ones, and ChatGPT's at `dc8835c`.
- First step, pull request #110, merged as `f6abea0` from the head `dc8835c`, with ADR-0014 Proposed. A Claude reviewer agent approved `c7a23d9` (nonblocking F1 to F5), `cacdc70` (nonblocking G1 to G3) and `dc8835c` (no new findings, comment 7857496592). At `dc8835c` a Claude specification guardian agent found the merge as Proposed ROUTINE and listed seven points the acceptance owes (comment 7857861867), and ChatGPT approved the merge as Proposed only, with the nonblocking R110-GPT-1 and a note on the implementing step's tests (review 6440995837).
- Second step, this one: no reviewer and no guardian has reported on it yet.

Branch: `docs/VTX-028-accept-y1` (the first step's was `docs/VTX-028-adr-0014`).
Base SHA: `f6abea0` (`main`, after pull request #110).
Head SHA: the commit that adds this revision of the handoff. Before it on the branch: `86ce744`, the expected results as checks over the texts, committed before any text changed. The coordinator records the head in the board.
Status: second step, for review. Y1 is put forward for acceptance by the first row, with its text applied to section 5.2 and the header, and with the guardian agent's seven points on `dc8835c` and R110-GPT-1 answered. It is accepted, and in force, only once this pull request merges. No code.

## Scope and acceptance criteria
The board's acceptance of VTX-028 (quoted in part):

> The acceptance, with any specification text, merges in its own pull request before any code is written; an answer that changes section 5.2's text or T1 is of the first row of that skill's table, so the owner is told and may overrule it. Then code generation changes, tests first, only if the accepted answer needs it […]

This change is the second step, as the coordinator's brief (`vertex-evidence/coordinator/brief-VTX-028-accept.md`) asks: Y1 put forward for acceptance, its text applied to the specification as accepted text requires, each of the guardian agent's seven points and R110-GPT-1 answered in the record or the text with its evidence, and what the third step owes.
- **What it writes.** `docs/decisions/0014-trap-under-file-size-limit.md`; `docs/specification/language-v0.1.md` (the header's two lines and section 5.2); this handoff; `docs/handoffs/evidence/VTX-028-accept-checks.py` and `VTX-028-accept-runs.py` (new), `VTX-028-apply-texts.py` (brought up to the final texts) and `VTX-028-observations.md` (R11, R12, R7 again and the checks, appended).
- **What it does not write.** No code, no file under `compiler/`, nothing on the board, and not ADR-0005, whose T1 Y1 amends by this record ("ADR-0005 T1, as Y1 amends it").
- **The brief's items, and where each is answered** (record lines of this revision):

| Item | Answered in |
| --- | --- |
| Point 1, Y1 narrows nothing C13 promises, and why | ADR-0014 l.338; "Review" l.461 |
| Point 2, SIGIO, SIGUSR1 and SIGINT: the choice, its cost, a recommendation | ADR-0014 l.357–384 (the choice, l.374 the recommendation, l.376–384 option 3's texts), l.283 (the answer), l.397 (the owner told); "Review" l.462 |
| Point 3, "not blocked when it arrives" | specification l.263; ADR-0014 l.125, l.196, l.281, l.315, l.343, l.407, l.411; "Review" l.463 |
| Point 4, a refused `exit_group`, shown with the bytes | ADR-0014 l.109–124 (the bytes at l.114–119, R11); specification l.265; "Review" l.464; observations, "R11" |
| Point 5, "(T1, Y1)" | specification l.252; ADR-0014 l.13, l.302, l.333; "Review" l.465 |
| Point 6, core files beyond SIGXFSZ | ADR-0014 l.420; "Review" l.466 |
| Point 7, section 5.3 and "Beyond the question" | ADR-0014 l.339 (the decision), l.418; "Review" l.467 |
| R110-GPT-1, the message capped, not promised | specification l.260–261; ADR-0014 l.310–311, l.335, l.343, l.192, l.407; "Review" l.468 |
| The text applied, every applied sentence quoted, R7 run | specification l.4–5, 252, 254, 260–261, 263–265; ADR-0014 l.298–323 and "Applying the texts" l.325–330 |
| The third step's tests | ADR-0014 l.345–355; below, "Next ready tasks" |

## Specification and ADR references
- `docs/specification/language-v0.1.md`: section 5.2 (every sentence), section 5.3, section 6.1 (O2's "if a signal ends the process"), section 6.3 (C13), the header.
- ADR-0005 T1, T4 and Validation; ADR-0010 C13; ADR-0011 "What the accepted text says" (C13's reading) and X4; ADR-0012 "Applying the texts" (the form followed for applying text).
- `compiler/codegen/x86_64/generate/runtime.rs` l.54–103 (the routine; the guardian agent cites l.82–101), `generate/function.rs` l.139–180 (the entries' `je`), `generate/mod.rs` l.81–96 (the alignment check is `#[cfg(test)]` only), `golden.rs` l.24–60. Read, not changed.
- Manual pages of this host (man-pages 6.17): seccomp(2), mmap(2), signal(7), F_SETOWN(2const).
- Pull request #110: comment 7857861867 (the guardian agent's seven points, with the coordinator's dispositions), review 6440995837 (ChatGPT's, R110-GPT-1 and the note), comment 7857197181 (the owner's answer on F4), comment 7857496592 (the reviewer agent on `dc8835c`), read with `gh api`.
- `PILLARS.md`; `GOVERNANCE.md` ("Delegated engineering authority"); `.claude/skills/vertex-rfc/SKILL.md`; `.claude/skills/vertex-task/SKILL.md`.

## Implementation and files changed
Second step:
- `docs/decisions/0014-trap-under-file-size-limit.md`: the status, date, reviewers, evidence and supersedes lines; "What stays outside any answer" (a filter, by call and action, with the bytes and R11; a signal not blocked when it arrives; the terminal's characters, R12; a process group as owner); option 1's change and undecided cases; option 2's fourth text; option 3's text; Y1's status, answer, reasons, what would change it, its three texts as amended, "Applying the texts", "How the texts are placed" (points 1, 3, 4, 5, 7 and R110-GPT-1), T1 as amended, the implementing step's tests; a new section, "Withdrawing 70 where option 3 keeps it: a choice"; what the owner is told; both limitation statements; "Beyond the question"; Follow-up; Consequences; Validation; "Review".
- `docs/specification/language-v0.1.md`: the header's two lines, the citation before section 5.2's list, item 1, two status sentences and three sentences on what is outside. Nothing else (`accept-checks.py`, and `cmp` against R7's copy).
- `docs/handoffs/evidence/VTX-028-accept-checks.py` (new, committed first as `86ce744`), `VTX-028-accept-runs.py` (new: R11 and R12), `VTX-028-apply-texts.py` (the final texts, option 3's texts, and option 2's citation), `VTX-028-observations.md` (appended).

First step (pull request #110): the record as Proposed, the drivers of R1 to R5 and R7 to R10, and their outputs condensed; this file's earlier revision describes them, and `git show f6abea0` has it.

## Decisions (accepted vs proposed)
Nothing is accepted by this change. Put forward for acceptance, by the first row:
- **Y1**: the trap blocks SIGPIPE and SIGXFSZ in its one `rt_sigprocmask` (R+220, `00` to `01`); section 5.2 cites "(T1, Y1)", says the status is 70 under a limit on file size and that the limit caps how much of the message can be written, and says what the guarantee does not cover: a signal not blocked when it arrives, SIGPIPE and SIGXFSZ before step 1 among them, and a filter on system calls acting on the trap's calls. T1 is amended to match, by this record.

Choices of mine a reviewer should question:
- **Point 2, the recommendation to keep Y1's treatment** of the signals a process arranges (SIGIO, SIGUSR1, SIGINT), against option 3's. I weigh option 3's 70 in arranged cases, which it cannot make unconditional (SIGKILL through the same route), below a user's interrupt, stop and SIGTERM over a stalled trap. A reviewer could hold that the first pillar wins outright, since option 3's status is strictly more often 70 and certain in the fifth row. The choice is not mine: the coordinator tells the owner which was made and that it is one. The record quotes option 3's texts for that case, and R7 applies them.
- **Blocking SIGIO alone, weighed and not put forward.** It costs no user control and keeps 70 for the fourth row's default signal; I left it out because it does not change the third text and draws the set's line through arranged signals.
- **Point 7, section 5.3 left without a sentence on signals.** My reason is that section 5.3 states no guarantee a signal could be read against. A reviewer may prefer the sentence for uniformity; it would be text outside section 5.2, beyond what Y1 was proposed to change.
- **Point 1 answered in the record, not the specification.** C13's cross-reference could be clarified in section 6.3, but section 6.3 is VTX-034's to change now, and Y1 was put forward as touching only section 5.2.
- **The status sentence as two sentences.** R110-GPT-1 asked to keep the status, cap the prefix and keep best effort. One sentence could not do that and say where the limit applies without becoming hard to read.
- **"Acts on the trap's calls" over-covers**: a filter that refuses only `write` still gives 70 (R11). The words leave that case unspecified, as the limitation statement already did, rather than list filter actions by call.
- **"Not blocked when it arrives"** rather than the guardian agent's "has not blocked": it says when, and covers a signal the parent left blocked.

## Exact test commands and observed results
Every run of a program went through `orchestration/capped` of the worktree, written `capped`; `E` is a scratch folder; `B` is `vertex-evidence/VTX-028/bin`. Each driver is in `docs/handoffs/evidence/` under its `VTX-028-` name.
- **The expected results, before any text changed**: `accept-checks.py` written and run on `f6abea0`'s texts (`python3 -I accept-checks.py <spec at f6abea0> <spec> <record> <handoff>`): 41 checks, 32 failed, 9 passed (checks that hold before and after). Committed as `86ce744` before any text changed.
- **The programs**: `capped $B/vertex build trap.vtx -o $E/trap` and `… overflow.vtx -o $E/overflow`, exit 0. `trap` equals `$B/trap` (`cmp`; SHA-256 `5ec136d8…`), `overflow` is 630 bytes (`5a5c8392…`), and their last 225 bytes are the same. The compiler is the same at `576d2f4` and `f6abea0` (`git diff --stat 576d2f4 f6abea0 -- compiler/ tools/`, empty).
- **The bytes**: `objdump -D -b binary -m i386:x86-64 --start-address=451 --stop-address=481 $E/trap`: `0f 05` syscall at R+141, then `76 65` `jbe 0x240` (R+246), past the 555-byte file.
- **R11**: `capped /usr/bin/python3 -I accept-runs.py seccomp real-by-zero=$E/trap real-overflow=$E/overflow`: no filter, 70 and the message; `exit_group` answered EPERM, killed by SIGSEGV (139) after the whole message; `write` answered EPERM, 70 and nothing; `rt_sigprocmask` answered EPERM with the reader gone, killed by SIGPIPE (141); `write` answered KILL_PROCESS or TRAP, killed by SIGSYS (159). The same for both traps. `capped strace -f -qq -e trace=execve,rt_sigprocmask,write,exit_group,prctl python3 -I accept-runs.py seccomp real-by-zero=$E/trap`: `exit_group(70) = -1 EPERM`, then `SIGSEGV {si_code=SEGV_MAPERR, si_addr=0xffffffffffffffff}`. `capped /usr/bin/python3 -I accept-runs.py fault …`: RIP at R+246 (file offsets 576 of 555 and 651 of 630), RAX `0xffffffffffffffff`, ZF 1, CF 0, for both. `ps` afterwards: no program left running.
- **R12**: `capped /usr/bin/python3 -I accept-runs.py ttychars`: INTR 3, QUIT 28, SUSP 26; none in either message.
- **R7 again**: `python3 -I apply-texts.py <spec at f6abea0> <record> y1|option3|option2 <copy>`: each new text the record's quoted line, each old text and anchor once; diffs of 13, 13 and 12 lines. `cmp <y1 copy> docs/specification/language-v0.1.md`: identical.
- **The checks after the texts changed**: `accept-checks.py` on this revision: 42 checks, 0 failed. One check was corrected after its first run on the changed texts, and one added: it compared the specification's title section whole, which holds the header, so the header's intended change failed "nothing changes outside the header and section 5.2". The correction and its reason are in the script.
- **`orchestration/checks.sh`** is run once, on this revision's head, with `PATH=/usr/bin:$PATH` because this host's `python3` is an asdf shim that fails. Its log is kept outside the repository, and its lines are reported to the coordinator; a handoff cannot hold the output of a run on the commit that adds it. Its `target/` is removed afterwards by its absolute path.

Expectations written before the code or the run they test:
- every check of `accept-checks.py`, before any text changed (`86ce744`);
- R11's outcomes for each filter and call, and R12's characters, in `accept-runs.py`'s description, before either ran: all as expected, SIGSEGV included, from the bytes and the entries' `je`;
- the `fault` experiment's RIP, RAX and flags, written after the first R11 run showed SIGSEGV at address -1 and before `fault` ran: as expected.

## Skipped tests and why
- **No code**, so no unit, mutation or second computation of code: they belong to the third step, after Y1's acceptance.
- **Not run for R11**: the filter actions `SECCOMP_RET_KILL_THREAD`, `SECCOMP_RET_TRACE`, `SECCOMP_RET_USER_NOTIF` and `SECCOMP_RET_LOG`; a refused `exit_group` in a program built with the alignment check, which is `#[cfg(test)]` only and puts the alignment entry after the call; any core file, since `RLIMIT_CORE` was 0 and none was looked for.
- **Not run**: a reader that names its own process group as owner (F_SETOWN(2const), knowledge); a SIGPIPE or SIGXFSZ sent in the instructions before step 1, a window of a few instructions; signals of the "Core" action other than SIGSEGV, SIGSYS and SIGXFSZ ending a trap.
- **Not done**: the third step's tests, which ChatGPT's note asks for; they are written as what that step owes.
- Everything else as in the first step: one kernel, 7.0.0-48-generic; the kernel's source not read.

## Correctness/security review notes
- R11's filter is installed in the forked child after `PR_SET_NO_NEW_PRIVS`, just before `execve`, and affects only that child and the program it becomes. It kills on any architecture but x86-64 and allows every call but the one named.
- `fault` traces its own child (PTRACE_TRACEME) and kills it after reading the registers.
- The evidence in the repository names the evidence folder as `<evidence>`, not by its absolute path; the scripts take every path as an argument.

## Known limitations and outstanding questions
- **Point 2 is a choice**, recommended and not made: the coordinator tells the owner which was made and that it is one.
- **Findings outside this task's paths, reported and not changed**:
  - ADR-0005's T1 still names SIGPIPE alone. By design: Y1 amends T1 by this record, and ADR-0005 is not edited, as ADR-0011 and ADR-0012 left the records they amended.
  - `compiler/codegen/x86_64/generate/runtime.rs` (its documentation l.47, "blocks SIGPIPE") and `compiler/codegen/x86_64/mod.rs` say SIGPIPE alone. They change in the third step, which has them in its paths.
- **The pull request's number** is not known to me; the record names it as the pull request of VTX-028's second step, branch `docs/VTX-028-accept-y1`. The coordinator may add the number.
- **The header lines**: Y1's acceptance and VTX-034's both change the specification's header, so they merge one at a time.
- **Beyond the question** (ADR-0014): the compiler ended by a signal raised through an owner on the other end; a signal and the status of a program that does not trap, and of the compiler; the compiler stopped under TOSTOP; core files.

## Review findings and resolution
Each finding was a claim I checked before acting on it. ADR-0014's lines are of this revision.

| Finding | Checked | Answered in |
| --- | --- | --- |
| Point 1 (guardian agent, `dc8835c`): say that Y1 narrows nothing C13 promises | Confirmed: the record only implied it | ADR-0014 l.338; l.417; "Review" l.461; `accept-checks.py` (section 6.3 unchanged) |
| Point 2: "only literally" holds for SIGKILL and SIGSTOP; for SIGIO, SIGUSR1 and SIGINT option 3 keeps 70, and withdrawing it is a choice the owner is told | Confirmed against R4 and R8; R12 run | ADR-0014 l.357–384; l.283; l.396–397; Follow-up l.425; "Review" l.462 |
| Point 3: "a signal the trap does not block" promises 70 against a signal before step 1 | Confirmed | specification l.263; ADR-0014 l.125, l.196, l.281, l.315, l.343, l.407, l.411; "Review" l.463 |
| Point 4: "which the routine ignores" is false of a refused `exit_group`; the specification sentence should say "acts on the trap's calls" | Confirmed with the generated bytes and R11 (SIGSEGV at R+246) | ADR-0014 l.109–124; specification l.265; ADR-0014 l.317, l.398, l.434; "Review" l.464 |
| Point 5: the list still cites "(T1)" alone | Confirmed; the only citation of T1 in the specification (`grep`) | specification l.252; ADR-0014 l.302, l.333; "Review" l.465 |
| Point 6: "With Y1 the case no longer arises" holds for SIGXFSZ only | Confirmed against signal(7) and seccomp(2) | ADR-0014 l.420; "Review" l.466 |
| Point 7: section 5.2 alone says a signal leaves the status unspecified; "Beyond the question" names only section 6.3 | Confirmed | ADR-0014 l.339 (section 5.3 needs no sentence), l.418; "Review" l.467 |
| R110-GPT-1 (ChatGPT, `dc8835c`): "the part before the limit appears" promises the message's length | Confirmed | specification l.260–261; ADR-0014 l.310–311, l.335, l.343, l.192, l.396, l.407; "Review" l.468 |
| ChatGPT's note: the third step's tests at, below and past the limit, both messages, regressions apart from controls | Taken as the third step's | ADR-0014 l.345–355; "Next ready tasks" below |

The first step's findings, F1 to F5 and G1 to G3, and their resolutions, are in ADR-0014's "Review" and in this file at `f6abea0`.

## Next ready tasks and blockers
- **This pull request**: a specification guardian's report of exactly what changes for a user, a reviewer agent's approval of its exact head, and the owner told, who may overrule it, with point 2's choice named as a choice. It does not merge in the same window as VTX-034's acceptance.
- **What the third step owes**, after the acceptance merges, tests first (ADR-0014, "What the implementing step does"): tests of the generated program, for both trap messages, with standard error a regular file at, below and past the limit, and a guard that the test process does not ignore or block SIGXFSZ. Regressions, which fail on today's routine and pass on Y1's, kept apart from controls, which pass on both:
  - regressions, SIGXFSZ at its default: the write starting at the limit (a limit of 0 on an empty file, and appending at the limit) and past it (appending to a file longer than the limit): status 70, the file unchanged;
  - controls: the limit inside the message, status 70 and the file a prefix of the message no longer than the limit; no limit, the whole message; each regression's conditions with SIGXFSZ ignored or blocked by the parent, status 70; and the program without the mask, at the limit, ended by SIGXFSZ, which shows the conditions are real.

  Each regression shown to fail without the change, each control to pass with and without it; the golden bytes and every test that fixes them changed in the same commit; a mutation check with `orchestration/mutate.py`; a second computation of the routine's bytes or behaviour.
- **Blocker for the code**: Y1's acceptance. The smallest decision that unblocks it: accept Y1 by the first row, with Y1's or option 3's treatment of the arranged signals, or refuse it with the reason.
- VTX-011 waits for this task.

## Owner approval if applicable
Not given and not needed for this change to be reviewed. Y1 is of the first row: the owner is told when it is accepted, and may overrule it. The owner is told, too, that withdrawing 70 for SIGIO, SIGUSR1 and SIGINT is a choice, Y1's, and which treatment was chosen.
