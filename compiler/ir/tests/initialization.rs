//! A slot is loaded only where every way from the start of the function
//! has stored to it.

use super::*;

fn uninitialized(function: usize, block: usize, index: usize, slot: usize) -> VerifyError {
    error(
        at(function, block, index),
        Problem::UninitializedSlot(SlotId(slot)),
    )
}

#[test]
fn a_parameter_holds_its_argument_from_the_start() {
    let identity = function(
        "identity",
        &[I64],
        I64,
        &[],
        vec![block(vec![load(0, 0)], ret(0))],
    );

    accepted(&beside_main(identity));
}

#[test]
fn a_slot_that_is_not_a_parameter_holds_nothing_at_the_start() {
    let program = main_only(&[I64], vec![block(vec![load(0, 0)], ret(0))]);

    assert_eq!(only_error(&program), uninitialized(0, 0, 0, 0));
}

#[test]
fn a_store_earlier_in_the_block_is_enough_and_a_later_one_is_not() {
    let before = main_only(
        &[I64],
        vec![block(vec![integer(0, 1), store(0, 0), load(1, 0)], ret(1))],
    );
    let after = main_only(
        &[I64],
        vec![block(vec![integer(0, 1), load(1, 0), store(0, 0)], ret(1))],
    );

    accepted(&before);
    assert_eq!(only_error(&after), uninitialized(0, 0, 1, 0));
}

#[test]
fn a_store_to_another_slot_is_not_enough() {
    let program = main_only(
        &[I64, I64],
        vec![block(vec![integer(0, 1), store(1, 0), load(1, 0)], ret(1))],
    );

    assert_eq!(only_error(&program), uninitialized(0, 0, 2, 0));
}

#[test]
fn a_store_in_a_block_that_always_runs_first_is_enough() {
    accepted(&main_only(
        &[I64],
        vec![
            block(vec![integer(0, 1), store(0, 0)], jump(1)),
            block(vec![load(1, 0)], ret(1)),
        ],
    ));
}

/// `b0` branches to `b1` and `b2`, which both jump to `b3`, where `s0` is
/// loaded. `left` and `right` say whether `b1` and `b2` store to `s0`.
fn diamond(left: bool, right: bool) -> Program {
    let arm = |value: usize, stores: bool| {
        let mut instructions = vec![integer(value, 1)];
        if stores {
            instructions.push(store(0, value));
        }
        block(instructions, jump(3))
    };
    main_only(
        &[I64],
        vec![
            block(vec![boolean(0, true)], branch(0, 1, 2)),
            arm(1, left),
            arm(2, right),
            block(vec![load(3, 0)], ret(3)),
        ],
    )
}

#[test]
fn a_slot_stored_on_every_way_to_a_block_may_be_loaded_there() {
    accepted(&diamond(true, true));
}

#[test]
fn a_slot_stored_on_one_way_only_may_not_be_loaded_after_the_ways_meet() {
    assert_eq!(only_error(&diamond(true, false)), uninitialized(0, 3, 0, 0));
    assert_eq!(only_error(&diamond(false, true)), uninitialized(0, 3, 0, 0));
    assert_eq!(
        only_error(&diamond(false, false)),
        uninitialized(0, 3, 0, 0)
    );
}

#[test]
fn a_store_in_the_body_of_a_loop_does_not_count_after_the_loop() {
    // b0 -> b1 (head) -> b2 (body, stores s0) -> b1; b1 -> b3 (loads s0).
    let program = main_only(
        &[I64],
        vec![
            block(vec![], jump(1)),
            block(vec![boolean(0, true)], branch(0, 2, 3)),
            block(vec![integer(1, 1), store(0, 1)], jump(1)),
            block(vec![load(2, 0)], ret(2)),
        ],
    );

    assert_eq!(only_error(&program), uninitialized(0, 3, 0, 0));
}

#[test]
fn a_load_before_the_store_of_its_own_block_is_wrong_even_inside_a_loop() {
    // The block jumps to itself, so its store does run before its load the
    // second time round. The first time it does not.
    let program = main_only(
        &[I64],
        vec![block(
            vec![load(0, 0), integer(1, 1), store(0, 1), boolean(2, true)],
            branch(2, 0, 0),
        )],
    );

    assert_eq!(only_error(&program), uninitialized(0, 0, 0, 0));
}

#[test]
fn a_store_before_a_loop_counts_inside_it_and_after_it() {
    accepted(&main_only(
        &[I64],
        vec![
            block(vec![integer(0, 1), store(0, 0)], jump(1)),
            block(vec![load(1, 0), boolean(2, true)], branch(2, 1, 2)),
            block(vec![load(3, 0)], ret(3)),
        ],
    ));
}

#[test]
fn a_way_into_a_loop_that_passes_its_head_by_takes_the_slot_away_after_the_head() {
    // b3 and b4 are a loop. b1 stores s0 and enters it at b3; b2 stores
    // nothing and enters it at b4, which jumps back to b3. So s0 may hold
    // nothing in b3, and in b5 after it, although the way that is found
    // first says otherwise.
    let program = main_only(
        &[I64],
        vec![
            block(vec![boolean(0, true)], branch(0, 1, 2)),
            block(vec![integer(1, 1), store(0, 1)], jump(3)),
            block(vec![], jump(4)),
            block(vec![boolean(2, true)], branch(2, 4, 5)),
            block(vec![boolean(3, true)], branch(3, 3, 6)),
            block(vec![load(4, 0)], ret(4)),
            block(vec![integer(5, 0)], ret(5)),
        ],
    );

    assert_eq!(only_error(&program), uninitialized(0, 5, 0, 0));
}

#[test]
fn a_block_that_cannot_be_reached_does_not_count_as_a_way_in() {
    // b2 cannot be reached and stores nothing, yet it jumps to b1.
    accepted(&main_only(
        &[I64],
        vec![
            block(vec![integer(0, 1), store(0, 0)], jump(1)),
            block(vec![load(1, 0)], ret(1)),
            block(vec![], jump(1)),
        ],
    ));
}

#[test]
fn a_load_in_a_block_that_cannot_be_reached_is_not_reported() {
    accepted(&main_only(
        &[I64],
        vec![
            block(vec![integer(0, 1)], ret(0)),
            block(vec![load(1, 0)], ret(1)),
        ],
    ));
}

#[test]
fn each_load_that_may_come_first_is_reported_once_in_the_order_of_the_blocks() {
    let program = main_only(
        &[I64, BOOL],
        vec![
            block(vec![load(0, 1)], branch(0, 1, 2)),
            block(vec![load(1, 0), load(2, 0)], ret(1)),
            block(vec![integer(3, 1), store(0, 3), load(4, 0)], ret(4)),
        ],
    );

    assert_eq!(
        errors(&program),
        [
            uninitialized(0, 0, 0, 1),
            uninitialized(0, 1, 0, 0),
            uninitialized(0, 1, 1, 0),
        ]
    );
}

#[test]
fn a_function_with_many_slots_keeps_each_apart() {
    // 130 slots, so that the bookkeeping spans more than two machine words.
    // Every slot is stored except number 77 and number 129.
    let count = 130;
    let mut instructions = vec![integer(0, 1)];
    for slot in (0..count).filter(|slot| *slot != 77 && *slot != 129) {
        instructions.push(store(slot, 0));
    }
    let stores = instructions.len();
    for slot in 0..count {
        instructions.push(load(1 + slot, slot));
    }
    let program = main_only(&vec![I64; count], vec![block(instructions, ret(0))]);

    assert_eq!(
        errors(&program),
        [
            uninitialized(0, 0, stores + 77, 77),
            uninitialized(0, 0, stores + 129, 129),
        ]
    );
}

#[test]
fn slots_beyond_the_first_machine_words_are_kept_apart_where_ways_meet() {
    // 140 slots. Number 135 is stored on the left way only and number 136
    // on the right way only; every other slot is stored before the branch.
    let count = 140;
    let mut first = vec![integer(0, 1)];
    for slot in (0..count).filter(|slot| *slot != 135 && *slot != 136) {
        first.push(store(slot, 0));
    }
    first.push(boolean(1, true));
    let program = main_only(
        &vec![I64; count],
        vec![
            block(first, branch(1, 1, 2)),
            block(vec![integer(2, 1), store(135, 2)], jump(3)),
            block(vec![integer(3, 1), store(136, 3)], jump(3)),
            block(
                vec![load(4, 139), load(5, 135), load(6, 64), load(7, 136)],
                ret(4),
            ),
        ],
    );

    assert_eq!(
        errors(&program),
        [uninitialized(0, 3, 1, 135), uninitialized(0, 3, 3, 136)]
    );
}

#[test]
fn every_parameter_holds_its_argument_however_many_there_are() {
    // 130 parameters and one more slot, which is the only one that holds
    // nothing.
    let count = 130;
    let instructions = (0..=count).map(|slot| load(slot, slot)).collect();
    let many = function(
        "many",
        &vec![I64; count],
        I64,
        &[I64],
        vec![block(instructions, ret(0))],
    );

    assert_eq!(
        only_error(&beside_main(many)),
        uninitialized(1, 0, count, count)
    );
}

/// A function made of random stores, loads and jumps, in which nothing but
/// the initialisation of slots can be wrong. One function in four has
/// enough slots to need several machine words for a set of them.
fn random_function(random: &mut Random) -> Function {
    let slots = if random.chance(4) {
        65 + random.below(80)
    } else {
        1 + random.below(4)
    };
    let parameters = if random.chance(2) {
        random.below(slots)
    } else {
        0
    };
    let blocks = 1 + random.below(7);
    let mut next = 0;
    let mut value = || {
        next += 1;
        next - 1
    };
    let made = (0..blocks)
        .map(|_| {
            let mut instructions = Vec::new();
            for _ in 0..random.below(5) {
                let slot = random.below(slots);
                if random.chance(3) {
                    let stored = value();
                    instructions.push(integer(stored, 1));
                    instructions.push(store(slot, stored));
                } else {
                    instructions.push(load(value(), slot));
                }
            }
            let last = value();
            let terminator = match random.below(4) {
                0 => {
                    instructions.push(integer(last, 0));
                    ret(last)
                }
                1 => {
                    instructions.push(integer(last, 0));
                    jump(random.below(blocks))
                }
                _ => {
                    instructions.push(boolean(last, true));
                    branch(last, random.below(blocks), random.below(blocks))
                }
            };
            block(instructions, terminator)
        })
        .collect();
    Function {
        name: "random".to_string(),
        parameter_count: parameters,
        return_type: I64,
        slots: vec![I64; slots],
        blocks: made,
    }
}

fn successors(terminator: &Terminator) -> Vec<usize> {
    match terminator {
        Terminator::Jump(target) => vec![target.0],
        Terminator::Branch {
            if_true, if_false, ..
        } => vec![if_true.0, if_false.0],
        Terminator::Return(_) => vec![],
    }
}

fn stores_to(instruction: &Instruction, slot: usize) -> bool {
    matches!(instruction, Instruction::Store { slot: stored, .. } if stored.0 == slot)
}

fn loads_from(instruction: &Instruction, slot: usize) -> bool {
    matches!(
        instruction,
        Instruction::Define { operation: Operation::Load(loaded), .. } if loaded.0 == slot
    )
}

/// The same rule worked out another way, one slot at a time: the blocks
/// that can be entered with the slot still empty are found by walking from
/// the first block and not going past a block that stores to the slot. In
/// those blocks, a load before the first store is wrong.
fn expected_errors(function: &Function) -> Vec<VerifyError> {
    let mut expected = Vec::new();
    for slot in function.parameter_count..function.slots.len() {
        let mut entered_empty = vec![false; function.blocks.len()];
        let mut pending = vec![0];
        while let Some(index) = pending.pop() {
            if std::mem::replace(&mut entered_empty[index], true) {
                continue;
            }
            let block = &function.blocks[index];
            if !block.instructions.iter().any(|i| stores_to(i, slot)) {
                pending.extend(successors(&block.terminator));
            }
        }
        for (index, block) in function.blocks.iter().enumerate() {
            let before_store = block
                .instructions
                .iter()
                .take_while(|instruction| !stores_to(instruction, slot));
            for (position, instruction) in before_store.enumerate() {
                if entered_empty[index] && loads_from(instruction, slot) {
                    expected.push(uninitialized(1, index, position, slot));
                }
            }
        }
    }
    expected.sort_by_key(|error| match error.place {
        Place::Instruction { block, index, .. } => (block, index),
        _ => unreachable!("every expected error is at an instruction"),
    });
    expected
}

#[test]
fn the_verifier_agrees_with_a_walk_of_the_ways_for_each_slot() {
    let mut random = Random(0x9E37_79B9_7F4A_7C15);
    let (mut clean, mut faulty, mut reports) = (0, 0, 0);
    let mut wide = 0;
    for _ in 0..20_000 {
        let function = random_function(&mut random);
        wide += usize::from(function.slots.len() > 64);
        let expected = expected_errors(&function);
        let program = beside_main(function);

        let found = verify(&program).err().unwrap_or_default();

        assert_eq!(found, expected, "{program}");
        if expected.is_empty() {
            clean += 1;
        } else {
            faulty += 1;
            reports += expected.len();
        }
    }
    assert!(clean >= 5_000, "only {clean} programs were accepted");
    assert!(faulty >= 8_000, "only {faulty} programs were rejected");
    assert!(reports >= 2 * faulty, "only {reports} loads were reported");
    assert!(
        wide >= 4_000,
        "only {wide} functions had more than 64 slots"
    );
}
