---
name: vertex-mutation
description: How to run a mutation check on Vertex code with orchestration/mutate.py - writing the list of deliberate defects, running it safely in a scratch worktree, and judging survivors. Use it after a task's tests pass and before its review, and to show that a new test catches the defect it was written for.
---
# The mutation check

Tests that pass say the code does what the tests ask. The mutation check asks the other question: if the code were wrong, would a test notice?

## Where it runs
Only in a scratch worktree of the exact revision:
```
git worktree add --detach <scratch directory> <SHA>
cd <scratch directory>
python3 -I orchestration/mutate.py --list <list.json> --filter <test path, e.g. ir::lower>
```
`orchestration/mutate.py` refuses the primary checkout, a worktree that is on a branch (somebody may work there; a scratch copy has a detached HEAD) and one with uncommitted changes. It refuses a list that names a file outside the worktree or one git does not track. It restores the files before every mutation and at the end, builds only into `target/` of the scratch copy, and limits memory, time and threads for every run. The first run builds everything and a whole list takes many minutes: start it in the background. `--tests` chooses which tests run (the compiler's unit tests by default); a mutation is only as caught as the tests it was run against. Never mutate by hand in a checkout somebody works in, and commit your own work before any mutation run starts.

## The list
A JSON array of `{"name", "file", "old", "new"}`; `file` is relative to the worktree and `old` occurs exactly once in it. Keep the list outside the worktree.

Write mutations that are plausible mistakes, one small change each:
- a comparison moved by one or reversed; `<` for `<=`; a boundary shifted
- a condition or a whole step removed; an early return added
- the other branch taken; two arguments or two similar names exchanged
- state kept that should be cleared, or cleared that should be kept
- the wrong item of a pair: the first for the last, the left for the right, the source range of a neighbour

Every function and every condition gets at least one. Name each by what it makes the code do.

## Reading the result
- `caught`: a test failed, or the run hit a limit.
- `SURVIVED`: decide which of two things it is, and write the argument down.
  - **A missing test.** Add the smallest test that tells the mutant from the original, then run `--only "<name>"` to see it caught. This is the usual case.
  - **No difference to any answer.** Needs an argument over every input, not "the tests pass". A change that only costs time or memory is reported as that.
- `NOAPPLY`, `NOCOMPILE`: the list is wrong; fix it. They are not results.

The handoff gives the counts as printed, the revision, and a table of every survivor with its argument. A survivor found and fixed is evidence of a good process, not something to hide.
