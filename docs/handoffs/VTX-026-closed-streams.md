# Engineering handoff — VTX-026, a standard stream closed when the compiler starts: decision record

Task ID: VTX-026
Primary: Claude (implementer agent)
Reviewer: in pull request #67, all same-vendor agent reviews, not independent ones. A Claude reviewer agent requested changes on `6ce9f6a` (F1 to F3), which the second revision, `5172345`, answered. On `43b98dc`, which is `5172345` with the board's head, a Claude specification guardian agent did not pass the head, and the same reviewer agent approved it with nonblocking suggestions (R2-1 to R2-4). The third revision, `2c9455f`, answered both. On `f31f127`, which is `2c9455f` with the board's head, the guardian agent did not pass the head and the reviewer agent requested changes (R3-1 to R3-4), for the same reason, each without the other's report. This fourth revision answers both. No agent has reviewed it.
Branch: `docs/VTX-026-adr-0012-proposed`
Base SHA: `7ed51a8` (`main` when the branch was made). The coordinator merged `main` at `f33f780` into the branch (`ba35031`) and added the board's entry (`6ce9f6a`); I merged `origin/main` at `7463dd4` (`c0a70bf`).
Head SHA: the commit that adds this revision. The first revision is `0a70c80`, the second `5172345`, the third `2c9455f`. The coordinator records the head in the board.
Status: first step, fourth revision, for review. ADR-0012 is Proposed, with two answers, each Proposed, and one defect that is not an answer:
- W1, second row: what the accepted text already decides with a descriptor 0, 1 or 2 closed when the compiler starts, and that the command does it where `/dev/null` can be opened. Where it cannot, the record claims only C13's one case, standard error closed with 0 and 1 open; with 0 or 1 closed, with or without standard error, whether a compiler ended by a signal departs is left as ADR-0011's open question.
- W2, first row: a source or output path that names such a descriptor names nothing, the file that the name `/dev/null` leads to, or, for a compiler that gained privilege because of the set-user-ID or set-group-ID mode bit or the file capabilities of its executable file, a file the operating system or the C library the compiler's executable is linked with opened there, and the specification says so (option (c)). No code. Whether its acceptance needs an RFC is open with the owner.
- W3, not an answer: where `/dev/null` cannot be opened and standard error is closed with 0 and 1 open, the command departs from C13. That is a defect, issue #69. The record gives five options with their costs, recommends leaving it unfixed in VTX-026 and releasing v0.1 with it as a known limitation, and says who decides each. No code.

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
- ADR-0011's "What the accepted text says" (the two readings of a compiler ended by a signal, "Nothing in the text chooses between those two"), and ADR-0010's "Open question: a limit on file size", which it took up.
- ADR-0006 O2, O5, O6 and O7. ADR-0009 Z2 and Z4. ADR-0008's context and requirement 1.
- `CLAUDE.md`, rule 8 (release decisions are the owner's). `GOVERNANCE.md`'s sentence on a foundational change.
- Issue #69, the defect, opened by the coordinator.
- `.claude/skills/vertex-rfc/SKILL.md` ("Which record"), `.claude/skills/vertex-task/SKILL.md` ("Rules that hold everywhere"), `GOVERNANCE.md` ("Delegated engineering authority"), `PILLARS.md`, `AGENTS.md`.

## Implementation and files changed
- `docs/decisions/0012-closed-standard-streams.md`, new, Proposed.
- `docs/handoffs/VTX-026-closed-streams.md`, this file.

Nothing else. `tools/cli/src/main.rs` was changed in the worktree for one probe (E12) and restored with `git restore`; `cmp` against a copy saved before the change found no difference, and `git status --porcelain` printed nothing.

## Decisions (accepted vs proposed)
Nothing is accepted. Every answer is Proposed, and the command is not changed.

The decisions a reviewer should question:
1. **Where `/dev/null` cannot be opened, the record claims only C13's one case.** With standard error closed and 0 and 1 open, C13 decides, and the command departs from it. With 0 or 1 closed as well, C13 adds nothing: "the status it would otherwise have exited with" is that of the case with standard error open and 0 or 1 still closed, where the command is ended the same way (R3-1, and the guardian agent of `f31f127`). With descriptor 0 or 1 closed, with or without standard error, whether C2, C4, O5, Z2 and O6's table reach a compiler that a signal ends is ADR-0011's open question, and the record does not answer it. I chose this over arguing, as an answer of its own, that an abort raised by the compiler's own runtime is not ADR-0011's case. The record gives the leads both ways (O6's sentence on a panic, ADR-0008, O5 and Z2 for "departed"; ADR-0011's sentence, O2, and the environment as the cause for "outside"). Three reasons: an answer would decide ADR-0011's open question in another case; nothing proposed here needs it; and VTX-011 already keeps its fixtures off the file-size reading.
2. **W3 is a defect, not an answer**, and its recommendation is (b): leave it unfixed in VTX-026 (the coordinator's choice, with a reviewer agent's approval) and release v0.1 with it as a known limitation (the owner's decision). If it is to be fixed, (c), code before the runtime, put forward as a first-row amendment of X3, and of W2 if W2 is accepted by then. (a) would withdraw C13 and the statuses it keeps for every compiler. (e), a launcher, works as a prototype (E22) but fixes the case only for whoever runs the launcher, and would amend W2 too.
3. **W2 (c) over (b).** (b) would require every compiler to open `/dev/null` on a closed descriptor, which gives one testable outcome but amends C2's accepted "0 or 2" to 0, and E15 shows that this command would not give that outcome where something else is at `/dev/null`. (c) names both outcomes and follows C2's way of leaving a case open. Its limits can be tested by VTX-011.
4. **W2's wording:** "the file that the name `/dev/null` leads to" or, "if the compiler gained privilege when it was started because of the set-user-ID or set-group-ID mode bit or the file capabilities of its executable file", "a file that the operating system, or the C library that the compiler's executable is linked with, opened there". The second phrase covers the case POSIX names, as the `execve(2)` manual page gives it, and file capabilities, which `ld.so(8)` and `getauxval(3)` put in the same loader mode (E23). What the loader then does is argued, not run. It is tied to that case so that a language runtime's own start-up file is not covered (R2-2). It leaves out a security module, which `ld.so(8)` names as another way into that mode; the record says so, and a reviewer should weigh it. The example's condition heads its sentence (R2-1).
5. **W2's sentence no longer names Rust's runtime** (the reviewer's question on `6ce9f6a`, answered in the record).
6. **W2's sentence constrains the descriptor "when the compiler opens the source and when it looks at the output path".** This rules out a compiler's own source or temporary file being named by `/dev/stdin` or a link to `/proc/self/fd/N`. It does not cover a line meant for standard error landing in a file of the compiler's own, which the record leaves to C13.
7. **W1 is second row.** It records readings. A guardian may find that one of them, such as C2's "0 or 2" read as leaving the case open, is a question of its own; the guardian agent of `43b98dc` found that the fourth item was, and it is restricted.
8. **Which record W2's acceptance needs is open.** The record states the skill's third row, `GOVERNANCE.md`'s sentence and the precedent of ADR-0010 and ADR-0011, and that the coordinator reports having put the question to the owner, who had not answered.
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
| E19 | the same between `7ed51a8` and `43b98dc`, for the third revision | (inline `git diff --stat`) | `e19-sources-unchanged-r3.txt` |
| E13 | third revision: W2's paragraph alone, the one order left; checks that the record quotes no text for W3 | `e13/apply-r3.py`, `e13-apply-r3.sh` | `e13-apply-r3.txt`, on the record as committed; `e13-apply-r3-draft.txt` on a draft, the same output; directories `e13/run-r3-*` |
| E20 | no `/dev/null`: `check` of a source one byte over the limit with nothing, each of 0, 1, 2 and all three closed; and the pairs 0-1, 0-2, 1-2 with four command lines each | `g1-too-large.sh` and `g1-inner.sh`; `g4-pairs.sh` and `g4-inner.sh` | `g1-too-large.txt`, `g4-pairs.txt`; directories `g1/`, `g4/` |
| E21 | option (c): the reviewer agent's prototype, copied unchanged from its `protoc.rs`, built and run with no `/dev/null` and 0, 1, 2 or all three closed | `g2/build.sh`, `g2-protoc.sh`, `g2-inner.sh` | `g2/build.txt`, `g2-protoc-run2.txt`; directory `g2/run2/`. `g2-protoc.txt` is a first run with a wrong path (see "Correctness/security review notes") |
| E13 | fourth revision: W2's paragraph as reworded (privilege named, the compiler's C library), alone | `e13/apply-r3.py`, `e13-apply-r3.sh`, unchanged | `e13-apply-r4.txt`, on the record as committed; `e13-apply-r4-draft.txt` on a draft; directories `e13/run-r3-r4draft`, `e13/run-r3-r4final` |
| E23 | what the installed manual pages say starts the loader's secure-execution mode: `execve(2)`, `getauxval(3)` (`AT_SECURE`), `capabilities(7)`, `ld.so(8)` | `e8-privilege-man.sh`, `e8-privilege-man-context.sh` | `e8-privilege-man.txt`, `e8-privilege-man-context.txt` |
| E22 | option (e): a launcher, a dash script, run with no `/dev/null` and with `/dev` in place, 35 command lines each; 200 runs of `--help` timed directly and through it | `g3/launcher.sh`, `g3-launcher.sh`, `g3-inner.sh` | `g3-launcher.txt`; directories `g3/nodev/`, `g3/dev/` |

**`orchestration/checks.sh`.** Run in the worktree as `orchestration/checks.sh > <log> 2>&1; echo "exit $?"`, with `CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0` set to keep the scratch `tmpfs` small. The output at each commit is in the report to the coordinator, and the log is kept in the directory as `checks-<SHA>.log`.

## Skipped tests and why
- **No test of the command.** The proposed answers need no code. A step of tests only, pinning this command's choice between W2's outcomes, is in ADR-0012's "Follow-up" for the coordinator to brief.
- **Nothing was run as root**, so the case of `-o /dev/stdout` as root is argued in the record, not run.
- **No compiler without the Rust runtime** was run. A C program stands for what the kernel gives one (E5, E17).
- **Nothing set-user-ID** was run: `/tmp` here is mounted `nosuid`, as the reviewer agent reports, and I did not look for another way. E16 stands in for it as far as the command's side goes.
- **W3's option (c)** was not built in the command. The reviewer agent's prototype of it was run again (E21).
- **W3's option (e)** was run only as a prototype (E22), not added to the repository.
- **No test of the case with descriptor 0 or 1 closed, with or without standard error,** could pin a status where `/dev/null` cannot be opened: the record leaves that reading open.

## Correctness/security review notes
- **A process slip.** While `e1-case.sh` was being written, it was run four times as `./e1-case.sh …` without `orchestration/capped`. Each ran the built `vertex` once, under `timeout -k 2 10`. Their outputs are not used. Every later run went through `capped`.
- **The probes of E12 touched the worktree.** An untracked Rust file under `tools/cli/src/` was moved to the worktree's ignored `target/probe-026/` after its run, and `tools/cli/src/main.rs` was restored with `git restore` (see "Implementation and files changed").
- **Prototypes with `unsafe`** (E4) were built with `rustc` in the scratch directory and never entered the workspace.
- **E7, E14 and E15** used user and mount namespaces (`unshare -r -m`), with a `tmpfs` over `/dev` or a bind mount over `/dev/null` inside them. Nothing outside the namespaces changed.
- **A slip in E13's second script.** `e13-apply-r2.sh` as first written made its new directory but changed into `e13/run1`, the first revision's first E13 directory, and overwrote the three working copies there with the same kind of files from this revision. Nothing was deleted. The first revision's kept E13 output, `e13-apply.txt`, was not touched. The script was corrected and run again into a fresh directory; `e13-apply-r2-run3.txt` is the output this revision uses.
- **A slip in E21.** `g2-inner.sh` as first written copied `ok.vtx` from the wrong directory, so the prototype was started under a shell that could not open its standard input; `g2-protoc.txt` holds that run, which is not used. The script was corrected and run again into a fresh directory, `g2/run2/`, and `g2-protoc-run2.txt` is the output used.
- **The reviewer agent's tools were only read.** `protoc.rs` was copied into `g2/` and `cmp` found the copy identical; nothing in `review-67-tools/` was changed or run from there.
- **W3's new text was drafted in a scratch file**, `w3-r3.md` in the directory, and spliced into the record by a short Python program that checked its anchors.
- **E16 is not a set-user-ID run.** It shows what the command does with the descriptors glibc is argued to give such a process, not that glibc gives them.

## Known limitations and outstanding questions
- **The case stays open between two outcomes** under W2 (c). ADR-0012's "The limitation for a user of v0.1" gives the statement VTX-011 carries, in a form for each way the answers may be accepted.
- **The command departs from C13 where `/dev/null` cannot be opened and standard error is closed with 0 and 1 open** (E14, E20): issue #69. If it is left unfixed, as W3 recommends, that stays so in v0.1, and the limitation says so. With descriptor 0 or 1 closed there, with or without standard error, it is ended the same way, and whether that departs from the statuses is ADR-0011's open question, which the record does not answer.
- **The command conforms to W2 because the runtime opens `/dev/null` before `main`,** which is observed (E2) and not documented (E10).
- **Not established** (ADR-0012 lists them): nothing run as root; nothing set-user-ID, with file capabilities or under a security module, and glibc's source not read; whether W2 should name a security module; no compiler without the runtime; W3's option (c) built only as the reviewer agent's prototype, and (e) only as mine; whether the statuses reach a compiler ended by a signal, left open by choice; where the command blocks with a FIFO at `/dev/null`; other files at `/dev/null` than E15's; the runtime's source not read; that safe code cannot tell, beyond the methods tried; how uutils `timeout` runs code before the runtime; POSIX's own text; bash's report of SIGABRT; any system but Linux 7.0.0-43, x86-64, glibc 2.43.
- **Silences of the accepted text found beyond the task's question:**
  - nothing says when a path's meaning is fixed, beyond C8's and C9's "when it looks just before the rename";
  - C12's list of resources (memory, time, threads, processes) does not name files or descriptors. With standard error closed and 0 and 1 open that does not leave W3's case undecided, as the first revision of this handoff said: C13 decides it (F1). With descriptor 0 or 1 closed, with or without standard error, the text does not say whether its statuses reach a compiler that a signal ends, which ADR-0011 records as open for SIGXFSZ;
  - nothing says what a compiler does with a source that blocks when read, such as a FIFO nobody writes (E15);
  - section 6.3 names Rust in normative text ("a Rust panic"). W2's sentence no longer does;
  - whether `check /dev/stdout` with standard output a pipe that the compiler itself would write could block was not looked into, and was not run.

## Review findings and resolution
At `6ce9f6a`, pull request #67, a Claude reviewer agent requested changes; the coordinator reproduced F1 and accepted F1 to F3. Same-vendor agent review, not an independent one. Each finding was tested by a run of my own before the sentences it touches were changed:
- **F1 (blocks).** Run: E14. Changed in the second revision: the record said the text decides the case ("What the accepted text says", "What is left", W3); W1 was qualified; W3 proposed (b), no change of text and the departure recorded as a defect, with (a) kept as an option that lists every record it would amend (O6, C2, C4, C7, C8, C9, C13, C17, C18, C16's order, Z4); Supersedes, Amendments, the limitation and its variants, Follow-up and Consequences followed; this handoff's line on C12 was corrected. The third revision restricts the claim to C13's cases and recasts W3 (below).
- **F2.** Runs: E15 and E16. Changed in the second revision: W2's text named "the file that the name `/dev/null` leads to" or "a file that the system opened there when it started the compiler", its example is qualified, option (c)'s claim on status 0 is restated, the limitation covers other files and the argued set-user-ID case, and option (b) notes that this command would miss (b)'s outcome too.
- **F3.** Run: E17. Changed: the "Without the runtime" cells for `-o l1`, `-o lout` and `-o l2` give C8's status 2 for the source as one outcome.
- **The reviewer's questions.** VTX-011 may assert (c)'s limits (option (c), Follow-up 4). The clause naming Rust's runtime is out of W2's sentence, for the reasons given under W2. `-o l3` (E18) is recorded as outside W2 and decided by C9.

At `43b98dc`, a Claude specification guardian agent did not pass the head, and the reviewer agent of `6ce9f6a` approved it with nonblocking suggestions, R2-1 to R2-4; it returned before the guardian agent's report was posted. The coordinator accepted the guardian agent's points and R2-1 to R2-3, took the guardian agent's form for W3 over the reviewer agent's reading of (b) as second row, and sent back a launcher to weigh. Same-vendor agent reviews, not independent ones. What this revision does:
- **W1's fourth item, and the claim wherever it was made, went beyond the sentences for descriptors 0 and 1** (guardian). Chosen: restrict to C13's cases, not argue an answer of its own; the reasons are in the record and in decision 1 above. Runs: E20 (a source over the limit; the pairs of closed descriptors E14 did not run). Changed: the new subsection "Where `/dev/null` cannot be opened" in the record's context, "What is left", W1's status, answer, fourth item and "Why the second row", W3's "Against the accepted text", the limitation's last paragraph, Follow-up 4, Consequences, Not established.
- **W3 is not an answer** (guardian). Recast as a defect, issue #69, with options (a) to (e), costs, a recommendation and who decides what. Runs: E21 (option (c)'s prototype, the reviewer agent's, again), E22 (option (e), a launcher). Changed: W3, the status lines, "Decision authority", "Supersedes", "Amendments", "Follow-up", "Consequences", "Applying the texts" and this handoff. The draft text of option (a) is withdrawn.
- **The sentence on an RFC was not accurate** (guardian). "Decision authority" states the skill's third row, `GOVERNANCE.md`'s sentence and the precedent, and that the question is open with the owner, as the coordinator reports.
- **W2's wordings** (guardian; R2-1; R2-2): "the operating system"; the example's condition heads its sentence; the privilege clause tied to "the operating system or its C library"; the limitation says "gains privilege". Run: E13 again, W2 alone, the one order left.
- **R2-3:** Z2 joins the statuses C13 keeps; O5 joins the weighing of the open case, and option (a)'s list under the one reading.
- **R2-4** is about the pull request's description, which is the coordinator's; nothing here changes it.

At `f31f127`, the guardian agent did not pass the head and the reviewer agent requested changes, R3-1 to R3-4, both for the same reason, each without the other's report: the claim that C13 decides every case with standard error closed, "alone or with others", goes too far where 0 or 1 is closed as well. The reviewer agent withdrew the wider reading of its own F1 at `6ce9f6a` ("My F1 at `6ce9f6a` went too far"). The coordinator accepted every point and asked for W2's two wordings now. Same-vendor agent reviews, not independent ones. What this revision does:
- **R3-1 and the guardian agent's point 1.** The claim is narrowed to standard error closed with 0 and 1 open, with the reason, everywhere the reports listed and in the places they did not (listed in the record's "Review"). The rows of E14 and E20 with two or three descriptors closed, and the reviewer agent's run (`ns-inner4.sh`, read, not run), were checked against the new wording. No new run: E14 already has the ten command lines with nothing closed and with only standard error closed, in the same namespace.
- **R3-2.** The sentence on the reviewer agent's report of `43b98dc` separates what it ran from what it argued, and says "no route inside the compiled command".
- **R3-3.** Option (d) amends O5, O6's table and Z2 under either reading with 0 or 1 closed; C2's 0 and Z4's 3 added by me on the same argument.
- **The guardian agent's point 3.** The skill's first-row record, "RFC under `docs/` as `AGENTS.md` describes", is quoted in "Decision authority".
- **The guardian agent's point 4.** W2's privilege clause names the set-user-ID and set-group-ID mode bits and file capabilities, and the C library is the compiler's. Runs: E23 (the manual pages), E13 again on the changed text.
- **R3-4** is the coordinator's (the description).

## Next ready tasks and blockers
1. Pull request #67: a specification guardian's report and a reviewer agent's review of this revision.
2. After it merges as Proposed: the acceptance in a pull request of its own. W2's text and the header are applied to section 6.3 as "Applying the texts" says. W1 is second row; W2 is first row, with a report to the owner, in the record the owner's answer on an RFC settles. W3 has nothing to accept.
3. The coordinator's choice, with a reviewer agent's approval, whether VTX-026 leaves the defect of issue #69 unfixed, as the record recommends. Code only if an accepted answer or a chosen fix needs it; under W2 (c), with the defect left, none is needed. A step of tests only is optional and the coordinator's call.
4. VTX-011 carries the limitation statement that matches what is accepted, and the release decision on the defect reaches the owner with its evidence.

## Owner approval if applicable
W2 is a first-row answer: when it is put forward for acceptance, the owner is told and may overrule it, and the owner's answer on whether it needs an RFC is pending. The defect of W3 leaves v0.1 departing from C13 where `/dev/null` cannot be opened, which is the owner's to accept or refuse at the release gate (`CLAUDE.md`, rule 8). Options (a), (c) and (d), if ever put forward, are first-row answers with the owner told. Nothing is asked of the owner in this step.
