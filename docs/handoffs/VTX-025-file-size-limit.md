# Engineering handoff — VTX-025, a limit on file size: decision record

Task ID: VTX-025
Primary: Claude (implementer agent)
Reviewer: a Claude specification guardian agent and a Claude reviewer agent reported on `1087ea8`, on `2b1ce59` and on `69c8895`. Both are same-vendor agent reviews, not independent ones. Neither has reported on this revision.
Branch: `docs/adr-0011-file-size-limit`
Base SHA: `ef2e40a` (`main`). `main` at `de8b690` was merged into the branch as `b9ec42b`, by the coordinator.
Head SHA: the commit that adds this revision. Earlier revisions: `1a1ea29`; `df074b8`, reviewed as part of `1087ea8`; `27f7697`, reviewed as part of `2b1ce59`; `bbc4cba`, read by the coordinator; `48ab4e0`, reviewed as part of `69c8895`. The coordinator records the head in the board's `head_sha` of VTX-025.
Status: first step, sixth revision, for review. ADR-0011 is Proposed, with four answers:
- X3: one function, in a crate of its own (`vertex-xfsz`, form (i)), may use `unsafe`. At `48ab4e0` it was form (iii), the command's own `deny` table with `#![forbid(unsafe_code)]` at every other crate root. It is back to (i), weighed on the merits by `PILLARS.md`'s order.
- X4: the command ignores SIGXFSZ, with X3.
- X5 and X6: the specification text, and a re-execution through `/bin/sh`, only if X3 is refused.

## Scope and acceptance criteria
The board's acceptance of VTX-025 (quoted in part):

> A record of its own, ADR-0011, proposes an answer with the options and what each costs, through .claude/skills/vertex-rfc/SKILL.md, and merges as Proposed in its own pull request. The acceptance, with any specification text, merges in its own pull request before any code is written; then the command changes, tests first. … Whenever it ends with the behaviour left as it is (the answer rejected, or an accepted answer that leaves the outcome open), ADR-0011 states the limitation this leaves for a user of v0.1, so that VTX-011 … can carry it into the evidence for the release gate.

This change is the first step only: the record, as Proposed, and this handoff.
- **What it writes.** No code. No specification text, although `docs/specification/language-v0.1.md` is in the task's paths, because nothing is accepted. Nothing in ADR-0010.
- **What else is on the branch.** The coordinator's commits change the task's board entry and README row, in `orchestration/tasks/board.json` and `orchestration/tasks/README.md`: `cc85c8b` (claimed), `1087ea8` (first step for review), `2b1ce59` (the board names the revised record) and `69c8895` (the board names the fifth revision). The coordinator also merged `main` as `b9ec42b`, which brings in VTX-028. My commits change only the record and this handoff.
- **What the implementing step will need beyond the task's paths.**
  - X3's form (i) adds a crate under `tools/cli/xfsz/`, inside the paths, and five lines to `Cargo.lock`, which is not inside them. The repository's rule is in `.claude/skills/vertex-next/SKILL.md`: "A task that cannot be done inside its `allowed_paths` needs its own reviewed pull request that changes the paths, before the code". `GOVERNANCE.md` adds "Other scope changes require review". So that step needs such a pull request first. The coordinator has said it will make no change to this task's paths without telling the owner first.
  - The harness change of "Follow-up" 5 is outside the paths too, and is the coordinator's.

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
- `docs/decisions/0011-file-size-limit.md`, Proposed. This revision, after the reviews of `69c8895`:
  - **Who decides a change of a task's paths.** The claim of `48ab4e0` is gone. The repository's rule is stated with its sources, along with one sentence of fact about the coordinator.
  - **The claims about `unsafe`**, everywhere they are made, now say what `forbid` and the check are: tripwires against an addition that nobody meant or nobody read, not a proof. Review is what stands against a deliberate route. Context shows a01 getting past today's `forbid`.
  - **The check**: item 2 takes the reviewer's identifier rule. Items 2 to 4 are worded to cover a04 to a11. The stand-in's results and what the rule does not cover are stated.
  - **"Which form"** weighs (i) and (iii) again on their merits, and X3 takes (i).
  - **X3**: the answer, the claims, the guardian's eleven points as the owner's list, and what would change it.
  - **Elsewhere**: X4 on requirement 4; the table; "Follow-up" 1, 2, 16, 2', 6 and 7; the Amendments (with the new rules for every module); the Consequences; "Not established"; J4's count; and "Review".

  The revision at `48ab4e0`, at the coordinator's request after `bbc4cba`: a third form, (iii), weighed and taken; `--force-warn` and doctests added to Context; items 4 and 5 of the check.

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
- **X3:** Proposed, first row (required, per the guardian of `2b1ce59`), with a report to the owner. It amends VTX-003's decision 3 for one new crate, adds rules for every module of the workspace ("Amendments"), and qualifies ADR-0010's requirement 6.
- **X4:** Proposed, second row, with X3. It changes the command, so it is not implemented before acceptance.
- **X5:** Proposed, first row, only if X3 is refused. It amends C2, C4, C8, C9, C13, C17, C18, O6, O7 and Z4, and withdraws C13's guarantee under the limit.
- **X6:** Proposed, second row, only with X5.

Choices of mine a reviewer should question:
1. **X3 in form (i) over form (iii), on the first pillar.**
   - In (iii), two things rest on the test where (i) has the compiler: a new crate root of the command without the attribute, and `--force-warn`, which lowers the inner attribute in the library too. In `RUSTFLAGS` that flag does what `--cap-lints` already does. In a `.cargo/config.toml` in the repository (a12), it is refused by the test, not by the compiler.
   - Both differences are caught before merging.
   - I took (i) because `PILLARS.md` puts the first pillar above a package, five lines of `Cargo.lock` and a reviewed pull request that changes the paths. A reviewer may judge differences this small to be no difference.
2. **X3 still recommended, with the claim narrowed to a tripwire.** a01 gets past today's `forbid` and every check the project runs, so "no `unsafe`, and the compiler checks it" was never true. Review stood against a deliberate route before X3 and still does. What refusing X3 gives up is C13's guarantee, and, under X6, a dependency on `/bin/sh`.
3. **The check is a list of spellings, and exists only as a Python stand-in.** I took the reviewer's identifier rule rather than more spellings. I worded items 2 to 4 to cover a04 to a11, but did not make the stand-in implement them: the Rust test must. Its lexing is its own, and the stand-in's is wrong for a raw byte string (a05).
4. **Requirement 4 is knowingly not met in the text** under X4 (L4). No sentence is proposed, for the reasons X4 gives.
5. **The declaration is written here, not taken from the `libc` crate**, against the letter of `PILLARS.md` line 17. The crate's `signal` is `unsafe` to call too, so it would not remove the exception. It would be the first external crate, with a build script of its own.
6. **X4 does not choose a reading** of ADR-0010's open question. The command conforms under both, and the question stays open in the text for any other compiler. Arguing the first reading as fair would have bound every compiler without words.
7. **The fallback is (a2) with the variant, not (f)**, as in the last revision.
8. **The internal error's line under a limit can be shown only on a scratch build**, as in the last revision.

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

**New in this revision:**
- `a01-today/`, `a01-today.txt`: the reviewer of `69c8895`'s a01 applied to a copy of today's sources, with both manifests at `[lints] workspace = true`.
  - `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets --locked -- -D warnings` and `RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps --locked` each exit 0, and `cargo build --locked -p vertex-cli` finished.
  - `target/debug/vertex --help` exited 42, through `capped`.
  - The edit was applied by executing `probes3.py`'s definitions only, the part before `def run(`, which writes files and runs nothing.
- `check-standin-d/`: the stand-in with the reviewer's identifier rule, which is `check-standin-c`'s plus two checks: the five identifiers in any position outside comments and literals, and `path` inside any attribute.
  - `bases.txt`: it passes on forms (i), (ii) and (iii). On a fresh copy of today's sources (`today/`), it reports none of the new rule's findings. `today-crate.txt` shows the four findings for form (i) that it gives on today's sources, none from the new rule.
  - `probes-d.py`, `probes-d.txt`: the reviewer's a-probes, each applied to fresh copies of forms (i) and (iii), under stand-ins c and d.
    - Stand-in d fails a01, a02 and a03, and a01c, a01d and a02c. Stand-in c passed all six.
    - Both pass a04 to a09.
    - Both fail a10, a10b and a11 only through the stray block's `unsafe` keyword, and a12 and a12b through it and the root `.cargo/config.toml`.

**From the fifth revision** (`48ab4e0`, form (iii); all still true):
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
- the earlier probes in `review-56-tools/`;
- the reviewer of `69c8895`'s `review-56-tools/r3rd/`: `probes3.py`, `probes3.out`, `probes3b.out` and `mk3.py`, read and checked for deletions first. None of their probes was rerun. Only `probes3.py`'s definitions were executed, to apply the a-probes' edits to my own copies.

The full checks were run as `orchestration/checks.sh > <file> 2>&1; echo "exit $?"`, with the output kept. The report to the coordinator gives their result at the head commit.

## Skipped tests and why
- **No tests were written.** The first step writes no code. The tests are listed in the record's "Follow-up" 2 (for X4) and 2' (for X6), for the step after acceptance. Those expectations were written before any implementation exists. Their "today" outcomes are observed, except where the record says otherwise. The check's stand-in is a script outside the repository, not a test.
- **`e1-run.sh` and `e2-run.sh` are not to be run again as they stand**, since both contain deletions. Nothing in the last two revisions deletes anything: prototypes move files aside, and every run used a fresh directory.

## Correctness/security review notes
- **Nothing here runs or changes code in the repository.** The `unsafe` of (a1), in every form, and every probe exist only in scratch copies outside it.
- **The soundness argument for (a1)** rests on three things: the `libc` crate's declaration of `signal`, read in the local registry; the call being made before the worker thread starts and before any write; and `SIG_IGN` installing no handler.
- **What the project could claim about `unsafe` after X3** is set out in the record, together with what it cannot claim.
  - `forbid` and the check are tripwires against an addition that nobody meant or nobody read, not a proof. Review stands against a deliberate route.
  - Today's `forbid` is no more than that: `--cap-lints` lowers it (run here), another crate's macros get past it (the reviewer's probe 12), and so does an alias of `global_asm!` (a01, run here on today's sources).
- **(a2)'s re-execution** passes the arguments to `/bin/sh` as positional parameters, never as script text.

## Known limitations and outstanding questions
- **Not established**, as the record lists:
  - nothing run as root, and only `tmpfs`;
  - a missing `/proc`, argued;
  - a blocked SIGXFSZ, run by the reviewer and not by me;
  - shells other than dash and bash, not tried here (zsh only by the reviewer);
  - the leftover temporary file, not run;
  - (a1) only as debug builds on this host. I ran the binaries of forms (i) and (iii) in five limited cases only; the reviewer of `69c8895` ran form (iii)'s through all 23 cases of its harness, and the reviewer of `192061e` form (i)'s (corrected after the merge, in the acceptance step; see `VTX-025-adr-0011-accept.md`);
  - the check as a Python stand-in, run on sources and not on built probes. It does not implement the newer wording of items 3 and 4, and its lexing is wrong for a raw byte string (a04 to a11);
  - the inner `forbid` compared with the table's only on the routes listed, with `cargo check`, and why `--force-warn` differs not looked into;
  - which code blocks rustdoc compiles: the earlier answer was wrong (a06 to a09), and rustdoc's documentation was not read;
  - that the identifier rule costs nothing today, resting on the stand-in and the reviewer's grep;
  - linker arguments, and Cargo configuration outside the workspace, argued;
  - (a2) with the variant, not built as one prototype, and X6's reading of `SigBlk`, not prototyped;
  - (g)'s acknowledgement, not prototyped;
  - the loader case, argued;
  - the PID namespace's first process, a reading of one observation;
  - whether `prlimit` is on the CI runners, and the runners' SIGXFSZ disposition;
  - whether bash run as `sh` counts 512-byte blocks (from memory).
- **The brief of the first revision named `rust-toolchain.toml`**, which does not exist. The pin is `RUST_TOOLCHAIN: "1.100.1"` in `.github/workflows/ci.yml`.
- **Where the specification does not decide:**
  1. For `build` and `--help`, whether a process ended by a signal its own write provoked has departed from row 2 and C2. X4 makes the question moot for this command without choosing a reading. With X4 the text leaves it open for any other compiler without saying so, so requirement 4 is knowingly not met in the text (L4). X5 decides it in words.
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

**At the coordinator's request, before the reviewers saw `bbc4cba`** (not a review): `48ab4e0` changed the sentences on the task's paths, and weighed and took form (iii).

**The reviews of `69c8895`.**
- The guardian: may merge as Proposed once L1 is corrected; L2 to L6.
- The reviewer: CHANGES REQUESTED on J1; J2 to J4.

This revision changes, in summary:
- **L1:** the claim about who decides a change of a task's paths is gone. The repository's rule is stated with its sources, along with one sentence of fact: the coordinator has said it will make no change to this task's paths without telling the owner first. Forms (i) and (iii) were weighed again on their merits, and X3 takes (i).
- **J1:**
  - The reviewer's identifier rule is in item 2. The stand-in so changed fails a01 to a03, and finds none of those identifiers today.
  - Every claim is narrowed to a tripwire, and review is named as what stands against a deliberate route. a01 was run on today's sources to show the same of today's `forbid`.
  - X3 is still recommended, with the reasons stated.
- **J2:** a04 to a11 are probes the Rust test must fail on. The words of items 2 to 4 now cover them. Old line 877 is corrected.
- **J3 and L6:** `--force-warn` through a `.cargo/config.toml` in the repository. "As strong as (i)" was true of (iii)'s test, not its compiler. "No worse than today" is qualified.
- **J4:** 14 limited cases.
- **L2:** the workspace-wide rules are listed as rules, with ADR-0010 C2's option (c).
- **L3:** the owner's list is the guardian's eleven points, corrected.
- **L4:** requirement 4 against X4 is stated.
- **L5:** X6's unit tests parse `SigBlk`.

## Next ready tasks and blockers
- The coordinator asks the guardian and the reviewer to report on this revision.
- After it merges as Proposed, the acceptance pull request: X3 and X4, with the owner told of X3; or, if X3 is refused, X5 and X6 with X5's text applied as `x5-apply-b` shows.
- If X3 is accepted, before any implementer is briefed for X4:
  - a reviewed pull request of its own that adds `Cargo.lock` to VTX-025's `allowed_paths` (`.claude/skills/vertex-next/SKILL.md`);
  - the harness changed ("Follow-up" 5);
  - the root `Cargo.toml` commented ("Follow-up" 6). This line said "optionally" when the record merged; the acceptance step makes it definite, as the guardian of `192061e` asked (M5).

  All three are the coordinator's. The coordinator has said it will make no change to this task's paths without telling the owner first.
- Then the implementation, tests first: "Follow-up" 2 or 2'.

Blocker: none for this step.

## Owner approval if applicable
At acceptance, not now, the owner is told of X3, or of X5 if X3 is refused, and may overrule it. The guardian of `2b1ce59` holds that X3 is the coordinator's to accept with the owner told, not reserved to the owner, and that the harness change after it is not a change of governance. Nothing here needs the owner's approval as Proposed.
