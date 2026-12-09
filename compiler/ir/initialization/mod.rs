//! Whether a slot holds something wherever it is loaded.
//!
//! The first slots of a function hold its arguments from the start. Any
//! other slot holds something at a point of the function when every way
//! from the start to that point passes a store to it. A load at any other
//! point is reported.
//!
//! # How
//!
//! Most loads are settled by one of three plain facts: the slot is a
//! parameter, a store to it stands earlier in the same block, or a store
//! to it stands in a block that every way to this block goes through (a
//! block that dominates this one). One walk over the blocks settles all
//! of those, with a count for each slot of the stores in the dominating
//! blocks.
//!
//! A load that none of the three settles may still be right: both arms of
//! a branch may store to the slot before they meet. For the slots with
//! such a load, the blocks that can be entered with the slot still empty
//! are found by starting at the first block and not going past a block
//! that stores to the slot. The load is wrong exactly when its block is
//! one of them. Sixty-four slots are followed at once, each as one bit of
//! a word kept for every block.
//!
//! # Cost
//!
//! Memory is a fixed number of words for each block, each jump between
//! blocks, each slot, each store and each load: it grows with the
//! function and not with the product of two of its sizes.
//!
//! Time is that of finding the dominators (see `dominators.rs`) and one
//! pass over the instructions, and then the following of the slots that
//! have a load no store dominates. IR lowered from a source program has no
//! such slot: a variable is stored by its declaration, which every use
//! comes after, and the slots lowering adds are stored in the block that
//! branches. IR written by hand can have many. Each sixty-four of them
//! cost one pass over the blocks where there are no loops, and one more
//! for each time a jump back carries a slot to a block already passed:
//! as many passes as the check this replaced took rounds, or fewer. That
//! check went over every slot in every round, so this one takes no more
//! than a fixed multiple of its time on any function, and has the same
//! worst case. The slots can be as many as the blocks, and so can the
//! passes (a chain of jumps back, each carrying a slot one block further
//! in each pass), so the time can grow with the cube of the size of the
//! function, as that check's did.

mod dominators;
mod graph;
#[cfg(test)]
mod tests;

use super::{BlockId, Function, Instruction, Operation, SlotId};
use dominators::immediate_dominators;
use graph::Graph;

/// A load, as the position of its block in the function, the position of
/// the instruction in the block, and the slot.
type Load = (usize, usize, SlotId);

/// The loads that may come before every store to their slot, each as the
/// block, the position of the instruction in it, and the slot; in the order
/// of the function. Loads in blocks that cannot be reached are left out,
/// and so are loads of slots the function does not have.
pub(super) fn loads_of_empty_slots(function: &Function) -> Vec<(BlockId, usize, SlotId)> {
    check(function).0
}

/// How many times the check goes through a block while it follows slots:
/// what the time of its second step is in proportion to. For the tests of
/// that time, which would otherwise have to use a clock.
#[cfg(test)]
pub(super) fn blocks_gone_through(function: &Function) -> usize {
    check(function).1
}

/// The loads of empty slots, and how many times a block was gone through
/// to follow the slots that needed it.
fn check(function: &Function) -> (Vec<(BlockId, usize, SlotId)>, usize) {
    let graph = Graph::of(function);
    let unsettled = loads_no_store_dominates(function, &graph);
    let (mut found, gone_through) = loads_reached_empty(function, &graph, unsettled);
    found.sort_unstable_by_key(|(block, position, _)| (*block, *position));
    let found = found.into_iter();
    let found = found.map(|(block, position, slot)| (BlockId(block), position, slot));
    (found.collect(), gone_through)
}

/// The slot of an instruction that stores to a slot the function has.
fn stored(function: &Function, instruction: &Instruction) -> Option<usize> {
    match instruction {
        Instruction::Store { slot, .. } if slot.0 < function.slots.len() => Some(slot.0),
        _ => None,
    }
}

/// The loads, in blocks that can be reached, of slots that are not
/// parameters and that no store comes before in the same block or in a
/// block that dominates it.
fn loads_no_store_dominates(function: &Function, graph: &Graph) -> Vec<Load> {
    let mut unsettled = Vec::new();
    if graph.len() == 0 {
        return unsettled;
    }
    let tree = Tree::of(&immediate_dominators(graph));
    // For each slot, the stores in the blocks that dominate the block the
    // walk is in, and the last block that stored to it (as number + 1).
    let mut dominating = vec![0_usize; function.slots.len()];
    let mut stored_in = vec![0_usize; function.slots.len()];
    // Each entry is a block and how many of its children were gone into.
    let mut path = vec![(0, 0)];
    while let Some((number, entered)) = path.last_mut() {
        let number = *number;
        let position = graph.blocks[number];
        let instructions = &function.blocks[position].instructions;
        if *entered == 0 {
            for (index, instruction) in instructions.iter().enumerate() {
                if let Some(slot) = stored(function, instruction) {
                    stored_in[slot] = number + 1;
                } else if let Instruction::Define {
                    operation: Operation::Load(slot),
                    ..
                } = instruction
                    && slot.0 < function.slots.len()
                    && slot.0 >= function.parameter_count
                    && stored_in[slot.0] != number + 1
                    && dominating[slot.0] == 0
                {
                    unsettled.push((position, index, *slot));
                }
            }
            for slot in instructions.iter().filter_map(|i| stored(function, i)) {
                dominating[slot] += 1;
            }
        }
        if let Some(child) = tree.children_of(number).get(*entered).copied() {
            *entered += 1;
            path.push((child, 0));
        } else {
            for slot in instructions.iter().filter_map(|i| stored(function, i)) {
                dominating[slot] -= 1;
            }
            path.pop();
        }
    }
    unsettled
}

/// The blocks each block immediately dominates.
struct Tree {
    children: Vec<usize>,
    starts: Vec<usize>,
}

impl Tree {
    fn of(dominators: &[usize]) -> Self {
        let count = dominators.len();
        let mut starts = vec![0; count + 1];
        for &dominator in &dominators[1..] {
            starts[dominator + 1] += 1;
        }
        for number in 0..count {
            starts[number + 1] += starts[number];
        }
        let mut children = vec![0; count.saturating_sub(1)];
        let mut next = starts.clone();
        for (number, &dominator) in dominators.iter().enumerate().skip(1) {
            children[next[dominator]] = number;
            next[dominator] += 1;
        }
        Self { children, starts }
    }

    fn children_of(&self, number: usize) -> &[usize] {
        &self.children[self.starts[number]..self.starts[number + 1]]
    }
}

/// How many slots are followed at once: one for each bit of a word.
const TOGETHER: usize = u64::BITS as usize;

/// Of the loads no store dominates, those whose block can be entered with
/// the slot still empty; and how many times a block was gone through to
/// find them.
fn loads_reached_empty(
    function: &Function,
    graph: &Graph,
    mut unsettled: Vec<Load>,
) -> (Vec<Load>, usize) {
    if unsettled.is_empty() {
        return (unsettled, 0);
    }
    unsettled.sort_by_key(|(_, _, slot)| slot.0);
    let by_slot: Vec<&[Load]> = unsettled.chunk_by(|a, b| a.2 == b.2).collect();
    let stores = Stores::of(function, graph);
    let mut spread = Spread::new(graph.len());
    let mut found = Vec::new();
    for group in by_slot.chunks(TOGETHER) {
        spread.clear();
        for (bit, loads) in group.iter().enumerate() {
            for &number in stores.blocks_storing(loads[0].2.0) {
                spread.stored[number] |= 1 << bit;
            }
        }
        spread.run(function, graph, group.len());
        for (bit, loads) in group.iter().enumerate() {
            let reached = |load: &&Load| spread.empty[graph.numbers[load.0]] & (1 << bit) != 0;
            found.extend(loads.iter().filter(reached).copied());
        }
    }
    (found, spread.gone_through)
}

/// Where the slots of one group may still be empty, with one bit of a word
/// for each slot of the group.
struct Spread {
    /// For each block, the slots it stores to.
    stored: Vec<u64>,
    /// For each block, the slots that may be empty when it is entered.
    empty: Vec<u64>,
    /// For each turn in the order of the graph, whether `empty` of the
    /// block with that turn grew since the block was last gone through.
    grew: Vec<bool>,
    /// How many times a block was gone through, over all groups.
    gone_through: usize,
}

impl Spread {
    fn new(blocks: usize) -> Self {
        Self {
            stored: vec![0; blocks],
            empty: vec![0; blocks],
            grew: vec![false; blocks],
            gone_through: 0,
        }
    }

    fn clear(&mut self) {
        self.stored.fill(0);
        self.empty.fill(0);
    }

    /// Fills in `empty` for a group of `slots` slots, from `stored`.
    ///
    /// Every slot of the group is empty when the first block is entered,
    /// and a slot that may be empty where a block is entered may be empty
    /// where each of its targets is, unless the block stores to it.
    ///
    /// The blocks are gone through in the order of the graph, which puts
    /// a block after the blocks that lead to it as far as loops allow, and
    /// only those that a slot was added to. One pass settles a function
    /// without loops. A jump back that adds a slot to a block already
    /// passed asks for another pass, from the earliest such block to the
    /// latest block that grew. The slots of a group are carried together,
    /// so slots that reach a loop by different ways go round it in the
    /// same pass.
    fn run(&mut self, function: &Function, graph: &Graph, slots: usize) {
        self.empty[0] = u64::MAX >> (TOGETHER - slots);
        self.grew[graph.turns[0]] = true;
        let mut next = Some(Turns::only(graph.turns[0]));
        while let Some(mut pass) = next.take() {
            let mut turn = pass.first;
            while turn <= pass.last {
                if std::mem::replace(&mut self.grew[turn], false) {
                    self.go_through(function, graph, turn, &mut pass, &mut next);
                }
                turn += 1;
            }
        }
    }

    /// Carries the slots that may be empty at the end of the block with
    /// this turn to its targets. A target that grows and comes later is
    /// added to this pass, and one that does not is left for the next.
    fn go_through(
        &mut self,
        function: &Function,
        graph: &Graph,
        turn: usize,
        pass: &mut Turns,
        next: &mut Option<Turns>,
    ) {
        let number = graph.by_turn[turn];
        self.gone_through += 1;
        let leaving = self.empty[number] & !self.stored[number];
        for target in graph.targets_of(function, number) {
            if leaving & !self.empty[target] != 0 {
                self.empty[target] |= leaving;
                let at = graph.turns[target];
                self.grew[at] = true;
                if at > turn {
                    pass.last = pass.last.max(at);
                } else {
                    *next = Some(next.map_or(Turns::only(at), |known| known.with(at)));
                }
            }
        }
    }
}

/// The turns between which every block that grew and waits to be gone
/// through lies.
#[derive(Clone, Copy)]
struct Turns {
    first: usize,
    last: usize,
}

impl Turns {
    fn only(turn: usize) -> Self {
        Self {
            first: turn,
            last: turn,
        }
    }

    fn with(self, turn: usize) -> Self {
        Self {
            first: self.first.min(turn),
            last: self.last.max(turn),
        }
    }
}

/// For each slot, the blocks that store to it, by the numbers of the
/// graph. A block that stores twice is there twice.
struct Stores {
    blocks: Vec<usize>,
    starts: Vec<usize>,
}

impl Stores {
    fn of(function: &Function, graph: &Graph) -> Self {
        let all = || {
            let numbered = graph.blocks.iter().enumerate();
            numbered.flat_map(|(number, position)| {
                let instructions = &function.blocks[*position].instructions;
                instructions
                    .iter()
                    .filter_map(move |i| Some((stored(function, i)?, number)))
            })
        };
        let mut starts = vec![0; function.slots.len() + 1];
        for (slot, _) in all() {
            starts[slot + 1] += 1;
        }
        for slot in 0..function.slots.len() {
            starts[slot + 1] += starts[slot];
        }
        let mut blocks = vec![0; starts[function.slots.len()]];
        let mut next = starts.clone();
        for (slot, number) in all() {
            blocks[next[slot]] = number;
            next[slot] += 1;
        }
        Self { blocks, starts }
    }

    fn blocks_storing(&self, slot: usize) -> &[usize] {
        &self.blocks[self.starts[slot]..self.starts[slot + 1]]
    }
}
