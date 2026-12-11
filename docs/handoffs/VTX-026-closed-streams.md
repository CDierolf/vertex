# Engineering handoff — VTX-026, a standard stream closed when the compiler starts: decision record

Task ID: VTX-026
Primary: Claude (implementer agent)
Reviewer: a Claude reviewer agent reviewed `6ce9f6a` in pull request #67 and requested changes, F1 to F3; this revision answers them. No specification guardian agent has reported. Both are same-vendor agent reviews, not independent ones.
Branch: `docs/VTX-026-adr-0012-proposed`
Base SHA: `7ed51a8` (`main` when the branch was made). The coordinator merged `main` at `f33f780` into the branch (`ba35031`) and added the board's entry (`6ce9f6a`); I merged `origin/main` at `7463dd4` (`c0a70bf`).
Head SHA: the commit that adds this revision. The first revision is `0a70c80`. The coordinator records the head in the board.
Status: first step, second revision, for review. ADR-0012 is Proposed, with three answers, each Proposed:
- W1, second row: what the accepted text already decides with a descriptor 0, 1 or 2 closed when the compiler starts, and that the command does it where `/dev/null` can be opened.
- W2, first row: a source or output path that names such a descriptor names nothing, the file that the name `/dev/null` leads to, or a file the system opened there, and the specification says so (option (c)). No code.
- W3, second row: where `/dev/null` cannot be opened, the accepted text decides every case and the command departs from it; no change of text, the departure recorded as a defect that v0.1 does not fix, for the owner's release decision (option (b)). The first revision proposed option (a), a change of text. No code.

## Scope and acceptance criteria
The board's acceptance of VTX-026 (quoted in part):

> A record of its own, ADR-0012, says for each of the three streams what the accepted text and the answers of ADR-0010 already decide (C2's text on a closed standard output and C13 on standard error, as accepted), proposes an answer for what is left, with the options and what each costs, through .claude/skills/vertex-rfc/SKILL.md, and merges as Proposed in its own pull request. The acceptance, with any specification text, merges in its own pull request before any code is written; the command changes, tests first, only if the accepted answer needs it.

This change is the first step only: the record, as Proposed, and this handoff.
- **What it writes:** `docs/decisions/0012-closed-standard-streams.md` and this file.
- **What it does not write:** no code, nothing under `tools/cli/`, no specification text, and not the board's entry, which is the coordinator's.
- **The task is not done.** It is done when the answers are accepted, or refused with the reason recorded in ADR-0012, and implemented where they change the command.

## Specification and ADR references
- `docs/specification/language-v0.1.md`:
  - its header, the lines "Decision authority" and "Decision records";
  - section 6.1: C2's bullet, C3 and C4's bullet, O1, O2, O7, C8's and C9's bullets;
  - section 6.2: C5's paragraph and the table of kinds (`missing-main`);
  - section 6.3: the table of statuses (O6), C13's paragraph, O6's sentence on panics, Z4's sentences, and the last paragraph (C12 and the sentence after it).
- ADR-0010: C2 (its reasons on a closed standard output), C3, C4, C7, C8, C9 (root and `/dev`), C13, C16, C17, C18, requirements 1 and 6, "Consequences and risks", the review at `adce2e3`, and its line for VTX-011.
- ADR-0011: X3 and its rules (items 1 to 7 of the test of the sources), X5 (its header change, its change of C13's paragraph, and its list of amendments), the probe a01.
- ADR-0006 O2, O6 and O7. ADR-0009 Z4.
- `CLAUDE.md`, rule 8 (release decisions are the owner's).
- `.claude/skills/vertex-rfc/SKILL.md` ("Which record"), `.claude/skills/vertex-task/SKILL.md` ("Rules that hold everywhere"), `GOVERNANCE.md` ("Delegated engineering authority"), `PILLARS.md`, `AGENTS.md`.

## Implementation and files changed
- `docs/decisions/0012-closed-standard-streams.md`, new, Proposed.
- `docs/handoffs/VTX-026-closed-streams.md`, this file.

Nothing else. `tools/cli/src/main.rs` was changed in the worktree for one probe (E12) and restored with `git restore`; `cmp` against a copy saved before the change found no difference, and `git status --porcelain` printed nothing.

## Decisions (accepted vs proposed)
Nothing is accepted. Every answer is Proposed, and the command is not changed.

The decisions a reviewer should question:
1. **W3 (b) over (a).** The accepted text decides W3's case (F1). (a) would withdraw, for every compiler and in that environment, the statuses of O6, C2, C4, C7, C8, C9, C13, C17, C18 and Z4, to describe this command's abort. (b) keeps the text and records a known defect of v0.1, which the owner sees at the release gate. (c), code before the runtime, would amend X3 and W2 and was not built. The list of records (a) would amend is my reading; a guardian should check it.
2. **W2 (c) over (b).** (b) would require every compiler to open `/dev/null` on a closed descriptor, which gives one testable outcome but amends C2's accepted "0 or 2" to 0, and E15 shows that this command would not give that outcome where something else is at `/dev/null`. (c) names both outcomes and follows C2's way of leaving a case open. Its limits can be tested by VTX-011.
3. **W2's wording after F2:** "the file that the name `/dev/null` leads to" or "a file that the system opened there when it started the compiler". The second phrase covers the set-user-ID case, which is argued, not run. Naming "the null device" would make this command depart wherever something else is there.
4. **W2's sentence no longer names Rust's runtime** (the reviewer's question, answered in the record).
5. **W2's sentence constrains the descriptor "when the compiler opens the source and when it looks at the output path".** This rules out a compiler's own source or temporary file being named by `/dev/stdin` or a link to `/proc/self/fd/N`. It does not cover a line meant for standard error landing in a file of the compiler's own, which the record leaves to C13.
6. **W1 is second row.** It records readings. A guardian may find that one of them, such as C2's "0 or 2" read as leaving the case open, is a question of its own.
7. **The anchors.** W2's paragraph goes after C13's paragraph, and W3 (a)'s, if it were chosen, before O6's sentence, so the order does not depend on which is accepted first. ADR-0011's X5, if it were ever applied before W2, changes W2's anchor sentence; the record says so.
8. **The record keeps a first-row answer in an ADR**, as ADR-0010 and ADR-0011 did. The skill's first row names an RFC. The record leaves this to the coordinator.
9. **A correction of ADR-0010 C2's reasons**, without editing ADR-0010: safe code can tell the runtime's `/dev/null` from `>/dev/null` by the descriptor's flags (E3). It cannot tell it from `<>/dev/null` or `subprocess.DEVNULL`, so C2's conclusion stands.

## Exact test commands and observed results
No code changed, so no test of the command was written. No expectation was written before an implementation, since there is none.

**The evidence.** Every run of the command, of a prototype or of another program whose output ADR-0012 uses went through `orchestration/capped`. E9 and E19 are reads of the repository with `grep` and `git`. The scripts and their outputs are in the scratch directory `/tmp/claude-1000/s/949422902579/scratchpad/try-026/`, outside the repository. That directory is a memory-backed `tmpfs` and does not outlive the machine's session, so a reviewer who wants them should read them while they exist. "The directory" below means it.

| Run | What it shows | Script | Output |
| --- | --- | --- | --- |
| build | the command at `7ed51a8`, debug, `CARGO_PROFILE_DEV_DEBUG=0`; `bin/vertex` has SHA-256 `52b4471a98edde825cbc5d34b9421bf39d98c0a31668508f5579c3717f941051` | (inline, `orchestration/capped cargo build --locked -p vertex-cli`) | `build.txt`, `build-head.txt` |
| host | kernel, uid, shells, toolchain, tools, the links in `/dev` | `env.sh` | `env.txt` |
| E1 | the matrix: 50 command lines × none, 0, 1, 2 and all three closed, 250 cases | `e1-matrix.sh`, which runs `e1-case.sh` per case | `e1-matrix.txt`; directories `e1/matrix/` |
| E2 | traces: the runtime's `poll` and `openat` of `/dev/null`; `0</dev/null`; `--help` with 1 closed; `-o l1` with 1 closed; a diagnostic with 2 closed; all three closed | `e2-trace.sh` | `e2-trace.txt`; `e2/*.strace` |
| E2 | the order: `poll`, `/dev/null`, SIGPIPE, SIGXFSZ (`main`), the source | `e2-order.sh` | `e2-order.txt` |
| E2 | `-o l2` with 2 closed: the line that cannot be seen otherwise | `e2-l2.sh` | `e2-l2.txt` |
| E2 | `-o /dev/stdout` and `-o /proc/self/fd/1`: the temporary file refused with `EACCES` and `ENOENT` | `e2-dev-output.sh` | `e2-dev-output.txt` |
| E3 | what a program with `#![forbid(unsafe_code)]` sees on 0, 1 and 2, four ways each | `e3/observe.rs`, `e3/build.sh`, `e3-observe.sh` | `e3-observe.txt` |
| E4 | a function in `.init_array`; `#![no_main]`; the same with its report opened first | `e4/ctor.rs`, `e4/nomain.rs`, `e4/nomain-report-opened-first.rs`, `e4/build.sh`, `e4-prototypes.sh` | `e4-prototypes.txt`, `e4-prototypes-report-opened-first.txt` |
| E4 | edition 2024 refuses the attributes written without `unsafe(...)` | `e4/plain-attributes.rs`, `e4/plain-attributes.sh` | `e4-plain-attributes.txt` |
| E4 | `sanitize`: safe code after a C `main` of its own puts `/dev/null` on a closed descriptor | `e4/sanitize.rs`, `e4/build-sanitize.sh`, `e4-sanitize.sh` | `e4/build-sanitize.txt`, `e4-sanitize.txt` |
| E5 | what the kernel gives a C program with no start-up code of its own | `e5/kernel.c`, `e5/build.sh`, `e5-kernel.sh` | `e5-kernel.txt` |
| E6 | gcc, rustc, Python, uutils `cat`, dash and bash given `/dev/stdin` with 0 closed | `e6-others.sh` | `e6-others.txt`; the first run, through the `python3` shim, `e6-others-asdf-shim.txt` |
| E6 | why the shim's run exited 0 | `e6-python-trace.sh` | `e6-python-trace.txt`, `e6/python3.strace` |
| E7 | no `/dev/null`: the runtime aborts | `e7-no-dev-null.sh` | `e7-no-dev-null.txt`, `e7/run2/` |
| E8 | the `execve(2)` manual page's note on POSIX | `e8-execve-man.sh` | `e8-execve-man.txt` |
| E9 | which tests of `tools/cli/tests/` close a descriptor | (inline `grep` at `7ed51a8`) | `e9-existing-tests.txt` |
| E10 | the installed `std` documentation, rendered and searched for `/dev/null`; the installed components | `e10/lib.rs`, `e10/render.sh` | `e10-std-docs.txt`, `e10-toolchain-components.txt` |
| E11 | what uutils `env`, `nice` and `timeout` pass on | `e11-between.sh`, `e11-timeout-trace.sh` | `e11-between.txt`, `e11-timeout-trace.txt` |
| E12 | the lint table and the test of the sources refuse a function in `.init_array` | (inline in the worktree; the commands are in `e12-commands.txt`; the probe is `e12-probe.rs`) | `e12-forbid.txt`, `e12-rules-test.txt` |
| E13 | W2's and W3's paragraphs, taken from the record, and the header applied to copies of the specification at `7ed51a8` in four orders | `e13/apply.py`, `e13-apply.sh` | `e13-apply.txt` (the first revision) |
| E13 | the same for this revision, whose W3 (a) text is indented | `e13/apply-r2.py`, `e13-apply-r2.sh` | `e13-apply-r2-run3.txt`, on the record as committed (`e13-apply-r2-run2.txt`, on an earlier draft of this revision, has the same output); `e13-apply-r2.txt` is a first try whose script changed into the wrong directory (see "Correctness/security review notes") |
| E14 | F1: no `/dev/null` (an empty `tmpfs` over `/dev` in `unshare -r -m`): ten command lines with nothing closed, with each of 0, 1 and 2 closed and with all three closed | `f1-no-dev-null.sh`, which runs `f1-inner.sh` in the namespace | `f1-no-dev-null.txt`; directories `f1/` |
| E15 | F2: a regular file holding a program, a FIFO and `/dev/zero` bound over `/dev/null`, one namespace per case | `f2-dev-null-other.sh`, which runs `f2-inner.sh` | `f2-dev-null-other.txt`; directories `f2/` |
| E16 | F2, the set-user-ID case as far as it can be run here: the command given `/dev/full` for writing on 0 and `/dev/null` for reading on 1 and 2, by dash; the two names in this host's loader; the glibc version | `f2-secure-descriptors.sh` | `f2-secure-descriptors.txt`; directories `f2-secure/` |
| E17 | F3: a C program (E5's) opens its source on a closed 1, 2 or 0, and the link then names the source | `f3-kernel-source.sh` | `f3-kernel-source.txt`; directory `e5/runs-f3/` |
| E18 | the reviewer's aside: `build ok.vtx -o l3`, traced; `l3` leads to the temporary file on descriptor 3 | `l3-own-temp.sh` | `l3-own-temp.txt`; directory `l3/` |
| E19 | nothing under `tools/`, `compiler/`, `Cargo.toml`, `Cargo.lock` or the specification changed between `7ed51a8` and `c0a70bf` | (inline `git diff --stat`) | `e19-sources-unchanged.txt` |

**`orchestration/checks.sh`.** Run in the worktree as `orchestration/checks.sh > <log> 2>&1; echo "exit $?"`, with `CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0` set to keep the scratch `tmpfs` small. The output at each commit is in the report to the coordinator, and the log is kept in the directory as `checks-<SHA>.log`.

## Skipped tests and why
- **No test of the command.** The proposed answers need no code. A step of tests only, pinning this command's choice between W2's outcomes, is in ADR-0012's "Follow-up" for the coordinator to brief.
- **Nothing was run as root**, so the case of `-o /dev/stdout` as root is argued in the record, not run.
- **No compiler without the Rust runtime** was run. A C program stands for what the kernel gives one (E5, E17).
- **Nothing set-user-ID** was run: `/tmp` here is mounted `nosuid`, as the reviewer agent reports, and I did not look for another way. E16 stands in for it as far as the command's side goes.
- **W3's option (c)** was not built, so nothing about it was run.

## Correctness/security review notes
- **A process slip.** While `e1-case.sh` was being written, it was run four times as `./e1-case.sh …` without `orchestration/capped`. Each ran the built `vertex` once, under `timeout -k 2 10`. Their outputs are not used. Every later run went through `capped`.
- **The probes of E12 touched the worktree.** An untracked Rust file under `tools/cli/src/` was moved to the worktree's ignored `target/probe-026/` after its run, and `tools/cli/src/main.rs` was restored with `git restore` (see "Implementation and files changed").
- **Prototypes with `unsafe`** (E4) were built with `rustc` in the scratch directory and never entered the workspace.
- **E7, E14 and E15** used user and mount namespaces (`unshare -r -m`), with a `tmpfs` over `/dev` or a bind mount over `/dev/null` inside them. Nothing outside the namespaces changed.
- **A slip in E13's second script.** `e13-apply-r2.sh` as first written made its new directory but changed into `e13/run1`, the first revision's first E13 directory, and overwrote the three working copies there with the same kind of files from this revision. Nothing was deleted. The first revision's kept E13 output, `e13-apply.txt`, was not touched. The script was corrected and run again into a fresh directory; `e13-apply-r2-run3.txt` is the output this revision uses.
- **E16 is not a set-user-ID run.** It shows what the command does with the descriptors glibc is argued to give such a process, not that glibc gives them.

## Known limitations and outstanding questions
- **The case stays open between two outcomes** under W2 (c). ADR-0012's "The limitation for a user of v0.1" gives the statement VTX-011 carries, in a form for each way the answers may be accepted.
- **The command departs from accepted text where `/dev/null` cannot be opened** and a standard descriptor is closed (E14). Under W3 (b) that stays so in v0.1, and the limitation says so.
- **The command conforms to W2 because the runtime opens `/dev/null` before `main`,** which is observed (E2) and not documented (E10).
- **Not established** (ADR-0012 lists them): nothing run as root; nothing set-user-ID or with file capabilities, and glibc's source not read; no compiler without the runtime; W3's option (c) not built; where the command blocks with a FIFO at `/dev/null`; other files at `/dev/null` than E15's; the runtime's source not read; that safe code cannot tell, beyond the methods tried; how uutils `timeout` runs code before the runtime; POSIX's own text; bash's report of SIGABRT; any system but Linux 7.0.0-43, x86-64, glibc 2.43.
- **Silences of the accepted text found beyond the task's question:**
  - nothing says when a path's meaning is fixed, beyond C8's and C9's "when it looks just before the rename";
  - C12's list of resources (memory, time, threads, processes) does not name files or descriptors. That does not leave W3's case undecided, as the first revision of this handoff said: the statuses of section 6.3 decide it (F1);
  - nothing says what a compiler does with a source that blocks when read, such as a FIFO nobody writes (E15);
  - section 6.3 names Rust in normative text ("a Rust panic"). W2's sentence no longer does;
  - whether `check /dev/stdout` with standard output a pipe that the compiler itself would write could block was not looked into, and was not run.

## Review findings and resolution
At `6ce9f6a`, pull request #67, a Claude reviewer agent requested changes; the coordinator reproduced F1 and accepted F1 to F3. Same-vendor agent review, not an independent one. Each finding was tested by a run of my own before the sentences it touches were changed:
- **F1 (blocks).** Run: E14. Changed: the record says the text decides the case ("What the accepted text says", "What is left", W3); W1 is qualified; W3 now proposes (b), no change of text and the departure recorded as a defect, with (a) kept as an option that lists every record it would amend (O6, C2, C4, C7, C8, C9, C13, C17, C18, C16's order, Z4); Supersedes, Amendments, the limitation and its variants, Follow-up and Consequences follow; this handoff's line on C12 is corrected.
- **F2.** Runs: E15 and E16. Changed: W2's text names "the file that the name `/dev/null` leads to" or "a file that the system opened there when it started the compiler", its example is qualified, option (c)'s claim on status 0 is restated, the limitation covers other files and the argued set-user-ID case, and option (b) notes that this command would miss (b)'s outcome too.
- **F3.** Run: E17. Changed: the "Without the runtime" cells for `-o l1`, `-o lout` and `-o l2` give C8's status 2 for the source as one outcome.
- **The reviewer's questions.** VTX-011 may assert (c)'s limits (option (c), Follow-up 4). The clause naming Rust's runtime is out of W2's sentence, for the reasons given under W2. `-o l3` (E18) is recorded as outside W2 and decided by C9.

No specification guardian agent has reported on any revision.

## Next ready tasks and blockers
1. Pull request #67: a specification guardian's report, and a reviewer agent's review of this revision.
2. After it merges as Proposed: the acceptance in a pull request of its own. W2's text and the header are applied to section 6.3 as "Applying the texts" says. W1 and W3 are second row; W2 is first row, with a report to the owner.
3. Code only if the accepted answer needs it. Under W2 (c) and W3 (b) none is needed. A step of tests only is optional and the coordinator's call.
4. VTX-011 carries the limitation statement that matches what is accepted.

## Owner approval if applicable
W2 is a first-row answer: when it is put forward for acceptance, the owner is told and may overrule it. W3 (b) leaves v0.1 with a known departure from accepted text, which is the owner's to accept or refuse at the release gate (`CLAUDE.md`, rule 8). Nothing is asked of the owner in this step.
