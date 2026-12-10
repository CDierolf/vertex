# Engineering handoff — VTX-026, a standard stream closed when the compiler starts: decision record

Task ID: VTX-026
Primary: Claude (implementer agent)
Reviewer: none has reported yet. The reviews of the pull request that proposes ADR-0012 will be same-vendor agent reviews, not independent ones.
Branch: `docs/VTX-026-adr-0012-proposed`
Base SHA: `7ed51a8` (`main`)
Head SHA: the commit that adds this handoff, or a later one on this branch. The coordinator records the head in the board.
Status: first step, for review. ADR-0012 is Proposed, with three answers, each Proposed:
- W1, second row: what the accepted text already decides with a descriptor 0, 1 or 2 closed when the compiler starts, and that the command does it.
- W2, first row: a source or output path that names such a descriptor names nothing or `/dev/null`, and the specification says so (option (c)). No code.
- W3, first row: if `/dev/null` cannot be opened there, the compiler may end before it reads the source with none of section 6.3's statuses. No code.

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
  - section 6.1: C2's bullet, C3 and C4, O1, O2, C8's and C9's bullets;
  - section 6.2: C5's paragraph and the table of kinds (`missing-main`);
  - section 6.3: row 2 of the statuses, C13's paragraph, O6's sentence, and the last paragraph (C12 and the sentence after it).
- ADR-0010: C2 (its reasons on a closed standard output), C3, C9 (root and `/dev`), C13, C17, requirements 1 and 6, "Consequences and risks", the review at `adce2e3`, and its line for VTX-011.
- ADR-0011: X3 and its rules (items 1 to 7 of the test of the sources), X5's header change and its change of C13's paragraph, the probe a01.
- ADR-0006 O2 and O6.
- `.claude/skills/vertex-rfc/SKILL.md` ("Which record"), `.claude/skills/vertex-task/SKILL.md` ("Rules that hold everywhere"), `GOVERNANCE.md` ("Delegated engineering authority"), `PILLARS.md`, `AGENTS.md`.

## Implementation and files changed
- `docs/decisions/0012-closed-standard-streams.md`, new, Proposed.
- `docs/handoffs/VTX-026-closed-streams.md`, this file.

Nothing else. `tools/cli/src/main.rs` was changed in the worktree for one probe (E12) and restored with `git restore`; `cmp` against a copy saved before the change found no difference, and `git status --porcelain` printed nothing.

## Decisions (accepted vs proposed)
Nothing is accepted. Every answer is Proposed, and the command is not changed.

The decisions a reviewer should question:
1. **W2 (c) over (b).** (b) would require every compiler to open `/dev/null` on a closed descriptor, which gives one testable outcome but amends C2's accepted "0 or 2" to 0. (c) names both outcomes and follows C2's way of leaving a case open. The record says it is a judgement between the two and that requirement 1 favours (b).
2. **W2's sentence constrains the descriptor "when the compiler opens the source and when it looks at the output path".** This rules out a compiler's own source or temporary file being named by `/dev/stdin` or a link to `/proc/self/fd/N`. It does not cover a line meant for standard error landing in a file of the compiler's own, which the record leaves to C13.
3. **W2's sentence names Rust's runtime** to explain the `/dev/null` outcome. The section names Rust once already, for panics. It could be dropped.
4. **W3 adds a case with no status.** The alternative is a limitation statement only, which leaves the text silent.
5. **W1 is second row.** It records readings. A guardian may find that one of them, such as C2's "0 or 2" read as leaving the case open, is a question of its own.
6. **The anchors.** W2's paragraph goes after C13's paragraph and W3's before O6's sentence, so the order does not depend on which is accepted first. ADR-0011's X5, if it were ever applied before W2, changes W2's anchor sentence; the record says so.
7. **The record keeps first-row answers in an ADR**, as ADR-0010 and ADR-0011 did. The skill's first row names an RFC. The record leaves this to the coordinator.
8. **A correction of ADR-0010 C2's reasons**, without editing ADR-0010: safe code can tell the runtime's `/dev/null` from `>/dev/null` by the descriptor's flags (E3). It cannot tell it from `<>/dev/null` or `subprocess.DEVNULL`, so C2's conclusion stands.

## Exact test commands and observed results
No code changed, so no test of the command was written. No expectation was written before an implementation, since there is none.

**The evidence.** Every run whose output ADR-0012 uses went through `orchestration/capped`. The scripts and their outputs are in the scratch directory `/tmp/claude-1000/s/949422902579/scratchpad/try-026/`, outside the repository. That directory is a memory-backed `tmpfs` and does not outlive the machine's session, so a reviewer who wants them should read them while they exist. "The directory" below means it.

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
| E13 | W2's and W3's paragraphs, taken from the record, and the header applied to copies of the specification at `7ed51a8` in four orders | `e13/apply.py`, `e13-apply.sh` | `e13-apply.txt` (run on the record as committed) |

**`orchestration/checks.sh`.** Run in the worktree as `orchestration/checks.sh > <log> 2>&1; echo "exit $?"`, with `CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0` set to keep the scratch `tmpfs` small. The output at each commit is in the report to the coordinator, and the log is kept in the directory as `checks-<SHA>.log`.

## Skipped tests and why
- **No test of the command.** The proposed answers need no code. A step of tests only, pinning this command's choice between W2's outcomes, is in ADR-0012's "Follow-up" for the coordinator to brief.
- **Nothing was run as root**, so the case of `-o /dev/stdout` as root is argued in the record, not run.
- **No compiler without the Rust runtime** was run. A C program stands for what the kernel gives one (E5).

## Correctness/security review notes
- **A process slip.** While `e1-case.sh` was being written, it was run four times as `./e1-case.sh …` without `orchestration/capped`. Each ran the built `vertex` once, under `timeout -k 2 10`. Their outputs are not used. Every later run went through `capped`.
- **The probes of E12 touched the worktree.** An untracked Rust file under `tools/cli/src/` was moved to the worktree's ignored `target/probe-026/` after its run, and `tools/cli/src/main.rs` was restored with `git restore` (see "Implementation and files changed").
- **Prototypes with `unsafe`** (E4) were built with `rustc` in the scratch directory and never entered the workspace.
- **E7** used a user and mount namespace (`unshare -r -m`) with a `tmpfs` over `/dev` inside it. Nothing outside the namespace changed.

## Known limitations and outstanding questions
- **The case stays open between two outcomes** under W2 (c). ADR-0012's "The limitation for a user of v0.1" gives the statement VTX-011 carries, in a form for each way the answers may be accepted.
- **The command conforms to W2 only while the runtime opens `/dev/null` before `main`,** which is observed (E2) and not documented (E10).
- **Not established** (ADR-0012 lists them): nothing run as root; no compiler without the runtime; the runtime's source not read; that safe code cannot tell, beyond the methods tried; how uutils `timeout` runs code before the runtime; POSIX's own text; bash's report of SIGABRT; W3's case for `build`; any system but Linux 7.0.0-43, x86-64, glibc.
- **Silences of the accepted text found beyond the task's question:**
  - nothing says when a path's meaning is fixed, beyond C8's and C9's "when it looks just before the rename";
  - C12's list of resources (memory, time, threads, processes) does not name files or descriptors, so W3's case is in no sentence of section 6.3;
  - section 6.3 names Rust in normative text ("a Rust panic"), which W2's sentence would do again;
  - whether `check /dev/stdout` with standard output a pipe that the compiler itself would write could block was not looked into, and was not run.

## Review findings and resolution
None yet.

## Next ready tasks and blockers
1. The coordinator opens the pull request that proposes ADR-0012, with a specification guardian's review and a reviewer agent's review, and adds the board's entry.
2. After it merges as Proposed: the acceptance in a pull request of its own. W2's and W3's texts and the header are applied to section 6.3 as "Applying the texts" says. W1 is second row; W2 and W3 are first row, with a report to the owner.
3. Code only if the accepted answer needs it. Under W2 (c) and W3 (a) none is needed. A step of tests only is optional and the coordinator's call.
4. VTX-011 carries the limitation statement that matches what is accepted.

## Owner approval if applicable
W2 and W3 are first-row answers: when they are put forward for acceptance, the owner is told and may overrule them. Nothing is asked of the owner in this step.
