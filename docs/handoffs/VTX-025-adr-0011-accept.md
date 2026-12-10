# Engineering handoff — VTX-025, ADR-0011: X3 and X4 put forward for acceptance (second step)

Task ID: VTX-025
Primary: Claude (implementer agent)
Reviewer: a Claude specification guardian agent and a Claude reviewer agent, on the pull request that puts X3 and X4 forward. Both are same-vendor agent reviews, not independent ones. Neither has reported on this step yet.
Branch: `docs/adr-0011-accept`
Base SHA: `53d7d6b` (`main`, the merge of pull request #56, the squash of `192061e`). Commits on the branch:
- `913927a`: the coordinator's claim (VTX-025's board entry and README row);
- the commit that adds this handoff, with the record's changes.

Head SHA: recorded in `orchestration/tasks/board.json`, field `head_sha` of VTX-025.
Status: second step, for review. X3 and X4 say Accepted on 2026-12-10. That takes effect by the merge of this pull request, after the guardian's report and the reviewer agent's approval of its exact head; an answer either objects to goes back to Proposed. X5 and X6 stay Proposed, not taken, as the fallback if the owner overrules X3. No code and no specification text changed, and the implementing step has not begun.

## Scope and acceptance criteria
The board's acceptance of VTX-025 (in part): "The acceptance, with any specification text, merges in its own pull request before any code is written; then the command changes, tests first." This is that pull request, for X3 and X4. The coordinator's brief asked for four things, and nothing more:
1. X3's and X4's status lines written as ADR-0010's were at the same stage, and what becomes of X5 and X6.
2. The conditions of the reports on `192061e`: the guardian's M2 to M5, its three requirements on L4 and its changes to the owner's list; the reviewer's M1 to M3, and I1 to I3 into "Follow-up".
3. "Follow-up" in the order: (a) the owner told, then the pull request that adds `Cargo.lock` to the task's paths; (b) the coordinator's pull request for the harness and the root `Cargo.toml`'s comment; (c) the implementing step, tests first.
4. This handoff.

What this change writes:
- `docs/decisions/0011-file-size-limit.md`;
- this file;
- two lines of the first step's handoff, `docs/handoffs/VTX-025-file-size-limit.md` (the reviewer's M2 and the guardian's M5), each saying that it was corrected after the merge.

It writes no code, no specification text (X3 and X4 add none), nothing in `tools/cli/`, ADR-0010, the board or the README. X3's and X4's substance, the options, the evidence and X5's quoted texts are unchanged, except where a finding below asked for a change.

## Specification and ADR references
- ADR-0011 as merged at `53d7d6b`.
- ADR-0010's status lines at acceptance (pull requests #50 and #54), the model for X3's and X4's; its C2 option (c) and line 249, for the reviewer's M3.
- The guardian's and the reviewer's reports on `192061e` (pull request #56).
- `docs/handoffs/VTX-024-adr-0010-accept-changes.md`, the model for this file.
- VTX-028's board entry, for its `allowed_paths` (`compiler/codegen/x86_64/` and `compiler/codegen/elf/`, not `tools/cli/tests/`).
- `PILLARS.md`'s order, for whether to narrow a rule (M3).

## Implementation and files changed
Line numbers are those of the record at this step's commit.

**1. Status.**
- **Header, lines 3 to 8.** X3 and X4 each have a line, "Accepted on 2026-12-10, in the pull request that "Decision evidence" names". X5 and X6 keep "Proposed, for that case only", under a line saying that they are not taken and are kept, unchanged, as the fallback if the owner overrules X3.
- **Date, line 10:** merged as Proposed in pull request #56, as `53d7d6b`, and X3 and X4 put forward the same day.
- **Reviewers, lines 12 to 15:** a list, as ADR-0010's: the earlier rounds, the reports on `192061e`, and that the head that says Accepted merges only with both agents' reports on it.
- **Decision authority, line 17:** the guardian of `192061e` finds the check's rules a first-row decision with the owner told, with no RFC needed. **Line 19:** X5 is put forward only if X3 is refused, which now means overruled.
- **Decision evidence, lines 22 to 25:** the record as proposed (pull request #56 and its four reviewed heads, merged as `53d7d6b`), and the acceptance, with `#NN` for the coordinator to complete (below).
- **X3's status line (676) and X4's (744):** accepted on 2026-12-10, by the coordinator, on the guardian's report and the reviewer agent's approval of the pull request's head; their row; proposed in #56 and put forward after it merged; not yet implemented. X4's says it is accepted knowing requirement 4 stays unmet in the text for other compilers, and that it falls with X3 if the owner overrules X3.
- **X5's status line (780), its "What would change it" (834), and X6's status line (837):** not taken, kept as the fallback. X5's "is withdrawn" is gone, since X5 is kept.

**2. The conditions.**
- **Guardian M2, the gate.** Test 16 in "Follow-up" 2 now says that X4's code does not merge while the Rust test passes any listed probe. The one alternative: the claim on spellings under (a1) (line 430) and point 9 of the owner's list are narrowed, in the same reviewed change, to leave out each probe the test passes, and the owner is told. Line 430 and point 9 say the same.
- **Guardian M3, the rules' costs.** A new bullet under (a1) (line 398) names them:
  - `asm` and `include` refused as ordinary names, `asm` being a natural module name in VTX-028's paths;
  - `#[doc(hidden)]` refused;
  - a task that needs any of them needs the test file in its `allowed_paths`, which VTX-028's do not include;
  - the harness to brief the rules.

  "Amendments", "Consequences and risks", point 8 and "Follow-up" 5 say the same.
- **Whether to narrow a rule (M3).** A second new bullet (line 404) weighs it, and narrows none:
  - **`include`.** Narrowing it to its invocations and `use` declarations misses a13, a probe written for this. a13 is a local macro that takes `include` as an identifier and invokes `$m!`, to include a `.txt` file that exports a macro whose expansion is `unsafe`. It passes `cargo check` on today's sources, under today's `forbid`, and the bare name catches it.
  - **`asm`.** `asm!` needs an `unsafe` block (E0133, checked), so the count of the keyword refuses it however the identifier rule reads. But the narrowing would make the test read `use` trees, for the sake of a name.
  - **`doc`.** Its narrowing was not tried, so it is not proposed.

  a13 is added to test 16's probes.
- **Guardian M4, with the reviewer's M1.**
  - "Weighed again" (line 636) compares like for like. The check could be had without X3, so X3 makes the honest statement smaller by one crate leaving `forbid` and one `unsafe` call (the keyword twice in code, where today it is only in comments), in exchange for keeping C13. The conclusion is stated as my judgement.
  - The bullet by pillar (line 619) says the check could be had without X3.
  - "Closes" is now "refuses" (line 664).
  - The absence of compiled doctests is credited to the reviewer of `192061e`'s count, not the stand-in (line 186).
- **Guardian M5.** Point 2 and "Follow-up" 6 make the root `Cargo.toml`'s comment definite, in the coordinator's pull request of step (b). The first handoff's "optionally" is corrected.
- **Guardian on L4.** X4's status line, a new bullet in its section on requirement 4 (line 763), point 12, and "Follow-up" 4 say what it asked:
  - X4 is accepted knowing requirement 4 stays unmet in the text for other compilers;
  - the owner is told;
  - no VTX-011 fixture assumes either reading for compilers in general.
- **The owner's list.** Points 8 to 10 are changed as the guardian asked: point 8 lists the rules with their costs, point 9 has the gate, and point 10 gives the follow-up pull requests in order, with the harness briefing the rules and the root comment made. Points 12 (requirement 4) and 13 (X4 applies to the whole process) are added. X4's "What a user would see change" gains the inherited disposition of a child.
- **Reviewer M2.** "In every form, the one crate at `deny`" (line 306) and "Not established" (line 1026) now attribute the reviewers' runs:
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

No code for X4 is written until (a) and (b) have merged. If the owner overrules X3, none of these happens, and X5 and X6 are put forward instead. The numbered items are kept, so the record's cross-references still hold. Item 1 describes this pull request, item 2 waits for (a) and (b), and items 5 and 6 say "now that X3 is accepted".

**4. "Review"** has an entry for the reports on `192061e`, with a line for each finding and for the status, the order and the narrowing.

### What the coordinator changes
- **Line 24**, in "Decision evidence": replace `#NN` with the number of this pull request. It is the only placeholder. `grep -n '#NN' docs/decisions/0011-file-size-limit.md` finds it.
  - Done by the coordinator in `5562416`: the pull request is #57, and the record no longer holds the placeholder. The same commit moved the task's board entry and README row to review.
- **No SHA is needed.** ADR-0010's form for an acceptance names the pull request and "both agents' reports on that pull request", or "the head that says Accepted". A commit cannot carry its own SHA, so the reviewed head's SHA cannot be in the record that it reviews.
- **If the merge's local date is not 2026-12-10**, the date changes on lines 4, 5, 676 and 744, and in the first bullet of the new Review entry. `grep -n 'Accepted on 2026-12-10\|accepted on 2026-12-10'` finds them.
- **If either agent objects to X3 or X4**, those four lines go back to Proposed, as ADR-0010's #54 provided. X4 goes back with X3.

## Decisions (accepted vs proposed)
| Answer | Row | State at this head | Specification text |
| --- | --- | --- | --- |
| X3 | first | Accepted on 2026-12-10, with the merge; the owner told after it, who may overrule it | none |
| X4 | second | Accepted on 2026-12-10, together with X3 | none |
| X5 | first | Proposed, not taken; the fallback if the owner overrules X3 | its three texts, not applied |
| X6 | second | Proposed, not taken; with X5 | none beyond X5's |

**What changes for a user:** nothing until the implementing step merges. Then, X4's "What a user would see change".

**What changes for another compiler:** nothing. X4 adds no text, and ADR-0010's open question stays open in the text for every compiler but this one. That is why requirement 4 stays unmet in the text.

**Choices a reviewer should question.**
1. **The status lines name the pull request through "Decision evidence"**, rather than each carrying its number as ADR-0010's do. That leaves one line to complete. It makes the status lines longer to read.
2. **No rule is narrowed (M3).** `asm` alone could probably be narrowed with no loss found, since `asm!` needs `unsafe`. I kept the bare name because the narrowing makes the test harder to write correctly, and the cost is a name. A reviewer who weighs developer experience higher than I do may prefer narrowing `asm` alone.
3. **a13 is added to test 16's probes.** That adds a requirement to the gate. It came from the M3 experiment, and the bare-name rule fails it.
4. **The gate keeps the guardian's alternative**, narrowing the claim in the same change. I would rather the test failed every probe, but the guardian offered both.
5. **"Weighed again" now ends on a judgement, said to be one.** The decision is unchanged; its wording no longer claims the trade is free.
6. **The order is a block above the numbered items**, not a renumbering, so the record's many references to "Follow-up" 1, 2, 5, 6, 7 and 16 hold.
7. **Point 8 lists every rule of the check that binds other tasks**, including "a manifest that does not take the workspace's lints", which the Amendments row did not name.
8. **X5's "What would change it" was rewritten** from "is withdrawn" to "is kept", because the brief keeps X5 as the fallback.
9. **The first step's handoff is edited** in two lines, each marked as corrected after the merge, rather than left stale.

## Exact test commands and observed results
**Written before the implementation.** There is no code in this step. For the M3 experiment, I predicted the outcome before running it but did not write it down: a13 compiles on today's sources, the bare-name rule fails it, and the narrowed rule passes it. The probe was written to test that prediction.

**The narrowing, on the stand-in.** In `/tmp/claude-1000/s/949422902579/scratchpad/try-025/m3-narrow/`, a fresh directory outside the repository. Steps:
- `ws/` is a copy of the worktree's `Cargo.toml`, `Cargo.lock`, `compiler/`, `tools/`, `examples/` and `tests/` at `913927a`, whose code is `main`'s.
- `crate/` is a copy of the stand-in's form (i) base.
- `python3 -I a13.py <copy>` applied a13 to each.
- `narrow/check_unsafe.py` is stand-in d (`try-025/check-standin-d/check_unsafe.py`), with item 2's identifier loop changed: `global_asm`, `naked_asm` and `macro_export` stay bare, and `asm` and `include` are refused only when followed by `!` or inside a `use … ;`.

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

**`asm!` needs `unsafe`.** `orchestration/capped rustc --edition 2024 --crate-type lib probe.rs`, where `probe.rs` holds `pub fn f() { core::arch::asm!("nop"); }`, exit 1: `error[E0133]: use of inline assembly is unsafe and requires unsafe block` (`m3-narrow/asm-needs-unsafe/`).

**The reviewers' runs that the record now cites**, read from their reports and, for form (i), from `review-56-tools/r4th/a1runs-r4.out`, which holds 39 lines for form (i)'s binary: limits 0, 69, 512, 738, 739, 740 and 1,024, each with the signal at its default and blocked, and seven cases with no limit. I did not rerun them.

**`orchestration/checks.sh`**, run as `orchestration/checks.sh > checks.log 2>&1; echo "exit $?"`: the run on the commit that adds this handoff is in the report to the coordinator.

## Skipped tests and why
- **No test of the command**, since no code changed.
- **The narrowed rule** was run on form (i)'s copy and six probes only. It was not run on form (iii), on a04 to a11, or on the probes of `2b1ce59`. That was enough to show the miss the brief asked for.
- **a13** was compiled with `cargo check`, not built into a binary or run. That it gets past today's `forbid` is what the compile shows.
- **Narrowing `doc`** was not tried.

## Correctness/security review notes
- Nothing reachable from a source program changes. X3, once accepted, permits one `unsafe` call that is not yet written.
- The a13 probe and the narrowed stand-in live outside the repository, in fresh scratch directories. Nothing was deleted.
- The gate (M2) keeps the record's one claim about the check true at the implementing step's merge: either the test fails every listed probe, or the claim is narrowed in the same change.

## Known limitations and outstanding questions
- **Where the specification does not decide**, unchanged from the first step:
  1. For `build` and `--help`, whether a process ended by a signal its own write provoked has departed from row 2 and C2. X4 makes that moot for this command. The text leaves it open for every other compiler without saying so, and requirement 4 is knowingly not met there (L4). The owner is told.
  2. Under X5, if it is ever taken, which outcome happens: left open on purpose.
  3. The generated program's trap under the limit: section 5.2, VTX-028.
- **The rules' costs fall on other tasks.** VTX-028 cannot name a module `asm` without a change to the test, which is outside its paths.
- **The owner may overrule X3** after the merge. Then X3 and X4 are not implemented, and X5 and X6 are put forward with X5's text.

## Review findings and resolution
On pull request #56, at `192061e`. Both are same-vendor agent reviews, not independent ones. The record's "Review" has a line for each:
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
After this pull request merges:
- **(a)** The coordinator tells the owner of X3 and X4, with the thirteen points under X3, and then opens a reviewed pull request that adds `Cargo.lock` to VTX-025's `allowed_paths`.
- **(b)** The coordinator's reviewed pull request for the harness's two statements of the rule and the root `Cargo.toml`'s comment. It briefs implementers on the check's rules as well as the exception, and merges before any implementer is briefed for X4.
- **(c)** The implementing step, in `tools/cli/` and `Cargo.lock`, tests first, behind the gate of test 16, with I1 to I3.

Blocker: none for this step. The coordinator completes line 24.

## Owner approval if applicable
None is needed before acceptance. X3 is of the first row: after the merge the owner is told, with the thirteen points under X3, and may overrule it. X4 is of the second row and falls with X3. The guardian of `2b1ce59` holds that X3 is the coordinator's to accept with the owner told, not reserved to the owner.
