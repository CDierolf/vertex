# Engineering handoff — VTX-028, a trap under a limit on file size: decision record, and Y1 put forward for acceptance

Task ID: VTX-028
Primary: Claude (implementer agent)
Reviewer: Claude agents' reviews, same-vendor and not independent ones, and ChatGPT's at `dc8835c`.
- First step, pull request #110, merged as `f6abea0` from the head `dc8835c`, with ADR-0014 Proposed. A Claude reviewer agent approved `c7a23d9` (nonblocking F1 to F5), `cacdc70` (nonblocking G1 to G3) and `dc8835c` (no new findings, comment 7857496592). At `dc8835c` a Claude specification guardian agent found the merge as Proposed ROUTINE and listed seven points the acceptance owes (comment 7857861867), and ChatGPT approved the merge as Proposed only, with the nonblocking R110-GPT-1 and a note on the implementing step's tests (review 6440995837).
- Second step, this one, pull request #111. At `f955397` (`261a313` with the coordinator's board commit) a fresh Claude reviewer agent approved with nonblocking suggestions, R111-1 and R111-2 (comment 7915294463), and a Claude specification guardian agent found it of the first row, with points to fix before the merge (comment 7915302775). This revision answers both; no reviewer and no guardian has reported on it yet.

Branch: `docs/VTX-028-accept-y1` (the first step's was `docs/VTX-028-adr-0014`).
Base SHA: `f6abea0` (`main`, after pull request #110).
Head SHA: the commit that adds this revision of the handoff. Before it on the branch: `86ce744`, the expected results as checks over the texts, committed before any text changed; `9ec5d58` and `261a313`, the first revision; the coordinator's board commit, giving `f955397`; and `7077b0a`, the checks extended for the reports on `f955397`, committed before the texts changed again. The coordinator records the head in the board.
Status: second step, for review again. Y1 is put forward for acceptance by the first row, with its text applied to section 5.2 and the header, with the guardian agent's seven points on `dc8835c` and R110-GPT-1 answered, and with R111-1, R111-2 and the guardian agent's points on `f955397` answered. It is accepted, and in force, only once this pull request merges. No code.

## Scope and acceptance criteria
The board's acceptance of VTX-028 (quoted in part):

> The acceptance, with any specification text, merges in its own pull request before any code is written; an answer that changes section 5.2's text or T1 is of the first row of that skill's table, so the owner is told and may overrule it. Then code generation changes, tests first, only if the accepted answer needs it […]

This change is the second step, as the coordinator's brief (`vertex-evidence/coordinator/brief-VTX-028-accept.md`) asks: Y1 put forward for acceptance, its text applied to the specification as accepted text requires, each of the guardian agent's seven points and R110-GPT-1 answered in the record or the text with its evidence, and what the third step owes. This revision adds what the coordinator's dispositions on pull request #111 ask: R111-1, R111-2 and the guardian agent's points on `f955397`, in one new head.
- **What it writes.** `docs/decisions/0014-trap-under-file-size-limit.md`; `docs/specification/language-v0.1.md` (the header's two lines and section 5.2); this handoff; `docs/handoffs/evidence/VTX-028-accept-checks.py` and `VTX-028-accept-runs.py` (new), `VTX-028-apply-texts.py` (brought up to the final texts) and `VTX-028-observations.md` (R11, R12, R7 again and the checks, appended).
- **What it does not write.** No code, no file under `compiler/`, nothing on the board, and not ADR-0005, whose T1 Y1 amends by this record ("ADR-0005 T1, as Y1 amends it"); a pointer there is a follow-up outside these paths.
- **The brief's items, and where each is answered** (record lines of this revision):

| Item | Answered in |
| --- | --- |
| Point 1, Y1 narrows nothing C13 promises, and why | ADR-0014 l.342; "Review" l.478 |
| Point 2, SIGIO, SIGUSR1 and SIGINT: the choice, its cost, a recommendation | ADR-0014 l.363–401 (l.367 the wait, not a withdrawal; l.380–387 the middle mask; l.389 the recommendation; l.391–401 option 3's texts), l.287 (the answer), l.412 (the owner told); "Review" l.479, l.489, l.493 |
| Point 3, "not blocked when it arrives" | specification l.263; ADR-0014 l.125, l.196, l.285, l.319, l.347, l.423, l.427; "Review" l.480 |
| Point 4, a refused `exit_group`, shown with the bytes | ADR-0014 l.109–124 (the bytes at l.114–119, R11; l.124 the filter's actions); specification l.265; "Review" l.481, l.491; observations, "R11" |
| Point 5, "(T1, Y1)" | specification l.252; ADR-0014 l.13, l.306, l.337; "Review" l.482 |
| Point 6, core files beyond SIGXFSZ | ADR-0014 l.436; "Review" l.483 |
| Point 7, section 5.3 and "Beyond the question" | ADR-0014 l.343 (the decision and its reasons), l.434; "Review" l.484, l.492 |
| R110-GPT-1, the message capped, not promised | specification l.260–261; ADR-0014 l.314–315, l.339, l.347, l.192, l.410, l.423; "Review" l.485 |
| The text applied, every applied sentence quoted, R7 run | specification l.4–5, 252, 254, 260–261, 263–265; ADR-0014 l.302–327 and "Applying the texts" l.329–334 |
| The third step's tests | ADR-0014 l.351–361; below, "Next ready tasks" |

## Specification and ADR references
- `docs/specification/language-v0.1.md`: section 5.2 (every sentence), section 5.3, section 6.1 (O2's "if a signal ends the process"), section 6.3 (C13), the header.
- ADR-0005 T1, T4 and Validation; ADR-0010 C13; ADR-0011 "What the accepted text says" (C13's reading, and "today's command departs from it") and X4, and the pointer pull request #104 (`e612d55`) added to it; ADR-0012 "Between acceptance and the fix" and "Applying the texts" (the form followed for applying text).
- `compiler/codegen/x86_64/generate/runtime.rs` l.54–103 (the routine; the guardian agent cites l.82–101), `generate/function.rs` l.139–180 (the entries' `je`), `generate/mod.rs` l.81–96 (the alignment check is `#[cfg(test)]` only), `golden.rs` l.24–60. Read, not changed.
- Manual pages of this host (man-pages 6.17): seccomp(2), seccomp_unotify(2), mmap(2), signal(7), F_SETOWN(2const).
- Pull request #110: comment 7857861867 (the guardian agent's seven points, with the coordinator's dispositions), review 6440995837 (ChatGPT's, R110-GPT-1 and the note), comment 7857197181 (the owner's answer on F4), comment 7857496592 (the reviewer agent on `dc8835c`), read with `gh api`.
- Pull request #111: comment 7915294463 (the reviewer agent on `f955397`, R111-1 and R111-2, with the coordinator's dispositions) and comment 7915302775 (the guardian agent on `f955397`, with the coordinator's dispositions), read with `gh api`.
- `PILLARS.md`; `GOVERNANCE.md` ("Delegated engineering authority"); `.claude/skills/vertex-rfc/SKILL.md`; `.claude/skills/vertex-task/SKILL.md`.

## Implementation and files changed
Second step:
- `docs/decisions/0014-trap-under-file-size-limit.md`: the status, date, reviewers, evidence and supersedes lines; "What stays outside any answer" (a filter, by call and action, with the bytes and R11, and which actions leave the calls executed; a signal not blocked when it arrives; the terminal's characters, R12; a process group as owner); option 1's change and undecided cases; option 2's fourth text, quoted in full; option 3's text; Y1's status, answer, reasons, what would change it, its three texts as amended, "Applying the texts", "How the texts are placed" (points 1, 3, 4, 5, 7 and R110-GPT-1), T1 as amended, "Between acceptance and the implementing step", the implementing step's tests; a new section, "Withdrawing 70 where option 3 keeps it: a choice", with the middle mask weighed; what the owner is told; both limitation statements; "Beyond the question"; Follow-up, with a pointer at ADR-0005 T1 as item 5; Consequences; Validation; "Review".
- `docs/specification/language-v0.1.md`: the header's two lines, the citation before section 5.2's list, item 1, two status sentences and three sentences on what is outside. Nothing else (`accept-checks.py`, and `cmp` against R7's copy).
- `docs/handoffs/evidence/VTX-028-accept-checks.py` (new, committed first as `86ce744`, extended as `7077b0a`), `VTX-028-accept-runs.py` (new: R11 and R12), `VTX-028-apply-texts.py` (the final texts, option 3's texts, and option 2's own third text), `VTX-028-observations.md` (appended).

First step (pull request #110): the record as Proposed, the drivers of R1 to R5 and R7 to R10, and their outputs condensed; this file's earlier revision describes them, and `git show f6abea0` has it.

## Decisions (accepted vs proposed)
Nothing is accepted by this change. Put forward for acceptance, by the first row:
- **Y1**: the trap blocks SIGPIPE and SIGXFSZ in its one `rt_sigprocmask` (R+220, `00` to `01`); section 5.2 cites "(T1, Y1)", says the status is 70 under a limit on file size and that the limit caps how much of the message can be written, and says what the guarantee does not cover: a signal not blocked when it arrives, SIGPIPE and SIGXFSZ before step 1 among them, and a filter on system calls that keeps one of the trap's calls from being executed, or ends or signals the process at one of them. T1 is amended to match, by this record.

Choices of mine a reviewer should question:
- **Point 2, the recommendation to keep Y1's treatment**, now given per signal (R111-1). For SIGIO and SIGUSR1, the fourth row, the process that arranged the signal can end the program through the same route with SIGKILL, so option 3 and the middle mask narrow that case without removing it. For SIGINT, the fifth row, that reason does not hold: the case needs the terminal's INTR character set to a byte of the message (R12), option 3 closes it fully (R8, 300 of 300), and I weigh it below every user's interrupt, stop and SIGTERM over a stalled trap. A reviewer could hold that the first pillar wins outright. The choice is not mine: the coordinator tells the owner which was made and that it is one. The record quotes option 3's texts, and R7 applies them.
- **The middle mask, weighed and not put forward.** It keeps 70 for SIGIO and SIGUSR1 at no cost to the interrupt, stop, SIGTERM or TOSTOP, so it is closer than option 3. I left it out because it removes neither route from the third text, leaves SIGINT by the fifth row open, takes away the end a timer or SIGXCPU gives a stalled trap today, and brings a list of eight exemptions, each a judgement, that section 5.2 must name and later runtimes keep. Its texts are described, not written, and it was not run. The recommendation held after weighing it; it is a judgement on the same facts the owner is told.
- **Blocking SIGIO alone, weighed and not put forward.** It costs no user control and keeps 70 for the fourth row's default signal; I left it out because it does not change the third text and draws the set's line through arranged signals.
- **The filter sentence's words differ from those the guardian agent proposed.** The guardian agent and the coordinator's disposition proposed "makes one of the trap's calls fail, or ends or signals the process at one of them". I wrote "keeps one of the trap's calls from being executed, or ends or signals the process at one of them", because seccomp_unotify(2) lets a supervisor answer a call with a spoofed success that the kernel does not execute: a spoofed success of `rt_sigprocmask` leaves SIGXFSZ unblocked, and the proposed words would then promise 70 where the program is ended by SIGXFSZ. Read from the manual page, not run. Both wordings leave out ALLOW, LOG and a supervisor's CONTINUE. The coordinator may prefer the proposed words; then the spoofed success is a case the text promises and no routine keeps.
- **The filter sentence still over-covers**: a filter that refuses only `write` keeps a call from being executed and still gives 70 (R11). The words leave that case unspecified, as the limitation statement does, rather than list filter actions by call.
- **Point 7, section 5.3 left without a sentence on signals.** The first reason I gave, that section 5.3 states no guarantee, was wrong: it states the result modulo 256. The conclusion now rests on three reasons: Y1 changes no word of section 5.3, so the case predates Y1 and Y1 does not widen it; the same question is open for section 6.3, which VTX-034 is changing now, and is better answered once for both; and a reading that binds the status against SIGKILL cannot be the text's. A reviewer may prefer the sentence now; it would be text outside section 5.2, beyond what Y1 was proposed to change.
- **Point 1 answered in the record, not the specification.** C13's cross-reference could be clarified in section 6.3, but section 6.3 is VTX-034's to change now, and Y1 was put forward as touching only section 5.2.
- **The status sentence as two sentences.** R110-GPT-1 asked to keep the status, cap the prefix and keep best effort. One sentence could not do that and say where the limit applies without becoming hard to read.
- **"Not blocked when it arrives"** rather than the guardian agent's "has not blocked": it says when, and covers a signal the parent left blocked.

## Exact test commands and observed results
Every run of a program went through `orchestration/capped` of the worktree, written `capped`; `E` is a scratch folder; `B` is `vertex-evidence/VTX-028/bin`. Each driver is in `docs/handoffs/evidence/` under its `VTX-028-` name.
- **The expected results, before any text changed**: `accept-checks.py` written and run on `f6abea0`'s texts (`python3 -I accept-checks.py <spec at f6abea0> <spec> <record> <handoff>`): 41 checks, 32 failed, 9 passed (checks that hold before and after). Committed as `86ce744` before any text changed.
- **The expected results for the reports on `f955397`, before the texts changed again**: `accept-checks.py` extended and run on `f955397`'s texts: 59 checks, 17 failed, each a check of a fix owed (R111-1, R111-2, the filter sentence, section 5.3's reason, the wait not a withdrawal, the middle mask, the departure until the third step, the handoff's sentence on ADR-0011). Committed as `7077b0a` before the texts changed.
- **R111-2 reproduced**: `f955397`'s `apply-texts.py` and record, `option2`: the copy's section 5.2 holds both "1. blocks SIGPIPE with `rt_sigprocmask`" and "SIGPIPE and SIGXFSZ among them when they arrive before step 1".
- **The programs**: `capped $B/vertex build trap.vtx -o $E/trap` and `… overflow.vtx -o $E/overflow`, exit 0. `trap` equals `$B/trap` (`cmp`; SHA-256 `5ec136d8…`), `overflow` is 630 bytes (`5a5c8392…`), and their last 225 bytes are the same. The compiler is the same at `576d2f4` and `f6abea0` (`git diff --stat 576d2f4 f6abea0 -- compiler/ tools/`, empty).
- **The bytes**: `objdump -D -b binary -m i386:x86-64 --start-address=451 --stop-address=481 $E/trap`: `0f 05` syscall at R+141, then `76 65` `jbe 0x240` (R+246), past the 555-byte file.
- **R11**: `capped /usr/bin/python3 -I accept-runs.py seccomp real-by-zero=$E/trap real-overflow=$E/overflow`: no filter, 70 and the message; `exit_group` answered EPERM, killed by SIGSEGV (139) after the whole message; `write` answered EPERM, 70 and nothing; `rt_sigprocmask` answered EPERM with the reader gone, killed by SIGPIPE (141); `write` answered KILL_PROCESS or TRAP, killed by SIGSYS (159). The same for both traps. `capped strace -f -qq -e trace=execve,rt_sigprocmask,write,exit_group,prctl python3 -I accept-runs.py seccomp real-by-zero=$E/trap`: `exit_group(70) = -1 EPERM`, then `SIGSEGV {si_code=SEGV_MAPERR, si_addr=0xffffffffffffffff}`. `capped /usr/bin/python3 -I accept-runs.py fault …`: RIP at R+246 (file offsets 576 of 555 and 651 of 630), RAX `0xffffffffffffffff`, ZF 1, CF 0, for both. `ps` afterwards: no program left running.
- **R12**: `capped /usr/bin/python3 -I accept-runs.py ttychars`: INTR 3, QUIT 28, SUSP 26; none in either message.
- **R7 again, on this revision**: `python3 -I apply-texts.py <spec at f6abea0> <record> y1|option3|option2 <copy>`: each new text the record's quoted line, each old text and anchor once; diffs of 13, 13 and 12 lines. `cmp <y1 copy> docs/specification/language-v0.1.md`: identical. Option 2's copy says SIGPIPE alone in item 1 and in its third text.
- **The checks after the texts changed**: `accept-checks.py` on this revision: 59 checks, 0 failed. In the first revision one check was corrected after its first run on the changed texts, and one added: it compared the specification's title section whole, which holds the header, so the header's intended change failed "nothing changes outside the header and section 5.2". The correction and its reason are in the script. No check was changed after `7077b0a`. On its first run on this revision one check failed: it looks for "not a withdrawal", and the bullet then opened "Not a withdrawal". The bullet was reworded ("which is not a withdrawal"), not the check.
- **`orchestration/checks.sh`** is run once, on this revision's head, with `PATH=/usr/bin:$PATH` because this host's `python3` is an asdf shim that fails. Its log is kept outside the repository, and its lines are reported to the coordinator; a handoff cannot hold the output of a run on the commit that adds it. Its `target/` is removed afterwards by its absolute path.

Expectations written before the code or the run they test:
- every check of `accept-checks.py`, before any text changed (`86ce744`), and the checks for the reports on `f955397`, before the texts changed again (`7077b0a`);
- R11's outcomes for each filter and call, and R12's characters, in `accept-runs.py`'s description, before either ran: all as expected, SIGSEGV included, from the bytes and the entries' `je`;
- the `fault` experiment's RIP, RAX and flags, written after the first R11 run showed SIGSEGV at address -1 and before `fault` ran: as expected.

## Skipped tests and why
- **No code**, so no unit, mutation or second computation of code: they belong to the third step, after Y1's acceptance.
- **Not run for R11**: the filter actions `SECCOMP_RET_KILL_THREAD`, `SECCOMP_RET_TRACE`, `SECCOMP_RET_USER_NOTIF` and `SECCOMP_RET_LOG`; a spoofed success from a supervisor, which the filter sentence's words rest on (seccomp_unotify(2), read only); a refused `exit_group` in a program built with the alignment check, which is `#[cfg(test)]` only and puts the alignment entry after the call; any core file, since `RLIMIT_CORE` was 0 and none was looked for.
- **Not run**: the middle mask, on any case; a reader that names its own process group as owner (F_SETOWN(2const), knowledge); a SIGPIPE or SIGXFSZ sent in the instructions before step 1, a window of a few instructions; signals of the "Core" action other than SIGSEGV, SIGSYS and SIGXFSZ ending a trap.
- **Not done**: the third step's tests, which ChatGPT's note asks for; they are written as what that step owes.
- Everything else as in the first step: one kernel, 7.0.0-48-generic; the kernel's source not read.

## Correctness/security review notes
- R11's filter is installed in the forked child after `PR_SET_NO_NEW_PRIVS`, just before `execve`, and affects only that child and the program it becomes. It kills on any architecture but x86-64 and allows every call but the one named.
- `fault` traces its own child (PTRACE_TRACEME) and kills it after reading the registers.
- The evidence in the repository names the evidence folder as `<evidence>`, not by its absolute path; the scripts take every path as an argument.

## Known limitations and outstanding questions
- **Point 2 is a choice**, recommended and not made: the coordinator tells the owner which was made and that it is one, and that the middle mask was weighed.
- **Until the third step merges**, the output of `vertex build` departs from section 5.2's step 1 once Y1 is accepted: 153 under a limit on file size where the text then says 70. The record says so ("Between acceptance and the implementing step"), as ADR-0012 did of the command before its fix ("Between acceptance and the fix") and ADR-0011 of the command's departure from C13.
- **Findings outside this task's paths, reported and not changed**:
  - ADR-0005's T1 still names SIGPIPE alone. Y1 amends T1 by this record, and ADR-0005 is not edited in this task. The record's amended T1 is the only place that says so until a pointer is added. The first revision of this file said ADR-0011 and ADR-0012 left the records they amended unedited; that was false: pull request #104 (`e612d55`) added to ADR-0011 a pointer to ADR-0012's W4, which amends X3. **Follow-up for the coordinator**: a pointer at ADR-0005 T1 to ADR-0014, once Y1 is accepted, in a change whose paths include ADR-0005 (ADR-0014, Follow-up 5).
  - `compiler/codegen/x86_64/generate/runtime.rs` (its documentation l.47, "blocks SIGPIPE") and `compiler/codegen/x86_64/mod.rs` say SIGPIPE alone. They change in the third step, which has them in its paths.
- **Pull request #90**, which awaits the owner, would make the first row need the other vendor's review. If it merges before this one, the record's header and status no longer state the procedure that accepts Y1, and the guardian agent's verdict becomes the owner's decision. The coordinator's disposition covers it; nothing here changes for it.
- **The header lines**: Y1's acceptance and VTX-034's both change the specification's header, so they merge one at a time.
- **Beyond the question** (ADR-0014): the compiler ended by a signal raised through an owner on the other end; a signal and the status of a program that does not trap, and of the compiler; the compiler stopped under TOSTOP; core files.

## Review findings and resolution
Each finding was a claim I checked before acting on it. ADR-0014's lines are of this revision.

| Finding | Checked | Answered in |
| --- | --- | --- |
| Point 1 (guardian agent, `dc8835c`): say that Y1 narrows nothing C13 promises | Confirmed: the record only implied it | ADR-0014 l.342; l.433; "Review" l.478; `accept-checks.py` (section 6.3 unchanged) |
| Point 2: "only literally" holds for SIGKILL and SIGSTOP; for SIGIO, SIGUSR1 and SIGINT option 3 keeps 70, and withdrawing it is a choice the owner is told | Confirmed against R4 and R8; R12 run | ADR-0014 l.363–401; l.287; l.411–412; Follow-up l.441; "Review" l.479 |
| Point 3: "a signal the trap does not block" promises 70 against a signal before step 1 | Confirmed | specification l.263; ADR-0014 l.125, l.196, l.285, l.319, l.347, l.423, l.427; "Review" l.480 |
| Point 4: "which the routine ignores" is false of a refused `exit_group` | Confirmed with the generated bytes and R11 (SIGSEGV at R+246) | ADR-0014 l.109–124; specification l.265; ADR-0014 l.321, l.414, l.451; "Review" l.481 |
| Point 5: the list still cites "(T1)" alone | Confirmed; the only citation of T1 in the specification (`grep`) | specification l.252; ADR-0014 l.306, l.337; "Review" l.482 |
| Point 6: "With Y1 the case no longer arises" holds for SIGXFSZ only | Confirmed against signal(7) and seccomp(2) | ADR-0014 l.436; "Review" l.483 |
| Point 7: section 5.2 alone says a signal leaves the status unspecified; "Beyond the question" names only section 6.3 | Confirmed | ADR-0014 l.343, l.434; "Review" l.484 |
| R110-GPT-1 (ChatGPT, `dc8835c`): "the part before the limit appears" promises the message's length | Confirmed | specification l.260–261; ADR-0014 l.314–315, l.339, l.347, l.192, l.410, l.423; "Review" l.485 |
| ChatGPT's note: the third step's tests at, below and past the limit, both messages, regressions apart from controls | Taken as the third step's | ADR-0014 l.351–361; "Next ready tasks" below |
| R111-1 (reviewer agent, `f955397`): the recommendation gives the SIGKILL reason for SIGINT, which the fifth row's terminal cannot send | Confirmed against l.366 (the fifth row), R8 and termios(3) | ADR-0014 l.389 (the reason per signal), l.372; this file, "Decisions"; "Review" l.489 |
| R111-2: option 2's fourth text replaces a "(Y1)" its first sentence lacks, and keeps SIGXFSZ in a sentence that implies it is blocked | Reproduced with `f955397`'s driver and record (`option2`) | ADR-0014 l.233–237; `apply-texts.py` (`OUTSIDE_OPTION2`); R7's option 2 copy; "Review" l.490 |
| Guardian agent, `f955397`, l.265: "acts on the trap's calls" reaches ALLOW and LOG | Confirmed against seccomp(2); seccomp_unotify(2) read for a spoofed success | specification l.265; ADR-0014 l.124, l.196, l.237, l.285, l.321, l.340, l.347, l.399, l.423, l.427; "Review" l.491 |
| Guardian agent, l.339: section 5.3 does state a status, the result modulo 256 | Confirmed | ADR-0014 l.343, l.434; "Review" l.492 |
| Guardian agent, point 2: the wait is not a withdrawal; the middle mask is not weighed | Both confirmed; the mask's bytes computed, not run | ADR-0014 l.367, l.369, l.380–387, l.389, l.412; "Review" l.493 |
| Guardian agent, section 6: the departure until the third step is not recorded; this file's sentence on ADR-0011 is false | Both confirmed; `git show e612d55` changes ADR-0011 by a pointer | ADR-0014 l.349, l.413, l.444; this file, "Known limitations"; "Review" l.494 |
| Guardian agent, section 7: pull request #90 | Outside this task's paths | this file, "Known limitations"; "Review" l.495 |

The first step's findings, F1 to F5 and G1 to G3, and their resolutions, are in ADR-0014's "Review" and in this file at `f6abea0`.

## Next ready tasks and blockers
- **This pull request**: a specification guardian's report of exactly what changes for a user, a reviewer agent's approval of its exact head, and the owner told, who may overrule it, with point 2's choice named as a choice. It does not merge in the same window as VTX-034's acceptance.
- **What the third step owes**, after the acceptance merges, tests first (ADR-0014, "What the implementing step does"): tests of the generated program, for both trap messages, with standard error a regular file at, below and past the limit, and a guard that the test process does not ignore or block SIGXFSZ. Regressions, which fail on today's routine and pass on Y1's, kept apart from controls, which pass on both:
  - regressions, SIGXFSZ at its default: the write starting at the limit (a limit of 0 on an empty file, and appending at the limit) and past it (appending to a file longer than the limit): status 70, the file unchanged;
  - controls: the limit inside the message, status 70 and the file a prefix of the message no longer than the limit; no limit, the whole message; each regression's conditions with SIGXFSZ ignored or blocked by the parent, status 70; and the program without the mask, at the limit, ended by SIGXFSZ, which shows the conditions are real.

  Each regression shown to fail without the change, each control to pass with and without it; the golden bytes and every test that fixes them changed in the same commit; a mutation check with `orchestration/mutate.py`; a second computation of the routine's bytes or behaviour.
- **A pointer at ADR-0005 T1** to ADR-0014, once Y1 is accepted, outside this task's paths (ADR-0014, Follow-up 5).
- **Blocker for the code**: Y1's acceptance. The smallest decision that unblocks it: accept Y1 by the first row, with Y1's, option 3's or the middle mask's treatment of the arranged signals, or refuse it with the reason.
- VTX-011 waits for this task.

## Owner approval if applicable
Not given and not needed for this change to be reviewed. Y1 is of the first row: the owner is told when it is accepted, and may overrule it. The owner is told, too, that withdrawing 70 for SIGIO, SIGUSR1 and SIGINT is a choice, Y1's, which treatment was chosen, that the middle mask was weighed, and that the output of `vertex build` departs from section 5.2 until the third step merges.
