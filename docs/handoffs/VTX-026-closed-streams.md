# Engineering handoff — VTX-026, a standard stream closed when the compiler starts: decision record

Task ID: VTX-026
Primary: Claude (implementer agent)
Reviewer: all same-vendor agent reviews, not independent ones.
- First step, pull request #67, merged as `c3c769c`: a Claude reviewer agent requested changes on `6ce9f6a` (F1 to F3). On `43b98dc` a Claude specification guardian agent did not pass the head and the same reviewer agent approved it with nonblocking suggestions (R2-1 to R2-4). On `f31f127` the guardian agent did not pass the head and the reviewer agent requested changes (R3-1 to R3-4). On `05fa18e` the guardian agent found that the record may merge as Proposed once a reviewer agent approves that head, and the reviewer agent approved it with nonblocking suggestions (R4-1 to R4-3).
- Second step, pull request #71 (the number is the coordinator's; the pull request was not open when this was written, `gh pr view 71` found none): no agent has reviewed this revision.

Branch: `docs/VTX-026-w1-accepted`
Base SHA: `c3c769c` (`main`, the merge of pull request #67), with the coordinator's board commit `59b845d` on top, on which this revision is made.
Head SHA: the commit that adds this revision. The coordinator records the head in the board.
Status: second step, for review. ADR-0012 has two answers and one defect that is not an answer:
- W1, second row, what the accepted text already decides: put forward for acceptance in pull request #71. It is accepted, and in force, once that pull request merges, and not before, on a specification guardian's verdict and a reviewer agent's approval of its exact head. Before it was put forward, every item was read again against its sentence, and five were narrowed; none is left Proposed.
- W2, first row: stays Proposed. Its privilege clause now takes the guardian agent's wording of `05fa18e`, without a list of triggers, and its example's condition follows it. Which record its acceptance needs is with the owner (issue #70; the board's `blocker`).
- W3, not an answer: the defect of issue #69, with the wording issue #70 owes (R4-2; option (d)).

## Scope and acceptance criteria
The board's acceptance of VTX-026 (quoted in part):

> A record of its own, ADR-0012, says for each of the three streams what the accepted text and the answers of ADR-0010 already decide (C2's text on a closed standard output and C13 on standard error, as accepted), proposes an answer for what is left, with the options and what each costs, through .claude/skills/vertex-rfc/SKILL.md, and merges as Proposed in its own pull request. The acceptance, with any specification text, merges in its own pull request before any code is written; the command changes, tests first, only if the accepted answer needs it.

The first step, the record as Proposed, merged in pull request #67. This second step:
- **puts W1 forward** for acceptance, by the second row, worded so that its status is true before and after the merge, in the manner of ADR-0011's amendment of X3 put forward in pull request #66;
- **makes the changes owed by issue #70** with the record's next change: W1's second item; W2's privilege clause against the security-module gap, with its example, its note, "Not established" and the limitation statement; W3's status line (R4-2); option (d) in "Supersedes" and its C16 order;
- **brings up to date** "Decision authority", "Follow-up", "Reviewers", "Decision evidence" and "Review" with what has happened since `05fa18e`.

What it writes: `docs/decisions/0012-closed-standard-streams.md` and this file. What it does not write: no code, nothing under `tools/cli/`, no specification text, not the board, not ADR-0010 or ADR-0011. W2 is not put forward, and its text is not applied.

**The task is not done.** It is done when W2 is accepted, or refused with the reason recorded in ADR-0012, and implemented where an accepted answer changes the command.

## Specification and ADR references
- `docs/specification/language-v0.1.md`, unchanged since `7ed51a8` (`git diff --quiet 7ed51a8 c3c769c` on it exits 0):
  - its header, the lines "Decision authority" and "Decision records";
  - section 6.1: C2's bullet, C3, C4's bullet, O7 ("Both commands first run the four phases of section 6.2 on the source"), O1, O2, C8's and C9's bullets;
  - section 6.2: C5's paragraph and the table of kinds (`missing-main`, `source-too-large`);
  - section 6.3: the table of statuses (O6), C13's paragraph, O6's sentence on panics, Z4's sentences, and the last paragraph (C12 and the sentence after it).
  - The only sentences of the specification that name standard output or standard input are C2's, C3's and C5's (lines 289, 290 and 357 at this base), which W1's second and fifth items rest on.
- ADR-0010: C2, C3, C4, C7, C8, C9, C13, C16 ("So status 3 comes first", checked for option (d)), C17, C18, requirements 1 and 6, its status lines (for form).
- ADR-0011: its header and status lines (for form); the amendment of X3 put forward in pull request #66 ("It is accepted, and in force, once that pull request merges, and not before", read in `git show 7463dd4`); X3, X5, a01; the two readings of a compiler ended by a signal ("Nothing in the text chooses between those two").
- ADR-0006 O2, O5, O6 and O7. ADR-0009 Z2 and Z4. ADR-0008's context and requirement 1.
- Issue #69, the defect, and its comment from the coordinator after pull request #67 merged. Issue #70, what the reports on `05fa18e` left owed. Pull request #67's comments: the reports on `f31f127` and `05fa18e` and the coordinator's dispositions and merge note.
- `.claude/skills/vertex-rfc/SKILL.md` ("Which record"), `.claude/skills/vertex-task/SKILL.md`, `GOVERNANCE.md`, `PILLARS.md`, `AGENTS.md`, `CLAUDE.md` rule 8.
- VTX-026's board object at `59b845d`: `acceptance`, `allowed_paths` and `blocker`.

## Implementation and files changed
- `docs/decisions/0012-closed-standard-streams.md`: the changes listed under "Scope", and in the record's "Review", under the reports on `05fa18e`.
- `docs/handoffs/VTX-026-closed-streams.md`, this file.

Nothing else tracked was changed. `orchestration/checks.sh` built into the worktree's ignored `target/`, as it does in every checkout.

The first commit of this revision, `55d5a5e`, had a code span holding a bar inside a table cell of this file, which splits the cell in a Markdown table; the commit after it rewords that cell and changes nothing else in either file but this paragraph.

## Decisions (accepted vs proposed)
Nothing is accepted by this revision. W1 is put forward; it is accepted only when pull request #71 merges. W2 stays Proposed, and W3 is not an answer.

The decisions a reviewer should question:
1. **How W1's status is worded.** In the header, its status line, "Decision authority", "Decision evidence", "Follow-up" and the date: put forward in pull request #71; "accepted, and in force, once that pull request merges, and not before"; the revision that says so merges only with a guardian's verdict and a reviewer agent's approval of its exact head. That is ADR-0011's form for the amendment of X3 in pull request #66, with the second row's conditions in place of the first's: no report to the owner, which that row does not call for. Nothing says W1 was reviewed or accepted.
2. **Five items of W1 narrowed, none left Proposed.** The second as the guardian agent of `05fa18e` asked ("where `/dev/null` can be opened"; "so its state plays no part" replaced by what the sentences give). Four more, found reading each item against its sentence:
   - the first (C13): a command line whose source or output path names descriptor 2 is taken out, since with standard error open such a path names whatever is open there and C13's "otherwise" gives it no one status; the record's own table already called `check /dev/stderr` and `-o l2` W2's question. This narrowing is carried into the context's paragraph on C13, W3's "Against the accepted text" and the limitation's last paragraph. The defect stands on E14's and E20's command lines, none of which names descriptor 2 (checked in `f1-inner.sh`, `g1-inner.sh` and `g4-inner.sh` of the first step);
   - the third (C2): "where `/dev/null` can be opened", since C2's case under a signal is ADR-0011's open question as well; "decides that the case is open" becomes "allows either";
   - the fifth (standard input): "where `/dev/null` can be opened", and the reason quotes O7, C4, C2 and C3 in place of "C3 makes `-` stand for nothing";
   - the sixth (an output path in `/dev` or `/proc/self/fd`): "whatever the descriptor's state" held only where `/dev/null` can be opened, and the operating system's refusal is made a condition of the item.

   The seventh now quotes C8. The tables' column "The accepted text" is said to be read where `/dev/null` can be opened, and the descriptor-1 cell that carried "its state plays no part" is changed too.
3. **W2's privilege clause: the guardian agent's wording**, "or has open on it a file that the operating system, or the C library that the compiler's executable is linked with, opened there before the compiler's own code ran", over the reviewer agent's widened clause and over leaving the clause and adding the case to the limitation. The record's "Choosing the clause" gives the weighing. In short:
   - leaving the clause would accept text that this command is argued to break with descriptor 0 closed in a security module's start, and in a start whose real and effective IDs differ for a reason other than the executable file's mode bits;
   - the widened clause puts into normative text a mode of the kernel and the C library whose causes `ld.so(8)` lists as "including", and still binds a compiler for a file its own code did not open;
   - the guardian agent's wording names who opened the file and when, so a language runtime's own start-up file and every file the compiler's own code opens stay excluded (R2-2). What it gives up: a file a C library leaves on a closed descriptor in an ordinary start, and, for a compiler whose runtime is its C library, that runtime's start-up file. No C library is known to do so; only glibc on this host was looked at, by E2's trace of an ordinary start.
4. **W2's example's condition** follows the clause: "where `/dev/null` is the null device and neither the operating system nor that C library opened another file there". Under it, descriptor 0 holds nothing or the null device, so status 2 or status 1 for an empty source. The note under the text names descriptor 0 and `/dev/full`: the fourth revision's condition let a security module's start through, where `check /dev/stdin` gives 1 with `source-too-large` (E16), so its status held and its reason did not.
5. **Option (d) amends C16's order** with descriptor 0 or 1 closed, checked against ADR-0010 C16: with code generation failing and an output that C8 or C9 refuses, C16 gives 3, and (d) would require 2. "Supersedes" now says (d) amends C13 and "the statuses it keeps that are not 2".
6. **"Follow-up" orders the steps** as the board's acceptance does: W1 in pull request #71; W2 in a pull request of its own once the owner has said which record it needs; tests and code only after that, since tests are code; VTX-011 carries the limitation.

Earlier decisions that stand, unchanged in this step: W2 (c) over (b); W3 a defect with (b) recommended for VTX-026 and (c) if it is to be fixed; the claim where `/dev/null` cannot be opened restricted to C13's case; which record W2 needs left with the owner; the correction of ADR-0010 C2's reason (E3).

## Exact test commands and observed results
No code changed, so no test of the command was written, and no expectation was written before an implementation. Nothing new was run against the command in this step.

**This step.** Scripts and outputs are in `/tmp/claude-1000/s/949422902579/scratchpad/try-026b/`, a memory-backed `tmpfs` outside the repository that does not outlive the machine's session.

| What | Command | Output |
| --- | --- | --- |
| E13 again, on W2's reworded text: one quoted paragraph, ending `(W2).`; the three new phrases each present once, and `privilege`, `set-user-ID`, `set-group-ID`, `capabilities` and `Security Module` absent from it; the specification the same file at `7ed51a8` and `c3c769c`; the two header texts and the anchor found once each in a copy at `c3c769c`; the 27 rows that begin with a bar and a backtick unchanged; the only changes at lines 4 to 5 and one insertion at line 401, inside section 6.3 (lines 391 to 406) | `orchestration/capped sh e13-apply-r5.sh <name>`, with `VERTEX_SECONDS=60`; the script runs `e13/apply-r5.py` with `/usr/bin/python3.14 -I` on a copy of the record taken from the worktree | `e13-apply-r5-draft.txt` on a draft; `e13-apply-r5-final.txt` on the record as committed, whose copy is `e13/run-r5-final/record.md`. The report to the coordinator gives `cmp` of that copy against the committed record |
| The manual pages on secure-execution mode | read again from the first step's kept output, `try-026/e8-privilege-man.txt` (E23): `ld.so(8)` "may have a nonzero value for various reasons, including", its three bullets, and `getauxval(3)` on `AT_SECURE` | not run again |
| Issues #69 and #70 and pull request #67's comments | `gh issue view N --repo CDierolf/vertex --json title,body,state,comments` and `gh pr view 67 --repo CDierolf/vertex --json comments`, read-only | `issue69.txt`, `issue70.txt`, `pr67.txt` |
| Whether pull request #71 exists | `gh pr view 71 --repo CDierolf/vertex --json number,state` | "Could not resolve to a PullRequest with the number of 71" |
| The revisions named in the record | `git cat-file -t` of `735b4b7`, `05fa18e`, `f31f127`, `2c9455f`, `c3c769c`; `git diff --stat 735b4b7 05fa18e`; `git diff --quiet 05fa18e c3c769c` on the record and this file | each a commit; `05fa18e` changes only `orchestration/tasks/board.json` (one line) after `735b4b7`; the record and this file the same at `05fa18e` and `c3c769c` (exit 0) |
| Which revision introduced each privilege wording | `git show <rev>:docs/decisions/0012-closed-standard-streams.md`, searched | "gained privilege" absent at `5172345`; the clause "if the compiler gained privilege when it was started, … the operating system or its C library" at `2c9455f`; the three ways at `735b4b7` |
| The history paragraphs of "Review" that said "this revision" for an earlier one | `/usr/bin/python3.14 -I fix-history.py <record>`, which replaces five sentences, each found once | printed `1` for each of the five, then `written` |

**`orchestration/checks.sh`.** Run in the worktree as `orchestration/checks.sh > <log> 2>&1; echo "exit $?"`, with `CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0`. The log at the head is kept as `try-026b/checks-<SHA>.log`, and the report to the coordinator gives its pass, FAIL and revision lines.

**The first step's evidence**, E1 to E23, is in `/tmp/claude-1000/s/949422902579/scratchpad/try-026/`, read only in this step. Every run of the command, of a prototype or of another program whose output ADR-0012 uses went through `orchestration/capped`; E9 and E19 are reads of the repository with `grep` and `git`.

| Run | What it shows | Script | Output |
| --- | --- | --- | --- |
| build | the command at `7ed51a8`, debug, `CARGO_PROFILE_DEV_DEBUG=0`; `bin/vertex` has SHA-256 `52b4471a98edde825cbc5d34b9421bf39d98c0a31668508f5579c3717f941051` | (inline, `orchestration/capped cargo build --locked -p vertex-cli`) | `build.txt`, `build-head.txt` |
| host | kernel, uid, shells, toolchain, tools, the links in `/dev` | `env.sh` | `env.txt` |
| E1 | the matrix: 50 command lines × none, 0, 1, 2 and all three closed, 250 cases | `e1-matrix.sh`, which runs `e1-case.sh` per case | `e1-matrix.txt`; directories `e1/matrix/` |
| E2 | traces: the runtime's `poll` and `openat` of `/dev/null`; `0</dev/null`; `--help` with 1 closed; `-o l1` with 1 closed; a diagnostic with 2 closed; all three closed; the order of calls; `-o l2`; outputs in `/dev` and `/proc/self/fd` | `e2-trace.sh`, `e2-order.sh`, `e2-l2.sh`, `e2-dev-output.sh` | `e2-trace.txt`, `e2-order.txt`, `e2-l2.txt`, `e2-dev-output.txt`; `e2/*.strace` |
| E3 | what a program with `#![forbid(unsafe_code)]` sees on 0, 1 and 2, four ways each | `e3/observe.rs`, `e3/build.sh`, `e3-observe.sh` | `e3-observe.txt` |
| E4 | a function in `.init_array`; `#![no_main]`; the report opened first; the attributes refused without `unsafe(...)`; `sanitize` | `e4/*.rs`, `e4/build.sh`, `e4/build-sanitize.sh`, `e4/plain-attributes.sh`, `e4-prototypes.sh`, `e4-sanitize.sh` | `e4-prototypes.txt`, `e4-prototypes-report-opened-first.txt`, `e4-plain-attributes.txt`, `e4/build-sanitize.txt`, `e4-sanitize.txt` |
| E5 | what the kernel gives a C program with no start-up code of its own | `e5/kernel.c`, `e5/build.sh`, `e5-kernel.sh` | `e5-kernel.txt` |
| E6 | gcc, rustc, Python, uutils `cat`, dash and bash given `/dev/stdin` with 0 closed; why the `python3` shim's run exited 0 | `e6-others.sh`, `e6-python-trace.sh` | `e6-others.txt`, `e6-others-asdf-shim.txt`, `e6-python-trace.txt`, `e6/python3.strace` |
| E7 | no `/dev/null`: the runtime aborts | `e7-no-dev-null.sh` | `e7-no-dev-null.txt`, `e7/run2/` |
| E8 | the `execve(2)` manual page's note on POSIX | `e8-execve-man.sh` | `e8-execve-man.txt` |
| E9 | which tests of `tools/cli/tests/` close a descriptor | (inline `grep` at `7ed51a8`) | `e9-existing-tests.txt` |
| E10 | the installed `std` documentation searched for `/dev/null`; the installed components | `e10/lib.rs`, `e10/render.sh` | `e10-std-docs.txt`, `e10-toolchain-components.txt` |
| E11 | what uutils `env`, `nice` and `timeout` pass on | `e11-between.sh`, `e11-timeout-trace.sh` | `e11-between.txt`, `e11-timeout-trace.txt` |
| E12 | the lint table and the test of the sources refuse a function in `.init_array` | (inline; `e12-commands.txt`; the probe `e12-probe.rs`) | `e12-forbid.txt`, `e12-rules-test.txt` |
| E13 | W2's text and the header applied to copies of the specification at `7ed51a8`, for the first four revisions | `e13/apply.py`, `e13/apply-r2.py`, `e13/apply-r3.py` and their scripts | `e13-apply.txt`, `e13-apply-r2-run3.txt`, `e13-apply-r3.txt`, `e13-apply-r4.txt` |
| E14 | no `/dev/null`: ten command lines with nothing closed, each of 0, 1 and 2 closed, and all three | `f1-no-dev-null.sh`, `f1-inner.sh` | `f1-no-dev-null.txt`; directories `f1/` |
| E15 | a regular file holding a program, a FIFO and `/dev/zero` bound over `/dev/null` | `f2-dev-null-other.sh`, `f2-inner.sh` | `f2-dev-null-other.txt`; directories `f2/` |
| E16 | the command given `/dev/full` for writing on 0 and `/dev/null` for reading on 1 and 2, by dash; the two names in this host's loader; glibc 2.43 | `f2-secure-descriptors.sh` | `f2-secure-descriptors.txt`; directories `f2-secure/` |
| E17 | a C program opens its source on a closed 1, 2 or 0, and the link then names the source | `f3-kernel-source.sh` | `f3-kernel-source.txt`; `e5/runs-f3/` |
| E18 | `build ok.vtx -o l3`, traced | `l3-own-temp.sh` | `l3-own-temp.txt`; `l3/` |
| E19 | nothing under `tools/`, `compiler/`, `Cargo.toml`, `Cargo.lock` or the specification changed since `7ed51a8` | (inline `git diff --stat`) | `e19-sources-unchanged.txt`, `e19-sources-unchanged-r3.txt` |
| E20 | no `/dev/null`: a source one byte over the limit; the pairs 0-1, 0-2, 1-2 | `g1-too-large.sh`, `g1-inner.sh`, `g4-pairs.sh`, `g4-inner.sh` | `g1-too-large.txt`, `g4-pairs.txt`; `g1/`, `g4/` |
| E21 | option (c): the reviewer agent's prototype, unchanged, with no `/dev/null` | `g2/build.sh`, `g2-protoc.sh`, `g2-inner.sh` | `g2/build.txt`, `g2-protoc-run2.txt`; `g2/run2/` |
| E22 | option (e): a launcher, with no `/dev/null` and with `/dev` in place; 200 runs of `--help` timed | `g3/launcher.sh`, `g3-launcher.sh`, `g3-inner.sh` | `g3-launcher.txt`; `g3/nodev/`, `g3/dev/` |
| E23 | what the manual pages say starts secure-execution mode: `execve(2)`, `getauxval(3)`, `capabilities(7)`, `ld.so(8)` | `e8-privilege-man.sh`, `e8-privilege-man-context.sh` | `e8-privilege-man.txt`, `e8-privilege-man-context.txt` |

## Skipped tests and why
- **No test of the command.** This step adds no code, and the board's acceptance puts W2's acceptance, with its specification text, before any code, tests included. A step of tests only, pinning this command's choice between W2's outcomes, is in ADR-0012's "Follow-up" 4, after W2's acceptance.
- **Nothing was run in secure-execution mode**: nothing set-user-ID, set-group-ID, with file capabilities, with real and effective IDs that differ, or under a security module. E16 stands in for it as far as the command's side goes.
- **No C library but glibc** was looked at for what it leaves on a closed descriptor in an ordinary start, which W2's clause now allows.
- **Nothing was run as root**, and no compiler without the Rust runtime was run.
- **W3's options (c) and (e)** were run only as prototypes, in the first step.

## Correctness/security review notes
- **This step ran nothing built by the repository** except `orchestration/checks.sh`, which caps itself. E13's script, which only reads text and `git`, was run under `orchestration/capped` too.
- **Read-only `gh` only.** `gh issue view` and `gh pr view` without `--json` failed with a GraphQL error about Projects (classic) being deprecated; the same reads with `--json` worked. Nothing was posted, pushed or merged.
- **Nothing was deleted.** Scratch files went into the new directory `try-026b/`; the first step's `try-026/` was only read.
- **One scratch program edited the record:** `fix-history.py`, which replaced five sentences of the history in "Review" after checking that each occurs once. Every other change was made one at a time with an editor.
- **E16 is not a run in secure-execution mode.** It shows what the command does with the descriptors glibc is argued to give, not that glibc gives them.

## Known limitations and outstanding questions
- **W2's case stays open between two outcomes** under W2 (c). The limitation statement in ADR-0012 gives what VTX-011 carries, for each way the answers may be accepted.
- **W2's clause allows a C library's own file on a closed descriptor in an ordinary start**, which the fourth revision's clause allowed only in a privileged start. No C library is known to do so; only glibc on this host was looked at.
- **The command departs from C13 where `/dev/null` cannot be opened** and standard error is closed with 0 and 1 open, on every command line run so (issue #69). With 0 or 1 closed there, whether it departs is ADR-0011's open question.
- **The command conforms to W2 because the runtime opens `/dev/null` before `main`,** observed (E2) and not documented (E10).
- **Not established** (ADR-0012 lists them): nothing run in secure-execution mode or as root, and neither glibc's nor the kernel's source read; whether any C library leaves a file of its own on a closed descriptor in an ordinary start; no compiler without the runtime; W3's options (c) and (e) only as prototypes; whether the statuses reach a compiler ended by a signal, left open by choice; where the command blocks with a FIFO at `/dev/null`; other files at `/dev/null`; the runtime's source; that safe code cannot tell, beyond the methods tried, and `/dev/full` not among them; POSIX's own text; bash's report of SIGABRT; any system but Linux 7.0.0-43, x86-64, glibc 2.43.
- **Silences of the accepted text found beyond the task's question** (unchanged from the first step): when a path's meaning is fixed, beyond C8's and C9's "when it looks just before the rename"; C12 does not name files or descriptors; what a compiler does with a source that blocks when read; section 6.3 names Rust in normative text ("a Rust panic"); and whether `check /dev/stdout`, with standard output a pipe that the compiler itself would write, could block was not looked into, nor run.
- **Found in this step:** C13 gives no one status to a command line whose source or output path names descriptor 2 with standard error closed, since "otherwise" changes what that path names. W1 now leaves such command lines to W2; whether C13 was meant to reach them is not said.

## Review findings and resolution
Pull request #67, first step: F1 to F3 at `6ce9f6a`, the guardian agent's points and R2-1 to R2-4 at `43b98dc`, and the guardian agent's points and R3-1 to R3-4 at `f31f127` were each answered by the revision after them; ADR-0012's "Review" says how, finding by finding.

At `05fa18e`, pull request #67: the Claude specification guardian agent found that the record may merge as Proposed once a reviewer agent approves that head, and the Claude reviewer agent approved it with nonblocking suggestions, R4-1 to R4-3. Same-vendor agent reviews, not independent ones. The coordinator merged it as `c3c769c` and put what was owed in issue #70. What this revision does with each:
- **The guardian agent's point 1 (W1's second item):** done, with four more items narrowed (decision 2).
- **R4-1 and the guardian agent's point 3 (W2's clause and a security module):** the guardian agent's wording, the example's condition, the note naming descriptor 0 and `/dev/full`, "Not established", the limitation statement and option (b)'s note (decisions 3 and 4). E13 run again.
- **R4-2:** W3's status line says "in one of its cases".
- **The guardian agent's point 4 (option (d)):** "Supersedes" says "the statuses it keeps that are not 2", and C16's order is added for descriptor 0 or 1 closed, in "Supersedes", option (d) and its row in "Amendments" (decision 5).
- **R4-3:** the pull request's description, which the coordinator reports having corrected; nothing here.

No agent has reviewed this revision.

## Next ready tasks and blockers
1. Pull request #71: a specification guardian's verdict that W1 leaves the meaning of the language alone, and a reviewer agent's review, on its exact head. W1 is accepted when it merges.
2. **Blocked on the owner:** which record W2's acceptance needs (issue #70; the board's `blocker`: "the owner says an ADR is enough, or widens the task's paths for an RFC"). Then W2's acceptance in a pull request of its own, first row, with the owner told; W2's text and the header applied by "Applying the texts" if an ADR is enough.
3. After W2's acceptance: a step of tests only, if the coordinator briefs one; code only if an accepted answer needs it, which W2 (c) does not.
4. The coordinator's choice, with a reviewer agent's approval, whether VTX-026 leaves the defect of issue #69 unfixed, as the record recommends; the owner's at the release gate whether v0.1 ships with it.
5. VTX-011 carries the limitation statement that matches what is accepted.

## Owner approval if applicable
W1 is of the second row: the coordinator accepts it, and the owner is not asked. W2 is of the first row: when it is put forward, the owner is told and may overrule it, and the owner's answer on which record it needs is pending. The defect of W3 leaves v0.1 departing from C13 where `/dev/null` cannot be opened and standard error is closed with 0 and 1 open, which is the owner's to accept or refuse at the release gate (`CLAUDE.md`, rule 8). Nothing is asked of the owner in this step.
