# Engineering handoff — VTX-025, a limit on file size: decision record

Task ID: VTX-025
Primary: Claude (implementer agent)
Reviewer: a Claude specification guardian agent and a Claude reviewer agent reported on `1087ea8`. Both are same-vendor agent reviews, not independent ones. Neither has reported on this revision.
Branch: `docs/adr-0011-file-size-limit`
Base SHA: `ef2e40a` (`main`). `main` at `de8b690` was merged into the branch as `b9ec42b`, by the coordinator.
Head SHA: the commit that adds this revision. Earlier revisions: `1a1ea29`, then `df074b8`, which was reviewed as part of `1087ea8`. The coordinator records the head in the board's `head_sha` of VTX-025.
Status: first step, third revision, for review. ADR-0011 is Proposed. X1 and X2 of the reviewed revision are withdrawn, and four answers are put forward:
- X3: one function of the command may use `unsafe`;
- X4: the command ignores SIGXFSZ, with X3;
- X5 and X6: the specification text, and a re-execution through `/bin/sh`, only if X3 is refused.

## Scope and acceptance criteria
The board's acceptance of VTX-025 (quoted in part):

> A record of its own, ADR-0011, proposes an answer with the options and what each costs, through .claude/skills/vertex-rfc/SKILL.md, and merges as Proposed in its own pull request. The acceptance, with any specification text, merges in its own pull request before any code is written; then the command changes, tests first. … Whenever it ends with the behaviour left as it is (the answer rejected, or an accepted answer that leaves the outcome open), ADR-0011 states the limitation this leaves for a user of v0.1, so that VTX-011 … can carry it into the evidence for the release gate.

This change is the first step only: the record, as Proposed, and this handoff.
- **What it writes.** No code. No specification text, although `docs/specification/language-v0.1.md` is in the task's paths, because nothing is accepted. Nothing in ADR-0010.
- **What else is on the branch.** The coordinator's commits change the task's board entry and README row: `cc85c8b` (claimed) and `1087ea8` (first step for review), in `orchestration/tasks/board.json` and `orchestration/tasks/README.md`. So does the merge of `main`, `b9ec42b`, which brings in VTX-028. My commits change only the record and this handoff.

## Specification and ADR references
- `docs/specification/language-v0.1.md`:
  - section 6.1: C2's bullet, C4's bullet, O2's bullets, and O7's sentence;
  - section 6.3: the table of statuses, the paragraph of C13, and the last paragraph (C12 and the sentence after it);
  - section 5.2, only to keep X5's text out of it (VTX-028).
- ADR-0010:
  - "Open question: a limit on file size";
  - C2, C4, C8, C9, C10, C12, C13 (and its rejected option (c)), C16, C17, C18;
  - requirement 6.
- ADR-0006 O2, O6 and O7. ADR-0005 T1. ADR-0008.
- VTX-003's handoff, decision 3 (the workspace forbids `unsafe`; merged in pull request #11).
- `PILLARS.md`; `GOVERNANCE.md`; `.claude/skills/vertex-rfc/SKILL.md`; `.claude/skills/vertex-task/SKILL.md`; `.claude/agents/vertex-implementer.md`.

## Implementation and files changed
- `docs/decisions/0011-file-size-limit.md`, Proposed and rewritten in this revision:
  - **Context.** "What the accepted text says" now says that C13 decides standard error, so today's 153 there departs from it, and leaves two readings only for `build` and `--help`. New: where the rule against `unsafe` comes from.
  - **Requirements.** 3 states the rule and that (a1) needs an exception. 5 names C18's rule. 6 says what "measurable" means.
  - **Option (a1)**, evaluated in full: the declaration and call, the crate's own lint table (`deny`, with `#![forbid(unsafe_code)]` kept in `lib.rs`), the soundness argument, linkage, how to keep it checkable, the runs and the cost.
  - **Options (a2) and (g).** (a2) has the variant "only when a finite limit is in force at the start", costed. (g) has the reviews' findings and what a repair needs.
  - **"The live candidates side by side"**: (a1), (a2) with the variant, (f), (g) repaired and (d), by `PILLARS.md` and by each requirement.
  - **The answers X3 to X6.** Limitation statements for each outcome. Tests for X4, and for X6 instead. Amendments. Consequences. A "Review" section with a line for each finding.
- `docs/handoffs/VTX-025-file-size-limit.md`: this file.

## Decisions (accepted vs proposed)
- **X3:** Proposed, with the first row's three steps and a report to the owner. It amends VTX-003's decision 3 for the binary of `tools/cli`.
- **X4:** Proposed, second row, with X3. It changes the command, so it is not implemented before acceptance.
- **X5:** Proposed, first row, only if X3 is refused. It amends C2, C4, C8, C9, C13, C17, C18, O6 and O7, and withdraws C13's guarantee under the limit.
- **X6:** Proposed, second row, only with X5.

Choices of mine a reviewer should question:
1. **Recommending an exception to the rule against `unsafe` (X3).** The evidence: (a1) closes every case found, the internal error's line included. It needs no specification text, links nothing new, and costs nothing measurable. Every safe option leaves cases and needs X5, which withdraws C13's guarantee. The cost is that "no `unsafe` anywhere" stops being something the compiler checks in one binary, and a test has to count the exception. This record proposes the exception. It does not treat it as granted.
2. **X3's row.** By its words the table's second row could take it. I put it forward with the first row's three steps and a report to the owner, because the rule is part of the project's claim about memory safety and is briefed to every agent as absolute. The coordinator may judge otherwise.
3. **`deny` in the crate, `forbid` kept in `lib.rs`.** This confines the exception to the binary, `main.rs`, and keeps the root `Cargo.toml` and `Cargo.lock` unchanged. The cost is a lint table that repeats the workspace's, which the counting test compares. VTX-003's decision 3 said a later need would be "a reviewed change to the root `Cargo.toml`". This does it in the crate instead, which a reviewer may think goes around that sentence.
4. **The fallback is (a2) with the variant, not (f).** I differ from the coordinator's reading on this point. (f) can refuse a write that fits, which is a status 2 the operating system did not report. (a2), once re-executed, is (a1). Its cost is an outside program, `/bin/sh`, under a limit only.
5. **X5 qualifies the other statuses with one sentence of its paragraph.** C2 and C13 each get an exception or a cross-reference; C4, O7, C8, C9, C17 and C18 are not edited one by one. That follows the guardian's suggestion, and the Amendments table lists each.
6. **The answers are X3 to X6.** The withdrawn X1 and X2 keep their letters in the review history. C, D, L, N, O, S, T and Z are taken by earlier records, and F by review findings.
7. **The internal error's line under a limit can be shown only on a scratch build.** The call is in `main`, and the real binary has no stand-in that panics. Moving the call into `vertex_cli::run` would make it testable. But then `run` would change the disposition of whatever process calls it, test processes with several threads included. So I kept it in `main`.

## Exact test commands and observed results
Build: `orchestration/capped cargo build --locked -p vertex-cli` in the worktree at `cc85c8b`. It finished, and the binary was copied to the scratch directory below as `bin/vertex`, with SHA-256 `79a0cd443581522b678904f0dc3a671870a47cd305d52b0d43b48665d91c77d5`.

Every run below went through `orchestration/capped`, from scripts in `/tmp/claude-1000/s/949422902579/scratchpad/try-025/`. That directory is outside the repository, not committed, and liable to be cleared. Paths are relative to it.

**From the earlier revisions:**
- `env-capped.txt`: inside `capped`, the file-size limit is unlimited and SIGXFSZ is at its default.
- `sizes/sizes.txt`: the executable of `factorial.vtx` is 739 bytes, the usage 70 bytes.
- `e1-run.sh`, `e1-matrix.txt`: `build` and `--help >file` under dash (limits 0 to 3) and bash (0 to 2), SIGXFSZ default and ignored. This is the record's first table.
- `e2-run.sh`, `e2-cases.sh`, `e2-matrix.txt`: standard error to a file, the append and offset cases, a FIFO, a pipe, `/dev/null`. This is the record's second table.
- `e3/`: `strace` of the short write, then `EFBIG` and SIGXFSZ.
- `e4b/e4-report.txt`: leftovers after killed and good builds, their modes and `file(1)`.
- `e6b/e6-report.txt`: `prlimit --fsize` at 738, 739 and 740 bytes for `build`, and 69, 70 and 71 for `--help`.
- `e5-trap/trap-report.txt`: the generated program's trap (now VTX-028).
- `p1-std-api/`, `rustup-doc.txt`: std's public API rendered by the installed `rustdoc`, and `rust-docs` not installed.
- `p1-extern/`: `forbid(unsafe_code)` rejects an `unsafe extern` block, and the relaxed call gives `EFBIG` and status 2.
- `p1-reexec/`: (a2)'s safe prototype and its cost.
- `p2-look/`: (b) and (e), and the `prlimit` race.
- `p3-tmpfile/`: (c).
- `p5-others.*`: gcc and GNU ld, and rustc.
- `p6-child/`: (g)'s prototype and its cost.
- `x1-apply/`, `x1-apply-b/`: the withdrawn X1's texts applied.

**New in this revision:**
- `a1-ws/`: a copy of the workspace with (a1) applied: `tools/cli/Cargo.toml`'s own lint table and `ignore_file_size_signal` in `main.rs`. Its outputs:
  - `a1-ws-build.txt`: fmt exit 0. The first clippy failed only because the copy lacked `docs/specification`, which the compiler's tests read.
  - `a1-ws-clippy.txt`: `clippy --workspace --all-targets -D warnings` exit 0, and rustdoc with `-D warnings` exit 0.
  - `a1-ws-test.txt`: `cargo test -p vertex-cli` exit 0.
  - `a1-ws-example.txt`: the scratch example `tools/cli/examples/panicking.rs`, a stand-in `check` that panics.
- `a1-neg-lib.txt`, `a1-neg-main.txt`: a stray `unsafe` block is refused in `lib.rs` and in `main.rs` (exit 101). `a1-neg-lib-allowed.txt`: under `deny`, a second `#[allow(unsafe_code)]` compiles (exit 0).
- `a1-ws2/` (`#![forbid(unsafe_code)]` added to `lib.rs`; the package's examples moved aside to `examples-cli-aside/`): `a1-ws2-clippy.txt`, clippy exit 0; `a1-ws2-rest.txt`, fmt, doc and `cargo test -p vertex-cli` each exit 0, with 18 test results ok. `a1-ws3-check.txt`: with that `forbid`, a stray allowance in `lib.rs` is refused (E0453, exit 101).
- `a1-runs/a1-runs.txt`: (a1) under dash limits 0 and 1 and `prlimit` 738, 739 and 69, for the executable, the usage, append, standard error, a usage error and the internal error's line (3 with the call, 153 without). `nm-today.txt` and `nm-a1.txt`: the same 81 undefined dynamic symbols.
- `a1-env/a1-env.txt`: (a1) at mode 0111 (0, and 2 with nothing left), and as a namespace's first process (2).
- `today-env/today-env.txt`: today's binary at mode 0111 gives 0 with no limit, and 153 with a 0-byte temporary file under limit 0. As a namespace's first process it gives 2.
- `ns2/ns2.txt`: in a PID namespace with the command as a shell's child: today 153 with one temporary file, (a1) 2 with none. With no limit, both 0.
- `ns-masks/masks.txt`: `timeout` and `unshare` leave SIGXFSZ neither ignored nor blocked.
- `a1-cost/cost-500.txt`: 500 starts, three rounds, today's binary against (a1), for `check` and for `build`. The differences run from −10 to +13 ms. `a1-cost/proccost.txt`: one read of `/proc/self/limits` takes 4.0 to 4.6 µs, and of `/proc/self/status` 4.7 to 5.0 µs (release build, 10,000 reads, five runs).
- `x5-apply/apply.py`, `apply.txt`, `spec.diff`: X5's texts applied to a copy of the specification at `b9ec42b`. Each old text occurs once, the 27 rows that begin with `` | ` `` are identical, section 6.3 ends with the new paragraph, and section 5 has no "X5".
- `x5-check/check.txt`: the texts quoted under X5 in the record are byte for byte those applied.

**Read, not rerun:** the reviewer's probes in `/tmp/claude-1000/s/949422902579/scratchpad/review-56-tools/`: `g-attack-theirs.sh`, `g-attack.out` and the `xo` and `runXO*` directories.

The full checks were run as `orchestration/checks.sh > <file> 2>&1; echo "exit $?"`, with the output kept. The report to the coordinator gives their result at the head commit.

## Skipped tests and why
- **No tests were written.** The first step writes no code. The tests are listed in the record's "Follow-up" 2 (for X4) and 2' (for X6), for the step after acceptance. Those expectations were written before any implementation exists. Their "today" outcomes are observed, except where the record says otherwise.
- **`e1-run.sh` and `e2-run.sh` are not to be run again as they stand.** Both contain deletions (`rm`), which the coordinator has since ruled out. Nothing in this revision deletes anything: prototypes move files aside, and every run used a fresh directory.

## Correctness/security review notes
- **Nothing here runs or changes code in the repository.**
- **The `unsafe` in (a1)** was written only in scratch copies outside the repository. It was built to cost and check the option, as the coordinator asked.
- **The soundness argument for (a1)** rests on:
  - the `libc` crate's declaration of `signal` (`sighandler_t = size_t`), read in the local registry;
  - the call being made before the worker thread starts and before any write;
  - `SIG_IGN` installing no handler.
- **(a2)'s re-execution** passes the arguments to `/bin/sh` as positional parameters, never as script text.
- **(g)'s writer mode** can be reached by a user (G1/F2), which is why (g) is not put forward.

## Known limitations and outstanding questions
- **Not established**, as the record lists:
  - nothing run as root;
  - only `tmpfs`;
  - a missing `/proc` argued;
  - a blocked SIGXFSZ not tried;
  - shells other than dash and bash not tried here, and zsh only by the reviewer;
  - the leftover temporary file not run;
  - (a1) as a debug build on this host only, with its internal-error case and the race argued or shown on a scratch example;
  - (a2) with the variant not built as one prototype;
  - (g)'s acknowledgement not prototyped;
  - the loader case argued;
  - the PID namespace's first process reading not checked against the kernel's source;
  - whether `prlimit` is on the CI runners;
  - whether bash run as `sh` counts 512-byte blocks (from memory).
- **The brief named `rust-toolchain.toml`**, which does not exist. The pin is `RUST_TOOLCHAIN: "1.100.1"` in `.github/workflows/ci.yml`, and the installed toolchain is the same version.
- **Where the specification does not decide:**
  1. For `build` and `--help`, whether a process ended by a signal its own write provoked has departed from row 2 and C2. X4 makes the question moot. X5 decides it in words.
  2. Under X5, which outcome happens: left open on purpose.
  3. The generated program's trap under the limit: section 5.2, VTX-028.
- **Not decided by me:** whether the harness lines that state the rule against `unsafe` are "the charter and review protocol" of GOVERNANCE.md. That decides whether changing them, if X3 is accepted, needs the owner's approval.

## Review findings and resolution
The reviews of `1087ea8`:
- **The guardian:** may merge as Proposed if G1's and G2's false claims are corrected; X2 not second row; G1 to G7, and two unnumbered points.
- **The reviewer:** CHANGES REQUESTED, F1 to F6.

The record's "Review" section has a line for each, and this is the summary:
- **G1, F2 (the writer mode can be reached):** X2 is withdrawn. The route is recorded under (g), with what a repair would need.
- **G2, F1 (the command's own child fails the guard):** recorded under (g), with the acknowledgement as the repair. The false claims are removed. (a1) was run in both environments. Test 15 is added.
- **G3:** X5's paragraph qualifies every status of sections 6.1 and 6.3 and O7. The Amendments list C2, C4, C8, C9, C13, C17, C18, O6 and O7.
- **G4:** standard error is a departure from C13, not an open reading. X5 says it withdraws a guarantee. The origin of the `unsafe` rule is set out; I disagree in part, since it is VTX-003's accepted decision 3.
- **G5, F4:** the exception for `--help` is on "or with status 2 if the usage cannot be written", and was applied to a scratch copy.
- **G6:** the exception follows "This is the rule of section 5.2 for a trap." as "For the compiler, …". Follow-up 3 names VTX-028.
- **G7, F6:** no shell facts in the specification text, and "dash and bash report 153" in the record. This handoff now names the coordinator's commits to the board and README.
- **"A cut-off executable":** every statement now says that the leftover is empty under limit 0.
- **The limitation statements:** rewritten for each outcome, each with the temporary file.
- **F3:** requirement 6 is defined, and the table says which options meet it.
- **F5:** the table of candidates, and the variant costed for (a2) and (g).

## Next ready tasks and blockers
- The coordinator asks the guardian and the reviewer to report on this revision.
- After it merges as Proposed, the acceptance pull request: X3 and X4, with the owner told of X3; or, if X3 is refused, X5 and X6 with X5's text applied as `x5-apply` shows.
- Then the implementation, tests first: "Follow-up" 2 or 2'.
- If X3 is accepted, the change to the two harness files ("Follow-up" 5), for the coordinator, or for the owner if they are governance.

Blocker: none for this step.

## Owner approval if applicable
At acceptance, not now, the owner is told of X3, or of X5 if X3 is refused, and may overrule it. Nothing here needs the owner's approval as Proposed. Whether the harness change that would follow X3 needs it is the question above.
