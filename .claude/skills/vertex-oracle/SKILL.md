---
name: vertex-oracle
description: How to check a Vertex component by computing its answer a second way and comparing on many generated inputs - a reference written from the specification, a seeded generator, and what to report. Use it for any stage whose output has a meaning (lowering, code generation, checking, the command line) and whenever a reviewer needs more than reading.
---
# A second computation

One implementation checked by tests its author thought of shares the author's misunderstandings. A second computation of the same answer, written from the specification by someone who has not read the first, does not.

## The reference
- Written from `docs/specification/` and the accepted decisions, before reading the implementation under test.
- As plain as possible: clarity is its only virtue. No sharing of code with the thing it checks.
- Stage by stage, the references the tree keeps: an interpreter of the syntax tree and an interpreter of the IR, both with the lowering tests, and the former initialisation check, kept with the IR's tests. Native code is checked by running the executable and comparing its exit status with the IR interpreter's result.

## The generator
- Seeded and deterministic: a disagreement is reported as a seed and is reproducible.
- Reaches every construct, and the edges on purpose: the extremes of `i64`, division by zero and `MIN / -1`, the deepest nesting allowed, the longest chains, empty bodies, every kind of trap.
- Generates programs that end. Count the outcomes: returned, each kind of trap, not finished. A run where nearly everything ends one way has tested one thing many times.
- Where the stage must reject input, a second generator makes invalid input and the oracle is "rejected with a diagnostic, never a panic, never accepted".

## Running it
In batches through `orchestration/capped`. A fixed run of a few thousand inputs stays in the test suite; the large runs (hundreds of thousands) are done once for each revision and reported in the handoff with their counts.

## A disagreement
1. Reduce it to the smallest input.
2. Decide from the specification's own words which side is wrong. The reference is wrong about as often as the code.
3. If the specification does not decide, neither side is wrong: it is a gap, and it goes to `.claude/skills/vertex-rfc/SKILL.md`.
4. A confirmed defect gets a named regression test with that smallest input.
