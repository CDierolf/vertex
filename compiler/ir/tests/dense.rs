//! The check of initialisation as it was first written, kept as a second
//! opinion for the tests.
//!
//! For each block that can be reached it works out the set of slots that
//! hold something on entry, as the slots that do at the end of every block
//! that can be reached and leads there. Its memory is one bit for each
//! slot in each block, which is why the verifier no longer uses it
//! (issue #27).

use crate::ir::{BlockId, Function, Instruction, Operation, SlotId, Terminator};

/// A set of the slots of one function, one bit each.
#[derive(Clone, PartialEq, Eq)]
struct SlotSet(Vec<u64>);

const WORD: usize = u64::BITS as usize;

impl SlotSet {
    /// The first `initial` of `count` slots.
    fn starting(initial: usize, count: usize) -> Self {
        let mut set = Self(vec![0; count.div_ceil(WORD)]);
        for slot in 0..initial.min(count) {
            set.insert(slot);
        }
        set
    }

    /// Adds a slot. A number beyond the slots of the function adds nothing
    /// that is ever asked for.
    fn insert(&mut self, slot: usize) {
        if let Some(word) = self.0.get_mut(slot / WORD) {
            *word |= 1 << (slot % WORD);
        }
    }

    fn contains(&self, slot: usize) -> bool {
        self.0
            .get(slot / WORD)
            .is_some_and(|word| word & (1 << (slot % WORD)) != 0)
    }

    /// Keeps only the slots that are also in `other`, and says whether that
    /// took any away.
    fn keep_common(&mut self, other: &Self) -> bool {
        let mut changed = false;
        for (word, other_word) in self.0.iter_mut().zip(&other.0) {
            let common = *word & other_word;
            changed |= common != *word;
            *word = common;
        }
        changed
    }

    fn insert_stores_of(&mut self, instructions: &[Instruction]) {
        for instruction in instructions {
            if let Instruction::Store { slot, .. } = instruction {
                self.insert(slot.0);
            }
        }
    }
}

/// How many times this check goes through a block, each time with every
/// slot of the function: what its time is in proportion to, to compare
/// with the same count of the check that replaced it.
pub(super) fn blocks_gone_through_densely(function: &Function) -> usize {
    slots_held_on_entry(function).1
}

/// The loads that may come before every store to their slot, each as the
/// block, the position of the instruction in it, and the slot; in the order
/// of the function. Loads in blocks that cannot be reached are left out,
/// and so are loads of slots the function does not have.
pub(super) fn loads_of_empty_slots_densely(function: &Function) -> Vec<(BlockId, usize, SlotId)> {
    let mut found = Vec::new();
    let (on_entry, _) = slots_held_on_entry(function);
    for (index, block) in function.blocks.iter().enumerate() {
        let Some(mut held) = on_entry[index].clone() else {
            continue;
        };
        for (position, instruction) in block.instructions.iter().enumerate() {
            match instruction {
                Instruction::Store { slot, .. } => held.insert(slot.0),
                Instruction::Define {
                    operation: Operation::Load(slot),
                    ..
                } if slot.0 < function.slots.len() && !held.contains(slot.0) => {
                    found.push((BlockId(index), position, *slot));
                }
                Instruction::Define { .. } => {}
            }
        }
    }
    found
}

/// For each block, the slots that hold something whenever the block is
/// entered, or `None` for a block that cannot be reached.
///
/// The blocks are gone through in an order that puts a block after the
/// blocks that lead to it, as far as loops allow. A block is therefore
/// first entered from a block that comes before it in the order, and has
/// its set by the time its turn comes. A round that takes no slot away
/// from any set is the last. The first round settles a function without
/// loops, which has a second only to find that out, when ways with
/// different sets met. A jump back to a block already gone through, if it
/// takes a slot away there, needs a further round to carry that forward.
///
/// Also gives the work done: for each round, one for each block gone
/// through, which is every block that can be reached.
fn slots_held_on_entry(function: &Function) -> (Vec<Option<SlotSet>>, usize) {
    let mut on_entry: Vec<Option<SlotSet>> = vec![None; function.blocks.len()];
    let Some(first) = on_entry.first_mut() else {
        return (on_entry, 0);
    };
    let start = SlotSet::starting(function.parameter_count, function.slots.len());
    let mut held = start.clone();
    *first = Some(start);
    let order = reachable_blocks_in_order(function);
    let mut changed = true;
    let mut gone_through = 0;
    while changed {
        changed = false;
        gone_through += order.len();
        for &index in &order {
            let Some(entered_with) = &on_entry[index] else {
                continue;
            };
            held.clone_from(entered_with);
            let block = &function.blocks[index];
            held.insert_stores_of(&block.instructions);
            for target in targets(&block.terminator).into_iter().flatten() {
                changed |= match on_entry.get_mut(target.0) {
                    None => false,
                    Some(Some(known)) => known.keep_common(&held),
                    Some(known) => {
                        *known = Some(held.clone());
                        false
                    }
                };
            }
        }
    }
    (on_entry, gone_through)
}

/// The blocks that can be reached from the first, each after the block it
/// was first reached from: the reverse of the order in which a depth-first
/// walk leaves them. The walk keeps its own list of where it is, so a long
/// run of blocks costs no stack.
fn reachable_blocks_in_order(function: &Function) -> Vec<usize> {
    let mut seen = vec![false; function.blocks.len()];
    let mut left = Vec::new();
    // Each entry is a block and how many of its targets have been followed.
    let mut path = Vec::new();
    if let Some(first) = seen.first_mut() {
        *first = true;
        path.push((0, 0));
    }
    while let Some((index, followed)) = path.last_mut() {
        let index = *index;
        let all = targets(&function.blocks[index].terminator);
        let Some(target) = all.get(*followed).copied() else {
            left.push(index);
            path.pop();
            continue;
        };
        *followed += 1;
        if let Some(target) = target
            && let Some(seen) = seen.get_mut(target.0)
            && !std::mem::replace(seen, true)
        {
            path.push((target.0, 0));
        }
    }
    left.reverse();
    left
}

/// The blocks a terminator can continue at.
const fn targets(terminator: &Terminator) -> [Option<BlockId>; 2] {
    match terminator {
        Terminator::Jump(target) => [Some(*target), None],
        Terminator::Branch {
            if_true, if_false, ..
        } => [Some(*if_true), Some(*if_false)],
        Terminator::Return(_) => [None, None],
    }
}
