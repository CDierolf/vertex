# Engineering handoff — VTX-025, ADR-0011: X3 and X4 put forward for acceptance (second step)

Task ID: VTX-025
Primary: Claude (implementer agent)
Reviewer: a Claude specification guardian agent and a Claude reviewer agent, on pull request #57. Both reported on `e85f2f1`. Both are same-vendor agent reviews, not independent ones. Neither has reported on this revision.
Branch: `docs/adr-0011-accept`
Base SHA: `53d7d6b` (`main`, the merge of pull request #56, the squash of `192061e`). Commits on the branch:
- `913927a`: the coordinator's claim (VTX-025's board entry and README row);
- `718100b`: mine, the first revision: the record put forward, this handoff, and two lines of the first step's handoff;
- `5562416`: the coordinator's: #57 in place of the placeholder `#NN` in "Decision evidence", and VTX-025's board entry and README row moved to review;
- `e85f2f1`: the coordinator's: one line of this handoff, saying the placeholder is completed;
- the commit that adds this revision: the record and this handoff, after the reports on `e85f2f1`.

Head SHA: both agents' reports are on `e85f2f1`. This revision's commit is the next head, which both agents see again before the merge. The coordinator records it in the board's `head_sha` of VTX-025.
Status: second step, second revision, for review. X3 and X4 say Accepted on 2026-12-10 in pull request #57. That takes effect by the merge of #57, after the guardian's report and the reviewer agent's approval of its exact head; an answer either objects to goes back to Proposed. X5 and X6 stay Proposed, not taken, as the fallback if the owner overrules X3. No code and no specification text changed, and the implementing step has not begun.

## Scope and acceptance criteria
The board's acceptance of VTX-025 (in part): "The acceptance, with any specification text, merges in its own pull request before any code is written; then the command changes, tests first." This is that pull request, #57, for X3 and X4.

The coordinator's first brief asked for four things, and nothing more:
1. X3's and X4's status lines written as ADR-0010's were at the same stage, and what becomes of X5 and X6.
2. The conditions of the reports on `192061e`: the guardian's M2 to M5, its three requirements on L4 and its changes to the owner's list; the reviewer's M1 to M3, and I1 to I3 into "Follow-up".
3. "Follow-up" in the order: (a) the owner told, then the pull request that adds `Cargo.lock` to the task's paths; (b) the coordinator's pull request for the harness and the root `Cargo.toml`'s comment; (c) the implementing step, tests first.
4. This handoff.

Its second brief, after the reports on `e85f2f1`, asked for every one of these, in text only, each with a line in the record's "Review", and no change to X3's or X4's substance:
- the guardian's C1 to C3;
- its conditions on later steps;
- its additions to the owner's list;
- its P4 points;
- the reviewer's N1 to N6.

What my commits write:
- `docs/decisions/0011-file-size-limit.md`;
- this file;
- in `718100b`, two lines of the first step's handoff, `docs/handoffs/VTX-025-file-size-limit.md` (the reviewer's M2 and the guardian's M5), each saying that it was corrected after the merge.

My commits write no code, no specification text (X3 and X4 add none), and nothing in `tools/cli/`, ADR-0010, `docs/architecture/`, the board or the README. The coordinator's `913927a` and `5562416` change VTX-025's board entry and README row. Its `5562416` also completes the placeholder in the record, and its `e85f2f1` adds one line to this file. X3's and X4's substance, the options, the evidence and X5's quoted texts are unchanged, except where a finding below asked for a change.

## Specification and ADR references
- ADR-0011 as merged at `53d7d6b`.
- ADR-0010's status lines at acceptance (pull requests #50 and #54), the model for X3's and X4's. Its line 30, "The five that change accepted text stay in this record by the coordinator's decision. The procedure is the same as for a separate RFC." Its C2 option (c) and line 249, for the reviewer's M3.
- The guardian's and the reviewer's reports on `192061e` (pull request #56) and on `e85f2f1` (pull request #57).
- `docs/architecture/compiler.md` line 3: "Rust bootstrap can be a workspace with compiler library and CLI; split crates only when interfaces justify it."
- The root `Cargo.toml` line 3 ("Two packages"); `CLAUDE.md` line 3; `CODE_REVIEW.md`; `.claude/README.md` line 72; `GOVERNANCE.md` line 11.
- `docs/handoffs/VTX-024-adr-0010-accept-changes.md`, the model for this file.
- VTX-028's board entry, for its `allowed_paths` (`compiler/codegen/x86_64/` and `compiler/codegen/elf/`, not `tools/cli/tests/`).
- `PILLARS.md`'s order, for whether to narrow a rule (M3).

## Implementation and files changed
### Second revision, after the reports on `e85f2f1`
The guardian found that X3 may be accepted at a head that fixes C1 to C3, text only, and that X4 is right as written. The reviewer approved with nonblocking suggestions, N1 to N6. This revision makes each of them. Line numbers are those of the record at this revision's commit. The record's "Review" has the entry "The reports on `e85f2f1`" (line 1211), with a line for each.

**The guardian.**
- **C1, what overruling X3 costs, by when.** X3's status line (684), point 3 of the owner's list (716) and the order at the top of "Follow-up" (938) now say it:
  - before step (b) merges, nothing written is undone;
  - after (b), the harness's two lines and the root `Cargo.toml`'s comment are put back;
  - after (c), the crate, the call, the test and the five lines of `Cargo.lock` are removed as well.

  Each is done in a reviewed change before X5 and X6 are put forward. "Follow-up" 1 says that what has merged is undone first.
- **C2, the architecture's rule on crates.** A new Amendments row (1038) cites `docs/architecture/compiler.md` line 3, with the reason for the third package: Cargo sets lint levels for a whole package ("Three forms"). Point 7 (731), "Supersedes" (31), the conclusion of "Which form" (674) and "Consequences and risks" (1059) name it. The architecture document is not edited; it is outside the task's paths.
- **C3, the manifest rule and a redundant `forbid`.** The rule that every other manifest takes `[lints] workspace = true` is now in the Amendments row (1037), "Consequences and risks" (1060) and "Follow-up" 5 (1015), as it was in point 8. The cost of counting `unsafe_code`, that a redundant `#![forbid(unsafe_code)]` anywhere is refused, is under (a1) (407), in point 8, the Amendments row and "Consequences and risks".
- **The conditions on later steps**, in "Follow-up":
  - step (a): the report to the owner is posted on #57 before the `Cargo.lock` pull request opens, and that pull request cites it;
  - step (b): every rule is briefed, the rule on manifests included, and the root `Cargo.toml`'s "Two packages" is made true once `vertex-xfsz` lands (also item 6, line 1027);
  - VTX-011: the coordinator copies item 4 into VTX-011's board entry before it is briefed (1011);
  - step (c): the gate and I1 to I3, as before.
- **The owner's list.** Point 3 gains C1, and point 7 gains C2 and N4. Two points are added:
  - point 14 (758), what can be refused on its own: the form, which falls back to (iii); the rules for the whole workspace; the hand-written declaration, for the `libc` crate;
  - point 15 (762), what X3 and X4 buy: C13 kept, the accepted status in every case found, and no temporary file left behind.
- **The P4 points.**
  - Requirement 3 (218) says that X3 grants the exception, in #57, in place of "does not treat it as granted".
  - The header (4, 5) and the status lines of X3 (684) and X4 (771) name #57 directly.
  - Decision authority (22) gains ADR-0010's sentence: the first-row answers, X3 and X5, stay in this record by the coordinator's decision, by the same procedure as a separate RFC.
  - The guardian's finding that the two harness lines are not governance is in Decision authority (23) and "Follow-up" 5 (1024), and the open line in "Not established" (1089) now records it.
  - The board's `head_sha` and review field, and the pull request's body, are the coordinator's.

**The reviewer.**
- **N1, the gate's alternative**, is dropped from (a1)'s claim (437), point 9 (751), step (c) and test 16 (984). The gate has one form: X4's code does not merge while the Rust test passes a probe that the record lists. Narrowing what X3 promises would be an amendment of a first-row answer, with a guardian's report. The earlier Review line on M2 says the alternative was dropped.
- **N2, a07b**, is in (a1)'s probes (394) and test 16's, with the reviewer's run. Test 16 adds a second computation (983): rustdoc's own count of doctests is 0 at the implementing step's head, and not 0 with each of a06 to a09 and a07b applied. Its handoff gives both counts.
- **N3, the rules said four ways.** The Amendments row (1037), point 8 (733) and "Follow-up" 5 (1015) now restate items 2 to 4 in the same words. That adds the rule that only the exception may name `unsafe_code`, the rule on manifests, and block doc comments. "A doctest that compiles" becomes "every code fence in a doc comment is tagged `text`". The cost is named under (a1) (406), in point 8, the Amendments row and "Consequences and risks": a fence tagged `sh`, `toml` or `ignore` is refused, although rustdoc compiles none of them.
- **N4, the call's position in `main`.** Test 16 (974) checks that `main` begins with the call, with a probe that puts a statement before it. "Why it is sound" (314), "Which form" (669, 674) and point 7 name it: (iii)'s pin of `main.rs` gave it, and (i) must test it.
- **N5, "Follow-up" 2.**
  - Tests 3, 7, 8 and the half of 15 with no limit are named as guards that cannot fail first (950).
  - "The guard" (952) says that dash unblocks a blocked signal and bash does not, with the reviewer's run, and that the guard reads the test process's own state.
  - `kill -XFSZ` is under "What no test covers" (994), with the reason.
- **N6, this file.** It lists the four commits and this one, and names the reviewed head rather than pointing at the board's `head_sha`. Its lines on the board and on the placeholder are corrected.

### First revision, `718100b`
Line numbers in this section are those of the record at `718100b`. What the second revision changed in it is said above.

**1. Status.**
- **Header, lines 3 to 8.** X3 and X4 each had a line, "Accepted on 2026-12-10, in the pull request that "Decision evidence" names"; the second revision names #57 directly. X5 and X6 keep "Proposed, for that case only", under a line saying that they are not taken and are kept, unchanged, as the fallback if the owner overrules X3.
- **Date, line 10:** merged as Proposed in pull request #56, as `53d7d6b`, and X3 and X4 put forward the same day.
- **Reviewers, lines 12 to 15:** a list, as ADR-0010's: the earlier rounds, the reports on `192061e`, and that the head that says Accepted merges only with both agents' reports on it.
- **Decision authority, line 17:** the guardian of `192061e` finds the check's rules a first-row decision with the owner told, with no RFC needed. **Line 19:** X5 is put forward only if X3 is refused, which now means overruled.
- **Decision evidence, lines 22 to 25:** the record as proposed (pull request #56 and its four reviewed heads, merged as `53d7d6b`), and the acceptance, with the placeholder `#NN`, which the coordinator completed as #57 in `5562416`.
- **X3's status line (676) and X4's (744):** accepted on 2026-12-10, by the coordinator, on the guardian's report and the reviewer agent's approval of the pull request's head; their row; proposed in #56 and put forward after it merged; not yet implemented. X4's says it is accepted knowing requirement 4 stays unmet in the text for other compilers, and that it falls with X3 if the owner overrules X3.
- **X5's status line (780), its "What would change it" (834), and X6's status line (837):** not taken, kept as the fallback. X5's "is withdrawn" is gone, since X5 is kept.

**2. The conditions of the reports on `192061e`.**
- **Guardian M2, the gate.** Test 16 in "Follow-up" 2 said that X4's code does not merge while the Rust test passes any listed probe, with one alternative: narrowing the claim on spellings in the same change. The second revision dropped the alternative (N1).
- **Guardian M3, the rules' costs.** A new bullet under (a1) (line 398) named them: `asm` and `include` refused as ordinary names, `asm` being a natural module name in VTX-028's paths; `#[doc(hidden)]` refused; a task that needs any of them needs the test file in its `allowed_paths`, which VTX-028's do not include; and the harness to brief the rules. "Amendments", "Consequences and risks", point 8 and "Follow-up" 5 said the same.
- **Whether to narrow a rule (M3).** A second new bullet (line 404) weighed it, and narrowed none:
  - **`include`.** Narrowing it to its invocations and `use` declarations misses a13, a probe written for this. a13 is a local macro that takes `include` as an identifier and invokes `$m!`, to include a `.txt` file that exports a macro whose expansion is `unsafe`. It passes `cargo check` on today's sources, under today's `forbid`, and the bare name catches it.
  - **`asm`.** `asm!` needs an `unsafe` block (E0133, checked), so the count of the keyword refuses it however the identifier rule reads. But the narrowing would make the test read `use` trees, for the sake of a name.
  - **`doc`.** Its narrowing was not tried, so it is not proposed.

  a13 was added to test 16's probes.
- **Guardian M4, with the reviewer's M1.**
  - "Weighed again" (line 636) compares like for like. The check could be had without X3, so X3 makes the honest statement smaller by one crate leaving `forbid` and one `unsafe` call (the keyword twice in code, where today it is only in comments), in exchange for keeping C13. The conclusion is stated as my judgement.
  - The bullet by pillar (line 619) says the check could be had without X3.
  - "Closes" became "refuses" (line 664).
  - The absence of compiled doctests is credited to the reviewer of `192061e`'s count, not the stand-in (line 186).
- **Guardian M5.** Point 2 and "Follow-up" 6 make the root `Cargo.toml`'s comment definite, in the coordinator's pull request of step (b). The first handoff's "optionally" is corrected.
- **Guardian on L4.** X4's status line, a new bullet in its section on requirement 4 (line 763), point 12, and "Follow-up" 4 say what it asked:
  - X4 is accepted knowing requirement 4 stays unmet in the text for other compilers;
  - the owner is told;
  - no VTX-011 fixture assumes either reading for compilers in general.
- **The owner's list.** Points 8 to 10 changed as the guardian asked: point 8 lists the rules with their costs, point 9 has the gate, and point 10 gives the follow-up pull requests in order, with the harness briefing the rules and the root comment made. Points 12 (requirement 4) and 13 (X4 applies to the whole process) were added. X4's "What a user would see change" gained the inherited disposition of a child.
- **Reviewer M2.** "In every form, the one crate at `deny`" (line 306) and "Not established" (line 1026) attribute the reviewers' runs:
  - the reviewer of `69c8895`'s probes 06, 07, 13, 20 and `-A` on form (iii)'s `main.rs`, and its 23 cases on form (iii)'s binary;
  - the reviewer of `192061e`'s run of form (i)'s binary through the same harness, and its e12 to e14 on `vertex-xfsz`;
  - what neither ran.

  The first handoff's "five limited cases" says the same.
- **Reviewer M3.** The Amendments row: ADR-0010 C2's option (c) is a `--version` line, and that record only notes that printing the git revision would need a build script. "Consequences and risks" and point 8 say the same.
- **Reviewer I1 to I3** are in "Follow-up" 2 under test 16, for the implementing step.

**3. "Follow-up."** A block at its top (line 906) gives the order after acceptance:
- (a) the owner told, then the reviewed pull request that adds `Cargo.lock` to the task's paths;
- (b) the coordinator's reviewed pull request for the harness, which also briefs the rules, and the root `Cargo.toml`'s comment, before any implementer is briefed;
- (c) the implementing step, tests first, behind the gate.

No code for X4 is written until (a) and (b) have merged. The numbered items are kept, so the record's cross-references still hold. Item 1 describes this pull request, item 2 waits for (a) and (b), and items 5 and 6 say "now that X3 is accepted".

**4. "Review"** has an entry for the reports on `192061e`, with a line for each finding and for the status, the order and the narrowing.

### What the coordinator changes
- **Nothing is left to complete in the record.** The placeholder `#NN` was completed as #57 in the coordinator's `5562416`, and this revision names #57 on the status lines as well. No SHA is needed: ADR-0010's form names the pull request and "the head that says Accepted", and a commit cannot carry its own SHA.
- **If the merge's local date is not 2026-12-10**, the date changes on lines 4, 5, 684 and 771, and on line 1197, the Review line on the status. `grep -n 'Accepted on 2026-12-10\|accepted on 2026-12-10'` finds those five.
- **If either agent objects to X3 or X4**, lines 4, 5, 684 and 771 go back to Proposed, as ADR-0010's #54 provided. X4 goes back with X3.
- **The board and README:** VTX-025's `head_sha` and review field are the coordinator's to bring up to date after this commit.

## Decisions (accepted vs proposed)
| Answer | Row | State at this head | Specification text |
| --- | --- | --- | --- |
| X3 | first | Accepted on 2026-12-10 in pull request #57, with the merge; the owner told after it, who may overrule it | none |
| X4 | second | Accepted on 2026-12-10 in pull request #57, together with X3 | none |
| X5 | first | Proposed, not taken; the fallback if the owner overrules X3 | its three texts, not applied |
| X6 | second | Proposed, not taken; with X5 | none beyond X5's |

**What changes for a user:** nothing until the implementing step merges. Then, X4's "What a user would see change".

**What changes for another compiler:** nothing. X4 adds no text, and ADR-0010's open question stays open in the text for every compiler but this one. That is why requirement 4 stays unmet in the text.

**Choices a reviewer should question.**
1. **C1 says "before (b)" where the brief said "before (c)".** (b) changes the harness's lines and the root `Cargo.toml`'s comment. So an overrule between (b) and (c) has those to put back, though nothing of the code. The record gives the cost step by step.
2. **`kill -XFSZ` is under "What no test covers"**, with a reason, rather than given a test. A signal that arrives before the call in `main` still ends the command, so a test would have to wait for the command to block on a FIFO and read `/proc`, which depends on timing. That a signal before the call ends the command is argued, not run.
3. **The second computation of N2 is placed on the implementing step**, which shows rustdoc's count in its handoff. Whether it also runs in `orchestration/checks.sh` or CI is the coordinator's, since both are outside the task's paths.
4. **The rules are restated in the same words in three places**: the Amendments row, point 8 and "Follow-up" 5. That answers N3, but a later change to one must change all three.
5. **Point 14 says what follows if a part is refused.** Those consequences are mine, from the record:
   - the form falls back to (iii), as X3's "What would change it" says;
   - refusing the rules narrows the claim on spellings, as an amendment of X3;
   - the `libc` crate keeps the call `unsafe` and adds the first external crate.
6. **The architecture row explains the third package and edits nothing.** `docs/architecture/compiler.md` is outside the task's paths, and the guardian asked for the rule to be named, not changed.
7. **No rule is narrowed (M3, first revision).** `asm` alone could probably be narrowed with no loss found, since `asm!` needs `unsafe`. I kept the bare name, because the narrowing makes the test harder to write correctly, and the cost is a name.
8. **a13, a07b and the probe on the start of `main` are added to test 16's probes.** Each adds a requirement to the gate.
9. **"Weighed again" ends on a judgement, said to be one** (first revision). The decision is unchanged.
10. **The order is a block above the numbered items**, not a renumbering, so the record's references to "Follow-up" 1, 2, 5, 6, 7 and 16 hold.
11. **The first step's handoff is edited** in two lines, each marked as corrected after the merge, rather than left stale (first revision).

## Exact test commands and observed results
**Written before the implementation.** There is no code in this step.

**Second revision.** I ran no new experiment. The facts it adds come from the reports on `e85f2f1`, attributed where they are used, and not rerun by me:
- the reviewer's a07b and its runs;
- the fences that rustdoc does not compile;
- dash's unblocking of SIGXFSZ;
- `kill -XFSZ` against form (i).

The quotations from `docs/architecture/compiler.md`, `Cargo.toml`, `CLAUDE.md`, `CODE_REVIEW.md`, `.claude/README.md` and ADR-0010 were read at `e85f2f1`.

**First revision: the narrowing, on the stand-in.** In `/tmp/claude-1000/s/949422902579/scratchpad/try-025/m3-narrow/`, a fresh directory outside the repository. Steps:
- `ws/` is a copy of the worktree's `Cargo.toml`, `Cargo.lock`, `compiler/`, `tools/`, `examples/` and `tests/` at `913927a`, whose code is `main`'s.
- `crate/` is a copy of the stand-in's form (i) base.
- `python3 -I a13.py <copy>` applied a13 to each.
- `narrow/check_unsafe.py` is stand-in d (`try-025/check-standin-d/check_unsafe.py`), with item 2's identifier loop changed: `global_asm`, `naked_asm` and `macro_export` stay bare, and `asm` and `include` are refused only when followed by `!` or inside a `use … ;`.

I predicted the outcome before running it but did not write it down: a13 compiles on today's sources, the bare-name rule fails it, and the narrowed rule passes it.

```text
$ cd ws && VERTEX_SECONDS=400 orchestration/capped cargo check --locked -p vertex-cli --all-targets
cargo check on today's sources with a13: exit 0

d       a13 on form (i): FINDING compiler/lib.rs: the identifier `include` 1 finding(s): FAIL
narrow  a13 on form (i): 0 finding(s): pass
narrow  a01-alias-global_asm-via-compiler-macro    2 finding(s): FAIL
narrow  a02-alias-include-in-compiler              1 finding(s): FAIL
narrow  a03-cfg_attr-path-in-compiler              1 finding(s): FAIL
narrow  a01c-alias-global_asm-direct-in-lib        1 finding(s): FAIL
narrow  a02c-alias-include-direct-in-lib           1 finding(s): FAIL
narrow  base form (i): 0 finding(s): pass
```

The outputs are in `m3-narrow/a13-check.txt` and `m3-narrow/a13-standins.txt`.

**First revision: `asm!` needs `unsafe`.** `orchestration/capped rustc --edition 2024 --crate-type lib probe.rs`, where `probe.rs` holds `pub fn f() { core::arch::asm!("nop"); }`, exit 1: `error[E0133]: use of inline assembly is unsafe and requires unsafe block` (`m3-narrow/asm-needs-unsafe/`).

**First revision: the reviewers' runs that the record cites**, read from their reports and, for form (i), from `review-56-tools/r4th/a1runs-r4.out`, which holds 39 lines for form (i)'s binary: limits 0, 69, 512, 738, 739, 740 and 1,024, each with the signal at its default and blocked, and seven cases with no limit. I did not rerun them.

**`orchestration/checks.sh`**, run as `orchestration/checks.sh > checks.log 2>&1; echo "exit $?"`:
- at `718100b`: exit 0; pass for format, lint, test, documentation, task board and harness; `revision 718100b…`;
- the run on the commit that adds this revision is in the report to the coordinator.

## Skipped tests and why
- **No test of the command**, since no code changed.
- **The narrowed rule** was run on form (i)'s copy and six probes only. It was not run on form (iii), on a04 to a11, or on the probes of `2b1ce59`. That was enough to show the miss the brief asked for.
- **a13** was compiled with `cargo check`, not built into a binary or run. That it gets past today's `forbid` is what the compile shows.
- **Narrowing `doc`** was not tried.
- **a07b, the fences, dash's unblocking and `kill -XFSZ` against form (i)** are the reviewer of `e85f2f1`'s runs. I did not repeat them.

## Correctness/security review notes
- Nothing reachable from a source program changes. X3, once accepted, permits one `unsafe` call that is not yet written.
- The gate has one form (N1): X4's code does not merge while the Rust test passes a listed probe. Narrowing what X3 promises needs a guardian's report, as an amendment of a first-row answer.
- In form (i) the call's place first in `main`, on which its soundness rests, is checked by test 16 (N4), since nothing else pins it.
- The a13 probe and the narrowed stand-in live outside the repository, in fresh scratch directories. Nothing was deleted.

## Known limitations and outstanding questions
- **Where the specification does not decide**, unchanged from the first step:
  1. For `build` and `--help`, whether a process ended by a signal its own write provoked has departed from row 2 and C2. X4 makes that moot for this command. The text leaves it open for every other compiler without saying so, and requirement 4 is knowingly not met there (L4). The owner is told.
  2. Under X5, if it is ever taken, which outcome happens: left open on purpose.
  3. The generated program's trap under the limit: section 5.2, VTX-028.
- **The rules' costs fall on other tasks.** VTX-028 cannot name a module `asm` without a change to the test, which is outside its paths.
- **The owner may overrule X3** after the merge. What that costs depends on how far (a) to (c) have gone (C1). Then X5 and X6 are put forward with X5's text.
- **`docs/architecture/compiler.md` still says "split crates only when interfaces justify it"**, and the record's Amendments row is where the reason for the third package is found.

## Review findings and resolution
**On pull request #57, at `e85f2f1`.** Both are same-vendor agent reviews, not independent ones. The record's "Review" has a line for each, made in this revision:
- **The guardian:** X3 may be accepted at a head that fixes C1 to C3, text only; X4 right as written.
  - C1: the cost of an overrule, by step.
  - C2: the architecture's rule on crates, in the Amendments and point 7.
  - C3: the manifest rule in three more places, and the cost of a redundant `forbid`.
  - The conditions on steps (a) and (b) and on VTX-011, in "Follow-up".
  - The owner's list: points 3 and 7 extended, 14 and 15 added.
  - P4: "does not treat it as granted"; #57 on the status lines; ADR-0010's sentence on first-row answers; the harness lines not governance. The board's fields and the pull request's body are the coordinator's.
- **The reviewer:** approved with nonblocking suggestions.
  - N1: the gate's alternative dropped.
  - N2: a07b, and rustdoc's own count.
  - N3: the rules restated in the same words.
  - N4: the start of `main` checked.
  - N5: the guards, dash, `kill -XFSZ`.
  - N6: this file.

**On pull request #56, at `192061e`**, made in `718100b`:
- **The guardian:** routine; may merge as Proposed.
  - M1, the pull request's text, was the coordinator's to fix there.
  - M2: the gate.
  - M3: the costs, and no rule narrowed, with a13.
  - M4: "Weighed again", "refuses", and the count of doctests.
  - M5: the root comment made definite.
  - L4: its three requirements.
  - Its owner's list: points 8 to 10 changed, and 12 and 13 added.
- **The reviewer:** approved with nonblocking suggestions.
  - M1: like for like, with M4.
  - M2: the runs attributed, in the record and the first handoff.
  - M3: C2's option (c) is a `--version` line.
  - I1 to I3: in "Follow-up" 2.

## Next ready tasks and blockers
After pull request #57 merges:
- **(a)** The coordinator tells the owner of X3 and X4, with the fifteen points under X3, in a report posted on #57. Then it opens a reviewed pull request that adds `Cargo.lock` to VTX-025's `allowed_paths`, citing that report.
- **(b)** The coordinator's reviewed pull request for the harness's two statements of the rule and the root `Cargo.toml`'s comment. It briefs implementers on every rule of the check as well as the exception, the rule on manifests included, and merges before any implementer is briefed for X4. "Two packages" in the root `Cargo.toml` is made true once `vertex-xfsz` lands.
- **VTX-011:** before it is briefed, the coordinator copies "Follow-up" 4 into its board entry.
- **(c)** The implementing step, in `tools/cli/` and `Cargo.lock`, tests first, behind the gate of test 16. It covers I1 to I3, the start of `main`, and rustdoc's own count of doctests.

Blocker: none for this step.

## Owner approval if applicable
None is needed before acceptance. X3 is of the first row: after the merge the owner is told, with the fifteen points under X3, and may overrule it, at the cost the record gives for each step. X4 is of the second row and falls with X3. The guardian of `2b1ce59` holds that X3 is the coordinator's to accept with the owner told, not reserved to the owner. The guardian of `e85f2f1` finds no owner decision needed.
