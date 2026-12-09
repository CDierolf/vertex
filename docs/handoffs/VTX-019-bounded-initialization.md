# Engineering handoff — VTX-019, initialisation check in bounded memory

Task ID: VTX-019 (issue #27)
Primary: Claude (Claude Code)
Reviewer: Claude reviewer agent (same-vendor agent review; ChatGPT left the project on 2026-12-09 before reviewing this)
Branch: `feat/VTX-019-bounded-init`
Base SHA: see `orchestration/tasks/board.json`, field `base_sha` of VTX-019
Head SHA: see `orchestration/tasks/board.json`, field `head_sha` of VTX-019 (the commit that holds the code; this file is committed after it)
Status: `done` (merged as `82245de`)

## Scope and acceptance criteria
Issue #27, which the board entry repeats: an exact definite-initialisation analysis whose peak auxiliary allocation is bounded linearly in the function; the same answers for loops, unreachable blocks, several stores and joins, and invalid IDs; deterministic errors; no recursion; no limit on the source; the differential oracle kept and extended; large independent slot and block counts; a source-shaped regression; measured peak memory and time.

In scope: `compiler/ir/initialization.rs` (now a directory), `compiler/ir/tests/`.
Out of scope: everything else. The interface to the verifier is unchanged: `verify.rs` is not touched and no IR shape changes.

## Specification and ADR references
- `compiler/ir/mod.rs`, "Slots": a slot that is not a parameter holds something at a point when every way from the start to that point passes a store to it.
- Issue #27, and the reviewer's ruling in the approval of pull request #25: "A fast path for a store dominating a load with a bounded-memory exact fallback is acceptable; avoid quadratic allocation even for malformed IR."
- Lengauer and Tarjan, "A Fast Algorithm for Finding Dominators in a Flowgraph" (1979), the simple version.

## Implementation and files changed
| File | Contents |
| --- | --- |
| `compiler/ir/initialization/mod.rs` | `loads_of_empty_slots`, same signature and same answers as before |
| `compiler/ir/initialization/graph.rs` | The blocks that can be reached, numbered by a depth-first walk; what leads to each; an order for going through them |
| `compiler/ir/initialization/dominators.rs` | Immediate dominators |
| `compiler/ir/initialization/tests.rs` | The dominators against their definition |
| `compiler/ir/tests/dense.rs` | The check as VTX-008 merged it, moved here unchanged except for its name: now only an oracle for the tests |
| `compiler/ir/tests/bounded.rs` | The new check against the old one, and at sizes the old one could not reach |

`compiler/ir/initialization.rs` is gone; `mod initialization;` in `compiler/ir/mod.rs` finds the directory, so that file did not need to change.

### How it decides
A load of a slot is right without looking further when one of three things holds:

1. the slot is a parameter;
2. a store to the slot stands earlier in the same block;
3. a store to the slot stands in a block that dominates this one.

One walk over the dominator tree settles all three for every load, with a counter for each slot.

What is left are loads that no store dominates. They can still be right: both arms of a branch may store before the arms meet. For those slots, the blocks that can be entered with the slot still empty are found by starting at the first block and not going past a block that stores to the slot. A load is reported exactly when its block is one of them. Sixty-four slots are followed at once, one bit of a word each, with one word for every block.

Rule 3 is only there for speed. Without it the second step gives the same answers (mutation check below), so the dominators cannot make the check wrong by being wrong in the direction of "does not dominate". They could make it wrong in the other direction, which is why they are tested against their definition.

### Memory
Every allocation is a fixed number of words for each block that can be reached, each jump between blocks, each slot, each store or each load. In words:

| What | Size |
| --- | --- |
| Graph: numbers, positions, parents, order (2) | 5 for each block |
| Graph: what leads to each block | 1 for each jump, 1 for each block |
| Dominators: 6 arrays and a scratch list | at most 7 for each block |
| Dominator tree | 2 for each block, and 2 more while it is built |
| Counters of the first step | 2 for each slot |
| Loads no store dominates | 3 for each such load, 2 more for each such slot |
| Blocks that store to each slot | 1 for each store, 1 for each slot |
| Following a group of slots | 2 for each block, and 1 byte for each block |

Nothing is sized by a product of two of these.

### Time
- Dominators: the number of jumps times a logarithm of the number of blocks.
- First step: one pass over the instructions.
- Second step: for each sixty-four slots that have a load no store dominates, passes over the blocks in the order of the graph, going through only the blocks a slot was added to. One pass where there are no loops; one more each time a jump back carries a slot to a block already passed. That is the order and the rule of the check this replaced, which went through every block with every slot in each round, so a group needs no more passes than that check needed rounds.

IR lowered from a source program has no slot for the second step. A variable is stored by its declaration, which every use comes after; the slot of `&&` or `||` is stored in the block that branches; a carried operand is stored at the end of the block it was evaluated in. All three dominate their loads.
IR written by hand can have many such slots. The time is then the number of such slots, divided by sixty-four, times the blocks, times the passes: on every function at most a fixed multiple of the time of the check it replaces, without its memory. Tests hold it to that by counting blocks gone through, not by a clock (below). The worst case is the same as before, and it is the cube of the size, not the square: the slots can be as many as the blocks, and so can the passes, when a chain of jumps back carries a slot one block further in each pass. The reviewer measured that shape (below).

The first version of the second step did not have this property, and the review found it: see "Review findings".

## Decisions (accepted vs proposed)
Accepted before this task: the rule itself, and the shape "fast path for a dominating store, exact fallback in bounded memory".

Proposed here, for the reviewer to rule on:

1. **The old check stays in the tree as test code** (`compiler/ir/tests/dense.rs`). It is the only other complete implementation of the rule that takes invalid IDs, and it is the one already reviewed. It is compiled only for tests.
2. **Sixty-four slots at a time in the second step.** One slot at a time is simpler and was the first version here. It was measured at 145 s for 20,000 hand-written diamonds in an unoptimised build, against 2 s now. The memory is the same order either way: one word for each block.
3. **The second step is not linear in time on IR written by hand: the square of the size without loops, up to the cube with them, as the old check was.** See "Known limitations". The issue asks for bounded allocation; I did not find an exact method that also bounds this time without the machinery of SSA construction, and no compiler input reaches it.

## Exact test commands and observed results
Host: Linux 7.0.0-43, x86-64, Rust 1.100.1.

| Command | Result |
| --- | --- |
| `cargo fmt --all --check` | clean |
| `cargo clippy --workspace --all-targets --locked -- -D warnings` | clean |
| `cargo test --workspace --locked` | 322 compiler tests and 3 command-line tests pass: 303 on `main` with VTX-018 merged, 19 from this task |
| `RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps --locked` | clean |
| `python3 -I orchestration/check_board.py` | 19 tasks valid |

### Tests
All 68 tests of VTX-008 pass unchanged, among them its own differential test: 20,000 random functions against a walk for each slot (`the_verifier_agrees_with_a_walk_of_the_ways_for_each_slot`).

New:

- **Against the old check** (1 test, 30,000 random functions): up to 40 blocks and 150 slots, with slot numbers and block numbers that name nothing and sometimes more parameters than slots. The two must report the same loads in the same order. The test fails unless at least 3,000 of them have nothing to report, 15,000 have something, and 100,000 loads are reported in all.
- **Dominators against their definition** (1 test, 30,000 random graphs of up to 24 blocks, and 5 written by hand): `d` dominates `b` when `b` cannot be reached once `d` is taken out. The test fails unless at least 15,000 graphs have a jump back, 50,000 blocks in all cannot be reached, and some dominator tree is 8 levels deep.
- **Sizes**: 20,000 slots in 60,001 blocks shaped like a source program (every store dominates); 2,000 slots stored on both arms; 2,000 slots stored on one arm, each reported; 100,000 slots in one block; 200,000 blocks in a row with two slots.
- **Groups**: 1, 63, 64, 65, 128, 129 and 200 slots that need following, with the storing arm taken first and second.
- **Nothing kept between groups**: two groups of 64 slots made so that the stores of the first, or what the first reached, would give wrong answers for the second.
- **Jumps back**: a slot that reaches 198 blocks only through a chain of jumps back.
- **Work, counted** (`blocks_gone_through`, compiled for tests): without loops each block is gone through exactly once for each group of slots; on the reviewer's staircase (256 slots that reach a loop of 2,000 blocks one at a time) at most four times, where the first version took 520,840 visits for 2,194 blocks; and on each of the 30,000 random functions and the staircase, no more for each 64 slots than the old check's rounds times its blocks. The old check counts its own rounds for this.
- **No recursion**: the dominators of a row of 300,000 blocks, and the whole check on another such row, each on a thread with 256 KiB of stack.

### Measurements
Programs outside the tree build one function and time `ir::verify`. Peak memory is the maximum resident set of the whole process, so it includes the program being verified. All numbers below are from one run on 2026-12-09 after the fix, with another build running on the machine; the old column is `main` before this task.

Optimised build:

| Shape | Old time | New time | Old peak | New peak |
| --- | --- | --- | --- | --- |
| 10,000 slots, 40,002 blocks, every store dominates | 41 ms | 7 ms | 54 MiB | 10 MiB |
| 100,000 slots, 220,002 blocks, every store dominates | 1.61 s | 29 ms | 2.60 GiB | 49 MiB |
| 20,000 slots, 60,001 blocks, stored on both arms | 82 ms | 60 ms | 156 MiB | 18 MiB |
| 100,000 slots, 300,001 blocks, stored on both arms | 1.57 s | 1.51 s | 3.55 GiB | 78 MiB |
| no slots, 200,001 blocks | 23 ms | 33 ms | 39 MiB | 51 MiB |

Unoptimised build, same order of rows: 108 ms to 38 ms; 4.91 s to 222 ms; 161 ms to 1.39 s; 2.69 s to 33.4 s; 164 ms to 242 ms. Peaks are the same as above to within 1 MiB.

Read with care:

- The first two rows are the shape of lowered source. They are what a user of the compiler can cause.
- Rows three and four are the shape that needs the second step for every slot. No source program lowers to it. Optimised, the new check takes the same time as the old there. Unoptimised it is slower by a factor that rose with size in every measurement: 4, 9 and 12 times at 5,000, 20,000 and 100,000 slots here, timed through all of `ir::verify` (the reviewer, timing the check alone, gets 7 times at 5,000), and 12, 16 and 18 times in the reviewer's measurement of a wide shape without loops (3.14 s against 0.20 s at 6,400 slots and 200,001 blocks). The work counted is the same as the old check's there (80,000,200 blocks gone through on both sides, in the reviewer's count), so the difference is the cost of each step: a call for each block and each target, where the old check ran one tight loop over words and had a fixed cost for each block that weighs less as the slots grow. The reviewer's judgement is that the ratio approaches a constant for each operation; no measurement shows where it stops.
- The last row has nothing to check. The 12 MiB and 10 ms are the graph and the dominators, which are now always built.

The shapes from the review, timed with the reviewer's own program (the check alone, optimised unless marked):

| Shape | Old | New before the fix | New |
| --- | --- | --- | --- |
| Staircase, 1,280 slots, loop of 50,000 | 11.0 ms | 709 ms | 14.5 ms |
| Staircase, 2,560 slots, loop of 100,000 | 29.1 ms | 2,950 ms | 34.5 ms |
| Staircase, 5,120 slots, loop of 200,000 | 95.5 ms | 13,516 ms | 143 ms |
| Staircase, 640 and 25,000, unoptimised | 24.2 ms | 5,237 ms | 56.5 ms |
| Staircase, 1,280 and 50,000, unoptimised | 56.4 ms | 20,034 ms | 180 ms |
| Without loops, wide, 1,280 slots, 100,001 blocks | 14.2 ms | about 7 times the old | 22.3 ms |
| Without loops, wide, 2,560 slots, 200,001 blocks | 53.6 ms | about 8 times the old | 67.1 ms |
| Without loops, wide, 1,280 slots, unoptimised | 47.4 ms | 49 times the old | 328 ms |
| Malformed, 300,000 blocks, 150,001 slots | 2.44 s | 5.6 s | 3.85 s |
| Malformed, 600,000 blocks, 300,001 slots | over the 6 GiB cap | 23.6 s | 14.9 s |

The "before the fix" column is the reviewer's measurement, the other two are mine. Peak memory of the new check in these runs is what the reviewer measured before the fix, to the hundredth of a MiB (5.83, 11.65 and 23.27 MiB for the three staircases): the fix changed the order of work and not what is kept.

#### A source program, from text to verified IR
This was measured before VTX-018 merged, outside the tree on a local merge of the two branches, and before the fix to the second step; it was not measured again, because a lowered program never reaches the second step. The program is `let a = true` followed by `n` lines of `let bN = a && (a || a)`, the shape that the cross-check of VTX-018 found slow in the verifier. Optimised build, with the address space of the process limited to 8 GiB:

| `n` | Slots | Blocks | Old verify | New verify | Old peak | New peak |
| --- | --- | --- | --- | --- | --- | --- |
| 5,000 | 15,001 | 20,001 | 17 ms | 2 ms | 58 MiB | 25 MiB |
| 20,000 | 60,001 | 80,001 | 289 ms | 13 ms | 656 MiB | 92 MiB |
| 80,000 | 240,001 | 320,001 | does not fit in 8 GiB | 62 ms | over 8 GiB | 352 MiB |

Lexing, parsing, checking and lowering together took 195 ms for the last row. Its source text is about 2 MB.

### Mutation check
Deliberate single changes to the three implementation files, each run against the tests of `ir::` in a scratch copy with limits on memory and time. Two lists, both run at `01e43ab` with `orchestration/mutate.py` from the harness branch:

- The 71 changes of the first run. 10 of them were to the queue that the fix removed and no longer apply. Of the other 61, 55 are caught and 6 survive.
- 21 new changes to the passes that replaced the queue. 17 are caught and 4 survive.

So 82 changes that apply, 72 caught. The 10 that are not give the same answers:

| Change | Why the answers are the same |
| --- | --- |
| A store in a dominating block does not settle a load | The second step then decides that load, correctly. Time only |
| The children of a block in the dominator tree are gone into in reverse | The counters do not depend on the order of siblings |
| Loads are not put together by slot | A slot then has several bits, each right |
| A group of 63 slots | More groups |
| All 64 bits start empty whatever the size of the group | The bits beyond the group belong to no load |
| The way up in the forest is not shortened | The lowest block above is still found, by a longer way. Time only |
| A target with the same turn as the block counts as later | Only a block that jumps to itself has such a target, and it gains nothing from itself |
| Every target that grows is left for the next pass | The same answers in more passes: a target inside the range of the pass is still gone through in it, one beyond it waits for the next. Time only, and no test measures passes; the reviewer built this one and measured it linear |
| A block gone through stays marked | It is gone through again in later passes and groups, which adds nothing. Time only, within the bound the tests hold |
| Every block in a pass is gone through, grown or not | The same, which is what the old check did in each round. Time only, within the bound |

The last three change time and no test sees them, because the tests count blocks gone through and bound that count by the old check's. A tighter count would catch them; I did not add one.

History of what the mutation runs found: in the first run, the stores and what was reached kept from one group to the next survived, both real defects no test saw; `nothing_is_kept_from_one_group_of_slots_to_the_next` catches both. "The order of the blocks is not reversed" survived the first run, because any order gives the same answers; it is caught now.

## Skipped tests and why
Nothing is skipped.

## Correctness/security review notes
- **Invalid IDs.** A store or a load of a slot the function does not have is ignored, as before. A target that is no block is no way on, as before. A parameter count above the number of slots is the same as every slot being a parameter. The random test against the old check produces all three.
- **Determinism.** No hash map is iterated. Reports are sorted by block and position at the end, which is the order of the function.
- **No recursion.** The depth-first walk, the walk of the dominator tree and the path compression each keep their own list.
- **Arithmetic.** `u64::MAX >> (64 - slots)` has `slots` from 1 to 64 because a group is a non-empty chunk of at most 64. `1 << bit` has `bit` below 64 for the same reason. The mutation "a group of 65" overflows and is caught.

## Known limitations and outstanding questions
1. **Time of the second step on hand-written IR** is the slots that need it, divided by 64, times the blocks, times the passes: the same worst case as the old check. Without loops that is the square of the size when there are as many such slots as blocks (row four of the first table, 1.5 s; the malformed rows of the second). With loops the passes can grow with the blocks too, which makes it the cube: on the reviewer's chain of n blocks that each jump back one block, with n/31 slots, 20,000, 40,000 and 80,000 blocks took 0.96 s, 7.9 s and 56 s, where the old check took 12.9 s, 60.7 s and 289 s. (The reviewer first stopped that last run early and reported it as over 300 s; run to its end for the confirmation of this text, it took 289 s.) Nothing the compiler accepts as input produces that IR, and a verifier that is given IR from elsewhere would be a new interface with its own review.
2. **The unoptimised build is 4 to 18 times slower than the old check where every slot needs the second step**, more at larger sizes in every measurement (33.4 s for row four). Tests do not run that size. Giving the graph a slice of targets for each block would make a step cheaper; not done.
3. **The dominators are computed even when no slot needs them**, about 10 ms for 200,000 blocks.
4. **Three time-only mutations of the passes survive** (table above).
5. **The count the tests bound is blocks gone through, not blocks looked at.** A pass also looks at the flag of every block in its range. That is one byte for a block where the old check read every word of it, so the bound on time still holds, but no test sees this part: on the reviewer's chain, 6.6 million blocks are gone through and, by the reviewer's estimate and not a count, about 4 thousand million flags looked at.

## Review findings and resolution
### Cross-check before this pull request (same vendor)
A second Claude instance with no part in writing the code reviewed commit `0e2f47b`, which is this branch before its last test.

What it ran: a generator of its own, with 1 to 1,000 slots (among them 63, 64, 65, 127, 128, 129, 192, 193, 256) and 1 to 300 blocks, in five shapes: chains of jumps back, random, without loops, irreducible, deep loop nests; with targets and slots out of range, more parameters than slots, self-loops, branches to one block twice, and stores and loads of one slot mixed in a block. 620,000 functions against the old check: no difference in content or order and no panic. 620,000 graphs of up to 300 blocks against a dominator computation of its own: all agree. A row of 1,000,000 blocks with 64 slots: 100 to 185 ms, 367 MB resident with the IR, no growth of the stack. 56 single changes to the code.

| Severity | Finding | Disposition |
| --- | --- | --- |
| MEDIUM | Not clearing the stores, or what was reached, between groups of slots passes every test in the tree (its own generator catches both) | Confirmed, and found by my own mutation run at the same time. Fixed in `838991e` by the test `nothing_is_kept_from_one_group_of_slots_to_the_next`; both changes are now caught |
| LOW | With as many slots that need the second step as blocks, time is slots times blocks over 64: 56 ms at 20,000 and 222 ms at 40,000 | Confirmed as a limitation. My answer then, "the same order as the old check", was wrong for the version it was given about: see the review below |

It reported no wrong answer, no allocation that is not linear, no recursion, and nothing in the documentation that the code contradicts. The other changes of its own that survived give the same answers. It did not find the time defect below: 620,000 random functions compare answers, and the answers were right.

### Reviewer agent: same-vendor agent review of `2da9ae4`
A Claude reviewer agent (Opus) with a fresh context that wrote none of this reviewed `2da9ae4` in its own copy. It is a same-vendor agent review, not an independent one. Verdict: **changes requested**.

What it ran: the five checks (265 + 3 tests at that revision); `dominators.rs` read line by line against the algorithm; 13 cases by hand; every function of 3 blocks (27,783) and of 4 blocks (234,256) with every pattern of loads and stores of one slot, against the old check, with no difference; three shapes of 300,000 blocks on a 256 KiB stack; the eight mutations this handoff called equivalent, which it agrees are; peak memory on four shapes at doubling sizes, linear in each; and the time of the check on shapes of its own.

| Severity | Finding | Disposition |
| --- | --- | --- |
| Blocking | Time beyond a constant of the old check. On a "staircase", where the slots of a group reach a loop one at a time, the queue took the earliest waiting block first and walked the loop's body once for each slot: 63 to 143 times slower than the old check optimised, growing with size, and 202 to 368 times unoptimised | Confirmed, and reproduced as a test that counts blocks gone through (520,840 for 2,194 blocks) before any fix. Fixed in `01e43ab`: the queue is gone; the blocks are gone through in passes in the order of the graph, as the old check did, and only those that grew. The same shapes now take 1.2 to 1.5 times the old check's time optimised and 2.3 to 3.2 times unoptimised. Two tests hold the count of blocks gone through to the old check's on the staircase and on 30,000 random functions |
| Blocking | The handoff said the time was slots times blocks over 64, "the same order as the check it replaces", and called the slowdown "a constant". The real bound of that version was 64 passes for a group with a logarithm on each | Confirmed. The handoff was wrong and the module documentation was right. Both now describe the fixed version, and the claim is the one the tests check |
| Note | The memory table gave the dominator tree as 2 words for each block; four arrays are live while it is built | Confirmed. Table corrected |

While replacing the queue I made and caught one mistake of my own: a block with two targets behind it had only the earlier one covered by the next pass. The comparison with the old check on random functions failed at once. `01e43ab` keeps both ends of what the next pass must cover, and three mutations of exactly that are caught.

### Reviewer agent: same-vendor agent review of `a2fe056`
The same reviewer reviewed `2da9ae4..a2fe056`. Verdict: **approved, with suggestions that do not block**. It found its three findings fixed, the new second step exact (its 13 hand cases, and all 27,783 functions of 3 blocks and 234,256 of 4 blocks, agree with the old check and each satisfies the bound on work), no block left marked when the passes end, the merge of `main` to change nothing under `initialization/` or `ir/tests/`, and memory unchanged by the fix and linear. It ran the five checks (322 + 3 tests). Its timings, optimised, are 1 to 2 times the old check's and do not grow with size; unoptimised, 2.7 and 3.6 times on the staircase. It agrees with the reasons for the four new surviving mutations. It did not rerun the mutation lists and did not re-measure the source-program table.

| Severity | Finding | Disposition |
| --- | --- | --- |
| Should fix | The worst case is the cube of the size, not the square as the module documentation and this handoff said: a chain of blocks that each jump back one block needs as many passes as blocks. Both checks are cubic there, so it is no regression | Confirmed. The documentation of the module, the time section, decision 3 and limitation 1 are corrected |
| Note | "Nine to twelve times" and "not growth" for the unoptimised build: it measured 12, 16 and 18 times, rising | Confirmed. The numbers and the wording are corrected; limitation 2 |
| Note | A function added to `tests/dense.rs` had been put between another function and its documentation | Confirmed. Moved |
| Note | The count of blocks gone through leaves out the flags a pass looks at | Confirmed and recorded as limitation 5. No count was added |

The commit that makes these corrections, `284bacf`, changes two comments in the code and no behaviour.

### Reviewer agent: confirmation of `6401f4f`
The same reviewer confirmed `a2fe056..6401f4f`: approved, with one correction that does not block. `284bacf` changes comments only (the two files are identical with comment lines removed), each of the four points is dealt with as claimed, the scope is the two code files, this file and the board object, the five checks pass (322 + 3 tests), and CI passed both jobs on `6401f4f`. Its correction was to its own number: the old check on the 80,000-block chain takes 289 s, not more than 300 s. That, and two attributions it asked for (its estimate of the flags looked at; the check alone being 7 times slower at 5,000 slots, unoptimised), are in the commit after `6401f4f`, which changes this file only.

### Merge
The same reviewer confirmed that `139b693` changes only this file and that its approval of `6401f4f` extends to it. CI passed both jobs on `139b693`. Merged by the coordinator session at that head, squashed, as `82245de` (pull request #30).

## Next ready tasks and blockers
- VTX-010 (command-line integration) depends on VTX-009, VTX-018 and this task, and all three have merged. VTX-010's dependency on this task is met. Issue #27 asked for independent review; this was a same-vendor agent review under the owner's rule of 2026-12-09, and the coordinator closed the issue on 2026-12-09 after the owner left merge decisions to it, with a comment that says which review this was; the owner can reopen it.

## Owner approval if applicable
The code needed none. Issue #27 asked for independent review, which the project no longer has; treating a same-vendor agent review as meeting that gate is the coordinator's reading of the owner's rule of 2026-12-09 and of the owner's instruction of the same day that the coordinator handles merging. The owner has not ruled on the issue in particular and can reopen it.
