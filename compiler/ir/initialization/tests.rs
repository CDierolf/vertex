//! The dominators, compared with their definition on random graphs.

use super::dominators::immediate_dominators;
use super::graph::{Graph, NONE};
use crate::ir::{Block, BlockId, Function, Terminator, Type, ValueId};

/// A function with these terminators and nothing else.
fn function_of(terminators: Vec<Terminator>) -> Function {
    let block = |terminator| Block {
        instructions: Vec::new(),
        terminator,
    };
    Function {
        name: "f".to_owned(),
        parameter_count: 0,
        return_type: Type::I64,
        slots: Vec::new(),
        blocks: terminators.into_iter().map(block).collect(),
    }
}

fn jump(target: usize) -> Terminator {
    Terminator::Jump(BlockId(target))
}

fn branch(if_true: usize, if_false: usize) -> Terminator {
    Terminator::Branch {
        condition: ValueId(0),
        if_true: BlockId(if_true),
        if_false: BlockId(if_false),
    }
}

const RETURN: Terminator = Terminator::Return(ValueId(0));

fn successors(function: &Function, position: usize) -> Vec<usize> {
    let targets = match &function.blocks[position].terminator {
        Terminator::Jump(target) => vec![target.0],
        Terminator::Branch {
            if_true, if_false, ..
        } => vec![if_true.0, if_false.0],
        Terminator::Return(_) => Vec::new(),
    };
    let exists = |target: &usize| *target < function.blocks.len();
    targets.into_iter().filter(exists).collect()
}

/// The blocks that can be reached from the first without entering `without`.
fn reachable(function: &Function, without: Option<usize>) -> Vec<bool> {
    let mut seen = vec![false; function.blocks.len()];
    let mut to_visit = Vec::new();
    if without != Some(0) && !function.blocks.is_empty() {
        seen[0] = true;
        to_visit.push(0);
    }
    while let Some(position) = to_visit.pop() {
        for target in successors(function, position) {
            if Some(target) != without && !std::mem::replace(&mut seen[target], true) {
                to_visit.push(target);
            }
        }
    }
    seen
}

/// The immediate dominator of each block by position, straight from the
/// definition: `d` dominates `b` when `b` cannot be reached without `d`,
/// and the immediate dominator is the dominator that every other
/// dominator of `b` dominates.
fn dominators_by_definition(function: &Function) -> Vec<Option<usize>> {
    let count = function.blocks.len();
    let reached = reachable(function, None);
    let cut: Vec<Vec<bool>> = (0..count).map(|d| reachable(function, Some(d))).collect();
    let dominates = |d: usize, b: usize| reached[b] && reached[d] && (d == b || !cut[d][b]);
    let immediate = |b: usize| {
        let strict: Vec<usize> = (0..count).filter(|d| *d != b && dominates(*d, b)).collect();
        let nearest = |d: &&usize| strict.iter().all(|other| dominates(*other, **d));
        strict.iter().find(nearest).copied()
    };
    (0..count)
        .map(|b| if reached[b] { immediate(b) } else { None })
        .collect()
}

/// The immediate dominators the algorithm gives, by position.
fn dominators_found(function: &Function) -> Vec<Option<usize>> {
    let graph = Graph::of(function);
    let found = immediate_dominators(&graph);
    let by_position =
        |number: &usize| (*number != NONE && *number != 0).then(|| graph.blocks[found[*number]]);
    graph.numbers.iter().map(by_position).collect()
}

#[track_caller]
fn assert_dominators(terminators: Vec<Terminator>, expected: &[Option<usize>]) {
    let function = function_of(terminators);
    assert_eq!(
        dominators_by_definition(&function),
        expected,
        "the definition"
    );
    assert_eq!(dominators_found(&function), expected, "the algorithm");
}

#[test]
fn a_function_without_blocks_has_no_dominators() {
    assert_dominators(Vec::new(), &[]);
}

#[test]
fn the_first_block_has_no_dominator_even_when_a_jump_leads_back_to_it() {
    assert_dominators(vec![RETURN], &[None]);
    assert_dominators(vec![jump(0)], &[None]);
    assert_dominators(vec![jump(1), jump(0)], &[None, Some(0)]);
}

#[test]
fn where_two_ways_meet_the_dominator_is_the_block_they_parted_at() {
    // b0 branches to b1 and b2, which meet in b3; b4 cannot be reached.
    assert_dominators(
        vec![branch(1, 2), jump(3), jump(3), RETURN, jump(3)],
        &[None, Some(0), Some(0), Some(0), None],
    );
}

#[test]
fn a_loop_entered_from_two_places_is_dominated_by_neither() {
    // b1 and b2 jump to each other, and b0 branches to both.
    assert_dominators(
        vec![branch(1, 2), branch(2, 3), jump(1), RETURN],
        &[None, Some(0), Some(0), Some(1)],
    );
}

#[test]
fn a_target_that_is_no_block_is_no_way_on() {
    assert_dominators(vec![branch(9, 1), jump(7)], &[None, Some(0)]);
}

#[test]
fn a_long_run_of_blocks_costs_no_stack() {
    let count = 300_000;
    let mut terminators: Vec<Terminator> = (1..count).map(jump).collect();
    // The last block jumps back to the middle, so that every block from
    // there on is gone over again when the ways are compressed.
    terminators.push(jump(count / 2));
    let function = function_of(terminators);
    let on_a_small_stack = move || dominators_found(&function);
    let thread = std::thread::Builder::new()
        .stack_size(256 * 1024)
        .spawn(on_a_small_stack);
    let found = thread.expect("a thread").join().expect("no overflow");
    let expected: Vec<Option<usize>> = (0..count).map(|block| block.checked_sub(1)).collect();
    assert_eq!(found, expected);
}

/// A small generator of numbers that gives the same run every time.
struct Random(u64);

impl Random {
    fn below(&mut self, bound: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        usize::try_from(self.0 % bound as u64).expect("below a usize")
    }
}

#[test]
fn the_algorithm_agrees_with_the_definition_on_random_graphs() {
    let mut random = Random(0x0D0A_1357_9BDF_2468);
    let (mut graphs_with_loops, mut unreachable, mut deepest) = (0, 0, 0);
    for _ in 0..30_000 {
        let count = 1 + random.below(24);
        // A target one past the end is no block.
        let target = |random: &mut Random| random.below(count + 1);
        let terminators = (0..count).map(|_| match random.below(5) {
            0 => RETURN,
            1 | 2 => jump(target(&mut random)),
            _ => branch(target(&mut random), target(&mut random)),
        });
        let function = function_of(terminators.collect());
        let expected = dominators_by_definition(&function);
        assert_eq!(dominators_found(&function), expected, "{function:?}");
        // What the graphs were like.
        let reached = reachable(&function, None);
        unreachable += reached.iter().filter(|reached| !**reached).count();
        let back = |from: usize| successors(&function, from).into_iter().any(|to| to <= from);
        graphs_with_loops += usize::from((0..count).any(|block| reached[block] && back(block)));
        let depth = |mut block: usize| {
            let mut depth = 0;
            while let Some(dominator) = expected[block] {
                block = dominator;
                depth += 1;
            }
            depth
        };
        deepest = deepest.max((0..count).map(depth).max().unwrap_or(0));
    }
    assert!(
        graphs_with_loops >= 15_000,
        "only {graphs_with_loops} graphs had a jump back"
    );
    assert!(
        unreachable >= 50_000,
        "only {unreachable} blocks could not be reached"
    );
    assert!(
        deepest >= 8,
        "the deepest dominator tree has {deepest} levels"
    );
}
