# Engineering handoff — VTX-019, initialisation check in bounded memory

Task ID: VTX-019 (issue #27)
Primary: Claude (Claude Code)
Reviewer: ChatGPT
Branch: `feat/VTX-019-bounded-init`
Base SHA: see `orchestration/tasks/board.json`, field `base_sha` of VTX-019
Head SHA: see `orchestration/tasks/board.json`, field `head_sha` of VTX-019 (the commit that holds the code; this file is committed after it)
Status: `independent_review`

## Board
This branch does not change `orchestration/tasks/board.json` yet. VTX-019 is added to the board by pull request #28, which is still open. When #28 has merged I will merge `main` into this branch and add the board entry in a commit that touches nothing else.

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
| Dominator tree | 2 for each block |
| Counters of the first step | 2 for each slot |
| Loads no store dominates | 3 for each such load, 2 more for each such slot |
| Blocks that store to each slot | 1 for each store, 1 for each slot |
| Following a group of slots | 2 for each block, 1 byte for each block, a queue of at most 1 for each block |

Nothing is sized by a product of two of these.

### Time
- Dominators: the number of jumps times a logarithm of the number of blocks.
- First step: one pass over the instructions.
- Second step: for each sixty-four slots that have a load no store dominates, one pass over the blocks where there are no loops. With loops a block is gone through again only when it gains a slot, so at most sixty-four times for a group.

IR lowered from a source program has no slot for the second step. A variable is stored by its declaration, which every use comes after; the slot of `&&` or `||` is stored in the block that branches; a carried operand is stored at the end of the block it was evaluated in. All three dominate their loads.
IR written by hand can have many such slots, and then the time is the number of slots times the number of blocks, divided by sixty-four. That is the same order as the check it replaces, without its memory.

## Decisions (accepted vs proposed)
Accepted before this task: the rule itself, and the shape "fast path for a dominating store, exact fallback in bounded memory".

Proposed here, for the reviewer to rule on:

1. **The old check stays in the tree as test code** (`compiler/ir/tests/dense.rs`). It is the only other complete implementation of the rule that takes invalid IDs, and it is the one already reviewed. It is compiled only for tests.
2. **Sixty-four slots at a time in the second step.** One slot at a time is simpler and was the first version here. It was measured at 145 s for 20,000 hand-written diamonds in an unoptimised build, against 2 s now. The memory is the same order either way: one word for each block.
3. **The second step is quadratic in time on IR written by hand.** See "Known limitations". The issue asks for bounded allocation; I did not find an exact method that also bounds this time without the machinery of SSA construction, and no compiler input reaches it.

## Exact test commands and observed results
Host: Linux 7.0.0-43, x86-64, Rust 1.100.1.

| Command | Result |
| --- | --- |
| `cargo fmt --all --check` | clean |
| `cargo clippy --workspace --all-targets --locked -- -D warnings` | clean |
| `cargo test --workspace --locked` | 265 compiler tests and 3 command-line tests pass (248 before this task) |
| `RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps --locked` | clean |
| `python3 -I orchestration/check_board.py` | 18 tasks valid; see "Board" below |

### Tests
All 68 tests of VTX-008 pass unchanged, among them its own differential test: 20,000 random functions against a walk for each slot (`the_verifier_agrees_with_a_walk_of_the_ways_for_each_slot`).

New:

- **Against the old check** (1 test, 30,000 random functions): up to 40 blocks and 150 slots, with slot numbers and block numbers that name nothing and sometimes more parameters than slots. The two must report the same loads in the same order. The test fails unless at least 3,000 of them have nothing to report, 15,000 have something, and 100,000 loads are reported in all.
- **Dominators against their definition** (1 test, 30,000 random graphs of up to 24 blocks, and 5 written by hand): `d` dominates `b` when `b` cannot be reached once `d` is taken out. The test fails unless at least 15,000 graphs have a jump back, 50,000 blocks in all cannot be reached, and some dominator tree is 8 levels deep.
- **Sizes**: 20,000 slots in 60,001 blocks shaped like a source program (every store dominates); 2,000 slots stored on both arms; 2,000 slots stored on one arm, each reported; 100,000 slots in one block; 200,000 blocks in a row with two slots.
- **Groups**: 1, 63, 64, 65, 128, 129 and 200 slots that need following, with the storing arm taken first and second.
- **Nothing kept between groups**: two groups of 64 slots made so that the stores of the first, or what the first reached, would give wrong answers for the second.
- **Jumps back**: a slot that reaches 198 blocks only through a chain of jumps back.
- **No recursion**: the dominators of a row of 300,000 blocks, and the whole check on another such row, each on a thread with 256 KiB of stack.

### Measurements
`scratchpad` programs outside the tree build one function and time `ir::verify`. Peak memory is the maximum resident set of the whole process, so it includes the program being verified.

Optimised build:

| Shape | Old time | New time | Old peak | New peak |
| --- | --- | --- | --- | --- |
| 10,000 slots, 40,002 blocks, every store dominates | 107 ms | 7 ms | 55 MiB | 10 MiB |
| 100,000 slots, 220,002 blocks, every store dominates | 5.07 s | 38 ms | 2.60 GiB | 50 MiB |
| 20,000 slots, 60,001 blocks, stored on both arms | 178 ms | 455 ms | 157 MiB | 18 MiB |
| 100,000 slots, 300,001 blocks, stored on both arms | 4.80 s | 4.55 s | 3.55 GiB | 78 MiB |
| no slots, 200,001 blocks | 26 ms | 41 ms | 39 MiB | 51 MiB |

Unoptimised build, same order of rows: 174 ms to 90 ms; 9.05 s to 435 ms; 182 ms to 2.09 s; 3.21 s to 76.7 s; 324 ms to 481 ms. Peaks are the same as above to within 1 MiB.

Read with care:

- The first two rows are the shape of lowered source. They are what a user of the compiler can cause.
- Rows three and four are the shape that needs the second step for every slot. No source program lowers to it. The new check is slower there by a constant, and much slower unoptimised, because it keeps the waiting blocks in order with a heap.
- The last row has nothing to check. The 12 MiB and 15 ms are the graph and the dominators, which are now always built.

#### A source program, from text to verified IR
This needs lowering, which is VTX-018 and not on `main` yet, so it was measured outside the tree on a local merge of the two branches. The program is `let a = true` followed by `n` lines of `let bN = a && (a || a)`, the shape that the cross-check of VTX-018 found slow in the verifier. Optimised build, with the address space of the process limited to 8 GiB:

| `n` | Slots | Blocks | Old verify | New verify | Old peak | New peak |
| --- | --- | --- | --- | --- | --- | --- |
| 5,000 | 15,001 | 20,001 | 17 ms | 2 ms | 58 MiB | 25 MiB |
| 20,000 | 60,001 | 80,001 | 289 ms | 13 ms | 656 MiB | 92 MiB |
| 80,000 | 240,001 | 320,001 | does not fit in 8 GiB | 62 ms | over 8 GiB | 352 MiB |

Lexing, parsing, checking and lowering together took 195 ms for the last row. Its source text is about 2 MB.

### Mutation check
71 single changes to the three implementation files, each run against the tests of `ir::`, with the address space limited so that a change that loops and allocates is stopped.

63 are caught. The 8 that are not give the same answers and change only time or memory:

| Change | Why the answers are the same |
| --- | --- |
| A store in a dominating block does not settle a load | The second step then decides that load, correctly |
| The children of a block in the dominator tree are gone into in reverse | The counters do not depend on the order of siblings |
| Loads are not put together by slot | A slot then has several bits, each right |
| A group of 63 slots | More groups |
| All 64 bits start empty whatever the size of the group | The bits beyond the group belong to no load |
| A waiting block may be put in the queue twice | It is gone through twice |
| The order of the blocks is not reversed | Any order ends at the same answer |
| The way up in the forest is not shortened | The lowest block above is still found, by a longer way |

Two more survived the first run: the stores, and what was reached, kept from one group of slots to the next. Both are real defects that no test saw, because no test had a second group that the first could disturb. `nothing_is_kept_from_one_group_of_slots_to_the_next` now catches both.

## Skipped tests and why
Nothing is skipped.

## Correctness/security review notes
- **Invalid IDs.** A store or a load of a slot the function does not have is ignored, as before. A target that is no block is no way on, as before. A parameter count above the number of slots is the same as every slot being a parameter. The random test against the old check produces all three.
- **Determinism.** No hash map is iterated. Reports are sorted by block and position at the end, which is the order of the function.
- **No recursion.** The depth-first walk, the walk of the dominator tree and the path compression each keep their own list.
- **Arithmetic.** `u64::MAX >> (64 - slots)` has `slots` from 1 to 64 because a group is a non-empty chunk of at most 64. `1 << bit` has `bit` below 64 for the same reason. The mutation "a group of 65" overflows and is caught.

## Known limitations and outstanding questions
1. **Time of the second step on hand-written IR** is the number of slots that need it times the number of blocks, divided by 64. Row four of the table is 4.5 s. Nothing the compiler accepts as input produces that IR, and a verifier that is given IR from elsewhere would be a new interface with its own review.
2. **The unoptimised build is slow on that same shape** (76.7 s for row four). Tests do not run that size.
3. **The dominators are computed even when no slot needs them**, about 15 ms for 200,000 blocks.

## Review findings and resolution
### Cross-check before this pull request (same vendor, not the independent review)
A second Claude instance with no part in writing the code reviewed commit `0e2f47b`, which is this branch before its last test. It is not the independent review this task needs.

What it ran: a generator of its own, with 1 to 1,000 slots (among them 63, 64, 65, 127, 128, 129, 192, 193, 256) and 1 to 300 blocks, in five shapes: chains of jumps back, random, without loops, irreducible, deep loop nests; with targets and slots out of range, more parameters than slots, self-loops, branches to one block twice, and stores and loads of one slot mixed in a block. 620,000 functions against the old check: no difference in content or order and no panic. 620,000 graphs of up to 300 blocks against a dominator computation of its own: all agree. A row of 1,000,000 blocks with 64 slots: 100 to 185 ms, 367 MB resident with the IR, no growth of the stack. 56 single changes to the code.

| Severity | Finding | Disposition |
| --- | --- | --- |
| MEDIUM | Not clearing the stores, or what was reached, between groups of slots passes every test in the tree (its own generator catches both) | Confirmed, and found by my own mutation run at the same time. Fixed in `838991e` by the test `nothing_is_kept_from_one_group_of_slots_to_the_next`; both changes are now caught |
| LOW | With as many slots that need the second step as blocks, time is slots times blocks over 64: 56 ms at 20,000 and 222 ms at 40,000 | Confirmed. It is limitation 1 below, stated in the module documentation, and the same order as the old check |

It reported no wrong answer, no allocation that is not linear, no recursion, and nothing in the documentation that the code contradicts. The other changes of its own that survived give the same answers.

### Independent review
Pending: ChatGPT.

## Next ready tasks and blockers
- VTX-010 (command-line integration, Claude) depends on this task, on VTX-009 and on VTX-018.

## Owner approval if applicable
Not required: no decision reserved to the owner is touched.
