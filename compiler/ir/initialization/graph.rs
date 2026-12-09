//! The blocks of a function that can be reached, and how they lead to one
//! another.

use crate::ir::{BlockId, Function, Terminator};

/// Stands for "no block" where a number of a block is kept.
pub(super) const NONE: usize = usize::MAX;

/// The blocks that can be reached from the first block of a function.
///
/// Each has a number: its place in the order in which a depth-first walk
/// from the first block meets them, so the first block is number 0 and a
/// block has a greater number than the block the walk reached it from.
/// Everything here is in those numbers, except `blocks`, which gives back
/// the position of a block in the function.
pub(super) struct Graph {
    /// The position in the function of the block with each number.
    pub(super) blocks: Vec<usize>,
    /// The number of the block at each position in the function, or
    /// [`NONE`] for a block that cannot be reached.
    pub(super) numbers: Vec<usize>,
    /// For each number, the number of the block the walk reached it from.
    /// The first block has itself.
    pub(super) parents: Vec<usize>,
    /// The numbers in an order that puts a block after the blocks that
    /// lead to it, as far as loops allow: the reverse of the order in
    /// which the walk left them.
    pub(super) by_turn: Vec<usize>,
    /// The place of each number in that order.
    pub(super) turns: Vec<usize>,
    /// The blocks that lead to each block, one after another, and where the
    /// run of each block starts and ends in that list.
    leading: Vec<usize>,
    leading_starts: Vec<usize>,
}

impl Graph {
    pub(super) fn of(function: &Function) -> Self {
        let mut graph = Self {
            blocks: Vec::new(),
            numbers: vec![NONE; function.blocks.len()],
            parents: Vec::new(),
            by_turn: Vec::new(),
            turns: Vec::new(),
            leading: Vec::new(),
            leading_starts: Vec::new(),
        };
        graph.walk(function);
        graph.find_leading(function);
        graph
    }

    /// How many blocks can be reached.
    pub(super) const fn len(&self) -> usize {
        self.blocks.len()
    }

    /// The numbers of the blocks that lead to block `number`. A block that
    /// leads there twice is there twice.
    pub(super) fn leading_to(&self, number: usize) -> &[usize] {
        &self.leading[self.leading_starts[number]..self.leading_starts[number + 1]]
    }

    /// Numbers the blocks. The walk keeps its own list of where it is, so
    /// a long run of blocks costs no stack.
    fn walk(&mut self, function: &Function) {
        if function.blocks.is_empty() {
            return;
        }
        self.meet(0, 0);
        // Each entry is a number and how many of its targets were followed.
        let mut path = vec![(0, 0)];
        while let Some((number, followed)) = path.last_mut() {
            let number = *number;
            let all = targets(&function.blocks[self.blocks[number]].terminator);
            let Some(target) = all.get(*followed).copied() else {
                self.by_turn.push(number);
                path.pop();
                continue;
            };
            *followed += 1;
            if let Some(target) = target
                && self.numbers.get(target.0) == Some(&NONE)
            {
                let met = self.meet(target.0, number);
                path.push((met, 0));
            }
        }
        self.by_turn.reverse();
        self.turns = vec![0; self.blocks.len()];
        for (turn, &number) in self.by_turn.iter().enumerate() {
            self.turns[number] = turn;
        }
    }

    /// Gives the block at `position` the next number, and returns it.
    fn meet(&mut self, position: usize, parent: usize) -> usize {
        let number = self.blocks.len();
        self.numbers[position] = number;
        self.blocks.push(position);
        self.parents.push(parent);
        number
    }

    /// The targets of block `number` that are blocks of the function, as
    /// numbers.
    pub(super) fn targets_of<'a>(
        &'a self,
        function: &'a Function,
        number: usize,
    ) -> impl Iterator<Item = usize> + 'a {
        let all = targets(&function.blocks[self.blocks[number]].terminator);
        let existing = all.into_iter().flatten();
        existing.filter_map(|target| self.numbers.get(target.0).copied())
    }

    fn find_leading(&mut self, function: &Function) {
        let mut counts = vec![0; self.len() + 1];
        for number in 0..self.len() {
            for target in self.targets_of(function, number) {
                counts[target + 1] += 1;
            }
        }
        for number in 0..self.len() {
            counts[number + 1] += counts[number];
        }
        let mut leading = vec![0; counts[self.len()]];
        let mut next = counts.clone();
        for number in 0..self.len() {
            for target in self.targets_of(function, number) {
                leading[next[target]] = number;
                next[target] += 1;
            }
        }
        self.leading = leading;
        self.leading_starts = counts;
    }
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
