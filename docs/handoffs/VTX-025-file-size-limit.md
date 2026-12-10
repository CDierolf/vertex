# Engineering handoff — VTX-025, a limit on file size: decision record

Task ID: VTX-025
Primary: Claude (implementer agent)
Reviewer: a Claude specification guardian agent and a Claude reviewer agent reported on `1087ea8` and on `2b1ce59`. Both are same-vendor agent reviews, not independent ones. Neither has reported on this revision.
Branch: `docs/adr-0011-file-size-limit`
Base SHA: `ef2e40a` (`main`). `main` at `de8b690` was merged into the branch as `b9ec42b`, by the coordinator.
Head SHA: the commit that adds this revision. Earlier revisions: `1a1ea29`; `df074b8`, reviewed as part of `1087ea8`; `27f7697`, reviewed as part of `2b1ce59`; `bbc4cba`, read by the coordinator and not yet by the reviewers. The coordinator records the head in the board's `head_sha` of VTX-025.
Status: first step, fifth revision, for review. ADR-0011 is Proposed, with four answers:
- X3: one function, in the `vertex` command's `main.rs`, may use `unsafe`. This is form (iii): the command's own `deny` table, `#![forbid(unsafe_code)]` at every other crate root of the command, and `main.rs` pinned whole. At `bbc4cba` it was form (i), a crate of its own.
- X4: the command ignores SIGXFSZ, with X3.
- X5 and X6: the specification text, and a re-execution through `/bin/sh`, only if X3 is refused.

## Scope and acceptance criteria
The board's acceptance of VTX-025 (quoted in part):

> A record of its own, ADR-0011, proposes an answer with the options and what each costs, through .claude/skills/vertex-rfc/SKILL.md, and merges as Proposed in its own pull request. The acceptance, with any specification text, merges in its own pull request before any code is written; then the command changes, tests first. … Whenever it ends with the behaviour left as it is (the answer rejected, or an accepted answer that leaves the outcome open), ADR-0011 states the limitation this leaves for a user of v0.1, so that VTX-011 … can carry it into the evidence for the release gate.

This change is the first step only: the record, as Proposed, and this handoff.
- **What it writes.** No code. No specification text, although `docs/specification/language-v0.1.md` is in the task's paths, because nothing is accepted. Nothing in ADR-0010.
- **What else is on the branch.** The coordinator's commits change the task's board entry and README row, in `orchestration/tasks/board.json` and `orchestration/tasks/README.md`: `cc85c8b` (claimed), `1087ea8` (first step for review) and `2b1ce59` (the board names the revised record). The coordinator also merged `main` as `b9ec42b`, which brings in VTX-028. My commits change only the record and this handoff.
- **What the implementing step will need beyond the task's paths.** Nothing for the command itself. X3's form (iii) changes only files under `tools/cli/`, and leaves `Cargo.lock` and the root `Cargo.toml` as they are. The harness change of "Follow-up" 5 is outside the paths, and is the coordinator's. Form (i), weighed and not taken, would need five lines of `Cargo.lock`, outside the paths. Widening a task's paths is the owner's to allow, not the coordinator's. So form (i) would need the owner's word, or a task of its own for the crate added by a reviewed change to the board.

## Specification and ADR references
- `docs/specification/language-v0.1.md`:
  - section 6.1: C2's bullet, C4's bullet, O2's bullets, and O7's sentence;
  - section 6.3: the table of statuses, the paragraph of C13, Z4's sentences, and the last paragraph (C12 and the sentence after it);
  - section 5.2, only to keep X5's text out of it (VTX-028).
- ADR-0010:
  - "Open question: a limit on file size";
  - C2, C4, C8, C9, C10, C12, C13 (and its rejected option (c)), C16, C17, C18;
  - requirement 6.
- ADR-0006 O2, O6 and O7. ADR-0009 Z4. ADR-0005 T1. ADR-0008.
- VTX-003's handoff, decision 3 (the workspace forbids `unsafe`; merged in pull request #11).
- `PILLARS.md` (line 17: "Prefer audited dependencies over unsafe reinvention"); `AGENTS.md`; `GOVERNANCE.md`; `.claude/README.md` ("Changing the harness"); `.claude/skills/vertex-rfc/SKILL.md`; `.claude/skills/vertex-task/SKILL.md`; `.claude/agents/vertex-implementer.md`.

## Implementation and files changed
- `docs/decisions/0011-file-size-limit.md`, Proposed. This revision, made at the coordinator's request after `bbc4cba`:
  - **Who may widen the paths.** Every sentence that said the coordinator would add `Cargo.lock` to the task's paths now says that widening them is the owner's to allow.
  - **(a1)** has a third form, (iii). Its checks, its routes and its stand-in are recorded. "Which form" compares (i), (ii) and (iii), and X3 now takes (iii).
  - **Context** says that `--force-warn` does not lower the table's `forbid`, and that `forbid` does not reach doctests. The check gains item 4, on doctests, for every form, and item 5, the crate roots, for form (iii).
  - **To match**: X3 (answer, claims, the owner's list, what would change it), X4's call, the table, "Follow-up" 1, 2 and 6, the Amendments, the Consequences, "Not established", and "Review".

  The revision at `bbc4cba`:
  - **Context.** Records the reviewer's runs with SIGXFSZ blocked. It quotes `PILLARS.md` line 17 and `AGENTS.md` on dependencies. A new section, "What `forbid` checks today, and what it does not", covers another crate's macros, `--cap-lints` and linker arguments.
  - **(a1)** has two forms:
    - (i) a crate of its own, which X3 now takes;
    - (ii) the command's own `deny` table, as the record had it at `2b1ce59`.

    For each form the record states what it gives up, what the project can and cannot claim, and how a test of the workspace's sources pins it, together with what that test cannot see. It also weighs the `libc` crate against a declaration written here, and records `kill -XFSZ`.
  - **(a2) and X6**: `SigBlk` is read as well as `SigIgn`. Two more residual cases are listed: a shell that refuses the `trap`, and an `exec` that fails for another reason. X6 notes that a replaced binary may run.
  - **The side-by-side table** has a row for what the project can claim about `unsafe` afterwards, and the comparison by `PILLARS.md` weighs X3 again with the weaker guarantee stated.
  - **X3** is rewritten: form (i), the first row, the claims, and what the owner is told at acceptance.
  - **X4** no longer says it answers ADR-0010's open question by the first reading.
  - **X5**: the first and third texts are reworded and re-applied, and Z4 is added.
  - **Elsewhere**: the limitation statements, the tests' guard on `SigIgn` and `SigBlk`, "Follow-up" 5 to 7, the Amendments, the Consequences, "Not established", and the "Review" section.
- `docs/handoffs/VTX-025-file-size-limit.md`: this file.

## Decisions (accepted vs proposed)
- **X3:** Proposed, first row (required, per the guardian of `2b1ce59`), with a report to the owner. It amends VTX-003's decision 3 for one crate, the command's binary, and qualifies ADR-0010's requirement 6.
- **X4:** Proposed, second row, with X3. It changes the command, so it is not implemented before acceptance.
- **X5:** Proposed, first row, only if X3 is refused. It amends C2, C4, C8, C9, C13, C17, C18, O6, O7 and Z4, and withdraws C13's guarantee under the limit.
- **X6:** Proposed, second row, only with X5.

Choices of mine a reviewer should question:
1. **X3 in form (iii) over form (i), a crate of its own.**
   - **What I can show.** In the code that ships, (iii) is as strong as (i) on every route written in the repository. In `lib.rs` and in a test file, an inner `#![forbid(unsafe_code)]` refused every route the table's `forbid` refused. The one crate at `deny`, `main.rs` in (iii) and `vertex-xfsz` in (i), is pinned whole by the test in both.
   - **What (iii) gives up.** A new crate root of the command without the attribute is caught by the test, not by the compiler. `RUSTFLAGS="--force-warn unsafe_code"` lowers the inner attribute and not the table, a flag set outside the repository, where `--cap-lints` already lowers both. Every edit to `main.rs` changes the test's copy.
   - **Why (iii).** It stays inside the paths, and (i) needs `Cargo.lock`, which only the owner can let in. A reviewer may weigh "only outside the code that ships, and against one outside flag" differently.
2. **X3 still recommended, with the weaker guarantee stated.** What the project gives up is the compiler's sole enforcement of "no `unsafe`", for one pinned call, and that enforcement was not complete before either. What refusing it gives up is C13's guarantee, and, under X6, a dependency on `/bin/sh`.
3. **The check of the sources is specified but exists only as a Python stand-in.** Its lexing of comments and literals is its own. A Rust test needs the same care, and the implementing step must show it fails on the same probes.
4. **The declaration is written here, not taken from the `libc` crate**, against the letter of `PILLARS.md` line 17. The crate's `signal` is `unsafe` to call too, so it would not remove the exception. It would be the first external crate, with a build script of its own.
5. **X4 does not choose a reading** of ADR-0010's open question. The command conforms under both, and the question stays open in the text for any other compiler. Arguing the first reading as fair would have bound every compiler without words.
6. **The fallback is (a2) with the variant, not (f)**, as in the last revision.
7. **The internal error's line under a limit can be shown only on a scratch build**, as in the last revision.

## Exact test commands and observed results
Build: `orchestration/capped cargo build --locked -p vertex-cli` in the worktree at `cc85c8b`. It finished, and the binary was copied to the scratch directory below as `bin/vertex`, with SHA-256 `79a0cd443581522b678904f0dc3a671870a47cd305d52b0d43b48665d91c77d5`.

Every run below went through `orchestration/capped`, from scripts in `/tmp/claude-1000/s/949422902579/scratchpad/try-025/`. That directory is outside the repository, not committed, and liable to be cleared. Paths are relative to it.

**From the first two revisions:**
- `env-capped.txt`, `sizes/sizes.txt`.
- `e1-*`, `e2-*`: the record's first and second tables.
- `e3/`, `e4b/`, `e6b/`, `e5-trap/`.
- `p1-std-api/`, `rustup-doc.txt`, `p1-extern/`, `p1-reexec/`, `p2-look/`, `p3-tmpfile/`, `p5-others.*`, `p6-child/`.
- `x1-apply/`, `x1-apply-b/`.

**From the third revision** (all still true):
- `a1-ws/`, `a1-ws2/`, `a1-ws3/`, `a1-neg-*`: form (ii) on scratch copies.
- `a1-runs/`, `a1-env/`, `today-env/`, `ns2/`, `ns-masks/`: (a1) and today's command under the limits, at mode 0111 and in a PID namespace.
- `a1-cost/`: the cost over 500 starts, and the cost of reading `/proc`.
- `x5-apply/`, `x5-check/`: X5's texts as they were then.

**New in this revision** (form (iii)):
- `form3/make-form3.py` makes form (iii) from today's sources in `form3/ws/`. It inserts the attribute after the inner doc comments of `lib.rs` and the fifteen test files (16 roots) and appends the function to `main.rs`.
  - `form3-checks.txt`: fmt, clippy `-D warnings`, rustdoc `-D warnings` and `cargo test --locked -p vertex-cli` each exit 0, with 18 test results ok. `Cargo.lock` is unchanged (`diff`).
  - `form3/runs.sh`, `form3/runs.txt`: its binary gave 2, 2, 2, 1 and 2 under limit 0 and 1, with no temporary file and `keep.out` unchanged, and 739 bytes with no limit. It has 81 undefined dynamic symbols. `SigIgn` and `SigBlk` were 0 in the shell.
- `form3/routes.py`, `form3/routes.txt`: each route against the inner `forbid`, in `lib.rs` and in `tests/help.rs`, through `cargo check --all-targets`. Each was refused (exit 101) except under `--cap-lints=allow`:
  - a stray block;
  - a second allowance, `expect` with `global_asm!`, an inner allow after the `forbid`, and a `cfg_attr` allowance (E0453 each);
  - an inner allow, or an inner `cfg_attr` allow, before the `forbid`;
  - `RUSTFLAGS="-A unsafe_code"`.
- `form3/flags.txt` and `form3/flags-*.txt`: a stray block in `lib.rs` (inner attribute) and in `compiler/lib.rs` (the table) under each flag. With no flag and with `-A unsafe_code`, both were refused. With `--cap-lints=warn` and `--cap-lints=allow`, both compiled. With `--force-warn unsafe_code`, `lib.rs` compiled with a warning and `compiler/lib.rs` was refused. `flags-comp-verbose.txt` shows `--forbid=unsafe_code` before `--force-warn unsafe_code` on rustc's line.
- `form3/common-iii.txt`: a stray block in `tests/common/mod.rs` was refused.
- `form3/doctest-today.txt`, `form3/doctest-iii.txt`: a doctest holding an `unsafe` block passed `cargo test --doc` on today's sources and on form (iii)'s.
- `check-standin-b/`, then `check-standin-c/` (the version the record describes): the stand-in with form (iii)'s rules (`main`), the doctest rule for every form, and probes 28 to 38.
  - `bases.txt`: it passes on all three forms, and gives 21 findings on today's sources with form (iii)'s rules.
  - `probes.txt`: in form (iii) every one of the 26 probes fails it, the fifteen old ones included. In forms (i) and (ii), the doctest probes fail it. In form (i), the probes on the attribute and on `main.rs` do not apply, or pass as they should. In form (ii), a new test file, a second binary, an example, and `lib.rs`'s attribute moved into a module each pass it.
  - `untightened.txt`: `check-standin-b`'s version passed probe 37, the attribute moved into a module, which is why item 5 says "opens with".

**From the fourth revision** (`bbc4cba`; all still true):
- `capl-ws/`, `capl.txt`: today's workspace with a stray `unsafe` block in `tools/cli/src/lib.rs`. With no flags and with `RUSTFLAGS="-A unsafe_code"` it was refused (exit 101). With `RUSTFLAGS="--cap-lints=allow"` it compiled (exit 0), and with `"--cap-lints=warn"` it compiled with a warning.
- `sep-ws/`: form (i), a crate `vertex-xfsz` at `tools/cli/xfsz/`, with `vertex-cli` keeping `[lints] workspace = true`.
  - `sep-build.txt`: `cargo build --locked` refuses until `Cargo.lock` is updated. Without `--locked` it updates it.
  - `sep-Cargo.lock.orig`: the lock before. The diff is five added lines. The root `Cargo.toml` is unchanged.
  - `sep-metadata.json`: three workspace members.
  - `sep-checks.txt`: fmt, clippy `-D warnings`, rustdoc `-D warnings` and `cargo test -p vertex-cli` each exit 0, with 18 test results ok.
- `sep-p1-stray.txt` to `sep-p7-cfg_attr.txt`: in form (i), `main.rs` refused each of these, every one with exit 101:
  - a stray block;
  - `expect` with `global_asm!` (E0453);
  - a stray block under `RUSTFLAGS="-A unsafe_code"`;
  - a second allowance (E0453);
  - `expect` on a function (E0453);
  - an inner `#![allow(unsafe_code)]` (E0453);
  - a `cfg_attr` allowance (E0453).
- `sep-runs/sep-runs.txt`: form (i)'s binary under limit 0 and 1 gave 2, 2, 2, 1 and 2, and left no temporary file. With no limit it built 739 bytes. It has today's 81 dynamic imports.
- `check-standin/`: the Python stand-in for the check, which is not the test.
  - `check_unsafe.py` is the stand-in. `make-deny.py` builds form (ii) from today's sources. `pinned-crate.rs` and `pinned-deny.rs` are the pinned texts.
  - `bases.txt`: it passes on both forms, and fails on today's sources (four findings for form (i), six for form (ii)).
  - `probes.py`, `probes.txt`: fifteen probes, each applied to a fresh copy of each form, every one failing the stand-in. Among them are the reviewer's 06, 07, 13 and 20.
- `kill-xfsz/kill.txt`: `kill -XFSZ` sent to a `check` waiting on a FIFO. Today's command was ended (153). (a1)'s ignored it and exited 0.
- `x5-apply-b/`: X5's reworded texts applied to a fresh copy of the specification at `2b1ce59`. Each old text occurs once, the 27 rows are identical, section 6.3 ends with the paragraph, and section 5 has no "X5".
- `x5-check-b/check.txt`: the record quotes those texts byte for byte.

**Read, not rerun:**
- the reviewer's probes in `/tmp/claude-1000/s/949422902579/scratchpad/review-56-tools/r2nd/`: `probes.py`, `probes.out`, `probes2.py`, `a1runs.py` and `a1runs.out`;
- the earlier probes in `review-56-tools/`.

The full checks were run as `orchestration/checks.sh > <file> 2>&1; echo "exit $?"`, with the output kept. The report to the coordinator gives their result at the head commit.

## Skipped tests and why
- **No tests were written.** The first step writes no code. The tests are listed in the record's "Follow-up" 2 (for X4) and 2' (for X6), for the step after acceptance. Those expectations were written before any implementation exists. Their "today" outcomes are observed, except where the record says otherwise. The check's stand-in is a script outside the repository, not a test.
- **`e1-run.sh` and `e2-run.sh` are not to be run again as they stand**, since both contain deletions. Nothing in the last two revisions deletes anything: prototypes move files aside, and every run used a fresh directory.

## Correctness/security review notes
- **Nothing here runs or changes code in the repository.** The `unsafe` of (a1), in every form, and every probe exist only in scratch copies outside it.
- **The soundness argument for (a1)** rests on three things: the `libc` crate's declaration of `signal`, read in the local registry; the call being made before the worker thread starts and before any write; and `SIG_IGN` installing no handler.
- **What the project could claim about `unsafe` after X3** is set out in the record, together with what it cannot claim, which includes anything about build flags given outside the repository. Today's `forbid` is not complete either: `--cap-lints` lowers it (run here), and another crate's macros get past it (the reviewer's probe 12).
- **(a2)'s re-execution** passes the arguments to `/bin/sh` as positional parameters, never as script text.

## Known limitations and outstanding questions
- **Not established**, as the record lists:
  - nothing run as root, and only `tmpfs`;
  - a missing `/proc`, argued;
  - a blocked SIGXFSZ, run by the reviewer and not by me;
  - shells other than dash and bash, not tried here (zsh only by the reviewer);
  - the leftover temporary file, not run;
  - (a1) only as debug builds on this host, and the binaries of forms (i) and (iii) in five limited cases only;
  - the check as a Python stand-in, run on sources and not on built probes;
  - the inner `forbid` compared with the table's only on the routes listed, with `cargo check`, and why `--force-warn` differs not looked into;
  - which code blocks rustdoc compiles, taken from one probe and today's fences, not from its documentation;
  - linker arguments, and Cargo configuration outside the workspace, argued;
  - (a2) with the variant, not built as one prototype, and X6's reading of `SigBlk`, not prototyped;
  - (g)'s acknowledgement, not prototyped;
  - the loader case, argued;
  - the PID namespace's first process, a reading of one observation;
  - whether `prlimit` is on the CI runners, and the runners' SIGXFSZ disposition;
  - whether bash run as `sh` counts 512-byte blocks (from memory).
- **The brief of the first revision named `rust-toolchain.toml`**, which does not exist. The pin is `RUST_TOOLCHAIN: "1.100.1"` in `.github/workflows/ci.yml`.
- **Where the specification does not decide:**
  1. For `build` and `--help`, whether a process ended by a signal its own write provoked has departed from row 2 and C2. X4 makes the question moot for this command without choosing a reading. X5 decides it in words.
  2. Under X5, which outcome happens: left open on purpose.
  3. The generated program's trap under the limit: section 5.2, VTX-028.

## Review findings and resolution
**The reviews of `1087ea8`.**
- The guardian: may merge as Proposed if G1's and G2's false claims are corrected; G1 to G7 and two points.
- The reviewer: CHANGES REQUESTED, F1 to F6.

The third revision answered each, as the record's "Review" section says.

**The reviews of `2b1ce59`.**
- The guardian: may merge as Proposed; K1 to K6, four P4 points, and the list of what the owner must be told.
- The reviewer: CHANGES REQUESTED on H1, with H2 to H4.

This revision changes, in summary:
- **H1:** what `forbid` checks today is stated, and the two false sentences are gone. What form (ii)'s `deny` gives up is stated, and the check is specified with what it cannot see. A stand-in fails on probes 06, 07, 13 and 20 and on eleven more. X3 moved to form (i), which keeps `forbid` in `main.rs`. X3 was weighed again and still recommended, with the claims stated.
- **H2:** the reviewer's blocked runs are recorded, attributed, and "ignores" now reads "ignores or blocks" throughout.
- **H3:** two residual cases are added to X6.
- **H4:** the tests check `SigIgn` and `SigBlk` first.
- **K1:** `PILLARS.md` line 17 is quoted, and the `libc` crate is weighed against the declaration.
- **K2:** X4 chooses no reading.
- **K3:** the third text is neutral and was re-applied.
- **K4:** when a temporary file can remain is corrected.
- **K5:** requirement 6 is qualified, and a comment in the root `Cargo.toml` is left to the coordinator.
- **K6:** the harness is changed before X4's briefing, and that is not a change of governance.
- **The P4 points:** Z4; "when either is a regular file"; `kill -XFSZ` (run); a replaced binary under X6.
- **The owner's list** is under X3.

**At the coordinator's request, before the reviewers saw `bbc4cba`** (not a review): this revision corrects who may widen the task's paths (the owner, not the coordinator), and weighs form (iii), which X3 now takes. The record's "Review" section says so.

## Next ready tasks and blockers
- The coordinator asks the guardian and the reviewer to report on this revision.
- After it merges as Proposed, the acceptance pull request: X3 and X4, with the owner told of X3; or, if X3 is refused, X5 and X6 with X5's text applied as `x5-apply-b` shows.
- If X3 is accepted, before any implementer is briefed for X4:
  - the harness changed ("Follow-up" 5);
  - optionally, the root `Cargo.toml` commented ("Follow-up" 6).

  Both are the coordinator's. Form (iii) needs nothing else outside the task's paths. If the owner prefers form (i), `Cargo.lock` must come into the paths by the owner's word, or the crate must get a task of its own by a reviewed change to the board.
- Then the implementation, tests first: "Follow-up" 2 or 2'.

Blocker: none for this step.

## Owner approval if applicable
At acceptance, not now, the owner is told of X3, or of X5 if X3 is refused, and may overrule it. The guardian of `2b1ce59` holds that X3 is the coordinator's to accept with the owner told, not reserved to the owner, and that the harness change after it is not a change of governance. Nothing here needs the owner's approval as Proposed.
