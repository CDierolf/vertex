//! Which blocks every way to a block goes through.
//!
//! A block dominates another when every way from the first block to the
//! other goes through it. Each block but the first has one immediate
//! dominator, the nearest of the blocks that dominate it, and the others
//! are the immediate dominator's own dominators in turn.
//!
//! This is the algorithm of Lengauer and Tarjan in its simple form, with
//! path compression and without balancing. Its time is the number of jumps
//! between blocks times a logarithm of the number of blocks, and its
//! memory is a fixed number of words for each block. Nothing in it
//! recurses.

use super::graph::{Graph, NONE};

/// The number of the immediate dominator of each block, by the numbers of
/// `graph`. The first block has itself.
pub(super) fn immediate_dominators(graph: &Graph) -> Vec<usize> {
    let count = graph.len();
    let mut forest = Forest::new(count);
    let mut dominators = vec![0; count];
    // For each block, the blocks waiting for it: those it is the
    // semidominator of. `waiting` has the first and `next_waiting` the
    // one after each.
    let mut waiting = vec![NONE; count];
    let mut next_waiting = vec![NONE; count];
    for block in (1..count).rev() {
        for &leading in graph.leading_to(block) {
            let lowest = forest.lowest_above(leading);
            forest.semi[block] = forest.semi[block].min(forest.semi[lowest]);
        }
        let semi = forest.semi[block];
        next_waiting[block] = waiting[semi];
        waiting[semi] = block;
        let parent = graph.parents[block];
        forest.link(block, parent);
        let mut settled = std::mem::replace(&mut waiting[parent], NONE);
        while settled != NONE {
            let lowest = forest.lowest_above(settled);
            dominators[settled] = if forest.semi[lowest] < forest.semi[settled] {
                lowest
            } else {
                parent
            };
            settled = next_waiting[settled];
        }
    }
    for block in 1..count {
        if dominators[block] != forest.semi[block] {
            dominators[block] = dominators[dominators[block]];
        }
    }
    dominators
}

/// The blocks gone through so far, each linked under the block the walk
/// of the graph reached it from.
struct Forest {
    /// The least number from which a block can be reached by a way whose
    /// other blocks all have greater numbers than the block: the number of
    /// its semidominator, once the block has been gone through. Until
    /// then, its own number.
    semi: Vec<usize>,
    /// A block above each linked block. Compression moves it up.
    above: Vec<usize>,
    /// For each block, a block with the least `semi` among those from it
    /// up to, and without, the block `above` it now.
    lowest: Vec<usize>,
    /// Scratch for [`lowest_above`](Self::lowest_above).
    path: Vec<usize>,
}

impl Forest {
    fn new(count: usize) -> Self {
        Self {
            semi: (0..count).collect(),
            above: vec![NONE; count],
            lowest: (0..count).collect(),
            path: Vec::new(),
        }
    }

    fn link(&mut self, block: usize, parent: usize) {
        self.above[block] = parent;
    }

    /// A block with the least `semi` among `block` and the linked blocks
    /// above it, without the top of its tree. A block that is not linked
    /// gives itself.
    fn lowest_above(&mut self, block: usize) -> usize {
        if self.above[block] == NONE {
            return block;
        }
        // Compress the way up, from the top down. The blocks on it are
        // listed first, so that a long way costs no stack.
        let mut current = block;
        while self.above[self.above[current]] != NONE {
            self.path.push(current);
            current = self.above[current];
        }
        while let Some(current) = self.path.pop() {
            let above = self.above[current];
            if self.semi[self.lowest[above]] < self.semi[self.lowest[current]] {
                self.lowest[current] = self.lowest[above];
            }
            self.above[current] = self.above[above];
        }
        self.lowest[block]
    }
}
