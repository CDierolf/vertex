//! The check of initialisation at sizes and in shapes that the small
//! tests do not reach, and against the check it replaced.
//!
//! These call the check itself and not the verifier, so that a function
//! may name slots and blocks that do not exist without the verifier's
//! other rules getting in the way.

use super::dense::{blocks_gone_through_densely, loads_of_empty_slots_densely};
use super::*;
use crate::ir::initialization::{blocks_gone_through, loads_of_empty_slots};

/// A function of random stores, loads and jumps, larger than
/// `random_function` makes them, and with numbers of slots and blocks that
/// name nothing. The values are not defined: the check does not look.
fn random_graph(random: &mut Random) -> Function {
    let most = if random.chance(3) { 150 } else { 6 };
    let slots = 1 + random.below(most);
    let blocks = 1 + random.below(40);
    // One number beyond the slots and one beyond the blocks.
    let slot = |random: &mut Random| random.below(slots + 1);
    let target = |random: &mut Random| BlockId(random.below(blocks + 1));
    let made = (0..blocks).map(|_| {
        let mut instructions = Vec::new();
        for _ in 0..random.below(6) {
            let slot = slot(random);
            instructions.push(if random.chance(3) {
                store(slot, 0)
            } else {
                load(0, slot)
            });
        }
        let terminator = match random.below(5) {
            0 => ret(0),
            1 | 2 => Terminator::Jump(target(random)),
            _ => Terminator::Branch {
                condition: ValueId(0),
                if_true: target(random),
                if_false: target(random),
            },
        };
        block(instructions, terminator)
    });
    let made = made.collect();
    Function {
        name: "random".to_string(),
        // Sometimes more parameters than slots.
        parameter_count: if random.chance(2) {
            random.below(slots + 2)
        } else {
            0
        },
        return_type: I64,
        slots: vec![I64; slots],
        blocks: made,
    }
}

#[test]
fn the_check_agrees_with_the_one_it_replaced_on_random_functions() {
    let mut random = Random(0x0B0D_ED5E_ED12_3457);
    let (mut clean, mut faulty, mut reports) = (0, 0, 0);
    for _ in 0..30_000 {
        let function = random_graph(&mut random);
        let expected = loads_of_empty_slots_densely(&function);

        let found = loads_of_empty_slots(&function);

        assert_eq!(found, expected, "{function:?}");
        assert_no_more_work_than_before(&function);
        clean += usize::from(expected.is_empty());
        faulty += usize::from(!expected.is_empty());
        reports += expected.len();
    }
    assert!(
        clean >= 3_000,
        "only {clean} functions had nothing to report"
    );
    assert!(
        faulty >= 15_000,
        "only {faulty} functions had a load to report"
    );
    assert!(reports >= 100_000, "only {reports} loads were reported");
}

/// The check goes through blocks 64 slots at a time and the one it
/// replaced with all the slots at once, so it may go through a block as
/// often as that one did for each 64 slots the function has, and no
/// oftener. That keeps its time within a fixed multiple of the other's.
fn assert_no_more_work_than_before(function: &Function) {
    let groups = function.slots.len().div_ceil(64);
    let (now, before) = (
        blocks_gone_through(function),
        blocks_gone_through_densely(function),
    );
    assert!(
        now <= groups * before,
        "{now} blocks gone through, {before} before, {groups} groups of slots\n{function:?}"
    );
}

/// Where the functions of [`diamonds`] store to their slots.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Stores {
    /// In the block that branches, as a declaration does.
    BeforeTheBranch,
    /// In both blocks the branch leads to.
    OnBothWays,
    /// In one of the two only.
    OnOneWay,
}

/// A function with `count` slots and, for each, a block that branches to
/// two blocks that meet again in the next: `3 * count + 1` blocks. The last
/// block loads every slot, the first slot last.
fn diamonds(count: usize, stores: Stores) -> Function {
    let mut blocks = Vec::new();
    for slot in 0..count {
        let (first, next) = (3 * slot, 3 * slot + 3);
        let stored = |wanted: bool| {
            if wanted {
                vec![integer(0, 1), store(slot, 0)]
            } else {
                Vec::new()
            }
        };
        let mut head = stored(stores == Stores::BeforeTheBranch);
        head.push(boolean(1, true));
        blocks.push(block(head, branch(1, first + 1, first + 2)));
        blocks.push(block(stored(stores != Stores::BeforeTheBranch), jump(next)));
        blocks.push(block(stored(stores == Stores::OnBothWays), jump(next)));
    }
    let loads = (0..count).rev().map(|slot| load(0, slot)).collect();
    blocks.push(block(loads, ret(0)));
    Function {
        name: "diamonds".to_string(),
        parameter_count: 0,
        return_type: I64,
        slots: vec![I64; count],
        blocks,
    }
}

#[test]
fn a_function_shaped_like_a_source_program_with_20_000_variables_is_checked() {
    // Every store dominates its load, as the store of a declaration does.
    let function = diamonds(20_000, Stores::BeforeTheBranch);
    assert_eq!(function.blocks.len(), 60_001);

    assert_eq!(loads_of_empty_slots(&function), []);
}

#[test]
fn stores_on_both_ways_are_enough_for_each_of_2_000_slots() {
    // No store dominates its load here, so each slot takes a walk.
    let function = diamonds(2_000, Stores::OnBothWays);

    assert_eq!(loads_of_empty_slots(&function), []);
}

#[test]
fn a_store_on_one_way_only_is_reported_for_each_of_2_000_slots() {
    let count = 2_000;
    let function = diamonds(count, Stores::OnOneWay);

    let found = loads_of_empty_slots(&function);

    // The last block loads the slots from the last to the first.
    let last = BlockId(3 * count);
    let expected: Vec<_> = (0..count)
        .map(|index| (last, index, SlotId(count - 1 - index)))
        .collect();
    assert_eq!(found, expected);
}

#[test]
fn many_slots_and_few_blocks_and_few_slots_and_many_blocks() {
    // 100,000 slots in one block: the first half stored and then loaded,
    // the second half loaded and then stored.
    let slots = 100_000;
    let mut instructions = Vec::new();
    for slot in 0..slots / 2 {
        instructions.extend([store(slot, 0), load(0, slot)]);
    }
    for slot in slots / 2..slots {
        instructions.extend([load(0, slot), store(slot, 0)]);
    }
    let wide = Function {
        name: "wide".to_string(),
        parameter_count: 0,
        return_type: I64,
        slots: vec![I64; slots],
        blocks: vec![block(instructions, ret(0))],
    };
    // Two instructions for each slot of the first half come before.
    let position = |slot: usize| slots + 2 * (slot - slots / 2);
    let expected: Vec<_> = (slots / 2..slots)
        .map(|slot| (BlockId(0), position(slot), SlotId(slot)))
        .collect();
    assert_eq!(loads_of_empty_slots(&wide), expected);

    // 200,000 blocks in a row and two slots: one stored in the first
    // block, one never. Both are loaded in the last.
    let blocks = 200_000;
    let mut row = vec![block(vec![store(0, 0)], jump(1))];
    row.extend((2..blocks).map(|next| block(Vec::new(), jump(next))));
    row.push(block(vec![load(0, 0), load(0, 1)], ret(0)));
    let long = Function {
        name: "long".to_string(),
        parameter_count: 0,
        return_type: I64,
        slots: vec![I64; 2],
        blocks: row,
    };
    assert_eq!(
        loads_of_empty_slots(&long),
        [(BlockId(blocks - 1), 1, SlotId(1))]
    );
}

#[test]
fn a_store_in_a_dominating_block_counts_however_the_ways_between_wind() {
    // b0 stores s0 and enters a loop of b1 and b2 that b3 leaves; s1 is
    // stored inside the loop only, after its load.
    let function = Function {
        name: "loop".to_string(),
        parameter_count: 0,
        return_type: I64,
        slots: vec![I64; 2],
        blocks: vec![
            block(vec![store(0, 0)], jump(1)),
            block(vec![load(0, 0), load(0, 1)], branch(0, 2, 3)),
            block(vec![store(1, 0), load(0, 1)], jump(1)),
            block(vec![load(0, 0), load(0, 1)], ret(0)),
        ],
    };

    assert_eq!(
        loads_of_empty_slots(&function),
        [(BlockId(1), 1, SlotId(1)), (BlockId(3), 1, SlotId(1))]
    );
}

/// `count` slots, each loaded in the last of a row of blocks, with a store
/// to it on one of two ways round each block of the row: the way the
/// branch names second when `second` is set. Nothing is stored on the
/// other way, so every load is wrong, whichever way is followed first.
fn one_way_stores(count: usize, second: bool) -> Function {
    let mut blocks = Vec::new();
    for slot in 0..count {
        let (storing, next) = (2 * slot + 1, 2 * slot + 2);
        let (if_true, if_false) = if second {
            (next, storing)
        } else {
            (storing, next)
        };
        blocks.push(block(Vec::new(), branch(0, if_true, if_false)));
        blocks.push(block(vec![store(slot, 0)], jump(next)));
    }
    let loads = (0..count).map(|slot| load(0, slot)).collect();
    blocks.push(block(loads, ret(0)));
    Function {
        name: "ways".to_string(),
        parameter_count: 0,
        return_type: I64,
        slots: vec![I64; count],
        blocks,
    }
}

#[test]
fn a_group_of_slots_is_followed_the_same_whichever_way_is_taken_first() {
    // 63, 64 and 65 slots: one short of a group, a full group, and one over.
    for count in [1, 63, 64, 65, 128, 129, 200] {
        for second in [false, true] {
            let function = one_way_stores(count, second);
            let last = BlockId(2 * count);
            let expected: Vec<_> = (0..count).map(|slot| (last, slot, SlotId(slot))).collect();

            assert_eq!(
                loads_of_empty_slots(&function),
                expected,
                "{count} {second}"
            );
        }
    }
}

#[test]
fn a_slot_that_reaches_a_block_only_by_many_jumps_back_is_still_found() {
    // b0 stores nothing and branches to b1 and the last block. b1 stores s0
    // and the blocks after it follow one another, so s0 is stored on the
    // way down. The last block jumps back to the one before it, that one to
    // the one before, and so on: s0 is empty all the way back up to b2.
    let count = 200;
    let mut blocks = vec![block(Vec::new(), branch(0, 1, count - 1))];
    blocks.push(block(vec![store(0, 0)], jump(2)));
    for index in 2..count {
        let back = if index == 2 { 2 } else { index - 1 };
        let forward = if index == count - 1 { back } else { index + 1 };
        blocks.push(block(vec![load(0, 0)], branch(0, forward, back)));
    }
    let function = Function {
        name: "back".to_string(),
        parameter_count: 0,
        return_type: I64,
        slots: vec![I64; 1],
        blocks,
    };

    let expected: Vec<_> = (2..count)
        .map(|index| (BlockId(index), 0, SlotId(0)))
        .collect();
    assert_eq!(loads_of_empty_slots(&function), expected);
    assert_eq!(loads_of_empty_slots_densely(&function), expected);
}

#[test]
fn a_row_of_300_000_blocks_is_checked_on_a_small_stack() {
    // s0 is stored in the first block and s1 never; both are loaded in
    // the last. Each block dominates the next, so the dominator tree is
    // as deep as the row is long, and following s1 passes every block.
    let count = 300_000;
    let mut blocks = vec![block(vec![store(0, 0)], jump(1))];
    blocks.extend((2..count).map(|next| block(Vec::new(), jump(next))));
    blocks.push(block(vec![load(0, 0), load(0, 1)], ret(0)));
    let function = Function {
        name: "row".to_string(),
        parameter_count: 0,
        return_type: I64,
        slots: vec![I64; 2],
        blocks,
    };
    let on_a_small_stack = move || loads_of_empty_slots(&function);
    let thread = std::thread::Builder::new()
        .stack_size(256 * 1024)
        .spawn(on_a_small_stack);

    let found = thread.expect("a thread").join().expect("no overflow");

    assert_eq!(found, [(BlockId(count - 1), 1, SlotId(1))]);
}

/// Two groups of sixty-four slots that need following, made so that what
/// is kept for the first group would give wrong answers for the second.
///
/// With `stored_first`, a block that stores a slot of the first group is
/// the only way to a load of the slot with the same bit in the second,
/// which nothing stores: forgetting to clear the stores hides that load.
/// Without it, the slots of the first group are never stored and those of
/// the second are stored on both ways: forgetting to clear what was
/// reached reports the second.
fn two_groups(stored_first: bool) -> Function {
    let mut blocks = Vec::new();
    for unit in 0..64 {
        let (head, next) = (3 * unit, 3 * unit + 3);
        if stored_first {
            // The head leads to a block that stores `unit` and on to one
            // that loads `64 + unit`, or straight to the next head.
            blocks.push(block(Vec::new(), branch(0, head + 1, next)));
            blocks.push(block(vec![store(unit, 0)], jump(head + 2)));
            blocks.push(block(vec![load(0, 64 + unit)], jump(next)));
        } else {
            blocks.push(block(Vec::new(), branch(0, head + 1, head + 2)));
            blocks.push(block(vec![store(64 + unit, 0)], jump(next)));
            blocks.push(block(vec![store(64 + unit, 0)], jump(next)));
        }
    }
    let loaded = if stored_first { 64 } else { 128 };
    let loads = (0..loaded).map(|slot| load(0, slot)).collect();
    blocks.push(block(loads, ret(0)));
    Function {
        name: "groups".to_string(),
        parameter_count: 0,
        return_type: I64,
        slots: vec![I64; 128],
        blocks,
    }
}

#[test]
fn nothing_is_kept_from_one_group_of_slots_to_the_next() {
    let last = BlockId(3 * 64);

    // Each load of a slot of the second group, in the third block of its
    // unit, and then the 64 loads of the first group in the last block.
    let function = two_groups(true);
    let mut expected: Vec<_> = (0..64)
        .map(|unit| (BlockId(3 * unit + 2), 0, SlotId(64 + unit)))
        .collect();
    expected.extend((0..64).map(|slot| (last, slot, SlotId(slot))));
    assert_eq!(loads_of_empty_slots(&function), expected);
    assert_eq!(loads_of_empty_slots_densely(&function), expected);

    // Only the loads of the first group.
    let function = two_groups(false);
    let expected: Vec<_> = (0..64).map(|slot| (last, slot, SlotId(slot))).collect();
    assert_eq!(loads_of_empty_slots(&function), expected);
    assert_eq!(loads_of_empty_slots_densely(&function), expected);
}

/// A loop that the slots of a group reach one at a time.
///
/// `b0` branches to a block that stores to every slot and to a stair of
/// 64 steps down. Step `k` leads, through a block that stores to every
/// slot but those whose number is `k` more than a multiple of 64, to
/// landing `k`; each landing leads to the next and to the head of the
/// loop, whose `body` blocks end with a load of every slot. So slot `k`
/// of a group is empty at landing `k` and at none before it, and every
/// landing carries one more slot into the loop than the one before.
fn staircase(slots: usize, body: usize) -> Function {
    const STEPS: usize = 64;
    let head = 2;
    let landing = |step: usize| head + body + step;
    let stair = |step: usize| head + body + STEPS + 2 * step;
    let mut blocks = vec![
        block(Vec::new(), branch(0, 1, stair(0))),
        block((0..slots).map(|slot| store(slot, 0)).collect(), jump(head)),
    ];
    for position in 0..body {
        let last = position + 1 == body;
        let loads = if last {
            (0..slots).map(|slot| load(0, slot)).collect()
        } else {
            Vec::new()
        };
        blocks.push(block(
            loads,
            jump(if last {
                landing(0)
            } else {
                head + position + 1
            }),
        ));
    }
    for step in 0..STEPS {
        let last = step + 1 == STEPS;
        blocks.push(block(
            Vec::new(),
            if last {
                jump(head)
            } else {
                branch(0, landing(step + 1), head)
            },
        ));
    }
    for step in 0..STEPS {
        let last = step + 1 == STEPS;
        let down = if last {
            jump(stair(step) + 1)
        } else {
            branch(0, stair(step + 1), stair(step) + 1)
        };
        blocks.push(block(Vec::new(), down));
        let others = (0..slots).filter(|slot| slot % STEPS != step);
        blocks.push(block(
            others.map(|slot| store(slot, 0)).collect(),
            jump(landing(step)),
        ));
    }
    Function {
        name: "staircase".to_string(),
        parameter_count: 0,
        return_type: I64,
        slots: vec![I64; slots],
        blocks,
    }
}

#[test]
fn slots_that_reach_a_loop_one_at_a_time_do_not_each_cost_a_pass_over_it() {
    let (slots, body) = (256, 2_000);
    let function = staircase(slots, body);

    // Every slot is empty at its load, at the end of the loop's body.
    let load_at = BlockId(2 + body - 1);
    let expected: Vec<_> = (0..slots)
        .map(|slot| (load_at, slot, SlotId(slot)))
        .collect();
    assert_eq!(loads_of_empty_slots(&function), expected);
    assert_eq!(loads_of_empty_slots_densely(&function), expected);

    // The check this replaced takes three rounds over the blocks here. A
    // pass over the body for each slot would be 64 for each group.
    assert_no_more_work_than_before(&function);
    let groups = slots / 64;
    let gone_through = blocks_gone_through(&function);
    assert!(
        gone_through <= 4 * groups * function.blocks.len(),
        "{gone_through} blocks gone through for {groups} groups of slots in {} blocks",
        function.blocks.len()
    );
}

#[test]
fn a_function_without_loops_has_each_block_gone_through_once_for_each_group() {
    // 2,000 slots, each stored on one way of its own diamond: 32 groups.
    let function = diamonds(2_000, Stores::OnOneWay);
    let groups = 2_000_usize.div_ceil(64);
    assert_eq!(
        blocks_gone_through(&function),
        groups * function.blocks.len()
    );
}
