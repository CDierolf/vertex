# Engineering handoff — VTX-028, a trap under a limit on file size: decision record

Task ID: VTX-028
Primary: Claude (implementer agent)
Reviewer: at `c7a23d9`, a Claude reviewer agent approved pull request #110 to merge as Proposed, with nonblocking suggestions F1 to F5; at `cacdc70` the same agent approved again, with nonblocking suggestions G1 to G3. Those are same-vendor agent reviews, not independent ones. No reviewer has reported on this revision, and no specification guardian has reported yet.
Branch: `docs/VTX-028-adr-0014`
Base SHA: `576d2f4` (`main`, after pull requests #107 and #108).
Head SHA: the commit that answers the second review (G1 to G3). Before it on the branch are `f724212` (the evidence), `62fe511` (the record), `1c78d55` (the texts applied to a copy), `549ef7a` (this handoff), `c7a23d9` (the coordinator's board commit), `93c7795` (the answer to the review of `c7a23d9`, F1 to F5), `47ebe67` and `d74ea86` (the owner's answer on F4), and `cacdc70` (the coordinator's board commit). The coordinator records the head in the board.
Status: first step, for review. ADR-0014 is Proposed, with one answer, Y1: the trap blocks SIGXFSZ with SIGPIPE in its one `rt_sigprocmask`, and section 5.2 says what its guarantee does not cover.

## Scope and acceptance criteria
The board's acceptance of VTX-028 (quoted in part):

> A record of its own, ADR-0014, says what the accepted text decides and what it does not, proposes an answer with the options and what each costs (among them blocking SIGXFSZ in the trap's one rt_sigprocmask together with SIGPIPE, and leaving the routine as it is and saying so in section 5.2), through .claude/skills/vertex-rfc/SKILL.md, and merges as Proposed in its own pull request. Whatever the record proposes to rely on in the kernel is observed first with real compiler output or, where that is not yet possible, with a stand-in process that the record names as one, as ADR-0005 did; … The acceptance, with any specification text, merges in its own pull request before any code is written; an answer that changes section 5.2's text or T1 is of the first row of that skill's table, so the owner is told and may overrule it.

This change is the first step only, as the coordinator's brief (`vertex-evidence/coordinator/brief-VTX-028-adr-0014.md`) asks: the record, as Proposed, its evidence, and this handoff.
- **What it writes.** `docs/decisions/0014-trap-under-file-size-limit.md`, this handoff, and `docs/handoffs/evidence/VTX-028-*` (eight scripts and one file of outputs).
- **What it does not write.** No code, no file under `compiler/`, no specification text, and nothing on the board.
- **What the brief's items are, and where each is.**
  1. The observation, with real compiler output and named stand-ins, all through `orchestration/capped`: ADR-0014, "Context", R1 to R5.
  2. Section 5.2 sentence by sentence: "What the accepted text decides and what it does not".
  3. The whole class: "The whole class" and "What stays outside any answer".
  4. The options with their cases, costs, texts, bytes, changes and what each leaves: "Options"; the recommendation: "Y1".
  5. The row: "Which row accepts it, and what the owner is told".
  6. The limitation statements: "The limitation for a user of v0.1".
  7. This handoff.

## Specification and ADR references
- `docs/specification/language-v0.1.md`: section 5.2 (every sentence); section 6.3, C13 ("This is the rule of section 5.2 for a trap."); the header.
- ADR-0005: T1, alternative A (core files), requirements, Validation.
- ADR-0010: C13 and its option (c); requirement 1; "Open question: a limit on file size".
- ADR-0011: "A related case, now VTX-028", X4, the observations of the mechanism.
- ADR-0012: the form of a record of this kind; "Decision authority" (the owner's answer on ADR versus RFC, for that record only).
- `PILLARS.md`; `GOVERNANCE.md` ("Delegated engineering authority"); `.claude/skills/vertex-rfc/SKILL.md`; `.claude/skills/vertex-task/SKILL.md`.
- Code read, not changed: `compiler/codegen/x86_64/generate/runtime.rs`, `compiler/codegen/x86_64/golden.rs`, `compiler/codegen/x86_64/mod.rs`, `compiler/codegen/elf/end_to_end/traps.rs` and `mod.rs`.
- Manual pages of this host (man-pages 6.17): write(2), getrlimit(2), signal(7), termios(3), credentials(7), pipe(7), socket(7), unix(7), F_SETOWN(2const), F_SETSIG(2const), F_NOTIFY(2const), seccomp(2), core(5).

## Implementation and files changed
- `docs/decisions/0014-trap-under-file-size-limit.md`, Proposed: the question; the observations; the class of signals a write to descriptor 2 raises; what stays outside; what section 5.2 decides; requirements; four options and two weighed and not put forward; Y1 with its three texts, the header change, T1 as amended and the implementing step; the row and what the owner is told; three limitation statements; what the text does not decide beyond the question; follow-up; consequences; validation.
- `docs/handoffs/evidence/VTX-028-make-standins.py`, `-matrix.py`, `-compare.py`, `-shell.sh`, `-class.py`, `-run-class.sh`, `-core.py`, `-apply-texts.py`, `-run-review.sh`, `-run-load.sh`: the drivers of R1 to R5 and R7 to R10.
- `docs/handoffs/evidence/VTX-028-observations.md`: their outputs, condensed, with the SHA-256 of the binaries. The full outputs, the binaries and `SHA256SUMS` are in `vertex-evidence/VTX-028/` on the owner's machine, with `RESULTS.md` naming each command and the runs discarded and why.

## Decisions (accepted vs proposed)
Nothing is accepted. Proposed:
- **Y1** (first row): the trap blocks SIGPIPE and SIGXFSZ in its one `rt_sigprocmask` (R+220, `00` to `01`); section 5.2 gains a sentence that the status is 70 when a limit on file size cuts the message short or leaves it unwritten, and three sentences on what the guarantee does not cover (a signal the trap does not block, from another process, the terminal or the kernel, or arranged by a process, each by example; a filter on system calls); T1 is amended to match.

Choices of mine a reviewer should question:
- **"The text does not decide."** I read the third sentence of section 5.2 (with the second and C13's cross-reference) and the fourth as pointing different ways, with nothing ranking them, and the first reading as making the text contradict itself. A reviewer may find that one of them governs.
- **The third text** (what the guarantee does not cover). It withdraws, in words, a promise the old status sentence made literally and that R4 shows no routine can keep (SIGKILL by `F_SETSIG`). It gives its sources and routes as examples, not as a list. It is separable from the rest of Y1.
- **Classing arranged signals with "a signal sent by another process".** The write raises them, but only because a process set the program up as the recipient and chose the signal.
- **Leaving SIGTTOU unblocked.** I read the fourth sentence's "waits" as covering a stop that ends in 70 once the job is continued in the foreground (R4).
- **Not timing option 1.** It adds no instruction and no system call; the record says it was not timed and why.
- **The answer letter Y**, chosen because no record or the specification uses it.

## Exact test commands and observed results
Every run went through `orchestration/capped` of the worktree; written `capped` below; `E` is `vertex-evidence/VTX-028`. Each driver is in `docs/handoffs/evidence/` under its `VTX-028-` name.
- Build: `capped cargo build --locked -p vertex-cli` (debug) at `576d2f4`, then `capped $E/bin/vertex build trap.vtx -o $E/bin/trap`, exit 0, 555 bytes, SHA-256 `5ec136d8…`.
- Stand-ins: `capped /usr/bin/python3 -I make-standins.py $E/bin/trap $E/bin`, and `cmp -l` of each against `trap`: one byte for option 1, two for option 4, eight for option 3, all in the signal set.
- R1: `capped /usr/bin/python3 -I matrix.py $E/work/matrix real=… option1=… option4=… option3=…`, then `compare.py`: 69 cases, three where the programs differ, each a regular file whose write starts at or past the limit with SIGXFSZ at its default: the real output 153 with nothing written, each stand-in 70.
- R2: the same with the work directory on tmpfs, real and option 1: the rows equal R1's.
- R3: `capped sh shell.sh $E/work/shell $E/bin/trap $E/bin/trap-pipe-xfsz`: dash and bash print "File size limit exceeded" and 153 for the real output under `ulimit -f 0`, 70 with `trap '' XFSZ`; option 1 gives 70 in all four; strace shows `EFBIG` then `killed by SIGXFSZ`, against `EFBIG` then `exit_group(70)`.
- R4: `capped sh run-class.sh $E`: TOSTOP stops the real output and option 1, which exit 70 when continued in the foreground, and options 4 and 3 do not stop; an `O_ASYNC` read end owned by the program raises SIGIO, SIGUSR1, SIGKILL or SIGSTOP by its write, of which option 3 turns only the first two into 70; on a full pipe option 3 survives SIGINT, SIGTERM and SIGTSTP. `vertex check bad.vtx` is ended by SIGIO, SIGUSR1 and SIGKILL in the `O_ASYNC` case and stopped by SIGTTOU under TOSTOP.
- R5: `capped /usr/bin/python3 -I core.py $E/work/core real=… option1=…`: with core dumps allowed, the real output dumps core (`core.<pid>`, 20 bytes or 0) and option 1 exits 70 with none.
- R7: `capped /usr/bin/python3 -I apply-texts.py <specification> <record> y1 <copy>`, and `option2`, run again on this revision's texts: each old text once, each new text the record's verbatim, diffs of 10 and 12 lines (8 and 10 before the third text became three sentences).
- R8 to R10: `capped sh run-review.sh $E`. R8: standard error the master of the program's own controlling terminal, ISIG on, INTR `v`: on an idle machine the real output and options 1 and 3 exit 70 in 50 of 50 runs each, and `sh -c 'printf v >&2; sleep 1'` is killed by SIGINT in 50 of 50. Under load, `capped sh run-load.sh $E 22 300` (22 busy loops, 300 runs each, 9 s): the real output is killed by SIGINT in 111 of 300 and option 1 in 103 of 300, and option 3 exits 70 in 300 of 300. The outcome depends on timing. R9: an interval timer of 0.5 s set before `execve`, with the trap waiting on a full pipe, kills the real output and option 1 with SIGALRM (142); option 3 waits, and exits 70 once the pipe is drained. R10: CPython's `SigIgn` at start-up is `0000000001001000`; `python3 -c '1/0' 2>e` exits 1, and exits 120 with `e` empty under `ulimit -f 0`.
- `orchestration/checks.sh` is run once, on the head that answers the review, with `/usr/bin` first on `PATH` because this host's `python3` is an asdf shim that fails ("No version is set for command python3") and `/usr/bin` holds no `cargo` or `rustc`. Its output is kept outside the repository and its lines are reported to the coordinator; a handoff cannot hold the output of a run on the commit that adds it.

Runs discarded, each rerun after the fix: R1's first display of the "offset 0" row (the column, not the outcome); R3's first two runs, where the inner shell, then dash's own notice, wrote into the limited file; R4's first run, where zsh passed the program list as one argument and every `exec` failed, and its second, which drained the pipe before option 3's write landed (`RESULTS.md` in `E`).

Expectations written before the stand-ins were run: none was a test of code, since this step writes none. What I expected before R1 and R4, and what I found: the 153 and 70 of the board's entry, and option 1's 70, as expected; the SIGTTOU stop, and SIGKILL raised by a write through `F_SETSIG`, as expected from the manual pages and knowledge, now seen; the core file of R5 I did not expect until I read signal(7)'s "Core" for SIGXFSZ.

## Skipped tests and why
- **No code, so no unit, mutation or second computation**: they belong to the implementing step, after Y1's acceptance.
- **Not run**: `F_NOTIFY` and inotify routes to the same signals; a `core_pattern` that pipes; a seccomp filter; the out-of-memory killer; SIGXCPU at `RLIMIT_CPU`; a terminal's QUIT and SUSP characters (R8 ran INTR only); Go's runtime and WASI (F5's lines on them are knowledge); a write past a filesystem's largest file size; a non-blocking standard error; an orphaned background job. The record marks each as from the manual pages or from knowledge.
- **Not read**: the kernel's source, which is not on this host. That SIGXFSZ comes only from `RLIMIT_FSIZE` is knowledge.
- **One kernel only**, 7.0.0-48-generic.

## Correctness/security review notes
- The stand-ins are the real output with data bytes changed, not code generated with the change. The implementing step's tests on generated code are what will show Y1.
- Every driver resets SIGPIPE and SIGXFSZ to their defaults in the child, because CPython ignores both and an ignored disposition survives `execve`. Each case's starting state is shown by a `grep` of `/proc/self/status` started the same way (R1's probe rows).
- The evidence in the repository names the evidence folder as `<evidence>`, not by its absolute path.

## Known limitations and outstanding questions
- **Which record Y1's acceptance needs**: answered. The owner answered on 2026-12-18, as the coordinator reports in pull request #110, that an ADR with the first row's procedure is enough for this record and ADR-0016 only: the F4 row under "Review findings and resolution" (l.97) and ADR-0014 l.9.
- **Beyond the question** (ADR-0014): the compiler is ended by a signal its write to standard error raises through an owner set on the other end, where C13 does not say; the compiler stops under TOSTOP (C13's "wait" plausibly covers it); neither section 5.2 nor T1 says whether a trap may leave a core file.
- **The header lines**: Y1's acceptance and VTX-034's both change the specification's header, so they merge one at a time.

## Review findings and resolution
The reviewer agent's report on `c7a23d9` (pull request #110, same-vendor): approved to merge as Proposed, with nonblocking suggestions. Each was a claim I checked before acting on it. Line numbers are of this revision.

| Finding | Checked | Answered in |
| --- | --- | --- |
| F1: the lines meant to show each case's starting state hold no values; the heading calls the stand-in script's offsets 1-based | Confirmed. The `grep` rows were cut at a tab; `make-standins.py` prints 0-based offsets (547 = 0x223) and `cmp -l` 1-based ones. The values are from `out/matrix.tsv`, whose digest was checked | `docs/handoffs/evidence/VTX-028-observations.md` l.14 and l.40–46 |
| F2: Y1's third text names only "another process"; the kernel and the terminal can end the process too (out-of-memory killer, SIGXCPU, timers that survive `execve`); the note that C13 "stays true, and more plainly" overstates, against "Beyond the question" | Confirmed from getrlimit(2), alarm(2) and setitimer(2) (`out/manpages-review.txt` in the evidence folder), and run for a timer (R9) | ADR-0014: third text l.292–294; "What stays outside any answer" l.106–115; the note on section 6.3 l.314; T1 as amended l.318; limitation statements l.348 and 352; R7 applies the new text (observations, R7) |
| F3(a): the class table lacks the case of standard error the master of the writer's own controlling terminal with ISIG on | Confirmed; run here, 50 runs each (R8), the reviewer agent's observation credited | ADR-0014 class table, fifth row, l.96; heading and its paragraph l.87–88 |
| F3(b): the `F_NOTIFY` route is given as the manual page's, which says only "the process" | Confirmed (R6's page) | ADR-0014 class table, fourth row, l.95 |
| F4: whether Y1's acceptance needs an RFC or this record | Not mine: the coordinator took it to the owner, who answered on 2026-12-18, as the coordinator reports in pull request #110, that an ADR with the first row's procedure is enough for this record and ADR-0016, and for these two only; `GOVERNANCE.md` and the RFC skill are unchanged | ADR-0014 l.9 ("Decision authority") and l.389 ("Review") |
| F5: nothing on what other languages or runtimes chose | Confirmed. CPython run (R10); the Rust runtime and C from ADR-0011's runs; Go and WASI marked as knowledge | ADR-0014 "What other runtimes do" l.117–124 |
| That no reading keeps all the accepted text consistent, said only under option 2's cost | Confirmed against ADR-0011's reading of C13 | ADR-0014 l.144 |
| G1 (review of `cacdc70`): the fifth row's "Today" and "Option 1" cells give "70 in 50 of 50" as the outcome, which depends on timing | Confirmed: R8 under load, my own run, killed today's output in 111 of 300 runs and option 1 in 103 of 300, option 3 in none; the reviewer agent's counts (400 of 400 idle; 182 and 233 of 300 under load; option 3 none) credited | ADR-0014 l.96 (the fifth row), l.221 (option 3's case), l.392–395 ("Review"); observations, R8 |
| G2: l.332 and l.361 still treat which record carries the acceptance as unsettled, against l.9; this handoff's l.8 names no commit after `c7a23d9` | Confirmed. l.361 removed rather than reworded: the runs did not find it, and "Beyond the question" now counts three things | ADR-0014 l.332 and l.357; this handoff, l.8; `grep -i "open question"` on the record finds nothing |
| G3: l.339 cites R9 for the promise the third text withdraws, but R9's timer fires while the write waits, which the fourth sentence already left out | Confirmed | ADR-0014 l.339: R4's SIGKILL for the promise, R9 for the class only |


## Next ready tasks and blockers
- This record merges as Proposed. Then Y1's acceptance, with its texts applied, in a pull request of its own: a specification guardian's report, a reviewer agent's approval of its exact head, and the owner told. Then the implementing step, tests first, in `compiler/codegen/x86_64/` and `compiler/codegen/elf/`.
- Blocker for the code: Y1's acceptance. The smallest decision that unblocks it: accept Y1 by the first row, or refuse it with the reason, so that option 2's texts or the third limitation statement go forward.
- VTX-011 waits for this task.

## Owner approval if applicable
Not yet. Y1 is of the first row: the owner is told when it is put forward for acceptance, and may overrule it. Nothing in this step needs the owner's approval.
