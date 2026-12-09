# Engineering handoff — VTX-018, lowering to IR

Task ID: VTX-018
Primary: Claude (Claude Code)
Reviewer: Claude reviewer agent (same-vendor agent review; ChatGPT left the project on 2026-12-09 before reviewing this)
Branch: `feat/VTX-018-lowering`
Base SHA: see `orchestration/tasks/board.json`, field `base_sha` of VTX-018
Head SHA: see `orchestration/tasks/board.json`, field `head_sha` of VTX-018 (the commit that holds the code; this file is committed after it)
Status: `done` (merged as `dd68faf`)

## Scope and acceptance criteria
Board: "Checked programs lower to IR that the verifier accepts: typed locals, control flow, calls, short circuit and definite return."

Added by the reviewer in the approval of pull request #25:

- "VTX-018 must preserve source ranges in an associated side table according to architecture; omission not accepted."
- "Builder/interpreter in VTX-018 agreed."

In scope: `compiler/ir/lower/`.
Out of scope: the IR and its verifier (VTX-008), code generation (VTX-009), and calling the stages in order (VTX-010).

## Specification and ADR references
- Specification section 5.1 (evaluation order, short circuit, no evaluation at compile time), 4.3 and S6 (statements after a definite return generate no code), 4.1 (which declaration a name means, through the checker's tables).
- `docs/architecture/compiler.md`: "Keep diagnostics and source ranges attached through lowering"; "Define a simple interpreter or reference evaluator for differential tests in a later task"; and in "Bootstrap implementation contract": typed slots for joins and mutable bindings, no phi nodes, "short circuit lowers to branches and a join slot".
- The IR as merged by VTX-008 (`compiler/ir/mod.rs`), and the checked program as merged by VTX-007 (`compiler/semantic/mod.rs`).

## Implementation and files changed
| File | Contents |
| --- | --- |
| `compiler/ir/lower/mod.rs` | `lower`, `Lowered`, the lowering of one function, and in the module documentation what each construct becomes |
| `compiler/ir/lower/sources.rs` | `SourceMap`: the source range of each function, instruction and terminator |
| `compiler/ir/lower/builder.rs` | The function being built: slots, blocks, the current block, and the range of each thing added |
| `compiler/ir/lower/statements.rs` | `let`, assignment, `return`, `if`, `while`, call statements |
| `compiler/ir/lower/expressions.rs` | Expressions, calls, `&&` and `\|\|`, and operands that outlive their block |
| `compiler/ir/lower/interpreter.rs` | An interpreter of the IR, compiled only for tests and visible to the whole crate |
| `compiler/ir/lower/tests/` | 55 tests in seven files, and an interpreter of the syntax tree used only by them |

### The interface
```rust
pub fn lower(checked: &CheckedProgram<'_>) -> Lowered;

pub struct Lowered { pub program: Program, pub sources: SourceMap }

impl SourceMap {
    pub fn range(&self, place: ir::Place) -> Option<ast::Span>;
}

// Only under cfg(test):
pub(crate) mod interpreter {
    pub(crate) enum Outcome { Returned(i64), DivisionByZero, DivisionOverflow, OutOfSteps, TooDeep }
    impl Outcome { pub(crate) fn is_finished(self) -> bool; }  // returned or trapped
    pub(crate) const MAX_CALL_DEPTH: usize = 48;
    pub(crate) fn run(program: Verified<'_>, steps: u64) -> Outcome;
}
```
VTX-010 calls `lexer::lex`, `parser::parse`, `semantic::check`, `ir::lower::lower`, `ir::verify` on `lowered.program`, and then code generation.
VTX-009 needs only the `Verified` program. Its tests can call `crate::ir::lower::interpreter::run` on the same `Verified` value to learn what the machine code should do.

### What becomes what
- **Functions** keep their order and their numbers; the entry is `main`.
- **Variables.** Every declaration has its own slot. Parameters have the first slots. Each of the others takes the next free slot when its `let` has been lowered as far as the store, so after any slots its initialiser needed.
- **Operators** other than `&&` and `||` become the operation of the same name, operands from left to right. Arguments likewise.
- **`&&` and `||`** become one `Bool` slot and two blocks. The left operand is stored to the slot and branched on; only the undecided way evaluates the right operand and stores it; the result is loaded where the ways meet.
- **`if`** branches on each condition in turn. The ways that go on meet in one block. If every way returns there is no such block.
- **`while`** tests its condition in a block of its own.
- **Statements after one that definitely returns** give no code and no slot.

The factorial example lowers to exactly the IR that VTX-008's tests wrote by hand, with the two functions in the order of the file.

### Source ranges
The IR has no positions. `SourceMap` is beside it and is looked up by `ir::Place`, which is how the verifier says where something is, so a `VerifyError` leads to a source range in one call.

| Part of the IR | Its range |
| --- | --- |
| A function | Its whole definition |
| An instruction that computes an expression | The expression: a literal, a name, an operator with its operands, a call with its arguments |
| The store of a `let` or an assignment; the terminator of a `return` | The statement |
| The branch of an `if` or a `while` | The condition it tests |
| The jumps an `if` or a `while` adds | The whole statement |
| The two stores, the branch, the jump and the load of `&&` or `\|\|` | That expression with both operands |
| The store and the load that carry an operand to another block | The operand |

`range` gives `None` for `Place::Program` and for a function, block or instruction the program does not have.

## Decisions (accepted vs proposed)
Accepted before this task: the IR and its rules (VTX-008), the checked-program interface (VTX-007), the contract items listed above, the side table and the interpreter (reviewer, pull request #25).

Proposed here, for the reviewer to rule on:

1. **`lower` cannot fail.** A checked program has everything lowering needs. If the checker's tables do not describe the tree, lowering panics with the name and position, and the command-line tool turns a panic into status 3 (specification 6.3, O6). A `Result` would add an error path that no test can reach, because a `CheckedProgram` can only come from `check`.
2. **A value that must outlive its block goes through a slot.** The IR does not let a value leave its block, and `&&` or `||` inside a later operand changes block: in `f(a, b && c)`, `a` is evaluated before the branch and used after it. Lowering stores `a` to a slot of its own at the end of the block it was evaluated in, and loads it where the call is. It does this only when the block did change, so `f(b && c, a)` uses no extra slot.
3. **One slot for each declaration, and no slot is used twice.** Two variables whose lives do not overlap still have two slots. "No optimisation before conformance."
4. **No unreachable blocks and no empty joins.** The block where the ways of an `if` meet is made when the first way jumps to it.
5. **Nothing is evaluated or simplified** (T3): `1 + 2` is two integers and an addition, and `if true` is a branch.
6. **`lower` returns the IR and the side table together**, as `Lowered`. The table is keyed by `ir::Place` and not by a number of its own, so nothing in the IR changes.
7. **Which range each part has** is the table above. The two that are a choice: everything `&&` adds has the range of the whole `&&`, and a carried operand keeps the range of the operand, parentheses included.
8. **The interpreter takes `Verified`**, so it cannot be run on IR that breaks the rules it relies on. It is at `compiler/ir/lower/interpreter.rs` because that is this task's path; it is not part of lowering. Moving it beside the verifier later is a rename.

## Exact test commands and observed results
Host: Linux 7.0.0-43, x86-64, Rust 1.100.1.

| Command | Result |
| --- | --- |
| `cargo fmt --all --check` | clean |
| `cargo clippy --workspace --all-targets --locked -- -D warnings` | clean |
| `cargo test --workspace --locked` | 303 compiler tests and 3 command-line tests pass (248 before this task) |
| `RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps --locked` | clean |
| `python3 -I orchestration/check_board.py` | 19 tasks valid |

Every test but the five of the builder, which call it directly, lowers through `lexer`, `parser` and `semantic::check`, requires `ir::verify` to accept the result, and requires the side table to fit: a range for each function, equal to that of its definition; a range for each instruction and terminator, not empty and inside the function's; and none for anything the program does not have.

- **Text** (20): the IR of each construct compared with literal text that was written before the implementation: the factorial example, `let` and assignment, parameters, two declarations of one name, the shapes of `if`, the two shapes of `while`, `&&`, `||`, a `&&` whose left operand is a `&&`, a variable initialised by a `&&`, an operand that goes through a slot and one that does not, dead statements, a call statement, every operator, the entry.
- **Source ranges** (7): the same kind of text with, after each line, the source text of the range recorded for it; and the places that have no range.
- **Meaning** (14): programs with a known end, run from the source and from the IR: wrapping, truncating division, both traps and `minimum % -1`, comparisons, short circuit shown by a trap in the operand that must not run, left-to-right order shown by which of two different traps happens, values that survive a change of block, loops, shadowing, every way through an `if` chain, recursion, eight arguments.
- **Random programs** (1 test, 4,000 programs): see below.
- **Depth** (4): see below.
- **Builder** (5): numbering, the three refusals, and that each range stays beside what it was given with.

### Two interpreters
`tests/reference.rs` runs the syntax tree by specification section 5. It finds a variable by name in the scopes that are open and never reads the checker's tables or the IR.
`interpreter.rs` runs the IR by the rules in the documentation of `compiler/ir/mod.rs`.
They share only the two functions for division and remainder.

A generator writes random programs that the checker accepts: up to four functions that call the ones before them, `let` with and without annotation, shadowing in inner blocks, assignment, `if` chains, counted loops with an extra condition, call statements, early returns followed by dead statements, and expressions up to five levels deep with `&&` and `||` inside operands and arguments.
For 4,000 programs the IR is verified, the side table is checked, and both interpreters must end the same way: 2,635 return a value, 1,345 divide by zero, 20 overflow in a division, none runs out of steps; 135,069 blocks in all, 285 in the largest program.
The test fails if those counts fall below floors.

### Mutation check
113 single changes to the five files of lowering itself (`mod.rs`, `sources.rs`, `builder.rs`, `statements.rs`, `expressions.rs`), each run against the tests of `ir::lower`. The interpreter is test code and was not in that run; after the review found its depth limit untested, four changes to its two limits were run the same way and all four are caught. 46 of them change only a source range: which range a part gets, where the builder keeps it, or what `range` looks up.

112 are caught. The one that is not changes only time: forgetting where the operands that are still values start makes a later change of block look at the stored ones again, and it skips them.

Three more survived the first run and each showed a missing test, now added:

| Change | Test added |
| --- | --- |
| Every carried operand gets the range of the first operand | `each_of_several_carried_operands_keeps_its_own_range` |
| A `let` takes its slot before its initialiser is lowered | `a_variable_takes_its_slot_after_the_slots_its_initialiser_needs` |
| `&&` takes its slot after its left operand (found by the cross-check) | `a_short_circuit_takes_its_slot_before_its_left_operand_takes_one` |

### Depth
Lowering recurses on the tree, like the checker. Checking and lowering the deepest programs the parser accepts, unoptimised, in eight shapes: five need between 128 and 256 KiB of stack (a chain of 127 binary operators, 127 nested calls, nested `&&`, a chain of `||`, nested `if`), and three pass with 128 KiB (unary operators, parentheses, nested `while`).
The tests run the deepest programs the parser accepts on a thread with 512 KiB. A test thread has 2 MiB and the main thread 8 MiB.
Lists add no depth: 5,000 declarations and an `if` with 2,000 `else if` clauses are lowered in one test.

## Skipped tests and why
Nothing is skipped. Nothing here runs generated machine code; the meaning of the IR is tested with the interpreter.

## Correctness/security review notes
- Lowering reads the checker's tables through `CheckedProgram`'s three accessors and indexes nothing with a number from the tree.
- The panics are the broken-contract cases of decision 1 and the builder's own assertions (a block ended twice, an instruction added to an ended block, a block never ended). No test can reach them through `check`.
- Work is linear in the size of the function. Operands waiting for the others are stored at most once each.
- The side table is four machine words for each instruction and terminator. `range` uses `get` at every level, so a place the program does not have gives `None` and nothing panics. The table knows places only by their numbers: a place taken from another program that happens to be in range gets a range of this one.

## Known limitations and outstanding questions
1. **More slots than a human would use.** Each `&&`, `||` and each value that outlives its block has a slot of its own. Every one of them is stored in a block that dominates its loads, which is the case VTX-019 (issue #27) makes cheap for the verifier.
2. **Blocks are numbered in the order they are made**, so the block after an `if` comes before the blocks of its later arms. Code generation that emits blocks in order will emit a jump that a different order would save.
3. **Nothing reads the side table yet.** VTX-010 is its first user: a `VerifyError` or a failure in code generation can name a line and column. The tests here are what keeps it right until then.
4. **The interpreter follows calls on the stack of the thread**, the entry and at most 48 calls inside one another, and reports a deeper run as `TooDeep`; a run that uses up its steps is `OutOfSteps`. Neither says anything about the program, and a trap that lies beyond either limit is not seen: a test of code generation compares only runs for which `is_finished` holds. One that needs deeper recursion needs a larger bound and a thread with more stack.
5. **`Returned(i64)` is not what a process shows.** The exit status is the low 8 bits (specification 5.3), so a `main` that returns 70 and a trap can have the same status; only the message tells them apart. Code generation tests must compare both.

## Review findings and resolution
### Cross-check before this pull request (same vendor, not the independent review)
A second Claude instance with no part in writing the code reviewed lowering before the side table was added. It is not the independent review this task needs.

What it ran: its own generator, source interpreter and IR interpreter, written from the specification and the IR documentation. About 520,000 programs went through lexing, parsing, checking, lowering and verification; about 450,000 finished in both interpreters and all agreed, about 36% of them ending in a trap. No program was rejected by the verifier and none panicked. Lowering time was linear at 5,000, 20,000 and 80,000 for call arguments, `else if` chains, statements and functions. About 58 single changes to the code were tried.

| Severity | Finding | Disposition |
| --- | --- | --- |
| MEDIUM | `ir::verify` is superlinear on what lowering emits: `n` lines of `let bN = a && (a \|\| a)` took 26 ms at 5,000, 0.9 s at 20,000 and 8.2 s at 80,000 | Confirmed. It is the initialisation check, outside this task's path: issue #27, VTX-019, which is written and measured on this same shape (62 ms at 80,000) |
| LOW | No test had a `&&` whose left operand takes a slot, so moving where `&&` takes its slot was not noticed | Confirmed. Test added |
| LOW | The documentation said the slots of variables "follow in the order of the text"; the slots of `&&`, `\|\|` and carried operands come between them | Confirmed. Documentation corrected, and the order is now fixed by a test |
| LOW | `operands` builds two vectors for every operator and call | Declined. It is correct, nothing measured shows it matters, and "no optimisation before conformance" |

The side table, the move of the interpreter and the tests for both were written after that cross-check and have been checked only by the tests and the mutation run above.

### Reviewer agent: same-vendor agent review of `5103ef6`
A Claude reviewer agent (Opus) with a fresh context that wrote none of this reviewed `5103ef6` in its own copy. It is a same-vendor agent review, not an independent one. Verdict: approved, with two things to fix and four notes.

What it ran: the five checks (all pass, 299 + 3 tests at that revision); a check of 1,207,712 places in 6,000 generated programs, half of them spread over many lines, that each range is exactly the span of a syntax node of the right kind; nine programs read line by line (`else if` with no `else`, an `if` whose arms all return, the nestings of `&&` and `||`, carried arguments of calls, a `while` that returns, `!` of a short circuit, expressions over several lines); 75,901 loads of slots that lowering adds, each with a store in a dominating block; the stack sizes of the depth tests; the interpreter at its edges; the counts of the random test, which it reproduced exactly.

What it did not do: it did not rerun the 113-change mutation run or the earlier cross-check, and did not see CI. Its range check confirms each range is the span of a syntax node of the right kind; only the nine programs were checked against the exact node.

| Severity | Finding | Disposition |
| --- | --- | --- |
| Should fix | The handoff said a place from another program gives `None`. It gives `None` only when out of range | Confirmed. The sentence is corrected above; the code and its documentation were right |
| Should fix | Nothing tested the interpreter's depth limit (changing `>` to `>=` passed), the mutation run left the interpreter out while the handoff said "the five implementation files" of six, and `Unfinished` meant both limits so a test of code generation could not tell them apart | Confirmed. Fixed in `5942b96`: `OutOfSteps` and `TooDeep`, `is_finished`, four tests in `tests/limits.rs`, and four changes to the limits all caught. The handoff now says which files the mutation run covered |
| Note | Not every test lowers through the front end: the five of the builder do not | Confirmed. Sentence corrected |
| Note | `Machine::call` was 59 lines | Fixed in `5942b96`: evaluating an operation is its own function |
| Note | The board's `head_sha` and `base_sha` were older than the merge of `main` | `head_sha` now names `5942b96`. `base_sha` stays `cf05eb8`, where the branch started; `main` at `39ec0b4` was merged in as `a82faf2` |
| Note | `Returned(i64)` is not the observable result; the exit status is its low 8 bits | Confirmed and recorded as limitation 5 for VTX-009 |

### Reviewer agent: same-vendor agent review of `2c5d4da`
The same reviewer reviewed `5103ef6..2c5d4da`. Verdict: approved. It found the refactoring of `call` to change no behaviour (steps, order of evaluation and depth as before; its earlier probes give the same results with only the names of the stops changed), the random test to skip exactly what it skipped before, and the scope to be the lowering directory, this file and one field of the board. It ran the five checks (303 + 3 tests) and eight changes to the limits, all caught by `tests/limits.rs`. It asked for the paragraph above on what it did not verify and for the `base_sha` to be accounted for, and it pointed out that its approval is an engineering verdict, and that whether a same-vendor review is enough to merge on is the owner's rule to make.

The author adds, and the reviewer did not say: the owner made that rule on 2026-12-09, and pull request #31, open when this was written, records it in `GOVERNANCE.md`.

### Merge
The reviewer confirmed that `5b69fbd` changes no code and that its approval of `2c5d4da` extends to it; that commit adds only the review record and the board's reviewer field. CI passed both jobs on `5b69fbd`. Merged by the coordinator session at that head, squashed, as `dd68faf` (pull request #29).

## Next ready tasks and blockers
- VTX-009 (code generation) can use the interpreter: this has merged.
- VTX-010 (command-line integration) waits for this, for VTX-009 and for VTX-019.

## Owner approval if applicable
Not required: no decision reserved to the owner is touched.
