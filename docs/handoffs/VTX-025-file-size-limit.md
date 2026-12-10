# Engineering handoff — VTX-025, a limit on file size: decision record

Task ID: VTX-025
Primary: Claude (implementer agent)
Reviewer: to be a Claude specification guardian agent and a Claude reviewer agent. Both are same-vendor agent reviews, not independent ones.
Branch: `docs/adr-0011-file-size-limit`
Base SHA: `ef2e40a` (`main`). Earlier commit on the branch: `cc85c8b`, the coordinator's claim.
Head SHA: the commit that adds this revision. The first revision was `1a1ea29`. The coordinator records the head in the board's `head_sha` of VTX-025.
Status: first step done, for review, in its second revision. ADR-0011 is Proposed, and so is each of its two answers, X1 and X2. The second revision answers the coordinator's request, made at `1a1ea29` before any review, to weigh a child process that makes the writes. That option became X2 (see the record's "Review").

## Scope and acceptance criteria
The board's acceptance of VTX-025 (quoted in part):

> A record of its own, ADR-0011, proposes an answer with the options and what each costs, through .claude/skills/vertex-rfc/SKILL.md, and merges as Proposed in its own pull request. The acceptance, with any specification text, merges in its own pull request before any code is written; then the command changes, tests first. … Whenever it ends with the behaviour left as it is (the answer rejected, or an accepted answer that leaves the outcome open), ADR-0011 states the limitation this leaves for a user of v0.1, so that VTX-011 … can carry it into the evidence for the release gate.

This change is the first step only: the record, as Proposed, and this handoff. It writes:
- no code;
- no specification text, although `docs/specification/language-v0.1.md` is in the task's paths, because nothing is accepted;
- no board change, and nothing in ADR-0010 or the README.

`git diff --stat cc85c8b` shows the two files of this change and nothing else.

## Specification and ADR references
- `docs/specification/language-v0.1.md`:
  - section 6.1: C2's bullet, O2's bullets;
  - section 6.3: the table of statuses, the paragraph of C13, and the last paragraph (C12);
  - section 5.2, for the related finding on the generated program's trap.
- ADR-0010:
  - "Open question: a limit on file size";
  - C2, C10, C12, C13;
  - requirement 6 (the standard library alone, no `unsafe`).
- ADR-0006 O2 and O6. ADR-0005 T1.
- `PILLARS.md`; `.claude/skills/vertex-rfc/SKILL.md`; `.claude/skills/vertex-task/SKILL.md`.

## Implementation and files changed
- `docs/decisions/0011-file-size-limit.md`: new, Proposed.
  - **X1** (first row, with a report to the owner): the specification says that under a limit on file size the compiler either reports the failure as for any other write, or is ended by the operating system (SIGXFSZ on Linux) with none of the four statuses, O2 holding either way. Which one happens is left open. Three quoted texts go in sections 6.3 and 6.1, plus the header change.
  - **X2** (second row): the process that decides the status never writes a regular file itself. A child, the same file run again through `/proc/self/exe`, makes each such write, and the parent reads its `ExitStatus`. If the child was ended by SIGXFSZ, or failed, `build` removes its temporary file and gives 2, `--help` gives 2, and standard error's lines are lost with the status kept. Where no child can be started, the parent writes itself, as today. In the first revision X2 was the look before writing, now option (f).
  - It also has the options (a) to (g), each with what it costs and the limitation it would leave; the limitation statements for VTX-011; the tests the implementing step writes first, each with its outcome today; and a related finding outside the task (follow-up 3).
- `docs/handoffs/VTX-025-file-size-limit.md`: this file.

## Decisions (accepted vs proposed)
- X1: Proposed, first row. It amends ADR-0010 C2 and C13 and ADR-0006 O6 once accepted.
- X2: Proposed, second row. It changes the command, so it is not implemented before acceptance.
- Choices of mine a reviewer should question:
  1. **X2 is (g), a child that makes every write to a regular file, not (f), the look.** (g) covers the two cases of (f) that need another process, and never refuses a write that would fit, at about 0.7 ms more for each build, measured on the prototype. The record puts correctness before that cost, as `PILLARS.md` orders. A reviewer may weigh the cost or the second process differently, and the record says what follows if so. Either X2 also only narrows the case; X1 alone, option (d), is the answer with no code.
  2. **X1 leaves the outcome open** rather than requiring status 2. The reason is that no option within requirement 3 (std only, no `unsafe`) can promise status 2 everywhere. Two safe ways come close and neither closes it: (a2), the re-exec through `/bin/sh`, falls back where `/bin/sh` or `/proc` is missing; (g), which X2 takes, falls back where `/proc` is missing or no process can be started, and leaves two writes of the parent's own. The first revision called (a2) "the only safe way", which was wrong; the coordinator found it before review.
  3. **X1 amends C13's and C2's texts** with cross-references, beyond adding its own paragraph. This is so that neither reads as unconditional. The guardian may prefer the paragraph alone.
  4. **The two readings of the accepted text.** The record does not choose whether today's 153s are departures from sections 6.1 and 6.3 or outside them. It says the text does not decide, and X1 decides in words.
  5. **The answers are labelled X1 and X2.** The letters C, D, L, N, O, S, T and Z are taken by earlier records, and F is used for review findings.
  6. **X2's writer mode.** It is chosen by an environment variable and taken only with no words on the command line, the variable naming the parent, and the parent running the same file. I hold that this is not an interface of section 6.1, since no user can reach it, and so needs no specification text. The guardian is asked to confirm it.
  7. **The panic hook's line and the runtime's own abort messages stay direct writes** under X2. A process should not be started from a panic hook, and those failures have status 3 or none, never 0 or 1.

## Exact test commands and observed results
Build: `orchestration/capped cargo build --locked -p vertex-cli` in the worktree at `cc85c8b`. It finished, and the binary was copied to the scratch directory below with SHA-256 `79a0cd443581522b678904f0dc3a671870a47cd305d52b0d43b48665d91c77d5`.

Every run below went through `orchestration/capped` from scripts in `/tmp/claude-1000/s/949422902579/scratchpad/try-025/` (outside the repository, not committed, and liable to be cleared). Paths are relative to that directory:
- `env-capped.txt`: inside `capped`, the file-size limit is unlimited and SIGXFSZ is at its default.
- `sizes/sizes.txt`: the executable of `factorial.vtx` is 739 bytes, the usage 70 bytes.
- `e1-run.sh`, `e1-matrix.txt`: `build` and `--help >file` under dash (limits 0 to 3) and bash (0 to 2), SIGXFSZ default and ignored. This is the record's first table.
- `e2-run.sh`, `e2-cases.sh`, `e2-matrix.txt`: standard error to a file, append and offset cases, a FIFO, a pipe, `/dev/null`. This is the record's second table.
- `e3/build-trace-excerpt.txt`, `e3/stderr-trace-excerpt.txt`: `strace` of the short write, then `EFBIG` and SIGXFSZ.
- `e4b/e4-report.txt`: leftovers after killed and good builds, their modes and `file(1)`.
- `e6b/e6-report.txt`: `prlimit --fsize` at 738, 739 and 740 bytes for `build`, and 69, 70 and 71 for `--help`.
- `e5-trap/trap-report.txt`: the generated program's trap, 153 under the limit, 70 with SIGXFSZ ignored.
- `p1-std-api/` (`commandext-methods.txt`, `signal-mentions.txt`, `hard_link-doc.txt`): std's public API rendered by the installed `rustdoc` from the installed metadata. `rustup-doc.txt`: `rust-docs` is not installed.
- `p1-extern/`: `forbid(unsafe_code)` rejects an `unsafe extern` block even with `safe fn`; without the `forbid`, the call gives `EFBIG` and status 2 (`relaxed-run.txt`).
- `p1-reexec/`: the safe re-exec through `/bin/sh` (`run1.txt`, `run2.txt`) and its cost (`timing.txt`). `env-ignore-signal.txt`: uutils `env --ignore-signal`.
- `p2-look/`: the look before writing, a short write not retried, and the `prlimit` race (`runs-b.txt`), and the look's cost (`timing-a.txt`).
- `p3-tmpfile/runs-a.txt`: `O_TMPFILE` works; `hard_link` from `/proc/self/fd/3` fails with `EXDEV`, and over an existing name with `EEXIST`.
- `p5-others.sh`, `p5-others.txt`: gcc 15.2.0 with GNU ld 2.46, and rustc 1.100.1, under the same limits.
- `p6-child/child.rs`: option (g), which X2 takes, as a safe prototype. It moves its temporary file aside where the command would remove it, so that nothing is deleted.
  - `runs-a.txt`: limits 0, 512 and 1,024 bytes for the executable; standard error and standard output as limited files; a limit on processes; an ignored SIGXFSZ; the writer mode set by hand. Its case 10 is void, since `prlimit` was given the pid of `timeout`.
  - `runs-b.txt`: case 10 redone against the right process, the `prlimit` race: status 2.
  - `runs-c.txt`: the writer mode set by hand to the real parent's number: the usage error.
  - `timing-a.txt`: 500 starts each, written by a child, written directly, `vertex --help >/dev/null`, and `vertex build` today.
- `x1-apply/apply-report.txt`, `x1.diff`: X1's quoted texts, taken from the record, applied to a scratch copy of the specification. Each old text and anchor was found once, the 27 rows that begin with `` | ` `` are unchanged, and the new paragraph is inside section 6.3.

What the runs showed is in the record's "Context" and "Options".

The full checks were run as `orchestration/checks.sh > <file> 2>&1; echo "exit $?"`, with the output kept. The report to the coordinator gives their result at the head commit.

## Skipped tests and why
- **No tests were written.** The first step writes no code; the tests are listed in the record's "Follow-up" 2, for the step after acceptance. Those expectations were written before any implementation exists. Their "today" outcomes are observed, except where the record says "not run".
- **`e1-run.sh` and `e2-run.sh` are not to be run again as they stand.** Both contain deletions (`rm`) of their own scratch directories and FIFOs, which the coordinator has since ruled out; the results quoted come from their earlier runs. A first run of `e2-cases.sh` hung, because dash, ended by SIGXFSZ while writing its own message to a limited file, left an orphaned FIFO reader. That run was stopped, and the runner rewritten so that every reader is started from outside the limit. Only the second run's output is used.

## Correctness/security review notes
- **Nothing here runs or changes code in the repository.** The prototypes are outside it, in safe Rust, except the copy of `p1-extern/safe_decl.rs` without its `forbid`, which was built only to cost option (a1).
- **The re-exec of (a2)** passes the arguments to `/bin/sh` as positional parameters, never as script text. The record still rejects it, for its cost and its dependency on a second program.
- **X2's child** is the command's own file, through `/proc/self/exe`, never `argv[0]` or a search of `PATH`, which could name another program. The bytes pass through a pipe that only the two processes hold. The writer mode's guard was tried against the variable set by hand, in three ways.
- **The related finding** (follow-up 3) is a departure of generated programs from section 5.2's guarantee. That is code generation, outside this task's paths, and the coordinator should add a task for it.

## Known limitations and outstanding questions
- **Not established:**
  - nothing was run as root;
  - only `tmpfs`;
  - a missing `/proc` was argued, not produced;
  - a blocked SIGXFSZ was not tried;
  - only dash and bash;
  - the leftover temporary file was not run;
  - whether bash run as `sh` counts 512-byte blocks (from memory);
  - whether `prlimit` is installed on the CI runners;
  - X2's cost on the real command, as opposed to the prototype;
  - running `/proc/self/exe` after the command's file is replaced or deleted.
- **The brief named `rust-toolchain.toml`**, which does not exist. The pin is `RUST_TOOLCHAIN: "1.100.1"` in `.github/workflows/ci.yml`, and the installed toolchain is the same version.
- **Where the specification does not decide:**
  1. whether a process ended by a signal its own write provoked has departed from row 2, C2 and C13 (X1 answers it);
  2. under X1, which outcome happens (left open on purpose);
  3. the generated program's trap under the limit (section 5.2, follow-up 3, not decided here).

## Review findings and resolution
None yet.

## Next ready tasks and blockers
- The coordinator opens the pull request for this record, as Proposed, and asks for the guardian's and the reviewer's reports.
- After it merges, the acceptance pull request: X1 (first row; the owner is told) and X2 (second row), with X1's text applied as `x1-apply` shows.
- Then X2's implementation, tests first.
- A task for the generated program's trap under a file-size limit, follow-up 3, for the coordinator to add.

Blocker: none for this step.

## Owner approval if applicable
X1 is of the first row. At its acceptance, not now, the owner is told and may overrule it. Nothing here needs the owner's approval as Proposed.
