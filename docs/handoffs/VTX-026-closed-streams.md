# Engineering handoff — VTX-026, a standard stream closed when the compiler starts: decision record

Task ID: VTX-026
Primary: Claude (implementer agent)
Reviewer: all same-vendor agent reviews, not independent ones.
- First step, pull request #67, merged as `c3c769c`: a Claude reviewer agent requested changes on `6ce9f6a` (F1 to F3). On `43b98dc` a Claude specification guardian agent did not pass the head and the same reviewer agent approved it with nonblocking suggestions (R2-1 to R2-4). On `f31f127` the guardian agent did not pass the head and the reviewer agent requested changes (R3-1 to R3-4). On `05fa18e` the guardian agent found that the record may merge as Proposed once a reviewer agent approves that head, and the reviewer agent approved it with nonblocking suggestions (R4-1 to R4-3).
- Second step, pull request #71. On `dfe935d` (the first revision, `2bc0d36`, with the coordinator's board commit) a Claude specification guardian agent found it ROUTINE, mergeable once a reviewer agent approves it, and a Claude reviewer agent requested changes (R1 to R4, R1 blocking). Neither is an agent of pull request #67. This revision answers both: no agent had reviewed it when it was written; the reports on it are comments on that pull request.

Branch: `docs/VTX-026-w1-accepted`
Base SHA: `c3c769c` (`main`, the merge of pull request #67). On it: the coordinator's `59b845d`, this step's `55d5a5e` and `2bc0d36`, and the coordinator's `dfe935d` and `249b4d6`, on which this revision is made.
Head SHA: the commit that adds this revision. The coordinator records the head in the board.
Status: second step, for review. ADR-0012 has two answers and one defect that is not an answer:
- W1, second row, what the accepted text already decides: put forward for acceptance in pull request #71. It is accepted, and in force, once that pull request merges, and not before, on a specification guardian's verdict and a reviewer agent's approval of its exact head. Its first item is narrowed again after R1, and its sixth takes R4's condition; none is left Proposed.
- W2, first row: stays Proposed. Which record it needs is answered (the owner: an ADR with the first row's procedure is enough). It now waits for the proposal for the fix of issue #69, with which it is settled. Its clause reads "opened" one way, by who opened the file, and defines the compiler's own code (R2). The gap at C13 that R1 exposed is written into the record under W2, to be closed or stated when W2 is put forward.
- W3, not an answer: the defect of issue #69. The owner has decided that it is fixed before v0.1 is released, with the design left open, so the record's recommendation to leave it unfixed is not taken. The proposal for the fix is a step of its own; the record says what it must weigh and chooses no design.

## Scope and acceptance criteria
The board's acceptance of VTX-026 (quoted in part):

> A record of its own, ADR-0012, says for each of the three streams what the accepted text and the answers of ADR-0010 already decide (C2's text on a closed standard output and C13 on standard error, as accepted), proposes an answer for what is left, with the options and what each costs, through .claude/skills/vertex-rfc/SKILL.md, and merges as Proposed in its own pull request. The acceptance, with any specification text, merges in its own pull request before any code is written; the command changes, tests first, only if the accepted answer needs it.

The first step, the record as Proposed, merged in pull request #67. This second step:
- **puts W1 forward** for acceptance, by the second row, worded so that its status is true before and after the merge, in the manner of ADR-0011's amendment of X3 put forward in pull request #66;
- **makes the changes owed by issue #70** with the record's next change (the revision at `2bc0d36`);
- **answers the reports on `dfe935d`** (this revision): R1 to R4 and the guardian agent's points 1, 3 and 6;
- **records the owner's two answers**, given in the coordinator's session on 2026-12-10 as the coordinator reports: an ADR with the first row's procedure is enough for a first-row answer met while implementing; and the defect of issue #69 is fixed before v0.1 is released, with the design left open;
- **brings up to date** the header, "Decision authority", "Reviewers", "Decision evidence", W2's and W3's status lines, the limitation statement, "Follow-up", "Consequences", "Not established", "Validation" and "Review".

What it writes: `docs/decisions/0012-closed-standard-streams.md` and this file. What it does not write: no code, nothing under `tools/cli/`, no specification text, not the board, not ADR-0010 or ADR-0011. W2 is not put forward, and its text is not applied. The proposal for the fix is not written, and no design is chosen.

**The task is not done.** It is done when the fix of issue #69 is proposed and accepted with W2, by the first row, and implemented, tests first, with W2 accepted or refused with the reason recorded in ADR-0012.

## Specification and ADR references
- `docs/specification/language-v0.1.md`, unchanged since `7ed51a8` (`git diff --quiet 7ed51a8 c3c769c` on it exits 0; `main` is still `c3c769c`):
  - its header, the lines "Decision authority" and "Decision records";
  - section 6.1: C2's bullet, C3, C4's bullet, O7 ("Until those phases have passed, `build` creates no file and reports no error about the output path"), O1, O2, C8's and C9's bullets;
  - section 6.2: C5's paragraph and the table of kinds (`missing-main`, `source-too-large`);
  - section 6.3: the table of statuses (O6), C13's paragraph, O6's sentence on panics, Z4's sentences, and the last paragraph (C12 and the sentence after it).
  - The only sentences of the specification that name standard output or standard input are C2's, C3's and C5's (lines 289, 290 and 357 at this base), which W1's second and fifth items rest on.
- ADR-0010: C2, C3, C4, C7, C8, C9, C13, C16 ("So status 3 comes first", for option (d) and now for W1's first item), C17, C18, requirements 1 and 6, its status lines (for form).
- ADR-0011: its header and status lines (for form); the amendment of X3 put forward in pull request #66; X3, X5, a01; "C13's sentence has no exception" and the two readings of a compiler ended by a signal ("Nothing in the text chooses between those two"), read again for the gap at C13.
- ADR-0006 O2, O5, O6 and O7. ADR-0009 Z2 and Z4. ADR-0008's context and requirement 1.
- Issue #69: the defect, its comment headed "Owner direction / ChatGPT technical recommendation", and the coordinator's dispositions on it, which give the owner's two answers and accept the requirements the record's "The proposal for the fix" cites by number. Issue #70. Pull request #67's comments. Pull request #71's comments: the two reports on `dfe935d` and the coordinator's dispositions.
- The reviewer agent's kept runs for R1, read only: `/tmp/claude-1000/s/949422902579/scratchpad/review-71-tools/` (`p3-l2.txt`, `ns71.txt`, `ns71b.txt`).
- `.claude/skills/vertex-rfc/SKILL.md` ("Which record"), `.claude/skills/vertex-task/SKILL.md`, `GOVERNANCE.md`, `PILLARS.md`, `AGENTS.md`, `CLAUDE.md` rule 8.
- VTX-026's board object at `249b4d6`: `acceptance`, `allowed_paths` and `blocker` (the record quotes the blocker's first sentence).

## Implementation and files changed
- `docs/decisions/0012-closed-standard-streams.md`: the changes listed under "Scope", and in the record's "Review", under the reports on `05fa18e` (the revision at `2bc0d36`) and on `dfe935d` (this revision).
- `docs/handoffs/VTX-026-closed-streams.md`, this file, rewritten for this revision.

Nothing else tracked was changed. `orchestration/checks.sh` and the build for E24 used the worktree's ignored `target/`, as every checkout does.

The first commit of the second step, `55d5a5e`, had a code span holding a bar inside a table cell of this file; `2bc0d36` reworded that cell.

## Decisions (accepted vs proposed)
Nothing is accepted by this revision. W1 is put forward; it is accepted only when pull request #71 merges. W2 stays Proposed, and W3 is not an answer.

The decisions a reviewer should question:
1. **How W1's status is worded** (unchanged since `2bc0d36`): put forward in pull request #71; "accepted, and in force, once that pull request merges, and not before", in ADR-0011's form of pull request #66, with the second row's conditions. Nothing says W1 was reviewed or accepted.
2. **W1's first item, narrowed again (R1).** It excepts only a command line whose status, with standard error open, depends on what a path that names descriptor 2 names: a source path that names it, or an output path that names it with a source that passes the four phases and whose code is generated. Where the status is settled before the output path matters, C13 decides it: 1 for a source the phases reject (O7), 2 for one that cannot be read, 3 for a failure of code generation (C16, argued, not run). E24 is my run of the claim: `build bad.vtx -o l2` and `build missing.vtx -o l2` gave 1 and 2 with each standard error tried, and 134 with it closed where `/dev/null` cannot be opened, so W3 counts them as departures. An output path that is `/dev/stderr` itself is left to the sixth item. Carried to every place R1 listed: the record's context history and C13 paragraph, W1's first item, "Why the second row", W3's "Against the accepted text" and "What a user would see change", and this file's decision and limitation. Carried to places R1 did not list: W1's answer ("on every command line run so that C13 decides"), "What is left", option (b)'s cost, the limitation statement's first and last paragraphs, "Follow-up" 5, "Consequences", the record's note on `05fa18e` in "Review", and this file's "Status", "Known limitations" and "Review findings".
3. **The gap at C13, stated, not decided** (the guardian agent's point 1). Under W2, "A gap at C13": for those command lines C13's "otherwise" names no one status, so it does not say which status it keeps, nor whether an end by a signal departs there; W2's "follows from that by sections 6.1 to 6.3" takes in C13. W2 must close or state it when it is put forward. W3 counts the aborts of `check l2` and `build ok.vtx -o l2` neither as departures nor as conforming.
4. **W2's clause: one reading of "opened" (R2).** "Opened there of its own accord before any of the compiler's own code ran", and a sentence defining that code: everything in the process except the C library, whose dynamic loader is part of it; a language runtime's start-up is the compiler's own; a file opened at that code's request, through the C library or not, is not opened of the C library's or the operating system's own accord. Both "of its own accord" and the time are kept; either alone would keep out R2-2's runtime file, and the pair also keeps out a file the C library opens on its own once the compiler runs. The coordinator offered either form; I took both. For a compiler written in C, its runtime's start-up is the C library's, and the record counts that among what the clause gives up, with a file the operating system opens in an ordinary start (binfmt_misc, a lead not run).
5. **W2's example:** "a file other than the null device" in place of "another file" (the guardian agent's point 3).
6. **W1's sixth item and item 5's heading (R4; the guardian agent's minor point).** The sixth takes "for a source that passes the four phases and whose code is generated"; item 5's heading says "no source or output path".
7. **The recommendation kept, and marked not taken.** W3's weighing of (b) is left as written, headed as made in pull request #67 and kept at `2bc0d36`, and a paragraph after it records the owner's release decision, that the reasons for (b) stand as facts the owner weighed otherwise, and that (c) is the record's view and not a choice of design.
8. **"The proposal for the fix" lists what to weigh, citing issue #69's dispositions by number** (points 1, 3 to 10): the options again; placement against the real start-up sequence; what a descriptor closed at the start holds, which decides W2's text; failures of the start-up itself; `unsafe` and X3 by the first row first; ADR-0011's open question made moot and not decided; the evidence; issue #69 open until a verified fix, and its resolution a board prerequisite of VTX-011, the coordinator's change. No design is chosen.
9. **"Follow-up" order:** W1 in pull request #71; the proposal for the fix with W2, first row, in this record, before any code; code, tests first; then VTX-011 with what is true at the release gate.
10. **The limitation statement** now says it describes the command until the fix merges; its last paragraph says the defect is to be fixed before v0.1 is released, in place of "which v0.1 does not fix".

## Exact test commands and observed results
No code changed, so no test of the command was written, and no expectation was written before an implementation. E24 is a run of the command for a claim of the record, not a test.

**This revision.** Scripts and outputs are in `/tmp/claude-1000/s/949422902579/scratchpad/try-026b/`, a memory-backed `tmpfs` outside the repository that does not outlive the machine's session. The commands that name `orchestration/` were run from the worktree.

| What | Command | Output |
| --- | --- | --- |
| The binary for E24 | `CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0 CARGO_TARGET_DIR=$PWD/target VERTEX_SECONDS=900 timeout 950 orchestration/capped cargo build --locked -p vertex-cli` at `249b4d6`, then copied to `bin/vertex` | `build.txt`: up to date ("Finished"); `target/debug/vertex` and `bin/vertex` both SHA-256 `52b4471a98edde825cbc5d34b9421bf39d98c0a31668508f5579c3717f941051`, the first step's; `git diff --stat 7ed51a8 249b4d6` of `tools`, `compiler`, `Cargo.toml` and `Cargo.lock` empty |
| E24 with `/dev/null` in place: `build bad.vtx -o l2`, `build missing.vtx -o l2`, `build ok.vtx -o l2`, `check l2`, `build l2 -o out`, with standard error the empty file `e`, `ok.vtx` read-only, `/dev/null`, and closed | `VERTEX_SECONDS=300 timeout 320 orchestration/capped sh ../try-026b/e24-l2.sh devnull` | `e24-l2.txt`, directories `e24/devnull/`: 1 1 1 1; 2 2 2 2; 0 (link replaced) 2 2 2; 1 0 1 1; 1 0 (`out` written) 1 1 |
| E24 without `/dev/null` (`unshare -r -m`, empty `tmpfs` on `/dev`): `check ok.vtx` and the five above, with standard error `e`, `ok.vtx` read-only, and closed | `VERTEX_SECONDS=300 timeout 320 orchestration/capped sh ../try-026b/e24-ns.sh nodev` | `e24-ns.txt`, directories `e24/nodev/`: `/dev` empty; 0 0 134; 1 1 134; 2 2 134; 0 2 134; 1 0 134; 1 0 134; each 134 with "Aborted"; `unshare` status 0 |
| E13 again, on W2's text as changed here: one quoted paragraph ending `(W2).`; six new phrases each present once; `privilege`, `set-user-ID`, `set-group-ID`, `capabilities`, `Security Module`, "opened another file there" and "opened there before the compiler's own code ran" absent from it; the two header texts and the anchor once each in a copy at `c3c769c`; 27 table rows unchanged; changes only at lines 4 to 5 and one insertion at line 401, inside section 6.3 | `timeout 120 orchestration/capped sh ../try-026b/e13-apply-r6.sh <name>`; the script runs `e13/apply-r6.py` with `/usr/bin/python3.14 -I` on a copy of the record taken from the worktree | `e13-apply-r6-draft.txt` on a draft; `e13-apply-r6-final.txt` on the record as committed, whose copy is `e13/run-r6-final/record.md`. The report to the coordinator gives `cmp` of that copy against the committed record |
| Pull request #71's comments and issue #69's last two | `gh pr view 71 --repo CDierolf/vertex --json comments -q …` and `gh issue view 69 --repo CDierolf/vertex --json comments -q …`, read-only | `pr71.txt`, `issue69-last2.txt` |
| VTX-026's board object at `249b4d6` | `python3 -I` reading `orchestration/tasks/board.json` | the `blocker` the record quotes |

**The revision at `2bc0d36`**, in the same directory: E13 by `e13-apply-r5.sh` (`e13-apply-r5-draft.txt`, `e13-apply-r5-final.txt`); E23's manual pages read again from `try-026/e8-privilege-man.txt`; issues #69 and #70 and pull request #67's comments (`issue69.txt`, `issue70.txt`, `pr67.txt`); the revisions named in the record checked with `git cat-file -t` and `git diff`; `fix-history.py`, which replaced five sentences of the record's "Review"; `checks-55d5a5e.log` and `checks-2bc0d36.log`.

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
- **No test of the command.** This step adds no code, and the board's acceptance puts the acceptance, with its specification text, before any code, tests included. The tests of the fix, and of W2's outcomes, come after the proposal for the fix and W2 are accepted (ADR-0012, "Follow-up" 3 and 4).
- **A failure of code generation with an output path that names descriptor 2** was not run: no source that makes code generation fail was tried. W1's first item argues status 3 there from C16.
- **binfmt_misc's open-binary flag**, the reviewer agent's lead for a file the operating system opens in an ordinary start, was not run, nor any binfmt_misc entry read.
- **Nothing was run in secure-execution mode**: nothing set-user-ID, set-group-ID, with file capabilities, with real and effective IDs that differ, or under a security module. E16 stands in for it as far as the command's side goes.
- **No C library but glibc** was looked at for what it leaves on a closed descriptor in an ordinary start, which W2's clause allows.
- **Nothing was run as root**, and no compiler without the Rust runtime was run.
- **W3's options (c) and (e)** were run only as prototypes, in the first step.

## Correctness/security review notes
- **This revision ran through `orchestration/capped`** the build check, E24's two scripts and E13's script, each under `timeout`; `orchestration/checks.sh` caps itself. E24's namespace run uses `unshare -r -m` inside `capped`, as E14 did.
- **Read-only `gh` only**, with `--json`. Nothing was posted, pushed or merged.
- **Nothing was deleted.** E24 made new directories under `try-026b/e24/`; the reviewer agent's `review-71-tools/` and the first step's `try-026/` were only read.
- **Scratch programs that edited the record** replaced exact phrases after checking that each occurs once (`python3 -I` with an assertion per phrase), and one replaced "Follow-up" items 2 to 5 between two checked lines with `followup-new.md` and another wrote the record's "Review" section for `dfe935d` from `review-dfe935d.md`, both kept in `try-026b/`. Every other change was made one at a time with an editor.
- **E16 is not a run in secure-execution mode.** It shows what the command does with the descriptors glibc is argued to give, not that glibc gives them.

## Known limitations and outstanding questions
- **The gap at C13**, found in this step: for a command line whose status, with standard error open, depends on what a path that names descriptor 2 names, C13 does not say which status it keeps, nor whether an end by a signal departs from it. The record states it under W2 and does not decide it; W2 must close or state it when it is put forward.
- **W2's case stays open between two outcomes** under W2 (c), and what the fixed command holds on a closed descriptor may change W2's text. The limitation statement describes the command until the fix merges.
- **W2's clause allows a file the C library or the operating system opens on a closed descriptor of its own accord in an ordinary start**, which the fourth revision's clause allowed only in a privileged start. No C library is known to do so, and only glibc on this host was looked at; for the operating system there is the binfmt_misc lead, not run.
- **The command departs from C13 where `/dev/null` cannot be opened** and standard error is closed with 0 and 1 open, on every command line run so that C13 decides, `build bad.vtx -o l2` and `build missing.vtx -o l2` included (issue #69; E14, E20, E24). With 0 or 1 closed there, whether it departs is ADR-0011's open question. The owner has decided that it is fixed before v0.1 is released.
- **The command conforms to W2 because the runtime opens `/dev/null` before `main`,** observed (E2) and not documented (E10).
- **Not established** (ADR-0012 lists them): nothing run in secure-execution mode or as root, and neither glibc's nor the kernel's source read; whether any C library or the operating system leaves a file of its own on a closed descriptor in an ordinary start, with binfmt_misc a lead not run; a failure of code generation with `-o l2`; no compiler without the runtime; W3's options (c) and (e) only as prototypes; whether the statuses reach a compiler ended by a signal, left open by choice; where the command blocks with a FIFO at `/dev/null`; other files at `/dev/null`; the runtime's source; that safe code cannot tell, beyond the methods tried; POSIX's own text; bash's report of SIGABRT; any system but Linux 7.0.0-43, x86-64, glibc 2.43.
- **Silences of the accepted text found beyond the task's question** (unchanged from the first step): when a path's meaning is fixed, beyond C8's and C9's "when it looks just before the rename"; C12 does not name files or descriptors; what a compiler does with a source that blocks when read; section 6.3 names Rust in normative text ("a Rust panic"); and whether `check /dev/stdout`, with standard output a pipe that the compiler itself would write, could block was not looked into, nor run.

## Review findings and resolution
Pull request #67, first step: every report was answered by the revision after it, and the reports on `05fa18e` by the revision at `2bc0d36`; ADR-0012's "Review" says how, finding by finding.

At `dfe935d`, pull request #71: the Claude specification guardian agent found it ROUTINE, and the Claude reviewer agent requested changes, R1 to R4. Same-vendor agent reviews, not independent ones. The coordinator accepted every point and did not merge that head. What this revision does with each:
- **R1 (blocking):** W1's first item narrowed, E24 run, carried everywhere (decision 2); W3 counts `build bad.vtx -o l2` and `build missing.vtx -o l2` as departures.
- **The guardian agent's point 1:** the gap at C13 written into the record (decision 3); item 5's heading (decision 6); its lines "broader but not false", the record's 230, 365, 457 and 478 at `dfe935d`, now say what the first item says.
- **R2 and the guardian agent's point 3:** one reading of "opened", the definition, "a file other than the null device", binfmt_misc under "Not established" (decisions 4 and 5). E13 run again.
- **R3 and the guardian agent's point 6:** the record's two lines and this file's say that no agent had reviewed the revision when it was written, and both reports are recorded in "Reviewers", "Decision evidence" and "Review".
- **R4:** W1's sixth item takes the condition (decision 6).
- **The guardian agent's point 5,** the board's `blocker`: the coordinator's, rewritten at `249b4d6`; the record quotes it.

This revision: no agent had reviewed it when it was written; the reports on it are comments on pull request #71.

## Next ready tasks and blockers
1. Pull request #71: a specification guardian's verdict that W1 leaves the meaning of the language alone, the guardian agent's reading of item 1 again as the coordinator asked, and a reviewer agent's review, on its exact head. W1 is accepted when it merges.
2. **The proposal for the fix of issue #69, with W2:** a first-row answer in ADR-0012, with an amendment of ADR-0011 X3 if it is code before the runtime, put forward with a guardian's report, a reviewer agent's approval and the owner told, before any code. It weighs what ADR-0012's "The proposal for the fix" lists, and closes or states the gap at C13. The coordinator briefs it; the board's `blocker` names it.
3. After that merges: the code, tests first, in a namespace without `/dev/null` and with it.
4. VTX-011 carries the limitation statement that is true at the release gate. Issue #69's verified resolution as a prerequisite of the release gate is the coordinator's reviewed change to the board, not made here.

## Owner approval if applicable
The owner answered two questions in the coordinator's session on 2026-12-10, as the coordinator reports on issue #69 and pull request #71: an ADR with the first row's procedure is enough for a first-row answer met while implementing, which settles W2's record; and the defect of issue #69 is fixed before v0.1 is released, with the design left open. W1 is of the second row and the owner is not asked. W2 and the proposal for the fix are of the first row: when they are put forward, the owner is told and may overrule them. Nothing is asked of the owner in this step.
